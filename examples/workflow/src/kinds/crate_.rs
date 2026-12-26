//! The crate: a thing with a weight and something in it. (The file is `crate_.rs`
//! because `crate` is a word of the language.)
//!
//! In Blender: a mesh object with `Kind` = `Crate`.
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ps2::{Field, Fields, Kind, KindInfo, KindShape};

#[derive(Component, Debug, PartialEq)]
pub struct Crate {
    pub weight: f32,
    pub contents: Vec<String>,
}

impl Kind for Crate {
    const NAME: &'static str = "Crate";
    const FIELDS: &'static [Field] = &[
        Field::number("Weight", 10.0)
            .range(0.0, 100.0)
            .about("Kilograms: how hard it is to push"),
        Field::text("Contents", "")
            .list()
            .about("What falls out when it breaks: names with commas between"),
    ];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Crate {
            weight: fields.number("Weight"),
            contents: fields.list("Contents").map(String::from).collect(),
        }
    }

    // (No systems: a crate does nothing by itself.)

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A box with a weight and something in it")
            .group("Things")
            .shape(KindShape::Cube, 0.4)
    }
}
