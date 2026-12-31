//! What the effect costs the graphics card, and how far its mask is from the
//! truth: `cargo test --test measure -- --ignored --nocapture`.
#![cfg(windows)]

use smart_key_check::scene::{score, Figure, Scene, Score};
use smart_key_check::{card, SmartKey};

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
        // The card settles first: its first frames at a new size are slower.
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
    let Some(card) = card() else { return };
    let key = SmartKey::new(card);
    let lit = Scene::new(960, 540);
    let scenes = [
        ("Uneven light, folds", "Uneven light", lit),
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

/// How much the mask and the color of the screen move from one frame to the
/// next of a still scene filmed with noise, with the memory and without.
#[test]
#[ignore = "a measurement, not a check"]
fn how_still_it_is() {
    let Some(card) = card() else { return };
    let mut key = SmartKey::new(card);
    let frames: Vec<_> = (1..=12)
        .map(|seed| {
            Scene {
                seed,
                ..Scene::new(960, 540)
            }
            .draw()
            .picture
        })
        .collect();
    for memory in [true, false] {
        key.memory = memory;
        key.forget();
        let mut masks = Vec::new();
        let mut fields = Vec::new();
        for frame in &frames {
            masks.push(key.read(&key.draw(&key.upload(frame), &[("mask", "true")])));
            fields.push(if memory {
                key.remembered().unwrap()
            } else {
                key.field(frame, &[])
            });
        }
        let apart = |all: &[smart_key_check::Picture]| {
            let pairs = all[6..].windows(2);
            let (sum, count) = pairs.fold((0.0, 0.0), |(sum, count), pair| {
                let moved = pair[0].data.iter().zip(&pair[1].data);
                let moved: f64 = moved.map(|(a, b)| f64::from(a.abs_diff(*b))).sum();
                #[allow(clippy::cast_precision_loss)]
                (sum + moved, count + pair[0].data.len() as f64)
            });
            sum / count
        };
        println!(
            "memory {memory}: the mask moves by {:.4} of 255 a pixel, the color of the screen by {:.4}",
            apart(&masks),
            apart(&fields)
        );
    }
}
