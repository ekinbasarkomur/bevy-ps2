# Console checklist: feat/display (region, frame clock, wide screen)

Nothing here has run on a console. Delete this file after the run.

## Run

```sh
./x ps2 display --release --test   # 16 checks on PAL, 14 on NTSC (no reference picture there)
./x ps2 rally --release --test     # 7 checks: the default path must be unchanged
./x ps2 cubes --release --test     # crc 0x97fc3c44 (View now takes the aspect from Display)
./x ps2 quads --release --test     # crc 0x3d83e41d
```

## What to expect from `display`

- It prints `PAL 50 HZ  4:3  FRAME CLOCK` at frame 30 and `... 16:9 ...` at frame 70,
  each with a `framebuffer crc32`. On a PAL console the two should be the numbers in
  `PAL_CRC32` in `examples/display/src/lib.rs` (from the software model; pc debug,
  pc release and web agree). The picture is flat-shaded triangles, quads and built-in
  text, which have matched the console so far. If a number differs, find out why
  before touching the constant.
- "after a second of frames the bar is exactly where the sum puts it" compares float
  bits. The sum is made the same way on both sides, so it should hold on the console's
  FPU too; if it fails, print both values.
- On the TV: a red square, a gold disc top left, a green bar sliding right along the
  bottom at a steady pace. At frame 30 the square and the disc get narrower (to three
  quarters). Set the TV to 16:9: both should then look square and round again.
- Measure: `work ... us` should be no more than `cubes` (one cube, 22 quads).

## Region chosen by the game (not checked by any example)

Nothing new is called: `Screen::init_in(region)` passes mode 2 (NTSC) or 3 (PAL) to the
same `SetGsCrt(1, mode, 0)` as before, with the same PS2SDK picture positions. To try
it, in `examples/display/src/lib.rs` add `region: Some(Region::Ntsc)` (on a PAL
console; `Some(Region::Pal)` on an NTSC one) to the `DisplaySettings` and run
`./x ps2 display --release --run`:

- the TV shows a stable picture (60 Hz; over composite a PAL TV may show it without
  colour: note what cable was used);
- the label says `NTSC 60 HZ`, the picture is 448 lines and centred;
- the bar crosses at the same pace as at 50 Hz;
- the checks still pass (no crc check off PAL).

## Frame clock when a frame is late

Not measured anywhere: with `Clock::Frame`, a game that misses its frame should run
slow, not jump. `PS2_CLOCK` is PC only, so to see it add
`.insert_resource(DisplaySettings { clock: Clock::Frame, ..Default::default() })`
before the plugin in `examples/stress` (or any example that misses frames) and watch:
movement slows evenly while `period_micros` reads 40000 (PAL).
