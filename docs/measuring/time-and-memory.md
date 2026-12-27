# Time and memory: `ecs-bench`, `stress` and `bigvram`

Three programs about what things cost. `ecs-bench` times Bevy with nothing drawn,
`stress` times a 3D scene whose size you choose and says where the frame's time went,
and `bigvram` counts video memory. The first two give numbers that mean something only
on a console: a frame there has 20,000 µs at 50 Hz (PAL) or 16,667 µs at 60 Hz (NTSC),
and everything a game does must fit into that. How to act on such numbers is in
[Performance](../performance.md); this part is about the programs that produce them.

## The `ecs-bench` example

### What it shows

How much Bevy costs on the PlayStation 2. Bevy's `App` and its ECS (entities, components
and the systems that go through them: [Bevy in brief](../bevy-in-brief.md)) are the frame
of every game here, so their own cost is paid by every game in every frame. The program
times an empty `App`, then one with 1000 and with 5000 entities that a single system
moves, and prints time and memory for each. It draws nothing, so it has no picture.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc ecs-bench --run` |
| In a browser | `./x web ecs-bench --run` |
| On a console | `./x ps2 ecs-bench --release --run` |
| Its checks | `./x pc ecs-bench --test`, `./x web ecs-bench --test`, `./x ps2 ecs-bench --release --test` |

### Reading the output

On a PC (PC numbers, for the shape of the output only):

```text
ecs-bench
App::new + first update: 183 us, heap 67 KB
empty App::update: 2 us/frame
1000 entities: spawn 0 us each, update 4 us/frame (2 ns per entity), heap 158 KB
5000 entities: spawn 0 us each, update 14 us/frame (2 ns per entity), heap 718 KB
```

| Part of a line | What it is |
|---|---|
| `App::new + first update` | Making the `App` and running it once. The first update builds Bevy's schedules, so it is far slower than any later one |
| `empty App::update` | One frame of an `App` with no systems of the game's and no entities, averaged over 100 frames: what Bevy costs by being there |
| `spawn … us each` | Making one entity with two components |
| `update … us/frame` | One frame with that many entities and the one system, averaged over 50 frames |
| `ns per entity` | That frame minus the empty frame, divided by the entities: what the system pays for each entity it visits |
| `heap` | Memory taken since the program started, in KB |

What a console said (**console numbers**, measured in version 0.3.0 and recorded on the
[Performance](../performance.md#what-things-cost) page):

| What | On a console |
|---|---|
| An empty `App::update()` | 297 µs, about 1.5 % of a 20,000 µs frame |
| 1000 entities, one movement system | 504 µs a frame |
| 5000 entities, one movement system | 1137 µs a frame: about 170 ns an entity |
| Spawning an entity with two components | 4 µs |
| Heap: an empty `App`, and 5000 entities | 43 KB, and 693 KB, out of 26 MiB |

The conclusion drawn from it: Bevy's ECS is not what is expensive on this console. What
a game does per entity, and drawing, is
([Bevy on the console](../inside/bevy-on-the-console.md)). The PC's heap figures above are a
little larger than the console's because a 64-bit PC stores a pointer in 8 bytes and the
console in 4; they are also from today's code, not from version 0.3.0.

### Controls

None: it prints its lines and ends.

### Its assets

None: everything is made in code.

### A tour of the source

One file, `examples/ecs-bench/src/lib.rs`, 79 lines. It uses Bevy's `bevy_app` and
`bevy_ecs` alone, without the engine's `Ps2Plugin`: no screen, no controller, no
drawing, so that nothing but Bevy is in the measurement.

**The work being timed** is the most ordinary system there is: read one component,
write another, for every entity.

From `examples/ecs-bench/src/lib.rs`, lines 12-33:

```rust
#[derive(Component)]
struct Position(f32, f32);

#[derive(Component)]
struct Velocity(f32, f32);

/// The typical game system: read one component, write another, for every entity.
fn movement(mut query: Query<(&mut Position, &Velocity)>) {
    for (mut pos, vel) in &mut query {
        pos.0 += vel.0;
        pos.1 += vel.1;
    }
}

/// Average cost of one `app.update()` in microseconds, over `frames` frames.
fn frame_micros(app: &mut App, frames: u32) -> u32 {
    time::micros(time::measure(|| {
        for _ in 0..frames {
            app.update();
        }
    })) / frames
}
```

`time::measure` runs a closure and returns the CPU cycles it took (on a console, the
processor's own cycle counter); `time::micros` turns cycles into microseconds.
`app.update()` is one frame of Bevy: `App::run` is not used here, the program calls the
frames itself so that it can time them.

**The empty `App`.** `main` makes an `App` with nothing in it and times the first
update apart from the hundred after it:

From `examples/ecs-bench/src/lib.rs`, lines 38-47:

```rust
    let heap_start = heap::used();

    let mut app = App::new();
    let create = time::micros(time::measure(|| app.update())); // first update builds the schedules
    println!(
        "App::new + first update: {create} us, heap {} KB",
        (heap::used() - heap_start) / 1024
    );
    let empty = frame_micros(&mut app, 100);
    println!("empty App::update: {empty} us/frame");
```

**The entities.** The system is added, then the entities in two rounds: up to 1000,
then up to 5000. Spawning is timed by itself; one update follows so that Bevy settles
its tables outside the measurement; then 50 frames are timed:

From `examples/ecs-bench/src/lib.rs`, lines 49-67:

```rust
    app.add_systems(Update, movement);
    let mut previous = 0;
    for total in [1000u32, 5000] {
        let spawn = time::micros(time::measure(|| {
            for i in previous..total {
                app.world_mut()
                    .spawn((Position(i as f32, 0.0), Velocity(1.0, 0.5)));
            }
        }));
        app.update();
        let frame = frame_micros(&mut app, 50);
        println!(
            "{total} entities: spawn {} us each, update {frame} us/frame ({} ns per entity), heap {} KB",
            spawn / (total - previous),
            (frame.saturating_sub(empty)) * 1000 / total,
            (heap::used() - heap_start) / 1024
        );
        previous = total;
    }
```

**The checks** make sure the timed work really happened. A compiler may remove work
whose result nobody reads, and a benchmark of removed work measures nothing:

From `examples/ecs-bench/src/lib.rs`, lines 69-77:

```rust
    // The system really ran: 1 first update + 50 measured frames for everyone, and the first
    // 1000 entities also lived through the 1000-entity round (1 + 50 more).
    let world = app.world_mut();
    let mut query = world.query::<&Position>();
    let count = query.iter(world).count();
    let moved = query.iter(world).all(|p| p.1 == 25.5 || p.1 == 51.0);
    t.check("5000 entities exist", count == 5000);
    t.check("movement system updated every entity", moved);
    t.check("empty frame fits a 60 Hz budget", empty < 16_667);
```

Every update adds 0.5 to the second number of each `Position`. The last 4000 entities
saw 51 updates (25.5); the first 1000 saw 102 (51.0). Any other value means an update
was skipped or counted twice.

### What it checks

3 checks (`./x pc ecs-bench --test`); the program prints each with `ok` or `FAIL`:

- 5000 entities exist
- movement system updated every entity
- empty frame fits a 60 Hz budget

The first two prove that the numbers printed belong to the work described: every entity
is there and was moved exactly as often as frames were timed. The third is the only
check in this chapter about speed: an empty frame of Bevy must take less than a whole
60 Hz frame (16,667 µs). A console passes it with 297 µs; it would fail only if Bevy
itself became unusable there.

### Ideas to change

| Change | What happens |
|---|---|
| Add a third round: `for total in [1000u32, 5000, 20000] {` | A fourth line is printed, on a PC `20000 entities: … update 34 us/frame (1 ns per entity), heap 2638 KB`. Two checks fail, because they describe the old run: there are now 20,000 entities, and the first 5000 lived through more updates than the check allows for |
| Delete the line `app.add_systems(Update, movement);` | "movement system updated every entity" fails and the per-entity figure falls to 0: the frames were timed with no work in them. This is the mistake that check is there to catch |
| Give the entities another speed: `Velocity(1.0, 0.25)` | By reading `main`: the check expects 25.5 or 51.0 in every `Position`, which is 0.5 a frame for 51 or 102 frames. The last 4000 entities end at 12.75, and "movement system updated every entity" fails. The times do not change |
| Time 100 frames in each round, not 50: `frame_micros(&mut app, 100)` inside the loop | By reading `main`, the same check fails for the same reason: the entities saw more updates than it expects. A measuring program's checks are tied to what it measures; change both together |
| Make the budget check impossible: `empty < 1` | By reading `main` and the PC's output above (an empty frame took 1 to 2 µs in three runs here): the check fails whenever the frame took a whole microsecond. On a console, at 297 µs, it always fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 37 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

(That bullet is written by a tool that looks for the engine's own crate. The program
does use Bevy: the crates `bevy_app` and `bevy_ecs`, and nothing of `bevy_ps2`.)

### Console status

Passed on a real PlayStation 2; the figures above are from that run.
Files: `examples/ecs-bench/src/lib.rs`. See also
[What things cost](../performance.md#what-things-cost).

## The `stress` example

### What it shows

A 3D load test: a square grid of turning cubes or balls whose size you choose, and where
each frame's time went, on screen and once a second on the output. It is the program to
run on a console when you want to know what a scene of a certain size costs before you
build it.

![Six rows of six shaded balls, a line of counts above them and a line of times below](../images/examples/stress.png)
*`stress` with 36 balls, all in view: 2,880 triangles, all 36 meshes on the vector
unit.*

![The balls from close up, cut off at the picture's edges; the top line reads 36 balls, 1920 triangles, VU1 24, out of view 12](../images/measuring/stress-close.png)
*The fourth set-up, with the camera moved in: 12 of the 36 balls are wholly out of view
and skipped, and 1,920 triangles are left of 2,880.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc stress --run` |
| In a browser | `./x web stress --run` |
| On a console | `./x ps2 stress --release --run` |
| Its checks | `./x pc stress --test`, `./x web stress --test`, `./x ps2 stress --release --test` |

### Controls

| | Controller | Keyboard, in the PC's window and on the web |
|---|---|---|
| More or fewer meshes: 16, 36, 64, 100, 144, 196, 256 | D-pad up and down | Arrow keys up and down |
| Cubes or balls | ✕ | Space |
| Move the camera in, so that part of the grid leaves the view | △ | F |

In a test and on a console a script plays the first 200 frames: four set-ups of 50
frames each. In the PC's window and on the web page the program waits for you instead;
F1 (or "Play by itself" on the page) starts the script
([Keyboard and mouse](../input.md#keyboard-and-mouse-as-the-controller)).

### Reading the output

Once every 50 frames, one line (PC numbers; the counts are the same on a console, the
times are not):

```text
stress: meshes=36 triangles=1920 work_us=3429 systems_us=12 early_us=5 update_us=4 late_us=2 collect_us=0 cpu_us=0 cpu_meshes=0 cpu_near_mirrored_side=[0, 0, 0] vu1_queue_us=74 vu1_meshes=24 vu1_wait_us=1742 culled=12 draw_3d_us=3314 draw_2d_us=100
```

| Field | What it is |
|---|---|
| `meshes`, `triangles` | Meshes spawned, and triangles drawn in the frame |
| `work_us` | The whole frame's work. This is the number that must stay under 20,000 (PAL) or 16,667 (NTSC) |
| `systems_us` | Everything before drawing; `early_us` + `update_us` + `late_us` are its three parts: Bevy's bookkeeping, the game's own systems (here: turning every mesh), then transforms |
| `collect_us` | Listing what there is to draw |
| `cpu_us`, `cpu_meshes` | Time for, and number of, meshes cut on the main CPU because they cross the edge of the view; `cpu_near_mirrored_side` says why, for three reasons |
| `vu1_queue_us`, `vu1_meshes` | Time for handing meshes to the vector unit (VU1), and how many |
| `vu1_wait_us` | Waiting until the vector unit and the graphics chip have finished |
| `culled` | Meshes skipped because they are wholly out of view |
| `draw_3d_us`, `draw_2d_us` | All of 3D drawing, and all of 2D drawing (the two lines of text) |

They are the fields of `FrameStats` and its `profile`
([Frame counters](../debugging/counters-and-example.md#frame-counters) explains each and what to do when one
is large). The line above is the fourth set-up, with the camera moved in: of 36 balls,
24 went to the vector unit and 12 were skipped, and `triangles` fell from 2,880 to
1,920. On screen the top line has the counts and the bottom line the times in
milliseconds. The bottom line is wider than the screen, so its two ends are cut off, as
the pictures show (it begins `MS: WORK` and ends with the vector unit's wait): read the
times from the output.

**No console times for this program are recorded in the repository.** Run it there and
read the lines; times on a PC or in a browser are a far faster machine's.

### Its assets

None: the cube and the ball are made in code (`Mesh::cube`, `Mesh::sphere`).

### A tour of the source

One file, `examples/stress/src/lib.rs`.

**The `App`** registers a resource that says what is being drawn, one start-up system,
four systems that run in order every frame, and the checks:

From `examples/stress/src/lib.rs`, lines 84-95:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(16, 18, 28)))
        .insert_resource(Load {
            size: 0,
            balls: false,
            close: false,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (control, rebuild, turn, report).chain())
        .add_systems(First, checks)
        .run();
```

`Load` is the whole state of the program: which grid size, cubes or balls, camera far
or near. Everything else follows from it. `checks` is in `First`, the first schedule of
a frame, where it sees the frame before complete and its counts in `FrameStats`.

**`setup`** makes the two meshes once and keeps each with its triangle count, spawns a
camera 12.5 m from the grid and two empty lines of text.

**`control`** changes `Load`: from the script during the first 200 frames of a run that
plays by itself, from the controller otherwise. The script is the part that plays by
itself:

From `examples/stress/src/lib.rs`, lines 127-129:

```rust
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: 16 cubes, 64 cubes, 36 balls, and the 36 balls with the camera in.
        let wanted = match stats.frame / STAGE_FRAMES {
```

`bevy_ps2::self_play()` is true in a test and on a console, and false when a person
sits at the PC's window or the web page
([games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves)).

**`rebuild`** runs only when `Load` changed. It despawns the old grid, moves the camera
and spawns the new grid, each mesh with a colour and a speed that depend on its place:

From `examples/stress/src/lib.rs`, lines 202-214:

```rust
            let mut drawn = Mesh3d::new(mesh, color);
            drawn.smooth = load.balls;
            commands.spawn((
                Turning(0.5 + (number % 7) as f32 * 0.2),
                drawn,
                Transform::from_xyz(
                    column as f32 * spacing - GRID / 2.0,
                    row as f32 * spacing - GRID / 2.0,
                    0.0,
                )
                // Half the spacing wide: neighbours never touch, whatever way they are turned.
                .with_scale(Vec3::splat(spacing * 0.5)),
            ));
```

The grid is always 9 m wide, so more meshes means smaller meshes: the number of pixels
painted stays about the same and what grows is the work per mesh and per triangle.

**`turn`** is the game's own work each frame: every mesh rotates a little. It is what
`update_us` measures, and it makes every `Transform` change, so the engine has to work
out every mesh's place again in every frame.

**`report`** prints the line and writes the two texts, once every 50 frames, from
`stats.profile`.

**`checks`** notes the counts at the end of each of the four set-ups and compares them
with what was spawned:

From `examples/stress/src/lib.rs`, lines 327-332:

```rust
    let [small, large, balls, close] = *stages;
    let accounted = |stage: Stage| stage.vu1 + stage.cpu + stage.culled == stage.spawned;
    t.check(
        "16 cubes: every mesh and every triangle is counted",
        small.spawned == 16 && accounted(small) && small.triangles == 16 * cube,
    );
```

It ends with `t.report()`, not `t.finish()`: the verdict is printed and the program
goes on, so that the load is yours to change afterwards.

### What it checks

5 checks (`./x pc stress --test`); the program prints each with `ok` or `FAIL`:

- 16 cubes: every mesh and every triangle is counted
- 64 cubes likewise
- 36 balls likewise
- with all of the grid in view nothing is skipped or cut on the main CPU
- with the camera moved in, meshes outside the view are skipped

None is about time. They prove that the **counters can be trusted**, which is what a
measuring program must prove about itself:

- The first three: every mesh spawned is accounted for as exactly one of "on the vector
  unit", "cut on the CPU" or "skipped", and the triangle count is the meshes times the
  triangles of one (a cube has 12, a ball 80).
- The fourth: with everything in view, all meshes take the fast path. A mesh cut on the
  CPU there would mean the engine misjudges what is in view.
- The fifth: culling works and is counted. With the camera moved in, some meshes are
  skipped and fewer triangles are drawn.

### Ideas to change

| Change | What happens |
|---|---|
| Leave the camera where it is in the fourth set-up: `const NEAR_VIEW: f32 = 12.5;` | The fourth line reads like the third (`triangles=2880 vu1_meshes=36 culled=0`) and "with the camera moved in, meshes outside the view are skipped" fails: nothing left the view, so nothing was skipped |
| A finer ball: `Mesh::sphere(0.6, 12, 16)` in `setup` | `a cube has 12 triangles, a ball 352`; the third line counts `triangles=12672` and the fourth 8448. All 5 checks pass, because they work with whatever one ball has. On a PC `vu1_queue_us` rose from about 110 to 845: the cost of triangles shows where the triangles are handed over |
| Start nearer: `const FAR_VIEW: f32 = 9.0;` | The same four lines of counts and 5 passes: at 9 m the whole grid is still inside the view and no mesh reaches its edge. Only the picture is larger |
| A larger first grid: `SIDES` beginning `[5, 6, …` | By reading `checks`: the first set-up now spawns 25 cubes and its check asks for `small.spawned == 16`, so "16 cubes: every mesh and every triangle is counted" fails. The other four pass |
| One more size at the end: `const SIDES: [u32; 8] = [4, 6, 8, 10, 12, 14, 16, 20];` | By reading `control`: the script names sizes by their place in the list (0, 2 and 1), so the checks are untouched, and d-pad up now reaches 400 meshes |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 119 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 85 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 126 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 126; `GamepadButton` at line 159 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 127 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 185 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 202; `Camera3d` at line 108 |
| [Materials](../models/materials.md) | `.smooth` at `src/lib.rs` line 203 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 324 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 5 of 5 checks. What it printed there, in milliseconds
a frame:

| Scene | Triangles | Work | Of it: systems | 3D |
|---|---|---|---|---|
| 16 meshes | 192 | 2.45 | 1.44 | 0.49 |
| 64 meshes | 768 | 5.17 | 2.61 | 1.75 |
| 36 meshes | 2,880 | 4.91 | 1.93 | 2.17 |
| 36 meshes, 12 of them out of view | 1,920 | 4.31 | 1.94 | 1.56 |

 Files: `examples/stress/src/lib.rs`. See also [Measure
 first](../performance.md#measure-first).

## The `bigvram` example

### What it shows

More video memory than a PlayStation 2 has, on a PC and in a browser. Video memory is
the graphics chip's own memory, where the screen and every texture live; a PS2 has
4 MB of it. A PC or web build can be given more, to try a level before its textures
have been cut down. This program shows that the engine then really holds and draws
textures past 4 MB: with 8 MB it loads seventeen textures, over 4 MB of them; with a
PS2's 4 MB it loads three. Every texture is shown as a tile, the last 32-bit one also
on a ball, and each tile's colour is read back from the picture.

![Seventeen framed tiles in two rows, each its own colour, and a pink ball below](../images/examples/bigvram.png)
*`bigvram` as it is, with 8 MB: seventeen textures.*

![Three green framed tiles in a row under a line of text, and a green ball below](../images/measuring/bigvram-4mb.png)
*The same program started with a PS2's 4 MB (`vram_mb = 4`): three textures.*

It is an experiment, not a console, and not one that could exist: the chip's registers
can name exactly 4 MB
([More video memory than a PS2 has](../PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments)).

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bigvram --run` |
| In a browser | `./x web bigvram --run` |
| On a console | `./x ps2 bigvram --release --run` |
| Its checks | `./x pc bigvram --test`, `./x web bigvram --test`, `./x ps2 bigvram --release --test` |

To run it as a PS2 would, on a PC: `PS2_VRAM_MB=4 ./x pc bigvram --test`; in a browser,
add `?vram=4` to the page's address.

### Reading the output

With 8 MB, on a PC:

```text
bigvram
Video memory set to 8 MB (a PS2 has 4): what fits now may not fit on the console
mode: 8 MB of video memory, more than a PS2's 4: NOT a console (4976 KB free for textures)
17 textures loaded, 4161 KB of them; 815 KB free
most RAM in use at once: 1397 KB
ball: 0x8741dc, its texture: 0x8741dc
ran with 8 MB of video memory: an experiment, not a console
framebuffer crc32 = 0x9a70bcce
```

The second line is the engine's, printed by any game started with more than 4 MB. The
`mode` line says which of its two cases the program is in and how much video memory
is free for textures once the screen and depth buffers have taken theirs. Sixteen
32-bit textures of 256 by 256 pixels are 256 KB each, and the seventeenth is stored
with a palette (64 KB and 1 KB of palette): 4,161 KB. `most RAM in use at once` shows
that none of this came out of the game's ordinary memory. This is not a count of time,
so the PC's numbers are as good as any: they are what the web prints too.

With a PS2's 4 MB the same program prints, in place of the second to fourth line:

```text
mode: a PS2's 4 MB of video memory (1520 KB free for textures)
3 textures loaded, 577 KB of them; 943 KB free
```

and ends with `framebuffer crc32 = 0xdd0c3428`. The two checksums belong to two
different pictures; each is the same on a PC and the web
(`console-todo/vram.md` expects the 4 MB one on a console as well).

### Controls

None: it loads, draws, checks at frame 10 and goes on showing the picture.

### Its assets

None: every texture is made in code, a plain colour with a darker frame (`picture`).
The one setting that is not code is in `examples/bigvram/Cargo.toml`:

```toml
[package.metadata.ps2]
vram_mb = 8
```

`./x pc` and `./x web` start the game with it; `./x ps2` ignores it and says so
([A game's own sizes](../PLATFORMS.md#a-games-own-sizes)).

### A tour of the source

One file, `examples/bigvram/src/lib.rs`. The `App` has `Ps2Plugin`, one start-up system
(`setup`) and the checks in `First`; nothing runs per frame.

**`setup` asks how much there is**, and from that decides which case this run is:

From `examples/bigvram/src/lib.rs`, lines 95-99:

```rust
    let total = display.video_memory_kb();
    let free_before = display.free_texture_kb();
    // Which mode this run is in. More than a PS2's memory but not enough for the seventeen
    // textures (5 to 7 MB) is neither: say so and load the few.
    let count = if total >= 2 * PS2_KB { MANY } else { FEW };
```

`Display` is the engine's resource for the screen and video memory.
`video_memory_kb()` is the size in force, `free_texture_kb()` what is left for
textures.

**Then it loads the textures**, the last one by another route:

From `examples/bigvram/src/lib.rs`, lines 112-126:

```rust
    let mut textures: Vec<TextureId> = Vec::new();
    for index in 0..count {
        let pixels = picture(index);
        textures.push(if index + 1 == count {
            // The last one as a palette texture (it has two colours): its palette is the
            // very last thing in video memory.
            display.load_image(&ps2_image::Image {
                width: SIDE,
                height: SIDE,
                pixels,
            })
        } else {
            display.load_texture(SIDE, SIDE, &pixels)
        });
    }
```

`load_texture` stores 32-bit pixels as they are. `load_image` looks at the picture
first and, when it has at most 256 colours, stores it with a palette, a quarter of the
size. The last texture goes that way on purpose: its palette is then the very last
thing in video memory, the place most likely to be wrong if addresses past 4 MB were
mishandled.

**Then it shows them**: a `Sprite` per texture in rows of nine, a ball wrapped in the
last 32-bit texture (2D and 3D reach a texture by different paths in the engine, so
both are tried), and a line of text.

**`checks`**, at frame 10, compares the memory count with the sizes, then reads the
picture back and looks at two pixels of every tile:

From `examples/bigvram/src/lib.rs`, lines 211-219:

```rust
    // Every tile shows its own texture: the colour in the middle, the darker frame at the
    // edge. A texture stored over another, or read from the wrong place, fails here.
    let shown = |index: usize| {
        let (x, y) = place(index);
        let (r, g, b) = colour(index);
        let edge = (TILE / 2.0) as i32 - 2;
        at(x as i32, y as i32) == rgb((r, g, b))
            && at(x as i32 - edge, y as i32) == rgb((r / 2, g / 2, b / 2))
    };
```

Every texture has its own colour, so a tile that shows another texture's pixels cannot
pass.

### What it checks

9 checks in a run on a PC (`./x pc bigvram --test`); the program prints each with `ok` or
`FAIL`:

- free video memory went down by the textures' size
- the textures alone are more than a PS2's video memory
- video memory is not taken from the game's RAM
- all tiles and the ball are drawn
- the first texture shows its colour
- every texture shows its own colour
- the last texture (a palette one, last in video memory) shows its colour
- a 3D mesh shows the last 32-bit texture
- background between the tiles

The source has 10 `.check(` calls: the second check is one of two, by the case the run
is in. With a PS2's 4 MB it reads "the small set of textures fits in what a PS2 has
free" instead. What they prove:

- The first three are **the accounting**: the free count falls by exactly the textures'
  size; in the 8 MB case that size alone is more than a console's whole video memory;
  and the most ordinary memory ever in use stays under 3 MB, so video memory is a
  space of its own.
- "all tiles and the ball are drawn" is from the frame's counters: as many sprites as
  textures, and more than 50 triangles.
- The four about colours are **the addresses**: each texture is read from where it was
  stored, also the last one and its palette at the very end, also by the 3D path.
- "background between the tiles": nothing is drawn where nothing should be.

### Ideas to change

| Change | What happens |
|---|---|
| In `Cargo.toml`, `vram_mb = 4` (or run with `PS2_VRAM_MB=4`) | The other case, in the second picture above: `mode: a PS2's 4 MB of video memory (1520 KB free for textures)`, 3 textures, 9 checks pass with "the small set of textures fits in what a PS2 has free" in second place. The checksum is `0xdd0c3428`, another picture's |
| Ask for more than fits: `const MANY: usize = 21;` | The program stops while loading, with the reason: `out of video memory: 256x256 texture needs 256 KB, 112 KB free in one piece of the 8 MB asked for (a PS2 has 4 MB)`. No check runs and the test reports no result. Video memory that is full is an error at once, not a wrong picture later |
| Wrap the ball in the first texture: `textured(textures[0])` | `ball: 0x3ce628, its texture: 0x8741dc` and "a 3D mesh shows the last 32-bit texture" fails. The ball is drawn correctly, in the first texture's green; the check knows which texture it should have been |
| Make the tiles touch: `const TILE: f32 = 64.0;` | "background between the tiles" fails, the other 8 pass: the tiles are as wide as their spacing and the pixel the check reads between two of them is now a tile's frame |
| Load the last texture like the others: `display.load_texture(…)` for every index | By reading `checks`: the expected size is written out as sixteen times 256 KB and 65 for the last one. The last texture now takes 256 KB too, so "free video memory went down by the textures' size" fails. Everything still loads (4,352 KB of the 4,976 that were free) and every colour check passes |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 136; `TextureId` at line 112 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 154 |
| [More memory than a PS2 has](../PLATFORMS.md#more-memory-than-a-ps2-has) | `.video_memory_kb` at `src/lib.rs` line 95 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 58 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 168 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 147; `Camera3d` at line 142 |
| [Materials](../models/materials.md) | `.textured` at `src/lib.rs` line 149 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 172 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text),
  [`TextureId`](../reference.md#textureid). Crates under them: `ps2-rt`, `ps2-gs`,
  `ps2-image`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 27 December 2026: 9 of 9 checks. There it is always the 4 MB case,
whatever the `Cargo.toml` says. Files: `examples/bigvram/src/lib.rs`,
`examples/bigvram/Cargo.toml`. See also [More video memory than a PS2
has](../PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments).
