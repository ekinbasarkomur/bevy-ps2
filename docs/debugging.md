# Debugging a running game

A game that misbehaves is hard to understand from the outside. "Why can I not walk
there?" has an answer you can see, if only the invisible wall were drawn. "Why is it
slow?" has an answer in numbers, if only they were on the screen. This chapter is about
the tools that show them: lines, shapes and labels drawn over the picture; every
collider and the level's collision shown at the press of a button; a panel that says
where the frame's time went; a camera to fly round the level with; a clock that can be
stopped, stepped one frame at a time and slowed down; and the counters all of it reads.

![A level with a red line, a green box round a crate, a blue ball of three circles, a grey grid on the ground and the label HELLO 42 in the sky](images/debugging/shapes.png)
*`examples/debugs` in the frames in which its script draws one of every shape over the
level.*

`examples/debugs` uses all of it and is the place to copy from:

```sh
./x pc debugs --run     # or: ./x web debugs --run, ./x ps2 debugs --release --run
```

None of the tools is in a game that does not ask for them: their code is compiled only
with the `debug` feature of `bevy_ps2`, and does something only where `DebugPlugin` is
added. The counters are different: [`FrameStats`](reference.md#framestats) is in every
game that has `Ps2Plugin`.

**The tools are not run on a console yet.** They pass their checks on a PC and in a
browser (`examples/debugs`, 41 checks, and unit tests) and compile for the console.
What they cost there has not been measured; the costs in this chapter are counts of
what is sent to the graphics chip, and times on a PC, which say little about a console.
The frame counters are run on a real PlayStation 2.

| Want | Use | Cost |
|---|---|---|
| A line, a box, a ball, a label where something is | [`DebugDraw`](reference.md#debugdraw) | two small triangles a line; nothing when nothing is drawn |
| To see colliders, triggers and level collision | `DebugDraw::colliders`, `DebugDraw::level` | 12 lines a box, 48 a ball, 3 a collision triangle |
| Where the frame's time goes, on screen | [`DebugOverlay`](reference.md#debugoverlay) | hidden: nothing. Shown: 20 rectangles and about 250 characters |
| To look round a level | [`FlyCamera`](reference.md#flycamera) | one extra camera entity while it flies |
| To stop the game and go on frame by frame | [`DebugTime`](reference.md#debugtime) | nothing |
| The numbers themselves, in code | [`FrameStats`](reference.md#framestats) | nothing: the engine fills them in anyway |

## In this chapter

- [Debugging tools](#debugging-tools), in six steps:
  [add the plugin](#1-add-the-plugin), [draw things](#2-draw-things),
  [the overlay](#3-the-overlay), [the fly camera](#4-the-fly-camera),
  [pause, single frames and slow motion](#5-pause-single-frames-slow-motion) and
  [keeping it all out of a release](#6-keep-it-out-of-a-release).
- [Frame counters](debugging/counters-and-example.md#frame-counters): `FrameStats`, the numbers behind the overlay, for
  your own meters and checks.
- [The `debugs` example](debugging/counters-and-example.md#the-debugs-example): every tool on a small level, worked by a
  recording.
- [Related chapters](#related-chapters).

## Debugging tools

**Why:** the things that go wrong in a game are mostly things you cannot see: a
collider a little too large, a trigger in the wrong place, a ray that points the wrong
way, a frame that takes too long. These tools make them visible while the game runs,
on the machine it runs on, and cost nothing in the game you ship.

### 1. Add the plugin

Two steps. In the game's `Cargo.toml`, switch the feature on:

```toml
bevy_ps2 = { workspace = true, features = ["debug"] }
```

and add [`DebugPlugin`](reference.md#debugplugin) beside `Ps2Plugin`. This is how
`examples/ledges` does it, with a system of its own that draws:

From `examples/ledges/src/lib.rs`, lines 174-178:

```rust
#[cfg(feature = "debug")]
{
    app.add_plugins(bevy_ps2::DebugPlugin)
        .add_systems(Update, draw.after(run));
}
```

The `#[cfg(feature = "debug")]` line is explained in
[step 6](#6-keep-it-out-of-a-release); without it the two lines inside work the same.

Nothing shows yet. With a controller in port 1 (or the keys that stand in for one, see
[Keyboard and mouse](input.md#keyboard-and-mouse)) these combinations now work. All of
them hold SELECT:

| Hold | And press | PC keys | Does |
|---|---|---|---|
| SELECT + L1 | R1 | Tab + Q, then E | shows and hides the overlay |
| SELECT + L1 | □ | Tab + Q, then C | shows and hides colliders and level collision |
| SELECT + L2 | R2 | Tab + right mouse button, then the left one | takes the fly camera, and hands back |
| SELECT | START | Tab, then Enter | stops and starts the game's clock |
| SELECT | d-pad right | Tab, then → | one frame, with the clock stopped |
| SELECT | d-pad down | Tab, then ↓ | slow motion, and back |

A combination fires in the frame its last button goes down while the others are held
(`fires` in `crates/bevy_ps2/src/debug/mod.rs`). Holding it on does not fire it again.

**The game sees these buttons too.** Nothing is taken away from it, so a game whose
START pauses will also pause on SELECT + START. If a combination clashes with your
game, change it in the [`DebugKeys`](reference.md#debugkeys) resource, in a start-up
system that takes `ResMut<DebugKeys>`. Each field (`overlay`, `colliders`, `fly`,
`pause`, `step`, `slow`) is a set of buttons, so
`keys.pause = &[GamepadButton::Select, GamepadButton::North]` moves the pause to
SELECT + △, and an empty set (`keys.slow = &[]`) switches a combination off.
`keys.port = Port::TWO` reads them from the second controller, and `keys.slow_speed`
is how slow slow motion is. No example changes `DebugKeys`; two rows of
[Try changing](#try-changing) do it in a copy of `debugs`.

### 2. Draw things

[`DebugDraw`](reference.md#debugdraw) is a resource. Ask it for what you want to see,
every frame, from any system; it is drawn after the scene and forgotten. There is
nothing to spawn and nothing to clean up. This is the whole of what `debugs` draws in
the picture at the top of the chapter:

From `examples/debugs/src/script.rs`, lines 155-169:

```rust
/// Draws one of everything.
fn shapes(debug: &mut DebugDraw) {
    debug.grid(GRID, 8.0, 2.0, GREY);
    debug.line(LINE.0, LINE.1, RED);
    debug.cuboid(CRATE, CRATE_HALF, GREEN);
    debug.sphere(BALL, BALL_RADIUS, BLUE);
    debug.cross(CROSS, 1.0, MAGENTA);
    debug.point(DOT, YELLOW);
    debug.ray(RAY.0, RAY.1, ORANGE);
    debug.label_args(LABEL, WHITE, format_args!("HELLO {}", 42));
    debug.line(HIDDEN.0, HIDDEN.1, PINK);
    debug.line(ON_GROUND.0, ON_GROUND.1, VIOLET);
    debug.line_2d(FLAT.0, FLAT.1, CYAN);
    debug.rect_2d(FRAME.0, FRAME.1, CYAN);
}
```

Every call takes places in the world (`Vec3`, in metres) and a
[`Color`](reference.md#color). `debug` here is the `ResMut<DebugDraw>` of the system
that calls `shapes`. The pink line is behind the wall and shows through it; the last
two calls are in 2D, in pixels.

A game draws what its own code worked out. `examples/ledges` draws the grab points near
its character in yellow, and in white the move that ✕ would start:

From `examples/ledges/src/lib.rs`, lines 502-528:

```rust
fn draw(
    level: Res<Level>,
    story: Res<Story>,
    mut debug: ResMut<bevy_ps2::DebugDraw>,
    runners: Query<&Transform, With<Runner>>,
) {
    for at in &runners {
        debug.ledges(
            &level.ledges,
            at.translation + Vec3::Y,
            4.0,
            Color(255, 220, 60),
        );
    }
    let white = Color(255, 255, 255);
    match story.offer {
        Some(LedgeMove::Vault(vault)) => {
            debug.cross(vault.top, 0.25, white);
            debug.cross(vault.over_to, 0.25, white);
        }
        Some(LedgeMove::Grab(grab)) => {
            debug.cross(grab.hands, 0.25, white);
            debug.ray(grab.hands, grab.normal * 0.5, white);
        }
        None => {}
    }
}
```

The system runs in `Update`, after the system that decides (`draw.after(run)` in step
1), so that what is drawn is this frame's answer and not the last one's.

| Method | Draws |
|---|---|
| `line(a, b, colour)` | a line between two points of the world |
| `ray(from, direction, colour)` | a line as long as `direction`, with a dot at its far end |
| `point(at, colour)` | a dot, three pixels across at any distance |
| `cross(at, size, colour)` | three short lines along the axes |
| `aabb(low, high, colour)`, `cuboid(centre, half, colour)` | the twelve edges of a box along the world's axes |
| `circle(centre, across, up, radius, colour)` | a circle of 16 lines in the plane of two directions |
| `sphere(centre, radius, colour)` | a ball: three circles |
| `capsule(centre, radius, half_height, colour)`, `capsule_between(a, b, radius, colour)` | an upright capsule, or one between two points: two balls and four lines |
| `grid(centre, size, step, colour)` | a level square of lines, to judge distances by |
| `label(at, "TEXT", colour)`, `label_args(at, colour, format_args!(..))` | text centred over a point, in the built-in font; at most 32 characters |
| `line_2d(a, b, colour)`, `rect_2d(centre, size, colour)`, `label_2d(at, "TEXT", colour)` | the same in the 2D world, in pixels: the frame round a sprite |
| `collision_near(collision, centre, reach, colour)` | the level's collision triangles within `reach` metres of a point |
| `ledges(ledges, centre, reach, colour)` | the [grab points](climbing.md) near a point |
| `sweep_hit(hit, radius, half_height, colour)`, `first_hit(from, to, hit, colour)` | where a [sweep](collision/sweeps.md) or a [shot](aim.md) stopped: the shape or the line, a cross on the point, a short line along the normal |

Positions are in the 3D world and seen through the camera in use (through
[`View`](reference.md#view), so a line sits exactly on what it marks). The `_2d` ones
are in the coordinates of a `Quad` and scroll with the `Camera2d`. A 2D game can use
the `_2d` methods without a 3D camera. The built-in font has capitals, digits and
punctuation; small letters are drawn as capitals, and anything else as `?`.

**Over everything, or hidden by what is nearer.** By default lines are drawn over the
whole picture, so that a collider inside a wall or an enemy behind a door can be seen.
Set `debug.depth_test = true` and lines in the 3D world are hidden by nearer things,
as meshes are. (They count as a little nearer than they are, so that a line lying on a
floor is not half sunk into it; far from the camera, where the depth buffer is coarse,
a line just behind a thin wall can therefore still show.) Labels and 2D lines are
always on top.

![The same shapes; the pink line behind the wall is gone, and the grid stops where the wall and the crate stand on it](images/debugging/depth-test.png)
*The same shapes with `debug.depth_test = true`: the pink line behind the wall is
hidden, and so are the grid under the crate and the far edges of the green box. Compare
with the picture at the top.*

**A fixed amount of room.** There is room for 2048 lines and 64 labels a frame, set
aside once, and nothing is allocated while the game runs. What does not fit is left
out, and `debug.dropped()` says how many were. `debugs` asks for 3000 lines in one
frame to show it, and prints `flood: drawn (2048, 0), left out 952`. Change the room
once, at the start: `debug.set_capacity(8192, 128)` (a line takes 32 bytes, a label
52). `debug.drawn()` is what the last frame drew: the lines and labels that were in
view.

**Colliders and level collision.** Two flags, or SELECT + L1 + □ for both. `debugs`
sets them for one frame of its script:

From `examples/debugs/src/script.rs`, lines 211-211:

```rust
(debug.colliders, debug.level) = (frame == SOLIDS, frame == SOLIDS);
```

`colliders` draws every [`Collider`](reference.md#collider): boxes and balls, triggers
in another colour. `level` draws the triangles of every level's
[`Collision`](reference.md#collision).

![Green outlines round the crate and a ball, a yellow box behind them, and blue triangles over the ground and the wall](images/debugging/colliders.png)
*Both flags on in `debugs`: the crate's box and the unseen ball in green, the trigger
in yellow, the level's collision in blue, each face cut into two triangles.*

A box is drawn as the overlap pass sees it: along the world's axes, around the turned
and scaled shape. Of a level with more than 300 collision triangles only those over
the squares of ground round the camera are drawn (nine squares of the collision's own
grid: 4 m each unless the converter chose another size for the level; `outlines` in
`crates/bevy_ps2/src/debug/mod.rs`), so that a large level does not use up the room.
The colours are `collider_color` (green), `trigger_color` (yellow) and `level_color`
(blue).

**Lines are thin quads.** The graphics chip can draw lines itself, but the software
model of it that the PC and the web use has no line rasteriser, and this project
models nothing of the chip that has not been measured on a console. So each line is
two flat triangles, one pixel wide, which every platform already draws alike. It costs
ten register writes a line where a chip line would cost four.

### 3. The overlay

SELECT + L1 + R1, or `overlay.shown = true` on the
[`DebugOverlay`](reference.md#debugoverlay) resource. It is a panel in the top left
corner, inside the [safe area](ui.md) of the TV:

![A dark panel with nine named bars, a white line down them, and six lines of counts under them](images/debugging/overlay.png)
*The overlay in `debugs`: the top left quarter of the screen at full size. This run was
in a browser, whose times are not a console's: only the counts under the bars mean
something here.*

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

Each bar is a time in milliseconds from [`FrameStats`](debugging/counters-and-example.md#frame-counters). The white line
is the time a frame may take: **20 ms** on a PAL console, **16.7 ms** on an NTSC one. A
bar that reaches the line fills a frame by itself; the track goes on a quarter past it,
and a bar turns red when its time is over the budget, which for `WORK` means the frame
took too long.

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

![The whole screen of debugs with the overlay's panel in the bottom right corner](images/debugging/overlay-bottom-right.png)
*`overlay.anchor = Anchor::BOTTOM_RIGHT` in `debugs`: the whole screen, at half size.*

[`DebugOverlay::readout`](reference.md#overlayreadout) has the numbers the panel last
showed, for code that wants them; `debugs` checks the panel against it.

### 4. The fly camera

SELECT + L2 + R2, or `fly.active = true` on the
[`FlyCamera`](reference.md#flycamera) resource. It starts from where the picture is
being drawn and takes over:

| Controller | PC keys | Does |
|---|---|---|
| Left stick | W A S D | forward and back the way it looks, and sideways |
| Right stick | the mouse | look around |
| L1 / R1 | Q / E | down / up |
| R2 (held) | left mouse button | four times as fast |

Press the combination again and the picture is the game's own once more. The game's
cameras are never touched: the fly camera is a camera of its own with the highest
[`CameraPriority`](reference.md#camerapriority), removed when it hands back.

![The level from another place: the wall at the left edge of the picture and the far edge of the ground, with blue lines over both](images/debugging/fly-camera.png)
*`debugs` a second into its flight, with the collider view switched on for the picture:
the recording has flown the camera forward and turned it to the right, so the wall is
now at the left. The blue lines are the level's collision.*

**The game stands still while it flies.** The sticks that fly the camera would walk
the player too, so the game's clock is paused for as long as the camera flies (see the
next step for what exactly stops). To let the game run on underneath, set
`fly.freeze = false`; the game then sees the sticks as well. Speeds are `fly.speed`
(6 m/s), `fly.boost` (×4) and `fly.turn_speed` (2 radians a second); `fly.invert` is
for those who fly planes, and `fly.boost_button` is R2 unless changed. The camera
cannot look quite straight up or down. In a game without a 3D camera it does nothing.

Together with the collider view it answers most "why can I not walk there" questions:
fly to the place, SELECT + L1 + □, look.

### 5. Pause, single frames, slow motion

SELECT + START stops the game's clock; SELECT + d-pad right lets it run for exactly
one frame; SELECT + d-pad down runs it at a quarter of its speed. From code it is the
[`DebugTime`](reference.md#debugtime) resource. `debugs` asks it for a step of five
frames and for slow motion, from its script (`clock` is a `ResMut<DebugTime>`):

From `examples/debugs/src/script.rs`, lines 216-224:

```rust
if frame == STEP_API {
    clock.step(5);
}
if frame == SLOW {
    clock.set_speed(SLOW_SPEED);
}
if frame == SLOW_END {
    clock.set_speed(1.0);
}
```

`clock.pause()` stops the clock from the next frame on, `clock.resume()` lets it run,
`clock.toggle()` does whichever applies, `clock.step(n)` lets a stopped clock run for
`n` frames more (and stops a running one after them), and `clock.set_speed(0.1)` is a
tenth of the speed. A typical use: call `clock.pause()` in the system that notices a
hit, and look at the frame it happened in.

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

### 6. Keep it out of a release

The tools are for the builds you debug with. Two things keep them out of the game you
ship, and the first is enough:

1. **Do not switch the feature on.** Without `features = ["debug"]` none of the code
   is compiled: `DebugPlugin` and its types do not exist. `examples/quads`, which does
   not ask for it, is the same size to the byte with and without this module in the
   engine.
2. **Make it a feature of your game**, so that one flag decides, and guard what uses
   it. In the game's `Cargo.toml`:

```toml
[features]
debug = ["bevy_ps2/debug"]
```

and in its code `#[cfg(feature = "debug")]` in front of everything that names a debug
type, as in the lines of `examples/ledges` in [step 1](#1-add-the-plugin), and in
front of the drawing system itself (`fn draw` there has the same line above it).

`examples/debugs`, `ledges`, `sweeps` and `targets` are set up this way, with the
feature on by default, since they are about it: their `Cargo.toml` says
`default = ["debug"]`. `cargo build -p debugs --no-default-features` builds the same
level with no debugging in it.

With the feature on but nothing drawn and the overlay hidden, a frame costs five
systems that return at once, and the picture is the game's own, pixel for pixel:
`debugs` built without the feature prints the same checksum of its picture as `debugs`
built with it prints before anything is drawn (the last row of
[Try changing](#try-changing)).

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `DebugDraw::enabled` | `true` | `false`: nothing is drawn, and what is asked for is forgotten at once |
| `DebugDraw::colliders`, `level` | off; SELECT + L1 + □ | Every `Collider`, and the triangles of the level's collision |
| `DebugDraw::depth_test` | `false` | `true`: lines are hidden by nearer things |
| `DebugDraw::set_capacity(lines, labels)` | 2048 and 64 | The room for a frame's lines and labels |
| `collider_color`, `trigger_color`, `level_color` | green (80, 255, 80), yellow (255, 220, 0), blue (90, 160, 255) | The colours of the collider view |
| [`DebugOverlay`](reference.md#debugoverlay)`::shown` | `false`; SELECT + L1 + R1 | The panel of frame time bars and counts |
| `DebugOverlay::anchor` | `Anchor::TOP_LEFT` | Where the panel is, inside the safe area |
| [`FlyCamera`](reference.md#flycamera)`::active` | `false`; SELECT + L2 + R2 | A camera of its own |
| `FlyCamera::speed`, `boost`, `turn_speed` | 6 m/s, ×4, 2 radians a second | How fast it flies and turns |
| `FlyCamera::freeze` | `true` | The game's clock is paused while it flies |
| `FlyCamera::invert`, `boost_button` | `false`, R2 | Stick up looks down; the button that makes it faster |
| [`DebugTime`](reference.md#debugtime) | running, speed 1; SELECT + START, d-pad right, d-pad down | Pause, one frame, slow motion |
| [`DebugKeys`](reference.md#debugkeys) | port 1, the combinations above | The button combinations; an empty set switches one off |
| `DebugKeys::slow_speed` | `0.25` | The speed SELECT + d-pad down switches to |

There are no Blender properties: all of this is set in code.

### Try changing

All of these are in `examples/debugs`; the file is `src/script.rs` unless the row says
otherwise. Its script runs in a test, and in the window after F1; the checks are what
`./x pc debugs --test` prints. Put the example back with `git checkout examples/debugs`.

Three rows change a resource the script does not touch. For those, add the parameter
named in the row to the system `direct` (after `mut controllers: ResMut<Controllers>,`)
and the line as the first line of its body.

| Change | What you see | What the checks report |
|---|---|---|
| `debug.depth_test = true;` to `false` | In the frame of the depth test the shapes are drawn over everything, as they were the first time: the pink line shows through the wall | "with the depth test a line behind a wall is hidden" fails; the other 40 pass |
| The label's text `"HELLO {}"` to `"HELLO {} THIS LABEL IS FAR TOO LONG TO FIT"` | The label is cut after its 32nd character: `HELLO 42 THIS LABEL IS FAR TOO L` (`Writer` in `crates/bevy_ps2/src/debug/draw.rs`) | all 41 checks still pass: the label is still drawn over its point |
| In `src/lib.rs`, delete `.as_trigger()` | In the collider view the box at the back is green like the other colliders, not yellow | "a trigger is shown in another colour" fails; the other 40 pass |
| Parameter `mut keys: ResMut<bevy_ps2::DebugKeys>`, line `keys.pause = &[];` | SELECT + START does nothing. The first SELECT + d-pad right still stops the clock, after its one frame, and nothing starts it again | 6 checks fail: "SELECT + START stops the game's clock, and the real one goes on", the two about steps, "SELECT + START lets the clock run again" and the two about slow motion from code |
| The same parameter, line `keys.slow_speed = 0.5;` | SELECT + d-pad down runs the game at half speed instead of a quarter | "SELECT + down is slow motion too" fails (it expects 0.25); the other 40 pass |
| Parameter `mut fly: ResMut<FlyCamera>`, line `fly.freeze = false;` | The game runs on while the camera flies: after the script the yellow cross is further along and its seconds are higher | 3 checks fail: "while it flies the game's clock is stopped", "the game underneath did not move, and its camera was left alone" and "the same buttons hand back: the fly camera is gone and the game goes on" |
| Parameter `mut panel: ResMut<DebugOverlay>`, line `panel.anchor = bevy_ps2::Anchor::BOTTOM_RIGHT;` | The overlay opens in the bottom right corner (the picture under [The overlay](#3-the-overlay)) | "SELECT + L1 + R1 opens the overlay, inside the safe area" fails: it looks for the panel 32 pixels from the left. The other 40 pass |
| In `Cargo.toml`, `default = ["debug"]` to `default = []` | The same level with no tools in the program: no combination does anything | 1 check, "the level was drawn", passes. It prints `the level without the debugging tools: crc32 = 0xeb09d4d6`, the checksum the full build prints for `the level before anything is drawn over it` |

### Common mistakes

- **`DebugDraw` cannot be found, or `DebugPlugin` does not exist**: the `debug` feature
  of `bevy_ps2` is off. See [step 1](#1-add-the-plugin).
- **A line shows for one frame and is gone**: that is how it works. Ask for it every
  frame for as long as you want to see it.
- **A line is a frame behind what it marks**: the system that draws runs before the
  system that moves the thing. Order them (`draw.after(run)`).
- **Lines are missing when many are drawn**: there is room for 2048 a frame. Look at
  `debug.dropped()`, and raise the room once with `set_capacity`.
- **A label is missing**: a label is drawn only if all of it is on the screen and its
  point is in front of the camera; text after the 32nd character is left out.
- **The combinations do nothing**: there is no controller in the port `DebugKeys` reads
  (port 1), or, in the PC's window and on the web page, the game does not have the
  keyboard yet: click it once. The mouse buttons for L2 and R2 need the same click.
- **SELECT + START also opens the game's own pause menu**: the game sees the buttons
  too. Move the combination in `DebugKeys`.
- **The game does not stop when paused**: something moves a fixed amount per frame, or
  counts frames. Only what reads `Time` stops.
- **The fly camera does nothing**: the game has no `Camera3d`. It is for 3D games.
- **The bars of the overlay are empty**: on a PC and the web they nearly are. Only a
  console's times mean anything.

### Used in

Every example in which `DebugPlugin`, `DebugDraw`, `DebugOverlay`, `OverlayReadout`,
`FlyCamera`, `DebugTime` or `DebugKeys` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `DebugPlugin` at `examples/blast/src/lib.rs` line 221 | The shapes of its hits, drawn while debugging is on |
| [`debugs`](debugging/counters-and-example.md#the-debugs-example) | `DebugPlugin` at `examples/debugs/src/script.rs` line 143; `DebugDraw` at line 156; `DebugOverlay` at line 243; `FlyCamera` at line 139; `DebugTime` at line 175 | Draws one of every shape, shows colliders, opens the overlay, flies the camera and stops, steps and slows the clock, from a script and a recording |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `DebugPlugin` at `examples/hitboxes/src/lib.rs` line 144 | The hit areas, drawn while debugging is on |
| [`ledges`](climbing.md#the-ledges-example) | `DebugPlugin` at `examples/ledges/src/lib.rs` line 176; `DebugDraw` at line 505 | Draws the grab points near the character, and a cross where a vault or a grab would put the hands |
| [`occluders`](occluders.md#the-occluders-example) | `DebugPlugin` at `examples/occluders/src/lib.rs` line 307; `DebugDraw` at line 575 | Lines from what is hidden to the block that hides it |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `DebugPlugin` at `examples/projectiles/src/lib.rs` line 152 | The shapes of its hits, drawn while debugging is on |
| [`reactions`](hits/reactions.md#the-reactions-example) | `DebugPlugin` at `examples/reactions/src/lib.rs` line 206 | The hit area of its blade, drawn while debugging is on |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `DebugPlugin` at `examples/sweeps/src/lib.rs` line 164; `DebugDraw` at line 370 | Draws the level's triangles near its ball and capsule, the capsule, and where each sweep stopped |
| [`targets`](aim.md#the-targets-example) | `DebugPlugin` at `examples/targets/src/lib.rs` line 199; `DebugDraw` at line 593 | Draws each shot's line as far as its hit, and the blade's capsule |

Try it in `sweeps`: run `./x pc sweeps --run`, hold Tab and Q and press E for the
overlay, then Tab and Q and C for every collider. The example's own lines are there
from the start, because its `draw` system asks for them every frame.

### What it costs

- Console status: **built for the console, not run on one yet**. What it costs there has
  not been measured.
- With the feature off, nothing: none of the code is in the program.
- With the feature on but nothing drawn and the overlay hidden: five systems that
  return at once, and nothing sent to the graphics chip.
- A line is two flat triangles, one pixel wide: ten register writes. A box is 12 lines,
  a ball 48, a collision triangle 3. The room for lines is set aside once: 32 bytes a
  line and 52 a label, so about 67 KB at the default size.
- The overlay, shown: 20 filled rectangles and about 250 characters (one small sprite
  each), and its numbers put together without allocating. On a PC that took 0.3 to
  0.5 ms; **on a console it has not been measured**. The overlay says what it cost
  itself (`DEBUG DRAWING`), and its own time is part of the next frame's `WORK`. It is
  drawn straight to the screen, with no entities of its own, so it changes none of the
  counts it shows.
- The fly camera is one more camera entity while it flies. The clock costs nothing.

### What there is not

- **Time per system.** Bevy's diagnostics are not in the part of Bevy that runs here
  (`no_std`), and a list of times per system would mean wrapping every system. The
  bars show the frame's phases; to time one system, wrap its body in
  `ps2_rt::time::measure` and print or label the result.
- **A console on screen, a property editor, picking with a pointer.** Draw a label
  with the value instead; `View::screen_to_ray` picks.
- **Lines of any width, or boxes turned with their entity**: draw the twelve edges
  with `line` if you need one.

## Related chapters

- [Performance](performance.md#measure-first): what each bar of the overlay means for
  your game, and what to do when one is long.
- [Testing a game](testing.md): checks at a fixed frame, which begin with
  `FrameStats::frame`, and reading the picture back.
- [Measuring programs](measuring.md): `stress` and the other examples that exist to be
  measured on a console.
- [Collision and movement](collision.md) and
  [Colliders and triggers](collision/colliders-and-triggers.md): what the collider view
  shows.
- [Camera](camera.md): the game's own cameras, which the fly camera leaves alone.
- [Menus and screens](ui.md): the safe area the overlay keeps to, and a
  [pause](ui/screens.md#pause) of the game's own.
- [Troubleshooting](troubleshooting.md): what to do when a game stops with a message.
- [Reference](reference.md): [`DebugPlugin`](reference.md#debugplugin),
  [`DebugDraw`](reference.md#debugdraw), [`DebugOverlay`](reference.md#debugoverlay),
  [`OverlayReadout`](reference.md#overlayreadout), [`FlyCamera`](reference.md#flycamera),
  [`DebugTime`](reference.md#debugtime), [`DebugKeys`](reference.md#debugkeys),
  [`FrameStats`](reference.md#framestats), [`Profile`](reference.md#profile).
