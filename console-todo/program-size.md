# Console run: program sizes, and what deferring costs (branch `fix/program-size`)

Nothing of this branch has run on a console. It was built and checked on a Mac: on a
PC, in WebAssembly, and linked for the console with the toolchain image (sizes below),
but not run. Delete this file once the runs are done and the docs say what was
seen.

What changed: the plugin no longer registers a system for every feature. A feature's
work is a *job*, put on a list the first time the game uses the feature
([docs/performance.md](../docs/performance.md#what-a-game-pays-for-what-it-does-not-use)).
A game that does not use a feature no longer has its code. `gleamway` starts from
`bevy_ps2::small_app()` instead of `App::new()`.

## 1. Sizes

```sh
for e in hello quads cubes sprites rally scene menu gleamway; do ./x ps2 $e --release; done
```

Each build prints `elf-size: program uses N KiB of RAM (budget 4096 KiB)`. The Mac's
links (the arm64 toolchain image) are in the fourth column; check that the console's
machine and CI say the same.

| Example | v0.10.1 | Before this branch (CI) | On the Mac | Seen |
|---|---|---|---|---|
| `hello` | 206 | 206 | 205 | |
| `quads` | 2316 | 2922 | 2349 | |
| `cubes` | 2315 | 2914 | 2344 | |
| `sprites` | 2319 | 2916 | 2344 | |
| `rally` | 2647 | 3099 | 2825 | |
| `scene` | 2572 | 3055 | 2781 | |
| `menu` | 2666 | 3563 | 3009 | |
| `gleamway` | (new) | 4324, over the budget | 3709 | |

The size guard's figures (`tools/size-guard.txt`) were recorded from these builds, on
a Mac. `python3 tools/size-guard.py ps2` and `web` should pass on Linux as they are;
if CI's builds differ by more than the margin on their first run, record the figures
from CI's numbers (`--record`) and say so in the commit.

## 2. What must not have changed

```sh
./x ps2 quads --release --test      # 0x3d83e41d
./x ps2 sprites --release --test    # 0x8ed348e4
./x ps2 pictures --release --test   # 0xdd665415
./x ps2 cubes --release --test      # 0x97fc3c44
./x ps2 triangle --release --test   # 0x22115fbb
./x ps2 rally --release --test      # 7 checks
./x ps2 scene --release --test      # 18 checks
./x ps2 dusk --release --test       # 23 checks: sky, coloured lights, blob shadows through jobs
./x ps2 gleamway --release --test   # the one game on small_app()
./x ps2 gamepad --release --test    # rumble was rewritten: feel both motors, and that they stop
```

## 3. Frame times

Deferring is not free. These tests were added, each once a frame unless it says
otherwise:

| Where | Test |
|---|---|
| `jobs::run_early` (`PreUpdate`) | has `Levels` asked for its job; has `Actions`; is the early list empty |
| `jobs::run` (`PostUpdate`, before transforms) | has `Scenes` asked for its sweep; is the list empty |
| `jobs::run_late` (`PostUpdate`, after transforms) | is the list empty |
| `render::draw` | are fog or moving textures on (once); is the list of styled texts empty (once per `Text`); is the list of bent skins empty (once per mesh, where a query lookup per mesh was before); loops over the lists of tile maps, shadows and lamps, empty in a game without them |
| `input::rumble` | now takes the whole world: three resource lookups a frame instead of Bevy's prepared parameters |

Calls through a pointer where there was a direct call: each job (once a frame per
feature in use); the function that draws a sky, a sky picture, a tile map, a styled
text, the billboards, the particles (once per thing drawn); `lights_for`, once per lit
mesh and only while a `PointLight` exists; `draw_fan`, once per fitted shadow. Nothing
was added per triangle or per vertex: `Polygon::cut`, `triangle_3d_shaded` and the
vector-unit path are untouched, and keep their inlining attributes.

Measure:

- **The empty frame.** `./x ps2 ecs-bench --release --test`: an empty
  `App::update()` was 297 µs. (`ecs-bench` has no `Ps2Plugin`, so it should not move
  at all; it is the baseline.) Then the plugin's own empty frame: `quads` with its
  quads commented out, or `FrameStats::profile` in `hello`-sized game: `update_micros`
  and `collect_micros` before and after this branch. The three job runners replace
  some twenty systems that each did nothing, so the expectation is *faster*, not
  slower; only the console can say.
- **`rally`.** `./x ps2 rally --release --test`: 6.45 to 6.60 ms before. It uses the
  early list (actions), the update list (animation, `Rotate`) and the late list
  (overlaps, sound in space, shadows, moving textures).
- **`dusk`** (4.5 ms): its lamps, shadows and sky now reach the renderer through lists
  filled in `PostUpdate`.

Note for reading `FrameStats::profile`: gathering shadows, lamps and fog moved out of
the drawing system (`collect_micros`) into the late jobs, which run in `PostUpdate`.

## 4. Behaviour to look at

- The lists the renderer draws from (tile maps, styled texts, shadows, lamps, fog,
  sky, ambient and sun colours, moving textures) are filled in `PostUpdate`, after
  transforms. A game system in `Last` that changes one of these is seen one frame
  later than before. No example does that.
- Sound in space (`SoundEmitter`) is placed in `PostUpdate` now, before drawing; it
  was in `Last`, between drawing and playing. Listen to `echoes`.
- `Skin`: the bent triangles are shared with the renderer instead of looked up; watch
  `puppet` and `scene`'s flag.
