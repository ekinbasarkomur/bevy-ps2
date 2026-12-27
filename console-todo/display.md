# TV standard, frame clock, wide screen

`display` ran on a PAL console on 27 December 2026: 16 of 16 checks, both pictures the
reference (0x5b06ff85 at 4:3, 0x14153c84 at 16:9). The same console put out 60 Hz for the
examples that ask for it (`hitboxes`, `projectiles`, `reactions`, `blast`, `moves`), which
passed there.

## By eye

- `display`: a red square, a gold disc top left, a green bar sliding right at a steady
  pace. After half a second the square and the disc get narrower. Set the TV to 16:9: both
  look square and round again.
- 60 Hz on a PAL console, with any of the examples above: a stable, centred picture of 448
  lines. Over composite a PAL TV may show it without colour: note the cable.
- The same bar at 60 Hz: add `region: Some(Region::Ntsc)` to the `DisplaySettings` in
  `examples/display/src/lib.rs`. The label says `NTSC 60 HZ`, the bar crosses at the same
  pace. (Do not commit it.)

## Not tried

- `Some(Region::Pal)` on an NTSC console.
- **A late frame with `Clock::Frame`**: the game should run slow, not jump. Add
  `.insert_resource(DisplaySettings { clock: Clock::Frame, ..Default::default() })` before
  the plugin in `examples/stress` and watch: movement slows evenly while `period_micros`
  reads 40000 (PAL).
- **Checksums from run to run.** `scene` uses the real clock, so its `framebuffer crc32`
  (0x41a4a728 in the one console run) is expected to differ between runs. With the frame
  clock three runs must give one number.
