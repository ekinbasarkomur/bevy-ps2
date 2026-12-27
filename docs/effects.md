# Fog, glows and moving textures

Three small things that make a 3D picture look alive, each switched on by one value:

- **fog**: far things fade into one colour, so a level has depth and its far end is hidden;
- **a texture that moves**: water flows and a waterfall falls, while the mesh stays still;
- **a blend mode**: a flame or a lamp's halo is *added* to what is behind it instead of
  covering it, and a patch of shade is *taken away* from it.

Each is set from code with one component or resource, or from Blender with a custom
property on an object. No part needs the others: read the one you want.

![A yard with three panes on a brown wall, two yellow posts in the mist, a waterfall and a strip of water](images/effects/surfaces.png)
*The `surfaces` example shows all of it at once: a pane added to the wall, one taken
away from it and a plain one; two posts in the fog, one of them left alone by it; a
waterfall and a strip of water whose textures slide.*

**In this chapter**

| Part | What you add | Its examples |
|---|---|---|
| [Fog by distance](effects/fog.md#fog-by-distance) | the `Fog` resource; `NoFog` on what must stay clear | [`mist`](effects/fog.md#the-mist-example), [`fog`](effects/fog.md#the-fog-example) |
| [Textures that move](effects/moving-textures.md#textures-that-move) | `UvScroll` beside a textured `Mesh3d` | [`mist`](effects/fog.md#the-mist-example) |
| [Blend modes: glow and shade](effects/blend-modes.md#blend-modes-glow-and-shade) | `Blend::Add` or `Blend::Subtract` beside a `Quad`, a `Sprite` or a `Mesh3d` | [`mixes`](effects/blend-modes.md#the-mixes-example) |
| The Blender properties [`NoFog`](effects/fog.md#the-nofog-property), [`ScrollU`](effects/moving-textures.md#the-scrollu-property), [`ScrollV`](effects/moving-textures.md#the-scrollv-property), [`Blend`](effects/blend-modes.md#the-blend-property) | a custom property on an object | [`surfaces`](#the-surfaces-example) |

Two words come back in every part: the **graphics chip** is the part of the console that
paints triangles pixel by pixel (on a PC and in a browser a software model of it draws
the same picture), and a **texel** is one dot of a texture
([glossary](glossary.md)).

A game that adds none of this draws exactly what it drew before, and sends the graphics
chip exactly what it sent before. Sparks, fire and dust made of many small rectangles
are [particles](particles.md), a chapter of their own.

**Console status of the whole chapter:** everything here is built for the console and
passes its checks on a PC and on the web, but **none of it has been run on a real
PlayStation 2 yet**. Each part says what exactly is still to be confirmed there.

## The `surfaces` example

### What it shows

Surfaces set in Blender: a level whose objects carry the custom properties `Blend` (add,
subtract), `ScrollU`, `ScrollV` and `NoFog`; a glowing pane and a shade pane on a wall,
water that flows, and a far post the fog leaves alone. Nothing in the game's code says
which object glows, flows or stays out of the fog: the level file does. It is the
example for all four properties of this chapter, and for how a property set on an
object in Blender ends up as a component in the game.

![A yard: three panes on a brown wall labelled ADD, SUBTRACT and PLAIN; two posts labelled NOFOG and FOGGED; a waterfall and a strip of water with coloured squares](images/effects/surfaces.png)
*`surfaces`, with the fog on. Left: the panes `Glow`, `Shade` and `Plain` on the wall.
Middle, 24 metres away: `Beacon` (bright) and `Twin` (faded). Right: `Fall`, upright,
and `Water`, flat; their texture is a test picture whose every texel has its own
colour. Each label is made from the components the object got.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc surfaces --run` |
| In a browser | `./x web surfaces --run` |
| On a console | `./x ps2 surfaces --release --run` |
| Its checks | `./x pc surfaces --test`, `./x web surfaces --test`, `./x ps2 surfaces --release --test` |

### Controls

Nothing to steer: the program reads no button and no stick, so neither the controller
nor the PC's keys do anything. The level is shown without fog for eleven frames; then
the fog is inserted and stays. The water and the fall move all the time.

### Its assets

One file, `examples/surfaces/assets/levels/LVL_Surfaces.glb`: the level, as Blender
would export the collection `LVL_Surfaces` (9 objects, 48 triangles, and one 16 by 16
picture inside the file). It was not drawn in Blender: `examples/surfaces/make-assets.py`
writes it, so that the repository needs no modelling program to make it again, and so
that the values to play with are five named lines at the script's top:

From `examples/surfaces/make-assets.py`, lines 34-39:

```python
# --- What to change and see. After a change: run this script, then the example.
BLEND_OF_GLOW = "add"
BLEND_OF_SHADE = "subtract"
SCROLL_U_OF_WATER = 0.25  # widths of the texture a second
SCROLL_V_OF_FALL = -0.5  # heights of the texture a second; below zero: downwards
NO_FOG_OF_BEACON = 1
```

The objects, each with its mesh, its place and its custom properties:

From `examples/surfaces/make-assets.py`, lines 154-164:

```python
OBJECTS = [
    ("Wall", "Wall", (-2.75, 2.0, -8.0), {}),
    ("Glow", "Glow", (-3.7, 2.0, -7.0), {"Blend": BLEND_OF_GLOW}),
    ("Shade", "Shade", (-2.5, 2.0, -7.0), {"Blend": BLEND_OF_SHADE}),
    ("Plain", "Plain", (-1.3, 2.0, -7.0), {}),
    ("Water", "Water", (2.5, 0.05, -5.5), {"ScrollU": SCROLL_U_OF_WATER}),
    ("Fall", "Fall", (2.5, 1.5, -7.0), {"ScrollV": SCROLL_V_OF_FALL}),
    ("Beacon", "Post", (0.8, 0.0, -24.0), {"NoFog": NO_FOG_OF_BEACON}),
    ("Twin", "Post", (3.2, 0.0, -24.0), {}),
    ("Floor", "Floor", (0.0, 0.0, 0.0), {}),
]
```

and the script puts the properties where Blender's exporter puts them, in the glTF
node's `extras`:

From `examples/surfaces/make-assets.py`, lines 221-225:

```python
    for name, mesh, place, extras in OBJECTS:
        node = {"name": name, "mesh": mesh_number[mesh], "translation": list(place)}
        if extras:
            node["extras"] = extras
        nodes.append(node)
```

Other things the script does as Blender would: every material is an Emission shader (a
black base colour and the colour in "emissive"), which the converter turns into a baked
material, shown as it is with no light on it; the pane `Glow` has two materials (so it
is two drawn parts in the game); the floor is cut into pieces of 4 metres for the fog;
and the water's texture repeats both ways.

To change the level: edit the script, run `python3 examples/surfaces/make-assets.py`
(from anywhere), then run the example. The build turns the `.glb` into the scene file
the game loads (`tools/gltf2scene.py` prints `LVL_Surfaces.scn: 9 objects, 9 meshes, 48
triangles, 1 textures`). To make such a level in Blender instead, see
[Scenes from Blender](blender/in-the-game.md#scenes-from-blender).

### A tour of the source

`examples/surfaces/src/lib.rs`, in reading order.

**1. The `App`.**

From `examples/surfaces/src/lib.rs`, lines 117-127:

```rust
fn main() {
    println!("surfaces");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(MIST))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (script, labels))
        .add_systems(First, checks)
        .run();
}
```

The clear colour is the fog's colour, so far things melt into the background. `setup`
runs once; `script` and `labels` run every frame in `Update`; `checks` runs every frame
in `First`, where it sees the finished picture of the frame before. No system puts a
`Blend`, a `UvScroll` or a `NoFog` on anything.

**2. `setup`: load the level and spawn it.**

From `examples/surfaces/src/lib.rs`, lines 135-145:

```rust
    // The level: its objects arrive with the components their properties ask for.
    let level = scenes
        .load_level("Surfaces", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
    scenes.spawn(level, &mut commands);
    let place = |name: &str| {
        scenes
            .marker(level, name)
            .unwrap_or_else(|| panic!("the yard has no object called {name}"))
            .translation
    };
```

- `load_level("Surfaces", ...)` reads `levels/LVL_Surfaces` from the game's assets: its
  meshes go to `meshes`, its texture to the `display`.
- `scenes.spawn(level, &mut commands)` makes one entity per object, with the object's
  name (`Name`), its place (`Transform`), its mesh (`Mesh3d`) and, **from its custom
  properties, `Blend`, `UvScroll` and `NoFog`**. This one line is the whole use of the
  four properties.
- `scenes.marker(level, "Glow")` gives the place of an object by its name. The example
  asks for the place of every object and keeps them in a resource (`Yard`), so that the
  checks know where to look without a single coordinate written in the Rust code.

The rest of `setup` spawns the camera and the title.

**3. `script`: the fog, later.**

From `examples/surfaces/src/lib.rs`, lines 173-183:

```rust
fn script(mut commands: Commands, time: Res<Time>, mut story: ResMut<Story>) {
    let step = story.step;
    if step == FOG_ON {
        commands.insert_resource(Fog::new(MIST, START, END));
    }
    if step > WATCH_FROM && step <= DONE {
        story.seconds += time.delta_secs();
    }
    story.shown = Some(step);
    story.step += 1;
}
```

The fog is the game's, not the level's ([Fog by distance](effects/fog.md#fog-by-distance)): from 10
to 30 metres, switched on at frame 11 so that the panes and the posts can first be
looked at without it. The seconds are counted to know later how far the water must have
gone.

**4. Reading what the loader made.** One query sees every object with the three
components this example is about, each as "has it or not":

From `examples/surfaces/src/lib.rs`, lines 200-207:

```rust
type Surface<'a> = (
    Entity,
    &'a Name,
    &'a Mesh3d,
    Option<&'a Blend>,
    Option<&'a UvScroll>,
    Has<NoFog>,
);
```

`Option<&Blend>` is `Some(...)` for an entity that has a `Blend` and `None` for one
that has not; `Has<NoFog>` is true or false. The function `named(&objects, "Glow")`
finds the entity with that name and hands back what it carries.

**5. `labels`: what you see on screen.** Once, when the objects are there, it writes a
text at each, from its components:

From `examples/surfaces/src/lib.rs`, lines 250-255:

```rust
        let text = match named(&objects, name).2 {
            Some(Blend::Add) => "ADD",
            Some(Blend::Subtract) => "SUBTRACT",
            Some(Blend::Over) => "OVER",
            None => "PLAIN",
        };
```

From `examples/surfaces/src/lib.rs`, lines 265-268:

```rust
        let text = match named(&objects, name).3 {
            Some(scroll) => format!("SCROLL U {} V {}", scroll.speed.x, scroll.speed.y),
            None => String::from("NO SCROLL"),
        };
```

So a change in the level file shows in the labels without a change to the code: that is
the way to see what a property did.

**6. What plays by itself:** everything. The textures move by the engine's own job
([How it works](effects/moving-textures.md#how-it-works)); the fog comes at frame 11.

**7. `checks`** (only when run as a test). Three looks:

**Frame 10, no fog.** First the components: does each object carry what its property
asked for, and do the others carry nothing?

From `examples/surfaces/src/lib.rs`, lines 441-449:

```rust
      t.check(
          "objects without the properties got none of the components",
          plain_blend.is_none()
              && !named(&objects, "Twin").4
              && named(&objects, "Wall").3.is_none()
              && counts.0.iter().len() == 3
              && counts.1.iter().len() == 2
              && counts.2.iter().len() == 1,
      );
```

(Three `Blend`s: `Glow` is two drawn parts, and `Shade`. Two `UvScroll`s, one
`NoFog`.) Then the pixels of the panes, against the same formula as in `mixes`:

From `examples/surfaces/src/lib.rs`, lines 484-485:

```rust
      let shaded = mixed(Blend::Subtract, rgb(shade.color), 128, under);
      same("Shade is the wall minus its colour", yard.shade, shaded);
```

`shade.color` and `under` (the wall's colour) are read from the `Mesh3d`s that came
from the file, not from constants: the wall is (120, 90, 60), `Shade` is (50, 40, 30),
and the screen shows (70, 50, 30).

**Frame 20, in the fog.** `Twin` must be the mix the chip's fog formula gives for its
depth, and `Beacon` exactly what it was:

From `examples/surfaces/src/lib.rs`, lines 533-536:

```rust
      t.check(
          "Beacon, with NoFog, has exactly the colour it had without fog",
          beacon == clear.0,
      );
```

**Frames 24 to 120, every fourth: the moving textures.** The check knows each
`UvScroll`'s offset and works out which texel of the test picture must be under one
watched pixel:

From `examples/surfaces/src/lib.rs`, lines 330-335:

```rust
fn texel_under(watched: (u32, u32), offset: Vec2) -> Option<(u32, u32)> {
  let side = TEXELS as f32;
  let at = (Vec2::new(watched.0 as f32 + 0.5, watched.1 as f32 + 0.5) / side + offset) * side;
  let clear = |t: f32| (0.25..0.75).contains(&(t - (t as u32) as f32));
  (clear(at.x) && clear(at.y)).then_some((at.x as u32 % TEXELS, at.y as u32 % TEXELS))
}
```

The middle line is the whole rule of a moving texture: the pixel's own place in the
picture **plus the offset**. It then reads the pixel from the screen (the texel's red
is its column, its green its row) and compares. At the end it also compares how far
each offset went with speed × seconds.

### What it checks

21 checks in a run on a PC (`./x pc surfaces --test`); the program prints each with `ok`
or `FAIL`:

- Blend = add: both drawn parts of Glow (one a material) carry Blend::Add
- Blend = subtract: Shade carries Blend::Subtract
- ScrollU = 0.25: Water carries a UvScroll with that speed across and none down
- ScrollV = -0.5: Fall carries a UvScroll with that speed down and none across
- NoFog = 1: Beacon carries NoFog
- objects without the properties got none of the components
- the water's texture came with the level and repeats
- the wall is its own colour above the panes
- the left half of Glow is the wall plus its colour
- the right half of Glow is the wall plus its other colour
- Shade is the wall minus its colour
- Plain, with no Blend, covers the wall with its own colour
- so the added pane is brighter than the wall and the subtracted one darker
- without fog Beacon and Twin both show the post's own colour
- in the fog Twin has faded: its own colour and the fog's, mixed by its distance
- Beacon, with NoFog, has exactly the colour it had without fog
- the water's texture went across by ScrollU times the seconds, and not down
- the fall's texture went down by ScrollV times the seconds, and not across
- on screen the water shows the texel its offset says, column after column
- on screen the fall shows the texel its offset says, row after row
- a hundred frames into the fog Beacon still has its colour, and Twin has not

The source has 17 `.check(` calls: one of them, inside the helper `same`, runs five
times.

What they prove:

- **The first five**: each property became its component, with its value: `add` and
  `subtract` as the two modes, on *every* drawn part of an object with two materials;
  `ScrollU` as the u of the speed and `ScrollV` as its v, the other left at 0; `NoFog`
  as the component.
- **Objects without the properties got none**: the loader adds nothing by itself; the
  counts (3, 2, 1) show that no other entity got one either.
- **The water's texture came with the level and repeats**: the picture inside the
  `.glb` arrived, with repeat on, on an unlit material: what a moving texture needs.
- **The six about the panes**: the pixels are exactly the blend formula's: the wall
  untouched, each half of `Glow` the wall plus that half's colour, `Shade` the wall
  minus its colour, `Plain` its own colour. So the property changes the picture, not
  only the component.
- **The three about the posts**: without fog both posts are the same; in the fog `Twin`
  is the chip's mix for its depth and `Beacon` is unchanged to the last bit.
- **The four about the textures**: the offsets went exactly speed × seconds (so the
  property's number is turns a second), the water only in u and the fall only in v; and
  on screen the watched pixel showed the texel the offset says at every look, through at
  least four different columns (or rows). The fall's check is the one that proves that
  a negative `ScrollV` moves an upright picture **down**.
- **The last one**: a hundred frames later nothing has drifted.

The program prints no checksum of its picture: the water moves by real time, so the
picture differs from run to run.

### Ideas to change

The first rows are edits to `examples/surfaces/make-assets.py` (then run the script,
then the example); the last is an edit to `examples/surfaces/src/lib.rs`.
`git checkout examples/surfaces` puts everything back. More are under each property's
"Try changing".

| Change | What happens |
|---|---|
| `BLEND_OF_SHADE = "add"` | The shade pane turns bright: its pixel is (170, 130, 90) instead of (70, 50, 30), and its label reads `ADD`. "Blend = subtract: Shade carries Blend::Subtract" and "Shade is the wall minus its colour" fail |
| `SCROLL_U_OF_WATER = 1.0` | The water runs four times as fast (1.92 turns in 1.92 seconds). The two checks that compare with the Rust constant fail ("ScrollU = 0.25: Water carries ..." and "the water's texture went across by ScrollU times the seconds, and not down"); change `SCROLL_U_OF_WATER` in `src/lib.rs` too and they pass |
| `SCROLL_V_OF_FALL = 0.5` | The waterfall flows up. "ScrollV = -0.5: Fall carries ..." and "the fall's texture went down by ScrollV times the seconds, and not across" fail |
| `{"NoFog": NO_FOG_OF_BEACON}` becomes `{}` | `Beacon` fades like `Twin` and is labelled `FOGGED`. 17 passed, 4 failed (listed under [the `NoFog` property](effects/fog.md#the-nofog-property)) |
| `NO_FOG_OF_BEACON = 0` | Nothing: 0 is still on. All 21 checks pass |
| In `src/lib.rs`: `const END: f32 = 30.0;` becomes `22.0` | The fog ends before the posts: `Twin` is exactly the fog's colour, (168, 178, 190); `Beacon` is unchanged. Only "in the fog Twin has faded: its own colour and the fog's, mixed by its distance" fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 166 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/levels/LVL_Surfaces.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 120 |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 131 |
| [`LVL_<Name>` collections](blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Surfaces.glb` |
| [Marker names: `<name>`, `<name>.001`, `<name>.002`](blender/names.md#marker-names-name-name001-name002) | `.marker` at `src/lib.rs` line 142 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 351 |
| [Blend modes: glow and shade](effects/blend-modes.md) | `Blend` at `src/lib.rs` line 204 |
| [The `Blend` property](effects/blend-modes.md#the-blend-property) | `"Blend"` at `make-assets.py` line 156 |
| [Fog by distance](effects/fog.md) | `Fog` at `src/lib.rs` line 176; `NoFog` at line 206 |
| [The `NoFog` property](effects/fog.md#the-nofog-property) | `"NoFog"` at `make-assets.py` line 161 |
| [Textures that move](effects/moving-textures.md) | `UvScroll` at `src/lib.rs` line 205 |
| [The `ScrollU` property](effects/moving-textures.md#the-scrollu-property) | `"ScrollU"` at `make-assets.py` line 159 |
| [The `ScrollV` property](effects/moving-textures.md#the-scrollv-property) | `"ScrollV"` at `make-assets.py` line 160 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 358 |
| [Markers and templates](levels/placing.md#markers-and-templates) | `.marker` at `src/lib.rs` line 142 |
| [Baked light](lighting.md#baked-light) | `.unlit` at `src/lib.rs` line 452; `"emissiveFactor"` at `make-assets.py` line 214 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 203; `Camera3d` at line 157 |
| [Materials](models/materials.md) | `.unlit` at `src/lib.rs` line 452 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 102 |

- **Engine types:** [`Blend`](reference.md#blend), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`Fog`](reference.md#fog),
  [`FrameStats`](reference.md#framestats), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`NoFog`](reference.md#nofog),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Scenes`](reference.md#scenes),
  [`Text`](reference.md#text), [`UvScroll`](reference.md#uvscroll). Crates: `ps2-rt`,
  `ps2-gs`, `bevy_ps2`.

### Console status

Not run on a console yet. The console build links and its program uses 2000 KiB of the
console's memory (the build's size check allows 4096 KiB). Adding, taking away, fog and moving
textures have passed there in other examples (`mixes`, `fog`, `mist`); made from Blender's
properties, as here, they have not. The pictures and the numbers here are the software
model's.

### Files

- `examples/surfaces/src/lib.rs`: the program (`src/main.rs` starts it)
- `examples/surfaces/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/surfaces/assets/`: what the game reads by name; `levels/`: `LVL_Surfaces.glb`

### See also

- [`mixes`](effects/blend-modes.md#the-mixes-example): the blend modes from code, on rectangles and sprites
  too.
- [`mist`](effects/fog.md#the-mist-example): fog, `NoFog` and a moving texture from code.
- [Properties in Blender, components in the game](blender-properties.md): every
  property the engine understands, and how to make your own become components.
- [The examples' gallery](gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [Particles](particles.md): sparks, fire and dust, which are added to the picture.
- [Light, shadows and sky](lighting.md): the sky whose horizon the fog joins, baked
  light (`unlit`), and coloured lights.
- [Models, materials and copies](models.md): `Mesh3d`, textures, `AlphaMode` and see-through
  meshes.
- [2D games](2d.md): the 2D things a `Blend` can sit beside.
- [From Blender to the PS2](BLENDER.md) and
  [Properties in Blender, components in the game](blender-properties.md): exporting a
  level and its custom properties.
- [Distances: load, spawn, draw](distances.md): fog that ends just inside the draw
  distance hides its edge.
- [The measuring examples](measuring.md): `blends` and `vu1test`, the runs this chapter
  still waits for.
- [Reference](reference.md): [`Fog`](reference.md#fog), [`NoFog`](reference.md#nofog),
  [`UvScroll`](reference.md#uvscroll), [`Blend`](reference.md#blend).
