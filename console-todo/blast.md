# Blasts (`Blast`, `BlastOnHit`, `Blasts`)

`blast` ran on a PAL console, which put out 60 Hz, on 27 December 2026: 26 of 26 checks;
the patch burned on frames 61, 91, 121, 151 and 181 as on a PC; the times are in
`docs/blast.md`. What a death sets off has moved to `crates/rules` since: **not run again**.

## By hand (`blast`, after its script of five seconds)

A bomb (✕), the blades (□), the rockets (○), the shot at the barrels (△), everything
whole again (R1), and again. Look for:

- the debug balls where each blast was (yellow, fading);
- the dummy at 5 metres sliding a hand's width straight away from the bomb;
- the barrels going up left to right, not all at once;
- nothing happening to the dummy behind the wall.

## Measure

- The frames of the barrels' `BlastOnDeath` (242 to 244) and of the patch (91) by
  themselves.
