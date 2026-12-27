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

- one **resource** for the state of play (score, lives, which phase the game is in);
- one **system** that turns the controller into what the player wants this frame;
- one system that moves things and settles what touches what;
- one system that keeps the text on the screen up to date;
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
| D-pad left and right | Left and right arrow keys | The same; read when the stick is near its middle |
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
| `examples/bricks/Cargo.toml` | The package: its name, and the crates it uses (the engine `bevy_ps2`, the two crates under it, and six parts of Bevy) |
| `examples/bricks/src/main.rs` | Four lines for the PC: they call the library. The console and the web start the library directly |
| `examples/bricks/src/lib.rs` | The game, 461 lines |

What `lib.rs` holds, top to bottom:

| Kind | Name | What it is for |
|---|---|---|
| Constants | `NIGHT`, `FRAME`, `BAT`, `BALL`, `ROWS` | The colours |
| Constants | `COLUMNS`, `LANTERNS`, `BRICK`, `GAP`, `HALF_WIDTH`, `BAT_SIZE`, `BALL_SIZE` | Sizes, in pixels, and how many lanterns |
| Constants | `BAT_SPEED`, `BALL_SPEED`, `BALL_SPEED_MAX`, `LIVES`, `CHECK_FRAME` | Speeds in pixels a second, lives, and the frame the checks run at |
| Component | `Bat`, `Ball { velocity }`, `Brick { row }` | Mark the entities the game moves or removes |
| Component | `Label` (`Score`, `Lives`, `Message`) | Says which of the three lines of text an entity is |
| Resource | `Game { phase, score, lives, broken, half_height }` | The state of play |
| Resource | `Intent { steer, serve, restart }` | What the player, or the script, asks for this frame |
| Resource | `Sounds` | The numbers of the nine sounds |

The game has no Bevy `States`. Its four screens are the four values of a plain enum kept
in the `Game` resource, and one `match` in `play` decides what a frame does:

```text
          ✕                    the last lantern
 Serve ------> Play ---------------------------------> Cleared
   ^             |                                        |
   |  lives left |  ball past the bat                     | START
   +-------------+                                        |
                 |  no life left                          v
                 +-------------> Lost ----- START ----> Serve (a new wall)
```

The systems, in the order they run in a frame:

| When | System | What it does |
|---|---|---|
| Once, at start (`Startup`) | `setup` | Makes the sounds, the walls, the lanterns, the bat, the ball and the three texts |
| First in every frame (`First`) | `checks` | At frame 300 of a run that plays by itself: looks at the game and prints `ok` or `FAIL` |
| Every frame (`Update`), 1st | `control` | Controller or script → `Intent` |
| Every frame, 2nd | `play` | Moves the bat and the ball; walls, bat, lanterns, a lost ball |
| Every frame, 3rd | `labels` | Rewrites the three texts when `Game` changed |

Now the code, in that order.

### The app

From `examples/bricks/src/lib.rs`, lines 125-135:

```rust
fn main() {
    println!("bricks");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(NIGHT))
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, play, labels).chain())
        .add_systems(First, checks)
        .run();
}
```

- `Ps2Plugin` is the engine: the screen, the controller, the sound, the drawing. Every
  game adds it ([Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console)).
- `ClearColor(NIGHT)` is the colour the screen is wiped with before each frame: the dark
  blue night behind everything.
- `init_resource::<Intent>()` puts an empty `Intent` in the world, so that the systems
  that ask for it find one in the very first frame.
- `.chain()` is the important word. Without it Bevy may run `control`, `play` and
  `labels` in any order. With it they run one after the other: read the controller,
  *then* move, *then* write the score. The player's press is acted on in the frame it is
  made ([Schedules: when a system runs](../bevy-in-brief.md#schedules-when-a-system-runs)).
- `checks` is in `First`, a schedule that runs before `Update`. So at frame 300 it sees
  the game exactly as frame 299 left it and as the screen shows it.

### The state of play, and the player's wish

From `examples/bricks/src/lib.rs`, lines 88-115:

```rust
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// The ball rides on the bat until it is served.
    Serve,
    Play,
    Lost,
    Cleared,
}

/// The state of play.
#[derive(Resource)]
struct Game {
    phase: Phase,
    score: u32,
    lives: u32,
    broken: u32,
    /// Half the height of the screen: 256 on a PAL console, 224 on an NTSC one.
    half_height: f32,
}

/// What the player (or the script) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    /// −1 (left) to 1 (right).
    steer: f32,
    serve: bool,
    restart: bool,
}
```

Two resources ([Resources](../bevy-in-brief.md#resources)), and a split worth copying.
`Game` is what *is*: it lasts from frame to frame. `Intent` is what is *wanted*: it is
emptied and filled again every frame. Because `play` reads only the `Intent`, it does not
care whether a person or a script filled it in. That is the whole trick behind a game
that can test itself.

`half_height` is kept because the screen is 512 pixels high on a PAL television and 448
on an NTSC one. The game asks once and places the ceiling, the bat and the texts from
that number, so it fits both ([the rules of 2D](../2d.md#the-rules-of-2d-in-one-place)).

### `setup`: sounds, walls, lanterns, bat, ball, text

From `examples/bricks/src/lib.rs`, lines 146-153:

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
`audio.play` wants later. The ids are kept in the `Sounds` resource so that `play` can
find them ([Sounds made in code](../audio.md#sounds-made-in-code)).

The frame around the field is three more quads, spawned through a small closure;
[A bundle from a closure](../2d.md#a-bundle-from-a-closure) quotes and explains those
lines. Then the wall of lanterns, which has a function of its own because START builds it
again:

From `examples/bricks/src/lib.rs`, lines 213-231:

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

The bat and the ball are spawned the same way, with `Bat` and `Ball` in place of `Brick`,
on layers 1 and 2 (the third number of `Transform::from_xyz`; a higher one is drawn on
top). The three texts are on layer 3:

From `examples/bricks/src/lib.rs`, lines 187-192:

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

### `control`: from the controller, or the script, to an `Intent`

From `examples/bricks/src/lib.rs`, lines 241-263:

```rust
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: serve at once, and keep the bat under the ball. A little to one
        // side, changing every second, so that the ball leaves at different angles.
        let (Ok(bat), Ok(ball)) = (bats.single(), balls.single()) else {
            return;
        };
        let aim = ball.translation.x + ((stats.frame / 50) % 3) as f32 * 16.0 - 16.0;
        intent.steer = ((aim - bat.translation.x) / 8.0).clamp(-1.0, 1.0);
        intent.serve = stats.frame > 10;
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut steer = gamepad.left_stick().x;
    if steer.abs() < 0.2 {
        steer = gamepad.dpad().x; // a worn stick never rests exactly at the centre
    }
    intent.steer = steer.clamp(-1.0, 1.0);
    intent.serve = gamepad.just_pressed(GamepadButton::South);
    intent.restart = gamepad.just_pressed(GamepadButton::Start);
}
```

The first line empties the wish. Then one of two halves fills it.

**The script** runs while `self_play()` is true (a test, a console, or after F1) and the
frame is 300 or earlier. It needs no recording: it looks where the ball is and steers the
bat towards it, as a player would. The aim is 16 pixels left of the ball, under it, or 16
pixels right, changing every 50 frames; that makes the ball leave the bat at different
angles, so the script does not play the same rally for ever. `stats.frame` is the engine's
frame counter, from the `FrameStats` resource.

**The player's half** reads the first controller. `left_stick().x` runs from −1 to 1. A
stick that has seen use does not rest at exactly 0, so anything under 0.2 counts as
"not touched", and then the d-pad is asked instead. `just_pressed` is true only in the
frame a button goes down, so holding ✕ serves once
([The controller](../input.md#the-controller)). `GamepadButton::South` is ✕ and
`Start` is START; on a keyboard they are Space and Enter.

### `play`: the bat, the ball and what it hits

`play` is the game. It begins by moving the bat, in every phase:

From `examples/bricks/src/lib.rs`, lines 281-284:

```rust
    // A long frame (a memory card write, say) must not throw the ball through a wall.
    let dt = time.delta_secs().min(0.05);
    let reach = HALF_WIDTH - BAT_SIZE.x / 2.0;
    bat.translation.x = (bat.translation.x + intent.steer * BAT_SPEED * dt).clamp(-reach, reach);
```

`dt` is the time since the last frame, in seconds. Everything that moves is multiplied by
it, so the bat covers 420 pixels a second on a 50 Hz television and on a 60 Hz one alike.
The `.min(0.05)` says that a frame never counts as more than a twentieth of a second: if
the machine stalls, the game slows for a moment instead of moving the ball 200 pixels at
once, through a wall. `clamp` keeps the bat between the side walls.

Then the phases. While the ball waits to be served it is simply put on top of the bat
each frame:

From `examples/bricks/src/lib.rs`, lines 287-295:

```rust
        Phase::Serve => {
            at.translation.x = bat.translation.x;
            at.translation.y = bat.translation.y + (BAT_SIZE.y + BALL_SIZE) / 2.0;
            if intent.serve {
                ball.velocity = Vec2::new(0.45, 1.0).normalize() * BALL_SPEED;
                game.phase = Phase::Play;
            }
            return;
        }
```

A serve gives the ball a velocity: up and a little to the right, at `BALL_SPEED` pixels
a second. `normalize()` makes the direction one unit long, so that the speed is exactly
the constant whatever the direction.

In `Phase::Play` the ball's next place `p` is worked out first and corrected before it is
stored. The walls and the ceiling turn one part of the velocity round:

From `examples/bricks/src/lib.rs`, lines 316-324:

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

From `examples/bricks/src/lib.rs`, lines 331-341:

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

From `examples/bricks/src/lib.rs`, lines 342-366:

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
            game.phase = Phase::Cleared;
        }
        break;
    }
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

Last, a ball below the bottom of the screen is lost: a life goes, the ball stops, and the
phase becomes `Serve` again, or `Lost` when no life is left. In `Lost` and `Cleared` only
START does anything: it despawns every lantern that still stands, calls `build_wall` and
puts a fresh `Game` in place.

### `labels`: text that is written only when it changes

From `examples/bricks/src/lib.rs`, lines 383-399:

```rust
fn labels(game: Res<Game>, mut labels: Query<(&Label, &mut Text)>) {
    if !game.is_changed() {
        return;
    }
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Score => format!("SCORE {:04}", game.score),
            Label::Lives => format!("LIVES {}", game.lives),
            Label::Message => match game.phase {
                Phase::Serve => "X: SERVE".into(),
                Phase::Play => "".into(),
                Phase::Lost => "THE NIGHT WINS - START: AGAIN".into(),
                Phase::Cleared => "ALL LIGHTS OUT - START: AGAIN".into(),
            },
        };
    }
}
```

`format!` makes a new piece of text, and that takes memory from the heap. Doing it every
frame for words that have not changed is waste on a console. Bevy knows whether anything
wrote to the `Game` resource since this system last ran; `is_changed()` asks, and the
system leaves at once when the answer is no
([Changing the words](../2d/text.md#changing-the-words)). `{:04}` writes the score with
four digits, `0020`. The message is the game's only "screen": an empty text while playing,
a line of words otherwise.

### `checks`: the game looks at itself

`checks` runs in every frame and does nothing except at frame 300 of a run that plays by
itself. Then it reads the `Game`, counts the lanterns, reads two pixels of the screen and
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

In an unchanged run of mine the script had 3 lanterns down at frame 300 (score 30).

| Change | What happens | How it was verified |
|---|---|---|
| A slower ball: `const BALL_SPEED: f32 = 300.0;` becomes `200.0` | The ball takes longer over each crossing; the script has 2 lanterns down at frame 300 | Run: all 7 checks pass (the speed check reads the constant) |
| A small bat: `Vec2::new(84.0, 12.0)` in `BAT_SIZE` becomes `Vec2::new(30.0, 12.0)` | The bat is a third as wide. The script still returns every ball: it aims at most 16 pixels beside the ball, and a 30 pixel bat reaches 20 | Run: all 7 checks pass, 3 lanterns down |
| A narrower wall: `const COLUMNS: usize = 10;` becomes `8` | Rows of 8 and 7 lanterns, 45 in all, with room at both sides | Run: "every lantern is either standing or counted" fails (42 standing and 3 counted are not 57); the other 6 pass. `LANTERNS` is not worked out from `COLUMNS`: set it to 45 as well |
| More points: `game.score += 10;` becomes `game.score += 25;` | The score climbs by 25: `SCORE 0075` after three lanterns | Run: "ten points a lantern" fails; the other 6 pass |
| A script that never serves: `intent.serve = stats.frame > 10;` becomes `intent.serve = false;` | With F1 the ball rides on the bat and nothing happens. Without F1 nothing changes: your ✕ still serves | Run: 3 checks fail ("the script knocks lanterns down", "the script never lets the ball past", "the ball is inside the field and moving"); 4 pass |
| No `labels`: `(control, play, labels).chain()` becomes `(control, play).chain()` | The game plays as before, but the texts keep what `setup` gave them: `SCORE 0000`, `LIVES 3`, and no message, not even `X: SERVE` | Run: all 7 checks pass. No check reads the words on the screen |
| Several lanterns a frame: delete the `break;` at the end of the loop over the lanterns | Every lantern the ball overlaps in a frame goes out, not only the first (the rows are 6 pixels apart and the ball is 10 wide, so it can touch two rows) | Run: all 7 checks pass, and the first 300 frames are the same (3 lanterns down): the ball never overlapped two at once |
| One life: `const LIVES: u32 = 3;` becomes `1` | `LIVES 1` from the first frame, and the first ball past the bat ends the game with `THE NIGHT WINS` | Not run: `play` takes a life and goes to `Phase::Lost` at 0; `labels` writes the number in the first frame because `Game` was just added |
| Low rows sound high: turn the list `[784, 659, 587, 523, 440, 392]` round | The top row plays the lowest note | Not run: `setup` gives the notes to the rows in this order, `play` picks `sounds.rows[brick.row]`; no check listens |
| A livelier bat: `off_centre * 0.9` becomes `off_centre * 2.0` | A ball that lands near an end of the bat leaves much flatter, up to about 63 degrees from straight up instead of 42 | Not run: the line in `play` that sets the ball's direction after the bat |

## Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 157 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 190 |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 137; `Sound` at line 149; `SoundId` at line 119 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 128 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 235 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 236; `GamepadButton` at line 261 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 242 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 413 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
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
