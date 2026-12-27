# Debugging a running game

Tools for looking into a game while it runs: lines, shapes and labels drawn over the
picture; every collider and the level's collision shown at the press of a button; an
overlay that says where the frame's time went; a camera to fly round the level with;
and a clock that can be stopped, stepped one frame at a time and slowed down.
`examples/debugs` uses all of it and is the place to copy from:

```sh
./x pc debugs --run     # or: ./x web debugs --run, ./x ps2 debugs --release --run
```

None of it is in a game that does not ask for it: the code is compiled only with the
`debug` feature of `bevy_ps2`, and does something only where `DebugPlugin` is added.

**Not run on a console yet.** Everything on this page passes its checks on a PC and in
a browser (`examples/debugs`, 41 checks, and unit tests) and compiles for the console.
What it costs there has not been measured; the costs below are counts of what is sent
to the graphics chip, and times on a PC, which say little about a console.

| Want | Use | Cost |
|---|---|---|
| A line, a box, a ball, a label where something is | [`DebugDraw`](reference.md#debugdraw) | two small triangles a line; nothing when nothing is drawn |
| To see colliders, triggers and level collision | `DebugDraw::colliders`, `DebugDraw::level` | 12 lines a box, 48 a ball, 3 a collision triangle |
| Where the frame's time goes, on screen | [`DebugOverlay`](reference.md#debugoverlay) | hidden: nothing. Shown: about 30 rectangles and 250 characters |
| To look round a level | [`FlyCamera`](reference.md#flycamera) | one extra camera entity while it flies |
| To stop the game and go on frame by frame | [`DebugTime`](reference.md#debugtime) | nothing |

## 1. Add the plugin

Two lines. In the game's `Cargo.toml`, switch the feature on:

```toml
bevy_ps2 = { workspace = true, features = ["debug"] }
```

and add the plugin beside `Ps2Plugin`:

```rust
use bevy_ps2::{DebugPlugin, Ps2Plugin};

App::new().add_plugins((Ps2Plugin, DebugPlugin))
```

Nothing shows yet. With a controller in port 1 (or the keys that stand in for one, see
[Input](input.md)) these combinations now work; all of them hold SELECT:

| Hold | And press | Does |
|---|---|---|
| SELECT + L1 | R1 | shows and hides the overlay |
| SELECT + L1 | □ | shows and hides colliders and level collision |
| SELECT + L2 | R2 | takes the fly camera, and hands back |
| SELECT | START | stops and starts the game's clock |
| SELECT | d-pad right | one frame, with the clock stopped |
| SELECT | d-pad down | slow motion, and back |

A combination fires in the frame its last button goes down while the others are held.
**The game sees these buttons too**: nothing is taken away from it, so a game whose
START pauses will also pause on SELECT + START. If one of them clashes with your game,
change it in the [`DebugKeys`](reference.md#debugkeys) resource (an empty set switches
a combination off):

```rust
fn setup(mut keys: ResMut<DebugKeys>) {
    keys.pause = &[GamepadButton::Select, GamepadButton::North];
    keys.slow = &[];            // no slow motion from the controller
    keys.port = Port::TWO;      // or: debug from the second controller
}
```

## 2. Draw things

`DebugDraw` is a resource. Ask it for what you want to see, every frame, from any
system; it is drawn after the scene and forgotten. There is nothing to spawn and
nothing to clean up.

```rust
use bevy_ps2::{Color, DebugDraw};

fn show_guards(mut debug: ResMut<DebugDraw>, guards: Query<(&Transform, &Guard)>) {
    for (at, guard) in &guards {
        let eyes = at.translation + Vec3::Y * 1.6;
        debug.sphere(at.translation, guard.hearing, Color(255, 200, 0));   // how far it hears
        debug.ray(eyes, at.rotation * Vec3::NEG_Z * 5.0, Color(255, 0, 0)); // where it looks
        debug.label_args(eyes + Vec3::Y * 0.5, Color(255, 255, 255),
                         format_args!("{:?} {}", guard.state, guard.health));
    }
}
```

| Method | Draws |
|---|---|
| `line(a, b, colour)` | a line between two points of the world |
| `ray(from, direction, colour)` | a line as long as `direction`, with a dot at its far end |
| `point(at, colour)` | a dot, three pixels across at any distance |
| `cross(at, size, colour)` | three short lines along the axes |
| `aabb(low, high, colour)`, `cuboid(centre, half, colour)` | the twelve edges of a box along the world's axes |
| `circle(centre, across, up, radius, colour)` | a circle in the plane of two directions |
| `sphere(centre, radius, colour)` | a ball: three circles |
| `grid(centre, size, step, colour)` | a level square of lines, to judge distances by |
| `label(at, "TEXT", colour)`, `label_args(at, colour, format_args!(..))` | text over a point, in the built-in font (capitals, digits, punctuation; 32 characters) |
| `line_2d(a, b, colour)`, `rect_2d(centre, size, colour)`, `label_2d(at, "TEXT", colour)` | the same in the 2D world, in pixels: the frame round a sprite |

Positions are in the 3D world and seen through the camera in use (through
[`View`](reference.md#view), so a line sits exactly on what it marks); the `_2d` ones
are in the coordinates of a `Quad` and scroll with the `Camera2d`. A 2D game can use
the `_2d` methods without a 3D camera.

**Over everything, or hidden by what is nearer.** By default lines are drawn over the
whole picture, so that a collider inside a wall or an enemy behind a door can be seen.
Set `debug.depth_test = true` and lines in the 3D world are hidden by nearer things,
as meshes are. (They count as a little nearer than they are, so that a line lying on a
floor is not half sunk into it; far from the camera, where the depth buffer is coarse,
a line just behind a thin wall can therefore still show.) Labels and 2D lines are
always on top.

**A fixed amount of room.** There is room for 2048 lines and 64 labels a frame, set
aside once, and nothing is allocated while the game runs. What does not fit is left
out, and `debug.dropped()` says how many were. Change the room once, at the start:
`debug.set_capacity(8192, 128)` (a line takes 32 bytes).

**Colliders and level collision.** Two flags, or SELECT + L1 + □ for both:

```rust
debug.colliders = true;   // every Collider: boxes and balls; triggers in another colour
debug.level = true;       // the triangles of every level's Collision
```

A box is drawn as the overlap pass sees it: along the world's axes, around the turned
and scaled shape. Of a level with more than 300 collision triangles only those over
the squares of ground round the camera are drawn (4 m squares, nine of them), so that
a large level does not use up the room. The colours are `collider_color`,
`trigger_color` and `level_color`.

**Lines are thin quads.** The graphics chip can draw lines itself, but the software
model of it that the PC and the web use has no line rasteriser, and this project
models nothing of the chip that has not been measured on a console. So each line is
two flat triangles, one pixel wide, which every platform already draws alike. It costs
ten register writes a line where a chip line would cost four.

## 3. The overlay

SELECT + L1 + R1, or `overlay.shown = true` on the
[`DebugOverlay`](reference.md#debugoverlay) resource. It is a panel in the top left
corner, inside the [safe area](ui.md) of the TV:

```text
WORK     ████████████│      12.3      the whole frame's work, against the budget line
EARLY    █           │       0.3
UPDATE   ████        │       4.1
LATE     █           │       0.8
COLLECT  █           │       0.2
CPU 3D   ██          │       1.9
VU SEND  █           │       0.6
VU WAIT  ███         │       3.2
DRAW 2D  █           │       1.2
TRIANGLES 4210
MESH VU 31 CPU 2 OUT 12
HEAP 6204K PEAK 7110K
VIDEO MEMORY FREE 412K
ENTITIES 148 KINDS 71
DEBUG DRAWING 0 US
```

Each bar is a time in milliseconds from [`FrameStats`](reference.md#framestats). The
white line is the time a frame may take: **20 ms** on a PAL console, **16.7 ms** on an
NTSC one. A bar that reaches the line fills a frame by itself; the track goes on a
quarter past it, and `WORK` turns red when the frame took too long.

| Bar | From | It is long when |
|---|---|---|
| `WORK` | `work_micros` (of the frame before) | the sum of all the others, and what must stay left of the line |
| `EARLY` | `profile.early_micros` | rarely: the clock, the controller, Bevy's bookkeeping |
| `UPDATE` | `profile.update_micros` | your own systems are expensive |
| `LATE` | `profile.late_micros` | many animated objects, deep trees of parents, large boned meshes |
| `COLLECT` | `profile.collect_micros` | very many meshes |
| `CPU 3D` | `profile.cpu_micros` | meshes at the edge of the view are being cut on the main CPU |
| `VU SEND` | `profile.vu1_queue_micros` | many meshes: each has a fixed hand-off |
| `VU WAIT` | `profile.vu1_wait_micros` | many triangles or much overdraw |
| `DRAW 2D` | `draw_2d_micros` | many sprites, tiles or characters of text |

What to do about each is in [Performance](performance.md#measure-first). The lines
under the bars: triangles handed to the graphics hardware; meshes drawn by the vector
unit, cut on the CPU, and skipped as out of view; memory the game has allocated now
and at most (`ps2_rt::heap`); video memory free for textures; entities (not counting
the ones Bevy keeps its resources on) and how many different make-ups of entity there
are; and what the debug drawing itself cost in the frame before, in microseconds.

**On a PC the bars are nearly empty**: a PC is far faster, and its times say nothing
about a console. The counts are the same on every platform.

Move it with an [`Anchor`](reference.md#anchor): `overlay.anchor = Anchor::BOTTOM_RIGHT`.
A game with `UiPlugin` has a `SafeArea` resource, which the overlay respects; without
one it keeps the default 32 and 24 pixels from the edges.

**What it costs.** Hidden: one look at a flag a frame, nothing sent to the graphics
chip. Shown: 20 filled rectangles and about 250 characters (one small sprite each),
and its numbers put together without allocating. On a PC that took 0.3 to 0.5 ms; **on a console it has not been measured**. The overlay says what it cost itself
(`DEBUG DRAWING`), and its own time is part of the next frame's `WORK`. It is drawn
straight to the screen, with no entities of its own, so it changes none of the counts
it shows. [`DebugOverlay::readout`](reference.md#overlayreadout) has the numbers for
code that wants them.

## 4. The fly camera

SELECT + L2 + R2, or `fly.active = true` on the
[`FlyCamera`](reference.md#flycamera) resource. It starts from where the picture is
being drawn and takes over:

| | |
|---|---|
| Left stick | forward and back the way it looks, and sideways |
| Right stick | look around |
| L1 / R1 | down / up |
| R2 (held) | four times as fast |

Press the combination again and the picture is the game's own once more. The game's
cameras are never touched: the fly camera is a camera of its own with the highest
[`CameraPriority`](reference.md#camerapriority), removed when it hands back.

**The game stands still while it flies.** The sticks that fly the camera would walk
the player too, so the game's clock is paused for as long as the camera flies (see the
next step for what exactly stops). To let the game run on underneath, set
`fly.freeze = false`; the game then sees the sticks as well. Speeds are `fly.speed`
(6 m/s), `fly.boost` (×4) and `fly.turn_speed`; `fly.invert` is for those who fly
planes. In a game without a 3D camera it does nothing.

Together with the collider view it answers most "why can I not walk there" questions:
fly to the place, SELECT + L1 + □, look.

## 5. Pause, single frames, slow motion

SELECT + START stops the game's clock; SELECT + d-pad right lets it run for exactly
one frame; SELECT + d-pad down runs it at a quarter of its speed. From code, on the
[`DebugTime`](reference.md#debugtime) resource:

```rust
fn freeze_on_hit(mut clock: ResMut<DebugTime>, mut hits: MessageReader<OverlapStarted>) {
    if hits.read().next().is_some() {
        clock.pause();          // look at the frame it happened in
    }
}
// clock.step(1): one frame more.   clock.set_speed(0.1): a tenth of the speed.
// clock.resume(): on with the game.
```

This is Bevy's own `Time<Virtual>`, worked for you: a pause is `Time<Virtual>::pause`,
slow motion is `set_relative_speed`, and a step unpauses it for one frame, which then
moves the game on by that frame's time (1/50 or 1/60 s). So:

- **What stops** is everything that reads `Time`: your systems that move things by
  `time.delta_secs()`, fixed steps (`FixedUpdate` does not run), and the engine's own
  tweens, delays, cooldowns, animations, sprite animations and cameras.
- **What goes on** is everything that reads `Time<Real>`: the menus, fades and text
  boxes of [`UiPlugin`](ui.md), and the fly camera. A pause menu still works in a
  stopped game, and is not slowed by slow motion.
- **Systems still run** every frame, with a `delta_secs()` of zero, and still see the
  buttons. Something that moves a fixed amount per frame, or counts frames instead of
  time, does not stop; that is one more reason to move things by time.
- **Sound** is not stopped or slowed.

If the game has paused or slowed `Time<Virtual>` itself, that is respected: slow motion
multiplies the game's own speed, a step does not unpause a game that paused itself,
and when every debug control is off again the clock is put back as the game had it.
(A game that changes its own pause *while* a debug control is on finds the old state
restored afterwards.)

## 6. Keep it out of a release

The tools are for the builds you debug with. Two things keep them out of the game you
ship, and the first is enough:

1. **Do not switch the feature on.** Without `features = ["debug"]` none of the code
   is compiled: `DebugPlugin` and its types do not exist. `examples/quads`, which does
   not ask for it, is the same size to the byte with and without this module in the
   engine.
2. **Make it a feature of your game**, so that one flag decides, and guard what uses
   it:

```toml
# The game's Cargo.toml
[features]
debug = ["bevy_ps2/debug"]
```

```rust
let mut app = App::new();
app.add_plugins(Ps2Plugin);
#[cfg(feature = "debug")]
app.add_plugins(bevy_ps2::DebugPlugin).add_systems(Update, show_guards);
```

`examples/debugs` is set up this way (with the feature on by default, since the
example is about it): `cargo build -p debugs --no-default-features` builds the same
level with no debugging in it.

With the feature on but nothing drawn and the overlay hidden, a frame costs five
systems that return at once, and the picture is the game's own, pixel for pixel
(`examples/debugs` compares checksums).

## What there is not

- **Time per system.** Bevy's diagnostics are not in the part of Bevy that runs here
  (`no_std`), and a list of times per system would mean wrapping every system. The
  bars show the frame's phases; to time one system, wrap its body in
  `ps2_rt::time::measure` and print or label the result.
- **A console on screen, a property editor, picking with a pointer.** Draw a label
  with the value instead; `View::screen_to_ray` picks.
- **Lines of any width, or boxes turned with their entity**: draw the twelve edges
  with `line` if you need one.

## The features of this chapter, one by one

### Debugging tools

#### What it is

Tools for looking into a game while it runs: lines, shapes and labels drawn over the
picture; every collider and the level's collision shown at the press of a button; an
overlay that says where the frame's time went; a camera to fly round the level with; and
a clock that can be stopped, stepped one frame at a time and slowed down.

#### Turn it on

Two steps. Switch on the `debug` cargo feature of `bevy_ps2`, and add
[`DebugPlugin`](reference.md#debugplugin) beside `Ps2Plugin`. Without the feature none
of the code is compiled: a game that does not ask has none of it.

#### Smallest example

```toml
bevy_ps2 = { workspace = true, features = ["debug"] }
```

```rust
use bevy_ps2::{Color, DebugDraw, DebugPlugin, Ps2Plugin};

App::new().add_plugins((Ps2Plugin, DebugPlugin))

fn show(mut debug: ResMut<DebugDraw>, players: Query<&Transform, With<Player>>) {
    for at in &players {
        debug.label(at.translation + Vec3::Y * 2.2, "PLAYER", Color(255, 255, 255));
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| [`DebugDraw`](reference.md#debugdraw) | room for 2048 lines and 64 labels a frame | `line`, `ray`, `cuboid`, `sphere`, `capsule`, `grid`, `label` and more, asked for every frame |
| `DebugDraw::colliders`, `level` | off; SELECT + L1 + □ | Every `Collider`, and the triangles of the level's collision |
| `DebugDraw::depth_test` | `false` | `true`: lines are hidden by nearer things |
| [`DebugOverlay`](reference.md#debugoverlay)`::shown` | `false`; SELECT + L1 + R1 | The panel of frame time bars and counts |
| [`FlyCamera`](reference.md#flycamera)`::active` | `false`; SELECT + L2 + R2 | A camera of its own; 6 metres a second, four times that with R2 |
| [`DebugTime`](reference.md#debugtime) | SELECT + START, d-pad right, d-pad down | Pause, one frame, slow motion at a quarter speed |
| [`DebugKeys`](reference.md#debugkeys) | port 1 | The button combinations; an empty set switches one off |

#### Blender properties

None: this is set in code.

#### Example program

- [`debugs`](#the-debugs-example): every tool on a small level, worked by a recording.
- [`sweeps`](collision/sweeps.md#the-sweeps-example), [`ledges`](climbing.md#the-ledges-example),
  [`targets`](aim.md#the-targets-example): draw what their queries found with `DebugDraw`.

#### Used in

Every example in which `DebugPlugin`, `DebugDraw`, `DebugOverlay`, `OverlayReadout`,
`FlyCamera`, `DebugTime` or `DebugKeys` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`debugs`](#the-debugs-example) | `DebugPlugin` at `examples/debugs/src/script.rs` line 143; `DebugDraw` at line 156; `DebugOverlay` at line 243; `FlyCamera` at line 139; `DebugTime` at line 175 |  |
| [`ledges`](climbing.md#the-ledges-example) | `DebugPlugin` at `examples/ledges/src/lib.rs` line 176; `DebugDraw` at line 505 |  |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `DebugPlugin` at `examples/sweeps/src/lib.rs` line 164; `DebugDraw` at line 370 |  |
| [`targets`](aim.md#the-targets-example) | `DebugPlugin` at `examples/targets/src/lib.rs` line 199; `DebugDraw` at line 593 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. What it costs there has
  not been measured.
- With the feature on but nothing drawn and the overlay hidden, a frame costs five
  systems that return at once, and the picture is the game's own, pixel for pixel.
- A line is two flat triangles, one pixel wide. What does not fit the room is left out,
  and `dropped()` says how many.
- The game sees the debug buttons too: SELECT + START also pauses a game whose START does.
- No time per system, no property editor, no picking with a pointer.

#### Guide and reference

- Guide: [Debugging a running game](#1-add-the-plugin),
  [keep it out of a release](#6-keep-it-out-of-a-release)
- Reference: [`DebugPlugin`](reference.md#debugplugin),
  [`DebugDraw`](reference.md#debugdraw), [`DebugOverlay`](reference.md#debugoverlay),
  [`OverlayReadout`](reference.md#overlayreadout), [`FlyCamera`](reference.md#flycamera),
  [`DebugTime`](reference.md#debugtime), [`DebugKeys`](reference.md#debugkeys)
- Related features: [Frame counters](#frame-counters), [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers),
  [Pause](ui.md#pause)

### Frame counters

#### What it is

[`FrameStats`](reference.md#framestats) is a resource the engine fills in every frame
with counts and timings of the frame before: how long the work took, how many triangles,
sprites and particles were drawn, and, in its [`Profile`](reference.md#profile), where
the time went. It is what on-screen meters and checks read.

#### Turn it on

Nothing to do: the plugin inserts `FrameStats`. Ask for it with `Res<FrameStats>`. To sum
the counters over a whole run, build with the `frame-log` cargo feature.

#### Smallest example

```rust
fn meter(stats: Res<FrameStats>) {
    if stats.frame % 50 == 0 {
        println!("work {} us of {} us; {:?}", stats.work_micros, stats.period_micros, stats.profile);
    }
}
```

```sh
PS2_FRAME_LOG=100..700 ./x ps2 rally --release --features=bevy_ps2/frame-log
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `frame` | | Frames presented so far |
| `work_micros` | | Microseconds of work in the last frame. Must stay under 20,000 (PAL) or 16,667 (NTSC) |
| `period_micros` | | Microseconds between the last two frames |
| `quads`, `sprites`, `texts`, `tiles`, `billboards`, `particles`, `triangles` | | How many of each were drawn |
| `draw_3d_micros`, `draw_2d_micros` | | The part of the work spent drawing |
| `profile` | | The phases of the frame: early, update, late, collecting, the vector unit |
| cargo feature `frame-log` | off | Sums every counter over a range of frames and prints one block |
| `PS2_FRAME_LOG=FROM..TO` | `100..700` | The range, read when the game is built |

#### Blender properties

None: this is set in code.

#### Example program

- [`stress`](measuring.md#the-stress-example): grids of 16 to 256 turning meshes with the profile
  on screen and on the output.
- [`quads`](first-programs.md#the-quads-example): prints a frame's work and period with its checks.
- [`debugs`](#the-debugs-example): the same numbers as bars, in the debug overlay.

#### Used in

Every example in which `FrameStats` or `Profile` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `FrameStats` at `examples/aim/src/lib.rs` line 294 |  |
| [`aim-targets`](aim.md#the-aim-targets-example) | `FrameStats` at `examples/aim-targets/src/lib.rs` line 258 |  |
| [`assets`](assets.md#the-assets-example) | `FrameStats` at `examples/assets/src/lib.rs` line 95 |  |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `FrameStats` at `examples/auto-lod/src/lib.rs` line 146 |  |
| [`beep`](audio.md#the-beep-example) | `FrameStats` at `examples/beep/src/lib.rs` line 72 |  |
| [`bigvram`](measuring.md#the-bigvram-example) | `FrameStats` at `examples/bigvram/src/lib.rs` line 168 |  |
| [`bricks`](examples/bricks.md) | `FrameStats` at `examples/bricks/src/lib.rs` line 235 |  |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `FrameStats` at `examples/bumps/src/lib.rs` line 368 |  |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `FrameStats` at `examples/cameras/src/lib.rs` line 306 |  |
| [`climb`](climbing/climb.md#the-climb-example) | `FrameStats` at `examples/climb/src/lib.rs` line 341 |  |
| [`cubes`](models.md#the-cubes-example) | `FrameStats` at `examples/cubes/src/lib.rs` line 90 |  |
| [`debugs`](#the-debugs-example) | `FrameStats` at `examples/debugs/src/lib.rs` line 184 |  |
| [`display`](display.md#the-display-example) | `FrameStats` at `examples/display/src/lib.rs` line 241 |  |
| [`dusk`](lighting/examples.md#the-dusk-example) | `FrameStats` at `examples/dusk/src/lib.rs` line 184 |  |
| [`echoes`](audio.md#the-echoes-example) | `FrameStats` at `examples/echoes/src/lib.rs` line 178 |  |
| [`embers`](particles/examples.md#the-embers-example) | `FrameStats` at `examples/embers/src/lib.rs` line 374 |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `FrameStats` at `examples/extras/src/lib.rs` line 409 |  |
| [`feet`](ik.md#the-feet-example) | `FrameStats` at `examples/feet/src/lib.rs` line 244 |  |
| [`fog`](effects/fog.md#the-fog-example) | `FrameStats` at `examples/fog/src/lib.rs` line 259 |  |
| [`forage`](examples/forage.md) | `FrameStats` at `examples/forage/src/lib.rs` line 302 |  |
| [`fullcolour`](2d/pictures.md#the-fullcolour-example) | `FrameStats` at `examples/fullcolour/src/lib.rs` line 170 |  |
| [`gallery`](examples/gallery.md) | `FrameStats` at `examples/gallery/src/lib.rs` line 166 |  |
| [`gleamway`](examples/gleamway.md) | `FrameStats` at `examples/gleamway/src/demo.rs` line 533 |  |
| [`grabs`](climbing.md#the-grabs-example) | `FrameStats` at `examples/grabs/src/lib.rs` line 278 |  |
| [`hopper`](examples/hopper.md) | `FrameStats` at `examples/hopper/src/lib.rs` line 206 |  |
| [`jukebox`](audio.md#the-jukebox-example) | `FrameStats` at `examples/jukebox/src/lib.rs` line 181 |  |
| [`lantern`](lighting/examples.md#the-lantern-example) | `FrameStats` at `examples/lantern/src/lib.rs` line 412 |  |
| [`launches`](assets.md#the-launches-example) | `FrameStats` at `examples/launches/src/lib.rs` line 150 |  |
| [`layers`](animation/layers.md#the-layers-example) | `FrameStats` at `examples/layers/src/lib.rs` line 197 |  |
| [`ledges`](climbing.md#the-ledges-example) | `FrameStats` at `examples/ledges/src/lib.rs` line 314 |  |
| [`levels`](levels/example.md#the-levels-example) | `FrameStats` at `examples/levels/src/lib.rs` line 464 |  |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `FrameStats` at `examples/lod-props/src/lib.rs` line 312 |  |
| [`menu`](ui.md#the-menu-example) | `FrameStats` at `examples/menu/src/lib.rs` line 381 |  |
| [`mist`](effects/fog.md#the-mist-example) | `FrameStats` at `examples/mist/src/lib.rs` line 277 |  |
| [`mixes`](effects/blend-modes.md#the-mixes-example) | `FrameStats` at `examples/mixes/src/lib.rs` line 319 |  |
| [`models`](models/materials.md#the-models-example) | `FrameStats` at `examples/models/src/lib.rs` line 117 |  |
| [`motor`](characters/intent.md#the-motor-example) | `FrameStats` at `examples/motor/src/lib.rs` line 398 |  |
| [`music`](audio.md#the-music-example) | `FrameStats` at `examples/music/src/lib.rs` line 69 |  |
| [`pictures`](2d/pictures.md#the-pictures-example) | `FrameStats` at `examples/pictures/src/lib.rs` line 117 |  |
| [`puppet`](animation/bones.md#the-puppet-example) | `FrameStats` at `examples/puppet/src/lib.rs` line 132 |  |
| [`quads`](first-programs.md#the-quads-example) | `FrameStats` at `examples/quads/src/lib.rs` line 125 |  |
| [`rally`](examples/rally.md) | `FrameStats` at `examples/rally/src/lib.rs` line 531 |  |
| [`saves`](saves.md#the-saves-example) | `FrameStats` at `examples/saves/src/lib.rs` line 37 |  |
| [`scene`](examples/scene.md) | `FrameStats` at `examples/scene/src/lib.rs` line 246 |  |
| [`screens`](ui.md#the-screens-example) | `FrameStats` at `examples/screens/src/lib.rs` line 816 |  |
| [`sparks`](particles/examples.md#the-sparks-example) | `FrameStats` at `examples/sparks/src/lib.rs` line 120 |  |
| [`sprites`](2d/pictures.md#the-sprites-example) | `FrameStats` at `examples/sprites/src/lib.rs` line 162 |  |
| [`stress`](measuring.md#the-stress-example) | `FrameStats` at `examples/stress/src/lib.rs` line 126 |  |
| [`surfaces`](effects.md#the-surfaces-example) | `FrameStats` at `examples/surfaces/src/lib.rs` line 351 |  |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `FrameStats` at `examples/sweeps/src/lib.rs` line 281 |  |
| [`targets`](aim.md#the-targets-example) | `FrameStats` at `examples/targets/src/lib.rs` line 347 |  |
| [`tiles`](examples/tiles.md) | `FrameStats` at `examples/tiles/src/lib.rs` line 580 |  |
| [`tweens`](time.md#the-tweens-example) | `FrameStats` at `examples/tweens/src/lib.rs` line 309 |  |
| [`walker`](characters.md#the-walker-example) | `FrameStats` at `examples/walker/src/lib.rs` line 323 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2**; the measurements in the README and
  the changelog were read from these counters.
- The times are **only meaningful on the PS2**. A PC is far faster, and its times say
  nothing about a console. The counts are the same on every platform.
- The numbers are of the previous frame.
- There is no time per system: wrap a system's body in `ps2_rt::time::measure` for that.
- Without the `frame-log` feature none of the log is in the program.

#### Guide and reference

- Guide: [Performance: Measure first](performance.md#measure-first),
  [measuring a whole run](performance.md#measuring-a-whole-run)
- Reference: [`FrameStats`](reference.md#framestats), [`Profile`](reference.md#profile)
- Related features: [Debugging tools](#debugging-tools),
  [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere)

## The examples of this chapter

### The `debugs` example

#### What it shows

The debugging tools: lines, boxes, balls, a grid and labels drawn over a level, colliders
and triggers shown, the frame time overlay, a camera to fly round with, pause, single
frames and slow motion.

#### Picture

![The example debugs on screen](images/examples/debugs.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc debugs --run` |
| In a browser | `./x web debugs --run` |
| On a console | `./x ps2 debugs --release --run` |
| Its checks | `./x pc debugs --test`, `./x web debugs --test`, `./x ps2 debugs --release --test` |

#### Controls

SELECT + L1 + R1: the overlay. SELECT + L1 + Square: colliders. SELECT + L2 + R2: the fly
camera (left stick moves, right stick looks, L1 and R1 down and up, R2 faster). SELECT +
START: pause. SELECT + d-pad right: one frame. SELECT + d-pad down: slow motion. In a test
and on a console a recording plays the first seconds.

#### What it checks

41 checks in a run on a PC (`./x pc debugs --test`); the program prints each with `ok` or
`FAIL`:

- an idle debugger draws nothing
- a line is on the pixels between its ends
- a box has its edges
- a ball is three circles
- a cross and a dot are where they were put
- a grid has a line every step, and a ray ends in a dot
- a label is written over its point
- 2D lines are on the pixels they name
- by default a line shows through what is in front of it
- everything asked for was drawn, and nothing left out
- what was drawn is gone the frame after
- with the depth test a line behind a wall is hidden
- and lines in the open and on the ground still show
- more lines than there is room for: the rest is left out and counted
- colliders are shown: a box and a ball
- a trigger is shown in another colour
- the level's collision is shown: the wall's triangles
- with nothing asked for the picture is the level's own
- two buttons of the three do not open the overlay
- SELECT + L1 + R1 opens the overlay, inside the safe area
- it has a bar for each part of the frame, and the budget line
- the bars stand for the times in FrameStats
- its counts are the engine's: triangles, meshes, memory, entities
- and they are written out
- the same buttons close it, and the picture is the level's own again
- SELECT + L2 + R2: the fly camera takes over from where the picture was
- while it flies the game's clock is stopped
- the left stick flies it the way it looks
- the right stick turns it
- R1 lifts it, and R2 makes it faster
- the game underneath did not move, and its camera was left alone
- the same buttons hand back: the fly camera is gone and the game goes on
- SELECT + START stops the game's clock, and the real one goes on
- three presses of SELECT + right are exactly three frames
- a step of five frames from code is exactly five
- SELECT + START lets the clock run again
- in slow motion the game's clock runs at a quarter of the real one
- and at its own speed again afterwards
- SELECT + down is slow motion too
- and SELECT + down again ends it
- after all that the picture is the level's own

The source has 4 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 131 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 94 |
| [Several cameras and glides between them](camera/more-cameras.md#several-cameras-and-glides-between-them) | `CameraPriority` at `src/script.rs` line 248 |
| [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/script.rs` line 268; `View` at line 241 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 142 |
| [Rays](collision.md#rays) | `.ray` at `src/script.rs` line 163 |
| [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 148 |
| [Debugging tools](#debugging-tools) | `DebugPlugin` at `src/script.rs` line 143; `DebugDraw` at line 156; `DebugOverlay` at line 243; `FlyCamera` at line 139; `DebugTime` at line 175 |
| [Frame counters](#frame-counters) | `FrameStats` at `src/lib.rs` line 184 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock` at `src/lib.rs` line 86 |
| [The controller](input.md#the-controller) | `GamepadButton` at `src/script.rs` line 88 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/script.rs` line 214 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/script.rs` line 92; `self_play` at `src/lib.rs` line 185 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 138; `Camera3d` at line 163 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 190 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`CameraPriority`](reference.md#camerapriority),
  [`ClearColor`](reference.md#clearcolor), [`Collider`](reference.md#collider),
  [`Collision`](reference.md#collision), [`Color`](reference.md#color),
  [`Controllers`](reference.md#controllers), [`DebugDraw`](reference.md#debugdraw),
  [`DebugOverlay`](reference.md#debugoverlay),
  [`DebugPlugin`](reference.md#debugplugin), [`DebugTime`](reference.md#debugtime),
  [`Display`](reference.md#display), [`FlyCamera`](reference.md#flycamera),
  [`FrameStats`](reference.md#framestats), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Port`](reference.md#port), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Recording`](reference.md#recording), [`Scenes`](reference.md#scenes),
  [`View`](reference.md#view). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/debugs/src/lib.rs`, and `script.rs` beside it: the recording and the checks.

#### See also

- Guide: [Debugging a running game](debugging.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
