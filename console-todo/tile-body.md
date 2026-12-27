# A body on a tile map (`TileBody`, `Move2d`)

`platformer` ran on a PAL console on 27 December 2026: 23 of 23 checks, with the places
compared exactly, 2.5 ms of work a frame.

## By hand (`platformer`, after its script of about eleven seconds)

- Walk, jump (tap and hold ✕: two heights), jump up through the low plank, drop through it
  with down and ✕.
- Run off the pit's edge and press ✕ a moment late: it still jumps.
- Climb the ladder with up, stand on its top, climb down through it with down.
- Fall into the pit: the hero comes back to the start.

## Measure

- A crowd: 100 more `(Move2d { wish: Vec2::X, ..Default::default() },
  TileBody::new(Vec2::splat(6.0)))` along the ground, `update_micros` and `late_micros`
  with and without them. Over 1 ms: look first at the four probes for ladders and ledges in
  `step`. For docs/2d.md, "Good to know".
