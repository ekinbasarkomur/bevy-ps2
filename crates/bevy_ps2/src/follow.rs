//! Following by component: an entity that eases after another on a spring, and a 2D
//! camera that keeps one in view.
//!
//! - [`SpringFollow`]: the entity's `Transform` goes to a target's place plus an
//!   offset, on a spring. A pet at the heel, a drone overhead, a marker that floats
//!   over a head, a camera of the game's own;
//! - [`Follow2d`]: the [`Camera2d`] scrolls after an entity once it leaves a box in
//!   the middle of the screen (the *dead zone*), no faster than a speed and no further
//!   than the level's edges;
//! - [`spring_toward`]: the arithmetic of the first, for a value of the game's own.
//!
//! ```ignore
//! // A drone that hangs three metres over the player.
//! commands.spawn((Drone, SpringFollow::new(player).offset(Vec3::Y * 3.0)));
//!
//! // A side-scroller's camera: the hero may move 48 pixels either way before the
//! // picture scrolls, and it never shows what is left of 0 or right of 2000.
//! commands.spawn(
//!     Follow2d::new(hero)
//!         .dead_zone(48.0, 32.0)
//!         .limits(Vec2::new(320.0, 0.0), Vec2::new(1680.0, 0.0)),
//! );
//! ```
//!
//! Both run after the game's `Update` systems and after characters have walked
//! ([`jobs::MOVE`]), so they follow this frame's step. A game with neither component
//! has none of this code.
//!
//! Every function here is `#[inline]`, as in `hits.rs` and for the same reason.
//!
//! `docs/camera.md` ("Following on a spring", "A 2D camera that follows") is the guide.
use crate::jobs::{self, State};
use crate::render::Camera2d;
use crate::spring::Spring;
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryState;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;
use ps2_rt::float::{cos, sin, sqrt};

/// The entity follows `target` on a spring: each frame its `Transform` moves towards
/// the target's place plus `offset`, quickly while it is far and gently as it arrives.
///
/// With the usual `damping` of 1 it never swings past (this is the engine's
/// [`Spring`]); less than 1 and it bobs about the place before it settles, more and it
/// creeps in. Only the place is followed, never the rotation or the scale.
///
/// The entity should have no parent: its `Transform` is taken as its place in the
/// world. When the target is gone it stays where it is.
///
/// ```ignore
/// // A pet that keeps a metre and a half behind its owner, wherever the owner faces.
/// commands.spawn((
///     Pet,
///     SpringFollow::new(owner).offset(Vec3::new(0.0, 0.0, 1.5)).relative(),
/// ));
///
/// // A lantern on a soft, bouncy string.
/// commands.spawn((Lantern, SpringFollow::new(hand).stiffness(12.0).damping(0.4)));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_spring)]
#[require(Transform)]
pub struct SpringFollow {
    /// Whom to follow.
    pub target: Entity,
    /// Where to be, from the target's place, in metres (pixels in 2D): along the
    /// world's axes, or along the target's own when `relative` is on.
    pub offset: Vec3,
    /// `offset` turns with the target: (0, 0, 1.5) is then behind its back.
    pub relative: bool,
    /// How hard the spring pulls, per second: the larger, the sooner it is there.
    /// 8.0 unless set, which with a `damping` of 1 is 99 % of the way in 0.8 s
    /// (6.6 / stiffness seconds).
    pub stiffness: f32,
    /// 1.0 unless set: as fast as it can without swinging past. Below 1 it swings
    /// (0.3 is a wobbly jelly, 0 never comes to rest); above 1 it is slower.
    pub damping: f32,
    /// How fast it is moving, in units a second. The engine keeps it; set it to give
    /// the entity a push.
    pub velocity: Vec3,
}

impl SpringFollow {
    /// Follows `target` with the usual spring and no offset.
    pub const fn new(target: Entity) -> SpringFollow {
        SpringFollow {
            target,
            offset: Vec3::ZERO,
            relative: false,
            stiffness: 8.0,
            damping: 1.0,
            velocity: Vec3::ZERO,
        }
    }

    /// The same, keeping this far from the target's place.
    pub const fn offset(mut self, offset: Vec3) -> SpringFollow {
        self.offset = offset;
        self
    }

    /// The same, with the offset turning with the target.
    pub const fn relative(mut self) -> SpringFollow {
        self.relative = true;
        self
    }

    /// The same with this stiffness, per second.
    pub const fn stiffness(mut self, stiffness: f32) -> SpringFollow {
        self.stiffness = stiffness;
        self
    }

    /// The same with this damping (1 is the usual one).
    pub const fn damping(mut self, damping: f32) -> SpringFollow {
        self.damping = damping;
        self
    }

    /// The same, with the stiffness that brings it 99 % of the way in `seconds` (at a
    /// damping of 1).
    pub const fn settling(mut self, seconds: f32) -> SpringFollow {
        self.stiffness = Spring::settling(seconds).omega;
        self
    }
}

/// One step of a spring with a damping of choice: `value`, moving at `velocity`, goes
/// towards `target` for `seconds`. The exact solution of the spring's equation, so it
/// is the same for any length of frame and never blows up.
///
/// `stiffness` is per second (ω). A `damping` of 1 is the critically damped
/// [`Spring`], which is used as it is; below 1 the value swings about the target with
/// swings that die away, above 1 it comes in slowly.
///
/// ```ignore
/// // A needle that quivers when the value jumps.
/// spring_toward(&mut needle.at, &mut needle.speed, Vec3::X * fuel, 20.0, 0.3, time.delta_secs());
/// ```
pub fn spring_toward(
    value: &mut Vec3,
    velocity: &mut Vec3,
    target: Vec3,
    stiffness: f32,
    damping: f32,
    seconds: f32,
) {
    let seconds = seconds.max(0.0);
    if stiffness <= 0.0 {
        // No spring: it drifts on.
        *value += *velocity * seconds;
        return;
    }
    let damping = damping.max(0.0);
    if (damping - 1.0).abs() < 1e-3 {
        Spring::new(stiffness).step(value, velocity, target, seconds);
        return;
    }
    let (from, speed) = (*value - target, *velocity);
    let decay = damping * stiffness;
    if damping < 1.0 {
        // It swings: a turning wave under a fading envelope.
        let swing = stiffness * sqrt(1.0 - damping * damping);
        let fade = bevy_math::ops::exp(-decay * seconds);
        let (c, s) = (cos(swing * seconds), sin(swing * seconds));
        let other = (speed + from * decay) * (1.0 / swing);
        *value = target + (from * c + other * s) * fade;
        *velocity = (speed * c - (other * decay + from * swing) * s) * fade;
    } else {
        // It creeps: two fading parts, a quick one and a slow one.
        let spread = stiffness * sqrt(damping * damping - 1.0);
        let (slow, quick) = (-decay + spread, -decay - spread);
        let first = (speed - from * quick) * (1.0 / (2.0 * spread));
        let second = from - first;
        let (a, b) = (
            bevy_math::ops::exp(slow * seconds),
            bevy_math::ops::exp(quick * seconds),
        );
        *value = target + first * a + second * b;
        *velocity = first * (slow * a) + second * (quick * b);
    }
}

/// The [`Camera2d`] follows `target`: while the target stays inside a box in the
/// middle of the screen, the *dead zone*, the picture stands still; when it leaves,
/// the picture scrolls after it. So small steps to and fro do not shake the whole
/// screen.
///
/// Put it on any entity (one of its own will do); that entity is not moved, the
/// [`Camera2d`] resource is. One at a time: with several, each moves the camera in
/// turn. Take the component off, or despawn its entity, to move the camera yourself
/// again. When the target is gone the camera stays where it is.
///
/// ```ignore
/// commands.spawn(Follow2d::new(hero).dead_zone(48.0, 32.0).speed(240.0));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_2d)]
pub struct Follow2d {
    /// Whom to keep in view: its place in the 2D world, in pixels.
    pub target: Entity,
    /// Where on the screen the target is kept, from the middle, in pixels: (0, −60)
    /// keeps it below the middle, to show more of what is above.
    pub offset: Vec2,
    /// Half the size of the box the target may move in without the camera moving, in
    /// pixels. Zero unless set: the camera follows every step.
    pub dead_zone: Vec2,
    /// The fastest the camera scrolls, in pixels a second. Without end unless set:
    /// the target never gets out of its box. With a speed, a target that is faster
    /// gets ahead and the camera catches up when it slows down.
    pub speed: f32,
    /// The lowest and highest place of the camera (the middle of the screen), if it
    /// has limits: the edges of the level, less half a screen. A limit on one axis
    /// only is the same number twice on the other.
    pub limits: Option<(Vec2, Vec2)>,
}

impl Follow2d {
    /// Keeps `target` in the middle of the screen, at any speed, anywhere.
    pub const fn new(target: Entity) -> Follow2d {
        Follow2d {
            target,
            offset: Vec2::ZERO,
            dead_zone: Vec2::ZERO,
            speed: f32::INFINITY,
            limits: None,
        }
    }

    /// The same, with the target kept this far from the middle of the screen.
    pub const fn offset(mut self, x: f32, y: f32) -> Follow2d {
        self.offset = Vec2::new(x, y);
        self
    }

    /// The same, with a dead zone reaching this many pixels each way.
    pub const fn dead_zone(mut self, half_width: f32, half_height: f32) -> Follow2d {
        self.dead_zone = Vec2::new(half_width, half_height);
        self
    }

    /// The same, scrolling no faster than this many pixels a second.
    pub const fn speed(mut self, pixels_a_second: f32) -> Follow2d {
        self.speed = pixels_a_second;
        self
    }

    /// The same, with the camera kept between `low` and `high`.
    pub const fn limits(mut self, low: Vec2, high: Vec2) -> Follow2d {
        self.limits = Some((low, high));
        self
    }

    /// Where the camera goes from `camera` in a frame of `seconds`, with the target at
    /// `target`: the arithmetic of the component, for a camera kept somewhere else.
    pub fn step(&self, camera: Vec2, target: Vec2, seconds: f32) -> Vec2 {
        // Where the target is from where it should be, and how much of that is
        // outside the box.
        let off = target - self.offset - camera;
        let zone = self.dead_zone.max(Vec2::ZERO);
        let mut outside = off - off.clamp(-zone, zone);
        if self.speed.is_finite() {
            outside = outside.clamp_length_max(self.speed.max(0.0) * seconds.max(0.0));
        }
        let moved = camera + outside;
        match self.limits {
            Some((low, high)) => moved.clamp(low.min(high), low.max(high)),
            None => moved,
        }
    }
}

fn enlist_spring(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<SpringFollow>(&mut world, spring);
}

fn enlist_2d(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<Follow2d>(&mut world, scroll);
}

/// What the spring job keeps between frames.
struct Springs {
    followers: QueryState<(Entity, &'static SpringFollow, &'static Transform)>,
    /// This frame's results (entity, place, velocity), kept so that nothing is
    /// allocated per frame.
    steps: Vec<(Entity, Vec3, Vec3)>,
}

/// The job: every follower is worked out against the world as it is, then written.
fn spring(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    // A stopped clock: nothing moves.
    if seconds <= 0.0 {
        return;
    }
    let state = state.get_or_insert_with(|| {
        Box::new(Springs {
            followers: world.query(),
            steps: Vec::new(),
        })
    });
    let Some(springs) = state.downcast_mut::<Springs>() else {
        return;
    };
    springs.steps.clear();
    for (entity, follow, at) in springs.followers.iter(world) {
        let Some((target, turn)) = place(world, follow.target) else {
            continue;
        };
        let offset = if follow.relative {
            turn * follow.offset
        } else {
            follow.offset
        };
        let (mut value, mut velocity) = (at.translation, follow.velocity);
        spring_toward(
            &mut value,
            &mut velocity,
            target + offset,
            follow.stiffness,
            follow.damping,
            seconds,
        );
        // At rest: nothing to write, and `Changed<Transform>` stays quiet.
        if value != at.translation || velocity != follow.velocity {
            springs.steps.push((entity, value, velocity));
        }
    }
    for (entity, value, velocity) in springs.steps.drain(..) {
        let Ok(mut entity) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut at) = entity.get_mut::<Transform>() {
            at.translation = value;
        }
        // The engine's own bookkeeping: not a change the game made.
        if let Some(mut follow) = entity.get_mut::<SpringFollow>() {
            follow.bypass_change_detection().velocity = velocity;
        }
    }
}

/// The job of [`Follow2d`]: the camera is moved once for each.
fn scroll(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    let state = state.get_or_insert_with(|| Box::new(world.query::<&'static Follow2d>()));
    let Some(follows) = state.downcast_mut::<QueryState<&'static Follow2d>>() else {
        return;
    };
    let Some(mut camera) = world
        .get_resource::<Camera2d>()
        .map(|camera| camera.position)
    else {
        return;
    };
    let before = camera;
    for follow in follows.iter(world) {
        if let Some((target, _)) = place(world, follow.target) {
            camera = follow.step(camera, target.truncate(), seconds);
        }
    }
    if camera != before
        && let Some(mut resource) = world.get_resource_mut::<Camera2d>()
    {
        resource.position = camera;
    }
}

/// Where an entity is in the world and how it is turned, as the engine's jobs take it
/// before transforms are passed down: its `Transform` if it has no parent, else the
/// place worked out for the last frame.
pub(crate) fn place(world: &World, entity: Entity) -> Option<(Vec3, Quat)> {
    let entity = world.get_entity(entity).ok()?;
    if entity.contains::<ChildOf>() {
        let (_, turn, at) = entity
            .get::<GlobalTransform>()?
            .to_scale_rotation_translation();
        Some((at, turn))
    } else {
        let own = entity.get::<Transform>()?;
        Some((own.translation, own.rotation))
    }
}

/// Where `entity` stands in the world by its own `Transform` and those above it: for
/// the moment a scene has just been spawned, before transforms are passed down.
fn standing(world: &World, mut entity: Entity) -> Option<Vec3> {
    let mut at = world.get::<Transform>(entity)?.translation;
    while let Some(above) = world.get::<ChildOf>(entity) {
        entity = above.parent();
        let Some(parent) = world.get::<Transform>(entity) else {
            break;
        };
        at = parent.transform_point(at);
    }
    Some(at)
}

/// `app.property_in_scene::<SpringFollow>("Follow")`: the property names an object of
/// the same scene, and the object it is on trails that one on a spring, keeping the
/// offset the two have in Blender (along the world's axes). Beside it: `Stiffness`
/// (8 unless set) and `Damping` (1 unless set).
impl crate::FromScene for SpringFollow {
    fn from_scene(
        value: &crate::Value,
        all: &crate::Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        let Some(target) = scene.named(value) else {
            return;
        };
        let usual = SpringFollow::new(target);
        let follow = usual
            .stiffness(all.number("Stiffness").unwrap_or(usual.stiffness))
            .damping(all.number("Damping").unwrap_or(usual.damping));
        entity.queue(move |mut entity: EntityWorldMut| {
            let me = entity.id();
            let offset =
                entity.world_scope(|world| Some(standing(world, me)? - standing(world, target)?));
            entity.insert(follow.offset(offset.unwrap_or(Vec3::ZERO)));
        });
    }
}

/// `app.property_in_scene::<Follow2d>("Follow2d")`: the property names an object of
/// the same scene, and the 2D camera it is on keeps that one in the middle of the
/// screen. Beside it: `FollowSpeed`, pixels a second (any speed unless set).
impl crate::FromScene for Follow2d {
    fn from_scene(
        value: &crate::Value,
        all: &crate::Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(target) = scene.named(value) {
            let usual = Follow2d::new(target);
            entity.insert(usual.speed(all.number("FollowSpeed").unwrap_or(usual.speed)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_app::{App, PostUpdate};

    /// The seconds of a test frame.
    const FRAME: f32 = 0.02;

    /// The plugin's part, with a clock that moves 20 ms a frame.
    fn app() -> App {
        crate::time::install();
        let mut app = App::new();
        app.add_plugins(bevy_time::TimePlugin)
            .insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(20),
            ))
            .init_resource::<jobs::Jobs>()
            .insert_resource(Camera2d::default())
            .add_systems(PostUpdate, jobs::run);
        // The first update has no time in it: the clock starts here.
        app.update();
        app
    }

    fn frames(app: &mut App, count: u32) {
        for _ in 0..count {
            app.update();
        }
    }

    fn at(app: &App, entity: Entity) -> Vec3 {
        app.world().get::<Transform>(entity).unwrap().translation
    }

    fn camera(app: &App) -> Vec2 {
        app.world().resource::<Camera2d>().position
    }

    #[test]
    fn a_damping_of_one_is_the_engines_spring() {
        let (mut a, mut va) = (Vec3::ZERO, Vec3::X);
        let (mut b, mut vb) = (a, va);
        let target = Vec3::new(3.0, -2.0, 1.0);
        for _ in 0..40 {
            spring_toward(&mut a, &mut va, target, 8.0, 1.0, FRAME);
            Spring::new(8.0).step(&mut b, &mut vb, target, FRAME);
        }
        assert_eq!((a, va), (b, vb));
    }

    #[test]
    fn a_step_is_the_same_in_one_piece_or_in_many() {
        for damping in [0.0, 0.3, 0.999, 1.5, 4.0] {
            let target = Vec3::new(2.0, 1.0, -3.0);
            let (mut once, mut once_speed) = (Vec3::ZERO, Vec3::new(0.0, 5.0, 0.0));
            let (mut many, mut many_speed) = (once, once_speed);
            spring_toward(&mut once, &mut once_speed, target, 6.0, damping, 0.5);
            for _ in 0..25 {
                spring_toward(&mut many, &mut many_speed, target, 6.0, damping, 0.02);
            }
            assert!((once - many).length() < 1e-3, "{damping}: {once} {many}");
            assert!((once_speed - many_speed).length() < 1e-2, "{damping}");
        }
    }

    #[test]
    fn less_damping_swings_past_and_more_does_not() {
        // The furthest past the target each gets, starting a metre short and at rest.
        let overshoot = |damping: f32| {
            let (mut value, mut speed, mut most) = (Vec3::ZERO, Vec3::ZERO, 0.0f32);
            for _ in 0..500 {
                spring_toward(&mut value, &mut speed, Vec3::X, 8.0, damping, FRAME);
                most = most.max(value.x - 1.0);
            }
            (most, (value.x - 1.0).abs())
        };
        let (bouncy, left) = overshoot(0.3);
        assert!(bouncy > 0.3 && left < 1e-3, "{bouncy} {left}");
        for damping in [1.0, 2.0] {
            let (most, left) = overshoot(damping);
            assert!(most <= 1e-6 && left < 1e-3, "{damping}: {most} {left}");
        }
        // Without damping it never comes to rest, and without stiffness it drifts.
        assert!(overshoot(0.0).0 > 0.99);
        let (mut value, mut speed) = (Vec3::ZERO, Vec3::Y);
        spring_toward(&mut value, &mut speed, Vec3::X, 0.0, 1.0, 2.0);
        assert_eq!((value, speed), (Vec3::Y * 2.0, Vec3::Y));
    }

    #[test]
    fn a_follower_settles_at_the_offset() {
        let mut app = app();
        let world = app.world_mut();
        let target = world.spawn(Transform::from_xyz(4.0, 0.0, 0.0)).id();
        let drone = world
            .spawn(SpringFollow::new(target).offset(Vec3::Y * 3.0))
            .id();
        frames(&mut app, 1);
        let first = at(&app, drone);
        assert!(first.length() > 0.0 && first.length() < 1.0, "{first}");
        // 99 % of the way in 6.6 / 8 seconds: 42 frames.
        frames(&mut app, 41);
        let gap = (at(&app, drone) - Vec3::new(4.0, 3.0, 0.0)).length();
        assert!(gap < 0.05 && gap > 0.04, "{gap}");
        frames(&mut app, 200);
        assert!((at(&app, drone) - Vec3::new(4.0, 3.0, 0.0)).length() < 1e-4);
        // It lags behind a target that moves, and never gets ahead of it.
        for frame in 0..50 {
            app.world_mut()
                .get_mut::<Transform>(target)
                .unwrap()
                .translation
                .x += 0.1;
            app.update();
            let behind =
                app.world().get::<Transform>(target).unwrap().translation.x - at(&app, drone).x;
            assert!(behind > 0.0, "frame {frame}: {behind}");
        }
        // The target gone: it stays.
        app.world_mut().despawn(target);
        let stays = at(&app, drone);
        frames(&mut app, 5);
        assert_eq!(at(&app, drone), stays);
    }

    #[test]
    fn a_relative_offset_turns_with_the_target() {
        let mut app = app();
        let world = app.world_mut();
        // Facing +x: its back is towards −x.
        let turn = Quat::from_rotation_y(-core::f32::consts::FRAC_PI_2);
        let owner = world
            .spawn(Transform::from_xyz(0.0, 0.0, 5.0).with_rotation(turn))
            .id();
        let pet = world
            .spawn(SpringFollow::new(owner).offset(Vec3::Z * 2.0).relative())
            .id();
        let fixed = world
            .spawn(SpringFollow::new(owner).offset(Vec3::Z * 2.0).settling(0.5))
            .id();
        frames(&mut app, 300);
        assert!((at(&app, pet) - Vec3::new(-2.0, 0.0, 5.0)).length() < 1e-3);
        assert!((at(&app, fixed) - Vec3::new(0.0, 0.0, 7.0)).length() < 1e-3);
    }

    #[test]
    fn a_stopped_clock_moves_nothing() {
        let mut app = app();
        let world = app.world_mut();
        let target = world.spawn(Transform::from_xyz(4.0, 0.0, 0.0)).id();
        let drone = world.spawn(SpringFollow::new(target)).id();
        world.spawn(Follow2d::new(target).speed(100.0));
        app.insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
            Duration::ZERO,
        ));
        frames(&mut app, 3);
        assert_eq!(at(&app, drone), Vec3::ZERO);
        assert_eq!(camera(&app), Vec2::ZERO);
    }

    #[test]
    fn the_camera_waits_until_the_target_leaves_its_box() {
        let follow = Follow2d::new(Entity::PLACEHOLDER).dead_zone(40.0, 20.0);
        // Inside the box: the camera stays.
        let camera = Vec2::new(100.0, 50.0);
        for target in [
            Vec2::new(100.0, 50.0),
            Vec2::new(140.0, 30.0),
            Vec2::new(60.0, 70.0),
        ] {
            assert_eq!(follow.step(camera, target, FRAME), camera);
        }
        // Past it: the target is kept at the edge, on each axis by itself.
        assert_eq!(
            follow.step(camera, Vec2::new(150.0, 60.0), FRAME),
            Vec2::new(110.0, 50.0)
        );
        assert_eq!(
            follow.step(camera, Vec2::new(30.0, 10.0), FRAME),
            Vec2::new(70.0, 30.0)
        );
        // With a speed, no further than it allows in the frame.
        let slow = follow.speed(500.0);
        assert_eq!(
            slow.step(camera, Vec2::new(240.0, 50.0), FRAME),
            Vec2::new(110.0, 50.0)
        );
        assert_eq!(
            slow.step(camera, Vec2::new(145.0, 50.0), FRAME),
            Vec2::new(105.0, 50.0)
        );
        // Limits hold whatever the target does.
        let walled = follow.limits(Vec2::new(0.0, 50.0), Vec2::new(120.0, 50.0));
        assert_eq!(
            walled.step(camera, Vec2::new(400.0, 300.0), FRAME),
            Vec2::new(120.0, 50.0)
        );
        // An offset moves the box on the screen.
        let low = Follow2d::new(Entity::PLACEHOLDER).offset(0.0, -60.0);
        assert_eq!(
            low.step(Vec2::ZERO, Vec2::new(10.0, 0.0), FRAME),
            Vec2::new(10.0, 60.0)
        );
    }

    #[test]
    fn the_job_scrolls_the_2d_camera() {
        let mut app = app();
        let world = app.world_mut();
        let hero = world.spawn(Transform::IDENTITY).id();
        let rig = world
            .spawn(Follow2d::new(hero).dead_zone(30.0, 30.0).speed(100.0))
            .id();
        let walk = |app: &mut App, to: f32, count: u32| {
            app.world_mut()
                .get_mut::<Transform>(hero)
                .unwrap()
                .translation
                .x = to;
            frames(app, count);
        };
        walk(&mut app, 25.0, 3);
        assert_eq!(camera(&app), Vec2::ZERO);
        // 20 pixels out of the box, at 2 pixels a frame.
        walk(&mut app, 50.0, 4);
        assert!((camera(&app).x - 8.0).abs() < 1e-3, "{}", camera(&app));
        walk(&mut app, 50.0, 20);
        assert!((camera(&app).x - 20.0).abs() < 1e-3);
        // Back inside: still.
        walk(&mut app, 0.0, 5);
        assert!((camera(&app).x - 20.0).abs() < 1e-3);
        // Without the component the camera is the game's again.
        app.world_mut().despawn(rig);
        walk(&mut app, 500.0, 5);
        assert!((camera(&app).x - 20.0).abs() < 1e-3);
    }

    #[test]
    fn following_an_object_by_its_name() {
        use crate::properties::place_for_test;
        use crate::{Properties, Value};
        use alloc::string::String;
        let mut world = World::new();
        // The lantern is a child of the yard, which is itself moved.
        let yard = world.spawn(Transform::from_xyz(10.0, 0.0, 0.0)).id();
        let hand = world
            .spawn((Transform::from_xyz(1.0, 1.0, 0.0), ChildOf(yard)))
            .id();
        let lantern = world
            .spawn((Transform::from_xyz(1.0, 0.5, 2.0), ChildOf(yard)))
            .id();
        let all = Properties(alloc::vec![
            (String::from("Follow"), Value::Text(String::from("Hand"))),
            (String::from("Stiffness"), Value::Number(12.0)),
            (String::from("Damping"), Value::Number(0.4)),
            (String::from("FollowSpeed"), Value::Number(90.0)),
        ]);
        place_for_test::<SpringFollow>(&mut world, lantern, "Follow", &all, &[("Hand", hand)]);
        let follow = world.get::<SpringFollow>(lantern).unwrap();
        assert_eq!(follow.target, hand);
        assert_eq!(follow.offset, Vec3::new(0.0, -0.5, 2.0));
        assert_eq!((follow.stiffness, follow.damping), (12.0, 0.4));
        let camera = world.spawn_empty().id();
        place_for_test::<Follow2d>(&mut world, camera, "Follow", &all, &[("Hand", hand)]);
        assert_eq!(
            world.get::<Follow2d>(camera),
            Some(&Follow2d::new(hand).speed(90.0))
        );
        // A name nobody has: nothing.
        let other = world.spawn_empty().id();
        place_for_test::<SpringFollow>(&mut world, other, "Follow", &all, &[]);
        assert!(world.get::<SpringFollow>(other).is_none());
    }
}
