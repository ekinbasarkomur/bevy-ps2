# Console checklist: large worlds (branch `feat/tiles`)

Temporary: delete this file after the console run. Nothing below has been run on a
console; all of it passes on a PC and the web. None of it has been built for the console
either (no Docker where it was written): build first, and check the "no forbidden
instructions" line.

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

- From `fields`, the `frame 1800:` line: `loading at most N us a frame` (on a PC, 1.3 to
  4.4 ms), `heap per tile` (PC: 105176 B) and `video per tile` (PC: 2 KB). The heap and
  video numbers must be the same on the console; the time is the one to put into
  `docs/tiles.md` section 4.
- From `streaming` and `lod`: the same line's loading time, `heap per prop`, `per
  version`.
- Over `host:` a part is as long as its read: note whether any frame is visibly late
  while a tile comes in, and if so how long (the frame-time overlay, `DebugOverlay`).
- From a disc image (`./x ps2 fields --release --iso`): the same, read from the disc. This is the number
  that decides how much larger than the spawn radius a load radius must be.

## Look at

- `fields`: the runner never jumps or sinks at x = 64, 192, 320 (the seams).
- The beacon at x = 315 changes from its coarsest (a box) to finer versions as the runner
  nears, and back; no frame where it vanishes.
- Textures of a tile that came in after another left are right (each tile slot has its
  own stretch of video memory; a wrong stretch shows as another tile's checker).
