# Aim assist (`Assist`, `FollowCamera::assist`, `AimAssist`, `AimTarget`)

Ran on a PAL console on 27 December 2026: `targets` 16 of 16, `aim` 10 of 10,
`aim-targets` 11 of 11.

## By hand

- `targets`: hold L2 and turn the aim slowly past a target. It is drawn on gently, with
  no shiver once on it, and the stick feels slower over it.
- `aim-targets`: turn the view; the pull goes to one target and does not flip between two.

## Measure

- One `Assist::help` with the four targets of `targets` (one level ray at most): expected
  a few microseconds. For docs/collision.md, "Aim assist".
- The `AimAssist` job with two aiming entities and five targets: expected a few
  microseconds. For docs/collision.md, "Aim assist by property".
- The time a scene takes to spawn with three registered properties against none: expected
  well under a millisecond for seven objects.
