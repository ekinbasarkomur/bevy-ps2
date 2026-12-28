# Health, healing and coming back

Something that can be worn down has a number that hits lower, and a moment when it
reaches zero. The engine knows neither: it says who was touched
([`HitLanded`](../hits.md#what-a-hit-is)), and what that costs is a **rule**. This page
is the rule most games want, `Health`, from the library beside the engine
(`crates/rules`), with the two that answer it: a pick-up that heals, and the dead who
stand up again.

![A garden seen from above: a gardener with a hoe by a gate, a red bar at the top of the screen](../images/examples/thicket.png)
*[`thicket`](thicket.md): the bar at the top is the gardener's `Health`. Two bites, a
burst, a dewdrop that heals, a death and a return change it six times in one run.*

| You want | Put this on an entity | Add this plugin | You can read |
|---|---|---|---|
| Something that can be hurt and die | [`Health`](#health-and-damage) | `HealthPlugin` | `Hurt`, `Died` |
| Something that heals who walks into it | [`HealOnTouch`](#healing-by-touch) | `HealOnTouchPlugin` | `taken` in the component |
| The dead to stand up again | [`ComeBack`](#coming-back) | `ComeBackPlugin` | `times`, `remaining()` |
| To be told when they do | [`TellRevived`](#coming-back) | `TellRevivedPlugin` | `Revived` |

A component whose plugin the game did not add does nothing. How the library is added to
a game, and how to write a rule of your own in its place, is in
[Rules are yours](../rules.md).

## Health and damage

Something that can be worn down has a [`Health`](../rules-reference.md#health): a number
that hits lower, and that says when it has reached zero. Whatever hits carries a
[`Damage`](../reference.md#damage); the rule takes its `amount`.

### The smallest working code

The game depends on the library (`rules = { path = "../../crates/rules" }` in its
`Cargo.toml`) and adds the plugin:

From `examples/hitboxes/src/lib.rs`:

```rust
    .add_plugins(Ps2Plugin)
    // Health is a rule of the game's, from the library beside the engine.
    .add_plugins(HealthPlugin)
```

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
[bar](../ui/hud.md#panels-bars-and-icons) wants), and darkens it when `health.is_dead()`.

### What happens at a hit

When a hit area, a projectile, a shot or a blast meets a target, three things happen in
this order. The first is the engine's, the other two are the library's:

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
blink on a hit are the engine's [reactions](../hits/reactions.md); a push, and "gone half
a second after dying", are [two more rules](pushes-and-deaths.md).

The whole rule is one short file, `crates/rules/src/health.rs`: a component and one
system that reads `HitLanded`. [Step 1 of the guide](../rules.md#step-1-health) walks
through it.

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
`max`. It raises the dead as well, like any addition: a slow healing of yours asks
`is_dead` first. `health.revive(amount)` is the call that means it: it stands the dead up,
safe for their `invulnerable` seconds, and leaves the living alone. `health.reset()` makes
it as new, for another round. `examples/blast` makes everything whole again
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
| `kind`, `.of_kind(kind)` | 0, which the library calls `kind::PHYSICAL` | Which kind of damage, 0 to 255 |
| `knock`, `.with_knock(speed)` | 0 | How hard it pushes, in metres a second. Only a target with a [`KnockOnHit`](../hits/reactions.md) moves |

| `Health` | Default | What it is |
|---|---|---|
| `Health::new(max)` | | Whole, with this much |
| `now` | `max` | What is left; 0 is dead |
| `max` | | What it is when whole |
| `invulnerable`, `.invulnerable_for(seconds)` | 0: every hit counts | After a hit that counts, the seconds during which no other does |
| `safe` | 0 | The seconds left during which no hit counts; counted down each frame |
| `.is_dead()`, `.fraction()` | | Whether nothing is left; what is left from 0 to 1 |
| `.take(amount)`, `.heal(amount)`, `.revive(amount)`, `.reset()` | | See above |

### Try changing

Edits to `examples/hitboxes/src/lib.rs`; the example has 12 checks.

| Change | What you see | What the checks report |
|---|---|---|
| `DUMMIES`: the front dummy's `25.0` → `35.0` | Three hits of 10 leave it 5: it is still standing at the end, and no `Died` is sent | 10 passed, 2 failed: "three hits of 10 took the front dummy's 25 health, and it ...", "altogether: 7 hits, 6 of them hurt, 1 death" |
| `SLASH`: `Damage::new(10.0)` → `Damage::new(20.0)` | Two hits kill it; the third, on a dead dummy, is a `HitLanded` and no `Hurt` | 8 passed, 4 failed: "three hits of 10 took the front dummy's 25 health, and it ...", "a dummy safe for a second and a half was hurt by ...", "the swept hit area found the post between two frames, once; the other did not", "altogether: 7 hits, 6 of them hurt, 1 death" |

### Common mistakes

- **Nothing is ever hurt**: the game did not add `HealthPlugin`, or the entity has a `Health` and no `Collider`, or its
  collider is on a layer the attack's filter does not see, or it is a trigger (hits
  do not see triggers unless the filter says `.with_triggers()`).
- **`Hurt` arrives a frame late**: the rule takes the hits after the game's `Update`, so a system in `Update` reads them the frame after
  ([When things happen in a frame](../hits.md#when-things-happen-in-a-frame)).
- **The dead are still there**: nothing despawns them unless the game does, or the
  entity has a [`DespawnOnDeath`](../hits/reactions.md).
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
| [`blast`](../blast/example.md#the-blast-example) | `Health` at `examples/blast/src/lib.rs` line 274; `Damage` at line 78; `Hurt` at line 199; `Died` at line 200; `HitLanded` at line 198 | Dummies and barrels; the messages of every hit |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `Health` at `examples/hitboxes/src/lib.rs` line 186; `Damage` at line 52; `Hurt` at line 119; `Died` at line 120; `HitLanded` at line 118 | Dummies, one safe for a while after a hit |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `Health` at `examples/lifecycle/tests/pages.rs` line 172 | A component of its own by that name, in a snippet its test compiles |
| [`moves`](../characters/moves.md#the-moves-example) | `Damage` at `examples/moves/src/lib.rs` line 682; `HitLanded` at line 662 | A hit without damage that only pushes |
| [`playground`](../blender/playground.md#the-playground-example) | `Health` at `examples/playground/src/lib.rs` line 475; `Died` at line 470; `HitLanded` at line 430 | The guard, the crate and the hero have one from Blender; the checks read the messages |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `Health` at `examples/projectiles/src/lib.rs` line 241; `Damage` at line 83; `Hurt` at line 110; `Died` at line 111; `HitLanded` at line 109 | Targets; the messages of every hit |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `Health` at `examples/reactions/src/lib.rs` line 295; `Damage` at line 65; `Died` at line 162; `HitLanded` at line 161 | Dummies that die and vanish |
| [`thicket`](thicket.md#the-thicket-example) | `Health` at `examples/thicket/src/lib.rs` line 205; `Damage` at `examples/thicket/src/kinds/beetle.rs` line 82; `Hurt` at `examples/thicket/src/lib.rs` line 360; `Died` at line 361; `HitLanded` at line 359 | The gardener's five, with 0.6 seconds without harm after each hurt; every message is kept for the checks |

### What it costs

Console status: `reactions` and `blast`, which use it, have **run on a real
PlayStation 2**; what the rule costs there has not been measured by itself. A game that
does not add `HealthPlugin` has none of this code; one that does carries 56 KiB more
([What it costs](../rules.md#what-it-costs)). With one, each frame every `Health` is looked at once
(to count its safe time down) and each `HitLanded` of the frame is looked up once.
Nothing is allocated.

## Healing by touch

A heart on the floor, a potion, a spring: whoever walks into it gets health back.
`HealOnTouch` on a trigger collider is that rule, and `HealOnTouchPlugin` the system
that does it.

### The smallest working code

The dewdrop of `examples/thicket` is one entity with a shape to be touched by:

From `examples/thicket/src/kinds/dewdrop.rs`:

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

- `HealOnTouch::new(2.0)`: gives 2 health, once.
- The collider is a **trigger** ([zones](../collision/colliders-and-triggers.md#trigger-zones)):
  it stops nobody. `with_layers(PICKUP, GARDENER)` says that it is on the pick-ups'
  layer and notices the gardener's.

The first thing that touches it, has a `Health`, is alive and is not whole gets the
amount, never past its `max`, and the pick-up is despawned. Someone whole walks through
it and it stays. The whole rule, from the library:

From `crates/rules/src/pickup.rs`:

```rust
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
```

`.staying()` keeps the pick-up: it then heals in **every frame** it is touched by the
hurt, so give it a small amount (a spring of 0.1 is 5 a second at 50 frames).

### Try changing

Edits to `examples/thicket`; run with `./x pc thicket --release --test` (29 checks).

| Change | What you see |
|---|---|
| `kinds/dewdrop.rs`: `.staying()` after `HealOnTouch::new(..)` | The dewdrop stays and heals again: the bar goes on from 0.6 to 1 |
| `lib.rs`: `HealOnTouchPlugin` taken out | The component stays on the dewdrop and nobody reads it (run on `examples/playground`: the health stays at 4 of 5, 22 passed, 1 failed) |

### Common mistakes

- **Nothing is healed**: the pick-up's collider is no trigger or does not notice the
  player's layer, or `HealOnTouchPlugin` is missing.
- **It is gone and nobody was healed**: someone else took it. Whatever has a `Health`
  and is on a layer it notices can; give the player a layer of its own.
- **A spring heals in one frame**: `.staying()` heals each frame, not each second.

### Used in

Every example in which `HealOnTouch` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`thicket`](thicket.md#the-thicket-example) | `HealOnTouch` at `examples/thicket/src/kinds/dewdrop.rs` line 27 | The dewdrop gives two back and is gone |

### What it costs

Console status: **passed on a console**, in `thicket` (28 December 2026). Its plugin adds 12
KiB to a console program ([What it costs](../rules.md#what-it-costs)). Each frame each pick-up
is asked who touches it; nothing is allocated.

## Coming back

A game over is a rule too. `ComeBack` beside a `Health` is the usual one: some seconds
after the death the entity is whole again and stands at a place you name.

### The smallest working code

The gardener of `examples/thicket` comes back at the gate, a second and a half after it
died. The seconds and the gate are two fields of its kind:

From `examples/thicket/src/kinds/gardener.rs`:

```rust
        let mut back = ComeBack::after(fields.number("Back"));
        back.at = fields.entity("Gate");
```

In code without a kind it is `ComeBack::after(1.5).at(gate)`. Without `.at(..)` it
stands up where it fell. `TellRevived::default()` beside it makes the library send a
[`Revived`](../rules-reference.md#revived) message when that happens, however it came
about, and the game reads it like any message:

From `examples/thicket/src/lib.rs`:

```rust
    story
        .revived
        .extend(revived.read().map(|back| (frame, back.entity)));
```

What the run prints:

```text
the gardener fell at Some(Vec3(-4.9983406, 0.0, -2.2538269)), lay at Some(Vec3(-4.9983406, 0.0, -2.2538269)), revived [(1022, 71v0)], is at Some(Vec3(0.0, 0.0, 5.0)) with Some(5.0)
```

Things to know:

- It calls `health.revive(max)`: whole, and **safe** for its `invulnerable` seconds, so
  that what killed it does not do so again at once.
- Only the `Transform` is set. A velocity of the character's own, or a push that has not
  died away, is the game's to clear when it reads `Revived`.
- What "dead" means until then is the game's as well: thicket's gardener does nothing
  while `health.is_dead()`.
- If something else raised it before the time was up, it stays where that put it.

### Settings and defaults

| Component | Made with | Default | Read |
|---|---|---|---|
| `ComeBack` | `ComeBack::after(seconds)`, `.at(entity)` | where it fell | `times`: how often it has come back; `remaining()`: the seconds left, `None` while it lives |
| `TellRevived` | `TellRevived::default()` | | `fallen()`: whether it is down |

### Try changing

| Change in `examples/thicket` | What you see |
|---|---|
| `kinds/gardener.rs`: `Field::number("Back", 0.5)` instead of `1.5` | Dead at frame 931, back at the gate at frame 962 instead of 1022 |
| `kinds/gardener.rs`: the line `back.at = ..` taken out | It stands up where it fell: `come_back` in `crates/rules/src/revive.rs` moves it only when `at` names an entity (run on `examples/playground` with a name no object has: 22 passed, 1 failed) |

### Common mistakes

- **It dies and stays dead**: `ComeBackPlugin` is missing, or the entity was despawned
  by a `DespawnOnDeath` before its time was up.
- **It comes back and dies at once**: its `Health` has no `invulnerable_for`, and it
  stands in what killed it.
- **`Revived` never arrives**: no `TellRevived` on the entity.

### Used in

Every example in which `ComeBack`, `TellRevived` or `Revived` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `ComeBack` at `examples/playground/src/lib.rs` line 476 | Only read by the checks: the guard and the crate have it from Blender |
| [`thicket`](thicket.md#the-thicket-example) | `ComeBack` at `examples/thicket/src/lib.rs` line 402; `TellRevived` at `examples/thicket/src/kinds/gardener.rs` line 120; `Revived` at `examples/thicket/src/lib.rs` line 501 | The gardener stands up at the gate a second and a half after dying, and says so with `Revived`, which the checks read |

### What it costs

Console status: **passed on a console**, in `playground` and `thicket` (28 December 2026).
`ComeBackPlugin` adds 11 KiB to a console program, `TellRevivedPlugin` 17 ([What it
costs](../rules.md#what-it-costs)).

## The `Health` and `Invulnerable` properties

### What it does

Gives an object of a Blender scene [health](#health-and-damage): hits wear it down,
and messages say when it is hurt and when it dies.

### Where to put it in Blender

On the **object** that can be hurt: Object tab → Custom Properties → New, type Float
([Adding a custom property in Blender](../blender-properties.md#adding-a-custom-property-in-blender)).
It is the library's property, not the engine's: the game registers it once with
`rules::health::properties(&mut app)`, or nothing is made.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Health` | a number | not there: no health | The health when whole (`Health::new`) |
| `Invulnerable` | a number, seconds | 0: every hit counts | The time without harm after each hit that counts (`.invulnerable_for`) |

### What it becomes in the game

`Health = 30` with `Invulnerable = 0.5` beside it becomes
`Health::new(30.0).invulnerable_for(0.5)` on the object's entity. The property gives
no shape: the entity still needs a `Collider` to be hit, from the
[`Collider` property](../collision/colliders-and-triggers.md#the-collider-and-colliderhalf-properties)
beside it or added in code (a
[`Trigger`](../collision/colliders-and-triggers.md#the-trigger-property) will not do: hits do
not see it).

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
        rules::health::properties(&mut app);
    rules::blast::properties(&mut app);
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
   `Health::from_property` in `crates/rules/src/health.rs`, which reads the number
   and looks for `Invulnerable` beside it.

### Try changing

The first two rows were run on `examples/blast`; the others follow from
`Health::from_property` and `take_hits` in `crates/rules/src/health.rs`.

| Change | What happens |
|---|---|
| `examples/blast/make-assets.py`: the barrels' `Health` → 100 | The shot hurts the first barrel and does not kill it: no barrel bursts, 9 blasts instead of 12. 4 checks fail |
| The same `Health` as text (`"lots"`) | No `Health` on the barrels: `value.number()?` gives up, without a message. Nothing can kill them, and none bursts. 4 checks fail |
| `Health = 0` | A `Health` that is dead from the start: no hit ever counts, and `Died` is never sent |
| `Invulnerable` as text | 0: every hit counts |
| `Invulnerable` on an object without `Health` | Nothing: it stays in `Properties` |
| The game does not call `rules::health::properties(&mut app)` | No component; the number stays in the entity's `Properties` for the game to read |

### Common mistakes

- **The object has health and cannot be hit**: it has no `Collider`. Put the
  [`Collider` property](../collision/colliders-and-triggers.md#the-collider-and-colliderhalf-properties)
  beside it, or add one in code when the component appears (`Added<Health>`), as `blast`
  does for its barrels.
- **Nothing happens at all**: the game did not register the property.

### Used in

Every example in which `"Health"` or `"Invulnerable"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `"Health"` at `examples/blast/make-assets.py` line 15 | 10 on each barrel |
| [`playground`](../blender/playground.md#the-playground-example) | `"Health"` at `examples/playground/make-assets.py` line 175; `"Invulnerable"` at line 210 | 10 on the guard, 3 on the crate, 5 on the hero, who is safe for 0.4 seconds after a hit |
| [`thicket`](thicket.md#the-thicket-example) | `"Health"` at `examples/thicket/make-assets.py` line 215 | Typed on the scarecrow: 2 |

### Limits and messages

Console status: run on a real PlayStation 2 (`blast`). Nothing is printed for a wrong value. `now` cannot be set apart from `max` by a property: an object always
starts whole.

## The `HealOnTouch` property

### What it does

Makes an object of a Blender scene a pick-up that [heals](#healing-by-touch) the first
hurt thing that touches it.

### Where to put it in Blender

On the object that is picked up: Object tab → Custom Properties → New, type Float. The
object needs a trigger collider: the
[`Trigger`](../collision/colliders-and-triggers.md#the-trigger-property) property beside
it, or a collider added in code.

### Value and default

| | |
|---|---|
| Value | A number: the health it gives |
| Default | Not there: no pick-up |

### What it becomes in the game

`HealOnTouch = 2` becomes `HealOnTouch::new(2.0)`. `.staying()` is not set from a
property.

### Example

The dewdrop of [`examples/playground`](../blender/playground.md), an empty whose drawn drop
is a child and goes with it:

From `examples/playground/make-assets.py`, lines 238-240:

```python
dew = level.node("Dew", (11, 0.3, 3.6), extras={"Trigger": "sphere", "Layers": 0, "Mask": HERO, "HealOnTouch": 2.0})
level.nodes[dew]["scale"] = [0.4, 0.4, 0.4]
level.box("Dew.Drop", (-0.4, -0.4, -0.4), (0.4, 0.4, 0.4), (90, 170, 240), parent=dew)
```

### The same from code

From `examples/thicket/src/kinds/dewdrop.rs`:

```rust
            HealOnTouch::new(fields.number("Heals")),
```

### What the converter and the loader do

The same path as [`Health`](#what-the-converter-and-the-loader-do), registered with
`rules::pickup::properties(&mut app)`; `HealOnTouch::from_property` in
`crates/rules/src/pickup.rs` takes the number.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the dewdrop `Dew`. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"HealOnTouch": "two"`, text | No component: the drop stays and gives nothing. The build warns `LVL_Playground: object 'Dew': 'HealOnTouch' should be a number, and is the text 'two'`. | 22 passed, 1 failed: "the thorns hurt it, and the dewdrop gave 2 back and was gone" |
| `"HealOnTouch": 0` | The hero takes it and gets nothing: 4 of 5 stay | The same one |
| `Trigger` taken out | The component is there and nobody ever touches it | The same one |
| `src/lib.rs`: `HealOnTouchPlugin` taken out | The component stays on the drop and nobody reads it | The same one |

### Used in

Every example in which `"HealOnTouch"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"HealOnTouch"` at `examples/playground/make-assets.py` line 238 | The dewdrop: 2 |

### Limits and messages

Console status: **passed on a console**, in `playground` (28 December 2026). It prints
nothing.

## The `ComeBack` and `ComeBackAt` properties

### What it does

Makes an object with a `Health` [come back](#coming-back) some seconds after it died,
where it fell or at the place of another object.

### Where to put it in Blender

On the object with [`Health`](#the-health-and-invulnerable-properties). `ComeBack` is a
number; `ComeBackAt` is text, the name of an object of the same scene, or an object
picked with the [add-on](../workflow/addon.md#the-panel).

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `ComeBack` | a number, seconds | not there: the dead stay dead | That long after it died it is whole again |
| `ComeBackAt` | text: the name of an object of the same scene | where it fell | The object at whose place it stands up |

### What it becomes in the game

`ComeBack = 1.5` with `ComeBackAt = Gate` becomes `ComeBack::after(1.5).at(gate)`, where
`gate` is the entity of the object called `Gate`.

### Example

The crate of [`examples/playground`](../blender/playground.md) and the empty it comes back to:

From `examples/playground/make-assets.py`, lines 192-197:

```python
level.box("Crate", (-0.4, -0.4, -0.4), (0.4, 0.4, 0.4), WOOD, at=(-3.5, 0.4, -3), extras={
    "Collider": 0.4, "ColliderHalf": [0.4, 0.4, 0.4], "Layers": TARGET, "Mask": 0,
    "Health": 3, "KnockOnHit": 1.0, "SoundOnHit": "sounds/knock", "HitSoundVolume": 90,
    "ComeBack": 0.5, "ComeBackAt": "CrateSpot",
})
level.node("CrateSpot", (-3.5, 0.4, -3))
```

### The same from code

From `examples/thicket/src/kinds/gardener.rs`:

```rust
        let mut back = ComeBack::after(fields.number("Back"));
        back.at = fields.entity("Gate");
```

### What the converter and the loader do

As for [`Health`](#what-the-converter-and-the-loader-do) up to the spawn. It names
another object, so `rules::revive::properties(&mut app)` registers it with
`app.property_in_scene`: `ComeBack::from_scene` in `crates/rules/src/revive.rs` runs
when the whole scene is there
([Properties that name other things](../workflow/copies-and-rules.md#properties-that-name-other-things)).

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the guard, who comes back after 1 second at `GuardPost`. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"ComeBack": "soon"`, text | No component: the dead stay dead. The build warns `LVL_Playground: object 'Guard': 'ComeBack' should be a number, and is the text 'soon'`. | 22 passed, 1 failed: "the guard came back at its post a second after it died, the crate after half a second" |
| `"ComeBackAt": "GuardPots"`, a name no object has | It stands up where it fell, 0.3 metres from its post, and a little farther each time. The build warns, and the game prints `ComeBack: there is no object called 'GuardPots'` | The same one |
| `ComeBack` taken out, `ComeBackAt` left | Nothing: only `ComeBack` reads it. The guard dies once | The same one |
| `"ComeBack": 0` | It stands up again in the frame after its death, and is cut a fourth time in the same swing's row | The same one |

### Used in

Every example in which `"ComeBack"` or `"ComeBackAt"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"ComeBack"` at `examples/playground/make-assets.py` line 181; `"ComeBackAt"` at line 181 | The guard after a second at `GuardPost`, the crate after half a second at `CrateSpot` |

### Limits and messages

Console status: **passed on a console**, in `playground` (28 December 2026). The only message
is the one for a name no object has.

## Related chapters

- [Rules are yours](../rules.md): the library, and health written from nothing.
- [Sides, parts and kinds of damage](sides-and-kinds.md): what a hit is worth.
- [Pushes and deaths](pushes-and-deaths.md): what answers a hit and a death.
- [The rules library: every component](../rules-reference.md).
