# Changelog

## 1.0.1

- The color of the screen is learned from the picture, from yellow-green to
  blue, weakly colored too. Version 1.0.0 looked for a green or a blue: on a
  webcam with little light in front of an olive wall it left most of the wall.
- The grain of the picture is measured where the screen is, and the key asks as
  much less of a pixel there: a dark wall goes without salt and pepper.
- A picture with no screen is left as it is, pixel for pixel.
- The spill removal leaves skin its color in front of a yellow-green wall.
- New preset: Yellow-green wall.
- 12 passes in place of 9: 0.54 ms at 1920 x 1080 and 1.24 ms at 3840 x 2160 on
  an RTX 3090 Ti, against 0.18 and 0.47 ms.
- Thin cables and curls in a grainy picture keep about 60 % of their opacity,
  against 80 % before. In the dark room the edges flicker more from one frame
  to the next (15 % of them against 11 %) and the screen four times less.

## 1.0.0

First version.
