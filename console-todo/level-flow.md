# Level flow (`LevelExit`, `Traveller`, `PlaceAtSpawn`, `LevelPhase`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

## Run

```sh
./x ps2 doors --release --test
```

- Expect 13 checks passed. The walk is a recording on a clock that steps one frame per
  update, so it should be the same walk as on a PC: the checks ran at frame 421 there.
- If "each level went while the fade covered the screen" fails, the fade (real time,
  0.25 s) and the level's unloading are out of step on the console: print
  `fade.covered()` where `LevelUnloaded` is read in `note`.
- Then by hand (`--run`, a controller in port 1 once the recording ends, or F1 off):
  walk through both doors a few times, and back out of a doorway and in again.

## Measure

- How long the phase `Loading` lasts for these two levels from a disc and from
  `host:` (frames between the two `LevelPhaseChanged` messages; each level is one
  4 KB file). Write it into docs/levels.md, step 7, "What it costs".
- The job's cost in a frame in which nothing happens (a counter compared, no overlap
  messages, no `PlaceAtSpawn`): expected well under 10 microseconds. Same place.
