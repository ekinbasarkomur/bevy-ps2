# The whole small game (`gleamway`)

Ran on a PAL console on 27 December 2026: **32 of 33 checks**. The one that failed is "the
worst frame of play fits a PAL frame" (20 ms):

| Phase | Average work | Worst |
|---|---|---|
| Menus | 9.9 ms | 700 ms (a settings write to the card) |
| Loading | 13.7 ms | 39.7 ms |
| Text box | 8.3 ms | 25.7 ms |
| Hamlet | 7.4 ms | **24.0 ms** |
| Pond | 13.1 ms | 2,103 ms (the first autosave) |

The autosave and the settings are written in the background now, which has **not run on a
console**. The hamlet's 24.0 ms is not explained by a write that is known, so the check may
still fail: then find that frame. Memory: 1,500 KB of heap in use, 2,858 at the peak.
Everything else was as on a PC (arrivals, titles, loading frames `12 7 7`, hum
`20357 16527 10985 5442 0`).

## Run

```sh
./x ps2 gleamway --release --test   # 33 checks, about 30 seconds
```

`--test` makes the game play by itself, with or without a controller. Write down the five
`frame work` lines.

## By hand (a controller in port 1 from the start: the game is yours)

- Title: `GLEAMWAY`, NEW GAME / OPTIONS (and CONTINUE once there is a save), music.
- OPTIONS: three sliders. Each press plays a note in that slider's group; with MUSIC at
  nothing the tune is silent but the notes are heard.
- NEW GAME: fade to black, `LOADING` with a bar **in front of the black**, fade in, a text
  box of two pages on a bordered panel.
- The hamlet: the HUD's panel, count and bar top left, the place's name top right, all well
  inside the picture on a tube TV. With its back to the hut or a lawn wall the camera comes
  forward instead of looking through it.
- Five glints that turn; each pops and shrinks when touched, with a `+1` that drifts up. At
  the fourth the view glides to the gate, shakes, the gate sinks, and the view glides back.
  Before that the gate stops the character; afterwards it does not.
- The grey stone east of the gate hums: louder when nearer, silent from the far side of the
  lawn, and more to the left or right as the camera turns.
- The plate behind the gate: `SAVING - DO NOT REMOVE THE MEMORY CARD` at the bottom for
  about a second (also during the fade and the loading screen), the tune crossfades to the
  pond's. **No stop of the picture or the music while it saves.**
- START: the game stands still (the glints stop turning), the menu still moves.
- The pond: stepping stones to an isle; the beacon hums; touching it ends the game.
- CONTINUE on the title leads straight to the pond with `GLINTS 5/5`.
- Switch the console off and on **when no notice is up**: the option sliders are where they
  were left.

## From a disc image

`./x ps2 gleamway --release --iso` (ID `SLUS_990.30`): starts, plays, its music does not
stutter, and the save and the settings are written to the memory card.

## Not a console matter

- Ideas marked in `examples/gleamway/src/world.rs`: sparks where a glint is taken and dust
  along the gate's foot (`PARTICLES`), fog over the pond (`FOG`); also an additive glow,
  the `+1` as a billboard, debug drawing, display options in OPTIONS.
- No Blender file was made: the triggers are colliders made in code.
- Whether a PC with a real USB controller, or a browser, reports the controller within the
  first second.
