# Reactions (`SoundOnHit`, `BurstOnHit`, `FlashOnHit`, …)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions). Ran on a PAL console, which put out 60 Hz, on 2026-12-27: first 18 of 19, then 19 of 19
(the one-shot sound's entity was gone at frame 14; 5 voices at most). The guide is
[docs/hits.md, section 14](../docs/hits.md#14-reactions-sounds-sparks-and-clean-up-by-component).

## Run

```sh
./x ps2 reactions --release --test
```

- Expect 19 checks passed. The example asks for the frame clock at 60 Hz, like
  `hitboxes` (see [hits.md](hits.md) for what to do on a PAL console that will not
  take it). At 50 Hz the frame counts in the checks are different: a flash of an eighth
  of a second is 7 frames, not 8, and "gone half a second after it died" is 25 frames
  and one, not 30 and one. Note the line of numbers the example prints.
- The check "a sound was heard whenever a reaction said it played one" needs the
  sound driver (`audsrv.irx`). Without it the mixer does not move on, no voice ever
  ends, and after eight sounds the reactions find no voice: `played` stops rising and
  several checks fail. Run `beep` first.
- The check "the one-shot sound removed its entity" allows frames 9 to 16; on the
  console the sound chip takes samples in its own blocks, so the frame may be later.
  Note it.
- Then by hand (`--run`): □ swings the blade, ✕ fires both muzzles. Listen: the front
  dummy's thud must differ a little in pitch from hit to hit; the blade's ring and the
  thud play together; the walker's steps are in time with its feet; the post chimes
  once each time it walks by.

## Measure

Use `FrameStats::work_micros` with and without the feature, or the frame log
(`--features bevy_ps2/frame-log`).

- **The frame of a hit** in `reactions` (thud, ring, 8 sparks, a flash): the work of
  that frame against the one before. Expected well under 0.1 ms on top of the hit
  itself.
- **Idle cost**: the example has the engine's reaction jobs on the list, and beside
  them four systems of `crates/rules` (the push, and the three of a death). A frame
  with no message: each looks at an empty reader, and three of them at their few components.
  Expected a few microseconds together.
- **64 things with `SoundOnHit`, `BurstOnHit` and `FlashOnHit`**, 4 hits in a frame:
  each hit goes through all 64 of each kind (hits × things). Expected under 0.1 ms.
- **Voices**: eight on the sound chip. Three swings a second with a thud and a ring
  each, plus steps: does a sound get cut? If so, give the steps `with_priority(0)` and
  the hits a higher one, and note what was heard.
- **Sparks**: a burst is started by `Emitter::step` with no time; check on the console
  that a burst of 8 shows on the frame after the hit and is not delayed a frame more.

Write the figures into docs/hits.md, "What reactions cost", and into the feature row
of README.md.

## Sizes (Mac, 27 December 2026)

A game without a reaction must not grow. Before the module (the branch with hit areas
and projectiles) and after, release builds:

| | console | web |
|---|---|---|
| `hello` | 210249 → 210249 | 28501 → 28501 |
| `quads` | 1679293 → 1679293 | 1704918 → 1704918 |
| `rally` | 2166725 → 2166725 | 2213303 → 2213303 |

Not a byte: every function of the module is `#[inline]`, and nothing the plugin always
does names a reaction. `examples/reactions` itself, which uses every kind with hit
areas, projectiles, particles, sound and a scene, links at 2781 KiB of RAM for the
console with the `debug` feature it has on by default.
