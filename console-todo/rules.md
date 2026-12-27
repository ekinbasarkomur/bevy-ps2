# The rules library (`crates/rules`) and `examples/thicket`

`thicket` has **never run on a console** (built, checked on a PC and the web, linked). The
guide is [docs/rules.md](../docs/rules.md). `hitboxes`, `projectiles`, `reactions`, `blast`
and `moves` passed there before their rules moved to this library; none has run since, so
they are to run again.

## Run

```sh
./x ps2 thicket --release --test   # 29 checks, 60 Hz
```

- The frames a PC prints: the beetle hurt on 65 (twice), 191, 212, 233 and 254 and gone on
  273; the gardener on 165, 225, 585 and 931; the pods' bursts on 585, 586 and 587; back at
  the gate on 1022. If the checks pass and the frames differ by one, write both down.

## By hand (`thicket`, after its script of about eighteen seconds)

- Walk, □ the hoe, ○ a jar. Die at the deathcap in the west and come back at the gate.

## Measure

- **Idle cost**: `FrameStats::work_micros` of a quiet frame of `thicket` (eight plugins),
  then with the plugins taken out of `main` one by one. Expected a few microseconds each.
- **64 `Health`s and no hit**: the system looks at each one's safe time.
- **The frame of the pods** (585 to 587): a death, a blast, its hits, and a despawn.

Write the times into docs/rules.md, "What it costs".
