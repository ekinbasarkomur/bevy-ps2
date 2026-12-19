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

Still to measure on a console, when there is time: `size`, `size-one-unit` and
`size-fast-engine` with the four changes (only `default` and `size-fast-frame` were
measured with them). One run does it:

```sh
PS2_FRAME_LOG=100..400 ./x ps2 rally --release --opt=all --test --features=bevy_ps2/frame-log
```

(The log ends at frame 400, before rally's `PS2TEST` line at frame 450 ends the run.)
Note each program's `frame-log work_micros` line and the table's sizes.
