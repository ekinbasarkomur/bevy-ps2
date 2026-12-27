# Input as a component (`PlayerInput`, `ActionState`, `MoveFromAction`, `action_state.rs`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

## Run

```sh
./x ps2 actors --release --test
```

- Expect 16 checks passed. Two recordings play, one in each port, so the checks pass
  with any controllers plugged in or none.
- The frame clock makes every frame 1/50 s or 1/60 s by the console's region, and the
  scripts count frames. The second press of the buffered jump comes 3 frames before
  landing at 50 frames a second and about 11 at 60 (0.18 s); the buffer is 0.25 s for
  that reason. If "with a jump buffer the early press still jumped" fails on NTSC and
  passes on PAL, the landing came later than worked out here: note the frame, and the
  check wants its second press moved (not a fix in the engine).
- Then by hand (`--run`), with **two real controllers**: each walks its own character
  (left stick or d-pad), R1 runs, ✕ jumps, ○ crouches. Press ✕ again just before
  player one lands: it jumps again at once. The same on player two does nothing. Pull
  controller 2 out while its stick is pushed: player two must stop (every action is
  let go), and walk again when it is plugged back in.
- `./x ps2 players --release --test` and `./x ps2 motor --release --test` must be as
  they were: the action map and `MoveIntent` are unchanged underneath.

## Measure

- The `work ... us` on the `frame 390:` line (PC release: about 4300, nearly all of it
  drawing).
- What filling the states costs: the example has three. Spawn 100 more
  `ActionState::default()` and compare `update_micros` with and without them.
  Expected: one pass over them a frame, 16 actions each (about half a kilobyte copied
  and stepped per state); if it is over 300 µs for the hundred, `ActionState::step` in
  `action_state.rs` is the place to look (the per-action loop could skip actions that
  are up and were up).
- The program's size (`target/ps2/release/actors.elf`) beside `motor.elf`.

## Write into the docs

- docs/input.md, "Input as a component: ActionState": replace "Not run on a console
  yet" with what was seen, and add the cost of a hundred states to the list at the end
  of the section.
- README.md: the `actors` row's console column and the feature row.
- CHANGELOG.md: the three entries.
