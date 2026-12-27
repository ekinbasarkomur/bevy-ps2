# Draw distance (`DrawDistance`, `DrawWithin`, the converter's `DrawCell`)

Run on a console on 27 December 2026: 23 checks pass, the triangles are the PC's, the
times are in the guide. The guide is
`docs/draw-distance.md`.

## Run

```sh
./x ps2 draw-distance --release --test
```

- Expect 23 checks passed, and the table of triangles it prints to be the PC's (the
  counts do not depend on the machine): whole ground 11,701 without and 8,701 with the
  distance; 64 m pieces 9,831 and 1,416; 32 m pieces 8,793 and 655; 16 m pieces 8,354
  and 510.
- The level has 1,348 meshes and the scene about 1,600 entities with a mesh: watch the
  loading time and the free memory at the start.
- Then by hand (`--run`): the edge of the ground should be a ragged line of whole 32 m
  pieces about 60 m out, with crates appearing whole; nothing should flicker at the
  edge. The reed (yellow, at the far end) must sway from its first frame in view, not
  stand in its rest pose.

## Left to do

- By hand (the last point above): the edge of the ground, flicker, the reed.
- **Resting skins** with many figures out of range (spawn ten reeds): `late_micros` with
  and without `.resting_skins()`. In the city one or two figures rested.
- **Fog** by eye: is nothing seen to appear with `Fog::new(sky, 30.0, 52.0)` at 60 m?
