//! The photo tour: only in a build with the feature `shots`
//! (`./x pc city --release --features=shots`), which `tools/doc-shots/city-frames.sh`
//! makes to take the pictures of `docs/distances.md`.
//!
//! Instead of the tour, the camera is put in one place after another, each with its
//! own settings, for 30 frames; the line printed for each says which frame to keep.
use crate::{Counts, Settings, with};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{Camera3d, FollowCamera, FrameStats};
use bevy_transform::components::Transform;
use ps2_rt::println;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, shots.after(crate::arrive).before(crate::apply));
}

/// Frames a picture's place is held for; the picture is of the 25th.
const HOLD: u32 = 30;
/// The frame the first begins: the tiles round the start are in by then.
const FIRST: u32 = 90;

/// The round hall, 4 m up; the camera looks at it from the north-west, from above.
const HALL: Vec3 = Vec3::new(96.0, 4.0, 32.0);
const fn from_hall(metres: f32) -> Vec3 {
    // (A direction of length 1: 2 west, 1 up, 1 north.)
    Vec3::new(
        HALL.x - 0.8165 * metres,
        HALL.y + 0.4082 * metres,
        HALL.z - 0.4082 * metres,
    )
}
/// Behind the player at the start, as the game's own camera stands.
const STREET: (Vec3, Vec3) = (Vec3::new(-7.0, 3.2, 5.0), Vec3::new(0.0, 1.4, 5.0));
/// High above the long street, looking east along it.
const ABOVE: (Vec3, Vec3) = (Vec3::new(-45.0, 45.0, 2.0), Vec3::new(50.0, 0.0, 2.0));

/// Name, where the camera is, what it looks at, and the settings (the places in
/// `DRAW` and `PIECES`, and the fog).
const SHOTS: [(&str, Vec3, Vec3, Settings); 13] = [
    ("lod-near", from_hall(20.0), HALL, with(2, 1, false)),
    ("lod-middle", from_hall(40.0), HALL, with(2, 1, false)),
    ("lod-far", from_hall(75.0), HALL, with(2, 1, false)),
    ("street", STREET.0, STREET.1, with(2, 1, true)),
    ("street-no-fog", STREET.0, STREET.1, with(2, 1, false)),
    ("street-no-distance", STREET.0, STREET.1, with(4, 1, false)),
    ("street-40", STREET.0, STREET.1, with(0, 1, true)),
    ("street-120", STREET.0, STREET.1, with(3, 1, true)),
    ("above-64", ABOVE.0, ABOVE.1, with(2, 0, false)),
    ("above-32", ABOVE.0, ABOVE.1, with(2, 1, false)),
    ("above-16", ABOVE.0, ABOVE.1, with(2, 2, false)),
    ("above-no-distance", ABOVE.0, ABOVE.1, with(4, 1, false)),
    ("above-fog", ABOVE.0, ABOVE.1, with(2, 1, true)),
];

fn shots(
    mut commands: Commands,
    stats: Res<FrameStats>,
    counts: Res<Counts>,
    mut settings: ResMut<Settings>,
    mut cameras: Query<(Entity, &mut Transform, Has<FollowCamera>), With<Camera3d>>,
) {
    let Ok((camera, mut at, follows)) = cameras.single_mut() else {
        return;
    };
    if follows {
        commands.entity(camera).remove::<FollowCamera>();
    }
    let Some(frame) = stats.frame.checked_sub(FIRST) else {
        return;
    };
    let Some((name, eye, target, wanted)) = SHOTS.get((frame / HOLD) as usize) else {
        return;
    };
    *at = Transform::from_translation(*eye).looking_at(*target, Vec3::Y);
    match frame % HOLD {
        0 => *settings = *wanted,
        // The name, the frame, and the triangles and meshes drawn then.
        25 => println!(
            "shot {name} {} {} {}",
            stats.frame, counts.triangles, counts.drawn
        ),
        _ => {}
    }
}
