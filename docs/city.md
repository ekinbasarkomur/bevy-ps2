# The city example, a tour

[`examples/city`](examples.md#city) is a small city with cars, bins, lamps and
pedestrians, made to show the [three distances](distances.md) at work: what is in
memory, what exists, what is drawn. This page is how to run it, what to try, and how
to read its code. The guide to the distances themselves, with the measurements, is
[The three distances](distances.md).

![The same street in Blender and in the game](images/distances/city-blender-game.png)

Checked on a PC, the web and a console (3,004 KiB of RAM of 4,096), where it keeps 50
frames a second: 14.4 ms of work a frame at the street corner, of 20
([the times](distances.md#timed-on-a-console)).

## Run it

```sh
./x pc city --run          # a window
./x web city --run         # a browser
./x ps2 city --release     # the console's program
./x pc city --release --test
```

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

## What is on screen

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

## What to try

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

## The files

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

### The city in Blender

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

### `src/lib.rs`: the world

Read it from the top: the constants of the three distances, the `Settings` the d-pad
changes, then `main`, which is the whole plan:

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

### `src/kinds/`: one file a kind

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

### `src/tour.rs`: the tour and the checks

A script takes the player 310 m east along the long street at 50 m a second (fast, so
that the test is short) and stops four times (at the corner until the camera has come to rest, and then with the clock standing still, so that every count is of the same view). On the way a system in `First` notes
what happened; at the end 25 checks look at the notes. Where the files come slowly (a
console reading through the network), the game's clock stands until the first tile is in,
and at the first stop until everything round the player is: the cars, which go by the
clock, are then where they are on a machine that loads fast.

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
(`0xbe9f7232` on a PC and in a browser). [The three distances](distances.md#13-what-the-city-measured)
has them.

## Experiments

The table [Try changing](distances.md#12-try-changing) lists changes with what each
did when it was tried. Three more to make yourself (these were not run for this page):

- Give one block `DrawDistance` = 60 on its marker in Blender, export, and walk away
  from it. Is one building that vanishes among those that do not worse than fog?
- Set a car's `SpawnRadius` below its `DrawDistance` (30 against 40). Where does the
  car first appear? This is why the spawn radius belongs above the draw distance.
- Change `SpawnCount` on a `Crowd` spawner and watch WALKERS.

## The pictures

`tools/doc-shots/run.sh` takes the pictures of Blender (it opens a Blender window on
a copy of the example's folder), `tools/doc-shots/city-frames.sh` the frames of the
game (it builds the example with the feature `shots`, a photo tour in
`src/shots.rs`), and `tools/doc-shots/city_rings.py` draws the city from above.
