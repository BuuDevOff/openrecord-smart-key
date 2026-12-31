//! A webcam in a room with little light: what the effect met on a real desk and
//! did not key. Drawn by arithmetic like the scenes of `scene.rs`: none is a
//! photograph and none shows a person.
//!
//! The wall is not a studio green. It is an olive cloth, between yellow and
//! green and weakly colored, bright on the upper right and dark on the left,
//! with the grain of a small sensor, a soft focus and the blocks of a
//! compressed picture. In front of it: a head with dark curls, a red top, the
//! grey headrest of a chair, and a black arm with thin cables.
//!
//! Lengths are in parts of the height of the picture.

use crate::scene::{cover, ellipse, mix, noise, over, rounded, segment, smooth, Picture};

/// What is behind the figure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wall {
    /// An olive cloth: the screen to remove.
    Olive,
    /// An ordinary room with no screen: a beige and a grey wall, a wooden
    /// door, a shelf of pine, an armchair of the color of skin, a small plant.
    Room,
}

/// What a pixel shows, when one thing covers most of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Wall,
    /// The grey mesh of the headrest.
    Grey,
    /// The red top.
    Red,
    /// The white strings and mark of the top.
    White,
    Skin,
    /// The mass of the hair.
    Hair,
    /// The thick black arm of the microphone.
    Black,
    /// Its small bright metal parts.
    Chrome,
    /// The thin black cables, over the wall.
    Cable,
    /// The thin curls, over the wall.
    Curl,
}

/// A scene to film.
#[derive(Debug, Clone, Copy)]
pub struct Webcam {
    pub width: u32,
    pub height: u32,
    pub wall: Wall,
    /// The grain of the sensor: 1 is a webcam with little light, about 5
    /// steps of 255 on each channel, part of it in blotches.
    pub noise: f32,
    /// Whether the picture has the 8 x 8 blocks of a compressed one.
    pub blocks: bool,
    /// Whether there is a figure.
    pub figure: bool,
    /// Whether the left of the wall has a little more light: (52, 62, 24) at
    /// its edge, not (45, 55, 22) over its left third.
    pub lit_left: bool,
    /// The paint of the wall on its dark side, in its middle and where the
    /// lamp reaches, as the camera gives them, from 0 to 255.
    pub paint: [[u8; 3]; 3],
}

/// The wall of the picture the scene is drawn from: a hue of 62 to 67
/// degrees, six tenths of full color.
pub const OLIVE: [[u8; 3]; 3] = [[45, 55, 22], [105, 110, 40], [135, 140, 55]];
/// The same wall with the least color such a picture has, 45 % of full, at
/// the yellow end of its hues.
pub const PALE_YELLOWER: [[u8; 3]; 3] = [[54, 55, 30], [108, 110, 60], [138, 140, 77]];
/// And at the green end of its hues.
pub const PALE_GREENER: [[u8; 3]; 3] = [[49, 55, 30], [98, 110, 60], [124, 140, 77]];

impl Webcam {
    /// The olive wall with every fault, and the figure.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            wall: Wall::Olive,
            noise: 1.0,
            blocks: true,
            figure: true,
            lit_left: false,
            paint: OLIVE,
        }
    }
}

/// A scene filmed, and what is true of it.
pub struct Filmed {
    pub width: u32,
    pub height: u32,
    /// The first frame.
    pub picture: Picture,
    /// How much of each pixel is the figure: the mask a perfect key gives.
    pub truth: Vec<u8>,
    /// What each pixel shows.
    pub parts: Vec<Part>,
    /// The light of the wall at each pixel, from 0 to 1.
    pub light: Vec<f32>,
    /// The mean color of the wall where nothing hides it.
    pub mean_screen: [u8; 3],
    /// The picture before the sensor: colors from 0 to 255.
    clean: Vec<[f32; 3]>,
    noise: f32,
    blocks: bool,
}

const BEIGE: [f32; 3] = [0.78, 0.71, 0.55];
const GREY_WALL: [f32; 3] = [0.74, 0.74, 0.73];
const WOOD: [f32; 3] = [0.59, 0.39, 0.24];
const PINE: [f32; 3] = [0.78, 0.63, 0.35];
const PEACH: [f32; 3] = [0.84, 0.65, 0.53];
const LEAF: [f32; 3] = [0.18, 0.43, 0.20];
const BOOK: [f32; 3] = [0.16, 0.24, 0.59];
const HAIR: [f32; 3] = [0.15, 0.105, 0.085];
const SKIN: [f32; 3] = [0.77, 0.55, 0.43];
const RED: [f32; 3] = [0.73, 0.125, 0.15];
const WHITE: [f32; 3] = [0.86, 0.86, 0.84];
const MESH: [f32; 3] = [0.44, 0.44, 0.46];
const BLACK: [f32; 3] = [0.07, 0.07, 0.08];
const CHROME: [f32; 3] = [0.80, 0.81, 0.83];
/// Where the middle of the figure is, across.
const MIDDLE: f32 = 0.80;
const ACROSS: f32 = 1.778;

/// A thin line: its points, its width in pixels at 540 lines, what it is.
struct Line {
    points: Vec<(f32, f32)>,
    width: f32,
    part: Part,
    /// The box that holds it, with room for its width.
    within: [f32; 4],
}

impl Line {
    fn new(points: Vec<(f32, f32)>, pixels: f32, part: Part) -> Self {
        let width = pixels / 540.0;
        let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for (x, y) in &points {
            low = (low.0.min(*x), low.1.min(*y));
            high = (high.0.max(*x), high.1.max(*y));
        }
        let room = width + 0.004;
        Self {
            points,
            width,
            part,
            within: [low.0 - room, low.1 - room, high.0 + room, high.1 + room],
        }
    }

    /// How far `u`, `v` is from the edge of the line, in parts of the height.
    fn apart(&self, u: f32, v: f32) -> Option<f32> {
        let [x0, y0, x1, y1] = self.within;
        if u < x0 || u > x1 || v < y0 || v > y1 {
            return None;
        }
        let pairs = self.points.windows(2);
        let least = pairs
            .map(|pair| segment(u, v, pair[0], pair[1]))
            .fold(f32::MAX, f32::min);
        Some(least - self.width / 2.0)
    }
}

/// The curls around the hair: each a part of a small circle, 1.2 to 2.4
/// pixels wide at 540 lines.
fn curls() -> Vec<Line> {
    (0..64_u32)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let turn = 2.75 + 3.95 * (i as f32 / 63.0);
            let from = (MIDDLE + 0.122 * turn.cos(), 0.32 + 0.100 * turn.sin());
            let radius = 0.019 + 0.009 * noise(i, 3, 0, 9);
            let far = 0.6 + 0.35 * noise(i, 5, 1, 9);
            let center = (
                from.0 + far * radius * turn.cos(),
                from.1 + far * radius * turn.sin(),
            );
            let start = turn + std::f32::consts::PI + 0.8 * noise(i, 7, 2, 9);
            let sweep = 4.2 + 1.2 * noise(i, 9, 3, 9);
            let points = (0..=10_u8).map(|k| {
                let at = start + sweep * f32::from(k) / 10.0;
                (center.0 + radius * at.cos(), center.1 + radius * at.sin())
            });
            let pixels = 1.8 + 0.6 * noise(i, 11, 4, 9);
            Line::new(points.collect(), pixels, Part::Curl)
        })
        .collect()
}

/// A cable that hangs between two points.
fn cable(from: (f32, f32), to: (f32, f32), sag: f32, pixels: f32) -> Line {
    let points = (0..=14_u8).map(|k| {
        let t = f32::from(k) / 14.0;
        (
            from.0 + (to.0 - from.0) * t,
            from.1 + (to.1 - from.1) * t + sag * 4.0 * t * (1.0 - t),
        )
    });
    Line::new(points.collect(), pixels, Part::Cable)
}

fn cables() -> Vec<Line> {
    vec![
        cable((1.74, 0.13), (1.37, 0.31), 0.07, 2.2),
        cable((1.35, 0.33), (1.16, 0.53), 0.06, 1.6),
        cable((1.30, 0.36), (1.27, 1.0), 0.0, 2.6),
        cable((1.778, 0.42), (1.46, 0.86), 0.05, 1.4),
        cable((1.52, 0.02), (1.60, 0.60), 0.0, 1.8),
    ]
}

/// What is drawn at a point, before the lens.
struct Seen {
    color: [f32; 3],
    /// How much of the pixel the figure covers.
    alpha: f32,
    part: Part,
}

impl Webcam {
    /// The light of the wall at `u`, `v`: little on the left third, a slope up
    /// to the upper right, and darker corners.
    fn light(&self, u: f32, v: f32) -> f32 {
        let across = u / ACROSS;
        let far = f32::hypot((u - 0.889) / 0.889, (v - 0.5) / 0.5) / std::f32::consts::SQRT_2;
        let (slope, corners) = if self.lit_left {
            (0.06 + 0.80 * across.powf(0.75), 0.45)
        } else {
            (0.10 + 0.74 * smooth((across - 0.22) / 0.70), 0.55)
        };
        let upper_right = 0.22 * across * (1.0 - v);
        ((slope + upper_right) * (1.0 - corners * smooth((far - 0.55) / 0.45))).clamp(0.0, 1.0)
    }

    /// The wall under a light from 0 to 1.
    fn olive(&self, light: f32) -> [f32; 3] {
        let [dark, middle, bright] = self.paint.map(|c| c.map(|part| f32::from(part) / 255.0));
        if light < 0.12 {
            dark
        } else if light < 0.5 {
            mix(dark, middle, (light - 0.12) / 0.38)
        } else {
            mix(middle, bright, (light - 0.5) / 0.5)
        }
    }

    /// The ordinary room at `u`, `v`.
    fn room(u: f32, v: f32, light: f32) -> [f32; 3] {
        let mut color = if u < 0.95 { BEIGE } else { GREY_WALL };
        if (0.10..0.50).contains(&u) && v > 0.12 {
            // A door, with its grain.
            let grain = 1.0 + 0.06 * (u * 90.0).sin();
            color = WOOD.map(|part| part * grain);
        }
        if u > 1.15 && (0.30..0.36).contains(&v) {
            color = PINE;
        }
        if (1.20..1.70).contains(&u) && (0.45..0.95).contains(&v) {
            color = PEACH;
        }
        if ellipse(u, v, (1.62, 0.22), (0.05, 0.07)) < 0.0 {
            color = LEAF;
        }
        if (1.30..1.33).contains(&u) && (0.24..0.30).contains(&v) {
            color = BOOK;
        }
        let lit = 0.45 + 0.55 * light;
        color.map(|part| part * lit)
    }

    fn wall_at(&self, u: f32, v: f32) -> [f32; 3] {
        let light = self.light(u, v);
        match self.wall {
            Wall::Olive => self.olive(light),
            Wall::Room => Self::room(u, v, light),
        }
    }

    /// The figure at `u`, `v`.
    #[allow(clippy::too_many_lines)]
    fn figure_at(&self, u: f32, v: f32, lines: &[Line], wall: [f32; 3]) -> Seen {
        #[allow(clippy::cast_precision_loss)]
        let pixels = self.height as f32;
        let mut made = ([0.0; 3], 0.0);
        let mut part = Part::Wall;
        let mut put = |color: [f32; 3], alpha: f32, what: Part| {
            over(&mut made, color, alpha);
            if alpha > 0.5 {
                part = what;
            }
        };
        // The arm of the microphone, its cables and its metal parts.
        for line in lines.iter().filter(|line| line.part == Part::Cable) {
            if let Some(apart) = line.apart(u, v) {
                put(BLACK, cover(apart * pixels), Part::Cable);
            }
        }
        let arm = [((1.80, 0.10), (1.36, 0.32)), ((1.36, 0.32), (1.14, 0.55))];
        for (from, to) in arm {
            let alpha = cover((segment(u, v, from, to) - 0.011) * pixels);
            put(BLACK, alpha, Part::Black);
        }
        let head = cover(rounded(u, v, (1.10, 0.61), (0.035, 0.075), 0.03) * pixels);
        put(BLACK, head, Part::Black);
        for joint in [(1.36, 0.32), (1.14, 0.55), (1.60, 0.20)] {
            let alpha = cover(ellipse(u, v, joint, (0.013, 0.013)) * pixels);
            put(CHROME, alpha, Part::Chrome);
        }
        // The headrest: a grey mesh.
        let rest = cover(rounded(u, v, (MIDDLE, 0.46), (0.175, 0.105), 0.05) * pixels);
        #[allow(clippy::cast_possible_truncation)]
        let knot = ((u * 180.0) as i32 + (v * 180.0) as i32) % 2 == 0;
        let mesh = if knot {
            MESH
        } else {
            MESH.map(|part| part * 0.78)
        };
        put(mesh, rest, Part::Grey);
        // The curls, then the hair they come from.
        for line in lines.iter().filter(|line| line.part == Part::Curl) {
            if let Some(apart) = line.apart(u, v) {
                put(HAIR, cover(apart * pixels), Part::Curl);
            }
        }
        // The wall lights the right of the head with its own color.
        let glow = 0.14 * smooth((u - MIDDLE - 0.02) / 0.09);
        let lit = |color: [f32; 3]| mix(color, wall, glow);
        let hair = cover(ellipse(u, v, (MIDDLE, 0.32), (0.125, 0.103)) * pixels);
        put(lit(HAIR), hair, Part::Hair);
        // The top, its hood behind the neck, its strings and its mark.
        let fold = 0.84 + 0.16 * (u * 23.0 + v * 9.0).sin();
        let red = RED.map(|part| part * fold);
        let hood = cover(ellipse(u, v, (MIDDLE, 0.615), (0.175, 0.085)) * pixels);
        put(red.map(|part| part * 0.85), hood, Part::Red);
        let body = cover(rounded(u, v, (MIDDLE, 1.02), (0.37, 0.36), 0.12) * pixels);
        put(red, body, Part::Red);
        for side in [-0.045_f32, 0.045] {
            let from = (MIDDLE + side, 0.68);
            let string = segment(u, v, from, (MIDDLE + side * 1.3, 0.90)) - 0.004;
            put(WHITE, cover(string * pixels), Part::White);
        }
        let mark = cover(rounded(u, v, (MIDDLE + 0.20, 0.86), (0.05, 0.03), 0.008) * pixels);
        put(WHITE, mark, Part::White);
        let neck = cover(rounded(u, v, (MIDDLE, 0.585), (0.045, 0.075), 0.02) * pixels);
        put(lit(SKIN).map(|part| part * 0.85), neck, Part::Skin);
        // The face, darker on the left where the wall is dark.
        let shade = 0.80 + 0.20 * smooth((u - MIDDLE + 0.09) / 0.14);
        let face = cover(ellipse(u, v, (MIDDLE, 0.425), (0.090, 0.118)) * pixels);
        put(lit(SKIN).map(|part| part * shade), face, Part::Skin);
        Seen {
            color: made.0,
            alpha: made.1,
            part,
        }
    }

    /// Film the scene. The figure and the wall are mixed in light, then the
    /// lens blurs them a little: the truth is the figure as the lens saw it.
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn draw(&self) -> Filmed {
        let mut lines = curls();
        lines.extend(cables());
        let (width, height) = (self.width as usize, self.height as usize);
        let count = width * height;
        let pixels = self.height as f32;
        let mut sharp = Vec::with_capacity(count);
        let mut parts = Vec::with_capacity(count);
        let mut light = Vec::with_capacity(count);
        for y in 0..height {
            for x in 0..width {
                let (u, v) = ((x as f32 + 0.5) / pixels, (y as f32 + 0.5) / pixels);
                let wall = self.wall_at(u, v);
                let seen = if self.figure {
                    self.figure_at(u, v, &lines, wall)
                } else {
                    Seen {
                        color: [0.0; 3],
                        alpha: 0.0,
                        part: Part::Wall,
                    }
                };
                let mixed = [0, 1, 2].map(|i| {
                    seen.color[i].powf(2.2) * seen.alpha + wall[i].powf(2.2) * (1.0 - seen.alpha)
                });
                sharp.push([mixed[0], mixed[1], mixed[2], seen.alpha]);
                parts.push(seen.part);
                light.push(self.light(u, v));
            }
        }
        // The soft focus of the lens: 1, 4, 6, 4, 1 each way.
        let soft = blurred(&blurred(&sharp, width, height, 1), width, height, width);
        let clean: Vec<[f32; 3]> = soft
            .iter()
            .map(|p| [0, 1, 2].map(|i| p[i].powf(1.0 / 2.2) * 255.0))
            .collect();
        let truth: Vec<u8> = soft
            .iter()
            .map(|p| {
                // A trace of the blur is nothing, and nearly all is all.
                let alpha = ((p[3] - 0.02) / 0.96).clamp(0.0, 1.0);
                (alpha * 255.0).round() as u8
            })
            .collect();
        let (mut sum, mut seen) = ([0.0_f64; 3], 0.0_f64);
        for (color, truth) in clean.iter().zip(&truth) {
            if *truth == 0 {
                (0..3).for_each(|i| sum[i] += f64::from(color[i]));
                seen += 1.0;
            }
        }
        let mean_screen = sum.map(|part| (part / seen.max(1.0)).round() as u8);
        let mut filmed = Filmed {
            width: self.width,
            height: self.height,
            picture: Picture::from_fn(1, 1, |_, _| [0; 4]),
            truth,
            parts,
            light,
            mean_screen,
            clean,
            noise: self.noise,
            blocks: self.blocks,
        };
        filmed.picture = filmed.frame(1);
        filmed
    }
}

/// `image` blurred along one way with 1, 4, 6, 4, 1: `step` is 1 across and
/// the width down.
fn blurred(image: &[[f32; 4]], width: usize, height: usize, step: usize) -> Vec<[f32; 4]> {
    let weights = [1.0, 4.0, 6.0, 4.0, 1.0_f32];
    let mut made = Vec::with_capacity(image.len());
    for y in 0..height {
        for x in 0..width {
            let (place, last) = if step == 1 {
                (x, width - 1)
            } else {
                (y, height - 1)
            };
            let mut sum = [0.0; 4];
            for (k, weight) in weights.iter().enumerate() {
                let other = (place + k).saturating_sub(2).min(last);
                let at = if step == 1 {
                    y * width + other
                } else {
                    other * width + x
                };
                (0..4).for_each(|i| sum[i] += image[at][i] * weight / 16.0);
            }
            made.push(sum);
        }
    }
    made
}

impl Filmed {
    /// The grain of the sensor at a pixel, in steps of 255: fine grain on each
    /// channel and on all three, blotches of color two pixels wide, and the
    /// error of each 8 x 8 block.
    fn grain(x: u32, y: u32, channel: u32, seed: u32) -> f32 {
        7.0 * noise(x, y, channel, seed)
            + 5.0 * noise(x, y, 3, seed)
            + 5.0 * noise(x / 2, y / 2, channel + 4, seed)
            + 2.5 * noise(x / 8, y / 8, channel + 8, seed)
    }

    /// One frame of the scene: another seed is another frame of it.
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn frame(&self, seed: u32) -> Picture {
        let (width, height) = (self.width, self.height);
        let mut noisy = Vec::with_capacity(self.clean.len());
        for y in 0..height {
            for x in 0..width {
                let clean = self.clean[(y * width + x) as usize];
                noisy.push([0_u32, 1, 2].map(|channel| {
                    // The camera smooths its own grain: half of it is shared
                    // with the pixels around.
                    let own = Self::grain(x, y, channel, seed);
                    let mut around = 0.0;
                    for (dx, dy) in [(0, 1), (1, 0), (2, 1), (1, 2)] {
                        let (nx, ny) = ((x + dx).max(1) - 1, (y + dy).max(1) - 1);
                        around += Self::grain(nx, ny, channel, seed) / 4.0;
                    }
                    clean[channel as usize] + self.noise * (0.5 * own + 0.5 * around)
                }));
            }
        }
        if self.blocks {
            // Each 8 x 8 block is drawn a little toward its own mean.
            let at = |x: u32, y: u32| (y * width + x) as usize;
            for top in (0..height).step_by(8) {
                for left in (0..width).step_by(8) {
                    let (right, bottom) = ((left + 8).min(width), (top + 8).min(height));
                    let mut sum = [0.0; 3];
                    for y in top..bottom {
                        for x in left..right {
                            (0..3).for_each(|i| sum[i] += noisy[at(x, y)][i]);
                        }
                    }
                    let count = ((right - left) * (bottom - top)) as f32;
                    for y in top..bottom {
                        for x in left..right {
                            let pixel = &mut noisy[at(x, y)];
                            (0..3).for_each(|i| pixel[i] += 0.15 * (sum[i] / count - pixel[i]));
                        }
                    }
                }
            }
        }
        Picture::from_fn(width, height, |x, y| {
            let [r, g, b] =
                noisy[(y * width + x) as usize].map(|part| part.round().clamp(0.0, 255.0) as u8);
            [r, g, b, 255]
        })
    }

    /// The pixels that one thing covers in full, or the cores of the thin
    /// lines of that kind.
    #[must_use]
    pub fn where_is(&self, part: Part) -> Vec<bool> {
        let thin = matches!(part, Part::Cable | Part::Curl);
        let least = if thin { 128 } else { 255 };
        let all = self.parts.iter().zip(&self.truth);
        if part == Part::Wall {
            return all.map(|(is, truth)| *is == part && *truth == 0).collect();
        }
        all.map(|(is, truth)| *is == part && *truth >= least)
            .collect()
    }

    /// Every pixel.
    #[must_use]
    pub fn everywhere(&self) -> Vec<bool> {
        vec![true; self.truth.len()]
    }

    /// The wall where nothing hides it, where its light is between two values.
    #[must_use]
    pub fn wall_lit(&self, from: f32, to: f32) -> Vec<bool> {
        let all = self.truth.iter().zip(&self.light);
        all.map(|(truth, light)| *truth == 0 && (from..to).contains(light))
            .collect()
    }
}

/// Percent of the pixels of `which` that `mask` leaves more than 10 % opaque.
#[must_use]
pub fn left(mask: &[u8], which: &[bool]) -> f64 {
    share(mask, which, |alpha| alpha > 25)
}

/// Percent of the pixels of `which` that `mask` keeps more than half opaque.
#[must_use]
pub fn kept(mask: &[u8], which: &[bool]) -> f64 {
    share(mask, which, |alpha| alpha > 127)
}

/// Percent of the pixels of `which` that `mask` makes more than 10 %
/// transparent.
#[must_use]
pub fn holes(mask: &[u8], which: &[bool]) -> f64 {
    share(mask, which, |alpha| alpha < 230)
}

fn share(mask: &[u8], which: &[bool], is: impl Fn(u8) -> bool) -> f64 {
    let all = mask.iter().zip(which).filter(|(_, on)| **on);
    let (sum, count) = all.fold((0.0, 0.0), |(sum, count), (alpha, _)| {
        (sum + f64::from(u8::from(is(*alpha))), count + 1.0)
    });
    if count == 0.0 {
        0.0
    } else {
        100.0 * sum / count
    }
}

/// Percent of the pixels of `which` that stand alone in a mask: on the other
/// side of half opaque from at least seven of the eight pixels around them.
/// Salt and pepper is made of such pixels; an edge, a line or a patch has
/// none. Only the pixels whose eight neighbors are in `which` too are counted.
#[must_use]
pub fn isolated(mask: &[u8], which: &[bool], width: u32, height: u32) -> f64 {
    let (width, height) = (width as usize, height as usize);
    let around = [
        (0, 0),
        (1, 0),
        (2, 0),
        (0, 1),
        (2, 1),
        (0, 2),
        (1, 2),
        (2, 2),
    ];
    let (mut alone, mut all) = (0.0, 0.0);
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let near = |(dx, dy): (usize, usize)| (y + dy - 1) * width + x + dx - 1;
            if !which[y * width + x] || !around.iter().all(|to| which[near(*to)]) {
                continue;
            }
            let own = mask[y * width + x] > 127;
            let others = around.iter().filter(|to| (mask[near(**to)] > 127) != own);
            all += 1.0;
            alone += f64::from(u8::from(others.count() >= 7));
        }
    }
    if all == 0.0 {
        0.0
    } else {
        100.0 * alone / all
    }
}

/// How much of the wall's yellow-green the edge of `part` has in `made`: the
/// mean of green less blue, in steps of 255, over the pixels that the part
/// covers in part and that `made` keeps a quarter opaque or more, less the
/// same mean over the pixels it covers whole. Meant for a part that has as
/// much green as blue: red, grey, white.
#[must_use]
pub fn tint_of_edges(filmed: &Filmed, made: &Picture, part: Part) -> f64 {
    let (mut edge, mut edges, mut core, mut cores) = (0.0, 0.0, 0.0, 0.0);
    let pixels = made.data.as_chunks::<4>().0.iter();
    for ((pixel, truth), is) in pixels.zip(&filmed.truth).zip(&filmed.parts) {
        if *is != part || pixel[3] < 64 {
            continue;
        }
        let tint = f64::from(pixel[1]) - f64::from(pixel[2]);
        if *truth == 255 {
            core += tint;
            cores += 1.0;
        } else if (48..=208).contains(truth) {
            edge += tint;
            edges += 1.0;
        }
    }
    edge / f64::max(edges, 1.0) - core / f64::max(cores, 1.0)
}

/// The mean distance between the colors of two pictures over the pixels of
/// `which`, in steps of 255 a channel.
#[must_use]
pub fn color_apart(a: &Picture, b: &Picture, which: &[bool]) -> f64 {
    let pixels = a
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.data.as_chunks::<4>().0);
    let (sum, count) =
        pixels
            .zip(which)
            .filter(|(_, on)| **on)
            .fold((0.0, 0.0), |(sum, count), ((a, b), _)| {
                let apart: f64 = (0..3).map(|i| f64::from(a[i].abs_diff(b[i]))).sum();
                (sum + apart / 3.0, count + 1.0)
            });
    sum / f64::max(count, 1.0)
}
