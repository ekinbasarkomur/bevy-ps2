# Light, shadows and sky

How to make a game look lit: light baked into the level in Blender, coloured lights for
what moves, a soft shadow under it, and a sky behind it all. Each part is independent;
add the ones you want. `examples/dusk` uses all four and is the place to copy from:

```sh
./x pc dusk --run        # or: ./x web dusk --run, ./x ps2 dusk --run
```

A game that adds none of this keeps what it had: one white [`Light`](reference.md#light)
and the [`ClearColor`](reference.md#clearcolor) as background.

| Want | Add | Cost on a console |
|---|---|---|
| A level lit the way you painted it | Emission materials in Blender; nothing in code | none per frame |
| Coloured light on moving things | `Ambient` (resource) and up to three `Sun`s | a second vector-unit program, a little slower per triangle |
| Things that sit on the floor | `BlobShadow` (component) | 12 see-through triangles each |
| A sky | `Sky` (resource) | next to nothing |

## 1. Bake the level's light in Blender

The light a level stands in does not change, so work it out once in Blender and store it
in the level's vertex colours. The console then shows it as it is, at no cost.

1. Paint the level's corners (Vertex Paint mode), or light the scene in Blender and bake
   it: Render Properties → Cycles → Bake, Bake Type **Diffuse**, Target **Active Color
   Attribute**.
2. Give the level's materials an **Emission** shader instead of the Principled BSDF:
   **Color Attribute → Emission → Material Output**. Over a texture: Image Texture and
   Color Attribute into a **Mix** node (Multiply), then Emission.
3. Export as always (`assets/levels/LVL_<name>.glb`) and load it as always:

```rust
fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let level = scenes
        .load_level("Yard", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
    scenes.spawn(level, &mut commands);
}
```

Nothing else is needed: an Emission material arrives as an unlit mesh, shown exactly as
painted. Details and the other material set-ups are in
[From Blender to the PS2](BLENDER.md#baked-light).

Light is stored per corner, so it is as fine as the mesh. Where a shadow's edge or a
pool of lamp light should show, cut the floor into tiles of a metre or two.

For a mesh made in code, give it colours per corner and mark it unlit:

```rust
let mesh = meshes.add(Mesh::cube(1.0).with_corner_colors(colors));
let mut part = Mesh3d::new(mesh, Color(255, 255, 255));
part.unlit = true;
commands.spawn((part, Transform::default()));
```

## 2. Coloured lights for what moves

The player, a ball or a door cannot be baked; they are lit while the game runs. Insert
an `Ambient` and the game switches from the one white light to coloured ones:

```rust
App::new()
    .add_plugins(Ps2Plugin)
    // Light from all around: bluish from the sky above, brownish back from the ground.
    .insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)))
```

Then add up to three suns. The simplest way is to place **Sun** lights in the Blender
level, with a colour and a strength (1.0 is full): each arrives as a `Sun` entity when
the level loads. Or spawn them in code; a sun shines along its entity's −z axis:

```rust
commands.spawn((
    Sun::new(Color(255, 137, 63)),            // warm, low evening light
    Transform::default().looking_to(Vec3::new(0.8, -0.45, -0.4), Vec3::Y),
));
commands.spawn((
    Sun { color: Color(90, 120, 255), brightness: 0.5 },   // a weaker cool one from the other side
    Transform::default().looking_to(Vec3::new(-0.7, -0.3, 0.5), Vec3::Y),
));
```

Things to know:

- Lit meshes should be smooth to show it well: `Mesh3d::new(mesh, color).smooth()`.
- Match the suns to the baked light (the strong one where the level's main light comes
  from) and moving things look as if they belong.
- With more than three suns, the three brightest are used.
- Unlit (baked) meshes are not touched by suns or the ambient.
- Without an `Ambient`, `Sun`s do nothing and the white `Light` is used as before.
- A sun can be turned and recoloured while the game runs: change its `Transform` or its
  fields like any component.

## 3. A shadow under moving things

Add a `BlobShadow` to the entity; the number is the patch's radius in metres:

```rust
commands.spawn((
    Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
    BlobShadow::new(0.6),
    Transform::from_xyz(0.0, 2.0, 0.0),
));
```

The shadow lies on the floor straight below, found in the collision of the loaded level
(its `COL_` collection), tilts with a slope and fades as the thing rises. A game without
a level gives the floor's height itself:

```rust
BlobShadow { ground: Some(0.0), ..BlobShadow::new(0.6) }
```

`darkness` (0–255, 150 to start with) and `reach` (the height at which it has faded
away, 4 metres to start with) can be set the same way.

Limits: the patch is flat, so at the rim of a platform it sticks out into the air
instead of bending over the edge.

## 4. A sky

Three colours: overhead, at the horizon, and below it (seen where the level ends).

```rust
.insert_resource(Sky::new(Color(30, 28, 58), Color(230, 120, 70), Color(24, 20, 30)))
```

The colours follow the horizon as the camera looks up and down. Blender's world
background is not exported; pick the three colours to match yours. The sky is a
gradient only (no picture yet) and stays level when the camera rolls.

With [fog](effects.md#fog) in the horizon's colour, the far end of a level fades into
the sky instead of ending at an edge.

## Checking it

A lit game can check its light like anything else ([Testing a game](testing.md)):
`examples/dusk` reads pixels back and checks that the ball is warm on the side of the
warm sun, that the painted panel has exactly its painted colour, and that the floor
gets darker where a shadow falls on it.

On a console and on a PC the sky, baked untextured surfaces, lit meshes and shadows come
out as the same pixels. Baked colour over a texture can differ by a step or two per
channel ([Three platforms](PLATFORMS.md)).

## Not there yet

Additive and subtractive blending, particles as an engine feature, fog, scrolling
textures (water, lava), smooth (bilinear) textures on meshes, point and spot lights, a
picture as the sky. See the [roadmap](ROADMAP.md).

(Fog and scrolling textures are written and work on a PC and on the web, but have not
been run on a console: see [Effects](effects.md).)
