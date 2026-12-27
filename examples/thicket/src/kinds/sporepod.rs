//! The spore pod: one blow kills it, and it bursts when it dies.
//!
//! In Blender: an empty with `Kind` = `Sporepod`. `Burst` and `BurstRadius` on one
//! object make that pod a worse one (the level's `Deathcap`).
//!
//! Its rule is the library's [`BlastOnDeath`], which holds one of the engine's
//! [`Blast`]s: the engine finds who is in reach, the rule says when. The burst is the
//! same for everyone within reach ([`Falloff::None`]) and of a kind of the game's own,
//! spores ([`SPORE`](crate::SPORE)). A pod is on no side: its burst hurts the
//! gardener, the pests and the next pod, which dies and bursts a frame later.
use crate::{SPORE, layer};
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Vec3;
use bevy_ps2::{
    Blast, Collider, Color, Damage, Falloff, Field, Fields, Kind, KindInfo, KindShape, Model, Unit,
};
use rules::{BlastOnDeath, DespawnOnDeath, Health};

#[derive(Component, Debug)]
pub struct Sporepod;

impl Kind for Sporepod {
    const NAME: &'static str = "Sporepod";
    const FIELDS: &'static [Field] = &[
        Field::number("Burst", 2.0)
            .range(0.0, 100.0)
            .about("What its burst takes from everything in reach"),
        Field::number("BurstRadius", 2.0)
            .range(0.0, 20.0)
            .unit(Unit::Metres)
            .about("How far its burst reaches"),
        Field::number("BurstKnock", 3.0)
            .range(0.0, 50.0)
            .unit(Unit::MetresPerSecond)
            .about("How hard its burst pushes what can be pushed"),
    ];

    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        let burst = Damage::new(fields.number("Burst"))
            .of_kind(SPORE)
            .with_knock(fields.number("BurstKnock"));
        entity.insert((
            Model::prop("Sporepod"),
            Collider::sphere(0.28)
                .with_offset(Vec3::Y * 0.7)
                .with_layers(layer::PEST, 0),
            Health::new(1.0),
            BlastOnDeath::new(
                Blast::new(fields.number("BurstRadius"), burst).with_falloff(Falloff::None),
            ),
            // Gone in the frame it bursts, after bursting.
            DespawnOnDeath::after(0.0),
        ));
        Sporepod
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("Bursts when it dies, and sets off the next")
            .group("Pests")
            .shape(KindShape::Sphere, 0.3)
            .color(Color(225, 215, 170))
            .model("PROP_Sporepod")
    }
}
