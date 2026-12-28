# Occluders

Stand in a street and look along it. Behind the houses on either side there are yards,
sheds, cars, people. You see none of them, and yet a renderer works on every one: each
is in front of the camera and near enough, so each is turned, lit and sent to the
graphics hardware, only to lose to the wall in front of it pixel by pixel.

An **occluder** is your way of telling the engine "nothing can be seen through this".
You mark the few large solid things of a level (a building's body, a wall, a hill) and
switch occlusion on. From then on, what stands wholly behind one of them, as the
camera sees it, is skipped before any of its corners are worked on. It is still there:
its entity is spawned, and it moves, animates, collides and thinks as before. Only its
drawing stops.

This is for speed and nothing else. The picture does not change by a single pixel: the
example compares the two, and that comparison is the feature's own test.

The example is [`examples/occluders`](../examples/occluders/src/lib.rs): a street
between two rows of tall blocks with 588 crates in the yards behind them. At street
level 82 % fewer triangles are drawn.

![The example on screen: a street between two rows of blocks](images/examples/occluders.png)

Run on a console: it leaves out the same meshes there as on a PC, and the picture is the
same to the pixel at all eleven places. The job costs 2 to 5 ms a frame there, so it pays
only where much stands behind your occluders ([What it costs](#what-it-costs)).

## In this chapter

- [Occluders: not drawing what is hidden](#occluders-not-drawing-what-is-hidden)
  - [Switch it on](#switch-it-on)
  - [How the engine decides](#how-the-engine-decides)
  - [What makes a good occluder](#what-makes-a-good-occluder)
  - [What the game can read](#what-the-game-can-read)
  - [Seeing what it does](#seeing-what-it-does)
  - [When it pays, and when it does not](#when-it-pays-and-when-it-does-not)
  - [Three ways of not drawing, side by side](#three-ways-of-not-drawing-side-by-side)
  - [The rules](#the-rules)
  - [Try changing](#try-changing), [Common mistakes](#common-mistakes), [Limits](#limits),
    [What it costs](#what-it-costs)
- [The `Occluder`, `OccluderMargin` and `OccluderOnly` properties](#the-occluder-occludermargin-and-occluderonly-properties)
- [The `occluders` example](#the-occluders-example)

## Occluders: not drawing what is hidden

### Switch it on

Two things: a resource for the game, and a component on each thing that hides.

In outline (not from an example):

```rust
// Once: occlusion is on.
commands.insert_resource(Occlusion::new());

// On each large solid thing: nothing can be seen through the box of its mesh.
commands.spawn((Mesh3d::new(tower, GREY), place, Occluder::from_mesh()));
```

Nothing happens with only one of the two. Remove the resource to switch occlusion off:
everything is drawn again in the same frame.

In the example the blocks get their `Occluder` from the level ([its Blender properties](#the-occluder-occludermargin-and-occluderonly-properties)), so the
whole of it in the game's code is one line where the app is built and one function
with the settings:

From `examples/occluders/src/lib.rs`:

```rust
    .add_plugins(Ps2Plugin)
    // The custom property `Occluder` of an object in Blender becomes its `Occluder`
    // (with `OccluderMargin` and `OccluderOnly` beside it), `DrawDistance` its
    // `DrawWithin`.
    .property::<Occluder>("Occluder")
    .property::<DrawWithin>("DrawDistance")
    // Occlusion is on.
    .insert_resource(settings())
```

From `examples/occluders/src/lib.rs`:

```rust
fn settings() -> Occlusion {
    Occlusion::new()
}
```

| Setting | Default | |
|---|---|---|
| `max_occluders` | 8 | How many occluders a frame uses at most: those that cover most of the picture. Every mesh in view is tested against each of them, so the cost grows with it. At most 16 |
| `min_screen_size` | 0.02 | The share of the picture an occluder must cover to be used at all: 0.02 is a fiftieth of the screen. One that covers little hides little |
| `every` | 1 | The occluders are chosen once in this many frames. In between the same ones are used, from where they and the camera are now, so nothing goes wrong: a better occluder is only taken up a few frames late. Worth raising in a level with hundreds of occluders |
| `from` | `DrawFrom::Camera` | Where things are hidden from. Leave it alone in a game: anything else leaves out what the camera can see. It is for looking at occlusion from outside ([below](#seeing-what-it-does)) |

Each has a builder method: `Occlusion::new().max_occluders(4).every(8)`.

### How the engine decides

Once a frame, after everything has moved and the camera is where the frame will be
drawn from:

1. **Choose.** Every `Occluder` is looked at: is it in view, and how much of the
   picture does it cover from here? The `max_occluders` that cover most are taken.
   One that covers less than `min_screen_size` is not, nor one that is not drawn
   itself.
2. **Work out what each hides.** From the camera, a box has an outline: four or six of
   its twelve edges. A plane through the camera and each of those edges, and the box's
   far sides, close off the part of the world that is wholly behind the box. That is at
   most eleven planes an occluder.
3. **Test.** Each mesh has a ball that holds all of its corners (the one the edge of
   the view and the draw distance use). A mesh is left out when its ball is wholly
   inside one occluder's planes: inside every plane of the outline, and wholly past
   one of the far sides. Usually the first or second plane already says no.
4. **Mark.** What is left out gets the marker `Occluded`, and the renderer skips it.

What follows from that, and is worth knowing:

- **Wholly, or not at all.** A crate that shows past the corner of a building by a
  hand's width is drawn, all of it. So is one whose *ball* shows past the corner while
  the crate itself does not: the test errs on the side of drawing.
- **One occluder at a time.** A long lorry half behind one house and half behind the
  next is drawn, although you see none of it. Occluders do not work together.
- **Behind, not inside.** A door set into a wall, a sign on it, a lamp inside the
  box: all drawn. Only what is clear of the box's far side is left out.
- **Every frame afresh.** There is no memory and no delay: the frame a crate comes out
  from behind a corner, it is drawn. That is why there is no hysteresis here as the
  draw distance has: there a thing may be left out a little late or early and nobody
  can tell, here a thing drawn one frame late would be a hole in the picture, and a
  thing left out can by definition not be seen flickering.
- **Too near is not solid.** The camera cuts away what is nearer than its `near`
  distance. Stand 60 cm from a wall with `near` at 1 m and you look *through* the
  wall. So an occluder the camera is inside, or nearer to than the corners of its near
  plane are, hides nothing.

### What makes a good occluder

**Large, near and solid.** A building at the roadside. A wall round a yard. A hill
between two valleys. The side of a canyon. A parked lorry, a closed gate, a ship: an
occluder moves, turns and grows with its entity, so it may be on something that moves.

**Few.** Mark the dozen big things of a street, not every crate. Each frame only eight
are used; the others cost a look each when the eight are chosen.

**A box inside the thing, never around it.** The engine believes the box. Wherever the
box is and the thing is not, what stands behind that empty space is left out although
you can see it. So:

| The thing | The box |
|---|---|
| A plain block | Its own: `Occluder::from_mesh()`, or the `Occluder` property |
| A house with eaves, a sign, a balcony | The body without them: a margin (`Occluder::from_mesh().margin(2.0)`) takes that many metres off every side |
| A round tower, a hill, a rock | A box that fits inside: `Occluder::new(half_sizes)`, or a plain box modelled inside it in Blender (`OccluderOnly`) |
| A row of houses that touch | One long box inside the row. Twelve boxes hide less than one: a thing behind two neighbours is behind neither alone |
| An arch, a gate you can see through, a fence, a building on stilts, a window you look through, a tree | **None.** It has a hole |

**The mistake: something with a hole.** An arch has two pillars and a beam. The box of
its mesh is a wall: mark it, and everything you should see through the arch is gone.
Nothing warns you: the engine cannot know that the box is not solid. If a thing
vanishes where it should be seen, look for the occluder in front of it
([the debug lines](#seeing-what-it-does) lead to it). An arch can still hide things: mark each pillar by itself.

**Let it go into the ground.** The outline of a box has a bottom edge too. A box that
stops exactly at the ground hides nothing that reaches below that edge as the camera
sees it, and a crate's ball does reach a little under the ground it stands on. The
example's blocks go 2 m into the ground for that reason. A margin lifts the bottom
with the other sides: one more reason to model a building's body a little deeper than
the ground.

In code, with the box given:

In outline (not from an example):

```rust
// A hill: no mesh of its own here, a box 60 m long, 8 m high and 24 m deep inside it.
commands.spawn((
    Transform::from_xyz(0.0, 4.0, -60.0),
    Occluder::new(Vec3::new(30.0, 4.0, 12.0)),
));
```

### What the game can read

`Occluded` is on every entity with a mesh that was left out for being behind an
occluder. The engine puts it on and takes it off.

In outline (not from an example):

```rust
// Enemies behind a wall think a little less.
fn think(enemies: Query<&mut Enemy, Without<Occluded>>) { .. }
```

It is looked at again in every frame the entity is in view and in range. While the
entity is out of view, or out of the draw distance, it is not tested and keeps the
marker it had (nobody saw it then either).

The markers are set in `PostUpdate`, by the last of the engine's late jobs. A system
in `Update` reads last frame's; one that must read this frame's goes after them:

In outline (not from an example):

```rust
app.add_systems(PostUpdate, count_hidden_enemies.after(Ps2Systems::LateJobs));
```

`OcclusionStats` says what the last frame did:

| | |
|---|---|
| `used` | Occluders used |
| `known` | Occluders looked at when they were last chosen from |
| `tested` | Meshes and copies tested: those in view and in range |
| `hidden`, `copies` | Entities, and copies of an `Instances`, left out |
| `occluders()`, `volumes()`, `undrawn()` | Which occluders, what each hid, and which entities were left out |

The example's words on screen are made from it, with the meshes the renderer drew:

From `examples/occluders/src/lib.rs`:

```rust
"OCCLUSION ON  OCCLUDERS {}\nDRAWN {} OF {} MESHES IN VIEW\nTRIANGLES {}, LEFT OUT {}",
left_out.used,
drawn,
drawn + left_out.hidden + left_out.copies,
stats.triangles,
triangles_left_out(&left_out, &parts, &instances, &meshes),
```

### Seeing what it does

With the `debug` feature of `bevy_ps2` and the `DebugPlugin`
([Debugging](debugging.md)), one system draws it all:

In outline (not from an example):

```rust
app.add_systems(Update, bevy_ps2::draw_occluders);
```

- every occluder's box, margin taken off: **green** while it is one of those in use,
  **grey** while it is not (too small on screen, out of view, hidden itself, or the
  camera too near);
- a **red cross** on the middle of everything left out, and a red line from it to the
  occluder that hides it.

What to look for: a red cross on something you can see. Follow its line: that box is
not solid there.

In the example □ (C on the keyboard) switches the lines on. Walk into an alley and
look at a yard: the crates in sight have no cross, the ones behind the corner do.

To look at it from outside, hide things from one camera and look from another:

In outline (not from an example):

```rust
// What the game's camera would leave out, seen from a camera that flies.
commands.insert_resource(Occlusion::new().from(DrawFrom::Entity(game_camera)));
```

With the [fly camera](debugging.md) you then see the world as the game's camera
leaves it: whole behind you, with the hidden things missing behind each block.

### When it pays, and when it does not

It pays when large things stand close to the camera and a lot stands behind them:

| Where | |
|---|---|
| At street level between buildings | Yes: this is what it is for. The example leaves out 82 % of the triangles |
| In a walled yard, a canyon, a maze of hedges | Yes |
| Inside a building, room after room | Yes if the walls are thick enough to be boxes; mark walls, not rooms |
| Open country, a plain, the sea | No: nothing stands behind anything. Every mesh in view is tested and none is left out. Use a [draw distance](draw-distance.md) |
| From high above (a strategy game, a map view) | No: from above a building hides its own footprint and little else. Remove the resource while the camera is up there |
| A world of small things only | No: nothing covers a fiftieth of the picture |

The example shows the last three in numbers. From a roof 60 m up, 441 meshes are
tested and 215 left out: still worth it over a street of tall blocks, less than from
the ground. From 400 m up no block covers a fiftieth of the picture, none is used, and
then no mesh is tested at all: the frame costs the choosing and nothing more.

**A city where it would save little.** [`examples/city`](city.md) is 97 buildings
on tiles of 128 m, with a draw distance, levels of detail and a ground cut into pieces.
It has no occluders. Its tour estimated what they would save: of the meshes drawn at a
stop, which are wholly behind **one** building (five lines from the camera to each
mesh's ball, all stopped by the building's collision box; an estimate on the generous
side).

| Stop | Draw distance | Triangles behind one building |
|---|---|---|
| The start, looking down the long street | 80 m | 86 of 1,666 (5 %) |
| The square, looking at the hall | 80 m | 210 of 1,814 (12 %) |
| The corner | 80 m | 30 of 908 (3 %) |
| The end | 80 m | 30 of 1,510 (2 %) |
| The corner | off | 420 of 2,808 (15 %) |

So in that city occluders would save 2 to 12 % of the triangles, and 15 % with the
draw distance off. That is little: about what the test of every mesh costs, or less.
The draw distance and the levels of detail have already taken what a building hides:
what is far behind it is not drawn at all, or drawn in ten triangles. And its streets
are wide and its buildings apart, so much of what is near shows between them.
([The numbers where they were measured](distances.md#hidden-behind-buildings).)

This page's example saves 82 % because it is the other kind of level: blocks 22 m wide
and 18 to 30 m high with alleys of 8 m between them, nearly 600 things in the yards
right behind them, and no draw distance. Expect occluders to pay in a level like that:
narrow streets between blocks much taller and wider than the gaps, with a lot standing
close behind them; rooms and corridors behind thick walls; a canyon or a walled yard.
Expect little where a draw distance already ends the view a block or two away, where
the buildings stand apart, or where what is behind them is cheap. **Measure before
marking a level**: switch occlusion on, read `OcclusionStats` and the frame's
triangles at the places that matter, and leave it out if the difference is small.

When nothing is hidden, the cost that remains is the test: a few multiplications for
each mesh in view and each occluder in use (see [What it costs](#what-it-costs)).

### Three ways of not drawing, side by side

The engine leaves a mesh out for three reasons of its own. They are tried in this
order, and each spares the next its work:

| | The edge of the view | [Draw distance](draw-distance.md) | Occluders |
|---|---|---|---|
| Leaves out | What is beside or behind the camera, or past its far distance | What is farther than a set distance | What is wholly behind a large solid thing |
| You do | Nothing: it is always on | Insert a `DrawDistance`; cut large meshes into pieces (`DrawCell`) | Insert an `Occlusion`; mark the large solid things `Occluder` |
| Decided by | The mesh's ball against the view | The mesh's ball against a distance | The mesh's ball against the planes of up to eight boxes |
| When | While drawing, mesh by mesh | A job, last but one before drawing | A job, last before drawing |
| Can it be seen that something is missing? | No | Yes, at the edge: hide it with fog | No: the picture is the same |
| The game reads | `Profile::culled_meshes` | `OutOfDrawRange`, `DrawDistanceStats` | `Occluded`, `OcclusionStats` |
| Pays | Always | In a large world | Between large things: streets, yards, canyons |
| Costs, when it saves nothing | A test a mesh | A pass over the meshes | A test for each mesh in view and occluder in use |

They work together. What is out of range is not tested against the occluders; what is
out of view is not either; an occluder that is out of range hides nothing. And the
game's own [`Hidden`](reference.md#hidden) is separate from all three: what the game
hides stays hidden, and none of the three ever shows it.

[Level of detail](lod.md) is a fourth thing and not one of these:
it draws fewer triangles of what is drawn.

### The rules

- **Measured by the ball.** A mesh is left out when the ball that holds all of its
  corners is wholly behind one occluder. A skinned mesh is measured by the ball of
  this frame's pose.
- **Only what would be drawn is tested.** Not what is out of view, not what is out of
  the draw distance.
- **An occluder that is not drawn hides nothing**: with the game's `Hidden` on it or
  above it, or with `OutOfDrawRange`. Nor one that is itself wholly behind another.
- **The game's `Hidden` and the draw distance are separate.** What is behind an
  occluder is marked `Occluded` and nothing else.
- **One camera draws a frame**, and things are hidden from where it is this frame,
  shake and blend included.
- **First frame.** An `Occluder::from_mesh()` is measured in the first frame the
  engine sees it and used from the next.

### Try changing

Each row is one change, tried on a PC with `./x pc occluders --test`; the numbers are
from the table that run prints. A check that fails after a change is not a bug: it is
the example noticing the change.

Unchanged: 22 checks pass; over the six street-level places 2,920 triangles are drawn
with occlusion and 15,508 without (82 % fewer); the picture is the same at all eleven
places.

**The settings** (the one line in `settings()`, `examples/occluders/src/lib.rs`):

| Change | What happens | What the run prints |
|---|---|---|
| `Occlusion::new().max_occluders(1)` | One block hides its own yard and no more. Along the street 4,753 triangles are drawn where eight occluders leave 589 | Street level 10,240 of 15,508 (34 % fewer). On the walk 19,623 things are left out instead of 106,479, and up to 5,621 triangles a frame are drawn instead of 723. 16 pass, 6 fail: the sliding crate and the reed are never behind the one block in use |
| `.max_occluders(2)` | The two nearest blocks | 7,252 (54 % fewer). 20 pass, 2 fail |
| `.max_occluders(4)` | Nearly all of it at street level. From a roof it is not enough: 4,818 triangles where eight leave 3,006 | 3,532 (78 % fewer). All 22 pass |
| `.max_occluders(16)` | Nothing more at street level: no more than eight blocks cover a fiftieth of the picture there. From a roof nine do, and 2,982 triangles are drawn instead of 3,006 | 2,920 (82 % fewer), as with eight. On the walk up to ten are used. 21 pass; "never more than eight occluders in a frame" fails, as it should |
| `.min_screen_size(0.0)` | Every block in view may be used, however small. From 400 m above eight are, all 727 meshes are tested against them, and none is left out: the cost with nothing saved | Street level as before. "FROM ABOVE" reads 8 / 727 / 0+0. 21 pass, that place's check fails |
| `.min_screen_size(0.1)` | Only blocks that cover a tenth of the picture. Along the street three are left and 1,225 triangles drawn; from a roof none | 3,616 (77 % fewer). 20 pass, 2 fail |
| `.every(8)` | Nothing to see. The blocks are chosen once in eight frames and used from where the camera is in each | The same table to the last number. All 22 pass; the picture is the same at all eleven places |

**The camera's height** (`const EYE`, at the top of the same file; the blocks are 18 to 30 m high):

| Change | What happens | What the run prints |
|---|---|---|
| `EYE` from 1.7 to 12.0 | Still below every roof: as on the ground | 2,874 of 15,570 (82 % fewer). All 22 pass |
| `EYE` to 40.0 | Above every roof, looking level. The near yards are in sight over the roofs; what is left out is what stands behind a block as seen from above its far edge | 3,836 of 12,044 (69 % fewer). On the walk 62,892 things are left out instead of 106,479. 18 pass, 4 fail, among them the wall the camera is no longer near |

More rows, edits of the Blender properties, are [under the properties](#try-changing-1).

### Common mistakes

| What you see | Why | Do |
|---|---|---|
| Nothing is left out | There is no `Occlusion`, or no `Occluder` in view | Both are needed. The boxes as lines ([above](#seeing-what-it-does)) show which are used |
| Something in plain sight is gone | An occluder in front of it is not solid there: it has a hole, or its box is larger than the thing | Follow the red line to it; take the `Occluder` off, or give it a margin |
| An occluder's own building has left at its draw distance and still hides things | The box is an object of its own with no distance | The same `DrawDistance` on both |
| A thing behind two houses that touch is drawn | One occluder at a time | One long box in both |
| A crate behind a block is drawn although its box is hidden | The ball round it reaches under the ground or past the corner | Let the block go into the ground |

### Used in

Every example in which `Occlusion` or `Occluded` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`occluders`](#the-occluders-example) | `Occlusion` at `examples/occluders/src/lib.rs` line 328; `Occluded` at line 588 | The whole street; switched on and off to compare |

### Limits

- **One occluder at a time, no fusing.** What is half behind one box and half behind
  the next is drawn. In the example that is why "ALONG THE STREET" still draws 29
  meshes where an eye counts fewer. Make neighbours that touch one box.
- **Boxes only.** A round or slanted thing is a box that fits inside it, and hides
  less than the thing does.
- **Balls only.** A long thin thing has a large ball and is rarely wholly behind
  anything.
- **Meshes and copies only.** Billboards, blob shadows and particles behind an
  occluder are drawn as before. Lights are not affected.
- **The engine cannot check your boxes.** One that is not solid leaves out what can
  be seen.
- **At most 16 occluders a frame.**
- **On a console it can cost more than it saves.** See the table below: measure your own
  level with it on and off.

### What it costs

A game without an `Occlusion` and without an `Occluder` has none of this code: the
engine's size guard builds three programs that use neither (`hello`, `quads`, `rally`),
and each is the same size to the byte with this feature in the engine.

**Bytes, for a game that uses it.** Measured by adding the two lines of [Switch it on](#switch-it-on) to
`examples/cubes`, which has neither a draw distance nor occluders, and building it
again:

| | Without | With occlusion | The difference |
|---|---|---|---|
| The web page's program (`cubes.wasm`) | 1,570,958 | 1,664,390 | 93,432 bytes (91 KiB) |
| The console's program in memory (`cubes.elf`) | 1,530,557 | 1,626,813 | 96,256 bytes (94 KiB) |

Nearly all of that is not the test, which is small, but what reads the world for it:
Bevy's code for each kind of query the job asks. The console's budget for a whole game
is 4,096 KiB.

**Memory while it runs.** Nothing is allocated in a frame once the lists have grown to
the level's size: an `Occluder` is 32 bytes on its entity, `Occluded` none, and
`OcclusionStats` keeps up to 16 boxes with their planes and one number for each entity
left out.

**Time, on a PC.** The example's last 240 frames stand at "ALONG THE STREET", 120 with
occlusion on and 120 with it off, and the run prints the mean time of the engine's
work before drawing. There the job passes over about 730 mesh entities, chooses from
13 occluders, and tests 533 meshes and 90 copies against 7 of them:

| | Occlusion on | Off | |
|---|---|---|---|
| The engine's work before drawing, microseconds a frame | 65 to 143 | 29 to 84 | In six runs the difference was 34 to 97: the job. The machine was busy with other builds, so take the low end as nearer the truth |
| Meshes drawn | 29 | 540 | |
| Triangles drawn | 589 | 6,745 | |

So on a PC it costs some tens of microseconds and spares the renderer 511 meshes and
6,156 triangles. What that saving is worth in time, this PC cannot say: its renderer
draws in software, where the time goes to pixels, and hidden things have few (the
whole frame took 13.4 ms with occlusion and 13.6 ms without). On a console the work
saved is real work, turning and lighting every corner of every hidden mesh and
sending it to the graphics chip, and the job itself is slower than here.

**Time, on a console** (PAL, 50 Hz, a release build, 27 December 2026; the mean of 50
frames at each place, in microseconds; a frame has 20,000; before
[meshes at the edge of the view](optimise/vu1.md#clipping-and-the-guard-band) cost the main
CPU half as much, so a frame now takes less in every row). "The job" is what the
engine's work before drawing takes more with occlusion on.

| Place | Whole frame, off | On | Saved | The job | Drawing 3D, off | On | Triangles, off | On |
|---|---|---|---|---|---|---|---|---|
| Along the street | 17,831 | 11,799 | **6,032** | 4,197 | 15,350 | 5,069 | 6,745 | 601 |
| Into an alley | 12,096 | 11,498 | 598 | 2,763 | 9,569 | 6,247 | 2,428 | 380 |
| Facing a block | 11,608 | 11,284 | 324 | 2,555 | 9,121 | 6,247 | 2,146 | 370 |
| Across a corner | 10,961 | 11,602 | −641 | 2,440 | 8,465 | 6,657 | 1,649 | 490 |
| Past the eaves | 11,870 | 12,314 | −444 | 2,623 | 9,349 | 7,199 | 2,103 | 735 |
| Through the arch | 8,168 | 10,139 | −1,971 | 1,851 | 5,657 | 5,786 | 425 | 365 |
| From a roof | 15,949 | 16,345 | −396 | 4,666 | 13,422 | 9,183 | 5,586 | 3,008 |
| From above, 400 m | 18,676 | 18,823 | −147 | 146 | 16,146 | 16,147 | 8,980 | 8,980 |
| 60 m up, looking down | 16,893 | 15,287 | 1,606 | 4,785 | 14,406 | 8,009 | 6,450 | 2,606 |

- **It pays in the dear views and costs in the cheap ones.** It evens frames out: the
  longest frame at street level goes from 17.8 ms to 12.3. If your worst view already
  fits the frame, leave it off.
- **The job is a list of everything first**: 1.9 ms with 13 meshes to test, 4.2 ms with
  533 and 90 copies. So it costs least in a level of few entities.
- **`max_occluders(4)` is not worth it here**: it takes 0.1 ms off at most street-level
  places, and loses 0.7 ms in the alley and 2.0 ms from the roof, where the boxes given
  up were hiding something. Keep the default of 8.

To repeat it: `./x ps2 occluders --release --features=measure --test` prints the whole
table (`examples/occluders/src/measure.rs`). A normal build has none of that.

## The `Occluder`, `OccluderMargin` and `OccluderOnly` properties

### What it does

`Occluder` on a mesh object says "nothing can be seen through the box of this mesh". The
other two say how the box differs from the mesh.

### Where to put it in Blender

**Where to put it.** On the object that is the solid body. If a building is one object
with its balconies and its sign, either give it a margin or model a plain box inside
it with `OccluderOnly`: the second is always right and costs twelve triangles in the
file and none in the game.

**A box that stands for something else** (`OccluderOnly`, or an `Occluder::new` on an
entity without a mesh) goes on hiding when the thing it stands for is no longer drawn:
the engine does not know they belong together. With a
[draw distance](draw-distance.md) that matters: give the box the same `DrawDistance`
property as the thing (as the silo and its core have), and it stops hiding when it is
out of range itself.

Not for an object the converter cuts into pieces (`DrawCell`) or one with levels of
detail: the box is measured once, from the mesh the object's own entity has in its
first frame.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Occluder` | on or off: a tick box, 1, or any word but `off`, `no` and `false` | off | The box of the object's mesh is an occluder. The box runs along the object's own axes, so a house turned 30 degrees has a box turned 30 degrees: model the body square to its own axes |
| `OccluderMargin` | a number: metres | 0 | Taken off every side of that box. Below 0 counts as 0 |
| `OccluderOnly` | on or off | off | The object is only there to give the box: its mesh is never drawn |

The last two are read only beside an `Occluder` that is on.

### What it becomes in the game

An [`Occluder`](reference.md#occluder) on the object's entity, once the game has said
that the property is this component:

From `examples/occluders/src/lib.rs`:

```rust
    .property::<Occluder>("Occluder")
```

It hides nothing until the game has an `Occlusion` ([switch it on](#switch-it-on)).

### Example

The example's level, as its `make-assets.py` writes it:

| Object | Properties | Why |
|---|---|---|
| `Block.N1` to `N6`, `Block.S1` to `S6` | `Occluder` = 1 | Plain boxes, 22 m wide and 20 m deep, sunk 2 m into the ground |
| `Block.N5` | and `OccluderMargin` = 2 | Its roof sticks out 2 m all round. The box of the mesh is the roof's size from top to bottom: 2 m of air on every side of the body. The margin takes that off |
| `Arch` | none | One sees through it |
| `Silo` | `DrawDistance` = 60 | An eight-sided tower, 24 m across: no box. It is drawn, and hides nothing by itself |
| `Silo.Core` | `Occluder` = 1, `OccluderOnly` = 1, `DrawDistance` = 60 | A plain box modelled inside the silo, 15 m square. It is the silo's occluder and is never drawn |

The block with the eaves:

From `examples/occluders/make-assets.py`:

```python
            extras = {"Occluder": 1}
            if name == "Block.N5":
                # ...
                extras["OccluderMargin"] = EAVES
```

and the box inside the silo:

From `examples/occluders/make-assets.py`:

```python
    core = {"Occluder": 1, "OccluderOnly": 1, "DrawDistance": 60}
    add("Silo.Core", box((-7.5, -SUNK, -7.5), (7.5, 23.5, 7.5)), 4, (130.0, 0.0, 0.0), core)
```

### The same from code

`Occluder::from_mesh()` is `Occluder` = on, `.margin(2.0)` is `OccluderMargin` = 2 and
`.only()` is `OccluderOnly`. The engine's own reading of the three is that, word for word:

From `crates/bevy_ps2/src/occluders.rs`:

```rust
        let occluder =
            Occluder::from_mesh().margin(all.number("OccluderMargin").unwrap_or(0.0).max(0.0));
        Some(if all.on("OccluderOnly") {
            occluder.only()
        } else {
            occluder
        })
```

### What the converter and the loader do

`properties_of` in `tools/gltf2scene.py` writes the three into the scene file as they
are. When the object is spawned, `Occluder::from_property` in
`crates/bevy_ps2/src/occluders.rs` makes the component. The box is measured from the mesh
in the first frame the engine sees it, and used from the next.

### Try changing

Edits of `examples/occluders/make-assets.py`; run `python3
examples/occluders/make-assets.py` after each, then `./x pc occluders --test`. A check
that fails is the example noticing the change. Unchanged, all 22 pass.

| Change | What happens | What the run prints |
|---|---|---|
| `extras["OccluderMargin"] = EAVES` to `= 0` | The block with eaves has the roof's box from top to bottom: 2 m of air on every side of its walls. The two crates that stand beside its wall under the roof, in plain sight, are gone | `the picture differs at: ["PAST THE EAVES", "A BLOCK THE GAME HID"]`. 20 pass, 2 fail |
| `= 1` | Half of the air is left, and that is still too much: the same two places differ. A margin must take off all that sticks out | The same two places. 20 pass, 2 fail |
| The arch an occluder: `add("Arch", arch, 3, (100.0, 0.0, 0.0), {"Occluder": 1})` | **The mistake with a hole.** The box of the arch is a wall across the street, and the crates and the beacon seen through it are gone | `the picture differs at: ["ACROSS A CORNER", "THROUGH THE ARCH", "WITH A DRAW DISTANCE"]`. 19 pass, 3 fail. Note what does *not* fail: "nothing left out could be seen" on the walk. That check draws lines through the boxes, so it believes them as the engine does. Only the picture tells |
| `Silo.Core` without its `DrawDistance`: `core = {"Occluder": 1, "OccluderOnly": 1}` | The silo leaves at 60 m and its box does not: from 86 m there is no silo, and the beacon behind where it stood is missing too | `the picture differs at: ["WITH A DRAW DISTANCE"]`. 20 pass, 2 fail |

### Common mistakes

- **On something with a hole** (an arch, a fence): what is behind the hole disappears.
  Nothing warns you.
- **On an object with eaves or balconies, without a margin**: what stands under the eaves
  disappears.
- **`OccluderMargin` alone**: it does nothing without an `Occluder` that is on.
- **The property does nothing**: the game did not register `Occluder`, or has no
  `Occlusion`.

### Used in

Every example in which `"Occluder"`, `"OccluderMargin"` or `"OccluderOnly"` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`occluders`](#the-occluders-example) | `"Occluder"` at `examples/occluders/make-assets.py` line 194; `"OccluderMargin"` at line 201; `"OccluderOnly"` at line 214 | The blocks, one with a margin for its eaves, and an unseen core |

### Limits and messages

- Not for an object the converter cuts into pieces (`DrawCell`) or one with levels of
  detail: the box is measured once, from the mesh of the object's own entity.
- Nothing is printed about them. Console status: run on a real PlayStation 2.

## The `occluders` example

### What it shows

A street between two rows of six tall blocks, 588 crates in the yards behind them, and one
camera that walks along it. What stands wholly behind a block is not drawn, and the words
on the screen count it. ✕ switches it off and on: the picture does not change, the
numbers do.

![The street: 29 of the 413 meshes in view are drawn, the rest is behind the blocks](images/examples/occluders.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc occluders --run` |
| In a browser | `./x web occluders --run` |
| On a console | `./x ps2 occluders --release --run` |
| Its checks | `./x pc occluders --test`, `./x web occluders --test`, `./x ps2 occluders --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick | W A S D | Walk |
| Right stick | Mouse | Look |
| ✕ | Space | Occlusion off and on |
| △ | F | Up above the street and down again |
| □ | C | The occluders' boxes as lines, with a line from everything left out to the box that hides it |
| R1 held | E | Run |

### Its assets

Two files, both written by `make-assets.py`: the level `LVL_Street.glb` (the ground, the
twelve blocks, the arch, the silo and the box inside it, with their
[properties](#the-occluder-occludermargin-and-occluderonly-properties)) and `CH_Reed.glb`, a reed of
two boxes on two bones that sways. The crates, bollards and beacons are made in code.

### A tour of the source

**The program** registers two properties and inserts one resource; that is all the game
does for occlusion ([switch it on](#switch-it-on)). Its systems:

From `examples/occluders/src/lib.rs`:

```rust
        app.add_systems(Update, (script, control, slide, sway, hud).chain())
        .add_systems(First, (note, checks).chain());
```

**`setup`** spawns the level, the crates in the yards, and what is there to be tested: two
crates that slide, two beacons that are always drawn, ninety bollards from one entity and
two reeds. The bollards show that copies are left out one by one:

From `examples/occluders/src/lib.rs`:

```rust
    let bollard = meshes.add(Mesh::cuboid(Vec3::new(0.3, 1.0, 0.3)));
    let mut bollards = Instances::new(Mesh3d::new(bollard, Color(235, 235, 235)), 90);
    for n in 0..90 {
        bollards.push(Transform::from_xyz(-89.0 + n as f32 * 2.0, 0.5, 32.5));
    }
    commands.spawn(bollards);
```

**`control`** is the player's camera. Switching occlusion off is taking the resource away:

From `examples/occluders/src/lib.rs`:

```rust
    if pad.just_pressed(GamepadButton::South) {
        if occlusion.is_some() {
            commands.remove_resource::<Occlusion>();
        } else {
            commands.insert_resource(settings());
        }
    }
```

**`slide`** and **`sway`** move the crates and the reeds in every frame, drawn or not.

**`script`** plays the run in place of a player, and **`note`** writes down what each frame
drew. The run has three parts. `./x pc occluders --test` lets it walk by itself and prints this:

```text
the same view with occlusion on and off (meshes drawn, triangles):
  place                   occluders  tested  left out   meshes on/off   triangles on/off
  ALONG THE STREET                7     533   439+72        29    540        589     6745
  INTO AN ALLEY                   7     177   138+33        15    186        376     2440
  FACING A BLOCK                  8     152   118+29        13    160        370     2146
  ACROSS A CORNER                 6     111    75+22        21    118        485     1649
  PAST THE EAVES                  5     147    91+22        43    156        735     2103
  THROUGH THE ARCH                4      13     5+0         11     16        365      425
  NOSE TO A WALL                  3     117     0+0        122    122       1699     1699
  FROM ABOVE                      0       0     0+0        727    727       8980     8980
  A BLOCK THE GAME HID            7     152    22+6        130    158       1798     2134
  WITH A DRAW DISTANCE            6      11     2+2         12     16        363      411
  FROM A ROOF                     8     441   159+56       230    445       3006     5586
street level, six places: 2920 triangles with occlusion, 15508 without (82 % fewer)
the walk: 315 to 723 triangles a frame; left out at most 436 entities and 86 copies; at most 8 occluders
left out on the walk and looked at from the camera: 106479 things, of which 0 could be seen
```

"Left out" is entities, then copies of the one `Instances` (the bollards). The run has
three parts.

**The walk.** The camera goes 185 m along the street, looking from side to side. In
every frame, everything the engine left out is looked at by the example itself: it
draws a straight line from the camera to the middle and to each corner of the thing's
box, and every line must pass through one of the boxes in use. Over the walk that is
106,479 things, and none could be seen. Two crates slide from yard to yard
across the street: each goes on sliding while it is left out, and when it comes out
from behind a block it is where its rule says. A reed sways behind a block: it is left
out by the ball of its pose, and its animation's time moves on in every frame of that.

**The eleven places.** At each the camera stands for eight frames, four with occlusion
on and four with it off, and the example reads the finished picture back both times.
The two checksums must be equal:

From `examples/occluders/src/lib.rs`:

```rust
t.check(
    "at all eleven places the picture is the same to the pixel with occlusion on and off",
    different.is_empty() && story.shots.iter().all(|[on, _]| on.picture != 0),
);
```

Some of the places are there to go wrong if the engine did:

| Place | What it would catch |
|---|---|
| PAST THE EAVES | A box larger than the body: two crates stand under the roof beside the wall, in sight |
| THROUGH THE ARCH | The arch used as an occluder; and the silo's box, which is smaller than the silo |
| NOSE TO A WALL | The camera 60 cm from a wall with `near` at 1 m: the wall is cut away and the yard shows through the block. The block must not be used: it is not, and 122 meshes are drawn both ways |
| A BLOCK THE GAME HID | The block has the game's own `Hidden`: it is not drawn, so it must hide nothing |
| WITH A DRAW DISTANCE | The game has a `DrawDistance` of 50 m, and the silo, 86 m away, one of its own of 60 m: it is not drawn. A beacon behind it is always drawn (`DrawWithin::ALWAYS`) and shows where the silo was: the silo's box must not hide it, and does not, because it has the silo's distance |
| FROM ABOVE, FROM A ROOF | See above |

**The timed frames.** The first place again, 120 frames with occlusion on and 120 with
it off, for the times under [What it costs](#what-it-costs).

### What it checks

22 checks in its source (`./x pc occluders --test` runs them and prints each with `ok` or
`FAIL`):

- the Blender property made an occluder of each of the twelve blocks, and of nothing else
  but the silo's box
- each box was measured from its mesh: 22 by 20 m, from 2 m under the ground to the roof
- the block with eaves has its margin of 2 m
- the silo's box is an occluder only: its mesh was taken off, the silo's own stays
- on the walk, things behind the blocks were left out in nearly every frame
- nothing left out could be seen: every line to it passes through an occluder
- everything left out carries the marker Occluded
- never more than eight occluders in a frame
- each bollard of the Instances is left out by itself
- a crate goes on sliding while it is left out
- and comes back where its rule puts it
- the reed behind a block is left out by the ball of its pose, and its animation goes on
- at all eleven places the picture is the same to the pixel with occlusion on and off
- with occlusion off nothing is left out and nothing carries the marker
- at street level fewer meshes and fewer triangles are drawn at every place
- over the six street-level places, more than half of the triangles are left out
- the meshes not drawn are exactly those left out
- nose to a wall, the camera cuts into the block: it is not used, and what shows through
  it is drawn
- from 400 m above no block covers a fiftieth of the picture: none is used, no mesh is
  tested, all are drawn
- from a roof the blocks are used and every mesh in view is tested; fewer than half stand
  behind one
- a block the game has hidden hides nothing
- with a draw distance, an occluder out of range hides nothing: the beacon behind the silo
  is drawn

The first four are about the Blender properties; the next eight about the walk (what is
left out is really hidden, is marked, and goes on living); the rest about the eleven
places, the most important being that the two pictures are the same to the pixel.

### Ideas to change

The tables under [Try changing](#try-changing) and [the properties'](#try-changing-1)
have fourteen edits. Four to begin with:

| Change | What happens |
|---|---|
| `Occlusion::new()` in `settings` → `Occlusion::new().max_occluders(1)` | One block hides its own yard and no more: 34 % fewer triangles in place of 82 %. 6 checks fail |
| `.every(8)` added there | Nothing to see, and the same table. All 22 pass |
| `const EYE: f32 = 1.7;` → `40.0` | Above the roofs: 69 % fewer triangles. 4 checks fail |
| The arch made an occluder in `make-assets.py` | What is seen through it is gone. 3 checks fail |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 427 |
| [Animations from Blender](animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 628; `.animation` at line 633 |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 633 |
| [Bones and skins](animation/bones.md#bones-and-skins) | `Skin` at `src/lib.rs` line 744 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/properties.json` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 299 |
| [Your own properties](blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 303 |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 334 |
| [`LVL_<Name>` collections](blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Street.glb` |
| [`CH_<Name>` collections](blender/names.md#ch_name-collections) | the file `assets/characters/CH_Reed.glb` |
| [Debugging tools](debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 319; `DebugDraw` at line 591 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 488 |
| [Display options: PAL, NTSC and 16:9](display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 295 |
| [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 296 |
| [Draw distance: only what is near is drawn](draw-distance.md#draw-distance-only-what-is-near-is-drawn) | `DrawDistance` at `src/lib.rs` line 95; `DrawWithin` at line 304; `OutOfDrawRange` at line 748 |
| [The `DrawDistance`, `DrawRadius` and `DrawCell` properties](draw-distance.md#the-drawdistance-drawradius-and-drawcell-properties) | `"DrawDistance"` at `make-assets.py` line 213 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 526; `GamepadButton` at line 537 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 494 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 361; `Camera3d` at line 339 |
| [Many copies of one mesh](models/billboards-and-copies.md#many-copies-of-one-mesh) | `Instances` at `src/lib.rs` line 405 |
| [Hiding an entity and all under it](models/billboards-and-copies.md#hiding-an-entity-and-all-under-it) | `Hidden` at `src/lib.rs` line 491 |
| [Occluders: not drawing what is hidden](#occluders-not-drawing-what-is-hidden) | `Occlusion` at `src/lib.rs` line 328; `Occluded` at line 588 |
| [The `Occluder`, `OccluderMargin` and `OccluderOnly` properties](#the-occluder-occludermargin-and-occluderonly-properties) | `"Occluder"` at `make-assets.py` line 194; `"OccluderMargin"` at line 201; `"OccluderOnly"` at line 214 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 912 |

- **Engine types:** [`AnimationPlayer`](reference.md#animationplayer),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Clock`](reference.md#clock), [`Color`](reference.md#color),
  [`DebugDraw`](reference.md#debugdraw), [`DebugPlugin`](reference.md#debugplugin),
  [`Display`](reference.md#display), [`DisplaySettings`](reference.md#displaysettings),
  [`DrawDistance`](reference.md#drawdistance), [`DrawWithin`](reference.md#drawwithin),
  [`FrameStats`](reference.md#framestats), [`Hidden`](reference.md#hidden),
  [`Instances`](reference.md#instances), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Occluded`](reference.md#occluded), [`Occluder`](reference.md#occluder),
  [`Occlusion`](reference.md#occlusion), [`OcclusionStats`](reference.md#occlusionstats),
  [`OutOfDrawRange`](reference.md#outofdrawrange),
  [`PropertyApp`](reference.md#propertyapp), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Scenes`](reference.md#scenes), [`Skin`](reference.md#skin),
  [`Text`](reference.md#text). Crates: `ps2-rt`, `ps2-gs`, `bevy_ps2`.

### Console status

Its 22 checks passed on a real PlayStation 2 on 27 December 2026, the picture the same to
the pixel at all eleven places; the times are under [What it costs](#what-it-costs). What
is still to be done there is in
[console-todo/occluders.md](../console-todo/occluders.md).

### Files

- `examples/occluders/src/lib.rs`: the program
- `examples/occluders/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/occluders/assets/`: what the game reads by name; `properties.json`;
  `characters/`: `CH_Reed.glb`; `levels/`: `LVL_Street.glb`

### See also

- [`draw-distance`](draw-distance.md#the-draw-distance-example): leaving things out by
  distance.
- [`city`](city.md#the-city-example): a larger level that would gain little from
  occluders, with the count.
- [The examples' gallery](gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [Draw distance](draw-distance.md) and [the three distances](distances.md): what to use
  in a world where nothing stands in the way.
- [Levels of detail](lod.md): fewer triangles for what is drawn.
- [Debugging](debugging.md): the lines that show the boxes.
- Reference: [`Occlusion`](reference.md#occlusion), [`Occluder`](reference.md#occluder),
  [`Occluded`](reference.md#occluded), [`OcclusionStats`](reference.md#occlusionstats).
