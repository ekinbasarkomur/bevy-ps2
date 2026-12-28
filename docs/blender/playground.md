# A playground set up in Blender alone

A blade that swings, a guard with a soft head, sparks, a character with its camera, a
drone on a spring, thorns, a door that chimes, a drop that heals: none of them is named
in this game's code. Each object says what it does in its custom properties. This page
builds that up from the Blender side: what to click, what to type, and the one line of
Rust each name needs.

![The playground in the game: a post swings a blade at a red guard, who blinks white; in front of it stands the hero, seen from behind, with a yellow drone; at the top the properties of the nearest object, at the bottom a strip with a red pointer](../images/playground/game.png)
*`examples/playground` at the moment the blade cuts. The text shows what the nearest object was given in Blender.*

## In this chapter

- [Set up in Blender alone](#set-up-in-blender-alone): the three steps, the families of
  properties one after the other, and what still takes code.
- [The `playground` example](#the-playground-example): a tour of its source and its checks.

How a property travels from Blender into the game is in
[Properties in Blender, components in the game](../blender-properties.md); every
property, with its section, in [All properties and names](../properties.md).

## Set up in Blender alone

**Why:** the person who builds the level wants to try things: a heavier blow, a softer
spring, a second guard. With properties that is a number typed in a panel and one build,
and the code stays as it is.

### Step 1: say once which names the game understands

A few properties work in every game (`Trigger`, `Rotate`, `PropSpawn`). All others are
registered, so that a game holds only the code of what it uses:

From `examples/playground/src/lib.rs`, lines 97-109:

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
    .property::<Blast>("Blast");
```

- `app.property::<T>("Name")` is for a property whose values are numbers and switches.
- `app.property_in_scene::<T>("Name")` is for one that names something: another object
  of the scene (`Hurtbox` = `Guard`) or a file (`SoundOnHit` = `sounds/thud`). It waits
  until every object of the scene exists.

What a hit *means* (health, death, coming back) is a rule of the game and not the
engine's. The [rules library](../rules.md) has one call for each rule, which registers
its properties, and one plugin, which does the work. **Both are needed**: a property
whose plugin is missing makes a component that nothing reads.

From `examples/playground/src/lib.rs`, lines 123-129:

```rust
// The rules library's: each file registers and describes its own.
rules::health::properties(app);
rules::part::properties(app);
rules::knock::properties(app);
rules::death::properties(app);
rules::pickup::properties(app);
rules::revive::properties(app);
```

From `examples/playground/src/lib.rs`, lines 74-82:

```rust
.add_plugins((
    HealthPlugin,
    HurtScalePlugin,
    KnockPlugin,
    SoundOnDeathPlugin,
    BurstOnDeathPlugin,
    ComeBackPlugin,
    HealOnTouchPlugin,
))
```

Build once (`./x pc playground`). The build writes `assets/properties.json`, the list of
every name the game registered, and [the add-on](../workflow/addon.md) reads it.

### Step 2: click and type

![The playground in Blender's 3D view: the ground with the guard, the crate, the kerb, the wall and the roof; a line called MoveRelativeTo leads from the hero to the camera](../images/playground/view.png)
*The level in Blender. The hero is selected; the add-on draws a line to the object one of its properties names.*

With the add-on:

1. Select the object. In the 3D view press **N** and open the tab **bevy-ps2** (or open
   the **Object** tab of the Properties editor and find the panel "bevy-ps2").
2. Press **Add a property**, choose the group (**Hits**, **Collision**, **Characters**,
   **Behaviour**, **Rules**) and then the name. It appears in the panel with its usual value.
3. Change the value. A greyed line under it is a companion that is not set: the pencil
   beside it makes it the object's own.

![The add-on's panel for the guard: under Collision its Collider of 0.350 on layer 2, under Hits SoundOnHit sounds/thud, BurstOnHit Sparks and FlashOnHit, under Rules BurstOnDeath](../images/playground/guard.png)
*The guard. `Layers` is a row of buttons, `SoundOnHit` a list of the game's sounds, `BurstOnHit` a picker of objects.*

Without the add-on, type the same in **Object** tab → **Custom Properties** → **New**
([the steps with pictures](../blender-properties.md#adding-a-custom-property-in-blender)):

| The value is | Type in Blender | For example |
|---|---|---|
| A number | Float or Integer | `Damage` = 2.0 |
| On or off | Boolean | `Character` = ticked |
| A name: an object, a file, an event | String | `HitOwner` = `Swinger` |
| Three numbers: a colour, a size | Float Array of 3 | `HitHalf` = 0.5, 0.8, 0.4 (width, depth, height) |
| Layers | Integer: 1 for the first, 2 for the second, 4 for the third, added up | `Mask` = 2 |

### Step 3: export, build, look

Export the collections (**File → Export → Export All Collections**, or the add-on's
button **Export for bevy-ps2**) and run `./x pc playground --run`. Walk up to a thing to read its properties
on the screen. The program also prints every object's list as it arrives:

```text
  RamArea: Hitbox = 1, HitHalf = 0.5 0.4 -0.8, Damage = 1, DamageKind = 1, Knock = 1.5, Mask = 2, HitboxWindow = timed, HitboxFrom = 0.2, HitboxTo = 0.5
```

(`HitHalf` has turned from Blender's axes to the game's; a size takes no notice of the
sign.) A name that is not there is told twice, by the build and by the game:

```text
gltf2scene:   warning: LVL_Playground: object 'Head': 'Hurtbox' names 'Gaurd', and there is no object called that in this file
Hurtbox: there is no object called 'Gaurd'
```

### Something to hit, and something that hits

Two objects make a hit: one with a [`Collider`](../collision/colliders-and-triggers.md#the-collider-and-colliderhalf-properties)
and one with a [`Hitbox`](../hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties).
The hit area is an empty under the machine's arm, so it moves with the blade:

From `examples/playground/make-assets.py`, lines 257-260:

```python
swinger.node("Edge", (0, 0, -0.15), parent=arm, extras={
    "Hitbox": 0.05, "HitLength": 1.2, "Damage": 2.0, "Knock": 0.8, "HitOwner": "Swinger", "Mask": TARGET,
    "HitboxWindow": "cut_on", "HitboxWindowOff": "cut_off",
})
```

![The add-on's panel for the empty Edge: Hitbox 0.05, HitLength 1.2, Damage 2, Knock 0.8, HitOwner Swinger, HitboxWindow cut_on and HitboxWindowOff cut_off](../images/playground/edge.png)
*The empty `Edge`: a hit area 5 cm thick and 1.2 m long, on between two events of the swing.*

- `Mask` = 2 is what it hits; the guard's `Layers` = 2 is what the guard is. The two
  numbers must share a bit.
- `HitOwner` names the machine. Its post is on layer 2 as well, and is never cut.
- `HitboxWindow` and `HitboxWindowOff` name two
  [events of the animation](../animation/mixing-and-events.md#the-eventanimationname-property).
  A hit area without a window stays off until code switches it on.

The head is an object of its own that says whose it is, and how much more it hurts there:

From `examples/playground/make-assets.py`, lines 183-185:

```python
level.box("Head", (-0.18, -0.18, -0.18), (0.18, 0.18, 0.18), (235, 200, 160), at=(0, 0.85, 0), parent=guard, extras={
    "Collider": 0.2, "Layers": TARGET, "Mask": 0, "Hurtbox": "Guard", "HurtScale": 2.0,
})
```

The ram's area is the other sort of window: a stretch of time after the attack begins.

![The add-on's panel for RamArea: Hitbox 1.000, Mask 2, Damage 1, DamageKind 1, Knock 1.5, HitHalf 0.5 0.8 0.4, HitboxWindow timed, HitboxFrom 0.2, HitboxTo 0.5](../images/playground/ram-area.png)
*`HitHalf` makes it a box; `HitboxFrom` and `HitboxTo` are seconds.*

### What answers a hit and a death

All on the guard, beside its collider:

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

`Sparks` and `Smoke` are empties of the same level whose property `Puff` makes them
particle emitters. The machine's own sound and dust are answers too, to an event of its
animation, on the arm and on an empty at the blade's tip:
[`SoundOnEvent` and `BurstOnEvent`](../hits/reactions.md#reactions-from-blender).

### A character, its camera and its drone

From `examples/playground/make-assets.py`, lines 205-211:

```python
hero = level.node("Hero", (0, 0, 2), extras={
    "Character": True, "Radius": 0.25, "Height": 1.6, "Step": 0.45, "Jump": 6.0,
    "MoveIntent": True, "WalkSpeed": 3.0, "RunSpeed": 5.0, "FaceMovement": 6.0,
    "Momentum": True, "Acceleration": 12.0, "Deceleration": 18.0, "AirControl": 0.3,
    "Player": 1, "MoveRelativeTo": "Camera", "WalkOn": True,
    "Collider": 0.3, "Layers": HERO, "Mask": 0, "Health": 5, "Invulnerable": 0.4,
})
```

![The add-on's panel for the hero, with the group Characters](../images/playground/hero.png)
*The hero, an empty at its feet; its body is three boxes under it.*

`Character` alone stands there. `MoveIntent` makes the engine walk it, `Player` gives it
a controller, `MoveRelativeTo` makes the stick's "up" lead away from the camera, and
`WalkOn` is needed because this game has two levels in memory. The two that follow it:

![The add-on's panel for the camera: FollowCamera Hero, CameraDistance 6, CameraHeight 3](../images/playground/camera.png)
![The add-on's panel for the drone: Follow Hero, Stiffness 5, Damping 0.3, GroundProbe 5, WalkOn](../images/playground/drone.png)
*The camera keeps 6 metres back and 3 up. The drone keeps the place it has beside the hero in Blender, on a spring that swings.*

### Places that hurt, chime and heal

From `examples/playground/make-assets.py`, lines 230-235:

```python
level.box("Thorns", (-0.5, 0, -0.5), (0.5, 0.25, 0.5), (60, 100, 50), at=(6.4, 0, 3.6), extras={
    "Blast": 0.7, "BlastDamage": 1.0, "BlastEdge": 1.0, "BlastEvery": 0.5, "BlastMask": HERO,
})
level.box("Doorway", (-0.2, 0, -1), (0.2, 2, 1), WOOD, at=(7.6, 0, 3.6), extras={
    "Trigger": "box", "Layers": 0, "Mask": HERO, "SoundOnEnter": "sounds/chime", "EnterSoundVolume": 140,
})
```

The thorns are a [`Blast`](../blast/born-of-a-hit.md) that goes off every half second and
sees only the hero's layer. The doorway is a
[`Trigger`](../collision/colliders-and-triggers.md#the-trigger-property) with a sound;
the dewdrop a trigger with [`HealOnTouch`](../rules/health.md#the-healontouch-property).

### What still takes code

| What | Why, and where it is in the example |
|---|---|
| Starting an animation, and `AnimationEvents` on its figure | When a figure moves is the game's to say: `animate` |
| Starting a timed attack (`HitboxWindow::start`) | The same: `ram`, every 90 frames and at a button |
| Which button is which action | `setup` binds them; `MoveFromAction` in `walk` turns them into the walk |
| How particles look | There is no property of the engine's for an emitter. The game has one of its own, `Puff` |

A property of your own takes a function and, for the add-on, a description:

From `examples/playground/src/lib.rs`, lines 131-137:

```rust
app.property_with("Puff", puff)
    .describe(
        Field::color("Puff", WHITE)
            .group("Effects")
            .on("an empty")
            .about("A particle emitter of this colour, for the bursts that name it."),
    )
```

### Try changing

Change the value in Blender and export, or change it in
`examples/playground/make-assets.py` and run that script. Every row was run that way, with
`./x pc playground --test` (23 checks) after it. More rows, one table for each property, are
in the sections this page links to.

| Change | What you see | What the checks report |
|---|---|---|
| `"HurtScale": 2.0` on the `Head` → `0` | A helmet: the guard blinks and sparks at each cut and never dies | 20 passed, 3 failed: his death, his groan, his coming back |
| `"Damage": 2.0` on the `Edge` taken out | Each cut takes 1, twice that on the head: he dies at the fifth cut and not at the third | 22 passed, 1 failed: the third cut |
| `"KnockOnHit": 1.0` on the crate → `-1` | The ram pulls the crate towards itself | 22 passed, 1 failed: the push |
| `"BurstOnHit": "Sparks"` on the guard → `"Sparcs"` | No sparks, and two lines that say why | 22 passed, 1 failed: the sparks |
| `"CameraDistance": 6.0` → `3.0` | The camera comes close | 22 passed, 1 failed: the camera's place |
| `"Step": 0.45` on the hero taken out | The kerb stops him | 22 passed, 1 failed: the kerb |
| `"Damping": 0.3` on the drone → `0` | The drone swings and swings | 21 passed, 2 failed: it never settles |
| `"HealOnTouch": 2.0` on the dewdrop → `0` | The drop is taken and heals nobody | 22 passed, 1 failed: the health |
| `src/lib.rs`: `HurtScalePlugin` taken out, its call left | `HurtScale` is on the head, and nobody reads it | 22 passed, 1 failed: the third cut |
| `src/lib.rs`: `.property_in_scene::<SoundOnHit>("SoundOnHit")` taken out | The guard is cut in silence | 22 passed, 1 failed: the thud |

### Common mistakes

- **Nothing happens at all**: the name is not registered, or it is spelt differently. A
  build warns about a property nobody knows
  ([Checks](../workflow/checks.md)).
- **The guard cannot be hit**: a drawn object has no collider. `Collider` gives it one.
  A `Trigger` will not do: blades and shots pass through it.
- **Health never falls**: `rules::health::properties` was called and `HealthPlugin` was
  not added.
- **The blade never cuts**: its window waits for events nobody sends. The figure needs
  [`AnimationEvents`](../reference.md#animationevents).
- **A name in another file is not found**: an object's property can name objects of its
  own file only. The machine is a prop, so its `Dust` is in the prop, beside it.
- **The drone does not feel the ground in a game with two levels**: `GroundProbe` needs
  `WalkOn` beside it, as a character does.

### Used in

Every example in which `property_in_scene` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`playground`](#the-playground-example) | `property_in_scene` at `examples/playground/src/lib.rs` line 99 | Every property that names an object or a file |
| [`workflow`](../workflow/example.md#the-workflow-example) | `property_in_scene` at `examples/workflow/src/lib.rs` line 184 | The one of its rules that names a sound and an object |

### What it costs

- Memory: the names and values of every object, twice (in the loaded scene and on the
  entity). The playground has 119 of them.
- Time: nothing per frame. A property is read once, when its object is spawned.
- Program: the code of the components you register, and no other.

## The `playground` example

### What it shows

Everything on this page in one place: a level, a prop and five sounds, and a program
that registers 23 names of the engine's, seven rules of the library's and one of its own.
The picture is [above](#a-playground-set-up-in-blender-alone).

![The hero beside the machine, the guard blinking white](../images/examples/playground.png)

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc playground --run` |
| In a browser | `./x web playground --run` |
| On a console | `./x ps2 playground --release --run` |
| Its checks | `./x pc playground --test`, `./x web playground --test`, `./x ps2 playground --release --test` |

### Controls

| Controller | PC keys | What it does |
|---|---|---|
| Left stick | W A S D | Walk |
| Circle | V | Run, while held |
| Cross | Space | Jump |
| Square | C | The ram |

F1 (or "Play by itself" on the page) starts the script that the tests and the console play.

### Its assets

`make-assets.py` writes the level `LVL_Playground.glb`, a second one, `LVL_Annexe.glb`
(a floor far off), the prop `PROP_Swinger.glb` and five sounds. It writes them as
Blender's export would, so the files open in Blender (File → Import → glTF 2.0) with
every property in its panel: that is how the pictures here were taken. The converter
writes 264 triangles for the level.

### A tour of the source

`examples/playground/src/lib.rs`, in reading order.

**1. `main` and `understand`** add the plugins and register the names, both quoted
[above](#step-1-say-once-which-names-the-game-understands).

**2. `setup`** loads and spawns the two levels, binds four buttons and makes the text and
the strip's marks. It makes nothing that stands in the level.

From `examples/playground/src/lib.rs`, lines 173-179:

```rust
for name in ["Playground", "Annexe"] {
    let level = match scenes.load_level(name, &mut display, &mut meshes) {
        Ok(level) => level,
        Err(error) => panic!("could not load the level {name}: {error:?}"),
    };
    scenes.spawn(level, &mut commands);
}
```

**3. `tell`** prints what each object was given, the moment it has it:

From `examples/playground/src/lib.rs`, lines 231-236:

```rust
fn tell(new: Query<(&Name, &Properties), Added<Properties>>, mut story: ResMut<Story>) {
    for (name, properties) in &new {
        println!("  {name}: {}", typed(properties, ", "));
        story.typed += properties.0.len();
    }
}
```

**4. `animate`** starts the machine and has its events sent. `Added<AnimationPlayer>` is
every figure that has just arrived, whichever it is:

From `examples/playground/src/lib.rs`, lines 245-251:

```rust
for (entity, mut player) in &mut players {
    if let Some(swing) = scenes.animation(player.scene(), "Swing") {
        player.play(swing);
        player.repeat = true;
        commands.entity(entity).insert(AnimationEvents::default());
    }
}

```

**5. `ram`** starts every hit area with a stretch of time. **`walk`** plays the script, and
gives the hero to the controller when it is over. **`near`** writes the text at the top.

**6. `record` and `checks`** are for the tests: what happened, frame by frame, and
whether it is what the properties say.

### What it checks

23 checks (`./x pc playground --test`). None asks for a component's fields alone: each
looks at what the property made happen.

- the blade met the guard's head, a part of the guard, and never its own machine
- its 2 of damage counted twice there: the third cut killed a guard with 10
- the ram's hit area was on from 0.2 to 0.5 seconds after each start
- it is a box, and its blows are of kind 1 with 1 of damage
- the knock of 1.5 pushed the crate away, a fifth of a metre a blow
- the guard sounded and sparked at every cut, and blinked white for 0.15 seconds
- each swing swished, and dust flew at the blade's tip: events of the machine's animation
- it groaned and smoked at each death
- the firecracker was removed once its particles were gone
- the guard came back at its post a second after it died, the crate after half a second
- the hero stepped up on the kerb of 0.4 metres (its Step is 0.45)
- the wall stopped it a quarter of a metre off, its Radius
- under the roof its head stopped the jump: 2.2 metres less its Height of 1.6
- in the open a Jump of 6 carried it 0.9 metres up
- its pace built up by 12 and fell by 18 metres a second each second, in the air by 0.3 of it
- it turned the way it went, 6 radians a second at most
- the stick of controller 1, pushed up, moved it away from the camera
- the thorns hurt it, and the dewdrop gave 2 back and was gone
- the doorway chimed once, when it went through
- the camera stands 6 metres from it and 3 above
- the drone swung past its place on its loose spring, and settled there
- it knows how high it is, and the boulder that it is 0.7 metres in the ground
- the strip's camera went after its pin at 30 pixels a second, never faster

### Ideas to change

| Idea | How |
|---|---|
| A second guard | Copy `Guard`, `Head` and `GuardPost` in Blender under other names and set `Hurtbox` and `ComeBackAt` to the new ones. No line of Rust |
| A crate the ram cannot move | `HitKind` = 2 on the crate: the ram's blows are of kind 1 and no longer push it |
| A mine | On an empty: `Blast` = 1.5, `BlastDamage` = 3, `BlastEvery` = 2, `BlastMask` = 6 (the hero's layer and the guard's) |
| A chase camera for the drone | `FollowCamera` = `Drone` on the camera |
| A property of your own | Copy `Puff` in `src/lib.rs`: a function from the value to a component, and a description. The next build has it in the add-on's menu |

### Uses

### Console status

Passed on a console on 28 December 2026: 23 of 23 checks. Nobody has watched it or played it
on a TV yet: what to look at and to listen for is in `console-todo/playground.md`. The
console's program is 4.7 MB on disc and uses 2,911 KiB of the 4,096 KiB of memory the examples
allow a program; the heap was 1,293 KB at its peak there. All models together are 336
triangles, the assets are 72 KB, 48 of them sound.

### Files

`examples/playground/src/lib.rs`, `examples/playground/make-assets.py`.
[The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
