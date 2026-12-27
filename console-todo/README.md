# Console runs still owed (branch `develop`)

Everything on the branch `develop` (called `integration` while it was put together;
the other pages here still use that name) was built and checked on a Mac without Docker
and without a console: on a PC, in WebAssembly, and compiled (not linked) for the
console. Nothing in it has run on a PlayStation 2. This folder is the list of what to
run there. **Delete the whole folder** once the runs are done and the docs say what was
seen (the roadmap and a few pages name files in it: `git grep console-todo` finds them).

Each file is one feature's session: the commands, what to look at, and what to write
into the docs afterwards. This page is the order to take them in and the things that
belong to no single feature.

## 0. Before anything else

```sh
git fetch && git checkout develop
tools/matrix ps2                    # builds every example; size and instruction checks
tools/matrix pc --release           # the same column as the Mac's, on Linux
tools/matrix web --release
```

- `tools/matrix ps2` is the first link of all of this: the Mac could compile for the
  console but not link, and could not assemble the vector unit's programs.
- The toolchain image is now named by digest in `docker/Dockerfile`
  (`ps2dev/ps2dev@sha256:252bd306…`). It was never pulled on the Mac: check that the
  digest exists and is the image in use ([loose-ends.md](loose-ends.md)).
- `./x ps2 <example> --release --report` prints the new build report; it was only
  exercised for PC builds.

## 1. What must not have changed

Run these first: they were verified on a console before this work and must be the same.

| Run | Expect |
|---|---|
| `./x ps2 quads --release --test` | 0x3d83e41d |
| `./x ps2 sprites --release --test` | 0x8ed348e4 |
| `./x ps2 pictures --release --test` | 0xdd665415 |
| `./x ps2 cubes --release --test` | 0x97fc3c44 |
| `./x ps2 triangle --release --test` | 0x22115fbb |
| `./x ps2 rally --release --test` | 7 checks; frame time against 6.45 and 6.60 ms |
| `./x ps2 scene --release --test` | 18 checks |
| `./x ps2 vu1test --release --test` | 18 checks |
| `./x ps2 menu --release --test`, `saves`, `gamepad`, `jukebox` | as before |

Behaviour on paths that were console-verified did change in four places; look at these
closely: input ([input2.md](input2.md)), saves, which now call `mcGetInfo` and link
`-lmc` ([saves2.md](saves2.md)), collision ([collision.md](collision.md)) and cameras
([camera.md](camera.md)). `menu` was moved onto the UI kit ([ui.md](ui.md)).

## 2. Pebble Rally's frame time

[determinism.md](determinism.md) has the session. The 2.5 % slowdown (6.45 to 6.60 ms)
was traced on the Mac to two functions no longer being inlined once blob shadows became
their second caller; the fix is on this branch. Only a console can say whether it
worked. Since then the mesh loop gained one argument and one branch for point lights
and one for particles: time `rally` again after those, too.

## 3. Sizes

[program-size.md](program-size.md) has the session: every Bevy game had grown by
600 KiB and `gleamway` was over the budget; the plugin now registers only what every
game needs. Its frame times (the empty frame, `rally`) are to be measured there too.
The table below is the growth as it was first seen, feature by feature.

A game that uses none of the new features should not have grown. On the web it did, a
little; measure the console's ELF sizes against v0.10.1 for `quads`, `cubes` and
`rally`:

| Feature | Growth seen on the web, in a game that does not use it |
|---|---|
| Tweens (`bevy_curve`) | about 22 KB |
| UI | about 6 KB |
| Scene extras | 5 to 7.5 KB |
| Particles | about 12.6 KB in `quads` (1.4 KB of it the drawing system itself) |

## 4. A game outside the checkout, and the window

- `./x new ~/somewhere/mygame`, then in it `./x ps2 . --release --test` and
  `./x ps2 . --release --iso`: the console branch of `x` for a game outside the
  repository was written without being run.
- `./x pc rally --run` opens a window on Linux too (X11 and Wayland were not tried).

## 5. The features, one session each

Chip arithmetic first, because other features rest on it:

| File | What |
|---|---|
| [blend-modes.md](blend-modes.md) | Additive and subtractive blending: measure the chip, compare with the software model. Compare with the older local branch `wip/blend-modes` before deleting that |
| [fog.md](fog.md) | Fog and moving textures: assemble the two new vector-unit programs, compare with their references, measure the chip's fog |
| [bilinear.md](bilinear.md) | Bilinear sampling: run `bilin`, fit with `tools/fit-bilinear.py`; offered to games only if the fit converges |
| [particles.md](particles.md) | Emitters: timings, depth against vector-unit meshes |
| [sky-shadows-lights.md](sky-shadows-lights.md) | Sky picture, fitted shadows, point lights: timings and the look on a TV |
| [scene-extras.md](scene-extras.md) | Billboards (depth against vector-unit meshes), level of detail, mixed animations, events, attachments, many copies |

Then the rest, in any order:

| File | What |
|---|---|
| [collision.md](collision.md) | Shapes, triggers, sweeps |
| [blast.md](blast.md) | Blasts (damage over an area) and kinds of damage: the example's 26 checks, the cost of an application |
| [rules.md](rules.md) | The rules library (health, death, teams, resistance) and `thicket`: 29 checks, what a system costs beside a job |
| [city.md](city.md) | The three distances in a city: frame time by draw distance and piece size, with and without fog, the cost of the distance test, level-of-detail distances, a tile arriving |
| [camera.md](camera.md) | Camera rigs |
| [2d.md](2d.md) | Tile maps, sprite sheets, the 2D camera |
| [ui.md](ui.md) | The UI kit, and `menu` on it |
| [tween.md](tween.md) | Tweens, timers, random numbers |
| [levels.md](levels.md) | Unloading and switching levels, memory counted each time round |
| [input2.md](input2.md) | Actions, several pads, rumble |
| [audio2.md](audio2.md) | Sound in space, groups, streams |
| [saves2.md](saves2.md) | Slots, memory card states |
| [debug.md](debug.md) | Debug drawing and the overlay |
| [display.md](display.md) | PAL or NTSC by choice, the frame clock, 16:9 |
| [vram.md](vram.md) | More video memory on PC and web only: the console must be unchanged |
| [showcase.md](showcase.md) | Gleamway, the whole small game: its frame budget was only ever checked here. Needs no controller in port 1 for its self-play |
| [motor.md](motor.md) | Characters moved by `MoveIntent`: the checks, the job's cost for a crowd; the moves beside it (`MoveOverride`, `MovePush`, `Momentum`) |
| [action-state.md](action-state.md) | Input as a component (`PlayerInput`, `ActionState`, `MoveFromAction`): the checks, two real controllers, the cost of filling the states |
| [sight.md](sight.md) | `LineOfSight`, `GroundProbe`, `SpringFollow`, `Follow2d`: the checks, the cost of forty viewers |
| [tile-body.md](tile-body.md) | Bodies on a tile map (`TileBody`, `Move2d`): the checks, the job's cost for a crowd |
| [examples-ecs.md](examples-ecs.md) | Older examples moved to states, actions, `MoveIntent` and properties as components (`bricks` and `hopper` had passed here before), and the new `examples/bot` |
| [lifecycle.md](lifecycle.md) | The order a game's code runs in: the 35 checks of `examples/lifecycle`, at 50 and at 60 Hz |
| [engine-round.md](engine-round.md) | The round of engine fixes: ordering by name, messages under a pause, what is off the screen, the first-frame jump, removed layers |
| [draw-distance.md](draw-distance.md) | The draw distance and the ground in pieces: the checks, the job's cost against what it saves, which piece size |
| [animation-layers.md](animation-layers.md) | Animation layers on bone masks: the checks, the cost against no layers |
| [hits.md](hits.md) | Hit areas, health, projectiles and shots as components: the two examples' checks, the cost of a swept hit area and of projectiles |
| [playground.md](playground.md) | A game set up in Blender alone, and the `Collider` property: 23 checks |
| [reactions.md](reactions.md) | Reactions as components (sounds, bursts, flash, push, clean-up): the example's checks, voices on the sound chip, the cost of each job |
| [anim-states.md](anim-states.md) | Animation from a state machine (`AnimateByState`, `SpriteAnimByState`): the checks, the lengths of the fades |
| [loose-ends.md](loose-ends.md) | The web page, the build report, the Docker digest |

## 6. Only a console can answer

- **`models` and `dusk` differ between PC and console.** Not looked at on the Mac:
  it needs the console's pictures. The last bit of a texture gradient and depth across
  a triangle are still unmeasured.
- **Draw order of solid meshes.** Solid meshes now keep the order they come in and only
  see-through ones are sorted, by a partition that moves (solid × see-through) elements
  in the worst case. With hundreds of both in view that is a memmove per frame: time a
  scene like that.
- **`levels`' checksum** depends on the order meshes come out of Bevy's query, because
  two solid surfaces in it share a depth. Its 20 checks pass; the printed checksum moved
  twice while branches were merged and is 0x3401fd7b now. Do not pin it.
- **The physics trial** was run on a console already ([docs/physics-trial.md](../docs/physics-trial.md));
  nothing is owed there.
