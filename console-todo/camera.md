# Console checklist: feat/camera (cameras, shake, blends, world to screen)

`cameras` ran on a PAL console on 2026-12-27: 17 of 20. Found and fixed, **still to be run again**: the pad's
right stick rested at (0.031, 0.039) and turned the first-person camera (the example has a
dead zone now), and two checks measured angles with an arc cosine that is 0.0014 off for
equal rotations there. The looks and the times below are still owed.

## Run

```sh
./x ps2 cameras --release --test   # 20 checks
./x ps2 scene --release --test     # 18 checks (its camera is the engine's FollowCamera now)
./x ps2 hopper --release --test    # 12 checks (the same)
./x ps2 rally --release --test     # 7 checks (the renderer picks its camera through View now)
./x ps2 cubes --release --test     # crc 0x97fc3c44 must still hold
./x ps2 quads --release --test     # crc 0x3d83e41d
./x ps2 triangle --release --test  # crc 0x22115fbb
```

## What to expect from `cameras`

- The line `marker at Some(Vec2(320.0, 171.2..)); hat pixels Some((315, 165, 325, 178));
  marker pixels Some((318, 169, 321, 172))` on an NTSC console (640x448). On PAL
  (640x512) the numbers differ; the check itself compares them with each other, not
  with constants. If "a marker put on the hat is on the hat on screen" fails, note the
  three boxes it prints: the hat is an unlit mesh in (255, 0, 255) and is found by that
  exact colour, so a console that draws unlit colours one off would fail here for a
  reason that has nothing to do with cameras.
- `scene` prints a framebuffer crc that is not the same from run to run on a PC (it
  is the same on `integration`: two runs, two numbers); only its 18 checks count.
- The checks count frames (walk done by frame 250, stick 252 to 292, switch at 320,
  shake at 430, report at 560). They were run at 60 Hz only; at 50 Hz the walk takes
  fewer frames and the stick turns further, both inside what the checks allow, but that
  is worked out, not run.
- `ps2_rt::float`'s sin and cos place the cameras. If they differ from the PC's in the
  last bits, positions differ by micrometres; no check is that tight.

## Look at on the TV (`./x ps2 cameras --release --run`)

- The first nine seconds are the script: the box walks round the wall, the camera jumps
  to the near side of the wall and stays there; then it swings round; then a one second
  glide to the corner camera with the view narrowing; then a shake of about a second.
- Afterwards: △ goes through FOLLOW, FIXED, RAIL, FIRST PERSON, each with a one second
  glide; ✕ shakes; the right stick swings the follow camera and looks around in first
  person; the left stick walks away from the camera.
- The cyan square and the word HERO stay on the small magenta cube above the box in
  every camera but first person (where they go off screen). They may trail it by a
  frame while the camera moves: that is as designed.
- The shake should look like a wobble, not like noise: no single-frame jumps.

## Measure

- `work ... us` for `cameras` with the follow camera behind the wall (one ray a frame)
  against standing in the open: the ray should not show.
- `late_micros` in `FrameStats::profile` with and without a `CameraShake` in the game
  (the late job): expected well under 0.1 ms.
- Program size of `quads` against the build before this branch: one more system (an
  empty list of late jobs) and a `View` resource. On this branch the web build of
  `quads` is 2,947,082 bytes, against 2,964,769 for `integration` built in another
  folder: no growth that shows, but the two are not comparable to the byte. Compare the
  console's `quads.elf` properly.

## Could not be checked here

- Whether the console's unlit colour is exact (see above).
- The PAL frame rate (the PC build ran at 60 Hz).
- Split screen is not built; nothing to run.
