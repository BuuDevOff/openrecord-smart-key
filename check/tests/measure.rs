//! What the effect costs the graphics card, and how far its mask is from the
//! truth: `cargo test --test measure -- --ignored --nocapture`.
#![cfg(windows)]

use smart_key_check::scene::{score, Figure, Scene, Score};
use smart_key_check::webcam::{
    holes, isolated, kept, left, Part, Wall, Webcam, PALE_GREENER, PALE_YELLOWER,
};
use smart_key_check::{card, first_version, plugin, software, SmartKey};

#[test]
#[ignore = "a measurement, not a check"]
fn how_long_it_takes() {
    let Some(card) = card() else { return };
    println!("{}", card.adapter().description);
    let key = SmartKey::new(card);
    let cases: [(&str, &[(&str, &str)]); 4] = [
        ("untouched settings", &[]),
        ("clean-up at 0", &[("clean-up", "0")]),
        (
            "clean-up at 0, shadows kept",
            &[("clean-up", "0"), ("shadows", "true")],
        ),
        ("the mask shown", &[("mask", "true")]),
    ];
    for (width, height) in [(1920, 1080), (2560, 1440), (3840, 2160)] {
        let source = key.upload(&Scene::new(width, height).draw().picture);
        // Frames drawn before those that count.
        let _ = key.time(&source, &[], 120);
        for (name, values) in cases {
            // Three times: the middle of 60 frames each.
            let times: Vec<String> = (0..3)
                .map(|_| {
                    format!(
                        "{:.3}",
                        key.time(&source, values, 60).as_secs_f64() * 1000.0
                    )
                })
                .collect();
            println!("{width} x {height} {name}: {} ms", times.join(" "));
        }
        let passes = key.time_passes(&source, &[], 60);
        let passes: Vec<String> = passes
            .iter()
            .map(|t| format!("{:.3}", t.as_secs_f64() * 1000.0))
            .collect();
        println!("{width} x {height} each pass: {}", passes.join(" "));
    }
}

fn line(name: &str, made: Score) {
    println!(
        "| {name} | {:.2} | {:.2} | {:.2} | {:.1} |",
        made.mean, made.left, made.holes, made.edges
    );
}

/// The mask against the truth, for each drawn scene: this effect, the same key
/// with one color for the whole picture, and a key that does not follow the
/// light either. The two keys of one color have their best settings.
#[test]
#[ignore = "a measurement, not a check"]
fn how_far_from_the_truth() {
    let key = SmartKey::new(card().unwrap_or_else(software));
    let lit = Scene::new(960, 540);
    let scenes = [
        (
            "Uneven light that changes the color too, folds",
            "Uneven light",
            lit,
        ),
        (
            "Uneven light that changes the brightness only, folds",
            "Uneven light",
            Scene {
                tinted: false,
                ..lit
            },
        ),
        (
            "Dark room",
            "Dark room",
            Scene {
                light: 0.35,
                noise: 3.0,
                ..lit
            },
        ),
        (
            "Folds alone",
            "Wrinkled screen",
            Scene {
                uneven: false,
                ..lit
            },
        ),
        ("Blue screen", "Blue screen", Scene { blue: true, ..lit }),
        (
            "Even light, no fold",
            "Uneven light",
            Scene {
                uneven: false,
                folds: false,
                ..lit
            },
        ),
        (
            "Wide figure",
            "Uneven light",
            Scene {
                figure: Figure::Wide,
                ..lit
            },
        ),
    ];
    println!("| | mean | patches | holes | edges |");
    for (name, preset, scene) in scenes {
        let drawn = scene.draw();
        let known = (drawn.mean_screen, drawn.truth.as_slice());
        println!("| **{name}** | | | | |");
        let untouched = score(&key.run(&drawn.picture, &[]).alpha(), &drawn.truth);
        line("OR Smart Key, untouched", untouched);
        if preset != "Uneven light" {
            let values = key
                .presets()
                .into_iter()
                .find(|(n, _)| n == preset)
                .unwrap()
                .1;
            let values: Vec<(&str, &str)> = values
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();
            let made = score(&key.run(&drawn.picture, &values).alpha(), &drawn.truth);
            line(&format!("OR Smart Key, preset {preset}"), made);
        }
        let (set, best) = key.best_smart(&drawn.picture, &drawn.truth, &[]);
        line(
            &format!("OR Smart Key, its best ({set})"),
            score(&best.alpha(), &drawn.truth),
        );
        let same = key.plain(&drawn.picture, drawn.mean_screen, &[]);
        line(
            "same key, one color, untouched",
            score(&same.alpha(), &drawn.truth),
        );
        let (set, same) = key.best_plain(&drawn.picture, known, &[]);
        line(
            &format!("same key, one color ({set})"),
            score(&same.alpha(), &drawn.truth),
        );
        let plain = [("shadows", "true"), ("clean-up", "0")];
        let (set, plain) = key.best_plain(&drawn.picture, known, &plain);
        line(
            &format!("plain key, one color ({set})"),
            score(&plain.alpha(), &drawn.truth),
        );
    }
}

/// The webcam scenes, an olive wall with little light and a room with no
/// screen, through version 1.0.0 and through this one, at untouched settings:
/// the eighth frame, each frame with its own grain.
#[test]
#[ignore = "a measurement, not a check"]
fn how_far_on_a_webcam() {
    let usual = Webcam::new(960, 540);
    let scenes = [
        ("Olive wall", usual),
        (
            "Olive wall, more light on its left",
            Webcam {
                lit_left: true,
                ..usual
            },
        ),
        (
            "Olive wall, half as much grain again",
            Webcam {
                noise: 1.5,
                ..usual
            },
        ),
        ("Olive wall, 1920 x 1080", Webcam::new(1920, 1080)),
        (
            "Paler olive wall, yellower",
            Webcam {
                paint: PALE_YELLOWER,
                ..usual
            },
        ),
        (
            "Paler olive wall, greener",
            Webcam {
                paint: PALE_GREENER,
                ..usual
            },
        ),
        (
            "Paler olive wall, greener, more light on its left",
            Webcam {
                paint: PALE_GREENER,
                lit_left: true,
                ..usual
            },
        ),
        (
            "Room with no screen",
            Webcam {
                wall: Wall::Room,
                ..usual
            },
        ),
    ];
    println!("| | wall left | dark part | bright part | alone | holes | cables | curls |");
    for (name, scene) in scenes {
        let filmed = scene.draw();
        println!("| **{name}** | | | | | | | |");
        for (version, folder) in [("1.0.0", first_version()), ("1.0.1", plugin())] {
            let key = SmartKey::of(card().unwrap_or_else(software), &folder);
            let mut mask = Vec::new();
            for seed in 1..=8 {
                mask = key
                    .read(&key.draw(&key.upload(&filmed.frame(seed)), &[]))
                    .alpha();
            }
            let wall = filmed.where_is(Part::Wall);
            let whole = [
                Part::Skin,
                Part::Red,
                Part::White,
                Part::Grey,
                Part::Black,
                Part::Chrome,
                Part::Hair,
            ];
            let mut subject = vec![false; wall.len()];
            for part in whole {
                for (all, one) in subject.iter_mut().zip(filmed.where_is(part)) {
                    *all |= one;
                }
            }
            println!(
                "| {version} | {:.2} | {:.2} | {:.2} | {:.4} | {:.2} | {:.0} | {:.0} |",
                left(&mask, &wall),
                left(&mask, &filmed.wall_lit(0.0, 0.3)),
                left(&mask, &filmed.wall_lit(0.6, 1.1)),
                isolated(&mask, &wall, scene.width, scene.height),
                holes(&mask, &subject),
                kept(&mask, &filmed.where_is(Part::Cable)),
                kept(&mask, &filmed.where_is(Part::Curl)),
            );
        }
    }
}

/// How much the mask moves from one frame to the next of a still scene filmed
/// with noise, with the memory and without, and where the pixels that move by
/// more than 16 steps of 255 are.
#[test]
#[ignore = "a measurement, not a check"]
fn how_still_it_is() {
    let mut key = SmartKey::new(card().unwrap_or_else(software));
    let lit = Scene::new(960, 540);
    let dark = key
        .presets()
        .into_iter()
        .find(|(n, _)| n == "Dark room")
        .unwrap()
        .1;
    let dark: Vec<(&str, &str)> = dark.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    for (name, scene, values) in [
        ("lit, untouched", lit, Vec::new()),
        (
            "dark room, untouched",
            Scene {
                light: 0.35,
                noise: 3.0,
                ..lit
            },
            Vec::new(),
        ),
        (
            "dark room, preset Dark room",
            Scene {
                light: 0.35,
                noise: 3.0,
                ..lit
            },
            dark,
        ),
    ] {
        let truth = scene.draw().truth;
        let frames: Vec<_> = (1..=12)
            .map(|seed| Scene { seed, ..scene }.draw().picture)
            .collect();
        for memory in [true, false] {
            key.memory = memory;
            key.forget();
            let mut masks = Vec::new();
            for frame in &frames {
                masks.push(key.read(&key.draw(&key.upload(frame), &values)).alpha());
            }
            let apart = |all: &[Vec<u8>]| {
                let pairs = all[6..].windows(2);
                let (sum, count) = pairs.fold((0.0, 0.0), |(sum, count), pair| {
                    let moved = pair[0].iter().zip(&pair[1]);
                    let moved: f64 = moved.map(|(a, b)| f64::from(a.abs_diff(*b))).sum();
                    #[allow(clippy::cast_precision_loss)]
                    (sum + moved, count + pair[0].len() as f64)
                });
                sum / count
            };
            // Pixels that move by more than 16, by what they are: screen,
            // figure, edge. In percent of each kind, a pair of frames.
            let mut jumps = [0.0_f64; 3];
            let mut kinds = [0.0_f64; 3];
            for pair in masks[6..].windows(2) {
                for ((a, b), truth) in pair[0].iter().zip(&pair[1]).zip(&truth) {
                    let kind = match truth {
                        0 => 0,
                        255 => 1,
                        _ => 2,
                    };
                    kinds[kind] += 1.0;
                    jumps[kind] += f64::from(u8::from(a.abs_diff(*b) > 16));
                }
            }
            let [screen, figure, edge] = [0, 1, 2].map(|kind| 100.0 * jumps[kind] / kinds[kind]);
            println!(
                "{name}, memory {memory}: the mask moves by {:.4} of 255 a pixel; more than 16: {screen:.4} % of the screen, {figure:.4} % of the figure, {edge:.2} % of the edges",
                apart(&masks)
            );
        }
    }
}
