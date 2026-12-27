# Hits: hit areas, damage and projectiles

A blade that cuts, a fist, a thrown ball, a bullet: each is something that carries
**damage** and meets a **target**. This page shows how to build all of them from
components. You put a component on an entity and set its numbers; the engine does the
work each frame and tells you what happened with messages. You do not ask hit queries
yourself and you do not count who was hit.

**What a hit means is not the engine's.** The engine says who was touched, by what,
where and in which frame: the message `HitLanded`. That the target has health and loses
some, that it dies at zero, that a friend is spared, that a head counts double: those
are rules of your game. The examples take theirs from a small library beside the
engine, `rules` (`crates/rules`), and this page shows them where they belong, each
marked as the library's. [Rules are yours: health, damage and death](rules.md) teaches
the library, and how to write your own instead.

Nothing on this page has been run on a console yet. It is built and checked on a PC and
in the browser, and it compiles and links for the console
([console-todo/hits.md](../console-todo/hits.md) lists what to measure there).

| You want | Put this on an entity | The engine answers with |
|---|---|---|
| Something that can be hit | a [`Collider`](reference.md#collider) | message `HitLanded` for each hit on it |
| Something that can be hurt and die | the library's [`Health`](rules.md) beside the collider | the library's messages `Hurt`, `Died` |
| A blade, fist or foot that hurts | [`Hitbox`](reference.md#hitbox) (and a [`HitboxWindow`](reference.md#hitboxwindow)) | message `HitLanded` |
| A ball or an arrow that flies | [`Projectile`](reference.md#projectile), or a [`Launch`](reference.md#launch) on the muzzle | `HitLanded`, `ProjectileStopped` |
| A bullet that arrives at once | [`Shoot`](reference.md#shoot) on the muzzle | `HitLanded`, `Shot` |
| What is under the crosshair | [`AimProbe`](reference.md#aimprobe) on the camera | the component `Aimed` |
| A bomb, a burning blade, a rocket, a barrel: damage over an area | [`Blast`](reference.md#blast), or [`BlastOnHit`](reference.md#blastonhit) beside a hit area or projectile, or the library's [`BlastOnDeath`](rules-reference.md#blastondeath) | `HitLanded`, `BlastHit`, `Blasted`: [Blasts](blast.md) |
| Fire that hurts some things less | the library's [`Resistance`](rules-reference.md#resistance) on the target | nothing to read: [Kinds of damage](blast.md#kinds-of-damage) |
| A sound, sparks or a blink when it is hit | [`SoundOnHit`](reference.md#soundonhit), [`BurstOnHit`](reference.md#burstonhit), [`FlashOnHit`](reference.md#flashonhit) | nothing to read: [section 14](#14-reactions-sounds-sparks-and-clean-up-by-component) |
| A push when it is hit; a sound, smoke and gone after it dies | the library's [`KnockOnHit`](rules-reference.md#knockonhit), [`SoundOnDeath`](rules-reference.md#soundondeath), [`BurstOnDeath`](rules-reference.md#burstondeath), [`DespawnOnDeath`](rules-reference.md#despawnondeath) | nothing to read: [section 14](#14-reactions-sounds-sparks-and-clean-up-by-component) |

The two examples are `examples/hitboxes` (a figure whose blade hurts only during the cut
of its attack animation) and `examples/projectiles` (six lanes of balls and shots). Both
check themselves: `./x pc hitboxes --release --test`. A third, `examples/reactions`, is
for [section 14](#14-reactions-sounds-sparks-and-clean-up-by-component): what things do
when they are hit.

What a hit sets off round the point of contact (a burning sword that hurts more than
the blade touches, a rocket's burst) has a page of its own, with the kinds of damage:
[Blasts](blast.md). Its example is `examples/blast`.

If you have not met colliders and layers yet, read
[Collision, section 3](collision.md#3-colliders-and-layers) first: a target's shape is
its `Collider`.

## 1. Health and damage

A target is an entity with a `Collider`: its shape. That is all the engine needs to
hit it.

```rust
use bevy_ps2::Collider;

const ENEMY: u16 = 2; // a layer: one bit per kind of thing, your choice

commands.spawn((
    Collider::sphere(0.5).with_layers(ENEMY, 0),
    Transform::from_xyz(0.0, 1.0, -4.0),
));
```

Whatever hits carries a `Damage`: three numbers that the engine carries from the attack
to the message and gives no meaning to.

```rust
use bevy_ps2::Damage;

const SLASH: Damage = Damage::new(10.0).with_knock(3.0);
const BURN: Damage = Damage::new(4.0).of_kind(1);
```

- `amount`: how much. What it is taken from is your game's (health, a shield, a score).
- `kind`: a bare number, 0 unless `of_kind` says otherwise. Which number is fire is your
  game's to say; the library names three (`rules::kind::PHYSICAL` is 0, `kind::FIRE` is
  1, a game's own start at `kind::OWN`) and has a
  [`Resistance`](blast.md#kinds-of-damage) for targets that take more or less of one.
- `knock`: how hard it pushes, in metres a second. Nothing moves by it unless a rule of
  the game moves it ([A push](#a-push)).

When something meets the target, the engine sends one message, **`HitLanded`**: who
attacked, who was hit, the damage as the attack said it, the point and the direction
the surface faces there. It is sent for every target, whatever else the target has.
The engine takes nothing from anyone, despawns nothing and pushes nothing.

### Health, from the library

A game in which hits wear things down adds the library's health: one plugin, and a
`Health` on what can be hurt, as `examples/hitboxes` does:

```rust
use rules::{Died, Health, HealthPlugin, Hurt};

app.add_plugins(Ps2Plugin)
    .add_plugins(HealthPlugin);

commands.spawn((
    Health::new(30.0),
    Collider::sphere(0.5).with_layers(ENEMY, 0),
    Transform::from_xyz(0.0, 1.0, -4.0),
));
```

Then, for each `HitLanded` on something with a `Health`, in the frame it was sent:

1. the damage's amount is taken from `health.now`, and a **`Hurt`** message says how
   much is left;
2. if that brought it to zero, a **`Died`** message is sent, once.

Neither despawns the dead nor pushes anything: what a hit looks and sounds like is
again the game's.

```rust
use rules::{Died, Hurt};

fn react(mut hurt: MessageReader<Hurt>, mut died: MessageReader<Died>, mut commands: Commands) {
    for hurt in hurt.read() {
        // flash it, play a sound, start a "hit" animation; `hurt.damage.knock` is the push
    }
    for died in died.read() {
        commands.entity(died.entity).despawn();
    }
}
```

The whole rule is one short file, `crates/rules/src/health.rs`: a component and one
system that reads `HitLanded`. [Rules are yours](rules.md) walks through it, and
through writing another in its place.

### A time without harm after a hit

Also the library's `Health`:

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

**The gate.** For everything layers and owners cannot say, the engine asks the game.
A [`HitGate`](reference.md#hitgate) is a number and a function:

```rust
use bevy_ps2::HitGate;

fn foes(mine: u32, theirs: u32) -> bool {
    mine != theirs
}
commands.entity(guard).insert(HitGate { key: 2, sends: foes });
```

When the attacker (the `owner`, or the entity itself when it has none) and the target
both have a gate, the attacker's function is asked with the two keys *before* the hit
is made. `false`: there is no hit at all. No `HitLanded` is sent, a projectile flies on
through without using up a pierce, and a swing has not counted the target. Something
without a gate hits and is hit by anything its layers allow. The engine gives the
number no meaning; a game that puts no gate on anything has no code for it.

**Teams** are the library's use of the gate: `Team(n)` on the attacker and on the
target, and the same number is no hit. (`rules::Team` puts a `HitGate` beside itself,
with the team as the key and "the keys differ" as the function; it needs no plugin.)
Use it when layers are not enough: two players on one side whose shots must pass each
other. From `examples/projectiles`:

```rust
use rules::{Health, Team};

commands.spawn((Team(1), Health::new(50.0), Collider::sphere(0.5).with_layers(PLAYER, 0), /* ... */));
```

A system of your own that sends hits (a trap, a spell) asks the same questions with
the system parameter [`HitSides`](reference.md#hitsides): `sides.target_of(attacker,
collider)` is the entity the hit is on, or `None` when it is the attacker itself or the
gate refuses ([section 8](#8-reading-the-messages)).

### Parts of a body

A collider can stand for a part of something. `Hurtbox::of(enemy)` on a child with its
own `Collider` passes its hits to `enemy`: `HitLanded::target` is the enemy, and
`HitLanded::collider` the part that was met.

```rust
commands.spawn((
    Hurtbox::of(enemy),
    Collider::sphere(0.2).with_layers(ENEMY, 0),
    Transform::from_xyz(0.0, 1.6, 0.0),
    ChildOf(enemy),
));
```

That is geometry, and the engine's. How much a hit on that part is *worth* is a rule:
the library's `HurtScale` beside the `Hurtbox`, with `HurtScalePlugin` in the game.

```rust
use rules::{HurtScale, HurtScalePlugin};

app.add_plugins(HurtScalePlugin);

commands.spawn((
    Hurtbox::of(enemy),
    HurtScale(2.0),                                 // the head: twice the damage
    Collider::sphere(0.2).with_layers(ENEMY, 0),
    Transform::from_xyz(0.0, 1.6, 0.0),
    ChildOf(enemy),
));
```

The rule rewrites the amount in each `HitLanded` of the frame before health takes it.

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
| `HitLanded` | a hit area, projectile, shot or blast met a target | `attacker`, `source`, `target`, `collider`, `damage`, `point`, `normal` |
| `ProjectileStopped` | a projectile ended | `projectile`, `by`, `at`, `normal` |
| `Shot` | a `Shoot` was fired | `shooter`, `from`, `to`, `hit` |
| `Hurt` (the library's) | a hit lowered a `Health` | `target`, `attacker`, `damage`, `left` |
| `Died` (the library's) | a `Health` reached zero | `entity`, `by` |

They are written after the game's `Update`, so a system in `Update` reads them the
frame after. An entity a message names may be gone by then: ask with `Query::get`.

A game can write `HitLanded` itself (a trap, an explosion that found its targets with
[`hits_in_ball`](collision.md#3b-hit-queries-shots-aiming-and-swings)); the library's
`Health`, the reactions and your own readers take it like any other. Ask
[`HitSides`](reference.md#hitsides) first, so that parts, the owner and the gate count
as they do for the engine's own hits:

```rust
fn spikes(sides: HitSides, mut hits: MessageWriter<HitLanded>, /* ... */) {
    // `collider` touches the spikes of `trap`.
    if let Some(target) = sides.target_of(trap, collider) {
        hits.write(HitLanded { attacker: trap, source: trap, target, collider, damage, point, normal });
    }
}
```

`sides.owner_of(collider)` is the first half of that question (whose part it is) and
`sides.sends(attacker, target)` the second (whether the gate lets it through).

**One line you may need.** A game that uses none of this has no code for it, the
messages included: each message is registered the first time a component that sends it
appears. A system with a `MessageReader` for one of them must not run before that. If
yours can (it reads `ProjectileStopped` from the first frame, and the first projectile
is fired later), register the message yourself:

```rust
app.add_message::<ProjectileStopped>().add_message::<Shot>();
```

`HitLanded` comes with the first `Hitbox`, `Projectile`, `Shoot` or `Blast`;
`ProjectileStopped` with the first `Projectile`; `Shot` with the first `Shoot`. For
`HitLanded` there is a function that does it, and shares the engine's code for it:

```rust
bevy_ps2::expect_hits(app.world_mut());
```

The library's plugins call it, and add `Hurt` and `Died` themselves: a game with
`HealthPlugin` reads all three from its first frame.

## 9. When things happen in a frame

1. The game's `Update`: it starts attacks, inserts `Launch` and `Shoot`.
2. Windows switch hit areas on and off; projectiles fly and send their hits.
3. Every entity's place in the world is worked out.
4. Hit areas are tested where they now are; `Launch` and `Shoot` fire; the aim probe
   looks.
5. In a game with blasts: every `Blast` that is due is applied, and each `BlastOnHit`
   answers the hits of step 2 and step 4 with its blast
   ([Blasts](blast.md#when-things-happen-in-a-frame)).

Steps 2 to 5 are the engine's, and with them the frame's hits are all sent: steps 4
and 5 are its *late jobs* (`Ps2Systems::LateJobs`). The game's rules come after them. A
system of your own that reads the frame's hits goes there:

```rust
app.add_systems(PostUpdate, take_hits.after(Ps2Systems::LateJobs));
```

The library's rules do, in this order (its `RuleSet`):

6. `HurtScale`: each hit is scaled by the part that was met.
7. `Resistance`: and by the share its target takes of its kind.
8. `Health` takes the frame's hits and sends `Hurt` and `Died`.
9. `HealOnTouch`: the frame's overlaps.

So a cut that reaches a target this frame lowers its health this frame, and the game
sees the messages in the next frame's `Update`.
[Rules: when the rules run](rules.md#when-the-rules-run) has the whole table.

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
let mut app = App::new();
app.add_plugins(Ps2Plugin)
    .property::<Hitbox>("Hitbox")
    .property::<HitboxWindow>("HitboxWindow");
// The library's rules register their own properties, and describe them for the add-on.
rules::health::properties(&mut app);
rules::team::properties(&mut app);
```

| Property on the object | Becomes |
|---|---|
| `Health = 30` (and `Invulnerable = 0.5`), with `rules::health::properties` | the library's `Health::new(30.0).invulnerable_for(0.5)` |
| `Team = 1`, with `rules::team::properties` | the library's `Team(1)` |
| `Hitbox = 0.08` on an empty under the blade or a bone, with `HitLength = 1.2`, `Damage = 10`, `DamageKind = 1`, `Knock = 3`, `Mask = 2` | a capsule `Hitbox` of that radius from the empty 1.2 m along its −z (Blender's +Y), with that `Damage`, hitting colliders of layer 2; switched off. Without `HitLength` a ball; without `Damage` 1; without `Mask` every layer |
| `HitboxWindow` = on, beside `Hitbox` | `HitboxWindow::events("hit_on", "hit_off")`. Text instead of on names the event that switches it on; `HitboxWindowOff` names the other |
| `Event.<animation>.hit_on`, `Event.<animation>.hit_off` | animation events, read by the converter with no registering |

A property only makes the component when the game has registered it; a game that
registers none has none of that code. The engine's own properties are in the add-on's
list as they are. The library's are not the engine's: a call like
`rules::health::properties(&mut app)` registers them with the game and describes them,
and the build writes them into the game's `assets/properties.json`, from which the
add-on shows them ([`examples/thicket`](examples.md#thicket) does this for its
scarecrow). What properties do not give: the entity still needs a `Collider` to be hit
(a `Trigger` property makes a trigger, which hits do not see: add the collider in
code), and the hit area's `owner` is not set (its own entity attacks; give it a `Team`,
or set `owner` in code).

Five more, for what the table above leaves out:

| Property on the object | Becomes |
|---|---|
| `HitHalf = 0.5, 1, 0.25` beside `Hitbox` | a box-shaped `Hitbox` reaching that far each way from the empty (`Hitbox::cuboid`); the radius and `HitLength` are then not used |
| `HitboxTo = 0.3` (and `HitboxFrom = 0.1`) beside `HitboxWindow` | `HitboxWindow::time(0.1, 0.3)`: on for that stretch after each `start()`, whatever the animation says |
| `HitOwner = Guard` beside `Hitbox`, with `app.property_in_scene::<Hitbox>("Hitbox")` **instead of** `app.property` | the same `Hitbox`, `.owned_by(guard)`: the guard is never hit by its own blade |
| `Hurtbox = Guard` on a part with its own collider, with `app.property_in_scene::<Hurtbox>("Hurtbox")` | `Hurtbox::of(guard)`: a hit on the head is a hit on the guard |
| `HurtScale = 2` beside it, with `rules::part::properties(&mut app)` | the library's `HurtScale(2.0)`: twice as hard |

`HitOwner` and `Hurtbox` name another object, so they are registered with `property_in_scene`: the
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
- **Blasts are jobs of their own**, in a game only if it uses them:
  [Blasts: what it costs](blast.md#what-it-costs).
- **The library's rules are systems of the game's**, each in the program only when its
  plugin is added: [Rules: what the rules cost](rules.md).
- A piercing projectile remembers the last four targets it went through.
- A box hit area between two frames is tested as a ball that fits inside it, along the
  path of its middle.
- A shot that meets a collider its gate refuses (a friend of its own team) stops there
  without a hit. Give friends a layer the shot does not see if it should pass them.
- Colliders are balls and boxes in line with the world's axes
  ([Collision, section 3](collision.md#3-colliders-and-layers)).

## 14. Reactions: sounds, sparks and clean-up by component

A hit is rarely only a number going down. The target makes a noise, sparks fly from
where the blade met it, it blinks white, it is pushed back, and when it dies it is gone
a moment later. Each of these could be a system of yours that reads `HitLanded` or
`Died`. For the common ones you do not have to write it: put a **reaction** component
on the thing and set its numbers.

They come from two places. What answers a **hit**, a moment of an **animation** or a
**trigger** with a sound, particles or a blink is the engine's: every game has hits,
and none of the three needs to know what a hit means. What answers a **death**, and
the **push** of a hit, is the library's: dying is a rule (`Health`), and whether and
how a hit moves its target is one too. Both kinds look the same on an entity:

```rust
use bevy_ps2::{BurstOnHit, Cue, FlashOnHit, SoundOnHit};
use rules::{BurstOnDeath, DespawnOnDeath, Health, KnockOnHit, SoundOnDeath};

commands.spawn((
    Health::new(30.0),
    Collider::sphere(0.5).with_layers(ENEMY, 0),
    Mesh3d::new(ball, Color(200, 70, 70)),
    Transform::from_xyz(0.0, 1.0, -4.0),
    // What it does when it is hit: the engine's three, and the library's push.
    SoundOnHit::new(Cue::new(sounds.thud).with_pitch_spread(0.15)),
    BurstOnHit::new(sparks, 8),
    FlashOnHit::new(Color(255, 255, 255), 0.1),
    KnockOnHit::new(1.0),
    // And when it dies: the library's.
    SoundOnDeath::new(sounds.groan),
    BurstOnDeath::new(smoke, 12),
    DespawnOnDeath::after(0.5),
));
```

The engine's need nothing more. Each of the library's has a plugin, and the game adds
the ones it uses (this is `examples/reactions`):

```rust
app.add_plugins((
    HealthPlugin,
    KnockPlugin,
    SoundOnDeathPlugin,
    BurstOnDeathPlugin,
    DespawnOnDeathPlugin,
));
```

No system of the game's own is involved. `examples/reactions` is this, with checks:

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

| Component | Whose | When | What it does |
|---|---|---|---|
| [`SoundOnHit`](reference.md#soundonhit) | the engine's | a `HitLanded` on the entity (or one it landed) | plays a sound |
| [`SoundOnEvent`](reference.md#soundonevent) | the engine's | an event of its animation, by name | plays a sound: a footstep, a swish |
| [`SoundOnEnter`](reference.md#soundonenter) | the engine's | something begins to overlap its collider | plays a sound: a chime, a splash |
| [`BurstOnHit`](reference.md#burstonhit) | the engine's | a `HitLanded` on the entity | particles from the point of the hit, off the surface |
| [`BurstOnEvent`](reference.md#burstonevent) | the engine's | an event of its animation, by name | particles where it is, or at a foot |
| [`FlashOnHit`](reference.md#flashonhit) | the engine's | a `HitLanded` on the entity | another colour for a moment |
| [`DespawnWhenFinished`](reference.md#despawnwhenfinished) | the engine's | a one-shot sound, burst, sprite animation or `Delay` beside it is over | despawned |
| [`KnockOnHit`](rules-reference.md#knockonhit) | the library's, `KnockPlugin` | a `HitLanded` on the entity | pushed by the damage's `knock` |
| [`SoundOnDeath`](rules-reference.md#soundondeath) | the library's, `SoundOnDeathPlugin` | its `Died` | plays a sound |
| [`BurstOnDeath`](rules-reference.md#burstondeath) | the library's, `BurstOnDeathPlugin` | its `Died` | particles where it stands |
| [`DespawnOnDeath`](rules-reference.md#despawnondeath) | the library's, `DespawnOnDeathPlugin` | its `Died` | despawned some seconds later |

Each of the engine's kinds is its own job, put on the list when the first such
component appears. A game that uses `SoundOnHit` and nothing else has the code of
`SoundOnHit` and nothing else. Each of the library's is a system its plugin adds: a
game has the code of the plugins it adds.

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

`SoundOnHit`, `BurstOnHit`, `FlashOnHit` and the library's `KnockOnHit` answer every
hit on their entity unless told otherwise with `.when(...)`. `HitWhen` is the engine's:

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
- `at_least(amount)`: only damage of that amount or more. A reaction hears a hit in
  the frame after it was sent, so the amount is the one the game's rules left in the
  message: after the library's `HurtScale` and `Resistance`.
- `as_attacker()`: the hits this entity lands, not those it takes. It matches when the
  entity is the hit's `attacker` or its `source`, so it can sit on the character or on
  the blade's hit area.

A reaction answers a hit that **landed**, whether or not it hurt: a target that is
[safe for a moment](#a-time-without-harm-after-a-hit) still thuds and sparks. For a
reaction only to what hurt, read the library's `Hurt` in a system of your own.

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

The library's `BurstOnDeath::new(smoke, 12).with_offset(Vec3::Y * 0.8)` bursts where
the entity stands, moved by the offset, upright. (It calls `burst_at`, as a rule of
your own would.)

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
`of`, the library's too.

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

`Damage::with_knock(4.0)` says how hard an attack pushes, in metres a second. The
engine carries the number and moves nothing. The library's rule for it is `KnockOnHit`
on the target, with `KnockPlugin` in the game:

```rust
use rules::{KnockOnHit, KnockPlugin};

app.add_plugins(KnockPlugin);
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

Nothing despawns what dies by itself: a game may want a death animation, a ragdoll, a
return to life (the library's `ComeBack`). The library's
`DespawnOnDeath::after(seconds)` is the usual answer for everything else.

```rust
use rules::{BurstOnDeath, DespawnOnDeath, SoundOnDeath};

commands.entity(pot).insert((SoundOnDeath::new(sounds.crash), BurstOnDeath::new(shards, 10), DespawnOnDeath::after(0.0)));
```

With 0 it goes in the frame its death is answered, after its other reactions: the
sound and the burst above still happen. Children go with it. `.of(owner)` on another
entity removes that entity when `owner` dies.

`DespawnWhenFinished` is the engine's, for things that play once:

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

The engine's reactions are jobs (`Ps2Systems::Jobs`). The library's run right after
them and before transforms are passed down: the push and what answers a death first
(`RuleSet::React`), then `DespawnOnDeath` (`RuleSet::CleanUp`). So the despawns run
last, and a thing's other reactions to its death are not lost with it. A death of one
frame is answered in the next, as a hit is.

### What is not here

- **A reaction to the library's `Hurt`** (only hits that lowered health), and **sounds with a
  place** (louder when near): the reactions play a sound as `Audio::play_with` does,
  in the middle. For a sound at a place, spawn a `SoundEmitter` with
  `DespawnWhenFinished::sound()` from a system that reads the message.
- **`DespawnWhenFinished` for a scene's `AnimationPlayer`**: a player does not know
  the length of its animation without the scene. Use the library's
  `DespawnOnDeath::after(length)` or a `Delay`.
- **A push that stops at walls by itself**: see `carried()` above.
- **A flash for a whole figure with one component**: one `FlashOnHit` per mesh.

### From Blender

The library's push and its clean-up can come from custom properties, once the game
has called their functions ([From Blender](#11-from-blender) above has the hit areas'
and the health's):

```rust
rules::knock::properties(&mut app);
rules::death::despawn_properties(&mut app);
```

| Property on the object | Becomes |
|---|---|
| `KnockOnHit = 1.0` (and `KnockDrag = 8`, `HitKind = 1`, `MinDamage = 5`) | the library's `KnockOnHit::new(1.0).with_drag(8.0).when(HitWhen::ANY.of_kind(1).at_least(5.0))` |
| `DespawnOnDeath = 0.5` | the library's `DespawnOnDeath::after(0.5)` |

The engine's reactions name something (a sound file, the object with the emitter) or
need the object's meshes, so they are registered with `property_in_scene`, which waits
until every object of the scene exists
([Properties that name other things](workflow/scene-rules.md)):

```rust
app.property_in_scene::<SoundOnHit>("SoundOnHit")
    .property_in_scene::<SoundOnEvent>("SoundOnEvent")
    .property_in_scene::<SoundOnEnter>("SoundOnEnter")
    .property_in_scene::<BurstOnHit>("BurstOnHit")
    .property_in_scene::<BurstOnEvent>("BurstOnEvent")
    .property_in_scene::<FlashOnHit>("FlashOnHit")
    .property::<DespawnWhenFinished<Emitter>>("DespawnWhenFinished");
// The library's two for a death, registered the same way inside these:
rules::death::sound_properties(&mut app);
rules::death::burst_properties(&mut app);
```

The library finds a sound by its file's name with the engine's
[`Cue::named(world, "sounds/crash")`](reference.md#cue), which loads the file the first
time it is named and shares it after that: the same lookup the engine's own sound
properties use, for a property of your game's that names a sound.

| Property on the object | Becomes |
|---|---|
| `SoundOnHit = sounds/clang` (and `HitSoundVolume = 128`) | `SoundOnHit::new(Cue::new(clang).with_volume(128))`. The file is `assets/sounds/clang.wav`, loaded the first time an object names it and shared after that |
| `SoundOnDeath = sounds/crash` (and `DeathSoundVolume`), with `rules::death::sound_properties` | the library's `SoundOnDeath::new(crash)` |
| `SoundOnEvent = sounds/step` with `SoundEvent = step` (and `EventSoundVolume`) | `SoundOnEvent::new("step", step)`. Without `SoundEvent` there is no component |
| `SoundOnEnter = sounds/chime` (and `EnterSoundVolume`) | `SoundOnEnter::new(chime)` |
| `BurstOnHit = Sparks` (and `HitBurstCount = 12`) | `BurstOnHit::new(sparks, 12)`, where `sparks` is the entity of the object called `Sparks`, which has the `Emitter`. 8 particles unless set |
| `BurstOnDeath = Sparks` (and `DeathBurstCount`), with `rules::death::burst_properties` | the library's `BurstOnDeath::new(sparks, 8)` |
| `BurstOnEvent = Dust` with `BurstEvent = land` (and `EventBurstCount`) | `BurstOnEvent::new("land", dust, 8)`. Without `BurstEvent` there is no component |
| `FlashOnHit = 1, 0, 0` (and `FlashSeconds = 0.25`) | `FlashOnHit::new(Color(255, 0, 0), 0.25).of(object)` on **each mesh** of the object and of what is under it (a Blender object's meshes are its children): all of them flash at a hit on the object. 0.1 s unless set |
| `DespawnWhenFinished` = on | `DespawnWhenFinished::<Emitter>::new()`; register it with `SoundEmitter`, `SpriteAnimation` or `Delay` in place of `Emitter` for the others |

What happens when something is wrong: a sound file that is not there prints
`no sound could be loaded from 'sounds/clnag.wav'` once and gives no component (the
game runs without the sound); an emitter's name that no object has prints
`BurstOnHit: there is no object called 'Sparcs'`.

**Not from a property:** which hits a sound, a burst or a flash answers (`HitWhen`:
only the library's `KnockOnHit` reads `HitKind` and `MinDamage`), a sound's pitch spread, and a
burst's offset: set those in code.

### What reactions cost

- A game without a reaction has none of this code (`hello`, `quads` and `rally` are
  the same size with and without the module, within the size guard's margin). The
  library's are in a game only when their plugins are added.
- A kind in use looks, each frame, at whether a message came. For each message it goes
  through that kind's components once: hits × reacting things, both small numbers.
- `FlashOnHit`, and the library's `KnockOnHit` and `DespawnOnDeath`, also look at each
  of their components once a frame (is a flash on, is it moving, is it dying).
- Nothing is allocated for a reaction. A despawn is a command, as in any system.
- Not measured on a console: [console-todo/reactions.md](../console-todo/reactions.md).
