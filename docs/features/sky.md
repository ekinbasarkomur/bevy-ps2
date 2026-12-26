# A sky

Category: [Features](README.md) › Lighting and effects

## What it is

A background behind everything 3D, in three colours: overhead, at the horizon, and below
it (seen where the level ends). The colours stay with the horizon as the camera looks up
and down. A `SkyPicture` adds a wide strip of hills, clouds or a skyline over them,
which slides sideways as the camera turns.

## Turn it on

Insert the [`Sky`](../reference.md#sky) resource; without it the background is the
[`ClearColor`](../reference.md#clearcolor). For a picture, insert a
[`SkyPicture`](../reference.md#skypicture) too. Each is a job enlisted when the resource
is first inserted: a game without them has none of their code.

## Smallest example

```rust
// Night overhead, the last orange at the horizon, dark land below.
app.insert_resource(Sky::new(Color(30, 28, 58), Color(230, 120, 70), Color(24, 20, 30)));

// A picture over the sky's colours.
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let hills = display.load_image_asset("hills.qoi").expect("the sky picture");
    commands.insert_resource(SkyPicture::new(hills));
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Sky::top` | | Straight overhead, and everything higher than 30° above the horizon |
| `Sky::horizon` | | At the horizon. Most of what a camera that looks a little down sees: pick it for the mood |
| `Sky::below` | | From a little under the horizon downwards |
| `SkyPicture::texture` | | The strip; its left and right edges should fit together. Transparent texels show the sky's colours |
| `SkyPicture::scale` | 2 | Screen pixels per texel, a whole number |
| `SkyPicture::repeats` | `None` | How many times the picture is seen in a full turn. `None`: the whole number nearest the speed the world turns at (5 for 256 texels at scale 2 and a 60° camera) |
| `SkyPicture::horizon` | `None` | The row of the picture, in texels from its top, that lies on the horizon. `None`: its bottom edge |

## Blender properties

None: this is set in code. Blender's world background is not exported; pick the three
colours to match yours.

## Example program

- [`dusk`](../examples/dusk.md): night blue overhead, the last orange at the horizon.
- [`lantern`](../examples/lantern.md): a 256x64 strip of hills, stars and a tower as a
  `SkyPicture`, which comes round five times in a full turn.
- [`mist`](../examples/mist.md): a sky whose horizon is the fog's colour.

## Used in

Every example in which `Sky` or `SkyPicture` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`dusk`](../examples/dusk.md) | `Sky` at `examples/dusk/src/lib.rs` line 98 |  |
| [`lantern`](../examples/lantern.md) | `Sky` at `examples/lantern/src/lib.rs` line 129; `SkyPicture` at line 232 |  |
| [`mist`](../examples/mist.md) | `Sky` at `examples/mist/src/lib.rs` line 112 |  |

## Cost and limits

- Console status: the `Sky` is **run on a real PlayStation 2** (`dusk`), with the same
  pixels as on a PC. The `SkyPicture` is **built for the console, not run on one yet**.
- The sky is five shaded bands drawn first, without depth: a dozen triangles, whatever
  the level. The picture is two or three sprites.
- A picture takes video memory: with a palette, 256x64 is 17 KB, 256x128 33 KB,
  512x128 65 KB; without a palette four times that. 256x128 at scale 2 is the size to
  start with.
- The picture is a flat strip, not a sky box: it turns at one speed across the screen.
- The horizon stays level when the camera rolls. Nothing lights the sky, and
  [fog](fog.md) does not fade it.

## Guide and reference

- Guide: [Light, shadows and sky: 4. A sky](../lighting.md#4-a-sky),
  [A picture as the sky](../lighting.md#a-picture-as-the-sky)
- Reference: [`Sky`](../reference.md#sky), [`SkyPicture`](../reference.md#skypicture),
  [`ClearColor`](../reference.md#clearcolor)
- Related features: [Fog by distance](fog.md),
  [Coloured lights for what moves](coloured-lights.md), [Sprites](sprites.md)
