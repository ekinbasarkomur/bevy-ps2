# A small city

Cars that drive on where nobody sees them, bins that exist only when you are near, a
round hall that loses its corners as you walk away. `examples/city` is a small city laid
out in Blender, with everything a large world needs working together. It is the example
behind the guide [The three distances](distances.md).

## The `city` example

### What it shows

A small city, eight tiles of 128 m, that shows the [three distances](distances.md) at
work: what is in memory, what exists, what is drawn. Its numbers, and what each distance
is for, are in [The three distances](distances.md); this page is how to run it, what to
try, and how to read its code.

![The player in the city, a lamp and its glow ahead, the far blocks in the fog](images/examples/city.png)

![The same street in Blender and in the game](images/distances/city-blender-game.png)

The words on the screen count everything:

```text
ALIVE 984  MESHES 165  DRAWN 32  TOO FAR 64  OUT OF VIEW 69
TRIANGLES 1446  BUILDINGS FINE 2 MIDDLE 5 COARSE 60
TILES 6  OBJECTS 97  PROP FILES 8
CARS 6 UNSEEN 6  WALKERS 3 RESTING 0  GLOWS 7 DRAWN 1
DRAW 80 M  FOG ON  PIECES 32 M
```

| | |
|---|---|
| ALIVE | Entities of any sort |
| MESHES | Meshes the game shows. Each is one of the next three |
| DRAWN | Handed to the graphics hardware |
| TOO FAR | Left out by the draw distance: marked `OutOfDrawRange` |
| OUT OF VIEW | Left out because the camera does not look that way |
| TRIANGLES | Drawn in the last frame |
| BUILDINGS | How many show their finest, middle and coarsest version |
| TILES, OBJECTS, PROP FILES | Tiles in memory; objects of them that are entities now; prop files in memory |
| CARS … UNSEEN | Cars that exist, and those of them driving where nothing draws them |
| WALKERS … RESTING | Pedestrians, and those whose mesh is not bent to its bones because it is not drawn |
| GLOWS … DRAWN | The lamps' glows (billboards), and those on screen |

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc city --run` |
| In a browser | `./x web city --run` |
| On a console | `./x ps2 city --release --run` |
| Its checks | `./x pc city --test`, `./x web city --test`, `./x ps2 city --release --test` |

### Controls

The player is yours from the start. F1 (or "Play by itself" on the web page) starts
the tour that the tests use.

| Controller | Keyboard and mouse | |
|---|---|---|
| Left stick | W A S D | Walk |
| R1 held | E | Run |
| Right stick | Mouse | Look round |
| Cross | Space | Jump |
| D-pad left, right | Arrow keys left, right | The draw distance: 40, 60, 80, 120 m, off |
| D-pad up | Arrow key up | The ground's pieces: 64, 32, 16 m |
| D-pad down | Arrow key down | Fog on and off |

### Its assets

Everything in `assets/` was exported from one Blender file, `art/City.blend`, which a
script builds. It ends in the props, the tiles with their collision, the character
`CH_Walker`, and `properties.json` (the kinds' fields, written by the build).

#### The city in Blender

`make-city.sh` runs Blender without a window on `make-city.py`, which builds the
scene through the add-on's own functions, saves `art/City.blend` and exports every
collection with the options the converter expects. Run it again after changing a
number at the top of the script:

```sh
examples/city/make-city.sh
```

What is in the file:

- **Props**, each a collection: `PROP_Block`, `PROP_Tower` (with `PROP_Tower_LOD1`
  and `PROP_Tower_LOD2`), `PROP_Rotunda`, `PROP_Car`, `PROP_Bin`, `PROP_Lamp`. The
  root object of each says what it is (`Kind`) and how far it is drawn
  (`DrawDistance`).
- **The character** `CH_Walker`: a figure of 60 triangles with three bones and two
  animations, used for the player and the pedestrians.
- **Eight tiles**, `LVL_City_0x0` to `LVL_City_3x1`, each with its collision
  (`COL_…`). A tile holds its ground and markers: an empty for each copy of a prop,
  which says where it stands, within what distance it exists (`SpawnRadius`) and
  whatever that copy has of its own.

Two things the script does by hand that a person would not expect to:

- **Each tile is moved to the origin for its export and back.** A tile's file must be
  made around its own middle, and the add-on's export button does not know about
  tiles. Laying tiles out side by side in one Blender file needs this step.
- **A marker is exported as a plain empty**, without the copy of the prop that
  Blender shows under it: the tile's file names the prop, the prop's file holds it.

### A tour of the source

```text
examples/city/
  make-city.py, make-city.sh   builds art/City.blend in Blender and exports it
  art/City.blend               the city: open it in Blender with the add-on
  assets/                      what the export wrote, and properties.json (the kinds' fields)
  src/lib.rs                   the world, the three distances, the keys, the counts on screen
  src/kinds/                   one file a kind
  src/tour.rs                  the tour and the checks
  src/shots.rs                 the photo tour for this book's pictures (feature `shots`)
```

#### `src/lib.rs`: the world

Read it from the top: the constants of the three distances, the `Settings` the d-pad
changes, then `main`, which is the whole plan:

From `examples/city/src/lib.rs`:

```rust
// The kinds: each brings its fields, its setup and its systems.
.add_kind::<Building>()
.add_kind::<Car>()
.add_kind::<Bin>()
.add_kind::<Lamp>()
.add_kind::<Pedestrian>()
.add_kind::<Ground>()
.add_kind::<Player>()
```

Nothing in `lib.rs` spawns a building, a car or a bin. The tiles do, as the player
comes near, and each object's `Kind` property says which Rust type sets it up. The
one thing made in code is the player, once the tile under it has come in:

From `examples/city/src/lib.rs`:

```rust
let player = commands.spawn_kind(
    "Player",
    Transform::from_translation(START),
    Properties::default(),
);
```

`apply` puts the settings to work when a key has changed them. Turning the draw
distance off is removing the resource; what has a `DrawWithin` of its own is still
limited:

From `examples/city/src/lib.rs`:

```rust
if distance > 0.0 {
    commands.insert_resource(
        DrawDistance::new(distance)
            .hysteresis(SLACK)
            .resting_skins(),
    );
} else {
    // Off: only what has a `DrawWithin` of its own is still limited.
    commands.remove_resource::<DrawDistance>();
}
```

`count` is where the numbers on screen come from. The line worth reading is how a
mesh is counted: the game's `Hidden` on an object hides its pieces too, while the
draw distance marks each mesh by itself.

#### `src/kinds/`: one file a kind

In reading order:

| File | Kind | What to read it for |
|---|---|---|
| `bin.rs` | `Bin` | The smallest kind: one field (`Paint`). All of its distances are in Blender |
| `building.rs` | `Building` | Three ways to make coarser versions, in the comment at the top; how the example knows which version shows |
| `car.rs` | `Car` | A thing that goes on while it is not drawn: `drive` does not ask. Its place is a function of the clock (`Car::place`) |
| `lamp.rs` | `Lamp` | A draw distance set in code: the glow, a billboard made when a lamp appears, with a field for its distance |
| `pedestrian.rs` | `Pedestrian` | Made by a `Spawner`, not placed. A figure with bones: it walks on unseen, its legs do not |
| `ground.rs` | `Ground` | The three grounds of a tile and the one that shows (`Hidden`) |
| `player.rs` | `Player` | A kind made in code; `MoveIntent` written from the controller |

[Kinds](workflow/kinds.md) explains the shape every one of them has.

#### `src/tour.rs`: the tour and the checks

A script takes the player 310 m east along the long street at 50 m a second (fast, so
that the test is short) and stops four times (at the corner until the camera has come to rest, and then with the clock standing still, so that every count is of the same view). On the way a system in `First` notes
what happened; at the end 25 checks look at the notes. Where the files come slowly (a
console reading through the network), the game's clock stands until the first tile is in,
and at the first stop until everything round the player is: the cars, which go by the
clock, are then where they are on a machine that loads fast.

#### The pictures

`tools/doc-shots/run.sh` takes the pictures of Blender (it opens a Blender window on
a copy of the example's folder), `tools/doc-shots/city-frames.sh` the frames of the
game (it builds the example with the feature `shots`, a photo tour in
`src/shots.rs`), and `tools/doc-shots/city_rings.py` draws the city from above.

### What it checks

25 checks in its source (`./x pc city --test` runs them and prints each with `ok` or
`FAIL`):

- the tour was finished
- at the start the last tiles are not in memory, at the end the first are not
- all eight tiles were loaded and two unloaded
- a bin 48 m away does not exist
- it is spawned when the player is within 40 m
- it exists for a while without being drawn, and is drawn within 30 m
- it is gone again beyond 40 m
- the orange bin, 80 m away, exists at the start; the plain one beside it does not
- the orange bin is drawn from over 60 m, the plain one from under 30 m
- the prop's 30 m, the copy's 70 m and the code's 70 m and 35 m are all there
- nothing with a draw distance of its own was drawn beyond it or left out within it
- the tower is coarse from far, in between at about 100 m and fine at about 45 m
- the other tower, with its own distances, is still in between at 50 m
- the hall's versions, made by the converter: coarse, in between, fine, and back
- every block and the hall showed the version its distance asks for, always
- every car, drawn or not, was where the clock says in every frame
- a car that was too far to draw drove on (over 5 m) and came back into sight in its place
- cars drove unseen
- with the draw distance at 80 m, under half the triangles are drawn
- smaller pieces of ground: fewer triangles (64, 32, 16 m)
- a shorter distance: fewer triangles (120, 80, 60, 40 m)
- the fog draws nothing less: the same meshes with and without it
- meshes out of the camera's view are counted as that: pieces of the ground and others
- pedestrians came from their spawners, and rested while not drawn
- the world stayed within its memory

What they prove, in groups:

| Check | What it proves |
|---|---|
| The tour was finished | The script got to the end by the frame allowed |
| At the start the last tiles are not in memory, at the end the first are not; all eight were loaded and two unloaded | The load radius: tiles come and go as the player crosses |
| A bin 48 m away does not exist; it is spawned within 40 m; it exists for a while without being drawn, and is drawn within 30 m; it is gone again beyond 40 m | Spawn radius and draw distance of a prop, each at work by itself |
| The orange bin, 80 m away, exists at the start and the plain one beside it does not; it is drawn from over 60 m, the plain one from under 30 m | A copy's own values win over the prop's |
| The prop's 30 m, the copy's 70 m and the code's 70 m and 35 m are all there; nothing with a draw distance of its own was drawn beyond it or left out within it | The three ways to set a draw distance give the same component, and it holds (14,615 looks) |
| The tower is coarse from far, in between at about 100 m and fine at about 45 m; the other tower is still in between at 50 m | Versions in files of their own, with each copy's own distances |
| The hall's versions: coarse, in between, fine, and back | Versions made by the converter |
| Every block and the hall showed the version its distance asks for, always | Versions made by hand, for every copy (36,438 looks) |
| Every car was where the clock says in every frame; a car that was too far to draw drove on and came back into sight in its place; cars drove unseen | Not drawn is not stopped |
| With the draw distance at 80 m, under half the triangles are drawn | What it saves: 1,236 of 2,786 at the corner |
| Smaller pieces of ground: fewer triangles; a shorter distance: fewer triangles | 1,737, 1,236, 932 for 64, 32, 16 m; 1,586, 1,236, 986, 836 for 120, 80, 60, 40 m |
| The fog draws nothing less | The same 43 meshes with and without it |
| Meshes out of the camera's view are counted as that | The example's own count by the renderer's rule was the engine's in all 542 frames |
| Pedestrians came from their spawners, and rested while not drawn | A boned figure from a `Spawner` inside a tile |
| The world stayed within its memory | The tiles' and props' budgets, never exceeded |

The tour also prints what is not a check: what it found for billboards and 2D sprites
off the sides of the screen, the estimate of what is hidden behind buildings, and one
number made of all the counts, which is the same in every run on the same machine
(`0xbe9f7232` on a PC and in a browser). [The three distances](distances.md#what-the-city-measured)
has them.

### Ideas to change

Without changing anything, walk about first:

- **Walk east along the long street** and watch OBJECTS and TILES. A bin ahead is not
  there, then it is (40 m), then it is drawn (30 m). The orange bin in the square is
  seen from much farther: one copy with its own distances.
- **Stand still and press d-pad left and right.** TRIANGLES and TOO FAR follow the
  draw distance; the fog moves with it. Buildings stay: they are always drawn.
- **Press d-pad down** to take the fog away, then change the distance again: now the
  ground is seen to end, and things to appear.
- **Press d-pad up** with the fog off and look at the far edge of the ground: steps of
  64 m, of 32 m, of 16 m.
- **Watch a car leave.** CARS stays, UNSEEN goes up by one. Wait at a corner: it
  comes round its block again.
- **Walk up to the round hall** in the square, with the fog off: its outline has
  fewer corners from 27 m and from 53 m. BUILDINGS counts the versions showing.
- **Walk 300 m east**: TILES drops as the first tiles are given back.

Then change it. Each of these was run; the guide's own table,
[Try changing](distances.md#try-changing), says more about each:

| Change | What happens |
|---|---|
| `const SLACK` in `src/lib.rs`: `0.1` → `0.0` | A bin is drawn from 30.0 m instead of 27.1 m, and a thing right at the edge may flicker |
| `BIN_SPAWN` in `make-city.py`: 40 → 60, then `make-city.sh` | The bin 48 m ahead exists at the start. 3 checks fail |
| The first tower's `"50,110"` → `"20,40"` in `make-city.py` | It stays in its coarsest version for the whole tour. 1 check fails |

Three more to make yourself (these were not run for this page):

- Give one block `DrawDistance` = 60 on its marker in Blender, export, and walk away
  from it. Is one building that vanishes among those that do not worse than fog?
- Set a car's `SpawnRadius` below its `DrawDistance` (30 against 40). Where does the
  car first appear? This is why the spawn radius belongs above the draw distance.
- Change `SpawnCount` on a `Crowd` spawner and watch WALKERS.

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](2d.md#sprites) | `Sprite` at `src/tour.rs` line 143; `TextureId` at `src/kinds/lamp.rs` line 28 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 240 |
| [Animations from Blender](animation.md#animations-from-blender) | `AnimationPlayer` at `src/kinds/pedestrian.rs` line 114; `.animation` at line 118 |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/kinds/pedestrian.rs` line 118 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/properties.json` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 154 |
| [Behaviour from custom properties](blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 273 |
| [Your own properties](blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 165; `Properties` at line 273 |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 202 |
| [`LVL_<Name>` collections](blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_City_0x0.glb` |
| [`COL_<Name>` collections](blender/names.md#col_name-collections) | the file `assets/collision/COL_City_0x0.glb` |
| [`PROP_<Name>` collections](blender/names.md#prop_name-collections) | the file `assets/props/PROP_Bin.glb` |
| [`CH_<Name>` collections](blender/names.md#ch_name-collections) | the file `assets/characters/CH_Walker.glb` |
| [A camera that follows](camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 276 |
| [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) | `View` at `src/tour.rs` line 393 |
| [The character controller](characters.md#the-character-controller) | `Character` at `src/kinds/player.rs` line 44; `CharacterShape` at line 45 |
| [The `MoveIntent`, `WalkSpeed`, `RunSpeed` and `CrouchSpeed` properties](characters/from-blender.md#the-moveintent-walkspeed-runspeed-and-crouchspeed-properties) | `"RunSpeed"` at `src/kinds/player.rs` line 31 |
| [Characters moved by intent](characters/intent.md) | `MoveIntent` at `src/tour.rs` line 115; `MoveRelativeTo` at `src/lib.rs` line 283; `FaceMovement` at `src/kinds/player.rs` line 43 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `.collision` at `src/tour.rs` line 810 |
| [Rays](collision.md#rays) | `.ray` at `src/tour.rs` line 845 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 379 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 150 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 151 |
| [Draw distance: only what is near is drawn](draw-distance.md#draw-distance-only-what-is-near-is-drawn) | `DrawDistance` at `src/lib.rs` line 165; `DrawWithin` at line 165; `OutOfDrawRange` at line 387 |
| [The `DrawDistance`, `DrawRadius` and `DrawCell` properties](draw-distance.md#the-drawdistance-drawradius-and-drawcell-properties) | `"DrawDistance"` in `assets/levels/LVL_City_1x0.glb`; `"DrawCell"` in `assets/levels/LVL_City_0x0.glb` |
| [Fog by distance](effects/fog.md) | `Fog` at `src/lib.rs` line 134 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 294; `GamepadButton` at line 302 |
| [A second controller](input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 276 |
| [The `Player` property](input/more.md#the-player-property) | `"Player"` at `src/lib.rs` line 271 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/tour.rs` line 118 |
| [The `PropSpawn` property](levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_City_0x0.glb` |
| [Messages and observers](lifecycle/messages.md) | `add_message` at `src/tour.rs` line 37 |
| [Setup and teardown of one object](lifecycle/objects.md) | `Added` at `src/kinds/bin.rs` line 49 |
| [Sub-states and pausing](lifecycle/pause.md) | `Virtual` at `src/tour.rs` line 111 |
| [Coloured lights for what moves](lighting.md#coloured-lights-for-what-moves) | `Ambient` at `src/lib.rs` line 218; `Sun` at line 220 |
| [A sky](lighting/shadows-and-sky.md#a-sky) | `Sky` at `src/lib.rs` line 217 |
| [Level of detail by distance](lod.md#level-of-detail-by-distance) | `Lod` at `src/measure.rs` line 183; `lods_from_names` at `src/lib.rs` line 184 |
| [`<name>_LOD1`, `_LOD2`, `_LOD3` object names](lod.md#name_lod1-_lod2-_lod3-object-names) | `"_LOD` at `make-city.py` line 351; `lods_from_names` at `src/lib.rs` line 184 |
| [The `LodDistance` property](lod.md#the-loddistance-property) | `"LodDistance"` in `assets/props/PROP_Block.glb` |
| [Automatic levels of detail](lod/automatic.md) | `"LodLevels"` in `assets/props/PROP_Rotunda.glb` |
| [The `LodLevels` property](lod/automatic.md#the-lodlevels-property) | `"LodLevels"` in `assets/props/PROP_Rotunda.glb` |
| [The `LodTopTriangles` property](lod/automatic.md#the-lodtoptriangles-property) | `"LodTopTriangles"` in `assets/props/PROP_Rotunda.glb` |
| [The `LodTriangles` property](lod/automatic.md#the-lodtriangles-property) | `"LodTriangles"` in `assets/props/PROP_Rotunda.glb` |
| [The `LodDistances` property](lod/automatic.md#the-loddistances-property) | `"LodDistances"` in `assets/props/PROP_Rotunda.glb` |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 384; `Camera3d` at line 209 |
| [The `Model` property](models.md#the-model-property) | `Model` at `src/kinds/pedestrian.rs` line 57 |
| [Billboards](models/billboards-and-copies.md#billboards) | `Billboard` at `src/tour.rs` line 569 |
| [Hiding an entity and all under it](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) | `Hidden` at `src/lib.rs` line 386 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/measure.rs` line 255 |
| [A world in tiles](tiles.md#a-world-in-tiles) | `Tiles` at `src/lib.rs` line 169; `TileLoaded` at `src/tour.rs` line 37; `TileUnloaded` at line 38 |
| [Memory: slots and budgets](tiles.md#memory-slots-and-budgets) | `.tile_budget` at `src/lib.rs` line 175; `.prop_budget` at line 176; `.stats` at line 412 |
| [Two radii: loaded, then spawned](tiles/radii.md#two-radii-loaded-then-spawned) | `.spawn_radius` at `src/lib.rs` line 172; `.load_radius` at line 171; `PieceSpawned` at `src/tour.rs` line 39; `PieceDespawned` at line 40 |
| [The `SpawnRadius`, `LoadRadius` and `PropLodDistances` properties](tiles/radii.md#the-spawnradius-loadradius-and-proploddistances-properties) | `"SpawnRadius"` in `assets/levels/LVL_City_0x0.glb`; `"PropLodDistances"` in `assets/levels/LVL_City_2x0.glb` |
| [Versions by distance](tiles/radii.md#versions-by-distance) | the file `assets/props/PROP_Tower_LOD1.glb` |
| [Pause](ui/screens.md#pause) | `.pause` at `src/tour.rs` line 127 |
| [The `InstanceOf` property](workflow/copies-and-rules.md#the-instanceof-property) | `"InstanceOf"` in `assets/levels/LVL_City_0x0.glb` |
| [Fields](workflow/fields.md#fields) | `Field` at `src/kinds/bin.rs` line 25; `Fields` at line 28 |
| [Kinds](workflow/kinds.md#kinds) | `.add_kind` at `src/lib.rs` line 156; `"Kind"` in `assets/levels/LVL_City_0x0.glb` |
| [The `Spawner`, `SpawnCount`, `SpawnEvery`, `SpawnMaxAlive`, `SpawnScatter` and `SpawnRespawn` properties](workflow/spawners.md#the-spawner-spawncount-spawnevery-spawnmaxalive-spawnscatter-and-spawnrespawn-properties) | `"Spawner"` in `assets/levels/LVL_City_0x0.glb`; `Spawner` at `src/lib.rs` line 166 |

- **Engine types:** [`Ambient`](reference.md#ambient),
  [`AnimationPlayer`](reference.md#animationplayer),
  [`Billboard`](reference.md#billboard), [`Camera3d`](reference.md#camera3d),
  [`Character`](reference.md#character), [`CharacterShape`](reference.md#charactershape),
  [`ClearColor`](reference.md#clearcolor), [`Clock`](reference.md#clock),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`DisplaySettings`](reference.md#displaysettings),
  [`DrawDistance`](reference.md#drawdistance),
  [`DrawDistanceStats`](reference.md#drawdistancestats),
  [`DrawWithin`](reference.md#drawwithin), [`FaceMovement`](reference.md#facemovement),
  [`Field`](reference.md#field), [`Fields`](reference.md#fields),
  [`Fog`](reference.md#fog), [`FollowCamera`](reference.md#followcamera),
  [`FrameStats`](reference.md#framestats), [`Hidden`](reference.md#hidden),
  [`Kind`](reference.md#kind), [`KindCommands`](reference.md#kindcommands),
  [`KindInfo`](reference.md#kindinfo), [`KindShape`](reference.md#kindshape),
  [`Lod`](reference.md#lod), [`Mesh`](reference.md#mesh), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Model`](reference.md#model),
  [`MoveIntent`](reference.md#moveintent),
  [`MoveRelativeTo`](reference.md#moverelativeto),
  [`OutOfDrawRange`](reference.md#outofdrawrange),
  [`PieceDespawned`](reference.md#piecedespawned),
  [`PieceSpawned`](reference.md#piecespawned), [`Port`](reference.md#port),
  [`Properties`](reference.md#properties), [`PropertyApp`](reference.md#propertyapp),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Scenes`](reference.md#scenes),
  [`Sky`](reference.md#sky), [`Spawner`](reference.md#spawner),
  [`Sprite`](reference.md#sprite), [`Sun`](reference.md#sun), [`Text`](reference.md#text),
  [`TextureId`](reference.md#textureid), [`TileCoord`](reference.md#tilecoord),
  [`TileLoaded`](reference.md#tileloaded), [`TileUnloaded`](reference.md#tileunloaded),
  [`Tiles`](reference.md#tiles), [`Unit`](reference.md#unit), [`View`](reference.md#view).
  Crates: `ps2-rt`, `bevy_ps2`.

### Console status

Its 25 checks passed on a real PlayStation 2 on 27 December 2026 (3,004 KiB of RAM of
4,096), where it keeps 50 frames a second: 11.8 ms of work a frame at the street corner,
of 20 ([the times](distances.md#timed-on-a-console)). What is still to be looked at there
is in [console-todo/city.md](../console-todo/city.md).

### Files

- `examples/city/src/kinds`, with `lib.rs`, `shots.rs`, `tour.rs` beside it: the program
- `examples/city/make-city.py`: the script that makes its assets (run it again to change
  them)
- `examples/city/art/`: the Blender sources (`City.blend`)
- `examples/city/assets/`: what the game reads by name; `properties.json`; `characters/`:
  `CH_Walker.glb`; `collision/`: `COL_City_0x0.glb`, `COL_City_0x1.glb`,
  `COL_City_1x0.glb`, `COL_City_1x1.glb` and 4 more; `levels/`: `LVL_City_0x0.glb`,
  `LVL_City_0x1.glb`, `LVL_City_1x0.glb`, `LVL_City_1x1.glb` and 4 more; `props/`:
  `PROP_Bin.glb`, `PROP_Block.glb`, `PROP_Car.glb`, `PROP_Lamp.glb` and 4 more

### See also

- [`fields` and `streaming`](tiles/examples.md): tiles, and two radii, with less round
  them.
- [`draw-distance`](draw-distance.md#the-draw-distance-example),
  [`lod`](lod/examples.md#the-lod-example): one distance at a time.
- [`workflow`](workflow/kinds.md): kinds and spawners from the beginning.
- [The examples' gallery](gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [The three distances](distances.md): what the city shows, with every measurement.
- [Kinds](workflow/kinds.md): the shape each file of `src/kinds/` has.
- [A world in tiles](tiles.md).
