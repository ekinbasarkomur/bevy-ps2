# Reference: the `bevy_ps2` plugin

Every public type of the `bevy_ps2` crate: what it is for, its fields and methods, and
a snippet. The list is checked against the crate's exports by `tools/check-docs.py`, so
nothing is missing; the exact signatures are in the generated API documentation
(`cargo doc -p bevy_ps2 --open`).

A game depends on `bevy_ps2` plus the individual Bevy crates it uses, with their default
features off (`bevy_ps2` switches on what they need):

```toml
[dependencies]
ps2-rt.workspace = true
bevy_ps2.workspace = true
bevy_app = { version = "0.20", default-features = false }
bevy_ecs = { version = "0.20", default-features = false }
bevy_input = { version = "0.20", default-features = false }
bevy_time = { version = "0.20", default-features = false }
bevy_transform = { version = "0.20", default-features = false }
bevy_math = { version = "0.20", default-features = false }
```

| Group | Types |
|---|---|
| [The plugin](#the-plugin) | [`Ps2Plugin`](#ps2plugin) |
| [Screen and frame](#screen-and-frame) | [`Display`](#display) · [`ClearColor`](#clearcolor) · [`Color`](#color) · [`FrameStats`](#framestats) · [`Profile`](#profile) |
| [2D](#2d) | [`Quad`](#quad) · [`Sprite`](#sprite) · [`Text`](#text) · [`TextureId`](#textureid) · [`Image`](#image) · [`ImageError`](#imageerror) |
| [3D](#3d) | [`Camera3d`](#camera3d) · [`Light`](#light) · [`Sun`](#sun) · [`Ambient`](#ambient) · [`BlobShadow`](#blobshadow) · [`Sky`](#sky) · [`Mesh`](#mesh) · [`Meshes`](#meshes) · [`MeshId`](#meshid) · [`Mesh3d`](#mesh3d) · [`AlphaMode`](#alphamode) · [`ObjError`](#objerror) |
| [Scenes from Blender](#scenes-from-blender) | [`Scenes`](#scenes) · [`SceneId`](#sceneid) · [`SceneError`](#sceneerror) · [`AnimationPlayer`](#animationplayer) · [`Skin`](#skin) · [`Collision`](#collision) |
| [Behaviour from custom properties](#behaviour-from-custom-properties) | [`Properties`](#properties) · [`Value`](#value) · [`SpawnPoint`](#spawnpoint) · [`Rotate`](#rotate) · [`ColliderMarker`](#collidermarker) · [`PropSpawn`](#propspawn) |
| [Sound](#sound) | [`Audio`](#audio) · [`Sound`](#sound-1) · [`SoundId`](#soundid) · [`Voice`](#voice) · [`MusicError`](#musicerror) |
| [Saves](#saves) | [`Saves`](#saves-1) · [`SaveError`](#saveerror) |

Things a game uses that are *not* in this crate: Bevy's own `App`, `Commands`, `Query`,
`Res`, `Time`, `Transform`, `GlobalTransform`, `Name`, `Gamepad` (see [Input](input.md));
and from `ps2-rt`: `entry!`, `println!`, `test::Checks` (see [Testing](testing.md)),
`fs` (see [Assets](assets.md)), `heap` and `float`.

## The plugin

### `Ps2Plugin`

Add it to the app and the app runs on a PS2, a PC and the web.

```rust
#![no_std]
use bevy_app::prelude::*;
use bevy_ps2::Ps2Plugin;

ps2_rt::entry!(main);

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}
```

What it sets up:

| | |
|---|---|
| Runner | One `App::update()` per TV frame (50 Hz PAL, 60 Hz NTSC); ends when a system sends `AppExit` |
| Time | Bevy's `TimePlugin`, driven by the CPU's cycle counter on the console. On PC and web the clock moves exactly one TV frame per frame |
| Input | Bevy's `InputPlugin`; the controller in port 1 as a `Gamepad` entity |
| Transforms | `GlobalTransform` for every entity, passed down from parents each frame (skipping trees in which nothing moved) |
| Resources | [`Display`](#display), [`ClearColor`](#clearcolor), [`FrameStats`](#framestats), [`Meshes`](#meshes), [`Scenes`](#scenes), [`Audio`](#audio), [`Light`](#light) |
| Systems | Controller reading in `First`; animation and `Rotate` in `PostUpdate`, then transforms, then bones; drawing, sound and the wait for the next frame in `Last` |

[`Saves`](#saves-1) is the one resource a game inserts itself, because it needs the
game's ID.

Your systems go in `Startup` and `Update` as in any Bevy app. A system that looks at
the *finished* previous frame (the checks in the examples) goes in `First`.

## Screen and frame

### `Display`

Resource. The screen and its textures.

| Member | |
|---|---|
| `screen: ps2_gs::Screen` | `screen.width` (always 640), `screen.height` (512 PAL, 448 NTSC), `screen.region` |
| `load_texture(width, height, &pixels) -> TextureId` | A texture from pixels made in code. Sides must be powers of two up to 256; each pixel is `0xAABBGGRR` with alpha `0x80` opaque and 0 transparent |
| `load_image(&Image) -> TextureId` | A decoded image of any size up to 512x512; one with at most 256 colours becomes a palette texture, a quarter of the size |
| `load_image_asset(name) -> Result<TextureId, ImageError>` | One of the game's `.qoi` pictures, by its name in `assets/` |
| `load_image_file(path) -> Result<TextureId, ImageError>` | A `.qoi` file by full path (`host:hero.qoi`, `mass:/art/hero.qoi`) |
| `texture_size(texture) -> (u32, u32)` | The picture's width and height in pixels |
| `load_font_image(&Image, cell) -> FontId` | A font from a picture of 16 by 6 cells of `cell` texels, widths measured from it; see [`FontId`](#fontid) |
| `load_font(texture, cell, &widths) -> FontId` | The same from a texture, with the 95 widths given |
| `measure_text(text, scale, &TextStyle) -> (i32, i32)` | Width and height in pixels a text takes with that style |
| `free_texture_kb() -> u32` | Kilobytes of video memory still free for textures |
| `uses_vu1() -> bool` | Whether 3D vertex work runs on the vector unit (false: on the main CPU) |

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let hero = display.load_image_asset("hero.qoi").expect("hero.qoi is missing");
    let (width, height) = display.texture_size(hero);
    commands.spawn((
        Sprite::new(hero, Vec2::new(width as f32, height as f32)),
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
}
```

Video memory is 4 MB for everything. After the two screen buffers about 1.5 MB is left
for textures in a 2D game and 0.9 MB in a 3D one (the depth buffer takes 640 KB).
Running out panics with `out of video memory: …`, on every platform alike. Textures
cannot be freed one by one.

### `ClearColor`

Resource: `ClearColor(pub Color)`. The colour the screen is cleared to before each
frame; black by default.

```rust
app.insert_resource(ClearColor(Color(120, 170, 230)));
```

### `Color`

`Color(pub u8, pub u8, pub u8)`: red, green, blue, each 0 to 255, as they appear on the
TV. (It is `ps2_gs::Rgb` under another name.) `color.pixel()` gives the value as it is
stored in the framebuffer, for comparing with pixels read back in a test.

### `FrameStats`

Resource. Counts and timings of the previous frame, for on-screen meters and checks.

| Field | |
|---|---|
| `frame: u32` | Frames presented so far |
| `work_micros: u32` | Microseconds of work in the last frame (all systems and drawing, not the wait for the next frame). Must stay under 20,000 (PAL) or 16,667 (NTSC) to hold full frame rate. **Only meaningful on the PS2** |
| `period_micros: u32` | Microseconds between the last two frames: the real frame period |
| `quads`, `sprites`, `texts: u32` | How many of each were drawn |
| `tiles: u32` | Tiles of [`TileMap`](#tilemap)s drawn: the ones on screen that are not empty |
| `triangles: u32` | 3D triangles handed to the graphics hardware: every triangle of each mesh in view (the vector unit drops the ones facing away or outside), plus the pieces the CPU cut from triangles that cross the edge of the view |
| `draw_3d_micros`, `draw_2d_micros: u32` | The part of `work_micros` spent drawing 3D and 2D |
| `profile: Profile` | Where the time went, in more detail |

```rust
fn meter(stats: Res<FrameStats>, mut texts: Query<&mut Text, With<Meter>>) {
    if stats.frame % 25 == 0 {
        for mut text in &mut texts {
            text.text = format!("{} US", stats.work_micros);
        }
    }
}
```

### `Profile`

Part of [`FrameStats`](#framestats): microseconds of the last frame by what was being
done. See [Performance](performance.md) for how to read it, and `examples/stress`.

| Field | |
|---|---|
| `systems_micros` | Everything before drawing. It is the sum of the next three |
| `early_micros` | From the start of the frame to the start of `PreUpdate`: the clock, the controller, Bevy's bookkeeping |
| `update_micros` | From there to the start of `PostUpdate`: the game's own systems |
| `late_micros` | From there to the start of drawing: animation, passing transforms down, bones |
| `collect_micros` | Listing what there is to draw |
| `cpu_micros`, `cpu_meshes` | Meshes at the edge of the view, whose crossing triangles the main CPU cuts: the time, and how many |
| `cpu_reasons: [u32; 3]` | Why they were on the CPU: reached the near plane; were mirrored (a negative scale); reached the sides of what the graphics chip can draw |
| `vu1_queue_micros`, `vu1_meshes` | Handing meshes to the vector unit: the time, and how many |
| `vu1_wait_micros` | Sending the queue and waiting for the vector unit and the graphics chip to finish |
| `culled_meshes` | Meshes skipped because they were out of view |

## 2D

In 2D, (0, 0) is the centre of the screen, +x is right, +y is up, and one unit is one
pixel. Quads, sprites and text are centred on their `Transform`'s translation (a tile
map starts at it); a higher `translation.z` is drawn on top, and that is the whole
layer rule. All 2D is drawn after, and over, the 3D scene. `Transform::scale` scales
quads and sprites. An entity with a parent is placed by its `GlobalTransform`, so it
follows the parent. The [`Camera2d`](#camera2d) scrolls all of it.

The guide to the parts below, step by step, is [2D games](2d.md). `Flip`, `SpriteSheet`,
`SpriteAnimation`, `TileMap`, `Camera2d`, `Parallax`, `TextStyle` and `FontId` are checked
on PC and web (`examples/tiles`) and **have not been run on a console yet**.

### `Quad`

Component. A filled rectangle.

| Field | |
|---|---|
| `size: Vec2` | Width and height in pixels |
| `color: Color` | |

```rust
commands.spawn((
    Quad { size: Vec2::new(84.0, 12.0), color: Color(240, 236, 220) },
    Transform::from_xyz(0.0, -220.0, 1.0),
));
```

`examples/quads` (500 of them), `examples/bricks` (a whole game of them),
`examples/sparks` (as particles).

### `Sprite`

Component. A textured rectangle, blended over what is behind it by the texture's alpha.

| Field | |
|---|---|
| `texture: TextureId` | From one of [`Display`](#display)'s loaders |
| `size: Vec2` | Width and height on screen; the texture is stretched to fit, without smoothing |
| `region: Option<(u32, u32, u32, u32)>` | The part of the texture to show, as (left, top, right, bottom) in texels; `None` is all of it. This is how one texture holds many animation frames |
| `tint: Color` | Multiplies the texture's colour; white leaves it unchanged |
| `opacity: u8` | 255 is as opaque as the texture says, 0 invisible |

`Sprite::new(texture, size)` is the whole texture, untinted and opaque.

```rust
// Frame 3 of a sheet of 16x16 frames side by side, drawn three times as large.
commands.spawn((
    Sprite { region: Some((48, 0, 64, 16)), ..Sprite::new(sheet, Vec2::splat(48.0)) },
    Transform::from_xyz(0.0, 0.0, 2.0),
));
```

`examples/sprites` (sizes, tints, opacity), `examples/forage` (animation frames),
`examples/pictures` (pictures from files).

### `Flip`

Component. Mirrors the `Sprite` on the same entity inside its rectangle.

| Field | |
|---|---|
| `x: bool` | Mirrored left to right |
| `y: bool` | Mirrored top to bottom |

`Flip::X` and `Flip::Y` are the two alone; `Flip::default()` is not mirrored. Exact to
the texel at 1 to 8 times the picture's size, in whole multiples.

```rust
commands.spawn((Sprite::new(hero, Vec2::splat(48.0)), Flip::X, Transform::default()));
```

### `SpriteSheet`

A value (not a component): how the frames lie in a texture that holds many. Frames are
counted from 0 at the top left, row by row.

| Field | |
|---|---|
| `texture: TextureId` | |
| `frame: (u32, u32)` | Width and height of one frame, in texels |
| `columns`, `rows: u32` | The grid |
| `margin: u32` | Texels between the texture's edge and the first frame |
| `spacing: u32` | Texels between one frame and the next |

| Method | |
|---|---|
| `SpriteSheet::grid(texture, frame_width, frame_height, columns, rows)` | Frames that touch, from the top-left corner |
| `.with_margin(margin, spacing)` | The same sheet with gaps |
| `.frames()` | How many frames |
| `.region(frame)` | The frame's part of the texture, for `Sprite::region` |
| `.sprite(frame, size)` | A `Sprite` showing that frame |

```rust
let hero = SpriteSheet::grid(texture, 16, 16, 4, 2);
commands.spawn((hero.sprite(5, Vec2::splat(48.0)), Transform::default()));
```

### `SpriteAnimation`

Component, beside a `Sprite`. Shows frames of a sheet one after another: each frame the
plugin (in `PostUpdate`) sets the sprite's `texture` and `region`. Nothing is allocated.

| Field | |
|---|---|
| `sheet: SpriteSheet` | |
| `frames: Frames` | `Frames::Range { first, last }` (both included) or `Frames::List(&'static [u32])` |
| `frame_seconds: f32` | Seconds each frame is shown |
| `repeat: Repeat` | `Loop` (default), `Once` (stops on the last frame and sends a message), `PingPong` (there and back) |
| `speed: f32` | 1 is as `frame_seconds` says, 2 twice as fast, 0 standing still |
| `paused: bool` | |

| Method | |
|---|---|
| `SpriteAnimation::new(sheet, first, last, frame_seconds)` | A loop over a run of frames |
| `SpriteAnimation::from_list(sheet, &[..], frame_seconds)` | Frames in any order |
| `.with_repeat(repeat)` | |
| `.play(first, last)` | Switches frames; does nothing if they are already playing |
| `.restart()` | Back to the first frame |
| `.frame()`, `.finished()` | The sheet frame showing; whether a `Once` animation has ended |
| `.advance(seconds)` | Moves it on by hand (the plugin does this); true when a `Once` animation ends |

```rust
commands.spawn((
    hero.sprite(0, Vec2::splat(48.0)),
    SpriteAnimation::new(hero, 1, 4, 0.1),
    Transform::default(),
));
```

### `SpriteAnimationFinished`

Message. Sent once when a `Repeat::Once` animation has shown its last frame for its
time. `entity` is the one it was on. Read it with `MessageReader<SpriteAnimationFinished>`.

### `Frames`

Which frames a [`SpriteAnimation`](#spriteanimation) shows: see its table.

### `Repeat`

What a [`SpriteAnimation`](#spriteanimation) does after its last frame: see its table.

### `TileMap`

Component. A grid of tiles from one texture. The entity's `Transform` is the map's
**top-left corner**; `translation.z` is its layer; rotation and scale are ignored. Each
cell holds a number: 0 for nothing, `n` for frame `n - 1` of the sheet. Only the tiles
on screen are sent to the graphics chip, as one run of sprites.

| Field | |
|---|---|
| `sheet: SpriteSheet` | The tile pictures |
| `tile_size: (u32, u32)` | Width and height of a tile on screen, in pixels |
| `tint: Color`, `opacity: u8` | As for a `Sprite`, for the whole map |

| Method | |
|---|---|
| `TileMap::from_csv(sheet, tile_size, text)` | Reads rows of numbers separated by commas; `Err(TileMapError)` says what is wrong and where |
| `TileMap::new(sheet, tile_size, columns, rows)` | An empty map |
| `.with_solid(&[1, 2, 3])`, `.set_solid(tile, bool)`, `.is_solid(tile)` | Which tile numbers block the way |
| `.columns()`, `.rows()`, `.size()` | Cells, and pixels on screen |
| `.tile(column, row)`, `.set_tile(column, row, tile)` | One cell; outside the map reads as 0 |
| `.cell_at(at, point)` | The cell under a point of the world (`at` is the map's `Transform`) |
| `.tile_at(at, point)`, `.solid_at(at, point)` | The tile there, and whether it is solid |
| `.blocked(at, centre, size)` | Whether a rectangle centred on `centre` overlaps a solid tile; touching does not count |

Tile numbers go up to 1023 and a map has at most 65536 cells (256 by 256). The numbers are
allocated once, when the map is made.

```rust
let map = TileMap::from_csv(tiles, (32, 32), include_str!("level.csv"))
    .unwrap_or_else(|error| panic!("level.csv: {error:?}"))
    .with_solid(&[1, 2, 3]);
commands.spawn((map, Transform::from_xyz(-320.0, 256.0, 1.0)));
```

### `TileMapError`

Why text could not be read as a map: `Empty`, `Ragged { row }` (a row shorter or longer
than the first), `BadNumber { row, column }` (not a number from 0 to 1023), `TooLarge`.

### `Camera2d`

Resource. `position: Vec2` is the point of the 2D world at the centre of the screen;
the default (0, 0) is the plain screen. Moving it scrolls every quad, sprite, tile map
and text, by whole pixels. It has nothing to do with [`Camera3d`](#camera3d).

```rust
fn follow(mut camera: ResMut<Camera2d>, heroes: Query<&Transform, With<Hero>>) {
    if let Ok(hero) = heroes.single() {
        camera.position.x = hero.translation.x.round();
    }
}
```

### `Parallax`

Component. `Parallax(Vec2)`: how much of the [`Camera2d`](#camera2d)'s movement the
entity follows, left-right and up-down. Without it an entity moves with the world,
(1, 1). `Parallax::FIXED`, (0, 0), stays put on the screen: scores and menus.
`Parallax(Vec2::new(0.5, 1.0))` moves at half speed sideways: far hills.

### `Text`

Component. Text in the built-in font.

| Field | |
|---|---|
| `text: String` | Capitals, digits and punctuation from space to underscore. Small letters are drawn as capitals, anything else as `?` |
| `scale: i32` | Each character is `8 * scale` pixels wide and tall |
| `color: Color` | |

`Text::new("SCORE 100", 2, Color(255, 255, 255))`. To change the words, write to
`text.text`; do it only when they differ, since writing marks the component as changed
and `format!` allocates. `examples/menu` builds whole screens from it. `\n` starts a new
line. Alone, a `Text` is centred on its entity as a block; a [`TextStyle`](#textstyle)
beside it lines it up, wraps it and changes its font.

### `TextStyle`

Component, beside a `Text`. How the text is laid out and drawn; everything is off by
default.

| Field | |
|---|---|
| `align: Align` | `Left`: every line starts at the entity; `Centre` (default): every line is centred on it; `Right`: every line ends at it |
| `valign: VAlign` | `Top`, `Centre` (default) or `Bottom`: where the lines together are relative to the entity |
| `wrap: u32` | Lines longer than this many pixels are broken between words; 0 is never |
| `shadow: Option<Color>` | A copy one font pixel right and down, behind the text |
| `outline: Option<Color>` | Copies one font pixel up, down, left and right, behind the text |
| `font: Option<FontId>` | A font from `Display::load_font`; `None` is the built-in one |

```rust
commands.spawn((
    Text::new("Lives 3", 2, Color(255, 255, 255)),
    TextStyle { align: Align::Left, valign: VAlign::Top, shadow: Some(Color(0, 0, 0)), ..Default::default() },
    Parallax::FIXED,
    Transform::from_xyz(-300.0, 240.0, 10.0),
));
```

`display.measure_text(text, scale, &style)` gives the width of the widest line and the
height of all lines, in pixels, as that style would draw them.

### `Align`

`Left`, `Centre`, `Right`: see [`TextStyle`](#textstyle).

### `VAlign`

`Top`, `Centre`, `Bottom`: see [`TextStyle`](#textstyle).

### `FontId`

Names a font made from a picture: the 95 characters from space to `~` in
a grid of cells, sixteen to a row and six rows, each character at the left of its cell.
Small and `Copy`. Use it in `TextStyle::font`.

```rust
// Widths measured from the picture: the drawing plus one texel; the space half a cell.
let font = display.load_font_image(&picture, (8, 10));
// Or with widths of your own, in texels, one per character:
let font = display.load_font(texture, (8, 10), &widths);
```

### `TextureId`

Names a texture loaded through [`Display`](#display). Small and `Copy`: keep it in a
resource or a component.

### `Image`

A decoded picture (`ps2_image::Image`): `width`, `height` and `pixels`, each pixel
`0xAABBGGRR` with alpha `0x80` opaque. `Image::from_qoi(&bytes)` reads a QOI file, for
example one built into the program:

```rust
let logo = Image::from_qoi(include_bytes!("../assets/logo.qoi")).unwrap();
let texture = display.load_image(&logo);
```

### `ImageError`

Why a picture could not be loaded: `File(ps2_rt::fs::Error)` (it could not be read) or
`Format(ps2_image::Error)` (it is not a usable QOI image: `NotQoi`, `BadSize`,
`Truncated`).

## 3D

Conventions are Bevy's: right-handed, +y up, a camera looks along its −z axis, and a
triangle faces you when its corners run counter-clockwise. One unit is one metre in the
examples. Spawning a [`Camera3d`](#camera3d) turns 3D on (and with it the depth buffer).

### `Camera3d`

Component. The viewpoint; position and direction come from the entity's `Transform`.
The first camera found is used.

| Field | Default | |
|---|---|---|
| `fov_degrees: f32` | 60 | Vertical field of view. The picture is 4:3 |
| `near: f32` | 1 | Nearest distance drawn |
| `far: f32` | 100 | Farthest distance drawn. Keep `far / near` under about 200: depth has 16 bits |

```rust
commands.spawn((
    Camera3d { fov_degrees: 55.0, near: 0.5, far: 70.0 },
    Transform::from_xyz(0.0, 3.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
));
```

A level from Blender brings its own camera. To use yours instead, remove the
`Camera3d` component from the level's (`examples/hopper`, `examples/scene`).

### `Light`

Resource. One light shining in a direction, like the sun, plus light that reaches
everything.

| Field | Default | |
|---|---|---|
| `direction: Vec3` | (−0.4, −1, −0.6) | The direction the light travels in |
| `ambient: f32` | 0.3 | Brightness of surfaces the light does not reach: 0 black, 1 no shading at all |

A scene's sun sets the direction when the scene is spawned.

This is the lighting a game gets without asking: one white light, worked out on the
vector unit in 70 cycles a triangle. Two things go beyond it. A level looks best, and
costs least, with its light **baked**: painted or baked into vertex colours in Blender
and shown as it is ([`Mesh3d::unlit`](#mesh3d); see
[Baked light](BLENDER.md#baked-light)). And what moves through such a level can be lit
in colour, by [`Sun`](#sun)s and an [`Ambient`](#ambient). `examples/dusk` does both.

### `Sun`

Component. A coloured light that shines in one direction everywhere: along its
entity's own −z axis. A sun placed in Blender arrives as an entity with this component,
with Blender's colour and strength.

| Field | Default | |
|---|---|---|
| `color: Color` | | The light's colour: white lights a surface in its own colour |
| `brightness: f32` | 1 | 1 shows a surface that faces the sun in its full colour; more is brighter, up to full white |

Suns light nothing until the [`Ambient`](#ambient) resource exists: until then the one
white [`Light`](#light) does. Up to three suns shine at once; with more, the three
brightest are used. `Sun::new(color)` has brightness 1.

```rust
// Coloured lighting: a low orange sun and a weaker blue one from the other side.
app.insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)));

commands.spawn((
    Sun::new(Color(255, 137, 63)),
    Transform::default().looking_to(Vec3::new(0.8, -0.45, -0.4), Vec3::Y),
));
commands.spawn((
    Sun { color: Color(124, 160, 255), brightness: 0.8 },
    Transform::default().looking_to(Vec3::new(-0.86, -0.37, -0.37), Vec3::Y),
));
```

A sun is an entity like any other: turn its `Transform` and the light turns, change its
colour and the light changes, on the next frame.

### `Ambient`

Resource. The light that reaches every surface from all around, in two colours: `sky`
from above and `ground` from below (the light the ground throws back). A surface facing
straight up gets `sky`, one facing straight down gets `ground`, a wall gets halfway
between.

**Inserting this resource switches lighting from the one white [`Light`](#light) to
coloured lights**: every mesh that is not [`unlit`](#mesh3d) is then lit by the
[`Sun`](#sun)s plus this. Without it nothing changes, and a level's suns only set the
white light's direction, as before.

| | |
|---|---|
| `Ambient::new(sky, ground)` | Two colours |
| `Ambient::flat(color)` | The same colour from every side |

The colour of a lit corner is the mesh's colour times
`sky/ground mix + sun 1 + sun 2 + sun 3`, each sun counted by how squarely the surface
faces it, and stopped at full brightness per channel. With a texture, a channel can
reach twice the texture's own brightness. Coloured lighting runs a second program on
the vector unit, 82 cycles a triangle instead of 70; baked meshes and games without an
`Ambient` keep the first.

### `BlobShadow`

Component. A soft, round, dark patch on the ground under the entity: the cheapest
shadow there is, and enough to make a moving thing sit in the world.

| Field | Default (`BlobShadow::new(radius)`) | |
|---|---|---|
| `radius: f32` | | The patch's radius in metres |
| `darkness: u8` | 150 | How dark its middle is: 0 nothing, 255 black. It fades to nothing at the rim |
| `reach: f32` | 4 | The height above the ground at which the shadow has faded away |
| `ground: Option<f32>` | `None` | `None`: the floor is found in the collision of the levels loaded with `Scenes::load_level`. `Some(height)`: a flat floor at that height, for a game without one |

```rust
commands.spawn((
    Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
    BlobShadow::new(0.6),
    Transform::from_xyz(0.0, 2.0, 0.0),
));
```

The floor is the one [`Collision::ground`](#collision) finds straight below the
entity's position (a floor up to 0.3 m above it still counts), and the patch lies flat
on that surface, tilted with it on a ramp. Over a hole there is no shadow. The patch is
twelve black triangles mixed over the picture after everything solid is drawn, so it
darkens whatever is there and the depth buffer keeps it off things in front. It does
not bend over an edge: at the rim of a platform part of it hangs in the air, which at
this size is hard to see. Each shadow costs one floor look-up and twelve triangles on
the main CPU, and the first one in a frame makes the vector unit finish its queue
early; a dozen are cheap, hundreds are not what this is for.

### `Sky`

Resource. The sky behind everything 3D, in three colours that stay with the horizon as
the camera looks up and down. Without it the background is the
[`ClearColor`](#clearcolor).

| Field | |
|---|---|
| `top: Color` | Straight overhead, and everything higher than 30° above the horizon |
| `horizon: Color` | At the horizon |
| `below: Color` | From a little under the horizon downwards: what shows where the level ends |

```rust
// Night overhead, the last orange at the horizon, dark land below.
app.insert_resource(Sky::new(Color(30, 28, 58), Color(230, 120, 70), Color(24, 20, 30)));
```

It is drawn first, without depth, as five shaded bands across the screen: a dozen
triangles, whatever the level. A camera that looks a little down, as most do, sees only
the first 10 to 20 degrees above the horizon, so the colour between `horizon` and `top`
is most of what shows: pick `horizon` for the mood. The horizon is drawn level; a camera
that rolls keeps a level sky.

### `Mesh`

Triangles in space, shared by any number of [`Mesh3d`](#mesh3d) entities.

| Constructor | |
|---|---|
| `Mesh::cube(size)`, `Mesh::cuboid(Vec3)` | A box centred on the origin |
| `Mesh::sphere(radius, rings, segments)` | A ball with texture coordinates that wrap a picture round it once |
| `Mesh::new(positions, triangles)` | From corner positions and triangles (three `u16` indices each, counter-clockwise seen from outside) |
| `Mesh::from_obj(text)` | From a Wavefront OBJ file's text: positions, texture coordinates and faces |
| `Mesh::merged(&[(mesh, offset, color)])` | Several meshes as one, each part with its own colour |

| Builder method | |
|---|---|
| `.with_uvs(Vec<Vec2>)` | Texture coordinates, one per position, 0..1 across and down |
| `.with_normals(Vec<Vec3>)` | Smooth-shading directions from a 3D program, one per position, instead of the ones worked out from the triangles |
| `.with_face_colors(Vec<Color>)` | A colour per triangle, multiplied with the entity's |
| `.with_corner_colors(Vec<Color>)` | A colour per position (vertex painting), multiplied in too |
| `.with_bone_weights(Vec<[u8; 3]>)` | For a mesh bent by bones; scenes set this up themselves |

`mesh.triangle_count()` says how many triangles it has.

### `Meshes`

Resource. All meshes of the game.

```rust
fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    let cube = meshes.add(Mesh::cube(2.0));
    let tree = meshes.load_obj("tree.obj").expect("tree.obj");   // a file in assets/
    commands.spawn((Mesh3d::new(cube, Color(220, 60, 60)), Transform::default()));
    commands.spawn((Mesh3d::new(tree, Color(255, 255, 255)), Transform::from_xyz(4.0, 0.0, 0.0)));
}
```

`add(mesh) -> MeshId`, `load_obj(name) -> Result<MeshId, ObjError>`,
`get(id) -> Option<&Mesh>`.

### `MeshId`

Names a mesh in [`Meshes`](#meshes). `Copy`.

### `Mesh3d`

Component. Draws a mesh at the entity's place in the world (its `GlobalTransform`, so
children follow their parents), lit by the [`Light`](#light), or by the
[`Sun`](#sun)s and the [`Ambient`](#ambient) once that exists.

| Field | Default | |
|---|---|---|
| `mesh: MeshId` | | |
| `color: Color` | | The mesh's colour; multiplied with its texture and its face or corner colours (white leaves them unchanged) |
| `texture: Option<TextureId>` | `None` | A picture wrapped over the mesh, which needs texture coordinates |
| `smooth: bool` | false | Shade smoothly across faces (round things) instead of each face flat |
| `alpha_mode: AlphaMode` | `Opaque` | What alpha does; see below |
| `opacity: u8` | 255 | How solid the mesh is; matters with `AlphaMode::Blend` |
| `repeat: bool` | true | Texture coordinates outside 0..1 tile the texture (true) or stop at its edge |
| `double_sided: bool` | false | Draw triangles seen from behind too |
| `unlit: bool` | false | Baked: ignore every light and show the colour, the corner colours and the texture exactly as they are |

`Mesh3d::new(mesh, color)` with `.smooth()` and `.textured(texture)`; the other fields
are set directly:

```rust
let mut pane = Mesh3d::new(quad, Color(170, 220, 255));
pane.alpha_mode = AlphaMode::Blend;
pane.opacity = 110;
pane.double_sided = true;
commands.spawn((pane, Transform::from_xyz(0.0, 1.0, 0.0)));
```

Keep the scale of a mesh entity the same along all three axes: lighting assumes it.

### `AlphaMode`

What a mesh does with alpha (the texture's alpha times the mesh's opacity).

| Variant | |
|---|---|
| `Opaque` | Alpha is ignored. The fastest; the default |
| `Cutout(u8)` | Pixels with alpha below the number are left out, the rest are solid: leaves, fences. Costs almost nothing |
| `Blend` | Pixels are mixed over what is behind them: glass, water. Such meshes are drawn last, farthest first |

### `ObjError`

Why a model file could not be read: `BadNumber`, `BadIndex` (a face names a corner that
does not exist), `TooLarge` (more than 65,536 corners), `Empty` (no faces) or
`File(ps2_rt::fs::Error)`.

## Scenes from Blender

How the files are made is in [From Blender to the PS2](BLENDER.md); this is the code
side.

### `Scenes`

Resource. Every scene loaded so far.

| Method | |
|---|---|
| `load(path, &mut display, &mut meshes) -> Result<SceneId, SceneError>` | Loads a scene file with its textures and meshes; `path` is its place in `assets/` with `.scn` for `.glb` (`props/PROP_Barrel.scn`). A file loaded before is not loaded again |
| `load_level(name, ..) -> Result<SceneId, SceneError>` | `levels/LVL_<name>` with `collision/COL_<name>` if there is one, and the props its `PropSpawn` objects ask for |
| `load_bytes(&bytes, ..)` | Like `load`, from a scene file already in memory (`include_bytes!`) |
| `spawn(scene, &mut commands) -> Entity` | Makes the scene's entities. Returns the root, which every top-level object is a child of: move it to move everything, despawn it to remove everything. The root carries the scene's [`AnimationPlayer`](#animationplayer) |
| `spawn_under(scene, root, &mut commands)` | The same under an entity of your own (which needs a `Transform`) |
| `collision(level) -> Option<&Collision>` | What to collide with in a level loaded by `load_level` |
| `objects(scene)` | The scene's objects as they are in the file: name, `Transform` relative to the parent, [`Properties`](#properties). For reading what a level says without spawning it |
| `object_count(scene) -> usize` | |
| `animations(scene)` | The names of its animations, in file order |
| `animation(scene, name) -> Option<usize>` | The number of the animation called `name`, for `AnimationPlayer::play` |
| `animation_length(scene, number) -> f32` | In seconds |

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    let level = scenes.load_level("Pond", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the level: {error:?}"));
    scenes.spawn(level, &mut commands);
    // Where the level says the player starts, without waiting for its entities.
    let start = scenes.objects(level)
        .find(|(_, _, properties)| properties.has("SpawnPoint"))
        .map(|(_, at, _)| at.translation);
}
```

Each object becomes an entity with a `Name`, a `Transform` and its parent. Mesh objects
get a [`Mesh3d`](#mesh3d) (one child more per extra material), the first camera a
[`Camera3d`](#camera3d), the first sun sets the [`Light`](#light), and custom
properties become [components](#behaviour-from-custom-properties).

### `SceneId`

Names a loaded scene. `Copy`.

### `SceneError`

Why a scene could not be loaded: `File(ps2_rt::fs::Error)` (the `.scn` could not be
read: check the name and the folder), `Format` (not a scene, cut short, or a version
this engine does not read: rebuild so the converter runs again) or
`Texture(ImageError)` (one of its textures could not be loaded).

### `AnimationPlayer`

Component, on the entity a scene was spawned on or under. Plays one of the scene's
animations on its entities.

| Member | |
|---|---|
| `time: f32` | Seconds into the animation |
| `speed: f32` | 1 normal, 2 twice as fast, 0 paused, negative backwards |
| `repeat: bool` | Start over at the end, or stop on the last pose |
| `play(number) -> &mut Self` | Starts an animation from its beginning. Objects it does not move return to their rest pose |
| `stop()` | Stops animating; objects stay as they are |
| `playing() -> Option<usize>` | |
| `scene() -> SceneId` | The scene these entities were spawned from |
| `entity(index) -> Option<Entity>` | The entity spawned for the scene's object number `index` |
| `clone_for_another_animation()` | A second player for the same entities, to put on another entity and play a second animation at the same time (on different objects) |

```rust
fn walk_or_idle(scenes: Res<Scenes>, mut players: Query<(&mut AnimationPlayer, &Player)>) {
    for (mut animation, player) in &mut players {
        let name = if player.moving { "Walk" } else { "Idle" };
        let wanted = scenes.animation(animation.scene(), name);
        if wanted.is_some() && animation.playing() != wanted {
            animation.play(wanted.unwrap());
        }
    }
}
```

A freshly spawned player plays nothing: start one in a system that looks for
`Added<AnimationPlayer>` (`examples/scene`, `examples/gallery`). `examples/puppet` is a
viewer for all of this.

### `Skin`

Component, given by `Scenes::spawn` to every mesh that has an armature in Blender. It
makes the mesh follow its bones, which are ordinary entities that animations move.
Nothing is set up by hand. `bone_count()` and `bounds()` (the box around the bent mesh
this frame, in the mesh's own space; `None` before the first frame) are there for
checks and for curiosity. See [Bones](BLENDER.md#bones) for the modelling rules.

### `Collision`

What to collide with in a level: the triangles of its `COL_` collection and of its
`ColliderMarker` objects. Get it from `Scenes::collision`.

| Method | |
|---|---|
| `ground(point, step) -> Option<f32>` | The height of the floor under `point`: the highest walkable surface that is not above the point by more than `step` (the height of a ledge one can step onto). `None` over a hole or outside the level |
| `push_out(centre, radius) -> Vec3` | Moves a ball out of any wall it overlaps and returns where it ends up. Call it with where the player wants to be: sliding along walls comes for free |
| `len()`, `is_empty()` | The number of collision triangles |

Walking, as the starter does it:

```rust
let mut wanted = at.translation + step;
if let Some(collision) = scenes.collision(game.level) {
    // Walls push a ball at waist height back out; the floor sets the height.
    let waist = collision.push_out(wanted + Vec3::Y * 0.6, 0.4);
    wanted = Vec3::new(waist.x, wanted.y, waist.z);
    if let Some(floor) = collision.ground(wanted + Vec3::Y * 0.6, 0.0) {
        wanted.y = floor;
    }
}
at.translation = wanted;
```

Jumping and falling are in `examples/hopper`. A surface counts as floor when it is
within 60° of level and as wall otherwise. A surface is floor whichever way it faces,
so the underside of a slab is "ground" for a point below it: give `ground` a point at
or above the feet, never far below.

## Behaviour from custom properties

Custom properties set on objects in Blender arrive on their entities.

### `Properties`

Component: `Properties(pub Vec<(String, Value)>)`. All of an object's custom
properties, the four the engine understands and any of your own.

| Method | |
|---|---|
| `has(name) -> bool` | |
| `number(name) -> Option<f32>` | The property as a number, if it is one (a switch arrives as 1 or 0) |
| `text(name) -> Option<&str>` | The property as text, if it is text |

```rust
fn doors(doors: Query<(&Properties, &GlobalTransform)>) {
    for (properties, at) in &doors {
        if let Some(target) = properties.text("LeadsTo") {
            // a door at `at.translation()` that leads to the level called `target`
        }
    }
}
```

### `Value`

A property's value: `Value::Number(f32)` or `Value::Text(String)`.

### `SpawnPoint`

Component, from the property `SpawnPoint` (any value): where the player starts.

```rust
fn place(spawn_points: Query<&GlobalTransform, With<SpawnPoint>>) {
    if let Some(start) = spawn_points.iter().next().map(|at| at.translation()) { /* … */ }
}
```

### `Rotate`

Component, from the property `Rotate` (a number): `Rotate { speed }` turns the entity
about its own up axis by `speed` radians a second; negative turns the other way. A game
can add it to any entity of its own as well.

### `ColliderMarker`

Component, from the property `ColliderMarker` (any value): the object is part of its
level's [`Collision`](#collision) and is not drawn. For blocking something without a
`COL_` shape of its own, like the pond in `examples/scene`.

### `PropSpawn`

Component, from the property `PropSpawn` (a prop's name): `PropSpawn { prop }`. The
collection `PROP_<prop>` is spawned as this entity's child when the level is, with an
[`AnimationPlayer`](#animationplayer) on this entity if the prop has animations.
Despawning the entity removes the prop.

## Sound

Described with more room in [Sound and music](audio.md).

### `Audio`

Resource. Plays sounds through a mixer with 8 voices, and music from a file.

| Method | |
|---|---|
| `add(Sound) -> SoundId` | Stores a sound for playing later |
| `load_wav(name) -> Option<SoundId>` | Loads one of the game's `.wav` files whole |
| `play(sound, volume) -> Option<Voice>` | Plays it once at `volume` (0..=255) |
| `play_looped(sound, volume) -> Option<Voice>` | Plays it over and over until stopped |
| `set_volume(voice, volume)`, `set_pitch(voice, per_mille)`, `stop(voice)`, `is_playing(voice)` | Change or stop one playback. Pitch 1000 is as recorded, 2000 an octave higher, 500 one lower (50 to 8000) |
| `play_music(name, repeat) -> Result<(), MusicError>` | Starts music from a file, replacing any already playing |
| `stop_music()`, `set_music_volume(volume)`, `music_seconds() -> Option<f32>` | |
| `peak() -> i16` | The loudest sample of the last frame's mix, 0 to 32767 |
| `available() -> bool` | False if the console's sound driver could not be loaded: the game then runs silent |

```rust
fn setup(mut audio: ResMut<Audio>) {
    let ping = audio.add(Sound::tone(880, 120, 200));
    audio.play(ping, 255);
    let _ = audio.play_music("theme.wav", true);
}
```

### `Sound`

A short recording in memory: 16-bit, mono, 24,000 samples a second (`samples: Vec<i16>`).

| Constructor | |
|---|---|
| `Sound::tone(frequency, millis, volume)` | A steady tone with a short fade at both ends |
| `Sound::noise(millis, volume)` | A burst of noise that dies away: a thud, a crash |
| `Sound::from_wav(&bytes)` | From a WAV file: uncompressed, 8 or 16 bits, mono or stereo, any rate |

### `SoundId`

Names a sound added to [`Audio`](#audio). `Copy`.

### `Voice`

One playback in progress, returned by `play` and `play_looped`: use it to change or
stop that playback. `Copy`. Once the sound has ended the voice does nothing.

### `MusicError`

Why music did not start: `File` (the file could not be opened) or `Format` (not a WAV
with 16-bit mono samples at 24,000 a second).

## Saves

Described with more room in [Saves](saves.md).

### `Saves`

Resource, inserted by the game: `Saves::new(game_id, title)`. `game_id` is the disc's
ID (`SLUS_990.21`), which names the save folder; `title` is what the console's browser
shows (up to 32 letters, digits and spaces).

| Method | |
|---|---|
| `store(name, &bytes) -> Result<(), SaveError>` | Writes a save, replacing one of the same name. The game stands still meanwhile |
| `load(name) -> Result<Vec<u8>, SaveError>` | Reads it back |
| `exists(name) -> bool` | |

```rust
app.insert_resource(Saves::new("SLUS_990.21", "Launch Counter"));

fn save(mut saves: ResMut<Saves>, progress: Res<Progress>) {
    if saves.store("progress", &progress.to_bytes()) == Err(SaveError::NoCard) {
        // carry on without saving
    }
}
```

### `SaveError`

`NoCard` (the folder could not be made or written: no memory card, a full or
unformatted one, or a platform without saves), `NotFound` (no save by that name), or
`BadName` (use up to 31 letters, digits, `-` or `_`).
