# Console checklist: feat/auto-lod (automatic levels of detail)

The converter part (`tools/lod.py`, `tools/gltf2scene.py`) runs on the development
machine and needs no console. What a console must show is the example drawing the
converted versions. Built and linked for the console (`./x ps2 auto-lod --release`: no
forbidden instructions, 1998 KiB of RAM); not run on one. Delete this file after the run.

## Run

```sh
./x ps2 auto-lod --release --test      # 9 checks
./x ps2 extras --release --test        # the rock's versions made by hand: still 19 checks
```

## What to look at

- The 8 checks pass as on the PC and the web: the statue's versions are 2,000, 500,
  160 and 40 triangles at 0, 8, 16 and 30 m, switched each way once.
- The statue's texture looks the same as on the PC at every distance (the coarser
  versions are drawn with the top version's 256x256 texture; the smaller ones are
  loaded but not shown, see docs/lod.md "Limits").
- The frame's work time (`FrameStats::work_micros`, printed by `--report` runs, or the
  overlay) with the statue up close (2,000 + 3,840 triangles) and far (40 + 38): write
  both into docs/lod.md, "What it costs", as the measured saving.
