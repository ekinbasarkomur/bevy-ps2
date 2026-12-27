# Occluders (`Occluder`, `Occlusion`, `Occluded`)

Ran on a PAL console on 27 December 2026: 22 of 22 checks, the picture the same to the
pixel at all eleven places with occlusion on and off, the times in `docs/occluders.md`.

## By eye (`occluders`; the camera walks by itself first)

- Nothing may pop in or out at the corners of the blocks as the camera turns.
- With □ the lines show what is left out: no red cross may be on anything in sight.

## Work to do

- **Make the job cheaper.** It takes 1.9 to 4.8 ms, and occlusion loses at five of the
  nine places timed. First the pass over all entities (1.9 ms with 13 meshes to test), then
  the test itself on VU0 (`occlude_with` in `crates/bevy_ps2/src/occluders.rs`).
- **Marker changes**: `late_micros` during the walk, for spikes while the camera turns.

## Not built

- Occluders do not work together: a thing half behind one block and half behind the next is
  drawn. Fusing neighbours, or a coarse depth picture of the occluders, would catch those.
- Billboards, shadows and particles are not tested.
- The choice of occluders is by the share of the picture each covers, not by how much
  stands behind it.
