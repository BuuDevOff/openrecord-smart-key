# OR Smart Key: user guide

[Français](guide.fr.md)

Add the filter to the source that films your screen: its filters, then
**OR Smart Key**. It works as it is on a green or blue screen that is badly
lit, and on a plain wall of one strong color between yellow-green and blue.
Put the scene you want behind that source.

## Presets

| Preset | For |
|---|---|
| Uneven light | the settings the filter starts with: a dark corner, a hot spot, a slope of light |
| Dark room | little light and a noisy picture: more strength, more clean-up |
| Wrinkled screen | folds and creases: more strength |
| Blue screen | a blue screen, when the subject wears green |
| Yellow-green wall | an olive or yellow-green wall, when the automatic color picks something else |

## Settings

**Screen color.** *Automatic* learns the color from the picture: the color that
the most of the picture shares, from yellow-green to blue. It needs the screen
to cover an eighth of the picture or more. Choose *Green* or *Blue* when it
learns the wrong one or finds none, which can happen when the subject fills
most of the picture or wears a lot of one color: these two take a screen
however small it is. Choose *A color you pick* for a screen of
another color, or for a wall, and give its color: only its hue counts, not how
bright it is.

When the picture has no screen, the filter leaves it as it is. A wall of a
strong yellow, green or blue is taken for a screen, whether you mean it or not:
turn the filter off for a source that has no screen.

**Strength.** How readily a pixel is taken for the screen. Raise it when parts
of the screen stay. Lower it when parts of the subject go, or when hair gets too
thin.

**Edge softness.** How wide the passage from the subject to nothing is. Higher
keeps more of fine hair and gives softer edges. Lower gives a harder edge and
keeps the subject fully opaque nearer to its edge.

**Spill removal.** The screen lights the subject with its own color, mostly on
its edges and on what faces the screen. At 100 that color is fully taken out and
what it lit turns neutral. Lower it if a color of the subject close to the
screen's turns grey.

**Keep shadows.** Off, a shadow on the screen is removed with the screen, and so
are folds. On, the shadow of the subject stays as a transparent shadow over your
scene. Folds stay too, since a fold is a darker screen.

**Clean-up of specks and holes.** Removes lone points left of the screen and
lone holes in the subject, and makes what is nearly transparent or nearly opaque
fully so. It also thins hair: use as little as the picture needs.

**Show the mask.** Shows what stays in white and what goes in black, in place of
the picture. Tune with it on:

1. The screen must be black all over. If parts are grey, raise **Strength**,
   then **Clean-up**.
2. The subject must be white all over. If it has grey parts, lower **Strength**.
3. Look at the hair, then set **Edge softness**.
4. Turn the mask off and look at the edges over your scene.

## What helps

The filter makes up for bad light, it does not replace light.

- Stand away from the screen: less of its color lands on you, and your shadow
  falls lower.
- Do not wear the screen's color.
- A screen so dark that it looks black on the picture cannot be keyed. One more
  lamp on the screen, even a poor one, is enough.
- A lamp so strong that a part of the screen looks white has the same effect:
  move it away or turn it.
- A faster shutter gives less blur on hands that move.
- A webcam with little light makes grain. The filter measures it and removes a
  dark wall without specks, but thin things in front of it, a cable, a curl of
  hair, lose a third of what they cover or more. More light is what brings them
  back; a higher **Edge softness** helps a little.

## What it cannot do

See [Limits](../README.md#limits) in the README.
