# Textures that move

A texture that slides over its mesh: water, lava, a conveyor belt, clouds on a dome, a
waterfall. The mesh stays as it is; a number is added to its
[texture coordinates](../glossary.md) (the two numbers, called u and v, that say where
each corner of the mesh lies in the picture) when it is drawn. The game can also place
the texture itself, for a dial or a display that scrolls in steps.

> **Passed on a console** on 27 December 2026 in a game with fog (`mist`), where such a mesh
> goes to the vector unit. In a game without fog the main CPU draws it, which no check has
> looked at there (see [What a moving texture costs](#what-a-moving-texture-costs)).

## A mesh with a repeating texture

Any textured mesh will do. Its texture must repeat, which is what `Mesh3d` does unless
you set `repeat` to false, and should tile: its left edge must continue its right edge
(and top continue bottom, if it moves that way). The pond of `examples/mist` is the
smallest case, a square of two triangles:

From `examples/mist/src/lib.rs`, lines 168-194:

```rust
    // The pond: a square with a texture whose every texel says where it is (red: its
    // column, green: its row), so that the checks can read which one a pixel shows.
    let pixels: Vec<u32> = (0..TEXELS * TEXELS)
        .map(|i| {
            let (column, row) = (i % TEXELS, i / TEXELS);
            0x8040_0000 | (row * 16 + 8) << 8 | (column * 16 + 8)
        })
        .collect();
    let water = display.load_texture(TEXELS, TEXELS, &pixels);
    let far_left = POND;
    let pond = Mesh::new(
        alloc::vec![
            far_left,
            far_left + Vec3::X * POND_SIZE,
            far_left + Vec3::Z * POND_SIZE,
            far_left + Vec3::new(POND_SIZE, 0.0, POND_SIZE),
        ],
        alloc::vec![[0, 2, 1], [1, 2, 3]],
    )
    .with_uvs(alloc::vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(1.0, 0.0),
        Vec2::new(0.0, 1.0),
        Vec2::new(1.0, 1.0),
    ]);
    let mut pond = Mesh3d::new(meshes.add(pond), Color(255, 255, 255)).textured(water);
    pond.unlit = true;
```

- The first block makes the picture: 16 by 16 texels, each a number `0xAABBGGRR`
  (alpha, blue, green, red). It is a test picture, not water: every texel's red says
  its column and its green its row. A game with a real picture file loads it with
  `display.load_image_asset("water.qoi")` instead
  ([Assets by name](../assets.md#assets-by-name)).
- `Mesh::new(corners, triangles)` makes the square: four corners, two triangles.
- `.with_uvs(...)` gives each corner its place in the picture: (0, 0) is the picture's
  top left, (1, 1) its bottom right. Here the far left corner of the pond shows the
  picture's top left, u grows to the right, and v grows towards the camera.
- `.textured(water)` lays the picture on the mesh; white (`Color(255, 255, 255)`)
  leaves its colours as they are; `unlit` shows it without light.

## Add `UvScroll`

One more component in the `spawn`, [`UvScroll`](../reference.md#uvscroll), and the picture
slides:

From `examples/mist/src/lib.rs`, lines 195-202:

```rust
    // Three turns of the texture a second across: fast, so that the checks see it start
    // over a few times.
    commands.spawn((
        Pond,
        pond,
        UvScroll::new(Vec2::new(3.0, 0.0)),
        Transform::default(),
    ));
```

`UvScroll::new(speed)` takes the speed as two numbers, for u and for v, in **turns of
the texture a second**: 1.0 slides the whole picture past once a second, 0.25 takes four
seconds. `Pond` is the example's own empty component, a label to find this entity by
later. Three turns a second is far too fast for water; once its checks are done, `mist`
slows it down to something watery:

From `examples/mist/src/lib.rs`, lines 242-243:

```rust
            // From here on the water just flows, slowly, for whoever is watching.
            *scroll = UvScroll::new(Vec2::new(0.15, 0.05));
```

Change `speed` at any time (a belt that stops, a river that rises): `speed` is a public
field.

From Blender, two custom properties on the object do the same:
[`ScrollU`](#the-scrollu-property) and [`ScrollV`](#the-scrollv-property).

## Which way it moves

The engine **adds** the offset to the texture coordinates. A pixel that showed the
texel at u = 0.3 shows, a moment later, the one at u = 0.4: every pixel shows a texel
from further on in the picture, so the picture itself appears to travel the other way,
**towards smaller u and v**.

```text
the picture:   A B C D E F G H        u grows this way →

speed 0        | C D E F |            the mesh shows a piece of it
a moment on    |  D E F G|            positive speed in u: the letters move left
```

- A **positive u speed** moves the picture towards where u is smaller: to the left on a
  surface that shows its picture the right way round. Negative: to the right.
- A **positive v speed** moves the picture towards where v is smaller. On a model from
  Blender the top of an upright picture is v = 0, so positive v moves the picture
  **up**, and **a waterfall that falls needs a negative v speed**. `examples/surfaces`
  uses `ScrollV` = −0.5 for its fall and checks that the picture goes down.
- On a mesh you build yourself it depends on the coordinates you gave the corners. On
  the pond above, v grows towards the camera, so a positive v speed carries the picture
  away from the camera.

## Or place the texture yourself

`UvScroll` has a second field, `offset`: what is added to the texture coordinates right
now. With `speed` at zero nothing moves by itself and the game writes `offset`: a dial,
a scrolling display, an animation in steps. `mist` does it to check the arithmetic: for
21 frames it moves the picture a sixteenth of a turn (one texel) at a time, then a
quarter turn at a time the other way, then a quarter turn backwards.

From `examples/mist/src/lib.rs`, lines 211-223:

```rust
/// The pond's offset at a step of the part that is placed by hand, if it is one.
fn by_hand(step: u32) -> Option<Vec2> {
    match step {
        s if s < BY_HAND => None,
        // Across, a sixteenth of a turn at a time: past one whole turn and on.
        s if s < DOWN_FROM => Some(Vec2::new((s - BY_HAND) as f32 / 16.0, 0.0)),
        // Down, a quarter turn at a time, up to exactly one turn.
        s if s < BACKWARDS => Some(Vec2::new(0.0, (s - DOWN_FROM) as f32 / 4.0)),
        // A quarter turn the other way.
        BACKWARDS => Some(Vec2::new(-0.25, 0.0)),
        _ => None,
    }
}
```

From `examples/mist/src/lib.rs`, lines 226-241:

```rust
fn script(
    mut commands: Commands,
    mut story: ResMut<Story>,
    mut ponds: Query<&mut UvScroll, With<Pond>>,
) {
    // ...
    if let Ok(mut scroll) = ponds.single_mut() {
        if let Some(offset) = by_hand(step) {
            *scroll = UvScroll {
                speed: Vec2::ZERO,
                offset,
            };
        } else if step == DONE {
```

- `Query<&mut UvScroll, With<Pond>>` asks for the `UvScroll` of every entity that has
  the label `Pond`; `single_mut()` gets the one there is.
- `by_hand(step)` says where the picture should be at this frame, or `None` when the
  frame is not one of those placed by hand.
- Writing a whole new `UvScroll { speed: Vec2::ZERO, offset }` stops the sliding and
  puts the picture at `offset`.

The engine keeps `offset` within 0..1 each way (−0.25 becomes 0.75; 1.25 becomes 0.25):
a whole turn of a repeating texture changes nothing, and it keeps the coordinates within
what the graphics chip can address. That limit is about 2047 texels from the texture's
corner, whatever the texture's size: a mesh's own coordinates times the texture's width,
plus one more width for the offset, must stay under it. A 64-texel water texture can
repeat 30 times across one mesh; a 256-texel one, 7 times.

## How it works

One small job of the engine moves every offset once a frame, by the time the frame
took:

From `crates/bevy_ps2/src/render3d.rs`, lines 1377-1388:

```rust
/// Moves every [`UvScroll`] along by its speed, and keeps its offset within one turn.
fn scroll(world: &mut World, state: &mut crate::jobs::State, delta: core::time::Duration) {
    let seconds = delta.as_secs_f32();
    crate::jobs::each::<&mut UvScroll>(world, state, |mut scroll| {
        // (An offset the game wrote itself is brought into 0..1 here as well.)
        let at = scroll.offset + scroll.speed * seconds;
        let at = Vec2::new(wrapped(at.x), wrapped(at.y));
        if at != scroll.offset {
            scroll.offset = at;
        }
    });
}
```

- `offset + speed × seconds`: the speed is per second, not per frame, so the water runs
  as fast at 50 frames a second as at 60.
- `wrapped` keeps the part after the decimal point: 1.25 becomes 0.25, −0.25 becomes
  0.75.
- The job is put on the engine's list by the first `UvScroll` a game spawns. A game
  without one does not run it.

When the mesh is drawn, its entity's offset is added to every texture coordinate
(`collect_effects` in the same file lists the offsets for the renderer). The mesh's own
data is never changed: two entities can share one mesh and scroll at different speeds.

## Settings and defaults

| Field | Default (`UvScroll::new(speed)`) | What it is |
|---|---|---|
| `speed` | what you pass | Turns of the texture a second, in u and in v: 1.0 slides the whole picture past once a second. The picture moves towards smaller texture coordinates; a negative speed moves it the other way |
| `offset` | (0, 0) | What is added to the texture coordinates right now. Moved along by `speed`; with `speed` at zero, written by the game. The engine keeps it within 0..1 (−0.25 becomes 0.75) |

The mesh needs `repeat` on (the default of `Mesh3d`) and a texture that tiles.

## Try changing

Edits to `examples/mist/src/lib.rs` (the pond). `./x pc mist --run` to look,
`./x pc mist --test` for the checks, `git checkout examples/mist` to put it back.

| Change | What you see | What the checks report |
|---|---|---|
| Slower: `UvScroll::new(Vec2::new(3.0, 0.0))` becomes `Vec2::new(0.5, 0.0)` | The picture slides gently instead of racing | 16 passed, 1 failed: "moved by its speed, the texture started over at least twice and kept moving" |
| No repeat: add `pond.repeat = false;` under `pond.unlit = true;` | The picture slides out and does not come back: stripes of the edge texels (picture below) | 13 passed, 4 failed: "a sixteenth of a turn across moves the picture one texel, past a whole turn too", "a quarter turn down moves it four rows, and a whole turn is no move at all", "an offset written as a quarter turn backwards is kept as three quarters", "the rest of the pond moved with it" |
| Bigger steps by hand: in `by_hand`, `(s - BY_HAND) as f32 / 16.0` becomes `/ 8.0` | The picture jumps two texels a frame instead of one | "a sixteenth of a turn across moves the picture one texel, past a whole turn too" fails: `checks` expects the texel `k` columns on at step `k` |
| Half a turn backwards: `Vec2::new(-0.25, 0.0)` becomes `Vec2::new(-0.5, 0.0)` | The last placed picture stands half a turn off | "an offset written as a quarter turn backwards is kept as three quarters" and "the rest of the pond moved with it" fail: the engine's `wrapped` keeps −0.5 as 0.5, and `checks` expects 0.75 |
| Another flow at the end: `Vec2::new(0.15, 0.05)` becomes `Vec2::new(0.0, 1.0)` | Once the checks are done the water runs straight away from the camera (towards smaller v), one whole picture a second | All 17 still pass: `script` runs this line at step `DONE`, after the last check in `checks` |

![The mist scene: the pond shows its picture of coloured squares](../images/effects/mist.png)
![The same with repeat off: the pond shows a few stripes of one colour each](../images/effects/mist-no-repeat.png)
*The pond as it is (above) and with `repeat` off, after the picture has slid out
(below).*

## Common mistakes

- **A waterfall flows upwards**: its v speed is positive. On a picture that stands
  upright, positive v moves the picture up ([Which way it moves](#which-way-it-moves)).
  Use a negative number.
- **A seam slides across the water**: the texture does not tile. Its left edge must
  continue its right edge (for u), its top its bottom (for v).
- **The texture is smeared into stripes instead of moving**: `repeat` is false on the
  `Mesh3d`, so outside 0..1 the texture stops at its edge.
- **Nothing moves from Blender**: the value of `ScrollU` or `ScrollV` is text instead of
  a number, both are 0, or the object has no texture
  ([the `ScrollU` property](#the-scrollu-property)).
- **It moves too fast to see what it is**: the speed is in turns a second. The pond
  of `mist` flows at 0.15, the water of `surfaces` at 0.25.
- **A dial jumps back**: an `offset` written outside 0..1 is brought back inside on the
  next frame, so read it back as `wrapped`: −0.25 reads 0.75.

## Used in

Every example in which `UvScroll` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`mist`](fog.md#the-mist-example) | `UvScroll` at `examples/mist/src/lib.rs` line 200 | On the pond: first moved by its speed, then placed by hand a texel at a time, then left to flow |
| [`surfaces`](../effects.md#the-surfaces-example) | `UvScroll` at `examples/surfaces/src/lib.rs` line 205 | Reads the `UvScroll` the loader made from `ScrollU` on the water and `ScrollV` on the fall, and follows their offsets |

## What a moving texture costs

Console status: **passed on a console**, in `mist` (27 December 2026) and `surfaces` (28
December 2026), both with fog.

| | | State |
|---|---|---|
| PC and web | nothing you would notice | works today |
| Console, in a game with fog | the offset rides on instructions that are there anyway; the program is the one fog uses, 73 cycles a triangle instead of 70 (85 instead of 82 with coloured lights), on a model of the vector unit | passed, in `mist` |
| Console, in a game without fog | **the main CPU draws the mesh** instead of the vector unit: the programs are loaded by the fog only (the scene loader names `UvScroll`, so loading them for moving textures would put them into every game with scenes). Fine for a pond, dear for a whole level | built; not checked there |

A game without a `UvScroll` pays nothing: the one job that moves the offsets is never
put on the list. A `UvScroll` whose offset is zero (at rest) is drawn by the ordinary
program, like any other mesh.

Limits:

- The texture should tile, and the `Mesh3d` must have `repeat` on.
- A mesh's own texture coordinates times the texture's width, plus one more width, must
  stay under about 2047 texels. A 64-texel texture can repeat 30 times across one mesh;
  a 256-texel one, 7 times.
- The whole mesh moves as one: every corner gets the same offset.

## The `ScrollU` property

### What it does

The object's texture slides **across** it (along u, the picture's width), all the time:
water, lava, a conveyor belt. The mesh stays as it is.

### Where to put it in Blender

On a **mesh object** whose material has a texture that tiles (Image Texture, extension
**Repeat**, which is Blender's default): Object tab → Custom Properties → New, then the
gear to name it `ScrollU`. Blender's default type for a new property, a decimal number
(Float), is the right one; a whole number (Integer) works too. The panel is pictured
under [the `NoFog` property](fog.md#where-to-put-it-in-blender).

### Value and default

| | |
|---|---|
| Value | A number: widths of the texture a second. 0.25 slides the picture a quarter of its width a second. Positive moves the picture towards smaller u (to the left where the picture is the right way round), negative the other way |
| Default | 0, or not there: the texture does not move across |

### What it becomes in the game

The x of `speed` in a [`UvScroll`](../reference.md#uvscroll) on each drawn part of the
object. [`ScrollV`](#the-scrollv-property) on the same object is the y of the same
component. See [Textures that move](#textures-that-move).

### Example

In `examples/surfaces`, the object `Water` of `assets/levels/LVL_Surfaces.glb`, a flat
strip 2 metres across and 3 long:

```text
ScrollU = 0.25
```

The script that writes the level sets it in these lines:

From `examples/surfaces/make-assets.py`, lines 37-159:

```python
SCROLL_U_OF_WATER = 0.25  # widths of the texture a second
# ...
    ("Water", "Water", (2.5, 0.05, -5.5), {"ScrollU": SCROLL_U_OF_WATER}),
```

### The same from code

The first number of the speed is u:

From `examples/mist/src/lib.rs`, lines 197-202:

```rust
    commands.spawn((
        Pond,
        pond,
        UvScroll::new(Vec2::new(3.0, 0.0)),
        Transform::default(),
    ));
```

(`ScrollU` = 0.25 from Blender is `UvScroll::new(Vec2::new(0.25, 0.0))`.)

### What the converter and the loader do

1. **Export**: Blender writes the property into the object's glTF `extras`:
   `"extras": {"ScrollU": 0.25}`.
2. **Build**: `properties_of` in `tools/gltf2scene.py` writes it into the scene file as
   the name and a number (text stays text; a checkbox becomes 1 or 0).
3. **Load**: `parse` in `crates/bevy_ps2/src/scene.rs` reads it back as
   `Value::Number(0.25)`.
4. **Spawn**: `Scenes::spawn_under` looks for a **number** named `ScrollU` and one
   named `ScrollV` (a missing one, or one that is text, counts as 0), makes
   `Vec2::new(u, v)` of them, and, unless both are 0, inserts `UvScroll::new(speed)` on
   every entity that draws a part of the object.

The moving itself then happens every frame ([How it works](#how-it-works)).

### Try changing

Edits to `examples/surfaces/make-assets.py`; run the script, then
`./x pc surfaces --run`. The label at the water (`SCROLL U 0.25 V 0`) is made from the
component the object really got.

| Change | What you see | What the checks report |
|---|---|---|
| Faster: `SCROLL_U_OF_WATER = 1.0` | The water runs four times as fast: 1.92 turns in 1.92 seconds instead of 0.48 | "ScrollU = 0.25: Water carries a UvScroll with that speed across and none down" and "the water's texture went across by ScrollU times the seconds, and not down" fail (the Rust constant still says 0.25); "on screen the water shows the texel its offset says, column after column" still passes |
| Negative: `SCROLL_U_OF_WATER = -0.25` | The water runs the other way; the program prints that it went −0.48 turns | The same two fail; the check of the texels on screen still passes |
| Text instead of a number: `SCROLL_U_OF_WATER = "0.25"` | The water stands still and its label reads `NO SCROLL` (picture below) | 17 passed, 4 failed: "ScrollU = 0.25: Water carries a UvScroll with that speed across and none down", "objects without the properties got none of the components", "the water's texture went across by ScrollU times the seconds, and not down", "on screen the water shows the texel its offset says, column after column" |
| Zero: `SCROLL_U_OF_WATER = 0` | The same as no property: no `UvScroll`, the water stands still | The same 4 fail as in the row above; 17 pass |
| Missing | The same: a missing number counts as 0 | The same 4 |
| On an object without a texture: `{"ScrollU": 0.5}` on `Wall` | Nothing: the wall keeps its colour (the check "the wall is its own colour above the panes" still passes) | The wall does get a `UvScroll`: "objects without the properties got none of the components" fails |
| Together with `ScrollV`: `{"ScrollU": SCROLL_U_OF_WATER, "ScrollV": 0.25}` on `Water` | One `UvScroll` with both: the label reads `SCROLL U 0.25 V 0.25` and the water runs on a slant (0.48 turns each way in 1.92 seconds) | "ScrollU = 0.25: Water carries a UvScroll with that speed across and none down" and "the water's texture went across by ScrollU times the seconds, and not down" fail, because of the "none down" |

![The surfaces yard: the label at the strip of water reads SCROLL U 0.25 V 0](../images/effects/surfaces.png)
![The same with the value typed as text: the label at the water reads NO SCROLL](../images/effects/surfaces-text-number.png)
*`ScrollU` as the number 0.25 (above) and as the text "0.25" (below): text is not a
speed.*

### Common mistakes

- **The texture does not move**: the value is text (`"0.25"` typed into a String
  property), the name is spelled otherwise (`Scrollu`, `Scroll U`), or the exporter's
  **Include → Custom Properties** is off.
- **A seam slides across**: the texture's left edge does not continue its right edge.
- **It moves the wrong way**: change the sign of the number.
- **It moves along the wrong direction of the object**: u and v are directions of the
  *picture*, not of the world. If the picture is laid on the object turned by a quarter
  (in Blender's UV editor), across the picture is along the object: use `ScrollV`
  instead, or turn the mapping.

### Used in

Every example in which `"ScrollU"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`surfaces`](../effects.md#the-surfaces-example) | `"ScrollU"` at `examples/surfaces/make-assets.py` line 159 | On the strip of water: its texture slides across, a quarter of its width a second |

[`mist`](fog.md#the-mist-example) puts a `UvScroll` on its pond in code and checks that the
texture moves.

### Limits and messages

- Console status: **passed on a console**, in `surfaces` (28 December 2026), in
  its fog. In a game without fog the main CPU draws a mesh with a moving texture, which no
  check has looked at there.
- The value must be a number: text does nothing. With both `ScrollU` and `ScrollV` at
  0 the object gets no `UvScroll`.
- The texture's left edge must continue its right edge, or a seam slides across.
- A mesh's own texture coordinates times the texture's width, plus one more width, must
  stay under about 2047 texels.
- The converter prints nothing for it: the property travels as a plain number.

## The `ScrollV` property

### What it does

The object's texture slides **along its height** (along v), all the time: a waterfall,
rain on glass, a belt. The mesh stays as it is.

### Where to put it in Blender

On a **mesh object** whose material has a texture that tiles (Image Texture, extension
**Repeat**, which is Blender's default): Object tab → Custom Properties → New, then the
gear to name it `ScrollV`; a decimal number (Float), as for
[`ScrollU`](#the-scrollu-property).

### Value and default

| | |
|---|---|
| Value | A number: heights of the texture a second. **Negative moves an upright picture down** (−0.5: half its height a second, downwards); positive moves it up. In general: positive moves the picture towards smaller v, and in a model from Blender v is 0 at the top of the picture |
| Default | 0, or not there: the texture does not move along its height |

### What it becomes in the game

The y of `speed` in a [`UvScroll`](../reference.md#uvscroll) on each drawn part of the
object. [`ScrollU`](#the-scrollu-property) on the same object is the x of the same
component. See [Textures that move](#textures-that-move).

### Example

In `examples/surfaces`, the object `Fall` of `assets/levels/LVL_Surfaces.glb`, an
upright panel 2 metres across and 3 high with the picture upright on it:

```text
ScrollV = -0.5
```

The script that writes the level sets it in these lines:

From `examples/surfaces/make-assets.py`, lines 38-160:

```python
SCROLL_V_OF_FALL = -0.5  # heights of the texture a second; below zero: downwards
# ...
    ("Fall", "Fall", (2.5, 1.5, -7.0), {"ScrollV": SCROLL_V_OF_FALL}),
```

### The same from code

The second number of the speed is v. `mist` gives its pond a little of both once its
checks are done:

From `examples/mist/src/lib.rs`, line 243:

```rust
            *scroll = UvScroll::new(Vec2::new(0.15, 0.05));
```

(`ScrollV` = −0.5 from Blender is `UvScroll::new(Vec2::new(0.0, -0.5))`.)

### What the converter and the loader do

The same path as [`ScrollU`](#what-the-converter-and-the-loader-do): glTF `extras` →
`properties_of` in `tools/gltf2scene.py` (build) → the scene file → `parse` in
`crates/bevy_ps2/src/scene.rs` (load) → `Scenes::spawn_under` (spawn), where the number
named `ScrollV` becomes the y of the speed of the object's `UvScroll`.

### Try changing

Edits to `examples/surfaces/make-assets.py`; run the script, then
`./x pc surfaces --run`.

| Change | What you see | What the checks report |
|---|---|---|
| Positive: `SCROLL_V_OF_FALL = 0.5` | The waterfall flows **up**; the program prints that the fall's texture went +0.96 turns instead of −0.96 | "ScrollV = -0.5: Fall carries a UvScroll with that speed down and none across" and "the fall's texture went down by ScrollV times the seconds, and not across" fail; "on screen the fall shows the texel its offset says, row after row" still passes (the picture does what the offset says, in the other direction) |
| On the flat water, beside its `ScrollU`: `"ScrollV": 0.25` | The water also runs along its length: 0.48 turns each way in 1.92 seconds | "the water's texture went across by ScrollU times the seconds, and not down" fails |
| Zero, missing, or text | No movement along v, as for [`ScrollU`](#try-changing-1) | 17 passed, 4 failed, with 0 and with a text alike: "ScrollV = -0.5: Fall carries a UvScroll with that speed down and none across", "objects without the properties got none of the components" and the two that watch the fall move |

### Common mistakes

- **The waterfall flows upwards**: the value is positive. Make it negative.
- **A seam slides down**: the texture's top edge does not continue its bottom edge.
- **The texture does not move**: as for [`ScrollU`](#common-mistakes-1): text instead of
  a number, another spelling, or the exporter's Custom Properties off.

### Used in

Every example in which `"ScrollV"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`surfaces`](../effects.md#the-surfaces-example) | `"ScrollV"` at `examples/surfaces/make-assets.py` line 160 | On the upright fall: −0.5, so its texture slides down, half its height a second |

[`mist`](fog.md#the-mist-example) puts a `UvScroll` on its pond in code and checks that the
texture moves in v as well as in u.

### Limits and messages

- Console status: **passed on a console**, in `surfaces` (28 December 2026), in
  its fog. In a game without fog the main CPU draws a mesh with a moving texture, which no
  check has looked at there.
- The value must be a number: text does nothing. With both `ScrollU` and `ScrollV` at
  0 the object gets no `UvScroll`.
- The texture's top edge must continue its bottom edge, or a seam slides down.
- A mesh's own texture coordinates times the texture's width, plus one more width, must
  stay under about 2047 texels.
- The converter prints nothing for it: the property travels as a plain number.
