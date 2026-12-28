# Colliders, layers and trigger zones

Level collision is the ground and the walls. Colliders are the things in it that meet
each other: a player and a coin, a crowd, a door. This page covers colliders and their
layers, trigger zones drawn in Blender, the `Trigger`, `Collider`, `Layers` and `Mask` properties,
and the `bumps` example that uses them all.

## Colliders and layers

The level stands still. For things that move and must notice each other (a player and
a coin, a blade and an enemy) there is the [`Collider`](../reference.md#collider): a ball
or a box on an entity. Once a frame the engine finds every pair that overlaps. A
collider stops nothing: the game decides what a touch means.

### The smallest working code

`examples/bumps` gives each kind of thing one bit:

From `examples/bumps/src/lib.rs`, lines 62-67:

```rust
/// What a collider is, one bit each: the `layers` and `mask` of [`Collider`].
const PLAYER: u16 = 1;
const COIN: u16 = 2;
/// The two triggers in the scene file say `Layers` = 4 themselves.
const ZONE: u16 = 4;
const CROWD: u16 = 8;
```

puts a ball on the player and on every coin:

From `examples/bumps/src/lib.rs`, lines 353-377:

```rust
    commands
        .spawn((
            Player,
            character,
            Collider::sphere(character.radius)
                .with_offset(Vec3::Y * character.waist)
                .with_layers(PLAYER, COIN | ZONE),
            Transform::from_translation(start),
        ))
        // ...
    // Coins are on a layer of their own and notice nothing: only the player's mask
    // makes pairs with them.
    let coin = meshes.add(Mesh::cube(0.4));
    for at in COINS {
        commands.spawn((
            Coin,
            Collider::sphere(0.4).with_layers(COIN, 0),
            Mesh3d::new(coin, Color(250, 230, 90)),
            Rotate { speed: 3.0 },
            Transform::from_translation(at),
        ));
    }
```

and takes every coin that touches the player:

From `examples/bumps/src/lib.rs`, lines 543-549:

```rust
    // The list: what touches the player right now.
    for other in overlaps.touching(player) {
        if coins.contains(other) {
            commands.entity(other).despawn();
            story.coins += 1;
        }
    }
```

- `Collider::sphere(radius)` is a ball; `Collider::cuboid(half)` a box reaching `half`
  each way from its middle. The entity needs a `Transform`.
- `.with_offset` moves the shape from the entity's own place: the player's entity is
  at its feet, the ball at its waist.
- `.with_layers(layers, mask)` says what it **is** (`layers`) and what it **notices**
  (`mask`). Two colliders make a pair when either one's mask has a bit of the other's
  layers. The player is `PLAYER` and notices coins and zones; a coin is `COIN` and
  notices nothing, and still pairs with the player because the player notices it.
- `overlaps` is the resource [`Overlaps`](../reference.md#overlaps) (`Res<Overlaps>` in the
  system's arguments). `touching(entity)` goes through everything that overlaps that
  entity's collider now.

Left alone, layers and mask are both 1: everything notices everything, which is fine
for a handful. Give things layers as soon as there are many: twenty coins that all
notice each other are 190 pairs to look at, and none of them matters.

### Hearing when a touch begins and ends

The list says what touches now. Two Bevy messages say when it changes:
[`OverlapStarted`](../reference.md#overlapstarted) and
[`OverlapEnded`](../reference.md#overlapended), each with the two entities `a` and `b`.
`bumps` counts the pairs that ended because a coin was despawned:

From `examples/bumps/src/lib.rs`, lines 523-533:

```rust
    for &OverlapEnded { a, b } in ended.read() {
        // ...
        // A coin that was taken is gone by now: its entity cannot be asked anything.
        if a == player || b == player {
            story.coins_ended +=
                (commands.get_entity(a).is_err() || commands.get_entity(b).is_err()) as u32;
        }
    }
```

`ended` is a `MessageReader<OverlapEnded>` among the system's arguments. Reading
`OverlapStarted` is shown under [Trigger zones](#trigger-zones).

### When it runs

```text
Update            your systems move things, and read last frame's list and messages
after Update      transforms are passed down to children
then              the engine finds this frame's pairs and writes the messages
then              the frame is drawn
```

So a system in `Update` sees where things were when the last frame ended: one frame
late, which nobody notices. A system that must know in the same frame goes into `PostUpdate`
with `.after(Ps2Systems::LateJobs)` ([`Ps2Systems`](../reference.md#ps2systems)). The pass is only part of a game that has spawned a
`Collider`.

Things to know:

- A box stays in line with the world's axes. On a turned entity it is the box around
  the turned one. The entity's scale grows the shape; a ball grows with the largest of
  the three scales.
- Here touching counts as overlapping (for the level's `overlap_ball` it does not).
- `OverlapEnded` also comes when one of the two is despawned or loses its `Collider`,
  so an entity it names may be gone.
- To keep the player out of a crate, make the crate part of the level's collision; a
  collider will only tell you that the two overlap.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Collider::sphere(radius)`, `Collider::cuboid(half)` | | A ball; a box reaching `half` each way from its middle |
| `offset` (`.with_offset`) | zero | The shape's middle, from the entity's own place |
| `layers` (`.with_layers`) | 1 | What this is: one bit per kind of thing, sixteen kinds |
| `mask` (`.with_layers`) | 1 | What this notices |
| `trigger` (`.as_trigger()`) | `false` | A volume to be in, not a thing ([Trigger zones](#trigger-zones)) |
| `overlaps.touching(entity)` | | Everything that overlaps the entity |
| `overlaps.touch(a, b)` | | Whether these two overlap |
| `overlaps.pairs()` | | Every pair, each once |
| `overlaps.set_capacity(pairs)` | 256 | How many pairs the list holds; set at startup |
| `overlaps.dropped()` | | How many pairs did not fit last frame |
| `collider.touches(&at, &other, &other_at)` | | Would these two overlap at these places? Outside the once-a-frame pass; layers are not looked at |

### Try changing

Edits to `examples/bumps/src/lib.rs`; `git checkout examples/bumps` puts it back.

| Change | What you see | What the checks report |
|---|---|---|
| The player no longer notices zones: `.with_layers(PLAYER, COIN \| ZONE)` becomes `.with_layers(PLAYER, COIN)` | The player walks up to the shut door and stays there: the plate is never noticed. One coin is taken, the text says DOOR SHUT and HIDDEN (picture below) | 11 passed, 8 failed: "walking onto the plate and off it sends one message each", "a message about a trigger names the trigger first", "the plate opened the door as the player reached it, and it is shut again", "the finish trigger was reached", "the three coins were taken by touching them", "the list of pairs holds the player in the finish, trigger first", "the camera came forward for the wall and never looked through one", "the ramp was walked up and the gap jumped" |
| Coins with the default layers: `Collider::sphere(0.4).with_layers(COIN, 0)` becomes `Collider::sphere(0.4)` | Nothing changes: the coins are taken as before. A coin's mask is now 1, which is the player's layer, so the pair is made from the coin's side | All 19 checks still pass. (With many coins they would also notice each other: that is what `COIN, 0` saves) |
| A list of two pairs: add `mut overlaps: ResMut<Overlaps>,` to `setup`'s arguments and `overlaps.set_capacity(2);` as its first line | Nothing on screen: the walk never has more than two pairs at once. Then the crowd arrives with its 25 pairs: the list keeps two and leaves the rest out | 18 passed, 1 failed: "the crowd touches itself but not the player" (it also asks that `overlaps.dropped()` is 0). Which pairs are left out is not defined: in this run the player's pair with the finish was kept |
| The crowd notices nothing: `shape.with_layers(CROWD, CROWD)` becomes `shape.with_layers(CROWD, 0)` | Nothing on screen (the crowd has no meshes). The crowd's members no longer pair with each other | All 19 checks still pass. The program prints "1 pairs, 0 dropped" instead of "25 pairs": only the player in the finish is left |
| Two triggers on each other | Never a pair, whatever their layers | Decided in `overlaps` (`crates/bevy_ps2/src/collide.rs`): `!(a.trigger && b.trigger)` |
| A box collider on an entity turned 45° | The box does not turn: it becomes the larger upright box around the turned one | Decided in `Solid::new` (the same file) |

![The yellow player stands before a shut red door in a brown wall; the text says COINS 1/3, DOOR SHUT, HIDDEN](../images/collision/bumps-no-zone.png)
*Frame 150 with `ZONE` taken out of the player's mask: the plate is under the player's
feet and nothing hears of it.*

### Common mistakes

- **Nothing ever touches**: neither one's mask has a bit of the other's layers; or the
  entity has no `Transform`; or the shape is at the feet and the other thing is at
  head height (use `.with_offset`).
- **The touch is seen a frame late**: in `Update` it always is ([When it runs](#when-it-runs)).
  Do not despawn something and expect the list to know it in the same frame.
- **`overlaps.dropped()` is not 0, and pairs start and end at random**: more than 256
  pairs. Use layers so that fewer things notice each other, or `set_capacity` at
  startup.
- **The player walks through a crate with a collider**: colliders do not stop anything.
- **A long thin box on a turned entity touches too much**: boxes stay in line with the
  world. Use a ball, or several small boxes.

### Used in

Every example in which `Collider`, `Overlaps`, `.with_layers`, `OverlapStarted` or
`OverlapEnded` is found (looked for by `tools/doc-page.py index` in every example's code,
asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`blast`](../blast/example.md#the-blast-example) | `Collider` at `examples/blast/src/lib.rs` line 275; `.with_layers` at line 275 | A ball on each dummy, on the layer the blasts look for |
| [`bumps`](#the-bumps-example) | `Collider` at `examples/bumps/src/lib.rs` line 357; `Overlaps` at line 491; `.with_layers` at line 359; `OverlapStarted` at line 492; `OverlapEnded` at line 493 | The player, three coins, two triggers and a crowd of 200, on four layers; the list and both messages |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | `Collider` at `examples/debugs/src/lib.rs` line 148 | A box, a ball and a trigger, drawn by the debug tools |
| [`doors`](../levels/flow.md#the-doors-example) | `Collider` at `examples/doors/src/lib.rs` line 202; `OverlapStarted` at line 388 | The player's, which the doorway's trigger notices; the example notes each overlap for its checks |
| [`gleamway`](../examples/gleamway.md) | `Collider` at `examples/gleamway/src/world.rs` line 346; `Overlaps` at line 693; `.with_layers` at line 348; `OverlapStarted` at line 777 | The player and the things to take or walk into; pick-ups by the list, ways on by the message |
| [`guards`](../sight/guards.md#the-guards-example) | `Collider` at `examples/guards/src/lib.rs` line 609; `.with_layers` at line 611 | The player's: on the layer the sentry looks for, noticing nothing itself |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `Collider` at `examples/hitboxes/src/lib.rs` line 187; `Overlaps` at line 316; `.with_layers` at line 187 | A ball on each dummy for the blades to find; `Overlaps` is read for the checks |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `Collider` at `examples/lifecycle/src/lib.rs` line 597; `OverlapStarted` at line 878 | A ball that catches stars: the message about one is read a frame later |
| [`playground`](../blender/playground.md#the-playground-example) | `Collider` at `examples/playground/src/lib.rs` line 98 | Registered as a property |
| [`projectiles`](../hits/projectiles.md#the-projectiles-example) | `Collider` at `examples/projectiles/src/lib.rs` line 242; `.with_layers` at line 242 | A ball on each dummy for the shots to find |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `Collider` at `examples/reactions/src/lib.rs` line 291; `.with_layers` at line 291; `OverlapStarted` at line 564 | A ball on each dummy, and a doorway that is a trigger |
| [`targets`](../aim.md#the-targets-example) | `Collider` at `examples/targets/src/lib.rs` line 254; `Overlaps` at line 460; `.with_layers` at line 256 | The player, targets and crates on layers of their own, for shots and swings to find |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `Collider` at `examples/thicket/src/kinds/beetle.rs` line 95; `.with_layers` at line 97 | A ball for each of them: the gardener on one layer, the pests on another |

### What it costs

Console status: **passed on a console**, in `bumps` and others (27 December 2026). Measured
there: 200 more colliders spread over a level cost **1.28 ms** a frame. The measurements, and
the fixed size of the list, are in [Colliders](costs.md#what-the-colliders-cost). A game with
no `Collider` does not carry the pass at all.

## Trigger zones

A trigger is a place: walk in and something happens. In the game it is a
[`Collider`](#colliders-and-layers) whose `trigger` is set, so everything of the part
before holds; what is new is that you can make one in Blender, with no code.

### The Blender side

1. Add an **Empty** (Add → Empty → Cube) where the place is and scale it to size. An
   empty is a box reaching **one metre each way** from its middle before scaling,
   which is exactly what the cube-shaped empty shows. Or use any mesh object: the
   trigger is the box around the mesh, and the mesh is not drawn in the game.
2. Give the object a custom property called **`Trigger`** (Object properties → Custom
   Properties → New). A ticked box makes a box; the text `sphere` makes a ball instead.
3. Optionally `Layers` and `Mask`, whole numbers, for what it is and what it notices
   (both 1 if left out). And properties of your own to say what it does: `Opens` =
   `Door`.
4. Export the level as always.

![The Custom Properties panel of an empty named DoorZone, with Layers 1, Mask 1, Opens Door and Trigger box](../images/blender/properties-trigger.png)
*An empty with `Trigger`, `Layers`, `Mask` and a property of the game's own, `Opens`.*

### The code that hears it

The object arrives as an entity with a `Collider` that is a trigger. What a trigger *means*
is the game's business: give it a property of your own, and let the engine make a component
of it ([Properties that become components](../blender-properties.md#properties-that-become-components)).
`bumps` has two triggers, a plate before its door with `Opens` = `Door`, and a finish with
`Finish`:

From `examples/bumps/src/lib.rs`, lines 118-127:

```rust
/// A trigger that works the door while something stands in it: the plate. From the
/// scene file's property `Opens` = "Door".
#[derive(Component)]
struct OpensDoor;

impl FromProperty for OpensDoor {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        (value.text()? == "Door").then_some(OpensDoor)
    }
}
```

From `examples/bumps/src/lib.rs`, lines 199-201:

```rust
        // What the triggers of the scene file mean, as components of this game.
        .property::<OpensDoor>("Opens")
        .property::<Finish>("Finish")
```

The system that hears the messages asks which component the trigger has:

From `examples/bumps/src/lib.rs`, lines 505-525:

```rust
    let mut door = None;
    for &OverlapStarted { a, b } in started.read() {
        // What a trigger means is a component it got from its property in the file.
        let (plate, finish) = (plates.contains(a), finishes.contains(a));
        if !plate && !finish {
            continue;
        }
        story.trigger_first |= b == player;
        if plate {
            story.plate_entered += 1;
            if story.door_opened_at == 0 {
                story.door_opened_at = stats.frame;
            }
            door = Some(true);
        } else {
            story.finished = true;
        }
    }
    for &OverlapEnded { a, b } in ended.read() {
        if plates.contains(a) && b == player {
            story.plate_left += 1;
```

- In a message about a trigger the trigger is always `a`, and `b` is who walked in.
- `plates` is a `Query<(), With<OpensDoor>>` and `finishes` a `Query<(), With<Finish>>`:
  `contains(a)` asks whether that entity is one. The code knows no object by its name. A
  second plate in Blender with `Opens` = `Door` works the same door with no new code.
- `OverlapEnded` with the same two entities comes when the player walks off; `bumps`
  shuts the door then.

Two triggers never make a pair. In code, any collider becomes a trigger with
`.as_trigger()` ([the `Trigger` property](#the-same-from-code) shows one).

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Trigger` (Blender) | a box | Ticked, it is a box as large as the object; the text `sphere` makes a ball |
| `Layers` (Blender) | 1 | What the trigger is |
| `Mask` (Blender) | 1 | What the trigger notices |
| `.as_trigger()` | | In code: makes any collider a trigger |
| Size of an empty | one metre each way | Before scaling |
| Size of a mesh object | the box around the mesh | The mesh is not drawn in the game |

### Try changing

Edits to `examples/bumps/assets/levels/LVL_Bumps.gltf`, a text file: its `extras` are
what Blender's custom properties become. The build converts it again by itself.

| Change | What you see | What the checks report |
|---|---|---|
| The plate without layers: delete the lines `"Layers": 4,` and `"Mask": 0,` of `Plate` | Nothing changes on screen: the plate is now layer 1 with mask 1, and its mask notices the player (layer 1), so the door still opens | 18 passed, 1 failed: "Layers and Mask properties set the trigger's layers" |
| Text where a number belongs: `"Layers": 4` of `Plate` becomes `"Layers": "zone"` | The plate is dead: text is not a number, so its layer is the default 1, which the player's mask (coins and zones) does not have, and its own mask is 0. The player stands before a shut door, as in [the picture under Colliders and layers](#try-changing). The build says `warning: LVL_Bumps: object 'Plate': 'Layers' should be a whole number of bits, and is the text 'zone'` | 10 passed, 9 failed: "Layers and Mask properties set the trigger's layers" and the eight of [that row](#try-changing) |
| The finish as a box: `"Trigger": "sphere"` becomes `"Trigger": true` | Nothing you can see: the walk still ends in the finish, now a box 3 m a side and not a ball of 1.5 m | 18 passed, 1 failed: "a Trigger with a mesh takes the mesh's size and is not drawn" (it expects `Shape::Sphere`) |
| `Trigger` taken off `Plate` | The empty is spawned with its name and `Properties` and no `Collider`: the door never opens | Decided in `Scenes::spawn_under` (`crates/bevy_ps2/src/scene.rs`): `properties.on("Trigger")` |
| `"Trigger": false` on `Plate` | No trigger: an unticked switch is the same as not there. The door never opens | 9 passed, 10 failed, "the Trigger property on an empty makes a box that is a trigger" first |

### Common mistakes

- **Walking in does nothing**: the trigger's layers and the walker's mask share no
  bit (and the other way round); or the level was exported without **Include → Custom
  Properties**.
- **The trigger is the wrong size**: an empty is 2 m across before scaling, whatever
  its display size in Blender says; a mesh object is the box around its mesh.
- **A turned trigger catches too much**: the box does not turn. Keep triggers square
  to the world, or use `sphere`.
- **The message is read with the trigger as `b`**: the trigger is always `a`.
- **The trigger's mesh cannot be seen in the game**: it is never drawn. To see where
  triggers are, switch on `debug.colliders` ([Debugging](../debugging.md)).

### Used in

Every example in which `"Trigger"`, `.as_trigger`, `OverlapStarted` or `OverlapEnded` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](#the-bumps-example) | `"Trigger"` in `examples/bumps/assets/levels/LVL_Bumps.gltf`; `OverlapStarted` at `examples/bumps/src/lib.rs` line 492; `OverlapEnded` at line 493 | `Plate` opens the door while the player stands on it; `Finish` ends the walk |
| [`debugs`](../debugging/counters-and-example.md#the-debugs-example) | `.as_trigger` at `examples/debugs/src/lib.rs` line 156 | A trigger in code, drawn in the triggers' colour |
| [`doors`](../levels/flow.md#the-doors-example) | `"Trigger"` at `examples/doors/make-assets.py` line 101; `OverlapStarted` at `examples/doors/src/lib.rs` line 388 | On the doorway of each level, beside `LevelExit` and `SpawnAt` |
| [`gleamway`](../examples/gleamway.md) | `.as_trigger` at `examples/gleamway/src/world.rs` line 452; `OverlapStarted` at line 777 | The pad and the ways on to the next level: triggers in code, heard by `OverlapStarted` |
| [`lifecycle`](../lifecycle/example.md#the-lifecycle-example) | `OverlapStarted` at `examples/lifecycle/src/lib.rs` line 878 | Read to show when it arrives: a frame after the touch |
| [`playground`](../blender/playground.md#the-playground-example) | `"Trigger"` at `examples/playground/make-assets.py` line 234 | The doorway and the dewdrop |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `.as_trigger` at `examples/reactions/src/lib.rs` line 415; `OverlapStarted` at line 564 | A doorway made in code with `.as_trigger()`: a chime sounds for whoever walks in |
| [`targets`](../aim.md#the-targets-example) | `.as_trigger` at `examples/targets/src/lib.rs` line 285 | A trigger in code that every shot crosses and none hits |
| [`thicket`](../rules/thicket.md#the-thicket-example) | `.as_trigger` at `examples/thicket/src/kinds/dewdrop.rs` line 31 | The dewdrop is walked through, and heals |
| [`workflow`](../workflow/example.md#the-workflow-example) | `"Trigger"` at `examples/workflow/src/lib.rs` line 707 | Named in a check that the described properties list the engine's own too |

### What it costs

Console status: **passed on a console**, in `bumps` and `doors` (27 December 2026). A trigger
is one more collider in the once-a-frame pass, and nothing else. The route from Blender has
been tested with a scene file written by hand as Blender's exporter writes it (`bumps`), not
yet with one exported from Blender.

## The `Trigger` property

### What it does

Makes the object a place that tells the game when something enters or leaves it: a
pressure plate, a door zone, a finish line. The object's size is the trigger's size,
and the object is not drawn.

### Where to put it in Blender

On an **empty** (Add → Empty → Cube, scaled to size) or a **mesh object** of a level:
Object tab → Custom Properties → New. One object per trigger. The type can be a
checkbox, a number or text (String); it must be text to say `sphere`. The screenshot
is under [Trigger zones](#the-blender-side).

### Value and default

| | |
|---|---|
| Value | Anything for a box; the text `sphere` for a ball, whose radius is the largest of the box's three half sizes |
| Default | Not there: no trigger. Unticked, 0 or `off` is the same ([switch](../blender-properties.md#switches-on-and-off)) |

### What it becomes in the game

A [`Collider`](../reference.md#collider) with `trigger: true` on the object's entity. An
empty is a box reaching one metre each way from its middle; a mesh object is the box
around its mesh, with the box's middle as the collider's `offset`. The object's scale
stretches either. The game hears of it through `OverlapStarted` and `OverlapEnded`
([Trigger zones](#trigger-zones)).

### Example

`examples/bumps/assets/levels/LVL_Bumps.gltf` was written by hand as Blender exports
it. Its empty `Plate` (at 0, 1, −5, scaled 1.5 by 1 by 2.5) and its mesh object
`Finish` (a box 2 m a side standing on its origin, scaled 1.5) carry:

```text
Plate:   Trigger = on       Layers = 4   Mask = 0   Opens = Door
Finish:  Trigger = sphere   Layers = 4   Mask = 0   Finish = on
```

and `bumps` checks what arrived:

From `examples/bumps/src/lib.rs`, lines 711-730:

```rust
    // An empty: a box one metre each way, before the object's scale.
    t.check(
        "the Trigger property on an empty makes a box that is a trigger",
        trigger("Plate").is_some_and(|(collider, _)| {
            collider.trigger
                && collider.shape == Shape::Cuboid { half: Vec3::ONE }
                && collider.offset == Vec3::ZERO
        }),
    );
    // A mesh: as large as the mesh (here 2 m a side, standing on the object's origin),
    // a ball because the property says "sphere", and not drawn.
    t.check(
        "a Trigger with a mesh takes the mesh's size and is not drawn",
        trigger("Finish").is_some_and(|(collider, drawn)| {
            collider.trigger
                && collider.shape == Shape::Sphere { radius: 1.0 }
                && collider.offset == Vec3::Y
                && !drawn
        }),
    );
```

The shape is the size before the object's scale; the scale is in the entity's
`Transform` and grows the shape when pairs are looked for. So the plate reaches 1.5 m
to the sides and 2.5 m before and behind the door, and the finish is a ball of 1.5 m.

### The same from code

`examples/targets` spawns a trigger that its shots pass through:

From `examples/targets/src/lib.rs`, lines 281-287:

```rust
    // A trigger every shot crosses: a volume to be in, not a thing to hit.
    commands.spawn((
        Collider::cuboid(Vec3::new(8.0, 3.0, 0.5))
            .with_layers(ZONE, 0)
            .as_trigger(),
        Transform::from_xyz(0.0, 3.0, -4.0),
    ));
```

### What the converter and the loader do

1. **Export**: Blender writes the property into the object's `extras`.
2. **Build**: `tools/gltf2scene.py` (`properties_of`) writes it into the scene file as
   a number (a checkbox becomes 1 or 0) or text. A mesh object's mesh is written too.
3. **Load**: in `crates/bevy_ps2/src/scene.rs`, `Job::accept` works out the box around
   the object's mesh (for an empty there is none) and marks the mesh as not drawn.
4. **Spawn**: `Scenes::spawn_under` inserts the `Collider`: a `Shape::Cuboid` of the
   box's half size, or a `Shape::Sphere` when `properties.text("Trigger")` is
   `sphere`; `offset` the box's middle; `layers` and `mask` from
   [`Layers`](#the-layers-property) and [`Mask`](#the-mask-property); `trigger: true`.
   The entity keeps its `Properties`.

### Try changing

The rows run on `bumps` are in the [table under Trigger zones](#try-changing-1); these
follow from `Scenes::spawn_under` and `Job::accept`.

| Change | What happens |
|---|---|
| Value 0, unticked, `off` or empty text | No trigger, as if the property were not there |
| `Sphere` or `ball` instead of `sphere` | A box: the text must be exactly `sphere` |
| The property missing | No `Collider`; an empty is then just a named place, a mesh object is drawn |
| On a mesh object | The box around the mesh, and the mesh is not drawn |
| `sphere` on an object scaled 1 by 3 by 1 | A ball that grows with the largest scale: 3 m, not an egg (`Solid::new` in `collide.rs`) |
| Together with `ColliderMarker` | Both: its triangles block, and the box around them reports who touches it |

### Common mistakes

The ones under [Trigger zones](#common-mistakes-1), and:

- **`Trigger` on the collection or on the mesh data**: it must be on the object.
- **A trigger in a `COL_` collection**: the collision file is read for its triangles
  only, and its objects are never spawned (a mesh there becomes a wall). Put triggers
  in `LVL_`.

### Used in

Every example in which `"Trigger"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](#the-bumps-example) | `"Trigger"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` | On the empty `Plate` (a box) and on the mesh object `Finish` (`sphere`: a ball) |
| [`doors`](../levels/flow.md#the-doors-example) | `"Trigger"` at `examples/doors/make-assets.py` line 101 | On the doorway of each level, beside `LevelExit` and `SpawnAt` |
| [`playground`](../blender/playground.md#the-playground-example) | `"Trigger"` at `examples/playground/make-assets.py` line 234 | The doorway (`box`) and the dewdrop (`sphere`) |
| [`workflow`](../workflow/example.md#the-workflow-example) | `"Trigger"` at `examples/workflow/src/lib.rs` line 707 | Named in a check that the described properties list the engine's own too |

### Limits and messages

- Console status: **passed on a console**, in `bumps` and `doors` (27 December 2026).
- The box does not turn: a rotated object gives the upright box around the turned one.
- Two triggers never make a pair, and in a message about a trigger the trigger is
  always `a`.
- In a game with a [list file](../workflow/checks.md#without-a-list-file) the build warns about a text that is
  neither `box` nor `sphere`: `'Trigger' is 'ball', which is not one of box, sphere`.

## The `Collider` and `ColliderHalf` properties

### What it does

Makes the object something solid that a blade, a shot, a blast or a trigger can meet: a
ball or a box round the object. A [`Trigger`](#the-trigger-property) is the opposite, a
volume to be in: hits pass through it, and its object is not drawn.

### Where to put it in Blender

On any object, a mesh or an empty: Object tab → Custom Properties → New. The middle is the
object's **origin**. For a character, whose origin is at its feet, put an empty at its
chest instead, with `Collider` and
[`Hurtbox`](../hits.md#the-hurtbox-property) = the character's name.

### Value and default

| Property | Value | Default | What it does |
|---|---|---|---|
| `Collider` | Number, in metres | Not there: no collider | The radius of the ball. 0 or less makes none |
| `ColliderHalf` | Three numbers (Float Array): width, depth, height in Blender | Not there: a ball | A box that reaches this far each way from the origin. The radius is then not used, but must be a number |
| [`Layers`](#the-layers-property) | Whole number (bits) | 1 | What it is |
| [`Mask`](#the-mask-property) | Whole number (bits) | 1 | What it notices. 0: nothing, which is right for most things that are only hit |

### What it becomes in the game

A [`Collider`](../reference.md#collider) that is not a trigger, on the object's entity,
once the game has said `app.property::<Collider>("Collider")`. It grows with the object's
scale.

### Example

The crate and the guard's head in [`examples/playground`](../blender/playground.md):

From `examples/playground/make-assets.py`, lines 192-194:

```python
level.box("Crate", (-0.4, -0.4, -0.4), (0.4, 0.4, 0.4), WOOD, at=(-3.5, 0.4, -3), extras={
    "Collider": 0.4, "ColliderHalf": [0.4, 0.4, 0.4], "Layers": TARGET, "Mask": 0,
    "Health": 3, "KnockOnHit": 1.0, "SoundOnHit": "sounds/knock", "HitSoundVolume": 90,
```

### The same from code

From `examples/reactions/src/lib.rs`:

```rust
    let body = Collider::sphere(DUMMY_RADIUS).with_layers(DUMMY, 0);
```

### What the converter and the loader do

The converter writes the numbers, `ColliderHalf` turned to the game's axes. When the
object is spawned, `Collider::from_property` in `crates/bevy_ps2/src/collide.rs` makes the
component; the signs that the turn leaves are taken off.

### Try changing

Each row changes the property of the guard's head or of the crate in
`examples/playground/make-assets.py`; then run that script and `./x pc playground --test`
(23 checks).

| Change | What you see | What the checks report |
|---|---|---|
| `"Collider": "round"` on the head, text | No collider: the blade goes through. The build warns `LVL_Playground: object 'Head': 'Collider' should be a number, and is the text 'round'` | 19 passed, 4 failed: "the blade met the guard's head, a part of the guard, and never its own machine", and the three that need his death |
| `"Trigger": "box"` on the head in place of `Collider` | A trigger: the blade goes through it, and the head is not drawn | The same four |
| `Layers` taken out of the head | It is on layer 1; the blade's `Mask` is 2, and it passes | The same four |
| `"ColliderHalf": [0.02, 0.02, 0.02]` added to the head | A box of 4 cm in place of the ball of 20 cm. The blade is swung well: it still meets it | All 23 pass |

### Common mistakes

- **A character walks through it**: a collider stops nobody. What stops a character is
  the level's collision ([`ColliderMarker`](../collision.md#the-collidermarker-property)).
- **`Trigger` and `Collider` on one object**: an entity has one collider, and the
  registered one, `Collider`, replaces the trigger. Use two objects.
- **It is hit at its feet only**: the ball is round the origin, not round the mesh.

### Used in

Every example in which `"Collider"` or `"ColliderHalf"` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](../blender/playground.md#the-playground-example) | `"Collider"` at `examples/playground/make-assets.py` line 174; `"ColliderHalf"` at line 193 | The guard, his head, the machine's post, the hero (balls) and the crate (a box) |

### Limits and messages

- Console status: **passed on a console**, in `playground`
  (28 December 2026).
- A box stays in line with the world's axes, as every
  [collider](#colliders-and-layers) does.

## The `Layers` property

### What it does

Says what a trigger, or something with
[`Collider`](#the-collider-and-colliderhalf-properties), **is**, one bit per kind of
thing. Other colliders notice it, and hit areas hit it, only if their mask has one of these bits. The game decides what each bit means.

### Where to put it in Blender

On the **object that has [`Trigger`](#the-trigger-property) or
[`Collider`](#the-collider-and-colliderhalf-properties)**, beside it: Object tab → Custom
Properties → New, type Integer. The add-on shows it as a row of buttons. On an object
with neither it does nothing.

### Value and default

| | |
|---|---|
| Value | A whole number, 0 to 65535, read as sixteen bits: 1, 2, 4, 8, ... are single kinds; 6 is kinds 2 and 4 together |
| Default | 1 |

### What it becomes in the game

The `layers` field of the object's [`Collider`](../reference.md#collider). Two colliders
make a pair when either one's `mask` has a bit of the other's `layers`
([Colliders and layers](#colliders-and-layers)).

### Example

In `examples/bumps/assets/levels/LVL_Bumps.gltf`, on both `Plate` and `Finish`:

```text
Layers = 4
```

and in the game the player's mask has that bit:

From `examples/bumps/src/lib.rs`, lines 357-359:

```rust
            Collider::sphere(character.radius)
                .with_offset(Vec3::Y * character.waist)
                .with_layers(PLAYER, COIN | ZONE),
```

### The same from code

The first argument of `.with_layers`. `bumps` gives its crowd a layer of its own:

From `examples/bumps/src/lib.rs`, lines 622-626:

```rust
            commands.spawn((
                Bystander,
                shape.with_layers(CROWD, CROWD),
                Transform::from_translation(at),
            ));
```

### What the converter and the loader do

The same path as [`Trigger`](#what-the-converter-and-the-loader-do): `extras` →
`properties_of` in `tools/gltf2scene.py` (a number) → the scene file →
`Scenes::spawn_under` in `crates/bevy_ps2/src/scene.rs`, which reads
`properties.number("Layers")`, turns it into sixteen bits and uses 1 when there is no
such number. It is read when the level is spawned, and only on an object with `Trigger`.

### Try changing

Run on `bumps` where a check is quoted ([the table under Trigger zones](#try-changing-1));
the others follow from the closure `bits` in `Scenes::spawn_under`.

| Change | What happens |
|---|---|
| Missing (on `Plate`, with `Mask` missing too) | Both are 1. In `bumps` the door still opens, because the plate's mask now notices the player: 18 passed, 1 failed ("Layers and Mask properties set the trigger's layers") |
| Text instead of a number (`"zone"`) | The default, 1; the build prints a warning. In `bumps` the plate then goes unnoticed and the door stays shut: 10 passed, 9 failed |
| 0 | The trigger is nothing: no mask can notice it. It still pairs with what its own `Mask` notices |
| Negative | Becomes 0 |
| Over 65535 | Becomes 65535: every kind at once |
| 4.7 | Becomes 4: the fraction is dropped |
| On an object without `Trigger` | Nothing: it stays in `Properties` for the game to read |

### Common mistakes

- **A bit number instead of a bit**: kind three is `4` (the third bit), not `3` (which
  is kinds one and two together).
- **Layers set, mask forgotten**: the trigger's `Mask` is still 1, so it also pairs
  with everything on layer 1. Set `Mask` to 0 for a trigger that only waits to be
  noticed.

### Used in

Every example in which `"Layers"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](#the-bumps-example) | `"Layers"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` | `Layers` = 4 on `Plate` and `Finish`: a kind of their own, which only the player's mask has |
| [`playground`](../blender/playground.md#the-playground-example) | `"Layers"` at `examples/playground/make-assets.py` line 174 | 2 for what can be hit, 4 for the hero |

### Limits and messages

- Console status: **passed on a console**, in `bumps` (27 December 2026).
- Sixteen kinds at most.
- In a game with a [list file](../workflow/checks.md#without-a-list-file) the build warns about text, a negative number,
  a fraction and a number over 65535: `'Layers' should be a whole number of bits, and is -4`.

## The `Mask` property

### What it does

Says what a trigger or a collider **notices**: the kinds of thing, one bit each, that it makes pairs
with. It is the other half of [`Layers`](#the-layers-property), which says what
it is.

### Where to put it in Blender

On the **object that has [`Trigger`](#the-trigger-property) or
[`Collider`](#the-collider-and-colliderhalf-properties)**, beside it: Object tab → Custom
Properties → New, type Integer. On an object with
[`Hitbox`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties)
it says what the hit area hits, and without it that is every layer. On an object with
none of the three it does nothing.

### Value and default

| | |
|---|---|
| Value | A whole number, 0 to 65535, read as sixteen bits. 0: the trigger notices nothing itself |
| Default | 1 |

### What it becomes in the game

The `mask` field of the object's [`Collider`](../reference.md#collider). Two colliders
make a pair when **either** one's `mask` has a bit of the other's `layers`, so a
trigger with `Mask` = 0 still reports a player whose own mask has the trigger's layer.

### Example

In `examples/bumps/assets/levels/LVL_Bumps.gltf`, on both `Plate` and `Finish`:

```text
Mask = 0
```

and `bumps` checks both properties at once:

From `examples/bumps/src/lib.rs`, lines 731-736:

```rust
    t.check(
        "Layers and Mask properties set the trigger's layers",
        ["Plate", "Finish"].iter().all(|name| {
            trigger(name).is_some_and(|(collider, _)| collider.layers == ZONE && collider.mask == 0)
        }) && spawn_points.iter().count() == 1,
    );
```

### The same from code

The second argument of `.with_layers`. The coins of `bumps` notice nothing:

From `examples/bumps/src/lib.rs`, lines 372-372:

```rust
            Collider::sphere(0.4).with_layers(COIN, 0),
```

### What the converter and the loader do

As for [`Layers`](#what-the-converter-and-the-loader-do-1), with
`properties.number("Mask")`.

### Try changing

| Change | What happens |
|---|---|
| Missing (on `Plate`, with `Layers` missing too) | Both are 1. In `bumps` the door still opens, because the plate's mask now notices the player: 18 passed, 1 failed ("Layers and Mask properties set the trigger's layers") |
| 1 on `Plate`, `Layers` kept at 4 | The plate also notices layer 1, which is the player: nothing changes on screen, since the player already noticed the plate. Decided in `overlaps` (`collide.rs`): either mask is enough. The check "Layers and Mask properties set the trigger's layers" expects 0 and fails |
| 0 on a trigger whose layer nobody's mask has | Never a pair: the trigger is dead |
| Negative, over 65535, a fraction, text | As for [`Layers`](#try-changing-3): 0, 65535, the whole part, the default 1 |
| On an object without `Trigger` | Nothing |

### Common mistakes

- **A mask that notices too much**: fewer bits mean fewer pairs to look at each frame.
  A zone that only the player matters to should not notice coins.
- **Two triggers that should notice each other**: they never pair, whatever their
  masks.

### Used in

Every example in which `"Mask"` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bumps`](#the-bumps-example) | `"Mask"` in `examples/bumps/assets/levels/LVL_Bumps.gltf` | `Mask` = 0 on `Plate` and `Finish`: they notice nothing themselves; the player notices them |
| [`playground`](../blender/playground.md#the-playground-example) | `"Mask"` at `examples/playground/make-assets.py` line 174 | 2 on the hit areas, 4 on what waits for the hero, 0 on what is only hit |

### Limits and messages

- Console status: **passed on a console**, in `bumps` (27 December 2026).
- The build warns about the same values as for [`Layers`](#the-layers-property).

## The `bumps` example

### What it shows

A walk through a yard that uses every part of this chapter but the sweeps: collision
built in code and built again when a door opens, two triggers from a scene file, coins
taken by overlap with layers, a watcher's line of sight, and a camera kept out of
walls by a ray. The player itself is the engine's `Character`
([A character that walks and jumps](../characters.md)).

![The yellow player on a grey kerb before a wall with a shut red door; the text says COINS 1/3, DOOR SHUT, HIDDEN](../images/collision/bumps-door-shut.png)
![A little later: the door has slid up, a coin and the watcher's post show through the doorway; the text says DOOR OPEN, SEEN](../images/collision/bumps-on-the-plate.png)
*`bumps` playing by itself. Frame 60 (above): on the kerb, the door shut, the watcher
blind. Frame 105 (below): on the plate, the door open, and the watcher sees the player.*

![Seen from close behind the player, who is through the doorway; the text says COINS 2/3, DOOR OPEN, SEEN](../images/examples/bumps.png)
*Frame 150: through the doorway. The camera has come forward so that the wall is not
between it and the player.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bumps --run` |
| In a browser | `./x web bumps --run` |
| On a console | `./x ps2 bumps --release --run` |
| Its checks | `./x pc bumps --test`, `./x web bumps --test`, `./x ps2 bumps --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick | W A S D | Walk |
| D-pad | arrow keys | Walk, when the stick is at rest |
| ✕ | Space | Jump |

In the PC's window and on the web page the walk is yours from the start; F1 (or "Play
by itself" on the page) starts it again with a script walking. In a test and on a
console the script walks for the first 520 frames: over the kerb, onto the plate,
through the door, up the ramp, across the gap and into the finish. The keys are the
fixed ones of [Keyboard and mouse](../input.md#keyboard-and-mouse).

### Its assets

One file, `assets/levels/LVL_Bumps.gltf`: a scene written by hand as text, because the
example was made without Blender. It is what Blender's glTF export writes for three
objects with custom properties, and it goes through the same converter at build time:

| Object | What it is | Custom properties |
|---|---|---|
| `Start` | an empty at (0, 0, 6) | `SpawnPoint` |
| `Plate` | an empty before the door, scaled 1.5 by 1 by 2.5 | `Trigger`, `Layers` = 4, `Mask` = 0, `Opens` = `Door` |
| `Finish` | a box mesh on the far ledge, scaled 1.5 | `Trigger` = `sphere`, `Layers` = 4, `Mask` = 0, `Finish` |

To change it, edit the text and build again. The yard itself (ground, kerb, wall, door,
ramp, ledges) is not in the file: it is made in code, from `BLOCKS`, `DOOR` and `RAMP`
at the top of `src/lib.rs`.

### A tour of the source

Everything is in `examples/bumps/src/lib.rs`; `src/main.rs` only calls it.

**1. The `App`.**

From `examples/bumps/src/lib.rs`, lines 195-212:

```rust
fn main() {
    println!("bumps");
    App::new()
        .add_plugins(Ps2Plugin)
        // What the triggers of the scene file mean, as components of this game.
        .property::<OpensDoor>("Opens")
        .property::<Finish>("Finish")
        .insert_resource(ClearColor(SKY))
        .init_resource::<Intent>()
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (control, walk, react, watch, follow, crowd, hud).chain(),
        )
        .add_systems(First, checks)
        .run();
}
```

The two `.property` lines say what the triggers of the scene file mean: an object with
`Opens` gets this game's `OpensDoor`, one with `Finish` its `Finish`
([The code that hears it](#the-code-that-hears-it)).

Seven systems run each frame, in this order (`.chain()`): the controller becomes an
intent, the player is moved, the overlaps are acted on, the watcher looks, the camera
follows, the crowd is counted, the text is written. `Intent` is what the player or the
script wants this frame; `Story` is what has happened so far, for the text and the
checks.

**2. `setup`** builds the yard ([A level made in code](../collision.md#a-level-made-in-code)), then
loads the scene file and finds where the player starts:

From `examples/bumps/src/lib.rs`, lines 339-347:

```rust
    let level = match scenes.load("levels/LVL_Bumps.scn", &mut display, &mut meshes) {
        Ok(level) => level,
        Err(error) => panic!("could not load the level: {error:?}"),
    };
    let start = scenes
        .spawn_points(level)
        .next()
        .map_or(Vec3::ZERO, |(_, at)| at.translation);
    scenes.spawn(level, &mut commands);
```

It uses `scenes.load`, not `load_level`: there is no `COL_Bumps`, the collision is the
example's own `Yard`. `scenes.spawn` makes the three entities, two of them with a
trigger `Collider`. `spawn_points(level)` gives the objects with `SpawnPoint`; the first is
the start. Then come the player and the coins
([Colliders and layers](#the-smallest-working-code)), the watcher, the camera and the
text.

**3. `control`** fills `Intent` from the controller or, while the script plays, from
the path. The script uses the level's collision to know when to jump: it looks at the
floor 0.7 m ahead.

From `examples/bumps/src/lib.rs`, lines 427-430:

```rust
        let ahead = yard.collision.ground(feet + way * 0.7 + Vec3::Y * 0.5, 0.0);
        intent.jump = character.grounded
            && story.corner == 3
            && ahead.is_none_or(|floor| feet.y - floor > 0.5);
```

**4. `walk`** moves the player; all of it is one call of the character controller, with
the yard's collision:

From `examples/bumps/src/lib.rs`, lines 459-465:

```rust
    at.translation = character.walk(
        &yard.collision,
        at.translation,
        velocity,
        intent.jump,
        time.delta_secs(),
    );
```

**5. `react`** is what the overlaps mean in this game: the
[messages about the plate and the finish](#the-code-that-hears-it), the
[coins](#the-smallest-working-code), and the door. Only when the door's state really
changes is the collision built again and the door's mesh slid up or down:

From `examples/bumps/src/lib.rs`, lines 534-542:

```rust
    if let Some(open) = door
        && open != yard.door_open
    {
        yard.rebuild(open);
        if let Ok(mut door) = doors.single_mut() {
            // An open door is slid up out of the way.
            door.translation.y = (DOOR.0.y + DOOR.1.y) * 0.5 + if open { 2.6 } else { 0.0 };
        }
    }
```

These are two separate things: `rebuild` changes what is collided with, the
`Transform` what is seen.

**6. `watch` and `follow`** are the two uses of [rays](../collision.md#rays): the watcher turns red
while it sees the player, and the camera comes forward for walls.

**7. `crowd`** spawns 200 colliders beside the yard at frame 420, half balls and half
boxes, on a layer of their own, to see what a crowd costs. It adds up the time between
`Update` and drawing (where the pairs are found) over 60 frames without them and 60
with them; the program prints both.

**8. `checks`** runs once, at the start of frame 520, on what `Story` recorded and on
single questions with known answers.

### What it checks

19 checks (`./x pc bumps --test`); the program prints each with `ok` or `FAIL`:

- the Trigger property on an empty makes a box that is a trigger
- a Trigger with a mesh takes the mesh's size and is not drawn
- Layers and Mask properties set the trigger's layers
- walking onto the plate and off it sends one message each
- a message about a trigger names the trigger first
- the plate opened the door as the player reached it, and it is shut again
- the finish trigger was reached
- the three coins were taken by touching them
- the crowd touches itself but not the player
- the list of pairs holds the player in the finish, trigger first
- the watcher saw the player only once the door was open
- a ray finds the shut door: distance, point and direction
- with the door open the same ray goes through to the post
- a ray that is too short, or over the wall, meets nothing
- the camera came forward for the wall and never looked through one
- the kerb was climbed and left without a hop
- the ramp was walked up and the gap jumped
- a wall stops a walker and lets it slide along
- something was drawn

What they prove:

- The first three: the properties in the scene file arrive as the `Collider` the
  chapter says (shape, offset, layers, mask, not drawn).
- The next four: messages come once when a touch begins and once when it ends, with
  the trigger as `a`, at the frame the player's ball reaches the plate (between frames
  60 and 140; it is frame 92).
- "the three coins ..." to "the list of pairs ...": layers keep kinds apart (the crowd
  never pairs with the player), `OverlapEnded` comes for a despawned coin, and the
  list holds a trigger first. No pair was dropped.
- The four about the watcher and rays: a ray's distance, point and normal are exact;
  it sees the rebuilt collision in the same frame (the watcher sees the player within
  two frames of the door opening) and respects its reach.
- "the camera came forward ...": on more than ten frames the wall was in the way, and
  after the move it never was.
- The three about the kerb, the ramp and the wall belong to the character controller
  ([A character that walks and jumps](../characters.md)).

### Ideas to change

The tables above have more: [the level's collision](../collision.md#try-changing),
[rays](../collision.md#try-changing-2), [colliders](#try-changing), [triggers](#try-changing-1).

| Change | What happens |
|---|---|
| The door open in the collision from the start: `yard.rebuild(false);` in `setup` becomes `yard.rebuild(true);` | The watcher sees the player from the first frame (the text says SEEN) and the player walks through a red door that stays down: the collision has no door, the picture has. 18 passed, 1 failed: "the watcher saw the player only once the door was open" |
| The plate opens something else: `"Opens": "Door"` in `LVL_Bumps.gltf` becomes `"Opens": "Gate"` | The door stays shut and the player stands before it. The trigger still reports the player, but `OpensDoor::from_property` answers `None` for `Gate`: the plate has no `OpensDoor`, and `react` finds no plate in the message. "The list of pairs holds the player in the finish, trigger first" passes all the same: it counts pairs with a trigger, and the player on the plate is one. 12 passed, 7 failed ("walking onto the plate and off it sends one message each", "a message about a trigger names the trigger first", "the plate opened the door as the player reached it, and it is shut again", "the finish trigger was reached", "the three coins were taken by touching them", "the camera came forward for the wall and never looked through one", "the ramp was walked up and the gap jumped") |
| Forget the property in the app: delete `.property::<OpensDoor>("Opens")` | The same: the plate keeps its `Opens` in `Properties`, and nothing makes a component of it. The build says `warning: LVL_Bumps: object 'Plate': 'Opens' is not a property the game knows`. The same 7 checks fail |
| A crowd of 2,000: `const CROWD_SIZE: u32 = 200;` becomes `2000` | Nothing on screen (the crowd has no meshes). The program prints "256 pairs, 1769 dropped": the list is full. 18 passed, 1 failed: "the crowd touches itself but not the player", which asks that no pair is dropped |
| Coins that do not turn: `Rotate { speed: 3.0 }` becomes `Rotate { speed: 0.0 }` | The coins stand still and are taken as before. All 19 checks still pass: no check reads the turning, and a ball collider is the same from every side |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 395 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/properties.json` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 198 |
| [Behaviour from custom properties](../blender-properties.md#behaviour-from-custom-properties) | `Properties` at `src/lib.rs` line 124; `Value` at line 124; `Rotate` at line 374 |
| [Properties that become components](../blender-properties.md#properties-that-become-components) | `FromProperty` at `src/lib.rs` line 123; `Value` at line 124 |
| [Your own properties](../blender-properties.md#your-own-properties) | `.property` at `src/lib.rs` line 200; `Properties` at line 124 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 302 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Bumps.gltf` |
| [A camera that follows](../camera.md#a-camera-that-follows) | `FollowCamera` at `src/lib.rs` line 147 |
| [The character controller](../characters.md#the-character-controller) | `Character` at `src/lib.rs` line 351 |
| [Level collision from Blender](../collision.md#level-collision-from-blender) | `Collision` at `src/lib.rs` line 92; `.collision` at line 104 |
| [Rays](../collision.md#rays) | `.ray` at `src/lib.rs` line 787; `.segment` at line 563 |
| [Colliders and layers](#colliders-and-layers) | `Collider` at `src/lib.rs` line 357; `Overlaps` at line 491; `.with_layers` at line 359; `OverlapStarted` at line 492; `OverlapEnded` at line 493 |
| [Trigger zones](#trigger-zones) | `"Trigger"` in `assets/levels/LVL_Bumps.gltf`; `OverlapStarted` at `src/lib.rs` line 492; `OverlapEnded` at line 493 |
| [The `Trigger` property](#the-trigger-property) | `"Trigger"` in `assets/levels/LVL_Bumps.gltf` |
| [The `Layers` property](#the-layers-property) | `"Layers"` in `assets/levels/LVL_Bumps.gltf` |
| [The `Mask` property](#the-mask-property) | `"Mask"` in `assets/levels/LVL_Bumps.gltf` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 402 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 404; `GamepadButton` at line 441 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 410 |
| [Spawn points](../levels/placing.md#spawn-points) | `SpawnPoint` at `src/lib.rs` line 671 |
| [The `SpawnPoint` property](../levels/placing.md#the-spawnpoint-property) | `"SpawnPoint"` in `assets/levels/LVL_Bumps.gltf` |
| [Commands, and when changes apply](../lifecycle/commands.md) | `.despawn` at `src/lib.rs` line 546 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 312; `Camera3d` at line 386 |
| [Materials](../models/materials.md) | `.double_sided` at `src/lib.rs` line 319 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 679 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`Character`](../reference.md#character), [`ClearColor`](../reference.md#clearcolor),
  [`Collider`](../reference.md#collider), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`FromProperty`](../reference.md#fromproperty),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`OverlapEnded`](../reference.md#overlapended),
  [`OverlapStarted`](../reference.md#overlapstarted),
  [`Overlaps`](../reference.md#overlaps), [`Properties`](../reference.md#properties),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Rotate`](../reference.md#rotate),
  [`Scenes`](../reference.md#scenes), [`Shape`](../reference.md#shape),
  [`SpawnPoint`](../reference.md#spawnpoint), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`, `ps2-gs`.
- **Assets:** 1 file in `examples/bumps/assets/`. The build converts them ([Assets and
  file names](../assets.md)).

### Console status

Passed on a console on 27 December 2026: 19 of 19 checks.

### Files

`examples/bumps/src/lib.rs` (858 lines) and `assets/levels/LVL_Bumps.gltf`.
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
