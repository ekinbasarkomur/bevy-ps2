# A guard's state machine, and the `guards` example

Part of [Seeing and sensing](../sight.md). That chapter gives a guard eyes: a
`LineOfSight`, whose answer is in `Seen` and whose changes arrive as `SightChanged`
messages. This page is what the guard *does* with them, and then the whole example.

## A state machine on top of sight

**Why:** a guard that patrols, chases, searches and goes back to its post is easy to
write as a tangle of `if`s about distances, angles and timers, and hard to change
afterwards. Written as a *state machine* it stays small: at any moment the guard is
doing one of a few things, and something makes it change from one to another.

In this engine a state machine for an entity is a component that is an enum, and three
small systems. ([ECS and state machines](../ecs-and-state-machines.md) builds one up
from nothing, step by step; here is one that is finished.)

### The state is a component

From `examples/guards/src/lib.rs`, lines 68-81:

```rust
/// What a guard is doing. A component: each guard has its own, and a query can ask
/// for it like for any other.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Guard {
    /// Walks to and fro between the two ends of its beat.
    #[default]
    Patrol,
    /// Runs to where it sees the player, or last saw it.
    Chase,
    /// Stands and looks round, for [`SEARCH_SECONDS`].
    Search,
    /// Walks back to the start of its beat.
    Return,
}
```

```text
            SightChanged { visible: true }          (from any state)
   ┌────────────────────────────────────────────────────────────┐
   │                                                            ▼
 Patrol ◀──────────── Return ◀──────────── Search ◀────────── Chase
        back at the          the Delay of          SightChanged
        post (0.3 m)         2 s has run out       { visible: false }
```

### One place changes the state

Something comes in (a timer has run out, a place is reached, a message has arrived) and
a new state goes out:

From `examples/guards/src/lib.rs`, lines 99-123:

```rust
fn decide(
    mut sightings: MessageReader<SightChanged>,
    mut guards: Query<(&mut Guard, &Transform, &Beat, Option<&Delay>)>,
) {
    for (mut guard, at, beat, timer) in &mut guards {
        match *guard {
            Guard::Search if timer.is_some_and(Delay::finished) => *guard = Guard::Return,
            Guard::Return if at.translation.distance(beat.ends[0]) < ARRIVED => {
                *guard = Guard::Patrol;
            }
            _ => {}
        }
    }
    // What a guard sees comes last, and so outranks the rest: a guard that catches
    // sight of the player chases, whatever it was doing.
    for sighting in sightings.read() {
        if let Ok((mut guard, ..)) = guards.get_mut(sighting.viewer) {
            *guard = if sighting.visible {
                Guard::Chase
            } else {
                Guard::Search
            };
        }
    }
}
```

- The first loop is the quiet changes: a search that has lasted long enough ends, a
  guard that is back at its post patrols again. `Beat` is the example's component with
  the two ends of a guard's walk. [`Delay`](../time.md#delays) is the engine's
  count-down component; the engine counts it down, `decide` only asks whether it has
  finished.
- The second loop is the sightings. `sighting.viewer` is the guard's entity, so
  `guards.get_mut` finds its state. Because of the memory, `visible: false` arrives
  only once the guard has run to where it last saw the player and waited out its 1.5
  seconds: the moment to start searching.
- Nothing here measures a distance to the player or casts a ray.

### One place does what happens once, on entering a state

`Changed<Guard>` finds only the guards whose state is new since this system last ran:

From `examples/guards/src/lib.rs`, lines 127-147:

```rust
fn enter(
    entered: Query<(Entity, &Guard, &Coat), Changed<Guard>>,
    mut intents: Query<&mut MoveIntent>,
    mut coats: Query<&mut Mesh3d>,
    mut commands: Commands,
) {
    for (entity, &guard, coat) in &entered {
        if let Ok(mut intent) = intents.get_mut(entity) {
            intent.run = guard == Guard::Chase;
        }
        if let Ok(mut mesh) = coats.get_mut(coat.0) {
            mesh.color = guard.color();
        }
        // The engine counts a `Delay` down by itself; `decide` asks it.
        if guard == Guard::Search {
            commands.entity(entity).insert(Delay::new(SEARCH_SECONDS));
        } else {
            commands.entity(entity).remove::<Delay>();
        }
    }
}
```

It runs once for every change: the guard runs only in the chase, its coat takes the
state's colour (blue on patrol, red in the chase, orange while it searches, green on
its way back), and the search gets its timer. A freshly spawned guard counts as changed
too, so `enter` also sets up the first `Patrol`.

### One place does what happens every frame in a state

The guard says where it wants to go, in its
[`MoveIntent`](../characters/intent.md), and the engine walks it there:

From `examples/guards/src/lib.rs`, lines 151-177:

```rust
fn act(
    time: Res<Time>,
    mut guards: Query<(&Guard, &Seen, &mut Beat, &mut Transform, &mut MoveIntent)>,
) {
    for (guard, seen, mut beat, mut at, mut intent) in &mut guards {
        let here = at.translation;
        match guard {
            Guard::Patrol => {
                if intent.head_for(here, beat.ends[beat.next]) < ARRIVED {
                    beat.next = 1 - beat.next;
                }
            }
            // `Seen::point` is where the player is while in sight, and where it was
            // last seen while it is only remembered.
            Guard::Chase => {
                intent.head_for(here, seen.point);
            }
            Guard::Search => {
                intent.stop();
                at.rotate_y(LOOK_ROUND * time.delta_secs());
            }
            Guard::Return => {
                intent.head_for(here, beat.ends[0]);
            }
        }
    }
}
```

`intent.head_for(here, there)` points the intent at a place and gives back how far it
still is. In `Search` the guard stands and turns on the spot (1.5 radians a second), so
its cone sweeps round: if the player is still near, the turn finds it, a new
`SightChanged` arrives and `decide` sends the guard chasing again.

The three run in that order, every frame:

From `examples/guards/src/lib.rs`, lines 398-399:

```rust
                // The state machine.
                (decide, enter, act).chain(),
```

What makes this easy to change later:

- The state is data on the entity. Ten guards are ten components; a save file stores
  the enum; a debugger can print it.
- The inputs are a message and a timer, not a tangle of `if`s about distances and
  angles. To make guards deaf, blind or forgetful you change the numbers of the
  `LineOfSight`; to add a state you add a variant and one arm in each of the three
  systems.
- Nothing calls the engine. The guard *says* what it wants (a `MoveIntent`), and what
  it knows was *told* to it (`Seen`, `SightChanged`, `Delay`).

A guard that reaches the player stops on the spot; what happens then (a fight, a game
over) is the game's to add: one more arm in `decide`.

### Try changing

Each row is one change to `examples/guards/src/lib.rs`, run on a PC
(`./x pc guards --test`). Unchanged, all 21 checks pass and the chaser's states are
Patrol, Chase (frame 117), Search (314), Return (414), Patrol (604).

| Change | What you see | What the checks report |
|---|---|---|
| `SEARCH_SECONDS` 2.0 → 5.0 | It searches until frame 564, and is still on its way back when the run ends | 19 passed, 2 failed: "five states, each entered once: Patrol, Chase, Search, Return, Patrol", "it walked back to its post and patrols again" |
| `Guard::Search` → `Guard::Return` | It turns back the moment it gives up: Patrol, Chase, Return, Patrol | 19 passed, 2 failed: "five states, each entered once: Patrol, Chase, Search, Return, Patrol", "it searched for the two seconds of its Delay, turning round, and saw nothing" |
| The guard: `.speeds(3.0, 3.8, 1.5)` → `.speeds(3.0, 9.0, 1.5)` | It has gone further when it gives up, and is still walking back when the run ends | 18 passed, 3 failed: "the guard chases what it sees: its MoveIntent takes it after the player", "five states, each entered once: Patrol, Chase, Search, Return, Patrol", "it walked back to its post and patrols again" |

### Common mistakes

- **A state's set-up runs every frame**: it is in `act`. What happens once belongs in
  the system with `Changed<Guard>`.
- **Two systems both write the state** and the guard flickers between two states: keep
  every `*guard = ..` in one system.
- **`decide` does not find the timer in the frame the search begins**: the `Delay` was
  inserted with `commands`, so it is there one command flush later. That is why the
  query asks for `Option<&Delay>`, and why a search without a `Delay` yet simply waits.
- **A change is acted on a frame late**: `enter` runs before `decide`. Chain them in
  the order `decide, enter, act`.

## The `guards` example

### What it shows

A state machine made of one component, driven by what the engine's sensors say, and
round it every other component of this chapter. No system of the game casts a ray or
calls `walk`.

- **The player** is white, walked by the engine from its `MoveIntent`.
- **Two guards** with the `Guard` state above. The one near the player is the story:
  it turns at the end of its beat, sees the player, chases, loses it, searches, walks
  back and patrols again. The other never sees anyone and only patrols.
- **The sentry** (the grey tower): a `LineOfSight` that looks all round for anything on
  the intruders' layer. A wall hides the player from it four metres away.
- **Eight cameras** on poles watch the drone and look only every eighth frame: one look
  a frame between them, in turn.
- **The drone** over the player follows on a spring (`SpringFollow`), and a
  `GroundProbe` under it says where its shadow goes.
- **The crate** dropped on the ramp lies along the slope its `GroundProbe` found.
- **The radar** (bottom right) is 2D: a `Follow2d` scrolls it after the player's blip
  once the blip leaves a small box, the dead zone.

![The yard from above: a red guard runs after the white player, the drone's dark square and its shadow near them, a grey wall, poles along the far edge and the radar bottom right](../images/examples/guards.png)
*`guards` at frame 205 of its recording: the top line reads "CHASE: SEES YOU AT 7 M
SENTRY: YOU".*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc guards --run` |
| In a browser | `./x web guards --run` |
| On a console | `./x ps2 guards --release --run` |
| Its checks | `./x pc guards --test`, `./x web guards --test`, `./x ps2 guards --release --test` |

### Controls

| On the controller | On a PC keyboard and mouse | What it does |
|---|---|---|
| Left stick or d-pad | W A S D | Walk |
| R1, held | E | Run |

Stay behind the blue guard's back, or let it see you and outrun it: it sees 8.5 m, runs
slower than you (3.8 m/s) and gives up 1.5 s after it last saw you.

In a window on a PC and on the web page the controller is yours from the start and no
checks run; F1 (or "Play by itself" on the page) makes the cast again and starts the
recording ([Keyboard and mouse](../input.md#keyboard-and-mouse)). In a test and on a
console a recorded controller plays the first 680 frames, then the checks run and the
controller is yours.

### Its assets

None: everything is made in code. The level is three boxes (`BLOCKS`: the ground and
two walls) and a ramp (`ramp()`), each a mesh to see and triangles for the collision.

### A tour of the source

One file, `examples/guards/src/lib.rs`, in reading order. The first 200 lines are the
state machine, set apart by two comment lines; the rest is the level, the cast, the
other sensors and the checks.

**The `App`.**

From `examples/guards/src/lib.rs`, lines 381-409:

```rust
fn main() {
    println!("guards");
    App::new()
        // The frame clock: every run moves by the same steps, so the checks can be tight.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                start_script,
                control,
                // The state machine.
                (decide, enter, act).chain(),
                // What the other sensors' answers are used for.
                (track, settle, shade, radar),
                witness,
                hud,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}
```

Look for what is *not* there: no system looks, probes, follows or walks. Those are the
engine's jobs, and they run after all of `Update`
([The engine's place in the frame](../lifecycle/engine.md)). Everything in `Update`
either writes what someone wants (`control`, the state machine) or reads last frame's
answers (`track`, `settle`, `shade`, `radar`). `Clock::Frame` makes every run move by
the same steps ([Time](../time.md)).

**The level** is made in `setup`. Handed to `Scenes`, it is the one level there is, and
every sensor finds it by itself:

From `examples/guards/src/lib.rs`, lines 485-511:

```rust
    // The level: each box is a mesh to see and twelve triangles that stop feet and
    // eyes alike, the ramp six. Handed to `Scenes`, it is the one level there is, and
    // every `MoveIntent`, `LineOfSight` and `GroundProbe` finds it by itself.
    let mut triangles = Vec::new();
    for (low, high, color) in BLOCKS {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
        // ...
    }
    let (corners, faces) = ramp();
    triangles.extend(faces.iter().map(|face| face.map(|i| corners[i as usize])));
    let mesh = meshes.add(Mesh::new(corners, faces));
    commands.spawn((Mesh3d::new(mesh, Color(180, 170, 190)), Transform::IDENTITY));
    scenes.add_collision(Collision::from_triangles(triangles));
```

**The cast** is made by `stage`, apart from `setup` so that F1 can despawn everything
marked `Staged` and make it again. "Everything here is behaviour by component: read the
bundles and you know what each one does." The bundles are quoted where their feature is
explained: the [guards](../sight.md#the-smallest-working-code), the
[sentry and the player's collider](../sight.md#looking-for-a-kind-of-thing-layers), the
[cameras](../sight.md#many-viewers-taking-turns), the
[crate and the drone](ground.md#the-ground-under-a-thing-groundprobe), the
[radar's camera](following.md#the-same-from-code-1). The player's is the shortest:

From `examples/guards/src/lib.rs`, lines 603-614:

```rust
    let player = commands
        .spawn((
            Staged,
            Player,
            MoveIntent::default(),
            FaceMovement::default(),
            Collider::sphere(0.4)
                .with_offset(Vec3::Y)
                .with_layers(INTRUDER, 0),
            Transform::from_translation(PLAYER_START),
        ))
        .id();
```

**The player's part** is one system that copies the controller into the intent:

From `examples/guards/src/lib.rs`, lines 763-774:

```rust
/// The player's part: the controller, copied into the `MoveIntent`.
fn control(gamepads: Query<&Gamepad>, mut players: Query<&mut MoveIntent, With<Player>>) {
    let (Some(pad), Ok(mut intent)) = (gamepads.iter().next(), players.single_mut()) else {
        return;
    };
    let mut stick = pad.left_stick();
    if stick.length_squared() < 0.04 {
        stick = pad.dpad();
    }
    intent.wish = stick;
    intent.run = pad.pressed(GamepadButton::RightTrigger);
}
```

**The state machine**: `decide`, `enter`, `act`, [above](#a-state-machine-on-top-of-sight).

**What the sensors' answers are used for.** Four small systems, each a reader of a
component the engine wrote. `settle` and `shade` are on
[the ground's page](ground.md). `track` turns each camera's lens to where it last saw
the drone, and only when its `Seen` changed:

From `examples/guards/src/lib.rs`, lines 776-784:

```rust
/// A camera turns its lens to where it last saw the drone.
#[allow(clippy::type_complexity)]
fn track(mut cameras: Query<(&Seen, &mut Transform), (With<Watcher>, Changed<Seen>)>) {
    for (seen, mut at) in &mut cameras {
        if seen.target.is_some() {
            at.look_at(seen.point, Vec3::Y);
        }
    }
}
```

`radar` puts each blip where its entity is (a metre is three pixels, north is up) and
gives a guard's blip the colour of its state.

**The part that plays by itself** is a recorded controller
([Recording](../reference.md#recording)), started in `setup` when the game is told to
play by itself:

From `examples/guards/src/lib.rs`, lines 276-286:

```rust
fn script() -> Recording {
    let run = &[GamepadButton::RightTrigger];
    Recording::new()
        .wait(20) // 0: stands
        .stick(1.0, 0.0, 25) // 20: two metres east, behind the guard's back
        .wait(at::RUN - 45) // 45: waits to be seen
        .state(Vec2::X, Vec2::ZERO, run, at::NORTH - at::RUN) // runs east
        .state(Vec2::Y, Vec2::ZERO, run, at::WEST - at::NORTH) // north
        .state(Vec2::NEG_X, Vec2::ZERO, run, at::HIDDEN - at::WEST) // west, behind the wall
        .wait(CHECK_FRAME - at::HIDDEN) // hides
}
```

The player walks two metres and stands behind the guard's back; the guard walks to the
end of its beat, turns round and sees it (frame 117); the player runs along the south
edge, up the east one and west behind the wall, where it hides from the sentry.

**The checks.** `witness` (last but one in `Update`) writes down what happened: every
`SightChanged`, every change of a `Seen::target` and of a guard's state, the cameras'
looks, the drone's lag. `checks` runs in `First`, looks at four things at their own
frames (60 and 200) and reports everything at frame 680.

### What it checks

21 checks in a run on a PC (`./x pc guards --test`); the program prints each with `ok`
or `FAIL`:

- behind the guard's back, well within its range, the player is not seen
- Follow2d: two metres inside the dead zone have not scrolled the radar
- the sentry, looking for a layer, sees the player's collider in the open
- the guard chases what it sees: its MoveIntent takes it after the player
- every part was checked
- five states, each entered once: Patrol, Chase, Search, Return, Patrol
- the guard turned round at the end of its beat, saw the player, and the message made it Chase
- outrun past its range, it ran on to where it last saw the player for its memory's 1.5 s
- it searched for the two seconds of its Delay, turning round, and saw nothing
- it walked back to its post and patrols again
- the other guard, with the same three systems, never left Patrol
- a wall hides the player from the sentry four metres away
- the sentry told of it twice: seen, then lost
- SightChanged came once for each change of a Seen::target, and at no other time
- eight cameras that look every eighth frame: one look a frame, each in its turn
- GroundProbe found the ramp under the crate: its height there and the slope's normal
- the crate lies on the slope, along it
- the drone's probe has the flat ground 3.5 m under it
- SpringFollow: the drone fell behind the running player, and has settled over it
- Follow2d: past the dead zone the radar scrolled, and the blip is in its box
- something was drawn

What they prove, by group:

- **The cone and the range** (the first, and the fourth): being near is not being seen;
  the cone decides. Once seen, `Seen::point` and a `MoveIntent` are enough to chase.
- **The state machine** (the sixth to the eleventh): the states come in the one order
  the three systems allow, each exactly once; the *message* started the chase (its
  frame is the frame the state changed); the memory lasted 1.5 s to within four frames
  and the guard was chasing through all of it; the `Delay` lasted its 2 s; and the same
  systems left a guard that saw nothing in `Patrol`.
- **Layers and walls** (the third, the twelfth and thirteenth): a viewer that looks for
  a layer finds a collider on it, the level's wall hides it, and the sentry said so
  exactly twice.
- **Messages** (the fourteenth): for all eleven viewers, as many messages as changes of
  `Seen::target`; each camera sent exactly one in the whole run.
- **Turns** (the fifteenth): in 160 frames each camera looked 20 times, and never two
  in one frame.
- **The ground** (the sixteenth to the eighteenth): the probe's height and normal are
  the ramp's to a millimetre, the crate was laid along it, and the drone's probe reads
  its 3.5 m.
- **Following** (the second, the nineteenth and twentieth): the spring let the drone
  fall between 0.5 and 3 m behind and brought it to rest exactly over the player; the
  radar stood still inside the dead zone and scrolled outside it.

The run also prints one line with the numbers behind them: the states with their
frames, every message, the frames remembered (75), each camera's looks, the drone's
greatest lag (1.50 m).

### Ideas to change

The tables under [Try changing](../sight.md#try-changing) (the eyes),
[the ground's](ground.md#try-changing) and [the state machine's](#try-changing) have
the edits to each feature. A few more, in the same file:

| Change | What happens |
|---|---|
| The drone: `.settling(0.8)` → `.settling(0.1)` | The drone is never more than 0.13 m behind the player, instead of 1.5. 1 check fails |
| `RADAR_DEAD_ZONE` 9.0 → 0.0 | The radar scrolls with every step of the player. 1 check fails |
| `GUARD_CONE` 0.9 → 0.3 | The guard sees the player 6 frames later, when it has turned further; the rest goes the same way. All checks pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 499 |
| [A scrolling 2D camera and parallax](../2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax) | `Camera2d` at `src/lib.rs` line 482; `Parallax` at line 527 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 526 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 389 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 478 |
| [Characters moved by intent](../characters/intent.md) | `MoveIntent` at `src/lib.rs` line 129; `FaceMovement` at line 608 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 511 |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 609; `.with_layers` at line 611 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 740 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 385 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 386 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 764; `GamepadButton` at line 277 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 555 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 276; `self_play` at line 554 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 752 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 130; `Camera3d` at line 515 |
| [A viewer that sees: `LineOfSight`](../sight.md#a-viewer-that-sees-lineofsight) | `LineOfSight` at `src/lib.rs` line 637; `SightChanged` at line 100 |
| [The ground under a thing: `GroundProbe`](ground.md#the-ground-under-a-thing-groundprobe) | `GroundProbe` at `src/lib.rs` line 683 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 1007 |
| [Timers, delays and cooldowns](../time.md#timers-delays-and-cooldowns) | `Delay` at `src/lib.rs` line 101 |

- **Engine types:** [`Camera2d`](../reference.md#camera2d), [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor), [`Clock`](../reference.md#clock), [`Collider`](../reference.md#collider), [`Collision`](../reference.md#collision), [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers), [`Delay`](../reference.md#delay), [`Display`](../reference.md#display), [`DisplaySettings`](../reference.md#displaysettings), [`FaceMovement`](../reference.md#facemovement), [`Follow2d`](../reference.md#follow2d), [`FrameStats`](../reference.md#framestats), [`Ground`](../reference.md#ground), [`GroundProbe`](../reference.md#groundprobe), [`LineOfSight`](../reference.md#lineofsight), [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid), [`Meshes`](../reference.md#meshes), [`MoveIntent`](../reference.md#moveintent), [`Parallax`](../reference.md#parallax), [`Port`](../reference.md#port), [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad), [`Recording`](../reference.md#recording), [`Scenes`](../reference.md#scenes), [`Seen`](../reference.md#seen), [`SightChanged`](../reference.md#sightchanged), [`SpringFollow`](../reference.md#springfollow), [`Text`](../reference.md#text). Crates: `ps2-rt`, `bevy_ps2`.

### Console status

Passed on a console on 27 December 2026: 21 of 21 checks.

### Files

`examples/guards/src/lib.rs` is all of it. [The examples' gallery](../gallery.md) runs
it in a web page, with its code beside it. Close to it: [`motor`](../characters/intent.md#the-motor-example)
(characters moved by intent, without eyes) and `bot`, the state machine of
[ECS and state machines](../ecs-and-state-machines.md).

## Related chapters

- [Seeing and sensing](../sight.md): `LineOfSight`, `Seen` and `SightChanged`.
- [The ground under a thing](ground.md): `GroundProbe`.
- [Following, by property](following.md), and [Cameras](../camera.md) for `SpringFollow`
  and `Follow2d` themselves.
- [ECS and state machines](../ecs-and-state-machines.md): components, systems, the two
  kinds of state, messages and timers from the start.
- [Characters moved by intent](../characters/intent.md): `MoveIntent` and `head_for`.
- [Time](../time.md): `Delay`, and the frame clock.
