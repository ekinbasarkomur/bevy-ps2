# Program size experiments: the console runs

Each experiment is a branch `exp/size-<name>` made from `exp/size-base`. For every
branch the console machine gives two things against the same baseline: the size of
three programs, and Pebble Rally's frame time over 600 frames. Built on a Mac; the
frame log has not been run on a console yet (on a PC and the web it prints its block
and ends the program, see docs/performance.md, "Measuring a whole run").

On this machine every cargo build runs under `flock /tmp/ps2-build.lock` with
`CARGO_BUILD_JOBS=2`, and the console runs one program at a time (`/tmp/ps2-test.lock`,
the lock `tools/ps2-test` takes). Run the branches one after another, `base` first and
`base` again last: the two base runs say how much a run varies by itself.

## Per branch

Replace `NAME` in the first two lines with the row's name (`base`, `reflect`, ...).

```sh
git fetch && git checkout exp/size-NAME && git log -1 --oneline
export CARGO_BUILD_JOBS=2 RUN=NAME
mkdir -p ~/size-runs/$RUN

# 1. Sizes: plain release builds, without the frame log (it adds about 4 KiB).
for game in rally quads gleamway; do
    flock /tmp/ps2-build.lock ./x ps2 $game --release 2>&1 | grep elf-size
    cp target/ps2/release/$game.elf ~/size-runs/$RUN/
done
# gleamway over its budget still links: elf-size prints its size, then the build fails.

# 2. Frame time: rally with the frame log, frames 100 to 700.
PS2_FRAME_LOG=100..700 flock /tmp/ps2-build.lock ./x ps2 rally --release --features=bevy_ps2/frame-log | grep elf-size
(cd target/ps2/release && flock /tmp/ps2-test.lock sh -c '
    ps2client -h "$PS2HOSTNAME" reset; sleep 5
    ps2client -h "$PS2HOSTNAME" -t 15 execee host:rally.elf' 2>&1) | tee ~/size-runs/$RUN/framelog.txt
grep -E '^frame-log|^frame 450|passed, ' ~/size-runs/$RUN/framelog.txt
```

Not `./x ps2 rally --test`: rally prints `PS2TEST status=0` at frame 450 and the test
runner stops there. Run directly, the race goes on; at frame 700 the log prints its
block (`frame-log begin` ... `frame-log end`) and the program stops. On the console it
then sleeps, so `ps2client` returns after 15 s without output (an exit status of 124
or similar is expected there). The race is the same every time: nobody at the
controller, three computer drivers. `ps2client -h $PS2HOSTNAME reset` frees the
console for the next run.

Copy back: the three `elf-size` lines, and everything the last `grep` prints (the
`frame-log` lines, `frame 450: ...`, `7 passed, 0 failed`). Keep `~/size-runs/` too:
`python3 tools/size-by-crate.py ~/size-runs/base/rally.elf ~/size-runs/<name>/rally.elf`
says where a difference in size comes from.

## Notes for single branches

`opt-z-hot`: the recipe above, unchanged (the console's build settings are in
`tools/ps2-profile.toml`, which `./x ps2` reads by itself). Sizes on the Mac: rally 1626,
quads 1387, gleamway 1998 KiB. For comparison, if there is time, the same branch with
the whole of bevy_ps2 also at speed (sizes of a near-identical build on the Mac: rally 2182, quads 1771, gleamway
2953 KiB): add these two lines to the end of `tools/ps2-profile.toml`, run step 2 only,
note the row as `opt-z-hot (bevy_ps2 at 2)`, then `git checkout tools/ps2-profile.toml`:

```toml
[profile.release.package.bevy_ps2]
opt-level = 2
```

## Results

KiB as `elf-size` prints them; microseconds as means over frames 100-700 (max in
brackets for `work`).

| Branch | rally KiB | quads KiB | gleamway KiB | work µs | draw_3d µs | systems µs | vu1_wait µs | triangles | checks |
|---|---|---|---|---|---|---|---|---|---|
| base | | | | | | | | | |
| reflect | | | | | | | | | |
| time | | | | | | | | | |
| input | | | | | | | | | |
| transform-check | | | | | | | | | |
| opt-z | | | | | | | | | |
| opt-z-cgu1 | | | | | | | | | |
| opt-z-hot | | | | | | | | | |
| opt-z-hot (bevy_ps2 at 2) | | | — | | | | | | |
| transform-layout | | | | | | | | | |
| combined | | | | | | | | | |
| base (again) | | | | | | | | | |

The `triangles` mean should be close to the base row's (on the Mac, PC and web both give
1041.7; the console's clock is real time, so it may differ a little): far from it, the
run drew something else and its times do not compare.
