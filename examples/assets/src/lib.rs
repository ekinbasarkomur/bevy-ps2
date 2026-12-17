//! A game's files: a model, a picture and a sound loaded by name at run time.
//!
//! The same three calls work wherever the game runs: over the network during development,
//! from the run folder on a PC, preloaded by the page on the web, and from the disc when
//! the game is built into a disc image (`./x ps2 assets --release --iso`).
#![no_std]
extern crate alloc;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{
    Audio, Camera3d, ClearColor, Color, Display, FrameStats, Mesh3d, Meshes, Ps2Plugin, Text,
};
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const BACKGROUND: Color = Color(120, 170, 220);
const CHECK_FRAME: u32 = 20;

#[derive(Resource, Default)]
struct Loaded {
    model: bool,
    picture: bool,
    sound: bool,
    missing_is_error: bool,
}

#[derive(Component)]
struct Turning;

fn main() {
    println!("assets");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Loaded>()
        .add_systems(Startup, setup)
        .add_systems(Update, turn)
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Meshes>,
    mut display: ResMut<Display>,
    mut audio: ResMut<Audio>,
    mut loaded: ResMut<Loaded>,
) {
    let tree = meshes.load_obj("tree.obj");
    let bark = display.load_image_asset("tree.qoi");
    let chime = audio.load_wav("chime.wav");
    if let Err(error) = &tree {
        println!("tree.obj: {error:?}");
    }
    *loaded = Loaded {
        model: tree.is_ok(),
        picture: bark.is_ok(),
        sound: chime.is_some(),
        missing_is_error: meshes.load_obj("nothere.obj").is_err(),
    };
    if let Some(chime) = chime {
        audio.play(chime, 255);
    }

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 2.2, 9.0).looking_at(Vec3::new(0.0, 1.4, 0.0), Vec3::Y),
    ));
    if let (Ok(tree), Ok(bark)) = (tree, bark) {
        // A small wood: the same model five times, textured.
        for (x, z, scale) in [
            (0.0f32, 0.0f32, 1.3f32),
            (-3.0, -1.5, 1.0),
            (3.0, -1.0, 1.1),
            (-1.6, 2.0, 0.8),
            (1.8, 2.2, 0.7),
        ] {
            commands.spawn((
                Mesh3d::new(tree, Color(255, 255, 255)).textured(bark),
                Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(scale)),
                Turning,
            ));
        }
    }
    commands.spawn((
        Text::new("tree.obj  tree.qoi  chime.wav", 2, Color(20, 40, 70)),
        Transform::from_xyz(0.0, -215.0, 0.0),
    ));
}

fn turn(stats: Res<FrameStats>, mut trees: Query<&mut Transform, With<Turning>>) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    for mut transform in &mut trees {
        transform.rotate_y(0.01);
    }
}

fn checks(stats: Res<FrameStats>, display: Res<Display>, loaded: Res<Loaded>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: {} triangles, work {} us",
        stats.frame, stats.triangles, stats.work_micros
    );
    t.check("the model file loaded", loaded.model);
    t.check("the picture file loaded", loaded.picture);
    t.check("the sound file loaded", loaded.sound);
    t.check("a missing file is an error", loaded.missing_is_error);
    t.check("the models are drawn", stats.triangles > 20);

    let snap = Snapshot::take(&display.screen);
    let half_h = display.screen.height as i32 / 2;
    let at = |x: i32, y: i32| snap.pixel((320 + x) as u32, (half_h - y) as u32) & 0x00FF_FFFF;
    let channels = |p: u32| [p & 0xFF, p >> 8 & 0xFF, p >> 16 & 0xFF];
    // The middle tree: leaves (green) above the centre, trunk (brown) below it.
    let green =
        |p: u32| channels(p)[1] > channels(p)[0] + 15 && channels(p)[1] > channels(p)[2] + 15;
    let brown =
        |p: u32| channels(p)[0] > channels(p)[1] + 10 && channels(p)[1] > channels(p)[2] + 10;
    t.check(
        "leaves are textured green",
        green(at(0, 60)) || green(at(4, 50)),
    );
    t.check(
        "the trunk is textured brown",
        (-110..-30).any(|y| brown(at(0, y))),
    );
    t.check(
        "sky around the trees",
        at(-300, 200) == BACKGROUND.pixel() & 0x00FF_FFFF,
    );
    t.report();
}
