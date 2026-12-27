//! Walker: a character and a third-person camera for a game on foot, on a small level
//! made in code.
//!
//! - **the character** ([`Character`]) is an upright capsule
//!   ([`CharacterShape::Capsule`]) moved by sweeps: up by a step, forward sliding along
//!   walls, down to the floor. It climbs the stairs, is stopped by a beam at head height,
//!   and **crouches** under it ([`Character::crouch`]): let go of ○ under the beam and it
//!   stays down until there is room to stand. A **ledge guard** (`max_drop`) keeps it
//!   from walking off the high platform: pushed at the edge it stops, pushed along it it
//!   slides. A jump is never held back;
//! - **the camera** ([`FollowCamera`]) follows behind. The right stick turns it round
//!   and **tilts** it up and down (`tilt`); L2 held brings it **over the shoulder**
//!   (`aim`, `aim_place`). It is kept out of walls by a **ball** swept from the
//!   character's head (`ball`), so the picture's near edge never cuts into a wall, and it
//!   eases back out with a **spring** (`spring`);
//! - **hiding** ([`Hidden`]): when a wall brings the camera into the character's head,
//!   the character and everything under it are not drawn.
//!
//! The game walks the character itself here, on purpose: one system reads the
//! controller and calls [`Character::crouch`] and [`Character::walk`], so that each of
//! those calls and what goes into it is in sight. That is the layer under the
//! components. `examples/motor` is the same kind of level walked by a `MoveIntent`
//! with no such system, and `examples/actors` adds the controller as a component.
//!
//! Left stick or d-pad: walk (R1 held: run). Right stick: look round and up and down.
//! ✕: jump. ○ held: crouch. L2 held: aim. (Keyboard and mouse, on the web and in the
//! PC's window: W A S D walk, the mouse looks, Space is ✕, V is ○, E is R1, the right
//! mouse button is L2.)
//!
//! On the console and in the tests a recorded controller plays the first [`CHECK_FRAME`]
//! frames, so that the automatic checks see the same thing on every machine. In the PC's
//! window and on the web page the controller is the player's from the start; F1 (or
//! "Play by itself" on the page) starts the recording from the beginning.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Camera3d, Character, CharacterShape, ClearColor, Clock, Collision, Color, Controllers, Display,
    DisplaySettings, FollowCamera, FrameStats, Hidden, Mesh, Mesh3d, Meshes, Port, Ps2Plugin,
    Recording, SceneId, Scenes, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 185, 220);
/// Metres a second: walking, running (R1 held) and crouched.
const WALK: f32 = 4.0;
const RUN: f32 = 6.5;
const CROUCHED: f32 = 2.5;
/// Where the feet start.
const START: Vec3 = Vec3::new(0.0, 0.0, 9.0);
/// The camera looks at a point this high above the feet (below the beam, so that a
/// crouched character's head is not in it).
const HEAD: f32 = 0.9;
/// The ball that keeps the camera out of walls: the lens's near distance.
const CAMERA_RADIUS: f32 = 0.3;
/// Nearer than this to the head, the character is hidden.
const TOO_NEAR: f32 = 0.8;

/// The boxes of the level: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 3] = [
    // The ground.
    (
        Vec3::new(-12.0, -0.5, -14.0),
        Vec3::new(12.0, 0.0, 12.0),
        Color(100, 150, 95),
    ),
    // A beam 1.25 m above the ground, held up by nothing: crouch to pass under it.
    (
        Vec3::new(-2.5, 1.25, 4.0),
        Vec3::new(2.5, 1.55, 6.0),
        Color(130, 100, 80),
    ),
    // The high platform, 2 m up.
    (
        Vec3::new(-3.0, 0.0, -8.0),
        Vec3::new(3.0, 2.0, -4.0),
        Color(170, 160, 150),
    ),
];
/// Stairs up to the platform: eight steps, each 0.25 m higher and 0.5 m deep.
const STEPS: usize = 8;

/// The script's frames, counted from its start: where each part ends and what is
/// checked there.
mod at {
    /// The hidden box is shown here, and counted.
    pub const GHOST_HIDDEN: u32 = 8;
    pub const GHOST_SHOWN: u32 = 9;
    pub const GHOST_COUNTED: u32 = 13;
    /// Walking into the beam, standing.
    pub const BEAM: u32 = 80;
    /// Crouched under it (○ let go at 105).
    pub const UNDER: u32 = 115;
    /// Out the other side (at 155), and on: standing again.
    pub const STOOD: u32 = 165;
    /// Up the stairs and on to the far edge of the platform.
    pub const EDGE: u32 = 355;
    /// Along the edge.
    pub const ALONG: u32 = 395;
    /// The camera tilted with the right stick, and back.
    pub const TILTED: u32 = 415;
    pub const UNTILTED: u32 = 435;
    /// L2 held.
    pub const AIMED: u32 = 475;
    /// Jumped off the far edge (at 495) and landed.
    pub const LANDED: u32 = 576;
    /// Backed into the platform's wall: the camera is in the head.
    pub const HIDDEN: u32 = 636;
    /// Walked away: the camera is back out.
    pub const SHOWN: u32 = 686;
}
const CHECK_FRAME: u32 = 690;

/// What the recorded controller does, part by part (the frames above).
fn script() -> Recording {
    use GamepadButton::{East, LeftTrigger2, South};
    let (up, down) = (Vec2::Y, Vec2::NEG_Y);
    Recording::new()
        .wait(20) // 0: stands
        .stick(0.0, 1.0, 60) // 20: into the beam, standing
        .state(up, Vec2::ZERO, &[East], 25) // 80: crouched, under it
        .wait(10) // 105: ○ let go under the beam
        .stick(0.0, 1.0, 40) // 115: out the other side
        .stick(0.0, 1.0, 200) // 155: up the stairs, to the far edge
        .stick(0.7, 0.7, 40) // 355: at the edge, along it
        .state(Vec2::ZERO, up, &[], 20) // 395: look up: the camera goes down
        .state(Vec2::ZERO, down, &[], 20) // 415: and back
        .hold(LeftTrigger2, 40) // 435: aim
        .wait(20) // 475
        .state(up, Vec2::ZERO, &[South], 1) // 495: jump off the edge
        .stick(0.0, 1.0, 35) // 496
        .wait(45) // 531
        .stick(0.0, -1.0, 60) // 576: back into the platform's wall
        .stick(0.0, 1.0, 50) // 636: away again
        .wait(10) // 686
}

#[derive(Resource)]
struct Level(SceneId);

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Ghost;

#[derive(Component)]
struct Hud;

/// What the player (or the recording) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    walk: Vec2,
    run: bool,
    jump: bool,
    crouch: bool,
    aim: bool,
}

/// The run so far, for the checks.
#[derive(Resource, Default)]
struct Story {
    /// The frame the recording started on, if it has.
    start: Option<u32>,
    /// Frames on which the camera's ball was in a wall: must stay 0.
    camera_inside: u32,
    /// The triangles drawn with the box hidden.
    ghost_hidden: u32,
    results: Vec<(&'static str, bool)>,
}

fn main() {
    println!("walker");
    App::new()
        // The frame clock: every run moves by the same steps, so the checks can be tight.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Intent>()
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (start_script, control, walk, aim, hide, hud).chain(),
        )
        .add_systems(First, checks)
        .run();
}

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

/// Every box of the level, the stairs' too.
fn boxes() -> Vec<(Vec3, Vec3, Color)> {
    let mut all: Vec<_> = BLOCKS.to_vec();
    for step in 0..STEPS {
        let (near, high) = (-0.5 * step as f32, 0.25 * (step + 1) as f32);
        let shade = 150 + 8 * step as u8;
        all.push((
            Vec3::new(-1.5, 0.0, near - 0.5),
            Vec3::new(1.5, high, near),
            Color(shade, shade, shade - 10),
        ));
    }
    all
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut meshes: ResMut<Meshes>,
    mut controllers: ResMut<Controllers>,
    mut story: ResMut<Story>,
    display: Res<Display>,
) {
    // The level: each box is a mesh to see and twelve triangles to bump into. Handing the
    // triangles to `Scenes` gives them a `SceneId`, which the camera is told about.
    let mut triangles = Vec::new();
    for (low, high, color) in boxes() {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    let level = scenes.add_collision(Collision::from_triangles(triangles));
    commands.insert_resource(Level(level));

    // The character: a capsule that will not walk off a drop of more than a metre.
    // Its transform is where its feet are; the body and the head are its children, so
    // `Hidden` on it hides them too.
    let character = Character {
        shape: CharacterShape::Capsule,
        max_drop: Some(1.0),
        crouch_height: 1.0,
        ..Character::default()
    };
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.1, 0.4)));
    let head = meshes.add(Mesh::cube(0.4));
    let player = commands
        .spawn((Player, character, Transform::from_translation(START)))
        .with_child((
            Mesh3d::new(body, Color(240, 200, 60)),
            Transform::from_xyz(0.0, 0.75, 0.0),
        ))
        .with_child((
            Mesh3d::new(head, Color(250, 220, 180)),
            Transform::from_xyz(0.0, 1.5, 0.0),
        ))
        .id();

    // The camera: the right stick of controller 1 turns and tilts it, L2 brings it over
    // the shoulder (see `aim`), a ball keeps it out of walls, a spring eases it.
    let mut follow = FollowCamera::new(player)
        .at(6.0, 3.0)
        .stick(Port::ONE)
        .tilt(1.5)
        .aim_place(1.8, 0.5)
        .walls(level)
        .ball(CAMERA_RADIUS)
        .spring();
    follow.look_height = HEAD;
    follow.speed = 8.0;
    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: CAMERA_RADIUS,
            far: 60.0,
        },
        follow,
        // Where it wants to be, so it starts at rest.
        Transform::from_translation(START + Vec3::new(0.0, 3.0, 6.0)),
    ));

    // A box that starts hidden, to show that `Hidden` leaves out what is under it: the
    // checks count the picture's triangles with it hidden and shown.
    let ghost = meshes.add(Mesh::cube(1.0));
    commands
        .spawn((Ghost, Hidden, Transform::from_xyz(2.5, 1.0, 10.0)))
        .with_child((Mesh3d::new(ghost, Color(230, 80, 80)), Transform::IDENTITY));

    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
    if bevy_ps2::self_play() {
        controllers.play(Port::ONE, script());
        story.start = Some(0);
    }
}

/// F1 (or "Play by itself") once the game has begun: the recording from the start.
fn start_script(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut controllers: ResMut<Controllers>,
    mut players: Query<(&mut Transform, &mut Character), With<Player>>,
) {
    if story.start.is_some() || !bevy_ps2::self_play() {
        return;
    }
    controllers.play(Port::ONE, script());
    story.start = Some(stats.frame + 1);
    if let Ok((mut at, mut character)) = players.single_mut() {
        at.translation = START;
        at.rotation = Quat::IDENTITY;
        character.crouching = false;
    }
}

/// Reads controller 1. (The right stick is read by the camera itself.)
fn control(gamepads: Query<&Gamepad>, mut intent: ResMut<Intent>) {
    *intent = Intent::default();
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut stick = gamepad.left_stick();
    if stick.length_squared() < 0.04 {
        stick = gamepad.dpad();
    }
    intent.walk = stick.clamp_length_max(1.0);
    intent.run = gamepad.pressed(GamepadButton::RightTrigger);
    intent.jump = gamepad.just_pressed(GamepadButton::South);
    intent.crouch = gamepad.pressed(GamepadButton::East);
    intent.aim = gamepad.pressed(GamepadButton::LeftTrigger2);
}

/// Walks the character: "up" on the stick is away from the camera, along the ground.
/// `Character::walk` does the rest: walls, stairs, the beam, the ledge, gravity.
fn walk(
    time: Res<Time>,
    intent: Res<Intent>,
    level: Res<Level>,
    scenes: Res<Scenes>,
    cameras: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
    mut players: Query<(&mut Transform, &mut Character), With<Player>>,
) {
    let (Ok(eye), Ok((mut at, mut character)), Some(collision)) = (
        cameras.single(),
        players.single_mut(),
        scenes.collision(level.0),
    ) else {
        return;
    };
    let away = (eye.rotation * Vec3::NEG_Z)
        .with_y(0.0)
        .try_normalize()
        .unwrap_or(Vec3::NEG_Z);
    let right = Vec3::new(-away.z, 0.0, away.x);
    // ○ held: down. Let go: up, if there is room above.
    let crouched = character.crouch(collision, at.translation, intent.crouch);
    let speed = if crouched {
        CROUCHED
    } else if intent.run {
        RUN
    } else {
        WALK
    };
    let velocity = (away * intent.walk.y + right * intent.walk.x) * speed;
    let seconds = time.delta_secs();
    at.translation = character.walk(collision, at.translation, velocity, intent.jump, seconds);
    // Face the way it walks.
    if velocity.length_squared() > 0.01 {
        let facing = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.normalize());
        at.rotation = at.rotation.slerp(facing, (10.0 * seconds).min(1.0));
    }
}

/// L2 held: the camera goes to its place over the shoulder (it eases there itself).
fn aim(intent: Res<Intent>, mut cameras: Query<&mut FollowCamera>) {
    for mut camera in &mut cameras {
        let wanted = if intent.aim { 1.0 } else { 0.0 };
        if camera.aim != wanted {
            camera.aim = wanted;
        }
    }
}

/// A wall right behind the character brings the camera into its head: then it is not
/// drawn, rather than seen from the inside.
fn hide(
    mut commands: Commands,
    cameras: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
    players: Query<(Entity, &Transform, Has<Hidden>), With<Player>>,
) {
    let (Ok(eye), Ok((player, at, hidden))) = (cameras.single(), players.single()) else {
        return;
    };
    let near = eye.translation.distance(at.translation + Vec3::Y * HEAD) < TOO_NEAR;
    if near && !hidden {
        commands.entity(player).insert(Hidden);
    } else if !near && hidden {
        commands.entity(player).remove::<Hidden>();
    }
}

fn hud(
    stats: Res<FrameStats>,
    players: Query<(&Character, Has<Hidden>), With<Player>>,
    cameras: Query<&FollowCamera>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let (Ok((character, hidden)), Ok(camera), Ok(mut text)) =
        (players.single(), cameras.single(), texts.single_mut())
    else {
        return;
    };
    let word = |on: bool, word: &'static str| if on { word } else { "" };
    text.text = format!(
        "{} {} {} {}",
        word(character.crouching, "CROUCHED"),
        word(character.held_at_ledge, "LEDGE"),
        word(camera.aiming > 0.5, "AIM"),
        word(hidden, "HIDDEN"),
    );
}

/// Runs at the start of every frame: notes what the camera and the character did last
/// frame, checks each part at its frame, and reports at [`CHECK_FRAME`].
#[allow(clippy::too_many_arguments)]
fn checks(
    mut commands: Commands,
    stats: Res<FrameStats>,
    level: Option<Res<Level>>,
    scenes: Res<Scenes>,
    mut story: ResMut<Story>,
    players: Query<(&Transform, &Character, Has<Hidden>), With<Player>>,
    cameras: Query<(&Transform, &FollowCamera), Without<Player>>,
    ghosts: Query<Entity, With<Ghost>>,
) {
    let (Some(level), Some(start)) = (level, story.start) else {
        return;
    };
    let (Some(collision), Ok((at, character, hidden)), Ok((eye, camera))) = (
        scenes.collision(level.0),
        players.single(),
        cameras.single(),
    ) else {
        return;
    };
    let Some(frame) = stats.frame.checked_sub(start) else {
        return;
    };
    if frame > CHECK_FRAME {
        return;
    }
    story.camera_inside += collision.overlap_ball(eye.translation, CAMERA_RADIUS - 0.01) as u32;
    let feet = at.translation;
    let head = feet + Vec3::Y * HEAD;
    let ghost_hidden = story.ghost_hidden;
    let mut results = core::mem::take(&mut story.results);
    let mut note = |name: &'static str, ok: bool| {
        if !ok {
            println!(
                "frame {frame}: {name}: feet {feet:?}, crouching {}, held {}, camera at {:?} \
                 (pitch {}, aiming {})",
                character.crouching,
                character.held_at_ledge,
                eye.translation,
                camera.pitch,
                camera.aiming
            );
        }
        results.push((name, ok));
    };
    match frame {
        at::GHOST_HIDDEN => {
            story.ghost_hidden = stats.triangles;
            for ghost in &ghosts {
                commands.entity(ghost).remove::<Hidden>();
            }
        }
        at::GHOST_SHOWN => {}
        at::GHOST_COUNTED => {
            let before = ghost_hidden;
            note(
                "a hidden box and what is under it are not drawn; shown, they are",
                stats.triangles >= before + 4,
            );
            for ghost in &ghosts {
                commands.entity(ghost).despawn();
            }
        }
        at::BEAM => note(
            "standing, the capsule is stopped by the beam at head height",
            (feet.z - (6.0 + character.radius)).abs() < 0.05 && !character.crouching,
        ),
        at::UNDER => note(
            "crouched under the beam, it stays down when ○ is let go",
            character.crouching && feet.z > 4.0 && feet.z < 6.0 && feet.y.abs() < 0.01,
        ),
        at::STOOD => note(
            "past the beam it stands up",
            !character.crouching && feet.z < 3.7,
        ),
        at::EDGE => note(
            "up the stairs and held at the platform's far edge by the ledge guard",
            character.grounded
                && character.held_at_ledge
                && (feet.y - 2.0).abs() < 0.01
                && feet.z >= -8.0
                && feet.z < -7.5,
        ),
        at::ALONG => note(
            "pushed along the edge, it slides along it and stays up",
            character.grounded && (feet.y - 2.0).abs() < 0.01 && feet.x > 1.0 && feet.z >= -8.0,
        ),
        at::TILTED => note(
            "the right stick up tilts the camera down",
            camera.pitch < -0.3 && eye.translation.y < feet.y + 2.0,
        ),
        at::UNTILTED => note("and down tilts it back", camera.pitch.abs() < 0.15),
        at::AIMED => {
            let pivot_distance = (eye.translation - head).length();
            note(
                "L2 held brings the camera close, over the shoulder",
                camera.aiming == 1.0 && pivot_distance > 1.5 && pivot_distance < 2.3,
            )
        }
        at::LANDED => note(
            "a jump off the edge is not held back",
            character.grounded && feet.y.abs() < 0.01 && feet.z < -8.3,
        ),
        at::HIDDEN => note(
            "backed into a wall, the camera comes into the head and the character is hidden",
            hidden && eye.translation.distance(head) < TOO_NEAR,
        ),
        at::SHOWN => note(
            "walking away, the camera eases back out and the character is shown",
            !hidden && eye.translation.distance(head) > 3.0,
        ),
        _ => {}
    }
    story.results = results;
    if frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: feet {:?}, camera {:?}, {} triangles, work {} us",
        stats.frame, feet, eye.translation, stats.triangles, stats.work_micros
    );
    for &(name, ok) in &story.results {
        t.check(name, ok);
    }
    t.check("every part was checked", story.results.len() == 12);
    t.check(
        "the camera's ball was never in a wall",
        story.camera_inside == 0,
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the controller is yours from now on
}
