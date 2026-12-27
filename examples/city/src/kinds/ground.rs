//! The ground of a tile: streets, pavements and the blocks between them.
//!
//! Each tile has its ground three times in the same place, cut by the converter into
//! pieces of 64, 32 and 16 metres (the custom property `DrawCell`). `Pieces` tells the
//! game which is which, and the game shows one of them: the one [`PieceSize`] names.
//! A game would have one ground; this one has three so that the size of the pieces
//! can be changed while it runs.
//!
//! A ground is drawn by the game's draw distance, piece by piece: it has no
//! `DrawDistance` of its own.
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ps2::{Color, Field, Fields, Hidden, Kind, KindInfo, KindShape, Unit};

#[derive(Component, Debug, PartialEq)]
pub struct Ground {
    /// The size of its pieces, in metres.
    pub pieces: u32,
}

/// The size of the pieces of ground that are shown, in metres.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceSize(pub u32);

impl Kind for Ground {
    const NAME: &'static str = "Ground";
    const FIELDS: &'static [Field] = &[Field::whole("Pieces", 32)
        .range(0.0, 512.0)
        .unit(Unit::Metres)
        .about(
            "The size of the pieces the converter cut it into: the same number as its DrawCell",
        )];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Ground {
            pieces: fields.whole("Pieces").max(0) as u32,
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, show_one);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A tile's ground, cut into pieces of one size")
            .group("City")
            .shape(KindShape::Circle, 8.0)
            .color(Color(90, 90, 95))
    }
}

/// Hides every ground whose pieces are not of the size in play: the new ones, and all
/// of them when the size changes. Hiding the object hides its pieces, which are its
/// children.
fn show_one(
    mut commands: Commands,
    size: Res<PieceSize>,
    grounds: Query<(Entity, Ref<Ground>, Has<Hidden>)>,
) {
    for (entity, ground, hidden) in &grounds {
        if !(size.is_changed() || ground.is_added()) {
            continue;
        }
        let hide = ground.pieces != size.0;
        if hide && !hidden {
            commands.entity(entity).insert(Hidden);
        } else if !hide && hidden {
            commands.entity(entity).remove::<Hidden>();
        }
    }
}
