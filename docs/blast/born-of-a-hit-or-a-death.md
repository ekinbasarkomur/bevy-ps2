# Blasts born of a hit or of a death

A burning sword hurts what stands near the one it cut. A rocket does little by itself
and a lot where it lands. A barrel of powder goes up when it is shot. In each the blast
is not spawned by a system of yours: a component says what sets it off.

| Component | Beside | Sets its blast off |
|---|---|---|
| [`BlastOnHit`](../reference.md#blastonhit) | a [`Hitbox`](../hits/hit-areas.md#a-hit-area-on-a-blade) | at the point of each hit, in the same frame |
| `BlastOnHit` | a [`Projectile`](../hits/projectiles.md#projectiles) | where the projectile ends |
| [`BlastOnDeath`](../reference.md#blastondeath) | a [`Health`](../hits.md#health-and-damage) | where the thing stands, the frame after it died |

What the blast does (its radius, how the damage falls off, whom it spares) is the same
[`Blast`](../blast.md#a-blast-damage-round-a-point) as everywhere; read that part first.
Everything quoted here is from [the `blast` example](example.md#the-blast-example).

![The yard from above two frames after the swing: a ball of yellow lines round the left blade and its dummies, none round the plain blade to its right](../images/blast/blade.png)
*`blast` just after the two swings. The left blade has a `BlastOnHit`: what is round the
dummy it touched is hurt too. The right blade is plain.*

**On this page:** [a burning blade](#born-of-a-hit-a-burning-blade) ·
[a rocket](#born-of-a-hit-a-rocket) · [a barrel](#born-of-a-death-a-barrel) ·
[recipes](#recipes) · [the Blender properties](#the-blast-blastonhit-blastondeath-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties)

Console status: built for the console, not run on one yet
([console-todo/blast.md](../../console-todo/blast.md)).

## Born of a hit: a burning blade

[`BlastOnHit`](../reference.md#blastonhit) goes beside whatever makes the contact. Each
hit of that entity sets a blast off at the hit's point, in the same frame.

### The smallest working code

The example has two blades that are the same but for one line:

From `examples/blast/src/lib.rs`:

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

and their numbers:

From `examples/blast/src/lib.rs`:

```rust
const CUT: Damage = Damage::new(10.0);
const FLAME: Blast = Blast::new(2.5, Damage::new(12.0).of_kind(Damage::FIRE)).with_filter(BOTH);
```

The three layers, in that code:

1. **The attack**: `CUT`, 10 of physical damage, on for 0.15 seconds
   (`HitboxWindow::time`).
2. **Contact**: the `Hitbox`, a capsule along the blade. It says who was touched and
   where.
3. **What is born**: `FLAME`, 12 of fire reaching 2.5 metres from the point of
   contact.

What the run prints:

```text
the burning blade touched at Vec3(0.05000007, 1.0, -0.18660256): the one it touched took [(93, 10.0, 0), (93, 12.0, 1)], near [(93, 7.4368987, 1)], proof [(93, 3.896438, 1)], far []; the plain blade: [(93, 10.0, 0)], [], []
```

- The dummy the blade touched took two hits in one frame: 10 of kind 0 (the blade) and
  12 of kind 1 (the fire, whole: the point of contact is in it, at distance 0).
- The dummy near it, which the blade never touched, took 7.4 of fire: its near side
  is 0.95 metres from the point of contact, and 0.95 of 2.5 metres takes 38 per cent
  off 12.
- The one on the other side stands as near and takes half, 3.9: it has a
  `Resistance` to fire ([Kinds of damage](kinds-of-damage.md)).
- The far one is out of reach.
- The plain blade: 10 on the one it touched. Nothing else.

### Things to know

- **Who attacks.** The blast attacks for the hit's attacker (here the arm, the hit
  area's `owner`), so the attacker and its `Team` are not burnt by their own sword.
  Give the blast its own `.owned_by(..)` to say otherwise.
- **The one that was touched takes both.** To leave it out of the blast (the fire is
  for the bystanders only): `BlastOnHit::new(FLAME).sparing_the_one_hit()`.
- **Once a swing for each target, once a blast for each contact.** A swing that
  touches two enemies sets two blasts off, one at each contact, and an enemy near both
  takes both.
- **The blast is applied once.** Its `every` and `life` are not looked at here. For a
  blade that leaves fire on the ground, read `Blasted` and spawn a `Blast::burning`
  there, as the bomb's patch does.
- **A time without harm cuts the second hit off.** A target with
  `Health::invulnerable_for(..)` takes the blade's hit, is safe from that moment, and
  the fire of the same frame does not count ([Common mistakes](#common-mistakes)).

### Try changing

Each row is one change to `examples/blast/src/lib.rs`, run with
`./x pc blast --release --test`. Unchanged, the burning blade's dummies took 10 + 12,
7.44, 3.90 and nothing.

| Change | What you see | What the checks report |
|---|---|---|
| `const FLAME`: `Blast::new(2.5, ..)` → `4.0` | The fire reaches the far dummy, and one of the plain blade's too: near 9.15, the resistant one 4.69, far 2.96, the plain blade's neighbour 1.97 | 23 blast hits; 4 checks fail |
| → `1.0` | The fire barely leaves the blade: near 0.59, the resistant one 0.74 (it stands a hair nearer the contact); the touched one still 10 + 12 | 2 checks fail |
| `BlastOnHit::new(FLAME)` → `BlastOnHit::new(FLAME).sparing_the_one_hit()` | The touched dummy takes the blade only: `[(93, 10.0, 0)]`; the others as before | 20 blast hits; 2 checks fail |

### Common mistakes

- **The fire does nothing to the one the blade touched**: the target has
  `Health::invulnerable_for(..)`. The blade's hit made it safe, and the fire of the
  same frame did not count. Let the fire carry all the damage and the blade 0, or drop
  the safe time.
- **A sword bursts at every enemy it passes**: that is the rule, one blast for each
  contact. For one blast a swing, spawn the `Blast` yourself at the first `HitLanded`.
- **The burn does not go on**: a `BlastOnHit` applies its blast once, whatever its
  `every` and `life` say.

### Used in

Every example in which `BlastOnHit` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](example.md#the-blast-example) | `BlastOnHit` at `examples/blast/src/lib.rs` line 303 | The burning blade: each hit sets off a small blast of fire |

## Born of a hit: a rocket

### The smallest working code

The same component beside a [`Projectile`](../reference.md#projectile):

From `examples/blast/src/lib.rs`:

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

```text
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

### Try changing

| Change in `examples/blast/src/lib.rs` | What you see | What the checks report |
|---|---|---|
| `const BURST`: add `.blocked_by_walls()` | Nothing changes: the second rocket's blast is in front of the wall it hit, a ball's radius off it, and the dummy beside it is on the same side: still 21.35 | All 26 checks still pass |
| `BlastOnHit::new(BURST)` → `BlastOnHit::new(BURST).only_on_contact()` | Nothing changes here: both rockets end by meeting something, none by running out of time | All 26 checks still pass |

### Common mistakes

- **The one who fired is hurt by a rocket that met a wall**: the blast has no owner of
  its own. Put `.owned_by(player)` on the blast inside the `BlastOnHit`.
- **The wall it hit shelters everything**: the projectile has a radius of 0, so the
  blast's middle is on the wall. Give it a radius.

### Used in

Every example in which `BlastOnHit` or `Projectile` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](example.md#the-blast-example) | `BlastOnHit` at `examples/blast/src/lib.rs` line 303; `Projectile` at line 406 | The rocket that bursts on a dummy, and the one at a wall |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `Projectile` at `examples/projectiles/src/lib.rs` line 265 | Balls without a blast |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `Projectile` at `examples/reactions/src/lib.rs` line 526 | Balls without a blast |

## Born of a death: a barrel

[`BlastOnDeath`](../reference.md#blastondeath) on something with `Health`: it bursts when
its health reaches zero.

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
    // What an object of the level is, is said in Blender: these two custom
    // properties become the engine's components of the same names.
    .property::<Health>("Health")
    .property::<BlastOnDeath>("BlastOnDeath")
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
of an entity with `Health` and a `Collider`. The [property section](#the-blast-blastonhit-blastondeath-blastdamage-blastkind-blastknock-blastinner-blastedge-blastfalloff-blastmask-blastwalls-blastevery-blastlife-and-blastsparehit-properties)
has every number that can be set.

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

### Things to know

- **It hurts every side.** With no owner, the barrel itself is the attacker: the one
  who shot it is hurt too if they stand near, and `Died::by` of what it kills names
  the barrel. `.owned_by(..)` on the blast changes that.
- **It does not hurt itself**, and a dead barrel beside it is met and not hurt, so a
  chain does not run backwards.
- **`DespawnOnDeath::after(0.0)` is safe beside it**: the burst comes first in that
  frame, the despawn after.
- **A barrel brought back bursts again**: each death is answered, so heal it
  (`health.heal(..)`) and the next death is a new one.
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
  `app.property::<BlastOnDeath>("BlastOnDeath")`.
- **The barrel cannot be hit**: it has no `Collider`.

### Used in

Every example in which `BlastOnDeath` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](example.md#the-blast-example) | `BlastOnDeath` at `examples/blast/src/lib.rs` line 215 | Three barrels that go up one frame apart |

### What it costs

[What it costs](../blast.md#what-it-costs) has the sizes of all three together. A game
with a `BlastOnHit` or a `BlastOnDeath` and no hit or death in a frame reads two empty
lists.

## Recipes

**A bomb on a fuse.** A [`Delay`](../reference.md#delay) or a counter of your own; when
it is over, put the blast on the bomb's entity:

In outline (not from an example):

```rust
commands.entity(bomb).insert(Blast::new(6.0, Damage::new(60.0).with_knock(6.0)).owned_by(thrower));
```

**A grenade that bounces and goes off.** A projectile that bounces, with a time to
live and a blast for its end:

In outline (not from an example):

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

**A burning sword.** [The burning blade](#born-of-a-hit-a-burning-blade): the plain blade
and one more component. To light the sword and put it out, insert and remove the
`BlastOnHit`.

**A rocket.** [Above](#born-of-a-hit-a-rocket): a `Projectile` with a `BlastOnHit` whose blast is `.owned_by` the
one who fired.

**A barrel that goes up.** `Health`, a `Collider`, `BlastOnDeath`, and a
`DespawnOnDeath::after(0.0)` if it should be gone.

**A mine.** A trigger the game watches, and a blast when something steps in:

In outline (not from an example):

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

**A patch that burns.** [The burning patch](../blast.md#a-blast-that-goes-on-a-burning-patch)
of the example. For one that never goes out, give `f32::INFINITY` as the life and
despawn the entity when the fire should end.

**A healing spring.** A blast of negative damage does not heal: `Health` never goes up
from a hit. Read `BlastHit` and call `health.heal(..)` for its targets yourself.

**An attack whose blast comes at a moment of the animation, not at contact** (a
ground slam): no hit area at all. Read the animation event and spawn the blast at the
weapon's place:

In outline (not from an example):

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

## The `Blast`, `BlastOnHit`, `BlastOnDeath`, `BlastDamage`, `BlastKind`, `BlastKnock`, `BlastInner`, `BlastEdge`, `BlastFalloff`, `BlastMask`, `BlastWalls`, `BlastEvery`, `BlastLife` and `BlastSpareHit` properties

### What it does

Three main properties make the three components of this chapter; the others beside them
set the blast's numbers. `Blast`: a blast at the object, there from the start.
`BlastOnHit`: one at every hit of the object's hit area. `BlastOnDeath`: one when the
object's health runs out.

### Where to put it in Blender

Object tab → Custom Properties → New, all on the same object
([Adding a custom property in Blender](../blender-properties.md#adding-a-custom-property-in-blender)):

- `BlastOnDeath` on an object with [`Health`](../hits.md#the-health-and-invulnerable-properties):
  a barrel;
- `BlastOnHit` on the empty with the [`Hitbox`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties)
  property under a blade: a burning blade;
- `Blast` on an empty: a fire on the ground.

The game registers the main ones it uses, or nothing is made:
`app.property::<BlastOnDeath>("BlastOnDeath")`, and the same for `BlastOnHit` and
`Blast`.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Blast` | a number, metres | not there: no blast | The radius of a blast at the object from the moment it is spawned. Give it `BlastEvery`: without, it goes off once as the level starts. The object stays when the blast is over |
| `BlastOnHit` | a number, metres | not there | The radius of the blast each hit of the object's `Hitbox` sets off |
| `BlastOnDeath` | a number, metres | not there | The radius of the blast its death sets off |
| `BlastDamage` | a number | 1 | The damage at the middle |
| `BlastKind` | a whole number, 0 to 255 | 0, physical | The [kind of damage](kinds-of-damage.md); 1 is fire |
| `BlastKnock` | a number, metres a second | 0 | The push at the middle |
| `BlastInner` | a number, metres | 0 | Within this the damage is whole |
| `BlastEdge` | a number, 0 to 1 | 0 | The share of the damage left at the radius |
| `BlastFalloff` | text: `none`, `linear` or `smooth` | `linear` | [How the damage falls off](../blast.md#how-the-damage-falls-off) |
| `BlastMask` | a whole number, the layers added up | every layer | Which collider layers it hits |
| `BlastWalls` | a switch | off | On: the level's [walls shelter](../blast.md#walls-that-shelter) |
| `BlastEvery` | a number, seconds; beside `Blast` only | once | The time between applications |
| `BlastLife` | a number, seconds; beside `BlastEvery` | without end | How long it goes on |
| `BlastSpareHit` | a switch; beside `BlastOnHit` only | off | On: the one the blade hit is left out of the blast |

### What it becomes in the game

The barrels' properties become
`BlastOnDeath::new(Blast::new(2.5, Damage::new(30.0).of_kind(1).with_knock(4.0)).with_filter(HitFilter::mask(6)))`.
The blast's owner is not set from Blender: it would name an entity. From a property a
barrel's blast hurts every side.

### The same from code

The burning blade's, with the numbers in a constant:

From `examples/blast/src/lib.rs`:

```rust
            commands.entity(area).insert(BlastOnHit::new(FLAME));
```

### What the converter and the loader do

1. **Export**: Blender writes the properties into the object's `extras`.
2. **Build**: `tools/gltf2scene.py` (`properties_of`) writes each into the scene file
   as a number or as text.
3. **Spawn**: the entity gets its `Properties`, and the rule the game registered runs
   (`on_properties` in `crates/bevy_ps2/src/properties.rs`): it calls the component's
   `from_property` in `crates/bevy_ps2/src/blast.rs`, and all three read the numbers
   beside them with the same function, `from_properties`.

### Try changing

Each row changes the barrels' line in `examples/blast/make-assets.py` (then run the
script and the example's checks), or follows from the function named.

| Change | What happens |
|---|---|
| `"BlastMask": 6` → `2` | The bursts see the dummies' layer and not the barrels': the barrel that was shot bursts alone. 4 checks fail |
| In `examples/blast/src/lib.rs`: `.property::<BlastOnDeath>("BlastOnDeath")` taken out | The name means nothing to the game. The example's `dress` finds its barrels by the component, so they get no colliders either: the shot goes through them. 4 checks fail |
| Any main property as text (`BlastOnDeath = "big"`) | No blast: `value.number()?` gives up, without a message |
| `BlastFalloff = round` (no such name) | `linear`: `from_properties` knows `none` and `smooth`, and takes everything else for linear |
| `BlastMask = 0` | It sees no layer and hits nothing |
| `Blast = 1.6` without `BlastEvery` | It goes off once, in the first frame of the level, and is over |
| `BlastLife` without `BlastEvery` | Not read: `Blast::from_property` looks at it only beside `BlastEvery` |

### Common mistakes

- **Nothing bursts**: the property is not registered, or the barrel has no `Health`
  (registered too), or no `Collider` to be hit by.
- **The damage is 1**: `BlastDamage` is missing or misspelt. The main property's
  number is the radius, not the damage.
- **It hurts the ones it should spare**: from Blender a blast has no owner. Use
  `BlastMask`, or set `owner` in code.

### Used in

Every example in which `"Blast"`, `"BlastOnHit"`, `"BlastOnDeath"`, `"BlastDamage"` or
`"BlastWalls"` is found (looked for by `tools/doc-page.py index` in every example's code,
asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](example.md#the-blast-example) | `"BlastOnDeath"` at `examples/blast/make-assets.py` line 16; `"BlastDamage"` at line 39 | The barrels of its yard |

### Limits and messages

Console status: built for the console, not run on one yet. Nothing is printed for a
wrong value.

## Related chapters

- [Blasts](../blast.md): the blast itself: how the damage falls off, walls, messages.
- [Kinds of damage and resistance](kinds-of-damage.md).
- [Hit areas on a blade](../hits/hit-areas.md) and
  [Projectiles and shots](../hits/projectiles.md): the contacts.
- [Reactions](../hits/reactions.md): what the target does when it is hit or dies.
