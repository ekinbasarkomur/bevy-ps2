//! The physics trial on `bullet-physics` 0.3.0, a Rust port of Bullet, unpatched.
//!
//! The game is `crates/physics-trial`, the same for every engine; this example is the
//! engine behind it. See `docs/physics-trial.md` for the controls, the figures it prints
//! and the other two examples to compare it with.
//!
//! Settings are the crate's defaults (`SolverInfo::default()`: 10 iterations, split
//! impulse, warm starting 0.85, error reduction 0.2), one step of the frame's length per
//! call, no sub-steps. Friction 0.5 and restitution 0 as in the other two; gravity
//! −9.81 m/s². The level is never ray-cast: this engine's ray against a mesh walks every
//! triangle.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bullet_physics::dynamics::{BodyHandle, PhysicsWorld, RigidBody};
use bullet_physics::math::Vector3;
use bullet_physics::shapes::CollisionShape;
use physics_trial::{Backend, BodySpec, Ground, Shape};

ps2_rt::entry!(main);

fn main() {
    physics_trial::run::<Bullet>();
}

struct Bullet {
    world: PhysicsWorld,
    bodies: Vec<BodyHandle>,
}

impl Backend for Bullet {
    const NAME: &'static str = "bullet";

    fn build(ground: &Ground, bodies: &[BodySpec]) -> Self {
        let mut world = PhysicsWorld::new();
        world.set_gravity(Vector3::new(0.0, -9.81, 0.0));
        let vertices = ground
            .vertices
            .iter()
            .map(|v| Vector3::new(v[0], v[1], v[2]))
            .collect();
        world.add_body(RigidBody::new_static(
            CollisionShape::triangle_mesh(vertices, ground.triangles.clone()),
            Vector3::ZERO,
        ));
        let bodies = bodies
            .iter()
            .map(|body| {
                let shape = match body.shape {
                    Shape::Box { half } => CollisionShape::box_shape(Vector3::splat(half)),
                    Shape::Ball { radius } => CollisionShape::sphere(radius),
                };
                let at = Vector3::new(body.at[0], body.at[1], body.at[2]);
                world.add_body(
                    RigidBody::new_dynamic(shape, at, body.mass)
                        .friction(0.5)
                        .restitution(0.0),
                )
            })
            .collect();
        Bullet { world, bodies }
    }

    fn step(&mut self, dt: f32) {
        self.world.step_simulation(dt);
    }

    fn position(&self, body: usize) -> [f32; 3] {
        let at = self.world.body(self.bodies[body]).position;
        [at.x, at.y, at.z]
    }

    fn rotation(&self, body: usize) -> [f32; 4] {
        let turn = self.world.body(self.bodies[body]).orientation;
        [turn.x, turn.y, turn.z, turn.w]
    }

    fn add_velocity(&mut self, body: usize, change: [f32; 3]) {
        let body = self.world.body_mut(self.bodies[body]);
        body.linear_velocity += Vector3::new(change[0], change[1], change[2]);
        body.activate();
    }

    fn awake(&self) -> usize {
        self.bodies
            .iter()
            .filter(|&&body| self.world.body(body).is_active())
            .count()
    }
}
