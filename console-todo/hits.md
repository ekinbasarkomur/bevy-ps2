# Hit areas, projectiles and shots (`Hitbox`, `Projectile`, `Shoot`)

Ran on a PAL console, which put out 60 Hz, on 27 December 2026: `hitboxes` 12 of 12 (the
hit area on in frames 37 to 48, 97 to 108 and 157 to 168), `projectiles` 17 of 17. Since
then health and teams have moved from the engine to `crates/rules`: **not run again**.
The guide is [docs/hits.md](../docs/hits.md).

If a TV does not take 60 Hz, set `region: None` in the example. At 50 Hz the check "the
hit area was on once a swing" allows 11 to 14 frames and will see about 10.

## By hand

- `hitboxes`: □ slashes and ✕ swings the flail; the red capsule is on only during the cut.
- `projectiles`: ✕ fires every lane.

## Measure

Use `FrameStats::work_micros` with and without the feature, or the frame log
(`--features=bevy_ps2/frame-log`).

- **One active `Hitbox`** on a frame it moved further than its thickness: up to seven
  capsule questions (`HitStats` counts them). Expected well under 0.1 ms with the
  example's six colliders. Then with 64 colliders in reach.
- **The `Health` system** of `crates/rules` with 6 and with 64 healths and no hits.
  Expected a few microseconds ([rules.md](rules.md)).
- **One `Projectile`** a frame: a ball sweep through the level and one through the
  colliders; time one at 150 metres a second (2.5 metres a frame) too.
- **32 projectiles at once** (the stop lane's `Launch` every frame without a magazine):
  the frame's work, and whether spawning one entity a frame shows.
- **`Shoot`**: one `first_hit` per shot.

Write the figures into docs/hits.md, section 13 "Costs and limits".
