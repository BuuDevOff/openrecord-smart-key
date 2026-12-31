//! A webcam with little light in front of an olive wall, which version 1.0.0
//! did not key, and an ordinary room with no screen. Every picture is drawn in
//! `webcam.rs`: none is a photograph.
#![cfg(windows)]

use smart_key_check::scene::score;
use smart_key_check::webcam::{
    color_apart, holes, isolated, kept, left, tint_of_edges, Filmed, Part, Wall, Webcam,
    PALE_GREENER, PALE_YELLOWER,
};
use smart_key_check::{card, first_version, software, Picture, SmartKey};

const WIDTH: u32 = 960;
const HEIGHT: u32 = 540;

/// The wall as filmed, and the same with a little more light on its left.
fn walls() -> [Filmed; 2] {
    let usual = Webcam::new(WIDTH, HEIGHT);
    let lit_left = Webcam {
        lit_left: true,
        ..usual
    };
    [usual.draw(), lit_left.draw()]
}

/// Eight frames of a scene through the effect, each with its own grain, as a
/// camera gives them: the last frame, and what the effect made of it.
fn filmed_through(key: &SmartKey, filmed: &Filmed, values: &[(&str, &str)]) -> (Picture, Picture) {
    key.forget();
    let mut made = None;
    for seed in 1..=8 {
        made = Some(key.read(&key.draw(&key.upload(&filmed.frame(seed)), values)));
    }
    key.forget();
    (filmed.frame(8), made.unwrap())
}

/// Version 1.0.0 looked for a green: it left more than a quarter of this wall,
/// half of its bright part, and what it removed it removed in salt and pepper.
#[test]
fn the_first_version_left_the_olive_wall() {
    let old = SmartKey::of(card().unwrap_or_else(software), &first_version());
    for filmed in walls() {
        let mask = filmed_through(&old, &filmed, &[]).1.alpha();
        let wall = filmed.where_is(Part::Wall);
        assert!(left(&mask, &wall) >= 25.0, "{}", left(&mask, &wall));
        let bright = left(&mask, &filmed.wall_lit(0.6, 1.1));
        assert!(bright >= 45.0, "{bright}");
        let alone = isolated(&mask, &wall, WIDTH, HEIGHT);
        assert!(alone >= 0.1, "{alone}");
    }
}

/// A wall of the same hues with less color, 45 % of full, is nearer to grey
/// and to khaki. Version 1.0.0 left all of the yellower one; it goes too, and
/// the subject stays.
#[test]
fn a_paler_olive_wall_goes() {
    let old = SmartKey::of(card().unwrap_or_else(software), &first_version());
    let usual = Webcam::new(WIDTH, HEIGHT);
    let yellower = Webcam {
        paint: PALE_YELLOWER,
        ..usual
    };
    let greener = Webcam {
        paint: PALE_GREENER,
        ..usual
    };
    let filmed = yellower.draw();
    let mask = filmed_through(&old, &filmed, &[]).1.alpha();
    let stayed = left(&mask, &filmed.where_is(Part::Wall));
    assert!(stayed >= 95.0, "{stayed}");
    for key in SmartKey::all() {
        for scene in [yellower, greener] {
            let filmed = scene.draw();
            let mask = filmed_through(&key, &filmed, &[]).1.alpha();
            let wall = filmed.where_is(Part::Wall);
            let all = left(&mask, &wall);
            assert!(all <= 0.4, "{all}");
            let alone = isolated(&mask, &wall, WIDTH, HEIGHT);
            assert!(alone <= 0.015, "{alone}");
            for part in [Part::Skin, Part::Red, Part::White, Part::Grey, Part::Black] {
                let gone = holes(&mask, &filmed.where_is(part));
                assert!(gone <= 0.1, "{part:?}: {gone}");
            }
            // Dark hair that such a wall lights is nearly of its color: a
            // twentieth of it goes with the yellower wall.
            let hair = holes(&mask, &filmed.where_is(Part::Hair));
            assert!(hair <= 8.0, "{hair}");
            let (source, made) = filmed_through(&key, &filmed, &[]);
            let skin = color_apart(&source, &made, &filmed.where_is(Part::Skin));
            assert!(skin <= 1.0, "{skin}");
        }
    }
}

/// The wall goes, its dark part as well as its bright part, at untouched
/// settings and on both devices, and no pixel of it is left alone.
#[test]
fn an_olive_wall_goes() {
    for key in SmartKey::all() {
        for filmed in walls() {
            let mask = filmed_through(&key, &filmed, &[]).1.alpha();
            let wall = filmed.where_is(Part::Wall);
            let all = left(&mask, &wall);
            assert!(all <= 0.2, "{all}");
            let parts = [(0.0, 0.3, 0.4), (0.3, 0.6, 0.15), (0.6, 1.1, 0.15)];
            for (from, to, most) in parts {
                let part = left(&mask, &filmed.wall_lit(from, to));
                assert!(part <= most, "light {from} to {to}: {part}");
            }
            let alone = isolated(&mask, &wall, WIDTH, HEIGHT);
            assert!(alone <= 0.005, "{alone}");
            let whole = score(&mask, &filmed.truth);
            assert!(whole.mean <= 1.2 && whole.holes <= 0.15, "{whole:?}");
        }
    }
}

/// What is not the wall stays whole: skin, a red top, white, grey, black and
/// bright metal. Dark hair that the wall lights has the color of the wall in
/// a shadow: a hundredth of it can go.
#[test]
fn the_subject_stays_in_front_of_an_olive_wall() {
    for key in SmartKey::all() {
        for filmed in walls() {
            let mask = filmed_through(&key, &filmed, &[]).1.alpha();
            let whole = [
                Part::Skin,
                Part::Red,
                Part::White,
                Part::Grey,
                Part::Black,
                Part::Chrome,
            ];
            for part in whole {
                let gone = holes(&mask, &filmed.where_is(part));
                assert!(gone <= 0.05, "{part:?}: {gone}");
            }
            let hair = holes(&mask, &filmed.where_is(Part::Hair));
            assert!(hair <= 1.5, "{hair}");
        }
    }
}

/// Thin black cables and thin dark curls are two pixels of a soft picture:
/// more than half of their cores stay.
#[test]
fn thin_cables_and_curls_stay_in_part() {
    for key in SmartKey::all() {
        for filmed in walls() {
            let mask = filmed_through(&key, &filmed, &[]).1.alpha();
            let cables = kept(&mask, &filmed.where_is(Part::Cable));
            let curls = kept(&mask, &filmed.where_is(Part::Curl));
            assert!(cables >= 50.0 && curls >= 55.0, "{cables} {curls}");
        }
    }
}

/// Skin has yellow of its own, and the wall is a yellow-green: the spill
/// removal leaves the skin its color, and the red top too.
#[test]
fn skin_keeps_its_color_in_front_of_an_olive_wall() {
    for key in SmartKey::all() {
        for filmed in walls() {
            let (source, made) = filmed_through(&key, &filmed, &[]);
            for part in [Part::Skin, Part::Red, Part::White, Part::Grey] {
                let moved = color_apart(&source, &made, &filmed.where_is(part));
                assert!(moved <= 1.0, "{part:?}: {moved}");
            }
        }
    }
}

/// A lens mixes the wall into the rim of what is in front of it, and a red
/// rim stays opaque: the wall's yellow-green is taken out of it. The rim of
/// the red top has no more green than its middle.
#[test]
fn the_rim_of_a_red_top_is_not_olive() {
    for key in SmartKey::all() {
        for filmed in walls() {
            let made = filmed_through(&key, &filmed, &[]).1;
            for part in [Part::Red, Part::Grey, Part::White] {
                let tint = tint_of_edges(&filmed, &made, part);
                assert!(tint.abs() <= 8.0, "{part:?}: {tint}");
            }
            // Without the spill removal the wall shows there.
            let kept = filmed_through(&key, &filmed, &[("spill", "0")]).1;
            let tint = tint_of_edges(&filmed, &kept, Part::Red);
            assert!(tint >= 15.0, "{tint}");
        }
    }
}

/// From one frame to the next of the still scene, the wall does not sparkle.
#[test]
fn an_olive_wall_does_not_sparkle() {
    let key = SmartKey::new(card().unwrap_or_else(software));
    let filmed = Webcam::new(WIDTH, HEIGHT).draw();
    let wall = filmed.where_is(Part::Wall);
    key.forget();
    let masks: Vec<Vec<u8>> = (1..=10)
        .map(|seed| {
            key.read(&key.draw(&key.upload(&filmed.frame(seed)), &[]))
                .alpha()
        })
        .collect();
    let (mut moved, mut all) = (0.0, 0.0);
    for pair in masks[5..].windows(2) {
        for ((a, b), wall) in pair[0].iter().zip(&pair[1]).zip(&wall) {
            if *wall {
                all += 1.0;
                moved += f64::from(u8::from(a.abs_diff(*b) > 16));
            }
        }
    }
    let moved = 100.0 * moved / all;
    assert!(moved <= 0.2, "{moved}");
}

/// The color of the screen is learned from the picture: an olive for this
/// wall, where version 1.0.0 knew green and blue.
#[test]
fn the_color_of_the_wall_is_learned() {
    for key in SmartKey::all() {
        let filmed = Webcam::new(WIDTH, HEIGHT).draw();
        // The pass that learns it gives the same color at every point.
        let learned = key.pass_of(&filmed.picture, &[], 1);
        let [r, g, b, _] = learned.at(0, 0);
        assert_eq!(
            learned.at(learned.width - 1, learned.height - 1)[..3],
            [r, g, b]
        );
        let [wr, wg, wb] = filmed.mean_screen;
        assert!(
            r.abs_diff(wr) <= 25 && g.abs_diff(wg) <= 25 && b.abs_diff(wb) <= 15,
            "{r} {g} {b} for {wr} {wg} {wb}"
        );
        // The wall alone, and the color of each place of it.
        let field = key.field(&filmed.picture, &[]);
        for y in 0..field.height {
            for x in 0..field.width {
                let [r, g, b, _] = field.at(x, y);
                assert!(g >= r && r > b + 15, "{x} {y}: {r} {g} {b}");
            }
        }
    }
}

/// The preset for such a wall names its color: the same wall goes.
#[test]
fn a_yellow_green_wall_with_its_preset() {
    let key = SmartKey::new(card().unwrap_or_else(software));
    let presets = key.presets();
    let values = &presets
        .iter()
        .find(|(name, _)| name == "Yellow-green wall")
        .expect("no such preset")
        .1;
    let values: Vec<(&str, &str)> = values
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    for filmed in walls() {
        let mask = filmed_through(&key, &filmed, &values).1.alpha();
        let wall = left(&mask, &filmed.where_is(Part::Wall));
        assert!(wall <= 0.3, "{wall}");
        let whole = score(&mask, &filmed.truth);
        assert!(whole.holes <= 0.15, "{whole:?}");
    }
}

/// An ordinary room has no screen: a beige wall, a grey wall, a wooden door,
/// pine, an armchair of the color of skin, a small plant and a blue book.
/// Every frame comes back as it is, pixel for pixel, with a figure and
/// without, with the grain and without.
#[test]
fn a_room_without_a_screen_is_left_alone() {
    for key in SmartKey::all() {
        let room = Webcam {
            wall: Wall::Room,
            ..Webcam::new(WIDTH, HEIGHT)
        };
        let empty = Webcam {
            figure: false,
            ..room
        };
        let clean = Webcam { noise: 0.0, ..room };
        for scene in [room, empty, clean] {
            let filmed = scene.draw();
            key.forget();
            for seed in 1..=3 {
                let source = filmed.frame(seed);
                let made = key.read(&key.draw(&key.upload(&source), &[]));
                assert!(made == source, "frame {seed} of {scene:?}");
            }
            let mask = key.run(&filmed.picture, &[("mask", "true")]);
            assert!(mask.data.iter().all(|part| *part == 255));
        }
    }
}

/// With the automatic color a screen is the color that the most of the
/// picture shares: a green thing that covers a twentieth of a room is not one.
/// When the user names the color, it is looked for however small it is, as in
/// version 1.0.0.
#[test]
fn a_small_green_thing_is_not_a_screen() {
    let key = SmartKey::new(card().unwrap_or_else(software));
    let source = Picture::from_fn(640, 360, |x, y| {
        if (40..180).contains(&x) && (60..150).contains(&y) {
            [40, 170, 60, 255]
        } else {
            [150, 148, 145, 255]
        }
    });
    assert!(key.run(&source, &[]) == source);
    let named: [&[(&str, &str)]; 2] = [
        &[("screen", "green")],
        &[("screen", "picked"), ("color", "#28aa3cff")],
    ];
    for values in named {
        let made = key.run(&source, values);
        assert_eq!(made.at(110, 105)[3], 0, "{values:?}");
        assert_eq!(made.at(400, 200), source.at(400, 200), "{values:?}");
    }
}
