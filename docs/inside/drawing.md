# 3. Drawing without a graphics API

Part of [How Bevy runs on a PlayStation 2](../bevy-on-ps2.md). Previous chapter:
[Bevy on the console](bevy-on-the-console.md). Next: [One game, three platforms](three-platforms.md).

On a PC, a Bevy game never talks to the graphics card. It describes meshes, materials
and cameras; Bevy's renderer turns them into calls to wgpu; wgpu turns those into
Vulkan, Metal or DirectX; and the card's driver, written by the card's maker, does the
rest. Shaders, small programs that run on the card, work out every corner and every
pixel.

The PS2 has none of those layers. Its graphics chip has no driver, no API and no
shaders. This chapter is about what replaces them: the work of ten versions, from the first
rectangle (0.1.0) to 3D on the vector unit at 70 cycles a triangle (0.10).

## 1. The GS: a chip you write registers to

**The problem.** The **GS** (Graphics Synthesizer) draws points, lines, triangles and
rectangles ("sprites") into its own 4 MB of video memory, and shows part of that memory
on the TV. It knows nothing about 3D: it takes corners already in screen pixels, with a
colour, a depth and a texture point each. It is controlled by writing numbers into its
**registers**: one says what kind of shape comes next, one the colour, one a corner.

**What was done.** [`ps2-gs`](../../crates/ps2-gs/src/lib.rs) was written from public
hardware documentation (no Sony SDK). A filled rectangle is four register writes
(from [`crates/ps2-gs/src/display.rs`](../../crates/ps2-gs/src/display.rs)):

```rust
pub fn rect(&self, p: &mut Packet, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb) {
    p.reg(gp::PRIM, regs::PRIM_SPRITE)          // the next shape is a rectangle
        .reg(gp::RGBAQ, rgbaq(color))           // in this colour
        .reg(gp::XYZ2, self.xyz(x0, y0))        // from this corner
        .reg(gp::XYZ2, self.xyz(x1, y1));       // to this one: the chip draws it now
}
```

And the first picture the project ever drew, `examples/triangle`, uses it like this:

```rust
let screen = Screen::init();
let mut p = Packet::new();
screen.clear(&mut p, BACKGROUND);
screen.rect(&mut p, 40, 40, 104, 72, ORANGE);
p.send_and_finish();
screen.wait_vsync();
```

(The example also draws a triangle, left out here.) Its picture's checksum on a PAL
console is `0x22115fbb`, and the same on a PC and in a
browser today ([chapter 4](three-platforms.md)).

## 2. Packets and DMA: how the writes travel

**The problem.** A frame has thousands of register writes. If the CPU wrote each one
to the chip itself, it would do little else.

**What was done.** The writes are collected in memory as a **packet** and sent in one go
by **DMA** (direct memory access), hardware that copies memory to the chip while the CPU
goes on with other work. A packet is a list of *quadwords*, 16 bytes each, which is the
unit the PS2's buses move. It begins with a **GIF tag**, a quadword that says "N
register writes follow"; each write is then one quadword: the value in the low 8 bytes,
the register's number in the high 8 ([`crates/ps2-gs/src/packet.rs`](../../crates/ps2-gs/src/packet.rs)).
A rectangle is therefore four quadwords, 64 bytes.

**What went wrong on the way** (0.6.0, found on a console). The last tag of a packet
must be marked "end of packet". Without the mark the console drew correctly, but the
*next* attempt to read the picture back hung. The mark is now always set, and the
software model of the chip ([chapter 4](three-platforms.md)) refuses a packet without
it, so the mistake shows up on a PC.

And in 0.9.0: one DMA transfer can carry at most 65,535 quadwords. A 512x512 texture of
32 bits is more, and on the console only it was cut short. Transfers are now split.

## 3. VU1: the vector unit does the 3D maths

**The problem.** A 3D mesh is stored as corners in its own space: "this corner is 1 m
right of the car's centre". To draw it, every corner has to be moved where the object
is, seen from the camera, projected onto the screen (divided by its distance), lit, and
turned into the chip's formats. That is dozens of `f32` multiplications per corner. The
EE can do it (the first 3D, in 0.7.0, did), but at 294 MHz with one FPU it is slow.

**What was found.** The PS2 has a processor made for exactly this: **VU1**, a vector
unit that works on four `f32`s per instruction, with 16 KB of its own memory, its own
small program, and a direct path to the GS. Shipped PS2 games did their 3D there.

**What was done.** A program for VU1, written by hand in its assembly language
([`crates/ps2-gs/vu/mesh.vsm`](../../crates/ps2-gs/vu/mesh.vsm)). For every corner it
takes a position, a normal, a texture point and a colour; it multiplies by the matrix,
divides by the distance, lights the corner and converts everything to the chip's
formats. It writes the finished triangles over its input in VU1 memory and sends them
to the GS itself (the `XGKICK` instruction), without the CPU touching them again.

How the data gets there each frame:

1. A mesh is laid out for VU1 once, when it is loaded: 144 bytes a triangle.
2. Each frame, for each batch of up to 110 triangles (what fits in VU1's 16 KB), the CPU
   writes only 16 quadwords of settings: the matrix, the light, the colour.
3. The triangles themselves are named *by reference* in a DMA chain: the DMA hardware
   reads them from where they lie in main memory and unpacks them into VU1 through its
   port, VIF1, with commands like "unpack these quadwords at address N", "run the
   program".
4. Many batches go in one transfer, and the CPU does not wait for it: it gets the next
   ones ready while VU1 draws.

![A frame on the console: game systems, the bevy_ps2 renderer, packets in main memory, DMA, VU1 for 3D, the GS, the TV](../images/frame-flow.svg)

**What was found**, all **measured on a console**:

| Version | Change | Result |
|---|---|---|
| 0.8.0 | Meshes completely in view go to VU1 | `cubes`: 2.9 ms of work a frame becomes 1.7 ms, the picture identical |
| 0.9.0 | Every mesh in view, textured and lit, from data laid out once | 900 triangles in 3.2 ms |
| 0.10 | A program that never waits on itself, and a cheaper transform pass | The program takes **70 cycles a triangle**, from about 300; Pebble Rally 6.4 ms a frame (was 13.6 ms); `models` 2.5 ms (was 3.2) |
| 0.13 | Boxes round groups of triangles, to find those that must be cut at the edge ([how](../optimise/vu1.md#clipping-and-the-guard-band)) | An action game with a large level: 19.1 ms of work a frame becomes 13.5 |
| 0.13 | VU1 draws while the CPU still works ([how](../optimise/vu1.md#early-kick)) | The same game with textures, grass and particles: 21.7 ms becomes 17.0 |

The 70 comes from scheduling: a result on the vector unit can be read only four
instructions after it is computed, so the program works on the three corners and on the
start of the next triangle in turns and never waits. A second program,
`mesh_lit.vsm`, does coloured lights (three suns, a sky and a ground colour) in 82
cycles a triangle, and runs only for the meshes that need it.

**Cutting at the edge.** A triangle that crosses the edge of the view must be cut,
because the GS cannot draw a triangle more than 2047 pixels across (below), so the
engine keeps every corner within 1023 pixels of the screen's centre, and a corner
behind the camera cannot be projected at all. One VU1 instruction, `clipw`, tests a
corner against all the edges at once. Triangles wholly outside are dropped there;
for a mesh that crosses an edge the CPU looks for the triangles that cross, cuts them and
draws the pieces. It does not look at every triangle: boxes round groups of them tell which
groups can matter.

**What went wrong on the way** (0.8.0, all found on a console):

- A ground tile under the camera left a hole: the real GS does not draw a triangle more
  than 2047 pixels across. Triangles are now cut to a smaller band, and the software
  model refuses oversized triangles so the problem shows up on a PC.
- Batches run back to back overwrote output the GS was still reading. Each batch now
  waits for the GS to finish with the previous one.
- For a long time VU1 started only when the CPU had gone through all solid meshes, and then the
  CPU waited for it. No counter showed that wait in the middle of the frame. It was found in 0.13,
  when a frame's parts added up to 7 ms less than the frame.
- Resetting VU1 through the kernel switched the vertical-blank interrupt off, after which
  waiting for the next frame never returned. The interrupt is now turned back on after
  the reset.

**How we know VU1 computes the right thing.** Every VU1 program has a step-for-step twin
in Rust (`ps2_gs::vu1::reference`). On a PC and the web the twin runs; on a console,
`examples/vu1test` runs both and compares their output **bit for bit**. Every wait for
VU1 also has a time limit: if it does not answer, drawing goes on on the CPU.

## 4. Video memory: 4 MB, by hand

The GS's 4 MB hold the two screen buffers (one shown, one being drawn: *double
buffering*), the depth buffer of a 3D game and every texture. There is no driver to
place things. `ps2-gs` does it:

- Memory is divided into pages of 8 KB and blocks of 256 bytes, and inside a page the
  blocks follow a zigzag, not rows. Textures are sized by the blocks they really touch.
- Two 640x512 screen buffers take 2.5 MB, which leaves about 1.5 MB for textures in a 2D
  game and 0.9 MB in a 3D one.
- Textures are a stack: each is placed after the last, and memory comes back only from
  the top, down to a mark. That is where the rule for unloading a level comes from
  ([Levels and loading](../levels.md#the-rule-what-is-unloaded)).
- A picture with at most 256 colours is stored with one byte a pixel and a palette: a
  quarter of the memory. The build does that by itself.

## 5. What the renderer does each frame

`bevy_ps2`'s renderer is three ordinary Bevy systems in `Last`: `draw`, then sound,
then `present` ([`crates/bevy_ps2/src/render.rs`](../../crates/bevy_ps2/src/render.rs)).
In one frame of a 3D game:

1. **Collect.** Find the camera, and every entity with a `Mesh3d` and a
   `GlobalTransform`. A mesh whose bounding ball is outside the view is skipped before
   any work on its triangles.
2. **Clear** the drawing buffer and the depth buffer; draw the sky if there is one.
3. **Solid meshes**, in any order (the depth buffer sorts them out): each becomes
   batches for VU1. A mesh that reaches the near distance or the sides goes to VU1 too,
   which draws the triangles wholly inside, and the CPU cuts and draws only those that
   cross the edge.
4. **See-through meshes**, sorted farthest first (at the edge of the view, on the CPU
   alone, since drawing one twice would show).
5. **A wait** for the last triangle. VU1 has been drawing since step 3: a transfer starts
   whenever the one before has ended. What the CPU cut of the solid meshes is sent when VU1
   is done with them, before the see-through ones.
6. **2D on top**: quads, sprites, tile maps and text, sorted by `translation.z`, as
   register writes in a packet.
7. **Present**: wait for the TV's vertical blank, then *flip*: show the buffer just
   drawn and draw the next frame into the other one.

Each step is timed into `FrameStats::profile`, so a game can see where its frame went
([Performance](../performance.md#measure-first)). For Pebble Rally on a console: 6.6 ms
of work in a 20 ms frame, for about 1,060 triangles in 105 meshes, four cars and sound.

None of this is visible to the game. It spawns an entity with a `Mesh3d` and a
`Transform`, as it would in any Bevy game, and the plugin does the rest.

The [next chapter](three-platforms.md) shows how the same packets draw the same picture
on a PC and in a browser, where there is no GS.
