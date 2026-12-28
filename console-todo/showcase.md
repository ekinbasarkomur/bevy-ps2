# The whole small game (`gleamway`)

Passed on a PAL console on 28 December 2026: 33 of 33 checks. A frame's work:

| Phase | Average | Worst |
|---|---|---|
| Menus | 6.5 ms | 33.5 ms |
| Loading | 13.9 ms | 43.8 ms |
| Text box | 8.1 ms | 24.1 ms |
| Hamlet | 7.4 ms | 9.1 ms |
| Pond | 8.9 ms | 15.6 ms |

Only the hamlet and the pond must fit the 20 ms of a PAL frame. What the slow frames of the
menus and the text box do is not known: does one show? Memory: 1,502 KB of heap in use, 1,584
at the peak.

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
