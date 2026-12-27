//! The mossling: a damp green lump that does not like fire.
//!
//! In Blender: an empty with `Kind` = `Mossling`.
//!
//! Its rule is the library's [`Resistance`], used the other way round: a share above 1.
//! A mossling takes fire twice (`Burns` = 2), so an ember jar's 3 is 6 to it, and a
//! blow of the hoe as it comes.
use crate::{layer, side};
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Vec3;
use bevy_ps2::{Collider, Color, Field, Fields, Kind, KindInfo, KindShape, Model, Unit};
use rules::{DespawnOnDeath, Health, Resistance, Team, kind};

#[derive(Component, Debug)]
pub struct Mossling;

impl Kind for Mossling {
    const NAME: &'static str = "Mossling";
    const FIELDS: &'static [Field] = &[
        Field::number("Health", 4.0)
            .range(1.0, 100.0)
            .about("How much it takes before it dies"),
        Field::number("Burns", 2.0)
            .range(0.0, 10.0)
            .about("The share of fire it takes: 2 is twice"),
        Field::number("Stays", 0.3)
            .range(0.0, 10.0)
            .unit(Unit::Seconds)
            .about("How long it lies there after it died"),
    ];

    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        entity.insert((
            Model::prop("Mossling"),
            Collider::sphere(0.4)
                .with_offset(Vec3::Y * 0.4)
                .with_layers(layer::PEST, 0),
            Health::new(fields.number("Health")),
            Resistance::NONE.taking(kind::FIRE, fields.number("Burns")),
            Team(side::PESTS),
            DespawnOnDeath::after(fields.number("Stays")),
        ));
        Mossling
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A lump of moss that takes fire twice")
            .group("Pests")
            .shape(KindShape::Sphere, 0.4)
            .color(Color(70, 150, 70))
            .model("PROP_Mossling")
    }
}
