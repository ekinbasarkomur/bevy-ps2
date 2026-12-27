//! The pedestrian: a bot with bones that strolls to and fro.
//!
//! In Blender nothing is a pedestrian. An empty with `Spawner` = `Pedestrian` makes
//! them: three each, a few metres round it, and hands each the `Stroll` and `Speed`
//! set on the spawner.
//!
//! A pedestrian looks like the character `CH_Walker`: a mesh on three bones with the
//! animations `Walk` and `Idle`. Bending a mesh to its bones is the costly part of a
//! figure, so it happens only while the figure is drawn: the game's `DrawDistance`
//! rests the skin of a figure out of range, and `animate` here stops the bones' own
//! animation as well. The stroll goes on: where a pedestrian is does not depend on
//! being seen.
//!
//! Its draw distance is set **in code**, in `setup`.
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    AnimationPlayer, Color, DrawWithin, Field, Fields, Kind, KindInfo, KindShape, Model,
    OutOfDrawRange, Scenes, Unit,
};
use bevy_time::Time;
use bevy_transform::components::Transform;

/// How far away a pedestrian is drawn, in metres.
pub const DRAWN_WITHIN: f32 = 35.0;

#[derive(Component, Debug, PartialEq)]
pub struct Pedestrian {
    /// Metres a second.
    pub speed: f32,
    /// How far it walks before it turns round, in metres.
    pub stroll: f32,
    /// Where it began, once it has: the middle of its stroll.
    pub home: Option<Vec3>,
    /// Seconds it has been strolling.
    pub walked: f32,
}

impl Kind for Pedestrian {
    const NAME: &'static str = "Pedestrian";
    const FIELDS: &'static [Field] = &[
        Field::number("Speed", 1.4)
            .range(0.0, 6.0)
            .unit(Unit::MetresPerSecond)
            .about("How fast it strolls"),
        Field::number("Stroll", 10.0)
            .range(0.0, 60.0)
            .unit(Unit::Metres)
            .about("How far it walks before it turns round"),
    ];

    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        entity.insert((
            // What it looks like: the character CH_Walker, bones and all.
            Model::character("Walker"),
            // Its own draw distance, set here and not in Blender. On the pedestrian's
            // own entity, so that this entity gets the marker `OutOfDrawRange`.
            DrawWithin::new(DRAWN_WITHIN).with_radius(1.0),
        ));
        Pedestrian {
            speed: fields.number("Speed"),
            stroll: fields.number("Stroll"),
            home: None,
            walked: 0.0,
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, (stroll, animate).chain());
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A bot that strolls to and fro; made by a spawner")
            .group("Bots")
            .shape(KindShape::Cone, 0.6)
            .color(Color(90, 130, 230))
            .model("CH_Walker")
    }
}

/// Every pedestrian, drawn or not: along its line and back. Each strolls along x or
/// along z, by where it began, so that a spawner's three do not walk in step.
fn stroll(time: Res<Time>, mut walkers: Query<(&mut Pedestrian, &mut Transform)>) {
    let step = time.delta_secs();
    for (mut walker, mut at) in &mut walkers {
        let home = *walker.home.get_or_insert(at.translation);
        walker.walked += step;
        let reach = walker.stroll.max(0.1);
        // A triangle wave: out to `reach`, back to the start, and so on.
        let gone = (walker.speed * walker.walked) % (2.0 * reach);
        let (out, forwards) = if gone < reach {
            (gone, true)
        } else {
            (2.0 * reach - gone, false)
        };
        let along = if (home.x + home.z) as i32 % 2 == 0 {
            Vec3::X
        } else {
            Vec3::Z
        };
        at.translation = home + along * out;
        // The figure looks along -z.
        let way = if forwards { along } else { -along };
        at.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, way);
    }
}

/// The legs move only while the figure is drawn.
fn animate(
    scenes: Res<Scenes>,
    mut walkers: Query<(&mut AnimationPlayer, Has<OutOfDrawRange>), With<Pedestrian>>,
) {
    for (mut player, unseen) in &mut walkers {
        if player.playing().is_none()
            && let Some(walk) = scenes.animation(player.scene(), "Walk")
        {
            player.play(walk).repeat = true;
        }
        let speed = if unseen { 0.0 } else { 1.0 };
        if player.speed != speed {
            player.speed = speed;
        }
    }
}
