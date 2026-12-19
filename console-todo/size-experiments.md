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
| base | 2,823 | 2,350 | 3,708 | 7,146 (18,503) | 4,340 | 2,091 | 797 | 1,043.4 | 8 of 8 |
| reflect | not run: no branch `exp/size-reflect` on GitHub | | | | | | | | |
| time | not run: no branch `exp/size-time` on GitHub | | | | | | | | |
| input | not run: no branch `exp/size-input` on GitHub | | | | | | | | |
| transform-check | not run: no branch `exp/size-transform-check` on GitHub | | | | | | | | |
| opt-z | 1,585 | 1,356 | 1,955 | 9,682 (22,287) | 5,894 | 2,964 | 798 | 1,043.1 | 8 of 8 |
| opt-z-cgu1 | 1,483 | 1,264 | 1,816 | 9,574 (21,865) | 5,926 | 2,851 | 797 | 1,043.1 | 8 of 8 |
| opt-z-hot | 1,626 | 1,388 | 1,998 | 7,764 (19,348) | 4,407 | 2,571 | 796 | 1,043.4 | 8 of 8 |
| opt-z-hot (bevy_ps2 at 2) | 2,192 * | — | — | 7,479 (19,131) | 4,364 | 2,383 | 798 | 1,043.4 | 8 of 8 |
| transform-layout | not run: no branch `exp/size-transform-layout` on GitHub | | | | | | | | |
| combined | 1,288 | 1,049 | 1,900 | 7,600 (18,987) | 4,324 | 2,495 | 799 | 1,043.4 | 8 of 8 |
| base (again) | 2,823 | 2,350 | 3,708 | 7,129 (18,395) | 4,340 | 2,091 | 797 | 1,043.4 | 8 of 8 |
| code | 2,111 | 1,633 | 3,400 | 6,964 (18,593) | 4,263 | 2,017 | 799 | 1,043.4 | 8 of 8 |
| base (last) | 2,823 | 2,350 | 3,708 | 7,154 (18,321) | 4,340 | 2,091 | 797 | 1,043.4 | 8 of 8 |

Measured on the console machine on 2026-12-19 (PAL slim, SCPH-70004; the Pi's toolchain
image `ps2dev-local`, built from an older `ps2dev/ps2dev:latest`, not the digest in
`docker/Dockerfile`). Branches as on GitHub then: base `8a9e9dc`, opt-z `729ee81`,
opt-z-cgu1 `502a524`, opt-z-hot `db4df79`, combined `ab33783`, code `182ec24` (run after
the others, then base a third time). One run per row. Sizes are
the plain release build's `elf-size` line (with the frame log the program is 3 to 5 KiB
larger). `*` is the frame-log build's size, the only build of that row.

- **A run repeats itself closely.** The three base runs give 7,146, 7,129 and 7,154 µs of
  `work` (25 µs apart, 0.35 %) and the same `draw_3d` to 0.1 µs; sizes are identical. The
  differences below are the builds', not the runs'.
- **Optimising everything for size** (opt-z, opt-z-cgu1) halves the programs (rally
  2,823 to 1,585 and 1,483 KiB) and costs 2.4 to 2.5 ms of work a frame (+34 %), most of
  it in `draw_3d` (+1.55 ms) and `systems` (+0.76 to 0.87 ms). `vu1_wait` does not move.
- **opt-z-hot** keeps opt-z's size (rally 1,626 KiB) and gives back most of the time:
  `draw_3d` is within 66 µs of base; `work` is 618 µs (+8.6 %) over base, of which
  `systems` is 480 µs.
- **opt-z-hot with all of bevy_ps2 at opt-level 2** gives back another 284 µs (7,479 µs,
  +4.7 % over base; `systems` 2,383) for 561 KiB more program than opt-z-hot (2,192
  against 1,631 KiB for rally, both with the frame log).
- **combined** is the smallest of all (rally 1,288, quads 1,049, gleamway 1,900 KiB: 54 %,
  55 % and 49 % less than base) at 454 µs (+6.4 %) more work than base: `draw_3d` equals
  base's (-16 µs) and `systems` is +404 µs.
- **code** (combined's four Bevy-side changes at the usual opt-level 2) is both smaller
  and faster than base: rally 2,111, quads 1,633, gleamway 3,400 KiB (25 %, 31 % and 8 %
  less) and 6,964 µs of work, 182 µs (2.5 %) less than the mean of the three base runs
  (7,143): `draw_3d` -77 µs, `systems` -74 µs. Seven times the spread of base's runs.
  So the compiler setting of combined is what costs time (code 6,964 against combined
  7,600: +636 µs) and buys the remaining 823 KiB of rally.
- **gleamway fits the 4,096 KiB budget on every branch**, base included (3,708 KiB). On
  `develop` at `5cc454f` it was 4,314 KiB.
- `triangles` is 1,043.4 on every row but opt-z and opt-z-cgu1 (1,043.1): the same race
  everywhere. The worst `work` (18 to 22 ms) is one of the first frames of the range, in
  `systems`/`early`; the rest of the race stays near the mean.
- Where combined's size goes, rally, base to combined (`tools/size-by-crate.py`, KiB):
  core -181.5, erased_serde -118.3, bevy_ps2 -92.6, hashbrown -80.3, bevy_app -76.9,
  bevy_input -73.5, bevy_time -52.4, alloc -29.6, padding between symbols -27.8,
  bevy_transform -10.4, rally -9.7, serde_core -8.8, indexmap -8.3; bevy_platform +4.8.
- Not run: the rows whose branch did not exist on GitHub (named in the table), and the
  full console test of every example on exp/size-combined (dropped on request).

The `triangles` mean should be close to the base row's (on the Mac, PC and web both give
1041.7; the console's clock is real time, so it may differ a little): far from it, the
run drew something else and its times do not compare.
