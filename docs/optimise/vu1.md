# Vector unit 1: geometry

Part of [Optimising for the console](README.md). This page is about the work done for
every triangle: the console's **vector unit 1** (VU1) and the path that carries meshes
to it. Read it when the [frame counters](README.md#the-frame-counters) say the time goes
to `vu1_wait_micros`, `vu1_queue_micros`, `collect_micros` or `cpu_micros`.

**Status:** of the nineteen techniques here, seven are in the engine and run on a console
(batches, sending by reference, culling, occluders, clipping, levels of detail, particles);
eight are partly built; four are not built. The [status table](status.md) has them all in one
place.

**Where the numbers come from.** A figure marked *(console)* was measured on a real
PlayStation 2 and is in the [changelog](../../CHANGELOG.md) or [Performance](../performance.md).
*(PC)* was measured on a PC and says something only about proportions. *(estimate)* is
worked out, not measured. *(hand count)* is cycles counted in a program's listing.
"Used in" names only games and documents whose source was read (on 2026-12-19); see
[Sources](README.md#sources).

## The path of a mesh

Four parts of the console work on a 3D frame, one after the other, like a conveyor belt:

```
 main CPU (EE)            data path (DMA, VIF)        VU1                 graphics chip (GS)
 ┌──────────────┐        ┌──────────────────┐      ┌───────────────┐     ┌───────────────┐
 │ game, bones, │ packet │ carries the mesh │      │ small program:│     │ paints pixels:│
 │ "draw this   ├───────►│ into VU1's 16 KB ├─────►│ transform,    ├────►│ texture, depth│
 │ mesh, with   │        │ of data memory   │      │ light, cull   │     │ blend, write  │
 │ this matrix" │        └──────────────────┘      └───────────────┘     └───────────────┘
 └──────────────┘
```

If one part is slow, the ones before it wait. That is why `vu1_wait_micros`, the time the
main CPU waits at the end of a frame, says "VU1 *or* the graphics chip could not keep
up", not which. Turn off see-through surfaces and particles and measure again: if the
wait drops, the graphics chip's filling is the limit ([GS](gs.md)); if not, it is the
triangles (this page).

## VU1 program and batches

VU1 runs a small hand-written program that transforms, lights and culls every triangle,
fed in batches small enough to fit in its memory.

- **Runs on:** VU1, fed by the data path; the main CPU writes each batch's header.
- **For:** every solid mesh in view.
- **Our status:** **built, run on a console.** At most 110 triangles a batch
  (`MAX_TRIANGLES` in `crates/ps2-gs/src/vu1.rs:28`), 16 quadwords of settings per batch,
  70 cycles a triangle (82 with coloured lights), 900 lit triangles in 2.5 ms a frame
  *(console)*; see [Performance](../performance.md#3d) and
  [Architecture](../ARCHITECTURE.md#the-vector-unit-vu1).
- **Used in:** Sony's 2003 talk: "VU1 Usage • Should run almost 100% of the time" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slide 20).

**How it works.** VU1 does arithmetic on four floats at once and has 16 KB for its
program (2,048 instructions) and 16 KB for data (1,024 *quadwords*, 16 bytes each). A
mesh is drawn like this:

1. The main CPU writes a small header for each batch: the matrix, the light, and where
   the mesh's corners are in main memory (16 quadwords).
2. The data path copies a batch of corners into VU1's data memory. The memory is small,
   so a mesh is cut into batches of at most 110 triangles.
3. The program multiplies every corner by the matrix, divides by depth, lights it, drops
   the triangles that face away or are wholly out of view, and sends the rest to the
   graphics chip.

**What it costs.** 70 cycles a triangle is the program's arithmetic. In the example of
900 lit triangles that is about 0.2 ms *(calculation: 900 × 70 cycles)* of a 2.5 ms
frame *(console)*. The rest is writing headers, moving data, filling pixels and waiting.
So "fewer triangles" may gain less than expected: look at which counter holds the time
first.

**How the engine feeds it.** The CPU does not wait for VU1 before it sends the next batch. It
queues the batches of many meshes in one list (a DMA chain), hands the list over whenever the one
before has been read, and goes on with the next meshes meanwhile. It waits once, when all solid
meshes are through: [Early kick](#early-kick) has the code and what it gains.

## Sending data without copying

Each mesh's corners are laid out once, when it loads, in the form VU1 wants; each frame
the CPU only says where they are.

- **Runs on:** the data path (DMA reads main memory by itself) and the main CPU.
- **For:** every mesh; it keeps the CPU and its 8 KB data cache out of moving corners.
- **Our status:** **built, run on a console.** The DMA chain names each mesh's corners
  with a reference tag (`REF`, `crates/ps2-gs/src/vu1.rs`); a mesh is prepared once
  (`Mesh::prepare_for_vu1`, 144 bytes a triangle).
- **Used in:** Ratchet & Clank: "Static data can be left in memory between frames" ([Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/renderers.md)).

**How it works.**

```
 every frame, the CPU writes:            main memory, written once at load:
 ┌───────────────────────────┐           ┌──────────────────────────────┐
 │ header (matrix, light)    │           │ mesh A: corners in VU1 form  │
 │ REF  → mesh A, 110 tris   ├─────────► │ ...                          │
 │ header                    │           │ mesh B: corners in VU1 form  │
 │ REF  → mesh B, 64 tris    ├─────────► │ ...                          │
 └───────────────────────────┘           └──────────────────────────────┘
```

**Gains and costs.** No copying of corners, so the CPU's time per mesh is a few
quadwords whatever the mesh's size. The cost: the data must not change until the frame
has been drawn. Corners that change each frame (a bent character's) are written again
each frame.

## Frustum culling

A mesh whose bounding ball is wholly outside the view is never sent.

- **Runs on:** main CPU.
- **For:** levels and scenes larger than the view.
- **Our status:** **built, run on a console** (the test); the converter splitting a level into
  view-sized pieces is **not built** (`docs/ROADMAP.md`, "Static level geometry merged into
  view-sized pieces"). The other direction is **built, run on a console**: the converter cuts
  a large mesh into pieces over a grid (`DrawCell`), and a draw distance leaves the far pieces
  out before this test ([Draw distance](../draw-distance.md)). Counter:
  `Profile::culled_meshes`.
- **Used in:** Sony's 2003 talk says only "Use culling if possible" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slide 22); bounding balls are not described.

**How it works.** When a mesh loads, a ball around it is worked out. Each frame the ball
is tested against the six planes of the view (a cut-off pyramid). If it is wholly
outside any one plane, none of the mesh's triangles is sent: six dot products drop
hundreds of triangles.

The question is asked twice. The renderer asks it of every mesh in its list. Before that,
`Sight::may_show` (`crates/bevy_ps2/src/render3d/in_view.rs`) asks it while the list is made, of a ball
a hair larger, so that a mesh out of view is not even copied into the list (128 bytes each). The hair
is for rounding: in doubt the mesh is listed, and the renderer decides. In a level of 250 objects,
listing and skipping went from 2.0 to 1.5 ms a frame *(console)*.

**The catch.** It only helps when the level is in pieces. A level that is one mesh has a
ball that is always in view, and nothing is ever skipped. Splitting a level is the
artist's job today ([Performance](../performance.md#3d)).

## Clipping and the guard band

The graphics chip can draw well beyond the screen's edge, so most triangles that cross
the edge need no cutting at all; only the few that cross the near distance or the far
edge of that wide band are cut, on the main CPU.

- **Runs on:** VU1 (the test), main CPU (the cutting).
- **For:** every mesh at the edge of the view.
- **Our status:** **built, run on a console.** Counters: `cpu_micros`, `cpu_meshes`,
  `cpu_reasons`. Known limits ([Roadmap](../ROADMAP.md#the-vector-unit)):
  the cut pieces do not go back through VU1; a see-through mesh at the edge and a
  mirrored mesh are drawn on the CPU alone.
- **Used in:** Sony's 2003 talk: test each object, then each triangle, against the guard band, and clip against the screen only what needs it ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slide 22).

**How it works.**

```
 ┌──────────────────────────────────────────┐  guard band: about 1023 pixels from the
 │                                          │  centre each way; the chip itself throws
 │        ┌──────────────────┐              │  away pixels that fall off the screen
 │        │      screen      │   ◄─ a triangle crossing the screen's edge but inside
 │        │                  │      the band is drawn whole, no cutting
 │        └──────────────────┘              │
 └──────────────────────────────────────────┘
   a triangle crossing the band's edge, or the near distance, must be cut
```

1. One VU1 instruction, `clipw`, gives six bits per corner: inside or outside each
   plane. The engine feeds it a matrix that makes those planes mean "near", "far" and
   "the edges of the band".
2. With those bits each triangle is wholly inside (draw it), wholly outside (drop it) or
   crossing (leave it to the CPU).
3. A corner behind the camera gives nonsense when divided by depth, which is why the
   near distance must be cut and not just guarded.

**Finding the triangles to cut.** Of a ground with 823 triangles, some 35 cross an edge.
The CPU has to find them itself, since VU1 sends nothing back. It does not test every
corner (`crates/bevy_ps2/src/render3d/cutting.rs`):

1. The first time a mesh is at the edge, its triangles are sorted along a curve that
   fills space, so that neighbours come together, and get a box round every 8 and a
   larger one round every 64. That takes 5.5 bytes a triangle, only for such meshes, and
   once 2.4 microseconds a triangle. A frame that has done it for 256 triangles leaves
   the other meshes for the next; until then all of their corners are tested.
2. Each frame the planes in reach are brought into the mesh's own space, and the boxes
   are tested. A box wholly beyond one plane, or wholly inside all of them, needs
   nothing. A plane that a box is inside of is not tested again for its triangles.
3. Only the corners of what is left are moved and tested one by one. The triangles come
   out in the mesh's own order, so the picture is the same to the bit. Boxes leave room
   for rounding: in doubt, a box is looked into.

Measured in a game with a large level (FFNano, a PAL console, 28 December 2026; the mean
of 290 frames spread over its self-play, two runs each, about 7 meshes at the edge):

| Microseconds | Every corner tested | With boxes |
|---|---|---|
| `cpu_micros`, mean | 10,476 | 5,047 |
| `cpu_micros`, most | 16,072 | 6,997 |
| The whole frame's work, mean | 19,150 | 13,540 |
| The whole frame's work, most | 25,630 | 16,420 |
| Frames over 20,000 | 66 and 69 of 290 | 0 |

About 3,200 of the 5,047 that are left were one wait: a see-through mesh at the edge is
drawn by the CPU after everything solid, so VU1 has to finish first. Since VU1
[starts early](#early-kick) most of that wait is gone. Part of the gain is
in the cutting itself: its sums use `ps2_rt::float`, because the compiler wraps plain
`f32` sums in moves that cost more than the sum.

[Architecture](../ARCHITECTURE.md#the-vector-unit-vu1) has the details of the engine's
program.

## Cutting the ground into tiles and applying negative scale

Rules for the artist that keep meshes off the CPU's cutting path.

- **Runs on:** Blender (the rule); the counters are in the engine.
- **For:** `cpu_micros` high.
- **Our status:** **partly built.** The rules are written
  ([Performance](../performance.md#3d), [From Blender](../BLENDER.md#budgets-what-a-ps2-can-take),
  [Fog by distance](../effects/fog.md#cut-long-surfaces-into-pieces)) and the counters exist; the
  converter cuts a ground into tiles where `DrawCell` asks for it.
- **Used in:** no sourced example.

**Why it happens.** A big ground mesh under the camera always reaches the near distance,
so the whole mesh counts as "at the edge". The CPU then tests its boxes
([above](#clipping-and-the-guard-band)) and cuts the triangles under the camera. A
mirrored mesh it draws whole.

**What to do.** Tiles are no longer needed for this: a large ground costs the CPU little
more than a tile does. They still help to leave out what is out of view or
[too far away](../draw-distance.md). Do not divide a flat ground into more triangles
than it needs: those under the camera are the ones cut. Apply a negative scale in
Blender (Apply Scale) instead of leaving it on the object: a mirrored mesh is drawn on
the CPU. Keep see-through meshes small.

## Merging static pieces

Things that never move and are seen together become one mesh, so they pay one mesh's
fixed cost.

- **Runs on:** Blender or the converter; in code, `Mesh::repeated`.
- **For:** many small meshes: `collect_micros`, `vu1_queue_micros`, `vu1_meshes` high.
- **Our status:** **partly built.** By hand in Blender; `Mesh::repeated` joins copies of
  one mesh into one (`crates/bevy_ps2/src/render3d.rs`; 500 crates as one mesh
  105 µs against 417 µs as entities *(PC)*); the converter splitting a level into
  view-sized pieces is not built.
- **Used in:** no sourced example.

**Why it helps.** Each mesh pays a fixed fee: a place in the list, the view test, a
16-quadword header, starting the program. In Pebble Rally, 105 meshes cost 0.8 ms of
headers alone *(console)*.

**The balance.** Do not make everything one mesh, or culling stops working. Merge "what
is seen together at one glance". [Billboards, copies and hiding](../models/billboards-and-copies.md#many-copies-of-one-mesh) shows
`Mesh::repeated`.

**How the repository differs.** The catalog only knows merging in Blender; the
repository also merges copies in code.

## Double buffering in VU1 memory

VU1's data memory is split in two halves: VU1 works on one batch while the data path
fills the other.

- **Runs on:** VU1 and the data path.
- **For:** the CPU or the data path waiting for VU1 between batches.
- **Our status:** **not built.** Every batch goes to address 0, with no second buffer
  (`crates/ps2-gs/src/vu1.rs`). Planned "when the vector unit becomes the limit"
  ([Roadmap](../ROADMAP.md#the-vector-unit)).
- **When to reach for it:** `vu1_wait_micros` above about 1 ms in a frame with many
  triangles. The counter exists.
- **Used in:** Jak and Daxter: "Typically the VU programs have 4 buffers … both are double buffered", so loading, transforming and sending run at the same time ([OpenGOAL notes on tfrag](https://opengoal.dev/docs/porting-info/drawable_and_tfrag/porting_tfrag)).

**How it works.**

```
 VU1 data memory        batch 1      batch 2      batch 3
 ┌─────────┬─────────┐
 │ half A  │ half B  │  A: VU1 works   A: loading   A: VU1 works
 │         │         │  B: loading     B: VU1 works B: loading
 └─────────┴─────────┘
```

The data path has two ready-made commands for this (a base address and an offset that
swap each batch), so loading and working overlap.

**Gains and costs.** Less waiting. But each batch holds half as much (about 55 triangles
instead of 110), so there are twice as many batches and twice the fixed fees per batch.
A scene of many small meshes could get slower.

## Early kick

Send the frame's drawing and start the next frame's game logic at once, while VU1 and
the graphics chip draw.

- **Runs on:** main CPU, VU1 and the graphics chip, side by side.
- **For:** the CPU idle while the frame is drawn.
- **Our status:** **the first half is built, run on a console:** VU1 draws the solid meshes
  while the CPU is still going through them (`Vu1::start` in `crates/ps2-gs/src/vu1.rs`).
  Going on to the next frame's game logic before the picture is done is not.
- **When to reach for it:** a large `vu1_wait_micros` while the game's systems are also
  large. There is no counter for overlap across two frames.
- **Used in:** Sony's 2003 talk asks for VU1 to "run almost 100% of the time" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slide 20); the frame shape of an early kick itself is not described there.

**How it works.**

```
 today:      [ game ][ packets ][ wait for VU1 and GS ]  [ game ][ packets ][ wait ]
 early kick: [ game ][ packets ][ game, next frame    ][ packets ][ game ...
                               [ VU1 and GS draw this frame ]
```

The screen buffers are swapped at the next vertical blank, as now.

### What is built: VU1 draws while the CPU is still busy

```
 before: [ solid meshes: queue, cut ][ wait ][ see-through ]
                                     [ VU1  ]
 now:    [ solid meshes: queue, cut ][ see-through ]
             [ VU1 ][ VU1 ][ VU1 ]
```

After each solid mesh the renderer calls this:

From `crates/ps2-gs/src/vu1.rs`, lines 1306-1319:

```rust
        /// Sends what is queued, if there is enough of it and the transfer before has
        /// ended, and does not wait: VU1 draws while the CPU gets the next batches ready.
        /// What the batches lie in must stay as it is until [`Vu1::flush`] has returned.
        ///
        /// Between this and the end of [`Vu1::flush`] and [`Vu1::wait`], nothing may be sent
        /// to the GS another way: it would land between two batches, and each changes the
        /// settings the other counts on.
        pub fn start(&mut self) {
            // (Each transfer costs a call to the kernel, to write the cache out.)
            const ENOUGH: usize = 100;
            if self.queued.len() >= ENOUGH && D1_CHCR.read() & crate::regs::CHCR_START == 0 {
                self.send_queue();
            }
        }
```

- `queued` is the list being written. `D1_CHCR` is the register of the DMA channel to VU1: its start
  bit is on for as long as a list is being read.
- `send_queue` swaps two lists. The hardware reads `running`, the CPU goes on writing in `queued`.
  With one list the CPU would write over what is being read.
- `ENOUGH` is in quadwords (16 bytes), about five meshes. Handing over a list costs a call to the
  console's kernel, so it is not done for every mesh.

**The rule that makes it safe.** VU1 and the CPU both draw through the graphics chip, and the chip
has one set of settings: one texture, one kind of depth test. If the CPU sent a triangle between two
batches, it would be drawn with a batch's texture, and the batch after it with the CPU's. So **while
VU1 runs, the CPU sends nothing**. The triangles it cuts from solid meshes wait in a packet:

From `crates/bevy_ps2/src/render3d.rs`, lines 2154-2172:

```rust
/// Has every solid mesh on screen: waits for the vector unit to draw the rest of them, and
/// sends the triangles the CPU has cut (`early`: they come after the vector unit's).
#[inline(never)]
#[optimize(size)]
fn finish_solid(
    packet: &mut Packet,
    vu1: &mut Option<Vu1>,
    early: bool,
    profile: &mut crate::render::Profile,
) {
    use ps2_rt::time::{cycles, micros};
    let started = cycles();
    if !early {
        packet.send();
    }
    finish_queue(vu1);
    packet.send();
    profile.vu1_wait_micros += micros(cycles().wrapping_sub(started));
}
```

`finish_queue` sends the rest and waits for VU1; then the packet goes out. See-through meshes and
particles come after that, in their old order, because for them the order is the picture. If the
packet grows past 30,000 quadwords, it cannot wait any longer (`early` is then `false`), and the rest
of that frame is drawn as it was before.

**What you see of it:** nothing. Where a triangle cut by the CPU and one of VU1's cover the same
pixel at the same depth, the CPU's is on top now, and before it was VU1's. The two work out a colour
in slightly different ways, so it can differ by 1 in 255. `mist` has 3,532 such pixels of 327,680; its
checksum changed for that reason. The six reference pictures and `city` did not change.

**What it gains** depends on how much there is for both to do. The big case, an action game with a
textured level: 9,000 triangles in 146 meshes a frame, with grass, water and particles.

| Console, 290 frames, 28 December 2026 | Before | Now |
|---|---|---|
| A frame's work, mean | 21.7 ms | 17.0 ms |
| The most | 26.2 ms | 21.6 ms |
| Frames over 20 ms | 198 | 7 |
| Waiting for VU1 in the middle of the frame, mean | 4.8 ms | 0.1 ms |

That wait had been in no counter: `vu1_wait_micros` was only the wait at the end of the frame, 0.04
ms, and the game looked as if VU1 had nothing to do with it. The wait for the solid meshes is
counted there now. **A sum of the counters well below `work_micros` means that something is not
counted**, and is worth a look of its own.

**Try changing it.** `ENOUGH` in `crates/ps2-gs/src/vu1.rs`, with `./x ps2 stress --release --test` on
a console, in microseconds. Each line of `stress` is a scene of its own:

| `ENOUGH` | 64 small meshes, 768 triangles: queueing; waiting; work | 36 meshes, 2,880 triangles: queueing; waiting; work |
|---|---|---|
| `usize::MAX` (never early) | 656; 400; 5,250 | 378; 1,352; 4,811 |
| **100** (as it is) | 830; 26; **5,104** | 447; 959; **4,634** |
| 1 (as often as it can) | 1,111; 5; 5,397 | 455; 925; 4,612 |

With many small meshes, handing over every little list costs more than it gains. With few large
ones it makes no difference. In both, VU1 waits less than it did. These scenes gain only 3 to 4 per
cent: the CPU has little to do in them that VU1 could work beside.

**What is not built:** going on to the next frame's game logic while VU1 still draws this one (the
diagram at the top of this section).

## Triangle strips

Send each new corner once: in a strip, every corner after the first two makes a triangle
with the two before it.

- **Runs on:** the converter (making strips) and VU1 (a program that reads them).
- **For:** vertex work: `vu1_wait_micros`, `triangles`.
- **Our status:** **not built.** Searched for "strip" in `crates/ps2-gs/src`,
  `crates/bevy_ps2/src` and `tools/gltf2scene.py`: only the sky picture's strip of
  sprites. Planned "once art is smooth-shaded enough to gain from them"
  ([Roadmap](../ROADMAP.md#the-vector-unit)).
- **Used in:** Jak and Daxter's level renderer, also used in Ratchet & Clank: "The different LOD levels are converted to triangle strips" ([Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/tfrag_renderer.md)).

**How it works.** A hundred triangles as a list are 300 corners; as one strip, 102.
Fewer corners: less data and fewer transforms. The roadmap gives 1.5 times for
flat-shaded meshes and up to 2.9 times for smooth ones *(how this was found is not
written down; take it as an estimate)*. Flat shading gains less because each face has
its own normal, so its corners cannot be shared.

**Costs.** The converter must cut meshes into strips, and the program must mark where
each strip starts.

## Program variants per material

One VU1 program for each combination of features, all loaded at once; each batch calls
only what it needs.

- **Runs on:** VU1.
- **For:** a feature (fog, coloured light, bones) costing every mesh, even those without
  it.
- **Our status:** **partly built.** Two programs are assembled and run on a console: `mesh`
  (70 cycles a triangle) and `mesh_lit` (82). Two more, `mesh_fog` and `mesh_lit_fog`, are
  assembled and loaded only by a game with fog (`Vu1::load_fog_programs`,
  `crates/ps2-gs/src/vu1.rs`) and give on a console what their references give; their cost is
  73 and 85 cycles *(on a model of VU1, `crates/ps2-gs/src/vu1_model.rs`, which gives the
  first two their console-verified 70 and 82)*. No counter for cycles a triangle while a game
  runs.
- **Used in:** Ratchet & Clank has a separate VU1 renderer per kind of object (moby, shrub, sky, tfrag, tie) ([Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/renderers.md)); that is per kind of object, not per material feature.

**How it works.** A batch's header names the program that runs it (`Setup::lights` in
the engine). A mesh without fog does not pay the fog program's three extra cycles.

**Costs.** The variants multiply: three features that can each be on or off are eight
programs, and all must fit in 2,048 instructions. If they do not, the programs are
swapped per level.

## Instancing

Draw one mesh in many places without copying it: first by sharing its memory, then by
keeping its corners in VU1 and sending only a new matrix for each copy.

- **Runs on:** main CPU (level 1); VU1 (level 2).
- **For:** many copies of the same thing: trees, crates, rocks.
- **Our status:** **partly built.** Level 1 is built and run on a console:
  `Scenes::spawn_prop` (`crates/bevy_ps2/src/scene.rs`), the `Instances` component
  (`crates/bevy_ps2/src/instances.rs:38`) and `Mesh::repeated`. Level 2 is not built: it needs
  a vector-unit program that takes several matrices per batch ([Roadmap](../ROADMAP.md#next)).
  Counter: `FrameStats::instances`.
- **Used in:** Ratchet & Clank: "Tie Renderer: Used for drawing large instanced geometry … Also inherited from Naughty Dog", each instance with its own matrix ([Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/renderers.md), [shrubs](https://github.com/chaoticgd/wrench/blob/master/docs/shrub_renderer.md)); Jak and Daxter uploads "the actual matrix … to VU1 per instance" ([OpenGOAL source](https://github.com/open-goal/jak-project), `engine/gfx/tie/tie-h.gc`).

**How it works.**

1. *Shared memory.* Copies point at the same corner data and texture. Each copy is still
   its own batch, and its corners are carried to VU1 again for each copy.
2. *True instancing.* The corners go into VU1's memory once and stay there; for each
   copy only a new matrix is sent and the program started again. The data moved no longer
   grows with the number of copies. The mesh must fit in one batch.

**How the repository differs.** The catalog does not know `Instances`: one entity that
holds many copies, with a fixed capacity, each copy culled on its own
([Billboards, copies and hiding](../models/billboards-and-copies.md#many-copies-of-one-mesh)). It saves entities, not the hand-off to
VU1 per copy.

## Smaller vertex data

Store positions and texture coordinates as 16-bit or 8-bit integers, and let the data
path widen them to floats on the way into VU1.

- **Runs on:** the converter (packing), the data path (widening), VU1 (scaling).
- **For:** meshes filling the heap and the data path (144 bytes a triangle today).
- **Our status:** **not built.** Only the 32-bit unpack (`UNPACK_V4_32`) is used
  (`crates/ps2-gs/src/vu1.rs`). Counters: `ps2_rt::heap::used()`
  and the [build report](../performance.md#the-build-report) give the totals, not a
  figure per vertex format.
- **Used in:** Sony's 2003 talk: "Pack the geometry – e.g. V3_16 for vertex data" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slide 24); Jak and Daxter's level data is widened by the data path's unpack modes ([OpenGOAL notes](https://opengoal.dev/docs/porting-info/drawable_and_tfrag/porting_tfrag)).

**How it works.**

1. Merge duplicate corners.
2. Keep positions as 16-bit integers plus a scale and an offset for the mesh; texture
   coordinates as 16 bits; normals as small integers too.
3. The data path's unpack command (VIF) widens 8- or 16-bit integers to 32 bits as it
   copies them. The mesh stays small in memory; VU1 still sees full-size numbers.
4. The program turns each integer into a float and multiplies by the scale: a few cycles
   more.

**Costs.** Precision: at 16 bits, a 65-metre mesh has steps of 1 mm *(calculation)*,
plenty for most meshes. The widening by the data path has not been checked for this
project; try it before relying on it.

## Levels of detail

Several versions of an object, from fine to coarse; the further away it is, the coarser
the version drawn.

- **Runs on:** main CPU (the choice); Blender (the versions).
- **For:** far objects that cost as many triangles as near ones.
- **Our status:** **built, run on a console** (`examples/city`). `Lod` (`crates/bevy_ps2/src/lod.rs:40`),
  from `_LOD1` names in Blender, with a `LodDistance` and hysteresis; only for objects of
  one material, not for boned meshes. The versions can be made by the converter
  (`tools/lod.py`: quadric error simplification, smaller textures, by settings;
  [Automatic levels of detail](../lod.md), `examples/auto-lod`). Counter: `FrameStats::lod_reduced`. Guide:
  [Levels of detail](../lod.md#level-of-detail-by-distance).
- **Used in:** [Jak and Daxter](https://www.gamedeveloper.com/design/postmortem-naughty-dog-s-i-jak-and-daxter-the-precursor-legacy-i-) ("several complex level-of-detail (LOD) schemes"); [Shadow of the Colossus](https://glitterberri.com/extended-developer-interview/the-graphic-designers-tell-it-straight-2/) ("The further away from the player a model is, the less polygons it has"); Grand Theft Auto: Vice City loaded the detailed versions of buildings only when the player was not flying, by its technical director's account ([80.lv](https://80.lv/articles/gta-3-developer-explained-why-he-had-to-slow-players-down/)).

**Why it works on this console.** VU1 spends the same 70 cycles on a triangle whether it
covers one pixel or a thousand, and the graphics chip has a set-up cost per triangle.
Halving the triangles of a far object halves its VU1 time, with no visible change.

**How to do it.** Let the converter make the coarser versions from the high-detail
model ([Automatic levels of detail](../lod.md): any number, each with its triangles,
texture size and distance), or make them in Blender (Decimate) and name them by the
rule. Put the switching distance near where the fog thickens, so the jump is hidden.
Use a nearer distance coming in than going out (hysteresis), so an object at the border
does not flicker between versions.

**Costs.** Memory for each version (about a third of the top version's again, with
quarter steps); with the converter making them, no artist's time.

**How the repository differs.** The catalog says the engine does not have it; it does,
in the catalog's design (names, hysteresis).

## Impostors and billboards

Replace a far object with a picture of it on one rectangle that always faces the
camera.

- **Runs on:** the graphics chip (one sprite); the converter or Blender (the picture).
- **For:** very far objects whose coarsest mesh is still too much.
- **Our status:** **partly built.** `Billboard` (`crates/bevy_ps2/src/billboard.rs:51`),
  a picture that faces the camera, with frames from a sheet; run on a console (`extras`).
  Pictures of a model taken from one or eight angles are not built. Counter:
  `FrameStats::billboards`. Guide: [Billboards, copies and hiding](../models/billboards-and-copies.md#billboards).
- **Used in:** no sourced example of flat pictures for far objects.

**How it works.** Take a picture of the object ahead of time and put it on a rectangle
turned towards the camera. From afar it looks the same. A better version takes pictures
from several angles and shows the nearest one as the camera goes round; on this console,
eight pictures and the nearest chosen is the sensible form.

**Gains and costs.** Two triangles instead of hundreds. Costs: texture memory, an alpha
test for the edges, and it looks flat close up.

**How the repository differs.** `Billboard` is drawn as one sprite of the graphics chip
(five register writes), not as a textured rectangle through VU1.

## Grass

Thousands of blades, each a few numbers in a record; a VU1 program builds each blade's
shape, bend and wind.

- **Runs on:** VU1 (blades), the converter (placing the records).
- **For:** fields of grass that cannot be stored as meshes or made on the CPU.
- **Our status:** **not built** (searched "grass": only text in the docs).
- **Used in:** no PS2 game; the method is from a talk on a modern game, retold in a video, not checked.

**How it works** (the way described for a modern game; on this console it is an
untried assessment):

1. The world is cut into tiles, each with the grass's density, height and colour. Grass
   is drawn and culled tile by tile.
2. Each blade is one record: position, direction, height, bend. No corners are stored.
3. Blades sit on a grid, each moved by a small random amount, so the cover is even and
   still looks natural.
4. The program works out each corner from its number along the blade (base to tip,
   left or right edge); the blade narrows to the tip.
5. Each blade is turned by its own angle and bent forward by an amount that grows with
   height.
6. Wind: a few values per tile, worked out on the CPU, blended across the tile by the
   program (VU1 cannot read a texture). Small bends need no sine: moving a corner
   forward by the square of its height is nearly the same.
7. Colour by corner: dark at the base, light at the tip.
8. Near tiles: five corners a blade (three triangles); far tiles: three (one).

**Costs.** A new VU1 program and blade placing in the converter. About 150 to 250 cycles
a blade, 1,000 blades 0.5 to 0.9 ms of VU1 arithmetic *(estimate)*; the real limit may
be the graphics chip filling thousands of thin, overlapping triangles. No alpha test is
needed.

**How the repository differs.** The repository's written route for grass is many copies
of a mesh (`Instances`, `Mesh::repeated`), not a grass program.

## Particles and camera-facing quads

Send each particle as one point and let a program grow it into a rectangle facing the
camera.

- **Runs on:** in the catalog, VU1; in the engine, the main CPU and the graphics chip.
- **For:** smoke, sparks, fire.
- **Our status:** **built, run on a console.** `Emitter`
  (`crates/bevy_ps2/src/particles.rs:100`): the CPU moves each particle and sends a run of
  graphics-chip sprites, three register writes each (five with a picture). Counters:
  `FrameStats::particles`, `particle_step_micros`, `particle_draw_micros`. Guide:
  [Particles](../particles.md#emitters).
- **Used in:** Jak and Daxter draws its sprites with a VU1 program of its own ([OpenGOAL source](https://github.com/open-goal/jak-project), `engine/gfx/sprite/sprite.gc`).

**How it works (the catalog's way).** A particle is a position, a size and a colour.
VU1 turns the point into a screen position and adds four corners around it, half the
size left, right, up and down: built in screen space, the rectangle faces the camera by
itself. The graphics chip's sprite needs only two corners (top left, bottom right).
Moving particles (position plus speed, speed plus gravity, life minus one) is plain
array work on the CPU.

**How the repository differs.** The engine does not use VU1 here: the CPU works out each
particle and sends sprites straight to the graphics chip. Moving particles on VU0 was
considered and decided against ([Vector maths on VU0](../vu0.md#where-the-engine-uses-vu0)).
Which way is cheaper on a console is not measured; what the CPU's way costs is ([the
table](../particles.md#what-particles-cost)).

## Scrolling texture coordinates

Add a small offset to the texture coordinates each frame, so the picture slides over the
surface: water, lava, clouds.

- **Runs on:** VU1 in a game that has fog; the main CPU on a console in a game without.
- **For:** surfaces that should flow.
- **Our status:** **partly built.** `UvScroll` (`crates/bevy_ps2/src/render3d.rs`) works on a
  PC and the web. The offset is in the two VU1 programs that also do fog (`mesh_fog.vsm`,
  `mesh_lit_fog.vsm`: run on a console in `mist`). Only a game's first `Fog` loads them, so on
  a console a scrolled mesh goes to the vector unit in a game with fog and is drawn by the
  main CPU in a game without ([Textures that
  move](../effects/moving-textures.md#textures-that-move)). There it is counted in
  `cpu_meshes` and `cpu_reasons[1]`, shared with mirrored meshes.
- **Used in:** no sourced example.

**How it works.** The offset goes in the batch's header; the program adds it to each
corner's texture coordinates: one addition a corner, and the mesh's data never changes.
Two layers scrolled at different speeds and directions give water depth.

## Splitting large triangles, avoiding tiny ones

Keep triangles near the camera a few metres across, and do not make tiny or long thin
ones.

- **Runs on:** Blender and the converter (a rule).
- **For:** wrong-looking fog and light over long surfaces; wasted VU1 time on tiny
  triangles.
- **Our status:** **partly built.** The rule is written (4 m ground pieces in
  [Fog by distance](../effects/fog.md#cut-long-surfaces-into-pieces), 10 to 20 m tiles in
  [From Blender](../BLENDER.md#budgets-what-a-ps2-can-take)); the converter has no step
  for it. No counter.
- **Used in:** Sony's 2003 talk: VU1 "often stalls on big polygons – Subdivide when possible"; "Keep polygons GS friendly – 32 pixels wide" ([Sony 2003](https://retrocdn.net/images/8/81/HowFarHaveWeGot.pdf), slides 20, 27).

**Why.** Light and fog are worked out at the corners and spread in a straight line across
the triangle. A triangle from your feet to the horizon has "no fog" at one corner and
"full fog" at another, and the straight blend between looks wrong. Cut long surfaces
every few metres (the fog guide says 4 m). On the other side, tiny and long thin
triangles waste VU1's fixed time per triangle. The balance on this console: triangles a
few metres across near the camera, larger ones far away.
