//! How a car moves.
//!
//! Cars drive on flat ground, so the physics is two-dimensional: a position, a heading and a
//! velocity. What makes it feel like a car is treating the velocity in two parts: along the
//! car (engine, brakes, drag) and sideways (tyre grip pulls it to zero, quickly on the road
//! and slowly on grass, so the car slides when it turns too fast).
use crate::track::{self, Track};
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
// The PS2 has no hardware for the double-precision maths behind the usual sin and cos.
use ps2_rt::float::{atan2, cos, sin};

/// Top speed in metres per second (about 150 km/h).
pub const TOP_SPEED: f32 = 42.0;
const ENGINE: f32 = 16.0; // acceleration at standstill, m/s²
const BRAKES: f32 = 26.0;
const REVERSE_SPEED: f32 = 9.0;
const DRAG: f32 = 0.25; // fraction of speed lost per second by rolling and air
const GRASS_DRAG: f32 = 1.6;
const GRIP: f32 = 7.0; // how fast sideways sliding stops on the road, per second
const GRASS_GRIP: f32 = 2.5;
const STEERING: f32 = 2.3; // fastest turning, radians per second
/// Cars are treated as circles of this radius when they bump into each other.
pub const RADIUS: f32 = 1.5;

/// What the driver (a person or the computer) is doing with the controls.
#[derive(Clone, Copy, Default)]
pub struct Controls {
    /// 0..1
    pub throttle: f32,
    /// 0..1; also reverses once the car has stopped.
    pub brake: f32,
    /// −1 (full left) ..1 (full right)
    pub steer: f32,
}

#[derive(Component)]
pub struct Car {
    pub position: Vec2,
    /// Direction the car points, in radians: 0 is along +x, growing towards +z.
    pub heading: f32,
    pub velocity: Vec2,
    pub controls: Controls,
    /// The piece of track the car is on.
    pub piece: usize,
    pub lap: u32,
    /// Seconds since the race started when the car finished; `None` while racing.
    pub finished: Option<f32>,
    pub on_grass: bool,
    /// Leaning of the body from cornering (roll) and from speeding up or braking (pitch),
    /// for looks only.
    pub roll: f32,
    pub pitch: f32,
}

impl Car {
    pub fn new(position: Vec2, heading: f32, piece: usize) -> Car {
        Car {
            position,
            heading,
            velocity: Vec2::ZERO,
            controls: Controls::default(),
            piece,
            lap: 0,
            finished: None,
            on_grass: false,
            roll: 0.0,
            pitch: 0.0,
        }
    }

    pub fn forward(&self) -> Vec2 {
        Vec2::new(cos(self.heading), sin(self.heading))
    }

    /// Speed along the car's nose, in metres per second (negative when reversing).
    pub fn speed(&self) -> f32 {
        self.velocity.dot(self.forward())
    }

    /// How far round the race the car is: laps, then pieces. Used to rank the cars.
    pub fn progress(&self, track: &Track) -> f32 {
        (self.lap as usize * track.len() + self.piece) as f32
            + (self.position - track.piece(self.piece).centre).dot(track.piece(self.piece).along)
                / 8.0
    }

    /// Moves the car forward in time by `dt` seconds.
    pub fn step(&mut self, track: &Track, dt: f32) {
        let forward = self.forward();
        let right = Vec2::new(-forward.y, forward.x);
        let (mut along, mut sideways) = (self.velocity.dot(forward), self.velocity.dot(right));
        let before = along;

        // Engine: strongest from a standstill, fading to nothing at top speed.
        along += self.controls.throttle * ENGINE * (1.0 - along / TOP_SPEED).max(0.0) * dt;
        // Brakes slow the car; held at a standstill they reverse it.
        if self.controls.brake > 0.0 {
            if along > 0.5 {
                along = (along - self.controls.brake * BRAKES * dt).max(0.0);
            } else {
                along = (along - self.controls.brake * ENGINE * 0.6 * dt).max(-REVERSE_SPEED);
            }
        }
        let (drag, grip) = if self.on_grass {
            (GRASS_DRAG, GRASS_GRIP)
        } else {
            (DRAG, GRIP)
        };
        along -= along * drag * dt;
        sideways -= sideways * (grip * dt).min(1.0);

        // Steering turns the car in proportion to how fast it rolls (a parked car cannot
        // turn), a little less at high speed.
        let rolling = (along / 9.0).clamp(-1.0, 1.0);
        let turn =
            self.controls.steer * STEERING * rolling * (1.0 - 0.45 * (along.abs() / TOP_SPEED));
        self.heading += turn * dt;

        // The velocity keeps its direction in the world while the car turns under it: that
        // difference is the slide the tyres then fight.
        self.velocity = forward * along + right * sideways;
        self.position += self.velocity * dt;

        // Body lean, eased towards what the forces suggest.
        let ease = (8.0 * dt).min(1.0);
        self.roll += ((-turn * along * 0.012).clamp(-0.22, 0.22) - self.roll) * ease;
        self.pitch += ((((along - before) / dt) * -0.006).clamp(-0.12, 0.12) - self.pitch) * ease;

        // Where on the circuit are we now?
        let piece = track.nearest(self.position, self.piece);
        let count = track.len();
        if self.piece > count * 3 / 4 && piece < count / 4 {
            self.lap += 1; // crossed the line going forwards
        } else if self.piece < count / 4 && piece > count * 3 / 4 {
            self.lap = self.lap.saturating_sub(1); // ... or backwards
        }
        self.piece = piece;
        let offset = track.offset(self.position, piece);
        self.on_grass = offset.abs() > track::WIDTH / 2.0;
        // The invisible wall: push the car back and take away the speed going into it.
        if offset.abs() > track::LIMIT {
            let left = track.piece(piece).left;
            self.position -= left * (offset - offset.signum() * track::LIMIT);
            let outward = self.velocity.dot(left) * offset.signum();
            if outward > 0.0 {
                self.velocity -= left * outward * offset.signum() * 1.3;
            }
        }
    }
}

/// Two cars overlapping: push them apart and bounce them off each other.
/// Returns how hard they hit (for the sound), 0 if they did not touch.
pub fn collide(a: &mut Car, b: &mut Car) -> f32 {
    let between = b.position - a.position;
    let distance = between.length();
    if distance >= RADIUS * 2.0 || distance < 0.001 {
        return 0.0;
    }
    let normal = between / distance;
    let overlap = RADIUS * 2.0 - distance;
    a.position -= normal * overlap / 2.0;
    b.position += normal * overlap / 2.0;
    // Only if they are moving towards each other: swap part of that motion.
    let closing = (a.velocity - b.velocity).dot(normal);
    if closing <= 0.0 {
        return 0.0;
    }
    let push = normal * closing * 0.7;
    a.velocity -= push;
    b.velocity += push;
    closing
}

/// A computer driver's character.
#[derive(Component)]
pub struct Driver {
    /// Fraction of the best possible speed this driver dares.
    pub skill: f32,
    /// Where across the road it likes to be, in metres left (+) of the centre.
    pub lane: f32,
}

impl Driver {
    /// Decides the controls for this moment: aim at a point further down the road, and slow
    /// down for bends before reaching them.
    pub fn drive(&self, car: &Car, track: &Track) -> Controls {
        let speed = car.speed();
        // Look further ahead the faster we go.
        let ahead = 2 + (speed / 7.0) as usize;
        let target_piece = track.piece(car.piece + ahead);
        let target = target_piece.centre + target_piece.left * self.lane;
        let towards = target - car.position;
        let wanted = atan2(towards.y, towards.x);
        // The smallest turn from where we point to where we want to point, in −π..π.
        let mut turn = wanted - car.heading;
        turn = atan2(sin(turn), cos(turn));
        let steer = (turn * 2.2).clamp(-1.0, 1.0);

        // The sharper the bend coming up, the slower we take it.
        let bend = track.bend_ahead(car.piece, 3 + (speed / 5.0) as usize);
        let safe = TOP_SPEED * self.skill * (1.0 - (bend * 2.4).min(0.62));
        let (throttle, brake) = if speed < safe {
            (1.0, 0.0)
        } else if speed > safe + 3.0 {
            (0.0, 0.8)
        } else {
            (0.2, 0.0)
        };
        Controls {
            throttle,
            brake,
            steer,
        }
    }
}
