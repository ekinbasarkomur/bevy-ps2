# Hits: hit areas, damage and projectiles

A blade that cuts, a fist, a thrown ball, a bullet: each is something that carries
**damage** and meets a **target**. This chapter shows how to build all of them from
components. You put a component on an entity and set its numbers; the engine does the
work each frame and tells you what happened with messages. You do not ask hit queries
yourself and you do not count who was hit.

![Seen from a little above: a blue figure with a blade, a dark ball in front of it, a pink ball to its right, two white balls beside and behind it, and further right a second blade across a thin post; the top line reads TOUGH 80 AFTER 100 POST 90 HITS 7](images/hits/three-swings.png)
*`hitboxes` after three swings of the fencer on the left. The dummy in front took
three hits of 10 and is dead (dark). The pink one was hit three times too, but was
safe from the second. The two white ones were never in the cut.*

**Console status.** Nothing in this chapter has been run on a console yet. It passes
its checks on a PC and in a browser, and it is built and linked for the console
([console-todo/hits.md](../console-todo/hits.md) lists what to measure there).

A target's shape is its [`Collider`](reference.md#collider). If you have not met
colliders and [layers](glossary.md#collision-and-physics) yet, read
[Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers)
first.

## In this chapter

| You want | Put this on an entity | The engine answers with | Part |
|---|---|---|---|
| Something that can be hurt | [`Health`](reference.md#health) and a `Collider` | messages `Hurt`, `Died` | [Health and damage](#health-and-damage) |
| Friends that do not hurt each other; a head that hurts twice as much | [`Team`](reference.md#team), [`Hurtbox`](reference.md#hurtbox) | | [Who can hurt whom](#who-can-hurt-whom) |
| To know what happened | a `MessageReader` | `HitLanded`, `Hurt`, `Died`, `ProjectileStopped`, `Shot` | [Reading the messages](#reading-the-messages) |
| A blade, fist or foot that hurts, only during the cut | [`Hitbox`](reference.md#hitbox), [`HitboxWindow`](reference.md#hitboxwindow) | `HitLanded` | [Hit areas on a blade](hits/hit-areas.md) |
| A ball or an arrow that flies | [`Projectile`](reference.md#projectile), or a [`Launch`](reference.md#launch) on the muzzle | `HitLanded`, `ProjectileStopped` | [Projectiles](hits/projectiles.md#projectiles) |
| A bullet that arrives at once | [`Shoot`](reference.md#shoot) on the muzzle | `HitLanded`, `Shot` | [Shots that arrive at once](hits/projectiles.md#shots-that-arrive-at-once) |
| What is under the crosshair | [`AimProbe`](reference.md#aimprobe) on the camera | the component `Aimed` | [What is under the crosshair](hits/projectiles.md#what-is-under-the-crosshair) |
| A sound, sparks, a blink or a push when it is hit; gone after it dies | the reaction components | nothing to read | [Reactions](hits/reactions.md) |
| A bomb, a burning blade, a rocket: damage over an area; fire that hurts some things less | [`Blast`](reference.md#blast), [`Resistance`](reference.md#resistance) | `BlastHit`, `Blasted` | [Blasts](blast.md) |
| To ask the hit queries yourself | `Overlaps`, `View::aimed_at` | | [Shots, swings and aiming](aim.md) |

The same components can come from custom properties on a Blender object:
[`Health` and `Invulnerable`](#the-health-and-invulnerable-properties),
[`Team`](#the-team-property), [`Hurtbox` and `HurtScale`](#the-hurtbox-and-hurtscale-properties),
[the `Hitbox` family](hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties),
[the `HitboxWindow` family](hits/hit-areas.md#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties)
and [the `KnockOnHit` family](hits/reactions.md#the-knockonhit-knockdrag-hitkind-and-mindamage-properties).
`Projectile`, `Launch`, `Magazine`, `Shoot` and `AimProbe` have no property: a game
puts those on in code when it fires.

Two examples are read through from their first line:
[`hitboxes`](hits/hit-areas.md#the-hitboxes-example) (a figure whose blade hurts only
during the cut of its attack animation) and
[`projectiles`](hits/projectiles.md#the-projectiles-example) (six lanes of balls and
shots). Both check themselves: `./x pc hitboxes --release --test`.

## Health and damage

Something that can be worn down has a `Health`: a number that hits lower, and that
says when it has reached zero. Whatever hits carries a
[`Damage`](reference.md#damage): how much, of which kind, and how hard it pushes.

### The smallest working code

The dummies of `examples/hitboxes` are balls with health:

From `examples/hitboxes/src/lib.rs`:

```rust
    for (name, (_, at), health, safe) in DUMMIES {
        commands.spawn((
            Dummy(name),
            Health::new(health).invulnerable_for(safe),
            Collider::sphere(DUMMY_RADIUS).with_layers(DUMMY, 0),
            Mesh3d::new(ball, Color(240, 240, 240)),
            Transform::from_translation(at),
        ));
    }
```

- `Health::new(health)` is whole at that number (25 for the dummy in front, 100 for
  the others).
- `Collider::sphere(...).with_layers(DUMMY, 0)` is the shape that can be hit, and the
  layer it is on. Without a collider nothing can meet it. The mask of 0 means the
  dummy notices nothing itself.

The blade's damage is a constant:

From `examples/hitboxes/src/lib.rs`:

```rust
const SLASH: Damage = Damage::new(10.0).with_knock(2.0);
```

and the game reads what happened:

From `examples/hitboxes/src/lib.rs`:

```rust
    story.hits.extend(hits.read().copied());
    story.died.extend(died.read().copied());
    for hurt in hurts.read() {
        story.hurts.push(*hurt);
        if let Ok((_, _, health, Some(mut mesh))) = dummies.get_mut(hurt.target) {
            let left = (health.fraction() * 200.0) as u8;
            mesh.color = if health.is_dead() {
                Color(60, 50, 50)
            } else {
                Color(240, 40 + left, 40 + left)
            };
        }
    }
```

`hits`, `hurts` and `died` are `MessageReader`s for the three messages below. The
game colours the dummy by `health.fraction()`, what is left from 0 to 1 (the number a
[bar](ui/hud.md#panels-bars-and-icons) wants), and darkens it when `health.is_dead()`.

### What happens at a hit

When a hit area, a projectile or a shot meets a target, three things happen in this
order:

1. A **`HitLanded`** message is sent: who attacked, who was hit, the damage, the point
   and the direction the surface faces there. It is sent for every target, with or
   without `Health`.
2. If the target has `Health`, the damage's amount is taken from `health.now`, and a
   **`Hurt`** message says how much is left.
3. If that brought it to zero, a **`Died`** message is sent, once. Later hits on the
   dead still send `HitLanded`, and nothing else.

`Health` itself does nothing more. It does not despawn the dead and it does not push
anything: what dying is (an animation, a ragdoll, a respawn) is the game's. For the
usual answers there are components that need no system of yours: a sound, sparks, a
blink, a push, and "gone half a second after dying" are [reactions](hits/reactions.md).

### The kinds of damage

`Damage::kind` is a number. The engine names two, `Damage::PHYSICAL` (0, what a
`Damage` is unless told otherwise) and `Damage::FIRE` (1); a game's own start at
`Damage::OWN` (4). `Health` takes every kind alike. A target with a
[`Resistance`](blast/kinds-of-damage.md) takes a share of each kind, and a reaction
can answer one kind only.

### A time without harm after a hit

`Health::new(100.0).invulnerable_for(1.5)` is the "tough" dummy of the example: after
a hit that counts, no other counts for a second and a half. The hits still *land*
(you get `HitLanded`, for the clang of a blade on armour); they do not *hurt* (no
`Hurt`). The example's swings come a second apart, so its second swing lands on that
dummy and does nothing.

`health.safe` is the time left. A game can set it itself, for a dodge or a fresh
spawn: `health.safe = 0.4;`.

### Harm that is no hit, and healing

`health.take(amount)` takes health the way a hit does, for harm that is no hit (a
fall): nothing while safe or dead, and the safe time starts. It returns whether it
counted, and sends no message. `health.heal(amount)` gives health back, never past
`max`; it also brings the dead back. `examples/blast` makes everything whole again
on a button:

From `examples/blast/src/lib.rs`:

```rust
        for (mut health, mesh, dummy) in &mut healths {
            let max = health.max;
            health.heal(max);
```

A game can also write a `HitLanded` itself (a trap, a rule of its own), and `Health`
and the reactions take it like any other. `examples/moves` does, for a trap that only
pushes:

From `examples/moves/src/lib.rs`:

```rust
        hits.write(HitLanded {
            attacker: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            target,
            collider: target,
            damage: Damage::new(0.0).with_knock(KNOCK),
            point: at.translation + Vec3::X * 0.35,
            // From the target towards what hit it: it is pushed the other way, −x.
            normal: Vec3::X,
        });
```

### Settings and defaults

| `Damage` | Default | What it is |
|---|---|---|
| `Damage::new(amount)` | | How much health it takes |
| `kind`, `.of_kind(kind)` | 0, `Damage::PHYSICAL` | Which kind of damage, 0 to 255 |
| `knock`, `.with_knock(speed)` | 0 | How hard it pushes, in metres a second. Only a target with a [`KnockOnHit`](hits/reactions.md) moves |

| `Health` | Default | What it is |
|---|---|---|
| `Health::new(max)` | | Whole, with this much |
| `now` | `max` | What is left; 0 is dead |
| `max` | | What it is when whole |
| `invulnerable`, `.invulnerable_for(seconds)` | 0: every hit counts | After a hit that counts, the seconds during which no other does |
| `safe` | 0 | The seconds left during which no hit counts; counted down each frame |
| `.is_dead()`, `.fraction()` | | Whether nothing is left; what is left from 0 to 1 |
| `.take(amount)`, `.heal(amount)` | | See above |

### Try changing

Edits to `examples/hitboxes/src/lib.rs`; the example has 12 checks.

| Change | What you see | What the checks report |
|---|---|---|
| `DUMMIES`: the front dummy's `25.0` → `35.0` | Three hits of 10 leave it 5: it is still standing at the end, and no `Died` is sent | 10 passed, 2 failed: "three hits of 10 took the front dummy's 25 health, and it ...", "altogether: 7 hits, 6 of them hurt, 1 death" |
| `SLASH`: `Damage::new(10.0)` → `Damage::new(20.0)` | Two hits kill it; the third, on a dead dummy, is a `HitLanded` and no `Hurt` | 8 passed, 4 failed: "three hits of 10 took the front dummy's 25 health, and it ...", "a dummy safe for a second and a half was hurt by ...", "the swept hit area found the post between two frames, once; the other did not", "altogether: 7 hits, 6 of them hurt, 1 death" |

### Common mistakes

- **Nothing is ever hurt**: the entity has a `Health` and no `Collider`, or its
  collider is on a layer the attack's filter does not see, or it is a trigger (hits
  do not see triggers unless the filter says `.with_triggers()`).
- **`Hurt` arrives a frame late**: the engine takes the hits after the game's
  `Update`, so a system in `Update` reads them the frame after
  ([When things happen in a frame](#when-things-happen-in-a-frame)).
- **The dead are still there**: nothing despawns them unless the game does, or the
  entity has a [`DespawnOnDeath`](hits/reactions.md).
- **The message names an entity that is gone**: ask with `Query::get`, as the
  example's `dummies.get_mut(hurt.target)` does.
- **A negative damage heals past the whole**: `Health::take` only stops at 0. Use
  `heal` to give health back.

### Used in

Every example in which `Health`, `Damage`, `Hurt`, `Died` or `HitLanded` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `Health` at `examples/blast/src/lib.rs` line 214; `Damage` at line 65; `Hurt` at line 186; `Died` at line 187; `HitLanded` at line 185 | Dummies and barrels; the messages of every hit |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `Health` at `examples/hitboxes/src/lib.rs` line 182; `Damage` at line 50; `Hurt` at line 117; `Died` at line 118; `HitLanded` at line 116 | Dummies, one safe for a while after a hit |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `Health` at `examples/lifecycle/tests/pages.rs` line 172 | Not the engine's: a component of that name in a snippet its test compiles |
| [`moves`](characters/moves.md#the-moves-example) | `Damage` at `examples/moves/src/lib.rs` line 679; `HitLanded` at line 250 | A hit without damage that only pushes |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Health` at `examples/projectiles/src/lib.rs` line 238; `Damage` at line 81; `Hurt` at line 108; `Died` at line 109; `HitLanded` at line 107 | Targets; the messages of every hit |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Health` at `examples/reactions/src/lib.rs` line 282; `Damage` at line 59; `Died` at line 156; `HitLanded` at line 155 | Dummies that die and vanish |

### What it costs

Console status: **built for the console, not run on one yet**. A game without a
`Health` has none of this code. With one, each frame every `Health` is looked at once
(to count its safe time down) and each `HitLanded` of the frame is looked up once.
Nothing is allocated.

## The `Health` and `Invulnerable` properties

### What it does

Gives an object of a Blender scene [health](#health-and-damage): hits wear it down,
and messages say when it is hurt and when it dies.

### Where to put it in Blender

On the **object** that can be hurt: Object tab → Custom Properties → New, type Float
([Adding a custom property in Blender](blender-properties.md#adding-a-custom-property-in-blender)).
The game registers it once with `app.property::<Health>("Health")`, or nothing is
made.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Health` | a number | not there: no health | The health when whole (`Health::new`) |
| `Invulnerable` | a number, seconds | 0: every hit counts | The time without harm after each hit that counts (`.invulnerable_for`) |

### What it becomes in the game

`Health = 30` with `Invulnerable = 0.5` beside it becomes
`Health::new(30.0).invulnerable_for(0.5)` on the object's entity. The property gives
no shape: the entity still needs a `Collider` to be hit, and the game adds it in code
(a [`Trigger`](collision/colliders-and-triggers.md#the-trigger-property) property
makes a trigger, which hits do not see).

### Example

The three barrels of `examples/blast` are boxes of its level file, written by a
script as Blender would export them:

From `examples/blast/make-assets.py`:

```python
BARREL = {"Health": 10, "BlastOnDeath": 2.5, "BlastDamage": 30, "BlastKind": 1, "BlastKnock": 4, "BlastMask": 6}
```

The game registers the property, and gives each barrel the shape the file does not
say:

From `examples/blast/src/lib.rs`:

```rust
    .property::<Health>("Health")
    .property::<BlastOnDeath>("BlastOnDeath")
```

From `examples/blast/src/lib.rs`:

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

### The same from code

From `examples/hitboxes/src/lib.rs`:

```rust
            Health::new(health).invulnerable_for(safe),
```

### What the converter and the loader do

1. **Export**: Blender writes the properties into the object's `extras`.
2. **Build**: `tools/gltf2scene.py` (`properties_of`) writes each into the scene file
   as a number.
3. **Spawn**: the entity gets its `Properties`, and at once the rule the game
   registered runs (`on_properties` in `crates/bevy_ps2/src/properties.rs`): it calls
   `Health::from_property` in `crates/bevy_ps2/src/damage.rs`, which reads the number
   and looks for `Invulnerable` beside it.

### Try changing

The first two rows were run on `examples/blast`; the others follow from
`Health::from_property` and `take_hits` in `crates/bevy_ps2/src/damage.rs`.

| Change | What happens |
|---|---|
| `examples/blast/make-assets.py`: the barrels' `Health` → 100 | The shot hurts the first barrel and does not kill it: no barrel bursts, 9 blasts instead of 12. 4 checks fail |
| The same `Health` as text (`"lots"`) | No `Health` on the barrels: `value.number()?` gives up, without a message. Nothing can kill them, and none bursts. 4 checks fail |
| `Health = 0` | A `Health` that is dead from the start: no hit ever counts, and `Died` is never sent |
| `Invulnerable` as text | 0: every hit counts |
| `Invulnerable` on an object without `Health` | Nothing: it stays in `Properties` |
| The game does not call `app.property::<Health>("Health")` | No component; the number stays in the entity's `Properties` for the game to read |

### Common mistakes

- **The object has health and cannot be hit**: it has no `Collider`. Add one in code
  when the component appears (`Added<Health>`), as `blast` does for its barrels.
- **Nothing happens at all**: the game did not register the property.

### Used in

Every example in which `"Health"` or `"Invulnerable"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `"Health"` at `examples/blast/make-assets.py` line 15 | 10 on each barrel |

### Limits and messages

Console status: built for the console, not run on one yet. Nothing is printed for a
wrong value. `now` cannot be set apart from `max` by a property: an object always
starts whole.

## Who can hurt whom

Three things decide, from coarse to fine: layers, the owner and teams. A fourth,
`Hurtbox`, says that a collider is a part of something else.

**Layers.** Every hit area, projectile and shot has a `filter`
([`HitFilter`](aim.md#what-a-question-sees-hitfilter)): the layers it sees. A blade
with `HitFilter::mask(ENEMY)` passes through crates and friends as if they were not
there. Triggers are never hit unless the filter says `.with_triggers()`.

**The owner.** `.owned_by(player)` on a `Hitbox`, a `Projectile` or a `Shoot` names
who attacks. The owner is never hit by its own blade or ball, and the messages name
it: `HitLanded::attacker`, `Hurt::attacker`, `Died::by`. A `Launch` or a `Shoot`
makes its muzzle the owner unless told otherwise.

**Teams.** `Team(n)` on the attacker and on the target: the same number, no hit, and
no `HitLanded`. Something without a team can hit and be hit by anything its layers
allow. The team is looked for on the *attacker* (the owner, or the entity itself when
it has none), not on the blade or the ball. Use teams when layers are not enough: two
players on one side whose shots must pass each other.

In `examples/projectiles` the second lane's muzzle and a dummy in its way are both on
team 1:

From `examples/projectiles/src/lib.rs`:

```rust
            commands
                .entity(muzzle)
                .insert((Team(1), Magazine::new(rounds)));
```

From `examples/projectiles/src/lib.rs`:

```rust
        if name == "friend" {
            dummy.insert((Team(1), Mesh3d::new(mesh, Color(90, 140, 240))));
        }
```

The balls fly through the friend and stop at the dummy behind it. A projectile
passes a friend; a [shot](hits/projectiles.md#shots-that-arrive-at-once) stops at one
without hurting it.

### Parts of a body

A collider can stand for a part of something. `Hurtbox::of(enemy)` on an entity with
its own `Collider` passes its hits to `enemy`: `HitLanded::target` is the enemy,
`HitLanded::collider` is the part. `.scaled(2.0)` multiplies the damage's amount: a
head that hurts twice as much, a shield with `.scaled(0.0)` that takes the hit and
none of the harm.

All parts of one owner are one target: a blade that passes through the body and the
head hits once in a swing, whichever part it met first. The team that counts is the
owner's.

No example has a `Hurtbox` yet. The component is spawned like the head in the
comment above `Hurtbox` in `crates/bevy_ps2/src/damage.rs`: a child of the enemy with
`Hurtbox::of(enemy).scaled(2.0)`, a `Collider::sphere(0.2)` on the enemy's layer and
a `Transform` at the head's height.

### Try changing

The first rows were run; the last follow from `target_of` in
`crates/bevy_ps2/src/damage.rs`, which every hit passes through.

| Change | What you see | What the checks report |
|---|---|---|
| `examples/projectiles/src/lib.rs`: the `Team(1)` of the muzzles taken out | The balls of the first lane stop at the friend, which is hurt like anybody | 13 passed, 4 failed: "three balls stopped at the first dummy and took all of its health", "the dummy behind it and the friend on the muzzle's team were not hit", "the third hit killed it, and the message names the muzzle", "each ball stopped at the dummy's near side" |
| `examples/hitboxes/src/lib.rs`: the fencer's `.owned_by(fencer),` taken out | The same dummies are hurt; the messages name no attacker | 11 passed, 1 failed: "three hits of 10 took the front dummy's 25 health, and it ..." |
| Not run: a `Team` on the blade's own entity instead of on its owner | Nothing changes: with an owner, only the owner's team is looked at (`target_of` is given the attacker) | |
| Not run: `Hurtbox::of(enemy).scaled(0.0)` on a shield | Hits on the shield reach the enemy as `HitLanded` with a damage of 0. With a `Health`, `Hurt` is sent with nothing taken, and the safe time starts (`Health::take`) | |

### Common mistakes

- **A friend is hit**: one of the two has no `Team`, or the hit area has an owner and
  the `Team` is on the blade instead of on the owner.
- **Friends block shots**: teams stop the hurt, not the meeting. Put friends on a
  layer the shot's filter does not see.
- **A head counts as a second enemy**: its collider has no `Hurtbox`, so it is a
  target of its own.
- **An enemy is hit by its own blade**: the hit area has no owner and sees the
  enemy's layer.

### Used in

Every example in which `Team(1)`, `Hurtbox` or `.owned_by` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `.owned_by` at `examples/blast/src/lib.rs` line 296 | The arm's blade does not hurt the arm |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `.owned_by` at `examples/hitboxes/src/lib.rs` line 262 | The fencer's blade does not hurt the fencer |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Team(1)` at `examples/projectiles/src/lib.rs` line 227 | A magazine and one of its targets are of one team |

## The `Team` property

### What it does

Says which side an object is on. An attacker and a target with the same number do not
hit each other ([Who can hurt whom](#who-can-hurt-whom)).

### Where to put it in Blender

On the **object** that attacks or can be hit (the character, not its blade): Object
tab → Custom Properties → New, type Integer. The game registers it with
`app.property::<Team>("Team")`.

### Value and default

| | |
|---|---|
| Value | A whole number, 0 to 255 |
| Default | Not there: no team; the object can hit and be hit by anything its layers allow |

### What it becomes in the game

`Team = 1` becomes the component `Team(1)` on the object's entity.

### The same from code

From `examples/projectiles/src/lib.rs`:

```rust
            dummy.insert((Team(1), Mesh3d::new(mesh, Color(90, 140, 240))));
```

### What the converter and the loader do

The same path as [`Health`](#what-the-converter-and-the-loader-do): `extras` →
`properties_of` in `tools/gltf2scene.py` (a number) → the scene file → the entity's
`Properties` → `Team::from_property` in `crates/bevy_ps2/src/damage.rs`, when the
object is spawned.

### Try changing

Not run: no example sets the engine's `Team` from a property. Each row follows from
`Team::from_property` (unit test `blender_properties_make_health_and_a_team`).

| Change | What happens |
|---|---|
| `Team = 300` or `-1` | No `Team`: the number must be from 0 to 255 |
| `Team = red` (text) | No `Team`, without a message |
| `Team = 1.7` | `Team(1)`: the fraction is dropped |
| `Team = 0` | `Team(0)`, a team like any other: it does not mean "none" |
| The property missing | No team |

### Common mistakes

- **Two games in one**: `examples/aim-targets` and `examples/workflow` have a property
  called `Team` too, but it is their own (text, and a set of flags), made into their
  own component. The engine's `Team` is read only by a game that registers
  `app.property::<Team>("Team")` with `bevy_ps2::Team`.
- **`Team = 0` meant as "no team"**: leave the property out instead.

### Used in

Every example in which `property::<Team>` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

**None.** No example's code or assets have it.

No example shows this yet.

### Limits and messages

Console status: built for the console, not run on one yet. Nothing is printed for a
wrong value.

## The `Hurtbox` and `HurtScale` properties

### What it does

Makes an object's collider a [part of another object](#parts-of-a-body): a hit on it
is a hit on the object it names, harder or softer.

### Where to put it in Blender

On the **object that is the part** (a head, a shield): Object tab → Custom Properties
→ New, type String, or an object picked with the
[add-on](workflow/addon.md#the-panel). The game registers it with
`app.property_in_scene::<Hurtbox>("Hurtbox")`: the property names another object, so
it is read once every object of the scene exists
([Properties that name other things](workflow/copies-and-rules.md#properties-that-name-other-things)).

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Hurtbox` | text: the name of an object of the same scene | not there: the object is a target of its own | Whose health the hits on this object count for (`Hurtbox::of`) |
| `HurtScale` | a number | 1 | What the damage's amount is multiplied by (`.scaled`): 2 for a head, 0 for a shield |

### What it becomes in the game

`Hurtbox = Guard` with `HurtScale = 2` on the object `Head` becomes
`Hurtbox::of(guard).scaled(2.0)` on the head's entity, where `guard` is the entity of
the object called `Guard`. As with [`Health`](#the-health-and-invulnerable-properties),
the head needs a `Collider`, which the game adds in code.

### The same from code

No example has a `Hurtbox` yet, in code or from a property
([Parts of a body](#parts-of-a-body) says what to spawn).

### What the converter and the loader do

1. **Export** and **build**: as for [`Health`](#what-the-converter-and-the-loader-do);
   the name is written as text, an object picked in the add-on as its name.
2. **Spawn**: when the whole scene has been spawned (`settle` in
   `crates/bevy_ps2/src/properties.rs`), `Hurtbox::from_scene` in
   `crates/bevy_ps2/src/damage.rs` looks the name up with `InScene::named` and
   inserts the component.

### Try changing

Not run: no example has these properties. Each row follows from `Hurtbox::from_scene`
(unit test `a_hurtbox_names_its_owner`) and `InScene::named` in
`crates/bevy_ps2/src/properties.rs`.

| Change | What happens |
|---|---|
| `Hurtbox = Gaurd` (no such object) | Prints `Hurtbox: there is no object called 'Gaurd'` and gives no component: the head is a target of its own |
| `Hurtbox` empty, or a number | No component, without a message |
| `HurtScale` missing | 1: the damage as it is |
| `HurtScale = 0` | Hits on the part reach the owner with a damage of 0 |
| `HurtScale = -1` | The owner *gains* health from a hit on the part, past its whole: `Health::take` does not stop a negative amount |
| Registered with `app.property` instead of `app.property_in_scene` | Does not compile: `Hurtbox` is made by `FromScene` only |

### Common mistakes

- **The head is its own enemy**: the name is misspelt (look for the printed line), or
  the property was not registered.
- **The part cannot be hit**: it has no `Collider`.

### Used in

Every example in which `"Hurtbox"` or `"HurtScale"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

**None.** No example's code or assets have it.

No example shows this yet.

### Limits and messages

Console status: built for the console, not run on one yet. The only message is the
one for a name no object has.

## Reading the messages

Everything the engine has to say about hits it says with messages. A system reads
them with a `MessageReader`, as [`record` of `hitboxes`](#the-smallest-working-code)
does.

| Message | Sent when | Fields |
|---|---|---|
| [`HitLanded`](reference.md#hitlanded) | a hit area, projectile or shot met a target | `attacker`, `source` (the entity with the hit area, the projectile, or the one that shot), `target`, `collider` (the part that was met), `damage` (after a `Hurtbox`'s scale), `point`, `normal` (from the target towards what hit it, length 1) |
| [`Hurt`](reference.md#hurt) | a hit lowered a `Health` | `target`, `attacker`, `damage`, `left` |
| [`Died`](reference.md#died) | a `Health` reached zero | `entity`, `by` (the attacker of the last hit) |
| [`ProjectileStopped`](reference.md#projectilestopped) | a projectile ended | `projectile`, `by`, `at`, `normal` |
| [`Shot`](reference.md#shot) | a `Shoot` was fired | `shooter`, `from`, `to`, `hit` |

They are written after the game's `Update`, so a system in `Update` reads them the
frame after. An entity a message names may be gone by then: ask with `Query::get`.
A system that must read them in the same frame goes into `PostUpdate`, ordered
`.after(Ps2Systems::LateJobs)`
([Hits and overlaps](lifecycle/engine.md#hits-and-overlaps) shows how).

**One line you may need.** A game that uses none of this has no code for it, the
messages included: each message is registered the first time a component that sends
it appears. A system with a `MessageReader` for one of them must not run before
that. `HitLanded`, `Hurt` and `Died` come with the first `Health`; `HitLanded` also
with the first `Hitbox`, `Projectile` or `Shoot`; `ProjectileStopped` with the first
`Projectile`; `Shot` with the first `Shoot`. If a reader of yours can run earlier,
register the message yourself, which does no harm beside the engine's own.
`projectiles` reads from its first frame and fires on its thirtieth:

From `examples/projectiles/src/lib.rs`:

```rust
    // `record` reads these from the first frame, before the first projectile or shot
    // has registered them.
    .add_message::<ProjectileStopped>()
    .add_message::<Shot>()
```

Without those two lines the program stops before its first picture (tried): "Encountered
an error in system .. Parameter .. failed validation: Message not initialized".

## When things happen in a frame

1. The game's `Update`: it starts attacks, inserts `Launch` and `Shoot`.
2. Windows switch hit areas on and off; projectiles fly and send their hits.
3. Every entity's place in the world is worked out.
4. Hit areas are tested where they now are; `Launch` and `Shoot` fire; the aim probe
   looks.
5. In a game with blasts: every `Blast` that is due is applied, and each `BlastOnHit`
   answers the hits of step 2 and step 4 with its blast
   ([Blasts](blast.md#when-things-happen-in-a-frame)).
6. In a game with a `Resistance`: each hit of the frame is scaled for its target.
7. `Health` takes the frame's hits and sends `Hurt` and `Died`.

So a cut that reaches a target this frame lowers its health this frame, and the game
sees the messages in the next frame's `Update`. A projectile that a `Launch` fires in
step 4 starts to fly in step 2 of the next frame.

Steps 2 to 7 are the engine's jobs in `PostUpdate`: step 2 is among
`Ps2Systems::Jobs`, steps 4 to 7 among `Ps2Systems::LateJobs`. A game can order its
own systems against those two names
([Ordering against the engine](lifecycle/engine.md#ordering-against-the-engine)).

Targets are tested where they stood at the end of the frame before, the same rule as
for all [hit queries](aim.md#common-mistakes).

## Seeing the shapes

With the cargo feature `debug` and the `DebugPlugin`
([Debugging tools](debugging.md#debugging-tools)), one system draws every hit area
and every projectile in flight. Both examples add it:

From `examples/hitboxes/src/lib.rs`:

```rust
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, bevy_ps2::draw_hit_areas);
    }
```

A hit area is red while it is on and grey while off. A projectile is a yellow ball
with a line to where it will be in a tenth of a second. The shapes are where the
entities were when the last frame was drawn. To draw one yourself:
`debug.hitbox(&hitbox, &global_transform, color)` and
`debug.projectile(&projectile, at, color)` on [`DebugDraw`](reference.md#debugdraw).
The pictures of this chapter show the lines: the red line along the fencer's blade
at the top of [Hit areas on a blade](hits/hit-areas.md) is its hit area during the
cut.

Built without the feature (`--no-default-features` for the two examples) the game is
the same, without the lines.

## What it all costs

Console status: **built for the console, not run on one yet**. No time has been
measured on one.

- **A game without these components has none of this code.** Measured: `hello`,
  `quads` and `rally` are the same size with and without the modules, within the size
  guard's margin.
- **Nothing is allocated each frame**, with one exception: a `Launch` without a
  `Magazine` spawns an entity.
- Each part says what its own work is:
  [health](#what-it-costs), [a hit area](hits/hit-areas.md#what-it-costs),
  [a window](hits/hit-areas.md#what-it-costs-1),
  [a projectile](hits/projectiles.md#what-it-costs),
  [a shot](hits/projectiles.md#what-it-costs-1).
- Blasts and resistance are jobs of their own, in a game only if it uses them:
  [Blasts: what it costs](blast.md#what-it-costs).
- Colliders are balls and boxes in line with the world's axes
  ([Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers)).

## Related chapters

- [Hit areas on a blade](hits/hit-areas.md) and
  [Projectiles and shots](hits/projectiles.md): the two other pages of this chapter.
- [Reactions](hits/reactions.md): sounds, sparks, a blink, a push and clean-up by
  component.
- [Blasts](blast.md): damage over an area, and kinds of damage that some targets
  resist.
- [Shots, swings and aiming](aim.md): the hit queries under all of this, and aim
  assist.
- [Colliders, layers and trigger zones](collision/colliders-and-triggers.md): a
  target's shape.
- [Properties in Blender, components in the game](blender-properties.md): how a
  custom property becomes a component.
- [The engine's place in the frame](lifecycle/engine.md): the order of the engine's
  work, and how to order a system against it.
