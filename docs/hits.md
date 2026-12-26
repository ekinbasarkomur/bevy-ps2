# Hits: hit areas, damage and projectiles

A blade that cuts, a fist, a thrown ball, a bullet: each is something that carries
**damage** and meets a **target**. This page shows how to build all of them from
components. You put a component on an entity and set its numbers; the engine does the
work each frame and tells you what happened with messages. You do not ask hit queries
yourself and you do not count who was hit.

Nothing on this page has been run on a console yet. It is built and checked on a PC and
in the browser, and it compiles and links for the console
([console-todo/hits.md](../console-todo/hits.md) lists what to measure there).

| You want | Put this on an entity | The engine answers with |
|---|---|---|
| Something that can be hurt | [`Health`](reference.md#health) and a [`Collider`](reference.md#collider) | messages `Hurt`, `Died` |
| A blade, fist or foot that hurts | [`Hitbox`](reference.md#hitbox) (and a [`HitboxWindow`](reference.md#hitboxwindow)) | message `HitLanded` |
| A ball or an arrow that flies | [`Projectile`](reference.md#projectile), or a [`Launch`](reference.md#launch) on the muzzle | `HitLanded`, `ProjectileStopped` |
| A bullet that arrives at once | [`Shoot`](reference.md#shoot) on the muzzle | `HitLanded`, `Shot` |
| What is under the crosshair | [`AimProbe`](reference.md#aimprobe) on the camera | the component `Aimed` |

The two examples are `examples/hitboxes` (a figure whose blade hurts only during the cut
of its attack animation) and `examples/projectiles` (six lanes of balls and shots). Both
check themselves: `./x pc hitboxes --release --test`.

If you have not met colliders and layers yet, read
[Collision, section 3](collision.md#3-colliders-and-layers) first: a target's shape is
its `Collider`.

## 1. Health and damage

A target is an entity with a `Collider` (its shape) and, if it can be worn down, a
`Health`:

```rust
use bevy_ps2::{Collider, Health};

const ENEMY: u16 = 2; // a layer: one bit per kind of thing, your choice

commands.spawn((
    Health::new(30.0),
    Collider::sphere(0.5).with_layers(ENEMY, 0),
    Transform::from_xyz(0.0, 1.0, -4.0),
));
```

Whatever hits carries a `Damage`: how much, of which kind, and how hard it pushes.

```rust
use bevy_ps2::Damage;

const BLADE: u8 = 1; // a kind: a number you give meaning to
const SLASH: Damage = Damage::new(10.0).of_kind(BLADE).with_knock(3.0);
```

When something meets the target, three things happen in this order:

1. A **`HitLanded`** message is sent: who attacked, who was hit, the damage, the point
   and the direction the surface faces there. It is sent for every target, with or
   without `Health`.
2. If the target has `Health`, the damage's amount is taken from `health.now`, and a
   **`Hurt`** message says how much is left.
3. If that brought it to zero, a **`Died`** message is sent, once.

The engine does not despawn the dead and does not push anything: what a hit looks and
sounds like is the game's.

```rust
use bevy_ps2::{Died, Hurt};

fn react(mut hurt: MessageReader<Hurt>, mut died: MessageReader<Died>, mut commands: Commands) {
    for hurt in hurt.read() {
        // flash it, play a sound, start a "hit" animation; `hurt.damage.knock` is the push
    }
    for died in died.read() {
        commands.entity(died.entity).despawn();
    }
}
```

### A time without harm after a hit

```rust
Health::new(100.0).invulnerable_for(0.5)
```

After a hit that counts, no other counts for half a second. The hits still *land* (you
get `HitLanded`, for the clang of a blade on armour), they do not *hurt* (no `Hurt`).
`health.safe` is the time left; set it yourself for a dodge or a fresh spawn:
`health.safe = 0.4;`.

`health.take(amount)` takes health the same way for harm that is no hit (a fall), and
`health.heal(amount)` gives it back. `health.fraction()` is what is left from 0 to 1,
for a [`Bar`](reference.md#bar).

## 2. Who can hurt whom

Three things decide, from coarse to fine.

**Layers.** Every hitbox, projectile and shot has a `filter`
([`HitFilter`](reference.md#hitfilter)): the layers it sees. A player's blade with
`HitFilter::mask(ENEMY)` passes through crates and friends as if they were not there.
Triggers are never hit unless the filter says `.with_triggers()`.

**The owner.** Name who attacks with `.owned_by(player)`. The owner is never hit by its
own blade or ball, and `HitLanded::attacker` names it.

**Teams.** `Team(n)` on the attacker and on the target: the same number, no hit. Use it
when layers are not enough (two players on one side whose shots must pass each other).

```rust
commands.spawn((Team(1), Health::new(50.0), Collider::sphere(0.5).with_layers(PLAYER, 0), /* ... */));
```

### Parts of a body

A collider can stand for a part of something. `Hurtbox::of(enemy)` on a child with its
own `Collider` passes its hits to `enemy`, with the damage scaled:

```rust
commands.spawn((
    Hurtbox::of(enemy).scaled(2.0),                 // the head: twice the damage
    Collider::sphere(0.2).with_layers(ENEMY, 0),
    Transform::from_xyz(0.0, 1.6, 0.0),
    ChildOf(enemy),
));
```

All parts of one owner are one target: a blade that passes through the body and the
head hits once in a swing.

## 3. A hit area on a blade

A `Hitbox` is an invisible shape on an entity. It follows that entity wherever it goes,
so put it on the thing that swings: the blade, a child of the hand bone, or the
character itself with the shape out in front.

```rust
use bevy_ps2::{Hitbox, HitFilter};

// A child of the blade: a capsule from hilt to tip in the blade's own space.
commands.spawn((
    Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * 1.2, 0.08, SLASH)
        .with_filter(HitFilter::mask(ENEMY))
        .owned_by(player),
    Transform::IDENTITY,
    ChildOf(blade),
));
```

| Shape | For |
|---|---|
| `Hitbox::capsule(a, b, radius, damage)` | a blade from hilt to tip, a leg from knee to foot |
| `Hitbox::ball(centre, radius, damage)` | a fist, a blast |
| `Hitbox::cuboid(centre, half, damage)` | a wide shove, a stomp; it turns with the entity |

It does nothing until `active` is true. While it is on:

- every collider its filter sees that the shape touches is hit;
- **each target is hit once**, however many frames the blade is inside it;
- switching it off and on again starts a new swing, and the same targets can be hit
  again.

To hit with a different strength, change `hitbox.damage` when the attack begins. A
character can have several hit areas (two blades, a kick), each on its own entity.

### A fast swing does not pass through things

At 60 frames a second a quick cut turns the blade 30 degrees or more between two
frames. A thin target can stand in that gap and never be inside the blade on any frame.
So the hit area is **swept**: when it has moved further than its own thickness, the
engine also tests the paths of its two ends and up to four shapes between where it was
and where it is now.

`examples/hitboxes` shows the difference: a blade that turns 50 degrees a frame, a post
4 centimetres wide in its way, and two hit areas on the blade. The swept one hits the
post. The one with `.with_sweep(0)` does not.

The in-between shapes run straight from the old place to the new. For a blade that
turns, that is the chord of its arc, not the arc: at more than about 60 degrees a
frame, something near the tip can be missed. `.with_sweep(8)` tests more shapes; it
does not bend the path.

## 4. On only during the cut

An attack animation has a wind-up, the cut and a follow-through. Only the cut should
hurt. A `HitboxWindow` beside the `Hitbox` switches it on and off for you.

### By animation events

Mark the two moments in the attack's animation. In Blender they are custom properties
on any object of the character (see
[Models: animation events](models.md#4-animation-events)):

| Property | Value |
|---|---|
| `Event.Slash.hit_on` | `0.10` (seconds into the animation "Slash") |
| `Event.Slash.hit_off` | `0.30` |

Use the same two names in every attack animation. Then:

```rust
commands.spawn((
    Hitbox::capsule(/* ... */),
    HitboxWindow::events("hit_on", "hit_off"),
    Transform::IDENTITY,
    ChildOf(blade),
));
// The character's root needs `AnimationEvents::default()` beside its `AnimationPlayer`.
```

To attack, the game only plays the animation. The window listens to the animation
events of the entity it is on and of every entity above it, so a hit area somewhere
under the character's root hears the root's animation player.
`.of_player(entity)` names another one.

### By time

Without an animation, or for a simple punch:

```rust
commands.spawn((Hitbox::ball(Vec3::NEG_Z, 0.4, PUNCH), HitboxWindow::time(0.1, 0.25), /* ... */));

// when the punch begins:
window.start();
```

The hit area is on from 0.1 to 0.25 seconds after `start()`. `window.cancel()` ends it
early (the attacker was hit).

## 5. Projectiles

A `Projectile` is a ball that flies by itself. Give it a velocity and a `Transform`:

```rust
use bevy_ps2::{OnHit, Projectile};

commands.spawn((
    Projectile::new(direction * 30.0, Damage::new(8.0))
        .with_radius(0.1)
        .with_gravity(9.8)
        .with_filter(HitFilter::mask(ENEMY))
        .owned_by(player),
    Mesh3d::new(ball, Color(250, 220, 90)),
    Transform::from_translation(muzzle),
));
```

Each frame gravity pulls it, it moves, and the whole stretch it moved is tested as a
ball that slides along it. It cannot pass through a thin wall or a small target between
two frames, however fast it is.

| Setting | Default | |
|---|---|---|
| `velocity` | | metres a second |
| `gravity` | 0 | metres a second each second, downwards |
| `radius` | 0 | the ball's size; 0 is a point |
| `life` | 5 | seconds until it ends by itself |
| `on_hit` | `OnHit::Stop` | what it does at a target, below |
| `despawn` | true | off (`.kept()`): it stays where it stopped, an arrow in a wall |
| `turn` | false | on (`.turned()`): the entity looks along its flight |

| `on_hit` | |
|---|---|
| `OnHit::Stop` | hits the first target and ends there |
| `OnHit::Pierce(n)` | goes through `n` targets, hitting each once, and ends at the next |
| `OnHit::Bounce(keep)` | hits and bounces, off targets and off the level, keeping `keep` of its speed; it ends when it lies still or its time is up |

The level always stops it (or bounces it). When it ends, a `ProjectileStopped` message
says where and why (`StoppedBy::Target(entity)`, `Level` or `Time`): the place for a
puff of dust or a mark on the wall.

The projectile's `Transform` is its place in the world. Do not make it a child of
something that moves.

### Firing from a muzzle

Rather than work out the place and direction yourself, put a `Launch` on the muzzle (any
entity: the gun's tip, a hand, the character):

```rust
use bevy_ps2::Launch;

if fire {
    let round = Projectile::new(Vec3::ZERO, Damage::new(5.0)).with_radius(0.1);
    commands.entity(muzzle).insert(Launch::new(round, 40.0));
}
```

After the frame's `Update` one projectile leaves from the muzzle along its forward
(−z) at 40 metres a second, and the `Launch` is taken off again. `.towards(direction)`
fires another way (at the point an `AimProbe` found), `.from(point)` from another point
of the muzzle's own space. The muzzle is the owner unless the round names one.

### A magazine: no spawning in play

Spawning an entity for every shot is work a console game avoids. A `Magazine` on the
muzzle holds rounds made once:

```rust
use bevy_ps2::Magazine;

let rounds = (0..8).map(|_| commands.spawn((Mesh3d::new(ball, GOLD), Transform::IDENTITY)).id());
commands.entity(muzzle).insert(Magazine::new(rounds));
```

Each `Launch` now takes the next round, moves it to the muzzle and sends it off. A
round that is not flying is hidden. When all are in flight, the oldest is taken again.

## 6. Shots that arrive at once

A bullet too fast to see is a line, not a ball. `Shoot` on the muzzle:

```rust
use bevy_ps2::Shoot;

if fire {
    commands.entity(muzzle).insert(Shoot::new(Damage::new(20.0), 80.0).with_filter(HitFilter::mask(ENEMY)));
}
```

After the frame's `Update` the first thing on the line is found, 80 metres at most: the
level, or a collider the filter sees. A target gets `HitLanded`. A **`Shot`** message
says where the line ran and what it met, for a tracer or a spark on the wall. The
`Shoot` is taken off again.

### What is under the crosshair

`AimProbe` on the camera writes what is under the middle of the screen into `Aimed`,
every frame:

```rust
commands.spawn((
    Camera3d::default(),
    AimProbe { reach: 80.0, filter: HitFilter::mask(ENEMY).skipping(player) },
    Transform::IDENTITY,
));

fn crosshair(aimed: Query<&Aimed>, mut quads: Query<&mut Quad, With<Crosshair>>) {
    let on_target = aimed.single().is_ok_and(|aimed| aimed.entity().is_some());
    // colour the crosshair
}
```

In a third-person game, fire from the gun *towards* that point, so that what stands
between the gun and the target is not missed:

```rust
let towards = aimed.point().map(|point| point - gun.translation());
commands.entity(muzzle).insert(Shoot { direction: towards, ..Shoot::new(BULLET, 80.0) });
```

## 7. Walls: which level

Projectiles, shots and the aim probe stop at the level's collision. They find it by
themselves when the level was loaded through [`Levels`](levels.md). For a level made in
code, or loaded another way, say which one with `InLevel` on the muzzle, the projectile
or the camera:

```rust
let level = scenes.add_collision(Collision::from_triangles(triangles));
commands.entity(muzzle).insert(InLevel(level));
```

A `Launch` hands its muzzle's `InLevel` on to the projectile. With neither, only
colliders are met.

A `Hitbox` does not look at walls: a blade cuts what it reaches.

## 8. Reading the messages

| Message | Sent when | Fields |
|---|---|---|
| `HitLanded` | a hit area, projectile or shot met a target | `attacker`, `source`, `target`, `collider`, `damage`, `point`, `normal` |
| `Hurt` | a hit lowered a `Health` | `target`, `attacker`, `damage`, `left` |
| `Died` | a `Health` reached zero | `entity`, `by` |
| `ProjectileStopped` | a projectile ended | `projectile`, `by`, `at`, `normal` |
| `Shot` | a `Shoot` was fired | `shooter`, `from`, `to`, `hit` |

They are written after the game's `Update`, so a system in `Update` reads them the
frame after. An entity a message names may be gone by then: ask with `Query::get`.

A game can write `HitLanded` itself (a trap, an explosion that found its targets with
[`hits_in_ball`](collision.md#3b-hit-queries-shots-aiming-and-swings)); `Health` takes
it like any other.

**One line you may need.** A game that uses none of this has no code for it, the
messages included: each message is registered the first time a component that sends it
appears. A system with a `MessageReader` for one of them must not run before that. If
yours can (it reads `ProjectileStopped` from the first frame, and the first projectile
is fired later), register the message yourself:

```rust
app.add_message::<ProjectileStopped>().add_message::<Shot>();
```

`HitLanded`, `Hurt` and `Died` come with the first `Health`; `HitLanded` also with the
first `Hitbox`, `Projectile` or `Shoot`; `ProjectileStopped` with the first
`Projectile`; `Shot` with the first `Shoot`.

## 9. When things happen in a frame

1. The game's `Update`: it starts attacks, inserts `Launch` and `Shoot`.
2. Windows switch hit areas on and off; projectiles fly and send their hits.
3. Every entity's place in the world is worked out.
4. Hit areas are tested where they now are; `Launch` and `Shoot` fire; the aim probe
   looks.
5. `Health` takes the frame's hits and sends `Hurt` and `Died`.

So a cut that reaches a target this frame lowers its health this frame, and the game
sees the messages in the next frame's `Update`.

Targets are tested where they stood at the end of the frame before (the same rule as
all [hit queries](collision.md#3b-hit-queries-shots-aiming-and-swings)).

## 10. Seeing the shapes

With the `debug` feature and `DebugPlugin` (see [Debugging](debugging.md)):

```rust
app.add_systems(Update, bevy_ps2::draw_hit_areas);
```

draws every hit area (red while it is on, grey while off) and every projectile in
flight. `debug.hitbox(&hitbox, &global_transform, color)` and
`debug.projectile(&projectile, at, color)` draw one.

## 11. From Blender

The same components can come from custom properties on a Blender object, with no code
for each object. The game says once which property becomes which component
([Your own properties as components](BLENDER.md#your-own-properties-as-components)):

```rust
App::new()
    .add_plugins(Ps2Plugin)
    .property::<Health>("Health")
    .property::<Team>("Team")
    .property::<Hitbox>("Hitbox")
    .property::<HitboxWindow>("HitboxWindow")
```

| Property on the object | Becomes |
|---|---|
| `Health = 30` (and `Invulnerable = 0.5`) | `Health::new(30.0).invulnerable_for(0.5)` |
| `Team = 1` | `Team(1)` |
| `Hitbox = 0.08` on an empty under the blade or a bone, with `HitLength = 1.2`, `Damage = 10`, `DamageKind = 1`, `Knock = 3`, `Mask = 2` | a capsule `Hitbox` of that radius from the empty 1.2 m along its −z (Blender's +Y), with that `Damage`, hitting colliders of layer 2; switched off. Without `HitLength` a ball; without `Damage` 1; without `Mask` every layer |
| `HitboxWindow` = on, beside `Hitbox` | `HitboxWindow::events("hit_on", "hit_off")`. Text instead of on names the event that switches it on; `HitboxWindowOff` names the other |
| `Event.<animation>.hit_on`, `Event.<animation>.hit_off` | animation events, read by the converter with no registering |

A property only makes the component when the game has registered it; a game that
registers none has none of that code. What properties do not give: the entity still
needs a `Collider` for its `Health` to be hit (a `Trigger` property makes a trigger,
which hits do not see: add the collider in code), and the hit area's `owner` is not
set (its own entity attacks; give it a `Team`, or set `owner` in code).

**Not yet from a property:** `Hurtbox` (it names another entity, its owner),
`Projectile`, `Launch`, `Magazine`, `Shoot` and `AimProbe` (a game puts these on in
code when it fires). A box-shaped `Hitbox` and a timed `HitboxWindow` are made in code
too.

## 12. A game's attack table

A game with several attacks keeps its numbers in a table and sets the hit area from it
when an attack begins. The engine does the rest.

```rust
struct Attack { animation: &'static str, damage: Damage }

const ATTACKS: [Attack; 3] = [
    Attack { animation: "Slash",  damage: Damage::new(10.0).with_knock(2.0) },
    Attack { animation: "Thrust", damage: Damage::new(16.0).with_knock(4.0) },
    Attack { animation: "Spin",   damage: Damage::new(8.0).with_knock(6.0) },
];

fn begin_attack(attack: &Attack, scene: SceneId, scenes: &Scenes,
                player: &mut AnimationPlayer, blade: &mut Hitbox) {
    blade.damage = attack.damage;
    if let Some(number) = scenes.animation(scene, attack.animation) {
        player.play(number);
        player.repeat = false;
    }
    // `hit_on` and `hit_off` in each animation switch the blade's hit area.
}
```

## 13. Costs and limits

- **A game without these components has none of this code.** Measured: `hello`,
  `quads` and `rally` are the same size with and without the modules, within the size
  guard's margin.
- **Nothing is allocated each frame.** A hit area remembers whom its swing has hit in
  a list that grows only when a swing hits more targets than any before it. A `Launch`
  without a `Magazine` spawns an entity; with one it does not.
- **A hit area costs** one capsule question when it is still, and up to `sweep + 3`
  (7 by default) on a frame it moved further than its thickness. Each question looks
  only at the colliders whose boxes it crosses ([`HitStats`](reference.md#hitstats)
  counts them).
- **A projectile costs** one ball sweep through the level and one through the
  colliders each frame; a fast one crosses more of the level's cells
  ([Collision: sweeps](collision.md#2b-sweeps-things-that-move)).
- A piercing projectile remembers the last four targets it went through.
- A box hit area between two frames is tested as a ball that fits inside it, along the
  path of its middle.
- A shot that meets a collider of its own team stops there without a hit. Give friends
  a layer the shot does not see if it should pass them.
- Colliders are balls and boxes in line with the world's axes
  ([Collision, section 3](collision.md#3-colliders-and-layers)).
