# Architecture

How the engine is put together. For using it, start at the [index](README.md); for what
each platform promises, see [Three platforms](PLATFORMS.md).

## Layers

```
game                 your code: no_std, no platform-specific code            (games/, examples/)
rules                game rules shared by the examples: health, death, teams     (crates/rules; optional)
bevy_ps2             Bevy plugin: runner, time, gamepad, 2D, 3D, scenes, sound (crates/bevy_ps2)
bevy_app, bevy_ecs   Bevy's core from crates.io (three crates with a patch: patches/)
ps2-gs, ps2-pad      graphics chip; controllers                              (crates/ps2-gs, ps2-pad)
ps2-rt               runtime: entry, print, heap, panic, f32, atomics        (crates/ps2-rt)
ps2-sys              declarations of PS2SDK C functions                      (crates/ps2-sys)
PS2SDK (C)           startup code, libc, kernel call stubs                   (linked, not ours)
PS2 BIOS / hardware
```

On a PC or the web the bottom of the stack is different and everything above it is the same:

```
ps2-gs → ps2-softgs  the same packets, run by a software model of the graphics chip
ps2-rt → std         the same heap and stack limits, enforced in software
ps2-pad → host       keyboard or gamepad through the same API
```

A crate may only depend on crates below it.

## What is in the engine, and what is not

`bevy_ps2` has the mechanisms every game uses, and no game's rules. It finds who was
touched, by what, how far away and in which frame; it walks characters against the
level, reads the controllers, looks along lines of sight, loads levels, leaves out what
is too far to draw; and it reports all that in messages. It does not know what health
is, or that things die.

The test for something new is one question in two halves: **does every game use it, and
could a game do it by reading a message?** "The blade met the third collider" needs the
colliders and last frame's places: no message could tell a game that, so the engine
does it. "The beetle loses two" is one subtraction after such a message: it is a rule.

| In the engine | A rule, outside it |
|---|---|
| `Hitbox`, `Projectile`, `Shoot`, `Blast`; `HitLanded` for each hit | `Health`, `Hurt`, `Died` |
| `Damage`: three numbers carried and never read | what a kind of damage is called, `Resistance`, `HurtScale` |
| `HitGate`: a question asked of the game before a hit is sent | `Team` |
| `Blasts::set_off`: a blast from any system | `BlastOnDeath` |
| `Cue`, `burst_at`, `SoundOnHit` | `SoundOnDeath`, `BurstOnDeath`, `DespawnOnDeath` |
| `MovePush`: a velocity on top of a walk | `KnockOnHit` |
| `Overlaps`: what touches what | `HealOnTouch` |

The right-hand column is the library `crates/rules`, which the examples use and
[Rules are yours](rules.md) teaches. It depends on the engine and the engine does not
know it: it uses only what a game's own code could use, so that it can be copied file
by file, or become a package of its own. Where a rule needed something the engine did
not say, the engine gained the general thing (the left-hand column) and not the rule.

The rules run in `PostUpdate`, after `Ps2Systems::LateJobs`, when every hit of the frame
has been sent; what answers a death runs after `Ps2Systems::Jobs` of the next frame
([When the rules run](rules.md#when-the-rules-run)).

## How a PS2 build works

1. **cargo** compiles the program (a `staticlib`) and Rust's `core`/`alloc` for the PS2 CPU,
   as described by `ps2-ee.json` (R5900, n32 calling convention, single-precision FPU).
2. **The PS2 GCC** in Docker links that library with PS2SDK's startup code (`crt0`), linker
   script and C libraries (`tools/link.mk`). Rust and C can call each other.
3. **`tools/r5900-fixup.py`** rewrites float compares the PS2's FPU lacks into equivalent ones
   and fails the build if any other unsupported instruction remains (64-bit multiply/divide,
   double-precision FPU, `ll`/`sc`).

## Why these choices

| Choice | Reason |
|---|---|
| Custom target JSON with `cpu: r5900` | LLVM knows this CPU: no 64-bit multiply/divide, short-loop hardware bug workaround. No upstream Rust target exists for the PS2. |
| n32, hard single float | Matches the PS2 GCC, so Rust objects link with PS2SDK objects. |
| `max-atomic-width: 32`, `atomic-cas: false` | The CPU has no `ll`/`sc`. `core` offers load/store atomics only (plain reads and writes, safe on one core); compare-and-swap comes from `portable-atomic` over a critical section that disables interrupts. |
| `__addsf3`… defined in `ps2-rt` | LLVM calls software routines for `f32` maths on this CPU. Ours are one FPU instruction each. |
| Link with PS2SDK first | Something runs on the console from day one. Each C piece is replaced by Rust when the Rust version passes the same test. |

## What is still C

Startup (`crt0`), `printf` and file access (libc `open`/`read`/`write`), the pad client library (libpad), the heap (`memalign`/`free`), kernel
calls (`SetGsCrt`, `GsPutIMR`, `SyncDCache`, `DIntr`/`EIntr`, `GetRomName`, `SleepThread`) and
framebuffer readback (`ps2_screenshot`). Drawing is Rust writing hardware registers.

The I/O processor side (pad, sound, disc and network drivers) stays as PS2SDK's prebuilt
modules, loaded at run time: it is a different CPU with its own toolchain.

## Testing

A test program ends by printing `PS2TEST status=N`. `tools/ps2-test` resets the console, runs
the program over ps2link, stops at that line and exits with N (124 on a hang or crash).

Rendering is checked exactly: the program reads its framebuffer back from video memory and
compares pixels and a CRC-32. The real console is the reference; no emulator is part of the
process. `tools/pc-test` and `tools/web-test.mjs` follow the same protocol off-console, and
CI runs those and builds every PS2 program; the console run itself is done by hand before a
release. See [Testing a game](testing.md).

## The vector unit (VU1)

`crates/ps2-gs/vu/mesh.vsm` is the VU1 program: 34 instructions of set-up and a loop of
70 per triangle. For every corner it takes a position, a normal, a texture point and a
colour; it multiplies by the matrix, divides by w, lights the corner, and converts
everything to the graphics chip's formats. A float result on the vector unit can be read
four instructions after it is computed, so the loop works on the three corners and on the
start of the next triangle in turns and never waits: 70 cycles a triangle.

A second program, `vu/mesh_lit.vsm`, is loaded behind it and does the same with coloured
lighting: three lights from a direction, each with a colour, plus one colour from the
sky above and one from the ground below, stopped at full brightness. It lays the four
directions side by side so that three instructions give all four "how squarely does
this corner face it" numbers at once, and takes 82 cycles a triangle. A batch says which
program runs it (`Setup::lights`); a game that never asks for colours, and every baked
mesh, runs only the first. Both have a step-for-step twin in Rust
(`ps2_gs::vu1::reference`, `reference_lit`) that PC and web use, and `examples/vu1test`
compares the two with it bit for bit on a console.

Two more sources lie beside them, `vu/mesh_fog.vsm` and `vu/mesh_lit_fog.vsm`: the same two
programs with a fog value per corner and an offset added to the texture points (73 and 85
cycles a triangle). On 27 December 2026 they passed on a console: `examples/vu1test` compares
them with their references there too, and `examples/fog` and `examples/mist` draw with them. A
game loads them only once it has fog (`Vu1::load_fog_programs`, called by the `Fog` resource's
own job, which is the only code that names them), so a game without fog does not carry them.
Their Rust twins (`reference_fog`, `reference_lit_fog`) are what PC and web run.

`ps2-gs/src/vu1_model.rs` is a model of VU1 for tests: it runs the assembled bytes of
all four programs on a PC (upper and lower halves, four-cycle results with waits,
flags seen four cycles late, Q seven cycles after `div`, delay slots) and the tests
compare their output with the references word for word. It gives `mesh` and
`mesh_lit` the 70 and 82 cycles a triangle measured on a console.

A triangle gets the chip's "do not draw" flag if it faces away (the sign of its area on
screen), lies wholly beyond the far distance, or has a corner in front of the near
distance or more than 1023 pixels from the screen's centre, which is all the chip can
address. One instruction, `clipw`, makes all those tests, given a matrix
(`ps2_gs::vu1::guard`) in front of the projection that squeezes and stretches clip space
to match. A triangle that crosses the far distance is drawn with its depth held there.
The result is written over the input and sent to the chip by the program itself
(`XGKICK`), together with the batch's texture, wrap, test and depth-write settings.

A mesh is laid out for the program once (`Mesh::prepare_for_vu1`, 144 bytes a triangle).
Each frame the CPU writes only 16 quadwords of settings per batch of up to 110 triangles;
the triangles are named by reference in a DMA chain and read by the hardware from where
they lie. Every solid mesh in view goes this way. One that reaches the near distance or
the sides is also looked through on the CPU: first the boxes round groups of its
triangles (`crates/bevy_ps2/src/render3d/cutting.rs`), then the corners of the few groups
that can matter, in the same squeezed clip space, where each
triangle is sorted into "safely inside" (the vector unit has drawn it), "all out", or
"crosses an edge": only the last kind is cut and drawn by the CPU. Where the two could
disagree by a hair about a triangle right at the boundary, both draw it. See-through
meshes at the edge are left to the CPU alone, since drawing one twice would show.

VU1 draws the solid meshes while the CPU is still going through them (`Vu1::start`): there are
two chains, one being read and one being written. Until `Vu1::wait` has returned, the CPU sends the
graphics chip nothing itself, because each would change the other's settings; what it has cut
waits in its packet ([Early kick](optimise/vu1.md#early-kick)).

`ps2_gs::vu1::reference` is the same computation in Rust, used on PC and web;
`examples/vu1test` compares the two bit for bit on a console. Every wait on VU1 has a time
limit: if it does not answer, rendering continues on the CPU.

## Assets and scenes

Nothing is parsed on the console that can be prepared on the development machine. Before
every build `./x` runs `tools/assets.py`, which turns a game's `assets/` folder into
`target/assets/<game>/`:

```
levels/LVL_Island.glb ──gltf2scene.py──▶ levels/LVL_Island.scn    objects, meshes, materials,
                                                                  animations, custom properties
                                         levels/LVL_Island.0.qoi  one picture per texture:
                                         levels/LVL_Island.1.qoi  power-of-two sides, 256 colours
hero.png   ────────────────────────────▶ hero.qoi                 reduced to 255 colours
tune.mp3   ──ffmpeg────────────────────▶ tune.wav                 16-bit mono, 24,000 a second
ding.wav   ────────────────────────────▶ ding.wav                 copied
```

The `.scn` format is documented at the top of `crates/bevy_ps2/src/scene.rs`, which reads
it with a bounds-checked reader: a damaged file is an error, never a crash. Pictures with
at most 256 colours are uploaded as 8-bit palette textures (`Screen::upload_indexed`),
others as 32-bit.

A game reads its files with `ps2_rt::fs::asset("levels/LVL_Island.scn")`, which looks in
the one place the game was started from: `host:` under ps2link (and on PC and web),
`cdrom0:` from a disc or a disc image, `mass:` from USB. A disc's file names are short and
flat, so there each file is stored under eight hex digits of a checksum of its path plus
its extension; `tools/make-iso.sh` and `ps2_rt::fs::disc_name` work out the same name. The start-up code learns which from the path the loader
passes to `main`.

## Video memory

The PS2's 4 MB of video memory is divided into pages of 8 KB and blocks of 256 bytes. The
two screen buffers and the depth buffer take whole pages; textures follow, block by block.
Inside a page the graphics chip does not store rows one after another: the 32 blocks follow
a zigzag, so "the first four blocks" of a page are its top-left corner, not its top row.
`ps2-gs` sizes each texture by the blocks it really touches, and `ps2-softgs` places
blocks in the same order, so two textures that would overlap on the console overlap on the
PC too.

Textures are a stack: each is placed after the last, and memory comes back only from the
top, down to a mark (`Screen::texture_mark`, `Screen::free_textures_since`). There is no
list of free holes on purpose: with 4 MB and textures from 1 KB to 260 KB, holes would
soon be too small for anything. That is where the rule for unloading comes from: a
level's things are everything loaded since a mark, and they go together
(see [Levels and loading](levels.md#the-rule-what-is-unloaded)).

## Ids of things that can be unloaded

Meshes, textures, fonts and scenes are named by small ids. A game that never unloads
must not pay for the possibility, since the renderer looks a mesh and a texture up for
every mesh drawn. So each kind is kept in two lists (`crates/bevy_ps2/src/store.rs`):
until the first unload everything goes into the first, and an id is the place in it, as
it always was. The first unload cuts that list back and closes it for good; what is
loaded later goes into the second list, with ids that have the top bit set and carry
the number of the unload they came after. A lookup tries the first list (one
bounds-checked index, the same instructions as before); only an id that misses there is
looked up in the second, where the number must match. A stale id therefore finds
nothing, in either list, and nothing loaded later is ever found under it.

## Known harmless warning

The linker reports "linking abicalls files with non-abicalls files" (`./x` hides it). The
PS2 GCC marks its objects "abicalls, non-PIC" and Rust marks its objects "no abicalls". Both
make plain direct calls, so they are compatible; only a header flag differs.
