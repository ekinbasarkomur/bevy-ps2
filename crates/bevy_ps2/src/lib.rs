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
//!   ([`BoneAttachment`]);
//! - **levels that come and go**: [`Levels`] unloads one level and loads the next a
//!   part each frame ([`Loading`]), behind a loading screen;
//! - **collision**: rays against a level ([`Collision::ray`]), shapes that overlap
//!   ([`Collider`], [`Overlaps`], triggers made in Blender) and a [`Character`] that
//!   walks, climbs steps and jumps;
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

mod actions;
mod animation;
mod attach;
mod audio;
mod autosave;
mod billboard;
mod camera;
mod collide;
#[cfg(any(feature = "debug", test))]
mod debug;
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
extern crate std;

#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
pub mod desktop;
mod input;
mod instances;
mod jobs;
mod levels;
mod lod;
mod options;
mod particles;
mod random;
mod record;
mod render;
mod render3d;
mod runner;
mod savedata;
mod saves;
mod scene;
mod sheet;
mod skin;
mod store;
mod text;
mod tilemap;
mod time;
mod timers;
mod transform;
pub mod tween;
mod ui;

pub use actions::{Action, ActionMap, Actions, Binding};
pub use animation::{AnimationBlend, AnimationEvent, AnimationEvents};
pub use attach::BoneAttachment;
pub use audio::{Audio, SoundEmitter, SoundListener};
pub use autosave::{Autosave, AutosavePlugin, Autosaved, SaveNotice, SettingsFile, SettingsPlugin};
pub use billboard::Billboard;
pub use camera::{
    CameraBlend, CameraPriority, CameraShake, FirstPerson, FixedCamera, FollowCamera, RailCamera,
    Swing, View,
};
pub use collide::{Character, Collider, Hit, OverlapEnded, OverlapStarted, Overlaps, Shape};
#[cfg(feature = "debug")]
pub use debug::{
    DebugDraw, DebugKeys, DebugOverlay, DebugPlugin, DebugTime, FlyCamera, OverlayReadout,
};
pub use input::{Controllers, DeadZone, Port};
pub use instances::Instances;
pub use levels::Levels;
pub use lod::{Lod, lods_from_names};
pub use options::{Aspect, Clock, DisplaySettings};
pub use particles::{Emitter, Particle, Spread};
pub use ps2_audio::{Group, MusicError, Playback, Sound, SoundId, Voice, Volumes};
pub use ps2_gs::Region;
pub use ps2_gs::Rgb as Color;
pub use ps2_image::Image;
pub use random::Rng;
pub use record::{Recording, RecordingError};
pub use render::{
    Blend, Camera2d, ClearColor, Display, DisplayMark, Flip, FrameStats, ImageError, Parallax,
    Profile, Quad, Sprite, Text, TextureId,
};
pub use render3d::PointLight;
pub use render3d::SkyPicture;
pub use render3d::{
    AlphaMode, Ambient, BlobShadow, Camera3d, Fog, Light, Mesh, Mesh3d, MeshId, MeshMark, Meshes,
    NoFog, ObjError, Sky, Sun, UvScroll,
};
pub use savedata::{SaveData, SaveReader, SaveWriter};
pub use saves::{SUMMARY_MAX, SaveError, Saves, Slot, SlotInfo};
pub use scene::{
    AnimationPlayer, ColliderMarker, Collision, LoadMark, Loading, PropSpawn, Properties, Rotate,
    SceneError, SceneId, Scenes, SpawnPoint, Value,
};
pub use sheet::{Frames, SpriteAnimation, SpriteAnimationFinished, SpriteSheet};
pub use skin::Skin;
pub use text::{Align, FontId, TextStyle, VAlign};
pub use tilemap::{TileMap, TileMapError};
pub use timers::{Cooldown, Delay};
pub use tween::{Ease, Repeat, Tween};
pub use ui::{
    Anchor, Bar, Fade, FadeCovered, FadeFinished, Menu, MenuBack, MenuChanged, MenuChosen,
    MenuItem, MenuStyle, NineSlice, SafeArea, TextBox, TextBoxFinished, UiActions, UiInput,
    UiPlugin, Widget,
};

use bevy_app::{App, First, Last, Plugin};
use bevy_ecs::schedule::IntoScheduleConfigs;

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
        // Every entity gets a GlobalTransform: its place in the world after its parents'
        // transforms, which is what the renderer draws from. (Bevy's TransformPlugin with
        // a propagation system that skips what did not move: see `transform`.)
        app.add_plugins((
            bevy_time::TimePlugin,
            bevy_input::InputPlugin,
            transform::Ps2TransformPlugin,
        ));
        // What the game has decided about the screen, if anything.
        let asked = app.world().get_resource::<DisplaySettings>().copied();
        app.insert_resource(options::Asked(asked));
        let settings = asked.unwrap_or_default();
        #[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
        let settings = options::from_environment(settings);
        let display = render::Display::new(settings);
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
        app.insert_resource(display)
            .init_resource::<ClearColor>()
            .init_resource::<FrameStats>()
            .init_resource::<Meshes>()
            .init_resource::<render3d::Extra3d>()
            .init_resource::<Scenes>()
            .init_resource::<Levels>()
            .init_resource::<Audio>()
            .init_resource::<Light>()
            .init_resource::<Actions>()
            .init_resource::<Rng>()
            .init_resource::<jobs::Jobs>()
            .init_resource::<jobs::LateJobs>()
            .init_resource::<Overlaps>()
            .add_message::<OverlapStarted>()
            .add_message::<OverlapEnded>()
            .init_resource::<Camera2d>()
            .add_message::<SpriteAnimationFinished>()
            .add_message::<AnimationEvent>()
            .insert_resource(input::Controllers::open())
            .add_systems(First, input::read_controller)
            .add_systems(
                bevy_app::PreUpdate,
                actions::update.after(bevy_input::InputSystems),
            )
            .add_systems(bevy_app::PreUpdate, render::stamp_pre_update)
            .add_systems(
                bevy_app::PostUpdate,
                render::stamp_post_update
                    .before(scene::animate)
                    .before(scene::rotate)
                    .before(jobs::run)
                    .before(sheet::animate)
                    .before(bevy_transform::TransformSystems::Propagate),
            )
            // After the game's own Update systems, before transforms are passed down to children.
            // `jobs::run` moves tweens, delays and cooldowns, in a game that has any.
            .add_systems(
                bevy_app::PostUpdate,
                (scene::animate, scene::rotate, jobs::run)
                    .before(bevy_transform::TransformSystems::Propagate),
            )
            // Levels come and go at the start of a frame, so the game's own systems see a
            // new level complete; what an unload left behind is despawned before the
            // frame is drawn. Both systems return at once unless a level is being switched
            // or something was unloaded, and neither is ordered against anything: no
            // extra point at which commands are applied.
            .add_systems(bevy_app::PreUpdate, levels::run)
            .add_systems(bevy_app::PostUpdate, scene::despawn_unloaded)
            // Sprite animations: after the game's Update, so a change made there shows at once.
            .add_systems(bevy_app::PostUpdate, sheet::animate)
            // Moving textures: a step along, after the game's Update.
            .add_systems(bevy_app::PostUpdate, render3d::scroll)
            .add_systems(
                Last,
                (render::draw, audio::emit, audio::play, render::present).chain(),
            )
            .add_systems(Last, input::rumble)
            // Once every bone has its place for the frame, bend the meshes that follow bones.
            .add_systems(
                bevy_app::PostUpdate,
                skin::bend.after(bevy_transform::TransformSystems::Propagate),
            )
            // Once every camera has its place: which one is in use, blended and shaken
            // (in a game that has asked for either).
            .add_systems(
                bevy_app::PostUpdate,
                jobs::run_late.after(bevy_transform::TransformSystems::Propagate),
            )
            // And once every collider has its place: what overlaps what.
            .add_systems(
                bevy_app::PostUpdate,
                collide::overlaps.after(bevy_transform::TransformSystems::Propagate),
            )
            .set_runner(runner::run);
    }

    /// Runs when the app starts. Settings that arrived after the screen was opened did
    /// nothing: say so instead of leaving the game to wonder.
    fn finish(&self, app: &mut App) {
        let now = app.world().get_resource::<DisplaySettings>().copied();
        let opened_with = app.world_mut().remove_resource::<options::Asked>();
        if opened_with.is_some_and(|asked| asked.0 != now) {
            ps2_rt::println!(
                "DisplaySettings was inserted after Ps2Plugin: too late, the screen is open. Insert it first"
            );
        }
    }
}
