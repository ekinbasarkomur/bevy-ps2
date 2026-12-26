# Console run: fog on the vector unit (branch `feat/console-fog`)

Nothing of fog has run on a console. Delete this file once the run is done and the docs
say what was seen.

What the console build does now: the two vector-unit programs with fog and moving
texture points (`crates/ps2-gs/vu/mesh_fog.bin`, `mesh_lit_fog.bin`) are assembled
(`tools/build-vu.sh`, dvp-as) and committed. A game with a `Fog` loads them the first
frame it has fog (`Vu1::load_fog_programs`, called by the `Fog` resource's job in
`crates/bevy_ps2/src/render3d.rs`, `enlist_fog`): two MPG commands, each behind a
FLUSH, queued in front of that frame's batches. From the next frame on, fogged meshes
go to the vector unit; the frame before, the main CPU draws them as it did before this
branch. A `UvScroll` in a game without fog is still drawn on the CPU.

What was checked on the Mac: the assembled bytes of all four programs run on a model of
VU1 (`crates/ps2-gs/src/vu1_model.rs`; `cargo test -p ps2-gs`) and equal their Rust
references word for word, on 110-, 37-, 2- and 1-triangle batches with and without fog,
scroll, the outside test and double-sided; no waits; 70.3, 82.3, 73.3 and 85.3 cycles a
triangle (the model counts 70 and 82 for the two programs the console has run, as it
measured). The model is written from PCSX2's sources and ps2tek; its float maths is the
PC's, and its timing rules (results and flags after four cycles, Q after seven) are what
the console must confirm.

## 1. What must not have changed

```sh
./x ps2 quads --release --test    # 0x3d83e41d
./x ps2 cubes --release --test    # 0x97fc3c44
./x ps2 rally --release --test    # 7, and its frame time as before (6.6 ms)
./x ps2 dusk --release --test     # 23, 4.5 ms (no fog: must cost what it did)
```

## 2. The programs against their references

```sh
./x ps2 vu1test --release --test  # 28 checks (22 as before, and six new)
```

New: `VU1 takes the programs with fog` (twice), `VU1 ran the batch with fog`,
`the program with fog equals its reference`, and the same two `with coloured lights and
fog`. A difference prints the quadwords (`mesh_fog output[i] = ..., reference ...`):

- every quadword wrong, or VU1 stuck: the MPG load (in `load_fog_programs`: a CNT tag
  with `[FLUSH, MPG | instructions << 16 | address]` and the program as quadwords;
  addresses 224 and 332, behind `mesh` (104) and `mesh_lit` (120));
- the fourth word of an XYZF quadword (fog x 16; corner c: plus 0x8000): `mtir`/`ior`/
  `isw.w` near the end of the loop;
- a triangle drawn or skipped wrongly: the `fmand` five instructions after the area's
  `opmsub` (the model says four is the least; the program has one to spare);
- the first two words of an STQ quadword: the scroll offset added in `addw.x`/`addw.y`.

If the program is right and the reference wrong, change both, run `cargo test -p ps2-gs`
and `./x pc fog --release --test` again (the checksums will move).

## 3. The picture

```sh
./x ps2 fog --release --test      # 11 checks
./x ps2 mist --release --test     # 17 checks
```

`fog` prints, at each look, the nine blocks' colours (`blocks [...]`), the frame's
`work N us (3D N us)` and `vu1 true`, and at the end `framebuffer crc32` (PC and web:
`0x6f0844ce`). Keep the whole output and `fog.raw` (written beside the program; the PC
writes the same file) and compare the two pictures pixel by pixel. `mist` prints
`framebuffer crc32` (PC: `0xcc39bd58`); keep `mist.raw`.

On the TV (`fog`): nine orange blocks fanned from left to right, the far ones
smaller-looking only by distance; a green ground. After a moment the far ones turn grey
one by one (the last one wholly grey); then a thick purple fog in which only the first
block stays orange; then all orange again; then the purple fog under brighter, coloured
light.

The checks allow 3 per channel for the mix and are exact only for "beyond the end = the
fog's colour". A fail on the mix means the chip's fog arithmetic is not what the model
assumes: go on with step 5.

## 4. What fog costs

Note the `work` and `3D` microseconds of `fog`'s look at step 10 (no fog), step 20 (the
fog from 45 to 95 metres), step 30 (10 to 40) and step 40 (fog removed again). Step 20
minus step 10 is what fog costs a frame of 187 triangles on the vector unit; step 40
must equal step 10. The model says 3 cycles a triangle more (about 4 %).

For a number that means something, `dusk` with fog: add one line to `examples/dusk`'s
`main` (`.insert_resource(Fog::new(GLOW, 6.0, 30.0))`, any colour), run
`./x ps2 dusk --release --test` (1108 triangles, 4.5 ms without) and note frame 21's
`work` and `3D`. Do not commit that line.

Before this branch a console drew every fogged mesh on the main CPU: for the old cost,
check out `develop` and run `fog`'s steps 10 and 20 there (the example is new; copy
`examples/fog` over).

Program size: `ls -l target/ps2/release/fog.elf`, and `python3 tools/size-guard.py ps2`
(hello, quads, rally: what a game without fog pays; the Mac measured hello +0, quads
+512 bytes, rally -384 against `develop`).

## 5. The chip's fog arithmetic (before calling any of it exact)

The software model (`crates/ps2-softgs/src/lib.rs`: `fogged`, and the fog `Shading` in
`triangle`) assumes two things. Both need dumps, in the manner of `examples/shades`
(52 triangles for the colour stepping) and `examples/texels`:

- **The mix.** Flat fog (the same F at all three corners) over a flat colour, FOGCOL
  fixed, read back one pixel: for F = 0, 1, 2, 127, 128, 254, 255 and colours 0, 1, 128,
  254, 255 against fog colours 0, 128, 255. Tells `(C*F + FC*(256-F)) >> 8` from a mix
  by F/255, from rounding instead of cutting, and whether F = 255 leaves C untouched.
  Then the same with a texture (MODULATE; is fog applied after the texture, per
  channel, alpha left alone?) and with blending on.
- **The stepping.** F different at the corners: the 52 shapes of `shades` with F in
  place of a colour channel, dumped whole. Is F stepped exactly as a Gouraud channel?
  Also one triangle drawn flat-shaded (PRIM without IIP) with differing F.
- Corners sent both ways: XYZF2 as "address + data" (the CPU path) and packed in a GIF
  tag with REGS 0x412 (the programs: F in bits 4..11 of the fourth word, Z in bits
  4..27 of the third, "do not draw" bit 15 of the fourth word). Check that a corner with
  that bit and a nonzero F is skipped, and that depth comes out as through XYZ2.

Put what is found into the model, then into `docs/PLATFORMS.md`, and only then drop
"from documentation" from the comments and docs.

## Could not be checked here

- Everything above. The console build was linked (`./x ps2 fog --release`: no
  forbidden instructions), not run.
- Whether VIF1 takes MPG inside a chain in front of the batches as assumed (FLUSH, then
  MPG with the program behind the tag, 8-byte aligned).
- Fog on a see-through mesh, on a cut-out and on a bent (boned) mesh: no example does
  it. The code path is the same as for the others.
