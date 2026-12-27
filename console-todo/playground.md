# A game set up in Blender alone (`examples/playground`, the `Collider` property)

Built and checked on a PC and the web; linked for the console (2,941 KiB of memory, no
forbidden instructions); never run on one.

## Run

```sh
./x ps2 playground --release --test
```

- Expect 23 checks passed. The example asks for 60 Hz and the frame clock, and the
  scripts count frames (see [hits.md](hits.md) for a PAL console that will not take it).
- The check of the thud, the swish, the groan and the chime needs the sound driver
  (`audsrv.irx`): run `beep` first.
- Then by hand (`--run`), with a controller in port 1: walk with the left stick, run with
  Circle, jump with Cross, set off the ram with Square. The text at the top changes to the
  object that is nearest.
- `./x ps2 reactions --release --test` once more (19 checks): the job behind
  `SoundOnEvent` and `BurstOnEvent` now looks through the figure an object is part of.

## Measure

- The `memory:` line it prints (PC: 1,285 KB of heap at its peak).
- The frame's work at the machine, where most happens at once.

## Write into the docs

- The console status in `docs/blender/playground.md`, in the sections of the properties it
  is the first to use (their "Limits and messages" say "not run on one yet") and in the
  README's feature row.
