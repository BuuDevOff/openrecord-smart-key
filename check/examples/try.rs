//! Prints how far the mask is from the truth, for settings given as
//! `key=value`: `cargo run --example try -- strength=60`. `blue` among them
//! makes the screen blue, `folds` leaves the folds alone on it, and `old` runs
//! version 1.0.0. With a folder in `TRY_OUT`, the masks are written there.
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use resvg::tiny_skia;
    use smart_key_check::scene::{score, Scene};
    use smart_key_check::{card, first_version, plugin, software, Picture, SmartKey};
    let args: Vec<String> = std::env::args().skip(1).collect();
    let values: Vec<(&str, &str)> = args.iter().filter_map(|a| a.split_once('=')).collect();
    let old = args.iter().any(|a| a == "old");
    let folder = if old { first_version() } else { plugin() };
    let key = SmartKey::of(card().unwrap_or_else(software), &folder);
    let save = |picture: &Picture, name: &str| {
        let Some(folder) = std::env::var_os("TRY_OUT") else {
            return;
        };
        let mut out = tiny_skia::Pixmap::new(picture.width, picture.height).unwrap();
        for (to, from) in out
            .pixels_mut()
            .iter_mut()
            .zip(picture.data.as_chunks::<4>().0)
        {
            *to = tiny_skia::ColorU8::from_rgba(from[0], from[1], from[2], from[3]).premultiply();
        }
        out.save_png(std::path::Path::new(&folder).join(name))
            .unwrap();
    };
    let mut scene = Scene::new(960, 540);
    scene.blue = args.iter().any(|a| a == "blue");
    if args.iter().any(|a| a == "folds") {
        scene.uneven = false;
        scene.figure = smart_key_check::scene::Figure::None;
    }
    for dark in [false, true] {
        if dark {
            scene.light = 0.35;
            scene.noise = 3.0;
        }
        let drawn = scene.draw();
        let smart = key.run(&drawn.picture, &values);
        let strands = |mask: &[u8]| {
            let all = mask.iter().zip(&drawn.truth).zip(&drawn.strands);
            let (sum, count) = all
                .filter(|(_, strand)| **strand)
                .fold((0.0, 0.0), |(s, c), ((m, t), _)| {
                    (s + f64::from(m.abs_diff(*t)), c + f64::from(*t))
                });
            100.0 * sum / count
        };
        let s = score(&smart.alpha(), &drawn.truth);
        println!(
            "dark {dark} smart {s:.3?} strands {:.1}",
            strands(&smart.alpha())
        );
        let plain = key.plain(&drawn.picture, drawn.mean_screen, &values);
        let s = score(&plain.alpha(), &drawn.truth);
        println!(
            "dark {dark} plain {s:.2?} strands {:.1}",
            strands(&plain.alpha())
        );
        save(&drawn.picture, &format!("source-{dark}.png"));
        save(&smart, &format!("smart-{dark}.png"));
        save(&plain, &format!("plain-{dark}.png"));
        save(
            &key.field(&drawn.picture, &values),
            &format!("field-{dark}.png"),
        );
        let mut with_mask = values.clone();
        with_mask.push(("mask", "true"));
        save(
            &key.run(&drawn.picture, &with_mask),
            &format!("mask-{dark}.png"),
        );
    }
}
