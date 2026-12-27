# Sensors and following (`LineOfSight`, `GroundProbe`, `SpringFollow`, `Follow2d`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

## Run

```sh
./x ps2 guards --release --test
```

- Expect 21 checks passed. The frame clock makes every frame 1/50 s or 1/60 s by the
  console's region, and the script counts frames: on NTSC the player covers less
  ground in each part, and the guard may see it at another moment or not lose it where
  the script expects. If a check of the story fails there and passes on PAL, that is
  the cause; note which, and the check wants a region-free script (not a fix in the
  engine).
- Then by hand (`--run`): walk up behind the blue guard (it must not notice), step in
  front of it (it turns red and runs at you), run away along the edge (after about
  1.5 s out of its sight it stops, turns orange and looks round for 2 s, then walks
  back green and patrols blue). Stand north of the wall across: the words at the top
  must say `SENTRY: NOTHING`, and `SENTRY: YOU` south of it.
- Watch the drone: it must trail a running player and come to rest over a standing
  one without bobbing; its shadow must stay on the ground under it. The radar (bottom
  right) must stand still for small steps and scroll for long ones.
- `./x ps2 motor --release --test` and `./x ps2 bumps --release --test` must be as
  they were (16 and 19 passed): they have none of the new code.

## Measure

- The `work ... us` on the `frame 680:` line (PC release: about 5000 to 7000, nearly
  all of it drawing).
- What looking costs for a crowd: the example has two guards and eight cameras. Spawn
  40 more `LineOfSight::of(player).range(30.0).all_round()` at places on the ground
  and compare `update_micros` with `every(1)` and with `every(4)`. Expected: a line of
  up to 30 m through the level for each look, a few microseconds each in a level cut
  into cells; with `every(4)` a quarter of that in each frame, evenly. If 40 looks a
  frame are over 1 ms, `Collision::segment` on long lines is the first thing to look
  at, and `every` the first thing to recommend in docs/sight.md.
- The same for `LineOfSight::of_layers(..)` with 20 colliders on the layer: each look
  goes over every collider once per candidate tried (up to four).
- 50 `GroundProbe`s and 50 `SpringFollow`s: expected to be next to nothing (a short
  line down each; one `exp` each).
- The program's size (`target/ps2/release/guards.elf`) beside `motor.elf`.

## Write into the docs

- docs/sight.md: replace "Not run on a console yet" with what was seen, and put the
  crowd's cost into "Costs and limits" and into the table at the top.
- docs/camera.md, sections 8b and 8c, and the two rows of its table.
- README.md: the `guards` row's console column and the feature row.
- docs/optimise/status.md, the "Character and camera" row.
