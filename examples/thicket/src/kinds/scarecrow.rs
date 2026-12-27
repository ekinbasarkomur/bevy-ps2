//! The scarecrow: a friend of the gardener's, set up almost wholly in Blender.
//!
//! In Blender: a mesh object with `Kind` = `Scarecrow`, and beside it the rules'
//! own properties, typed as custom properties: `Health`, `Team`, `KnockOnHit`,
//! `DespawnOnDeath`, `Resistance` with `ResistanceKind`. The game registers each with
//! the rule's `properties` function (see `main`), and each becomes the rule's
//! component on the object, with no line about scarecrows anywhere.
//!
//! The kind adds the one thing the file does not say: a shape to be hit by.
use crate::layer;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Vec3;
use bevy_ps2::{Collider, Color, Fields, Kind, KindInfo, KindShape};

#[derive(Component, Debug)]
pub struct Scarecrow;

impl Kind for Scarecrow {
    const NAME: &'static str = "Scarecrow";

    fn setup(entity: &mut EntityCommands, _: &Fields) -> Self {
        entity.insert(
            Collider::cuboid(Vec3::new(0.2, 0.75, 0.2))
                .with_offset(Vec3::Y * 0.75)
                .with_layers(layer::PEST, 0),
        );
        Scarecrow
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A post that can be hit; its rules are its own properties")
            .group("Garden")
            .shape(KindShape::Cube, 0.4)
            .color(Color(200, 170, 100))
    }
}
