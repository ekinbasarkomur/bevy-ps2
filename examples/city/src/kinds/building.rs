//! The building: big, so it is drawn from as far away as it exists, in fewer
//! triangles the farther it is.
//!
//! In Blender, three collections are buildings, each by `Kind` = `Building` on its
//! root, each with its levels of detail made another way:
//!
//! - `PROP_Block`: an office block. Its coarser versions are made by hand, as the
//!   objects `Block_LOD1` and `Block_LOD2` in the same collection, each with a
//!   `LodDistance`. All three are in memory while a block is.
//! - `PROP_Tower`: the landmark. Its coarser versions are collections of their own,
//!   `PROP_Tower_LOD1` and `PROP_Tower_LOD2`: three files, of which only the ones near
//!   the tower's distance are in memory. Each copy says where they change, with
//!   `PropLodDistances` on its marker.
//! - `PROP_Rotunda`: the round hall. One model of 1,488 triangles; the converter
//!   makes its coarser versions (`LodLevels` = 2 and `LodDistances` on the object).
//!
//! Every root has `DrawDistance` = 0: always drawn, whatever the game's draw distance
//! is. And every copy's marker has a `SpawnRadius` far larger than the game's, so a
//! building is there long before a bin is.
//!
//! `Detail` is how the example knows which version of a tower is showing: the root of
//! `PROP_Tower_LOD1` says 1 and that of `PROP_Tower_LOD2` says 2. A block and the
//! rotunda carry a [`Lod`], which knows.
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ps2::{Color, Field, Fields, Kind, KindInfo, KindShape, Lod, Mesh3d};

#[derive(Component, Debug, PartialEq)]
pub struct Building {
    /// The colour its walls are painted: white leaves the model's own.
    pub paint: Color,
    /// The level of detail showing: 0 is the finest.
    pub detail: usize,
}

impl Kind for Building {
    const NAME: &'static str = "Building";
    const FIELDS: &'static [Field] = &[
        Field::color("Paint", Color(255, 255, 255))
            .about("The colour of its walls; white leaves the model's own"),
        Field::whole("Detail", 0)
            .range(0.0, 8.0)
            .about("Which level of detail this collection is: 0 for the finest. Set on the root of a coarser version's own collection"),
    ];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Building {
            paint: fields.color("Paint"),
            detail: fields.whole("Detail").max(0) as usize,
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, (paint, note_detail));
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A building: always drawn, in fewer triangles from far away")
            .group("City")
            .shape(KindShape::Cube, 8.0)
            .color(Color(200, 200, 210))
            .model("PROP_Block")
    }
}

/// Every new building: its mesh in its paint.
fn paint(mut buildings: Query<(&Building, &mut Mesh3d), Added<Building>>) {
    for (building, mut mesh) in &mut buildings {
        mesh.color = building.paint;
    }
}

/// A building with a [`Lod`] shows the level that says; the others keep the `Detail`
/// their collection was made with.
fn note_detail(mut buildings: Query<(&mut Building, &Lod), Changed<Lod>>) {
    for (mut building, lod) in &mut buildings {
        if building.detail != lod.level() {
            building.detail = lod.level();
        }
    }
}
