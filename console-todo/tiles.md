# Large worlds (`fields`, `streaming`, `lod`)

On a PAL console on 27 December 2026, **with the files through the network** (`host:`):

- `fields`: 15 of 15, the worst frame loading for 5.9 to 6.1 ms (26.3 before loading was
  cut into small parts). 60,864 B of heap a tile.
- `streaming`: 10 of 10, 6.0 ms (11.9 before). Its test is silent for 41 s.
- `lod`: 8 of 8 on `develop`, before the new loader was merged; at most 27,692 B a version.
  With the new loader 7 of 8, without the mended check of the pillar.
- The breakdown by kind of part is in `docs/tiles.md`, section 4. The network's answers
  vary by 2 or 3 ms: with longer pieces one run in two had a frame of 8,008 µs, so pieces
  are cut for 5 ms.

## Run again

One rule changed after those runs (a kind of question not put yet counts as a whole
budget), which touches the first second only:

```sh
./x ps2 fields    --release --test   # 15 checks, twice
./x ps2 streaming --release --test   # 10 checks
./x ps2 lod       --release --test   # 8 checks
```

## From a disc image and a USB stick: not tried

`./x ps2 fields --release --iso`. What a tile takes to load there decides how much larger
than the spawn radius a load radius must be. `longest part: device` cannot be shortened if
it is one question. **The figures are only printed, and a program started from a disc or a
stick has nowhere to print to**: `fields` must first write them on the screen (its `hud`
shows the counts only). By eye, without that: does the picture stop when a tile comes in?

## By eye (`fields`)

- The runner never jumps or sinks at x = 64, 192, 320 (the seams).
- The beacon at x = 315 changes from its coarsest version (a box) to finer ones as the
  runner nears, and back; no frame where it vanishes.
- A tile that came in after another left has its own textures (a wrong stretch of video
  memory would show as another tile's checker).
