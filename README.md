# OR Smart Key

A filter for [OpenRecord](https://openrecord.studio) that removes a screen that
is badly lit: a dark corner, a hot spot, folds, shadows, the grain of a webcam
with little light. The screen can be a studio green or blue, or a plain wall of
one color between yellow-green and blue.

![A drawn figure in front of an unevenly lit green screen with folds on the left, and the same figure keyed and put in front of a drawn dusk on the right](listing/banner.png)

A plain key compares every pixel to one color. A screen that is not lit evenly
has many colors, so parts of it stay as patches. This key finds the color of the
screen **at each place** of the picture, and follows its light around each
pixel. It uses no machine-learning model: it is arithmetic on the graphics card.

- The color of the screen is learned from the picture itself, then found for
  each place of it. A picture with no screen is left as it is.
- A darker part of the screen, a shadow or a fold, is still the screen.
- Soft edges, thin strands of hair kept, and a mask held from frame to frame
  so that a still edge does not shimmer.
- The reflection of the screen on the subject turns neutral.
- The grain of a dark picture is measured where the screen is, so a dark wall
  goes without salt and pepper.
- 8 settings, 5 presets, and a view of the mask to tune them.

![On the left a plain key at its best settings and its mask, with patches left of the screen; on the right OR Smart Key with untouched settings and its mask](listing/against-plain-key.png)

![A drawn figure with dark curls, a red top and a microphone arm, filmed with grain in front of a dark olive wall, and the same figure with the wall removed](listing/olive-wall.png)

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

Twelve passes on the graphics card, eleven of them on small pictures:

1. **What color the screen is** (2 passes, 32 times smaller). The picture is
   averaged, then its colors vote: the color that the most of the picture
   shares, among those from yellow-green to blue, is the screen's. It can be
   weak, as an olive wall under a poor lamp is. When less than an eighth of the
   picture shares one color, there is no screen and nothing is keyed. *Green*,
   *Blue* and *A color you pick* narrow the vote to one part of the colors,
   and take a screen however small it is.
2. **Where the screen is** (4 times smaller). A pixel counts as screen when it
   has the hue that was learned and enough color. Each point keeps the mean
   color of its screen pixels and how many they were.
3. **Cells** (16 times smaller). One cell for 16 x 16 pixels. A cell that is half
   something else does not count: the edge of the subject must not tint the
   screen.
4. **Fill** (5 passes, 16 times smaller). A cell with much less color than the
   screen has is not the screen. Then what hides the screen is filled with the
   color of the nearest screen, twice as far at each pass.
5. **Field** (16 times smaller). The color is smoothed over three cells.
6. **Grain** (4 times smaller). 64 pixels around each place: where they are all
   the screen, their grain is measured against the color of the screen there.
   A dark screen has little color, so the same grain moves it more. Where an
   edge, a cable or a hair is among the 64 pixels, nothing is said.
7. **Key** (full size). Each pixel is set against the color of the screen at its
   place, in a space that holds light apart from color: only the color says how
   much screen a pixel shows, and less is asked of it where the grain is large.
   Four pixels around it say how bright the screen is there, so a shadow or a
   fold wider than a hair is taken for the screen, and a hair is not. The same
   four pixels are used to remove specks. This pass remembers what it gave for
   the frame before: a small change of the mask is followed slowly, a large one
   at once.

Twelve passes is the most an effect of OpenRecord can have.

## What was measured

Every picture is drawn by arithmetic in [`check/src/scene.rs`](check/src/scene.rs):
a screen with a slope of light, a hot spot, a dark corner, three folds drawn as
bands 25 % darker, the noise of a camera, and a figure with 18 strands of hair 1
to 2.5 pixels wide and a reflection of the screen on one side. No photograph, no
person. The mask a perfect key gives is known for each, so each mask is compared
to it.

Uneven light is drawn in two ways. In the first only the brightness of the
screen changes. In the second its color changes too, as under two different
lamps: the lamp of the hot spot is warm and washes the color out, and the far
side is lit by a cooler light. The second was added to these scenes after the
first showed no gain of the color of each place: both are given.

- **mean**: mean distance of the mask to the truth, in % of full.
- **patches**: % of the screen's pixels left more than 10 % opaque.
- **holes**: % of the figure's opaque pixels made more than 10 % transparent.
- **edges**: mean distance to the truth on the pixels the figure covers in part,
  in % of full.

"Same key, one color" is the last two passes alone, the grain and the key, with
the mean color of the screen for the whole picture. "Plain key" is the same without following the light and
without clean-up. "Its best" is the best strength and edge softness out of 63
pairs, chosen knowing the truth: no user can do better by hand. 960 x 540,
RTX 3090 Ti, 2026-12-31.

| | mean | patches | holes | edges |
|---|---|---|---|---|
| **Uneven light, brightness only, folds** | | | | |
| OR Smart Key, untouched | 0.09 | 0.01 | 0.00 | 16.4 |
| same key, one color, untouched | 0.09 | 0.03 | 0.00 | 16.8 |
| same key, one color, its best | 0.08 | 0.02 | 0.02 | 15.1 |
| plain key, one color, its best | 3.09 | 6.47 | 12.61 | 20.6 |
| **Uneven light, color too, folds** | | | | |
| OR Smart Key, untouched | 0.09 | 0.01 | 0.00 | 17.1 |
| same key, one color, untouched | 1.85 | 5.46 | 0.00 | 17.2 |
| same key, one color, its best | 0.11 | 0.02 | 0.00 | 20.7 |
| plain key, one color, its best | 4.64 | 10.02 | 14.69 | 20.8 |
| **Dark room** (a third of the light, more noise, color too) | | | | |
| OR Smart Key, untouched | 0.15 | 0.11 | 0.00 | 22.3 |
| OR Smart Key, preset Dark room | 0.13 | 0.03 | 0.04 | 22.6 |
| same key, one color, untouched | 0.56 | 1.02 | 0.00 | 22.6 |
| same key, one color, its best | 0.17 | 0.15 | 0.18 | 20.2 |
| plain key, one color, its best | 0.75 | 1.15 | 0.00 | 19.3 |
| **Blue screen, uneven light, color too, folds** | | | | |
| OR Smart Key, untouched | 0.09 | 0.00 | 0.00 | 18.3 |
| same key, one color, untouched | 5.74 | 10.29 | 0.00 | 19.1 |
| same key, one color, its best | 1.41 | 3.61 | 1.23 | 21.7 |
| plain key, one color, its best | 4.29 | 10.43 | 12.25 | 20.0 |
| **Folds alone, even light** | | | | |
| OR Smart Key, untouched | 0.08 | 0.01 | 0.00 | 15.6 |
| same key, one color, untouched | 0.08 | 0.01 | 0.00 | 16.0 |
| plain key, one color, its best | 0.10 | 0.04 | 0.00 | 17.6 |
| **Even light, no fold** | | | | |
| OR Smart Key, untouched | 0.08 | 0.00 | 0.00 | 15.6 |
| plain key, one color, its best | 0.06 | 0.00 | 0.00 | 12.2 |

The keys of one color are not those of version 1.0.0: they now know the grain
too, so their figures moved. Version 1.0.0 itself gave, untouched, 0.00 % of
patches on the two scenes of uneven light (0.01 % now), and 0.58 % in the dark
room (0.11 % now).

What the figures say:

- On a screen that is lit evenly, a plain key at its best settings is as near to
  the truth as this one. There is nothing to gain there.
- On an unevenly lit screen a plain key leaves 6 to 10 % of the screen as
  patches at its best settings, and this one 0.01 % at untouched settings.
- When uneven light changes the brightness only, that gain comes from following
  the light around each pixel: the color of each place adds almost nothing to it
  (0.03 % of patches against 0.01 %).
- When uneven light changes the color too, the color of each place counts: with
  the same settings, one color leaves 5.46 % of patches on the green screen and
  10.29 % on the blue one. With its best settings one color comes close on the
  green screen (0.02 %) and stays at 3.61 % on the blue one.
- In the dark room the same key with one color, at its best, leaves 0.15 % of
  patches, and the preset Dark room 0.03 %.
- Edges are the weakest part everywhere: a pixel half covered is off by 12 to
  25 % of full on average, and strands of dark hair lose about a fifth of what
  they cover.

From one frame to the next of a still scene with noise, the share of edge pixels
whose mask moves by more than 16 steps of 255 is 0.63 % with the memory of the
frame before and 12.75 % without. In the dark room it is 14.96 % against
20.44 %, and 0.19 % of the screen's pixels still flicker there (0.06 % with the
preset Dark room). Version 1.0.0 gave 11.3 % of the edges and 0.88 % of the
screen there: the screen is four times stiller, and the edges, mostly thin
strands of hair, move more, since the grain is measured again at each frame. A
figure that moves 12 pixels a frame leaves no trace behind it in the test.

### A webcam, an olive wall, little light

Version 1.0.0 knew green and blue. On a real webcam in front of an olive wall
under one weak lamp it left almost all of the wall, and removed a part of its
dark side in salt and pepper. That scene is drawn in [`check/src/webcam.rs`](check/src/webcam.rs)
from the colors of such a picture: a wall from (135, 140, 55) where the lamp
reaches to (45, 55, 22) on the dark side, darker corners, grain in light and in
color, soft focus, the blocks of a compressed picture. In front of it, skin,
dark hair with curls 1.2 to 2.4 pixels wide, a red top, a grey headrest, a black
arm with bright metal and cables 1.4 to 2.6 pixels wide. It is a drawing too, and
the grain is made by arithmetic: no camera was used. Version 1.0.0 is kept in
[`check/v1.0.0`](check/v1.0.0) to be measured beside this one.

The drawing is kinder to version 1.0.0 than the camera was: it removes half to
two thirds of the drawn wall, where it removed almost none of the real one.
The colors of the real wall go from 45 to 65 % of full color. The first scenes
are drawn at 60 %. Two more are drawn at 45 %, one at each end of its hues:
version 1.0.0 leaves all of the yellower one, as it did with the camera.

- **wall left**: % of the wall's pixels left more than 10 % opaque; then the
  same for its dark part and for its bright part.
- **alone**: % of the wall's pixels on the other side of half opaque from at
  least seven of the eight pixels around them. Salt and pepper is made of them.
- **holes**: % of the skin, hair, red, grey, black, white and metal made more
  than 10 % transparent.
- **cables**, **curls**: % of opacity kept at the core of the thin lines.

Untouched settings, the eighth frame of a still scene, each frame with its own
grain. 960 x 540 unless said, RTX 3090 Ti, 2026-12-31.

| | wall left | dark part | bright part | alone | holes | cables | curls |
|---|---|---|---|---|---|---|---|
| **Olive wall** | | | | | | | |
| 1.0.0 | 29.76 | 6.87 | 51.94 | 0.4267 | 0.01 | 81 | 81 |
| 1.0.1 | 0.07 | 0.13 | 0.02 | 0.0016 | 0.03 | 57 | 63 |
| **Olive wall, more light on its left** | | | | | | | |
| 1.0.0 | 47.45 | 5.84 | 82.30 | 0.2019 | 0.05 | 100 | 75 |
| 1.0.1 | 0.03 | 0.02 | 0.02 | 0.0003 | 0.06 | 57 | 64 |
| **Olive wall, half as much grain again** | | | | | | | |
| 1.0.0 | 45.94 | 23.52 | 67.22 | 2.0813 | 0.07 | 84 | 79 |
| 1.0.1 | 0.29 | 0.53 | 0.10 | 0.0315 | 0.15 | 48 | 59 |
| **Olive wall, 1920 x 1080** | | | | | | | |
| 1.0.0 | 53.66 | 7.07 | 100.00 | 0.4210 | 0.01 | 100 | 94 |
| 1.0.1 | 0.04 | 0.07 | 0.01 | 0.0016 | 0.02 | 93 | 91 |
| **Paler olive wall, yellower** | | | | | | | |
| 1.0.0 | 100.00 | 100.00 | 100.00 | 0.0000 | 0.00 | 100 | 100 |
| 1.0.1 | 0.11 | 0.15 | 0.07 | 0.0021 | 0.35 | 47 | 54 |
| **Paler olive wall, greener** | | | | | | | |
| 1.0.0 | 39.97 | 10.53 | 72.27 | 0.7896 | 0.09 | 88 | 65 |
| 1.0.1 | 0.18 | 0.26 | 0.10 | 0.0059 | 0.04 | 48 | 62 |
| **Paler olive wall, greener, more light on its left** | | | | | | | |
| 1.0.0 | 47.90 | 7.17 | 84.04 | 0.3403 | 0.07 | 100 | 58 |
| 1.0.1 | 0.11 | 0.07 | 0.12 | 0.0024 | 0.05 | 48 | 61 |
| **Room with no screen** | | | | | | | |
| 1.0.0 | 99.55 | 100.00 | 98.92 | 0.0000 | 0.00 | 97 | 100 |
| 1.0.1 | 100.00 | 100.00 | 100.00 | 0.0000 | 0.00 | 100 | 100 |

- The wall goes, its dark part too, and what is left of it is not salt and
  pepper: 16 pixels in a million stand alone, against 4 267. With half as much
  grain again, 315 in a million and half a percent of the dark part stay.
- Skin, the red top, the grey, the black and the white stay whole, and keep
  their color: the spill removal moves the skin by less than one step of 255.
  The rim of the red top, where the lens mixed the wall in, loses the wall's
  color.
- **Dark hair goes in part with the palest, yellowest wall**: 6 % of it, which
  is the 0.35 % of holes of that line. Dark brown hair that such a wall lights
  is nearly of its color. With the other walls 0.5 to 1 % of it goes.
- **The thin lines pay for it.** A cable or a curl about 2 pixels wide in a soft and
  grainy picture keeps about 60 % of its opacity, where version 1.0.0 kept 80 %
  of those it did not lose in the wall that stayed. At 1920 x 1080, where the
  same lines are twice as wide, they keep more than 90 %. Lower **Strength** or
  raise **Edge softness** to keep more of them: at edge softness 35 the cables
  keep 70 %.
- The room has a beige wall, a grey wall, a wooden door, a pine shelf, an
  armchair of the color of skin, a small plant and a blue book. Every frame of
  it comes back pixel for pixel. Version 1.0.0 removed 0.45 % of it, the plant.

## Time on the graphics card

Median of 60 frames, three times, on an RTX 3090 Ti, Windows 11, 2026-12-31,
while another program used a third of the card. The time is the card's own, for
the twelve passes.

| Settings | 1920 x 1080 | 2560 x 1440 | 3840 x 2160 |
|---|---|---|---|
| untouched | 0.56 ms | 0.70 ms | 1.33 ms |
| clean-up at 0, shadows kept | 0.49 ms | 0.64 ms | 1.19 ms |

The pass of the grain takes 0.22, 0.29 and 0.62 ms of it, the key at full size
0.10, 0.18 and 0.62 ms, and the two passes that learn the color 0.15 to
0.17 ms. Version 1.0.0 took 0.18, 0.25 and 0.47 ms: the grain, the vote and
the rim of the spill removal are what was added. The three medians of each
line were within 0.03 ms of each other. The card was not left alone, so these
times may be higher than those of a card that is; no other card was measured.

## Limits

- **A subject of the screen's color goes with it.** A green top in front of a
  green screen is removed. With the automatic color, a blue top in front of a
  green screen stays.
- **A wall of a strong yellow, green, teal or blue is a screen.** Nothing tells
  a wall that is meant to be keyed from one that is not: the automatic color
  takes the color that the most of the picture shares, from yellow-green to
  blue, when an eighth of the picture or more shares it. A pale wall, cream,
  pale yellow, sage, sky blue, a grey one, a beige one, wood, are left alone.
  A blue top that fills an eighth of a picture with no screen would go too.
  Turn the filter off for a source with no screen.
- **A screen that covers less than an eighth of the picture is not found** by
  the automatic color: choose *Green*, *Blue* or pick its color. A screen that
  covers about an eighth can be found at one frame and not at the next, the
  whole picture at once: nothing holds the choice from frame to frame.
- **A weakly colored wall keys less cleanly than a studio screen.** Its color is
  near to that of dark hair that it lights, of khaki and of some wood. In the
  drawn scenes 0.5 to 6 % of the dark hair goes with the wall. The preset
  Yellow-green wall names such a color, for when the automatic one picks
  another.
- **Thin dark lines in a grainy picture are thinned by a third or more**: see
  the table above.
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
- **In a dark room the edges still flicker.** The memory of the frame before
  stills small moves. What the noise of a dark picture does to a pixel that is
  half hair and half screen is a large move, and stays.
- The grain is measured over 8 x 8 pixels. Grain in blotches wider than that,
  as a strongly compressed picture has, is not all taken for grain.
- A change of the mask smaller than 8 % of full is followed over a few frames:
  an edge that fades slowly lags by that much.
- **The reflection of the screen turns grey**, with the light it had. It is not
  replaced by the color of what is around.
- **Keep shadows keeps folds too**: both are a darker screen.
- A shadow or a fold is removed down to a quarter of the light around it. A
  darker one stays in part.
- The screen is looked for up to 31 cells away, 496 pixels at 1080 lines. Farther
  from any screen than that, the picture is left as it is: this is behind the
  subject.
- The automatic color looks from yellow-green to blue. For a red, a pink or a
  purple screen, pick the color.
- It was tried on drawn pictures only, never on the picture of a camera: the
  olive wall is drawn from the colors of one such picture, and the grain of a
  real webcam may differ from the one drawn. It was tried
  with the engine of OpenRecord outside the app, on Windows with Direct3D 11:
  not inside the app, and not on Linux or macOS. The tests run in 8 bits a
  channel.
- When the effect cannot be drawn, the source is shown as it is.

## How it is made

| File | What it is |
|---|---|
| [`plugin.json`](plugin.json) | who the plugin is and the permission it asks for |
| [`effect.json`](effect.json) | the passes, the settings in the order the shaders read them, the presets |
| [`coarse.wgsl`](coarse.wgsl), [`vote.wgsl`](vote.wgsl) | the color of the screen, learned from the picture |
| [`quarter.wgsl`](quarter.wgsl), [`sixteenth.wgsl`](sixteenth.wgsl), [`fill.wgsl`](fill.wgsl), [`field.wgsl`](field.wgsl) | the color of the screen at each place |
| [`near.wgsl`](near.wgsl) | the grain around each place |
| [`key.wgsl`](key.wgsl) | the key |
| [`check/`](check) | drawn scenes, tests, measurements, pictures of the listing. Not in the plugin |

There is no program: OpenRecord reads, checks and runs the shaders.

```sh
cd check
cargo test                                            # pixels, on Windows
cargo test --test measure -- --ignored --nocapture    # time and figures
cargo run --example pictures                          # draws the listing
cargo run --example webcam -- old                     # the webcam scenes, 1.0.0
cd .. && or plugin pack --key <seed file>             # makes the package
```

The tests run the shaders with OpenRecord's own engine, on the software device
of Windows and on the graphics card.

## Licence

[MIT](LICENSE). The pictures and the logo were drawn for this plugin.
