# Animation layers on bone masks (`AnimationLayers`)

`layers` ran on a PAL console on 27 December 2026: 10 of 10 checks, all bone comparisons
0.000000 apart, layers taken out left nothing behind; 9.5 ms of work a frame with ten
figures. `extras`, `puppet` and `climb`, which share the code, passed.

## By eye (`layers`)

- The ninth copy (back row, right) walks like the others after frame 150, arms down.
- ✕ eases the first copy's aim out and in again; □ switches the fifth copy's breathing.

## Measure

- What layers cost: `late_micros` against a build in which the copies have no layers
  (comment out the `AnimationLayers::new()` insert in `setup`). Expected well under
  0.1 ms. For docs/models.md (layers, "Good to know") and docs/optimise/animation.md.
