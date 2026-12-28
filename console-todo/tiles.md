# Large worlds (`fields`, `streaming`, `lod`)

All passed on a PAL console on 28 December 2026, **with the files through the network**
(`host:`): `fields` 15 of 15, `streaming` 10 of 10 (its test is silent for 41 s), `lod` 8 of 8.
The worst frame loads for about 6 ms; a tile of `fields` takes 60,864 B of heap. The breakdown
by kind of part is in `docs/tiles.md`, section 4. The network's answers vary by 2 or 3 ms: with
longer pieces one run in two had a frame of 8,008 µs, so pieces are cut for 5 ms.

## From a disc image and a USB stick: not tried

`./x ps2 fields --release --iso`. What a tile takes to load there decides how much larger
than the spawn radius a load radius must be. `longest part: device` cannot be shortened if
it is one question. A program started from a disc or a stick has nowhere to print to:
read the figures **on the screen** (LOAD MOST, DEVICE, WAITS). Does the picture stop when a
tile comes in?

## By eye (`fields`)

- The runner never jumps or sinks at x = 64, 192, 320 (the seams).
- The beacon at x = 315 changes from its coarsest version (a box) to finer ones as the
  runner nears, and back; no frame where it vanishes.
- A tile that came in after another left has its own textures (a wrong stretch of video
  memory would show as another tile's checker).
