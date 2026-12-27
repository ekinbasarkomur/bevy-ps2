# Pictures: files, colours and three examples

What a picture file becomes in a 2D game, the `.full.png` name that keeps every colour,
and guided tours of the three examples that draw pictures: `pictures`, `fullcolour` and
`sprites`.

## The `pictures` example

### What it shows

Pictures loaded from QOI files while the program runs, and one picture built into the
program, which needs no file access at all. It is the place to copy from when your art
comes from files: it shows the loading, the error when a file is missing, a picture whose
sides are not powers of two, and a half-transparent picture (a soft shadow).

![A landscape with three paper lanterns of growing size and their shadows; one more lantern below](../images/examples/pictures.png)
*`pictures`: the hills (100 by 60 texels, shown four times as large), a lantern at 1, 2
and 3 times its size with a soft shadow under each, and the built-in lantern at the
bottom left.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc pictures --run` |
| In a browser | `./x web pictures --run` |
| On a console | `./x ps2 pictures --release --run` |
| Its checks | `./x pc pictures --test`, `./x web pictures --test`, `./x ps2 pictures --release --test` |

### Controls

None: nothing moves and nothing reads the controller. The picture stands still.

### Its assets

`examples/pictures/assets/` holds three files, already in the format the game reads:

| File | Size | What it is |
|---|---|---|
| `hills.qoi` | 100 by 60 | A sky, a sun and two rows of hills; its sides are not powers of two on purpose |
| `lantern.qoi` | 48 by 64 | A paper lantern on a transparent background |
| `shade.qoi` | 8 by 8 | A black square whose alpha grows towards its middle: a soft shadow |

They are drawn by `examples/pictures/make-assets.py`, in plain Python, so that the art
can be made again without a paint program. Each picture is a function that returns a
width, a height and a list of (red, green, blue, alpha) pixels; the last lines write them
with the repository's QOI writer:

From `examples/pictures/make-assets.py`, lines 73-77:

```python
os.makedirs(os.path.join(here, "assets"), exist_ok=True)
for name, (w, h, px) in {"lantern": lantern(), "hills": hills(), "shade": shade()}.items():
    data = qoi.encode(w, h, px)
    open(os.path.join(here, "assets", name + ".qoi"), "wb").write(data)
    print(f"{name}.qoi: {w}x{h}, {len(data)} bytes")
```

To change a picture, edit its function and run `python3 examples/pictures/make-assets.py`,
then build again. In your own game you would more likely put a `.png` into `assets/` and
let the build convert it.

### A tour of the source

Everything is in `examples/pictures/src/lib.rs`. Read it from `main`:

From `examples/pictures/src/lib.rs`, lines 37-46:

```rust
fn main() {
    println!("pictures");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Loaded>()
        .add_systems(Startup, setup)
        .add_systems(First, checks)
        .run();
}
```

- `Ps2Plugin` is the engine: the screen, the controller, the drawing.
- `ClearColor` is the colour behind everything.
- `init_resource::<Loaded>()` makes a resource of the example's own, in which `setup`
  notes what happened while loading, so that `checks` can report it later.
- `setup` runs once, in `Startup`. `checks` is in `First` (the start of every frame) and
  does nothing except on frame 20. There is no `Update` system: nothing moves.

**Loading.** `setup` begins with a closure that loads one file and counts it, or prints
why it could not:

From `examples/pictures/src/lib.rs`, lines 49-61:

```rust
let mut load = |display: &mut Display, name: &str| match display.load_image_file(name) {
    Ok(texture) => {
        loaded.files += 1;
        Some(texture)
    }
    Err(error) => {
        println!("could not load {name}: {error:?}");
        None
    }
};
let hills = load(&mut display, "host:hills.qoi");
let lantern = load(&mut display, "host:lantern.qoi");
let shade = load(&mut display, "host:shade.qoi");
```

`load_image_file` takes a full path. `host:` is the device the development machine's
files are on: on a console they come over the network, on a PC from the run folder, and
on the web the page has them ready. It returns `Ok(texture)` or `Err(error)`; the closure
turns that into an `Option`, so a missing file costs one picture, not the program. (A
game would normally call `load_image_asset("hills.qoi")`, which finds the file wherever
the game was started from; see [Assets by name](../assets.md#assets-by-name).)

**A picture inside the program.** The lantern is loaded a second time, from bytes that
the compiler put into the program itself:

From `examples/pictures/src/lib.rs`, lines 62-64:

```rust
// The same lantern, built into the program instead of read from a file.
let built_in = Image::from_qoi(include_bytes!("../assets/lantern.qoi"))
    .map(|image| display.load_image(&image));
```

`include_bytes!` copies the file into the program when it is built. `Image::from_qoi`
decodes it and `display.load_image` copies it into video memory. This needs no file at
run time, at the price of a larger program.

**What can go wrong.** Two deliberate mistakes are made and their results kept:

From `examples/pictures/src/lib.rs`, lines 69-73:

```rust
loaded.missing_is_error = matches!(
    display.load_image_file("host:no-such-picture.qoi"),
    Err(ImageError::File(_))
);
loaded.garbage_is_error = Image::from_qoi(b"this is not a picture").is_err();
```

A file that is not there is `ImageError::File`; bytes that are not a QOI picture are an
error from `Image::from_qoi` (through a loader, `ImageError::Format`).

**Showing them.** Each picture that loaded becomes one or more sprites:

From `examples/pictures/src/lib.rs`, lines 79-99:

```rust
if let Some(hills) = hills {
    // 100x60 shown at 4x: a picture whose sides are not powers of two.
    commands.spawn((
        Sprite::new(hills, Vec2::new(400.0, 240.0)),
        Transform::from_xyz(0.0, 60.0, 0.0),
    ));
}
if let (Some(lantern), Some(shade)) = (lantern, shade) {
    for (i, x) in [-120.0f32, 0.0, 120.0].into_iter().enumerate() {
        // A soft shadow under each lantern, then the lantern itself.
        commands.spawn((
            Sprite::new(shade, Vec2::new(72.0, 24.0)),
            Transform::from_xyz(x + 6.0, -8.0, 1.0),
        ));
        let scale = 1.0 + i as f32;
        commands.spawn((
            Sprite::new(lantern, Vec2::new(48.0, 64.0) * scale),
            Transform::from_xyz(x, 60.0, 2.0),
        ));
    }
}
```

The hills are 100 by 60 texels and are shown at 400 by 240: four screen pixels a texel
each way. The engine padded the picture to 128 by 64 in video memory, but the sprite
shows only the picture; the check "no padding shows outside the picture" looks just past
its edges. The shadows are at z 1 and the lanterns at z 2, so each lantern is drawn over
its shadow, and both over the hills at z 0. The `shade` picture has alpha between
transparent and opaque, which the graphics chip mixes with the hills behind it.

**The checks.** On frame 20, `checks` takes a copy of the screen and reads single
pixels from it, at places worked out from the sprites' positions:

From `examples/pictures/src/lib.rs`, lines 138-148:

```rust
let snap = Snapshot::take(&display.screen);
let half_h = display.screen.height as i32 / 2;
// Screen position of a point given in Bevy coordinates (centre origin, y up); colour only.
let at = |x: i32, y: i32| snap.pixel((320 + x) as u32, (half_h - y) as u32) & 0x00FF_FFFF;
let rgb = |r: u32, g: u32, b: u32| r | g << 8 | b << 16;

// Hills picture: 400x240 centred on (0, 60). Its top-left pixel is sky (40, 60, 140).
t.check(
    "hills: top-left sky colour",
    at(-199, 179) == rgb(40, 60, 140),
);
```

`at` turns Bevy's coordinates (middle is zero, y up) into the screen's (top-left is zero,
y down), the same arithmetic the engine does when it draws.

### What it checks

11 checks (`./x pc pictures --test`); the program prints each with `ok` or `FAIL`:

- three picture files loaded
- pictures keep their own sizes
- a missing file is an error
- a file that is not a picture is an error
- everything is drawn
- hills: top-left sky colour
- hills: bottom-right hill colour
- hills: no padding shows outside the picture
- built-in lantern: cord colour
- built-in lantern: transparent corner
- picture is identical to the reference

What they prove, in groups:

- *three picture files loaded*, *pictures keep their own sizes*: files are found on every
  platform, and `texture_size` gives the picture's own size (100 by 60), not the padded
  one.
- *a missing file is an error*, *a file that is not a picture is an error*: bad input
  comes back as an `Err` the game can handle; nothing crashes.
- *everything is drawn*: 8 sprites and 2 texts reached the screen (`FrameStats`).
- the three *hills* checks: the first and the last texel of a picture that is not a
  power of two land exactly where they should, and nothing of the padding shows.
- the two *built-in lantern* checks: a picture from `include_bytes!` is drawn like one
  from a file, and transparent texels let the background through.
- *picture is identical to the reference*: the whole screen has the checksum
  `0xdd665415`, the one a real console produced. Any visible change, however small,
  fails this one check.

### Ideas to change

The first three were run; the fourth follows from `setup` and `checks`.

| Change | What happens |
|---|---|
| Ask for `"host:hill.qoi"` instead of `"host:hills.qoi"` | The program prints `could not load host:hill.qoi: File(Error(-1))` and goes on without the landscape: lanterns on the plain background. 6 of 11 checks fail: "three picture files loaded", "pictures keep their own sizes", "everything is drawn", the two that read the hills' corners, and the picture check |
| Show the hills at `Vec2::new(300.0, 240.0)` | A narrower landscape with texels that are no longer square. "hills: top-left sky colour" and "hills: bottom-right hill colour" fail (they look where the corners were), and the picture check |
| `let scale = 1.5 + i as f32;` for the lanterns | Lanterns at 1.5, 2.5 and 3.5 times their size; at a size that is not a whole multiple, texels cannot all be equally wide on the screen. No check but the picture check fails |
| Make the deliberate mistake load a real file: `"host:hills.qoi"` instead of `"host:no-such-picture.qoi"` | Nothing changes on screen (the extra texture is never shown), but "a missing file is an error" fails, because the load now succeeds |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 82 |
| [Text](text.md) | `Text` at `src/lib.rs` line 107 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/hills.qoi` |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 169 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 40 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 117 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 121 |
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Image`](../reference.md#image),
  [`ImageError`](../reference.md#imageerror), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 3 files in `examples/pictures/assets/`, made by `make-assets.py` (run it
  again to change them). The build converts them ([Assets and file names](../assets.md)).

### Console status

Passed on a real PlayStation 2: the checksum in the source is the console's own.

### Files

`examples/pictures/src/lib.rs` is the program; `examples/pictures/assets/` holds the
three pictures, drawn by `examples/pictures/make-assets.py`.

### See also

- [How a game finds its files](../assets.md#how-a-game-finds-its-files) for `host:` and the
  other devices.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## `<picture>.full.png` file names

### What it does

A picture whose file name ends in `.full.png` keeps all its colours. Every other picture
in `assets/` that has more than 255 colours is reduced to 255, so that the engine can
store it as a **palette** texture: one byte a texel, which is a number into a table of
colours, instead of four bytes a texel. A palette texture takes about a quarter of the
video memory, and video memory is the scarcest thing a console has. Most game art (flat
colours, pixel art) loses nothing by this. A smooth gradient, a photograph or a painted
sky does: it comes out in bands. For those, add `.full` to the name.

The [`fullcolour`](#the-fullcolour-example) example shows one picture under both kinds
of name, side by side, with a picture of the result.

### Where to put it in Blender

Nowhere in Blender: it is the name of a **picture file** in the game's `assets/` folder.
Rename `title.png` to `title.full.png`. (Textures inside a `.glb` exported from Blender
are always reduced to 256 colours by the converter; `.full` does not reach them.)

### Value and default

| | |
|---|---|
| Value | `.full` just before the extension: `title.full.png` (capitals do not matter; `.jpg`, `.jpeg` and `.bmp` work the same way) |
| Default | Without it: at most 255 colours. A picture that already has 255 or fewer is not touched |

### What it becomes in the game

A `.qoi` file with the `.full` taken out of its name: `title.full.png` is loaded as
`"title.qoi"`. The game never writes `.full`; asking for `"title.full.qoi"` fails,
because no such file exists. In video memory the picture takes four bytes a texel
(32 bits) instead of one byte a texel and a palette:

| 128 by 128 picture | In video memory |
|---|---|
| `gradient.full.png` (16,384 colours kept) | 64 KB |
| `gradient-reduced.png` (reduced to a palette) | 17 KB: 16 KB of texels and 1 KB of palette |

### Example

In the folder of the `fullcolour` example:

```text
examples/fullcolour/assets/gradient.full.png       kept whole
examples/fullcolour/assets/gradient-reduced.png    reduced to a palette
```

Both are written by `examples/fullcolour/make-assets.py`, with the same pixels; only
the name differs:

From `examples/fullcolour/make-assets.py`, lines 50-54:

```python
data = png(SIDE, SIDE, gradient)
colours = len({gradient(x, y) for y in range(SIDE) for x in range(SIDE)})
for name in ("gradient.full.png", "gradient-reduced.png"):
    open(os.path.join(out, name), "wb").write(data)
    print(f"{name}: {SIDE}x{SIDE}, {colours:,} colours, {len(data):,} bytes")
```

### The same from code

There is no component for this: the name does its work while the game is built. What the
game's code does is ask for the picture by the name the build gave it, without `.full`:

From `examples/fullcolour/src/lib.rs`, lines 63-66:

```rust
/// The names the game asks for: what the build made of `gradient.full.png` and of
/// `gradient-reduced.png`.
const FULL: &str = "gradient.qoi";
const REDUCED: &str = "gradient-reduced.qoi";
```

From `examples/fullcolour/src/lib.rs`, lines 131-132:

```rust
let (full, full_kb) = load(&mut display, FULL);
let (reduced, reduced_kb) = load(&mut display, REDUCED);
```

(`load` is the example's closure around `display.load_image_asset(name)`.) A texture
made in code with `display.load_texture(width, height, &pixels)` always keeps every
colour and always takes four bytes a texel, like a `.full.png`.

### What the converter and the loader do

1. **Build.** `./x` calls `tools/assets.py` before every build. Its loop over the files
   of `assets/` reaches the branch for pictures (`elif extension in PICTURES`). If the
   name without its extension ends in `.full`, that word is cut off and the pixels are
   left alone. Otherwise, if the picture has more than 255 different colours, it is
   reduced to 255 (Pillow's `quantize`, without dithering). Either way the picture is
   written as `<name>.qoi` into `target/assets/<game>/`, and one line is printed:

   ```text
   assets: gradient-reduced.png -> gradient-reduced.qoi (128x128, palette)
   assets: gradient.full.png -> gradient.qoi (128x128, all colours)
   ```

2. **Load.** `Display::load_image_asset` (in `crates/bevy_ps2/src/render.rs`) reads the
   `.qoi`, decodes it with `Image::from_qoi` and hands it to `Display::load_image`.
3. **Store.** `Display::load_image` pads the picture to power-of-two sides and asks
   `Image::indexed` (in `crates/ps2-image/src/lib.rs`) whether it has at most 256
   colours. If so, it is stored as a palette texture; if not, with four bytes a texel.

So the build decides how many colours the file has, and the loader decides by counting
them. The limit is 255 at the build and 256 at the loader because a picture whose sides
are not powers of two is padded with transparent texels when it is loaded, and
"transparent" is one more colour.

### Try changing

The first five rows were run on the `fullcolour` example
(`./x pc fullcolour --release --test`, 12 checks); the last follows from the code it names.

| Change | What you see | What the checks report |
|---|---|---|
| In `make-assets.py`, name the second file `gradient-reduced.full.png` (and run the script) | The build says `all colours` for both; the right-hand picture is as smooth as the left; `--report` shows 128 KB of textures | 3 fail: "the reduced picture shows at most 255 colours", "the reduced picture is the same gradient, in bands", "the reduced picture takes 17 KB, about a quarter" |
| Name the two files `gradient.full.png` and `gradient.png` | Both build lines end in `-> gradient.qoi` and there is no warning; the ordinary one is written last and wins. One banded picture on the left, nothing on the right; the game prints `could not load gradient-reduced.qoi: File(Error(-1))` | 9 of 12 fail |
| Set `SIDE = 16` in both `make-assets.py` and `src/lib.rs` (a picture of 256 colours) | The full picture keeps its 256 colours and takes 2 KB. The reduced one collapses to 2 colours (a `.qoi` of 36 bytes): one colour over the limit of 255 is enough to be reduced, and the reduction of a small picture is coarse | "the reduced picture still uses most of its palette" and both memory checks fail |
| In `make-assets.py` only, make red `x` instead of `x * 2` | A darker picture on both sides | "every pixel of the full picture is exactly the colour the script wrote" fails, and the two checks that compare the reduced picture with the source |
| In `src/lib.rs`, ask for `"gradient.full.qoi"` as `FULL` | No left picture: the game prints `could not load gradient.full.qoi: File(Error(-1))`, because no file has that name | 6 of 12 fail: "both pictures load by the names the build gave them", "both have the size of the file, 128 by 128", "both pictures and five lines of text are drawn", the two about the full picture's colours, and "the full picture takes 64 KB of video memory" |
| Save a `.full.png` that has 256 colours or fewer | Nothing changes on screen, and it does not cost more: `Display::load_image` stores any picture with at most 256 colours as a palette texture, whatever its name was | From `Display::load_image` in `crates/bevy_ps2/src/render.rs`: no check changes |

### Common mistakes

- **The game cannot find `title.full.qoi`:** ask for `"title.qoi"`. The `.full` is a word
  to the build only.
- **`title.png` and `title.full.png` are both in the folder:** both become `title.qoi`,
  the build does not warn, and the ordinary one wins (it is written second). Keep one.
- **A smooth picture is banded:** it has an ordinary name. Look at the build's line for
  it: `palette)` means it was reduced, `all colours)` means it was kept.
- **Video memory runs out after adding `.full` to many pictures:** each one takes four
  times the space. Keep `.full` for the few pictures that need it.
- **A small icon turns to two flat colours:** it had a few more than 255 colours (soft
  edges do that) and the reduction was coarse. Draw it with fewer colours, or name it
  `.full.png`; a small picture costs little either way.

### Used in

Every example in which `file:.full.png` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`fullcolour`](#the-fullcolour-example) | the file `examples/fullcolour/assets/gradient.full.png` | The left-hand gradient: 16,384 colours, every one kept |

[`gleamway`](../examples/gleamway.md) has ordinary `.png` pictures in its `assets/`
(`panel.png`, `gate.png`), which become palette pictures.

### Limits and messages

- For each picture the build prints one line that says which kind it made:
  `assets: title.full.png -> title.qoi (256x256, all colours)`; an ordinary picture ends
  in `palette)`. `./x pc <game> --report` lists what each texture takes in video memory.
- A full-colour picture takes four times the texels' video memory of a palette one. All
  textures together get about 0.9 MB in a 3D game and 1,520 KB in a 2D one (PAL).
- Pictures can be any size up to 512 by 512.
- There is no message when two files would get the same `.qoi` name.
- Console status: **built for the console, not run on one yet**. The numbers above are
  those of the PC and web builds, which use the software model of the graphics chip.
- The guide:
  [Assets: what goes in, what comes out](../assets.md#what-goes-in-what-comes-out).

## The `fullcolour` example

### What it shows

One smooth picture twice: as `.full.png`, which keeps every colour, and as an ordinary
`.png`, reduced to a palette. The picture is a gradient of 128 by 128 pixels in which
every pixel has its own colour (16,384 colours): red grows to the right, green
downwards, blue along the diagonal. On the left it is whole. On the right it is in
bands, because 255 colours are not enough for it: the build's reduction leaves this one
192 colours and moves a pixel's red, green or blue by up to 19 of 255. Under each
picture the example writes its file name and what it takes in video memory, and its
checks count the colours on the screen.

![The same gradient twice: smooth on the left, in visible bands on the right](../images/2d/fullcolour.png)
*`fullcolour`: `gradient.full.png` on the left, `gradient-reduced.png` on the right.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc fullcolour --run` |
| In a browser | `./x web fullcolour --run` |
| On a console | `./x ps2 fullcolour --release --run` |
| Its checks | `./x pc fullcolour --test`, `./x web fullcolour --test`, `./x ps2 fullcolour --release --test` |

`./x pc fullcolour --report` lists what each texture takes in video memory.

### Controls

Nothing to steer, and nothing moves: the two pictures stand still. In the PC's window and
on the web page the show is the same, and the checks do not look.

### Its assets

`examples/fullcolour/assets/` holds two files with exactly the same pixels:

| In `assets/` | The build makes | The game asks for |
|---|---|---|
| `gradient.full.png` | `gradient.qoi`, every colour kept (33,043 bytes) | `"gradient.qoi"` |
| `gradient-reduced.png` | `gradient-reduced.qoi`, a palette of 192 colours (7,478 bytes) | `"gradient-reduced.qoi"` |

`examples/fullcolour/make-assets.py` writes both, with a small PNG writer of its own, so
nothing but Python is needed. The whole picture is one function:

From `examples/fullcolour/make-assets.py`, lines 25-28:

```python
def gradient(x, y):
    """Red grows to the right, green downwards, blue along the diagonal: every one of the
    128 x 128 pixels has its own colour, 16,384 in all."""
    return (x * 2, y * 2, x + y)
```

To change the picture, edit `gradient`, run
`python3 examples/fullcolour/make-assets.py`, and build again. The program has the same
formula (its function `source`), because its checks compare the screen with it: change
both or a check will tell you.

The two files could not be called `gradient.full.png` and `gradient.png`: both would
become `gradient.qoi`.

### A tour of the source

Everything is in `examples/fullcolour/src/lib.rs`.

**`main`** registers one resource and two systems:

From `examples/fullcolour/src/lib.rs`, lines 106-115:

```rust
fn main() {
    println!("fullcolour");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Loaded>()
        .add_systems(Startup, setup)
        .add_systems(First, checks)
        .run();
}
```

`setup` runs once in `Startup`: it loads and spawns. `checks` is in `First` and acts
only on frame 20. `Loaded` is the example's own resource: `setup` writes into it what
happened while loading, and `checks` reads it.

**The names.** The game asks for what the build made, which never has `.full` in it:
the constants `FULL` (`"gradient.qoi"`) and `REDUCED` (`"gradient-reduced.qoi"`), quoted
in the section before this one.

**Loading and measuring.** `setup` wraps the loading in a closure that reads the free
video memory before and after, so the difference is what the picture took:

From `examples/fullcolour/src/lib.rs`, lines 120-132:

```rust
let load = |display: &mut Display, name: &str| {
    let before = display.free_texture_kb();
    let texture = display.load_image_asset(name);
    if let Err(error) = &texture {
        println!("could not load {name}: {error:?}");
    }
    let file = ps2_rt::fs::asset(name).map_or(0, |bytes| bytes.len());
    let took = before - display.free_texture_kb();
    println!("{name}: a file of {file} bytes, {took} KB of video memory");
    (texture.ok(), took)
};
let (full, full_kb) = load(&mut display, FULL);
let (reduced, reduced_kb) = load(&mut display, REDUCED);
```

`display.free_texture_kb()` does the measuring;
`display.load_image_asset(name)` is the ordinary way to load a picture of the game. The
closure prints one line for each picture, which you can read in the terminal:

```text
gradient.qoi: a file of 33043 bytes, 64 KB of video memory
gradient-reduced.qoi: a file of 7478 bytes, 17 KB of video memory
```

Then it tries the name a beginner might guess, and notes that it fails:

From `examples/fullcolour/src/lib.rs`, lines 138-141:

```rust
full_in_name_is_missing: matches!(
    display.load_image_asset("gradient.full.qoi"),
    Err(ImageError::File(_))
),
```

**Showing.** Both pictures become sprites at twice their size (`ZOOM` is 2), so that each
texel is a square of four screen pixels and the bands are easy to see:

From `examples/fullcolour/src/lib.rs`, lines 144-152:

```rust
let shown = Vec2::splat((SIDE * ZOOM) as f32);
for (texture, at) in [(full, FULL_AT), (reduced, REDUCED_AT)] {
    if let Some(texture) = texture {
        commands.spawn((
            Sprite::new(texture, shown),
            Transform::from_xyz(at.0 as f32, at.1 as f32, 0.0),
        ));
    }
}
```

The five lines of text are spawned from one list, each a plain [`Text`](text.md#text).

**The checks** take a copy of the screen and read the colour in the middle of every
texel's square, for both pictures:

From `examples/fullcolour/src/lib.rs`, lines 197-207:

```rust
let read = |at: (i32, i32)| -> Vec<u32> {
    let (left, top) = (320 + at.0 - half, half_h - at.1 - half);
    let mut pixels = Vec::with_capacity((SIDE * SIDE) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (sx, sy) = (left as u32 + x * ZOOM + 1, top as u32 + y * ZOOM + 1);
            pixels.push(snap.pixel(sx, sy) & 0x00FF_FFFF);
        }
    }
    pixels
};
```

`colours` then counts how many different values there are (sort, drop the repeats,
count), and `wanted` is what the script wrote, from the same formula:

From `examples/fullcolour/src/lib.rs`, lines 208-216:

```rust
let colours = |pixels: &[u32]| {
    let mut sorted = pixels.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted.len()
};
let wanted: Vec<u32> = (0..SIDE * SIDE)
    .map(|i| source(i % SIDE, i / SIDE))
    .collect();
```

### What it checks

12 checks in its source (`./x pc fullcolour --test` runs them and prints each with `ok` or
`FAIL`):

- both pictures load by the names the build gave them
- both have the size of the file, 128 by 128
- the name with .full in it does not exist for the game
- both pictures and five lines of text are drawn
- the full picture shows every one of its 16384 colours
- every pixel of the full picture is exactly the colour the script wrote
- the reduced picture shows at most 255 colours
- the reduced picture still uses most of its palette
- the reduced picture is the same gradient, in bands
- the full picture takes 64 KB of video memory
- the reduced picture takes 17 KB, about a quarter
- nothing shows outside the pictures

What they prove:

- *both pictures load…*, *both have the size…*: the build turned both `.png` files into
  `.qoi` files under the expected names, and neither was resized.
- *the name with .full in it does not exist*: `.full` is cut from the name; the game must
  not write it.
- *both pictures and five lines of text are drawn*: 2 sprites and 5 texts were counted
  by `FrameStats`.
- *shows every one of its 16384 colours*, *exactly the colour the script wrote*: nothing
  on the way (the build, the QOI file, video memory, the drawing) rounds a full-colour
  picture. All 16,384 pixels on the screen are compared with the formula.
- *at most 255 colours*, *still uses most of its palette* (more than 128), *the same
  gradient, in bands* (more than half of the pixels changed, none by more than 32 of
  255): the ordinary name really was reduced, and reduced sensibly.
- *64 KB*, *17 KB*: the cost in video memory, measured by the game itself.
- *nothing shows outside the pictures*: a point between the two is still the background.

On a PC and on the web all 12 pass and the screen's checksum is `0xc6417c18`.

### Ideas to change

Each of these was run when the example was written. They are also rows of the "Try
changing" table of
[`<picture>.full.png` file names](#picturefullpng-file-names), which says what each
check reports.

| Change | What happens |
|---|---|
| In `make-assets.py`, write the second file as `gradient-reduced.full.png` and run the script | Both pictures are smooth and each takes 64 KB; three checks about the reduced picture fail |
| Rename the files to `gradient.full.png` and `gradient.png` | Both become `gradient.qoi` with no warning and the palette one wins; the right-hand picture is missing and 9 of 12 checks fail |
| Set `SIDE = 16` in the script and in `src/lib.rs` | A picture of 256 colours: one over the limit. The reduced one collapses to 2 colours |
| In `make-assets.py` only, change `x * 2` to `x` in `gradient` | Less red in both pictures; the check "every pixel of the full picture is exactly the colour the script wrote" fails until `source` in `src/lib.rs` has the same change |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 148 |
| [`<picture>.full.png` file names](#picturefullpng-file-names) | the file `assets/gradient.full.png` |
| [Text](text.md) | `Text` at `src/lib.rs` line 163 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/gradient-reduced.png` |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 126 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 109 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 170 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 174 |

- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`ImageError`](../reference.md#imageerror),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Sprite`](../reference.md#sprite),
  [`Text`](../reference.md#text). Crates: `ps2-rt`, `ps2-gs`, `bevy_ps2`.

### Console status

Built for the console, not run on one yet: the numbers are those of the PC and web
builds, which use the software model of the graphics chip. The console build's program
uses 1,602 KiB of main memory.

### Files

- `examples/fullcolour/src/lib.rs`: the program
- `examples/fullcolour/make-assets.py`: the script that makes its assets (run it again to
  change them)
- `examples/fullcolour/assets/`: what the game reads by name; `gradient-reduced.png`,
  `gradient.full.png`

### See also

- [The `pictures` example](#the-pictures-example): loading pictures and handling the
  errors.
- [`bigvram`](../measuring/time-and-memory.md#the-bigvram-example): what fits in video memory.
- [The examples' gallery](../gallery.md) runs it in a web page with its code beside it.

## The `sprites` example

### What it shows

Rectangles, sprites and text on one screen: a red quad, a gem at three sizes on it, the
same gem tinted and half transparent, a checker pattern whole and cut down to a quarter,
and four lines of text in the built-in font. The art is made in code, so the example
needs no files. It is the first program to read after `quads`, and much of the code under
[Rectangles](../2d.md#rectangles), [Sprites](../2d.md#sprites) and [Text](text.md#text) is quoted from it.

![A red panel with blue gems on it, a brown tinted gem, a faded gem, two checkers and four lines of text](../images/examples/sprites.png)
*`sprites`. The gem at the top is the one you move.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc sprites --run` |
| In a browser | `./x web sprites --run` |
| On a console | `./x ps2 sprites --release --run` |
| Its checks | `./x pc sprites --test`, `./x web sprites --test`, `./x ps2 sprites --release --test` |

### Controls

| On the controller | On a PC or the web | What it does |
|---|---|---|
| Left stick | W A S D | Moves the gem at the top of the screen |
| D-pad | Arrow keys | The same, when the stick is at rest |

Nothing plays by itself. For the first 30 frames (about half a second) the controller is
ignored, so that the picture the checks look at is the same on every run; after that the
gem is yours and the frame counter at the bottom runs.

### Its assets

None: everything is made in code. Two functions paint the textures into lists of pixels.
The checker is the shorter:

From `examples/sprites/src/lib.rs`, lines 75-86:

```rust
/// A 16x16 checker of 4x4 squares, fully opaque.
fn checker() -> Vec<u32> {
    (0..16 * 16)
        .map(|i| {
            if (i % 16 / 4 + i / 16 / 4) % 2 == 0 {
                pixel(240, 240, 240, 0x80)
            } else {
                pixel(60, 60, 60, 0x80)
            }
        })
        .collect()
}
```

`(0..16 * 16)` counts the 256 texels row by row; `i % 16 / 4` is the texel's column
counted in squares of four, `i / 16 / 4` its row, and their sum is even on the light
squares. `gem()` does the same with a little more arithmetic: the distance from the
middle decides between nothing, the dark outline and one of four shades of blue.

### A tour of the source

Everything is in `examples/sprites/src/lib.rs`.

**`main`** adds the engine, sets the background and registers three systems:

From `examples/sprites/src/lib.rs`, lines 32-41:

```rust
fn main() {
    println!("sprites");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(Update, play)
        .add_systems(First, checks)
        .run();
}
```

- `setup`, in `Startup`, runs once: it makes the textures and spawns everything.
- `play`, in `Update`, runs every frame: it moves the gem and rewrites the counter.
- `checks`, in `First` (the very start of a frame), does nothing except on frame 30,
  when it looks at the picture that has just been shown.

**`setup`** loads the two textures and prints how much video memory is left:

From `examples/sprites/src/lib.rs`, lines 88-94:

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let gem = display.load_texture(32, 32, &gem());
    let checker = display.load_texture(16, 16, &checker());
    println!(
        "video memory free for textures: {} KB",
        display.free_texture_kb()
    );
```

On a PC this prints `video memory free for textures: 1515 KB`: the two small textures
took 5 KB of the 1,520 KB a 2D game has on a PAL screen. Then come the spawns that
those three sections quote one by one: the red [quad](../2d.md#rectangles), the gems, the tinted and the
half-transparent gem, the checker and its quarter ([Sprites](../2d.md#sprites)), and four
[texts](text.md#text). The last spawn is the gem that the player moves, marked with the
example's own component `Player`, in the highest layer (z 4) so that it passes over
everything:

From `examples/sprites/src/lib.rs`, lines 153-157:

```rust
commands.spawn((
    Player,
    Sprite::new(gem, Vec2::splat(64.0)),
    Transform::from_xyz(0.0, 190.0, 4.0),
));
```

**`play`** is the per-frame system:

From `examples/sprites/src/lib.rs`, lines 161-182:

```rust
fn play(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut player: Query<&mut Transform, With<Player>>,
    mut counter: Query<&mut Text, With<Counter>>,
) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    if let Ok(mut text) = counter.single_mut() {
        text.text = format!("FRAME {:04}", stats.frame % 10_000);
    }
    let (Some(gamepad), Ok(mut transform)) = (gamepads.iter().next(), player.single_mut()) else {
        return;
    };
    let mut direction = gamepad.left_stick();
    if direction.length_squared() < 0.1 {
        direction = gamepad.dpad();
    }
    transform.translation.x = (transform.translation.x + direction.x * 4.0).clamp(-288.0, 288.0);
    transform.translation.y = (transform.translation.y + direction.y * 4.0).clamp(-224.0, 224.0);
}
```

- `Res<FrameStats>` is the engine's counter of frames (and of what was drawn). Until the
  check frame has passed, the system returns at once.
- `Query<&mut Text, With<Counter>>` finds the one text with the `Counter` mark, and
  `counter.single_mut()` takes it; its words are replaced.
- `Query<&Gamepad>` is the controller. `left_stick()` is a `Vec2` from −1 to 1; if the
  stick is near the middle, the d-pad is read instead.
- The gem moves 4 pixels a frame, and `clamp` keeps its middle on the screen.

The speed here is per frame, so the gem is a little faster on a 60 Hz screen than on a
50 Hz one; `quads` shows the better way, multiplying by `time.delta_secs()`.

**`checks`** takes a copy of the screen and compares single pixels with what the code
says must be there. It first makes itself a way to name a pixel by Bevy's coordinates:

From `examples/sprites/src/lib.rs`, lines 199-209:

```rust
let snap = Snapshot::take(&display.screen);
// Keep the raw picture (RGBA, row by row) so pictures from different platforms can be compared.
let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
let _ = ps2_rt::fs::write("host:sprites.raw", &bytes);
let half_h = display.screen.height as i32 / 2;
// Screen position of a point given in Bevy coordinates (centre origin, y up).
let at = |x: i32, y: i32| snap.pixel((320 + x) as u32, (half_h - y) as u32);
let opaque = |r, g, b| pixel(r, g, b, 0x80);
// Colour only. A blended sprite also writes its own alpha into the picture, so where a
// transparent texel was "drawn" the colour is unchanged but the stored alpha is 0.
let rgb = |p: u32| p & 0x00FF_FFFF;
```

Then each check is one comparison. Two of them, with the arithmetic the graphics chip
does written out:

From `examples/sprites/src/lib.rs`, lines 229-233:

```rust
// Tinted gem at (40, 96): top-left face colour times the tint (120/255 and 60/255, rounded as the chip does).
t.check(
    "tint multiplies the texture colour",
    at(36, 100) == opaque(170, (240 * 60) >> 7, (255 * 30) >> 7),
);
```

From `examples/sprites/src/lib.rs`, lines 244-257:

```rust
// Half-transparent gem (centre (-70, 60), 96 wide) over the panel: at (-95, 50) only the
// panel is behind it, and the gem shows its bottom-left face. Halfway between the two.
let mix =
    |texture: u32, under: u32| (((texture as i32 - under as i32) * 64) >> 7) + under as i32;
let expected = pixel(
    mix(60, 200) as u32,
    mix(150, 60) as u32,
    mix(220, 60) as u32,
    0x40,
);
t.check(
    "half-transparent sprite blends with what is behind it",
    at(-95, 50) == expected,
);
```

The first says: a tint multiplies each colour, in the chip's own rounding. The second
says: a half-transparent texel lands halfway between its own colour and the panel's.
The last check compares a checksum of the whole screen with the one a console produced:

From `examples/sprites/src/lib.rs`, lines 266-271:

```rust
let crc = snap.crc32();
println!("framebuffer crc32 = {crc:#010x}");
if display.screen.height == 512 && PAL_CRC32 != 0 {
    t.check("picture is identical to the reference", crc == PAL_CRC32);
}
t.report(); // the test runner stops here; the demo keeps running
```

### What it checks

12 checks (`./x pc sprites --test`); the program prints each with `ok` or `FAIL`:

- everything is drawn
- background
- 1x gem: top-left face colour
- 1x gem: bottom-right face colour
- gem corners are transparent (panel shows through)
- 3x gem: scaled outline
- tint multiplies the texture colour
- checker: light then dark square
- region: a quarter of the checker, enlarged
- half-transparent sprite blends with what is behind it
- text is drawn
- picture is identical to the reference

What they prove:

- *everything is drawn*: `FrameStats` counted 1 quad, 8 sprites and 4 texts.
- *background*: `ClearColor` is the colour of an empty part of the screen, 16 lines
  above the bottom edge on a PAL and on an NTSC screen alike.
- the two *1x gem* checks: at its own size a texture is copied texel for texel, the
  right way up and the right way round.
- *gem corners are transparent*: where the texture's alpha is 0, the quad behind shows.
- *3x gem: scaled outline*: enlarging keeps sharp texels; the outline is where
  arithmetic says.
- *tint…*, *half-transparent…*: the two formulas above, to the exact value.
- *checker…*, *region…*: a region shows exactly the part of the texture it names.
- *text is drawn*: the first letter of the headline starts where a centred text of that
  length must start.
- *picture is identical to the reference*: the whole screen has the checksum
  `0x8ed348e4`, a real console's. Any visible change fails this check, which is why it
  appears in almost every row of the tables of this chapter.

### Ideas to change

The first four were run (they are rows of the tables under [Rectangles](../2d.md#rectangles),
[Sprites](../2d.md#sprites) and [Text](text.md#text), with pictures); the last follows from `play`.

| Change | What happens |
|---|---|
| The tinted gem's `tint` to `Color(60, 120, 255)` | A deep blue gem; "tint multiplies the texture colour" fails |
| The quarter's `region` to `Some((4, 0, 12, 8))` | Light and dark squares swap; "region: a quarter of the checker, enlarged" fails |
| The panel's z to `5.0` | The panel hides the gems; four checks about the gems fail |
| `"BEVY ON\nTHE PS2"` as the headline | Two centred lines; "text is drawn" fails |
| In `play`, `direction.x * 4.0` and `direction.y * 4.0` to `8.0` | The gem moves twice as fast. All 12 checks still pass: `play` does nothing until the check frame has passed, so the picture they look at is the same |

Each of the first four also fails "picture is identical to the reference": the program
prints another checksum than `0x8ed348e4`.

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](../2d.md#rectangles) | `Quad` at `src/lib.rs` line 98 |
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 108 |
| [Text](text.md) | `Text` at `src/lib.rs` line 136 |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 202 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 35 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 162 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 163 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 189 |
- **Engine types:** [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Quad`](../reference.md#quad), [`Sprite`](../reference.md#sprite),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2: the picture is the same pixel for pixel on the console,
a PC and the web.

### Files

`examples/sprites/src/lib.rs`. There are no assets.

### See also

- [The `quads` example](../first-programs.md#the-quads-example): the game loop, with
  rectangles only.
- [The `pictures` example](#the-pictures-example): the same sprites from picture files.
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
