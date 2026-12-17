# From Blender to the PS2

A scene you build in Blender can be on the console a minute later. This page is the whole
route: what to do in Blender, what the tools do with the file, and how a game uses it.

![A converted scene on a real PS2](images/scene-ps2.jpg)

*`examples/scene` on a PS2, photographed through a capture card: a repeating texture, a
cut-out fence, a see-through pond, vertex colours, parents and two animations.*

## The short version

1. In Blender: **File > Export > glTF 2.0**, format **glTF Binary (.glb)**. Save it into
   your game's `assets/` folder, for example `examples/mygame/assets/level.glb`.
2. Build as usual: `./x ps2 mygame --release --run` (or `pc`, or `web`).
3. In the game:

```rust
fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let level = scenes.load("level.scn", &mut display, &mut meshes).unwrap();
    scenes.spawn(level, &mut commands);
}
```

That is all. The scene's own camera and sun are used if it has them.

## What happens to the file

`./x` runs `tools/assets.py` before every build. For each `.glb` it calls
`tools/gltf2scene.py`, which writes into `target/assets/<game>/`:

- `level.scn`: objects, meshes, materials and animations in a compact binary form that the
  console reads without parsing any text;
- `level00.qoi`, `level01.qoi`, ...: one picture per texture, resized to powers of two
  (256 pixels a side at most) and reduced to 256 colours, so each is stored as a palette
  texture: a 256x256 one takes 65 KB of the PS2's video memory instead of 256 KB.

The tool prints what it made and what it left out:

```
gltf2scene: target/assets/scene/hamlet.scn: 13 objects, 9 meshes, 64 triangles, 2 textures
            (7 KB of video memory), 2 animations, 5971 bytes
```

Pictures you put in `assets/` yourself (`.png`, `.jpg`) are converted to `.qoi` the same
way; name one `something.full.png` to keep all its colours.

## What carries over

| In Blender | On the PS2 |
|---|---|
| Objects, names, parenting | One entity per object with a `Name`, a `Transform` and its parent |
| Position, rotation, scale | The entity's `Transform` |
| Mesh, smooth and flat shading, sharp edges | A `Mesh3d`; shading follows the exported normals |
| Several materials on one mesh | One `Mesh3d` per material (the extra ones as children) |
| Principled BSDF base colour | `Mesh3d::color` |
| Image texture on base colour | `Mesh3d::texture`, repeating as in Blender |
| Vertex colours (colour attribute) | Multiplied into the colour |
| Blend mode "Alpha Clip" | `AlphaMode::Cutout`: leaves, fences, hair |
| Blend mode "Alpha Blend" | `AlphaMode::Blend`: glass, water (drawn last, far to near) |
| Backface culling off | `Mesh3d::double_sided` |
| Emission shader only / shadeless | `Mesh3d::unlit` (exported as "unlit") |
| Camera (perspective) | `Camera3d` with its field of view, near and far |
| Sun light | Sets the `Light` direction |
| Object animation (location, rotation, scale keys) | Clips played by `AnimationPlayer` |

Not carried over, because a PS2 could not draw it or the engine does not do it yet:
armatures and skinning, shape keys, roughness, metal, normal maps, point and spot lights
(a point light is stored but not used), orthographic cameras.

## Animations

Every action exported from Blender becomes a clip with the action's name. The scene's root
entity has an `AnimationPlayer`:

```rust
fn start(scenes: Res<Scenes>, level: Res<MyLevel>, mut players: Query<&mut AnimationPlayer>) {
    let spin = scenes.animation(level.scene, "Spin").unwrap();
    for mut player in &mut players {
        player.play(spin);     // from the start, repeating
        player.speed = 2.0;    // twice as fast; 0.0 pauses
    }
}
```

One player plays one clip. To play two at once (a windmill turning while a door opens),
put a second player on another entity with `AnimationPlayer::clone_for_another_animation`;
`examples/scene` does exactly that.

To find an object from game code, look for its Blender name:

```rust
fn find_door(names: Query<(Entity, &Name)>) {
    let door = names.iter().find(|(_, name)| name.as_str() == "Door");
}
```

## Budgets: what a PS2 can take

These are the numbers to model for. The PC and web builds enforce the memory ones, so a
scene that loads there loads on the console.

| What | Budget | Why |
|---|---|---|
| Triangles on screen | a few thousand per frame | textured, lit meshes are transformed on the main CPU today |
| Corners per mesh | 65,535 | 16-bit indices |
| Texture size | 256x256 at most by default (`--max-size=512` allows more) | video memory |
| All textures together | about 1.5 MB | 4 MB of video memory minus the screen and depth buffers |
| Camera near and far | keep far / near under about 200 | the depth buffer has 16 bits |
| File names | `level.glb` → 8 letters at most | discs store 8.3 names |
| One triangle on screen | under 2047 pixels wide | larger ones are cut by the engine; cut huge ground planes into tiles |

## Tips

- **Apply transforms** (Ctrl+A > All Transforms) on mesh objects with uneven scale:
  lighting assumes a mesh is scaled equally in all directions.
- **Keep "+Y Up" on** in the export options (it is on by default).
- **Large flat ground**: subdivide it into tiles of 10 to 20 metres. A single huge quad is
  cut every frame and gets one colour per corner.
- **Textures that tile** should have sides that are powers of two already (64, 128, 256), or
  the resize will blur them slightly.
- **Check quickly on the PC or the web** (`./x pc mygame --run`, `./x web mygame --run`):
  the picture comes from a software model of the PS2's graphics chip under the same limits.
