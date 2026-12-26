//! Targets: hit queries, for shooting and for a blade. What is under the crosshair, which
//! entity a shot hits, and which are in a swing's reach.
//!
//! - **aiming** ([`View::aimed_at`]): the first thing under the middle of the screen,
//!   the level or a [`Collider`], and whose collider it is ([`FirstHit`]); the
//!   crosshair turns red over a target ([`aim`]);
//! - **a shot** ([`Overlaps::first_hit`] through [`View::aimed_at`]), with a
//!   [`HitFilter`]: it skips the shooter's own collider, passes through a trigger and a
//!   friend (a layer it does not see) and stops at a wall, so the target behind the
//!   wall is safe ([`fire`]);
//! - **a swing** ([`Overlaps::hits_in_capsule`]): a blade from the chest to its tip,
//!   swept from right to left in front of the player; the crates in front are hit, the
//!   one behind is not, and [`HitOnce`] counts each once although the blade is in it
//!   for several frames ([`swing`]);
//! - **aim assist** ([`Assist`]): while aiming, a target near the middle of the screen
//!   draws the aim onto itself and the stick turns more slowly over it; one further
//!   off does not ([`assist`]);
//! - **what the questions cost** ([`HitStats`]): queries and colliders tested, on screen;
//! - **debug drawing** (with the `debug` feature, on by default): each shot's line and
//!   where it stopped, and the blade, through [`DebugDraw`](bevy_ps2::DebugDraw).
//!
//! Right stick: aim. L2 held: aim closer; R2 while aiming: fire; R2 otherwise: swing.
//! (Mouse and keyboard on the web and in the PC's window: move the mouse to aim, hold
//! the right button to aim closer, left button to fire or swing.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames the controller
//! is ignored and a script aims, fires and swings, so that the automatic checks see the
//! same thing on every machine. In the PC's window and on the web page the aim is the
//! player's from the start; F1 (or "Play by itself" on the page) starts the script.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{EulerRot, Quat, Vec2, Vec3};
use bevy_ps2::{
    Assist, AssistHelp, Camera3d, ClearColor, Collider, Collision, Color, Display, FirstHit,
    FrameStats, HitFilter, HitOnce, HitStats, Mesh, Mesh3d, Meshes, Overlaps, Ps2Plugin, Quad,
    Text, View,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 225);
/// What a collider is, one bit each: the `layers` of [`Collider`]. The game decides.
const PLAYER: u16 = 1;
const TARGET: u16 = 2;
const FRIEND: u16 = 4;
const CRATE: u16 = 8;
const ZONE: u16 = 16;
/// Everything but friends: what a shot sees.
const SHOT: u16 = !FRIEND;
/// How far a shot reaches, in metres.
const REACH: f32 = 60.0;
/// Where the camera sits from the player's feet, turned with the aim: a little to the
/// right, above and behind; closer while aiming.
const SHOULDER: Vec3 = Vec3::new(0.25, 1.6, 3.0);
const SHOULDER_AIMING: Vec3 = Vec3::new(0.25, 1.6, 1.8);
/// The blade: from the chest, `BLADE` metres long, `EDGE` metres thick; a swing turns it
/// from 70° right to 70° left in `SWING_FRAMES` frames.
const CHEST: Vec3 = Vec3::new(0.0, 1.2, 0.0);
const BLADE: f32 = 1.5;
const EDGE: f32 = 0.2;
const SWING_FRAMES: u32 = 10;
/// The shooting targets, balls on the target layer; the second is behind a wall.
const TARGETS: [Vec3; 3] = [
    Vec3::new(0.0, 1.5, -8.0),
    Vec3::new(-4.0, 1.5, -10.0),
    Vec3::new(4.0, 1.5, -18.0),
];
/// A friend in the way of the shot at the third target: on a layer the shot does not see.
const FRIEND_AT: Vec3 = Vec3::new(2.5, 1.5, -10.0);
/// The wall that hides the third target: from low to high corner.
const WALL: (Vec3, Vec3) = (Vec3::new(2.0, 0.0, -14.5), Vec3::new(6.0, 3.0, -14.0));
/// Crates for the swing: two in front, one behind.
const CRATES: [Vec3; 3] = [
    Vec3::new(-0.8, 0.5, -1.2),
    Vec3::new(0.9, 0.5, -1.0),
    Vec3::new(0.0, 0.5, 1.6),
];
/// Frame at which the automatic checks run; a script plays until then.
const CHECK_FRAME: u32 = 300;
/// The script: from which frame it aims at what, and the frame it then fires on.
const SCRIPT: [(u32, Vec3, u32); 4] = [
    (20, TARGETS[0], 50),
    (70, TARGETS[1], 100),
    (120, TARGETS[2], 150),
    // Up into the sky: nothing is there.
    (170, Vec3::new(0.0, 60.0, -20.0), 200),
];
const SWING_AT: u32 = 230;
/// Aim assist in the script: from `ASSIST_FAR` the aim starts 0.25 radians to the right
/// of the first target (outside the cone: it stays), from `ASSIST_NEAR` 0.07 radians
/// (inside: it is drawn on), and from `ASSIST_END` it looks ahead and down again.
const ASSIST_FAR: u32 = 250;
const ASSIST_NEAR: u32 = 265;
const ASSIST_END: u32 = 282;
/// The assist's settings: the defaults, written out (any game picks its own).
const ASSIST: Assist = Assist {
    cone: 0.12,
    pull: 6.0,
    slow: 0.6,
    reach: REACH,
    prefer: bevy_ps2::AssistPrefer::Centre,
};

#[derive(Component)]
struct Player;

/// A target to shoot, and how often it was hit.
#[derive(Component, Default)]
struct Target {
    hits: u32,
}

#[derive(Component)]
struct Crate;

#[derive(Component)]
struct Crosshair;

#[derive(Component)]
struct Hud;

/// Where the player aims (radians; yaw 0 looks along −z), whether they aim closer, and
/// what they ask for this frame.
#[derive(Resource)]
struct Aim {
    yaw: f32,
    pitch: f32,
    close: bool,
    fire: bool,
    swing: bool,
    /// How fast the stick turns the aim, from last frame's assist (1: its usual speed).
    slow: f32,
}

impl Default for Aim {
    fn default() -> Self {
        Aim {
            yaw: 0.0,
            pitch: 0.0,
            close: false,
            fire: false,
            swing: false,
            slow: 1.0,
        }
    }
}

/// What has happened so far, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    /// What the crosshair is over.
    aimed: Option<FirstHit>,
    /// Every shot's start, end and result, in order.
    shots: Vec<(Vec3, Vec3, Option<FirstHit>)>,
    /// The frame the current swing began, and the blade's tip last frame.
    swing_from: Option<u32>,
    tip: Vec3,
    /// Crates the blade was in, frame by frame (counted again each frame), and the
    /// swings' memory of whom they hit.
    blade_touches: u32,
    swing: HitOnce,
    /// Crates hit, counted once a swing.
    crates_hit: u32,
    /// The blade this frame, for drawing.
    blade: Option<(Vec3, Vec3)>,
    /// This frame's assist, and for the checks: the aim's distance from the first
    /// target (radians across) on each frame of the scripted assist.
    help: Option<AssistHelp>,
    assist_far: Vec<f32>,
    assist_near: Vec<f32>,
    /// This frame's cost of the hit queries, and the most queries in one frame.
    work: HitStats,
    most_queries: u32,
    before: HitStats,
}

fn main() {
    println!("targets");
    let mut app = App::new();
    app.add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Aim>()
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (control, assist, look, aim, fire, swing, count, hud).chain(),
        )
        .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, draw.after(count));
    }
    app.run();
}

/// The level: a floor and a wall, as triangles to hit and meshes to see.
#[derive(Resource)]
struct Level(Collision);

/// The twelve triangles of a box from `low` to `high`, corners anticlockwise from outside.
fn block(low: Vec3, high: Vec3) -> [[Vec3; 3]; 12] {
    let corner = |i: usize| {
        Vec3::new(
            if i & 1 == 0 { low.x } else { high.x },
            if i & 2 == 0 { low.y } else { high.y },
            if i & 4 == 0 { low.z } else { high.z },
        )
    };
    const FACES: [[usize; 4]; 6] = [
        [1, 3, 7, 5],
        [0, 4, 6, 2],
        [2, 6, 7, 3],
        [0, 1, 5, 4],
        [4, 5, 7, 6],
        [0, 2, 3, 1],
    ];
    let mut triangles = [[Vec3::ZERO; 3]; 12];
    for (n, face) in FACES.iter().enumerate() {
        triangles[n * 2] = [corner(face[0]), corner(face[1]), corner(face[2])];
        triangles[n * 2 + 1] = [corner(face[0]), corner(face[2]), corner(face[3])];
    }
    triangles
}

fn setup(mut commands: Commands, mut meshes: ResMut<Meshes>, display: Res<Display>) {
    // The level: a floor and the wall, each a mesh to see and triangles to hit.
    let floor = (Vec3::new(-12.0, -0.5, -24.0), Vec3::new(12.0, 0.0, 6.0));
    let mut triangles = Vec::new();
    for ((low, high), color) in [(floor, Color(110, 150, 95)), (WALL, Color(160, 130, 110))] {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    commands.insert_resource(Level(Collision::from_triangles(triangles)));

    // The player: a box with a collider on its own layer. The camera stands behind it,
    // so a shot from the camera passes through it unless it is skipped.
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.8, 0.6)));
    commands
        .spawn((
            Player,
            Collider::cuboid(Vec3::new(0.3, 0.9, 0.3))
                .with_offset(Vec3::Y * 0.9)
                .with_layers(PLAYER, 0),
            Transform::IDENTITY,
        ))
        .with_child((
            Mesh3d::new(body, Color(240, 200, 60)),
            Transform::from_xyz(0.0, 0.9, 0.0),
        ));

    // Targets: balls on the target layer. Their mask is 0: they notice nothing
    // themselves, and the hit queries do not need it.
    let ball = meshes.add(Mesh::sphere(0.5, 6, 10));
    for at in TARGETS {
        commands.spawn((
            Target::default(),
            Collider::sphere(0.5).with_layers(TARGET, 0),
            Mesh3d::new(ball, Color(240, 240, 240)),
            Transform::from_translation(at),
        ));
    }
    // A friend in the line of fire, on a layer the shot does not see.
    commands.spawn((
        Collider::sphere(0.5).with_layers(FRIEND, 0),
        Mesh3d::new(ball, Color(90, 140, 240)),
        Transform::from_translation(FRIEND_AT),
    ));
    // A trigger every shot crosses: a volume to be in, not a thing to hit.
    commands.spawn((
        Collider::cuboid(Vec3::new(8.0, 3.0, 0.5))
            .with_layers(ZONE, 0)
            .as_trigger(),
        Transform::from_xyz(0.0, 3.0, -4.0),
    ));
    // Crates for the swing.
    let box_mesh = meshes.add(Mesh::cube(0.8));
    for at in CRATES {
        commands.spawn((
            Crate,
            Collider::cuboid(Vec3::splat(0.4)).with_layers(CRATE, 0),
            Mesh3d::new(box_mesh, Color(170, 120, 70)),
            Transform::from_translation(at),
        ));
    }

    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_translation(SHOULDER),
    ));
    // The crosshair: two thin rectangles at the middle of the screen.
    for size in [Vec2::new(14.0, 2.0), Vec2::new(2.0, 14.0)] {
        commands.spawn((
            Crosshair,
            Quad {
                size,
                color: Color(255, 255, 255),
            },
            Transform::IDENTITY,
        ));
    }
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// Where the camera is for an aim: behind the player, turned with the yaw.
fn camera_place(aim_yaw: f32, close: bool) -> Vec3 {
    let shoulder = if close { SHOULDER_AIMING } else { SHOULDER };
    Quat::from_rotation_y(aim_yaw) * shoulder
}

/// The yaw and pitch that put `point` in the middle of the screen. The camera's place
/// turns with the yaw, so a few rounds settle it.
fn aim_at(point: Vec3, close: bool) -> (f32, f32) {
    let mut yaw = 0.0;
    let mut pitch = 0.0;
    for _ in 0..6 {
        let way = point - camera_place(yaw, close);
        yaw = ps2_rt::float::atan2(-way.x, -way.z);
        pitch = ps2_rt::float::atan2(way.y, Vec2::new(way.x, way.z).length());
    }
    (yaw, pitch)
}

/// Turns the controller (or, during the first frames, the script) into an [`Aim`].
fn control(
    time: Res<Time>,
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut aim: ResMut<Aim>,
) {
    aim.fire = false;
    aim.swing = false;
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The assist: the aim is set at each start, then left to it.
        if (ASSIST_FAR..ASSIST_END).contains(&stats.frame) {
            aim.close = true;
            let (yaw, pitch) = aim_at(TARGETS[0], true);
            if stats.frame == ASSIST_FAR {
                (aim.yaw, aim.pitch) = (yaw - 0.25, pitch);
            } else if stats.frame == ASSIST_NEAR {
                (aim.yaw, aim.pitch) = (yaw - 0.07, pitch);
            }
            return;
        }
        // The script: aim (close) at each thing in turn, fire, then swing.
        aim.close = true;
        for (from, point, fire) in SCRIPT {
            if stats.frame >= from {
                (aim.yaw, aim.pitch) = aim_at(point, true);
            }
            aim.fire |= stats.frame == fire;
        }
        if stats.frame >= SWING_AT {
            aim.close = false;
            (aim.yaw, aim.pitch) = (0.0, -0.1);
        }
        aim.swing = stats.frame == SWING_AT;
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    // The right stick turns the aim, 2.5 radians a second at full tilt.
    let stick = gamepad.right_stick();
    let turn = if stick.length_squared() < 0.04 {
        Vec2::ZERO
    } else {
        stick * 2.5 * aim.slow * time.delta_secs()
    };
    aim.yaw -= turn.x;
    aim.pitch = (aim.pitch + turn.y).clamp(-1.2, 1.2);
    aim.close = gamepad.pressed(GamepadButton::LeftTrigger2);
    let pressed = gamepad.just_pressed(GamepadButton::RightTrigger2);
    aim.fire = pressed && aim.close;
    aim.swing = pressed && !aim.close;
}

/// Aim assist while aiming: a target in sight near the middle of the screen draws the
/// aim onto itself. It works on the aim the player commands (`Aim`'s yaw and pitch, the
/// camera's place worked out from them), not on the view drawn last frame.
fn assist(
    time: Res<Time>,
    stats: Res<FrameStats>,
    level: Res<Level>,
    mut aim: ResMut<Aim>,
    mut story: ResMut<Story>,
    targets: Query<&Transform, With<Target>>,
) {
    story.help = None;
    aim.slow = 1.0;
    if !aim.close {
        return;
    }
    let eye = camera_place(aim.yaw, true);
    let points = targets.iter().map(|target| target.translation);
    let help = ASSIST.help(
        eye,
        aim.yaw,
        aim.pitch,
        points,
        Some(&level.0),
        time.delta_secs(),
    );
    aim.yaw += help.turn.x;
    aim.pitch += help.turn.y;
    aim.slow = help.slow;
    story.help = Some(help);
    if bevy_ps2::self_play() && (ASSIST_FAR..ASSIST_END).contains(&stats.frame) {
        let off = aim_at(TARGETS[0], true).0 - aim.yaw;
        if stats.frame < ASSIST_NEAR {
            story.assist_far.push(off);
        } else {
            story.assist_near.push(off);
        }
    }
}

/// Puts the camera behind the player looking along the aim, and turns the player.
fn look(
    aim: Res<Aim>,
    mut cameras: Query<&mut Transform, (With<Camera3d>, Without<Player>)>,
    mut players: Query<&mut Transform, With<Player>>,
) {
    if let Ok(mut camera) = cameras.single_mut() {
        camera.translation = camera_place(aim.yaw, aim.close);
        camera.rotation = Quat::from_euler(EulerRot::YXZ, aim.yaw, aim.pitch, 0.0);
    }
    if let Ok(mut player) = players.single_mut() {
        player.rotation = Quat::from_rotation_y(aim.yaw);
    }
}

/// What is under the crosshair: the crosshair is red over a target.
///
/// `View` is the view the last frame was drawn from, which is what the player saw when
/// they pressed the button.
fn aim(
    view: Res<View>,
    level: Res<Level>,
    overlaps: Res<Overlaps>,
    mut story: ResMut<Story>,
    players: Query<Entity, With<Player>>,
    targets: Query<(), With<Target>>,
    mut crosshair: Query<&mut Quad, With<Crosshair>>,
) {
    let Ok(player) = players.single() else { return };
    let filter = HitFilter::mask(SHOT).skipping(player);
    story.aimed = view.aimed_at(&overlaps, Some(&level.0), REACH, filter);
    let on_target = story
        .aimed
        .and_then(|hit| hit.entity())
        .is_some_and(|entity| targets.contains(entity));
    for mut quad in &mut crosshair {
        quad.color = if on_target {
            Color(255, 60, 60)
        } else {
            Color(255, 255, 255)
        };
    }
}

/// R2 while aiming: the shot is what the crosshair is over. A target hit turns red.
fn fire(
    view: Res<View>,
    aim: Res<Aim>,
    mut story: ResMut<Story>,
    mut targets: Query<(&mut Target, &mut Mesh3d)>,
) {
    if !aim.fire {
        return;
    }
    let (from, direction) = view.screen_to_ray(Vec2::ZERO);
    let hit = story.aimed;
    story.shots.push((from, from + direction * REACH, hit));
    // The entity hit may be any collider the filter sees: ask whether it is a target.
    if let Some(entity) = hit.and_then(|hit| hit.entity())
        && let Ok((mut target, mut mesh)) = targets.get_mut(entity)
    {
        target.hits += 1;
        mesh.color = Color(230, 50, 50);
    }
}

/// R2 without aiming: a blade swings from right to left in front of the player. The
/// crates it meets are hit once each this swing, however many frames it is in them.
fn swing(
    stats: Res<FrameStats>,
    aim: Res<Aim>,
    overlaps: Res<Overlaps>,
    mut story: ResMut<Story>,
    players: Query<&Transform, With<Player>>,
    mut crates: Query<&mut Mesh3d, With<Crate>>,
    mut found: Local<Vec<Entity>>,
) {
    let Ok(player) = players.single() else { return };
    if aim.swing && story.swing_from.is_none() {
        story.swing_from = Some(stats.frame);
        story.swing.reset();
    }
    story.blade = None;
    let Some(began) = story.swing_from else {
        return;
    };
    let step = stats.frame - began;
    if step > SWING_FRAMES {
        story.swing_from = None;
        return;
    }
    // The blade's direction: from 70° right of the facing to 70° left.
    let angle = (70.0 - 140.0 * step as f32 / SWING_FRAMES as f32).to_radians();
    let facing = player.rotation * Quat::from_rotation_y(-angle);
    let hilt = player.translation + player.rotation * CHEST;
    let tip = hilt + facing * Vec3::new(0.0, -0.4, -BLADE);
    let filter = HitFilter::mask(CRATE);
    // The blade where it is, and the path of its tip since last frame: a fast swing
    // moves the tip further than the blade is thick.
    for (a, b) in [(hilt, tip), (if step == 0 { tip } else { story.tip }, tip)] {
        overlaps.hits_in_capsule(a, b, EDGE, filter, &mut found);
        for &entity in found.iter() {
            story.blade_touches += 1;
            if story.swing.first_time(entity) {
                story.crates_hit += 1;
                if let Ok(mut mesh) = crates.get_mut(entity) {
                    mesh.color = Color(250, 150, 40);
                }
            }
        }
    }
    story.tip = tip;
    story.blade = Some((hilt, tip));
}

/// The frame's cost of the hit queries.
fn count(mut story: ResMut<Story>) {
    let now = HitStats::total();
    story.work = now.since(story.before);
    story.before = now;
    story.most_queries = story.most_queries.max(story.work.queries);
}

/// Rewrites the line of text ten times a second.
fn hud(
    stats: Res<FrameStats>,
    story: Res<Story>,
    targets: Query<&Target>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let hit = targets.iter().filter(|target| target.hits > 0).count();
    let under = match story.aimed {
        Some(FirstHit::Collider(hit)) => format!("{:.1} M", hit.distance),
        Some(FirstHit::Level(hit)) => format!("WALL {:.1} M", hit.distance),
        None => "NOTHING".into(),
    };
    let assist = if story.help.is_some_and(|help| help.target.is_some()) {
        "  ASSIST"
    } else {
        ""
    };
    text.text = format!(
        "TARGETS {hit}/3  CRATES {}  {under}  QUERIES {} TESTED {}{assist}",
        story.crates_hit, story.work.queries, story.work.shapes
    );
}

/// Each shot's line and where it stopped, and the blade.
#[cfg(feature = "debug")]
fn draw(story: Res<Story>, mut debug: ResMut<bevy_ps2::DebugDraw>) {
    for (from, to, hit) in &story.shots {
        debug.first_hit(*from, *to, hit.as_ref(), Color(255, 230, 90));
    }
    if let Some((hilt, tip)) = story.blade {
        debug.capsule_between(hilt, tip, EDGE, Color(255, 255, 255));
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    overlaps: Res<Overlaps>,
    level: Option<Res<Level>>,
    view: Res<View>,
    players: Query<Entity, With<Player>>,
    targets: Query<(Entity, &Target, &Transform)>,
    crates: Query<(Entity, &Transform), With<Crate>>,
) {
    let Some(level) = level else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let Ok(player) = players.single() else { return };
    println!(
        "frame {}: {} shots {:?}, {} crates hit ({} touches), most hit queries in a frame {}, \
         this frame {:?}, work {} us",
        stats.frame,
        story.shots.len(),
        story
            .shots
            .iter()
            .map(|(.., hit)| hit.map(|hit| (hit.entity().is_some(), hit.distance())))
            .collect::<Vec<_>>(),
        story.crates_hit,
        story.blade_touches,
        story.most_queries,
        story.work,
        stats.work_micros
    );
    let target_at = |at: Vec3| {
        targets
            .iter()
            .find(|(.., place)| place.translation == at)
            .map(|(entity, target, _)| (entity, target.hits))
    };
    let shot = |n: usize| story.shots.get(n).and_then(|(.., hit)| *hit);

    t.check("four shots were fired", story.shots.len() == 4);
    // The first two shots: each hits its target on its near side, which faces back.
    for (n, &aimed_at) in TARGETS[..2].iter().enumerate() {
        let from = story.shots.get(n).map_or(Vec3::ZERO, |shot| shot.0);
        let expected = (aimed_at - from).length() - 0.5;
        t.check(
            "a shot at a target hits that target, at its near side",
            shot(n).is_some_and(|hit| {
                hit.entity() == target_at(aimed_at).map(|(entity, _)| entity)
                    && (hit.distance() - expected).abs() < 0.05
                    && hit.normal().dot(from - hit.point()) > 0.0
            }),
        );
    }
    t.check(
        "the targets shot were hit once each and turned red",
        target_at(TARGETS[0]).is_some_and(|(_, hits)| hits == 1)
            && target_at(TARGETS[1]).is_some_and(|(_, hits)| hits == 1),
    );
    // The third: through the trigger and the friend, stopped by the wall.
    t.check(
        "a shot at the target behind the wall passes the friend and the trigger and stops at the wall",
        shot(2).is_some_and(|hit| {
            matches!(hit, FirstHit::Level(_))
                && (hit.point().z - WALL.1.z).abs() < 0.01
                && hit.normal().z > 0.99
        }) && target_at(TARGETS[2]).is_some_and(|(_, hits)| hits == 0),
    );
    t.check(
        "a shot into the sky meets nothing",
        story.shots.len() == 4 && shot(3).is_none(),
    );
    // The shooter: the camera is behind the player, so the same shot without skipping
    // the player meets the player first, a few metres from the camera.
    let line = |n: usize| {
        story
            .shots
            .get(n)
            .map_or((Vec3::ZERO, Vec3::Y), |shot| (shot.0, shot.1))
    };
    let (from, to) = line(0);
    let own = overlaps.first_hit(
        Some(&level.0),
        from,
        to - from,
        REACH,
        HitFilter::mask(SHOT),
    );
    t.check(
        "the shooter's own collider is met unless it is skipped",
        own.is_some_and(|hit| hit.entity() == Some(player) && hit.distance() < 3.0),
    );
    // Without the level, the target behind the wall is found through it.
    let (from, to) = line(2);
    // And the friend and the trigger were really in that shot's way: a filter that
    // sees them meets them first.
    let friend = overlaps.ray_colliders(from, to - from, REACH, HitFilter::mask(FRIEND));
    let zone = overlaps.ray_colliders(
        from,
        to - from,
        REACH,
        HitFilter::mask(SHOT).skipping(player).with_triggers(),
    );
    t.check(
        "the friend and the trigger were in the way of the shot at the wall",
        friend.is_some_and(|hit| hit.distance < 13.0)
            && zone.is_some_and(|hit| friend.is_some_and(|f| hit.distance < f.distance)),
    );
    let through = overlaps.ray_colliders(from, to - from, REACH, HitFilter::mask(TARGET));
    t.check(
        "colliders alone are found through the wall",
        through.is_some_and(|hit| Some(hit.entity) == target_at(TARGETS[2]).map(|(e, _)| e)),
    );
    // The swing.
    let crate_at = |n: usize| {
        crates
            .iter()
            .find(|(_, at)| at.translation == CRATES[n])
            .map(|(entity, _)| entity)
    };
    t.check(
        "the swing hit the two crates in front, once each, and not the one behind",
        story.crates_hit == 2
            && crate_at(0).is_some_and(|e| story.swing.contains(e))
            && crate_at(1).is_some_and(|e| story.swing.contains(e))
            && crate_at(2).is_some_and(|e| !story.swing.contains(e)),
    );
    t.check(
        "the blade was in the crates on several frames",
        story.blade_touches > 2,
    );
    // Aiming now (the script looks ahead and a little down): the floor, not a target.
    let aimed = view.aimed_at(
        &overlaps,
        Some(&level.0),
        REACH,
        HitFilter::mask(SHOT).skipping(player),
    );
    t.check(
        "the crosshair finds the floor when no target is under it",
        aimed.is_some_and(|hit| hit.entity().is_none() && hit.normal().y > 0.99),
    );
    // Each question tests only the colliders whose boxes it crosses, not all ten.
    t.check(
        "hit queries were counted, and tested few colliders",
        story.most_queries >= 1 && story.most_queries <= 4 && story.work.shapes < 10,
    );
    // Aim assist: outside the cone the aim stayed where it was put; inside, it was
    // drawn onto the target, closer every frame and never past it.
    t.check(
        "aim assist leaves a target outside its cone alone",
        story.assist_far.len() > 5
            && story
                .assist_far
                .iter()
                .all(|&off| (off - 0.25).abs() < 1e-4),
    );
    let near = &story.assist_near;
    t.check(
        "aim assist draws the aim onto a target inside its cone, without going past",
        near.len() > 10
            && near.first().is_some_and(|&off| off < 0.07)
            && near
                .windows(2)
                .all(|pair| pair[1] <= pair[0] && pair[1] >= 0.0)
            && near.last().is_some_and(|&off| off < 0.02),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the aim is yours from now on
}
