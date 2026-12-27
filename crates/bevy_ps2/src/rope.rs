//! Ropes, chains and cables: a line of points held at their distances.
//!
//! Put a [`Rope`] on an entity and the engine keeps a [`RopePoints`] beside it: the
//! places of its points in the world, moved once a frame by Verlet's method. A point
//! keeps no speed of its own, only where it is now and where it was a frame ago.
//!
//! ```text
//! new      = now + (now − before) · keep + gravity · step²
//! segments : each pair of neighbours moved towards or away from each other by half
//!            the error in their distance, all of them, several times a frame
//! pins     : a pinned end is put back where it is held
//! level    : a point that moved into the level stops where it first touched it
//! ```
//!
//! Either end can be held ([`RopePin`]): at the rope's own entity, at a point of the
//! world, or at another entity (a hook on a crane, a bone of a character). With both
//! ends held it is a cable or a bridge; with none it falls. With
//! [`collide`](Rope::collide) at [`RopeCollide::LEVEL`], its points are stopped by the level's
//! [`Collision`], asked with the same questions a character asks
//! ([`Collision::sweep_ball`]).
//!
//! To see it, put an [`Instances`] on the same entity: the engine places one copy of
//! its mesh along each segment. Or read [`RopePoints::points`] and draw what you like.
//!
//! A rope that has come to rest sleeps ([`RopePoints::resting`]): it costs nothing
//! until a pin moves, a parameter changes or the game pushes it.
//!
//! What a game does *with* a rope (swinging on it, climbing it, cutting it) is the
//! game's: change the pins, push points, read where they are.
//!
//! [`Rope`] is a job (see [`crate::jobs`]): a game that never makes one has none of
//! its code. And a game whose ropes never collide has none of the code that asks the
//! level: that is reached only through [`RopeCollide::LEVEL`]. The same for drawing:
//! the job looks for an [`Instances`] without naming it in a query, so a game without
//! one has no code for them. `docs/rope.md` is the guide; `examples/rope` shows every part.
use crate::instances::Instances;
use crate::jobs;
use crate::level_ref::WalkOn;
use crate::levels::Levels;
use crate::near::Near;
use crate::scene::{Collision, Properties, Scenes, Value};
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Affine3A, Quat, Vec3, Vec3A};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_rt::float::{cos, sin, sqrt};

/// The most segments a [`Rope`] can have.
const MAX_SEGMENTS: usize = 31;
/// And so the most points: one more.
const MAX_POINTS: usize = MAX_SEGMENTS + 1;
// (Which points touch the level is kept in the bits of a `u32`.)
const _: () = assert!(MAX_POINTS <= 32);

/// The longest frame a rope is moved by, seconds: a slower frame moves it this far.
const LONGEST_STEP: f32 = 0.05;
/// A rope none of whose points has gone further than [`STILL_DISTANCE`] metres from
/// where it was, for [`SLEEP_AFTER`] seconds, sleeps. (Not "slower than": a rope lying
/// over an edge trembles by less than a millimetre a frame for ever, and the top of a
/// swing is slow for a moment. The time is longer than half a swing of any rope a few
/// metres long.)
const STILL_DISTANCE: f32 = 0.012;
const SLEEP_AFTER: f32 = 1.5;
/// A point that touches the level and would slide along it slower than this (metres a
/// second) stays put: what lets a rope lying over a crate come to rest.
const GRIP_SPEED: f32 = 0.12;
/// A point that comes straight down onto a surface is sent off along it at this speed
/// (metres a second), each point another way: see [`aside`].
const ASIDE_SPEED: f32 = 0.4;
/// A free point in the air this share of a segment above the middle of its neighbours
/// stands on them: see [`RopePoints::tip_over`].
const STANDS: f32 = 0.2;
/// And hardly moves: slower than this, metres a second.
const TIP_BELOW: f32 = 0.1;
/// How far off a surface a stopped point is put, metres.
const SKIN: f32 = 0.001;

/// What holds an end of a [`Rope`].
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum RopePin {
    /// Nothing: the end hangs or falls.
    #[default]
    Free,
    /// The rope's own entity: the end stays at its origin, and moves when the entity
    /// (or a parent of it) moves.
    Here,
    /// A point of the world.
    Point(Vec3),
    /// Another entity: the point `offset` in that entity's own space (`Vec3::ZERO` for
    /// its origin). An entity that is gone holds nothing.
    Entity(Entity, Vec3),
}

/// A rope: a line of points, [`segments`](Self::segments) of equal length between
/// them, that hangs, swings and lies on things. Its points are kept in a
/// [`RopePoints`] that the engine adds beside it.
///
/// ```ignore
/// // Three metres of rope hanging from where the entity is, drawn as twelve boxes.
/// let link = meshes.add(Mesh::cuboid(Vec3::new(0.06, 1.0, 0.06)));
/// commands.spawn((
///     Rope::default(),
///     Instances::new(Mesh3d::new(link, Color(200, 170, 110)), 12),
///     Transform::from_xyz(0.0, 4.0, 0.0),
/// ));
/// ```
///
/// Every field may be changed at any time: a shorter [`length`](Self::length) reels the
/// rope in, [`start`](Self::start) set to [`RopePin::Free`] lets it go. Changing
/// [`segments`](Self::segments) lays the rope out afresh.
///
/// From Blender: the custom property `Rope` on an object (its value is the length in
/// metres) makes a rope that hangs from the object, with `RopeSegments`, `RopeCollide`
/// (on or off) and `RopeRadius` beside it. The game registers it once:
/// `app.property::<Rope>("Rope")`.
/// Whether the level stops a rope's points: [`OFF`](Self::OFF) or
/// [`LEVEL`](Self::LEVEL). (A value of its own and not `true` or `false`, so that the
/// code that asks the level is part of a game only if the game names `LEVEL`, through
/// [`Rope::colliding`] or the `RopeCollide` property or by hand.)
#[derive(Clone, Copy, Default)]
pub struct RopeCollide(Option<&'static Level>);

/// What [`RopeCollide::LEVEL`] holds: the functions that know the level.
struct Level {
    /// The level's triangles round the rope, for a frame's questions.
    gather: Gather,
    /// Moves a ball through the level.
    reach: Reach,
    /// One frame of one rope with the level found for it.
    sway: SwayOn,
}

/// One frame of one rope (the world, its entity, the rope, its pins, where it is laid
/// out from, the seconds): whether it moved.
type SwayOn = fn(&mut World, Entity, &Rope, [Option<Vec3>; 2], Vec3, f32) -> bool;

/// The level round points that go from the first list to the second: see
/// [`Near::around`].
type Gather = for<'a> fn(&'a Collision, &[Vec3A], &[Vec3A], f32) -> Near<'a>;

/// A ball moved through the level from one place towards another, either to where it
/// first touches or sliding on: where it ends, and the last surface it met (a point
/// just off it, and its direction).
type Reach = fn(&Near, Vec3A, Vec3A, f32, bool) -> (Vec3A, Option<(Vec3A, Vec3A)>);

impl RopeCollide {
    /// Nothing stops the points.
    pub const OFF: RopeCollide = RopeCollide(None);
    /// The level stops them. It is found as for a character
    /// ([`collision_for`](crate::collision_for)); with several levels loaded, say
    /// which with a [`WalkOn`] on the rope's entity.
    pub const LEVEL: RopeCollide = RopeCollide(Some(&Level {
        gather: |collision, from, to, radius| Near::around(collision, from, to, radius),
        reach,
        sway: sway_on_level,
    }));

    /// Whether anything stops the points.
    pub const fn is_on(self) -> bool {
        self.0.is_some()
    }
}

impl PartialEq for RopeCollide {
    fn eq(&self, other: &Self) -> bool {
        self.is_on() == other.is_on()
    }
}

impl core::fmt::Debug for RopeCollide {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(if self.is_on() { "LEVEL" } else { "OFF" })
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct Rope {
    /// Its whole length, metres: 3. Each segment is `length / segments` long.
    pub length: f32,
    /// How many segments: 12 (from 1 to [`Rope::MAX_SEGMENTS`]). More bend more
    /// smoothly and cost more.
    pub segments: u8,
    /// How many times a frame the segments are pulled to their length: 8. More hold
    /// the length better and cost more; with few, a long rope stretches like rubber.
    pub iterations: u8,
    /// Of the error in a segment's length, the share put right each time: 1. Less
    /// makes it elastic.
    pub stiffness: f32,
    /// Pull on every point, metres a second squared: 9.8 down.
    pub gravity: Vec3,
    /// Of a point's speed, the share lost each second (to the air): 1. With 0 a rope
    /// that swings goes on swinging.
    pub damping: f32,
    /// What holds the first point: the rope's own entity.
    pub start: RopePin,
    /// What holds the last point: nothing.
    pub end: RopePin,
    /// The direction the rope is first laid out in, from its held end (or from its
    /// entity, when neither end is held): down. A rope held at both ends is laid
    /// straight from one to the other.
    pub lay: Vec3,
    /// Whether the level stops its points: [`RopeCollide::OFF`].
    pub collide: RopeCollide,
    /// How thick it is against the level, metres from its middle: 0.04.
    pub radius: f32,
    /// Of a point's speed along a surface it touches, the share lost each frame: 0.5.
    pub friction: f32,
}

impl Default for Rope {
    fn default() -> Self {
        Rope::hanging(3.0)
    }
}

impl Rope {
    /// The most segments a rope can have: 31 (and so 32 points).
    pub const MAX_SEGMENTS: usize = MAX_SEGMENTS;

    /// A rope `length` metres long that hangs from its own entity.
    pub const fn hanging(length: f32) -> Rope {
        Rope {
            length,
            segments: 12,
            iterations: 8,
            stiffness: 1.0,
            gravity: Vec3::new(0.0, -9.8, 0.0),
            damping: 1.0,
            start: RopePin::Here,
            end: RopePin::Free,
            lay: Vec3::NEG_Y,
            collide: RopeCollide::OFF,
            radius: 0.04,
            friction: 0.5,
        }
    }

    /// A rope `length` metres long held at both ends: a cable, a washing line, the
    /// ropes of a bridge. Longer than the gap, it sags.
    pub const fn between(start: RopePin, end: RopePin, length: f32) -> Rope {
        let mut rope = Rope::hanging(length);
        rope.start = start;
        rope.end = end;
        rope
    }

    /// A rope `length` metres long that nothing holds, laid out along `lay` from its
    /// entity: it falls.
    pub const fn loose(length: f32, lay: Vec3) -> Rope {
        let mut rope = Rope::hanging(length);
        rope.start = RopePin::Free;
        rope.lay = lay;
        rope
    }

    /// The same with `segments` segments.
    pub const fn with_segments(mut self, segments: u8) -> Rope {
        self.segments = segments;
        self
    }

    /// The same, stopped by the level.
    pub const fn colliding(mut self) -> Rope {
        self.collide = RopeCollide::LEVEL;
        self
    }

    /// How many segments it really has: [`segments`](Self::segments) kept between 1
    /// and [`Rope::MAX_SEGMENTS`].
    pub fn segment_count(&self) -> usize {
        (self.segments as usize).clamp(1, MAX_SEGMENTS)
    }

    /// The length each segment is held at.
    pub fn segment_length(&self) -> f32 {
        self.length.max(0.0) / self.segment_count() as f32
    }
}

impl crate::FromProperty for Rope {
    /// `Rope` = the length in metres (an on/off switch arrives as 1; text makes the
    /// usual 3 metres). Beside it: `RopeSegments`, `RopeCollide`, `RopeRadius`.
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let mut rope = Rope::default();
        if let Some(length) = value.number().filter(|&length| length > 0.0) {
            rope.length = length;
        }
        if let Some(segments) = all.number("RopeSegments") {
            rope.segments = segments.clamp(1.0, MAX_SEGMENTS as f32) as u8;
        }
        if let Some(radius) = all.number("RopeRadius") {
            rope.radius = radius.max(0.0);
        }
        if all.get("RopeCollide").is_some_and(Value::is_on) {
            rope.collide = RopeCollide::LEVEL;
        }
        Some(rope)
    }
}

/// Where the points of a [`Rope`] are, in the world. The engine adds it beside the
/// rope and moves it once a frame; the game reads it (to draw, to hang something on
/// the end, to find the point a hand is nearest to) and may push it.
///
/// ```ignore
/// fn lantern(ropes: Query<&RopePoints, With<LanternRope>>, mut lanterns: Query<&mut Transform, With<Lantern>>) {
///     if let (Ok(points), Ok(mut at)) = (ropes.single(), lanterns.single_mut()) {
///         at.translation = points.end();
///     }
/// }
/// ```
///
/// Until the rope's first frame it has no points ([`is_empty`](Self::is_empty)).
#[derive(Component, Clone, Debug)]
pub struct RopePoints {
    now: [Vec3A; MAX_POINTS],
    before: [Vec3A; MAX_POINTS],
    /// How many points are laid out; 0 before the first frame and after `reset`.
    count: u8,
    /// One bit for each point that touched the level in the last step.
    touching: u32,
    /// The length of the last step, seconds (0 before the first).
    last_step: f32,
    /// Where each end was held in the last step.
    held: [Option<Vec3A>; 2],
    /// The parameters the last step used: a change wakes the rope.
    seen: Option<Rope>,
    /// The fastest point of the last step, metres a second.
    speed: f32,
    /// Where the points were when it was last seen to move, and the seconds since.
    anchor: [Vec3A; MAX_POINTS],
    still: f32,
    asleep: bool,
    /// The longest segment of the last step: how much too long, as a share of its length.
    stretch: f32,
    /// Set by a step that moved a point, until whoever draws it has looked.
    moved: bool,
}

impl Default for RopePoints {
    fn default() -> Self {
        RopePoints::NONE
    }
}

impl RopePoints {
    /// No points yet: the first step lays them out.
    pub const NONE: RopePoints = RopePoints {
        now: [Vec3A::ZERO; MAX_POINTS],
        before: [Vec3A::ZERO; MAX_POINTS],
        count: 0,
        touching: 0,
        last_step: 0.0,
        held: [None; 2],
        seen: None,
        speed: 0.0,
        anchor: [Vec3A::ZERO; MAX_POINTS],
        still: 0.0,
        asleep: false,
        stretch: 0.0,
        moved: false,
    };

    /// Every point, from the rope's start to its end: one more than it has segments.
    pub fn points(&self) -> &[Vec3A] {
        &self.now[..self.count as usize]
    }

    /// How many points there are: 0 before the rope's first frame.
    pub fn len(&self) -> usize {
        self.count as usize
    }

    /// True before the rope's first frame (and after [`reset`](Self::reset)).
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Point number `index` (the last one, for a number past the end; the origin, for
    /// a rope without points).
    pub fn point(&self, index: usize) -> Vec3 {
        match self.points() {
            [] => Vec3::ZERO,
            points => points[index.min(points.len() - 1)].into(),
        }
    }

    /// The first point.
    pub fn start(&self) -> Vec3 {
        self.point(0)
    }

    /// The last point.
    pub fn end(&self) -> Vec3 {
        self.point(MAX_POINTS)
    }

    /// Where a mesh goes to lie along segment number `index`, in the world: its middle
    /// at the segment's middle, its own y axis along the segment, and stretched along
    /// y to the segment's length (so a mesh one unit tall reaches from point to point).
    pub fn segment(&self, index: usize) -> Transform {
        match self.points().get(index..index + 2) {
            Some(&[a, b]) => along(a, b - a),
            _ => Transform::IDENTITY,
        }
    }

    /// How long the rope is now, from point to point.
    pub fn length(&self) -> f32 {
        let mut sum = 0.0;
        for pair in self.points().windows(2) {
            sum += sqrt(pair[0].distance_squared(pair[1]));
        }
        sum
    }

    /// How much too long the longest segment was after the last step, as a share of
    /// the length it should have (0.02 is two per cent too long; 0 when none is). A
    /// rope pulled tight between two pins further apart than it is long shows it here.
    /// (A segment may be shorter than its length: that is slack, as in a heap.)
    pub fn stretch(&self) -> f32 {
        self.stretch
    }

    /// How fast the fastest point moved in the last step, metres a second.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// True while the rope sleeps: it came to rest, and is not moved (and asks the
    /// level nothing) until a pin moves, a parameter of its [`Rope`] changes, or
    /// [`wake`](Self::wake), [`push`](Self::push) or [`set_point`](Self::set_point)
    /// is called.
    pub fn resting(&self) -> bool {
        self.asleep
    }

    /// Whether point number `index` touched the level in the last step.
    pub fn touching(&self, index: usize) -> bool {
        index < self.count as usize && self.touching & (1 << index) != 0
    }

    /// How many points touched the level in the last step.
    pub fn touches(&self) -> u32 {
        self.touching.count_ones()
    }

    /// The point nearest to `to`: its number and how far it is, metres. `None` for a
    /// rope without points. (For a hand that takes hold of the rope.)
    pub fn nearest(&self, to: Vec3) -> Option<(usize, f32)> {
        let to = Vec3A::from(to);
        let mut best: Option<(usize, f32)> = None;
        for (index, point) in self.points().iter().enumerate() {
            let distance = point.distance_squared(to);
            if best.is_none_or(|(_, known)| distance < known) {
                best = Some((index, distance));
            }
        }
        best.map(|(index, squared)| (index, sqrt(squared)))
    }

    /// Wakes a rope that rests (the level under it changed, say).
    pub fn wake(&mut self) {
        self.asleep = false;
        self.still = 0.0;
    }

    /// Adds `velocity` (metres a second) to point number `index`: a gust of wind, a
    /// kick, a hand that lets go. A pinned point stays pinned.
    pub fn push(&mut self, index: usize, velocity: Vec3) {
        if index < self.count as usize {
            // (Before the first step: as if at fifty frames a second.)
            let step = if self.last_step > 0.0 {
                self.last_step
            } else {
                0.02
            };
            self.before[index] -= Vec3A::from(velocity) * step;
            self.wake();
        }
    }

    /// [`push`](Self::push) for every point.
    pub fn push_all(&mut self, velocity: Vec3) {
        for index in 0..self.count as usize {
            self.push(index, velocity);
        }
    }

    /// Puts point number `index` at `at`, with no speed. Every frame, it holds the
    /// point there (a hand on the middle of the rope); once, it moves it.
    pub fn set_point(&mut self, index: usize, at: Vec3) {
        if index < self.count as usize {
            self.now[index] = at.into();
            self.before[index] = at.into();
            self.wake();
        }
    }

    /// Forgets the points: the next frame lays the rope out afresh from its pins, at
    /// rest. (After pinning an end again far from where the rope lies.)
    pub fn reset(&mut self) {
        *self = RopePoints::NONE;
    }

    /// Lays the points out in a line, at rest: between the pins when both ends are
    /// held, else from the held end (or `origin`) along the rope's `lay`.
    fn lay_out(
        &mut self,
        rope: &Rope,
        pins: [Option<Vec3A>; 2],
        origin: Vec3A,
        level: Option<(&Level, &Collision)>,
    ) {
        let segments = rope.segment_count();
        let rest = rope.segment_length();
        let lay = unit(rope.lay.into()).unwrap_or(Vec3A::NEG_Y);
        *self = RopePoints::NONE;
        self.count = segments as u8 + 1;
        match pins {
            [Some(start), Some(end)] => {
                for (index, point) in self.now.iter_mut().enumerate().take(segments + 1) {
                    *point = start.lerp(end, index as f32 / segments as f32);
                }
            }
            [None, Some(end)] => {
                self.lay_from(end, lay, rest, level, rope.radius);
                self.now[..segments + 1].reverse();
            }
            [start, None] => {
                let from = start.unwrap_or(origin);
                self.lay_from(from, lay, rest, level, rope.radius);
            }
        }
        self.before = self.now;
    }

    /// Points one after another from `from` along `lay`, `rest` apart. With a level,
    /// a point that would go into it goes along its surface instead.
    fn lay_from(
        &mut self,
        from: Vec3A,
        lay: Vec3A,
        rest: f32,
        level: Option<(&Level, &Collision)>,
        radius: f32,
    ) {
        let reach = level.map(|(level, _)| level.reach);
        let near = level.map(|(level, collision)| {
            let end = from + lay * (rest * self.count as f32);
            (level.gather)(collision, &[from], &[end], radius)
        });
        self.now[0] = from;
        for index in 1..self.count as usize {
            let last = self.now[index - 1];
            let mut next = last + lay * rest;
            if let (Some(reach), Some(near)) = (reach, &near) {
                let (reached, plane) = reach(near, last, next, radius, true);
                next = reached;
                if let (Some((_, normal)), true) =
                    (plane, last.distance_squared(next) < rest * rest * 0.25)
                {
                    // Stopped short (laid straight into a floor): on along the surface.
                    let flat = |axis: Vec3A| unit(axis - normal * axis.dot(normal));
                    let across = flat(Vec3A::X)
                        .or_else(|| flat(Vec3A::Z))
                        .unwrap_or(Vec3A::X);
                    next = reach(near, next, next + across * rest, radius, true).0;
                }
            }
            self.now[index] = next;
        }
    }

    /// Whether a step now would change nothing at all: it sleeps, and nothing that
    /// wakes it has happened.
    fn sleeps_through(&self, rope: &Rope, pins: [Option<Vec3>; 2]) -> bool {
        self.asleep
            && !self.moved
            && self.count as usize == rope.segment_count() + 1
            && self.seen == Some(*rope)
            && self.held == pins.map(|pin| pin.map(Vec3A::from))
    }

    /// Moves the rope on by `seconds` (at most a twentieth of a second): the job calls
    /// this once a frame, and a game that drives a rope itself, or a test, can.
    ///
    /// `pins` is where the first and the last point are held now (`None`: free);
    /// `origin` is where a rope with no pin is first laid out from; `collision` is the
    /// level, used only when the rope's [`collide`](Rope::collide) is
    /// [`RopeCollide::LEVEL`]. Returns
    /// whether anything moved: `false` while it sleeps.
    // (Called from two places, [`sway`] and what `RopeCollide::LEVEL` holds: one copy.)
    #[inline(never)]
    pub fn step(
        &mut self,
        rope: &Rope,
        pins: [Option<Vec3>; 2],
        origin: Vec3,
        seconds: f32,
        collision: Option<&Collision>,
    ) -> bool {
        let level = rope.collide.0.zip(collision);
        let pins = pins.map(|pin| pin.map(Vec3A::from));
        let segments = rope.segment_count();
        let fresh = self.count as usize != segments + 1;
        if fresh {
            self.lay_out(rope, pins, origin.into(), level);
        }
        // What wakes a sleeping rope: a pin that moved, was added or let go, and any
        // change to its parameters.
        if self.seen != Some(*rope) || self.held != pins {
            self.seen = Some(*rope);
            if self.asleep {
                self.wake();
            }
        }
        // A point that is pinned from now on starts with no speed of its own.
        for (end, index) in [(0, 0), (1, segments)] {
            if let (None, Some(pin)) = (self.held[end], pins[end]) {
                self.before[index] = pin;
            }
        }
        self.held = pins;
        if self.asleep {
            return false;
        }
        let dt = seconds.min(LONGEST_STEP);
        if dt <= 0.0 {
            return fresh;
        }
        // (Verlet with steps of unequal length: the last step's move is scaled to
        // this one's.)
        let ratio = if self.last_step > 0.0 {
            dt / self.last_step
        } else {
            1.0
        };
        self.last_step = dt;
        let keep = (1.0 - rope.damping * dt).clamp(0.0, 1.0) * ratio;
        let gravity = Vec3A::from(rope.gravity) * (dt * dt);
        let pinned = |index: usize| match index {
            0 => pins[0],
            last if last == segments => pins[1],
            _ => None,
        };
        let started = self.now;
        for index in 0..=segments {
            let now = self.now[index];
            self.now[index] = match pinned(index) {
                Some(pin) => pin,
                None => now + (now - self.before[index]) * keep + gravity,
            };
            // (A pinned point's `before` is where its pin was: let go, it leaves with
            // the pin's speed.)
            self.before[index] = now;
        }
        // A point that moved into the level stops where it first touched it. Its
        // speed into the surface is lost, and of its speed along it the friction's
        // share. Where it stopped and the surface's direction are kept as a plane the
        // point must stay outside of while the segments are pulled to length.
        let touched = self.touching;
        self.touching = 0;
        let mut planes = [(Vec3A::ZERO, Vec3A::ZERO); MAX_POINTS];
        let slide_keep = 1.0 - rope.friction.clamp(0.0, 1.0);
        // (The level's triangles round the whole rope, gathered once for the frame.)
        let mut near = level.map(|(level, collision)| {
            let (from, to) = (&started[..=segments], &self.now[..=segments]);
            (level.gather)(collision, from, to, rope.radius)
        });
        let reach = level.map(|(level, _)| level.reach);
        if let (Some(reach), Some(near)) = (reach, &near) {
            for index in 0..=segments {
                if pinned(index).is_some() {
                    continue;
                }
                let (from, to) = (started[index], self.now[index]);
                if let (at, Some((_, normal))) = reach(near, from, to, rope.radius, false) {
                    let moved = self.now[index] - self.before[index];
                    let along = moved - normal * moved.dot(normal);
                    self.now[index] = at;
                    self.before[index] = at - along * slide_keep;
                    // Landing dead straight (a rope let go while it hung still comes
                    // down as a column): a step to the side along the surface, or it
                    // would stand on its end like a pole.
                    if touched & (1 << index) == 0 && along.length_squared() < 1e-10 {
                        let step = aside(normal, index) * (ASIDE_SPEED * dt);
                        self.now[index] = reach(near, at, at + step, rope.radius, true).0;
                    }
                    self.touching |= 1 << index;
                    planes[index] = (at, normal);
                }
            }
        }
        let free = self.now;
        let rest = rope.segment_length();
        let share = rope.stiffness.clamp(0.0, 1.0);
        for _ in 0..rope.iterations {
            for index in 0..segments {
                let (a, b) = (self.now[index], self.now[index + 1]);
                let (hold_a, hold_b) = (pinned(index).is_some(), pinned(index + 1).is_some());
                if hold_a && hold_b {
                    continue;
                }
                let apart = b - a;
                let length = sqrt(apart.length_squared());
                // (Two points at the same place have no direction to part in: along x.)
                let (direction, length) = if length > 1e-6 {
                    (apart / length, length)
                } else {
                    (Vec3A::X, 0.0)
                };
                let error = direction * ((length - rest) * share);
                if hold_a {
                    self.now[index + 1] = b - error;
                } else if hold_b {
                    self.now[index] = a + error;
                } else {
                    self.now[index] = a + error * 0.5;
                    self.now[index + 1] = b - error * 0.5;
                }
            }
            if self.touching != 0 {
                for index in 0..=segments {
                    let (at, normal) = planes[index];
                    let into = (self.now[index] - at).dot(normal);
                    if self.touching & (1 << index) != 0 && into < 0.0 {
                        self.now[index] -= normal * into;
                    }
                }
            }
        }
        // What the segments pulled into the level elsewhere comes back out: each
        // point's move by the segments is swept through the level and slides along
        // what it meets.
        if let (Some((level, collision)), Some(near)) = (level, &mut near) {
            let reach = level.reach;
            let (from, to) = (&free[..=segments], &self.now[..=segments]);
            if !near.covers(from, to, rope.radius) {
                *near = (level.gather)(collision, from, to, rope.radius);
            }
            let grip = GRIP_SPEED * dt;
            for index in 0..=segments {
                if pinned(index).is_some() {
                    continue;
                }
                let (to, plane) = reach(near, free[index], self.now[index], rope.radius, true);
                self.now[index] = to;
                if let Some(plane) = plane {
                    self.touching |= 1 << index;
                    planes[index] = plane;
                }
                // Grip: a point on a surface that moved along it less than a little
                // this step stays where it was along it. Without it a rope over a
                // crate creeps for ever and never sleeps.
                let normal = planes[index].1;
                if self.touching & (1 << index) != 0 && rope.friction > 0.0 {
                    let moved = self.now[index] - started[index];
                    let along = moved - normal * moved.dot(normal);
                    if along.length_squared() < grip * grip {
                        let stay = self.now[index] - along;
                        // (Only if staying does not put it into another surface.)
                        if reach(near, self.now[index], stay, rope.radius, false)
                            .1
                            .is_none()
                        {
                            self.now[index] = stay;
                            let speed = stay - self.before[index];
                            self.before[index] = stay - normal * speed.dot(normal);
                        }
                    }
                }
            }
        }
        let (mut fastest, mut worst) = (0.0f32, 0.0f32);
        for index in 0..=segments {
            fastest = fastest.max(self.now[index].distance_squared(started[index]));
            if index < segments && rest > 0.0 {
                let length = sqrt(self.now[index].distance_squared(self.now[index + 1]));
                worst = worst.max((length - rest) / rest);
            }
        }
        self.speed = sqrt(fastest) / dt;
        self.stretch = worst;
        self.moved = true;
        // (Every frame, so that the rope is not kept from its rest later.)
        if level.is_some() {
            self.tip_over(rope, pins, dt, false);
        }
        // Sleep: once no point has left the place it had when last looked at.
        let moved_away = (0..=segments).any(|index| {
            self.now[index].distance_squared(self.anchor[index]) > STILL_DISTANCE * STILL_DISTANCE
        });
        // (`still` is 0 only before the first look, and after waking.)
        if moved_away || self.still == 0.0 {
            self.anchor = self.now;
            self.still = f32::MIN_POSITIVE;
        } else {
            self.still += dt;
            if self.still >= SLEEP_AFTER && level.is_some() && self.tip_over(rope, pins, dt, true) {
                // Not at rest, only balanced: it falls over first, and is looked at anew.
                self.still = 0.0;
            } else if self.still >= SLEEP_AFTER {
                self.asleep = true;
                // At rest: no speed left to start with when it wakes.
                self.before = self.now;
            }
        }
        true
    }
}

impl RopePoints {
    /// Segments keep their length, so they also hold a point up as two poles would: a rope
    /// that lies in one upright plane can come to rest with a point standing on its
    /// neighbours (`/\`), or its end standing on the floor, exactly balanced. A rope
    /// does not stand: such a point gets a little speed to the side, out of that plane,
    /// and falls over. Returns whether there was one.
    ///
    /// A point that hangs is below the middle of its neighbours, so a free point in the
    /// air well above it, and hardly moving, is one that stands. While the rope still
    /// moves (not `resting`) only points whose neighbours lie on the level count: the top
    /// of a swinging rope is above its neighbours too, for a moment.
    fn tip_over(&mut self, rope: &Rope, pins: [Option<Vec3A>; 2], dt: f32, resting: bool) -> bool {
        let segments = rope.segment_count();
        let lies = |index: usize| self.touching & (1 << index) != 0;
        let slow = TIP_BELOW * dt;
        let mut any = false;
        for index in 0..=segments {
            let (first, end) = (index == 0, index == segments);
            if lies(index) || (first && pins[0].is_some()) || (end && pins[1].is_some()) {
                continue;
            }
            // (An end has one neighbour.)
            let last = if first { 1 } else { index - 1 };
            let next = if end { index - 1 } else { index + 1 };
            if !resting && !(lies(last) && lies(next)) {
                continue;
            }
            let (now, last, next) = (self.now[index], self.now[last], self.now[next]);
            let above = now - (last + next) * 0.5;
            let Some(up) = unit(-Vec3A::from(rope.gravity)) else {
                return false;
            };
            if above.dot(up) < rope.segment_length() * STANDS
                || now.distance_squared(self.before[index]) > slow * slow
            {
                continue;
            }
            // Level, and at right angles to the line it stands on.
            let side = unit((next - last).cross(up)).unwrap_or_else(|| aside(up, index));
            self.before[index] = now - side * (ASIDE_SPEED * dt);
            any = true;
        }
        any
    }
}

/// `v` at length 1, or `None` for (nearly) no length.
fn unit(v: Vec3A) -> Option<Vec3A> {
    let squared = v.length_squared();
    (squared > 1e-12).then(|| v / sqrt(squared))
}

/// A direction along the surface that faces `normal`, another for each `index` (they
/// go round by a little more than a third of a turn each), length 1.
fn aside(normal: Vec3A, index: usize) -> Vec3A {
    let across = unit(normal.cross(Vec3A::X))
        .or_else(|| unit(normal.cross(Vec3A::Z)))
        .unwrap_or(Vec3A::Z);
    let angle = index as f32 * 2.4;
    across * cos(angle) + normal.cross(across) * sin(angle)
}

/// The place of a mesh that lies along the line from `from` by `by`: see
/// [`RopePoints::segment`].
fn along(from: Vec3A, by: Vec3A) -> Transform {
    let length = sqrt(by.length_squared());
    let rotation = if length > 1e-6 {
        // The turn from the y axis to the direction: (y × d, 1 + y · d), made of
        // length 1; half a turn about x when the direction is straight down.
        let d = by / length;
        let w = 1.0 + d.y;
        if w > 1e-4 {
            let scale = 1.0 / sqrt(d.z * d.z + d.x * d.x + w * w);
            Quat::from_xyzw(d.z * scale, 0.0, -d.x * scale, w * scale)
        } else {
            Quat::from_xyzw(1.0, 0.0, 0.0, 0.0)
        }
    } else {
        Quat::IDENTITY
    };
    Transform {
        translation: (from + by * 0.5).into(),
        rotation,
        scale: Vec3::new(1.0, length, 1.0),
    }
}

/// What [`RopeCollide::LEVEL`] holds: a ball moved from `from` towards `to` through
/// the level. Not `slides`: to where it first touches. `slides`: on along what it
/// meets.
fn reach(
    near: &Near,
    from: Vec3A,
    to: Vec3A,
    radius: f32,
    slides: bool,
) -> (Vec3A, Option<(Vec3A, Vec3A)>) {
    if slides {
        return slide(near, from, to, radius);
    }
    match near.sweep_ball(from, to, radius) {
        Some(hit) => {
            let normal = hit.normal;
            let at = hit.centre + normal * SKIN;
            (at, Some((at, normal)))
        }
        None => (to, None),
    }
}

/// A ball moved from `from` towards `to` through the level, sliding along what it
/// meets (up to three surfaces): where it ends, and the last surface it met (a point
/// just off it and its direction).
fn slide(
    near: &Near,
    mut from: Vec3A,
    mut to: Vec3A,
    radius: f32,
) -> (Vec3A, Option<(Vec3A, Vec3A)>) {
    let mut plane = None;
    for _ in 0..3 {
        if from.distance_squared(to) < 1e-10 {
            break;
        }
        let Some(hit) = near.sweep_ball(from, to, radius) else {
            break;
        };
        let normal = hit.normal;
        let at = hit.centre + normal * SKIN;
        plane = Some((at, normal));
        let rest = to - at;
        (from, to) = (at, at + rest - normal * rest.dot(normal).min(0.0));
    }
    // (Still blocked after three surfaces: it stays at the last one.)
    if plane.is_some() && near.sweep_ball(from, to, radius).is_some() {
        to = from;
    }
    (to, plane)
}

/// Each [`Rope`] gets a [`RopePoints`] beside it (unless it has one), and the first
/// puts [`sway`] on the plugin's list, after everything else that moves things: a rope
/// pinned to an entity follows where that entity is this frame.
fn enlist(mut world: DeferredWorld, context: HookContext) {
    world
        .commands()
        .entity(context.entity)
        .insert_if_new(RopePoints::NONE);
    jobs::enlist_first::<Rope>(&mut world, jobs::POSE, sway);
}

/// What [`sway`] keeps from frame to frame: its query for the ropes, and their
/// entities this frame (kept to reuse its memory).
struct Kept {
    ropes: QueryState<Entity, With<Rope>>,
    found: Vec<Entity>,
}

/// One frame of every [`Rope`]: its pins found, its points stepped, and the copies of
/// its [`Instances`], if it has one, laid along its segments.
///
/// Everything but the list of ropes is looked up by entity (`world.get`), not asked
/// for in a query. A query that names a component makes the component known to the
/// world, with its hook, and through the hook of [`Instances`] comes all the code that
/// draws copies, into a game that has none. And each query is three kilobytes of code.
fn sway(world: &mut World, state: &mut jobs::State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    let kept = state.get_or_insert_with(|| {
        Box::new(Kept {
            ropes: world.query_filtered(),
            found: Vec::new(),
        })
    });
    let Some(Kept { ropes, found }) = kept.downcast_mut::<Kept>() else {
        return;
    };
    found.clear();
    found.extend(ropes.iter(world));
    for &entity in found.iter() {
        let Some(&rope) = world.get::<Rope>(entity) else {
            continue;
        };
        let own = place_of(world, entity);
        let pin = |pin: RopePin| match pin {
            RopePin::Free => None,
            RopePin::Here => Some(Vec3::from(own.translation)),
            RopePin::Point(point) => Some(point),
            RopePin::Entity(other, offset) => world
                .get::<Transform>(other)
                .is_some()
                .then(|| place_of(world, other).transform_point3(offset)),
        };
        let pins = [pin(rope.start), pin(rope.end)];
        let origin = Vec3::from(own.translation);
        let moved = match rope.collide.0 {
            Some(level) => (level.sway)(world, entity, &rope, pins, origin, seconds),
            None => {
                let Some(mut points) = world.get_mut::<RopePoints>(entity) else {
                    continue;
                };
                // (Looked at without marking it changed: a rope that sleeps changes
                // nothing.)
                let state = points.bypass_change_detection();
                let moved = state.step(&rope, pins, origin, seconds, None) || state.moved;
                if moved {
                    state.moved = false;
                    points.set_changed();
                }
                moved
            }
        };
        if !moved {
            continue;
        }
        // Its copies. (The points are copied out first: half a kilobyte, and the
        // world can then be asked for the `Instances`.)
        let Some(points) = world.get::<RopePoints>(entity) else {
            continue;
        };
        let (now, count) = (points.now, points.len());
        if let Some(mut instances) = world.get_mut::<Instances>(entity) {
            draw(&now[..count], &mut instances, &own);
        }
    }
}

/// Where `entity` is in the world now, from the `Transform`s of it and its parents
/// (their `GlobalTransform`s are last frame's until transforms are passed down).
fn place_of(world: &World, entity: Entity) -> Affine3A {
    let mut place = Affine3A::IDENTITY;
    let mut at = Some(entity);
    // (A limit, in case of a loop.)
    for _ in 0..64 {
        let Some(this) = at else { break };
        let Some(transform) = world.get::<Transform>(this) else {
            break;
        };
        place = transform.compute_affine() * place;
        at = world.get::<ChildOf>(this).map(ChildOf::parent);
    }
    place
}

/// What [`RopeCollide::LEVEL`] holds: one frame of one rope that the level stops.
/// Returns whether it moved.
///
/// The level is in a resource and the points are in a component, and the world hands
/// out one of them at a time. So a rope that is awake is stepped in a copy of its
/// points and the copy put back (1.7 KB each way; the questions it asks the level in
/// that step cost many times that). A rope that sleeps is only looked at.
fn sway_on_level(
    world: &mut World,
    entity: Entity,
    rope: &Rope,
    pins: [Option<Vec3>; 2],
    origin: Vec3,
    seconds: f32,
) -> bool {
    let Some(points) = world.get::<RopePoints>(entity) else {
        return false;
    };
    if points.sleeps_through(rope, pins) {
        return false;
    }
    let mut points = points.clone();
    // The level, by the rules of `collision_for`.
    let collision =
        world
            .get_resource::<Scenes>()
            .and_then(|scenes| match world.get::<WalkOn>(entity) {
                Some(&WalkOn(level)) => scenes.collision(level),
                None => world
                    .get_resource::<Levels>()
                    .and_then(Levels::scene)
                    .and_then(|level| scenes.collision(level))
                    .or_else(|| scenes.only_collision()),
            });
    let moved = points.step(rope, pins, origin, seconds, collision) || points.moved;
    points.moved = false;
    let Some(mut kept) = world.get_mut::<RopePoints>(entity) else {
        return false;
    };
    // (Put back without marking it changed, unless it moved.)
    *kept.bypass_change_detection() = points;
    if moved {
        kept.set_changed();
    }
    moved
}

/// Lays a copy of `instances` along each segment between `points` (as many as it has
/// room for). The copies' places are relative to the rope's entity, which is at `own`.
fn draw(points: &[Vec3A], instances: &mut Instances, own: &Affine3A) {
    let segments = points.len().saturating_sub(1).min(instances.capacity());
    if instances.len() != segments {
        instances.clear();
        for _ in 0..segments {
            instances.push(Transform::IDENTITY);
        }
    }
    let at_origin = *own == Affine3A::IDENTITY;
    let inverse = if at_origin {
        Affine3A::IDENTITY
    } else {
        own.inverse()
    };
    for (index, pair) in points.windows(2).take(segments).enumerate() {
        let place = if at_origin {
            along(pair[0], pair[1] - pair[0])
        } else {
            along(
                inverse.transform_point3a(pair[0]),
                inverse.matrix3 * (pair[1] - pair[0]),
            )
        };
        instances.set(index, place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FromProperty;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;

    const FRAME: f32 = 0.02;

    /// A floor at height 0, twenty metres square, and a crate on it: one metre wide
    /// and deep, 1.2 high, its middle over the origin.
    fn level() -> Collision {
        let mut triangles = Vec::new();
        let mut quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        };
        let floor = 10.0;
        quad(
            Vec3::new(-floor, 0.0, -floor),
            Vec3::new(-floor, 0.0, floor),
            Vec3::new(floor, 0.0, floor),
            Vec3::new(floor, 0.0, -floor),
        );
        let (h, top) = (0.5, 1.2);
        quad(
            Vec3::new(-h, top, -h),
            Vec3::new(-h, top, h),
            Vec3::new(h, top, h),
            Vec3::new(h, top, -h),
        );
        quad(
            Vec3::new(h, 0.0, h),
            Vec3::new(h, 0.0, -h),
            Vec3::new(h, top, -h),
            Vec3::new(h, top, h),
        );
        quad(
            Vec3::new(-h, 0.0, -h),
            Vec3::new(-h, 0.0, h),
            Vec3::new(-h, top, h),
            Vec3::new(-h, top, -h),
        );
        quad(
            Vec3::new(-h, 0.0, h),
            Vec3::new(h, 0.0, h),
            Vec3::new(h, top, h),
            Vec3::new(-h, top, h),
        );
        quad(
            Vec3::new(h, 0.0, -h),
            Vec3::new(-h, 0.0, -h),
            Vec3::new(-h, top, -h),
            Vec3::new(h, top, -h),
        );
        Collision::from_triangles(triangles)
    }

    fn run(
        points: &mut RopePoints,
        rope: &Rope,
        pins: [Option<Vec3>; 2],
        origin: Vec3,
        level: Option<&Collision>,
        frames: usize,
    ) {
        for _ in 0..frames {
            points.step(rope, pins, origin, FRAME, level);
        }
    }

    #[test]
    fn a_rope_hangs_straight_down_at_its_length_and_sleeps() {
        // Laid out sideways from its pin: it swings, and comes to rest below it.
        let rope = Rope {
            lay: Vec3::X,
            ..Rope::hanging(3.0)
        };
        let pin = Vec3::new(1.0, 5.0, 2.0);
        let mut points = RopePoints::NONE;
        points.step(&rope, [Some(pin), None], Vec3::ZERO, FRAME, None);
        assert_eq!(points.len(), 13);
        // (Laid out and moved one step on.)
        assert!((points.end() - (pin + Vec3::X * 3.0)).length() < 0.02);
        let mut worst = 0.0f32;
        for _ in 0..1000 {
            points.step(&rope, [Some(pin), None], Vec3::ZERO, FRAME, None);
            worst = worst.max(points.stretch());
            assert_eq!(points.start(), pin, "the pinned end stays on its pin");
        }
        assert!(points.resting(), "speed {}", points.speed());
        assert!(worst < 0.05, "the worst segment was {worst} off");
        let end = points.end();
        assert!((end - (pin - Vec3::Y * 3.0)).length() < 0.05, "{end}");
        // (Gravity stretches it about one part in a hundred with eight iterations.)
        assert!((points.length() - 3.0).abs() < 0.05, "{}", points.length());
        // Asleep, nothing moves; a push wakes it.
        let before = points.clone();
        assert!(!points.step(&rope, [Some(pin), None], Vec3::ZERO, FRAME, None));
        assert_eq!(points.points(), before.points());
        points.push(12, Vec3::X * 2.0);
        assert!(!points.resting());
        assert!(points.step(&rope, [Some(pin), None], Vec3::ZERO, FRAME, None));
        assert!(points.end().x > end.x + 0.01);
    }

    #[test]
    fn a_rope_between_two_pins_sags_and_stays_on_both() {
        let (a, b) = (Vec3::new(-2.0, 3.0, 0.0), Vec3::new(2.0, 3.0, 0.0));
        let rope = Rope::between(RopePin::Point(a), RopePin::Point(b), 4.6).with_segments(16);
        let mut points = RopePoints::NONE;
        for _ in 0..600 {
            points.step(&rope, [Some(a), Some(b)], Vec3::ZERO, FRAME, None);
            assert_eq!((points.start(), points.end()), (a, b));
        }
        assert!(points.resting());
        // The middle hangs lowest, about a metre down, and the rope has its length.
        let middle = points.point(8);
        assert!(
            middle.x.abs() < 0.02 && middle.y < 2.2 && middle.y > 1.6,
            "{middle}"
        );
        assert!((points.length() - 4.6).abs() < 0.1, "{}", points.length());
        // A pin that moves wakes it, and the end goes with the pin.
        let b = b + Vec3::Y;
        assert!(points.step(&rope, [Some(a), Some(b)], Vec3::ZERO, FRAME, None));
        assert_eq!(points.end(), b);
    }

    #[test]
    fn a_loose_rope_falls_over_a_crate_and_rests_outside_it() {
        let level = level();
        let rope = Rope::loose(3.0, Vec3::X).with_segments(15).colliding();
        let origin = Vec3::new(-1.5, 2.5, 0.0);
        let mut points = RopePoints::NONE;
        let mut lowest = f32::MAX;
        let inside = |p: &Vec3A| p.x.abs() < 0.45 && p.z.abs() < 0.45 && p.y < 1.15;
        for frame in 0..1500 {
            points.step(&rope, [None, None], origin, FRAME, Some(&level));
            for point in points.points() {
                lowest = lowest.min(point.y);
                assert!(!inside(point), "frame {frame}: {point} is in the crate");
            }
        }
        assert!(lowest > rope.radius - 0.005, "lowest {lowest}");
        assert!(points.resting(), "speed {}", points.speed());
        assert!(points.touches() >= 4, "{} points touch", points.touches());
        assert!(points.stretch() < 0.1, "stretch {}", points.stretch());
        // Asleep it asks the level nothing.
        let asked = crate::CollisionStats::total();
        run(&mut points, &rope, [None, None], origin, Some(&level), 10);
        assert_eq!(crate::CollisionStats::total().since(asked).queries, 0);
    }

    #[test]
    fn a_rope_too_long_for_its_height_lies_on_the_floor() {
        let level = level();
        // Four metres of rope from three metres up, away from the crate.
        let rope = Rope::hanging(4.0).with_segments(16).colliding();
        let pin = Vec3::new(5.0, 3.0, 0.0);
        let mut points = RopePoints::NONE;
        let mut lowest = f32::MAX;
        for _ in 0..1000 {
            points.step(&rope, [Some(pin), None], Vec3::ZERO, FRAME, Some(&level));
            for point in points.points() {
                lowest = lowest.min(point.y);
            }
        }
        assert!(lowest > rope.radius - 0.005, "lowest {lowest}");
        assert!(points.resting(), "speed {}", points.speed());
        assert!(points.touching(16) && !points.touching(4));
        // Without `collide` the same rope hangs through the floor.
        let through = Rope {
            collide: RopeCollide::OFF,
            ..rope
        };
        let mut points = RopePoints::NONE;
        run(
            &mut points,
            &through,
            [Some(pin), None],
            Vec3::ZERO,
            Some(&level),
            600,
        );
        assert!(points.end().y < -0.9, "{}", points.end());
    }

    #[test]
    fn a_rope_let_go_while_it_hangs_still_does_not_stand_on_its_end() {
        let level = level();
        let rope = Rope::hanging(3.2).with_segments(16).colliding();
        let pin = Vec3::new(5.0, 5.0, 0.0);
        let mut points = RopePoints::NONE;
        run(
            &mut points,
            &rope,
            [Some(pin), None],
            Vec3::ZERO,
            Some(&level),
            300,
        );
        assert!(points.resting() && points.end().y > 1.5);
        // Let go: it comes down as a straight column, and must fall over.
        let free = Rope {
            start: RopePin::Free,
            ..rope
        };
        let mut highest = 0.0f32;
        for _ in 0..500 {
            points.step(&free, [None, None], Vec3::ZERO, FRAME, Some(&level));
            highest = points.points().iter().fold(0.0, |top, p| top.max(p.y));
        }
        assert!(points.resting(), "speed {}", points.speed());
        assert!(highest < 0.3, "its highest point is {highest} up");
        assert!(points.touches() >= 15, "{} points touch", points.touches());
        assert!(points.stretch() < 0.1, "stretch {}", points.stretch());
    }

    #[test]
    fn a_rope_does_not_rest_standing_on_its_own_points() {
        let level = level();
        let rope = Rope::loose(3.2, Vec3::X).with_segments(16).colliding();
        // Lying along x with one point up between its neighbours: balanced exactly, all in
        // one plane.
        for tent in [2usize, 8, 14] {
            let mut points = RopePoints::NONE;
            let floor = rope.radius + 0.001;
            points.step(&rope, [None, None], Vec3::new(4.0, floor, 0.0), FRAME, None);
            let mut x = 4.0;
            for index in 0..=16 {
                let up = if index == tent { 0.19 } else { 0.0 };
                points.set_point(index, Vec3::new(x, floor + up, 0.0));
                x += if index == tent || index + 1 == tent {
                    sqrt(0.04 - 0.19 * 0.19)
                } else {
                    0.2
                };
            }
            // (A little speed along x: a point that lands dead straight is sent aside.)
            points.push_all(Vec3::X * 0.01);
            run(
                &mut points,
                &rope,
                [None, None],
                Vec3::ZERO,
                Some(&level),
                300,
            );
            assert!(points.resting(), "{tent}: speed {}", points.speed());
            assert_eq!(points.touches(), 17, "{tent}: {:?}", points.points());
        }
    }

    #[test]
    fn the_same_rope_twice_is_the_same_bit_for_bit() {
        let level = level();
        let rope = Rope::loose(3.0, Vec3::X).with_segments(15).colliding();
        let origin = Vec3::new(-1.2, 2.5, 0.1);
        let (mut one, mut two) = (RopePoints::NONE, RopePoints::NONE);
        for frame in 0..400 {
            one.step(&rope, [None, None], origin, FRAME, Some(&level));
            two.step(&rope, [None, None], origin, FRAME, Some(&level));
            let same = one
                .points()
                .iter()
                .zip(two.points())
                .all(|(a, b)| a.to_array().map(f32::to_bits) == b.to_array().map(f32::to_bits));
            assert!(same, "frame {frame}");
        }
    }

    #[test]
    fn letting_go_keeps_the_pins_speed_and_pinning_again_takes_none() {
        let rope = Rope::hanging(1.0).with_segments(4);
        let mut points = RopePoints::NONE;
        let mut pin = Vec3::new(0.0, 5.0, 0.0);
        for _ in 0..100 {
            pin.x += 3.0 * FRAME;
            points.step(&rope, [Some(pin), None], Vec3::ZERO, FRAME, None);
        }
        // Let go: the first point goes on at about the pin's three metres a second.
        let free = Rope {
            start: RopePin::Free,
            ..rope
        };
        let was = points.start();
        points.step(&free, [None, None], Vec3::ZERO, FRAME, None);
        let speed = (points.start().x - was.x) / FRAME;
        assert!((1.5..3.5).contains(&speed), "{speed}");
        // Pinned again somewhere else: it is there at once.
        let there = Vec3::new(-4.0, 2.0, 0.0);
        points.step(&rope, [Some(there), None], Vec3::ZERO, FRAME, None);
        assert_eq!(points.start(), there);
        // And laid out afresh after `reset`.
        points.reset();
        assert!(points.is_empty());
        points.step(&rope, [Some(there), None], Vec3::ZERO, FRAME, None);
        assert!((points.end() - (there - Vec3::Y)).length() < 0.01);
        assert!(points.stretch() < 0.01);
    }

    #[test]
    fn a_shorter_length_reels_the_rope_in() {
        let mut rope = Rope::hanging(3.0);
        let pin = Vec3::new(0.0, 5.0, 0.0);
        let mut points = RopePoints::NONE;
        run(&mut points, &rope, [Some(pin), None], Vec3::ZERO, None, 300);
        assert!(points.resting());
        // (A little each frame. All at once, the points would be thrown: where the
        // segments put a point is also the speed it has next frame.)
        for _ in 0..75 {
            rope.length -= 0.02;
            points.step(&rope, [Some(pin), None], Vec3::ZERO, FRAME, None);
        }
        assert!(!points.resting());
        run(&mut points, &rope, [Some(pin), None], Vec3::ZERO, None, 300);
        assert!((points.end().y - 3.5).abs() < 0.05, "{}", points.end());
        // Other segments: laid out afresh with as many points.
        rope.segments = 5;
        points.step(&rope, [Some(pin), None], Vec3::ZERO, FRAME, None);
        assert_eq!(points.len(), 6);
    }

    #[test]
    fn a_segment_lies_from_point_to_point() {
        for by in [
            Vec3A::new(0.3, -0.2, 0.5),
            Vec3A::new(0.0, -0.4, 0.0),
            Vec3A::new(0.0, 0.7, 0.0),
            Vec3A::new(-0.2, 0.0, 0.0),
        ] {
            let from = Vec3A::new(1.0, 2.0, 3.0);
            let place = along(from, by);
            let (low, high) = (
                place.transform_point(Vec3::new(0.0, -0.5, 0.0)),
                place.transform_point(Vec3::new(0.0, 0.5, 0.0)),
            );
            assert!((Vec3A::from(low) - from).length() < 1e-5, "{by}: {low}");
            assert!(
                (Vec3A::from(high) - (from + by)).length() < 1e-5,
                "{by}: {high}"
            );
            assert!((place.rotation.length() - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn a_blender_property_makes_a_rope() {
        let all = Properties(vec![
            (String::from("Rope"), Value::Number(4.5)),
            (String::from("RopeSegments"), Value::Number(20.0)),
            (String::from("RopeCollide"), Value::Number(1.0)),
            (String::from("RopeRadius"), Value::Number(0.1)),
        ]);
        let rope = Rope::from_property(&Value::Number(4.5), &all).unwrap();
        assert_eq!((rope.length, rope.segments), (4.5, 20));
        assert!(rope.collide.is_on() && rope.radius == 0.1);
        assert_eq!((rope.start, rope.end), (RopePin::Here, RopePin::Free));
        // Text and nothing beside it: the usual rope. Too many segments: the most.
        let plain = Rope::from_property(&Value::Text(String::from("yes")), &Properties::default());
        assert_eq!(plain, Some(Rope::default()));
        let many = Properties(vec![(String::from("RopeSegments"), Value::Number(500.0))]);
        let rope = Rope::from_property(&Value::Number(2.0), &many).unwrap();
        assert_eq!(rope.segments as usize, Rope::MAX_SEGMENTS);
    }

    /// A world with the job's list and what a rope's job looks for.
    fn world() -> World {
        let mut world = World::new();
        world.insert_resource(jobs::Jobs::default());
        world.insert_resource(Scenes::default());
        world.insert_resource(Levels::default());
        world.insert_resource(bevy_time::Time::<()>::default());
        world
    }

    fn frame(world: &mut World) {
        world
            .resource_mut::<bevy_time::Time>()
            .advance_by(core::time::Duration::from_millis(20));
        jobs::run(world);
    }

    #[test]
    fn the_job_pins_draws_and_follows_entities() {
        let mut world = world();
        let hook = world.spawn(Transform::from_xyz(2.0, 6.0, 0.0)).id();
        let link = crate::Meshes::default().add(crate::Mesh::cube(1.0));
        let mesh = crate::Mesh3d::new(link, crate::Color(255, 255, 255));
        // One hangs from its own entity, which is a child of the hook; one runs from a
        // point of the world to a place on the hook.
        let hanging = world
            .spawn((
                Rope::hanging(2.0).with_segments(8),
                Instances::new(mesh, 8),
                Transform::from_xyz(0.0, -1.0, 0.0),
                ChildOf(hook),
            ))
            .id();
        let cable = world
            .spawn(Rope::between(
                RopePin::Point(Vec3::new(-3.0, 5.0, 0.0)),
                RopePin::Entity(hook, Vec3::new(0.0, 0.5, 0.0)),
                6.0,
            ))
            .id();
        world.flush();
        assert!(
            world
                .get::<RopePoints>(hanging)
                .is_some_and(RopePoints::is_empty)
        );
        frame(&mut world);
        let points = world.get::<RopePoints>(hanging).unwrap();
        assert_eq!(points.len(), 9);
        assert_eq!(points.start(), Vec3::new(2.0, 5.0, 0.0));
        // Eight copies, relative to the rope's entity: the first hangs just below it.
        let copies = world.get::<Instances>(hanging).unwrap();
        assert_eq!(copies.len(), 8);
        let first = copies.places()[0];
        assert!((first.translation - Vec3::new(0.0, -0.125, 0.0)).length() < 0.01);
        assert!((first.scale.y - 0.25).abs() < 0.01);
        // The hook moves: both ropes' pins are where it is the same frame.
        world.get_mut::<Transform>(hook).unwrap().translation.x = 3.0;
        frame(&mut world);
        assert_eq!(
            world.get::<RopePoints>(hanging).unwrap().start(),
            Vec3::new(3.0, 5.0, 0.0)
        );
        let points = world.get::<RopePoints>(cable).unwrap();
        assert_eq!(points.start(), Vec3::new(-3.0, 5.0, 0.0));
        assert_eq!(points.end(), Vec3::new(3.0, 6.5, 0.0));
        // The hook goes: that end is free and falls.
        world.despawn(hook);
        for _ in 0..25 {
            frame(&mut world);
        }
        let points = world.get::<RopePoints>(cable).unwrap();
        assert!(points.end().y < 6.0, "{}", points.end());
        assert_eq!(points.start(), Vec3::new(-3.0, 5.0, 0.0));
    }

    #[test]
    fn a_sleeping_rope_is_not_marked_changed() {
        let mut world = world();
        let rope = world
            .spawn((
                Rope::hanging(1.0).with_segments(4),
                Transform::from_xyz(0.0, 3.0, 0.0),
            ))
            .id();
        world.flush();
        for _ in 0..200 {
            frame(&mut world);
        }
        assert!(world.get::<RopePoints>(rope).unwrap().resting());
        let tick = world.change_tick();
        world.increment_change_tick();
        frame(&mut world);
        let changed = world
            .entity(rope)
            .get_change_ticks::<RopePoints>()
            .unwrap()
            .changed;
        assert!(!changed.is_newer_than(tick, world.change_tick()));
        // Moving the entity wakes it.
        world.get_mut::<Transform>(rope).unwrap().translation.x = 1.0;
        frame(&mut world);
        assert!(!world.get::<RopePoints>(rope).unwrap().resting());
    }
}
