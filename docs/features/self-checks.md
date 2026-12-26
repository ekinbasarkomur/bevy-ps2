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

## Used in

Every example in which `Checks` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Checks` at `examples/aim/src/lib.rs` line 438 |  |
| [`aim-targets`](../examples/aim-targets.md) | `Checks` at `examples/aim-targets/src/lib.rs` line 427 |  |
| [`assets`](../examples/assets.md) | `Checks` at `examples/assets/src/lib.rs` line 108 |  |
| [`auto-lod`](../examples/auto-lod.md) | `Checks` at `examples/auto-lod/src/lib.rs` line 241 |  |
| [`beep`](../examples/beep.md) | `Checks` at `examples/beep/src/lib.rs` line 76 |  |
| [`bigvram`](../examples/bigvram.md) | `Checks` at `examples/bigvram/src/lib.rs` line 172 |  |
| [`bilin`](../examples/bilin.md) | `Checks` at `examples/bilin/src/lib.rs` line 854 |  |
| [`blends`](../examples/blends.md) | `Checks` at `examples/blends/src/lib.rs` line 328 |  |
| [`bricks`](../examples/bricks.md) | `Checks` at `examples/bricks/src/lib.rs` line 413 |  |
| [`bumps`](../examples/bumps.md) | `Checks` at `examples/bumps/src/lib.rs` line 646 |  |
| [`cameras`](../examples/cameras.md) | `Checks` at `examples/cameras/src/lib.rs` line 659 |  |
| [`climb`](../examples/climb.md) | `Checks` at `examples/climb/src/lib.rs` line 596 |  |
| [`cubes`](../examples/cubes.md) | `Checks` at `examples/cubes/src/lib.rs` line 104 |  |
| [`debugs`](../examples/debugs.md) | `Checks` at `examples/debugs/src/lib.rs` line 190 |  |
| [`display`](../examples/display.md) | `Checks` at `examples/display/src/lib.rs` line 74 |  |
| [`dusk`](../examples/dusk.md) | `Checks` at `examples/dusk/src/lib.rs` line 80 |  |
| [`echoes`](../examples/echoes.md) | `Checks` at `examples/echoes/src/lib.rs` line 483 |  |
| [`ecs-bench`](../examples/ecs-bench.md) | `Checks` at `examples/ecs-bench/src/lib.rs` line 37 |  |
| [`embers`](../examples/embers.md) | `Checks` at `examples/embers/src/lib.rs` line 142 |  |
| [`extras`](../examples/extras.md) | `Checks` at `examples/extras/src/lib.rs` line 173 |  |
| [`feet`](../examples/feet.md) | `Checks` at `examples/feet/src/lib.rs` line 385 |  |
| [`files`](../examples/files.md) | `Checks` at `examples/files/src/lib.rs` line 11 |  |
| [`fog`](../examples/fog.md) | `Checks` at `examples/fog/src/lib.rs` line 70 |  |
| [`forage`](../examples/forage.md) | `Checks` at `examples/forage/src/lib.rs` line 459 |  |
| [`gallery`](../examples/gallery.md) | `Checks` at `examples/gallery/src/lib.rs` line 278 |  |
| [`gamepad`](../examples/gamepad.md) | `Checks` at `examples/gamepad/src/lib.rs` line 16 |  |
| [`gleamway`](../examples/gleamway.md) | `Checks` at `examples/gleamway/src/demo.rs` line 738 |  |
| [`hopper`](../examples/hopper.md) | `Checks` at `examples/hopper/src/lib.rs` line 388 |  |
| [`jukebox`](../examples/jukebox.md) | `Checks` at `examples/jukebox/src/lib.rs` line 376 |  |
| [`lantern`](../examples/lantern.md) | `Checks` at `examples/lantern/src/lib.rs` line 121 |  |
| [`launches`](../examples/launches.md) | `Checks` at `examples/launches/src/lib.rs` line 247 |  |
| [`layers`](../examples/layers.md) | `Checks` at `examples/layers/src/lib.rs` line 337 |  |
| [`ledges`](../examples/ledges.md) | `Checks` at `examples/ledges/src/lib.rs` line 542 |  |
| [`levels`](../examples/levels.md) | `Checks` at `examples/levels/src/lib.rs` line 493 |  |
| [`menu`](../examples/menu.md) | `Checks` at `examples/menu/src/lib.rs` line 392 |  |
| [`mist`](../examples/mist.md) | `Checks` at `examples/mist/src/lib.rs` line 85 |  |
| [`mixes`](../examples/mixes.md) | `Checks` at `examples/mixes/src/lib.rs` line 74 |  |
| [`models`](../examples/models.md) | `Checks` at `examples/models/src/lib.rs` line 130 |  |
| [`motor`](../examples/motor.md) | `Checks` at `examples/motor/src/lib.rs` line 658 |  |
| [`music`](../examples/music.md) | `Checks` at `examples/music/src/lib.rs` line 75 |  |
| [`pictures`](../examples/pictures.md) | `Checks` at `examples/pictures/src/lib.rs` line 121 |  |
| [`players`](../examples/players.md) | `Checks` at `examples/players/src/lib.rs` line 311 |  |
| [`puppet`](../examples/puppet.md) | `Checks` at `examples/puppet/src/lib.rs` line 258 |  |
| [`quads`](../examples/quads.md) | `Checks` at `examples/quads/src/lib.rs` line 168 |  |
| [`rally`](../examples/rally.md) | `Checks` at `examples/rally/src/lib.rs` line 544 |  |
| [`saves`](../examples/saves.md) | `Checks` at `examples/saves/src/lib.rs` line 42 |  |
| [`scene`](../examples/scene.md) | `Checks` at `examples/scene/src/lib.rs` line 266 |  |
| [`screens`](../examples/screens.md) | `Checks` at `examples/screens/src/lib.rs` line 907 |  |
| [`selftest`](../examples/selftest.md) | `Checks` at `examples/selftest/src/lib.rs` line 28 |  |
| [`shades`](../examples/shades.md) | `Checks` at `examples/shades/src/lib.rs` line 280 |  |
| [`slots`](../examples/slots.md) | `Checks` at `examples/slots/src/lib.rs` line 158 |  |
| [`sparks`](../examples/sparks.md) | `Checks` at `examples/sparks/src/lib.rs` line 239 |  |
| [`sprites`](../examples/sprites.md) | `Checks` at `examples/sprites/src/lib.rs` line 189 |  |
| [`stress`](../examples/stress.md) | `Checks` at `examples/stress/src/lib.rs` line 324 |  |
| [`sweeps`](../examples/sweeps.md) | `Checks` at `examples/sweeps/src/lib.rs` line 407 |  |
| [`targets`](../examples/targets.md) | `Checks` at `examples/targets/src/lib.rs` line 618 |  |
| [`texels`](../examples/texels.md) | `Checks` at `examples/texels/src/lib.rs` line 293 |  |
| [`tiles`](../examples/tiles.md) | `Checks` at `examples/tiles/src/lib.rs` line 747 |  |
| [`triangle`](../examples/triangle.md) | `Checks` at `examples/triangle/src/lib.rs` line 52 |  |
| [`tweens`](../examples/tweens.md) | `Checks` at `examples/tweens/src/lib.rs` line 485 |  |
| [`vu1test`](../examples/vu1test.md) | `Checks` at `examples/vu1test/src/lib.rs` line 26 |  |
| [`walker`](../examples/walker.md) | `Checks` at `examples/walker/src/lib.rs` line 570 |  |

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
