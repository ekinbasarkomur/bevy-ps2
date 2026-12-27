# Ledges, grabbing and climbing

A character that can only walk stops at every wall. This chapter is about what it can
do with a wall instead: put a hand on a low one and **vault** it, take hold of the edge
of a high one and **hang** from it, move along that edge hand over hand, reach for the
next edge above, and pull itself up onto the top.

The engine gives you three pieces for this, and you can use the first without the
others:

- **grab points** (the code calls them *ledges*): the edges of the level that a hand can
  hold. You do not mark them. The build finds them in the level's collision;
- **the vault check**: one question the game asks when the jump button is pressed, "is
  there a grab point in front of me, and what can I do with it?";
- **a climb**: once the character hangs, a small piece of data that moves the hands
  along the edge and pulls the body after them on a spring.

![A figure of boxes hangs by its hands from a shelf on a dark wall](images/examples/climb.png)
*The `climb` example: the hands are on the shelf's edge, the body hangs under them.*

The engine decides nothing about how your game looks or feels here. It tells you where
the edges are and where the body should be. The button, the animation and what happens
after a fall are yours.

**Read first:** [Collision and movement](collision.md) explains a level's collision (the
`COL_` collection, the [`Collision`](reference.md#collision) you ask questions of, rays
and sweeps), and [A character that walks and jumps](characters.md) explains the
[character controller](characters.md#the-character-controller) that walks. This chapter
builds on both: a grab point is found in the level's collision, and climbing starts
where walking stops. Words such as *sweep* and *critically damped spring* are also in the
[glossary](glossary.md#collision-and-physics).

## In this chapter

- [Grab points and vaulting](#grab-points-and-vaulting): what a ledge is, how to ask
  about one, what to do with the answer.
- [The `ledges` example](#the-ledges-example): a character vaults a fence and a block,
  grabs a higher block and pulls itself up. Its level is made in code.
- [The `NoGrab` property](#the-nograb-property) and
  [the `Ledge` property](#the-ledge-property): two tick boxes in Blender that take grab
  points away from an object or give it more.
- [The `grabs` example](#the-grabs-example): a yard from Blender that shows both
  properties side by side.
- [Climbing](climbing/climb.md#climbing): hanging, moving along a ledge, reaching up, pulling up.
- [The `climb` example](climbing/climb.md#the-climb-example): a figure climbs a wall by a shelf.
- [Related chapters](#related-chapters).

## Grab points and vaulting

**Why:** a wall the player can get over makes a level feel twice as large, and the
player expects it to work on *every* wall of the right height, not only on the ones
somebody remembered to mark. So the edges are found by a rule, the same rule everywhere.

### What a ledge is

A **ledge** (a grab point) is an edge a character can take hold of: where a floor that
can be stood on meets a wall below it. The asset converter (`tools/gltf2scene.py`, the
program that turns what Blender exports into the game's files during a build) finds them
in a level's `COL_` collection while it converts it, by this rule:

```text
                  1.8 m of room above the floor,
                  looked for 0.3 m in from the edge
                      |
   floor: faces up    v
   (within 37° of level)
  ────────────────────+   <- the ledge: the edge the floor and the wall share
                      |
                      |   wall: upright (within 20°)
                      |
                      |       at least 0.5 m down to the ground in front
                      +──────────────────────────────── ground
```

- the floor on top faces up (within about 37° of level) and the wall below is
  upright (within about 20°), and they **share the edge**: the same two corners, to the
  millimetre, as the top and a side of one box do;
- the ground in front of the wall is at least 0.5 m below the edge (lower is a step,
  which a character walks up);
- there is 1.8 m of room above the floor, 0.3 m in from the edge (a ledge under a low
  roof is none: there is nowhere to climb to);
- what is left is at least 0.3 m long. The room and the drop are looked at every 0.25 m
  along the edge, so a long edge can keep the part that has room and lose the rest.

The converter writes the ledges at the very end of the converted `COL_` file, square by
square of the ground (4 m squares, so that the game looks only at the squares near a
point). A ledge longer than a square is **cut into pieces** where the squares meet;
that is why the counts below are in "pieces". It prints how many it found. For the yard
of the [`grabs` example](#the-grabs-example):

```text
gltf2scene:   ledges: 16 pieces, 24.0 m in all, in 4x1 squares of 4 m (548 bytes)
```

A file without any prints `ledges: none`. `./x pc <game> --report` lists the count for
each `COL_` file.

### The smallest working code

Read the ledges once when the level has loaded, and keep them in a resource.

From `examples/grabs/src/lib.rs`, lines 169-175:

```rust
// LVL_Grabs and, for its collision, COL_Grabs.
let level = scenes
    .load_level("Grabs", &mut display, &mut meshes)
    .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
scenes.spawn(level, &mut commands);
// The grab points the converter wrote at the end of COL_Grabs: once, here.
let ledges = Ledges::load("Grabs");
```

- `load_level("Grabs", ..)` loads `LVL_Grabs` (what is drawn) and, for its collision,
  `COL_Grabs`. This is the level loading of [Collision and movement](collision.md).
- [`Ledges::load("Grabs")`](reference.md#ledges) takes the **level's name**, not a file
  name. It reads the converted `COL_Grabs` file a second time and keeps only the grab
  points from its end. If the file is missing or holds none, it gives an empty set and
  says nothing: print `ledges.len()` once, as the examples do, to see what you got.
- It reads a file and allocates memory, so call it once, in `Startup` or when a level
  starts. Never every frame.

Then ask. The example wraps the question in a small function.

From `examples/grabs/src/lib.rs`, lines 262-272:

```rust
/// What ✕ would do for a character standing in front of the object at `place`.
fn ask(scenes: &Scenes, yard: &Yard, place: Vec3, shape: Shape) -> Answer {
    let Some(collision) = scenes.collision(yard.level) else {
        return Answer::Nothing;
    };
    match vault_check(collision, &yard.ledges, feet(place, shape), -Vec3::Z, &BODY) {
        Some(LedgeMove::Vault(vault)) => Answer::Vault(vault.onto, vault.height),
        Some(LedgeMove::Grab(grab)) => Answer::Grab(grab.height),
        None => Answer::Nothing,
    }
}
```

Line by line:

- `scenes.collision(yard.level)` is the level's collision. The check needs it to see
  whether there is room to land or to hang.
- [`vault_check`](reference.md#vault_check) takes the collision, the ledges, where the
  character's **feet** are, the way it **faces** (any length; only the direction along
  the ground counts) and a [`Climber`](reference.md#climber): how big the character is
  and how far it reaches.
- It answers with a [`LedgeMove`](reference.md#ledgemove), or `None` when there is
  nothing to do:
  - `LedgeMove::Vault`: the ledge is waist to chest high (0.5 to 1.3 m above the feet
    by default) and there is room to land. `vault.onto` says whether the feet land on
    top of it, or beyond it (a fence);
  - `LedgeMove::Grab`: the ledge is higher, up to 2.3 m above the feet, and there is
    room to hang under it.

`vault_check` is a pure function: it moves nothing. It picks the nearest ledge that the
character faces (within 60°), whose edge is within reach along the ground (the
character's radius plus `reach`: 0.85 m by default), and that it is not already standing
on. The move itself (an arc, hanging, pulling up) is the game's.

### A level made in code

A level that never went through Blender has no converted file to read. It finds its own
ledges once, by the same rule, from its triangles.

From `examples/ledges/src/lib.rs`, lines 217-229:

```rust
let triangles: Vec<[Vec3; 3]> = BLOCKS
    .iter()
    .flat_map(|&(low, high, _)| block(low, high))
    .collect();
let collision = Collision::from_triangles(triangles);
// Once, when the level is built: the grab points, by the converter's rules.
let ledges = Ledges::find(&collision, &LedgeRules::default());
println!(
    "{} ledge pieces, in lookup squares of {} m",
    ledges.len(),
    ledges.cell_size()
);
commands.insert_resource(Level { collision, ledges });
```

`Ledges::find` is slow for a large level and allocates: once, when the level is built.
The triangles of neighbouring faces must have their corners at exactly the same places,
or the floor and the wall do not "share the edge" and nothing is found.
[`LedgeRules`](reference.md#ledgerules) holds the numbers of the rule; change one to
change what counts (see [Try changing](#try-changing)).

### A bigger use: ask when the button is pressed, then move

`examples/ledges` is a whole small character. This is the part of its per-frame system
that asks, and starts a move from the answer.

From `examples/ledges/src/lib.rs`, lines 325-363:

```rust
// What ✕ would do now: asked every frame here only to show it and to let the
// script decide; a game asks only when the button is pressed.
story.offer = match runner.doing {
    Doing::Walking if runner.fall == 0.0 => {
        vault_check(collision, ledges, feet, runner.facing, &BODY)
    }
    _ => None,
};
let (wish, jump, let_go) = controls(stats.frame, &runner, story.offer, &gamepads);
match runner.doing {
    Doing::Walking => {
        if wish != Vec2::ZERO {
            runner.facing = Vec3::new(wish.x, 0.0, wish.y);
        }
        match story.offer {
            Some(LedgeMove::Vault(vault)) if jump => {
                runner.doing = Doing::Vaulting {
                    from: feet,
                    to: vault.over_to,
                    top: vault.top.y,
                    t: 0.0,
                };
                // ...
            }
            Some(LedgeMove::Grab(grab)) if jump => {
                // Turn to the wall and hang.
                runner.facing = -grab.normal;
                runner.doing = Doing::Hanging {
                    at: grab.hang,
                    up_to: grab.up_to,
                    frames: 0,
                };
                feet = grab.hang;
                story.grabs += 1;
            }
```

What runs when:

1. Only while walking with the feet on the ground (`fall == 0.0`) is the question asked
   at all. In the air or in the middle of a move there is no offer.
2. `jump` is "✕ was pressed this frame". A vault stores where it starts (`feet`), where
   it ends ([`Vault::over_to`](reference.md#vault)) and how high the top is, and the
   next frames carry the character along an arc (below).
3. A grab turns the character to face the wall (`-grab.normal`: the normal points out
   of the wall) and puts its feet at [`Grab::hang`](reference.md#grab). It remembers
   `grab.up_to`, the place to stand after pulling up. That is `None` when there is no
   room on top, and then the character can only let go.

The arc of the vault is three lines of the game's own.

From `examples/ledges/src/lib.rs`, lines 376-379:

```rust
let t = (t + STEP / VAULT_TIME).min(1.0);
// Along a straight line, lifted by an arc that clears the top by 0.1 m.
let lift = (top + 0.1 - (from.y + to.y) * 0.5).max(0.0);
feet = from.lerp(to, t) + Vec3::Y * (lift * 4.0 * t * (1.0 - t));
```

What the two answers hold:

| In a `Vault` | What it is |
|---|---|
| `over_to` | Where the feet land: on top (`onto` is true), or on the ground beyond |
| `top` | The point of the ledge vaulted over: put a hand there |
| `height` | How high the ledge is above the feet |
| `normal` | Out of the wall, towards the character (level, length 1) |
| `onto` | True: the feet land on top. False: they land on the far side |

| In a `Grab` | What it is |
|---|---|
| `hands` | Where the hands hold: the point of the ledge |
| `hang` | Where the feet are while hanging: below the hands, a radius out from the wall, and no lower than the feet were |
| `height` | How high the ledge is above the feet that asked |
| `normal` | Out of the wall (level, length 1): the character's back is this way |
| `along` | Along the ledge (length 1) |
| `up_to` | Where the feet stand after climbing up; `None` if there is no room on top |

### The ledges near a point, and drawing them

[`Ledges::near(point, reach)`](reference.md#ledges) gives every ledge with a point
within `reach` metres of `point`, each with its nearest point. The checks of
`examples/ledges` use it to ask "is there a ledge exactly here, and which way does it
face?".

From `examples/ledges/src/lib.rs`, lines 561-566:

```rust
let at = |x: f32, y: f32| {
    ledges
        .near(Vec3::new(x, y, 0.5), 0.05)
        .map(|near| near.normal)
        .collect::<Vec<_>>()
};
```

Each answer is a [`LedgePoint`](reference.md#ledgepoint): `point`, `normal` (out of the
wall), `along`, `height`, `distance` from the point asked about, and `ledge` (the number
of the piece, for `Ledges::get`). `near` looks only at the squares within its reach and
allocates nothing: keep the reach small (an arm, not the level). `Ledges::nearest` gives
only the closest one, and `Ledges::iter` every piece (the
[`grabs` example](#the-grabs-example) draws a bar on each).

To *see* the ledges while you build a level, the [debugging tools](debugging.md) draw
them: a line along each edge, with a short tick out of its wall.

From `examples/ledges/src/lib.rs`, lines 508-515:

```rust
for at in &runners {
    debug.ledges(
        &level.ledges,
        at.translation + Vec3::Y,
        4.0,
        Color(255, 220, 60),
    );
}
```

This needs the `debug` feature of `bevy_ps2` and the `DebugPlugin` (the example's
`Cargo.toml` has a feature `debug`, on by default, that turns both on). The arguments
are the ledges, a centre, a reach in metres and a colour.

### The Blender side

There is nothing to switch on. Every `COL_` collection is searched when it is converted.

1. Model the level's collision in a collection named `COL_<Name>`
   ([Collision and movement](collision.md) has the steps).
2. Make sure a floor and the wall below it are **one mesh**, so that they share their
   edge: a cube, an extruded shape. A floor object that only rests against a separate
   wall object shares no edge with it, and has no ledge there.
3. Build the game and read the line `gltf2scene:   ledges: ...`.
4. Where the rule is wrong for one object, tick a custom property on it:
   [`NoGrab`](#the-nograb-property) takes all its grab points away,
   [`Ledge`](#the-ledge-property) makes the open edges of a plank or a beam count.

To change the rule for a whole file, the converter takes the options `--ledge-top`,
`--ledge-wall`, `--ledge-length`, `--ledge-drop`, `--ledge-headroom` and `--ledge-cell`
(the numbers of the table below).

### Settings and defaults

The rule ([`LedgeRules`](reference.md#ledgerules) for `Ledges::find`; the converter's
options change it for a file):

| Setting | Default | What it is |
|---|---|---|
| `top` (`--ledge-top`) | 0.8 | The floor faces up within about 37° of level |
| `wall` (`--ledge-wall`) | 0.35 | The wall is within about 20° of upright |
| `min_length` (`--ledge-length`) | 0.3 | Metres: a shorter piece is no ledge |
| `min_drop` (`--ledge-drop`) | 0.5 | Metres down to the ground in front: less is a step |
| `headroom` (`--ledge-headroom`) | 1.8 | Metres of room above the floor |
| `cell` (`--ledge-cell`) | 4.0 | Side of a lookup square, metres (larger in a level more than 64 squares wide) |

The character ([`Climber`](reference.md#climber), for `vault_check`):

| Setting | Default | What it is |
|---|---|---|
| `radius`, `height` | 0.35, 1.8 | The character's capsule (a pill shape: a cylinder with round ends), feet to head |
| `reach` | 0.5 | How far in front of its body the hands reach |
| `vault_low`, `vault_high` | 0.5, 1.3 | Ledges this high above the feet are vaulted |
| `grab_high` | 2.3 | Higher ones, up to this, are grabbed |
| `hands_up` | 2.0 | Feet to hands with the arms up: how far below the hands the feet hang |
| `over` | 1.0 | The thickest thing vaulted over (a fence, a low wall) |

### Try changing

Each row is one change to an example, tried as written. Put the example back afterwards
with `git checkout examples/<name>`.

The rows are changes to `examples/ledges/src/lib.rs`, each followed by
`./x pc ledges --test`. As it stands the example prints `52 ledge pieces` and all 11
checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| Make the low block higher than a vault: in `BLOCKS`, `Vec3::new(-0.5, 1.1, 3.0)` becomes `Vec3::new(-0.5, 1.5, 3.0)` | 1.5 m is above `vault_high` (1.3 m), so the same ✕ now **grabs** the block: the character hangs, then pulls itself up. The counts end at 1 vault, 2 grabs | 3 fail: "the low and the high block have a ledge along their top edges" (it looks for the edge at 1.1 m), "it vaulted over the fence and onto the low block", "it grabbed the high block, pulled itself up and stood on top" (it expects one grab) |
| Raise the roof: `Vec3::new(6.5, 2.2, -3.5)` becomes `Vec3::new(6.5, 3.0, -3.5)` and `Vec3::new(9.5, 2.5, 3.5)` becomes `Vec3::new(9.5, 3.3, 3.5)` | `58 ledge pieces`: with 2 m of room above it the last block has ledges now. The character vaults onto it too ("VAULTS 3") and walks on, off the far end | 3 fail: "the block under the roof has none (no room above it); the roof has its own", "it vaulted over the fence and onto the low block" (two vaults onto, not one), "it ended on the ground against the block under the roof, with nothing to do" |
| Ask for less room in the rule: `&LedgeRules::default()` becomes `&LedgeRules { headroom: 1.0, ..LedgeRules::default() }` | `58 ledge pieces`: the block under the roof gets its yellow lines, because 1.2 m of room is now enough for the rule. The character still stops in front of it: `vault_check` finds no room for a 1.8 m body to land. A ledge is an offer, and the check still looks for room | 1 fails: "the block under the roof has none (no room above it); the roof has its own" |
| Shorten the character's reach upwards: in `BODY`, `grab_high: 2.3,` becomes `grab_high: 2.0,` | The 2.1 m block is out of reach. The character vaults the fence and the low block, then walks against the high block for the rest of the time: "WALK", no offer | 3 fail: "it grabbed the high block, pulled itself up and stood on top", "it ended on the ground against the block under the roof, with nothing to do", "facing the high block: a grab, the feet hanging a radius out from the wall" |
| Nothing: read the check that asks with the back to the fence, and from 2 m away | The answer is `None` both times: the character must face the ledge within 60° and be within its radius plus `reach` (decided in `vault_check`, `crates/bevy_ps2/src/grab.rs`) | "facing away from it, or 2 m from it: nothing" passes as it stands |

![The figure stands on the ground in front of a low block under a dark roof; the roof's rim has thin yellow lines](images/climbing/ledges-roof-low.png)
*As it stands, at frame 400: the block under the roof has no ledge, and the character
has stopped against it. "VAULTS 2  GRABS 1".*

![The same row of blocks with the roof much higher; no figure in sight, and the text says VAULTS 3](images/climbing/ledges-roof-raised.png)
*The second row, at the same frame: with the roof raised the block was vaulted onto
("VAULTS 3") and the character has walked on, out of the picture to the right.*

### Common mistakes

- **The build prints `ledges: none`, or fewer than you expect:** the floor and the wall
  are separate objects that only touch. They must share the edge's two corners (one
  mesh). Or the wall is lower than 0.5 m, or something is less than 1.8 m above the top.
- **`Ledges::load` gives nothing, and no error:** it was given a file name
  (`"COL_Yard"`) instead of the level's name (`"Yard"`), or the level has no `COL_`
  collection. Print `ledges.len()`.
- **`vault_check` always says `None`:** the facing direction is zero or points away
  from the wall (more than 60° off); the feet are further than the radius plus `reach`
  from the edge; or the feet position is the character's middle, not its feet, so every
  height is wrong by half a body.
- **It finds the ledge but will not vault a wall:** the wall is thicker than `over`, or
  there is no room for the capsule where the feet would land.
- **A level made in code has no ledges:** the corners of neighbouring triangles differ
  by more than a millimetre. Build boxes from shared corner values, as `block` does in
  `examples/ledges`.
- **A ledge on a moving platform stays where it was:** ledges are found once, in the
  level's own triangles. Ledges on things that move are not there yet.

### Used in

Every example in which `Ledges`, `vault_check`, `Vault`, `Grab`, `Climber` or `LedgeRules`
is found (looked for by `tools/doc-page.py index` in every example's code, asset scripts
and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](climbing/climb.md#the-climb-example) | `Ledges` at `examples/climb/src/lib.rs` line 102; `vault_check` at line 361; `Grab` at line 285; `LedgeRules` at line 213 | Finds the ledges of a wall made in code and asks for a `Grab`, from which the climb starts |
| [`grabs`](#the-grabs-example) | `Ledges` at `examples/grabs/src/lib.rs` line 120; `vault_check` at line 267; `Vault` at line 128; `Grab` at line 130; `Climber` at line 66 | Loads the ledges the converter found in a level from Blender, draws each one, and asks the vault check in front of six objects |
| [`ledges`](#the-ledges-example) | `Ledges` at `examples/ledges/src/lib.rs` line 113; `vault_check` at line 329; `Vault` at line 340; `Grab` at line 353; `Climber` at line 49; `LedgeRules` at line 223 | Finds the ledges of a row of blocks made in code; a character vaults, grabs and pulls itself up |

Two more to try, in the other examples:

- **Try it in `grabs`:** open `examples/grabs/src/lib.rs` and, in `BODY`, change
  `vault_high: 1.3,` to `vault_high: 1.0,`. Run `./x pc grabs --run` and step to the
  first block: the text changes from "X: VAULT ONTO IT, 1.1 M UP" to "X: GRAB IT, 1.1 M
  UP". The same edge, a different move, decided by the character's numbers alone.
  With `--test`, the check "in front of the ordinary block the vault check says: vault
  onto it, 1.1 m up" fails and the other 14 pass. Put it back with
  `git checkout examples/grabs`.
- **Try it in `climb`:** open `examples/climb/src/lib.rs` and change
  `&LedgeRules::default()` to `&LedgeRules { cell: 16.0, ..LedgeRules::default() }`.
  Run `./x pc climb --test`: it prints `14 ledge pieces` instead of 34, because squares
  of 16 m cut the same edges into fewer pieces. The climb looks the same, but the check
  "along the shelf it crossed from one ledge piece to the next" fails: the shelf's
  ledge is now one piece. Put it back with `git checkout examples/climb`.

### What it costs

- Console status: **passed on a console**, in `ledges` and `climb` (27 December 2026).
- A game that never asks pays nothing: the scene loader stops reading before the grab
  points, so they are not in memory, and none of this code is in the program. Only the
  `COL_` files are a little larger on the disc: 0 to 1.9 KB in the examples' levels,
  548 bytes for the 16 pieces of `grabs`.
- `Ledges::near` looks only at the squares within its reach and allocates nothing.
  `vault_check` is a few lookups and capsule tests: cheap enough for every frame the
  jump button is pressed, and not needed in between.
- Measured on a PC only (Apple M-series, release build, not a console): `near` within
  1 m 0.03 µs, `vault_check` 0.06 µs on average over 10,000 points of a level with 128
  pieces. On a console both are expected to stay well under 50 µs; that is not measured.
- Limits: the floor and the wall must share the edge, as in one mesh. A long ledge is
  cut where it crosses from one square into the next. A file holds 65,535 pieces at
  most. **Not yet:** ledges on things that move.

## The `ledges` example

### What it shows

Grab points and vaulting: a character walks along a row of blocks, vaults a fence and a
low block, grabs a high one, hangs and pulls itself up. The ledges found in the level
are drawn as thin yellow lines near the character. Under a low roof the last block has
no ledge, and the character stops against it with nothing to do.

![A yellow box figure stands on a low grey block; a higher block and a block under a dark roof are to its right](images/examples/ledges.png)
*`ledges`: the figure has vaulted the fence (left) and stands on the low block. "VAULTS 2"
counts both.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc ledges --run` |
| In a browser | `./x web ledges --run` |
| On a console | `./x ps2 ledges --release --run` |
| Its checks | `./x pc ledges --test`, `./x web ledges --test`, `./x ps2 ledges --release --test` |

### Controls

| On the controller | On a PC keyboard | What it does |
|---|---|---|
| Left stick or d-pad | W A S D or the arrow keys | Walk. Up is away from the camera |
| ✕ (Cross) | Space | Vault, grab, or pull up, whichever the top line of text offers |
| □ (Square) or ○ (Circle) | C or V | Let go while hanging |

In a window on a PC and in a browser the character is yours from the start, and no
checks run. F1 (or "Play by itself" on the web page) starts the game again with its
script; F1 once more gives it back to you. In a test and on a console the script plays
the first 420 frames: it walks to the right and presses ✕ whenever there is something
to do. Then the checks run, and after that the character is yours.

### Its assets

None: everything is made in code. The level is the constant `BLOCKS`, six boxes; the
character is a box as tall and wide as its capsule.

### A tour of the source

One file, `examples/ledges/src/lib.rs`, in reading order.

**The `App`.** `setup` runs once. Each frame `run` moves the character and `hud` writes
the two lines of text after it (`.chain()` fixes that order). `checks` is in `First`, the
earliest schedule of a frame, so it looks at what the frame before left behind. The debug
lines are added only when the example is built with its `debug` feature.

From `examples/ledges/src/lib.rs`, lines 165-180:

```rust
fn main() {
    println!("ledges");
    let mut app = App::new();
    app.add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, hud).chain())
        .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, draw.after(run));
    }
    app.run();
}
```

**The level.** `BLOCKS` lists the boxes as a low corner, a high corner and a colour. The
comments say what each is for; these three are the ones the story turns on.

From `examples/ledges/src/lib.rs`, lines 78-95:

```rust
// A fence 0.8 m high: vaulted over.
(
    Vec3::new(-6.1, 0.0, -3.0),
    Vec3::new(-5.9, 0.8, 3.0),
    Color(150, 110, 80),
),
// A block 1.1 m high: vaulted onto.
(
    Vec3::new(-2.5, 0.0, -3.0),
    Vec3::new(-0.5, 1.1, 3.0),
    Color(175, 170, 160),
),
// A block 2.1 m high: grabbed, then climbed.
(
    Vec3::new(2.0, 0.0, -3.0),
    Vec3::new(4.0, 2.1, 3.0),
    Color(160, 150, 175),
),
```

`setup` spawns a drawn box for each, then turns the same boxes into triangles (`block`),
a `Collision` and the `Ledges`: the code quoted under
[A level made in code](#a-level-made-in-code). It keeps both in the resource `Level`.

**The character's own state.** The engine has no "vaulting" state. The game keeps one:
`Doing` is `Walking`, `Vaulting`, `Hanging` or `PullingUp`, in the component `Runner`.

**`controls`: the script or the pad.** One function gives the walk direction, "✕ was
pressed" and "let go", from the script during the checks and from the controller
otherwise. The script is four lines: always to the right, and ✕ when there is an offer
or after hanging for a moment.

From `examples/ledges/src/lib.rs`, lines 288-297:

```rust
if frame <= CHECK_FRAME && bevy_ps2::self_play() {
    // The script: always to the right; ✕ whenever there is something to do, and
    // after hanging a moment.
    let jump = match runner.doing {
        Doing::Walking => offer.is_some(),
        Doing::Hanging { frames, .. } => frames >= HANG_FRAMES,
        _ => false,
    };
    return (Vec2::X, jump, false);
}
```

**`run`: one frame of the character.** It asks `vault_check`, reads the controls and
acts by `Doing`. The walking arm and the start of a vault or a grab are quoted under
[A bigger use](#a-bigger-use-ask-when-the-button-is-pressed-then-move). While hanging, ✕ starts
the pull-up if there is somewhere to stand, and □ or ○ lets go.

From `examples/ledges/src/lib.rs`, lines 391-408:

```rust
feet = hang;
runner.doing = match up_to {
    Some(to) if jump => {
        story.pull_ups += 1;
        Doing::PullingUp {
            from: hang,
            to,
            t: 0.0,
        }
    }
    // Letting go: walking again, and falling if the feet are off the ground.
    _ if let_go => Doing::Walking,
    _ => Doing::Hanging {
        at: hang,
        up_to,
        frames: frames + 1,
    },
};
```

The pull-up here is a simple timed move of the game's own (up for the first 60% of the
time, then in over the edge). The [`Climb`](climbing/climb.md#climbing) of the second half of this
chapter does it properly.

**`walk`: the ground under the feet.** The example does not use the engine's character
controller, to stay small. It sweeps a capsule along the wish and slides along what it
touches, then follows the ground.

From `examples/ledges/src/lib.rs`, lines 441-449:

```rust
let (middle, half) = capsule(feet);
let Some(hit) = collision.sweep_capsule(middle, middle + motion, BODY.radius, half) else {
    feet += motion;
    break;
};
feet += motion.normalize_or_zero() * (hit.distance - 0.002).max(0.0);
let rest = motion * (1.0 - hit.time);
let normal = Vec3::new(hit.normal.x, 0.0, hit.normal.z).normalize_or_zero();
motion = rest - normal * rest.dot(normal).min(0.0);
```

The capsule starts `KNEE` (0.3 m) above the feet, so anything lower is stepped onto
rather than bumped into. A real game uses
[the character controller](characters.md#the-character-controller) here.

**`draw`** (with the `debug` feature) draws the ledges within 4 m of the character, and
in white the one ✕ would use: crosses on the top and the landing place of a vault, a
cross and a short line out of the wall for a grab.

**`checks`** runs once, at frame 420, and then asks single questions whose answers are
known.

From `examples/ledges/src/lib.rs`, lines 599-607:

```rust
let ask = |x: f32, facing: Vec3| {
    vault_check(collision, ledges, Vec3::new(x, 0.0, 0.5), facing, &BODY)
};
t.check(
    "facing the fence from 0.6 m: a vault over it, landing on the far side",
    matches!(ask(-6.7, Vec3::X), Some(LedgeMove::Vault(v))
        if !v.onto && v.over_to.x > -5.9 + BODY.radius && v.over_to.y == 0.0
            && (v.height - 0.8).abs() < 1e-4),
);
```

### What it checks

11 checks (`./x pc ledges --test`); the program prints each with `ok` or `FAIL`:

- the fence has a ledge on each side, facing out of it
- the low and the high block have a ledge along their top edges
- the block under the roof has none (no room above it); the roof has its own
- it vaulted over the fence and onto the low block
- it grabbed the high block, pulled itself up and stood on top
- walking, it never went into the level
- it ended on the ground against the block under the roof, with nothing to do
- facing the fence from 0.6 m: a vault over it, landing on the far side
- facing away from it, or 2 m from it: nothing
- facing the high block: a grab, the feet hanging a radius out from the wall
- something was drawn

What they prove:

- The first three prove **the rule**: `Ledges::find` gives a ledge on both sides of a
  thin wall, each facing out; on the top edges of boxes; and none where there is less
  than 1.8 m of room above.
- The next four prove **the story**: the script, which only presses ✕ when
  `vault_check` offers a move, got over the fence, onto the low block, up the high one
  (its feet stood at 2.1 m) and stopped at the block under the roof. "Never went into
  the level" proves that the places `vault_check` sends the feet to are free.
- The three "facing ..." checks prove **single answers** of `vault_check`: which kind
  of move, where it lands, that facing and distance matter, and where the feet hang.
- "Something was drawn" proves the picture is not empty.

### Ideas to change

The table under [Try changing](#try-changing) has five edits to this example. Four
more, all in `examples/ledges/src/lib.rs`, each tried with `./x pc ledges --test`:

| Change | What happens |
|---|---|
| Lower the fence to a step: `Vec3::new(-5.9, 0.8, 3.0)` becomes `Vec3::new(-5.9, 0.4, 3.0)` | It prints `48 ledge pieces`: 0.4 m is less than the rule's 0.5 m drop, so the fence has no ledge. The character walks against it and stays there: this example's walking steps over nothing higher than 0.3 m. 5 checks fail: "the fence has a ledge on each side ...", "it vaulted over the fence ...", "it grabbed the high block ...", "it ended on the ground against the block under the roof ...", "facing the fence from 0.6 m: a vault over it ..." |
| Let the character vault only thin things: in `BODY`, `over: 1.0,` becomes `over: 0.1,` | The fence is 0.2 m thick, thicker than `over`, so there is no vault over it. The ledges are all still there (52 pieces); the character stops at the fence. 4 checks fail: "it vaulted over the fence ...", "it grabbed the high block ...", "it ended on the ground against the block under the roof ...", "facing the fence from 0.6 m: a vault over it ..." |
| Raise the lowest vault: `vault_low: 0.5,` becomes `vault_low: 0.9,` | The 0.8 m fence is now too low to be a ledge move at all. The same stop at the fence, and the same 4 checks fail |
| Slow the vault: `const VAULT_TIME: f32 = 0.45;` becomes `1.5` | Each vault floats over in slow motion. Everything still happens (2 vaults, 1 grab, 1 pull-up), but at frame 420 the character has not quite reached the last block. 1 check fails: "it ended on the ground against the block under the roof, with nothing to do" |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 265 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 168 |
| [Grab points and vaulting](#grab-points-and-vaulting) | `Ledges` at `src/lib.rs` line 113; `vault_check` at line 329; `Vault` at line 340; `Grab` at line 353; `Climber` at line 49; `LedgeRules` at line 223 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 112; `.collision` at line 323 |
| [Rays](collision.md#rays) | `.ray` at `src/lib.rs` line 524 |
| [Sweeps: things that move](collision/sweeps.md#sweeps-things-that-move) | `.sweep_capsule` at `src/lib.rs` line 442 |
| [The nearest surface, and overlaps](collision/sweeps.md#the-nearest-surface-and-overlaps) | `.overlap_capsule` at `src/lib.rs` line 368 |
| [Debugging tools](debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 176; `DebugDraw` at line 505 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 314 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 286; `GamepadButton` at line 308 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 288 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 213; `Camera3d` at line 253 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 542 |
- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Climber`](reference.md#climber),
  [`Collision`](reference.md#collision), [`Color`](reference.md#color),
  [`DebugDraw`](reference.md#debugdraw), [`DebugPlugin`](reference.md#debugplugin),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`LedgeMove`](reference.md#ledgemove), [`LedgeRules`](reference.md#ledgerules),
  [`Ledges`](reference.md#ledges), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`Text`](reference.md#text). Crates under
  them: `ps2-rt`.

### Console status

Passed on a console on 27 December 2026: 11 of 11 checks.

### Files

`examples/ledges/src/lib.rs` is the whole program; `examples/ledges/Cargo.toml` has the
`debug` feature (on by default) that draws the ledges as lines.

### See also

- [The `grabs` example](#the-grabs-example): the same question asked in a level that
  comes from Blender.
- [The `climb` example](climbing/climb.md#the-climb-example): what to do after the grab.
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

## The `NoGrab` property

### What it does

None of the object's edges are grab points (ledges). For a roof's rim the player should
not reach, or a fence that is too thin to stand on. The object still collides, and it
still blocks the room above other ledges: a `NoGrab` roof over a block keeps that block
without ledges, as any roof does.

### Where to put it in Blender

On a **mesh object of a `COL_` collection**: Object tab → Custom Properties → New, type
Boolean, named `NoGrab`, ticked.

![The Custom Properties panel of an object named Roof, with NoGrab ticked](images/blender/properties-no-grab.png)
*`NoGrab` as a tick box on the object `Roof`, which is in the `COL_` collection.*

Blender also offers the types Integer, Float and String for a custom property. The
converter takes any of them (see the next table), but a tick box is the one that cannot
be misread.

### Value and default

| | |
|---|---|
| Value | On: ticked, any number but 0, or any text but `off`, `no`, `false` and `0` |
| Default | Off: the converter finds the object's ledges by its usual rule |

It is a [switch](blender-properties.md#switches-on-and-off): unticked, 0, empty text and
the words `off`, `no` and `false` are all the same as an object without the property.

### What it becomes in the game

Nothing of its own: no component, and nothing to register. It is read by the converter
during the build, which leaves the object's edges out of the grab points it writes at
the end of the `COL_` file. The game gets fewer [`Ledges`](reference.md#ledges). See
[Grab points and vaulting](#grab-points-and-vaulting).

### Example

In `examples/grabs/assets/collision/COL_Grabs.glb`, on the object `BlockNoGrab.001` (a
box 2 m across, 1.1 m high):

```text
NoGrab = on
```

That file is written by a script standing in for Blender. The line that sets the
property is the second of these three: the last item of each row is the object's custom
properties.

From `examples/grabs/make-assets.py`, lines 42-44:

```python
("Block", -8.75, "Block", {}),
("BlockNoGrab", -5.25, "Block", {"NoGrab": True}),
("BlockOff", -1.75, "Block", {"NoGrab": False}),
```

In the game the three boxes are the same; only the middle one has no yellow bars, and
the vault check in front of it says "nothing".

### The same from code

There is no component to spawn: the property never reaches the game. A level made in
code has no objects to carry it either; `Ledges::find` takes only triangles and the
rule, so every box gets its ledges.

From `examples/ledges/src/lib.rs`, line 223:

```rust
let ledges = Ledges::find(&collision, &LedgeRules::default());
```

To leave an object's ledges out in code, go through what was found, keep the pieces you
want, and build a new set from them with `Ledges::from_ledges(kept, 4.0)`. No example
does that yet. The nearest real code is the filter by which `grabs` picks the pieces
that lie within one object's outline.

From `examples/grabs/src/lib.rs`, lines 250-260:

```rust
fn of_object(ledges: &Ledges, place: Vec3, shape: Shape) -> impl Iterator<Item = (Vec3, f32)> {
    let reach = shape.size().0 + 0.05;
    ledges
        .iter()
        .filter(move |ledge| {
            [ledge.start, ledge.end]
                .iter()
                .all(|p| (p.x - place.x).abs() <= reach && (p.z - place.z).abs() <= reach)
        })
        .map(|ledge| (Vec3::from(ledge.out), ledge.length()))
}
```

What would differ: the filter would be turned round (keep those *not* in the outline),
the pieces themselves would be kept (`.copied()` instead of the `.map`), and the result
collected and given to `Ledges::from_ledges`.

### What the converter and the loader do

All of it happens **when the game is built**; nothing at load or spawn.

1. Blender's glTF exporter writes the object's custom properties into the object's
   `extras` (the exporter's **Include → Custom Properties** must be on, see
   [BLENDER.md](BLENDER.md)).
2. `tools/gltf2scene.py`, function `convert`: for a file whose name starts with `COL_`,
   it gathers every triangle with the object it came from (`world_triangles`) and asks
   `ledge_mark` for each object. `ledge_mark` answers "never" if `NoGrab` is on;
   otherwise "open edges too" if `Ledge` is on; otherwise "plain". `NoGrab` is asked
   first, so it wins.
3. `find_ledges` skips every floor triangle of a "never" object when it looks for edges.
   The object's triangles are still there for the two up-and-down looks (the room above
   a ledge, the drop below it), which is why it still blocks the room above others.
4. `ledge_block` writes what is left at the end of the converted `COL_` file.
5. In the game, `crates/bevy_ps2/src/scene.rs` loads the file's collision and stops
   before the grab points. They are read only by `Ledges::load` (function `decode` in
   `crates/bevy_ps2/src/grab.rs`), and by then nothing says which object an edge came
   from or which property took one away.

The property is also kept in the converted file as an ordinary custom property of the
object (`properties_of` keeps every one), but a `COL_` file's objects are never spawned,
so no entity carries it.

### Try changing

Each row is a change to `examples/grabs/make-assets.py` (the script that stands in for
Blender), followed by `python3 examples/grabs/make-assets.py` and `./x pc grabs --test`.

| Change | What you see | What the checks report |
|---|---|---|
| Take it away: on `BlockNoGrab`, `{"NoGrab": True}` becomes `{}` | The build prints `ledges: 22 pieces, 32.0 m in all`. The second block gets its four yellow bars, and ✕ in front of it says "vault onto it" | 5 fail: "... the grab points the build printed: 16 pieces", "the same block with NoGrab has none", "nothing else has any ...", "in front of the block with NoGrab, the plain plank and the one with both: nothing", "on screen a yellow bar lies on the front edge ..." |
| Zero or unticked: `{"NoGrab": False}` (this is `BlockOff` as it stands), or `{"NoGrab": 0}` | The block has all four bars: off is the same as not there (`ledge_mark` in `tools/gltf2scene.py`) | All 15 checks pass as it stands; "with NoGrab unticked it has them all, as if the property were not there" is the check for it |
| Text instead of a tick: on `BlockOff`, `{"NoGrab": False}` becomes `{"NoGrab": "no"}` | Nothing changes: the text `no` is off, as `off`, `false` and `0` are | All 15 pass |
| Any other text: `{"NoGrab": "solid"}` | The build prints `ledges: 10 pieces, 16.0 m in all`: any text that does not mean off is on. `BlockOff` loses its bars and ✕ says "nothing to grab" | 5 fail: "... 16 pieces", "with NoGrab unticked it has them all ...", "nothing else has any ...", "in front of the ordinary block the vault check says: vault onto it, 1.1 m up" (it compares the two blocks), "on screen a yellow bar ..." |
| A negative number: `{"NoGrab": -1}` | On, as a tick is: any number but 0 is on | The same as ticked: on `BlockNoGrab` all 15 pass |
| Missing | The usual rule: `Block` has its four bars | "an ordinary block has a grab point along each of its four top edges, facing out" passes |
| On the wrong object: on the copy in `LVL_Grabs` instead of the one in `COL_Grabs` | Nothing changes. `convert` asks `ledge_mark` only for a file whose name starts with `COL_`; in an `LVL_` file the property is kept as an ordinary custom property that nothing reads | With the tick moved off `BlockNoGrab.001`, the same 5 fail as in the first row |
| Together with `Ledge` (this is `PlankBoth` as it stands) | No bars: `NoGrab` wins, because `ledge_mark` asks for it first | "with both properties NoGrab wins: none" passes |

![The same yard: now the second block has yellow bars on its edges too](images/climbing/grabs-nograb-removed.png)
*The first row: with `NoGrab` taken off `BlockNoGrab`, all three blocks have bars and the
top line counts 22 pieces. Compare the picture under
[What it shows](#what-it-shows-1), where the second block is bare.*

### Common mistakes

- **The property is on the object of the `LVL_` collection, and nothing changes:** only
  the copy in the `COL_` collection is looked at for grab points.
- **Unticking it "to be explicit" on many objects:** harmless, but it does nothing: off
  is the same as not there.
- **Text values:** `"no"`, `"off"`, `"false"` and `"0"` typed as text are all **on**.
  Use the tick box.
- **Only one edge should go:** the property is for a whole object. Split the object in
  two and tick it on one part.

### Used in

Every example in which `"NoGrab"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`grabs`](#the-grabs-example) | `"NoGrab"` at `examples/grabs/make-assets.py` line 43 | On `BlockNoGrab` it takes the box's four ledges away; unticked on `BlockOff` it changes nothing; on `PlankBoth` it wins over `Ledge` |

### Limits and messages

- Console status: grab points passed on a console (`ledges`, `climb`); this property has
  not run there: only `grabs` sets it.
- The build prints the count of what is left, and nothing about the property itself:
  `gltf2scene:   ledges: 16 pieces, 24.0 m in all, in 4x1 squares of 4 m (548 bytes)`
  (or `ledges: none`). `./x pc <game> --report` lists it for each `COL_` file.
- It is for a whole object. To keep only some of an object's edges, split the object.
- If an object has both `NoGrab` and [`Ledge`](#the-ledge-property), `NoGrab` wins.
- What decides is the object of the **floor** on top of the edge. A wall object with
  `NoGrab` under another object's floor does not take that floor's edge away.

## The `Ledge` property

### What it does

The open edges of the object's floors are grab points (ledges) too. An open edge is one
with no other face on it: the rim of a plank or a beam modelled as a single face, which
has no wall below it for the usual rule to find.

### Where to put it in Blender

On a **mesh object of a `COL_` collection**: Object tab → Custom Properties → New, type
Boolean, named `Ledge`, ticked.

![The Custom Properties panel of an object named Plank, with Ledge ticked](images/blender/properties-ledge.png)
*`Ledge` as a tick box on the object `Plank`, which is in the `COL_` collection.*

As for [`NoGrab`](#the-nograb-property), Blender's other types (Integer, Float, String)
are taken too, and a tick box is the safe one.

### Value and default

| | |
|---|---|
| Value | On: ticked, any number but 0, or any text but `off`, `no`, `false` and `0` |
| Default | Off: only edges where a floor meets a wall below it are ledges |

It is a [switch](blender-properties.md#switches-on-and-off): unticked, 0, empty text or
`off` is the same as an object without the property.

### What it becomes in the game

Nothing of its own: no component. It is read by the converter during the build, which
adds the object's open edges to the grab points it writes at the end of the `COL_` file.
The game gets more [`Ledges`](reference.md#ledges). See
[Grab points and vaulting](#grab-points-and-vaulting) and [Climbing](climbing/climb.md#climbing).

### Example

In `examples/grabs/assets/collision/COL_Grabs.glb`, on the object `PlankLedge.001` (one
face 2 m by 2 m, 2 m above the ground):

```text
Ledge = on
```

The script that writes the file sets it in the first of these three rows.

From `examples/grabs/make-assets.py`, lines 45-47:

```python
("PlankLedge", 1.75, "Plank", {"Ledge": True}),
("Plank", 5.25, "Plank", {}),
("PlankBoth", 8.75, "Plank", {"Ledge": True, "NoGrab": True}),
```

In the game `PlankLedge` has a yellow bar on each of its four edges and can be grabbed;
`Plank`, the same face without the property, has none; `PlankBoth` has none because
`NoGrab` wins.

### The same from code

There is no component to spawn, and `Ledges::find` (for a level made in code) has no
such switch: it knows only edges with a wall below. In code, give the plank sides (make
it a thin box), as the shelf of `examples/climb` is: 0.1 m thick, so its top meets a
wall below it and the usual rule finds its edge.

From `examples/climb/src/lib.rs`, lines 90-95:

```rust
// The shelf on it, 0.4 m deep.
(
    Vec3::new(3.6, 2.0, -3.0),
    Vec3::new(4.0, 2.1, SHELF_END),
    Color(140, 110, 90),
),
```

Or add edges of your own: a [`Ledge`](reference.md#ledge) is a `start`, an `end` and
the direction `out` of the wall, and `Ledges::from_ledges(list, 4.0)` makes a set from a
list of them. No example does that yet.

### What the converter and the loader do

The same path as [`NoGrab`](#what-the-converter-and-the-loader-do), all **at build
time**:

1. Blender's glTF exporter writes the custom property into the object's `extras`.
2. `tools/gltf2scene.py`, `convert` → `ledge_mark`: the object's triangles are marked
   "open edges too" (unless `NoGrab` is also on).
3. `find_ledges`: an edge of an upward-facing triangle normally needs a wall triangle
   below it on the same edge. For a marked object, an edge used by **one triangle only**
   (an open edge) counts as well. The direction out of the "wall" is away from the face.
4. `room_along` then applies the rest of the rule to it like to any ledge, and
   `ledge_block` writes it.
5. The game reads it with `Ledges::load`; `crates/bevy_ps2/src/scene.rs` never sees it.

### Try changing

Each row is a change to `examples/grabs/make-assets.py`, followed by
`python3 examples/grabs/make-assets.py` and `./x pc grabs --test`.

| Change | What you see | What the checks report |
|---|---|---|
| Take it away: on `PlankLedge`, `{"Ledge": True}` becomes `{}` | The build prints `ledges: 10 pieces, 16.0 m in all, in 3x1 squares of 4 m`. The plank loses its bars; ✕ says "nothing to grab" | 5 fail: "... the grab points the build printed: 16 pieces", "a plank of one face with Ledge has its four open edges as grab points", "nothing else has any ...", "in front of the plank with Ledge it says: grab it, 2 m up", "on screen a yellow bar lies on the front edge ..." |
| Zero or unticked: `{"Ledge": False}` or `{"Ledge": 0}` | The same as taking it away: `ledge_mark` in `tools/gltf2scene.py` asks whether the switch is on | The same 5 fail |
| Text or a negative number: `{"Ledge": "yes"}`, `{"Ledge": -1}` | On, as a tick is: any text but the words for off, and any number but 0 | All 15 pass |
| On a closed box: on `Block`, `{}` becomes `{"Ledge": True}` | Nothing changes: the build still prints `ledges: 16 pieces, 24.0 m in all`. A closed box has no open edges, and its top edges were ledges already | All 15 pass |
| On the ground: `("Ground", 0.0, "Ground", {})` becomes `("Ground", 0.0, "Ground", {"Ledge": True})` | The build prints `ledges: 44 pieces, 108.0 m in all, in 7x5 squares of 4 m (1506 bytes)`: the whole rim of the grass, 84 m of it, is a ledge. There is nothing below the rim, and `room_along` takes "nothing below" for a drop | 2 fail: "... the grab points the build printed: 16 pieces" and "nothing else has any: the ground, one face without Ledge, has no grab points" |
| Hang the planks lower: `PLANK = (2.0, 2.0, 2.0)` becomes `PLANK = (2.0, 0.4, 2.0)` | The build prints `ledges: 10 pieces, 16.0 m in all`: 0.4 m above the ground is less than the 0.5 m drop of the rule, so even with `Ledge` the plank is a step, not a ledge | 6 fail: "... 16 pieces", "a plank of one face with Ledge has its four open edges ...", "nothing else has any ...", "the block with NoGrab and the plain plank still collide ..." (it looks for the plank at 2 m), "in front of the plank with Ledge it says: grab it, 2 m up", "on screen a yellow bar ..." |
| Together with `NoGrab` (this is `PlankBoth` as it stands) | No bars: `NoGrab` wins | "with both properties NoGrab wins: none" passes |

![The same yard with a yellow line all round the edge of the grass](images/climbing/grabs-ground-ledge.png)
*`Ledge` on the ground: every open edge of the object counts, so the rim of the yard
becomes 84 m of grab points and the count goes from 16 pieces to 44.*

### Common mistakes

- **A plank with `Ledge` still has no grab points:** it is lower than 0.5 m above the
  ground, has less than 1.8 m of room above it, or it is too steep (more than about
  37° from level).
- **`Ledge` on a box changes nothing:** a closed box has no open edges. Its top edges
  are ledges already.
- **Edges inside a plank made of several faces are not ledges:** only the rim is open.
  That is what you want.
- **The property is on the `LVL_` object:** only the `COL_` collection is looked at.

### Used in

Every example in which `"Ledge"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`grabs`](#the-grabs-example) | `"Ledge"` at `examples/grabs/make-assets.py` line 45 | On `PlankLedge` it makes the four open edges of a single face into ledges; on `PlankBoth` it loses to `NoGrab` |

### Limits and messages

- Console status: grab points passed on a console (`ledges`, `climb`); this property has
  not run there: only `grabs` sets it.
- The rest of the rule still holds for these edges: the floor faces up, the ground is
  at least 0.5 m below, there is 1.8 m of room above, and the piece is at least 0.3 m
  long.
- The build prints the count, and nothing about the property itself:
  `gltf2scene:   ledges: 16 pieces, 24.0 m in all, in 4x1 squares of 4 m (548 bytes)`
- If an object has both [`NoGrab`](#the-nograb-property) and `Ledge`, `NoGrab` wins.

## The `grabs` example

### What it shows

Grab points by property: a yard as Blender would export it, whose collision objects say
which edges can be grabbed. Six things stand in a row:

```text
 Block        BlockNoGrab   BlockOff      PlankLedge   Plank        PlankBoth
 a box        the same box  the same box  one face,    the same     the same face
 (nothing)    NoGrab = on   NoGrab = off  2 m up       face         Ledge = on,
                                          Ledge = on   (nothing)    NoGrab = on
 4 edges      none          4 edges       4 edges      none         none
```

Every grab point in the level's file is drawn as a yellow bar along its edge, with a
short tick pointing out of the wall. A box figure stands in front of one object at a
time and asks what ✕ would do there. It is green when there is a move and grey when
there is none. The three lines of text are the count of pieces in the file, the object
with its metres of grab points, and the answer.

![Six objects in a row on grass: yellow bars lie on the edges of the first and third block and of the first plank; a green figure stands under that plank](images/climbing/grabs.png)
*`grabs` with the figure at `PlankLedge`: 8 m of grab points, and ✕ would grab it. The
second block and the two planks on the right have no bars.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc grabs --run` |
| In a browser | `./x web grabs --run` |
| On a console | `./x ps2 grabs --release --run` |
| Its checks | `./x pc grabs --test`, `./x web grabs --test`, `./x ps2 grabs --release --test` |

### Controls

| On the controller | On a PC keyboard | What it does |
|---|---|---|
| Left stick, left or right | A or D | The figure steps to the next object (one step for each push) |
| D-pad left or right | Left or right arrow key | The same |

In a window on a PC and in a browser the figure is yours from the start, and no checks
run. F1 (or "Play by itself" on the web page) starts the game again with its script; F1
once more gives it back to you. In a test and on a console the script plays the first
200 frames: the figure stands 30 frames in front of each object, left to right. Then
the checks run, and after that it is yours.

### Its assets

Two files, both written by `examples/grabs/make-assets.py`, a script that stands in for
Blender so that the repository needs no modelling program:

- `assets/levels/LVL_Grabs.glb`: what is drawn. Seven objects (the six and `Ground`),
  no custom properties.
- `assets/collision/COL_Grabs.glb`: what is collided with, and where the converter
  looks for grab points. The same seven objects under the names Blender gives a copy
  (`Block.001` and so on); four of them carry custom properties.

The table at the top of the script is the whole design.

From `examples/grabs/make-assets.py`, lines 35-48:

```python
# A block: metres across, high and deep. The example's BLOCK is the same.
BLOCK = (2.0, 1.1, 2.0)
# A plank: metres across and deep, and how high it hangs. The example's PLANK is the same.
PLANK = (2.0, 2.0, 2.0)

# (name, x of its middle, mesh, the custom properties of its copy in COL_Grabs)
OBJECTS = [
    ("Block", -8.75, "Block", {}),
    ("BlockNoGrab", -5.25, "Block", {"NoGrab": True}),
    ("BlockOff", -1.75, "Block", {"NoGrab": False}),
    ("PlankLedge", 1.75, "Plank", {"Ledge": True}),
    ("Plank", 5.25, "Plank", {}),
    ("PlankBoth", 8.75, "Plank", {"Ledge": True, "NoGrab": True}),
]
```

The properties go into the glTF "extras" of the collision copies only, which is where
Blender's exporter writes custom properties.

From `examples/grabs/make-assets.py`, lines 150-154:

```python
for name, x, mesh, extras in OBJECTS + [("Ground", 0.0, "Ground", {})]:
    node = {"name": name + ".001" if collision else name, "mesh": mesh_number[mesh], "translation": [x, 0.0, 0.0]}
    if collision and extras:
        node["extras"] = extras
    out.append(node)
```

To change the yard: edit the table, run `python3 examples/grabs/make-assets.py`, then
build and run the example. The build converts the two files and prints the new count of
ledges.

### A tour of the source

One file, `examples/grabs/src/lib.rs`. Notice first what is **not** in it: nothing says
which edges are grab points. That is all in the level's file.

**The `App`.** `setup` once; each frame `stand` puts the figure in front of an object
and asks, then `hud` writes the text; `checks` in `First`.

From `examples/grabs/src/lib.rs`, lines 151-161:

```rust
fn main() {
    println!("grabs");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (stand, hud).chain())
        .add_systems(First, checks)
        .run();
}
```

**`setup`: load, then draw a bar on every ledge.** The loading is quoted under
[The smallest working code](#the-smallest-working-code). Then one cube mesh is stretched
along each ledge piece (`Ledges::iter` gives them all), and a smaller one makes the
tick. This is the feature's whole data, made visible: a `start`, an `end` and the
direction `out`.

From `examples/grabs/src/lib.rs`, lines 182-199:

```rust
// A bar along every grab point, and a tick out of its wall. One cube, stretched.
let cube = meshes.add(Mesh::cuboid(Vec3::ONE));
for ledge in ledges.iter() {
    let middle = Vec3::from((ledge.start + ledge.end) * 0.5);
    let (along, out) = (Vec3::from(ledge.along()), Vec3::from(ledge.out));
    commands.spawn((
        Mesh3d::new(cube, MARK),
        Transform::from_translation(middle)
            .with_rotation(Quat::from_rotation_arc(Vec3::X, along))
            .with_scale(Vec3::new(ledge.length(), BAR, BAR)),
    ));
    commands.spawn((
        Mesh3d::new(cube, MARK),
        Transform::from_translation(middle + out * 0.2)
            .with_rotation(Quat::from_rotation_arc(Vec3::X, out))
            .with_scale(Vec3::new(0.4, BAR * 0.5, BAR * 0.5)),
    ));
}
```

**Where things are.** The program knows the objects only by name (`OBJECTS`) and reads
each one's place from the entity the level spawned, so moving an object in the asset
script needs no change here.

From `examples/grabs/src/lib.rs`, lines 234-246:

```rust
/// Where the object called `name` is in the level.
fn place(objects: &Query<(&Name, &GlobalTransform)>, name: &str) -> Option<Vec3> {
    objects
        .iter()
        .find(|(n, _)| n.as_str() == name)
        .map(|(_, at)| at.translation())
}

/// Where the figure's feet are in front of an object at `place`: on the ground, on the
/// camera's side of it.
fn feet(place: Vec3, shape: Shape) -> Vec3 {
    place + Vec3::Z * (shape.size().0 + STAND)
}
```

`of_object` (quoted under [`NoGrab`: the same from code](#the-same-from-code)) picks the
ledge pieces that lie within one object's outline, to count its metres. `ask` (quoted
under [The smallest working code](#the-smallest-working-code)) is the vault check.

**`stand`: the script or the stick, then the question.** The script's whole "play" is
one line: the frame number chooses the object. The stick steps once for each push
(`story.pushed` remembers that it was already to the side).

From `examples/grabs/src/lib.rs`, lines 288-300:

```rust
if bevy_ps2::self_play() && stats.frame < CHECK_FRAME {
    story.at = ((stats.frame / STAY) as usize).min(OBJECTS.len() - 1);
} else if let Some(gamepad) = gamepads.iter().next() {
    let side = gamepad.left_stick().x;
    let step =
        |button, way: f32| gamepad.just_pressed(button) || (!story.pushed && side * way > 0.5);
    if step(GamepadButton::DPadRight, 1.0) {
        story.at = (story.at + 1).min(OBJECTS.len() - 1);
    } else if step(GamepadButton::DPadLeft, -1.0) {
        story.at = story.at.saturating_sub(1);
    }
    story.pushed = side.abs() > 0.5;
}
```

It then asks, remembers the answer for the checks, moves the figure and colours it.

From `examples/grabs/src/lib.rs`, lines 305-319:

```rust
let answer = ask(&scenes, &yard, place, shape);
let at = story.at;
story.answers[at] = Some(answer);
for (mut figure, children) in &mut figures {
    figure.translation = feet(place, shape);
    for child in children.iter() {
        if let Ok(mut body) = bodies.get_mut(child) {
            body.color = if answer == Answer::Nothing {
                CANNOT
            } else {
                CAN
            };
        }
    }
}
```

**`checks`** runs once at frame 200. For each object it works out the metres of grab
points and on how many of its four sides a ledge lies along the middle of the edge,
facing out.

From `examples/grabs/src/lib.rs`, lines 388-400:

```rust
let sides = |i: usize| {
    let (half, height) = OBJECTS[i].1.size();
    [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z]
        .iter()
        .filter(|&&side| {
            let middle = places[i] + side * half + Vec3::Y * height;
            let mut near = ledges.near(middle, 0.05).peekable();
            near.peek().is_some() && near.all(|point| (point.normal - side).length() < 1e-4)
        })
        .count()
};
let all_round = |i: usize| sides(i) == 4 && (metres(i) - 8.0).abs() < 1e-3;
let none = |i: usize| sides(i) == 0 && metres(i) == 0.0;
```

It also looks at the picture: it finds where the middle of each object's front edge is
on the screen (`View::world_to_screen`, see [Cameras](camera.md)) and reads that pixel
back. A bar is yellow, in light or in shade.

From `examples/grabs/src/lib.rs`, lines 354-359:

```rust
/// Whether a pixel is the yellow of a bar, in light or in shade: its red and its green
/// are both well above its blue (the yard's own colours are grey, brown and green).
fn yellow(pixel: u32) -> bool {
    let (red, green, blue) = (pixel & 0xFF, pixel >> 8 & 0xFF, pixel >> 16 & 0xFF);
    red >= blue + 80 && green >= blue + 80
}
```

### What it checks

15 checks in its source (`./x pc grabs --test` runs them and prints each with `ok` or
`FAIL`):

- the level's collision file holds the grab points the build printed: 16 pieces
- an ordinary block has a grab point along each of its four top edges, facing out
- the same block with NoGrab has none
- with NoGrab unticked it has them all, as if the property were not there
- a plank of one face with Ledge has its four open edges as grab points
- the same plank without Ledge has none
- with both properties NoGrab wins: none
- nothing else has any: the ground, one face without Ledge, has no grab points
- the block with NoGrab and the plain plank still collide: they can be stood on
- in front of the ordinary block the vault check says: vault onto it, 1.1 m up
- in front of the plank with Ledge it says: grab it, 2 m up
- in front of the block with NoGrab, the plain plank and the one with both: nothing
- the figure got the same answers as it went along the row
- on screen a yellow bar lies on the front edge of each object that has grab points, and
  on no other
- something was drawn

What they prove:

- "16 pieces" proves that **the game reads what the build wrote**: `Ledges::load` found
  the data at the end of the converted file, and the count is the one the converter
  printed.
- The six checks on the objects prove **the rule and the two properties**, each against
  its twin: a box has four ledges; `NoGrab` takes them away; `NoGrab` unticked is as if
  it were not there; a single face has none; `Ledge` gives it four; with both, `NoGrab`
  wins.
- "Nothing else has any" proves that the 24 m are all there is: the ground, a single
  face without `Ledge`, adds nothing.
- "Still collide" proves that **`NoGrab` takes grab points, not collision**: the level's
  collision still has a floor on top of `BlockNoGrab` and on `Plank`.
- The three "in front of ..." checks prove **what a game would be told**: a vault onto
  the 1.1 m blocks, a grab of the 2 m plank, nothing where there are no grab points.
- "The same answers as it went along the row" proves that the figure on screen asked
  the same question from the same places as the checks.
- "On screen a yellow bar ..." proves that **what is drawn matches the data**, pixel by
  pixel at five front edges.
- "Something was drawn" proves the picture is not empty.

### Ideas to change

The two tables of [`NoGrab`](#try-changing-1) and [`Ledge`](#try-changing-2) are the
first things to try here: tick and untick, and watch the bars. Four more, in
`examples/grabs/src/lib.rs` unless the row says otherwise:

| Change | What happens |
|---|---|
| In `make-assets.py`, `PLANK = (2.0, 2.0, 2.0)` becomes `PLANK = (2.0, 2.6, 2.0)`, then run the script | The build still prints 16 pieces and the bars are still drawn, 0.6 m higher. But 2.6 m is above the figure's `grab_high` (2.3 m): in front of `PlankLedge` it is grey, "NOTHING TO GRAB". A grab point is only an offer; the character must reach it. 4 checks fail, the ones that expect the plank at 2 m: "a plank of one face with Ledge ...", "... the plain plank still collide ...", "in front of the plank with Ledge it says: grab it, 2 m up", "on screen a yellow bar ..." |
| `const STAND: f32 = 0.6;` becomes `1.2` | The figure stands twice as far from each object and is grey everywhere: 1.2 m is beyond its radius plus `reach` (0.85 m). The bars do not change. 2 checks fail: "in front of the ordinary block the vault check says: vault onto it, 1.1 m up" and "in front of the plank with Ledge it says: grab it, 2 m up" |
| In `BODY`, `grab_high: 2.3,` becomes `grab_high: 1.9,` | The bars do not change, but the 2 m plank is now above what the figure can grab: in front of `PlankLedge` it is grey, "X: NOTHING TO GRAB". 1 check fails: "in front of the plank with Ledge it says: grab it, 2 m up" |
| `const CHECK_FRAME: u32 = 200;` becomes `100` | The checks run when the script's figure has only reached the fourth object. What is in the file and on screen is the same, so 14 pass; 1 fails: "the figure got the same answers as it went along the row" (it has no answers yet for the last two) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 228 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/collision/COL_Grabs.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 154 |
| [Scenes from Blender](blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 165; `SceneId` at line 119 |
| [`LVL_<Name>` collections](blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Grabs.glb` |
| [`COL_<Name>` collections](blender/names.md#col_name-collections) | the file `assets/collision/COL_Grabs.glb` |
| [World to screen and screen to world](camera/more-cameras.md#world-to-screen-and-screen-to-world) | `.world_to_screen` at `src/lib.rs` line 412; `View` at line 365 |
| [Grab points and vaulting](#grab-points-and-vaulting) | `Ledges` at `src/lib.rs` line 120; `vault_check` at line 267; `Vault` at line 128; `Grab` at line 130; `Climber` at line 66 |
| [The `NoGrab` property](#the-nograb-property) | `"NoGrab"` at `make-assets.py` line 43 |
| [The `Ledge` property](#the-ledge-property) | `"Ledge"` at `make-assets.py` line 45 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `.collision` at `src/lib.rs` line 264 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 278 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 281; `GamepadButton` at line 294 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 288 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 188; `Camera3d` at line 217 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 376 |

- **Engine types:** [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Climber`](reference.md#climber),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`FrameStats`](reference.md#framestats), [`LedgeMove`](reference.md#ledgemove),
  [`Ledges`](reference.md#ledges), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`SceneId`](reference.md#sceneid),
  [`Scenes`](reference.md#scenes), [`Text`](reference.md#text),
  [`View`](reference.md#view). Crates: `ps2-rt`, `ps2-gs`, `bevy_ps2`.

### Console status

Built for the console, not run on one yet. The program uses 2,038 KiB of the console's RAM.

### Files

- `examples/grabs/src/lib.rs`: the program
- `examples/grabs/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/grabs/assets/`: what the game reads by name; `collision/`: `COL_Grabs.glb`;
  `levels/`: `LVL_Grabs.glb`

### See also

- [The `ledges` example](#the-ledges-example): the same vault check with a character
  that really vaults and grabs, in a level made in code.
- [The `climb` example](climbing/climb.md#the-climb-example): climbing from a grab.
- [The examples' gallery](gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [Collision and movement](collision.md): the `COL_` collection, `Collision`, rays and
  sweeps, which grab points and climbing are built on.
- [A character that walks and jumps](characters.md): the character controller that walks, crouches and stops
  at edges; climbing takes over from it and hands back to it.
- [Feet on the ground, hands on points](ik.md): `HandIk`, which puts a figure's hands where
  the climb holds the ledge.
- [Debugging a running game](debugging.md): `DebugDraw::ledges` and the other lines drawn over the
  picture.
- [Properties in Blender, components in the game](blender-properties.md):
  every custom property in one table.
- [Input](input.md): the controller's buttons and the fixed keys of the PC.
- [Reference](reference.md#ledges): `Ledges`, `vault_check`, `Climber`, `Climb` and the
  rest, field by field.
