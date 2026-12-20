# Console run: sky picture, fitted shadows, point lights (branch `feat/sky-shadows-lights`)

Nothing of this branch has run on a console. It compiles for one (`lantern`, `rally`).
No vector-unit program was changed. Delete this file once the run is done and the docs
say what was seen.

## Run

```sh
./x ps2 lantern --release --test    # 24 checks; prints its own checksum (the PC's is 0x2d78eb58)
./x ps2 lantern --test              # the debug build too
./x ps2 dusk --release --test       # 23 checks: plain shadows and coloured lights, unchanged
./x ps2 rally --release --test      # 7 checks; note "work ... us" against 6.6 ms before
./x ps2 scene --release --test      # 18 checks
./x ps2 vu1test --release --test    # 18 checks: the lit program's inputs are as before
./x ps2 cubes --release --test      # framebuffer crc32 = 0x97fc3c44
```

`lantern` writes `lantern.raw` beside the program: compare it with the PC's. If the
checksums differ, say where (the lit crate and ball may differ by a step, as lit meshes
do in `dusk`; the sky picture, the level and the shadows should not).

## Look at, on a TV (`./x ps2 lantern --release --run`)

After the checks the camera sways, the ball walks the stairs and the lantern circles.

- **The sky while the camera turns**: does the strip slide without shimmer or crawling
  texels? Is there a seam where one copy of the picture meets the next (a column of
  wrong texels, a gap of sky colour)? Do the one-texel stars hold still or flicker in
  the interlaced picture?
- **The strip's bottom edge** against the sky's colours at the horizon: one clean row.
- **The shadow at the ledge**: cut off at the platform's edge, nothing in the air. Is
  the hard edge where it is cut acceptable?
- **The shadow on the stairs**: a piece on each tread; no stripes of tread showing
  through it (depth fighting), near and far.
- **The lit crate** as the lantern circles it: the light moves round it smoothly, no
  jump when the lantern passes close.

## Measure

Frame time is the `work ... us` line `lantern` prints (and `FrameStats::profile`'s
`collect_micros`, where the floor look-ups are). On a PC, per frame, look-ups took
1 µs (flat) and 3 µs (fitted) for 1 shadow, 1 and 10 µs for 10, 3 and 28 µs for 50.

1. Shadows, 10 and 50, flat and fitted. In `examples/lantern/src/lib.rs`, in `setup`,
   spawn N more (`BlobShadow::new(0.6)` or `.fitted()`, at
   `Transform::from_xyz(-4.5 + (i % 10) as f32 * 0.8, 2.2, -3.0 + (i / 10) as f32 * 0.9)`)
   and note `work` and `collect_micros` for N = 0, 10, 50, both kinds. Wanted: the
   cost of one fitted shadow in microseconds, for docs/lighting.md and
   docs/performance.md.
2. Point lights, N = 0, 1, 4, 16: spawn N `PointLight::new(Color(255, 170, 60), 4.0)`
   near the crates and note `work`. With 0 lights the frame must cost what it did
   before this branch (the lit meshes take the old path).
3. `rally` before and after this branch: the mesh loop got one more argument and one
   branch for lit meshes; its frame time must not move.
4. Program size of `lantern.elf` and of `rally.elf` against `integration`.

## Not checked anywhere

- A `SkyPicture` 512 texels wide (1024 pixels on screen at scale 2): one sprite wider
  than the screen. The model draws it; the chip should, but it was not tried.
- A camera looking nearly straight up or down with a `SkyPicture`.
