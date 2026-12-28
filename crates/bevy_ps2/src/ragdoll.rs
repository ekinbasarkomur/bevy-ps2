//! Bodies of points and sticks: a ragdoll that falls limp, a rope, a chain.
//!
//! A [`Ragdoll`] is a few points (a person's joints, or the links of a chain) held at
//! their distances by sticks, and moved by Verlet's method: a point keeps no speed of
//! its own, only where it is now and where it was a step ago.
//!
//! ```text
//! new    = now + (now − before) · keep + gravity · step²
//! sticks : each pair moved towards or away from each other by half its error,
//!          all of them, several rounds a step
//! level  : a point that moved into the level stops where it first touched it
//! ```
//!
//! What the body is, is data the game hands over ([`RagdollBody`]): the points at rest
//! with their sizes, the sticks (rigid, or only a least length, so that a knee or an
//! elbow folds no further than a body's do), an optional set of points held in their
//! rest shape (a trunk in armour), hinges that bend only one way, and the bones the
//! points turn. Nothing in it is for one body: a person, a dog, a rope or a chain is the
//! same code with other data. Every count has a fixed limit ([`Ragdoll::MAX_POINTS`] and the
//! others), so a step never allocates.
//!
//! On a character, the points turn the bones of its scene after the animations (and
//! blends) have posed them and before feet and hands are placed: the job's rank is
//! [`jobs::SIMULATE`]. A body without bones (a rope) is only points: the game draws
//! what it likes at them.
//!
//! [`Ragdoll`] is a job (see [`crate::jobs`]): a game that never makes one has none of
//! its code.
use crate::ik::{direction, parent_of, rotation_of, world_of};
use crate::jobs::{self, State};
use crate::near::Near;
use crate::scene::{AnimationPlayer, Collision, SceneId, Scenes};
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Affine3A, Mat3A, Quat, Vec3, Vec3A};
use bevy_transform::components::Transform;
use core::time::Duration;

/// The most points a [`Ragdoll`] can have.
const MAX_POINTS: usize = 48;
// (Points are kept in bits of a `u64`: pinned, touching.)
const _: () = assert!(MAX_POINTS <= 64);
/// The most sticks.
const MAX_STICKS: usize = 96;
/// The most hinges.
const MAX_HINGES: usize = 8;
/// The most points held in their rest shape (the trunk).
const MAX_TRUNK: usize = 16;
/// The most bones the points turn.
const MAX_BONES: usize = 24;

fn sqrt(value: f32) -> f32 {
    ps2_rt::float::sqrt(value)
}

/// Two points that give directions to a [`RagdollHinge`] or to the trunk: which way is
/// "up" in the body, and which way "across" it. Each pair `(a, b)` is the direction
/// from point `a` to point `b`.
///
/// For a person: up from the pelvis to the neck, across from the left hip to the right
/// one (and, for the trunk, the shoulders' line added to the hips').
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RagdollFrame {
    /// Up: from the first point to the second.
    pub up: (usize, usize),
    /// Across: from the first point to the second.
    pub across: (usize, usize),
    /// A second line across, added to the first (or `None`).
    pub across_too: Option<(usize, usize)>,
}

impl RagdollFrame {
    /// Up from `up.0` to `up.1`, across from `across.0` to `across.1`.
    pub const fn new(up: (usize, usize), across: (usize, usize)) -> RagdollFrame {
        RagdollFrame {
            up,
            across,
            across_too: None,
        }
    }

    /// The same with a second line across added to the first.
    pub const fn and_across(mut self, across: (usize, usize)) -> RagdollFrame {
        self.across_too = Some(across);
        self
    }
}

/// Three points that bend only one way: a knee, an elbow. The middle point is kept on
/// the side `bend` says of the line from `root` to `end`, at least `margin` metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RagdollHinge {
    /// The three points: hip, knee, ankle; shoulder, elbow, wrist.
    pub root: usize,
    pub middle: usize,
    pub end: usize,
    /// Which way the middle point goes, in the body's own space at rest (the space of
    /// [`RagdollBody::points`]): forwards for a knee, backwards for an elbow.
    pub bend: Vec3,
    /// The points that carry `bend` from rest into the world. `None`: the body's
    /// [`frame`](RagdollBody::frame).
    pub frame: Option<RagdollFrame>,
    /// How far the middle point stays on its side of the line, in metres: 0.03.
    pub margin: f32,
}

impl RagdollHinge {
    /// The middle of `root`, `middle`, `end` bends towards `bend`.
    pub const fn new(root: usize, middle: usize, end: usize, bend: Vec3) -> RagdollHinge {
        RagdollHinge {
            root,
            middle,
            end,
            bend,
            frame: None,
            margin: 0.03,
        }
    }

    /// The same, carried into the world by points of its own (an elbow by its upper
    /// arm, rather than by the trunk).
    pub const fn in_frame(mut self, frame: RagdollFrame) -> RagdollHinge {
        self.frame = Some(frame);
        self
    }
}

/// A bone of the character's scene that the points turn.
///
/// Its own y axis is put along the line from point `from` to point `to` (bones from
/// Blender run along their y axis, head to tail). Its turn about that line comes from
/// `side`, or else it keeps the one it had.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RagdollBone {
    /// The bone's name in Blender.
    pub name: &'static str,
    pub from: usize,
    pub to: usize,
    /// The bone above it in this table (which must come earlier in it), or `None` when
    /// its parent is not driven (the armature's root): such a bone is also moved to
    /// its `from` point.
    pub parent: Option<usize>,
    /// Two points whose line is the bone's own x axis (from the first to the second):
    /// the hips' line for the hips. `None`: the bone keeps its turn about its length.
    pub side: Option<(usize, usize)>,
    /// How far along its y axis its far end is (its length in Blender).
    pub length: f32,
}

impl RagdollBone {
    /// The bone `name` runs from `from` to `to`, `length` long; its parent is not
    /// driven, and it keeps its turn about itself. See [`child_of`](Self::child_of)
    /// and [`side`](Self::side).
    pub const fn new(name: &'static str, from: usize, to: usize, length: f32) -> RagdollBone {
        RagdollBone {
            name,
            from,
            to,
            parent: None,
            side: None,
            length,
        }
    }

    /// The same, under the bone at `parent` in the table.
    pub const fn child_of(mut self, parent: usize) -> RagdollBone {
        self.parent = Some(parent);
        self
    }

    /// The same, its x axis along the line from point `a` to point `b`.
    pub const fn side(mut self, a: usize, b: usize) -> RagdollBone {
        self.side = Some((a, b));
        self
    }
}

/// What a [`Ragdoll`] is made of. Every list may be empty but `points` and `radii`;
/// start from [`RagdollBody::NONE`] and fill in what the body has.
///
/// ```ignore
/// const BODY: RagdollBody = RagdollBody {
///     points: &REST, radii: &RADII, sticks: &STICKS, rigid: 31, least: &LEAST,
///     trunk: &TRUNK, frame: Some(RagdollFrame::new((PELVIS, NECK), (HIP_L, HIP_R))),
///     hinges: &KNEES, bones: &BONES,
/// };
/// commands.entity(knight).insert(Ragdoll::limp(&BODY, speed));
/// ```
#[derive(Clone, Copy, Debug)]
pub struct RagdollBody<'a> {
    /// Where each point is at rest, in the body's own space (a character's: its feet at
    /// the origin).
    pub points: &'a [Vec3],
    /// How big each point is against the level, metres.
    pub radii: &'a [f32],
    /// Pairs of points held at their distance at rest.
    pub sticks: &'a [(usize, usize)],
    /// How many of `sticks` (the first ones) are held exactly; each of the rest only
    /// keeps its points at least its share in `least` of its rest length apart.
    pub rigid: usize,
    /// For each stick after the first `rigid`: its least length as a share of its
    /// length at rest.
    pub least: &'a [f32],
    /// Points held in their rest shape, turned and moved as one piece (a trunk in
    /// armour); needs [`frame`](Self::frame). Empty: none.
    pub trunk: &'a [usize],
    /// The body's up and across, for the trunk and the hinges.
    pub frame: Option<RagdollFrame>,
    /// Joints that bend one way only.
    pub hinges: &'a [RagdollHinge],
    /// The bones the points turn. Empty: a body of points only (a rope).
    pub bones: &'a [RagdollBone],
}

impl RagdollBody<'static> {
    /// No points and nothing else: fill in what the body has.
    pub const NONE: RagdollBody<'static> = RagdollBody {
        points: &[],
        radii: &[],
        sticks: &[],
        rigid: 0,
        least: &[],
        trunk: &[],
        frame: None,
        hinges: &[],
        bones: &[],
    };
}

#[derive(Clone, Copy, Debug, Default)]
struct Stick {
    a: u8,
    b: u8,
    /// The length it is held at, or the least it may be.
    length: f32,
    rigid: bool,
}

#[derive(Clone, Copy, Debug)]
struct Frame {
    up: (u8, u8),
    across: (u8, u8),
    across_too: Option<(u8, u8)>,
}

#[derive(Clone, Copy, Debug)]
struct Hinge {
    joint: [u8; 3],
    /// The bend in the frame's own axes.
    bend: Vec3A,
    /// The frame, or the body's.
    frame: Option<Frame>,
    margin: f32,
}

#[derive(Clone, Copy, Debug)]
struct Bone {
    name: &'static str,
    from: u8,
    to: u8,
    parent: Option<u8>,
    side: Option<(u8, u8)>,
    length: f32,
}

/// Where a point is read from when the body takes the bones' pose: a bone's head or
/// its far end, or (no bone at it) its rest place on the character.
#[derive(Clone, Copy, Debug)]
enum Source {
    Head(u8),
    End(u8),
    Rest,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Found {
    Waiting,
    Bones,
    /// The scene is there and a bone is missing.
    Missing,
    /// The body turns no bones.
    NoBones,
}

/// A body of points and sticks, moved a fixed step at a time: a character gone limp,
/// a rope, a chain. Put it on the entity a character was spawned under (the one with
/// its [`AnimationPlayer`]); a body without bones can go on any entity.
///
/// ```ignore
/// // Going limp from the pose the animation has now, moving as the character was:
/// commands.entity(hero).insert(Ragdoll::limp(&BODY, velocity).in_level(level));
/// ```
///
/// Every frame, while it is limp ([`is_limp`](Self::is_limp)): the points are stepped
/// (at most [`max_steps`](Self::max_steps) of [`step_time`](Self::step_time) each)
/// against the collision of [`level`](Self::level), and the bones are turned to lie
/// between them. When the points have moved slower (smoothed) than
/// [`still_speed`](Self::still_speed) for [`sleep_after`](Self::sleep_after) seconds
/// the body sleeps ([`settled`](Self::settled)): it costs nothing until it is dragged,
/// pulled, or a point is moved.
///
/// Going limp stops the character's [`AnimationPlayer`] (an
/// [`AnimationBlend`](crate::AnimationBlend) the game clears itself). [`stop`](Self::stop)
/// gives the bones back to the animations: play one again.
#[derive(Component, Clone)]
#[component(on_add = enlist)]
pub struct Ragdoll {
    /// Pull on every point, metres a second squared: 20 down (a little more than
    /// Earth's, which looks floaty on a body this small).
    pub gravity: Vec3,
    /// Of a point's speed, what is kept each step in the air: 0.995.
    pub air_keep: f32,
    /// Of a point's speed along a surface it hits, what is kept (friction): 0.55.
    pub slide_keep: f32,
    /// Of a point's speed, what is kept the step after it touched the level: 0.7.
    pub touch_keep: f32,
    /// A point touching the level that would move along it less than this in a step
    /// (metres) stays put along it: 0.004 (0.2 m/s at 50 steps a second). It lets a
    /// body lying on steps come to rest; 0 turns it off.
    pub grip: f32,
    /// Rounds over the sticks a step: 6. More hold the sticks better and cost more.
    pub rounds: u8,
    /// Seconds a step stands for: 0.02 (a PAL frame).
    pub step_time: f32,
    /// The most steps a frame (a slow frame catches up no further): 2.
    pub max_steps: u8,
    /// A dragged point goes this share of the way to where it is dragged, a step: 0.35.
    pub drag_pull: f32,
    /// A body pulled into a pose goes this share of the way, a step: 0.25.
    pub pull_share: f32,
    /// Slower than this counts as still: 0.1 metres a second, the fastest point's speed
    /// smoothed over about ten steps (so one jolt does not count, nor a slow creep
    /// keep it awake).
    pub still_speed: f32,
    /// Seconds still before it sleeps: 1.
    pub sleep_after: f32,
    /// Of a point's speed, the share kept each step on top of the others while the body
    /// is nearly still (slower than three times `still_speed`): 0.8.
    pub settle_keep: f32,
    /// How far from the line a point may be for
    /// [`nearest_to_line`](Self::nearest_to_line) to find it, metres: 0.5.
    pub grab_radius: f32,
    /// The loaded level whose collision stops the points. `None`: nothing stops them.
    pub level: Option<SceneId>,

    // The body.
    count: u8,
    rest: [Vec3A; MAX_POINTS],
    radii: [f32; MAX_POINTS],
    sticks: [Stick; MAX_STICKS],
    stick_count: u8,
    trunk: [u8; MAX_TRUNK],
    /// Each trunk point at rest, from the trunk's middle, in the frame's own axes.
    trunk_rest: [Vec3A; MAX_TRUNK],
    trunk_count: u8,
    frame: Option<Frame>,
    hinges: [Hinge; MAX_HINGES],
    hinge_count: u8,
    bones: [Bone; MAX_BONES],
    bone_count: u8,
    sources: [Source; MAX_POINTS],

    // What it is doing.
    on: bool,
    start: Option<Vec3>,
    now: [Vec3A; MAX_POINTS],
    before: [Vec3A; MAX_POINTS],
    pinned: u64,
    touching: u64,
    found: Found,
    entities: [Entity; MAX_BONES],
    /// Each bone's x axis last frame, and whether it is known yet.
    x: [Vec3A; MAX_BONES],
    x_known: bool,
    /// Asleep: each bone as it was last put, and where the parent of one that hangs from
    /// no other bone was. Empty while awake.
    posed: Vec<(Transform, Affine3A)>,
    leftover: f32,
    age: f32,
    still: f32,
    moving: f32,
    /// `moving`, smoothed.
    calm: f32,
    worst: f32,
    pull: Option<[Vec3A; MAX_POINTS]>,
    dragged: Option<(u8, Vec3A)>,
}

/// The directions of a frame, as the three columns of a turn: across, up, and the
/// third at right angles to both.
fn axes(points: &[Vec3A], frame: Frame) -> Mat3A {
    let up =
        direction(points[frame.up.1 as usize] - points[frame.up.0 as usize]).unwrap_or(Vec3A::Y);
    let mut across = points[frame.across.1 as usize] - points[frame.across.0 as usize];
    if let Some((a, b)) = frame.across_too {
        across += points[b as usize] - points[a as usize];
    }
    let across =
        direction(across - up * across.dot(up)).unwrap_or_else(|| up.any_orthonormal_vector());
    Mat3A::from_cols(across, up, across.cross(up))
}

fn small(value: usize, limit: usize, what: &str) -> u8 {
    assert!(
        value < limit,
        "Ragdoll: {what} {value} is out of range (below {limit})"
    );
    value as u8
}

impl Ragdoll {
    /// The most points a body can have (48).
    pub const MAX_POINTS: usize = MAX_POINTS;
    /// The most sticks (96).
    pub const MAX_STICKS: usize = MAX_STICKS;
    /// The most hinges (8).
    pub const MAX_HINGES: usize = MAX_HINGES;
    /// The most trunk points (16).
    pub const MAX_TRUNK: usize = MAX_TRUNK;
    /// The most bones the points turn (24).
    pub const MAX_BONES: usize = MAX_BONES;

    /// A body made from `body`, not limp: its points at rest in its own space, the
    /// bones left to the animations until [`go_limp`](Self::go_limp).
    ///
    /// Panics if the body has more of something than the limits
    /// ([`MAX_POINTS`](Self::MAX_POINTS) and the others), or names a point it does not have: a mistake in the game's data,
    /// found the first time it runs.
    pub fn new(body: &RagdollBody) -> Ragdoll {
        let count = body.points.len();
        assert!(
            count <= MAX_POINTS,
            "Ragdoll: {count} points, at most {MAX_POINTS}"
        );
        assert_eq!(body.radii.len(), count, "Ragdoll: one radius a point");
        assert!(body.sticks.len() <= MAX_STICKS, "Ragdoll: too many sticks");
        assert!(
            body.rigid <= body.sticks.len() && body.least.len() == body.sticks.len() - body.rigid,
            "Ragdoll: one least share for each stick after the rigid ones"
        );
        assert!(
            body.trunk.len() <= MAX_TRUNK,
            "Ragdoll: too many trunk points"
        );
        assert!(body.hinges.len() <= MAX_HINGES, "Ragdoll: too many hinges");
        assert!(body.bones.len() <= MAX_BONES, "Ragdoll: too many bones");
        assert!(
            body.trunk.is_empty() || body.frame.is_some(),
            "Ragdoll: a trunk needs the body's frame"
        );
        let point = |i: usize| small(i, count, "point");
        let frame_of = |f: RagdollFrame| Frame {
            up: (point(f.up.0), point(f.up.1)),
            across: (point(f.across.0), point(f.across.1)),
            across_too: f.across_too.map(|(a, b)| (point(a), point(b))),
        };
        let mut rest = [Vec3A::ZERO; MAX_POINTS];
        let mut radii = [0.0; MAX_POINTS];
        for i in 0..count {
            rest[i] = body.points[i].into();
            radii[i] = body.radii[i].max(0.0);
        }
        let mut sticks = [Stick::default(); MAX_STICKS];
        for (k, &(a, b)) in body.sticks.iter().enumerate() {
            let length = rest[point(a) as usize].distance(rest[point(b) as usize]);
            sticks[k] = Stick {
                a: a as u8,
                b: b as u8,
                length: if k < body.rigid {
                    length
                } else {
                    length * body.least[k - body.rigid]
                },
                rigid: k < body.rigid,
            };
        }
        let frame = body.frame.map(frame_of);
        let rest_axes = frame.map(|f| axes(&rest, f));
        let mut trunk = [0; MAX_TRUNK];
        let mut trunk_rest = [Vec3A::ZERO; MAX_TRUNK];
        if let Some(rest_axes) = rest_axes
            && !body.trunk.is_empty()
        {
            let mut middle = Vec3A::ZERO;
            for (slot, &i) in body.trunk.iter().enumerate() {
                trunk[slot] = point(i);
                middle += rest[i];
            }
            middle /= body.trunk.len() as f32;
            for (slot, &i) in body.trunk.iter().enumerate() {
                trunk_rest[slot] = rest_axes.transpose() * (rest[i] - middle);
            }
        }
        let mut hinges = [Hinge {
            joint: [0; 3],
            bend: Vec3A::ZERO,
            frame: None,
            margin: 0.0,
        }; MAX_HINGES];
        for (slot, h) in body.hinges.iter().enumerate() {
            let own = h.frame.map(frame_of);
            let Some(rest_axes) = own.map(|f| axes(&rest, f)).or(rest_axes) else {
                panic!("Ragdoll: a hinge needs a frame, its own or the body's");
            };
            let bend = direction(Vec3A::from(h.bend)).unwrap_or(Vec3A::Z);
            hinges[slot] = Hinge {
                joint: [point(h.root), point(h.middle), point(h.end)],
                bend: rest_axes.transpose() * bend,
                frame: own,
                margin: h.margin,
            };
        }
        let mut bones = [Bone {
            name: "",
            from: 0,
            to: 0,
            parent: None,
            side: None,
            length: 0.0,
        }; MAX_BONES];
        for (slot, b) in body.bones.iter().enumerate() {
            if let Some(parent) = b.parent {
                assert!(
                    parent < slot,
                    "Ragdoll: bone {:?}: its parent must come before it",
                    b.name
                );
            }
            bones[slot] = Bone {
                name: b.name,
                from: point(b.from),
                to: point(b.to),
                parent: b.parent.map(|p| p as u8),
                side: b.side.map(|(a, c)| (point(a), point(c))),
                length: b.length,
            };
        }
        // Each point from the head of the first bone that starts at it, or else the far
        // end of the last that ends at it, or else its rest place.
        let mut sources = [Source::Rest; MAX_POINTS];
        for (i, source) in sources.iter_mut().enumerate().take(count) {
            if let Some(slot) = body.bones.iter().position(|b| b.from == i) {
                *source = Source::Head(slot as u8);
            } else if let Some(slot) = body.bones.iter().rposition(|b| b.to == i) {
                *source = Source::End(slot as u8);
            }
        }
        Ragdoll {
            gravity: Vec3::new(0.0, -20.0, 0.0),
            air_keep: 0.995,
            slide_keep: 0.55,
            touch_keep: 0.7,
            grip: 0.004,
            rounds: 6,
            step_time: 0.02,
            max_steps: 2,
            drag_pull: 0.35,
            pull_share: 0.25,
            still_speed: 0.1,
            sleep_after: 1.0,
            settle_keep: 0.8,
            grab_radius: 0.5,
            level: None,
            count: count as u8,
            rest,
            radii,
            sticks,
            stick_count: body.sticks.len() as u8,
            trunk,
            trunk_rest,
            trunk_count: body.trunk.len() as u8,
            frame,
            hinges,
            hinge_count: body.hinges.len() as u8,
            bones,
            bone_count: body.bones.len() as u8,
            sources,
            on: false,
            start: None,
            now: rest,
            before: rest,
            pinned: 0,
            touching: 0,
            found: if body.bones.is_empty() {
                Found::NoBones
            } else {
                Found::Waiting
            },
            entities: [Entity::PLACEHOLDER; MAX_BONES],
            x: [Vec3A::X; MAX_BONES],
            x_known: false,
            posed: Vec::new(),
            leftover: 0.0,
            age: 0.0,
            still: 0.0,
            moving: 0.0,
            calm: 0.0,
            worst: 0.0,
            pull: None,
            dragged: None,
        }
    }

    /// A body that goes limp the next time it runs, from the pose its bones have then
    /// (after this frame's animation), every point moving at `speed` (metres a second,
    /// in the world). Points no bone carries start at their rest place on the entity.
    pub fn limp(body: &RagdollBody, speed: Vec3) -> Ragdoll {
        let mut ragdoll = Ragdoll::new(body);
        ragdoll.go_limp(speed);
        ragdoll
    }

    /// A body limp from now, its points at their rest places put at `place` in the
    /// world (a rope hung up, a dummy standing), all at rest.
    pub fn at_rest(body: &RagdollBody, place: Transform) -> Ragdoll {
        let mut ragdoll = Ragdoll::new(body);
        // Neither turned nor scaled: only moved. (Not the matrix: on the console even a
        // number times one can lose its last bit, and a point pinned at 3.4 metres would
        // hang from 3.3999999.)
        let only_moved = place.rotation == Quat::IDENTITY && place.scale == Vec3::ONE;
        let matrix = place.compute_affine();
        for i in 0..ragdoll.count as usize {
            ragdoll.now[i] = if only_moved {
                ragdoll.rest[i] + matrix.translation
            } else {
                matrix.transform_point3a(ragdoll.rest[i])
            };
        }
        ragdoll.before = ragdoll.now;
        ragdoll.on = true;
        ragdoll
    }

    /// The same body, stopped by the collision of the loaded level `level`.
    pub fn in_level(mut self, level: SceneId) -> Ragdoll {
        self.level = Some(level);
        self
    }

    /// Goes limp the next time it runs, from the pose of the bones then (see
    /// [`limp`](Self::limp)).
    pub fn go_limp(&mut self, speed: Vec3) {
        self.start = Some(speed);
    }

    /// Stops: the bones are left to the animations again, as the points left them.
    pub fn stop(&mut self) {
        self.on = false;
        self.start = None;
        self.pull = None;
        self.dragged = None;
    }

    /// Whether it is moving the bones (limp, or asked to go limp).
    pub fn is_limp(&self) -> bool {
        self.on || self.start.is_some()
    }

    /// Whether every bone it names was found in the character's scene: `None` until the
    /// scene is there (and for a body without bones, `Some(true)`).
    pub fn bones_found(&self) -> Option<bool> {
        match self.found {
            Found::Waiting => None,
            Found::Bones | Found::NoBones => Some(true),
            Found::Missing => Some(false),
        }
    }

    /// Where the points are now, in the world, in the body's order.
    pub fn points(&self) -> &[Vec3A] {
        &self.now[..self.count as usize]
    }

    /// Where point `i` is now.
    pub fn point(&self, i: usize) -> Vec3 {
        self.points()[i].into()
    }

    /// Point `i`, to move: moved this way, it keeps the move as speed (a push). Wakes
    /// the body.
    pub fn point_mut(&mut self, i: usize) -> &mut Vec3A {
        self.still = 0.0;
        &mut self.now[..self.count as usize][i]
    }

    /// Puts point `i` at `at`, at rest there (no speed from the move). Wakes the body.
    pub fn set_point(&mut self, i: usize, at: Vec3) {
        self.still = 0.0;
        self.now[..self.count as usize][i] = at.into();
        self.before[i] = at.into();
    }

    /// Moves the whole body by `by`, keeping its speed (back on the map after a fall).
    pub fn move_by(&mut self, by: Vec3) {
        let by = Vec3A::from(by);
        for i in 0..self.count as usize {
            self.now[i] += by;
            self.before[i] += by;
        }
        self.still = 0.0;
    }

    /// Holds point `i` where it is (the top of a rope), or lets it go again. A pinned
    /// point is not moved by gravity, the sticks or the level; move it with
    /// [`set_point`](Self::set_point).
    pub fn pin(&mut self, i: usize, pinned: bool) {
        assert!(i < self.count as usize);
        if pinned {
            self.pinned |= 1 << i;
        } else {
            self.pinned &= !(1 << i);
        }
        self.still = 0.0;
    }

    /// Whether point `i` is pinned.
    pub fn is_pinned(&self, i: usize) -> bool {
        self.pinned & (1 << i) != 0
    }

    /// Whether point `i` touched the level in the last step.
    pub fn touching(&self, i: usize) -> bool {
        self.touching & (1 << i) != 0
    }

    /// Whether it has lain still long enough to sleep (and is not stepped).
    pub fn settled(&self) -> bool {
        self.still > self.sleep_after
    }

    /// Seconds it has been still (0 while it moves).
    pub fn still(&self) -> f32 {
        self.still
    }

    /// Seconds since it went limp.
    pub fn age(&self) -> f32 {
        self.age
    }

    /// How fast the fastest point moved in the last step, metres a second.
    pub fn speed(&self) -> f32 {
        self.moving
    }

    /// The largest error of a rigid stick after the last step, metres.
    pub fn stretch(&self) -> f32 {
        self.worst
    }

    /// The point nearest the line from `from` along `direction` (length 1), within
    /// `reach` along it and [`grab_radius`](Self::grab_radius) of it: which point, and
    /// how far along the line it is.
    pub fn nearest_to_line(&self, from: Vec3, direction: Vec3, reach: f32) -> Option<(usize, f32)> {
        let (from, direction) = (Vec3A::from(from), Vec3A::from(direction));
        let mut best: Option<(usize, f32, f32)> = None;
        let radius2 = self.grab_radius * self.grab_radius;
        for (i, &point) in self.points().iter().enumerate() {
            let along = (point - from).dot(direction);
            if !(0.0..=reach).contains(&along) {
                continue;
            }
            let off = (from + direction * along).distance_squared(point);
            if off < radius2 && best.is_none_or(|(_, _, o)| off < o) {
                best = Some((i, along, off));
            }
        }
        best.map(|(i, along, _)| (i, along))
    }

    /// Drags point `i` towards `to` (in the world) until [`let_go`](Self::let_go):
    /// each step it goes [`drag_pull`](Self::drag_pull) of the way there. Call it again
    /// each frame to move `to`.
    pub fn drag(&mut self, i: usize, to: Vec3) {
        assert!(i < self.count as usize);
        self.dragged = Some((i as u8, to.into()));
        self.still = 0.0;
    }

    /// Stops dragging.
    pub fn let_go(&mut self) {
        self.dragged = None;
    }

    /// The point being dragged, and where to.
    pub fn dragged(&self) -> Option<(usize, Vec3)> {
        self.dragged.map(|(i, to)| (i as usize, to.into()))
    }

    /// Pulls every point towards `pose` (one place a point, in the body's own space)
    /// put at `place` in the world: each step [`pull_share`](Self::pull_share) of the
    /// way. While pulled, the trunk is not held in its rest shape. For getting up: pull
    /// into the first frame of the getting-up animation, then [`stop`](Self::stop) and
    /// play it.
    pub fn pull_to(&mut self, pose: &[Vec3], place: Transform) {
        assert_eq!(
            pose.len(),
            self.count as usize,
            "Ragdoll: one place a point"
        );
        let place = place.compute_affine();
        let mut to = [Vec3A::ZERO; MAX_POINTS];
        for (to, &at) in to.iter_mut().zip(pose) {
            *to = place.transform_point3a(at.into());
        }
        self.pull = Some(to);
        self.still = 0.0;
    }

    /// Stops pulling.
    pub fn stop_pulling(&mut self) {
        self.pull = None;
    }

    /// Whether it is being pulled into a pose.
    pub fn pulling(&self) -> bool {
        self.pull.is_some()
    }

    /// Takes the points from the bones' places in the world (one for each bone of the
    /// body, in its order), every point moving at `speed`; a point no bone carries from
    /// its rest place put at `place`. Limp from now. (The job does this itself when it
    /// goes limp; for a game that keeps the bones' places itself.)
    pub fn take_pose(&mut self, bones: &[Affine3A], place: Affine3A, speed: Vec3) {
        for i in 0..self.count as usize {
            self.now[i] = match self.sources[i] {
                Source::Head(slot) if (slot as usize) < bones.len() => {
                    bones[slot as usize].translation
                }
                Source::End(slot) if (slot as usize) < bones.len() => bones[slot as usize]
                    .transform_point3a(Vec3A::new(0.0, self.bones[slot as usize].length, 0.0)),
                _ => place.transform_point3a(self.rest[i]),
            };
        }
        let back = Vec3A::from(speed) * self.step_time;
        for i in 0..self.count as usize {
            self.before[i] = self.now[i] - back;
        }
        if bones.len() >= self.bone_count as usize {
            for (x, bone) in self.x.iter_mut().zip(bones) {
                *x = direction(bone.matrix3.x_axis).unwrap_or(Vec3A::X);
            }
            self.x_known = true;
        }
        self.on = true;
        self.start = None;
        self.age = 0.0;
        self.still = 0.0;
        self.leftover = 0.0;
        self.calm = self.moving.max(self.still_speed * 2.0);
        self.pull = None;
        self.touching = 0;
    }

    /// Moves it on by `seconds`: as many fixed steps as are due (at most
    /// [`max_steps`](Self::max_steps)), none while it sleeps. Returns how many. (The
    /// job calls this; for a game that drives a body itself.)
    pub fn advance(&mut self, seconds: f32, collision: Option<&Collision>) -> u32 {
        if !self.on {
            return 0;
        }
        self.leftover += seconds;
        self.age += seconds;
        if self.dragged.is_some() || self.pull.is_some() {
            self.still = 0.0;
        }
        let asleep = self.settled();
        let mut steps = 0;
        while !asleep && self.leftover >= self.step_time && steps < self.max_steps as u32 {
            self.step(collision);
            self.leftover -= self.step_time;
            steps += 1;
            // Smoothed over about ten steps: one jolt does not wake it, a slow creep
            // does not keep it awake for ever.
            self.calm += (self.moving - self.calm) * 0.1;
            if self.calm < self.still_speed {
                self.still += self.step_time;
            } else {
                self.still = 0.0;
            }
        }
        self.leftover = self.leftover.min(self.step_time);
        steps
    }

    fn weight(&self, i: usize) -> f32 {
        if self.pinned & (1 << i) != 0 {
            0.0
        } else {
            1.0
        }
    }

    /// One step: the points moved by their speed and gravity, pulled and dragged where
    /// asked, stopped by the level, held together by the sticks, the hinges and the
    /// trunk.
    pub fn step(&mut self, collision: Option<&Collision>) {
        let n = self.count as usize;
        let dt = self.step_time;
        let gravity = Vec3A::from(self.gravity) * (dt * dt);
        let start = self.now;
        // Nearly still, the body loses speed faster, so it comes to rest rather than
        // creeping on.
        let settling = if self.calm < self.still_speed * 3.0 {
            self.settle_keep
        } else {
            1.0
        };
        for i in 0..n {
            if self.weight(i) == 0.0 {
                self.before[i] = self.now[i];
                continue;
            }
            let keep = if self.touching(i) {
                self.touch_keep
            } else {
                self.air_keep
            } * settling;
            let speed = (self.now[i] - self.before[i]) * keep;
            self.before[i] = self.now[i];
            self.now[i] += speed + gravity;
            if let Some(pose) = &self.pull {
                self.now[i] = self.now[i].lerp(pose[i], self.pull_share);
                self.before[i] = self.before[i].lerp(self.now[i], 0.5);
            }
        }
        if let Some((i, to)) = self.dragged {
            let i = i as usize;
            self.now[i] = self.now[i].lerp(to, self.drag_pull);
        }
        // A point that moved into the level stops where it first touched it; its speed
        // along the surface is partly kept (friction), across it lost. Where it stopped
        // and the surface's direction are kept as a plane it must stay outside of.
        self.touching = 0;
        let mut planes = [Vec3A::ZERO; MAX_POINTS];
        let mut normals = [Vec3A::ZERO; MAX_POINTS];
        // The level's triangles round the whole body, gathered once for the step's questions.
        let largest = self.radii[..n].iter().fold(0.0f32, |most, &r| most.max(r));
        let mut near =
            collision.map(|level| Near::around(level, &start[..n], &self.now[..n], largest));
        if let Some(near) = &near {
            for i in 0..n {
                if self.weight(i) == 0.0 {
                    continue;
                }
                // (From where it was at the start of the step: a pull moves `before`
                // too, and it must not carry the point through a wall.)
                if let Some(hit) = near.sweep_ball(start[i], self.now[i], self.radii[i]) {
                    self.touching |= 1 << i;
                    let normal = hit.normal;
                    let moved = self.now[i] - self.before[i];
                    let along = moved - normal * moved.dot(normal);
                    let at = hit.centre + normal * 0.001;
                    (planes[i], normals[i]) = (at, normal);
                    if self.pull.is_some() {
                        // Pulled into a pose, the point goes on along what it touched
                        // (over the edge of a step, rather than stopping at its top
                        // each step), with no speed of its own.
                        let (end, plane) = slide(near, at, self.now[i], self.radii[i]);
                        self.now[i] = end;
                        self.before[i] = end;
                        if let Some(plane) = plane {
                            (planes[i], normals[i]) = plane;
                        }
                    } else {
                        self.now[i] = at;
                        self.before[i] = at - along * self.slide_keep;
                    }
                }
            }
        }
        // The sticks, the hinges and the trunk, several rounds, each round ending with
        // the points that touched the level put back outside their planes: the body
        // fits itself round the level as it goes, rather than being pushed out at the
        // end against its sticks.
        let free = self.now;
        for _ in 0..self.rounds {
            self.round(&planes, &normals);
        }
        // Whatever the sticks pushed into the level elsewhere comes back out: each
        // point's move by the sticks is swept through the level and slides along what
        // it touches (so a hand pulled across the edge of a step goes up its face and
        // over, rather than holding its forearm stretched round the corner), then it is
        // pushed out of any wall it still overlaps.
        if let (Some(level), Some(near)) = (collision, &mut near) {
            if !near.covers(&free[..n], &self.now[..n], largest) {
                *near = Near::around(level, &free[..n], &self.now[..n], largest);
            }
            for i in 0..n {
                if self.weight(i) == 0.0 {
                    continue;
                }
                let radius = self.radii[i];
                let (to, plane) = slide(near, free[i], self.now[i], radius);
                if let Some(plane) = plane {
                    self.touching |= 1 << i;
                    (planes[i], normals[i]) = plane;
                }
                self.now[i] = to;
                let out = near.push_out(self.now[i], radius);
                if out != self.now[i] {
                    self.touching |= 1 << i;
                    let moved = self.now[i] - self.before[i];
                    let normal = direction(out - self.now[i]).unwrap_or(Vec3A::ZERO);
                    let along = moved - normal * moved.dot(normal);
                    self.now[i] = out;
                    self.before[i] = out - along * self.slide_keep;
                    (planes[i], normals[i]) = (out, normal);
                }
            }
            // Grip: a point that touches the level and moved along it less than `grip`
            // this step stays where it was along it (it may still move away from the
            // surface). Without it a body leaning on a step creeps, pushed a little
            // each step by its trunk and the walls, and never sleeps.
            let grip2 = if self.pull.is_some() {
                0.0
            } else {
                self.grip * self.grip
            };
            for (i, &normal) in normals.iter().enumerate().take(n) {
                if self.touching & (1 << i) == 0 || normal == Vec3A::ZERO {
                    continue;
                }
                let moved = self.now[i] - start[i];
                let along = moved - normal * moved.dot(normal);
                if along.length_squared() < grip2 {
                    self.now[i] -= along;
                    let speed = self.now[i] - self.before[i];
                    self.before[i] = self.now[i] - normal * speed.dot(normal);
                }
            }
            // A last round, so that the sticks have the last word, outside every plane
            // found this step.
            self.round(&planes, &normals);
        }
        let mut fastest = 0.0f32;
        for i in 0..n {
            fastest = fastest.max(self.now[i].distance_squared(start[i]));
        }
        self.moving = sqrt(fastest) / dt;
        let mut worst = 0.0f32;
        for stick in &self.sticks[..self.stick_count as usize] {
            if stick.rigid {
                let length =
                    sqrt(self.now[stick.a as usize].distance_squared(self.now[stick.b as usize]));
                worst = worst.max((length - stick.length).abs());
            }
        }
        self.worst = worst;
    }

    /// One round of the sticks, the hinges and the trunk; then every point that touched
    /// the level this step is put back outside its plane (`planes[i]` a point of it,
    /// `normals[i]` its direction; zero for a point that touched nothing).
    fn round(&mut self, planes: &[Vec3A; MAX_POINTS], normals: &[Vec3A; MAX_POINTS]) {
        self.keep_sticks();
        self.keep_hinges();
        if self.pull.is_none() {
            self.rigid_trunk();
        }
        if self.touching == 0 {
            return;
        }
        // The trunk is one piece: a trunk point pushed out of its plane moves the whole
        // trunk with it, so the trunk keeps its shape where it lies on the level.
        let in_trunk = self.trunk_mask();
        if self.pull.is_none() && in_trunk & self.touching != 0 {
            for slot in 0..self.trunk_count as usize {
                let i = self.trunk[slot] as usize;
                if self.touching & (1 << i) == 0 || self.weight(i) == 0.0 {
                    continue;
                }
                let into = (self.now[i] - planes[i]).dot(normals[i]);
                if into < 0.0 {
                    let push = normals[i] * into;
                    // (Moved without speed: a push out of the level must not throw it.)
                    for &j in &self.trunk[..self.trunk_count as usize] {
                        self.now[j as usize] -= push;
                        self.before[j as usize] -= push;
                    }
                }
            }
        }
        for i in 0..self.count as usize {
            if in_trunk & (1 << i) != 0 && self.pull.is_none() {
                continue;
            }
            if self.touching & (1 << i) != 0 && self.weight(i) != 0.0 {
                let into = (self.now[i] - planes[i]).dot(normals[i]);
                if into < 0.0 {
                    self.now[i] -= normals[i] * into;
                    self.before[i] -= normals[i] * into;
                }
            }
        }
    }

    /// The trunk's points, one bit each.
    fn trunk_mask(&self) -> u64 {
        let mut mask = 0;
        for &i in &self.trunk[..self.trunk_count as usize] {
            mask |= 1 << i;
        }
        mask
    }

    /// One round over the sticks. (The dearest loop of a step: with the FPU's operations
    /// by name, see [`ps2_rt::float`].)
    #[optimize(speed)]
    fn keep_sticks(&mut self) {
        use ps2_rt::float::{add, div, mul, sub};
        for stick in &self.sticks[..self.stick_count as usize] {
            let (a, b) = (stick.a as usize, stick.b as usize);
            let (from, to) = (self.now[a], self.now[b]);
            let gap = [sub(to.x, from.x), sub(to.y, from.y), sub(to.z, from.z)];
            let squared = add(
                add(mul(gap[0], gap[0]), mul(gap[1], gap[1])),
                mul(gap[2], gap[2]),
            );
            if squared < 1e-12 || (!stick.rigid && squared >= mul(stick.length, stick.length)) {
                continue;
            }
            let length = sqrt(squared);
            // Half the error each, or all of it to the one that is not pinned.
            let free = [a, b].map(|i| self.pinned & (1 << i) == 0);
            let over = match free {
                [true, true] => add(length, length),
                [false, false] => continue,
                _ => length,
            };
            let share = div(sub(length, stick.length), over);
            let fix = gap.map(|part| mul(part, share));
            if free[0] {
                self.now[a] = Vec3A::new(
                    add(from.x, fix[0]),
                    add(from.y, fix[1]),
                    add(from.z, fix[2]),
                );
            }
            if free[1] {
                self.now[b] = Vec3A::new(sub(to.x, fix[0]), sub(to.y, fix[1]), sub(to.z, fix[2]));
            }
        }
    }

    /// Hinges bend one way: a middle point behind the line from its root to its end
    /// (seen from the side its bend says) is pushed back in front of it.
    fn keep_hinges(&mut self) {
        let body = self.frame.map(|f| axes(&self.now, f));
        for h in 0..self.hinge_count as usize {
            let hinge = self.hinges[h];
            let Some(turn) = hinge.frame.map(|f| axes(&self.now, f)).or(body) else {
                continue;
            };
            let forwards = turn * hinge.bend;
            let [root, middle, end] = hinge.joint.map(usize::from);
            let Some(line) = direction(self.now[end] - self.now[root]) else {
                continue;
            };
            // Where the bend lies nearly along the limb, which side is "ahead" swings
            // wildly with small turns: no push then.
            let across = forwards - line * forwards.dot(line);
            if across.length_squared() < 0.09 {
                continue;
            }
            let ahead = across * (1.0 / sqrt(across.length_squared()));
            // At most 2 cm a round, so a limb far on the wrong side comes round over a
            // few steps rather than being thrown.
            let short = (hinge.margin - (self.now[middle] - self.now[root]).dot(ahead)).min(0.02);
            if short > 0.0 {
                self.now[middle] += ahead * (short * 0.5);
                self.now[root] -= ahead * (short * 0.25);
                self.now[end] -= ahead * (short * 0.25);
            }
        }
    }

    /// The trunk is one piece: its points are put back in their rest shape, turned to
    /// the body's frame as it is now and moved to their middle.
    fn rigid_trunk(&mut self) {
        let (Some(frame), true) = (self.frame, self.trunk_count > 0) else {
            return;
        };
        let trunk = &self.trunk[..self.trunk_count as usize];
        let mut middle = Vec3A::ZERO;
        for &i in trunk {
            middle += self.now[i as usize];
        }
        middle /= trunk.len() as f32;
        let turn = axes(&self.now, frame);
        for (slot, &i) in trunk.iter().enumerate() {
            self.now[i as usize] = middle + turn * self.trunk_rest[slot];
        }
    }

    /// Whether it sleeps with its bones already lying between its points: nothing to do,
    /// and nothing to mark as moved (a body asleep would otherwise have the places of
    /// all that hangs from it worked out again every frame).
    fn lies(&self, places: &Query<(&mut Transform, Option<&ChildOf>)>) -> bool {
        self.settled()
            && !self.posed.is_empty()
            && (self.posed.iter().zip(&self.bones).zip(&self.entities)).all(
                |((&(own, above), bone), &entity)| {
                    places.get(entity).is_ok_and(|(now, _)| *now == own)
                        && (bone.parent.is_some() || above == place_above(entity, places))
                },
            )
    }

    /// Remembers, of a body asleep, how its bones have just been put, and where what
    /// carries them is: see [`Ragdoll::lies`].
    fn note_pose(&mut self, places: &Query<(&mut Transform, Option<&ChildOf>)>) {
        self.posed.clear();
        if !self.settled() {
            return;
        }
        let count = self.bone_count as usize;
        for (bone, &entity) in self.bones[..count].iter().zip(&self.entities) {
            let Ok((own, _)) = places.get(entity) else {
                self.posed.clear();
                return;
            };
            let above = match bone.parent {
                Some(_) => Affine3A::IDENTITY,
                None => place_above(entity, places),
            };
            self.posed.push((*own, above));
        }
    }

    /// Turns the bones to lie between their points.
    fn pose_bones(&mut self, places: &mut Query<(&mut Transform, Option<&ChildOf>)>) {
        let count = self.bone_count as usize;
        if !self.x_known {
            for slot in 0..count {
                let place = world_of(self.entities[slot], places);
                self.x[slot] = direction(place.matrix3.x_axis).unwrap_or(Vec3A::X);
            }
            self.x_known = true;
        }
        let mut turns = [Quat::IDENTITY; MAX_BONES];
        for slot in 0..count {
            let bone = self.bones[slot];
            let entity = self.entities[slot];
            let parent_place = match bone.parent {
                None => Some(place_above(entity, places)),
                Some(_) => None,
            };
            let Some(y) = direction(self.now[bone.to as usize] - self.now[bone.from as usize])
            else {
                // Two points on top of each other: the bone keeps its turn.
                turns[slot] = rotation_of(&world_of(entity, places));
                continue;
            };
            let hint = match bone.side {
                Some((a, b)) => self.now[b as usize] - self.now[a as usize],
                None => self.x[slot],
            };
            let last = self.x[slot];
            let x = direction(hint - y * hint.dot(y))
                .or_else(|| direction(last - y * last.dot(y)))
                .unwrap_or_else(|| y.any_orthonormal_vector());
            self.x[slot] = x;
            let turn = Quat::from_mat3a(&Mat3A::from_cols(x, y, x.cross(y))).normalize();
            turns[slot] = turn;
            let parent_turn = match (bone.parent, parent_place) {
                (Some(parent), _) => turns[parent as usize],
                (None, Some(place)) => rotation_of(&place),
                (None, None) => Quat::IDENTITY,
            };
            if let Ok((mut transform, _)) = places.get_mut(entity) {
                transform.rotation = (parent_turn.inverse() * turn).normalize();
                if let Some(place) = parent_place {
                    transform.translation = place
                        .inverse()
                        .transform_point3a(self.now[bone.from as usize])
                        .into();
                }
            }
        }
    }
}

/// Where the parent of `entity` is in the world; no place at all if it has none.
fn place_above(entity: Entity, places: &Query<(&mut Transform, Option<&ChildOf>)>) -> Affine3A {
    parent_of(entity, places).map_or(Affine3A::IDENTITY, |p| world_of(p, places))
}

/// The first [`Ragdoll`] of a game puts [`drive`] on the plugin's list, after the
/// animations and blends and before feet and hands are placed.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_first::<Ragdoll>(&mut world, jobs::SIMULATE, drive);
}

/// What [`drive`] reads and changes.
type Driving<'w, 's> = (
    Option<Res<'w, Scenes>>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static mut Ragdoll,
            Option<&'static mut AnimationPlayer>,
        ),
    >,
    Query<'w, 's, (&'static mut Transform, Option<&'static ChildOf>)>,
);

/// Every ragdoll, a frame of it: started from the bones when asked, stepped, and its
/// bones turned.
/// A ball moved from `from` towards `to` through the level, sliding along what it
/// touches (up to three surfaces): where it ends, and the last surface it touched (a
/// point on it and its direction).
fn slide(
    near: &Near,
    mut from: Vec3A,
    mut to: Vec3A,
    radius: f32,
) -> (Vec3A, Option<(Vec3A, Vec3A)>) {
    let mut plane = None;
    for _ in 0..3 {
        let Some(hit) = near.sweep_ball(from, to, radius) else {
            break;
        };
        let normal = hit.normal;
        let at = hit.centre + normal * 0.001;
        plane = Some((at, normal));
        let rest = to - at;
        (from, to) = (at, at + rest - normal * rest.dot(normal).min(0.0));
        if (to - from).length_squared() < 1e-10 {
            break;
        }
    }
    (to, plane)
}

fn drive(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32().min(0.05);
    jobs::with::<Driving>(world, state, |(scenes, mut bodies, mut places)| {
        for (entity, mut ragdoll, player) in &mut bodies {
            let ragdoll = &mut *ragdoll;
            if ragdoll.found == Found::Waiting
                && let (Some(scenes), Some(player)) = (scenes.as_deref(), player.as_deref())
                && player.entity(0).is_some()
            {
                ragdoll.found = Found::Bones;
                for slot in 0..ragdoll.bone_count as usize {
                    let name = ragdoll.bones[slot].name;
                    match scenes.entity_named(player, name) {
                        Some(bone) => ragdoll.entities[slot] = bone,
                        None => {
                            ps2_rt::println!("Ragdoll: no bone called {:?}", name);
                            ragdoll.found = Found::Missing;
                        }
                    }
                }
            }
            if let Some(speed) = ragdoll.start {
                if ragdoll.found == Found::Waiting {
                    // (The character's scene is not spawned yet.)
                    continue;
                }
                let place = world_of(entity, &places);
                let mut bones = [Affine3A::IDENTITY; MAX_BONES];
                let count = if ragdoll.found == Found::Bones {
                    for (slot, bone) in bones
                        .iter_mut()
                        .enumerate()
                        .take(ragdoll.bone_count as usize)
                    {
                        *bone = world_of(ragdoll.entities[slot], &places);
                    }
                    ragdoll.bone_count as usize
                } else {
                    0
                };
                ragdoll.take_pose(&bones[..count], place, speed);
                if let Some(mut player) = player {
                    player.stop();
                }
            }
            if !ragdoll.on {
                continue;
            }
            let collision = ragdoll
                .level
                .and_then(|level| scenes.as_deref()?.collision(level));
            ragdoll.advance(seconds, collision);
            if ragdoll.found == Found::Bones && !ragdoll.lies(&places) {
                ragdoll.pose_bones(&mut places);
                ragdoll.note_pose(&places);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    /// A floor 20 m square at y = 0.
    fn ground() -> Collision {
        let quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| [[a, b, c], [a, c, d]];
        let mut triangles: Vec<[Vec3; 3]> = Vec::new();
        triangles.extend(quad(
            Vec3::new(-10.0, 0.0, -10.0),
            Vec3::new(-10.0, 0.0, 10.0),
            Vec3::new(10.0, 0.0, 10.0),
            Vec3::new(10.0, 0.0, -10.0),
        ));
        Collision::from_triangles(triangles)
    }

    const CHAIN: [Vec3; 6] = [
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::new(0.3, 3.0, 0.0),
        Vec3::new(0.6, 3.0, 0.0),
        Vec3::new(0.9, 3.0, 0.0),
        Vec3::new(1.2, 3.0, 0.0),
        Vec3::new(1.5, 3.0, 0.0),
    ];
    const LINKS: [(usize, usize); 5] = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)];
    const CHAIN_BODY: RagdollBody = RagdollBody {
        points: &CHAIN,
        radii: &[0.05; 6],
        sticks: &LINKS,
        rigid: 5,
        ..RagdollBody::NONE
    };

    /// A person of seventeen points (the figure of examples/ragdoll, without its bones),
    /// and a landing 2 m high with four steps down from it.
    mod person {
        use super::*;
        const PELVIS: usize = 0;
        const NECK: usize = 1;
        const HEAD: usize = 2;
        const SHOULDER_L: usize = 3;
        const ELBOW_L: usize = 4;
        const HAND_L: usize = 5;
        const SHOULDER_R: usize = 6;
        const ELBOW_R: usize = 7;
        const HAND_R: usize = 8;
        const HIP_L: usize = 9;
        const KNEE_L: usize = 10;
        const ANKLE_L: usize = 11;
        const TOE_L: usize = 12;
        const HIP_R: usize = 13;
        const KNEE_R: usize = 14;
        const ANKLE_R: usize = 15;
        const TOE_R: usize = 16;
        const POINTS: usize = 17;
        const REST: [Vec3; POINTS] = [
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

        const RADII: [f32; POINTS] = [
            0.14, 0.12, 0.10, 0.07, 0.05, 0.05, 0.07, 0.05, 0.05, 0.08, 0.06, 0.05, 0.04, 0.08,
            0.06, 0.05, 0.04,
        ];
        const STICKS: [(usize, usize); 39] = [
            // the bones
            (PELVIS, NECK),
            (NECK, HEAD),
            (SHOULDER_L, ELBOW_L),
            (ELBOW_L, HAND_L),
            (SHOULDER_R, ELBOW_R),
            (ELBOW_R, HAND_R),
            (HIP_L, KNEE_L),
            (KNEE_L, ANKLE_L),
            (ANKLE_L, TOE_L),
            (HIP_R, KNEE_R),
            (KNEE_R, ANKLE_R),
            (ANKLE_R, TOE_R),
            // the trunk
            (NECK, SHOULDER_L),
            (NECK, SHOULDER_R),
            (SHOULDER_L, SHOULDER_R),
            (PELVIS, SHOULDER_L),
            (PELVIS, SHOULDER_R),
            (PELVIS, HIP_L),
            (PELVIS, HIP_R),
            (HIP_L, HIP_R),
            (NECK, HIP_L),
            (NECK, HIP_R),
            (SHOULDER_L, HIP_L),
            (SHOULDER_R, HIP_R),
            (SHOULDER_L, HIP_R),
            (SHOULDER_R, HIP_L),
            // the head
            (HEAD, SHOULDER_L),
            (HEAD, SHOULDER_R),
            (HEAD, PELVIS),
            // least lengths: feet at their angle, elbows and knees not folded flat
            (KNEE_L, TOE_L),
            (KNEE_R, TOE_R),
            (SHOULDER_L, HAND_L),
            (SHOULDER_R, HAND_R),
            (HIP_L, ANKLE_L),
            (HIP_R, ANKLE_R),
            // the arms and legs kept off the far side of the trunk
            (SHOULDER_R, ELBOW_L),
            (SHOULDER_L, ELBOW_R),
            (HIP_R, KNEE_L),
            (HIP_L, KNEE_R),
        ];
        const RIGID: usize = 29;
        const LEAST: [f32; STICKS.len() - RIGID] =
            [0.75, 0.75, 0.35, 0.35, 0.35, 0.35, 0.85, 0.85, 0.85, 0.85];
        const TRUNK: [usize; 7] = [PELVIS, NECK, HEAD, SHOULDER_L, SHOULDER_R, HIP_L, HIP_R];
        const HINGES: [RagdollHinge; 4] = [
            RagdollHinge::new(HIP_L, KNEE_L, ANKLE_L, Vec3::Z),
            RagdollHinge::new(HIP_R, KNEE_R, ANKLE_R, Vec3::Z),
            // (At rest the elbows are bent only a little: a smaller margin.)
            RagdollHinge {
                margin: 0.01,
                ..RagdollHinge::new(SHOULDER_L, ELBOW_L, HAND_L, Vec3::NEG_Z)
            },
            RagdollHinge {
                margin: 0.01,
                ..RagdollHinge::new(SHOULDER_R, ELBOW_R, HAND_R, Vec3::NEG_Z)
            },
        ];
        pub const PERSON: RagdollBody = RagdollBody {
            points: &REST,
            radii: &RADII,
            sticks: &STICKS,
            rigid: RIGID,
            least: &LEAST,
            trunk: &TRUNK,
            frame: Some(
                RagdollFrame::new((PELVIS, NECK), (HIP_R, HIP_L))
                    .and_across((SHOULDER_R, SHOULDER_L)),
            ),
            hinges: &HINGES,
            bones: &[],
        };

        pub fn stairs() -> Collision {
            let block = |low: Vec3, high: Vec3| {
                let corner = |i: usize| {
                    Vec3::new(
                        if i & 1 == 0 { low.x } else { high.x },
                        if i & 2 == 0 { low.y } else { high.y },
                        if i & 4 == 0 { low.z } else { high.z },
                    )
                };
                const FACES: [[usize; 4]; 6] = [
                    [1, 3, 7, 5],
                    [0, 4, 6, 2],
                    [2, 6, 7, 3],
                    [0, 1, 5, 4],
                    [4, 5, 7, 6],
                    [0, 2, 3, 1],
                ];
                let mut out = Vec::new();
                for f in FACES {
                    out.push([corner(f[0]), corner(f[1]), corner(f[2])]);
                    out.push([corner(f[0]), corner(f[2]), corner(f[3])]);
                }
                out
            };
            let mut triangles = Vec::new();
            triangles.extend(block(
                Vec3::new(-8.0, -0.5, -6.0),
                Vec3::new(12.0, 0.0, 6.0),
            ));
            triangles.extend(block(Vec3::new(-4.0, 0.0, -2.0), Vec3::new(0.0, 2.0, 2.0)));
            for k in 1..=4 {
                let x = 0.6 * k as f32;
                triangles.extend(block(
                    Vec3::new(x - 0.6, 0.0, -2.0),
                    Vec3::new(x, 2.0 - 0.4 * k as f32, 2.0),
                ));
            }
            Collision::from_triangles(triangles)
        }

        /// What one drop came to.
        pub struct Drop {
            /// Frames until it slept (at most 1000).
            pub frames: u32,
            /// The most a rigid stick was off, as a share of its length: from a second
            /// on, and once it slept.
            pub moving: f32,
            pub resting: f32,
            /// Frames on which a point was more than 1 cm inside the level.
            pub inside: u32,
        }

        fn worst_stick(body: &Ragdoll) -> f32 {
            let mut worst = 0.0f32;
            for &(a, b) in &STICKS[..RIGID] {
                let rest = REST[a].distance(REST[b]);
                worst = worst.max((body.point(a).distance(body.point(b)) - rest).abs() / rest);
            }
            worst
        }

        /// Throws a person off the landing at `speed`, turned `turn` about y.
        pub fn drop(level: &Collision, speed: Vec3, turn: f32) -> Drop {
            let place =
                Transform::from_xyz(-0.5, 2.0, 0.0).with_rotation(Quat::from_rotation_y(turn));
            let mut body = Ragdoll::at_rest(&PERSON, place);
            for i in 0..POINTS {
                let p = body.point(i);
                *body.point_mut(i) = (p + speed * 0.02).into();
            }
            let mut drop = Drop {
                frames: 0,
                moving: 0.0,
                resting: 0.0,
                inside: 0,
            };
            while !body.settled() && drop.frames < 1000 {
                body.advance(0.02, Some(level));
                drop.frames += 1;
                if drop.frames > 50 {
                    drop.moving = drop.moving.max(worst_stick(&body));
                }
                drop.inside +=
                    (0..POINTS).any(|i| level.overlap_ball(body.point(i), RADII[i] - 0.01)) as u32;
            }
            drop.resting = worst_stick(&body);
            drop
        }

        /// The `k`th of a spread of throws: speeds and turns.
        pub fn throw(k: usize) -> (Vec3, f32) {
            let speed = Vec3::new(
                1.0 + (k % 5) as f32 * 0.6,
                (k / 5 % 4) as f32 * 0.5,
                ((k % 3) as f32 - 1.0) * 0.5,
            );
            (speed, (k % 4) as f32 * 1.57 + 1.57)
        }
    }

    #[test]
    fn a_person_thrown_down_steps_comes_to_rest_in_shape() {
        let level = person::stairs();
        for k in [0, 7, 13, 22, 31, 38] {
            let (speed, turn) = person::throw(k);
            let drop = person::drop(&level, speed, turn);
            assert!(
                drop.frames < 800,
                "throw {k}: still moving after {} frames",
                drop.frames
            );
            assert!(
                drop.resting < 0.01,
                "throw {k}: a stick off by {} at rest",
                drop.resting
            );
            assert!(
                drop.inside < 50,
                "throw {k}: {} frames inside the level",
                drop.inside
            );
        }
    }

    /// Forty throws down the steps, for tuning the settings: `cargo test -p bevy_ps2
    /// --release many_throws -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn many_throws() {
        let level = person::stairs();
        let mut drops: Vec<person::Drop> = (0..40)
            .map(|k| {
                let (s, t) = person::throw(k);
                person::drop(&level, s, t)
            })
            .collect();
        let mut frames: Vec<u32> = drops.iter().map(|d| d.frames).collect();
        frames.sort();
        drops.sort_by(|a, b| a.moving.total_cmp(&b.moving));
        let moving = (drops[20].moving, drops[36].moving, drops[39].moving);
        drops.sort_by(|a, b| a.resting.total_cmp(&b.resting));
        let resting = (drops[20].resting, drops[36].resting, drops[39].resting);
        let inside: u32 = drops.iter().map(|d| d.inside).sum();
        std::println!(
            "frames to sleep: median {}, 90th {}, worst {}; sticks off moving: median {:.2} %, \
             90th {:.2} %, worst {:.2} %; at rest: median {:.2} %, 90th {:.2} %, worst {:.2} %; \
             frames inside {inside}",
            frames[20],
            frames[36],
            frames[39],
            moving.0 * 100.0,
            moving.1 * 100.0,
            moving.2 * 100.0,
            resting.0 * 100.0,
            resting.1 * 100.0,
            resting.2 * 100.0
        );
    }

    #[test]
    fn a_chain_pinned_at_one_end_hangs_straight_down() {
        let mut chain = Ragdoll::at_rest(&CHAIN_BODY, Transform::IDENTITY);
        chain.pin(0, true);
        // A hanging chain carries its whole weight on its top link: more rounds hold it
        // better than the six a ragdoll needs.
        chain.rounds = 12;
        for _ in 0..1500 {
            chain.step(None);
        }
        assert_eq!(chain.point(0), CHAIN[0]);
        let end = chain.point(5);
        // 1.5 m of chain below the pin, within 1 %.
        assert!((end - Vec3::new(0.0, 1.5, 0.0)).length() < 0.015, "{end}");
        assert!(chain.stretch() < 0.003, "{}", chain.stretch());
    }

    #[test]
    fn a_free_chain_falls_and_rests_on_the_floor_and_sleeps() {
        let floor = ground();
        let mut chain = Ragdoll::at_rest(&CHAIN_BODY, Transform::IDENTITY);
        let mut frames = 0;
        while !chain.settled() && frames < 500 {
            chain.advance(0.02, Some(&floor));
            frames += 1;
        }
        assert!(chain.settled(), "never settled");
        for p in chain.points() {
            assert!((p.y - 0.05).abs() < 0.01, "{p}");
        }
        // Asleep: no more steps until woken.
        assert_eq!(chain.advance(0.02, Some(&floor)), 0);
        chain.drag(5, Vec3::new(1.5, 2.0, 0.0));
        assert!(chain.advance(0.02, Some(&floor)) > 0);
    }

    #[test]
    fn a_least_length_stick_only_pushes() {
        const POINTS: [Vec3; 2] = [Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0)];
        const BODY: RagdollBody = RagdollBody {
            points: &POINTS,
            radii: &[0.0; 2],
            sticks: &[(0, 1)],
            rigid: 0,
            least: &[0.5],
            ..RagdollBody::NONE
        };
        let mut two = Ragdoll::at_rest(&BODY, Transform::IDENTITY);
        two.gravity = Vec3::ZERO;
        two.set_point(1, Vec3::new(3.0, 0.0, 0.0));
        two.step(None);
        assert_eq!(two.point(1).x, 3.0);
        two.set_point(1, Vec3::new(0.1, 0.0, 0.0));
        two.step(None);
        assert!((two.point(1).x - two.point(0).x - 0.5).abs() < 1e-4);
    }

    #[test]
    fn a_hinge_bends_one_way() {
        // A leg standing on a pelvis-to-neck frame, the knee pushed behind.
        const P: [Vec3; 6] = [
            Vec3::new(0.0, 1.0, 0.0),  // pelvis
            Vec3::new(0.0, 1.5, 0.0),  // neck
            Vec3::new(-0.1, 1.0, 0.0), // hip L
            Vec3::new(0.1, 1.0, 0.0),  // hip R
            Vec3::new(0.1, 0.5, 0.0),  // knee R
            Vec3::new(0.1, 0.0, 0.0),  // ankle R
        ];
        const BODY: RagdollBody = RagdollBody {
            points: &P,
            radii: &[0.0; 6],
            sticks: &[
                (0, 1),
                (2, 3),
                (0, 2),
                (0, 3),
                (1, 2),
                (1, 3),
                (3, 4),
                (4, 5),
            ],
            rigid: 8,
            frame: Some(RagdollFrame::new((0, 1), (2, 3))),
            hinges: &[RagdollHinge::new(3, 4, 5, Vec3::Z)],
            ..RagdollBody::NONE
        };
        let mut leg = Ragdoll::at_rest(&BODY, Transform::IDENTITY);
        leg.gravity = Vec3::ZERO;
        leg.set_point(4, Vec3::new(0.1, 0.5, -0.2));
        for _ in 0..20 {
            leg.step(None);
        }
        let (hip, knee, ankle) = (leg.point(3), leg.point(4), leg.point(5));
        let line = (ankle - hip).normalize();
        let off = knee - hip;
        let ahead = off - line * off.dot(line);
        assert!(ahead.z > 0.01, "the knee is behind: {ahead}");
    }

    #[test]
    fn points_come_from_bone_heads_and_ends() {
        const P: [Vec3; 3] = [
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
        ];
        const BONES: [RagdollBone; 2] = [
            RagdollBone::new("A", 0, 1, 1.0),
            RagdollBone::new("B", 1, 2, 1.0).child_of(0),
        ];
        const BODY: RagdollBody = RagdollBody {
            points: &P,
            radii: &[0.1; 3],
            sticks: &[(0, 1), (1, 2)],
            rigid: 2,
            bones: &BONES,
            ..RagdollBody::NONE
        };
        let mut r = Ragdoll::new(&BODY);
        // Both bones lying along +x, B's head where A ends.
        let lying = Affine3A::from_rotation_z(-core::f32::consts::FRAC_PI_2);
        let a = Affine3A::from_translation(Vec3::new(5.0, 0.0, 0.0)) * lying;
        let b = Affine3A::from_translation(Vec3::new(6.0, 0.0, 0.0)) * lying;
        r.take_pose(&[a, b], Affine3A::IDENTITY, Vec3::ZERO);
        assert!((r.point(0) - Vec3::new(5.0, 0.0, 0.0)).length() < 1e-5);
        assert!((r.point(1) - Vec3::new(6.0, 0.0, 0.0)).length() < 1e-5);
        assert!((r.point(2) - Vec3::new(7.0, 0.0, 0.0)).length() < 1e-5);
        assert!(r.is_limp());
    }

    #[test]
    fn nearest_to_line_finds_the_point_in_front() {
        let chain = Ragdoll::at_rest(&CHAIN_BODY, Transform::IDENTITY);
        let found = chain.nearest_to_line(Vec3::new(0.6, 3.1, 5.0), Vec3::NEG_Z, 10.0);
        assert_eq!(found.map(|(i, _)| i), Some(2));
        assert!(
            chain
                .nearest_to_line(Vec3::new(0.6, 5.0, 5.0), Vec3::NEG_Z, 10.0)
                .is_none()
        );
    }
}
