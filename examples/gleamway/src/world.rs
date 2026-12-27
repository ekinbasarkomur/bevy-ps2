//! What happens in a level: arriving, walking, glints, the gate, the way on, the HUD.
//!
//! The two levels are files (`Levels::switch_to` loads them with their collision). What
//! the game adds to the first one is made here in code: a wall with a gate across the
//! north of the hamlet, a humming stone, five glints and the plate that leads on. All of
//! it is spawned as children of the level's root, so it leaves with the level.

use alloc::{format, vec::Vec};
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::tween::Scale;
use bevy_ps2::{
    Actions, Anchor, AnimationPlayer, Audio, Autosave, Bar, BlobShadow, Camera3d, CameraBlend,
    CameraPriority, CameraShake, Character, ClearColor, Collider, Collision, Color, Cooldown,
    Delay, Ease, Fade, FixedCamera, FollowCamera, FromProperty, Levels, Mesh, Mesh3d, NineSlice,
    OverlapStarted, Overlaps, Port, Properties, Repeat, Rng, SaveData, Scenes, SoundEmitter,
    SoundListener, Swing, Text, Tween, Value, View,
};
use bevy_state::prelude::*;
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};

use crate::{
    GOLD, Go, INK, JUMP, Kept, MOVE, PLACES, Pending, Progress, Run, SWING, Screen, Session,
    Sounds, Tune, Z_HUD, leave, play_tune,
};

/// Metres a second on foot, and how quickly the character turns to face its way.
pub const SPEED: f32 = 4.5;
const TURN: f32 = 12.0;
/// The follow camera: metres behind and above.
pub const CAMERA_DISTANCE: f32 = 6.5;
pub const CAMERA_HEIGHT: f32 = 3.4;
/// Below this the character has fallen into the pond.
const DROWNED: f32 = -1.1;

/// The wall across the hamlet: where it stands, how thick and tall it is, and the
/// opening for the gate, which is in its middle.
pub const WALL_Z: f32 = -8.0;
const WALL_HALF_DEPTH: f32 = 0.3;
/// Taller than a jump reaches (`Character`'s 7.5 m/s and 20 m/s² come to 1.4 m).
const WALL_HEIGHT: f32 = 2.4;
const WALL_ENDS: f32 = 12.0;
pub const GATE_HALF_WIDTH: f32 = 1.0;
/// Seconds the gate takes to sink, and seconds the camera over it watches.
const GATE_SINKS: f32 = 1.2;
const GATE_WATCHED: f32 = 1.5;
/// The humming stone beside the gate, and how far its hum carries.
pub const STONE_AT: Vec3 = Vec3::new(9.5, 0.6, -5.5);
const STONE_HALF: f32 = 0.6;
pub const HUM_RANGE: f32 = 16.0;
/// The plate behind the gate.
pub const PAD_AT: Vec3 = Vec3::new(0.0, 0.0, -10.5);
/// The glints of the hamlet: on the lawn, by the flag, two behind the hut, and one
/// before the gate.
pub const GLINTS: [Vec3; 5] = [
    Vec3::new(-4.0, 0.9, 7.0),
    Vec3::new(-9.0, 0.9, 5.0),
    Vec3::new(-9.0, 0.9, -5.0),
    Vec3::new(-4.5, 0.9, -5.0),
    Vec3::new(0.0, 0.9, -5.0),
];
/// How many of them open the gate.
pub const NEEDED: u32 = 4;

/// What notices what (docs/collision.md, "Colliders and layers"): the player notices
/// things, things notice nothing, so two glints never make a pair.
const PLAYER: u16 = 1;
const THINGS: u16 = 2;

#[derive(Component)]
pub struct Player;

/// Something to collect.
#[derive(Component)]
pub struct Glint;

/// What a level's file marks with the custom property `Pickup`: a thing to take. The
/// pond's gems carry it, and [`furnish`] makes each of them a [`Glint`].
#[derive(Component)]
pub struct Pickup;

impl FromProperty for Pickup {
    fn from_property(_: &Value, _: &Properties) -> Option<Self> {
        Some(Pickup)
    }
}

/// What a level's file marks with the custom property `Goal`: where the game ends.
#[derive(Component)]
pub struct Goal;

impl FromProperty for Goal {
    fn from_property(_: &Value, _: &Properties) -> Option<Self> {
        Some(Goal)
    }
}

/// A glint that has been collected and is popping.
#[derive(Component)]
pub struct Taken;

#[derive(Component)]
pub struct Gate;

/// The camera that watches the gate open.
#[derive(Component)]
pub struct GateCamera;

/// A place that leads on: to the next level, or to the end.
#[derive(Component)]
pub struct WayOn;

/// The "+1" over a glint that was taken.
#[derive(Component)]
pub struct Popup;

/// The parts of the HUD.
#[derive(Component)]
pub struct HudPanel;
#[derive(Component)]
pub struct HudCount;
#[derive(Component)]
pub struct HudBar;
#[derive(Component)]
pub struct HudPlace;

/// A box from `low` to `high`, as corners, texture coordinates and triangles. A picture
/// covers `tile` metres and repeats. (`Mesh::cuboid` has no texture coordinates.)
struct Block {
    positions: Vec<Vec3>,
    uvs: Vec<Vec2>,
    triangles: Vec<[u16; 3]>,
}

impl Block {
    fn new() -> Block {
        Block {
            positions: Vec::new(),
            uvs: Vec::new(),
            triangles: Vec::new(),
        }
    }

    /// Adds a box.
    fn with(mut self, low: Vec3, high: Vec3, tile: f32) -> Block {
        let size = high - low;
        // Each face: a corner and the two edges from it, so that edge × edge points out
        // of the box. The corners then run anticlockwise seen from outside.
        let faces = [
            (
                Vec3::new(high.x, low.y, high.z),
                Vec3::NEG_Z * size.z,
                Vec3::Y * size.y,
            ),
            (low, Vec3::Z * size.z, Vec3::Y * size.y),
            (
                Vec3::new(low.x, low.y, high.z),
                Vec3::X * size.x,
                Vec3::Y * size.y,
            ),
            (
                Vec3::new(high.x, low.y, low.z),
                Vec3::NEG_X * size.x,
                Vec3::Y * size.y,
            ),
            (
                Vec3::new(low.x, high.y, high.z),
                Vec3::X * size.x,
                Vec3::NEG_Z * size.z,
            ),
            (low, Vec3::X * size.x, Vec3::Z * size.z),
        ];
        for (corner, across, up) in faces {
            let first = self.positions.len() as u16;
            let (wide, tall) = (across.length() / tile, up.length() / tile);
            self.positions
                .extend([corner, corner + across, corner + across + up, corner + up]);
            self.uvs.extend([
                Vec2::new(0.0, tall),
                Vec2::new(wide, tall),
                Vec2::new(wide, 0.0),
                Vec2::new(0.0, 0.0),
            ]);
            self.triangles
                .extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
        }
        self
    }

    fn mesh(self) -> Mesh {
        Mesh::new(self.positions, self.triangles).with_uvs(self.uvs)
    }

    /// The same triangles for a `Collision`, moved by `offset`.
    fn collision(&self, offset: Vec3, into: &mut Vec<[Vec3; 3]>) {
        into.extend(
            self.triangles
                .iter()
                .map(|corners| corners.map(|corner| self.positions[corner as usize] + offset)),
        );
    }
}

/// The wall's two halves, either side of the gate, where they stand in the level.
fn wall_block() -> Block {
    let (near, far) = (WALL_Z + WALL_HALF_DEPTH, WALL_Z - WALL_HALF_DEPTH);
    Block::new()
        .with(
            Vec3::new(-WALL_ENDS, 0.0, far),
            Vec3::new(-GATE_HALF_WIDTH, WALL_HEIGHT, near),
            2.0,
        )
        .with(
            Vec3::new(GATE_HALF_WIDTH, 0.0, far),
            Vec3::new(WALL_ENDS, WALL_HEIGHT, near),
            2.0,
        )
}

/// The gate, around its own middle at the ground: the entity is moved to open it.
fn gate_block() -> Block {
    Block::new().with(
        Vec3::new(-GATE_HALF_WIDTH, 0.0, -0.15),
        Vec3::new(GATE_HALF_WIDTH, WALL_HEIGHT, 0.15),
        2.0,
    )
}

fn stone_block() -> Block {
    Block::new().with(Vec3::splat(-STONE_HALF), Vec3::splat(STONE_HALF), 1.2)
}

pub fn wall_mesh() -> Mesh {
    wall_block().mesh()
}

pub fn gate_mesh() -> Mesh {
    gate_block().mesh()
}

pub fn stone_mesh() -> Mesh {
    stone_block().mesh()
}

/// The plate: a slab a few centimetres thick.
pub fn pad_mesh() -> Mesh {
    Block::new()
        .with(Vec3::new(-0.9, 0.0, -0.9), Vec3::new(0.9, 0.06, 0.9), 1.8)
        .mesh()
}

/// Where the gate stands when it is shut.
pub fn gate_at() -> Vec3 {
    Vec3::new(0.0, 0.0, WALL_Z)
}

/// What the wall, the stone and (while it is shut) the gate stop: the triangles for the
/// `Collision` the game hands to `Scenes`. A `Collision` is not edited in place: when
/// the gate opens, this is built again without it.
pub fn works(gate_shut: bool) -> Collision {
    let mut triangles = Vec::new();
    wall_block().collision(Vec3::ZERO, &mut triangles);
    stone_block().collision(STONE_AT, &mut triangles);
    if gate_shut {
        gate_block().collision(gate_at(), &mut triangles);
    }
    Collision::from_triangles(triangles)
}

/// A glint: eight faces, in two shades so that its turning shows.
pub fn glint_mesh() -> Mesh {
    let (wide, tall) = (0.26, 0.4);
    let positions = alloc::vec![
        Vec3::X * wide,
        Vec3::NEG_X * wide,
        Vec3::Y * tall,
        Vec3::NEG_Y * tall,
        Vec3::Z * wide,
        Vec3::NEG_Z * wide,
    ];
    let (mut triangles, mut colors) = (Vec::new(), Vec::new());
    for corner in 0..8u16 {
        let (x, y, z) = (corner & 1, 2 + (corner >> 1 & 1), 4 + (corner >> 2 & 1));
        // An odd number of negative sides turns the triangle over: swap two corners.
        let mirrored = (corner.count_ones() & 1) == 1;
        triangles.push(if mirrored { [x, z, y] } else { [x, y, z] });
        colors.push(if mirrored {
            Color(255, 255, 255)
        } else {
            Color(200, 170, 110)
        });
    }
    Mesh::new(positions, triangles).with_face_colors(colors)
}

/// A level has arrived: the character goes to its spawn point with the camera behind
/// it, the level's tune fades in, and a level reached on foot is saved.
#[allow(clippy::too_many_arguments)]
pub fn arrive(
    mut commands: Commands,
    levels: Res<Levels>,
    scenes: Res<Scenes>,
    kept: Res<Kept>,
    mut run: ResMut<Run>,
    mut clear: ResMut<ClearColor>,
    mut tune: ResMut<Tune>,
    mut audio: ResMut<Audio>,
    mut autosave: ResMut<Autosave>,
    mut players: Query<(Entity, &mut Transform, &mut Character), With<Player>>,
    mut cameras: Query<(&mut Transform, &mut FollowCamera), Without<Player>>,
) {
    let Some(level) = levels.scene() else {
        return;
    };
    clear.0 = PLACES[run.level].sky;
    play_tune(run.level, &mut tune, &mut audio);
    // The spawn point, by the name its object has in Blender.
    let start = scenes
        .spawn_point(level, "Start")
        .map_or(Vec3::ZERO, |at| at.translation);
    let behind = start + Vec3::new(0.0, CAMERA_HEIGHT, CAMERA_DISTANCE);
    (run.start, run.glints, run.total, run.needed) = (start, 0, 0, 0);
    (run.gate_open, run.leaving) = (false, false);

    // The character and its camera stay from level to level: they are found by what
    // they are (a `Player`, a `FollowCamera`), and made if there is none yet.
    let player = match players.single_mut() {
        Ok((player, mut at, mut character)) => {
            *at = Transform::from_translation(start);
            character.rising = 0.0;
            player
        }
        Err(_) => {
            let player = commands
                .spawn((
                    Player,
                    Session,
                    Character::default(),
                    // The wait between two footsteps.
                    Cooldown::new(0.3),
                    // Sounds in the world are heard from where the character stands.
                    SoundListener,
                    BlobShadow::new(0.45),
                    Collider::sphere(0.35)
                        .with_offset(Vec3::Y * 0.65)
                        .with_layers(PLAYER, THINGS),
                    Transform::from_translation(start),
                ))
                .id();
            scenes.spawn_under(kept.walker, player, &mut commands);
            player
        }
    };
    match cameras.single_mut() {
        Ok((mut at, mut follow)) => {
            // Where the camera is is its `Transform` and nothing else; the walls it
            // minds are the new level's.
            *at = Transform::from_translation(behind);
            follow.walls = Some(level);
            follow.yaw = 0.0;
        }
        Err(_) => {
            let follow = FollowCamera::new(player)
                .at(CAMERA_DISTANCE, CAMERA_HEIGHT)
                .swing(Swing::Fixed)
                .walls(level);
            commands.spawn((
                Camera3d {
                    fov_degrees: 55.0,
                    near: 0.5,
                    far: 80.0,
                },
                // Above the camera the level's file brings along.
                CameraPriority(1),
                follow,
                CameraShake::default(),
                // The view glides back here from the camera over the gate.
                CameraBlend::new(0.6),
                Session,
                Transform::from_translation(behind),
            ));
        }
    }
    if run.save_due {
        run.save_due = false;
        let progress = Progress {
            level: run.level as u8,
            glints: run.carried as u16,
            seconds: run.seconds,
        };
        // Only asked for here: the notice comes on, and two frames later it is written.
        autosave.request_slot(
            0,
            &progress.summary(),
            run.seconds as u32,
            progress.to_bytes(),
        );
    }
}

/// Puts into the level what the game adds to it.
#[allow(clippy::too_many_arguments)]
pub fn furnish(
    mut commands: Commands,
    levels: Res<Levels>,
    mut scenes: ResMut<Scenes>,
    kept: Res<Kept>,
    sounds: Res<Sounds>,
    mut run: ResMut<Run>,
    pickups: Query<(Entity, &Transform), With<Pickup>>,
    goals: Query<&Transform, With<Goal>>,
) {
    let Some(root) = levels.root() else {
        return;
    };
    let white = Color(255, 255, 255);
    let things = |collider: Collider| collider.with_layers(THINGS, 0);
    if run.level == 0 {
        // The hamlet: everything here is made in code.
        commands.spawn((
            Mesh3d::new(kept.wall, white).textured(kept.wall_picture),
            Transform::IDENTITY,
            ChildOf(root),
        ));
        let gate = commands
            .spawn((
                Gate,
                Mesh3d::new(kept.gate, white).textured(kept.gate_picture),
                Transform::from_translation(gate_at()),
                ChildOf(root),
            ))
            .id();
        commands.spawn((
            GateCamera,
            Camera3d {
                fov_degrees: 45.0,
                near: 0.5,
                far: 80.0,
            },
            FixedCamera::new(gate),
            CameraBlend::new(0.7).ease(Ease::CubicInOut),
            CameraPriority(0),
            Delay::new(GATE_WATCHED),
            Transform::from_xyz(4.5, 3.2, -2.5),
            ChildOf(root),
        ));
        commands.spawn((
            WayOn,
            Mesh3d::new(kept.pad, white).textured(kept.pad_picture),
            things(Collider::cuboid(Vec3::new(0.8, 1.0, 0.8)).with_offset(Vec3::Y)).as_trigger(),
            Transform::from_translation(PAD_AT),
            ChildOf(root),
        ));
        // The humming stone: a looped sound that belongs to a place. It is heard louder
        // the nearer the listener comes, and from the side it is on.
        commands.spawn((
            Mesh3d::new(kept.stone, white).textured(kept.stone_picture),
            SoundEmitter::looped(sounds.hum, HUM_RANGE).with_volume(220),
            Tween::scale(Vec3::ONE, Vec3::splat(1.08), 0.5)
                .ease(Ease::QuadraticInOut)
                .repeat(Repeat::PingPong),
            Transform::from_translation(STONE_AT),
            ChildOf(root),
        ));
        for at in GLINTS {
            // A turn in three steps of a third: a rotation tween goes the short way round.
            let third = |n: f32| Quat::from_rotation_y(n * core::f32::consts::TAU / 3.0);
            commands.spawn((
                Glint,
                Mesh3d::new(kept.glint, GOLD),
                things(Collider::sphere(0.55)),
                Tween::rotate(third(0.0), third(1.0), 0.5)
                    .then(third(2.0), 0.5)
                    .then(third(3.0), 0.5)
                    .repeat(Repeat::Loop),
                Transform::from_translation(at),
                ChildOf(root),
            ));
        }
        // What the wall and the gate stop. A level made in code has no scene: its
        // collision is handed to `Scenes` and gets an id like a loaded one. It was made
        // after the first `switch_to`, so it is unloaded with the level.
        run.works = Some(scenes.add_collision(works(true)));
        (run.total, run.needed) = (GLINTS.len() as u32, NEEDED);
    } else {
        // The pond: the level's file says where things are. Its gems are `PropSpawn`
        // objects with a `Pickup` property of the level's own (here the component
        // `Pickup`), and they turn by the prop's `Rotate` property; the game makes them
        // glints that bob.
        for (entity, at) in &pickups {
            let (low, high) = (at.translation, at.translation + Vec3::Y * 0.25);
            commands.entity(entity).insert((
                Glint,
                things(Collider::sphere(0.55)),
                Tween::translate(low, high, 0.8)
                    .ease(Ease::QuadraticInOut)
                    .repeat(Repeat::PingPong),
            ));
            run.total += 1;
        }
        // The end is at the object with the `Goal` property: a trigger around the
        // beacon, which hums.
        for goal in &goals {
            commands.spawn((
                WayOn,
                things(Collider::cuboid(Vec3::new(1.3, 1.5, 1.0))).as_trigger(),
                SoundEmitter::looped(sounds.hum, HUM_RANGE).with_volume(220),
                Transform::from_translation(goal.translation),
                ChildOf(root),
            ));
        }
        // FOG (not merged yet): the pond is where the level's fog will be switched on,
        // and switched off again in `open_title`.
    }
}

/// The HUD: a panel in the top left corner of the safe area with the count and a bar on
/// it, and the level's name in the top right.
pub fn open_hud(
    mut commands: Commands,
    run: Res<Run>,
    kept: Res<Kept>,
    mut places: Query<&mut Text, With<HudPlace>>,
) {
    let title = PLACES[run.level].title;
    if let Ok(mut place) = places.single_mut() {
        place.text = title.into();
        return;
    }
    // Anchors are for entities without a parent; what is on the panel is its child,
    // placed from the panel's middle and a little in front.
    commands
        .spawn((
            HudPanel,
            Session,
            NineSlice::new(kept.panel, 4, Vec2::new(208.0, 56.0)).scale(2),
            Anchor::TOP_LEFT,
            Transform::from_xyz(0.0, 0.0, Z_HUD),
        ))
        .with_children(|panel| {
            panel.spawn((
                HudCount,
                Text::new("", 2, INK),
                Transform::from_xyz(0.0, 9.0, 1.0),
            ));
            panel.spawn((
                HudBar,
                Bar::new(Vec2::new(176.0, 8.0), GOLD, Color(60, 64, 100)).value(0.0),
                Transform::from_xyz(0.0, -13.0, 1.0),
            ));
        });
    commands.spawn((
        HudPlace,
        Session,
        Text::new(title, 2, INK),
        Anchor::TOP_RIGHT,
        Transform::from_xyz(0.0, 0.0, Z_HUD),
    ));
}

/// Keeps the count and the bar up to date. Text and bar are written only when they
/// differ: a write is what makes the engine redraw them.
pub fn hud(
    run: Res<Run>,
    mut counts: Query<&mut Text, With<HudCount>>,
    mut bars: Query<&mut Bar, With<HudBar>>,
) {
    if !run.is_changed() {
        return;
    }
    let shown = format!("GLINTS {}/{}", run.glints, run.total);
    for mut count in &mut counts {
        if count.text != shown {
            count.text = shown.clone();
        }
    }
    let part = if run.total == 0 {
        0.0
    } else {
        run.glints as f32 / run.total as f32
    };
    for mut bar in &mut bars {
        if bar.value != part {
            bar.value = part;
        }
    }
}

/// Walks the character where the controller says, as seen from the camera.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn walk(
    time: Res<Time>,
    actions: Res<Actions>,
    fade: Res<Fade>,
    levels: Res<Levels>,
    scenes: Res<Scenes>,
    sounds: Res<Sounds>,
    mut run: ResMut<Run>,
    mut audio: ResMut<Audio>,
    mut rng: ResMut<Rng>,
    mut players: Query<
        (
            &mut Transform,
            &mut Character,
            &mut Cooldown,
            &mut AnimationPlayer,
        ),
        With<Player>,
    >,
    mut cameras: Query<(&mut FollowCamera, &mut CameraShake)>,
) {
    let (Ok((mut at, mut character, mut step, mut animation)), Some(collision)) = (
        players.single_mut(),
        levels.scene().and_then(|level| scenes.collision(level)),
    ) else {
        return;
    };
    let Ok((mut follow, mut shake)) = cameras.single_mut() else {
        return;
    };
    let seconds = time.delta_secs();
    run.seconds += seconds;
    // Nothing is asked of a character that is on its way out.
    let player = actions.player(Port::ONE);
    let listening = !fade.active() && !run.leaving;
    let stick = if listening {
        player.axis(MOVE)
    } else {
        Vec2::ZERO
    };
    // L1 and R1 (or the right stick) swing the camera round: to the right turns the
    // view right, so the camera goes round to the left.
    let swing = player.value(SWING);
    if swing != 0.0 && listening {
        follow.yaw -= swing * follow.turn_speed * seconds;
    }
    // "Up" on the stick is away from the camera. The camera stands on the side `yaw`
    // says (`Swing::Fixed`), so that is known without looking at where it is now.
    let (away, right) = if follow.yaw == 0.0 {
        (Vec3::NEG_Z, Vec3::X)
    } else {
        let (sin, cos) = (
            ps2_rt::float::sin(follow.yaw),
            ps2_rt::float::cos(follow.yaw),
        );
        (Vec3::new(-sin, 0.0, -cos), Vec3::new(cos, 0.0, -sin))
    };
    let velocity = (away * stick.y + right * stick.x) * SPEED;
    let jump = listening && player.just_pressed(JUMP);
    let mut feet = character.walk(collision, at.translation, velocity, jump, seconds);
    // The wall and the gate are a second `Collision`, the game's own: pushed out of it
    // the same way a character is pushed out of the level's walls.
    if let Some(works) = run.works.and_then(|works| scenes.collision(works)) {
        let waist = works.push_out(feet + Vec3::Y * character.waist, character.radius);
        (feet.x, feet.z) = (waist.x, waist.z);
    }
    if feet.y < DROWNED {
        // Into the pond: back to where the level began, with a splash and a jolt.
        feet = run.start;
        character.rising = 0.0;
        shake.add(0.6);
        audio.play(sounds.splash, 255);
    }
    at.translation = feet;

    let moving = velocity.length_squared() > 0.01;
    if moving {
        // Turn towards the way it walks (the character faces −z).
        let facing = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.normalize_or_zero());
        at.rotation = at.rotation.slerp(facing, (TURN * seconds).min(1.0));
        // A footstep now and then, each at a pitch of its own.
        if character.grounded
            && step.trigger()
            && let Some(voice) = audio.play(sounds.step, 110)
        {
            audio.set_pitch(voice, 800 + rng.below(500));
        }
    }
    let wanted = scenes.animation(animation.scene(), if moving { "Walk" } else { "Idle" });
    if let Some(wanted) = wanted
        && animation.playing() != Some(wanted)
    {
        animation.play(wanted);
    }
}

/// Takes the glints the character touches: each pops, a note plays, the count goes up.
#[allow(clippy::too_many_arguments)]
pub fn pick_up(
    mut commands: Commands,
    overlaps: Res<Overlaps>,
    view: Res<View>,
    sounds: Res<Sounds>,
    mut run: ResMut<Run>,
    mut audio: ResMut<Audio>,
    players: Query<Entity, With<Player>>,
    glints: Query<&GlobalTransform, (With<Glint>, Without<Taken>)>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    for other in overlaps.touching(player) {
        let Ok(at) = glints.get(other) else {
            continue;
        };
        run.glints += 1;
        audio.play(sounds.pick, 255);
        // The pop: a little larger, then gone. `tidy` despawns it when the tween ends.
        commands.entity(other).remove::<Collider>().insert((
            Taken,
            Tween::scale(Vec3::ONE, Vec3::splat(1.6), 0.1)
                .ease(Ease::QuadraticOut)
                .then(Vec3::splat(0.02), 0.18)
                .ease(Ease::QuadraticIn),
        ));
        // A "+1" where the glint is on screen, that drifts up (y grows downwards on
        // the screen) and goes.
        if let Some(on_screen) = view.world_to_screen(at.translation()) {
            let from = on_screen.extend(Z_HUD);
            commands.spawn((
                Popup,
                Session,
                Text::new("+1", 2, GOLD),
                Tween::translate(from, from - Vec3::Y * 40.0, 0.6).ease(Ease::QuadraticOut),
                Delay::new(0.6),
            ));
        }
        // PARTICLES (not merged yet): a burst of sparks at `at.translation()` goes here.
    }
}

/// Opens the gate once enough glints are found: its collision is taken away and it
/// sinks into the ground, with a camera of its own watching.
#[allow(clippy::too_many_arguments)]
pub fn gate(
    mut commands: Commands,
    sounds: Res<Sounds>,
    mut run: ResMut<Run>,
    mut scenes: ResMut<Scenes>,
    mut audio: ResMut<Audio>,
    gates: Query<(Entity, &Transform), With<Gate>>,
    mut shakes: Query<&mut CameraShake>,
    mut watchers: Query<(&mut CameraPriority, &mut Delay), With<GateCamera>>,
) {
    if run.gate_open || run.needed == 0 || run.glints < run.needed {
        return;
    }
    run.gate_open = true;
    if let Some(works) = run.works {
        // The same triangles without the gate, in the old collision's place.
        scenes.set_collision(works, self::works(false));
    }
    for (gate, at) in &gates {
        let sunk = at.translation - Vec3::Y * (WALL_HEIGHT + 0.1);
        commands
            .entity(gate)
            .insert(Tween::translate(at.translation, sunk, GATE_SINKS).ease(Ease::CubicInOut));
        // PARTICLES (not merged yet): dust along the gate's foot while it sinks.
    }
    audio.play(sounds.gate, 255);
    for mut shake in &mut shakes {
        shake.add(0.45);
    }
    // Cut over to the camera at the gate (it glides: it has a `CameraBlend`), and back
    // when its delay is over (`tidy`).
    for (mut priority, mut delay) in &mut watchers {
        priority.0 = 2;
        delay.restart();
    }
}

/// The character has walked into a place that leads on.
#[allow(clippy::too_many_arguments)]
pub fn ways_on(
    mut started: MessageReader<OverlapStarted>,
    ways: Query<(), With<WayOn>>,
    players: Query<(), With<Player>>,
    sounds: Res<Sounds>,
    mut run: ResMut<Run>,
    mut audio: ResMut<Audio>,
    mut fade: ResMut<Fade>,
    mut pending: ResMut<Pending>,
    mut next: ResMut<NextState<Screen>>,
) {
    // In a message about a trigger, the trigger is `a`.
    for &OverlapStarted { a, b } in started.read() {
        if run.leaving || !ways.contains(a) || !players.contains(b) {
            continue;
        }
        run.leaving = true;
        audio.play(sounds.leave, 255);
        if run.level + 1 < PLACES.len() {
            run.carried += run.glints;
            run.save_due = true;
            leave(Go::Level(run.level + 1), &mut fade, &mut pending);
        } else {
            next.set(Screen::Ending);
        }
    }
}

/// Removes what is over: glints that have popped, "+1"s that have drifted off; and
/// gives the view back to the follow camera when the gate has been watched.
pub fn tidy(
    mut commands: Commands,
    popped: Query<(Entity, &Tween<Scale>), With<Taken>>,
    popups: Query<(Entity, &Delay), With<Popup>>,
    mut watchers: Query<(&mut CameraPriority, &Delay), With<GateCamera>>,
) {
    for (glint, pop) in &popped {
        if pop.finished() {
            commands.entity(glint).despawn();
        }
    }
    for (popup, delay) in &popups {
        if delay.finished() {
            commands.entity(popup).despawn();
        }
    }
    for (mut priority, delay) in &mut watchers {
        if delay.just_finished() && priority.0 != 0 {
            priority.0 = 0;
        }
    }
}
