# The three distances in a city (`examples/city`)

25 of 25 checks on a PAL console on 27 December 2026, three runs with the same number
(`0x414053cd`; a PC `0xbe9f7232`), with the loader as it was before streaming was cut into
small parts. With the new loader the last runs gave **23 of 25** (the car that comes back,
and the fog that must leave out nothing) and another number each time. Both checks have
been mended since (the tour stops the game's clock until the world is in; the triangles are
counted in a view that stands still), but **that program has not run on a console**.
The times are in `docs/distances.md`.

## Run

```sh
./x ps2 city --release --test      # 25 checks; twice
```

- The same number both times is what matters. It may be another one than `0x414053cd`, as
  the tour has changed: write it down.
- If the car's check fails at one rate only, its `Ahead` (in `make-city.py`) wants moving,
  not the engine.
- "over budget" and "waits" must stay 0. (Seen: tiles 243,836 B of heap, prop files
  100,600 B.)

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
