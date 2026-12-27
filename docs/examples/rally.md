# `rally`

Category: [Examples](README.md) › Small complete games

## What it shows

**Pebble Rally** is a small driving game: three laps of a circuit against three cars that
the computer drives. You see your red car from behind, a countdown, then the race, with
your lap, your place, the time and your speed written on the screen.

It is the smallest example that is a whole 3D game, and it shows how little of a racing
game has to be "physics". The road, the grass, the posts, the trees, the sign and the car
are drawn in Blender. The game's own code is about 900 lines in three files: where the
road goes (read from the level), how a car moves on flat ground, how the computer drives
one, the rules of a race, a camera, five lines of text and five sounds made in code.

## Picture

![Four cars on the starting grid of a grey road between green lawns, seen from behind the red one; GO! in the middle of the screen](../images/examples/rally.png)
*The start. The red car is yours; the three in front are the computer's.*

![The same grid a moment earlier, with a 2 in the middle of the screen and 0 KM/H at the bottom right](../images/examples/rally-countdown.png)
*The countdown. The line of text in the middle shows 3, 2, 1, then GO! for a second, then
nothing. The other four lines are the lap, the time, the place and the speed.*

![The red car on the road behind the three others, red and white posts on both sides; the clock at 0:03.6 and 80 KM/H at the bottom right](../images/examples/rally-driving.png)
*Three and a half seconds with ✕ held. The camera stays behind and above your car and
looks at a point on the road ahead of it.*

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc rally --run` |
| In a browser | `./x web rally --run` |
| On a console | `./x ps2 rally --release --run` |
| Its checks | `./x pc rally --test`, `./x web rally --test`, `./x ps2 rally --release --test` |

## Controls

| What | Controller | Keyboard (the PC's window and the web page) |
|---|---|---|
| Accelerate | ✕, or d-pad up | Space, or the up arrow |
| Brake; at a standstill, reverse | □ or ○, or d-pad down | C or V, or the down arrow |
| Steer | left stick, or d-pad left and right | A and D, or the left and right arrows |
| Start the race again | START | Enter |

The keys are the engine's fixed layout, the same for every game
([Keyboard and mouse](../input.md#keyboard-and-mouse)): the game itself reads only the
controller. START does nothing during the countdown.

Nothing plays by itself for you: there is no script. The three other cars are always
driven by the computer, and your car stands on the grid until you press something. That
is also what a test run is: nobody touches the controller, and the checks look at the
computer's cars nine seconds in.

## Its assets

Seven files in `examples/rally/assets/`, all exported from one Blender file,
`examples/rally/art/Circuit.blend`. Each file is one collection of that file; the first
letters of a collection's name say what it is and which folder it goes to
([The layout](../BLENDER.md#the-layout)).

| File | What is in it |
|---|---|
| `levels/LVL_Circuit.glb` | What you see of the place: 17 pieces of road (`Road.00` to `Road.16`), 42 squares of lawn of 40 m (`Lawn.<row>.<column>`), a sun, and 155 empties (objects with a place and no shape): 66 `Way.000` to `Way.065`, 66 `Post.…`, 22 `Tree.…` and one `Sign`. 215 objects, 140 triangles |
| `collision/COL_Circuit.glb` | One flat `Ground` of two triangles. The level loads it, but this game never asks for it: cars are kept on the ground and inside the circuit by arithmetic (see `Car::step` below) |
| `characters/CH_Car.glb` | The car: three objects, `Body`, `Cabin` and `Wheels`, 84 triangles. `Body` is white, so that the game can paint it |
| `props/PROP_PostRed.glb`, `props/PROP_PostWhite.glb` | A post of 10 triangles, in two colours |
| `props/PROP_Tree.glb` | A tree of 32 triangles in three materials |
| `props/PROP_Sign.glb` | The board that turns over the starting line, 12 triangles |

The empties carry custom properties, which is how a level tells the game things
([Properties in Blender, components in the game](../blender-properties.md)):

```text
Way.007    Waypoint  = 7             one point of the road's centre line; the game reads these
Post.006   PropSpawn = "PostWhite"   the engine puts PROP_PostWhite here
Tree.012   PropSpawn = "Tree"        ... and PROP_Tree here
Sign       PropSpawn = "Sign"        ... and PROP_Sign here, 6.5 m up,
           Rotate    = 1.5           turning at 1.5 radians a second
```

`PropSpawn` and `Rotate` are the engine's own
([the `PropSpawn` property](../levels/placing.md#the-propspawn-property),
[the `Rotate` property](../blender-properties.md#the-rotate-property)): 89 posts, trees
and a sign appear and one of them turns without a line of the game's code. `Waypoint` is
this game's own name; the engine keeps it for the game to read
([Your own properties](../blender-properties.md#your-own-properties)).

There is no texture in any of the seven files: every colour is a material's colour.
When the game is built the converter turns each `.glb` into a `.scn` file, 41 KB in all
([Assets and file names](../assets.md)).

To change the circuit, open `art/Circuit.blend`, move things, and choose **File → Export
All Collections**; the next `./x pc rally --run` converts what changed. Two things to
know before you move the road: the picture of the road (`Road.…`) and the line the cars
follow (`Way.…`) are separate objects, so move both; and the game finds the starting
line at `Way.000` and expects the numbers to go once round the loop.

## A tour of the source

### How it is put together

Three files in `examples/rally/src/`:

| File | Lines | What is in it |
|---|---|---|
| `track.rs` | 86 | The circuit as a list of short straight pieces of road, and the three questions a car asks of it |
| `car.rs` | 217 | A car (`Car`), how it moves in a frame (`Car::step`), two cars bumping (`collide`), and a computer driver (`Driver`) |
| `lib.rs` | 610 | The app, loading, the grid, the systems, the on-screen display, the sounds, the checks |

The game has no screens and no states: it is one race that can be started again. What
it keeps:

| Kind | Name | What it holds |
|---|---|---|
| Resource | `Circuit` | The `Track`: 66 pieces made from the level's `Way.…` objects |
| Resource | `Race` | Seconds since the countdown began, the last second that was beeped, the player's place once finished |
| Resource | `CarModel` | The id of the loaded car scene, to spawn four times |
| Resource | `Sounds` | Five sound ids and the voice of the engine's hum |
| Component | `Car` | Position, heading, velocity, controls, piece of track, lap, finishing time, lean: the whole state of one car |
| Component | `Driver` | On the three computer cars: `skill` and `lane` |
| Component | `Player` | A marker on your car |
| Component | `Paint` | The colour a car's body gets |
| Component | `Hud` | Which of the five lines a text entity is |

And when each system runs. The nine systems of `Update` are chained: they run in exactly
this order every frame.

```text
Startup   load_level ─► build_world ─► build_sounds
First     checks               (looks at the frame before; reports once, at frame 450)
Update    steer_player         the controller      ─► your Car's controls
          steer_computers      each Driver         ─► its Car's controls
          drive                the clock, then every Car one step; laps and finishing
          bump                 pairs of Cars that overlap push apart
          paint_cars           a new car model's Body gets its colour (once)
          place_cars           Car ─► Transform    (the model follows the numbers)
          follow               the camera, behind your car
          display              the five lines of text
          engine_sound         the hum's pitch and loudness
```

The idea to take away: **the race happens in plain numbers** (`Car`, in two dimensions),
and the 3D world only shows it. `place_cars` is the one place where the two meet.

### The app

From `examples/rally/src/lib.rs`, lines 96-124:

```rust
fn main() {
    println!("rally");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .insert_resource(Light {
            direction: Vec3::new(-0.5, -1.0, -0.3),
            ambient: 0.45,
        })
        .init_resource::<Race>()
        .add_systems(Startup, (load_level, build_world, build_sounds).chain())
        .add_systems(
            Update,
            (
                steer_player,
                steer_computers,
                drive,
                bump,
                paint_cars,
                place_cars,
                follow,
                display,
                engine_sound,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}
```

`Ps2Plugin` is the engine ([Bevy's App and ECS on the
console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console)). `ClearColor` is the
sky: whatever no triangle covers. `.chain()` makes a group of systems run one after
another in the order written; without it Bevy may run them in any order, and a car
could be drawn where it was a frame ago.

One line here does less than it seems to. The `Light` resource is replaced a moment
later: the level has a sun, and spawning a level with a sun sets the `Light` to the
sun's direction with the default `ambient` of 0.3 (`Scenes::spawn`;
[The light](../models.md#the-light)). So the light you see is the one set in Blender,
and changing these two numbers changes nothing.

### Loading the level, and reading the road out of it

From `examples/rally/src/lib.rs`, lines 145-163:

```rust
    let level = scenes.load_level("Circuit", &mut display, &mut meshes);
    let car = scenes.load("characters/CH_Car.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(car)) = (level, car) else {
        // A panic's message is shown on the TV: a game started from a disc has no other
        // way to say that one of its files is missing or damaged.
        panic!("could not load the level or the car: {level:?} {car:?}");
    };
    let mut waypoints: Vec<(f32, Vec2)> = scenes
        .objects(level)
        .filter_map(|(_, at, properties)| {
            let number = properties.number("Waypoint")?;
            Some((number, Vec2::new(at.translation.x, at.translation.z)))
        })
        .collect();
    waypoints.sort_by(|a, b| a.0.total_cmp(&b.0));
    let centres = waypoints.into_iter().map(|(_, centre)| centre).collect();
    scenes.spawn(level, &mut commands);
    commands.insert_resource(Circuit(Track::from_centres(centres)));
    commands.insert_resource(CarModel(car));
```

- `load_level("Circuit", …)` reads `LVL_Circuit`, `COL_Circuit` if there is one, and
  every prop the level's `PropSpawn` objects name
  ([Scenes from Blender](../blender/in-the-game.md#scenes-from-blender)). Loading makes
  no entity yet.
- `scenes.objects(level)` goes through the level's objects as they are in the file:
  name, place, custom properties
  ([Reading the file without spawning](../blender/in-the-game.md#reading-the-file-without-spawning)).
  Every object with a `Waypoint` number gives one point; they are sorted by that number,
  because objects come in the file's order, not in the order round the loop. A point is
  the object's x and z: the game's ground is flat, so height is dropped.
- `scenes.spawn(level, …)` makes the entities: the road, the lawns, and at every
  `PropSpawn` empty the prop it names.
- `"characters/CH_Car.scn"`: the game asks for the *converted* file's name; the file in
  `assets/` ends in `.glb` ([Assets and file names](../assets.md)).

A missing file ends the game with a message on the screen
([Troubleshooting](../troubleshooting.md)).

### The track: 66 short straight pieces

From `examples/rally/src/track.rs`, lines 34-49:

```rust
    pub fn from_centres(centres: Vec<Vec2>) -> Track {
        let count = centres.len();
        let along = |i: usize| (centres[(i + 1) % count] - centres[i % count]).normalize();
        let pieces = (0..count)
            .map(|i| {
                let (a, next) = (along(i), along(i + 1));
                Piece {
                    centre: centres[i],
                    along: a,
                    left: Vec2::new(a.y, -a.x),
                    bend: a.angle_to(next).abs(),
                }
            })
            .collect();
        Track { pieces }
    }
```

Each piece starts at one waypoint and points at the next (`% count` joins the last to
the first: the road is a loop). `left` is `along` turned a quarter, and `bend` is the
angle to the next piece. The rest of the file answers three questions with these four
numbers: `nearest` (which piece is a car on: it looks only at the eight pieces around
where the car was, so a car cannot jump across the infield to another part of the
road), `offset` (how far left or right of the centre line) and `bend_ahead` (the
sharpest bend among the next few pieces). Two constants say what the numbers mean:
`WIDTH` (9 m of road; beyond half of it is grass) and `LIMIT` (16 m from the centre
line: an invisible wall).

### The grid: four cars from one model

From `examples/rally/src/lib.rs`, lines 184-199:

```rust
    let rivals = [
        (Color(60, 110, 230), 0.97, 1.8),
        (Color(240, 200, 50), 0.92, -1.8),
        (Color(60, 190, 110), 0.86, 0.3),
    ];
    for (slot, (color, skill, lane)) in rivals.into_iter().enumerate() {
        let car = commands
            .spawn((
                Transform::IDENTITY,
                Paint(color),
                Car::new(grid(slot), heading, start_piece),
                Driver { skill, lane },
            ))
            .id();
        scenes.spawn_under(car_model.0, car, &mut commands);
    }
```

A car is an entity of the game's own with the game's components on it; `spawn_under`
hangs the three objects of the car model under it as children
([A character on an entity of your own](../blender/in-the-game.md#a-character-on-an-entity-of-your-own)).
Move the entity and the model moves. The three rivals differ in two numbers: `skill`
(how much of the best possible speed the driver dares) and `lane` (metres left of the
centre line it likes to be, so that they do not queue). Your car is spawned right after
with `Player` in place of `Driver`. The grid is two by two behind the line: the first
row 5 m back, the second 10.5 m, each car 2 m left or right; you start last.

`start_piece` is the last piece but one: the cars stand *behind* the line, so their
first crossing of it begins lap 1.

`build_world` also spawns the camera and the five lines of text. Their height on the
screen is worked out from `display.screen.height`, because a PAL picture has 512 lines
and an NTSC one 448 ([Display options](../display.md); [Text](../2d/text.md#text)).

### Your controls

From `examples/rally/src/lib.rs`, lines 280-295:

```rust
    let mut steer = gamepad.left_stick().x;
    if steer.abs() < 0.25 {
        steer = gamepad.pressed(GamepadButton::DPadRight) as i32 as f32
            - gamepad.pressed(GamepadButton::DPadLeft) as i32 as f32;
    }
    // The d-pad drives too: up accelerates, down brakes. On a keyboard (the web page and
    // the PC's window, where the arrows are the d-pad) that is how one expects to drive.
    let brake = gamepad.pressed(GamepadButton::West)
        || gamepad.pressed(GamepadButton::East)
        || gamepad.pressed(GamepadButton::DPadDown);
    let throttle = gamepad.pressed(GamepadButton::South) || gamepad.pressed(GamepadButton::DPadUp);
    car.controls = Controls {
        throttle: throttle as i32 as f32,
        brake: brake as i32 as f32,
        steer,
    };
```

`steer_player` does not move the car. It writes three numbers, `Controls`, into it.
`steer_computers` writes the same three numbers into the other cars, and from there on
nothing in the game knows who is driving. In Bevy's names `South` is ✕, `West` is □ and
`East` is ○ ([The controller](../input.md#the-controller)). The `0.25` is a dead zone:
a stick that is not quite at rest does not steer, and then the d-pad may.

Just above these lines, START (once the race has started) puts a fresh `Race` in place
and queues `restart`, which sets every `Car` back to `Car::new` on its grid place. The
entities stay; only their numbers are reset.

### How a car moves

From `examples/rally/src/car.rs`, lines 90-123:

```rust
        let forward = self.forward();
        let right = Vec2::new(-forward.y, forward.x);
        let (mut along, mut sideways) = (self.velocity.dot(forward), self.velocity.dot(right));
        let before = along;

        // Engine: strongest from a standstill, fading to nothing at top speed.
        along += self.controls.throttle * ENGINE * (1.0 - along / TOP_SPEED).max(0.0) * dt;
        // ...
        let (drag, grip) = if self.on_grass {
            (GRASS_DRAG, GRASS_GRIP)
        } else {
            (DRAG, GRIP)
        };
        along -= along * drag * dt;
        sideways -= sideways * (grip * dt).min(1.0);

        // Steering turns the car in proportion to how fast it rolls (a parked car cannot
        // turn), a little less at high speed.
        let rolling = (along / 9.0).clamp(-1.0, 1.0);
        let turn =
            self.controls.steer * STEERING * rolling * (1.0 - 0.45 * (along.abs() / TOP_SPEED));
        self.heading += turn * dt;

        // The velocity keeps its direction in the world while the car turns under it: that
        // difference is the slide the tyres then fight.
        self.velocity = forward * along + right * sideways;
        self.position += self.velocity * dt;
```

This is the whole feel of the car. The velocity is split in two parts: `along` the
car's nose and `sideways`. The engine, the brakes (left out above) and the drag work on
`along`. Grip works on `sideways`: every second it removes `GRIP` times the sliding, 7
on the road and 2.5 on grass. Then the car turns, but the velocity is put together from
the *old* forward and right: the car now points a little away from the way it moves,
and that difference is next frame's `sideways`. Turn gently and grip removes it at
once; turn hard at speed, or on grass, and the car slides.

The sines and cosines come from `ps2_rt::float`, not from Rust's own: the console has
no hardware for 64-bit floating point, which the usual ones use.

The second half of `step` asks the track where the car is now:

From `examples/rally/src/car.rs`, lines 131-149:

```rust
        let piece = track.nearest(self.position, self.piece);
        let count = track.len();
        if self.piece > count * 3 / 4 && piece < count / 4 {
            self.lap += 1; // crossed the line going forwards
        } else if self.piece < count / 4 && piece > count * 3 / 4 {
            self.lap = self.lap.saturating_sub(1); // ... or backwards
        }
        self.piece = piece;
        let offset = track.offset(self.position, piece);
        self.on_grass = offset.abs() > track::WIDTH / 2.0;
        // The invisible wall: push the car back and take away the speed going into it.
        if offset.abs() > track::LIMIT {
            let left = track.piece(piece).left;
            self.position -= left * (offset - offset.signum() * track::LIMIT);
            let outward = self.velocity.dot(left) * offset.signum();
            if outward > 0.0 {
                self.velocity -= left * outward * offset.signum() * 1.3;
            }
        }
```

A lap is counted when the piece number jumps from the last quarter of the circuit to
the first; the other way round takes the lap away again, so driving back and forth over
the line gains nothing. This is all the collision with the world there is: no triangle
of the level is asked anything.

### How the computer drives

From `examples/rally/src/car.rs`, lines 189-210:

```rust
        let speed = car.speed();
        // Look further ahead the faster we go.
        let ahead = 2 + (speed / 7.0) as usize;
        let target_piece = track.piece(car.piece + ahead);
        let target = target_piece.centre + target_piece.left * self.lane;
        let towards = target - car.position;
        let wanted = atan2(towards.y, towards.x);
        // The smallest turn from where we point to where we want to point, in −π..π.
        let mut turn = wanted - car.heading;
        turn = atan2(sin(turn), cos(turn));
        let steer = (turn * 2.2).clamp(-1.0, 1.0);

        // The sharper the bend coming up, the slower we take it.
        let bend = track.bend_ahead(car.piece, 3 + (speed / 5.0) as usize);
        let safe = TOP_SPEED * self.skill * (1.0 - (bend * 2.4).min(0.62));
        let (throttle, brake) = if speed < safe {
            (1.0, 0.0)
        } else if speed > safe + 3.0 {
            (0.0, 0.8)
        } else {
            (0.2, 0.0)
        };
```

Two rules. Steering: aim at a point a few pieces down the road, in the driver's lane.
Speed: look at the sharpest bend coming, work out a safe speed for it, and accelerate,
coast or brake to be near it. `skill` scales the safe speed, which is the whole
difference between the three drivers. The driver gets the same `Car` and `Track` that
the player's car has and returns the same `Controls`: it cannot cheat.

### The race: clock, laps, finishing

`drive` first moves the clock. `dt` is the frame's time, but never more than a
twentieth of a second, so that one very long frame cannot throw the cars through the
invisible wall. During the countdown it beeps on each whole second and returns before
any car moves. After that:

From `examples/rally/src/lib.rs`, lines 358-380:

```rust
    for (mut car, player) in &mut cars {
        let lap_before = car.lap;
        if car.finished.is_some() {
            // Over the line: roll to a stop.
            car.controls = Controls {
                throttle: 0.0,
                brake: 0.6,
                steer: 0.0,
            };
        }
        car.step(&circuit.0, dt);
        // Cars start just behind the line: the first crossing begins lap 1.
        if car.lap > lap_before && car.lap > 1 && player.is_some() {
            audio.play(sounds.lap, 255);
        }
        if car.lap > LAPS && car.finished.is_none() {
            car.finished = Some(now);
            finished_now += 1;
            if player.is_some() {
                race.result = Some(finished_before + finished_now);
            }
        }
    }
```

A car has finished when its lap number passes `LAPS`. Your place is the number of cars
that finished before you plus one. A finished car's controls are overwritten with a
gentle brake, whoever drives it.

`bump` then looks at every pair of cars (`iter_combinations_mut`) and calls
`car::collide`: cars are circles of 1.5 m; two that overlap are pushed apart and swap
part of their closing speed, and a hard enough hit plays a burst of noise whose
loudness is the speed of the hit.

### From numbers to the picture

From `examples/rally/src/lib.rs`, lines 405-425:

```rust
fn paint_cars(
    paints: Query<&Paint>,
    mut bodies: Query<(&Name, &ChildOf, &mut Mesh3d), Added<Mesh3d>>,
) {
    for (name, parent, mut body) in &mut bodies {
        if name.as_str() == "Body"
            && let Ok(paint) = paints.get(parent.parent())
        {
            body.color = paint.0;
        }
    }
}

fn place_cars(mut cars: Query<(&Car, &mut Transform)>) {
    for (car, mut transform) in &mut cars {
        transform.translation = Vec3::new(car.position.x, 0.0, car.position.y);
        // The model faces +x; turning about the upright axis by −heading points it along the car.
        transform.rotation =
            about(Vec3::Y, -car.heading) * about(Vec3::X, car.roll) * about(Vec3::Z, car.pitch);
    }
}
```

`paint_cars` shows how to reach into a spawned model. Every object of a scene becomes
an entity with its Blender name (`Name`) and its parent (`ChildOf`). `Added<Mesh3d>`
makes the query see only meshes that appeared since the system last ran, so the loop
does its work once, in the frame after the cars are spawned, and costs nothing after.
The body is white in Blender, and the mesh's `color` tints it
([A model from Blender, once it is loaded](../models.md#a-model-from-blender-once-it-is-loaded)).

`place_cars` turns the 2D car into a 3D `Transform`: the car's y becomes the world's z,
and three turns are multiplied: the heading, then the lean in bends (`roll`) and under
braking (`pitch`), which `Car::step` works out for looks only.

The camera is ten lines:

From `examples/rally/src/lib.rs`, lines 436-445:

```rust
    let forward = car.forward();
    let behind = car.position - forward * 8.5;
    let wanted = Vec3::new(behind.x, 3.6, behind.y);
    // Jump there the first time, glide afterwards.
    let glide = if *settled { 0.14 } else { 1.0 };
    *settled = true;
    let position = camera.translation + (wanted - camera.translation) * glide;
    let ahead = car.position + forward * 6.0;
    *camera =
        Transform::from_translation(position).looking_at(Vec3::new(ahead.x, 1.0, ahead.y), Vec3::Y);
```

Each frame it moves 14 % of the way to a point 8.5 m behind and 3.6 m above the car,
and looks at a point 6 m ahead of it. Moving a part of the way each frame is the
simplest smoothing there is. The engine has a ready-made camera that does this and more
([A camera that follows](../camera.md#a-camera-that-follows)); this game was written
before it and shows what is underneath.

### The display and the sound

`display` works out your place (one more than the number of cars further round, by
`Car::progress`: laps, then pieces, then metres into the piece) and writes the five
lines. It assigns a `Text` only when the words differ: writing to a `Text`, even the
same words, makes the engine draw its letters anew.

From `examples/rally/src/lib.rs`, lines 515-522:

```rust
    if sounds.engine.is_none() {
        sounds.engine = audio.play_looped(sounds.engine_sound, 110);
    }
    if let Some(engine) = sounds.engine {
        let revs = car.speed().abs() / car::TOP_SPEED;
        audio.set_pitch(engine, 700 + (revs * 2300.0) as u32);
        audio.set_volume(engine, 80 + (car.controls.throttle * 60.0) as u8);
    }
```

The engine is one low tone made in code (`Sound::tone(85, 400, 150)` in `build_sounds`)
that plays in a loop. `play_looped` gives back a `Voice`, a handle to the sound while
it plays, and each frame the game sets that voice's pitch from the speed and its
loudness from the throttle
([Voices: changing a sound while it plays](../audio.md#voices-changing-a-sound-while-it-plays)).
The four other sounds are a low and a high beep for the countdown, a higher one for a
lap, and noise for a bump ([Sounds made in code](../audio.md#sounds-made-in-code)).

### The checks

`checks` runs in `First`, before anything else in a frame, so it sees the frame before
complete. Until frame 450 it only notes the slowest frame. At frame 450 it prints a
line of figures and judges:

From `examples/rally/src/lib.rs`, lines 575-588:

```rust
    t.check(
        "the computer cars are racing",
        rivals
            .iter()
            .all(|car| car.piece > 8 && car.piece < circuit.0.len() - 4 && car.speed() > 8.0),
    );
    t.check(
        "the computer cars keep to the road",
        rivals.iter().all(|car| !car.on_grass),
    );
    t.check(
        "the better driver is ahead",
        rivals[0].progress(&circuit.0) > rivals[2].progress(&circuit.0),
    );
```

It ends with `t.report()`, which prints the count and lets the game go on (a test run
stops there by itself). The pattern is in [Testing a game](../testing.md).

## What it checks

7 checks in a run on a PC (`./x pc rally --test`); the program prints each with `ok` or
`FAIL`:

- four cars are on the grid
- the race has started
- the computer cars are racing
- the computer cars keep to the road
- the better driver is ahead
- the player's car waits for the player
- the scene is being drawn

The source has 8 `.check(` calls: the eighth, "every frame fits its time budget", is
made only on a console, in a release build.

All of them are judged once, at frame 450: nine seconds in at 50 frames a second, six
seconds after the start. In a test on a PC the three cars are then at pieces 14 to 16
of 66, at about 60 km/h.

| Check | What it proves | What it does not |
|---|---|---|
| four cars are on the grid | Four entities have a `Car` | Not where they are |
| the race has started | The clock passed the three seconds of the countdown | |
| the computer cars are racing | Each of the three is past piece 8, not yet near the line again, and faster than 8 m/s: loading the waypoints, the drivers and `Car::step` all work together | |
| the computer cars keep to the road | None of the three is on grass | Only at that one frame: a car that cut a corner a second earlier still passes |
| the better driver is ahead | The first rival spawned (`skill` 0.97) is further round than the third (0.86) | Less than its name says. The first rival also starts a row ahead of the third, and six seconds in that is what decides: with the two `skill`s swapped the check still passes (tried, see [Ideas to change](#ideas-to-change)). The middle rival is not compared |
| the player's car waits for the player | Your car's speed is under 0.5 m/s: nothing drives it by itself | It assumes nobody holds the controller: play during a run in the window and it prints `FAIL` |
| the scene is being drawn | More than 100 triangles and exactly five texts were handed to the renderer last frame | It counts; it does not look at the picture |
| every frame fits its time budget (console) | The slowest frame's work between frames 61 and 449 was under one TV frame: 20 ms on a PAL console, 16.7 ms on an NTSC one | Not made on a PC or the web, whose speed says nothing about a console |

## Ideas to change

Each row is one small edit. "Run" means the change was made in a copy of the example
and `./x pc rally --test` was run on it; all 7 checks pass before any change. Put a
file back with `git checkout examples/rally`.

| Change | What happens | How it was verified |
|---|---|---|
| A longer countdown: in `src/lib.rs`, `const COUNTDOWN: f32 = 3.0;` becomes `6.0` | The middle line counts 6, 5, 4, 3, 2, 1 with a beep each, and the race starts six seconds in | Run: 6 passed, 1 failed. "the computer cars are racing" fails: at frame 450 the cars have raced for three seconds, not six, and are not past piece 8 yet |
| One lap: `const LAPS: u32 = 3;` becomes `1` | The top left line reads `LAP 1/1` and the race is over after one lap | Run: all 7 checks still pass (they look at the first six seconds only) |
| Unpainted cars: delete the line `paint_cars,` from the list of systems in `main` | All four cars are white, as the model is in Blender (picture below). Nothing else changes: the colour was the only thing that system did | Run: all 7 checks still pass |
| A slippery road: in `src/car.rs`, `const GRIP: f32 = 7.0;` becomes `1.0` | Sliding sideways now stops seven times more slowly on the road, slower even than on grass (2.5): every car drifts wide in every bend, the computer's too, since its driver knows nothing of grip | Run: 6 passed, 1 failed: "the computer cars keep to the road" |
| A narrow road: in `src/track.rs`, `pub const WIDTH: f32 = 9.0;` becomes `3.0` | The picture of the road is the level's and stays 9 m wide, but everything further than 1.5 m from the centre line now counts as grass and drags. The drivers' lanes (1.8 m left, 1.8 m right) are on "grass" | Run: 4 passed, 3 failed: "the computer cars are racing", "the computer cars keep to the road", "the better driver is ahead" |
| Faster cars: in `src/car.rs`, `pub const TOP_SPEED: f32 = 42.0;` becomes `60.0` | Every car is faster, the computer's too: a driver's safe speed is a share of `TOP_SPEED`. The engine's hum reaches its top pitch later | Run: all 7 checks still pass |
| Swap two drivers: in `rivals`, exchange the `0.97` of the first car and the `0.86` of the third | The third car (green) is now the driver who dares the most speed, and the first (blue) the one who dares the least | Run: all 7 checks still pass, "the better driver is ahead" among them. Six seconds in, the first car leads because it started a row ahead, whatever its skill: that check proves less than its name says |
| Change the light in `main`: `ambient: 0.45,` becomes `1.0` | Nothing. The level's sun replaces this `Light` when the level is spawned (see "The app" above) | Run, with a picture: the cars, the lawn and the road have the same colours, pixel for pixel, as before; all 7 checks pass |
| A camera further back: in `follow`, `forward * 8.5` becomes `forward * 20.0` | The camera sits 20 m behind your car: the cars are small in the middle of the picture, and more of the circuit shows | A picture of the changed game was taken (below); the checks were not run. `follow` decides |
| Move one `Way.…` empty in Blender and export | The line the computer's cars follow, and the edges of grass and of the invisible wall, move with it. The picture of the road does not: `Road.…` are separate objects | Not run: `load_level` builds the `Track` from the `Waypoint` objects alone, and `Car::step` asks only the `Track` |

![The same grid with four white cars](../images/examples/rally-unpainted.png)
*Without `paint_cars`: the car model as it comes from Blender. Compare with the picture
of the countdown at the top.*

![The grid seen from much further back: the cars small in the middle of the road, more lawn and trees around them](../images/examples/rally-camera-far.png)
*The camera 20 m behind instead of 8.5.*

## Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 223 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Car.glb` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 251; `Sound` at line 253; `SoundId` at line 75; `Voice` at line 79 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 99 |
| [The `Rotate` property](../blender-properties.md#the-rotate-property) | `"Rotate"` in `assets/levels/LVL_Circuit.glb` |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 141; `SceneId` at line 134 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Circuit.glb` |
| [`COL_<Name>` collections](../blender/names.md#col_name-collections) | the file `assets/collision/COL_Circuit.glb` |
| [`PROP_<Name>` collections](../blender/names.md#prop_name-collections) | the file `assets/props/PROP_PostRed.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Car.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 531 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 267; `GamepadButton` at line 275 |
| [The `PropSpawn` property](../levels/placing.md#the-propspawn-property) | `"PropSpawn"` in `assets/levels/LVL_Circuit.glb` |
| [Setup and teardown of one object](../lifecycle/objects.md) | `Added` at `src/lib.rs` line 407 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 407; `Camera3d` at line 211; `Light` at line 101 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 544 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Light`](../reference.md#light),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Sound`](../reference.md#sound),
  [`SoundId`](../reference.md#soundid), [`Text`](../reference.md#text),
  [`Voice`](../reference.md#voice). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 7 files in `examples/rally/assets/`, exported from `art/Circuit.blend`
  ([From Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2, where the eighth check also runs. The repository has
figures for it ([Performance](../performance.md), `CHANGELOG.md`): about 7 ms of work
a frame (6.96 ms as the mean over frames 100 to 700 of this race), and a program of
2,111 KiB.

## Files

`examples/rally/src/lib.rs` (the app, the scene, the race rules, the camera, the
display, the sounds, the checks), `src/track.rs` (the circuit) and `src/car.rs` (a car,
bumping, the computer's driver); `assets/` holds the circuit, its collision, the car
and four props; `art/Circuit.blend` is their source; `Cargo.toml` names the game's ID
for a disc image ([Disc images](../disc-images.md)).

## See also

- [From Blender to the PS2](../BLENDER.md): how the files in `assets/` are made.
- [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender): `load_level`,
  `spawn`, `spawn_under`, `objects`.
- [Your own properties](../blender-properties.md#your-own-properties): the `Waypoint`
  idea, for any path a level should carry.
- [A camera that follows](../camera.md#a-camera-that-follows): the engine's camera for
  what `follow` does by hand.
- [Sound effects](../audio.md#sound-effects): sounds made in code and voices.
- [`scene`](scene.md): the same layout for a game on foot.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
