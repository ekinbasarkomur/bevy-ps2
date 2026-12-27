# Collision

Collision is how a game finds out what touches what: where the floor is, whether a wall
is between two points, where a moving ball first meets the level, who has walked into
a doorway. This chapter is about the questions you can ask, and what you make in
Blender so that there is something to ask them of.

![A yellow player seen from behind walks towards a doorway in a brown wall; the red door has slid up; the text says COINS 1/3, DOOR OPEN, SEEN](images/collision/bumps-on-the-plate.png)
*`bumps`: the player stands on a trigger that has opened the door, has taken a coin by
touching it, and is seen by the watcher (the dark post beyond the doorway) along a
ray.*

This is not a physics engine. Nothing is pushed about, stacked or joined: you ask
(what is under here? what does this line hit? what overlaps this?) and your game
decides what the answers mean.

There are two kinds of thing to ask about, and they do not know of each other:

- **the level's collision**: triangles that stand still, made in Blender or in code.
  You ask it with a point, a line or a moving shape, whenever you like;
- **colliders**: a ball or a box on an entity that moves. Once a frame the engine
  lists every pair of them that overlaps.

**Console status.** Loading a level's collision, `ground` and `push_out` have run on a
real PlayStation 2, and so have [ragdolls](collision/ragdolls.md) and
[ropes](rope.md). Everything else in this chapter passes its checks on a PC and in a
browser and is built for the console, not run on one yet; times marked "expected" are
worked out from PC measurements, not measured.

## In this chapter

| You want | Use | Part |
|---|---|---|
| A floor and walls from Blender | a `COL_` collection, [`Collision`](reference.md#collision) | [Level collision from Blender](#level-collision-from-blender) |
| An unseen wall in the level itself | the `ColliderMarker` property | [The `ColliderMarker` property](#the-collidermarker-property) |
| Line of sight, where a shot lands, a camera that stays out of walls | `Collision::ray`, `Collision::segment` | [Rays](#rays) |
| Something that moves and must not pass through walls | `Collision::sweep_ball`, `Collision::sweep_capsule` | [Sweeps: things that move](collision/sweeps.md#sweeps-things-that-move) |
| How far is the nearest wall? Is there room to stand up? | `closest_point`, `overlap_ball`, `overlap_capsule` | [The nearest surface, and overlaps](collision/sweeps.md#the-nearest-surface-and-overlaps) |
| Pick-ups, hits, "what is near me" | [`Collider`](reference.md#collider), [`Overlaps`](reference.md#overlaps) | [Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers) |
| A place that does something when walked into | the `Trigger` property in Blender | [Trigger zones](collision/colliders-and-triggers.md#trigger-zones) |
| A figure that goes limp, a chain, a net (0.8 ms a step for 17 points on a console; nothing while it sleeps) | [`Ragdoll`](reference.md#ragdoll) | [Points and sticks](collision/ragdolls.md#points-and-sticks-ragdoll) |
| A rope between two things | [`Rope`](reference.md#rope) | [Ropes and chains](rope.md#ropes-by-component) |
| What all this costs, and how large a level can be | | [What collision costs, and its limits](collision/costs.md#what-collision-costs-and-its-limits) |

The two examples, each read through from its first line: [`sweeps`](collision/sweeps.md#the-sweeps-example)
(a ball and a capsule moved by sweeps) and [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) (a walk that
uses everything else).

Built on these, in chapters of their own: a player that walks, climbs steps and jumps
([A character that walks and jumps](characters.md)); a dash, a slide or a push that
walls stop ([Moves that are not a walk](characters/moves.md)); a guard that sees, and the
ground under a thing ([Seeing and sensing](sight.md)); a blade or a ball that hurts
([Hits](hits.md)); a door to another level
([Doors and level flow](levels/flow.md#the-levelexit-property)); edges to grab and climbing
([Ledges, grabbing and climbing](climbing.md), [Climbing](climbing/climb.md)); and a
shot or a swing that says which entity it hit ([Shots, swings and aiming](aim.md)).

## Level collision from Blender

What you see in a level is too detailed to bump into: a wall of two hundred triangles
is, for walking, one flat face. So a level is two collections with the same name:
`LVL_Yard` is what you see, `COL_Yard` what you collide with. The `COL_` collection's
triangles become the level's [`Collision`](reference.md#collision), which is never
drawn.

### The Blender side

1. Beside the collection `LVL_Yard`, make a collection `COL_Yard`.
2. Model it plainly: boxes for walls, a plane for the ground, ramps for stairs. A few
   hundred triangles are plenty.
3. Give the collection a glTF exporter that writes `assets/collision/COL_Yard.glb`.

![Blender's Outliner with five collections: LVL_Yard, COL_Yard, PROP_Lantern, CH_Walker and DEV_Notes, each with its objects](images/blender/collections.png)
*`COL_Yard` beside `LVL_Yard`: the same name after the prefix.*

The naming rule and the exporter's settings are in
[`COL_<Name>` collections](blender/names.md#col_name-collections).

### The smallest working code

`examples/dusk` loads its level by name and keeps the number it gets back:

From `examples/dusk/src/lib.rs`, lines 108-118:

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
    commands.insert_resource(Yard { level });
```

and asks the collision how high the floor is under a bouncing ball:

From `examples/dusk/src/lib.rs`, lines 150-153:

```rust
    let floor = scenes
        .collision(yard.level)
        .and_then(|collision| collision.ground(Vec3::new(x, 10.0, z), 0.0))
        .unwrap_or(0.0);
```

- `load_level("Yard", ...)` reads `LVL_Yard` and, if there is one, `COL_Yard`. It runs
  once, in `Startup`, and the game stands still until the files are in.
- `scenes.spawn` makes the entities you see. The collision is not an entity: it stays
  inside `Scenes`.
- `scenes.collision(level)` gives the `Collision`, or `None` for a level without any.
  Asking costs nothing until you ask.
- `ground(point, step)` is the height of the floor under a point, or `None` over a hole.

### The two questions for walking: `ground` and `push_out`

`examples/scene` checks both against places it knows:

From `examples/scene/src/lib.rs`, lines 323-338:

```rust
    let collision = scenes.collision(game.level);
    // COL_Hamlet has 40 triangles, the pond's block 10.
    t.check(
        "the level's collision came with it",
        collision.is_some_and(|c| c.len() == 50),
    );
    if let Some(collision) = collision {
        t.check(
            "the ground is under the player",
            collision.ground(Vec3::new(0.0, 0.6, 8.0), 0.0) == Some(0.0),
        );
        let into_hut = collision.push_out(Vec3::new(-4.0, 0.6, 0.8), 0.4);
        t.check(
            "the hut's wall pushes back",
            (into_hut.z - 1.0).abs() < 0.01,
        );
```

- **`ground(point, step)`** looks straight down from `point` and answers the highest
  floor that is not more than `step` metres above it. With `step` 0.3 a floor up to
  0.3 m above the feet still counts: that is how a walker climbs a kerb. A surface is
  a floor when it is within 60° of level and faces up; anything steeper is a wall.
- **`push_out(centre, radius)`** takes a ball that may overlap walls and answers where
  it ends up when pushed out of them. Call it with where the player wants to be, and
  sliding along walls comes for free. Above, a ball of 0.4 m put 0.2 m into the hut's
  wall comes back to 0.4 m from it.

A [`Character`](characters.md) asks both for you every frame.

### A level made in code

A level without a scene file builds its collision from triangles, three corners each,
anticlockwise seen from the front. `examples/bumps` makes every box of its yard twice,
as a mesh to see and as twelve triangles to bump into:

From `examples/bumps/src/lib.rs`, lines 306-316:

```rust
    // The yard: every box is a mesh to see and twelve triangles to bump into.
    let mut fixed = Vec::new();
    for (low, high, color) in BLOCKS {
        fixed.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    fixed.extend(RAMP_TRIANGLES.map(|triangle| triangle.map(|corner| RAMP[corner as usize])));
```

A `Collision` is not edited in place. When the door opens, `bumps` builds it again
from the triangles without the door:

From `examples/bumps/src/lib.rs`, lines 96-107:

```rust
impl Yard {
    /// Collision is not edited in place: when the door moves, it is built again from
    /// the triangles. That allocates, which is fine now and then, not every frame.
    fn rebuild(&mut self, door_open: bool) {
        let mut triangles = self.fixed.clone();
        if !door_open {
            triangles.extend_from_slice(&self.door);
        }
        self.collision = Collision::from_triangles(triangles);
        self.door_open = door_open;
    }
}
```

`bumps` keeps its `Collision` in a resource of its own. To have it named like a loaded
level's (a [follow camera](camera.md#the-right-stick-and-keeping-out-of-walls) and blob
shadows ask `Scenes` for it), hand it over, as `examples/cameras` does:

From `examples/cameras/src/lib.rs`, lines 213-214:

```rust
    let level = scenes.add_collision(Collision::from_triangles(triangles));
    commands.insert_resource(Level(level));
```

`scenes.set_collision(level, collision)` then puts a new one in its place: `gleamway`
does that when its gate opens.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `scenes.load_level(name, ..)` | | Loads `LVL_<name>` and, if it exists, `COL_<name>` |
| `scenes.collision(level)` | | The level's `Collision`, or `None` |
| `ground(point, step)` | | The height of the floor under a point; `None` over a hole or off the level |
| `push_out(centre, radius)` | | Where a ball ends up when moved out of the walls it overlaps |
| `Collision::from_triangles(triangles)` | | Collision for a level made in code; at most 65,535 triangles are kept |
| `scenes.add_collision(collision)` | | Gives such a level a `SceneId` like a loaded one |
| `scenes.set_collision(level, collision)` | | Puts new collision in a level's place (a door that opened) |
| `collision.len()`, `collision.triangle(number)` | | How many triangles; the corners of one |
| Floor or wall | 60° | A surface within 60° of level is floor, otherwise wall |
| Lookup cell | 4 m | The side of the squares the triangles are sorted into ([Choosing the cell size](collision/costs.md#choosing-the-cell-size)) |
| `scenes.use_converter_cells(on)` | off | Use the cell the converter chose for each `COL_` file instead |

### Try changing

The first two are edits to `examples/bumps/src/lib.rs`, the third to
`examples/sweeps/src/lib.rs`. `./x pc bumps --run` shows it (press F1 to let the script
walk), `./x pc bumps --test` runs the checks, `git checkout examples/bumps` puts the
file back.

| Change | What you see | What the checks report |
|---|---|---|
| The door moves but the collision is not built again: delete `yard.rebuild(open);` in `react` | The door slides up and the player walks on the spot in the open doorway, held by a door that is no longer drawn. The text still says DOOR SHUT and HIDDEN (pictures below) | 13 passed, 6 failed: "walking onto the plate and off it sends one message each" (the player never gets off it), "the finish trigger was reached", "the three coins were taken by touching them", "the watcher saw the player only once the door was open", "the camera came forward for the wall and never looked through one", "the ramp was walked up and the gap jumped" |
| The yard's boxes are drawn but not collided with: delete `fixed.extend(block(low, high));` in `setup` | The yard looks the same and the player falls through its ground, is put back in the middle of the yard by `walk` (which does that below −10 m), and falls again, for ever. Only the ramp and the door are left to collide with | 6 passed, 13 failed: everything that needs a floor or a wall, from "the kerb was climbed and left without a hop" to "a ray that is too short, or over the wall, meets nothing" |
| In `sweeps`, cells of 1 m: `Collision::from_triangles(triangles())` becomes `Collision::from_triangles_with_cell(triangles(), 1.0)` | Nothing changes on the level: the ball and the capsule end where they did. The top line counts more cells and, in most frames, fewer triangles | All 12 checks still pass. The program prints the same 12 bounces and the same place for the walker; the most triangles in a frame are 212 instead of 258, and the last frame looked into 14 cells instead of 5 |
| A floor whose corners go clockwise seen from above | `ground` does not see it: it answers `None` there and a character falls through. Rays and sweeps still hit it, from both sides | Decided in `Collision::surface_raw` (`crates/bevy_ps2/src/scene.rs`): a surface that does not face up is skipped |
| `ground` asked from under the floor: a point 1 m below it, `step` 0 | `None`, or a lower floor if there is one: only floors at most `step` above the point count | The same function: `height <= point.y + step` |
| A cell smaller than half a metre: `from_triangles_with_cell(triangles, 0.1)` | Nothing changes: `cell_size()` answers 4.0. A cell over 32 m becomes 32 | `Collision::from_triangles_with_cell` (the same file) |

![The bumps yard seen from close behind the yellow player, who is through the doorway; the text says DOOR OPEN and SEEN](images/examples/bumps.png)
![The same frame without the rebuild: the red door has slid up, the player stands in the empty doorway, the text says DOOR SHUT and HIDDEN](images/collision/bumps-no-rebuild.png)
*Frame 150 of `bumps` as it is (above), and with `yard.rebuild(open);` deleted (below):
what is drawn has moved, what is collided with has not.*

### Common mistakes

- **The player falls through a floor you can see**: the floor is in `LVL_` only. What
  is drawn is never collided with; put a plane in `COL_`.
- **`scenes.collision(level)` is `None`**: the level was loaded with `scenes.load`
  (which reads one scene file and nothing else) and not `load_level`, or no
  `assets/collision/COL_<Name>.glb` was exported, or its name differs from the
  `LVL_` file's.
- **A floor that nothing stands on**: its face points down. In Blender, turn on Face
  Orientation and flip the red faces (Mesh → Normals → Flip).
- **`ground` answers `None` on a slope**: it is steeper than 60°, so it is a wall.
- **The game stutters when a door opens**: the collision is built again every frame
  instead of once when the door changes.
- **A door in `COL_` that never opens**: the triangles of a loaded level cannot be
  taken out one by one. Leave the door out of `COL_` and block it with something of
  your own (a second `Collision` asked as well, as `gleamway` does with its gate).

### Used in

Every example in which `Collision`, `.collision` or `.push_out` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](characters/intent.md#the-actors-example) | `Collision` at `examples/actors/src/lib.rs` line 231 | Not from Blender: two triangles made in code |
| [`aim`](aim/assist.md#the-aim-example) | `Collision` at `examples/aim/src/lib.rs` line 208 | A floor and a wall built in code, for the aim assist's line of sight |
| [`bot`](ecs/the-bot.md#the-bot-example) | `.collision` at `examples/bot/tests/guide.rs` line 557 | Only in the old code its guide test keeps |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Collision` at `examples/bumps/src/lib.rs` line 92; `.collision` at line 104 | The yard built in code, and built again when the door opens or shuts |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Collision` at `examples/cameras/src/lib.rs` line 213; `.collision` at line 377 | A yard built in code and handed to `Scenes` with `add_collision`, so that the follow camera stays out of its walls |
| [`city`](city.md#the-city-example) | `.collision` at `examples/city/src/tour.rs` line 810 | The checks look for what is hidden behind walls |
| [`climb`](climbing/climb.md#the-climb-example) | `Collision` at `examples/climb/src/lib.rs` line 101; `.collision` at line 356 | A climbing wall built in code, kept beside its ledges |
| [`debugs`](debugging/counters-and-example.md#the-debugs-example) | `Collision` at `examples/debugs/src/lib.rs` line 142 | A small level handed to `Scenes`, to be drawn by the debug tools |
| [`doors`](levels/flow.md#the-doors-example) | `.collision` at `examples/doors/src/lib.rs` line 345 | The floor of the level that is in, for the ball that rolls on it |
| [`dusk`](lighting/examples.md#the-dusk-example) | `.collision` at `examples/dusk/src/lib.rs` line 151 | `load_level("Yard")`, then `ground` under a bouncing ball |
| [`feet`](ik.md#the-feet-example) | `Collision` at `examples/feet/src/lib.rs` line 189; `.collision` at line 293 | A slope built in code; `ground` puts the character on it and under each foot |
| [`fields`](tiles/examples.md#the-fields-example) | `.collision` at `examples/fields/src/lib.rs` line 216 | The tiles that are in, asked as one level |
| [`gleamway`](examples/gleamway.md) | `Collision` at `examples/gleamway/src/world.rs` line 262; `.collision` at `examples/gleamway/src/demo.rs` line 434; `.push_out` at `examples/gleamway/src/world.rs` line 656 | A gate's collision beside the level's own, replaced with `set_collision` when the gate opens; `push_out` keeps the player out of it |
| [`grabs`](climbing.md#the-grabs-example) | `.collision` at `examples/grabs/src/lib.rs` line 264 | `COL_Grabs` from its asset script, asked by `vault_check` |
| [`guards`](sight/guards.md#the-guards-example) | `Collision` at `examples/guards/src/lib.rs` line 511 | Not from Blender: a floor and walls made in code |
| [`hopper`](examples/hopper.md) | `Collision` at `examples/hopper/src/lib.rs` line 495; `.collision` at line 350; `.push_out` at line 509 | `COL_Pond`: the script looks at the floor ahead to know when to jump; checks `ground` and `push_out` |
| [`lantern`](lighting/examples.md#the-lantern-example) | `Collision` at `examples/lantern/src/lib.rs` line 270; `.collision` at line 572 | Floors handed to `Scenes` so that blob shadows find the ground |
| [`ledges`](climbing.md#the-ledges-example) | `Collision` at `examples/ledges/src/lib.rs` line 112; `.collision` at line 323 | A level built in code, kept beside its ledges; `ground` for the walker |
| [`levels`](levels/example.md#the-levels-example) | `.collision` at `examples/levels/src/lib.rs` line 589 | Checks that each level's collision came with it, and went with it |
| [`lod`](lod/examples.md#the-lod-example) | `.collision` at `examples/lod/src/lib.rs` line 197 | The hill, whole |
| [`motor`](characters/intent.md#the-motor-example) | `Collision` at `examples/motor/src/lib.rs` line 314 | A level built in code and handed to `Scenes` for the character and the camera |
| [`moves`](characters/moves.md#the-moves-example) | `Collision` at `examples/moves/src/lib.rs` line 341 | Not from Blender: a floor and walls made in code |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Collision` at `examples/projectiles/src/lib.rs` line 207 | Not from Blender: walls made in code |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `Collision` at `examples/ragdoll/src/lib.rs` line 386; `.collision` at line 574 | Not from Blender: steps made in code |
| [`scene`](examples/scene.md) | `.collision` at `examples/scene/src/lib.rs` line 219; `.push_out` at line 334 | `COL_Hamlet` and a `ColliderMarker` block: checks the triangle count, `ground` and `push_out` |
| [`streaming`](tiles/examples.md#the-streaming-example) | `.collision` at `examples/streaming/src/lib.rs` line 169 | The meadow, whole |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `Collision` at `examples/sweeps/src/lib.rs` line 121 | Eight boxes built in code, asked by sweeps and overlaps |
| [`targets`](aim.md#the-targets-example) | `Collision` at `examples/targets/src/lib.rs` line 207 | A floor and a wall built in code, for shots to stop at |
| [`walker`](characters.md#the-walker-example) | `Collision` at `examples/walker/src/lib.rs` line 260; `.collision` at line 376 | A level built in code and handed to `Scenes` for the character and the camera |

### What it costs

Console status: loading a `COL_` collection, `ground` and `push_out` have **run on a
real PlayStation 2** (`scene` and `hopper` passed there, before their player moved to
the engine's `Character`); `from_triangles` and the rest are built for the console, not
run on one yet.

- Nothing until asked. `ground` looks at the triangles of the one square the point is
  over; `push_out` at the squares the ball reaches.
- Building a `Collision` allocates: when a level starts or changes, not every frame.
- At most 65,535 triangles. The converter stops the build beyond that; `from_triangles`
  keeps the first 65,535 and drops the rest without a word.
- A level wider than 256 m gets larger squares, and every question then tries more
  triangles ([The grid and its limits](collision/costs.md#the-grid-and-its-limits)).
- A tall level with many floors above each other has all of them in the same squares.

## The `ColliderMarker` property

### What it does

Makes an object of a level part of the level's collision, and stops it being drawn.
For blocking something without a shape in the `COL_` collection: an unseen block that
keeps the player out of a pond.

### Where to put it in Blender

On a **mesh object** of a `LVL_` collection: Object tab → Custom Properties → New. Any
type will do; a checkbox (Boolean) reads best.

### Value and default

| | |
|---|---|
| Value | A [switch](blender-properties.md#switches-on-and-off): a ticked box. Unticked, 0 or `off` is as if it were not there |
| Default | Not there: the object is drawn, and not collided with |

### What it becomes in the game

Its triangles are added to the level's [`Collision`](reference.md#collision) when the
level is loaded with `Scenes::load_level`. Its entity gets the component
[`ColliderMarker`](reference.md#collidermarker), its `Transform`, its name and its
`Properties`, and no mesh to draw.

### Example

In `examples/scene/art/Hamlet.blend`, on the object `PondEdge` of the collection
`LVL_Hamlet` (an unseen block round the pond, 10 triangles):

```text
ColliderMarker = on
```

`examples/scene` asks for every entity that has the component, and whether it has a
mesh:

From `examples/scene/src/lib.rs`, line 254:

```rust
    blockers: Query<Has<Mesh3d>, With<ColliderMarker>>,
```

From `examples/scene/src/lib.rs`, lines 318-322:

```rust
    // ColliderMarker: the block around the pond exists, is not drawn, and stops a ball.
    t.check(
        "a ColliderMarker object is not drawn",
        blockers.iter().count() == 1 && blockers.iter().all(|drawn| !drawn),
    );
```

### The same from code

No example spawns `ColliderMarker` itself: the component alone does nothing, it only
says where an entity came from. In code, an unseen wall is triangles handed to
`Collision::from_triangles` without a mesh beside them. `bumps` makes its door's
twelve this way (the mesh is spawned separately):

From `examples/bumps/src/lib.rs`, lines 321-321:

```rust
    let door = block(DOOR.0, DOOR.1).to_vec();
```

### What the converter and the loader do

1. **Export**: Blender writes the property into the object's `extras` in the `.glb`.
2. **Build**: `tools/gltf2scene.py` (`properties_of`) copies it into the scene file
   as a number (a checkbox becomes 1 or 0) or text. It does not know the name: the
   object's mesh is written like any other.
3. **Load**: in `crates/bevy_ps2/src/scene.rs`, `Job::accept` marks the object's meshes
   as not drawn (they are never sent to the display) and, for a level, collects its
   triangles (`Parsed::triangles` with `is_collider`). The loader adds them to those
   of the `COL_` file and builds one `Collision`.
4. **Spawn**: `Scenes::spawn_under` inserts `ColliderMarker` on the entity.

### Try changing

Every row follows from the functions named above; `scene`'s level is a Blender file,
so none was run as a trial.

| Change | What happens | Decided in |
|---|---|---|
| Value 0, `off`, or the checkbox off | An ordinary object: drawn, and not part of the collision | `is_collider` |
| Text instead of a number (`ColliderMarker` = `yes`) | On, as a ticked box is | `is_collider` |
| The property taken off `PondEdge` | The block is drawn and no longer stops the walker at the pond; `scene`'s checks "a ColliderMarker object is not drawn", "the level's collision came with it" (40 triangles, not 50) and "the pond's block pushes back" fail | `Job::accept`; the three checks in `examples/scene/src/lib.rs` |
| On an empty (no mesh) | The entity gets the component; there are no triangles, so nothing to collide with | `Parsed::triangles` |
| On an object of a prop, a character, or a scene loaded with `scenes.load` | Not drawn, and not collided with either: only `load_level` builds collision | `Job::accept` (`self.level.is_some()`) |
| Together with `Trigger` | Both: its triangles block, and the box around them reports who touches it | `is_collider`, `is_trigger` |

### Common mistakes

- **An object of the level has vanished**: it has a `ColliderMarker` left on it.
- **The property is there and nothing blocks**: the exporter's **Include → Custom
  Properties** is off, or the property is on the mesh data or the material instead of
  the object.
- **Expecting overlap messages from it**: it is not the component
  [`Collider`](reference.md#collider). For a place that reports who walks in, use
  [`Trigger`](collision/colliders-and-triggers.md#the-trigger-property).

### Used in

Every example in which `"ColliderMarker"` or `ColliderMarker` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `"ColliderMarker"` at `examples/blast/make-assets.py` line 98 | The ground; the floor one sees is another object |
| [`doors`](levels/flow.md#the-doors-example) | `"ColliderMarker"` at `examples/doors/make-assets.py` line 89 | The floors |
| [`gleamway`](examples/gleamway.md) | `"ColliderMarker"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` | `PondEdge` in its copy of the hamlet level |
| [`levels`](levels/example.md#the-levels-example) | `"ColliderMarker"` in `examples/levels/assets/levels/LVL_Hamlet.glb` | `PondEdge` in its copy of the hamlet level |
| [`playground`](blender/playground.md#the-playground-example) | `"ColliderMarker"` at `examples/playground/make-assets.py` line 167; `ColliderMarker` at `examples/playground/src/lib.rs` line 411 | The ground, the kerb, the wall, the roof and the floor of the second level, each beside a drawn twin |
| [`rope`](rope.md#the-rope-example) | `"ColliderMarker"` at `examples/rope/make-assets.py` line 92 | The ground |
| [`scene`](examples/scene.md) | `"ColliderMarker"` in `examples/scene/assets/levels/LVL_Hamlet.glb`; `ColliderMarker` at `examples/scene/src/lib.rs` line 254 | `PondEdge`, an unseen block that keeps the walker out of the pond; a check that it is there and not drawn |
| [`thicket`](rules/thicket.md#the-thicket-example) | `"ColliderMarker"` at `examples/thicket/make-assets.py` line 186 | The floor's walls, the hedge and the garden's edge are solid by a box of their own |
| [`workflow`](workflow/example.md#the-workflow-example) | `"ColliderMarker"` at `examples/workflow/make-assets.py` line 247 | The yard's ground |

### Limits and messages

- Console status: `examples/scene` has passed its checks on a real PlayStation 2.
- Its edges are not grab points: the converter looks for those in the `COL_` file
  only ([Ledges, grabbing and climbing](climbing.md)).
- Its triangles count towards the level's 65,535.
- The converter prints nothing for it.

## Rays

A ray asks what a straight line hits first in a level: can the guard see the player,
where does a shot land, is a wall between the player and the camera. There is nothing
to add and no system: you call `segment` or `ray` on a level's
[`Collision`](reference.md#collision) (made in [the part before](#level-collision-from-blender)).

### The smallest working code

In `examples/bumps` a watcher sees the player when nothing of the yard is between its
eye and the player's head:

From `examples/bumps/src/lib.rs`, lines 561-563:

```rust
    let Ok(player) = players.single() else { return };
    let head = player.translation + Vec3::Y * HEAD;
    story.seen = yard.collision.segment(EYE, head).is_none();
```

`segment(from, to)` answers the first surface the line between two points meets, as a
[`Hit`](reference.md#hit), or `None`. `None` means the two points see each other.

`ray(from, direction, reach)` is the same from a point along a direction, no further
than `reach` metres. `bumps` checks one whose answer it knows:

From `examples/bumps/src/lib.rs`, lines 784-795:

```rust
    // From the start towards the door, 1 m up: the door's face is 11.1 m away and
    // faces back along the ray.
    let from = Vec3::new(0.0, 1.0, 6.0);
    let shut = yard.collision.ray(from, Vec3::NEG_Z, 50.0);
    t.check(
        "a ray finds the shut door: distance, point and direction",
        shut.is_some_and(|hit| {
            (hit.distance - 11.1).abs() < 0.001
                && (hit.point - Vec3::new(0.0, 1.0, -5.1)).length() < 0.001
                && (hit.normal - Vec3::Z).length() < 0.001
        }),
    );
```

| Field of `Hit` | What it is |
|---|---|
| `distance` | Metres from the start of the line |
| `point` | Where the line meets the surface |
| `normal` | The direction the surface faces there, of length 1, on the side the line came from |

The direction may have any length but zero. Surfaces count from both sides: a ray from
inside a box hits its wall too.

### A bigger use: a camera that stays out of walls

`bumps` keeps its camera behind and above the player. If something is between the
player's head and that place, the camera comes forward to just this side of it:

From `examples/bumps/src/lib.rs`, lines 587-596:

```rust
    let head = player.translation + Vec3::Y * HEAD;
    let mut from = player.translation + CAMERA;
    // Something between the head and where the camera wants to be: the camera goes
    // to just this side of it.
    if let Some(hit) = yard.collision.segment(head, from) {
        from = head + (from - head) * ((hit.distance - 0.3).max(0.5) / (from - head).length());
        story.camera_pulled += 1;
    }
    story.camera_blocked += yard.collision.segment(head, from).is_some() as u32;
    *camera = Transform::from_translation(from).looking_at(head, Vec3::Y);
```

The line starts at the head, not at the camera, so the first thing it meets is the
thing nearest the player. `hit.distance - 0.3` stops 0.3 m short of the wall, and
`.max(0.5)` keeps the camera at least half a metre from the head. The second `segment`
is only for the checks: after the move nothing may be in the way.

The engine's [`FollowCamera`](camera.md#the-right-stick-and-keeping-out-of-walls) does
this for you when it is given the level.

These rays see the level only. For "did the shot hit an enemy, and which one", ask a
[hit query](aim.md): the same ray against the level and the colliders together.

"Can this guard see the player", with a range, a cone, a memory and a message when it
changes, is the [`LineOfSight`](sight.md) component: a guard needs no ray of its own.

### Try changing

Edits to `examples/bumps/src/lib.rs`; `git checkout examples/bumps` puts it back.

| Change | What you see | What the checks report |
|---|---|---|
| The camera does not come forward: delete the line `from = head + (from - head) * ...` in `follow` | Once the player is through the doorway and turns right, the wall stands between the camera and the player and hides half of it (pictures below) | 18 passed, 1 failed: "the camera came forward for the wall and never looked through one" |
| The player's head higher than the door: `const HEAD: f32 = 1.0;` becomes `3.5` | The text says SEEN from the first frame, with the door shut: the line from the watcher's eye to a head 3.5 m up passes over the door, which is 2.5 m high. The camera, which looks at the same height, aims above the player | 17 passed, 2 failed: "the watcher saw the player only once the door was open", "the camera came forward for the wall and never looked through one" |
| The collision is not built again when the door opens (delete `yard.rebuild(open);`) | The door slides up and the watcher still does not see through the doorway: rays ask the collision, not the picture. It stays grey | Among the six that fail: "the watcher saw the player only once the door was open" |
| A shorter reach: the `50.0` in `let shut = yard.collision.ray(from, Vec3::NEG_Z, 50.0);` becomes `11.0` | Nothing on screen. The door is 11.1 m away, so the ray answers `None` | "a ray finds the shut door: distance, point and direction" fails; the check "a ray that is too short, or over the wall, meets nothing" asks exactly this |
| A direction of length zero, or a reach of 0 or less | `None`, always | Decided in `Collision::ray` (`crates/bevy_ps2/src/collide.rs`) |

![The bumps yard seen from close behind the yellow player, just through the doorway](images/examples/bumps.png)
![The same frame with the camera left where it wants to be: the wall fills the right half of the picture and hides half of the player](images/collision/bumps-camera-behind-wall.png)
*Frame 150 of `bumps`: the camera come forward along the ray (above), and left behind
the wall (below).*

### Common mistakes

- **The guard sees through a door that is shut**: the door is a mesh only. A ray meets
  the level's collision and nothing else: not meshes, not colliders.
- **A ray from the feet hits the ground at once**: start a little above the floor (the
  examples start 1 m up).
- **The shot goes through an enemy**: enemies are colliders, which these rays do not
  see. Use a [hit query](aim.md).
- **`hit.normal` points the wrong way for a bounce**: it is always on the side the line
  came from, whichever way the triangle was modelled.

### Used in

Every example in which `.ray` or `.segment` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim/assist.md#the-aim-example) | `.ray` at `examples/aim/src/lib.rs` line 528 | Checks that the wall is between the eye and a hidden target |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `.ray` at `examples/bumps/src/lib.rs` line 787; `.segment` at line 563 | The watcher's line of sight, the camera kept out of walls, and four checks of known rays |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `.ray` at `examples/cameras/src/lib.rs` line 617; `.segment` at line 535 | A ray from a point of the screen onto the ground; a check that nothing is between the head and the follow camera |
| [`city`](city.md#the-city-example) | `.ray` at `examples/city/src/tour.rs` line 845 | Its tour asks whether a wall is between the camera and a point |
| [`debugs`](debugging/counters-and-example.md#the-debugs-example) | `.ray` at `examples/debugs/src/script.rs` line 163 | Not a level ray: `DebugDraw::ray` draws a line |
| [`gleamway`](examples/gleamway.md) | `.ray` at `examples/gleamway/src/demo.rs` line 436; `.segment` at line 642 | A ray that meets the gate while it is shut and passes once it is open; a check that the camera is not behind a wall |
| [`ledges`](climbing.md#the-ledges-example) | `.ray` at `examples/ledges/src/lib.rs` line 524 | Not a level ray: `DebugDraw::ray` draws the direction of a grab |

### What it costs

Console status: **built for the console, not run on one yet**.

A ray looks at the triangles in the lookup squares it crosses and stops at the first
hit, so a short line costs little however large the level is.
[`CollisionStats`](collision/costs.md#what-collision-costs-and-its-limits) counts the questions, squares
and triangles; the measured times are in
[What collision costs, and its limits](collision/costs.md#choosing-the-cell-size).

## Related chapters

- [From Blender to the PS2](BLENDER.md): the `LVL_` and `COL_` collections and the
  exporter.
- [Blender properties](blender-properties.md): properties of your own, and making a
  property into a component with `app.property`.
- [A character that walks and jumps](characters.md): the controller built on `ground`,
  `push_out` and the sweeps.
- [Ledges, grabbing and climbing](climbing.md) and [Climbing](climbing/climb.md).
- [Shots, swings and aiming](aim.md): rays that see colliders too.
- [Cameras](camera.md#the-right-stick-and-keeping-out-of-walls): the follow camera that
  stays out of walls.
- [Debugging](debugging.md): drawing colliders, triggers and the level's collision.
- [Collision and queries](optimise/collision.md), in the optimisation catalog: what
  could be made faster, and how.
