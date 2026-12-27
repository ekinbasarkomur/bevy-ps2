# Animation from a state machine (`AnimateByState`, `SpriteAnimByState`)

`states` ran on a PAL console on 27 December 2026: 20 of 20 checks. Every cross-fade
lasted its set time to within a frame, the bones compared were 0.000000 apart, the driven
clip was off the game's time on 0 frames.

## By eye (`states`)

- The figure on the left rises into the jump's pose and comes back down the same way,
  smoothly, once every 240 frames. It must not snap at the top nor play on by itself.
- Then play: left stick walks, □ held runs, ✕ jumps, R1 held aims. No pose snaps.

## Measure

- What the tables' job costs (three entities, one comparison each in a quiet frame):
  expected too little to measure. For docs/models.md, "Animation from a state machine".
