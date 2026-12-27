//! The car: small, so it is drawn only nearby. It drives round its block all the
//! time, drawn or not.
//!
//! In Blender: the root of `PROP_Car` has `Kind` = `Car`, `DrawDistance` = 40 and
//! `Speed`. Each copy's marker stands in the middle of a block, which is the middle of
//! the rectangle the car drives round. The marker says how large the rectangle is
//! (`Round`) and how far along it the car starts (`Ahead`), and has `SpawnRadius` =
//! 120: a car exists three times as far away as it is drawn.
//!
//! Where a car is depends on the clock alone, not on what happened to it. So a car
//! that was despawned beyond its spawn radius and is spawned again is where it would
//! have been had it never gone.
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{Color, Field, Fields, Kind, KindInfo, KindShape, Mesh3d, Unit};
use bevy_time::Time;
use bevy_transform::components::Transform;

#[derive(Component, Debug, PartialEq)]
pub struct Car {
    /// Metres a second.
    pub speed: f32,
    /// The rectangle it drives round, with its marker in the middle: metres along x
    /// and along z.
    pub round: Vec2,
    /// How far along the rectangle it is when the clock says 0, in metres.
    pub ahead: f32,
    pub paint: Color,
}

impl Car {
    /// Where the car is `seconds` after the clock's start, from its marker, and the
    /// way it faces (the angle about the upright axis).
    pub fn place(&self, seconds: f32) -> (Vec3, f32) {
        let (wide, deep) = (self.round.x.max(1.0), self.round.y.max(1.0));
        let all = 2.0 * (wide + deep);
        let mut along = (self.speed * seconds + self.ahead) % all;
        if along < 0.0 {
            along += all;
        }
        // East along the north side, south, back west, and north again: from the
        // north-west corner.
        use core::f32::consts::{FRAC_PI_2, PI};
        let (from_corner, facing) = if along < wide {
            (Vec3::new(along, 0.0, 0.0), -FRAC_PI_2)
        } else if along < wide + deep {
            (Vec3::new(wide, 0.0, along - wide), PI)
        } else if along < 2.0 * wide + deep {
            (Vec3::new(2.0 * wide + deep - along, 0.0, deep), FRAC_PI_2)
        } else {
            (Vec3::new(0.0, 0.0, all - along), 0.0)
        };
        (from_corner - Vec3::new(wide, 0.0, deep) / 2.0, facing)
    }
}

impl Kind for Car {
    const NAME: &'static str = "Car";
    const FIELDS: &'static [Field] = &[
        Field::number("Speed", 8.0)
            .range(0.0, 30.0)
            .unit(Unit::MetresPerSecond)
            .about("How fast it drives"),
        Field::vector2("Round", [60.0, 60.0])
            .unit(Unit::Metres)
            .about("The rectangle it drives round, its marker in the middle: metres east to west, metres north to south"),
        Field::number("Ahead", 0.0)
            .range(0.0, 1000.0)
            .unit(Unit::Metres)
            .about("How far along the rectangle it starts"),
        Field::color("Paint", Color(200, 60, 50)).about("The colour of its body"),
    ];

    fn setup(_: &mut EntityCommands, fields: &Fields) -> Self {
        Car {
            speed: fields.number("Speed"),
            round: fields.vector2("Round"),
            ahead: fields.number("Ahead"),
            paint: fields.color("Paint"),
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, (paint, drive));
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("A small car that drives round a block, seen or not")
            .group("Street")
            .shape(KindShape::SingleArrow, 2.0)
            .color(Color(200, 60, 50))
            .model("PROP_Car")
    }
}

fn paint(mut cars: Query<(&Car, &mut Mesh3d), Added<Car>>) {
    for (car, mut mesh) in &mut cars {
        mesh.color = car.paint;
    }
}

/// Every car, every frame, whether anything draws it or not. (The query does not ask
/// about `OutOfDrawRange`: being too far to draw changes nothing here.)
fn drive(time: Res<Time>, mut cars: Query<(&Car, &mut Transform)>) {
    let seconds = time.elapsed_secs();
    for (car, mut at) in &mut cars {
        let (place, facing) = car.place(seconds);
        at.translation = place;
        at.rotation = Quat::from_rotation_y(facing);
    }
}
