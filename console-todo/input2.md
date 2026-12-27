# The controllers: two pads, rumble, pressure

Ran on a PAL console on 27 December 2026: `players` 14 of 14, `gamepad` 4 of 4. `players`
is played by recordings there. The stick of the controller in port 1 rested at (0.031,
0.039), not at (0, 0). **No person has used the second controller, the rumble or the
pressure of the buttons.**

## `gamepad`, `quads`, one controller

- `gamepad`: the square moves with the d-pad and the left stick and stands still when you
  let go.
- `quads`: the stick moves the square at once after start-up, with no press of ANALOG.
  Pull the controller out and put it back: the stick works again within a second.

## `players`, a DualShock 2 in port 1, then a second one

| Do | Expect |
|---|---|
| Left stick, d-pad | The yellow square moves. Nothing happens to the blue one |
| Hold ○ briefly | Both motors run for a tenth of a second: a short buzz (small motor) with a weak thump (large motor at half strength). The **first** press after plugging in may be late or silent; the second must work |
| Tap ○ many times quickly | Rumbles add up and get stronger; all stop about a tenth of a second after the last tap |
| Press ✕ lightly, then hard | The yellow square is taller the harder ✕ is pressed. If it only ever doubles, pressure mode was not entered |
| START, then ✕, then △ | After START, △ counts hops (`P1 HOPS n` at the top) and ✕ does not. START again swaps back |
| Second controller in port 2 | The blue square moves with it; `P2 HOPS` counts its ✕. ○ on it rumbles only that controller |
| Pull out a controller while pressing ○ repeatedly | No crash; when it is back, ○ rumbles again |
| Push port 2's stick a little | The blue square does not creep (dead zone 0.2); pushed fully it moves as fast as the yellow one |

What a fault would mean:

- **The sticks stop working, or the square jitters, after the first ○ or at start-up**:
  the requests to the driver (`Pad::set_up` in `crates/ps2-pad/src/lib.rs`) collide. They
  go one a frame, only in state STABLE and when `padGetReqState` is not BUSY.
- **The square disappears for a few frames**: the driver is in a state other than EXECCMD
  (5) while it carries out a request; print `pad.state()` there.
- **The large motor does not turn at half strength**: try `STRONG = 1.0` in
  `examples/players/src/lib.rs`.
- **Motors keep running after the program ends** (add a `panic!` to `players`' `play` while
  ○ is held): `ps2_pad::stop_rumble`, called from `ps2_rt::platform::exit`, should stop them.

## Not checked anywhere

- A digital-only (PS1) pad and a DualShock 1 (motors, no pressure).
- `Recording::save` and `load` on the console (`host:`): unit-tested as bytes only.
- What reading a second, empty port costs: expected a few microseconds.
- Not a console matter: the browser's vibration and its second gamepad.
