//! The bin: a small thing on the pavement. It is worth nothing from far away, so it
//! exists only near the player and is drawn only nearer still.
//!
//! In Blender: the root of the collection `PROP_Bin` has `Kind` = `Bin` and
//! `DrawDistance` = 30, the draw distance of every copy. Each copy's marker has
//! `SpawnRadius` = 40. One copy in the square sets `DrawDistance` = 70 and
//! `SpawnRadius` = 90 for itself: that bin alone is there, and seen, from much
//! farther away.
//!
//! Nothing here mentions a distance: `DrawDistance` becomes the engine's
//! [`DrawWithin`](bevy_ps2::DrawWithin) by the rule `lib.rs` registers, and
//! `SpawnRadius` is read by the engine's [`Tiles`](bevy_ps2::Tiles).
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ps2::{Color, Field, Fields, Kind, KindInfo, KindShape, Mesh3d};

#[derive(Component, Debug, PartialEq)]
pub struct Bin {
    pub paint: Color,
}

impl Kind for Bin {
    const NAME: &'static str = "Bin";
    const FIELDS: &'static [Field] =
        &[Field::color("Paint", Color(60, 110, 70)).about("The colour it is painted")];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Bin {
            paint: fields.color("Paint"),
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, paint);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A litter bin: small, so it exists and is drawn only up close")
            .group("Street")
            .shape(KindShape::Cube, 0.4)
            .color(Color(60, 110, 70))
            .model("PROP_Bin")
    }
}

/// Every new bin: its mesh in its paint.
fn paint(mut bins: Query<(&Bin, &mut Mesh3d), Added<Bin>>) {
    for (bin, mut mesh) in &mut bins {
        mesh.color = bin.paint;
    }
}
