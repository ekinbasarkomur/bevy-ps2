//! Made by make-assets.py (run it again rather than editing this): the ragdoll's
//! points with the doll standing at rest, in its own space (feet at the origin,
//! facing +z).
use bevy_math::Vec3;

pub const PELVIS: usize = 0;
pub const NECK: usize = 1;
pub const HEAD: usize = 2;
pub const SHOULDER_L: usize = 3;
pub const ELBOW_L: usize = 4;
pub const HAND_L: usize = 5;
pub const SHOULDER_R: usize = 6;
pub const ELBOW_R: usize = 7;
pub const HAND_R: usize = 8;
pub const HIP_L: usize = 9;
pub const KNEE_L: usize = 10;
pub const ANKLE_L: usize = 11;
pub const TOE_L: usize = 12;
pub const HIP_R: usize = 13;
pub const KNEE_R: usize = 14;
pub const ANKLE_R: usize = 15;
pub const TOE_R: usize = 16;

pub const POINTS: usize = 17;

pub const REST: [Vec3; POINTS] = [
    Vec3::new(0.0000, 0.9275, 0.0000),  // PELVIS
    Vec3::new(0.0000, 1.5275, 0.0000),  // NECK
    Vec3::new(0.0000, 1.7475, 0.0000),  // HEAD
    Vec3::new(0.2100, 1.4475, 0.0000),  // SHOULDER_L
    Vec3::new(0.2100, 1.1175, 0.0000),  // ELBOW_L
    Vec3::new(0.2100, 0.7630, 0.0625),  // HAND_L
    Vec3::new(-0.2100, 1.4475, 0.0000), // SHOULDER_R
    Vec3::new(-0.2100, 1.1175, 0.0000), // ELBOW_R
    Vec3::new(-0.2100, 0.7630, 0.0625), // HAND_R
    Vec3::new(0.1200, 0.8875, 0.0000),  // HIP_L
    Vec3::new(0.1200, 0.4739, 0.0729),  // KNEE_L
    Vec3::new(0.1200, 0.0800, 0.0035),  // ANKLE_L
    Vec3::new(0.1200, 0.0800, 0.1635),  // TOE_L
    Vec3::new(-0.1200, 0.8875, 0.0000), // HIP_R
    Vec3::new(-0.1200, 0.4739, 0.0729), // KNEE_R
    Vec3::new(-0.1200, 0.0800, 0.0035), // ANKLE_R
    Vec3::new(-0.1200, 0.0800, 0.1635), // TOE_R
];
