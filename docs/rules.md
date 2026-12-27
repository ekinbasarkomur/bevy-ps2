# Rules are yours: health, damage and death

The engine tells you that a blade touched a beetle: which blade, which beetle, where,
in which frame, and the three numbers the blade carries. It does not know what a
beetle is, what health is, or that things die. Those are **rules**, and rules are the
game's.

This page shows where the line is, and how to write the rules on your side of it. It
builds a small game step by step, `examples/thicket`, using a library of rules that
lives beside the engine: `crates/rules`. The library is not part of the engine. It is
a dozen short files, each one rule, written with nothing but what your own code can
use. Depend on it, or copy a file into your game and change it.

![The example thicket on screen](images/examples/thicket.png)

Thicket has not been run on a console yet; the rules in `reactions` and `blast` have. It is
built and checked on a PC and in the browser, and it compiles and links for the console
([console-todo/rules.md](../console-todo/rules.md) lists what to measure there).

| You want | The engine gives you | The rule is | In the library |
|---|---|---|---|
| Things that can be worn down and die | `HitLanded` for every hit | [health](#step-1-health) | `Health`, `Hurt`, `Died` |
| A moment of safety after being hurt | (nothing more) | [a time without harm](#step-3-a-time-without-harm) | `Health::invulnerable_for` |
| Fire that hurts some things more | `Damage::kind`, a bare number | [kinds and resistance](#step-4-kinds-of-damage-a-shell-and-a-weakness) | `kind`, `Resistance` |
| Friends that are not hit | `HitGate`, asked before a hit is sent | [sides](#step-5-sides) | `Team` |
| A head that hurts more | `Hurtbox`, `HitLanded::collider` | [parts](#step-12-parts-and-the-push-of-a-hit) | `HurtScale` |
| The dead removed, with a sound | `Cue`, `burst_at` | [what a death does](#step-6-what-a-death-does) | `DespawnOnDeath`, `SoundOnDeath`, `BurstOnDeath` |
| A barrel that goes up | `Blast`, `Blasts::set_off` | [bursting at death](#step-7-bursting-at-death) | `BlastOnDeath` |
| A pick-up that heals | `Overlaps` | [healing](#step-9-healing) | `HealOnTouch` |
| Coming back after dying | (nothing more) | [coming back](#step-10-coming-back) | `ComeBack`, `TellRevived`, `Revived` |
| Things pushed by a hit | `Damage::knock`, `HitLanded::normal` | [the push](#step-12-parts-and-the-push-of-a-hit) | `KnockOnHit` |

Run the game: `./x pc thicket --run` (W A S D walk, C swings the hoe, F throws a jar),
or let it play itself and check what happened: `./x pc thicket --release --test`.

If you have not met hit areas and projectiles yet, read [Hits](hits.md) first: this
page begins where a hit has landed.

## What belongs where

One question decides whether something is the engine's or a rule: **does every game
use it, and could a game do it by reading a message?**

- *Who touched whom* needs the colliders, the level, last frame's places. Every game
  with a blade asks it, and no game could answer it from a message. It is the
  engine's.
- *What a touch costs* is one subtraction on a number the game invented. A platformer
  has three hearts, a racing game has none. It is a rule.

So the engine has `Hitbox`, `Projectile`, `Shoot`, `Blast` and the messages they send,
and it stops there. `Health` is not in it, nor teams, nor resistance, nor anything
that happens "on death": the engine has no death.

## What the engine tells you

Every hit, whatever made it, is one message:

| Field of `HitLanded` | What it says |
|---|---|
| `attacker` | Who attacks: the `owner` of the hit area, projectile or blast, or the entity itself |
| `source` | The entity with the `Hitbox`, `Projectile`, `Shoot` or `Blast` |
| `target` | Who was hit: the collider's entity, or the owner its `Hurtbox` names |
| `collider` | The entity whose collider was touched (a head, a shield) |
| `damage` | The attack's `Damage`. A rule of yours may rewrite it where it lies ([step 4](#step-4-kinds-of-damage-a-shell-and-a-weakness)): whoever reads the message after that sees the new number |
| `point`, `normal` | Where, and the direction the surface faces there |

And a `Damage` is three numbers that the engine carries and never reads:

| Field of `Damage` | What the engine does with it | What your rules may do with it |
|---|---|---|
| `amount` | A blast multiplies it by the share for the distance. Nothing else | Take it from a health, add it to a score |
| `kind` | Nothing: a number from 0 to 255 | Call 1 fire, and let some things take it twice |
| `knock` | A blast multiplies it by the same share | Push the target by it |

In thicket the gardener's two attacks are data, written once:

From `examples/thicket/src/kinds/gardener.rs`, lines 31-34:

```rust
/// A blow of the hoe: 2, physical (the kind a `Damage` is unless it says otherwise).
pub const HOE: Damage = Damage::new(2.0);
/// What a jar does to the one it strikes: 1, fire.
pub const JAR: Damage = Damage::new(1.0).of_kind(kind::FIRE);
```

The hoe's `Hitbox` carries the first, a thrown jar's `Projectile` the second. When
either meets something, the engine sends a `HitLanded` with that `Damage` in it. What
happens next is the rest of this page.

## The library, and adding a rule to a game

The library is a crate in this repository, outside the engine:

```toml
# examples/thicket/Cargo.toml
rules = { path = "../../crates/rules" }
```

Each rule is a component (data on the entity it is about) and a small system, and each
has a plugin that adds the system. A game adds the plugins of the rules it uses:

From `examples/thicket/src/lib.rs`, lines 95-107:

```rust
.add_plugins((Ps2Plugin, UiPlugin, LevelFlowPlugin))
// The rules this game uses, each one a plugin of the library's. A rule that is
// not added here is not in the program.
.add_plugins((
    HealthPlugin,
    ResistancePlugin,
    KnockPlugin,
    DespawnOnDeathPlugin,
    BlastOnDeathPlugin,
    ComeBackPlugin,
    TellRevivedPlugin,
    HealOnTouchPlugin,
))
```

A component whose plugin was not added is data that nothing reads: it does no harm
and does nothing. That is the first thing to check when a rule seems dead.

| Rule | File in `crates/rules/src` | Plugin |
|---|---|---|
| `Health`, `Hurt`, `Died` | `health.rs` | `HealthPlugin` |
| `HurtScale` | `part.rs` | `HurtScalePlugin` |
| `Resistance`, `kind` | `resist.rs` | `ResistancePlugin` |
| `Team` | `team.rs` | none: the component is the whole rule |
| `KnockOnHit` | `knock.rs` | `KnockPlugin` |
| `SoundOnDeath`, `BurstOnDeath`, `DespawnOnDeath` | `death.rs` | `SoundOnDeathPlugin`, `BurstOnDeathPlugin`, `DespawnOnDeathPlugin` |
| `BlastOnDeath` | `blast.rs` | `BlastOnDeathPlugin` |
| `ComeBack`, `TellRevived`, `Revived` | `revive.rs` | `ComeBackPlugin`, `TellRevivedPlugin` |
| `HealOnTouch` | `pickup.rs` | `HealOnTouchPlugin` |

## Step 1: health

The gardener is a kind (one file, `src/kinds/gardener.rs`; kinds are explained in
[The workflow](workflow/README.md)). Its `setup` gives every gardener its components.
The engine's come first, then the rules:

From `examples/thicket/src/kinds/gardener.rs`, lines 108-121:

```rust
entity.insert((
    Model::prop("Gardener"),
    MoveIntent::default().speeds(speed, speed, speed),
    FaceMovement::default(),
    Collider::sphere(0.35)
        .with_offset(Vec3::Y * 0.5)
        .with_layers(layer::GARDENER, 0),
    Wish::default(),
    // The rules.
    Health::new(fields.number("Health")).invulnerable_for(fields.number("Safe")),
    Team(side::GARDENER),
    back,
    TellRevived::default(),
));
```

`Health::new(5.0)` is five of five. The whole rule is this system of the library's
(`health.rs`), which `HealthPlugin` adds:

From `crates/rules/src/health.rs`, lines 176-196:

```rust
for hit in hits.read() {
    let Ok(mut health) = healths.get_mut(hit.target) else {
        continue;
    };
    // (Asked before `take`, which would mark the health as changed.)
    if health.safe > 0.0 || health.now <= 0.0 || !health.take(hit.damage.amount) {
        continue;
    }
    hurt.write(Hurt {
        target: hit.target,
        attacker: hit.attacker,
        damage: hit.damage,
        left: health.now,
    });
    if health.now <= 0.0 {
        died.write(Died {
            entity: hit.target,
            by: hit.attacker,
        });
    }
}
```

Line by line:

1. It reads the frame's `HitLanded`s. A hit on something without a `Health` is skipped:
   the hit still landed, and whatever else reads hits still hears it.
2. A target that is in its time without harm, or already dead, is skipped.
3. Otherwise the amount is taken, and a **`Hurt`** message says how much is left.
4. If that brought it to nothing, a **`Died`** message is sent, once.

Nothing is despawned, nothing is pushed, no sound is played. Those are other rules,
each of which reads `Hurt` or `Died`.

| Message of the library | Sent when | Fields |
|---|---|---|
| `Hurt` | a hit lowered a `Health` | `target`, `attacker`, `damage` (as it was taken), `left` |
| `Died` | a `Health` reached nothing | `entity`, `by` |

`health.take(amount)` takes health the same way for harm that is no hit (a fall),
`health.heal(amount)` gives it back, and `health.fraction()` is what is left from 0
to 1.

## Step 2: showing it

The bar at the top of the screen is the engine's [`Bar`](ui.md), drawn by its
`UiPlugin`: a game without that plugin has the component and no picture of it. The game writes the
gardener's health into it, in a system that runs only for a health that changed:

From `examples/thicket/src/lib.rs`, lines 203-221:

```rust
/// The bar shows the gardener's health, written only when the health changes.
fn hud(
    gardeners: Query<(&Health, &Gardener), Changed<Health>>,
    mut bars: Query<&mut Bar, With<HealthBar>>,
    mut lines: Query<&mut Text, With<Line>>,
    mut story: ResMut<Story>,
) {
    for (health, _) in &gardeners {
        for mut bar in &mut bars {
            if bar.value != health.fraction() {
                bar.value = health.fraction();
                story.bar.push(bar.value);
            }
        }
        for mut line in &mut lines {
            line.text = format!("health {} of {}", health.now, health.max);
        }
    }
}
```

`Changed<Health>` works because the library's system is careful not to write a health
it does not change (the two comments "looked at before it is written" in `health.rs`
are about this). In the self-play the bar is given six values, in this order: 0.8,
0.6, 0.2, 0.6, 0 and 1. The rest of the page is where each comes from.

## Step 3: a time without harm

The gardener's `Health` was made with `.invulnerable_for(0.6)`: after a hit that
counts, no other counts for 0.6 seconds. The hits still *land* (the engine sends
`HitLanded`, and a clang could be played), they do not *hurt* (no `Hurt`).

The game shows it with the spore pods. The gardener stands by the first of a row; the
first pod's burst takes 2, and the second pod's burst reaches the gardener one frame
later:

```text
the gardener was hurt [(165, 1.0, 0, 4.0), (225, 1.0, 0, 3.0), (585, 2.0, 4, 1.0), (931, 5.0, 4, 0.0)]
  ok    the first burst took 2 of spores from the gardener: 1 left
  ok    the second burst landed on the gardener a frame later and did not hurt: the time without harm
```

Each entry is the frame the `Hurt` was read on, the amount, the kind and what was
left. Frame 585 has the first burst. Frame 586 has a `HitLanded` on the gardener and
no `Hurt`. Without the 0.6 seconds the gardener, who had 1 left, would have died there.

The first two entries are the beetle's bites, 60 frames apart: a second, longer than
the 0.6, so both count.

## Step 4: kinds of damage, a shell and a weakness

To the engine `Damage::kind` is a number. The library gives two of them names and
leaves the rest to you:

From `crates/rules/src/resist.rs`, lines 25-30:

```rust
pub mod kind {
    /// The kind of a blade, a fist, a fall: 0, what a `Damage` is unless `of_kind`
    /// says otherwise.
    pub const PHYSICAL: u8 = 0;
    /// The kind of fire: 1.
    pub const FIRE: u8 = 1;
```

Thicket adds one of its own:

From `examples/thicket/src/lib.rs`, lines 78-80:

```rust
/// A kind of damage of this game's own: spores. The first number the library leaves
/// to games.
pub const SPORE: u8 = kind::OWN;
```

A `Resistance` on a target says what share of each kind it takes. The beetle's shell
lets a quarter of a blow through, and the mossling takes fire twice. Each is one line
of its kind's `setup`:

From `examples/thicket/src/kinds/beetle.rs`, lines 98-102:

```rust
// The rules.
Health::new(fields.number("Health")),
Resistance::NONE.taking(kind::PHYSICAL, fields.number("Shell")),
Team(side::PESTS),
DespawnOnDeath::after(0.3),
```

From `examples/thicket/src/kinds/mossling.rs`, lines 39-42:

```rust
Health::new(fields.number("Health")),
Resistance::NONE.taking(kind::FIRE, fields.number("Burns")),
Team(side::PESTS),
DespawnOnDeath::after(fields.number("Stays")),
```

The rule is a system that changes each hit where it lies in the list, before health
reads it:

From `crates/rules/src/resist.rs`, lines 103-112:

```rust
pub fn resist(mut hits: MessageMutator<HitLanded>, resistances: Query<&Resistance>) {
    for hit in hits.read() {
        if let Ok(resistance) = resistances.get(hit.target) {
            let share = resistance.share_of(hit.damage.kind);
            if share != 1.0 {
                hit.damage.amount *= share;
            }
        }
    }
}
```

What the game prints:

```text
the beetle was hurt [(65, 1.0, 1, 5.0), (65, 3.0, 1, 2.0), (191, 0.5, 0, 1.5), (212, 0.5, 0, 1.0), (233, 0.5, 0, 0.5), (254, 0.5, 0, 0.0)], died Some(254), gone Some(273)
  ok    the jar struck the beetle: 1 of fire and the embers' 3, both in one frame and whole through the shell
  ok    the hoe's 2 was half a point to it, four times: 1.5, 1, 0.5 and nothing left
the mossling in the open was hurt [(422, 2.0, 1, 2.0), (422, 6.0, 1, 0.0)]
  ok    the mossling in the open took the jar's 1 as 2 and the embers' 3 as 6, and died
```

The jar's fire goes through the beetle's shell whole: 1 and 3. The hoe's 2 arrives as
0.5, four times. The mossling takes the same jar as 2 and 6.

A hit carries one kind. An attack of two kinds is two hits: the jar is a `Projectile`
of 1 fire with a blast of 3 fire where it ends ([step 8](#step-8-what-stays-the-engines-the-blast)).

## Step 5: sides

Before the engine sends a hit, it asks the game whether it may. The question is a
component of the engine's, `HitGate`: a number and a function.

When the attacker and the target both have one, the attacker's function is called
with the two numbers. `false`: there is no hit. No `HitLanded`, a projectile flies on
through without using up a pierce, and a swing has not counted the target.

The library's `Team` is the smallest rule on it, "the two numbers differ":

From `crates/rules/src/team.rs`, lines 41-54:

```rust
/// What a [`Team`]'s [`HitGate`] asks: a hit is sent when the two teams differ.
pub fn other_team(attacker: u32, target: u32) -> bool {
    attacker != target
}

fn put_gate(mut world: DeferredWorld, context: HookContext) {
    let Some(&Team(team)) = world.get::<Team>(context.entity) else {
        return;
    };
    world.commands().entity(context.entity).insert(HitGate {
        key: team as u32,
        sends: other_team,
    });
}
```

`Team(1)` on an entity puts `HitGate { key: 1, sends: other_team }` on it. There is no
plugin and no system: the component is the whole rule.

In thicket the gardener is on side 1 and so is the scarecrow. The hoe attacks for the
gardener (`.owned_by(gardener)` on its `Hitbox`), so the gardener's gate is asked:

```text
the hoe swung at the scarecrow on frame 825; hits on it [(931, 5.0, 4)]
  ok    the hoe passed through the scarecrow, which is on the gardener's side: no hit was sent
```

The one hit on the scarecrow, on frame 931, is the deathcap's burst. A pod has no
`Team`, so it has no gate, and nothing is asked: spores hurt every side.

## Step 6: what a death does

`Died` is a message. Whatever should happen at a death is a system that reads it. The
library has three, each a component with its plugin:

| Component | What it does when its entity dies |
|---|---|
| `DespawnOnDeath::after(seconds)` | The entity is despawned that long after |
| `SoundOnDeath::new(sound)` | Plays a sound (a [`Cue`](audio.md)) |
| `BurstOnDeath::new(emitter, count)` | Throws particles from where it stands |

Thicket uses the first: a beetle lies for 0.3 seconds, a pod is gone at once. The
other two are shown by `examples/reactions`:

From `examples/reactions/src/lib.rs`, lines 305-307:

```rust
SoundOnDeath::new(groan),
BurstOnDeath::new(smoke, SMOKE).with_offset(Vec3::Y * 0.2),
DespawnOnDeath::after(STAY),
```

A death of one frame is answered in the next: `Died` is sent at the very end of a
frame, and these read it after the game's `Update` of the following one. So the beetle
that died on frame 254 with `DespawnOnDeath::after(0.3)` is gone on frame 273: 18
frames of waiting, and one for the death to be read.

Each takes `.of(entity)` to answer the death of *another* entity: a health bar that
goes when its owner dies.

## Step 7: bursting at death

A spore pod bursts when it dies. The blast is the engine's: who is in reach, how far
each is, which wall is in the way. *When* it goes off is the rule, and the rule is one
loop of the library's (`blast.rs`):

From `crates/rules/src/blast.rs`, lines 92-103:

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

`Blasts` is a system parameter of the engine's: `set_off` applies a `Blast` once at a
place, and sends the same messages a `Blast` on an entity would. A blast for any other
moment of your game (a fuse, a switch) is the same loop over another message.

The pod's `setup`:

From `examples/thicket/src/kinds/sporepod.rs`, lines 40-54:

```rust
let burst = Damage::new(fields.number("Burst"))
    .of_kind(SPORE)
    .with_knock(fields.number("BurstKnock"));
entity.insert((
    Model::prop("Sporepod"),
    Collider::sphere(0.28)
        .with_offset(Vec3::Y * 0.7)
        .with_layers(layer::PEST, 0),
    Health::new(1.0),
    BlastOnDeath::new(
        Blast::new(fields.number("BurstRadius"), burst).with_falloff(Falloff::None),
    ),
    // Gone in the frame it bursts, after bursting.
    DespawnOnDeath::after(0.0),
));
```

Three pods stand in a row, 1.2 metres apart. One blow of the hoe kills the first:

```text
the pods died [Some(584), Some(585), Some(586)], burst [Some(585), Some(586), Some(587)], gone [Some(585), Some(586), Some(587)]
  ok    one blow killed the first pod; it burst the frame after it died, the second a frame later, the third a frame after that
  ok    each pod was gone in the frame it burst
```

A frame apart, not all at once: a burst's hits are taken by health at the end of its
frame, and the deaths they cause are answered in the next. A long row goes up like a
fuse.

## Step 8: what stays the engine's: the blast

The ember jar shows the other half of the line. Where a jar ends, embers hurt
everything within 2.5 metres, less the further away, and nothing behind a wall. All of
that is geometry, and all of it is the engine's ([Blasts](blast.md)):

From `examples/thicket/src/kinds/gardener.rs`, lines 35-37:

```rust
/// And the embers where it breaks: 3 of fire at the middle, less further out, nothing
/// past two and a half metres, and nothing behind a wall.
pub const EMBERS: Blast = Blast::new(2.5, Damage::new(3.0).of_kind(kind::FIRE)).blocked_by_walls();
```

From `examples/thicket/src/kinds/gardener.rs`, lines 180-182:

```rust
// Where it ends, on a pest or on the ground: the embers, for the
// gardener, who is not burnt by them.
BlastOnHit::new(EMBERS.owned_by(entity)),
```

The game's part is the number 3 and the word fire. In the garden one mossling stands
in the open and one behind the hedge, 2.4 metres from where the jar breaks:

```text
the mossling behind the hedge was Some(2.3786185) m from the embers
  ok    the one behind the hedge was within the embers' 2.5 metres, and the hedge sheltered it: nothing landed
```

## Step 9: healing

A dewdrop gives 2 health to the gardener who walks into it. The engine says who
touches what ([`Overlaps`](collision.md)); the rule is the library's `HealOnTouch`
(`pickup.rs`):

From `crates/rules/src/pickup.rs`, lines 72-87:

```rust
for (entity, mut pickup) in &mut pickups {
    for other in overlaps.touching(entity) {
        let Ok(mut health) = healths.get_mut(other) else {
            continue;
        };
        if health.is_dead() || health.now >= health.max {
            continue;
        }
        health.heal(pickup.amount);
        pickup.taken += 1;
        if !pickup.stays {
            commands.entity(entity).try_despawn();
            break;
        }
    }
}
```

Someone whole walks through it and it stays. The dewdrop's kind gives it the rule and
a shape to be touched by, a trigger that notices the gardener's layer:

From `examples/thicket/src/kinds/dewdrop.rs`, lines 25-32:

```rust
entity.insert((
    Model::prop("Dewdrop"),
    HealOnTouch::new(fields.number("Heals")),
    Collider::sphere(0.4)
        .with_offset(Vec3::Y * 0.3)
        .with_layers(layer::PICKUP, layer::GARDENER)
        .as_trigger(),
));
```

```text
  ok    the dewdrop gave 2 and was gone: the bar went from a fifth to three fifths
```

## Step 10: coming back

The deathcap is a pod with two values of its own in the level file (`Burst` = 5,
`BurstRadius` = 3). The gardener, who has 3, hoes it and dies. A second and a half
later the gardener stands at the gate, whole.

`ComeBack` is the rule, and the gardener's `setup` makes it from two of its fields:

From `examples/thicket/src/kinds/gardener.rs`, lines 106-107:

```rust
let mut back = ComeBack::after(fields.number("Back"));
back.at = fields.entity("Gate");
```

The library's system counts the wait down from the `Died`, then calls
`health.revive(max)` and moves the entity to the place of the one it names. `revive`
answers `true` when it stood something up, leaves the living alone, and starts the time
without harm, so that what killed the gardener does not do so again at once. (`heal`
starts none, and it raises the dead as well: it is a plain addition. That is why
`HealOnTouch` in step 9 asks `is_dead` first, and why a slow healing of your own should.)

`TellRevived` beside the `Health` makes the library send a **`Revived`** message when
that happens, however it happened (`revive`, `reset`, or the game writing `now`):

```text
the gardener fell at Some(Vec3(-4.9983406, 0.0, -2.2538269)), lay at Some(Vec3(-4.9983406, 0.0, -2.2538269)), revived [(1022, 83v0)], is at Some(Vec3(0.0, 0.0, 5.0)) with Some(5.0)
  ok    dead, the gardener lay where it fell
  ok    a second and a half after dying it stood at the gate, whole
```

Died read on frame 931, `Revived` read on frame 1022: 90 frames of waiting, and one
for the message to be read.

What "dead" means for everything else is also the game's. In thicket the gardener's
own system does nothing for a dead gardener, and the beetles stand still:

From `examples/thicket/src/kinds/gardener.rs`, lines 160-163:

```rust
if health.is_dead() {
    intent.stop();
    continue;
}
```

## Step 11: rules typed in Blender

The scarecrow's kind has no line about rules:

From `examples/thicket/src/kinds/scarecrow.rs`, lines 22-29:

```rust
fn setup(entity: &mut EntityCommands, _: &Fields) -> Self {
    entity.insert(
        Collider::cuboid(Vec3::new(0.2, 0.75, 0.2))
            .with_offset(Vec3::Y * 0.75)
            .with_layers(layer::PEST, 0),
    );
    Scarecrow
}
```

Its rules are custom properties on the object, as you would type them in Blender:
`Health` = 2, `Team` = 1, `KnockOnHit` = 1, `DespawnOnDeath` = 0.5, `Resistance` = 0
with `ResistanceKind` = 1. These are the library's properties, not the engine's, so
the game registers them. Each rule has a function that does it:

From `examples/thicket/src/lib.rs`, lines 132-139:

```rust
// The rules' own Blender properties, for the objects that are set up in the file:
// each call registers a rule's properties with the game and describes them for the
// add-on (`assets/properties.json`).
rules::health::properties(&mut app);
rules::team::properties(&mut app);
rules::knock::properties(&mut app);
rules::resist::properties(&mut app);
rules::death::despawn_properties(&mut app);
```

Each call does two things. It tells the game that the property makes the component
(`app.property::<Health>("Health")`, [Your own properties](blender-properties.md#properties-that-become-components)). And it
describes the property (its type, its range, what it is for), which every build
writes into the game's `assets/properties.json`, where the Blender add-on finds it:
the properties appear in the add-on's panel under the heading "Rules".

```text
  ok    the scarecrow's rules were typed in Blender: 2 health, side 1, pushed by hits, gone 0.5 s after dying, no fire
  ok    and the scarecrow, 2.2 metres from it: spores are no side's, so it died too, and was gone 0.5 s later
```

| Property | Beside it | Registered by |
|---|---|---|
| `Health` | `Invulnerable` | `rules::health::properties` |
| `Team` | | `rules::team::properties` |
| `HurtScale` | | `rules::part::properties` |
| `Resistance` | `ResistanceKind` | `rules::resist::properties` |
| `KnockOnHit` | `KnockDrag`, `HitKind`, `MinDamage` | `rules::knock::properties` |
| `DespawnOnDeath` | | `rules::death::despawn_properties` |
| `SoundOnDeath` | `DeathSoundVolume` | `rules::death::sound_properties` |
| `BurstOnDeath` | `DeathBurstCount` | `rules::death::burst_properties` |
| `BlastOnDeath` | the engine's `BlastDamage`, `BlastKind` and the rest | `rules::blast::properties` |
| `ComeBack` | `ComeBackAt` | `rules::revive::properties` |
| `HealOnTouch` | | `rules::pickup::properties` |

## Step 12: parts, and the push of a hit

Two more rules are in the library, which thicket has little use for.

**A part that hurts more.** `Hurtbox::of(owner)` on a collider is the engine's: it
says the collider is a part of `owner`, so that a blade through body and head is one
hit. `HitLanded::collider` names the part. What a part is *worth* is a rule: the
library's `HurtScale(2.0)` beside the `Hurtbox`, and `HurtScalePlugin`, which
multiplies each hit by the scale of the part it landed on, before resistance and
health:

From `crates/rules/src/part.rs`, lines 48-54:

```rust
pub fn scale_parts(mut hits: MessageMutator<HitLanded>, scales: Query<&HurtScale>) {
    for hit in hits.read() {
        if let Ok(scale) = scales.get(hit.collider) {
            hit.damage.amount *= scale.0;
        }
    }
}
```

**The push.** `KnockOnHit::new(1.0)` on a target: each hit pushes it by the hit's
`knock`, away from the surface that was hit, and it slows to rest. On a character the
engine walks, use `.carried()` and hand the push to the character's own movement. The
scarecrow has one from its property; `examples/reactions` measures one (a ball's knock
of 4 moves a dummy half a metre).

## When the rules run

All of it happens in `PostUpdate`, around the engine's own work there. A hit made this
frame is taken by health this frame, and the game reads `Hurt` and `Died` in its next
`Update`.

| Order | Who | What |
|---|---|---|
| 1 | the engine: `Ps2Systems::Jobs` | Characters walk, projectiles fly, hit windows open; the engine's reactions to last frame's hits |
| 2 | the library: `RuleSet::React` | The answers to last frame's deaths: sounds, particles, bursts, the wait to come back. The push of last frame's hits |
| 3 | the library: `RuleSet::CleanUp` | `DespawnOnDeath`: after everything that answers a death |
| 4 | Bevy | Transforms are passed down to children |
| 5 | the engine: `Ps2Systems::LateJobs` | What touches what; hit areas and shots send their hits; then blasts send theirs |
| 6 | the library: `RuleSet::Parts` | `HurtScale` changes the frame's hits |
| 7 | the library: `RuleSet::Resist` | `Resistance` changes them |
| 8 | the library: `RuleSet::Health` | `Health` takes them; `Hurt`, `Died` and `Revived` are sent |
| 9 | the library: `RuleSet::Touch` | `HealOnTouch` |

The sets are the library's, and public: a system of your own goes between them by
name.

From `examples/thicket/tests/guide.rs`, lines 81-85:

```rust
// After the library's resistance, before its health.
app.add_systems(
    PostUpdate,
    armour.after(RuleSet::Resist).before(RuleSet::Health),
);
```

One consequence to know. The engine's reactions with a condition on the amount
(`HitWhen::at_least`) run in step 1. A hit of a hit area, a shot or a blast is sent in
step 5 and heard by them in step 1 of the next frame: they read it as the rules left
it, after parts and resistance. A projectile flies in step 1, and a reaction that
comes after it in the same step hears its hit at once, as the attack sent it. If a
condition must be about what was *taken*, read `Hurt` in a system of your own.

## Writing your own

You do not need the library. A rule is a system that reads `HitLanded`, and three
things make it work:

1. **Say that hits will be read.** The engine makes `HitLanded` known when the first
   hit area or projectile appears. A reader that runs before that stops the game with
   "Message not initialized". `bevy_ps2::expect_hits` makes it known at once.
2. **Add your own messages** with `app.add_message`, for the same reason.
3. **Run after `Ps2Systems::LateJobs`**, where the frame's hits are all there.

Health as three hearts, where every hit takes one whatever its amount:

From `examples/thicket/tests/guide.rs`, lines 25-60:

```rust
/// How many hearts are left. No fractions, no time without harm.
#[derive(Component)]
pub struct Hearts(pub u8);

/// What the rest of the game reads when something is out of hearts.
#[derive(Message, Clone, Copy)]
pub struct Fainted(pub Entity);

/// The rule: every hit takes one heart, whatever its amount.
fn lose_hearts(
    mut hits: MessageReader<HitLanded>,
    mut hearts: Query<&mut Hearts>,
    mut fainted: MessageWriter<Fainted>,
) {
    for hit in hits.read() {
        let Ok(mut hearts) = hearts.get_mut(hit.target) else {
            continue;
        };
        if hearts.0 == 0 {
            continue;
        }
        hearts.0 -= 1;
        if hearts.0 == 0 {
            fainted.write(Fainted(hit.target));
        }
    }
}

/// What `main` calls, once.
pub fn add_hearts(app: &mut App) {
    // A reader of hits may run before anything that sends one exists.
    bevy_ps2::expect_hits(app.world_mut());
    app.add_message::<Fainted>()
        // After the engine's late jobs: the frame's hits are all there.
        .add_systems(PostUpdate, lose_hearts.after(Ps2Systems::LateJobs));
}
```

A rule that changes a hit before another rule reads it uses `MessageMutator`. Armour
that takes a fixed amount off every blow, placed before the library's health:

From `examples/thicket/tests/guide.rs`, lines 68-78:

```rust
#[derive(Component)]
pub struct Armour(pub f32);

/// `MessageMutator` reads the frame's hits and may write to each where it lies.
fn armour(mut hits: MessageMutator<HitLanded>, armours: Query<&Armour>) {
    for hit in hits.read() {
        if let Ok(armour) = armours.get(hit.target) {
            hit.damage.amount = (hit.damage.amount - armour.0).max(0.0);
        }
    }
}
```

And sides that are not "the numbers differ" are another function for the engine's
`HitGate`:

From `examples/thicket/tests/guide.rs`, lines 98-108:

```rust
/// Guards and townsfolk never hit each other; bandits hit, and are hit by, everyone.
pub fn at_war(attacker: u32, target: u32) -> bool {
    attacker == BANDIT || target == BANDIT
}

fn setup(mut commands: Commands) {
    commands.spawn(HitGate {
        key: GUARD,
        sends: at_war,
    });
}
```

All three are compiled and tested in `examples/thicket/tests/guide.rs`.

For a rule that sends hits of its own (a trap, a spell), ask the same questions the
engine asks, with its system parameter `HitSides`: `sides.target_of(attacker,
collider)` gives the entity the collider is a part of, or `None` when the attacker's
gate refuses the hit. Then write the `HitLanded` yourself, and every rule answers it
like any other hit.

## Try changing

Each row was run with `./x pc thicket --release --test`; the right column is what the
game printed.

| Change | In | What happens |
|---|---|---|
| `Field::number("Safe", 0.0)` instead of `0.6` | `kinds/gardener.rs` | The second pod's burst, one frame after the first, hurts too: 1 left, then 0, and the gardener is dead long before the deathcap |
| `Field::number("Back", 0.5)` instead of `1.5` | `kinds/gardener.rs` | Dead at frame 931, back at the gate at frame 962 instead of 1022 |
| Take out `Team(side::GARDENER)` | `kinds/gardener.rs` | The hoe hits the scarecrow for 2 and it dies of it: the gate is asked only when both have a side |
| `Field::number("Shell", 1.0)` instead of `0.25` | `kinds/beetle.rs` | The hoe's first blow takes 2, not 0.5: the beetle dies at frame 191, not 254, and bites once, not twice |
| Take out `.blocked_by_walls()` | `kinds/gardener.rs` | The embers hit two mosslings: the one behind the hedge as well |
| `DespawnOnDeath::after(1.0)` instead of `0.0` | `kinds/sporepod.rs` | Each pod bursts when it did and lies there for a second more |
| `Falloff::Linear` instead of `Falloff::None` | `kinds/sporepod.rs` | The first burst takes 1.19 from the gardener, not 2, and too little from the next pod: the chain stops after one |
| `.staying()` after `HealOnTouch::new(..)` | `kinds/dewdrop.rs` | The dewdrop stays and heals again: the bar goes on from 0.6 to 1 |
| `SPORE: u8 = kind::FIRE` instead of `kind::OWN` | `lib.rs` | The deathcap's burst reaches the scarecrow as a hit of 0, because it takes no fire: it stands |
| Take out `ResistancePlugin` | `lib.rs` | Every `Resistance` is still there and does nothing: the shell is gone, and the mossling takes 1 and 3 from fire instead of 2 and 6 |
| Take out `rules::team::properties(&mut app)` | `lib.rs` | The scarecrow's `Team` from Blender becomes no component, so the hoe hits it |
| Take out `HealthPlugin` | `lib.rs` | The game stops with "Message not initialized": its systems read `Hurt`, and nothing makes it known |

Most of these make some of the example's checks fail. That is what the checks are for:
put the line back when you have seen it.

## Common mistakes

| What you see | Why | What to do |
|---|---|---|
| A component of the library does nothing | Its plugin was not added: the component is data nobody reads | Add the plugin in `main` |
| The game stops at its first frame with "Message not initialized" | A system reads `Hurt`, `Died` or `Revived`, and no plugin that adds the message is in the game | Add the plugin (`HealthPlugin` for `Hurt` and `Died`, `TellRevivedPlugin` for `Revived`), or `app.add_message::<Died>()` |
| The same for `HitLanded` in a system of your own | The engine makes it known only when the first hit area or projectile appears | `bevy_ps2::expect_hits(app.world_mut())` in `main` |
| The build says a property of a level is unknown: `Health`, `Team` | They are the library's, and the game has not registered them | `rules::health::properties(&mut app)` and its like, in `main` |
| Friends still hit each other | Only one of the two has a `Team`: the gate is asked when both have one | Give both sides a `Team` |
| A blade's own side is not respected | The `Hitbox` is on a child, and the child has no `Team` | `.owned_by(character)` on the `Hitbox`: the owner's gate is asked |
| The dead stand up by themselves | A healing system of yours calls `heal` on everything: it adds to a health of 0 like to any other | Skip `health.is_dead()`, as `HealOnTouch` does; to raise the dead on purpose, `health.revive(amount)` or the `ComeBack` rule |
| A reaction of your own to `Died` runs a frame late | It reads the message in `Update`, the frame after it was sent | That is the frame the library's own reactions answer in; to be earlier, run in `PostUpdate` after `RuleSet::Health` |
| A thing with `DespawnOnDeath::after(0.0)` never bursts | Your own death system runs after `RuleSet::CleanUp` | Put it `.in_set(RuleSet::React)` |

## Used in

Every example in which `rules::` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `rules::` at `examples/blast/src/lib.rs` line 235 | Health, resistance and the push for its dummies, and barrels that burst when they die |
| [`playground`](blender/playground.md#the-playground-example) | `rules::` at `examples/playground/src/lib.rs` line 124 | Registers seven rules, so that all of them are typed in Blender |
| [`thicket`](rules/thicket.md#the-thicket-example) | `rules::` at `examples/thicket/src/lib.rs` line 135 | The game of this page: a rule at a time |

## What it costs

**A game without the library pays nothing.** `hello`, `quads` and `rally` are byte for
byte the size they were when the rules were in the engine, on the console and on the
web.

**A game pays for the plugins it adds, and for no other.** One plugin added to
`examples/hitboxes`, built for the console for release, and compared with the same
program without it:

| Plugin | KiB | Remark |
|---|---|---|
| `HealthPlugin` | 56 | The first rule: with it come the order of the rules, and the messages `Hurt` and `Died`. Added to `quads`, 54 |
| `ResistancePlugin` | 8 | |
| `HurtScalePlugin` | 7 | |
| `KnockPlugin` | 10 | |
| `DespawnOnDeathPlugin` | 12 | |
| `SoundOnDeathPlugin` | 12 | `hitboxes` plays no other sound |
| `BurstOnDeathPlugin` | 53 | It brings the engine's particles into a game that had none |
| `BlastOnDeathPlugin` | 45 | It brings the engine's blast into a game that had none |
| `ComeBackPlugin` | 11 | |
| `TellRevivedPlugin` | 17 | One message more, `Revived` |
| `HealOnTouchPlugin` | 12 | |
| All of them | 235 | Less than the sum: they share code |

These are the plugins alone. The line that spawns a component costs a few KiB more, as
for any component. `Team` has no plugin; it costs what spawning it costs.

**A rule is a Bevy system, and a system costs more program than one of the engine's
jobs.** The engine keeps its own features on one list that a single system runs,
because each system of Bevy's brings 10 to 20 KiB
([Program size](inside/program-size.md#2-the-fix-features-become-jobs)). The library
does not do that: a rule should look like the code you would write yourself. So the
examples that use these rules grew when the rules left the engine:

| Console program | Rules in the engine | Rules in the library |
|---|---|---|
| `hitboxes` | 2238 KiB | 2266 KiB |
| `projectiles` | 2041 KiB | 2074 KiB |
| `reactions` | 2550 KiB | 2592 KiB |
| `blast` | 2566 KiB | 2611 KiB |
| `moves` | 1969 KiB | 1971 KiB |

`thicket`, with eight of the plugins, a level, kinds, particles and a health bar, is
3221 KiB of the 4096 there are; 277 of them are the engine's `UiPlugin`, which
draws the bar.

If your game is short of memory, put two rules of yours in one system: that is the
saving the engine's list makes, and with your own rules nothing stands in the way.

**Time**: each system looks at the frame's messages, or at each of its components once
a frame. Nothing is allocated for a hit or a death. It has not been measured on a
console yet: `console-todo/rules.md` says what to measure.

## Where to read on

- The other pages of this chapter have each rule with its settings, its Blender property,
  its costs and the examples that use it: [Health, healing and coming
  back](rules/health.md), [Sides, parts and kinds of damage](rules/sides-and-kinds.md),
  [Pushes, and what a death does](rules/pushes-and-deaths.md).
- [The `thicket` example](rules/thicket.md): how to play it, and what its checks prove.
- [The rules library: every component](rules-reference.md): for looking things up.
- [Hits](hits.md): hit areas, projectiles, shots, and the engine's
  [reactions](hits/reactions.md) to a hit.
- [Blasts](blast.md): damage over an area.
- [The workflow](workflow/README.md): kinds, fields, and properties from Blender.
- `crates/rules/src/`: the rules themselves, each a file you can read in a minute.
