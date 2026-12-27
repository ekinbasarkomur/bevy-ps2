//! Guards: a state machine made of one component, driven by what the engine's sensors
//! say.
//!
//! Each guard has a [`Guard`] component, an enum with four values: `Patrol`, `Chase`,
//! `Search` and `Return`. Three small systems are the whole machine:
//!
//! - `decide` changes the state, and is the only place that does: when a
//!   [`SightChanged`] message arrives, when a [`Delay`] runs out, when the guard is
//!   back at its post;
//! - `enter` does what happens once on entering a state (start the timer, change the
//!   colour), found with `Changed<Guard>`;
//! - `act` does what happens every frame in a state: it writes where the guard wants
//!   to go into its [`MoveIntent`], and the engine walks it.
//!
//! No system here casts a ray or calls `walk`. The guards see with a [`LineOfSight`]
//! (a range, a cone, a memory), whose answer is in their [`Seen`].
//!
//! Round them, the other components of `sight.rs` and `follow.rs`:
//!
//! - **the player** is white. A guard's coat is blue on patrol, red in the chase, orange
//!   while it searches and green on its way back;
//! - **the sentry** (the grey tower): a `LineOfSight` that looks all round for anything
//!   on the intruders' layer. A wall hides the player from it four metres away;
//! - **eight cameras** on poles watch the drone and look only every eighth frame: one
//!   look a frame between them, in turn;
//! - **the drone** over the player follows on a spring ([`SpringFollow`]), and a
//!   [`GroundProbe`] under it says where its shadow goes;
//! - **the crate** dropped on the ramp lies along the slope its `GroundProbe` found;
//! - **the radar** (bottom right) is 2D: a [`Follow2d`] scrolls it after the player's
//!   blip once the blip leaves a small box, the dead zone.
//!
//! `docs/sight.md` is the guide; `docs/camera.md` has the two that follow.
//!
//! Left stick or d-pad: walk (R1 held: run). Stay behind the blue guard's back, or let
//! it see you and outrun it: it sees 8.5 m, runs slower than you and gives up 1.5 s
//! after it last saw you. (Keyboard, on the web and in the PC's window: W A S D walk,
//! E is R1.)
//!
//! On the console and in the tests a recorded controller plays the first [`CHECK_FRAME`]
//! frames, so that the automatic checks see the same thing on every machine. In the PC's
//! window and on the web page the controller is the player's from the start; F1 (or
//! "Play by itself" on the page) starts the recording from the beginning.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Camera2d, Camera3d, ClearColor, Clock, Collider, Collision, Color, Controllers, Delay, Display,
    DisplaySettings, FaceMovement, Follow2d, FrameStats, Ground, GroundProbe, LineOfSight, Mesh,
    Mesh3d, MeshId, Meshes, MoveIntent, Parallax, Port, Ps2Plugin, Quad, Recording, Scenes, Seen,
    SightChanged, SpringFollow, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

// ---------------------------------------------------------------------------------
// The state machine. Everything about a guard's behaviour is between this line and
// the next one like it.
// ---------------------------------------------------------------------------------

/// What a guard is doing. A component: each guard has its own, and a query can ask
/// for it like for any other.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Guard {
    /// Walks to and fro between the two ends of its beat.
    #[default]
    Patrol,
    /// Runs to where it sees the player, or last saw it.
    Chase,
    /// Stands and looks round, for [`SEARCH_SECONDS`].
    Search,
    /// Walks back to the start of its beat.
    Return,
}

/// The two ends of a guard's beat, and the one it is walking to.
#[derive(Component)]
struct Beat {
    ends: [Vec3; 2],
    next: usize,
}

/// How long a guard looks round before it gives up, and how fast it turns meanwhile
/// (radians a second).
const SEARCH_SECONDS: f32 = 2.0;
const LOOK_ROUND: f32 = 1.5;
/// Nearer than this to a place, in metres, a guard has arrived.
const ARRIVED: f32 = 0.3;

/// Every change of state is made here and nowhere else: something comes in (a timer
/// has run out, a place is reached, a message has arrived) and a new state goes out.
fn decide(
    mut sightings: MessageReader<SightChanged>,
    mut guards: Query<(&mut Guard, &Transform, &Beat, Option<&Delay>)>,
) {
    for (mut guard, at, beat, timer) in &mut guards {
        match *guard {
            Guard::Search if timer.is_some_and(Delay::finished) => *guard = Guard::Return,
            Guard::Return if at.translation.distance(beat.ends[0]) < ARRIVED => {
                *guard = Guard::Patrol;
            }
            _ => {}
        }
    }
    // What a guard sees comes last, and so outranks the rest: a guard that catches
    // sight of the player chases, whatever it was doing.
    for sighting in sightings.read() {
        if let Ok((mut guard, ..)) = guards.get_mut(sighting.viewer) {
            *guard = if sighting.visible {
                Guard::Chase
            } else {
                Guard::Search
            };
        }
    }
}

/// What happens once, on entering a state. `Changed<Guard>` finds only the guards
/// whose state is new since this system last ran.
fn enter(
    entered: Query<(Entity, &Guard, &Coat), Changed<Guard>>,
    mut intents: Query<&mut MoveIntent>,
    mut coats: Query<&mut Mesh3d>,
    mut commands: Commands,
) {
    for (entity, &guard, coat) in &entered {
        if let Ok(mut intent) = intents.get_mut(entity) {
            intent.run = guard == Guard::Chase;
        }
        if let Ok(mut mesh) = coats.get_mut(coat.0) {
            mesh.color = guard.color();
        }
        // The engine counts a `Delay` down by itself; `decide` asks it.
        if guard == Guard::Search {
            commands.entity(entity).insert(Delay::new(SEARCH_SECONDS));
        } else {
            commands.entity(entity).remove::<Delay>();
        }
    }
}

/// What happens every frame in a state: the guard says where it wants to go, in its
/// `MoveIntent`, and the engine walks it there.
fn act(
    time: Res<Time>,
    mut guards: Query<(&Guard, &Seen, &mut Beat, &mut Transform, &mut MoveIntent)>,
) {
    for (guard, seen, mut beat, mut at, mut intent) in &mut guards {
        let here = at.translation;
        match guard {
            Guard::Patrol => {
                if intent.head_for(here, beat.ends[beat.next]) < ARRIVED {
                    beat.next = 1 - beat.next;
                }
            }
            // `Seen::point` is where the player is while in sight, and where it was
            // last seen while it is only remembered.
            Guard::Chase => {
                intent.head_for(here, seen.point);
            }
            Guard::Search => {
                intent.stop();
                at.rotate_y(LOOK_ROUND * time.delta_secs());
            }
            Guard::Return => {
                intent.head_for(here, beat.ends[0]);
            }
        }
    }
}

impl Guard {
    /// The colour of its coat, and of its blip on the radar.
    fn color(self) -> Color {
        match self {
            Guard::Patrol => Color(90, 130, 230),
            Guard::Chase => Color(230, 70, 60),
            Guard::Search => Color(250, 150, 40),
            Guard::Return => Color(110, 200, 110),
        }
    }

    fn word(self) -> &'static str {
        match self {
            Guard::Patrol => "PATROL",
            Guard::Chase => "CHASE",
            Guard::Search => "SEARCH",
            Guard::Return => "RETURN",
        }
    }
}

// ---------------------------------------------------------------------------------
// The rest: the level, the cast, the other sensors, and the checks.
// ---------------------------------------------------------------------------------

const SKY: Color = Color(150, 185, 220);
/// The collider layer of what the sentry looks for.
const INTRUDER: u16 = 2;
/// Where the player's feet start, and the beats of the two guards.
const PLAYER_START: Vec3 = Vec3::new(-9.0, 0.0, 10.0);
const CHASER_BEAT: [Vec3; 2] = [Vec3::new(-7.0, 0.0, 7.0), Vec3::new(-7.0, 0.0, 1.0)];
const IDLER_BEAT: [Vec3; 2] = [Vec3::new(-12.0, 0.0, -10.5), Vec3::new(-5.0, 0.0, -10.5)];
/// What the guards' eyes are like.
const GUARD_RANGE: f32 = 8.5;
const GUARD_CONE: f32 = 0.9;
const GUARD_MEMORY: f32 = 1.5;
/// The sentry, and how far it sees.
const SENTRY: Vec3 = Vec3::new(2.5, 0.0, 2.7);
const SENTRY_RANGE: f32 = 13.0;
/// The cameras on their poles: how many, and how high.
const CAMERAS: usize = 8;
const CAMERA_HEIGHT: f32 = 6.0;
/// The drone's place over the player.
const DRONE: Vec3 = Vec3::new(0.0, 3.5, 0.0);
/// The crate is dropped from here, over the ramp.
const CRATE_START: Vec3 = Vec3::new(11.5, 3.0, -9.5);

/// The boxes of the level: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 3] = [
    // The ground.
    (
        Vec3::new(-14.0, -0.5, -12.0),
        Vec3::new(14.0, 0.0, 12.0),
        Color(100, 150, 95),
    ),
    // The long wall, north to south.
    (
        Vec3::new(-1.0, 0.0, -6.0),
        Vec3::new(-0.5, 3.0, 3.0),
        Color(170, 160, 150),
    ),
    // The wall across, from the long one to the east: north of it is where to hide
    // from the sentry.
    (
        Vec3::new(-0.5, 0.0, 1.5),
        Vec3::new(6.0, 3.0, 2.0),
        Color(160, 150, 170),
    ),
];
/// The ramp: from the ground at x = 10 up to 1.5 m at x = 13, between z = −11 and −8.
const RAMP: (Vec3, Vec3) = (Vec3::new(10.0, 0.0, -11.0), Vec3::new(13.0, 1.5, -8.0));

/// The radar: pixels for a metre, where on the screen the player's blip is kept (from
/// the middle), and half the box it may move in before the radar scrolls.
const RADAR_SCALE: f32 = 3.0;
const RADAR_AT: Vec2 = Vec2::new(215.0, -125.0);
const RADAR_DEAD_ZONE: f32 = 9.0;

/// The script's frames, counted from its start.
mod at {
    /// The player has walked 2 m and stands behind the guard's back.
    pub const BEHIND: u32 = 60;
    /// It starts to run: east along the south edge, north (at `NORTH`) up the east
    /// one, then west (at `WEST`) behind the wall, where it hides (at `HIDDEN`).
    pub const RUN: u32 = 130;
    pub const NORTH: u32 = 276;
    pub const WEST: u32 = 361;
    pub const HIDDEN: u32 = 430;
    /// Running in the open, in the sentry's view, the guard after it.
    pub const OPEN: u32 = 200;
    /// The frames over which the cameras' looks are counted: the drone is moving.
    pub const LOOKS_FROM: u32 = 150;
    pub const LOOKS_TO: u32 = 310;
}
const CHECK_FRAME: u32 = 680;

/// What the recorded controller does.
fn script() -> Recording {
    let run = &[GamepadButton::RightTrigger];
    Recording::new()
        .wait(20) // 0: stands
        .stick(1.0, 0.0, 25) // 20: two metres east, behind the guard's back
        .wait(at::RUN - 45) // 45: waits to be seen
        .state(Vec2::X, Vec2::ZERO, run, at::NORTH - at::RUN) // runs east
        .state(Vec2::Y, Vec2::ZERO, run, at::WEST - at::NORTH) // north
        .state(Vec2::NEG_X, Vec2::ZERO, run, at::HIDDEN - at::WEST) // west, behind the wall
        .wait(CHECK_FRAME - at::HIDDEN) // hides
}

/// Everything `stage` makes: despawned and made again when the script restarts.
#[derive(Component)]
struct Staged;

#[derive(Component)]
struct Player;

/// The guard the story is about, and the one that only walks its beat.
#[derive(Component)]
struct Chaser;

/// The entity whose mesh is a guard's coat.
#[derive(Component)]
struct Coat(Entity);

#[derive(Component)]
struct Sentry;

/// A camera on a pole.
#[derive(Component)]
struct Watcher;

#[derive(Component)]
struct Drone;

/// A shadow, and the drone it is under.
#[derive(Component)]
struct Shadow(Entity);

#[derive(Component)]
struct Crate;

/// A square on the radar, and the entity it shows.
#[derive(Component)]
struct Blip(Entity);

#[derive(Component)]
struct Hud;

/// For the checks: which viewer this is (the chaser 0, the other guard 1, the sentry
/// 2, then the cameras), and the target it was last seen to have.
#[derive(Component)]
struct Viewer {
    slot: usize,
    known: Option<Entity>,
}
const VIEWERS: usize = 3 + CAMERAS;

/// The meshes of the cast.
#[derive(Resource, Clone, Copy)]
struct Kit {
    body: MeshId,
    head: MeshId,
    nose: MeshId,
    tower: MeshId,
    pole: MeshId,
    lens: MeshId,
    drone: MeshId,
    shadow: MeshId,
    crate_: MeshId,
}

/// The run so far, for the checks.
#[derive(Resource, Default)]
struct Story {
    /// The frame the recording started on, if it has.
    start: Option<u32>,
    /// The chaser's states, each with the frame `Changed<Guard>` showed it.
    states: Vec<(u32, Guard)>,
    /// How often the other guard's state was seen changed.
    idler_changes: u32,
    /// Every `SightChanged`: the frame it was read, the viewer's slot, what it said.
    told: Vec<(u32, usize, bool)>,
    /// How often each viewer's `Seen::target` was seen to change.
    changes: [u32; VIEWERS],
    /// The frame the chaser lost sight of a target it still remembers.
    lost_since: Option<u32>,
    /// How many frames it remembered before the message said it had given up, and
    /// whether it was chasing through all of them.
    remembered: Option<u32>,
    chased_blind: bool,
    /// The cameras' looks in the counted frames: each one's, and the most and the
    /// fewest in one frame.
    looks: [u32; CAMERAS],
    busiest: u32,
    idlest: u32,
    /// The furthest the drone was from its place over the player.
    lag: f32,
    /// Where the 2D camera began.
    radar_start: Vec2,
    results: Vec<(&'static str, bool)>,
}

fn main() {
    println!("guards");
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
            (
                start_script,
                control,
                // The state machine.
                (decide, enter, act).chain(),
                // What the other sensors' answers are used for.
                (track, settle, shade, radar),
                witness,
                hud,
            )
                .chain(),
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

/// The ramp: its six corners, and its slope, two sides and back as triangles of them.
fn ramp() -> (Vec<Vec3>, Vec<[u16; 3]>) {
    let (low, high) = RAMP;
    let corners = vec![
        Vec3::new(low.x, 0.0, low.z),
        Vec3::new(low.x, 0.0, high.z),
        Vec3::new(high.x, 0.0, low.z),
        Vec3::new(high.x, 0.0, high.z),
        Vec3::new(high.x, high.y, low.z),
        Vec3::new(high.x, high.y, high.z),
    ];
    (
        corners,
        vec![
            [1, 5, 4],
            [1, 4, 0],
            [1, 3, 5],
            [0, 4, 2],
            [3, 2, 4],
            [3, 4, 5],
        ],
    )
}

/// The way the ramp's slope faces.
fn ramp_normal() -> Vec3 {
    let (low, high) = RAMP;
    Vec3::new(-high.y, high.x - low.x, 0.0).normalize()
}

/// Where a place in the level is on the radar, in the 2D world's pixels: north is up.
fn on_radar(place: Vec3) -> Vec2 {
    Vec2::new(place.x, -place.z) * RADAR_SCALE
}

/// Where camera `n` stands: along the north edge, at the height of its head.
fn camera_place(n: usize) -> Vec3 {
    Vec3::new(-12.25 + 3.5 * n as f32, CAMERA_HEIGHT, -11.5)
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut meshes: ResMut<Meshes>,
    mut controllers: ResMut<Controllers>,
    mut story: ResMut<Story>,
    mut radar_camera: ResMut<Camera2d>,
    display: Res<Display>,
) {
    // The level: each box is a mesh to see and twelve triangles that stop feet and
    // eyes alike, the ramp six. Handed to `Scenes`, it is the one level there is, and
    // every `MoveIntent`, `LineOfSight` and `GroundProbe` finds it by itself.
    let mut triangles = Vec::new();
    for (low, high, color) in BLOCKS {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
        // And on the radar, the walls.
        if high.y > 1.0 {
            commands.spawn((
                Quad {
                    size: Vec2::new(high.x - low.x, high.z - low.z) * RADAR_SCALE,
                    color: Color(200, 200, 200),
                },
                Transform::from_translation(on_radar((low + high) * 0.5).extend(1.0)),
            ));
        }
    }
    let (corners, faces) = ramp();
    triangles.extend(faces.iter().map(|face| face.map(|i| corners[i as usize])));
    let mesh = meshes.add(Mesh::new(corners, faces));
    commands.spawn((Mesh3d::new(mesh, Color(180, 170, 190)), Transform::IDENTITY));
    scenes.add_collision(Collision::from_triangles(triangles));

    // Seen from the south, from above.
    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 1.0,
            far: 80.0,
        },
        Transform::from_xyz(0.0, 24.0, 21.0).looking_at(Vec3::new(0.0, 0.0, 0.5), Vec3::Y),
    ));

    // What stays on the screen: the words, and the radar's dark square.
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Parallax::FIXED,
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 5.0),
    ));
    commands.spawn((
        Quad {
            size: Vec2::splat(150.0),
            color: Color(20, 30, 40),
        },
        Parallax::FIXED,
        Transform::from_translation(RADAR_AT.extend(0.0)),
    ));

    let kit = Kit {
        body: meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.1, 0.4))),
        head: meshes.add(Mesh::cube(0.4)),
        // The nose shows which way it faces: −z is the front.
        nose: meshes.add(Mesh::cube(0.12)),
        tower: meshes.add(Mesh::cuboid(Vec3::new(0.5, 2.0, 0.5))),
        pole: meshes.add(Mesh::cuboid(Vec3::new(0.12, CAMERA_HEIGHT, 0.12))),
        lens: meshes.add(Mesh::cuboid(Vec3::new(0.3, 0.3, 0.7))),
        drone: meshes.add(Mesh::cuboid(Vec3::new(0.7, 0.15, 0.7))),
        shadow: meshes.add(Mesh::cuboid(Vec3::new(0.8, 0.02, 0.8))),
        crate_: meshes.add(Mesh::cube(0.8)),
    };
    commands.insert_resource(kit);
    stage(&mut commands, &kit, &mut radar_camera);
    story.radar_start = radar_camera.position;
    if bevy_ps2::self_play() {
        controllers.play(Port::ONE, script());
        story.start = Some(0);
    }
}

/// A body, a head and a nose under `parent`, whose `Transform` is where the feet are.
/// Gives the body, to colour it.
fn figure(commands: &mut Commands, kit: &Kit, parent: Entity, color: Color) -> Entity {
    let body = commands
        .spawn((
            Mesh3d::new(kit.body, color),
            Transform::from_xyz(0.0, 0.75, 0.0),
            ChildOf(parent),
        ))
        .id();
    commands.spawn((
        Mesh3d::new(kit.head, Color(250, 220, 180)),
        Transform::from_xyz(0.0, 1.5, 0.0),
        ChildOf(parent),
    ));
    commands.spawn((
        Mesh3d::new(kit.nose, Color(200, 90, 70)),
        Transform::from_xyz(0.0, 1.5, -0.25),
        ChildOf(parent),
    ));
    body
}

/// A square on the radar for `shown`.
fn blip(commands: &mut Commands, shown: Entity, place: Vec3, size: f32, color: Color) -> Entity {
    commands
        .spawn((
            Staged,
            Blip(shown),
            Quad {
                size: Vec2::splat(size),
                color,
            },
            Transform::from_translation(on_radar(place).extend(2.0)),
        ))
        .id()
}

/// The cast, at their first places. Everything here is behaviour by component: read
/// the bundles and you know what each one does.
fn stage(commands: &mut Commands, kit: &Kit, radar_camera: &mut Camera2d) {
    // The player: walked by the engine from its `MoveIntent`, which `control` fills
    // from the controller. Its collider puts it on the layer the sentry looks for.
    let player = commands
        .spawn((
            Staged,
            Player,
            MoveIntent::default(),
            FaceMovement::default(),
            Collider::sphere(0.4)
                .with_offset(Vec3::Y)
                .with_layers(INTRUDER, 0),
            Transform::from_translation(PLAYER_START),
        ))
        .id();
    figure(commands, kit, player, Color(235, 235, 240));

    // The radar follows the player's blip, kept bottom right, with a dead zone.
    let player_blip = blip(commands, player, PLAYER_START, 5.0, Color(255, 255, 255));
    radar_camera.position = on_radar(PLAYER_START) - RADAR_AT;
    commands.spawn((
        Staged,
        Follow2d::new(player_blip)
            .offset(RADAR_AT.x, RADAR_AT.y)
            .dead_zone(RADAR_DEAD_ZONE, RADAR_DEAD_ZONE),
    ));

    // The guards. The same bundle but for the beat: the state, the eyes, the legs.
    for (slot, beat) in [CHASER_BEAT, IDLER_BEAT].into_iter().enumerate() {
        let guard = commands
            .spawn((
                Staged,
                Guard::Patrol,
                Beat {
                    ends: beat,
                    next: 1,
                },
                LineOfSight::of(player)
                    .range(GUARD_RANGE)
                    .cone(GUARD_CONE)
                    .memory(GUARD_MEMORY)
                    .every(2),
                MoveIntent::default().speeds(3.0, 3.8, 1.5),
                FaceMovement { turn_speed: 6.0 },
                Viewer { slot, known: None },
                Transform::from_translation(beat[0]),
            ))
            .id();
        let coat = figure(commands, kit, guard, Guard::Patrol.color());
        commands.entity(guard).insert(Coat(coat));
        if slot == 0 {
            commands.entity(guard).insert(Chaser);
        }
        blip(commands, guard, beat[0], 5.0, Guard::Patrol.color());
    }

    // The sentry: all round, anything on the intruders' layer. (Its tower is an
    // entity of its own, a metre up: the mesh is 2 m high about its middle.)
    commands.spawn((
        Staged,
        Sentry,
        LineOfSight::of_layers(INTRUDER)
            .all_round()
            .range(SENTRY_RANGE),
        Viewer {
            slot: 2,
            known: None,
        },
        Transform::from_translation(SENTRY),
    ));
    commands.spawn((
        Staged,
        Mesh3d::new(kit.tower, Color(120, 120, 130)),
        Transform::from_translation(SENTRY + Vec3::Y),
    ));

    // The drone: on a spring over the player, with the ground under it found for its
    // shadow.
    let drone = commands
        .spawn((
            Staged,
            Drone,
            SpringFollow::new(player).offset(DRONE).settling(0.8),
            GroundProbe::new(10.0).lift(0.0),
            Mesh3d::new(kit.drone, Color(60, 60, 70)),
            Transform::from_translation(PLAYER_START + DRONE),
        ))
        .id();
    commands.spawn((
        Staged,
        Shadow(drone),
        Mesh3d::new(kit.shadow, Color(40, 60, 40)),
        Transform::from_translation(PLAYER_START),
    ));

    // The cameras: they watch the drone from their poles, and look every eighth frame.
    for n in 0..CAMERAS {
        let place = camera_place(n);
        commands.spawn((
            Staged,
            Watcher,
            LineOfSight::of(drone)
                .all_round()
                .range(60.0)
                .heights(0.0, 0.0)
                .every(CAMERAS as u8),
            Viewer {
                slot: 3 + n,
                known: None,
            },
            Mesh3d::new(kit.lens, Color(50, 50, 60)),
            Transform::from_translation(place),
        ));
        commands.spawn((
            Staged,
            Mesh3d::new(kit.pole, Color(90, 90, 100)),
            Transform::from_translation(place.with_y(CAMERA_HEIGHT / 2.0)),
        ));
    }

    // The crate: dropped over the ramp. Its `Transform` is the middle of its
    // underside; the mesh is a child half its height up.
    let crate_ = commands
        .spawn((
            Staged,
            Crate,
            GroundProbe::new(5.0),
            Transform::from_translation(CRATE_START),
        ))
        .id();
    commands.spawn((
        Mesh3d::new(kit.crate_, Color(190, 140, 80)),
        Transform::from_xyz(0.0, 0.4, 0.0),
        ChildOf(crate_),
    ));
}

/// F1 (or "Play by itself") once the game has begun: the recording from the start,
/// with the cast made again.
fn start_script(
    stats: Res<FrameStats>,
    kit: Res<Kit>,
    staged: Query<Entity, With<Staged>>,
    mut story: ResMut<Story>,
    mut controllers: ResMut<Controllers>,
    mut radar_camera: ResMut<Camera2d>,
    mut commands: Commands,
) {
    if story.start.is_some() || !bevy_ps2::self_play() {
        return;
    }
    for entity in &staged {
        commands.entity(entity).despawn();
    }
    stage(&mut commands, &kit, &mut radar_camera);
    controllers.play(Port::ONE, script());
    *story = Story {
        start: Some(stats.frame + 1),
        radar_start: radar_camera.position,
        ..Story::default()
    };
}

/// The player's part: the controller, copied into the `MoveIntent`.
fn control(gamepads: Query<&Gamepad>, mut players: Query<&mut MoveIntent, With<Player>>) {
    let (Some(pad), Ok(mut intent)) = (gamepads.iter().next(), players.single_mut()) else {
        return;
    };
    let mut stick = pad.left_stick();
    if stick.length_squared() < 0.04 {
        stick = pad.dpad();
    }
    intent.wish = stick;
    intent.run = pad.pressed(GamepadButton::RightTrigger);
}

/// A camera turns its lens to where it last saw the drone.
#[allow(clippy::type_complexity)]
fn track(mut cameras: Query<(&Seen, &mut Transform), (With<Watcher>, Changed<Seen>)>) {
    for (seen, mut at) in &mut cameras {
        if seen.target.is_some() {
            at.look_at(seen.point, Vec3::Y);
        }
    }
}

/// The crate comes to lie on the ground its probe found, along the slope.
#[allow(clippy::type_complexity)]
fn settle(mut crates: Query<(&Ground, &mut Transform), (With<Crate>, Changed<Ground>)>) {
    for (ground, mut at) in &mut crates {
        if ground.found {
            at.translation.y = ground.height;
            at.rotation = Quat::from_rotation_arc(Vec3::Y, ground.normal);
        }
    }
}

/// The drone's shadow lies on whatever is under the drone: the ground, or a wall's top.
fn shade(
    drones: Query<(&Transform, &Ground), Without<Shadow>>,
    mut shadows: Query<(&Shadow, &mut Transform)>,
) {
    for (shadow, mut at) in &mut shadows {
        if let Ok((drone, ground)) = drones.get(shadow.0)
            && ground.found
        {
            at.translation = drone.translation.with_y(ground.height + 0.02);
        }
    }
}

/// The radar: each blip goes where its entity is, and a guard's has its state's colour.
fn radar(
    shown: Query<(&Transform, Option<&Guard>), Without<Blip>>,
    mut blips: Query<(&Blip, &mut Transform, &mut Quad)>,
) {
    for (blip, mut at, mut quad) in &mut blips {
        let Ok((place, guard)) = shown.get(blip.0) else {
            continue;
        };
        at.translation = on_radar(place.translation).extend(2.0);
        if let Some(guard) = guard {
            quad.color = guard.color();
        }
    }
}

/// Writes down what happened, for the checks: every message, every change of a
/// `Seen::target` and of a guard's state, and the numbers the checks ask for.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn witness(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut sightings: MessageReader<SightChanged>,
    mut viewers: Query<(&mut Viewer, Ref<Seen>, Has<Watcher>)>,
    states: Query<(&Guard, Has<Chaser>), Changed<Guard>>,
    chasers: Query<(&Guard, &Seen), With<Chaser>>,
    players: Query<&Transform, With<Player>>,
    drones: Query<&Transform, With<Drone>>,
) {
    let Some(frame) = story.start.and_then(|start| stats.frame.checked_sub(start)) else {
        return;
    };
    let story = &mut *story;
    let mut forgotten = false;
    for sighting in sightings.read() {
        if let Ok((viewer, ..)) = viewers.get(sighting.viewer) {
            story.told.push((frame, viewer.slot, sighting.visible));
            forgotten |= viewer.slot == 0 && !sighting.visible;
        }
    }
    for (&guard, chaser) in &states {
        if chaser {
            story.states.push((frame, guard));
        } else {
            story.idler_changes += 1;
        }
    }
    // The cameras' looks: a look at the moving drone is a `Seen` that changed.
    let counted = (at::LOOKS_FROM..at::LOOKS_TO).contains(&frame);
    let mut looked = 0;
    for (mut viewer, seen, camera) in &mut viewers {
        if viewer.known != seen.target {
            viewer.known = seen.target;
            story.changes[viewer.slot] += 1;
        }
        if camera && counted && seen.is_changed() {
            story.looks[viewer.slot - 3] += 1;
            looked += 1;
        }
    }
    if counted {
        story.busiest = story.busiest.max(looked);
        story.idlest = if frame == at::LOOKS_FROM {
            looked
        } else {
            story.idlest.min(looked)
        };
    }
    // The chaser's memory: from the frame it lost sight to the message that it gave up.
    if let Ok((&guard, seen)) = chasers.single() {
        if forgotten {
            story.remembered = story.lost_since.map(|since| frame - since);
        } else if seen.in_sight() {
            (story.lost_since, story.chased_blind) = (None, true);
        } else if seen.target.is_some() {
            story.lost_since.get_or_insert(frame);
            story.chased_blind &= guard == Guard::Chase;
        }
    }
    if let (Ok(player), Ok(drone)) = (players.single(), drones.single()) {
        let lag = drone.translation.distance(player.translation + DRONE);
        story.lag = story.lag.max(lag);
    }
}

fn hud(
    stats: Res<FrameStats>,
    chasers: Query<(&Guard, &Seen), With<Chaser>>,
    sentries: Query<&Seen, With<Sentry>>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let (Ok(mut text), Ok((guard, seen)), Ok(sentry)) =
        (texts.single_mut(), chasers.single(), sentries.single())
    else {
        return;
    };
    let eyes = if seen.in_sight() {
        format!("SEES YOU AT {:.0} M", seen.distance)
    } else if seen.target.is_some() {
        format!("LOST YOU {:.1} S AGO", seen.seconds_since)
    } else {
        String::from("SEES NOTHING")
    };
    // (Forty letters fit across the screen.)
    text.text = format!(
        "{}: {}  SENTRY: {}",
        guard.word(),
        eyes,
        if sentry.in_sight() { "YOU" } else { "NOTHING" }
    );
}

/// Runs at the start of every frame: checks each part at its frame, and reports at
/// [`CHECK_FRAME`].
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn checks(
    stats: Res<FrameStats>,
    time: Res<Time>,
    mut story: ResMut<Story>,
    radar_camera: Res<Camera2d>,
    players: Query<&Transform, With<Player>>,
    guards: Query<(&Guard, &Seen, &Transform, &Beat, Has<Chaser>)>,
    sentries: Query<&Seen, With<Sentry>>,
    drones: Query<(&Transform, &Ground, &SpringFollow), With<Drone>>,
    crates: Query<(&Transform, &Ground), With<Crate>>,
    blips: Query<(&Blip, &Transform)>,
) {
    let Some(frame) = story.start.and_then(|start| stats.frame.checked_sub(start)) else {
        return;
    };
    if frame > CHECK_FRAME {
        return;
    }
    let chaser = guards.iter().find(|guard| guard.4);
    let idler = guards.iter().find(|guard| !guard.4);
    let (Ok(player), Some(chaser), Some(idler), Ok(sentry), Ok(drone), Ok(crate_)) = (
        players.single(),
        chaser,
        idler,
        sentries.single(),
        drones.single(),
        crates.single(),
    ) else {
        return;
    };
    let (&guard, seen, guard_at, beat, _) = chaser;
    let feet = player.translation;
    let story = &mut *story;
    let mut results = core::mem::take(&mut story.results);
    let mut note = |name: &'static str, ok: bool| {
        if !ok {
            println!(
                "frame {frame}: {name}: player {feet:?}, guard {guard:?} at {:?}, {seen:?}",
                guard_at.translation
            );
        }
        results.push((name, ok));
    };
    match frame {
        at::BEHIND => {
            let away = feet - guard_at.translation;
            let front = guard_at.rotation * Vec3::NEG_Z;
            note(
                "behind the guard's back, well within its range, the player is not seen",
                away.length() < GUARD_RANGE - 1.0
                    && front.dot(away) < 0.0
                    && seen.target.is_none()
                    && guard == Guard::Patrol,
            );
            note(
                "Follow2d: two metres inside the dead zone have not scrolled the radar",
                (feet - PLAYER_START).length() > 1.9 && radar_camera.position == story.radar_start,
            );
        }
        at::OPEN => {
            note(
                "the sentry, looking for a layer, sees the player's collider in the open",
                sentry.in_sight() && sentry.distance < SENTRY_RANGE,
            );
            note(
                "the guard chases what it sees: its MoveIntent takes it after the player",
                guard == Guard::Chase
                    && seen.in_sight()
                    && guard_at.translation.distance(CHASER_BEAT[1]) > 5.0,
            );
        }
        _ => {}
    }
    story.results = results;
    if frame != CHECK_FRAME {
        return;
    }
    let seconds = time.delta_secs();
    let mut t = Checks::new();
    println!(
        "frame {}: guard {:?} at {:?}, states {:?}, told {:?}, remembered {:?} frames, looks {:?} \
         ({}..{} a frame), lag {}, work {} us",
        stats.frame,
        guard,
        guard_at.translation,
        story.states,
        story.told,
        story.remembered,
        story.looks,
        story.idlest,
        story.busiest,
        story.lag,
        stats.work_micros
    );
    for &(name, ok) in &story.results {
        t.check(name, ok);
    }
    t.check("every part was checked", story.results.len() == 4);

    // The state machine, from what `Changed<Guard>` showed.
    use Guard::{Chase, Patrol, Return, Search};
    let order: Vec<Guard> = story.states.iter().map(|&(_, state)| state).collect();
    let began = |n: usize| story.states.get(n).map_or(0, |&(frame, _)| frame);
    let of = |slot: usize| {
        story
            .told
            .iter()
            .filter(move |told| told.1 == slot)
            .map(|&(frame, _, visible)| (frame, visible))
    };
    t.check(
        "five states, each entered once: Patrol, Chase, Search, Return, Patrol",
        order == [Patrol, Chase, Search, Return, Patrol],
    );
    t.check(
        "the guard turned round at the end of its beat, saw the player, and the message made it Chase",
        of(0).next() == Some((began(1), true)) && began(1) > 100 && began(1) < at::RUN,
    );
    // (Counted in whole nanoseconds: 75 frames of 0.02 s are 1.5 s, and the console's
    // floats, cut off towards zero, make it 1.4999999.)
    let remembered = (time.delta() * story.remembered.unwrap_or(0)).as_secs_f32();
    t.check(
        "outrun past its range, it ran on to where it last saw the player for its memory's 1.5 s",
        story.chased_blind
            && remembered >= GUARD_MEMORY
            && remembered < GUARD_MEMORY + 4.0 * seconds
            && of(0).nth(1) == Some((began(2), false)),
    );
    let searched = began(3).saturating_sub(began(2)) as f32 * seconds;
    t.check(
        "it searched for the two seconds of its Delay, turning round, and saw nothing",
        (searched - SEARCH_SECONDS).abs() < 3.0 * seconds && of(0).count() == 2,
    );
    t.check(
        "it walked back to its post and patrols again",
        guard == Patrol
            && (guard_at.translation.x - beat.ends[0].x).abs() < 0.1
            && guard_at.translation.z < beat.ends[0].z + 0.1
            && guard_at.translation.z > beat.ends[1].z - 0.1,
    );
    t.check(
        "the other guard, with the same three systems, never left Patrol",
        *idler.0 == Patrol && story.idler_changes == 1 && of(1).count() == 0,
    );

    // The sensors.
    let hidden = (feet - SENTRY).length();
    t.check(
        "a wall hides the player from the sentry four metres away",
        hidden < 5.0 && sentry.target.is_none() && !sentry.in_sight(),
    );
    t.check(
        "the sentry told of it twice: seen, then lost",
        of(2).map(|told| told.1).collect::<Vec<_>>() == [true, false],
    );
    let counts = |slot: usize| story.told.iter().filter(|told| told.1 == slot).count() as u32;
    t.check(
        "SightChanged came once for each change of a Seen::target, and at no other time",
        (0..VIEWERS).all(|slot| counts(slot) == story.changes[slot])
            && (3..VIEWERS).all(|slot| counts(slot) == 1),
    );
    let frames = at::LOOKS_TO - at::LOOKS_FROM;
    t.check(
        "eight cameras that look every eighth frame: one look a frame, each in its turn",
        story.busiest == 1
            && story.idlest == 1
            && story.looks.iter().all(|&looks| looks == frames / 8),
    );
    let (crate_at, crate_ground) = crate_;
    let lean = ramp_normal();
    let on_slope = (crate_at.translation.x - RAMP.0.x) * 0.5;
    t.check(
        "GroundProbe found the ramp under the crate: its height there and the slope's normal",
        crate_ground.found
            && (crate_ground.height - on_slope).abs() < 0.001
            && (crate_ground.normal - lean).length() < 0.001
            && lean.x < -0.4,
    );
    t.check(
        "the crate lies on the slope, along it",
        (crate_at.translation.y - on_slope).abs() < 0.001
            && crate_ground.distance.abs() < 0.001
            && (crate_at.rotation * Vec3::Y - lean).length() < 0.001,
    );
    let (drone_at, drone_ground, spring) = drone;
    t.check(
        "the drone's probe has the flat ground 3.5 m under it",
        drone_ground.found
            && drone_ground.height.abs() < 0.001
            && (drone_ground.distance - DRONE.y).abs() < 0.01
            && drone_ground.normal.y > 0.999,
    );
    t.check(
        "SpringFollow: the drone fell behind the running player, and has settled over it",
        story.lag > 0.5
            && story.lag < 3.0
            && drone_at.translation.distance(feet + DRONE) < 0.001
            && spring.velocity.length() < 0.001,
    );
    let blip = blips
        .iter()
        .find(|(blip, _)| players.contains(blip.0))
        .map(|(_, at)| at.translation.truncate());
    let from_box = blip.map(|blip| (blip - RADAR_AT - radar_camera.position).abs());
    t.check(
        "Follow2d: past the dead zone the radar scrolled, and the blip is in its box",
        radar_camera.position.distance(story.radar_start) > 20.0
            && from_box.is_some_and(|off| off.max_element() <= RADAR_DEAD_ZONE + 0.001),
    );
    t.check("something was drawn", stats.triangles > 100);
    t.report(); // the test runner stops here; the controller is yours from now on
}
