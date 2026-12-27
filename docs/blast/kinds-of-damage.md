# Kinds of damage and resistance

Fire that a stone golem shrugs off and a straw man fears: the hit says what kind of
damage it is, and the target says how much of each kind it takes. Two numbers in two
places; no rule of the game in between.

`Damage::kind` is a number, and the engine names the first two:

| Constant | Number | For |
|---|---|---|
| `Damage::PHYSICAL` | 0 | A blade, a fist, a fall. What a `Damage` is unless told otherwise |
| `Damage::FIRE` | 1 | Fire |
| `Damage::OWN` | 4 | The first number that is your game's to name: `const ICE: u8 = Damage::OWN;`, `const POISON: u8 = Damage::OWN + 1;` |

## Resistance: a share of each kind

### The smallest working code

A target with a [`Resistance`](../reference.md#resistance) takes a share of each kind:

From `examples/blast/src/lib.rs`:

```rust
            // Takes half of fire, and everything else as it comes.
            "fire proof" => {
                commands
                    .entity(dummy)
                    .insert(Resistance::NONE.taking(Damage::FIRE, 0.5));
            }
```

| Share | Means |
|---|---|
| 1 | As it comes (every kind, unless said) |
| 0.5 | Half |
| 0 | None: immune |
| 2 | Twice: weak to it |

The engine multiplies each hit's `amount` by the target's share for the hit's kind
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

A game that names no kind and has no `Resistance` pays nothing for any of this and
behaves as before there were kinds.

### Try changing

Each row is one change to the "fire proof" dummy of `examples/blast/src/lib.rs`, run
with `./x pc blast --release --test`. Unchanged it takes 3.90 of the burning blade's
fire, half of what its place gives.

| Change | What you see | What the checks report |
|---|---|---|
| `taking(Damage::FIRE, 0.5)` → `0.0` | It does not go red. It took `(93, 0.0, 1)`: the hit still arrives, with nothing in it | 1 check fails |
| → `2.0` | It is hurt most of the three: 15.59, twice what its place gives | 1 check fails |
| → `taking(Damage::PHYSICAL, 0.5)` | It burns like the others, 7.79: resistance to blades does nothing against fire | 1 check fails |

### Common mistakes

- **A resistance does nothing**: it is on a part (a `Hurtbox`) and not on the owner, or
  the kind is 8 or more. Put it on the owner; keep kinds below `Resistance::KINDS`.
- **An immune target still blinks**: the hit arrives with an amount of 0. Give the
  reaction `.when(HitWhen::ANY.at_least(0.1))`.
- **A game's own kind means fire**: it uses number 1. Your own start at `Damage::OWN`.

### Used in

Every example in which `Resistance` or `.of_kind` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](example.md#the-blast-example) | `Resistance` at `examples/blast/src/lib.rs` line 266; `.of_kind` at line 65 | One dummy takes half of all fire |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `.of_kind` at `examples/projectiles/src/lib.rs` line 82 | Its bullets are of a kind of their own |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `.of_kind` at `examples/reactions/src/lib.rs` line 61 | A fireball beside an ordinary blow: some dummies answer only fire |

### What it costs

Console status: built for the console, not run on one yet. A `Resistance` reads the
frame's hits and looks each target up. Its code is in a game only if the game has one:
6,272 bytes, measured by adding one to each dummy of `hitboxes`.

## The `Resistance` and `ResistanceKind` properties

### What it does

Gives an object of a Blender scene a share of one kind of damage: a wooden door that
burns twice as fast, a stove that does not burn.

### Where to put it in Blender

On the object with [`Health`](../hits.md#the-health-and-invulnerable-properties):
Object tab → Custom Properties → New, type Float. The game registers it with
`app.property::<Resistance>("Resistance")`.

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
                    .insert(Resistance::NONE.taking(Damage::FIRE, 0.5));
```

### What the converter and the loader do

The same path as [`Health`](../hits.md#the-health-and-invulnerable-properties):
`extras` → `properties_of` in `tools/gltf2scene.py` (numbers) → the scene file → the
entity's `Properties` → `Resistance::from_property` in `crates/bevy_ps2/src/resist.rs`,
when the object is spawned.

### Try changing

Not run: no example sets these properties. Each row follows from
`Resistance::from_property`.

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

**None.** No example's code or assets have it.

No example shows this yet.

### Limits and messages

Console status: built for the console, not run on one yet. Nothing is printed for a
wrong value.

## Related chapters

- [Blasts](../blast.md) and
  [Blasts born of a hit or of a death](born-of-a-hit-or-a-death.md).
- [Health and damage](../hits.md#health-and-damage): what a `Damage` is and who takes it.
- [Reactions](../hits/reactions.md#only-some-hits-hitwhen): a sound for fire only.
