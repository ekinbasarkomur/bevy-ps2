# `forage`

Category: [Examples](README.md) › Small complete games

## What it shows

**Dew Run** is a small game seen from above. A red beetle walks about a lawn and drinks
dewdrops; each drop it reaches rings a note, counts one point and comes back somewhere
else. A clock in the corner counts 45 seconds down. When it reaches zero the morning is
over and the score stands.

It has the same shape as [`bricks`](bricks.md) (a resource for the state of play, an
`Intent` filled by the player or by a script, text that is rewritten only when it
changes) and adds **pictures**:

- a *sprite sheet*: one texture that holds several small pictures side by side;
- an animation the engine plays for you (`SpriteAnimation`: the beetle's legs);
- the same thing done by hand, to show what the animation saves you (the drops' glint);
- sprites drawn larger than their texture, over quads and under text;
- random places that are the same in every run (`Rng`).

The pictures are drawn in code, so this game too needs no files.

## Picture

![A green lawn with darker patches, eight light blue drops, a red beetle among them, DEW 008 at the top left and 43 at the top right](../images/examples/forage.png)
*`forage` after three seconds of its script: eight drops drunk, 43 seconds left.*

![The same lawn; across the middle the words THE SUN IS UP: 11 DROPS - START: AGAIN, DEW 011 at the top left and 00 on the clock](../images/examples/forage-sun-is-up.png)
*The end of a round. To take this picture the round was shortened to four seconds
(`const MORNING: f32 = 4.0;`).*

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc forage --run` |
| In a browser | `./x web forage --run` |
| On a console | `./x ps2 forage --release --run` |
| Its checks | `./x pc forage --test`, `./x web forage --test`, `./x ps2 forage --release --test` |

## Controls

| On the controller | On the keyboard | What it does |
|---|---|---|
| Left stick | W A S D | Walks the beetle, in any direction |
| D-pad | Arrow keys | The same; read when the stick is near its middle |
| START | Enter | A new round, once the clock has run out |

The keys are the engine's fixed layout
([Keyboard and mouse as the controller](../input.md#keyboard-and-mouse-as-the-controller)).

In the PC's window and on the web page the beetle is yours from the first frame and the
checks do not run; F1 (or "Play by itself" on the page) starts the game again with the
script. In a test and on a console the beetle walks to the nearest drop by itself for the
first 250 frames, then it is yours
([Games that play by themselves](../input/more.md#games-that-play-by-themselves)).

## Its assets

None on disk: no `assets/` folder, no asset script. Two textures and six sounds are made
by the program when it starts.

| What | Made by | Size |
|---|---|---|
| The beetle's sprite sheet | `beetle_sheet()`, from two pictures written as text (`BEETLE`) | 128 × 16 texels: 8 frames of 16 × 16 |
| The dewdrop's sprite sheet | `drop_sheet()`, from a formula for a circle | 32 × 16 texels: 2 frames of 16 × 16 |
| Five notes and a low tone | `Sound::tone` in `setup` | 90 and 500 milliseconds |

A *texel* is one pixel of a texture. On the screen a frame of the beetle is drawn 48
pixels wide, so each texel becomes a square of 3 by 3 pixels.

To change the beetle, edit the letters of `BEETLE` in `src/lib.rs` and build again. The
tour shows how.

## A tour of the source

### How it is put together

Three files: `Cargo.toml` (the package), `src/main.rs` (four lines that start the library
on a PC) and `src/lib.rs` (the game, 518 lines).

What `lib.rs` holds:

| Kind | Name | What it is for |
|---|---|---|
| Constants | `LAWN`, `PATCH`, `INK` | Colours |
| Constants | `FRAME`, `BEETLE_SIZE`, `DROP_SIZE` | A frame is 16 texels; drawn 48 and 32 pixels large |
| Constants | `DROPS`, `SPEED`, `REACH`, `MORNING`, `FIELD`, `CHECK_FRAME` | The rules: 8 drops, 170 pixels a second, drink within 26 pixels, 45 seconds |
| Art | `BEETLE`, `beetle_sheet`, `drop_sheet`, `pixel` | The two textures |
| Component | `Beetle { facing }`, `Drop` | Mark the beetle and the drops |
| Component | `Label` (`Score`, `Clock`, `Message`) | Which line of text an entity is |
| Resource | `Round { score, left, run }` | The state of play: points, seconds left, and how many notes were played |
| Resource | `Intent { walk, restart }` | What the player or the script asks for this frame |
| Resource | `Sounds`, `Sheets` | The numbers of the sounds; the two textures, kept for the checks |
| Resource | `Rng` (the engine's) | The random numbers |

There are two "screens", and no state type for them: the round is running while
`round.left` is above zero, and over when it is zero. Every system asks that one number.

The systems, in the order they run in a frame:

| When | System | What it does |
|---|---|---|
| Once (`Startup`) | `setup` | Loads the two textures; spawns 14 patches, 8 drops, the beetle, 3 texts; makes the sounds |
| First in every frame (`First`) | `checks` | Notes which picture of the beetle is showing; at frame 250 of a run that plays by itself, checks the game |
| Every frame (`Update`), 1st | `control` | Controller or script → `Intent` |
| 2nd | `walk` | Moves the beetle, picks the way it faces, starts and stops its legs |
| 3rd | `gather` | Drinks the drops in reach, runs the clock, starts a new round on START |
| 4th | `glisten` | Picks each drop's picture by hand |
| 5th | `labels` | Rewrites the texts when the score or the whole second changed |
| After `Update` | the engine's sprite animation | Puts the picture that is due on the beetle's sprite |

### The app

From `examples/forage/src/lib.rs`, lines 211-222:

```rust
fn main() {
    println!("forage");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(LAWN))
        .insert_resource(Rng::new(0x9E37_79B9))
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, walk, gather, glisten, labels).chain())
        .add_systems(First, checks)
        .run();
}
```

It is the app of `bricks` with two more systems and one more resource. `ClearColor(LAWN)`
makes the whole lawn: the screen is wiped green each frame and nothing has to be drawn
for it. `Rng::new(0x9E37_79B9)` is the engine's random number generator, started from a
fixed number (a *seed*). The same seed gives the same numbers in the same order, so the
drops are in the same places in every run and on every machine, which a test needs
([Time, tweens and random numbers](../time.md)).

### Pictures written as text

The beetle is sixteen lines of sixteen letters, twice: one picture for each position of
its legs. This is the first of the two (the constant goes on with the second):

From `examples/forage/src/lib.rs`, lines 56-76:

```rust
/// The beetle seen from above, facing up, in two poses: the legs swap between them.
/// `#` shell outline, `o` shell, `w` wing line, `h` head, `e` eye, `l` leg, `.` nothing.
const BEETLE: [[&str; 16]; 2] = [
    [
        "................",
        "..l...hhhh...l..",
        "...l.hehheh.l...",
        "....lhhhhhhl....",
        "....########....",
        ".ll#oooowooo#...",
        "...#oooowooo#ll.",
        "...#oooowooo#...",
        "...#oooowooo#...",
        ".ll#oooowooo#...",
        "...#oooowooo#ll.",
        "...#oooowooo#...",
        "....#ooowoo#....",
        "...l.######.l...",
        "..l..........l..",
        "................",
    ],
```

`beetle_sheet()` turns the letters into colours and writes each picture four times, each
turned a quarter further, into one long texture:

From `examples/forage/src/lib.rs`, lines 107-132:

```rust
    for facing in 0..4 {
        for (pose, art) in BEETLE.iter().enumerate() {
            let frame = facing * 2 + pose;
            for (y, row) in art.iter().enumerate() {
                for (x, letter) in row.bytes().enumerate() {
                    let colour = match letter {
                        b'#' => pixel(40, 20, 30),
                        b'o' => pixel(200, 50, 60),
                        // ...
                        _ => continue,
                    };
                    // A quarter turn clockwise, `facing` times.
                    let (tx, ty) = match facing {
                        0 => (x, y),
                        1 => (last - y, x),
                        2 => (last - x, last - y),
                        _ => (y, last - x),
                    };
                    sheet[ty * 8 * FRAME as usize + frame * FRAME as usize + tx] = colour;
                }
            }
        }
    }
```

The result is a row of eight frames, and the rule `frame = facing * 2 + pose` is the key
to the rest of the game:

```text
frame     0      1      2      3      4      5      6      7
        up,    up,   right, right, down,  down,  left,  left,
       pose 0 pose 1 pose 0 pose 1 pose 0 pose 1 pose 0 pose 1
texel x 0..15  16..31 32..47 48..63 64..79 80..95 96..111 112..127
```

A letter that is not in the list (`.`) is skipped by `continue`, and its texel keeps the
0 the sheet was filled with. In a texture, 0 is fully see-through, so the lawn shows
round the beetle. `pixel(r, g, b)` packs a colour the way the console's graphics chip
stores it; there the alpha value 0x80 means opaque
([Where textures come from](../2d.md#where-textures-come-from)).

`drop_sheet()` needs no art at all. For every texel it works out how far it is from the
middle of the frame: inside one radius it is light blue, in a ring round that darker
blue, near a point up and to the left white (the glint). The second frame is the same
drop with a larger glint.

### `setup`: textures, sprites and an animation

From `examples/forage/src/lib.rs`, lines 230-231:

```rust
    let beetle = display.load_texture(8 * FRAME, FRAME, &beetle_sheet());
    let drop = display.load_texture(2 * FRAME, FRAME, &drop_sheet());
```

`load_texture(width, height, pixels)` copies the pixels into video memory and gives back
a `TextureId`, the number a sprite needs. Width and height must be powers of two (16, 32,
64, 128, 256): 128 by 16 and 32 by 16 here.

From `examples/forage/src/lib.rs`, lines 248-266:

```rust
    for _ in 0..DROPS {
        let at = place(&mut rng);
        commands.spawn((
            Drop,
            Sprite::new(drop, Vec2::splat(DROP_SIZE)),
            Transform::from_xyz(at.x, at.y, 1.0),
        ));
    }
    commands.spawn((
        Beetle { facing: 0 },
        Sprite {
            region: Some((0, 0, FRAME, FRAME)),
            ..Sprite::new(beetle, Vec2::splat(BEETLE_SIZE))
        },
        // Eight steps a second: two pictures, each for an eighth of a second. Which two
        // is decided in `walk`.
        SpriteAnimation::new(SpriteSheet::grid(beetle, FRAME, FRAME, 8, 1), 0, 1, 0.125),
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
```

- `Sprite::new(texture, size)` is a picture centred on its entity, `size` pixels large on
  the screen. The texture is stretched to fit without smoothing, so the 16 texels of a
  drop become 32 sharp pixels ([Sprites](../2d.md#sprites)).
- `region` says which part of the texture to show, as (left, top, right, bottom) in
  texels. `(0, 0, 16, 16)` is frame 0. Left at `None`, a sprite shows the whole texture
  ([Tint, opacity and a part of the texture](../2d.md#tint-opacity-and-a-part-of-the-texture)).
- `SpriteSheet::grid(beetle, 16, 16, 8, 1)` describes the sheet: frames of 16 by 16, 8 in
  a row, 1 row. With it a frame has a number, and nobody has to work out texels
  ([Describe the sheet](../2d/sheets-and-tiles.md#describe-the-sheet)).
- `SpriteAnimation::new(sheet, 0, 1, 0.125)` on the same entity plays frames 0 to 1, each
  for an eighth of a second, over and over. Every frame the engine writes the `region` of
  the frame that is due into the entity's `Sprite`
  ([Play an animation](../2d/sheets-and-tiles.md#play-an-animation)).
- The third number of each `Transform` is the layer: patches of grass 0, drops 1, the
  beetle 2, text 5. That is why the beetle walks *over* the drops and under the words.

`place` is where the random numbers are used:

From `examples/forage/src/lib.rs`, lines 191-196:

```rust
/// A place on the lawn. The engine's [`Rng`], seeded in `main`, gives the same sequence
/// of places in every run.
fn place(rng: &mut Rng) -> Vec2 {
    let mut next = |range: u32| (rng.next_u32() % range) as f32;
    Vec2::new(next(520) - 260.0, next(300) - 150.0)
}
```

`next_u32() % 520` is a whole number from 0 to 519; less 260 it is an x between −260 and
259. The same function places the 14 patches, the 8 drops, and every drop that comes
back.

### `control`: the script walks to the nearest drop

The player's half of `control` is the one from `bricks`, with both directions of the
stick. The script's half is four lines:

From `examples/forage/src/lib.rs`, lines 309-319:

```rust
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: walk straight to the nearest drop.
        let Ok(beetle) = beetles.single() else { return };
        let here = beetle.translation.truncate();
        let nearest = drops
            .iter()
            .map(|drop| drop.translation.truncate() - here)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        intent.walk = nearest.map_or(Vec2::ZERO, Vec2::normalize_or_zero);
        return;
    }
```

For every drop it takes the arrow from the beetle to the drop, keeps the shortest, and
makes it one unit long: that is the direction a stick pushed all the way would give.
`length_squared` compares distances without taking a square root, which costs the
console time and changes nothing about which is shortest.

### `walk`: move, face, and switch the legs

From `examples/forage/src/lib.rs`, lines 341-359:

```rust
    let walking = round.left > 0.0 && intent.walk != Vec2::ZERO;
    if walking {
        let step = intent.walk * SPEED * time.delta_secs();
        at.translation.x = (at.translation.x + step.x).clamp(-FIELD.x, FIELD.x);
        at.translation.y = (at.translation.y + step.y).clamp(-FIELD.y, FIELD.y);
        beetle.facing = if intent.walk.x.abs() > intent.walk.y.abs() {
            if intent.walk.x > 0.0 { 1 } else { 3 }
        } else if intent.walk.y > 0.0 {
            0
        } else {
            2
        };
    }
    // The legs move only while the beetle does, through the two pictures for the way it faces.
    if legs.paused == walking {
        legs.paused = !walking;
    }
    legs.play(beetle.facing * 2, beetle.facing * 2 + 1);
}
```

- The beetle moves `SPEED` pixels a second in the wished direction and is kept on the
  lawn by `clamp`.
- It can face four ways only. Whichever part of the wish is larger, across or up and
  down, decides: 0 up, 1 right, 2 down, 3 left, the order of the sheet.
- `legs` is the beetle's `SpriteAnimation`. `paused` holds the picture still when the
  beetle stands. `legs.play(first, last)` asks for the two frames of the way it faces:
  4 and 5 when it faces down. Asking for frames that are already playing changes nothing,
  so the call can be made every frame without the legs starting over
  ([Switch between animations](../2d/sheets-and-tiles.md#switch-between-animations)).
- `round.left > 0.0` is the "screen" test: when the morning is over the beetle no longer
  walks.

### `gather`: drinking, and the clock

From `examples/forage/src/lib.rs`, lines 380-399:

```rust
    let Ok(beetle) = beetles.single() else { return };
    let here = beetle.translation.truncate();
    for mut drop in &mut drops {
        if drop.translation.truncate().distance_squared(here) > REACH * REACH {
            continue;
        }
        let place = place(&mut rng);
        drop.translation.x = place.x;
        drop.translation.y = place.y;
        round.score += 1;
        let note = sounds.notes[round.run % sounds.notes.len()];
        round.run += 1;
        audio.play(note, 230);
    }
    round.left -= time.delta_secs();
    if round.left <= 0.0 {
        round.left = 0.0;
        audio.play(sounds.over, 255);
    }
}
```

A drop within `REACH` pixels of the beetle's middle is drunk. Nothing is despawned and
nothing spawned: the same entity is moved to a new place. That is the cheapest way to
have "a new one", and it is why there are always exactly eight. `round.run` counts the
drops drunk and picks the next of five notes, so the notes climb a small scale and start
over. The clock is one subtraction a frame; the frame in which it reaches zero plays the
low tone, once, because the lines above return early from then on
([Sound effects](../audio.md#sound-effects)).

### `glisten`: an animation done by hand

From `examples/forage/src/lib.rs`, lines 402-410:

```rust
fn glisten(stats: Res<FrameStats>, mut drops: Query<(Entity, &mut Sprite), With<Drop>>) {
    for (entity, mut sprite) in &mut drops {
        // A glint lasts 8 frames out of every 64, starting at a moment that depends on
        // which drop it is.
        let moment = (stats.frame + entity.index_u32() * 11) % 64;
        let left = if moment < 8 { FRAME } else { 0 };
        sprite.region = Some((left, 0, left + FRAME, FRAME));
    }
}
```

The drops have no `SpriteAnimation`. This system does its work by hand: it decides which
frame is due and writes the frame's `region` itself, texels and all. `left` is 16 (the
second frame, the large glint) for 8 frames out of every 64, and 0 otherwise. Adding
`entity.index_u32() * 11` gives every drop its own moment, so they do not all glint
together. Use this when the timing is unusual; use `SpriteAnimation` when frames simply
follow each other.

### `labels`: the score and the clock

From `examples/forage/src/lib.rs`, lines 413-427:

```rust
fn labels(round: Res<Round>, mut labels: Query<(&Label, &mut Text)>, mut shown: Local<(u32, u32)>) {
    let now = (round.score, round.left as u32 + (round.left > 0.0) as u32);
    if *shown == now {
        return;
    }
    *shown = now;
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Score => format!("DEW {:03}", round.score),
            Label::Clock => format!("{:02}", now.1),
            Label::Message if round.left > 0.0 => "".into(),
            Label::Message => format!("THE SUN IS UP: {} DROPS - START: AGAIN", round.score),
        };
    }
}
```

`bricks` asked Bevy whether its resource had changed. That would not help here: `gather`
writes `round.left` every frame, so `Round` always counts as changed. Instead this system
remembers what it last showed in a `Local` (a value that belongs to one system and lasts
from frame to frame) and compares. The clock shows whole seconds rounded up: 44.2 seconds
left reads `45`, and only 0 reads `00`. So the text is rebuilt once a second and once a
drop, not fifty times a second ([Changing the words](../2d/text.md#changing-the-words)).

### `checks`

`checks` does one thing in every frame: it notes which of the beetle's eight frames is
showing, in a `Local` array of eight flags. At frame 250 of a run that plays by itself it
runs the ten checks below, two of which ask those flags.

## What it checks

10 checks (`./x pc forage --test`); the program prints each with `ok` or `FAIL`:

- the sprite sheets are in video memory at their sizes
- the script drinks drops
- a drunk drop comes back: there are always eight
- the beetle stays on the lawn
- walking moves the legs: both poses were shown
- the beetle turned to face more than one way
- the clock runs
- everything is drawn
- the beetle's shell is where the beetle is
- the lawn is behind everything

What they prove, by group:

- **The textures.** "The sprite sheets are in video memory at their sizes" asks the
  engine for the size of both textures and wants 128 × 16 and 32 × 16. It proves the two
  loads worked; it says nothing about what is in them.
- **The game.** "The script drinks drops" wants at least 3 points by frame 250. "There
  are always eight" counts the `Drop` entities. "The beetle stays on the lawn" compares
  its place with `FIELD`. "The clock runs" wants between 3 and 6.5 seconds gone, which
  holds at 50 and at 60 frames a second. It compares one number with a range, so a
  morning shortened to four seconds, whose clock has stopped at 0, passes it too.
- **The animation.** "Both poses were shown" wants, for at least one of the four ways of
  facing, both of its frames seen on the beetle's sprite. That proves the
  `SpriteAnimation` really wrote the sprite's `region`. "More than one way" wants frames
  of at least two facings: `legs.play` switched. Neither looks at the screen: they read
  the component.
- **"Everything is drawn"** compares the engine's counts with 14 quads, 9 sprites and 3
  texts. It proves the entities reached the drawing, not what the picture looks like.
- **The picture.** "The beetle's shell is where the beetle is" reads one pixel, 6 pixels
  right of and below the beetle's middle, and wants the shell's red. That texel is shell
  in all eight frames, so the check holds whichever way the beetle faces. It proves that
  a sprite is drawn centred on its entity, enlarged three times, from the right texture.
  "The lawn is behind everything" reads one pixel in the bottom left corner, where no
  patch can be: the clear colour arrived.

No check listens: the sounds are played but not examined. The game runs on the real
clock, so the score at frame 250 may differ by a drop from run to run.

## Ideas to change

Each change is one edit in `examples/forage/src/lib.rs`. Try it with `./x pc forage --run`
(F1 to watch the script) and `./x pc forage --test`; put the file back with
`git checkout examples/forage`.

In an unchanged run of mine the script had drunk 14 drops at frame 250; the real clock
makes that number move by one or two between runs.

| Change | What happens | How it was verified |
|---|---|---|
| A slow beetle: `const SPEED: f32 = 170.0;` becomes `40.0` | The beetle crawls. The script has 5 drops at frame 250 | Run: all 10 checks pass ("the script drinks drops" asks for 3) |
| A short reach: `const REACH: f32 = 26.0;` becomes `2.0` | The beetle must walk onto the middle of a drop; the script has 8 drops at frame 250 | Run: all 10 checks pass |
| Fewer drops: `const DROPS: usize = 8;` becomes `3` | Three drops on the lawn; the script has 9 | Run: all 10 checks pass (the counts use the constant) |
| A short morning: `const MORNING: f32 = 45.0;` becomes `4.0` | After four seconds the low tone plays, the words of the second picture appear and the beetle stands still. START (Enter) begins a new round | Run: all 10 checks pass, "the clock runs" among them, although the clock has stopped at 0: the check only asks for a number in a range |
| Other places: `Rng::new(0x9E37_79B9)` becomes `Rng::new(7)` | Patches and drops lie elsewhere, and in the same other places in every run | Run: all 10 checks pass |
| Slow legs: the `0.125` in `SpriteAnimation::new(…, 0, 1, 0.125)` becomes `0.5` | The legs swap twice a second instead of eight times | Run: all 10 checks pass |
| No turning: delete the line `legs.play(beetle.facing * 2, beetle.facing * 2 + 1);` | The animation keeps the frames it was made with, 0 and 1: the beetle faces up whichever way it walks, and slides sideways | Run: "the beetle turned to face more than one way" fails; the other 9 pass |
| No glint: take `glisten` out of the chain, `(control, walk, gather, labels).chain()` | Nobody sets the drops' `region`, so each shows its whole texture: both frames squeezed into one square (the picture below) | Run: all 10 checks pass; no check looks at a drop's picture |
| A green beetle: in `beetle_sheet`, `b'o' => pixel(200, 50, 60)` becomes `pixel(60, 160, 60)` | The shell is green | Not run: `checks` compares the pixel under the beetle with `pixel(200, 50, 60)`, so "the beetle's shell is where the beetle is" must fail |

![Eight drops, each drawn as two narrow drops side by side; the beetle among them](../images/examples/forage-no-glisten.png)
*Without `glisten`: a sprite whose `region` is `None` shows the whole sheet, here two
frames in the room of one.*

## Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 241 |
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 252; `TextureId` at line 296 |
| [Sprite sheets and animation](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 264; `SpriteAnimation` at line 264 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 278 |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 227; `Sound` at line 271; `SoundId` at line 207 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 214 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 302 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 303; `GamepadButton` at line 328 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 309 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 459 |
| [Random numbers that repeat](../time/tweens.md#random-numbers-that-repeat) | `Rng` at `src/lib.rs` line 193 |
- **Engine types:** [`Audio`](../reference.md#audio),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Rng`](../reference.md#rng), [`Sound`](../reference.md#sound),
  [`SoundId`](../reference.md#soundid), [`Sprite`](../reference.md#sprite),
  [`SpriteAnimation`](../reference.md#spriteanimation),
  [`SpriteSheet`](../reference.md#spritesheet), [`Text`](../reference.md#text),
  [`TextureId`](../reference.md#textureid). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Passed on a real PlayStation 2. Not run there again since its legs moved to
`SpriteAnimation` and its places to the engine's `Rng`; both runs are on the list in
`console-todo/`.

## Files

`examples/forage/src/lib.rs` is the game; `src/main.rs` starts it on a PC; `Cargo.toml`
names it. There is no `assets/` folder.

## See also

- [`bricks`](bricks.md): the same shape without pictures; read it first.
- [2D games](../2d.md#sprites): sprites, textures, layers.
- [Sprite sheets and animation](../2d/sheets-and-tiles.md#sprite-sheets-and-animation):
  the chapter part this game is the example of.
- [`tiles`](tiles.md): the next step, a sheet with a tile map, a camera and mirrored
  sprites.
- [Time, tweens and random numbers](../time.md): `Rng`.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
