//! The guard: a bot that walks from point to point.
//!
//! In Blender: an empty with `Kind` = `Guard`; `Round` names the objects it walks
//! between. A `Spawner` makes guards too (they have no round, and stand, looking the
//! way their `Facing` says).
//!
//! What a guard looks like is the character `CH_Guard`: a mesh on bones, with the
//! animations `Walk` and `Idle`. Each guard has its own [`AnimationPlayer`], so each
//! moves its legs in its own time.
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    AnimationPlayer, Color, FaceMovement, Field, Fields, Kind, KindInfo, KindShape, Model,
    MoveIntent, Scenes, Unit,
};
use bevy_transform::components::Transform;

/// What every guard carries: where it is going.
#[derive(Component, Debug)]
pub struct Guard {
    /// The points of its round, in order.
    pub round: Vec<Entity>,
    /// The one it is walking to.
    pub next: usize,
    /// How many it has reached.
    pub reached: u32,
    /// Its walking speed, as it was set up (for the example's checks).
    pub speed: f32,
    /// The `Team` flags and the `Mood` it was set up with.
    pub team: u32,
    pub mood: usize,
    /// The way it looks when it begins: a direction of length 1.
    pub facing: Vec3,
}

impl Kind for Guard {
    const NAME: &'static str = "Guard";
    const FIELDS: &'static [Field] = &[
        Field::number("Speed", 2.0)
            .range(0.0, 10.0)
            .step(0.5)
            .unit(Unit::MetresPerSecond)
            .renamed_from("WalkSpeed")
            .about("How fast it walks its round"),
        Field::objects("Round")
            .group("Patrol")
            .about("The objects it walks between, in order"),
        Field::number("Reach", 0.3)
            .range(0.05, 5.0)
            .unit(Unit::Metres)
            .group("Patrol")
            .about("How near a point counts as reached"),
        Field::choice("Mood", &["calm", "alert"], "calm").about("How it begins"),
        Field::flags("Team", &["red", "blue", "green"], 0b001)
            .about("Whose side it is on; the same side does not fight itself"),
        Field::direction("Facing", [0.0, 0.0, -1.0]).about("The way it looks when it begins"),
    ];

    /// Once for each guard, when its scene is spawned (or a spawner makes it).
    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        let speed = fields.number("Speed");
        entity.insert((
            // What it looks like: the character CH_Guard, spawned under it, with
            // its bones and animations.
            Model::character("Guard"),
            // A character the engine walks: the guard only says where to.
            MoveIntent::default().speeds(speed, speed * 2.0, speed / 2.0),
            FaceMovement::default(),
            Reach(fields.number("Reach")),
        ));
        Guard {
            round: fields.entities("Round"),
            next: 0,
            reached: 0,
            speed,
            team: fields.flags("Team"),
            mood: fields.choice("Mood"),
            facing: fields.vector3("Facing"),
        }
    }

    /// Once for the game.
    fn systems(app: &mut App) {
        app.add_systems(Update, (face, patrol, animate).chain());
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A bot that walks from point to point")
            .group("Bots")
            .shape(KindShape::Cone, 0.6)
            .color(Color(220, 70, 60))
            .model("CH_Guard")
    }
}

/// How near a point counts as reached.
#[derive(Component)]
struct Reach(f32);

/// Every frame, for every guard there is: towards the next point of its round.
fn patrol(
    mut guards: Query<(&mut Guard, &mut MoveIntent, &Reach, &Transform)>,
    points: Query<&Transform>,
) {
    for (mut guard, mut intent, reach, at) in &mut guards {
        let Some(point) = guard
            .round
            .get(guard.next)
            .and_then(|&to| points.get(to).ok())
        else {
            intent.stop();
            continue;
        };
        if intent.head_for(at.translation, point.translation) < reach.0 {
            guard.next = (guard.next + 1) % guard.round.len();
            guard.reached += 1;
        }
    }
}

/// Once for every new guard: it looks the way its `Facing` says. (The figure looks
/// along -z, as every character does.)
fn face(mut guards: Query<(&Guard, &mut Transform), Added<Guard>>) {
    for (guard, mut at) in &mut guards {
        at.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, guard.facing.normalize_or(Vec3::NEG_Z));
    }
}

/// Every frame, for every guard: the animation for what it is doing. The player is on
/// the guard itself, put there when its figure was spawned, so each guard has one.
fn animate(
    scenes: Res<Scenes>,
    mut guards: Query<(&MoveIntent, &mut AnimationPlayer), With<Guard>>,
) {
    for (intent, mut player) in &mut guards {
        let name = if intent.wish == Vec2::ZERO {
            "Idle"
        } else {
            "Walk"
        };
        let wanted = scenes.animation(player.scene(), name);
        if wanted.is_some() && player.playing() != wanted {
            player.play(wanted.unwrap_or(0)).repeat = true;
        }
    }
}
