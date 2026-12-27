# The round of engine fixes (0.13): what a console must show

Everything here passed on a PC and in a browser, and `lifecycle` was built for the
console (no forbidden instructions). **None of it has run on a console.**

```sh
./x ps2 lifecycle --release --test    # 35 passed
./x ps2 doors --release --test        # 15 passed
./x ps2 layers --release --test       # 10 passed
./x ps2 motor --release --test        # as before
./x ps2 sprites --release --test      # picture 0x8ed348e4
./x ps2 pictures --release --test     # picture 0xdd665415
./x ps2 extras --release --test       # picture 0x45d6fbfa
./x ps2 quads --release --test        # picture 0x3d83e41d
```

- **Ordering by name (`Ps2Systems`).** The checks of `lifecycle` that name
  `Ps2Systems` must pass as on a PC: the scheduler is the same code, but nobody has
  watched it there.
- **Messages under a pause.** `lifecycle` prints "whispers of frames 33 and 39, heard as
  (frame, written in): [(40, 39)]". The same line is wanted from the console, at 50
  and at 60 Hz. The engine's one system for this replaced Bevy's two, so the first
  frames matter too: the check "Time has not moved in the first frame" must pass.
- **Off the screen.** A quad more than 4096 pixels off a side was drawn on the other
  side by the PC's model of the graphics chip, because the chip's coordinates come
  round. It is no longer sent. Whether the real chip did the same was never looked at;
  nothing needs it now. What can be measured: a 2D scene with most of its sprites off
  the screen (`examples/tiles` scrolled to one end) should cost less in
  `draw_2d_micros` than before, and `FrameStats::profile.culled_2d` says how many were
  skipped.
- **The first-frame jump.** A character spawned with `MoveIntent { jump: true, .. }`
  on a floor must leave it in its first frame. Its first frame costs one more walk
  (standing, to find the floor); only in that frame, and only with a jump asked for.
- **Removed layers.** `layers`: the ninth copy (back row, right) must walk like the
  others after frame 150, arms down.
