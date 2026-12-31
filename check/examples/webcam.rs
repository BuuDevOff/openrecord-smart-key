//! The webcam scenes through the effect, with figures: `cargo run --example
//! webcam -- strength=60`. With `old` among the arguments, version 1.0.0 runs
//! in place of this one. With a folder in `TRY_OUT`, the pictures are written
//! there.
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use resvg::tiny_skia;
    use smart_key_check::scene::score;
    use smart_key_check::webcam::{color_apart, holes, isolated, kept, left, Part, Wall, Webcam};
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
    let tag = if old { "old" } else { "new" };
    let usual = Webcam::new(960, 540);
    let room = Webcam {
        wall: Wall::Room,
        ..usual
    };
    let lit_left = Webcam {
        lit_left: true,
        ..usual
    };
    let grainy = Webcam {
        noise: 1.5,
        ..usual
    };
    let pale = Webcam {
        paint: smart_key_check::webcam::PALE_YELLOWER,
        ..usual
    };
    let scenes = [
        ("pale", pale),
        ("olive", usual),
        ("room", room),
        ("lit-left", lit_left),
        ("grainy", grainy),
    ];
    for (name, scene) in scenes {
        let filmed = scene.draw();
        // Eight frames of the scene, each with its own grain: the last one.
        key.forget();
        let mut made = None;
        for seed in 1..=8 {
            made = Some(key.read(&key.draw(&key.upload(&filmed.frame(seed)), &values)));
        }
        let last = filmed.frame(8);
        let made = made.unwrap();
        let mask = made.alpha();
        let s = score(&mask, &filmed.truth);
        println!(
            "{name} {tag}: mean {:.2} patches {:.2} holes {:.2} edges {:.1} | wall left: dark {:.2} middle {:.2} bright {:.2} | alone: all {:.4} wall {:.4}",
            s.mean,
            s.left,
            s.holes,
            s.edges,
            left(&mask, &filmed.wall_lit(0.0, 0.3)),
            left(&mask, &filmed.wall_lit(0.3, 0.6)),
            left(&mask, &filmed.wall_lit(0.6, 1.1)),
            isolated(&mask, &filmed.everywhere(), 960, 540),
            isolated(&mask, &filmed.where_is(Part::Wall), 960, 540),
        );
        for part in [
            Part::Skin,
            Part::Hair,
            Part::Red,
            Part::White,
            Part::Grey,
            Part::Black,
            Part::Chrome,
            Part::Cable,
            Part::Curl,
        ] {
            let which = filmed.where_is(part);
            println!(
                "  {part:?}: {} pixels, holes {:.2}, kept {:.1}, color moved {:.1}",
                which.iter().filter(|on| **on).count(),
                holes(&mask, &which),
                kept(&mask, &which),
                color_apart(&made, &last, &which),
            );
        }
        save(&last, &format!("{name}-source.png"));
        save(&made, &format!("{name}-{tag}.png"));
        let grey = Picture::from_fn(960, 540, |x, y| {
            let a = made.at(x, y)[3];
            [a, a, a, 255]
        });
        save(&grey, &format!("{name}-{tag}-mask.png"));
        save(
            &key.field(&last, &values),
            &format!("{name}-{tag}-field.png"),
        );
    }
}
