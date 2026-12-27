# Pushes, and what a death does

A blow throws its target back; an enemy groans, goes up in smoke and is gone; a barrel
bursts and takes its neighbours along. These are answers to a hit and to a death, and
they are **rules**: whether a thing moves when it is hit, and what dying is, no engine can
know. The library beside the engine (`crates/rules`) has the usual ones, each a component
you put on the thing and a plugin you add once.

![A yard seen from above: in the middle a blade has just cut a red ball, which is white for a moment with yellow sparks flying off it; a green ball on the right](../images/examples/reactions.png)
*[`reactions`](../hits/reactions.md#the-reactions-example): the red dummy dies at this
third cut, groans, leaves smoke and is gone half a second later. The green one on the
right is pushed by the ball that hits it.*

| Component | Answers | What it does | Plugin |
|---|---|---|---|
| [`KnockOnHit`](#a-push-knockonhit) | a hit on the entity | pushed by the damage's `knock` | `KnockPlugin` |
| [`SoundOnDeath`](#a-sound-a-puff-and-gone) | its death | plays a sound | `SoundOnDeathPlugin` |
| [`BurstOnDeath`](#a-sound-a-puff-and-gone) | its death | particles where it stands | `BurstOnDeathPlugin` |
| [`DespawnOnDeath`](#a-sound-a-puff-and-gone) | its death | despawned some seconds later | `DespawnOnDeathPlugin` |
| [`BlastOnDeath`](#bursting-at-a-death-a-barrel) | its death | a [blast](../blast.md) where it stands | `BlastOnDeathPlugin` |

Deaths come from [`Health`](health.md) and `HealthPlugin`. The sound, the sparks and the
blink of a **hit** need no rule and are the engine's: [Reactions](../hits/reactions.md).

`examples/reactions` adds the ones it uses:

From `examples/reactions/src/lib.rs`:

```rust
    .add_plugins(Ps2Plugin)
    .add_plugins((
        HealthPlugin,
        KnockPlugin,
        SoundOnDeathPlugin,
        BurstOnDeathPlugin,
        DespawnOnDeathPlugin,
    ))
```

## A push: `KnockOnHit`

An attack's [`Damage`](../reference.md#damage) can carry a push:
`Damage::with_knock(4.0)` says how hard, in metres a second. The
engine carries the number and moves nothing. The rule is `KnockOnHit` on the target, with
`KnockPlugin` in the game. With one, a hit throws it back and it slides to rest: the
weight of a blow, with no system of yours.

### The smallest working code

From `examples/reactions/src/lib.rs`, lines 333-344:

```rust
    // The pushed dummy, in the lane.
    let big = meshes.add(Mesh::sphere(0.5, 6, 10));
    commands.spawn((
        Dummy("pushed"),
        Health::new(100.0),
        Collider::sphere(0.5).with_layers(DUMMY, 0),
        Mesh3d::new(big, Color(90, 170, 110)),
        Transform::from_translation(PUSHED),
        KnockOnHit::new(1.0),
        SoundOnHit::new(thud),
        BurstOnHit::new(sparks, SPARKS),
    ));
```

`KnockOnHit::new(1.0)` means "as hard as the attack says". The ball that hits this
dummy is `Damage::new(10.0).with_knock(4.0)`, so the dummy starts moving at 4 metres a
second, away from what hit it (against the hit's normal).

The push loses the share `drag` of its speed each second (8 unless set). It carries
about **speed ÷ drag** metres: a knock of 4 with the default drag, half a metre. The
example checks exactly that ("the ball's knock of 4 pushed its dummy half a metre on,
and it came to rest"). Below a centimetre a second the push is at rest: `velocity` is
zero again.

### Walls: let the character carry it

By default the rule moves the entity's `Transform` itself, through anything in the
way. That is right for a dummy, a crate or an enemy on open ground. For something that
walks on a level, switch the moving off with `.carried()`: it then only keeps
the push in its field `velocity`, and the game hands it to whatever moves the thing, so
that walls stop it. `examples/moves` does it for a character the engine walks:

From `examples/moves/src/lib.rs`, lines 401-412:

```rust
    // The struck: its `KnockOnHit` keeps the push and does not move it (`carried`);
    // `carry` copies the push into the `MovePush`, and the engine walks it by that.
    let struck = commands
        .spawn((
            Cast::Struck,
            MoveIntent::default(),
            FaceMovement::default(),
            MovePush::default(),
            KnockOnHit::new(1.0).carried(),
            Transform::from_translation(STRUCK_START),
        ))
        .id();
```

From `examples/moves/src/lib.rs`, lines 690-698:

```rust
/// A hit's push, handed to the engine: the reaction keeps it (and slows it), the
/// `MovePush` is what the character is walked by, so the wall stops it.
fn carry(mut hit: Query<(&KnockOnHit, &mut MovePush)>) {
    for (knock, mut push) in &mut hit {
        if push.0 != knock.velocity {
            push.0 = knock.velocity;
        }
    }
}
```

`MovePush` and the rest of that example belong to
[A character that walks and jumps](../characters.md). A game that walks its character
itself with `Character::walk` adds `knock.velocity` to the velocity it hands to `walk`
instead.

### Settings and defaults

| Field | Set with | Default | What it is |
|---|---|---|---|
| `scale` | `KnockOnHit::new(1.0)` | (you give it) | What the hit's knock is multiplied by: 1 as the attack says, 0.3 for something heavy, 0 for none |
| `drag` | `.with_drag(8.0)` | 8 | The share of its speed the push loses a second |
| `moves` | `.carried()` switches it off | on | Whether the entity's `Transform` is moved by the push |
| `when` | `.when(..)` | `HitWhen::ANY` | [Which hits](../hits/reactions.md#only-some-hits-hitwhen). With `as_attacker()` it is a recoil: the one that hit is pushed the other way |
| `of` | `.of(entity)` | this entity | Whose hits |
| `velocity` | (read it) | zero | The push now, metres a second, in the world's directions |

Two hits add up: each adds its push to `velocity`. A [blast](../blast.md) pushes
through the same component, away from its middle.

### Try changing

| Change | What you see | What the checks report |
|---|---|---|
| In `reactions`: `KnockOnHit::new(1.0),` → `KnockOnHit::new(2.0),` | The green dummy slides twice as far | 18 passed, 1 failed: "the ball's knock of 4 pushed its dummy half a metre on, and it came to rest" |
| In `reactions`: take `KnockOnHit::new(1.0),` out | The green dummy takes the ball and stays where it is | Not run: `knock_on_hit` in `crates/rules/src/knock.rs` moves only entities that have the component; the check "the ball's knock of 4 pushed its dummy half a metre on, and it came to rest" asks for the half metre |
| In `reactions`: `Damage::new(10.0).with_knock(4.0)` → without `.with_knock(4.0)` | The same: a hit without a knock pushes nothing | Not run: `KnockOnHit::push_of` multiplies by the hit's `knock`, which is 0 |
| `KnockOnHit::new(1.0).with_drag(4.0)` | It slides twice as far, a metre, and takes twice as long to stop | Not run: `KnockOnHit::step` takes `drag × seconds` of the speed off each frame |

### Common mistakes

- **Nothing is pushed**: the game did not add `KnockPlugin`, or the attack's `Damage` has no knock (`with_knock`), or the
  target has no `KnockOnHit`. Both are needed.
- **The enemy is pushed through a wall**: the reaction moves the `Transform` and knows
  no walls. Use `.carried()` and hand `velocity` to the character.
- **A carried push moves the thing twice as far**: the `KnockOnHit` was left without
  `.carried()` while a system also feeds its `velocity` to a `MovePush`.
- **The push never ends in a paused game**: it moves on by
  the frame's time like everything else ([Time](../time.md)).

### Used in

Every example in which `KnockOnHit` or `.with_knock` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `KnockOnHit` at `examples/blast/src/lib.rs` line 284; `.with_knock` at line 78 | One dummy, pushed straight away from the bomb |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `.with_knock` at `examples/hitboxes/src/lib.rs` line 52 | Its cut carries a push; nothing there is pushed by it |
| [`moves`](../characters/moves.md#the-moves-example) | `KnockOnHit` at `examples/moves/src/lib.rs` line 409; `.with_knock` at line 682 | A push that a wall stops |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `KnockOnHit` at `examples/reactions/src/lib.rs` line 341; `.with_knock` at line 66 | The ball's knock of 4 pushes the green dummy half a metre |
| [`thicket`](thicket.md#the-thicket-example) | `KnockOnHit` at `examples/thicket/src/lib.rs` line 411; `.with_knock` at `examples/thicket/src/kinds/sporepod.rs` line 42 | `arrive` looks that the scarecrow has it; a pod's burst carries a push of 3 metres a second |

### What it costs

Console status: **run on a real PlayStation 2** (the 19 checks of `reactions`). It reads
the frame's hits and looks at each `KnockOnHit` once a frame; one at rest costs a
comparison. `KnockPlugin` adds 10 KiB to a console program.

## A sound, a puff, and gone

Nothing despawns what dies by itself: a game may want a death animation, a ragdoll, a
[return to life](health.md#coming-back). For everything else there are three answers to
[`Died`](../rules-reference.md#died): a sound, a burst of particles, and going away.

### The smallest working code

The front dummy of `examples/reactions` has all three:

From `examples/reactions/src/lib.rs`:

```rust
            (
                SoundOnDeath::new(groan),
                BurstOnDeath::new(smoke, SMOKE).with_offset(Vec3::Y * 0.2),
                DespawnOnDeath::after(STAY),
            ),
```

- `SoundOnDeath::new(groan)`: one playing of the [cue](../hits/reactions.md#the-sound-a-cue)
  when the entity's `Health` reaches zero.
- `BurstOnDeath::new(smoke, SMOKE)`: 12 particles of the smoke
  [emitter](../hits/reactions.md#sparks-from-the-point-of-the-hit), from where the entity
  stands, **upright** (as the emitter's settings say; there is no hit normal to turn to).
  `.with_offset(..)` moves the start, in the world's directions.
- `DespawnOnDeath::after(STAY)`: half a second later the entity is despawned, with its
  children (the hat goes too).

The dummy has 25 health and the blade takes 10: the third cut kills it. The example
checks that there was one groan, one puff of 12 where it stood, and that it was gone
30 frames after its death and not before.

With `after(0.0)` the entity goes in the frame its death is answered, **after** its
other answers: the sound and the burst still happen. `.of(owner)` on another entity
answers the death of `owner`: a health bar that goes when its owner dies.
`despawn.remaining()` is the time left, `None` while it lives.

### Settings and defaults

| Component | Made with | Also |
|---|---|---|
| `SoundOnDeath` | `SoundOnDeath::new(cue)` | `.of(entity)`; counts in `played` |
| `BurstOnDeath` | `BurstOnDeath::new(emitter_entity, count)` | `.with_offset(vec)`, `.of(entity)`; counts in `bursts` |
| `DespawnOnDeath` | `DespawnOnDeath::after(seconds)` | `.of(entity)`; `remaining()` |

### Try changing

Each row is one change to `examples/reactions/src/lib.rs`, run with
`./x pc reactions --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| `const STAY: f32 = 0.5;` → `0.0` | The dummy is gone one frame after it dies. Its smoke still rises where it stood | 13 passed, 6 failed: every check that reads the dead dummy's counters or place, and "it was gone half a second after it died, and not before" |
| The front dummy's `Health::new(25.0),` → `Health::new(35.0),` | Three cuts of 10 are not enough: it lives, and nobody groans | 16 passed, 3 failed: "the third hit killed it: one groan, one puff of smoke where it stood", "it was gone half a second after it died, and not before", "a sound was heard whenever a reaction said it played one" |
| `DespawnOnDeath::after(STAY),` taken out | The dummy groans, smokes and stays where it died: a dead thing is still hit by the next swing, but dies only once | Not run: `despawn_on_death` in `crates/rules/src/death.rs` despawns only entities with the component; the check "it was gone half a second after it died, and not before" asks for it to go |

### Common mistakes

- **A death does nothing**: the component's plugin is not in the game, or nothing has a
  `Health` (with `HealthPlugin`) to die of.
- **Dead things pile up**: nothing despawns them. `DespawnOnDeath::after(..)`, or your
  own system.
- **The smoke vanished with the enemy**: the `Emitter` was a child of the enemy and
  went with it. Keep shared emitters as entities of their own.
- **A figure's death animation is cut short**: `DespawnOnDeath::after(seconds)` does
  not know the animation's length. Give it the length yourself.
- **It died twice**: it did not. `Died` is sent once for a death; a thing that is
  revived and dies again sends it again, and the countdown of a `DespawnOnDeath` that is
  already running is not started twice.

### Used in

Every example in which `SoundOnDeath`, `BurstOnDeath` or `DespawnOnDeath` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `SoundOnDeath` at `examples/playground/src/lib.rs` line 583; `BurstOnDeath` at line 588 | Only read by the checks: both come from Blender |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `SoundOnDeath` at `examples/reactions/src/lib.rs` line 305; `BurstOnDeath` at line 306; `DespawnOnDeath` at line 307 | The front dummy groans, puffs smoke and is gone half a second after it dies |
| [`thicket`](thicket.md#the-thicket-example) | `DespawnOnDeath` at `examples/thicket/src/lib.rs` line 412 | `arrive` looks that the scarecrow has it; the beetle, the mossling and the pods get theirs in their kinds' `setup` |

### What it costs

Console status: **run on a real PlayStation 2** (the 19 checks of `reactions`). In a
console program `SoundOnDeathPlugin` and `DespawnOnDeathPlugin` weigh 12 KiB each, and
`BurstOnDeathPlugin` 53 in a game that had no particles
([What it costs](../rules.md#what-it-costs)). `DespawnOnDeath` looks at each of its
components once a frame (is it dying); the others read an empty list.

## Bursting at a death: a barrel

"When it dies" needs to know what dying is, so this one is the library's, although the
blast it sets off is the engine's: [`BlastOnDeath`](../rules-reference.md#blastondeath) on
something with `Health`, and `BlastOnDeathPlugin` in the game. It bursts when its health
reaches zero.

### The smallest working code

The example's three barrels are boxes of its level file. Their health and their blast
are custom properties, as Blender writes them:

From `examples/blast/make-assets.py`:

```python
BARREL = {"Health": 10, "BlastOnDeath": 2.5, "BlastDamage": 30, "BlastKind": 1, "BlastKnock": 4, "BlastMask": 6}
```

The game says which properties become components:

From `examples/blast/src/lib.rs`:

```rust
        // What an object of the level is, is said in Blender: these two custom properties
    // become the rules' components of the same names.
    rules::health::properties(&mut app);
    rules::blast::properties(&mut app);
```

and adds the one thing the file does not say, a shape to be hit by. It does so for
whatever came with a `BlastOnDeath`:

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

In code the same barrel is `BlastOnDeath::new(Blast::new(2.5, damage))` in the bundle
of an entity with `Health` and a `Collider`. The [property](#the-blastondeath-property) and
[the blast's numbers beside it](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties) have their own sections.

### One frame later, on purpose

**It bursts in the frame after it died**, and that is on purpose. The frame a thing
dies in, `Health` is the last to act: only then is it known who is dead. The barrel
answers in the next frame. So a row of barrels goes up one after the other:

```text
barrels: 3 of them, each burst on frames [[242], [243], [244]]; died [241, 242, 243]; the bystander took [(244, 11.999999, 1)]
```

Why not all in one frame? Three reasons. The order would be the chance order of
memory, not the order along the row. One shot into a store of a hundred barrels would
do a hundred blasts' work in a single frame, on a machine where a frame is 16
thousandths of a second; a frame apart, the cost is spread and bounded. And it looks
like a chain: at 60 frames a second ten barrels take a sixth of a second, which the
eye reads as a ripple.

### The rule is one loop

From `crates/rules/src/blast.rs`:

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

The engine's part of it is the system parameter [`Blasts`](../reference.md#blasts):
`set_off(&blast, centre, source, level)` applies a blast at once from any system, without
spawning anything. A blast for any other moment of your game (a fuse, a switch, the end of
a spell) is the same loop over another message
([Set off from a system](../blast.md#set-off-from-a-system)). Change the third argument to
`died.by` in a copy of it, and the one who killed the barrel is named as the source of
what it does, and is spared by it.

### Things to know

- **It hurts every side.** With no owner, the barrel itself is the attacker: the one
  who shot it is hurt too if they stand near, and `Died::by` of what it kills names
  the barrel. `.owned_by(..)` on the blast changes that.
- **It does not hurt itself**, and a dead barrel beside it is met and not hurt, so a
  chain does not run backwards.
- **`DespawnOnDeath::after(0.0)` is safe beside it**: the burst comes first in that frame
  (`RuleSet::React`), the despawn after (`RuleSet::CleanUp`).
- **A barrel brought back bursts again**: each death is answered, so heal it
  (`health.revive(..)`) and the next death is a new one.
- The blast's middle is the entity's place; `.with_offset(..)` moves it.

![Three balls of yellow lines overlap over a row of three barrels, which are dark now, and touch the pale dummy at their right](../images/blast/barrels.png)
*Frame 246: all three barrels are dead and have burst, one after the other.*

### Try changing

The barrels' numbers are in `examples/blast/make-assets.py`; after a change run
`python3 examples/blast/make-assets.py`, then `./x pc blast --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| `"BlastOnDeath": 2.5` → `1.0` | Only the barrel that was shot bursts: the next one is out of its reach | 22 passed, 4 failed: "three barrels came from the level file with the health and the ...", "a shot killed the first; each burst the frame after it died, ...", "the last took 12 from the bystander 1.5 metres from its side; ...", "altogether 12 blasts: the bomb, its patch five times, one blade, two rockets, three barrels" |
| `"BlastDamage": 30` → `5` | The first burst reaches the second barrel and leaves it alive: no chain | 22 passed, 4 failed: "three barrels came from the level file with the health and the ...", "a shot killed the first; each burst the frame after it died, ...", "the last took 12 from the bystander 1.5 metres from its side; ...", "altogether 12 blasts: the bomb, its patch five times, one blade, two rockets, three barrels" |
| `"BlastFalloff": "none"` added | The chain runs the same; the bystander takes the whole 30 instead of 12 | 25 passed, 1 failed: "the last took 12 from the bystander 1.5 metres from its side; ..." |
| `"Health": 10` → `100` | The shot hurts the first barrel and does not kill it; none bursts | 22 passed, 4 failed: "three barrels came from the level file with the health and the ...", "a shot killed the first; each burst the frame after it died, ...", "the last took 12 from the bystander 1.5 metres from its side; ...", "altogether 12 blasts: the bomb, its patch five times, one blade, two rockets, three barrels" |

### Common mistakes

- **A barrel does not set the next one off**: the next is out of reach, or takes less
  than its health at that distance, or the blast's mask does not see barrels. Put them
  nearer, make the radius or the inner radius larger, or add the barrels' layer to the
  mask.
- **The `BlastOnDeath` property does nothing**: the game did not register it with
  `rules::blast::properties(&mut app)`, or did not add `BlastOnDeathPlugin`.
- **The barrel cannot be hit**: it has no `Collider`.

### Used in

Every example in which `BlastOnDeath` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `BlastOnDeath` at `examples/blast/src/lib.rs` line 377 | Three barrels that go up one frame apart |
| [`thicket`](thicket.md#the-thicket-example) | `BlastOnDeath` at `examples/thicket/src/lib.rs` line 417 | `arrive` looks what the deathcap's fields became; every spore pod has one from its kind |

### What it costs

Console status: **run on a real PlayStation 2** (`blast`). `BlastOnDeathPlugin` adds 45 KiB
to a console program that had no blast ([What it costs](../rules.md#what-it-costs)); the
blast itself takes a fifth to under a half of a millisecond
([Blasts: what it costs](../blast.md#what-it-costs)).

## The `KnockOnHit`, `KnockDrag`, `HitKind` and `MinDamage` properties

### What it does

Hits push the object back by the knock their damage carries, and it slides to rest
([A push](#a-push-knockonhit)). The three beside it say how soon the push dies away and
which hits count.

### Where to put it in Blender

On the object that is hit. All four are numbers; `KnockOnHit` may also be a tick box
(on is 1).

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `KnockOnHit` | number: what each hit's knock is multiplied by | not there: not pushed | 1 as the attack says, 0.3 for something heavy |
| `KnockDrag` | number: the share of its speed lost a second | 8 | How soon the push dies away |
| `HitKind` | whole number, 0 to 255 | not there: every kind | Only hits of that kind of damage push |
| `MinDamage` | number | 0 | Only hits of at least that much damage push |

### What it becomes in the game

`KnockOnHit = 1.0` with `KnockDrag = 8`, `HitKind = 1` and `MinDamage = 5` becomes
`KnockOnHit::new(1.0).with_drag(8.0).when(HitWhen::ANY.of_kind(1).at_least(5.0))`
([`KnockOnHit`](../rules-reference.md#knockonhit)). It moves the object's `Transform`
itself; `carried` is not set from a property.

### Example

The scarecrow of `examples/thicket` has it among its other rules:

From `examples/thicket/make-assets.py`:

```python
    extras={"Kind": "Scarecrow", "Health": 2.0, "Team": 1, "DespawnOnDeath": 0.5, "KnockOnHit": 1.0, "Resistance": 0.0, "ResistanceKind": 1},
```

### The same from code

From `examples/reactions/src/lib.rs`, lines 335-344:

```rust
    commands.spawn((
        Dummy("pushed"),
        Health::new(100.0),
        Collider::sphere(0.5).with_layers(DUMMY, 0),
        Mesh3d::new(big, Color(90, 170, 110)),
        Transform::from_translation(PUSHED),
        KnockOnHit::new(1.0),
        SoundOnHit::new(thud),
        BurstOnHit::new(sparks, SPARKS),
    ));
```

### What the converter and the loader do

[The common path](../hits/reactions.md#reactions-from-blender), registered with
`rules::knock::properties(&mut app)`. `KnockOnHit::from_property` in
`crates/rules/src/knock.rs` decides.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the crate, which the ram pushes with a knock of 1.5, damage 1 and kind 1. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"KnockOnHit": "hard"`, or `KnockOnHit` taken out and `"HitKind": 1` left | No component: the crate stays where it is. For the text The build warns `LVL_Playground: object 'Crate': 'KnockOnHit' should be a number, and is the text 'hard'`. | 21 passed, 2 failed: "the knock of 1.5 pushed the crate away, a fifth of a metre a blow", and its coming back to its place, which it never left |
| `"KnockOnHit": 0` | A component that never pushes | The same two |
| `"KnockOnHit": -1` | The crate is pulled towards the ram. The build warns `'KnockOnHit' is -1, outside 0 to 100`. | 22 passed, 1 failed: "the knock of 1.5 pushed the crate away, a fifth of a metre a blow" |
| `"KnockDrag": "much"` added | 8, the usual. The build warns `'KnockDrag' should be a number, and is the text 'much'`. | All 23 pass |
| `"KnockDrag": 0` added | The push never slows: the crate slides away for good after the first blow | 21 passed, 2 failed: the push, and the crate's death and coming back |
| `"HitKind": 1` added | Only [kind](sides-and-kinds.md#kinds-of-damage-and-resistance) 1 pushes, which is the ram's | All 23 pass |
| `"HitKind": 2` added | The ram's blows are of another kind and do not push | The same two as in the first row |
| `"MinDamage": 5` added | The ram's 1 of damage is too light | The same two |

### Common mistakes

- **Nothing moves**: the attack carries no knock. On a hit area from Blender that is
  the `Knock` property beside `Hitbox` ([Hits](../hits.md)).
- **It goes through walls**: see [Walls](#walls-let-the-character-carry-it); that needs
  code.

### Used in

Every example in which `"KnockOnHit"`, `"KnockDrag"`, `"HitKind"` or `"MinDamage"` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"KnockOnHit"` at `examples/playground/make-assets.py` line 175 | On the guard and the crate: 1, the whole push |
| [`thicket`](thicket.md#the-thicket-example) | `"KnockOnHit"` at `examples/thicket/make-assets.py` line 215 | Typed on the scarecrow: 1, the whole push |

### Limits and messages

- Console status: the component has run on a real PlayStation 2, the property not yet.
- `carried`, `of` and `as_attacker` are not set from properties. It prints nothing.

## The `SoundOnDeath`, `DeathSoundVolume`, `BurstOnDeath` and `DeathBurstCount` properties

### What it does

`SoundOnDeath` names a sound file, played when the object's health reaches zero.
`BurstOnDeath` names **another object of the same scene**, the one with the particle
emitter, which then bursts where this object stands. The two beside them say how loud and
how many.

### Where to put it in Blender

On the object with [`Health`](health.md#the-health-and-invulnerable-properties). The two
main properties are text (String), the two others numbers.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `SoundOnDeath` | text: a sound file of the game's assets, `sounds/crash` | not there: no sound | Played when the object's health reaches zero |
| `DeathSoundVolume` | number, 0 to 255 | 255 | How loud `SoundOnDeath` plays |
| `BurstOnDeath` | text: the name of the object with the emitter | not there: no burst | A burst when the object's health reaches zero, where it stands |
| `DeathBurstCount` | whole number, 0 or more | 8 | Particles of that burst |

### What it becomes in the game

`SoundOnDeath = sounds/crash` with `DeathSoundVolume = 128` becomes
`SoundOnDeath::new(Cue::new(crash).with_volume(128))`; `BurstOnDeath = Smoke` with
`DeathBurstCount = 12` becomes `BurstOnDeath::new(smoke, 12)`, where `smoke` is the entity
of the object called `Smoke`.

### Example

The guard of [`examples/playground`](../blender/playground.md):

From `examples/playground/make-assets.py`, lines 173-182:

```python
guard = level.box("Guard", (-0.3, -0.65, -0.2), (0.3, 0.35, 0.2), (190, 80, 70), at=(-7, 0.65, -3), extras={
    "Collider": 0.35, "Layers": TARGET, "Mask": 0,
    "Health": 10, "KnockOnHit": 1.0,
    "SoundOnHit": "sounds/thud", "HitSoundVolume": 160,
    "BurstOnHit": "Sparks", "HitBurstCount": 6,
    "FlashOnHit": [1.0, 1.0, 1.0], "FlashSeconds": 0.15,
    "SoundOnDeath": "sounds/groan", "DeathSoundVolume": 200,
    "BurstOnDeath": "Smoke", "DeathBurstCount": 12,
    "ComeBack": 1.0, "ComeBackAt": "GuardPost",
})
```

### The same from code

From `examples/reactions/src/lib.rs`:

```rust
                SoundOnDeath::new(groan),
                BurstOnDeath::new(smoke, SMOKE).with_offset(Vec3::Y * 0.2),
```

### What the converter and the loader do

The same path as the engine's [reactions from Blender](../hits/reactions.md#reactions-from-blender),
registered with `rules::death::sound_properties(&mut app)` and
`rules::death::burst_properties(&mut app)` (or both, and `DespawnOnDeath`, with
`rules::death::properties`). `SoundOnDeath::from_scene` in `crates/rules/src/death.rs`
finds the file with the engine's [`Cue::named`](../reference.md#cue), which loads it the
first time it is named and shares it after that; `BurstOnDeath::from_scene` looks the
object up.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the guard, who groans and leaves smoke. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"SoundOnDeath": "sounds/grown"`, a file that is not there | The game prints `no sound could be loaded from 'sounds/grown.wav'` once, and the guard dies in silence | 22 passed, 1 failed: "it groaned and smoked at each death" |
| `"DeathSoundVolume": 400` | 255. The build warns `LVL_Playground: object 'Guard': 'DeathSoundVolume' is 400, outside 0 to 255`. | All 23 pass |
| `"BurstOnDeath": "Smoek"`, a name no object has | No smoke. The build warns, and the game prints `BurstOnDeath: there is no object called 'Smoek'` | 22 passed, 1 failed: "it groaned and smoked at each death" |
| `"DeathBurstCount": -3` | 0 particles. The build warns `'DeathBurstCount' is -3, outside 0 to 1000`. | All 23 pass (the check counts the bursts, not their particles) |
| `Health` taken out | The components are there and nothing ever sets them off: the guard is cut for ever | 20 passed, 3 failed: its death, the groan, its coming back |

### Common mistakes

- **Nothing happens at a death**: the game must call the function that registers the
  property **and** add the plugin that acts on the component.

### Used in

Every example in which `"SoundOnDeath"`, `"DeathSoundVolume"`, `"BurstOnDeath"` or
`"DeathBurstCount"` is found (looked for by `tools/doc-page.py index` in every example's
code, asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"SoundOnDeath"` at `examples/playground/make-assets.py` line 179; `"DeathSoundVolume"` at line 179; `"BurstOnDeath"` at line 180; `"DeathBurstCount"` at line 180 | The guard groans and leaves smoke |

### Limits and messages

- Console status: the component has run on a real PlayStation 2, the property not yet.
- The offset of the burst and `of` are not set from properties.
- Messages: `no sound could be loaded from '<file>'`; `BurstOnDeath: there is no object
  called '<name>'`.

## The `DespawnOnDeath` property

### What it does

The object is removed some seconds after its health reaches zero, with everything
under it.

### Where to put it in Blender

On an object that has health (the `Health` property, [Hits](../hits.md)). A number.

### Value and default

| | |
|---|---|
| Value | A number: the seconds between dying and going. 0: in the frame its death is answered |
| Default | Not there: the object stays when it dies |

### What it becomes in the game

`DespawnOnDeath = 0.5` becomes
[`DespawnOnDeath::after(0.5)`](../rules-reference.md#despawnondeath) on the object's entity.

### Example

The scarecrow of `examples/thicket` has it among its other rules:

From `examples/thicket/make-assets.py`:

```python
    extras={"Kind": "Scarecrow", "Health": 2.0, "Team": 1, "DespawnOnDeath": 0.5, "KnockOnHit": 1.0, "Resistance": 0.0, "ResistanceKind": 1},
```

### The same from code

From `examples/reactions/src/lib.rs`, lines 304-308:

```rust
            (
                SoundOnDeath::new(groan),
                BurstOnDeath::new(smoke, SMOKE).with_offset(Vec3::Y * 0.2),
                DespawnOnDeath::after(STAY),
            ),
```

### What the converter and the loader do

[The common path](../hits/reactions.md#reactions-from-blender), registered with
`rules::death::despawn_properties(&mut app)`. `DespawnOnDeath::from_property` in
`crates/rules/src/death.rs` takes the number.

### Try changing

The first row was run on `reactions` (in code: `const STAY`); the others follow from
`DespawnOnDeath::from_property` and `despawn_on_death`.

| Change in Blender | What happens |
|---|---|
| `0` | Gone in the frame the death is answered, after its sound and its burst (in `reactions` with `STAY` 0 the smoke rose, and the dummy was gone a frame after the blow) |
| A negative number | The same as 0 |
| Text | No component: it stays when it dies |
| A tick box | Ticked is 1 second, not ticked is 0 seconds: a tick box arrives as 1 or 0 |
| On an object without `Health` | The component is there and never acts: nothing sends its `Died` |

### Common mistakes

- **The game did not register it**: nothing happens.
- **The object's sound or smoke emitter is under it**: it goes with it. See
  [Common mistakes](../hits/reactions.md#common-mistakes-2) of the reactions to a death.

### Used in

Every example in which `"DespawnOnDeath"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`thicket`](thicket.md#the-thicket-example) | `"DespawnOnDeath"` at `examples/thicket/make-assets.py` line 215 | Typed on the scarecrow: gone half a second after it dies |

### Limits and messages

- Console status: the component has run on a real PlayStation 2, the property not yet.
- `of` is not set from a property. It prints nothing.

## The `BlastOnDeath` property

### What it does

The object bursts when its health reaches zero: a [blast](../blast.md) at its place, whose
radius is the property's number ([a barrel](#bursting-at-a-death-a-barrel)).

### Where to put it in Blender

On the object with [`Health`](health.md#the-health-and-invulnerable-properties): Object
tab → Custom Properties → New, type Float. The blast's other numbers are the engine's
properties beside it, [`BlastDamage` and the rest](../blast/born-of-a-hit.md#the-blast-blastonhit-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties).

### Value and default

| | |
|---|---|
| Value | A number, metres: how far the blast reaches |
| Default | Not there: it dies quietly |

### What it becomes in the game

The barrels' properties become
`BlastOnDeath::new(Blast::new(2.5, Damage::new(30.0).of_kind(1).with_knock(4.0)).with_filter(HitFilter::mask(6)))`.
The blast's owner is not set from Blender: it would name an entity. From a property a
barrel's blast hurts every side.

### Example

From `examples/blast/make-assets.py`:

```python
BARREL = {"Health": 10, "BlastOnDeath": 2.5, "BlastDamage": 30, "BlastKind": 1, "BlastKnock": 4, "BlastMask": 6}
```

### The same from code

From `examples/thicket/src/kinds/sporepod.rs`:

```rust
            BlastOnDeath::new(
                Blast::new(fields.number("BurstRadius"), burst).with_falloff(Falloff::None),
            ),
```

### What the converter and the loader do

The same path as [`Health`](health.md#what-the-converter-and-the-loader-do), registered
with `rules::blast::properties(&mut app)`. `BlastOnDeath::from_property` in
`crates/rules/src/blast.rs` hands the number and the properties beside it to the engine's
`Blast::from_properties`, as a property of your own that holds a blast can:

From `crates/rules/src/blast.rs`:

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

### Try changing

Each row changes the barrels' line in `examples/blast/make-assets.py` (then run the
script and the example's checks), or follows from the function named.

| Change | What happens |
|---|---|
| `"BlastOnDeath": 2.5` → `1.0` | Only the barrel that was shot bursts: the next one is out of its reach. 4 checks fail |
| In `examples/blast/src/lib.rs`: `rules::blast::properties(&mut app);` taken out | The name means nothing to the game. The example's `dress` finds its barrels by the component, so they get no colliders either: the shot goes through them. 4 checks fail |
| `BlastOnDeath` as text (`"big"`) | No blast: `value.number()?` gives up, without a message |

### Common mistakes

- **Nothing bursts**: the property is not registered, `BlastOnDeathPlugin` is missing, the
  barrel has no `Health` (registered too), or no `Collider` to be hit by.
- **The damage is 1**: `BlastDamage` is missing or misspelt. This property's number is
  the radius, not the damage.

### Used in

Every example in which `"BlastOnDeath"` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `"BlastOnDeath"` at `examples/blast/make-assets.py` line 16 | The three barrels, a radius of 2.5 metres each, with the damage, kind, push and layers beside it |

### Limits and messages

Console status: run on a real PlayStation 2 (`blast`). Nothing is printed for a wrong
value.

## Related chapters

- [Health, healing and coming back](health.md): where deaths come from.
- [Reactions](../hits/reactions.md): the engine's answers to a hit, an animation event
  and a trigger, and `DespawnWhenFinished`.
- [Blasts](../blast.md): the blast itself.
- [Rules are yours](../rules.md): the library, and rules of your own.
