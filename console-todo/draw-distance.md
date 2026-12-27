# Draw distance (`DrawDistance`, `DrawWithin`, the converter's `DrawCell`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions, 2,299 KiB of RAM with its level); never run on one. The guide is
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

## Measure

Write the numbers into `docs/draw-distance.md`, "What it costs", in place of "has not
been measured".

- **The job's own cost.** `FrameStats::profile.late_micros` with the distance on and
  off, same view (the example's first 108 frames switch it on and off every 12 frames).
  It passes over about 1,600 mesh entities a frame and measures them all (`every` 1),
  or a quarter (`every` 4, during the flight). Expected to be the larger part of the
  cost: if it is over a millisecond, try `every(4)` and `every(8)`, and consider keeping
  the list between frames instead of building it each frame (`limit_with` in
  `crates/bevy_ps2/src/draw_distance.rs`).
- **The renderer's look-up.** `collect_micros` with the distance on and off: each mesh
  is looked up in the list of what is left out (a binary search).
- **What it saves.** `draw_3d_micros`, `vu1_wait_micros`, `work_micros` and
  `culled_meshes` for the eight measurements, and over the flight. The saving against
  the whole ground is the point of the feature; the saving against pieces without a
  draw distance (the edge of the view alone) is what the distance itself adds.
- **Which piece size.** `work_micros` for 64, 32 and 16 m at 60 m: fewer triangles with
  smaller pieces, more entities to pass over. Put the best size into the guide's
  "Choosing the size".
- **Resting skins.** With several skinned figures out of range (spawn ten reeds, or use
  `examples/puppet`'s figure): `late_micros` with and without `.resting_skins()`.
- **Fog.** `DrawDistance::new(60.0)` with `Fog::new(sky, 30.0, 52.0)`: check by eye that
  nothing is seen to appear, and write the pair of numbers that works into the guide.
