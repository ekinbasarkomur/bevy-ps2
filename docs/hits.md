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
| A sound, sparks, a blink or a push when it is hit; gone after it dies | [`SoundOnHit`](reference.md#soundonhit), [`BurstOnHit`](reference.md#burstonhit), [`FlashOnHit`](reference.md#flashonhit), [`KnockOnHit`](reference.md#knockonhit), [`DespawnOnDeath`](reference.md#despawnondeath) | nothing to read: [section 14](#14-reactions-sounds-sparks-and-clean-up-by-component) |

The two examples are `examples/hitboxes` (a figure whose blade hurts only during the cut
of its attack animation) and `examples/projectiles` (six lanes of balls and shots). Both
check themselves: `./x pc hitboxes --release --test`. A third, `examples/reactions`, is
for [section 14](#14-reactions-sounds-sparks-and-clean-up-by-component): what things do
when they are hit.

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
3. If that brought it to zero, a **`Died`** message is sent, once for that death.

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
for a [`Bar`](reference.md#bar). (`take` called by the game sends no messages: they
come from hits. If a fall can kill, look at `health.is_dead()` after it.)

### Standing up again: `revive` and `reset`

The engine does not despawn the dead, so a death need not be the end: a player goes
back to the checkpoint, a boss has a second phase, a round starts again. Two calls on
the `Health` say so in words:

```rust
if revive {
    // With all its health, and safe for its half second as after a hit. It
    // says whether it was dead: the living are left as they are.
    let whole = health.max;
    let stood_up = health.revive(whole);
    story.revive_said.push(stood_up);
}
if reset {
    // As new: whole, and no safe time running.
    health.reset();
}
```

That is the phoenix of `examples/hitboxes`: a ball a trap strikes (the trap is a
`HitLanded` the game writes itself). The first strike kills it; the game stands it up;
a strike half a second later falls in its safe time; a third kills it again.

- **`health.revive(amount)`** gives the dead `amount` of health (never more than
  `max`) and starts the safe time (`invulnerable_for`), exactly as a hit that counts
  does. So whatever killed it, still swinging or still burning in that spot, cannot
  kill it again in the same breath. It answers `true` if the entity was dead. On the
  living it does nothing and answers `false`: call it without asking first. In the
  example it is called twice, five frames apart, and answers `true`, then `false`.
- **`health.reset()`** makes it as new, dead or not: whole, and with no safe time
  running. For a round that starts again.
- **The messages follow the health, not the calls.** `Died` was sent when it died;
  nothing more is owed for that death. When `now` reaches zero again, `Died` is sent
  again: the phoenix's two deaths are heard in frames 41 and 121, one frame after the
  strikes of frames 40 and 120, and never in between.

**Hearing of it: `TellRevived` and `Revived`.** A game that wants a message for the
standing up asks for it with a component beside the health:

```rust
commands.spawn((
    Phoenix,
    Health::new(PHOENIX_HEALTH).invulnerable_for(PHOENIX_SAFE),
    TellRevived::default(),
    Mesh3d::new(ball, Color(250, 160, 60)),
    Transform::from_translation(PHOENIX),
));
```

```rust
for back in revived.read() {
    if Some(back.entity) == bird {
        story.phoenix_revived.push(stats.frame);
    }
}
```

`Revived { entity }` is sent once for each death that is now over, however the health
came back (`revive`, `reset`, `heal`, or a `now` the game wrote). It is sent after
`Update`, before that frame's hits are taken, so a system in `Update` reads it the
frame after the call: the phoenix is revived in frame 70 and reset in frame 160, and
its `Revived` is read in frames 71 and 161. Only entities with a `TellRevived` are
watched: without one the engine does not even remember who has died, and a game that
does not ask pays nothing.

**Try changing** (each row was tried in `examples/hitboxes`):

| Change | What the run says |
|---|---|
| `health.heal(whole)` in place of `health.revive(whole)` | It stands up without a safe time. The strike of frame 80 kills it again: deaths heard in frames 41 and 81, not 41 and 121. Two checks fail |
| `Health::new(PHOENIX_HEALTH)` without `.invulnerable_for(PHOENIX_SAFE)` | The same: `revive` starts the health's own safe time, and it has none. Deaths in frames 41 and 81. Three checks fail |
| `health.revive(whole * 0.5)` | It stands up with 5 of its 10. Still safe from the strike of frame 80, still killed by the third. One check fails (the one that expects 10) |
| Take `TellRevived::default()` off the phoenix | The game stops in its first frame: `Message not initialized`. The system that reads `Revived` runs, and nothing has made the message known. With `app.add_message::<Revived>()` it would run and hear nothing |

**Common mistakes.**

- *Reviving with `health.now = health.max`.* It works, and `Died` will be sent again
  next time, but no safe time starts: if the blade that killed it is still in it, it
  dies again in the same frame or the next.
- *Reviving a `Health` without `invulnerable_for`.* The safe time `revive` starts is
  the component's own; at 0 there is none. Give the health one, or set `health.safe`
  after the call.
- *Waiting for `Revived` without a `TellRevived` on the entity.* Nothing is sent for
  it. And the message is made known when the first `TellRevived` is added: a system
  with a `MessageReader<Revived>` that runs before that stops the game ("Message not
  initialized"). If the entity arrives later (with a level), add
  `app.add_message::<Revived>()` too.
- *Expecting a reaction to undo itself.* `DespawnOnDeath` removes the entity; there is
  nothing left to revive. A game that revives keeps its dead (no `DespawnOnDeath`, or
  a long enough delay).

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
5. `Health` takes the frame's hits and sends `Hurt` and `Died`. (Just before, for
   entities with a `TellRevived`: `Revived` for the dead that have health again.)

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

Four more, for what the table above leaves out:

| Property on the object | Becomes |
|---|---|
| `HitHalf = 0.5, 1, 0.25` beside `Hitbox` | a box-shaped `Hitbox` reaching that far each way from the empty (`Hitbox::cuboid`); the radius and `HitLength` are then not used |
| `HitboxTo = 0.3` (and `HitboxFrom = 0.1`) beside `HitboxWindow` | `HitboxWindow::time(0.1, 0.3)`: on for that stretch after each `start()`, whatever the animation says |
| `HitOwner = Guard` beside `Hitbox`, with `app.property_in_scene::<Hitbox>("Hitbox")` **instead of** `app.property` | the same `Hitbox`, `.owned_by(guard)`: the guard is never hit by its own blade |
| `Hurtbox = Guard` (and `HurtScale = 2`) on a part with its own collider, with `app.property_in_scene::<Hurtbox>("Hurtbox")` | `Hurtbox::of(guard).scaled(2.0)`: a hit on the head is a hit on the guard, twice as hard |

The last two name another object, so they are registered with `property_in_scene`: the
name is looked up once every object of the scene exists
([Properties that name other things](workflow/scene-rules.md)). A name no object has
prints `Hurtbox: there is no object called 'Gaurd'` and gives no component (for
`HitOwner`, a hit area with no owner).

**Not from a property:** `Projectile`, `Launch`, `Magazine`, `Shoot` and `AimProbe` (a
game puts these on in code when it fires).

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

## 14. Reactions: sounds, sparks and clean-up by component

A hit is rarely only a number going down. The target makes a noise, sparks fly from
where the blade met it, it blinks white, it is pushed back, and when it dies it is gone
a moment later. Each of these could be a system of yours that reads `HitLanded` or
`Died`. For the common ones you do not have to write it: put a **reaction** component
on the thing and set its numbers.

```rust
commands.spawn((
    Health::new(30.0),
    Collider::sphere(0.5).with_layers(ENEMY, 0),
    Mesh3d::new(ball, Color(200, 70, 70)),
    Transform::from_xyz(0.0, 1.0, -4.0),
    // What it does when it is hit:
    SoundOnHit::new(Cue::new(sounds.thud).with_pitch_spread(0.15)),
    BurstOnHit::new(sparks, 8),
    FlashOnHit::new(Color(255, 255, 255), 0.1),
    KnockOnHit::new(1.0),
    // And when it dies:
    SoundOnDeath::new(sounds.groan),
    BurstOnDeath::new(smoke, 12),
    DespawnOnDeath::after(0.5),
));
```

No system of the game is involved. `examples/reactions` is this, with checks:

```sh
./x pc reactions --run        # Square swings the blade, Cross fires
./x pc reactions --release --test
```

![The example at the moment of the third cut: the front dummy and its hat are white, sparks fly from the point the blade met it, and the walker's foot has just puffed dust](images/reactions.png)

*`examples/reactions` in the frame after the blade's third cut (the web build). The
front dummy and its hat blink white and sparks leave the point of the hit; the red
line is the blade's hit area, drawn by the `debug` feature. In front the walker, whose
steps sound and raise dust; left the post that chimes; right the muzzle and the dummy
its ball pushes.*

| Component | When | What it does |
|---|---|---|
| [`SoundOnHit`](reference.md#soundonhit) | a `HitLanded` on the entity (or one it landed) | plays a sound |
| [`SoundOnDeath`](reference.md#soundondeath) | its `Died` | plays a sound |
| [`SoundOnEvent`](reference.md#soundonevent) | an event of its animation, by name | plays a sound: a footstep, a swish |
| [`SoundOnEnter`](reference.md#soundonenter) | something begins to overlap its collider | plays a sound: a chime, a splash |
| [`BurstOnHit`](reference.md#burstonhit) | a `HitLanded` on the entity | particles from the point of the hit, off the surface |
| [`BurstOnEvent`](reference.md#burstonevent) | an event of its animation, by name | particles where it is, or at a foot |
| [`BurstOnDeath`](reference.md#burstondeath) | its `Died` | particles where it stands |
| [`FlashOnHit`](reference.md#flashonhit) | a `HitLanded` on the entity | another colour for a moment |
| [`KnockOnHit`](reference.md#knockonhit) | a `HitLanded` on the entity | pushed by the damage's `knock` |
| [`DespawnOnDeath`](reference.md#despawnondeath) | its `Died` | despawned some seconds later |
| [`DespawnWhenFinished`](reference.md#despawnwhenfinished) | a one-shot sound, burst, sprite animation or `Delay` beside it is over | despawned |

Each kind is its own job, put on the list when the first such component appears. A game
that uses `SoundOnHit` and nothing else has the code of `SoundOnHit` and nothing else.

### Sounds: a `Cue`

A reaction's sound is a [`Cue`](reference.md#cue): the sound and how it is played. A
plain `SoundId` works wherever a cue is asked for (full volume, as recorded).

```rust
let step = Cue::new(sounds.step)
    .with_volume(170)          // 0..=255
    .with_pitch_spread(0.1)    // each playing up to 10 % lower or higher
    .in_group(Group::Effects); // the volume control it obeys
```

`pitch_spread` is what keeps ten footsteps from being the same sound ten times. The
differences come from a sequence of the reaction's own, the same in every run: a game's
`Rng` is not touched.

Every sound component counts in `played` how many times it has played. A sound that
found no free voice (see [Audio](audio.md#voices-changing-a-sound-while-it-plays)) is
not counted.

### Which hits: `HitWhen`

`SoundOnHit`, `BurstOnHit`, `FlashOnHit` and `KnockOnHit` answer every hit on their
entity unless told otherwise with `.when(...)`:

```rust
const FIRE: u8 = 1; // the game's own number, as in `Damage::of_kind`

// Sizzles only for fire.
SoundOnHit::new(sounds.sizzle).when(HitWhen::ANY.of_kind(FIRE))
// Sparks only for a hard blow.
BurstOnHit::new(sparks, 8).when(HitWhen::ANY.at_least(20.0))
// On the blade: rings for every hit the blade lands.
SoundOnHit::new(sounds.ring).when(HitWhen::ANY.as_attacker())
```

- `of_kind(kind)`: only damage of that [`kind`](#1-health-and-damage).
- `at_least(amount)`: only damage of that amount or more (after a hurtbox's scale).
- `as_attacker()`: the hits this entity lands, not those it takes. It matches when the
  entity is the hit's `attacker` or its `source`, so it can sit on the character or on
  the blade's hit area.

A reaction answers a hit that **landed**, whether or not it hurt: a target that is
[safe for a moment](#a-time-without-harm-after-a-hit) still thuds and sparks. For a
reaction only to what hurt, read `Hurt` in a system of your own.

### Sparks from the point of the hit

A burst needs an [`Emitter`](effects.md#particles) to hold its particles. Make one
entity for each *kind* of effect, once, and hand its `Entity` to everything that should
burst it:

```rust
let mut sparks = Emitter::new_3d(96); // room for a dozen bursts of 8 at once
sparks.rate = 0.0;                    // only bursts
sparks.velocity = Vec3::Y * 3.0;      // along its own +y
sparks.spread = Spread::Cone(50.0);
sparks.lifetime = (0.4, 0.5);
sparks.gravity = Vec3::Y * -4.0;
sparks.color(Color(255, 230, 120), Color(200, 60, 30));
let sparks = commands.spawn(sparks).id();

commands.entity(enemy).insert(BurstOnHit::new(sparks, 8));
commands.entity(crate_).insert(BurstOnHit::new(sparks, 4));
```

At a hit the reaction starts `count` particles **at the hit's point**, with the
emitter's settings turned so that its +y points along the hit's normal: away from the
surface, towards what hit it. Where the emitter's own entity stands does not matter.
Nothing is spawned and nothing is allocated for a hit; when the emitter is full, the
rest of a burst is left out.

- `.upright()` leaves the settings as they are (smoke that always rises).
- The emitter must not be `local` (its particles would be placed from the emitter's
  entity).
- The same call is there for a burst of your own:
  [`burst_at(&mut emitter, count, point, Some(direction))`](reference.md#burst_at).

`BurstOnDeath::new(smoke, 12).with_offset(Vec3::Y * 0.8)` bursts where the entity
stands, moved by the offset, upright.

### Footsteps and other moments of an animation

An animation's [events](models.md#4-animation-events) are named moments:
the frame a foot lands, the start of a swing. `SoundOnEvent` and `BurstOnEvent` answer
them by name, on the entity that has the `AnimationPlayer` (the root the scene was
spawned under). It needs `AnimationEvents` for its events to be sent at all.

```rust
commands.entity(hero).insert((
    AnimationEvents::default(),
    SoundOnEvent::new("StepL", step),
    BurstOnEvent::new("StepL", dust, 4).at(left_foot),
));
```

`.at(entity)` starts the dust at another entity's place: a foot, found with
`scenes.entity_named(&player, "FootL")`. Without it the burst starts where the figure's
root is.

The name is the event's, whichever animation it is in: `Step` in "Walk" and `Step` in
"Run" both play.

### Several reactions of one kind: `of`

An entity has one component of each type. For a second `SoundOnEvent` (the right foot),
or to make another entity react to this one's hits (a hat that blinks with its wearer,
a health bar that goes when its owner dies), put the reaction on another entity and
name whose it is with `.of(entity)`:

```rust
commands.spawn((
    SoundOnEvent::new("StepR", step).of(hero),
    BurstOnEvent::new("StepR", dust, 4).of(hero).at(right_foot),
    ChildOf(hero),
));
```

As a child it goes when the hero does. Every reaction except `DespawnWhenFinished` has
`of`.

### A flash

`FlashOnHit::new(colour, seconds)` shows the entity in `colour` for that long and then
puts back what was there. It changes the colour of the `Mesh3d` or `Quad`, or the tint
of the `Sprite`, **on its own entity**.

- The time is whole frames, at least one: 0.1 s is 6 frames at 60 a second.
- A hit during a flash starts the time again; the colour that comes back is the one
  from before the first.
- A figure spawned from a scene has its meshes on other entities (its objects). Put a
  `FlashOnHit::new(...).of(figure)` on each mesh that should blink.
- If the game sets the colour itself while a flash is on, the flash's end overwrites
  it. Call `flash.cancel()` first, or set it after `!flash.flashing()`.

### A push

`Damage::with_knock(4.0)` says how hard an attack pushes, in metres a second. Nothing
moves unless the target has a `KnockOnHit`:

```rust
commands.entity(dummy).insert(KnockOnHit::new(1.0)); // 1.0: as hard as the attack says
```

The push goes away from what hit (against the hit's normal), starts at `knock × scale`
metres a second and loses the share `drag` of its speed each second (8 unless set). It
carries about **speed ÷ drag** metres: a knock of 4 with the default drag, half a metre.

By default the reaction moves the entity's `Transform` itself, through anything in the
way. That is right for a dummy, a crate or an enemy on open ground. For something that
walks on a level with a [`Character`](collision.md#5-the-character-controller), let the
character's own walk carry it, so that walls stop it:

```rust
commands.entity(enemy).insert(KnockOnHit::new(1.0).carried());

fn walk(mut enemies: Query<(&mut Character, &mut Transform, &KnockOnHit)>, time: Res<Time>, /* the level */) {
    for (mut character, mut place, knock) in &mut enemies {
        // `walk` takes metres a second: the push is added to where it wants to go.
        place.translation = character.walk(level, place.translation, wish + knock.velocity, false, time.delta_secs());
    }
}
```

For a character the engine walks by a `MoveIntent` there is no walk of your own to add
it to: copy `knock.velocity` into a [`MovePush`](collision.md#a-velocity-on-top-movepush-and-a-hits-knock-back)
beside it, three lines, and the engine walks the character by it.

`knock.velocity` is the push now, zero when at rest. `as_attacker()` gives a recoil:
the one that hit is pushed the other way.

### Gone after dying, and things that remove themselves

The engine never despawns what dies: a game may want a death animation, a ragdoll, a
respawn. `DespawnOnDeath::after(seconds)` is the usual answer for everything else.

```rust
commands.entity(pot).insert((SoundOnDeath::new(sounds.crash), BurstOnDeath::new(shards, 10), DespawnOnDeath::after(0.0)));
```

With 0 it goes in the frame its death is answered, after its other reactions: the
sound and the burst above still happen. Children go with it. `.of(owner)` on another
entity removes that entity when `owner` dies.

`DespawnWhenFinished` is for things that play once:

```rust
// A sound where the pot broke, gone when it has played.
commands.spawn((SoundEmitter::new(sounds.crash, 20.0), DespawnWhenFinished::sound(), Transform::from_translation(at)));
// A shard that lies for three seconds.
commands.spawn((Mesh3d::new(shard, GREY), Delay::new(3.0), DespawnWhenFinished::delay(), Transform::from_translation(at)));
// An explosion drawn as a sprite animation that plays once.
commands.spawn((sprite, SpriteAnimation::new(sheet, 0, 7, 0.05).with_repeat(Repeat::Once), DespawnWhenFinished::sprite_animation()));
```

| Made with | Waits for |
|---|---|
| `DespawnWhenFinished::sound()` | a `SoundEmitter` that is not looped to have played |
| `DespawnWhenFinished::particles()` | an `Emitter` with no particle left and none to come (`Emitter::burst_once` does this by itself) |
| `DespawnWhenFinished::sprite_animation()` | a `SpriteAnimation` with `Repeat::Once` to reach its end |
| `DespawnWhenFinished::delay()` | a `Delay` to run out |

For a component of your own, implement [`Finishes`](reference.md#finishes) (one
method, `finished`) and use `DespawnWhenFinished::<Yours>::new()`.

### When reactions happen

Reactions run after the game's `Update` and before the steps of
[section 9](#9-when-things-happen-in-a-frame), and hear what was sent up to then. So a
hit of one frame is answered in the next: the same frame in which a system of yours in
`Update` would read the message. In that frame the sound starts, the sparks are drawn
and the flash shows. Animation events and their reactions are usually in the same
frame.

Among the reactions the two that despawn run last, so a thing's other reactions to its
death are not lost with it.

### What is not here

- **A reaction to `Hurt`** (only hits that lowered health), and **sounds with a
  place** (louder when near): the reactions play a sound as `Audio::play_with` does,
  in the middle. For a sound at a place, spawn a `SoundEmitter` with
  `DespawnWhenFinished::sound()` from a system that reads the message.
- **`DespawnWhenFinished` for a scene's `AnimationPlayer`**: a player does not know
  the length of its animation without the scene. Use `DespawnOnDeath::after(length)`
  or a `Delay`.
- **A push that stops at walls by itself**: see `carried()` above.
- **A flash for a whole figure with one component**: one `FlashOnHit` per mesh.

### From Blender

Two reactions can come from custom properties, once the game has registered them
([From Blender](#11-from-blender) above has the hit areas' and the health's):

```rust
app.property::<KnockOnHit>("KnockOnHit")
    .property::<DespawnOnDeath>("DespawnOnDeath");
```

| Property on the object | Becomes |
|---|---|
| `KnockOnHit = 1.0` (and `KnockDrag = 8`, `HitKind = 1`, `MinDamage = 5`) | `KnockOnHit::new(1.0).with_drag(8.0).when(HitWhen::ANY.of_kind(1).at_least(5.0))` |
| `DespawnOnDeath = 0.5` | `DespawnOnDeath::after(0.5)` |

The other reactions name something (a sound file, the object with the emitter) or
need the object's meshes, so they are registered with `property_in_scene`, which waits
until every object of the scene exists
([Properties that name other things](workflow/scene-rules.md)):

```rust
app.property_in_scene::<SoundOnHit>("SoundOnHit")
    .property_in_scene::<SoundOnDeath>("SoundOnDeath")
    .property_in_scene::<SoundOnEvent>("SoundOnEvent")
    .property_in_scene::<SoundOnEnter>("SoundOnEnter")
    .property_in_scene::<BurstOnHit>("BurstOnHit")
    .property_in_scene::<BurstOnDeath>("BurstOnDeath")
    .property_in_scene::<BurstOnEvent>("BurstOnEvent")
    .property_in_scene::<FlashOnHit>("FlashOnHit")
    .property::<DespawnWhenFinished<Emitter>>("DespawnWhenFinished");
```

| Property on the object | Becomes |
|---|---|
| `SoundOnHit = sounds/clang` (and `HitSoundVolume = 128`) | `SoundOnHit::new(Cue::new(clang).with_volume(128))`. The file is `assets/sounds/clang.wav`, loaded the first time an object names it and shared after that |
| `SoundOnDeath = sounds/crash` (and `DeathSoundVolume`) | `SoundOnDeath::new(crash)` |
| `SoundOnEvent = sounds/step` with `SoundEvent = step` (and `EventSoundVolume`) | `SoundOnEvent::new("step", step)`. Without `SoundEvent` there is no component |
| `SoundOnEnter = sounds/chime` (and `EnterSoundVolume`) | `SoundOnEnter::new(chime)` |
| `BurstOnHit = Sparks` (and `HitBurstCount = 12`) | `BurstOnHit::new(sparks, 12)`, where `sparks` is the entity of the object called `Sparks`, which has the `Emitter`. 8 particles unless set |
| `BurstOnDeath = Sparks` (and `DeathBurstCount`) | `BurstOnDeath::new(sparks, 8)` |
| `BurstOnEvent = Dust` with `BurstEvent = land` (and `EventBurstCount`) | `BurstOnEvent::new("land", dust, 8)`. Without `BurstEvent` there is no component |
| `FlashOnHit = 1, 0, 0` (and `FlashSeconds = 0.25`) | `FlashOnHit::new(Color(255, 0, 0), 0.25).of(object)` on **each mesh** of the object and of what is under it (a Blender object's meshes are its children): all of them flash at a hit on the object. 0.1 s unless set |
| `DespawnWhenFinished` = on | `DespawnWhenFinished::<Emitter>::new()`; register it with `SoundEmitter`, `SpriteAnimation` or `Delay` in place of `Emitter` for the others |

What happens when something is wrong: a sound file that is not there prints
`no sound could be loaded from 'sounds/clnag.wav'` once and gives no component (the
game runs without the sound); an emitter's name that no object has prints
`BurstOnHit: there is no object called 'Sparcs'`.

**Not from a property:** which hits a sound, a burst or a flash answers (`HitWhen`:
only `KnockOnHit` reads `HitKind` and `MinDamage`), a sound's pitch spread, and a
burst's offset: set those in code.

### What reactions cost

- A game without a reaction has none of this code (`hello`, `quads` and `rally` are
  the same size with and without the module, within the size guard's margin).
- A kind in use looks, each frame, at whether a message came. For each message it goes
  through that kind's components once: hits × reacting things, both small numbers.
- `FlashOnHit`, `KnockOnHit` and `DespawnOnDeath` also look at each of their
  components once a frame (is a flash on, is it moving, is it dying).
- Nothing is allocated for a reaction. A despawn is a command, as in any system.
- Not measured on a console: [console-todo/reactions.md](../console-todo/reactions.md).
