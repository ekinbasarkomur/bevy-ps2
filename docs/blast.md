# Blasts: damage over an area

A bomb, a burning sword, a rocket, a barrel that goes up, a patch of fire on the
ground: each hurts everything round a point, most in the middle and less towards the
edge. In this engine that is one component, `Blast`. You say how far it reaches and
what it does at its middle; the engine finds who is in it, works out what each one
takes for its distance, and sends the same messages every other hit sends.

![A yard seen from above: grey balls on a lawn, the ones on the left in shades of red round an orange ball of lines, three red barrels in front; lines of numbers at the top](images/examples/blast.png)
*`blast`, the example of this chapter, after its bomb went off on the left: the nearer
a dummy stood, the redder it is. The orange ball of lines is the patch the bomb left
burning, drawn by the `debug` feature. The numbers at the top are what each dummy took.*

Everything in this chapter can be run and changed in `examples/blast`:

```sh
./x pc blast --run       # a window: Space a bomb, C the blades, V the rockets, F a shot at the barrels, E whole again
./x pc blast --test      # the same yard played by a script, then 26 checks
```

The example passes its 26 checks on a PC, in a browser and on a real PlayStation 2; the
times in this chapter say where they were taken.

If you have not met `Damage`, `HitLanded` and hit areas yet, read [Hits](hits.md) first:
this chapter builds on it.

**The blast is the engine's; what it means to be hurt by one is the game's.** The engine
finds who is in reach and sends the hits. Health, death, resistance to a kind, the push and
"it bursts when it dies" are rules, and the example takes them from the library beside the
engine ([Rules are yours](rules.md)). This chapter names them where they matter, each
marked as the library's.

## In this chapter

- [Three layers: who, how much, what is born](#three-layers-who-how-much-what-is-born):
  where a blast sits among the parts of a hit.
- [A blast: damage round a point](#a-blast-damage-round-a-point): the component, how
  the damage falls off, who is hurt, walls, the messages.
- [A blast that goes on: a burning patch](#a-blast-that-goes-on-a-burning-patch).
- [When things happen in a frame](#when-things-happen-in-a-frame),
  [Seeing them](#seeing-them), [What it costs](#what-it-costs), [Limits](#limits).

And on pages of their own:

- [Blasts born of a hit](blast/born-of-a-hit.md): a burning blade, a rocket; recipes; the
  Blender properties.
- With the library's rules: [a barrel that goes up when it dies](rules/pushes-and-deaths.md#bursting-at-a-death-a-barrel),
  and [kinds of damage and resistance](rules/sides-and-kinds.md#kinds-of-damage-and-resistance),
  fire and the rest.
- [The `blast` example](blast/example.md#the-blast-example), toured.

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
| 3. Effects are born | What does the hit set off? | A [`Blast`](reference.md#blast) at the point of contact ([`BlastOnHit`](reference.md#blastonhit)), at a death (the library's [`BlastOnDeath`](rules-reference.md#blastondeath)), or wherever the game spawns one. Also the [reactions](hits/reactions.md): a sound, sparks, a push | Components beside the contact, or on the target |

The contact never decides the amount: it only finds the target and the point. The
amount comes from the attack's `Damage`. What happens round that point is a third
thing, added or left out without touching the other two. The burning blade in the
example is the plain blade plus one component. The first two layers are
[Hits](hits.md); this chapter is the third.

A target takes each hit through the game's rules: with the library's, its `Resistance` to
the hit's kind ([Kinds of damage](rules/sides-and-kinds.md#kinds-of-damage-and-resistance)),
then its `Health`.

## A blast: damage round a point

A `Blast` is a component on an entity with a `Transform`. After this frame's `Update`,
everything with a [`Collider`](collision/colliders-and-triggers.md#colliders-and-layers)
within its radius of the entity's place is hit once, and then the entity is despawned.
You do not write a system for any of it.

### The smallest working code

The example's bomb. Its numbers are one constant:

From `examples/blast/src/lib.rs`, lines 78-81:

```rust
const BOMB: Blast = Blast::new(6.0, Damage::new(60.0).of_kind(kind::FIRE).with_knock(6.0))
    .with_inner(1.0)
    .with_filter(BOTH)
    .blocked_by_walls();
```

The bomb itself is a ball with a fuse, which is the game's own (a component with a
number that a system counts down). When the fuse runs out, the game puts the blast on
the ball:

From `examples/blast/src/lib.rs`, lines 471-477:

```rust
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

A blast with nothing more said is `Blast::new(radius, damage)` beside a `Transform`;
the example spawns one that way where its bomb went off
([the burning patch](#a-blast-that-goes-on-a-burning-patch)).

Run it (`./x pc blast --test`) and the first line of the report is the falloff as
numbers. The dummies stand with their near sides 1, 2, 3, 4, 5 and 7 metres from the
bomb:

```text
the bomb (blast put on it in frame 59, read [60]) took [60.0, 48.0, 36.0, 24.000006, 11.999999]
```

60 at 1 metre (the inner radius), then 12 less for each metre, and nothing at 7. The
same numbers are on the screen's first line while you play.

### How the damage falls off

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
reach. The example's checks use it:

From `examples/blast/src/lib.rs`, lines 795-798:

```rust
    let fire_at = |at: Vec3| {
        let distance = (at.distance(contact) - 0.3).max(0.0);
        FLAME.share_at(distance).map_or(0.0, |share| 12.0 * share)
    };
```

**The distance is to the nearest point of the target's collider, not to its middle.**
A crate four metres wide whose middle is five metres from a blast of four is hit: its
near side is three metres away. That is also why the example names its dummies by
where their near sides are: a dummy "at 2 m" has its middle 2.5 metres away and is
half a metre thick. A blast in the middle of a thing, or anywhere inside its collider,
is at distance 0 from it.

The push (`Damage::knock`) falls off with the same share. The kind does not change.

### Who is hurt

A blast hits **colliders**, as a hit area does: every `Collider` its `filter` sees
([`HitFilter`](reference.md#hitfilter): by layer; triggers only if asked). The rules
are the ones every other hit follows ([Hits](hits.md)):

| Rule | How |
|---|---|
| Only some layers | `.with_filter(HitFilter::mask(ENEMY \| CRATE))` |
| It attacks for someone | `.owned_by(player)`: named as the hits' attacker |
| The owner is not hurt | By default. `.hurting_owner()` turns that off (a grenade at your own feet) |
| The owner's side is not hurt | Whom the attacker's [`HitGate`](reference.md#hitgate) refuses is never hit, `hurting_owner` or not: with the library's [`Team`](rules-reference.md#team), things of the attacker's team. With no owner the blast's own entity is the attacker: give *it* a `Team` (or a gate) |
| One target left out | `.sparing(entity)` |
| A body made of parts | Colliders with a [`Hurtbox`](reference.md#hurtbox) count for their owner. One target is hit once however many of its parts are in the area: by the **nearest** part, which is named in `HitLanded::collider`. The library's `HurtScale` on that part then scales the hit, as it does a blade's |
| Each target once | Once for each application. A blast that is applied once hits each target once |

The engine sends the `HitLanded` whatever the target has: a crate without the library's
`Health` and with its [`KnockOnHit`](rules/pushes-and-deaths.md#a-push-knockonhit) is
pushed although it cannot be hurt. A dead target is met and, by the library's `Health`,
not hurt: no `Hurt`, no second `Died`.

### Walls that shelter

Without more said, a blast goes through walls: it only measures distances. With
`.blocked_by_walls()` a target is spared when the level's collision is in the straight
line from the blast's middle to the **middle of the target's collider**.

In the example one dummy stands behind a wall, as far from the bomb as another that
stands in the open:

```text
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

### What a blast sends

| Message | When | What it says |
|---|---|---|
| [`HitLanded`](reference.md#hitlanded) | For each target | The usual hit: `attacker`, `source`, `target`, `damage` (after the falloff), `point` (the target's nearest point), `normal` |
| [`BlastHit`](reference.md#blasthit) | For each target, beside its `HitLanded` | The same, and `centre`, `distance` and `share` |
| [`Blasted`](reference.md#blasted) | Once for each application, even when nothing was in it | `centre`, `radius`, `damage` at the middle, how many it `hit` |

Because the first is the usual `HitLanded`, everything that listens to hits works with
no change: the engine's [reactions](hits/reactions.md) `SoundOnHit` and `FlashOnHit`
sound and blink; the library's `Health` goes down and sends `Hurt` and `Died`, and its
`DespawnOnDeath` removes.

A game system reads all three in `Update`, the frame after they were sent, like every
message of the engine
([Messages](lifecycle/messages.md#when-the-engines-messages-arrive)). The example's
`record` does, and uses `Blasted` for what a blast leaves behind:

From `examples/blast/src/lib.rs`, lines 531-541:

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

**The flash, the smoke, the bang, the camera's shake** belong in such a reader, at
`Blasted::centre`: `blast.radius` says how big to make them.

**The push.** A hit's `normal` points from the target towards what hit it, and the library's `KnockOnHit` pushes the other way. A blast's `normal` points from the target's middle
towards the blast's middle, so things fly away from the middle, and by less the
further they stood. In the example the dummy 5 metres out has a `KnockOnHit::new(1.0)`;
the bomb's push is 6 metres a second at the middle, a fifth of it there:

```text
the dummy at 5 m moved 0.1488 m, 0.1488 of it straight away from the bomb
```

(1.2 metres a second over the reaction's drag of 8 is 0.15 metres.)

**Telling a blast's hits from a blade's.** Read `BlastHit` instead of `HitLanded`; or
give the blast a kind of its own and look at `hit.damage.kind`.

### Settings and defaults

| Field | Set with | Default | What it is |
|---|---|---|---|
| `radius` | `Blast::new(radius, ..)` | (you give it) | How far the blast reaches, metres |
| `damage` | `Blast::new(.., damage)` | (you give it) | The `Damage` at the middle: amount, kind, knock |
| `inner` | `.with_inner(metres)` | 0 | Within this many metres the damage is whole |
| `edge` | `.with_edge(share)` | 0: it falls to nothing | The share of the damage left at `radius`, 0 to 1 |
| `falloff` | `.with_falloff(..)` | `Falloff::Linear` | The shape of the way down between `inner` and `radius` |
| `filter` | `.with_filter(..)` | every collider that is not a trigger | Which colliders it hits |
| `owner` | `.owned_by(entity)` | none: the blast's own entity attacks | Who attacks: it is spared, and so is whom its `HitGate` refuses (with the library: its `Team`) |
| `hurts_owner` | `.hurting_owner()` | off | The owner is hurt too |
| `spare` | `.sparing(entity)` | none | One target that is not hurt |
| `walls` | `.blocked_by_walls()` | `BlastWalls::OFF` | Whether the level's walls shelter |
| `every`, `life` | `.burning(every, life)` | once | [A blast that goes on](#a-blast-that-goes-on-a-burning-patch) |
| `despawn` | `.kept()` switches it off | on | Whether the entity is despawned when the blast is over; off: only the component is taken off |

`Blast::targets(..)` finds whom a blast would hit without sending anything, for a game
that wants the list ([reference](reference.md#blast)).

### Set off from a system

The system parameter [`Blasts`](reference.md#blasts) applies a blast at once, from any
system, without spawning anything, and sends the same messages a `Blast` on an entity
sends. The library's barrel is one call of it:

From `crates/rules/src/blast.rs`:

```rust
            blasts.set_off(&on_death.blast, centre, died.entity, level);
```

`set_off(&blast, centre, source, level)`: the blast, where its middle is, who is named as
the hits' source (and as the attacker unless the blast has an owner), and which level's
walls shelter (`None`: the one in play). It returns whom it hit.

A game whose only blasts come from `Blasts` says once that their messages are to be known,
because no `Blast` or `BlastOnHit` will ever be spawned to do it:
`bevy_ps2::expect_blasts(app.world_mut())` in `main`. (The library's `BlastOnDeathPlugin`
does.)

### Try changing

Each row is one change to `const BOMB` (or the line named) in
`examples/blast/src/lib.rs`, run with `./x pc blast --release --test`; the numbers are
from the lines the run prints. A check that fails after a change is not a bug: it is
the example noticing the change (most of its checks name the numbers of the unchanged
yard).

Unchanged, the five dummies round the bomb took 60, 48, 36, 24 and 12, the one at 7
metres nothing, the owner nothing, the sheltered one nothing; the dummy at 5 metres
slid 0.149 m; 12 blasts, 21 blast hits; all 26 checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| `Blast::new(6.0, ..)` → `8.0` | The same falling off, over 8 metres: 60, 51.4, 42.9, 34.3 and 25.7; the dummy at 7 metres takes 8.6, and two of the dummies round the burning blade are reached too (24 blast hits) | 10 checks fail |
| take `.with_inner(1.0)` out | No full share within a metre: 50, 40, 30, 20, 10; the slide is 0.12 m | 6 checks fail |
| add `.with_falloff(Falloff::Smooth)` | More near the middle, less near the edge: 60, 53.8, 38.9, 21.1, 6.2; the slide is 0.08 m | 6 checks fail (from the notes of the run made when the guide was first written) |
| add `.with_edge(0.25)` | Nothing in reach gets away lightly: 60, 51, 42, 33, 24; the slide is 0.30 m | 6 checks fail (from the same notes) |
| take `.blocked_by_walls()` out | The sheltered dummy takes 36 like the other at 3 metres; 22 blast hits | 2 checks fail |
| `.insert(BOMB.owned_by(yard.owner))` → `.insert(BOMB)` | The owner takes 48 like the other at 2 metres: nobody is spared by a blast without an owner | 3 checks fail |
| `.with_knock(6.0)` → `12.0` | The 5-metre dummy slides twice as far: "moved 0.2989 m" | 1 check fails (from the same notes) |

![The yard as the bomb goes off: a ball of yellow lines reaches five grey and red dummies; the top line gives what each took](images/blast/bomb.png)
*The bomb as it is, three frames after its blast: 6 metres.*

![The same moment with a larger ball of lines, which also reaches the dummies round the blade](images/blast/bomb-radius-8.png)
*`Blast::new(8.0, ..)`: the lines are drawn at the radius, so a change shows at once.*

### Common mistakes

| What you see | Why | Do |
|---|---|---|
| Nothing is hurt | The targets have no `Collider`, or the blast's filter does not see their layer | A `Collider` on everything that can be hurt; `HitFilter::mask(..)` with their layers |
| The blast went off at the world's origin | The entity had no `Transform`, or it was inserted on an entity that had not been given a place yet | Spawn it with `Transform::from_translation(..)` |
| A target at the edge takes almost nothing | That is the falloff | `.with_edge(0.25)` for a least share, `.with_inner(..)` for a wider middle, or `Falloff::None` |
| The one who threw it is hurt | The blast has no owner | `.owned_by(thrower)` |
| The one who threw it is *not* hurt and should be | An owner is spared | `.hurting_owner()` |
| Friends of the thrower are hurt | They have no `HitGate` (with the library: no `Team`), or another one | The same `Team` on the owner and its friends |
| A wall does not shelter | Walls are off unless asked; or the level has no collision; or several levels are loaded | `.blocked_by_walls()`; `ColliderMarker` objects or a `COL_` collection ([Collision](collision.md)); `InLevel(level)` on the blast's entity |
| A wall shelters something that sticks out past it | The line goes to the middle of the target's collider | Nothing in the engine: it is one line. Put the collider's middle where it should count |
| Bevy refuses to run my system that reads `Blasted` or `BlastHit` | The engine makes each message known when the first component that sends it is added; your system ran before that | `bevy_ps2::expect_blasts(app.world_mut())` when you build the app: it makes `HitLanded`, `BlastHit` and `Blasted` known, and does no harm beside the engine's own |
| A `BlastOnDeath`, a `Resistance` or a `KnockOnHit` in code does nothing | They are the library's, and its plugin is not in the game | `app.add_plugins((BlastOnDeathPlugin, ResistancePlugin, KnockPlugin))`: the ones you use |
| A system of mine with `Blasts` fails in a game that never spawns a `Blast` | The blast's messages were never made known | `bevy_ps2::expect_blasts(app.world_mut())` once, when you build the app |

### Used in

Every example in which `Blast`, `Blasted`, `BlastHit` or `Falloff` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `Blast` at `examples/blast/src/lib.rs` line 78; `Blasted` at line 201; `BlastHit` at line 202; `Falloff` at line 87 | The bomb among dummies at measured distances, the patch it leaves, and the blasts of the blade, the rockets and the barrels |
| [`playground`](blender/playground.md#the-playground-example) | `Blast` at `examples/playground/src/lib.rs` line 109 | Registered as a property: the thorns, a blast that goes off every half second |
| [`thicket`](rules/thicket.md#the-thicket-example) | `Blast` at `examples/thicket/src/kinds/gardener.rs` line 37; `Blasted` at `examples/thicket/src/lib.rs` line 363; `Falloff` at `examples/thicket/src/kinds/sporepod.rs` line 50 | The embers of a jar (fire, sheltered by the hedge) and a spore pod's burst, whole to its edge; `record` keeps every `Blasted` |

## A blast that goes on: a burning patch

Fire on the ground, a cloud of gas, a healing spring's opposite: an area that hurts
again and again for a while. That is the same component with two more numbers.

`Blast::burning(every, life)` makes one that is applied at once, then every `every`
seconds while no more than `life` seconds have passed. Each application hurts each
target in it once. When it is over the entity is despawned, like any other blast
(`.kept()` leaves the entity and takes only the component off).

### The smallest working code

The example leaves a patch where its bomb went off:

From `examples/blast/src/lib.rs`, lines 86-89:

```rust
const PATCH: Blast = Blast::new(1.6, Damage::new(3.0).of_kind(kind::FIRE))
    .with_falloff(Falloff::None)
    .with_filter(BOTH)
    .burning(0.5, 2.0);
```

It is spawned by the reader of `Blasted` quoted
[above](#what-a-blast-sends): `commands.spawn((PATCH, Transform::from_translation(blast.centre)))`.

- `Falloff::None`: everything inside the 1.6 metres takes the whole 3, wherever it
  stands.
- `.burning(0.5, 2.0)`: every half second for two seconds. That is five times (at 0,
  0.5, 1, 1.5 and 2 seconds), and the one dummy standing in it takes 3 each time:

```text
the patch burned on frames [61, 91, 121, 151, 181]; the dummy in it took [(61, 3.0, 1), (91, 3.0, 1), (121, 3.0, 1), (151, 3.0, 1), (181, 3.0, 1)]
```

A burning area follows its entity: make it a child of something that moves and the
fire moves with it. Without a `life` (`f32::INFINITY`) it burns until you despawn it.
Each application sends its own `Blasted`, and its targets are found afresh: what walks
in later is burnt from then on, what walks out is not.

### Try changing

Each row is one change to `const PATCH` in `examples/blast/src/lib.rs`, run with
`./x pc blast --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| `.burning(0.5, 2.0)` → `.burning(0.25, 2.0)` | Nine ticks a quarter of a second apart, on frames 61, 76, 91 and so on to 181; the dummy has lost 87 at the end, 60 of them to the bomb; 16 blasts | 3 checks fail |
| → `.burning(0.5, 1.9)` | Four ticks: the fifth would come at exactly two seconds, and the patch ends before it. The dummy has lost 72 | 3 checks fail |
| → `.burning(0.5, 2.0).kept()` | It burns the same five times, and its entity is still there afterwards, for the game to use again | 1 check fails |
| → `.burning(1.0, 2.0)` | Three slow ticks, on frames 61, 121 and 181; the dummy has lost 69 at the end, not 75 | 10 blasts; 3 checks fail (from the notes of the run made when the guide was first written) |
| take `.with_falloff(Falloff::None)` out | A weak fire: the dummy stands a metre from the middle of a patch of 1.6, and takes 1.125 a tick instead of 3 | 1 check fails (from the same notes) |

### Common mistakes

- **The patch hurts 5 times, I wanted 4**: the first is at once, and the one at `life`
  counts. `burning(0.5, 1.9)`.
- **A burning blast on a hit or a death does not burn on**: `BlastOnHit` and
  `BlastOnDeath` apply their blast once; `every` and `life` are not looked at there.
  Read `Blasted` and spawn a burning `Blast`, as the example does.
- **A healing spring does not heal**: a blast of negative damage does not heal;
  `Health` never goes up from a hit. Read `BlastHit` and call `health.heal(..)` for its
  targets yourself.
- **The fire never goes out**: no `life` was given and nothing despawns the entity.

### Used in

Every example in which `.burning` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](blast/example.md#the-blast-example) | `.burning` at `examples/blast/src/lib.rs` line 89 | The patch where the bomb went off: 3 of fire five times, half a second apart |

### What it costs

Console status: **passed on a console**, in `blast` (27 December 2026). A burning area finds its
targets once every `every` seconds, not every frame; between two applications it costs
a subtraction ([What it costs](#what-it-costs)).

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

The whole frame is in [The engine's place in the frame](lifecycle/engine.md), which
also says how a game puts a system of its own before or after these steps.

## Seeing them

With the `debug` feature and `DebugPlugin` ([Debugging](debugging.md)), one system
draws every blast as a ball of lines. The example adds it beside the one for hit areas:

From `examples/blast/src/lib.rs`, lines 243-247:

```rust
    #[cfg(all(feature = "debug", not(feature = "measure")))]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, (bevy_ps2::draw_blasts, bevy_ps2::draw_hit_areas));
    }
```

A blast that was applied is yellow and fading for a third of a second; a burning one
is orange for as long as it lasts, with its inner radius as a second ball.
`debug.blast(&blast, centre, color)` draws one yourself. Build the example with
`--no-default-features` for none of it.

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
([how](inside/program-size.md#9-looking-at-a-programs-size-yourself)):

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

The example itself, which uses everything in this chapter with projectiles, shots,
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
  ([Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers)).
  Distances are measured to those shapes.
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

## Related chapters

- [Blasts born of a hit](blast/born-of-a-hit.md) and [the example](blast/example.md): the
  rest of this chapter.
- [Rules are yours](rules.md): health, resistance, and a barrel that bursts when it dies.
- [Hits](hits.md): hit areas, health, damage and projectiles.
- [Reactions](hits/reactions.md): what a target does when a blast's hit lands on it.
- [Colliders, layers and trigger zones](collision/colliders-and-triggers.md): what a
  blast can hit; [Collision](collision.md): the walls that shelter.
- [The engine's place in the frame](lifecycle/engine.md) and
  [Messages](lifecycle/messages.md).
- Reference: [`Blast`](reference.md#blast), [`Falloff`](reference.md#falloff),
  [`BlastWalls`](reference.md#blastwalls), [`BlastHit`](reference.md#blasthit),
  [`Blasted`](reference.md#blasted), [`Blasts`](reference.md#blasts).
