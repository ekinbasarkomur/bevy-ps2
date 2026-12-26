# Console run: animation layers (branch `feat/anim-layers`)

Nothing of this branch has run on a console. Delete this file once the run is done and
the docs say what was seen.

## Run

```sh
./x ps2 layers --release --test     # 8 checks
./x ps2 extras --release --test     # 19 checks; checksum 0x45d6fbfa (uses AnimationBlend, whose job was reworked)
./x ps2 puppet --release --test     # 10 checks; an AnimationPlayer alone, no change expected
./x ps2 climb --release --test      # 9 checks; HandIk after the animation
```

## What to look at

- `layers`: the three comparison checks (`bones under the mask follow the layer's
  animation`, `bones outside the mask follow the base`, `a layer at weight 0 leaves the
  base exactly as it is`) compare whole transforms. On a PC they are 0.000000 apart; on
  the console they must be too, since both sides are worked out by the same code.
- The cost. `examples/layers` has three entities with `AnimationLayers` (one with two
  layers) and fourteen bones each. Note `late_micros` from the frame log against a
  build where the five copies have no layers (comment out the `AnimationLayers::new()`
  insert in `setup`): the difference is what the layers cost. Expected: well under
  0.1 ms for this example (a layer samples one more animation and mixes a quaternion
  per masked bone); write the number into docs/models.md (layers, "Good to know") and
  docs/optimise/animation.md (Animation blending).
- Skinning: bone `Transform`s are written only when they change. A layer playing
  "Aim" at weight 1 changes the arms every frame (the animation sways), so the mesh is
  bent every frame, as with any playing animation.
- `ease_at` (bevy_curve's `EaseFunction`) runs once a frame per fading layer: one
  `SmoothStep`, a few multiplications.

## Sizes

Built on a Mac for the console and the web (linked for the console:
"no forbidden instructions"). Against v0.12.0 (7868de1): ps2 hello +0, quads −512,
rally −384 bytes; web hello +0, quads +1,553, rally −1,197 bytes. None of it is layer
code (the module is `#[inline]` and only enlisted by `AnimationLayers`); the web quads
difference is how LLVM split the plugin, and moved with unrelated edits during the
work (from +5 to +1,989 against the guard's record).
