# Hit queries: shots and swings

Category: [Features](README.md) › Hits and aiming

## What it is

The overlap pass knows where every collider is. A hit query asks it what a line, a
moving ball, a ball or a capsule meets among them, and whose they are: which enemy a
shot hit, what is under the crosshair, what a punch or a blade reaches. A query can
look at the level too and answer with whichever is first.

## Turn it on

Give the things that can be hit a [`Collider`](../reference.md#collider) and call the
methods on the [`Overlaps`](../reference.md#overlaps) resource (or `View::aimed_at`).
A game that never asks has none of this code: it costs nothing unless used.

## Smallest example

```rust
const ENEMY: u16 = 2;
const CRATE: u16 = 4;

fn shoot(view: Res<View>, overlaps: Res<Overlaps>, level: Res<Level>,
         player: Single<Entity, With<Player>>, mut enemies: Query<&mut Health>) {
    let filter = HitFilter::mask(ENEMY | CRATE).skipping(*player);
    match view.aimed_at(&overlaps, Some(&level.0), 60.0, filter) {
        Some(FirstHit::Collider(hit)) => {
            if let Ok(mut health) = enemies.get_mut(hit.entity) {
                health.0 -= 10;
            }
        }
        Some(FirstHit::Level(hit)) => { /* a spark at hit.point, along hit.normal */ }
        None => {} // the sky
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `ray_colliders(from, direction, reach, filter)` | | The first collider along a ray |
| `first_hit(level, from, direction, reach, filter)`, `first_ball_hit(..)` | | The first thing at all: the level or a collider |
| `view.aimed_at(&overlaps, level, reach, filter)` | | What is under the middle of the screen |
| `hits_in_ball(centre, radius, filter, &mut list)` | | Every collider in a ball: a punch, a blast |
| `hits_in_capsule(a, b, radius, filter, &mut list)` | | Every collider along a capsule: a blade |
| `HitFilter` | `HitFilter::ALL` | Every layer, no triggers |
| `HitFilter::mask(bits)`, `.skipping(entity)`, `.with_triggers()` | | The layers seen; an entity never hit (the shooter); triggers hit too |
| `HitOnce` | | Remembers who a swing has hit, so each counts once; `reset()` starts a new swing |

## Blender properties

None: this is set in code.

## Example program

- [`targets`](../examples/targets.md): a crosshair, shots that skip the shooter, pass
  through a trigger and a friend and stop at a wall, and a swing that hits two crates
  once each.

## Used in

Every example in which `HitFilter`, `ColliderHit`, `FirstHit` or `HitOnce` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`targets`](../examples/targets.md) | `HitFilter` at `examples/targets/src/lib.rs` line 467; `FirstHit` at line 159; `HitOnce` at line 168 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Colliders are where the overlap pass put them at the end of the last frame. An
  entity despawned since is still named: ask with `Query::get`, never unwrap.
- `ray_colliders`, `hits_in_ball` and `hits_in_capsule` do not look at the level: a
  target behind a wall is still met. `first_hit` and `aimed_at` do.
- Not yet: the surface type (stone, grass, wood) of a level hit.
- [`HitStats`](../reference.md#hitstats) counts the questions and the shapes tested.

## Guide and reference

- Guide: [Collision: 3b. Hit queries](../collision.md#3b-hit-queries-shots-aiming-and-swings),
  [A swept blade](../collision.md#a-swept-blade)
- Reference: [Hit queries](../reference.md#hit-queries),
  [`HitFilter`](../reference.md#hitfilter), [`ColliderHit`](../reference.md#colliderhit),
  [`FirstHit`](../reference.md#firsthit), [`HitOnce`](../reference.md#hitonce)
- Related features: [Colliders and layers](colliders.md), [Rays](rays.md),
  [Aim assist](aim-assist.md), [World to screen and screen to world](screen-points.md)
