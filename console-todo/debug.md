# Console checklist: feat/debug (DebugPlugin: debug drawing, overlay, fly camera, clock)

`debugs` ran on a PAL console on 2026-12-27: first 39 of 41, then 41 of 41. Found and fixed: a line
on a whole pixel lost a sixteenth of its width there and was not drawn. The overlay cost
637 to 641 us (`cost_micros`), one frame with it took 2.8 ms in all. The looks and
the other times below are still owed.

## Run

```sh
./x ps2 debugs --release --test    # 41 checks
./x ps2 quads --release --test     # crc 0x3d83e41d must still hold; note the ELF's size
./x ps2 cubes --release --test     # crc 0x97fc3c44
./x ps2 rally --release --test     # 7 checks; `work ... us` must not have moved
./x ps2 scene --release --test     # 18 checks
```

`quads`, `cubes`, `rally` and `scene` do not switch the `debug` feature on, so their
programs must be the size they were before this branch (the web build of `quads` is
the same to the byte: 2 988 238).

## What to expect from `debugs`

A recording holds the controller for about four seconds (the checks are reported at
frame 210), then the pad is live. The likely places for a difference from the software
model:

- **Line pixels** (`a line is on the pixels between its ends`, `a box has its edges`,
  `a ball is three circles`, the collider checks): each looks for the line's exact
  colour within one pixel of where `View::world_to_screen` puts the point. A line is
  two flat triangles one pixel wide; the chip's triangle coverage is modelled and
  measured, but the corners here are computed on the CPU in floats, and the scene's
  meshes go through the vector unit. If a check fails, look at the TV: is the line
  there, a pixel or two off?
- **`with the depth test a line behind a wall is hidden` / `lines in the open and on
  the ground still show`**: a debug line's depth is `65535 * (1 - z/w)` plus 48, worked
  out on the CPU; the wall's and the ground's come from the vector unit. A line lying
  on the ground must not flicker or be half hidden. If it is, the constant `NEARER` in
  `crates/bevy_ps2/src/debug/draw.rs` is too small for the console's depth arithmetic.
- **`what was drawn is gone the frame after`, `with nothing asked for the picture is
  the level's own`, `after all that ...`**: compare the whole picture's checksum with
  frame 5's. They need the 3D scene to be drawn identically every frame on the console.
- **`the bars stand for the times in FrameStats`**: exact equality with the numbers of
  the same frame; should hold.
- **Timing checks** (`the left stick flies it ...`, `in slow motion ...`, `three
  presses ... exactly three frames`): they allow for a frame's jitter and assume the
  console holds its frame rate in this small scene. On an NTSC console everything is
  scaled to 60 Hz (a PC run with `PS2_REGION=ntsc` passes).
- Debug drawing is sent in a second packet after the frame's own `send_and_finish`,
  with a FINISH of its own. If the picture tears or a check hangs with debug drawing
  on, that is the place to look.

## Measure

- `./x ps2 debugs --release --run`, then SELECT + L1 + R1: the last line of the overlay,
  `DEBUG DRAWING n US`, is what the overlay itself cost in the frame before. Write it
  down (PC: 300 to 600 µs, which says nothing about the console). Compare `WORK` with
  the overlay shown and hidden.
- With SELECT + L1 + □ as well (colliders and level collision: about 140 lines): the
  same number again. For a full load, the flood of 2048 lines at frame 16 of the test
  is one frame only; if a figure per line is wanted, draw a `grid` of a known number of
  lines every frame in a scratch game and read `DEBUG DRAWING`.
- Program size of `debugs.elf`, and of `quads.elf` against the last release.

## Look at on the TV

- The overlay: inside the picture on a tube TV (it is at the safe area's top left
  corner)? Is the 8-pixel text readable on an interlaced picture? Do the bars move
  sensibly, and does `WORK` agree with what `FrameStats` prints?
- Lines: one pixel wide on an interlaced TV may shimmer when they are nearly level.
  Note whether they need to be two pixels wide there.
- SELECT + L2 + R2: fly round (left stick moves, right stick looks, L1/R1 down/up, R2
  faster). The game underneath stands still; the same buttons hand back and the game's
  camera is where it was.
- SELECT + START, then SELECT + d-pad right a few times: nothing moves by the game's
  clock between presses. SELECT + d-pad down: slow motion.

## Could not be checked here

- Anything on a console: speed, the second packet per frame, depth agreement with the
  vector unit, how the lines look.
- The PC build in a window (`--run`) was not looked at by a person; only the scripted
  checks ran.
