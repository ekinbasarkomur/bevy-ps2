# Blob shadows and a sky

Two cheap things that finish a lit scene: a soft dark disc under whatever moves, and a
background of three colours (or a picture) behind everything.

## Blob shadows

Nothing in this engine casts a real shadow. Without one, a ball over a floor looks as if
it floats, and you cannot tell how high it is. A **blob shadow** is a soft, round, dark
patch on the ground under an entity: the cheapest shadow there is, and enough to make a
moving thing sit in the world. It lies on the floor straight below, tilts with a slope
and fades as the thing rises.

### A shadow under a thing

Add a [`BlobShadow`](../reference.md#blobshadow) to the entity; the number is the patch's
radius in metres:

From `examples/dusk/src/lib.rs`, lines 120-134:

```rust
    // What moves is lit at run time and has a shadow.
    let ball = meshes.add(Mesh::sphere(BALL, 8, 12));
    commands.spawn((
        Ball,
        Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
        BlobShadow::new(0.6),
        Transform::default(),
    ));
    let cube = meshes.add(Mesh::cube(0.9));
    commands.spawn((
        Crate,
        Mesh3d::new(cube, Color(235, 235, 235)),
        BlobShadow::new(0.9),
        Transform::from_translation(CRATE),
    ));
```

- `Mesh::sphere(BALL, 8, 12)` is a ball of radius 0.45 m; `.smooth()` shades it round.
  It is not baked, so the coloured lights light it.
- `BlobShadow::new(0.6)` gives it a shadow a little wider than itself. Nothing else is
  needed: every frame the engine looks for the floor under the entity and draws the
  patch there.
- The crate hovers and turns, and has a wider shadow, `0.9`.
- `Ball` and `Crate` are the example's own markers, so that its systems can find and
  move the two.

**Which floor.** The floor is the one found straight below the entity in the collision
of the levels loaded with `Scenes::load_level`: the level's `COL_` collection
([Level collision from Blender](../collision.md#level-collision-from-blender)). In `dusk`
that is the paving, the platform and the ramp, so the shadow climbs the ramp with the
ball and lies on the platform. A floor up to 0.3 m above the entity's own position
still counts as under it. Over a hole there is no shadow.

**How dark.** The middle of the patch is black mixed over the picture by
`darkness` (0 nothing, 255 black; 150 to start with), and it fades to nothing at the
rim. The higher the entity is over its floor, the fainter the whole patch: at `reach`
metres (4 to start with) it has faded away. The height is measured from the entity's
`Transform`, so a ball whose middle is 0.45 m over the floor has already lost a ninth
of its shadow at rest (function `collect_shadows` in `crates/bevy_ps2/src/render3d.rs`).

**A game without a level** gives the floor's height itself, as `mist` does for its last
post:

From `examples/mist/src/lib.rs`, lines 154-160:

```rust
        if i == POSTS.len() - 1 {
            entity.insert(BlobShadow {
                ground: Some(0.0),
                reach: 100.0,
                ..BlobShadow::new(1.2)
            });
        }
```

`ground: Some(0.0)` is a flat floor at height 0; `..BlobShadow::new(1.2)` fills in the
other fields. `darkness` and `reach` are set the same way.

**A level made in code** can hand its floor to the shadows too. `lantern` collects the
top of each of its boxes as two triangles and registers them as a level's collision:

From `examples/lantern/src/lib.rs`, lines 269-270:

```rust
    // Blob shadows find their ground in the collision of the levels there are.
    story.level = Some(scenes.add_collision(Collision::from_triangles(floors)));
```

### A shadow that follows the ground

The plain patch is flat. At the rim of a platform it sticks out into the air, and on
stairs it cuts through the steps. For things that walk such places, ask for a shadow
laid over the ground point by point:

From `examples/lantern/src/lib.rs`, lines 280-291:

```rust
    let ball = meshes.add(Mesh::sphere(BALL, 8, 12));
    commands.spawn((
        Ball,
        Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
        // Laid over the ground point by point: cut at a ledge, in pieces down a stair.
        BlobShadow {
            darkness: 255,
            reach: SHADOW_REACH,
            ..BlobShadow::new(SHADOW).fitted()
        },
        Transform::default(),
    ));
```

`BlobShadow::new(SHADOW).fitted()` is all it takes; the example also makes the shadow
black (`darkness: 255`) and short (`reach` 2 m), so that its checks can read it.

**Not run on a console yet.** A fitted shadow looks the floor up under eight points of
its rim as well, and twice more along each of those eight spokes that has left the
floor under the middle. Then:

- on a change of slope (the foot of a ramp) it runs on across the crease;
- at a ledge it is cut off, and nothing hangs over the drop;
- on stairs it lies on each tread in a piece of its own, fainter the lower the tread;
  ground farther below the entity than `reach` gets none.

![A white ball stands at the right edge of a platform; its black shadow lies on the platform and stops at the edge](../images/lighting/lantern-ledge.png)
*`lantern` as it is, frame 80: the fitted shadow is cut off at the platform's edge.*

![The same picture with a flat shadow: a small dark patch hangs in the air just past the platform's edge](../images/lighting/lantern-ledge-flat.png)
*The same frame with `.fitted()` taken out: the flat patch hangs in the air past the
ledge.*

What it cannot see: anything narrower than a quarter of its radius, and the exact line
of an edge. The shadow stops up to a quarter of its radius short of a ledge, and a
thing standing nearer to an edge than that loses the half of its shadow on that side.
Under a step down, the lower piece starts hidden under the upper floor, which must be
solid there. With a `ground` given, `fitted` does nothing: that floor is flat anyway.

### Settings and defaults

| Setting | Default (`BlobShadow::new(radius)`) | What it is |
|---|---|---|
| `radius` | | The patch's radius in metres |
| `darkness` | 150 | How dark its middle is: 0 nothing, 255 black. It fades to nothing at the rim |
| `reach` | 4 | The height above the ground, in metres, at which the shadow has faded away |
| `ground` | `None` | `None`: the floor is found in the level's collision. `Some(height)`: a flat floor at that height |
| `fitted` (`.fitted()`) | `false` | Lay the patch over the ground point by point: stairs, ledges, a change of slope. Does nothing with a `ground` given |

There is no Blender custom property for this: it is set in code. The floor it lies on
is the level's [`COL_<Name>`](../blender/names.md#col_name-collections) collection.

### Try changing

Edits to `examples/dusk/src/lib.rs` (the first four) and to
`examples/lantern/src/lib.rs`. `./x pc dusk --run` to look, `./x pc dusk --test` for the
checks, `git checkout examples/dusk` to put it back.

| Change | What you see | What the checks report |
|---|---|---|
| `dusk`: delete the ball's `BlobShadow::new(0.6),` | The ball has no shadow and seems to float | 3 FAIL: "two things have a shadow", "the ball's shadow darkened the paving under it", "the shadow lies on the platform when the ball is over it"; 20 pass |
| `dusk`: `BlobShadow::new(0.6)` to `BlobShadow { ground: Some(0.0), ..BlobShadow::new(0.6) }` | The shadow stays at the paving's height. When the ball is over the platform, its shadow is inside the platform and cannot be seen | 1 FAIL: "the shadow lies on the platform when the ball is over it"; 22 pass |
| `dusk`: to `BlobShadow { reach: 0.5, ..BlobShadow::new(0.6) }` | The shadow shows only while the ball is near the floor and is gone for most of each bounce | 2 FAIL: "the ball's shadow darkened the paving under it", "the shadow lies on the platform when the ball is over it"; 21 pass |
| `dusk`: to `BlobShadow { darkness: 255, ..BlobShadow::new(0.6) }` | A darker shadow, black in the middle | all 23 checks still pass |
| `dusk`: `const BOUNCE: f32 = 0.7;` to `3.0` | The ball bounces high, and its shadow fades nearly away at the top | the same 2 FAIL as with `reach: 0.5` |
| `lantern`: `..BlobShadow::new(SHADOW).fitted()` to `..BlobShadow::new(SHADOW)` | The flat patch: it hangs in the air past the ledge and cuts through the stairs (the picture above) | 2 FAIL: "nothing of it hangs in the air past the ledge", "and on the next tread down, as a piece of its own"; 22 pass |
| `lantern`: `const SHADOW_REACH: f32 = 2.0;` to `4.0` | The floor 2.3 m under the ledge is now within reach and gets a faint piece of the shadow | 1 FAIL: "and the floor far below gets none"; 23 pass |
| `lantern`: the shadow's `darkness: 255,` to `150` | A grey shadow instead of a black one | all 24 checks still pass |

### Common mistakes

- **No shadow at all**: there is no floor under the entity. The level has no `COL_`
  collection, or the level was not loaded with `Scenes::load_level`, or the entity is
  over a hole or beside the level. In a game without a level, set `ground`.
- **The shadow is on the floor under a platform, not on the platform**: the platform is
  not in the collision, or `ground: Some(height)` is set, which is always that one flat
  height.
- **The shadow disappears when the thing jumps**: it is higher over its floor than
  `reach`. Raise `reach`.
- **Half the shadow hangs in the air at an edge, or cuts through steps**: that is the
  plain patch. Use `.fitted()` on the few things that walk there.
- **A fitted shadow ends before the edge**: it stops up to a quarter of its radius
  short. A smaller radius brings it nearer.
- **The shadow does not point away from the sun**: it never does. It is always round
  and always straight below.
- **A program that builds a `BlobShadow` field by field does not compile**: it lacks the
  field `fitted`. End the list with `..BlobShadow::new(radius)`.

### Used in

Every example in which `BlobShadow` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `BlobShadow` at `examples/draw-distance/src/lib.rs` line 243 | A shadow that goes with its crate when the crate is out of range |
| [`dusk`](examples.md#the-dusk-example) | `BlobShadow` at `examples/dusk/src/lib.rs` line 125 | A ball and a crate with plain shadows on the paving, the ramp and the platform of a Blender level |
| [`gleamway`](../examples/gleamway.md) | `BlobShadow` at `examples/gleamway/src/world.rs` line 345 | The player's character has a plain shadow of 0.45 m on the level's floor |
| [`lantern`](examples.md#the-lantern-example) | `BlobShadow` at `examples/lantern/src/lib.rs` line 285 | A fitted, black shadow that is cut off at a ledge and lies on two treads of a stair |
| [`mist`](../effects/fog.md#the-mist-example) | `BlobShadow` at `examples/mist/src/lib.rs` line 155 | A shadow on a floor given by hand (`ground: Some(0.0)`), to check that fog fades a shadow with its ground |

### What it costs

- Console status: the plain shadow is **run on a real PlayStation 2** (`dusk`). The
  fitted shadow is **built for the console, not run on one yet**.
- A plain shadow is one floor look-up and twelve see-through triangles on the main CPU;
  the first one in a frame makes the vector unit finish its queue early, because what a
  shadow falls on must be on screen first. A dozen are cheap, hundreds are not what
  this is for.
- A fitted shadow is 9 floor look-ups on open ground and up to 25 at an edge, against
  1. On open ground it draws 8 triangles instead of 12. That is why it is a setting and
  not the default. Give it to the player and a few things near the camera, and leave
  the plain shadow on the rest.
- Its work is a job put on the engine's list when the first `BlobShadow` appears: a
  game without one has no code for it.

On a PC, in `lantern`'s level (10 collision triangles), finding the ground for all
shadows took, per frame (`FrameStats::profile`'s `collect_micros`, which is about 1 µs
with no shadow at all):

| Shadows | flat | fitted |
|---|---|---|
| 1 | 1 µs | 3 µs |
| 10 | 1 µs | 10 µs |
| 50 | 3 µs | 28 µs |

A console is some fifty to a hundred times slower at this (an estimate, not a
measurement), and a look-up costs more in a level with more collision triangles to a
4 m square; the console's own numbers are still to be measured.

## A sky

Without a sky, the background is one colour: the
[`ClearColor`](../reference.md#clearcolor). A `Sky` paints the background in three colours
instead: overhead, at the horizon, and below it (seen where the level ends). A
`SkyPicture` adds a wide strip of hills, clouds or a skyline over them.

### Three colours

From `examples/dusk/src/lib.rs`, lines 40-43:

```rust
const NIGHT: Color = Color(30, 28, 58);
/// The sky: night overhead, the last light at the horizon, dark land below it.
const GLOW: Color = Color(230, 120, 70);
const LAND: Color = Color(24, 20, 30);
```

From `examples/dusk/src/lib.rs`, lines 97-98:

```rust
        .insert_resource(ClearColor(NIGHT))
        .insert_resource(Sky::new(NIGHT, GLOW, LAND))
```

`Sky::new(top, horizon, below)`: night blue overhead, the last orange at the horizon,
dark land below it. Insert the resource and the sky is there; remove it and the
`ClearColor` is back.

The colours follow the horizon as the camera looks up and down, and stay level when the
camera rolls. Where each colour is (function `draw_sky` in
`crates/bevy_ps2/src/render3d.rs`):

```text
straight up     ┐
                │  top
30° above       ┘
about 12° above    40 % of the way from horizon to top
the horizon        horizon
about 7° below  ┐
                │  below
straight down   ┘
```

Between two of these heights the colour blends smoothly. A camera that looks a little
down, as most do, sees mostly the band around the horizon: pick the `horizon` colour
for the mood. Blender's world background is not exported; pick the three colours to
match yours.

With [fog](../effects/fog.md) in the horizon's colour, the far end of a level
fades into the sky instead of ending at an edge.

### A picture as the sky

**Not run on a console yet.** Hills, clouds, a skyline: a wide strip drawn over the
sky's colours, which slides sideways as the camera turns and comes round again.

1. Draw a strip whose left and right edges fit together, 256 texels wide and 64 or 128
   high, with at most 256 colours. (A **texel** is one dot of a texture.) Leave
   transparent what should show the `Sky`'s colours (the air above the hills). Put its
   horizon at its bottom edge.
2. Put it in `assets/` as a PNG (the build makes a `.qoi` of it), load it with
   `display.load_image_asset("hills.qoi")`, and insert the resource
   `SkyPicture::new(texture)`.

`lantern` has no files, so it works its picture out texel by texel and loads that; the
rest is the same:

From `examples/lantern/src/lib.rs`, lines 221-236:

```rust
    // The sky picture. At most 256 colours, so it is stored with a palette.
    let free = display.free_texture_kb();
    let pixels = (0..PICTURE.0 * PICTURE.1)
        .map(|i| texel(i % PICTURE.0, i / PICTURE.0))
        .collect();
    let picture = display.load_image(&Image {
        width: PICTURE.0,
        height: PICTURE.1,
        pixels,
    });
    story.picture_kb = free - display.free_texture_kb();
    commands.insert_resource(SkyPicture {
        scale: SCALE,
        repeats: Some(REPEATS),
        ..SkyPicture::new(picture)
    });
```

- `display.load_image(&Image { .. })` copies a picture into video memory and gives back
  its handle. With at most 256 different colours it is stored with a **palette** (a
  table of colours; each texel keeps a number), which takes a quarter of the memory.
- `free_texture_kb()` before and after measures what the picture took: 17 KB for these
  256x64 texels. The example checks that number.
- `SkyPicture::new(picture)` draws it at two screen pixels a texel, with its bottom
  edge on the horizon, as many times round as comes nearest to the speed the world
  itself turns at (five times for 256 texels and a 60° camera). The example writes
  `scale` and `repeats` out, with the same values, because its script needs them.

For a picture from a file, the load is one line. This is how `assets` loads the bark of
its tree; a sky picture is loaded the same way, and the handle goes into
`SkyPicture::new`:

From `examples/assets/src/lib.rs`, line 54:

```rust
    let bark = display.load_image_asset("tree.qoi");
```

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
- **Where it starts.** Looking along −z, the middle of the picture is in the middle of
  the screen.
- **Order.** It is drawn before anything 3D, without depth, over the `Sky` (or the
  `ClearColor`): two or three sprites. Nothing lights it, and fog does not fade it.
- From Blender: nothing. The world background is not exported.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Sky::top` | | Straight overhead, and everything higher than 30° above the horizon |
| `Sky::horizon` | | At the horizon. Most of what a camera that looks a little down sees: pick it for the mood |
| `Sky::below` | | From a little under the horizon downwards |
| `SkyPicture::texture` | | The strip; its left and right edges should fit together. Transparent texels show the sky's colours |
| `SkyPicture::scale` | 2 | Screen pixels per texel, a whole number (0 counts as 1) |
| `SkyPicture::repeats` | `None` | How many times the picture is seen in a full turn. `None`: the whole number nearest the speed the world turns at (5 for 256 texels at scale 2 and a 60° camera) |
| `SkyPicture::horizon` | `None` | The row of the picture, in texels from its top, that lies on the horizon. `None`: its bottom edge |

There is no Blender custom property for this: both are set in code.

### Try changing

Edits to `examples/dusk/src/lib.rs` (the first two) and to
`examples/lantern/src/lib.rs`.

| Change | What you see | What the checks report |
|---|---|---|
| `dusk`: delete `.insert_resource(Sky::new(NIGHT, GLOW, LAND))` | The background is the `ClearColor` alone: one night blue from top to bottom | 2 FAIL: "the sky glows at the horizon", "and turns to night above it"; 21 pass |
| `dusk`: `Sky::new(NIGHT, GLOW, LAND)` to `Sky::new(GLOW, NIGHT, LAND)` | The colours change places: orange overhead, night at the horizon | the same 2 FAIL; 21 pass |
| `lantern`: `scale: SCALE,` to `scale: 1,` | The strip is half as high and half as wide on screen, and more copies of it stand side by side | 4 FAIL: "every solid texel is on screen exactly, two pixels to a texel", "the middle of the picture is in the middle of the screen", "between the stars the sky's own colours show through", "turning the camera slides the picture by whole pixels"; 20 pass |
| `lantern`: add `horizon: Some(40),` beside `repeats` | Row 40 of the picture lies on the horizon instead of its bottom edge (row 64): the hills sink by 48 pixels | 2 FAIL: "every solid texel is on screen exactly, two pixels to a texel", "the middle of the picture is in the middle of the screen"; 22 pass |
| `lantern`: `const REPEATS: u32 = 5;` to `2` | The picture comes round twice in a full turn: 1024 pixels a turn against the world's 2612, so the sky slides more slowly than the level | all 24 checks still pass (the script and the checks use the constant) |

![The dusk yard under one flat dark blue background](../images/lighting/dusk-no-sky.png)
*`dusk` without its `Sky` (the first row): the `ClearColor` alone.*

![The dusk yard under a sky that is orange at the top and dark at the horizon](../images/lighting/dusk-sky-swapped.png)
*`dusk` with the first two colours changed over (the second row).*

![The lantern example with a strip of hills and stars half as high, repeated more often across the screen](../images/lighting/lantern-sky-scale-1.png)
*`lantern` with `scale: 1` (the third row): one screen pixel to a texel.*

### Common mistakes

- **A hard line where the level ends**: the `below` colour, the `ClearColor` and the
  fog's colour are three different ones. Take them from the same constants.
- **The sky picture shimmers as the camera turns**: `scale` is not what the picture was
  drawn for, or the picture is drawn by something else than `SkyPicture`. The resource
  moves it by whole pixels.
- **A seam runs down the sky**: the strip's left and right edges do not fit together.
- **The hills float over the horizon or sink under it**: the picture's horizon is not
  its bottom edge. Set `horizon` to the row that should lie on the horizon.
- **The sky turns faster or slower than the level**: `repeats` was set by hand. Leave it
  `None`, or pick a width for which `repeats x width x scale` is near 2612.
- **The picture is a block of solid colour where air should be**: those texels are not
  transparent. Only texels with alpha 0 show the `Sky` through.
- **Video memory runs out**: the picture has more than 256 colours and is stored at four
  times the size. `tools/img2qoi.py` reduces a picture to 256.

### Used in

Every example in which `Sky` or `SkyPicture` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `Sky` at `examples/city/src/lib.rs` line 203 | A sky whose lower colour is the fog's |
| [`dusk`](examples.md#the-dusk-example) | `Sky` at `examples/dusk/src/lib.rs` line 98 | Night blue overhead, the last orange at the horizon, dark land below |
| [`lantern`](examples.md#the-lantern-example) | `Sky` at `examples/lantern/src/lib.rs` line 129; `SkyPicture` at line 232 | A night sky with a 256x64 strip of hills, stars and a tower over it, which comes round five times in a full turn |
| [`mist`](../effects/fog.md#the-mist-example) | `Sky` at `examples/mist/src/lib.rs` line 112 | A sky whose horizon and lower colour are the fog's colour, so that the level's far end joins it |

### What it costs

- Console status: the `Sky` is **run on a real PlayStation 2** (`dusk`), with the same
  pixels as on a PC. The `SkyPicture` is **built for the console, not run on one yet**.
- The sky is five shaded bands drawn first, without depth: ten triangles, whatever the
  level. The picture is two or three sprites.
- A picture takes video memory: with a palette, 256x64 is 17 KB, 256x128 33 KB,
  512x128 65 KB; without a palette four times that.
- The picture is a flat strip, not a sky box: it turns at one speed across the screen.
- The horizon stays level when the camera rolls. Nothing lights the sky, and
  [fog](../effects/fog.md) does not fade it.
- Each is a job put on the engine's list when the resource is first inserted: a game
  without them has none of their code.
