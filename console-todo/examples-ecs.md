# `bricks`, `hopper` and `bot`, played by hand

All three passed on a PAL console on 27 December 2026, after `bricks` and `hopper` had
been moved to the engine's components: `bricks` 8 of 8 (2.4 ms of work a frame), `hopper`
12 of 12 (4.8 ms), `bot` 14 of 14 (2.3 ms). `bricks` printed `52 lanterns left, score 50`
where a PC prints `54 lanterns left, score 30`: it moves by the real clock.

- `bricks`: the left stick and the d-pad steer, ✕ serves. START after the last life begins
  a new game (the wall hangs again one frame after the press).
- `hopper`: the stick walks, ✕ jumps (one sound a jump, none for a press in the air), START
  starts again. Look at how it turns (a steady speed) and at a fall into the water (under
  the water for one frame, then back at the start).
- `bot`: a white square, two blue ones; the nearer turns yellow, then red and comes; orange
  while it searches; "CAUGHT" in the middle when it reaches you; START plays again. Its
  script counts in seconds and should pass at 60 Hz as well: not run there.
