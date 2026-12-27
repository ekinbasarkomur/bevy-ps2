# Ropes (`Rope`, `rope.rs`)

Run on a PAL console: 18 of 18 checks, the times in `docs/rope.md` ("What it costs"),
`points 0xe1e672f4` in every run. Still owed:

- By hand (`--run`): move the trolley to and fro (left stick), let its rope go
  (✕) while it swings and while it hangs still (it must fall over and lie flat, not
  stand on its end), pin it again (✕), blow (○). Look for: a rope that trembles on the
  crate's edge or on the floor (it should lie still and then sleep), copies of the
  mesh that flicker or gap where the rope bends, the rope under the trolley lagging
  behind it (its first copy must stay on the trolley).
- On an NTSC console: `./x ps2 rope --release --test`. A rope gets one step a frame, so
  every rope is a little stiffer there and everything happens in fewer seconds. If a check
  with a time in it fails there and passes on PAL (the bell rope asleep, the dropped rope
  at rest before it is pinned again, all asleep before the gust), it wants a longer wait
  in the script, not a change in the engine.
- A rope of 31 segments at 16 iterations has not been timed on a console.
