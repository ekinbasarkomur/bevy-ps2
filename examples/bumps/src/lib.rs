//! Bumps: what touches what. A walk through a yard that uses every kind of collision
//! the engine has, and the example to read for each:
//!
//! - **a character** ([`Character`]): walks, slides along walls, climbs a kerb, walks
//!   up a ramp and jumps a gap ([`walk`]);
//! - **level collision built in code** ([`Collision::from_triangles`]): the yard is
//!   boxes and a ramp made here, and it is built again when the door opens or shuts
//!   ([`Yard::rebuild`]);
//! - **triggers from the scene file**: `assets/levels/LVL_Bumps.gltf` holds an empty
//!   called `Plate` and a box called `Finish`, each with a `Trigger` custom property.
//!   They arrive as [`Collider`]s; walking onto the plate opens the door, walking off
//!   it shuts it ([`react`] reads [`OverlapStarted`] and [`OverlapEnded`]). What each
//!   trigger means is set in the file too, by a property of this game's own: `Opens`
//!   on the plate and `Finish` on the box become the components [`OpensDoor`] and
//!   [`Finish`] (`app.property`), and `react` asks for those, not for names;
//! - **overlaps with layers** ([`Overlaps`]): the three coins are taken when the
//!   player's ball touches theirs ([`react`]);
//! - **rays** ([`Collision::segment`]): a watcher at the far end sees the player only
//!   while nothing is in the way ([`watch`]), and the camera comes forward rather
//!   than look through a wall ([`follow`]).
//!
//! The walking here is by hand on purpose: this is the example of the collision calls,
//! so [`walk`] calls [`Character::walk`] itself, and [`watch`] and [`follow`] are
//! chained after it and see where the player is in the same frame. A character moved by
//! a `MoveIntent` is walked by the engine after `Update`; a system that must see the
//! result goes in `PostUpdate`, `.after(Ps2Systems::Jobs)` (`examples/motor` and
//! `examples/hopper` walk that way).
//!
//! The scene file was written by hand, as text, because this example was made without
//! Blender: it is what Blender's glTF export writes for two objects with custom
//! properties, and it goes through the same converter.
//!
//! Left stick or d-pad: walk. ✕: jump. (Keyboard, on the web and in the PC's window:
//! W A S D or arrows, Space.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames the controller
//! is ignored and a script walks the path, so that the automatic checks see the same walk
//! on every machine. In the PC's window and on the web page the walk is the player's
//! from the start; F1 (or "Play by itself" on the page) starts it again with the script
//! walking.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Camera3d, Character, ClearColor, Collider, Collision, Color, Display, FrameStats, FromProperty,
    Mesh, Mesh3d, Meshes, OverlapEnded, OverlapStarted, Overlaps, Properties, PropertyApp,
    Ps2Plugin, Rotate, Scenes, Shape, SpawnPoint, Text, Value,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(140, 180, 220);
/// Metres a second.
const SPEED: f32 = 4.5;
/// What a collider is, one bit each: the `layers` and `mask` of [`Collider`].
const PLAYER: u16 = 1;
const COIN: u16 = 2;
/// The two triggers in the scene file say `Layers` = 4 themselves.
const ZONE: u16 = 4;
const CROWD: u16 = 8;
/// Where the watcher's eye is, and how high above the player's feet it looks.
const EYE: Vec3 = Vec3::new(0.0, 2.0, -20.0);
const HEAD: f32 = 1.0;
/// Where the camera sits relative to the player: behind and above.
const CAMERA: Vec3 = Vec3::new(0.0, 3.4, 6.5);
/// The corners the script walks to, as (x, z).
const PATH: [Vec2; 4] = [
    Vec2::new(0.0, -6.5),
    Vec2::new(4.0, -7.5),
    Vec2::new(4.0, -13.0),
    Vec2::new(4.0, -17.0),
];
/// Frame at which the automatic checks run; a script plays until then. The crowd (200
/// colliders that have nothing to do with the walk, to see what they cost) arrives
/// at [`CROWD_FRAME`].
const CHECK_FRAME: u32 = 520;
const CROWD_FRAME: u32 = 420;
const CROWD_SIZE: u32 = 200;

/// The yard's collision: what never changes, the door, and the two put together.
#[derive(Resource)]
struct Yard {
    fixed: Vec<[Vec3; 3]>,
    door: Vec<[Vec3; 3]>,
    collision: Collision,
    door_open: bool,
}

impl Yard {
    /// Collision is not edited in place: when the door moves, it is built again from
    /// the triangles. That allocates, which is fine now and then, not every frame.
    fn rebuild(&mut self, door_open: bool) {
        let mut triangles = self.fixed.clone();
        if !door_open {
            triangles.extend_from_slice(&self.door);
        }
        self.collision = Collision::from_triangles(triangles);
        self.door_open = door_open;
    }
}

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Coin;

#[derive(Component)]
struct Door;

/// A trigger that works the door while something stands in it: the plate. From the
/// scene file's property `Opens` = "Door".
#[derive(Component)]
struct OpensDoor;

impl FromProperty for OpensDoor {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        (value.text()? == "Door").then_some(OpensDoor)
    }
}

/// The trigger that ends the walk. From the scene file's property `Finish`.
#[derive(Component)]
struct Finish;

impl FromProperty for Finish {
    fn from_property(_: &Value, _: &Properties) -> Option<Self> {
        Some(Finish)
    }
}

#[derive(Component)]
struct Watcher;

/// One of the crowd.
#[derive(Component)]
struct Bystander;

#[derive(Component)]
struct FollowCamera;

#[derive(Component)]
struct Hud;

/// What the player (or the script) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    /// x: right, y: away from the camera; no longer than 1.
    walk: Vec2,
    jump: bool,
}

/// What has happened so far, for the text on screen and for the checks.
#[derive(Resource, Default)]
struct Story {
    /// Which corner of [`PATH`] the script is walking to.
    corner: usize,
    coins: u32,
    /// Messages about the plate, and the frame of the first of each.
    plate_entered: u32,
    plate_left: u32,
    door_opened_at: u32,
    /// The player was named second in every message about a trigger.
    trigger_first: bool,
    finished: bool,
    /// Pairs that ended because a coin was taken away.
    coins_ended: u32,
    seen: bool,
    first_seen_at: u32,
    /// Frames (after the first) with the feet off the ground before the jump.
    airborne_before_jump: u32,
    jumped_at: u32,
    /// The highest the feet were while over the kerb, and at all.
    kerb: f32,
    highest: f32,
    /// Frames on which the camera had to come forward, and on which it still had
    /// something between it and the player afterwards.
    camera_pulled: u32,
    camera_blocked: u32,
    /// The time between `Update` and drawing (transforms are passed down and overlaps
    /// found there), summed over the 60 frames before the crowd and the last 60.
    late_alone: u32,
    late_crowded: u32,
    /// The player made a pair with one of the crowd.
    crowd_touched: bool,
}

fn main() {
    println!("bumps");
    App::new()
        .add_plugins(Ps2Plugin)
        // What the triggers of the scene file mean, as components of this game.
        .property::<OpensDoor>("Opens")
        .property::<Finish>("Finish")
        .insert_resource(ClearColor(SKY))
        .init_resource::<Intent>()
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (control, walk, react, watch, follow, crowd, hud).chain(),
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

/// The boxes of the yard that never move: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 7] = [
    // The ground.
    (
        Vec3::new(-8.0, -0.5, -22.0),
        Vec3::new(8.0, 0.0, 8.0),
        Color(96, 150, 90),
    ),
    // A kerb across the way: low enough to step onto.
    (
        Vec3::new(-3.0, 0.0, 0.0),
        Vec3::new(3.0, 0.25, 2.0),
        Color(170, 170, 160),
    ),
    // The wall, in two parts with a doorway between them.
    (
        Vec3::new(-8.0, 0.0, -5.5),
        Vec3::new(-1.0, 3.0, -5.0),
        Color(150, 120, 100),
    ),
    (
        Vec3::new(1.0, 0.0, -5.5),
        Vec3::new(8.0, 3.0, -5.0),
        Color(150, 120, 100),
    ),
    // The ledge the ramp leads to, and the one across the gap.
    (
        Vec3::new(3.0, 0.0, -14.0),
        Vec3::new(5.0, 1.5, -11.0),
        Color(170, 170, 160),
    ),
    (
        Vec3::new(3.0, 0.0, -18.5),
        Vec3::new(5.0, 1.5, -15.5),
        Color(170, 170, 160),
    ),
    // The watcher's post.
    (
        Vec3::new(-0.4, 0.0, -20.4),
        Vec3::new(0.4, 1.6, -19.6),
        Color(90, 90, 110),
    ),
];
const DOOR: (Vec3, Vec3) = (Vec3::new(-1.0, 0.0, -5.4), Vec3::new(1.0, 2.5, -5.1));
/// The ramp: from the ground at z = −8 up to the ledge at z = −11, between x = 3 and 5.
const RAMP: [Vec3; 6] = [
    Vec3::new(3.0, 0.0, -8.0),
    Vec3::new(5.0, 0.0, -8.0),
    Vec3::new(5.0, 1.5, -11.0),
    Vec3::new(3.0, 1.5, -11.0),
    Vec3::new(5.0, 0.0, -11.0),
    Vec3::new(3.0, 0.0, -11.0),
];
/// Its slope and its two sides, as corners of [`RAMP`].
const RAMP_TRIANGLES: [[u16; 3]; 4] = [[0, 1, 2], [0, 2, 3], [1, 4, 2], [0, 3, 5]];
const COINS: [Vec3; 3] = [
    Vec3::new(0.0, 0.7, 4.0),
    Vec3::new(0.0, 0.7, -7.0),
    Vec3::new(4.0, 2.2, -12.5),
];

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    // The yard: every box is a mesh to see and twelve triangles to bump into.
    let mut fixed = Vec::new();
    for (low, high, color) in BLOCKS {
        fixed.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    fixed.extend(RAMP_TRIANGLES.map(|triangle| triangle.map(|corner| RAMP[corner as usize])));
    let ramp = meshes.add(Mesh::new(RAMP.to_vec(), RAMP_TRIANGLES.to_vec()));
    let mut ramp = Mesh3d::new(ramp, Color(190, 170, 120));
    ramp.double_sided = true;
    commands.spawn((ramp, Transform::IDENTITY));
    let door = block(DOOR.0, DOOR.1).to_vec();
    let door_mesh = meshes.add(Mesh::cuboid(DOOR.1 - DOOR.0));
    commands.spawn((
        Door,
        Mesh3d::new(door_mesh, Color(200, 80, 60)),
        Transform::from_translation((DOOR.0 + DOOR.1) * 0.5),
    ));
    let mut yard = Yard {
        fixed,
        door,
        collision: Collision::from_triangles(Vec::new()),
        door_open: false,
    };
    yard.rebuild(false);
    commands.insert_resource(yard);

    // The scene file: where the player starts, and the two triggers. Spawning it makes
    // their entities, each with a `Collider` that is a trigger.
    let level = match scenes.load("levels/LVL_Bumps.scn", &mut display, &mut meshes) {
        Ok(level) => level,
        Err(error) => panic!("could not load the level: {error:?}"),
    };
    let start = scenes
        .spawn_points(level)
        .next()
        .map_or(Vec3::ZERO, |(_, at)| at.translation);
    scenes.spawn(level, &mut commands);

    // The player: its transform is where its feet are. The `Character` walks it; the
    // `Collider`, a ball at its waist, is what coins and triggers notice.
    let character = Character::default();
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.5, 1.2, 0.5)));
    commands
        .spawn((
            Player,
            character,
            Collider::sphere(character.radius)
                .with_offset(Vec3::Y * character.waist)
                .with_layers(PLAYER, COIN | ZONE),
            Transform::from_translation(start),
        ))
        .with_child((
            Mesh3d::new(body, Color(240, 200, 60)),
            Transform::from_xyz(0.0, 0.6, 0.0),
        ));
    // Coins are on a layer of their own and notice nothing: only the player's mask
    // makes pairs with them.
    let coin = meshes.add(Mesh::cube(0.4));
    for at in COINS {
        commands.spawn((
            Coin,
            Collider::sphere(0.4).with_layers(COIN, 0),
            Mesh3d::new(coin, Color(250, 230, 90)),
            Rotate { speed: 3.0 },
            Transform::from_translation(at),
        ));
    }
    let eye = meshes.add(Mesh::cube(0.6));
    commands.spawn((
        Watcher,
        Mesh3d::new(eye, Color(90, 90, 110)),
        Transform::from_translation(EYE),
    ));
    commands.spawn((
        FollowCamera,
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 70.0,
        },
        Transform::from_translation(start + CAMERA).looking_at(start + Vec3::Y, Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// Turns the controller (or, during the first frames, the script) into an [`Intent`].
fn control(
    stats: Res<FrameStats>,
    yard: Res<Yard>,
    gamepads: Query<&Gamepad>,
    players: Query<(&Transform, &Character), With<Player>>,
    mut story: ResMut<Story>,
    mut intent: ResMut<Intent>,
) {
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: walk to the next corner of the path, and jump where the floor
        // ahead is far below the feet (the gap between the two ledges).
        let Ok((at, character)) = players.single() else {
            return;
        };
        let feet = at.translation;
        let Some(&corner) = PATH.get(story.corner) else {
            return;
        };
        let way = Vec3::new(corner.x - feet.x, 0.0, corner.y - feet.z);
        if way.length() < 0.2 {
            story.corner += 1;
            return;
        }
        let way = way.normalize();
        intent.walk = Vec2::new(way.x, -way.z);
        let ahead = yard.collision.ground(feet + way * 0.7 + Vec3::Y * 0.5, 0.0);
        intent.jump = character.grounded
            && story.corner == 3
            && ahead.is_none_or(|floor| feet.y - floor > 0.5);
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut walk = gamepad.left_stick();
    if walk.length_squared() < 0.04 {
        walk = gamepad.dpad(); // a worn stick never rests exactly at the centre
    }
    intent.walk = walk.clamp_length_max(1.0);
    intent.jump = gamepad.just_pressed(GamepadButton::South);
}

/// Moves the player: all of it is [`Character::walk`].
fn walk(
    time: Res<Time>,
    stats: Res<FrameStats>,
    intent: Res<Intent>,
    yard: Res<Yard>,
    mut story: ResMut<Story>,
    mut players: Query<(&mut Transform, &mut Character), With<Player>>,
) {
    let Ok((mut at, mut character)) = players.single_mut() else {
        return;
    };
    // The stick's "up" is away from the camera, which looks along −z.
    let velocity = Vec3::new(intent.walk.x, 0.0, -intent.walk.y) * SPEED;
    let jumps = intent.jump && character.grounded;
    at.translation = character.walk(
        &yard.collision,
        at.translation,
        velocity,
        intent.jump,
        time.delta_secs(),
    );
    // Fallen off the yard: back to the middle of it.
    if at.translation.y < -10.0 {
        at.translation = Vec3::new(0.0, 0.5, 3.0);
        character.rising = 0.0;
    }
    // For the checks.
    let feet = at.translation;
    if jumps && story.jumped_at == 0 {
        story.jumped_at = stats.frame;
    }
    if story.jumped_at == 0 && stats.frame > 2 && !character.grounded {
        story.airborne_before_jump += 1;
    }
    if feet.z > 0.4 && feet.z < 1.6 {
        story.kerb = story.kerb.max(feet.y);
    }
    story.highest = story.highest.max(feet.y);
}

/// What the overlaps mean in this game: the plate works the door, the finish ends the
/// walk, and a coin that touches the player is taken.
#[allow(clippy::too_many_arguments)]
fn react(
    mut commands: Commands,
    stats: Res<FrameStats>,
    overlaps: Res<Overlaps>,
    mut started: MessageReader<OverlapStarted>,
    mut ended: MessageReader<OverlapEnded>,
    mut yard: ResMut<Yard>,
    mut story: ResMut<Story>,
    players: Query<Entity, With<Player>>,
    coins: Query<(), With<Coin>>,
    plates: Query<(), With<OpensDoor>>,
    finishes: Query<(), With<Finish>>,
    mut doors: Query<&mut Transform, With<Door>>,
) {
    let Ok(player) = players.single() else { return };
    // Messages: something began or stopped touching. In a pair with a trigger the
    // trigger is `a`.
    let mut door = None;
    for &OverlapStarted { a, b } in started.read() {
        // What a trigger means is a component it got from its property in the file.
        let (plate, finish) = (plates.contains(a), finishes.contains(a));
        if !plate && !finish {
            continue;
        }
        story.trigger_first |= b == player;
        if plate {
            story.plate_entered += 1;
            if story.door_opened_at == 0 {
                story.door_opened_at = stats.frame;
            }
            door = Some(true);
        } else {
            story.finished = true;
        }
    }
    for &OverlapEnded { a, b } in ended.read() {
        if plates.contains(a) && b == player {
            story.plate_left += 1;
            door = Some(false);
        }
        // A coin that was taken is gone by now: its entity cannot be asked anything.
        if a == player || b == player {
            story.coins_ended +=
                (commands.get_entity(a).is_err() || commands.get_entity(b).is_err()) as u32;
        }
    }
    if let Some(open) = door
        && open != yard.door_open
    {
        yard.rebuild(open);
        if let Ok(mut door) = doors.single_mut() {
            // An open door is slid up out of the way.
            door.translation.y = (DOOR.0.y + DOOR.1.y) * 0.5 + if open { 2.6 } else { 0.0 };
        }
    }
    // The list: what touches the player right now.
    for other in overlaps.touching(player) {
        if coins.contains(other) {
            commands.entity(other).despawn();
            story.coins += 1;
        }
    }
}

/// The watcher sees the player when nothing of the yard is between its eye and the
/// player's head, and shows it by its colour.
fn watch(
    stats: Res<FrameStats>,
    yard: Res<Yard>,
    mut story: ResMut<Story>,
    players: Query<&Transform, With<Player>>,
    mut watchers: Query<&mut Mesh3d, With<Watcher>>,
) {
    let Ok(player) = players.single() else { return };
    let head = player.translation + Vec3::Y * HEAD;
    story.seen = yard.collision.segment(EYE, head).is_none();
    if story.seen && story.first_seen_at == 0 {
        story.first_seen_at = stats.frame;
    }
    if let Ok(mut watcher) = watchers.single_mut() {
        watcher.color = if story.seen {
            Color(240, 60, 60)
        } else {
            Color(90, 90, 110)
        };
    }
}

/// Keeps the camera behind and above the player, and in front of whatever would
/// hide the player from it.
fn follow(
    yard: Res<Yard>,
    mut story: ResMut<Story>,
    players: Query<&Transform, (With<Player>, Without<FollowCamera>)>,
    mut cameras: Query<&mut Transform, With<FollowCamera>>,
) {
    let (Ok(player), Ok(mut camera)) = (players.single(), cameras.single_mut()) else {
        return;
    };
    let head = player.translation + Vec3::Y * HEAD;
    let mut from = player.translation + CAMERA;
    // Something between the head and where the camera wants to be: the camera goes
    // to just this side of it.
    if let Some(hit) = yard.collision.segment(head, from) {
        from = head + (from - head) * ((hit.distance - 0.3).max(0.5) / (from - head).length());
        story.camera_pulled += 1;
    }
    story.camera_blocked += yard.collision.segment(head, from).is_some() as u32;
    *camera = Transform::from_translation(from).looking_at(head, Vec3::Y);
}

/// At [`CROWD_FRAME`]: 200 colliders beside the yard, on a layer of their own, to see
/// what a crowd costs. They notice each other and not the player.
fn crowd(
    mut commands: Commands,
    stats: Res<FrameStats>,
    overlaps: Res<Overlaps>,
    mut story: ResMut<Story>,
    players: Query<Entity, With<Player>>,
    crowd: Query<(), With<Bystander>>,
) {
    if stats.frame == CROWD_FRAME {
        let mut seed = 7u32;
        let mut random = |span: f32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1 << 24) as f32 * span
        };
        for number in 0..CROWD_SIZE {
            let at = Vec3::new(20.0 + random(60.0), 0.5, random(60.0) - 30.0);
            let shape = if number % 2 == 0 {
                Collider::sphere(0.5)
            } else {
                Collider::cuboid(Vec3::splat(0.5))
            };
            commands.spawn((
                Bystander,
                shape.with_layers(CROWD, CROWD),
                Transform::from_translation(at),
            ));
        }
    }
    if (CROWD_FRAME - 60..CROWD_FRAME).contains(&stats.frame) {
        story.late_alone += stats.profile.late_micros;
    }
    if (CHECK_FRAME - 60..CHECK_FRAME).contains(&stats.frame) {
        story.late_crowded += stats.profile.late_micros;
    }
    if let Ok(player) = players.single() {
        story.crowd_touched |= overlaps.touching(player).any(|other| crowd.contains(other));
    }
}

/// Rewrites the line of text ten times a second.
fn hud(
    stats: Res<FrameStats>,
    yard: Res<Yard>,
    story: Res<Story>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    text.text = format!(
        "COINS {}/3   DOOR {}   {}{}",
        story.coins,
        if yard.door_open { "OPEN" } else { "SHUT" },
        if story.seen { "SEEN" } else { "HIDDEN" },
        if story.finished { "   DONE" } else { "" },
    );
}

/// Runs once, at the start of frame `CHECK_FRAME`.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    overlaps: Res<Overlaps>,
    yard: Option<Res<Yard>>,
    story: Res<Story>,
    players: Query<(&Transform, &Character), With<Player>>,
    triggers: Query<(&Name, &Collider, Has<Mesh3d>)>,
    spawn_points: Query<&SpawnPoint>,
    coins: Query<(), With<Coin>>,
    crowd: Query<(), With<Bystander>>,
) {
    let Some(yard) = yard else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let player = players.single().ok();
    println!("  {:?}", stats.profile);
    println!(
        "frame {}: player at {:?}, {} coins, door opened at {}, seen from {}, jumped at {}, \
         camera pulled in on {} frames, {} triangles, work {} us",
        stats.frame,
        player.map(|(at, _)| at.translation),
        story.coins,
        story.door_opened_at,
        story.first_seen_at,
        story.jumped_at,
        story.camera_pulled,
        stats.triangles,
        stats.work_micros
    );
    println!(
        "after Update, a frame: {} us without the crowd, {} us with {} more colliders ({} pairs, {} dropped)",
        story.late_alone / 60,
        story.late_crowded / 60,
        crowd.iter().count(),
        overlaps.pairs().len(),
        overlaps.dropped()
    );

    // Triggers from the scene file.
    let trigger = |wanted: &str| {
        triggers
            .iter()
            .find(|(name, ..)| name.as_str() == wanted)
            .map(|(_, collider, drawn)| (*collider, drawn))
    };
    // An empty: a box one metre each way, before the object's scale.
    t.check(
        "the Trigger property on an empty makes a box that is a trigger",
        trigger("Plate").is_some_and(|(collider, _)| {
            collider.trigger
                && collider.shape == Shape::Cuboid { half: Vec3::ONE }
                && collider.offset == Vec3::ZERO
        }),
    );
    // A mesh: as large as the mesh (here 2 m a side, standing on the object's origin),
    // a ball because the property says "sphere", and not drawn.
    t.check(
        "a Trigger with a mesh takes the mesh's size and is not drawn",
        trigger("Finish").is_some_and(|(collider, drawn)| {
            collider.trigger
                && collider.shape == Shape::Sphere { radius: 1.0 }
                && collider.offset == Vec3::Y
                && !drawn
        }),
    );
    t.check(
        "Layers and Mask properties set the trigger's layers",
        ["Plate", "Finish"].iter().all(|name| {
            trigger(name).is_some_and(|(collider, _)| collider.layers == ZONE && collider.mask == 0)
        }) && spawn_points.iter().count() == 1,
    );

    // Messages.
    t.check(
        "walking onto the plate and off it sends one message each",
        story.plate_entered == 1 && story.plate_left == 1,
    );
    t.check(
        "a message about a trigger names the trigger first",
        story.trigger_first,
    );
    // The plate begins 2.5 m before the door: 0.35 m further out the player's ball
    // reaches it, about half a second into the walk from 8.5 m away.
    t.check(
        "the plate opened the door as the player reached it, and it is shut again",
        story.door_opened_at > 60 && story.door_opened_at < 140 && !yard.door_open,
    );
    t.check("the finish trigger was reached", story.finished);

    // Overlaps by layer.
    t.check(
        "the three coins were taken by touching them",
        story.coins == 3 && coins.is_empty() && story.coins_ended == 3,
    );
    t.check(
        "the crowd touches itself but not the player",
        crowd.iter().count() == CROWD_SIZE as usize
            && !story.crowd_touched
            && !overlaps.pairs().is_empty()
            && overlaps.dropped() == 0,
    );
    // What is left: the crowd's own pairs and the finish with the player in it.
    let player_entity = overlaps
        .pairs()
        .iter()
        .filter(|(a, _)| triggers.contains(*a))
        .count();
    t.check(
        "the list of pairs holds the player in the finish, trigger first",
        player_entity == 1,
    );

    // Rays.
    t.check(
        "the watcher saw the player only once the door was open",
        story.first_seen_at >= story.door_opened_at
            && story.first_seen_at <= story.door_opened_at + 2,
    );
    // From the start towards the door, 1 m up: the door's face is 11.1 m away and
    // faces back along the ray.
    let from = Vec3::new(0.0, 1.0, 6.0);
    let shut = yard.collision.ray(from, Vec3::NEG_Z, 50.0);
    t.check(
        "a ray finds the shut door: distance, point and direction",
        shut.is_some_and(|hit| {
            (hit.distance - 11.1).abs() < 0.001
                && (hit.point - Vec3::new(0.0, 1.0, -5.1)).length() < 0.001
                && (hit.normal - Vec3::Z).length() < 0.001
        }),
    );
    // With the door away the same ray goes through the doorway to the watcher's post.
    let open = Collision::from_triangles(yard.fixed.clone());
    t.check(
        "with the door open the same ray goes through to the post",
        open.ray(from, Vec3::NEG_Z, 50.0)
            .is_some_and(|hit| (hit.distance - 25.6).abs() < 0.001),
    );
    t.check(
        "a ray that is too short, or over the wall, meets nothing",
        yard.collision.ray(from, Vec3::NEG_Z, 11.0).is_none()
            && yard
                .collision
                .segment(Vec3::new(4.0, 3.5, 6.0), Vec3::new(4.0, 3.5, -10.0))
                .is_none()
            && yard
                .collision
                .segment(Vec3::new(4.0, 2.5, 6.0), Vec3::new(4.0, 2.5, -10.0))
                .is_some(),
    );
    t.check(
        "the camera came forward for the wall and never looked through one",
        story.camera_pulled > 10 && story.camera_blocked == 0,
    );

    // The character.
    t.check(
        "the kerb was climbed and left without a hop",
        (story.kerb - 0.25).abs() < 0.001 && story.airborne_before_jump == 0,
    );
    t.check(
        "the ramp was walked up and the gap jumped",
        story.jumped_at > 0
            && story.highest > 2.0
            && player.is_some_and(|(at, character)| {
                character.grounded
                    && (at.translation.y - 1.5).abs() < 0.001
                    && (at.translation - Vec3::new(4.0, 1.5, -17.0)).length() < 0.3
            }),
    );
    // A walker of the same size sent at the wall beside the door for two seconds: it
    // stops a radius short of the wall, and sent at it aslant it slides along.
    let mut walker = Character::default();
    let mut feet = Vec3::new(-4.0, 0.0, -2.0);
    for _ in 0..100 {
        feet = walker.walk(&yard.collision, feet, Vec3::NEG_Z * SPEED, false, 0.02);
    }
    let stopped = (feet.z - (-5.0 + walker.radius)).abs() < 0.01 && feet.x == -4.0;
    for _ in 0..50 {
        feet = walker.walk(
            &yard.collision,
            feet,
            Vec3::new(-2.0, 0.0, -2.0),
            false,
            0.02,
        );
    }
    t.check(
        "a wall stops a walker and lets it slide along",
        stopped && (feet.z - (-5.0 + walker.radius)).abs() < 0.01 && (feet.x + 6.0).abs() < 0.01,
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the walk is yours from now on
}
