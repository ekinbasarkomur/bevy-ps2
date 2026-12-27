# Sound: groups, fades, crossfade, two speakers

All of it passes its checks on a PAL console (27 December 2026): `echoes` 18 of 18
(2.2 ms of work with music and a panned voice), `beep` 2, `music` 6 (3.8 ms), `jukebox` 11
(4.1 ms), `reactions` 19 of 19 at 60 Hz. The checks read the mix, not the speakers.
**Nobody has listened to any of it.**

Two faults were found and fixed in that run, and matter to every game: the first frames
ended without waiting for the TV, so some mixed nothing; and at 60 Hz the sound driver was
never started, so every 60 Hz game was silent.

## Listen

- **60 Hz: `reactions`** ([reactions.md](reactions.md)). Sound at all, no crackle.
- `beep`: three seconds of a clean 1000 Hz tone, then notes on the buttons.
- `music`, `jukebox`: no clicks, no gaps, the tune at its right speed.
- `echoes` goes through all of it by itself, then the controller is live:

| When (frame, PAL) | Listen for |
|---|---|
| 2 to 70 | A tune fades in, drops to half for a moment, comes back |
| 70 to 90 | It changes into a lower, quieter tune without a gap or a click |
| 112 | The music fades out |
| 132 to 195 | A hum fades in, cuts out for a few frames (effects at zero), returns, fades out with no click at the end |
| **210** | **The first stereo frame.** A buzz starts in the **right** speaker only, and the driver is switched from one channel to two (`Output::queue_stereo` in `crates/ps2-audio/src/output.rs`). A short blip is expected, once. Wrong: double or half speed from here on, sound in one speaker for good, a crash, silence |
| 210 to 290 | The buzz moves right, middle, **left**, middle, right. Left and right must not be swapped (the square on the TV shows where it is) |
| 312 | One short ping, left speaker only |
| after 330 | A tune plays and the buzz circles for good. D-pad up/down picks a control, left/right changes it; ✕ crossfades to the other tune; □ is the hum |

If the driver refuses two channels, everything plays in the middle. To see which happened,
print `self.faster` and `self.channels` after the `if !self.asked_for_stereo` block. If the
switch is ugly, the driver can be opened with two channels from the start (put `(rate, 2)`
first in `Output::open`), at twice the bytes a frame for every game: measure that price
with `beep`.

## Measure

- The work of a frame during the crossfade (frames 70 to 90, two files read): a
  `println!` of `stats.work_micros` at frame 80 in `checks` of `examples/echoes`.
  docs/audio.md, "Crossfading music", only estimates it.
- Mixing, mono against stereo: 8 looped voices, then `set_pan(voice, 60)` on all 8. For
  docs/audio.md, "One speaker or two".
- **For the decision on compressed sounds (ADPCM)**: from the same run, microseconds a
  frame per voice. Write the result into docs/ROADMAP.md, "Compressed sounds".

## Not checked anywhere, not a console matter

- Two channels in a real browser: `./x web echoes --release --run`, press a key, listen
  for the buzz going round.
- The PC window with a one-channel sound device (the mean of both sides is taken).
