//! Draws the pictures of the listing: the effect of this repository, run on
//! the graphics card, over the scenes drawn in `scene.rs`.
//!
//! `cargo run --example pictures` from the folder `check`.

#[cfg(not(windows))]
fn main() {
    eprintln!("The effect runs on Direct3D 11 here: draw the pictures on Windows.");
}

#[cfg(windows)]
fn main() {
    pictures::draw();
}

#[cfg(windows)]
mod pictures {
    use resvg::{tiny_skia, usvg};
    use smart_key_check::scene::{Figure, Scene};
    use smart_key_check::webcam::Webcam;
    use smart_key_check::{card, plugin, software, Picture, SmartKey};

    fn svg(source: &str, width: u32, height: u32) -> Picture {
        let tree = usvg::Tree::from_str(source, &usvg::Options::default()).unwrap();
        let mut made = tiny_skia::Pixmap::new(width, height).unwrap();
        #[allow(clippy::cast_precision_loss)]
        let (x, y) = (
            width as f32 / tree.size().width(),
            height as f32 / tree.size().height(),
        );
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(x, y),
            &mut made.as_mut(),
        );
        let pixels = made.pixels().iter().flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        });
        Picture {
            width,
            height,
            data: pixels.collect(),
        }
    }

    fn save(picture: &Picture, name: &str) {
        let mut out = tiny_skia::Pixmap::new(picture.width, picture.height).unwrap();
        let pixels = out.pixels_mut().iter_mut();
        for (to, from) in pixels.zip(picture.data.as_chunks::<4>().0) {
            *to = tiny_skia::ColorU8::from_rgba(from[0], from[1], from[2], from[3]).premultiply();
        }
        out.save_png(plugin().join("listing").join(name)).unwrap();
    }

    /// `top` over the opaque `under`, its corner at `x`, `y`.
    fn put(under: &mut Picture, top: &Picture, (x, y): (u32, u32)) {
        for row in 0..top.height.min(under.height - y) {
            for column in 0..top.width.min(under.width - x) {
                let [r, g, b, a] = top.at(column, row).map(u32::from);
                let at = (((y + row) * under.width + x + column) * 4) as usize;
                for (to, from) in under.data[at..at + 3].iter_mut().zip([r, g, b]) {
                    *to =
                        u8::try_from((from * a + u32::from(*to) * (255 - a) + 127) / 255).unwrap();
                }
            }
        }
    }

    /// The squares that show what is transparent.
    fn squares(width: u32, height: u32) -> Picture {
        Picture::from_fn(width, height, |x, y| {
            let light = if (x / 16 + y / 16) % 2 == 0 { 58 } else { 42 };
            [light, light, light + 6, 255]
        })
    }

    /// A mask as a grey picture.
    fn grey(picture: &Picture) -> Picture {
        Picture::from_fn(picture.width, picture.height, |x, y| {
            let alpha = picture.at(x, y)[3];
            [alpha, alpha, alpha, 255]
        })
    }

    /// Pictures in rows of `across`, with a gap, over the squares.
    fn sheet(all: &[Picture], across: u32, gap: u32) -> Picture {
        let (w, h) = (all[0].width, all[0].height);
        let rows = u32::try_from(all.len()).unwrap().div_ceil(across);
        let size = (across * (w + gap) + gap, rows * (h + gap) + gap);
        let mut sheet = Picture::from_fn(size.0, size.1, |_, _| [13, 11, 20, 255]);
        for (place, picture) in (0u32..).zip(all) {
            let at = (
                gap + place % across * (w + gap),
                gap + place / across * (h + gap),
            );
            put(&mut sheet, &squares(w, h), at);
            put(&mut sheet, picture, at);
        }
        sheet
    }

    /// A place to put the figure in: a dusk drawn by arithmetic.
    fn dusk(width: u32, height: u32) -> Picture {
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        Picture::from_fn(width, height, |x, y| {
            let (u, v) = (x as f32 / height as f32, y as f32 / height as f32);
            let glow = (-((u - 1.30).powi(2) + (v - 0.55).powi(2)) / 0.16).exp();
            let hills = 0.74 + 0.06 * (u * 5.0).sin() + 0.03 * (u * 13.0 + 1.0).sin();
            let sky = [0.10 + 0.50 * glow, 0.07 + 0.20 * glow, 0.22 + 0.40 * glow];
            let ground = [0.05, 0.04, 0.09];
            let t = ((v - hills) * height as f32).clamp(0.0, 1.0);
            let color = [0, 1, 2].map(|i| sky[i] + (ground[i] - sky[i]) * t);
            let [r, g, b] = color.map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8);
            [r, g, b, 255]
        })
    }

    fn preset<'a>(
        all: &'a [(String, Vec<(String, String)>)],
        english: &str,
    ) -> Vec<(&'a str, &'a str)> {
        let found = all.iter().find(|(name, _)| name == english);
        let values = &found.unwrap_or_else(|| panic!("no preset {english}")).1;
        let values = values.iter();
        values
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect()
    }

    pub fn draw() {
        let key = SmartKey::new(card().unwrap_or_else(software));
        let presets = key.presets();
        save(
            &svg(include_str!("../../listing/logo.svg"), 512, 512),
            "logo.png",
        );

        // Before and after, untouched settings.
        let lit = Scene::new(780, 440);
        let drawn = lit.draw();
        let after = key.run(&drawn.picture, &[]);
        save(
            &sheet(&[drawn.picture.clone(), after.clone()], 2, 14),
            "before-after.png",
        );

        // A webcam with little light in front of an olive wall: its eighth
        // frame, and what untouched settings make of it.
        let filmed = Webcam::new(780, 440).draw();
        key.forget();
        let mut keyed = None;
        for seed in 1..=8 {
            keyed = Some(key.read(&key.draw(&key.upload(&filmed.frame(seed)), &[])));
        }
        key.forget();
        save(
            &sheet(&[filmed.frame(8), keyed.unwrap()], 2, 14),
            "olive-wall.png",
        );

        // A plain key at the best settings it can be given, and this one
        // untouched: what each leaves, and its mask.
        let known = (drawn.mean_screen, drawn.truth.as_slice());
        let plain = [("shadows", "true"), ("clean-up", "0")];
        let (set, plain) = key.best_plain(&drawn.picture, known, &plain);
        println!("the plain key of the picture: {set}");
        let four = [plain.clone(), after.clone(), grey(&plain), grey(&after)];
        save(&sheet(&four, 2, 14), "against-plain-key.png");

        // Each preset on the scene it is for: the scene, and the result beside it.
        let small = Scene::new(640, 360);
        let scenes = [
            ("Uneven light", small),
            (
                "Dark room",
                Scene {
                    light: 0.35,
                    noise: 3.0,
                    ..small
                },
            ),
            (
                "Wrinkled screen",
                Scene {
                    uneven: false,
                    ..small
                },
            ),
            (
                "Blue screen",
                Scene {
                    blue: true,
                    ..small
                },
            ),
        ];
        let sources: Vec<Picture> = scenes
            .iter()
            .map(|(_, scene)| scene.draw().picture)
            .collect();
        let results = scenes.iter().zip(&sources);
        let results = results.map(|((name, _), source)| key.run(source, &preset(&presets, name)));
        let all: Vec<Picture> = sources
            .iter()
            .cloned()
            .zip(results)
            .flat_map(|(a, b)| [a, b])
            .collect();
        save(&sheet(&all, 2, 12), "presets.png");

        // The banner: the scene on the left, and on the right the same figure
        // keyed and put in front of a dusk.
        let scene = Scene {
            figure: Figure::Usual,
            ..Scene::new(1600, 900)
        }
        .draw();
        let keyed = key.run(&scene.picture, &[]);
        let mut right = dusk(1600, 900);
        put(&mut right, &keyed, (0, 0));
        let banner = Picture::from_fn(1600, 900, |x, y| {
            if x.abs_diff(800) < 3 {
                [244, 240, 255, 255]
            } else if x < 800 {
                scene.picture.at(x, y)
            } else {
                right.at(x, y)
            }
        });
        save(&banner, "banner.png");
    }
}
