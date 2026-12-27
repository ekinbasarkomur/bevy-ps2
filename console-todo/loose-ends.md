# Loose ends: the toolchain, a game outside the checkout, the web page

The toolchain image named by its digest in `docker/Dockerfile` builds in CI, and programs
linked with it ran on a console on 27 December 2026 with the known pictures and with sound.

## 1. The build report on a console build

`./x ps2 rally --release --report` and `./x ps2 gallery --release --report`: after
`elf-size`'s line the report must end with `program: N KiB of RAM (budget 4,096 KiB)`, the
same N. For `gallery` the report's 2D figure less its textures should be the 1,516 KB the
program printed on a console. Then the same for a game outside the checkout.

## 2. A game outside the checkout, on a console

CI builds one to a disc image; none has run. `./x new <a folder>/try`, then in it
`BEVY_PS2_HOME=<the checkout> ./x ps2 --release --test`.

## 3. The web page, in a real browser (no console needed)

Checked only in headless Chrome (layout, messages, screenshots), never by a person, and in
no other browser. `./x web rally --release --run`, then by hand:

- A laptop-sized window: picture and output side by side, nothing to scroll. Make it narrow
  or tall: the output goes below the picture and scrolls by itself. Firefox and Safari as
  well as Chrome.
- Keys, a gamepad, a second gamepad (`players`), rumble, sound after the first key press,
  saves kept over a reload (`slots`), `?ram=64`, `?vram=8` (`bigvram`).
- `./x web scene --release --run` ends by itself after its checks: `The program ended
  (status 0).` under the last picture, which stays.
- `./x web oops --release --run`: `The program stopped with an error: panicked at …` in red
  under the green rectangle. With `fault` in `examples/oops/assets/oops.txt`:
  `… RuntimeError: memory access out of bounds`.
- A phone-sized screen: not tried at all.

## 4. The PC's window on Linux (no console needed)

`./x pc rally --run` with X11 and with Wayland: not tried.
