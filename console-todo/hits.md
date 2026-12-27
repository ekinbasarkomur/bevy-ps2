# Hit areas, damage and projectiles (`Hitbox`, `Projectile`, `Shoot`)

Built and checked on a PC and the web; linked for the console (no forbidden
instructions); never run on one. The guide is [docs/hits.md](../docs/hits.md).

## Run

```sh
./x ps2 hitboxes --release --test
./x ps2 projectiles --release --test
```

- Expect 12 checks passed in `hitboxes` and 17 in `projectiles`. Both examples ask
  for the frame clock at 60 Hz (`DisplaySettings { region: Some(Region::Ntsc), clock:
  Clock::Frame }`), so the swings and flights are the same on every machine. On a PAL
  console this forces 60 Hz: if the TV does not take it, set `region: None` and run
  again. At 50 Hz the check "the hit area was on once a swing" allows 11 to 14 frames
  and will see about 10: note the numbers it prints.
- Then by hand (`--run`): in `hitboxes`, □ slashes and ✕ swings the flail; the red
  capsule (the `debug` feature is on by default) must be on only during the cut. In
  `projectiles`, ✕ fires every lane.

## Measure

Use `FrameStats::work_micros` with and without the feature, or the frame log
(`--features bevy_ps2/frame-log`).

- **One active `Hitbox`** on a frame it moved further than its thickness: up to seven
  capsule questions (`HitStats` counts them). Expected well under 0.1 ms with the
  example's six colliders. Then with 64 colliders in reach.
- **The `Health` system** of `crates/rules` with 6 and with 64 healths and no hits: it
  looks at each one's safe time. Expected a few microseconds ([rules.md](rules.md)).
- **One `Projectile`** a frame: a ball sweep through the level and one through the
  colliders. The fast ones in `projectiles` move half a metre a frame; time one at
  150 metres a second (2.5 metres a frame, more of the level's cells).
- **32 projectiles at once** (fire the stop lane's `Launch` every frame without a
  magazine): the frame's work, and whether spawning one entity a frame shows.
- **`Shoot`**: one `first_hit` per shot; expected the cost docs/collision.md gives for
  a ray plus the colliders' part.

Write the figures into docs/hits.md, section 13 "Costs and limits", in place of "Not
run on a console yet" at the top, and into the feature row of README.md.

## Sizes (Mac, 26 December 2026)

A game without these components must not grow. Before and after the modules, release
builds:

| | console | web |
|---|---|---|
| `hello` | 210249 → 210249 | 28501 → 28501 |
| `quads` | 1678525 → 1679293 (+768) | 1704438 → 1704918 (+480) |
| `rally` | 2165189 → 2166725 (+1536) | 2211191 → 2213303 (+2112) |

The differences are how the compiler splits the plugin up with three more files in
it, inside the size guard's margin (6144 bytes); before every function of the new files
was marked `#[inline]`, `quads` was 10680 bytes larger on the web and `rally` 15864.

Registering the five messages in `Ps2Plugin` instead of from the components' hooks
made every game about 49 KB larger (`quads`: 1727805 on the console, 1751877 on the
web), so they are registered from the hooks.
