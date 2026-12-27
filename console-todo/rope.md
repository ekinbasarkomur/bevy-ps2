# Ropes (`Rope`, `rope.rs`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

## Run

```sh
./x ps2 rope --release --test
```

- Expect 18 checks passed.
- The script counts frames and the frame clock makes a frame 1/50 s or 1/60 s by the
  console's region. A rope gets one step a frame, so on NTSC every rope is a little
  stiffer and everything happens in fewer seconds. The checks with times in them
  (the bell rope asleep, the dropped rope at rest before it is pinned again, all
  asleep before the gust) have room on a PC at 50 Hz: the bell rope sleeps at frame
  409, the dropped rope well before frame 560, all of them at frame 677 of 790. If one
  fails on NTSC and passes on PAL, note which; it wants a longer wait in the script,
  not a change in the engine.
- The line `points 0x…` is a number made of every point of every rope. Run twice: it
  must be the same both times (the same build, the same console). It is 0x22dffc5a on
  a PC; the console's floats differ in their last bits, so another number there is
  expected. Write it down.
- The check "the loose rope and its twin were the same bit for bit" must pass: two
  equal ropes in one run.
- Then by hand (`--run`): move the trolley to and fro (left stick), let its rope go
  (✕) while it swings and while it hangs still (it must fall over and lie flat, not
  stand on its end), pin it again (✕), blow (○). Look for: a rope that trembles on the
  crate's edge or on the floor (it should lie still and then sleep), copies of the
  mesh that flicker or gap where the rope bends, the rope under the trolley lagging
  behind it (its first copy must stay on the trolley).

## Measure

- The `work ... us` of a frame with the four ropes awake (the first seconds) and with
  all asleep (about frame 700): the difference is what five ropes cost. On a PC a step
  of a 16-segment rope takes 2 microseconds without collision and 5 to 8 with it;
  nothing is known for the console. Per rope and frame the work is `segments × iterations`
  square roots (128 for the trolley's rope) and, with `collide: RopeCollide::LEVEL`, about two
  `sweep_ball` questions a free point (32 a step for 16 segments, measured on a PC).
- `CollisionStats` across one frame with the loose rope falling: questions, cells and
  triangles (`--features=bevy_ps2/frame-log` prints them). The level here is 24
  triangles; a real level's cells hold more.
- Whether `sqrt` on the console (the FPU's own instruction) makes the segments' step
  cheap enough for 31 segments at 16 iterations, which is what a rope that long needs
  to stay within 4 per cent of its length.
- The program: `./x ps2 rope --release` printed "program uses 2039 KiB of RAM" on the
  Mac's link. `quads`, `hello` and `rally` were byte for byte unchanged.

## Then

- `docs/rope.md`, "What it costs": replace the PC's figures with the console's, and
  say what a frame of the example costs there.
- `docs/examples.md` and `README.md`: the `rope` rows' console column.
- `docs/optimise/physics.md` and `status.md`: the rope's row to "run on a console".
