# fix/loose-ends: what to run on the machine with Docker and the console, and in a browser

Nothing in `crates/` changed. Three things could not be checked on the Mac.

## 1. The toolchain image by its digest (the important one)

`docker/Dockerfile` now says `FROM ps2dev/ps2dev@sha256:252bd306…dccb`: what `latest` was
on 2026-12-19, read from the registry (the digest of the list of images; it has
linux/amd64 and linux/arm64, and a HEAD request for it answered 200). It was never
pulled or built. The image on the Pi was built from an older `latest`, so this is also
a toolchain update.

1. `docker build -t ps2dev-local docker/` must pull and build. If the pull fails, put
   the old line back (`FROM ps2dev/ps2dev:latest`) and say so.
2. `docker buildx imagetools inspect ps2dev/ps2dev:latest` prints the digest `latest`
   has now: the same, or a newer one (then decide which to name).
3. With the new image, the checksums unchanged: `./x ps2 quads --release --test`
   (0x3d83e41d), `sprites` (0x8ed348e4), `pictures` (0xdd665415), `cubes` (0x97fc3c44),
   `triangle` (0x22115fbb); then `./x ps2 rally --release --test` (7 checks) and
   `./x ps2 scene --release --test` (18). Compare the program sizes `elf-size` prints
   and `work ... us` with the last release: a newer PS2SDK or compiler may move both.
4. `./x ps2 music --release --test`: `audsrv.irx` comes out of the image, so sound is
   what a changed PS2SDK would show first. Remove `target/ps2/release/audsrv.irx`
   before, so that the new image's copy is taken.
5. CI's `ps2` job builds this image too: watch the first run after the merge.

## 2. The build report on a console build

`./x ps2 rally --release --report` and `./x ps2 gallery --release --report`: after
`elf-size`'s line the report must end with `program: N KiB of RAM (budget 4,096 KiB)`,
the same N as `elf-size`. For gallery, the program's own line `video memory left for
textures: … KB` should be the report's 2D figure less its textures (1,520 - 4 = 1,516 KB
on a PAL console, as on the PC). Then the same from a game outside the checkout
(`./x new ~/games/try; cd ~/games/try; BEVY_PS2_HOME=<checkout> ./x ps2 --release --report`).

## 3. The web page, in a real browser

Checked here only in headless Chrome 147 (layout boxes, messages, screenshots), never
by a person, and in no other browser. `./x web rally --release --run`, then by hand:

- A laptop-sized window: picture and output side by side, nothing to scroll. Make the
  window narrow or tall: the output goes below the picture and scrolls by itself.
  Firefox and Safari as well as Chrome.
- Keys, a gamepad, a second gamepad (`players`), rumble, sound after the first key
  press, saves kept over a reload (`slots`), `?ram=64`, `?vram=8` (`bigvram`).
- `./x web scene --release --run`: ends by itself after its checks: `The program ended
  (status 0).` under the last picture, which stays.
- `./x web oops --release --run`: `The program stopped with an error: panicked at …` in
  red under the green rectangle. With `fault` in `examples/oops/assets/oops.txt`: `…
  RuntimeError: memory access out of bounds`.
- Not tried at all: a phone-sized screen.
