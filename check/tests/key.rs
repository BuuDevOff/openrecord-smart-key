//! The key, pixel by pixel, on the software device and on the card. Every
//! picture is drawn in `scene.rs`: the truth of each mask is known.
#![cfg(windows)]

use openrecord_plugins::card_effect::CardEffect;
use smart_key_check::scene::{score, Drawn, Figure, Scene};
use smart_key_check::{card, plugin, software, Picture, SmartKey};

const WIDTH: u32 = 960;
const HEIGHT: u32 = 540;

fn read(name: &str) -> String {
    std::fs::read_to_string(plugin().join(name)).unwrap()
}

/// The card when there is one: the software device is slow, and the tests
/// that draw many pictures keep to one device.
fn one() -> SmartKey {
    SmartKey::new(card().unwrap_or_else(software))
}

fn preset(key: &SmartKey, english: &str) -> Vec<(String, String)> {
    let all = key.presets();
    let found = all.into_iter().find(|(name, _)| name == english);
    found.unwrap_or_else(|| panic!("no preset {english}")).1
}

fn borrowed(values: &[(String, String)]) -> Vec<(&str, &str)> {
    let all = values.iter();
    all.map(|(key, value)| (key.as_str(), value.as_str()))
        .collect()
}

/// The mean of `of` over the pixels where `which` holds.
fn mean_where(which: &[bool], of: impl Fn(usize) -> f64) -> f64 {
    let all = which.iter().enumerate().filter(|(_, on)| **on);
    let (sum, count) = all.fold((0.0, 0.0), |(sum, count), (at, _)| {
        (sum + of(at), count + 1.0)
    });
    sum / count
}

/// How much greener than red or blue a pixel is, in steps of 255.
fn green_over(picture: &Picture, at: usize) -> f64 {
    let [r, g, b] = [0, 1, 2].map(|i| f64::from(picture.data[at * 4 + i]));
    g - r.max(b)
}

/// OpenRecord's own reader takes the description and the shaders.
#[test]
fn openrecord_reads_the_effect() {
    let read = CardEffect::read(read("effect.json").as_bytes(), |path| {
        std::fs::read(plugin().join(path)).ok()
    });
    let read = read.expect("a rule is broken");
    assert_eq!(read.description.passes.len(), 12);
    assert_eq!(read.description.settings.len(), 8);
    assert_eq!(read.description.remembers, Some(11));
    assert_eq!(read.description.presets.len(), 5);
}

/// The shaders read the settings by their place: the places are those of
/// `effect.json`.
#[test]
fn the_shaders_and_the_description_agree() {
    let key = SmartKey::new(software());
    let keys: Vec<&str> = key
        .settings()
        .iter()
        .map(|s| s["key"].as_str().unwrap())
        .collect();
    let wanted = [
        "screen", "color", "strength", "softness", "spill", "shadows", "clean-up", "mask",
    ];
    assert_eq!(keys, wanted);
    let options = key.settings()[0]["control"]["options"].as_array().unwrap();
    let options: Vec<&str> = options
        .iter()
        .map(|o| o["value"].as_str().unwrap())
        .collect();
    assert_eq!(options, ["auto", "green", "blue", "picked"]);
    let vote = read("vote.wgsl");
    assert!(vote.contains(
        "const AUTO: i32 = 0; const GREEN: i32 = 1; const BLUE: i32 = 2; const PICKED: i32 = 3;"
    ));
    // The fill passes count from the fifth pass, and the key reads the frame
    // before from its own place.
    let passes: Vec<String> = serde_json::from_str::<serde_json::Value>(&read("effect.json"))
        .unwrap()["passes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pass| pass["shader"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        passes[..4],
        ["coarse.wgsl", "vote.wgsl", "quarter.wgsl", "sixteenth.wgsl"]
    );
    assert_eq!(passes[4..9], ["fill.wgsl"; 5]);
    assert!(read("fill.wgsl").contains("let turn = i32(pass_index()) - 4;"));
    assert_eq!(passes[9..], ["field.wgsl", "near.wgsl", "key.wgsl"]);
}

/// Every preset names settings that exist, with values in their bounds, and
/// every text is in English and in French.
#[test]
fn the_presets_and_the_texts_are_whole() {
    let key = SmartKey::new(software());
    let source = Scene {
        figure: Figure::None,
        ..Scene::new(64, 36)
    }
    .draw()
    .picture;
    for (name, values) in key.presets() {
        let made = key.run(&source, &borrowed(&values));
        assert_eq!((made.width, made.height), (64, 36), "{name}");
    }
    let description: serde_json::Value = serde_json::from_str(&read("effect.json")).unwrap();
    let mut labels = Vec::new();
    for setting in description["settings"].as_array().unwrap() {
        labels.push(&setting["label"]);
        let options = setting["control"]["options"].as_array();
        labels.extend(options.into_iter().flatten().map(|option| &option["label"]));
    }
    labels.extend(
        description["presets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| &p["label"]),
    );
    for label in labels {
        assert!(
            label["en"].as_str().is_some_and(|text| !text.is_empty()),
            "{label}"
        );
        assert!(
            label["fr"].as_str().is_some_and(|text| !text.is_empty()),
            "{label}"
        );
    }
}

/// A screen of one color and one light, without noise: all of it goes, all of
/// the figure stays.
#[test]
fn an_even_screen_goes_and_the_figure_stays() {
    for key in SmartKey::all() {
        for blue in [false, true] {
            let scene = Scene {
                blue,
                uneven: false,
                folds: false,
                noise: 0.0,
                ..Scene::new(WIDTH, HEIGHT)
            };
            let drawn = scene.draw();
            let made = score(&key.run(&drawn.picture, &[]).alpha(), &drawn.truth);
            assert!(
                made.left == 0.0 && made.holes == 0.0,
                "blue {blue}: {made:?}"
            );
        }
    }
}

/// The scene with every fault, untouched settings: no patch is left of the
/// screen and no hole is made in the figure, on both devices.
#[test]
fn a_badly_lit_screen_leaves_no_patch() {
    let drawn = Scene::new(WIDTH, HEIGHT).draw();
    for key in SmartKey::all() {
        let made = score(&key.run(&drawn.picture, &[]).alpha(), &drawn.truth);
        assert!(made.left <= 0.05, "{made:?}");
        assert!(made.holes <= 0.05, "{made:?}");
        assert!(made.mean <= 0.15, "{made:?}");
    }
}

/// Against one color for the whole picture, the mean color of the screen:
/// with the same settings, the color of each place leaves far fewer patches.
/// Even with the best settings one color can be given, knowing the truth, it
/// stays farther from it.
#[test]
fn the_color_of_each_place_does_more_than_one_color() {
    let key = one();
    let drawn = Scene::new(WIDTH, HEIGHT).draw();
    let of = |mask: &Picture| score(&mask.alpha(), &drawn.truth);
    let smart = of(&key.run(&drawn.picture, &[]));
    let known = (drawn.mean_screen, drawn.truth.as_slice());
    // The same key with one color: untouched, then at its best.
    let untouched = of(&key.plain(&drawn.picture, drawn.mean_screen, &[]));
    assert!(
        untouched.left >= 5.0 && smart.left <= 0.05,
        "{smart:?} {untouched:?}"
    );
    let same = of(&key.best_plain(&drawn.picture, known, &[]).1);
    assert!(
        smart.mean < same.mean && smart.edges < same.edges,
        "{smart:?} {same:?}"
    );
    // A key that does not follow the light either: what a plain key is.
    let plain = [("shadows", "true"), ("clean-up", "0")];
    let plain = of(&key.best_plain(&drawn.picture, known, &plain).1);
    assert!(smart.mean * 20.0 < plain.mean, "{smart:?} {plain:?}");
}

/// Folds are narrower than a cell of the field: the key still takes them for
/// the screen. With the shadows kept, they stay as shadows.
#[test]
fn folds_go_unless_shadows_are_kept() {
    let scene = Scene {
        uneven: false,
        figure: Figure::None,
        ..Scene::new(WIDTH, HEIGHT)
    };
    let drawn = scene.draw();
    for key in SmartKey::all() {
        let gone = score(&key.run(&drawn.picture, &[]).alpha(), &drawn.truth);
        assert!(gone.left <= 0.02, "{gone:?}");
        let kept = score(
            &key.run(&drawn.picture, &[("shadows", "true")]).alpha(),
            &drawn.truth,
        );
        assert!(kept.left >= 0.5, "{kept:?}");
    }
}

/// A dark room: the preset made for it removes the screen where it still has
/// a color, and leaves the figure whole but for the cores of its strands.
#[test]
fn a_dark_room_with_its_preset() {
    let key = one();
    let scene = Scene {
        light: 0.35,
        noise: 3.0,
        ..Scene::new(WIDTH, HEIGHT)
    };
    let drawn = scene.draw();
    let values = preset(&key, "Dark room");
    let made = score(
        &key.run(&drawn.picture, &borrowed(&values)).alpha(),
        &drawn.truth,
    );
    assert!(made.left <= 1.2, "{made:?}");
    assert!(made.holes <= 0.5, "{made:?}");
}

#[test]
fn a_wrinkled_screen_with_its_preset() {
    let key = one();
    let drawn = Scene::new(WIDTH, HEIGHT).draw();
    let values = preset(&key, "Wrinkled screen");
    let made = score(
        &key.run(&drawn.picture, &borrowed(&values)).alpha(),
        &drawn.truth,
    );
    assert!(made.left <= 0.02 && made.mean <= 0.2, "{made:?}");
}

#[test]
fn a_blue_screen_with_its_preset() {
    for key in SmartKey::all() {
        let drawn = Scene {
            blue: true,
            ..Scene::new(WIDTH, HEIGHT)
        }
        .draw();
        let values = preset(&key, "Blue screen");
        let made = score(
            &key.run(&drawn.picture, &borrowed(&values)).alpha(),
            &drawn.truth,
        );
        assert!(made.left <= 0.1 && made.holes <= 0.1, "{made:?}");
    }
}

/// Automatic: the whole picture says what color the screen is, so a blue top
/// in front of a green screen stays, and a blue screen goes.
#[test]
fn automatic_finds_the_color_of_the_screen() {
    for key in SmartKey::all() {
        let drawn = Scene {
            figure: Figure::BlueTop,
            ..Scene::new(WIDTH, HEIGHT)
        }
        .draw();
        let made = score(&key.run(&drawn.picture, &[]).alpha(), &drawn.truth);
        assert!(made.left <= 0.05 && made.holes <= 0.1, "blue top: {made:?}");
        let drawn = Scene {
            blue: true,
            ..Scene::new(WIDTH, HEIGHT)
        }
        .draw();
        let made = score(&key.run(&drawn.picture, &[]).alpha(), &drawn.truth);
        assert!(
            made.left <= 0.1 && made.holes <= 0.1,
            "blue screen: {made:?}"
        );
    }
}

/// A color picked: the green of the screen removes it, and a magenta, which
/// the picture does not have, removes nothing.
#[test]
fn a_picked_color() {
    let key = one();
    let drawn = Scene::new(WIDTH, HEIGHT).draw();
    let green = [("screen", "picked"), ("color", "#2fb146ff")];
    let made = score(&key.run(&drawn.picture, &green).alpha(), &drawn.truth);
    assert!(made.left <= 0.05 && made.holes <= 0.05, "{made:?}");
    let magenta = [("screen", "picked"), ("color", "#ff00ffff")];
    assert_eq!(key.run(&drawn.picture, &magenta), drawn.picture);
}

/// A figure half as wide as the picture: the color of the screen is still
/// found behind its middle, from the screen on both sides.
#[test]
fn the_screen_is_found_behind_a_wide_figure() {
    for key in SmartKey::all() {
        let drawn = Scene {
            figure: Figure::Wide,
            ..Scene::new(WIDTH, HEIGHT)
        }
        .draw();
        let field = key.field(&drawn.picture, &[]);
        assert_eq!((field.width, field.height), (60, 34));
        for y in 0..field.height {
            for x in 0..field.width {
                let [r, g, b, a] = field.at(x, y);
                assert!(
                    a == 255 && g > r + 8 && g > b + 8,
                    "{x} {y}: {:?}",
                    field.at(x, y)
                );
            }
        }
        let made = score(&key.run(&drawn.picture, &[]).alpha(), &drawn.truth);
        assert!(made.left <= 0.05 && made.holes <= 0.05, "{made:?}");
    }
}

/// Thin strands of dark hair are still there, and thinner than drawn: the
/// figures are in the README.
#[test]
fn thin_strands_stay() {
    for key in SmartKey::all() {
        let drawn = Scene::new(WIDTH, HEIGHT).draw();
        let mask = key.run(&drawn.picture, &[]).alpha();
        let full: Vec<bool> = (0..mask.len())
            .map(|at| drawn.strands[at] && drawn.truth[at] > 200)
            .collect();
        let kept = mean_where(&full, |at| f64::from(u8::from(mask[at] > 127)));
        assert!(kept >= 0.9, "{kept}");
        let apart = mean_where(&drawn.strands, |at| {
            f64::from(mask[at].abs_diff(drawn.truth[at])) / 255.0
        });
        let there = mean_where(&drawn.strands, |at| f64::from(drawn.truth[at]) / 255.0);
        assert!(apart / there <= 0.25, "{}", apart / there);
    }
}

/// The reflection of the screen on the figure stays opaque and loses its
/// green; with the spill removal at 0 it keeps it.
#[test]
fn the_reflection_of_the_screen_turns_neutral() {
    for key in SmartKey::all() {
        let drawn = reflected();
        let before = mean_where(&drawn.reflection, |at| green_over(&drawn.picture, at));
        let made = key.run(&drawn.picture, &[]);
        let alpha = mean_where(&drawn.reflection, |at| f64::from(made.data[at * 4 + 3]));
        let after = mean_where(&drawn.reflection, |at| green_over(&made, at));
        let left = key.run(&drawn.picture, &[("spill", "0")]);
        let with = mean_where(&drawn.reflection, |at| green_over(&left, at));
        assert!(before >= 25.0, "{before}");
        assert!(alpha >= 254.0, "{alpha}");
        assert!(after <= 3.0, "{after}");
        assert!((with - before).abs() <= 1.0, "{with} {before}");
    }
}

fn reflected() -> Drawn {
    Scene::new(WIDTH, HEIGHT).draw()
}

/// A picture with no screen comes back as it is: nothing is keyed when no
/// screen is found. An ordinary room is in `webcam.rs`.
#[test]
fn a_picture_without_a_screen_is_left_alone() {
    let source = Picture::from_fn(320, 180, |x, y| {
        let grey = u8::try_from(40 + x / 2).unwrap();
        if (100..200).contains(&x) && (50..120).contains(&y) {
            [200, 60, 50, 255]
        } else {
            [grey, grey, grey, 255]
        }
    });
    for key in SmartKey::all() {
        assert_eq!(key.run(&source, &[]), source);
        let mask = key.run(&source, &[("mask", "true")]);
        assert!(mask.data.iter().all(|part| *part == 255));
    }
}

/// The mask view is the alpha of the picture, in grey and opaque.
#[test]
fn the_mask_is_shown() {
    for key in SmartKey::all() {
        let drawn = Scene::new(WIDTH, HEIGHT).draw();
        let made = key.run(&drawn.picture, &[]);
        let mask = key.run(&drawn.picture, &[("mask", "true")]);
        for (shown, pixel) in mask
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .zip(made.data.as_chunks::<4>().0)
        {
            assert_eq!(shown[3], 255);
            assert!(shown[0] == shown[1] && shown[1] == shown[2]);
            assert!(shown[0].abs_diff(pixel[3]) <= 1, "{shown:?} {pixel:?}");
        }
    }
}

/// What is transparent in the source stays so, and a source of any size is
/// keyed: sizes that 16 does not divide too.
#[test]
fn transparent_parts_and_odd_sizes() {
    for key in SmartKey::all() {
        for (width, height) in [(333, 187), (641, 359), (130, 70)] {
            let scene = Scene {
                noise: 0.0,
                figure: Figure::None,
                folds: false,
                uneven: false,
                ..Scene::new(width, height)
            };
            let mut source = scene.draw().picture;
            // A transparent band, and a grey box that must stay.
            for y in 0..height {
                for x in 0..width {
                    let at = ((y * width + x) * 4) as usize;
                    if x < 10 {
                        source.data[at + 3] = 0;
                    } else if (40..80).contains(&x) && (20..50).contains(&y) {
                        source.data[at..at + 3].copy_from_slice(&[150, 150, 150]);
                    }
                }
            }
            let made = key.run(&source, &[]);
            for y in 0..height {
                for x in 0..width {
                    let alpha = made.at(x, y)[3];
                    let inside = (42..78).contains(&x) && (22..48).contains(&y);
                    let outside = !((38..82).contains(&x) && (18..52).contains(&y));
                    assert!(!inside || alpha == 255, "{width} {x} {y}: {alpha}");
                    assert!(!outside || alpha == 0, "{width} {x} {y}: {alpha}");
                }
            }
        }
    }
}

/// Percent of the pixels the figure covers in part whose mask moves by more
/// than 16 steps of 255 from one frame to the next, over the last frames.
fn edges_that_move(key: &SmartKey, frames: &[Drawn]) -> f64 {
    key.forget();
    let masks: Vec<Vec<u8>> = frames
        .iter()
        .map(|frame| {
            key.read(&key.draw(&key.upload(&frame.picture), &[]))
                .alpha()
        })
        .collect();
    let (mut moved, mut edges) = (0.0, 0.0);
    for pair in masks[5..].windows(2) {
        for ((a, b), truth) in pair[0].iter().zip(&pair[1]).zip(&frames[0].truth) {
            if (1..255).contains(truth) {
                edges += 1.0;
                moved += f64::from(u8::from(a.abs_diff(*b) > 16));
            }
        }
    }
    100.0 * moved / edges
}

/// A still scene filmed with noise: with the memory of the frame before, the
/// edges of the mask move far less from frame to frame than without.
#[test]
fn a_still_scene_does_not_flicker() {
    for mut key in SmartKey::all() {
        let frames: Vec<Drawn> = (1..=10)
            .map(|seed| {
                Scene {
                    seed,
                    ..Scene::new(WIDTH, HEIGHT)
                }
                .draw()
            })
            .collect();
        key.memory = true;
        let with = edges_that_move(&key, &frames);
        key.memory = false;
        let without = edges_that_move(&key, &frames);
        assert!(with <= 1.0 && without >= 5.0 * with, "{with} {without}");
        // The memory does not cost the mask its truth.
        key.memory = true;
        key.forget();
        let mut last = None;
        for frame in &frames {
            last = Some(key.read(&key.draw(&key.upload(&frame.picture), &[])));
        }
        let made = score(&last.unwrap().alpha(), &frames[9].truth);
        assert!(
            made.left <= 0.05 && made.holes <= 0.05 && made.mean <= 0.15,
            "{made:?}"
        );
    }
}

/// The figure moves across the picture, 12 pixels a frame: the mask follows it
/// at once, and nothing of where it was is left.
#[test]
fn a_figure_that_moves_leaves_no_ghost() {
    for key in SmartKey::all() {
        key.forget();
        let mut made = None;
        let mut truth = Vec::new();
        for step in 0..8_u8 {
            let scene = Scene {
                moved: -0.2 + 0.0222 * f32::from(step),
                seed: u32::from(step) + 1,
                ..Scene::new(WIDTH, HEIGHT)
            };
            let drawn = scene.draw();
            made = Some(key.read(&key.draw(&key.upload(&drawn.picture), &[])));
            truth = drawn.truth;
        }
        let made = score(&made.unwrap().alpha(), &truth);
        assert!(
            made.left <= 0.05 && made.holes <= 0.05 && made.mean <= 0.2,
            "{made:?}"
        );
    }
}

/// At 3840 x 2160 the reach of each pass grows with the picture: the same
/// scene gives the same result.
#[test]
fn a_large_picture() {
    let Some(card) = card() else { return };
    let key = SmartKey::new(card);
    let drawn = Scene {
        figure: Figure::Wide,
        ..Scene::new(3840, 2160)
    }
    .draw();
    let made = score(&key.run(&drawn.picture, &[]).alpha(), &drawn.truth);
    assert!(made.left <= 0.05 && made.holes <= 0.05, "{made:?}");
}
