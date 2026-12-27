# Debug drawing, the overlay, the fly camera

`debugs` ran on a PAL console on 27 December 2026: 41 of 41 checks, after a fix (a line on
a whole pixel was not drawn). The overlay cost 637 to 641 µs, one frame with it 2.8 ms in
all.

## By hand (`debugs`, after its script of about four seconds)

- SELECT + L1 + R1, the overlay: inside the picture on a tube TV? Is the 8-pixel text
  readable on an interlaced picture? Do the bars move sensibly?
- SELECT + L1 + □, colliders and level collision (about 140 lines): lines one pixel wide
  may shimmer when nearly level. Do they need to be two pixels wide? A line lying on the
  ground must not flicker or be half hidden (the constant `NEARER` in
  `crates/bevy_ps2/src/debug/draw.rs`).
- SELECT + L2 + R2: fly round (left stick moves, right stick looks, L1/R1 down/up, R2
  faster). The game underneath stands still; the same buttons hand back, and the game's
  camera is where it was.
- SELECT + START, then SELECT + d-pad right a few times: nothing moves between presses.
  SELECT + d-pad down: slow motion.
- No tearing with debug drawing on (it is sent in a second packet after the frame's own).

## Measure

- The overlay's last line, `DEBUG DRAWING n US`, with the colliders shown as well. For a
  figure a line: draw a `grid` of a known number of lines every frame in a scratch game.
