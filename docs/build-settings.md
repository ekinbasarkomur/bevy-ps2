# Build settings for the console

A console program may take at most 4 MiB of the PS2's 32 MiB
([memory budgets](performance.md#memory-budgets)). How the compiler optimises the
program decides much of its size, and some of its speed. `./x ps2` has five
**build settings** for that, from the usual one to the smallest program, and can build a
game in all five at once so that you can compare them on your own game.

```sh
./x ps2 mygame --release                          # the default setting
./x ps2 mygame --release --opt=size-fast-frame    # another setting
./x ps2 mygame --release --opt=all                # every setting, and a table of sizes
./x ps2 mygame --release --opt=all --test         # ... and each one run on the console
```

Only console release builds take `--opt`. PC and web builds always use the default
setting, and `./x pc` or `./x web` with `--opt` (other than `--opt=default`) stops with a
message saying so; a debug build stops too, since the settings change the release
build only.

## The settings

| Setting | What it does |
|---|---|
| `default` | Everything optimised for speed (Rust's `opt-level = 2`, each crate compiled as one piece since 0.13: the times below were measured before that, with sixteen), as `./x ps2 --release` builds without `--opt`. The workspace's `[profile.release]` |
| `size` | Everything optimised for size (`opt-level = "z"`) |
| `size-one-unit` | As `size`, and each crate compiled as one piece (`codegen-units = 1`), which lets the compiler see more at once: a little smaller again, and a slower build |
| `size-fast-frame` | Optimised for size, except the code a frame spends its time in: the crates that draw and do the maths (`ps2-gs`, `ps2-rt`, `glam`, `bevy_transform`, and `memcpy` and its kin) and the engine's functions marked `#[optimize(speed)]` (drawing, skinning, collision, transforms, animation) stay optimised for speed |
| `size-fast-engine` | As `size-fast-frame`, with the whole engine crate `bevy_ps2` optimised for speed |

Each setting other than `default` is a small cargo file in
[`tools/build-settings/`](../tools/build-settings), which `./x` hands to cargo with
`--config`; the program still goes to `target/ps2/release/<game>.elf`.

Most of a game's code (Bevy's scheduling, setting up plugins) runs once or seldom,
and optimised for size it is about 40 % smaller. The rest runs every frame, and that
part is slower optimised for size: that is the trade. `size-fast-frame` keeps the
second part fast, and a function of your own game that a frame spends much time in can
be kept fast the same way:

```rust
#[optimize(speed)]
fn steer_every_car(/* ... */) { /* ... */ }
```

(The attribute changes nothing in the `default` setting, where everything is optimised
for speed already.)

## What each costs, measured on a console

Pebble Rally (`examples/rally`), a release build: its size as `elf-size` prints it, and
a frame's work (the CPU's time for a frame, `work` of [`FrameStats`](reference.md#framestats))
as the mean over frames 100 to 400 of the same race, measured with the
[frame log](performance.md#measuring-a-whole-run) on a PAL console, all five settings in
one `--opt=all` run. The `default` program ran three times and its frame's work moved by
at most 8 µs between runs.

| Setting | Size | A frame's work | Drawing in 3D | The game's systems | Cutting at the screen's edge |
|---|---|---|---|---|---|
| `default` | 2117 KiB | **6.88 ms** | 4.19 ms | 2.01 ms | 0.97 ms |
| `size` | 1283 KiB (−39 %) | 8.16 ms (+19 %) | 4.56 ms | 2.81 ms | 1.18 ms |
| `size-one-unit` | 1229 KiB (−42 %) | **7.53 ms (+9 %)** | 4.20 ms | 2.53 ms | 1.02 ms |
| `size-fast-frame` | 1292 KiB (−39 %) | 7.60 ms (+10 %) | 4.36 ms | 2.47 ms | 1.12 ms |
| `size-fast-engine` | 1822 KiB (−14 %) | 7.15 ms (+4 %) | 4.19 ms | 2.24 ms | 0.99 ms |

The console's own builds are a few KiB larger than this Mac's (`./x ps2 rally --release
--opt=all` here: 2109, 1278, 1226, 1289 and 1805 KiB). The other two examples, in KiB,
built here:

| Setting | `quads` | `gleamway` |
|---|---|---|
| `default` | 1631 | 3399 |
| `size` | 1043 | |
| `size-one-unit` | 1000 | |
| `size-fast-frame` | 1050 | 1900 |
| `size-fast-engine` | 1389 | |

A larger game, measured the same way on 28 December 2026, after Bevy's generic code was joined
([Program size](inside/program-size.md#8-bevys-generic-code-compiled-once)): FFNano, a
third-person action game, over its recorded run. "Its systems" are the game's and the engine's
together; "cutting" is meshes at the screen's edge.

| Setting | Size | A frame's work | Its systems | Cutting |
|---|---|---|---|---|
| `default` | 2387 KiB | **18.9 ms** | 4.6 ms | 10.3 ms |
| `size-fast-engine` | 2037 KiB (−15 %) | 19.6 ms (+3 %) | 5.1 ms | 10.3 ms |
| `size-fast-frame` | 1734 KiB (−27 %) | 21.7 ms (+15 %) | 6.2 ms | 11.4 ms |
| `size-one-unit` | 1721 KiB (−28 %) | 22.3 ms (+18 %) | 6.3 ms | 11.6 ms |

The size settings save less than they did (the table for `rally` above is from before), and
in a game with much code of its own each frame they cost more.

The time a setting costs depends on the game: a game whose frame goes mostly to drawing
loses less than one that runs much code of its own each frame. Build yours in all of
them and look.

**A surprise:** `size-one-unit` is both the smallest and, of the three small ones, the
fastest; its 3D drawing is as fast as `default`'s. Compiled as one piece, the compiler
sees whole crates at once and keeps the drawing loops together. Before the engine's four
changes on Bevy's side of it (reflection off, the time plugin's work done in place, the
controllers filling in `Gamepad` without Bevy's input plugin, no parent check for
`GlobalTransform`; see the [changelog](../CHANGELOG.md)) the order was the other way
round. Measured then, over frames 100 to 700 (a longer stretch of the race, so not
comparable number for number): `default` 2823 KiB and 7.15 ms; `size` 9.68 ms
(+35 %); `size-one-unit` 9.57 ms (+34 %); `size-fast-frame` 7.76 ms (+9 %);
`size-fast-engine` 7.48 ms (+5 %).

## Which to choose

- **`default`**, unless the program is too large. The fastest frame.
- **`size-one-unit`** when the program is over the 4 MiB budget, or the memory it takes
  is wanted for levels: about 40 % smaller for a frame about 9 % slower in rally. It
  takes longer to build, so use `default` while working and this for the build you ship
  and test.
- **`size-fast-engine`**: between the two. Only 4 % slower, but optimising all of
  `bevy_ps2` for speed also makes all the Bevy code it uses larger (about 530 KiB in
  rally).
- **`size-fast-frame`** and **`size`**: kept to compare with. In rally they are no
  smaller than `size-one-unit` and slower. In a game of your own,
  `#[optimize(speed)]` on its per-frame functions works in `size-fast-frame` and may
  change that; measure.

## Building and testing in each

`./x ps2 <game> --release --opt=<setting>` builds in one setting; `--test`, `--run` and
`--iso` work with it as without it. The setting is said in the last line (`built
target/ps2/release/rally.elf (build setting size)`).

`--opt=all` builds the game in every setting in turn, and keeps each program under its
setting's name beside the usual one:

```text
target/ps2/release/rally.elf                    the default setting, as always
target/ps2/release/rally-default.elf
target/ps2/release/rally-size.elf
target/ps2/release/rally-size-one-unit.elf
target/ps2/release/rally-size-fast-frame.elf
target/ps2/release/rally-size-fast-engine.elf
```

and ends with a table:

```text
rally in every build setting (programs in target/ps2/release/; rally.elf is the default one):
  setting            program                         KiB  vs default
  default            rally-default.elf              2109
  size               rally-size.elf                 1278  -39 %
  size-one-unit      rally-size-one-unit.elf        1226  -42 %
  size-fast-frame    rally-size-fast-frame.elf      1289  -39 %
  size-fast-engine   rally-size-fast-engine.elf     1805  -14 %
```

A program over the 4 MiB budget is marked in the table, the others are still built, and
`./x` fails at the end. With `--test` (`PS2HOSTNAME` set) each program is then run on the console in turn,
one at a time, each started with a line `== rally-size.elf on the console (build setting
size)`; the table gets a column with each verdict, its log is kept beside it
(`rally-size.elf.log`), and `./x` fails if any failed. `--run` and `--iso` take one
setting, not `all`.

To compare frame times as well, add the [frame log](performance.md#measuring-a-whole-run):
`--features=bevy_ps2/frame-log` works with `--opt` as with any build. A `--test` run
ends at the game's `PS2TEST` line, so let the log end before that frame
(`PS2_FRAME_LOG=100..400` for rally, which prints its verdict at frame 450): each run
then prints the log's block and the game's own verdict.

CI builds `hello`, `quads` and `rally` in every setting, and every example in the
default one ([Testing](testing.md#running-tests)).

A game [in its own repository](own-repository.md) takes the same words through its own
`./x` (`./x ps2 --release --opt=all`); its programs go to its own `target/ps2/release/`.

`python3 tools/size-by-crate.py target/ps2/release/rally-default.elf target/ps2/release/rally-size.elf`
says which crates a setting made smaller ([Performance](performance.md#what-a-game-pays-for-what-it-does-not-use)).
