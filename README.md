# OR Smart Key

A filter for [OpenRecord](https://openrecord.studio) that removes a green or a
blue screen that is badly lit: a dark corner, a hot spot, folds, shadows.

![A drawn figure in front of an unevenly lit green screen with folds on the left, and the same figure keyed and put in front of a drawn dusk on the right](listing/banner.png)

A plain key compares every pixel to one color. A screen that is not lit evenly
has many colors, so parts of it stay as patches. This key finds the color of the
screen **at each place** of the picture, and follows its light around each
pixel. It uses no machine-learning model: it is arithmetic on the graphics card.

- The color of the screen is found for each place, from the picture itself, and
  held from frame to frame.
- A darker part of the screen, a shadow or a fold, is still the screen.
- Soft edges, thin strands of hair kept.
- The reflection of the screen on the subject turns neutral.
- 8 settings, 4 presets, and a view of the mask to tune them.

![On the left a plain key at its best settings and its mask, with patches left of the screen; on the right OR Smart Key with untouched settings and its mask](listing/against-plain-key.png)

Guide: [English](docs/guide.md), [français](docs/guide.fr.md).

## Install

Needs an OpenRecord version after 1.0.0-beta.1 (host API 0.1.4).
Download the `.orplugin` file of a release, then:

```sh
or plugin add ./smart-key.orplugin
```

The plugin is then in the Marketplace of OpenRecord. Install it, turn it on, and
add it to the filters of the source that films the screen.

## How it works

Nine passes on the graphics card, eight of them on small pictures:

1. **Where the screen is** (4 times smaller). A pixel counts as screen when it
   has the hue asked for and enough color. Each point keeps the mean color of its
   screen pixels and how many they were.
2. **Cells** (16 times smaller). One cell for 16 x 16 pixels. A cell that is half
   something else does not count: the edge of the subject must not tint the
   screen.
3. **Fill** (5 passes, 16 times smaller). The first one sorts the cells: with the
   automatic color, the whole picture says whether the screen is green or blue,
   and a cell with much less color than the screen has is not the screen. Then
   what hides the screen is filled with the color of the nearest screen, twice
   as far at each pass.
4. **Field** (16 times smaller). The color is smoothed over three cells and mixed
   with the one of the frame before. This is the only pass that remembers.
5. **Key** (full size). Each pixel is set against the color of the screen at its
   place, in a space that holds light apart from color: only the color says how
   much screen a pixel shows. Four pixels around it say how bright the screen is
   there, so a shadow or a fold wider than a hair is taken for the screen, and a
   hair is not. The same four pixels are used to remove specks.

## What was measured

Every picture is drawn by arithmetic in [`check/src/scene.rs`](check/src/scene.rs):
a screen with a slope of light, a hot spot under a warm lamp, a dark corner, a
cooler light on the far side, three folds drawn as bands 25 % darker, the noise
of a camera, and a figure with 18 strands of hair 1 to 2.5 pixels wide and a
reflection of the screen on one side. No photograph, no person. The mask a
perfect key gives is known for each, so each mask is compared to it.

- **mean**: mean distance of the mask to the truth, in % of full.
- **patches**: % of the screen's pixels left more than 10 % opaque.
- **holes**: % of the figure's opaque pixels made more than 10 % transparent.
- **edges**: mean distance to the truth on the pixels the figure covers in part,
  in % of full.

"Same key, one color" is the last pass alone with the mean color of the screen
for the whole picture. "Plain key" is the same without following the light and
without clean-up. Both get the best strength and edge softness out of 63 pairs,
chosen knowing the truth: no user can do better by hand. 960 x 540, RTX 3090 Ti,
2026-12-31.

| | mean | patches | holes | edges |
|---|---|---|---|---|
| **Uneven light, folds** | | | | |
| OR Smart Key, untouched | 0.09 | 0.00 | 0.00 | 17.1 |
| same key, one color, untouched | 2.19 | 7.37 | 0.00 | 16.9 |
| same key, one color, its best | 0.12 | 0.03 | 0.03 | 22.0 |
| plain key, one color, its best | 5.96 | 15.14 | 18.20 | 24.3 |
| **Dark room** (a third of the light, more noise) | | | | |
| OR Smart Key, untouched | 0.33 | 0.60 | 0.00 | 22.1 |
| OR Smart Key, preset Dark room | 0.21 | 0.18 | 0.28 | 23.9 |
| same key, one color, its best | 0.19 | 0.14 | 0.24 | 23.5 |
| plain key, one color, its best | 1.74 | 3.89 | 5.44 | 23.3 |
| **Blue screen, uneven light, folds** | | | | |
| OR Smart Key, untouched | 0.10 | 0.00 | 0.00 | 18.4 |
| same key, one color, its best | 1.00 | 3.32 | 0.19 | 23.0 |
| plain key, one color, its best | 5.40 | 13.28 | 18.55 | 23.2 |
| **Folds alone, even light** | | | | |
| OR Smart Key, untouched | 0.08 | 0.01 | 0.00 | 15.5 |
| same key, one color, its best | 0.07 | 0.02 | 0.00 | 13.5 |
| plain key, one color, its best | 0.11 | 0.04 | 0.00 | 18.9 |
| **Even light, no fold** | | | | |
| OR Smart Key, untouched | 0.08 | 0.00 | 0.00 | 15.4 |
| plain key, one color, its best | 0.06 | 0.00 | 0.00 | 11.5 |

What the figures say:

- On a screen that is lit evenly, a plain key at its best settings is as near to
  the truth as this one. There is nothing to gain there.
- On an unevenly lit screen a plain key leaves 13 to 15 % of the screen as
  patches at its best settings, and this one none at untouched settings.
- Most of that comes from following the light. The color of each place adds to
  it: against the same key with one color, 7.37 % of patches become 0.00 % at the
  same settings. With the best settings found knowing the truth, one color comes
  close on the green screen (0.03 %) and stays at 3.32 % on the blue one.
- In the dark room the same key with one color, at its best, is as near to the
  truth as the preset Dark room.
- Edges are the weakest part everywhere: a pixel half covered is off by 15 to
  24 % of full on average, and strands of dark hair lose about a fifth of what
  they cover.

From one frame to the next of a still scene with noise, the color found for the
screen does not move at all once settled (0.0000 step of 255 a cell, against
0.0726 without the memory). The mask is made from each frame alone: it moves by
0.022 step of 255 a pixel on average, with the memory as without.

## Time on the graphics card

Median of 60 frames, three times, on an RTX 3090 Ti, Windows 11, 2026-12-31,
while other programs used the card. The time is the card's own, for the nine
passes.

| Settings | 1920 x 1080 | 2560 x 1440 | 3840 x 2160 |
|---|---|---|---|
| untouched | 0.18 ms | 0.24 ms | 0.47 ms |
| clean-up at 0, shadows kept | 0.14 ms | 0.18 ms | 0.33 ms |

The key at full size takes 0.07, 0.13 and 0.29 ms of it, and the eight small
passes the rest. The first frames after the size of the source changes are
slower: medians of 0.74 and 1.40 ms were seen at 3840 x 2160 before the card
settled. No other card was measured.

## Limits

- **A subject of the screen's color goes with it.** A green top in front of a
  green screen is removed. With the automatic color, a blue top in front of a
  green screen stays.
- **A screen with no color cannot be keyed.** A part so dark that it is black,
  or so bright that it is white, has no color left to tell it from a black or a
  white thing. It is filled from the screen around it when that is within reach,
  and what the camera's noise leaves there shows as specks.
- **Motion blur.** A blurred edge is a mix of the subject and the screen: it is
  made part transparent and loses the screen's color, but nothing knows what was
  behind the blur. A fast hand can leave a faint trail.
- **Thin dark hair is thinned.** A dark hair one pixel wide over a bright screen
  looks like a thin shadow. Strands of 1 to 2.5 pixels keep about four fifths of
  what they cover at untouched settings, and less with more clean-up or strength.
- **The mask is not held from frame to frame**, only the color of the screen is:
  OpenRecord lets an effect remember one pass. The noise of the camera on an
  edge is in the mask.
- **The reflection of the screen turns grey**, with the light it had. It is not
  replaced by the color of what is around.
- **Keep shadows keeps folds too**: both are a darker screen.
- A shadow or a fold is removed down to a quarter of the light around it. A
  darker one stays in part.
- The screen is looked for up to 31 cells away, 496 pixels at 1080 lines. Farther
  from any screen than that, the picture is left as it is: this is behind the
  subject.
- The automatic color chooses between green and blue. For another color, pick
  it.
- It was tried on drawn pictures only, never on the picture of a camera, and
  with the engine of OpenRecord outside the app, on Windows with Direct3D 11:
  not inside the app, and not on Linux or macOS. The tests run in 8 bits a
  channel.
- When the effect cannot be drawn, the source is shown as it is.

## How it is made

| File | What it is |
|---|---|
| [`plugin.json`](plugin.json) | who the plugin is and the permission it asks for |
| [`effect.json`](effect.json) | the passes, the settings in the order the shaders read them, the presets |
| [`quarter.wgsl`](quarter.wgsl), [`sixteenth.wgsl`](sixteenth.wgsl), [`fill.wgsl`](fill.wgsl), [`field.wgsl`](field.wgsl) | the color of the screen at each place |
| [`key.wgsl`](key.wgsl) | the key |
| [`check/`](check) | drawn scenes, tests, measurements, pictures of the listing. Not in the plugin |

There is no program: OpenRecord reads, checks and runs the shaders.

```sh
cd check
cargo test                                            # pixels, on Windows
cargo test --test measure -- --ignored --nocapture    # time and figures
cargo run --example pictures                          # draws the listing
cd .. && or plugin pack --key <seed file>             # makes the package
```

The tests run the shaders with OpenRecord's own engine, on the software device
of Windows and on the graphics card.

## Licence

[MIT](LICENSE). The pictures and the logo were drawn for this plugin.
