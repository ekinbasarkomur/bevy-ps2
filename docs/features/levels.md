# Switching and unloading levels

Category: [Features](README.md) › Levels and worlds

## What it is

A game with more than one level keeps one in memory at a time. One call asks for the
next: the level in play is despawned and unloaded, its memory and video memory come
back, and the new level is loaded a part each frame and spawned.

## Turn it on

Call `switch_to` on the [`Levels`](../reference.md#levels) resource, which every game
has. The work of switching is a job put on the engine's list at the first `switch_to`:
a game with one level, loaded with `Scenes::load_level`, has none of it.

## Smallest example

```rust
fn setup(mut scenes: ResMut<Scenes>, mut display: ResMut<Display>,
         mut meshes: ResMut<Meshes>, mut levels: ResMut<Levels>) {
    // First, what stays for the whole game.
    let hero = scenes.load("characters/CH_Hero.scn", &mut display, &mut meshes).unwrap();
    // Then the first level.
    levels.switch_to("Island");
}

fn at_the_exit(mut levels: ResMut<Levels>) {
    levels.switch_to("Cave");
}
```

## Settings and defaults

There is nothing to set: these are the calls and what they answer.

| Call | Default | What it is |
|---|---|---|
| `switch_to(name)` | | Asks for the level `LVL_<name>`; the old one goes at the start of the next frame |
| `with_prop(name)` | no props | Also loads `PROP_<name>` with the level just asked for |
| `unload()` | | Takes the level away without loading another |
| `scene()`, `root()`, `name()` | `None` | The level in play; `None` while there is none or one is loading |
| `just_loaded()` | `false` | True for the first frame in which the game sees a new level |
| `error()` | `None` | Why the last switch failed; no level is in play then |
| `Scenes::mark`, `Scenes::unload_since` | | The same by hand, for something that is not a level |

## Blender properties

- [`LVL_<Name>` collections](../properties/LVL.md): what `switch_to("Name")` loads.
- [`COL_<Name>` collections](../properties/COL.md): the level's collision, loaded with it.
- [`PROP_<Name>` collections](../properties/PROP.md): what `with_prop` loads.

## Example program

- [`levels`](../examples/levels.md): two levels switched back and forth, with the
  memory in use compared each time round.
- [`gleamway`](../examples/gleamway.md): a whole game in two levels, the change behind
  a fade.

## Used in

Every example in which `Levels` or `LoadMark` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Levels` at `examples/gleamway/src/demo.rs` line 334 |  |
| [`levels`](../examples/levels.md) | `Levels` at `examples/levels/src/lib.rs` line 200 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Everything loaded after the first `switch_to` belongs to a level and goes at the next
  switch: load what stays for the whole game first.
- One level at a time. Two at once is possible by hand with marks, unloaded in the
  reverse order.
- After the first unload each mesh drawn costs a few instructions more for its lookup.
  Not measured on a console.
- Sounds are not unloaded. An id of something unloaded is harmless: it draws nothing.

## Guide and reference

- Guide: [Levels and loading: 2. Switching levels](../levels.md#2-switching-levels),
  [3. The rule: what is unloaded](../levels.md#3-the-rule-what-is-unloaded)
- Reference: [`Levels`](../reference.md#levels), [`LoadMark`](../reference.md#loadmark),
  [`Scenes`](../reference.md#scenes)
- Related features: [A loading screen](loading-screens.md),
  [Markers and templates](markers-and-templates.md), [Spawn points](spawn-points.md),
  [Scenes from Blender](scenes-from-blender.md)
