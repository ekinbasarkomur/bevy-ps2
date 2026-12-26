# Checks that run the same everywhere

Category: [Features](README.md) › Platform and tools

## What it is

A game can be its own test. It counts checks at a fixed frame and prints one line,
`PS2TEST status=N`, where N is the number of failed checks. The same checks run on a PC,
in WebAssembly and on a real PlayStation 2, and a program can read its own picture back
from video memory to compare pixels or a checksum of the whole frame.

## Turn it on

Add a system that uses `ps2_rt::test::Checks`, and run the game with `--test`. The
runners show the program's output, stop at that line and exit with N.

```sh
./x pc  bricks --test            # on this machine
./x web bricks --test            # in WebAssembly, under Node
./x ps2 bricks --release --test  # on the console (needs PS2HOSTNAME)
```

## Smallest example

```rust
use ps2_rt::test::Checks;

fn checks(stats: Res<FrameStats>, players: Query<&Transform, With<Player>>) {
    if stats.frame != 60 {
        return;
    }
    let mut t = Checks::new();
    t.check("there is one player", players.iter().count() == 1);
    t.report();     // prints "PS2TEST status=N" and lets the game carry on
}
// in main:  .add_systems(First, checks)
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `t.report()` / `t.finish()` | | Print the verdict and carry on, or end the program |
| `Snapshot::take(&display.screen)` | | The picture read back (`ps2_gs::readback`): `pixel(x, y)`, `crc32()` |
| `test_frames` in the game's `Cargo.toml` | 3000 | Frames the web test waits for a result; `PS2_TEST_FRAMES` for one run |
| `tools/pc-test -t`, `tools/ps2-test -t <seconds>` | 60, 20 | How long the PC runner waits; how long the console may stay silent |
| `tools/matrix <pc or web or ps2>` | every example | Every example in turn with a table; what CI runs |

Exit status: 0 is a pass, 1 to 100 that many failed checks, 101 a panic, 102 a CPU fault
on the console, 124 no result.

## Blender properties

None: this is set in code.

## Example program

- [`selftest`](../examples/selftest.md): checks of the basics, with no picture.
- [`triangle`](../examples/triangle.md): reads the framebuffer back.
- [`quads`](../examples/quads.md): a picture compared with a console's checksum.
- [`players`](../examples/players.md): checked through recorded input.

## Cost and limits

- Console status: **run on a real PlayStation 2**, by hand over the network. Tests on
  the console are not automated in CI and no emulator is used.
- Rectangles, sprites and colour-shaded triangles compare bit for bit between a console
  and the software model. Textured meshes do not yet: check a few pixels with a tolerance.
- A PAL picture is 640x512 and an NTSC one 640x448: measure from the middle.
- Times mean something only on the console: guard them with `cfg!(target_arch = "mips64")`.

## Guide and reference

- Guide: [Testing a game](../testing.md#writing-checks),
  [the protocol](../testing.md#the-protocol), [checking the picture](../testing.md#checking-the-picture)
- Reference: [`FrameStats`](../reference.md#framestats), [`Color`](../reference.md#color),
  [`Recording`](../reference.md#recording)
- Related features: [A clock that steps one TV frame](frame-clock.md),
  [Recorded input and games that play by themselves](recorded-input.md),
  [Random numbers that repeat](random-numbers.md), [Crash screens](crash-screens.md)
