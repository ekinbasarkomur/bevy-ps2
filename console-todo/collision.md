# Collision and movement (`bumps`, `hopper`, `scene`)

Ran on a PAL console on 27 December 2026: `bumps` 19 of 19 (4.0 ms of work a frame),
`hopper` 12 (4.8 ms), `scene` 18 (3.0 ms), `rally` 8, `dusk` 23, `sweeps` 12 (7.1 ms).

**200 more colliders cost 1.28 ms a frame** (307 µs after `Update` without them, 1,590
with; 25 pairs). Expected was 0.2 to 0.5 ms, and over 1 ms was to be looked into:
`overlaps` in `crates/bevy_ps2/src/collide.rs` is the first place. docs/collision.md,
section 6, still has the estimate.

## By hand

- `bumps`, the script (about ten seconds): the box walks, takes a coin, steps onto the grey
  kerb and off it without a hop; the red door slides up as it comes near and drops again
  behind it; `DOOR OPEN`, then `SEEN` (the cube on the far post turns red); up the ramp,
  over the gap, `DONE`. Close behind the wall the camera comes forward and does not jitter.
- `bumps`, then you: walk into walls at an angle (slide, not stick or shake), walk off the
  ledge (fall), jump (✕), stand on the plate before the door and step off it.
- `hopper` and `scene`: walking and jumping. In `scene` the player steps up small ledges
  and falls off them.
- The starter: `./x new tcheck`, start it, then remove `games/tcheck` and
  `git checkout Cargo.lock`. It should walk as `scene` does.

## Not a console matter

- A trigger from Blender itself: add an Empty (Cube), scale it, give it a custom property
  `Trigger`, export the level, and see that walking into it sends `OverlapStarted` with
  the size the empty shows. Check that `Layers` = 4 arrives as that number.

## Measure

- `Collision::ray` (one segment a frame for the watcher, two for the camera in `bumps`):
  expected far under 100 µs each.
