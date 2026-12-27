# Blasts and kinds of damage (`Blast`, `blast.rs`; `Resistance`, `resist.rs`)

Run on a console on 27 December 2026: 26 checks pass, the times are in `docs/blast.md`.

## Run

```sh
./x ps2 blast --release --test
```

- Expect 26 checks passed.
- The example asks for 60 frames a second (`Region::Ntsc`), as the other hit examples
  do, so a frame is 1/60 s whatever the console. Three things in it are in seconds,
  not frames: the blades' windows (0.15 s), the burning patch (every 0.5 s for 2 s)
  and the push's drag. The patch must burn on frames 61, 91, 121, 151 and 181, as on a
  PC. If the count is four or six, write it down: the last application falls exactly
  on the patch's `life`, and a clock that sums 1/60 a hundred and twenty times with
  the console's floats may land a hair past 2 seconds. That would want a `life` of
  2.01 in the example, not a change in the engine.
- The numbers on the first line of the screen and of the report (what the five dummies
  round the bomb took) are 60, 48, 36, 24 and 12 on a PC, two of them off in the last
  bit (24.000006, 11.999999). The console's floats may differ in the last bit too; the
  checks allow a thousandth.
- The frames to compare with a PC's run: the bomb's blast put on in frame 59 and read
  in frame 60; the blades' contact in frame 93; the rockets' bursts in 167 and 204;
  the barrels' deaths in 241, 242, 243 and their bursts in 242, 243, 244.
- Then by hand (`--run`): a bomb (✕), the blades (□), the rockets (○), the shot at the
  barrels (△), everything whole again (R1), and again. Look for: the debug balls where
  each blast was (yellow, fading); the dummy at 5 metres sliding a hand's width
  straight away from the bomb; the barrels going up left to right, not all at once;
  nothing happening to the dummy behind the wall.

## Left to do

- By hand (the last point above).
- The frames of the barrels' `BlastOnDeath` (242 to 244) and of the patch (91) were not
  timed by themselves.
