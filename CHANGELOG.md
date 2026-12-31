# Changelog

## 1.0.1

- The color of the screen is learned from the picture, from yellow-green to
  blue, weakly colored too. Version 1.0.0 looked for a green or a blue: on a
  webcam with little light in front of an olive wall it left the wall, or
  removed parts of it in salt and pepper.
- The grain of the picture is measured where the screen is, and the key asks as
  much less of a pixel there: a dark wall goes without salt and pepper.
- A picture with no screen is left as it is, pixel for pixel.
- The spill removal leaves skin its color in front of a yellow-green wall, and
  takes the wall's color out of the rim of what is in front of it.
- The automatic color needs a screen that covers an eighth of the picture.
  Green, Blue and a picked color key a smaller one, as before.
- New preset: Yellow-green wall.
- 12 passes in place of 9: 0.56 ms at 1920 x 1080 and 1.33 ms at 3840 x 2160 on
  an RTX 3090 Ti, against 0.18 and 0.47 ms.
- Thin cables and curls in a grainy picture keep about 60 % of their opacity,
  against 80 % before. In the dark room the edges flicker more from one frame
  to the next (15 % of them against 11 %) and the screen four times less. On
  the two scenes of uneven light 0.01 % of the screen stays, against 0.00 %.

## 1.0.0

First version.
