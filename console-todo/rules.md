# The rules library (`crates/rules`) and `examples/thicket`

`thicket` passed on a PAL console on 28 December 2026 at 60 Hz: 29 of 29 checks. `hitboxes`,
`projectiles`, `reactions`, `blast` and `moves` passed again with their rules in this library.
The guide is [docs/rules.md](../docs/rules.md).

## By hand (`thicket`, after its script of about eighteen seconds)

- Walk, □ the hoe, ○ a jar. Die at the deathcap in the west and come back at the gate.

## Measure

- **Idle cost**: `FrameStats::work_micros` of a quiet frame of `thicket` (eight plugins),
  then with the plugins taken out of `main` one by one. Expected a few microseconds each.
- **64 `Health`s and no hit**: the system looks at each one's safe time.
- **The frame of the pods** (585 to 587): a death, a blast, its hits, and a despawn.

Write the times into docs/rules.md, "What it costs".
