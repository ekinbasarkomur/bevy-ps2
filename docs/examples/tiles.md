# `tiles`

Category: [Examples](README.md) › Small complete games

## What it shows

**Tile Trot** is a side-scrolling scene: a yellow chick with a flower on its head walks
and jumps along a meadow that is three screens wide. Hills and clouds drift past more
slowly behind it. When the chick walks into a wall it stops, hops twice to look about,
and may then walk on. A pit in the grass sends it back to the start.

It is the example in which the 2D parts of the engine work together, and the one to read
before making a platform game:

- a level written as text and drawn as a **tile map**, with solid tiles to stand on and
  bump into;
- a **camera** that follows the chick, and layers that follow the camera less
  (**parallax**), or not at all (the score and the boxes at the top, the *HUD*);
- one **sprite sheet** for the chick, animated, and mirrored when it walks left;
- an animation that plays **once** and tells the game when it has ended;
- a **child** sprite (the flower) that goes where its parent goes;
- **text** in a font made from a picture, lined up left and right, wrapped into a box,
  with a shadow and an outline.

Each of these has its own part in the chapters [2D games](../2d.md),
[Sprite sheets, tile maps and a scrolling camera](../2d/sheets-and-tiles.md) and
[Text](../2d/text.md), where the lines of this game are explained one feature at a time.
This page is the other way round: the game from top to bottom, with a pointer to the
chapter at each step.

## Picture

![A chick on grass in front of green hills and two clouds; a dark box of white words at the top left, a box with four chicks and two signposts at the top right, a stone wall and a stone ledge to the right](../images/examples/tiles.png)
*`tiles` after three seconds of its script: the chick has walked 447 pixels and the
camera has followed, so it stands in the middle of the screen. The wall it will meet is
the grey block to its right.*

![The start of the game: the chick stands left of the middle, a stone two tiles high at the left edge of the screen, flowers on the grass, Walked 0009](../images/examples/tiles-start.png)
*The first frames. The camera does not look past the meadow's left end, so here the
chick is left of the middle and the stone that closes the meadow is at the screen's
edge.*

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc tiles --run` |
| In a browser | `./x web tiles --run` |
| On a console | `./x ps2 tiles --release --run` |
| Its checks | `./x pc tiles --test`, `./x web tiles --test`, `./x ps2 tiles --release --test` |

## Controls

| On the controller | On the keyboard | What it does |
|---|---|---|
| Left stick, left and right | A and D | Walks the chick; it is all or nothing, there is no slow walk |
| D-pad left and right | Left and right arrow keys | The same; read when the stick is less than 0.3 from its middle |
| ✕ | Space | Jumps, when the chick stands on something and is not looking about |

The keys are the engine's fixed layout
([Keyboard and mouse as the controller](../input.md#keyboard-and-mouse-as-the-controller)).
There is no button to start again: the scene has no end.

In the PC's window and on the web page the chick is yours and the clock is the real one
from the first frame; the checks do not run. F1 (or "Play by itself" on the page) starts
the program again with its script. In a test and on a console a script holds "right" for
the first 300 frames until the chick has met the wall and looked about, then "left".
While it does, every frame counts as exactly a fiftieth of a second. After frame 300 the
real clock is back and the chick is yours
([Games that play by themselves](../input/more.md#games-that-play-by-themselves)).

## Its assets

One file, and it is not in an `assets/` folder: `examples/tiles/src/level.csv`, the
meadow as text. It is built into the program with `include_str!`, so the game still loads
nothing from a disc. Everything else is drawn by the program when it starts.

| What | Made by | Size |
|---|---|---|
| The meadow | `src/level.csv`: 16 lines of 60 numbers | 60 × 16 tiles of 32 pixels: 1920 × 512 pixels |
| The tile sheet | `tile_sheet()`, which asks `tile_texel(tile, x, y)` for every texel | 64 × 32 texels: 8 tiles of 16 × 16, four to a row |
| The chick's sheet | `chick_sheet()`, from a picture written as text (`CHICK_ART`, `FEET`) | 64 × 16 texels: 4 frames |
| The font | `font_picture()`, from two tables of bits (`UPPER`, `LOWER`) | 128 × 60 texels: 95 characters in cells of 8 × 10 |
| The hills | `setup`, with `set_tile` | A second map, 40 × 16 tiles, from the same sheet |

A number in `level.csv` is a tile: 0 is nothing, and 1 to 8 are the tiles of the sheet in
reading order.

| Number | Tile | Solid? |
|---|---|---|
| 1 | Grass | Yes |
| 2 | Earth | Yes |
| 3 | Stone | Yes |
| 4 | A flower | No |
| 5, 6 | The inside and the top of a hill (used by the hills' map only) | No |
| 7 | A cloud (used as a sprite only) | No |
| 8 | A signpost | No |

The last four lines of the file are the ground; this is their left end, 14 of the 60
numbers:

```text
3,0,0,0,0,0,0,0,0,0,0,0,0,0,      a stone closes the meadow's left end
3,0,0,4,0,0,0,0,0,4,0,0,0,4,      stone, and flowers standing on the grass
1,1,1,1,1,1,1,1,1,1,1,1,1,1,      grass
2,2,2,2,2,2,2,2,2,2,2,2,2,2,      earth
```

Further right the file has the wall the script meets (a stone two tiles high in column
24, counted from 0), a ledge of four stones in the air, a pit three tiles wide (columns
34 to 36, where grass and earth are 0), a second ledge, two stone steps and the stone
that closes the right end. To change the level, change numbers and build again. The
format is what the map editor Tiled writes for a layer, so a level can be drawn there
([Write the level as text](../2d/sheets-and-tiles.md#write-the-level-as-text)).

## A tour of the source

### How it is put together

Four files: `Cargo.toml`, `src/main.rs` (four lines that start the library on a PC),
`src/level.csv` and `src/lib.rs` (1010 lines). Do not be put off by the length: lines 82
to 340 are the art and lines 727 to 1010 are the checks. The game is the 390 lines
between them.

| Kind | Name | What it is for |
|---|---|---|
| Constants | `SKY`, `PANEL`, `INK`, `SHADE` | Colours |
| Constants | `TILE`, `CHICK`, `BODY` | A tile is 32 pixels on screen; the chick is drawn 48 large; the part of it that bumps into things is 24 × 42 |
| Constants | `SPEED`, `JUMP`, `GRAVITY` | 150 pixels a second; a jump starts at 430 pixels a second upwards and loses 1200 each second |
| Constants | `WALK_FRAME`, `LOOK_FRAME`, `LOOK` | Seconds a picture is shown; the four pictures of the look about |
| Constants | `SOLID`, `HINT`, `HINT_WIDTH`, `CHECK_FRAME`, `PAL_CRC32` | Which tiles are solid; the words in the box; the frame and checksum of the checks |
| Component | `Chick { rising, grounded, against_wall, looking, walked }` | Everything the game knows about the chick besides its place |
| Component | `Meadow`, `Hills`, `Cloud`, `Hat`, `Walked` | Marks: the two maps, the clouds, the flower, the text with the distance |
| Resource | `Intent { walk, jump }` | What the player or the script asks for this frame |
| Resource | `Scene { chick, font, start, turned, shown, looks }` | The chick's sheet and the font; where the chick starts; notes for the script and the checks |
| Resource | `Camera2d` (the engine's) | The point of the world at the middle of the screen |
| Resource | `TimeUpdateStrategy` (Bevy's) | Whether the clock is real or steps a fixed amount |

The chick's own state is on the chick, as a component, not in a resource. That is the
usual choice as soon as there could be two of a thing. It moves through these states:

```text
                 a step is refused, on the ground
  walking or  ---------------------------------->  looking about
  standing    <----------------------------------  (cannot walk or jump)
     |  ^        the look-about animation ended
   ✕ |  | lands
     v  |
  in the air  (rising > 0 going up, < 0 coming down)
```

The systems, in the order they run in a frame:

| When | System | What it does |
|---|---|---|
| Once (`Startup`) | `setup` | Draws the three textures; makes the two maps, the clouds, the chick and its flower, and the HUD |
| First in every frame (`First`) | `checks` | At frame 300 of a run that plays by itself: 29 checks |
| Every frame (`Update`), 1st | `control` | Controller or script → `Intent`; gives the real clock back after the script |
| 2nd | `walk` | Moves the chick against the map; picks its animation and its mirror |
| 3rd | `follow` | Puts the camera on the chick |
| 4th | `hud` | Rewrites "Walked 0000" when the number changed |
| After `Update` | the engine | Advances the sprite animation; hands each child its parent's place; draws only the tiles on screen |

### The app, and a clock for the script

From `examples/tiles/src/lib.rs`, lines 397-414:

```rust
fn main() {
    println!("tiles");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Intent>()
        // The script's clock: one PAL frame a frame. `control` hands time back. A player
        // gets the real clock from the start.
        .insert_resource(if bevy_ps2::self_play() {
            TimeUpdateStrategy::ManualDuration(Duration::from_millis(20))
        } else {
            TimeUpdateStrategy::Automatic
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (control, walk, follow, hud).chain())
        .add_systems(First, checks)
        .run();
}
```

The shape is the one of [`bricks`](bricks.md): an `Intent`, a chain of systems, checks
in `First`. The new thing is the clock. The last of this game's checks compares the
*whole picture* with a stored checksum. That only works if the chick is at the same
pixel in every run, and with the real clock it is not: no two runs have exactly the same
frame times. `TimeUpdateStrategy` is Bevy's switch for this. `ManualDuration(20 ms)` makes
`Time` move by exactly a fiftieth of a second per frame, however long the frame really
took. A person playing gets `Automatic`, the real clock
([Testing a game](../testing.md) has more on clocks for tests).

The order of the chain matters here too: `follow` comes after `walk`, so the camera uses
the chick's place of *this* frame. The other way round the camera would trail one frame
behind and the chick would shiver against the background.

### The art, in brief

`chick_sheet()` works as the beetle's sheet in [`forage`](forage.md) does: a picture
written as sixteen lines of letters, copied four times side by side with small changes
(two pairs of feet for the walk, and the whole chick one texel higher for the hop).
`tile_sheet()` asks a function for each texel instead:

From `examples/tiles/src/lib.rs`, lines 215-227:

```rust
/// The tile sheet, 64x32: four tiles to a row, two rows.
fn tile_sheet() -> Vec<u32> {
    let mut sheet = vec![0u32; 64 * 32];
    for tile in 1..=8u32 {
        let (left, top) = ((tile - 1) % 4 * 16, (tile - 1) / 4 * 16);
        for y in 0..16 {
            for x in 0..16 {
                sheet[((top + y) * 64 + left + x) as usize] = tile_texel(tile, x, y);
            }
        }
    }
    sheet
}
```

`tile_texel(tile, x, y)` is a `match` on the tile's number that answers a colour: grass
is three green rows over speckled earth, a stone has a dark rim and a light edge, a cloud
is the inside of an ellipse. Keeping it a function has a second use: the checks call the
same function to know what colour a pixel of the screen *should* have.

The font is drawn from two tables, seven or nine bytes a character, one byte for each row
of dots. [Fonts from a picture](../2d/text.md#fonts-from-a-picture) explains the picture
`font_picture()` makes and how the engine measures each letter's width from it.

### `setup`, part 1: two maps and the clouds

From `examples/tiles/src/lib.rs`, lines 417-430:

```rust
    let tiles = display.load_texture(64, 32, &tile_sheet());
    let tiles = SpriteSheet::grid(tiles, 16, 16, 4, 2);
    let chick = display.load_texture(64, 16, &chick_sheet());
    let chick = SpriteSheet::grid(chick, 16, 16, 4, 1);
    let font = display.load_font_image(&font_picture(), FONT_CELL);
    let (top, left) = (display.screen.height as f32 / 2.0, -320.0);

    // The meadow, from text. Its bottom edge is the screen's, whatever the screen's height.
    let meadow = TileMap::from_csv(tiles, (TILE, TILE), include_str!("level.csv"))
        .unwrap_or_else(|error| panic!("level.csv: {error:?}"))
        .with_solid(&SOLID);
    let corner = Vec2::new(left, meadow.size().y - top);
    // The grass is two tiles above the bottom; the chick's feet are 21 pixels under its middle.
    let start = Vec2::new(left + 6.5 * TILE as f32, -top + 2.0 * TILE as f32 + 21.0);
```

- Each texture is loaded and at once described as a grid
  ([Describe the sheet](../2d/sheets-and-tiles.md#describe-the-sheet)).
- `TileMap::from_csv(sheet, (32, 32), text)` reads the level. Each tile is 16 texels in
  the sheet and is drawn 32 pixels large. `include_str!` puts the file's text into the
  program when it is built. A mistake in the file (a letter, a line that is too short)
  stops the game at once with the file's name, which is what the `panic!` is for
  ([Make the map](../2d/sheets-and-tiles.md#make-the-map)).
- `.with_solid(&SOLID)` marks tiles 1, 2 and 3 as solid. Solid changes nothing about
  drawing; it is what `blocked` will ask about.
- A tile map is the one 2D thing that is *not* centred on its entity: its `Transform` is
  its top-left corner. `corner` is worked out so that the map's bottom edge is the
  bottom of the screen on a PAL television (512 pixels high) and on an NTSC one (448)
  alike. On the shorter screen the empty top rows are simply above the picture.
- `start` puts the chick's middle 21 pixels above the grass, over the seventh tile.

The hills are a second `TileMap`, built in code with `TileMap::new` and `set_tile`
([A map made in code](../2d/sheets-and-tiles.md#a-map-made-in-code) quotes it). Then
everything is spawned:

From `examples/tiles/src/lib.rs`, lines 443-458:

```rust
    commands.spawn((
        Hills,
        hills,
        Parallax(Vec2::new(0.5, 1.0)),
        Transform::from_xyz(corner.x, corner.y, 0.0),
    ));
    commands.spawn((Meadow, meadow, Transform::from_xyz(corner.x, corner.y, 1.0)));
    // Clouds, further off still.
    for (x, y) in [(-150.0, 190.0), (230.0, 215.0), (620.0, 180.0)] {
        commands.spawn((
            Cloud,
            tiles.sprite(6, Vec2::new(96.0, 48.0)),
            Parallax(Vec2::new(0.25, 1.0)),
            Transform::from_xyz(x, top - y, 0.5),
        ));
    }
```

A `TileMap` is a component like any other: spawn it with a `Transform` and it is drawn.
The layers are the third number of each `Transform`: hills 0, clouds 0.5, the meadow 1,
and later the chick 2 and the HUD 9 and 10. `Parallax(Vec2::new(0.5, 1.0))` says how much
of the camera's movement a thing takes part in: the hills move across the screen at half
the meadow's speed, the clouds at a quarter, so they look far away
([Things that move less, or not at all](../2d/sheets-and-tiles.md#things-that-move-less-or-not-at-all)).
`tiles.sprite(6, size)` is one frame of a sheet as a `Sprite`: frame 6, counted from 0,
is tile number 7, the cloud.

### `setup`, part 2: the chick and its flower

From `examples/tiles/src/lib.rs`, lines 460-475:

```rust
    // The chick, and the flower on its head: a child, so it goes where the chick goes.
    let hen = commands
        .spawn((
            Chick::default(),
            chick.sprite(0, Vec2::splat(CHICK)),
            SpriteAnimation::new(chick, 0, 0, WALK_FRAME),
            Flip::default(),
            Transform::from_xyz(start.x, start.y, 2.0),
        ))
        .id();
    commands.spawn((
        Hat,
        tiles.sprite(3, Vec2::splat(32.0)),
        Transform::from_xyz(0.0, 38.0, 0.5),
        ChildOf(hen),
    ));
```

Five components make the chick: its state, a sprite, an animation (frames 0 to 0: it
stands), a `Flip` that mirrors nothing yet, and a place. `.id()` gives the entity's
number so that the flower can name it: `ChildOf(hen)` makes the flower a child, and its
`Transform` is then measured from the chick: 38 pixels above the chick's middle. No
system of the game ever moves the flower ([rule 4 of 2D](../2d.md#the-rules-of-2d-in-one-place)).

### `setup`, part 3: a HUD that stays put

From `examples/tiles/src/lib.rs`, lines 477-492:

```rust
    // Everything from here on is the HUD: it stays put on the screen.
    let hud = |x: f32, y: f32, z: f32| (Parallax::FIXED, Transform::from_xyz(x, top - y, z));
    let words = TextStyle {
        font: Some(font),
        align: Align::Left,
        valign: VAlign::Top,
        ..Default::default()
    };
    commands.spawn((
        Text::new("Tile Trot", 2, INK),
        TextStyle {
            shadow: Some(SHADE),
            ..words
        },
        hud(-310.0, 10.0, 10.0),
    ));
```

The camera moves the whole 2D world, text included. `Parallax::FIXED` takes a thing out
of that: it stays where its `Transform` puts it on the screen. The small closure `hud`
gives every HUD entity that component and a place measured the way one thinks about a
screen: x from the middle, y *down* from the top edge.

`TextStyle` beside a `Text` says how the words are laid out: which font, which side of
the entity they start from, a shadow, an outline, a width to wrap at. The game shows each:
the title with a shadow, the distance right-aligned with an outline, the hint wrapped
into a box that is measured first so that it fits. [Layout with
`TextStyle`](../2d/text.md#layout-with-textstyle), [Wrapping, and a box that
fits](../2d/text.md#wrapping-and-a-box-that-fits) and [Lining up
lines](../2d/text.md#lining-up-lines) quote and explain those lines. The second box, with
four chicks and two signposts, is there for the checks: it shows one frame plain and
mirrored in every way ([Mirror a sprite with `Flip`](../2d.md#mirror-a-sprite-with-flip)).

### `control`: the script, and handing the clock back

From `examples/tiles/src/lib.rs`, lines 586-604:

```rust
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: to the right until the chick has looked about at the wall, then back.
        intent.walk = if scene.turned { -1.0 } else { 1.0 };
        return;
    }
    if !matches!(*clock, TimeUpdateStrategy::Automatic) {
        *clock = TimeUpdateStrategy::Automatic;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut walk = gamepad.left_stick().x;
    if walk.abs() < 0.3 {
        walk = gamepad.dpad().x; // a worn stick never rests exactly at the centre
    }
    intent.walk = if walk.abs() < 0.3 { 0.0 } else { walk.signum() };
    intent.jump = gamepad.just_pressed(GamepadButton::South);
}
```

The script is one line: hold right, and hold left once `scene.turned` is set. It never
jumps. The first frame after the script, the clock is switched back to the real one;
the `if` round it avoids writing the resource in every later frame. The stick is turned
into −1, 0 or 1 by `signum`, so the chick has one walking speed.

### `walk`: a character on a tile map

`walk` is the longest system and the heart of a platform game. It has four parts.

**One question for the map.**

From `examples/tiles/src/lib.rs`, lines 628-630:

```rust
    let seconds = time.delta_secs();
    let blocked = |x: f32, y: f32| meadow.blocked(meadow_at, Vec2::new(x, y), BODY);
    scene.shown[animation.frame() as usize % 4] = true;
```

`meadow.blocked(map's transform, centre, size)` answers whether a rectangle of the world
overlaps a solid tile. The closure fixes the size to `BODY`, 24 by 42 pixels, a little
smaller than the picture of the chick so that its beak may overlap a wall. Everything
below asks "would the chick be blocked *there*?" before it moves
([Ask the map](../2d/sheets-and-tiles.md#ask-the-map)).

**Left and right.**

From `examples/tiles/src/lib.rs`, lines 641-666:

```rust
    // Left and right: a step is made whole or not at all.
    let want = if chick.looking { 0.0 } else { intent.walk };
    let (x, mut y) = (at.translation.x, at.translation.y);
    let mut stepped = false;
    if want != 0.0 {
        flip.x = want < 0.0;
        let next = x + want * SPEED * seconds;
        if !blocked(next, y) {
            at.translation.x = next;
            chick.walked += (next - x).abs();
            (stepped, chick.against_wall) = (true, false);
        } else if chick.grounded && !chick.against_wall {
            // Met a wall: look about once, which ends with a message.
            (chick.against_wall, chick.looking) = (true, true);
            *animation = SpriteAnimation::from_list(scene.chick, &LOOK, LOOK_FRAME)
                .with_repeat(Repeat::Once);
        }
    }
    if !chick.looking {
        // Asking for what is already playing changes nothing, so this can be said every frame.
        if stepped {
            animation.play(1, 2);
        } else {
            animation.play(0, 0);
        }
    }
```

- `flip.x = want < 0.0` mirrors the picture when the chick walks left. The sheet has the
  chick facing right only; `Flip` saves drawing it twice.
- The step is tried whole. If the place after it is free, the chick goes there. If not,
  it does not move at all this frame, so it can stop up to one step (3 pixels) short of a
  wall. For a chick that is good enough.
- A refused step on the ground starts the look about, once: `against_wall` remembers that
  the chick is already pushing, so that holding the stick does not start it again and
  again. `from_list(sheet, &[3, 0, 3, 0], …)` plays frames that are not neighbours in
  the sheet, and `Repeat::Once` makes it stop after the last
  ([Play once, and know when it ended](../2d/sheets-and-tiles.md#play-once-and-know-when-it-ended)).
- Otherwise the animation follows what happened: frames 1 and 2 after a step, frame 0
  when standing.

**The end of the look about** is a few lines higher in the function, because it must be
handled before the chick decides whether it may walk:

From `examples/tiles/src/lib.rs`, lines 632-639:

```rust
    // The look about has shown its last picture: back to standing and walking.
    for message in finished.read() {
        if message.entity == entity && chick.looking {
            chick.looking = false;
            (scene.turned, scene.looks) = (!scene.turned, scene.looks + 1);
            *animation = SpriteAnimation::new(scene.chick, 0, 0, WALK_FRAME);
        }
    }
```

When a `Repeat::Once` animation has shown its last frame, the engine sends a
`SpriteAnimationFinished` message naming the entity. `finished` is a `MessageReader`,
Bevy's way to receive such news ([Messages](../bevy-in-brief.md#messages)). The game
needs no timer of its own for "0.6 seconds have passed": the animation says when it is
done. `scene.turned` is what the script reads to turn round.

**Up and down.**

From `examples/tiles/src/lib.rs`, lines 668-696:

```rust
    // Up and down.
    if intent.jump && chick.grounded && !chick.looking {
        chick.rising = JUMP;
    }
    chick.rising -= GRAVITY * seconds;
    let x = at.translation.x;
    let fall = chick.rising * seconds;
    if blocked(x, y + fall) {
        // Something is in the way: go as far as whole pixels allow, and stop.
        let step = fall.signum();
        for _ in 0..fall.abs() as u32 {
            if blocked(x, y + step) {
                break;
            }
            y += step;
        }
        (chick.grounded, chick.rising) = (fall < 0.0, 0.0);
    } else {
        y += fall;
        chick.grounded = false;
    }
    // Into the pit: back to the start.
    if y < scene.start.y - 400.0 {
        (at.translation.x, y) = (scene.start.x, scene.start.y);
    }
    if at.translation.y != y {
        at.translation.y = y;
    }
}
```

- `rising` is the chick's speed upwards. A jump sets it to 430; gravity takes 1200 away
  each second, every frame, also on the ground. So the chick is always trying to fall,
  and the grass refuses it every frame: that refusal is what `grounded` means.
- Unlike sideways, a refused fall is not simply dropped: the loop moves the chick down
  pixel by pixel until the next pixel is blocked. That lands its feet *exactly* on the
  grass every time, which the check "the chick stands on the grass" compares to the bit.
- `fall < 0.0` tells a landing from a bumped head: both stop the movement, only the first
  sets `grounded`.
- 400 pixels below the start is far under the screen: the pit. The chick is put back.
- The last `if` writes the place only when it changed. Writing to a component marks it
  as changed for Bevy, even when the same value is written, and work is done for what
  changed. A chick standing still should not look as if it had moved.

The height of a jump follows from the two constants: 430 × 430 ÷ (2 × 1200) is 77 pixels,
a little over two tiles.

### `follow`: the camera

From `examples/tiles/src/lib.rs`, lines 707-713:

```rust
    // The meadow starts at the screen's left edge when the camera is at 0.
    let furthest = meadow.size().x - 640.0;
    let x = bevy_math::ops::round(chick.translation.x.clamp(0.0, furthest));
    if camera.position.x != x {
        camera.position.x = x;
    }
}
```

`Camera2d` is a resource: the point of the world that is at the middle of the screen. It
starts at (0, 0), which is why the meadow's corner was put at x = −320: with the camera
at 0 the meadow begins at the screen's left edge. The camera takes the chick's x, kept
between 0 and the meadow's width less one screen, so it never shows what is beyond either
end. It is rounded so that the camera is always on a whole pixel
([Follow a character](../2d/sheets-and-tiles.md#follow-a-character)).

`hud`, the last system, is three lines that rewrite "Walked 0447" when the whole number
of pixels changed, remembered in a `Local` as in `forage`.

## What it checks

29 checks (`./x pc tiles --test`); the program prints each with `ok` or `FAIL`:

- the meadow is read from text: 60 by 16 tiles
- a point of the world finds its tile: grass under the start, a flower beside it
- grass, earth and stone are solid; flowers and signposts are not
- only the tiles on screen are sent
- everything is drawn
- the script walked the chick to the wall and it turned back
- the chick stands on the grass
- the animation showed standing, both steps and the hop
- the camera followed the chick, on whole pixels
- the chick is in the middle of the screen
- a child sprite follows its parent
- the meadow scrolls with the camera, texel for texel
- the hills scroll at half the camera's speed
- the clouds scroll at a quarter of the camera's speed
- the HUD stays put: its boxes are where they were put
- the chick's picture is not its own mirror
- flip x is the exact mirror, left to right
- flip y is the exact mirror, top to bottom
- flip x and y is the picture turned right round
- a frame from the middle of a sheet mirrors exactly too
- the built-in font measures 8 pixels a character
- the picture font has small letters of their own widths
- long text is wrapped into lines no wider than its box
- a shadow is drawn one font pixel right and down
- an outline is drawn around the letters
- left-aligned lines start at the entity
- right-aligned lines end at the entity
- centred lines are centred one by one
- picture is identical to the reference

What they prove, by group:

- **The map (the first three)** ask the `TileMap` questions and compare the answers with
  what `level.csv` says: its size; `tile_at` and `cell_at` for a point of the world (and
  0 for a point outside the map); `solid_at`, `is_solid` and `blocked`. Nothing is drawn
  for these.
- **"Only the tiles on screen are sent"** wants more than 100 tiles drawn and fewer than
  half of all tiles of the two maps. It proves that tiles off the screen are left out;
  it does not prove that *exactly* the visible ones are sent.
- **"Everything is drawn"** compares the engine's counts with 2 quads, 11 sprites and 6
  texts.
- **The walk (the next four)** prove the script's whole story: the chick reached the
  wall, looked about exactly once, turned (`Flip`) and walked back; it stands at exactly
  its starting height; all four frames of its sheet were shown at some time; the camera
  is at the chick's x, rounded. That last one proves less than its name: under the
  script's clock every step is exactly 3 pixels, so the chick's x is whole with or
  without the rounding (see the table below).
- **The picture, by pixels (the next six)** read the screen. The chick's down is at the
  middle of the screen; the flower's yellow centre is 38 pixels above it (the child
  followed); a row of the earth matches `tile_texel` texel for texel after scrolling;
  a line through the hills is hill or sky exactly where the hills' map says for *half*
  the scroll; each cloud on the screen is white at its middle for a *quarter* of it; and
  three pixels of the HUD's boxes have not moved. The cloud check looks only at clouds
  that are on the screen, and at one pixel of each.
- **Mirrors (the next five)** compare the four chicks of the second box pixel by pixel,
  2304 pixels each: mirrored in x, in y, and both. The first of the five makes sure the
  comparison means something: a picture that was its own mirror would pass the others
  for free. The signposts do the same for a frame that is not at the texture's edge.
- **Text (the next eight)** measure words with `measure_text` (the built-in font is 8
  pixels a character whatever the letter; the picture font's `ill` is narrower than
  `MMM`; the hint wraps to at least three lines no wider than its box) and read pixels
  for the shadow, the outline and the three ways of lining up.
- **"Picture is identical to the reference"** compares a checksum of the whole screen
  with `PAL_CRC32`. Any change to anything visible at frame 300 fails it, which makes it
  the widest net and the least telling: it says *that* the picture changed, not where.
  It runs only on a PAL screen. The number comes from the engine's software model of the
  graphics chip, which the PC and the web use; it has not been confirmed on a console.

## Ideas to change

Each change is one edit in `examples/tiles/src/lib.rs` (or `level.csv`). Try it with
`./x pc tiles --run` (F1 to watch the script) and `./x pc tiles --test`; put the files
back with `git checkout examples/tiles`. Almost any visible change fails the last check,
"picture is identical to the reference", as it should; the table names the *other*
checks that fail. The chapters have more to try for each feature:
[tile maps](../2d/sheets-and-tiles.md#tile-maps),
[the camera and parallax](../2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax),
[text](../2d/text.md).

| Change | What happens | How it was verified |
|---|---|---|
| A narrower box: `const HINT_WIDTH: u32 = 284;` becomes `180` | The hint wraps into five lines instead of four, and the box, which is measured from the words, is narrower and taller (the first picture below) | Run: only the reference picture fails; 28 pass |
| A stone in the way: in `level.csv`, third line from the bottom, `3,0,0,4,0,0,0,0,0,4,0,0,0,4,` becomes `3,0,0,4,0,0,0,0,0,4,0,0,3,4,` | A stone stands on the grass, 164 pixels' walk from the start. The script's chick meets it, looks about, walks back to the stone at the left end, looks about again and turns once more (the second picture below) | Run: "the script walked the chick to the wall and it turned back", "the camera followed the chick, on whole pixels", "the chick is in the middle of the screen" and the reference picture fail; 25 pass |
| Half speed: `const SPEED: f32 = 150.0;` becomes `75.0` | The chick has not reached the wall at frame 300 (it is at x = 336; the wall stops it at 436) | Run: "the script walked the chick to the wall and it turned back", "the animation showed standing, both steps and the hop" (the hop is only in the look about) and the reference picture fail; 26 pass |
| Nothing solid: delete `.with_solid(&SOLID)` (keep the `;`) | The chick falls through the grass, is put back at the start 400 pixels down, and falls again, for ever | Run: five checks fail ("grass, earth and stone are solid…", "the script walked…", "the chick stands on the grass", "the animation showed…", "the camera followed…"), then the checks stop with a panic and no totals: one of them reads the pixel where the chick is, and the chick is below the screen |
| No parent: delete the line `ChildOf(hen),` | The flower is no child any more. Its `Transform` now means a place in the world, (0, 38), and it stays there | Run: "a child sprite follows its parent" and the reference picture fail; 27 pass |
| A camera that is not rounded: `bevy_math::ops::round(chick.translation.x.clamp(0.0, furthest))` becomes `chick.translation.x.clamp(0.0, furthest)` | Nothing you can see in the script's run | Run: all 29 checks pass, the reference picture included. The script's clock makes every step exactly 3 pixels, so the chick is on whole pixels anyway; the check with "on whole pixels" in its name cannot tell that `round` is gone. A player on the real clock is where it matters |
| Hills that do not lag: `Parallax(Vec2::new(0.5, 1.0))` becomes `Parallax(Vec2::new(1.0, 1.0))` | The hills move with the meadow, as if painted on it | Not run: `checks` compares a line through the hills with the hills' map moved by *half* the scroll, so "the hills scroll at half the camera's speed" must fail |
| A chick that never turns: delete `flip.x = want < 0.0;` | Walking left, the chick still faces right | Not run: the check "the script walked the chick to the wall and it turned back" asks for `flip.x` |
| A broken level: delete one number (and its comma) from a line of `level.csv` | The game stops when it starts, with `level.csv: Ragged { row: … }` and the line's number | Not run: `TileMap::from_csv` in `crates/bevy_ps2/src/tilemap.rs` answers `Ragged` for a line with another count of numbers than the first; `setup` turns that into a panic |
| A higher jump: `const JUMP: f32 = 430.0;` becomes `600.0` | A jump rises 600 × 600 ÷ 2400 = 150 pixels instead of 77: more than the 128 pixels from the grass to the first ledge | Not run: `walk`. The script never jumps, so its checks do not depend on `JUMP` |

![The same moment with a narrower, taller box: the hint in five lines](../images/examples/tiles-narrow-box.png)
*`HINT_WIDTH` 180: compare the box with the first picture of this page, taken at the
same frame.*

![A single stone on the grass right of the chick, which faces left; Walked 0351 and the camera back at the left end](../images/examples/tiles-early-wall.png)
*A stone written into `level.csv`: at the same frame the chick has already met it, looked
about and turned back.*

## Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 511 |
| [Sprites](../2d.md#sprites) | `Flip` at `src/lib.rs` line 466 |
| [Sprite sheets and animation](../2d/sheets-and-tiles.md#sprite-sheets-and-animation) | `SpriteSheet` at `src/lib.rs` line 385; `SpriteAnimation` at line 465; `SpriteAnimationFinished` at line 621 |
| [Tile maps](../2d/sheets-and-tiles.md#tile-maps) | `TileMap` at `src/lib.rs` line 425 |
| [A scrolling 2D camera and parallax](../2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax) | `Camera2d` at `src/lib.rs` line 700; `Parallax` at line 446 |
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 486; `TextStyle` at line 479; `Align` at line 481; `VAlign` at line 482 |
| [Fonts from a picture](../2d/text.md#fonts-from-a-picture) | `FontId` at `src/lib.rs` line 386 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 400 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 580 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 582; `GamepadButton` at line 603 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 405 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 749 |
| [Tweens](../time/tweens.md#tweens) | `Repeat` at `src/lib.rs` line 656 |
- **Engine types:** [`Align`](../reference.md#align),
  [`Camera2d`](../reference.md#camera2d), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`Flip`](../reference.md#flip), [`FontId`](../reference.md#fontid),
  [`FrameStats`](../reference.md#framestats), [`Image`](../reference.md#image),
  [`Parallax`](../reference.md#parallax), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Repeat`](../reference.md#repeat),
  [`SpriteAnimation`](../reference.md#spriteanimation),
  [`SpriteAnimationFinished`](../reference.md#spriteanimationfinished),
  [`SpriteSheet`](../reference.md#spritesheet), [`Text`](../reference.md#text),
  [`TextStyle`](../reference.md#textstyle), [`TileMap`](../reference.md#tilemap),
  [`VAlign`](../reference.md#valign). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Ran on a real PlayStation 2 on 27 December 2026: 28 of the 29 checks passed, mirrored
sprites, scrolling and text among them. The one that failed was the picture: the chick,
0.003 of a pixel short of a whole one, was drawn a pixel to the left. That is fixed
([whole pixels](../2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax)) and
**has not been run there again yet**. What 2D costs on a console has not been measured;
[console-todo/2d.md](../../console-todo/2d.md) lists what is still to be looked at.

## Files

`examples/tiles/src/lib.rs` is the game; `src/level.csv` beside it is the meadow;
`src/main.rs` starts the game on a PC; `Cargo.toml` names it.

## See also

- [2D games](../2d.md): the rules of 2D, sprites, `Flip`.
- [Sprite sheets, tile maps and a scrolling camera](../2d/sheets-and-tiles.md): the
  chapter this game is the example of.
- [Text](../2d/text.md): `TextStyle`, wrapping, and fonts from a picture.
- [`forage`](forage.md): a simpler game with a sprite sheet, to read first.
- [`hopper`](hopper.md): the same kind of game in 3D.
- [Testing a game](../testing.md): checks, and clocks for tests.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
