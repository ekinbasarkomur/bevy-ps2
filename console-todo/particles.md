# Particles (`Emitter`)

`embers` ran on a PAL console on 27 December 2026: 33 of 33 checks, and its picture is the
software model's (0xe2eb94a1). What it measured, in microseconds a frame:

| Particles | 2D, step | 2D, draw | 3D, step | 3D, draw |
|---|---|---|---|---|
| 200 | 361 | 322 | 360 | 712 |
| 500 | 895 | 796 | 895 | 1,760 |
| 1000 | 1,767 | 1,586 | 1,766 | 3,508 |

The whole scene (186 particles) took 3.0 ms. The table in `docs/effects.md`, "What
particles cost", still has empty console columns.

## By eye (`embers`)

- The fountain (bottom left): sparks white at the nozzle, orange, then dark red, smaller
  as they fall. No flicker, no sparks that jump.
- ✕: a burst of soft blue dots bottom right, round and soft, not squares with a hard edge.
- The fire in the middle: brightest at its base, no white blocks.
- The purple square behind the wall (top right) does not show; the one in front does.
  Behind the glass (top left) one is tinted by the glass, one is on top of it.
- Left stick: the fountain moves and its sparks stay behind (a trail in clumps: a known
  limit).
- **Interlace**: single particles 2 pixels high flicker on an interlaced TV. Say how bad it
  is; a minimum size may be wanted.

## Not run

- The debug build, `./x ps2 embers --test` (overflow checks are on).

## Not checked anywhere

- More than 4096 particles in a frame (the list stops there; a unit test covers the stop).
- A packet longer than 30,000 quadwords made of particles (needs 6000 with a picture).
- An emitter whose texture is unloaded while it runs.

If particles must become cheaper: the step is plain f32 code (`Emitter::advance` and
`Emitter::list`), and each particle is 3 quadwords (5 with a picture) where the chip's
REGLIST form would be 2.
