# The rules library: every component and message

What the library of game rules beside the engine has, a heading for each. It is the
crate `rules` (`crates/rules`), **not the engine**: a game depends on it, or copies the
files it wants. [Rules are yours](rules.md) teaches it with a game, and its chapter has a section for each rule
([health](rules/health.md), [sides and kinds](rules/sides-and-kinds.md),
[pushes and deaths](rules/pushes-and-deaths.md)); this page is for looking things up. The engine's own list is the [reference](reference.md).

```toml
rules = { path = "../../crates/rules" }
```

Every rule but `Team` has a plugin, and does nothing in a game that does not add it. No
plugin adds another's: `BlastOnDeath` without `HealthPlugin` waits for deaths that
nobody sends. `Health`, `Resistance`, `KnockOnHit` and the four that answer a death have run on
a console (`examples/reactions`, `examples/blast`); the others not yet.

## Health and death

### `Health`

Component: something hits wear down. The entity (or a [`Hurtbox`](reference.md#hurtbox) naming it)
needs a [`Collider`](reference.md#collider).

| Field | Default | |
|---|---|---|
| `now` | `max` | What is left; 0 is dead |
| `max` | | What it is when whole |
| `invulnerable` | 0.0 | Seconds without harm after each hit that counts |
| `safe` | 0.0 | Seconds left without harm; counted down each frame, settable (a dodge) |

| Method | |
|---|---|
| `Health::new(max)`, `.invulnerable_for(seconds)` | Whole; the same with a safe time |
| `take(amount) -> bool` | Takes health as a hit does; `false` while safe or dead |
| `heal(amount)` | Gives back, never past `max`. A plain addition: it raises the dead too, and starts no safe time |
| `revive(amount) -> bool` | Stands the dead up with that much (at most `max`), safe for its `invulnerable` seconds. `false`, and nothing done, for the living |
| `reset()` | As new: whole, no safe time running, dead or not |
| `is_dead()`, `fraction()` | Nothing left; what is left from 0 to 1 |

Each [`HitLanded`](reference.md#hitlanded) on the entity is taken in the frame it was sent in,
after the engine's late jobs (`RuleSet::Health`); [`Hurt`](#hurt) and [`Died`](#died)
follow. The entity is not despawned.

```rust
commands.spawn((Health::new(30.0).invulnerable_for(0.5), Collider::sphere(0.5).with_layers(ENEMY, 0), Transform::IDENTITY));
```

From Blender: `rules::health::properties(&mut app)` registers the property `Health` (a number), with `Invulnerable` beside it, and describes both for the add-on.

Plugin: `HealthPlugin`. File: `crates/rules/src/health.rs`. Guide: [Rules are yours](rules.md#step-1-health).

### `Hurt`

Message: a hit lowered a [`Health`](#health). `target`, `attacker`, `damage`, and
`left` (the health left). Not sent for a hit on a safe or dead target.

File: `crates/rules/src/health.rs`.

### `Died`

Message: a [`Health`](#health) reached zero. `entity`, and `by` (the last hit's
attacker). Sent once.

File: `crates/rules/src/health.rs`.

## How much a hit takes

### `HurtScale`

Component `HurtScale(f32)`, on an entity with a [`Collider`](reference.md#collider), usually beside
a [`Hurtbox`](reference.md#hurtbox): the amount of every hit that meets this collider is
multiplied by the number, before resistance and health (`RuleSet::Parts`).

```rust
commands.spawn((Hurtbox::of(enemy), HurtScale(2.0), Collider::sphere(0.2).with_layers(ENEMY, 0), ChildOf(head)));
```

From Blender: `rules::part::properties(&mut app)` registers the property `HurtScale`.

Plugin: `HurtScalePlugin`. File: `crates/rules/src/part.rs`. Guide: [Rules are yours](rules.md#step-12-parts-and-the-push-of-a-hit).

### `Resistance`

Component, on a target: the share it takes of each kind of damage. Each
[`HitLanded`](reference.md#hitlanded) on the entity has its `damage.amount` multiplied by the share
for its `damage.kind` before [`Health`](#health) takes it; [`Hurt`](#hurt) carries the
result. The knock is not scaled. Looked for on the hit's `target` (a
[`Hurtbox`](reference.md#hurtbox)'s owner, not the part).

| | |
|---|---|
| `shares: [f32; 8]` | The share of each of kinds 0 to 7: 1 as it comes, 0 none, 2 twice. A kind past them is taken as it comes |
| `Resistance::NONE` | Everything as it comes; the default |
| `.taking(kind, share)` | The same with that share of that kind (`const`) |
| `share_of(kind)` | The share taken of a kind |
| `Resistance::KINDS` | 8 |

The kinds are numbers in [`Damage::kind`](reference.md#damage), which the engine does not name.
The library's names, in `rules::kind`: `kind::PHYSICAL` (0, what a `Damage` is unless
told otherwise), `kind::FIRE` (1), and a game's own from `kind::OWN` (4) on. They
replace the engine's former `Damage::PHYSICAL`, `Damage::FIRE` and `Damage::OWN`.

```rust
commands.entity(salamander).insert(Resistance::NONE.taking(kind::FIRE, 0.5).taking(ICE, 2.0));
```

From Blender: `rules::resist::properties(&mut app)` registers the property
`Resistance` (the share), with `ResistanceKind` beside it (1, fire, unless set).

Plugin: `ResistancePlugin`. File: `crates/rules/src/resist.rs`. Guide: [Rules are yours](rules.md#step-4-kinds-of-damage-a-shell-and-a-weakness).

## Sides

### `Team`

Component `Team(u8)`: an attacker and a target with the same team do not hit each
other. Looked for on the attacker (the `owner` of the hitbox, projectile or blast, or
its own entity) and on the target. It puts the engine's [`HitGate`](reference.md#hitgate) beside
itself (the team as the key, `rules::team::other_team` as the function), and takes it
away when it is removed.

From Blender: `rules::team::properties(&mut app)` registers the property `Team`, a whole number from 0 to 255.

Plugin: none, the component is the whole rule. File: `crates/rules/src/team.rs`. Guide: [Rules are yours](rules.md#step-5-sides).

## What a hit and a death do

### `KnockOnHit`

Component: pushes the entity away from what hit it, by the hit's `Damage::knock`.

| Field | Default | |
|---|---|---|
| `scale` | | What the knock is multiplied by |
| `drag` | 8.0 | The share of its speed the push loses a second; it carries about speed ÷ drag |
| `moves` | `true` | Whether the entity's `Transform` is moved (through anything in the way) |
| `when: HitWhen`, `of` | | Which hits, and whose |
| `velocity: Vec3` | zero | The push now, metres a second, in the world's directions |

`KnockOnHit::new(scale)`, `.with_drag(drag)`, `.carried()` (not moved: the game adds
`velocity` to its [`Character::walk`](reference.md#character)), `.when(hit_when)`, `.of(entity)`;
`push_of(&hit)` and `step(seconds)` are what the rule's system calls.

From Blender: `rules::knock::properties(&mut app)` registers the property `KnockOnHit` (the scale), with `KnockDrag`, `HitKind` and `MinDamage` beside it.

Plugin: `KnockPlugin`. File: `crates/rules/src/knock.rs`. Guide: [Hits: A push](rules/pushes-and-deaths.md#a-push-knockonhit).

### `SoundOnDeath`

Component: plays a sound when the entity's [`Health`](#health) reaches zero
([`Died`](#died)). Fields `cue`, `of`, `played`. `SoundOnDeath::new(cue)`, `.of(entity)`.

From Blender: `rules::death::sound_properties(&mut app)` registers the property `SoundOnDeath` (a sound file), with `DeathSoundVolume` beside it.

Plugin: `SoundOnDeathPlugin`. File: `crates/rules/src/death.rs`. Guide: [Rules are yours](rules.md#step-6-what-a-death-does).

### `BurstOnDeath`

Component: starts particles where the entity stands when it dies. Fields `effect`,
`count`, `offset: Vec3`, `of`, `bursts`. `BurstOnDeath::new(effect, count)`,
`.with_offset(offset)`, `.of(entity)`.

From Blender: `rules::death::burst_properties(&mut app)` registers the property `BurstOnDeath` (the emitter's object), with `DeathBurstCount` beside it.

Plugin: `BurstOnDeathPlugin`. File: `crates/rules/src/death.rs`. Guide: [Rules are yours](rules.md#step-6-what-a-death-does).

### `DespawnOnDeath`

Component: despawns the entity, with its children, `after` seconds after it died
([`Died`](#died)). With 0: in the frame its death is answered, after its other
reactions. `DespawnOnDeath::after(seconds)`, `.of(entity)`; `remaining()`.

```rust
commands.entity(enemy).insert(DespawnOnDeath::after(0.5));
```

From Blender: `rules::death::despawn_properties(&mut app)` registers the property `DespawnOnDeath`, the seconds. (`rules::death::properties` registers all three of a death's.)

Plugin: `DespawnOnDeathPlugin`. File: `crates/rules/src/death.rs`. Guide: [Rules are yours](rules.md#step-6-what-a-death-does).

### `BlastOnDeath`

Component, on an entity with a [`Health`](#health): when it dies ([`Died`](#died)) it
sets `blast` off at its place with [`Blasts`](reference.md#blasts), in the frame after, before a
[`DespawnOnDeath`](#despawnondeath) removes it. Without an owner of its own the blast
attacks for the entity itself: every side is hurt.

`BlastOnDeath::new(blast)`, `.with_offset(offset)` (the blast's middle from the
entity's place).

```rust
commands.spawn((Health::new(10.0), Collider::sphere(0.45), BlastOnDeath::new(Blast::new(2.5, Damage::new(30.0))), Transform::from_translation(place)));
```

From Blender: `rules::blast::properties(&mut app)` registers the property
`BlastOnDeath` (the radius), with the engine's `Blast…` properties beside it.

Plugin: `BlastOnDeathPlugin`. File: `crates/rules/src/blast.rs`. Guide: [Rules are yours](rules.md#step-7-bursting-at-death).

## Healing and coming back

### `HealOnTouch`

Component, on a trigger [`Collider`](reference.md#collider): the first thing touching it
that has a [`Health`](#health), is alive and is not whole gets `amount`, and the pick-up
is despawned.

| | |
|---|---|
| `HealOnTouch::new(amount)` | Gives that much, once |
| `.staying()` | Is not despawned: it heals every frame it is touched by the hurt (a spring) |
| `taken: u32` | How often it gave |

```rust
commands.spawn((HealOnTouch::new(2.0), Collider::sphere(0.4).with_layers(PICKUP, PLAYER).as_trigger(), Transform::from_translation(place)));
```

From Blender: `rules::pickup::properties(&mut app)` registers the property
`HealOnTouch`, the amount.

Plugin: `HealOnTouchPlugin`. File: `crates/rules/src/pickup.rs`. Guide: [Rules are yours](rules.md#step-9-healing).

### `ComeBack`

Component, beside a [`Health`](#health): `after` seconds after it died it is whole
again (by `Health::revive`), at the place of the entity `at`, or where it fell. Only the
`Transform` is set; a velocity of the entity's own is the game's to clear.

| | |
|---|---|
| `ComeBack::after(seconds)`, `.at(entity)` | Where it fell; at that entity's place |
| `times: u32` | How often it has come back |
| `remaining() -> Option<f32>` | The seconds left; `None` while it lives |

```rust
commands.entity(player).insert(ComeBack::after(1.5).at(gate));
```

From Blender: `rules::revive::properties(&mut app)` registers the property `ComeBack`
(the seconds), with `ComeBackAt` (an object) beside it.

Plugin: `ComeBackPlugin`. File: `crates/rules/src/revive.rs`. Guide: [Rules are yours](rules.md#step-10-coming-back).

### `TellRevived`

Component, beside a [`Health`](#health): a [`Revived`](#revived) is sent each time its
health, having been at zero, is above it again, whoever raised it. `TellRevived::default()`;
`fallen()`: whether it is down. Without it nothing keeps track of the dead.

Plugin: `TellRevivedPlugin`. File: `crates/rules/src/revive.rs`. Guide: [Rules are yours](rules.md#step-10-coming-back).

### `Revived`

Message: a health that had reached zero is above it again. `entity`. Only for one with a
[`TellRevived`](#tellrevived), once for each death, before the frame's hits are taken.

File: `crates/rules/src/revive.rs`.

## When they run

### `RuleSet`

System sets, in `PostUpdate`: where the rules run, and names to put a system of your own
beside them. `rules::order(&mut app)` puts them in their places; every plugin calls it.

| Set | Where | What runs in it |
|---|---|---|
| `React` | after [`Ps2Systems::Jobs`](reference.md#ps2systems), before transforms are passed down | The answers to last frame's hits and deaths |
| `CleanUp` | after `React` | `DespawnOnDeath` |
| `Parts` | after `Ps2Systems::LateJobs` | `HurtScale` |
| `Resist` | after `Parts` | `Resistance` |
| `Health` | after `Resist` | `Health`, and before it `TellRevived` |
| `Touch` | after `Health` | `HealOnTouch` |

```rust
app.add_systems(PostUpdate, armour.after(RuleSet::Resist).before(RuleSet::Health));
```
