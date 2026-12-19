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
| `default` | Everything optimised for speed (Rust's `opt-level = 2`), as `./x ps2 --release` builds without `--opt`. The workspace's `[profile.release]` |
| `size` | Everything optimised for size (`opt-level = "z"`) |
| `size-one-unit` | As `size`, and each crate compiled as one piece (`codegen-units = 1`), which lets the compiler see more at once: a little smaller again, and a slower build |
| `size-fast-frame` | Optimised for size, except the code a frame spends its time in: the crates that draw and do the maths (`ps2-gs`, `ps2-rt`, `glam`, `bevy_transform`, and `memcpy` and its kin) and the engine's functions marked `#[optimize(speed)]` (drawing, skinning, collision, transforms, animation) stay optimised for speed |
| `size-fast-engine` | As `size-fast-frame`, with the whole engine crate `bevy_ps2` optimised for speed |

Each setting other than `default` is a small cargo file in
[`tools/build-settings/`](../tools/build-settings/), which `./x` hands to cargo with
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
as the mean over frames 100 to 700 of the same race, measured with the
[frame log](performance.md#measuring-a-whole-run) on a PAL console. The same build ran
three times; its frame's work moved by at most 25 µs between runs.

The engine has four changes on Bevy's side of it that make every program smaller
(reflection off, the time plugin's work done in place, the controllers filling in
`Gamepad` without Bevy's input plugin, no parent check for `GlobalTransform`; see the
[changelog](../CHANGELOG.md)). The console timed two settings with them; the other
three were timed before them, and with them are only built so far:

| Setting | Size now | A frame's work now, on a console | Before the four changes, on a console |
|---|---|---|---|
| `default` | 2109 KiB | **6.96 ms** | 2823 KiB, 7.15 ms |
| `size` | 1278 KiB | not measured | 1585 KiB, 9.68 ms (+35 %) |
| `size-one-unit` | 1226 KiB | not measured | 1483 KiB, 9.57 ms (+34 %) |
| `size-fast-frame` | 1289 KiB | **7.60 ms** (+9 %) | 1626 KiB, 7.76 ms (+9 %) |
| `size-fast-engine` | 1805 KiB | not measured | 2192 KiB, 7.48 ms (+5 %) |

"Size now" is from `./x ps2 rally --release --opt=all` on the engine as it is (a
program is the same size on every machine); the console's own builds of the timed two
were 2111 and 1288 KiB. The other two examples measured on the console, in KiB:

| Setting | `quads` now | `quads` before | `gleamway` now | `gleamway` before |
|---|---|---|---|---|
| `default` | 1633 | 2350 | 3400 | 3708 |
| `size` | | 1356 | | 1955 |
| `size-one-unit` | | 1264 | | 1816 |
| `size-fast-frame` | 1049 | 1388 | 1900 | 1998 |

Every program passed its checks in every setting (`rally` drew the same race each time).
What a setting costs in time depends on the game: a game whose frame goes mostly to
drawing loses less in `size-fast-frame` than one that runs much code of its own each
frame, unless that code is marked as above. Build yours in all of them and look.

## Which to choose

- **`default`**, unless the program is too large. The fastest frame.
- **`size-fast-frame`** when the program is over the 4 MiB budget, or the memory it
  takes is wanted for levels: about 40 % smaller for a frame about 9 % slower in rally.
  It is hardly larger than `size` (11 KiB in rally) and far faster. Mark your own
  per-frame functions `#[optimize(speed)]` to win some of the time back.
- **`size-fast-engine`**: between the two. Faster than `size-fast-frame`, but
  optimising all of `bevy_ps2` for speed also makes all the Bevy code it uses larger
  (516 KiB in rally).
- **`size`** and **`size-one-unit`**: the smallest programs, a third slower in rally
  before the four changes. For a game whose frame has time to spare and whose program
  is still too large.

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
(`PS2_FRAME_LOG=100..400` for rally, which prints its verdict at frame 450), or run the
programs one by one with `ps2client execee`.

CI builds `hello`, `quads` and `rally` in every setting, and every example in the
default one ([Testing](testing.md#running-tests)).

A game [in its own repository](own-repository.md) takes the same words through its own
`./x` (`./x ps2 --release --opt=all`); its programs go to its own `target/ps2/release/`.

`python3 tools/size-by-crate.py target/ps2/release/rally-default.elf target/ps2/release/rally-size.elf`
says which crates a setting made smaller ([Performance](performance.md#what-a-game-pays-for-what-it-does-not-use)).
