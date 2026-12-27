# Time, tweens and random numbers (`tweens`)

Ran on a PAL console on 27 December 2026: 22 of 22 checks, the rows 0.017 pixels from
their curves at worst (0.002 on a PC), 3.0 ms of work a frame. `forage` and `sparks`, which
use the engine's random numbers, passed.

## By eye (`tweens`)

- Sixteen rows of small squares going right and back, each differently; the back and
  elastic rows cross the two thin lines, the others stay between them. No row jumps.
- The VALUE bar grows to the right line and stops. The COOLDOWN bar refills twice a second
  while ✕ is held (by the script for four seconds, then by you), and a shot flies right,
  turning from gold to red.
- After 1.5 s twelve stars pop up bottom left (they overshoot a little, then settle); a
  second later the words DELAYED COMMAND appear.
- Bottom middle: a square runs round a path, a white sprite fades out and in, the title
  changes between gold and blue; bottom right a red cube turns there and back. The cube is
  near the edge of the picture: say if a TV cuts it off.

## Not run

- The debug build, `./x ps2 tweens --test` (overflow checks are on).
- At 60 Hz (the checks take the rate from the screen's height).
