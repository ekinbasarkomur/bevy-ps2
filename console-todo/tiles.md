# Console checklist: large worlds (branch `feat/tiles`)

Temporary: delete this file after the console run.

## Done, with the files through the network (`host:`)

- `fields` failed one check on its first run: the worst frame loaded for 26,282 us
  against 8,000. Streaming now loads in smaller parts (`crates/bevy_ps2/src/scene/arrive.rs`). Two runs
  since: 15 passed, the worst frame 6,069 and 5,914 us; the longest question to the
  network 5,702 and 5,380 us, the engine's longest part 1,125 and 1,123 us.
- `streaming`: 11,900 us before; now 10 passed, 5,969 us (network 4,321, engine 436). Its
  test is silent for 41 s: run it with `-t 110`.
- Heap per tile in `fields` 60,864 B on the console (66,080 on a PC), video memory 2 KB on both.
- The breakdown by kind of part is in `docs/tiles.md`, section 4. The network's answers
  vary by up to 2 or 3 ms from one to the next: with longer pieces (a read of 8 KB, usually 5 to
  6 ms) one run in two had a frame of 8,008 us, so pieces are now cut for 5 ms.

## Still to do

The console stopped answering before these could run with the last change:

- `fields` (twice) and `streaming` once more: after the runs above one rule changed (a kind of
  question not put yet counts as a whole budget; it always waited for the next frame
  before), which touches the first second only.
- `tiles` and `levels` (their loader's code was only rearranged), `lod` (its pillar check
  is mended on `develop`), and `city`, whose tour now waits for the world with the
  game's clock standing.

## Run

```sh
./x ps2 fields    --release --test   # new example: expect 15 passed, 0 failed
./x ps2 streaming --release --test   # new example: expect 10 passed
./x ps2 lod       --release --test   # new example: expect 8 passed
./x ps2 extras    --release --test   # Lod changed (any number of meshes): crc 0x45d6fbfa
./x ps2 levels    --release --test   # the store can free one scene now: expect 20 passed
./x ps2 scene     --release --test   # the loader keeps the ledge block: expect 18 passed
./x ps2 ledges    --release --test   # Ledges gained pieces: expect its count
./x ps2 climb     --release --test
./x ps2 cubes     --release --test   # crc 0x97fc3c44
./x ps2 sprites   --release --test   # crc 0x8ed348e4 (texture allocation was touched)
./x ps2 pictures  --release --test   # crc 0xdd665415
./x ps2 quads     --release --test   # crc 0x3d83e41d
```

Then `python3 tools/size-guard.py ps2`: hello, quads and rally must not have grown.

## Write down

- From `streaming` and `lod`: the same line's loading time, `heap per prop`, `per
  version`.
- From a disc image (`./x ps2 fields --release --iso`): the same, read from the disc, and from
  a USB stick: `longest part: device`, which no change here can shorten if it is one
  question. This is the number
  that decides how much larger than the spawn radius a load radius must be.

## Look at

- `fields`: the runner never jumps or sinks at x = 64, 192, 320 (the seams).
- The beacon at x = 315 changes from its coarsest (a box) to finer versions as the runner
  nears, and back; no frame where it vanishes.
- Textures of a tile that came in after another left are right (each tile slot has its
  own stretch of video memory; a wrong stretch shows as another tile's checker).
