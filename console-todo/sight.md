# Sensors and following (`LineOfSight`, `GroundProbe`, `SpringFollow`, `Follow2d`)

`guards` ran on a PAL console on 27 December 2026: 21 of 21 checks.

## By hand (`guards`, after its script of about fourteen seconds)

- Walk up behind the blue guard (it does not notice), step in front of it (it turns red and
  runs at you), run away along the edge (after about 1.5 s out of its sight it stops, turns
  orange and looks round for 2 s, then walks back green and patrols blue).
- North of the wall across, the words at the top say `SENTRY: NOTHING`, south of it
  `SENTRY: YOU`.
- The drone trails a running player and comes to rest over a standing one without bobbing;
  its shadow stays on the ground under it. The radar (bottom right) stands still for small
  steps and scrolls for long ones.

## At 60 Hz

- The script counts frames, so the player covers less ground. If a check of the story fails
  only there, the script wants changing, not the engine.

## Measure

- 40 more `LineOfSight::of(player).range(30.0).all_round()` on the ground: `update_micros`
  with `every(1)` and with `every(4)`. Over 1 ms for 40 looks a frame: look at
  `Collision::segment` on long lines, and recommend `every` in docs/sight.md.
- The same for `LineOfSight::of_layers(..)` with 20 colliders on the layer (each look goes
  over every collider once per candidate, up to four).
- 50 `GroundProbe`s and 50 `SpringFollow`s: expected next to nothing.

For docs/sight.md, "Costs and limits", and docs/camera.md, sections 8b and 8c.
