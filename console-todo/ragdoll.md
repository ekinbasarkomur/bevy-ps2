# Console checklist: ragdolls, ropes and chains (branch `feat/ragdoll`)

Temporary: delete this file after the console run. Nothing below has been run on a
console; `examples/ragdoll` passes on PC (release) and web, and the engine's tests pass.

## Run

```sh
./x ps2 ragdoll --release --test   # expect 10 passed, 0 failed
```

## Write down (from the `frame 900:` line)

- `a step A us mean, B us worst`: one step of the 17-point figure lying on the steps,
  timed 200 times at the check frame. PC (Apple M-series, release): 20 to 40 µs mean.
  Expected on the console: about 30 times that, 0.6 to 1.2 ms. Over 2 ms, a game can
  afford one limp body and no more: look first at the sweeps (`Collision::sweep_ball`,
  two or more for every point a step) in `crates/bevy_ps2/src/ragdoll.rs` (`step`).
- `settled [Some(a), Some(b)]`: frames to come to rest after going limp and after being
  let go. Floats on the console's FPU round differently, so the fall differs; it must
  still settle within 300 frames and pass every check.
- `rigid sticks off by ... % at rest (... % while it moved)` and the bones' gaps: PC
  0.16 % at rest and 4 % moving. Note what the console gives.
- `work ... us` and the program's size (`target/ps2/release/ragdoll.elf`).

## Then

Put the step time into docs/collision.md (section 2f, "What it costs"), the Ragdoll row
of docs/optimise/physics.md and docs/optimise/status.md ("built, run on a console"),
and the CHANGELOG entry.
