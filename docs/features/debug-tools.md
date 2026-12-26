# Debugging tools

Category: [Features](README.md) › Platform and tools

## What it is

Tools for looking into a game while it runs: lines, shapes and labels drawn over the
picture; every collider and the level's collision shown at the press of a button; an
overlay that says where the frame's time went; a camera to fly round the level with; and
a clock that can be stopped, stepped one frame at a time and slowed down.

## Turn it on

Two steps. Switch on the `debug` cargo feature of `bevy_ps2`, and add
[`DebugPlugin`](../reference.md#debugplugin) beside `Ps2Plugin`. Without the feature none
of the code is compiled: a game that does not ask has none of it.

## Smallest example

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

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| [`DebugDraw`](../reference.md#debugdraw) | room for 2048 lines and 64 labels a frame | `line`, `ray`, `cuboid`, `sphere`, `capsule`, `grid`, `label` and more, asked for every frame |
| `DebugDraw::colliders`, `level` | off; SELECT + L1 + □ | Every `Collider`, and the triangles of the level's collision |
| `DebugDraw::depth_test` | `false` | `true`: lines are hidden by nearer things |
| [`DebugOverlay`](../reference.md#debugoverlay)`::shown` | `false`; SELECT + L1 + R1 | The panel of frame time bars and counts |
| [`FlyCamera`](../reference.md#flycamera)`::active` | `false`; SELECT + L2 + R2 | A camera of its own; 6 metres a second, four times that with R2 |
| [`DebugTime`](../reference.md#debugtime) | SELECT + START, d-pad right, d-pad down | Pause, one frame, slow motion at a quarter speed |
| [`DebugKeys`](../reference.md#debugkeys) | port 1 | The button combinations; an empty set switches one off |

## Blender properties

None: this is set in code.

## Example program

- [`debugs`](../examples/debugs.md): every tool on a small level, worked by a recording.
- [`sweeps`](../examples/sweeps.md), [`ledges`](../examples/ledges.md),
  [`targets`](../examples/targets.md): draw what their queries found with `DebugDraw`.

## Used in

Every example in which `DebugPlugin`, `DebugDraw`, `DebugOverlay`, `OverlayReadout`,
`FlyCamera`, `DebugTime` or `DebugKeys` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`debugs`](../examples/debugs.md) | `DebugPlugin` at `examples/debugs/src/script.rs` line 143; `DebugDraw` at line 156; `DebugOverlay` at line 243; `FlyCamera` at line 139; `DebugTime` at line 175 |  |
| [`ledges`](../examples/ledges.md) | `DebugPlugin` at `examples/ledges/src/lib.rs` line 176; `DebugDraw` at line 505 |  |
| [`sweeps`](../examples/sweeps.md) | `DebugPlugin` at `examples/sweeps/src/lib.rs` line 164; `DebugDraw` at line 370 |  |
| [`targets`](../examples/targets.md) | `DebugPlugin` at `examples/targets/src/lib.rs` line 199; `DebugDraw` at line 593 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. What it costs there has
  not been measured.
- With the feature on but nothing drawn and the overlay hidden, a frame costs five
  systems that return at once, and the picture is the game's own, pixel for pixel.
- A line is two flat triangles, one pixel wide. What does not fit the room is left out,
  and `dropped()` says how many.
- The game sees the debug buttons too: SELECT + START also pauses a game whose START does.
- No time per system, no property editor, no picking with a pointer.

## Guide and reference

- Guide: [Debugging a running game](../debugging.md#1-add-the-plugin),
  [keep it out of a release](../debugging.md#6-keep-it-out-of-a-release)
- Reference: [`DebugPlugin`](../reference.md#debugplugin),
  [`DebugDraw`](../reference.md#debugdraw), [`DebugOverlay`](../reference.md#debugoverlay),
  [`OverlayReadout`](../reference.md#overlayreadout), [`FlyCamera`](../reference.md#flycamera),
  [`DebugTime`](../reference.md#debugtime), [`DebugKeys`](../reference.md#debugkeys)
- Related features: [Frame counters](frame-counters.md), [Colliders and layers](colliders.md),
  [Pause](pause.md)
