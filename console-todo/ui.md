# Console checklist: feat/ui (menus, panels, bars, anchors, fade, text box)

Nothing here has run on a console. Delete this file after the run.

## Run

```sh
./x ps2 screens --release --test   # 19 checks
./x ps2 menu --release --test      # 6 checks, unchanged; its menus now come from UiPlugin
./x ps2 quads --release --test     # crc 0x3d83e41d must still hold
./x ps2 sprites --release --test   # crc 0x8ed348e4
./x ps2 pictures --release --test  # crc 0xdd665415
```

## What to expect from `screens`

A recording plays the controller for about 13 seconds (the checks run at frame 638),
then the pad is live. While it plays, each frame counts as 1/50 s whatever the clock
says, so the checks do not depend on the console's timing. The likely places for a
difference from the software model:

- **"the fade covered the whole screen in its colour, twice"**: reads five pixels back
  from the covered frame and wants exactly black. The fade is a sprite of an 8x8 white
  texture stretched to 640x512 with alpha 128. If the chip leaves the picture a shade
  off black here, the pixels are printed (`covered: [...]`).
- **"nine-slice: ..." (three checks)**: pixels at the panel's corners and along its top
  edge. The edge pieces stretch 8 texels over 184 pixels; the middle piece 8 over 24.
  A seam or a neighbouring texel showing at a piece's border would fail these or be
  visible on the TV.
- **"the bar is filled as far as the health says, to the pixel"**: two quads; should hold.
- On an NTSC console all 19 checks should pass too (PC run with `PS2_REGION=ntsc` does).

## Look at on the TV (`./x ps2 screens --release --run`)

- After the script: title menu. D-pad and left stick move, a held direction repeats
  after a short delay, ✕ confirms, △ and ○ go back, START pauses in the game.
- **Safe area**: in the game, is the HUD panel (top left), the score (top right) and the
  coin with the level name (bottom left) fully visible on a tube TV, with a comfortable
  margin? The default is 32 px left/right and 24 px top/bottom (`SafeArea`). Note what
  the TV actually hides, so the default can be corrected.
- The panel's border: an even line all the way round, corners rounded, no gaps where
  the nine pieces meet (HUD, pause panel, text box panel, the level list's box).
- The fade (PLAY, and QUIT TO TITLE): smooth to black and back in 0.3 s each way, no
  flash of the new screen before it is covered, no tearing.
- The text box (✕ in the game): letters appear one by one, a word never jumps to the
  next line while it is typed, "PRESS X" blinks under the box when a page is complete.

## Measure

- Frame time (`work ... us` from `FrameStats::work_micros`, e.g. print it in the game
  screen) with the HUD on screen, and during a fade: the fade is one more blended
  full-screen sprite. It should stay well under 20000 us.
- Program size: `ls -l target/ps2/release/screens.elf`. For comparison `menu.elf`
  (bevy_state, no UiPlugin) and `bricks.elf` (neither). The difference between
  `screens` and `menu` is roughly what `UiPlugin` and the example's code cost.
- That a game without `UiPlugin` did not grow: `quads.elf` before and after this branch.

## Could not be checked here

- Anything on the console: this branch was only compiled for it
  (`cargo rustc -p screens --release --lib --crate-type staticlib --target ps2-ee.json ...`).
- Whether 0.4 s / 0.12 s key repeat feels right on a real pad, and whether the stick's
  half-way threshold is comfortable on a worn DualShock 2.
