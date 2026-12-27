//! The beetle: walks at the gardener and bites; its shell turns most of a blow.
//!
//! In Blender: an empty with `Kind` = `Beetle`, or a `Spawner` = `Beetle` that makes
//! them.
//!
//! Three of the library's rules are on it, each one line of `setup`:
//!
//! - [`Health`]: six, unless the object says otherwise;
//! - [`Resistance`]: the shell. It takes a quarter of physical damage (`Shell` =
//!   0.25): the hoe's 2 is half a point to a beetle. Fire it takes whole;
//! - [`Team`]: the pests' side, so that one beetle's bite never lands on another.
//!
//! The bite is the engine's: a [`Hitbox`] in front of its head that is on for a tenth
//! of a second each time the beetle snaps ([`HitboxWindow`]).
use crate::kinds::Gardener;
use crate::{layer, side};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Vec3;
use bevy_ps2::{
    Collider, Color, Damage, FaceMovement, Field, Fields, HitFilter, Hitbox, HitboxWindow, Kind,
    KindInfo, KindShape, Model, MoveIntent, Unit,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use rules::{DespawnOnDeath, Health, Resistance, Team, kind};

/// What every beetle carries: how it hunts.
#[derive(Component, Debug)]
pub struct Beetle {
    /// How near the gardener must be for it to come, in metres.
    pub sight: f32,
    /// Seconds between two bites.
    pub bite_every: f32,
    /// Seconds until it may bite again.
    pub wait: f32,
    /// The entity with its bite's hit area.
    pub jaws: Entity,
}

/// How near it comes before it stands and bites.
const REACH: f32 = 0.9;

impl Kind for Beetle {
    const NAME: &'static str = "Beetle";
    const FIELDS: &'static [Field] = &[
        Field::number("Health", 6.0)
            .range(1.0, 100.0)
            .about("How much it takes before it dies"),
        Field::number("Shell", 0.25)
            .range(0.0, 1.0)
            .about("The share of a blow its shell lets through"),
        Field::number("Speed", 1.5)
            .range(0.0, 10.0)
            .unit(Unit::MetresPerSecond)
            .about("How fast it walks at the gardener"),
        Field::number("Sight", 2.5)
            .range(0.0, 50.0)
            .unit(Unit::Metres)
            .about("How near the gardener must be for it to come"),
        Field::number("Bite", 1.0)
            .range(0.0, 100.0)
            .about("What a bite takes"),
        Field::number("BiteEvery", 1.0)
            .range(0.1, 10.0)
            .unit(Unit::Seconds)
            .about("The time between two bites"),
    ];

    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        let speed = fields.number("Speed");
        let beetle = entity.id();
        // The bite: a ball in front of the head, for the beetle, seeing the gardener.
        let jaws = entity
            .commands()
            .spawn((
                Hitbox::ball(
                    Vec3::new(0.0, 0.3, -0.5),
                    0.45,
                    Damage::new(fields.number("Bite")),
                )
                .with_filter(HitFilter::mask(layer::GARDENER))
                .owned_by(beetle),
                HitboxWindow::time(0.0, 0.1),
                Transform::IDENTITY,
                ChildOf(beetle),
            ))
            .id();
        entity.insert((
            Model::prop("Beetle"),
            MoveIntent::default().speeds(speed, speed, speed),
            FaceMovement::default(),
            Collider::sphere(0.35)
                .with_offset(Vec3::Y * 0.3)
                .with_layers(layer::PEST, 0),
            // The rules.
            Health::new(fields.number("Health")),
            Resistance::NONE.taking(kind::PHYSICAL, fields.number("Shell")),
            Team(side::PESTS),
            DespawnOnDeath::after(0.3),
        ));
        Beetle {
            sight: fields.number("Sight"),
            bite_every: fields.number("BiteEvery"),
            wait: 0.0,
            jaws,
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, hunt);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("Walks at the gardener and bites; its shell turns most of a blow")
            .group("Pests")
            .shape(KindShape::Cone, 0.4)
            .color(Color(40, 40, 60))
            .model("PROP_Beetle")
    }
}

/// Every frame, for every beetle: towards the gardener if it is near, and a bite when
/// it is in reach. A dead beetle, and a beetle whose gardener is dead, stands.
fn hunt(
    time: Res<Time>,
    gardeners: Query<(&Transform, &Health), With<Gardener>>,
    mut beetles: Query<(&mut Beetle, &mut MoveIntent, &Transform, &Health), Without<Gardener>>,
    mut jaws: Query<&mut HitboxWindow>,
) {
    let prey = gardeners
        .iter()
        .find(|(_, health)| !health.is_dead())
        .map(|(at, _)| at.translation);
    for (mut beetle, mut intent, at, health) in &mut beetles {
        beetle.wait = (beetle.wait - time.delta_secs()).max(0.0);
        let Some(prey) = prey.filter(|_| !health.is_dead()) else {
            intent.stop();
            continue;
        };
        let far = at.translation.distance(prey);
        if far > beetle.sight {
            intent.stop();
        } else if far > REACH {
            intent.head_for(at.translation, prey);
        } else {
            intent.stop();
            // (Half a millisecond of slack: sixty sixtieths do not add up to one.)
            if beetle.wait < 0.0005
                && let Ok(mut window) = jaws.get_mut(beetle.jaws)
            {
                window.start();
                beetle.wait = beetle.bite_every;
            }
        }
    }
}
