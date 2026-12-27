//! The dewdrop: walk into it and it gives health.
//!
//! In Blender: an empty with `Kind` = `Dewdrop`.
//!
//! The rule is the library's [`HealOnTouch`]: the first hurt thing with a `Health`
//! that touches the drop is healed, and the drop is gone. The kind gives it a shape to
//! be touched by: a trigger that notices the gardener's layer.
use crate::layer;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Vec3;
use bevy_ps2::{Collider, Color, Field, Fields, Kind, KindInfo, KindShape, Model};
use rules::HealOnTouch;

#[derive(Component, Debug)]
pub struct Dewdrop;

impl Kind for Dewdrop {
    const NAME: &'static str = "Dewdrop";
    const FIELDS: &'static [Field] = &[Field::number("Heals", 2.0)
        .range(0.0, 100.0)
        .about("How much health it gives")];

    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        entity.insert((
            Model::prop("Dewdrop"),
            HealOnTouch::new(fields.number("Heals")),
            Collider::sphere(0.4)
                .with_offset(Vec3::Y * 0.3)
                .with_layers(layer::PICKUP, layer::GARDENER)
                .as_trigger(),
        ));
        Dewdrop
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("Heals who walks into it, and is gone")
            .group("Garden")
            .shape(KindShape::Sphere, 0.3)
            .color(Color(120, 190, 250))
            .model("PROP_Dewdrop")
    }
}
