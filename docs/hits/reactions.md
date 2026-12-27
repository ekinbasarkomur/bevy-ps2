# Reactions: sounds, sparks and flashes by component

A hit is rarely only a number going down. The target makes a noise, sparks fly from
where the blade met it, it blinks white. Its foot lands and dust rises; somebody walks
through a door and it chimes. Each of these could be a system of yours that reads a message. For the
common ones you do not have to write it: you put a **reaction** on the thing, a
component that says "when this happens to me, do that", and set its numbers. The engine
does the rest.

![A yard seen from above: in the middle a blade has just cut a red ball, which is white for a moment with yellow sparks flying off it; a walking figure in front, a green ball on the right](../images/examples/reactions.png)
*`reactions`, the example of this page, in the frame after the blade's third cut. The
front dummy and its hat blink white and sparks leave the point of the hit; the red line
is the blade's hit area, drawn by the `debug` feature. In front the walker, whose steps
sound and raise dust; left the post that chimes; right the muzzle and the dummy its
ball pushes.*

A reaction listens to a [message](../lifecycle/messages.md) the engine already sends:
a hit that landed (`HitLanded`), a named moment of an animation (`AnimationEvent`),
something entering a collider (`OverlapStarted`). Hits themselves are explained in
[Hits](../hits.md); this page is about what a thing does in answer.

| Component | Answers | What it does |
|---|---|---|
| [`SoundOnHit`](../reference.md#soundonhit) | a hit on the entity (or one it landed) | plays a sound |
| [`BurstOnHit`](../reference.md#burstonhit) | a hit on the entity | particles from the point of the hit, off the surface |
| [`FlashOnHit`](../reference.md#flashonhit) | a hit on the entity | another colour for a moment |
| [`SoundOnEvent`](../reference.md#soundonevent) | an event of its animation, by name | plays a sound: a footstep, a swish |
| [`BurstOnEvent`](../reference.md#burstonevent) | an event of its animation, by name | particles where it is, or at a foot |
| [`SoundOnEnter`](../reference.md#soundonenter) | something begins to overlap its collider | plays a sound: a chime, a splash |
| [`DespawnWhenFinished`](../reference.md#despawnwhenfinished) | a one-shot sound, burst, sprite animation or `Delay` beside it is over | despawned |

**A push and a death are not here.** What answers a hit, a step or a trigger with a sound,
particles or a blink is the engine's: none of it needs to know what a hit *means*. Whether
a hit moves its target, and what dying is, are rules of the game. The library beside the
engine has them, in the same shape: `KnockOnHit`, `SoundOnDeath`, `BurstOnDeath` and
`DespawnOnDeath` in [Pushes, and what a death does](../rules/pushes-and-deaths.md). The
example on this page uses both kinds.

Each kind is its own piece of the engine, put to work when the first such component
appears. A game that uses `SoundOnHit` and nothing else has the code of `SoundOnHit`
and nothing else.

## In this chapter

- [Reactions to a hit](#reactions-to-a-hit): a sound, sparks, a flash; only for some
  hits; for another entity's hits.
- [Reactions to an animation event and to a trigger](#reactions-to-an-animation-event-and-to-a-trigger):
  footsteps with dust, a chime at a doorway.
- [Things that remove themselves](#things-that-remove-themselves).
- [When reactions run, and what they cost](#when-reactions-run-and-what-they-cost).
- [Reactions from Blender](#reactions-from-blender): the custom properties, family by
  family.
- [The `reactions` example](#the-reactions-example), the program all of this is quoted
  from.

## Reactions to a hit

Three components answer a [`HitLanded`](../reference.md#hitlanded) on their entity:
`SoundOnHit` plays a sound, `BurstOnHit` throws particles from the point of the hit and
`FlashOnHit` shows the entity in another colour for a moment. You want them on anything
that should *feel* hit: an enemy, a crate, a shield.

### The smallest working code

The front dummy of `examples/reactions` has all three, and three rules from the library for its death
([A sound, a puff, and gone](../rules/pushes-and-deaths.md#a-sound-a-puff-and-gone)):

From `examples/reactions/src/lib.rs`, lines 289-310:

```rust
    // The front dummy: everything it does when hit and when it dies is on it.
    let ball = meshes.add(Mesh::sphere(DUMMY_RADIUS, 6, 10));
    let body = Collider::sphere(DUMMY_RADIUS).with_layers(DUMMY, 0);
    let front = commands
        .spawn((
            Dummy("front"),
            Health::new(25.0),
            body,
            Mesh3d::new(ball, Color(200, 70, 70)),
            Transform::from_translation(FRONT),
            (
                SoundOnHit::new(Cue::new(thud).with_pitch_spread(0.15)),
                BurstOnHit::new(sparks, SPARKS),
                FlashOnHit::new(WHITE, FLASH),
            ),
            (
                SoundOnDeath::new(groan),
                BurstOnDeath::new(smoke, SMOKE).with_offset(Vec3::Y * 0.2),
                DespawnOnDeath::after(STAY),
            ),
        ))
        .id();
```

Line by line:

- `Health`, the `Collider` and the `Mesh3d` make it something that can be hit, hurt and
  seen ([Hits](../hits.md)). The reactions need none of them by name: they only read
  messages. A crate with a collider and no `Health` still thuds and sparks.
- `SoundOnHit::new(..)`: at every hit on this entity, play the sound `thud`. What is
  handed in is a `Cue` (next section).
- `BurstOnHit::new(sparks, SPARKS)`: at every hit, start `SPARKS` (8) particles of the
  emitter entity `sparks` at the point of the hit.
- `FlashOnHit::new(WHITE, FLASH)`: at every hit, show this entity's mesh white for
  `FLASH` (0.125) seconds, then put its red back.

No system of the game plays the sound, starts the sparks or changes the colour. The
game's part is the swing: the blade's [`Hitbox`](../reference.md#hitbox) meets the
dummy's collider and the engine sends `HitLanded`. In the frame after that the three
reactions answer ([when exactly](#when-reactions-run-and-what-they-cost)).

### The sound: a `Cue`

A reaction's sound is a [`Cue`](../reference.md#cue): the sound and how it is played.
A plain `SoundId` works wherever a cue is asked for (full volume, as recorded): the
dummy's `SoundOnDeath::new(groan)` above is that. The walker's step is a cue with more
said:

From `examples/reactions/src/lib.rs`, lines 490-490:

```rust
        let step = Cue::new(kit.step).with_volume(170).with_pitch_spread(0.1);
```

| Field | Set with | Default | What it is |
|---|---|---|---|
| `sound` | `Cue::new(sound)` | (you give it) | The [`SoundId`](../audio.md#sound-effects) to play |
| `volume` | `.with_volume(170)` | 255 | How loud, 0 to 255 |
| `pitch_spread` | `.with_pitch_spread(0.1)` | 0 | Each playing is up to this share lower or higher: 0.1 is ten per cent either way |
| `group` | `.in_group(Group::Effects)` | `Group::Effects` | The [volume control](../audio/volumes-and-places.md#volume-groups-fades-and-crossfades) it obeys |
| `priority` | `.with_priority(1)` | 0 | When every voice is busy it may take the place of a sound whose priority is not higher |

`pitch_spread` is what keeps ten footsteps from being the same sound ten times. The
differences come from a sequence of the reaction's own that is the same in every run: a
game's [`Rng`](../time.md) is not touched.

Every sound component counts in its field `played` how many times it has played. A
sound that found no free voice
([Voices](../audio.md#voices-changing-a-sound-while-it-plays)) is not counted. The
sound comes from the middle, as `Audio::play_with` plays it: it is not placed in the
world.

### Sparks from the point of the hit

A burst needs an [`Emitter`](../particles.md#emitters) to hold its particles. Make one
entity for each *kind* of effect, once, and hand its `Entity` to everything that should
burst it. The example makes four with one function:

From `examples/reactions/src/lib.rs`, lines 225-236:

```rust
/// An emitter that only bursts: `colour` fading to `end`, thrown along its own +y.
fn effect(speed: f32, cone: f32, size: f32, colour: Color, end: Color) -> Emitter {
    let mut emitter = Emitter::new_3d(96);
    emitter.rate = 0.0;
    emitter.velocity = Vec3::Y * speed;
    emitter.spread = Spread::Cone(cone);
    emitter.lifetime = (0.4, 0.5);
    emitter.gravity = Vec3::Y * -4.0;
    emitter.size = (size, size * 0.3);
    emitter.color(colour, end);
    emitter
}
```

From `examples/reactions/src/lib.rs`, lines 261-269:

```rust
    // The effects: one emitter each, whoever bursts it and however often. They stand
    // at the origin; a burst starts where the reaction says.
    let yellow = Color(255, 230, 120);
    let sparks = commands
        .spawn((
            Effect::Sparks,
            effect(3.0, 50.0, 0.12, yellow, Color(200, 60, 30)),
        ))
        .id();
```

- `Emitter::new_3d(96)`: room for 96 particles at once, a dozen bursts of 8.
- `rate = 0.0`: it makes no particles by itself; it only bursts.
- `velocity = Vec3::Y * speed`: thrown along the emitter's **own +y**. That is the
  direction the reaction turns.

At a hit the reaction starts `count` particles **at the hit's point**, with the
emitter's settings turned so that its +y points along the hit's normal: away from the
surface, towards what hit it. Where the emitter's own entity stands does not matter.
Nothing is spawned and nothing is allocated for a hit; when the emitter is full, the
rest of a burst is left out.

- `.upright()` leaves the settings as they are (smoke that always rises).
- The emitter must not be `local` (its particles would be placed from the emitter's
  entity).
- The same call is there for a burst of your own:
  [`burst_at(&mut emitter, count, point, Some(direction))`](../reference.md#burst_at).
- The component counts its bursts in `bursts`.

### A flash

`FlashOnHit::new(colour, seconds)` shows the entity in `colour` for that long and then
puts back what was there. It changes the colour of the `Mesh3d` or `Quad`, or the tint
of the `Sprite`, **on its own entity**.

- The time is whole frames, at least one: the example's 0.125 s is 8 frames at 60 a
  second (7.5, rounded up).
- A hit during a flash starts the time again; the colour that comes back is the one
  from before the first.
- If the game sets the colour itself while a flash is on, the flash's end overwrites
  it. Call `flash.cancel()` first, or set it after `!flash.flashing()`.
- It counts its flashes in `flashes`.

### Another entity's hits: `of`

An entity has one component of each type, and a flash changes only its own entity's
colour. So for a second mesh that should blink with the first (a hat, each mesh of a
figure from a scene), put the reaction on that other entity and name whose hits it
answers with `.of(entity)`:

From `examples/reactions/src/lib.rs`, lines 311-319:

```rust
    // Its hat is another entity with a mesh of its own: it blinks for the dummy's hits.
    let hat = meshes.add(Mesh::cuboid(Vec3::new(0.3, 0.12, 0.3)));
    commands.spawn((
        Hat,
        Mesh3d::new(hat, Color(60, 60, 70)),
        FlashOnHit::new(WHITE, FLASH).of(front),
        Transform::from_xyz(0.0, DUMMY_RADIUS + 0.06, 0.0),
        ChildOf(front),
    ));
```

As a child it goes when the dummy does. Every reaction on this page except
`DespawnWhenFinished` has `of`: a second sound for the same thing, a health bar that is
despawned when its owner dies.

### Only some hits: `HitWhen`

`SoundOnHit`, `BurstOnHit`, `FlashOnHit` and the library's
[`KnockOnHit`](../rules/pushes-and-deaths.md#a-push-knockonhit) answer every hit on their
entity unless told otherwise with `.when(...)`. The example's second dummy is fussy:

From `examples/reactions/src/lib.rs`, lines 321-331:

```rust
    // The fussy dummy: the same reactions, each only for some hits.
    commands.spawn((
        Dummy("fussy"),
        Health::new(100.0),
        body,
        Mesh3d::new(ball, Color(70, 110, 200)),
        Transform::from_translation(FUSSY),
        SoundOnHit::new(sizzle).when(HitWhen::ANY.of_kind(FIRE)),
        BurstOnHit::new(embers, SPARKS).when(HitWhen::ANY.at_least(50.0)),
        FlashOnHit::new(WHITE, FLASH).when(HitWhen::ANY.of_kind(FIRE).at_least(50.0)),
    ));
```

The blade's three cuts (10 of the usual kind) do nothing to it; the one ball of fire
(60, of the kind the game calls `FIRE`) sets all three off.

| Condition | Means |
|---|---|
| `HitWhen::ANY` | Every hit on the entity: what a reaction has unless told |
| `.of_kind(kind)` | Only damage of that [kind](../rules/sides-and-kinds.md#kinds-of-damage-and-resistance) |
| `.at_least(amount)` | Only damage of that amount or more. A reaction hears a hit in the frame after it was sent, so the amount is the one the game's rules left in the message: after the library's `HurtScale` and `Resistance` |
| `.as_attacker()` | The hits this entity **lands**, not those it takes |

`as_attacker()` matches when the entity is the hit's `attacker` or its `source`, so it
can sit on the character or on the blade's hit area. The example's blade rings for
every hit it lands:

From `examples/reactions/src/lib.rs`, lines 359-366:

```rust
    commands.spawn((
        Edge,
        Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * BLADE, 0.06, SLASH)
            .with_filter(HitFilter::mask(DUMMY)),
        SoundOnHit::new(Cue::new(ring).with_volume(180)).when(HitWhen::ANY.as_attacker()),
        Transform::IDENTITY,
        ChildOf(arm),
    ));
```

A reaction answers a hit that **landed**, whether or not it hurt: a target that is safe
for a moment after a hit ([Hits](../hits.md)) still thuds and sparks. For a reaction only to what hurt, read the library's `Hurt` in a system of your own.

### Settings and defaults

| Component | Made with | Also | Counts in |
|---|---|---|---|
| `SoundOnHit` | `SoundOnHit::new(cue)` | `.when(..)`, `.of(entity)` | `played` |
| `BurstOnHit` | `BurstOnHit::new(emitter_entity, count)` | `.upright()`, `.when(..)`, `.of(entity)` | `bursts` |
| `FlashOnHit` | `FlashOnHit::new(colour, seconds)` | `.when(..)`, `.of(entity)`; `flashing()`, `cancel()` | `flashes` |

### Try changing

Each row is one change to `examples/reactions/src/lib.rs`, run with
`./x pc reactions --release --test`. Unchanged, all 19 checks pass. A check that fails
after a change is not a bug: it is the example noticing the change.

| Change | What you see | What the checks report |
|---|---|---|
| `const FLASH: f32 = 0.125;` → `0.5` | The dummy stays white for half a second after each cut, 30 frames instead of 8 | 17 passed, 2 failed: "each flash began the frame after the hit was read and lasted an eighth of a second", "and all three reactions answered the ball of fire, once" |
| `BurstOnHit::new(sparks, SPARKS),` on the front dummy → `BurstOnHit::new(sparks, SPARKS).upright(),` | The sparks fly up from the point of the hit instead of off the surface | 18 passed, 1 failed: "every spark started at the point of its hit and flew off the surface" |
| `const SPARKS: u32 = 8;` → `40` | Five times the sparks at each hit | All 19 pass: 160 sparks were born instead of 32, at the right places |
| `Emitter::new_3d(96)` → `Emitter::new_3d(4)` | The emitter has room for 4 particles: each burst is cut short, and one that comes while they live gives none | 15 passed, 4 failed: the checks of the sparks, of the smoke, of the ball of fire and of the dust, which all count particles |
| `SoundOnHit::new(sizzle).when(HitWhen::ANY.of_kind(FIRE)),` → `SoundOnHit::new(sizzle),` | The fussy dummy sizzles at every hit: 4 times, not once | 16 passed, 3 failed: "the fussy dummy answered none of the blade's three cuts", "and all three reactions answered the ball of fire, once", "a sound was heard whenever a reaction said it played one" |
| `.when(HitWhen::ANY.as_attacker())` taken off the blade's `SoundOnHit` | The blade never rings: without the condition it listens for hits on itself, and nothing hits a blade | 17 passed, 2 failed: "the blade rang for each of the six hits it landed, and not for the balls'", "a sound was heard whenever a reaction said it played one" |
| `FlashOnHit::new(WHITE, FLASH).of(front),` on the hat → `FlashOnHit::new(WHITE, FLASH),` | The dummy blinks and its hat does not | 18 passed, 1 failed: "the hat, another entity, blinked with it" |
| `.with_pitch_spread(0.15)` taken off the thud | Every thud is the same note | Not run: `Cue::play` in `crates/bevy_ps2/src/reactions.rs` sets a pitch only when the spread is not 0; no check listens to the pitch |

![The yard a moment after a cut: a white blade and white sparks by the pale dummy it met; the top line reads HITS 7 SOUNDS 21 STEPS 9 CHIMES 1](../images/hits/reactions-sparks.png)
*The third cut in `reactions`: the sparks are at the dummy the blade met, in the middle.*

### Common mistakes

- **Nothing happens at a hit**: no hit landed. A reaction does not find targets; the
  thing needs a `Collider` that the hit area's filter sees ([Hits](../hits.md)).
- **The sound plays, but no sparks**: the entity handed to `BurstOnHit` has no
  `Emitter`, or the emitter is full (its capacity is `Emitter::new_3d(n)`), or it has
  `local` set.
- **The sparks fly sideways or into the wall**: the emitter's `velocity` is not along
  its own +y. The reaction turns +y to the hit's normal.
- **A figure from Blender does not blink**: its meshes are other entities (its
  objects). Put a `FlashOnHit::new(..).of(figure)` on each mesh that should blink; the
  [`FlashOnHit` property](#the-flashonhit-and-flashseconds-properties) does exactly
  that.
- **The colour the game set is lost**: it was set during a flash, and the flash's end
  put the old colour back. `flash.cancel()` first.
- **A blade with `as_attacker()` on the character is silent**: the hit area must name
  the character as its owner (`Hitbox::owned_by`), or the reaction sits on the hit
  area's own entity, as in the example.
- **The reaction is a frame late**: it is, by design. A hit of one frame is answered in
  the next, like any reader of the message.

### Used in

Every example in which `SoundOnHit`, `BurstOnHit`, `FlashOnHit`, `HitWhen` or `Cue` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `SoundOnHit` at `examples/playground/src/lib.rs` line 102; `BurstOnHit` at line 103; `FlashOnHit` at line 104 | Registered as properties: the guard's thud, sparks and blink |
| [`reactions`](#the-reactions-example) | `SoundOnHit` at `examples/reactions/src/lib.rs` line 300; `BurstOnHit` at line 301; `FlashOnHit` at line 302; `HitWhen` at line 328; `Cue` at line 300 | The front dummy thuds, sparks and blinks at each cut, its hat blinks with it; the fussy one answers only fire of 50 or more; the blade rings as attacker |

### What it costs

Console status: **run on a real PlayStation 2** (the 19 checks of `reactions`).
The costs of all reactions are [in one place](#when-reactions-run-and-what-they-cost).

## Reactions to an animation event and to a trigger

Not everything that should sound or puff is a hit. A footstep is a moment of an
animation; a chime at a doorway is something walking into a place. Three components
answer those: `SoundOnEvent` and `BurstOnEvent` for an
[animation event](../animation/mixing-and-events.md#animation-events), `SoundOnEnter`
for a [trigger](../collision/colliders-and-triggers.md#trigger-zones) or any other
collider.

### Footsteps: the smallest working code

An animation's events are named moments: the frame a foot lands, the start of a swing.
The example's walker has two in its "Walk" animation, `StepL` and `StepR`. Its entity
is spawned with `AnimationEvents`, without which no event is sent at all:

From `examples/reactions/src/lib.rs`, lines 394-404:

```rust
    let walker = commands
        .spawn((
            Walker,
            AnimationEvents::default(),
            Collider::sphere(0.3)
                .with_offset(Vec3::Y * 0.9)
                .with_layers(WALKER, 0),
            Transform::from_translation(WALK_FROM).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        ))
        .id();
    scenes.spawn_under(scene, walker, &mut commands);
```

Once the scene's objects exist, a system gives each step its sound and its dust:

From `examples/reactions/src/lib.rs`, lines 484-502:

```rust
        let (Some(left), Some(right)) = (
            scenes.entity_named(&player, "FootL"),
            scenes.entity_named(&player, "FootR"),
        ) else {
            continue;
        };
        let step = Cue::new(kit.step).with_volume(170).with_pitch_spread(0.1);
        commands.entity(walker).insert((
            Feet([left, right]),
            SoundOnEvent::new("StepL", step),
            BurstOnEvent::new("StepL", kit.dust, DUST).at(left),
        ));
        commands.spawn((
            SoundOnEvent::new("StepR", step).of(walker),
            BurstOnEvent::new("StepR", kit.dust, DUST)
                .of(walker)
                .at(right),
            ChildOf(walker),
        ));
```

- The reactions sit on the entity that has the `AnimationPlayer`: the root the scene
  was spawned under, here `walker`. They may also sit on anything under it, and then need
  no `.of(..)`: they answer the events of the figure they are part of.
- `SoundOnEvent::new("StepL", step)`: whenever the animation plays through an event
  called `StepL`, play the cue. The name is the event's, whichever animation it is in:
  `Step` in "Walk" and `Step` in "Run" would both play.
- `BurstOnEvent::new("StepL", kit.dust, DUST)`: at the same moment, 4 particles of the
  dust emitter (made as [the sparks](#sparks-from-the-point-of-the-hit) are).
- `.at(left)`: the dust starts where another entity is, here the object `FootL` of the
  figure, turned as that entity is turned. Without it the burst starts where the
  figure's root is.
- The right foot is a second `SoundOnEvent` and a second `BurstOnEvent`, and an entity
  has one of each. So they are on a child, which names the walker with
  [`.of(walker)`](#another-entitys-hits-of).

### A chime at a doorway

`SoundOnEnter` plays its cue each time something **begins** to overlap its entity's
collider. What counts as "something" is what the collider's mask lets it notice:

From `examples/reactions/src/lib.rs`, lines 413-418:

```rust
    commands.spawn((
        Doorway,
        Collider::sphere(0.5).with_layers(0, WALKER).as_trigger(),
        SoundOnEnter::new(chime),
        Transform::from_translation(POST),
    ));
```

The trigger is on no layer (`0`) and notices the walkers' layer. The walker comes by
once in the scripted run, and the post chimes once. Staying inside does not play it
again; leaving and coming back does.

### Settings and defaults

| Component | Made with | Also | Counts in |
|---|---|---|---|
| `SoundOnEvent` | `SoundOnEvent::new("name", cue)` | `.of(entity)` | `played` |
| `BurstOnEvent` | `BurstOnEvent::new("name", emitter_entity, count)` | `.at(entity)`, `.of(entity)` | `bursts` |
| `SoundOnEnter` | `SoundOnEnter::new(cue)` | `.of(entity)` | `played` |

### Try changing

Each row is one change to `examples/reactions/src/lib.rs`, run with
`./x pc reactions --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| `SoundOnEvent::new("StepL", step),` → `SoundOnEvent::new("Step", step),` | The left foot is silent: no event of the walk has that name. The dust still puffs | 17 passed, 2 failed: "every step of the walk played its sound and puffed its dust, left and right", "a sound was heard whenever a reaction said it played one" |
| `BurstOnEvent::new("StepL", kit.dust, DUST).at(left),` → without `.at(left)` | The left foot's dust starts at the walker's own origin, on the ground between the feet | All 19 pass: the origin is near enough to the foot for the check |
| `AnimationEvents::default(),` taken off the walker | No step is heard and no dust rises: nobody collects the walk's events | 18 passed, 1 failed: "every step of the walk played its sound and puffed its dust, left and right" |
| The doorway's `.with_layers(0, WALKER)` → `.with_layers(0, DUMMY)` | The walker comes by and the post says nothing | 17 passed, 2 failed: "the post chimed once, when the walker came by", "a sound was heard whenever a reaction said it played one" |

### Common mistakes

- **No step is heard**: the entity with the `AnimationPlayer` has no `AnimationEvents`;
  or the reaction is on a child without `.of(root)`; or the name is not the event's
  (the part after the animation's name in Blender's `Event.Walk.StepL`).
- **The dust starts at the figure's origin**: `.at(foot)` is missing, or the reaction
  was added before the scene's objects existed and the foot was not found. The example
  waits for `Added<AnimationPlayer>`.
- **The chime never plays**: the collider's mask does not include the layer of what
  walks in, or what walks in has no collider.
- **The chime plays for the wrong things**: every pair the collider makes counts.
  Narrow its mask.

### Used in

Every example in which `SoundOnEvent`, `BurstOnEvent` or `SoundOnEnter` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `SoundOnEvent` at `examples/playground/src/lib.rs` line 105; `BurstOnEvent` at line 106; `SoundOnEnter` at line 107 | The machine's swish and dust, the doorway's chime |
| [`reactions`](#the-reactions-example) | `SoundOnEvent` at `examples/reactions/src/lib.rs` line 493; `BurstOnEvent` at line 494; `SoundOnEnter` at line 416 | Each step of the walker sounds and puffs dust at that foot; the post chimes when the walker comes by |

### What it costs

Console status: **run on a real PlayStation 2**. A frame without an event or
a new overlap costs each kind one look at an empty list.

## Things that remove themselves

A sound at a place, a puff, a bit of debris: spawned once, wanted until it is over,
and then in the way. `DespawnWhenFinished` beside the thing that plays removes the
entity (and its children) when that thing is over.

### The smallest working code

From `examples/reactions/src/lib.rs`, lines 423-441:

```rust
    commands.spawn((
        Leftover::Pop,
        SoundEmitter::new(pop, 60.0),
        DespawnWhenFinished::sound(),
        Transform::from_xyz(-2.6, 1.0, -1.5),
    ));
    commands.spawn((
        Leftover::Timed,
        Mesh3d::new(crate_mesh, Color(170, 120, 70)),
        Delay::new(1.0),
        DespawnWhenFinished::delay(),
        Transform::from_xyz(-2.6, 0.25, -1.5),
    ));
    commands.spawn((
        Leftover::Kept,
        Mesh3d::new(crate_mesh, Color(120, 90, 60)),
        Delay::new(1.0),
        Transform::from_xyz(-1.8, 0.25, -1.5),
    ));
```

The first is a [sound placed in the world](../audio/volumes-and-places.md#sounds-placed-in-the-world)
that is gone when it has played. The second is a crate that lasts one second (a
[`Delay`](../time.md#delays) is a countdown). The third has the same delay and nothing
that acts on it: it stays.

| Made with | Waits for |
|---|---|
| `DespawnWhenFinished::sound()` | a `SoundEmitter` that is not looped to have played |
| `DespawnWhenFinished::particles()` | an `Emitter` with no particle left and none to come |
| `DespawnWhenFinished::sprite_animation()` | a [`SpriteAnimation`](../2d/sheets-and-tiles.md) with `Repeat::Once` to reach its end |
| `DespawnWhenFinished::delay()` | a `Delay` to run out |

An emitter made with [`Emitter::burst_once`](../particles.md#bursts) removes itself
without this. One with a rate of 0 and no burst waiting counts as over from the start:
do not put `DespawnWhenFinished::particles()` on the shared emitters the `BurstOn…`
reactions use. For a component of your own, implement
[`Finishes`](../reference.md#finishes) (one method, `finished`) and use
`DespawnWhenFinished::<Yours>::new()`.

### Try changing

Each row is one change to `examples/reactions/src/lib.rs`, run with
`./x pc reactions --release --test`.

| Change | What you see | What the checks report |
|---|---|---|
| The pop's `Sound::tone(660, 150, 200)` → `Sound::tone(660, 600, 200)` | The sound's entity goes when the longer tone has ended: in frame 38 instead of 11 | 18 passed, 1 failed: "the one-shot sound removed its entity when it had played" |
| `DespawnWhenFinished::delay(),` taken off the timed crate | Both crates stay | Not run: `despawn_finished` looks only at entities with the component; the check "the crate with a time was gone after its second; the one without stayed" fails |

### Common mistakes

- **`DespawnWhenFinished::particles()` removed the emitter at once**: it had a rate of
  0 and nothing waiting, which is "over".
- **A figure is not removed when its animation ends**: there is no `DespawnWhenFinished`
  for a scene's `AnimationPlayer`, because a player does not know the length of its
  animation without the scene. Use `DespawnWhenFinished::delay()` with a `Delay` of that
  length.
- **Dead things pile up**: that is a rule, the library's
  [`DespawnOnDeath`](../rules/pushes-and-deaths.md#a-sound-a-puff-and-gone).

### Used in

Every example in which `DespawnWhenFinished` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `DespawnWhenFinished` at `examples/playground/src/lib.rs` line 108 | The firecracker's emitter, removed when its last particle is gone |
| [`reactions`](#the-reactions-example) | `DespawnWhenFinished` at `examples/reactions/src/lib.rs` line 426 | A sound and a crate remove themselves |

### What it costs

Console status: **run on a real PlayStation 2**. `DespawnWhenFinished` asks each of
its entities once a frame whether the thing beside it is over. A despawn is a command,
as in any system.

## When reactions run, and what they cost

Reactions run **after the game's `Update`**, with the engine's other work before
places are passed down from parents to children
([the engine's frame](../lifecycle/engine.md#the-engines-work-in-order)), and hear what
was sent up to then. Hits are found later in the frame, once every place is known. So:

```text
frame N    Update              the game swings the blade
           engine, late        the hit area meets the dummy: HitLanded is sent
frame N+1  Update              a system of the game would read HitLanded here
           engine, after it    the reactions read it: the sound starts, the sparks
                               start, the flash is on, the push begins
           drawing             the frame shows the sparks and the white dummy
```

- A hit of one frame is answered in the next: the same frame in which a system of
  yours in `Update` would read the message.
- Animation events are sent by the animation's own work, which runs before the
  reactions in the same pass: a step and its dust are usually in the same frame.
- The library's answers to a push and to a death run right after the engine's, and its
  `DespawnOnDeath` last of all, so a thing's other reactions to its death are not lost
  with it ([When the rules run](../rules.md#when-the-rules-run)).
- A game can put its own systems before or after the engine's work by name
  ([Ordering against the engine](../lifecycle/engine.md#ordering-against-the-engine)).

What they cost:

- A game without a reaction has none of this code: `hello`, `quads` and `rally` are the
  same size with and without the module, within the size guard's margin.
- A kind in use looks, each frame, at whether a message came. For each message it goes
  through that kind's components once: hits × reacting things, both small numbers.
- `FlashOnHit` also looks at each of its components once a frame (is a flash on). The
  library's `KnockOnHit` and `DespawnOnDeath` do the same (is it moving, is it dying), in
  systems that their plugins add.
- Nothing is allocated for a reaction.
- Run on a console, not timed there one by one:
  [console-todo/reactions.md](../../console-todo/reactions.md).

What is not there:

- **A reaction to the library's `Hurt`** (only hits that lowered health). Read the message
  yourself.
- **Sounds with a place** (louder when near). For one, spawn a `SoundEmitter` with
  `DespawnWhenFinished::sound()` from a system that reads the message.

- **A flash for a whole figure with one component in code**: one `FlashOnHit` per mesh.

## Reactions from Blender

Every reaction but the conditions of `HitWhen` on sounds, bursts and flashes can be
set on an object in Blender as a custom property (Object tab → Custom Properties →
New; [the steps](../blender-properties.md#adding-a-custom-property-in-blender)). None
of them is read unless the game registers it while it builds its `App`: a line for
each name, once
([Your own properties](../blender-properties.md#your-own-properties)).

Two kinds of line:

```text
app.property::<T>("Name")             the component is made as the object gets its properties
app.property_in_scene::<T>("Name")    made once every object of the scene exists
```

The second is for the reactions that name something (a sound file, the object with the
emitter) or need the object's meshes
([Properties that name other things](../workflow/copies-and-rules.md#properties-that-name-other-things)). All of
them, with the hits beside them:

From `examples/playground/src/lib.rs`, lines 97-108:

```rust
// Hits, and what answers them.
app.property::<Collider>("Collider")
    .property_in_scene::<Hurtbox>("Hurtbox")
    .property_in_scene::<Hitbox>("Hitbox")
    .property::<HitboxWindow>("HitboxWindow")
    .property_in_scene::<SoundOnHit>("SoundOnHit")
    .property_in_scene::<BurstOnHit>("BurstOnHit")
    .property_in_scene::<FlashOnHit>("FlashOnHit")
    .property_in_scene::<SoundOnEvent>("SoundOnEvent")
    .property_in_scene::<BurstOnEvent>("BurstOnEvent")
    .property_in_scene::<SoundOnEnter>("SoundOnEnter")
    .property::<DespawnWhenFinished<Emitter>>("DespawnWhenFinished")
```

All of them travel the same way, said once here and referred to below:

1. **Export**: Blender writes each custom property into the object's `extras` in the
   glTF file (the exporter needs Include → Custom Properties on).
2. **Build**: `tools/gltf2scene.py` (`properties_of`) writes every property into the
   scene file as a number (a tick box becomes 1 or 0) or text, whether anything knows
   its name or not. A colour, being a list of numbers, is kept as text with spaces
   between.
3. **Load and spawn**: the loader (`crates/bevy_ps2/src/scene.rs`) puts them all in
   the entity's [`Properties`](../reference.md#properties).
4. **The rule**: for `app.property`, `on_properties` in
   `crates/bevy_ps2/src/properties.rs` runs as the entity gets its `Properties` and
   calls the component's `from_property`. For `app.property_in_scene`, `settle` in the
   same file runs once the whole scene is spawned and calls the component's
   `from_scene`. Both functions of each reaction are at the end of
   `crates/bevy_ps2/src/reactions.rs`.

The library's push and its answers to a death are registered by functions of the
library's (`rules::knock::properties(&mut app)`, `rules::death::properties(&mut app)`),
which also describe them for the add-on:
[their properties](../rules/pushes-and-deaths.md#the-knockonhit-knockdrag-hitkind-and-mindamage-properties).
A property of your game's that names a sound finds the file as these do, with
[`Cue::named(world, "sounds/crash")`](../reference.md#cue): it is loaded the first time it
is named and shared after that.

**Not from a property:** which hits a sound, a burst or a flash answers (`HitWhen`:
only `KnockOnHit` reads `HitKind` and `MinDamage`), a sound's pitch spread, group and
priority, a burst's offset, `upright`, `at` and `of`: set those in code.

## The `SoundOnHit`, `HitSoundVolume`, `SoundOnEvent`, `SoundEvent`, `EventSoundVolume`, `SoundOnEnter` and `EnterSoundVolume` properties

### What it does

Each of the three main properties names a sound file, and the object plays it when the
thing happens: when it is hit, at a named event of its animation, when
something enters its collider. The others say how loud, and which event.

### Where to put it in Blender

On the **object** that should sound: the one that is hit; any object of an
animated figure, its root or an object under it (`SoundOnEvent`); the object with the
`Trigger` (`SoundOnEnter`). The
main property is text (String); the volumes are numbers; `SoundEvent` is text.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `SoundOnHit` | text: a sound file of the game's assets, `sounds/clang` or `sounds/clang.wav` | not there: no sound | Played at every hit on the object |
| `HitSoundVolume` | number, 0 to 255 | 255 | How loud `SoundOnHit` plays |
| `SoundOnEvent` | text: a sound file | not there: no sound | Played at the animation event `SoundEvent` names |
| `SoundEvent` | text: the event's name | not there: `SoundOnEvent` gives no component | Which event of the object's animation |
| `EventSoundVolume` | number, 0 to 255 | 255 | How loud `SoundOnEvent` plays |
| `SoundOnEnter` | text: a sound file | not there: no sound | Played each time something begins to overlap the object's collider |
| `EnterSoundVolume` | number, 0 to 255 | 255 | How loud `SoundOnEnter` plays |

### What it becomes in the game

`SoundOnHit = sounds/clang` with `HitSoundVolume = 128` becomes
`SoundOnHit::new(Cue::new(clang).with_volume(128))` on the object's entity, and the
others likewise ([`SoundOnHit`](../reference.md#soundonhit),
[`SoundOnEvent`](../reference.md#soundonevent),
[`SoundOnEnter`](../reference.md#soundonenter)). The file is
`assets/sounds/clang.wav`; it is loaded the first time an object names it and shared
after that.

### Example

The guard, the machine's arm and the doorway of
[`examples/playground`](../blender/playground.md) have one each. The arm, with the events of
its animation beside its sound:

From `examples/playground/make-assets.py`, lines 251-255:

```python
# The two events by which the hit area goes on and off, and one for the sound and the dust.
arm = swinger.node("Arm", (0, 1.5, 0), parent=root, extras={
    "Event.Swing.cut_on": 0.4, "Event.Swing.cut_off": 0.7, "Event.Swing.swish": 0.4,
    "SoundOnEvent": "sounds/swish", "SoundEvent": "swish", "EventSoundVolume": 120,
})
```

### The same from code

The same components, with sounds made in code:

From `examples/reactions/src/lib.rs`, lines 491-495:

```rust
        commands.entity(walker).insert((
            Feet([left, right]),
            SoundOnEvent::new("StepL", step),
            BurstOnEvent::new("StepL", kit.dust, DUST).at(left),
        ));
```

and the two others in
[the front dummy](#the-smallest-working-code) and [the doorway](#a-chime-at-a-doorway).

### What the converter and the loader do

[The common path](#reactions-from-blender), registered with `app.property_in_scene`.
The deciding functions are the three `from_scene` in
`crates/bevy_ps2/src/reactions.rs`; each hands the name to `with_cue`, which queues
the loading: `Cue::named` adds `.wav` if the name has no such ending, asks
`Audio::load_wav`, remembers the answer under the name, and the component is inserted
only if a sound came back.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the guard (a thud at each cut), the machine's arm (a swish at each swing) or the doorway (a chime). That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| Guard: `"SoundOnHit": "sounds/thdu"`, a file that is not there | The game prints `no sound could be loaded from 'sounds/thdu.wav'` once, the guard gets no component, and the game runs on without the sound | 22 passed, 1 failed: "the guard sounded and sparked at every cut, and blinked white for 0.15 seconds" |
| Guard: `"SoundOnHit": 3`, or empty text `""` | No component. For the number The build warns `LVL_Playground: object 'Guard': 'SoundOnHit' should be text, and is 3`. | The same one |
| Guard: `"HitSoundVolume": 400` | 255, the loudest. The build warns `'HitSoundVolume' is 400, outside 0 to 255`. | The same one: it asks for the volume of 160 |
| Guard: `"HitSoundVolume": "loud"` | 255 again: `Properties::number` gives nothing for text. The build warns `'HitSoundVolume' should be a number, and is the text 'loud'`. | The same one |
| Arm: `SoundEvent` taken out | No component: there is nothing to wait for | 22 passed, 1 failed: "each swing swished, and dust flew at the blade's tip: events of the machine's animation" |
| Doorway: `Trigger` taken out | The component is there and never plays: nothing overlaps. The doorway is drawn, a wall of wood that stops nobody | 22 passed, 1 failed: "the doorway chimed once, when it went through" |
| `src/lib.rs`: the line `.property_in_scene::<SoundOnHit>("SoundOnHit")` taken out | No sound: the value stays in the guard's `Properties` and nobody reads it | 22 passed, 1 failed: "the guard sounded and sparked at every cut, and blinked white for 0.15 seconds" |

### Common mistakes

- **Registered with `app.property`**: it does not compile; these implement the rule
  for `property_in_scene`.
- **The path starts at the wrong folder**: it is relative to the game's `assets/`.
- **`SoundOnEvent` on an object of another figure**: it answers the events of the figure
  it is part of, the one whose animation moves it, and no other.
- **The entity that the scene is spawned under lacks `AnimationEvents`**: no event is
  sent ([Animation events](../animation/mixing-and-events.md#animation-events)).

### Used in

Every example in which `"SoundOnHit"`, `"HitSoundVolume"`, `"SoundOnEvent"`,
`"SoundEvent"`, `"EventSoundVolume"`, `"SoundOnEnter"` or `"EnterSoundVolume"` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"SoundOnHit"` at `examples/playground/make-assets.py` line 176; `"HitSoundVolume"` at line 176; `"SoundOnEvent"` at line 254; `"SoundEvent"` at line 254; `"EventSoundVolume"` at line 254; `"SoundOnEnter"` at line 234; `"EnterSoundVolume"` at line 234 | The guard, the crate, the machine's arm and the doorway |

### Limits and messages

- Console status: built for the console, not run on one yet.
- One sound of each kind an object: a second `SoundOnHit` needs a child entity with
  `.of(..)`, in code.
- Pitch spread, group, priority and `HitWhen` are not set from properties.
- Message: `no sound could be loaded from '<file>'`, once for each name.

## The `BurstOnHit`, `HitBurstCount`, `BurstOnEvent`, `BurstEvent` and `EventBurstCount` properties

### What it does

Each of the two main properties names **another object of the same scene**, the one
with the particle emitter, and the object bursts that emitter when the thing happens:
at a hit (from the point of the hit), at a named event
of its animation.

### Where to put it in Blender

On the object that is hit or is animated. The value is text: the name of the
object that has the [`Emitter`](../particles.md#emitters). An emitter does not come
from Blender by itself: the game puts one on that object (a
[kind](../workflow/kinds.md) or a property rule of its own).

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `BurstOnHit` | text: the name of the object with the emitter | not there: no burst | A burst at every hit on the object, from the point of the hit, off the surface |
| `HitBurstCount` | whole number, 0 or more | 8 | Particles a hit |
| `BurstOnEvent` | text: the emitter's object | not there: no burst | A burst at the animation event `BurstEvent` names, where the object is |
| `BurstEvent` | text: the event's name | not there: `BurstOnEvent` gives no component | Which event |
| `EventBurstCount` | whole number, 0 or more | 8 | Particles an event |

### What it becomes in the game

`BurstOnHit = Sparks` with `HitBurstCount = 12` becomes `BurstOnHit::new(sparks, 12)`,
where `sparks` is the entity of the object called `Sparks`
([`BurstOnHit`](../reference.md#burstonhit),
[`BurstOnEvent`](../reference.md#burstonevent)).

### Example

The empty at the tip of the blade of [`examples/playground`](../blender/playground.md), and
the emitter's object that it names. `Puff` is the example's own property, which makes the
[`Emitter`](../particles.md#emitters):

From `examples/playground/make-assets.py`, lines 261-262:

```python
swinger.node("Tip", (0, 0, -1.35), parent=arm, extras={"BurstOnEvent": "Dust", "BurstEvent": "swish", "EventBurstCount": 3})
swinger.node("Dust", (0, 0, 0), parent=root, extras={"Puff": [0.8, 0.7, 0.5]})
```

### The same from code

From `examples/reactions/src/lib.rs`, lines 299-303:

```rust
            (
                SoundOnHit::new(Cue::new(thud).with_pitch_spread(0.15)),
                BurstOnHit::new(sparks, SPARKS),
                FlashOnHit::new(WHITE, FLASH),
            ),
```

where `sparks` is [the emitter's entity](#sparks-from-the-point-of-the-hit).

### What the converter and the loader do

[The common path](#reactions-from-blender), registered with `app.property_in_scene`,
because the other object must exist before it can be named. The two `from_scene` in
`crates/bevy_ps2/src/reactions.rs` look the name up with `InScene::named`
(`crates/bevy_ps2/src/properties.rs`) and read the count with `burst_count`.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the guard (sparks at each cut) or the empty `Tip` at the end of the blade (dust at each swing). That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| Guard: `"BurstOnHit": "Sparcs"`, a name no object has | No component. The build warns, and the game prints `BurstOnHit: there is no object called 'Sparcs'` | 22 passed, 1 failed: "the guard sounded and sparked at every cut, and blinked white for 0.15 seconds" |
| Guard: `"BurstOnHit": 3` | No component. The build warns `'BurstOnHit' should be text, and is 3`. | The same one |
| Guard: `"BurstOnHit": "GuardPost"`, an empty without an emitter | The component is there; each hit finds no emitter and nothing bursts, without a word | The same one |
| Guard: `"HitBurstCount": 0` | Nothing bursts | The same one |
| Guard: `"HitBurstCount": -3` | 0 as well. The build warns `'HitBurstCount' is -3, outside 0 to 10000`. | The same one |
| Guard: `"HitBurstCount": 6.7` | 6: the fraction is dropped. The build warns `'HitBurstCount' should be a whole number, and is 6.7`. | All 23 pass |
| Tip: `BurstEvent` taken out | No component | 22 passed, 1 failed: "each swing swished, and dust flew at the blade's tip: events of the machine's animation" |
| Tip: `"BurstOnEvent": "Sparks"`, an object of the level, while `Tip` is in the prop's file | Not found: a name is looked up in the object's own file. The build warns, and the game prints `BurstOnEvent: there is no object called 'Sparks'` | The same one |

### Common mistakes

- **Nothing bursts although the name is right**: the named object has no `Emitter`
  yet, or its emitter has a rate and is `local`; see
  [the code side](#sparks-from-the-point-of-the-hit).
- **The dust of a step starts in the wrong place**: it starts at the object that has the
  property. Put the property on the foot, or on an empty there; any object of the figure
  hears its events.
- **Registered with `app.property`**: it does not compile; these need
  `property_in_scene`.

### Used in

Every example in which `"BurstOnHit"`, `"HitBurstCount"`, `"BurstOnEvent"`, `"BurstEvent"`
or `"EventBurstCount"` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"BurstOnHit"` at `examples/playground/make-assets.py` line 177; `"HitBurstCount"` at line 177; `"BurstOnEvent"` at line 261; `"BurstEvent"` at line 261; `"EventBurstCount"` at line 261 | The guard's sparks and the dust at the blade's tip |

### Limits and messages

- Console status: built for the console, not run on one yet.
- Not from a property: `upright`, `at`, `of`, `HitWhen`.
- Message: `<Property>: there is no object called '<name>'`.

## The `FlashOnHit` and `FlashSeconds` properties

### What it does

The object blinks in a colour for a moment each time it is hit, all of it: every mesh
of the object and of the objects under it.

### Where to put it in Blender

On the object that is hit (the one whose entity gets the collider). `FlashOnHit` is a
colour: in Blender a property of type Float Array with three numbers and the subtype
Colour, or text with three numbers. `FlashSeconds` is a number.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `FlashOnHit` | a colour: three numbers from 0 to 1 (red, green, blue); a fourth is ignored | not there: no flash | The colour the object shows at a hit |
| `FlashSeconds` | number, seconds | 0.1 | How long; whole frames, at least one |

### What it becomes in the game

`FlashOnHit = 1, 0, 0` with `FlashSeconds = 0.25` becomes
`FlashOnHit::new(Color(255, 0, 0), 0.25).of(object)` on **each entity with a mesh** at
or under the object: all of them flash at a hit on the object
([`FlashOnHit`](../reference.md#flashonhit)). In code that is one component a mesh, by
hand; the property does the walk for you.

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

![The guard blinks white, and sparks fly from its head](../images/playground/game.png)
*The moment of a cut: `FlashOnHit` and `BurstOnHit`.*

### The same from code

One flash on the mesh's own entity, and one on a second mesh that names the first:

From `examples/reactions/src/lib.rs`, lines 313-319:

```rust
    commands.spawn((
        Hat,
        Mesh3d::new(hat, Color(60, 60, 70)),
        FlashOnHit::new(WHITE, FLASH).of(front),
        Transform::from_xyz(0.0, DUMMY_RADIUS + 0.06, 0.0),
        ChildOf(front),
    ));
```

### What the converter and the loader do

[The common path](#reactions-from-blender), registered with `app.property_in_scene`,
because the object's meshes must exist. `FlashOnHit::from_scene` in
`crates/bevy_ps2/src/reactions.rs` reads the colour with `Value::color`
(`crates/bevy_ps2/src/fields.rs`), then walks from the object down through its
children and inserts a `FlashOnHit` naming the object on every entity that has a
`Mesh3d`.

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
the guard, who blinks white for 0.15 seconds, 9 frames of 1/60. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"FlashOnHit": 1.0`, or `"white"` | No flash: a colour is three numbers. The build warns `'FlashOnHit' should be 3 numbers, and is the text 'white'`. | 22 passed, 1 failed: "the guard sounded and sparked at every cut, and blinked white for 0.15 seconds" |
| `"FlashOnHit": [1.0, 1.0, 1.0, 0.2]` | The fourth number (opacity) is left out | All 23 pass |
| `FlashSeconds` taken out, or text | 0.1 s: 6 white frames a cut, 78 for the 13 cuts instead of 117 | 22 passed, 1 failed: "the guard sounded and sparked at every cut, and blinked white for 0.15 seconds" |
| `"FlashSeconds": 0` | One white frame a cut: the colour is put back at the next frame's pass | The same one |

On an empty with no mesh under it there is nothing to paint. On a parent of several mesh
objects every one of them blinks: the guard's head turns white with the guard.

### Common mistakes

- **Values from 0 to 255**: the numbers are from 0 to 1. Larger ones are cut to full.
- **The property on a mesh object, the collider on its parent**: the flash answers hits
  on the object that has the property. Put it where the collider is.
- **A sprite or a quad from a scene does not blink**: the property looks for `Mesh3d`
  only. (In code, `FlashOnHit` also tints a `Sprite` or a `Quad`.)

### Used in

Every example in which `"FlashOnHit"` or `"FlashSeconds"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"FlashOnHit"` at `examples/playground/make-assets.py` line 178; `"FlashSeconds"` at line 178 | White for 0.15 seconds on the guard, head and all |

### Limits and messages

- Console status: built for the console, not run on one yet.
- `HitWhen` is not set from a property: the flash answers every hit.
- Meshes spawned under the object later (a model that arrives afterwards) are not
  found: the walk happens once, when the scene is settled.
- It prints nothing.

## The `DespawnWhenFinished` property

### What it does

A switch: the object is removed once the one-shot thing on it is over.

### Where to put it in Blender

On an object whose entity the game gives a particle emitter, a sound emitter, a sprite
animation or a `Delay`. A tick box, or any value that is not "off".

### Value and default

| | |
|---|---|
| Value | On: a ticked box, a number that is not 0, or any text except `off`, `no`, `false`, `0` and empty text |
| Default | Not there: the object stays |

### What it becomes in the game

`DespawnWhenFinished::<T>::new()` on the object's entity, where `T` is the type the
game named when it registered the property
([`DespawnWhenFinished`](../reference.md#despawnwhenfinished)):

```text
app.property::<DespawnWhenFinished<Emitter>>("DespawnWhenFinished")
```

With `Emitter` it waits for the particles; register it with `SoundEmitter`,
`SpriteAnimation` or `Delay` in place of `Emitter` for the others.

### Example

From the level of [`examples/playground`](../blender/playground.md); `Puff` and `PuffNow` are
the example's own and make the emitter:

From `examples/playground/make-assets.py`, lines 201-202:

```python
# This one throws 24 at once and is removed when the last of them is gone.
level.node("Firecracker", (-5, 0.3, 1), extras={"Puff": [1.0, 0.4, 0.3], "PuffNow": 24, "DespawnWhenFinished": True})
```

### The same from code

From `examples/reactions/src/lib.rs`, lines 429-435:

```rust
    commands.spawn((
        Leftover::Timed,
        Mesh3d::new(crate_mesh, Color(170, 120, 70)),
        Delay::new(1.0),
        DespawnWhenFinished::delay(),
        Transform::from_xyz(-2.6, 0.25, -1.5),
    ));
```

### What the converter and the loader do

[The common path](#reactions-from-blender), registered with `app.property`.
`DespawnWhenFinished::from_property` in `crates/bevy_ps2/src/reactions.rs` asks
`Value::is_on` (`crates/bevy_ps2/src/scene.rs`).

### Try changing

Each row is a change in `examples/playground/make-assets.py` to
`Firecracker`, an emitter that throws 24 particles at once, or the crate. That script and
`./x pc playground --test` (23 checks, all passing unchanged) were run after each, on a PC.

| Change | What you see | What the checks report |
|---|---|---|
| `"DespawnWhenFinished": False` | No component: the object stays | 22 passed, 1 failed: "the firecracker was removed once its particles were gone" |
| `"DespawnWhenFinished": "yes"` | On: any text but `off`, `no`, `false`, `0`. The build warns `'DespawnWhenFinished' should be on or off, and is the text 'yes'`. | All 23 pass |
| The crate: `"DespawnWhenFinished": True` added | Nothing: the crate has no emitter, and the job asks only entities that have both | All 23 pass |
| `PuffNow` taken out: an emitter at rest, with nothing waiting | Removed in the first frames: such an emitter counts as over | The same one as in the first row: it asks when the object went |
| `src/lib.rs`: registered a second time, for `Delay` | Both components on every such object. Each waits for its own thing, and the first to be over removes the object | All 23 pass |

### Common mistakes

- **One name, one type**: the property does not say what it waits for; the line that
  registers it does. For two kinds of thing, register two names.
- **A looped sound**: never over, never removed.

### Used in

Every example in which `"DespawnWhenFinished"` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"DespawnWhenFinished"` at `examples/playground/make-assets.py` line 202 | The firecracker |

### Limits and messages

- Console status: built for the console, not run on one yet.
- It prints nothing.

## The `reactions` example

### What it shows

Everything on this page in one yard, with no system of the game that plays a sound,
starts a particle or despawns anything. The game spawns things with what they should
do, swings a blade, fires two muzzles and moves a walker.

![The yard of the reactions example at the blade's third cut](../images/examples/reactions.png)
*Frame 153 of the scripted run: the blade's third cut has just landed.*

- **The blade** (middle): an arm the game turns, with a hit area that rings for every
  hit it lands. In its arc stand the *front* dummy (thud, sparks, a white blink, its
  hat blinking with it; the third cut kills it: a groan, smoke, gone half a second
  later) and the *fussy* dummy (the same reactions, each with a condition, so only the
  ball of fire sets them off).
- **The lane** (right): a ball from a muzzle hits a dummy that is pushed half a metre.
- **The walker** (near): a figure whose "Walk" animation has the events `StepL` and
  `StepR`; each plays a step and puffs dust at that foot. On its way it passes a post
  with a trigger round it, which chimes.
- **What removes itself** (left): a sound at a place and a crate with a `Delay`, each
  with `DespawnWhenFinished`; a second crate without it stays.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc reactions --run` |
| In a browser | `./x web reactions --run` |
| On a console | `./x ps2 reactions --release --run` |
| Its checks | `./x pc reactions --test`, `./x web reactions --test`, `./x ps2 reactions --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| □ | C | The blade swings |
| ✕ | Space | Both muzzles fire |

The walker walks by itself. In a test and on a console a script swings on frames 30,
90 and 150 and fires the lane's ball on frame 40 and the ball of fire on frame 180;
the checks run on frame 270, and the buttons are yours from then on. In the PC's window
and on the web page they are yours from the start; F1 (or "Play by itself" on the page)
starts the script. The keys are the fixed ones of
[Keyboard and mouse](../input.md#keyboard-and-mouse).

### Its assets

One file, `assets/characters/CH_Walker.glb`, written by `make-assets.py` as a small
rig made in Blender would be exported: a body, two legs that swing, and an empty at
each sole (`FootL`, `FootR`: where the dust starts). Its one animation, "Walk", is 0.6
seconds long and has two events, written as custom properties of the left leg the way
Blender exports them:

From `examples/reactions/make-assets.py`, line 30:

```python
EVENTS = {"Event.Walk.StepL": 0.16, "Event.Walk.StepR": 0.46}
```

To change it, edit the script and run `python3 examples/reactions/make-assets.py`; the
build converts the file. The sounds are made in code (`Sound::noise`, `Sound::tone`),
and so are the dummies, the blade and the emitters.

### A tour of the source

`examples/reactions/src/lib.rs`, in reading order.

**The app.** A frame clock at 60 a second, so the same frame numbers on every machine;
one start-up system; four systems in `Update`, in a chain; the checks in `First`:

From `examples/reactions/src/lib.rs`, lines 204-221:

```rust
    .add_plugins(Ps2Plugin)
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .add_systems(Startup, setup)
    .add_systems(Update, (shoe, act, record, hud).chain())
    .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, bevy_ps2::draw_hit_areas);
    }
```

Nothing is registered for the reactions: each component brings its own work in when
it is first used.

**`setup`** makes the sounds, the four emitters
([quoted above](#sparks-from-the-point-of-the-hit)), the three dummies
([front](#the-smallest-working-code), [fussy](#only-some-hits-hitwhen),
[pushed](../rules/pushes-and-deaths.md#the-smallest-working-code)), the arm with its blade, two muzzles, the
walker, the post and the three leftovers. Every reaction of the example is in this one
function, except the walker's.

**`shoe`** runs once the walker's scene exists (`Added<AnimationPlayer>`): it starts
the walk and gives each step its sound and dust
([quoted above](#footsteps-the-smallest-working-code)). It must wait because the feet
are objects of the scene and have no entities before.

**`act`** is all the game does each frame: it turns the arm and switches the blade's
hit area on for the ten frames of a swing, puts a `Launch` on a muzzle to fire it, and
moves the walker along:

From `examples/reactions/src/lib.rs`, lines 536-545:

```rust
    for (muzzle, &Muzzle(damage)) in &muzzles {
        let at = if damage == BALL { LANE_AT } else { FIRE_AT };
        if fire || (scripted && stats.frame == at) {
            let round = Projectile::new(Vec3::ZERO, damage)
                .with_radius(0.12)
                .with_filter(HitFilter::mask(DUMMY))
                .with_life(2.0);
            commands.entity(muzzle).insert(Launch::new(round, 30.0));
        }
    }
```

Swinging and firing are [Hits](../hits.md); nothing here mentions a sound or a spark.

**`record`** only watches, for the screen and the checks: it reads the same messages
the reactions read, the counters the components keep (`played`, `bursts`, `flashes`),
who is white, and where each new particle started:

From `examples/reactions/src/lib.rs`, lines 620-624:

```rust
    for (effect, emitter) in &effects {
        let which = *effect as usize;
        // A particle that has lived one frame of at least 0.4 s: under a twentieth.
        for particle in emitter.particles().iter().filter(|p| p.age < 0.05) {
            let from = expected[which]
```

A game needs none of it. It is a good pattern for a test of your own, though: the
counters are public so that a check can ask "did it play?".

**`hud`** writes one line of text ten times a second. **`checks`** runs once, on frame
270.

### What it checks

19 checks (`./x pc reactions --test`); the program prints each with `ok` or `FAIL`:

- the blade hit both dummies in its arc once a swing, and the ball its dummy once
- the front dummy thudded, sparked and blinked at each of its three hits
- each flash began the frame after the hit was read and lasted an eighth of a second
- the hat, another entity, blinked with it
- every spark started at the point of its hit and flew off the surface
- the third hit killed it: one groan, one puff of smoke where it stood
- it was gone half a second after it died, and not before
- the fussy dummy answered none of the blade's three cuts
- and all three reactions answered the ball of fire, once
- the blade rang for each of the six hits it landed, and not for the balls'
- the ball's knock of 4 pushed its dummy half a metre on, and it came to rest
- nothing pushed the dummies that have no knock on them
- every step of the walk played its sound and puffed its dust, left and right
- the dust started at the foot that stepped
- the post chimed once, when the walker came by
- a sound was heard whenever a reaction said it played one
- the one-shot sound removed its entity when it had played
- the crate with a time was gone after its second; the one without stayed
- something was drawn

What they prove:

- The first: the yard is as the other checks assume (eight hits in all).
- The next four: each hit reaction answers every hit once; the flash is on for 8
  frames and the old colour comes back; `of` works; a burst starts at the hit's point
  (within 25 cm) and every spark's velocity points off the surface.
- "the third hit killed it ..." and "it was gone ...": the reactions to a death happen
  once, the smoke where it stood, and the despawn comes 30 frames later, after them.
- The two about the fussy dummy: `HitWhen` holds a reaction back by kind and by amount,
  and lets it through when both fit.
- "the blade rang ...": `as_attacker` hears the hits an entity lands and no others.
- The two about the push: a knock of 4 with a drag of 8 carries half a metre, in the
  direction of the hit only, and ends at rest; things without `KnockOnHit` do not move.
- The three about the walker and the post: an event's reactions run once an event, for
  the entity itself and for a child that names it; `at` starts the dust at the foot;
  a trigger's sound plays once for one entry.
- "a sound was heard ...": the counters do not lie. A voice was busy whenever a counter
  rose, and at least two sounded at once.
- The two about leftovers: `DespawnWhenFinished` removes a sound when it has played
  (frames 9 to 16) and a `Delay` when it is up (frames 60 to 63), and nothing else.

### Ideas to change

The tables above have more: [hits](#try-changing), [the push](../rules/pushes-and-deaths.md#try-changing),
[events and triggers](#try-changing-1), [deaths](../rules/pushes-and-deaths.md#try-changing-1), [leftovers](#try-changing-2).

| Change | What happens |
|---|---|
| A flash in red: `FlashOnHit::new(WHITE, FLASH),` on the front dummy → `FlashOnHit::new(Color(255, 0, 0), FLASH),` | The dummy blinks red, its hat still white. Not run: `flash_on_hit` paints the component's own colour; the checks "each flash began the frame after the hit was read and lasted an eighth of a second" and "the hat, another entity, blinked with it" count white frames and fail |
| Smoke that starts higher: `.with_offset(Vec3::Y * 0.2)` → `.with_offset(Vec3::Y * 1.0)` | The puff starts a metre over the dead dummy. Not run: `burst_on_death` adds the offset to the entity's place; the check "the third hit killed it: one groan, one puff of smoke where it stood" looks within 25 cm of 0.2 m up and fails |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 453 |
| [Hit queries: shots and swings](../aim.md#hit-queries-shots-and-swings) | `HitFilter` at `src/lib.rs` line 362 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 476; `.animation` at line 480 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 480 |
| [Bone names](../animation/bones.md#bone-names) | `.entity_named` at `src/lib.rs` line 485 |
| [Animation events](../animation/mixing-and-events.md#animation-events) | `AnimationEvents` at `src/lib.rs` line 397; `AnimationEvent` at line 563 |
| [The `Event.<animation>.<name>` property](../animation/mixing-and-events.md#the-eventanimationname-property) | `"Event.` at `make-assets.py` line 30 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Walker.glb` |
| [Sound effects](../audio.md#sound-effects) | `Audio` at `src/lib.rs` line 244; `Sound` at line 253; `SoundId` at line 461 |
| [Sounds placed in the world](../audio/volumes-and-places.md#sounds-placed-in-the-world) | `SoundEmitter` at `src/lib.rs` line 425 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 204 |
| [Born of a hit: a rocket](../blast/born-of-a-hit.md#born-of-a-hit-a-rocket) | `Projectile` at `src/lib.rs` line 539 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 242 |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Walker.glb` |
| [Colliders and layers](../collision/colliders-and-triggers.md#colliders-and-layers) | `Collider` at `src/lib.rs` line 291; `.with_layers` at line 291; `OverlapStarted` at line 564 |
| [Trigger zones](../collision/colliders-and-triggers.md#trigger-zones) | `.as_trigger` at `src/lib.rs` line 415; `OverlapStarted` at line 564 |
| [Debugging tools](../debugging.md#debugging-tools) | `DebugPlugin` at `src/lib.rs` line 219 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 508 |
| [Display options: PAL, NTSC and 16:9](../display.md#display-options-pal-ntsc-and-169) | `DisplaySettings` at `src/lib.rs` line 199; `Region` at line 200 |
| [A clock that steps one TV frame](../display.md#a-clock-that-steps-one-tv-frame) | `Clock::Frame` at `src/lib.rs` line 201 |
| [A hit area on a blade](hit-areas.md#a-hit-area-on-a-blade) | `Hitbox` at `src/lib.rs` line 361 |
| [Projectiles](projectiles.md#projectiles) | `Projectile` at `src/lib.rs` line 539; `Magazine` at line 382 |
| [Reactions to a hit](#reactions-to-a-hit) | `SoundOnHit` at `src/lib.rs` line 300; `BurstOnHit` at line 301; `FlashOnHit` at line 302; `HitWhen` at line 328; `Cue` at line 300 |
| [Reactions to an animation event and to a trigger](#reactions-to-an-animation-event-and-to-a-trigger) | `SoundOnEvent` at `src/lib.rs` line 493; `BurstOnEvent` at line 494; `SoundOnEnter` at line 416 |
| [Things that remove themselves](#things-that-remove-themselves) | `DespawnWhenFinished` at `src/lib.rs` line 426 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 509; `GamepadButton` at line 518 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 516 |
| [Setup and teardown of one object](../lifecycle/objects.md) | `Added` at `src/lib.rs` line 476 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 248; `Camera3d` at line 444 |
| [Emitters](../particles.md#emitters) | `Emitter` at `src/lib.rs` line 226; `Spread` at line 230 |
| [Health and damage](../rules/health.md#health-and-damage) | `Health` at `src/lib.rs` line 295; `Damage` at line 65; `Died` at line 162; `HitLanded` at line 161 |
| [A push: `KnockOnHit`](../rules/pushes-and-deaths.md#a-push-knockonhit) | `KnockOnHit` at `src/lib.rs` line 341; `.with_knock` at line 66 |
| [A sound, a puff, and gone](../rules/pushes-and-deaths.md#a-sound-a-puff-and-gone) | `SoundOnDeath` at `src/lib.rs` line 305; `BurstOnDeath` at line 306; `DespawnOnDeath` at line 307 |
| [Kinds of damage, and resistance](../rules/sides-and-kinds.md#kinds-of-damage-and-resistance) | `.of_kind` at `src/lib.rs` line 67 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 746 |
| [Timers, delays and cooldowns](../time.md#timers-delays-and-cooldowns) | `Delay` at `src/lib.rs` line 432 |

- **Engine types:** [`AnimationEvent`](../reference.md#animationevent),
  [`AnimationEvents`](../reference.md#animationevents),
  [`AnimationPlayer`](../reference.md#animationplayer), [`Audio`](../reference.md#audio),
  [`BurstOnEvent`](../reference.md#burstonevent), [`BurstOnHit`](../reference.md#burstonhit),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Clock`](../reference.md#clock), [`Collider`](../reference.md#collider),
  [`Color`](../reference.md#color), [`Cue`](../reference.md#cue),
  [`Damage`](../reference.md#damage), [`DebugPlugin`](../reference.md#debugplugin),
  [`Delay`](../reference.md#delay), [`DespawnOnDeath`](../rules-reference.md#despawnondeath),
  [`DespawnWhenFinished`](../reference.md#despawnwhenfinished), [`Died`](../rules-reference.md#died),
  [`Display`](../reference.md#display), [`DisplaySettings`](../reference.md#displaysettings),
  [`Emitter`](../reference.md#emitter), [`FlashOnHit`](../reference.md#flashonhit),
  [`FrameStats`](../reference.md#framestats), [`Health`](../rules-reference.md#health),
  [`HitFilter`](../reference.md#hitfilter), [`HitLanded`](../reference.md#hitlanded),
  [`HitWhen`](../reference.md#hitwhen), [`Hitbox`](../reference.md#hitbox),
  [`KnockOnHit`](../rules-reference.md#knockonhit), [`Launch`](../reference.md#launch),
  [`Magazine`](../reference.md#magazine), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`OverlapStarted`](../reference.md#overlapstarted),
  [`Projectile`](../reference.md#projectile), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Region`](../reference.md#region), [`Scenes`](../reference.md#scenes),
  [`Sound`](../reference.md#sound), [`SoundEmitter`](../reference.md#soundemitter),
  [`SoundId`](../reference.md#soundid), [`SoundOnDeath`](../rules-reference.md#soundondeath),
  [`SoundOnEnter`](../reference.md#soundonenter),
  [`SoundOnEvent`](../reference.md#soundonevent), [`SoundOnHit`](../reference.md#soundonhit),
  [`Spread`](../reference.md#spread), [`Text`](../reference.md#text). Crates: `ps2-rt`,
  `bevy_ps2`.

### Console status

Its 19 checks passed on a real PlayStation 2 (a PAL console, which put out 60 Hz) on 27
December 2026: at most 5 voices at once, and the one-shot sound's entity was gone at frame
14. What is still to be looked at there is in
[console-todo/reactions.md](../../console-todo/reactions.md).

### Files

`examples/reactions/src/lib.rs` (906 lines), `examples/reactions/make-assets.py` and
`assets/characters/CH_Walker.glb`. [The examples' gallery](../gallery.md) runs it in a
web page, with its code beside it.

## Related chapters

- [Hits](../hits.md): hit areas, health, damage and projectiles, which send what the
  reactions answer.
- [Blasts](../blast.md): damage over an area; every target of a blast gets the same
  `HitLanded`, so its reactions answer.
- [Sound and music](../audio.md) and [Particles](../particles.md): the sounds and the
  emitters themselves.
- [Animation events](../animation/mixing-and-events.md#animation-events) and
  [Trigger zones](../collision/colliders-and-triggers.md#trigger-zones): what
  `SoundOnEvent`, `BurstOnEvent` and `SoundOnEnter` listen to.
- [Messages](../lifecycle/messages.md): reading `HitLanded`, `Hurt` and `Died` in a
  system of your own when a reaction is not enough.
