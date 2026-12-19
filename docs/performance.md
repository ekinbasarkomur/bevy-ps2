# Performance

A PlayStation 2 has a 294 MHz CPU. A game holds full frame rate if all of a frame's
work fits in one TV frame: **20 ms** on a PAL console (50 Hz), **16.7 ms** on an NTSC
one (60 Hz). This page is about staying inside that.

Every time on this page was measured on a real console (an SCPH-70004) and is quoted
from the [changelog](../CHANGELOG.md) or the [roadmap](ROADMAP.md). A PC or a browser
cannot tell you anything about speed: they are a different machine, far faster. They
do count the same things (triangles, meshes, which path a mesh took), which is half of
what you need.

## Measure first

[`FrameStats`](reference.md#framestats) is a resource the engine fills in every frame:

```rust
fn meter(stats: Res<FrameStats>) {
    if stats.frame % 50 == 0 {
        println!("work {} us of {} us; {:?}", stats.work_micros, stats.period_micros, stats.profile);
    }
}
```

`work_micros` is the number that must stay under the frame period. If it does not, the
game does not crash: it runs at half the frame rate (and anything that moves by a fixed
amount per frame, rather than by `time.delta_secs()`, slows down).

[`profile`](reference.md#profile) says where the time went:

```text
start of frame ─ early ─ PreUpdate ─ update ─ PostUpdate ─ late ─ drawing: collect, cpu, vu1 queue, vu1 wait ─ 2D
                 └────────────── systems_micros ───────────────┘  └──────── draw_3d_micros ────────────┘
```

| Field | It is high when | What to do |
|---|---|---|
| `early_micros` | Rarely: the clock, the controller, Bevy's bookkeeping | Nothing; an empty Bevy frame is 297 µs in all |
| `update_micros` | Your own systems are expensive | See [Game code](#game-code) |
| `late_micros` | Many animated objects, deep parent-child trees that move, large boned meshes | Fewer keys and objects; smaller skinned meshes |
| `collect_micros` | Very many `Mesh3d` entities | Merge static pieces into fewer meshes |
| `cpu_micros`, `cpu_meshes`, `cpu_reasons` | Meshes at the edge of the view are also being worked on by the main CPU, which cuts the triangles that cross it. The reasons count: reached the near plane / mirrored (negative scale) / reached the sides of what the graphics chip can draw | See [3D](#3d) |
| `vu1_queue_micros`, `vu1_meshes` | Many meshes: each costs a fixed hand-off | Fewer, larger meshes |
| `vu1_wait_micros` | Many triangles, or many large ones: the vector unit and the graphics chip are the limit | Fewer triangles; less overdraw |
| `culled_meshes` | (A count, not a cost: meshes out of view, skipped for almost nothing) | Splitting a level into pieces lets more of it be skipped |

`examples/stress` puts these on screen for grids of 16 to 256 meshes, so you can find
out on your own console what a scene of a given size costs.

## What things cost

Measured on a console:

| What | Cost | Source |
|---|---|---|
| An empty Bevy `App::update()` | 297 µs | `ecs-bench` |
| 1000 entities, one movement system | 504 µs a frame | `ecs-bench` |
| 5000 entities, one movement system | 1137 µs a frame: about 170 ns an entity | `ecs-bench` |
| Spawning an entity with two components | 4 µs | `ecs-bench` |
| 502 quads with three systems, input and drawing | 2.8 ms a frame | `quads` |
| 900 lit triangles on the vector unit (smooth, textured, flat) | 2.5 ms a frame | `models` |
| Music from a file, mixed with sound effects | 3.9 ms a frame for the whole example | `music` |
| A walk-around scene from Blender with an animated character and a boned flag | 3.3 ms a frame | `scene` |
| A 3D racing game: about 1,060 triangles in 105 meshes, four cars, sound | 6.6 ms a frame | `rally` |
| A baked level of 900 triangles, three things under coloured lights, two blob shadows, a sky | 4.5 ms a frame | `dusk` |

The vector-unit program takes 70 cycles a triangle. The newer examples (`bricks`,
`forage`, `sparks`, `menu`, `gallery`, `hopper`, `puppet`, `jukebox`, `stress`,
`launches`) have **not been measured on a console yet**; they were written to stay well
inside the figures above.

Memory, for scale: an empty `App` uses 43 KB of heap and 5000 entities 693 KB, out of
26 MiB.

## 2D

- **Quads are cheap.** A quad is one component read on the CPU and one rectangle for the
  graphics chip. Hundreds are fine (see the table).
- **Sprites cost video memory, not much time.** What limits them is the 4 MB of video
  memory: 1.5 MB for textures in a 2D game. A picture with at most 256 colours is stored
  as a palette texture, a quarter of the size; the build reduces `.png` files to that
  unless you name them `.full.png`.
- **Large blended areas cost fill rate.** A half-transparent sprite the size of the
  screen makes the graphics chip read and write every pixel again. A few are fine;
  layers of them are not.
- **Text is sprites**, one per character. Change `text.text` only when the words change:
  `format!` allocates, and writing to a component marks it as changed.
- **Do not spawn and despawn every frame.** Keep a pool and reuse it, as
  `examples/sparks` does with its particles.

## 3D

- **The fast path is the vector unit (VU1).** Every solid mesh in view is transformed,
  lit and culled there, from data laid out once; the CPU writes 16 quadwords per batch
  of up to 110 triangles. Reaching the far distance costs nothing extra.
- **The edge of the view costs CPU time.** A mesh that reaches the near distance, or
  the sides of what the graphics chip can address (1023 pixels around the screen's
  centre), is also gone through on the main CPU, which cuts and draws the triangles
  that cross the edge; the vector unit draws the rest. A see-through mesh at the edge,
  and a mirrored one (a negative scale), are done on the CPU entirely.
  `profile.cpu_meshes` and `cpu_reasons` tell you how many and why. The usual case is
  the ground under the camera (0.3 ms in the walk-around example): cut a large ground
  into tiles of 10 to 20 metres so that few of them cross the edge at once, and apply a
  negative scale in Blender instead of leaving it on the object.
- **Bake the level's light; light only what moves.** A baked mesh (an Emission material
  in Blender, `Mesh3d::unlit`) and a mesh under the one white `Light` take 70 cycles a
  triangle on the vector unit. Coloured lights (`Sun`s with an `Ambient`) take 82, and
  only for the meshes they light. A `BlobShadow` is one floor look-up and twelve
  triangles on the main CPU; the first one in a frame also makes the vector unit finish
  what it has queued before the shadows are drawn (`examples/dusk`: 1108 triangles, two
  shadows, 4.5 ms a frame).
- **Fog and moving textures are not on the vector unit yet.** A mesh under a `Fog`, or
  with a `UvScroll` that has moved, needs one of two new vector-unit programs that are
  written but not assembled or checked. Until they are, a console draws such meshes on
  the main CPU: fine for a pond, dear for a whole fogged level. Nothing of this has
  been measured. See [Effects](effects.md).
- **Each mesh has a fixed cost**, so 100 small meshes cost more than one mesh with the
  same triangles. Join static scenery that is seen together; keep apart what can be
  culled separately.
- **Out of view is nearly free**: a mesh whose bounding ball is outside the view is
  skipped before any per-triangle work.
- **See-through meshes** (`AlphaMode::Blend`) are sorted and drawn last; keep them few
  and small on screen. Cut-outs (`AlphaMode::Cutout`) cost almost nothing extra.
- **Bones are bent on the main CPU**, once per position of the mesh per frame. A few
  hundred triangles per boned mesh is the guide; a character made of rigid parts
  animated as objects costs no bending.
- **Depth has 16 bits.** Keep the camera's far distance within about 200 times its near
  distance, or distant surfaces flicker through each other.

## Game code

- **`f32`, never `f64`.** The console's FPU is single precision; `f64` runs in slow
  software.
- **Use `ps2_rt::float::{sin, cos, atan2}`** in hot code. The usual maths library works
  these out in double precision.
- **Let the ECS do the looping.** Iterating thousands of components is cheap (170 ns
  each); what costs is what you do per entity.
- **Avoid allocating every frame**: no `format!`, `Vec::new()` or `String` building in
  a system that runs each frame unless something changed. `Local<Vec<_>>` keeps a
  buffer between frames.
- **Things that never move cost nothing to keep still**: transforms are passed down
  only through trees in which something changed.
- **Move by time, not by frame**: `speed * time.delta_secs()`, so the game runs at the
  same speed at 50 and 60 Hz, and keeps its speed (if not its smoothness) when a frame
  is missed. Clamp the step (`.min(0.05)`) where a long frame could throw something
  through a wall; a memory card write is such a frame.

## Memory budgets

| | Budget | What happens over it |
|---|---|---|
| Heap | 26 MiB, on every platform | `OUT OF MEMORY: …` and a panic |
| Program (code and data) | 4 MiB | `./x ps2` fails the build (`elf-size`) |
| Stack | 128 KiB | A panic that says "stack overflow" (checked once a frame on the console) |
| Video memory | 4 MB in all; about 1.5 MB for textures in 2D, 0.9 MB in 3D | `out of video memory: …` and a panic |

`ps2_rt::heap::used()` and `peak()` report the heap; `Display::free_texture_kb()` the
video memory left; `./x ps2` prints the program's size at every build. The same limits
are enforced on the PC and the web, so memory is the one budget you can check without
a console ([Three platforms](PLATFORMS.md)).

## A way of working

1. Build the scene; run it on the PC or the web for correctness and memory.
2. Run it on the console early, with `FrameStats` printed or on screen.
3. If `work_micros` is over budget, read `profile`, change the one thing it points at,
   and measure again.
4. Write the number down. The changelog of this project is, in large part, a list of
   such numbers.
