# Billboards, copies and hiding

Three things for a 3D scene with many things in it: flat pictures that always face the
camera, many copies of one mesh as a single entity, and hiding an entity with everything
under it. The `extras` example shows them together.

## Billboards

Some things do not need a model. A tree far away, a pickup, a puff of smoke, a spark: a
picture is enough, as long as it turns with the camera so that you never see it from
the side. That is a **billboard**. A [`Billboard`](../reference.md#billboard) is a
picture with a place in the 3D world: its size is in metres, it shrinks with distance,
and what stands in front of it hides it. It is worked out to cost far less than even
the smallest mesh (not measured on a console yet).

![A green field seen from above: three magenta cards standing in a row, a cyan square, a pale see-through square, a blue square, a dark box, and a field of small crates behind](../images/examples/extras.png)
*The `extras` example. The magenta cards are three upright billboards, the cyan square
faces the camera fully, the pale one is soft, the blue one shows a sprite animation.
The pictures are plain colours so that the checks can find them.*

### The smallest billboard

Spawn a `Billboard` with a `Transform`. `extras` stands three "trees" on the ground:

From `examples/extras/src/lib.rs`, lines 237-245:

```rust
    // Billboards. Three upright ones, standing on the ground like trees.
    let tree = card(&mut display, TREE);
    for x in [-3.0, 0.0, 3.0] {
        commands.spawn((
            Billboard::new(tree, Vec2::new(1.5, 2.5)).standing(),
            Card(TREE),
            Transform::from_xyz(x, 0.0, 2.0),
        ));
    }
```

- `tree` is a texture (a [`TextureId`](../reference.md#textureid)). Here the example
  paints it itself with its function `card`; a game would load a picture of a tree with
  `display.load_image_asset("tree.qoi")`.
- `Billboard::new(texture, size)` shows the whole texture, `size` metres wide and high
  (1.5 by 2.5 here), centred on the entity's place and turned to the camera fully.
- `.standing()` makes it a tree: upright in the world, with its *bottom edge* on the
  entity's place. So the `Transform` is where the trunk meets the ground: y is 0.
- `Card(TREE)` is the example's own marker, for its checks.

There is nothing to register. The engine enlists the work for billboards the moment
the first `Billboard` appears; a game without one has no code for them.

### Facing fully, or standing upright

A billboard turns in one of two ways.

```text
   facing fully (the default)           upright (.standing())

   seen from the side:                  seen from the side:

      camera                               camera
        \                                    \
         \    /  <- the picture tips          \    |  <- the picture stays
          \  /      back to face it            \   |     vertical and only
           \/                                   \  |     turns about y
   ---------+--------- ground           --------+--------- ground
```

**Facing fully**, the picture looks the same from every side and from above, as a
spark or a pickup should:

From `examples/extras/src/lib.rs`, lines 246-251:

```rust
    // One that faces the camera fully.
    commands.spawn((
        Billboard::new(card(&mut display, SPARK), Vec2::splat(1.5)),
        Card(SPARK),
        Transform::from_xyz(5.5, 3.5, 0.0),
    ));
```

**Upright**, it turns only about the vertical axis, as a tree should. Seen from above
it gets shorter instead of tipping back, by exactly the cosine of the camera's slope:
`extras` looks down at about 30 degrees and its trees are 0.87 times as tall on screen
as they would be facing fully. Looking straight down, an upright billboard has no
height left and is not drawn.

### Cut out, or soft

A billboard's picture is rarely a full rectangle. What happens at its clear pixels is
set by `cutout`:

- `cutout: Some(128)` (the default): pixels whose alpha is below 128 of 255 are left
  out, and the rest hide what is behind them. Such billboards hide each other
  correctly in any order, like meshes. For anything with a hard outline: a tree, a
  sign, a character. (`opacity` below 255 still mixes the pixels that are drawn with
  what is behind.)
- `.soft()` (which sets `cutout` to `None`): every pixel is mixed over what is behind
  it, by its alpha times `opacity`. For smoke, a glow, a halo. Soft billboards are
  drawn after the others, from the farthest to the nearest, and hide nothing.

From `examples/extras/src/lib.rs`, lines 260-264:

```rust
    // A soft one, half see-through.
    let white = display.load_texture(8, 8, &[0x80FF_FFFF; 64]);
    let mut soft = Billboard::new(white, Vec2::splat(1.2)).soft();
    soft.opacity = 128;
    commands.spawn((soft, Soft, Transform::from_xyz(-2.5, 0.8, 5.0)));
```

The texture is solid white; `opacity = 128` makes the billboard half see-through, so
on screen it is halfway between white and the green ground behind it.

A billboard is hidden by what stands in front of it, like anything else in the world.
`extras` puts one in the middle of a box to prove it: from wherever the camera looks,
a side of the box is in front, and the card is never seen.

From `examples/extras/src/lib.rs`, lines 252-259:

```rust
    // One in the middle of a box: whatever side it is seen from, the box is in front.
    let cube = meshes.add(Mesh::cube(2.5));
    commands.spawn((unlit(cube, BOX), Transform::from_xyz(-6.5, 1.25, -1.0)));
    commands.spawn((
        Billboard::new(card(&mut display, HIDDEN), Vec2::splat(1.0)),
        Inside,
        Transform::from_xyz(-6.5, 1.25, -1.0),
    ));
```

### Part of a texture, and animated pictures

`.region((left, top, right, bottom))` shows only that part of the texture, in texels,
so that many pictures can share one texture.

With a [`SpriteAnimation`](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) on the same entity (and
no `Sprite`), the billboard shows that animation's frames: a flame, a spinning coin.
`extras` makes a sheet of two frames, red and blue, and flips between them:

From `examples/extras/src/lib.rs`, lines 265-278:

```rust
    // One showing an animation of two frames: red, then blue.
    let mut frames = [0x8000_0000 | FRAME_A.pixel() & 0xFF_FFFF; 16 * 8];
    for (i, pixel) in frames.iter_mut().enumerate() {
        if i % 16 >= 8 {
            *pixel = 0x8000_0000 | FRAME_B.pixel() & 0xFF_FFFF;
        }
    }
    let sheet = SpriteSheet::grid(display.load_texture(16, 8, &frames), 8, 8, 2, 1);
    commands.spawn((
        Billboard::new(sheet.texture, Vec2::splat(1.0)),
        SpriteAnimation::new(sheet, 0, 1, 0.4),
        Flicker,
        Transform::from_xyz(2.0, 0.8, 5.0),
    ));
```

`SpriteSheet::grid(texture, 8, 8, 2, 1)` cuts the 16 by 8 texture into frames of 8 by
8, two across and one down. `SpriteAnimation::new(sheet, 0, 1, 0.4)` plays frames 0 to
1, each for 0.4 seconds, round and round. The billboard's own `texture` and `region`
are replaced by the animation's every frame.

### How it is drawn, and why

A billboard is drawn as **one sprite of the graphics chip**: an upright rectangle on
the screen, at one depth. The main CPU works out where the billboard's middle is on
screen and how large a metre is there, and writes five registers. The other way, two
triangles through the mesh path, would mean eighteen quadwords of corners rewritten
every frame and the vector unit working out six corners where one point is enough. A
picture that faces the camera has one depth all over and no perspective across it,
which is exactly what a sprite is. Billboards with the same texture that follow each
other share their set-up.

What follows from that choice:

- A billboard stays upright on the screen when the camera rolls.
- Billboards are drawn after all the meshes, see-through meshes included: a billboard
  behind a window is drawn over the glass's tint, not under it.
- A billboard has one depth. Where a large one stands in sloping ground, the ground
  cuts it along a straight line.
- No light falls on billboards; use `tint` to darken or colour one.
- A billboard whose middle is nearer than the camera's `near` or beyond its `far` is
  not drawn at all: it does not fade or get cut, it goes.

`FrameStats::billboards` counts the ones drawn in the last frame.

### Settings and defaults

| Setting | Default (`Billboard::new(texture, size)`) | What it is |
|---|---|---|
| `texture`, `size` | | The picture, and its width and height in metres (times the entity's scale) |
| `region` (`.region((left, top, right, bottom))`) | `None` | Only this part of the texture, in texels |
| `tint`, `opacity` | white, 255 | Multiplies the texture's colour; how opaque it is |
| `offset` | (0, 0) | Where the picture is relative to the entity, in widths and heights: (0, 0.5) stands on it |
| `upright` | `false` | Turn only about the vertical axis, or face the camera fully |
| `cutout` | `Some(128)` | Pixels with alpha below this are left out. `None`: soft, mixed over what is behind |
| `.standing()` | | Sets `upright` and stands the picture on the entity's place: a tree |
| `.soft()` | | Sets `cutout` to `None`: smoke, a glow |

With a [`SpriteAnimation`](../reference.md#spriteanimation) on the same entity and no
`Sprite`, the billboard shows that animation's frames.

Nothing here is a Blender property: billboards are spawned in code. To place them from
a level, put empties in Blender where they should stand and spawn a billboard at each
([markers](../blender/names.md#marker-names-name-name001-name002)).

### Try changing

All of these are edits to `examples/extras/src/lib.rs`. Run `./x pc extras --run` to
look and `./x pc extras --test` for the checks; `git checkout examples/extras` puts the
file back. Unchanged, all 19 checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| Trees: `Billboard::new(tree, Vec2::new(1.5, 2.5)).standing(),` → `Billboard::new(tree, Vec2::new(1.5, 2.5)),` | The three cards are centred on their places and tip back to face the camera: their lower halves are in the ground, so only the upper part of each shows (pictures below) | 18 pass; "every card faces the camera all the way round" fails |
| `soft.opacity = 128;` → `soft.opacity = 255;` | The soft square is solid white | 18 pass; "a soft billboard is mixed with what is behind it" fails |
| Soft one: `Billboard::new(white, Vec2::splat(1.2)).soft();` → `Billboard::new(white, Vec2::splat(1.2));` | Nothing changes. This texture is solid everywhere, so there is nothing to cut out, and `opacity` mixes a cut-out billboard too | All 19 checks still pass, with the same checksum `0x45d6fbfa` |
| The card in the box: the `Transform::from_xyz(-6.5, 1.25, -1.0),` after `Inside,` → `from_xyz(-6.5, 4.0, -1.0),` | A yellow card floats above the dark box (third picture below) | 18 pass; "a billboard behind a mesh is hidden by it" fails |
| Facing card: `Billboard::new(card(&mut display, SPARK), Vec2::splat(1.5)),` → `Billboard { tint: Color(128, 128, 128), ..Billboard::new(card(&mut display, SPARK), Vec2::splat(1.5)) },` | The cyan card is half as bright | 17 pass; "every card faces the camera all the way round" and "an upright billboard is as much shorter seen from above as the camera's slope" fail: both look for the card's exact colour |

All five rows were run.

![The example as it is, four seconds in: three tall magenta cards stand in a row](../images/models/extras-frame-200.png)
*`extras` unchanged at frame 200: the trees are `.standing()`.*

![The same view with the magenta cards only a third as tall: their lower parts are under the ground](../images/models/billboards-not-standing.png)
*Row 1, without `.standing()`: each card is centred on a point of the ground and tips
back, so the ground hides its lower half.*

![The same view with a small yellow square above the dark box](../images/models/billboard-out-of-the-box.png)
*Row 4: the card that was inside the box, lifted out of it.*

### Common mistakes

- **A tree leans back when the camera looks down**: it faces the camera fully. Use
  `.standing()`.
- **A tree is half in the ground**: the picture is centred on the entity. `.standing()`
  also puts its bottom edge on the entity's place; or set `offset` to `(0.0, 0.5)`.
- **Smoke has a hard, blocky edge**: it is cut out at half alpha. Use `.soft()`.
- **A billboard is too dark or too bright for its surroundings**: no light falls on
  billboards. Set `tint`.
- **A billboard shows through a window as if the glass were not there**: billboards are
  drawn after all meshes, see-through ones too.
- **A large billboard is cut by the ground along a straight line**: it has one depth
  all over. Keep large ones on flat ground, or use several smaller ones.
- **The animation does not play**: the `SpriteAnimation` is paused, or it has
  finished.

### Used in

Every example in which `Billboard` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `Billboard` at `examples/city/src/tour.rs` line 532 | The lamps' glow |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `Billboard` at `examples/draw-distance/src/lib.rs` line 271 | A bush that goes out of range |
| [`extras`](#the-extras-example) | `Billboard` at `examples/extras/src/lib.rs` line 241 | Seven: three upright cards, one that faces fully, one hidden inside a box, a soft one, and one that shows a `SpriteAnimation` |

### What it costs

Console status: **built for the console, not run on one yet**. It passes its checks on
a PC and in a browser.

- One sprite of the graphics chip each: five register writes and no vector-unit work
  (worked out, not measured).
- A soft billboard also takes part in a sort, once a frame, of all billboards.
- The limits are the ones listed under
  [How it is drawn, and why](#how-it-is-drawn-and-why): drawn after all meshes, one
  depth each, no light.

## Many copies of one mesh

A field of grass, a pile of crates, the posts of a fence: hundreds of the same thing.
First, what copies cost when you do nothing special. A thousand entities with the same
`Mesh3d` already share the mesh's triangles; each copy that is in view costs a fixed
hand-off to the vector unit (sixteen quadwords of settings and three tags, however
small the mesh), and each is an entity: about 170 ns a frame for Bevy to keep (measured
on a console), plus a `Transform` passed down.

There are two ways to do better, for two cases:

| | Copies that move, come and go | Scenery that never moves |
|---|---|---|
| Use | [`Instances`](../reference.md#instances): one entity that holds the places of all its copies | `Mesh::repeated`: one mesh made of a copy at each place |
| Saves | the entities | the entities *and* most of the hand-offs |
| Price | none | memory, and the copies are in view or out of it together |

### `Instances`: one entity, many places

From `examples/extras/src/lib.rs`, lines 223-235:

```rust
    // Many copies: the crate's mesh as its scene would draw it, at 120 places.
    let crates = scenes
        .load_prop("Crate", &mut display, &mut meshes)
        .unwrap();
    let crate_mesh = scenes.mesh_named(crates, "Crate").unwrap();
    let mut field = Instances::new(crate_mesh, 120);
    for n in 0..120 {
        let (column, row) = ((n % 12) as f32, (n / 12) as f32);
        field.push(
            Transform::from_xyz(column * 2.0 - 11.0, 0.5, -row * 2.0).with_scale(Vec3::splat(0.5)),
        );
    }
    commands.spawn((field, Transform::from_xyz(0.0, 0.0, -6.0)));
```

Step by step:

1. `crate_mesh` is a `Mesh3d`: what every copy looks like. Here it comes from a Blender
   model ([above](../models.md#a-model-from-blender-once-it-is-loaded)); `Mesh3d::new(mesh, color)`
   does as well.
2. `Instances::new(crate_mesh, 120)` takes room for 120 copies. The room is taken once
   and **never grows**: the console has no memory to spare for lists that grow behind
   your back.
3. `field.push(place)` adds a copy at a `Transform`: 12 columns and 10 rows, two metres
   apart, each crate at half size. `push` answers the copy's number, or `None` when the
   room is full.
4. The `Instances` is spawned as a component, with a `Transform`. **Each copy's place
   is relative to that entity**: moving, turning or scaling the entity moves all of
   them. Here the whole field stands six metres back.

Afterwards, `set(index, place)` moves a copy, `swap_remove(index)` takes one out (the
last copy gets its number, so numbers do not stay with copies), and `clear()` takes
all out. `instances.mesh` may be changed at any time and changes every copy.

Each copy is checked against the view on its own and is drawn as any mesh is: same
picture, same lighting. What an `Instances` saves is the entity: no `Transform` passed
down per copy, no row in Bevy's tables, and the places in the world are worked out
only when something changed. What it does **not** save is the hand-off to the vector
unit, which stays one per copy in view: the vector-unit program takes one matrix per
batch, and it was not changed for this.

`FrameStats::instances` counts the copies handed to the renderer (before the view
check).

### `Mesh::repeated`: one mesh of many copies

`mesh.repeated(&places)` makes a *new mesh* with a copy of the old one at each place.
Texture coordinates, colours and smooth-shading directions are kept. Draw it with an
ordinary `Mesh3d`. The triangles are laid out once and the fixed cost is paid per 110
triangles instead of per copy. `extras` does it with 500 crates, for its measurement:

From `examples/extras/src/lib.rs`, lines 488-498:

```rust
                // And once more as one mesh: every copy's triangles, laid out once.
                let places: Vec<Transform> = (0..COPIES).map(copy_place).collect();
                let all = meshes
                    .get(loaded.crate_mesh.mesh)
                    .unwrap()
                    .repeated(&places);
                let part = Mesh3d {
                    mesh: meshes.add(all),
                    ..loaded.crate_mesh
                };
                commands.spawn((part, CrateCopy));
```

`meshes.get(id)` is the crate's `Mesh`; `.repeated(&places)` is the big one;
`meshes.add` keeps it; and the `Mesh3d` is the crate's own with only the mesh swapped,
so that colour and texture stay.

It costs memory (144 bytes a triangle for every copy), and the copies are in view or
out of it together: make one such mesh per patch of ground, not one for the level. The
copies together may have at most 65 535 points: more stops the program with
"65 535 positions at most".

### Measured on a PC

Before it reports, `extras` draws 500 copies of the 12-triangle crate three ways and
prints what each cost. On a PC (a release build; all copies in view, mean of 50 frames;
the scene around them is the same in all three):

| 500 crates as | Listing | Queueing for the vector unit | Meshes handed over | The frame's work |
|---|---|---|---|---|
| 500 entities | 6 µs | 417 µs | 593 | 13.2 ms |
| one `Instances` | 3 µs | 397 µs | 593 | 13.3 ms |
| one mesh (`Mesh::repeated`) | 0 µs | 105 µs | 94 | 12.6 ms |

Read it with care: a PC is not a console, most of the frame's work on a PC is the
software model of the graphics chip filling pixels, and the timings move by a few
percent from run to run. What it does show is where the cost is: in the per-copy
hand-off, which only the one mesh removes. **On a console none of the three has been
measured.** Expect `Instances` to save the entity's share (the 170 ns each, and the
transform pass) and the one mesh to save most of the queueing.

### Settings and defaults

| Setting | What it is |
|---|---|
| `Instances::new(mesh: Mesh3d, capacity)` | Room for `capacity` copies; it never grows |
| `Instances::at(mesh, &[Transform])` | Exactly these copies, and room for no more |
| `push(place)` | One more copy: its number, or `None` when full |
| `set(index, place)`, `swap_remove(index)`, `clear()` | Moves a copy; takes one out (the last one takes its number); takes all out |
| `places()`, `len()`, `is_empty()`, `capacity()` | What it holds |
| `mesh` (a field) | What every copy looks like; may be changed at any time |
| `scenes.mesh_named(scene, name)` | The `Mesh3d` of a Blender object, to make copies of |
| `mesh.repeated(&[Transform])` | A new `Mesh` with a copy of this one at each place |

Nothing here is a Blender property: copies are placed in code. The places can come
from a level's [markers](../blender/names.md#marker-names-name-name001-name002).

### Try changing

All of these are edits to `examples/extras/src/lib.rs`. Run `./x pc extras --run` to
look and `./x pc extras --test` for the checks; `git checkout examples/extras` puts the
file back. Unchanged, all 19 checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| `Instances::new(crate_mesh, 120)` → `Instances::new(crate_mesh, 60)` | Half a field: the five nearest rows. `push` answered `None` sixty times and nobody looked (picture below) | Run: 16 pass; "120 crates are drawn from one entity", "the scene is in the picture" and "500 copies were drawn from one entity, and as one mesh" fail |
| `for n in 0..120 {` → `for n in 0..200 {` (the room stays 120) | Nothing changes: the last 80 calls of `push` answer `None` | All 19 checks still pass (read from `Instances::push` in `crates/bevy_ps2/src/instances.rs`, not run) |
| `commands.spawn((field, Transform::from_xyz(0.0, 0.0, -6.0)));` → `commands.spawn((field, bevy_ps2::Hidden, Transform::from_xyz(0.0, 0.0, -6.0)));` | The whole field is gone: `Hidden` on the entity hides every copy (picture under [Hiding](#hiding-an-entity-and-all-under-it)) | Run: 18 pass; "the scene is in the picture" fails (561 triangles drawn instead of 1617). "120 crates are drawn from one entity" still passes: `FrameStats::instances` counts copies before hidden ones are left out |
| `const COPIES: usize = 500;` → `const COPIES: usize = 100;` | In the test's measurement, a block of 100 crates instead of 500; the three lines it prints say "100 crates as ..." | All 19 checks still pass: the last one compares with `COPIES`, though its name says 500 (read from `checks`, not run) |
| `const COPIES: usize = 500;` → `const COPIES: usize = 3000;` | With `--test`: the measurement runs with entities and with one `Instances`, then the program stops in `Mesh::repeated` with "65 535 positions at most" | Run: the 18 checks made before the measurement pass, then `pc-test` reports a crash before a result |

![The field of crates with only its nearer half: five rows instead of ten](../images/models/instances-room-for-60.png)
*Row 1: room for 60. The copies that did not fit are simply not there.*

### Common mistakes

- **Some copies are missing**: `push` answered `None` because the room was full, and
  the answer was not looked at. Make the `Instances` with room for the most there will
  ever be.
- **The copies are not where they were put**: their places are relative to the
  entity's `Transform`, scale included.
- **After `swap_remove`, the wrong copy moves**: the last copy took the number of the
  one removed. Keep track of numbers yourself if copies have identities.
- **A patch made with `Mesh::repeated` pops in and out as a whole**: it is one mesh,
  and is in view or out of it as one. Make smaller patches.
- **Copies of a character do not animate, or do not change with distance**:
  `Instances` does not combine with a `Skin` or a `Lod`. Use entities for those.
- **Nothing is faster**: the hand-off per copy is still there with `Instances`. For
  scenery that stands still, use `Mesh::repeated`.

### Used in

Every example in which `Instances` or `.repeated` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `Instances` at `examples/draw-distance/src/lib.rs` line 261 | A row of posts |
| [`extras`](#the-extras-example) | `Instances` at `examples/extras/src/lib.rs` line 228; `.repeated` at line 493 | A field of 120 crates that is one entity; then 500 crates as entities, as one `Instances` and as one repeated mesh, timed |
| [`occluders`](../occluders.md#the-occluders-example) | `Instances` at `examples/occluders/src/lib.rs` line 393 | 90 bollards behind the blocks |
| [`rope`](../rope.md#the-rope-example) | `Instances` at `examples/rope/src/lib.rs` line 214 | The links of every rope |

### What it costs

Console status: **built for the console, not run on one yet**. None of the three ways
(entities, `Instances`, one mesh) has been measured on a console.

- `Instances` saves the entities; it does not save the hand-off to the vector unit.
  `Mesh::repeated` saves both and costs memory: 144 bytes a triangle for every copy.
  The reasons and the PC's numbers are under
  [`Instances`](#instances-one-entity-many-places) and
  [Measured on a PC](#measured-on-a-pc).
- `Instances` does not combine with a `Lod` or a `Skin`.

## Hiding an entity and all under it

Sometimes a thing must not be drawn for a while, though it is still there: a player
the camera has come too close to (better nothing than the inside of a head), a thing
that blinks after being hit, a model kept ready for later. Despawning it and spawning
it again would lose its state. [`Hidden`](../reference.md#hidden) is a component with no
fields: while it is on an entity, the meshes of that entity are left out of the
picture, **and those of its children, their children and so on**. Remove it and they
are back. The entities go on moving, animating and colliding.

### Hide and show

`walker` spawns a box that starts hidden. The `Hidden` is on the parent; the mesh is on
a child:

From `examples/walker/src/lib.rs`, lines 309-314:

```rust
    // A box that starts hidden, to show that `Hidden` leaves out what is under it: the
    // checks count the picture's triangles with it hidden and shown.
    let ghost = meshes.add(Mesh::cube(1.0));
    commands
        .spawn((Ghost, Hidden, Transform::from_xyz(2.5, 1.0, 10.0)))
        .with_child((Mesh3d::new(ghost, Color(230, 80, 80)), Transform::IDENTITY));
```

Later it shows the box by removing the component:

From `examples/walker/src/lib.rs`, lines 507-509:

```rust
            for ghost in &ghosts {
                commands.entity(ghost).remove::<Hidden>();
            }
```

### A real use: the camera inside the head

The character of `walker` is an entity with two children, a body and a head. When a
wall behind the character pushes the camera forward into its head, the system `hide`
hides all three with one component, and shows them again when the camera has backed
out:

From `examples/walker/src/lib.rs`, lines 414-430:

```rust
/// A wall right behind the character brings the camera into its head: then it is not
/// drawn, rather than seen from the inside.
fn hide(
    mut commands: Commands,
    cameras: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
    players: Query<(Entity, &Transform, Has<Hidden>), With<Player>>,
) {
    let (Ok(eye), Ok((player, at, hidden))) = (cameras.single(), players.single()) else {
        return;
    };
    let near = eye.translation.distance(at.translation + Vec3::Y * HEAD) < TOO_NEAR;
    if near && !hidden {
        commands.entity(player).insert(Hidden);
    } else if !near && hidden {
        commands.entity(player).remove::<Hidden>();
    }
}
```

- `Has<Hidden>` in a query is `true` for an entity that is hidden now.
- `near` is whether the camera is within `TOO_NEAR` (0.8 metres) of the head.
- The component is inserted and removed only when the answer *changes*, not every
  frame.

Like billboards and `Instances`, the work for `Hidden` is enlisted the first time one
is used: a game that never uses it has none of its code.

### Settings and defaults

`Hidden` has no fields: it is there or it is not.

| Setting | What it is |
|---|---|
| `Hidden` on an entity | Its [`Mesh3d`](../reference.md#mesh3d) and every `Mesh3d` under it are not drawn; on an [`Instances`](../reference.md#instances), none of its copies are |
| `Has<Hidden>` in a query | Whether an entity carries `Hidden` itself (not whether something above it does) |

Nothing here is a Blender property: it is set in code.

### Try changing

The first rows are edits to `examples/walker/src/lib.rs` (`./x pc walker --test`,
`git checkout examples/walker`), the others to `examples/extras/src/lib.rs`, which has
more kinds of things to hide. `Hidden` is not imported there, so the edits write
`bevy_ps2::Hidden`.

| Change | What you see | What the checks report |
|---|---|---|
| `walker`: `.spawn((Ghost, Hidden, Transform` → `.spawn((Ghost, Transform` | The red box is there from the first frame | 14 pass; "a hidden box and what is under it are not drawn; shown, they are" fails |
| `walker`: `const TOO_NEAR: f32 = 0.8;` → `const TOO_NEAR: f32 = 0.0;` | The character is never hidden: backed into a wall, the camera looks at the inside of its head | 14 pass; "backed into a wall, the camera comes into the head and the character is hidden" fails |
| `extras`: `commands.spawn((field, Transform::from_xyz(0.0, 0.0, -6.0)));` → `commands.spawn((field, bevy_ps2::Hidden, Transform::from_xyz(0.0, 0.0, -6.0)));` | All 120 crates are gone: `Hidden` on an `Instances` hides every copy (first picture below) | 18 pass; "the scene is in the picture" fails (561 triangles instead of 1617) |
| `extras`: after the line `Puppet,` in `setup`, add a line `bevy_ps2::Hidden,` | The fish is gone, and so is the small box on its fin: the box became a child of the fin's bone, which is under the hidden entity (second picture below) | 18 pass; "the scene is in the picture" fails (1405 triangles; it wants more than 1440). All the checks about the fish's animation and "the box follows the fin" still pass: a hidden entity goes on animating |
| `extras`: after the line `Card(TREE),` add a line `bevy_ps2::Hidden,` | Nothing changes: the three cards are billboards, and `Hidden` leaves out meshes only | All 19 checks still pass, with the same checksum `0x45d6fbfa` |

All five rows were run.

![The extras scene without its field of crates: the billboards, the box, the rock and the fish are still there](../images/models/hidden-field.png)
*Row 3: `Hidden` on the `Instances`.*

![The extras scene without the fish above the crates](../images/models/hidden-fish.png)
*Row 4: `Hidden` on the fish's root. Compare with the unchanged picture under
[Try changing](#try-changing) of the billboards.*

### Common mistakes

- **A hidden character still casts its round shadow**: `Hidden` hides meshes. A
  [`BlobShadow`](../reference.md#blobshadow) on a hidden entity stays; remove it or
  hide it your own way.
- **A hidden enemy still hits the player**: nothing else stops. A hidden entity goes
  on moving, animating and colliding. To switch a thing off altogether, despawn it or
  make its own systems skip it.
- **A billboard does not hide**: `Hidden` leaves out `Mesh3d`s only.
- **`Has<Hidden>` is `false` for a child of a hidden entity**: the component is on the
  parent. The child is not drawn all the same.

### Used in

Every example in which `Hidden` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](../city.md#the-city-example) | `Hidden` at `examples/city/src/lib.rs` line 372 | The two grounds of a tile that do not show |
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `Hidden` at `examples/draw-distance/src/lib.rs` line 256 | A crate the game hides itself, kept apart from the distance |
| [`occluders`](../occluders.md#the-occluders-example) | `Hidden` at `examples/occluders/src/lib.rs` line 475 | A block the game hid hides nothing |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `Hidden` at `examples/projectiles/src/lib.rs` line 412 | The rounds at rest in the magazine |
| [`walker`](../characters.md#the-walker-example) | `Hidden` at `examples/walker/src/lib.rs` line 313 | Hides the character, its body and its head when a wall brings the camera into the head; a box that starts hidden and is then shown proves that children are left out too |

### What it costs

Console status: **built for the console, not run on one yet**. `walker` checks it on a
PC and on the web.

- Once a frame, in a game that has used it: the hidden entities and everything under
  them are listed, and the frame's list of meshes is gone through once to leave them
  out. Nothing per triangle.
- It hides meshes. A [`BlobShadow`](../reference.md#blobshadow) on a hidden entity
  stays.
- Nothing else stops: a hidden entity goes on moving, animating and colliding.

## The `extras` example

### What it shows

More for models, in one scene: a field of crates that is one entity, pictures that face
the camera, a rock that changes to coarser meshes at 12 and 24 metres, a fish that
mixes and cross-fades its animations with its tail's beats counted, and a box riding
on its fin. This chapter tours the first two, **the copies and the billboards**. The
rock belongs to [Levels of detail](../lod.md), the fish and the box to
[Animation](../animation.md).

![A green field seen from above: three magenta cards standing in a row, a cyan square, a pale see-through square, a blue square, a dark box, and a field of small crates behind](../images/examples/extras.png)
*`extras` once its camera has come round: 120 crates from one entity, seven billboards
(one of them inside the dark box, never seen), and above the crates the fish with the
small orange box on its fin.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc extras --run` |
| In a browser | `./x web extras --run` |
| On a console | `./x ps2 extras --release --run` |
| Its checks | `./x pc extras --test`, `./x web extras --test`, `./x ps2 extras --release --test` |

### Controls

None: it runs by itself, and nothing in it reads the controller or the keys that stand
in for it on a PC ([the fixed layout](../input.md#keyboard-and-mouse)). The first nine
seconds are a script: for three seconds the camera goes round the scene, from one side
to the other; from the third to the seventh second the rock slides away and back; the
fish changes what it plays at seconds 2, 4 and 6.

In the PC's window and on the web page the script plays without the checks and the
measurement, and nothing is held still at its end. Press F1 (or "Play by itself" on
the page) to start it again exactly as the tests run it: then everything is held still
after 8.5 seconds, and 500 more crates appear three times over for the measurement.

### Its assets

Three files in `examples/extras/assets/`, all exported from the Blender file
`examples/extras/art/Extras.blend`:

| File | What it is | Used for |
|---|---|---|
| `props/PROP_Crate.glb` | The textured crate of `gallery`: the object `Crate`, 12 triangles | the copies |
| `props/PROP_Rock.glb` | Three objects: `Rock` (320 triangles), `Rock_LOD1` (80, `LodDistance` 12) and `Rock_LOD2` (20, `LodDistance` 24) | [levels of detail](../lod.md) |
| `characters/CH_Lumen.glb` | The fish of `puppet`, with two events written on its armature as custom properties | [animation](../animation.md) |

The build converts each `.glb` into the file the console reads. To change one, open
`Extras.blend`, change it, and export the collection again as
[From Blender to the PS2](../BLENDER.md) describes; the next build converts it. The
billboards' pictures are not files: the example paints them in code.

### A tour of the source

Everything is in `examples/extras/src/lib.rs` (845 lines); `src/main.rs` only calls
it. In reading order, with the parts of other chapters only named:

**1. The `App`.**

From `examples/extras/src/lib.rs`, lines 176-194:

```rust
fn main() {
    println!("extras");
    App::new()
        // The frame clock: the camera's way round is the same frame by frame on every
        // machine, so the billboards are looked at from the same places each run. (With
        // the machine's clock a slow machine skips ahead and looks from elsewhere.)
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Script>()
        .add_systems(Startup, setup)
        // Every scene spawned gets its `Lod`s from the names of its objects.
        .add_systems(Update, (direct, lods_from_names))
        .add_systems(First, checks)
        .run();
}
```

`Clock::Frame` makes time advance by exactly one TV frame per update
([A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame)), so the
camera is at the same place in the same frame on every machine. `setup` runs once;
`direct` (the script) and the engine's own `lods_from_names` run every frame; `checks`
runs at the start of every frame and looks at the picture the frame before showed.
Note what is *not* there: nothing registers billboards, `Instances` or anything else of
this chapter. Their work is enlisted when the first such component is spawned.

**2. `card`** paints a billboard's picture: 16 by 16 texels of one colour with a clear
rim one texel wide, so that a check can tell the picture from its surroundings.

From `examples/extras/src/lib.rs`, lines 196-206:

```rust
/// A picture of one colour with a clear rim one texel wide.
fn card(display: &mut Display, color: Color) -> TextureId {
    let mut pixels = [0u32; 16 * 16];
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = (i % 16, i / 16);
        if (1..15).contains(&x) && (1..15).contains(&y) {
            *pixel = color.pixel() & 0xFF_FFFF | 0x80 << 24;
        }
    }
    display.load_texture(16, 16, &pixels)
}
```

The rim's pixels stay 0: alpha 0, below the billboard's `cutout` of 128, so they are
left out.

**3. `setup`** spawns the camera and an unlit ground, then, in this order: the field
of crates ([quoted above](#instances-one-entity-many-places)); the seven billboards
(quoted under [Billboards](#billboards)); the rock, which `lods_from_names` turns into
one entity with a [`Lod`](../lod.md#level-of-detail-by-distance); the fish with its
[`AnimationBlend` and `AnimationEvents`](../animation.md); and the box with a
[`BoneAttachment`](../animation.md) to the fish's fin. The camera starts where the script
will first put it:

From `examples/extras/src/lib.rs`, lines 215-221:

```rust
    commands.spawn((Camera3d::default(), eye_at(0.0)));
    let unlit = |mesh, color| Mesh3d {
        unlit: true,
        ..Mesh3d::new(mesh, color)
    };
    let ground = meshes.add(Mesh::cuboid(Vec3::new(80.0, 0.2, 80.0)));
    commands.spawn((unlit(ground, GROUND), Transform::from_xyz(0.0, -0.1, 0.0)));
```

The ground and the box are unlit so that the checks can compare pixels with exact
colours.

**4. `eye_at` and `direct`: the script.** The camera's place is a function of time:

From `examples/extras/src/lib.rs`, lines 317-323:

```rust
/// Where the camera is `seconds` into the script: on its way round the scene, 14 m
/// from the middle and 9 m up, from one side (−1 radian) to the other (+1).
fn eye_at(seconds: f32) -> Transform {
    let angle = (seconds / ROUND_SECONDS).clamp(0.0, 1.0) * 2.0 - 1.0;
    let (sin, cos) = (ps2_rt::float::sin(angle), ps2_rt::float::cos(angle));
    Transform::from_xyz(14.0 * sin, 9.0, 14.0 * cos).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y)
}
```

`direct` adds each frame's time to the script's clock and puts the camera there:

From `examples/extras/src/lib.rs`, lines 337-343:

```rust
    script.seconds += time.delta_secs();
    let now = script.seconds;
    if now <= ROUND_SECONDS + 0.1
        && let Ok(mut eye) = cameras.single_mut()
    {
        *eye = eye_at(now);
    }
```

Going round is what tests the billboards: a card that did not turn with the camera
would be seen from the side somewhere on the way. The rest of `direct` slides the rock
and tells the fish what to play. When the checks are due and the example plays by
itself (`bevy_ps2::self_play()`), it also holds everything that moves, the animated
billboard included, so that the last picture is the same on every run.

**5. `checks`: looking at the picture.** Three times on the camera's way round (at
0.5, 1.5 and 2.5 seconds) it takes a copy of the screen. For each card it works out
where five points of the card should be *in the world* (the middle, and most of the
way to each edge), turns each into a pixel with
[`View::world_to_screen`](../camera.md), and asks whether that pixel has the card's
colour:

From `examples/extras/src/lib.rs`, lines 554-571:

```rust
            for (billboard, card, at) in &cards {
                let size = billboard.size;
                let (across, along) = if billboard.upright {
                    (Vec3::new(right.x, 0.0, right.z).normalize(), Vec3::Y)
                } else {
                    (right, up)
                };
                let middle = at.translation() + along * (billboard.offset.y * size.y);
                for (x, y) in [
                    (0.0, 0.0),
                    (-0.38, 0.0),
                    (0.38, 0.0),
                    (0.0, -0.38),
                    (0.0, 0.38),
                ] {
                    let point = middle + across * (x * size.x) + along * (y * size.y);
                    whole &= pixel_at(&view, &snap, point) == Some(card.0.pixel() & 0xFF_FFFF);
                }
```

`right` and `up` are the camera's own directions. The check computes for itself where
a card that faces the camera must be, so it fails if the engine turned the card any
other way. It also counts the rows of the card's colour down its middle, to compare an
upright card's height with a fully facing one's; looks at the pixel in the middle of
the box (the box's colour, not the card's inside it); and at the soft card's pixel
(lighter than the ground in every channel, and not white). The animated billboard is
looked at every fourth frame, and both of its colours must have been seen.

At 8.5 seconds the checks are made:

From `examples/extras/src/lib.rs`, lines 710-721:

```rust
    t.check(
        "every card faces the camera all the way round",
        seen.looks == 3 && seen.cards_whole == 3,
    );
    t.check(
        "a billboard behind a mesh is hidden by it",
        seen.inside_hidden == 3,
    );
    t.check(
        "a soft billboard is mixed with what is behind it",
        seen.soft_mixed == 3,
    );
```

From `examples/extras/src/lib.rs`, lines 740-744:

```rust
    t.check("seven billboards are drawn", seen.most_billboards == 7);
    t.check(
        "120 crates are drawn from one entity",
        seen.instances == 120 && fields.iter().count() == 1,
    );
```

`seen.most_billboards` and `seen.instances` are the most that
`FrameStats::billboards` and `FrameStats::instances` ever were.

**6. The measurement.** After the checks, and before reporting, 500 crates are spawned
as 500 entities:

From `examples/extras/src/lib.rs`, lines 833-836:

```rust
    // Before reporting: the measurement, first with 500 crates as 500 entities.
    for n in 0..COPIES {
        commands.spawn((loaded.crate_mesh, copy_place(n), CrateCopy));
    }
```

`loaded.crate_mesh` is a `Mesh3d`, which is `Copy`: the same value on 500 entities.
After 10 frames to settle and 50 measured ones they are despawned and the same 500
places are given to one `Instances`:

From `examples/extras/src/lib.rs`, lines 481-486:

```rust
                // The same copies again, as one entity.
                let mut field = Instances::new(loaded.crate_mesh, COPIES);
                for n in 0..COPIES {
                    field.push(copy_place(n));
                }
                commands.spawn((field, CrateCopy));
```

and after 60 more frames to one repeated mesh
([quoted above](#meshrepeated-one-mesh-of-many-copies)). Each time the frame's
counters ([Frame counters](../debugging/counters-and-example.md#frame-counters)) are summed and their means
printed, which is where the table under [Measured on a PC](#measured-on-a-pc) comes
from. Then the last check is made and the report printed.

### What it checks

19 checks (`./x pc extras --test`); the program prints each with `ok` or `FAIL`:

- 500 copies were drawn from one entity, and as one mesh
- every card faces the camera all the way round
- a billboard behind a mesh is hidden by it
- a soft billboard is mixed with what is behind it
- an upright billboard is as much shorter seen from above as the camera's slope
- a billboard shows a sprite animation's frames
- seven billboards are drawn
- 120 crates are drawn from one entity
- the rock's coarser meshes come from its objects' names
- the mesh is swapped at the distances from Blender
- each way once, without flicker
- a coarser mesh is fewer triangles drawn
- half and half bends less than swimming and more than idling
- the two animations are kept in step
- a cross-fade ends with the new animation playing alone
- events from Blender and from code are sent once each time
- the events from Blender are in the file
- the box follows the fin
- the scene is in the picture

(The program makes the first one last, after its measurement, and prints it last.)

What they prove:

- **"every card faces the camera all the way round"**: from three places on the
  camera's way, each of the four visible cards shows its colour at its middle and
  towards all four edges, where a card turned to the camera must be.
- **"a billboard behind a mesh is hidden by it"**: billboards use the depth buffer.
- **"a soft billboard is mixed with what is behind it"**: `.soft()` and `opacity`
  blend; the pixel is between the ground's colour and white.
- **"an upright billboard is as much shorter seen from above as the camera's slope"**:
  `.standing()` keeps a card vertical. Its height on screen, against the fully facing
  card's, is what the camera's slope gives, within the rows that rounding allows, and
  always below 1: a card that turned fully would fail.
- **"a billboard shows a sprite animation's frames"**: both the red and the blue frame
  were seen at the billboard's place.
- **"seven billboards are drawn"**: `FrameStats::billboards` counts them, the hidden
  one included: it is drawn, and loses to the box pixel by pixel.
- **"120 crates are drawn from one entity"**: `FrameStats::instances` is 120 and there
  is exactly one `Instances`.
- **"500 copies were drawn from one entity, and as one mesh"**: during the
  measurement, 620 copies were counted at once (the field's 120 and 500 more), one
  `Instances` is left at the end, and the last frame drew more than 6000 triangles.
- **The four about the rock** belong to
  [Levels of detail](../lod.md#level-of-detail-by-distance): the `Lod` came from the
  objects' names, switched at the distances from Blender, once each way, and drew
  fewer triangles.
- **The six about the fish and the box** belong to [Animation](../animation.md): mixing,
  keeping in step, cross-fading, events, and following a bone.
- **"the scene is in the picture"**: more than 1440 triangles were drawn in the last
  frame, and no level of detail was reduced to save time.

The program also prints a checksum of its last picture, `0x45d6fbfa` unchanged. It is
the software model's: nothing compares it, because the example has not run on a
console.

### Ideas to change

Edits to `examples/extras/src/lib.rs`; `git checkout examples/extras` puts it back.
More are under [Try changing](#try-changing) (billboards) and
[Try changing](#try-changing-1) (copies).

| Change | What happens |
|---|---|
| `SpriteAnimation::new(sheet, 0, 1, 0.4)` → `SpriteAnimation::new(sheet, 0, 1, 4.0)` | The animated square stays red for four seconds before it turns blue. Run: 18 checks pass; "a billboard shows a sprite animation's frames" fails, because the blue frame does not come while the checks look |
| `for x in [-3.0, 0.0, 3.0] {` → `for x in [-3.0, 3.0] {` | Two trees instead of three. Run: 18 checks pass; "seven billboards are drawn" fails (it prints `6 billboards`) |
| The animated billboard's `Transform::from_xyz(2.0, 0.8, 5.0),` → `from_xyz(2.0, 0.8, -150.0),` | It is gone: its middle is beyond the camera's `far` of 100 metres, and a billboard is drawn whole or not at all. "seven billboards are drawn" and "a billboard shows a sprite animation's frames" fail (read from `place` and `draw` in `crates/bevy_ps2/src/billboard.rs`, not run) |
| `const SKY: Color = Color(96, 140, 190);` → `Color(200, 120, 60)` | An orange sky. All 19 checks still pass: no check reads a pixel of the sky (read from `checks`, not run) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](../2d.md#sprites) | `TextureId` at `src/lib.rs` line 197 |
| [Sprite sheets and animation](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 272; `SpriteAnimation` at line 275 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 334; `.animation` at line 295 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 295 |
| [Bones and skins](../animation/bones.md#bones-and-skins) | `Skin` at `src/lib.rs` line 427 |
| [Bone names](../animation/bones.md#bone-names) | `BoneAttachment` at `src/lib.rs` line 310 |
| [Mixing and cross-fading animations](../animation/mixing-and-events.md#mixing-and-cross-fading-animations) | `AnimationBlend` at `src/lib.rs` line 300 |
| [Animation events](../animation/mixing-and-events.md#animation-events) | `AnimationEvents` at `src/lib.rs` line 301; `AnimationEvent` at line 440 |
| [The `Event.<animation>.<name>` property](../animation/mixing-and-events.md#the-eventanimationname-property) | `"Event.` in `assets/characters/CH_Lumen.glb` |
| [Things attached to bones](../animation/mixing-and-events.md#things-attached-to-bones) | `BoneAttachment` at `src/lib.rs` line 310 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Lumen.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 186 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 210; `SceneId` at line 108 |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_Crate.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Lumen.glb` |
| [World to screen and screen to world](../camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 397; `View` at line 396 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 409 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 182 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 183 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 357 |
| [Markers and templates](../levels/placing.md#markers-and-templates) | `.spawn_prop` at `src/lib.rs` line 286 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 478 |
| [Level of detail by distance](../lod.md#level-of-detail-by-distance) | `Lod` at `src/lib.rs` line 422; `lods_from_names` at line 191 |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](../lod.md#name_lod1-_lod2-_lod3-object-names) | `"_LOD` at `src/lib.rs` line 776; `lods_from_names` at line 191 |
| [The `LodDistance` property](../lod.md#the-loddistance-property) | `"LodDistance"` in `assets/props/PROP_Rock.glb` |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 109; `Camera3d` at line 215 |
| [Billboards](#billboards) | `Billboard` at `src/lib.rs` line 241 |
| [Many copies of one mesh](#many-copies-of-one-mesh) | `Instances` at `src/lib.rs` line 228; `.repeated` at line 493 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 173 |

- **Engine types:** [`AnimationBlend`](../reference.md#animationblend),
  [`AnimationEvent`](../reference.md#animationevent),
  [`AnimationEvents`](../reference.md#animationevents),
  [`AnimationPlayer`](../reference.md#animationplayer),
  [`Billboard`](../reference.md#billboard),
  [`BoneAttachment`](../reference.md#boneattachment),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Instances`](../reference.md#instances),
  [`Lod`](../reference.md#lod), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Skin`](../reference.md#skin),
  [`SpriteAnimation`](../reference.md#spriteanimation),
  [`SpriteSheet`](../reference.md#spritesheet), [`TextureId`](../reference.md#textureid),
  [`View`](../reference.md#view). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 3 files in `examples/extras/assets/`, exported from `art/Extras.blend`
  ([From Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

### Console status

Not run on a console yet. It passes its checks on a PC and in a browser, and it
compiles for the console.

### Files

`examples/extras/src/lib.rs` is the program; `examples/extras/assets/` holds the fish,
the rock and the crate; `examples/extras/art/Extras.blend` is their source.

### See also

- [Levels of detail](../lod.md) for the rock, [Animation](../animation.md) for the fish and
  the box on its fin.
- [`gallery`](../examples/gallery.md): the crate and other props from Blender, one at a
  time.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
