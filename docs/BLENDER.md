# From Blender to the PS2

How a game's Blender work is laid out, what the build does with it, and how the game
uses it. `examples/scene` and `examples/rally` are built exactly this way.

![A converted scene on a real PS2](images/scene-ps2.jpg)

*`examples/scene` on a PS2, photographed through a capture card: a repeating texture, a
cut-out fence, a see-through pond, vertex colours, parents and two animations.*

## The layout

```text
art/      Blender files: the sources, opened and edited by hand
assets/   what Blender exports; the game reads only this
src/      the game's Rust code
```

Edit in Blender, export, build, run. Each collection is exported as one glTF file
(`.glb`) named after the collection, and the prefix of the collection's name says what
it is and where it goes:

| Prefix | What | Export to |
|---|---|---|
| `LVL_` | the part of a level you see | `assets/levels/` |
| `COL_` | surfaces to collide with, never drawn | `assets/collision/` |
| `PROP_` | a thing used on its own | `assets/props/` |
| `CH_` | a character | `assets/characters/` |
| `DEV_` or none | not exported | |

A level is the pair with the same name: `LVL_Island` and `COL_Island`.

In Blender, give each collection a glTF exporter (Collection properties > Exporters) with
the file path under `assets/`, format "glTF Binary", "Custom Properties" switched on
(Include > Data), and for animated collections Animation > Mode set to "NLA Tracks";
File > Export All Collections then writes them all. The `.blend` files in
`examples/scene/art/` and `examples/rally/art/` are set up this way.

## Why not load the .glb on the console

A `.glb` is text (JSON) plus PNG or JPEG pictures. Parsing and decoding those on a 294 MHz
machine with 32 MB would cost seconds and megabytes at every load. So the build
(`tools/assets.py`, run by `./x`) turns each `.glb` into a `.scn` file the console reads
without parsing, and each texture into a palette picture of at most 256x256: a quarter of
the video memory of a full-colour one. The layout above is untouched: the converted files
live in `target/assets/<game>/` under the same folders and names.

## In the game

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    // LVL_Island and COL_Island, and the props its objects ask for.
    let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
    scenes.spawn(island, &mut commands);
    // A character, put on an entity of the game's own.
    let hero = scenes.load("characters/CH_Hero.scn", &mut display, &mut meshes).unwrap();
    let player = commands.spawn(Transform::IDENTITY).id();
    scenes.spawn_under(hero, player, &mut commands);
}
```

`scenes.collision(island)` answers the two questions walking needs: `ground(point, step)`
(how high is the floor here?) and `push_out(centre, radius)` (where can a ball this wide
stand?).

## Behaviour: custom properties

A custom property on an object in Blender arrives with it. Four become components:

| Property | Value | What happens |
|---|---|---|
| `SpawnPoint` | anything | `SpawnPoint` component: where the player starts |
| `Rotate` | speed in radians a second | `Rotate`: the object turns about its own up axis |
| `ColliderMarker` | anything | `ColliderMarker`: part of the level's collision, not drawn |
| `PropSpawn` | a prop's name (`Lantern`) | `PropSpawn`: `PROP_Lantern` appears there as its child |

Every property, these and your own, is also in the entity's `Properties` component
(`properties.number("Health")`, `properties.text("Leads To")`), and
`scenes.objects(level)` lists them without spawning anything.

## What carries over

| In Blender | On the PS2 |
|---|---|
| Objects, names, parenting | One entity per object with a `Name`, a `Transform` and its parent |
| Mesh, smooth and flat shading, sharp edges | A `Mesh3d`; shading follows the exported normals |
| Several materials on one mesh | One `Mesh3d` per material (the extra ones as children) |
| Principled BSDF base colour, image texture | `Mesh3d::color`, `Mesh3d::texture` (repeating as in Blender) |
| Vertex colours (colour attribute) | Multiplied into the colour |
| Blend mode "Alpha Clip" / "Alpha Blend" | `AlphaMode::Cutout` / `AlphaMode::Blend` |
| Backface culling off | `Mesh3d::double_sided` |
| Camera (perspective), sun | `Camera3d`; the `Light` direction |
| Object animation (location, rotation, scale keys) | Clips played by `AnimationPlayer` |
| Armature (bones), with its actions | A `Skin` on the mesh; bones are entities the animation moves |
| Custom properties | `Properties`, and the four components above |

Not carried over: shape keys, roughness, metal, normal maps, point and spot lights,
orthographic cameras.

Bones: each corner follows its two strongest bones (Blender allows four; the weaker two
are dropped), and the mesh is bent on the main CPU once a frame, so keep boned meshes to
a few hundred triangles each. `PROP_Flag` in `examples/scene` is bent by four bones;
`CH_Walker` there is animated the cheaper way, by moving its parts as separate objects.

## Animations

Every action becomes a clip with the action's name. The entity a scene is spawned on has
an `AnimationPlayer`:

```rust
fn start(scenes: Res<Scenes>, mut players: Query<&mut AnimationPlayer, With<Player>>) {
    for mut player in &mut players {
        if let Some(walk) = scenes.animation(player.scene(), "Walk") {
            player.play(walk);     // from the start, repeating
        }
    }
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
| One triangle on screen | under 2047 pixels wide | larger ones are cut by the engine; cut huge ground planes into tiles |

## Tips

- **Colours look as they do in Blender's colour picker.** Pick a colour by its hex value
  or by eye in Blender and that is what the TV shows; the converter does the conversion
  from Blender's internal light amounts.

- **Apply transforms** (Ctrl+A > All Transforms) on mesh objects with uneven scale:
  lighting assumes a mesh is scaled equally in all directions.
- **Keep "+Y Up" on** in the export options (it is on by default).
- **Large flat ground**: subdivide it into tiles of 10 to 20 metres. A single huge quad is
  cut every frame and gets one colour per corner.
- **Textures that tile** should have sides that are powers of two already (64, 128, 256), or
  the resize will blur them slightly.
- **Check quickly on the PC or the web** (`./x pc mygame --run`, `./x web mygame --run`):
  the picture comes from a software model of the PS2's graphics chip under the same limits.
