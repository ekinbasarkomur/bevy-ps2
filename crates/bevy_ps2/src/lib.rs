//! Bevy on the PlayStation 2.
//!
//! Add [`Ps2Plugin`] to a Bevy `App` and you get:
//! - a **runner** that updates the app once per TV frame (50 Hz PAL, 60 Hz NTSC);
//! - **time**: Bevy's `Time` resource, driven by the CPU's cycle counter;
//! - **input**: the controllers in ports 1 and 2 as Bevy `Gamepad`s, with rumble; an
//!   action map ([`Actions`]); recorded input for tests ([`Recording`]);
//! - **2D rendering**: entities with a `Transform` and a [`Quad`] (filled rectangle),
//!   [`Sprite`] (texture), [`TileMap`] or [`Text`] are drawn every frame; sprites can be
//!   mirrored ([`Flip`]) and animated from a sheet ([`SpriteAnimation`]), text laid out
//!   ([`TextStyle`]), and the whole 2D world scrolled ([`Camera2d`], [`Parallax`]);
//! - **3D rendering**: a [`Camera3d`] and [`Mesh3d`] entities with a depth buffer; vertex
//!   work runs on the console's vector unit. Cameras can place themselves
//!   ([`FollowCamera`], [`FixedCamera`], [`RailCamera`], [`FirstPerson`]), shake
//!   ([`CameraShake`]) and blend into one another ([`CameraBlend`]); [`View`] turns a
//!   point of the world into a point of the screen and back into a ray. Levels show lighting baked into their
//!   colours; what moves is lit by one white [`Light`] or by coloured [`Sun`]s and an
//!   [`Ambient`], by a [`PointLight`] near it, and can have a [`BlobShadow`] on the ground; a [`Sky`] fills the
//!   background, with a [`SkyPicture`] over it;
//! - **scenes from Blender**: [`Scenes`] loads levels, props and characters with their
//!   materials, animations ([`AnimationPlayer`]), bones ([`Skin`]), collision
//!   ([`Collision`]) and custom properties ([`Properties`]);
//! - **more for models**: pictures that face the camera ([`Billboard`]), coarser
//!   meshes from a distance ([`Lod`]), many copies of a mesh from one entity
//!   ([`Instances`]), two animations mixed ([`AnimationBlend`]), events at moments in
//!   an animation ([`AnimationEvent`]) and things that follow a bone
//!   ([`BoneAttachment`]); the animation that goes with a state of the game's own
//!   ([`AnimateByState`], and [`SpriteAnimByState`] for sprites);
//! - **levels that come and go**: [`Levels`] unloads one level and loads the next a
//!   part each frame ([`Loading`]), behind a loading screen; doors between them
//!   ([`LevelExit`], [`Traveller`], [`PlaceAtSpawn`]) and what is going on as a phase
//!   and messages ([`LevelPhase`], [`LevelLoaded`]);
//! - **collision**: rays against a level ([`Collision::ray`]), shapes that overlap
//!   ([`Collider`], [`Overlaps`], triggers made in Blender) and a [`Character`] that
//!   walks, climbs steps and jumps, by a call each frame or by itself from what a
//!   [`MoveIntent`] says it wants, with a [`CharacterState`] to read;
//! - **reactions**: what a thing does when it is hit, dies, steps or is entered, as
//!   components: a sound ([`SoundOnHit`], [`SoundOnDeath`], [`SoundOnEvent`],
//!   [`SoundOnEnter`]), particles ([`BurstOnHit`], [`BurstOnEvent`], [`BurstOnDeath`]),
//!   a [`FlashOnHit`], a push ([`KnockOnHit`]) and clean-up ([`DespawnOnDeath`],
//!   [`DespawnWhenFinished`]);
//! - **sound**: the [`Audio`] resource plays [`Sound`]s through a small mixer, and music
//!   from a file, with volume controls ([`Volumes`]) and fades; a [`SoundEmitter`] is a
//!   sound at a place in the world;
//! - **saves**: [`Saves`] on the memory card, by name or in numbered slots; a save's
//!   fields with a version and a checksum ([`SaveWriter`], [`SaveReader`], [`SaveData`]);
//!   an [`Autosave`] with its notice and settings that store themselves
//!   ([`SettingsPlugin`]), for games that add those plugins;
//! - **time helpers**: a [`Delay`] and a [`Cooldown`] that tick by themselves, [`Tween`]s
//!   that move, turn, scale, colour and fade things along easing curves, and [`Rng`],
//!   random numbers that are the same on every platform;
//! - **menus and HUDs**, with [`UiPlugin`] added: [`Menu`]s worked with the d-pad,
//!   [`NineSlice`] panels, [`Bar`]s, [`Anchor`]s that keep clear of the TV's edges, a
//!   [`Fade`] between screens and a [`TextBox`] that types text out;
//! - **display options**: [`DisplaySettings`] chooses PAL or NTSC, a clock that steps
//!   one TV frame per update ([`Clock::Frame`]) and a 16:9 picture ([`Aspect::Wide`]);
//! - **particles**: an [`Emitter`] holds a fixed number of small squares that are born,
//!   fly and die (sparks, fire, dust), in 2D or in 3D, drawn in one run;
//! - **measurements**: [`FrameStats`] says what the last frame cost;
//! - **debugging**, with the crate's `debug` feature and `DebugPlugin` added: lines,
//!   shapes and labels drawn over the picture (`DebugDraw`), an overlay of frame time
//!   bars (`DebugOverlay`), a camera to fly round with (`FlyCamera`) and a clock that
//!   stops, steps and slows (`DebugTime`).
//!
//! ```ignore
//! #![no_std]
//! use bevy_app::prelude::*;
//! use bevy_ecs::prelude::*;
//! use bevy_math::Vec2;
//! use bevy_ps2::{Color, Ps2Plugin, Quad};
//! use bevy_transform::components::Transform;
//!
//! ps2_rt::entry!(main);
//!
//! fn main() {
//!     App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
//! }
//!
//! fn setup(mut commands: Commands) {
//!     commands.spawn((
//!         Quad { size: Vec2::splat(64.0), color: Color(255, 200, 40) },
//!         Transform::from_xyz(0.0, 0.0, 0.0),
//!     ));
//! }
//! ```
//!
//! Every type here is described with an example in the project's `docs/reference.md`;
//! `docs/README.md` is the index of the guides (getting started, the Blender workflow,
//! testing, performance). The `examples/` folder has one program per feature.
//!
//! The same plugin works on a PC and on the web: there the picture comes from a software
//! model of the PS2's graphics chip and the controller from a keyboard or gamepad, with the
//! same frame rate, memory limits and coordinates as the console.
//!
//! Coordinates follow Bevy's 2D convention: (0, 0) is the centre of the screen, +x is right,
//! +y is up, one unit is one pixel. Higher `translation.z` is drawn on top.
#![no_std]
extern crate alloc;

mod action_state;
mod actions;
mod aim;
mod anim_states;
mod animation;
mod attach;
mod audio;
mod autosave;
mod billboard;
mod blast;
mod camera;
mod climb;
mod collide;
mod damage;
#[cfg(any(feature = "debug", test))]
mod debug;
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
extern crate std;

#[cfg(all(
    feature = "describe",
    not(any(target_arch = "mips64", target_arch = "wasm32"))
))]
pub mod describe;
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
pub mod desktop;
mod fields;
mod follow;
mod grab;
mod hands;
mod hitbox;
mod hits;
mod ik;
mod input;
mod instances;
mod jobs;
mod kinds;
mod layers;
mod level_flow;
mod level_ref;
mod levels;
mod lod;
mod motor;
mod options;
mod particles;
mod projectile;
mod properties;
mod ragdoll;
mod random;
mod reactions;
mod record;
mod render;
mod render3d;
mod resist;
mod rope;
mod runner;
mod save_job;
mod savedata;
mod saves;
mod scene;
mod self_play;
mod sheet;
mod sight;
mod skin;
mod small_app;
mod spawner;
mod spring;
mod store;
mod sweep;
mod text;
mod tile_body;
mod tilemap;
mod tiles;
mod time;
mod timers;
mod transform;
pub mod tween;
mod ui;

pub use action_state::{ActionState, MoveFromAction, PlayerInput};
pub use actions::{Action, ActionMap, Actions, Binding};
pub use aim::{AimAssist, AimFrom, AimHelp, AimTarget};
pub use anim_states::{
    AnimateByState, ClipName, SpriteAnimByState, StateClip, StateFrames, StateKey,
};
pub use animation::{AnimationBlend, AnimationEvent, AnimationEvents};
pub use attach::BoneAttachment;
pub use audio::{Audio, SoundEmitter, SoundListener};
pub use autosave::{Autosave, AutosavePlugin, Autosaved, SaveNotice, SettingsFile, SettingsPlugin};
pub use billboard::Billboard;
pub use blast::{Blast, BlastHit, BlastOnDeath, BlastOnHit, BlastWalls, Blasted, Falloff};
pub use camera::{
    CameraBlend, CameraPriority, CameraShake, FirstPerson, FixedCamera, FollowCamera, RailCamera,
    Swing, View,
};
pub use climb::{Climb, ClimbInput, ClimbRules, ClimbState};
pub use collide::{
    Character, CharacterShape, Collider, Hit, OverlapEnded, OverlapStarted, Overlaps, Shape,
};
pub use damage::{Damage, Died, Health, HitLanded, Hurt, Hurtbox, InLevel, Team};
#[cfg(feature = "debug")]
pub use debug::{
    DebugDraw, DebugKeys, DebugOverlay, DebugPlugin, DebugTime, FlyCamera, OverlayReadout,
    draw_blasts, draw_hit_areas,
};
pub use fields::{Asset, Field, FieldType, Fields, KindInfo, KindShape, Unit};
pub use follow::{Follow2d, SpringFollow, spring_toward};
pub use grab::{
    Climber, Grab, Ledge, LedgeMove, LedgePoint, LedgeRules, Ledges, Vault, vault_check,
};
pub use hands::HandIk;
pub use hitbox::{AimProbe, Aimed, HitShape, Hitbox, HitboxWindow, PlacedHitbox};
pub use hits::{
    Assist, AssistHelp, AssistPrefer, ColliderHit, FirstHit, HitFilter, HitOnce, HitStats,
};
pub use ik::{Ankle, FootIk, Leg, turn_in_parent, two_bone_ik};
pub use input::{Controllers, DeadZone, Port};
pub use instances::Instances;
pub use kinds::{Kind, KindCommands, KindOf, Model, Ready, SceneReady, UnknownKind};
pub use layers::{AnimationLayers, BoneMask, Layer, LayerMode, MASK_NAMES, MAX_LAYERS, Pick};
pub use level_flow::{
    LevelExit, LevelExitTaken, LevelFade, LevelFlowPlugin, LevelLoaded, LevelPhase,
    LevelPhaseChanged, LevelUnloaded, PlaceAtSpawn, Traveller,
};
pub use level_ref::{WalkOn, collision_for, register_message};
pub use levels::Levels;
pub use lod::{Lod, lods_from_names};
pub use motor::{
    CharacterState, FaceMovement, HeldAtLedge, Jumped, Landed, Momentum, MoveIntent, MoveOverride,
    MovePush, MoveRelativeTo,
};
pub use options::{Aspect, Clock, DisplaySettings};
pub use particles::{Emitter, Particle, Spread};
pub use projectile::{
    Launch, Magazine, OnHit, Projectile, ProjectileStopped, Shoot, Shot, StoppedBy,
};
pub use properties::{FromProperty, FromScene, InScene, PropertyApp, PropertyComponents};
pub use ps2_audio::{Group, MusicError, Playback, Sound, SoundId, Voice, Volumes};
pub use ps2_gs::Region;
pub use ps2_gs::Rgb as Color;
pub use ps2_image::Image;
pub use ragdoll::{Ragdoll, RagdollBody, RagdollBone, RagdollFrame, RagdollHinge};
pub use random::Rng;
pub use reactions::{
    BurstOnDeath, BurstOnEvent, BurstOnHit, Cue, DespawnOnDeath, DespawnWhenFinished, Finishes,
    FlashOnHit, HitSide, HitWhen, KnockOnHit, SoundOnDeath, SoundOnEnter, SoundOnEvent, SoundOnHit,
    burst_at,
};
pub use record::{Recording, RecordingError};
pub use render::{
    Blend, Camera2d, ClearColor, Display, DisplayMark, Flip, FrameStats, ImageError, Parallax,
    Profile, Quad, Sprite, Text, TextureId,
};
pub use render3d::PointLight;
pub use render3d::SkyPicture;
pub use render3d::{
    AlphaMode, Ambient, BlobShadow, Camera3d, Fog, Hidden, Light, Mesh, Mesh3d, MeshId, MeshMark,
    Meshes, NoFog, ObjError, Sky, Sun, UvScroll,
};
pub use resist::Resistance;
pub use rope::{Rope, RopeCollide, RopePin, RopePoints};
pub use savedata::{SaveData, SaveReader, SaveWriter};
pub use saves::{
    BackgroundSavesPlugin, SUMMARY_MAX, SaveError, SaveWritten, Saves, Slot, SlotInfo,
};
pub use scene::{
    AnimationPlayer, ColliderMarker, Collision, LoadMark, Loading, PropSpawn, Properties, Rotate,
    SceneError, SceneId, Scenes, SpawnPoint, Value,
};
pub use self_play::{self_play, self_play_asked};
pub use sheet::{Frames, SpriteAnimation, SpriteAnimationFinished, SpriteSheet};
pub use sight::{Ground, GroundProbe, LineOfSight, Seen, SightChanged, SightTarget, sees};
pub use skin::Skin;
pub use small_app::small_app;
pub use spawner::{Spawned, SpawnedBy, SpawnedGone, Spawner};
pub use spring::{Spring, SpringStep};
pub use sweep::{CollisionStats, Nearest, SweepHit};
pub use text::{Align, FontId, TextStyle, VAlign};
pub use tile_body::{
    Move2d, TileBody, TileBumped, TileContact, TileHit, TileJumped, TileKinds, TileLanded,
    TileSide, TileSweep, sweep_tiles,
};
pub use tilemap::{TileMap, TileMapError};
pub use tiles::{
    PieceDespawned, PieceSpawned, TileCoord, TileLoaded, TileStats, TileUnloaded, Tiles,
};
pub use timers::{Cooldown, Delay};
pub use tween::{Ease, Repeat, Tween};
pub use ui::{
    Anchor, Bar, Fade, FadeCovered, FadeFinished, Menu, MenuBack, MenuChanged, MenuChosen,
    MenuItem, MenuStyle, NineSlice, SafeArea, TextBox, TextBoxFinished, UiActions, UiInput,
    UiPlugin, Widget,
};

use bevy_app::{App, First, Last, Plugin};
use bevy_ecs::schedule::IntoScheduleConfigs;
use bevy_ecs::world::World;

/// The `FixedMain` loop, and when messages may be dropped.
///
/// A message is dropped when it is two frames old. Bevy's `TimePlugin` makes one
/// exception, kept here: with a fixed step slower than the frames, a message waits for
/// the next step, so that a system in `FixedUpdate` cannot miss it. That is done by
/// letting the fixed step give the sign to drop. But a paused clock takes no fixed step
/// at all, and then nothing gave the sign: every message written during a pause was
/// kept until the game went on, however long that was, and handed out then. So a frame
/// in which the game's clock has not moved gives the sign too.
///
/// (Bevy's plugin has a system of its own in `FixedPostUpdate` for the sign. Given here
/// instead, every game is that system smaller.)
fn fixed_main(world: &mut World) {
    use bevy_ecs::message::{MessageRegistry, ShouldUpdateMessages};
    use bevy_time::{Fixed, Time, Virtual};
    let before = world.resource::<Time<Fixed>>().elapsed();
    bevy_time::run_fixed_main_schedule(world);
    let stepped = world.resource::<Time<Fixed>>().elapsed() != before;
    if stepped || world.resource::<Time<Virtual>>().delta().is_zero() {
        world.resource_mut::<MessageRegistry>().should_update = ShouldUpdateMessages::Ready;
    }
}

/// What Bevy's `TimePlugin` does: the clocks, the system that steps them, the system
/// that runs `commands.delayed()` when their time comes, the `FixedMain` loop, and
/// messages kept until `FixedUpdate` has seen them (see [`fixed_main`]). Left out: the
/// plugin's system that, when the program exits, keeps delayed commands that never ran
/// from warning as they are dropped.
fn time_plugin(app: &mut App) {
    use bevy_ecs::message::{MessageRegistry, ShouldUpdateMessages, message_update_system};
    use bevy_time::{Fixed, Real, Time, TimeSystems, TimeUpdateStrategy, Virtual};
    // (`insert_resource` and not `init_resource`: the same values, less program.)
    app.insert_resource(Time::<()>::default())
        .insert_resource(Time::<Real>::default())
        .insert_resource(Time::<Virtual>::default())
        .insert_resource(Time::<Fixed>::default())
        .insert_resource(TimeUpdateStrategy::default())
        .add_systems(
            First,
            bevy_time::time_system
                .in_set(TimeSystems)
                .ambiguous_with(message_update_system),
        )
        .add_systems(bevy_app::PreUpdate, bevy_time::check_delayed_command_queues)
        .add_systems(
            bevy_app::RunFixedMainLoop,
            fixed_main.in_set(bevy_app::RunFixedMainLoopSystems::FixedMainLoop),
        );
    // Messages wait for the first fixed update before they are cleared, as with the plugin.
    app.world_mut()
        .resource_mut::<MessageRegistry>()
        .should_update = ShouldUpdateMessages::Waiting;
}

/// Everything needed to run a Bevy app on the PS2. See the crate documentation.
///
/// The TV standard, the clock and the shape of the picture are the console's own, real
/// time and 4:3 unless the game has inserted a [`DisplaySettings`] before adding this.
pub struct Ps2Plugin;

impl Plugin for Ps2Plugin {
    fn build(&self, app: &mut App) {
        time::install();
        // However the program ends (a panic too), no controller is left rumbling.
        ps2_rt::platform::on_exit(ps2_pad::stop_rumble);
        #[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
        desktop::install();
        time_plugin(app);
        // Every entity gets a GlobalTransform: its place in the world after its parents'
        // transforms, which is what the renderer draws from. (Bevy's TransformPlugin with
        // a propagation system that skips what did not move: see `transform`.)
        // (Not Bevy's InputPlugin: `input::read_controller` fills in the `Gamepad`s
        // itself, and only the two gamepad messages a game uses are kept.)
        app.add_plugins(transform::Ps2TransformPlugin)
            .add_message::<bevy_input::gamepad::GamepadConnectionEvent>()
            .add_message::<bevy_input::gamepad::GamepadRumbleRequest>();
        // What the game has decided about the screen, if anything.
        let asked = app.world().get_resource::<DisplaySettings>().copied();
        let settings = asked.unwrap_or_default();
        #[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
        let settings = options::from_environment(settings);
        let mut display = render::Display::new(settings);
        display.asked = asked;
        if settings.clock == Clock::Frame {
            options::use_frame_clock(app, display.screen.region);
        }
        // Until a frame has been drawn: a camera at the origin.
        app.insert_resource(View::of(
            Camera3d::default(),
            bevy_transform::components::Transform::IDENTITY,
            camera::half_screen(&display),
            display.aspect().ratio(),
        ));
        // The list of jobs, unless something inserted ahead of the plugin has made it.
        if !app.world().contains_resource::<jobs::Jobs>() {
            app.insert_resource(jobs::Jobs::default());
        }
        // (`insert_resource` and not `init_resource`, which is 1 KB more of program for
        // each type.)
        app.insert_resource(display)
            .insert_resource(ClearColor::default())
            .insert_resource(FrameStats::default())
            .insert_resource(Meshes::default())
            .insert_resource(Scenes::default())
            .insert_resource(Levels::default())
            .insert_resource(Audio::default())
            .insert_resource(Light::default())
            .insert_resource(Actions::default())
            .insert_resource(Rng::default())
            .insert_resource(Overlaps::default())
            .add_message::<OverlapStarted>()
            .add_message::<OverlapEnded>()
            .insert_resource(Camera2d::default())
            .add_message::<SpriteAnimationFinished>()
            .add_message::<AnimationEvent>()
            .insert_resource(input::Controllers::open())
            .add_systems(First, input::read_controller)
            .add_systems(bevy_app::PreUpdate, render::stamp_pre_update)
            .add_systems(
                bevy_app::PostUpdate,
                render::stamp_post_update
                    .before(jobs::Step::Update)
                    .before(bevy_transform::TransformSystems::Propagate),
            )
            .add_systems(Last, (render::draw, audio::play, render::present).chain())
            .add_systems(Last, input::rumble);
        // Everything else the plugin can do each frame is a job, on a list only in a
        // game that uses it: see `jobs`. Levels come and go and actions are worked out
        // at the start of a frame, once the controllers have been read (in `First`);
        // animations, tweens, timers and the like move after the game's own `Update`
        // systems, before
        // transforms are passed down to children; and what needs every entity's place
        // in the world (bones, cameras, colliders, sounds in the world, and what the
        // renderer is handed: lights, shadows, tile maps) runs after that.
        // (As pointers to functions, the three share the code Bevy makes for a system.)
        app.add_systems(
            bevy_app::PreUpdate,
            (jobs::run_early as fn(&mut World)).in_set(jobs::Step::Early),
        )
        .add_systems(
            bevy_app::PostUpdate,
            (jobs::run as fn(&mut World))
                .in_set(jobs::Step::Update)
                .before(bevy_transform::TransformSystems::Propagate),
        )
        .add_systems(
            bevy_app::PostUpdate,
            (jobs::run_late as fn(&mut World))
                .in_set(jobs::Step::Late)
                .after(bevy_transform::TransformSystems::Propagate),
        );
        // A build for measuring: the frame log counts a run of frames, prints the sums
        // and ends the program (see `frame_log`).
        #[cfg(feature = "frame-log")]
        app.add_systems(Last, frame_log::run.after(render::present));
        app.set_runner(runner::run);
    }

    /// Runs when the app starts. Settings that arrived after the screen was opened did
    /// nothing: say so instead of leaving the game to wonder.
    fn finish(&self, app: &mut App) {
        let now = app.world().get_resource::<DisplaySettings>().copied();
        let opened_with = app
            .world()
            .get_resource::<Display>()
            .map(|display| display.asked);
        if opened_with.is_some_and(|asked| asked != now) {
            ps2_rt::println!(
                "DisplaySettings was inserted after Ps2Plugin: too late, the screen is open. Insert it first"
            );
        }
    }
}

// The draw distance, down here for the same reason as what follows: adding it moved no
// line above.
mod draw_distance;
pub use draw_distance::{DrawDistance, DrawDistanceStats, DrawFrom, DrawWithin, OutOfDrawRange};

// Occluders, down here for the same reason.
mod occluders;
#[cfg(feature = "debug")]
pub use debug::draw_occluders;
pub use occluders::{
    HiddenVolume, MAX_OCCLUDERS, Occluded, Occluder, OccluderBox, Occlusion, OcclusionStats,
};

// The names of the engine's own systems, for a game to order against.
pub use jobs::Ps2Systems;

// Last in the file, so that turning it off leaves every line number above (which panic
// messages carry) as it was: a build without it is byte for byte the same.
#[cfg(any(feature = "frame-log", test))]
#[cfg_attr(not(feature = "frame-log"), allow(dead_code))]
mod frame_log;

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_app::Update;
    use bevy_ecs::message::{Message, Messages};
    use bevy_ecs::prelude::*;
    use bevy_time::{Fixed, Time, Virtual};

    #[derive(Message)]
    struct Ping;

    /// The frame in which a `Ping` is to be written, and the frame being run.
    #[derive(Resource, Default)]
    struct Script {
        write_in: u32,
        frame: u32,
    }

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..DisplaySettings::default()
        })
        .add_plugins(Ps2Plugin)
        .add_message::<Ping>()
        .insert_resource(Script::default())
        .add_systems(
            Update,
            |mut script: ResMut<Script>, mut pings: MessageWriter<Ping>| {
                if script.frame == script.write_in {
                    pings.write(Ping);
                }
                script.frame += 1;
            },
        );
        app.finish();
        app.cleanup();
        app
    }

    /// Runs frames `from..to` and says how many `Ping`s were there after each.
    fn kept(app: &mut App, frames: core::ops::Range<u32>) -> alloc::vec::Vec<usize> {
        frames
            .map(|_| {
                app.update();
                app.world().resource::<Messages<Ping>>().len()
            })
            .collect()
    }

    #[test]
    fn a_message_lives_two_frames_while_the_game_runs() {
        let mut app = app();
        app.world_mut().resource_mut::<Script>().write_in = 5;
        // Written in frame 5: there in frames 5 and 6, gone in 7.
        assert_eq!(kept(&mut app, 0..9), [0, 0, 0, 0, 0, 1, 1, 0, 0]);
    }

    #[test]
    fn a_message_lives_two_frames_while_the_clock_is_paused() {
        let mut app = app();
        kept(&mut app, 0..4);
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        app.world_mut().resource_mut::<Script>().write_in = 6;
        // The clock stands still from frame 5 on; written in frame 6, gone in 8, and
        // not kept for however long the pause lasts.
        assert_eq!(kept(&mut app, 4..12), [0, 0, 1, 1, 0, 0, 0, 0]);
        // The same in the frames around the resume.
        app.world_mut().resource_mut::<Script>().write_in = 12;
        app.world_mut().resource_mut::<Time<Virtual>>().unpause();
        assert_eq!(kept(&mut app, 12..16), [1, 1, 0, 0]);
    }

    #[test]
    fn a_message_waits_for_a_fixed_step_slower_than_the_frames() {
        let mut app = app();
        // A fixed step every fifth frame (frames are 20 ms, or 16.7 at 60 Hz).
        let frame = app.world().resource::<Time<Fixed>>().timestep();
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .set_timestep(frame * 5);
        app.world_mut().resource_mut::<Script>().write_in = 6;
        let kept = kept(&mut app, 0..20);
        // Kept past two frames, until fixed steps have come round: a system in
        // `FixedUpdate` cannot miss it. And dropped in the end.
        assert!(kept[6..9].iter().all(|pings| *pings == 1), "{kept:?}");
        assert_eq!(kept[19], 0, "{kept:?}");
    }
}
