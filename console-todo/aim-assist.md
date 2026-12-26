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
