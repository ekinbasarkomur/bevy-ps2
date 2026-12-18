//! The physics trial on Rapier 0.36.1, patched to build for the console.
//!
//! The game is `crates/physics-trial`, the same for every engine; this example is the
//! engine behind it. See `docs/physics-trial.md` for the controls, the figures it prints
//! and the other two examples to compare it with, and
//! `third_party/physics-trial/README.md` for what was patched and why.
//!
//! Settings are the crate's defaults (`IntegrationParameters::default()`), with only the
//! step length set to the frame's; gravity −9.81 m/s². Friction 0.5 and restitution 0 as
//! in the other two (Rapier's own defaults as well).
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use physics_trial::{Backend, BodySpec, Ground, Shape};
use rapier3d::prelude::*;

ps2_rt::entry!(main);

fn main() {
    physics_trial::run::<Rapier>();
}

struct Rapier {
    world: PhysicsWorld,
    bodies: Vec<RigidBodyHandle>,
}

impl Backend for Rapier {
    const NAME: &'static str = "rapier";

    fn build(ground: &Ground, bodies: &[BodySpec]) -> Self {
        let mut world = PhysicsWorld::new();
        let vertices = ground
            .vertices
            .iter()
            .map(|v| Vector::new(v[0], v[1], v[2]))
            .collect();
        let yard = ColliderBuilder::trimesh(vertices, ground.triangles.clone())
            .expect("the yard is a mesh Rapier accepts")
            .friction(0.5)
            .restitution(0.0);
        world.insert_collider(yard, None);
        let bodies = bodies
            .iter()
            .map(|body| {
                let collider = match body.shape {
                    Shape::Box { half } => ColliderBuilder::cuboid(half, half, half),
                    Shape::Ball { radius } => ColliderBuilder::ball(radius),
                };
                let at = Vector::new(body.at[0], body.at[1], body.at[2]);
                let (handle, _) = world.insert(
                    RigidBodyBuilder::dynamic().translation(at),
                    collider.mass(body.mass).friction(0.5).restitution(0.0),
                );
                handle
            })
            .collect();
        Rapier { world, bodies }
    }

    fn step(&mut self, dt: f32) {
        self.world.integration_parameters.dt = dt;
        self.world.step();
    }

    fn position(&self, body: usize) -> [f32; 3] {
        let at = self.world.bodies[self.bodies[body]].translation();
        [at.x, at.y, at.z]
    }

    fn rotation(&self, body: usize) -> [f32; 4] {
        let turn = self.world.bodies[self.bodies[body]].rotation();
        [turn.x, turn.y, turn.z, turn.w]
    }

    fn add_velocity(&mut self, body: usize, change: [f32; 3]) {
        let body = &mut self.world.bodies[self.bodies[body]];
        let velocity = body.linvel() + Vector::new(change[0], change[1], change[2]);
        // `true`: wake the body if it sleeps.
        body.set_linvel(velocity, true);
    }

    fn awake(&self) -> usize {
        self.bodies
            .iter()
            .filter(|&&body| !self.world.bodies[body].is_sleeping())
            .count()
    }
}
