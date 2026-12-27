# The rules library (`crates/rules`) and `examples/thicket`

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one. The guide is [docs/rules.md](../docs/rules.md).

## Run

```sh
./x ps2 thicket --release --test
```

- Expect 29 checks passed. The example asks for the frame clock at 60 Hz, like
  `hitboxes` (see [hits.md](hits.md) for what to do on a PAL console that will not take
  it): at 50 Hz the frame counts in the checks are different.
- The frames to compare with a PC's run are printed: the beetle hurt on 65 (twice),
  191, 212, 233 and 254 and gone on 273; the gardener on 165, 225, 585 and 931; the
  pods' bursts on 585, 586 and 587; back at the gate on 1022. The script walks to
  places, so a last bit of the console's floats may move a frame after the first walk
  (frame 100 or so). If the checks pass and the frames differ by one, write both down.
- Then by hand (`--run`): walk, □ the hoe, ○ a jar. Die at the deathcap in the west and
  come back at the gate.
- `hitboxes`, `projectiles`, `reactions`, `blast` and `moves` take rules from the same
  library: their own pages say what to expect.

## Measure

The rules were jobs of the engine and are Bevy systems now, in `PostUpdate`. On a PC
the difference does not show. On the console a system costs the executor something
each frame, whether it finds work or not.

- **Idle cost**: `FrameStats::work_micros` of a quiet frame of `thicket` (eight
  plugins), then with the eight plugins taken out of `main` one by one. Expected a few
  microseconds each.
- **64 `Health`s and no hit**: the system looks at each one's safe time.
- **The frame of the pods** (585 to 587): a death, a blast, its hits, and a despawn.
- The program: `./x ps2 thicket --release` printed "program uses THICKET_RAM KiB of RAM".

## Then

- `docs/rules.md`, "What it costs": add the console's times.
- `docs/examples.md` and `README.md`: the `thicket` rows' console column.
