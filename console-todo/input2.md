# Console checklist: `feat/input2` (second controller, rumble, pressure, action map, recordings)

Temporary: delete after the console run. Nothing below has run on a console. On the Mac
it was compiled for the console (`cargo rustc -p players … --target ps2-ee.json`), not
linked, so the new pad-library symbols (`padGetReqState`, `padInfoPressMode`,
`padEnterPressMode`, `padInfoAct`, `padSetActAlign`, `padSetActDirect`) have not met
PS2SDK's `libpad.a` yet. They were written from memory of PS2SDK's `libpad.h` and
`samples/rpc/pad/pad.c`: **compare the six declarations in `crates/ps2-sys/src/lib.rs`
(module `pad`) with `$PS2SDK/ee/include/libpad.h` in the Docker image first.**

## 1. It links and the checks pass

```
./x ps2 players --release --test
```

Expect `15 passed` minus one: the check "the stand-in for the controller got the same
request" is PC/web only, so the console says **14 passed, 0 failed**. The checks run on
recordings, so they pass with any controllers plugged in or none. Note the program size
that `tools/elf-size.py` prints.

A link error naming one of the six functions means the declaration is wrong or the
function is not in the pad library that `tools/link.mk` links.

## 2. Nothing changed for one controller

These read the controller as before, but through code that changed (both ports are now
opened; a busy controller repeats its last state instead of looking unplugged):

```
./x ps2 gamepad --release --test      # its checks, then move the square
./x ps2 quads --release --test        # its checks, crc 0x3d83e41d; then steer the square
./x ps2 rally --release --test
```

- `quads` after its checks: the stick moves the square at once after start-up, with no
  press of ANALOG. Pull the controller out and put it back: the stick works again
  within a second.
- Frame time: `quads` prints `work … us` at frame 150. Compare with the last release's
  number; reading a second (empty) port should cost a few microseconds at most.

## 3. `players` by hand (after its checks, the real controllers are in charge)

Start it with `./x ps2 players --release --run`, a DualShock 2 in port 1.

| Do | Expect |
|---|---|
| Left stick, d-pad | The yellow square moves. Nothing happens to the blue one |
| Hold ○ briefly | Both motors run for a tenth of a second: a short buzz (small motor) with a weak thump (large motor at half strength). The **first** press after plugging in may be late or silent (the motors are being set up); the second must work |
| Tap ○ many times quickly | Rumbles add up and get stronger; all stop about a tenth of a second after the last tap. Nothing keeps running |
| Press ✕ lightly, then hard | The yellow square is taller the harder ✕ is pressed (pressure). If it only ever doubles, pressure mode was not entered |
| START, then ✕, then △ | After START, △ counts hops (`P1 HOPS n` at the top) and ✕ does not. START again swaps back |
| Second controller in port 2 | The blue square moves with it; `P2 HOPS` counts its ✕. ○ on it rumbles only that controller |
| Pull out a controller while holding ○ repeatedly | No crash; when it is back, ○ rumbles again (after the set-up delay) |
| Push port 2's stick a little | The blue square does not creep (dead zone 0.2); pushed fully it moves as fast as the yellow one |

Things to look out for, and what they would mean:

- **The sticks stop working, or the square jitters, a moment after the first ○ or at
  start-up**: the requests to the driver (`Pad::set_up` in `crates/ps2-pad/src/lib.rs`)
  collide. They go one per frame, only in state STABLE and when `padGetReqState` is not
  BUSY: analog mode first (as before), then pressure mode, then the motor layout.
- **The square disappears for a few frames at start-up or at the first ○** (the
  controller looks unplugged): the driver is in a state other than EXECCMD (5) while it
  carries out a request; print `pad.state()` there.
- **The large motor does not turn at half strength**: some controllers need a higher
  value to start. Try `STRONG = 1.0` in `examples/players/src/lib.rs`.
- **Motors keep running after the program ends**: end it with a panic
  (`./x ps2 oops` does not rumble; add a `panic!` to `players`' `play` while ○ is held)
  and check that `ps2_pad::stop_rumble` (called from `ps2_rt::platform::exit`) stops them.

## 4. Not checked anywhere

- The browser's vibration (`sendRumble` in `web/index.html`) and its second gamepad:
  only the script's syntax was checked; it needs a browser with two gamepads.
- `Recording::save` / `load` on the console (`host:` through ps2link): unit-tested as
  bytes only.
- A digital-only (PS1) pad and a DualShock 1 (motors, no pressure).
