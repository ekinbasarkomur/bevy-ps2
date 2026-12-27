# Sky picture, fitted shadows, point lights (`lantern`)

Ran on a PAL console on 27 December 2026: 24 of 24 checks, picture 0xf665ce05 (a PC
0x2d78eb58), 3.1 to 3.3 ms of work a frame. `dusk`, `rally`, `scene` and `vu1test` passed.

- Compare `lantern.raw` (written beside the program) with the PC's: the lit crate and ball
  may differ by a step; the sky picture, the level and the shadows should not.
- The debug build, `./x ps2 lantern --test`, has not run.

## By eye (`lantern`, after about two seconds)

The camera sways, the ball walks the stairs and the lantern circles.

- **The sky while the camera turns**: the strip slides without shimmer; no seam where one
  copy of the picture meets the next. Do the one-texel stars flicker on an interlaced TV?
- **The strip's bottom edge** at the horizon: one clean row.
- **The shadow at the ledge**: cut off at the platform's edge, nothing in the air. Is the
  hard edge acceptable?
- **The shadow on the stairs**: a piece on each tread; no stripes of tread through it.
- **The lit crate**: the light moves round it smoothly, no jump when the lantern is close.

## Measure

`work` in `lantern`'s output, and `collect_micros` in `FrameStats::profile`.

1. Shadows, 0, 10 and 50, flat and fitted. In `setup` spawn N more (`BlobShadow::new(0.6)`
   or `.fitted()`, at `Transform::from_xyz(-4.5 + (i % 10) as f32 * 0.8, 2.2,
   -3.0 + (i / 10) as f32 * 0.9)`). Wanted: the cost of one fitted shadow, for
   docs/lighting.md and docs/performance.md.
2. Point lights, 0, 1, 4 and 16: `PointLight::new(Color(255, 170, 60), 4.0)` near the crates.

## Not checked anywhere

- A `SkyPicture` 512 texels wide (one sprite wider than the screen).
- A camera looking nearly straight up or down with a `SkyPicture`.
