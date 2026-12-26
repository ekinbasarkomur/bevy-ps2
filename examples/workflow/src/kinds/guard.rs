//! The guard: a bot that walks from point to point.
//!
//! In Blender: an empty with `Kind` = `Guard`; `Round` names the objects it walks
//! between. A `Spawner` makes guards too (they have no round, and stand).
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ps2::{
    Color, FaceMovement, Field, Fields, Kind, KindInfo, KindShape, Model, MoveIntent, Unit,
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
    ];

    /// Once for each guard, when its scene is spawned (or a spawner makes it).
    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        let speed = fields.number("Speed");
        entity.insert((
            // What it looks like: the prop PROP_Bot, spawned under it.
            Model::prop("Bot"),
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
        }
    }

    /// Once for the game.
    fn systems(app: &mut App) {
        app.add_systems(Update, patrol);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A bot that walks from point to point")
            .group("Bots")
            .shape(KindShape::Cone, 0.6)
            .color(Color(220, 70, 60))
            .model("PROP_Bot")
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
