# Console checklist: the whole small game (branch `feat/showcase`)

Temporary: delete this file after the console run. Nothing below has been run on a
console; `gleamway` passes its 33 checks on PC (debug, release) and web, and compiles
for the console.

## Run

**Unplug the controller from port 1 first.** The game plays itself only when it finds
no controller within a second of the title screen; with one plugged in it waits for a
player and prints `a controller is plugged in: the game is yours`, and no checks run.

```sh
./x ps2 gleamway --release --test   # expect 33 passed, 0 failed; about 30 seconds
./x ps2 rally  --release --test     # expect 7 passed (nothing it uses was changed)
./x ps2 quads  --release --test     # crc 0x3d83e41d
./x ps2 cubes  --release --test     # crc 0x97fc3c44
```

No engine crate was changed on this branch, so the last three are only a guard.

## Write down

- The five `frame work, <phase>: N frames, A us on average, W us at worst` lines
  (menus, loading, text box, hamlet, pond) and the line
  `worst frame of play against 20000 us: ...`. On a console the last check,
  "frames of play were timed (on a console: and the worst fits a PAL frame)", fails if
  a frame of the hamlet or the pond took 20 ms or more of work: this is the first time
  that budget is checked at all. On a PC the model of the graphics chip is what is
  timed, so the numbers there say nothing.
- `memory: ... KB of heap in use, ... KB at its peak; ... KB of video memory free`.
  On PC: 2206 in use, 3555 at the peak, 870 KB of video memory free in the pond.
- `arrivals (level, video KB free, meshes, scenes)` and `titles`: the second and third
  arrival must be equal, and so must the second and third title (the checks say so).
  PC: `(0, 863, 23, 5) (1, 870, 28, 3) (1, 870, 28, 3)`.
- `loading frames 12 7 7` on PC: on the console the same counts, but how long was the
  bar on screen over `host:`?
- `sound: ...`: the levels of the hum by quarter of its range must fall from the first
  to the fourth and the fifth be 0 (a check). The mixer is the same code, so the
  numbers should be the PC's: `20357 16527 10985 5442 0`.
- Program size (`target/ps2/release/gleamway.elf`).

The script moves the game by exactly 20 ms a frame (`TimeUpdateStrategy::ManualDuration`)
while it runs, so it should reach the same places as on a PC even if frames are
dropped. If a check about places fails (glints counted, the gate walked through, the
pond's stones), say which: it would mean something moves by real time after all.

## Look at on the TV

`./x ps2 gleamway --release --run`, with a controller plugged in:

- Title: `GLEAMWAY`, NEW GAME / OPTIONS (and CONTINUE once there is a save), music.
- OPTIONS: three sliders. Each press plays a note in that slider's group; with MUSIC
  at nothing the tune is silent but the notes are heard.
- NEW GAME: fade to black, `LOADING` with a bar **in front of the black**, fade in, a
  text box of two pages on a bordered panel.
- The hamlet: the HUD's panel, count and bar top left, the place's name top right, all
  well inside the picture on a tube TV. Walk (left stick), jump (✕), swing the camera
  (right stick, L1, R1). With its back to the hut or a lawn wall the camera comes
  forward instead of looking through it.
- Five glints that turn; each pops and shrinks when touched, with a `+1` that
  drifts up from it. At the fourth the view glides to the gate, shakes, the gate sinks
  into the ground, and the view glides back. Before that the gate stops the character;
  afterwards it does not.
- The grey stone east of the gate hums: louder when nearer, silent from the far side
  of the lawn, and more to the left or right as the camera turns.
- The plate behind the gate: `SAVING - DO NOT REMOVE THE MEMORY CARD` at the bottom for about a second (also during
  the fade and the loading screen), the tune crossfades to the pond's.
- START: the game stands still (the glints stop turning), the menu still moves.
- The pond: stepping stones to an isle; the beacon hums; touching it ends the game.
- CONTINUE on the title leads straight to the pond with `GLINTS 5/5`.
- Switch the console off and on: the option sliders are where they were left.

The disc: `./x ps2 gleamway --release --iso` (ID `SLUS_990.30`); try that the save and
the settings are written to the memory card from the disc build.

## To add when the features are merged

Hooks are marked in `examples/gleamway/src/world.rs`:

- `PARTICLES (not merged yet)` in `pick_up`: a burst of sparks where a glint is taken.
- `PARTICLES (not merged yet)` in `gate`: dust along the gate's foot while it sinks.
- `FOG (not merged yet)` in `furnish`: fog over the pond, switched off again on the
  title.
- Blend modes (an additive glow on the glints and the beacon), billboards (the `+1`
  as a billboard in the world rather than a text on the screen), debug drawing (the
  trigger volumes) and display options (in OPTIONS) have no hook; they are ideas.

## Could not be checked here

- Anything on a console: the frame budget, the memory card (settings, the slot, the
  autosave's pause while it writes), music from a file across a level load.
- No Blender file was made: the triggers are colliders made in code. From Blender come
  only what the reused levels of `scene` and `hopper` had (spawn points, the `Goal`
  marker, objects with a `Pickup` property, level collision).
- Whether a PC with a real USB controller, or a browser, reports the controller within
  the first second (the PC's window and the web page always present one for the
  keyboard, which is what was tried: the window build said "the game is yours").
