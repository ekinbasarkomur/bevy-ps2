# A body on a tile map

A hero that walks, falls, lands, jumps up through a plank and climbs a ladder; an enemy
that turns round at the end of its floor; a crate that drops. In a platform game each is a
box moving among tiles, and the engine moves it: you say what the body is and what it
wants. This page is about the three components that do it and their example,
`platformer`.

![examples/platformer: a hero in the air over a pit, an enemy, planks, a ladder and a room seen from above](../images/platformer.jpg)

```sh
./x pc platformer --run        # A and D walk, Space jumps, W and S climb
```

**Passed on a console** on 27 December 2026 (`examples/platformer`, 23 checks), as on a PC and
in a browser. Nobody has played it on a TV, and no time was taken for one body.

## In this chapter

- [A body moved by the engine: `TileBody`](#a-body-moved-by-the-engine-tilebody)
  - [The smallest one: a thing that falls](#the-smallest-one-a-thing-that-falls)
  - [A character: `Move2d`](#a-character-move2d)
  - [Planks and ladders: `TileKinds`](#planks-and-ladders-tilekinds)
  - [What it touches: `TileContact`](#what-it-touches-tilecontact)
  - [An enemy is the same components](#an-enemy-is-the-same-components)
  - [Messages for the moments](#messages-for-the-moments)
  - [Seen from above](#seen-from-above), [Several maps](#several-maps),
    [Without the components](#without-the-components), [Good to know](#good-to-know)
  - [Try changing](#try-changing), [Common mistakes](#common-mistakes)
- [The `platformer` example](#the-platformer-example)

## A body moved by the engine: `TileBody`

[A walk by hand](sheets-and-tiles.md#tile-maps) asks the map "may the hero be here?" and
moves the sprite itself. For a whole platform game that grows into a lot of code: falling,
landing, not passing through a thin floor at speed, platforms you can jump up through,
ladders, a jump that forgives a late press. The engine has all of it:

| Want | Add | To |
|---|---|---|
| A box that falls and is stopped by solid tiles | `TileBody` | the thing |
| ... that walks, jumps and climbs | `Move2d`, written by your system | the same entity |
| Planks to jump up through, ladders | `TileKinds` | the tile map's entity |
| To know what it touches | read `TileContact` | (the engine adds it) |
| A sound when it jumps, lands, bumps | read `TileJumped`, `TileLanded`, `TileBumped` | a system |

### The smallest one: a thing that falls

From `examples/platformer/src/lib.rs`:

```rust
    // Three bodies without a `Move2d`. The crate falls from where it is.
    commands.spawn((
        Cast::Crate,
        TileBody::new(CRATE),
        quad(CRATE, Color(160, 115, 70)),
        at(Vec2::new(216.0, 60.0)),
    ));
```

`CRATE` is half the box's width and height, `Vec2::new(8.0, 8.0)`: a crate of 16 by 16
pixels. `Cast` is the example's own label for its six bodies; `quad` and `at` are its short
forms for a coloured `Quad` and a `Transform`.

That is all a crate needs. It falls (1200 pixels a second each second, at most 900 pixels a
second; both are fields), lands on the first solid tile under it and lies there. The
`Transform` is the box's **centre**, as for a sprite, so a `Quad` or `Sprite` on the
same entity is drawn right where the body is. Only `translation.x` and `.y` are moved;
`.z` stays your layer.

Throw it by writing its `velocity` (pixels a second, y upwards):

In outline (not from an example):

```rust
body.velocity = Vec2::new(120.0, 300.0);   // up and to the right
```

**It does not pass through tiles, however fast.** Each frame the body is moved sideways
first and then up or down, and every cell on its way is looked at, nearest first. A
dart at 30 000 pixels a second (600 pixels in a frame) stops at a wall one tile thick.
Where it is stopped, that part of its velocity is zero afterwards.

Which tiles are solid is what the map already says: `TileMap::with_solid(&[1, 2, 3])`.

### A character: `Move2d`

`Move2d` is what the body wants this frame. Your system writes it, the engine reads it
after `Update` and moves the body. It is the 2D sibling of
[`MoveIntent`](../characters/intent.md).

From `examples/platformer/src/lib.rs`:

```rust
    commands.spawn((
        Cast::Hero,
        Move2d::default().variable(),
        TileBody::new(HERO),
        quad(HERO, Color(245, 205, 60)),
        at(HERO_START),
    ));
```

From `examples/platformer/src/lib.rs`:

```rust
fn control(gamepads: Query<&Gamepad>, mut heroes: Query<(&Cast, &mut Move2d)>) {
    // ...
        // Down and ✕ is a drop through a plank, not a jump.
        let drop = stick.y < -0.5 && pad.pressed(GamepadButton::South);
        intent.wish = stick;
        intent.drop_through = drop;
        intent.jump = pad.just_pressed(GamepadButton::South) && !drop;
        intent.jump_held = pad.pressed(GamepadButton::South);
    }
}
```

That is the whole of the hero's movement code. `jump` is *taken* by the engine: it is
`false` again after the frame, so set it on the frame of the press.

| Field | Usual value | |
|---|---|---|
| `wish` | (0, 0) | The stick: `x` right, `y` up; length 1 is full speed |
| `jump`, `jump_held` | false | The press (taken by the engine), and whether the button is down |
| `drop_through` | false | Fall through the plank it stands on |
| `speed` | 150 | Pixels a second |
| `jump_speed` | 430 | Pixels a second upwards when a jump starts: 77 pixels high with the usual gravity (`jump_height(gravity)` works it out) |
| `coyote` | 0.1 | Seconds after walking off an edge in which a jump is still made |
| `jump_buffer` | 0.1 | Seconds a press is remembered until a jump can be made |
| `variable_jump`, `jump_cut` | false, 0.4 | Let go of the button on the way up and only this part of the speed is kept |
| `climb_speed` | 90 | Pixels a second on a ladder; 0 for a body that does not climb |
| `acceleration` | 0 | Pixels a second each second towards the wished speed; 0 is at once |

**The jump forgives**, three ways, each a number you can change or set to zero:

- **Coyote time.** A player presses jump a moment after running off a ledge and expects
  it to work. For `coyote` seconds after leaving a floor (without having jumped) it does.
- **Buffered.** A player presses jump a moment before landing. The press is remembered
  for `jump_buffer` seconds and the jump is made on landing.
- **Variable height.** With `variable_jump` on, a tap is a hop and a held button a full
  jump. This is the one that needs `jump_held` kept up to date. The jump is cut once,
  when the button is let go; a spring that writes `velocity.y` afterwards is not cut.

In outline (not from an example):

```rust
// A floaty hero: slower fall, long coyote time, and the button decides the height.
commands.spawn((
    Move2d::default().speeds(120.0, 380.0).forgiving(0.15, 0.12).variable(),
    TileBody::new(Vec2::new(10.0, 14.0)).falling(800.0, 600.0),
));
```

### Planks and ladders: `TileKinds`

Put a `TileKinds` on the **map's** entity to say what its tile numbers are, besides
solid or not:

From `examples/platformer/src/lib.rs`:

```rust
    commands.spawn((
        map_of(tiles, TILE, &LEVEL).with_solid(&[GRASS, EARTH, STONE]),
        TileKinds::new()
            .one_way(&[PLANK, LADDER_TOP])
            .ladder(&[LADDER, LADDER_TOP]),
        Transform::from_xyz(CORNER.x, CORNER.y, 1.0),
    ));
```

- **One-way** tiles (planks, clouds) hold up what comes down on them and let through
  what comes from below or from the side. `drop_through` on the `Move2d` lets the body
  fall through the one it stands on: "down and jump" in many games, and in `control` above.

- **Ladder** tiles are climbed with `wish.y`: more than 0.3 up while a ladder is behind
  the body, or down while one is under its feet, takes hold. On a ladder gravity does
  not pull, `wish.y` moves it at `climb_speed`, `wish.x` still moves it sideways, and
  a jump lets go. It lets go by itself at the ladder's ends.

A tile number can be both. **Make the ladder's top tile one-way as well** (`LADDER_TOP`
above): the body then stands at the top, and "down" climbs through it.

### What it touches: `TileContact`

The engine adds a `TileContact` to every body (when the body is spawned) and writes it
after each move.

| Field | True when |
|---|---|
| `floor`, `ceiling`, `left`, `right` | It was stopped on that side this frame. `floor` every frame it stands; a wall while it pushes against it |
| `ledge_left`, `ledge_right` | It stands, and there is no floor under that edge of it |
| `ladder` | A ladder is within reach |
| `climbing` | It holds on to a ladder |

It is marked as changed only when one of these is different, so `Changed<TileContact>`
is the moment something began or ended: the place to switch an animation.

In outline (not from an example):

```rust
fn pictures(mut moved: Query<(&TileContact, &mut SpriteAnimation), Changed<TileContact>>) {
    for (contact, mut animation) in &mut moved {
        if contact.climbing {
            animation.play(6, 7);
        } else if !contact.floor {
            animation.play(3, 3);     // in the air
        } else {
            animation.play(0, 2);
        }
    }
}
```

### An enemy is the same components

Nothing here is special to the player. An enemy has a `Move2d` too, and its own system
writes it. This one walks until a wall or the end of its floor, and turns round:

From `examples/platformer/src/lib.rs`:

```rust
    commands.spawn((
        Cast::Enemy,
        Move2d {
            wish: Vec2::NEG_X,
            speed: 60.0,
            ..Move2d::default()
        },
        TileBody::new(ENEMY),
        quad(ENEMY, Color(220, 70, 60)),
        at(Vec2::new(-200.0, GROUND + ENEMY.y)),
    ));
```

From `examples/platformer/src/lib.rs`:

```rust
        let going_left = intent.wish.x < 0.0;
        let (wall, ledge) = if going_left {
            (contact.left, contact.ledge_left)
        } else {
            (contact.right, contact.ledge_right)
        };
        if wall || ledge {
            intent.wish.x = if going_left { 1.0 } else { -1.0 };
```

Leave the `ledge` test out and it walks off the edge and falls, like the walkers
of many old games. Bodies do not bump into each other: a body meets tiles only. For
"the enemy touched the hero" use a [`Collider`](../collision.md) on each, or compare
their places.

### Messages for the moments

In outline (not from an example):

```rust
use bevy_ps2::{TileBumped, TileJumped, TileLanded, TileSide};

fn sounds(
    mut jumped: MessageReader<TileJumped>,
    mut landed: MessageReader<TileLanded>,
    mut bumped: MessageReader<TileBumped>,
    mut maps: Query<&mut TileMap>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
) {
    for _ in jumped.read() {
        audio.play(sounds.hop);
    }
    for landing in landed.read() {
        if landing.speed > 500.0 {          // pixels a second
            audio.play(sounds.thud);
        }
    }
    // A brick hit from below breaks.
    for bump in bumped.read() {
        if bump.side == TileSide::Ceiling && bump.tile == BRICK {
            if let Ok(mut map) = maps.get_mut(bump.map) {
                map.set_tile(bump.cell.0, bump.cell.1, 0);
            }
        }
    }
}
```

| Message | Sent |
|---|---|
| `TileJumped { entity }` | When a jump is made: on the press, or later if it was buffered |
| `TileLanded { entity, speed }` | When a body with gravity comes down on a floor. Not for standing where it was spawned, not for climbing down to the ground |
| `TileBumped { entity, side, tile, map, cell }` | When it is stopped on a side it was not stopped on the frame before: once, not every frame |

They are written after `Update`, so a system in `Update` reads them the frame after.
The three are made known when the first `TileBody` is spawned. If your reading system
can run before that (the bodies come later, with a level), add them yourself too:
`app.add_message::<TileLanded>()`.

### Seen from above

A body with **no gravity** is a body seen from above: nothing falls, `wish` moves it in
both directions, a stick pushed into a corner is no faster than one pushed straight,
and `jump` does nothing. Walls stop it and it slides along them.

From `examples/platformer/src/lib.rs`:

```rust
    commands.spawn((
        Cast::Bug,
        Move2d {
            wish: Vec2::X,
            speed: 80.0,
            ..Move2d::default()
        },
        TileBody::top_down(BUG).on(room),
        quad(BUG, Color(70, 190, 90)),
        at(Vec2::new(BUG_LOW.x, BUG_HIGH.y)),
    ));
```

A player seen from above has the same `control` as the hero; only `wish` counts.

`floor` in its `TileContact` then means "stopped going down the screen" and `ceiling`
"stopped going up". Without a `Move2d` it is a thing that slides: a puck, a bullet.

### Several maps

A body moves on **every** tile map by default. A map without solid tiles (far-off
hills, a foreground) stops nothing, so most games need say nothing. To keep a body to
one map, name it:

From `examples/platformer/src/lib.rs`:

```rust
    let room = commands
        .spawn((
            Room,
            room,
            Transform::from_xyz(ROOM_CORNER.x, ROOM_CORNER.y, 1.5),
        ))
        .id();
```

The bug above is spawned with `TileBody::top_down(BUG).on(room)`.

While there is no tile map at all (between levels), bodies stay where they are.

### Without the components

The move itself is a plain function, for a test or for a question you want answered
without moving anything ("would a jump from here reach that ledge?"):

In outline (not from an example):

```rust
use bevy_ps2::sweep_tiles;

let swept = sweep_tiles(map, Some(kinds), map_at, centre, half_size, motion, false);
// swept.centre: where the box came to; swept.wall, swept.floor: the tile that stopped it.
```

### Good to know

- The entity should have no parent: its `Transform` is taken as its place in the world.
- A body that starts inside a solid tile is not stuck: a tile it already overlaps never
  stops it, so it can walk or fall out.
- Rotation and scale of the map are ignored, as for drawing. A map with a `Parallax`
  is drawn somewhere else than its `Transform` says; do not make its tiles solid.
- Slopes and moving platforms are not here. Tiles are whole squares.
- Cost: per body and frame, the cells on its way (a handful at walking speed) and a
  few probes; no memory is allocated. A game without a `TileBody` has none of the code.
  Measured on a console: not yet.

### Try changing

Edits of `examples/platformer/src/lib.rs`, each run with
`./x pc platformer --release --test`. Unchanged, all 23 checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| The hero: `Move2d::default().variable()` → without `.variable()` | A tap on the button jumps as high as holding it | 22 passed, 1 failed: "a jump is as high as the button is held: a tap ..." |
| The hero: `Move2d::default().forgiving(0.0, 0.0).variable()` | No help at the edges: the jump pressed four frames after the pit's edge is not made, nor the one pressed just before landing. The hero falls into the pit | 16 passed, 7 failed: "a jump pressed four frames after the edge is still made (coyote time)", "and carries it over the pit", "in the air again, coming down, the button is pressed before it lands", "and the jump is made when it lands (buffered)" and 3 more |
| `TileBody::new(HERO)` → `TileBody::new(HERO).falling(600.0, 900.0)` | Half the usual pull (1,200): the jumps last so long that the script presses the next button in the air, and the hero never gets as far as the ladder | 12 passed, 11 failed: "a plank is passed from below and stood on from above", "a jump is as high as the button is held: a tap ...", "with down and the button it drops through the plank to the ground", "it has walked off the edge of the pit and is falling" and 7 more |
| `.one_way(&[PLANK, LADDER_TOP])` → `.one_way(&[PLANK])` | There is nothing to stand on at the top of the ladder: the hero climbs out and falls back into it | 22 passed, 1 failed: "it stands on the ladder's top, which was no jump and no landing" |
| `.with_solid(&[GRASS, EARTH, STONE])` without `STONE` | The posts are only painted: the dart, the enemy and the hero go through them | 20 passed, 3 failed: "a dart at 600 pixels a frame does not pass through a ...", "off the planks' end it lands hard on the ground and is ...", "the enemy, by the same component, turned at the post and at the pit's edge" |

### Common mistakes

| What you see | Why | Do |
|---|---|---|
| The body falls through the level | The map says no tile is solid | `.with_solid(&[..])` with the tile numbers |
| A tap jumps as high as a held button | `jump_held` is not written, or `variable()` was not asked for | Write it every frame from `pad.pressed` |
| The hero jumps again and again while the button is held | `jump` is written from `pressed` | `just_pressed`: `jump` is the press |
| It cannot stand at the top of the ladder | The ladder's top tile is only a ladder | Name it in `one_way` as well |
| The enemy walks off its floor | Only walls are looked at | `ledge_left` and `ledge_right` |
| A landing is missed by a system that reads `TileLanded` | Messages of a frame are read in `Update` of the next | Nothing: it comes a frame later. If the message is not known yet, `add_message` |

### Used in

Every example in which `TileBody`, `Move2d` or `TileKinds` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`platformer`](#the-platformer-example) | `TileBody` at `examples/platformer/src/lib.rs` line 391; `Move2d` at line 390; `TileKinds` at line 345 | The hero, a bug and a stone on one map, with ladders and one-way platforms |

## The `platformer` example

### What it shows

One screen of tiles with a pit, two heights of planks and a ladder. A yellow hero is
yours; a red enemy walks to and fro; a crate falls, a stone and a dart arrive at 800 and
600 pixels a frame and stop at the tiles; and a green bug goes round a room seen from
above, which is a second tile map. No system asks the map whether a place is free.

![The example on screen: the red enemy and the yellow hero stand by a pit; right of it a ladder to a plank, and a crate; at the top left a room seen from above with a green bug; the text says STANDING, JUMPS 3, LANDINGS 4](../images/examples/platformer.png)
*Frame 235 of the game that plays itself.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc platformer --run` |
| In a browser | `./x web platformer --run` |
| On a console | `./x ps2 platformer --release --run` |
| Its checks | `./x pc platformer --test`, `./x web platformer --test`, `./x ps2 platformer --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick, d-pad | A and D | Walk |
| Left stick, d-pad up and down | W and S | On the ladder: climb |
| ✕ | Space | Jump: hold for a higher one |
| Down and ✕ | S and Space | Drop through a plank |
| | F1 | The recorded run, from the start |

### Its assets

None: the tile sheet is drawn in code, texel by texel (`tile_texel`), and the level is
sixteen lines of letters:

From `examples/platformer/src/lib.rs`:

```rust
    "............T===....",
    "............H.......",
    "....===.....H.....#.",
    "#...........H.....#.",
    "GGGGGGGG..GGGGGGGGGG",
```

### A tour of the source

**The program** is one chain:

From `examples/platformer/src/lib.rs`:

```rust
            (
                start_script,
                control,
                patrol,
                wander,
                rescue,
                tally,
                watch,
                hud,
            )
                .chain(),
```

**`setup`** makes the two maps ([planks and ladders](#planks-and-ladders-tilekinds)) and
**`spawn_cast`** the six bodies: [the hero](#a-character-move2d),
[the enemy](#an-enemy-is-the-same-components), [the crate](#the-smallest-one-a-thing-that-falls),
[the bug](#seen-from-above), and two that show that speed does not matter:

From `examples/platformer/src/lib.rs`:

```rust
        TileBody {
            velocity: Vec2::new(0.0, -40_000.0),
            ..TileBody::new(STONE_HALF).falling(1200.0, f32::INFINITY)
        },
```

**`control`** copies the controller into the hero's `Move2d`; **`patrol`** and
**`wander`** write the enemy's and the bug's from what they touch. The bug turns a quarter
at each wall:

From `examples/platformer/src/lib.rs`:

```rust
        if stopped {
            // Right, down, left, up: clockwise on the screen.
            intent.wish = Vec2::new(wish.y, -wish.x);
```

**`rescue`** puts who fell into the pit back at the start. It writes the `Transform` and
the `velocity`: a body may be moved by hand at any time.

**`tally`** counts the messages; **`watch`** sees each change of contact once, with
`Changed<TileContact>`.

**`script`** is a [recording](../input/more.md#recorded-input-and-games-that-play-by-themselves)
of a controller. While it plays, a frame counts as 1/50 of a second on every machine.

### What it checks

10 checks in its source (`./x pc platformer --test` runs them and prints each with `ok` or
`FAIL`):

- `name` (a name worked out as it runs)
- every part was checked
- the enemy, by the same component, turned at the post and at the pit's edge
- and never left its floor or jumped
- the crate fell, landed once and lies still
- what was stopped in its first frame is not news, and without gravity nothing lands
- seen from above, the bug moves both ways with no gravity, round its room
- and is stopped by each of the four walls, exactly at them
- a contact changes when something begins, not every frame
- something was drawn

In groups: what is fast is stopped by one tile; the plank is passed from below, stood on,
dropped through; the jump follows the button, forgives a late press (coyote time) and an
early one (buffered); the ladder; then the enemy, the crate and the bug, by the same
components; and that `TileContact` changes only when something begins or ends.

### Ideas to change

| Change | What happens |
|---|---|
| The enemy: `if wall || ledge {` → `if wall {` | It no longer turns at the pit's edge, and falls in. 2 checks fail |
| The bug: `TileBody::top_down(BUG).on(room)` → without `.on(room)` | The bug keeps going round its room: it now moves on both maps, and the other has nothing in its way there. All checks pass |
| The bug: `TileBody::top_down(BUG)` → `TileBody::new(BUG)` | With gravity it lies on the floor of its room, and only goes to and fro. 2 checks fail |
| The hero: `Move2d::default().speeds(150.0, 600.0).variable()` | It jumps higher and stays in the air longer: every later step of the script meets it somewhere else. 5 checks fail |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 380 |
| [A body moved by the engine: `TileBody`](#a-body-moved-by-the-engine-tilebody) | `TileBody` at `src/lib.rs` line 391; `Move2d` at line 390; `TileKinds` at line 345 |
| [Sprite sheets and animation](sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 307 |
| [Tile maps](sheets-and-tiles.md#tile-maps) | `TileMap` at `src/lib.rs` line 307 |
| [Text](text.md) | `Text` at `src/lib.rs` line 368 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 242 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 454 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 487; `GamepadButton` at line 500 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 372 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `Recording` at `src/lib.rs` line 161; `self_play` at line 371 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 481 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 786 |

- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Move2d`](../reference.md#move2d), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Recording`](../reference.md#recording), [`SpriteSheet`](../reference.md#spritesheet),
  [`Text`](../reference.md#text), [`TileBody`](../reference.md#tilebody),
  [`TileBumped`](../reference.md#tilebumped), [`TileContact`](../reference.md#tilecontact),
  [`TileJumped`](../reference.md#tilejumped), [`TileKinds`](../reference.md#tilekinds),
  [`TileLanded`](../reference.md#tilelanded), [`TileMap`](../reference.md#tilemap),
  [`TileSide`](../reference.md#tileside). Crates: `ps2-rt`, `bevy_ps2`.

### Console status

Passed on a console on 27 December 2026: 23 of 23 checks. What is still to be looked at and
measured there is in [console-todo/tile-body.md](../../console-todo/tile-body.md).

### Files

- `examples/platformer/src/lib.rs`: the program

### See also

- [`tiles`](../examples/tiles.md): a tile map walked on by hand, with a camera and
  parallax.
- [`motor`](../characters/intent.md): the same idea in 3D: a component says where a
  character wants to go.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.

## Related chapters

- [2D games](../2d.md) and [sheets and tile maps](sheets-and-tiles.md).
- [A 2D camera that follows](../sight/following.md): `Follow2d` on the hero.
- [Animation from a state machine](../animation/states.md): a sprite's frames by what the
  hero is doing.
- Reference: [`TileBody`](../reference.md#tilebody), [`Move2d`](../reference.md#move2d),
  [`TileKinds`](../reference.md#tilekinds), [`TileContact`](../reference.md#tilecontact),
  [`TileJumped`](../reference.md#tilejumped), [`TileLanded`](../reference.md#tilelanded),
  [`TileBumped`](../reference.md#tilebumped).
