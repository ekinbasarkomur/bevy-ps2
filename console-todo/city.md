# The three distances in a city (`examples/city`)

25 of 25 checks on a PAL console on 28 December 2026, with the loader as it is now
("all of it as one number": `0xe7aee010`). "over budget", "errors" and "waits" were 0; tiles
took 243,836 B of heap, prop files 100,600 B. The times are in `docs/distances.md`.

If the car's check fails at one rate only, its `Ahead` (in `make-city.py`) wants moving, not
the engine.

## By hand (after the tour of about eleven seconds)

Walk the long street. Look for:

- a hitch when a tile arrives;
- buildings changing version in plain sight with the fog off (d-pad down): are the
  switches at 27 m and 53 m seen on a TV?
- the ground's edge with each piece size (d-pad up);
- a car or bin that flickers at the edge of its distance.

## Measure

- **A tile arriving**, from a disc: `TileStats::most_micros`, and the time from the first
  part read to the tile's objects being there.
- **Prop files by distance**: the time and the hitch of a tower's version changing
  (`TileStats::swaps`).
- **Cutting on the CPU**: 4.5 ms at the corner and 8 ms down the street go into meshes at
  the edge of the view. Which ones, and would smaller pieces of the buildings help?
