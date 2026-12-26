# Light, shadows and sky

How to make a game look lit: light baked into the level in Blender, coloured lights for
what moves, a soft shadow under it, and a sky behind it all. Each part is independent;
add the ones you want. `examples/dusk` uses the first four and is the place to copy
from; `examples/lantern` has the newer three (a point light, a shadow that follows the
ground, a picture as the sky):

```sh
./x pc dusk --run        # or: ./x web dusk --run, ./x ps2 dusk --run
./x pc lantern --run
```

A game that adds none of this keeps what it had: one white [`Light`](reference.md#light)
and the [`ClearColor`](reference.md#clearcolor) as background.

| Want | Add | Cost on a console |
|---|---|---|
| A level lit the way you painted it | Emission materials in Blender; nothing in code | none per frame |
| Coloured light on moving things | `Ambient` (resource) and up to three `Sun`s | a second vector-unit program, a little slower per triangle |
| A lantern or torch that lights what is near it | `PointLight` (component) | a few sums per lit mesh and light; **not measured on a console yet** |
| Things that sit on the floor | `BlobShadow` (component) | 12 see-through triangles each |
| ... also on stairs and at ledges | `BlobShadow::new(r).fitted()` | 9 to 25 floor look-ups instead of 1; **not measured on a console yet** |
| A sky | `Sky` (resource) | next to nothing |
| A picture as the sky | `SkyPicture` (resource) | 17 to 65 KB of video memory, two or three sprites; **not run on a console yet** |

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

### Point lights for moving things

**Not run on a console yet**: it passes on a PC and the web and compiles for the
console. It gives the vector unit the same inputs as suns do, so nothing new has to
agree there, but its cost per frame has not been measured.

A lantern, a torch, a fire: a light at a place, which fades with distance. Put a
`PointLight` on any entity (make it the child of what carries it):

```rust
commands.spawn((
    PointLight::new(Color(255, 170, 60), 5.0),   // warm, reaches 5 metres
    Transform::from_xyz(2.0, 1.0, 3.0),
));
```

It lights what suns light: meshes that are not baked, once an `Ambient` exists.
`brightness` (1 to start with, may be more) is its strength right at the light; at
half its `range` a quarter is left, at its `range` nothing.

How it works, and what follows from that:

- The console's lit program knows three lights from a direction and light from all
  around; it has no light at a place. So each lit mesh gets **one** amount of light
  from a point light, worked out at the mesh's middle: the light arrives from the
  lantern's side at the strength its distance gives. A crate, a barrel or a character
  near a lantern looks right. **A big mesh looks wrong**: all of it brightens together
  and is lit from one side, with no pool of light on it. Keep lit meshes within about a
  third of the light's range across (under 1.7 m for a range of 5 m), and paint a
  lantern's pool of light into the baked level.
- All point lights near a mesh are folded into one light for it: from where they are,
  weighed by brightness. Light from opposite sides, and a light inside the mesh itself
  (a torch in a character's hand), has no side: it is added to the light from all
  around, at half strength. Nothing pops as things move: no light ever takes another's
  place.
- That one light uses one of the three suns' places. **With three suns there is none
  left**, and point lights only add light from all around. Use two suns at most where
  point lights should show a direction.
- Baked (unlit) meshes take no light from it, like the level in `examples/lantern`.
- Cost: for every lit mesh in view, a distance and a few sums per point light in the
  scene. Lights out of range cost the distance only. A dozen lights and a few dozen
  lit meshes are what this is for.
- Point lights placed in Blender are not exported yet: spawn them in code (at a
  marker's place, for one).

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

The patch is flat, so at the rim of a platform it sticks out into the air, and on
stairs it cuts through the steps. For things that walk such places, ask for a shadow
laid over the ground point by point:

```rust
BlobShadow::new(0.6).fitted()
```

**Not run on a console yet.** A fitted shadow looks the floor up under eight points of
its rim as well, and twice more along each of those eight spokes that has left the
floor under the middle. Then:

- on a change of slope (the foot of a ramp) it runs on across the crease;
- at a ledge it is cut off, and nothing hangs over the drop;
- on stairs it lies on each tread in a piece of its own, fainter the lower the tread;
  ground farther below the entity than `reach` gets none.

It is a setting and not the default because it asks more of the collision: 9 floor
look-ups on open ground and up to 25 at an edge, against 1. On open ground it draws 8
triangles instead of 12. On a PC, in `examples/lantern`'s level (10 collision
triangles), finding the ground for all shadows took, per frame (`FrameStats::profile`'s
`collect_micros`, which is about 1 µs with no shadow at all):

| Shadows | flat | fitted |
|---|---|---|
| 1 | 1 µs | 3 µs |
| 10 | 1 µs | 10 µs |
| 50 | 3 µs | 28 µs |

A console is some fifty to a hundred times slower at this (an estimate, not a
measurement), and a look-up costs more in
a level with more collision triangles to a 4 m square; the console's own numbers are
still to be measured. Give it to the player and a few things near the camera, and
leave the plain shadow on the rest.

What it cannot see: anything narrower than a quarter of its radius, and the exact line
of an edge. The shadow stops up to a quarter of its radius short of a ledge, and a
thing standing nearer to an edge than that loses the half of its shadow on that side.
Under a step down, the lower piece starts hidden under the upper floor, which must be
solid there.

## 4. A sky

Three colours: overhead, at the horizon, and below it (seen where the level ends).

```rust
.insert_resource(Sky::new(Color(30, 28, 58), Color(230, 120, 70), Color(24, 20, 30)))
```

The colours follow the horizon as the camera looks up and down. Blender's world
background is not exported; pick the three colours to match yours. The sky stays level
when the camera rolls.

### A picture as the sky

**Not run on a console yet.** Hills, clouds, a skyline: a wide strip drawn over the
sky's colours, which slides sideways as the camera turns and comes round again.

1. Draw a strip whose left and right edges fit together, 256 texels wide and 64 or 128
   high, with at most 256 colours. Leave transparent what should show the `Sky`'s
   colours (the air above the hills). Put its horizon at its bottom edge.
2. Put it in `assets/` as a PNG (it becomes a `.qoi`), load it, and insert the resource:

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let hills = display.load_image_asset("hills.qoi").expect("the sky picture");
    commands.insert_resource(SkyPicture::new(hills));
}
```

That is all. `SkyPicture::new` draws it at two screen pixels a texel, with its bottom
edge on the horizon, as many times round as comes nearest to the speed the world itself
turns at (five times for 256 texels and a 60° camera). The fields change that: `scale`,
`repeats`, and `horizon` (the row of the picture that lies on the horizon).

Things to know:

- **Size.** Video memory is 4 MB and the screen takes most of it. With a palette
  (at most 256 colours), measured in the chip's own blocks:

  | Picture | Video memory | On screen at scale 2 |
  |---|---|---|
  | 256x64 | 17 KB | 512x128 pixels |
  | 256x128 | 33 KB | 512x256 pixels |
  | 512x128 | 65 KB | 1024x256 pixels |

  Without a palette each is four times that. **256x128 at scale 2 is the size to start
  with**; 256x64 if the camera never looks up.
- **Scale 2, or 1; always a whole number.** Textures are read at the nearest texel.
  With a whole number of screen pixels to a texel, and a strip that moves by whole
  pixels, that is exact: nothing shimmers or crawls as the camera turns. Scale 2 also
  makes every line two rows thick, which a TV's interlaced picture needs to hold still.
- **It is a flat strip, not a sky box.** It moves at one speed across the whole screen:
  right in the middle, a little slow towards the sides. With `repeats` given by hand
  the sky can also turn faster or slower than the world (a whole turn of a 60° camera
  is 2612 pixels; `repeats x width x scale` is what the picture moves). It follows the
  horizon up and down like the `Sky`'s colours, and stays level when the camera rolls.
- **Order.** It is drawn before anything 3D, without depth, over the `Sky` (or the
  `ClearColor`): two or three sprites. Nothing lights it.
- From Blender: nothing. The world background is not exported.

With [fog](effects.md#fog) in the horizon's colour, the far end of a level fades into
the sky instead of ending at an edge.

## Checking it

A lit game can check its light like anything else ([Testing a game](testing.md)):
`examples/dusk` reads pixels back and checks that the ball is warm on the side of the
warm sun, that the painted panel has exactly its painted colour, and that the floor
gets darker where a shadow falls on it. `examples/lantern` checks that the sky
picture's texels are on screen exactly and slide by whole pixels, that a fitted shadow
is on the platform and not in the air past its ledge, and that a lantern brightens the
crate beside it and leaves the one out of range alone.

On a console and on a PC the sky, baked untextured surfaces, lit meshes and shadows come
out as the same pixels. Baked colour over a texture can differ by a step or two per
channel ([Three platforms](PLATFORMS.md)).

## Not there yet

Additive and subtractive blending, particles as an engine feature, fog, scrolling
textures (water, lava), smooth (bilinear) textures on meshes, point lights worked out
per corner and spot lights, point lights from Blender. See the [roadmap](ROADMAP.md).

(Fog and scrolling textures work on a PC and on the web, and on a console go to the
vector unit with two programs of their own, but have not been run on a console: see
[Effects](effects.md#fog) and `examples/fog`. Fog has a colour, a start and an end,
in metres from the camera; it fades every lit and baked mesh, not the sky.)
