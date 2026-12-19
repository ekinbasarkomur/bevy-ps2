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

## Build settings on `develop` (`./x ps2 rally --release --opt=all`)

`develop` at `fab518c`, where the default is the four Bevy-side changes and the compiler
setting is chosen with `--opt` (`docs/build-settings.md` on `develop`).
Console run on 2026-12-19, same machine and image as above:

```sh
PS2_FRAME_LOG=100..400 ./x ps2 rally --release --opt=all --test --features=bevy_ps2/frame-log
PS2_FRAME_LOG=100..400 ./x ps2 rally --release --test --features=bevy_ps2/frame-log   # twice more
```

Microseconds are means over frames 100 to 400 (max in brackets for `work`); sizes are the
frame-log builds' (`--opt=all`'s table).

| Setting | rally KiB | vs default | work µs | draw_3d µs | systems µs | cpu (clip) µs | vu1_wait µs | triangles |
|---|---|---|---|---|---|---|---|---|
| default | 2,117 | | 6,878 (7,105) | 4,191 | 2,008 | 967 | 817 | 1,079.0 |
| default, run 2 | 2,117 | | 6,886 (7,266) | 4,191 | 2,008 | 967 | 817 | 1,079.0 |
| default, run 3 | 2,117 | | 6,879 (7,235) | 4,191 | 2,008 | 967 | 817 | 1,079.0 |
| size | 1,283 | -39 % | 8,158 (8,481) | 4,556 | 2,807 | 1,179 | 814 | 1,079.0 |
| size-one-unit | 1,229 | -42 % | 7,526 (7,979) | 4,195 | 2,533 | 1,015 | 817 | 1,079.0 |
| size-fast-frame | 1,292 | -39 % | 7,596 (8,067) | 4,357 | 2,467 | 1,115 | 817 | 1,079.0 |
| size-fast-engine | 1,822 | -14 % | 7,154 (7,747) | 4,189 | 2,238 | 990 | 817 | 1,079.0 |

- **Runs repeat:** the default's three runs are 6,878, 6,886 and 6,879 µs (8 µs apart);
  draw_3d, systems and clip are equal to the microsecond.
- Against the default (6,881 µs, the mean of three): size +18.6 %, size-one-unit
  +9.4 %, size-fast-frame +10.4 %, size-fast-engine +4.0 %.
- **size-one-unit is faster than size-fast-frame here** (7,526 against 7,596 µs) and the
  smallest (1,229 KiB): its draw_3d (4,195) is the default's, while size-fast-frame's is
  166 µs slower. On the earlier branches the order was the other way (opt-z-cgu1 9.57 ms,
  opt-z-hot 7.76 ms). One run each; the default's spread (8 µs) says the order is real for
  this build.
- **The checks did not run in any of these.** The frame log ends the program at frame
  400 and rally checks at frame 450, so each run printed its frame log and then
  `ps2-test: TIMEOUT after 20s` (status 124), which `--opt=all`'s table shows as
  `FAIL status=124`. That is the range chosen, not a fault: with `100..700`, as in the
  runs above, the checks come first. Whether every setting passes rally's checks was not
  shown by this run.
- The frame range differs from the earlier rows (100-400 here, 100-700 above), and so
  does `triangles` (1,079 against 1,043.4): the earlier means cover a part of the race
  with fewer triangles in view. Compare within a table, not across.

### Again on `develop` at `16f2803`: with the checks

The frame log no longer ends the program, so rally reaches its checks at frame 450.

```sh
PS2_FRAME_LOG=100..400 ./x ps2 rally --release --opt=all --test --features=bevy_ps2/frame-log
```

| Setting | rally KiB | vs default | work µs (frames 100-400) | draw_3d | systems | cpu (clip) | checks |
|---|---|---|---|---|---|---|---|
| default | 2,115 | | 6,928 (7,153) | 4,303 | 1,946 | 935 | 7 of 8 |
| size | 1,278 | -40 % | 8,323 (8,635) | 4,596 | 2,925 | 1,145 | 7 of 8 |
| size-one-unit | 1,224 | -42 % | 7,748 (8,038) | 4,201 | 2,755 | 979 | 7 of 8 |
| size-fast-frame | 1,287 | -39 % | 7,852 (8,285) | 4,282 | 2,802 | 1,078 | 7 of 8 |
| size-fast-engine | 1,820 | -14 % | 7,307 (7,831) | 4,326 | 2,258 | 949 | 7 of 8 |

The `frame-log work_micros` lines as printed:

```text
default            frame-log work_micros frames=300 mean=6927.6 max=7153
size               frame-log work_micros frames=300 mean=8323.2 max=8635
size-one-unit      frame-log work_micros frames=300 mean=7748.2 max=8038
size-fast-frame    frame-log work_micros frames=300 mean=7851.9 max=8285
size-fast-engine   frame-log work_micros frames=300 mean=7306.9 max=7831
```

- **None of the five passed.** In every setting one check failed, the same one:
  `FAIL every frame fits its time budget`, with `slowest` 23,992 / 24,790 / 24,254 /
  24,075 / 23,971 µs at frame 450 (a PAL frame is 20,000). `--opt=all`'s table shows
  `FAIL status=1` for all five.
- **It is the frame-log build, not the settings.** The same commit without
  `--features=bevy_ps2/frame-log`: `./x ps2 rally --release --test` passes 8 of 8
  (slowest 7,142 µs, work 6,737 µs at frame 450, 2,115 KiB), and so does
  `--opt=size-one-unit` (8 of 8, slowest 8,091 µs, work 7,705 µs, 1,221 KiB). The slow
  frame is about 24 ms in every setting alike, which fits one fixed cost such as the
  frame on which the log prints its block (frame 400); which frame it is was not
  checked.
- Order of the settings by work: as in the run at `fab518c` (default, size-fast-engine,
  size-one-unit, size-fast-frame, size), each 50 to 250 µs slower than there.
  `draw_3d` of the default is 4,303 here against 4,191 there.
