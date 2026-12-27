# `bricks`

Category: [Examples](README.md) › Small complete games

## What it shows

**Lantern Wall** is a bat-and-ball game. A wall of 57 paper lanterns hangs at the top of
the screen. You move a bat along the bottom and keep a ball in the air; every lantern the
ball touches goes out, sounds a note and gives ten points. Let the ball past the bat three
times and the night wins.

It is the smallest *whole* game among the examples, and the one to read first when you
want to know how a game on this engine is laid out. Everything on the screen is a
coloured rectangle (a `Quad`) or a line of text, and every sound is made in code, so
there is not one file to load. What is left is the shape that the larger games repeat:

- a Bevy **state** that says what the game is doing: the ball waits on the bat, it flies,
  the game is lost, the wall is cleared. Each system runs only in the states it belongs to;
- a **component** on the bat that says what the player wants this frame, and one system
  that fills it from the controller or from a script;
- a **resource** for the score, which belongs to no single thing on the screen;
- small systems, each with one job: move the bat, serve, fly, start again, write the text;
- one system that checks the game, so that a test can run it with nobody at the
  controller.

If words such as resource, system and component are new, read
[Bevy in brief](../bevy-in-brief.md) first; it takes ten minutes.

## Picture

![Six rows of lanterns from pale yellow down to purple, some of the bottom row gone, a small ball in flight and the bat at the bottom](../images/examples/bricks.png)
*`bricks` after three seconds of its script: two lanterns out, 20 points.*

![The whole wall, the ball resting on the bat, and the words X: SERVE in the middle of the screen](../images/examples/bricks-serve.png)
*The first frames: the ball rides on the bat until it is served.*

![The wall with a notch eaten into its right half, SCORE 0090, the ball in flight at the right](../images/examples/bricks-later.png)
*Frame 700 of the same kind of run: nine lanterns out. The script let go of the bat at
frame 300; the bat stands where it was left and the ball is still in play.*

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bricks --run` |
| In a browser | `./x web bricks --run` |
| On a console | `./x ps2 bricks --release --run` |
| Its checks | `./x pc bricks --test`, `./x web bricks --test`, `./x ps2 bricks --release --test` |

## Controls

| On the controller | On the keyboard | What it does |
|---|---|---|
| Left stick, left and right | A and D | Moves the bat |
| D-pad left and right | Left and right arrow keys | The same; a pressed d-pad wins over a stick that is pushed less far |
| ✕ | Space | Serves the ball while it rides on the bat |
| START | Enter | Starts a new game, once the game is lost or the wall is cleared |

The keys are the engine's fixed layout, the same in every game
([Keyboard and mouse as the controller](../input.md#keyboard-and-mouse-as-the-controller)).

Who plays depends on where the game runs
([Games that play by themselves](../input/more.md#games-that-play-by-themselves)):

- In the PC's window and on the web page the bat is yours from the first frame, and the
  checks do not run. Press F1 (or "Play by itself" on the page) to start again with the
  script playing.
- In a test and on a console a script plays the first 300 frames: it serves and keeps
  the bat under the ball. Then it lets go, and the bat is yours.

## Its assets

None. The game has no `assets/` folder and no asset script.

- **Pictures:** there are none. The walls, the lanterns, the bat and the ball are `Quad`s:
  rectangles of one colour, given by three numbers (red, green, blue, each 0 to 255).
- **Text:** the engine's built-in font.
- **Sounds:** nine short sounds, computed when the game starts: six notes for the six rows
  of lanterns, one for the bat, one for the walls, and a burst of noise for a lost ball.
  `setup`, below, makes them.

To change how the game looks or sounds you change numbers in `src/lib.rs` and build
again; nothing else needs to be made.

## A tour of the source

### How it is put together

Three files:

| File | What it is |
|---|---|
| `examples/bricks/Cargo.toml` | The package: its name, and the crates it uses (the engine `bevy_ps2`, the two crates under it, and the parts of Bevy it needs, `bevy_state` among them) |
| `examples/bricks/src/main.rs` | Four lines for the PC: they call the library. The console and the web start the library directly |
| `examples/bricks/src/lib.rs` | The game, 516 lines |

What `lib.rs` holds, top to bottom:

| Kind | Name | What it is for |
|---|---|---|
| Constants | `NIGHT`, `FRAME`, `BAT`, `BALL`, `ROWS` | The colours |
| Constants | `COLUMNS`, `LANTERNS`, `BRICK`, `GAP`, `HALF_WIDTH`, `BAT_SIZE`, `BALL_SIZE` | Sizes, in pixels, and how many lanterns |
| Constants | `BAT_SPEED`, `BALL_SPEED`, `BALL_SPEED_MAX`, `LIVES`, `CHECK_FRAME` | Speeds in pixels a second, lives, and the frame the checks run at |
| Constants | `STEER`, `SERVE`, `AGAIN` | The three things the player can do, by number (`Action`) |
| Component | `Bat`, `Ball { velocity }`, `Brick { row }` | Mark the entities the game moves or removes |
| Component | `Wish { steer, serve, again }` | On the bat: what the player, or the script, asks of it this frame |
| Component | `Label` (`Score`, `Lives`, `Message`) | Says which of the three lines of text an entity is |
| State | `Phase` (`Serve`, `Play`, `Lost`, `Cleared`) | What the game is doing |
| Resource | `Game { score, lives, broken, half_height }` | The score |
| Resource | `Sounds` | The numbers of the nine sounds |

`Phase` is a Bevy state ([States](../lifecycle/states.md)). This is how the game goes from
one value to the next, and which system asks for the change:

```text
        ✕ (serve)              the last lantern (fly)
 Serve ----------> Play ---------------------------------> Cleared
   ^                 |                                        |
   |  lives left     |  ball past the bat (fly)               | START (again)
   +-----------------+                                        |
                     |  no life left                          v
                     +-------------> Lost ----- START ----> Serve (a new wall)
```

The systems, in the order they run in a frame:

| When | System | What it does |
|---|---|---|
| Once, at start (`Startup`) | `setup` | Binds the buttons; makes the sounds, the walls, the lanterns, the bat, the ball and the three texts |
| First in every frame (`First`) | `checks` | At frame 300 of a run that plays by itself: looks at the game and prints `ok` or `FAIL` |
| When `Lost` or `Cleared` is left (`OnExit`) | `new_game` | Hangs the wall again; score 0, three lives |
| Every frame (`Update`), 1st | `control` | Controller or script → the bat's `Wish` |
| Every frame, 2nd | `steer` | Moves the bat |
| In `Serve` | `serve` | Holds the ball on the bat; ✕ sends it off |
| In `Play` | `fly` | Moves the ball; walls, bat, lanterns, a lost ball |
| In `Lost` and `Cleared` | `again` | START leaves the phase |
| When the score or the phase changed | `labels` | Rewrites the three texts |

Now the code, in that order.

### The app

From `examples/bricks/src/lib.rs`, lines 143-168:

```rust
fn main() {
    println!("bricks");
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(NIGHT))
        .init_state::<Phase>()
        .add_systems(Startup, setup)
        // Leaving either end of a game begins a new one.
        .add_systems(OnExit(Phase::Lost), new_game)
        .add_systems(OnExit(Phase::Cleared), new_game)
        .add_systems(
            Update,
            (
                control,
                steer,
                serve.run_if(in_state(Phase::Serve)),
                fly.run_if(in_state(Phase::Play)),
                again.run_if(in_state(Phase::Lost).or_else(in_state(Phase::Cleared))),
                // Both are asked every frame (`or_eager`): each remembers when it last looked.
                labels.run_if(resource_exists_and_changed::<Game>.or_eager(state_changed::<Phase>)),
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}
```

- `Ps2Plugin` is the engine: the screen, the controller, the sound, the drawing. Every
  game adds it ([Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console)).
  `StatesPlugin` is Bevy's own, and makes states work.
- `ClearColor(NIGHT)` is the colour the screen is wiped with before each frame: the dark
  blue night behind everything.
- `init_state::<Phase>()` starts the state at its default value, `Phase::Serve`.
- `run_if(in_state(..))` ties a system to a phase. `fly` does not ask whether the game is
  lost: it is simply not run then ([Update systems](../lifecycle/update.md)).
- `OnExit(Phase::Lost)` is a schedule: its systems run once, when that phase is left. Both
  ends of a game have `new_game` there, so a new game is set up however the old one ended.
- `.chain()` is the important word. Without it Bevy may run these systems in any order.
  With it they run one after the other: read the controller, *then* move, *then* write
  the score. The player's press is acted on in the frame it is made
  ([Schedules: when a system runs](../bevy-in-brief.md#schedules-when-a-system-runs)).
- `checks` is in `First`, a schedule that runs before `Update`. So at frame 300 it sees
  the game exactly as frame 299 left it and as the screen shows it.

### The phase, the score and the player's wish

From `examples/bricks/src/lib.rs`, lines 113-138:

```rust
/// What the game is doing: its state machine. A change asked for with
/// `NextState<Phase>` is made at the start of the next frame.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Phase {
    /// The ball rides on the bat until it is served.
    #[default]
    Serve,
    Play,
    Lost,
    Cleared,
}

/// The score.
#[derive(Resource)]
struct Game {
    score: u32,
    lives: u32,
    broken: u32,
    /// Half the height of the screen: 256 on a PAL console, 224 on an NTSC one.
    half_height: f32,
}

#[derive(Resource)]
struct Sounds {
    rows: [SoundId; 6],
    bat: SoundId,
```

From `examples/bricks/src/lib.rs`, lines 84-91:

```rust
/// What the player (or the script) asks of the bat this frame.
#[derive(Component, Default)]
struct Wish {
    /// −1 (left) to 1 (right).
    steer: f32,
    serve: bool,
    again: bool,
}

```

Three kinds of data, in three places:

- **`Phase` is a state.** There is one for the whole game, and systems and schedules can
  hang on it.
- **`Game` is a resource** ([Resources](../bevy-in-brief.md#resources)): the score is one
  thing too, but nothing needs to run only "in" a score.
- **`Wish` is a component on the bat.** It is what is *wanted*: it is emptied and filled
  again every frame. The systems that move things read the wish and cannot tell whether a
  person or a script wrote it. That is the whole trick behind a game that can test itself.
  It is on the bat, and not in a resource, because it is the bat that is steered: a second
  bat would bring its own wish. The engine's `MoveIntent` does the same for a character
  ([Characters moved by intent](../characters/intent.md)).

`half_height` is kept because the screen is 512 pixels high on a PAL television and 448
on an NTSC one. The game asks once and places the ceiling, the bat and the texts from
that number, so it fits both ([the rules of 2D](../2d.md#the-rules-of-2d-in-one-place)).

### `setup`: buttons, sounds, walls, lanterns, bat, ball, text

First the buttons. The game never asks for a button again after these lines; it asks for
`STEER`, `SERVE` and `AGAIN`:

From `examples/bricks/src/lib.rs`, lines 178-184:

```rust
    actions.bind(STEER, Binding::Axis(GamepadAxis::LeftStickX));
    actions.bind(
        STEER,
        Binding::Pair(GamepadButton::DPadLeft, GamepadButton::DPadRight),
    );
    actions.bind(SERVE, Binding::Button(GamepadButton::South));
    actions.bind(AGAIN, Binding::Button(GamepadButton::Start));
```

An action may have several bindings, and the one pushed furthest counts. So the d-pad,
which is always all or nothing, wins over a worn stick that rests a little beside its
centre ([An action map](../input/more.md#an-action-map)).

Then the sounds:

From `examples/bricks/src/lib.rs`, lines 193-200:

```rust
    // Higher rows sound higher: a scale from the bottom row up.
    let pitches = [784, 659, 587, 523, 440, 392];
    commands.insert_resource(Sounds {
        rows: pitches.map(|hz| audio.add(Sound::tone(hz, 70, 170))),
        bat: audio.add(Sound::tone(196, 60, 200)),
        wall: audio.add(Sound::tone(294, 30, 120)),
        lost: audio.add(Sound::noise(350, 200)),
    });
```

`Sound::tone(hz, milliseconds, volume)` computes a steady note; `Sound::noise` a hiss.
`audio.add` stores the sound and gives back a small number, a `SoundId`, which is what
`audio.play` wants later. The ids are kept in the `Sounds` resource so that `fly` can
find them ([Sounds made in code](../audio.md#sounds-made-in-code)).

The frame around the field is three more quads, spawned through a small closure;
[A bundle from a closure](../2d.md#a-bundle-from-a-closure) quotes and explains those
lines. Then the wall of lanterns, which has a function of its own because every new game
builds it again:

From `examples/bricks/src/lib.rs`, lines 263-281:

```rust
/// Hangs the lanterns: rows of ten and nine in turn, each row in the gaps of the last.
fn build_wall(commands: &mut Commands, half_height: f32) {
    let pitch = BRICK + GAP;
    for (row, color) in ROWS.into_iter().enumerate() {
        let count = COLUMNS - row % 2;
        let left = -(count as f32 - 1.0) / 2.0 * pitch.x;
        for column in 0..count {
            commands.spawn((
                Brick { row },
                Quad { size: BRICK, color },
                Transform::from_xyz(
                    left + column as f32 * pitch.x,
                    ceiling(half_height) - 30.0 - row as f32 * pitch.y,
                    0.0,
                ),
            ));
        }
    }
}
```

- `pitch` is the distance from one lantern to the next: its size plus the gap, 56 pixels
  across and 26 down.
- `row % 2` is 0 for the even rows and 1 for the odd ones, so the rows have ten and nine
  lanterns in turn: 3 × 10 + 3 × 9 = 57, the constant `LANTERNS`.
- `left` centres a row on the middle of the screen, whatever its count, which is what
  puts the rows of nine in the gaps of the rows of ten.
- Each lantern is one entity with three components: `Brick` (so the game can find it, and
  knows its row), `Quad` (so it is drawn) and `Transform` (where its middle is). A `Quad`
  is centred on its entity ([Rectangles](../2d.md#rectangles)).

The bat is spawned the same way, with three more components:

From `examples/bricks/src/lib.rs`, lines 215-225:

```rust
    // The bat is the player's: its actions are those of the controller in port 1.
    commands.spawn((
        Bat,
        PlayerInput(Port::ONE),
        Wish::default(),
        Quad {
            size: BAT_SIZE,
            color: BAT,
        },
        Transform::from_xyz(0.0, bat_height(half_height), 1.0),
    ));
```

`PlayerInput(Port::ONE)` says that this entity is driven by the controller in port 1. The
engine then keeps an `ActionState` on the bat, filled every frame from the bindings above
([Input as a component](../input/more.md#input-as-a-component-actionstate)). The ball has
`Ball` and a velocity of zero. Bat and ball are on layers 1 and 2 (the third number of
`Transform::from_xyz`; a higher one is drawn on top). The three texts are on layer 3:

From `examples/bricks/src/lib.rs`, lines 237-242:

```rust
    let top = half_height - 18.0;
    commands.spawn((
        Label::Score,
        Text::new("SCORE 0000", 2, BAT),
        Transform::from_xyz(-200.0, top, 3.0),
    ));
```

`Text::new(words, size, colour)`: size 2 means every pixel of the built-in font is drawn
2 by 2, letters 16 pixels high ([Text](../2d/text.md#the-smallest-text)). The `Label`
component beside it is how `labels` will know which text this is.

### `control`: from the controller, or the script, to a `Wish`

From `examples/bricks/src/lib.rs`, lines 292-306:

```rust
    *wish = Wish::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: serve at once, and keep the bat under the ball. A little to one
        // side, changing every second, so that the ball leaves at different angles.
        let Ok(ball) = balls.single() else {
            return;
        };
        let aim = ball.translation.x + ((stats.frame / 50) % 3) as f32 * 16.0 - 16.0;
        wish.steer = ((aim - bat.translation.x) / 8.0).clamp(-1.0, 1.0);
        wish.serve = stats.frame > 10;
        return;
    }
    wish.steer = actions.value(STEER).clamp(-1.0, 1.0);
    wish.serve = actions.just_pressed(SERVE);
    wish.again = actions.just_pressed(AGAIN);
```

`bat`, `actions` and `wish` are three components of the one entity with `Bat`, from the
query `Query<(&Transform, &ActionState, &mut Wish), With<Bat>>`. The first line empties the wish. Then one of two halves fills it.

**The script** runs while `self_play()` is true (a test, a console, or after F1) and the
frame is 300 or earlier. It needs no recording: it looks where the ball is and steers the
bat towards it, as a player would. The aim is 16 pixels left of the ball, under it, or 16
pixels right, changing every 50 frames; that makes the ball leave the bat at different
angles, so the script does not play the same rally for ever. `stats.frame` is the engine's
frame counter, from the `FrameStats` resource.

**The player's half** is three lines, because the bindings did the work. `value(STEER)`
runs from −1 to 1. `just_pressed` is true only in the frame an action's button goes down,
so holding ✕ serves once ([The controller](../input.md#the-controller)). There is no
"is a controller plugged in?" here: with none, the actions are at rest.

### `steer` and `serve`: the bat, and the ball on it

`steer` runs in every phase, so the bat also moves before the serve and after the end:

From `examples/bricks/src/lib.rs`, lines 309-316:

```rust
/// Moves the bat, in every phase.
fn steer(time: Res<Time>, mut bats: Query<(&Wish, &mut Transform), With<Bat>>) {
    // A long frame (a memory card write, say) must not throw the bat across the field.
    let dt = time.delta_secs().min(0.05);
    let reach = HALF_WIDTH - BAT_SIZE.x / 2.0;
    for (wish, mut bat) in &mut bats {
        bat.translation.x = (bat.translation.x + wish.steer * BAT_SPEED * dt).clamp(-reach, reach);
    }
```

`dt` is the time since the last frame, in seconds. Everything that moves is multiplied by
it, so the bat covers 420 pixels a second on a 50 Hz television and on a 60 Hz one alike.
The `.min(0.05)` says that a frame never counts as more than a twentieth of a second: if
the machine stalls, the game slows for a moment instead of moving everything a long way
at once. `clamp` keeps the bat between the side walls.

While the ball waits to be served, `serve` puts it on top of the bat each frame:

From `examples/bricks/src/lib.rs`, lines 328-335:

```rust
    at.translation.x = bat.translation.x;
    at.translation.y = bat.translation.y + (BAT_SIZE.y + BALL_SIZE) / 2.0;
    if wish.serve {
        ball.velocity = Vec2::new(0.45, 1.0).normalize() * BALL_SPEED;
        // From the next frame on `fly` runs, and this system no longer does.
        next.set(Phase::Play);
    }
}
```

A serve gives the ball a velocity: up and a little to the right, at `BALL_SPEED` pixels
a second. `normalize()` makes the direction one unit long, so that the speed is exactly
the constant whatever the direction. `next.set(Phase::Play)` asks for the next phase. Bevy
makes the change just before the next frame's `Update`, so `serve` and `fly` never run
in the same frame.

### `fly`: the ball and what it hits

`fly` is the game, and runs only in `Phase::Play`. The ball's next place `p` is worked out
first and corrected before it is stored. The walls and the ceiling turn one part of the
velocity round:

From `examples/bricks/src/lib.rs`, lines 373-381:

```rust
    let mut p = at.translation.truncate() + ball.velocity * dt;
    let half_ball = BALL_SIZE / 2.0;
    // The side walls and the ceiling send the ball back.
    let side = HALF_WIDTH - half_ball;
    if p.x.abs() > side {
        p.x = p.x.clamp(-side, side);
        ball.velocity.x = -ball.velocity.x;
        audio.play(sounds.wall, 200);
    }
```

There is no collision library at work here. The walls are drawn as quads, but the ball
bounces off a *number*: `HALF_WIDTH`. In a game this small that is the simplest thing that
works. `audio.play(sound, volume)` starts a sound, volume 0 to 255
([Sound effects](../audio.md#sound-effects)).

The bat does more than turn the ball round. Where the ball lands on it decides where the
ball goes, which is how the player aims:

From `examples/bricks/src/lib.rs`, lines 388-398:

```rust
    // The bat sends it up again, more to the side the further from the middle it lands.
    let bat_at = bat.translation.truncate();
    let over_bat = (p.x - bat_at.x).abs() < (BAT_SIZE.x + BALL_SIZE) / 2.0;
    if ball.velocity.y < 0.0 && over_bat && (p.y - bat_at.y).abs() < (BAT_SIZE.y + BALL_SIZE) / 2.0
    {
        let off_centre = ((p.x - bat_at.x) / (BAT_SIZE.x / 2.0)).clamp(-1.0, 1.0);
        let speed = ball.velocity.length();
        ball.velocity = Vec2::new(off_centre * 0.9, 1.0).normalize() * speed;
        p.y = bat_at.y + (BAT_SIZE.y + BALL_SIZE) / 2.0;
        audio.play(sounds.bat, 255);
    }
```

Two rectangles overlap when their middles are closer than half their sizes added, across
and down. `off_centre` is −1 at the bat's left end, 0 in its middle and 1 at its right
end; the new direction leans that way. The test `ball.velocity.y < 0.0` (the ball is
coming down) stops a ball that has just been hit from being hit again in the next frame.

The lanterns use the same overlap test, once for each lantern:

From `examples/bricks/src/lib.rs`, lines 399-424:

```rust
    // One lantern a frame: the first one the ball overlaps. It leaves by the side it
    // entered the least far.
    for (entity, brick_at, brick) in &bricks {
        let apart = p - brick_at.translation.truncate();
        let overlap = (BRICK + Vec2::splat(BALL_SIZE)) / 2.0 - apart.abs();
        if overlap.x <= 0.0 || overlap.y <= 0.0 {
            continue;
        }
        if overlap.x < overlap.y {
            ball.velocity.x = ball.velocity.x.abs() * apart.x.signum();
        } else {
            ball.velocity.y = ball.velocity.y.abs() * apart.y.signum();
        }
        commands.entity(entity).despawn();
        game.broken += 1;
        game.score += 10;
        // Every lantern makes the ball a little faster.
        let speed = (ball.velocity.length() + 3.0).min(BALL_SPEED_MAX);
        ball.velocity = ball.velocity.normalize() * speed;
        audio.play(sounds.rows[brick.row], 220);
        if game.broken == LANTERNS {
            next.set(Phase::Cleared);
        }
        break;
    }
    // Past the bat: a life is gone.
```

- `&bricks` is a query: every entity that has a `Transform` and a `Brick`
  ([Systems and queries](../bevy-in-brief.md#systems-and-queries)). With at most 57 of
  them, asking each one every frame costs next to nothing.
- `overlap` is how far the ball is inside the lantern, across and down. The smaller of
  the two tells which side it came in by: a ball that is 1 pixel in from the side and 8
  from below came from the side, and goes back sideways.
- `commands.entity(entity).despawn()` removes the lantern. Commands are carried out when
  the system has finished ([Entities and commands](../bevy-in-brief.md#entities-and-commands)),
  which is why `game.broken` is counted here and not by counting entities.
- The ball gains 3 pixels a second for each lantern, up to `BALL_SPEED_MAX`: the game
  gets harder as it goes.
- `break` ends the loop at the first hit: one lantern a frame.

Last, a ball below the bottom of the screen is lost:

From `examples/bricks/src/lib.rs`, lines 424-434:

```rust
    // Past the bat: a life is gone.
    if p.y < -game.half_height {
        audio.play(sounds.lost, 255);
        game.lives -= 1;
        ball.velocity = Vec2::ZERO;
        next.set(if game.lives == 0 {
            Phase::Lost
        } else {
            Phase::Serve
        });
    }
```

With a life left the next phase is `Serve`, and `serve` puts the ball back on the bat.

### `again` and `new_game`: starting over

From `examples/bricks/src/lib.rs`, lines 337-352:

```rust
/// [`Phase::Lost`] and [`Phase::Cleared`]: START leaves the phase, and leaving it sets
/// up a new game ([`new_game`]).
fn again(bats: Query<&Wish, With<Bat>>, mut next: ResMut<NextState<Phase>>) {
    if bats.iter().any(|wish| wish.again) {
        next.set(Phase::Serve);
    }
}

/// Runs when a game that is over is left: the wall is hung again and the score is 0.
fn new_game(mut commands: Commands, mut game: ResMut<Game>, bricks: Query<Entity, With<Brick>>) {
    for brick in &bricks {
        commands.entity(brick).despawn();
    }
    build_wall(&mut commands, game.half_height);
    (game.score, game.lives, game.broken) = (0, LIVES, 0);
}
```

`again` runs only when a game is over, and does one thing: it asks for `Phase::Serve`.
Leaving the old phase runs `new_game` (`OnExit`, in `main`), which takes away what still
hangs, hangs all 57 and sets the score back. Splitting it so means that whatever ends a
lost game, a button today or a menu tomorrow, the new game is always set up.

### `labels`: text that is written only when it changes

From `examples/bricks/src/lib.rs`, lines 439-452:

```rust
/// Rewrites the text. Runs when what it shows has changed: the score or the phase.
fn labels(game: Res<Game>, phase: Res<State<Phase>>, mut labels: Query<(&Label, &mut Text)>) {
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Score => format!("SCORE {:04}", game.score),
            Label::Lives => format!("LIVES {}", game.lives),
            Label::Message => match phase.get() {
                Phase::Serve => "X: SERVE".into(),
                Phase::Play => "".into(),
                Phase::Lost => "THE NIGHT WINS - START: AGAIN".into(),
                Phase::Cleared => "ALL LIGHTS OUT - START: AGAIN".into(),
            },
        };
    }
```

`format!` makes a new piece of text, and that takes memory from the heap. Doing it every
frame for words that have not changed is waste on a console. So `main` runs `labels` only
when `resource_exists_and_changed::<Game>` or `state_changed::<Phase>` says yes: Bevy
knows whether anything wrote to a resource since the system last looked
([Changing the words](../2d/text.md#changing-the-words)). The two are joined with
`or_eager`, which asks both every frame; `or_else` would leave the second unasked when the
first says yes, and it would then answer for an old change later. `{:04}` writes the
score with four digits, `0020`. The message is the game's only "screen": an empty text
while playing, a line of words otherwise.

### `checks`: the game looks at itself

`checks` runs in every frame and does nothing except at frame 300 of a run that plays by
itself. Then it reads the `Game` and the phase, counts the lanterns, reads two pixels of the screen and
prints one line for each check. The next section lists them. `t.report()` at its end
prints the totals, which is what `./x pc bricks --test` waits for; the game then goes on
with the bat in your hands. The chapter [Testing a game](../testing.md) explains `Checks`.

## What it checks

7 checks in a run on a PC (`./x pc bricks --test`); the program prints each with `ok` or
`FAIL`:

- the script knocks lanterns down
- every lantern is either standing or counted
- ten points a lantern
- the script never lets the ball past
- the ball is inside the field and moving
- everything is drawn
- the frame around the field is on screen

The source has 8 `.check(` calls: the eighth, "a frame's work fits the frame", runs only
on a console, where times mean something.

What they prove, by group:

- **The game was played.** "The script knocks lanterns down" wants at least 2 lanterns
  out by frame 300; "the script never lets the ball past" wants all three lives and the
  phase `Play`. Together they show that the serve, the bat and the bounce all work,
  because a ball that is never served, or falls through the bat, fails one of them.
- **The books balance.** "Every lantern is either standing or counted" compares the
  lanterns still in the world plus `game.broken` with 57: no lantern was removed twice or
  without being counted. "Ten points a lantern" compares the score with the count.
- **The ball is sane.** Inside the side walls and the screen's height, and its speed
  between `BALL_SPEED` and `BALL_SPEED_MAX`. It does not look at the ceiling, so a ball
  above the ceiling but on the screen would pass.
- **"Everything is drawn"** compares the engine's own count of what it drew
  (`FrameStats`) with what should be there: 3 walls, the bat, the ball and the standing
  lanterns as quads, and 3 texts. It proves that the entities reached the drawing. It
  does not look at the picture, and an empty text counts as a text.
- **"The frame around the field is on screen"** does look at the picture, at two pixels:
  one on the left wall, one in the night beside it. It proves that quads end up where
  their `Transform` says. It proves nothing about the lanterns or the text.
- **"A frame's work fits the frame"** (console only) wants the frame's work done in less
  than one television frame: 20 000 microseconds on PAL, 16 667 on NTSC.

The game runs on the real clock, so two runs are not the same to the pixel: the script
may have 3 lanterns down in one run and 4 in the next. The checks are written so that
this does not matter.

## Ideas to change

Each change is one edit in `examples/bricks/src/lib.rs`. Try it with `./x pc bricks --run`
(press F1 to watch the script play it) and `./x pc bricks --test`; put the file back with
`git checkout examples/bricks`.

In an unchanged run the script had 3 lanterns down at frame 300 (score 30).

| Change | What happens | How it was verified |
|---|---|---|
| A slower ball: `const BALL_SPEED: f32 = 300.0;` becomes `200.0` | The ball takes longer over each crossing; the script has 2 lanterns down at frame 300 | Run: all 7 checks pass (the speed check reads the constant) |
| A small bat: `Vec2::new(84.0, 12.0)` in `BAT_SIZE` becomes `Vec2::new(30.0, 12.0)` | The bat is a third as wide. The script still returns every ball: it aims at most 16 pixels beside the ball, and a 30 pixel bat reaches 20 | Run: all 7 checks pass, 3 lanterns down |
| A narrower wall: `const COLUMNS: usize = 10;` becomes `8` | Rows of 8 and 7 lanterns, 45 in all, with room at both sides | Run: "every lantern is either standing or counted" fails (42 standing and 3 counted are not 57); the other 6 pass. `LANTERNS` is not worked out from `COLUMNS`: set it to 45 as well |
| More points: `game.score += 10;` becomes `game.score += 25;` | The score climbs by 25: `SCORE 0075` after three lanterns | Run: "ten points a lantern" fails; the other 6 pass |
| A script that never serves: `wish.serve = stats.frame > 10;` becomes `wish.serve = false;` | With F1 the ball rides on the bat and nothing happens. Without F1 nothing changes: your ✕ still serves | Run: 3 checks fail ("the script knocks lanterns down", "the script never lets the ball past", "the ball is inside the field and moving"); 4 pass |
| No `labels`: delete the line that begins `labels.run_if(` from the `Update` systems | The game plays as before, but the texts keep what `setup` gave them: `SCORE 0000`, `LIVES 3`, and no message, not even `X: SERVE` | Run: all 7 checks pass. No check reads the words on the screen |
| Several lanterns a frame: delete the `break;` at the end of the loop over the lanterns | Every lantern the ball overlaps in a frame goes out, not only the first (the rows are 6 pixels apart and the ball is 10 wide, so it can touch two rows) | Run: all 7 checks pass, and the first 300 frames are the same (3 lanterns down): the ball never overlapped two at once |
| One life: `const LIVES: u32 = 3;` becomes `1` | `LIVES 1` from the first frame, and the first ball past the bat ends the game with `THE NIGHT WINS` | Run: all 7 checks pass and the program prints `lives 1` (the script never misses). The end itself was not played: `fly` takes a life and asks for `Phase::Lost` at 0 |
| The ball never leaves the bat: `serve.run_if(in_state(Phase::Serve)),` becomes `serve,` | You serve, and nothing happens: `fly` moves the ball, and `serve`, which now runs in every phase, puts it back on the bat in the next frame. It is the condition that ends a system's work | Run: "the script knocks lanterns down" fails; the other 6 pass (the ball has a speed, so "the ball is inside the field and moving" is content) |
| A bat that is nobody's: delete `PlayerInput(Port::ONE),` from the bat in `setup` | The keys and the controller do nothing, and the script does nothing either: without `PlayerInput` the bat has no `ActionState`, and `control` finds no bat to write a `Wish` for | Run: 3 checks fail, the same three as for a script that never serves; 4 pass |
| Low rows sound high: turn the list `[784, 659, 587, 523, 440, 392]` round | The top row plays the lowest note | Not run: `setup` gives the notes to the rows in this order, `fly` picks `sounds.rows[brick.row]`; no check listens |
| A livelier bat: `off_centre * 0.9` becomes `off_centre * 2.0` | A ball that lands near an end of the bat leaves much flatter, up to about 63 degrees from straight up instead of 42 | Not run: the line in `fly` that sets the ball's direction after the bat |

## Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 204 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 240 |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 173; `Sound` at line 196; `SoundId` at line 137 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 146 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 285 |
| [The controller](../input.md#the-controller) | `GamepadButton` at `src/lib.rs` line 181 |
| [A second controller](../input/more.md#a-second-controller) | `Port` at `src/lib.rs` line 218 |
| [An action map](../input/more.md#an-action-map) | `Actions` at `src/lib.rs` line 174; `Action` at line 77; `Binding` at line 178 |
| [Input as a component: ActionState](../input/more.md#input-as-a-component-actionstate) | `ActionState` at `src/lib.rs` line 287; `PlayerInput` at line 218 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 293 |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 348 |
| [States](../lifecycle/states.md) | `OnExit` at `src/lib.rs` line 151; `NextState` at line 323 |
| [Update systems](../lifecycle/update.md) | `run_if` at `src/lib.rs` line 158 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 468 |
- **Engine types:** [`Action`](../reference.md#action),
  [`ActionState`](../reference.md#actionstate), [`Actions`](../reference.md#actions),
  [`Audio`](../reference.md#audio), [`Binding`](../reference.md#binding),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`PlayerInput`](../reference.md#playerinput), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Sound`](../reference.md#sound), [`SoundId`](../reference.md#soundid),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2.

## Files

`examples/bricks/src/lib.rs` is the game; `examples/bricks/src/main.rs` starts it on a
PC; `examples/bricks/Cargo.toml` names it. There is no `assets/` folder.

## See also

- [Bevy in brief](../bevy-in-brief.md): entities, components, systems and resources, and
  a game of the same size to type in yourself.
- [2D games](../2d.md): quads, layers and where (0, 0) is.
- [Text](../2d/text.md) and [Sound and music](../audio.md#sounds-made-in-code).
- [Input](../input.md), and
  [games that play by themselves](../input/more.md#games-that-play-by-themselves).
- [Testing a game](../testing.md): how checks such as these are written.
- [`forage`](forage.md): the next game to read, the same shape with pictures added.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
