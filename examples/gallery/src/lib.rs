//! A prop gallery: five props made in Blender, shown one at a time on a turning stand.
//!
//! ```text
//! art/      Gallery.blend: the source, one collection per file below
//! assets/   what was exported, one file per collection, sorted by its prefix:
//!             levels/LVL_Gallery.glb         the room: a plinth, a floor, a camera, a sun
//!             props/PROP_Toadstool.glb       smooth shading, vertex colours
//!             props/PROP_Crate.glb           a texture
//!             props/PROP_Buoy.glb            three materials on one mesh, a "Bob" animation
//!             props/PROP_Lamp.glb            three objects with parents, see-through glass
//!             props/PROP_Fern.glb            shapes cut out of a texture, seen from both sides
//! src/      this file
//! ```
//!
//! Each prop shows one thing that carries over from Blender (see `docs/BLENDER.md`). The
//! code shows how to use props by hand rather than through a level's `PropSpawn` objects:
//! [`Scenes::load`] once for each, then [`Scenes::spawn_under`] to put one on an entity of
//! the game's own, and `despawn` on that entity to take it away again with everything
//! under it. The entity carries a [`Rotate`], the same component a `Rotate` property in
//! Blender gives an object.
//!
//! Where the stand is comes from the level: an empty there has a custom property of this
//! game's own, `Stand`, which the code finds through [`Scenes::objects`].
//!
//! D-pad left/right or L1/R1: previous and next prop. ✕: stop and start the turning.
//! Left stick: turn it by hand. (Keyboard, on the web and in the PC's window: left and
//! right arrows or Q/E, Space, A and D to turn.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and the props are shown
//! one after another, while the automatic checks note what they see. In the PC's window
//! and on the web page the gallery is the player's from the first frame instead; F1 (or
//! "Play by itself" on the page) starts it again, showing the props by itself.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    AlphaMode, AnimationPlayer, ClearColor, Color, Display, FrameStats, Mesh3d, Meshes, Ps2Plugin,
    Rotate, SceneId, Scenes, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const WALL: Color = Color(24, 22, 36);
/// The props, by the names of their collections without the `PROP_`.
const PROPS: [&str; 5] = ["Toadstool", "Crate", "Buoy", "Lamp", "Fern"];
/// Radians a second.
const SPIN: f32 = 0.9;
/// Frames each prop is shown for while the script runs, and when the checks run.
const SHOW_FRAMES: u32 = 30;
const CHECK_FRAME: u32 = 190;

/// What `setup` loaded, and which prop is on the stand.
#[derive(Resource)]
struct Gallery {
    props: Vec<SceneId>,
    stand: Vec3,
    shown: usize,
}

/// The entity the prop on show hangs under.
#[derive(Component)]
struct Holder;

#[derive(Component)]
enum Label {
    Name,
    Details,
}

/// What the checks saw while the script went through the props.
#[derive(Default)]
struct Seen {
    /// Most triangles drawn in a frame while each prop was on show.
    triangles: [u32; 5],
    texture: bool,
    see_through: bool,
    cut_out_both_sides: bool,
    bobbing: bool,
}

fn main() {
    println!("gallery");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(WALL))
        .add_systems(Startup, setup)
        .add_systems(Update, (browse, start_animations, labels).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    // The room, with its own camera and sun. It has no COL_ collection: nothing walks here.
    let room = scenes
        .load_level("Gallery", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the room: {error:?}"));
    scenes.spawn(room, &mut commands);
    // The object marked `Stand` in Blender says where props go.
    let stand = scenes
        .objects(room)
        .find(|(_, _, properties)| properties.has("Stand"))
        .map(|(_, at, _)| at.translation)
        .expect("the room has no object with a Stand property");
    let props = PROPS
        .iter()
        .map(|name| {
            scenes
                .load(&format!("props/PROP_{name}.scn"), &mut display, &mut meshes)
                .unwrap_or_else(|error| panic!("could not load {name}: {error:?}"))
        })
        .collect();
    println!(
        "video memory left for textures: {} KB",
        display.free_texture_kb()
    );
    let gallery = Gallery {
        props,
        stand,
        shown: 0,
    };
    show(&mut commands, &scenes, &gallery, Quat::IDENTITY, SPIN);
    commands.insert_resource(gallery);

    let top = display.screen.height as f32 / 2.0;
    commands.spawn((
        Label::Name,
        Text::new("", 3, Color(255, 240, 200)),
        Transform::from_xyz(0.0, top - 40.0, 0.0),
    ));
    commands.spawn((
        Label::Details,
        Text::new("", 1, Color(170, 170, 200)),
        Transform::from_xyz(0.0, -top + 30.0, 0.0),
    ));
}

/// Puts the gallery's current prop on a new holder at the stand.
fn show(commands: &mut Commands, scenes: &Scenes, gallery: &Gallery, turned: Quat, spin: f32) {
    let holder = commands
        .spawn((
            Holder,
            Rotate { speed: spin },
            Transform::from_translation(gallery.stand).with_rotation(turned),
        ))
        .id();
    scenes.spawn_under(gallery.props[gallery.shown], holder, commands);
}

/// Changes the prop, and stops, starts or turns the stand.
fn browse(
    mut commands: Commands,
    stats: Res<FrameStats>,
    time: Res<Time>,
    scenes: Res<Scenes>,
    mut gallery: ResMut<Gallery>,
    gamepads: Query<&Gamepad>,
    mut holders: Query<(Entity, &mut Transform, &mut Rotate), With<Holder>>,
) {
    let Ok((holder, mut at, mut rotate)) = holders.single_mut() else {
        return;
    };
    let mut step = 0;
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: the next prop every `SHOW_FRAMES` frames.
        if stats.frame > 0 && stats.frame.is_multiple_of(SHOW_FRAMES) {
            step = 1;
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        let pressed = |a, b| gamepad.just_pressed(a) || gamepad.just_pressed(b);
        if pressed(GamepadButton::DPadRight, GamepadButton::RightTrigger) {
            step = 1;
        }
        if pressed(GamepadButton::DPadLeft, GamepadButton::LeftTrigger) {
            step = PROPS.len() - 1;
        }
        if gamepad.just_pressed(GamepadButton::South) {
            rotate.speed = if rotate.speed == 0.0 { SPIN } else { 0.0 };
        }
        let stick = gamepad.left_stick().x;
        if stick.abs() > 0.2 {
            at.rotate_y(stick * 3.0 * time.delta_secs());
        }
    }
    if step != 0 {
        gallery.shown = (gallery.shown + step) % PROPS.len();
        // Despawning the holder takes the prop's entities with it; the new prop starts
        // turned the way the old one was.
        commands.entity(holder).despawn();
        show(&mut commands, &scenes, &gallery, at.rotation, rotate.speed);
    }
}

/// A prop that has animations plays its first one.
fn start_animations(
    scenes: Res<Scenes>,
    mut fresh: Query<&mut AnimationPlayer, Added<AnimationPlayer>>,
) {
    for mut player in &mut fresh {
        if scenes.animations(player.scene()).next().is_some() {
            player.play(0);
        }
    }
}

fn labels(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    gallery: Res<Gallery>,
    mut labels: Query<(&Label, &mut Text)>,
) {
    // The triangle count is last frame's, so keep the text fresh twice a second.
    if !gallery.is_changed() && stats.frame % 25 != 0 {
        return;
    }
    let scene = gallery.props[gallery.shown];
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Name => format!("< {} >", PROPS[gallery.shown]),
            Label::Details => format!(
                "{} OF {}   {} OBJECTS   {} ANIMATIONS   {} TRIANGLES ON SCREEN",
                gallery.shown + 1,
                PROPS.len(),
                scenes.object_count(scene),
                scenes.animations(scene).count(),
                stats.triangles
            ),
        };
    }
}

/// Notes what is on show every frame; reports once, at the start of frame `CHECK_FRAME`.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    gallery: Option<Res<Gallery>>,
    holders: Query<&Transform, With<Holder>>,
    players: Query<&AnimationPlayer, With<Holder>>,
    parts: Query<(&Name, &Mesh3d)>,
    mut seen: Local<Seen>,
) {
    let Some(gallery) = gallery else { return };
    let shown = gallery.shown;
    seen.triangles[shown] = seen.triangles[shown].max(stats.triangles);
    for (name, part) in &parts {
        match name.as_str() {
            "Crate" => seen.texture |= part.texture.is_some(),
            "Glass" => seen.see_through |= part.alpha_mode == AlphaMode::Blend,
            "Fern" => {
                seen.cut_out_both_sides |=
                    matches!(part.alpha_mode, AlphaMode::Cutout(_)) && part.double_sided
            }
            _ => {}
        }
    }
    if PROPS[shown] == "Buoy" {
        seen.bobbing |= players
            .iter()
            .any(|player| player.playing() == Some(0) && player.time > 0.1);
    }
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    println!("  {:?}", stats.profile);
    println!(
        "frame {}: showing {}, triangles while each was shown {:?}, work {} us",
        stats.frame, PROPS[shown], seen.triangles, stats.work_micros
    );
    t.check("five props are loaded", gallery.props.len() == PROPS.len());
    // The empty marked `Stand` sits on top of the plinth, 0.6 m up.
    t.check(
        "the stand is where the level's custom property says",
        (gallery.stand - Vec3::new(0.0, 0.6, 0.0)).length() < 0.001,
    );
    t.check(
        "one prop is on show, on the stand",
        holders.iter().count() == 1 && holders.iter().all(|at| at.translation == gallery.stand),
    );
    // Six changes in 190 frames: the script is on its second round, at the crate.
    t.check(
        "the script went all the way round",
        PROPS[shown] == "Crate" && seen.triangles.iter().all(|&count| count > 0),
    );
    t.check(
        "the stand turns the prop",
        holders
            .iter()
            .all(|at| at.rotation.angle_between(Quat::IDENTITY) > 0.5),
    );
    t.check(
        "a prop that is taken away leaves nothing behind",
        parts.iter().any(|(name, _)| name.as_str() == "Crate")
            && !parts.iter().any(|(name, _)| name.as_str() == "Toadstool"),
    );
    // The lamp has 284 triangles and the crate 12; the room is the same behind both.
    t.check(
        "a prop with more triangles puts more on screen",
        seen.triangles[3] >= seen.triangles[1] + 200,
    );
    t.check("the crate has its texture", seen.texture);
    t.check("the lamp's glass is see-through", seen.see_through);
    t.check(
        "the fern is cut out of its texture and seen from both sides",
        seen.cut_out_both_sides,
    );
    t.check("the buoy's animation plays", seen.bobbing);
    // The picture: the wall above the room, and something other than wall on the stand.
    let snap = Snapshot::take(&display.screen);
    let middle = display.screen.height / 2;
    t.check(
        "the prop is in the picture, in front of the wall",
        snap.pixel(8, 8) == WALL.pixel() && snap.pixel(320, middle) != WALL.pixel(),
    );
    t.report(); // the test runner stops here; the gallery is yours from now on
}
