//! The door: swings open, and knows what it leads to.
//!
//! In Blender: a mesh object with `Kind` = `Door`; `Opens` is picked from the scene's
//! objects and arrives in the game as that object's entity.
use alloc::string::String;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Quat;
use bevy_ps2::{Asset, Field, Fields, Kind, KindInfo, KindShape};
use bevy_time::Time;
use bevy_transform::components::Transform;

#[derive(Component, Debug)]
pub struct Door {
    /// The object it leads to, if it names one.
    pub opens: Option<Entity>,
    pub open: bool,
    /// How far it swings, in radians.
    pub swing: f32,
    /// How far it has swung.
    pub turned: f32,
    /// The level behind it: a name for `levels.switch_to`, or empty.
    pub leads: String,
}

impl Kind for Door {
    const NAME: &'static str = "Door";
    const FIELDS: &'static [Field] = &[
        Field::object("Opens").about("What the door leads to: another object of the level"),
        Field::switch("Open", false).about("Whether it stands open"),
        Field::angle("Swing", 90.0)
            .range(0.0, 180.0)
            .about("How far it swings when open"),
        Field::multiline("Sign", "").about("The words on it"),
        Field::asset("Leads", Asset::Level, "").about("The level behind it"),
    ];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Door {
            opens: fields.entity("Opens"),
            open: fields.switch("Open"),
            swing: fields.number("Swing"),
            turned: 0.0,
            leads: String::from(fields.text("Leads")),
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, swing);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("Swings open and leads somewhere")
            .group("Things")
            .shape(KindShape::SingleArrow, 1.0)
    }
}

/// Every door, towards open or shut, a radian a second.
fn swing(time: Res<Time>, mut doors: Query<(&mut Door, &mut Transform)>) {
    for (mut door, mut at) in &mut doors {
        let wanted = if door.open { door.swing } else { 0.0 };
        if door.turned == wanted {
            continue;
        }
        let step = time.delta_secs();
        door.turned = if door.turned < wanted {
            (door.turned + step).min(wanted)
        } else {
            (door.turned - step).max(wanted)
        };
        at.rotation = Quat::from_rotation_y(door.turned);
    }
}
