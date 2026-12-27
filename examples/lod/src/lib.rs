//! Tower Watch: versions by distance. A runner walks up to a tower from 200 m away and
//! back again.
//!
//! - **streamed versions** ([`Tiles::prop_lods`]): the tower is four files,
//!   `PROP_Tower` (the finest) to `PROP_Tower_LOD3` (a box); the one drawn is chosen by
//!   its distance (20, 45 and 90 m), with a margin of 8 m so that standing at a switch
//!   does not make it flicker; only the versions near the distance are in memory, so
//!   the finest is not loaded while the tower is far; beyond 150 m (its `LodHide`
//!   property) nothing is drawn and nothing is loaded;
//! - **versions in memory** ([`Lod`]): a pillar beside the tower made in code with six
//!   meshes (any number now) and [`Lod::hide_beyond`], switched by its distance from the
//!   camera.
//!
//! The left stick runs (WASD on a PC and the web). On the console and in the tests, for
//! the first [`CHECK_FRAME`] frames a script runs instead.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::Gamepad;
use bevy_math::Vec3;
use bevy_ps2::{
    Camera3d, Character, ClearColor, Color, Display, FrameStats, Lod, Mesh, Mesh3d, Meshes,
    Ps2Plugin, Scenes, Text, TileCoord, Tiles,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(170, 200, 230);
const STEP: f32 = 0.02;
const SPEED: f32 = 12.0;
/// The tower (make-assets.py puts it 8 m to the side of the runner's line).
const TOWER: Vec3 = Vec3::new(0.0, 0.0, 8.0);
const START: Vec3 = Vec3::new(-200.0, 0.0, 0.0);
/// The nearest the runner comes, then it turns back.
const TURN: f32 = -4.0;
const VERSIONS: [f32; 3] = [20.0, 45.0, 90.0];
const HIDE: f32 = 150.0;
const MARGIN: f32 = 8.0;
/// The runner stops this many frames at 45 m on the way in, swaying 3 m to and fro.
const SWAY_FRAMES: u32 = 60;
const CHECK_FRAME: u32 = 1900;
const LEVEL: TileCoord = TileCoord::new(0, 0);
/// The pillar's six meshes take over at these distances from the camera; beyond the
/// last it is not drawn.
const PILLAR: Vec3 = Vec3::new(4.0, 0.0, 14.0);
const PILLAR_STEPS: [f32; 5] = [25.0, 40.0, 60.0, 85.0, 115.0];
const PILLAR_HIDE: f32 = 160.0;

#[derive(Component)]
struct Runner {
    character: Character,
}

#[derive(Component)]
struct Pillar;

#[derive(Component)]
struct Hud;

#[derive(Resource, Default)]
struct Story {
    turned: bool,
    swayed: bool,
    sway_left: u32,
    /// The tower's versions drawn in the order they came (4: none drawn).
    shown: Vec<usize>,
    sway_changes: u32,
    /// The tower about 120 m away (both ways): which versions were in memory.
    far: Option<[bool; 4]>,
    /// The most versions in memory at once.
    most_versions: u32,
    /// At the start (200 m): any version in memory.
    start_loaded: Option<bool>,
    /// The pillar's levels in the order they came (6: hidden).
    pillar: Vec<usize>,
    last_x: f32,
}

fn main() {
    println!("lod");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .insert_resource(
            Tiles::level("Lookout")
                .load_radius(250.0)
                .spawn_radius(170.0)
                .hysteresis(MARGIN)
                .prop_lods("Tower", &VERSIONS)
                .prop_budget(3, 4, 96),
        )
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (run, watch, hud).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, display: Res<Display>) {
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.7, 0.6)));
    commands
        .spawn((
            Runner {
                character: Character::default(),
            },
            Transform::from_translation(START),
        ))
        .with_children(|runner| {
            runner.spawn((
                Mesh3d::new(body, Color(220, 180, 40)),
                Transform::from_xyz(0.0, 0.85, 0.0),
            ));
        });
    // The pillar: six meshes, each a little lower than the one before, all in memory.
    let finest = meshes.add(Mesh::cuboid(Vec3::new(1.0, 6.0, 1.0)));
    let mut lod = Lod::new(finest);
    for (n, distance) in PILLAR_STEPS.iter().enumerate() {
        let mesh = meshes.add(Mesh::cuboid(Vec3::new(1.0, 5.0 - n as f32 * 0.5, 1.0)));
        lod = lod.then(mesh, *distance);
    }
    commands.spawn((
        Pillar,
        Mesh3d::new(finest, Color(120, 120, 200)),
        lod.hide_beyond(PILLAR_HIDE),
        Transform::from_translation(PILLAR + Vec3::Y * 3.0),
    ));
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 0.5,
            far: 300.0,
        },
        Transform::from_translation(START + Vec3::new(-8.0, 4.0, 6.0)),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// The tower's distance from the feet.
fn distance(feet: Vec3) -> f32 {
    (TOWER - feet).length()
}

#[allow(clippy::too_many_arguments)]
fn run(
    mut tiles: ResMut<Tiles>,
    scenes: Res<Scenes>,
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    gamepads: Query<&Gamepad>,
    mut runners: Query<(&mut Runner, &mut Transform), Without<Camera3d>>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok((mut runner, mut at)) = runners.single_mut() else {
        return;
    };
    let mut feet = at.translation;
    tiles.center_on(feet);
    if !tiles.is_loaded(LEVEL) {
        return;
    }
    let script = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    let mut velocity = Vec3::ZERO;
    if script {
        // 45 m from the tower (8 m to the side of the line), on the way in.
        let sway_at = TOWER.x - ps2_rt::float::sqrt(VERSIONS[1] * VERSIONS[1] - TOWER.z * TOWER.z);
        if !story.swayed && feet.x >= sway_at {
            story.swayed = true;
            story.sway_left = SWAY_FRAMES;
        }
        if feet.x >= TURN {
            story.turned = true;
        }
        if story.sway_left > 0 {
            let phase = (SWAY_FRAMES - story.sway_left) as f32 * 0.2;
            let target = sway_at + 3.0 * bevy_math::ops::sin(phase);
            velocity = Vec3::X * ((target - feet.x) / STEP).clamp(-SPEED, SPEED);
            story.sway_left -= 1;
        } else if !story.turned {
            velocity = Vec3::X * SPEED;
        } else if feet.x > START.x {
            velocity = Vec3::NEG_X * SPEED;
        }
    } else if let Some(gamepad) = gamepads.iter().next() {
        let stick = gamepad.left_stick();
        velocity = Vec3::new(stick.x, 0.0, -stick.y) * SPEED;
    }
    feet = runner
        .character
        .walk(tiles.collision(&scenes), feet, velocity, false, STEP);
    at.translation = feet;
    story.last_x = feet.x;
    if let Ok(mut camera) = cameras.single_mut() {
        *camera = Transform::from_translation(feet + Vec3::new(-9.0, 5.0, 7.0))
            .looking_at(feet + Vec3::new(4.0, 1.0, 0.0), Vec3::Y);
    }
}

fn watch(
    tiles: Res<Tiles>,
    scenes: Res<Scenes>,
    mut story: ResMut<Story>,
    runners: Query<&Transform, With<Runner>>,
    pillars: Query<&Lod, With<Pillar>>,
) {
    // The pillar is there from the first frame; the level takes a few on a console.
    if let Ok(lod) = pillars.single()
        && story.pillar.last() != Some(&lod.level())
    {
        story.pillar.push(lod.level());
    }
    let (Ok(at), Some(level)) = (runners.single(), tiles.scene_of(LEVEL)) else {
        return;
    };
    let feet = at.translation;
    let tower = scenes.object_named(level, "Tower");
    let shown = tower
        .and_then(|object| tiles.prop_shown(LEVEL, object))
        .unwrap_or(4);
    if story.shown.last() != Some(&shown) {
        story.shown.push(shown);
        if story.sway_left > 0 {
            story.sway_changes += 1;
        }
    }
    let loaded: [bool; 4] = core::array::from_fn(|v| tiles.prop_loaded("Tower", v));
    story.most_versions = story
        .most_versions
        .max(loaded.iter().filter(|&&l| l).count() as u32);
    if story.start_loaded.is_none() {
        story.start_loaded = Some(loaded.iter().any(|&l| l));
    }
    let d = distance(feet);
    if (118.0..122.0).contains(&d) && story.shown.len() > 1 {
        let far = story.far.get_or_insert([false; 4]);
        for (seen, now) in far.iter_mut().zip(loaded) {
            *seen |= now;
        }
    }
}

fn hud(stats: Res<FrameStats>, story: Res<Story>, mut texts: Query<&mut Text, With<Hud>>) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let version = story.shown.last().copied().unwrap_or(4);
    text.text = if version == 4 {
        "TOWER: NOT DRAWN".into()
    } else {
        format!("TOWER VERSION {version}")
    };
}

fn checks(stats: Res<FrameStats>, tiles: Res<Tiles>, story: Res<Story>) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let s = tiles.stats();
    let mut t = Checks::new();
    println!(
        "frame {}: back at x = {:.1}; tower versions {:?} (4: none), {} changes while swaying at 45 m; \
         at 120 m in memory {:?}; at the start {:?}; at most {} versions at once; pillar {:?}; \
         swaps {}, stand-ins now {}; heap per version at most {} B, video {} KB; waits {}, over budget {}, errors {}",
        stats.frame,
        story.last_x,
        story.shown,
        story.sway_changes,
        story.far,
        story.start_loaded,
        story.most_versions,
        story.pillar,
        s.swaps,
        s.stand_ins,
        s.prop_heap,
        s.prop_video_kb,
        s.waits,
        s.over_budget,
        s.errors
    );
    t.check(
        "the runner went to the tower and back",
        story.turned && story.last_x <= START.x + 1.0,
    );
    t.check(
        "the tower went through its versions in and out again: none, 3, 2, 1, 0, 1, 2, 3, none",
        story.shown == [4, 3, 2, 1, 0, 1, 2, 3, 4],
    );
    t.check(
        "standing at 45 m and swaying 3 m, the version did not flicker",
        story.swayed && story.sway_left == 0 && story.sway_changes == 0,
    );
    t.check(
        "far away (200 m, beyond its 150 m) no version was in memory",
        distance(START) > HIDE + MARGIN && story.start_loaded == Some(false),
    );
    t.check(
        "at 120 m only the coarsest version was in memory, never the finest",
        story.far == Some([false, false, false, true]),
    );
    t.check(
        "never more than three versions in memory, in their budgets",
        story.most_versions <= 3 && s.over_budget == 0 && s.waits == 0 && s.errors == 0,
    );
    t.check(
        "the pillar's Lod went through all six meshes and was hidden far away",
        // (The first entry is from before the first frame's choice.)
        story.pillar.get(1) == Some(&6)
            && (0..=6).all(|level| story.pillar.contains(&level))
            && story.pillar.last() == Some(&6),
    );
    t.check("something was drawn", stats.triangles > 10);
    t.report();
}
