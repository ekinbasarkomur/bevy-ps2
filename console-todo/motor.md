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
