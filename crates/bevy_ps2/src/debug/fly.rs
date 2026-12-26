//! A camera to fly round a level with, whatever the game's own cameras are doing.
use super::{DebugKeys, DebugTime};
use crate::camera::{CameraPriority, FirstPerson, View};
use crate::input::Port;
use crate::render3d::Camera3d;
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryState;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_time::{Real, Time};
use bevy_transform::components::Transform;
use ps2_rt::float::{atan2, sqrt};

/// A camera to look round a level with. Added by [`DebugPlugin`](crate::DebugPlugin);
/// switched on by setting `active` or with the button combination of
/// [`DebugKeys`](crate::DebugKeys).
///
/// It starts where the picture's viewpoint is and takes over from the game's cameras
/// (it is a [`Camera3d`] of its own with the highest [`CameraPriority`], which is
/// removed again when `active` goes back to false; the game's cameras are not touched).
/// The left stick moves it the way it looks and sideways, the right stick turns it,
/// L1 and R1 take it down and up, and holding `boost_button` makes it faster.
///
/// While it flies the game stands still (`freeze`): the game's clock, Bevy's
/// `Time<Virtual>`, is paused, so everything that moves by `Time` stops, and the sticks
/// that fly the camera do not also walk the player. The camera itself moves by
/// `Time<Real>`. In a game without a 3D camera it does nothing.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct FlyCamera {
    /// Whether the camera flies now. Set it, or press the combination of `DebugKeys`.
    pub active: bool,
    /// Metres a second at full stick, and how many times faster with the boost button.
    pub speed: f32,
    /// How many times faster it flies with the boost button held. 4 by default.
    pub boost: f32,
    /// Radians a second at full stick.
    pub turn_speed: f32,
    /// Pause the game's clock while flying (the default). With `false` the game runs
    /// on underneath, and sees the sticks too.
    pub freeze: bool,
    /// Held to fly faster: R2 unless changed.
    pub boost_button: GamepadButton,
    /// Stick up looks down, as in a plane.
    pub invert: bool,
    /// Where the camera is, and which way it looks: radians about the upright axis
    /// (0 looks along −z, more turns left) and above the horizon. Set when it takes
    /// over; yours to change while it flies.
    pub position: Vec3,
    /// Radians about the upright axis: 0 looks along −z, more turns left.
    pub yaw: f32,
    /// Radians above the horizon.
    pub pitch: f32,
    /// The camera's entity while it flies.
    eye: Option<Entity>,
}

impl Default for FlyCamera {
    fn default() -> Self {
        FlyCamera {
            active: false,
            speed: 6.0,
            boost: 4.0,
            turn_speed: 2.0,
            freeze: true,
            boost_button: GamepadButton::RightTrigger2,
            invert: false,
            position: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            eye: None,
        }
    }
}

/// The furthest the fly camera looks up and down, in radians: just short of straight.
const PITCH_LIMIT: f32 = 1.5;

impl FlyCamera {
    /// The camera's entity while it flies; `None` otherwise.
    pub fn entity(&self) -> Option<Entity> {
        self.eye
    }

    fn look(&self) -> FirstPerson {
        FirstPerson {
            yaw: self.yaw,
            pitch: self.pitch,
            stick: None,
            turn_speed: self.turn_speed,
            pitch_limit: PITCH_LIMIT,
            invert: self.invert,
        }
    }

    /// The rotation that looks the way it looks.
    pub fn rotation(&self) -> Quat {
        self.look().rotation()
    }

    /// Looks the way `rotation` does (any roll is dropped).
    pub fn look_along(&mut self, rotation: Quat) {
        let forward = rotation * Vec3::NEG_Z;
        self.yaw = atan2(-forward.x, -forward.z);
        let level = sqrt(forward.x * forward.x + forward.z * forward.z);
        self.pitch = atan2(forward.y, level).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }

    /// One frame of flying: turns by the `right` stick, then moves by the `left` one
    /// (up on it is the way the camera looks, climbing or diving with it) and by
    /// `lift` (−1 down, 1 up, along the world's upright), for `seconds` of time.
    pub fn fly(&mut self, left: Vec2, right: Vec2, lift: f32, boosted: bool, seconds: f32) {
        let mut look = self.look();
        look.turn(right, seconds);
        (self.yaw, self.pitch) = (look.yaw, look.pitch);
        let metres = self.speed * if boosted { self.boost } else { 1.0 } * seconds;
        let ahead = look.rotation() * Vec3::NEG_Z;
        // (Both sticks pushed into a corner are no faster than one pushed straight.)
        let way = (ahead * left.y + look.right() * left.x).clamp_length_max(1.0);
        self.position += (way + Vec3::Y * lift) * metres;
    }
}

/// The plugin's system: takes over and hands back, and flies in between. Returns at
/// once while the camera is not in use.
pub(crate) fn fly(
    world: &mut World,
    pads: &mut QueryState<(&Gamepad, &Port)>,
    cameras: &mut QueryState<(), With<Camera3d>>,
) {
    let mut camera = *world.resource::<FlyCamera>();
    if !camera.active && camera.eye.is_none() {
        return;
    }
    // An eye that something else has removed is gone: start again.
    if let Some(eye) = camera.eye
        && world.get_entity(eye).is_err()
    {
        camera.eye = None;
    }
    match (camera.active, camera.eye) {
        // Handing back: the camera goes, the game's clock runs again.
        (false, Some(eye)) => {
            world.despawn(eye);
            camera.eye = None;
            world.resource_mut::<DebugTime>().frozen = false;
        }
        // Taking over, from where the picture was last drawn from.
        (true, None) => {
            if cameras.iter(world).next().is_none() {
                // A 2D game: a camera would switch 3D on for nothing.
                camera.active = false;
            } else {
                let view = world.resource::<View>();
                let (lens, eye) = (view.lens(), view.eye());
                camera.position = eye.translation;
                camera.look_along(eye.rotation);
                let place =
                    Transform::from_translation(camera.position).with_rotation(camera.rotation());
                camera.eye = Some(world.spawn((lens, place, CameraPriority(i32::MAX))).id());
            }
        }
        _ => {}
    }
    if let (true, Some(eye)) = (camera.active, camera.eye) {
        world.resource_mut::<DebugTime>().frozen = camera.freeze;
        let port = world.resource::<DebugKeys>().port;
        let seconds = world.resource::<Time<Real>>().delta_secs();
        if let Some((pad, _)) = pads.iter(world).find(|(_, at)| **at == port) {
            let held = |button| pad.pressed(button) as i32 as f32;
            let lift = held(GamepadButton::RightTrigger) - held(GamepadButton::LeftTrigger);
            let boosted = pad.pressed(camera.boost_button);
            camera.fly(pad.left_stick(), pad.right_stick(), lift, boosted, seconds);
        }
        let place = Transform::from_translation(camera.position).with_rotation(camera.rotation());
        if let Some(mut own) = world.get_mut::<Transform>(eye)
            && *own != place
        {
            *own = place;
        }
    }
    if *world.resource::<FlyCamera>() != camera {
        *world.resource_mut::<FlyCamera>() = camera;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn it_flies_the_way_it_looks() {
        let mut camera = FlyCamera::default();
        // Level, looking along −z: stick up for one second is `speed` metres that way.
        camera.fly(Vec2::Y, Vec2::ZERO, 0.0, false, 1.0);
        assert!(near(camera.position, Vec3::new(0.0, 0.0, -6.0)));
        // Stick right: sideways, to the right of the way it looks.
        camera.fly(Vec2::X, Vec2::ZERO, 0.0, false, 0.5);
        assert!(near(camera.position, Vec3::new(3.0, 0.0, -6.0)));
        // Looking up at 45°, forward climbs.
        let mut camera = FlyCamera {
            pitch: core::f32::consts::FRAC_PI_4,
            ..Default::default()
        };
        camera.fly(Vec2::Y, Vec2::ZERO, 0.0, false, 1.0);
        let step = 6.0 * core::f32::consts::FRAC_1_SQRT_2;
        assert!(near(camera.position, Vec3::new(0.0, step, -step)));
    }

    #[test]
    fn the_shoulder_buttons_lift_it_and_the_boost_is_faster() {
        let mut camera = FlyCamera::default();
        camera.fly(Vec2::ZERO, Vec2::ZERO, 1.0, false, 0.5);
        assert!(near(camera.position, Vec3::new(0.0, 3.0, 0.0)));
        camera.fly(Vec2::ZERO, Vec2::ZERO, -1.0, true, 0.5);
        assert!(near(camera.position, Vec3::new(0.0, 3.0 - 12.0, 0.0)));
        // A corner of the stick is no faster than straight.
        let mut camera = FlyCamera::default();
        camera.fly(Vec2::ONE, Vec2::ZERO, 0.0, false, 1.0);
        assert!((camera.position.length() - 6.0).abs() < 1e-4);
        // No time, no movement.
        camera.fly(Vec2::ONE, Vec2::ONE, 1.0, true, 0.0);
        assert!((camera.position.length() - 6.0).abs() < 1e-4);
    }

    #[test]
    fn the_right_stick_turns_it_and_it_stops_short_of_straight_up() {
        let mut camera = FlyCamera::default();
        // A quarter turn to the right, then forward: along +x.
        let seconds = core::f32::consts::FRAC_PI_2 / camera.turn_speed;
        camera.fly(Vec2::ZERO, Vec2::X, 0.0, false, seconds);
        assert!((camera.yaw + core::f32::consts::FRAC_PI_2).abs() < 1e-5);
        camera.fly(Vec2::Y, Vec2::ZERO, 0.0, false, 1.0);
        assert!(near(camera.position, Vec3::new(6.0, 0.0, 0.0)));
        camera.fly(Vec2::ZERO, Vec2::Y, 0.0, false, 10.0);
        assert_eq!(camera.pitch, PITCH_LIMIT);
        let mut inverted = FlyCamera {
            invert: true,
            ..Default::default()
        };
        inverted.fly(Vec2::ZERO, Vec2::Y, 0.0, false, 0.1);
        assert!(inverted.pitch < 0.0);
    }

    #[test]
    fn it_takes_over_looking_the_way_the_view_did() {
        let mut camera = FlyCamera::default();
        for (yaw, pitch) in [(0.0, 0.0), (0.7, 0.3), (-2.5, -1.1), (3.0, 1.2)] {
            let from = FlyCamera {
                yaw,
                pitch,
                ..Default::default()
            };
            camera.look_along(from.rotation());
            assert!(camera.rotation().angle_between(from.rotation()) < 1e-3);
        }
        // A rolled view: the same direction, upright.
        let rolled = Quat::from_rotation_y(0.5) * Quat::from_rotation_z(0.4);
        camera.look_along(rolled);
        assert!(near(camera.rotation() * Vec3::NEG_Z, rolled * Vec3::NEG_Z));
        assert!((camera.rotation() * Vec3::X).y.abs() < 1e-4);
    }
}
