# Console run: time, tweens and random numbers (branch `feat/tween`)

Nothing of this branch has run on a console. Delete this file once the run is done and
the docs say what was seen.

## Run

```sh
./x ps2 tweens --release --test     # 22 checks on a console (21 + "a frame's work fits the frame")
./x ps2 tweens --test               # the debug build too: overflow checks are on
./x ps2 forage --release --test     # 10 checks; now places things with the engine's Rng
./x ps2 sparks --release --test     # 6 checks (+1 on a console); now uses the engine's Rng
./x ps2 quads --release --test      # 7 checks, framebuffer crc32 = 0x3d83e41d
./x ps2 rally --release --test      # 7 checks
./x ps2 scene --release --test      # 18 checks
```

## Checks that matter most on the console

- `twelve stars are where the seeded generator puts them on every platform` and
  `the generator's numbers are the known ones`: the integer core of `Rng`, and
  `next_f32` (compared exactly: `Rng::new(1).next_f32() == 1056 / 2^24`).
- `all 16 quads are where their curves say` prints `rows: N pixels from their curves at
  worst` (0.002 on a PC). The elastic curves use `powf` and `sin` from libm, the bounce
  ones only arithmetic. Note the number; a pixel or more means a float routine differs.
- `FixedUpdate ran once for every 40 ms of Time` and `a repeating Timer beat once for
  every 250 ms`: Bevy's `Time<Fixed>` and `Timer` on the real clock. They do 64-bit
  `Duration` arithmetic every frame.
- `Bevy's delayed command was carried out`: `commands.delayed()` (a `HashMap` and a
  command queue inside bevy_time).
- `the cube is turned as far as its curve says`: `Quat::slerp` on the console's floats
  (tolerance: dot > 0.9999).

## Look at on the TV

- Sixteen rows of small squares going right and back, each differently; the back and
  elastic rows cross the two thin lines, the others stay between them. No row jumps.
- The VALUE bar grows to the right line and stops. The COOLDOWN bar refills twice a
  second while ✕ is held (held by the script for the first 200 frames, then by you),
  and a shot flies right, turning from gold to red.
- 1.5 s in, twelve stars pop up bottom left (they overshoot a little, then settle);
  a second later the words DELAYED COMMAND appear.
- Bottom middle: a square runs round a path, a white sprite fades out and in, the title
  changes between gold and blue; bottom right a red cube turns there and back. The cube
  is near the edge of the picture: say if a TV cuts it off.

## Measure

- `frame 200: ... work N us` from the output of `tweens` (16 looping tweens, 4 more,
  12 finished ones, a delay, a cooldown, a fixed step every other frame).
- Program size: `ls -l target/ps2/release/quads.elf` on this branch and on
  `integration`. On the web build a game that uses none of this grew by 22 KB
  (2,739,773 to 2,761,536 bytes); the console figure is unknown.
- `quads` and `rally`: `work ... us` against `integration`, to see what the one extra
  system (`jobs::run`, an empty list there) costs per frame.

## Could not be checked here

- Only compiled for the console (`cargo rustc --target ps2-ee.json`, no link): whether
  `bevy_curve` and its `powf`/`exp2` link against the console's libm is not known.
- `Rng::range` and tween positions use float arithmetic, which on the console can differ
  from a PC in the last bit; no check compares those exactly.
- NTSC (60 Hz): the checks take the frame rate from the screen height, but only the PAL
  path was run (the PC and web builds are PAL).
