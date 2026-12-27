# The three distances in a city (`examples/city`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions, 3,003 KiB of RAM of 4,096 with nothing loaded); never run on one. The
guide is `docs/distances.md`, the tour of the example `docs/city.md`.

## Run

```sh
./x ps2 city --release --test
```

- Expect 25 checks passed.
- The tour's waits are in seconds and its speeds in metres a second, so PAL and NTSC
  walk the same street; the frame numbers differ. The check that a car "came back
  into sight in its place" depends on the game's clock at the corner (5.6 s). Over the
  network the first tiles take seconds, and with small loading parts it failed; the
  tour now stops the clock (`Time<Virtual>`) until the first tile is in, and again at
  the first stop until nothing is being loaded. **That last change has not run on a
  console yet.** If the check still fails on one region only, note which: it wants the
  car's `Ahead` (in `make-city.py`) moved, not a change in the engine.
- The triangle counts at the corner should be the PC's, or near (a car or pedestrian
  may be a frame off): 2,875 without a draw distance; 1,170 at 80 m with pieces of
  32 m; 1,937 with 64 m; 932 with 16 m; 1,586 at 120 m; 986 at 60 m; 836 at 40 m.
- The line "all of it as one number" is `0x8367b610` on a PC and in a browser. Run twice: the same
  both times is what matters. Another number than the PC's is expected if the frame
  rate or a float's last bits differ; write it down.
- Memory: the PC used 286 KB of heap for six tiles and 165 KB for eight prop files.
  The console's pointers are half the size (the web page used 246 KB and 101 KB).
  Check that "over budget" and "waits" stay 0, and how much heap is free at the start.
- Then by hand (`--run`): walk the long street. Look for: a hitch when a tile
  arrives; buildings changing version in plain sight with the fog off (d-pad down);
  the ground's edge with each piece size (d-pad up); a car or bin that flickers at
  the edge of its distance.

## Measure

Write the numbers into `docs/distances.md`: the table "Starting values" says they are
estimates until this is done, and section 7 says the price of small pieces is a time
still to be measured.

- **Frame time by draw distance and piece size.** Standing at the corner (x = 215 on
  the long street), `FrameStats::profile` for each of d-pad left/right (40, 60, 80,
  120 m, off) with each of d-pad up (64, 32, 16 m): `work_micros`, `draw_3d_micros`,
  `late_micros`, `vu1_wait_micros`. Fifteen rows. The question: which piece size is
  fastest at 80 m? Pieces of 16 m draw 932 triangles against 1,170, and have 291
  meshes too far against 77, each looked at every frame.
- **With and without fog** (d-pad down) at 80 m and at 120 m: fog is worked out for
  every corner drawn. What does it cost?
- **The cost of the distance test.** `late_micros` with the distance on and off at the
  same place: about 165 meshes shown and about 1,000 entities alive. Then with
  `DrawDistance::every(4)` (one line in `lib.rs`).
- **Levels of detail.** With the fog off, are the switches at 27 m and 53 m seen on a
  TV? Too near and the pop shows; too far and triangles are wasted. Count
  `draw_3d_micros` at the square with the blocks' `LodDistance` at 27/53 and at
  40/80 (`LOD_NEAR`, `LOD_FAR` in `make-city.py`).
- **A tile arriving.** Walk east from the start; the two last tiles load at about
  x = 92. `TileStats::most_micros` (the PC: about 3 ms a frame at most, within the
  budget of 4), the longest frame while it loads, and the time from the first part
  read to the tile's objects being there. From a disc and from the host.
- **Prop files by distance.** The towers' versions are three files each: the time and
  the hitch of a version changing (`TileStats::swaps`), walking up to the first tower.
- **Always-drawn buildings.** With the distance at 40 m, about 60 buildings are still
  drawn in 10 triangles each. Is that cheaper than it looks, or would a far limit on
  buildings (say 150 m) pay?
- **Pedestrians.** `late_micros` and `work_micros` with three and six in range, and with
  `resting_skins()` taken off: what the resting saves.
