//! The street lamp: a post drawn nearby, and its glow, a billboard, drawn from farther.
//!
//! In Blender: the root of `PROP_Lamp` has `Kind` = `Lamp` and `DrawDistance` = 45
//! for the post. `GlowDistance` is a field of the kind: the glow's own draw distance,
//! which this file turns into a [`DrawWithin`] **in code**. It comes to the same
//! component as the `DrawDistance` property does.
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Vec2;
use bevy_ps2::TextureId;
use bevy_ps2::{Billboard, Color, DrawWithin, Field, Fields, Kind, KindInfo, KindShape, Unit};
use bevy_transform::components::Transform;

#[derive(Component, Debug, PartialEq)]
pub struct Lamp {
    /// How far away its glow is drawn, in metres.
    pub glow_distance: f32,
    pub tint: Color,
}

/// The glow of a lamp: a child of the lamp with the billboard.
#[derive(Component)]
pub struct Glow;

/// The picture every glow shows: made once by `lib.rs`, before the first lamp.
#[derive(Resource)]
pub struct GlowTexture(pub TextureId);

/// How high above the lamp's foot the glow is.
const HEAD: f32 = 4.6;

impl Kind for Lamp {
    const NAME: &'static str = "Lamp";
    const FIELDS: &'static [Field] = &[
        Field::number("GlowDistance", 70.0)
            .range(0.0, 500.0)
            .unit(Unit::Metres)
            .about("How far away its glow is drawn; the post has the DrawDistance of the prop"),
        Field::color("Tint", Color(255, 225, 150)).about("The colour of its light"),
    ];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Lamp {
            glow_distance: fields.number("GlowDistance"),
            tint: fields.color("Tint"),
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, light);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A street lamp: a post, and a glow seen from farther away")
            .group("Street")
            .shape(KindShape::Sphere, 0.5)
            .color(Color(255, 225, 150))
            .model("PROP_Lamp")
    }
}

/// Every new lamp gets its glow: a billboard under it, with a draw distance of its own
/// set here, in code.
fn light(
    mut commands: Commands,
    texture: Option<Res<GlowTexture>>,
    lamps: Query<(Entity, &Lamp), Added<Lamp>>,
) {
    let Some(texture) = texture else { return };
    for (entity, lamp) in &lamps {
        let mut glow = Billboard::new(texture.0, Vec2::splat(1.6)).soft();
        glow.tint = lamp.tint;
        commands.spawn((
            Glow,
            glow,
            DrawWithin::new(lamp.glow_distance),
            Transform::from_xyz(0.0, HEAD, 0.0),
            ChildOf(entity),
        ));
    }
}
