# Hit areas on a blade

A sword does not hurt by being drawn. It hurts where an invisible shape, the **hit
area**, passes through a target. This page is the part of [Hits](../hits.md) about that
shape: the [`Hitbox`](../reference.md#hitbox) component that follows a blade, a fist or
a foot, and the [`HitboxWindow`](../reference.md#hitboxwindow) that switches it on only
while the attack cuts. Read [Health and damage](../rules/health.md#health-and-damage) first:
it explains what a hit carries and what the target does with it.

![Seen from above: a blue figure with a blade held out to its left, four balls round it (one pink, one red), and to the right a second blade beside a thin white post; the top line reads FRONT 5 TOUGH 90 AFTER 100 POST 90 HITS 5 HURT 4](../images/examples/hitboxes.png)
*`hitboxes` during its second cut. The red line along the fencer's blade is its hit
area, drawn by the debug tools because it is on. The two balls in the arc have been
hit; the ball where the follow-through passes and the one behind are white.*

**Console status.** `hitboxes` passed on a console on 27 December 2026, as on a PC and in a
browser, and `playground`, which sets the Blender properties of this page, on 28 December
([console-todo/hits.md](../../console-todo/hits.md) lists what to measure there).

On this page:

| You want | Use | Part |
|---|---|---|
| A blade, fist or foot that hurts what it passes through | `Hitbox` | [A hit area on a blade](#a-hit-area-on-a-blade) |
| It to hurt only during the cut of the attack | `HitboxWindow` | [On only during the cut](#on-only-during-the-cut) |
| Both set on an object in Blender | custom properties | [The `Hitbox` family](#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties), [the `HitboxWindow` family](#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties) |
| Several attacks with different numbers | a table of the game's | [A game's attack table](#a-games-attack-table) |
| All of it running | | [The `hitboxes` example](#the-hitboxes-example) |

## A hit area on a blade

A `Hitbox` is an invisible shape on an entity, with a
[`Damage`](../rules/health.md#health-and-damage). It follows that entity wherever it goes, so
you put it on the thing that swings: the blade, a child of a hand bone, or the
character itself with the shape out in front. While it is switched on, every
[collider](../collision/colliders-and-triggers.md#colliders-and-layers) it touches is
hit, and the engine sends a [`HitLanded`](../hits.md#reading-the-messages) message for
each. You ask no hit query and keep no list of who was hit.

### The smallest working code

The fencer of `examples/hitboxes` is a figure loaded from a file. Once it is spawned,
one system puts the hit area on its blade:

From `examples/hitboxes/src/lib.rs`:

```rust
    for (fencer, player) in &fencers {
        let Some(blade) = scenes.entity_named(player, "Blade") else {
            continue;
        };
        let (hilt, tip, radius) = EDGE;
        commands.spawn((
            BladeEdge,
            Hitbox::capsule(hilt, tip, radius, SLASH)
                .with_filter(HitFilter::mask(DUMMY))
                .owned_by(fencer),
            HitboxWindow::events("hit_on", "hit_off"),
            Transform::IDENTITY,
            ChildOf(blade),
        ));
    }
```

- `scenes.entity_named(player, "Blade")` finds the entity of the object that is called
  `Blade` in the file ([Bone names](../animation/bones.md#bone-names)).
- `Hitbox::capsule(hilt, tip, radius, SLASH)` is the shape and what it does. A
  **capsule** is a line with a thickness: every point within `radius` of the line from
  `hilt` to `tip`. The two points are in the blade's own space, so the shape turns and
  moves with the blade.
- `.with_filter(HitFilter::mask(DUMMY))` says which layers it sees
  ([`HitFilter`](../aim.md#what-a-question-sees-hitfilter)). Without it the hit area
  sees every collider that is not a trigger.
- `.owned_by(fencer)` names who attacks. The owner is never hit by its own blade, and
  the messages name it as the attacker ([Who can hurt whom](../hits.md#who-can-be-hit)).
- `HitboxWindow::events(...)` switches it on and off
  ([On only during the cut](#on-only-during-the-cut)). A new `Hitbox` is off.
- `Transform::IDENTITY` and `ChildOf(blade)`: the hit area is an entity of its own,
  a child of the blade, at the blade's own place.

The numbers are constants at the top of the file:

From `examples/hitboxes/src/lib.rs`:

```rust
const SLASH: Damage = Damage::new(10.0).with_knock(2.0);
/// The blade's hit area in the blade's own space: along its length, a little thicker
/// than the steel.
const EDGE: (Vec3, Vec3, f32) = (Vec3::new(0.0, 0.0, 0.55), Vec3::new(0.0, 0.0, -0.6), 0.08);
```

### What "on" means

A hit area does nothing until its field `active` is true. While it is:

- every collider its filter sees and its shape touches is hit;
- **each target is hit once**, however many frames the blade stays inside it. The
  hit area keeps the list itself; `hitbox.hit()` gives it, in the order they were hit;
- switching it off and on again starts a new swing, and the same targets can be hit
  again.

The hit's place (`HitLanded::point`) is the point of the target's collider nearest to
the blade, and `normal` points from there towards the blade.

A hit area does not look at walls: a blade cuts what it reaches. Hide a target behind
a wall with the game's own rule if it must be safe there.

### A fast swing does not pass through things

At 60 frames a second a quick cut turns the blade 30 degrees or more between two
frames. A thin target can stand in that gap and never be inside the blade on any frame.
So the hit area is **swept**: when it has moved, the engine also tests the paths its
two ends took and a few shapes between where it was last frame and where it is now.

`hitboxes` shows the difference with its second blade, the flail. The game turns its
arm 50 degrees a frame, and a post 8 centimetres wide stands where the blade never is
on any frame:

From `examples/hitboxes/src/lib.rs`:

```rust
const FLAIL_SWING: [f32; 4] = [-75.0, -25.0, 25.0, 75.0];
```

The blade carries two hit areas that differ in one number:

From `examples/hitboxes/src/lib.rs`:

```rust
    for (edge, sweep) in [(FlailEdge::Swept, 4), (FlailEdge::Unswept, 0)] {
        commands.spawn((
            edge,
            Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * FLAIL_BLADE, 0.05, SLASH)
                .with_filter(HitFilter::mask(DUMMY))
                .with_sweep(sweep),
            HitboxWindow::time(0.0, 0.2),
            Transform::IDENTITY,
            ChildOf(arm),
        ));
    }
```

The one with `with_sweep(4)` (which is also what a `Hitbox` has when you say nothing)
hits the post once. The one with `with_sweep(0)` is tested only where it is, and
misses.

How the sweep works (`swing` and `steps` in `crates/bevy_ps2/src/hitbox.rs`):

- Nothing extra is tested while the hit area moved a quarter of its own radius or
  less since the last frame.
- Otherwise the paths of its two ends are tested as capsules, and so are up to
  `sweep − 1` shapes between the old place and the new: one for each of its own
  radius it moved, 3 at most with the usual `sweep` of 4.
- The in-between shapes run **straight** from the old place to the new. For a blade
  that turns, that is the chord of its arc, not the arc. A blade that turns very far
  in one frame can still miss something near its tip, and a larger `sweep` tests more
  shapes on the same chord: it does not bend the path (the table below has the run).
- A box is swept more coarsely: between two frames it is one ball, as large as fits
  inside the box, along the path of the box's middle.

### Settings and defaults

| Shape | For |
|---|---|
| `Hitbox::capsule(a, b, radius, damage)` | A blade from hilt to tip, a leg from knee to foot |
| `Hitbox::ball(centre, radius, damage)` | A fist |
| `Hitbox::cuboid(centre, half, damage)` | A wide shove, a stomp: a box reaching `half` each way, which turns with the entity |

| Field or method | Default | What it is |
|---|---|---|
| `damage` | | What each hit does. Change it between attacks ([A game's attack table](#a-games-attack-table)) |
| `filter`, `.with_filter(filter)` | `HitFilter::ALL` | Which colliders are hit: every layer, no triggers |
| `active`, `.on()` | off | Whether it hits now. `.on()` makes one that is on from the start (a spike that always hurts) |
| `owner`, `.owned_by(entity)` | none: the hit area's own entity attacks | Who attacks: never hit by it, named as `HitLanded::attacker`, and the one whose [`HitGate`](../hits.md#who-can-be-hit) is asked (with the library: its `Team`) |
| `sweep`, `.with_sweep(n)` | 4 | The most places tested between two frames; 0: only where it is now |
| `.hit()` | empty | Whom this swing has hit, in order |
| `.placed(&global_transform)` | | The shape where it is in the world ([`PlacedHitbox`](../reference.md#placedhitbox)), for drawing it or for a test of your own |

The entity needs a `Transform`. Its scale grows the shape: a capsule's or ball's radius
by the largest of the three scales, a box along each of its sides. A negative radius
counts as 0.

### Try changing

Edits to `examples/hitboxes/src/lib.rs`; the example has 12 checks.

| Change | What you see | What the checks report |
|---|---|---|
| The flail: `.with_sweep(sweep),` → `.with_sweep(8),` | Both flails now look between their two places, so both find the post: it is hit twice, 80 left instead of 90 | 10 passed, 2 failed: "the swept hit area found the post between two frames, once; the other did not", "altogether: 7 hits, 6 of them hurt, 1 death" |
| The fencer: `.owned_by(fencer),` taken out | The same hits, but nobody is named as the attacker | 11 passed, 1 failed: "three hits of 10 took the front dummy's 25 health, and it ..." |
| `SLASH`: `Damage::new(10.0)` → `Damage::new(20.0)` | The front dummy dies at the second swing instead of the third | 8 passed, 4 failed: "three hits of 10 took the front dummy's 25 health, and it ...", "a dummy safe for a second and a half was hurt by ...", "the swept hit area found the post between two frames, once; the other did not", "altogether: 7 hits, 6 of them hurt, 1 death" |
| The fencer's `.with_filter(HitFilter::mask(DUMMY))` → `mask(4)`, a layer nobody is on | The blade goes through everyone | 8 passed, 4 failed: "a dummy in the arc was hit exactly once a swing", "three hits of 10 took the front dummy's 25 health, and it ...", "a dummy safe for a second and a half was hurt by ...", "altogether: 7 hits, 6 of them hurt, 1 death" |

### Common mistakes

- **Nothing is ever hit**: the hit area is off. A new `Hitbox` is off until a
  `HitboxWindow` or the game sets `active`. Or its filter does not see the targets'
  layer, or the targets have no `Collider`.
- **The attacker hits itself**: the hit area has no owner, and the character's own
  collider is on a layer the filter sees. Name it with `.owned_by(character)`.
- **A target is hit only by the first swing**: the hit area was never switched off
  between the swings, so it is still the same swing.
- **A fast blade misses a thin target**: `.with_sweep(0)`, or the blade turns so far
  in a frame that the chord between the two places passes the target by.
- **The hit area is somewhere else than the blade**: its points are in the space of
  the entity it is on. Give it `Transform::IDENTITY` as a child of the blade, and
  switch [the drawing](../hits.md#seeing-the-shapes) on to see where it is.
- **A target spawned this frame is not hit yet**: colliders are tested where the
  overlap pass last put them ([Hit queries](../aim.md#common-mistakes) has the rule).

### Used in

Every example in which `Hitbox`, `PlacedHitbox`, `.with_sweep` or `.owned_by` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `Hitbox` at `examples/blast/src/lib.rs` line 318; `.owned_by` at line 320 | A burning blade and a plain one |
| [`hitboxes`](#the-hitboxes-example) | `Hitbox` at `examples/hitboxes/src/lib.rs` line 210; `PlacedHitbox` at line 346; `.with_sweep` at line 212; `.owned_by` at line 266 | The fencer's blade, and a flail with and without the sweep |
| [`playground`](../blender/playground.md#the-playground-example) | `Hitbox` at `examples/playground/src/lib.rs` line 100 | Registered as a property: a blade and a ram |
| [`reactions`](reactions.md#the-reactions-example) | `Hitbox` at `examples/reactions/src/lib.rs` line 361 | The blade that sets everything off |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `Hitbox` at `examples/thicket/src/kinds/beetle.rs` line 79; `.owned_by` at line 85 | A beetle's bite, a ball before its head; the hoe is a capsule from the hands to the blade |

### What it costs

Console status: **passed on a console**, in `hitboxes` (27 December 2026). No time has been
measured.

- A game without a `Hitbox` has none of this code: the work is put on the engine's
  list when the first one is added.
- A hit area that is off costs a glance. One that is on asks one capsule question
  when it is still, and up to `sweep + 2` (6 unless set) on a frame it moved. Each
  question looks only at the colliders whose boxes it crosses
  ([what a hit query costs](../aim.md#what-it-costs);
  [`HitStats`](../reference.md#hitstats) counts them).
- Nothing is allocated each frame. The list of whom a swing has hit grows only when a
  swing hits more targets than any before it.
- Colliders are balls and boxes in line with the world's axes
  ([Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers)).

## On only during the cut

An attack animation has a wind-up, the cut and a follow-through. Only the cut should
hurt. A `HitboxWindow` on the same entity as the `Hitbox` sets its `active` for you,
in one of two ways: between two moments of the animation, or for a stretch of time.

### By animation events

An [animation event](../animation/mixing-and-events.md#animation-events) is a named
moment in an animation. Mark two in the attack: where the cut begins and where it
ends. In Blender they are custom properties on any object of the character
([The `Event.<animation>.<name>` property](../animation/mixing-and-events.md#the-eventanimationname-property)
has the screenshot). The fencer's file is written by a script, with the same two
properties as Blender would export them:

From `examples/hitboxes/make-assets.py`:

```python
KEYS = [(0.0, -80.0), (0.1, -80.0), (0.3, 40.0), (0.5, 110.0), (0.7, 110.0)]
EVENTS = {"Event.Slash.hit_on": 0.1, "Event.Slash.hit_off": 0.3}
```

`KEYS` is the animation "Slash": the arm is held back for a tenth of a second, cuts
from −80 to +40 degrees until 0.3 seconds, and follows through to +110. The two events
stand at the ends of the cut.

In the game the window names the two events
(`HitboxWindow::events("hit_on", "hit_off")` in
[the code above](#the-smallest-working-code)), and the character's root has an
`AnimationEvents` so that the events are sent at all:

From `examples/hitboxes/src/lib.rs`:

```rust
    let fencer = commands
        .spawn((
            Fencer(scene),
            AnimationEvents::default(),
            Transform::IDENTITY,
        ))
        .id();
    scenes.spawn_under(scene, fencer, &mut commands);
```

To attack, the game only plays the animation:

From `examples/hitboxes/src/lib.rs`:

```rust
    if slash {
        for (fencer, mut player) in &mut fencers {
            if let Some(number) = scenes.animation(fencer.0, "Slash") {
                player.play(number);
                player.repeat = false;
            }
        }
    }
```

- The window listens to the events of the entity it is on **and of every entity above
  it** (up to 16 parents). So a hit area anywhere under the character's root hears the
  root's animation player. `.of_player(entity)` names another one.
- The names are compared whatever the animation: use the same two names in every
  attack animation, and one window serves them all.
- The event that switches it on always starts a new swing, even if the last one was
  never switched off (the animation was cut short).
- When both events fall in one frame, the hit area is on for that one frame.

### By time

Without an animation, or for a simple punch, the window counts seconds instead. The
flail's two hit areas have `HitboxWindow::time(0.0, 0.2)`
([the code above](#a-fast-swing-does-not-pass-through-things)): on from 0 to 0.2
seconds after the window is started. The game starts it when the swing begins:

From `examples/hitboxes/src/lib.rs`:

```rust
        if swing {
            arm.0 = Some(stats.frame);
            for mut window in &mut windows {
                window.start();
            }
        }
```

`window.cancel()` ends it early and leaves the hit area off (the attacker was hit).
`window.running()` says whether it is still on or waiting to be.

### Settings and defaults

| Constructor or method | What it is |
|---|---|
| `HitboxWindow::events(on, off)` | On at the animation event called `on`, off at the one called `off` |
| `.of_player(entity)` | Only the animation events of this entity count (unless set: the window's own entity and its parents) |
| `HitboxWindow::time(from, to)` | On from `from` to `to` seconds after each `start()`. Nothing when `to` is not after `from`. A stretch shorter than a frame is still on for one frame |
| `.start()` | The attack begins now: the timed window counts from here |
| `.cancel()` | Stops the timed window and leaves the hit area off |
| `.running()` | Whether the timed window is on or waiting to be |

The fields `on`, `off`, `player`, `from` and `to` are public: a game can change a
window between attacks.

### Try changing

Edits to `examples/hitboxes/src/lib.rs` unless the row names another file; 12 checks.

| Change | What you see | What the checks report |
|---|---|---|
| `HitboxWindow::events("hit_on", "hit_off")` → `("hit_on", "hit_of")` | The area goes on at the first cut and never off: the dummy it only passes in the follow-through loses 30 | 9 passed, 3 failed: "the hit area was on once a swing, for the fifth of ...", "the blade passed through a dummy with its hit area off, and ...", "altogether: 7 hits, 6 of them hurt, 1 death" |
| The line `HitboxWindow::events(..)` taken out | The area is never on, and no dummy is hurt | 7 passed, 5 failed: "the hit area was on once a swing, for the fifth of ...", "a dummy in the arc was hit exactly once a swing", "three hits of 10 took the front dummy's 25 health, and it ...", "a dummy safe for a second and a half was hurt by ..." and 1 more |
| `AnimationEvents::default(),` taken out | The same: no event is sent, so the window never opens | 7 passed, 5 failed: "the hit area was on once a swing, for the fifth of ...", "a dummy in the arc was hit exactly once a swing", "three hits of 10 took the front dummy's 25 health, and it ...", "a dummy safe for a second and a half was hurt by ..." and 1 more |
| The flail: `HitboxWindow::time(0.0, 0.2)` → `time(0.1, 0.2)` | It opens too late: the flail is past the post by then, which keeps its 100 | 10 passed, 2 failed: "the swept hit area found the post between two frames, once; the other did not", "altogether: 7 hits, 6 of them hurt, 1 death" |

### Common mistakes

- **The hit area never switches on**: the entity with the `AnimationPlayer` has no
  `AnimationEvents`, so no event is sent; or the animation has no event of that name
  (the names are compared exactly); or the window and the `Hitbox` are on two
  different entities.
- **A timed window does nothing**: nobody called `start()`, or `to` is not after
  `from`.
- **The follow-through hurts**: the event that switches it off is missing from this
  animation, or stands too late. The hit area then stays on until the next event.
- **The hit area of one character hears another's animation**: it does not, unless it
  is under that character or names it with `.of_player`.

### Used in

Every example in which `HitboxWindow` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `HitboxWindow` at `examples/blast/src/lib.rs` line 321 | On by time: 0.15 seconds from each start |
| [`hitboxes`](#the-hitboxes-example) | `HitboxWindow` at `examples/hitboxes/src/lib.rs` line 213 | On by animation events for the fencer, by time for the flail |
| [`playground`](../blender/playground.md#the-playground-example) | `HitboxWindow` at `examples/playground/src/lib.rs` line 101 | The same: one window by two events, one by time, which `ram` starts |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `HitboxWindow` at `examples/thicket/src/kinds/beetle.rs` line 86 | The bite is on for a tenth of a second, a swing of the hoe for a fifth |

### What it costs

Console status: **passed on a console**, in `hitboxes` (27 December 2026). A game without a
`HitboxWindow` has none of its code. Each frame every window is looked at once, and
each animation event of the frame is compared with every window's two names; a window
without a named player walks up its parents (16 at most) for each event whose name
fits.

## The `Hitbox`, `HitLength`, `HitHalf`, `Damage`, `DamageKind`, `Knock` and `HitOwner` properties

### What it does

Puts a hit area on an object of a Blender scene with no code for that object: the
shape, the damage and whom it attacks for are custom properties. It is the
[`Hitbox`](#a-hit-area-on-a-blade) component made from the file.

### Where to put it in Blender

On an **empty** that is a child of the blade or of a bone: Object tab → Custom
Properties → New, once for each property, all on the same object
([Adding a custom property in Blender](../blender-properties.md#adding-a-custom-property-in-blender)).
The capsule starts at the empty and runs along its −z in the game, which is the
empty's **+Y in Blender**: point the empty's Y axis along the blade.

The game registers the property once, or nothing is made:

```text
app.property::<Hitbox>("Hitbox")              without HitOwner
app.property_in_scene::<Hitbox>("Hitbox")     with HitOwner (use one of the two)
```

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Hitbox` | a number, metres | not there: no hit area | The capsule's radius. It must be a number: text or a list gives no hit area |
| `HitLength` | a number, metres | 0: a ball | How far the capsule runs from the empty along its −z (Blender's +Y) |
| `HitHalf` | three numbers, metres | not there: a capsule | A box instead, reaching that far each way from the empty. The radius and `HitLength` are then not used. Signs are dropped |
| `Damage` | a number | 1 | `Damage::amount`: the health each hit takes |
| `DamageKind` | a whole number, 0 to 255 | 0 | `Damage::kind` ([Kinds of damage](../rules/sides-and-kinds.md#kinds-of-damage-and-resistance)) |
| `Knock` | a number, metres a second | 0 | `Damage::knock`: how hard a hit pushes what has a [`KnockOnHit`](reactions.md) |
| `HitOwner` | the name of an object of the same scene | not there: the hit area's own entity attacks | `.owned_by(that object)`. Read only when the game registered with `property_in_scene` |

[`Mask`](../collision/colliders-and-triggers.md#the-mask-property) beside them is read
too: the layers the hit area sees (`HitFilter::mask`). Without it, every layer.

### What it becomes in the game

A `Hitbox` on the object's entity, switched **off**, as from `Hitbox::capsule` or
`Hitbox::cuboid`. With these on an empty under a blade:

```text
Hitbox = 0.08   HitLength = 1.2   Damage = 10   DamageKind = 1   Knock = 3   Mask = 2
```

the entity gets what this would make in code:
`Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * 1.2, 0.08, Damage::new(10.0).of_kind(1).with_knock(3.0)).with_filter(HitFilter::mask(2))`.
A [`HitboxWindow`](#the-hitboxwindow-hitboxwindowoff-hitboxfrom-and-hitboxto-properties)
property beside it, or the game, switches it on.

### Example

The blade's edge in [`examples/playground`](../blender/playground.md), an empty under the
arm that swings, and the ram's area beside it:

From `examples/playground/make-assets.py`, lines 257-260:

```python
swinger.node("Edge", (0, 0, -0.15), parent=arm, extras={
    "Hitbox": 0.05, "HitLength": 1.2, "Damage": 2.0, "Knock": 0.8, "HitOwner": "Swinger", "Mask": TARGET,
    "HitboxWindow": "cut_on", "HitboxWindowOff": "cut_off",
})
```

From `examples/playground/make-assets.py`, lines 188-191:

```python
level.node("RamArea", (-3.5, 0.5, -2.4), extras={
    "Hitbox": 1.0, "HitHalf": [0.5, 0.8, 0.4], "Damage": 1.0, "DamageKind": 1, "Knock": 1.5, "Mask": TARGET,
    "HitboxWindow": "timed", "HitboxFrom": 0.2, "HitboxTo": 0.5,
})
```

### The same from code

The component they make is the one `hitboxes` spawns in code:

From `examples/hitboxes/src/lib.rs`:

```rust
            Hitbox::capsule(hilt, tip, radius, SLASH)
                .with_filter(HitFilter::mask(DUMMY))
                .owned_by(fencer),
```

Its `hilt` is 0.55 m behind the blade's middle, which a property cannot say: from
Blender the capsule always starts at the empty, so place the empty at the hilt.

### What the converter and the loader do

1. **Export**: Blender writes the properties into the object's `extras`.
2. **Build**: `tools/gltf2scene.py` (`properties_of`) writes each into the scene file
   as a number or as text. A list of numbers (`HitHalf`) becomes text with spaces
   between; an object picked for `HitOwner` becomes its name. When the game has a
   [list file](../workflow/checks.md#the-list-file), `stored` in `tools/props.py` turns the three
   numbers of `HitHalf` from Blender's axes (z up) to the game's (y up).
3. **Spawn**: the entity gets its `Properties`. With `app.property`, the rule runs at
   once (`on_properties` in `crates/bevy_ps2/src/properties.rs`) and calls
   `Hitbox::from_property` in `crates/bevy_ps2/src/hitbox.rs`. With
   `app.property_in_scene`, `Hitbox::from_scene` runs once every object of the scene
   exists, makes the same hit area and looks `HitOwner` up by name
   ([Properties that name other things](../workflow/copies-and-rules.md#properties-that-name-other-things)).

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
`Edge`, the hit area of the swinging blade, or `RamArea`. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `Edge`: `"Hitbox": "wide"`, text | No hit area. The build warns `PROP_Swinger: object 'Edge': 'Hitbox' should be a number, and is the text 'wide'`. | 19 passed, 4 failed: "the blade met the guard's head, a part of the guard, and never its own machine", and the three that follow from it (its death at the third cut, the groan and the smoke, its coming back) |
| `Edge`: `"Hitbox": 0` | A capsule of no thickness, a line 1.2 m long. It still cuts what the line touches | All 23 pass |
| `Edge`: `HitLength` taken out | A ball of 5 cm at the empty, beside the post: it reaches nobody | The same four fail |
| `Edge`: `"HitLength": -1.2` | The capsule runs the other way, along the empty's +z (Blender's −Y). The build warns `'HitLength' is -1.2, below 0`. | The same four fail: the blade is on the other side of the post |
| `RamArea`: `HitHalf` taken out | A ball of `Hitbox`'s radius, 1 m, in place of the box | All 23 pass: the ball meets the crate as well |
| `Edge`: `Damage` taken out | Each cut takes 1, times the head's 2 | 22 passed, 1 failed: "its 2 of damage counted twice there: the third cut killed a guard with 10". It dies at the fifth |
| `RamArea`: `"DamageKind": 300`, or `-1` | Kind 255, or 0: the number is cut to what a byte holds. The build warns `'DamageKind' is 300, outside 0 to 255`. | 22 passed, 1 failed: "it is a box, and its blows are of kind 1 with 1 of damage" |
| `Edge`: `"Mask": 0` | The hit area sees no layer and hits nothing | The same four as in the first row |
| `Edge`: `"HitOwner": "Swnger"` | The hit area is made without an owner, and cuts the machine's own post too. The build warns, and the game prints `Hitbox: there is no object called 'Swnger'` | 22 passed, 1 failed: "the blade met the guard's head, a part of the guard, and never its own machine" |
| `src/lib.rs`: `property_in_scene::<Hitbox>` becomes `property::<Hitbox>` | The same, without a word: `from_property` does not read `HitOwner` | The same one |

### Common mistakes

- **The property is there and nothing happens**: the game did not register it. A
  property makes a component only in a game that asked for it.
- **The capsule points sideways**: it runs along the empty's +Y in Blender, not along
  its Z.
- **The guard is hit by its own blade**: no `HitOwner`, or it was registered with
  `app.property`. Without an owner the hit area's own entity attacks; give the
  character a layer the `Mask` leaves out, or name the owner.
- **It never hurts**: it is made switched off. Put a `HitboxWindow` property beside
  it or set `active` in code.

### Used in

Every example in which `"Hitbox"`, `"HitLength"`, `"HitHalf"`, `"DamageKind"`, `"Knock"`
or `"HitOwner"` is found (looked for by `tools/doc-page.py index` in every example's code,
asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"Hitbox"` at `examples/playground/make-assets.py` line 189; `"HitLength"` at line 258; `"HitHalf"` at line 189; `"DamageKind"` at line 189; `"Knock"` at line 189; `"HitOwner"` at line 258 | The machine's `Edge`, a capsule 1.2 m long, and `RamArea`, a box |

### Limits and messages

- Console status: **passed on a console**, in `playground`
  (28 December 2026).
- Not from a property: the capsule's start (always the empty), the `sweep`, and a hit
  area that is on from the start. Set those in code.
- The only message is the one for a `HitOwner` that names no object.

## The `HitboxWindow`, `HitboxWindowOff`, `HitboxFrom` and `HitboxTo` properties

### What it does

Says, in Blender, when the hit area of the same object is on: between two animation
events, or for a stretch of time. It is the
[`HitboxWindow`](#on-only-during-the-cut) component made from the file.

### Where to put it in Blender

On the **same object as the [`Hitbox`](#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties)
property**: Object tab → Custom Properties → New. The game registers it with
`app.property::<HitboxWindow>("HitboxWindow")`.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `HitboxWindow` | a checkbox, a number, or text | not there: no window | Makes the window. Text names the animation event that switches the hit area on; a checkbox or a number means `hit_on` |
| `HitboxWindowOff` | text | `hit_off` | The animation event that switches it off |
| `HitboxFrom` | a number, seconds | 0 | With `HitboxTo`: when the timed window goes on, counted from each `start()` |
| `HitboxTo` | a number, seconds | not there: the animation events are used | When the timed window goes off. It must be after `HitboxFrom`, or the events are used |

### What it becomes in the game

```text
HitboxWindow = on                                  HitboxWindow::events("hit_on", "hit_off")
HitboxWindow = cut_on   HitboxWindowOff = cut_off  HitboxWindow::events("cut_on", "cut_off")
HitboxWindow = on   HitboxFrom = 0.1   HitboxTo = 0.3     HitboxWindow::time(0.1, 0.3)
```

The events themselves are [`Event.<animation>.<name>`](../animation/mixing-and-events.md#the-eventanimationname-property)
properties, which the converter reads with no registering. A timed window still
waits for the game to call `start()` when the attack begins.

### Example

The two objects are quoted [above](#example): `Edge` has `"HitboxWindow": "cut_on"` and
`"HitboxWindowOff": "cut_off"`, `RamArea` has `"HitboxFrom": 0.2` and `"HitboxTo": 0.5`. The
events are properties of the arm, `Event.Swing.cut_on` = 0.4 and `Event.Swing.cut_off` =
0.7 seconds. A system starts the ram:

From `examples/playground/src/lib.rs`, lines 266-269:

```rust
for mut window in windows.iter_mut().filter(|window| window.to > 0.0) {
    window.start();
    story.rammed.push(stats.frame);
}
```

### The same from code

`hitboxes` makes both kinds of window in code:
`HitboxWindow::events("hit_on", "hit_off")` on the fencer's blade
([the code above](#the-smallest-working-code)) and, on the flail:

From `examples/hitboxes/src/lib.rs`:

```rust
            HitboxWindow::time(0.0, 0.2),
```

### What the converter and the loader do

The same path as the [`Hitbox` family](#what-the-converter-and-the-loader-do):
`extras` → `properties_of` in `tools/gltf2scene.py` (a checkbox becomes 1 or 0) → the
scene file → the entity's `Properties` → `HitboxWindow::from_property` in
`crates/bevy_ps2/src/hitbox.rs`, when the object is spawned.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
`Edge`, whose window waits for two events of the swing, or `RamArea`, whose window is timed. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `Edge`: `"HitboxWindow": False`, a checkbox that is off | Still a window, now on the events `hit_on` and `hit_off`, which this animation does not have: only the property's presence and its text are looked at. The build warns `'HitboxWindow' should be text, and is off`. | 19 passed, 4 failed: "the blade met the guard's head, a part of the guard, and never its own machine", and the three that follow from it (its death at the third cut, the groan and the smoke, its coming back) |
| `Edge`: `HitboxWindowOff` taken out, or `3` | It waits for `hit_off`, which never comes: the hit area stays on after the first cut. For the number the build warns | All 23 pass: the blade meets the guard once a swing either way |
| `RamArea`: `HitboxFrom` taken out | On from the start: `HitboxWindow::time(0.0, 0.5)` | 22 passed, 1 failed: "the ram's hit area was on from 0.2 to 0.5 seconds after each start" |
| `RamArea`: `"HitboxFrom": 0.5, "HitboxTo": 0.2` | No stretch of time: it waits for the event `timed`, and the ram never hurts | 19 passed, 4 failed: the ram's time, its blows, the push of the crate and the crate's coming back |
| `Edge`: `"HitboxTo": 0.3` added | A timed window: the event's name is not used. The example starts every timed window with its ram, so the blade is on at the wrong moments | 18 passed, 5 failed: the blade never meets the guard, and the hit areas are on at other times |
| `RamArea`: `Hitbox` taken out | A window with nothing to open | 19 passed, 4 failed: as when it has no stretch of time |

### Common mistakes

- **A timed window from Blender never opens**: nothing calls `start()`. The property
  cannot know when the attack begins.
- **The event names differ by a letter or a capital**: they are compared exactly with
  the part after the last dot of `Event.<animation>.<name>`.

### Used in

Every example in which `"HitboxWindow"`, `"HitboxWindowOff"`, `"HitboxFrom"` or
`"HitboxTo"` is found (looked for by `tools/doc-page.py index` in every example's code,
asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"HitboxWindow"` at `examples/playground/make-assets.py` line 190; `"HitboxWindowOff"` at line 259; `"HitboxFrom"` at line 190; `"HitboxTo"` at line 190 | `Edge` is on between two events of the swing, `RamArea` from 0.2 to 0.5 seconds |

### Limits and messages

Console status: **passed on a console**, in `playground` (28 December 2026). Not from a
property: a window that listens to another character's player (`.of_player`). Nothing is
printed for a wrong value.

## A game's attack table

A game with several attacks keeps their numbers in a table of its own and sets the
hit area from it when an attack begins. The engine does the rest: the animation's
events open and close the window, and the hit area carries whatever `damage` it has
at the moment of the hit.

No example has such a table yet. In outline (a sketch, not compiled; `hitboxes` plays
its one attack in [the code above](#by-animation-events)):

```text
struct Attack { animation: &'static str, damage: Damage }

const ATTACKS: [Attack; 3] = [
    Attack { animation: "Slash",  damage: Damage::new(10.0).with_knock(2.0) },
    Attack { animation: "Thrust", damage: Damage::new(16.0).with_knock(4.0) },
    Attack { animation: "Spin",   damage: Damage::new(8.0).with_knock(6.0) },
];

when an attack begins:
    blade.damage = attack.damage;                         (blade: &mut Hitbox)
    player.play(scenes.animation(scene, attack.animation));
    player.repeat = false;
```

Give every attack animation the same two events, `hit_on` and `hit_off`, at its own
times. One hit area with one window then serves all of them.

## The `hitboxes` example

### What it shows

Hit areas by components, in two small scenes side by side. On the left a fencer from
Blender's pipeline, whose blade hurts only between two events of its attack
animation. Four dummies with [`Health`](../rules/health.md#health-and-damage) stand round it:
two in the arc of the cut (hit once a swing; one dies on the third, one is safe for a
while after each hit), one where the follow-through passes and one behind (both
untouched). On the right a blade turned 50 degrees a frame: its swept hit area finds
a thin post that an unswept one misses. The top line shows each dummy's health and
the hits so far. The picture is at the [top of this page](#hit-areas-on-a-blade).

![The figure in the cut among its targets, the hit area drawn in red along the blade](../images/examples/hitboxes.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc hitboxes --run` |
| In a browser | `./x web hitboxes --run` |
| On a console | `./x ps2 hitboxes --release --run` |
| Its checks | `./x pc hitboxes --test`, `./x web hitboxes --test`, `./x ps2 hitboxes --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| □ | C | The fencer slashes |
| ✕ | Space | The flail swings |

In a test and on a console a script swings for the first 230 frames (the fencer on
frames 30, 90 and 150, the flail on frame 60); after that the buttons are yours. In
the PC's window and on the web page they are yours from the start, and F1 (or "Play
by itself" on the page) starts the script. The keys are the fixed ones of
[Keyboard and mouse](../input.md#keyboard-and-mouse).

### Its assets

One file, `assets/characters/CH_Fencer.glb`, written by
`examples/hitboxes/make-assets.py` as a small rig made in Blender would be exported:
four objects (`Fencer`, its `Body`, an empty `Arm` at the shoulder and the `Blade`
under it), one animation "Slash" that turns the arm, and the two events as custom
properties of the arm ([By animation events](#by-animation-events) quotes them). The
build converts it to `characters/CH_Fencer.scn`, which the game loads. To change it,
edit the script, run `python3 examples/hitboxes/make-assets.py` and build again. The
ground, the dummies, the flail and the post are made in code.

### A tour of the source

Everything is in `examples/hitboxes/src/lib.rs`; `src/main.rs` only calls it.

**1. The `App`.**

From `examples/hitboxes/src/lib.rs`:

```rust
    app.insert_resource(DisplaySettings {
        region: Some(Region::Ntsc),
        clock: Clock::Frame,
        ..Default::default()
    })
    .add_plugins(Ps2Plugin)
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .add_systems(Startup, setup)
    .add_systems(Update, (arm, attack, record, hud).chain())
    .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, bevy_ps2::draw_hit_areas);
    }
```

`Clock::Frame` makes every frame one sixtieth of a second
([A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame)),
so the swings are the same on every machine. Four systems run in `Update`, in this
order: `arm`, `attack`, `record`, `hud`. Nothing is registered for hits: the engine's
work for `Hitbox` and `HitboxWindow` starts when the first of each is spawned. What a hit
takes is a rule, so `HealthPlugin` of the rules library is added by name. The last lines draw the hit areas
([Seeing the shapes](../hits.md#seeing-the-shapes)).

**2. `setup`** loads the fencer and spawns it under an entity with `AnimationEvents`
([quoted above](#by-animation-events)), then the dummies:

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

Each dummy is a ball on the layer `DUMMY` with a mask of 0: it can be hit and notices
nothing itself. `DUMMIES` at the top of the file says where each stands round the
fencer's shoulder, in degrees. After them come the flail's arm with its two hit areas
([quoted above](#a-fast-swing-does-not-pass-through-things)) and the post, whose
collider is a ball 4 cm in radius.

**3. `arm`** waits for the fencer's `AnimationPlayer` to appear (`Added<AnimationPlayer>`:
the scene is spawned a moment after `setup`) and puts the hit area on the blade
([The smallest working code](#the-smallest-working-code)).

**4. `attack`** starts the attacks by the script or the buttons. For the fencer it
plays "Slash"; for the flail it starts the two windows and turns the arm by
`FLAIL_SWING`, one entry a frame.

**5. `record`** reads what the engine says happened and colours the dummies:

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

That is all the game does about hits. The rest of `record` is for the checks only: it
asks with `hitbox.placed(at)` and `hits_in_capsule` where the blades are, to prove
that the fencer's blade was inside the dummy "after" while its hit area was off, and
that the flail's blade was never inside the post.

**6. `hud`** rewrites the top line ten times a second. **7. `checks`** runs once, at
the start of frame 230.

### What it checks

12 checks in a run on a PC (`./x pc hitboxes --test`); the program prints each with
`ok` or `FAIL`:

- the hit area was on once a swing, for the fifth of a second between the two events
- a dummy in the arc was hit exactly once a swing
- three hits of 10 took the front dummy's 25 health, and it died once, by the fencer
- a dummy safe for a second and a half was hurt by the first and third swings only
- the dummy behind was never hit
- the blade passed through a dummy with its hit area off, and did nothing to it
- a hit says where: a point of the dummy's surface, and the way out of it
- the fast blade was never in the thin post on a frame
- the swept hit area found the post between two frames, once; the other did not
- the flail's hit areas switched themselves off when their time was up
- altogether: 7 hits, 6 of them hurt, 1 death
- something was drawn

What they prove:

- **The window follows the animation** (the first check): three stretches of 11 to 14
  frames, each beginning 5 to 8 frames after its slash began. The events stand at 0.1
  and 0.3 seconds.
- **Once a swing** (the second): three swings, three hits on each dummy in the arc,
  though the blade is inside each for several frames.
- **Health and its messages** (the third and fourth): 25 health is gone after three
  hits of 10, `Died` came once and names the fencer, not the hit area's entity
  (`owned_by`); the dummy that is safe for 1.5 seconds was *hit* three times and
  *hurt* twice.
- **Off means off** (the fifth and sixth): the blade was inside the dummy "after" on
  at least six frames with its hit area off.
- **Where** (the seventh): `point` is on the ball's surface, `normal` has length 1
  and points out of it, and `damage` is the one the hit area carries.
- **The sweep** (the eighth and ninth): on no frame did the flail's blade touch the
  post, and still the swept hit area hit it once.
- **Time** (the tenth): 0.2 seconds after `start()` both hit areas are off again.

### Ideas to change

Edits to `examples/hitboxes/src/lib.rs`, beyond the rows under
[A hit area on a blade](#try-changing) and [On only during the cut](#try-changing-1).

| Change | What happens |
|---|---|
| The flail's angles `[-75.0, -25.0, 25.0, 75.0]` → `[-75.0, -75.0, 75.0, 75.0]` | It crosses the post in one step of 150 degrees, which even the sweep does not see. 2 checks fail |
| The dummy `tough`, safe for 1.5 seconds after a hit: `1.5` → `0.0` | It takes all three swings and has 70 left, not 80. 2 checks fail |
| `EDGE`: its far end `-0.6` → `-0.1` | The hit area ends half a metre short of the tip, and still reaches every dummy. All checks pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 244 |
| [Hit queries: shots and swings](../aim.md#hit-queries-shots-and-swings) | `HitFilter` at `src/lib.rs` line 211; `.hits_in_capsule` at line 349 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 254; `.animation` at line 290 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 290 |
| [Bone names](../animation/bones.md#bone-names) | `.entity_named` at `src/lib.rs` line 258 |
| [Animation events](../animation/mixing-and-events.md#animation-events) | `AnimationEvents` at `src/lib.rs` line 174 |
| [The `Event.<animation>.<name>` property](../animation/mixing-and-events.md#the-eventanimationname-property) | `"Event.` at `make-assets.py` line 33 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Fencer.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 138 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 157; `SceneId` at line 91 |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Fencer.glb` |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 187; `Overlaps` at line 316; `.with_layers` at line 187 |
| [Debugging tools](../debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 148 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 277 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 133; `Region` at line 134 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 135 |
| [Who can be hit](../hits.md#who-can-be-hit) | `.owned_by` at `src/lib.rs` line 266 |
| [A hit area on a blade](#a-hit-area-on-a-blade) | `Hitbox` at `src/lib.rs` line 210; `PlacedHitbox` at line 346; `.with_sweep` at line 212; `.owned_by` at line 266 |
| [On only during the cut](#on-only-during-the-cut) | `HitboxWindow` at `src/lib.rs` line 213 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 279; `GamepadButton` at line 286 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 284 |
| [Setup and teardown of one object](../lifecycle/objects.md) | `Added` at `src/lib.rs` line 254 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 162; `Camera3d` at line 235 |
| [Health and damage](../rules/health.md#health-and-damage) | `Health` at `src/lib.rs` line 186; `Damage` at line 52; `Hurt` at line 119; `Died` at line 120; `HitLanded` at line 118 |
| [A push: `KnockOnHit`](../rules/pushes-and-deaths.md#a-push-knockonhit) | `.with_knock` at `src/lib.rs` line 52 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 402 |

- **Engine types:** [`AnimationEvents`](../reference.md#animationevents),
  [`AnimationPlayer`](../reference.md#animationplayer),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Collider`](../reference.md#collider),
  [`Color`](../reference.md#color), [`Damage`](../reference.md#damage),
  [`DebugPlugin`](../reference.md#debugplugin), [`Died`](../rules-reference.md#died),
  [`Display`](../reference.md#display),
  [`DisplaySettings`](../reference.md#displaysettings),
  [`FrameStats`](../reference.md#framestats), [`Health`](../rules-reference.md#health),
  [`HitFilter`](../reference.md#hitfilter), [`HitLanded`](../reference.md#hitlanded),
  [`Hitbox`](../reference.md#hitbox), [`HitboxWindow`](../reference.md#hitboxwindow),
  [`Hurt`](../rules-reference.md#hurt), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Overlaps`](../reference.md#overlaps), [`PlacedHitbox`](../reference.md#placedhitbox),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Region`](../reference.md#region),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Text`](../reference.md#text). Crates: `ps2-rt`, `bevy_ps2`.

### Console status

Passed on a console on 27 December 2026: 12 of 12 checks. What is still to be looked at and
measured there is written down in [console-todo/hits.md](../../console-todo/hits.md).

### Files

`examples/hitboxes/src/lib.rs` (and `src/main.rs`, which only calls it);
`examples/hitboxes/make-assets.py`, which writes `assets/characters/CH_Fencer.glb`;
`examples/hitboxes/Cargo.toml` has the `debug` feature that draws the hit areas.
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.

## Related chapters

- [Hits](../hits.md): health, damage, teams, the messages and when things happen in a
  frame.
- [Projectiles and shots](projectiles.md): things that fly and shots that arrive at
  once.
- [Reactions](reactions.md): a sound, sparks, a blink or a push when something is
  hit.
- [Blasts](../blast.md): a blade whose hit sets off damage over an area
  (`BlastOnHit` beside a `Hitbox`).
- [Shots, swings and aiming](../aim.md): the hit queries under all of this, for a
  game that wants to ask them itself.
- [Animation events](../animation/mixing-and-events.md#animation-events).
