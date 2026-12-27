# Draw distance (`DrawDistance`, `DrawWithin`, `DrawCell`)

`draw-distance` ran on a PAL console on 27 December 2026: 23 of 23 checks, the triangles
are the PC's, the times are in `docs/draw-distance.md`.

## By eye

- The edge of the ground is a ragged line of whole 32 m pieces about 60 m out, with crates
  appearing whole; nothing flickers at the edge.
- The reed (yellow, at the far end) sways from its first frame in view and does not stand
  in its rest pose.

## Measure or try

- **Resting skins** with many figures out of range (spawn ten reeds): `late_micros` with
  and without `.resting_skins()`. In the city one or two figures rested.
- **Fog** by eye: is nothing seen to appear with `Fog::new(sky, 30.0, 52.0)` at 60 m?
