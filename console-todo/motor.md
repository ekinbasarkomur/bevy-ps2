# Characters moved by intent (`MoveIntent`), and moves that are not a walk

Ran on a PAL console on 27 December 2026: `motor` 16 of 16 (3.1 ms of work a frame),
`moves` 25 of 25 at 60 Hz (every dash and lunge a whole number of frames; the plunge landed
at 20.0 m/s), `walker` 15 of 15 (2.6 ms).
`moves` takes the push of a hit from `crates/rules` since: **not run again**.

## By hand

- `motor` (after about twelve seconds): walk, run (R1), crouch under the beam (○), climb
  the stairs, stand at the far edge, jump off (✕). Swing the camera with the right stick
  and push up: the character goes straight away from the camera, with no curve while the
  camera catches up.
- `moves` (after about six seconds): ○ dashes the way the character faces and cannot be
  steered; □ slides under the beam; ✕ then △ in the air comes straight down. Hold the stick
  through all of them: the walk comes back the frame the move ends, with no stand-still.

## At 60 Hz

- `motor` counts frames and covers less ground at 60 Hz. If a check of a place fails there
  only, the script wants changing, not the engine.

## Not tried on a console

- A character spawned with `MoveIntent { jump: true, .. }` on a floor must leave it in its
  first frame (a unit test covers it).

## Measure

- A crowd: 50 more `MoveIntent::default()` with `wish = Vec2::Y` in `motor`, and
  `update_micros` with and without them. Over 500 µs: look at the pass in `walk`
  (`motor.rs`). For docs/collision.md, "Moving by intent".
- The same crowd in `moves`, whose job looks up `MoveOverride`, `MovePush` and `Momentum`
  for each entity: expected a few microseconds a character more. If it is more than a tenth
  of the walk, look at `Given::drive`. For docs/collision.md, "What it costs".
