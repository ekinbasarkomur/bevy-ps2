//! A critically damped spring: moves a value towards a target as fast as it can without
//! ever passing it, the same for any length of frame.
//!
//! A spring pulls towards the target; damping slows it down. *Critical* damping is the
//! amount that gets there fastest without swinging past. Adding it up step by step
//! (velocity += force × time) blows up when the spring is stiff or a frame is long; the
//! exact solution of the spring's equation, used here, is stable at every step:
//!
//! ```text
//! ω     = stiffness (larger: gets there sooner)
//! e     = exp(−ω · step)
//! diff  = value − target
//! temp  = (velocity + ω · diff) · step
//! velocity = (velocity − ω · temp) · e
//! value    = target + (diff + temp) · e
//! ```
//!
//! So one frame of 1/25 s comes to the same place as two of 1/50 s (to the last few
//! digits), and a value that starts at rest never goes past its target.
//!
//! Where to use one: the body of a climbing character hanging from its hands
//! ([`crate::Climb`]); a camera easing back out from a wall or catching up with its
//! target (the engine's [`FollowCamera`](crate::FollowCamera) eases its own way; a game
//! can move its own camera with a spring); the height of the hips over uneven ground;
//! soft movement in menus. Plain arithmetic, nothing runs unless a game calls it.
use bevy_math::{Quat, Vec4};
use core::ops::{Add, Mul, Sub};

/// `t` such that `(1 + t)·e^(−t) = 0.5`: a value starting at rest has gone half way to
/// its target after `t / ω` seconds.
const HALF: f32 = 1.678_347;
/// The same for 99 % of the way: `(1 + t)·e^(−t) = 0.01`.
const SETTLE: f32 = 6.638_352;

/// A critically damped spring: how stiff it is. Keep the value and its velocity in your
/// own component and call [`step`](Self::step) once a frame.
///
/// ```ignore
/// const FOLLOW: Spring = Spring::settling(0.3); // 99 % of the way in 0.3 s
/// FOLLOW.step(&mut body, &mut body_velocity, target, time.delta_secs());
/// ```
///
/// Works on anything that can be added, subtracted and multiplied by a number: `f32`,
/// `Vec2`, `Vec3`, `Vec3A`, `Vec4`. Rotations: [`rotate`](Self::rotate).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// Stiffness, ω, per second: the larger, the sooner it gets there.
    pub omega: f32,
}

impl Spring {
    /// A spring of stiffness `omega` per second.
    pub const fn new(omega: f32) -> Spring {
        Spring { omega }
    }

    /// A spring that takes a value at rest half way to its target in `seconds`.
    pub const fn half_life(seconds: f32) -> Spring {
        Spring::new(HALF / seconds)
    }

    /// A spring that takes a value at rest 99 % of the way to its target in `seconds`.
    pub const fn settling(seconds: f32) -> Spring {
        Spring::new(SETTLE / seconds)
    }

    /// Moves `value` (with its `velocity`, in units a second) towards `target` for
    /// `seconds`. The target is taken to stay where it is during the step.
    #[inline]
    pub fn step<T>(&self, value: &mut T, velocity: &mut T, target: T, seconds: f32)
    where
        T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
    {
        self.at(seconds).step(value, velocity, target);
    }

    /// The spring worked out for steps of `seconds`, for a game with a fixed step: the
    /// one `exp` done once instead of every frame.
    pub fn at(&self, seconds: f32) -> SpringStep {
        let seconds = seconds.max(0.0);
        SpringStep {
            omega: self.omega,
            seconds,
            fade: bevy_math::ops::exp(-self.omega * seconds),
        }
    }

    /// Turns `rotation` towards `target`, with `velocity` the rotation's own rate of
    /// change (keep it in your component, starting at `Vec4::ZERO`).
    ///
    /// The four numbers of the rotation are sprung on their own and made length 1 again:
    /// the turn follows the straight path between the two rotations (as
    /// [`Quat::lerp`] does), which for the turns of a body over a frame or two is the
    /// shortest one to well within a degree. No `acos` or `atan`: cheap on the console.
    pub fn rotate(&self, rotation: &mut Quat, velocity: &mut Vec4, target: Quat, seconds: f32) {
        let now = Vec4::from(*rotation);
        let mut to = Vec4::from(target);
        // The same rotation, written the near way round.
        if now.dot(to) < 0.0 {
            to = -to;
        }
        let mut value = now;
        self.step(&mut value, velocity, to, seconds);
        let length = value.length_squared();
        *rotation = if length > 1e-12 {
            Quat::from_vec4(value * (1.0 / ps2_rt::float::sqrt(length)))
        } else {
            target
        };
    }
}

/// A [`Spring`] worked out for one length of step ([`Spring::at`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringStep {
    omega: f32,
    seconds: f32,
    /// `exp(−ω · seconds)`.
    fade: f32,
}

impl SpringStep {
    /// One step of the spring: `value` and `velocity` move towards `target`.
    #[inline]
    pub fn step<T>(&self, value: &mut T, velocity: &mut T, target: T)
    where
        T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
    {
        let diff = *value - target;
        let temp = (*velocity + diff * self.omega) * self.seconds;
        *velocity = (*velocity - temp * self.omega) * self.fade;
        *value = target + (diff + temp) * self.fade;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::Vec3;

    #[test]
    fn from_rest_it_never_passes_the_target() {
        for omega in [0.5, 4.0, 30.0, 400.0] {
            for seconds in [1.0 / 60.0, 1.0 / 50.0, 0.1, 1.0] {
                let spring = Spring::new(omega);
                let (mut x, mut v) = (0.0f32, 0.0f32);
                let mut last = x;
                for _ in 0..2000 {
                    spring.step(&mut x, &mut v, 1.0, seconds);
                    assert!(x <= 1.0, "{omega} {seconds}: {x}");
                    assert!(x >= last, "{omega} {seconds}: went back {last} -> {x}");
                    last = x;
                }
                assert!((x - 1.0).abs() < 1e-3, "{omega} {seconds}: {x}");
            }
        }
    }

    #[test]
    fn half_life_and_settling_take_the_time_they_say() {
        let run = |spring: Spring, seconds: f32| {
            let (mut x, mut v) = (0.0f32, 0.0f32);
            let frames = (seconds * 600.0).round() as u32;
            for _ in 0..frames {
                spring.step(&mut x, &mut v, 1.0, 1.0 / 600.0);
            }
            x
        };
        assert!((run(Spring::half_life(0.2), 0.2) - 0.5).abs() < 1e-3);
        assert!((run(Spring::settling(0.3), 0.3) - 0.99).abs() < 1e-3);
        // And not before.
        assert!(run(Spring::settling(0.3), 0.25) < 0.98);
    }

    #[test]
    fn the_same_for_any_length_of_frame() {
        let spring = Spring::settling(0.5);
        let end = |frames: u32| {
            let (mut x, mut v) = (Vec3::new(2.0, -1.0, 0.5), Vec3::new(0.0, 3.0, 0.0));
            for _ in 0..frames {
                spring.step(&mut x, &mut v, Vec3::ZERO, 0.6 / frames as f32);
            }
            (x, v)
        };
        let (x1, v1) = end(1);
        for frames in [2, 3, 30, 36, 300] {
            let (x, v) = end(frames);
            assert!((x - x1).length() < 1e-4, "{frames}: {x} {x1}");
            assert!((v - v1).length() < 1e-3, "{frames}: {v} {v1}");
        }
    }

    #[test]
    fn a_fixed_step_is_the_same_as_the_plain_one() {
        let spring = Spring::new(9.0);
        let step = spring.at(0.02);
        let (mut a, mut va, mut b, mut vb) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for n in 0..100 {
            let target = if n < 50 { 1.0 } else { -0.5 };
            spring.step(&mut a, &mut va, target, 0.02);
            step.step(&mut b, &mut vb, target);
        }
        assert_eq!((a, va), (b, vb));
    }

    #[test]
    fn following_a_moving_target_it_stays_behind_it() {
        // A target moving at 1 m/s and then stopping: the value catches up without
        // passing it.
        let spring = Spring::settling(0.25);
        let (mut x, mut v, mut target) = (0.0f32, 0.0f32, 0.0f32);
        for n in 0..300 {
            if n < 100 {
                target += 1.0 / 50.0;
            }
            spring.step(&mut x, &mut v, target, 1.0 / 50.0);
            assert!(x <= target + 1e-6, "frame {n}: {x} past {target}");
        }
        assert!((x - target).abs() < 1e-3);
    }

    #[test]
    fn a_huge_step_lands_on_the_target() {
        let (mut x, mut v) = (5.0f32, 100.0f32);
        Spring::new(20.0).step(&mut x, &mut v, 1.0, 1000.0);
        assert!((x - 1.0).abs() < 1e-6 && v.abs() < 1e-6 && x.is_finite());
    }

    #[test]
    fn a_rotation_turns_to_its_target() {
        let spring = Spring::settling(0.3);
        let target = Quat::from_rotation_y(2.5);
        let mut rotation = Quat::from_rotation_y(-2.0);
        let mut velocity = Vec4::ZERO;
        let mut last = rotation.angle_between(target);
        for _ in 0..50 {
            spring.rotate(&mut rotation, &mut velocity, target, 0.02);
            let gap = rotation.angle_between(target);
            assert!(gap <= last + 1e-4, "{gap} {last}");
            assert!((rotation.length() - 1.0).abs() < 1e-5);
            last = gap;
        }
        assert!(last < 0.01, "{last}");
    }
}
