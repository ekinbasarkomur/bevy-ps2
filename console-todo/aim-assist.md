# Aim assist (`Assist`, `FollowCamera::assist`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

## Run

```sh
./x ps2 targets --release --test
```

- Expect 16 checks passed, among them "aim assist leaves a target outside its cone
  alone" and "aim assist draws the aim onto a target inside its cone, without going
  past". The console's frame is 1/60 s (NTSC) or 1/50 s (PAL): both pulls end inside
  the check's 0.02 radians, but if it fails, print `story.assist_near` and look at the
  last value.
- Then by hand (`--run`): hold L2 and turn the aim slowly past a target. It should be
  drawn on gently, with no shiver once on it, and the stick should feel slower over it.

## Measure

- The cost of one `Assist::help` with the four targets of the example (one level ray at
  most): expected a few microseconds. Write it into docs/collision.md, section "Aim
  assist", in place of "Not run on a console yet".

# Aim assist by property, and properties as components (`examples/aim-targets`)

Built and checked on a PC and the web; linked for the console; never run on one.

## Run

```sh
./x ps2 aim-targets --release --test
```

- Expect 11 checks passed. The level comes from `assets/levels/LVL_Range.scn` (made by
  `examples/aim-targets/make-assets.py` and converted by the build): if the first three
  checks fail, the properties did not become components (look for the observer, or for
  the `.scn` on the console's file system).
- Stickiness and priority do not depend on the frame's length; the priority check's
  "draws the view across" ends inside 0.3 of the angle in 30 frames at 1/60 s, and at
  1/50 s too (the pull is a share per second).

## Measure

- The cost of the `AimAssist` job with two aiming entities and five targets (the
  targets are walked once per aiming entity, and once more to name the chosen one):
  expected a few microseconds. Write it into docs/collision.md, "Aim assist by
  property", in place of "Not run on a console yet".
- The time a scene spawn takes with three registered properties against none (one look
  along the rules for each object that has properties): expected well under a
  millisecond for the range's seven objects.
