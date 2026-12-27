# Characters moved by intent (`MoveIntent`, `motor.rs`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

## Run

```sh
./x ps2 motor --release --test
```

- Expect 16 checks passed. The frame clock makes every frame 1/50 s or 1/60 s by the
  console's region, and the script counts frames: on NTSC the player covers less
  ground in each part. If a check of a place fails there and passes on PAL, that is
  the cause; note which, and the check wants a region-free script (not a fix in the
  engine).
- Then by hand (`--run`): walk, run (R1), crouch under the beam (○), climb the stairs,
  stand at the far edge, jump off (✕). Swing the camera with the right stick and push
  up: the character must go straight away from the camera, with no curve while the
  camera catches up.
- `./x ps2 walker --release --test` must be as it was (15 passed): it calls
  `Character::walk` itself and has none of the new code.

## Measure

- The `work ... us` on the `frame 610:` line (PC release: about 3100 to 3600, nearly
  all of it drawing).
- What the job costs for a crowd: nothing in the example makes one. Spawn 50 more
  `MoveIntent::default()` at places on the ground with `wish = Vec2::Y` and compare
  `update_micros` with and without them. Expected: 50 ball walks at a few
  microseconds each, plus one pass over them; if it is over 500 µs, the read-then-write
  pass in `motor.rs` (`walk`) is the first thing to look at.
- The program's size (`target/ps2/release/motor.elf`) beside `walker.elf`.

## Write into the docs

- docs/collision.md, "Moving by intent": replace "Not run on a console yet" with what
  was seen, and add the crowd's cost to the last paragraph.
- README.md: the `motor` row's console column and the feature row.
- docs/optimise/status.md, the "Character and camera" row.

## The moves beside it (`MoveOverride`, `MovePush`, `Momentum`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

```sh
./x ps2 moves --release --test
./x ps2 motor --release --test      # 16 checks, as above: it has none of the new code
```

- Expect 25 checks passed in `moves`. The example asks for the NTSC frame clock
  (`Clock::Frame` at 60 Hz), so every distance in it is a whole number of frames: a
  dash of 12 frames covers 2.4 m, a lunge of 6 frames 1 m. The distances are compared
  within a few millimetres, so they say whether the console's floats take the same
  steps as the PC's. If one fails by a frame's worth (0.2 m for the dash), look at
  `MoveOverride::step`: its slack of half a millisecond is what keeps twelve steps of
  1/60 s from becoming thirteen.
- The line the example prints must say `0 frames with a state that lied`, the heavy
  walker trailing by 0.500 m, the struck pushed 0.450 m and the crate 0.999 m, and the
  player's landing at 20.0 m/s (the plunge's own speed).
- By hand (`--run`): ○ dashes the way the character faces and cannot be steered; □
  slides under the beam; ✕ then △ in the air comes straight down. Hold the stick
  through all of them: the wish must come back the frame the move ends, with no
  stand-still between.

Measure:

- `work ... us` on the `frame 330:` line (PC release: about 5000, nearly all drawing).
- The wider job against the plain one. A game with any of the three components walks
  every character through `walk::<Given>`, which looks the three up for each entity
  (`world.get_entity`). Spawn 50 `MoveIntent::default()` with `wish = Vec2::Y` in
  `motor` (the plain job) and in `moves` (the wider one) and compare `update_micros`.
  Expected: a few microseconds a character more. If it is more than a tenth of the
  walk itself, the look-up in `Given::drive` (`motor.rs`) is the place.
- The program's size beside `motor.elf`.

Write into the docs: docs/collision.md, "Moves that are not a walk" ("Not run on a
console yet" at its end, and the cost under "What it costs"); README.md, the feature
row and the `moves` row; docs/examples/README.md, `moves`.
