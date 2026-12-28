# The three distances

A large world costs what is near the player, not everything that is in it. Three
distances from the player decide what "near" means, each smaller than the one before:

| Distance | Inside it | Outside it | Set with |
|---|---|---|---|
| **Load radius** | A tile of the world, and the files of the props placed in it, are in memory | Nothing of them is: no memory, no time | `Tiles::load_radius` |
| **Spawn radius** | An object of a loaded tile is an entity: it moves, thinks, can be asked about | It does not exist; only its line in the tile's file does | `Tiles::spawn_radius`, or `SpawnRadius` on one object |
| **Draw distance** | The entity is drawn | It exists and goes on living, and is not drawn | `DrawDistance`, or `DrawWithin` on one thing |

Load is the largest and draw the smallest: a thing cannot be spawned before its tile
is loaded, and there is nothing to draw before it is spawned.

This page shows all three at work in one example, [`examples/city`](city.md#the-city-example):
a small city laid out in Blender, with buildings, cars, bins, lamps and pedestrians
that each have their own distances. Every number below was measured by running it. The
times are a console's, taken by the example's own timing run ([13](#timed-on-a-console)).

The pages for each part alone: [A world in tiles](tiles.md) (load and spawn),
[Draw distance](draw-distance.md), [Levels of detail](lod.md).

## In this chapter

- [The city from above](#the-city-from-above)
- [The three distances in code](#the-three-distances-in-code)
- [One thing's own distances, three ways](#one-things-own-distances-three-ways)
- [What happens to a bin](#what-happens-to-a-bin)
- [Not drawn is not stopped](#not-drawn-is-not-stopped)
- [Big things: always drawn, in fewer triangles](#big-things-always-drawn-in-fewer-triangles)
- [The ground: pieces](#the-ground-pieces)
- [Fog](#fog)
- [Behind the camera](#behind-the-camera)
- [Starting values](#starting-values)
- [When not to use it](#when-not-to-use-it)
- [Try changing](#try-changing)
- [Common mistakes](#common-mistakes)
- [What the city measured](#what-the-city-measured)

## The city from above

The city is eight tiles of 128 m, four by two, called `City_0x0` to `City_3x1`. This
is where the example's tour starts: the player at the west end of the long street.

![The city from above: the load radius, the spawn radius and the draw distance as rings round the player, and the rings of a bin, the orange bin and a car](images/distances/rings.svg)

- Six tiles are inside the load radius and in memory. The two at the east end are not.
- A bin 48 m ahead is inside the draw distance and still does not exist: a bin's own
  spawn radius is 40 m.
- The orange bin in the square, 80 m ahead, does exist: its marker says 90 m. It is
  not drawn: its marker also says 70 m, and the camera is 87 m away.
- A car is there as soon as the middle of its block is within 120 m, and drawn within
  40 m of the camera.

Each kind of thing, with the distances it has in the example:

| Kind | Spawned within | Drawn within | Why |
|---|---|---|---|
| Building | 220 m | always | Big: one that appears or vanishes is seen from anywhere. Fewer triangles from far away instead |
| Car | 120 m of its block's middle | 40 m | Small, but it must be driving long before it is seen |
| Bin | 40 m | 30 m | Small and still: nobody misses it at 50 m |
| The orange bin | 90 m | 70 m | The same prop; this one copy says so on its marker |
| Lamp | 100 m (the game's) | 45 m; its glow 70 m | The post is thin, the glow is seen from far |
| Pedestrian | 60 m (its spawner) | 35 m | It has bones: the dearest thing here to draw |
| Ground | 100 m (the game's) | 80 m (the game's), piece by piece | See [the ground](#the-ground-pieces) |
| Player | made in code | always | |

## The three distances in code

All three are set where the game starts (`examples/city/src/lib.rs`):

From `examples/city/src/lib.rs`:

```rust
/// The side of a tile, in metres.
const TILE: f32 = 128.0;
/// The game's spawn radius: an object without a `SpawnRadius` of its own is an entity
/// within this distance of the player. A little above the draw distance.
const SPAWN_RADIUS: f32 = 100.0;
/// The load radius: the spawn radius and one tile more, so that a tile is in memory
/// before anything in it has to be spawned.
const LOAD_RADIUS: f32 = SPAWN_RADIUS + TILE;
```

The first two belong to the world, a resource:

From `examples/city/src/lib.rs`:

```rust
.insert_resource(
    Tiles::new("City_{x}x{y}", TILE)
        .limits(TileCoord::new(0, 0), TileCoord::new(3, 1))
        .load_radius(LOAD_RADIUS)
        .spawn_radius(SPAWN_RADIUS)
        // What the world may take: the eight tiles' textures and heap, then
        // ten prop files' (in kilobytes).
        .tile_budget(TILE_VIDEO_KB, TILE_HEAP_KB)
        .prop_budget(PROP_FILES, PROP_VIDEO_KB, PROP_HEAP_KB),
)
```

and every frame the world is told where its middle is:

From `examples/city/src/lib.rs`:

```rust
/// The world is centred on the player: tiles are loaded, and objects spawned, round it.
fn follow(mut tiles: ResMut<Tiles>, players: Query<&Transform, With<Player>>) {
    tiles.center_on(players.single().map_or(START, |at| at.translation));
}
```

The third is another resource, with the fog that hides its edge:

From `examples/city/src/lib.rs`:

```rust
commands.insert_resource(
    DrawDistance::new(settings.distance())
        .hysteresis(SLACK)
        .resting_skins(),
);
commands.insert_resource(fog_for(settings.distance()));
```

Two things to know about where each is measured from:

- **Load and spawn are measured from the point given to `center_on`**: the player.
- **The draw distance is measured from the camera**, to the nearest point of a mesh's
  ball. In the city the camera is 7 m behind the player, which is why the orange bin
  above is 80 m from one and 87 m from the other.

Each has a margin so that standing at the edge does not make a thing come and go:
the tiles' is 8 m (`Tiles::hysteresis`), the draw distance's a tenth of the distance
(`DrawDistance::hysteresis`). With 80 m, a thing is left out from 88 m and drawn again
from 72 m.

## One thing's own distances, three ways

The game's spawn radius and draw distance are for whatever says nothing else. A thing
says something else in one of three places. All three end as the same component,
[`DrawWithin`](reference.md#drawwithin), on the entity.

### On the prop, for every copy of it

The bin is a collection in Blender, `PROP_Bin`. Its root object has the property
`DrawDistance` = 30. Every bin in the city is a copy of that collection, and is drawn
within 30 m without saying so.

![The add-on's panel for the root of PROP_Bin: Kind Bin and DrawDistance 30 m](images/distances/city-bin-root.png)

In the script that builds the city (`examples/city/make-city.py`) this is one line:

From `examples/city/make-city.py`:

```python
put(bin_shape().make("Bin", bin_, painted), Kind="Bin", DrawDistance=BIN_DRAW)
```

and one line in the game makes the property a component, for every kind at once:

From `examples/city/src/lib.rs`:

```rust
// Two properties that become the engine's components by a rule: an object's
// own draw distance, and a spawner.
.property::<DrawWithin>("DrawDistance")
.property::<Spawner>("Spawner")
```

A copy of the bin in a tile shows what it has from the prop, and its own spawn radius:

![The panel for a copy of the bin: SpawnRadius 40 m is the copy's own](images/distances/city-bin-copy.png)

`SpawnRadius` is the one distance that cannot be on the prop. The tile must know it
before the prop's file is loaded, so it is read from the tile's own object: the
marker. In the city every bin's marker has it (the script writes it on each).

### On one copy, over the prop's

The orange bin in the square is the same `PROP_Bin`. Its marker has its own
`DrawDistance` and `SpawnRadius`, and its own paint:

![The panel for the orange bin: SpawnRadius 90 m and DrawDistance 70 m, its own](images/distances/city-bin-own.png)

From `examples/city/make-city.py`:

```python
own = copy_of(props_["Bin"], "Bin.Square", level, at(x - 16.0, z - 21.0))
put(own, SpawnRadius=SQUARE_BIN_SPAWN, DrawDistance=SQUARE_BIN_DRAW, Paint=colour(220, 120, 40))
```

A value on the copy wins over the prop's, as for every field
([Copies with their own values](workflow/copies-and-rules.md#copies-and-what-they-may-change)). With the object selected and
the add-on's hints on, the 3D view draws each distance as a ring:

![Blender's 3D view from above: the rings of the orange bin (90 m and 70 m), a plain bin (40 m), a car (120 m) and a spawner of pedestrians (60 m)](images/distances/city-rings.png)

A car and a building, for comparison:

| | |
|---|---|
| ![The panel for a car's marker: SpawnRadius 120 m, Round, Ahead, Speed and Paint](images/distances/city-car-copy.png) | ![The panel for the root of PROP_Car: Kind Car, DrawDistance 40 m, Speed](images/distances/city-car-root.png) |
| A car's marker: there within 120 m, and the round it drives | The car prop's root: drawn within 40 m |
| ![The panel for a block's marker: SpawnRadius 220 m and Paint](images/distances/city-block-copy.png) | ![The panel for the root of PROP_Block: Kind Building, DrawDistance 0](images/distances/city-block-root.png) |
| A building's marker: there within 220 m | The block's root: `DrawDistance` = 0 is "always" |

### In code

A lamp's glow is not in Blender at all: the lamp's kind makes it, a billboard, when a
lamp appears, and gives it a distance of its own
(`examples/city/src/kinds/lamp.rs`):

From `examples/city/src/kinds/lamp.rs`:

```rust
commands.spawn((
    Glow,
    glow,
    DrawWithin::new(lamp.glow_distance),
    Transform::from_xyz(0.0, HEAD, 0.0),
    ChildOf(entity),
));
```

So the post leaves at 45 m (its prop says so) and the glow stays to 70 m. A pedestrian
gets its distance in its kind's `setup` (`kinds/pedestrian.rs`):

From `examples/city/src/kinds/pedestrian.rs`:

```rust
// Its own draw distance, set here and not in Blender. On the pedestrian's
// own entity, so that this entity gets the marker `OutOfDrawRange`.
DrawWithin::new(DRAWN_WITHIN).with_radius(1.0),
```

### The three agree

The example looks at every entity with a `DrawWithin`, however it came by it, in every
frame of its tour (`examples/city/src/tour.rs`), and counts the ones drawn beyond
their distance or left out within it:

From `examples/city/src/tour.rs`:

```rust
let far = (at.translation() - eye).length();
let slack = within.distance * SLACK + within.radius + 3.0;
story.limits_checked += 1;
story.limits_wrong += ((out && far < within.distance - slack)
    || (!out && far > within.distance + slack)) as u32;
```

14,615 looks, none wrong; and the bin's 30 m, the orange bin's 70 m, the glow's 70 m
and the pedestrian's 35 m are each found on the entity as a `DrawWithin`.

## What happens to a bin

The tour runs the player past a bin that stands by itself, 48 m from the start. What
the example printed:

```text
the bin by itself: there at the start Some(false); spawned with the player 37.1 m away;
26 frames there and not drawn; first drawn 27.1 m from the camera (its distance: 30 m);
gone again at 49.1 m
the square's orange bin: there at the start Some(true); spawned with the player 80.2 m
away; 47 frames there and not drawn; first drawn 63.1 m from the camera (its distance:
70 m); gone again at 100.6 m
```

Read as a life:

| The player is | The plain bin | The orange bin |
|---|---|---|
| 80 m away | Does not exist | Exists (within 90 m), not drawn |
| Camera 63 m away | Does not exist | Drawn: 70 m less the tenth of slack |
| 40 m away | Spawned (at 37 m: a few objects are spawned a frame) | |
| Camera 27 m away | Drawn: 30 m less the tenth | |
| Past it, 49 m away | Despawned: 40 m and the tiles' 8 m of slack | Still there, to 100 m |

## Not drawn is not stopped

A car's place depends on the clock alone (`kinds/car.rs`). The system that drives
does not ask whether the car is drawn:

From `examples/city/src/kinds/car.rs`:

```rust
/// Every car, every frame, whether anything draws it or not. (The query does not ask
/// about `OutOfDrawRange`: being too far to draw changes nothing here.)
fn drive(time: Res<Time>, mut cars: Query<(&Car, &mut Transform)>) {
    let seconds = time.elapsed_secs();
    for (car, mut at) in &mut cars {
        let (place, facing) = car.place(seconds);
        at.translation = place;
        at.rotation = Quat::from_rotation_y(facing);
    }
}
```

The tour overtakes a yellow car, stops 50 m ahead of it and waits. The car is too far
to draw; it drives on; 15 m later it is within range and is drawn where the clock
says:

```text
cars: Some(CarBack { unseen: 15.47998, off: 0.0, far: 38.256866 }); looked at 2612 times,
at most 0.000 m from where the clock says; the longest drive unseen 78.7 m; 6 unseen at once
```

The counter CARS … UNSEEN on screen is this: cars that exist and move and are not
drawn. Because a car's place is a function of the clock, one that was despawned
beyond 120 m and spawned again is also where it would have been.

A game may want the opposite for what is dear and does not matter unseen. The
pedestrians walk on unseen, but their legs stop (`kinds/pedestrian.rs`):

From `examples/city/src/kinds/pedestrian.rs`:

```rust
let speed = if unseen { 0.0 } else { 1.0 };
if player.speed != speed {
    player.speed = speed;
}
```

and `DrawDistance::resting_skins()` keeps the engine from bending a mesh to its bones
while it is not drawn (WALKERS … RESTING on screen).
[Figures with bones](draw-distance.md#figures-with-bones) has the details.

## Big things: always drawn, in fewer triangles

A building that vanished at 80 m would be seen to vanish from everywhere. So a
building's root has `DrawDistance` = 0, which is "always", and its marker a
`SpawnRadius` of 220 m. What keeps it cheap is that it is drawn in fewer triangles the
farther it is. The city has three sorts of building, each with its coarser versions
made another way:

| Prop | Triangles: fine, middle, coarse | The coarser versions | Where they change |
|---|---|---|---|
| `PROP_Block`, an office block | 230, 30, 10 | Made by hand: objects `Block_LOD1` and `Block_LOD2` in the same collection | `LodDistance` on each: 27 m and 53 m |
| `PROP_Rotunda`, the round hall | 600, 149, 36 | Made by the converter from one model of 1,488 triangles | `LodDistances` on the object: 27 m and 53 m |
| `PROP_Tower`, the landmark | 214, 44, 14 | Collections of their own, `PROP_Tower_LOD1` and `PROP_Tower_LOD2`: three files | `PropLodDistances` on each copy's marker |

The hall from 20 m, 40 m and 75 m, with the fog off:

![The round hall from 20, 40 and 75 metres](images/distances/city-lod-distances.png)

and the hall alone from the same three frames, enlarged to one size. This is what the
distance hides:

![The hall's three versions at the same size: 600, 149 and 36 triangles](images/distances/city-lod-levels.png)

In Blender, the block's hand-made version says from where it is shown, and the hall
says how the converter is to make its versions:

| | |
|---|---|
| ![The panel for Block_LOD1: LodDistance 27 m](images/distances/city-block-lod.png) | ![The panel for the root of PROP_Rotunda: LodTopTriangles 600, LodLevels 2, LodTriangles and LodDistances](images/distances/city-rotunda-root.png) |

### Each building its own distances

The two towers are copies of the same prop. Each marker says where its versions
change:

![The panel for a tower's marker: SpawnRadius 220 m and PropLodDistances 50,110](images/distances/city-tower-copy.png)

From `examples/city/make-city.py`:

```python
TOWERS = {(288.0, -32.0): "50,110", (352.0, 32.0): "30,60"}
```

The tour passes the first and ends 50 m from the second. What each showed, with the
player's distance when it changed:

```text
the tower [(2, 217.2), (1, 99.7), (0, 41.0)]; the other tower [(2, 217.3), (1, 50.4)]
```

At 50 m the first tower has been in its finest version for a while and the second has
only just left its coarsest. (A version of a tower is a file: it changes a little
inside its distance, once the file is in memory.)

The first two ways keep all versions in memory while the building exists. The third
keeps only the versions near the building's distance: use it for what is large in
memory and seen from far. [Levels of detail](lod.md) and
[Versions by distance](tiles/radii.md#versions-by-distance) are the guides.

## The ground: pieces

The draw distance is measured to a mesh's ball, and a mesh is drawn whole or not at
all. The ground of a tile is one mesh of 128 m: standing on it, you are inside its
ball, and all of it is drawn whatever the draw distance. So the converter cuts a mesh
into pieces over a grid, by the setting `DrawCell` (metres), and each piece is
measured by itself.

**Why pieces and not a test for each triangle.** Deciding for every triangle whether
it is near enough would cost more than drawing it: the point of leaving a thing out
is to skip all the work on its corners. A piece is left out with one test, before any
of its corners is touched. On the console a mesh's corners go to the vector unit in
batches, mesh by mesh; a piece is a mesh.

The city ships each tile's ground three times, cut at 64 m, 32 m and 16 m (three
objects with `DrawCell` 64, 32 and 16, of which the game shows one), so that the
difference can be seen at a key press. A real game ships one. The build prints what
it cut:

```text
gltf2scene:   pieces 'Ground64.0x0': 800 triangles in 4 pieces of 64 m (200 to 200 triangles a piece, 200 on average)
gltf2scene:   pieces 'Ground32.0x0': 800 triangles in 16 pieces of 32 m (50 to 50 triangles a piece, 50 on average)
gltf2scene:   pieces 'Ground16.0x0': 800 triangles in 64 pieces of 16 m (8 to 18 triangles a piece, 12 on average)
```

From high above the long street, with a draw distance of 80 m and no fog. The edge of
what is drawn is as ragged as the pieces are large:

![The ground from above in pieces of 64, 32 and 16 metres](images/distances/city-pieces.png)

### What was measured

In [`examples/draw-distance`](draw-distance.md#the-draw-distance-example), a ground of 512 m and 8,192
triangles, looking along it from one end, draw distance 60 m. The numbers are
triangles handed to the graphics hardware:

| Ground | Pieces | Without a draw distance | With 60 m |
|---|---|---|---|
| Whole | 1 | 11,701 | 8,701 |
| 64 m | 64 | 9,831 | 1,416 |
| 32 m | 256 | 8,793 | 655 |
| 16 m | 1,024 | 8,354 | 510 |

How to read it:

- **Down the last column**: what the draw distance saves, which is nearly nothing for
  a ground in one piece and most of it for pieces. From 64 m to 32 m halves the
  triangles; from 32 m to 16 m gains little more and makes four times the pieces.
- **Down the third column**: pieces help even without a draw distance, because the
  pieces behind and beside the camera are skipped (see
  [behind the camera](#behind-the-camera)).
- The price of small pieces is not in this table: each piece is an entity to look at
  every frame, about 5 microseconds of it on a console. There this ground takes 6.4 ms
  a frame in pieces of 64 m, 7.9 ms in 32 m and 13.4 ms in 16 m, at 60 m
  ([all of it](draw-distance.md#what-it-costs)): the fewest triangles is not the fastest.

In the city, at a street corner (the tour's third stop, once the camera has come to rest), everything in view counted:

| Draw distance | Pieces | Triangles | Meshes drawn | Meshes too far |
|---|---|---|---|---|
| off | 32 m | 2,786 | 74 | 14 |
| 80 m | 64 m | 1,737 | 34 | 27 |
| 80 m | 32 m | 1,236 | 43 | 76 |
| 80 m | 16 m | 932 | 67 | 291 |
| 120 m | 32 m | 1,586 | 50 | 53 |
| 60 m | 32 m | 986 | 38 | 87 |
| 40 m | 32 m | 836 | 35 | 96 |

With 80 m and pieces of 32 m, 44 % of the triangles of "off" are drawn. The city's
ground is light (800 triangles a tile) and its buildings are always drawn, so the
saving is smaller than on the bare ground of the other example. The 14 too far with
the distance off are cars, bins, lamps and pedestrians: their own distances hold
without the game's.

The whole frame's work at the same corner on a console, in microseconds, without fog
(a frame at 50 Hz has 20,000):

| Pieces | 40 m | 60 m | 80 m | 120 m | Off |
|---|---|---|---|---|---|
| 64 m | **10,340** | 11,103 | 11,127 | 11,838 | **12,645** |
| 32 m | 10,576 | **10,649** | **10,757** | **11,342** | 12,710 |
| 16 m | 12,065 | 12,426 | 12,770 | 13,859 | 17,559 |

Pieces of 32 m are the fastest from 60 to 120 m, by less than half a millisecond. Those of
64 m lose at the edge of the view: a mesh that crosses it is looked through on the main
CPU, and larger pieces have more triangles to look through (2.7 ms of that against 2.0,
at 80 m).

## Fog

Without fog the edge of the draw distance is seen: things appear whole, and the
ground ends in a ragged line. Fog that has closed just inside the distance hides
both. The city pairs them in one function:

From `examples/city/src/lib.rs`:

```rust
/// The fog that goes with a draw distance: it begins at half of it and has closed at
/// nine tenths, just inside where things come back (the distance less its slack).
/// With the distance off, a thin haze far away.
fn fog_for(distance: f32) -> Fog {
    if distance > 0.0 {
        Fog::new(HAZE, distance * 0.5, distance * 0.9)
    } else {
        Fog::new(HAZE, 120.0, 400.0)
    }
}
```

Why nine tenths: with a slack of a tenth, a thing that comes nearer is drawn again at
nine tenths of the distance. Fog that has closed there shows nothing appearing.

![The long street with a draw distance of 80 m: without fog, and with fog from 40 m to 72 m](images/distances/city-fog-off-on.png)

From above, where the missing ground shows best: no draw distance, 80 m, and 80 m
with its fog.

![From above: no draw distance, 80 m, and 80 m with its fog](images/distances/city-above.png)

The fog draws nothing less by itself: at the corner the same 43 meshes are drawn with
and without it. It is paint over what the draw distance left out. On a console it costs
0.6 to 1.2 ms of the frame in the city (at the corner: 1.2 ms at 80 m, 0.7 at 120 m; down
the street 0.7 at 80 m). It also has a price in the picture, said plainly: buildings are always drawn, and past 72 m they are
drawn in the fog's colour, as flat shapes. That is right for a hazy city and wrong
for a clear day; for a clear day use a longer distance, or let far buildings be drawn
within a distance too.

With the distance at 40 m, 80 m and 120 m, each with its fog:

![The street at 40, 80 and 120 metres with fog](images/distances/city-distances.png)

Make the sky's lower half and the screen's clear colour the fog's colour, as the city
does: where the ground is not drawn, that is what shows.

## Behind the camera

A mesh whose ball is wholly outside the camera's view is skipped before any of its
corners is worked on, with or without a draw distance. The number OUT OF VIEW on
screen is those meshes (`FrameStats::profile.culled_meshes`).

This too works on whole meshes. A level in one piece is never wholly outside the
view while the camera stands in it, so all of it is worked on in every frame, the
half behind the camera included. That is the first line of the table under
[the ground](#the-ground-pieces): 11,701 triangles for the whole ground against 8,793 in
pieces of 32 m, with no draw distance at all. Cutting a level into pieces pays twice.

The example counts the meshes outside the view itself, by the renderer's rule, and
compares its count with the engine's in every frame of the tour:

```text
out of view: this example's count was the engine's in 542 frames and not in 0;
most at once: 218 pieces of the ground, 55 other meshes
```

What it found for the things that are not meshes:

| Thing | Off the sides of the screen |
|---|---|
| Mesh, and each piece of a cut mesh | Skipped, and counted in `culled_meshes` |
| `Billboard` (the lamps' glows) | Not sent to the graphics hardware and not counted in `FrameStats::billboards`: in all 542 frames that count was the number on screen. It is still placed and sorted on the processor first: 129 times in the tour for a glow off the sides |
| 2D `Sprite` | Counted in `FrameStats::sprites` although nothing of it is on screen (one sprite, put off the right edge for this) |

## Starting values

Where to begin when setting up a level. **This table is an example, not a rule.** The
numbers in it were timed on a console in the city and on the bare ground of
`examples/draw-distance`; the right ones change from level to level. Begin here, then
measure.

| Setting | Starting value | Reason |
|---|---|---|
| Draw distance | 60 to 100 m at street level; 120 to 150 m in open country | Walls hide what is far in a street; in the open the eye reaches farther. In the city 80 m costs 0.2 ms more than 40 m, 120 m another 0.7, no distance 2.2 |
| `DrawCell` (size of a piece) | A third to a half of the draw distance: 32 m for 80 m. Aim at 50 triangles a piece or more | 32 m was the fastest at every distance in the city, and at 80 and 120 m on the bare ground. 16 m was slower everywhere, by 0.5 to 9 ms: each piece is an entity to look at every frame |
| `DrawDistance::every` | 1; 4 with a few hundred meshes or more | Looking costs about 5 microseconds a mesh. With 485 meshes `every(4)` saved 0.9 ms a frame, with 1,253 it saved 2.9; 8 saved little more |
| Fog | Ending at 90 % of the draw distance, starting at half | A thing comes back at 90 % (the slack): fog closed there shows nothing appearing. It costs 0.5 to 1.2 ms |
| Hysteresis (the slack) | 10 % | Enough that a thing at the edge does not flicker as the camera sways |
| Spawn radius | A little above the draw distance: 100 m for 80 m | A thing must exist before it can be drawn, and be moving before it is seen |
| Load radius | The spawn radius plus one tile | A tile must be in memory before anything in it is spawned |
| Level of detail | Switches at a third and at two thirds of the draw distance: 27 m and 53 m for 80 m | The coarsest version is the one the fog is closing on. Down the long street, without fog, the frame takes 12.9 ms so; 15.3 ms with switches at 40 and 80 m; 12.8 ms at 20 and 40 m |
| Big buildings | Always drawn, with levels of detail | One that vanishes is seen from everywhere. Leaving out those beyond 100 m saved 0.8 to 1.1 ms |
| Small things (bins, signs) | Drawn and spawned within 30 to 40 m | Nobody misses them farther off, and there are many |

## When not to use it

- **A small level** (a room, an arena, a yard): everything is near. A draw distance
  costs a look at every mesh every frame and saves nothing.
- **A level seen from high above or from far**: everything is far by design. Measure
  along the ground (`DrawDistance::flat`) or leave it off.
- **A level in one piece**: nothing can be left out. Cut it first.
- **A handful of large things**: levels of detail help; a draw distance makes them
  pop.
- **Tiles for a world that fits in memory**: loading by distance is for worlds that do
  not fit. One level file is simpler.
- **A thing the game logic needs every frame**, wherever the player is (a boss far
  away, a train on a timetable): give it a large `SpawnRadius`, or make it in code as
  the city makes its player.

A game that uses none of this has none of its code.

## Try changing

Each row was tried in the city by making the change and running it. The first three
are keys in the running game (d-pad left and right: the distance; d-pad up: the
pieces; d-pad down: the fog); the numbers are the tour's at the street corner.

| Change | Where | What happens |
|---|---|---|
| Pieces of 64 m → 16 m | D-pad up, twice | 1,737 → 932 triangles at 80 m. The edge of the ground goes from large steps to a nearly round line. Meshes too far: 27 → 291, each looked at every frame |
| Draw distance 60 m → 120 m | D-pad right, twice | 986 → 1,586 triangles; meshes drawn 38 → 50. The fog moves out with it, from 54 m to 108 m |
| Fog off | D-pad down | The same 43 meshes. The ground is seen to end, and things to appear whole |
| Hysteresis 0 | `SLACK` in `lib.rs`: 0.1 → 0.0 | A bin is drawn from 30.0 m instead of 27.1 m; 1,136 triangles at the corner instead of 1,236. The fog (closed at 72 m) now ends 8 m short of where things appear, and a thing right at the edge may flicker as the camera moves |
| A bin's spawn radius | `BIN_SPAWN` in `make-city.py`: 40 → 60, then `make-city.sh` | The bin 48 m ahead exists at the start, for 53 frames without being drawn (26 before), and is gone at 70 m instead of 49 m. Three checks say so by failing |
| A tower's distances | `"50,110"` → `"20,40"` in `make-city.py` | The first tower stays in its coarsest version for the whole tour: the street passes 41 m from it. One check fails |

## Common mistakes

| What you see | Why | Do |
|---|---|---|
| A thing first appears nearer than its draw distance | Its spawn radius is smaller: it did not exist yet | A spawn radius a little above the draw distance |
| A tile arrives with its things already in view | The load radius is too near the spawn radius | The spawn radius plus one tile |
| The draw distance saves next to nothing | The ground is one mesh, or most of the level is "always" | [Cut the ground](#the-ground-pieces); count what is drawn with `FrameStats` |
| A building vanishes and everybody sees it | It follows the game's draw distance | `DrawDistance` = 0 on its root, and levels of detail |
| `SpawnRadius` on a prop does nothing | It is read before the prop's file is | Put it on the marker in the tile |

## What the city measured

On a PC, and the same on the web page except where said.

| | |
|---|---|
| The level | 8 tiles of 128 m: 97 buildings, 63 bins, 16 cars, 32 lamps, 8 spawners of 3 pedestrians. 21,929 triangles in all the files; 1 texture of 2 KB |
| The tour | 542 frames: 310 m along the long street at 50 m a second, four stops |
| Tiles | 6 in memory at the start, 8 loaded in all, 2 unloaded by the end |
| Objects | 173 spawned and 76 despawned on the way; about 100 exist at once |
| Entities | About 1,000 alive; 165 meshes shown, of which about 32 drawn, 64 too far, 69 out of view |
| Triangles | 836 to 1,737 a frame with a draw distance, 2,786 without (at the corner) |
| Memory | Tiles 284 KB of heap (may: 512); 8 prop files, 165 KB of heap (may: 256) and 2 KB of textures; never over a budget |
| Console program | 3,004 KiB of RAM of 4,096; all 25 checks pass there |

On the web page the heap figures are smaller (244 KB and 101 KB: pointers are half
the size). Every other number is the same there, and two runs on the same machine
print the same: the example ends with one number made of all its counts,
`0xbe9f7232` on a PC and in a browser, `0x414053cd` on a console (two runs: the same). The
console's tour takes a few frames fewer and its floats differ in the last bit, so the
camera stands a hair elsewhere and a few triangles differ: 1,233 at the corner for 1,236.

### Timed on a console

PAL, 50 Hz, a release build, 28 December 2026; each number is the mean of 100 frames,
in microseconds. The camera stands at the corner (x = 215) or at the west end, looking
down the long street (x = 0); pieces of 32 m, a draw distance of 80 m and its fog except
where said. "Before drawing" holds the look at every mesh.

| | Work | Before drawing | Drawing 3D | Triangles |
|---|---|---|---|---|
| The corner | 11,763 | 3,142 | 6,395 | 1,293 |
| `every(4)` | 11,453 | 2,829 | 6,396 | 1,293 |
| `every(8)` | 11,399 | 2,747 | 6,402 | 1,293 |
| Buildings only within 100 m | 10,876 | 3,369 | 5,221 | 1,099 |
| Without `resting_skins()` (timed first; one of its frames was a long one) | 12,184 | 3,263 | 6,283 | 1,275 |
| Down the street | 13,512 | 3,159 | 8,225 | 1,804 |
| … without fog | 12,874 | 3,164 | 7,617 | 1,804 |
| … without fog, buildings change at 20 and 40 m | 12,807 | 3,164 | 7,546 | 1,837 |
| … without fog, at 40 and 80 m | 15,326 | 3,163 | 10,061 | 2,432 |
| … without fog, always the finest version | 22,238 | 3,158 | 16,669 | 9,860 |

- At the corner the city keeps 50 frames a second at every setting timed.
- Two runs of the same setting differ by up to 0.2 ms: cars and pedestrians move on. Read
  nothing into a smaller difference. (`resting_skins()` had one or two figures to rest
  here: its saving grows with the crowd.)
- A good part of the drawing is not the vector unit's: 2.2 ms at the corner and 3.5 ms
  down the street go into meshes at the edge of the view, cut on the main CPU. (Until the
  engine kept [boxes round groups of triangles](optimise/vu1.md#clipping-and-the-guard-band)
  it was 4.5 and 8.)

To repeat it: `./x ps2 city --release --features=measure --test` prints the whole table
(`examples/city/src/measure.rs`). A normal build has none of that.

### Hidden behind buildings

For occluders (boxes that hide what is behind them: [Occluders](occluders.md); this
city has none, and was measured before the engine had them): at each stop of the tour, of the meshes drawn, how many are wholly behind
buildings? A mesh counts as hidden if five lines from the camera, to the middle of
its ball and to four points of its rim, all meet a building's collision box before
they reach the ball. It is an estimate on the generous side.

| Stop | Draw distance | Meshes hidden | Triangles hidden |
|---|---|---|---|
| The start, looking down the long street | 80 m | 6 of 52 | 86 of 1,666 (5 %) |
| The square, looking at the hall | 80 m | 13 of 49 | 210 of 1,814 (12 %) |
| The corner | off | 14 of 74 | 580 of 2,708 (21 %) |
| The corner | 80 m | 3 of 38 | 30 of 908 (3 %) |
| The end | 80 m | 3 of 32 | 30 of 1,510 (2 %) |

At street level in this city, occluders would save 2 to 12 % of the triangles with a
draw distance of 80 m, and 21 % without one. The draw distance and the levels of
detail have already taken most of what a building hides: what is far behind it is
either not drawn or drawn in 10 triangles. A city with a longer view and richer
buildings would give another answer.

## Related chapters

- [The city example](city.md): how to run it, and its code file by file.
- [A world in tiles](tiles.md) and [two radii](tiles/radii.md): the first two distances.
- [Draw distance](draw-distance.md), [Levels of detail](lod.md),
  [Occluders](occluders.md), [Fog](effects/fog.md).
