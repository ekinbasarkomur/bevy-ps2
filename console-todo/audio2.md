# Console checklist: `feat/audio2` (volume groups, fades, crossfade, sounds in the world, stereo)

Temporary: delete once it has been listened to. `echoes` ran on a PAL console on
2026-12-27: first 17 of 18, then 18 of 18; its `work` at frame 330 (music and a panned voice, stereo)
was 2.2 ms. Found and fixed: the first frames ended without waiting for the TV, so some
mixed nothing, and at 60 Hz the sound driver was never started at all (every NTSC game
was silent on a console). Not one of them has been listened to: **listen at 60 Hz as
well** (`reactions` is an NTSC example). No new PS2SDK symbol
is used: the stereo path calls `audsrv_set_format` again, which was already linked.

## 1. Nothing changed for a game that pans nothing

```
./x ps2 beep --release --test      # 2 passed; then listen: the 1000 Hz tone, clean
./x ps2 music --release --test     # 6 passed; note `work ... us` (was 3.9 ms)
./x ps2 jukebox --release --test   # 11 passed; note `work ... us`
./x ps2 rally --release --test     # 7 passed; note `work ... us` (was 6.60 ms)
```

The mixer's loop for these is the old one (a unit test compares its samples with the
old mixer's). Per frame there is new work outside the loop: a look at the eight voices
(`Mixer::stereo`), the volume controls folded into each voice, and the emitter system's
empty query. Compare the four `work` figures and the program sizes
(`tools/elf-size.py`) with the last release: they should not have moved by more than
a few microseconds and a few KB.

## 2. The new example

```
./x ps2 echoes --release --test    # 18 passed, 0 failed
```

It prints three lines of levels before the checks; on a PC they are:

```
music: rising 1175, day 11999, halved 5975, crossing 9704, night 5999 at Some(0.6) s, after 0
hum: rising 6422, full 16124, muted 0, fading 13971, after 0
circling (left, right): to the right (0, 10239), above right (2983, 10239), ahead (10239, 10239), to the left (10239, 0); ping (12799, 0); work ... us
```

The checks read the mix, not the driver, so they pass even if the console plays the
stereo frames wrongly. That has to be heard:

| When (frame, PAL) | Listen for |
|---|---|
| 2 to 70 | A tune fades in, drops to half for a moment, comes back |
| 70 to 90 | It changes into a lower, quieter tune without a gap or a click |
| 112 | The music fades out |
| 132 to 195 | A hum fades in, cuts out for a few frames (effects at zero), returns, fades out with no click at the end |
| **210** | **The first stereo frame.** A buzz starts in the **right** speaker only, and here the driver is switched from one channel to two (`Output::queue_stereo` in `crates/ps2-audio/src/output.rs`). A short blip is expected, once. Wrong would be: sound at double or half speed from here on, sound in one speaker for good, a crash, or silence |
| 210 to 290 | The buzz moves right, middle, **left**, middle, right: once round. Left and right must not be swapped (the square on the TV shows where it is) |
| 312 | One short ping, left speaker only |
| after 330 | A tune plays and the buzz circles for good. D-pad up/down picks a control, left/right changes it; X crossfades to the other tune; square is the hum |

If the driver refuses two channels the code falls back to the mean of both sides on one
channel (everything still plays, in the middle). To see which happened, print
`self.faster` and `self.channels` after the `if !self.asked_for_stereo` block.

If the switch is ugly, the alternative is to open the driver with two channels from the
start (put `(rate, 2)` first in `Output::open`), at the price of twice the bytes per
frame for every game. Measure that price: `beep`'s `work` with the order swapped.

## 3. To measure

- `echoes` prints `work ... us` at frame 330 (music + a panned voice, stereo). Also wanted:
  the work of a frame during the crossfade (frames 70 to 90: two files read over
  `host:`), which the docs only estimate as "about twice the reading of `music`"
  (docs/audio.md, "Crossfading music"). A `println!` of `stats.work_micros` at frame 80
  in `examples/echoes/src/lib.rs` `checks` gives it. Then correct the doc.
- Mixing cost, mono against stereo: in `examples/stress` or a copy of `beep`, play 8
  looped voices and note `work`; then `set_pan(voice, 60)` on all 8 and note it again.
  docs/audio.md ("One speaker or two") gives operation counts but no times: put the
  two numbers there.
- **For the decision on compressed sounds (ADPCM)**: with the 8-voice numbers above,
  how many microseconds a frame does the software mixer take per voice? That and a real
  game's sound memory (the examples hold 4 to 260 KB, see docs/audio.md "What sounds
  weigh") decide between the chip's own ADPCM voices, a software decoder, or neither.
  Write the result into docs/ROADMAP.md (0.11.0, "Compressed sounds").

## 4. Not checked anywhere

- Two channels in a real browser (`webAudio` in `web/ps2.js`): under Node the page's
  sound function is not called. Open `./x web echoes --release --run`, press a key, and
  listen for the buzz going round.
- The PC window with a one-channel sound device (the mean of both sides is taken).
