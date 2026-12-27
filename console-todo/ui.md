# Menus, panels, bars, fades, the text box (`screens`, `menu`)

Ran on a PAL console on 27 December 2026: `screens` 19 of 19 (the fade is exactly black,
the panel's nine pieces fit), `menu` 6 of 6.

## By hand (`screens`, after its script of about thirteen seconds)

- D-pad and left stick move, a held direction repeats after a short delay (0.4 s, then
  every 0.12 s: does it feel right, and the stick's half-way threshold on a worn pad?), ✕
  confirms, △ and ○ go back, START pauses in the game.
- **Safe area**: are the HUD panel (top left), the score (top right) and the coin with the
  level name (bottom left) fully visible on a tube TV, with a margin? The default is 32
  pixels left and right and 24 top and bottom (`SafeArea`). Note what the TV hides.
- The panel's border: an even line all the way round, corners rounded, no gaps.
- The fade (PLAY, and QUIT TO TITLE): smooth, 0.3 s each way, no flash of the new screen
  before it is covered, no tearing.
- The text box (✕ in the game): letters appear one by one, a word never jumps to the next
  line while it is typed, "PRESS X" blinks when a page is complete.

## Measure

- `FrameStats::work_micros` with the HUD on screen, and during a fade (one more blended
  full-screen sprite).
- At 60 Hz: 19 checks (they pass on a PC with `PS2_REGION=ntsc`).
