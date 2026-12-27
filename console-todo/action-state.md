# Input as a component (`PlayerInput`, `ActionState`, `MoveFromAction`)

`actors` ran on a PAL console on 27 December 2026: 16 of 16 checks, 2.8 ms of work a
frame. `players` and `motor` passed too. The input there is a recording; no person has
held a controller.

## By hand (`actors`, two controllers, after its script of about eight seconds)

- Each controller walks its own character (left stick or d-pad), R1 runs, ✕ jumps, ○
  crouches.
- Press ✕ again just before player one lands: it jumps again at once. The same on player
  two does nothing.
- Pull controller 2 out while its stick is pushed: player two must stop, and walk again
  when it is plugged back in.

## At 60 Hz

The script counts frames. The second press of the buffered jump comes 3 frames before
landing at 50 frames a second and about 11 at 60 (0.18 s; the buffer is 0.25 s). If "with
a jump buffer the early press still jumped" fails only at 60 Hz, the check wants its press
moved, not the engine changed.

## Measure

- Filling the states: spawn 100 more `ActionState::default()` and compare
  `update_micros`. Over 300 µs for the hundred: look at `ActionState::step`
  (`action_state.rs`). Write it into docs/input.md, "Input as a component".
