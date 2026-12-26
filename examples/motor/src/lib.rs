//! Motor: characters moved by components alone. No system here calls
//! `Character::walk`: each character has a [`MoveIntent`], something writes what it
//! wants into it, and the engine walks it.
//!
//! - **the player** (yellow): `control` copies the controller into its `MoveIntent`.
//!   [`MoveRelativeTo`] makes "up" on the stick away from the camera, wherever the
//!   camera has been swung to, and [`FaceMovement`] turns it the way it goes. Its
//!   [`Character`] is a capsule with a ledge guard, as in `examples/walker`: it stops
//!   at a beam, crouches under it, climbs the stairs and is held at the platform's edge;
//! - **the patrol** (blue): `patrol` writes the same component from a list of places.
//!   It walks up a ramp, drops off its end, runs back and hops at the start of each
//!   lap. Its `Character` is the usual one, which `MoveIntent` brings with it;
//! - **the hopper** (green): asks for a jump every frame, so it hops for ever;
//! - **the statue** (grey, in the air): a `Character` without a `MoveIntent`. Nothing
//!   moves it: the engine walks only what asks to be walked.
//!
//! What they are doing comes back as components and messages: `watch` reads
//! [`CharacterState`] through `Changed<CharacterState>` (and the words on the screen
//! are from it), `tally` counts [`Jumped`], [`Landed`] and [`HeldAtLedge`].
//!
//! Left stick or d-pad: walk (R1 held: run). Right stick: swing the camera round.
//! ✕: jump. ○ held: crouch. (Keyboard and mouse, on the web and in the PC's window:
//! W A S D walk, the mouse looks, Space is ✕, V is ○, E is R1.)
//!
//! On the console and in the tests a recorded controller plays the first [`CHECK_FRAME`]
//! frames, so that the automatic checks see the same thing on every machine. In the PC's
//! window and on the web page the controller is the player's from the start; F1 (or
//! "Play by itself" on the page) starts the recording from the beginning.
#![no_std]
extern crate alloc;
use alloc::{format, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Camera3d, Character, CharacterShape, CharacterState, ClearColor, Clock, Collision, Color,
    Controllers, Display, DisplaySettings, FaceMovement, FollowCamera, FrameStats, HeldAtLedge,
    Jumped, Landed, Mesh, Mesh3d, Meshes, MoveIntent, MoveRelativeTo, Port, Ps2Plugin, Recording,
    Scenes, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 185, 220);
/// Where each character's feet start.
const PLAYER_START: Vec3 = Vec3::new(0.0, 0.0, 9.0);
const HOPPER_START: Vec3 = Vec3::new(-7.0, 0.0, 7.0);
const STATUE: Vec3 = Vec3::new(-7.0, 3.0, 2.0);

/// The boxes of the level: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 4] = [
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
    // The block at the top of the patrol's ramp, 1.5 m up.
    (
        Vec3::new(7.0, 0.0, -1.0),
        Vec3::new(9.0, RAMP_TOP, 1.0),
        Color(160, 150, 170),
    ),
];
/// Stairs up to the platform: eight steps, each 0.25 m higher and 0.5 m deep.
const STEPS: usize = 8;
/// The ramp: from the ground at z = 6 up to the block at z = 1, between x = 7 and 9.
const RAMP_TOP: f32 = 1.5;

/// Where the patrol goes, in turn, and whether it runs there: up the ramp, off the
/// block's far end, round and back.
const ROUTE: [(Vec3, bool); 5] = [
    (Vec3::new(8.0, 0.0, 8.0), false),
    (Vec3::new(8.0, 0.0, -0.3), false),
    (Vec3::new(8.0, 0.0, -3.5), false),
    (Vec3::new(10.5, 0.0, -3.5), false),
    (Vec3::new(10.5, 0.0, 8.0), true),
];

/// The script's frames, counted from its start: where each part ends and what is
/// checked there.
mod at {
    /// Walking into the beam, standing.
    pub const BEAM: u32 = 80;
    /// Crouched under it (○ let go at 105).
    pub const UNDER: u32 = 115;
    /// Out the other side (at 155), then running.
    pub const RUN_FROM: u32 = 165;
    pub const RUN_TO: u32 = 185;
    /// Up the stairs and on to the far edge of the platform.
    pub const EDGE: u32 = 355;
    /// Jumped off the far edge (at 365): in the air.
    pub const JUMPED: u32 = 370;
    /// And landed.
    pub const LANDED: u32 = 441;
    /// The camera swung round with the right stick; then the left stick pushed up.
    pub const SWUNG: u32 = 561;
    pub const AWAY: u32 = 591;
}
const CHECK_FRAME: u32 = 610;

/// What the recorded controller does, part by part (the frames above).
fn script() -> Recording {
    use GamepadButton::{East, RightTrigger, South};
    let up = Vec2::Y;
    Recording::new()
        .wait(20) // 0: stands
        .stick(0.0, 1.0, 60) // 20: into the beam, standing
        .state(up, Vec2::ZERO, &[East], 25) // 80: crouched, under it
        .wait(10) // 105: ○ let go under the beam
        .stick(0.0, 1.0, 40) // 115: out the other side
        .state(up, Vec2::ZERO, &[RightTrigger], 30) // 155: runs
        .stick(0.0, 1.0, 170) // 185: up the stairs, to the far edge
        .wait(10) // 355
        .state(up, Vec2::ZERO, &[South], 1) // 365: jumps off the edge
        .stick(0.0, 1.0, 35) // 366
        .wait(40) // 401
        .state(Vec2::ZERO, Vec2::X, &[], 100) // 441: the camera swings round
        .wait(20) // 541
        .stick(0.0, 1.0, 30) // 561: up on the stick: away from the camera
        .wait(19) // 591
}

/// Who a character is: for the words on the screen and the counts.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Cast {
    Player = 0,
    Patrol = 1,
    Hopper = 2,
}

/// The patrol's own state: the place of [`ROUTE`] it is going to, and the laps done.
#[derive(Component)]
struct Patrol {
    next: usize,
    laps: u32,
}

impl Default for Patrol {
    /// Standing at the first place, on its way to the second.
    fn default() -> Patrol {
        Patrol { next: 1, laps: 0 }
    }
}

/// A `Character` that nothing moves.
#[derive(Component)]
struct Statue;

#[derive(Component)]
struct Hud;

/// The run so far, for the checks. The lists of three are by [`Cast`].
#[derive(Resource, Default)]
struct Story {
    /// The frame the recording started on, if it has.
    start: Option<u32>,
    jumped: [u32; 3],
    landed: [u32; 3],
    /// The fastest landing of each, in metres a second.
    hardest: [f32; 3],
    held: u32,
    /// How often each one's `CharacterState` was seen changed.
    changes: [u32; 3],
    /// The player's states, in the order they came.
    states: Vec<CharacterState>,
    /// Which states the patrol has been in.
    patrol_ran: bool,
    patrol_fell: bool,
    /// The highest the patrol's feet have been.
    patrol_top: f32,
    /// The player's z when it began to run, and where it and the camera were when
    /// the stick was pushed after the swing.
    run_from: f32,
    swung: (Vec3, Vec3),
    results: Vec<(&'static str, bool)>,
}

fn main() {
    println!("motor");
    App::new()
        // The frame clock: every run moves by the same steps, so the checks can be tight.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (start_script, control, patrol, hop, tally, watch, hud).chain(),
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

/// The ramp: its six corners, and its slope and two sides as triangles of them.
fn ramp() -> (Vec<Vec3>, Vec<[u16; 3]>) {
    let corners = vec![
        Vec3::new(7.0, 0.0, 6.0),
        Vec3::new(9.0, 0.0, 6.0),
        Vec3::new(7.0, 0.0, 1.0),
        Vec3::new(9.0, 0.0, 1.0),
        Vec3::new(7.0, RAMP_TOP, 1.0),
        Vec3::new(9.0, RAMP_TOP, 1.0),
    ];
    (corners, vec![[0, 1, 5], [0, 5, 4], [0, 4, 2], [1, 3, 5]])
}

/// A body and a head under `parent`, whose `Transform` is where the feet are.
fn figure(commands: &mut Commands, meshes: &mut Meshes, parent: Entity, color: Color) {
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.1, 0.4)));
    let head = meshes.add(Mesh::cube(0.4));
    // The nose shows which way it faces: −z is the front.
    let nose = meshes.add(Mesh::cube(0.12));
    commands.entity(parent).with_children(|parts| {
        parts.spawn((
            Mesh3d::new(body, color),
            Transform::from_xyz(0.0, 0.75, 0.0),
        ));
        parts.spawn((
            Mesh3d::new(head, Color(250, 220, 180)),
            Transform::from_xyz(0.0, 1.5, 0.0),
        ));
        parts.spawn((
            Mesh3d::new(nose, Color(200, 90, 70)),
            Transform::from_xyz(0.0, 1.5, -0.25),
        ));
    });
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut meshes: ResMut<Meshes>,
    mut controllers: ResMut<Controllers>,
    mut story: ResMut<Story>,
    display: Res<Display>,
) {
    // The level: each box is a mesh to see and twelve triangles to bump into, the ramp
    // four. Handed to `Scenes`, it is the one level there is, and every `MoveIntent`
    // finds it by itself.
    let mut triangles = Vec::new();
    for (low, high, color) in boxes() {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    let (corners, faces) = ramp();
    triangles.extend(faces.iter().map(|face| face.map(|i| corners[i as usize])));
    let mesh = meshes.add(Mesh::new(corners, faces));
    commands.spawn((Mesh3d::new(mesh, Color(180, 170, 190)), Transform::IDENTITY));
    let level = scenes.add_collision(Collision::from_triangles(triangles));

    // The player: a capsule that will not walk off a drop of more than a metre. The
    // controller is copied into its `MoveIntent` by `control`.
    let player = commands
        .spawn((
            Cast::Player,
            MoveIntent::default(),
            FaceMovement::default(),
            Character {
                shape: CharacterShape::Capsule,
                max_drop: Some(1.0),
                ..Character::default()
            },
            Transform::from_translation(PLAYER_START),
        ))
        .id();
    figure(&mut commands, &mut meshes, player, Color(240, 200, 60));

    // The camera, and the stick read relative to it.
    let mut follow = FollowCamera::new(player)
        .at(6.0, 3.0)
        .stick(Port::ONE)
        .walls(level);
    follow.look_height = 0.9;
    let camera = commands
        .spawn((
            Camera3d {
                fov_degrees: 60.0,
                near: 0.3,
                far: 60.0,
            },
            follow,
            Transform::from_translation(PLAYER_START + Vec3::new(0.0, 3.0, 6.0)),
        ))
        .id();
    commands.entity(player).insert(MoveRelativeTo(camera));

    // The patrol: `MoveIntent` brings the usual `Character` with it. Slower to turn.
    let walker = commands
        .spawn((
            Cast::Patrol,
            Patrol::default(),
            MoveIntent::default().speeds(3.0, 6.0, 1.5),
            FaceMovement { turn_speed: 6.0 },
            Transform::from_translation(ROUTE[0].0),
        ))
        .id();
    figure(&mut commands, &mut meshes, walker, Color(90, 130, 230));

    // The hopper.
    let hopper = commands
        .spawn((
            Cast::Hopper,
            MoveIntent::default(),
            Transform::from_translation(HOPPER_START),
        ))
        .id();
    figure(&mut commands, &mut meshes, hopper, Color(110, 200, 110));

    // The statue: a `Character` and no `MoveIntent`. It stays in the air.
    let statue = commands
        .spawn((
            Statue,
            Character::default(),
            Transform::from_translation(STATUE),
        ))
        .id();
    figure(&mut commands, &mut meshes, statue, Color(150, 150, 150));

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

/// F1 (or "Play by itself") once the game has begun: the recording from the start,
/// with everyone back where they began.
fn start_script(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut controllers: ResMut<Controllers>,
    mut cast: Query<(
        &Cast,
        &mut Transform,
        &mut Character,
        &mut MoveIntent,
        Option<&mut Patrol>,
    )>,
    mut cameras: Query<&mut Transform, (With<FollowCamera>, Without<Cast>)>,
) {
    if story.start.is_some() || !bevy_ps2::self_play() {
        return;
    }
    controllers.play(Port::ONE, script());
    *story = Story {
        start: Some(stats.frame + 1),
        ..Story::default()
    };
    for (who, mut at, mut character, mut intent, patrol) in &mut cast {
        *at = Transform::from_translation(match who {
            Cast::Player => PLAYER_START,
            Cast::Patrol => ROUTE[0].0,
            Cast::Hopper => HOPPER_START,
        });
        (character.crouching, character.rising) = (false, 0.0);
        intent.stop();
        if let Some(mut patrol) = patrol {
            *patrol = Patrol::default();
        }
    }
    for mut eye in &mut cameras {
        eye.translation = PLAYER_START + Vec3::new(0.0, 3.0, 6.0);
    }
}

/// The player's part: the controller, copied into the `MoveIntent`. That is all.
fn control(gamepads: Query<&Gamepad>, mut players: Query<(&Cast, &mut MoveIntent)>) {
    let Some(pad) = gamepads.iter().next() else {
        return;
    };
    for (who, mut intent) in &mut players {
        if *who != Cast::Player {
            continue;
        }
        let mut stick = pad.left_stick();
        if stick.length_squared() < 0.04 {
            stick = pad.dpad();
        }
        intent.wish = stick;
        intent.run = pad.pressed(GamepadButton::RightTrigger);
        intent.jump = pad.just_pressed(GamepadButton::South);
        intent.crouch = pad.pressed(GamepadButton::East);
    }
}

/// The patrol's part: the same component, written from its list of places. A hop at
/// the start of each lap.
fn patrol(mut walkers: Query<(&Transform, &mut MoveIntent, &mut Patrol)>) {
    for (at, mut intent, mut patrol) in &mut walkers {
        let (to, run) = ROUTE[patrol.next];
        intent.run = run;
        if intent.head_for(at.translation, to) < 0.3 {
            patrol.next = (patrol.next + 1) % ROUTE.len();
            if patrol.next == 1 {
                patrol.laps += 1;
                intent.jump = true;
            }
        }
    }
}

/// The hopper's part: a jump asked for every frame is made whenever its feet are down.
fn hop(mut hoppers: Query<(&Cast, &mut MoveIntent)>) {
    for (who, mut intent) in &mut hoppers {
        if *who == Cast::Hopper {
            intent.jump = true;
        }
    }
}

/// Counts the messages of the frame before, by who they are about.
fn tally(
    mut jumped: MessageReader<Jumped>,
    mut landed: MessageReader<Landed>,
    mut held: MessageReader<HeldAtLedge>,
    cast: Query<&Cast>,
    mut story: ResMut<Story>,
) {
    for jump in jumped.read() {
        if let Ok(&who) = cast.get(jump.entity) {
            story.jumped[who as usize] += 1;
        }
    }
    for landing in landed.read() {
        if let Ok(&who) = cast.get(landing.entity) {
            story.landed[who as usize] += 1;
            story.hardest[who as usize] = story.hardest[who as usize].max(landing.speed);
        }
    }
    story.held += held.read().count() as u32;
}

/// Sees each change of state once, when it happens: `Changed<CharacterState>` finds
/// only the characters whose state is new.
fn watch(
    changed: Query<(&Cast, &CharacterState, &Transform), Changed<CharacterState>>,
    all: Query<(&Cast, &Transform)>,
    mut story: ResMut<Story>,
) {
    for (&who, &state, _) in &changed {
        story.changes[who as usize] += 1;
        match who {
            Cast::Player => story.states.push(state),
            Cast::Patrol => {
                story.patrol_ran |= state == CharacterState::Running;
                story.patrol_fell |= state == CharacterState::Falling;
            }
            Cast::Hopper => {}
        }
    }
    for (&who, at) in &all {
        if who == Cast::Patrol {
            story.patrol_top = story.patrol_top.max(at.translation.y);
        }
    }
}

fn hud(
    stats: Res<FrameStats>,
    story: Res<Story>,
    cast: Query<(&Cast, &CharacterState, Option<&Patrol>)>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let mut words = [CharacterState::Idle; 3];
    let mut laps = 0;
    for (&who, &state, patrol) in &cast {
        words[who as usize] = state;
        laps = patrol.map_or(laps, |patrol| patrol.laps);
    }
    text.text = format!(
        "YOU {:?}  PATROL {:?} LAP {}  HOPS {}",
        words[0], words[1], laps, story.jumped[2]
    );
}

/// Runs at the start of every frame: checks each part at its frame, and reports at
/// [`CHECK_FRAME`].
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    time: Res<Time>,
    mut story: ResMut<Story>,
    cast: Query<(&Cast, &Transform, &Character, &CharacterState, &MoveIntent)>,
    patrols: Query<&Patrol>,
    cameras: Query<&Transform, With<FollowCamera>>,
    statues: Query<(&Transform, &Character, Has<CharacterState>), With<Statue>>,
) {
    let Some(start) = story.start else {
        return;
    };
    let Some(frame) = stats.frame.checked_sub(start) else {
        return;
    };
    if frame > CHECK_FRAME {
        return;
    }
    let find = |wanted: Cast| cast.iter().find(|found| *found.0 == wanted);
    let (Some(player), Some(walker), Some(hopper), Ok(eye)) = (
        find(Cast::Player),
        find(Cast::Patrol),
        find(Cast::Hopper),
        cameras.single(),
    ) else {
        return;
    };
    let (_, at, character, &state, intent) = player;
    let feet = at.translation;
    let front = at.rotation * Vec3::NEG_Z;
    let story = &mut *story;
    let mut results = core::mem::take(&mut story.results);
    let mut note = |name: &'static str, ok: bool| {
        if !ok {
            println!(
                "frame {frame}: {name}: feet {feet:?}, front {front:?}, {state:?}, camera at {:?}",
                eye.translation
            );
        }
        results.push((name, ok));
    };
    // Along the ground and of length 1, or nothing.
    let level = |v: Vec3| v.with_y(0.0).normalize_or_zero();
    match frame {
        at::BEAM => note(
            "moved by its MoveIntent alone, the player walks into the beam and is stopped",
            (feet.z - (6.0 + character.radius)).abs() < 0.05 && state == CharacterState::Walking,
        ),
        at::UNDER => note(
            "crouched under the beam, it stays down when the intent no longer asks",
            state == CharacterState::Crouching && !intent.crouch && feet.z > 4.0 && feet.z < 6.0,
        ),
        at::RUN_FROM => story.run_from = feet.z,
        at::RUN_TO => {
            let covered = story.run_from - feet.z;
            let frames = (at::RUN_TO - at::RUN_FROM) as f32;
            note(
                "with run on it is Running, at its run speed",
                state == CharacterState::Running
                    && (covered - intent.run_speed * frames * time.delta_secs()).abs() < 0.02,
            )
        }
        at::EDGE => note(
            "up the stairs and held at the platform's far edge, which a message told once",
            character.grounded
                && character.held_at_ledge
                && (feet.y - 2.0).abs() < 0.01
                && feet.z >= -8.0
                && feet.z < -7.5
                && story.held == 1,
        ),
        at::JUMPED => note(
            "a jump asked for in one frame is made, taken from the intent and told",
            state.airborne() && !intent.jump && story.jumped[0] == 1 && story.landed[0] == 0,
        ),
        at::LANDED => note(
            "it lands below the platform, and the landing says how hard",
            state == CharacterState::Idle
                && feet.y.abs() < 0.01
                && feet.z < -8.3
                && story.landed[0] == 1
                && story.hardest[0] > 9.0,
        ),
        at::SWUNG => story.swung = (feet, eye.translation),
        at::AWAY => {
            let (from, eye_then) = story.swung;
            let (went, away) = (level(feet - from), level(from - eye_then));
            note(
                "with the camera swung round, up on the stick is away from the camera",
                (feet - from).length() > 1.5
                    && went.dot(away) > 0.97
                    && went.dot(Vec3::NEG_Z) < 0.8,
            );
            note(
                "and it has turned to face the way it goes",
                front.dot(went) > 0.99,
            );
        }
        _ => {}
    }
    story.results = results;
    if frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: player {:?} {:?}, patrol {:?}, jumps {:?}, landings {:?} (hardest {:?}), \
         changes {:?}, work {} us",
        stats.frame,
        feet,
        story.states,
        walker.1.translation,
        story.jumped,
        story.landed,
        story.hardest,
        story.changes,
        stats.work_micros
    );
    for &(name, ok) in &story.results {
        t.check(name, ok);
    }
    t.check("every part was checked", story.results.len() == 8);
    use CharacterState::{Crouching, Falling, Idle, Rising, Running, Walking};
    t.check(
        "Changed<CharacterState> showed the player's states once each, in order",
        story.states
            == [
                Idle, Walking, Crouching, Walking, Running, Walking, Idle, Rising, Falling, Idle,
                Walking, Idle,
            ],
    );
    let laps = patrols.single().map_or(0, |patrol| patrol.laps);
    t.check(
        "the patrol, by the same component, climbed its ramp, fell off the end and ran back",
        story.patrol_top > RAMP_TOP - 0.01 && story.patrol_fell && story.patrol_ran && laps >= 1,
    );
    t.check(
        "it hopped once a lap and landed from each hop and each drop",
        story.jumped[1] == laps && story.landed[1] >= 2 && story.hardest[1] > 4.0,
    );
    t.check(
        "the hopper, asking every frame, jumps each time it lands and stays in its place",
        story.jumped[2] >= 10
            && story.jumped[2] - story.landed[2] <= 1
            && hopper.1.translation.with_y(0.0) == HOPPER_START,
    );
    t.check(
        "a state changes when something begins, not every frame",
        story.changes[0] == 12
            && story.changes[1] < 40
            && story.changes[2] < 3 * story.jumped[2] + 3,
    );
    t.check(
        "a Character without a MoveIntent is not moved and gets no state",
        statues.single().is_ok_and(|(at, character, state)| {
            at.translation == STATUE && !character.grounded && !state
        }),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the controller is yours from now on
}
