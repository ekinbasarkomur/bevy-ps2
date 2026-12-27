# Level flow (`LevelExit`, `Traveller`, `PlaceAtSpawn`, `LevelPhase`)

`doors` ran on a PAL console on 27 December 2026: 16 of 16 checks, no frame with the
game's state out of step with the phase.

## By hand (`doors`, after its script of about eight seconds)

- Walk through both doors a few times, and back out of a doorway and in again. The screen
  is covered before the level changes, and you stand on the right side of the door.

## Measure

- How long the phase `Loading` lasts for these two levels, from a disc and over the network
  (frames between the two `LevelPhaseChanged` messages; each level is one 4 KB file). For
  docs/levels.md, step 7, "What it costs".
- The job's cost in a quiet frame: expected well under 10 microseconds. Same place.
