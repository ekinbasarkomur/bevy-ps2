# The picture, pixel for pixel: `triangle`, `vu1test`, `shades`, `texels`, `blends` and `bilin`

Six programs about one promise: a game draws the same picture on a console, on a PC and
on the web. The console draws with its graphics chip (the *Graphics Synthesizer*, GS for
short) and its vector unit; a PC and the web draw with a software model of both. The
model is only as good as what is known about the real chip, and these programs are how
it came to be known:

- `triangle` and `vu1test` **check**: they draw something small and compare it with
  what must come out, down to single pixels and single bits.
- `shades` and `texels` **measured**: they drew many pictures on a console and saved
  them, and the chip's arithmetic was worked out from the files. Both are done, and the
  model now reproduces their pictures exactly.
- `blends` and `bilin` are **measurements still to be made**: written, passing on a PC,
  waiting for a console.

All six read the picture back from video memory with `Snapshot::take`
([Checking the picture](../testing.md#checking-the-picture)). A pixel read back is one
32-bit number, `0xAABBGGRR`: alpha, blue, green, red, each two hexadecimal digits.

## The `triangle` example

### What it shows

The first picture this engine ever drew: a triangle whose corners are red, green and
blue, shaded into each other, and a flat orange rectangle, on a dark blue background.
Then it reads the picture back and checks pixels exactly. It answers the first question
of all, "does drawing work?", and since the chip's shading was measured it answers a
harder one: its checksum is the console's on every platform.

![A red, a green and a blue corner shaded into each other, and a small orange rectangle](../images/examples/triangle.png)
*`triangle`: three corners, one rectangle, and a checksum that is the same on a
console, a PC and the web.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc triangle --run` |
| In a browser | `./x web triangle --run` |
| On a console | `./x ps2 triangle --release --run` |
| Its checks | `./x pc triangle --test`, `./x web triangle --test`, `./x ps2 triangle --release --test` |

### Reading the output

```text
triangle: Pal 640x512
packet: 15 register writes
  ok    corner is background
  ok    bottom-right is background
  ok    rectangle inside is orange
  ok    rectangle edge is exclusive
triangle centre pixel = 0x8060603e
  ok    triangle centre is blended, not background
framebuffer crc32 = 0x22115fbb
5 passed, 0 failed
PS2TEST status=0
```

- `Pal 640x512` is the TV standard and the screen's size (an NTSC console says
  `Ntsc 640x448`).
- `15 register writes`: the whole picture is fifteen values written to registers of the
  graphics chip. That is all a picture is to this chip.
- `triangle centre pixel = 0x8060603e`: red `3e`, green `60`, blue `60`, a mix of the
  three corners.
- `framebuffer crc32 = 0x22115fbb` is a checksum of every pixel. This number is the
  console's, and a PC and the web print the same one. It is one of the project's
  reference checksums: a fixed fact, never to be changed to make something pass. If a
  change to the engine alters it, the change is wrong.

The program also writes the picture to `host:triangle.raw`, so that pictures from two
platforms can be compared byte by byte.

### Controls

None: it draws, checks and ends.

### Its assets

None: three corners and a rectangle, written in the code.

### A tour of the source

One file, `examples/triangle/src/lib.rs`, 80 lines, no Bevy. It is the shortest
complete use of the graphics crate `ps2-gs`.

From `examples/triangle/src/lib.rs`, lines 13-22:

```rust
fn main() {
    let screen = Screen::init();
    println!(
        "triangle: {:?} {}x{}",
        screen.region, screen.width, screen.height
    );
    let (w, h) = (screen.width as i32, screen.height as i32);

    let mut p = Packet::new();
    screen.clear(&mut p, BACKGROUND);
```

`Screen::init()` sets up the display. A `Packet` is a list of register writes that is
filled first and sent later; `clear` adds the writes that paint the whole screen in one
colour. Then come the triangle (three `Vertex` values, each a pixel position and a
colour) and the rest:

From `examples/triangle/src/lib.rs`, lines 43-48:

```rust
    screen.rect(&mut p, 40, 40, 104, 72, ORANGE);
    println!("packet: {} register writes", p.len());
    p.send_and_finish();
    screen.wait_vsync();

    let snap = Snapshot::take(&screen);
```

`rect` adds a rectangle from (40, 40) to (104, 72). `send_and_finish` hands the packet
to the chip and waits until it has drawn everything: nothing is on screen before this
line. `wait_vsync` waits for the TV to start a new picture. `Snapshot::take` copies the
screen back out of video memory.

From `examples/triangle/src/lib.rs`, lines 61-68:

```rust
    t.check(
        "rectangle inside is orange",
        snap.pixel(41, 41) == ORANGE.pixel() && snap.pixel(103, 71) == ORANGE.pixel(),
    );
    t.check(
        "rectangle edge is exclusive",
        snap.pixel(104, 72) == BACKGROUND.pixel(),
    );
```

These two checks pin down a rule of the chip: a rectangle from 40 to 104 covers pixels
40 to 103. The right and bottom edges are not painted, so two rectangles that share an
edge never paint a pixel twice. `t.finish()` prints the verdict and ends the program.

### What it checks

5 checks (`./x pc triangle --test`); the program prints each with `ok` or `FAIL`:

- corner is background
- bottom-right is background
- rectangle inside is orange
- rectangle edge is exclusive
- triangle centre is blended, not background

What they prove: the screen was cleared from its first pixel to its last; a rectangle
lands exactly where its numbers say, without its right and bottom edge; and the
triangle's middle holds a mix of all three corner colours (each of red, green and blue
above 20), so colours are shaded across a triangle and not painted flat. The checksum
is printed, not checked by the program: comparing it with `0x22115fbb` is for the
person or the tool that reads the output.

### Ideas to change

| Change | What happens |
|---|---|
| In `main`, give the rectangle one more pixel each way: `screen.rect(&mut p, 40, 40, 105, 73, ORANGE)` | "rectangle edge is exclusive" fails, 4 of 5 pass: pixel (104, 72) is now orange. The rule holds; the rectangle moved |
| Make the green corner black: `color: Rgb(0, 0, 0)` in the second `Vertex` | The centre pixel prints as `0x8060003e` (no green left) and "triangle centre is blended, not background" fails. The checksum becomes `0x850f6db3`: the picture is another one, so it is no longer the reference |
| Move the line `screen.rect(…)` up, to just after `screen.clear(…)`, so that the rectangle is drawn before the triangle | Nothing changes: 5 pass and the checksum is still `0x22115fbb`. The two shapes do not overlap, so their order does not matter |
| Delete the line `p.send_and_finish();` | All 5 fail, the centre pixel is `0x00000000`: the packet was filled and never sent, so nothing was drawn. A packet is only a list until it is sent |
| Change `"host:triangle.raw"` to a name in a folder that does not exist | By reading `main`: the result of `fs::write` is thrown away (`let _ =`), so the checks and the checksum are as before and only the file is missing |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 51 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 52 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2, and its checksum there, `0x22115fbb`, is what every
platform prints since the chip's shading was built into the model (changelog).
Files: `examples/triangle/src/lib.rs`.

## The `vu1test` example

### What it shows

The vector unit, step by step. *Vector unit 1* (VU1) is a small processor in the console
that runs a program of its own: it takes every corner of every triangle of a mesh,
moves it to its place on screen, lights it and sends the finished triangle to the
graphics chip ([Architecture](../ARCHITECTURE.md#the-vector-unit-vu1)). On a PC and the
web there is no VU1; a Rust function, the program's *reference*, does the same steps.
This program runs VU1's programs on a few hand-made triangles, compares what they wrote
into their memory with the reference, bit for bit, and checks the picture.

![Triangles of several colours on dark blue: a large red one in the middle, a green one behind it, smaller ones around](../images/examples/vu1test.png)
*`vu1test` as it is. Six of the thirteen triangles of the first two batches are
missing, and that is the test: they face away or reach outside what can be drawn.*

![The same triangles and more: among them a white one at the bottom right](../images/measuring/vu1test-double-sided.png)
*With `double_sided: true` in the first batch's settings. The white triangle at the
bottom right is listed clockwise and faces away; here it is drawn, and two checks
fail.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc vu1test --run` |
| In a browser | `./x web vu1test --run` |
| On a console | `./x ps2 vu1test --release --run` |
| Its checks | `./x pc vu1test --test`, `./x web vu1test --test`, `./x ps2 vu1test --release --test` |

### Reading the output

Each step prints before it starts, so that a hang shows where it happened:

```text
vu1test
screen ready
  ok    VU1 accepts its program
program loaded, status (0, 0)
running the program on 8 triangles
  ok    VU1 ran the batch
  ok    VU1 and the GS are idle afterwards
status after the run (0, 0)
```

and so on for the second program. On a PC the two lines
`mesh_fog: here its reference is the program; compared on a console only` say what a PC
run cannot show: there the reference *is* what draws, so comparing it with itself would
prove nothing. On a console a difference is printed word by word, for example
`output[12] = 0x…, reference 0x…`: the place in VU1's memory, what the program wrote
and what the reference expected.

### Controls

None: it runs its steps and ends.

### Its assets

None: every triangle is written in the code.

### A tour of the source

One file, `examples/vu1test/src/lib.rs`, no Bevy, straight on `ps2_gs::vu1`.

**The settings of a batch.** A *batch* is what VU1 is handed at once: settings that hold
for all its triangles, then the triangles.

From `examples/vu1test/src/lib.rs`, lines 44-61:

```rust
    let identity = ps2_gs::vu1::guard(&screen);
    // Light straight at the viewer's side of things (+z), no ambient light, colours on
    // the full 0..255 scale, single-sided.
    let setup = Setup {
        matrix: identity,
        to_light: [0.0, 0.0, 1.0],
        ambient: 0.0,
        double_sided: false,
        base: [255.0, 255.0, 255.0, 128.0],
        texture: None,
        cutout: None,
        see_through: false,
        skip_outside: true,
        lights: None,
        fog: None,
        scroll: [0.0; 2],
    };
    let mut batch = Batch::new(&screen, &setup);
```

The matrix is the simplest one possible, so that the numbers in the test can be read:
x and y from −1 to 1 span the screen, z from 0 (near) to 1 (far) spans the depth. The
light shines straight at the viewer's side.

**Eight triangles, each for one rule.** Each is added with a comment that says what it
is there to prove:

From `examples/vu1test/src/lib.rs`, lines 88-99:

```rust
    // Blue, bottom left, its surface turned 60 degrees from the light: half as bright.
    batch.triangles(&triangle(
        [[-0.9, -0.9, 0.5], [-0.6, -0.9, 0.5], [-0.75, -0.6, 0.5]],
        [0.0, 0.8660254, 0.5],
        [0.0, 0.0, 1.0],
    ));
    // White, bottom right, listed clockwise: it faces away and must not be drawn.
    batch.triangles(&triangle(
        [[0.6, -0.9, 0.5], [0.75, -0.6, 0.5], [0.9, -0.9, 0.5]],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
    ));
```

The three arguments are the corners' positions, the direction the surface faces (its
*normal*) and its colour. A red and a green one face the light fully; the blue one is
tilted; the white one faces away; a yellow one has a corner in front of the near
distance, a magenta one lies beyond the far distance and a cyan one reaches far off to
the side (all three must be skipped whole, because VU1's program cannot cut a
triangle); an orange one crosses the far distance and is drawn with its depth held.

**Run and compare.**

From `examples/vu1test/src/lib.rs`, lines 127-133:

```rust
    batch.finish();
    let expected = reference(batch.memory(), batch.len());
    println!("running the program on {} triangles", batch.len());
    let ran = vu1.draw(&mut batch) && vu1.flush();
    t.check("VU1 ran the batch", ran);
    let idle = vu1.wait();
    t.check("VU1 and the GS are idle afterwards", idle);
```

`reference` works out, in Rust, what the program must write. `draw` queues the batch,
`flush` sends it, `wait` waits for VU1 and the graphics chip, with a time limit. Then,
on a console only, the program reads VU1's memory back:

From `examples/vu1test/src/lib.rs`, lines 137-148:

```rust
    #[cfg(target_arch = "mips64")]
    {
        // The program writes its output over the triangles; the settings in front of
        // them must still be what was sent.
        let settings = vu1.memory(0, ps2_gs::vu1::OUTPUT);
        t.check(
            "VU1 memory holds the batch's settings",
            settings == batch.memory()[..ps2_gs::vu1::OUTPUT],
        );
        let output = vu1.memory(ps2_gs::vu1::OUTPUT, expected.len());
        let same = output == expected;
        t.check("VU1 output equals the reference", same);
```

`#[cfg(target_arch = "mips64")]` keeps this block for the console's build alone.
`output == expected` compares whole 128-bit words: not "close", the same bits.

**The second program**, the one with coloured lights, gets a batch of its own: a red
light from the viewer's side, a dim green one from above, a very strong white one from
behind, blue from the sky and a little green from the ground, on five triangles. **The
two programs with fog** follow, each on three triangles at different depths; a game
loads them only when it has fog (`vu1.load_fog_programs()`), and so does this test.

**The picture** is checked last, with pixels worked out by hand from the lights:

From `examples/vu1test/src/lib.rs`, lines 390-394:

```rust
    // Red light in full, an eighth of green and a quarter of blue from all around.
    t.check(
        "a lit surface adds its lights' colours to the sky's and the ground's",
        close(at(-0.75, -0.05), (255, 32, 64)),
    );
```

`close` allows each colour channel to be one step off. That is the difference between
a PC's floats and the console's ([Vector maths on VU0](../vu0.md#how-the-ps2-cuts)); the
bit-for-bit comparison above is against the reference running on the console itself,
where both round the same way.

### What it checks

20 checks in a run on a PC (`./x pc vu1test --test`); the program prints each with `ok` or
`FAIL`:

- VU1 accepts its program
- VU1 ran the batch
- VU1 and the GS are idle afterwards
- a batch with coloured lights knows it
- the batch says what its program will send
- VU1 ran the lit batch
- VU1 and the GS are idle after the lit batch
- VU1 takes the programs with fog
- VU1 takes the programs with fog
- red triangle at the centre
- green triangle up and to the right
- a surface turned from the light is half as bright
- a triangle facing away is not drawn
- triangles reaching in front of near, beyond far, or off to the side are skipped
- a triangle crossing the far distance is still drawn
- a lit surface adds its lights' colours to the sky's and the ground's
- a tilted surface gets each light by how it faces it, and more sky than ground
- light stronger than full stops at full, times the corner's own colour
- the lit program skips what faces away or reaches outside
- background elsewhere

The source has 25 `.check(` calls: one runs twice (once for each fog program), and
eight more run on a console only, 28 there in all. In three groups:

- **The machinery** (the first nine): the unit takes its programs, runs a batch, and
  comes to rest. On a console each of these can fail on its own; on a PC they pass by
  construction.
- **The picture** (the last eleven): each names the rule its triangle is there for.
  They hold the reference, and on a console the programs, to the lighting and skipping
  rules.
- **Bit for bit, console only** (eight): "VU1 memory holds the batch's settings" and
  "VU1 output equals the reference", the same two for the lit batch, and for each fog
  program "VU1 ran the batch with fog" and "the program with fog equals its reference"
  (with "coloured lights and" in the names of the second). These are the measurement:
  they prove that the PC's stand-in and the console's program are the same computation.

### Ideas to change

| Change | What happens |
|---|---|
| In `setup`, point the light away: `to_light: [0.0, 0.0, -1.0]` | 4 of 20 fail: the red, the green, the half-bright and the far-crossing triangle are all checked for their lit colour, and with the light behind them they are dark. The skipping checks still pass: light does not decide what is drawn |
| `double_sided: true` in `setup` | 2 fail: "a triangle facing away is not drawn" and "the lit program skips what faces away or reaches outside". The picture above shows the two triangles that appear |
| `skip_outside: false` in `setup` | 5 fail, not only the check about skipping: the triangles that reach outside are now sent to the graphics chip as they are and land on other triangles' test pixels. This is why the program must skip what it cannot cut |
| In the lit batch, take the sky's light away: `sky: [0.0, 0.0, 0.0]` | 2 fail, the two that expect the sky's blue in the colour: "a lit surface adds its lights' colours to the sky's and the ground's" and the tilted one. The check for light stronger than full still passes |
| Remove the three lines that print and compare inside `#[cfg(target_arch = "mips64")]` | By reading `main`: nothing changes on a PC or the web, where that block is not compiled. On a console the bit-for-bit comparison would be gone, and with it the reason to run the program there |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Fog by distance](../effects/fog.md) | `Fog` at `src/lib.rs` line 252 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 26 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

(The `Fog` found there is the graphics crate's own type of that name, not the engine's
resource.)

### Console status

Passed on a console on 27 December 2026: 28 of 28 checks. The output of all four programs
equals the references bit for bit. A triangle takes 70 and 82 cycles in the two without fog;
the two with fog have been timed on a model only (73 and 85). Files:
`examples/vu1test/src/lib.rs`.

## The `shades` example

### What it shows

A measuring program: it draws one shaded triangle after another, 52 of them, and writes
each picture to the development machine. From a console's 52 files the way the real
chip steps colours across a triangle was worked out and built into the software model.
It has no single picture of its own; this is one of the 52:

![A triangle shaded between an orange, a green and a violet corner](../images/measuring/shades-mixed.png)
*Picture 16 of `shades`, "mixed colours", as the model draws it.*

What it found (changelog, version 0.10.0): the chip does not weigh a triangle's three
corner colours at each pixel, as a textbook would. It starts from one corner, steps
with gradients made from a reciprocal of the area that keeps only 8 significant bits,
and works in blocks of 8 by 2 pixels. With that in the model, all 52 pictures come out
byte for byte the same on a PC as on the console, and `triangle` has the console's
checksum everywhere.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc shades --run` |
| In a browser | `./x web shades --run` |
| On a console | `./x ps2 shades --release --run` |
| Its checks | `./x pc shades --test`, `./x web shades --test`, `./x ps2 shades --release --test` |

`./x pc … --test` and `./x web … --test` run it too: on a PC the files go to a temporary
folder that is deleted, and a web build keeps them in the page's storage, in memory
under the test runner. The pictures on this page were taken that way, and reduced to
64 colours, which is why their shading looks blotchy here.

To compare the model with a console, run it on both and compare the files:

```sh
./x ps2 shades --release --test    # the console's pictures → target/ps2/release/
./x pc shades --run                # the model's            → target/pc/debug/shades/
cmp target/ps2/release/shade_16.raw target/pc/debug/shades/shade_16.raw
```

`cmp` prints nothing when two files are the same.

### Reading the output

One line per picture, its number and its name (`16 mixed colours`), then the check.
The files are `shade_00.raw` to `shade_51.raw` (the whole screen each) and
`shades.txt`, which lists what was drawn in each: for every corner its position in
sixteenths of a pixel, its colour and its alpha.

```text
shade_16.raw  mixed colours:  (5120,960) Rgb(200, 100, 50) a128  (1920,6912) Rgb(30, 220, 128) a128  (8320,6912) Rgb(90, 10, 240) a128
```

### Controls

None: it runs by itself.

### Its assets

None. It makes files instead: 52 pictures of 1.3 MB each and a list.

### A tour of the source

One file, `examples/shades/src/lib.rs`. The whole program is a list of cases and a
loop.

**The cases** differ in one thing at a time, so that each rule of the chip can be
found by itself:

From `examples/shades/src/lib.rs`, lines 77-89:

```rust
    let mut cases: Vec<(&str, [FineVertex; 3])> = alloc::vec![
        // 00-05: the same triangle with its corners sent in each of the six orders.
        ("order abc", [a, b, c]),
        ("order acb", [a, c, b]),
        ("order bac", [b, a, c]),
        ("order bca", [b, c, a]),
        ("order cab", [c, a, b]),
        ("order cba", [c, b, a]),
        // 06-09: moved by whole pixels.
        ("moved 1,0", moved([a, b, c], 16, 0)),
        ("moved 3,0", moved([a, b, c], 48, 0)),
        ("moved 0,1", moved([a, b, c], 0, 16)),
        ("moved 5,1", moved([a, b, c], 80, 16)),
```

A `FineVertex` is a corner with its position in sixteenths of a pixel, the finest the
chip takes. The first triangle is the one `triangle` draws. After the six orders and
the moves come other shapes and sizes, other colours, corners at odd pixels (the
groups named A and B: which corner does the chip start from?), alpha that differs from
corner to corner (C), corners between pixels (D), and extremes: a triangle of 9
pixels, a sliver, corners off the screen, half the screen (E).

**The loop** draws a case alone on a cleared screen, reads the screen back and writes
it out:

From `examples/shades/src/lib.rs`, lines 258-267:

```rust
    for (number, (name, corners)) in cases.iter().enumerate() {
        let mut p = Packet::new();
        screen.clear(&mut p, BACKGROUND);
        screen.triangle_fine(&mut p, *corners);
        p.send_and_finish();
        let snap = Snapshot::take(&screen);
        let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        if fs::write(&format!("host:shade_{number:02}.raw"), &bytes).is_ok() {
            written += 1;
        }
```

`fs::write("host:…")` writes to the development machine. The picture is not judged
here at all: the judging was done afterwards, on the files.

### What it checks

1 checks in a run on a PC (`./x pc shades --test`); the program prints each with `ok` or
`FAIL`:

- every picture was written

It proves only that the measurement is complete: a file for every case. Whether the
pictures are *right* is not something this program can know; on a console they are
right by definition. (Older text, and the comment in `tools/matrix`, said this program
has no checks. It has this one.) The sweeps of every example on a PC and on the web
leave it out.

### Ideas to change

| Change | What happens |
|---|---|
| Stop after seventeen: add `cases.truncate(17);` before `let mut list = String::new();` | 17 lines are printed, 17 files written, and the check passes: it compares the files written with the length of the list, whatever that is |
| Write somewhere a PC does not have: `"mc0:shade_{number:02}.raw"` | On a PC "every picture was written" fails, 0 of 1 pass: only `host:` is a place there, and every write reports an error. This is the check doing its one job |
| Add a case of your own at the end of the list, three `FineVertex` values | By reading `main`: one more line and a file `shade_52.raw`; the check passes. The model was fitted to the 52 that a console drew, so a new shape is a new question to put to a console, not a proof |
| Change `BACKGROUND` | By reading `main`: every picture is cleared to the new colour, so none equals a console's saved file any more, and the program cannot notice: it compares nothing. Keep the inputs of a measurement fixed once a console has answered |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 265 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 280 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Run on a real PlayStation 2; its 52 pictures are what the model's shading was made
from. Files: `examples/shades/src/lib.rs`. See also
[What is not the same](../PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised).

## The `texels` example

### What it shows

A measuring program for textures on triangles. A *texel* is one point of a texture. For
every pixel of a textured triangle the chip must pick a texel, and which one it picks,
at the edges and far away, is its own arithmetic. The program draws 32 textured
triangles over a texture whose every texel says where it is (its red is its column,
its green its row), and writes each picture out. A picture therefore shows, pixel by
pixel, the texel the chip chose.

![A right-angled triangle that goes from black at its corner to red along the top and green down the side](../images/measuring/texels-one-to-one.png)
*Picture 0 of `texels`, "A1 one to one": one texel per pixel. Red grows to the right
with the column, green downwards with the row.*

What it found (changelog, version 0.10.1): the chip gives the triangle's coordinates
one exponent, steps them with gradients of 10 fraction bits, and divides with a 17-bit
reciprocal read from a table. The 32 pictures, 73,000 pixels off before, are identical
when the model is given the console's inputs. Still open: the last bit of a gradient in
about one triangle in twenty, and depth across a triangle.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc texels --run` |
| In a browser | `./x web texels --run` |
| On a console | `./x ps2 texels --release --run` |
| Its checks | `./x pc texels --test`, `./x web texels --test`, `./x ps2 texels --release --test` |

A PC and a web run work as for `shades`. Comparing with a console works as for
[`shades`](#the-shades-example), with `texel_NN.raw`.

### Reading the output

One line per picture (`00 A1 one to one`), then two checks. The files are
`texel_00.raw` to `texel_31.raw` and `texels.txt`. The list gives each corner's
position in sixteenths of a pixel, and then the three numbers the chip is sent for it
(s/w, t/w and 1/w: the texture coordinates and the corner's distance) **as the bits of
the `f32` numbers** in hexadecimal, so that nothing is lost in printing:

```text
texel_00.raw  A1 one to one:  (1600,1600) s00000000 t00000000 q3f800000  …
```

`q3f800000` is the float 1.0.

### Controls

None: it runs by itself.

### Its assets

None in the repository. One optional file is read if it lies where the program was
started: `probes.bin`, a list of further triangles to draw (see the tour).

### A tour of the source

One file, `examples/texels/src/lib.rs`.

**The texture that says where it is**:

From `examples/texels/src/lib.rs`, lines 56-59:

```rust
    let pixels: Vec<u32> = (0..SIZE * SIZE)
        .map(|i| (i % SIZE) | (i / SIZE) << 8 | 0x40 << 16 | 0x80 << 24)
        .collect();
    let texture = screen.upload(SIZE, SIZE, &pixels);
```

256 by 256 texels; red is the column (`i % SIZE`), green the row, blue a fixed 0x40.
The corners are drawn in grey 128, which leaves a texture's colours as they are.

**The cases**, in four groups: A, one texel per pixel, moved and slid by parts of a
pixel and of a texel (does a pixel take the texel under its centre or under its
corner?); B, the texture stretched and squeezed; C, corners at different distances,
where the chip divides for every pixel; D, past the texture's edges, small and thin
triangles.

**The loop** is that of `shades`, with a texture bound and a textured triangle:

From `examples/texels/src/lib.rs`, lines 262-267:

```rust
    for (number, (name, corners)) in cases.iter().enumerate() {
        let mut p = Packet::new();
        screen.clear(&mut p, BACKGROUND);
        screen.bind_texture(&mut p, &texture, false);
        screen.triangle_3d_shaded(&mut p, *corners, true, false);
        p.send_and_finish();
```

**Probes from a file.** When the first pictures raised new questions, building and
sending a new program for each was slow. So the program also reads `host:probes.bin`:
a list of triangles, given as the very bits the chip is sent, and draws each set into
`probe_NNN.raw`. A new question is then a new file, not a new build:

From `examples/texels/src/lib.rs`, lines 335-342:

```rust
        for _ in 0..triangles * 3 {
            let mut word = || words.next().unwrap_or(0);
            let (x, y, s, t, q) = (word() as i32, word() as i32, word(), word(), word());
            p.reg(gp::ST, s as u64 | (t as u64) << 32);
            p.reg(gp::RGBAQ, 0x8080_8080 | (q as u64) << 32);
            let (fx, fy) = ((x + ox) as u64 & 0xFFFF, (y + oy) as u64 & 0xFFFF);
            p.reg(gp::XYZ2, fx | fy << 16);
        }
```

`p.reg` writes one register of the chip directly: here the program goes below even the
graphics crate's own drawing calls. The file's layout is in the comment above `probes`
in the source: 32-bit words, the letters `PRB1` (or `PRBO`, "probes only", which skips
the 32 pictures), a count of pictures, then triangles of three corners of five words.
Without the file, this part does nothing. The repository holds no `probes.bin` and no
tool that writes one; the 14 probe sets of the measurement were made outside it.

### What it checks

2 checks in a run on a PC (`./x pc texels --test`); the program prints each with `ok` or
`FAIL`:

- every picture was written
- every probe picture was written

As with `shades`, they prove that the measurement is complete, not that it is right.
The second passes when there is no `probes.bin`, and fails when the file is there but
does not begin with `PRB1` or `PRBO`. (Older text said this program has no checks; it
has these two.) The sweeps of every example on a PC and on the web leave it out.

### Ideas to change

| Change | What happens |
|---|---|
| Stop after the first: put `cases.truncate(1);` just before `let file = fs::read("host:probes.bin")…` | One line (`00 A1 one to one`), one file, and both checks pass |
| Put a file named `probes.bin` that begins with other letters beside the program | By reading `probes`: the first four bytes are neither `PRB1` nor `PRBO`, the function returns false, and "every probe picture was written" fails. The 32 pictures are still written |
| A `probes.bin` that begins with `PRBO` | By reading `main`: `cases.clear()` runs, no `texel_NN.raw` is written, and "every picture was written" passes with nothing to write. Only the probes are drawn |
| Change the texture's fixed blue, `0x40 << 16` | By reading `main`: every picture changes in its blue only; red and green still name the column and the row. The pictures no longer equal a console's saved files byte for byte |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 258 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 293 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Run on a real PlayStation 2: 32 pictures and 14 further probe sets, from which the
model's texture arithmetic was made. Files: `examples/texels/src/lib.rs`. See also
[What is not the same](../PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised).

## The `blends` example

### What it shows

A measuring program for blending: how a pixel that is drawn joins the colour already
there. Ordinary transparency was measured on a console long ago. The two other modes
the engine offers, adding and subtracting
([Blend modes](../effects/blend-modes.md#blend-modes-glow-and-shade)), are drawn by the
model with a formula from the chip's public documentation,

```text
((A - B) * C >> 7) + D        per colour channel; alpha 0x80 is 1.0
```

which this program measured on a console: the documentation is right, for every value tried.
It draws 14 grids of 512 blended cells each, reads them back, and compares every cell with the
formula.

![A band of small coloured cells near the top of a dark screen: plain stripes on the left, a checkered pattern of blended cells to the right](../images/measuring/blends-last-grid.png)
*What is on screen when `blends` ends: the last grid, "13 subtract, rectangle,
colours". Eight rows of ground colour, 64 blended cells in each.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc blends --run` |
| In a browser | `./x web blends --run` |
| On a console | `./x ps2 blends --release --run` |
| Its checks | `./x pc blends --test`, `./x web blends --test`, `./x ps2 blends --release --test` |

It runs and passes on a PC and under the web's test runner; the sweep of all examples on
the web leaves it out, because a page in a browser has no room for its files.

### Reading the output

One line for each grid, then three checks:

```text
00 over, rectangle: 0 of 512 cells differ from the formula
01 add, rectangle: 0 of 512 cells differ from the formula
…
13 subtract, rectangle, colours: 0 of 512 cells differ from the formula
```

On a PC every count is 0, and that says little: there the model is compared with its
own formula, which only shows that the program is sound. **On a console the counts are
the result.** A grid that is not 0 is a setting where the real chip does something
other than the documentation says, and `blends.txt` then lists every such cell:

```text
  source 80c8c8c8 on 80c8c8c8: console 80ffffff, formula 80ffffff
```

(the source pixel, the pixel under it, what was read back, what the formula gives; a
line appears only where the last two differ). Each grid is also written whole to
`blend_00.raw` … `blend_13.raw`.

### Controls

None: it runs by itself.

### Its assets

None: two textures of 8 by 8 texels are made in code.

### A tour of the source

One file, `examples/blends/src/lib.rs`.

**The values.** A grid has eight rows, one for each colour that is already on screen,
and 64 columns: eight source colours for each of eight alphas.

From `examples/blends/src/lib.rs`, lines 40-43:

```rust
/// Source colours, destination colours and alphas: eight of each.
const SOURCES: [u8; 8] = [0x00, 0x01, 0x03, 0x7F, 0x80, 0x81, 0xC8, 0xFF];
const UNDER: [u8; 8] = [0x00, 0x01, 0x10, 0x7F, 0x80, 0x81, 0xC8, 0xFF];
const ALPHAS: [u8; 8] = [0x00, 0x01, 0x40, 0x7F, 0x80, 0x81, 0xC0, 0xFF];
```

They are the values where a mistake would show: 0, 1, just under and over a half,
full, and some in between, so that sums go above 255 and differences below 0.

**The cases.** Each grid is one setting of the chip. The first is the control:

From `examples/blends/src/lib.rs`, lines 105-110:

```rust
const CASES: [Case; 14] = [
    // The control: ordinary transparency, which the model has from measurements.
    case("00 over, rectangle", OVER, 1, Source::Corner),
    case("01 add, rectangle", ADD, 1, Source::Corner),
    case("02 subtract, rectangle", SUBTRACT, 1, Source::Corner),
    case("03 add, rectangle, wrapping", ADD, 0, Source::Corner),
```

The second argument is the chip's blend register, the third says whether a result
stops at 0 and 255 or wraps around, the fourth where the source's colour and alpha come
from: a plain rectangle's corner, a texel, or a texel's colour with the corner's alpha.
Later cases blend by a fixed alpha and by the alpha already on screen, and the last two
use three different colour channels to show that channels do not affect each other.

**The formula, written out again.** The program does not ask the model what a cell
should be; it has its own copy of the documented arithmetic:

From `examples/blends/src/lib.rs`, lines 198-210:

```rust
    let mix = |shift: u32| {
        let input = |selector: u64| match selector {
            0 => channel(source, shift),
            1 => channel(under, shift),
            _ => 0,
        };
        let value = (((input(select(0)) - input(select(1))) * factor) >> 7) + input(select(3));
        if case.clamp == 1 {
            value.clamp(0, 255) as u32
        } else {
            (value & 0xFF) as u32
        }
    };
```

So on a PC two independent writings of the formula are compared (the model's and this
one), and on a console this one is compared with the chip.

**The loop** draws what is under the cells, reads it back (`before`), draws the
blended cells with the case's setting, reads again (`after`) and compares the middle of
every cell. Reading the ground back first means that "expected" is worked out from what
was really there, not from what the program meant to put there.

### What it checks

3 checks (`./x pc blends --test`); the program prints each with `ok` or `FAIL`:

- every picture and the list were written
- ordinary transparency is as it was measured (the control)
- every blended pixel is what the documented formula says

The first is completeness. The second is the **control**: grids 00 and 05 are ordinary
transparency, already measured, so if they fail the fault is in the program or the run
and nothing else may be read. The third is the question itself. On a console it may
fail, and that is a result, not a broken test: it says the documentation and the chip
differ, and `blends.txt` says where.

### Ideas to change

| Change | What happens |
|---|---|
| Spoil the program's copy of the formula: `>> 8` in place of `>> 7` in `formula` | Every grid differs, the control too (`00 over, rectangle: 334 of 512 cells differ from the formula`), and two checks fail: the control and the formula. That is how a wrong program looks, as opposed to a chip that differs: the control fails with it |
| Always stop at 0 and 255: `p.reg(gp::COLCLAMP, 1);` | Only the two wrapping grids differ (`03 … 159 of 512`, `04 … 194 of 512`); the formula check fails and the control passes. That is how a real difference in one setting would look |
| Change one of the `SOURCES`, say `0x03` to `0x02` | By reading `main`: what a cell should be is worked out from the pixels read back, so other colours are blended and every count stays 0 on a PC |
| Remove a case from `CASES` (and make the array 13 long) | By reading `main`: files are numbered by place in the list, so every later `blend_NN.raw` moves down by one. The control check still finds its grids, by their setting and not by their number |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 287 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 328 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a console on 28 December 2026: 3 of 3 checks. In all 14 grids 0 of 512 cells differ
from the formula, and the 14 `.raw` files are a PC's byte for byte. Files:
`examples/blends/src/lib.rs`. See also [What was
measured](../effects/blend-modes.md#what-was-measured).

## The `bilin` example

### What it shows

A measuring program for smoothed textures. *Bilinear filtering* mixes the four nearest texels
for each pixel, so that an enlarged texture looks soft, not blocky. The engine **does not
offer it** yet. The rule is to measure before drawing, so the software model got a *candidate*
first, a formula written from open-source descriptions of the chip that no game can turn on.
This program measured it on a console, and it is the chip's formula.

It draws 51 small pictures ("probes"), each twice at the same place:

1. with a tiny texture (4 or 8 texels a side) and the filter under test;
2. with a 512 by 512 texture whose every texel says where it is, unsmoothed, over the
   same corners. This second picture is the chip's own texture coordinate at every
   pixel, so nobody has to model how the chip steps coordinates to read the first.

![A small square of soft red, white and light blue stripes on a dark screen](../images/measuring/bilin-last-probe.png)
*What is on screen when `bilin` ends: the window of the last probe, "F4 rectangle,
four values, colour FF".*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bilin --run` |
| In a browser | `./x web bilin --run` |
| On a console | `./x ps2 bilin --release --run` |
| Its checks | `./x pc bilin --test`, `./x web bilin --test`, `./x ps2 bilin --release --test` |

It runs and passes on a PC and under the web's test runner. After a console run, the files go to the fitting tool, which
tries every combination of the uncertain choices and says which reproduce the dumps:

```sh
./x ps2 bilin --release --test     # writes bilin.txt and bilin_00..50.raw (26 MB)
mkdir -p ../bilin-console && mv target/ps2/release/bilin.txt target/ps2/release/bilin_*.raw ../bilin-console/
python3 tools/fit-bilinear.py ../bilin-console
```

On the files of a console the script ends with `CONVERGED: the model's candidate is the
chip's.`

### Reading the output

One line per probe, then three checks:

```text
00 C1 control: rectangle, 16 times: 0 of 16384 pixels differ from the candidate
04 T1 rectangle, 16 times: 0 of 16384 pixels differ from the candidate
…
50 F4 rectangle, four values, colour FF: 0 of 16384 pixels differ from the candidate
```

The first letter of a name is the probe's family:

| Family | The question |
|---|---|
| C | Controls, unsmoothed: do the two pictures of a probe agree? This checks the method |
| T | Which four texels, and where the sample point sits (one bright texel among dark ones) |
| W | How wide the weights are, the rounding, the order of the sums (noise textures) |
| E | Past the edges, stopping and repeating |
| P | A palette texture: are colours mixed, or palette numbers? |
| A | The alpha channel, with the alpha test and with blending |
| M | Which of the chip's two filter settings applies (enlarging, reducing) |
| F | The corner colour: is the texel smoothed first and multiplied after? |

As with `blends`, a PC's zeros show only that program and model agree; on a console
the counts are the first answer. The files are `bilin_NN.raw` (a window of 256 by 256
pixels, the smoothed picture first, then the picture of places) and `bilin.txt`.

### Controls

None: it runs by itself.

### Its assets

None: seven small textures and the 512 by 512 one are made in code.

### A tour of the source

One file, `examples/bilin/src/lib.rs`, the longest of these programs (868 lines), most
of it the list of probes.

**A probe** is a texture, the chip's filter setting, what happens past the edges, a
corner colour, an alpha test, blending, and a shape:

From `examples/bilin/src/lib.rs`, lines 116-127:

```rust
const fn probe(name: &'static str, texture: usize, shape: Shape) -> Probe {
    Probe {
        name,
        texture,
        tex1: LINEAR,
        stop: (true, true),
        colour: 0x8080_8080,
        least: 0,
        blend: false,
        shape,
    }
}
```

Most probes are this default with one thing changed, which is how each family asks one
question.

**The texture that says where it is** has 512 texels a side, and the small textures 8
(or 4): 64 or 128 of its texels for each texel of a small one. Read unsmoothed over the
same corners, it gives the coordinate with 6 or 7 fraction bits:

From `examples/bilin/src/lib.rs`, lines 537-540:

```rust
/// Fraction bits the address texture gives a coordinate of a texture this wide.
fn fraction_bits(size: u32) -> u32 {
    ADDRESS.trailing_zeros() - size.trailing_zeros()
}
```

**The candidate, written out again**, as `blends` does with its formula:

From `examples/bilin/src/lib.rs`, lines 642-648:

```rust
fn smoothed(small: &Small, stop: (bool, bool), (u, v): (i32, i32), bits: (u32, u32)) -> u32 {
    let split = |fine: i32, bits: u32| {
        let moved = fine - (1 << (bits - 1));
        (moved >> bits, (moved & ((1 << bits) - 1)) >> (bits - 4))
    };
    let ((u, across), (v, down)) = (split(u, bits.0), split(v, bits.1));
    let step = |a: i32, b: i32, w: i32| a + (((b - a) * w) >> 4);
```

In words: half a texel is taken off the coordinate; its whole part names the first of
two texels and the next 4 bits are the weight of the second; left and right are mixed
first, then upper and lower, each step `a + ((b - a) * w >> 4)`. Every one of those
choices is a guess from other people's descriptions, and the fitting tool tries the
alternatives.

**`main`** draws each probe twice, writes both windows to one file, and compares every
pixel of the smoothed picture with `smoothed` at the coordinate the second picture
gives. A probe that draws nothing where it should counts against the controls.

### What it checks

3 checks (`./x pc bilin --test`); the program prints each with `ok` or `FAIL`:

- every picture and the list were written
- unsmoothed pictures agree with the places read back (the controls)
- every smoothed pixel is what the candidate says

The first is completeness. The second holds the **method**: if an unsmoothed picture does not
show the texel that the picture of places names, the idea of reading the chip's coordinate
from a second picture does not work on that machine, and nothing else may be read. The third
is the question. On a console it would fail if the candidate were wrong anywhere; it passed.
No picture's checksum is kept anywhere: the counts say more.

### Ideas to change

| Change | What happens |
|---|---|
| Halve the weights in the program's copy of the candidate: `>> 5` in `step`, inside `smoothed` | The four controls still read 0 and the second check passes; every smoothed probe differs (`13 W1 rectangle, 16 times: 15855 of 16384 pixels differ from the candidate`) and the third check fails. The probes that enlarge unsmoothed (M2, M4, M5, M7, M11) stay at 0: a first reading of what a family tells |
| Remove a probe from the list | By reading `main`: files are numbered by place in the list (`bilin_{number:02}.raw`), so every later file moves down by one and no longer lines up with dumps a console made before |
| Change the candidate itself, in `crates/ps2-softgs/src/bilinear.rs` | Not to be done by hand: the result of a fit is ported there (the file's own comment). Changed alone, the third check fails on a PC, because this program's copy still says the old thing |
| Change `WINDOW` from 256 | By reading `main`: each file holds two windows of that size, and `bilin.txt` records the size in its first lines for the fitting tool |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Sprites](../2d.md#sprites) | `Sprite` at `src/lib.rs` line 94 |
| [Files on the development machine](../assets/files.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 765 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 854 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

(The `Sprite` in that table is this program's own name for a rectangle, not the
engine's sprite.)

### Console status

Passed on a console on 28 December 2026: 3 of 3 checks, and no pixel of the 51 probes differs
from the candidate. The fitting script finds exactly one combination that fits every family:
half a texel taken off, weights of 4 bits, across and then down, each step cut, and the filter
for enlarging alone deciding.

What the check cannot see is the model's own **texture coordinate**, because it uses the
chip's. For that the files of a console and a PC are compared: 42 of 51 are the same byte for
byte. The other nine are all triangles whose coordinates go to zero and below. There the
model's coordinate is 1/64 of a texel too low at many pixels, and in six of the nine the
smoothed picture shows it. The 13 triangles that stay above zero agree everywhere. This is not
corrected yet.

Files: `examples/bilin/src/lib.rs`, `tools/fit-bilinear.py`,
`crates/ps2-softgs/src/bilinear.rs` (the formula). See also [What is not the
same](../PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised).
