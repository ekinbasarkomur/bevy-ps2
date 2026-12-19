# Console checklist: feat/scene-extras (billboards, LOD, blending, events, bones, copies)

Nothing here has run on a console. Delete this file after the run.

## Run

```sh
./x ps2 extras --release --test    # 19 checks
./x ps2 puppet --release --test    # 10 checks (its animation goes through the new sampling code)
./x ps2 scene --release --test     # 18 checks (the same, and bones)
./x ps2 gallery --release --test   # 12 checks
./x ps2 cubes --release --test     # crc 0x97fc3c44 must still hold
./x ps2 sprites --release --test   # crc 0x8ed348e4
./x ps2 quads --release --test     # crc 0x3d83e41d
./x ps2 triangle --release --test  # crc 0x22115fbb
```

## What to expect from `extras`

- Three lines `500 crates as entities / one Instances / one mesh: work N us a frame
  (after the game's systems, listing, queueing); M meshes to the vector unit`. **Write
  these down**: they are the measurement this feature is missing. On a PC (release):
  queueing 417 / 397 / 105 µs, 593 / 593 / 94 meshes. Also note whether the frame's
  work stays under 20,000 µs (16,667 on NTSC) with 500 crates on screen.
- The billboard checks compare exact colours (255,0,255 and 0,255,255) at points worked
  out from the camera. If "every card faces the camera all the way round" fails while
  the cards look right on the TV, the console draws a sprite's edge a pixel off where
  the PC model does, or a modulated texture colour one off: note which card.
- "a billboard behind a mesh is hidden by it" is the one that tests the depth a sprite
  is given (worked out on the CPU) against the depth the vector unit gives meshes. If
  it fails, or billboards show through near things or vanish behind far ones, the two
  do not agree on the console: say at what distance.
- "an upright billboard is as much shorter seen from above as the camera's slope"
  counts the rows of each card's colour and compares the upright card's height per
  metre with the facing card's, against the camera's slope (0.868), allowing two rows
  of rounding on each card. The `frame` line prints the measured leans and, per look,
  (expected, least, most). On PC and web: 0.820, 0.886, 0.872. If it fails on the
  console, note the leans: a sprite's height rounded differently shows here.
- The checks are timed in seconds, not frames, so 50 and 60 Hz take the same script;
  it was run at 50 Hz only (PAL is the PC's default).
- The framebuffer crc on PC and web is 0x45d6fbfa. On a console it will differ if
  texture filtering or the dither differ; only the checks count.

## Look at on the TV (`./x ps2 extras --release --run`)

- The camera goes round for three seconds: the three magenta cards and the cyan one
  must stay square to the screen, the magenta ones standing on the ground.
- The yellow card inside the dark blue box must never show. The white soft card lets
  the ground through. The small card flips between red and blue.
- The rock slides away to the right and back (seconds 3 to 7): it should get visibly
  coarser twice and finer twice, with no flicker at the changes.
- The fish: gentle idle, then a livelier mix, then a full swim, then it rolls over. The
  orange box stays on its fin through all of it.
- Billboards against the crates behind them: no sparkle along their edges.

## Could not be checked here

- Any cost on a console: billboards, the blend's double sampling, `Instances`.
- That a GS sprite's depth matches the vector unit's for the same point (see above).
- A billboard partly off the left or top of the screen (cut on the CPU; unit-tested on
  the PC model only).
