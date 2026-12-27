# Console run: animation from a state machine (branch `feat/anim-states`)

Nothing of this branch has run on a console. Delete this file once the run is done and
the docs say what was seen.

## Run

```sh
./x ps2 states --release --test     # 15 checks
./x ps2 layers --release --test     # 9 checks
./x ps2 extras --release --test     # 19 checks; checksum 0x45d6fbfa (AnimationBlend, untouched)
```

## What to look at

- `states` is played by a `Recording` of 558 frames; its checks run in frame 560. The
  lengths of the cross-fades are measured in seconds from the frame's time, so they
  hold at 50 and at 60 Hz. On a PC every fade is its set time to within a frame; on the
  console the same code runs, so the printed lengths should be the same numbers.
- The two bone comparisons (`the upper-body state never moves a bone outside its mask`,
  `relaxed, the upper body is the body's animation again`) compare a figure moved by
  the layers' job with one moved by the blend's. On a PC they are 0.000000 apart.
- The cost. The tables' job looks at three entities here (two figures, one sprite) and
  does one comparison each in a frame without a change. Note `work_micros` from the
  line the example prints against `examples/layers`: the difference should not be
  measurable. Write what is seen into docs/models.md ("Animation from a state machine",
  "Good to know").

## Sizes

Built on a Mac for the console and the web (linked for the console: "no forbidden
instructions"). Against `develop` (1b57d4c), byte for byte the same: ps2 hello 210,249,
quads 1,678,525, rally 2,165,189; web hello 28,501, quads 1,704,438, rally 2,211,191.
`states` itself uses 2,151 KiB of RAM on the console.

## A clip whose time the game sets (`StateClip::driven`, `StateFrames::driven`)

`states` has 20 checks with these (it had 15). The five new ones are about a third
figure whose "Jump" stands at a time the game writes (`by_state.time`), and a sprite
that does the same with frames.

- The line `driven move:` must say the time was off the game's on 0 frames, the pose
  off by 0.000000 against the figure whose player is set by hand, and the sprite off
  the frame due on 0 of 240 frames. These compare two paths through the same sampling
  code, so a difference on the console would be an ordering fault (the table's job
  running after the pose was made), not arithmetic.
- By eye: the figure on the left rises into the jump's pose and comes back down the
  same way, smoothly, once every 240 frames. It must not snap at the top (the time
  running past the end and wrapping) nor play on by itself.
