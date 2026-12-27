//! The lamp: shines in a colour, more or less brightly.
//!
//! In Blender: the root of the collection `PROP_Lamp` has `Kind` = `Lamp`, so every
//! copy of the prop is one; a copy's marker may set `Brightness`, `Tint` or `Lit` for
//! itself. A mesh object of a level with `Kind` = `Lamp` is one too.
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::Children;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ps2::{Color, Field, Fields, Kind, KindInfo, KindShape, Mesh3d};

#[derive(Component, Debug, PartialEq)]
pub struct Lamp {
    pub brightness: f32,
    pub tint: Color,
    pub lit: bool,
    /// The colour of the haze round it, and how solid that is (0 to 255).
    pub glow: (Color, u8),
}

impl Lamp {
    /// The colour its head is drawn in.
    pub fn shown(&self) -> Color {
        if !self.lit {
            return Color(40, 40, 45);
        }
        let share = (self.brightness / 4.0).clamp(0.2, 1.0);
        let Color(r, g, b) = self.tint;
        let part = |part: u8| (part as f32 * share) as u8;
        Color(part(r), part(g), part(b))
    }
}

impl Kind for Lamp {
    const NAME: &'static str = "Lamp";
    const FIELDS: &'static [Field] = &[
        Field::number("Brightness", 1.0)
            .range(0.0, 4.0)
            .step(0.1)
            .about("How strongly it shines: 4 is full"),
        Field::color("Tint", Color(255, 255, 255)).about("The colour of its light"),
        Field::switch("Lit", true).about("Whether it is on when the level begins"),
        Field::color_alpha("Glow", Color(255, 240, 200), 128)
            .about("The haze round it: a colour, and how solid it is"),
    ];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Lamp {
            brightness: fields.number("Brightness"),
            tint: fields.color("Tint"),
            lit: fields.switch("Lit"),
            glow: fields.color_alpha("Glow"),
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, shine);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A light on a post")
            .group("Things")
            .shape(KindShape::Sphere, 0.3)
            .color(Color(255, 230, 150))
            .model("PROP_Lamp")
    }
}

/// Every lamp that is new or has changed: its head (the child called `….Head`), or the
/// lamp's own mesh if it has one, in the colour it shines in.
fn shine(
    lamps: Query<(Entity, &Lamp, Option<&Children>), Changed<Lamp>>,
    mut meshes: Query<(&mut Mesh3d, &Name)>,
) {
    for (entity, lamp, children) in &lamps {
        if let Ok((mut mesh, _)) = meshes.get_mut(entity) {
            mesh.color = lamp.shown();
        }
        for child in children.into_iter().flatten() {
            if let Ok((mut mesh, name)) = meshes.get_mut(*child)
                && name.as_str().ends_with("Head")
            {
                mesh.color = lamp.shown();
            }
        }
    }
}
