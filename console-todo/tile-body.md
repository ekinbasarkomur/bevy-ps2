# A body on a tile map (`TileBody`, `Move2d`, `tile_body.rs`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one.

## Run

```sh
./x ps2 platformer --release --test
```

- Expect 23 checks passed, on a PAL and on an NTSC console alike: while the recording
  plays, every frame counts as 1/50 s whatever the console's clock says (on NTSC the
  script then looks a fifth faster than real time; that is meant).
- The places in the checks are compared exactly (`place.y == on + HERO.y`). They are
  exact on a PC and in a browser because a stopped body is put at the tile's edge
  and not moved by a difference. If one of those fails on the console by a tiny
  amount, print the two numbers: the FPU's rounding of `origin - local` in
  `sweep_axis` is the first suspect, and the check wants a tolerance only once that
  is understood.
- Then by hand (`--run`), after frame 570: walk, jump (tap and hold ✕: two heights),
  jump up through the low plank, drop through it with down and ✕, run off the pit's
  edge and press ✕ a moment late (it must still jump), climb the ladder with up, stand
  on its top, climb down through it with down. Fall into the pit: the hero comes back
  to the start.
- `./x ps2 tiles --release --test` must be as it was (29 passed): it asks
  `TileMap::blocked` itself and has none of the new code.

## Measure

- The `work ... us` on the `frame 570:` line (PC release: about 1800 to 3400, nearly
  all of it drawing).
- What the job costs for a crowd: the example has six bodies. Spawn 100 more
  `(Move2d { wish: Vec2::X, ..Default::default() }, TileBody::new(Vec2::splat(6.0)))`
  along the ground and compare `update_micros` and `late_micros` with and without
  them. Expected: per body a few dozen tile lookups and two passes over the maps (two
  maps here); if 100 bodies are over 1 ms, look first at the four probes for ladders
  and ledges in `step`, which walk the list of maps once each.
- The program's size (`target/ps2/release/platformer.elf`) beside `tiles.elf`.

## Write into the docs

- docs/2d.md, "A body on a tile map": replace "Not run on a console yet" with what was
  seen, and put the crowd's cost into "Good to know" and the table at the top.
- README.md: the `platformer` row's console column and the feature row.
- docs/reference.md, `TileBody`: the last line.
