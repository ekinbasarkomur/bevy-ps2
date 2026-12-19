# Console run: fog and moving textures (branch `feat/fog`)

Nothing of this branch has run on a console, and its two vector-unit programs have
never been through the assembler. Delete this file once the run is done and the docs
say what was seen.

What the console build does today: a mesh under `Fog`, or with a `UvScroll` that has
moved, is drawn by the main CPU (`unit_can` in `crates/bevy_ps2/src/render3d.rs`), with
`Screen::triangle_3d_fogged` (PRIM with FGE, XYZF2, FOGCOL). The vector unit runs only
its two old programs. `mesh.vsm`, `mesh_lit.vsm` and their `.bin` are untouched.

## 1. First run, as it is (CPU path)

```sh
./x ps2 mist --release --test     # 17 checks
./x ps2 mist --test               # debug build
./x ps2 vu1test --release --test  # 22 checks as before on a console (18 on a PC), plus two lines "skipped: mesh_fog.vsm ..."
./x ps2 quads --release --test    # 0x3d83e41d
./x ps2 cubes --release --test    # 0x97fc3c44
./x ps2 rally --release --test    # 7
./x ps2 scene --release --test    # 18
./x ps2 dusk --release --test     # 23
```

`mist` prints `posts without fog [...]` and `posts in the fog [...]` (eight colours
each) and `framebuffer crc32` (PC: `0xcc39bd58`, the software model's). Keep the whole
output and `mist.raw` (written beside the program). Expected to differ from the PC if
the chip's fog is not what the model assumes; the checks allow 3 per channel for the mix
and are exact only for "beyond the end = the fog's colour" and for `NoFog`.

On the TV: a green ground running into grey mist, eight red posts on the right, each
paler than the one before, the last one gone; a yellow beacon on the left that is not
pale; blue sky above, joined to the mist without a line; a pond on the left whose
pattern (red and green squares) slides sideways, then jumps about during the checks,
then flows slowly.

## 2. Measure the chip's fog (before calling any of it exact)

The model (`crates/ps2-softgs/src/lib.rs`: `fogged`, and the fog `Shading` in
`triangle`) assumes two things. Both need dumps, in the manner of `examples/shades`
(52 triangles for the colour stepping) and `examples/texels`:

- **The mix.** Flat fog (the same F at all three corners) over a flat colour, FOGCOL
  fixed, read back one pixel: for F = 0, 1, 2, 127, 128, 254, 255 and colours 0, 1, 128,
  254, 255 against fog colours 0, 128, 255. Tells `(C*F + FC*(256-F)) >> 8` from a mix
  by F/255, from rounding instead of cutting, and whether F = 255 leaves C untouched.
  Then the same with a texture (MODULATE; is fog applied after the texture, per
  channel, alpha left alone?) and with blending on (is the fogged colour what is
  blended; does the alpha test see the unfogged alpha?).
- **The stepping.** F different at the corners: the 52 shapes of `shades` with F in
  place of a colour channel and a flat colour, dumped whole. First question: is F
  stepped exactly as a Gouraud channel (the model's assumption: anchor, 8-bit
  reciprocal of the area, blocks of 8 x 2)? Compare each dump with the model's picture;
  where they differ, fit as for colours. Also one triangle with fog and Gouraud colours
  together, and one drawn flat-shaded (PRIM without IIP) with differing F: is F still
  stepped?
- Send the corners both ways: XYZF2 as "address + data" (what the CPU path sends) and
  packed XYZF2 in a GIF tag with REGS 0x412 (what the new programs send: F in bits
  4..11 of the fourth word, Z in bits 4..27 of the third, the "do not draw" bit 15 of
  the fourth word beside F). Check that a corner with that bit and a nonzero F is
  skipped, and that depth comes out the same as through XYZ2.

Put what is found into the model, then into `docs/PLATFORMS.md`, and only then drop
"from documentation" from the comments and docs.

## 3. Assemble the two programs

```sh
tools/build-vu.sh
git status crates/ps2-gs/vu      # mesh.bin and mesh_lit.bin must be unchanged
```

It assembles every `.vsm` in the folder and prints each program's length: expect
`mesh_fog.bin: 107 instructions`, `mesh_lit_fog.bin: 123 instructions`. The sources
were never assembled: expect to fix spelling first. Places to look at: `maxx.zw`,
`miniw.w`, `ftoi4` without a field list, `mtir vi11, vf31w` / `vf24w`, `ior`.

## 4. The switch

`crates/ps2-gs/src/vu1.rs`, in the console's `mod imp`:

```rust
static FOG_PROGRAMS: Option<[&[u8]; 2]> = None;
// becomes
static FOG_PROGRAMS: Option<[&[u8]; 2]> = Some([
    include_bytes!("../vu/mesh_fog.bin"),
    include_bytes!("../vu/mesh_lit_fog.bin"),
]);
```

Nothing else changes: the programs are loaded behind the other two, `fog_ready()`
becomes true, `vu1test` compares them, and the renderer sends fogged and scrolling
meshes to the vector unit.

## 5. vu1test with the programs

```sh
./x ps2 vu1test --release --test   # 26 checks: the 22 from before and four new ones
```

The new ones: `VU1 ran the batch with fog`, `the program with fog equals its reference`,
and the same two `with coloured lights and fog`. Each batch has three triangles: one
with fog values 255 (held), about 127 and 0 (held), one facing away (fog value and "do
not draw" bit in one word), one skipped for reaching outside. A difference prints the
quadwords. Things that would show there:

- the fourth word of an XYZF quadword (fog x 16; corner c: plus 0x8000): `mtir`/`ior`/
  `isw.w` timing in lines 61-63 (mesh_fog) and 75-77 (mesh_lit_fog);
- the third word (depth x 16): the settings give these programs sixteen times the
  depth scale (`extended_scale_offset`);
- the first two words of an STQ quadword: the offset added in `addw.x`/`addw.y`;
- a triangle drawn or skipped wrongly: the `fmand` four lines after the area's
  `opmsub` must still see that result (lines 50/55 and 63/69: only `mini`, `max` and
  `ftoi` in between, as in the old programs).

The reference is what PC and web draw: if the program is right and the reference
wrong, change both and run `mist` on a PC again (its checksum will move).

The pictures of the fog batches land left of the middle, above the lit white triangle;
no pixel check looks there.

## 6. Then: mist again, and the frame times

```sh
./x ps2 mist --release --test
./x ps2 dusk --release --test     # no fog: must cost what it did (4.5 ms)
./x ps2 rally --release --test    # the same (6.6 ms)
```

Note `frame 21: ... work N us (3D N us)` of `mist` in three states: with
`FOG_PROGRAMS = None` (CPU path), with the programs, and with the programs but the
`Fog` resource taken out of `examples/mist` (insert it never: comment the line in
`script`). The second minus the third is what fog costs on the vector unit: by the
count in the sources 3 cycles in 70 (and 3 in 82 with coloured lights), about 4 %.
For a number that means something, do the same in `dusk` with one line added
(`.insert_resource(Fog::new(GLOW, 6.0, 30.0))`): 1108 triangles, 4.5 ms without.
Program size: `ls -l target/ps2/release/mist.elf`, and `quads.elf` against
`integration` (what a game that uses none of this pays).

## Could not be checked here

- Everything in 2 to 6. The console build was only compiled
  (`cargo rustc --target ps2-ee.json`), not linked.
- Whether the CPU path's fogged triangles (XYZF2 as "address + data") show at all on
  the chip: the register numbers and bit positions are from ps2tek and from memory of
  PCSX2's sources.
- `UvScroll` moved by its speed uses the real frame time on a console; `mist` checks
  only that the offset stays within 0..1, starts over at least twice in 40 frames and
  moves in at least 30 of them.
- Fog on a see-through mesh, on a cut-out and on a bent (boned) mesh: no example does
  it. The code path is the same as for the others.
