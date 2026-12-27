# Sprite sheets, tile maps and a scrolling camera

Three things a 2D game with a world needs: animation from a sheet of frames, a level
made of tiles, and a camera that follows the player over a world wider than the screen.

## Sprite sheets and animation

A walking character is several pictures shown one after another. Loading each as its own
texture would waste video memory and code. The usual answer is a **sprite sheet**: one
texture with many pictures of the same size in a grid. Each picture in it is a **frame**.

```text
 one texture, 64 by 16 texels: the chick of `tiles`
+----------------+----------------+----------------+----------------+
|    frame 0     |    frame 1     |    frame 2     |    frame 3     |
|   standing     |    step one    |    step two    |     a hop      |
+----------------+----------------+----------------+----------------+
  16 texels each; frames count from the top left, row by row
```

A [`SpriteSheet`](../reference.md#spritesheet) describes the grid once, so that a picture
is picked by its number. A [`SpriteAnimation`](../reference.md#spriteanimation) shows a run
of those pictures one after another on its entity's sprite.

### Describe the sheet

`tiles` loads two textures and says how each is cut up:

From `examples/tiles/src/lib.rs`, lines 417-420:

```rust
let tiles = display.load_texture(64, 32, &tile_sheet());
let tiles = SpriteSheet::grid(tiles, 16, 16, 4, 2);
let chick = display.load_texture(64, 16, &chick_sheet());
let chick = SpriteSheet::grid(chick, 16, 16, 4, 1);
```

`SpriteSheet::grid(texture, frame_width, frame_height, columns, rows)`: the tile sheet
has frames of 16 by 16 texels, four to a row, two rows (eight tiles); the chick's has
four frames in one row. A `SpriteSheet` is a plain value, not a component, and it is
`Copy`: keep it in a resource or hand it to whatever needs it. It costs nothing.

### One frame as a sprite

`sheet.sprite(frame, size)` is a `Sprite` that shows one frame. The clouds of `tiles`
are frame 6 of the tile sheet (the seventh tile: frames count from 0), stretched to 96
by 48 pixels:

From `examples/tiles/src/lib.rs`, lines 452-457:

```rust
commands.spawn((
    Cloud,
    tiles.sprite(6, Vec2::new(96.0, 48.0)),
    Parallax(Vec2::new(0.25, 1.0)),
    Transform::from_xyz(x, top - y, 0.5),
));
```

`sheet.region(frame)` gives the same frame as a `Sprite::region`, for a sprite that
already exists. A frame number past the end of the sheet counts on from the start again.

If the frames of a sheet do not touch each other, say so:
`.with_margin(margin, spacing)` gives the texels around the grid, and between frames.

### Play an animation

The smallest animation is in `forage`, whose beetle moves its legs:

From `examples/forage/src/lib.rs`, lines 256-266:

```rust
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

`SpriteAnimation::new(sheet, first, last, frame_seconds)`: frames 0 to 1, each for an
eighth of a second, over and over. The component sits beside a `Sprite` on the same
entity. Every frame the engine moves each animation on by the frame's time and writes
the picture that is due into that sprite's `texture` and `region`. Nothing is allocated,
and nothing else is needed: no system of yours.

The animation's code is taken into the game when the first `SpriteAnimation` appears;
a game without one has none of it.

### Switch between animations

A character has more than one animation. Do not replace the component each frame: call
`play(first, last)`, which does nothing when those frames are already playing. So it can
be said every frame, as a rule rather than an event. The beetle's sheet has two frames
for each of the four ways it can face, and one line picks the pair:

From `examples/forage/src/lib.rs`, lines 354-358:

```rust
// The legs move only while the beetle does, through the two pictures for the way it faces.
if legs.paused == walking {
    legs.paused = !walking;
}
legs.play(beetle.facing * 2, beetle.facing * 2 + 1);
```

`paused` holds the picture while the beetle stands. The chick of `tiles` has the same
idea in two branches, "walk while stepping, else stand":

From `examples/tiles/src/lib.rs`, lines 659-666:

```rust
if !chick.looking {
    // Asking for what is already playing changes nothing, so this can be said every frame.
    if stepped {
        animation.play(1, 2);
    } else {
        animation.play(0, 0);
    }
}
```

### Play once, and know when it ended

Some animations run once: an explosion, a wave, a look about. Give the animation
`Repeat::Once`: it stops on its last frame and sends the message
[`SpriteAnimationFinished`](../reference.md#spriteanimationfinished) when that frame has had
its time. When the chick of `tiles` meets a wall it looks about, with frames that are
not neighbours in the sheet:

From `examples/tiles/src/lib.rs`, lines 68-69:

```rust
/// The look about: a hop, standing, a hop, standing.
const LOOK: [u32; 4] = [3, 0, 3, 0];
```

From `examples/tiles/src/lib.rs`, lines 653-656:

```rust
// Met a wall: look about once, which ends with a message.
(chick.against_wall, chick.looking) = (true, true);
*animation = SpriteAnimation::from_list(scene.chick, &LOOK, LOOK_FRAME)
    .with_repeat(Repeat::Once);
```

`from_list` takes the frames in any order (the list must be a constant of the program).
The same system reads the message at the top of a later frame and puts things back:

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

A message is read with a `MessageReader<SpriteAnimationFinished>` parameter; each
message carries the `entity` whose animation ended, so one reader serves any number of
animated things.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `SpriteSheet::grid(texture, width, height, columns, rows)` | | Frames that touch, from the top-left corner, counted row by row |
| `.with_margin(margin, spacing)` | 0, 0 | Texels around the grid, and between frames |
| `sheet.sprite(frame, size)`, `sheet.region(frame)` | | A `Sprite` showing one frame, or that frame's part of the texture |
| `SpriteAnimation::new(sheet, first, last, frame_seconds)` | | A loop over a run of frames, both ends included |
| `SpriteAnimation::from_list(sheet, &[..], frame_seconds)` | | Frames in any order |
| `repeat` (`.with_repeat(..)`) | `Repeat::Loop` | `Once` stops on the last frame and sends [`SpriteAnimationFinished`](../reference.md#spriteanimationfinished); `PingPong` goes there and back |
| `speed` | 1 | 2 is twice as fast, 0 stands still |
| `paused` | `false` | Holds the picture |
| `.play(first, last)` | | Switches frames; does nothing if they are already playing, so it can be called every frame |
| `.restart()` | | Back to the first frame; a finished `Once` animation plays again |
| `.frame()`, `.finished()` | | The sheet frame showing now; whether a `Once` animation has ended |

### Try changing

The first four rows were run on `tiles` (29 checks); the last two follow from the code
they name.

| Change | What you see | What the checks report |
|---|---|---|
| The look about with `Repeat::Loop` instead of `Repeat::Once` | The chick reaches the wall and looks about for ever: no message is sent, so `looking` is never cleared | "the script walked the chick to the wall and it turned back" fails, and the picture check |
| `LOOK_FRAME` `0.15` → `0.6` | A slow look about: each of its four pictures stays for 0.6 seconds, and the chick is still at the wall when the checks run | "the script walked the chick to the wall and it turned back" fails, and the picture check |
| `animation.play(1, 2)` → `animation.play(1, 3)` | The walk has three pictures: the chick hops at every third one | Only "picture is identical to the reference" fails |
| `WALK_FRAME` `0.12` → `0.5` | The feet move about four times more slowly | Only "picture is identical to the reference" fails (run together with two other changes that touch no animation check) |
| The clouds as `tiles.sprite(14, ..)` instead of `tiles.sprite(6, ..)` | Nothing: the sheet has 8 frames and 14 counts on from the start to 6 | From `SpriteSheet::region` in `crates/bevy_ps2/src/sheet.rs`: the same region, so all 29 pass |
| `animation.speed = 0.0` on any animation | The picture stands still, as with `paused` | From `SpriteAnimation::advance` in the same file: it returns before any time is added |

### Common mistakes

- **The animation starts again every frame and never gets past its first picture:** the
  component is replaced every frame (`*animation = SpriteAnimation::new(..)`). Use
  `animation.play(first, last)` for what may be asked every frame, and replace the
  component only at the moment something starts, as `tiles` does at the wall.
- **Nothing waits for the message:** `SpriteAnimationFinished` is sent only by an
  animation with `Repeat::Once`. A looping one never ends.
- **The wrong picture shows:** frames count from 0, row by row. Tile numbers in a
  [tile map](#tile-maps) count from 1, because 0 means "nothing" there: tile `n` is frame
  `n - 1`.
- **Neighbouring frames bleed into each other:** the sheet is drawn at a size that is
  not a whole multiple of its own. Leave a gap of transparent texels between frames and
  describe it with `.with_margin`.
- **The entity has an animation but shows nothing:** it has no `Sprite`. Spawn
  `sheet.sprite(first_frame, size)` beside the animation.

### Used in

Every example in which `SpriteSheet`, `SpriteAnimation`, `Frames` or
`SpriteAnimationFinished` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`embers`](../particles/examples.md#the-embers-example) | `SpriteSheet` at `examples/embers/src/lib.rs` line 137 | A sheet of two 8 by 8 frames, kept in a resource |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `SpriteSheet` at `examples/extras/src/lib.rs` line 272; `SpriteAnimation` at line 275 | A two-frame animation on a billboard, a picture standing in the 3D world |
| [`forage`](../examples/forage.md) | `SpriteSheet` at `examples/forage/src/lib.rs` line 264; `SpriteAnimation` at line 264 | The beetle's legs: two frames for each way it faces, paused while it stands |
| [`platformer`](bodies.md#the-platformer-example) | `SpriteSheet` at `examples/platformer/src/lib.rs` line 307 | The pictures of its map |
| [`screens`](../ui/screens.md#the-screens-example) | `SpriteSheet` at `examples/screens/src/lib.rs` line 178 | A sheet of two small icons; the heart of its HUD is frame 0 |
| [`states`](../animation/states.md#the-states-example) | `SpriteSheet` at `examples/states/src/lib.rs` line 414; `SpriteAnimation` at line 418 | The sprite that follows the figure's state |
| [`tiles`](../examples/tiles.md) | `SpriteSheet` at `examples/tiles/src/lib.rs` line 385; `SpriteAnimation` at line 465; `SpriteAnimationFinished` at line 621 | The chick: stand, walk, and a look about played once whose message turns it round; tiles and clouds are frames of a second sheet |

### What it costs

- Console status: `SpriteSheet` and `SpriteAnimation` have **run on a real
  PlayStation 2** in [`tiles`](../examples/tiles.md#console-status).
- A sheet costs nothing; an animation is a few instructions per animated sprite per
  frame (an estimate, not measured). Nothing is allocated while it plays.
- A frame list (`Frames::List`) is part of the program: `&'static [u32]`.
- After a very long pause the animation does not replay everything it missed: at most
  1,024 frame changes are made up in one step (`SpriteAnimation::advance` in
  `crates/bevy_ps2/src/sheet.rs`).

## Tile maps

A level drawn as one big picture would not fit in video memory, and you could not ask it
"is there ground here?". A **tile map** solves both. The level is a grid of cells, and
each cell holds a number that picks a small square picture (a **tile**) from one sprite
sheet. A few tiles, repeated, make a level far larger than the screen, and the grid of
numbers is also what the game asks when a character walks.

A [`TileMap`](../reference.md#tilemap) is a component. In a cell, 0 means nothing, and `n`
means frame `n - 1` of the sheet.

### Write the level as text

The level is text: one line per row, one number per cell, with commas between. A small
one, as a sketch (with a sheet in which 1 is grass, 2 earth, 3 stone and 4 a flower):

```text
0,0,0,0,0,0,0,0
0,0,0,3,3,0,0,0
0,4,0,0,0,0,4,0
1,1,1,1,1,1,1,1
2,2,2,2,2,2,2,2
```

You can read the picture in it: two stone blocks in the air, two flowers, grass on
earth. The level of `tiles` is `examples/tiles/src/level.csv`, 60 numbers wide and 16
lines high. Spaces, empty lines and a comma at the end of a line are ignored.

**From Tiled:** the text is what the map editor Tiled writes inside
`<data encoding="csv">` of a layer in a `.tmx` file, for a map with one tileset: copy it
out. Tiled's JSON and its "export as CSV" (which counts from 0 and writes -1 for nothing)
are not read.

### Make the map

From `examples/tiles/src/lib.rs`, lines 424-427:

```rust
// The meadow, from text. Its bottom edge is the screen's, whatever the screen's height.
let meadow = TileMap::from_csv(tiles, (TILE, TILE), include_str!("level.csv"))
    .unwrap_or_else(|error| panic!("level.csv: {error:?}"))
    .with_solid(&SOLID);
```

- `tiles` is the `SpriteSheet` of the tile pictures (16 by 16 texels each).
- `(TILE, TILE)` is the size of a tile **on screen**, in pixels: 32 by 32 here, so each
  texel is doubled.
- `include_str!("level.csv")` puts the text into the program when it is built. (It can
  also be read from a file at run time with `ps2_rt::fs::asset`.)
- `from_csv` returns a `Result`: text with a mistake in it gives an `Err` that says what
  is wrong and where. The example stops with that message, which is right for a level
  that is part of the program.
- `.with_solid(&SOLID)` marks tile numbers as solid: here 1, 2 and 3, the grass, the
  earth and the stone. Flowers and signposts are scenery.

Then the map is spawned like anything else:

From `examples/tiles/src/lib.rs`, line 449:

```rust
commands.spawn((Meadow, meadow, Transform::from_xyz(corner.x, corner.y, 1.0)));
```

**The `Transform` of a tile map is its top-left corner**, not its middle: a map grows
right and down from there, like the text it was written as. `corner` is worked out so
that the map's bottom edge is the screen's:

From `examples/tiles/src/lib.rs`, line 428:

```rust
let corner = Vec2::new(left, meadow.size().y - top);
```

The z is the map's layer, as for a sprite. Rotation and scale are ignored: `tile_size`
says how large a tile is.

### A map made in code

A map can also start empty and be filled by a loop. The far hills of `tiles` are a second
map from the same sheet:

From `examples/tiles/src/lib.rs`, lines 432-448:

```rust
// The hills, made in code: a column of earth-coloured tiles under each top. They
// follow the camera at half its speed, so they need only be 40 tiles wide.
let mut hills = TileMap::new(tiles, (TILE, TILE), 40, meadow.rows());
for column in 0..hills.columns() {
    let height = [3, 4, 5, 5, 4, 3, 2, 3, 4, 6, 6, 5, 3, 2, 2, 3][column as usize % 16];
    let peak = hills.rows() - 2 - height;
    hills.set_tile(column, peak, 6);
    for row in peak + 1..hills.rows() {
        hills.set_tile(column, row, 5);
    }
}
commands.spawn((
    Hills,
    hills,
    Parallax(Vec2::new(0.5, 1.0)),
    Transform::from_xyz(corner.x, corner.y, 0.0),
));
```

`TileMap::new(sheet, tile_size, columns, rows)` is all zeros; `set_tile(column, row,
tile)` puts a tile in a cell (column 0 is the left one, row 0 the top one). The same call
changes a map while the game runs: it is how a block is broken or a door opened.

### Ask the map

Walking is a question to the map, asked with the map entity's `Transform` and a point or
a rectangle of the world. `tiles` wraps the one it needs in a closure:

From `examples/tiles/src/lib.rs`, line 629:

```rust
let blocked = |x: f32, y: f32| meadow.blocked(meadow_at, Vec2::new(x, y), BODY);
```

`blocked(at, centre, size)` says whether a rectangle `size` pixels large, centred on
`centre`, overlaps a solid tile. Touching an edge does not count, so a body can stand
exactly on the ground. `BODY` is 24 by 42 pixels, a little smaller than the 48-pixel
picture of the chick. A step left or right is then made whole or not at all:

From `examples/tiles/src/lib.rs`, lines 641-657:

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
// ...
}
```

Up and down come second, as a separate step. If the whole fall is blocked, the chick goes
down pixel by pixel as far as it can, and lands:

From `examples/tiles/src/lib.rs`, lines 672-688:

```rust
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
```

Moving on x and on y in two steps, asking `blocked` for each, is the whole trick: a
character slides along walls and lands on floors, in about thirty lines.

| Question | Answer |
|---|---|
| `map.tile_at(at, point)` | The tile number under a point of the world; 0 for nothing or outside the map |
| `map.solid_at(at, point)` | Whether that tile is solid |
| `map.cell_at(at, point)` | Its column and row, or `None` outside the map |
| `map.blocked(at, centre, size)` | Whether a rectangle overlaps a solid tile (touching an edge does not count) |
| `map.tile(column, row)`, `map.set_tile(column, row, tile)` | By cell: read a cell, or change it |
| `map.columns()`, `map.rows()`, `map.size()` | How many cells; and the whole map's size in pixels |
| `map.is_solid(tile)`, `map.set_solid(tile, bool)` | Whether a tile number blocks the way; change it |

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `TileMap::from_csv(sheet, tile_size, text)` | | Reads the rows; `Err(`[`TileMapError`](../reference.md#tilemaperror)`)` says what is wrong and where |
| `TileMap::new(sheet, tile_size, columns, rows)` | all cells 0 | An empty map, filled with `set_tile(column, row, tile)` |
| `tile_size` | | Width and height of a tile on screen, in pixels |
| `tint`, `opacity` | white, 255 | As for a sprite, for the whole map |
| `.with_solid(&[..])`, `.set_solid(tile, bool)` | none solid | Which tile numbers block the way. Tile 0, an empty cell, is never solid |
| `Transform::translation` | | The map's top-left corner, and in `z` its layer; rotation and scale are ignored |

The four things `from_csv` can report:

| `TileMapError` | Meaning |
|---|---|
| `Empty` | The text has no numbers in it |
| `Ragged { row }` | This row (counted from 0) is not as long as the first one |
| `BadNumber { row, column }` | What stands there is not a number from 0 to 1023 |
| `TooLarge` | More than 65,536 cells |

### Try changing

The first three rows were run on `tiles` (29 checks); the last two follow from
`TileMap::from_csv` in `crates/bevy_ps2/src/tilemap.rs`.

| Change | What you see | What the checks report |
|---|---|---|
| `SOLID` without the stone: `const SOLID: [u16; 2] = [1, 2];` | The chick walks straight through the stone blocks, never looks about, and falls into the pit behind them | "the script walked the chick to the wall and it turned back", "the chick stands on the grass" and "the animation showed standing, both steps and the hop" fail, and the picture check. ("grass, earth and stone are solid; flowers and signposts are not" still passes: it does not ask about a stone) |
| Take one number out of a line of `level.csv` | The program stops as it starts, with `level.csv: Ragged { row: 13 }` (for line 14) | No check is printed; the test run ends with "TIMEOUT or crash before a result" |
| Write `9` where a signpost (`8`) stands | A piece of grass in its place: the sheet has 8 frames, and a frame number past the end counts on from the start. It is not solid, so the chick walks through it | Only "picture is identical to the reference" fails |
| Write `-1` or `1024` in a cell | The program stops with `level.csv: BadNumber { row, column }`, naming the cell | No check is printed |
| Add an empty line, spaces, or a comma at the end of a line | Nothing: they are ignored | All 29 pass: the map is the same |

### Common mistakes

- **The map is half a screen away from where you expected:** its `Transform` is the
  top-left corner, not the middle. For a map that fills a 640-pixel-wide screen from the
  left, x is −320.
- **The character falls through the ground:** the tile it stands on is not in
  `with_solid`, or the question was asked with the wrong `Transform` (it must be the
  **map** entity's, not the character's).
- **The character sinks a pixel into the floor or hovers:** it was moved by the whole
  fall and then pushed back. Step pixel by pixel when the fall is blocked, as the code
  above does.
- **The picture is the wrong tile:** tile `n` is frame `n - 1`, because 0 is "nothing".
  The first picture of the sheet is tile 1.
- **The program stops with `level.csv: Ragged { row: 13 }`:** line 14 of the text has
  more or fewer numbers than the first line. Rows count from 0.
- **Text exported from Tiled as CSV gives `BadNumber`:** that export writes −1 for empty
  cells. Copy the layer's data out of the `.tmx` file instead.

### Used in

Every example in which `TileMap` or `TileMapError` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`platformer`](bodies.md#the-platformer-example) | `TileMap` at `examples/platformer/src/lib.rs` line 307 | The map its hero runs on |
| [`tiles`](../examples/tiles.md) | `TileMap` at `examples/tiles/src/lib.rs` line 425 | A meadow read from `level.csv` with solid tiles to stand on and bump into, and a second map of far hills made in code |

### What it costs

- Console status: **run on a real PlayStation 2** in
  [`tiles`](../examples/tiles.md#console-status); what a screen of tiles costs there has
  not been measured.
- Only the tiles on screen are sent to the graphics chip, in one run of sprites, so a
  map can be far larger than the screen at no cost per frame. `tiles` has a check for
  it ("only the tiles on screen are sent"). A tile is 4 register writes where a sprite
  costs 7 (an estimate until measured).
- Tile numbers go up to 1023; a map has at most 65,536 cells (256 by 256, for example).
  The numbers are allocated once, when the map is made.
- One layer per map (use two maps with different `z`, as `tiles` does), no animated
  tiles (call `set_tile`), no tiles mirrored per cell.
- The drawing code is taken into the game when the first `TileMap` appears: a game that
  never spawns one has no tile map code and spends no time on it.

## A scrolling 2D camera and parallax

So far the world was the screen. For a level wider than the screen you need to choose
which part of it is shown. [`Camera2d`](../reference.md#camera2d) is that choice: a
resource that holds the point of the 2D world that is at the centre of the screen. Move
it, and every quad, sprite, tile map and text moves the other way.

Some things must not move with the world: the score should stay in its corner, and far
hills should move more slowly than the ground, which is what makes them look far away
(**parallax**). A [`Parallax`](../reference.md#parallax) component on an entity says how
much of the camera's movement it follows.

### Follow a character

Every game with `Ps2Plugin` has the `Camera2d` resource; it starts at (0, 0), where
nothing changes for anything. A system writes to it. This is the whole camera of
`tiles`:

From `examples/tiles/src/lib.rs`, lines 698-713:

```rust
/// The camera keeps the chick in the middle, but does not look past the meadow's ends.
fn follow(
    mut camera: ResMut<Camera2d>,
    chicks: Query<&Transform, With<Chick>>,
    meadows: Query<&TileMap, With<Meadow>>,
) {
    let (Ok(chick), Ok(meadow)) = (chicks.single(), meadows.single()) else {
        return;
    };
    // The meadow starts at the screen's left edge when the camera is at 0.
    let furthest = meadow.size().x - 640.0;
    let x = bevy_math::ops::round(chick.translation.x.clamp(0.0, furthest));
    if camera.position.x != x {
        camera.position.x = x;
    }
}
```

- `ResMut<Camera2d>` asks for the camera, to change it.
- `chick.translation.x` is where the chick is in the world. Making that the camera's x
  puts the chick in the middle of the screen.
- `.clamp(0.0, furthest)` stops the camera at the level's ends, so the screen never
  shows what is beside the map. The map starts at the screen's left edge when the camera
  is at 0, and is `meadow.size().x` pixels wide; the screen is 640.
- `round` keeps the camera on whole pixels.
- Only x is written: this game scrolls sideways. `position.y` works the same way.

In `main` the system is put after the one that moves the chick
(`(control, walk, follow, hud).chain()`), so the camera uses this frame's position, not
the last one's.

### Things that move less, or not at all

From `examples/tiles/src/lib.rs`, lines 443-448:

```rust
commands.spawn((
    Hills,
    hills,
    Parallax(Vec2::new(0.5, 1.0)),
    Transform::from_xyz(corner.x, corner.y, 0.0),
));
```

`Parallax(Vec2::new(0.5, 1.0))`: sideways the hills follow half of the camera's
movement; up and down all of it. The clouds, further off still, have `0.25`. Because the
hills move at half speed they need only be 40 tiles wide for a meadow of 60.

A HUD is everything with `Parallax::FIXED` (which is (0, 0): follows nothing) and a high
z. `tiles` makes itself a closure for that:

From `examples/tiles/src/lib.rs`, lines 477-478:

```rust
// Everything from here on is the HUD: it stays put on the screen.
let hud = |x: f32, y: f32, z: f32| (Parallax::FIXED, Transform::from_xyz(x, top - y, z));
```

and uses it for every text, box and sprite of the HUD, for example
`hud(-310.0, 10.0, 10.0)`: 10 pixels in from the screen's top-left corner, in layer 10.
The same `Parallax::FIXED` works on a `Quad`, a `Sprite`, a `Text` and a `TileMap`.

```text
 camera.position.x = 400          what the screen shows
                                   +--------------------------+
 meadow   (no Parallax, 1.0)       | moved 400 pixels left    |
 hills    (Parallax 0.5)           | moved 200 pixels left    |
 clouds   (Parallax 0.25)          | moved 100 pixels left    |
 HUD      (Parallax::FIXED, 0)     | not moved                |
                                   +--------------------------+
```

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Camera2d::position` | (0, 0) | The point of the 2D world at the centre of the screen |
| no `Parallax` | (1, 1) | The entity is part of the world and moves with it |
| `Parallax(Vec2)` | | How much of the camera's movement the entity follows, left-right and up-down. `Parallax(Vec2::new(0.5, 1.0))`: half speed sideways |
| `Parallax::FIXED` | (0, 0) | Stays put on the screen: scores and menus |

The camera moves things by whole pixels: each entity is moved by the camera's position
times its factor, rounded. So tiles and sprites stay in step, and nothing shimmers.

A place becomes whole pixels when it is drawn. One less than a 32nd of a pixel short of a
whole pixel counts as that pixel, because a console's sums are cut off where a PC's are
rounded: 267 steps of 3 pixels are 801 on a PC and 800.996 on a console. Without that
rule a sprite that has walked to 801 would be drawn at 800 there.

### Try changing

Every row was run on `tiles` (29 checks). The first three were one run, the next two
another.

| Change | What you see | What the checks report |
|---|---|---|
| The HUD's closure with `Parallax(Vec2::ONE)` instead of `Parallax::FIXED` | The whole HUD slides off to the left as the chick walks right (picture below) | "the HUD stays put: its boxes are where they were put" fails, and with it every check that reads a pixel of the HUD: the four about mirroring, "a shadow is drawn…", "an outline is drawn…" and the three about aligned lines; and the picture check |
| The hills with `Parallax(Vec2::new(1.0, 1.0))` | The hills move as fast as the meadow and no longer look far away; their map, 40 tiles wide, would end two thirds of the way along the meadow of 60 | "the hills scroll at half the camera's speed" fails |
| The clouds with `Parallax(Vec2::new(0.0, 1.0))` | The clouds stand still on the screen, like the HUD | "the clouds scroll at a quarter of the camera's speed" fails, and the picture check |
| `follow` without `.clamp(0.0, furthest)` | At the start the chick is in the middle and the screen shows empty sky to the left of the meadow, 112 pixels of it | No check about the camera fails: at the check's frame the chick is at x = 179, inside the limits |
| `follow` without `round` | Nothing you can see: the drawing rounds each thing's shift to whole pixels itself (`draw` in `crates/bevy_ps2/src/render.rs`) | "the camera followed the chick, on whole pixels" still passes (run with two other changes; only the picture check failed) |

![The tiles example with its HUD shifted left: the title is gone and the text box is cut off by the screen's edge](../images/2d/tiles-hud-scrolls.png)
*`tiles` without `Parallax::FIXED` on its HUD, after the camera has moved 179 pixels. The
flower in the air belongs to another experiment of the same run: it lost its parent
(see the table under [Sprites](../2d.md#sprites)).*

### Common mistakes

- **The score scrolls away with the level:** it has no `Parallax::FIXED`.
- **The character leaves the screen:** nothing writes to `Camera2d`, or the system that
  does runs before the one that moves the character. Chain them.
- **The screen shows empty space past the end of the level:** clamp the camera between 0
  and the level's width minus 640.
- **A child of a HUD entity scrolls:** `Parallax` is read on each entity by itself (the
  function `placed` in `crates/bevy_ps2/src/render.rs`); it is not passed down. Give the
  child its own `Parallax::FIXED`, as the heart icon of `screens` has.
- **Collision is wrong after scrolling:** it should not be. The camera changes only
  where things are *drawn*; `Transform`s, and so `TileMap::blocked`, stay in world
  coordinates.

### Used in

Every example in which `Camera2d` or `Parallax` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`guards`](../sight/guards.md#the-guards-example) | `Camera2d` at `examples/guards/src/lib.rs` line 482; `Parallax` at line 527 | The camera of its radar; words held still with `Parallax::FIXED` |
| [`playground`](../blender/playground.md#the-playground-example) | `Camera2d` at `examples/playground/src/lib.rs` line 477; `Parallax` at line 189 | The strip's camera is moved by the property `Follow2d`; the marks scroll with it, the texts do not |
| [`screens`](../ui/screens.md#the-screens-example) | `Parallax` at `examples/screens/src/lib.rs` line 485 | Holds a heart icon of its HUD in place with `Parallax::FIXED` |
| [`tiles`](../examples/tiles.md) | `Camera2d` at `examples/tiles/src/lib.rs` line 700; `Parallax` at line 446 | The camera follows the chick along the meadow; hills at half speed, clouds at a quarter, and the whole HUD fixed |

### What it costs

- Console status: **run on a real PlayStation 2** in
  [`tiles`](../examples/tiles.md#console-status).
- Its cost on a console is put at none (an estimate until measured): one subtraction for
  each thing drawn.
- It scrolls only: `position` is its one setting. There is no zoom and no rotation.
- It has nothing to do with [`Camera3d`](../reference.md#camera3d); 2D is always drawn
  after, and over, the 3D scene.
