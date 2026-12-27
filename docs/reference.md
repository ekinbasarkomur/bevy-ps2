# Reference: the `bevy_ps2` plugin

Every public type of the `bevy_ps2` crate: what it is for, its fields and methods, and
a snippet. The list is checked against the crate's exports by `tools/check-docs.py`, so
nothing is missing; the exact signatures are in the generated API documentation
(`cargo doc -p bevy_ps2 --open`).

A game depends on `bevy_ps2` plus the individual Bevy crates it uses, with their default
features off (`bevy_ps2` switches on what they need):

```toml
[dependencies]
ps2-rt.workspace = true
bevy_ps2.workspace = true
bevy_app = { version = "0.20", default-features = false }
bevy_ecs = { version = "0.20", default-features = false }
bevy_input = { version = "0.20", default-features = false }
bevy_time = { version = "0.20", default-features = false }
bevy_transform = { version = "0.20", default-features = false }
bevy_math = { version = "0.20", default-features = false }
```

| Group | Types |
|---|---|
| [At a glance](#at-a-glance) | [Messages](#messages) · [Cargo features](#cargo-features) · [When the engine's work runs in a frame](#when-the-engines-work-runs-in-a-frame) |
| [The plugin](#the-plugin) | [`Ps2Plugin`](#ps2plugin) · [`small_app`](#small_app) |
| [Screen and frame](#screen-and-frame) | [`Display`](#display) · [`ClearColor`](#clearcolor) · [`Color`](#color) · [`FrameStats`](#framestats) · [`Profile`](#profile) |
| [2D](#2d) | [`Quad`](#quad) · [`Sprite`](#sprite) · [`Text`](#text) · [`TextureId`](#textureid) · [`Image`](#image) · [`ImageError`](#imageerror) · [`TileBody`](#tilebody) · [`Move2d`](#move2d) · [`TileKinds`](#tilekinds) · [`TileContact`](#tilecontact) · [`TileSide`](#tileside) · [`TileJumped`](#tilejumped) · [`TileLanded`](#tilelanded) · [`TileBumped`](#tilebumped) · [`sweep_tiles`](#sweep_tiles) · [`TileSweep`](#tilesweep) · [`TileHit`](#tilehit) |
| [3D](#3d) | [`Camera3d`](#camera3d) · [`Light`](#light) · [`Sun`](#sun) · [`Ambient`](#ambient) · [`PointLight`](#pointlight) · [`BlobShadow`](#blobshadow) · [`Sky`](#sky) · [`SkyPicture`](#skypicture) · [`Fog`](#fog) · [`NoFog`](#nofog) · [`Hidden`](#hidden) · [`DrawDistance`](#drawdistance) · [`DrawFrom`](#drawfrom) · [`DrawWithin`](#drawwithin) · [`OutOfDrawRange`](#outofdrawrange) · [`DrawDistanceStats`](#drawdistancestats) · [`Occlusion`](#occlusion) · [`Occluder`](#occluder) · [`Occluded`](#occluded) · [`OcclusionStats`](#occlusionstats) · [`OccluderBox`](#occluderbox) · [`HiddenVolume`](#hiddenvolume) · [`MAX_OCCLUDERS`](#max_occluders) · [`UvScroll`](#uvscroll) · [`Mesh`](#mesh) · [`Meshes`](#meshes) · [`MeshId`](#meshid) · [`Mesh3d`](#mesh3d) · [`AlphaMode`](#alphamode) · [`ObjError`](#objerror) |
| [Cameras](#cameras) | [`FollowCamera`](#followcamera) · [`Swing`](#swing) · [`FixedCamera`](#fixedcamera) · [`RailCamera`](#railcamera) · [`FirstPerson`](#firstperson) · [`CameraShake`](#camerashake) · [`CameraPriority`](#camerapriority) · [`CameraBlend`](#camerablend) · [`View`](#view) · [`SpringFollow`](#springfollow) · [`spring_toward`](#spring_toward) · [`Follow2d`](#follow2d) |
| [Scenes from Blender](#scenes-from-blender) | [`Scenes`](#scenes) · [`SceneId`](#sceneid) · [`SceneError`](#sceneerror) · [`AnimationPlayer`](#animationplayer) · [`Skin`](#skin) · [`Collision`](#collision) |
| [More for models](#more-for-models) | [`Billboard`](#billboard) · [`Lod`](#lod) · [`lods_from_names`](#lods_from_names) · [`Instances`](#instances) · [`AnimationBlend`](#animationblend) · [`AnimationLayers`](#animationlayers) · [`Layer`](#layer) · [`BoneMask`](#bonemask) · [`LayerMode`](#layermode) · [`Pick`](#pick) · [`MAX_LAYERS`](#max_layers) · [`MASK_NAMES`](#mask_names) · [`AnimateByState`](#animatebystate) · [`StateKey`](#statekey) · [`StateClip`](#stateclip) · [`ClipName`](#clipname) · [`AnimationEvents`](#animationevents) · [`AnimationEvent`](#animationevent) · [`BoneAttachment`](#boneattachment) · [`FootIk`](#footik) · [`Leg`](#leg) · [`Ankle`](#ankle) · [`HandIk`](#handik) · [`two_bone_ik`](#two_bone_ik) · [`turn_in_parent`](#turn_in_parent) |
| [Levels and loading](#levels-and-loading) | [`Levels`](#levels) · [`Loading`](#loading) · [`LoadMark`](#loadmark) · [`DisplayMark`](#displaymark) · [`MeshMark`](#meshmark) · [`LevelExit`](#levelexit) · [`Traveller`](#traveller) · [`PlaceAtSpawn`](#placeatspawn) · [`LevelPhase`](#levelphase) · [`LevelPhaseChanged`](#levelphasechanged) · [`LevelLoaded`](#levelloaded) · [`LevelUnloaded`](#levelunloaded) · [`LevelExitTaken`](#levelexittaken) · [`LevelFade`](#levelfade) · [`LevelFlowPlugin`](#levelflowplugin) |
| [Large worlds](#large-worlds) | [`Tiles`](#tiles) · [`TileCoord`](#tilecoord) · [`TileLoaded`](#tileloaded) · [`TileUnloaded`](#tileunloaded) · [`PieceSpawned`](#piecespawned) · [`PieceDespawned`](#piecedespawned) · [`TileStats`](#tilestats) |
| [Collision and movement](#collision-and-movement) | [`Hit`](#hit) · [`Ledges`](#ledges) · [`Ledge`](#ledge) · [`LedgePoint`](#ledgepoint) · [`LedgeRules`](#ledgerules) · [`vault_check`](#vault_check) · [`LedgeMove`](#ledgemove) · [`Vault`](#vault) · [`Grab`](#grab) · [`Climber`](#climber) · [`Climb`](#climb) · [`ClimbInput`](#climbinput) · [`ClimbRules`](#climbrules) · [`ClimbState`](#climbstate) · [`Spring`](#spring) · [`SpringStep`](#springstep) · [`Rope`](#rope) · [`RopeCollide`](#ropecollide) · [`RopePin`](#ropepin) · [`RopePoints`](#ropepoints) · [`Ragdoll`](#ragdoll) · [`RagdollBody`](#ragdollbody) · [`RagdollBone`](#ragdollbone) · [`RagdollFrame`](#ragdollframe) · [`RagdollHinge`](#ragdollhinge) · [`Collider`](#collider) · [`Shape`](#shape) · [`Overlaps`](#overlaps) · [`OverlapStarted`](#overlapstarted) · [`OverlapEnded`](#overlapended) · [`Character`](#character) · [`CharacterShape`](#charactershape) · [`MoveIntent`](#moveintent) · [`CharacterState`](#characterstate) · [`MoveOverride`](#moveoverride) · [`MovePush`](#movepush) · [`Momentum`](#momentum) · [`FaceMovement`](#facemovement) · [`MoveRelativeTo`](#moverelativeto) · [`Jumped`](#jumped) · [`Landed`](#landed) · [`HeldAtLedge`](#heldatledge) · [`WalkOn`](#walkon) · [`collision_for`](#collision_for) · [`register_message`](#register_message) · [`LineOfSight`](#lineofsight) · [`SightTarget`](#sighttarget) · [`Seen`](#seen) · [`SightChanged`](#sightchanged) · [`sees`](#sees) · [`GroundProbe`](#groundprobe) · [`Ground`](#ground) |
| [Behaviour from custom properties](#behaviour-from-custom-properties) | [`Properties`](#properties) · [`Value`](#value) · [`SpawnPoint`](#spawnpoint) · [`Rotate`](#rotate) · [`ColliderMarker`](#collidermarker) · [`PropSpawn`](#propspawn) |
| [Kinds, fields and spawners](#kinds-fields-and-spawners) | [`Kind`](#kind) · [`KindOf`](#kindof) · [`UnknownKind`](#unknownkind) · [`KindCommands`](#kindcommands) · [`Model`](#model) · [`Field`](#field) · [`FieldType`](#fieldtype) · [`Unit`](#unit) · [`Asset`](#asset) · [`Fields`](#fields) · [`KindInfo`](#kindinfo) · [`KindShape`](#kindshape) · [`Ready`](#ready) · [`SceneReady`](#sceneready) · [`Spawner`](#spawner) · [`SpawnedBy`](#spawnedby) · [`Spawned`](#spawned) · [`SpawnedGone`](#spawnedgone) |
| [Sound](#sound) | [`Audio`](#audio) · [`Sound`](#sound-1) · [`SoundId`](#soundid) · [`Voice`](#voice) · [`MusicError`](#musicerror) · [`Group`](#group) · [`Volumes`](#volumes) · [`Playback`](#playback) · [`SoundEmitter`](#soundemitter) · [`SoundListener`](#soundlistener) |
| [Input](#input) | [`Port`](#port) · [`Controllers`](#controllers) · [`DeadZone`](#deadzone) · [`Actions`](#actions) · [`ActionMap`](#actionmap) · [`Action`](#action) · [`Binding`](#binding) · [`PlayerInput`](#playerinput) · [`ActionState`](#actionstate) · [`MoveFromAction`](#movefromaction) · [`Recording`](#recording) · [`RecordingError`](#recordingerror) · [`self_play`](#self_play) · [`self_play_asked`](#self_play_asked) |
| [Saves](#saves) | [`Saves`](#saves-1) · [`SaveError`](#saveerror) · [`SaveData`](#savedata) · [`SaveWriter`](#savewriter) · [`SaveReader`](#savereader) · [`Slot`](#slot) · [`SlotInfo`](#slotinfo) · [`SUMMARY_MAX`](#summary_max) · [`AutosavePlugin`](#autosaveplugin) · [`Autosave`](#autosave) · [`Autosaved`](#autosaved) · [`SaveNotice`](#savenotice) · [`SettingsPlugin`](#settingsplugin) · [`SettingsFile`](#settingsfile) |
| [Time, tweens and random numbers](#time-tweens-and-random-numbers) | [`Delay`](#delay) · [`Cooldown`](#cooldown) · [`Tween`](#tween) · [`Ease`](#ease) · [`Repeat`](#repeat) · [`Rng`](#rng) |
| [Debugging](#debugging) | [`DebugPlugin`](#debugplugin) · [`DebugDraw`](#debugdraw) · [`DebugOverlay`](#debugoverlay) · [`OverlayReadout`](#overlayreadout) · [`FlyCamera`](#flycamera) · [`DebugTime`](#debugtime) · [`DebugKeys`](#debugkeys) |
| [Menus and HUDs](#menus-and-huds) | [`UiPlugin`](#uiplugin) · [`UiInput`](#uiinput) · [`UiActions`](#uiactions) · [`Menu`](#menu) · [`MenuItem`](#menuitem) · [`Widget`](#widget) · [`MenuStyle`](#menustyle) · [`MenuChosen`](#menuchosen) · [`MenuChanged`](#menuchanged) · [`MenuBack`](#menuback) · [`NineSlice`](#nineslice) · [`Bar`](#bar) · [`Anchor`](#anchor) · [`SafeArea`](#safearea) · [`Fade`](#fade) · [`FadeCovered`](#fadecovered) · [`FadeFinished`](#fadefinished) · [`TextBox`](#textbox) · [`TextBoxFinished`](#textboxfinished) |

Things a game uses that are *not* in this crate: Bevy's own `App`, `Commands`, `Query`,
`Res`, `Time`, `Transform`, `GlobalTransform`, `Name`, `Gamepad` (see [Input](input.md));
and from `ps2-rt`: `entry!`, `println!`, `test::Checks` (see [Testing](testing.md)),
`fs` (see [Assets](assets.md)), `heap`, `float` and `vu0` (Bevy's vector maths on the
console's vector unit, see [Vector maths on VU0](vu0.md)).

## At a glance

Three lists that cut across the groups below.

### Messages

Everything the engine tells a game is a Bevy message: read it in a system with a
`MessageReader<T>`. A message is there for the frame it was sent in and the one after.
Those the engine's jobs write after `Update` (overlaps, `Landed`, `Jumped`, animation
events) are read by a system in `Update` in the next frame, or in the same frame by a
system in `PostUpdate` ordered after the jobs that write them
([`Ps2Systems`](#ps2systems)).

| Message | Sent when | Fields | Sent by |
|---|---|---|---|
| [`OverlapStarted`](#overlapstarted) | Two colliders begin to overlap | `a`, `b`: the two entities | [`Ps2Plugin`](#ps2plugin), once a game has a [`Collider`](#collider) |
| [`OverlapEnded`](#overlapended) | They stop overlapping, or one of them is gone | `a`, `b` | the same |
| [`AnimationEvent`](#animationevent) | An animation passes a named moment | `entity`, `scene`, `animation`, `event` | [`Ps2Plugin`](#ps2plugin), for entities with [`AnimationEvents`](#animationevents) |
| [`SpriteAnimationFinished`](#spriteanimationfinished) | A sprite animation that does not repeat reaches its last frame | `entity` | [`Ps2Plugin`](#ps2plugin) |
| [`MenuChosen`](#menuchosen) | Confirm was pressed on a menu's item | `menu`, `item`, `index` | [`UiPlugin`](#uiplugin) |
| [`MenuChanged`](#menuchanged) | A toggle or a slider of a menu changed | `menu`, `item`, `index`, `value` | [`UiPlugin`](#uiplugin) |
| [`MenuBack`](#menuback) | Back was pressed in a menu | `menu` | [`UiPlugin`](#uiplugin) |
| [`FadeCovered`](#fadecovered) | A fade covers the whole screen | none | [`UiPlugin`](#uiplugin) |
| [`FadeFinished`](#fadefinished) | A fade has ended: the screen is clear again | none | [`UiPlugin`](#uiplugin) |
| [`TextBoxFinished`](#textboxfinished) | The player dismissed a text box's last page | `entity` | [`UiPlugin`](#uiplugin) |
| [`Autosaved`](#autosaved) | An autosave was written, or could not be | the `Result` | [`AutosavePlugin`](#autosaveplugin) |
| [`Ready`](#ready) | A spawned scene is set up: components, kinds, references | `root`, `scene` | The first `app.kind`, `add_kind` or `property` |
| [`Spawned`](#spawned) | A spawner made one | `spawner`, `entity`, `number` | The first [`Spawner`](#spawner) |
| [`SpawnedGone`](#spawnedgone) | One that a spawner made was despawned | `spawner`, `entity` | The first [`Spawner`](#spawner) |

```rust
fn collect(mut started: MessageReader<OverlapStarted>, coins: Query<(), With<Coin>>, mut commands: Commands) {
    for overlap in started.read() {
        if coins.contains(overlap.b) {
            commands.entity(overlap.b).despawn();
        }
    }
}
```

Bevy's own `GamepadConnectionEvent` (a controller was plugged in or pulled out) and
`GamepadRumbleRequest` (which a game *writes*, to shake a controller) are messages too:
see [Input](input.md).

### Cargo features

`bevy_ps2` has five, all off unless asked for: `window` (the PC build in a window;
`./x pc <game> --run` switches it on), `debug` ([the debugging tools](#debugging)),
`frame-log` (sums the timing counters over a run, for measuring), `reflect` (Bevy's
reflection, about 430 KiB of a console program) and `describe` (for the tools: a game
built with it writes the list of its kinds and properties; `./x props` uses it). The table with what each costs and how
to switch it on is in
[Settings and environment variables](settings.md#5-cargo-features).

### When the engine's work runs in a frame

Most of what the engine does each frame is a *job*: a function that is only part of a
game that uses the component it is for (see
[Program size](inside/program-size.md#2-the-fix-features-become-jobs)). Jobs run at
three moments, and within a moment in a fixed order. A game's own systems in `Update`
run between the first and the second.

| When | Order | What runs |
|---|---|---|
| Early: `PreUpdate`, after Bevy has taken in the frame's input | as first used | What a resource's method asked for: an [`ActionMap`](#actionmap)'s bindings, a [`Levels`](#levels) switch, [`Tiles`](#tiles) |
| | last, in the order their components first appeared | What reads the early jobs' results: the level flow ([`LevelPhase`](#levelphase)), and each entity's [`ActionState`](#actionstate) filled from the frame's actions |
| After `Update`, before transforms go down to children | 1 | Animations pose the objects of scenes ([`AnimationPlayer`](#animationplayer), blends, layers) |
| | 2 | [`Rotate`](#rotate) turns objects |
| | 3 | Characters and bodies are moved by what they intend: [`MoveIntent`](#moveintent), [`TileBody`](#tilebody) |
| | 4, in the order their components first appeared | Tweens, delays, cooldowns, attachments, cameras and the rest |
| | 5 | Bones moved by simulation: [`Ragdoll`](#ragdoll) |
| | last | What changes a finished pose: [`FootIk`](#footik), [`HandIk`](#handik); and [`Rope`](#rope)s, whose pins are then where this frame put them |
| Late: after every entity's place in the world is known | first | [`Skin`](#skin): meshes are bent to their bones |
| | then, in the order their components first appeared | What only gathers for drawing or reads places: billboards, instances, [`Lod`](#lod), tile maps, text, particles, shadows, lights, the sky, sound emitters, collider overlaps, the cameras' shake and blends |
| | then | What a hit sets off in its own frame: every [`Blast`](#blast) that is due, and the blasts of [`BlastOnHit`](#blastonhit) |
| | after the late jobs (not the engine's: systems of the example library `rules`, in a game that adds their plugins) | [`HurtScale`](rules-reference.md#hurtscale) and [`Resistance`](rules-reference.md#resistance) scale the frame's hits, then [`Health`](rules-reference.md#health) takes them, then [`HealOnTouch`](rules-reference.md#healontouch) reads the frame's overlaps ([Rules: when the rules run](rules.md#when-the-rules-run)) |
| | last but one of what is drawn | A [`DrawDistance`](#drawdistance) or [`DrawWithin`](#drawwithin) takes out of the frame's drawing what is too far away |
| | last of what is drawn | An [`Occlusion`](#occlusion) takes out what stands wholly behind an [`Occluder`](#occluder), from where the camera is this frame |

A game does not set these. They matter when a system of the game must see the result:
a system in `Update` sees last frame's poses, and one in `PostUpdate` after the
transforms are passed down sees this frame's. The three moments have names a game can
order its own systems against: [`Ps2Systems`](#ps2systems). The same from the game's
side, with where to put a system for each need:
[The engine's place in the frame](lifecycle/engine.md).

## The plugin

### `Ps2Plugin`

Add it to the app and the app runs on a PS2, a PC and the web.

```rust
#![no_std]
use bevy_app::prelude::*;
use bevy_ps2::Ps2Plugin;

ps2_rt::entry!(main);

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}
```

What it sets up:

| | |
|---|---|
| Runner | One `App::update()` per TV frame (50 Hz PAL, 60 Hz NTSC); ends when a system sends `AppExit` |
| Time | What Bevy's `TimePlugin` sets up (added by `Ps2Plugin` itself, so a game does not add the plugin), driven by the CPU's cycle counter on the console. On PC and web the clock moves exactly one TV frame per frame. With [`Clock::Frame`](#clock) it steps one TV frame per update everywhere |
| Input | The controllers in ports 1 and 2 as `Gamepad` entities, each with a [`Port`](#port), filled in by the plugin (not Bevy's `InputPlugin`); `GamepadConnectionEvent` when one is plugged in or pulled out; Bevy's `GamepadRumbleRequest` drives their motors |
| Transforms | `GlobalTransform` for every entity, passed down from parents each frame (skipping trees in which nothing moved) |
| Resources | [`Display`](#display), [`ClearColor`](#clearcolor), [`FrameStats`](#framestats), [`Meshes`](#meshes), [`Scenes`](#scenes), [`Levels`](#levels), [`Audio`](#audio), [`Light`](#light), [`Controllers`](#controllers), [`Actions`](#actions), [`Rng`](#rng), [`Overlaps`](#overlaps), [`Camera2d`](#camera2d), [`View`](#view). The plugin inserts each of them itself, the [`ClearColor`](#clearcolor) as black: one inserted before the plugin is added is replaced, so insert yours after `add_plugins(Ps2Plugin)` |
| Systems | Controller reading in `First`; drawing, sound, rumble and the wait for the next frame in `Last`; and three small systems that run the work of the features a game uses: level switches and actions in `PreUpdate`, once the controllers have been read; animation, tweens, timers and `Rotate` in `PostUpdate`, then transforms, then bones, overlaps, sound in space and the lists the renderer draws from (tile maps, styled text, shadows, lamps, fog, sky) |
| Only what is used | The work of a feature starts when the game first uses it: when the first entity gets the component (an `AnimationPlayer`, a `Collider`, a `TileMap`, a `Fog`...), or at the first call (`Levels::switch_to`, `Actions::bind`). Until then the feature takes no time in a frame, and its code is not in the program ([Performance](performance.md#what-a-game-pays-for-what-it-does-not-use)) |

### `Ps2Systems`

The names of the engine's own systems, for ordering a game's systems against them with
`.before(..)` and `.after(..)`.

| Name | Schedule | The engine's system |
|---|---|---|
| `Ps2Systems::ReadInput` | `First` | Reads the controllers into the `Gamepad`s |
| `Ps2Systems::EarlyJobs` | `PreUpdate` | The early jobs: [`Levels`](#levels), [`Tiles`](#tiles), the action map, the level flow. ([`UiPlugin`](#uiplugin)'s menus run after it) |
| `Ps2Systems::Jobs` | `PostUpdate`, before Bevy's `TransformSystems::Propagate` | The jobs: animations, [`Rotate`](#rotate), characters with a [`MoveIntent`](#moveintent), tweens, timers, cameras, and last of all what corrects a finished pose: `FootIk`, `HandIk` and [`Rope`](#rope)s |
| `Ps2Systems::LateJobs` | `PostUpdate`, after `TransformSystems::Propagate` | The late jobs: bones, collider overlaps and their messages, the lists for drawing |
| `Ps2Systems::Draw` | `Last` | Sends the frame to the graphics chip |
| `Ps2Systems::Present` | `Last`, after `Draw` | Waits for the TV and shows the picture |

What is in each list of jobs, and in which order:
[When the engine's work runs in a frame](#when-the-engines-work-runs-in-a-frame).

```rust
use bevy_ps2::Ps2Systems;
use bevy_transform::TransformSystems;

app.add_systems(
    PostUpdate,
    (
        // A camera of the game's own: after the engine has walked the characters and
        // moved the tweens, before transforms are passed down to children.
        my_camera
            .after(Ps2Systems::Jobs)
            .before(TransformSystems::Propagate),
        // Reads `OverlapStarted` in the frame the overlap began.
        hits.after(Ps2Systems::LateJobs),
    ),
)
// The game's state follows the level flow in the same frame.
.add_systems(PreUpdate, follow.after(Ps2Systems::EarlyJobs))
// Sees this frame's buttons; `.before(..)` would see last frame's.
.add_systems(First, read_pad.after(Ps2Systems::ReadInput));
```

- Most systems need none of this: in `Update` the controller has been read and nothing
  of the engine's has moved yet.
- A name orders only against systems of its own schedule. `.after(Ps2Systems::Jobs)`
  on a system in `Update` compiles and orders nothing.
- They are names to order against (on a system, a tuple of systems, or a set of the
  game's own in `configure_sets`). They are not sets: `.in_set(Ps2Systems::Jobs)` and a
  `run_if` on one do not compile. What the engine moves is stopped with the clock
  ([Pausing](lifecycle/pause.md)), not by stopping its systems.
- Cost: none for a game that names none (the size guard's `hello`, `quads` and `rally`
  are byte for byte the size they were). Each name stands for a system the engine has
  anyway; nothing was added to the schedules.

Guide: [The engine's place in the frame: Ordering against the engine](lifecycle/engine.md#ordering-against-the-engine).

### `small_app`

`bevy_ps2::small_app()` is `App::new()` without Bevy's list of reflected types: the
same schedules and messages. It matters only in a game built with this crate's
`reflect` feature, where it is about 400 KB less of program on the console. With the
feature off, which is the default, `App::new()` makes no such list and `small_app()`
returns `App::new()`: nothing is saved. See
[Performance](performance.md#what-a-game-pays-for-what-it-does-not-use).

```rust
bevy_ps2::small_app().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
```

`App::register_type` still works on it. What is missing are the entries `App::new()`
makes by itself, for the number types and `String`.

Reflection is off unless a game turns on `bevy_ps2`'s `reflect` feature. Without it
`App::new()` makes no list of reflected types at all, is already as small, and
`small_app()` is the same as `App::new()`; `App::register_type` and `#[derive(Reflect)]`
need the feature.

[`Saves`](#saves-1) is the one resource a game inserts itself, because it needs the
game's ID. [`AutosavePlugin`](#autosaveplugin) and [`SettingsPlugin`](#settingsplugin)
are plugins of their own, for the games that want them.

On a PC the plugin also sets up the stand-in for the TV (`bevy_ps2::desktop`): the pause
between frames, `PS2_DUMP`, and, when the crate is built with its `window` feature
(`./x pc <game> --run`), a window with keyboard, mouse and sound. A PC program without the
plugin gets the same by calling `bevy_ps2::desktop::install()` from its `main`, before
the game starts; the module does not exist on the console or the web.

The TV standard, the clock and the shape of the picture are the console's own, real time
and 4:3 unless a [`DisplaySettings`](#displaysettings) was inserted before the plugin.

Your systems go in `Startup` and `Update` as in any Bevy app. A system that looks at
the *finished* previous frame (the checks in the examples) goes in `First`.

## Screen and frame

### `Display`

Resource. The screen and its textures.

| Member | |
|---|---|
| `screen: ps2_gs::Screen` | `screen.width` (always 640), `screen.height` (512 PAL, 448 NTSC), `screen.region` (a [`Region`](#region)) |
| `hz() -> u32` | Pictures, and updates of the game, a second: 50 on a PAL screen, 60 on an NTSC one |
| `clock() -> Clock` | What `Time` follows, as chosen in [`DisplaySettings`](#displaysettings) |
| `aspect() -> Aspect` | The shape of the TV the picture is drawn for |
| `set_aspect(Aspect)` | Draws for a TV of another shape from the next frame on; see [`Aspect`](#aspect) |
| `load_texture(width, height, &pixels) -> TextureId` | A texture from pixels made in code. Sides must be powers of two: 4 to 512 wide and up to 512 high (anything else panics); each pixel is `0xAABBGGRR` with alpha `0x80` opaque and 0 transparent |
| `load_image(&Image) -> TextureId` | A decoded image of any size up to 512x512; one with at most 256 colours becomes a palette texture, a quarter of the size |
| `load_image_asset(name) -> Result<TextureId, ImageError>` | One of the game's `.qoi` pictures, by its name in `assets/` |
| `load_image_file(path) -> Result<TextureId, ImageError>` | A `.qoi` file by full path (`host:hero.qoi`, `mass:/art/hero.qoi`) |
| `texture_size(texture) -> (u32, u32)` | The picture's width and height in pixels; (0, 0) for a texture that has been unloaded |
| `has_texture(texture) -> bool` | Whether the texture is still loaded |
| `mark() -> DisplayMark`, `unload_since(mark)` | Unloads every texture and font loaded since the mark was taken and gives their video memory back; see [Levels and loading](#levels-and-loading) |
| `load_font_image(&Image, cell) -> FontId` | A font from a picture of 16 by 6 cells of `cell` texels, widths measured from it; see [`FontId`](#fontid) |
| `load_font(texture, cell, &widths) -> FontId` | The same from a texture, with the 95 widths given |
| `measure_text(text, scale, &TextStyle) -> (i32, i32)` | Width and height in pixels a text takes with that style |
| `free_texture_kb() -> u32` | Kilobytes of video memory still free for textures |
| `video_memory_kb() -> u32` | Kilobytes of video memory in all: 4096 on a console; more only in a PC or web run started with more for an experiment ([Three platforms](PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments)) |
| `uses_vu1() -> bool` | Whether 3D vertex work runs on the vector unit (false: on the main CPU) |

```rust
fn setup(mut commands: Commands, mut display: ResMut<Display>) {
    let hero = display.load_image_asset("hero.qoi").expect("hero.qoi is missing");
    let (width, height) = display.texture_size(hero);
    commands.spawn((
        Sprite::new(hero, Vec2::new(width as f32, height as f32)),
        Transform::from_xyz(0.0, 0.0, 1.0),
    ));
}
```

Video memory is 4 MB for everything. After the two screen buffers about 1.5 MB is left
for textures in a 2D game and 0.9 MB in a 3D one (the depth buffer takes 640 KB).
Running out panics with `out of video memory: …`, on every platform alike. Textures
cannot be freed one by one, only all that were loaded since a mark
(`Display::unload_since`, or a whole level's with [`Levels`](#levels)).

### `DisplaySettings`

Resource the game inserts **before** `Ps2Plugin`, which opens the screen with it.
Without one, everything is as it always was. Inserted later it does nothing, and the
program says so. The guide is [Display options](display.md).

| Field | |
|---|---|
| `region: Option<Region>` | The TV standard. `None`: the console's own (PC and web: PAL, or `PS2_REGION`). `Some`: that one on any console |
| `clock: Clock` | What `Time` follows |
| `aspect: Aspect` | The shape of the TV the picture is drawn for at the start |

```rust
App::new()
    .insert_resource(DisplaySettings {
        clock: Clock::Frame,
        aspect: Aspect::Wide,
        ..Default::default()
    })
    .add_plugins(Ps2Plugin)
```

### `Region`

`ps2_gs::Region`, also exported from `bevy_ps2`. `Region::Pal`: 640x512 at 50 Hz.
`Region::Ntsc`: 640x448 at 60 Hz. `hz()` gives the 50 or 60.

Guide: [Display options: PAL or NTSC](display.md#pal-or-ntsc).

### `Clock`

| | |
|---|---|
| `Clock::Real` | Real time (the default): a late frame counts for as long as it took |
| `Clock::Frame` | Every update moves `Time` by exactly one TV frame (1/50 s or 1/60 s) and `FixedUpdate` runs once per update. The same run gives the same numbers every time; a late frame slows the game down instead of making it jump. It is Bevy's `TimeUpdateStrategy::ManualDuration` with a fixed step of the same length |

Guide: [Display options: The clock](display.md#a-clock-that-steps-one-tv-frame).

### `Aspect`

| | |
|---|---|
| `Aspect::Standard` | A 4:3 TV (the default) |
| `Aspect::Wide` | A TV set to 16:9: the same frame buffer, stretched sideways by the TV. The 3D camera sees a third more to the sides; 2D is unchanged and so looks a third wider |
| `ratio() -> f32` | Width over height of the TV's picture: 4/3 or 16/9 |
| `squeeze() -> f32` | What to multiply a 2D width by to keep its shape on the TV: 1, or 0.75 at `Wide` |

Guide: [Display options: A wide screen](display.md#a-wide-screen).

```rust
fn round_on_any_tv(display: Res<Display>, mut dials: Query<&mut Quad, With<Dial>>) {
    for mut dial in &mut dials {
        dial.size.x = 64.0 * display.aspect().squeeze();
    }
}
```

### `ClearColor`

Resource: `ClearColor(pub Color)`. The colour the screen is cleared to before each
frame; black by default.

Guide: [Fog, glows and moving textures: Make the horizon join](effects/fog.md#make-the-horizon-join).

```rust
app.insert_resource(ClearColor(Color(120, 170, 230)));
```

### `Color`

`Color(pub u8, pub u8, pub u8)`: red, green, blue, each 0 to 255, as they appear on the
TV. (It is `ps2_gs::Rgb` under another name.) `color.pixel()` gives the value as it is
stored in the framebuffer, for comparing with pixels read back in a test.

Guide: [Time, tweens and random numbers: Tweens](time/tweens.md#tweens).

### `FrameStats`

Resource. Counts and timings of the previous frame, for on-screen meters and checks.

Guide: [Display options: The clock](display.md#a-clock-that-steps-one-tv-frame).

| Field | |
|---|---|
| `frame: u32` | Frames presented so far |
| `work_micros: u32` | Microseconds of work in the last frame (all systems and drawing, not the wait for the next frame). Must stay under 20,000 (PAL) or 16,667 (NTSC) to hold full frame rate. **Only meaningful on the PS2** |
| `period_micros: u32` | Microseconds between the last two frames: the real frame period |
| `quads`, `sprites`, `texts: u32` | How many of each were drawn |
| `tiles: u32` | Tiles of [`TileMap`](#tilemap)s drawn: the ones on screen that are not empty |
| `billboards: u32` | [`Billboard`](#billboard)s drawn: the ones in view |
| `instances: u32` | Copies handed to the renderer by [`Instances`](#instances), before the view check (and after a [draw distance](#drawdistance) has left some out) |
| `lod_reduced: u32` | Entities with a [`Lod`](#lod) that show a coarser mesh than their finest |
| `particles: u32` | Particles of [`Emitter`](#emitter)s sent to the graphics chip |
| `triangles: u32` | 3D triangles handed to the graphics hardware: every triangle of each mesh in view (the vector unit drops the ones facing away or outside), plus the pieces the CPU cut from triangles that cross the edge of the view |
| `draw_3d_micros`, `draw_2d_micros: u32` | The part of `work_micros` spent drawing 3D and 2D |
| `profile: Profile` | Where the time went, in more detail |

```rust
fn meter(stats: Res<FrameStats>, mut texts: Query<&mut Text, With<Meter>>) {
    if stats.frame % 25 == 0 {
        for mut text in &mut texts {
            text.text = format!("{} US", stats.work_micros);
        }
    }
}
```

### `Profile`

Part of [`FrameStats`](#framestats): microseconds of the last frame by what was being
done. See [Performance](performance.md) for how to read it, and `examples/stress`.

| Field | |
|---|---|
| `systems_micros` | Everything before drawing. It is the sum of the next three |
| `early_micros` | From the start of the frame to the start of `PreUpdate`: the clock, the controller, Bevy's bookkeeping |
| `update_micros` | From there to the start of `PostUpdate`: the game's own systems |
| `late_micros` | From there to the start of drawing: animation, passing transforms down, bones |
| `collect_micros` | Listing what there is to draw |
| `cpu_micros`, `cpu_meshes` | Meshes at the edge of the view, whose crossing triangles the main CPU cuts: the time, and how many |
| `cpu_reasons: [u32; 3]` | Why they were on the CPU: reached the near plane; were mirrored (a negative scale); reached the sides of what the graphics chip can draw |
| `vu1_queue_micros`, `vu1_meshes` | Handing meshes to the vector unit: the time, and how many |
| `vu1_wait_micros` | Sending the queue and waiting for the vector unit and the graphics chip to finish |
| `culled_meshes` | Meshes skipped because they were out of view |
| `culled_2d` | Quads and 2D sprites skipped because nothing of them was on the screen |
| `culled_billboards` | Billboards skipped because they were out of view: nearer than the near distance, beyond the far one, or wholly off the sides of the screen |
| `particle_step_micros` | [`Emitter`](#emitter)s: moving their particles on and listing them (part of `late_micros`) |
| `particle_draw_micros` | Sending the particles to the graphics chip (part of `draw_3d_micros` for 3D emitters, of `draw_2d_micros` for 2D ones) |

## 2D

In 2D, (0, 0) is the centre of the screen, +x is right, +y is up, and one unit is one
pixel. Quads, sprites and text are centred on their `Transform`'s translation (a tile
map starts at it); a higher `translation.z` is drawn on top, and that is the whole
layer rule. All 2D is drawn after, and over, the 3D scene. `Transform::scale` scales
quads and sprites. An entity with a parent is placed by its `GlobalTransform`, so it
follows the parent. The [`Camera2d`](#camera2d) scrolls all of it.

The guide to the parts below, step by step, is [2D games](2d.md). `Flip`, `SpriteSheet`,
`SpriteAnimation`, `TileMap`, `Camera2d`, `Parallax`, `TextStyle` and `FontId` are shown by
`examples/tiles` (28 of its 29 checks passed on a console on 27 December 2026; a sprite was a
pixel off, which is mended and has not run there again), and `TileBody`, `Move2d`, `TileKinds`
and `TileContact` by `examples/platformer` (passed there).

### `Quad`

Component. A filled rectangle. Solid; with a [`Blend`](#blend) beside it, its colour is
added to or taken away from what is behind it instead.

Guide: [Cameras: A marker over a character's head](camera/more-cameras.md#a-marker-over-a-characters-head).

| Field | |
|---|---|
| `size: Vec2` | Width and height in pixels |
| `color: Color` | |

```rust
commands.spawn((
    Quad { size: Vec2::new(84.0, 12.0), color: Color(240, 236, 220) },
    Transform::from_xyz(0.0, -220.0, 1.0),
));
```

`examples/quads` (500 of them), `examples/bricks` (a whole game of them),
`examples/sparks` (as particles).

### `Sprite`

Component. A textured rectangle, blended over what is behind it by the texture's alpha
(or, with a [`Blend`](#blend) beside it, added to it or taken away from it).

Guide: [2D games: Sprite sheets and animation](2d/sheets-and-tiles.md#sprite-sheets-and-animation).

| Field | |
|---|---|
| `texture: TextureId` | From one of [`Display`](#display)'s loaders |
| `size: Vec2` | Width and height on screen; the texture is stretched to fit, without smoothing |
| `region: Option<(u32, u32, u32, u32)>` | The part of the texture to show, as (left, top, right, bottom) in texels; `None` is all of it. This is how one texture holds many animation frames |
| `tint: Color` | Multiplies the texture's colour; white leaves it unchanged |
| `opacity: u8` | 255 is as opaque as the texture says, 0 invisible |

`Sprite::new(texture, size)` is the whole texture, untinted and opaque.

```rust
// Frame 3 of a sheet of 16x16 frames side by side, drawn three times as large.
commands.spawn((
    Sprite { region: Some((48, 0, 64, 16)), ..Sprite::new(sheet, Vec2::splat(48.0)) },
    Transform::from_xyz(0.0, 0.0, 2.0),
));
```

`examples/sprites` (sizes, tints, opacity), `examples/forage` (animation frames),
`examples/pictures` (pictures from files).

### `Blend`

Component, beside a [`Quad`](#quad), a [`Sprite`](#sprite) or a [`Mesh3d`](#mesh3d): how
it is mixed with what is already drawn behind it. An entity without it is drawn as
always. The guide is [Blend modes: glow and shade](effects/blend-modes.md#blend-modes-glow-and-shade).

| Variant | What the screen gets | |
|---|---|---|
| `Over` | the thing over the background, by its alpha | The default: what every entity without a `Blend` does. A `Quad` is solid |
| `Add` | background + thing × alpha | Light on light: glows, fire, sparks, beams. Black adds nothing; each channel stops at full brightness |
| `Subtract` | background − thing × alpha | Dark smoke, shade, ink. Black takes nothing; each channel stops at zero |

The alpha is 1 for a `Quad` (make its colour darker for less), the texture's alpha times
`opacity` for a `Sprite` or a `Mesh3d`.

```rust
// A glow from a picture, on top of the 2D scene.
commands.spawn((
    Sprite::new(glow, Vec2::splat(96.0)),
    Blend::Add,
    Transform::from_xyz(120.0, -30.0, 5.0),
));

// The light around a lamp, in 3D.
let mut halo = Mesh3d::new(ball, Color(120, 90, 30));
halo.unlit = true;
commands.spawn((halo, Blend::Add, Transform::from_xyz(2.0, 1.5, -3.0)));
```

A mesh with `Add` or `Subtract` is see-through whatever its `alpha_mode`: drawn after
the solid meshes, farthest first, hidden by solid things in front of it, and hiding
nothing itself (it does not write depth). In a Blender scene, the object's custom
property `Blend` = `add` or `subtract` gives its meshes this component.

Where the mode changes from one thing drawn to the next, one register is written; for
meshes the engine first waits for the vector unit to finish what is queued.

`examples/mixes` checks all three modes; it passed on a console on 27 December 2026, with the
same picture. The arithmetic of `Add` and `Subtract` in the software graphics chip is from the
chip's documentation and has not been measured in full: see [what is not
confirmed](effects/blend-modes.md#what-is-not-confirmed).

### `Emitter`

Component: a source of particles (sparks, fire, dust), in 2D or in 3D. It holds all of
its particles itself, in an array made once; a particle is not an entity. The entity's
`Transform` is where particles start. The guide, with every setting, is
[Particles](particles.md#emitters).

| | |
|---|---|
| `Emitter::new_2d(capacity)` | For the 2D world: pixels, drawn among quads and sprites by `translation.z` |
| `Emitter::new_3d(capacity)` | For the 3D world: metres, drawn through the camera, hidden by solid things in front |
| `Emitter::burst_once(emitter, count)` | `count` particles at once, and the entity despawned when the last has died |
| `Emitter::MOST` | 4096: the most one emitter holds, and the most drawn in a frame from all together |

| Field | |
|---|---|
| `rate: f32`, `emitting: bool` | New particles a second, and whether that is running |
| `lifetime: (f32, f32)` | Seconds a particle lives: between the two |
| `velocity: Vec3`, `spread: Spread`, `speed: (f32, f32)` | The start velocity, how it differs between particles ([`Spread`](#spread)), and a factor between the two on its length |
| `area: Vec3` | Particles start in a box this far each way around the emitter |
| `gravity: Vec3`, `drag: f32` | Added to the velocity every second; the share of its speed lost every second |
| `size: (f32, f32)` | Width and height at the start and the end of a particle's life (pixels or metres) |
| `colors: [Color; 4]`, `opacity: (u8, u8)` | Colour through its life in four even steps; how strongly it is drawn at the start and the end |
| `texture: Option<(SpriteSheet, u32)>` | A frame of a sheet as the particle's picture; `None`: a square |
| `local: bool` | Particles move with the emitter (`false`: they stay behind) |
| `once: bool` | Despawn the entity when the emitter has `finished()` |

| Method | |
|---|---|
| `burst(count)` | Starts so many particles at the next step; what does not fit is left out |
| `color(start, end)` | Fills `colors` evenly from one to the other |
| `seed(seed)` | Chooses the seed of its random numbers (otherwise: from a counter of emitters) |
| `live()`, `capacity()`, `particles()` | How many are alive, how many fit, and the living ones ([`Particle`](#particle)) |
| `finished()` | Nothing alive, no burst waiting, no rate running |
| `clear()` | Removes every particle at once |
| `step(seconds, &transform)` | What the plugin does each frame; call it yourself to let a fire burn before it is first seen |
| `size_at(age)`, `color_at(age)` | A particle's size, and colour and opacity, at an age from 0 to 1 |
| `is_3d()` | Which kind it is |

```rust
let mut sparks = Emitter::new_2d(128);
sparks.rate = 100.0;
sparks.velocity = Vec3::new(0.0, 400.0, 0.0);
sparks.spread = Spread::Cone(15.0);
sparks.gravity = Vec3::new(0.0, -500.0, 0.0);
sparks.color(Color(255, 220, 110), Color(110, 36, 44));
commands.spawn((sparks, Transform::from_xyz(0.0, -150.0, 5.0)));
```

A particle keeps only its place, its velocity and its age. So a change to `gravity`,
`drag`, `size`, `colors`, `opacity` or `texture` acts on every living particle at once;
a change to `lifetime`, `velocity`, `spread`, `speed` or `area` only on particles
started from then on.

Particles are added to the picture ([`Blend::Add`](#blend)) unless the entity has a
`Blend` of its own. In 2D a [`Parallax`](#parallax) beside the emitter works as for a
sprite. A game without an `Emitter` has none of its code and does none of its work.

Passed on a console, in `embers` (27 December 2026). `examples/embers` checks it on PC and web.

### `Spread`

How the start velocities of an [`Emitter`](#emitter)'s particles differ.

Guide: [Particles: The settings](particles.md#the-settings).

| Variant | |
|---|---|
| `None` | Every particle starts with `velocity` |
| `Cone(degrees)` | The direction is turned up to so many degrees off `velocity`, any way round (180: every direction). For a 2D emitter: left or right in the plane of the screen |
| `Box(Vec3)` | Each of x, y and z gets up to that much more or less |

### `Particle`

One living particle of an [`Emitter`](#emitter), as `emitter.particles()` gives them.

Guide: [2D games](2d.md).

| Field | |
|---|---|
| `position: Vec3` | Where it is, in pixels or metres: in the world, or from the emitter if the emitter is `local` |
| `velocity: Vec3` | Units a second |
| `age: f32` | 0 when it starts, 1 when it ends |

### `Flip`

Component. Mirrors the `Sprite` on the same entity inside its rectangle.

Guide: [2D games: Mirror a sprite with `Flip`](2d.md#mirror-a-sprite-with-flip).

| Field | |
|---|---|
| `x: bool` | Mirrored left to right |
| `y: bool` | Mirrored top to bottom |

`Flip::X` and `Flip::Y` are the two alone; `Flip::default()` is not mirrored. Exact to
the texel at 1 to 8 times the picture's size, in whole multiples.

```rust
commands.spawn((Sprite::new(hero, Vec2::splat(48.0)), Flip::X, Transform::default()));
```

### `SpriteSheet`

A value (not a component): how the frames lie in a texture that holds many. Frames are
counted from 0 at the top left, row by row.

Guide: [2D games](2d.md).

| Field | |
|---|---|
| `texture: TextureId` | |
| `frame: (u32, u32)` | Width and height of one frame, in texels |
| `columns`, `rows: u32` | The grid |
| `margin: u32` | Texels between the texture's edge and the first frame |
| `spacing: u32` | Texels between one frame and the next |

| Method | |
|---|---|
| `SpriteSheet::grid(texture, frame_width, frame_height, columns, rows)` | Frames that touch, from the top-left corner |
| `.with_margin(margin, spacing)` | The same sheet with gaps |
| `.frames()` | How many frames |
| `.region(frame)` | The frame's part of the texture, for `Sprite::region` |
| `.sprite(frame, size)` | A `Sprite` showing that frame |

```rust
let hero = SpriteSheet::grid(texture, 16, 16, 4, 2);
commands.spawn((hero.sprite(5, Vec2::splat(48.0)), Transform::default()));
```

### `SpriteAnimation`

Component, beside a `Sprite`. Shows frames of a sheet one after another: each frame the
plugin (in `PostUpdate`) sets the sprite's `texture` and `region`. Nothing is allocated.

Guide: [2D games: Play an animation](2d/sheets-and-tiles.md#play-an-animation).

| Field | |
|---|---|
| `sheet: SpriteSheet` | |
| `frames: Frames` | `Frames::Range { first, last }` (both included) or `Frames::List(&'static [u32])` |
| `frame_seconds: f32` | Seconds each frame is shown |
| `repeat: Repeat` | `Loop` (default), `Once` (stops on the last frame and sends a message), `PingPong` (there and back) |
| `speed: f32` | 1 is as `frame_seconds` says, 2 twice as fast, 0 standing still |
| `paused: bool` | |

| Method | |
|---|---|
| `SpriteAnimation::new(sheet, first, last, frame_seconds)` | A loop over a run of frames |
| `SpriteAnimation::from_list(sheet, &[..], frame_seconds)` | Frames in any order |
| `.with_repeat(repeat)` | |
| `.play(first, last)` | Switches frames; does nothing if they are already playing |
| `.restart()` | Back to the first frame |
| `.seek(seconds)` | Shows the frame due `seconds` after the first one began, at speed 1, by its `repeat`: the last frame past the end of a `Once`, round again for a `Loop`, back and forth for a `PingPong`. Set, not played to: nothing is finished and no message is sent |
| `.frame()`, `.finished()` | The sheet frame showing; whether a `Once` animation has ended |
| `.advance(seconds)` | Moves it on by hand (the plugin does this); true when a `Once` animation ends |

```rust
commands.spawn((
    hero.sprite(0, Vec2::splat(48.0)),
    SpriteAnimation::new(hero, 1, 4, 0.1),
    Transform::default(),
));
```

### `SpriteAnimationFinished`

Message. Sent once when a `Repeat::Once` animation has shown its last frame for its
time. `entity` is the one it was on. Read it with `MessageReader<SpriteAnimationFinished>`.

Guide: [2D games](2d.md).

### `Frames`

Which frames of a sheet a [`SpriteAnimation`](#spriteanimation) shows, in order.
Frames are counted from 0, left to right and then down the sheet.

Guide: [2D games](2d.md).

| Variant | |
|---|---|
| `Range { first, last }` | Every frame from `first` to `last`, both included |
| `List(&'static [u32])` | These frames in this order. The list is part of the program, so playing an animation never takes memory |

```rust
const WALK: Frames = Frames::Range { first: 4, last: 7 };
const BLINK: Frames = Frames::List(&[0, 0, 0, 1, 0]);
```

### `SpriteAnimByState`

Component, `SpriteAnimByState<S>`, beside a [`SpriteAnimation`](#spriteanimation) and a
state component `S` of the game's own (an enum that implements
[`StateKey`](#statekey)). A table from each state to frames of the animation's sheet:
when the state becomes another, the frames follow in the same frame. The guide is
[2D](animation/states.md#frames-from-a-state-machine).

| Member | |
|---|---|
| `SpriteAnimByState::<S>::new()` | An empty table |
| `.with(state, frames)` | In `state`, show `frames`: a pair `(first, last)` or a [`StateFrames`](#stateframes). A second entry for a state replaces the first |
| `.with_key(key, frames)` | The same by the state's number |
| `pace: f32` | What the speed of `paced()` entries is multiplied by; 1 unless the game writes it |
| `time: f32` | The seconds into its frames that a `driven()` entry shows; 0 unless the game writes it, in `Update` or `.before(Ps2Systems::Jobs)` |
| `get(&state)` | The state's entry, if any |
| `current()` | The number of the state last shown |
| `restart()` | Starts the current state's frames again next frame |

```rust
commands.spawn((
    Move::Idle,
    hero.sprite(0, Vec2::splat(48.0)),
    SpriteAnimation::new(hero, 0, 3, 0.15),
    SpriteAnimByState::<Move>::new()
        .with(Move::Idle, (0, 3))
        .with(Move::Walk, StateFrames::range(4, 7).with_seconds(0.1))
        .with(Move::Jump, StateFrames::range(8, 11).once()),
    Transform::default(),
));
```

The same state again restarts nothing. Going to a state with the frames that already
play (a run that is the walk's frames, faster) keeps the step. A state without an entry
changes nothing. A job made for each `S` a game uses: no code without one.

### `StateFrames`

One entry of a [`SpriteAnimByState`](#spriteanimbystate) table.

| Member | |
|---|---|
| `StateFrames::range(first, last)` | Frames `first` to `last`, both included, over and over |
| `StateFrames::list(&[..])` | These frames in this order |
| `.with_seconds(seconds)` | Seconds a frame; without it the animation's own `frame_seconds` stays |
| `.with_repeat(repeat)`, `.once()` | What happens after the last frame (`Repeat::Loop` unless set) |
| `.with_speed(speed)` | The animation's speed (1 unless set) |
| `.paced()` | The speed is multiplied by the table's `pace` every frame |
| `.driven()` | The game sets its time: every frame the sprite shows the frame due at the table's `time` ([`SpriteAnimation::seek`](#spriteanimation)), and nothing plays by itself |
| `frames`, `frame_seconds`, `repeat`, `speed`, `paced`, `driven` | The same as public fields |

```rust
StateFrames::list(&[12, 13, 12, 14]).with_seconds(0.05).once()
```

### `TileMap`

Component. A grid of tiles from one texture. The entity's `Transform` is the map's
**top-left corner**; `translation.z` is its layer; rotation and scale are ignored. Each
cell holds a number: 0 for nothing, `n` for frame `n - 1` of the sheet. Only the tiles
on screen are sent to the graphics chip, as one run of sprites.

Guide: [2D games: Tile maps](2d/sheets-and-tiles.md#tile-maps).

| Field | |
|---|---|
| `sheet: SpriteSheet` | The tile pictures |
| `tile_size: (u32, u32)` | Width and height of a tile on screen, in pixels |
| `tint: Color`, `opacity: u8` | As for a `Sprite`, for the whole map |

| Method | |
|---|---|
| `TileMap::from_csv(sheet, tile_size, text)` | Reads rows of numbers separated by commas; `Err(TileMapError)` says what is wrong and where |
| `TileMap::new(sheet, tile_size, columns, rows)` | An empty map |
| `.with_solid(&[1, 2, 3])`, `.set_solid(tile, bool)`, `.is_solid(tile)` | Which tile numbers block the way |
| `.columns()`, `.rows()`, `.size()` | Cells, and pixels on screen |
| `.tile(column, row)`, `.set_tile(column, row, tile)` | One cell; outside the map reads as 0 |
| `.cell_at(at, point)` | The cell under a point of the world (`at` is the map's `Transform`) |
| `.tile_at(at, point)`, `.solid_at(at, point)` | The tile there, and whether it is solid |
| `.blocked(at, centre, size)` | Whether a rectangle centred on `centre` overlaps a solid tile; touching does not count |

Tile numbers go up to 1023 and a map has at most 65536 cells (256 by 256). The numbers are
allocated once, when the map is made.

```rust
let map = TileMap::from_csv(tiles, (32, 32), include_str!("level.csv"))
    .unwrap_or_else(|error| panic!("level.csv: {error:?}"))
    .with_solid(&[1, 2, 3]);
commands.spawn((map, Transform::from_xyz(-320.0, 256.0, 1.0)));
```

### `TileMapError`

Why text could not be read as a map: `Empty`, `Ragged { row }` (a row shorter or longer
than the first), `BadNumber { row, column }` (not a number from 0 to 1023), `TooLarge`.

Guide: [2D games](2d.md).
### `TileBody`

Component. A box the engine moves against the solid tiles of [`TileMap`](#tilemap)s:
each frame, after `Update` (job rank `MOVE`), gravity is added to its velocity and it
is moved, first sideways and then up or down, as far as the tiles allow. Every cell on
its way is looked at, so no speed passes through a tile. The entity's `Transform` is
the box's **centre**; only `translation.x` and `.y` are written. Adding it gives the
entity a [`TileContact`](#tilecontact) and a `Transform` unless it has them. Alone it is a thing that falls; with a
[`Move2d`](#move2d) it is a character. Guide:
[A body on a tile map](2d/bodies.md#a-body-moved-by-the-engine-tilebody); `examples/platformer`.

| Field | Default | |
|---|---|---|
| `half_size: Vec2` | (8, 8) | Half the box's width and height, in pixels |
| `velocity: Vec2` | (0, 0) | Pixels a second, y upwards. Written by the engine (gravity, a `Move2d`, a tile in the way: that part becomes 0) and by the game (a throw, a knock back) |
| `gravity: f32` | 1200.0 | Pixels a second lost each second. **0 makes it a body seen from above**: nothing falls, a `Move2d` moves it both ways and does not jump |
| `max_fall: f32` | 900.0 | The fastest it falls; `f32::INFINITY` for no limit |
| `on: Option<Entity>` | `None` | The tile map it moves on. `None`: every tile map (one without solid tiles stops nothing). While the entity named is not a tile map, the body stays where it is |

| Method | |
|---|---|
| `TileBody::new(half_size)` | A body that falls (a side view) |
| `TileBody::top_down(half_size)` | A body with no gravity (seen from above) |
| `.on(map)` | The same, on this tile map only |
| `.falling(gravity, max_fall)` | The same with this gravity and fastest fall |
| `.is_top_down()` | Whether its gravity is zero |

```rust
// A crate thrown up and to the right.
commands.spawn((
    TileBody { velocity: Vec2::new(120.0, 300.0), ..TileBody::new(Vec2::splat(8.0)) },
    Quad { size: Vec2::splat(16.0), color: Color(160, 115, 70) },
    Transform::from_xyz(0.0, 0.0, 2.0),
));
```

The entity should have no parent. A tile the box already overlaps never stops it. While there
is no tile map, the body stays where it is. Bodies do not meet each other. A game without a
`TileBody` has none of this code. Passed on a console, in `platformer` (27 December 2026).

### `Move2d`

Component: what a [`TileBody`](#tilebody) wants to do this frame, written by the game
(from the controller, or from an enemy's logic) and turned into the body's velocity by
the engine before the move. The 2D sibling of [`MoveIntent`](#moveintent). Adding it
gives the entity a `TileBody::default()` unless it has one.

| Field | Default | |
|---|---|---|
| `wish: Vec2` | (0, 0) | As a stick says it: `x` right, `y` up; length 1 is full speed, more counts as 1. From the side `x` walks and `y` climbs ladders (past ±0.3 takes hold); from above both move |
| `jump: bool` | false | Start a jump. Taken by the engine: false again after the frame's move. Remembered for `jump_buffer` seconds |
| `jump_held: bool` | false | The button is down; read only with `variable_jump` |
| `drop_through: bool` | false | One-way tiles do not hold it up: it drops through the one it stands on |
| `speed: f32` | 150.0 | Pixels a second at full stick |
| `jump_speed: f32` | 430.0 | Pixels a second upwards when a jump starts |
| `coyote: f32` | 0.1 | Seconds after leaving a floor without jumping in which a jump is still made; 0 for none. A body spawned in the air has none |
| `jump_buffer: f32` | 0.1 | Seconds a press is remembered while no jump can be made; 0 for none |
| `variable_jump: bool` | false | Letting go of the button while rising from a jump cuts it short, once (a velocity the game writes afterwards is kept) |
| `jump_cut: f32` | 0.4 | The part of `jump_speed` kept when a jump is cut short |
| `climb_speed: f32` | 90.0 | Pixels a second on a ladder; 0 for a body that does not climb |
| `acceleration: f32` | 0.0 | Pixels a second each second towards the wished speed; 0 is at once |

`speeds(speed, jump_speed)`, `forgiving(coyote, jump_buffer)` and `variable()` set
fields when building; `stop()` wants nothing; `jump_height(gravity) -> f32` is how
high a held jump goes, in pixels (77 with the defaults).

```rust
fn control(gamepads: Query<&Gamepad>, mut heroes: Query<&mut Move2d, With<Hero>>) {
    let (Some(pad), Ok(mut intent)) = (gamepads.iter().next(), heroes.single_mut()) else {
        return;
    };
    intent.wish = pad.left_stick();
    intent.jump = pad.just_pressed(GamepadButton::South);
    intent.jump_held = pad.pressed(GamepadButton::South);
}
```

With gravity zero on the body, `wish` moves it in both directions and `jump`,
ladders and `drop_through` do nothing.

### `TileKinds`

Component, beside a [`TileMap`](#tilemap) on the same entity: what its tile numbers
are to a [`TileBody`](#tilebody), besides solid or not (`TileMap::with_solid`). One
bit per tile number for each kind; a number can be both.

| Method | |
|---|---|
| `TileKinds::new()` | Nothing is a platform or a ladder |
| `.one_way(&[4, 6])`, `.set_one_way(tile, bool)`, `.is_one_way(tile)` | Platforms that hold up what comes down on them and let through what comes from below or the side |
| `.ladder(&[5, 6])`, `.set_ladder(tile, bool)`, `.is_ladder(tile)` | Ladders, climbed with `Move2d::wish.y` |

```rust
commands.spawn((
    TileMap::from_csv(tiles, (32, 32), include_str!("level.csv"))?.with_solid(&[1, 2, 3]),
    TileKinds::new().one_way(&[4, 6]).ladder(&[5, 6]),
    Transform::from_xyz(-320.0, 256.0, 1.0),
));
```

Make a ladder's top tile one-way too: a body then stands at the top and climbs down
through it.

### `TileContact`

Component, written by the engine on every entity with a [`TileBody`](#tilebody) after
each move, and marked as changed only when a field is different:
`Changed<TileContact>` finds the bodies that have just begun or stopped touching
something.

| Field | True when |
|---|---|
| `floor` | Stopped by a tile under it this frame: it stands. (From above: stopped going down the screen) |
| `ceiling` | Stopped by a tile over it |
| `left`, `right` | Stopped by a tile on that side: while it pushes against a wall |
| `ledge_left`, `ledge_right` | It stands, and there is no floor under that edge of it (a pixel in from the edge). Never in the air or from above |
| `ladder` | A ladder tile is behind its middle or its feet, or just under them |
| `climbing` | It holds on to a ladder: gravity does not pull it |

`any()` is true if it was stopped on any side; `side(TileSide)` asks for one.

```rust
fn patrol(mut enemies: Query<(&mut Move2d, &TileContact), With<Enemy>>) {
    for (mut intent, contact) in &mut enemies {
        if contact.left || contact.ledge_left {
            intent.wish.x = 1.0;
        } else if contact.right || contact.ledge_right {
            intent.wish.x = -1.0;
        }
    }
}
```

### `TileSide`

A side of a [`TileBody`](#tilebody): `Floor` (under it, down the screen), `Ceiling`,
`Left`, `Right`. In [`TileBumped`](#tilebumped), [`TileHit`](#tilehit) and
`TileContact::side`.

### `TileJumped`

Message: `TileJumped { entity }`, a [`TileBody`](#tilebody) with a
[`Move2d`](#move2d) left a floor or a ladder in a jump: on the frame of the press, or
later when the press was buffered. Written after `Update`; a system in `Update` reads
it the frame after. This and the two below are made known when the first `TileBody`
is added; a game whose reader can run before that adds them too
(`app.add_message::<TileJumped>()`).

### `TileLanded`

Message: `TileLanded { entity, speed }`, a [`TileBody`](#tilebody) with gravity came
down on a floor from a jump or a fall. `speed` is how fast it was falling, in pixels a
second: about 430 after a jump on the level. Standing where it was spawned sends
nothing, and neither does climbing down a ladder to the ground or stepping off its top.

```rust
fn dust(mut landed: MessageReader<TileLanded>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    for landing in landed.read() {
        if landing.speed > 500.0 {
            audio.play(sounds.thud);
        }
    }
}
```

### `TileBumped`

Message: a [`TileBody`](#tilebody) was stopped by a tile on a side it was not stopped
on the frame before. Sent once when it first touches. A landing is a bump on
`TileSide::Floor` too.

| Field | |
|---|---|
| `entity` | The body |
| `side: TileSide` | The side of the body that met the tile |
| `tile: u16` | The tile's number |
| `map: Entity`, `cell: (u32, u32)` | The tile map and the tile's column and row in it |

```rust
// A brick hit from below breaks.
fn bricks(mut bumped: MessageReader<TileBumped>, mut maps: Query<&mut TileMap>) {
    for bump in bumped.read() {
        if bump.side == TileSide::Ceiling && bump.tile == BRICK {
            if let Ok(mut map) = maps.get_mut(bump.map) {
                map.set_tile(bump.cell.0, bump.cell.1, 0);
            }
        }
    }
}
```

### `sweep_tiles`

`sweep_tiles(map, kinds, at, centre, half_size, motion, pass_one_way) -> TileSweep`:
moves a box through one tile map without the ECS, as the engine does for a
[`TileBody`](#tilebody). `at` is the map's `Transform`, `kinds` its
[`TileKinds`](#tilekinds) if it has one, `centre` and `half_size` the box, `motion`
the move in pixels (y upwards). Sideways first, then up or down; going down it is
also stopped by one-way tiles unless `pass_one_way`. A tile the box already overlaps
never stops it.

```rust
// Is there room for a 77-pixel jump here? Nothing is moved.
let up = sweep_tiles(map, Some(kinds), map_at, centre, half_size, Vec2::Y * 77.0, false);
let head_room = up.floor.is_none();
```

### `TileSweep`

What [`sweep_tiles`](#sweep_tiles) returns: `centre` (where the box came to), `wall`
(the [`TileHit`](#tilehit) that stopped it sideways, if any) and `floor` (the one that
stopped it going up or down, if any: a floor or a ceiling).

### `TileHit`

The tile that stopped a box in [`sweep_tiles`](#sweep_tiles): `side`
([`TileSide`](#tileside), the side of the box), `tile` (its number) and `cell`
(column, row).

### `Camera2d`

Resource. `position: Vec2` is the point of the 2D world at the centre of the screen;
the default (0, 0) is the plain screen. Moving it scrolls every quad, sprite, tile map
and text, by whole pixels. It has nothing to do with [`Camera3d`](#camera3d).

Guide: [2D games: A scrolling 2D camera and parallax](2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax).

```rust
fn follow(mut camera: ResMut<Camera2d>, heroes: Query<&Transform, With<Hero>>) {
    if let Ok(hero) = heroes.single() {
        camera.position.x = hero.translation.x.round();
    }
}
```

### `Parallax`

Component. `Parallax(Vec2)`: how much of the [`Camera2d`](#camera2d)'s movement the
entity follows, left-right and up-down. Without it an entity moves with the world,
(1, 1). `Parallax::FIXED`, (0, 0), stays put on the screen: scores and menus.
`Parallax(Vec2::new(0.5, 1.0))` moves at half speed sideways: far hills.

Guide: [2D games: A scrolling 2D camera and parallax](2d/sheets-and-tiles.md#a-scrolling-2d-camera-and-parallax).

### `Text`

Component. Text in the built-in font.

Guide: [2D games: Layout with `TextStyle`](2d/text.md#layout-with-textstyle).

| Field | |
|---|---|
| `text: String` | Capitals, digits and punctuation from space to underscore. Small letters are drawn as capitals, anything else as `?` |
| `scale: i32` | Each character is `8 * scale` pixels wide and tall |
| `color: Color` | |

`Text::new("SCORE 100", 2, Color(255, 255, 255))`. To change the words, write to
`text.text`; do it only when they differ, since writing marks the component as changed
and `format!` allocates. `examples/menu` builds whole screens from it. `\n` starts a new
line. Alone, a `Text` is centred on its entity as a block; a [`TextStyle`](#textstyle)
beside it lines it up, wraps it and changes its font.

### `TextStyle`

Component, beside a `Text`. How the text is laid out and drawn; everything is off by
default.

Guide: [2D games: Layout with `TextStyle`](2d/text.md#layout-with-textstyle).

| Field | |
|---|---|
| `align: Align` | `Left`: every line starts at the entity; `Centre` (default): every line is centred on it; `Right`: every line ends at it |
| `valign: VAlign` | `Top`, `Centre` (default) or `Bottom`: where the lines together are relative to the entity |
| `wrap: u32` | Lines longer than this many pixels are broken between words; 0 is never |
| `shadow: Option<Color>` | A copy one font pixel right and down, behind the text |
| `outline: Option<Color>` | Copies one font pixel up, down, left and right, behind the text |
| `font: Option<FontId>` | A font from `Display::load_font`; `None` is the built-in one |

```rust
commands.spawn((
    Text::new("Lives 3", 2, Color(255, 255, 255)),
    TextStyle { align: Align::Left, valign: VAlign::Top, shadow: Some(Color(0, 0, 0)), ..Default::default() },
    Parallax::FIXED,
    Transform::from_xyz(-300.0, 240.0, 10.0),
));
```

`display.measure_text(text, scale, &style)` gives the width of the widest line and the
height of all lines, in pixels, as that style would draw them.

### `Align`

Where a text's lines are, left to right, relative to its entity: `Left` (every line
starts at the entity), `Centre` (every line is centred on it; the default) or `Right`
(every line ends at it). It is the `align` of a [`TextStyle`](#textstyle). Guide:
[2D games](2d.md).

```rust
commands.spawn((Text::new("Score 120", 2, Color(255, 255, 255)),
                TextStyle { align: Align::Right, ..Default::default() }, at));
```

### `VAlign`

Where a text is, top to bottom, relative to its entity: `Top` (the first line's top is
at the entity), `Centre` (the lines together are centred on it; the default) or
`Bottom` (the last line's bottom is at it). It is the `valign` of a
[`TextStyle`](#textstyle). Guide: [2D games](2d.md).

### `FontId`

Names a font made from a picture: the 95 characters from space to `~` in
a grid of cells, sixteen to a row and six rows, each character at the left of its cell.
Small and `Copy`. Use it in `TextStyle::font`.

Guide: [Levels and loading: Ids of things that are gone](levels.md#ids-of-things-that-are-gone).

```rust
// Widths measured from the picture: the drawing plus one texel; the space half a cell.
let font = display.load_font_image(&picture, (8, 10));
// Or with widths of your own, in texels, one per character:
let font = display.load_font(texture, (8, 10), &widths);
```

### `TextureId`

Names a texture loaded through [`Display`](#display). Small and `Copy`: keep it in a
resource or a component. Once its texture has been unloaded the id is stale: what uses
it is not drawn, and it never comes to name another texture
(see [the rule](levels.md#the-rule-what-is-unloaded)).

### `Image`

A decoded picture (`ps2_image::Image`): `width`, `height` and `pixels`, each pixel
`0xAABBGGRR` with alpha `0x80` opaque. `Image::from_qoi(&bytes)` reads a QOI file, for
example one built into the program:

Guide: [2D games](2d.md).

```rust
let logo = Image::from_qoi(include_bytes!("../assets/logo.qoi")).unwrap();
let texture = display.load_image(&logo);
```

### `ImageError`

Why a picture could not be loaded: `File(ps2_rt::fs::Error)` (it could not be read) or
`Format(ps2_image::Error)` (it is not a usable QOI image: `NotQoi`, `BadSize`,
`Truncated`).

Guide: [2D games](2d.md).

## 3D

Conventions are Bevy's: right-handed, +y up, a camera looks along its −z axis, and a
triangle faces you when its corners run counter-clockwise. One unit is one metre in the
examples. Spawning a [`Camera3d`](#camera3d) turns 3D on (and with it the depth buffer).

### `Camera3d`

Component. The viewpoint; position and direction come from the entity's `Transform`.
With several cameras, the one with the highest [`CameraPriority`](#camerapriority) is
used, and among equals the one that was made first. The components under
[Cameras](#cameras) move a camera for you.

Guide: [Particles: Emitters](particles.md#emitters).

| Field | Default | |
|---|---|---|
| `fov_degrees: f32` | 60 | Vertical field of view. The picture is 4:3 |
| `near: f32` | 1 | Nearest distance drawn |
| `far: f32` | 100 | Farthest distance drawn. Keep `far / near` under about 200: depth has 16 bits |

```rust
commands.spawn((
    Camera3d { fov_degrees: 55.0, near: 0.5, far: 70.0 },
    Transform::from_xyz(0.0, 3.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
));
```

A level from Blender brings its own camera. To use yours instead, remove the
`Camera3d` component from the level's (`examples/hopper`, `examples/scene`) or give
yours a [`CameraPriority`](#camerapriority) above 0.

### `Light`

Resource. One light shining in a direction, like the sun, plus light that reaches
everything.

| Field | Default | |
|---|---|---|
| `direction: Vec3` | (−0.4, −1, −0.6) | The direction the light travels in |
| `ambient: f32` | 0.3 | Brightness of surfaces the light does not reach: 0 black, 1 no shading at all |

A scene's sun sets the direction when the scene is spawned.

This is the lighting a game gets without asking: one white light, worked out on the
vector unit in 70 cycles a triangle. Two things go beyond it. A level looks best, and
costs least, with its light **baked**: painted or baked into vertex colours in Blender
and shown as it is ([`Mesh3d::unlit`](#mesh3d); see
[Baked light](lighting.md#in-blender-an-emission-material)). And what moves through such a level can be lit
in colour, by [`Sun`](#sun)s and an [`Ambient`](#ambient). `examples/dusk` does both.
A [`PointLight`](#pointlight) adds a lantern's light to the lit meshes near it.

### `Sun`

Component. A coloured light that shines in one direction everywhere: along its
entity's own −z axis. A sun placed in Blender arrives as an entity with this component.
The converter turns Blender's colour and strength into the numbers the screen uses, so
they are not the same figures: a strength of 0.6 arrives as a brightness of 0.80.

Guide: [Light, shadows and sky: Coloured lights for what moves](lighting.md#coloured-lights-for-what-moves).

| Field | Default | |
|---|---|---|
| `color: Color` | | The light's colour: white lights a surface in its own colour |
| `brightness: f32` | 1 | 1 shows a surface that faces the sun in its full colour; more is brighter, up to full white |

Suns light nothing until the [`Ambient`](#ambient) resource exists: until then the one
white [`Light`](#light) does. Up to three suns shine at once; with more, the three
brightest are used. `Sun::new(color)` has brightness 1.

```rust
// Coloured lighting: a low orange sun and a weaker blue one from the other side.
app.insert_resource(Ambient::new(Color(50, 60, 110), Color(45, 32, 24)));

commands.spawn((
    Sun::new(Color(255, 137, 63)),
    Transform::default().looking_to(Vec3::new(0.8, -0.45, -0.4), Vec3::Y),
));
commands.spawn((
    Sun { color: Color(124, 160, 255), brightness: 0.8 },
    Transform::default().looking_to(Vec3::new(-0.86, -0.37, -0.37), Vec3::Y),
));
```

A sun is an entity like any other: turn its `Transform` and the light turns, change its
colour and the light changes, on the next frame.

### `Ambient`

Resource. The light that reaches every surface from all around, in two colours: `sky`
from above and `ground` from below (the light the ground throws back). A surface facing
straight up gets `sky`, one facing straight down gets `ground`, a wall gets halfway
between.

Guide: [Light, shadows and sky: Coloured lights for what moves](lighting.md#coloured-lights-for-what-moves).

**Inserting this resource switches lighting from the one white [`Light`](#light) to
coloured lights**: every mesh that is not [`unlit`](#mesh3d) is then lit by the
[`Sun`](#sun)s plus this. Without it nothing changes, and a level's suns only set the
white light's direction, as before.

| | |
|---|---|
| `Ambient::new(sky, ground)` | Two colours |
| `Ambient::flat(color)` | The same colour from every side |

The colour of a lit corner is the mesh's colour times
`sky/ground mix + sun 1 + sun 2 + sun 3`, each sun counted by how squarely the surface
faces it, and stopped at full brightness per channel. With a texture, a channel can
reach twice the texture's own brightness. Coloured lighting runs a second program on
the vector unit, 82 cycles a triangle instead of 70; baked meshes and games without an
`Ambient` keep the first.

### `PointLight`

Component. A light at its entity's place that shines in all directions and fades with
distance: a lantern, a torch. Passed on a console, in `lantern` (27 December 2026). Guide:
[Light, shadows and sky: Point lights](lighting.md#point-lights).

| Field | Default (`PointLight::new(color, range)`) | |
|---|---|---|
| `color: Color` | | The light's colour |
| `brightness: f32` | 1 | Its strength right at the light: 1 shows a surface that faces it in its full colour; may be more |
| `range: f32` | | The distance in metres at which it has faded to nothing; at half of it a quarter is left |

```rust
commands.spawn((
    PointLight { brightness: 2.0, ..PointLight::new(Color(255, 170, 60), 5.0) },
    Transform::from_xyz(2.0, 1.0, 3.0),
));
```

It lights the meshes [`Sun`](#sun)s light (not [`unlit`](#mesh3d) ones, and only once
an [`Ambient`](#ambient) exists). Each mesh takes **one** amount of light from it,
worked out at the mesh's middle: `color x brightness x (1 - distance / range)²`, from
the light's side. All point lights in reach of a mesh become one directional light for
it, in a place no sun uses; what has no side (lights on opposite sides, a light inside
the mesh's own ball, or all three places taken by suns) is added to the light from all
around at half strength. Right for things much smaller than `range` (up to about a
third of it across), wrong for big meshes, which brighten all over. The vector unit's
program and its inputs are the ones coloured lights always used. Cost: per lit mesh in
view, a distance for every point light and a few sums for each one in reach.

### `BlobShadow`

Component. A soft, round, dark patch on the ground under the entity: the cheapest
shadow there is, and enough to make a moving thing sit in the world.

| Field | Default (`BlobShadow::new(radius)`) | |
|---|---|---|
| `radius: f32` | | The patch's radius in metres |
| `darkness: u8` | 150 | How dark its middle is: 0 nothing, 255 black. It fades to nothing at the rim |
| `reach: f32` | 4 | The height above the ground at which the shadow has faded away |
| `ground: Option<f32>` | `None` | `None`: the floor is found in the collision of the levels loaded with `Scenes::load_level`. `Some(height)`: a flat floor at that height, for a game without one |
| `fitted: bool` | `false` | Lay the patch over the ground point by point (see below); `BlobShadow::new(radius).fitted()` sets it. Does nothing with a `ground` given |

```rust
commands.spawn((
    Mesh3d::new(ball, Color(255, 255, 255)).smooth(),
    BlobShadow::new(0.6),
    Transform::from_xyz(0.0, 2.0, 0.0),
));
```

The floor is the one [`Collision::ground`](#collision) finds straight below the
entity's position (a floor up to 0.3 m above it still counts), and the patch lies flat
on that surface, tilted with it on a ramp. Over a hole there is no shadow. The patch is
twelve black triangles mixed over the picture after everything solid is drawn, so it
darkens whatever is there and the depth buffer keeps it off things in front. It does
not bend over an edge: at the rim of a platform part of it hangs in the air, which at
this size is hard to see. Each shadow costs one floor look-up and twelve triangles on
the main CPU, and the first one in a frame makes the vector unit finish its queue
early; a dozen are cheap, hundreds are not what this is for.

A **fitted** shadow (`BlobShadow::new(0.6).fitted()`; Passed on a console, in `lantern` (27
December 2026)) looks the floor up under eight points of its rim too, and twice more along
each of those spokes that has left the middle's floor. It runs on across a change of slope, is
cut off at a ledge, and lies on the treads of a stair in pieces; ground on another level gets
its piece if it is within `reach` below the entity, fainter the lower it is. 9 to 25 floor
look-ups instead of 1, and 8 triangles on open ground (40 at the very most). It misses what is
narrower than a quarter of its radius and stops up to that far short of an edge. See [A shadow
under moving things](lighting/shadows-and-sky.md#blob-shadows).

### `Sky`

Resource. The sky behind everything 3D, in three colours that stay with the horizon as
the camera looks up and down. Without it the background is the
[`ClearColor`](#clearcolor).

Guide: [Blob shadows and a sky: Three colours](lighting/shadows-and-sky.md#three-colours).

| Field | |
|---|---|
| `top: Color` | Straight overhead, and everything higher than 30° above the horizon |
| `horizon: Color` | At the horizon |
| `below: Color` | From a little under the horizon downwards: what shows where the level ends |

```rust
// Night overhead, the last orange at the horizon, dark land below.
app.insert_resource(Sky::new(Color(30, 28, 58), Color(230, 120, 70), Color(24, 20, 30)));
```

It is drawn first, without depth, as five shaded bands across the screen: a dozen
triangles, whatever the level. A camera that looks a little down, as most do, sees only
the first 10 to 20 degrees above the horizon, so the colour between `horizon` and `top`
is most of what shows: pick `horizon` for the mood. The horizon is drawn level; a camera
that rolls keeps a level sky.

### `Fog`

Resource. Fog by distance: every mesh takes more of one colour the further it is from the
camera. Insert it to switch fog on, remove it to switch it off. Guide: [Fog, glows and moving
textures](effects/fog.md#fog-by-distance), example `examples/fog`. Any colour, start and end;
change them at any time. On a console the first frame with fog loads the vector unit's two
programs with fog (1.8 KB, only in a game that has a `Fog`), and fogged meshes are drawn
there. Passed on a console, in `fog` and `mist` (27 December 2026). The colours there can
differ from a PC's by a few steps: the model's fog arithmetic is from documentation.

| Field | |
|---|---|
| `color: Color` | What things fade into. Use the [`Sky`](#sky)'s `horizon` colour and the level's far end joins the sky |
| `start: f32` | Metres from the camera where fog begins: nearer things have none |
| `end: f32` | Metres from the camera where nothing but the fog's colour is left |

```rust
const MIST: Color = Color(168, 178, 190);
app.insert_resource(Sky::new(Color(70, 100, 150), MIST, MIST))
    .insert_resource(Fog::new(MIST, 8.0, 30.0));
```

Lit and baked meshes are fogged alike, and a [`BlobShadow`](#blobshadow) fades with the
ground under it. The `Sky`, the [`ClearColor`](#clearcolor) and everything 2D are not
fogged. The distance is the depth straight ahead of the camera, and fog is worked out
at the corners of triangles: cut long floors and walls into pieces of a few metres.

### `NoFog`

Component, beside a [`Mesh3d`](#mesh3d): the [`Fog`](#fog) leaves this mesh alone. From
Blender: the custom property `NoFog` on the object.

Guide: [Fog, glows and moving textures: Leave something out](effects/fog.md#leave-something-out).

```rust
commands.spawn((Mesh3d::new(beacon, Color(255, 220, 40)), NoFog, Transform::from_xyz(-2.0, 1.5, -24.0)));
```

### `Hidden`

Component: the entity's [`Mesh3d`](#mesh3d) and those of its children, their children
and so on are not drawn, until it is removed. The entities go on moving, animating and
colliding; a [`BlobShadow`](#blobshadow) stays. A [`Billboard`](#billboard) is not
hidden by it. On an entity with [`Instances`](#instances) it hides every copy, while
`FrameStats::instances` still counts them. For a player the camera has come too
close to, a thing that blinks, a model kept for later. A game that never uses it has
none of its code. Guide: [Cameras: The right stick, and keeping out of walls](camera.md#the-right-stick-and-keeping-out-of-walls).

```rust
commands.entity(player).insert(Hidden);   // and .remove::<Hidden>() to show it again
```

### `DrawDistance`

Resource: nothing 3D farther than `distance` metres from the camera is drawn. What is
out of range stays spawned and goes on moving, animating and colliding; only its
drawing stops, before any of its corners are worked on. Insert it to switch the limit
on, insert it again to change it, remove it to switch it off. A game that uses neither
this nor [`DrawWithin`](#drawwithin) has none of its code. Guide: [Draw distance](draw-distance.md).

| Field | Default | |
|---|---|---|
| `distance: f32` | | Metres, measured to the nearest point of a mesh's ball (`mesh.ball()`): 0 inside it |
| `hysteresis: f32` | 0.1 | The share of the distance a thing goes past it before it is left out, and comes inside it before it is drawn again |
| `from: DrawFrom` | `Camera` | Where from: see [`DrawFrom`](#drawfrom) |
| `flat: bool` | `false` | Ignore height: measure along the ground |
| `every: u8` | 1 | Each thing is looked at once in this many frames, a different share each frame. What was just spawned is looked at in its first frame |

| Method | |
|---|---|
| `DrawDistance::new(metres)` | With the defaults above |
| `.from(DrawFrom)`, `.flat()`, `.every(frames)`, `.hysteresis(share)` | Set one of the fields |
| `.resting_skins()` | A skinned mesh out of range is not bent to its bones either (the costly part of a figure); its animation and bones go on. While it rests its entity has no [`Skin`](#skin), and it is drawn one frame after it returns |

It covers every [`Mesh3d`](#mesh3d), every copy of an [`Instances`](#instances) by
itself, [`Billboard`](#billboard)s, [`BlobShadow`](#blobshadow)s and 3D
[`Emitter`](#emitter)s; not lights, and nothing 2D. The game's own
[`Hidden`](#hidden) is left alone. A mesh is drawn whole or not at all: for a large
level mesh, see the converter's `DrawCell` in the guide.

```rust
commands.insert_resource(DrawDistance::new(60.0).every(4));
```

### `DrawFrom`

Where a [`DrawDistance`](#drawdistance) is measured from.

| Variant | |
|---|---|
| `Camera` | The camera the frame is drawn from, as a shake or blend has placed it (the default) |
| `Entity(Entity)` | An entity's place: the player, under a camera that swings far out. The camera while the entity does not exist |
| `Point(Vec3)` | A point in the world |

### `DrawWithin`

Component: how far away this entity is still drawn, instead of the game's
[`DrawDistance`](#drawdistance). It holds for everything under the entity that has no
`DrawWithin` of its own. Without the resource, only what carries one (or is under
something that does) is limited. From Blender: the custom property `DrawDistance`
(metres; 0 for always) with `DrawRadius` beside it, once the game has registered it
with `app.property::<DrawWithin>("DrawDistance")`. Guide:
[Draw distance](draw-distance.md#one-thing-nearer-or-farther).

| Field | |
|---|---|
| `distance: f32` | Metres; infinite for always |
| `radius: f32` | The thing's size around its place, taken off the distance measured. For what has no mesh; a mesh's own ball is counted besides |

`DrawWithin::new(metres)`, `.with_radius(metres)`, and the constant
`DrawWithin::ALWAYS`.

```rust
commands.spawn((tower, DrawWithin::new(400.0)));
commands.entity(player).insert(DrawWithin::ALWAYS);
```

### `OutOfDrawRange`

Component, a marker: on an entity that is not drawn because it is too far away. The
engine puts it on and takes it off; the game reads it (`Without<OutOfDrawRange>`,
`Added<OutOfDrawRange>`, `RemovedComponents<OutOfDrawRange>`), to let what nobody sees
think less often, say. It is on the entity that was measured: each entity with a
[`Mesh3d`](#mesh3d) or a [`Billboard`](#billboard), and each entity with a
[`DrawWithin`](#drawwithin). Guide:
[Draw distance](draw-distance.md#what-the-game-can-read).

### `DrawDistanceStats`

Resource, inserted by the engine the first time a game uses a
[`DrawDistance`](#drawdistance) or a [`DrawWithin`](#drawwithin): what was left out of
the last frame.

| Field | |
|---|---|
| `entities: u32` | Entities with [`OutOfDrawRange`](#outofdrawrange) |
| `copies: u32` | Copies of [`Instances`](#instances) left out |
| `billboards`, `shadows`, `emitters: u32` | How many of each were left out |
| `measured: u32` | Things measured in the last frame (see `DrawDistance::every`) |
| `resting: u32` | Skinned meshes resting (see `DrawDistance::resting_skins`) |

`stats.undrawn()` is the list of those entities, in the order of their numbers.

### `Occlusion`

Resource: what stands wholly behind an [`Occluder`](#occluder), as the camera sees it,
is not drawn. It stays spawned and goes on moving, animating and colliding; only its
drawing stops, before any of its corners are worked on. Insert it to switch occlusion
on, insert it again to change it, remove it to switch it off (everything is drawn
again in the same frame). Nothing happens without an `Occluder`. A game that uses
neither has none of its code. Guide:
[Occluders](occluders.md).

| Field | Default | |
|---|---|---|
| `max_occluders: u8` | 8 | How many occluders a frame uses at most: those that cover most of the picture. Every mesh in view is tested against each. At most [`MAX_OCCLUDERS`](#max_occluders) |
| `min_screen_size: f32` | 0.02 | The share of the picture (0 to 1) an occluder must cover to be used at all |
| `every: u8` | 1 | The occluders are chosen once in this many frames; in between the same ones are used from where they and the camera are now |
| `from: DrawFrom` | `Camera` | Where things are hidden from: see [`DrawFrom`](#drawfrom). Anything but the camera leaves out what the camera can see: it is for looking, from a second camera, at what the game's own would leave out |

`Occlusion::new()` has the defaults; `.max_occluders(count)`, `.min_screen_size(share)`,
`.every(frames)` and `.from(DrawFrom)` set one field each.

It covers every [`Mesh3d`](#mesh3d) (a skinned one by the ball of its pose this frame)
and every copy of an [`Instances`](#instances) by itself; not billboards, shadows,
particles or lights. The game's own [`Hidden`](#hidden) and the draw distance's
[`OutOfDrawRange`](#outofdrawrange) are left alone. A thing is left out only when its
whole ball is behind **one** occluder: two occluders never work together. It is the last of
the late jobs ([`Ps2Systems::LateJobs`](#ps2systems)): a system that must read this
frame's [`Occluded`](#occluded) runs in `PostUpdate` after them.

```rust
commands.insert_resource(Occlusion::new());
```

### `Occluder`

Component: a box, in the entity's own space, that nothing can be seen through from any
side. It moves, turns and grows with the entity. From Blender: the custom property
`Occluder` (switched on: the box of the object's mesh) with `OccluderMargin` and
`OccluderOnly` beside it, once the game has registered it with
`app.property::<Occluder>("Occluder")`. Guide:
[Occluders](occluders.md#what-makes-a-good-occluder).

| Field | |
|---|---|
| `half: Vec3` | Half the box's size along the entity's own x, y and z, before the entity's scale |
| `centre: Vec3` | The middle of the box, in the entity's own space |
| `margin: f32` | Metres taken off each side of the box, in the world: so that thin parts that stick out (eaves, a sign) hide nothing |

| Method | |
|---|---|
| `Occluder::new(half)` | A box of these half sizes around the entity's origin |
| `Occluder::from_mesh()` | The box that holds every corner of the entity's own mesh, measured once, the first time the engine looks at it (it hides nothing in its first frame) |
| `.at(centre)`, `.margin(metres)` | Set one of the fields |
| `.only()` | For `from_mesh`: once measured, the [`Mesh3d`](#mesh3d) is taken off the entity, so it is never drawn. For a plain box modelled inside something that is not a box |
| `.measured()` | Whether the box is known yet |
| `.in_world(&global_transform)` | The box where it is in the world, margin taken off: an [`OccluderBox`](#occluderbox) |

An occluder is not used while its own entity is not drawn: with [`Hidden`](#hidden) on
it or above it, with [`OutOfDrawRange`](#outofdrawrange), or while the camera is inside
it or nearer to it than the corners of the camera's near plane.

```rust
commands.spawn((Mesh3d::new(tower, GREY), place, Occluder::from_mesh()));
commands.spawn((Transform::from_xyz(0.0, 4.0, -60.0), Occluder::new(Vec3::new(30.0, 4.0, 12.0))));
```

### `Occluded`

Component, a marker: on an entity with a [`Mesh3d`](#mesh3d) that is not drawn because
it is wholly behind an [`Occluder`](#occluder). The engine puts it on and takes it off;
the game reads it (`Without<Occluded>`, `Added<Occluded>`). It is looked at again every
frame the entity is in view and in range; out of view or out of the draw distance the
entity is not tested and keeps the marker it had. Guide:
[Occluders](occluders.md#what-the-game-can-read).

### `OcclusionStats`

Resource, inserted by the engine the first time a game uses an
[`Occlusion`](#occlusion) or an [`Occluder`](#occluder): what the last frame did.

| Field | |
|---|---|
| `used: u32` | Occluders used |
| `known: u32` | Occluders looked at the last time they were chosen from |
| `tested: u32` | Meshes and copies tested: those in view and in range |
| `hidden: u32` | Entities left out |
| `copies: u32` | Copies of [`Instances`](#instances) left out |

`stats.occluders()` is the list of the occluders used, the one that covers most of the
picture first; `stats.volumes()` what each of them hid, in the same order
([`HiddenVolume`](#hiddenvolume)); `stats.undrawn()` the entities left out, in the
order of their numbers.

### `OccluderBox`

An [`Occluder`](#occluder)'s box where it is in the world, from
`occluder.in_world(&global_transform)`: `centre: Vec3A`, and `half: [Vec3A; 3]`, from
the middle to the middle of the sides at +x, +y and +z of the entity. `corners()` is
its eight corners. `hidden_from(eye, clearance)` is what it hides from a place, a
[`HiddenVolume`](#hiddenvolume), or `None` when it hides nothing: the eye is inside the
box, or nearer to it than `clearance` metres.

### `HiddenVolume`

What a box hides from one place: the part of the world wholly behind it. It is a set
of planes, one through the eye and each edge of the box's outline, and the box's far
sides. `volume.hides(centre, radius)` says whether a ball is wholly in it. The engine
uses it for every mesh; a game can ask it anything else ("can the player see this
point?" for one large wall, without a ray).

```rust
let wall = Occluder::new(Vec3::new(5.0, 3.0, 0.5)).in_world(&GlobalTransform::IDENTITY);
let volume = wall.hidden_from(Vec3::new(0.0, 1.0, 10.0), 0.1).unwrap();
assert!(volume.hides(Vec3::new(0.0, 1.0, -10.0), 1.0));   // behind the wall
assert!(!volume.hides(Vec3::new(0.0, 1.0, 5.0), 1.0));    // in front of it
```

### `MAX_OCCLUDERS`

A constant, 16: the most occluders a frame can use, whatever
`Occlusion::max_occluders` says.

### `UvScroll`

Component, beside a textured [`Mesh3d`](#mesh3d) whose texture repeats: the texture slides
over the mesh. For water, lava, conveyor belts. Guide: [Fog, glows and moving
textures](effects/moving-textures.md#textures-that-move). Passed on a console, in `mist` (27
December 2026); there such a mesh goes to the vector unit in a game that also has a
[`Fog`](#fog) (whose programs carry the offset) and is drawn by the main CPU in a game without
one.

| Field | |
|---|---|
| `speed: Vec2` | Turns of the texture a second, along u (across) and along v. The offset is added to the texture coordinates, so the picture moves towards smaller ones: `Vec2::new(0.25, 0.0)` slides it a quarter of its width a second, and on a model from Blender, where v is 0 at the top of the picture, a positive v speed moves an upright picture up and a negative one down |
| `offset: Vec2` | What is added to the mesh's texture coordinates right now, 0..1 each way. Moved along by `speed`; with `speed` at zero, written by the game. Kept within 0..1 by the engine (−0.25 becomes 0.75) |

```rust
commands.spawn((pond, UvScroll::new(Vec2::new(0.25, 0.1)), Transform::default()));
```

From Blender: the custom properties `ScrollU` and `ScrollV` on the object, each a speed
(a negative `ScrollV` for a waterfall that flows down).
A mesh's own texture coordinates times the texture's width, plus one more width, must
stay under about 2047 texels: the graphics chip's coordinates reach no further.

### `SkyPicture`

Resource. A picture as the sky: a wide strip drawn over the [`Sky`](#sky)'s colours (or the
[`ClearColor`](#clearcolor)), behind everything 3D. It slides sideways as the camera turns,
comes round again, and follows the horizon up and down. Guide: [Light, shadows and sky: A
picture as the sky](lighting/shadows-and-sky.md#a-picture-as-the-sky).

| Field | Default (`SkyPicture::new(texture)`) | |
|---|---|---|
| `texture: TextureId` | | The picture; its left and right edges should fit together. Transparent texels show the sky's colours |
| `scale: u32` | 2 | Screen pixels per texel, a whole number |
| `repeats: Option<u32>` | `None` | How many times the picture is seen in a full turn. `None`: the whole number nearest to the speed the world turns at (5 for 256 texels at scale 2 and a 60° camera) |
| `horizon: Option<u32>` | `None` | The row of the picture, in texels from its top, that lies on the horizon. `None`: its bottom edge |

```rust
let hills = display.load_image_asset("hills.qoi").expect("the sky picture");
commands.insert_resource(SkyPicture::new(hills));
```

Looking along −z, the middle of the picture is in the middle of the screen. It is two
or three sprites, drawn first and without depth, moved by whole pixels: with a whole
number of pixels to a texel the nearest-texel sampling is exact and nothing shimmers.
A 256x128 picture with a palette takes 33 KB of video memory (256x64: 17 KB, 512x128:
65 KB). It is a flat strip: it turns at one speed across the screen, and stays level
when the camera rolls. A picture whose texture has been unloaded is not drawn.

### `Mesh`

Triangles in space, shared by any number of [`Mesh3d`](#mesh3d) entities.

| Constructor | |
|---|---|
| `Mesh::cube(size)`, `Mesh::cuboid(Vec3)` | A box centred on the origin. It has eight corners and no texture coordinates: for a box with a picture on it, build one with four corners of its own per side (`Mesh::new` and `.with_uvs`), as `Block` in `examples/gleamway/src/world.rs` does |
| `Mesh::sphere(radius, rings, segments)` | A ball with texture coordinates that wrap a picture round it once |
| `Mesh::new(positions, triangles)` | From corner positions and triangles (three `u16` indices each, counter-clockwise seen from outside) |
| `Mesh::from_obj(text)` | From a Wavefront OBJ file's text: positions, texture coordinates and faces |
| `Mesh::merged(&[(mesh, offset, color)])` | Several meshes as one, each part with its own colour |
| `mesh.repeated(&[Transform]) -> Mesh` | One mesh made of a copy of this one at each place, for scenery that never moves: one fixed cost per 110 triangles instead of one per copy. The copies together may have at most 65 535 positions; more panics. See [Many copies](models/billboards-and-copies.md#many-copies-of-one-mesh) |

| Builder method | |
|---|---|
| `.with_uvs(Vec<Vec2>)` | Texture coordinates, one per position, 0..1 across and down. A texture given to a `Mesh3d` whose mesh has none is not shown: the mesh is drawn in its colour alone |
| `.with_normals(Vec<Vec3>)` | Smooth-shading directions from a 3D program, one per position, instead of the ones worked out from the triangles |
| `.with_face_colors(Vec<Color>)` | A colour per triangle, multiplied with the entity's |
| `.with_corner_colors(Vec<Color>)` | A colour per position (vertex painting), multiplied in too |
| `.with_bone_weights(Vec<[u8; 3]>)` | For a mesh bent by bones; scenes set this up themselves |

`mesh.triangle_count()` says how many triangles it has. `mesh.ball()` is the ball that holds every corner (its centre in the mesh's own space, and its radius): what the view and the [draw distance](#drawdistance) measure a mesh by. `mesh.corner_box()` is the lowest and the highest corner of the box that holds every corner (worked out each time it is asked for): what an [`Occluder`](#occluder) made from its mesh is measured by.

### `Meshes`

Resource. All meshes of the game.

Guide: [Levels and loading: Doing it by hand](levels.md#doing-it-by-hand).

```rust
fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>) {
    let cube = meshes.add(Mesh::cube(2.0));
    let tree = meshes.load_obj("tree.obj").expect("tree.obj");   // a file in assets/
    commands.spawn((Mesh3d::new(cube, Color(220, 60, 60)), Transform::default()));
    commands.spawn((Mesh3d::new(tree, Color(255, 255, 255)), Transform::from_xyz(4.0, 0.0, 0.0)));
}
```

`add(mesh) -> MeshId`, `load_obj(name) -> Result<MeshId, ObjError>`,
`get(id) -> Option<&Mesh>` (`None` once the mesh has been unloaded), `len()`,
`is_empty()`, and
`mark() -> MeshMark` with `unload_since(mark)`, which unloads every mesh added since
the mark was taken (see [Levels and loading](#levels-and-loading)).

### `MeshId`

Names a mesh in [`Meshes`](#meshes). `Copy`. Once its mesh has been unloaded the id is
stale: a `Mesh3d` with it is not drawn, and it never comes to name another mesh.

Guide: [Levels and loading: Ids of things that are gone](levels.md#ids-of-things-that-are-gone).

### `Mesh3d`

Component. Draws a mesh at the entity's place in the world (its `GlobalTransform`, so
children follow their parents), lit by the [`Light`](#light), or by the
[`Sun`](#sun)s and the [`Ambient`](#ambient) once that exists.

Guide: [Light, shadows and sky: Coloured lights for what moves](lighting.md#coloured-lights-for-what-moves).

| Field | Default | |
|---|---|---|
| `mesh: MeshId` | | |
| `color: Color` | | The mesh's colour; multiplied with its texture and its face or corner colours (white leaves them unchanged) |
| `texture: Option<TextureId>` | `None` | A picture wrapped over the mesh, which needs texture coordinates |
| `smooth: bool` | false | Shade smoothly across faces (round things) instead of each face flat |
| `alpha_mode: AlphaMode` | `Opaque` | What alpha does; see below |
| `opacity: u8` | 255 | How solid the mesh is; matters with `AlphaMode::Blend`, or with a [`Blend`](#blend) of `Add` or `Subtract` beside the mesh (how much is added or taken away) |
| `repeat: bool` | true | Texture coordinates outside 0..1 tile the texture (true) or stop at its edge |
| `double_sided: bool` | false | Draw triangles seen from behind too |
| `unlit: bool` | false | Baked: ignore every light and show the colour, the corner colours and the texture exactly as they are |

`Mesh3d::new(mesh, color)` with `.smooth()` and `.textured(texture)`; the other fields
are set directly:

```rust
let mut pane = Mesh3d::new(quad, Color(170, 220, 255));
pane.alpha_mode = AlphaMode::Blend;
pane.opacity = 110;
pane.double_sided = true;
commands.spawn((pane, Transform::from_xyz(0.0, 1.0, 0.0)));
```

Keep the scale of a mesh entity the same along all three axes: lighting assumes it.

### `AlphaMode`

What a mesh does with alpha (the texture's alpha times the mesh's opacity).

Guide: [Fog, glows and moving textures: A glowing mesh](effects/blend-modes.md#a-glowing-mesh).

| Variant | |
|---|---|
| `Opaque` | Alpha is ignored. The fastest; the default |
| `Cutout(u8)` | Pixels with alpha below the number are left out, the rest are solid: leaves, fences. Costs almost nothing |
| `Blend` | Pixels are mixed over what is behind them: glass, water. Such meshes are drawn last, farthest first |

To add a mesh to what is behind it (a glow) or take it away (shade) instead of mixing
it over, put the [`Blend`](#blend) component beside the `Mesh3d`.

### `ObjError`

Why a model file could not be read: `BadNumber`, `BadIndex` (a face names a corner that
does not exist), `TooLarge` (more than 65,536 corners), `Empty` (no faces) or
`File(ps2_rt::fs::Error)`.

Guide: [Light, shadows and sky](lighting.md).

## Cameras

Components that place a [`Camera3d`](#camera3d), shake it and choose between several,
the resource that says where a point of the world is on screen, and two components
that follow ([`SpringFollow`](#springfollow) for any entity, [`Follow2d`](#follow2d)
for the 2D camera). The guide is
[Cameras](camera.md); `examples/cameras` uses every type here. Cameras are moved once a
frame, after `Update` and before transforms are passed down to children. What of it has run on a
console is said [there](camera.md).

### `FollowCamera`

Component, on the camera's entity: third person, behind and above `target`, looking at
it. The entity's `Transform` is all the state it has: set it to put the camera
somewhere at once.

Guide: [Cameras: A camera that follows](camera.md#a-camera-that-follows).

| Field | Default (`new`) | |
|---|---|---|
| `target: Entity` | | Whom it follows |
| `distance` | 7 | Metres from the target, along the ground |
| `height` | 3.5 | Metres above the target's origin |
| `look_height` | 1 | It looks at a point this far above the target's origin |
| `look_ahead` | 0 | ... and this far in front of the target, the way it faces (its −z) |
| `speed` | 5 | Each frame it closes `speed` times the frame's length of the gap to its place. 0: no easing |
| `swing: Swing` | `Free` | Which side of the target it stands on; see [`Swing`](#swing) |
| `yaw` | 0 | Radians about the upright axis: the side for `Swing::Fixed` (0 is the +z side), an angle off straight behind for `Swing::Behind`. The stick changes it |
| `stick: Option<Port>` | `None` | The controller whose right stick swings the camera round |
| `turn_speed` | 2.5 | Radians a second at full stick |
| `walls: Option<SceneId>` | `None` | The level whose collision it stays out of: with something between target and camera, it comes forward to this side of it, and eases back out |
| `margin` | 0.3 | Metres it stops in front of a wall; also the nearest it comes to the target (not used with a `radius`) |
| `radius` | 0 | 0: the wall test is a line. More: a ball of this radius is swept, and the camera stops where it touches (the lens's `near`, or a little more) |
| `pitch` | 0 | Radians it is tilted up from where `height` puts it |
| `tilt_speed` | 0 | Radians a second of tilt at full stick (up on the stick: the view looks up). 0: the stick does not tilt it |
| `pitch_limits` | (−0.35, 1.2) | The lowest and highest it may be tilted to, in radians above the point it looks at |
| `aim` | 0 | How far the game wants it in its aiming place: 1 while aiming, 0 otherwise |
| `aiming` | 0 | How far it is there now; follows `aim` at `aim_speed` |
| `aim_speed` | 10 | How quickly `aiming` follows `aim`, as `speed` |
| `aim_distance` | 2 | In the aiming place: metres from the point it looks at... |
| `shoulder` | 0.5 | ... which is this far to the right of the target |
| `spring` | false | Ease with a critically damped spring (`speed` is its stiffness) rather than closing a share of the gap |
| `velocity` | 0 | The spring's speed, kept between frames |

Builders: `new(target)`, `.at(distance, height)`, `.swing(swing)`, `.stick(port)`,
`.walls(level)`, `.ball(radius)`, `.tilt(speed)`, `.aim_place(distance, shoulder)`,
`.spring()`. `step(&mut transform, (target, facing), stick_x, walls, seconds)` is one
frame of it, for a game that drives a camera by hand; `look(...)` is the same with the
whole right stick (`Vec2`), which tilts it when `tilt_speed` is more than 0. Without the
new fields set it places the camera exactly as it always did.
`assist((target, facing), points, level, &assist, seconds) -> AssistHelp` is aim assist
from where the camera is told to be ([`Assist`](#assist)), in the camera's own terms: add
`turn.x` to `yaw` and `turn.y` to `pitch`, multiply `turn_speed` and `tilt_speed` by
`slow`. A `Swing::Free` camera gets no help until it aims.

```rust
commands.spawn((
    Camera3d::default(),
    FollowCamera::new(player).at(6.5, 3.4).stick(Port::ONE).walls(level),
    Transform::from_xyz(0.0, 3.4, 6.5),
));
```

### `Swing`

Where a [`FollowCamera`](#followcamera) stands around its target.

Guide: [Cameras: A camera that follows](camera.md#a-camera-that-follows).

| | |
|---|---|
| `Free` | On the side it is already on; it swings round gently when the target walks sideways. For characters on foot |
| `Behind` | Behind the target's back (the target faces its own −z), turning as it turns. For cars |
| `Fixed` | Always on the side `yaw` says |

### `FixedCamera`

Component: the camera stays where its `Transform` puts it and turns to look at
`target`, at a point `look_height` (1) above its origin.

Guide: [Cameras: Fixed cameras and cameras on a rail](camera/more-cameras.md#fixed-cameras-and-cameras-on-a-rail).

```rust
commands.spawn((Camera3d::default(), FixedCamera::new(player), Transform::from_xyz(-8.0, 5.0, -8.0)));
```

### `RailCamera`

Component: the camera moves along a line through a few points, to the place on the line
nearest to `target`, and looks at the target.

Guide: [Cameras: Fixed cameras and cameras on a rail](camera/more-cameras.md#fixed-cameras-and-cameras-on-a-rail).

| | |
|---|---|
| `RailCamera::new(target, &points)` | A rail through these points in order; `RailCamera::POINTS` (8) at most, more are left out |
| `look_height` | 1: it looks at a point this far above the target's origin |
| `speed` | 5: how quickly it goes to its place, as `FollowCamera::speed`; 0: no easing |
| `points() -> &[Vec3]` | The rail. It is kept in fields a game cannot name: make a `RailCamera` with `new` and set `look_height` and `speed` afterwards; a struct literal does not compile in a game |
| `nearest(point) -> Vec3` | The place on the rail nearest to a point |

```rust
let rail = [Vec3::new(-10.0, 5.0, -9.0), Vec3::new(0.0, 6.0, -11.0), Vec3::new(10.0, 5.0, -9.0)];
commands.spawn((Camera3d::default(), RailCamera::new(player, &rail), Transform::from_translation(rail[0])));
```

### `FirstPerson`

Component: turns the entity's `Transform` to `yaw` and `pitch`, which a controller's
right stick changes. Where the entity is stays yours (make the camera a child of the
player, at its eyes).

Guide: [Cameras: A first-person camera](camera/more-cameras.md#a-first-person-camera).

| Field | Default (`new`) | |
|---|---|---|
| `yaw` | 0 | Radians about the upright axis: 0 looks along −z, more turns left |
| `pitch` | 0 | Radians above the horizon |
| `stick: Option<Port>` | the port given | The controller whose right stick looks around; `None`: you set `yaw` and `pitch` |
| `turn_speed` | 2.5 | Radians a second at full stick |
| `pitch_limit` | 1.4 | The furthest it looks up and down, in radians |
| `invert` | false | Stick up looks down |

`turn(stick, seconds)` does what the stick does; `rotation()` is the way it looks;
`forward()` and `right()` are that along the ground, length 1, for walking.

```rust
commands.spawn((Player, Transform::default())).with_child((
    Camera3d::default(),
    FirstPerson::new(Port::ONE),
    Transform::from_xyz(0.0, 1.6, 0.0),
));
```

### `CameraShake`

Component, on a camera's entity: the picture is drawn shaken while that camera is in
use. The camera's `Transform` is not changed.

Guide: [Cameras: Camera shake](camera/more-cameras.md#camera-shake).

| Field | Default | |
|---|---|---|
| `trauma` | 0 | How hard it shakes now, 0 to 1; the picture moves by its square. Fades by itself |
| `decay` | 0.8 | Trauma lost each second |
| `offset` | 0.3 | Metres it moves sideways and up at full trauma |
| `turn` | 0.05 | Radians it turns at full trauma |
| `speed` | 15 | Wobbles a second |

`add(amount)` shakes harder; `shaking()` says whether it shakes; `now()` is the
movement and turn at this moment. `tick(seconds)` moves the shake on by a frame (the
wobble goes on, the trauma fades): the engine calls it once a frame, so a game does not. The wobble comes from the time alone and is the same
on every platform. A shake fades whether or not its camera is the one in use. The
component has one field of its own that a game cannot name, so make it with
`CameraShake::default()` and then set fields; `CameraShake { trauma: 0.5,
..Default::default() }` does not compile in a game.

```rust
fn crash(mut shakes: Query<&mut CameraShake>) {
    for mut shake in &mut shakes {
        shake.add(0.6);
    }
}
```

### `CameraPriority`

Component, `CameraPriority(pub i32)`: with several cameras the picture is drawn from
the one with the highest number. A camera without it counts as 0; among equals, the
camera made first wins.

Guide: [Cameras: Several cameras and glides between them](camera/more-cameras.md#several-cameras-and-glides-between-them).

```rust
commands.entity(door_camera).insert(CameraPriority(1)); // cut to it
```

### `CameraBlend`

Component, on a camera: when it becomes the camera in use, the view glides to it from
where it was (place, direction, field of view, near and far) instead of cutting.

Guide: [Cameras: Several cameras and glides between them](camera/more-cameras.md#several-cameras-and-glides-between-them).

| | |
|---|---|
| `CameraBlend::new(seconds)` | Over this long, slow at both ends (`Ease::QuadraticInOut`) |
| `.ease(ease)` | Along another [`Ease`](#ease) |
| `seconds`, `ease` | The same as fields |

```rust
commands.spawn((Camera3d::default(), FixedCamera::new(player), CameraBlend::new(1.5),
                Transform::from_xyz(-8.0, 5.0, -8.0)));
```

### `View`

Resource: the viewpoint the last frame was drawn from, shake and blend included.

Guide: [Cameras: A marker over a character's head](camera/more-cameras.md#a-marker-over-a-characters-head).

| Method | |
|---|---|
| `world_to_screen(point) -> Option<Vec2>` | Where a point of the world is on screen, in the coordinates of [`Quad`](#quad), [`Sprite`](#sprite) and [`Text`](#text): (0, 0) the centre, +y up, pixels. `None` behind the camera or nearer than `near`; a point off to the side has a place outside the screen |
| `screen_to_ray(point) -> (Vec3, Vec3)` | The line into the world seen at a point of the screen: where it starts (the camera) and its direction, length 1. For [`Collision::ray`](#collision) |
| `aimed_at(&overlaps, level, reach, filter) -> Option<FirstHit>` | What is under the middle of the screen, the level or a collider ([hit queries](#hit-queries)) |
| `eye() -> Transform` | Where the camera is and how it is turned |
| `lens() -> Camera3d` | Its field of view and distances |
| `half_size() -> Vec2` | Half the screen in pixels: the 2D coordinates of its top right corner |
| `View::new(&camera3d, &global_transform, &display)` | The view from any camera, for this frame's place of one you move yourself. The picture's shape ([`Aspect`](#aspect)) comes from the display, so on a wide screen every method here stays exact |

```rust
fn name_tag(view: Res<View>, heroes: Query<&Transform, With<Hero>>,
            mut tags: Query<&mut Transform, (With<NameTag>, Without<Hero>)>) {
    let (Ok(hero), Ok(mut tag)) = (heroes.single(), tags.single_mut()) else { return };
    if let Some(at) = view.world_to_screen(hero.translation + Vec3::Y * 2.0) {
        tag.translation = at.extend(tag.translation.z);
    }
}
```

### `SpringFollow`

Component: the entity follows another on a spring. Each frame, after `Update` and after
characters have walked, its `Transform` moves towards the target's place plus `offset`.
Only the place is followed. The entity should have no parent; when the target is gone
it stays where it is. Guide: [Following on a spring](sight/following.md#the-follow-stiffness-and-damping-properties);
`examples/guards`. Passed on a console, in `guards` (27 December 2026).

| Field | Default | |
|---|---|---|
| `target` | | Whom to follow |
| `offset` | `Vec3::ZERO` | Where to be, from the target's place: along the world's axes, or the target's own with `relative` |
| `relative` | false | `offset` turns with the target |
| `stiffness` | 8.0 | How hard the spring pulls, per second (the ω of [`Spring`](#spring)): 99 % of the way in 6.6 / stiffness seconds at a damping of 1 |
| `damping` | 1.0 | 1: as fast as it can without swinging past. Below 1 it swings about the place, above 1 it is slower |
| `velocity` | `Vec3::ZERO` | How fast it is moving, kept by the engine; set it to give a push |

`SpringFollow::new(target)` with the builders `.offset(vec3)`, `.relative()`,
`.stiffness(per_second)`, `.damping(ratio)` and `.settling(seconds)` (the stiffness
that gets it 99 % of the way in that time).

```rust
commands.spawn((Drone, SpringFollow::new(player).offset(Vec3::Y * 3.5)));
commands.spawn((Lantern, SpringFollow::new(hand).stiffness(12.0).damping(0.4)));
```

### `spring_toward`

`spring_toward(&mut value, &mut velocity, target, stiffness, damping, seconds)`: one
step of a spring with a damping of choice, on a `Vec3`. The arithmetic of
[`SpringFollow`](#springfollow) for a value of your own. A damping of 1 is
[`Spring::step`](#spring) exactly; any other is the exact solution of the same
equation, so one long step comes to the same place as many short ones. A stiffness of
zero or less lets the value drift on at its velocity.

```rust
// A needle that quivers when the value jumps.
spring_toward(&mut needle.at, &mut needle.speed, Vec3::X * fuel, 20.0, 0.3, time.delta_secs());
```

### `Follow2d`

Component: the [`Camera2d`](#camera2d) follows an entity. Put it on any entity; that
entity is not moved, the `Camera2d` resource is, after `Update`. Remove it to move the
camera yourself again. Guide: [A 2D camera that follows](sight/following.md#the-follow2d-and-followspeed-properties);
`examples/guards`. Passed on a console, in `guards` (27 December 2026).

| Field | Default | |
|---|---|---|
| `target` | | Whom to keep in view: its place in the 2D world, in pixels |
| `offset` | `Vec2::ZERO` | Where on the screen the target is kept, from the middle |
| `dead_zone` | `Vec2::ZERO` | Half the size of the box the target may move in without the camera moving |
| `speed` | `f32::INFINITY` | The fastest the camera scrolls, in pixels a second |
| `limits` | `None` | `Some((low, high))`: the lowest and highest place of the camera |

`Follow2d::new(target)` with the builders `.offset(x, y)`, `.dead_zone(half_width,
half_height)`, `.speed(pixels_a_second)` and `.limits(low, high)`.
`step(camera, target, seconds) -> Vec2` is where the camera goes in one frame, for a
camera kept somewhere else.

```rust
commands.spawn(Follow2d::new(hero).dead_zone(48.0, 32.0).speed(240.0));
```

## Scenes from Blender

How the files are made is in [From Blender to the PS2](BLENDER.md); this is the code
side.

### `Scenes`

Resource. Every scene that is loaded.

| Method | |
|---|---|
| `load(path, &mut display, &mut meshes) -> Result<SceneId, SceneError>` | Loads a scene file with its textures and meshes; `path` is its place in `assets/` with `.scn` for `.glb` (`props/PROP_Barrel.scn`). A file loaded before is not loaded again |
| `load_level(name, ..) -> Result<SceneId, SceneError>` | `levels/LVL_<name>` with `collision/COL_<name>` if there is one, and the props its `PropSpawn` objects ask for |
| `load_bytes(&bytes, ..)` | Like `load`, from a scene file already in memory (`include_bytes!`) |
| `spawn(scene, &mut commands) -> Entity` | Makes the scene's entities. Returns the root, which every top-level object is a child of: move it to move everything, despawn it to remove everything. The root carries the scene's [`AnimationPlayer`](#animationplayer) |
| `spawn_under(scene, root, &mut commands)` | The same under an entity of your own (which needs a `Transform`). `root` always gets an [`AnimationPlayer`](#animationplayer), whether or not the scene has animations |
| `collision(level) -> Option<&Collision>` | What to collide with in a level loaded by `load_level` |
| `add_collision(collision) -> SceneId` | Hands over the [`Collision`](#collision) of a level made in code, so that it has a `SceneId` like a loaded one: for [`FollowCamera::walls`](#followcamera), and for [`BlobShadow`](#blobshadow)s, which then find its floor |
| `set_collision(level, collision)` | Puts new collision in the place of a level's (a door that opened) |
| `use_converter_cells(on)` | Levels loaded from then on build their collision with the lookup cell the asset converter chose for their `COL_` file, instead of 4 m. Off unless switched on; see [Choosing the cell size](collision/costs.md#choosing-the-cell-size) |
| `objects(scene)` | The scene's objects as they are in the file: name, `Transform` relative to the parent, [`Properties`](#properties). For reading what a level says without spawning it |
| `object_count(scene) -> usize` | |
| `animations(scene)` | The names of its animations, in file order |
| `animation(scene, name) -> Option<usize>` | The number of the animation called `name`, for `AnimationPlayer::play` |
| `animation_length(scene, number) -> f32` | In seconds |
| `object_named(scene, name) -> Option<usize>` | The number of the object with that Blender name (file order), from a sorted list: nothing is searched |
| `entity_named(&player, name) -> Option<Entity>` | The entity spawned for that object; `player` is the `AnimationPlayer` on the root the scene was spawned under |
| `marker(scene, name) -> Option<Transform>` | Where that object is in the scene, read from the file |
| `markers(scene, prefix)` | Every object whose name starts with `prefix`, as (name, `Transform`), in the order of the names: `Crate`, `Crate.001`, ... |
| `spawn_points(scene)`, `spawn_point(scene, name) -> Option<Transform>` | The objects with a `SpawnPoint` property; one's name is the property's text, or else the object's name |
| `load_prop(name, ..) -> Result<SceneId, SceneError>` | `props/PROP_<name>`, once |
| `spawn_prop(name, transform, &mut commands, ..) -> Result<Entity, SceneError>` | One more copy of that prop at a place; all copies share its meshes and textures |
| `is_loaded(scene) -> bool`, `len()`, `is_empty()` | Whether a scene is still loaded; how many are; whether none is |
| `mesh_named(scene, name) -> Option<Mesh3d>` | The mesh of that object as the scene draws it (its first material), to draw more of it yourself: for [`Instances`](#instances) |
| `add_animation_event(scene, animation, time, name) -> bool` | Declares an event `time` seconds into an animation; see [`AnimationEvents`](#animationevents). False if there is no such animation. The time is not checked: one past the animation's end is accepted, returns true, and is never reached |
| `animation_events(scene, animation)` | That animation's events in the order of their times: (seconds, name) |
| `event_name(&event) -> &str` | The name of the event an [`AnimationEvent`](#animationevent) is about |
| `keep_ledges()` | From now on, keep each loaded level's grab points as its `COL_` file has them, for `ledges` ([`Tiles`](#tiles) calls it) |
| `ledges(level) -> Ledges` | The grab points the converter wrote into a loaded level's `COL_` file, without reading the file again (see [`Ledges`](#ledges)); only for a level loaded after `keep_ledges()` |
| `apply_lods(&player, &mut commands) -> usize` | Gives a spawned scene's objects their [`Lod`](#lod)s from their names; what [`lods_from_names`](#lods_from_names) calls |
| `mark(&display, &meshes) -> LoadMark` | Notes everything that is loaded now |
| `unload_since(mark, &mut display, &mut meshes)` | Unloads everything loaded since the mark: scenes, meshes, textures, fonts. See [Levels and loading](#levels-and-loading) |

```rust
fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    let level = scenes.load_level("Pond", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the level: {error:?}"));
    scenes.spawn(level, &mut commands);
    // Where the level says the player starts, without waiting for its entities.
    let start = scenes.objects(level)
        .find(|(_, _, properties)| properties.has("SpawnPoint"))
        .map(|(_, at, _)| at.translation);
}
```

Each object becomes an entity with a `Name`, a `Transform` and its parent. Mesh objects
get a [`Mesh3d`](#mesh3d) (one child more per extra material), the first camera a
[`Camera3d`](#camera3d), the first sun sets the [`Light`](#light), and custom
properties become [components](#behaviour-from-custom-properties).

### `SceneId`

Names a loaded scene. `Copy`. Once its scene has been unloaded the id is stale:
`Scenes` answers `None`, 0 or nothing about it, spawning it gives an empty root, and it
never comes to name another scene.

Guide: [Cameras: The right stick, and keeping out of walls](camera.md#the-right-stick-and-keeping-out-of-walls).

### `SceneError`

Why a scene could not be loaded: `File(ps2_rt::fs::Error)` (the `.scn` could not be
read: check the name and the folder), `Format` (not a scene, cut short, or a version
this engine does not read: rebuild so the converter runs again) or
`Texture(ImageError)` (one of its textures could not be loaded).

Guide: [From Blender to the PS2: What the tools print](BLENDER.md#what-the-tools-print).

### `AnimationPlayer`

Component, on the entity a scene was spawned on or under. Plays one of the scene's
animations on its entities.

Guide: [From Blender to the PS2: What carries over](BLENDER.md#what-carries-over).

| Member | |
|---|---|
| `time: f32` | Seconds into the animation |
| `speed: f32` | 1 normal, 2 twice as fast, 0 paused, negative backwards |
| `repeat: bool` | Start over at the end, or stop on the last pose |
| `play(number) -> &mut Self` | Starts an animation from its beginning. Objects it does not move return to their rest pose |
| `stop()` | Stops animating; objects stay as they are |
| `playing() -> Option<usize>` | |
| `scene() -> SceneId` | The scene these entities were spawned from |
| `entity(index) -> Option<Entity>` | The entity spawned for the scene's object number `index` |
| `clone_for_another_animation()` | A second player for the same entities, to put on another entity and play a second animation at the same time (on different objects) |

```rust
fn walk_or_idle(scenes: Res<Scenes>, mut players: Query<(&mut AnimationPlayer, &Player)>) {
    for (mut animation, player) in &mut players {
        let name = if player.moving { "Walk" } else { "Idle" };
        let wanted = scenes.animation(animation.scene(), name);
        if wanted.is_some() && animation.playing() != wanted {
            animation.play(wanted.unwrap());
        }
    }
}
```

A freshly spawned player plays nothing: start one in a system that looks for
`Added<AnimationPlayer>` (`examples/scene`, `examples/gallery`). `examples/puppet` is a
viewer for all of this.

### `Skin`

Component, given by `Scenes::spawn` to every mesh that has an armature in Blender. It
makes the mesh follow its bones, which are ordinary entities that animations move.
Nothing is set up by hand. `bone_count()` and `bounds()` (the box around the bent mesh
this frame, in the mesh's own space; `None` before the first frame) are there for
checks and for curiosity. See [Bones](animation/bones.md#in-blender-an-armature) for the modelling rules.

### `Collision`

What to collide with in a level: the triangles of its `COL_` collection and of its
`ColliderMarker` objects. Get it from `Scenes::collision`, or build one in code.

| Method | |
|---|---|
| `Collision::from_triangles(Vec<[Vec3; 3]>) -> Collision` | Collision from triangles of your own (corners anticlockwise seen from the front), for a level built in code. At most 65 535 triangles: more are dropped without a message. Allocates: build it when a level starts or changes, not every frame |
| `ray(from, direction, reach) -> Option<Hit>` | The first surface a ray meets, no further than `reach` metres. `direction` can have any length but zero. Surfaces count from both sides |
| `segment(from, to) -> Option<Hit>` | The first surface the straight line between two points meets; `None` means they see each other |
| `ground(point, step) -> Option<f32>` | The height of the floor under `point`: the highest walkable surface that is not above the point by more than `step` (for a walking ball, the height of a ledge it can step onto). `None` over a hole or outside the level |
| `push_out(centre, radius) -> Vec3` | Moves a ball out of any wall it overlaps and returns where it ends up. Call it with where the player wants to be: sliding along walls comes for free |
| `sweep_ball(from, to, radius) -> Option<SweepHit>` | Where a ball moving in a straight line from `from` to `to` first touches the level ([`SweepHit`](#sweephit)), `None` if it gets there freely. Exact, so nothing passes through a thin wall however fast. Surfaces count from both sides. A ball that already overlaps a surface touches it at time 0 if it moves further in, and passes it by if it moves away or along it |
| `sweep_capsule(from, to, radius, half_height) -> Option<SweepHit>` | The same for an upright capsule: a ball of `radius` round every point from `half_height` below its middle to as far above. `from`, `to` are where its middle is |
| `closest_point(point, max_distance) -> Option<Nearest>` | The nearest point of the level no further than `max_distance` ([`Nearest`](#nearest)) |
| `overlap_ball(centre, radius) -> bool`, `overlap_capsule(centre, radius, half_height) -> bool` | Whether the shape overlaps any surface (touching does not count): "is there room to stand up here?" |
| `overlap_ball_into(centre, radius, &mut Vec<usize>)` | The numbers of the triangles a ball overlaps, into a list that is emptied first; nothing is allocated while it has room |
| `triangle(index) -> Option<[Vec3; 3]>` | The corners of a triangle, by the number a sweep or an overlap gave |
| `Collision::from_triangles_with_cell(triangles, cell) -> Collision` | `from_triangles` with lookup cells of `cell` metres instead of 4: a cell over 32 counts as 32, and one under 0.5 (or not a number) as 4, not as 0.5. A grid has at most 64 cells a side, so in a level wider than 64 cells the cells grow to cover it, without a message. The answers are the same; how many triangles each question tries changes. See [Choosing the cell size](collision/costs.md#choosing-the-cell-size) |
| `Collision::suggested_cell(&triangles) -> f32` | The cell the asset converter would choose for these triangles. Allocates |
| `cell_size() -> f32` | This collision's lookup cell, in metres |
| `len()`, `is_empty()` | The number of collision triangles |

Walking with only these two, by hand:

```rust
let mut wanted = at.translation + step;
if let Some(collision) = scenes.collision(game.level) {
    // Walls push a ball at waist height back out; the floor sets the height.
    let waist = collision.push_out(wanted + Vec3::Y * 0.6, 0.4);
    wanted = Vec3::new(waist.x, wanted.y, waist.z);
    if let Some(floor) = collision.ground(wanted + Vec3::Y * 0.6, 0.0) {
        wanted.y = floor;
    }
}
at.translation = wanted;
```

A [`Character`](#character) does this and more (steps, slopes, gravity, jumping): use
it rather than these two unless you want something else. Rays are described under
[`Hit`](#hit). A surface counts as floor when it is
within 60° of level and as wall otherwise. A surface is floor whichever way it faces,
so the underside of a slab is "ground" for a point below it: give `ground` a point at
or above the feet, never far below.

## More for models

Billboards, level of detail, mixed animations, events, bones to hang things on, many
copies. The guides are [Models, materials and copies](models.md),
[Levels of detail](lod.md), [Animation](animation.md) and
[Feet on the ground, hands on points](ik.md); `examples/extras` uses most of it.
Each of these enlists its own work when the first one is
spawned: a game without them has no code for them.

### `Billboard`

Component. A picture in the 3D world that faces the camera, at the entity's
`Transform`; hidden by whatever is in front of it. Drawn as one sprite of the graphics
chip, after all meshes.

Guide: [Models, materials and copies: Billboards](models/billboards-and-copies.md#billboards).

| Member | |
|---|---|
| `Billboard::new(texture, size: Vec2)` | The whole texture, `size` metres wide and high, centred on the entity, facing the camera fully, cut out where the texture is less than half opaque |
| `.standing()` | Upright in the world, bottom edge on the entity's place: a tree |
| `.region((left, top, right, bottom))` | Only this part of the texture, in texels |
| `.soft()` | Mixed over what is behind it instead of cut out: smoke, a glow |
| `texture: TextureId`, `size: Vec2` | `size` is in metres, times the entity's scale |
| `region: Option<(u32, u32, u32, u32)>` | `None` = all of the texture |
| `tint: Color`, `opacity: u8` | Multiplies the texture's colour; 255 = as opaque as the texture says. Below 255 a cut-out billboard is mixed over what is behind it too |
| `offset: Vec2` | Where the picture is relative to the entity, in widths and heights: (0, 0) centred, (0, 0.5) standing on it |
| `upright: bool` | Turn only about the vertical axis (shorter seen from above, and not drawn at all from straight above, where it has no height), or face the camera fully |
| `cutout: Option<u8>` | Pixels with alpha below this are left out and the rest hide what is behind them. `None`: soft; drawn after the others, farthest first, hiding nothing |

```rust
commands.spawn((
    Billboard::new(tree_texture, Vec2::new(2.0, 3.0)).standing(),
    Transform::from_xyz(4.0, 0.0, -12.0),
));
```

With a [`SpriteAnimation`](#spriteanimation) on the same entity and no `Sprite`, the
billboard shows that animation's frames. It stays upright on screen when the camera
rolls, and no light falls on it.

### `Lod`

Component, beside a [`Mesh3d`](#mesh3d). Swaps `Mesh3d::mesh` by the entity's distance
from the camera (the camera of the frame before, to the entity's origin).

Guide: [Levels of detail: Level of detail by distance](lod.md#level-of-detail-by-distance).

| Member | |
|---|---|
| `Lod::new(finest: MeshId)` | Starts with the mesh shown up close |
| `.then(mesh, distance)` | A coarser mesh, shown from `distance` metres on. As many as you like, in rising order of distance (`Lod::LEVELS`, 4, is no longer a limit) |
| `.hide_beyond(distance)` | Not drawn at all beyond `distance` metres (with the same margin); `hidden_beyond()` reads it back |
| `hysteresis: f32` | How far past a distance the switch happens, as a share of it. 0.1 by default: with 20 m, coarser from 22 m, finer again inside 18 m |
| `levels() -> &[(MeshId, f32)]` | The meshes with their distances, finest first |
| `level() -> usize` | The one showing now: 0 is the finest, `levels().len()` hidden |

```rust
commands.spawn((
    Mesh3d::new(tree, Color(255, 255, 255)),
    Lod::new(tree).then(tree_coarse, 15.0).then(tree_coarsest, 40.0),
    Transform::from_xyz(4.0, 0.0, -30.0),
));
```

Only the mesh changes: colour, texture and the rest of the `Mesh3d` stay. `Lod` is
`Clone` but no longer `Copy` (it holds a list). For versions read from the disc only
near their distance, see [`Tiles`](#tiles).

### `lods_from_names`

A system, not added by the plugin. In `Update` it gives every scene that is spawned its
[`Lod`](#lod)s from the names of its objects (`Rock_LOD1` beside `Rock`; see
[Level of detail from names](lod.md#made-by-hand-in-blender)), in the frame after the spawn.
It calls `Scenes::apply_lods`.

```rust
app.add_systems(Update, bevy_ps2::lods_from_names);
```

### `Instances`

Component. Many copies of one mesh from one entity. Each copy's place is relative to
the entity's `Transform`; each is checked against the view on its own and drawn as a
`Mesh3d` would be. It saves the entities, not the per-copy hand-off to the vector unit:
see [Many copies](models/billboards-and-copies.md#many-copies-of-one-mesh) for what to use when.

| Member | |
|---|---|
| `Instances::new(mesh: Mesh3d, capacity)` | Room for `capacity` copies; never grows |
| `Instances::at(mesh, &[Transform])` | Exactly these copies |
| `mesh: Mesh3d` | What every copy looks like |
| `push(place) -> Option<usize>` | One more copy; its number, or `None` when full |
| `set(index, place)` | Moves a copy |
| `swap_remove(index)` | Takes a copy out; the last one takes its number |
| `clear()`, `places() -> &[Transform]`, `len()`, `is_empty()`, `capacity()` | |

```rust
let mut posts = Instances::new(Mesh3d::new(post, Color(120, 90, 60)), 64);
for n in 0..40 {
    posts.push(Transform::from_xyz(n as f32 * 1.5, 0.0, 0.0));
}
commands.spawn((posts, Transform::default()));
```

Does not combine with [`Lod`](#lod) or [`Skin`](#skin).

### `AnimationBlend`

Component, on the entity with the [`AnimationPlayer`](#animationplayer). Mixes a second
animation into the one the player plays.

Guide: [Animation: Mixing two animations](animation/mixing-and-events.md#mixing-and-cross-fading-animations).

| Member | |
|---|---|
| `AnimationBlend::new()` | Nothing mixed in yet; the player plays as without it |
| `.in_step()` | The same with `in_step` set |
| `hold(animation, weight)` | Mixes `animation` in at `weight` (0 = the player's alone, 1 = this one alone) and keeps it there. Calling it again with the same animation only changes the weight |
| `cross_fade(animation, seconds)` | Fades `animation` in over that time; at the end the player plays it alone and nothing is mixed |
| `clear()` | Stops mixing at once |
| `animation() -> Option<usize>`, `fading() -> bool` | What is mixed in; whether a cross-fade is under way |
| `time`, `speed: f32`, `repeat: bool` | The second animation's, as the player's own. `speed` is not used while `in_step` is set |
| `weight: f32` | The second animation's share of the pose; a cross-fade moves it |
| `in_step: bool` | Keep the second animation as far through its length as the player's is through its own |

```rust
fn run(scenes: Res<Scenes>, mut heroes: Query<(&AnimationPlayer, &mut AnimationBlend)>) {
    for (player, mut blend) in &mut heroes {
        if let Some(run) = scenes.animation(player.scene(), "Run") {
            blend.cross_fade(run, 0.25);
        }
    }
}
```

Positions and scales are mixed along a straight line, rotations the shorter way round.

### `AnimationLayers`

Component, on the entity with the [`AnimationPlayer`](#animationplayer) (beside an
[`AnimationBlend`](#animationblend) or not). Up to `MAX_LAYERS` (8) more animations over
what the player (and the blend) play, each on the bones of a [`BoneMask`](#bonemask). The
guide is [Animation layers](animation/layers.md#animation-layers).

| Member | |
|---|---|
| `AnimationLayers::new()` | No layers yet; the player plays as without it |
| `layer(slot, animation, weight, mask) -> &mut Layer` | The layer in `slot` (`0..MAX_LAYERS`, made if needed) plays `animation` on `mask`, held at `weight`. Each part changes only if it differs: can be called every frame. Panics past `MAX_LAYERS` |
| `slot(slot) -> &mut Layer` | The layer in `slot`, made empty (no animation, weight 0) if needed |
| `get(slot)`, `get_mut(slot)` | The layer, if made |
| `stop_all()` | Stops every layer |

```rust
const UPPER: usize = 0;
layers.layer(UPPER, aim, 0.0, BoneMask::from_bone("spine_02")).fade_to(1.0, 0.2);
layers.layer(1, breathe, 1.0, BoneMask::all()).with_mode(LayerMode::Additive);
```

Layers apply in slot order. A layer at weight 0 (or without an animation) leaves the pose
under it exactly. Layers send no animation events. Passed on a console, in `layers` (27
December 2026).

### `Layer`

One layer of an [`AnimationLayers`](#animationlayers).

Guide: [Animation layers](animation/layers.md#animation-layers).

| Member | |
|---|---|
| `play(animation)`, `stop()`, `animation()` | Plays an animation from its beginning (the same one again changes nothing); stops; what plays |
| `mask(BoneMask)`, `mask_size()`, `masks(object)` | Sets the bones it moves; how many the mask picked; whether it picked object number `object`. A mask is matched against the scene in the first frame the layer plays at a weight above 0: until then, and for a layer held at weight 0, `mask_size()` is 0. A known fault: for `BoneMask::all()` `mask_size()` counts in whole groups of 32, so a scene of 16 objects reports 32; `masks(object)` and the pose are right |
| `hold(weight)`, `fade_to(weight, seconds)`, `fading()` | Sets the weight at once, or eases it there along `ease` |
| `speed_to(speed, seconds)` | Eases the speed there |
| `with_mode(LayerMode)` | Override or additive |
| `time`, `speed: f32`, `repeat: bool` | As the player's own (1, true by default) |
| `in_step: bool` | Keep as far through its animation as the player is through its own (false) |
| `weight: f32` | 0 (the pose under it, exactly) to 1 |
| `mode: LayerMode` | `Override` by default |
| `ease: Ease` | The curve of the fades: `Ease::SmoothStep` by default |

### `BoneMask`

Which bones a layer moves, by their names in Blender. `Copy`, made without allocating
(can be a `const`); matched against the scene once. Up to `MASK_NAMES` (8) names besides
a `bones` list.

Guide: [Animation: Layers: another animation on part of the body](animation/layers.md#animation-layers).

| Member | |
|---|---|
| `BoneMask::from_bone(name)` | That bone and everything under it |
| `BoneMask::bones(&[names])` | Exactly those bones |
| `BoneMask::all()`, `BoneMask::none()` | Every object of the scene; nothing |
| `.and_below(name)`, `.and_bone(name)`, `.except_below(name)` | Adds a bone with what is under it, a bone alone; takes a bone and what is under it out |
| `.with(name, Pick)` | The same with a [`Pick`](#pick): `Below`, `Only`, `NotBelow` |

Names are applied in order: the list, then the names as added. A name the scene does
not have picks nothing.

### `LayerMode`

How a [`Layer`](#layer)'s pose goes over what is under it. `Override` (default): in
place of it on the masked bones, mixed by the weight; a masked bone the layer's
animation does not move stands as in the file. `Additive`: what the layer's animation
changes from the rest pose (the file's) is added, times the weight; bones it does not
move are left alone.

Guide: [Animation: Layers: another animation on part of the body](animation/layers.md#animation-layers).

### `Pick`

How a name of a [`BoneMask`](#bonemask) picks bones: `Below` (the bone and all under
it), `Only` (the bone alone), `NotBelow` (takes the bone and all under it out).

Guide: [Animation layers: Masks](animation/layers.md#masks).

### `MAX_LAYERS`

Constant, 8: how many layers one [`AnimationLayers`](#animationlayers) holds (slots
`0..MAX_LAYERS`).

Guide: [Animation: Layers: another animation on part of the body](animation/layers.md#animation-layers).

### `MASK_NAMES`

Constant, 8: how many names one [`BoneMask`](#bonemask) holds besides its `bones` list;
more are left out.

Guide: [Animation layers: Masks](animation/layers.md#masks).

### `AnimateByState`

Component, `AnimateByState<S>`, on the entity with the
[`AnimationPlayer`](#animationplayer) and a state component `S` of the game's own (an
enum that implements [`StateKey`](#statekey)). A table from each state to an animation
of the entity's scene: when the state becomes another, its animation is started,
cross-faded if the entity has an [`AnimationBlend`](#animationblend). With `on_layer`
it drives a layer of the entity's [`AnimationLayers`](#animationlayers) instead of the
whole body. The guide is [Animation from a state machine](animation/states.md#animation-from-a-state-machine).

| Member | |
|---|---|
| `AnimateByState::<S>::new()` | An empty table |
| `.with(state, clip)` | In `state`, play `clip`: a name (`"Walk"`), a number, or a [`StateClip`](#stateclip). A second entry for a state replaces the first |
| `.with_key(key, clip)` | The same by the state's number |
| `.with_blend(seconds)` | The change takes this long for entries that do not say (0.2 s unless set; 0: at once) |
| `.on_layer(slot, mask)` | The whole table plays on layer `slot`, on the bones of `mask` |
| `pace: f32` | What the speed of `paced()` entries is multiplied by; 1 unless the game writes it |
| `time: f32` | The seconds into its animation that a `driven()` entry shows; 0 unless the game writes it. Read by the engine's jobs ([`Ps2Systems::Jobs`](#ps2systems)), before the frame's pose is made: write it in `Update`, or `.before(Ps2Systems::Jobs)` |
| `set(&state, clip)` | Adds or replaces an entry while the game runs |
| `get(&state)`, `blend()` | The state's entry, if any; the table's blend time |
| `animation(&state)` | The number of the animation the state's entry was matched to in the scene (after its first frame) |
| `current()` | The number of the state the animation was last set for |
| `restart()` | Starts the current state's entry again next frame |
| `AnimateByState::<S>::BLEND` | Constant, 0.2: the blend time of a new table |

```rust
commands.spawn((
    Move::Idle,
    AnimationBlend::new(),
    AnimateByState::<Move>::new()
        .with(Move::Idle, "Idle")
        .with(Move::Walk, StateClip::named("Walk").paced())
        .with(Move::Jump, StateClip::named("Jump").once().with_blend(0.1)),
    Transform::default(),
));
// later, anywhere: *state = Move::Walk;
```

The state's number is compared every frame after `Update`; the same state again restarts
nothing, and a state without an entry changes nothing. Without an `AnimationBlend`, or at 0
seconds, the player switches. A change during a cross-fade starts from whichever of the two
animations has more than half the weight. A job made for each `S` a game uses: no code without
one. Passed on a console, in `states` (27 December 2026).

### `StateKey`

Trait for a game's state component: `fn key(&self) -> u32`, a number for each state.
Two values with the same number are one state to a table, so a state that carries data
decides what counts as a change.

```rust
impl StateKey for Move {
    fn key(&self) -> u32 { *self as u32 }               // an enum without data
}

impl StateKey for Doing {
    fn key(&self) -> u32 {
        match self {
            Doing::Standing => 0,
            Doing::Jumping { .. } => 1,                  // whatever its data
        }
    }
}
```

### `StateClip`

One entry of an [`AnimateByState`](#animatebystate) table.

| Member | |
|---|---|
| `StateClip::named("Walk")` | The animation with this name in Blender |
| `StateClip::number(n)` | The animation with this number (`Scenes::animation`) |
| `StateClip::off()` | None: on the body the player stops, on a layer the layer fades out |
| `.with_speed(speed)` | Its speed (1 unless set) |
| `.once()` | Played once, stopping on the last pose (it repeats unless set) |
| `.with_blend(seconds)` | Seconds the change to this state takes; 0: at once. Without it, the table's |
| `.paced()` | The speed is multiplied by the table's `pace` every frame |
| `.driven()` | The game sets its time: the table switches and cross-fades to the animation but never plays it; every frame it shows the pose at the table's `time`. Past the end: the last pose with `once()`, round again without. `speed` and `paced` are not used, and the animation's events are not sent |
| `.on_layer(slot, mask)` | Played on that layer of the entity's `AnimationLayers`, on the bones of the [`BoneMask`](#bonemask) |
| `.with_weight(weight)` | On a layer: the weight it is brought to (1 unless set) |
| `clip`, `speed`, `repeat`, `blend`, `paced`, `layer`, `weight`, `driven` | The same as public fields |

```rust
StateClip::named("Run").with_speed(1.2).with_blend(0.15)
StateClip::named("Aim").on_layer(0, BoneMask::from_bone("Torso"))
StateClip::named("Vault").driven().once()     // by_state.time = progress * VAULT_SECONDS;
```

### `ClipName`

Which animation a [`StateClip`](#stateclip) plays: `Named(&'static str)` (looked up in
the entity's scene once), `Number(usize)` or `Off`.

### `AnimationEvents`

Component, on the entity with the [`AnimationPlayer`](#animationplayer):
`AnimationEvents::default()`. With it, an [`AnimationEvent`](#animationevent) is sent
each time the animation plays through one of its events. With an
[`AnimationBlend`](#animationblend) too, the events are those of whichever animation
has more than half the weight.

Guide: [Animation: Events at a frame of an animation](animation/mixing-and-events.md#animation-events).

### `AnimationEvent`

Message. An animation has played through one of its events (from
[Blender](animation/mixing-and-events.md#animation-events) or `Scenes::add_animation_event`).

| Field | |
|---|---|
| `entity: Entity` | The entity with the `AnimationPlayer` |
| `scene: SceneId`, `animation: usize` | Which animation |
| `event: usize` | The event's number among that animation's, in the order of their times. `Scenes::event_name(&event)` gives its name |

```rust
fn footsteps(scenes: Res<Scenes>, mut events: MessageReader<AnimationEvent>) {
    for event in events.read() {
        if scenes.event_name(event) == "Step" { /* play the footstep */ }
    }
}
```

Sent when the animation's time passes the event, forwards or backwards, each time round
a repeating animation; one at time 0 also when the animation starts. At most a frame
late. A known fault: an event at exactly time 0 of a repeating animation is sent far too
often (167 times in 4 seconds were counted in `examples/extras`, where 3 were due). Until
that is mended, put such an event a little after the start, at 0.02 seconds.

### `BoneAttachment`

Component. Makes its entity a child of a bone (or any named object) of a spawned scene,
the first frame that object can be found; the entity's `Transform` is then relative to
the bone, whose own y axis runs along it.

Guide: [Animation: Attaching to a bone](animation/mixing-and-events.md#things-attached-to-bones).

| Member | |
|---|---|
| `BoneAttachment::new(root, bone)` | `root` is the entity the scene was spawned on or under; `bone` the name in Blender. With a wrong `root` or a name the scene does not have it waits for ever, without a message |
| `.in_metres()` | Keep the `Transform` in metres even if the armature is scaled |
| `root: Entity`, `bone`, `in_metres: bool` | |
| `bone_entity() -> Option<Entity>` | The bone's entity once attached |

```rust
commands.spawn((
    Mesh3d::new(sword, Color(200, 200, 210)),
    BoneAttachment::new(hero, "Hand.R"),
    Transform::from_xyz(0.0, 0.1, 0.0),
));
```

### `FootIk`

Component, on the entity a character was spawned under (the one with its
[`AnimationPlayer`](#animationplayer)), whose `Transform` is where its feet are on flat
ground. Every frame, after the animations and blends, it puts each foot on the floor
under it (in every loaded level's collision), lowers the hips when a foot must reach
lower, and turns each thigh and shin with [`two_bone_ik`](#two_bone_ik). The guide is
[Feet on the ground, hands on points](ik.md#feet-on-the-ground); `examples/feet` shows it.

| Member | |
|---|---|
| `FootIk::new(pelvis, [left, right])` | `pelvis` is the bone that carries both legs (Blender name); each [`Leg`](#leg) names its bones |
| `.reach(lift, drop)`, `.pole(direction)` | The same with `max_lift` and `max_drop`, or `pole`, set |
| `pelvis: Option<Cow<str>>` | `None`: the hips stay where the animation has them |
| `legs: [Leg; 2]` | |
| `pole: Vec3` | Which way the knees bend where the animation holds a leg straight, in the character's axes. +z by default |
| `max_lift`, `max_drop: f32` | How far up and down a foot may be moved, in metres. 0.5 each by default |
| `weight: f32` | 0: the animation alone; 1 (the default): feet fully on the floor |
| `follow: f32` | How quickly the feet follow a change of floor, as a rate a second (15). 0: at once |
| `solved() -> u8` | Feet placed last frame |
| `rise() -> [f32; 2]` | How far each foot is moved now, in metres, before `weight` |
| `bones_found() -> Option<bool>` | Whether every bone named was found; `None` before the scene is spawned. A missing bone is also printed once |

### `Leg`

The bones of one leg of a [`FootIk`](#footik), by their Blender names.

Guide: [Feet on the ground, hands on points: Feet on the ground](ik.md#feet-on-the-ground).

| Member | |
|---|---|
| `Leg::new(hip, knee, ankle)` | Thigh, shin and foot bones |
| `Leg::without_foot(hip, knee, shin)` | For an armature without foot bones: the leg ends `shin` along the shin bone (its own y axis) from the knee |
| `hip`, `knee: Cow<str>`, `ankle: Ankle` | |

### `Ankle`

Where a [`Leg`](#leg) ends: `Ankle::Bone(name)` (a foot bone, which keeps the turn the
animation gives it in the world, so it stays level), or `Ankle::AlongShin(length)`.

Guide: [Models, materials and copies](models.md).

### `HandIk`

Component, on the entity a character was spawned under (the one with its
[`AnimationPlayer`](#animationplayer)): hands on points in the world. Every frame, after the
animations, blends and [`FootIk`](#footik), each arm with a target is turned at the shoulder
and the elbow with [`two_bone_ik`](#two_bone_ik) so its hand comes there (or as near as the
arm reaches), the elbow bending towards `pole` and out to its own side. An arm is named with a
[`Leg`](#leg): upper arm, forearm, and a hand bone or `Leg::without_foot(upper, fore,
hand_length)` (the hand that far along the forearm). When a character has both, set `FootIk`'s
weight to 0 while the hands hold something (hanging, there is no floor under the feet, and it
may move the hips). A job: a game without one has none of its code. `examples/climb` shows it.
Passed on a console, in `climb` (27 December 2026).

Guide: [Feet on the ground, hands on points: Hands on points](ik.md#hands-on-points).

| Member | |
|---|---|
| `HandIk::new([left, right])` | The arms, by their Blender names |
| `targets: [Option<Vec3>; 2]` | Where each hand is to be, in the world; `None`: as animated. Set it every frame (for example `climb.hands().map(Some)`) |
| `pole: Vec3` | Which way the elbows bend, in the character's axes: −z (backwards) by default |
| `weight: f32` | 0: the animation alone; 1 (the default): hands on their targets |
| `solved() -> u8` | Hands placed last frame |
| `bones_found() -> Option<bool>` | Whether every bone named was found; `None` before the scene is spawned |

```rust
commands.entity(hero).insert(HandIk::new([
    Leg::without_foot("UpperArm.L", "LowerArm.L", 0.25),
    Leg::without_foot("UpperArm.R", "LowerArm.R", 0.25),
]));
```

### `two_bone_ik`

Function. `two_bone_ik(root, mid, end, target, pole) -> (Quat, Quat)`: how to turn a
two-bone limb so that its end reaches `target`. All five are `Vec3A` in the world: the
three joints as they are now (shoulder, elbow, wrist; hip, knee, ankle), the point to
reach, and a direction the middle joint should bend towards (only its part across the
line from `root` to `target` counts). The two turns are in the world's axes: the first
turns the whole limb about `root`, the second then turns the lower bone about the middle
joint's new place. Out of reach, the limb points straight at the target; too close, it
folds as far as it can; the bones keep their lengths. No `acos` or `asin`.

Guide: [Feet on the ground, hands on points: Feet on the ground](ik.md#feet-on-the-ground).

```rust
let (first, second) = two_bone_ik(shoulder, elbow, wrist, door_handle, Vec3A::NEG_Z);
upper_arm.rotation = turn_in_parent(first, upper_arm_parent_rotation) * upper_arm.rotation;
forearm.rotation = turn_in_parent(second, first * forearm_parent_rotation) * forearm.rotation;
```

### `turn_in_parent`

Function. `turn_in_parent(turn, parent) -> Quat`: a turn in the world's axes as a bone
whose parent is turned `parent` in the world must take it: put it before the bone's own
`Transform::rotation`.

Guide: [Feet on the ground, hands on points: Feet on the ground](ik.md#feet-on-the-ground).

## Levels and loading

The guide is [Levels and loading](levels.md); `examples/levels` uses the first five,
`examples/doors` the level flow (`LevelExit` and what follows it).

### `Levels`

Resource. The level in play, and switching to another.

Guide: [Levels and loading: 2. Switching levels](levels.md#switching-and-unloading-levels).

| Method | |
|---|---|
| `switch_to(name) -> &mut Levels` | Asks for the level `LVL_<name>`. At the start of the next frame the level in play is despawned and unloaded, with everything loaded since the first switch was carried out; then the new one is loaded a part each frame and spawned |
| `with_prop(name) -> &mut Levels` | With the level just asked for, also load `PROP_<name>` (for `Scenes::spawn_prop`) |
| `unload()` | Takes the level away without loading another |
| `progress() -> Option<f32>` | While a switch is asked for or under way: 0 to 1. `None` otherwise |
| `is_loading() -> bool` | |
| `scene() -> Option<SceneId>` | The level in play; `None` while there is none or one is loading |
| `root() -> Option<Entity>` | Its root entity: what the game spawns as a child of it goes with the level |
| `name() -> Option<&str>` | |
| `just_loaded() -> bool` | True for the first frame in which the game's systems see a new level |
| `switches() -> u32` | Levels brought in so far |
| `error() -> Option<SceneError>` | Why the last switch failed, if it did; no level is in play then |

```rust
fn setup(mut levels: ResMut<Levels>) {
    levels.switch_to("Island").with_prop("Coin");
}

fn loading_bar(levels: Res<Levels>, mut bars: Query<&mut Quad, With<Bar>>) {
    if let (Some(done), Ok(mut bar)) = (levels.progress(), bars.single_mut()) {
        bar.size.x = 400.0 * done;
    }
}
```

Everything loaded after the first switch is carried out, by the engine or by the game,
belongs to a level and is unloaded at the next one: load what stays for the whole game
first. The mark is taken when the switch is carried out, at the start of the frame
after the first `switch_to`, not at the call: what the game loads later in the frame of
that call still stays. The work of switching is enlisted by the first `switch_to`: a
game that never calls it has none of that code and no system for it.

### `Loading`

A scene being loaded a part at a time, for a game that does not use `Levels`:
`Loading::level(name)`, `Loading::scene(path)` or `Loading::prop(name)`, then
`step(&mut scenes, &mut display, &mut meshes)` once a frame. `step` returns `Ok(None)`
while there is more to do and `Ok(Some(scene))` when it is loaded; `progress()` is 0
to 1. A part is 64 KB of a file, one texture, about 2000 triangles of meshes, or a
level's collision. A part is not interrupted: one slow read still stops the picture.

Guide: [Levels and loading: 4. A loading screen](levels.md#a-loading-screen).

```rust
#[derive(Resource)]
struct Coming(Loading);

fn load(mut coming: ResMut<Coming>, mut scenes: ResMut<Scenes>,
        mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    if let Ok(Some(scene)) = coming.0.step(&mut scenes, &mut display, &mut meshes) {
        // loaded: spawn it
    }
}
```

### `LoadMark`

What was loaded at some moment (scenes, meshes, textures, fonts, video memory), from
`Scenes::mark`. `Scenes::unload_since(mark, ..)` unloads everything loaded after it.
`Copy`. Marks nest like a stack: unload the later one first.

Guide: [Levels and loading](levels.md).

```rust
let mark = scenes.mark(&display, &meshes);
let boss = scenes.load("characters/CH_Boss.scn", &mut display, &mut meshes)?;
// ... when the boss is beaten:
scenes.unload_since(mark, &mut display, &mut meshes);
```

### `DisplayMark`

The same for textures and fonts alone: `Display::mark()` and
`Display::unload_since(mark)`. For a 2D game without scenes.

Guide: [Levels and loading](levels.md).

### `MeshMark`

The same for meshes alone: `Meshes::mark()` and `Meshes::unload_since(mark)`.

Guide: [Levels and loading](levels.md).

### `LevelExit`

Component. A way out of the level: when a [`Traveller`](#traveller)'s collider begins
to overlap this entity's, the game switches to another level and the traveller is put
on a spawn point there. The entity needs a [`Collider`](#collider) (a trigger, mostly).
Guide: [Level flow](levels/flow.md#level-flow-by-components-and-messages);
`examples/doors`. Passed on a console, in `doors` (27 December 2026).

| Field | |
|---|---|
| `to: String` | The level to switch to: the name `Levels::switch_to` takes |
| `at: String` | The spawn point of that level to arrive at (a name `Scenes::spawn_point` knows). Empty: the level's first spawn point |

| Function | |
|---|---|
| `LevelExit::new(to, at)` | From two `&str` |
| `LevelExit::from_properties(&Properties) -> Option<LevelExit>` | From an object's custom properties `LevelExit` (text) and `SpawnAt` (text, optional) |

```rust
commands.spawn((
    LevelExit::new("Yard", "from hall"),
    Collider::cuboid(Vec3::new(1.0, 1.0, 0.3)).as_trigger(),
    Transform::from_xyz(0.0, 1.0, -6.0),
));
```

An exit fires once, when the overlap begins, and only in `LevelPhase::Idle`.

### `Traveller`

Component, a tag: this entity may use a [`LevelExit`](#levelexit). Anything else that
overlaps an exit is ignored. It needs a `Collider`, and should be spawned before the
first level so that it does not go with one.

```rust
commands.spawn((Player, Traveller, Collider::sphere(0.4), Transform::IDENTITY));
```

### `PlaceAtSpawn`

Component: `PlaceAtSpawn(pub String)`. Puts the entity on a spawn point of the level in
play (the spawn point's place and turn; the entity's scale stays), once, before the
game's next `Update`: at once if a level is in play, otherwise when the next one arrives.
Then the component is removed. A [`LevelExit`](#levelexit) puts one on its traveller.

| Function | |
|---|---|
| `PlaceAtSpawn::new(name)` | To the spawn point called `name` (the `SpawnPoint` property's text, or the object's name) |
| `PlaceAtSpawn::first()` | To the level's first spawn point, whatever its name (an empty name) |

```rust
commands.spawn((Player, Traveller, PlaceAtSpawn::new("start"), Transform::IDENTITY));
commands.entity(player).insert(PlaceAtSpawn::new("checkpoint 2"));   // later: back there
```

If the level has no such spawn point the entity stays where it is and a line is
printed.

### `LevelPhase`

Resource, an enum to read: what the level flow is doing. `Copy`, `Eq`, `Hash`,
`Default` (`Idle`). There from the first `LevelExit` or `PlaceAtSpawn`, or from
[`LevelFlowPlugin`](#levelflowplugin).

| Value | |
|---|---|
| `Idle` | A level is in play (or none was asked for); exits are open |
| `FadingOut` | A traveller has taken an exit; the screen is being covered |
| `Loading` | The old level has gone and the next is coming in (`Levels::progress`) |
| `FadingIn` | The level is in and things are on their spawn points; the screen clears |

Always in this order, each for one frame at least. A switch asked for with
`Levels::switch_to` has no `FadingOut`.

```rust
fn walk(phase: Res<LevelPhase>) {
    if *phase != LevelPhase::Idle {
        return;
    }
}
```

### `LevelPhaseChanged`

Message: `{ from: LevelPhase, to: LevelPhase }`. Sent at every change of
[`LevelPhase`](#levelphase); what a game's own `States` follows.

```rust
fn follow(mut changes: MessageReader<LevelPhaseChanged>, mut next: ResMut<NextState<Game>>) {
    for change in changes.read() {
        next.set(match change.to {
            LevelPhase::Idle => Game::Playing,
            _ => Game::Loading,
        });
    }
}
```

### `LevelLoaded`

Message: a level has arrived, and every entity with a `PlaceAtSpawn` is on its spawn
point. Sent for every level, however the switch was asked for.

| Field | |
|---|---|
| `level: String` | The level's name |
| `scene: SceneId` | Its scene, for `Scenes::collision`, `Scenes::markers` |
| `root: Entity` | Its root entity (`Levels::root`) |

```rust
fn enter_level(mut loaded: MessageReader<LevelLoaded>, mut commands: Commands) {
    for level in loaded.read() {
        commands.spawn((Enemy, Transform::IDENTITY, ChildOf(level.root)));
    }
}
```

The level flow runs in `PreUpdate`, after `Levels`: a system in `Update` reads this the same frame.

Unlike every other message, it is not dropped after two frames: it stays until its
level goes, and each reader gets it once, whenever it first runs while the level is in
play. A reader behind a condition still gets it:

```rust
// Play begins a frame or more after the level arrived; the message has waited.
app.add_systems(Update, greet.run_if(in_state(Game::Playing)));
```

So there is never more than one in the buffer, and a reader that begins to run in the
middle of a level gets that level's message then.

Guide: [Levels: the phase and the messages](levels/flow.md#the-phase-and-the-messages); [Levels in the cycle](lifecycle/levels.md).

### `LevelUnloaded`

Message: `{ level: String }`. The level that was in play has gone (a switch, or
`Levels::unload`): its entities are despawned and what was loaded for it is unloaded.

```rust
fn left(mut unloaded: MessageReader<LevelUnloaded>) {
    for level in unloaded.read() {
        println!("left {}", level.level);
    }
}
```

### `LevelExitTaken`

Message: `{ exit: Entity, traveller: Entity }`. A [`Traveller`](#traveller) has walked
into a [`LevelExit`](#levelexit) and the switch has begun. Once for each use of an
exit; the moment for a door's sound.

```rust
fn creak(mut taken: MessageReader<LevelExitTaken>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    if taken.read().last().is_some() {
        audio.play(sounds.door, 255);
    }
}
```

### `LevelFade`

Resource, inserted by the game: with it (and `UiPlugin`), taking a
[`LevelExit`](#levelexit) covers the screen with [`Fade`](#fade) before the level goes
and clears it once the next one is in. Without it the level changes at once.

| Field | Default | |
|---|---|---|
| `color: Color` | black | What the screen fades to |
| `seconds: f32` | 0.25 | How long each way; 0 or less: no fade |

```rust
app.insert_resource(LevelFade { color: Color(0, 0, 0), seconds: 0.3 });
```

### `LevelFlowPlugin`

Plugin, for a game whose systems read the level flow's messages or `LevelPhase` before
(or without) any `LevelExit` or `PlaceAtSpawn`: registers the four messages, inserts
`LevelPhase` and starts the job when the app is built. Add it after `Ps2Plugin`.

```rust
App::new().add_plugins((Ps2Plugin, LevelFlowPlugin))
```

## Large worlds

The guide is [Large worlds](tiles.md); `examples/fields`, `examples/streaming` and
`examples/lod` use all of this. Passed on a console, in `fields`, `streaming` and `lod` (27
December 2026). Nothing here is linked into a game that does not insert `Tiles`.

### `Tiles`

Resource. A world of square tiles (each a level, `LVL_` and `COL_`) loaded and given
back around a point; the top-level objects of loaded tiles spawned and despawned by
distance; the props they place loaded and given back by distance, in versions.

| Builder | | Unless set |
|---|---|---|
| `Tiles::new(pattern, size)` | Tiles of `size` metres named by `pattern`: `{x}`, `{y}`, `{x:02}` | — |
| `Tiles::level(name)` | One level always there, its objects and props streamed by distance | — |
| `.named(rule)` | Names from a function of a [`TileCoord`](#tilecoord); `None`: no such tile | — |
| `.origin(x, y)`, `.flip(flip_x, flip_y)` | The numbers in tile (0, 0)'s name; names counting the other way | (0, 0), neither |
| `.around(rings)`, `.around_xy(x, y)` | Keep a rectangle around the player's tile, instead of the load radius | — |
| `.limits(low, high)` | Only these tiles exist | none |
| `.load_radius(m)` | Tiles within it are loaded, and props | the tile size |
| `.prop_radius(m)` | Props' own load radius | the load radius |
| `.spawn_radius(m)` | Objects within it are spawned | 100 |
| `.hysteresis(m)` | The margin past every distance | 8 |
| `.preload(m)` | How early a version is read before its distance | 10 |
| `.budget_micros(us)` | Loading time a frame (one part always) | 4000 |
| `.spawns_per_frame(n)` | Objects spawned or props swapped a frame | 8 |
| `.tile_slots(n)` | Tiles in memory at once | what the rectangle or radius needs, and a row |
| `.tile_budget(video_kb, heap_kb)` | Each tile slot's video memory, and its heap budget | 64, 2048 |
| `.prop_budget(count, video_kb, heap_kb)` | Prop slots, each one's video memory and heap budget | 16, 16, 256 |
| `.lod_distances(&[m])`, `.prop_lods(name, &[m])` | Where `PROP_<name>_LOD1`, `_LOD2` ... take over, for all props or one | one version |
| `.lod_hide(m)` | Props not drawn beyond | as far as spawned |
| `.seam_margin(m)` | Ledges this close along a tile's edge are left out | 0.05 |

| Method | |
|---|---|
| `center_on(point)` | Where the player is; call it every frame |
| `collision(&scenes) -> &Collision` | Every loaded tile's collision, as one level |
| `collision_scene() -> Option<SceneId>` | The scene that holds it |
| `ledges() -> &Ledges` | Every loaded tile's grab points, without those along tile edges |
| `tile_at(point)`, `origin_of(tile)`, `name_of(tile)`, `size()` | Places, tiles and names |
| `loaded()`, `is_loaded(tile)`, `scene_of(tile)` | The tiles in memory and their scenes (`None`: the sea) |
| `piece(tile, object) -> Option<Entity>` | A top-level object's root while it is spawned |
| `prop_loaded(name, version) -> bool` | Whether that version of `PROP_<name>` is in memory (0: the finest) |
| `prop_shown(tile, object) -> Option<usize>` | Which version a `PropSpawn` object draws |
| `busy()`, `stats() -> TileStats`, `video_kb()`, `slot_count()` | Loading now; counters; the video memory taken for good; tile slots |

```rust
app.insert_resource(Tiles::new("Tile_{x:02}x{y:02}", 512.0).around(1).spawn_radius(100.0));

fn follow(mut tiles: ResMut<Tiles>, player: Single<&Transform, With<Player>>) {
    tiles.center_on(player.translation);
}
```

Object properties override the numbers for one object: `SpawnRadius`, and on a
`PropSpawn` object `LoadRadius`, `PropLodDistances` (text, `"30,70"`) and `LodHide`.

### `TileCoord`

A tile: `x` (its column, along the world's x axis) and `y` (its row, along z), from the
tile whose middle is the origin. `TileCoord::new(x, y)`. `Copy`.

### `TileLoaded`

Message: a tile is in. `tile`, and `scene` (`None` for the sea: no file).

### `TileUnloaded`

Message: a tile was given back. `tile`.

### `PieceSpawned`

Message: a top-level object of a tile was spawned. `tile`, `object` (its number among
the level's objects, the same each time), `root` (its entity).

### `PieceDespawned`

Message: that object was despawned (it went beyond its spawn radius, or its tile left).
Same fields.

### `TileStats`

What streaming did and holds, from `Tiles::stats()`.

| Field | |
|---|---|
| `tiles`, `most_tiles` | Tiles in memory now, and at most |
| `pieces`, `spawned`, `despawned` | Objects spawned now; spawns and despawns in all |
| `props`, `most_props` | Prop versions in memory now, and at most |
| `stand_ins`, `swaps` | Objects drawing another version than theirs (not in yet); version changes in all |
| `parts`, `micros`, `most_micros` | Parts loaded in all; loading time this frame and at most |
| `most_device_micros`, `most_part_micros` | The longest single part so far: one question to the disc, stick or network (a file opened, a piece read); one piece of the engine's own work |
| `tile_heap`, `prop_heap` | The most heap one tile, one prop version kept (bytes) |
| `tile_video_kb`, `prop_video_kb` | The most video memory one tile, one prop version used |
| `waits`, `over_budget`, `errors` | Versions that waited for a slot; slots over their heap budget; files that failed |

## Collision and movement

Rays, shapes that overlap, triggers, and a character that walks. The guide is
[Collision](collision.md); `examples/bumps` uses all of it.

### `Hit`

Where a ray or a segment first meets a level's [`Collision`](#collision).

Guide: [Collision: Rays](collision.md#rays).

| Field | |
|---|---|
| `distance` | Metres from the start of the line |
| `point` | Where it meets the surface |
| `normal` | The direction the surface faces there, length 1, on the side the line came from |

```rust
// Line of sight: nothing between the two points.
let sees = collision.segment(eye, target).is_none();
// A shot, 60 m at most.
if let Some(hit) = collision.ray(muzzle, aim, 60.0) { /* hit.point, hit.normal */ }
```

These rays see the level's triangles only; [hit queries](#hit-queries) see
[`Collider`](#collider)s too, and say whose they are.

### `SweepHit`

Where a moving ball or capsule first touches a level's [`Collision`](#collision), from
`sweep_ball` and `sweep_capsule`.

Guide: [Collision: Sweeps: things that move](collision/sweeps.md#sweeps-things-that-move).

| Field | |
|---|---|
| `time` | How far along the move, 0 at `from` and 1 at `to`. 0 also when the shape already overlapped a surface and was moving further into it |
| `distance` | Metres travelled before the touch |
| `centre` | Where the shape's middle is at the touch: as far as it can go |
| `point` | The point of the level that is touched |
| `normal` | From the surface towards the shape, length 1 |
| `triangle` | Which triangle (`Collision::triangle`) |

```rust
// Move a ball, stop where it touches, and slide along what it touched.
let to = at + velocity * seconds;
match collision.sweep_ball(at, to, 0.4) {
    None => at = to,
    Some(hit) => {
        at += (to - at).normalize_or_zero() * (hit.distance - 0.002).max(0.0);
        let rest = (to - at) * (1.0 - hit.time);
        // ... sweep `rest - hit.normal * rest.dot(hit.normal)` again: the slide
    }
}
```

Stop a hair short of the touch (`hit.distance - 0.002`), as above, so the next sweep
starts outside the surface. `examples/sweeps` bounces a ball and walks a capsule this
way.

### `Nearest`

The nearest point of a level to a point, from `Collision::closest_point`.

Guide: [Shots, swings and aiming: Aim assist](aim/assist.md#aim-assist).

| Field | |
|---|---|
| `point` | The point on a surface |
| `distance` | Metres from the point asked about |
| `normal` | From the surface towards the point asked about, length 1 |
| `triangle` | Which triangle |

### `CollisionStats`

How much work collision questions have been: running totals since the game began, for
every `Collision` together. Every question counts (`ground`, `push_out`, rays, sweeps,
`closest_point`, the overlaps), also those a [`Character`](#character) or a follow
camera asks.

Guide: [Shots, swings and aiming: Aim assist](aim/assist.md#aim-assist).

| Field | |
|---|---|
| `queries` | Questions asked |
| `cells` | Lookup cells looked into |
| `triangles` | Triangles found in those cells |

| Method | |
|---|---|
| `CollisionStats::total()` | The totals so far |
| `since(earlier)` | What was counted between `earlier` and these totals |

```rust
fn cost(mut last: Local<CollisionStats>) {
    let now = CollisionStats::total();
    let frame = now.since(*last); // this frame's questions
    *last = now;
}
```

With the `frame-log` feature the frame log prints them as `collision_queries`,
`collision_cells` and `collision_triangles`. A game that asks no questions pays nothing.

### `Ledges`

A level's grab points: the edges a character can take hold of, where a floor that can
be stood on meets a wall below it, with the ground at least 0.5 m down in front of the
wall and 1.8 m of room above the floor. Kept in squares of 4 m seen from above, so a
question looks only at the squares near the point it asks about. The guide is
[Grab points and vaulting](climbing.md#grab-points-and-vaulting).

| Method | |
|---|---|
| `Ledges::load(name)` | The ones the asset converter wrote into the level's `COL_` file, `collision/COL_<name>.scn` (empty if none). Reads the file again and allocates: once, when the level starts |
| `Ledges::of_level(&scenes, level)`, `scenes.ledges(level)` | The same from a level already loaded, if `scenes.keep_ledges()` was called before it was: its `COL_` file is read once, with the level |
| `Ledges::from_file(&bytes)` | The same from a `COL_` file's contents already in memory (`include_bytes!`) |
| `Ledges::find(&collision, &LedgeRules::default())` | Finds them in a level made in code, by the converter's rule. Slow on a large level; once |
| `Ledges::from_ledges(list, cell)` | Ledges of your own ([`Ledge`](#ledge)), put in squares of `cell` metres |
| `near(point, reach)` | Each ledge with a point within `reach` metres of `point`, as a [`LedgePoint`](#ledgepoint). Allocates nothing |
| `nearest(point, reach)` | The nearest of those |
| `len()`, `is_empty()`, `get(n)`, `iter()`, `cell_size()` | How many pieces; one by its number; all of them; the side of a square |
| `translate(by)`, `drop_along_square(low, high, margin) -> usize` | Moves every ledge; leaves out those lying along the edge of a square seen from above (what a tile's border makes), saying how many |

```rust
#[derive(Resource)]
struct Grabs(Ledges);

// When the level has loaded:
commands.insert_resource(Grabs(Ledges::load("Island")));

// While climbing: the ledges within an arm's reach of the hands.
for near in grabs.0.near(hands, 0.6) { /* near.point, near.normal, near.along */ }
```

A long ledge is cut where it crosses from one square into the next, so one edge in
Blender can be several pieces. Nothing here runs unless the game calls it.

### `Ledge`

One straight piece of grab edge.

Guide: [Ledges, grabbing and climbing: Grab points and vaulting](climbing.md#grab-points-and-vaulting).

| Field / method | |
|---|---|
| `start`, `end` | Its two ends (`Vec3A`); with the outside on the right, seen from above |
| `out` | Out of the wall, away from the floor on top: level, length 1 |
| `closest(point) -> (Vec3A, f32)` | Its point nearest `point`, and how far along (0 to 1) |
| `length()`, `along()` | Metres from end to end; the direction from start to end |

### `LedgePoint`

A point on a ledge near a point asked about, from `Ledges::near`.

Guide: [Collision](collision.md).

| Field | |
|---|---|
| `point` | The ledge's point nearest the point asked about |
| `normal` | Out of the wall (level, length 1): a character hanging there has its back this way |
| `along` | Along the ledge (length 1): the way to shuffle while hanging |
| `height` | The height of the floor on top there (`point.y`) |
| `distance` | Metres from the point asked about |
| `ledge` | Which piece (`Ledges::get`) |

### `LedgeRules`

What [`Ledges::find`](#ledges) counts as a ledge. The defaults are the converter's,
whose `--ledge-...` options change them for a file (see
[Grab points and vaulting](climbing.md#grab-points-and-vaulting)).

| Field | Default | |
|---|---|---|
| `top` | 0.8 | The least upward part of a floor's direction (within about 37° of level) |
| `wall` | 0.35 | The most upward part of a wall's direction (within about 20° of upright) |
| `min_length` | 0.3 | Metres: a shorter piece is no ledge |
| `min_drop` | 0.5 | Metres from the edge down to the ground in front: less is a step |
| `headroom` | 1.8 | Metres of room above the floor, 0.3 m in from the edge |
| `cell` | 4.0 | Side of a lookup square, in metres |

### `vault_check`

`vault_check(&collision, &ledges, feet, facing, &climber) -> Option<LedgeMove>`: can a
character standing with its feet at `feet`, facing `facing`, vault over or grab a ledge
in front of it? It takes the nearest ledge the character faces (within 60°), within its
radius plus `reach` of its feet along the ground, from `vault_low` to `grab_high` above
them. Up to `vault_high` the answer is a [`Vault`](#vault), if there is room to land on
top or beyond a wall no thicker than `over`; higher, a [`Grab`](#grab), if there is room
to hang. A pure function: ask it when the jump button is pressed.

Guide: [Ledges, grabbing and climbing: Grab points and vaulting](climbing.md#grab-points-and-vaulting).

```rust
if pad.just_pressed(GamepadButton::South) {
    match vault_check(collision, &ledges.0, feet, facing, &Climber::default()) {
        Some(LedgeMove::Vault(vault)) => { /* a short arc from feet to vault.over_to */ }
        Some(LedgeMove::Grab(grab)) => { /* hang: feet at grab.hang, hands at grab.hands */ }
        None => { /* an ordinary jump */ }
    }
}
```

### `LedgeMove`

What `vault_check` found: `LedgeMove::Vault(Vault)` or `LedgeMove::Grab(Grab)`.

Guide: [Collision](collision.md).

### `Vault`

| Field | |
|---|---|
| `over_to` | Where the feet land: on top of the block, or on the far side of a fence |
| `top` | The point of the ledge vaulted over (for a hand) |
| `height` | How high the ledge is above the feet |
| `normal` | Out of the wall, towards where the character stood |
| `onto` | True when the feet land on top; false when beyond |

Guide: [Collision](collision.md).

### `Grab`

| Field | |
|---|---|
| `hands` | Where the hands hold: the ledge's point |
| `hang` | Where the feet are while hanging: `hands_up` below the hands (no lower than the feet were), a radius out from the wall |
| `height` | How high the ledge is above the feet that asked |
| `normal`, `along` | Out of the wall; along the ledge |
| `up_to` | Where the feet stand after climbing up, if there is room on top (or beyond a thin wall) |

Guide: [Ledges, grabbing and climbing: Grab points and vaulting](climbing.md#grab-points-and-vaulting).

### `Climber`

A character's size and reach, for `vault_check`.

Guide: [Ledges, grabbing and climbing: Grab points and vaulting](climbing.md#grab-points-and-vaulting).

| Field | Default | |
|---|---|---|
| `radius`, `height` | 0.35, 1.8 | Its capsule: radius, and feet to head |
| `reach` | 0.5 | How far in front of its body the hands reach |
| `vault_low`, `vault_high` | 0.5, 1.3 | Ledges this high above the feet are vaulted (waist to chest) |
| `grab_high` | 2.3 | Higher ones, up to this, are grabbed |
| `hands_up` | 2.0 | Feet to hands with the arms up, hanging |
| `over` | 1.0 | The thickest wall vaulted over, in metres |

### `Climb`

A character hanging from a ledge: what it holds, where its body is, what it is doing.
Plain data the game keeps (it is also a `Component`) and moves once a frame; no system
runs. The guide is [Climbing](climbing/climb.md#climbing);
`examples/climb` shows it. Passed on a console, in `climb` (27 December 2026).

| Member | |
|---|---|
| `Climb::start(&grab, &collision, &ledges, feet, &rules) -> Option<Climb>` | Takes hold of a [`Grab`](#grab)'s ledge, the body starting from `feet`. `None` if the point is on no ledge or there is no room to hang |
| `update(&collision, &ledges, input, &rules, seconds) -> ClimbState` | One frame: the controls, the hold, the body on its spring |
| `state() -> ClimbState` | What it is doing |
| `feet() -> Vec3` | Where the feet are: put the character's `Transform` there |
| `velocity() -> Vec3` | The body's speed, metres a second (for a fall after letting go) |
| `hands() -> [Vec3; 2]` | Left and right hand, each on the ledge: the targets for [`HandIk`](#handik) |
| `held() -> Vec3` | The point of the ledge held, between the hands |
| `hang() -> Vec3` | Where the body's spring pulls the feet |
| `normal()`, `facing()`, `right() -> Vec3` | Out of the wall; into it (the way to face); along the ledge to the right |
| `ledge() -> usize` | The ledge piece held ([`Ledges::get`](#ledges)) |
| `up_to() -> Option<Vec3>` | Where the feet would stand after pulling up from here |

### `ClimbInput`

The controls for one frame of a [`Climb`](#climb).

Guide: [Collision](collision.md).

| Field | |
|---|---|
| `side: f32` | −1 to 1 along the ledge; + is the character's right |
| `up: f32` | −1 to 1; with `jump`, more than 0.5 reaches for a ledge above |
| `jump: bool` | ✕ pressed: pull up (or, with `up`, reach) |
| `let_go: bool` | □ pressed: let go |

### `ClimbRules`

How a character climbs.

Guide: [Collision](collision.md).

| Field | Default | |
|---|---|---|
| `body` | `Climber::default()` | Size and reach; `hands_up` is how far below the hands the feet hang |
| `shuffle_speed` | 0.9 | Metres a second along a ledge |
| `reach_up` | 1.1 | The highest a ledge above may be over the hands (and at least 0.25 m) |
| `reach_side` | 0.6 | How far to the side it may be |
| `reach_in` | 0.6 | How far set back into the wall it may be |
| `join` | 0.3 | Ledge pieces whose ends are closer, facing the same way, are one ledge |
| `grip` | 0.2 | Half the width between the hands |
| `hang`, `hands`, `pull` | settling in 0.45, 0.15, 0.35 s | The springs: body hanging, hands to a new hold, body over the top |

### `ClimbState`

What a [`Climb`](#climb) is doing: `Hanging`, `Shuffling` (moving along the ledge this
frame), `ReachingUp` (on its way to a ledge above), `PullingUp`, and when it is over,
`ClimbedUp` (standing on top) or `Dropped` (let go).

Guide: [Collision](collision.md).

### `Spring`

A critically damped spring: moves a value towards a target as fast as it can without
ever passing it (from rest), with the exact solution, so the same for any length of
frame. For `f32`, `Vec2`, `Vec3`, `Vec3A`, `Vec4` (anything that adds and multiplies by
a number), and rotations. The value and its velocity are the game's, in its own
component. Used by [`Climb`](#climb) for the body hanging from the hands; also for a
camera that eases after its target, the height of the hips, soft movement in menus.

Guide: [Ledges, grabbing and climbing](climbing/climb.md#climbing).

| Member | |
|---|---|
| `Spring::new(omega)` | Stiffness per second |
| `Spring::half_life(seconds)` | Half way (from rest) in `seconds` |
| `Spring::settling(seconds)` | 99 % of the way (from rest) in `seconds` |
| `step(&mut value, &mut velocity, target, seconds)` | One step |
| `at(seconds) -> SpringStep` | Worked out for a fixed step: the `exp` once |
| `rotate(&mut rotation, &mut velocity: Vec4, target, seconds)` | A `Quat`: its four numbers sprung and made length 1 again (the straight path between the two, like `Quat::lerp`) |

```rust
const FOLLOW: Spring = Spring::settling(0.3);
FOLLOW.step(&mut camera.look_at, &mut camera.look_velocity, hero_head, seconds);
```

### `SpringStep`

A [`Spring`](#spring) worked out for one length of step (`Spring::at`):
`step(&mut value, &mut velocity, target)`.

Guide: [Collision](collision.md).

### `Ragdoll`

Component: a body of points held together by sticks, moved a fixed step at a time
(Verlet's method) and stopped by a level: a character gone limp, a rope, a chain. What
the body is comes from a [`RagdollBody`](#ragdollbody); on a character the points turn
the bones its table names, after the animations and before [`FootIk`](#footik) and
[`HandIk`](#handik). A job: a game without one has none of its code. The guide is
[Ragdolls, ropes and chains](collision/ragdolls.md#points-and-sticks-ragdoll);
`examples/ragdoll` shows it. Passed on a console, in `ragdoll` (27 December 2026).

| Member | |
|---|---|
| `Ragdoll::new(&body)` | Not limp; the points at rest. Panics if the body is over the limits or names a point it has not |
| `Ragdoll::limp(&body, speed)` | Goes limp the next frame, from the bones' pose then, every point moving at `speed` |
| `Ragdoll::at_rest(&body, place)` | Limp from now, the points at rest put at `place` (a rope, a dummy) |
| `in_level(level)` | Stopped by that loaded level's collision ([`Scenes::add_collision`](#scenes) for one made in code) |
| `go_limp(speed)`, `stop()`, `is_limp()` | Limp from the next frame; back to the animations; whether limp |
| `points() -> &[Vec3A]`, `point(i) -> Vec3` | Where the points are, in the world |
| `point_mut(i) -> &mut Vec3A` | Moves a point, keeping the move as speed (a push) |
| `set_point(i, at)`, `move_by(offset)` | Puts a point (or the whole body) somewhere, at rest there |
| `pin(i, on)`, `is_pinned(i)` | Holds a point where it is (the top of a rope) |
| `nearest_to_line(from, direction, reach) -> Option<(usize, f32)>` | The point nearest a line (within `grab_radius`), and how far along it |
| `drag(i, to)`, `let_go()`, `dragged()` | Pulls a point towards `to` each step |
| `pull_to(&pose, place)`, `stop_pulling()`, `pulling()` | Pulls every point into a pose (own space, put at `place`): for getting up |
| `settled() -> bool`, `still()`, `age()` | Asleep (still for `sleep_after`); seconds still; seconds limp |
| `speed()`, `stretch()`, `touching(i)` | Fastest point last step (m/s); worst rigid stick error (m); whether a point touched the level |
| `bones_found() -> Option<bool>` | Every named bone found; `None` until the scene is there |
| `step(Option<&Collision>)`, `advance(seconds, Option<&Collision>)`, `take_pose(&bones, place, speed)` | For a game that drives a body itself |
| `Ragdoll::MAX_POINTS`, `MAX_STICKS`, `MAX_HINGES`, `MAX_TRUNK`, `MAX_BONES` | 48, 96, 8, 16, 24 |

| Field | Default | |
|---|---|---|
| `gravity` | (0, −20, 0) | m/s² |
| `air_keep` | 0.995 | Of a point's speed, kept a step |
| `touch_keep` | 0.7 | Kept the step after touching the level |
| `slide_keep` | 0.55 | Kept along a surface it hits |
| `grip` | 0.004 | A touching point that would move less than this along the surface (m a step) stays |
| `rounds` | 6 | Over the sticks, hinges and trunk a step |
| `step_time` | 0.02 | Seconds a step |
| `max_steps` | 2 | Steps a frame at most |
| `drag_pull` | 0.35 | Share of the way to the drag a step |
| `pull_share` | 0.25 | Share of the way into a pose a step |
| `still_speed` | 0.1 | Slower than this (m/s, smoothed) is still |
| `sleep_after` | 1 | Seconds still before it sleeps |
| `settle_keep` | 0.8 | Kept on top while nearly still |
| `grab_radius` | 0.5 | Metres from the line for `nearest_to_line` |
| `level` | `None` | The level whose collision stops it |

### `RagdollBody`

What a [`Ragdoll`](#ragdoll) is made of; copied into the component, so it may be
constants or made in code. Start from `RagdollBody::NONE`.

| Field | |
|---|---|
| `points: &[Vec3]`, `radii: &[f32]` | Each point at rest (the body's own space) and how big it is |
| `sticks: &[(usize, usize)]` | Pairs held at their rest distance |
| `rigid: usize`, `least: &[f32]` | The first `rigid` sticks are exact; each later one keeps at least its share in `least` of its length |
| `trunk: &[usize]` | Points held in their rest shape (needs `frame`) |
| `frame: Option<RagdollFrame>` | The body's up and across |
| `hinges: &[RagdollHinge]` | Joints that bend one way |
| `bones: &[RagdollBone]` | The bones the points turn |

### `RagdollBone`

A bone a [`Ragdoll`](#ragdoll) turns: `RagdollBone::new(name, from, to, length)`, its y
axis from point `from` to point `to`, its far end `length` along it.
`.child_of(slot)` names its parent in the table (earlier in it; a bone without one is
also moved to `from`); `.side(a, b)` makes its x axis the line from `a` to `b`
(otherwise it keeps its turn about itself).

### `RagdollFrame`

Up and across in a body, from its points: `RagdollFrame::new((from, to), (from, to))`,
`.and_across((from, to))` to add a second line across (shoulders to hips).

### `RagdollHinge`

Three points that bend one way: `RagdollHinge::new(root, middle, end, bend)`, `bend` in
the body's rest space (forwards for a knee). `margin` (0.03 m) is how far the middle
stays on its side; `.in_frame(frame)` carries `bend` by points of its own rather than
the body's frame.

### Ropes

A rope, chain or cable: a [`Rope`](#rope) on an entity says what it is, the engine keeps
its points in a [`RopePoints`](#ropepoints) beside it, and an [`Instances`](#instances)
on the same entity draws it. Guide: [Ropes, chains and cables](rope.md). The job is
enlisted by the first `Rope`: a game without one has none of its code (with one, 34 to
37 KiB on the console). `examples/rope`
checks it. Passed on a console, in `rope` (27 December 2026).

#### `Rope`

Component: a line of points with `segments` equal segments between them, moved once a
frame after everything else that moves things (so a rope pinned to an entity is where
that entity is this frame). Adds a `RopePoints`. Every field may be changed at any
time; changing `segments` lays the rope out afresh. From Blender with the property
`Rope` once the game has registered it (`app.property::<Rope>("Rope")`): the value is
the length in metres, and `RopeSegments`, `RopeCollide` and `RopeRadius` beside it set
those fields; such a rope hangs from its object.

| Field | Default | |
|---|---|---|
| `length: f32` | 3.0 | Its whole length, metres. Changed a little each frame, it reels in or pays out |
| `segments: u8` | 12 | How many segments, 1 to `Rope::MAX_SEGMENTS` (31): more bend more smoothly and cost more |
| `iterations: u8` | 8 | Times a frame the segments are pulled to their length: more hold the length better and cost more |
| `stiffness: f32` | 1.0 | Share of a segment's error put right each time; less is elastic |
| `gravity: Vec3` | (0, −9.8, 0) | Pull on every point, metres a second squared |
| `damping: f32` | 1.0 | Share of a point's speed lost each second; 0 swings for ever |
| `start: RopePin` | `Here` | What holds the first point ([`RopePin`](#ropepin)) |
| `end: RopePin` | `Free` | What holds the last point |
| `lay: Vec3` | down | The direction it is first laid out in from its held end (or its entity); between two pins it is laid straight |
| `collide: RopeCollide` | `RopeCollide::OFF` | Whether the level stops its points: `RopeCollide::LEVEL` for yes ([`RopeCollide`](#ropecollide)) |
| `radius: f32` | 0.04 | How thick it is against the level, metres from its middle |
| `friction: f32` | 0.5 | Share of a point's speed along a surface it touches lost each frame |

| Member | |
|---|---|
| `Rope::hanging(length)` | Hangs from its own entity; `Rope::default()` is `hanging(3.0)` |
| `Rope::between(start, end, length)` | Held at both ends: a cable, a bridge's rope |
| `Rope::loose(length, lay)` | Held by nothing, laid out along `lay` from its entity |
| `.with_segments(n)`, `.colliding()` | The same with other segments, or stopped by the level |
| `segment_count() -> usize`, `segment_length() -> f32` | Segments as really used (1 to 31), and the length each is held at |
| `Rope::MAX_SEGMENTS` | 31: the most segments, and so 32 points |

```rust
let link = meshes.add(Mesh::cuboid(Vec3::new(0.06, 1.0, 0.06)));
commands.spawn((
    Rope::hanging(3.0),
    Instances::new(Mesh3d::new(link, Color(200, 170, 110)), 12),
    Transform::from_xyz(0.0, 4.0, 0.0),
));
```

With an [`Instances`](#instances) on the same entity, the engine lays one copy of its
mesh along each segment (as many as it has room for): make the mesh one unit tall
along y. The level's collision is asked about the rope's points, not the segments
between them: keep segments shorter than what the rope lies over.

#### `RopeCollide`

Whether the level stops the points of a [`Rope`](#rope): the type of its `collide`
field.

| Value | |
|---|---|
| `RopeCollide::OFF` | Nothing stops them (the default) |
| `RopeCollide::LEVEL` | The level does. It is found as [`collision_for`](#collision_for) finds it, or named by a [`WalkOn`](#walkon) on the rope's entity |
| `is_on() -> bool` | Whether it is `LEVEL` |

```rust
let rope = Rope::hanging(3.0).colliding();                       // sets LEVEL
let rope = Rope { collide: RopeCollide::LEVEL, ..Rope::default() };
rope.collide = RopeCollide::OFF;                                  // at any time
```

It is a value and not `true` or `false` for the program's size: everything that asks
the level about a rope (23 KiB on the console in a game that asks its level nothing
else, 12 in one with a character controller) is reached only through `RopeCollide::LEVEL`, so a game whose ropes only
hang has none of it. Guide: [Ropes: what it costs](rope.md#what-it-costs).

#### `RopePin`

What holds an end of a [`Rope`](#rope).

| Variant | |
|---|---|
| `Free` | Nothing: the end hangs or falls |
| `Here` | The rope's own entity: its origin, wherever it and its parents are this frame |
| `Point(Vec3)` | A point of the world |
| `Entity(entity, offset)` | The point `offset` in another entity's own space; an entity that is gone holds nothing |

```rust
rope.start = RopePin::Free;                          // let go
rope.end = RopePin::Entity(hand, Vec3::ZERO);        // tie the other end to a hand
```

#### `RopePoints`

Component, written by the engine on every entity with a [`Rope`](#rope): where its
points are, in the world. Empty until the rope's first frame. It is marked changed
only in frames in which the rope moved.

| Member | |
|---|---|
| `points() -> &[Vec3A]`, `len()`, `is_empty()` | Every point from start to end: one more than the segments |
| `point(index) -> Vec3`, `start()`, `end()` | One point; past the end, the last one |
| `segment(index) -> Transform` | Where a mesh one unit tall along y goes to lie from point `index` to the next, in the world |
| `length() -> f32` | How long the rope is now, point to point |
| `stretch() -> f32` | How much too long the longest segment was after the last step, as a share of its length |
| `speed() -> f32` | The fastest point of the last step, metres a second |
| `resting() -> bool` | Asleep: no point has moved more than 12 mm for a second and a half. It costs nothing until a pin moves, a field of the `Rope` changes or one of the calls below is made |
| `touching(index) -> bool`, `touches() -> u32` | Whether a point touched the level in the last step; how many did |
| `nearest(to: Vec3) -> Option<(usize, f32)>` | The point nearest to a place, and how far |
| `push(index, velocity)`, `push_all(velocity)` | Adds speed (metres a second) to a point, or to all: wind, a kick |
| `set_point(index, at)` | Puts a point somewhere with no speed; every frame, holds it there |
| `wake()` | Wakes a rope that rests |
| `reset()` | Forgets the points: the next frame lays the rope out afresh from its pins |
| `step(&rope, pins, origin, seconds, collision) -> bool` | One step by hand, for a test or a rope the game drives itself; the engine calls it once a frame |
| `RopePoints::NONE` | No points yet |

```rust
fn lantern(ropes: Query<&RopePoints, With<LanternRope>>, mut lanterns: Query<&mut Transform, With<Lantern>>) {
    if let (Ok(points), Ok(mut at)) = (ropes.single(), lanterns.single_mut()) {
        at.translation = points.end();   // read in `Update`: where the last frame left it
    }
}
```

### `Collider`

Component: a ball or a box on an entity with a `Transform`, for asking what touches
what. Colliders stop nothing: they are listed in [`Overlaps`](#overlaps) when they
overlap.

Guide: [Collision: Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers).

| Field | Default | |
|---|---|---|
| `shape` | | A [`Shape`](#shape) |
| `offset` | zero | The shape's middle, from the entity's own place, in the entity's own space |
| `layers` | 1 | What this is: one bit per kind of thing, the game decides which |
| `mask` | 1 | What this notices: the layers whose colliders it makes pairs with |
| `trigger` | false | A volume to be in, not a thing: two triggers never make a pair, and in a message about a pair with one trigger the trigger is `a` |

| Method | |
|---|---|
| `Collider::sphere(radius)`, `Collider::cuboid(half)` | A ball; a box reaching `half` (a `Vec3`) each way from its middle |
| `with_offset(offset)`, `with_layers(layers, mask)`, `as_trigger()` | The same collider with that changed |
| `touches(&at, &other, &other_at) -> bool` | Whether two colliders at two `GlobalTransform`s overlap right now, whatever their layers |

Two colliders are a pair when either one's `mask` has a bit of the other's `layers`.
The shape grows with the entity's scale (a ball with the largest of the three). A box
stays in line with the world's axes: on a turned entity it is the box around the turned
one.

```rust
const PLAYER: u16 = 1;
const COIN: u16 = 2;
commands.spawn((
    Collider::sphere(0.35).with_offset(Vec3::Y * 0.65).with_layers(PLAYER, COIN),
    Transform::from_xyz(0.0, 0.0, 6.0),
));
commands.spawn((Collider::sphere(0.4).with_layers(COIN, 0), Transform::from_xyz(0.0, 0.7, 4.0)));
```

An object with a `Trigger` custom property in Blender arrives with a `Collider` whose
`trigger` is set: a box as large as the object (an empty: one metre each way from its
middle; a mesh: the box around the mesh, which is not drawn), times the object's scale.
`Trigger` = `sphere` makes a ball; `Layers` and `Mask` properties set the layers. One
with `Collider` = a radius gets a solid ball, with `ColliderHalf` beside it a box, once the
game has said `app.property::<Collider>("Collider")`.

### `Shape`

The shape of a [`Collider`](#collider), before the entity's scale:
`Shape::Sphere { radius }` or `Shape::Cuboid { half }` (half the box's size along x, y
and z).

Guide: [Collision](collision.md).

### `Overlaps`

Resource: every pair of [`Collider`](#collider)s that overlapped at the end of the last
frame (after `Update`, once transforms have been passed down).

Guide: [Collision: Rays](collision.md#rays).

| Method | |
|---|---|
| `touching(entity) -> impl Iterator<Item = Entity>` | Everything that overlaps that entity's collider |
| `touch(a, b) -> bool` | Whether these two overlap |
| `pairs() -> &[(Entity, Entity)]` | All the pairs, each once; a trigger comes first in its pair |
| `capacity()`, `set_capacity(pairs)` | How many pairs the list holds: 256 unless changed (at startup) |
| `dropped() -> usize` | How many overlapping pairs did not fit last frame |
| `ray_colliders`, `sweep_ball_colliders`, `first_hit`, `first_ball_hit`, `hits_in_ball`, `hits_in_capsule` | [Hit queries](#hit-queries): what a ray, a moving ball, a ball or a capsule meets among the colliders |

```rust
fn pick_up(mut commands: Commands, overlaps: Res<Overlaps>,
           players: Query<Entity, With<Player>>, coins: Query<(), With<Coin>>) {
    let Ok(player) = players.single() else { return };
    for other in overlaps.touching(player) {
        if coins.contains(other) {
            commands.entity(other).despawn();
        }
    }
}
```

The list never grows during play. When more pairs overlap than fit, the rest are left
out for that frame (which ones is not defined, and a pair left out and back again looks
as if it ended and started): use layers so that fewer things make pairs.

### Hit queries

What a shot, a moving ball, a punch or a blade meets among the [`Collider`](#collider)s,
and whose they are. Methods on the [`Overlaps`](#overlaps) resource, which knows where
every collider was at the end of the last frame (an entity despawned since is still
named: ask with `Query::get`). A game that never asks has none of their code. The guide
is [Shots, swings and aiming: hit queries](aim.md#hit-queries-shots-and-swings);
`examples/targets` uses all of them.

| Method | |
|---|---|
| `ray_colliders(from, direction, reach, filter) -> Option<ColliderHit>` | The first collider along a ray (the level is not looked at). From inside a shape: distance 0 |
| `sweep_ball_colliders(from, to, radius, filter) -> Option<ColliderHit>` | The first collider a ball moving from `from` to `to` touches; its middle then is `distance` metres along |
| `first_hit(level: Option<&Collision>, from, direction, reach, filter) -> Option<FirstHit>` | The first thing along a ray: the level or a collider |
| `first_ball_hit(level, from, to, radius, filter) -> Option<FirstHit>` | The same for a moving ball |
| `hits_in_ball(centre, radius, filter, &mut Vec<Entity>)` | Every collider overlapping a ball; the list is emptied first |
| `hits_in_capsule(a, b, radius, filter, &mut Vec<Entity>)` | Every collider overlapping the capsule from `a` to `b` (any direction) |
| `View::aimed_at(&overlaps, level, reach, filter) -> Option<FirstHit>` | What is under the middle of the screen (see [`View`](#view)) |
| `Assist::help(eye, yaw, pitch, targets, level, seconds) -> AssistHelp` | Aim assist (see [`Assist`](#assist)) |
| `Assist::help_scored(eye, yaw, pitch, targets, level, seconds) -> AssistHelp` | Aim assist with a bonus per target (see [`Assist`](#assist)) |

```rust
let filter = HitFilter::mask(ENEMY).skipping(player);
if let Some(FirstHit::Collider(hit)) = view.aimed_at(&overlaps, Some(&level), 60.0, filter) {
    if let Ok(mut health) = enemies.get_mut(hit.entity) { health.0 -= 10; }
}
```

#### `Assist`

Aim assist settings, with `Assist::help`: a target near the middle of the screen draws
the aim onto itself and the stick turns more slowly over it. Not a lock. Guide:
[Shots, swings and aiming: Aim assist](aim/assist.md#aim-assist). A game that never calls it has none of
its code. `examples/aim` shows it alone. Passed on a console, in `aim` (27 December 2026).

| Field | Default | |
|---|---|---|
| `cone` | 0.12 | Radians between the view and the line to a target, at most, for it to pull |
| `pull` | 6.0 | Each frame the aim closes this many times the frame's length of the angle left (at most all of it: never past) |
| `slow` | 0.6 | The stick's speed over a target, as a share of its usual speed |
| `reach` | 50.0 | Metres: a target further away does not pull |
| `prefer: AssistPrefer` | `Centre` | With several in the cone, which pulls; see [`AssistPrefer`](#assistprefer) |

| Method | |
|---|---|
| `help(eye, yaw, pitch, targets: impl IntoIterator<Item = Vec3>, level: Option<&Collision>, seconds) -> AssistHelp` | One frame, for a view from `eye` told to look the way `yaw` (0 along −z, more turns left) and `pitch` (above level) say. Give the commanded angles, not the eased view's. With `level`, a target behind a wall does not pull. Keeps nothing, allocates nothing |
| `help_scored(eye, yaw, pitch, targets: impl IntoIterator<Item = (Vec3, f32)>, level, seconds) -> AssistHelp` | `help` with a bonus added to each target's score. A target's own score is its closeness, 0 at the edge of the cone to 1 dead centre (`Nearest`: 0 at `reach` to 1 at the eye); the highest total helps. With every bonus 0 it chooses as `help` does. [`AimAssist`](#aimassist) gives priorities and stickiness this way |
| `FollowCamera::assist(...)` | The same for a [`FollowCamera`](#followcamera) |

```rust
let help = Assist::default().help(eye, yaw, pitch, aim_points, Some(&level), dt);
yaw += help.turn.x;
pitch += help.turn.y;
stick *= help.slow;
```

#### `AssistPrefer`

Which target an [`Assist`](#assist) takes when several are in its cone: `Centre` (the
default), the one nearest the middle of the screen; `Nearest`, the one nearest in metres.

Guide: [Shots, swings and aiming: Aim assist](aim/assist.md#aim-assist).

#### `AssistHelp`

What an [`Assist`](#assist) does this frame.

Guide: [Shots, swings and aiming: Hit queries: shots, aiming and swings](aim.md#hit-queries-shots-and-swings).

| Field | |
|---|---|
| `turn: Vec2` | Add `x` to the yaw and `y` to the pitch |
| `slow` | Multiply the stick's turn by it; 1 with no target |
| `target: Option<usize>` | The index, in the order given, of the target that pulls |

`AssistHelp::NONE`: no target, no turn, the stick at its usual speed.

### Aim assist by property

Aim assist with no list of targets: [`AimTarget`](#aimtarget) on what may be aimed at,
[`AimAssist`](#aimassist) on the camera, and the help read off its
[`AimHelp`](#aimhelp). Guide: [Shots, swings and aiming: Aim assist by property](aim/targets-by-property.md#aim-assist-by-property). The job is enlisted by the first
`AimAssist`: a game without one has none of its code. `examples/aim-targets` checks it.
Passed on a console, in `aim-targets` (27 December 2026).

#### `AimTarget`

Component: something that may be aimed at. Every `AimAssist` entity is helped onto the
entities that carry it and a `GlobalTransform`; remove it and the entity pulls no more.
From Blender with the property `AimTarget` once the game has registered it
(`app.property::<AimTarget>("AimTarget")`): a number is the priority (a ticked
box is 1, text is 0); 0, an unticked box or `off` makes no target. `AimHeight` beside it lifts the aim point.

| Field | Default | |
|---|---|---|
| `priority: f32` | 0 | Added to its score, times [`AimAssist::priority`](#aimassist) |
| `offset: Vec3` | zero | Where on it to aim, from its origin in its own space |

#### `AimAssist`

Component: aim assist for this entity (a camera, or anything that aims). Every frame,
after `Update` once every place is known, its [`AimHelp`](#aimhelp) is worked out from
every [`AimTarget`](#aimtarget); the game reads it in the next `Update`. Adds an
`AimHelp`; removing `AimAssist` sets that back to `AimHelp::NONE`.

| Field | Default | |
|---|---|---|
| `assist: Assist` | `Assist::default()` | Cone, pull, slow-down, reach, preference ([`Assist`](#assist)) |
| `from: AimFrom` | `AimFrom::Transform` | Where it looks from ([`AimFrom`](#aimfrom)) |
| `priority: f32` | 1.0 | What one step of a target's priority adds to its score (closeness counts 0 to 1, so at 1 a higher priority always wins in the cone) |
| `stick: f32` | 0.25 | What the target that helped last frame adds: a lead the others must beat, so the help does not flip between two equal targets. 0: off |
| `level: Option<SceneId>` | `None` | A level whose walls hide targets |

```rust
commands.spawn((Camera3d::default(), Transform::default(), AimAssist::default()));
fn look(mut cameras: Query<(&AimHelp, &mut Look)>) {
    for (help, mut look) in &mut cameras { look.yaw += help.turn.x; look.pitch += help.turn.y; }
}
```

#### `AimFrom`

Where an [`AimAssist`](#aimassist) looks from. `Transform` (the default): the entity's
`GlobalTransform`, its place and the way its −z axis points. `Angles { eye, yaw, pitch }`:
angles the game writes each frame, the ones the camera is told to have (for a camera that
eases towards them).

#### `AimHelp`

Component, added with [`AimAssist`](#aimassist): this frame's help.

| Field | |
|---|---|
| `turn: Vec2` | Add `x` to the yaw and `y` to the pitch |
| `slow: f32` | Multiply the stick's turn by it; 1 with no target |
| `target: Option<Entity>` | The entity that helps |

`AimHelp::NONE` (the default): no target, no turn, the stick at its usual speed.

#### `HitFilter`

Which colliders a hit query sees. `HitFilter::ALL` (the default): every layer, no
triggers.

Guide: [Shots, swings and aiming: Hit queries: shots, aiming and swings](aim.md#hit-queries-shots-and-swings).

| | |
|---|---|
| `mask` | The layers seen: a collider is seen when its `layers` share a bit with this |
| `skip` | An entity never hit (the shooter) |
| `triggers` | Whether triggers are hit too; off: a shot passes through them |
| `HitFilter::mask(bits)`, `.skipping(entity)`, `.with_triggers()` | Building one |

#### `ColliderHit`

Where a ray or a moving ball first meets a collider.

Guide: [Shots, swings and aiming: Hit queries: shots, aiming and swings](aim.md#hit-queries-shots-and-swings).

| Field | |
|---|---|
| `entity` | Whose collider |
| `distance` | Metres from the start (travelled, for a ball); 0 when it starts inside or overlapping |
| `point` | The point of the collider's surface met |
| `normal` | The direction the surface faces there, length 1, towards where the line or ball came from |

#### `FirstHit`

`FirstHit::Level(Hit)` or `FirstHit::Collider(ColliderHit)`: the first thing met. The
methods `distance()`, `point()`, `normal()` and `entity()` (`None` for the level) work
for both.

Guide: [Shots, swings and aiming: Hit queries: shots, aiming and swings](aim.md#hit-queries-shots-and-swings).

#### `HitOnce`

Component (or keep it anywhere): remembers which entities a swing has hit, so a blade
that stays in a target for several frames counts it once.

Guide: [Shots, swings and aiming: A swept blade](aim.md#a-swept-blade).

| Method | |
|---|---|
| `first_time(entity) -> bool` | `true` the first time an entity is named since the last reset |
| `contains(entity)`, `hit() -> &[Entity]` | Who has been hit |
| `reset()` | A new swing |

#### `HitStats`

How much work the hit queries have been: running totals, as
[`CollisionStats`](#collisionstats) is for the level (whose part of `first_hit` counts
there). Fields `queries` (questions asked) and `shapes` (colliders tested exactly);
`HitStats::total()` and `since(earlier)`.

Guide: [Shots, swings and aiming: Aim assist](aim/assist.md#aim-assist).

### Hits and damage

Hit areas and projectiles as components: the game sets them, jobs do the work and
messages say what happened. The guide is [Hits](hits.md); `examples/hitboxes` and
`examples/projectiles` use all of them. A game that uses none has none of their code.
Passed on a console, in `hitboxes` and `projectiles` (27 December 2026).

The engine says who was touched; what a hit *means* is the game's. Health, teams, the
scale of a part, the push, resistance and what a death does are in the example library
`rules` (`crates/rules`), each with a plugin the game adds: its components and messages
have [a page of their own](rules-reference.md), and the guide is
[Rules are yours: health, damage and death](rules.md).

#### `Damage`

What an attack carries: three numbers that a [`Hitbox`](#hitbox), a
[`Projectile`](#projectile), a [`Shoot`](#shoot) or a [`Blast`](#blast) hands on in
[`HitLanded`](#hitlanded). The engine gives none of them a meaning and takes nothing
from anyone: that is a rule of the game's.

| Field | Default | |
|---|---|---|
| `amount` | | How much. What it is taken from is the game's (with the library: [`Health`](rules-reference.md#health)) |
| `kind: u8` | 0 | Which kind of damage: a bare number the game names. The library's names are `rules::kind::PHYSICAL` (0), `kind::FIRE` (1) and `kind::OWN` (4, the first of a game's own); its [`Resistance`](rules-reference.md#resistance) on the target scales by it |
| `knock` | 0.0 | How hard it pushes, in metres a second: for the game to apply (with the library: [`KnockOnHit`](rules-reference.md#knockonhit)) |

`Damage::new(amount)`, `.of_kind(kind)`, `.with_knock(knock)`; all `const`.

```rust
const BURN: Damage = Damage::new(4.0).of_kind(1).with_knock(2.0);
```

#### `HitGate`

Component: a rule of the game's about which hits are sent at all, as a number and a
function. The engine carries the number and asks the function, and gives neither a
meaning.

| Field | |
|---|---|
| `key: u32` | A number the game gives meaning to: a team, a faction, a phase |
| `sends: fn(attacker: u32, target: u32) -> bool` | Whether a hit by the one with the first key on the one with the second is sent |

When the attacker (a hitbox's, projectile's or blast's `owner`, or the entity itself
when it has none) and the target (after [`Hurtbox`](#hurtbox)) both have one, the
attacker's `sends` is asked with the two keys before the hit is made. `false`: there is
no hit. No [`HitLanded`](#hitlanded) is sent, a projectile flies on through without
using up a pierce, and a swing has not counted the target. Something without a gate
hits and is hit by anything its layers allow.

```rust
fn foes(mine: u32, theirs: u32) -> bool {
    mine != theirs
}
commands.entity(guard).insert(HitGate { key: 2, sends: foes });
```

The library's [`Team`](rules-reference.md#team) is this with "the keys differ". Guide:
[Hits: Who can be hit](hits.md#who-can-be-hit).

#### `HitSides`

System parameter: what the engine's jobs ask about the two sides of a hit, for a
system of the game's that sends hits of its own (a trap, a spell) by the same rules.

| Method | |
|---|---|
| `target_of(attacker, collider) -> Option<Entity>` | Who a hit by `attacker` on that collider is a hit on: the owner its [`Hurtbox`](#hurtbox) names, or the collider's own entity. `None` when it is no hit: the attacker itself, or one its [`HitGate`](#hitgate) does not send |
| `owner_of(collider) -> Entity` | The entity a collider is a part of: the owner its `Hurtbox` names, or itself |
| `sends(attacker, target) -> bool` | Whether the game lets the hit through: `false` only when both have a `HitGate` and the attacker's function says so |

```rust
fn spikes(sides: HitSides, mut hits: MessageWriter<HitLanded>, /* ... */) {
    // `collider` touches the spikes of `trap`.
    if let Some(target) = sides.target_of(trap, collider) {
        hits.write(HitLanded { attacker: trap, source: trap, target, collider, damage, point, normal });
    }
}
```

#### `expect_hits`

`bevy_ps2::expect_hits(world: &mut World)`: makes [`HitLanded`](#hitlanded) known to a
world in which nothing that sends one exists yet, for a game whose own system reads
the frame's hits from its first frame. The engine does the same when the first
`Hitbox`, `Projectile`, `Shoot` or `Blast` appears; calling this as well does no harm.
The library's plugins call it.

```rust
bevy_ps2::expect_hits(app.world_mut());
app.add_systems(PostUpdate, take_hits.after(Ps2Systems::LateJobs));
```

The code that makes a message known is some 7 KiB for each message, and once more for
each crate it is compiled in. This function is compiled into the game, like the
engine's own hooks that do the same, so the game has that code once.

#### `Hurtbox`

Component, on an entity with a [`Collider`](#collider) that is a part of something: a
hit on it is a hit on `owner` ([`HitLanded`](#hitlanded)`::target` is the owner,
`::collider` the part). `Hurtbox::of(owner)`. All parts of one owner are one target in
a swing. How much a hit on the part is worth is a rule: the library's
[`HurtScale`](rules-reference.md#hurtscale).

From Blender: `Hurtbox` = the owner's object, with `app.property_in_scene::<Hurtbox>("Hurtbox")` ([Hits](hits.md#the-hurtbox-property)).

#### `InLevel`

Component `InLevel(SceneId)`: which level's collision this entity's shots and
projectiles meet, and its [`AimProbe`](#aimprobe). Without it: the level
[`Levels`](#levels) has in play. For a level made with `Scenes::add_collision`.

#### `HitLanded`

Message: a [`Hitbox`](#hitbox), a [`Projectile`](#projectile), a [`Shoot`](#shoot) or
a [`Blast`](#blast) met a target. All the engine says about a hit: it is sent whatever
else the target has, and nothing is taken from anyone. A game may write one itself
(ask [`HitSides`](#hitsides) first), and may change one where it lies before its rules
read it, as the library's [`HurtScale`](rules-reference.md#hurtscale) and [`Resistance`](rules-reference.md#resistance) do.
The engine makes it known with the first component that sends it, or by
[`expect_hits`](#expect_hits).

| Field | |
|---|---|
| `attacker` | The owner of what hit, or `source` |
| `source` | The entity with the hitbox, the projectile, or the one that shot |
| `target` | Who was hit: the collider's entity, or its [`Hurtbox`](#hurtbox)'s owner |
| `collider` | The entity whose collider was met |
| `damage` | As the attack said it (a blast's: after its falloff). The game's rules may rewrite the amount in the frame it was sent |
| `point`, `normal` | Where on the target, and the direction from it towards what hit it |

#### `Hitbox`

Component: a hit area that follows its entity. While `active`, every collider `filter`
sees that the shape touches, or has passed through since last frame, is hit once.

| Field | Default | |
|---|---|---|
| `shape: HitShape` | | In the entity's own space; see [`HitShape`](#hitshape) |
| `damage` | | The [`Damage`](#damage) of each hit |
| `filter` | `HitFilter::ALL` | Which colliders are hit |
| `active` | false | Whether it hits now; off and on again is a new swing |
| `owner` | `None` | Who attacks, when not this entity |
| `sweep` | 4 | The most shapes tested between two frames; 0: only where it is |

| Method | |
|---|---|
| `Hitbox::capsule(a, b, radius, damage)`, `ball(centre, radius, damage)`, `cuboid(centre, half, damage)` | One of each shape, switched off |
| `.with_filter(filter)`, `.owned_by(entity)`, `.with_sweep(shapes)`, `.on()` | The same with that changed |
| `hit() -> &[Entity]` | Whom this swing has hit |
| `placed(&GlobalTransform) -> PlacedHitbox` | The shape in the world |

```rust
commands.spawn((
    Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * 1.2, 0.08, Damage::new(10.0)).with_filter(HitFilter::mask(ENEMY)).owned_by(player),
    HitboxWindow::events("hit_on", "hit_off"),
    Transform::IDENTITY,
    ChildOf(blade),
));
```

From Blender: `app.property::<Hitbox>("Hitbox")` makes a capsule from the property `Hitbox` (the radius) along the object's −z, with `HitLength`, `Damage`, `DamageKind`, `Knock` and `Mask` beside it; see [Hit areas on a blade](hits/hit-areas.md#the-hitbox-hitlength-hithalf-damage-damagekind-knock-and-hitowner-properties).

#### `HitShape`

The shape of a [`Hitbox`](#hitbox): `Capsule { a, b, radius }`, `Ball { centre, radius }`
or `Box { centre, half }` (turned with the entity).

#### `PlacedHitbox`

A [`Hitbox`](#hitbox)'s shape in the world: `Capsule { a, b, radius }` (a ball when the
two ends are one point) or `Box { centre, axes, half }`.

#### `HitboxWindow`

Component beside a [`Hitbox`](#hitbox): sets its `active`.

| | |
|---|---|
| `HitboxWindow::events(on, off)` | On between the animation events of those names, of this entity's or a parent's player |
| `HitboxWindow::time(from, to)` | On from `from` to `to` seconds after `start()` |
| `.of_player(entity)` | Listens to that player's events only |
| `start()`, `cancel()`, `running()` | The timed window: begin, end early, still going |

Fields `on`, `off` (names), `player`, `from`, `to`.

From Blender: `app.property::<HitboxWindow>("HitboxWindow")` makes `events("hit_on", "hit_off")` from the property `HitboxWindow`; its text, and `HitboxWindowOff`, give other names.

#### `AimProbe`

Component on a camera: each frame, what is under the middle of the screen goes into
[`Aimed`](#aimed) beside it. `reach` (100 metres) and `filter`.

#### `Aimed`

Component `Aimed(Option<FirstHit>)`: what an [`AimProbe`](#aimprobe) found.
`entity()` and `point()`.

#### `Projectile`

Component: a ball that flies. Its `Transform` is its place in the world.

| Field | Default | |
|---|---|---|
| `velocity` | | Metres a second |
| `gravity` | 0.0 | Pulled down this fast |
| `radius` | 0.0 | The ball's size |
| `life` | 5.0 | Seconds left |
| `damage`, `filter` | | What it does, and to which colliders |
| `on_hit: OnHit` | `Stop` | See [`OnHit`](#onhit) |
| `owner` | `None` | Who shot it: never hit by it |
| `despawn` | true | Whether the entity goes when it ends |
| `turn` | false | Whether it looks along its flight |
| `flying` | true | Off once it has ended |

`Projectile::new(velocity, damage)` and `.with_radius`, `.with_gravity`, `.with_life`,
`.with_filter`, `.on_hit`, `.owned_by`, `.kept()`, `.turned()`.

```rust
commands.spawn((Projectile::new(direction * 30.0, Damage::new(8.0)).with_radius(0.1).with_gravity(9.8), Transform::from_translation(muzzle)));
```

#### `OnHit`

What a [`Projectile`](#projectile) does at a target: `Stop`, `Pierce(n)` (through `n`
targets, ending at the next) or `Bounce(keep)` (off targets and the level, keeping that
share of its speed).

#### `ProjectileStopped`

Message: a [`Projectile`](#projectile) ended. `projectile`, `by`
([`StoppedBy`](#stoppedby)), `at` (the ball's middle) and `normal`.

#### `StoppedBy`

Why a projectile ended: `Target(entity)`, `Level` or `Time`.

#### `Launch`

Component, taken off again once it has fired: one [`Projectile`](#projectile) leaves
from this entity after the frame's `Update`.

| | |
|---|---|
| `round` | The projectile as it will be; its velocity is added to the shot's |
| `speed` | Metres a second along the direction |
| `from` | Where it leaves from, in the entity's own space |
| `direction` | In the world; `None`: the entity's forward (−z) |
| `Launch::new(round, speed)`, `.from(point)`, `.towards(direction)` | Building one |

#### `Magazine`

Component beside a [`Launch`](#launch): rounds made once and used in turn, so nothing is
spawned in play. `Magazine::new(entities)`; `.in_sight()` leaves rounds that wait
unhidden; `rounds()`.

#### `Shoot`

Component, taken off again once it has fired: a shot that arrives at once. The first
thing on its line gets a [`HitLanded`](#hitlanded) if it is a target, and a
[`Shot`](#shot) message says where the line ended.

| | |
|---|---|
| `from`, `direction` | As for [`Launch`](#launch) |
| `reach` | How far, in metres |
| `damage`, `filter`, `owner` | What it does, to which colliders, for whom |
| `Shoot::new(damage, reach)`, `.with_filter`, `.towards`, `.owned_by` | Building one |

#### `Shot`

Message: a [`Shoot`](#shoot) was fired. `shooter`, `from`, `to` (where the line ended)
and `hit: Option<FirstHit>`.

### Reactions

What a thing does when it is hit, dies, steps or is entered, as components: no system of the
game plays the sound or starts the particles. The guide is [Hits, section
14](hits/reactions.md#reactions-to-a-hit); `examples/reactions` uses all of them. Each kind
has a job of its own, enlisted by its component: a game has the code of the kinds it uses.
Passed on a console, in `reactions` (27 December 2026).

Every reaction but [`DespawnWhenFinished`](#despawnwhenfinished) has `of:
Option<Entity>` and a builder `.of(entity)`: whose hits, death, events or collider it
answers when not its own entity's (a second reaction of one kind, on a child).

#### `Cue`

A sound and how a reaction plays it. A `SoundId` converts into one (`.into()`, or
passed straight to a reaction's `new`).

| Field | Default | |
|---|---|---|
| `sound: SoundId` | | |
| `volume: u8` | 255 | |
| `pitch_spread` | 0.0 | The share the pitch may differ each time: 0.1 is 10 % lower to 10 % higher |
| `group: Group` | `Effects` | The volume control it obeys |
| `priority: u8` | 0 | As [`Playback`](#playback)`::priority` |

| Method | |
|---|---|
| `Cue::new(sound)`, `.with_volume(v)`, `.with_pitch_spread(share)`, `.in_group(group)`, `.with_priority(p)` | Building one; all `const` |
| `pitch(chance) -> u32` | The pitch in thousandths for a `chance` from −1 to 1 |
| `play(&mut audio, &mut rng) -> Option<Voice>` | Plays it once, as the reactions do |
| `Cue::named(world: &mut World, name) -> Option<SoundId>` | The sound of a file by its name, without the extension (`"sounds/crash"`): loaded the first time it is named, shared after that. `None`, with a printed line the first time, if it cannot be loaded. How the engine's own sound properties find their files, and for a property of the game's that names a sound |

```rust
let step = Cue::new(sounds.step).with_volume(170).with_pitch_spread(0.1);
```

#### `HitWhen`

Which hits a reaction answers: the `when` field of [`SoundOnHit`](#soundonhit),
[`BurstOnHit`](#burstonhit), [`FlashOnHit`](#flashonhit) and the library's
[`KnockOnHit`](rules-reference.md#knockonhit).

| Field | Default | |
|---|---|---|
| `side: HitSide` | `Target` | The hits it takes, or the hits it lands |
| `min_damage` | 0.0 | Hits with a smaller `Damage::amount` are not answered |
| `kind: Option<u8>` | `None` | Only hits of this `Damage::kind` |

`HitWhen::ANY` (every hit on the entity; also `HitWhen::default()`),
`.as_attacker()`, `.at_least(damage)`, `.of_kind(kind)`; all `const`.
`matches(&hit, entity) -> bool` is the test itself.

```rust
SoundOnHit::new(sounds.sizzle).when(HitWhen::ANY.of_kind(FIRE).at_least(5.0))
```

#### `HitSide`

`Target` (the default: [`HitLanded`](#hitlanded)`::target` is the entity) or `Attacker`
(the entity is the hit's `attacker` or its `source`).

#### `SoundOnHit`

Component: plays a sound for each [`HitLanded`](#hitlanded) the entity takes (or lands,
by `when`). Answers a hit whether or not it hurt.

From Blender: `SoundOnHit` = a sound file, `HitSoundVolume`, with `app.property_in_scene::<SoundOnHit>("SoundOnHit")`; the same for `SoundOnDeath`, `SoundOnEvent` (with `SoundEvent`) and `SoundOnEnter` ([Reactions](hits/reactions.md)).

| Field | |
|---|---|
| `cue: Cue` | The sound |
| `when: HitWhen` | Which hits |
| `of: Option<Entity>` | Whose hits, when not its own |
| `played: u32` | How many times it has played |

`SoundOnHit::new(cue)`, `.when(hit_when)`, `.of(entity)`.

```rust
commands.entity(enemy).insert(SoundOnHit::new(Cue::new(sounds.thud).with_pitch_spread(0.15)));
commands.entity(blade_hitbox).insert(SoundOnHit::new(sounds.ring).when(HitWhen::ANY.as_attacker()));
```

#### `SoundOnEvent`

Component: plays a sound each time the animation of the entity's figure plays through the
event of this name ([`AnimationEvent`](#animationevent)). The entity is the one with the
[`AnimationPlayer`](#animationplayer), which needs [`AnimationEvents`](#animationevents), or
anything under it: an object of the figure that got the component from Blender.

| Field | |
|---|---|
| `event: Cow<'static, str>` | The event's name, in whichever animation |
| `cue: Cue` | The sound |
| `of: Option<Entity>` | Whose events, when not those of its own figure |
| `played: u32` | How many times it has played |

`SoundOnEvent::new("Step", cue)`, `.of(entity)`.

```rust
commands.entity(hero).insert((AnimationEvents::default(), SoundOnEvent::new("Step", step)));
```

#### `SoundOnEnter`

Component: plays a sound each time something begins to overlap the entity's
[`Collider`](#collider) ([`OverlapStarted`](#overlapstarted)). Fields `cue`, `of`,
`played`. `SoundOnEnter::new(cue)`, `.of(entity)`.

```rust
commands.spawn((Collider::sphere(1.5).with_layers(0, PLAYER).as_trigger(), SoundOnEnter::new(sounds.chime), Transform::from_xyz(4.0, 1.0, -6.0)));
```

#### `BurstOnHit`

Component: starts particles of an [`Emitter`](#emitter) at
[`HitLanded`](#hitlanded)`::point`, thrown along the hit's normal. One emitter entity
serves every hit of everything that names it; nothing is spawned for a hit.

From Blender: `BurstOnHit` = the emitter's object, `HitBurstCount`, with `app.property_in_scene::<BurstOnHit>("BurstOnHit")`; the same for `BurstOnDeath` and `BurstOnEvent` (with `BurstEvent`) ([Reactions](hits/reactions.md)).

| Field | Default | |
|---|---|---|
| `effect: Entity` | | The entity with the emitter (rate 0, velocity along +y, not `local`) |
| `count: u32` | | Particles a hit |
| `along_normal` | `true` | Turned to fly off the surface; off: upright |
| `when: HitWhen` | `ANY` | Which hits |
| `of`, `bursts` | | Whose hits; how many bursts it has started |

`BurstOnHit::new(effect, count)`, `.when(hit_when)`, `.upright()`, `.of(entity)`.

```rust
commands.entity(enemy).insert(BurstOnHit::new(sparks, 8));
```

#### `BurstOnEvent`

Component: starts particles each time the animation of the entity's figure plays through
the event of this name: dust at a foot. As with [`SoundOnEvent`](#soundonevent) the entity
is the figure or anything under it. Fields `event`, `effect`, `count`, `at: Option<Entity>`
(where the burst starts, when not at the entity itself: a foot), `of`, `bursts`.
`BurstOnEvent::new("Step", effect, count)`, `.at(entity)`, `.of(entity)`.

#### `burst_at`

`burst_at(&mut emitter, count, point, along: Option<Vec3>)`: starts `count` particles
of an emitter at `point` now, wherever the emitter's entity is; with `along`, the
emitter's +y is turned that way. What the `BurstOn…` components call, the library's
`BurstOnDeath` too.

#### `FlashOnHit`

Component: shows the entity in another colour for a moment at each hit, then puts the
old one back. Changes the `color` of the [`Mesh3d`](#mesh3d) or [`Quad`](#quad), or
the `tint` of the [`Sprite`](#sprite), on its own entity.

From Blender: `FlashOnHit` = a colour, `FlashSeconds`, with `app.property_in_scene::<FlashOnHit>("FlashOnHit")`: it goes on every mesh under the object ([Reactions](hits/reactions.md)).

| Field | |
|---|---|
| `color: Color`, `seconds` | The colour and for how long (whole frames, at least one) |
| `when: HitWhen`, `of` | Which hits, and whose |
| `flashes: u32` | How many flashes it has started |

`FlashOnHit::new(color, seconds)`, `.when(hit_when)`, `.of(entity)`; `flashing()`;
`cancel()` ends a flash without putting the old colour back.

```rust
commands.spawn((Mesh3d::new(ball, RED), Collider::sphere(0.5), FlashOnHit::new(Color(255, 255, 255), 0.1)));
```

#### `DespawnWhenFinished`

Component `DespawnWhenFinished<T>`: despawns the entity, with its children, once the
`T` beside it is over. `::sound()` (a [`SoundEmitter`](#soundemitter) that is not
looped), `::particles()` (an [`Emitter`](#emitter)), `::sprite_animation()` (a
[`SpriteAnimation`](#spriteanimation) with `Repeat::Once`), `::delay()` (a
[`Delay`](#delay)); `::<T>::new()` for any [`Finishes`](#finishes).

From Blender: `DespawnWhenFinished` = on, with `app.property::<DespawnWhenFinished<Emitter>>("DespawnWhenFinished")` (or of another `T`).

```rust
commands.spawn((SoundEmitter::new(sounds.crash, 20.0), DespawnWhenFinished::sound(), Transform::from_translation(at)));
```

#### `Finishes`

Trait: `fn finished(&self) -> bool`, for a component that plays once and is then over.
Implemented for `SoundEmitter`, `Emitter`, `SpriteAnimation` and `Delay`; implement it
for a component of your own to use it with [`DespawnWhenFinished`](#despawnwhenfinished).

### Blasts and kinds of damage

Damage over an area that falls off with distance, and what sets one off. The guide is
[Blasts](blast.md); `examples/blast` uses all of them. A game that uses none has none
of their code. A blast at a death
([`BlastOnDeath`](rules-reference.md#blastondeath)) and a target's resistance to kinds of damage
([`Resistance`](rules-reference.md#resistance)) are rules, in the example library `rules`
([its page](rules-reference.md)).

#### `Blast`

Component, on an entity with a `Transform`: after the frame's `Update`, every
[`Collider`](#collider) its `filter` sees within `radius` of the entity's place is hit
once, by `damage × share` for its distance (to the nearest point of its shape), and the
entity is despawned. Each target gets a [`HitLanded`](#hitlanded) and a
[`BlastHit`](#blasthit); each application sends a [`Blasted`](#blasted).

| Field | Default | |
|---|---|---|
| `radius` | | How far it reaches, metres |
| `damage: Damage` | | What it does at the middle: the amount and the knock fall off, the kind is kept |
| `falloff: Falloff` | `Linear` | How it goes down from `inner` to `radius` |
| `inner` | 0.0 | Within this many metres the damage is whole |
| `edge` | 0.0 | The share left at `radius`, 0 to 1 |
| `filter: HitFilter` | `ALL` | Which colliders it hits |
| `owner: Option<Entity>` | `None` | Who attacks; it and whom its [`HitGate`](#hitgate) refuses (with the library's [`Team`](rules-reference.md#team): its side) are not hurt. Without: the blast's own entity |
| `hurts_owner` | `false` | Whether the owner is hurt too |
| `spare: Option<Entity>` | `None` | One target that is not hurt |
| `walls: BlastWalls` | `OFF` | Whether the level's walls shelter |
| `every` | 0.0 | Seconds between two applications; 0: applied once |
| `life` | without end | With `every`: for how many seconds it goes on |
| `despawn` | `true` | Whether the entity is despawned when it is over; off: only the component goes |

| Method | |
|---|---|
| `Blast::new(radius, damage)` | Applied once, falling in a straight line to nothing at the edge |
| `.with_falloff(falloff)`, `.with_inner(metres)`, `.with_edge(share)` | The shape of the way down |
| `.with_filter(filter)`, `.owned_by(entity)`, `.hurting_owner()`, `.sparing(entity)` | Whom it hurts |
| `.blocked_by_walls()` | Sets `walls` to `BlastWalls::LEVEL` |
| `.burning(every, life)` | Applied at once and then every `every` seconds while no more than `life` have passed |
| `.kept()` | The entity stays when it is over |
| `share_at(distance) -> Option<f32>` | The share at that distance: 1 up to `inner`, down to `edge` at `radius`, `None` further out |
| `targets(centre, source, &overlaps, &sides, level, &mut out)` | What the jobs do: the [`BlastHit`](#blasthit)s of a blast with its middle at `centre`, without sending anything. Of several colliders that are parts of one target, the nearest counts |
| `Blast::from_properties(radius, &properties) -> Blast` | The blast a set of custom properties describes: `radius` from the property that names the component, the rest from `BlastDamage` (1 unless set), `BlastKind`, `BlastKnock`, `BlastInner`, `BlastEdge`, `BlastFalloff`, `BlastMask` and `BlastWalls` beside it. What the engine's own blast properties read, and for a property of the game's that holds a blast |

All the builders are `const`: a blast can be a constant of the game.

```rust
commands.spawn((
    Blast::new(6.0, Damage::new(60.0).of_kind(kind::FIRE).with_knock(6.0)).with_inner(1.0).owned_by(thrower), // `rules::kind`
    Transform::from_translation(place),
));
```

From Blender: `app.property::<Blast>("Blast")` makes one from the property `Blast` (the
radius), with `BlastDamage`, `BlastKind`, `BlastKnock`, `BlastInner`, `BlastEdge`,
`BlastFalloff` (`none`, `linear`, `smooth`), `BlastMask`, `BlastWalls`, `BlastEvery` and
`BlastLife` beside it; the object stays when the blast is over.

#### `Falloff`

How a [`Blast`](#blast)'s damage goes down between `inner` and `radius`: `None` (it
does not), `Linear` (a straight line; the default) or `Smooth` (an S, flat at both
ends: 3t² − 2t³).

#### `BlastWalls`

Whether a level's walls shelter from a [`Blast`](#blast): `BlastWalls::OFF` (the
default) or `BlastWalls::LEVEL`: a target is spared when the level's collision is in
the line from the blast's middle to the middle of the target's collider. The level is
the [`InLevel`](#inlevel) of the blast's entity, or the one [`Levels`](#levels) has in
play, or the one loaded scene with collision. `is_on()`. A value of its own and not a
`bool`, so that the code that asks the level is in a game only if the game names
`LEVEL` (`.blocked_by_walls()` does).

#### `BlastOnHit`

Component, beside a [`Hitbox`](#hitbox), a [`Projectile`](#projectile) or a
[`Shoot`](#shoot): each [`HitLanded`](#hitlanded) whose `source` is this entity sets
`blast` off at the hit's point, in the same frame; a projectile also where it ends
([`ProjectileStopped`](#projectilestopped)), once, despawned or not.

| Field | Default | |
|---|---|---|
| `blast: Blast` | | The blast, applied once (`every`, `life` and `despawn` are not looked at). Without an owner of its own it attacks for the hit's attacker |
| `spare_hit` | `false` | Whether the target of the contact is left out of the blast |
| `when_time_is_up` | `true` | Whether a projectile whose time runs out bursts there |

`BlastOnHit::new(blast)`, `.sparing_the_one_hit()`, `.only_on_contact()`.

```rust
commands.entity(blade_edge).insert(BlastOnHit::new(Blast::new(2.5, Damage::new(12.0).of_kind(kind::FIRE))));
```

From Blender: `app.property::<BlastOnHit>("BlastOnHit")` makes one from the property
`BlastOnHit` (the radius), with the `Blast…` properties and `BlastSpareHit` beside it.

#### `Blasts`

System parameter: sets blasts off from a system of the game's. The same search and the
same messages ([`HitLanded`](#hitlanded) and [`BlastHit`](#blasthit) for each target,
one [`Blasted`](#blasted)) as a [`Blast`](#blast) on an entity, at once, without
spawning anything. For a blast whose moment is a rule of the game's: a barrel that
dies, a fuse that runs out.

`set_off(&blast, centre: Vec3, source: Entity, level: Option<&InLevel>) -> &[BlastHit]`
applies `blast` once with its middle at `centre`, for `source` (named as the hits'
source, and as the attacker unless the blast has an owner). `level` says which level's
walls shelter when the blast asks; `None`: the one in play. The blast's `every`, `life`
and `despawn` are not looked at. It returns whom it hit.

```rust
fn fuses(mut fuses: Query<(Entity, &Fuse, &GlobalTransform)>, mut blasts: Blasts) {
    for (entity, fuse, at) in &mut fuses {
        if fuse.is_out() {
            blasts.set_off(&fuse.blast, at.translation(), entity, None);
        }
    }
}
```

A system that runs before `Ps2Systems::LateJobs` has its hits read in the same frame
by whatever reads the frame's hits after the late jobs. The three messages must be
known before the system first runs: [`expect_blasts`](#expect_blasts).

#### `expect_blasts`

`bevy_ps2::expect_blasts(world: &mut World)`: makes the messages of a blast known
(`HitLanded`, `BlastHit`, `Blasted`) to a world in which no [`Blast`](#blast) or
[`BlastOnHit`](#blastonhit) exists yet: for a game whose own system sets blasts off
with [`Blasts`](#blasts), or reads them from its first frame.

```rust
bevy_ps2::expect_blasts(app.world_mut());
```

#### `BlastHit`

Message: a [`Blast`](#blast) hit a target. Sent beside the [`HitLanded`](#hitlanded) of
the same hit.

| Field | |
|---|---|
| `source` | The entity with the `Blast`, the one whose `BlastOnHit` set it off, or the one named to [`Blasts::set_off`](#blasts) (the library's `BlastOnDeath`: the one that died) |
| `attacker` | The blast's owner, or `source` |
| `target`, `collider` | Who was hit, and the entity whose collider was in the area |
| `damage` | The blast's damage times `share` |
| `point` | The point of the target's collider nearest to the middle |
| `normal` | From the target's middle towards the blast's, length 1: the push is the other way |
| `centre` | The blast's middle |
| `distance` | Metres from the middle to `point` |
| `share` | The share of the damage for that distance, 0 to 1 |

`landed()` is the `HitLanded` sent for it.

#### `Blasted`

Message: a [`Blast`](#blast) was applied, also when nothing was in it. `source`,
`attacker`, `centre`, `radius`, `damage` (at the middle) and `hit` (how many targets).
The place for the flash, the smoke and the sound.

### `OverlapStarted`

Message: `OverlapStarted { a, b }`, two colliders have begun to overlap. Written at the
end of a frame; a system in `Update` reads it the frame after. If one of the two is a
trigger it is `a`; otherwise the order has no meaning.

Guide: [Collision](collision.md).

```rust
fn plates(mut started: MessageReader<OverlapStarted>, players: Query<(), With<Player>>) {
    for &OverlapStarted { a: trigger, b: who } in started.read() {
        if players.contains(who) { /* the player walked into `trigger` */ }
    }
}
```

### `OverlapEnded`

Message: `OverlapEnded { a, b }`, the two overlap no longer. It also comes when one of
them is despawned or loses its `Collider`, so an entity it names may be gone.

Guide: [Collision: Colliders and layers](collision/colliders-and-triggers.md#colliders-and-layers).

### `Character`

Component: walks an entity over a [`Collision`](#collision). The entity's `Transform`
is where its feet are.

| Field | Default | |
|---|---|---|
| `radius` | 0.35 | Half its width: a ball of this radius at waist height is what walls feel |
| `waist` | 0.65 | How far above the feet the middle of that ball is |
| `height` | 1.7 | A ceiling this far above the feet stops a jump |
| `step` | 0.3 | For the `Ball`: a ledge this far above the feet is stepped onto; one this far below is walked down without leaving the ground. Keep it at least `waist - radius`. For the `Capsule` it is how far it is lifted before it moves forward, and not a limit: its round bottom rides up an edge, so with `step` 0.05 it still climbs stairs of 0.25 m |
| `max_slope` | 60 | The steepest slope that is floor, in degrees from level; steeper is a wall |
| `gravity` | 20 | Metres a second lost each second |
| `jump` | 7.5 | Metres a second upwards when a jump starts |
| `rising` | 0 | Metres a second upwards right now; set it to throw the character up or stop a fall |
| `grounded` | false | Whether the feet were on a floor after the last `walk` |
| `shape` | `Ball` | How it feels the level: see [`CharacterShape`](#charactershape) |
| `max_drop` | `None` | The ledge guard: `Some(metres)` refuses a walk that would drop the feet more than that, or over nothing, keeping the part along the edge (along x or z). Jumps are not limited. A small one (0.2) also stops a capsule going up stairs: riding up a stair, its feet are for a moment that far above the floor under them |
| `crouching` | false | Crouched: `crouch_height` is then how tall it is. Set it with `crouch` |
| `crouch_height` | 1 | How tall it is crouched |
| `held_at_ledge` | false | Whether the ledge guard held it back in the last `walk` |

`walk(&collision, feet, velocity, jump, seconds) -> Vec3` moves it for one frame and
returns where the feet end up. `velocity` is where the game wants to go, in metres a
second (x and z; up and down belong to gravity); `jump` starts a jump if it stands
(crouched, it stands up first if there is room, and does not jump if there is not);
`seconds` is `time.delta_secs()`.

`crouch(&collision, feet, down) -> bool` crouches when `down` is true and otherwise
stands up if there is room; it returns whether it is crouching. `room_to_stand(&collision,
feet) -> bool` asks only. `current_height() -> f32` is `crouch_height` while crouching,
`height` otherwise. With `shape`, `max_drop` and `crouching` left as they are, `walk`
moves exactly as it always did. Guide: [A character that walks and jumps: A capsule, crouching and a ledge guard](characters.md#a-capsule-crouching-and-a-ledge-guard).

```rust
fn walk(time: Res<Time>, scenes: Res<Scenes>, level: Res<Level>,
        mut players: Query<(&mut Transform, &mut Character)>) {
    let (Ok((mut at, mut character)), Some(collision)) =
        (players.single_mut(), scenes.collision(level.0)) else { return };
    let velocity = Vec3::new(stick.x, 0.0, -stick.y) * 4.5;
    at.translation =
        character.walk(collision, at.translation, velocity, jump_pressed, time.delta_secs());
}
```

Over a hole it falls for ever (unless `max_drop` is set): the game decides what a fall
means. It does not see `Collider`s or other characters.

From Blender: `app.property::<Character>("Character")` makes one of the usual sizes from the property `Character`, with `Radius`, `Height`, `Step` and `Jump` beside it.

### `CharacterShape`

How a [`Character`](#character) feels the level.

Guide: [A character that walks and jumps: A capsule, crouching and a ledge guard](characters.md#a-capsule-crouching-and-a-ledge-guard).

| | |
|---|---|
| `Ball` (the default) | A ball at the waist pushed out of walls, a point at the feet for floors, one at the top of the head for ceilings. The cheapest; a wall below the ball or a beam above it is not felt while walking |
| `Capsule` | An upright capsule from the feet to the top of the head, moved by sweeps in three stages: up by `step`, forward sliding along what it touches (up to four sweeps), down to the floor. Feels low walls and beams, never passes through a thin wall; about five times the ball's cost |

### `MoveIntent`

Component: what a character wants to do this frame. The game writes it; after `Update`
the engine crouches and walks the entity's [`Character`](#character) by it on the
level's collision and moves its `Transform` (where the feet are). Adding it gives the
entity a `Character::default()`, a [`CharacterState`](#characterstate) and a
`Transform` unless it has them. Guide:
[A character that walks and jumps: Moving by intent (components)](characters/intent.md#characters-moved-by-intent); `examples/motor`.

| Field | Default | |
|---|---|---|
| `wish` | `Vec2::ZERO` | Where it wants to go, as a stick says it: `x` right, `y` forwards; length 1 is full speed, more counts as 1. Forwards is the world's −z unless the entity has a [`MoveRelativeTo`](#moverelativeto) |
| `run` | false | At `run_speed` rather than `walk_speed` |
| `jump` | false | Start a jump if the feet are on the ground. Taken by the engine: false again after the frame's move. Also made in the character's first frame: `MoveIntent { jump: true, ..default() }` on a character spawned on a floor jumps at once |
| `crouch` | false | Crouch; when it is let go the character stands up where there is room |
| `walk_speed` | 4.0 | Metres a second at full stick |
| `run_speed` | 6.5 | ... with `run` |
| `crouch_speed` | 2.5 | ... crouched |

`speeds(walk, run, crouch)` sets the three speeds when building. `go(direction)` wants
to go that way in the world at full speed; `head_for(from, to) -> f32` wants to go to
a place and returns the metres still to go along the ground (under 5 cm it wants to
stand); `stop()` wants nothing; `speed(crouched) -> f32` is the speed the settings
ask for.

```rust
commands.spawn((Player, MoveIntent::default(), FaceMovement::default()));

fn control(gamepads: Query<&Gamepad>, mut players: Query<&mut MoveIntent, With<Player>>) {
    let (Some(pad), Ok(mut intent)) = (gamepads.iter().next(), players.single_mut()) else {
        return;
    };
    intent.wish = pad.left_stick();
    intent.run = pad.pressed(GamepadButton::RightTrigger);
    intent.jump = pad.just_pressed(GamepadButton::South);
    intent.crouch = pad.pressed(GamepadButton::East);
}
```

The level is the one [`collision_for`](#collision_for) finds. The entity should have
no parent. A game without a `MoveIntent` has none of this code; `Character::walk` is
still there to call yourself.

From Blender: `app.property::<MoveIntent>("MoveIntent")` makes one from the property `MoveIntent`, with `WalkSpeed`, `RunSpeed` and `CrouchSpeed` beside it.

### `CharacterState`

Component, written by the engine on every entity with a [`MoveIntent`](#moveintent),
and only when it is different: `Changed<CharacterState>` finds the characters that
have just begun something.

| | |
|---|---|
| `Idle` (the default) | On the ground, wanting to go nowhere |
| `Walking` | On the ground, wanting to go somewhere (against a wall too) |
| `Running` | The same with `run` on |
| `Crouching` | Crouched on the ground, moving or not |
| `Rising` | In the air, going up |
| `Falling` | In the air, going down |
| `Driven` | On the ground and moved by a [`MoveOverride`](#moveoverride), not by its own wish: a dash, a slide, held still. The state for exactly as long as the component is on the entity. Never seen in a game without a `MoveOverride` |

`airborne()` is true for `Rising` and `Falling`, `grounded()` for the other five. A
`match` on the state needs an arm for `Driven` (or `_`) since 0.13.

```rust
fn steps(changed: Query<(Entity, &CharacterState), Changed<CharacterState>>) {
    for (who, state) in &changed {
        if *state == CharacterState::Running { /* start the running sound for `who` */ }
    }
}
```

### `MoveOverride`

Component, beside a [`MoveIntent`](#moveintent) (it brings one if the entity has
none): the velocity the game gives the character **in place of its wish**, for as long
as the component is there. The engine walks the character by it on the same collision
(walls, steps, a ledge guard as always), and removes it when it is over. Guide:
[Moves that are not a walk](characters/moves.md);
`examples/moves`.

| Make one with | It is over |
|---|---|
| `MoveOverride::timed(velocity, seconds)` | After `seconds`: a dash, a roll, a lunge. Covers `speed × seconds` |
| `MoveOverride::slowing(velocity, rate)` | When it stands: it loses `rate` metres a second each second, and carries about `speed² ÷ (2 × rate)` |
| `MoveOverride::down(speed)` | When the feet are on a floor: straight down at `speed`, whatever gravity says |
| `MoveOverride::hold(seconds)` | After `seconds`: no velocity, the character stays where it is |
| `MoveOverride::new(velocity)` | When the game removes it |

| Field | Default (`new`) | |
|---|---|---|
| `velocity` | | Metres a second in the world's directions. `x` and `z` along the ground; `y` counts only with `vertical` |
| `vertical` | false | Up and down are the override's too: it rises at `velocity.y` (falls if negative, neither at 0) and gravity does not pull. `.vertical()` |
| `seconds` | `f32::INFINITY` | Seconds left, counted down by the engine. `.for_seconds(s)` |
| `slowing` | 0.0 | Metres a second lost each second along the ground |
| `until_landed` | false | Over when the feet are on a floor. `.until_landed()` |
| `turn` | true | Whether a [`FaceMovement`](#facemovement) turns the character the way it is moved. `.keep_facing()` turns it off |

While it is there: the intent's `wish` and `run` are not used, its `crouch` is obeyed,
its `jump` is taken and not made, and the [`CharacterState`](#characterstate) is
`Driven` on the ground (`Rising` or `Falling` in the air). `Without<MoveOverride>` asks
whether a move is over (the engine removes it in [`Ps2Systems::Jobs`](#ps2systems), so
`Update` sees it gone the frame after); inserting another replaces the one there. `step(seconds) ->
bool` is what the engine calls each frame (the time counted down, the speed slowed;
true when over).

```rust
// A roll the way it faces, on a button.
if pad.just_pressed(GamepadButton::East) {
    let front = at.rotation * Vec3::NEG_Z;
    commands.entity(player).insert(MoveOverride::timed(front * 12.0, 0.2));
}
```

A game that names neither this, [`MovePush`](#movepush) nor [`Momentum`](#momentum)
has no code for them: its characters are walked by the job a `MoveIntent` always had.

### `MovePush`

Component, beside a [`MoveIntent`](#moveintent) (it brings one if the entity has
none): `MovePush(velocity)`, metres a second **added** to the character's move along
the ground, whatever it wishes and with or without a [`MoveOverride`](#moveoverride):
a knock-back, a conveyor, wind. It changes neither the
[`CharacterState`](#characterstate) nor the facing, and walls stop it. The engine
never changes it: the game writes it, once or every frame.

```rust
// A hit's push that walls stop: the reaction keeps it, the engine walks by it.
commands.spawn((MoveIntent::default(), MovePush::default(), KnockOnHit::new(1.0).carried()));

fn carry(mut hit: Query<(&KnockOnHit, &mut MovePush)>) {
    for (knock, mut push) in &mut hit {
        if push.0 != knock.velocity {
            push.0 = knock.velocity;
        }
    }
}
```

### `Momentum`

Component, beside a [`MoveIntent`](#moveintent) (it brings one if the entity has
none): the character's speed along the ground changes at a rate and not at once.
Without it a character is at full speed in the frame the stick is pushed and stands in
the frame it is let go.

| Field | Default | |
|---|---|---|
| `acceleration` | 20.0 | Metres a second gained each second while it wishes to go somewhere (turning at speed is the same change) |
| `deceleration` | 30.0 | Metres a second lost each second while it wishes to stand |
| `air` | 1.0 | What both are multiplied by while the feet are off the ground: 0 does not steer in the air at all |
| `velocity` | zero | The velocity it has now, written by the engine. Read it for the pace of a walk; set it to zero when you put the character somewhere else |

`Momentum::new(acceleration, deceleration)`, `.with_air(share)`. The
[`CharacterState`](#characterstate) stays what the character wants: `Idle` while it
slides to a stop. During a [`MoveOverride`](#moveoverride) `velocity` is the
override's, so the character slows down from a dash when it is over. `towards(wished,
grounded, seconds) -> Vec3` is the step itself.

```rust
// Half a second to reach a run of 6.5 metres a second, a quarter to stop.
commands.spawn((MoveIntent::default(), Momentum::new(13.0, 26.0)));
```

From Blender: `app.property::<Momentum>("Momentum")` makes one from the property `Momentum`, with `Acceleration`, `Deceleration` and `AirControl` beside it.

### `FaceMovement`

Component, beside a [`MoveIntent`](#moveintent): `FaceMovement { turn_speed }` turns
the entity about the upright axis until its −z points where it wants to go, at
`turn_speed` radians a second (10.0 by default). Standing, it keeps its facing. Under
a [`MoveOverride`](#moveoverride) it turns the way the override moves it, unless that
says `keep_facing()`; a [`MovePush`](#movepush) never turns it.

```rust
commands.spawn((MoveIntent::default(), FaceMovement { turn_speed: 6.0 }));
```

From Blender: `app.property::<FaceMovement>("FaceMovement")` makes one from the property `FaceMovement`: on for the usual speed, or a number of radians a second.

### `MoveRelativeTo`

Component, beside a [`MoveIntent`](#moveintent): `MoveRelativeTo(camera)` reads `wish`
relative to that entity, so "forwards" is away from the camera along the ground. For a
[`FollowCamera`](#followcamera) or a [`FirstPerson`](#firstperson) the direction is
where the camera has been told to be (its place round its target, or its `yaw`), not
its eased `Transform`; for any other entity it is the way its `Transform` faces. If
the entity is gone, forwards is the world's −z.

```rust
commands.entity(player).insert(MoveRelativeTo(camera));
```

### `Jumped`

Message: `Jumped { entity }`, a character moved by a [`MoveIntent`](#moveintent) left
the ground in a jump. Written after `Update`; a system in `Update` reads it the frame
after. This and the two below are made known when the first `MoveIntent` is added; a
game whose reader can run before that adds them too (`app.add_message::<Jumped>()`).

### `Landed`

Message: `Landed { entity, speed }`, a character moved by a
[`MoveIntent`](#moveintent) came down on a floor from a jump or a fall. `speed` is how
fast it was falling, in metres a second: about 7.5 after a jump on level ground, and
the plunge's own speed after a [`MoveOverride::down`](#moveoverride).
Walking down steps and slopes sends nothing.

```rust
fn thud(mut landed: MessageReader<Landed>, mut shakes: Query<&mut CameraShake>) {
    for landing in landed.read() {
        if landing.speed > 10.0 {
            shakes.iter_mut().for_each(|mut shake| shake.add(0.4));
        }
    }
}
```

### `HeldAtLedge`

Message: `HeldAtLedge { entity }`, the ledge guard (`Character::max_drop`) of a
character moved by a [`MoveIntent`](#moveintent) stopped it at an edge. Sent once when
it is first held; `character.held_at_ledge` says whether it still is.

### `WalkOn`

Component: `WalkOn(level)`, the scene whose [`Collision`](#collision) the engine uses
for this entity. Only needed when several levels with collision are loaded at once
and the entity is not in the one [`Levels`](#levels) has in play.

```rust
commands.spawn((MoveIntent::default(), WalkOn(arena_two)));
```

### `collision_for`

`collision_for(world, walk_on) -> Option<&Collision>`: the collision an entity's jobs
use. In turn: the level its [`WalkOn`](#walkon) names; the level in play
([`Levels::scene`](#levels)); the one loaded scene that has collision. `None` when
there is none, or several and nothing says which. For a job or an exclusive system of
your own that should find the level the way [`MoveIntent`](#moveintent) does.

```rust
fn floors(world: &mut World) {
    let walk_on = world.get::<WalkOn>(entity).copied();
    if let Some(collision) = collision_for(world, walk_on.as_ref()) {
        let floor = collision.ground(feet, 0.3);
    }
}
```

### `register_message`

`register_message::<M>(&mut world)`, for a component's `on_add` hook: makes the
message `M` known, unless it is, when the commands that added the component are
carried out. A feature that only some games use registers its messages this way, so
the others have no code for them. A system that reads `M` and can run before the
first such component still needs `app.add_message::<M>()` in the game.

```rust
#[derive(Component)]
#[component(on_add = known)]
struct Bell;

fn known(mut world: DeferredWorld, _: HookContext) {
    bevy_ps2::register_message::<Rang>(&mut world);
}
```

### `LineOfSight`

Component: the entity looks for a target. Every `every` frames, after `Update`, the
engine asks whether the target is within `range` of the entity's eye, within
`half_angle` of the way it faces (its −z) and not behind the level's collision; the
answer is written into the entity's [`Seen`](#seen), which is added with this
component, and a [`SightChanged`](#sightchanged) is sent when it changes. The entity
needs a `Transform` and should have no parent. The level is the one
[`collision_for`](#collision_for) finds. Guide: [Seeing and sensing](sight.md);
`examples/guards`. Passed on a console, in `guards` (27 December 2026).

| Field | Default | |
|---|---|---|
| `target` | | A [`SightTarget`](#sighttarget): one entity, or collider layers |
| `range` | 20.0 | How far it sees, in metres, from the eye to the point looked at |
| `half_angle` | π / 3 | Half the cone, in radians from straight ahead; π or more sees all round |
| `eye_height` | 1.6 | How high the eye is over the entity's place |
| `target_height` | 1.0 | For one entity: how high over its place the point looked at is |
| `every` | 1 | Looks once in this many frames; viewers take turns |
| `memory` | 0.0 | Seconds a lost target is still remembered |
| `blockers` | 0 | Layers of the [`Collider`](#collider)s that block the view as walls do; the viewer's own and the target's never do |

`LineOfSight::of(entity)` and `LineOfSight::of_layers(mask)`, with the builders
`.range(metres)`, `.cone(half_angle)`, `.all_round()`, `.heights(eye, target)`,
`.every(frames)`, `.memory(seconds)` and `.blocked_by(layers)`.

```rust
commands.spawn((
    Guard::Patrol,
    LineOfSight::of(player).range(12.0).cone(1.0).memory(2.0).every(4),
));
```

A game without a `LineOfSight` has none of this code.

From Blender: `app.property::<LineOfSight>("LineOfSight")` makes `LineOfSight::of_layers(mask)` from the property `LineOfSight` (a number, the layers), with `Range`, `Cone` (degrees), `EyeHeight`, `Memory`, `Every` and `Blockers` beside it. Looking for one named object is not made from a property yet.

### `SightTarget`

Whom a [`LineOfSight`](#lineofsight) looks for.

| | |
|---|---|
| `Entity(entity)` | This one entity, at its place plus `target_height`. It needs no collider |
| `Layers(mask)` | Anything with a [`Collider`](#collider) that has one of these bits in its `layers` (triggers too), at the middle of its shape: the nearest that can be seen, and then that one for as long as it can be. At most four candidates are tried a look |

### `Seen`

Component, written by the engine on every entity with a [`LineOfSight`](#lineofsight),
and only when it is different.

| Field | |
|---|---|
| `target: Option<Entity>` | Who is seen, or still remembered |
| `point: Vec3` | The point last seen, in the world. It stays when the target is lost and when it is forgotten |
| `distance: f32` | Metres from the eye to `point`, at that look |
| `seconds_since: f32` | Seconds since the target was last seen; 0 while it is in sight |

`in_sight()` is true when the target was seen at the last look (and is not merely
remembered).

```rust
fn chase(mut guards: Query<(&Seen, &Transform, &mut MoveIntent), With<Chasing>>) {
    for (seen, at, mut intent) in &mut guards {
        intent.head_for(at.translation, seen.point);
    }
}
```

### `SightChanged`

Message: `SightChanged { viewer, target, visible }`, sent when a viewer's
[`Seen::target`](#seen) changes and at no other time. `visible` is true when `viewer`
first sees `target`, and false when it has lost it and its `memory` has run out (the
entity named may be gone by then). A viewer that goes from one target straight to
another sends both, the false first. Written after `Update`; a system in `Update`
reads it the frame after. It is made known when the first
[`LineOfSight`](#lineofsight) is added; a game whose reader can run before that adds
it too (`app.add_message::<SightChanged>()`).

```rust
fn notice(mut changes: MessageReader<SightChanged>, mut guards: Query<&mut Guard>) {
    for change in changes.read() {
        if let Ok(mut guard) = guards.get_mut(change.viewer) {
            *guard = if change.visible { Guard::Chase } else { Guard::Search };
        }
    }
}
```

### `sees`

`sees(level, eye, facing, point, range, half_angle) -> Option<f32>`: whether an eye at
`eye` looking along `facing` (of length 1) sees `point`: no further than `range`, no
more than `half_angle` from straight ahead, and with nothing of `level` (an
`Option<&Collision>`) between them. Gives the distance when it does. What the line
meets in its last 5 cm does not count, so the point may lie on a floor. The question
of [`LineOfSight`](#lineofsight), to ask in your own time.

```rust
let seen = sees(Some(collision), eye, forwards, pickup, 40.0, 0.6).is_some();
```

### `GroundProbe`

Component: the entity asks what ground is under it. Each frame, after `Update`, a line
goes straight down into the level's collision from `lift` above the entity's place to
`reach` below it, and what it meets is written into the entity's [`Ground`](#ground),
which is added with this component. For what is not a [`Character`](#character): a
crate, a shadow, something that hovers. Colliders are not ground. The entity needs a
`Transform`; the level is the one [`collision_for`](#collision_for) finds. Guide:
[The ground under a thing](sight/ground.md#the-ground-under-a-thing-groundprobe);
`examples/guards`. Passed on a console, in `guards` (27 December 2026).

| Field | Default | |
|---|---|---|
| `reach` | 10.0 | How far below the entity's place ground is looked for, in metres |
| `lift` | 0.5 | The line starts this far above the entity's place |

`GroundProbe::new(reach)`, with the builder `.lift(metres)`.

```rust
commands.spawn((Crate, GroundProbe::new(5.0), Transform::from_xyz(3.0, 4.0, 0.0)));
```

From Blender: `app.property::<GroundProbe>("GroundProbe")` makes one from the property `GroundProbe` (the reach), with `Lift` beside it.

### `Ground`

Component, written by the engine on every entity with a [`GroundProbe`](#groundprobe),
and only when it is different.

| Field | |
|---|---|
| `found: bool` | Whether there is ground within reach. When there is not, the other three keep what they last were |
| `height: f32` | The ground's height there: its y in the world |
| `normal: Vec3` | The way the ground faces, length 1: +y on the flat |
| `distance: f32` | How far the entity's place is above the ground (below zero: in it) |

```rust
fn settle(mut crates: Query<(&Ground, &mut Transform), (With<Crate>, Changed<Ground>)>) {
    for (ground, mut at) in &mut crates {
        if ground.found {
            at.translation.y = ground.height;
            at.rotation = Quat::from_rotation_arc(Vec3::Y, ground.normal);
        }
    }
}
```

## Behaviour from custom properties

Custom properties set on objects in Blender arrive on their entities.

### `Properties`

Component: `Properties(pub Vec<(String, Value)>)`. All of an object's custom
properties: those the engine understands (they are listed in
[All properties and names](properties.md)) and any of your own.

Guide: [Properties in Blender, components in the game: Behaviour: custom properties](blender-properties.md#behaviour-from-custom-properties).

| Method | |
|---|---|
| `has(name) -> bool` | Whether the property is there, whatever its value |
| `on(name) -> bool` | Whether the switch is there and on: not 0, not an unticked box, not `off`, `no` or `false` ([Switches](blender-properties.md#switches-on-and-off)). `properties.on("Lit")` |
| `number(name) -> Option<f32>` | The property as a number, if it is one (a switch arrives as 1 or 0) |
| `text(name) -> Option<&str>` | The property as text, if it is text |
| `get(name) -> Option<&Value>` | The property's value, whatever its kind |

```rust
fn doors(doors: Query<(&Properties, &GlobalTransform)>) {
    for (properties, at) in &doors {
        if let Some(target) = properties.text("LeadsTo") {
            // a door at `at.translation()` that leads to the level called `target`
        }
    }
}
```

### `Value`

A custom property's value, as it arrived from Blender: `Value::Number(f32)` (a number;
an on/off switch arrives as 1 or 0) or `Value::Text(String)`. Most games never name
it: [`Properties::number`](#properties) and `Properties::text` give the value in the
kind asked for. Guide: [Properties in Blender, components in the game: Behaviour: custom properties](blender-properties.md#behaviour-from-custom-properties).

```rust
for (name, value) in &properties.0 {
    match value {
        Value::Number(number) => println!("{name} = {number}"),
        Value::Text(text) => println!("{name} = {text}"),
    }
}
```

`number()` and `text()` give it if it is that kind; `is_on()` reads it as a switch:
false for the number 0 and for the texts `off`, `no`, `false`, `0` and "" (in any
capitals), true for anything else. The engine's own switches (`SpawnPoint`,
`ColliderMarker`, `Trigger`, `NoFog`) are read with it:
[Switches: on and off](blender-properties.md#switches-on-and-off).

### `PropertyApp`

Methods on Bevy's `App`: say once which custom property becomes which component, and
every entity later given [`Properties`](#properties) with it (each object of a spawned
scene, or by hand) gets the component. A game that registers none has none of this code;
the engine's own properties need no registering. Guide:
[Properties in Blender, components in the game: Your own properties as components](blender-properties.md#properties-that-become-components).

| Method | |
|---|---|
| `property::<T: FromProperty>(name)` | Objects with the property `name` get a `T`, made by [`FromProperty`](#fromproperty) |
| `property_with(name, make: fn(&Value, &Properties) -> Option<T>)` | The same with a function of the game's |
| `property_object::<T>(name, make: fn(Entity) -> T)` | The property names another object of the same scene; the component is made from that object's entity, once every object of the scene exists |
| `property_objects::<T>(name, make: fn(Vec<Entity>) -> T)` | The same for a list of names with commas |
| `property_in_scene::<T: FromScene>(name)` | Objects with the property `name` are handed to [`FromScene`](#fromscene) once every object of their scene exists: for a component that names another object, or needs the world to be made |
| `add_kind::<T: Kind>()` | Registers a [`Kind`](#kind): objects whose `Kind` property is `T::NAME` are set up by `T::setup`; adds `T::systems` |
| `kind(name, fields: &'static [Field], build: impl Fn(&mut EntityCommands, &Fields))` | A kind without a type of its own |
| `kind_property(name)` | Another property than `Kind` names an object's kind |
| `property_default(name, value)` | A game-wide value for a field, used where neither the object nor its prop sets it; a number or text, as stored |
| `describe(field: Field)` | Describes a property rule's property for the tools (type, range, description) |
| `describe_kind(info: KindInfo)` | Describes a kind made with `kind` for the tools |

```rust
App::new()
    .add_plugins(Ps2Plugin)
    .property::<AimTarget>("AimTarget")
    .property::<Points>("Points")
    .property_with("Side", |value, _| Some(Side(value.text()?.into())));
```

### `FromProperty`

Trait for a component made from a custom property:
`fn from_property(value: &Value, all: &Properties) -> Option<Self>`. `value` is the
property's, `all` the object's other properties (for a setting beside it); `None` gives
no component, and on a copy of a prop takes off the one the prop's own value made
([Copies](workflow/copies-and-rules.md#a-copy-that-switches-something-off)).

```rust
impl FromProperty for Points {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(Points(value.number()? as u32))
    }
}
```

### `FromScene`

Trait for a rule that waits for the object's whole scene, registered with
`app.property_in_scene::<T>(name)`:
`fn from_scene(value: &Value, all: &Properties, scene: &InScene, entity: &mut EntityCommands)`.
Where [`FromProperty`](#fromproperty) returns a component, this puts on the entity
whatever it makes, and may queue a command for what needs the world. The engine's own:
`Hurtbox`, `Hitbox` (with `HitOwner`), `LineOfSight` (one object), `SpringFollow`,
`Follow2d`, `FollowCamera`, `MoveRelativeTo`, `WalkOn`, `SoundOnHit`, `SoundOnDeath`,
`SoundOnEvent`, `SoundOnEnter`, `BurstOnHit`, `BurstOnDeath`, `BurstOnEvent`,
`FlashOnHit`. Guide: [Properties that name other things](workflow/copies-and-rules.md#properties-that-name-other-things).

```rust
impl FromScene for Guards {
    fn from_scene(value: &Value, all: &Properties, scene: &InScene, entity: &mut EntityCommands) {
        if let Some(whom) = scene.named(value) {
            entity.insert(Guards { whom, how_near: all.number("HowNear").unwrap_or(3.0) });
        }
    }
}
```

### `InScene`

What a [`FromScene`](#fromscene) rule is given to look around with.

| Method | |
|---|---|
| `named(value: &Value) -> Option<Entity>` | The entity of the object the property's value names; `None` without a word if the value is empty or not text, `None` with a printed line if no object has the name |
| `entity(name: &str) -> Option<Entity>` | The same for a name from somewhere else (a companion property) |
| `id() -> SceneId` | The scene the object is in: for an object of a level, the level |

On a copy of a prop, a name the copy's marker set is looked up in the marker's scene
(the level); a name the prop's own root set, in the prop.

### `PropertyComponents`

Resource: the rules and kinds registered with [`PropertyApp`](#propertyapp). `len()`
and `is_empty()` count the rules; `kinds()` gives the names of the kinds,
`kind_fields(name)` a kind's fields, `kind_property()` the property that names an
object's kind. There only once something has been registered.

### `SpawnPoint`

Component, from the property `SpawnPoint` (a [switch](blender-properties.md#switches-on-and-off), or text): where the player starts. A level
with several gives each a name, the property's text (`SpawnPoint` = `north gate`), and
the game asks for one: `scenes.spawn_point(level, "north gate")`, without waiting for
the entities.

Guide: [Properties in Blender, components in the game: Behaviour: custom properties](blender-properties.md#behaviour-from-custom-properties).

```rust
fn place(spawn_points: Query<&GlobalTransform, With<SpawnPoint>>) {
    if let Some(start) = spawn_points.iter().next().map(|at| at.translation()) { /* … */ }
}
```

### `Rotate`

Component, from the property `Rotate` (a number): `Rotate { speed }` turns the entity
about its own up axis by `speed` radians a second; negative turns the other way. A game
can add it to any entity of its own as well.

Guide: [Properties in Blender, components in the game: Behaviour: custom properties](blender-properties.md#behaviour-from-custom-properties).

The properties `ScrollU`, `ScrollV` and `NoFog` become [`UvScroll`](#uvscroll) and
[`NoFog`](#nofog) on every drawn part of the object.

### `ColliderMarker`

Component, from the property `ColliderMarker` (a [switch](blender-properties.md#switches-on-and-off)): the object is part of its
level's [`Collision`](#collision) and is not drawn. For blocking something without a
`COL_` shape of its own, like the pond in `examples/scene`.

Guide: [Properties in Blender, components in the game: Behaviour: custom properties](blender-properties.md#behaviour-from-custom-properties).

### `PropSpawn`

Component, from the property `PropSpawn` (a prop's name): `PropSpawn { prop }`. The
collection `PROP_<prop>` is spawned as this entity's child when the level is, always with
an [`AnimationPlayer`](#animationplayer) on this entity, whether or not the prop has
animations.
Despawning the entity removes the prop. To place props from code instead (enemies,
pickups), see `Scenes::spawn_prop` and [markers and templates](levels/placing.md#markers-and-templates).

## Kinds, fields and spawners

What an object from Blender *is*, said once in Rust and chosen in Blender with the
custom property `Kind`. Guide: [From Godot to Blender + bevy-ps2](workflow/README.md).
All of it is checked by `examples/workflow`. A game that registers no kind and no
property has none of this code.

### `Kind`

Trait: one kind of object, as a type. The type is a component every object of the kind
carries. Register with `app.add_kind::<T>()` ([`PropertyApp`](#propertyapp)). Guide:
[Kinds](workflow/kinds.md).

| Item | |
|---|---|
| `const NAME: &'static str` | What the object's `Kind` property says |
| `const FIELDS: &'static [Field]` | The kind's parameters ([`Field`](#field)); none by default |
| `fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self` | Once for each object: reads its [`Fields`](#fields), may insert more components and children, returns the kind's component |
| `fn systems(app: &mut App)` | Once, when the kind is added: the systems that drive every object of the kind. Nothing by default |
| `fn info() -> KindInfo` | For the tools: [`KindInfo`](#kindinfo). The name alone by default |

```rust
#[derive(Component)]
struct Crate { weight: f32 }

impl Kind for Crate {
    const NAME: &'static str = "Crate";
    const FIELDS: &'static [Field] = &[Field::number("Weight", 10.0)];
    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Crate { weight: fields.number("Weight") }
    }
}

app.add_kind::<Crate>();
```

### `KindOf`

Component `KindOf(pub &'static str)`: on every entity a kind was built on, with the
kind's name. `Query<&KindOf>` finds every object of any kind.

### `UnknownKind`

Component `UnknownKind(pub String)`: on an entity whose `Kind` names a kind the game
did not register, and on a [`Spawner`](#spawner) whose kind is not registered (which
then makes nothing), with the name asked for. The game also prints
`Kind: there is no kind called '<name>'`. See [Checks](workflow/checks.md#checks).

### `KindCommands`

Trait on `Commands`: `spawn_kind(name: &str, place: Transform, properties: Properties) -> Entity`
spawns an entity and builds the kind on it, as if an object with that `Kind` and those
properties had come from a scene. The entity keeps the properties, so property rules
apply too. With no such kind the entity is there with an [`UnknownKind`](#unknownkind).

```rust
let guard = commands.spawn_kind("Guard", Transform::from_xyz(4.0, 0.0, 2.0),
    Properties::default().with("Speed", 3.0));
```

### `Model`

Component `Model(pub String)`: loads a prop or character file and spawns it as the
entity's child, when the component is added. `Model::prop("Lamp")` is
`props/PROP_Lamp.scn`, `Model::character("Guard")` is `characters/CH_Guard.scn`,
`Model::collection("CH_Guard")` takes the whole name and gives an `Option<Model>`
(`None` for a name that starts with neither `PROP_` nor `CH_`). A kind's `setup` inserts it to
give an empty its figure; it is also a [`FromProperty`](#fromproperty), for a `Model`
property in Blender. The file is loaded the first time and shared after that (have it
loaded beforehand: `levels.switch_to("Yard").with_prop("Lamp")` for a prop,
`scenes.load("characters/CH_Guard.scn", ..)` for a character). The spawned
scene gets a [`Ready`](#ready) of its own, with the entity as its root, and the entity
gets the scene's [`AnimationPlayer`](#animationplayer): a character's bones and
animations work as when it is spawned any other way. If the entity has
[`Properties`](#properties), those the scene's root also has are that copy's values
([Copies](workflow/copies-and-rules.md#copies-made-in-code-and-props-that-arrive-later)).
A file that cannot be loaded prints a line and leaves the entity as it was.

### `Field`

One parameter of a kind or a property rule: a name, a type and a default, made with
`const` functions so that a kind's `FIELDS` is a constant. Guide:
[Fields and their types](workflow/fields.md), with a page for each type.

| Constructor | Type | Read with |
|---|---|---|
| `Field::number(name, default: f32)` | a number | `fields.number` |
| `Field::whole(name, default: i32)` | a whole number | `fields.whole` |
| `Field::switch(name, default: bool)` | on or off | `fields.switch` |
| `Field::text(name, default)`, `Field::multiline(name, default)` | text | `fields.text` |
| `Field::choice(name, names: &[&str], default: &str)` | one of the names | `fields.choice` → its index |
| `Field::flags(name, names: &[&str], default: u32)` | any of the names, as bits | `fields.flags` |
| `Field::color(name, default: Color)`, `Field::color_alpha(name, default: Color, alpha: u8)` | a colour | `fields.color`, `fields.color_alpha` |
| `Field::vector2(name, [f32; 2])`, `Field::vector3(name, [f32; 3])`, `Field::direction(name, [f32; 3])` | numbers | `fields.vector2`, `fields.vector3` |
| `Field::angle(name, default_degrees: f32)` | an angle, stored in radians | `fields.number` → radians |
| `Field::object(name)`, `Field::objects(name)`, `Field::mesh(name)` | another object of the scene | `fields.entity`, `fields.entities` |
| `Field::asset(name, what: Asset, default: &str)` | the name of something loaded ([`Asset`](#asset)) | `fields.text` |
| `Field::marker(name)` | a property that counts by being there | `fields.is_set` |

Notes, each returning the field: `.list()` (several values, with commas),
`.about(text)`, `.range(min, max)`, `.step(step)`, `.unit(Unit)`, `.group(heading)`,
`.renamed_from(old_name)`, `.companion_of(main_property)`, `.on(what_kind_of_object)`.
All but `.list()` are for the tools: they are compiled only with the `describe`
feature and do nothing in a game. `name()` gives the field's name.

### `FieldType`

Enum: what a [`Field`](#field) holds. `Number`, `Whole`, `Switch`, `Text`,
`Multiline`, `Choice`, `Flags`, `Color`, `ColorAlpha`, `Vector2`, `Vector3`, `Angle`,
`Direction`, `Object`, `Mesh`, `Asset(Asset)`, `Marker`. A game rarely names it: the
constructors of `Field` set it.

### `Unit`

Enum for `Field::unit`: how the tools show a number. `None`, `Metres`, `Seconds`,
`MetresPerSecond`, `Degrees` and `DegreesPerSecond` (shown in degrees, stored in
radians), `Percent` (shown 0 % to 100 %, stored 0 to 1).

### `Asset`

Enum for `Field::asset`: what the field names, so that the Blender add-on's picker
lists only what fits. `Prop`, `Character`, `Scene` (either, with its prefix), `Level`,
`Texture`, `Sound`, `Music`, `Animation`, `SpawnPoint`, `Kind`. The value is text in
every case. Guide: [A reference to an asset](workflow/fields.md#a-reference-to-an-asset).

### `Fields`

What a kind's `setup` reads its parameters from. Each reader gives the object's own
value if it has one, otherwise the copy's prop root's, the game-wide value
(`app.property_default`), or the field's default
([where a value comes from](workflow/copies-and-rules.md#where-a-value-comes-from)).

| Method | Gives |
|---|---|
| `number(name) -> f32`, `whole(name) -> i32`, `switch(name) -> bool` | A number (an angle in radians), a whole number, on or off |
| `text(name) -> &str`, `list(name) -> impl Iterator<Item = &str>` | Text; the items of a list |
| `choice(name) -> usize`, `flags(name) -> u32` | The chosen name's index; the bits |
| `color(name) -> Color`, `color_alpha(name) -> (Color, u8)` | A colour |
| `vector2(name) -> Vec2`, `vector3(name) -> Vec3` | Numbers |
| `entity(name) -> Option<Entity>`, `entities(name) -> Vec<Entity>` | The entities of the objects of the same scene the field names |
| `is_set(name) -> bool` | Whether the object (or its prop) has the property at all |
| `properties() -> &Properties` | Every custom property of the object |

A name that is not one of the kind's `FIELDS` gives 0, `false`, empty text or `None`.

### `KindInfo`

How a kind is described to the tools ([`Kind::info`](#kind), or
`app.describe_kind(..)` for a kind made with `app.kind`): `KindInfo::new(name)` and
then `.about(text)`, `.group(heading)` (in the add-on's Add menu),
`.shape(KindShape, size)` (how an empty of the kind is drawn in Blender),
`.color(Color)` (its label and viewport colour), `.model("CH_Guard")` (a collection it
looks like: **Add → bevy-ps2** places a copy of it). Everything but the name is
compiled only with the `describe` feature.

### `KindShape`

Enum for `KindInfo::shape`: Blender's empty shapes. `PlainAxes`, `Arrows`,
`SingleArrow`, `Circle`, `Cube`, `Sphere`, `Cone`.

### `Ready`

Message `Ready { root: Entity, scene: SceneId }`: a spawned scene is set up. Every
object under `root` has its components and its kind, and references to other objects
are found. Sent for a copy of a prop before the scene it stands in, and for a level
before its [`LevelLoaded`](#levelloaded). Only in a game that registers a kind or a
property rule. Guide: [The order things happen in](workflow/kinds.md#the-order-things-happen-in).

```rust
fn wire(mut ready: MessageReader<Ready>, levels: Res<Levels>) {
    for ready in ready.read() {
        if Some(ready.root) == levels.root() { /* the level and its copies are complete */ }
    }
}
```

### `SceneReady`

Component on the root of a scene from the moment its [`Ready`](#ready) is sent:
`Query<Entity, Added<SceneReady>>` finds the scenes that became ready this frame
without reading the message.

### `Spawner`

Component: makes objects of a kind where it stands, over time. From Blender: the
property `Spawner` with `SpawnCount`, `SpawnEvery`, `SpawnMaxAlive`, `SpawnScatter`,
`SpawnRespawn`, in a game with `app.property::<Spawner>("Spawner")`; the object's other
properties are handed to each one made. Guide: [Spawners and bots](workflow/spawners.md).

| Field | Default (`Spawner::new(kind)`) | |
|---|---|---|
| `kind: String` | | The kind it makes |
| `count: u32` | 1 | How many in all; 0 for no end |
| `every: f32` | 0 | Seconds between two; 0: one a frame |
| `max_alive: u32` | 0 | How many at once; 0 for no limit |
| `radius: f32` | 0 | They appear within this many metres |
| `respawn: bool` | false | Whether one that is gone is made again |
| `made: u32`, `gone: u32` | 0 | Counted by the engine |

`alive() -> &[Entity]`: the ones still there. `finished()`: it has made its count and
does not respawn. What it makes is a sibling of the spawner and carries
[`SpawnedBy`](#spawnedby). A spawner whose kind is not registered makes nothing and
gets an [`UnknownKind`](#unknownkind) itself, with one printed line. One job, on the plugin's list from the first `Spawner`.

```rust
commands.spawn((
    Spawner { count: 6, every: 2.0, max_alive: 3, radius: 4.0, ..Spawner::new("Guard") },
    Transform::from_xyz(10.0, 0.0, -4.0),
));
```

### `SpawnedBy`

Component `SpawnedBy(pub Entity)`: on what a [`Spawner`](#spawner) made, with the
spawner's entity.

### `Spawned`

Message `Spawned { spawner, entity, number }`: a [`Spawner`](#spawner) made one;
`number` is 1 for its first.

### `SpawnedGone`

Message `SpawnedGone { spawner, entity }`: one that a [`Spawner`](#spawner) made was
despawned. The entity is no longer there.

## Sound

Described with more room in [Sound and music](audio.md).

### `Audio`

Resource. Plays sounds through a mixer with 8 voices, and music from a file.

Guide: [Sound and music: Voices: changing a sound while it plays](audio.md#voices-changing-a-sound-while-it-plays).

| Method | |
|---|---|
| `add(Sound) -> SoundId` | Stores a sound for playing later |
| `load_wav(name) -> Option<SoundId>` | Loads one of the game's `.wav` files whole |
| `play(sound, volume) -> Option<Voice>` | Plays it once at `volume` (0..=255) |
| `play_looped(sound, volume) -> Option<Voice>` | Plays it over and over until stopped |
| `play_with(sound, Playback) -> Option<Voice>` | Plays it with everything said: group, pan, priority, fade in, looped |
| `set_volume(voice, volume)`, `set_pitch(voice, per_mille)`, `stop(voice)`, `is_playing(voice)` | Change or stop one playback. Pitch 1000 is as recorded, 2000 an octave higher, 500 one lower (50 to 8000). `is_playing` takes `&mut self` too: a system that only asks still needs `ResMut<Audio>` |
| `set_pan(voice, pan)` | −127 left speaker only, 0 the middle, 127 right only |
| `fade_out(voice, millis)`, `fade_in(voice, millis)` | Dies away, then stops and frees its voice; rises from silence (a sound that is already playing drops to silence first). A fade is ten minutes at most |
| `stop_all()`, `playing() -> usize` | Stops every voice (not the music); how many voices are busy |
| `volumes() -> Volumes`, `set_volumes(Volumes)` | The volume controls: master, music, effects, voice |
| `play_music(name, repeat) -> Result<(), MusicError>` | Starts music from a file, replacing any already playing |
| `crossfade_music(name, repeat, millis) -> Result<(), MusicError>` | Starts music fading in while the music playing fades out (two files are read meanwhile) |
| `fade_out_music(millis)`, `music_fading() -> bool` | Lets the music die away; true while music is still on its way out |
| `stop_music()`, `set_music_volume(volume)`, `music_seconds() -> Option<f32>` | `set_music_volume` (0 to 255) speaks only to the piece playing at that moment: with no music it does nothing, and each new piece starts at 255 again. For a setting that lasts, use `Volumes::music` |
| `peak() -> i16` | The loudest sample of the last frame's mix, 0 to 32767 |
| `levels() -> (i16, i16)` | The same for the left and the right speaker (equal unless a sound is panned) |
| `available() -> bool` | False if the console's sound driver could not be loaded: the game then runs silent |

```rust
fn setup(mut audio: ResMut<Audio>) {
    let ping = audio.add(Sound::tone(880, 120, 200));
    audio.play(ping, 255);
    let _ = audio.play_music("theme.wav", true);
}
```

### `Sound`

A short recording in memory: 16-bit, mono, 24,000 samples a second (`samples: Vec<i16>`).

Guide: [Sound and music](audio.md).

| Constructor | |
|---|---|
| `Sound::tone(frequency, millis, volume)` | A steady tone with a short fade at both ends |
| `Sound::noise(millis, volume)` | A burst of noise that dies away: a thud, a crash |
| `Sound::from_wav(&bytes)` | From a WAV file: uncompressed, 8 or 16 bits, mono or stereo, any rate |

### `SoundId`

Names a sound added to [`Audio`](#audio). `Copy`.

Guide: [Sound and music: Sounds made in code](audio.md#sounds-made-in-code).

### `Voice`

One playback in progress, returned by `play` and `play_looped`: use it to change or
stop that playback. `Copy`. Once the sound has ended the voice does nothing.

Guide: [Sound and music: Voices: changing a sound while it plays](audio.md#voices-changing-a-sound-while-it-plays).

### `MusicError`

Why music did not start: `File` (the file could not be opened) or `Format` (not a WAV
with 16-bit mono samples at 24,000 a second).

Guide: [Sound and music: Music from a file](audio/music.md#music-from-a-file).

### `Group`

Which volume control a sound obeys: `Group::Effects` (the default), `Group::Music`
(the music stream is in it) or `Group::Voice` (speech).

Guide: [Sound and music: Volume controls: master, music, effects, voice](audio/volumes-and-places.md#volume-controls-master-music-effects-voice).

### `Volumes`

The volume controls, each 0 (silent) to 255 (full): four plain numbers for an options
menu and a save. `Volumes::FULL` (the default) is everything at 255.

Guide: [Sound and music: Volume controls: master, music, effects, voice](audio/volumes-and-places.md#volume-controls-master-music-effects-voice).

| Field | |
|---|---|
| `master` | Applies to everything |
| `music`, `effects`, `voice` | One per [`Group`](#group) |

```rust
let mut volumes = audio.volumes();
volumes.effects = 180;
audio.set_volumes(volumes);
```

`of(group)` and `set(group, volume)` reach a control by its group;
`apply(group, volume)` is what is left of a volume after the group's control and the
master.

### `Playback`

How to start a sound, for `Audio::play_with`. `Playback::default()` is a plain `play`
at full volume; name what differs.

Guide: [Sound and music: Everything `Playback` says](audio/volumes-and-places.md#everything-playback-says).

| Field | | Default |
|---|---|---|
| `volume` | 0 to 255 | 255 |
| `looped` | Repeats until stopped | `false` |
| `group` | Its [`Group`](#group) | `Effects` |
| `pan` | −127 (left only) to 127 (right only) | 0 |
| `priority` | With all voices busy, a new sound only replaces one whose priority is not higher | 0 |
| `fade_in` | Milliseconds to rise from silence | 0 |

```rust
audio.play_with(sounds.line, Playback { group: Group::Voice, priority: 1, ..Default::default() });
```

### `SoundEmitter`

Component, on an entity with a `Transform`: a sound that comes from that place, louder
the nearer the listener is and from the side it is on. See
[Sounds in the world](audio/volumes-and-places.md#sounds-placed-in-the-world).

| Field | |
|---|---|
| `sound` | The `SoundId` |
| `volume` | How loud right at the listener, 0 to 255 |
| `range` | The distance at which it is no longer heard; loudness falls in a straight line to there |
| `looped` | Repeats while the entity has the component and is in range |
| `group` | Its [`Group`](#group) |

`SoundEmitter::new(sound, range)` plays once, `SoundEmitter::looped(sound, range)`
repeats; `.with_volume(v)` and `.with_group(g)` set the rest. `voice()` is the voice it
plays on now, `finished()` is true once a sound that is not looped has played.

A sound that is not looped plays, and holds a voice, from when it is added, in range or
not; if no voice is free then, it is marked finished without having played. A looped
one gives its voice back out of range and takes one again in range. The distance is
measured in all three directions, so in a 2D game z counts as well. Removing the
component, or despawning the entity, fades the sound out over 20 milliseconds rather
than cutting it.

```rust
commands.spawn((SoundEmitter::looped(sounds.fire, 25.0), Transform::from_xyz(3.0, 0.0, -8.0)));
```

### `SoundListener`

Component: marks the entity that hears the emitters (its place, and its +x as the
right speaker). Without one the first `Camera3d` listens, and in a game with neither,
the world's point (0, 0, 0), facing along −z. In a 2D game that is the middle of the
screen only while the [`Camera2d`](#camera2d) is at (0, 0).

Guide: [Sound and music](audio.md).

## Input

Described with more room, step by step, in [Input](input.md). Buttons and sticks are
read from Bevy's own `Gamepad`; the types here are what goes beyond one controller.

### `Port`

Component on every `Gamepad` entity the plugin makes: which socket the controller is
in. `Port::ONE` and `Port::TWO`, as the console numbers them; the number inside
(`Port(0)`, `Port(1)`) counts from 0. Also how a player is named to
[`Controllers`](#controllers) and [`Actions`](#actions).

Guide: [Input: Games that play by themselves](input/more.md#games-that-play-by-themselves).

```rust
fn read(gamepads: Query<(&Gamepad, &Port)>) {
    for (gamepad, port) in &gamepads {
        if *port == Port::TWO && gamepad.just_pressed(GamepadButton::Start) { /* player 2 joins */ }
    }
}
```

### `Controllers`

Resource: settings for the two ports, and recordings.

| Method | |
|---|---|
| `set_dead_zone(port, zone)`, `dead_zone(port)` | The [`DeadZone`](#deadzone) of that port's sticks; kept while the controller is out |
| `enable_pressure()` | Asks both controllers for button pressures (a DualShock 2 has them): `Gamepad::get(button)` then runs from just above 0 to 1 for a button that is down. Otherwise it is 1 |
| `play(port, recording)` | Plays a [`Recording`](#recording) in place of that port's controller, from the next frame until it ends |
| `playing(port) -> bool`, `stop_playing(port)` | |
| `record(port, frames)` | Starts recording that port's controller, with room for `frames` frames (10 bytes each, taken now) |
| `stop_recording(port) -> Option<Recording>` | Ends it and hands it over |
| `rumble(port) -> (bool, u8)` | What the motors were last asked to do: small motor on, large motor's strength (0 to 255) |

```rust
fn setup(mut controllers: ResMut<Controllers>) {
    controllers.set_dead_zone(Port::ONE, DeadZone::new(0.2, 0.95));
    controllers.play(Port::ONE, Recording::new().stick(1.0, 0.0, 30).hold(GamepadButton::South, 1));
}
```

Rumble itself is Bevy's `GamepadRumbleRequest` (see [Input](input/more.md#rumble)):
`strong_motor` is the large motor, `weak_motor` above 0 switches the small one on.

### `DeadZone`

How much of a stick's travel counts as "not touched" and as "all the way".

Guide: [Input: A dead zone for the sticks](input.md#a-dead-zone-for-the-sticks).

| Field | |
|---|---|
| `inner` | Up to this distance from the centre (0 to 1) the stick reads (0, 0) |
| `outer` | From this distance on it reads as pushed all the way (length 1) |

`DeadZone::new(inner, outer)`; `DeadZone::NONE` (the start) reports sticks as the
controller sends them. `apply(stick) -> Vec2` is the calculation, for a game that wants
it for something else. Measured on the stick as a whole, not per axis.

### `Actions`

Resource: the action map of both players. A game binds its [`Action`](#action)s to
[`Binding`](#binding)s once and reads actions instead of buttons.

Guide: [Input: An action map](input/more.md#an-action-map).

| Method | |
|---|---|
| `bind(action, binding) -> bool` | Adds a binding for both players. False if the action is full for one of them |
| `player(port) -> &ActionMap` | That player's actions and bindings, see [`ActionMap`](#actionmap) |
| `player_mut(port) -> &mut ActionMap` | For changing one player's bindings |
| `Actions::MAX_ACTIONS` (16), `Actions::MAX_BINDINGS` (4) | Actions a game can have; bindings per action and player |

```rust
const JUMP: Action = Action(0);
const MOVE: Action = Action(1);

fn setup(mut actions: ResMut<Actions>) {
    actions.bind(JUMP, Binding::Button(GamepadButton::South));
    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
}

fn play(actions: Res<Actions>) {
    let player = actions.player(Port::ONE);
    if player.just_pressed(JUMP) { /* … */ }
    let walk = player.axis(MOVE);
}
```

### `ActionMap`

One player's bindings and what they say this frame; from `Actions::player`.

Guide: [Input](input.md).

| Method | |
|---|---|
| `pressed(action)`, `just_pressed(action)`, `just_released(action)` | Held; went down this frame; came up this frame |
| `value(action) -> f32` | The action as one number; of several bindings the one furthest from 0 |
| `axis(action) -> Vec2` | The action as a direction, length up to 1, up and right positive; of several bindings the one pushed furthest |
| `bind(action, binding) -> bool` | Adds a binding beside the ones there. False if the action already has four |
| `unbind(action, binding)`, `clear(action)` | Takes one away; takes all away |
| `rebind(action, binding)` | Makes this the action's only binding: what an options screen does |
| `bindings(action)` | Iterates over the action's bindings |
| `update(Option<&Gamepad>)` | Works the actions out from a controller. The plugin calls it once a frame; a program without the plugin can call it itself |

### `Action`

One thing a player can do, by number: `const JUMP: Action = Action(0);`. 0 to 15. A
number above 15 is not refused: it is treated as 15, so two such actions share their
bindings.

Guide: [Input](input.md).

### `Binding`

What on a controller an action is bound to.

Guide: [Input](input.md).

| Variant | `pressed` | `value` | `axis` |
|---|---|---|---|
| `Button(GamepadButton)` | the button is down | 1, or the pressure on it | (value, 0) |
| `Pair(negative, positive)` | one of the two buttons is down | −1, 0 or 1 | (value, 0) |
| `Axis(GamepadAxis)` | pushed at least half way, either way | −1 to 1 | (value, 0) |
| `Positive(GamepadAxis)`, `Negative(GamepadAxis)` | pushed at least half way that way | 0 to 1 | (value, 0) |
| `LeftStick`, `RightStick`, `Dpad` | pushed at least half way | how far, 0 to 1 | the direction |

### `PlayerInput`

Component: `PlayerInput(port)`, the controller port that drives this entity. It brings
an [`ActionState`](#actionstate) with it, which the engine fills every frame, before
`Update`, from that port's part of the action map ([`Actions::player`](#actions)),
with that player's own bindings. Guide:
[Input as a component](input/more.md#input-as-a-component-actionstate); `examples/actors`.

```rust
commands.spawn((Hero, PlayerInput(Port::ONE)));
commands.entity(hero).remove::<PlayerInput>();          // every action is let go
commands.entity(hero).insert(PlayerInput(Port::TWO));   // handed to the other player
```

It can be added, changed and removed while the game runs, and several entities may
have the same port. When it is removed every action is let go from the next frame
(what was held is `just_released` once); the `ActionState` stays, for the game to
write.

From Blender: `app.property::<PlayerInput>("Player")` makes one from the property `Player`, 1 or 2.

### `ActionState`

Component: an entity's actions this frame. With a [`PlayerInput`](#playerinput) beside
it the engine fills it from the port; without one the game writes it (a guard, a
demo). Worked out at the start of every frame, in `PreUpdate`, after the action map.

| Read | |
|---|---|
| `pressed(action)`, `just_pressed(action)`, `just_released(action)` | Held; went down this frame; came up this frame |
| `value(action) -> f32` | The action as one number, as on [`ActionMap`](#actionmap) |
| `axis(action) -> Vec2` | The action as a direction, length up to 1, up and right positive |
| `held(action) -> f32` | Seconds it has been down: 0 in the frame it goes down, growing by each frame's time. In the frame it comes up it is how long it was held in all; then 0 |
| `pressed_within(action, seconds) -> bool` | It went down in this frame or within the `seconds` before, held since or not, and the press has not been consumed: a buffered press. With 0.0 it is `just_pressed` |
| `consume(action)` | Uses the last press up: `pressed_within` is false until the action goes down again |

| Write (for an entity without a `PlayerInput`) | |
|---|---|
| `press(action)`, `release(action)`, `set_pressed(action, down)` | Down with the value 1, until released |
| `tap(action)` | Down for one frame, then up by itself: one `just_pressed`, one `just_released` |
| `set_axis(action, Vec2)` | A direction, as a stick: longer than 1 counts as 1; pressed from half way |
| `set_value(action, f32)` | One number, kept between −1 and 1; pressed from half way either way |
| `release_all()` | Every action up |
| `read(&ActionMap)` | Asks for every action as a map has it: what the engine does for a `PlayerInput` |
| `step(seconds)` | A frame begins: what was written becomes what is, and the times move on. The engine calls it once a frame for every `ActionState`; for a state that is not a component |

What is written counts from the start of the next frame and stays until written
again. On an entity with a `PlayerInput` the port's reading replaces it.

```rust
fn act(mut everyone: Query<(&mut ActionState, &mut Fighter)>) {
    for (mut actions, mut fighter) in &mut everyone {
        if fighter.can_attack() && actions.pressed_within(ATTACK, 0.2) {
            actions.consume(ATTACK);
            fighter.swing();
        }
        if actions.just_released(FIRE) {
            fighter.shoot((actions.held(FIRE) / 1.5).min(1.0));
        }
    }
}

fn guard(mut guards: Query<&mut ActionState, With<Guard>>) {
    for mut actions in &mut guards {
        actions.set_axis(MOVE, Vec2::X);
        actions.tap(JUMP);
    }
}
```

`ActionState::default()` has everything up and no press remembered. It holds
`Actions::MAX_ACTIONS` (16) actions in about half a kilobyte and allocates nothing. It
is rewritten every frame, so `Changed<ActionState>` says nothing. A game without the
component has none of this code.

### `MoveFromAction`

Component: writes the entity's [`MoveIntent`](#moveintent) from its
[`ActionState`](#actionstate) every frame, after `Update` and before the engine walks
the characters. It brings both with it (and the intent a
[`Character`](#character)): a character that walks by its actions with no system of
the game's.

| Field | Set with | |
|---|---|---|
| `stick: Action` | `MoveFromAction::new(stick)` | Its `axis` becomes the intent's `wish` |
| `run: Option<Action>` | `.run(action)` | Held: `run`. `None`: never |
| `jump: Option<Action>` | `.jump(action)` | Pressed with the feet on the ground: `jump` |
| `crouch: Option<Action>` | `.crouch(action)` | Held: `crouch`. `None`: never |
| `jump_buffer: f32` | `.buffer(seconds)` | A jump pressed in the air up to this long before landing is made on landing. 0.0 unless set |

```rust
commands.spawn((
    PlayerInput(Port::ONE),
    MoveFromAction::new(MOVE).run(RUN).jump(JUMP).crouch(CROUCH).buffer(0.15),
    MoveIntent::default().speeds(3.5, 6.0, 2.0),   // optional: your own speeds
    FaceMovement::default(),
));
```

One press makes one jump (the press is consumed). `wish`, `run` and `crouch` are set
every frame and `jump` when one is due, so a game system that writes them too is
overruled; the speeds are never touched. The intent is written only when it is
different, so `Changed<MoveIntent>` still means something.

### `Recording`

What one controller did, frame by frame: written in code, taken from a controller
(`Controllers::record`) or read from a file, and played with `Controllers::play`.

Guide: [Input: Games that play by themselves](input/more.md#games-that-play-by-themselves).

| Method | |
|---|---|
| `Recording::new()` | Empty; grows as steps are added |
| `wait(frames)` | Then: nothing touched |
| `hold(button, frames)`, `hold_all(&[buttons], frames)` | Then: these buttons down |
| `stick(x, y, frames)` | Then: the left stick there (−1 to 1, up and right positive) |
| `state(left, right, &[buttons], frames)` | Then: both sticks and buttons at once |
| `unplugged(frames)` | Then: no controller in the port |
| `frames() -> u32`, `is_empty()` | How long it is |
| `to_bytes() -> Vec<u8>`, `Recording::from_bytes(&bytes)` | For a file: 8 bytes, then 9 for every change of state |
| `save(path)`, `Recording::load(path)` | Through `ps2_rt::fs` (`host:demo.pad`). A web page cannot write |
| `Recording::with_capacity(entries)` | Empty, with room for that many changes of state and never more |

```rust
let script = Recording::new().wait(10).stick(0.0, 1.0, 25).hold(GamepadButton::South, 1);
controllers.play(Port::ONE, script);
```

Button pressures are not recorded: a played-back button reads 1.

### `RecordingError`

`NotARecording` (the bytes are something else, or from a version this engine does not
know), `Truncated` (they stop in the middle of an entry), or `File(code)` (the file
could not be read or written).

Guide: [Input](input.md).

### `self_play`

`bevy_ps2::self_play() -> bool`: may the game play by itself (start its script, its
recording, its checks)? True on the console and under every test runner; false in the
PC's window and on the web page, where a person plays, until the player presses F1 or
**Play by itself**, which starts the game again with it true. The switch does not
change while a game runs. See [Input](input/more.md#games-that-play-by-themselves).

```rust
app.add_systems(Startup, start_demo.run_if(bevy_ps2::self_play));
```

### `self_play_asked`

`bevy_ps2::self_play_asked() -> bool`: true only after the player pressed F1 or **Play
by itself**. For a game that otherwise hands the controller to a player it sees plugged
in (`examples/gleamway`): in the window and on the page the keyboard always counts as
plugged in, and a player who asked to watch should still get the show.

Guide: [Input: Games that play by themselves](input/more.md#games-that-play-by-themselves).

## Saves

Described step by step in [Saves](saves.md). Storing and loading by name has run on a
console, and so has the rest (`examples/slots`, with a real memory card).

### `Saves`

Resource, inserted by the game: `Saves::new(game_id, title)`. `game_id` is the disc's
ID (`SLUS_990.21`), which names the save folder; `title` is what the console's browser
shows: up to 32 letters, digits, spaces and the marks `-` `.` `:` `!` `?`. Any other
character is shown as a space.

Guide: [Saves: The game ID and the title](saves.md#a-save-by-name).

| Method | |
|---|---|
| `store(name, &bytes) -> Result<(), SaveError>` | Writes a save, replacing one of the same name. Looks at the card first: `NoCard`, `NotFormatted` or `CardFull` come back before anything is written. The game stands still meanwhile |
| `in_two_copies()` | With `Saves::new(..)`: keeps every save in two files, so that a write cut short leaves the save before it. Older plain saves still load. Names of up to 29 letters |
| `store_in_background(name, bytes) -> Result<(), SaveError>` | The same while the game goes on, moved along once a frame by [`BackgroundSavesPlugin`](#backgroundsavesplugin). Only `BadName` comes back at once; the rest is told in a [`SaveWritten`](#savewritten) |
| `store_slot_in_background(slot, summary, stamp, &bytes)` | `store_slot` in the background |
| `writing() -> bool` | Whether a save is on its way in the background: show the notice while it is |
| `finish()` | Waits until all of them are written; the game stands still meanwhile |
| `load(name) -> Result<Vec<u8>, SaveError>` | Reads it back. While a save of that name is on its way, what is being written |
| `exists(name) -> bool` | |
| `delete(name) -> Result<(), SaveError>` | Removes it; `NotFound` if there is none |
| `list() -> Vec<String>` | The names of the game's saves, in alphabetical order |
| `store_data(name, &value)` / `load_data::<T>(name)` | The same for a type that is [`SaveData`](#savedata): with a tag, a version and a checksum. `Damaged` for anything that is not a whole save of that type |
| `store_slot(slot, summary, stamp, &bytes)` | Writes a numbered slot (from 0), with a line for the list and a number that only grows (seconds played) |
| `load_slot(slot) -> Result<Vec<u8>, SaveError>` | The bytes given to `store_slot`; `NotFound` for an empty slot, `Damaged` for a broken one |
| `delete_slot(slot)` | Empties it |
| `slot(slot) -> Slot`, `slots(count) -> Vec<Slot>` | What is in one slot, or in the first `count`: see [`Slot`](#slot). Reads each slot whole: once per screen, not per frame |
| `newest_slot(count) -> Option<u8>` | The slot with the highest stamp, for "continue"; among equal stamps, the highest slot number |
| `free_space() -> Result<u32, SaveError>` | Bytes free on the card (`NoCard`, `NotFormatted`); always 8 MB on a PC and the web |
| `pretend_card(state)` | Report the card as being in this state: `Some(Err(SaveError::NoCard))`, `Some(Ok(2048))` for 2 KB left, `None` for the real card. For trying out messages on a PC. It decides `store` (and so `store_data` and `store_slot`) and `free_space`. It does not hide a save that is really there: `load`, `exists`, `slot` and `delete` try the file first and ask the card only when that fails |

```rust
app.insert_resource(Saves::new("SLUS_990.21", "Launch Counter"));

fn save(mut saves: ResMut<Saves>, progress: Res<Progress>) {
    match saves.store_slot(0, "LEVEL 3", progress.seconds, &progress.to_bytes()) {
        Ok(()) => {}
        Err(error) => println!("{error}"),   // "NO MEMORY CARD IN SLOT 1", and carry on
    }
}
```

### `BackgroundSavesPlugin`

Moves the saves of `Saves::store_in_background` along, once a frame in `PostUpdate`, and
sends a [`SaveWritten`](#savewritten) for each. Without it nothing asked for in the
background is written. An [`Autosave`](#autosave) does not need it.

Guide: [Saves: writing while the game goes on](saves.md#writing-while-the-game-goes-on).

```rust
app.add_plugins(BackgroundSavesPlugin);
```

### `SaveWritten`

Message: `SaveWritten { name, result }`, sent when a save of
`Saves::store_in_background` is on the card or could not be written. `name` is
`slot-0` for slot 0; `result` is what `store` would have given back.

```rust
fn told(mut written: MessageReader<SaveWritten>) {
    for SaveWritten { name, result } in written.read() {
        println!("{name}: {result:?}");
    }
}
```

Guide: [Saves: writing while the game goes on](saves.md#writing-while-the-game-goes-on).

### `SaveError`

| | |
|---|---|
| `NoCard` | No memory card in slot 1, or the folder could not be made or written for a reason that is not known |
| `NotFound` | No save by that name |
| `BadName` | Use up to 31 letters, digits, `-` or `_` |
| `NotFormatted` | The card has never been formatted |
| `CardFull` | The save does not fit in the room that is left; nothing was written |
| `Damaged` | The bytes are not a whole save of the kind asked for: cut short, changed, another kind, or from a newer version of the game |

Guide: [Saves: Step 1: what is in a save](saves.md#typed-saves-and-versions).

It implements `Display` as a short sentence in capitals, which the built-in font can
show: `format!("{error}")`.

### `SaveData`

A trait for a type that is stored as a save: `TAG` (four letters), `VERSION`, and the
fields written and read in the same order. `to_bytes()` and `from_bytes(&bytes)` come
with it.

Guide: [Saves: Step 1: what is in a save](saves.md#typed-saves-and-versions).

```rust
impl SaveData for Progress {
    const TAG: [u8; 4] = *b"PRGS";
    const VERSION: u16 = 2;

    fn write(&self, save: &mut SaveWriter) {
        save.u32(self.level).f32(self.health).u16(self.coins);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Progress {
            level: save.u32()?,
            health: save.f32()?,
            coins: if save.version() >= 2 { save.u16()? } else { 0 },   // new in version 2
        })
    }
}
```

### `SaveWriter`

Builds a save's bytes: `SaveWriter::new(tag, version)`, then `u8`, `u16`, `u32`, `i32`,
`f32`, `bool`, `str` (up to 65535 bytes) and `bytes`, each of which can be chained, then
`finish() -> Vec<u8>`. The result starts with 14 bytes of the engine's: the tag, the
version, the length of the fields and a CRC-32 of all the rest. Numbers are stored low
byte first. Guide: [Saves](saves.md).

```rust
let mut save = SaveWriter::new(*b"GAME", 2);   // four letters of your own, and a version
save.u32(coins).bool(hard).str("Level 3");
let bytes = save.finish();                      // for `Saves::store`
```

### `SaveReader`

Reads them back: `SaveReader::new(&bytes, tag)?` checks the tag, the length and the
checksum; then the same methods in the same order (`u8()`, `u16()`, `u32()`, `i32()`,
`f32()`, `bool()`, `str()`, `bytes()`), each a `Result`. `version()` is the
version the save was written with, `remaining()` the bytes of fields not read yet.
`str()` and `bytes()` return slices of the save. Every failure is
`SaveError::Damaged`; nothing here panics. Guide: [Saves](saves.md).

```rust
fn read(bytes: &[u8]) -> Result<(u32, bool), SaveError> {
    let mut save = SaveReader::new(bytes, *b"GAME")?;
    let coins = save.u32()?;
    // A field added in version 2: older saves do not have it.
    let hard = if save.version() >= 2 { save.bool()? } else { false };
    Ok((coins, hard))
}
```

### `Slot`

What [`Saves::slots`](#saves-1) says about a slot: `Empty`, `Used(SlotInfo)` or
`Damaged` (there is a file, but it is not a whole save).

Guide: [Saves](saves.md).

### `SlotInfo`

| Field | |
|---|---|
| `summary: String` | The line given to `store_slot` |
| `stamp: u32` | The number given to `store_slot`; the highest is the newest |
| `size: u32` | Bytes of the game's own data in the slot |

Guide: [Saves](saves.md).

### `SUMMARY_MAX`

A slot's summary is cut to this many bytes: 64.

Guide: [Saves](saves.md).

### `AutosavePlugin`

Adds [`Autosave`](#autosave), [`Autosaved`](#autosaved) and what moves
[`SaveNotice`](#savenotice). A game that does not add it runs none of it.

Guide: [Saves](saves.md).

### `Autosave`

Resource. Writes saves at moments the game does not choose itself, with the notice on
screen first, and never more often than an interval.

Guide: [Saves: Step 5: an autosave with its notice](saves/slots-settings-autosave.md#an-autosave-with-its-notice).

| Field or method | |
|---|---|
| `lead_frames: u32` | Frames the notice is drawn before the write. 2; 0 counts as 1 |
| `hold_frames: u32` | Frames it stays after the write, counting the frame of the write. 50 |
| `interval_frames: u32` | The fewest frames between two writes. 1500 |
| `background: bool` | Whether the game goes on while the card is written. `false` |
| `Autosave::new(lead, hold, interval)` | With other timings |
| `in_background()` | Sets `background`: `Autosave::default().in_background()` |
| `request(name, bytes)` | Store these bytes under this name when the next write is due. A request replaces one that is still waiting |
| `request_slot(slot, summary, stamp, bytes)` | The same into a slot |
| `showing() -> bool` | Whether the notice belongs on screen now |
| `pending() -> bool` | Whether a request is waiting |
| `last() -> Option<Result<(), SaveError>>` | How the last write went |
| `writes() -> u32` | Writes tried so far |

```rust
app.add_plugins(AutosavePlugin);

fn checkpoint(mut autosave: ResMut<Autosave>, progress: Res<Progress>) {
    autosave.request("progress", progress.to_bytes());
}
```

### `Autosaved`

Message: `Autosaved(Result<(), SaveError>)`, sent when an autosave was written or
could not be.

Guide: [Saves: Step 5: an autosave with its notice](saves/slots-settings-autosave.md#an-autosave-with-its-notice).

### `SaveNotice`

Component beside a [`Text`](#text): `SaveNotice::new("SAVING - DO NOT REMOVE THE MEMORY
CARD")`. The text is these words while [`Autosave::showing`](#autosave) and empty
otherwise. `words` can be changed.

Guide: [Saves: Step 5: an autosave with its notice](saves/slots-settings-autosave.md#an-autosave-with-its-notice).

### `SettingsPlugin`

`SettingsPlugin::<T>::new("settings")` for a resource `T` that is
[`SaveData`](#savedata) and `Default`: reads it from that save before `Startup` (the
defaults stay if there is none), and stores it when it has changed and then stayed the
same for `settle_frames` (25). With `.in_background()` the game goes on while they are
written, and `SettingsFile::pending` stays true until they are. Insert [`Saves`](#saves-1) as well.

Guide: [Saves](saves.md).

```rust
app.add_plugins(SettingsPlugin::<Settings>::new("settings"));

fn louder(mut settings: ResMut<Settings>) {
    settings.music = (settings.music + 10).min(100);   // stored half a second later
}
```

### `SettingsFile`

Resource `SettingsFile<T>`, from the plugin: `loaded` (how reading went at the start;
`Some(Err(SaveError::NotFound))` on a first run), `stored` (how the last write went)
and `pending()` (a change is waiting to be written).

Guide: [Saves: Step 3: settings](saves/slots-settings-autosave.md#settings-that-are-kept).

## Time, tweens and random numbers

Described step by step in [Time, tweens and random numbers](time.md), which also covers
what Bevy itself brings (`Time`, `Timer`, the `FixedUpdate` schedule, delayed
commands). `examples/tweens` uses every type here.

`Delay`, `Cooldown` and `Tween` components are moved on by the plugin once a frame,
after the game's `Update` systems, by `Time::delta()`: stop or slow Bevy's clock
(`Time<Virtual>`) and they stop or slow with it. A negative length counts as 0.

### `Delay`

Component. Counts down once. `Delay::new(seconds)`.

Guide: [Time, tweens and random numbers: Timers](time.md#timers).

| Method | |
|---|---|
| `just_finished() -> bool` | True in the one frame in which the time ran out |
| `finished() -> bool` | True from then on |
| `remaining() -> f32` | Seconds still to wait |
| `fraction() -> f32` | 0 (just started) to 1 (finished) |
| `restart()` | The same wait again |
| `tick(delta: Duration)` | Only for a `Delay` that is not a component (in a resource, inside a component of yours): the plugin does not see those |

```rust
commands.spawn((Bomb, Delay::new(3.0)));

fn explode(bombs: Query<(Entity, &Delay), With<Bomb>>, mut commands: Commands) {
    for (bomb, delay) in &bombs {
        if delay.just_finished() {
            commands.entity(bomb).despawn();
        }
    }
}
```

### `Cooldown`

Component. The wait between two uses of something; ready at first.
`Cooldown::new(seconds)`.

Guide: [Time, tweens and random numbers: Timers](time.md#timers).

| Method | |
|---|---|
| `trigger() -> bool` | Uses it if it is ready: true, and the wait starts. False, and nothing changes, while it is waiting |
| `ready() -> bool` | Asks without using it |
| `remaining() -> f32` | Seconds until it is ready |
| `fraction() -> f32` | 0 (just used) to 1 (ready): a reload bar |
| `reset()` | Ready at once |
| `tick(delta: Duration)` | Only for a `Cooldown` that is not a component |

```rust
fn shoot(mut players: Query<&mut Cooldown, With<Player>>, gamepads: Query<&Gamepad>) {
    let held = gamepads.iter().any(|pad| pad.pressed(GamepadButton::South));
    for mut cooldown in &mut players {
        if held && cooldown.trigger() {
            // at most once every `seconds`, however long the button is held
        }
    }
}
```

### `Tween`

Component, `Tween<K>`: takes a value from one state to another over a time. The kind `K`
says what it changes; an entity can carry one tween of each kind. The kinds are types in
`bevy_ps2::tween`, and each has a constructor:

Guide: [Time, tweens and random numbers: Tweens](time/tweens.md#tweens).

| Constructor | Type | Changes |
|---|---|---|
| `Tween::translate(from: Vec3, to: Vec3, seconds)` | `Tween<Translation>` | `Transform::translation` |
| `Tween::rotate(from: Quat, to: Quat, seconds)` | `Tween<Rotation>` | `Transform::rotation`, the short way round. Shows on 3D meshes only: 2D things are not drawn turned |
| `Tween::scale(from: Vec3, to: Vec3, seconds)` | `Tween<Scale>` | `Transform::scale` |
| `Tween::tint(from: Color, to: Color, seconds)` | `Tween<Tint>` | The colour of a `Quad`, `Text` or `Mesh3d`, the tint of a `Sprite` |
| `Tween::fade(from: u8, to: u8, seconds)` | `Tween<Opacity>` | The opacity of a `Sprite`, or of a `Mesh3d` (which needs `AlphaMode::Blend` to show it) |
| `Tween::value(from: f32, to: f32, seconds)` | `Tween<f32>` | Nothing: a number the game reads with `get()` |

| Method | |
|---|---|
| `.ease(Ease)` | The curve of the step added last; `Ease::Linear` unless set |
| `.then(to, seconds)` | Another step, from where the last ended. At most four steps (`tween::STEPS`); a fifth panics |
| `.wait(seconds)` | Another step that stays where the last ended |
| `.repeat(Repeat)` | What happens at the end |
| `get()` | The value now |
| `just_finished() -> bool` | True in the one `Update` after a tween played once reached its end |
| `finished() -> bool` | True from then on. A tween that repeats never finishes |
| `seconds() -> f32` | The length of all steps together |
| `restart()` | Plays it again from the start |
| `tick(seconds: f32)` | Only for a tween that is not a component: moves it on and returns the value. The first call gives the start |

```rust
// Slide in with a small overshoot, stay a second, drop out; fade in meanwhile.
commands.spawn((
    Sprite::new(logo, Vec2::splat(64.0)),
    Tween::translate(Vec3::new(-400.0, 0.0, 0.0), Vec3::ZERO, 0.5)
        .ease(Ease::BackOut)
        .wait(1.0)
        .then(Vec3::new(0.0, -300.0, 0.0), 0.4)
        .ease(Ease::QuadraticIn),
    Tween::fade(0, 255, 0.5),
));
```

A tween only changes a component that is there. `Tween::translate`, `rotate` and
`scale` need a `Transform` on the entity, and do not add one: a bare entity with only
the tween is not moved. `tint` and `fade` likewise need the thing they colour.

A tween is a fixed size (four steps) and allocates nothing. While it runs it writes its
value every frame, over anything a system of the game wrote to the same field. Also in
`bevy_ps2::tween`: `ease_at(Ease, t) -> f32`, a curve's height at `t` without a tween,
and the trait `Tweened`, which the kinds implement.

### `Ease`

The shape of a tween's way from start to end: Bevy's `bevy_curve::EaseFunction` under a
shorter name. `Linear`; `QuadraticIn`, `QuadraticOut`, `QuadraticInOut`; the same three
of `Cubic`, `Back` (swings a little outside), `Bounce` and `Elastic`; and Bevy's others
(`Sine`, `Quartic`, `Quintic`, `Circular`, `Exponential`, `SmoothStep`, `Steps`). `In`
starts slowly, `Out` ends slowly, `InOut` does both. There is a table in
[the guide](time/tweens.md#tweens), and `examples/tweens` shows sixteen of them moving.

### `Repeat`

What a [`Tween`](#tween) or a [`SpriteAnimation`](#spriteanimation) does at its end (a
sprite animation loops unless told otherwise; see its table). For a tween: `Once` (stops, and reports `finished`; the
default), `Loop` (starts again from the beginning, for ever) or `PingPong` (runs back
the way it came, then forwards again, for ever).

Guide: [Time, tweens and random numbers: Tweens](time/tweens.md#tweens).

### `Rng`

Resource, added by the plugin: a seeded random number generator whose numbers are the
same on the console, on a PC and on the web. It always starts from `Rng::SEED`, so a
game that never calls `seed` plays out the same way in every run. `Rng::new(seed)`
makes another one, to keep in a resource or component of your own.

Guide: [Time, tweens and random numbers: Random numbers](time/tweens.md#random-numbers-that-repeat).

| Method | |
|---|---|
| `next_u32() -> u32` | Any `u32` but 0 |
| `next_f32() -> f32` | 0 up to, not including, 1 |
| `below(count: u32) -> u32` | 0 up to, not including, `count`; 0 when `count` is 0 |
| `range(low: f32, high: f32) -> f32` | `low` up to, not including, `high` |
| `chance(probability: f32) -> bool` | True that often |
| `choose(&[T]) -> Option<&T>` | One element; `None` from an empty slice |
| `shuffle(&mut [T])` | A random order |
| `seed(seed: u32)` | Starts again from that seed (0 counts as `Rng::SEED`) |

```rust
fn scatter(mut rng: ResMut<Rng>, mut commands: Commands) {
    for _ in 0..12 {
        let at = Vec2::new(rng.range(-300.0, 300.0), rng.range(-200.0, 200.0));
        commands.spawn((Quad { size: Vec2::splat(6.0), color: GOLD }, Transform::from_xyz(at.x, at.y, 0.0)));
    }
}
```

The algorithm is xorshift32 (shifts 13, 17, 5; a period of 2^32 - 1): good enough for
games, not for secrets. The whole-number methods and `next_f32` give exactly the same
on every platform; `range` does float arithmetic, which can differ in the last bit on
the console.

## Menus and HUDs

Described step by step in [Menus, HUDs and screens](ui.md). `examples/screens` uses every type
here.

### `UiPlugin`

The plugin for everything in this group; `Ps2Plugin` does not include it, so that a
game without menus does not carry the code.

Guide: [Menus, HUDs and screens: Add the plugin](ui.md#adding-the-plugin).

```rust
App::new().add_plugins((Ps2Plugin, UiPlugin))
```

It adds the resources [`UiInput`](#uiinput), [`SafeArea`](#safearea) and
[`Fade`](#fade), the messages below, and its systems: the controller is read and menus,
text boxes and the fade move on in `PreUpdate` (so their messages are there for the
game's `Update`); text, panels, bars and anchors are set in `PostUpdate`, before
transforms are passed down. Menus, text boxes and the fade run on `Time<Real>`: they
work while `Time<Virtual>` is paused.

### `UiInput`

Resource. Which buttons work menus and text boxes.

Guide: [Menus, HUDs and screens: A menu](ui.md#menus).

| Field | |
|---|---|
| `port: Port` | Whose controller; `Port::ONE` |
| `confirm: GamepadButton` | `South` (✕) |
| `back: GamepadButton` | `North` (△) |
| `also_back: Option<GamepadButton>` | A second button for back; `Some(East)` (○) |
| `actions: Option<UiActions>` | Read these actions instead of the three fields above, the d-pad and the stick |
| `repeat_delay: f32` | Seconds a direction is held before it repeats; 0.4. 0 = never |
| `repeat_every: f32` | Seconds between repeats; 0.12 |

Directions come from the d-pad and the left stick (pushed at least half way).

### `UiActions`

`UiActions { navigate, confirm, back }`: three [`Action`](#action)s for
[`UiInput::actions`](#uiinput). Bind `navigate` to `Binding::Dpad` and
`Binding::LeftStick`; the game can rebind all three like its other actions.

Guide: [Menus, HUDs and screens](ui.md).

```rust
input.actions = Some(UiActions { navigate: Action(10), confirm: Action(11), back: Action(12) });
```

### `Menu`

Component. A menu; its children with a [`MenuItem`](#menuitem) are its items, in the
order they were added. The plugin places them: the first at the menu's own place, the
others `spacing` apart below (and beside) it. `Menu::list(row_height)`,
`Menu::grid(columns, spacing)`; then `.rows(n)`, `.style(style)`, `.no_wrap()`.

Guide: [Menus, HUDs and screens: A menu](ui.md#menus).

| Field | |
|---|---|
| `focus: usize` | Which item the focus is on, from 0. Set it to move the focus |
| `columns: usize` | Items in a row; 1 = a list |
| `rows: usize` | Rows shown at once; 0 = all. With more rows than this the menu scrolls |
| `scroll: usize` | The first row shown; set by the plugin |
| `wrap: bool` | Past the last item the focus goes round (true) or stops |
| `active: bool` | Whether it listens to the controller |
| `spacing: Vec2` | Pixels from column to column and from row to row |
| `style: MenuStyle` | Colours, marks, text size |

```rust
commands.spawn((Menu::list(40.0), Anchor::CENTRE)).with_children(|menu| {
    menu.spawn(MenuItem::button("PLAY"));
    menu.spawn(MenuItem::toggle("MUSIC", true));
    menu.spawn(MenuItem::slider("VOLUME", 7, 0, 10));
});
```

### `MenuItem`

Component, on a child of a [`Menu`](#menu). `MenuItem::button(label)`,
`MenuItem::toggle(label, on)`, `MenuItem::slider(label, value, min, max)` (and
`.step(n)`). The plugin gives the entity a `Text` in the menu's style if it has none,
and rewrites it when the label, the value or the focus changes.

Guide: [Menus, HUDs and screens: A menu](ui.md#menus).

| | |
|---|---|
| `label: String` | Its words |
| `widget: Widget` | What kind it is, with its value |
| `value() -> i32` | A slider's number; 1 or 0 for a toggle; 0 for a button |
| `is_on() -> bool` | Whether a toggle is on |
| `index() -> usize` | Its place in the menu |

### `Widget`

What a [`MenuItem`](#menuitem) is: `Button`, `Toggle(bool)` or
`Slider { value, min, max, step }` (all `i32`).

Guide: [Menus, HUDs and screens](ui.md).

### `MenuStyle`

How a menu's items look: `scale` (the text size given to an item without a `Text`; 2),
`plain` and `focused` (colours), and `marks`: what is written before and after the item
with the focus (`("* ", " *")`; `("", "")` for nothing).

Guide: [Menus, HUDs and screens: A menu](ui.md#menus).

### `MenuChosen`

Message: confirm was pressed on a button. `menu`, `item` (entities) and `index` (the
item's place in the menu).

Guide: [Menus, HUDs and screens: A menu](ui.md#menus).

```rust
fn menus(mut chosen: MessageReader<MenuChosen>, items: Query<&MyItem>) {
    for message in chosen.read() {
        if let Ok(item) = items.get(message.item) { /* … */ }
    }
}
```

### `MenuChanged`

Message: a toggle was switched or a slider moved. `menu`, `item`, `index`, and `value`:
the slider's new number, or 1 or 0 for a toggle.

Guide: [Menus, HUDs and screens: A menu](ui.md#menus).

### `MenuBack`

Message: back was pressed (Triangle or Circle, unless [`UiInput`](#uiinput) says otherwise)
while the [`Menu`](#menu) on the entity `menu` was active. The engine only tells the
game: closing the menu, or going to the one before, is the game's. Guide:
[Menus, HUDs and screens](ui.md).

```rust
fn back(mut backs: MessageReader<MenuBack>, mut commands: Commands) {
    for back in backs.read() {
        commands.entity(back.menu).despawn();
    }
}
```

### `NineSlice`

Component. A panel of any size from one small picture: corners keep their size, edges
stretch along their side, the middle both ways. Centred on its entity. Drawn as nine
child sprites, set again only when the component changes.
`NineSlice::new(texture, border, size)`, then `.region(..)`, `.scale(n)`.

Guide: [Menus, HUDs and screens: Panels, bars and icons](ui/hud.md#panels-bars-and-icons).

| Field | |
|---|---|
| `texture: TextureId` | |
| `region: Option<(u32, u32, u32, u32)>` | The picture's part of the texture, (left, top, right, bottom) in texels; `None` = all |
| `border: u32` | Texels from each side that are corner and edge |
| `scale: u32` | Screen pixels a texel of the corners and edges; 1 |
| `size: Vec2` | The panel on screen, in pixels |
| `tint`, `opacity` | As for a [`Sprite`](#sprite) |

```rust
commands.spawn((NineSlice::new(panel, 4, Vec2::new(300.0, 120.0)).scale(2), Anchor::BOTTOM));
```

### `Bar`

Component. A meter: a rectangle of which the left `value` part (0 to 1) is filled, in
whole pixels. Centred on its entity. Drawn as two child quads. `Bar::new(size, fill,
back)`, `.value(v)`; `filled()` is the filled width in pixels.

Guide: [Menus, HUDs and screens: Panels, bars and icons](ui/hud.md#panels-bars-and-icons).

| Field | |
|---|---|
| `size: Vec2` | Pixels |
| `value: f32` | 0 to 1. Write it only when it differs: a write redraws the bar |
| `fill: Color` | |
| `back: Option<Color>` | The empty part; `None` = not drawn |

### `Anchor`

Component. Keeps its entity at an edge, a corner or the centre of the screen, inside
the [`SafeArea`](#safearea), on PAL and NTSC: the plugin sets the `Transform`'s x and y
each frame. The entity's own edge is lined up (for a quad, sprite, panel, bar or text);
anything else is a point. Adds [`Parallax::FIXED`](#parallax). For entities without a
parent.

Guide: [Menus, HUDs and screens: Corners, edges and the safe area](ui/hud.md#anchors-and-the-tvs-safe-area).

`Anchor::TOP_LEFT`, `TOP`, `TOP_RIGHT`, `LEFT`, `CENTRE`, `RIGHT`, `BOTTOM_LEFT`,
`BOTTOM`, `BOTTOM_RIGHT`, or `Anchor::new(Align, VAlign)`.

| | |
|---|---|
| `x: Align`, `y: VAlign` | Which side and which height |
| `offset: Vec2` / `.offset(x, y)` | Pixels from there, +x right, +y up |
| `safe: bool` / `.edge()` | `false`: measured from the very edge of the picture |
| `position(screen, safe, low, high) -> Vec2` | Where an entity belongs whose drawing reaches from `low` to `high` around it |

```rust
commands.spawn((Text::new("0", 2, WHITE), Anchor::TOP_RIGHT.offset(-8.0, 0.0)));
```

### `SafeArea`

Resource. `SafeArea { x, y }`: pixels kept clear at the left and right, and at the top
and bottom, for the part of the picture a tube TV hides. Default 32 and 24 (a twentieth
of the picture on each side). Changing it moves everything anchored.

Guide: [Menus, HUDs and screens: Corners, edges and the safe area](ui/hud.md#anchors-and-the-tvs-safe-area).

### `Fade`

Resource. Fades the whole screen to a colour and back, on real time.

Guide: [Menus, HUDs and screens: A fade between screens](ui/screens.md#fades-between-screens).

| Method | |
|---|---|
| `start(color, seconds)` | Out in `seconds`, [`FadeCovered`](#fadecovered), back in `seconds`, [`FadeFinished`](#fadefinished) |
| `cover(color, seconds)` | Out, and stay covered |
| `uncover(seconds)` | Clear the screen after `cover` |
| `active() -> bool` | From the start of a fade to its end |
| `covered() -> bool` | While nothing of the game can be seen |
| `opacity() -> u8` | 0 to 255 |
| `Fade::Z` | The fade's `translation.z`: 1000 |

Drawn as a screen-sized sprite of an 8 by 8 white texture, loaded at the first fade;
the sprite exists only while a fade runs.

```rust
fade.start(Color(0, 0, 0), 0.5);
```

### `FadeCovered`

Message: the frame on the TV shows only the fade's colour. Change the state or the
level now; the screen stays covered for this frame and the next, and then clears over
the fade's time. Only work done in the system that reads the message is waited for. A
load that happens a frame later (in an `OnEnter` system of the state that system set)
falls into the clearing, which runs on real time: after a long frame the screen is
clear in one jump. For a change that takes longer, use `Fade::cover` and, when the
work is done, `Fade::uncover`.

Guide: [Menus, HUDs and screens: A fade between screens](ui/screens.md#fades-between-screens).

### `FadeFinished`

Message: a [`Fade`](#fade) has ended and the screen is clear again. It follows
[`FadeCovered`](#fadecovered), which says the screen is fully covered: that is the
moment to change what is behind it. Guide: [Menus, HUDs and screens](ui.md).

```rust
// `Locked` is a resource of the game's own.
fn unlock(mut finished: MessageReader<FadeFinished>, mut locked: ResMut<Locked>) {
    if finished.read().next().is_some() {
        locked.0 = false;       // the new screen is in view: let the player move
    }
}
```

### `TextBox`

Component, beside a [`Text`](#text) and a [`TextStyle`](#textstyle) whose `wrap` is the
box's width. Types its text out letter by letter, in pages. `TextBox::new(text,
letters_per_second, lines_per_page)`, `.prompt("PRESS X")`.

Guide: [Menus, HUDs and screens](ui.md).

| | |
|---|---|
| `text: String` | Everything it has to say; change it with `say(text)`, which starts again |
| `speed: f32` | Letters a second; 0 = a page at once |
| `lines: usize` | Lines to a page |
| `prompt: &'static str` | Blinks under the bottom right corner while a page waits; empty = none |
| `active: bool` | Whether confirm is listened to |
| `page()`, `pages()` | The page shown, and how many there are |
| `waiting() -> bool` | The page is complete and waits for confirm |
| `finished() -> bool` | The last page has been dismissed |

Confirm completes a page being typed, turns a complete one, and after the last page
sends [`TextBoxFinished`](#textboxfinished).

```rust
commands.spawn((
    TextBox::new("Welcome, traveller.", 30.0, 3).prompt("PRESS X"),
    Text::new("", 2, WHITE),
    TextStyle { align: Align::Left, valign: VAlign::Top, wrap: 528, ..Default::default() },
    Transform::from_xyz(-264.0, -140.0, 6.0),
));
```

### `TextBoxFinished`

Message: the player dismissed the last page of the text box `entity`.

Guide: [Menus, HUDs and screens: A text box](ui/screens.md#a-text-box-that-types).

## Debugging

Described step by step in [Debugging a running game](debugging.md). `examples/debugs`
uses every type here. They exist only with the crate's `debug` feature
(`bevy_ps2 = { workspace = true, features = ["debug"] }`). 

### `DebugPlugin`

The plugin for everything in this group; `Ps2Plugin` does not include it.

Guide: [Debugging a running game: Keep it out of a release](debugging.md#6-keep-it-out-of-a-release).

```rust
App::new().add_plugins((Ps2Plugin, DebugPlugin))
```

It adds the resources [`DebugDraw`](#debugdraw), [`DebugOverlay`](#debugoverlay),
[`FlyCamera`](#flycamera), [`DebugTime`](#debugtime) and [`DebugKeys`](#debugkeys),
and five systems that return at once while nothing is in use: the clock is set in
`First` (before Bevy moves its clocks on), the button combinations are read in
`PreUpdate`, the fly camera moves and colliders are outlined in `PostUpdate`, and the
drawing is done in `Last`, after the frame's own picture and before it is shown.

### `DebugDraw`

Resource. Lines, shapes and labels for one frame: asked for every frame from any
system, drawn after the scene, then forgotten.

Guide: [Debugging a running game: Draw things](debugging.md#2-draw-things).

```rust
fn show(mut debug: ResMut<DebugDraw>, players: Query<&Transform, With<Player>>) {
    for at in &players {
        debug.cuboid(at.translation + Vec3::Y, Vec3::new(0.4, 1.0, 0.4), Color(0, 255, 0));
        debug.label(at.translation + Vec3::Y * 2.2, "PLAYER", Color(255, 255, 255));
    }
}
```

| Field | |
|---|---|
| `enabled: bool` | `false`: nothing is drawn, and what is asked for is forgotten at once. `true` |
| `depth_test: bool` | `false`: lines are over everything. `true`: lines in the 3D world are hidden by nearer things. `false` |
| `colliders: bool` | Draw every [`Collider`](#collider) each frame: boxes and balls as the overlap pass sees them |
| `level: bool` | Draw the triangles of every level's [`Collision`](#collision): all of a level of up to 300, otherwise those round the camera |
| `collider_color`, `trigger_color`, `level_color: Color` | The colours of those: green, yellow, blue |

| Method | |
|---|---|
| `line(a, b, color)` | A line in the 3D world, one pixel wide |
| `ray(from, direction, color)` | A line as long as `direction`, with a dot at its far end |
| `point(at, color)` | A dot three pixels across |
| `cross(at, size, color)` | Three lines along the axes, each `size` long |
| `aabb(low, high, color)`, `cuboid(centre, half, color)` | The twelve edges of a box along the world's axes |
| `circle(centre, across, up, radius, color)` | Sixteen lines in the plane of the two directions |
| `sphere(centre, radius, color)` | Three circles |
| `capsule(centre, radius, half_height, color)` | An upright capsule, as `Collision::sweep_capsule` has it: its two end balls and four lines down its sides |
| `collision_near(&collision, centre, reach, color)` | The triangles of a [`Collision`](#collision) with a part within `reach` metres of `centre`, as their edges (not counted in [`CollisionStats`](#collisionstats)) |
| `capsule_between(a, b, radius, color)` | A capsule from `a` to `b` in any direction, as `Overlaps::hits_in_capsule` has it: its two end balls and four lines along its sides |
| `first_hit(from, to, hit, color)` | A shot and what it met first (`hit` is the `Option<&FirstHit>` from [`Overlaps::first_hit`](#overlaps)): the line as far as the hit, a cross on the point and a short line along the normal; the whole line, without a cross, when it met nothing |
| `ledges(&ledges, centre, reach, color)` | The grab points ([`Ledges`](#ledges)) with a point within `reach` metres of `centre`: a line along each edge, with a short tick out of the wall from its middle |
| `sweep_hit(&hit, radius, half_height, color)` | Where a sweep stopped: the shape there (a ball if `half_height` is 0), a cross on the point touched, a line along the normal |
| `grid(centre, size, step, color)` | A level square `size` metres a side, a line every `step` |
| `label(at, text, color)`, `label_args(at, color, format_args!(..))` | Text centred over a point, built-in font, at most 32 characters; the second does not allocate |
| `line_2d(a, b, color)`, `rect_2d(centre, size, color)`, `label_2d(at, text, color)` | In the 2D world: pixels, as a [`Quad`](#quad)'s position, scrolled by the `Camera2d` |
| `DebugDraw::with_capacity(lines, labels)`, `set_capacity(lines, labels)`, `capacity()` | Room for a frame's lines and labels: 2048 and 64 unless changed. Setting it allocates, once |
| `queued()` | Lines and labels asked for so far this frame |
| `drawn()`, `dropped()` | What the last frame drew (the ones in view), and how many it left out for lack of room |

A line is two flat triangles (the software model of the graphics chip has no line
rasteriser). Nothing is allocated per frame.

#### `draw_hit_areas`

A system (with the `debug` feature): draws every [`Hitbox`](#hitbox), red while it is on
and grey while off, and every [`Projectile`](#projectile) in flight.
`debug.hitbox(&hitbox, &global_transform, color)` and
`debug.projectile(&projectile, at, color)` draw one.

```rust
app.add_systems(Update, bevy_ps2::draw_hit_areas);
```

#### `draw_occluders`

A system (with the `debug` feature): draws every [`Occluder`](#occluder)'s box, green
while it is one of those in use and grey while it is not, and for every mesh left out
a red cross and a line to the occluder that hides it. A red cross on something you can
see means that box is not solid there. `debug.occluder(&occluder.in_world(&at), color)`
draws one box. Guide: [Occluders](occluders.md#seeing-what-it-does).

```rust
app.add_systems(Update, bevy_ps2::draw_occluders);
```

#### `draw_blasts`

A system (with the `debug` feature): draws every [`Blast`](#blast) that goes on as an
orange ball of lines with its inner radius inside, and every blast that was applied
([`Blasted`](#blasted)) for a third of a second, yellow and fading.
`debug.blast(&blast, centre, color)` draws one.

```rust
app.add_systems(Update, bevy_ps2::draw_blasts);
```

### `DebugOverlay`

Resource. The panel of frame time bars and counts.

Guide: [Debugging a running game: The overlay](debugging.md#3-the-overlay).

| Field | |
|---|---|
| `shown: bool` | `false` until set, or SELECT + L1 + R1 |
| `anchor: Anchor` | Where the panel is: [`Anchor::TOP_LEFT`](#anchor), inside the [`SafeArea`](#safearea) |

`readout()` is what it last showed, an [`OverlayReadout`](#overlayreadout).
`DebugOverlay::SIZE` is the panel's size in pixels (232 by 143), and `PANEL`, `TRACK`,
`BAR`, `OVER` and `BUDGET` are its colours. Hidden, it costs nothing; it has no
entities of its own.

### `OverlayReadout`

What the [`DebugOverlay`](#debugoverlay) showed when it was last drawn.

Guide: [Debugging a running game](debugging.md).

| Field | |
|---|---|
| `rect: (i32, i32, i32, i32)` | The panel on screen, pixels from the top left: left, top, right, bottom |
| `micros: [u32; 9]` | What each bar stands for: `work_micros`, then [`Profile`](#profile)'s `early`, `update`, `late`, `collect`, `cpu`, `vu1_queue`, `vu1_wait`, then `draw_2d_micros` |
| `bars: [i32; 9]` | How long each bar was drawn, in pixels; the budget is at 96 and the track ends at 120 |
| `budget_micros: u32` | 20 000 at 50 Hz, 16 667 at 60 Hz |
| `triangles`, `vu1_meshes`, `cpu_meshes`, `culled_meshes: u32` | As in [`FrameStats`](#framestats) and its profile |
| `heap_used`, `heap_peak: usize` | Bytes allocated now, and at most |
| `vram_free_kb: u32` | `Display::free_texture_kb` |
| `entities`, `archetypes: u32` | Entities (without those Bevy keeps resources on); Bevy's archetypes |
| `cost_micros: u32` | What debug drawing took in the frame before, this panel included |

`track(phase)` is where a bar's track is on screen and `budget_x()` the column of the
budget line, for a test that reads the picture back.

### `FlyCamera`

Resource. A camera to look round a level with: it takes over from where the picture
is drawn and leaves the game's cameras alone.

Guide: [Debugging a running game: The fly camera](debugging.md#4-the-fly-camera).

```rust
fn look_around(mut fly: ResMut<FlyCamera>) {
    fly.active = true;      // or SELECT + L2 + R2
    fly.speed = 12.0;
}
```

| Field | |
|---|---|
| `active: bool` | Flying. While it is, a [`Camera3d`](#camera3d) of its own with `CameraPriority(i32::MAX)` exists |
| `speed: f32`, `boost: f32` | Metres a second at full stick (6), and how many times faster with the boost button (4) |
| `turn_speed: f32` | Radians a second at full stick (2) |
| `freeze: bool` | Pause the game's clock while flying, so the sticks do not also move the player. `true` |
| `boost_button: GamepadButton` | `RightTrigger2` (R2) |
| `invert: bool` | Stick up looks down |
| `position: Vec3`, `yaw: f32`, `pitch: f32` | Where it is and which way it looks (as [`FirstPerson`](#firstperson)); set when it takes over, yours to change |

The left stick moves it the way it looks and sideways, the right stick turns it, L1
and R1 take it down and up. It moves by `Time<Real>`. `entity()` is its camera while
it flies; `rotation()`, `look_along(rotation)` and `fly(left, right, lift, boosted,
seconds)` are its arithmetic, for moving it yourself. Without a 3D camera in the game
it does nothing.

### `DebugTime`

Resource. Stops, steps and slows the game's clock, which is Bevy's `Time<Virtual>`.

Guide: [Debugging a running game: Pause, single frames, slow motion](debugging.md#5-pause-single-frames-slow-motion).

```rust
fn stop_here(mut clock: ResMut<DebugTime>) {
    clock.pause();          // SELECT + START
    clock.step(1);          // one frame more: SELECT + d-pad right
    clock.set_speed(0.25);  // slow motion: SELECT + d-pad down
    clock.resume();
}
```

| Method | |
|---|---|
| `pause()`, `resume()`, `toggle()`, `is_paused()` | From the next frame on |
| `step(frames)` | Lets the clock run for exactly that many frames, then it is stopped |
| `set_speed(speed)`, `speed()` | 1 is as ever; multiplies a speed the game set itself |

Everything that reads `Time` stops or slows (the game's systems, fixed steps, tweens,
animations, cameras); everything that reads `Time<Real>` goes on ([`UiPlugin`](#uiplugin)'s
menus and fades, the [`FlyCamera`](#flycamera)). Systems still run each frame. When
all of it is off again, `Time<Virtual>` is put back as the game had it.

### `DebugKeys`

Resource. The button combinations, each a set of buttons that fires when its last one
goes down; `&[]` switches one off. The game sees the buttons too.

Guide: [Debugging a running game: Add the plugin](debugging.md#1-add-the-plugin).

| Field | Default |
|---|---|
| `port: Port` | `Port::ONE` |
| `overlay: &'static [GamepadButton]` | SELECT + L1 + R1 |
| `colliders` | SELECT + L1 + □: `DebugDraw::colliders` and `level` together |
| `fly` | SELECT + L2 + R2 |
| `pause` | SELECT + START |
| `step` | SELECT + d-pad right |
| `slow` | SELECT + d-pad down |
| `slow_speed: f32` | The speed of that slow motion: 0.25 |
