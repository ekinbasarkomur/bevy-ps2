//! Sensors by component: who can see whom, and what ground is under a thing.
//!
//! - [`LineOfSight`]: the entity looks for a target, one entity or anything on some
//!   layers, within a range and a cone, with the level's walls (and colliders, if
//!   asked) in the way. What it finds is written into its [`Seen`], and
//!   [`SightChanged`] is sent when that changes: the message a guard's state machine
//!   waits for;
//! - [`GroundProbe`]: the ground under an entity that is not a
//!   [`Character`](crate::Character), written into its [`Ground`]: the height, the way
//!   the surface faces and how far down it is. For a crate on a slope, a shadow, a
//!   hovering car;
//! - [`sees`]: the question itself, for a game that asks in its own time.
//!
//! ```ignore
//! commands.spawn((
//!     Guard::Patrol,
//!     LineOfSight::of(player).range(12.0).cone(1.0).memory(2.0).every(4),
//!     MoveIntent::default(),
//! ));
//!
//! fn notice(mut changes: MessageReader<SightChanged>, mut guards: Query<&mut Guard>) {
//!     for change in changes.read() {
//!         if let Ok(mut guard) = guards.get_mut(change.viewer) {
//!             *guard = if change.visible { Guard::Chase } else { Guard::Search };
//!         }
//!     }
//! }
//! ```
//!
//! Underneath are [`Collision::segment`] and [`Overlaps::sweep_ball_colliders`],
//! unchanged. The jobs run after the game's `Update` systems and after characters have
//! walked ([`jobs::MOVE`]), so they see this frame's places; the game reads the
//! results in the next frame's `Update`. A game with neither component has none of
//! this code.
//!
//! Every function here is `#[inline]`, as in `hits.rs` and for the same reason.
//!
//! `docs/sight.md` is the guide.
use crate::collide::Overlaps;
use crate::follow::place;
use crate::hits::HitFilter;
use crate::jobs::{self, State};
use crate::level_ref::{WalkOn, collision_for, register_message};
use crate::scene::Collision;
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryState;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use core::f32::consts::PI;
use core::time::Duration;
use ps2_rt::float::{cos, sqrt};

/// A line that ends this close to its target (in metres) has reached it: what it
/// meets in the last few centimetres is the target's own floor or shape.
const TOUCH: f32 = 0.05;

/// How many lines one look at a layer costs at most: the nearest this many candidates
/// in range and in the cone are tried, nearest first.
const TRIES: usize = 4;

/// Whom a [`LineOfSight`] looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SightTarget {
    /// This one entity: the point looked at is its place plus
    /// [`LineOfSight::target_height`]. It needs no collider.
    Entity(Entity),
    /// Anything with a [`Collider`](crate::Collider) that has one of these bits in
    /// its `layers` (triggers too): the nearest that can be seen, and then that one
    /// for as long as it can be. The point looked at is the middle of its shape.
    Layers(u16),
}

/// The entity looks for a target. A few times a second (or every frame) the engine
/// asks: is it within `range`, inside the cone in front, and is the straight line from
/// the eye to it free of the level's walls? The answer is in the entity's [`Seen`],
/// which is added with this component, and a [`SightChanged`] is sent when it changes.
/// The entity needs a `Transform`.
///
/// The eye is `eye_height` over the entity's place and looks along its −z, the front
/// of a model from Blender. The level is found as for a
/// [`MoveIntent`](crate::MoveIntent): by itself when there is one, by a [`WalkOn`]
/// otherwise; with no level only range and cone count.
///
/// ```ignore
/// // A guard: sees the player up to 12 m away, 60° to each side of straight ahead,
/// // looks every fourth frame and remembers a lost player for two seconds.
/// commands.spawn((
///     Guard::Patrol,
///     LineOfSight::of(player).range(12.0).cone(60f32.to_radians()).every(4).memory(2.0),
/// ));
///
/// // A turret: all round, any enemy, and crates block its view.
/// commands.spawn((
///     Turret,
///     LineOfSight::of_layers(ENEMY).range(30.0).all_round().blocked_by(CRATE),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_sight)]
pub struct LineOfSight {
    /// Whom to look for.
    pub target: SightTarget,
    /// How far it sees, in metres, from the eye to the point looked at. 20.0 unless
    /// set.
    pub range: f32,
    /// Half the angle of the cone it sees in, in radians, measured from straight
    /// ahead: 1.05 (60°, the default) sees a third of the way round, π (or more) sees
    /// all round.
    pub half_angle: f32,
    /// How high the eye is over the entity's place, in metres. 1.6 unless set.
    pub eye_height: f32,
    /// For [`SightTarget::Entity`]: how high over the target's place the point looked
    /// at is. 1.0 unless set: the chest of a character whose place is its feet, so a
    /// low wall hides it only when it is really low behind it.
    pub target_height: f32,
    /// Looks once in this many frames. 1 unless set: every frame. With 4, each viewer
    /// looks every fourth frame, and they take turns: forty guards cast ten lines a
    /// frame, not forty every fourth. (When viewers come and go the turns are dealt
    /// again, and one may wait a few frames longer once.)
    pub every: u8,
    /// How long a target that is no longer seen is still remembered, in seconds. 0
    /// unless set. While it is remembered [`Seen::target`] stays, with the place it
    /// was last seen at, and no [`SightChanged`] is sent.
    pub memory: f32,
    /// The layers of the [`Collider`](crate::Collider)s that block the view as walls
    /// do (crates, doors, other guards). 0 unless set: only the level blocks. The
    /// viewer's own collider and the target's never block.
    pub blockers: u16,
}

impl LineOfSight {
    /// Looks for this entity, with the usual range (20 m), cone (60° each side) and
    /// eye (1.6 m up), every frame, with no memory.
    pub const fn of(target: Entity) -> LineOfSight {
        LineOfSight::new(SightTarget::Entity(target))
    }

    /// Looks for anything whose collider is on one of these layers.
    pub const fn of_layers(layers: u16) -> LineOfSight {
        LineOfSight::new(SightTarget::Layers(layers))
    }

    const fn new(target: SightTarget) -> LineOfSight {
        LineOfSight {
            target,
            range: 20.0,
            half_angle: PI / 3.0,
            eye_height: 1.6,
            target_height: 1.0,
            every: 1,
            memory: 0.0,
            blockers: 0,
        }
    }

    /// The same, seeing this far.
    pub const fn range(mut self, metres: f32) -> LineOfSight {
        self.range = metres;
        self
    }

    /// The same, seeing `half_angle` radians to each side of straight ahead.
    pub const fn cone(mut self, half_angle: f32) -> LineOfSight {
        self.half_angle = half_angle;
        self
    }

    /// The same, seeing all round.
    pub const fn all_round(mut self) -> LineOfSight {
        self.half_angle = PI;
        self
    }

    /// The same, with the eye this high and the point looked at on an entity this
    /// high over its place.
    pub const fn heights(mut self, eye: f32, target: f32) -> LineOfSight {
        self.eye_height = eye;
        self.target_height = target;
        self
    }

    /// The same, looking once in this many frames.
    pub const fn every(mut self, frames: u8) -> LineOfSight {
        self.every = frames;
        self
    }

    /// The same, remembering a lost target for this long.
    pub const fn memory(mut self, seconds: f32) -> LineOfSight {
        self.memory = seconds;
        self
    }

    /// The same, with colliders on these layers in the way too.
    pub const fn blocked_by(mut self, layers: u16) -> LineOfSight {
        self.blockers = layers;
        self
    }
}

/// What a [`LineOfSight`] has found. The engine writes it, and only when it is
/// different.
///
/// There are three cases:
/// - **in sight**: `target` is the one seen, `point` and `distance` are from the last
///   look, `seconds_since` is 0 ([`Seen::in_sight`]);
/// - **remembered**: lost, for no longer than the sight's `memory`. `target` stays,
///   `point` is where it was last seen (where a guard runs to), `seconds_since`
///   counts up;
/// - **nothing**: `target` is `None`. `point` and `distance` keep what they last
///   were: the place to go and search.
///
/// ```ignore
/// fn chase(mut guards: Query<(&Guard, &Seen, &Transform, &mut MoveIntent)>) {
///     for (guard, seen, at, mut intent) in &mut guards {
///         if *guard == Guard::Chase {
///             intent.head_for(at.translation, seen.point);
///         }
///     }
/// }
/// ```
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    /// Who is seen or still remembered.
    pub target: Option<Entity>,
    /// The point last seen, in the world.
    pub point: Vec3,
    /// Metres from the eye to `point`, at that look.
    pub distance: f32,
    /// Seconds since the target was last seen: 0 while it is in sight.
    pub seconds_since: f32,
}

impl Seen {
    /// The target was seen at the last look (and is not merely remembered).
    pub fn in_sight(&self) -> bool {
        self.target.is_some() && self.seconds_since == 0.0
    }
}

/// A [`LineOfSight`] has a target it had not, or has given one up: sent when
/// [`Seen::target`] changes, and at no other time.
///
/// `visible` is `true` when `viewer` first sees `target`, and `false` when it has
/// lost it and its `memory` has run out (at once, without a memory); the entity named
/// may be gone by then. A viewer that looks at layers and goes from one target
/// straight to another sends both, the `false` first.
///
/// ```ignore
/// fn alarm(mut changes: MessageReader<SightChanged>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
///     for change in changes.read() {
///         if change.visible {
///             audio.play(sounds.alarm);
///         }
///     }
/// }
/// ```
///
/// The message is made known when the first `LineOfSight` is added. A game whose
/// reading system can run before that (the guards come later, with a level) adds it
/// itself as well: `app.add_message::<SightChanged>()`.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SightChanged {
    /// The entity with the [`LineOfSight`].
    pub viewer: Entity,
    pub target: Entity,
    pub visible: bool,
}

/// Whether an eye at `eye`, looking along `facing` (of length 1), sees `point`: no
/// further than `range`, no more than `half_angle` radians from straight ahead (π or
/// more: all round), and with nothing of `level` (if there is one) on the line between
/// them. Gives the distance when it does.
///
/// What the line meets in its last 5 cm does not count: the point may lie on a floor.
///
/// ```ignore
/// // Can the camera see the pickup? (For a hint arrow, asked when the game likes.)
/// let seen = sees(Some(collision), eye, forwards, pickup, 40.0, 0.6).is_some();
/// ```
pub fn sees(
    level: Option<&Collision>,
    eye: Vec3,
    facing: Vec3,
    point: Vec3,
    range: f32,
    half_angle: f32,
) -> Option<f32> {
    let distance = in_view(eye, facing, point, range, half_angle)?;
    match level.and_then(|level| level.segment(eye, point)) {
        Some(wall) if wall.distance < distance - TOUCH => None,
        _ => Some(distance),
    }
}

/// The part of [`sees`] that costs no line: range and cone.
fn in_view(eye: Vec3, facing: Vec3, point: Vec3, range: f32, half_angle: f32) -> Option<f32> {
    let way = point - eye;
    let squared = way.length_squared();
    if squared > range * range {
        return None;
    }
    let distance = sqrt(squared);
    // (A point at the eye itself is in every cone.)
    if half_angle < PI && way.dot(facing) < cos(half_angle.max(0.0)) * distance {
        return None;
    }
    Some(distance)
}

fn enlist_sight(mut world: DeferredWorld, context: HookContext) {
    jobs::enlist::<LineOfSight>(&mut world, watch);
    register_message::<SightChanged>(&mut world);
    // The answer's place. (From here and not with `#[require]`: that attribute alone
    // made games without a `LineOfSight` 4 KB larger on the web, measured.)
    world
        .commands()
        .entity(context.entity)
        .try_insert_if_new(Seen::default());
}

/// What the sight job keeps between frames.
struct Watch {
    viewers: QueryState<(
        Entity,
        &'static LineOfSight,
        &'static Seen,
        Option<&'static WalkOn>,
    )>,
    /// Frames counted, for `every`.
    frame: u32,
    /// This frame's changes (viewer, what it had, what it has), kept so that nothing
    /// is allocated per frame.
    changes: Vec<(Entity, Option<Entity>, Seen)>,
}

/// The job: every viewer whose turn it is looks, against the world as it is; then
/// what changed is written and told.
fn watch(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    // A stopped clock: nobody looks, and nothing is forgotten.
    if seconds <= 0.0 {
        return;
    }
    let state = state.get_or_insert_with(|| {
        Box::new(Watch {
            viewers: world.query(),
            frame: 0,
            changes: Vec::new(),
        })
    });
    let Some(watch) = state.downcast_mut::<Watch>() else {
        return;
    };
    watch.frame = watch.frame.wrapping_add(1);
    watch.changes.clear();
    for (place, (viewer, sight, seen, walk_on)) in watch.viewers.iter(world).enumerate() {
        // Whose turn it is goes by their order, so the looks of many viewers are
        // spread over the frames.
        let turn = watch.frame.wrapping_add(place as u32) % sight.every.max(1) as u32 == 0;
        let mut now = *seen;
        let found = if turn {
            look(world, viewer, sight, seen.target, walk_on)
        } else {
            None
        };
        if let Some((target, point, distance)) = found {
            now = Seen {
                target: Some(target),
                point,
                distance,
                seconds_since: 0.0,
            };
        } else if now.target.is_some() && (turn || now.seconds_since > 0.0) {
            // Lost at this look, or at one before: remembered for a while.
            now.seconds_since += seconds;
            if now.seconds_since > sight.memory {
                now.target = None;
            }
        }
        if now != *seen {
            watch.changes.push((viewer, seen.target, now));
        }
    }
    for (viewer, before, now) in watch.changes.drain(..) {
        if let Some(mut seen) = world.get_mut::<Seen>(viewer) {
            *seen = now;
        }
        if before == now.target {
            continue;
        }
        for (target, visible) in [(before, false), (now.target, true)] {
            if let Some(target) = target {
                world.write_message(SightChanged {
                    viewer,
                    target,
                    visible,
                });
            }
        }
    }
}

/// One look: whom `viewer` sees, the point seen and how far it is.
fn look(
    world: &World,
    viewer: Entity,
    sight: &LineOfSight,
    known: Option<Entity>,
    walk_on: Option<&WalkOn>,
) -> Option<(Entity, Vec3, f32)> {
    let (at, turn) = place(world, viewer)?;
    let eye = at + Vec3::Y * sight.eye_height;
    let facing = turn * Vec3::NEG_Z;
    let level = collision_for(world, walk_on);
    let overlaps = world.get_resource::<Overlaps>();
    // The line itself: the level, then the colliders that block.
    let clear = |target: Entity, point: Vec3| {
        let distance = sees(level, eye, facing, point, sight.range, sight.half_angle)?;
        if sight.blockers != 0
            && let Some(met) = overlaps?.sweep_ball_colliders(
                eye,
                point,
                0.0,
                HitFilter::mask(sight.blockers).skipping(viewer),
            )
            && met.entity != target
            && met.distance < distance - TOUCH
        {
            return None;
        }
        Some((target, point, distance))
    };
    match sight.target {
        SightTarget::Entity(target) => {
            let (feet, _) = place(world, target)?;
            clear(target, feet + Vec3::Y * sight.target_height)
        }
        SightTarget::Layers(layers) => {
            let solids = &overlaps?.solids;
            // The one it has, for as long as it sees it.
            if let Some(known) = known
                && let Some(solid) = solids
                    .iter()
                    .find(|solid| solid.entity == known && solid.layers & layers != 0)
                && let Some(seen) = clear(known, solid.centre)
            {
                return Some(seen);
            }
            // Then the nearest in range and in the cone, a line for each until one
            // is free.
            let mut beyond = -1.0;
            for _ in 0..TRIES {
                let mut next: Option<(f32, Entity, Vec3)> = None;
                for solid in solids {
                    if solid.layers & layers == 0 || solid.entity == viewer {
                        continue;
                    }
                    let Some(distance) =
                        in_view(eye, facing, solid.centre, sight.range, sight.half_angle)
                    else {
                        continue;
                    };
                    if distance > beyond && next.is_none_or(|(nearest, ..)| distance < nearest) {
                        next = Some((distance, solid.entity, solid.centre));
                    }
                }
                let (distance, target, point) = next?;
                if let Some(seen) = clear(target, point) {
                    return Some(seen);
                }
                beyond = distance;
            }
            None
        }
    }
}

/// The entity asks what ground is under it: each frame a line goes straight down from
/// it into the level, and what it meets is written into the entity's [`Ground`], which
/// is added with this component. The entity needs a `Transform`.
///
/// For what is not a [`Character`](crate::Character) (which finds its own floor): a
/// crate that should lie along a slope, a shadow or a marker put on the ground, a
/// hovering car that keeps its height. The level is found as for a
/// [`MoveIntent`](crate::MoveIntent): by itself when there is one, by a [`WalkOn`]
/// otherwise. Colliders are not ground.
///
/// ```ignore
/// commands.spawn((Crate, GroundProbe::new(5.0), Transform::from_xyz(3.0, 4.0, 0.0)));
///
/// // Drops each crate onto the ground and lays it along the slope.
/// fn settle(mut crates: Query<(&Ground, &mut Transform), (With<Crate>, Changed<Ground>)>) {
///     for (ground, mut at) in &mut crates {
///         if ground.found {
///             at.translation.y = ground.height;
///             at.rotation = Quat::from_rotation_arc(Vec3::Y, ground.normal);
///         }
///     }
/// }
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_ground)]
pub struct GroundProbe {
    /// How far below the entity's place ground is looked for, in metres. 10.0 unless
    /// set.
    pub reach: f32,
    /// The line starts this far above the entity's place, so that something standing
    /// on the ground, or a little way in it, still finds it. 0.5 unless set.
    pub lift: f32,
}

impl Default for GroundProbe {
    fn default() -> GroundProbe {
        GroundProbe::new(10.0)
    }
}

impl GroundProbe {
    /// Looks this far down.
    pub const fn new(reach: f32) -> GroundProbe {
        GroundProbe { reach, lift: 0.5 }
    }

    /// The same, with the line starting this far above the entity's place.
    pub const fn lift(mut self, metres: f32) -> GroundProbe {
        self.lift = metres;
        self
    }
}

/// The ground under an entity with a [`GroundProbe`]. The engine writes it after the
/// game's `Update` systems, and only when it is different, so `Changed<Ground>` is a
/// thing that moved over other ground.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// Whether there is ground within reach. When there is not, the other three keep
    /// what they last were.
    pub found: bool,
    /// The ground's height there: its y in the world.
    pub height: f32,
    /// The way the ground faces, length 1: straight up (+y) on the flat, leaning on
    /// a slope.
    pub normal: Vec3,
    /// How far the entity's place is above the ground, in metres (below zero: it is
    /// in the ground by that much).
    pub distance: f32,
}

impl Default for Ground {
    /// Nothing found yet.
    fn default() -> Ground {
        Ground {
            found: false,
            height: 0.0,
            normal: Vec3::Y,
            distance: 0.0,
        }
    }
}

fn enlist_ground(mut world: DeferredWorld, context: HookContext) {
    jobs::enlist::<GroundProbe>(&mut world, probe);
    // (As for `Seen`: not with `#[require]`.)
    world
        .commands()
        .entity(context.entity)
        .try_insert_if_new(Ground::default());
}

/// What the ground job keeps between frames.
struct Probes {
    probes: QueryState<(
        Entity,
        &'static GroundProbe,
        &'static Ground,
        Option<&'static WalkOn>,
    )>,
    /// This frame's changes, kept so that nothing is allocated per frame.
    changes: Vec<(Entity, Ground)>,
}

/// The job: a line down from each probe; what is different is written.
fn probe(world: &mut World, state: &mut State, _: Duration) {
    let state = state.get_or_insert_with(|| {
        Box::new(Probes {
            probes: world.query(),
            changes: Vec::new(),
        })
    });
    let Some(probes) = state.downcast_mut::<Probes>() else {
        return;
    };
    probes.changes.clear();
    for (entity, probe, ground, walk_on) in probes.probes.iter(world) {
        let Some((at, _)) = place(world, entity) else {
            continue;
        };
        let lift = probe.lift.max(0.0);
        let met = collision_for(world, walk_on)
            .and_then(|level| level.ray(at + Vec3::Y * lift, Vec3::NEG_Y, lift + probe.reach));
        let now = match met {
            Some(met) => Ground {
                found: true,
                height: met.point.y,
                normal: met.normal,
                distance: at.y - met.point.y,
            },
            None => Ground {
                found: false,
                ..*ground
            },
        };
        if now != *ground {
            probes.changes.push((entity, now));
        }
    }
    for (entity, now) in probes.changes.drain(..) {
        if let Some(mut ground) = world.get_mut::<Ground>(entity) {
            *ground = now;
        }
    }
}

/// `app.property::<LineOfSight>("LineOfSight")`: the property's number is a collider
/// layer mask, and the object looks for anything on those layers
/// ([`LineOfSight::of_layers`]). Beside it: `Range` (metres), `Cone` (degrees to each
/// side of straight ahead; 180 is all round), `EyeHeight` (metres), `Memory` (seconds),
/// `Every` (frames) and `Blockers` (a layer mask). Text (a name to look for) gives
/// none here: looking for one named object is the rule below.
impl crate::FromProperty for LineOfSight {
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        Some(LineOfSight::of_layers(value.number()? as u16).with_properties(all))
    }
}

/// `app.property_in_scene::<LineOfSight>("LookFor")`: the property names one object of
/// the same scene, and the object it is on looks for that one ([`LineOfSight::of`]).
/// The same numbers beside it as for the layers: `Range`, `Cone`, `EyeHeight`,
/// `Memory`, `Every`, `Blockers`.
impl crate::FromScene for LineOfSight {
    fn from_scene(
        value: &crate::Value,
        all: &crate::Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(target) = scene.named(value) {
            entity.insert(LineOfSight::of(target).with_properties(all));
        }
    }
}

impl LineOfSight {
    /// The same, with what the companion properties set.
    fn with_properties(self, all: &crate::Properties) -> LineOfSight {
        let mut sight = self;
        let number = |name| all.number(name);
        sight.range = number("Range").unwrap_or(sight.range);
        if let Some(degrees) = number("Cone") {
            sight.half_angle = degrees * (PI / 180.0);
        }
        sight.eye_height = number("EyeHeight").unwrap_or(sight.eye_height);
        sight.memory = number("Memory").unwrap_or(sight.memory);
        sight.every = number("Every").map_or(sight.every, |frames| frames.max(1.0) as u8);
        sight.blockers = number("Blockers").map_or(sight.blockers, |layers| layers as u16);
        sight
    }
}

/// `app.property::<GroundProbe>("GroundProbe")`: the property's number is how far down
/// it looks, in metres; `Lift` beside it how far above the object the line starts.
impl crate::FromProperty for GroundProbe {
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        let probe = GroundProbe::new(value.number()?);
        Some(probe.lift(all.number("Lift").unwrap_or(probe.lift)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collide::{Collider, OverlapEnded, OverlapStarted};
    use crate::levels::Levels;
    use crate::scene::{SceneId, Scenes};
    use alloc::vec;
    use bevy_app::{App, PostUpdate};
    use bevy_ecs::message::Messages;
    use bevy_math::Quat;
    use bevy_transform::components::{GlobalTransform, Transform};

    const WALL: u16 = 2;
    const ENEMY: u16 = 4;

    /// A floor 40 m across at height 0, and a wall 3 m high on the line x = 0 from
    /// z = −2 to z = 2.
    fn level() -> Collision {
        let (a, b, c, d) = (
            Vec3::new(-20.0, 0.0, -20.0),
            Vec3::new(-20.0, 0.0, 20.0),
            Vec3::new(20.0, 0.0, 20.0),
            Vec3::new(20.0, 0.0, -20.0),
        );
        let (e, f, g, h) = (
            Vec3::new(0.0, 0.0, -2.0),
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::new(0.0, 3.0, 2.0),
            Vec3::new(0.0, 3.0, -2.0),
        );
        Collision::from_triangles(vec![[a, b, c], [a, c, d], [e, f, g], [e, g, h]])
    }

    /// The plugin's part, with a clock that moves 20 ms a frame, and the level.
    fn app() -> (App, SceneId) {
        crate::time::install();
        let mut app = App::new();
        app.add_plugins(bevy_time::TimePlugin)
            .insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(20),
            ))
            .init_resource::<jobs::Jobs>()
            .insert_resource(Scenes::default())
            .insert_resource(Levels::default())
            .insert_resource(Overlaps::default())
            .init_resource::<Messages<OverlapStarted>>()
            .init_resource::<Messages<OverlapEnded>>()
            .add_systems(PostUpdate, (jobs::run, jobs::run_late).chain());
        let level = app
            .world_mut()
            .resource_mut::<Scenes>()
            .add_collision(level());
        // The first update has no time in it: the clock starts here.
        app.update();
        (app, level)
    }

    /// The messages of the frames run so far (a message lives two frames).
    #[derive(Resource, Default)]
    struct Told(Vec<SightChanged>);

    fn frames(app: &mut App, count: u32) {
        for _ in 0..count {
            app.update();
            let world = app.world_mut();
            let new: Vec<SightChanged> = world
                .get_resource_mut::<Messages<SightChanged>>()
                .map(|mut messages| messages.drain().collect())
                .unwrap_or_default();
            world
                .get_resource_or_insert_with(Told::default)
                .0
                .extend(new);
        }
    }

    fn seen(app: &App, viewer: Entity) -> Seen {
        *app.world().get::<Seen>(viewer).unwrap()
    }

    /// The messages since this was last asked.
    fn told(app: &mut App) -> Vec<SightChanged> {
        let mut told = app.world_mut().get_resource_or_insert_with(Told::default);
        core::mem::take(&mut told.0)
    }

    /// Moves an entity along the ground; it stays turned as it was.
    fn put(app: &mut App, entity: Entity, x: f32, z: f32) {
        let turn = app.world().get::<Transform>(entity).unwrap().rotation;
        let at = Transform::from_xyz(x, 0.0, z).with_rotation(turn);
        app.world_mut()
            .entity_mut(entity)
            .insert((at, GlobalTransform::from(at)));
    }

    /// Something to be seen, with a ball on `layers` a metre up (its chest).
    fn body(app: &mut App, x: f32, z: f32, layers: u16) -> Entity {
        let at = Transform::from_xyz(x, 0.0, z);
        app.world_mut()
            .spawn((
                at,
                GlobalTransform::from(at),
                Collider::sphere(0.4)
                    .with_offset(Vec3::Y)
                    .with_layers(layers, 0),
            ))
            .id()
    }

    #[test]
    fn the_question_is_range_cone_and_wall() {
        let level = level();
        let eye = Vec3::new(-5.0, 1.6, 0.0);
        let ahead = Vec3::X;
        // Beside the wall: seen, and how far.
        let open = Vec3::new(-1.0, 1.0, 3.0);
        let far = sees(Some(&level), eye, ahead, open, 20.0, 1.0).unwrap();
        assert!((far - (open - eye).length()).abs() < 1e-5);
        // Too far, outside the cone, behind the wall.
        assert!(sees(Some(&level), eye, ahead, open, 4.0, 1.0).is_none());
        assert!(sees(Some(&level), eye, ahead, open, 20.0, 0.5).is_none());
        assert!(sees(Some(&level), eye, Vec3::NEG_X, open, 20.0, 1.0).is_none());
        let hidden = Vec3::new(5.0, 1.0, 0.0);
        assert!(sees(Some(&level), eye, ahead, hidden, 20.0, 1.0).is_none());
        // Without the level nothing is in the way; all round, behind counts.
        assert!(sees(None, eye, ahead, hidden, 20.0, 1.0).is_some());
        assert!(sees(Some(&level), eye, Vec3::NEG_X, open, 20.0, PI).is_some());
        // Over the wall from high enough; and a point on the floor is not hidden by
        // the floor it lies on.
        let tower = Vec3::new(-5.0, 9.0, 0.0);
        assert!(
            sees(
                Some(&level),
                tower,
                ahead,
                Vec3::new(3.0, 1.0, 0.0),
                20.0,
                PI
            )
            .is_some()
        );
        assert!(
            sees(
                Some(&level),
                eye,
                ahead,
                Vec3::new(-1.0, 0.0, 3.0),
                20.0,
                1.0
            )
            .is_some()
        );
    }

    #[test]
    fn a_viewer_sees_in_its_cone_and_tells_each_change_once() {
        let (mut app, _) = app();
        let world = app.world_mut();
        let player = world.spawn(Transform::from_xyz(-10.0, 0.0, 5.0)).id();
        // At x = −5, facing +x.
        let guard = world
            .spawn((
                LineOfSight::of(player).range(8.0).cone(1.0),
                Transform::from_xyz(-5.0, 0.0, 5.0)
                    .with_rotation(Quat::from_rotation_y(-core::f32::consts::FRAC_PI_2)),
            ))
            .id();
        // Behind its back.
        frames(&mut app, 3);
        assert_eq!(seen(&app, guard), Seen::default());
        assert!(told(&mut app).is_empty());
        // In front.
        put(&mut app, player, -1.0, 5.0);
        frames(&mut app, 3);
        let now = seen(&app, guard);
        assert!(now.in_sight() && now.target == Some(player));
        assert_eq!(now.point, Vec3::new(-1.0, 1.0, 5.0));
        assert!((now.distance - (now.point - Vec3::new(-5.0, 1.6, 5.0)).length()).abs() < 1e-5);
        let visible = SightChanged {
            viewer: guard,
            target: player,
            visible: true,
        };
        assert_eq!(told(&mut app), [visible]);
        // Out of range, then behind the wall: lost at once, without a memory.
        put(&mut app, player, 4.0, 5.0);
        frames(&mut app, 2);
        assert!(seen(&app, guard).target.is_none());
        // (It keeps where it last saw it.)
        assert_eq!(seen(&app, guard).point, Vec3::new(-1.0, 1.0, 5.0));
        let lost = SightChanged {
            visible: false,
            ..visible
        };
        assert_eq!(told(&mut app), [lost]);
        put(&mut app, guard, -5.0, 0.0);
        put(&mut app, player, -1.0, 0.0);
        frames(&mut app, 2);
        assert!(seen(&app, guard).in_sight());
        put(&mut app, player, 1.0, 0.0);
        frames(&mut app, 2);
        assert!(seen(&app, guard).target.is_none());
        assert_eq!(told(&mut app), [visible, lost]);
        // The target gone: not seen, and nothing breaks.
        put(&mut app, player, -1.0, 0.0);
        frames(&mut app, 1);
        app.world_mut().despawn(player);
        frames(&mut app, 2);
        assert_eq!(told(&mut app), [visible, lost]);
    }

    #[test]
    fn a_lost_target_is_remembered_for_its_time() {
        let (mut app, _) = app();
        let world = app.world_mut();
        let player = world.spawn(Transform::from_xyz(-1.0, 0.0, 0.0)).id();
        let guard = world
            .spawn((
                LineOfSight::of(player).all_round().memory(0.51),
                Transform::from_xyz(-5.0, 0.0, 0.0),
            ))
            .id();
        frames(&mut app, 2);
        assert_eq!(told(&mut app).len(), 1);
        // Behind the wall.
        put(&mut app, player, 2.0, 0.0);
        frames(&mut app, 1);
        let now = seen(&app, guard);
        assert!(!now.in_sight() && now.target == Some(player));
        assert_eq!(now.point, Vec3::new(-1.0, 1.0, 0.0));
        // Half a second is 25 frames: remembered through them, forgotten on the next.
        frames(&mut app, 24);
        let now = seen(&app, guard);
        assert!(now.target == Some(player) && (now.seconds_since - 0.5).abs() < 1e-4);
        assert!(told(&mut app).is_empty());
        frames(&mut app, 1);
        assert!(seen(&app, guard).target.is_none());
        assert_eq!(told(&mut app).len(), 1);
        // Seen again within the time: no message at all, and the count starts over.
        put(&mut app, player, -1.0, 0.0);
        frames(&mut app, 2);
        put(&mut app, player, 2.0, 0.0);
        frames(&mut app, 10);
        put(&mut app, player, -1.0, 0.0);
        frames(&mut app, 1);
        assert!(seen(&app, guard).in_sight());
        let all = told(&mut app);
        assert!(all.len() == 1 && all[0].visible, "{all:?}");
        // A stopped clock forgets nothing.
        put(&mut app, player, 2.0, 0.0);
        frames(&mut app, 1);
        app.insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
            Duration::ZERO,
        ));
        frames(&mut app, 60);
        assert_eq!(seen(&app, guard).target, Some(player));
    }

    #[test]
    fn looks_are_spread_over_the_frames() {
        let (mut app, _) = app();
        let world = app.world_mut();
        let player = world.spawn(Transform::from_xyz(-1.0, 0.0, 8.0)).id();
        let guards: Vec<Entity> = (0..8)
            .map(|n| {
                world
                    .spawn((
                        LineOfSight::of(player).all_round().every(4),
                        Transform::from_xyz(-10.0, 0.0, n as f32),
                    ))
                    .id()
            })
            .collect();
        // The player moves every frame, so a look is a new `point`.
        let mut looks = [0u32; 8];
        let mut busiest = 0;
        for frame in 0..40 {
            put(&mut app, player, -1.0, 8.0 + frame as f32 * 0.01);
            let before: Vec<Seen> = guards.iter().map(|&guard| seen(&app, guard)).collect();
            frames(&mut app, 1);
            let mut this_frame = 0;
            for (n, &guard) in guards.iter().enumerate() {
                if seen(&app, guard).point != before[n].point {
                    looks[n] += 1;
                    this_frame += 1;
                }
            }
            busiest = busiest.max(this_frame);
        }
        // Each looked every fourth frame, and two of the eight in each frame.
        assert_eq!(looks, [10; 8]);
        assert_eq!(busiest, 2);
    }

    #[test]
    fn layers_choose_targets_and_blockers() {
        let (mut app, _) = app();
        // A turret at x = −8 that looks for enemies all round; crates block.
        let turret = app
            .world_mut()
            .spawn((
                LineOfSight::of_layers(ENEMY).all_round().blocked_by(WALL),
                Transform::from_xyz(-8.0, 0.0, 8.0),
            ))
            .id();
        let near = body(&mut app, -4.0, 8.0, ENEMY);
        let far = body(&mut app, -8.0, 14.0, ENEMY);
        body(&mut app, -8.0, 9.0, 1);
        frames(&mut app, 2);
        // The nearest enemy; what is on another layer is not looked at.
        let now = seen(&app, turret);
        assert_eq!(now.target, Some(near));
        assert_eq!(now.point, Vec3::new(-4.0, 1.0, 8.0));
        // A crate in the way of the near one: the far one is taken, with both
        // messages, the loss first.
        told(&mut app);
        let crate_ = app
            .world_mut()
            .spawn((
                Transform::from_xyz(-6.0, 1.0, 8.0),
                GlobalTransform::from_xyz(-6.0, 1.0, 8.0),
                Collider::cuboid(Vec3::splat(1.0)).with_layers(WALL, 0),
            ))
            .id();
        frames(&mut app, 2);
        assert_eq!(seen(&app, turret).target, Some(far));
        let all = told(&mut app);
        assert_eq!(all.len(), 2);
        assert!(all[0].target == near && !all[0].visible);
        assert!(all[1].target == far && all[1].visible);
        // The crate gone: it keeps the one it has, though the other is nearer.
        app.world_mut().despawn(crate_);
        frames(&mut app, 2);
        assert_eq!(seen(&app, turret).target, Some(far));
        assert!(told(&mut app).is_empty());
        // The level's wall hides too: behind it, nothing is left to see.
        put(&mut app, turret, -4.0, 0.0);
        put(&mut app, far, 4.0, 0.0);
        put(&mut app, near, 5.0, 0.0);
        frames(&mut app, 2);
        assert!(seen(&app, turret).target.is_none());
        // A target's own collider on a blocking layer does not hide it.
        let both = body(&mut app, -4.0, 6.0, ENEMY | WALL);
        frames(&mut app, 2);
        assert_eq!(seen(&app, turret).target, Some(both));
    }

    #[test]
    fn a_probe_finds_the_ground_under_it() {
        let (mut app, level) = app();
        // A slope that rises 1 m for each metre of x, over the floor's place.
        let (a, b, c, d) = (
            Vec3::new(0.0, 0.0, -5.0),
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::new(10.0, 10.0, 5.0),
            Vec3::new(10.0, 10.0, -5.0),
        );
        app.world_mut()
            .resource_mut::<Scenes>()
            .set_collision(level, Collision::from_triangles(vec![[a, b, c], [a, c, d]]));
        let world = app.world_mut();
        let on_slope = world
            .spawn((GroundProbe::new(5.0), Transform::from_xyz(2.0, 4.0, 0.0)))
            .id();
        let too_high = world
            .spawn((GroundProbe::new(5.0), Transform::from_xyz(2.0, 9.0, 0.0)))
            .id();
        let sunk = world
            .spawn((GroundProbe::default(), Transform::from_xyz(4.0, 3.8, 0.0)))
            .id();
        let beside = world
            .spawn((GroundProbe::default(), Transform::from_xyz(-3.0, 1.0, 0.0)))
            .id();
        frames(&mut app, 1);
        let ground = |app: &App, entity: Entity| *app.world().get::<Ground>(entity).unwrap();
        let found = ground(&app, on_slope);
        let lean = Vec3::new(-1.0, 1.0, 0.0).normalize();
        assert!(found.found && (found.height - 2.0).abs() < 1e-4);
        assert!((found.distance - 2.0).abs() < 1e-4);
        assert!((found.normal - lean).length() < 1e-4, "{found:?}");
        assert_eq!(ground(&app, too_high), Ground::default());
        let found = ground(&app, sunk);
        assert!(found.found && (found.distance + 0.2).abs() < 1e-4);
        assert!(!ground(&app, beside).found);
        // It keeps what it last found when the ground is gone from under it.
        app.world_mut()
            .get_mut::<Transform>(on_slope)
            .unwrap()
            .translation
            .x = -3.0;
        frames(&mut app, 1);
        let lost = ground(&app, on_slope);
        assert!(!lost.found && (lost.height - 2.0).abs() < 1e-4);
    }

    #[test]
    fn each_looks_in_its_own_level() {
        let (mut app, walled) = app();
        let open =
            app.world_mut()
                .resource_mut::<Scenes>()
                .add_collision(Collision::from_triangles(vec![[
                    Vec3::new(-20.0, 0.0, -20.0),
                    Vec3::new(-20.0, 0.0, 20.0),
                    Vec3::new(20.0, 0.0, 0.0),
                ]]));
        let world = app.world_mut();
        let player = world.spawn(Transform::from_xyz(3.0, 0.0, 0.0)).id();
        let mut viewer = |walk_on: Option<WalkOn>| {
            let mut viewer = world.spawn((
                LineOfSight::of(player).all_round(),
                Transform::from_xyz(-3.0, 0.0, 0.0),
            ));
            if let Some(walk_on) = walk_on {
                viewer.insert(walk_on);
            }
            viewer.id()
        };
        let (behind, clear, unsaid) = (
            viewer(Some(WalkOn(walled))),
            viewer(Some(WalkOn(open))),
            viewer(None),
        );
        frames(&mut app, 2);
        assert!(!seen(&app, behind).in_sight());
        assert!(seen(&app, clear).in_sight());
        // Two levels and no word of which: no walls are known, so nothing hides.
        assert!(seen(&app, unsaid).in_sight());
    }

    #[test]
    fn blender_properties_make_a_viewer_and_a_probe() {
        use crate::{FromProperty, Properties, Value};
        use alloc::string::String;
        let all = Properties(alloc::vec![
            (String::from("Range"), Value::Number(12.0)),
            (String::from("Cone"), Value::Number(90.0)),
            (String::from("EyeHeight"), Value::Number(1.2)),
            (String::from("Memory"), Value::Number(2.0)),
            (String::from("Every"), Value::Number(4.0)),
            (String::from("Blockers"), Value::Number(8.0)),
            (String::from("Lift"), Value::Number(0.25)),
        ]);
        let sight = LineOfSight::from_property(&Value::Number(2.0), &all).unwrap();
        assert_eq!(sight.target, SightTarget::Layers(2));
        assert_eq!(
            (sight.range, sight.eye_height, sight.memory),
            (12.0, 1.2, 2.0)
        );
        assert!((sight.half_angle - PI / 2.0).abs() < 1e-6);
        assert_eq!((sight.every, sight.blockers), (4, 8));
        // Alone: the usual viewer of those layers. A name is not looked up.
        let plain = LineOfSight::from_property(&Value::Number(2.0), &Properties::default());
        assert_eq!(plain, Some(LineOfSight::of_layers(2)));
        let name = Value::Text(String::from("Player"));
        assert!(LineOfSight::from_property(&name, &all).is_none());
        let probe = GroundProbe::from_property(&Value::Number(5.0), &all);
        assert_eq!(probe, Some(GroundProbe::new(5.0).lift(0.25)));
        let usual = GroundProbe::from_property(&Value::Number(5.0), &Properties::default());
        assert_eq!(usual, Some(GroundProbe::new(5.0)));
        assert!(GroundProbe::from_property(&name, &all).is_none());
    }

    #[test]
    fn looking_for_one_object_by_its_name() {
        use crate::properties::place_for_test;
        use crate::{Properties, Value};
        use alloc::string::String;
        let mut world = World::new();
        let (guard, player) = (world.spawn_empty().id(), world.spawn_empty().id());
        let all = Properties(alloc::vec![
            (String::from("LookFor"), Value::Text(String::from("Player"))),
            (String::from("Range"), Value::Number(12.0)),
            (String::from("Cone"), Value::Number(90.0)),
        ]);
        place_for_test::<LineOfSight>(&mut world, guard, "LookFor", &all, &[("Player", player)]);
        let sight = world.get::<LineOfSight>(guard).unwrap();
        assert_eq!(sight.target, SightTarget::Entity(player));
        assert_eq!(sight.range, 12.0);
        assert!((sight.half_angle - PI / 2.0).abs() < 1e-6);
        // A number is the other rule's, and a name nobody has gives nothing.
        let other = world.spawn_empty().id();
        place_for_test::<LineOfSight>(&mut world, other, "LookFor", &all, &[]);
        let layers = Properties(alloc::vec![(String::from("LookFor"), Value::Number(2.0))]);
        place_for_test::<LineOfSight>(&mut world, other, "LookFor", &layers, &[("Player", player)]);
        assert!(world.get::<LineOfSight>(other).is_none());
    }
}
