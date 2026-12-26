# Ledges, grabbing and climbing

Points a character can take hold of, vaulting over a low wall, and climbing with the
body on a spring. This chapter has the guide, the Blender properties that switch
grabbing off or mark a ledge, and the examples.

## Grab points and vaulting

A **ledge** (a grab point) is an edge a character can take hold of: where a floor that
can be stood on meets a wall below it. The asset converter finds them in a level's
`COL_` collection while it converts it, by this rule:

- the floor on top faces up (within about 37° of level) and the wall below is
  upright (within about 20°), and they share the edge;
- the ground in front of the wall is at least 0.5 m below the edge (lower is a step,
  which a character walks up);
- there is 1.8 m of room above the floor, 0.3 m in from the edge (a ledge under a low
  roof is none: there is nowhere to climb to);
- what is left is at least 0.3 m long.

It writes them at the end of the file, square by square of the ground (4 m squares),
after the collision cell, where the scene loader stops reading, and prints how many it
found:

```text
gltf2scene:   ledges: 128 pieces, 200.2 m in all, in 10x13 squares of 4 m (4384 bytes)
```

`./x pc <game> --report` lists the count for each `COL_` file. In Blender, `NoGrab` on
an object of the `COL_` collection keeps its edges from ever being ledges, and `Ledge`
makes the open edges of its floors count too (a plank with no sides of its own); see
[From Blender to the PS2](blender-properties.md#grab-points). The converter's options
`--ledge-top`, `--ledge-wall`, `--ledge-length`, `--ledge-drop`, `--ledge-headroom` and
`--ledge-cell` change the rule (numbers as in [`LedgeRules`](reference.md#ledgerules)).

In the game, read them once when the level has loaded, and ask about them as the
character moves:

```rust
#[derive(Resource)]
struct Grabs(Ledges);

// Once, when the level has loaded: its COL_ file is read again for them (a level made
// in code: Ledges::find(&collision, &LedgeRules::default()), by the same rule).
commands.insert_resource(Grabs(Ledges::load("Island")));

// The ✕ button: vault, grab, or an ordinary jump.
if pad.just_pressed(GamepadButton::South) {
    match vault_check(collision, &grabs.0, feet, facing, &Climber::default()) {
        // Waist to chest high, with room to land: a short arc to vault.over_to (on top,
        // or beyond a fence: vault.onto says which).
        Some(LedgeMove::Vault(vault)) => {}
        // Higher, up to 2.3 m above the feet: hang with the feet at grab.hang, the hands
        // at grab.hands; grab.up_to is where to stand after climbing up, if there is room.
        Some(LedgeMove::Grab(grab)) => {}
        None => {}
    }
}

// While hanging or climbing: the ledges within an arm's reach of the hands.
for near in grabs.0.near(hands, 0.6) { /* near.point, near.normal, near.along */ }
```

`vault_check` takes the nearest ledge the character faces (within 60°) and can reach
(its radius plus half a metre along the ground). A [`Climber`](reference.md#climber)
says how big the character is and what it can reach; the default is 1.8 m tall and
vaults ledges 0.5 to 1.3 m above its feet. It is a pure function: it moves nothing,
and the move itself (an arc, hanging, pulling up) is the game's.

`Ledges::near` looks only at the squares within its reach and allocates nothing. A
game that never asks pays nothing: the scene loader does not read them, so they are
not in memory and none of this code is in the program; only its `COL_` files are a
little larger on the disc (under 2 KB in each example's level). With the `debug` feature,
`DebugDraw::ledges(&ledges, centre, reach, colour)` draws the ledges near a point, each
with a tick out of its wall.

`examples/ledges` walks a character along a row of blocks made in code: it vaults a
fence and a low block, grabs a high one, hangs and pulls itself up, and finds no ledge
on a block under a low roof.

```sh
./x pc ledges --test     # or: ./x web ledges --run
```

**Not yet:** ledges on things that move.

## Climbing: the body on a spring

Once a character hangs from a ledge (a [`Grab`](reference.md#grab) from
`vault_check`), a [`Climb`](reference.md#climb) moves it: along the ledge hand over
hand, up to a ledge above, over the top onto the floor, or off it. The game keeps the
`Climb` in its own component, hands it the controls once a frame, and puts the
character where it says:

```rust
// ✕ pressed while walking, with a ledge to grab in front:
if let Some(LedgeMove::Grab(grab)) = vault_check(collision, &ledges, feet, facing, &rules.body)
    && let Some(climb) = Climb::start(&grab, collision, &ledges, feet, &rules)
{
    player.climb = Some(climb);
}

// Every frame while climbing:
let input = ClimbInput {
    side: stick.x,             // along the ledge: + is the character's right
    up: stick.y,               // with ✕: reach for a ledge above (and to the side)
    jump: pad.just_pressed(GamepadButton::South), // ✕: pull up, or reach
    let_go: pad.just_pressed(GamepadButton::West), // □: let go
};
match climb.update(collision, &ledges, input, &rules, STEP) {
    ClimbState::ClimbedUp => { /* walking again, standing at climb.feet() */ }
    ClimbState::Dropped => { /* falling from climb.feet(), at climb.velocity() */ }
    _ => {} // Hanging, Shuffling, ReachingUp, PullingUp: pick the animation by it
}
transform.translation = climb.feet();
hand_ik.targets = climb.hands().map(Some); // the arms, with HandIk
```

**The body on a spring.** The hands hold a point of the ledge. From it the place the
feet should hang is worked out: `hands_up` below the hands and a radius out from the
wall (pushed further out, up to half a metre, if something sticks out of the wall
below; standing on a floor between, if the ledge is low). The body is pulled there by
a [`Spring`](reference.md#spring), a critically damped one: it gets there as fast as
it can without ever swinging past, and the same however long the frames are (the
spring's exact solution is used, not a step-by-step sum, so a stiff spring or a long
frame cannot make it blow up). So when the hands move, along the ledge or up to the
next one, the body follows smoothly and a little behind. Each move of the body is swept
through the level as a capsule and slides along what it touches. Pulling up is the same
spring in two parts: up beside the wall until the feet are above the edge, then in onto
the floor (`Grab::up_to`).

**Along the ledge.** The converter cuts long ledges into pieces where its 4 m squares
meet; at the end of a piece the hands go on to one that carries on from it (within
`join`, facing the same way, at the same height). At the real end of a ledge, or where
there is no room for the body further on, the hands stop. Each hand holds the ledge
`grip` to its side of the middle, no further than the ledge's end.

**Up to the next ledge.** With the stick up and ✕, the nearest ledge above within
`reach_up` (and to the side within `reach_side`, set back into the wall by up to
`reach_in`) facing the same way, with room to hang from it, is taken: the hands move
to it on their own (faster) spring, the body follows on its spring, and the state is
`ReachingUp` until it has arrived. The stick to one side aims the reach that way. By
the converter's rule a ledge needs 1.8 m of room above it, so two ledges straight above
one another within an arm's reach do not happen; a ledge above is beside the one held,
or set back.

**What it costs.** No allocation. A frame of hanging still is two spring steps and one
capsule sweep; moving along a ledge adds a lookup of ledges and up to seven capsule
tests (room to hang), and reaching up a lookup and a few tests for each ledge near.
On the PC `examples/climb` measured at most 8 µs a frame in a release build; on a
console it is expected to be well under 0.1 ms, not measured. A game without a `Climb`
has none of its code: it is plain data and a method, no system.

`examples/climb` has a figure grab a shelf on a wall, let go, grab it again, move along
it across the cut between two pieces, reach up and across to the top of the wall, and
pull itself up, with its hands held to the ledge by [`HandIk`](reference.md#handik).
Its checks: the body never passes where its spring pulls it (within 1 mm), the hands
are on the ledge while hanging (1 cm), the figure's hands where the climb put them
(3 cm), and it ends standing on top.

```sh
./x pc climb --test     # or: ./x web climb --run
```

**Not yet:** climbing down from a floor onto a ledge below; round corners (the hands
stop where a ledge turns); jumping from ledge to ledge across a gap; freeing one arm to
act. The body hangs straight down from the hold: it does not swing.

## The features of this chapter, one by one

### Grab points and vaulting

#### What it is

A ledge (a grab point) is an edge a character can take hold of: where a floor that can
be stood on meets a wall below it. The asset converter finds them in a level's `COL_`
collection. In the game, `vault_check` says whether the character in front of one can
vault it (waist to chest high) or grab it (higher). The move itself is the game's.

#### Turn it on

Nothing in Blender: the converter writes the ledges into every `COL_` file. In the
game, read them once with [`Ledges::load`](reference.md#ledges) and ask
[`vault_check`](reference.md#vault_check). A game that never asks pays nothing: the
ledges are not read into memory and none of this code is in the program.

#### Smallest example

```rust
// Once, when the level has loaded:
commands.insert_resource(Grabs(Ledges::load("Island")));

// The ✕ button: vault, grab, or an ordinary jump.
if pad.just_pressed(GamepadButton::South) {
    match vault_check(collision, &grabs.0, feet, facing, &Climber::default()) {
        Some(LedgeMove::Vault(vault)) => { /* a short arc to vault.over_to */ }
        Some(LedgeMove::Grab(grab)) => { /* hang: feet at grab.hang, hands at grab.hands */ }
        None => {}
    }
}
```

#### Settings and defaults

The rule ([`LedgeRules`](reference.md#ledgerules); the converter's options change it
for a file) and the character ([`Climber`](reference.md#climber)):

| Setting | Default | What it is |
|---|---|---|
| `top` (`--ledge-top`) | 0.8 | The floor faces up within about 37° of level |
| `wall` (`--ledge-wall`) | 0.35 | The wall is within about 20° of upright |
| `min_length` (`--ledge-length`) | 0.3 | Metres: a shorter piece is no ledge |
| `min_drop` (`--ledge-drop`) | 0.5 | Metres down to the ground in front: less is a step |
| `headroom` (`--ledge-headroom`) | 1.8 | Metres of room above the floor |
| `cell` (`--ledge-cell`) | 4.0 | Side of a lookup square, metres |
| `Climber`: `radius`, `height` | 0.35, 1.8 | The character's capsule |
| `Climber`: `vault_low`, `vault_high` | 0.5, 1.3 | Ledges this high above the feet are vaulted |
| `Climber`: `grab_high` | 2.3 | Higher ones, up to this, are grabbed |

#### Blender properties

- [`COL_<Name>` collections](BLENDER.md#col_name-collections): where the ledges are found.
- [`NoGrab`](#the-nograb-property): none of the object's edges are ledges.
- [`Ledge`](#the-ledge-property): the open edges of its floors count too.

#### Example program

- [`ledges`](#the-ledges-example): a character vaults a fence and a low block, grabs
  a high one and pulls itself up; no ledge on a block under a low roof.
- [`climb`](#the-climb-example): a grab that starts a climb.

#### Used in

Every example in which `Ledges`, `vault_check`, `Vault`, `Grab`, `Climber` or `LedgeRules`
is found (looked for by `tools/doc-page.py index` in every example's code, asset scripts
and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](#the-climb-example) | `Ledges` at `examples/climb/src/lib.rs` line 102; `vault_check` at line 361; `Grab` at line 285; `LedgeRules` at line 213 |  |
| `grabs` | `Ledges` at `examples/grabs/src/lib.rs` line 120; `vault_check` at line 267; `Vault` at line 128; `Grab` at line 130; `Climber` at line 66 |  |
| [`ledges`](#the-ledges-example) | `Ledges` at `examples/ledges/src/lib.rs` line 113; `vault_check` at line 329; `Vault` at line 340; `Grab` at line 353; `Climber` at line 49; `LedgeRules` at line 223 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- `Ledges::near` looks only at the squares within its reach and allocates nothing.
- The floor and the wall must share the edge, as in one mesh.
- A long ledge is cut where it crosses from one square into the next.
- Not yet: ledges on things that move.

#### Guide and reference

- Guide: [Collision: 2d. Grab points and vaulting](#grab-points-and-vaulting),
  [From Blender to the PS2: Grab points](blender-properties.md#grab-points)
- Reference: [`Ledges`](reference.md#ledges), [`vault_check`](reference.md#vault_check),
  [`Vault`](reference.md#vault), [`Grab`](reference.md#grab),
  [`Climber`](reference.md#climber), [`LedgeRules`](reference.md#ledgerules)
- Related features: [Climbing](#climbing), [Hands on points](ik.md#hands-on-points-1),
  [Level collision from Blender](collision.md#level-collision-from-blender)

### Climbing

#### What it is

Once a character hangs from a ledge, a `Climb` moves it: along the ledge hand over
hand, up to a ledge above, over the top onto the floor, or off it. The hands hold a
point of the ledge and the body is pulled after them by a critically damped spring, so
it follows smoothly and never swings past.

#### Turn it on

Start a [`Climb`](reference.md#climb) from the `Grab` that `vault_check` found, keep
it in a component of the game's own, and call `update` once a frame. It is plain data
and a method, no system: a game without a `Climb` has none of its code.

#### Smallest example

```rust
// ✕ pressed while walking, with a ledge to grab in front:
if let Some(LedgeMove::Grab(grab)) = vault_check(collision, &ledges, feet, facing, &rules.body)
    && let Some(climb) = Climb::start(&grab, collision, &ledges, feet, &rules)
{
    player.climb = Some(climb);
}

// Every frame while climbing (input is a ClimbInput: side, up, jump, let_go):
match climb.update(collision, &ledges, input, &rules, STEP) {
    ClimbState::ClimbedUp => { /* walking again, standing at climb.feet() */ }
    ClimbState::Dropped => { /* falling from climb.feet(), at climb.velocity() */ }
    _ => {} // Hanging, Shuffling, ReachingUp, PullingUp: pick the animation by it
}
transform.translation = climb.feet();
```

#### Settings and defaults

[`ClimbRules`](reference.md#climbrules):

| Setting | Default | What it is |
|---|---|---|
| `body` | `Climber::default()` | Size and reach |
| `shuffle_speed` | 0.9 | Metres a second along a ledge |
| `reach_up` | 1.1 | The highest a ledge above may be over the hands |
| `reach_side` | 0.6 | How far to the side it may be |
| `reach_in` | 0.6 | How far set back into the wall it may be |
| `join` | 0.3 | Ledge pieces whose ends are closer are one ledge |
| `grip` | 0.2 | Half the width between the hands |
| `hang`, `hands`, `pull` | settling in 0.45, 0.15, 0.35 s | The springs: body hanging, hands to a new hold, body over the top |

#### Blender properties

None: this is set in code.

#### Example program

- [`climb`](#the-climb-example): a figure grabs a shelf, lets go, grabs it again,
  moves along it, reaches up to the top of the wall and pulls itself up.

#### Used in

Every example in which `Climb`, `ClimbInput`, `ClimbRules`, `ClimbState` or `Spring` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](#the-climb-example) | `Climb` at `examples/climb/src/lib.rs` line 114; `ClimbInput` at line 279; `ClimbRules` at line 103; `ClimbState` at line 296 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. On a PC the example
  measured at most 8 µs a frame in a release build.
- No allocation. A frame of hanging still is two spring steps and one capsule sweep.
- Not yet: climbing down from a floor onto a ledge below; round corners; jumping from
  ledge to ledge across a gap; freeing one arm to act.
- The body hangs straight down from the hold: it does not swing.
- The engine has no climbing animation: pick one by `ClimbState`, and hold the hands
  to the ledge with `HandIk`.

#### Guide and reference

- Guide: [Collision: 2e. Climbing: the body on a spring](#climbing-the-body-on-a-spring)
- Reference: [`Climb`](reference.md#climb), [`ClimbInput`](reference.md#climbinput),
  [`ClimbRules`](reference.md#climbrules), [`ClimbState`](reference.md#climbstate),
  [`Spring`](reference.md#spring)
- Related features: [Grab points and vaulting](#grab-points-and-vaulting-1),
  [Hands on points](ik.md#hands-on-points-1), [Sweeps: things that move](collision.md#sweeps-things-that-move)

## The Blender properties and names of this chapter

### The `NoGrab` property

#### What it does

None of the object's edges are grab points (ledges). For a roof's rim the player should
not reach, or a fence that is too thin to stand on. The object still collides, and it
still blocks the room above other ledges.

#### Where to put it in Blender

On a **mesh object of a `COL_` collection**: Object tab → Custom Properties → New, type
Boolean. On an object of any other collection it does nothing.

![The Custom Properties panel of an object named Roof, with NoGrab ticked](images/blender/properties-no-grab.png)

#### Value and default

| | |
|---|---|
| Value | On: any value but 0, off or empty text |
| Default | Off: the converter finds the object's ledges by its usual rule. Unlike most properties, `NoGrab` = 0 counts as not there |

#### What it becomes in the game

Nothing of its own: it is read by the converter, which leaves the object's edges out of
the grab points it writes at the end of the `COL_` file. The game gets fewer
[`Ledges`](reference.md#ledges). See
[Grab points and vaulting](#grab-points-and-vaulting-1) and
[Climbing](#climbing).

#### Example

In Blender, on the object `Roof` of `COL_Yard`:

```text
NoGrab = on
```

In Rust, the grab points that are left:

```rust
commands.insert_resource(Grabs(Ledges::load("Yard")));
```

#### Shown by

No example shows this yet. [`ledges`](#the-ledges-example) and
[`climb`](#the-climb-example) build their levels in code and find their grab points
with `Ledges::find`, where no object can carry a property.

#### Used in

Every example in which `"NoGrab"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| `grabs` | `"NoGrab"` at `examples/grabs/make-assets.py` line 43 |  |

#### Limits and messages

- Console status: grab points are built for the console, not run on one yet.
- The build prints the count of what is left, and nothing about the property itself:
  `gltf2scene:   ledges: 128 pieces, 200.2 m in all, in 10x13 squares of 4 m (4384 bytes)`
  (or `ledges: none`). `./x pc <game> --report` lists it for each `COL_` file.
- It is for a whole object. To keep only some of an object's edges, split the object.
- If an object has both `NoGrab` and [`Ledge`](#the-ledge-property), `NoGrab` wins.
- The guides: [Grab points](blender-properties.md#grab-points) and
  [Grab points and vaulting](#grab-points-and-vaulting).

### The `Ledge` property

#### What it does

The open edges of the object's floors are grab points (ledges) too. An open edge is one
with no other face on it: the rim of a plank or a beam modelled as a single face, which
has no wall below it for the usual rule to find.

#### Where to put it in Blender

On a **mesh object of a `COL_` collection**: Object tab → Custom Properties → New, type
Boolean. On an object of any other collection it does nothing.

![The Custom Properties panel of an object named Plank, with Ledge ticked](images/blender/properties-ledge.png)

#### Value and default

| | |
|---|---|
| Value | On: any value but 0, off or empty text |
| Default | Off: only edges where a floor meets a wall below it are ledges. Unlike most properties, `Ledge` = 0 counts as not there |

#### What it becomes in the game

Nothing of its own: it is read by the converter, which adds the object's open edges to
the grab points it writes at the end of the `COL_` file. The game gets more
[`Ledges`](reference.md#ledges). See
[Grab points and vaulting](#grab-points-and-vaulting-1) and
[Climbing](#climbing).

#### Example

In Blender, on the object `Plank` of `COL_Yard`:

```text
Ledge = on
```

In Rust, asking about them as the character moves:

```rust
for near in grabs.0.near(hands, 0.6) { /* near.point, near.normal, near.along */ }
```

#### Shown by

No example shows this yet. [`ledges`](#the-ledges-example) and
[`climb`](#the-climb-example) build their levels in code and find their grab points
with `Ledges::find`, where no object can carry a property.

#### Used in

Every example in which `"Ledge"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| `grabs` | `"Ledge"` at `examples/grabs/make-assets.py` line 45 |  |

#### Limits and messages

- Console status: grab points are built for the console, not run on one yet.
- The rest of the rule still holds for these edges: the floor faces up, the ground is
  at least 0.5 m below, there is 1.8 m of room above, and the piece is at least 0.3 m
  long.
- The build prints the count, and nothing about the property itself:
  `gltf2scene:   ledges: 128 pieces, 200.2 m in all, in 10x13 squares of 4 m (4384 bytes)`
- If an object has both [`NoGrab`](#the-nograb-property) and `Ledge`, `NoGrab` wins.
- The guides: [Grab points](blender-properties.md#grab-points) and
  [Grab points and vaulting](#grab-points-and-vaulting).

## The examples of this chapter

### The `ledges` example

#### What it shows

Grab points and vaulting: a character walks along a row of blocks, vaults a fence and a
low block, grabs a high one, hangs and pulls itself up. The ledges found in the level are
drawn.

#### Picture

![The example ledges on screen](images/examples/ledges.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc ledges --run` |
| In a browser | `./x web ledges --run` |
| On a console | `./x ps2 ledges --release --run` |
| Its checks | `./x pc ledges --test`, `./x web ledges --test`, `./x ps2 ledges --release --test` |

#### Controls

Left stick or d-pad: walk. Cross: vault, grab, pull up. Square or Circle: let go. In a
test and on a console a script plays the first seconds.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 265 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 168 |
| [Grab points and vaulting](#grab-points-and-vaulting-1) | `Ledges` at `src/lib.rs` line 113; `vault_check` at line 329; `Vault` at line 340; `Grab` at line 353; `Climber` at line 49; `LedgeRules` at line 223 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 112; `.ground` at line 452 |
| [Rays](collision.md#rays) | `.ray` at `src/lib.rs` line 524 |
| [Sweeps: things that move](collision.md#sweeps-things-that-move) | `.sweep_capsule` at `src/lib.rs` line 442 |
| [Debugging tools](debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 176; `DebugDraw` at line 505 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 314 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 286; `GamepadButton` at line 308 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 288 |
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
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/ledges/src/lib.rs`.

#### See also

- Guide: [Grab points and vaulting](#grab-points-and-vaulting)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `climb` example

#### What it shows

Climbing: a figure grabs a shelf, lets go, grabs it again, moves along it hand over hand,
reaches up to the top of the wall and pulls itself up. The body hangs on a spring and the
hands are held to the ledge.

#### Picture

![The example climb on screen](images/examples/climb.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc climb --run` |
| In a browser | `./x web climb --run` |
| On a console | `./x ps2 climb --release --run` |
| Its checks | `./x pc climb --test`, `./x web climb --test`, `./x ps2 climb --release --test` |

#### Controls

Left stick or d-pad: walk; while hanging, move along the ledge. Cross: grab; while
hanging, pull up; with the stick up, reach for the ledge above. Square: let go. In a test
and on a console a script plays the first seconds.

#### What it checks

9 checks (`./x pc climb --test`); the program prints each with `ok` or `FAIL`:

- it grabbed the shelf, let go, landed, and grabbed it again
- along the shelf it crossed from one ledge piece to the next
- it reached up to the top of the wall and pulled itself up
- the body never went past where its spring pulled it (1 mm)
- hanging still, the hands were on the ledge (1 cm)
- and the figure's hands were where the climb put them (3 cm)
- it ended standing on top of the wall
- walking, it never went into the level
- something was drawn

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d.md#text) | `Text` at `src/lib.rs` line 255 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 196; `SceneId` at line 104 |
| [`CH_<Name>` collections](BLENDER.md#ch_name-collections) | the file `assets/characters/CH_Climber.glb` |
| [Animations from Blender](animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 350; `.animation` at line 469 |
| [Animation names: the names of NLA tracks](animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 469 |
| [Bone names](animation.md#bone-names) | `.entity_named` at `src/lib.rs` line 544 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/characters/CH_Climber.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 159 |
| [Grab points and vaulting](#grab-points-and-vaulting-1) | `Ledges` at `src/lib.rs` line 102; `vault_check` at line 361; `Grab` at line 285; `LedgeRules` at line 213 |
| [Climbing](#climbing) | `Climb` at `src/lib.rs` line 114; `ClimbInput` at line 279; `ClimbRules` at line 103; `ClimbState` at line 296 |
| [Level collision from Blender](collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 101; `.ground` at line 504 |
| [Sweeps: things that move](collision.md#sweeps-things-that-move) | `.sweep_capsule` at `src/lib.rs` line 494; `.nearest` at line 460 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 341 |
| [Feet on the ground](ik.md#feet-on-the-ground-1) | `Leg` at `src/lib.rs` line 231 |
| [Hands on points](ik.md#hands-on-points-1) | `HandIk` at `src/lib.rs` line 230; `Leg` at line 231 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 278; `GamepadButton` at line 332 |
| [Recorded input and games that play by themselves](input.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 280 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 203; `Camera3d` at line 245 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 596 |
- **Engine types:** [`AnimationPlayer`](reference.md#animationplayer),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Climb`](reference.md#climb), [`ClimbInput`](reference.md#climbinput),
  [`ClimbRules`](reference.md#climbrules), [`ClimbState`](reference.md#climbstate),
  [`Collision`](reference.md#collision), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`HandIk`](reference.md#handik), [`LedgeMove`](reference.md#ledgemove),
  [`LedgeRules`](reference.md#ledgerules), [`Ledges`](reference.md#ledges),
  [`Leg`](reference.md#leg), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`SceneId`](reference.md#sceneid),
  [`Scenes`](reference.md#scenes), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/climb/assets/`, made by `make-assets.py` (run it again
  to change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/climb/src/lib.rs`; `assets/characters/` holds the figure, made by
`make-assets.py`.

#### See also

- Guide: [Climbing: the body on a spring](#climbing-the-body-on-a-spring)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
