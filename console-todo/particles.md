# Console run: particles (branch `feat/particles`)

Nothing of this branch has run on a console. Open: whether it works there at all, what
it costs, and whether particles look right on a TV. Particles are added to the picture
(`Blend::Add`), whose arithmetic in the software model is from documentation, not
measured: do `console-todo/blend-modes.md` first, or read colours here with that in
mind. Delete this file once the run is done and the docs say what was seen.

## Run

```sh
./x ps2 embers --release --test     # 33 checks on a console (the model's checksum is not checked there)
./x ps2 embers --test               # the debug build too: overflow checks are on
./x ps2 sparks --release --test     # 6 checks (+1 on a console); only a comment changed
./x ps2 quads --release --test      # 7 checks, framebuffer crc32 = 0x3d83e41d
./x ps2 sprites --release --test    # 12 checks, 0x8ed348e4
./x ps2 cubes --release --test      # 10 checks, 0x97fc3c44
./x ps2 mixes --release --test      # 40 checks: see-through meshes are drawn by the changed loop
./x ps2 rally --release --test      # 7 checks
./x ps2 scene --release --test      # 18 checks (its pond is see-through)
./x ps2 dusk --release --test       # 23 checks (blob shadows)
```

## 1. Measure: what particles cost

`embers` prints six lines after its picture checks, one emitter holding that many
small particles, averaged over 8 frames:

```text
cost: 200 particles in 2D: step .. us, draw .. us a frame
cost: 500 particles in 2D: ...
cost: 1000 particles in 2D: ...
cost: 200 particles in 3D: ...
cost: 500 particles in 3D: ...
cost: 1000 particles in 3D: ...
```

Copy the twelve numbers into the two console columns of the table in
`docs/effects.md` ("What particles cost"), release build. Also note:

- the line `frame 40: 186 particles, step .. us, draw .. us, work .. us`: the whole
  scene;
- the program's size (`ls -l` of the ELF) next to `mixes`' for scale;
- whether 1000 particles in 3D still fit a frame's work with the rest of the example
  (after the checks the meter at the bottom shows `PARTICLES / STEP / DRAW` live).

If the step is the larger part: the loop in `Emitter::advance` and `Emitter::list`
(crates/bevy_ps2/src/particles.rs) is plain f32 code on the main CPU. If drawing is:
each particle is 3 quadwords (5 with a picture) in "address + data" form; the chip's
REGLIST form would be 2.

## 2. Checks that matter most on the console

- `a particle behind the wall is not drawn` / `in front of the wall is added to it`:
  the depth of a rectangle (`Screen::points_add` puts it in both corners) against
  depths written by the vector unit. The model takes the second corner's depth for a
  rectangle; the chip is documented to do the same.
- `a particle behind the glass is seen through it` / `in front of the glass is added
  on top of it`: the order among see-through meshes, with the wait for the vector unit
  in between.
- `its size on screen ...: inside` and the two `just outside`: corners in sixteenths of
  a pixel. On the model a rectangle covers the pixels whose top-left sample point is
  inside; a difference of one pixel at an edge would show here.
- `18 sparks after 9 frames of time`, `78 sparks ...`, `the fountain holds at 100`:
  the rate's arithmetic with the console's float rounding (the clock is fixed at 20 ms
  a frame during the script). A count off by one or two means `rate * dt` rounds
  differently: note the numbers.
- `a particle with a picture adds its picture` / `nothing where the picture is empty`:
  texture points of a small rectangle.
- The checksum line `framebuffer crc32 = ...` is the model's (0xe2eb94a1 on PC and web)
  and is not checked on a console. Note what the console prints; it will differ if the
  blend arithmetic or any float rounding does.

## 3. Look at, on a TV

- The fountain (bottom left): sparks white at the nozzle, orange, then dark red, and
  smaller as they fall. No flicker, no sparks that jump.
- ✕: a burst of soft blue dots bottom right, slowing down and fading. Round and soft,
  not squares with a hard edge.
- The fire in the middle: brightest at its base where particles overlap, no white
  blocks. If the middle is burnt out to white on the TV but not on the PC, the add
  arithmetic differs.
- The purple square behind the wall (top right) must not show at all; the one in front
  must. Behind the glass (top left) one is tinted by the glass, one is on top of it.
- Left stick: the fountain moves and its sparks stay behind (a trail, in clumps of two
  a frame: that is the documented limit, not a fault).
- Interlace: single particles 2 pixels high flicker on an interlaced TV. Say how bad
  it is; a minimum size may be wanted.

## Not checked anywhere

- More than 4096 particles in a frame (the list stops there; a unit test covers the
  stop, no example draws that many).
- A packet longer than 30,000 quadwords made of particles (needs 6000 with a picture;
  the same send-and-go-on as tile maps use).
- An emitter whose texture is unloaded while it runs (it is then not drawn, by the
  same lookup sprites use).
