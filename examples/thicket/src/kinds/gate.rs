//! The gate: where the gardener comes into the garden, and comes back to.
//!
//! In Blender: an empty with `Kind` = `Gate`. It does nothing itself: the gardener's
//! `Gate` field names it.
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ps2::{Color, Fields, Kind, KindInfo, KindShape};

#[derive(Component, Debug)]
pub struct Gate;

impl Kind for Gate {
    const NAME: &'static str = "Gate";

    fn setup(_: &mut EntityCommands, _: &Fields) -> Self {
        Gate
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("Where the gardener comes back to")
            .group("Garden")
            .shape(KindShape::Cube, 0.5)
            .color(Color(225, 195, 90))
    }
}
