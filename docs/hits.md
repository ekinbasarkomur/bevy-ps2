# Hits: hit areas, damage and projectiles

A blade that cuts, a fist, a thrown ball, a bullet: each is something that carries
**damage** and meets a **target**. This chapter shows how to build all of them from
components. You put a component on an entity and set its numbers; the engine does the
work each frame and tells you what happened with messages. You do not ask hit queries
yourself and you do not count who was hit.

**What a hit means is not the engine's.** The engine says who was touched, by what, where
and in which frame: the message `HitLanded`. That the target has health and loses some,
that it dies at zero, that a friend is spared, that a head counts double: those are
**rules** of your game. The examples take theirs from a small library beside the engine
(`crates/rules`), which has a chapter of its own: [Rules are yours](rules.md) teaches it,
and how to write your own instead. This chapter ends where a hit has landed.

![Seen from a little above: a blue figure with a blade, a dark ball in front of it, a pink ball to its right, two white balls beside and behind it, and further right a second blade across a thin post; the top line reads TOUGH 80 AFTER 100 POST 90 HITS 7](images/hits/three-swings.png)
*`hitboxes` after three swings of the fencer on the left. The dummy in front took
three hits of 10 and is dead (dark). The pink one was hit three times too, but was
safe from the second. The two white ones were never in the cut.*

**Console status.** [`blast`](blast/example.md#the-blast-example) and
[`reactions`](hits/reactions.md#the-reactions-example), which use a hit area and a
projectile, have run on a real PlayStation 2. `hitboxes` and `projectiles`, the two
examples of this chapter, have not: they pass their checks on a PC and in a browser, and
are built and linked for the console ([console-todo/hits.md](../console-todo/hits.md)
lists what to measure there).

A target's shape is its [`Collider`](reference.md#collider). If you have not met
colliders and [layers](glossary.md#collision-and-physics) yet, read
[Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers)
first.

## In this chapter

| You want | Put this on an entity | The engine answers with | Part |
|---|---|---|---|
| Something that can be hit | a [`Collider`](reference.md#collider) | `HitLanded` for each hit on it | [What a hit is](#what-a-hit-is) |
| Friends that are not hit; a body of several parts | [`HitGate`](reference.md#hitgate), [`Hurtbox`](reference.md#hurtbox) | | [Who can be hit](#who-can-be-hit) |
| To know what happened | a `MessageReader` | `HitLanded`, `ProjectileStopped`, `Shot` | [Reading the messages](#reading-the-messages) |
| A blade, fist or foot that hurts, only during the cut | [`Hitbox`](reference.md#hitbox), [`HitboxWindow`](reference.md#hitboxwindow) | `HitLanded` | [Hit areas on a blade](hits/hit-areas.md) |
| A ball or an arrow that flies | [`Projectile`](reference.md#projectile), or a [`Launch`](reference.md#launch) on the muzzle | `HitLanded`, `ProjectileStopped` | [Projectiles](hits/projectiles.md#projectiles) |
| A bullet that arrives at once | [`Shoot`](reference.md#shoot) on the muzzle | `HitLanded`, `Shot` | [Shots that arrive at once](hits/projectiles.md#shots-that-arrive-at-once) |
| What is under the crosshair | [`AimProbe`](reference.md#aimprobe) on the camera | the component `Aimed` | [What is under the crosshair](hits/projectiles.md#what-is-under-the-crosshair) |
| A sound, sparks or a blink when it is hit | [`SoundOnHit`](reference.md#soundonhit), [`BurstOnHit`](reference.md#burstonhit), [`FlashOnHit`](reference.md#flashonhit) | nothing to read | [Reactions](hits/reactions.md) |
| A bomb, a burning blade, a rocket: damage over an area | [`Blast`](reference.md#blast), or [`BlastOnHit`](reference.md#blastonhit) beside a hit area or a projectile | `HitLanded`, `BlastHit`, `Blasted` | [Blasts](blast.md) |
| To ask the hit queries yourself | `Overlaps`, `View::aimed_at` | | [Shots, swings and aiming](aim.md) |

And these are the library's, with their chapter:

| You want | Put this on an entity | You can read | Part |
|---|---|---|---|
| Something that can be hurt and die | [`Health`](rules-reference.md#health) beside the collider | `Hurt`, `Died` | [Health and damage](rules/health.md#health-and-damage) |
| Teams; a head that hurts twice as much; fire that hurts some things less | [`Team`](rules-reference.md#team), [`HurtScale`](rules-reference.md#hurtscale), [`Resistance`](rules-reference.md#resistance) | | [Sides, parts and kinds of damage](rules/sides-and-kinds.md) |
| A push when it is hit; a sound, smoke, a blast and gone after it dies | [`KnockOnHit`](rules-reference.md#knockonhit), [`SoundOnDeath`](rules-reference.md#soundondeath) and its neighbours | | [Pushes, and what a death does](rules/pushes-and-deaths.md) |

The same components can come from custom properties on a Blender object:
[`Hurtbox`](#the-hurtbox-property),
[the `Hitbox` family](hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties)
and [the `HitboxWindow` family](hits/hit-areas.md#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties);
the library's have theirs in its chapter. `Projectile`, `Launch`, `Magazine`, `Shoot`,
`AimProbe` and `HitGate` have no property: a game puts those on in code.

Two examples are read through from their first line:
[`hitboxes`](hits/hit-areas.md#the-hitboxes-example) (a figure whose blade hurts only
during the cut of its attack animation) and
[`projectiles`](hits/projectiles.md#the-projectiles-example) (six lanes of balls and
shots). Both check themselves: `./x pc hitboxes --release --test`.

## What a hit is

A target is an entity with a [`Collider`](reference.md#collider): its shape. That is all
the engine needs to hit it. Whatever hits carries a [`Damage`](reference.md#damage): three
numbers that the engine carries from the attack to the message and gives no meaning to.

From `examples/projectiles/src/lib.rs`:

```rust
const BULLET: Damage = Damage::new(25.0).of_kind(1);
```

- `amount`: how much. What it is taken from is your game's: health, a shield, a score.
- `kind`: a bare number, 0 unless `of_kind` says otherwise. Which number is fire is your
  game's to say. [The library names some](rules/sides-and-kinds.md#kinds-of-damage-and-resistance)
  and has a `Resistance` for targets that take more or less of one.
- `knock` (`.with_knock(2.0)`): how hard it pushes, in metres a second. Nothing moves by
  it unless a rule of the game moves it
  ([A push](rules/pushes-and-deaths.md#a-push-knockonhit)).

When something meets the target, the engine sends one message, **`HitLanded`**: who
attacked, who was hit, the damage as the attack said it, the point, and the direction the
surface faces there. It is sent for every target, whatever else the target has. The engine
takes nothing from anyone, despawns nothing and pushes nothing. Everything after that is a
system that reads the message: one of the engine's [reactions](hits/reactions.md), one of
[the library's rules](rules.md), or one of yours.

## Who can be hit

Three things decide, from coarse to fine: layers, the owner and the gate. A fourth,
`Hurtbox`, says that a collider is a part of something else.

**Layers.** Every hit area, projectile and shot has a `filter`
([`HitFilter`](aim.md#what-a-question-sees-hitfilter)): the layers it sees. A blade
with `HitFilter::mask(ENEMY)` passes through crates and friends as if they were not
there. Triggers are never hit unless the filter says `.with_triggers()`.

**The owner.** `.owned_by(player)` on a `Hitbox`, a `Projectile` or a `Shoot` names
who attacks. The owner is never hit by its own blade or ball, and the messages name
it: `HitLanded::attacker`, and the library's `Hurt::attacker` and `Died::by`. A `Launch`
or a `Shoot` makes its muzzle the owner unless told otherwise.

### The gate

For everything layers and owners cannot say, the engine asks the game. A
[`HitGate`](reference.md#hitgate) is a number and a function. Guards and townsfolk that
never hit each other, and bandits at war with everyone:

From `examples/thicket/tests/guide.rs`:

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

When the attacker (the `owner`, or the entity itself when it has none) and the target
**both** have a gate, the attacker's function is asked with the two keys *before* the hit
is made. `false`: there is no hit at all. No `HitLanded` is sent, a projectile flies on
through without using up a pierce, and a swing has not counted the target. Something
without a gate hits and is hit by anything its layers allow. The engine gives the number
no meaning, and a game that puts no gate on anything has no code for it.

The library's [`Team(n)`](rules/sides-and-kinds.md#sides) is the smallest use of it: the
team is the key, and the function says "the keys differ".

### Parts of a body

A collider can stand for a part of something. `Hurtbox::of(enemy)` on an entity with
its own `Collider` passes its hits to `enemy`: `HitLanded::target` is the enemy, and
`HitLanded::collider` the part that was met.

In outline (not from an example):

```rust
commands.spawn((
    Hurtbox::of(enemy),
    Collider::sphere(0.2).with_layers(ENEMY, 0),
    Transform::from_xyz(0.0, 1.6, 0.0),
    ChildOf(enemy),
));
```

All parts of one owner are one target: a blade that passes through the body and the
head hits once in a swing, whichever part it met first; a blast counts the nearest. The
gate that is asked is the owner's.

That is geometry, and the engine's. How much a hit on that part is *worth* is a rule:
the library's [`HurtScale`](rules/sides-and-kinds.md#parts-that-hurt-more) beside the
`Hurtbox`.

### A hit of your own

A trap or a spell of your own sends hits by writing a `HitLanded`, and every reaction and
rule answers it like any other ([one that only pushes](rules/health.md#harm-that-is-no-hit-and-healing)).
Ask [`HitSides`](reference.md#hitsides) first, a system parameter, so that parts, the
owner and the gate count as they do for the engine's own hits:

In outline (not from an example):

```rust
fn spikes(sides: HitSides, mut hits: MessageWriter<HitLanded>, /* ... */) {
    // `collider` touches the spikes of `trap`.
    if let Some(target) = sides.target_of(trap, collider) {
        hits.write(HitLanded { attacker: trap, source: trap, target, collider, damage, point, normal });
    }
}
```

`sides.target_of(attacker, collider)` is the entity the hit is on, or `None` when it is
the attacker itself or the gate refuses. `sides.owner_of(collider)` is the first half of
that question (whose part it is), `sides.sends(attacker, target)` the second.

### Try changing

Every hit passes through `target_of` in `crates/bevy_ps2/src/damage.rs`, which asks.

| Change | What you see | What the checks report |
|---|---|---|
| `examples/projectiles/src/lib.rs`: the `Team(1)` of the muzzles taken out, and with it their gate | The balls of the first lane stop at the friend, which is hurt like anybody | 13 passed, 4 failed: "three balls stopped at the first dummy and took all of its health", "the dummy behind it and the friend on the muzzle's team were not hit", "the third hit killed it, and the message names the muzzle", "each ball stopped at the dummy's near side" |
| `examples/hitboxes/src/lib.rs`: the fencer's `.owned_by(fencer),` taken out | The same dummies are hurt; the messages name no attacker | 11 passed, 1 failed: "three hits of 10 took the front dummy's 25 health, and it ..." |
| `examples/hitboxes/src/lib.rs`: `HitGate`s with the same number on the dummies and on the blade (`BladeEdge`), none on the fencer | Nothing changes: with an owner, only the owner's gate is asked (`target_of` is given the attacker) | All 12 pass |
| The same: a gate on the fencer and none on the dummies | The dummies are hit: the function is asked only when both have one | All 12 pass. With one on the dummies too, 8 passed, 4 failed: the fencer's hits are gone |

### Common mistakes

- **A friend is hit**: one of the two has no gate, or the hit area has an owner and the
  gate is on the blade instead of on the owner.
- **Friends block shots**: the gate stops the hit, not the meeting. A projectile passes
  a friend, a shot stops there without a hit. Put friends on a layer the shot's filter
  does not see if it should pass them.
- **A head counts as a second enemy**: its collider has no `Hurtbox`, so it is a
  target of its own.
- **An enemy is hit by its own blade**: the hit area has no owner and sees the
  enemy's layer.

### Used in

Every example in which `HitGate`, `Team(1)`, `Hurtbox` or `.owned_by` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `.owned_by` at `examples/blast/src/lib.rs` line 320 | The arm's blade does not hurt the arm |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `.owned_by` at `examples/hitboxes/src/lib.rs` line 266 | The fencer's blade does not hurt the fencer |
| [`playground`](blender/playground.md#the-playground-example) | `Hurtbox` at `examples/playground/src/lib.rs` line 99 | Registered as a property |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Team(1)` at `examples/projectiles/src/lib.rs` line 230 | A magazine and one of its targets are of one team |
| [`thicket`](rules/thicket.md#the-thicket-example) | `HitGate` at `examples/thicket/src/lib.rs` line 402; `.owned_by` at `examples/thicket/src/kinds/beetle.rs` line 85 | `arrive` looks that the gardener got the gate its `Health` and `Team` bring; a beetle's jaws attack for the beetle, so the teams of the two are asked |

## The `Hurtbox` property

### What it does

Makes an object's collider a [part of another object](#parts-of-a-body): a hit on it
is a hit on the object it names. How hard it counts there is the library's
[`HurtScale`](rules/sides-and-kinds.md#the-hurtscale-property) beside it.

### Where to put it in Blender

On the **object that is the part** (a head, a shield): Object tab → Custom Properties
→ New, type String, or an object picked with the
[add-on](workflow/addon.md#the-panel). The game registers it with
`app.property_in_scene::<Hurtbox>("Hurtbox")`: the property names another object, so
it is read once every object of the scene exists
([Properties that name other things](workflow/copies-and-rules.md#properties-that-name-other-things)).

### Value and default

| | |
|---|---|
| Value | Text: the name of an object of the same scene |
| Default | Not there: the object is a target of its own |

### What it becomes in the game

`Hurtbox = Guard` on the object `Head` becomes `Hurtbox::of(guard)` on the head's entity,
where `guard` is the entity of the object called `Guard`. As with [`Health`](rules/health.md#the-health-and-invulnerable-properties),
the head needs a
[`Collider`](collision/colliders-and-triggers.md#the-collider-and-colliderhalf-properties)
of its own: a property beside this one, or one added in code.

### Example

The guard's head in [`examples/playground`](blender/playground.md), an object under the
guard with everything a part needs beside it:

From `examples/playground/make-assets.py`, lines 183-185:

```python
level.box("Head", (-0.18, -0.18, -0.18), (0.18, 0.18, 0.18), (235, 200, 160), at=(0, 0.85, 0), parent=guard, extras={
    "Collider": 0.2, "Layers": TARGET, "Mask": 0, "Hurtbox": "Guard", "HurtScale": 2.0,
})
```

### The same from code

[Parts of a body](#parts-of-a-body) says what to spawn.

### What the converter and the loader do

1. **Export** and **build**: as for [`Health`](rules/health.md#what-the-converter-and-the-loader-do);
   the name is written as text, an object picked in the add-on as its name.
2. **Spawn**: when the whole scene has been spawned (`settle` in
   `crates/bevy_ps2/src/properties.rs`), `Hurtbox::from_scene` in
   `crates/bevy_ps2/src/damage.rs` looks the name up with `InScene::named` and
   inserts the component.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the guard's `Head`. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"Hurtbox": "Gaurd"`, a name no object has | No component. The build warns, and the game prints `Hurtbox: there is no object called 'Gaurd'`. The blade still meets the head, which is now a target of its own without a `Health` | 19 passed, 4 failed: "the blade met the guard's head, a part of the guard, …" and the three that need the guard's death |
| `"Hurtbox": 3`, a number | The same. The build warns `'Hurtbox' should be text, and is 3`. The game says nothing | The same four |

Registered with `app.property` instead of `app.property_in_scene` it does not compile:
`Hurtbox` is made by `FromScene` only.

### Common mistakes

- **The head is its own enemy**: the name is misspelt (look for the printed line), or
  the property was not registered.
- **The part cannot be hit**: it has no `Collider`.

### Used in

Every example in which `"Hurtbox"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](blender/playground.md#the-playground-example) | `"Hurtbox"` at `examples/playground/make-assets.py` line 184 | On the guard's head, which counts twice |

### Limits and messages

Console status: built for the console, not run on one yet. The only message is the
one for a name no object has.

## Reading the messages

Everything the engine has to say about hits it says with messages. A system reads
them with a `MessageReader`, as [`record` of `hitboxes`](rules/health.md#the-smallest-working-code)
does.

| Message | Sent when | Fields |
|---|---|---|
| [`HitLanded`](reference.md#hitlanded) | a hit area, projectile, shot or blast met a target | `attacker`, `source` (the entity with the hit area, the projectile, or the one that shot), `target`, `collider` (the part that was met), `damage` (as the attack said it, until a rule of the game changes it), `point`, `normal` (from the target towards what hit it, length 1) |
| [`Hurt`](rules-reference.md#hurt), the library's | a hit lowered a `Health` | `target`, `attacker`, `damage`, `left` |
| [`Died`](rules-reference.md#died), the library's | a `Health` reached zero | `entity`, `by` (the attacker of the last hit) |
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
that. `HitLanded` comes with the first `Hitbox`, `Projectile`, `Shoot` or `Blast`; `ProjectileStopped` with the first
`Projectile`; `Shot` with the first `Shoot`. The library's plugins say it themselves: a game with
`HealthPlugin` reads `HitLanded`, `Hurt` and `Died` from its first frame. If a reader of
yours can run earlier than the first sender, register the message yourself, which does no
harm beside the engine's own. For `HitLanded` there is a function that does it:
`bevy_ps2::expect_hits(app.world_mut())` in `main`.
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

Steps 2 to 5 are the engine's, and with them the frame's hits are all sent: steps 4
and 5 are its *late jobs* (`Ps2Systems::LateJobs`). The game's rules come after them. A
system of your own that reads the frame's hits goes there:

In outline (not from an example):

```rust
app.add_systems(PostUpdate, take_hits.after(Ps2Systems::LateJobs));
```

The library's rules do, in this order (its `RuleSet`):

6. `HurtScale`: each hit is scaled by the part that was met.
7. `Resistance`: and by the share its target takes of its kind.
8. `Health` takes the frame's hits and sends `Hurt` and `Died`.
9. `HealOnTouch`: the frame's overlaps.

So a cut that reaches a target this frame lowers its health this frame, and the game
sees the messages in the next frame's `Update`. A projectile that a `Launch` fires in
step 4 starts to fly in step 2 of the next frame.

Step 2 is among `Ps2Systems::Jobs`, all in `PostUpdate`
([Ordering against the engine](lifecycle/engine.md#ordering-against-the-engine)).
[When the rules run](rules.md#when-the-rules-run) has the whole table, with what answers
a hit of the frame before.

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

Console status: hit areas, projectiles and reactions have **run on a real PlayStation 2**
in `blast` and `reactions`. Their time there has not been measured by itself.

- **A game without these components has none of this code.** Measured: `hello`,
  `quads` and `rally` are the same size with and without the modules, within the size
  guard's margin.
- **Nothing is allocated each frame**, with one exception: a `Launch` without a
  `Magazine` spawns an entity.
- Each part says what its own work is: [a hit area](hits/hit-areas.md#what-it-costs),
  [a window](hits/hit-areas.md#what-it-costs-1),
  [a projectile](hits/projectiles.md#what-it-costs),
  [a shot](hits/projectiles.md#what-it-costs-1).
- Blasts are jobs of their own, in a game only if it uses them:
  [Blasts: what it costs](blast.md#what-it-costs).
- The library's rules are systems of the game's, each in the program only when its
  plugin is added: [What the rules cost](rules.md#what-it-costs).
- Colliders are balls and boxes in line with the world's axes
  ([Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers)).

## Related chapters

- [Hit areas on a blade](hits/hit-areas.md) and
  [Projectiles and shots](hits/projectiles.md): the two other pages of this chapter.
- [Reactions](hits/reactions.md): sounds, sparks and a blink by component.
- [Blasts](blast.md): damage over an area.
- [Rules are yours](rules.md): what a hit costs, and what a death does.
- [Shots, swings and aiming](aim.md): the hit queries under all of this, and aim
  assist.
- [Colliders, layers and trigger zones](collision/colliders-and-triggers.md): a
  target's shape.
- [Properties in Blender, components in the game](blender-properties.md): how a
  custom property becomes a component.
- [The engine's place in the frame](lifecycle/engine.md): the order of the engine's
  work, and how to order a system against it.
