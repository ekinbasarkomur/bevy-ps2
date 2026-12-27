# Blasts: damage over an area, and kinds of damage

A bomb, a burning sword, a rocket, a barrel that goes up, a patch of fire on the
ground: each hurts everything round a point, most in the middle and less towards the
edge. In this engine that is one component, `Blast`. You say how far it reaches and
what it does at its middle; the engine finds who is in it, works out what each one
takes for its distance, and sends the same messages every other hit sends.

Everything on this page can be run and changed in **`examples/blast`**:

```sh
./x pc blast --run       # a window: Space a bomb, C the blades, V the rockets, F a shot at the barrels, E whole again
./x pc blast --test      # the same yard played by a script, then 26 checks
```

The example passes its 26 checks on a PC, the web and a console; the times on this page
say where they were taken.

If you have not met `Damage`, `HitLanded` and hit areas yet, read [Hits](hits.md)
first: this page builds on it.

**The blast is the engine's; what it means to be hurt by one is the game's.** The
engine finds who is in reach and sends the hits. Health, death, resistance to a kind,
the push and "it bursts when it dies" are rules, and the example takes them from the
library `rules` beside the engine ([Rules are yours](rules.md)). They are shown on this
page where they belong, each marked as the library's.

## Contents

- [Three layers: who, how much, what is born](#three-layers-who-how-much-what-is-born)
- [The smallest blast: a bomb](#the-smallest-blast-a-bomb)
- [How the damage falls off](#how-the-damage-falls-off)
- [Who is hurt](#who-is-hurt)
- [Walls that shelter](#walls-that-shelter)
- [What a blast sends](#what-a-blast-sends)
- [A blast that goes on: a burning patch](#a-blast-that-goes-on-a-burning-patch)
- [Born of a hit: a burning blade](#born-of-a-hit-a-burning-blade)
- [Born of a hit: a rocket](#born-of-a-hit-a-rocket)
- [Born of a death: a barrel](#born-of-a-death-a-barrel)
- [Kinds of damage](#kinds-of-damage)
- [When things happen in a frame](#when-things-happen-in-a-frame)
- [From Blender](#from-blender)
- [Seeing them](#seeing-them)
- [Recipes](#recipes)
- [Try changing](#try-changing)
- [Common mistakes](#common-mistakes)
- [What it costs](#what-it-costs)
- [Limits](#limits)

## Three layers: who, how much, what is born

"The blade touches something, so that thing loses health" is the first idea of a hit,
and it is too small for most games. A burning sword hurts things the blade never
touched. A heavy attack and a light one use the same blade. A rocket does little by
itself and a lot by what happens where it lands. So a hit in this engine is three
separate things, and you set each one by itself:

| Layer | The question | What answers it | Where it is set |
|---|---|---|---|
| 1. The attack is data | How strong, which kind, how much push, and when is it on? | A [`Damage`](reference.md#damage) (`amount`, `kind`, `knock`) and a [`HitboxWindow`](reference.md#hitboxwindow) | Numbers: in a table of the game's attacks, or in Blender |
| 2. Contact says who | Whom did it meet? | A [`Hitbox`](reference.md#hitbox), a [`Projectile`](reference.md#projectile) or a [`Shoot`](reference.md#shoot). Once a swing for each target | A shape on the blade; it does not decide how much |
| 3. Effects are born | What does the hit set off? | A [`Blast`](reference.md#blast) at the point of contact ([`BlastOnHit`](reference.md#blastonhit)), at a death (the library's [`BlastOnDeath`](rules-reference.md#blastondeath)), or wherever the game spawns one. Also the [reactions](hits.md#14-reactions-sounds-sparks-and-clean-up-by-component): a sound, sparks, a push | Components beside the contact, or on the target |

The contact never decides the amount: it only finds the target and the point. The
amount comes from the attack's `Damage`. What happens round that point is a third
thing, added or left out without touching the other two. The burning blade in the
example is the plain blade plus one component.

A target takes each hit through the game's rules: with the library's, its
[`Resistance`](rules-reference.md#resistance) to the hit's kind, then its `Health`
([Kinds of damage](#kinds-of-damage)).

## The smallest blast: a bomb

A `Blast` on an entity with a `Transform`. That is all:

```rust
commands.spawn((
    Blast::new(6.0, Damage::new(60.0)),
    Transform::from_translation(place),
));
```

After this frame's `Update`, everything with a `Collider` within 6 metres of `place`
is hit once: 60 at the very middle, less in a straight line to nothing at 6 metres.
Then the entity is despawned. You do not write a system for any of it.

The example's bomb is the same with more said. Its numbers are one constant:

```rust
use rules::kind; // the library's names for the kinds: PHYSICAL is 0, FIRE is 1

const BOMB: Blast = Blast::new(6.0, Damage::new(60.0).of_kind(kind::FIRE).with_knock(6.0))
    .with_inner(1.0)
    .with_filter(BOTH)
    .blocked_by_walls();
```

and the bomb itself is a ball with a fuse, which is the game's own (a component with a
number that a system counts down). When the fuse runs out, the game puts the blast on
the ball:

```rust
fn burn_fuses(
    stats: Res<FrameStats>,
    yard: Res<Yard>,
    mut commands: Commands,
    mut story: ResMut<Story>,
    mut fuses: Query<(Entity, &mut Fuse)>,
) {
    for (bomb, mut fuse) in &mut fuses {
        fuse.0 = fuse.0.saturating_sub(1);
        if fuse.0 == 0 {
            commands
                .entity(bomb)
                .remove::<Fuse>()
                .insert(BOMB.owned_by(yard.owner));
```

Line by line:

- `Blast::new(6.0, ..)`: it reaches 6 metres from the entity's place.
- `Damage::new(60.0).of_kind(kind::FIRE).with_knock(6.0)`: what it does **at the
  middle**: an amount of 60 (health, with the library's `Health` on the targets), of
  the kind the game calls fire, with a push of 6 metres a second. The amount
  and the push fall off with distance; the kind stays.
- `.with_inner(1.0)`: within 1 metre the damage is whole.
- `.with_filter(BOTH)`: which collider layers it hits (`BOTH` is the example's
  dummies and barrels). Without it: every collider that is not a trigger.
- `.blocked_by_walls()`: the level's walls shelter.
- `.owned_by(yard.owner)`: the blast attacks for that entity: it is not hurt, and
  neither is anyone its [`HitGate`](reference.md#hitgate) refuses (with the library's
  `Team`: its own side).
- `commands.entity(bomb).insert(..)`: the ball becomes the blast. The engine applies
  it after this `Update` and despawns the entity, so the ball vanishes with it.

Run it (`./x pc blast --test`) and the first line of the report is the falloff as
numbers. The dummies stand with their near sides 1, 2, 3, 4, 5 and 7 metres from the
bomb:

```
the bomb (blast put on it in frame 59, read [60]) took [60.0, 48.0, 36.0, 24.000006, 11.999999]
```

60 at 1 metre (the inner radius), then 12 less for each metre, and nothing at 7. The
same numbers are on the screen's first line while you play.

## How the damage falls off

Four numbers and one choice:

| Field | What it is | Unless set |
|---|---|---|
| `radius` | How far the blast reaches, metres | (you give it) |
| `damage` | The `Damage` at the middle | (you give it) |
| `inner` | Within this many metres the damage is whole | 0 |
| `edge` | The share of the damage left at `radius`, 0 to 1 | 0: it falls to nothing |
| `falloff` | The shape of the way down between `inner` and `radius` | `Falloff::Linear` |

A target `distance` metres away takes `damage × share`:

- up to `inner`: share 1;
- from `inner` to `radius`: from 1 down to `edge`, in a straight line
  (`Falloff::Linear`), along an S that is flat at both ends (`Falloff::Smooth`), or not
  at all (`Falloff::None`: everything in the area takes the whole);
- past `radius`: nothing, and no message.

For the example's bomb (`radius` 6, `inner` 1, 60 at the middle):

| Near side at | `Linear`, `edge` 0 | `Smooth`, `edge` 0 | `Linear`, `edge` 0.25 | `None` |
|---|---|---|---|---|
| 0 to 1 m | 60 | 60 | 60 | 60 |
| 2 m | 48 | 53.8 | 51 | 60 |
| 3 m | 36 | 38.9 | 42 | 60 |
| 4 m | 24 | 21.1 | 33 | 60 |
| 5 m | 12 | 6.2 | 24 | 60 |
| 6 m | 0 | 0 | 15 | 60 |
| 7 m | not hit | not hit | not hit | not hit |

`Blast::share_at(distance)` is the same sum for your own use (how bright to make the
flash on a thing, whether a place is safe): it returns the share, or `None` out of
reach.

**The distance is to the nearest point of the target's collider, not to its middle.**
A crate four metres wide whose middle is five metres from a blast of four is hit: its
near side is three metres away. That is also why the example names its dummies by
where their near sides are: a dummy "at 2 m" has its middle 2.5 metres away and is
half a metre thick. A blast in the middle of a thing, or anywhere inside its collider,
is at distance 0 from it.

The push (`Damage::knock`) falls off with the same share. The kind does not change.

## Who is hurt

A blast hits **colliders**, as a hit area does: every [`Collider`](reference.md#collider)
its `filter` sees ([`HitFilter`](reference.md#hitfilter): by layer; triggers only if
asked). The rules are the ones every other hit follows:

| Rule | How |
|---|---|
| Only some layers | `.with_filter(HitFilter::mask(ENEMY \| CRATE))` |
| It attacks for someone | `.owned_by(player)`: named as the hits' attacker |
| The owner is not hurt | By default. `.hurting_owner()` turns that off (a grenade at your own feet) |
| The owner's side is not hurt | Whom the attacker's [`HitGate`](reference.md#hitgate) refuses is never hit, `hurting_owner` or not: with the library's [`Team`](rules-reference.md#team), things of the attacker's team. With no owner the blast's own entity is the attacker: give *it* a `Team` (or a gate) |
| One target left out | `.sparing(entity)` |
| A body made of parts | Colliders with a [`Hurtbox`](reference.md#hurtbox) count for their owner. One target is hit once however many of its parts are in the area: by the **nearest** part, which is named in `HitLanded::collider`. The library's `HurtScale` on that part then scales the hit, as it does a blade's |
| Each target once | Once for each application. A blast that is applied once hits each target once |

**Changed with the move of the rules out of the engine:** before, the part that
counted was the one that took the most after its scale (a head further off could win
over a foot nearer by). Now the engine knows no scale: the nearest part counts, and
the scale of that part is applied afterwards, by the library.

The engine sends the `HitLanded` whatever the target has: a crate without the
library's `Health` and with its [`KnockOnHit`](rules-reference.md#knockonhit) is pushed
although it cannot be hurt. A dead target is met and, by the library's `Health`, not
hurt: no `Hurt`, no second `Died`.

## Walls that shelter

Without more said, a blast goes through walls: it only measures distances. With
`.blocked_by_walls()` a target is spared when the level's collision is in the straight
line from the blast's middle to the **middle of the target's collider**.

In the example one dummy stands behind a wall, as far from the bomb as another that
stands in the open:

```
  ok    a wall sheltered the dummy 3 metres away behind it; the other at 3 metres took 36
```

Which level? The [`InLevel`](reference.md#inlevel) on the blast's entity if it has
one; otherwise the level in play ([`Levels`](reference.md#levels)); otherwise the one
loaded scene that has collision (the example's: it loads one level and says nothing).
With several loaded and none named, nothing shelters.

It is a line, not a volume: a wall shelters wholly or not at all, and a low wall
shelters what is lower than the line. Colliders never shelter each other: a dummy
behind another dummy takes what its distance gives.

Walls are off unless you ask, and the code that asks the level is in a game only if it
does ([What it costs](#what-it-costs)).

## What a blast sends

| Message | When | What it says |
|---|---|---|
| [`HitLanded`](reference.md#hitlanded) | For each target | The usual hit: `attacker`, `source`, `target`, `damage` (after the falloff), `point` (the target's nearest point), `normal` |
| [`BlastHit`](reference.md#blasthit) | For each target, beside its `HitLanded` | The same, and `centre`, `distance` and `share` |
| [`Blasted`](reference.md#blasted) | Once for each application, even when nothing was in it | `centre`, `radius`, `damage` at the middle, how many it `hit` |

Because the first is the usual `HitLanded`, everything that listens to hits works with
no change: the engine's `SoundOnHit` sounds and `FlashOnHit` blinks; the library's
`Health` goes down and sends `Hurt` and `Died`, and its `DespawnOnDeath` removes.

**The push.** A hit's `normal` points from the target towards what hit it, and
the library's [`KnockOnHit`](rules-reference.md#knockonhit) pushes the other way. A blast's `normal`
points from the target's middle towards the blast's middle, so things fly away from
the middle, and by less the further they stood. In the example the dummy 5 metres out
has a `KnockOnHit::new(1.0)`; the bomb's push is 6 metres a second at the middle, a
fifth of it there:

```
the dummy at 5 m moved 0.1488 m, 0.1488 of it straight away from the bomb
```

(1.2 metres a second over the reaction's drag of 8 is 0.15 metres.)

**Telling a blast's hits from a blade's.** Read `BlastHit` instead of `HitLanded`; or
give the blast a kind of its own and look at `hit.damage.kind`.

**The flash, the smoke, the bang, the camera's shake** belong at `Blasted::centre`:

```rust
fn bang(mut blasted: MessageReader<Blasted>, mut cameras: Query<&mut CameraShake>) {
    for blast in blasted.read() {
        // Shake more for a bigger one.
        for mut shake in &mut cameras {
            shake.add(blast.radius * 0.05);
        }
    }
}
```

A game system reads all three in `Update`, the frame after they were sent, like every
message of the engine ([Messages](lifecycle/messages.md#when-the-engines-messages-arrive)).

## A blast that goes on: a burning patch

`Blast::burning(every, life)` makes one that is applied again and again: at once, then
every `every` seconds while no more than `life` seconds have passed. Each application
hurts each target in it once. When it is over the entity is despawned, like any other
blast (`.kept()` leaves the entity and takes only the component off).

The example leaves a patch where its bomb went off:

```rust
const PATCH: Blast = Blast::new(1.6, Damage::new(3.0).of_kind(kind::FIRE))
    .with_falloff(Falloff::None)
    .with_filter(BOTH)
    .burning(0.5, 2.0);
```

```rust
    for blast in blasted.read() {
        story.blasted.push((frame, *blast));
        // What a blast leaves is the game's to say: where a bomb went off, a patch
        // burns on. (An entity with a `Blast` that is applied again and again.)
        if Some(blast.source) == story.bomb {
            let patch = commands
                .spawn((PATCH, Transform::from_translation(blast.centre)))
                .id();
            story.patch = Some(patch);
        }
    }
```

Every half second for two seconds is five times (at 0, 0.5, 1, 1.5 and 2 seconds), and
the one dummy standing in it takes 3 each time:

```
the patch burned on frames [61, 91, 121, 151, 181]; the dummy in it took [(61, 3.0, 1), (91, 3.0, 1), (121, 3.0, 1), (151, 3.0, 1), (181, 3.0, 1)]
```

A burning area follows its entity: make it a child of something that moves and the
fire moves with it. Without a `life` it burns until you despawn it.

## Born of a hit: a burning blade

[`BlastOnHit`](reference.md#blastonhit) goes beside whatever makes the contact. Each
hit of that entity sets a blast off at the hit's point, in the same frame.

The example has two blades that are the same but for one line:

```rust
        let area = commands
            .spawn((
                edge,
                Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * BLADE, 0.06, CUT)
                    .with_filter(HitFilter::mask(DUMMY))
                    .owned_by(arm),
                HitboxWindow::time(0.0, 0.15),
                Transform::IDENTITY,
                ChildOf(arm),
            ))
            .id();
        if edge == Edge::Burning {
            commands.entity(area).insert(BlastOnHit::new(FLAME));
        }
```

```rust
const CUT: Damage = Damage::new(10.0);
const FLAME: Blast = Blast::new(2.5, Damage::new(12.0).of_kind(kind::FIRE)).with_filter(BOTH);
```

The three layers, in that code:

1. **The attack**: `CUT`, 10 of physical damage, on for 0.15 seconds
   (`HitboxWindow::time`).
2. **Contact**: the `Hitbox`, a capsule along the blade. It says who was touched and
   where.
3. **What is born**: `FLAME`, 12 of fire reaching 2.5 metres from the point of
   contact.

What the run prints:

```
the burning blade touched at Vec3(0.05000007, 1.0, -0.18660256): the one it touched took [(93, 10.0, 0), (93, 12.0, 1)], near [(93, 7.4368987, 1)], proof [(93, 3.896438, 1)], far []; the plain blade: [(93, 10.0, 0)], [], []
```

- The dummy the blade touched took two hits in one frame: 10 of kind 0 (the blade) and
  12 of kind 1 (the fire, whole: the point of contact is in it, at distance 0).
- The dummy near it, which the blade never touched, took 7.4 of fire: its near side
  is 0.95 metres from the point of contact, and 0.95 of 2.5 metres takes 38 per cent
  off 12.
- The one on the other side stands as near and takes half, 3.9: it has the
  library's `Resistance` to fire ([Kinds of damage](#kinds-of-damage)).
- The far one is out of reach.
- The plain blade: 10 on the one it touched. Nothing else.

Things to know:

- **Who attacks.** The blast attacks for the hit's attacker (here the arm, the hit
  area's `owner`), so the attacker and whom its gate refuses (its `Team`) are not burnt by their own sword.
  Give the blast its own `.owned_by(..)` to say otherwise.
- **The one that was touched takes both.** To leave it out of the blast (the fire is
  for the bystanders only): `BlastOnHit::new(FLAME).sparing_the_one_hit()`.
- **Once a swing for each target, once a blast for each contact.** A swing that
  touches two enemies sets two blasts off, one at each contact, and an enemy near both
  takes both.
- **The blast is applied once.** Its `every` and `life` are not looked at here. For a
  blade that leaves fire on the ground, read `Blasted` and spawn a `Blast::burning`
  there, as the bomb's patch does.
- **A time without harm cuts the second hit off.** A target with the library's
  `Health::invulnerable_for(..)` takes the blade's hit, is safe from that moment, and
  the fire of the same frame does not count ([Common mistakes](#common-mistakes)).

## Born of a hit: a rocket

The same component beside a [`Projectile`](reference.md#projectile):

```rust
            let rocket = commands
                .spawn((
                    Projectile::new(Vec3::NEG_Z * 20.0, ROCKET)
                        .with_radius(ROCKET_RADIUS)
                        .with_filter(HitFilter::mask(DUMMY)),
                    BlastOnHit::new(BURST),
                    yard.level,
                    Mesh3d::new(yard.round, Color(250, 220, 90)),
                    Transform::from_translation(from),
                ))
                .id();
```

A projectile sets its blast off **where it ends**, whatever ended it:

| It ended | The blast's middle |
|---|---|
| At a target | The point of the hit on the target, once (not once for the hit and once for the end) |
| At the level | Where the ball's middle stopped: its radius off the wall |
| Its time ran out | Where it was. `BlastOnHit::new(..).only_on_contact()` turns this one off |
| It went through a target (`OnHit::Pierce`) | One blast at each target it goes through, and one where it ends |

The projectile is despawned when it ends, before the engine answers its end; the blast
is set off all the same. From the run:

```
rockets: the first burst at Some(Vec3(9.0, 1.0, -2.5)), struck took [(167, 8.0, 0), (167, 30.0, 1)], beside [(167, 19.18861, 1)]; the second burst at Some(Vec3(14.0, 1.0, -4.85)), by the wall [(204, 21.352655, 1)]
```

The first met a dummy: its own 8, and the whole 30 of the blast at the point of the
hit. The dummy beside took 19.2 (1.08 metres of 3 takes 36 per cent off). The second
met the wall whose face is at z = −5 and burst at −4.85, the ball's radius off it.

**Who attacks.** A rocket that meets a target hands on the hit's attacker (the
projectile's `owner`). One that ends at a wall has no hit to take it from: its own
entity is the attacker, so its owner **is** hurt if it stands near. Say it in the
blast: `BlastOnHit::new(BURST.owned_by(player))`.

The rocket's own `Damage` can be 0: then the contact only finds the place.

## Born of a death: a barrel

"When it dies" needs to know what dying is, so this one is the library's:
[`BlastOnDeath`](rules-reference.md#blastondeath) on something with `Health`, and
`BlastOnDeathPlugin` in the game. It bursts when its health reaches zero.

```rust
use rules::{BlastOnDeath, BlastOnDeathPlugin, DespawnOnDeath, Health, HealthPlugin, kind};

app.add_plugins((HealthPlugin, BlastOnDeathPlugin));

commands.spawn((
    Health::new(10.0),
    Collider::sphere(0.45),
    BlastOnDeath::new(Blast::new(2.5, Damage::new(30.0).of_kind(kind::FIRE))),
    DespawnOnDeath::after(0.0), // with DespawnOnDeathPlugin
    Transform::from_translation(place),
));
```

The rule is one loop, and the engine's part of it is the system parameter
[`Blasts`](reference.md#blasts): `set_off` applies a blast at once, from a system,
without spawning anything, and sends the same messages a `Blast` on an entity sends.
This is the whole of it, from `crates/rules/src/blast.rs`:

```rust
pub fn blast_on_death(
    mut deaths: MessageReader<Died>,
    on_deaths: Query<(&BlastOnDeath, &GlobalTransform, Option<&InLevel>)>,
    mut blasts: Blasts,
) {
    for died in deaths.read() {
        if let Ok((on_death, at, level)) = on_deaths.get(died.entity) {
            let centre = at.transform_point(on_death.offset);
            blasts.set_off(&on_death.blast, centre, died.entity, level);
        }
    }
}
```

`set_off(&blast, centre, source, level)`: the blast, where its middle is, who is named
as the hits' source (and as the attacker unless the blast has an owner), and which
level's walls shelter (`None`: the one in play). It returns whom it hit. A blast for
any other moment of your game (a fuse, a switch, the end of a spell) is the same loop
over another message. Change the third argument to `died.by` in a copy of it and the
one who killed the barrel is named as the source of what it does, and is spared by it.

A game whose only blasts come from `Blasts` says once that their messages are to be
known, because no `Blast` or `BlastOnHit` will ever be spawned to do it:

```rust
bevy_ps2::expect_blasts(app.world_mut());
```

(`BlastOnDeathPlugin` does.)

The example's three barrels are not in its code at all: they are boxes of the level
file with custom properties ([From Blender](#from-blender)).

**It bursts in the frame after it died**, and that is on purpose. The frame a thing
dies in, the library's `Health` is the last to act: only then is it known who is dead. The barrel
answers in the next frame. So a row of barrels goes up one after the other:

```
barrels: 3 of them, each burst on frames [[242], [243], [244]]; died [241, 242, 243]; the bystander took [(244, 11.999999, 1)]
```

Why not all in one frame? Three reasons. The order would be the chance order of
memory, not the order along the row. One shot into a store of a hundred barrels would
do a hundred blasts' work in a single frame, on a machine where a frame is 16
thousandths of a second; a frame apart, the cost is spread and bounded. And it looks
like a chain: at 60 frames a second ten barrels take a sixth of a second, which the
eye reads as a ripple.

Things to know:

- **It hurts every side.** With no owner, the barrel itself is the attacker: the one
  who shot it is hurt too if they stand near, and `Died::by` of what it kills names
  the barrel. `.owned_by(..)` on the blast changes that.
- **It does not hurt itself**, and a dead barrel beside it is met and not hurt, so a
  chain does not run backwards.
- **`DespawnOnDeath::after(0.0)` is safe beside it**: the burst comes first in that
  frame (`RuleSet::React`), the despawn after (`RuleSet::CleanUp`).
- **A barrel brought back bursts again**: each death is answered, so heal it
  (`health.heal(..)`) and the next death is a new one.
- The blast's middle is the entity's place; `.with_offset(..)` moves it.

## Kinds of damage

`Damage::kind` is a number. The engine carries it from the attack to the message and
gives it no meaning: `Damage::new(4.0).of_kind(1)` is all it knows. Which number is
fire is the game's to say. The library names the first two and where a game's own
begin (`rules::kind`):

| Constant | Number | For |
|---|---|---|
| `kind::PHYSICAL` | 0 | A blade, a fist, a fall. What a `Damage` is unless told otherwise |
| `kind::FIRE` | 1 | Fire |
| `kind::OWN` | 4 | The first number that is your game's to name: `const ICE: u8 = kind::OWN;`, `const POISON: u8 = kind::OWN + 1;` |

A target with the library's [`Resistance`](rules-reference.md#resistance) takes a share of
each kind, in a game with `ResistancePlugin`:

```rust
use rules::{Resistance, ResistancePlugin, kind};

app.add_plugins(ResistancePlugin);
```

```rust
            // Takes half of fire, and everything else as it comes.
            "fire proof" => {
                commands
                    .entity(dummy)
                    .insert(Resistance::NONE.taking(kind::FIRE, 0.5));
            }
```

| Share | Means |
|---|---|
| 1 | As it comes (every kind, unless said) |
| 0.5 | Half |
| 0 | None: immune |
| 2 | Twice: weak to it |

The rule multiplies each hit's `amount` by the target's share for the hit's kind
**before** `Health` takes it (`RuleSet::Resist`, then `RuleSet::Health`), whatever sent the hit: a blade, a shot, a blast, or a
`HitLanded` your game wrote. `Hurt` carries the amount after resistance, and so does
the `HitLanded` your systems and the reactions read in the next frame. The push
(`knock`) is not scaled.

**One hit has one kind. An attack with two kinds is two hits.** The burning blade is a
`Hitbox` of physical damage and a `BlastOnHit` of fire: the target takes 10 through
its physical share and 12 through its fire share. A blade that is cold and sharp is
the same with `of_kind(ICE)` on the blast and a small radius. Nothing needs a damage
made of parts.

A share of 0 does not take the hit away: the target still gets its `HitLanded` and its
`Hurt`, with an amount of 0 (in the example, changed to 0, the resistant dummy's line
reads `(93, 0.0, 1)`). A reaction that should not answer such a hit says so with
`HitWhen::min_damage`.

A `Resistance` has room for kinds 0 to 7. A kind past that is taken as it comes.
It is looked for on the hit's target: for a body made of parts, on the owner the
`Hurtbox`es name.

A game that names no kind and does not add `ResistancePlugin` has none of this code
and behaves as before there were kinds.

## When things happen in a frame

| Step | What runs | For blasts |
|---|---|---|
| 1 | The game's `Update` | It spawns a `Blast`, puts one on a bomb, starts a swing, fires a rocket |
| 2 | The engine's jobs, before places are worked out; then the library's reactions | Projectiles fly: a rocket that ends sends `ProjectileStopped` and is despawned. Reactions answer last frame's messages. **The library's `BlastOnDeath` answers last frame's `Died`: its blast is applied now.** After them, its `DespawnOnDeath` removes what is due |
| 3 | Every entity's place in the world is worked out | |
| 4 | Overlaps are found; hit areas are tested; `Launch` and `Shoot` fire | The contact's `HitLanded` |
| 5 | **Blasts** | Every `Blast` that is due is applied. `BlastOnHit` answers this frame's `HitLanded` and `ProjectileStopped`: its blast is applied now |
| 6 | The library's `HurtScale`, then its **`Resistance`** | Each `HitLanded` of the frame is scaled for the part that was met, then for its target |
| 7 | The library's `Health` | Takes every hit of the frame, in the order sent: `Hurt`, `Died` |

Steps 4 and 5 are the engine's late jobs (`Ps2Systems::LateJobs`): after them every
hit of the frame has been sent. Steps 6 and 7 are the game's rules, which run after
that set ([Rules: when the rules run](rules.md#when-the-rules-run)).

So:

- **A blast you spawn in `Update` lands in that frame.** The game reads `Hurt`,
  `BlastHit` and `Blasted` in the next frame's `Update`.
- **A blast born of a hit lands in the frame of the contact**: the blade's hit first,
  then the fire, both taken by `Health` in step 7 of the same frame.
- **A blast born of a death lands the frame after the death** (step 2 of the next
  frame), and what it kills dies in that frame's step 7.
- Steps 5 and 6 are always in that order, whichever component a game used first: the
  rules are ordered after the engine's late jobs by name.
- In step 2 the targets are where they stood at the end of the frame before; in step 5,
  where they are now.

The whole frame is in [The engine's frame](lifecycle/engine.md).

## From Blender

The engine's two components can come from custom properties once the game has
registered them
([Your own properties as components](BLENDER.md#your-own-properties-as-components)),
and the library's two once the game has called their functions. The example's barrels
are made by the library's:

```rust
    // What an object of the level is, is said in Blender: these two custom properties
    // become the rules' components of the same names.
    rules::health::properties(&mut app);
    rules::blast::properties(&mut app);
```

Each function registers its properties and describes them, so that the build writes
them into the game's `assets/properties.json` and the add-on lists them beside the
engine's.

On each barrel object, in Blender (Object Properties, Custom Properties, New):

| Property | Value | Means |
|---|---|---|
| `Health` | 10 | Its health (the library's) |
| `BlastOnDeath` | 2.5 | It bursts when it dies; the number is the radius in metres (the library's) |
| `BlastDamage` | 30 | The damage at the middle (1 unless set) |
| `BlastKind` | 1 | The kind: fire |
| `BlastKnock` | 4 | The push at the middle, metres a second |
| `BlastMask` | 6 | Which collider layers it hits (every layer unless set) |

The others, beside any of the three:

| Property | Value | Unless set |
|---|---|---|
| `BlastInner` | Metres of whole damage | 0 |
| `BlastEdge` | The share left at the edge, 0 to 1 | 0 |
| `BlastFalloff` | Text: `none`, `linear` or `smooth` | `linear` |
| `BlastWalls` | On: the level's walls shelter | Off |
| `BlastSpareHit` | Beside `BlastOnHit`. On: the one the blade hit is left out | Off |
| `BlastEvery`, `BlastLife` | Beside `Blast`. Seconds between applications, and for how long | Once; without end |

| Registered with | On | The object gets |
|---|---|---|
| `app.property::<BlastOnHit>("BlastOnHit")` | An empty with `Hitbox` under a blade | `BlastOnHit`: a burning blade |
| `app.property::<Blast>("Blast")` | An empty | A `Blast` from the moment it is spawned. Give it `BlastEvery`: a patch that burns. (Without, it goes off once as the level starts.) The object stays when the blast is over |
| `rules::blast::properties(&mut app)` | An object with `Health` | The library's `BlastOnDeath`: a barrel |
| `rules::resist::properties(&mut app)` | An object with `Health` | The library's `Resistance`. The number is the share taken of one kind; `ResistanceKind` says which (1, fire, unless set). Several kinds: in code |

The rows of the table above (`BlastDamage` to `BlastWalls`) are the engine's, and one
function reads them all: `Blast::from_properties(radius, &properties)`. A property of
your game's that holds a blast uses it, as the library's does:

```rust
impl FromProperty for BlastOnDeath {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        Some(BlastOnDeath::new(Blast::from_properties(
            value.number()?,
            all,
        )))
    }
}
```

What properties do not give: a `Collider` to be hit by. The example adds it to
whatever came with a `BlastOnDeath`:

```rust
fn dress(mut commands: Commands, barrels: Query<Entity, Added<BlastOnDeath>>) {
    for barrel in &barrels {
        commands.entity(barrel).insert((
            Barrel,
            Collider::sphere(BARREL_RADIUS).with_layers(BARREL, 0),
        ));
    }
}
```

The blast's `owner` is not set from Blender either (it names an entity).

## Seeing them

With the `debug` feature and `DebugPlugin` (see [Debugging](debugging.md)):

```rust
app.add_systems(Update, bevy_ps2::draw_blasts);
```

draws every blast as a ball of lines: yellow and fading for a third of a second after
one was applied, orange for as long as a burning one lasts, with its inner radius as a
second ball. `debug.blast(&blast, centre, color)` draws one. The example has both
switched on (`./x pc blast --run`; build with `--no-default-features` for none).

## Recipes

**A bomb on a fuse.** A [`Delay`](reference.md#delay) or a counter of your own; when
it is over, put the blast on the bomb's entity:

```rust
commands.entity(bomb).insert(Blast::new(6.0, Damage::new(60.0).with_knock(6.0)).owned_by(thrower));
```

**A grenade that bounces and goes off.** A projectile that bounces, with a time to
live and a blast for its end:

```rust
commands.spawn((
    Projectile::new(throw, Damage::new(0.0))
        .with_gravity(9.8)
        .on_hit(OnHit::Bounce(0.5))
        .with_life(2.0)
        .owned_by(player),
    BlastOnHit::new(Blast::new(5.0, Damage::new(50.0)).owned_by(player).hurting_owner()),
    Transform::from_translation(hand),
));
```

It bursts when its two seconds are up, or when it has come to rest. (Every bounce off
a *target* is a hit and sets a blast off too; give the projectile a filter that sees
no targets if it should only bounce off the level.)

**A burning sword.** The plain blade and one more component:

```rust
commands.spawn((
    Hitbox::capsule(hilt, tip, 0.08, Damage::new(10.0)).owned_by(player),
    BlastOnHit::new(Blast::new(2.5, Damage::new(12.0).of_kind(kind::FIRE))),
    HitboxWindow::events("hit_on", "hit_off"),
    Transform::IDENTITY,
    ChildOf(blade),
));
```

To light the sword and put it out, insert and remove the `BlastOnHit`.

**A rocket.** Above: a `Projectile` with a `BlastOnHit` whose blast is `.owned_by` the
one who fired.

**A barrel that goes up.** The library's `Health`, a `Collider`, its `BlastOnDeath`,
and its `DespawnOnDeath::after(0.0)` if it should be gone.

**A mine.** A trigger the game watches, and a blast when something steps in:

```rust
fn mines(mut entered: MessageReader<OverlapStarted>, mines: Query<&Transform, With<Mine>>, mut commands: Commands) {
    for overlap in entered.read() {
        if let Ok(place) = mines.get(overlap.a) {
            commands.entity(overlap.a).despawn();
            commands.spawn((Blast::new(4.0, Damage::new(40.0)), Transform::from_translation(place.translation)));
        }
    }
}
```

**A patch that burns.** `Blast::new(1.6, Damage::new(3.0).of_kind(kind::FIRE)).with_falloff(Falloff::None).burning(0.5, 2.0)`
with a `Transform`. For one that never goes out, give `f32::INFINITY` as the life and
despawn the entity when the fire should end.

**A healing spring.** A blast of negative damage does not heal: the library's `Health`
never goes up from a hit. Read `BlastHit` and call `health.heal(..)` for its targets yourself.

**An attack whose blast comes at a moment of the animation, not at contact** (a
ground slam): no hit area at all. Read the animation event and spawn the blast at the
weapon's place:

```rust
fn slam(mut events: MessageReader<AnimationEvent>, scenes: Res<Scenes>, places: Query<&GlobalTransform, With<Hammer>>, mut commands: Commands) {
    for event in events.read() {
        if scenes.event_name(event) == "slam" && let Ok(at) = places.single() {
            commands.spawn((
                Blast::new(4.0, Damage::new(25.0).with_knock(7.0)).with_inner(1.0).owned_by(event.entity),
                Transform::from_translation(at.translation()),
            ));
        }
    }
}
```

## Try changing

Each row is one change to `examples/blast/src/lib.rs`, tried on a PC with
`./x pc blast --release --test`; the numbers are from the lines that run prints. A
check that fails after a change is not a bug: it is the example noticing the change
(most of its checks name the numbers of the unchanged yard).

Unchanged, the run prints this, and it is what the rows are compared with: the five
dummies round the bomb took 60, 48, 36, 24 and 12, the one at 7 metres nothing, the
owner nothing, the sheltered one nothing; the dummy at 5 metres slid 0.149 m; the
patch burned on frames 61, 91, 121, 151 and 181 and took 3 each time; the burning
blade's dummies took 10 + 12, 7.44, 3.90 and nothing; 12 blasts, 21 blast hits; 26
checks passed.

**The bomb** (`const BOMB`):

| Change | What you see | What the run prints |
|---|---|---|
| `Blast::new(6.0, ..)` → `8.0` | Everything further out is hurt, and each takes more: the way down is longer | 60, 51.4, 42.9, 34.3, 25.7; the dummy at 7 metres takes 8.6; the one the burning blade will touch, 9 metres off, takes 2.0 and its neighbour 10.3. The 5-metre dummy slides 0.32 m. 24 blast hits; 10 checks fail |
| `Blast::new(6.0, ..)` → `4.0` | A small, sharp bang | 60, 40, 20, then 0.00001 for the dummy whose near side is exactly 4 metres off (it is at the edge: met, with a share of nothing), and the 5-metre one is not met. No slide. 20 blast hits; 8 checks fail |
| `.with_inner(1.0)` → `.with_inner(3.0)` | A wide middle where everything takes the whole | 60, 60, 60, 40, 20; the slide is 0.25 m. 6 checks fail |
| take `.with_inner(1.0)` out | Only a thing the bomb is inside takes the whole | 50, 40, 30, 20, 10: a sixth less for each metre from the very middle. 6 checks fail |
| add `.with_falloff(Falloff::Smooth)` | More near the middle, less near the edge | 60, 53.8, 38.9, 21.1, 6.2; the slide is 0.08 m. 6 checks fail |
| add `.with_falloff(Falloff::None)` | Everything in reach takes the same | 60, 60, 60, 60, 60; the 5-metre dummy is thrown 0.75 m (the whole push: 6 m/s over a drag of 8). 6 checks fail |
| add `.with_edge(0.25)` | Nothing in reach gets away lightly | 60, 51, 42, 33, 24 (it would be 15 at the edge); the slide is 0.30 m. 6 checks fail |
| take `.blocked_by_walls()` out | The dummy behind the wall goes red with the others | "sheltered 36": the same as the other dummy at 3 metres. 22 blast hits; 2 checks fail |
| `.insert(BOMB.owned_by(yard.owner))` → `.insert(BOMB)` | The bomb hurts the one who laid it | "owner 48": what the other dummy at 2 metres takes. 3 checks fail |
| the same, with `.hurting_owner()` added instead | The same on the screen | "owner 48"; the hits still name the owner as the attacker. 3 checks fail |
| `.with_knock(6.0)` taken out | Nothing moves | "moved 0.0000 m"; the damage is unchanged. 1 check fails |
| `.with_knock(6.0)` → `12.0` | The 5-metre dummy slides twice as far | "moved 0.2989 m". 1 check fails |

**The patch** (`const PATCH`):

| Change | What you see | What the run prints |
|---|---|---|
| `.burning(0.5, 2.0)` → `.burning(0.25, 2.0)` | The dummy in it blinks twice as often | Nine times, on frames 61, 76, 91 ... 181; the dummy has lost 87 at the end, not 75. 16 blasts; 3 checks fail |
| → `.burning(1.0, 2.0)` | Three slow ticks | Frames 61, 121, 181; 69 lost. 10 blasts; 3 checks fail |
| → `.burning(0.5, 1.9)` | The last tick does not come | Four times, frames 61 to 151; 72 lost. 3 checks fail |
| take `.with_falloff(Falloff::None)` out | A weak fire: the dummy stands a metre from the middle of a patch of 1.6 | 1.125 a tick instead of 3. 1 check fails |

**The burning blade** (`const FLAME`, and `dress`):

| Change | What you see | What the run prints |
|---|---|---|
| `Blast::new(2.5, ..)` → `4.0` | The fire reaches the far dummy, and one of the plain blade's too | near 9.15, the resistant one 4.69, far 2.96; the plain blade's neighbour, four metres from the contact, 1.97. 23 blast hits; 4 checks fail |
| `Blast::new(2.5, ..)` → `1.0` | The fire barely leaves the blade | near 0.59, the resistant one 0.74 (it stands a hair nearer the contact); the touched one still 10 + 12. 2 checks fail |
| `BlastOnHit::new(FLAME)` → `BlastOnHit::new(FLAME).sparing_the_one_hit()` | The touched dummy takes the blade only | It took `[(93, 10.0, 0)]`; the others as before. 20 blast hits; 2 checks fail |
| `taking(kind::FIRE, 0.5)` → `0.0` | The resistant dummy does not go red | It took `(93, 0.0, 1)`: the hit still arrives, with nothing in it. 1 check fails |
| → `2.0` | It is hurt most of the three | 15.59, twice what its place gives. 1 check fails |
| `taking(kind::FIRE, 0.5)` → `taking(kind::PHYSICAL, 0.5)` | It burns like the others | 7.79: resistance to blades does nothing against fire. 1 check fails |

**The rockets** (`const BURST`, and `act`):

| Change | What you see | What the run prints |
|---|---|---|
| add `.blocked_by_walls()` to `BURST` | Nothing changes: the second rocket's blast is in front of the wall it hit, a ball's radius off it, and the dummy beside it is on the same side | by the wall still 21.35; all 26 pass |
| `BlastOnHit::new(BURST)` → `BlastOnHit::new(BURST).only_on_contact()` | Nothing changes here: both rockets end by meeting something, none by running out of time | all 26 pass |

In the window (`./x pc blast --run`) you can also do what the script does not: two
bombs one after the other, the blades again without healing, the barrels again after
everything is whole (E, or R1 on a pad). Those were not run for this page, so no
numbers are given for them.

## Common mistakes

| What you see | Why | Do |
|---|---|---|
| Nothing is hurt | The targets have no `Collider`, or the blast's filter does not see their layer | A `Collider` on everything that can be hurt; `HitFilter::mask(..)` with their layers |
| The blast went off at the world's origin | The entity had no `Transform`, or it was inserted on an entity that had not been given a place yet | Spawn it with `Transform::from_translation(..)` |
| A target at the edge takes almost nothing | That is the falloff | `.with_edge(0.25)` for a least share, `.with_inner(..)` for a wider middle, or `Falloff::None` |
| The burning blade's fire does nothing to the one it touched | The target has the library's `Health::invulnerable_for(..)`: the blade's hit made it safe, and the fire of the same frame did not count | Let the fire carry all the damage and the blade 0; or use `.sparing_the_one_hit()` and accept it; or drop the safe time |
| The one who threw it is hurt | The blast has no owner | `.owned_by(thrower)`. For a rocket: on the blast inside the `BlastOnHit`, so that it holds at a wall too |
| The one who threw it is *not* hurt and should be | An owner is spared | `.hurting_owner()` |
| Friends of the thrower are hurt | They have no `HitGate` (with the library: no `Team`), or another one | The same `Team` on the owner and its friends |
| A wall does not shelter | Walls are off unless asked; or the level has no collision; or several levels are loaded | `.blocked_by_walls()`; `ColliderMarker` objects or a `COL_` collection ([Collision](collision.md)); `InLevel(level)` on the blast's entity |
| A wall shelters something that sticks out past it | The line goes to the middle of the target's collider | Nothing in the engine: it is one line. Put the collider's middle where it should count |
| A rocket's blast is sheltered by the wall it hit | It is not: the blast's middle is the ball's radius off the wall. With a radius of 0 it is on the wall | Give the projectile a radius |
| The barrels all go up, but one frame apart | On purpose ([Born of a death](#born-of-a-death-a-barrel)) | |
| A barrel does not set the next one off | The next is out of reach, or takes less than its health at that distance, or the blast's filter does not see barrels | Nearer, a larger `radius` or `inner`, the barrels' layer in the mask |
| Bevy refuses to run my system that reads `Blasted` or `BlastHit` | The engine makes each message known when the first component that sends it is added; your system ran before that | `bevy_ps2::expect_blasts(app.world_mut())` when you build the app: it makes `HitLanded`, `BlastHit` and `Blasted` known, and does no harm beside the engine's own |
| The patch hurts 5 times, I wanted 4 | The first is at once, and the one at `life` counts | `burning(0.5, 1.9)` |
| The `BlastOnDeath` property in Blender does nothing | The game did not register it, or did not add the plugin | `rules::blast::properties(&mut app)` and `BlastOnDeathPlugin` |
| A `BlastOnDeath`, a `Resistance` or a `KnockOnHit` in code does nothing | They are the library's, and its plugin is not in the game | `app.add_plugins((BlastOnDeathPlugin, ResistancePlugin, KnockPlugin))`: the ones you use |
| A system of mine with `Blasts` fails in a game that never spawns a `Blast` | The blast's messages were never made known | `bevy_ps2::expect_blasts(app.world_mut())` once, when you build the app |
| A resistance does nothing | It is on a part (`Hurtbox`), not on the owner; or the kind is 8 or more | Put it on the owner; keep kinds below `Resistance::KINDS` |
| A sword with `BlastOnHit` bursts at every enemy it passes | One blast for each contact | That is the rule. For one blast a swing, spawn the `Blast` yourself at the first `HitLanded` |

## What it costs

Measured with `examples/blast`, and by adding one line to two other examples.

**A game without them pays nothing.** `hello`, `quads` and `rally` are byte for byte
the size they were before blasts existed, on the console and on the web. Each job is
put on the engine's list by the first component of its kind, so without one it is not
in the program; and a hit in a game without a rule is not touched by anything.

The numbers in this table and the next were measured when health, `BlastOnDeath` and
`Resistance` were still in the engine. Those two now come with plugins of the rules
library and cost more: 45 KiB for `BlastOnDeathPlugin` in `hitboxes` before one is
spawned, 8 KiB for `ResistancePlugin`
([Rules: what it costs](rules.md#what-it-costs)). The rows about the engine's own
`Blast` and `BlastOnHit` were not measured again.

**The first blast adds 68 KiB to a console program that already has hit areas and
health, and 87 KiB to one that has neither.** One line added to another example,
built for the console for release, and compared with the unchanged program by
`python3 tools/size-by-crate.py`
([how](inside/program-size.md#8-looking-at-a-programs-size-yourself)):

| Added to | What was added | Bytes | KiB |
|---|---|---|---|
| `quads`: 2D, no colliders, no other job | `commands.spawn((Blast::new(..), Transform::IDENTITY))` | 88,960 | 86.9 |
| | the same with `.blocked_by_walls()` | 94,080 | 91.9 |
| `hitboxes`: hit areas, health, a level | `commands.spawn((Blast::new(..), Transform::IDENTITY))` | 70,016 | 68.4 |
| | the same with `.blocked_by_walls()` | 70,528 | 68.9 |
| | a `BlastOnHit` on the blade, and no other blast | 71,936 | 70.2 |
| | a `BlastOnDeath` on each dummy, and no other blast | 62,720 | 61.2 |
| | all three, with walls, and a `Resistance` | 105,856 | 103.4 |
| | a `Resistance` on each dummy, and no blast | 6,272 | 6.1 |

A second blast, of any kind already used, adds no code.

Where the 68.4 KiB in `hitboxes` are:

| Bytes | What | Whose |
|---|---|---|
| 18,032 | The job: the list of blasts, their clocks, who is in reach and what each takes, the messages sent | The blast's own |
| 22,884 | Making three messages known (`HitLanded`, `BlastHit`, `Blasted`): 7,628 each | Bevy's price for each message type |
| 7,008 | Bevy's list of messages, found or made | Bevy's, once this code is reached from one more place |
| about 6,300 | Storage for the two new messages (`Messages<BlastHit>`, `Messages<Blasted>`) as resources | Bevy's price for each message type |
| 4,372 | `commands.spawn((Blast, Transform))` itself | The game's line; every bundle a game spawns costs this |
| about 4,700 | The query "every entity with a `Blast`" | Bevy's price for each query |
| 2,880 | Taking the `Blast` off an entity that is kept | Bevy's price |
| 2,124 | Putting the job on the list | The blast's own |

So about half of the first blast is what Bevy needs for two new kinds of message. That
is why `BlastHit` and `Blasted` are the only two, and why a `BlastOnDeath` does not
make `Died` known again but looks for it.

What the walls add is one function, 4,424 bytes, that asks the level for a ray; it is
in the program only if the game names `BlastWalls::LEVEL` somewhere
(`.blocked_by_walls()` does). In `hitboxes` it adds 512 bytes, because the code that
casts a ray through a level is there already.

The example itself, which uses everything on this page with projectiles, shots,
properties and text on the screen, links for the console as "program uses 2611 KiB of
RAM" of the 4096 there are; `hitboxes`, without any of it, is 2266 KiB.

**Time**, on a PC (`cargo test -p bevy_ps2 --release -- --ignored --nocapture
what_a_blast_costs`): finding the targets of one blast of 6 metres takes between half
a microsecond and three, among 20, 100 and 500 colliders with 19 to 32 of them in
reach, walls on or off (the level there is one wall).

**Time, on a console** (PAL, 50 Hz, a release build, 27 December 2026; the mean of 25
blasts each, in microseconds): the whole work of the frame a blast goes off in, against
the quiet frames between two of them. The blast is the example's bomb, among the
example's 22 colliders.

| What goes off | Targets hit | Its frame | A quiet frame | The blast |
|---|---|---|---|---|
| Nothing | 0 | 3,233 | 3,241 | 0 |
| One blast, walls shelter | 5 | 3,684 | 3,259 | 425 |
| One blast, walls do not | 6 | 3,462 | 3,261 | 201 |
| Ten blasts at once, walls shelter | 50 | 5,912 | 3,269 | 2,643 |
| Ten at once, walls do not | 60 | 4,090 | 3,260 | 830 |

So a blast is a fifth to under a half of a millisecond, half of it the rays when walls
shelter, and ten at once still fit a frame. The first one of a run takes longer (the
slowest frame of the second row was 5,995). The frame after a blast, in which the game
reads its hits, takes 30 to 150 more than a quiet one. To repeat it:
`./x ps2 blast --release --features=measure --test` (`examples/blast/src/measure.rs`).

What the work is:

- The colliders are kept sorted by where they begin along x (the same list the
  overlap pass uses), and a blast walks only those whose x range its ball crosses.
- For each of those: the nearest point of a ball or a box to the middle, and one
  square root if it is in reach.
- With walls: one ray through the level for each target in reach.
- Nothing is allocated once the lists have grown to the most targets one blast has had.
- A burning area does this once every `every` seconds, not every frame. Between two
  applications it costs a subtraction.
- A game with a `BlastOnHit` or a `BlastOnDeath` and no hit or death in a frame reads
  two empty lists. A `Resistance` reads the frame's hits and looks each target up.

## Limits

- **A blast is a ball.** Not a cone, a box or a line. A cone of fire is a `Hitbox`
  (which can be a box) or several small blasts.
- **Walls shelter by one line** to the middle of the target's collider, wholly or not
  at all; colliders never shelter each other.
- **Targets are colliders**: balls and boxes in line with the world's axes
  ([Collision, section 3](collision.md#3-colliders-and-layers)). Distances are
  measured to those shapes.
- **One kind a hit**, and room for eight kinds in a `Resistance`.
- **`BlastOnHit`, the library's `BlastOnDeath` and `Blasts::set_off` apply their blast once.** A burning area is a
  `Blast` entity of its own.
- **Sixteen `BlastOnHit` entities may be despawned in one frame** and still be
  answered (rockets that end together); the rest of that frame's end without a blast.
- **A blast applied in step 2 of the frame** (`BlastOnDeath`) measures to where the
  colliders stood at the end of the frame before.
- **Of the parts of one target, the nearest counts**, whatever a game's rule makes
  each part worth.
- **The library's resistance scales the amount only**, not the push, and a hit scaled to nothing is
  still a hit. The same for a target exactly at a blast's edge with `edge` 0: it is
  met, with a share of 0.
- **A blast within a tenth of a millimetre of a target is on it.** One born of a hit has
  its middle on the target's surface, give or take a rounding: such a target takes the
  whole.

Reference: [`Blast`](reference.md#blast), [`Falloff`](reference.md#falloff),
[`BlastWalls`](reference.md#blastwalls), [`BlastOnHit`](reference.md#blastonhit),
[`BlastHit`](reference.md#blasthit), [`Blasted`](reference.md#blasted),
[`Blasts`](reference.md#blasts); and the library's
[`BlastOnDeath`](rules-reference.md#blastondeath) and
[`Resistance`](rules-reference.md#resistance), taught in [Rules are yours](rules.md). Back to
the [index](README.md).
