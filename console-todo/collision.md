# Console checklist: collision and movement (branch `feat/collision`)

Temporary: delete this file after the console run. Nothing below has been run on a
console; all of it passes on PC (debug, release) and web, and `bumps` compiles for the
console.

## Run

```sh
./x ps2 bumps  --release --test    # new example: expect 19 passed, 0 failed
./x ps2 hopper --release --test    # moved to `Character`: expect 12 passed
./x ps2 scene  --release --test    # moved to `Character`: expect 18 passed
./x ps2 rally  --release --test    # `Collision::push_out` changed underneath: expect 7 passed
./x ps2 dusk   --release --test    # uses `Collision::ground` (blob shadows): expect 23 passed
```

The starter (`./x new tcheck && ./x ps2 tcheck --release --run`, then remove
`games/tcheck` and `git checkout Cargo.lock`) should walk as `scene` does.

## Write down (from the output of `bumps`)

- `after Update, a frame: A us without the crowd, B us with 200 more colliders`.
  B − A is what 200 colliders cost a frame, with the transforms of 200 more entities.
  Expected from PC numbers: 200 to 500 µs. PC: 1 → 9 µs (release). If it is over
  1000 µs, say so: the sweep in `crates/bevy_ps2/src/collide.rs` (`overlaps`) is then
  the first thing to look at.
- The `work ... us` on the `frame 520:` line (PC release: about 2300, nearly all of it
  drawing), and the program's size (`target/ps2/release/bumps.elf`).
- `hopper`'s and `scene`'s `work ... us` against the last recorded ones: the character
  should cost no more than the code it replaced (a few µs).

Put the measured numbers in `docs/collision.md` (section 6, replacing "expected"),
the changelog entry and the roadmap, and set the README rows to ✅.

## Look at on the TV

`./x ps2 bumps --release --run`, and wait about ten seconds for the script:

- The yellow box walks forward, takes a coin, steps onto the grey kerb and off it
  without a hop, and the red door slides up as it comes near. The text says
  `DOOR OPEN`, then `SEEN` (the cube on the post at the far end turns red).
- Past the door the door drops again. The box takes the second coin, turns right, walks
  up the ramp, takes the third coin, jumps the gap, and stops; the text ends in `DONE`.
- While the box is close behind the wall the camera comes forward instead of showing
  the wall's back. It should not jitter.
- Then with the controller: walk into walls at an angle (it should slide, not stick or
  shake), walk off the ledge (it falls), jump with ✕, stand on the plate before the
  door and step off it (the door follows).
- `hopper` and `scene` with the controller: walking and jumping should feel as before.
  New in `scene`: the player steps up small ledges, and falls if it walks off one.

## Could not be checked here

- Triggers were tested with a scene file written by hand as glTF
  (`examples/bumps/assets/levels/LVL_Bumps.gltf`), not exported from Blender. In
  Blender: add an Empty (Cube), scale it, give it a custom property `Trigger`, export
  the level, and see that walking into it sends `OverlapStarted` with the size the
  empty shows in the viewport. Check a whole-number property (`Layers` = 4) arrives as
  that number.
- Speed of `Collision::ray` on a console (one segment a frame for the watcher, two for
  the camera in `bumps`): expected to be far under 100 µs each in a level this small.
