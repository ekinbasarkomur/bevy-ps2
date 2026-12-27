# Cameras, shake, glides, a marker over a head

`cameras` ran on a PAL console on 27 December 2026: 17 of 20 checks. Two causes, both
fixed, **not run there again**: the controller's right stick rested at (0.031, 0.039) and
turned the first-person camera (the example has a dead zone now); two checks measured
angles with an arc cosine that is a little off there. The hat's exact colour was found, so
unlit colours are exact. `walker` passed 15 of 15; `scene`, `hopper` and `rally` passed.

## Run

```sh
./x ps2 cameras --release --test   # 20 checks
```

## By hand (`cameras`)

- The script (about eleven seconds): the box walks round the wall, the camera jumps to the
  near side of the wall and stays there; it swings round; a one second glide to the corner
  camera with the view narrowing; a shake of about a second.
- **Take your hands off the controller, in every camera: nothing may turn or drift.**
- △ goes through FOLLOW, FIXED, RAIL, FIRST PERSON, each with a glide; ✕ shakes; the right
  stick looks round; the left stick walks away from the camera.
- The cyan square and the word HERO stay on the small magenta cube above the box in every
  camera but first person. They may trail by a frame while the camera moves.
- The shake looks like a wobble, not like noise.

## Measure

- `work` with the follow camera behind the wall (one ray a frame) against standing in the
  open: the ray should not show.
- `late_micros` with and without a `CameraShake`: expected well under 0.1 ms.
