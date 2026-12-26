# A loading screen

Category: [Features](README.md) › Levels and worlds

## What it is

A level comes in a part each frame, and a frame is drawn after each part. So a loading
screen is ordinary text, quads and sprites that the game keeps drawing while it reads
`Levels::progress`, a number from 0 to 1.

## Turn it on

Nothing more than [switching levels](levels.md) with
[`Levels`](../reference.md#levels): every switch loads this way. A game that does not
use `Levels` steps a [`Loading`](../reference.md#loading) itself, once a frame.

## Smallest example

```rust
#[derive(Component)]
struct Bar;

fn loading_screen(levels: Res<Levels>, mut bars: Query<(&mut Quad, &mut Transform), With<Bar>>) {
    let (Some(done), Ok((mut bar, mut at))) = (levels.progress(), bars.single_mut()) else {
        return;
    };
    bar.size.x = 400.0 * done;                     // 0..1
    at.translation.x = -200.0 + 200.0 * done;      // grows from its left end
}
```

## Settings and defaults

The size of a part is fixed. One part is one of the four below.

| Setting | Default | What it is |
|---|---|---|
| `Levels::progress()` | `None` | 0 to 1 while a switch is asked for or under way |
| `Levels::is_loading()` | `false` | Whether a switch is under way |
| A part of a file | 64 KB | Of the scene, a texture or the collision |
| A part of textures | one texture | Decoded and copied into video memory |
| A part of meshes | about 2000 triangles | Handed to the renderer |
| A part of collision | one level's | Put into its lookup grid |
| `Loading::level(name)`, `Loading::scene(path)`, `Loading::prop(name)` | | The same machine without `Levels`: call `step(..)` once a frame |

## Blender properties

None: this is set in code.

## Example program

- [`levels`](../examples/levels.md): a word and a bar that grows, shown through a Bevy
  state and removed with `DespawnOnExit`.
- [`gleamway`](../examples/gleamway.md): a loading screen in front of a fade, its text
  and bar above `Fade::Z`.

## Used in

Every example in which `Loading` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Loading` at `examples/gleamway/src/demo.rs` line 319 |  |
| [`levels`](../examples/levels.md) | `Loading` at `examples/levels/src/lib.rs` line 91 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. How long a part takes
  to load from a disc has not been measured.
- A part is not interrupted: one slow read (a disc that seeks, the development link)
  still stops the picture, and music from a file may stutter. A thread that reads ahead
  is not written.
- A small level is a dozen parts, so its screen is up for a dozen frames at least.
- Parts are counted as they become known, so the bar can step back a little once.
- Behind a fade, give the text and the bar a `z` above `Fade::Z`, or they are drawn
  behind a covered screen.

## Guide and reference

- Guide: [Levels and loading: 4. A loading screen](../levels.md#4-a-loading-screen),
  [6. What the game spawned itself](../levels.md#6-what-the-game-spawned-itself)
- Reference: [`Levels`](../reference.md#levels), [`Loading`](../reference.md#loading)
- Related features: [Switching and unloading levels](levels.md),
  [Fades between screens](fades.md), [Panels, bars and icons](panels-and-bars.md)
