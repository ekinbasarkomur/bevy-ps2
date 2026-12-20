# Program size experiments: done

The console ran every experiment that had a branch (`exp/size-*`): sizes of rally, quads
and gleamway, and rally's frame time over frames 100 to 700 with the frame log. The
full results, with the recipe that was used, are on the branch `console/size-results`.

What came of them:

- The four Bevy-side changes (reflection off, the time plugin's work in place, the
  controllers filling in `Gamepad` without Bevy's input plugin, no parent check for
  `GlobalTransform`) are in the engine: rally 2823 to 2111 KiB, a frame's work 7.15 to
  6.96 ms (CHANGELOG, Unreleased).
- The compiler settings tried (`opt-z`, `opt-z-cgu1`, `opt-z-hot`, and `opt-z-hot` with
  all of bevy_ps2 at speed) are the console's build settings `size`, `size-one-unit`,
  `size-fast-frame` and `size-fast-engine`: `./x ps2 <game> --release --opt=<setting>`,
  or `--opt=all` for every one. Their measured sizes and times are in
  docs/build-settings.md.
- Not run on the console: `transform-layout`, and each of the four changes on its own
  (their branches had not reached the console's copy of the repository).

All five settings with the four changes were then timed in one run (console/size-results,
4ecf6a9; docs/build-settings.md has the table). That run showed no verdicts: the frame
log ended the program at frame 400, before rally checks at frame 450. The log now lets
the game go on, so one more run shows both, and then this file can go:

```sh
PS2_FRAME_LOG=100..400 ./x ps2 rally --release --opt=all --test --features=bevy_ps2/frame-log
```

Every setting must print `PS2TEST status=0` (the table's test column says PASS for all
five) and a `frame-log work_micros` line close to the table in docs/build-settings.md.
