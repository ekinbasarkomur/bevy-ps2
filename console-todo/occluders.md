# Occluders (`Occluder`, `Occlusion`, `Occluded`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions, 2,402 KiB of RAM with its level and the debug lines); never run on one.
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

## Measure

Write the numbers into `docs/occluders.md`, "What it costs", in place of "has not been
measured on a console".

- **The job's own cost.** `FrameStats::profile.late_micros` with occlusion on and off,
  same view: the run's last 240 frames stand at the first place and print the two
  means ("before drawing"). It passes over about 730 mesh entities, tests the 533 in
  view against 7 occluders, and tests 90 copies. On a PC it is 34 to 97 microseconds (six runs on a busy machine).
  If it is over a millisecond on the console, try `max_occluders(4)` (the table in the
  guide says what that loses: little), and look at `occlude_with` in
  `crates/bevy_ps2/src/occluders.rs`: the planes are `Vec3A` and the loop has no
  branch but the early way out, so it is a candidate for VU0 (`docs/vu0.md`).
- **What it saves.** `draw_3d_micros`, `vu1_wait_micros`, `vu1_queue_micros` and
  `culled_meshes` with occlusion on and off at the six street-level places. The
  saving in triangles is 82 %; the saving in time is what this feature is for and has
  never been seen.
- **Marker changes.** Each mesh that goes behind a block or comes out gets or loses a
  component (`Occluded`), which moves its entity between two tables. While the camera
  turns fast, dozens change in a frame: watch `late_micros` during the walk for
  spikes. If they show, the marker could be kept in a list instead.
- **From above.** At the place "FROM A ROOF" 441 meshes are tested and 215 left out;
  from 400 m none is tested. In between there is a height where everything is tested
  and nothing left out: the cost without a saving. Measure `late_micros` there (△ in
  the player's hands goes to 60 m).

## Not built

- Occluders do not work together: a thing half behind one block and half behind the
  next is drawn. Fusing neighbours, or a coarse depth picture of the occluders, would
  catch those; neither is built.
- Billboards, shadows and particles are not tested.
- The choice of occluders is by the share of the picture each covers, not by how much
  stands behind it.
