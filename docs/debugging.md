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
