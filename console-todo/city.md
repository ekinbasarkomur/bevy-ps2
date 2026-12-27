# The three distances in a city (`examples/city`)

Run on a console on 27 December 2026 (PAL): 25 checks pass, two runs print the same
number (`0x414053cd`; a PC `0xbe9f7232`), the times are in `docs/distances.md`. The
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
  may be a frame off): 2,786 without a draw distance; 1,236 at 80 m with pieces of
  32 m; 1,737 with 64 m; 932 with 16 m; 1,586 at 120 m; 986 at 60 m; 836 at 40 m. (The
  console: 2,833, 1,233, 1,934, 932, 1,583, 983, 833.)
- The line "all of it as one number" is `0xbe9f7232` on a PC and in a browser. Run twice: the same
  both times is what matters. Another number than the PC's is expected if the frame
  rate or a float's last bits differ; write it down.
- Memory: the PC used 286 KB of heap for six tiles and 165 KB for eight prop files.
  The console's pointers are half the size (the web page used 246 KB and 101 KB).
  Check that "over budget" and "waits" stay 0, and how much heap is free at the start.
- Then by hand (`--run`): walk the long street. Look for: a hitch when a tile
  arrives; buildings changing version in plain sight with the fog off (d-pad down);
  the ground's edge with each piece size (d-pad up); a car or bin that flickers at
  the edge of its distance.

## Left to do

- By hand (the last point above), and by eye: are the switches of detail at 27 m and 53 m
  seen on a TV with the fog off?
- **A tile arriving.** `TileStats::most_micros`, the longest frame while a tile loads, and
  the time from the first part read to the tile's objects being there, from a disc.
- **Prop files by distance.** The time and the hitch of a tower's version changing
  (`TileStats::swaps`).
- **Cutting on the CPU.** 4.5 ms at the corner and 8 ms down the street go into meshes at
  the edge of the view: which ones, and would smaller pieces of the buildings help?
