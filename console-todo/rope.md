# Ropes (`Rope`)

`rope` ran on a PAL console on 27 December 2026: 18 of 18 checks, the times in
`docs/rope.md` ("What it costs"), `points 0xe1e672f4` in every run.

## By hand (`rope`, after its script of about seventeen seconds)

- Move the trolley to and fro (left stick), let its rope go (✕) while it swings and while
  it hangs still: it falls over and lies flat, and does not stand on its end. Pin it again
  (✕), blow (○).
- Look for: a rope that trembles on the crate's edge or on the floor (it should lie still,
  then sleep); copies of the mesh that flicker or gap where the rope bends; the rope under
  the trolley lagging behind it (its first copy stays on the trolley).

## At 60 Hz

- A rope gets one step a frame, so every rope is a little stiffer and everything happens in
  fewer seconds. If a check with a time in it fails only there, it wants a longer wait in
  the script, not a change in the engine.

## Measure

- A rope of 31 segments at 16 iterations.
