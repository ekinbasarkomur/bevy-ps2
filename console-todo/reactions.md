# Reactions (`SoundOnHit`, `BurstOnHit`, `FlashOnHit`, …)

`reactions` ran on a PAL console, which put out 60 Hz, on 27 December 2026: first 18 of 19,
then, with the sound at 60 Hz fixed, 19 of 19 (5 voices at most). Health, the push and the
reactions to a death have moved to `crates/rules` since: **not run again**, and **nobody
has listened to it**. The guide is
[docs/hits.md, section 14](../docs/hits.md#14-reactions-sounds-sparks-and-clean-up-by-component).

## By hand (`reactions`, after its script of about five seconds)

□ swings the blade, ✕ fires both muzzles. This is the program to hear sound at 60 Hz with.

- There is sound at all, without crackle.
- The front dummy's thud differs a little in pitch from hit to hit; the blade's ring and
  the thud play together.
- The walker's steps are in time with its feet; the post chimes once each time it walks by.
- Swing three times a second: does a sound get cut? There are eight voices. If so, give the
  steps `with_priority(0)` and the hits a higher one, and note what was heard.
- The sparks of a hit show on the frame after it, not later.

If the TV does not take 60 Hz, see [hits.md](hits.md). At 50 Hz the frame counts of the
checks are different (a flash of an eighth of a second is 7 frames, not 8).

## Measure

- **The frame of a hit** (thud, ring, 8 sparks, a flash) against the one before. Expected
  well under 0.1 ms on top of the hit itself.
- **Idle cost** of the reaction jobs and of the four systems of `crates/rules`: expected a
  few microseconds together.
- **64 things with `SoundOnHit`, `BurstOnHit` and `FlashOnHit`**, 4 hits in a frame (each
  hit goes through all 64 of each kind). Expected under 0.1 ms.

Write the figures into docs/hits.md, "What reactions cost".
