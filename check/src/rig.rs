//! The effect on one graphics device.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use openrecord_gpu::d3d11::{
    compile_effect, filter_output_bind_flags, read_texture, upload_image, AdapterPreference,
    D3d11Device, Effect, EffectInputs, GpuTimer, PooledTexture, SourceFilterEngine, TexturePool,
    TexturePoolConfig,
};
use openrecord_gpu::effect::{EffectParams, EffectShader};
use openrecord_media_core::PixelFormat;
use serde_json::Value;

use crate::{plugin, Picture};

/// What the user set, by key, as text.
pub type Values<'a> = &'a [(&'a str, &'a str)];

/// The software device, which every Windows has.
#[must_use]
pub fn software() -> Arc<D3d11Device> {
    D3d11Device::create(AdapterPreference::Warp).expect("WARP ships with Windows")
}

/// The graphics card, when there is one. With `SMART_KEY_DEVICE=software` in
/// the environment there is none: every test then runs on the software device.
#[must_use]
pub fn card() -> Option<Arc<D3d11Device>> {
    if std::env::var_os("SMART_KEY_DEVICE").is_some_and(|device| device == "software") {
        return None;
    }
    D3d11Device::create(AdapterPreference::Default).ok()
}

struct Pass {
    shader: usize,
    shrink: u32,
}

/// The effect on one device.
pub struct SmartKey {
    pub device: Arc<D3d11Device>,
    engine: SourceFilterEngine,
    description: Value,
    passes: Vec<Pass>,
    shaders: Vec<Effect>,
    /// The pass whose picture the next frame reads.
    remembers: usize,
    /// The pass that gives the color of the screen at each place.
    field: usize,
    pools: RefCell<HashMap<(u32, u32), TexturePool>>,
    /// What the pass remembered gave for the frame before.
    before: RefCell<Option<Rc<PooledTexture>>>,
    /// Whether a frame reads the one before, as in OpenRecord.
    pub memory: bool,
}

impl SmartKey {
    #[must_use]
    pub fn new(device: Arc<D3d11Device>) -> Self {
        Self::of(device, &plugin())
    }

    /// The effect whose description and shaders are in `folder`.
    #[must_use]
    pub fn of(device: Arc<D3d11Device>, folder: &Path) -> Self {
        let read = |name: &str| std::fs::read_to_string(folder.join(name)).unwrap();
        let description: Value = serde_json::from_str(&read("effect.json")).unwrap();
        let engine = SourceFilterEngine::new(device.clone()).unwrap();
        let mut names: Vec<String> = Vec::new();
        let mut shaders = Vec::new();
        let mut passes = Vec::new();
        let mut field = 0;
        for pass in description["passes"].as_array().unwrap() {
            let name = pass["shader"].as_str().unwrap();
            let shader = names.iter().position(|n| n == name).unwrap_or_else(|| {
                let checked =
                    EffectShader::new(&read(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
                let code = compile_effect(&checked).unwrap_or_else(|e| panic!("{name}: {e}"));
                shaders.push(engine.effect(&code).unwrap());
                names.push(name.to_owned());
                names.len() - 1
            });
            if name == "field.wgsl" {
                field = passes.len();
            }
            passes.push(Pass {
                shader,
                shrink: u32::try_from(pass["shrink"].as_u64().unwrap_or(1)).unwrap(),
            });
        }
        let remembers = usize::try_from(description["remembers"].as_u64().unwrap()).unwrap();
        Self {
            device,
            engine,
            description,
            passes,
            shaders,
            remembers,
            field,
            pools: RefCell::default(),
            before: RefCell::default(),
            memory: true,
        }
    }

    /// The software device, then the card when there is one.
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut all = vec![Self::new(software())];
        all.extend(card().map(Self::new));
        all
    }

    /// The settings of the effect, in order.
    #[must_use]
    pub fn settings(&self) -> &[Value] {
        self.description["settings"].as_array().unwrap()
    }

    /// The presets, by their English name.
    #[must_use]
    pub fn presets(&self) -> Vec<(String, Vec<(String, String)>)> {
        let presets = self.description["presets"].as_array().unwrap().iter();
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        presets
            .map(|preset| {
                let values = preset["values"].as_object().unwrap().iter();
                (
                    text(&preset["label"]["en"]),
                    values.map(|(key, v)| (key.clone(), text(v))).collect(),
                )
            })
            .collect()
    }

    fn value(&self, key: &str, values: Values) -> String {
        if let Some((_, value)) = values.iter().find(|(k, _)| *k == key) {
            return (*value).to_owned();
        }
        let setting = self.settings().iter().find(|s| s["key"] == key).unwrap();
        match &setting["control"]["default"] {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        }
    }

    /// What the shaders are given for `values`, by the rules of OpenRecord.
    fn params(&self, values: Values) -> [[f32; 4]; 16] {
        let known = |key: &str| self.settings().iter().any(|s| s["key"] == key);
        assert!(values.iter().all(|(key, _)| known(key)), "{values:?}");
        let mut params = [[0.0; 4]; 16];
        for (slot, setting) in params.iter_mut().zip(self.settings()) {
            let text = self.value(setting["key"].as_str().unwrap(), values);
            let control = &setting["control"];
            match control["type"].as_str().unwrap() {
                "number" => {
                    let bound = |name: &str| control[name].as_f64().unwrap();
                    let number: f32 = text.parse().unwrap();
                    assert!((bound("min")..=bound("max")).contains(&f64::from(number)));
                    slot[0] = number;
                }
                "toggle" => slot[0] = f32::from(u8::from(text == "true")),
                "choice" => {
                    let mut options = control["options"].as_array().unwrap().iter();
                    let place = options.position(|o| o["value"] == *text);
                    let place = place.unwrap_or_else(|| panic!("no option {text}"));
                    slot[0] = f32::from(u8::try_from(place).unwrap());
                }
                "color" => {
                    for (part, digits) in slot.iter_mut().zip(text.as_bytes()[1..].chunks(2)) {
                        let digits = std::str::from_utf8(digits).unwrap();
                        *part = f32::from(u8::from_str_radix(digits, 16).unwrap()) / 255.0;
                    }
                }
                other => panic!("a control {other}"),
            }
        }
        params
    }

    fn texture(&self, size: (u32, u32)) -> PooledTexture {
        let mut pools = self.pools.borrow_mut();
        let pool = pools.entry(size).or_insert_with(|| {
            let config = TexturePoolConfig {
                bind_flags: filter_output_bind_flags(),
                ..TexturePoolConfig::bgra8(12)
            };
            TexturePool::new(self.device.clone(), config).unwrap()
        });
        pool.acquire(size.0, size.1).unwrap()
    }

    /// `picture` on the device.
    #[must_use]
    pub fn upload(&self, picture: &Picture) -> PooledTexture {
        upload_image(
            &self.device.lock_context(),
            picture.width,
            picture.height,
            PixelFormat::Bgra8,
            &picture.bgra(),
            picture.width * 4,
        )
        .unwrap()
    }

    /// Forget the frame before: the next one is the first.
    pub fn forget(&self) {
        self.before.borrow_mut().take();
    }

    #[allow(clippy::cast_precision_loss)]
    fn pass(
        &self,
        index: usize,
        params: [[f32; 4]; 16],
        (picture, original): (&PooledTexture, &PooledTexture),
        size: (u32, u32),
    ) -> PooledTexture {
        let output = self.texture(size);
        let constants = EffectParams {
            size: [size.0 as f32, size.1 as f32],
            pass_index: u32::try_from(index).unwrap(),
            params,
            ..EffectParams::default()
        };
        let before = self.before.borrow();
        let inputs = EffectInputs {
            picture,
            original,
            before: before.as_deref(),
            image: None,
        };
        let shader = &self.shaders[self.passes[index].shader];
        let guard = self.device.lock_context();
        self.engine
            .effect_pass(&guard, shader, &constants, inputs, &output)
            .unwrap();
        output
    }

    /// The passes up to `last` on `source`: what that one gave.
    fn draw_to(&self, source: &PooledTexture, values: Values, last: usize) -> Rc<PooledTexture> {
        let params = self.params(values);
        let (width, height) = source.size();
        let mut made: Vec<Rc<PooledTexture>> = Vec::new();
        for (index, pass) in self.passes.iter().enumerate().take(last + 1) {
            let size = (width.div_ceil(pass.shrink), height.div_ceil(pass.shrink));
            let picture = made.last().map_or(source, |made| &**made);
            made.push(Rc::new(self.pass(index, params, (picture, source), size)));
        }
        self.device.lock_context().flush();
        // Only a whole frame is remembered.
        if self.memory && last == self.passes.len() - 1 {
            *self.before.borrow_mut() = Some(Rc::clone(&made[self.remembers]));
        }
        made.pop().unwrap()
    }

    /// Every pass on `source`, as one frame of it.
    #[must_use]
    pub fn draw(&self, source: &PooledTexture, values: Values) -> Rc<PooledTexture> {
        self.draw_to(source, values, self.passes.len() - 1)
    }

    #[must_use]
    pub fn read(&self, texture: &PooledTexture) -> Picture {
        let image = read_texture(&self.device.lock_context(), texture.texture()).unwrap();
        let rows =
            (0..image.height).flat_map(|y| image.row(y)[..image.width as usize * 4].to_vec());
        Picture::from_bgra(image.width, image.height, &rows.collect::<Vec<u8>>())
    }

    /// `picture` through the effect, as a still source gives it: the sixth
    /// frame of the same picture, when the mask has settled.
    #[must_use]
    pub fn run(&self, picture: &Picture, values: Values) -> Picture {
        self.forget();
        let source = self.upload(picture);
        let mut made = self.draw(&source, values);
        for _ in 0..5 {
            made = self.draw(&source, values);
        }
        let made = self.read(&made);
        self.forget();
        made
    }

    /// The color of the screen the effect finds at each place of `picture`,
    /// 16 times smaller.
    #[must_use]
    pub fn field(&self, picture: &Picture, values: Values) -> Picture {
        self.forget();
        self.read(&self.draw_to(&self.upload(picture), values, self.field))
    }

    /// What the pass `index` gives for `picture`, as the first frame of it.
    #[must_use]
    pub fn pass_of(&self, picture: &Picture, values: Values, index: usize) -> Picture {
        self.forget();
        self.read(&self.draw_to(&self.upload(picture), values, index))
    }

    /// `picture` keyed against one color for the whole picture: the last two
    /// passes alone, the grain around each place and the key, which is then a
    /// plain key that knows the grain.
    #[must_use]
    pub fn plain(&self, picture: &Picture, screen: [u8; 3], values: Values) -> Picture {
        let [r, g, b] = screen;
        let flat = self.upload(&Picture::from_fn(16, 16, |_, _| [r, g, b, 255]));
        let source = self.upload(picture);
        let last = self.passes.len() - 1;
        let size = (picture.width, picture.height);
        let shrink = self.passes[last - 1].shrink;
        let small = (size.0.div_ceil(shrink), size.1.div_ceil(shrink));
        let params = self.params(values);
        self.forget();
        let near = self.pass(last - 1, params, (&flat, &source), small);
        self.read(&self.pass(last, params, (&near, &source), size))
    }

    /// The settings nearest to `truth` among every strength and three edge
    /// softnesses, added to `values`: their names and the mask `key` makes
    /// with them.
    fn best(truth: &[u8], values: Values, key: impl Fn(Values) -> Picture) -> (String, Picture) {
        let mut best: Option<(f64, String, Picture)> = None;
        for strength in (0..=100).step_by(5) {
            for softness in [30, 50, 70] {
                let (strength, softness) = (strength.to_string(), softness.to_string());
                let mut set = values.to_vec();
                set.extend([
                    ("strength", strength.as_str()),
                    ("softness", softness.as_str()),
                ]);
                let made = key(&set);
                let mean = crate::scene::score(&made.alpha(), truth).mean;
                if best.as_ref().is_none_or(|(least, ..)| mean < *least) {
                    let name = format!("strength {strength}, edge softness {softness}");
                    best = Some((mean, name, made));
                }
            }
        }
        let (_, name, made) = best.unwrap();
        (name, made)
    }

    /// The plain key at its best on `picture`: the settings a user could
    /// find by hand, knowing the truth.
    #[must_use]
    pub fn best_plain(
        &self,
        picture: &Picture,
        (screen, truth): ([u8; 3], &[u8]),
        values: Values,
    ) -> (String, Picture) {
        Self::best(truth, values, |set| self.plain(picture, screen, set))
    }

    /// The effect at its best on `picture`, found the same way.
    #[must_use]
    pub fn best_smart(&self, picture: &Picture, truth: &[u8], values: Values) -> (String, Picture) {
        Self::best(truth, values, |set| self.run(picture, set))
    }

    /// The middle of the times the card takes for the whole effect.
    #[must_use]
    pub fn time(&self, source: &PooledTexture, values: Values, turns: usize) -> Duration {
        let mut timer = GpuTimer::new(&self.device, 4).unwrap();
        let mut all = Vec::new();
        for _ in 0..turns {
            let span = timer.begin(&self.device.lock_context()).unwrap().unwrap();
            let _made = self.draw(source, values);
            let guard = self.device.lock_context();
            timer.end(&guard, span).unwrap();
            all.extend(timer.wait_all(&guard).unwrap().into_iter().flatten());
        }
        all.sort();
        all[all.len() / 2]
    }

    /// The middle of the times of each pass, in order.
    #[must_use]
    pub fn time_passes(
        &self,
        source: &PooledTexture,
        values: Values,
        turns: usize,
    ) -> Vec<Duration> {
        let params = self.params(values);
        let (width, height) = source.size();
        let mut timer = GpuTimer::new(&self.device, 16).unwrap();
        let mut all: Vec<Vec<Duration>> = vec![Vec::new(); self.passes.len()];
        for _ in 0..turns {
            let mut made: Vec<PooledTexture> = Vec::new();
            for (index, pass) in self.passes.iter().enumerate() {
                let size = (width.div_ceil(pass.shrink), height.div_ceil(pass.shrink));
                let span = timer.begin(&self.device.lock_context()).unwrap().unwrap();
                let picture = made.last().unwrap_or(source);
                let output = self.pass(index, params, (picture, source), size);
                timer.end(&self.device.lock_context(), span).unwrap();
                made.push(output);
            }
            let times = timer.wait_all(&self.device.lock_context()).unwrap();
            for (pass, time) in all.iter_mut().zip(times.into_iter().flatten()) {
                pass.push(time);
            }
        }
        all.iter_mut().for_each(|pass| pass.sort());
        all.iter().map(|pass| pass[pass.len() / 2]).collect()
    }
}
