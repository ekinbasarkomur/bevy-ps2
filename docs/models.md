# More for models

Billboards, level of detail, animation blending and events, attaching to bones, many
copies, feet on the ground. Each is a component of its own; add the ones you want. A
game that adds none of them has no code for them and pays nothing. `examples/extras`
uses the first six and is the place to copy from (feet on the ground have an example of
their own, `examples/feet`):

```sh
./x pc extras --run        # or: ./x web extras --run, ./x ps2 extras --run
```

**None of this has run on a console yet.** It passes its checks on a PC and in a
browser and compiles for the console; every cost below that is not marked as measured
is worked out, not measured.

| Want | Add | Cost on a console (worked out) |
|---|---|---|
| A picture that faces the camera: a far tree, a pickup, smoke | `Billboard` | one sprite each: five register writes, no vector-unit work |
| Fewer triangles far away | `Lod`, or `_LOD1` names in Blender | one distance per entity per frame; saves 70 cycles per triangle dropped |
| Walk that becomes run without a jump | `AnimationBlend` | both animations sampled while they are mixed, then one again |
| Aim with the arms whatever the legs do | `AnimationLayers` with a `BoneMask` | one more animation sampled a layer, mixed into the masked bones only |
| The right animation for what a character is doing, without code that plays it | `AnimateByState<S>` beside your own state component | a comparison per character per frame; the work of a cross-fade only when the state changes |
| A footstep sound on the right frame | `AnimationEvents` | a comparison per event per frame |
| A sword in a hand | `BoneAttachment` | nothing after the first frame: it becomes a child of the bone |
| Hundreds of the same thing | `Instances`, or `Mesh::repeated` | see [step 6](#6-many-copies) |
| Feet that stand on steps and slopes | `FootIk` (or `two_bone_ik` on any two bones) | two floor lookups and two small solves per character per frame (no `acos`; a few hundred float operations) |

## 1. Billboards

A `Billboard` is a picture with a place in the world. Its size is in metres, it shrinks
with distance, and what stands in front of it hides it.

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let tree = display.load_image_asset("tree.qoi").unwrap();
    commands.spawn((
        // Two metres wide, three high, standing on its entity's place.
        Billboard::new(tree, Vec2::new(2.0, 3.0)).standing(),
        Transform::from_xyz(4.0, 0.0, -12.0),
    ));
}
```

- `Billboard::new` centres the picture on the entity and turns it to the camera fully:
  it looks the same from every side, as a spark or a pickup should.
- `.standing()` keeps it upright in the world with its bottom edge on the entity's
  place, as a tree should: seen from above it gets shorter instead of tipping back.
- The picture is cut out where the texture is less than half opaque (`cutout:
  Some(128)`), and such billboards hide each other correctly in any order. For smoke or
  a glow use `.soft()`: every pixel is mixed over what is behind it, and the soft ones
  are drawn last, from the farthest to the nearest.
- `.region((left, top, right, bottom))` shows part of a texture. With a
  [`SpriteAnimation`](reference.md#spriteanimation) on the same entity (and no
  `Sprite`), the billboard shows that animation's frames:

```rust
let sheet = SpriteSheet::grid(flame_texture, 16, 16, 4, 1);
commands.spawn((
    Billboard::new(sheet.texture, Vec2::splat(0.5)).soft(),
    SpriteAnimation::new(sheet, 0, 3, 0.1),
    Transform::from_xyz(0.0, 1.5, 0.0),
));
```

**How it is drawn, and why.** As one sprite of the graphics chip: the CPU works out
where the billboard's middle is on screen and how large a metre is there, and writes
five registers. The other way, two triangles through the mesh path, would mean eighteen
quadwords of corners rewritten every frame and the vector unit working out six corners
where one point is enough. A picture that faces the camera has one depth all over and
no perspective across it, which is exactly what a sprite is. Billboards with the same
texture that follow each other share their set-up.

What follows from that choice:

- A billboard stays upright on the screen when the camera rolls.
- Billboards are drawn after all the meshes, see-through meshes included: a billboard
  behind a window is drawn over the glass's tint, not under it.
- A billboard has one depth. Where a large one stands in sloping ground, the ground
  cuts it along a straight line.
- No light falls on billboards; use `tint`.

`FrameStats::billboards` counts the ones drawn.

## 2. Level of detail

A thing far away covers few pixels. A `Lod` beside a `Mesh3d` names coarser meshes (as
many as you like) and the distance from which each is shown, and can hide the thing
beyond a last distance (`.hide_beyond(m)`):

```rust
commands.spawn((
    Mesh3d::new(tree, Color(255, 255, 255)),
    // From 15 m on the 60-triangle tree, from 40 m on the 12-triangle one.
    Lod::new(tree).then(tree_coarse, 15.0).then(tree_coarsest, 40.0),
    Transform::from_xyz(4.0, 0.0, -30.0),
));
```

From Blender it needs no code beyond one line. Name the coarser objects after the fine
one, in the same collection:

| Object | Is |
|---|---|
| `Rock` | the mesh seen up close |
| `Rock_LOD1` | shown from its custom property `LodDistance` on (metres); without one, from 20 m |
| `Rock_LOD2`, `Rock_LOD3` ... | the same, defaults 40 m, 60 m and 20 m more for each after |

A `LodHide` property on `Rock` hides it beyond that many metres.

```rust
App::new()
    .add_plugins(Ps2Plugin)
    // Every scene that is spawned gets its Lods from its objects' names.
    .add_systems(Update, bevy_ps2::lods_from_names)
```

`Rock`'s entity gets the `Lod`; the `_LOD` objects' entities stay (they have a name and
a `Transform`) but are no longer drawn. Without the system the three objects are simply
three meshes drawn on top of each other, so add it, or call `Scenes::apply_lods`
yourself after spawning.

Good to know:

- **No flicker at the edge.** A switch to a coarser mesh happens 10% beyond the
  distance and the switch back 10% inside it (`Lod::hysteresis`): with 20 m, coarser
  from 22 m on, finer again inside 18 m.
- The mesh is swapped, and by name the texture too when a coarser object's material
  has a texture of its own (as the converter's smaller ones are); colour and the rest
  stay the fine object's. In code, `Lod::textures(&[..])` gives each mesh its texture.
  By name it works for objects with one material each; others are left as they are
  (all their meshes drawn). Up to `Rock_LOD31` by name.
- The distance is from the camera of the frame before to the entity's origin.
- `FrameStats::lod_reduced` counts the entities showing a coarser mesh.
- It does not combine with `Instances`.
- These meshes are all in memory. For props whose versions should be read from the
  disc only when near their distance, see [Large worlds](tiles.md#3-versions-by-distance).
- The coarsest step can be a `Billboard` instead of a mesh, but that swap is yours to
  write: there is no automatic one.
- The coarser objects can be made for you: give the converter the high-detail model
  and it writes `Rock_LOD1`, `Rock_LOD2`, ... itself, by settings
  ([Automatic levels of detail](lod.md), `examples/auto-lod`).

Past the last version, a [draw distance](draw-distance.md) stops drawing a thing
altogether while it goes on living.

## 3. Mixing two animations

An `AnimationPlayer` plays one animation. Put an `AnimationBlend` on the same entity:
the entity the character was spawned under.

```rust
let hero = commands
    .spawn((Hero, AnimationBlend::new(), Transform::default()))
    .id();
scenes.spawn_under(character, hero, &mut commands);
```

**A cross-fade** goes from what plays to another animation over a time. When it is
done, the player plays the new animation alone:

```rust
fn start_running(scenes: Res<Scenes>, mut heroes: Query<(&AnimationPlayer, &mut AnimationBlend)>) {
    for (player, mut blend) in &mut heroes {
        if let Some(run) = scenes.animation(player.scene(), "Run") {
            blend.cross_fade(run, 0.25);    // a quarter of a second
        }
    }
}
```

**A held blend** keeps two animations mixed by a weight you set, every frame if you
like: half walk and half run at half speed.

```rust
// 0 = all "Walk" (the player's animation), 1 = all "Run".
blend.in_step = true;
blend.hold(run, speed_share);
```

`in_step` keeps the second animation as far through its length as the first is through
its own, whatever their lengths, so that both put the same foot down at the same moment.
Author the two so that they start on the same foot. `blend.clear()` stops mixing at once.

Good to know:

- Positions and scales are mixed along a straight line, rotations the shorter way round.
- An object that only one of the two animations moves is mixed with its rest pose.
- Two animations, not more: a fade started during a fade starts from the player's
  animation, not from the mix on screen, so let a fade end (`blend.fading()`) or accept
  the small jump.
- While two are mixed, both are sampled: twice the animation work of one, for that
  character, for that time.
- **Two bones per corner still.** Four were looked at and left out, because they cannot
  be had without slowing down every boned mesh: the file would need a new version with
  four bone numbers and three shares per corner (now two and one), the converter would
  keep four, and the bending loop, which runs on the main CPU for every corner every
  frame, would do up to twice the matrix work per corner or take a branch per corner to
  avoid it. If a game needs it, that is the list.

### Layers: another animation on part of the body

A blend mixes whole poses. To aim while walking, crouching or running without an
animation for each pair, put the aim on the upper body only, over whatever the legs
play. `AnimationLayers` goes on the same entity as the player (beside an
`AnimationBlend` if there is one: the blend's mix is then what the layers go over):

```rust
const UPPER: usize = 0;                                     // the game numbers its layers
const UPPER_BODY: BoneMask = BoneMask::from_bone("spine_02"); // that bone and all under it

let hero = commands
    .spawn((Hero, AnimationLayers::new(), Transform::default()))
    .id();
scenes.spawn_under(character, hero, &mut commands);

// Every frame, if you like: the aim on the upper body at the weight you give.
layers.layer(UPPER, aim, aim_weight, UPPER_BODY);
// Or start it once and let it ease in:
layers.layer(UPPER, aim, 0.0, UPPER_BODY).fade_to(1.0, 0.2);
```

A layer has its own animation, `time`, `speed` and `repeat`, and a `weight` from 0
(nothing: the pose under it, exactly) to 1. `fade_to(weight, seconds)` and
`speed_to(speed, seconds)` ease them along `ease` (`Ease::SmoothStep` unless you set
another); `hold(weight)` sets the weight at once; `in_step` keeps the layer as far
through its animation as the player is through its own. Up to `MAX_LAYERS` (8) layers,
in slots the game numbers; each goes over the result of the slots before it.

**Masks.** A `BoneMask` names bones as they are in Blender, any names:

| Mask | Picks |
|---|---|
| `BoneMask::from_bone("Torso")` | that bone and everything under it |
| `BoneMask::bones(&["UpperArm.L", "LowerArm.L"])` | exactly those |
| `.and_below("Neck")`, `.and_bone("Hips")` | more, with or without what is under it |
| `.except_below("Head")` | takes a bone and what is under it back out |
| `BoneMask::all()` | every object of the scene |

A mask is made without allocating, so it can be a constant or made every frame. It is
matched against the scene once, the first frame the layer plays; `layer.mask_size()`
then says how many bones it picked (0 means a name is wrong). Names made while the game
runs must live as long as the game (`String::leak` once).

**Override or additive.** By default a layer puts its pose in place of what is under
it, on the masked bones; a masked bone its animation does not move stands as in the
file (as with a blend). `.with_mode(LayerMode::Additive)` instead adds what its
animation changes from the rest pose (the pose in the file), times the weight: a breath,
a flinch, a lean that goes on top of whatever plays. Author an additive animation as
the change from the rest pose.

Good to know:

- Layers send no events; the player's and the blend's still do.
- A layer that goes out (its weight comes to 0, eased or at once, or it is stopped)
  leaves nothing behind: bones that only it moved go back to how they stand in the
  file, in that frame. Removing the whole component does the same
  (`commands.entity(figure).remove::<AnimationLayers>()`), and the player goes on
  alone.
- Only bones the player, the blend or a layer moves are written, and only when they
  change, so a still character is not bent again.
- Each layer at a weight above 0 samples one more animation each frame, and its mask
  costs a bit test a bone. Nothing is allocated per frame once every layer has played
  (the lists are kept and reused). **Not run on a console yet**; the cost is inside
  `late_micros`.
- A game without `AnimationLayers` has none of its code; players without it are moved
  as before.
- `examples/layers` shows it: five copies of one figure walking, aiming, both, and
  breathing on top, and three more that lose their layer halfway, with the bones
  compared every frame.

### Animation from a state machine

What a character is doing is best kept in one place: a component of your own, an enum,
on the character's entity. That is its *state machine*: systems decide the state
(from the controller, from the ground under it, from being hit), and everything else
reads it.

```rust
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Move { Idle, Walk, Run, Jump }
```

`AnimateByState<S>` is the part that reads it for the animation. It is a table, one
line a state, on the same entity as the state and the `AnimationPlayer`:

```rust
use bevy_ps2::{AnimateByState, AnimationBlend, StateClip, StateKey};

// A table looks a state up by a number: for a plain enum, the variant.
impl StateKey for Move {
    fn key(&self) -> u32 { *self as u32 }
}

let hero = commands
    .spawn((
        Move::Idle,
        AnimationBlend::new(),                 // what the cross-fades are made with
        AnimateByState::<Move>::new()
            .with(Move::Idle, "Idle")          // the animations' names in Blender
            .with(Move::Walk, "Walk")
            .with(Move::Run, "Run")
            .with(Move::Jump, "Jump"),
        Transform::default(),
    ))
    .id();
scenes.spawn_under(character, hero, &mut commands);
```

From then on the game only writes the state. No system calls `player.play` or
`blend.cross_fade`:

```rust
fn decide(gamepads: Query<&Gamepad>, mut heroes: Query<&mut Move>) {
    let Some(pad) = gamepads.iter().next() else { return };
    for mut state in &mut heroes {
        *state = if pad.left_stick().length() < 0.3 {
            Move::Idle
        } else if pad.pressed(GamepadButton::West) {
            Move::Run
        } else {
            Move::Walk
        };
    }
}
```

Each frame, after your `Update` systems, the plugin compares the state's number with
the one it last set an animation for. Only when they differ does it start anything, so
writing the same state every frame (as above) restarts nothing. The change is a
cross-fade of 0.2 seconds; with no `AnimationBlend` on the entity the player switches
at once.

**More on an entry.** A name is the short form of a `StateClip`:

```rust
AnimateByState::<Move>::new()
    .with_blend(0.25)                                         // the table's own fade time
    .with(Move::Idle, "Idle")
    .with(Move::Walk, StateClip::named("Walk").paced())       // speed × the table's `pace`
    .with(Move::Run, StateClip::named("Run").with_speed(1.2).with_blend(0.15))
    .with(Move::Jump, StateClip::named("Jump").once().with_blend(0.0))   // once, at once
```

| On a `StateClip` | |
|---|---|
| `StateClip::named("Walk")`, `StateClip::number(n)` | The animation, by its name in Blender or its number from `scenes.animation` |
| `.with_speed(1.2)` | Its speed (1 unless set) |
| `.once()` | Played once, stopping on its last pose (it repeats unless set) |
| `.with_blend(0.15)` | Seconds the change to this state takes; 0 switches at once. Without it: the table's `with_blend`, 0.2 s unless set |
| `.paced()` | Its speed is multiplied by the table's `pace` every frame |
| `.driven()` | Never played: it shows the pose at the table's `time`, which the game writes. See [below](#a-clip-whose-time-the-game-sets-driven) |
| `.on_layer(slot, mask)`, `.with_weight(w)` | Played on a layer: see below |
| `StateClip::off()` | The state plays nothing: the player stops (on a layer: the layer fades out) |

**Feet that keep up with the ground.** `pace` is a field of the table that the game
writes; the speed of every `paced()` entry is multiplied by it each frame:

```rust
fn pace(mut heroes: Query<(&Velocity, &mut AnimateByState<Move>)>) {
    for (velocity, mut by_state) in &mut heroes {
        // The walk was animated for 1.4 metres a second.
        by_state.pace = velocity.0.length() / 1.4;
    }
}
```

**States that carry data.** `key` decides what counts as another state. Here a jump is
one state however much of it is left, so counting `left` down every frame does not
start the animation again:

```rust
#[derive(Component)]
enum Move { Idle, Walk, Run, Jump { left: f32 } }

impl StateKey for Move {
    fn key(&self) -> u32 {
        match self {
            Move::Idle => 0,
            Move::Walk => 1,
            Move::Run => 2,
            Move::Jump { .. } => 3,
        }
    }
}

// Any value of the state names its entry:
.with(Move::Jump { left: 0.0 }, StateClip::named("Jump").once())
```

To play a state's animation again while the state stays (a second jump straight after
the first), call `by_state.restart()`.

**Two state machines on one character.** A table can drive a
[layer](#layers-another-animation-on-part-of-the-body) instead of the whole body. Give
the character a second state, and a second table that names a layer slot and a mask:

```rust
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Upper { Relaxed, Aim }
impl StateKey for Upper {
    fn key(&self) -> u32 { *self as u32 }
}

commands.entity(hero).insert((
    Upper::Relaxed,
    AnimationLayers::new(),
    AnimateByState::<Upper>::new()
        .on_layer(0, BoneMask::from_bone("Torso"))   // slot 0, the torso and all under it
        .with_blend(0.25)
        .with(Upper::Aim, "Aim")
        .with(Upper::Relaxed, StateClip::off()),
));
```

`Upper::Aim` eases the layer in over a quarter of a second, on the masked bones only;
`Upper::Relaxed` eases it out again. The legs go on with whatever `Move` says: walk and
aim, run and aim, jump and aim, with no animation made for any pair. An entry can also
name a layer of its own (`StateClip::named("Wave").on_layer(1, ARM)`), and an entity
can have a table for each state type it has.

#### A clip whose time the game sets: `driven()`

Some animations are not played, they are *followed*. A vault over a wall must be
half-way through when the body is half-way over, however long the wall took. A
pull-up, a lever pulled by a held button, a door the character pushes open, a charge
that fills: in each the game has a number that says how far the move has got, and the
animation should show exactly that moment. A player that runs the animation at a speed
can only come close.

Mark the entry `driven()`, and write the time into the table:

```rust
AnimateByState::<Feat>::new()
    .with_blend(BLEND)
    .with(Feat::Waiting, "Idle")
    .with(Feat::PullUp, StateClip::named("Jump").driven().once()),
```

```rust
if let Some(mut by_state) = by_state {
    by_state.time = time;
}
```

That is `examples/states`: `Feat` is a third state machine of the example, and `time`
comes from the game's own clock (`feat_time`), which runs up to the animation's end and
back down again, something no player plays.

- **`driven()`** on the entry: the table still does everything else. It switches to
  the animation when the state becomes `Feat::PullUp` and cross-fades to it over the
  entry's blend time. It only never *plays* it: the animation's speed is 0.
- **`by_state.time`** is seconds into the animation, a public field of the table like
  `pace`. Every frame the state has a driven entry, the pose shown is the animation's
  pose at that time: during the cross-fade (the animation coming in stands at the
  game's time while the one going out plays on) and after it.
- **`once()`** decides what a time past the end shows: the last pose with it, round
  again from the start without it. Keep the time at 0 or above.
- A progress from 0 to 1 becomes a time by multiplying with the animation's length:
  `by_state.time = progress * scenes.animation_length(character, clip)`, or with a
  constant you know from Blender.
- On a layer (`.on_layer(slot, mask)` with `.driven()`) the layer's animation stands at
  the time: a hand on a lever while the legs walk.

**When the time is read.** Write it in `Update`. The table reads it in the engine's
jobs ([`Ps2Systems::Jobs`](reference.md#ps2systems), in `PostUpdate`), before the
frame's pose is mixed, so the pose on screen in a frame is the pose at the time written
in that frame. A system of your own in `PostUpdate` that writes it must say
`.before(Ps2Systems::Jobs)`. (As for a change of state: on an entity with neither an
`AnimationBlend` nor `AnimationLayers` it shows a frame later.) The example checks it
bone for bone: beside the driven figure stands one with a bare `AnimationPlayer` whose
time is set by hand to the same number, and on every one of 222 frames compared the two
skeletons are the same to 0.00001.

**Events are not sent.** A driven clip is set, not played through, so its
[animation events](#4-animation-events) do not fire. Send your own from the progress.

For a sprite the same word does the same: `StateFrames::range(8, 11).driven()` and
`sprite_by_state.time` ([2D](2d.md#frames-from-a-state-machine)).

**Try changing** (each row was tried in `examples/states`):

| Change | What the run says |
|---|---|
| Take `.driven()` off the entry | The jump plays by itself, once, at its own speed. The player's time is not the game's on any of the 240 frames, and the bones are up to 0.97 away from the figure set by hand. Two checks fail |
| Do not write `by_state.time` | The time stays 0: the figure fades to the jump's first pose and stands in it. Off the game's time on 238 of 240 frames, bones up to 1.22 away. Two checks fail |
| `FEAT_SECONDS` from 0.4 to 0.8, so that the time runs past the animation's end (0.4 s) | With `once()` the last pose is held: the bones still match the figure set by hand on every frame (0.000000). The player's own time stops at the end, so it is not the number written on 118 of the 240 frames, and the check that compares the two numbers fails; the pose check holds |
| The same, and `.once()` taken off | Past the end the animation goes round again from its start: the bones are up to 0.94 away from the figure that holds its last pose. Two checks fail |

**Common mistakes.**

- *Writing the time and forgetting `driven()`.* The entry plays by itself and `time`
  is not read.
- *Writing a progress from 0 to 1 as the time.* It is seconds: the animation would
  stand in its first second.
- *Writing the time in a system that runs after the engine's jobs* (in `PostUpdate`
  without `.before(Ps2Systems::Jobs)`, or in `Last`). It is read for the next frame's
  pose: one frame late.
- *Leaving the time where the last move ended.* `time` belongs to the table, not to
  an entry: when the state comes back to a driven entry, the first pose shown is at
  whatever `time` still holds. Write it in the frame you write the state.

Good to know:

- The table acts in the frame the state changes: your `Update` system writes the
  state, and the first mixed pose is on screen that frame. (On an entity with neither
  an `AnimationBlend` nor `AnimationLayers`, the switch shows a frame later.)
- A state that is not in the table changes nothing: what plays goes on.
- A blend mixes two animations. If the state changes while a cross-fade is under way,
  the new fade starts from whichever of the two is nearer to the pose on screen (the
  one with more than half the weight), with a small jump. Short fades (0.1 to 0.3 s)
  keep that rare.
- On a layer, going from one animation to another while the layer shows (aim to
  reload) switches at once; only the layer's weight is eased.
- A name the scene does not have plays nothing. `by_state.animation(&state)` gives the
  number a state's name was matched to (after the first frame), `None` if it was not.
- Nothing is allocated after the table is made. The work each frame is one comparison
  for each character, unless its entry is `paced()` (then its speed is set too).
- A game without `AnimateByState` has none of its code. A game with it has the code of
  `AnimationBlend` and `AnimationLayers` too, used or not. **Not run on a console yet.**
- For a 2D sprite, `SpriteAnimByState<S>` does the same with frames of a sheet:
  [2D](2d.md#frames-from-a-state-machine).
- `examples/states` shows all of it: a figure with a `Move` and an `Upper` state
  machine driven from the controller, a twin without the upper one to compare its
  bones with, a sprite on the same state, and a figure and a sprite whose `Feat` state
  has a driven entry.

## 4. Animation events

An event is a named moment in an animation: the frame a foot lands. Put
`AnimationEvents` on the player's entity and read the messages:

```rust
commands.entity(hero).insert(AnimationEvents::default());

fn footsteps(scenes: Res<Scenes>, mut audio: ResMut<Audio>, sounds: Res<Sounds>,
             mut events: MessageReader<AnimationEvent>) {
    for event in events.read() {
        if scenes.event_name(event) == "Step" {
            audio.play(sounds.step, 200);
        }
    }
}
```

**From Blender**: a custom property on any object of the collection (the armature is
the natural place), named `Event.<animation>.<name>`, whose value is the time in
seconds, or a list of times:

| Property (on the armature) | Value | Means |
|---|---|---|
| `Event.Walk.Step` | `[0.25, 0.75]` | "Step" a quarter and three quarters of a second into "Walk" |
| `Event.Attack.Hit` | `0.4` | "Hit" 0.4 s into "Attack" |

Seconds are frames divided by the scene's frame rate. Why not Blender's pose markers:
its glTF exporter does not write them. See
[From Blender to the PS2](BLENDER.md#animation-events).

**From code**, for files you cannot change or events that depend on the game:

```rust
let walk = scenes.animation(character, "Walk").unwrap();
scenes.add_animation_event(character, walk, 0.25, "Step");
```

Good to know:

- An event is sent each time the animation's time passes it, backwards too, and every
  time round a repeating animation. One at time 0 is sent when the animation starts.
- They arrive at most a frame after the pose that passed them was shown.
- With an `AnimationBlend`, the events are those of whichever animation has more than
  half the weight: a walk fading into a run does not step twice.
- `event.entity` says whose event it is; `scenes.animation_events(scene, animation)`
  lists an animation's events.

## 5. Attaching to a bone

Every bone is an entity that the animations move. A `BoneAttachment` makes its entity a
child of one, found by its Blender name:

```rust
commands.spawn((
    Mesh3d::new(sword, Color(200, 200, 210)),
    // `hero` is the entity the character was spawned under.
    BoneAttachment::new(hero, "Hand.R"),
    // Where the sword is in the hand: relative to the bone.
    Transform::from_xyz(0.0, 0.1, 0.0),
));
```

- The `Transform` is relative to the bone. A bone's own y axis runs along it, from its
  head to its tail.
- It can be spawned before the character: it attaches in the first frame the bone is
  there. If the scene has no object of that name, a line is printed once and the entity
  stays where it is.
- `.in_metres()` keeps the `Transform` in metres when the armature is scaled in
  Blender; without it, what hangs on a scaled armature is scaled too.
- To let go, remove the `ChildOf` (and the `BoneAttachment`); to move it to the other
  hand, insert a new `BoneAttachment`.
- It works for any named object of a scene, not only bones.
- It costs nothing per frame beyond being a child. The world position is ready in
  `GlobalTransform` after `PostUpdate`, like any child's.

## 6. Many copies

First, what copies cost today. A thousand entities with the same `Mesh3d` already share
the mesh's triangles; each copy that is in view costs a fixed hand-off to the vector
unit (sixteen quadwords of settings and three tags, however small the mesh), and each
is an entity: about 170 ns a frame for Bevy to keep (measured on a console), plus a
`Transform` passed down.

There are two ways to do better, for two cases.

**Scenery that never moves: one mesh.** `Mesh::repeated` makes one mesh of a copy at
each place. The triangles are laid out once and the fixed cost is paid per 110
triangles instead of per copy:

```rust
let places: Vec<Transform> = tuft_places();
let patch = meshes.get(tuft).unwrap().repeated(&places);
commands.spawn((Mesh3d::new(meshes.add(patch), Color(255, 255, 255)), Transform::default()));
```

It costs memory (144 bytes a triangle for every copy), and the copies are in view or
out of it together: make one such mesh per patch of ground, not one for the level.

**Copies that move, come and go: `Instances`.** One entity that holds the places of all
its copies, relative to its own `Transform`:

```rust
let crate_mesh = scenes.mesh_named(crates, "Crate").unwrap();  // or Mesh3d::new(..)
let mut field = Instances::new(crate_mesh, 200);               // room for 200, fixed
for n in 0..120 {
    field.push(Transform::from_xyz(n as f32 * 2.0, 0.0, 0.0));
}
commands.spawn((field, Transform::default()));
```

`push` answers `None` when it is full; `set(index, place)` moves a copy,
`swap_remove(index)` takes one out. Each copy is checked against the view on its own
and is drawn as any mesh is: same picture, same lighting. What it saves is the entity:
no `Transform` passed down per copy, no row in Bevy's tables, and the places in the
world are worked out only when something changed. What it does **not** save is the
hand-off to the vector unit, which stays one per copy in view: the vector-unit program
takes one matrix per batch, and it was not changed for this.

Measured on a PC (a release build; 500 copies of a 12-triangle crate, all in view, mean
of 50 frames; the scene around them is the same in all three):

| 500 crates as | Listing | Queueing for the vector unit | Meshes handed over | The frame's work |
|---|---|---|---|---|
| 500 entities | 6 µs | 417 µs | 593 | 13.2 ms |
| one `Instances` | 3 µs | 397 µs | 593 | 13.3 ms |
| one mesh (`Mesh::repeated`) | 0 µs | 105 µs | 94 | 12.6 ms |

Read it with care: a PC is not a console, most of the frame's work on a PC is the
software model of the graphics chip filling pixels, and the timings move by a few
percent from run to run. What it does show is where the cost is: in the per-copy
hand-off, which only the one mesh removes. **On a console none of the three has been
measured.** Expect `Instances` to save the entity's share (the 170 ns each, and the
transform pass) and the one mesh to save most of the queueing.

`FrameStats::instances` counts the copies handed to the renderer (before the view
check).

## 7. Feet on the ground

An animation is made on flat ground. On a step, one foot of a standing character hangs
in the air and the other sinks into the stair. A `FootIk` mends that every frame, after
the animation (and any `AnimationBlend`) has posed the bones and before the mesh is bent
to them. Put it on the entity the character was spawned under, the one whose
`Transform` is where its feet are:

```rust
let hero = commands.spawn(Transform::from_translation(start)).id();
scenes.spawn_under(strider, hero, &mut commands);
commands.entity(hero).insert(
    FootIk::new(
        "Hips",                                      // the bone that carries both legs
        [
            Leg::new("Thigh.L", "Shin.L", "Foot.L"), // thigh, shin, foot: Blender names
            Leg::new("Thigh.R", "Shin.R", "Foot.R"),
        ],
    )
    .reach(0.35, 0.35),                              // a foot moves at most 35 cm up or down
);
```

Each frame, for each leg:

1. the floor under the ankle is looked up in every loaded level's collision (a level
   from Blender, or one handed over with `Scenes::add_collision`);
2. the foot is to go up or down by how far that floor is above or below the character's
   own (its `Transform`), within the reach; where there is no floor it stays as the
   animation has it;
3. if a foot has to go down, the hips go down by as much, so that leg can reach;
4. the thigh and shin are turned (`two_bone_ik`, below) so the ankle comes to its new
   place. The knee bends the way the animation bends it; where the animation holds the
   leg straight, towards `pole` (forwards, +z, by default). The foot keeps the turn the
   animation gives it, so it stays level.

The animation's own steps are kept: a marching foot rises from the step it is on, not
from the floor the character stands on. Changes of the floor under a foot are followed
smoothly (`follow`, 15 a second by default), and `weight` mixes the whole with the
animation's own pose: set it towards 0 in a jump and back to 1 on landing. Nothing is
piled up from frame to frame: what the animation does not pose again is put back first.

An armature without foot bones (FFNano's skeleton ends at the shins) names the end of
the leg as a point along the shin: `Leg::without_foot("UpperLeg.L", "LowerLeg.L", 0.38)`.

`solved()` says how many feet were placed last frame, `rise()` how far each was moved.

**Two bones, any bones.** `two_bone_ik(root, mid, end, target, pole)` is the arithmetic
on its own: three joints in the world (shoulder, elbow, wrist), the point to reach, and a
direction for the elbow. It gives two turns in the world's axes: the first turns the
whole limb about `root`, the second the lower bone about the middle joint's new place.
`turn_in_parent(turn, parent_rotation)` makes a turn in the world into what to put
before a bone's own `Transform::rotation`. Out of reach the limb points straight at the
target; too close, it folds as far as it can. It uses no `acos` or `asin` (on the
console each would be a long call to a software routine): the law of cosines on squared
lengths, and the turns built from directions. It matches the textbook `acos` answer to
within a tenth of a millimetre (a unit test of 20 000 random limbs against it, worked out
in double precision).

**Cost.** For a character: two floor lookups, about a dozen places worked out from the
bones' parents, two solves (each a few square roots and two 3×3 frames made into
rotations), and the bones' rotations changed, which also makes Bevy pass their
transforms down again. A few hundred float operations a character; **not measured on a
console yet**. A game without a `FootIk` has none of its code.

## 8. Hands on points

[`HandIk`](reference.md#handik) does for the arms what `FootIk` does for the legs, with
the points given by the game: a ledge held while climbing, the top of a wall vaulted
over, a door handle. Put it on the same entity, naming the arms' bones; set its
`targets` every frame (`None` for an arm the animation alone should pose):

```rust
commands.entity(hero).insert(HandIk::new([
    // No hand bones: each hand is 0.25 m along its forearm.
    Leg::without_foot("UpperArm.L", "LowerArm.L", 0.25),
    Leg::without_foot("UpperArm.R", "LowerArm.R", 0.25),
]));

// Each frame, climbing ([`Climb`](collision.md#2e-climbing-the-body-on-a-spring)):
hand_ik.targets = climb.hands().map(Some);
foot_ik.weight = 0.0; // no floor under the feet while hanging
```

Each elbow bends towards `pole` (backwards, by default) and out to its own side. A hand
out of reach is put as near as the arm goes. It runs after the animations, the blends
and `FootIk`; `examples/climb` holds a figure's hands (it has no climbing animation) to
a ledge it hangs from, and checks they are within 3 cm of it.

## The example

`examples/extras` shows all six in one scene, runs a nine-second script and then checks
what was on screen: the cards' pixels on the camera's way round, the rock's mesh at each
distance, the fish's events counted, the box on its fin. Its Blender file is
`examples/extras/art/Extras.blend`.
