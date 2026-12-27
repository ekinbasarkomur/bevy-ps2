# How a game runs (`examples/lifecycle`, docs/lifecycle)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions, 2304 KiB of RAM); never run on one. No engine code belongs to it: the
example only writes down the order in which Bevy's schedules, its own systems and the
engine's work run, and the chapter `docs/lifecycle/` is written from what it wrote.

## Run

```sh
./x ps2 lifecycle --release --test
```

- Expect 35 checks passed. A recording presses the buttons for the first 80 frames,
  on a clock that steps one TV frame per update (`Clock::Frame`), so the frames the
  checks name are the same as on a PC.
- The checks hold at 50 and at 60 Hz on a PC (`PS2_REGION=ntsc`). On an NTSC console
  the lines "one frame of Time is ..." and "the half-second timer rang in frames ..."
  must read 16.666666 ms and [52]; on PAL, 20 ms and [46].
- The line "left ran before right N times, after it M times" is the one thing that
  may differ: two systems with no order between them. Note the two numbers. On a PC
  they were 19 and 1.
- If a check of the first frame fails ("Startup found no Gamepad; the first Update
  found the one the engine made in First"), the controller came up later than on a
  PC: note in which frame the first `Gamepad` appeared. The recording starts at frame
  4, so the later checks may then fail with it.
- Then by hand (`--run`, a controller in port 1 once the recording has ended): START
  begins, ✕ catches a star, START pauses and resumes, three stars end the game, START
  goes back to the title. The two lists on screen must change as on a PC: the left one
  only in a frame in which a state changed.

## Measure

- Nothing of the engine's. The program's size beside `menu.elf` (both use
  `bevy_state`) is worth one line in docs/lifecycle/states.md, where the 2304 KiB is
  quoted.

## Write into the docs

- docs/lifecycle/README.md: replace "Not run on a console yet" with what was seen, and
  the two numbers of `left` and `right`.
- docs/examples/README.md and README.md: the `lifecycle` rows' console column.
- CHANGELOG.md: the entry's last sentence.
