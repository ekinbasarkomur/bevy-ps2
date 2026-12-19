# Console run: the mesh loop's code shape, and what the clock does to checksums (branch `fix/determinism`)

Nothing of this branch has run on a console. Delete this file once the run is done and
the docs say what was seen.

## 1. Time Pebble Rally before and after (the one engine change of this branch)

The change: `Polygon::cut` and `Screen::triangle_3d_shaded` are built into the mesh loop
again (`#[inline(always)]`); shadows call them through two small functions of their own
(`Polygon::cut_apart`, `shadow_triangle`). No arithmetic changed.

Why: since blob shadows (0.10.1) both had a second caller, so the compiler stopped
building them into `draw_meshes`. In the console build the loop over the six cutting
planes then ran 36 instructions for every plane of every CPU-path triangle, crossed or
not (28 of them unaligned 64-bit loads and stores that set up the call), where it ran 9
before; every cut copied the polygon's 448 bytes once more; and every triangle drawn on
the CPU went through a call. With the change the plane loop is 10 instructions again and
`draw_meshes` makes exactly the calls it made in 0.10.0, plus one test per triangle for
coloured lights.

```sh
# before: the commit this branch starts from
git checkout fix/determinism~N        # N = number of commits on this branch; or: git checkout integration
./x ps2 rally --release --test        # three times; note the line "frame 450: ... work N us (3D N us, ..."
./x ps2 rally --release --test        # and the Profile line above it: cpu_micros
./x ps2 rally --release --test
# after
git checkout fix/determinism
./x ps2 rally --release --test        # three times, the same two lines
./x ps2 rally --release --test
./x ps2 rally --release --test
```

- Measured so far (console, by the integrator): 0.10.0 work 6446 us, 3D 3942, CPU path
  (`cpu_micros`) 927; 0.10.1 work 6605, 3D 4117, CPU path 1030.
- Expected: `cpu_micros` back near 927. That would account for about 100 of the 175 us;
  the other 70 us of "3D" are outside the CPU path and were NOT found (see below).
- If `cpu_micros` does not move: the plane loop was not the cost. Say so in
  docs/performance.md and take the two `#[inline(always)]` out again.
- Program size: `tools/elf-size.py` prints it during the build; note it before and
  after (the staticlib grew by about 0.4 % here, which says little about the linked ELF).

Also run, since the drawing code was rebuilt (pictures must not change):

```sh
./x ps2 cubes --release --test        # 10 checks, framebuffer crc32 = 0x97fc3c44
./x ps2 triangle --release --test     # 5 checks,  framebuffer crc32 = 0x22115fbb
./x ps2 dusk --release --test         # 23 checks; look at the shadows under the lamps: round, soft, no stripes
./x ps2 scene --release --test        # 18 checks
./x ps2 texels --release --test       # uses triangle_3d_shaded directly
```

## 2. Not found: the other 70 us of 3D time

`draw_meshes` for the console is otherwise the 0.10.0 code plus, per mesh, one test for
coloured lights and one for waiting shadows, and a stack frame of 2736 bytes instead of
2576. To narrow it down on the console, print the whole `Profile` line of rally's frame
450 before and after (`vu1_queue_micros`, `vu1_wait_micros`, `collect_micros`): whichever
grew between 0.10.0 and 0.10.1 is where to look next.

## 3. Checksums that differ from run to run: the clock (nothing changed here)

Found on a PC (see docs/testing.md): `scene`'s checksum and the sound of `jukebox` and
`rally` differ between runs because Bevy's `Time` reads the wall clock inside the frame.
The first step is 20 ms plus however long the first frame took to build, and every later
one is 20 ms give or take some microseconds. With the clock stepped by exactly one TV
frame, 15 of 15 runs of `scene` gave one checksum and the sound dumps were identical.
The fix belongs to the vertical-blank clock of the display-options work, not here.
With that stepped clock the five reference checksums were unchanged (quads, sprites,
pictures, cubes, triangle: three runs each) and rally (7), scene (18), dusk (23) and
hopper (12) passed, so `--test` runs can use it without touching a check.

On the console, for that work:

```sh
./x ps2 scene --release --test        # three times: note "framebuffer crc32" each time
```

- Today the three values are expected to differ (the cycle counter is real time).
- With one fixed step per vertical blank they must be the same value three times. It
  need not be the PC's value: `scene` has textured meshes, which are not exact yet.
