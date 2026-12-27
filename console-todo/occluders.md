# Occluders (`Occluder`, `Occlusion`, `Occluded`)

Run on a console on 27 December 2026: 22 checks pass, the picture is the same to the
pixel at all eleven places, the table is the PC's, the times are in the guide.
The guide is `docs/occluders.md`.

## Run

```sh
./x ps2 occluders --release --test
```

- Expect 22 checks passed, and the table it prints to be the PC's in every column but
  the last two pairs only if the console draws the same meshes on the vector unit:
  the occluders used, the meshes tested and those left out do not depend on the
  machine (7 / 533 / 439+72 along the street; 0 / 0 / 0 from 400 m above). The
  triangle counts may differ where a mesh is cut on the CPU: write the console's into
  `docs/occluders.md` beside the PC's if they do.
- **The check that matters most: "at all eleven places the picture is the same to the
  pixel with occlusion on and off".** On a PC the two pictures have the same checksum.
  If a place differs on the console, the run prints its name. Look at that place by
  hand with ✕ before deciding which of two things it is: something really left out
  that can be seen (a bug: the console's arithmetic put a plane somewhere else; note
  the place and the thing), or two surfaces at nearly one depth drawn in a different
  order (not occlusion's doing: the yards' crates stand on the ground).
- Then by hand (`--run`; on a console the camera walks by itself, so plug a controller
  in and build with the walk switched off, or watch the walk): nothing may pop in or
  out at the corners of the blocks as the camera turns. With □ the lines show what is
  left out: no red cross may be on anything in sight.

## Left to do

- By hand (the last point above): nothing may pop as the camera turns.
- **Make the job cheaper.** It takes 1.9 to 4.8 ms, and occlusion loses at five of the
  nine places timed. First the pass over all entities (1.9 ms with 13 meshes to test),
  then the test itself on VU0 (`occlude_with` in `crates/bevy_ps2/src/occluders.rs`).
- **Marker changes**: `late_micros` during the walk, for spikes while the camera turns.

## Not built

- Occluders do not work together: a thing half behind one block and half behind the
  next is drawn. Fusing neighbours, or a coarse depth picture of the occluders, would
  catch those; neither is built.
- Billboards, shadows and particles are not tested.
- The choice of occluders is by the share of the picture each covers, not by how much
  stands behind it.
