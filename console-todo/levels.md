# Console checklist: levels and loading (branch `feat/levels`)

Temporary: delete this file after the console run. Nothing below has been run on a
console; all of it passes on PC (debug, release) and web, and `levels` compiles for the
console.

## Run

```sh
./x ps2 levels --release --test    # new example: expect 20 passed, 0 failed
./x ps2 scene  --release --test    # the scene loader was rewritten: expect 18 passed
./x ps2 rally  --release --test    # expect 7 passed
./x ps2 hopper --release --test    # expect 12 passed
./x ps2 gallery --release --test   # expect 12 passed
./x ps2 dusk   --release --test    # expect 23 passed
./x ps2 puppet --release --test    # expect 10 passed
./x ps2 cubes  --release --test    # crc 0x97fc3c44 (mesh lookup was touched)
./x ps2 sprites --release --test   # crc 0x8ed348e4 (texture lookup was touched)
./x ps2 pictures --release --test  # crc 0xdd665415
```

## Write down

- From `levels`: the `visit N: Figures { heap, video_kb, .. }` lines. Visits 7, 9, 11
  must equal visit 5, and 8, 10, 12 visit 6 (the checks say so), and the `by hand:`
  line must repeat its second `loaded` figure. The numbers themselves
  go into `docs/levels.md` section 7.
- `loading frames [...]`: how many frames each loading screen was up. On PC it is
  15 and 10. Over `host:` it will be the same count, but each frame as long as its read.
- Watch the bar with a stopwatch: how long a level takes to come in over `host:` and
  from a disc image (`./x ps2 levels --release --iso`). If single frames visibly hang,
  note which part (the console prints nothing per part; add a `println!` of
  `stats.period_micros` in `loading_screen` for the run).
- `work ... us` of `rally` and `scene` against the last recorded ones: a game that
  never unloads must cost what it did. Then, in `levels`, the `work` printed on the
  twelfth visit: there every mesh and texture is looked up the second way (ids from
  after an unload).
- Program size of `levels` (`target/ps2/release/levels.elf`); it uses `bevy_state`,
  like `menu`.

Put the numbers in `docs/levels.md` (sections 4 and 7), the changelog entry and the
roadmap, and set the README rows to ✅.

## Look at on the TV

`./x ps2 levels --release --run`:

- A dark screen with `LOADING` and a bar that fills in steps; then the hamlet with two
  gems turning over its lanterns, and a line of text with the free video memory.
- After under a second the loading screen again, then the pond with a lantern over each
  of its four stepping stones. And so on, twelve visits; then ✕ switches.
- Top, left of the middle: a small square picture (a texture of the hamlet) on the
  first visit only. From the second visit on that spot shows the level behind it.
  Nothing should flicker there, and no garbage should appear in its place.
- No white square in the middle of the screen at any time, and no magenta cube: both
  are entities with ids that were unloaded before the first frame.
- No leftovers of the previous level in any visit, and no wrong textures (a wrong
  texture would mean video memory was reused while still referred to).
- Press ✕ quickly many times, also while the bar is filling: the game should keep
  switching and never crash.

## Could not be checked here

- `File::size` on the console (`lseek` to the end and back) on `host:` and `cdrom0:`,
  and reading a file in 64 KB pieces from a disc.
- Whether music from a file keeps playing while a level loads (expected to stutter
  when a read is slow; say what is heard).
- The markers and templates were tried with the levels of `scene` and `hopper`, whose
  objects already had names; no new Blender file was made for it.
