# Fog on the vector unit (`fog`, `mist`, `vu1test`)

Ran on a PAL console on 27 December 2026: `vu1test` 28 of 28 (the two programs with fog
equal their references, after the reference was made to multiply with the console's own
instruction), `fog` 11 of 11, `mist` 17 of 17. The fogged meshes went to the vector unit.

| | Console | PC and web |
|---|---|---|
| `fog`, `framebuffer crc32` | 0x619d5df7 | 0x6f0844ce |
| `mist`, `framebuffer crc32` | 0xf58a2089 | 0xcc39bd58 |

**The pictures differ, so the chip's fog arithmetic is not exactly the model's** (or
something else in them is not; the checks allow 3 a channel).

What fog costs 187 triangles: 3D 1,183 µs without it, 1,292 with it (work 2,478 and
2,724), and 1,183 again once it is removed. `dusk`, without fog, takes 4.3 to 4.4 ms.

## By eye (`fog`)

Nine orange blocks fanned from left to right, on a green ground. After a moment the far
ones turn grey one by one (the last one wholly grey); then a thick purple fog in which only
the first block stays orange; then all orange again; then the purple fog under brighter,
coloured light. `mist`: posts receding into mist that joins the sky, a pond whose texture
slides evenly.

## Compare

Keep `fog.raw` and `mist.raw` (written beside the program; the PC writes the same files)
and compare the two pictures pixel by pixel.

## Measure the chip's arithmetic (before calling any of it exact)

The software model (`crates/ps2-softgs/src/lib.rs`: `fogged`, and the fog `Shading` in
`triangle`) assumes two things. Both need dumps, in the manner of `examples/shades` (52
triangles for the colour stepping) and `examples/texels`; the program is not written:

- **The mix.** Flat fog (the same F at all three corners) over a flat colour, FOGCOL fixed,
  read back one pixel: for F = 0, 1, 2, 127, 128, 254, 255 and colours 0, 1, 128, 254, 255
  against fog colours 0, 128, 255. Tells `(C*F + FC*(256-F)) >> 8` from a mix by F/255, from
  rounding instead of cutting, and whether F = 255 leaves C untouched. Then the same with a
  texture (MODULATE; is fog applied after the texture, per channel, alpha left alone?) and
  with blending on.
- **The stepping.** F different at the corners: the 52 shapes of `shades` with F in place
  of a colour channel, dumped whole. Is F stepped exactly as a Gouraud channel? Also one
  triangle drawn flat-shaded (PRIM without IIP) with differing F.
- Corners sent both ways: XYZF2 as "address + data" (the CPU path) and packed in a GIF tag
  with REGS 0x412 (the programs: F in bits 4..11 of the fourth word, Z in bits 4..27 of the
  third, "do not draw" bit 15 of the fourth word). Check that a corner with that bit and a
  nonzero F is skipped, and that depth comes out as through XYZ2.

Put what is found into the model, then into `docs/PLATFORMS.md`, and only then drop "from
documentation" from the comments and docs.

## Measure the time

- A frame that means something: `dusk` with one more line in its `main`,
  `.insert_resource(Fog::new(GLOW, 6.0, 30.0))` (1108 triangles, 4.3 ms without). Do not
  commit it.

## Not checked anywhere

- Fog on a see-through mesh, on a cut-out and on a bent (boned) mesh: no example does it.
