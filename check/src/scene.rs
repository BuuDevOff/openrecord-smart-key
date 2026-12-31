//! The pictures the effect is tried on. All of them are drawn here, by
//! arithmetic: a screen that is badly lit, and a figure made of ellipses, boxes
//! and lines in front of it. None is a photograph, and none shows a person.
//!
//! Lengths are in parts of the height of the picture, so a scene is the same at
//! every size.

/// A picture of straight alpha: red, green, blue, alpha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl Picture {
    /// Made pixel by pixel.
    pub fn from_fn(width: u32, height: u32, mut color: impl FnMut(u32, u32) -> [u8; 4]) -> Self {
        let mut data = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                data.extend(color(x, y));
            }
        }
        Self {
            width,
            height,
            data,
        }
    }

    /// From rows of blue, green, red, alpha, which the card uses.
    #[must_use]
    pub fn from_bgra(width: u32, height: u32, bgra: &[u8]) -> Self {
        let mut data = bgra.to_vec();
        data.as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|pixel| pixel.swap(0, 2));
        Self {
            width,
            height,
            data,
        }
    }

    #[must_use]
    pub fn bgra(&self) -> Vec<u8> {
        let mut data = self.data.clone();
        data.as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|pixel| pixel.swap(0, 2));
        data
    }

    #[must_use]
    pub fn at(&self, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * self.width + x) * 4) as usize;
        [
            self.data[at],
            self.data[at + 1],
            self.data[at + 2],
            self.data[at + 3],
        ]
    }

    /// The alpha of each pixel.
    #[must_use]
    pub fn alpha(&self) -> Vec<u8> {
        self.data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| pixel[3])
            .collect()
    }
}

/// What stands in front of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Figure {
    /// Nothing: the screen alone.
    None,
    /// A head with dark hair and thin strands, a neck, a light grey top, and a
    /// reflection of the screen on one side.
    Usual,
    /// The same with a body half as wide as the picture.
    Wide,
    /// The same as `Usual` with a top of a strong blue.
    BlueTop,
}

/// A scene to draw.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    pub width: u32,
    pub height: u32,
    /// A blue screen; green without.
    pub blue: bool,
    /// The light of the whole room: 1 is a lit one.
    pub light: f32,
    /// Whether the light is uneven: a slope from left to right, a hot spot
    /// and a dark corner.
    pub uneven: bool,
    /// Whether uneven light changes the color of the screen too, as it does in
    /// a room: the lamp of the hot spot is warm and washes the color out, and
    /// the far side is lit by a cooler light. Without it only the brightness
    /// of the screen changes.
    pub tinted: bool,
    /// Whether the screen has folds, drawn as three darker bands.
    pub folds: bool,
    /// The noise of the camera, in steps of 255, each way.
    pub noise: f32,
    /// The noise of one frame: another seed is another frame of the same scene.
    pub seed: u32,
    pub figure: Figure,
    /// How far to the right the figure is from the middle.
    pub moved: f32,
}

impl Scene {
    /// A green screen with every fault, and the usual figure.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            blue: false,
            light: 1.0,
            uneven: true,
            tinted: true,
            folds: true,
            noise: 2.0,
            seed: 1,
            figure: Figure::Usual,
            moved: 0.0,
        }
    }
}

/// A scene drawn, and what is true of it.
pub struct Drawn {
    /// What a camera would give.
    pub picture: Picture,
    /// How much of each pixel is the figure: the mask a perfect key gives.
    pub truth: Vec<u8>,
    /// Pixels of the figure that carry the reflection of the screen.
    pub reflection: Vec<bool>,
    /// Pixels of the strands of hair.
    pub strands: Vec<bool>,
    /// The mean color of the screen where nothing hides it: the color a user
    /// would pick for a plain key.
    pub mean_screen: [u8; 3],
}

const GREEN: [f32; 3] = [0.18, 0.68, 0.24];
const BLUE: [f32; 3] = [0.10, 0.24, 0.74];
/// The screen under a cooler light.
const COOL_GREEN: [f32; 3] = [0.10, 0.56, 0.40];
const COOL_BLUE: [f32; 3] = [0.24, 0.22, 0.68];
/// The light of a warm lamp.
const WARM: [f32; 3] = [1.0, 0.92, 0.70];
const HAIR: [f32; 3] = [0.13, 0.09, 0.07];
const SKIN: [f32; 3] = [0.86, 0.64, 0.52];
const TOP: [f32; 3] = [0.72, 0.72, 0.78];
const BLUE_TOP: [f32; 3] = [0.10, 0.20, 0.72];
/// Where the middle of the figure is, across.
const MIDDLE: f32 = 0.889;

pub(crate) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub(crate) fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// A number from -1 to 1 for a pixel, a channel and a frame.
pub(crate) fn noise(x: u32, y: u32, channel: u32, seed: u32) -> f32 {
    let mut n = x.wrapping_mul(0x9E37_79B1)
        ^ y.wrapping_mul(0x85EB_CA77)
        ^ channel.wrapping_mul(0xC2B2_AE3D)
        ^ seed.wrapping_mul(0x27D4_EB2F);
    n ^= n >> 15;
    n = n.wrapping_mul(0x2C1B_3C6D);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297A_2D39);
    n ^= n >> 15;
    #[allow(clippy::cast_precision_loss)]
    let unit = (n >> 8) as f32 / 16_777_215.0;
    unit * 2.0 - 1.0
}

impl Scene {
    fn screen_color(&self) -> [f32; 3] {
        if self.blue {
            BLUE
        } else {
            GREEN
        }
    }

    /// The light the screen has at `u`, `v`, and how much of the lamp's own
    /// white light it sends back there.
    fn lit(&self, u: f32, v: f32) -> (f32, f32) {
        let (mut light, mut lamp) = (self.light, 0.0);
        if self.uneven {
            let slope = 1.0 - 0.5 * (u / 1.778);
            let hot = (-((u - 0.45).powi(2) + (v - 0.25).powi(2)) / (2.0 * 0.16 * 0.16)).exp();
            let corner = ((u - 1.778).powi(2) + (v - 1.0).powi(2)).sqrt();
            light *= (slope + 0.25 * hot) * (1.0 - 0.6 * smooth(1.0 - corner / 0.6));
            if self.tinted {
                lamp = 0.3 * hot * self.light;
            }
        }
        if self.folds {
            // Each fold: a point it goes through, its direction, its half width.
            let folds = [
                ((0.30, 0.0), (0.35, 1.0), 0.012),
                ((1.25, 0.0), (-0.20, 1.0), 0.016),
                ((0.0, 0.70), (1.0, 0.12), 0.010),
            ];
            for ((px, py), (dx, dy), half) in folds {
                let length = f32::hypot(dx, dy);
                let apart = ((u - px) * dy - (v - py) * dx).abs() / length;
                light *= 1.0 - 0.25 * smooth(1.0 - apart / (2.0 * half));
            }
        }
        (light, lamp)
    }

    /// The screen alone at `u`, `v`.
    fn screen(&self, u: f32, v: f32) -> [f32; 3] {
        let (light, lamp) = self.lit(u, v);
        let mut color = self.screen_color();
        if self.uneven && self.tinted {
            let cool = if self.blue { COOL_BLUE } else { COOL_GREEN };
            color = mix(color, cool, 0.6 * (u / 1.778));
        }
        [0, 1, 2].map(|i| (color[i] * light + WARM[i] * lamp).min(1.0))
    }
}

/// How much of a pixel a shape covers, from its distance to the edge in pixels.
pub(crate) fn cover(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

/// The distance to an ellipse, about: exact on its axes.
pub(crate) fn ellipse(u: f32, v: f32, (cx, cy): (f32, f32), (rx, ry): (f32, f32)) -> f32 {
    let k = f32::hypot((u - cx) / rx, (v - cy) / ry);
    (k - 1.0) * rx.min(ry)
}

pub(crate) fn rounded(u: f32, v: f32, (cx, cy): (f32, f32), (hx, hy): (f32, f32), r: f32) -> f32 {
    let (qx, qy) = ((u - cx).abs() - hx + r, (v - cy).abs() - hy + r);
    f32::hypot(qx.max(0.0), qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

pub(crate) fn segment(u: f32, v: f32, (ax, ay): (f32, f32), (bx, by): (f32, f32)) -> f32 {
    let (px, py, dx, dy) = (u - ax, v - ay, bx - ax, by - ay);
    let t = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    f32::hypot(px - t * dx, py - t * dy)
}

/// A strand of hair: where it starts and ends, and its width.
type Strand = ((f32, f32), (f32, f32), f32);

/// The strands of hair.
fn strands(middle: f32) -> Vec<Strand> {
    (0..18_u32)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let turn = 3.40 + 2.62 * (i as f32 / 17.0);
            let bend = 0.5 * noise(i, 7, 0, 3);
            let length = 0.085 + 0.045 * noise(i, 9, 1, 3);
            let width = 0.0034 + 0.0012 * noise(i, 11, 2, 3);
            let from = (middle + 0.118 * turn.cos(), 0.345 + 0.108 * turn.sin());
            let to = (
                from.0 + length * (turn + bend).cos(),
                from.1 + length * (turn + bend).sin(),
            );
            (from, to, width)
        })
        .collect()
}

/// One layer over what is under it.
pub(crate) fn over(under: &mut ([f32; 3], f32), color: [f32; 3], alpha: f32) {
    under.0 = mix(under.0, color, alpha);
    under.1 = alpha + under.1 * (1.0 - alpha);
}

impl Scene {
    /// The figure at `u`, `v`: its color, how much of the pixel it covers, how
    /// much of it is strand, and how strong the reflection is there.
    fn figure_at(&self, u: f32, v: f32, lines: &[Strand]) -> Layer {
        #[allow(clippy::cast_precision_loss)]
        let pixels = self.height as f32;
        let middle = MIDDLE + self.moved;
        let mut made = ([0.0; 3], 0.0);
        let mut strand = 0.0_f32;
        if self.figure == Figure::None {
            return Layer::default();
        }
        for (from, to, width) in lines {
            let alpha = cover((segment(u, v, *from, *to) - width / 2.0) * pixels);
            strand = strand.max(alpha);
            over(&mut made, HAIR, alpha);
        }
        let hair = cover(ellipse(u, v, (middle, 0.345), (0.125, 0.115)) * pixels);
        over(&mut made, HAIR, hair);
        let half = if self.figure == Figure::Wide {
            0.46
        } else {
            0.30
        };
        let top = if self.figure == Figure::BlueTop {
            BLUE_TOP
        } else {
            TOP
        };
        let body = cover(rounded(u, v, (middle, 0.97), (half, 0.34), 0.10) * pixels);
        // The screen lights the left of the figure with its own color.
        let reflection = 0.4 * smooth((middle - 0.03 - u) / 0.22);
        let glow = self.screen_color().map(|part| part * self.light.min(1.0));
        let lit = |color| mix(color, glow, reflection);
        over(&mut made, lit(top), body);
        let neck = cover(rounded(u, v, (middle, 0.585), (0.045, 0.08), 0.02) * pixels);
        over(&mut made, lit(SKIN), neck);
        let face = cover(ellipse(u, v, (middle, 0.42), (0.092, 0.12)) * pixels);
        over(&mut made, lit(SKIN), face);
        Layer {
            color: made.0,
            alpha: made.1,
            strand: strand > 0.0 && hair == 0.0,
            reflection: reflection > 0.15 && (body.max(neck).max(face) >= 1.0),
        }
    }

    /// Draw the scene. The figure and the screen are mixed in light, as a lens
    /// does, not in the numbers of the picture.
    #[must_use]
    pub fn draw(&self) -> Drawn {
        let lines = strands(MIDDLE + self.moved);
        let count = (self.width * self.height) as usize;
        let mut truth = Vec::with_capacity(count);
        let mut reflection = Vec::with_capacity(count);
        let mut in_strands = Vec::with_capacity(count);
        let (mut sum, mut seen) = ([0.0_f64; 3], 0.0_f64);
        #[allow(clippy::cast_precision_loss)]
        let pixels = self.height as f32;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )]
        let picture = Picture::from_fn(self.width, self.height, |x, y| {
            let (u, v) = ((x as f32 + 0.5) / pixels, (y as f32 + 0.5) / pixels);
            let screen = self.screen(u, v);
            let layer = self.figure_at(u, v, &lines);
            truth.push((layer.alpha * 255.0).round() as u8);
            reflection.push(layer.reflection);
            in_strands.push(layer.strand);
            if layer.alpha == 0.0 {
                (0..3).for_each(|i| sum[i] += f64::from(screen[i]));
                seen += 1.0;
            }
            let mut pixel = [255_u8; 4];
            for (channel, part) in (0_u32..).zip(&mut pixel[..3]) {
                let i = channel as usize;
                let (front, back) = (layer.color[i].powf(2.2), screen[i].powf(2.2));
                let seen = (front * layer.alpha + back * (1.0 - layer.alpha)).powf(1.0 / 2.2);
                let noisy = seen * 255.0 + self.noise * noise(x, y, channel, self.seed);
                *part = noisy.round().clamp(0.0, 255.0) as u8;
            }
            pixel
        });
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let mean_screen = sum.map(|part| (part / seen.max(1.0) * 255.0).round() as u8);
        Drawn {
            picture,
            truth,
            reflection,
            strands: in_strands,
            mean_screen,
        }
    }
}

#[derive(Default)]
struct Layer {
    color: [f32; 3],
    alpha: f32,
    strand: bool,
    reflection: bool,
}

/// How far a mask is from the truth.
#[derive(Debug, Clone, Copy)]
pub struct Score {
    /// The mean distance to the truth, in percent of full.
    pub mean: f64,
    /// Percent of the pixels more than 10 % of full away from the truth.
    pub wrong: f64,
    /// Percent of the screen's pixels left more than 10 % opaque: the patches.
    pub left: f64,
    /// Percent of the figure's opaque pixels made more than 10 % transparent:
    /// the holes.
    pub holes: f64,
    /// The mean distance to the truth on the pixels the figure covers in part,
    /// its edges and strands, in percent of full.
    pub edges: f64,
}

/// `mask` against `truth`.
#[must_use]
pub fn score(mask: &[u8], truth: &[u8]) -> Score {
    assert_eq!(mask.len(), truth.len());
    let percent = |part: f64, of: f64| if of == 0.0 { 0.0 } else { 100.0 * part / of };
    let (mut sum, mut wrong) = (0.0, 0.0);
    let (mut screen, mut left, mut figure, mut holes) = (0.0, 0.0, 0.0, 0.0);
    let (mut edge, mut edge_sum) = (0.0, 0.0);
    for (got, truth) in mask.iter().zip(truth) {
        let apart = f64::from(got.abs_diff(*truth));
        sum += apart;
        wrong += f64::from(u8::from(apart > 25.5));
        match truth {
            0 => {
                screen += 1.0;
                left += f64::from(u8::from(*got > 25));
            }
            255 => {
                figure += 1.0;
                holes += f64::from(u8::from(*got < 230));
            }
            _ => {
                edge += 1.0;
                edge_sum += apart;
            }
        }
    }
    #[allow(clippy::cast_precision_loss)]
    let all = mask.len() as f64;
    Score {
        mean: percent(sum / 255.0, all),
        wrong: percent(wrong, all),
        left: percent(left, screen),
        holes: percent(holes, figure),
        edges: percent(edge_sum / 255.0, edge),
    }
}
