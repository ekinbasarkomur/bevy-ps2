# Materials

A **material** is how a surface looks: its colour, the picture on it, whether it is
shaded smoothly, whether you can see through it. Many engines have a separate material
type. This one does not: how a mesh looks is set by the fields of its `Mesh3d`, and a
material made in Blender arrives as these same fields. So there is nothing to switch
on: set a field.

![Three balls: a green one whose faces show, a green one shaded smoothly, one wrapped in bands of colour; under them a signpost with a cream board](../images/examples/models.png)
*The `models` example: one ball mesh drawn three times with three materials, and a
signpost whose parts keep their own colours.*

## Colour, smooth shading and a texture

`models` draws the same ball three times:

From `examples/models/src/lib.rs`, lines 89-106:

```rust
    // Left: flat-shaded ball (each face one colour). Middle: the same ball, smooth. Right: textured.
    commands.spawn((
        Mesh3d::new(ball, Color(90, 200, 120)),
        Transform::from_xyz(-4.0, 1.2, 0.0),
        Spin(0.01),
    ));
    commands.spawn((
        Mesh3d::new(ball, Color(90, 200, 120)).smooth(),
        Transform::from_xyz(0.0, 1.2, 0.0),
        Spin(0.01),
    ));
    commands.spawn((
        Mesh3d::new(ball, Color(255, 255, 255))
            .smooth()
            .textured(texture),
        Transform::from_xyz(4.0, 1.2, 0.0),
        Spin(0.02),
    ));
```

- `Mesh3d::new(ball, color)` is **flat-shaded**: each triangle is lit as a whole, so
  each face is one colour and the ball looks cut like a gem.
- `.smooth()` lights each *corner* instead, using the average direction of the faces
  around it, and the graphics chip blends between the corners. The same 288 triangles
  now look round. It costs the same. Use it for round things and not for boxes: a
  smooth cube has no face that points straight anywhere, so no face is fully lit.
- `.textured(texture)` wraps a picture over the mesh. The mesh must have **texture
  coordinates** (two numbers per corner, called u and v, that say where the corner
  falls in the picture; [glossary](../glossary.md)). `Mesh::sphere` has them, a model
  from Blender or an OBJ file has them if it was unwrapped there, and `Mesh::cube` has
  none.
- The colour is **multiplied** with the texture: white, `Color(255, 255, 255)`, shows
  the picture as it is, and any other colour tints it.

The texture of `models` is made in code, as a list of pixels handed to
`display.load_texture`:

From `examples/models/src/lib.rs`, lines 43-61:

```rust
/// A 64x32 picture to wrap around a ball: horizontal bands of colour with a row of dots.
fn bands() -> Vec<u32> {
    let pixel = |r: u32, g: u32, b: u32| r | g << 8 | b << 16 | 0x80 << 24;
    let mut pixels = Vec::with_capacity(64 * 32);
    for y in 0..32u32 {
        for x in 0..64u32 {
            let band = match y / 4 {
                0 | 7 => pixel(235, 235, 245),
                1 | 6 => pixel(60, 120, 220),
                2 | 5 => pixel(250, 190, 60),
                _ => pixel(220, 70, 60),
            };
            // A dot every 8 texels along the middle.
            let dot = (12..20).contains(&y) && (x % 8 >= 2 && x % 8 < 6) && (14..18).contains(&y);
            pixels.push(if dot { pixel(250, 250, 250) } else { band });
        }
    }
    pixels
}
```

From `examples/models/src/lib.rs`, line 65:

```rust
    let texture = display.load_texture(64, 32, &bands());
```

A pixel is red, green, blue and **alpha** (how solid it is) in one number; on this
console an alpha of `0x80` means fully solid and 0 means clear. Width and height must
be powers of two, up to 256. A game normally loads its pictures from files instead:
`display.load_image_asset("tree.qoi")`, as [`assets`](../assets.md#the-assets-example)
does.

## A colour per part, or per corner

A mesh can carry colours of its own, which are multiplied with the `Mesh3d`'s colour
too. `Mesh::merged` (quoted under [Shapes](../models.md#shapes)) gives each part its colour by
giving every triangle of that part one. You can set them yourself with
`with_face_colors`: one colour per triangle. `lantern` shades the six sides of a box by
hand that way:

From `examples/lantern/src/lib.rs`, lines 195-199:

```rust
    let colours = faces.iter().flat_map(|face| [*face, *face]).collect();
    let mesh = meshes.add(Mesh::cuboid(high - low).with_face_colors(colours));
    let mut part = Mesh3d::new(mesh, Color(255, 255, 255));
    part.unlit = true;
    commands.spawn((part, Transform::from_translation((low + high) / 2.0)));
```

A box is two triangles a face, hence each colour twice. `with_corner_colors` takes one
colour per point instead and the chip blends between them: that is what vertex
painting in Blender becomes. No example calls it from code; the props of
[`gallery`](../examples/gallery.md) bring painted corners from Blender.

## No light at all

`unlit = true` shows the colours and the texture exactly as they are: the `Light` is
ignored. It is for things that shine by themselves (a lamp, a screen, a sky), for
checks that must read an exact colour, and above all for **baked light**: shading
painted into the mesh's colours ahead of time, as `lantern` does just above with its
six shades. [Light, shadows and sky](../lighting.md) explains baking. Several examples
keep a small helper for it:

From `examples/embers/src/lib.rs`, lines 201-206:

```rust
/// A mesh shown in exactly its own colour: no light on it.
fn unlit(mesh: MeshId, color: Color) -> Mesh3d {
    let mut part = Mesh3d::new(mesh, color);
    part.unlit = true;
    part
}
```

## Glass, cut-outs and both sides

Three fields decide what the alpha of a mesh does and which of its triangles are drawn.

`alpha_mode` is an [`AlphaMode`](../reference.md#alphamode):

- `AlphaMode::Opaque` (the default): alpha is ignored and every pixel is solid.
- `AlphaMode::Cutout(threshold)`: pixels of the texture whose alpha is below the
  threshold (0 to 255) are left out and the rest are solid. For shapes cut out of a
  picture: leaves, fences, hair. It costs almost nothing.
- `AlphaMode::Blend`: every pixel is mixed over what is behind it, by the texture's
  alpha times `opacity`. For glass, water, smoke.

`opacity` (0 to 255) is how solid the mesh is; it only matters with `AlphaMode::Blend`
(or beside a [`Blend`](../effects/blend-modes.md#blend-modes-glow-and-shade) component). A pane of
glass in `embers` is two more lines on an ordinary mesh:

From `examples/embers/src/lib.rs`, lines 237-240:

```rust
    let mut glass = unlit(pane, GLASS);
    glass.alpha_mode = AlphaMode::Blend;
    glass.opacity = 128;
    commands.spawn((glass, Transform::from_translation(GLASS_AT)));
```

`double_sided = true` draws triangles seen from behind too. Normally they are skipped,
which is right for anything closed (you never see the inside of a box) and wrong for
anything without thickness: a leaf, a cloth, a ramp made of one sheet:

From `examples/bumps/src/lib.rs`, lines 283-286:

```rust
    let ramp = meshes.add(Mesh::new(RAMP.to_vec(), RAMP_TRIANGLES.to_vec()));
    let mut ramp = Mesh3d::new(ramp, Color(190, 170, 120));
    ramp.double_sided = true;
    commands.spawn((ramp, Transform::IDENTITY));
```

See-through meshes need care that solid ones do not. A solid mesh writes its depth, so
the order of drawing does not matter. A see-through one must be drawn *after*
everything behind it, so the engine sorts all `AlphaMode::Blend` meshes and draws them
last, the farthest first. That works per mesh, not per triangle: two large see-through
meshes that pass through each other cannot both be right. Keep them few, small on
screen, and apart.

`repeat` (true by default) says what happens to texture coordinates outside 0..1:
the picture tiles, which is what 3D programs expect and what a brick wall needs; with
`false` it stops at its edge.

## The Blender side

In Blender a material is set up with shader nodes, and the converter turns what it
finds into the fields above: the Principled BSDF's base colour becomes `color`, an
image texture becomes `texture`, smooth or flat shading follows the exported normals,
"Blended" becomes `AlphaMode::Blend`, an alpha clipped by nodes becomes
`AlphaMode::Cutout`, backface culling switched off becomes `double_sided`, and an
Emission shader becomes `unlit`. The full table, and the node set-up for each kind of
material, are in [From Blender to the PS2: Materials](../BLENDER.md#materials) and
[What carries over](../BLENDER.md#what-carries-over).

Materials themselves are not custom properties. Three properties on an *object* change
how its mesh is drawn, and belong to the chapter on
[fog, glows and moving textures](../effects.md):

- [`Blend`](../effects/blend-modes.md#the-blend-property): added to, or taken away from, what is
  behind it;
- [`ScrollU`](../effects/moving-textures.md#the-scrollu-property),
  [`ScrollV`](../effects/moving-textures.md#the-scrollv-property): the texture slides;
- [`NoFog`](../effects/fog.md#the-nofog-property): the fog leaves it alone.

## Settings and defaults

All are fields of [`Mesh3d`](../reference.md#mesh3d), except the last row.

| Setting | Default | What it is |
|---|---|---|
| `color` | | Multiplied with the texture and the mesh's face or corner colours; white leaves them unchanged |
| `texture` | `None` | A picture wrapped over the mesh, which needs texture coordinates |
| `smooth` | `false` | Shade smoothly across faces instead of each face flat |
| `alpha_mode` | `Opaque` | [`AlphaMode`](../reference.md#alphamode): `Opaque`, `Cutout(u8)` (leaves, fences) or `Blend` (glass, water) |
| `opacity` | 255 | How solid the mesh is, with `AlphaMode::Blend` or a [`Blend`](../reference.md#blend) beside it |
| `repeat` | `true` | Texture coordinates outside 0..1 tile the texture, or stop at its edge |
| `double_sided` | `false` | Draw triangles seen from behind too |
| `unlit` | `false` | Ignore every light and show the colours exactly as they are: [baked light](../lighting.md#baked-light) |
| `Mesh::with_corner_colors`, `with_face_colors` | | Vertex painting: a colour per corner or per triangle |

`Mesh3d` is a small `Copy` value. `Mesh3d::new(mesh, color)` fills in the defaults;
`.smooth()` and `.textured(texture)` set one field each and hand the value on; the
other fields are set by name. To change a material while the game runs, change the
component: a system with `Query<&mut Mesh3d>` may write any field at any time.

## Try changing

All of these are edits to `examples/models/src/lib.rs`. Run `./x pc models --run` to
look and `./x pc models --test` for the checks; `git checkout examples/models` puts the
file back. Unchanged, all 7 checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| Middle ball: `Mesh3d::new(ball, Color(90, 200, 120)).smooth(),` → `Mesh3d::new(ball, Color(90, 200, 120)),` | Both green balls show their faces | 6 pass; "smooth shading blends between faces" fails (it prints `flat 4, smooth 4`; unchanged it prints `flat 4, smooth 73`) |
| Right ball: delete the line `.textured(texture),` and end the line before it with a comma | A plain white, smooth ball | 6 pass; "textured ball shows the picture's bands" fails |
| Right ball: `Mesh3d::new(ball, Color(255, 255, 255))` → `Mesh3d::new(ball, Color(255, 120, 120))` | The picture is tinted red: red stays, the white dots turn pink, the blue bands turn nearly black (first picture below) | 6 pass; "textured ball shows the picture's bands" fails: no pixel is bluish any more |
| Left ball: `Mesh3d::new(ball, Color(90, 200, 120)),` → `Mesh3d { unlit: true, ..Mesh3d::new(ball, Color(90, 200, 120)) },` | A flat disc of exactly (90, 200, 120): without light a ball has no shape (second picture below) | All 7 checks still pass (it prints `flat 1`) |
| Left ball: `Mesh3d { alpha_mode: bevy_ps2::AlphaMode::Blend, opacity: 110, ..Mesh3d::new(ball, Color(90, 200, 120)) },` and its place `from_xyz(-4.0, 1.2, 0.0)` → `from_xyz(-1.5, 1.2, 2.5)` | A see-through ball in front of the smooth one, which shows through it; against the dark background the glass ball itself is dark (third picture below) | 5 pass; "flat ball is drawn in its colour" and "background between the models" fail, because the ball has moved |
| Signpost: `Mesh3d::new(signpost, Color(255, 255, 255)),` → `Mesh3d::new(signpost, Color(255, 255, 255)).textured(texture),` | Nothing changes: the signpost's mesh has no texture coordinates, and `draw_meshes` (`crates/bevy_ps2/src/render3d.rs`) draws such a mesh without its texture | All 7 checks still pass; the checksum the program prints is the same as unchanged, `0xc157b564` |

All six rows were run.

![The textured ball tinted red: the bands are red, orange and black, the dots pink](../images/models/models-tinted-texture.png)
*Row 3: the `Mesh3d`'s colour multiplies the texture. (255, 120, 120) keeps all the red
and less than half of the green and blue.*

![The left ball unlit: a flat light green disc beside the shaded smooth ball](../images/models/models-unlit-ball.png)
*Row 4: `unlit: true` on the left ball.*

![A large dark green see-through ball in front of the smooth ball, whose outline and shading show through it](../images/models/models-glass-ball.png)
*Row 5: `AlphaMode::Blend` with `opacity: 110`, moved in front of the smooth ball.*

## Common mistakes

- **A texture does not show at all**: the mesh has no texture coordinates, and such a
  mesh is drawn as if it had no texture. `Mesh::cube`, `Mesh::cuboid`, `Mesh::merged`
  and `Mesh::new` have none: add them with `with_uvs`, or use a model that was
  unwrapped in Blender.
- **The texture is tinted**: the `Mesh3d`'s colour is not white. The colour multiplies
  the picture.
- **A round thing looks faceted**: it is flat-shaded. Add `.smooth()`; if it still
  shows its faces, it needs more triangles at its outline, which shading cannot hide.
- **A box looks dull and has no bright face**: it is smooth-shaded. Smooth shading is
  for round things.
- **`opacity` does nothing**: the `alpha_mode` is still `Opaque`. Set
  `AlphaMode::Blend`.
- **A see-through mesh hides what is behind it in places, or flickers as the camera
  moves**: see-through meshes are sorted as wholes. Split a large one, or keep two from
  passing through each other.
- **A leaf or a sheet vanishes from one side**: it has no thickness and is seen from
  behind. Set `double_sided`.
- **A texture from a file looks coarser than the file**: the converter resizes
  textures to at most 256 a side (by default) and reduces them to 256 colours.

## Used in

Every example in which `AlphaMode`, `.textured`, `.smooth`, `.double_sided` or `.unlit` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`assets`](../assets.md#the-assets-example) | `.textured` at `examples/assets/src/lib.rs` line 83 | Wraps a bark picture loaded from a file over the tree from an OBJ file |
| [`bigvram`](../measuring/time-and-memory.md#the-bigvram-example) | `.textured` at `examples/bigvram/src/lib.rs` line 149 | An unlit ball wrapped in a very large texture |
| [`bumps`](../collision/colliders-and-triggers.md#the-bumps-example) | `.double_sided` at `examples/bumps/src/lib.rs` line 285 | A ramp made of one sheet of triangles, drawn from both sides |
| [`cameras`](../camera/more-cameras.md#the-cameras-example) | `.unlit` at `examples/cameras/src/lib.rs` line 207 | The character's hat is unlit: it shows exactly its own colour |
| [`dusk`](../lighting/examples.md#the-dusk-example) | `.smooth` at `examples/dusk/src/lib.rs` line 124 | A white ball shaded smoothly under coloured lights |
| [`embers`](../particles/examples.md#the-embers-example) | `AlphaMode` at `examples/embers/src/lib.rs` line 238; `.unlit` at line 204 | An unlit wall, and a pane of glass with `AlphaMode::Blend` at `opacity` 128 |
| [`fog`](../effects/fog.md#the-fog-example) | `.unlit` at `examples/fog/src/lib.rs` line 116 | An unlit ground, so that only the fog changes its colour |
| [`gallery`](../examples/gallery.md) | `AlphaMode` at `examples/gallery/src/lib.rs` line 262; `.double_sided` at line 265 | Checks that the glass from Blender arrived as `AlphaMode::Blend` and the fern as a cut-out seen from both sides |
| [`gleamway`](../examples/gleamway.md) | `.textured` at `examples/gleamway/src/world.rs` line 405 | Textured walls made in code |
| [`lantern`](../lighting/examples.md#the-lantern-example) | `.smooth` at `examples/lantern/src/lib.rs` line 283; `.unlit` at line 198 | Unlit boxes with a colour per face as baked light; a smooth white ball |
| [`levels`](../levels/example.md#the-levels-example) | `.textured` at `examples/levels/src/lib.rs` line 230 | The `Mesh3d` it keeps with a stale mesh and a stale texture, to show that it is then not drawn |
| [`mist`](../effects/fog.md#the-mist-example) | `.textured` at `examples/mist/src/lib.rs` line 193; `.unlit` at line 144 | An unlit ground and beacon; an unlit pond with a texture that slides |
| [`mixes`](../effects/blend-modes.md#the-mixes-example) | `AlphaMode` at `examples/mixes/src/lib.rs` line 246; `.textured` at line 241; `.unlit` at line 112 | Unlit tiles, one of them textured, and a see-through pane to compare the blend modes with |
| [`models`](#the-models-example) | `.textured` at `examples/models/src/lib.rs` line 103; `.smooth` at line 96 | The same ball flat, smooth, and smooth with a texture |
| [`stress`](../measuring/time-and-memory.md#the-stress-example) | `.smooth` at `examples/stress/src/lib.rs` line 203 | Sets `smooth` when the load is balls rather than boxes |
| [`surfaces`](../effects.md#the-surfaces-example) | `.unlit` at `examples/surfaces/src/lib.rs` line 452 | Checks that the water from Blender arrived with a texture, repeating and unlit |

## What it costs

Console status: **run on a real PlayStation 2** (cut-out and see-through alpha,
repeating textures, double-sided, unlit, vertex colours).

- Flat or smooth, lit by the white `Light` or unlit: 70 cycles a triangle on the vector
  unit, the same for all four.
- See-through meshes are sorted and drawn last, farthest first: keep them few and small
  on screen. Cut-outs cost almost nothing extra.
- A texture has sides that are powers of two; the converter resizes others, to at most
  256 a side by default, and reduces them to 256 colours.
- Roughness, metal and normal maps are not carried over: the console lights each corner
  of a triangle once. Textures on meshes are not smoothed.
- Several materials on one Blender mesh become one `Mesh3d` each, and each is a mesh
  with its own fixed cost.

## The `models` example

### What it shows

Richer 3D: smooth shading, a texture wrapped around a ball, and a mesh built from
differently coloured parts. The texture is made in code. From left to right: a
flat-shaded ball, the same ball smooth, the same ball smooth and textured; below them a
signpost that is one mesh of three boxes.

![Three balls: a green one whose faces show, a green one shaded smoothly, one wrapped in bands of colour; under them a signpost with a cream board](../images/examples/models.png)
*`models`: the three balls are one mesh of 288 triangles. Only the fields of their
`Mesh3d`s differ.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc models --run` |
| In a browser | `./x web models --run` |
| On a console | `./x ps2 models --release --run` |
| Its checks | `./x pc models --test`, `./x web models --test`, `./x ps2 models --release --test` |

### Controls

None: it runs by itself. The program reads no button and no stick, so the controller
and the keys that stand in for it on a PC
([the fixed layout](../input.md#keyboard-and-mouse)) do nothing. Nothing moves for the
first 20 frames; then the three balls turn about their upright axes, the textured one
twice as fast.

### Its assets

None: everything is made in code. The ball is `Mesh::sphere`, the signpost is
`Mesh::merged` of three `Mesh::cuboid`s, and the texture is 64 by 32 pixels worked out
by the function `bands` and handed to `display.load_texture`. To change any of it,
change `bands` or `setup`.

### A tour of the source

Everything is in `examples/models/src/lib.rs` (194 lines); `src/main.rs` only calls it.

**1. The `App`** is `cubes`' with another light:

From `examples/models/src/lib.rs`, lines 28-41:

```rust
fn main() {
    println!("models");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .insert_resource(Light {
            direction: Vec3::new(-0.5, -0.6, -1.0),
            ambient: 0.25,
        })
        .add_systems(Startup, setup)
        .add_systems(Update, spin)
        .add_systems(First, checks)
        .run();
}
```

The light travels to the left, downwards and into the picture, so it comes from the
upper right, behind the camera: each ball is brightest at its upper right, which is
what shows the difference between flat and smooth shading.

**2. `bands`** makes the texture (quoted under
[Colour, smooth shading and a texture](#colour-smooth-shading-and-a-texture)): eight
bands of four rows, mirrored about the middle, with a row of white dots along the
middle, so that both the bands and the way the picture wraps round can be seen.

**3. `setup`** makes the ball and loads the texture, merges the signpost (quoted under
[Shapes](../models.md#shapes)), spawns a default camera 9 units back, then the three balls (quoted
above), the signpost and a line of text:

From `examples/models/src/lib.rs`, lines 107-110:

```rust
    commands.spawn((
        Mesh3d::new(signpost, Color(255, 255, 255)),
        Transform::from_xyz(0.0, -2.4, 1.0).with_rotation(Quat::from_rotation_y(0.5)),
    ));
```

The signpost's `Mesh3d` is white, so that each part shows the colour `Mesh::merged`
gave it.

**4. `spin`** turns the balls about y once the checks have run:

From `examples/models/src/lib.rs`, lines 117-124:

```rust
fn spin(stats: Res<FrameStats>, mut spinning: Query<(&mut Transform, &Spin)>) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    for (mut transform, spin) in &mut spinning {
        transform.rotate_y(spin.0);
    }
}
```

**5. `checks`** runs once, at frame 20, and reads pixels. The graphics chip blends
smooth and textured triangles with arithmetic that the software model does not
reproduce bit for bit, so there is no reference checksum here; the checks ask
questions that allow small differences. The telling one counts colours along a line
across each ball:

From `examples/models/src/lib.rs`, lines 150-166:

```rust
    // Smooth shading: brightness changes gradually along the ball. Count distinct colours on
    // a line across each ball: the flat one has a few steps, the smooth one many.
    let distinct = |cx: i32| {
        let mut seen: Vec<u32> = (-50..50)
            .map(|dx| at(cx + dx, up))
            .filter(|p| !is_background(*p))
            .collect();
        seen.sort_unstable();
        seen.dedup();
        seen.len()
    };
    let (flat_steps, smooth_steps) = (distinct(left), distinct(middle));
    println!("colours across the balls: flat {flat_steps}, smooth {smooth_steps}");
    t.check(
        "smooth shading blends between faces",
        smooth_steps > flat_steps * 2 && smooth_steps > 20,
    );
```

A flat ball has one colour per face the line crosses; a smooth one changes at nearly
every pixel.

### What it checks

7 checks (`./x pc models --test`); the program prints each with `ok` or `FAIL`:

- triangles are drawn
- flat ball is drawn in its colour
- smooth ball is drawn in its colour
- smooth shading blends between faces
- textured ball shows the picture's bands
- merged mesh keeps each part's colour
- background between the models

What they prove:

- **"triangles are drawn"**: more than 200 triangles reached the screen.
- **"flat ball is drawn in its colour"**, **"smooth ball is drawn in its colour"**:
  each ball's middle is greenish, whatever the shading made of it.
- **"smooth shading blends between faces"**: `.smooth()` does something: more than
  twice as many colours across the smooth ball as across the flat one, and more than
  20.
- **"textured ball shows the picture's bands"**: the texture is on the ball and the
  right way up: a column of pixels down the ball meets a reddish band, a bluish one
  and at least five changes of colour.
- **"merged mesh keeps each part's colour"**: the board is cream and the pole under it
  is neither cream nor background.
- **"background between the models"**: nothing is drawn where nothing should be.

### Ideas to change

Edits to `examples/models/src/lib.rs`; `git checkout examples/models` puts it back.
More are under [Try changing](#try-changing).

| Change | What happens |
|---|---|
| `Mesh::sphere(1.6, 10, 16)` → `Mesh::sphere(1.6, 4, 6)` | All three balls become coarse: 4 bands and 6 slices are 36 triangles each. The flat one is a gem, the smooth one still shades softly but has a cornered outline, and the texture is stretched over large faces (picture below). Run: 6 checks pass; "triangles are drawn" fails (144 triangles; the check wants more than 200) |
| The board's colour in `Mesh::merged`: `Color(240, 230, 200)` → `Color(60, 60, 200)` | A blue board on the same pole and cap. Run: 6 checks pass; "merged mesh keeps each part's colour" fails, because it looks for a cream board |
| In `main`, `ambient: 0.25` → `ambient: 1.0` | No shading: the two green balls are the same flat disc, and smooth or flat makes no difference. Run: 6 checks pass; "smooth shading blends between faces" fails (it prints `flat 1, smooth 1`) |
| The textured ball's `Spin(0.02)` → `Spin(0.2)` | It turns ten times as fast, and the dots race round. All 7 checks still pass: `spin` does nothing until frame 20, and the checks look at frame 20 (read from `spin` and `checks`, not run) |

![The three balls made of very few faces: the flat one looks like a cut gem, the smooth one like a rounded gem, the textured one shows stretched bands](../images/models/models-coarse-ball.png)
*`Mesh::sphere(1.6, 4, 6)`. Smooth shading hides the faces inside a shape, never its
outline.*

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 112 |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 191 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 31 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 117 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 91; `Camera3d` at line 86; `Light` at line 33 |
| [Materials](materials.md) | `.textured` at `src/lib.rs` line 103; `.smooth` at line 96 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 130 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Light`](../reference.md#light), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2: 900 lit triangles in 2.5 ms a frame.

### Files

`examples/models/src/lib.rs` is the whole program; `examples/models/src/main.rs` starts
it on a PC.

### See also

- [`cubes`](../models.md#the-cubes-example): the step before: boxes, a camera, a light.
- [`gallery`](../examples/gallery.md): the same materials, made in Blender.
- [Performance: 3D](../performance.md#3d): what meshes cost on a console.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
