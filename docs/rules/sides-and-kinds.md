# Sides, parts and kinds of damage

A blade meets four things and does something different to each: nothing to a friend,
double to a head, a quarter to a shell, and the usual to everyone else. The engine finds
who was met. These three rules, from the library beside the engine (`crates/rules`), say
what the meeting is worth, before [`Health`](health.md) takes it.

![A garden seen from above, with a beetle, two mosslings, pods and a scarecrow](../images/examples/thicket.png)
*[`thicket`](thicket.md) has all but the parts: the hoe passes through the scarecrow (a
friend), the beetle's shell takes a quarter of a blow, and moss takes fire twice.*

| You want | Put this on | Plugin | The engine's side of it |
|---|---|---|---|
| Friends that do not hit each other | the attacker and the target: [`Team`](#sides) | none | [`HitGate`](../hits.md#the-gate): asked before a hit is made |
| A head that hurts twice as much, a shield that hurts none | the part: [`HurtScale`](#parts-that-hurt-more) | `HurtScalePlugin` | [`Hurtbox`](../hits.md#parts-of-a-body): whose part a collider is |
| Fire that a golem shrugs off and straw fears | the target: [`Resistance`](#kinds-of-damage-and-resistance) | `ResistancePlugin` | `Damage::kind`, a bare number |

They act in that order: a hit that the gate refuses is never made; then the part, then the
share for the kind, then health ([When the rules run](../rules.md#when-the-rules-run)).

## Sides

`Team(n)` on the attacker and on the target: the same number, no hit, and no `HitLanded`.
Something without a team can hit and be hit by anything its layers allow. Use teams when
[layers](../hits.md#who-can-be-hit) are not enough: two players on one side whose shots
must pass each other.

### The smallest working code

In `examples/projectiles` the first lane's muzzle and a dummy in its way are both on team
1:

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

The balls fly through the friend and stop at the dummy behind it. A projectile passes a
friend; a [shot](../hits/projectiles.md#shots-that-arrive-at-once) stops at one without
hurting it.

The team is looked for on the **attacker** (the owner, or the entity itself when it has
none), not on the blade or the ball.

There is no plugin and no system. A `Team` puts the engine's
[`HitGate`](../hits.md#the-gate) on its entity, with the team as the number and this
function:

From `crates/rules/src/team.rs`:

```rust
/// What a [`Team`]'s [`HitGate`] asks: a hit is sent when the two teams differ.
pub fn other_team(attacker: u32, target: u32) -> bool {
    attacker != target
}
```

Sides that are not "the numbers differ" (guards and townsfolk at peace, bandits at war
with everyone) are another function on a gate of your own:
[Writing your own](../rules.md#writing-your-own) has it.

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| `examples/projectiles/src/lib.rs`: the `Team(1)` of the muzzles taken out | The balls of the first lane stop at the friend, which is hurt like anybody | 13 passed, 4 failed: "three balls stopped at the first dummy and took all of its health", "the dummy behind it and the friend on the muzzle's team were not hit", "the third hit killed it, and the message names the muzzle", "each ball stopped at the dummy's near side" |
| `examples/thicket/src/kinds/gardener.rs`: `Team(side::GARDENER),` taken out | The hoe hits the scarecrow for 2 and it dies of it: the gate is asked only when both have a side | The checks of the scarecrow fail |
| `examples/hitboxes/src/lib.rs`: `Team(1)` on the dummies and on the blade (`BladeEdge`), none on the fencer | Nothing changes: with an owner, only the owner is asked (`target_of` in `crates/bevy_ps2/src/damage.rs` is given the attacker) | All 12 pass. With `Team(1)` on the fencer instead of the blade, 8 passed, 4 failed: the fencer's hits are gone |

### Common mistakes

- **A friend is hit**: one of the two has no `Team`, or the hit area has an owner and
  the `Team` is on the blade instead of on the owner.
- **Friends block shots**: teams stop the hurt, not the meeting. Put friends on a layer
  the shot's filter does not see.

### Used in

Every example in which `Team(` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../aim/targets-by-property.md#the-aim-targets-example) | `Team(` at `examples/aim-targets/src/lib.rs` line 78 | Not the library's: a component of the example's own with the same name |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `Team(` at `examples/projectiles/src/lib.rs` line 230 | The muzzles and one dummy are of team 1, and their balls fly past him |
| [`thicket`](thicket.md#the-thicket-example) | `Team(` at `examples/thicket/src/kinds/beetle.rs` line 101 | The gardener, the scarecrow and the pests have a side each |

## Parts that hurt more

A collider can stand for a part of something: the engine's
[`Hurtbox`](../hits.md#parts-of-a-body) says whose. What a hit on that part is *worth* is
this rule: `HurtScale(2.0)` beside the `Hurtbox`, and `HurtScalePlugin` in the game. A
head that hurts twice as much; a shield with `HurtScale(0.0)` that takes the hit and none
of the harm.

### The smallest working code

In outline (not from an example):

```rust
commands.spawn((
    Hurtbox::of(enemy),
    HurtScale(2.0),                                 // the head: twice the damage
    Collider::sphere(0.2).with_layers(ENEMY, 0),
    Transform::from_xyz(0.0, 1.6, 0.0),
    ChildOf(enemy),
));
```

The rule is five lines. It changes the amount in each `HitLanded` of the frame where it
lies, before resistance and health read it:

From `crates/rules/src/part.rs`:

```rust
pub fn scale_parts(mut hits: MessageMutator<HitLanded>, scales: Query<&HurtScale>) {
    for hit in hits.read() {
        if let Ok(scale) = scales.get(hit.collider) {
            hit.damage.amount *= scale.0;
        }
    }
}
```

It looks at `HitLanded::collider`, the part that was met. A [blast](../blast.md) counts a
body made of parts once, by its **nearest** part; the scale of that part is applied.

### Try changing

Run on `examples/playground`, whose guard has a head with `HurtScale` 2
(`./x pc playground --test`, 23 checks):

| Change | What happens | What the checks report |
|---|---|---|
| The head's scale becomes 0, a shield | Hits on it reach the guard as `HitLanded` with a damage of 0. `Hurt` is sent with nothing taken, and the safe time starts (`Health::take`): he blinks at each cut and never dies | 20 passed, 3 failed: his death, the groan, his coming back |
| `src/lib.rs`: `HurtScalePlugin` taken out | Every part counts as 1: nobody reads the component | 22 passed, 1 failed: "its 2 of damage counted twice there: the third cut killed a guard with 10". It dies at the fifth |

### Common mistakes

- **The head hurts like the body**: `HurtScalePlugin` is not in the game, or the
  `HurtScale` is on the owner and not on the part.
- **A part heals its owner**: a negative scale makes the amount negative, and
  `Health::take` does not stop that.

### Used in

Every example in which `HurtScale` or `HurtScalePlugin` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `HurtScalePlugin` at `examples/playground/src/lib.rs` line 76 | Added beside the property `HurtScale` on the guard's head |

## Kinds of damage, and resistance

Fire that a stone golem shrugs off and a straw man fears: the hit says what kind of
damage it is, and the target says how much of each kind it takes. Two numbers in two
places, and one rule between them.

`Damage::kind` is a number. The engine carries it from the attack to the message and gives
it no meaning. The library names the first two and says where a game's own begin:

| Constant (`rules::kind`) | Number | For |
|---|---|---|
| `kind::PHYSICAL` | 0 | A blade, a fist, a fall. What a `Damage` is unless told otherwise |
| `kind::FIRE` | 1 | Fire |
| `kind::OWN` | 4 | The first number that is your game's to name: `const ICE: u8 = kind::OWN;`, `const POISON: u8 = kind::OWN + 1;` |

### The smallest working code

A target with a [`Resistance`](../rules-reference.md#resistance) takes a share of each
kind, in a game with `ResistancePlugin`. The beetle of `examples/thicket` has a shell that
lets a quarter of a blow through, and moss takes fire twice:

From `examples/thicket/src/kinds/beetle.rs`:

```rust
            Resistance::NONE.taking(kind::PHYSICAL, fields.number("Shell")),
```

From `examples/thicket/src/kinds/mossling.rs`:

```rust
            Resistance::NONE.taking(kind::FIRE, fields.number("Burns")),
```

One dummy of `examples/blast` takes half of all fire:

From `examples/blast/src/lib.rs`:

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
**before** `Health` takes it, whatever sent the hit: a blade, a shot, a blast, or a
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
[`HitWhen::at_least`](../hits/reactions.md#only-some-hits-hitwhen).

A `Resistance` has room for kinds 0 to 7. A kind past that is taken as it comes.
It is looked for on the hit's target: for a body made of parts, on the owner the
`Hurtbox`es name.

A game that names no kind and does not add `ResistancePlugin` has none of this code.

### Try changing

Each row is one change to the "fire proof" dummy of `examples/blast/src/lib.rs`, run
with `./x pc blast --release --test`. Unchanged it takes 3.90 of the burning blade's
fire, half of what its place gives.

| Change | What you see | What the checks report |
|---|---|---|
| `taking(kind::FIRE, 0.5)` → `0.0` | It does not go red. It took `(93, 0.0, 1)`: the hit still arrives, with nothing in it | 1 check fails |
| → `2.0` | It is hurt most of the three: 15.59, twice what its place gives | 1 check fails |
| → `taking(kind::PHYSICAL, 0.5)` | It burns like the others, 7.79: resistance to blades does nothing against fire | 1 check fails |

### Common mistakes

- **A resistance does nothing**: the game did not add `ResistancePlugin`, or it is on a part (a `Hurtbox`) and not on the owner, or
  the kind is 8 or more. Put it on the owner; keep kinds below `Resistance::KINDS`.
- **An immune target still blinks**: the hit arrives with an amount of 0. Give the
  reaction `.when(HitWhen::ANY.at_least(0.1))`.
- **A game's own kind means fire**: it uses number 1. Your own start at `kind::OWN`.

### Used in

Every example in which `Resistance` or `.of_kind` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `Resistance` at `examples/blast/src/lib.rs` line 290; `.of_kind` at line 78 | One dummy takes half of all fire |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `.of_kind` at `examples/projectiles/src/lib.rs` line 84 | Its bullets are of a kind of their own |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `.of_kind` at `examples/reactions/src/lib.rs` line 67 | A fireball beside an ordinary blow: some dummies answer only fire |
| [`thicket`](thicket.md#the-thicket-example) | `Resistance` at `examples/thicket/src/lib.rs` line 403; `.of_kind` at `examples/thicket/src/kinds/gardener.rs` line 34 | `arrive` looks what the shell and the mossling's weakness became; the embers are of the kind `FIRE` |

### What it costs

Console status: **run on a real PlayStation 2** (`blast`). It reads the frame's hits and
looks each target up. `ResistancePlugin` adds 8 KiB to a console program
([What it costs](../rules.md#what-it-costs)).

## The `Team` property

### What it does

Says which side an object is on. An attacker and a target with the same number do not
hit each other ([Sides](#sides)).

### Where to put it in Blender

On the **object** that attacks or can be hit (the character, not its blade): Object
tab → Custom Properties → New, type Integer. The game registers it with `rules::team::properties(&mut app)`.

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

The same path as [`Health`](health.md#what-the-converter-and-the-loader-do): `extras` →
`properties_of` in `tools/gltf2scene.py` (a number) → the scene file → the entity's
`Properties` → `Team::from_property` in `crates/rules/src/team.rs`, when the
object is spawned.

### Try changing

The scarecrow of `examples/thicket` has `Team = 1`. The first row was run on it; the
others follow from `Team::from_property`.

| Change | What happens |
|---|---|
| `rules::team::properties(&mut app)` taken out of `examples/thicket/src/lib.rs` | The scarecrow's `Team` becomes no component, so the hoe hits it |
| `Team = 300` or `-1` | No `Team`: the number must be from 0 to 255 |
| `Team = red` (text) | No `Team`, without a message |
| `Team = 1.7` | `Team(1)`: the fraction is dropped |
| `Team = 0` | `Team(0)`, a team like any other: it does not mean "none" |
| The property missing | No team |

### Common mistakes

- **Two games in one**: `examples/aim-targets` and `examples/workflow` have a property
  called `Team` too, but it is their own (text, and a set of flags), made into their
  own component. The library's `Team` is read only by a game that calls
  `rules::team::properties`.
- **`Team = 0` meant as "no team"**: leave the property out instead.

### Used in

Every example in which `"Team"` or `team::properties` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../aim/targets-by-property.md#the-aim-targets-example) | `"Team"` at `examples/aim-targets/make-assets.py` line 35 | Not the library's: this game has a property of that name of its own, a text (`red`) |
| [`thicket`](thicket.md#the-thicket-example) | `"Team"` at `examples/thicket/make-assets.py` line 215; `team::properties` at `examples/thicket/src/lib.rs` line 136 | The scarecrow is on side 1, the gardener's: the hoe passes through it |
| [`workflow`](../workflow/example.md#the-workflow-example) | `"Team"` at `examples/workflow/src/kinds/guard.rs` line 57 | Not the library's: a field of the kind `Guard`, a list of sides to tick |

### Limits and messages

Console status: **passed on a console**, in `thicket` (28 December 2026). Nothing is
printed for a wrong value.

## The `HurtScale` property

### What it does

Says what a hit on this [part](#parts-that-hurt-more) is worth: the damage's amount is
multiplied by it.

### Where to put it in Blender

On the object that is the part, beside its
[`Hurtbox`](../hits.md#the-hurtbox-property): Object tab → Custom Properties → New, type
Float.

### Value and default

| | |
|---|---|
| Value | A number: 2 for a head, 0.5 for armour, 0 for a shield |
| Default | Not there: 1, the damage as it is |

### What it becomes in the game

`HurtScale = 2` becomes `HurtScale(2.0)` on the part's entity.

### Example

The guard's head in [`examples/playground`](../blender/playground.md):

From `examples/playground/make-assets.py`, lines 183-185:

```python
level.box("Head", (-0.18, -0.18, -0.18), (0.18, 0.18, 0.18), (235, 200, 160), at=(0, 0.85, 0), parent=guard, extras={
    "Collider": 0.2, "Layers": TARGET, "Mask": 0, "Hurtbox": "Guard", "HurtScale": 2.0,
})
```

### The same from code

In outline (not from an example): `HurtScale(2.0)` beside a `Hurtbox::of(enemy)`
([above](#parts-that-hurt-more)).

### What the converter and the loader do

The same path as [`Health`](health.md#what-the-converter-and-the-loader-do), registered
with `rules::part::properties(&mut app)`; `HurtScale::from_property` in
`crates/rules/src/part.rs` takes the number.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the guard's `Head`, which has `HurtScale` 2. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `HurtScale` taken out | 1: a cut takes 2 and not 4 | 22 passed, 1 failed: "its 2 of damage counted twice there: the third cut killed a guard with 10". It dies at the fifth |
| `"HurtScale": 0` | Hits on the head reach the guard with a damage of 0: he blinks and sparks, and never dies | 20 passed, 3 failed: his death, the groan and the smoke, his coming back |
| `"HurtScale": -1` | A cut *gives* the guard health, past his whole: `Health::take` does not stop a negative amount. The build warns `LVL_Playground: object 'Head': 'HurtScale' is -1, outside 0 to 100`. | 19 passed, 4 failed: the same three, and the blink and the sparks, which a hit of less than nothing does not set off |

### Used in

Every example in which `"HurtScale"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"HurtScale"` at `examples/playground/make-assets.py` line 184 | On the guard's head: 2 |

### Limits and messages

Console status: **passed on a console**, in `playground` (28 December 2026). Nothing is
printed for a wrong value.

## The `Resistance` and `ResistanceKind` properties

### What it does

Gives an object of a Blender scene a share of one kind of damage: a wooden door that
burns twice as fast, a stove that does not burn.

### Where to put it in Blender

On the object with [`Health`](health.md#the-health-and-invulnerable-properties):
Object tab → Custom Properties → New, type Float. The game registers it with `rules::resist::properties(&mut app)`.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Resistance` | a number | not there: every kind as it comes | The share taken of one kind: 0 none, 0.5 half, 2 twice |
| `ResistanceKind` | a whole number, 0 to 7 | 1, fire | Which kind |

### What it becomes in the game

`Resistance = 0.5` becomes `Resistance::NONE.taking(1, 0.5)`. For several kinds on one
object, set the component in code.

### The same from code

From `examples/blast/src/lib.rs`:

```rust
                    .insert(Resistance::NONE.taking(kind::FIRE, 0.5));
```

### What the converter and the loader do

The same path as [`Health`](health.md#the-health-and-invulnerable-properties):
`extras` → `properties_of` in `tools/gltf2scene.py` (numbers) → the scene file → the
entity's `Properties` → `Resistance::from_property` in `crates/rules/src/resist.rs`,
when the object is spawned.

### Try changing

Each row was run on an empty in a copy of `examples/scene` that registers the two
properties. The scarecrow of `examples/thicket` has both (0 of kind 1: it does not burn).

| Change | What happens |
|---|---|
| `Resistance` as text | No component: `value.number()?` gives up, without a message |
| `Resistance = 1` | A component that changes nothing |
| `ResistanceKind` missing | 1: fire |
| `ResistanceKind = 8` or `-1` | No component: the kind must be from 0 to 7 |
| `ResistanceKind = 0` | Physical: blades and shots that name no kind |

### Common mistakes

- **Two kinds on one object**: a property says one. Set the component in code for more.
- **The property does nothing**: the game did not register it.

### Used in

Every example in which `"Resistance"` or `"ResistanceKind"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`thicket`](thicket.md#the-thicket-example) | `"Resistance"` at `examples/thicket/make-assets.py` line 215; `"ResistanceKind"` at line 215 | The scarecrow takes no physical damage at all (`Resistance` = 0, `ResistanceKind` = 1) |

### Limits and messages

Console status: **passed on a console**, in `thicket` (28 December 2026). Nothing is
printed for a wrong value.

## Related chapters

- [Hits](../hits.md): layers, owners, the gate and the parts of a body, as the engine
  knows them.
- [Health, healing and coming back](health.md): what takes the hit after these rules.
- [Reactions](../hits/reactions.md#only-some-hits-hitwhen): a sound for fire only.
- [Rules are yours](../rules.md).
