# Blasts (`Blast`, `BlastOnHit`, `Blasts`: `crates/bevy_ps2/src/blast.rs`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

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

## Measure

- The `work ... us` of the frame the bomb goes off in (frame 59) against the frames
  round it: one blast with walls among 22 colliders. On a PC finding the
  targets of one blast takes between half a microsecond and three, among 20, 100 and
  500 colliders with 19 to 32 of them in reach (`cargo test -p bevy_ps2 --release --
  --ignored --nocapture what_a_blast_costs`); nothing is known for the console. The work for each collider in the blast's box is one nearest-point sum and,
  inside the radius, one square root; with walls, one ray through the level for each
  collider in reach.
- The same for frames 242 to 244 (a `BlastOnDeath` each: a rule of `crates/rules`), and for a frame with the
  patch's application (frame 91).
- A frame with a `Resistance` in the game and no hit: its system (`crates/rules`)
  reads an empty list and should not show ([rules.md](rules.md)).
- A worst case worth one run: change the script to put ten bombs down in one frame
  among the same dummies, and read the frame's work.
- The program: `./x ps2 blast --release` printed "program uses 2611 KiB of RAM" on
  the Mac's link. `hello`, `quads` and `rally` were byte for byte unchanged.

## Then

- `docs/blast.md`, "What it costs": add the console's times beside the PC's.
- `docs/examples.md` and `README.md`: the `blast` rows' console column.
- `docs/optimise/status.md`: row 6, "not run on a console" for blasts.
