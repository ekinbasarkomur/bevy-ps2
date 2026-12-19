//! Hit queries: what a shot, a thrown ball or a swing meets among the [`Collider`]s, and
//! which entity that is. Beside the level's own questions ([`Collision::ray`],
//! [`Collision::sweep_ball`]), not instead of them:
//!
//! - [`Overlaps::ray_colliders`] and [`Overlaps::sweep_ball_colliders`]: the first
//!   collider a line or a moving ball meets;
//! - [`Overlaps::first_hit`] and [`Overlaps::first_ball_hit`]: the first thing at all,
//!   the level or a collider, and which ([`FirstHit`]);
//! - [`Overlaps::hits_in_ball`] and [`Overlaps::hits_in_capsule`]: every collider in a
//!   ball or along a capsule (a punch, a blade), with [`HitOnce`] to count each target
//!   once a swing;
//! - [`View::aimed_at`]: what is under the middle of the screen.
//!
//! The colliders are where the once-a-frame overlap pass last put them (at the end of
//! the last frame, the same places their `GlobalTransform`s hold during `Update`). The
//! pass keeps them sorted from left to right, so a question only tests those whose x
//! range it crosses. A game that never asks has none of this code.
//!
//! Every function here is `#[inline]`, so that it is compiled only into a game that
//! calls it. Without that, the module's mere presence changed how the rest of the
//! plugin was split up and inlined, and `rally`, which asks none of this, came out
//! 17 KB larger on the web (measured on a Mac, 20 December 2026).
//!
//! `docs/collision.md` is the guide.
//!
//! [`Collider`]: crate::Collider
use crate::camera::View;
use crate::collide::{Hit, Overlaps, Solid};
use crate::scene::Collision;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3, Vec3A};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use ps2_rt::float::sqrt;

/// Which colliders a hit query sees: those with a bit of `mask` in their `layers`, not
/// the entity `skip` (the shooter's own collider), and triggers only when `triggers`
/// is on. [`HitFilter::ALL`] (the default) sees every collider that is not a trigger.
///
/// ```ignore
/// let shot = HitFilter::mask(ENEMY | CRATE).skipping(player);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HitFilter {
    /// The layers seen.
    pub mask: u16,
    /// An entity whose collider is never hit, as if it were not there.
    pub skip: Option<Entity>,
    /// Whether trigger volumes are hit too. Off: a shot passes through a trigger.
    pub triggers: bool,
}

impl HitFilter {
    /// Every layer, no entity skipped, no triggers.
    pub const ALL: HitFilter = HitFilter {
        mask: u16::MAX,
        skip: None,
        triggers: false,
    };

    /// Only the colliders on these layers.
    #[inline]
    pub const fn mask(mask: u16) -> HitFilter {
        HitFilter {
            mask,
            skip: None,
            triggers: false,
        }
    }

    /// The same, not seeing `entity`.
    #[inline]
    pub const fn skipping(mut self, entity: Entity) -> HitFilter {
        self.skip = Some(entity);
        self
    }

    /// The same, seeing triggers too.
    #[inline]
    pub const fn with_triggers(mut self) -> HitFilter {
        self.triggers = true;
        self
    }

    #[inline]
    fn sees(&self, solid: &Solid) -> bool {
        solid.layers & self.mask != 0
            && self.skip != Some(solid.entity)
            && (self.triggers || !solid.trigger)
    }
}

impl Default for HitFilter {
    #[inline]
    fn default() -> HitFilter {
        HitFilter::ALL
    }
}

/// Where a ray or a moving ball first meets a [`Collider`](crate::Collider), and whose
/// it is.
///
/// The entity was there at the end of the last frame: if the game despawned it since,
/// it is gone, so ask with `Query::get` rather than unwrap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColliderHit {
    pub entity: Entity,
    /// Metres from the start of the ray, or travelled by the ball before it touches.
    /// 0 when the ray starts inside the shape or the ball already overlaps it.
    pub distance: f32,
    /// The point of the collider's surface that is met.
    pub point: Vec3,
    /// The direction the surface faces there, length 1, towards where the ray or the
    /// ball came from.
    pub normal: Vec3,
}

/// The first thing a ray or a moving ball meets: the level, or a collider (which says
/// whose it is). From [`Overlaps::first_hit`], [`Overlaps::first_ball_hit`] and
/// [`View::aimed_at`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FirstHit {
    /// A surface of the level's [`Collision`]. For a ball, `distance` is how far it
    /// travelled and `point` the point of the level it touches.
    Level(Hit),
    Collider(ColliderHit),
}

impl FirstHit {
    /// Metres from the start (see [`Hit::distance`], [`ColliderHit::distance`]).
    #[inline]
    pub fn distance(&self) -> f32 {
        match self {
            FirstHit::Level(hit) => hit.distance,
            FirstHit::Collider(hit) => hit.distance,
        }
    }

    /// The point met.
    #[inline]
    pub fn point(&self) -> Vec3 {
        match self {
            FirstHit::Level(hit) => hit.point,
            FirstHit::Collider(hit) => hit.point,
        }
    }

    /// The direction the surface met faces, length 1.
    #[inline]
    pub fn normal(&self) -> Vec3 {
        match self {
            FirstHit::Level(hit) => hit.normal,
            FirstHit::Collider(hit) => hit.normal,
        }
    }

    /// The entity whose collider was met; `None` for the level.
    #[inline]
    pub fn entity(&self) -> Option<Entity> {
        match self {
            FirstHit::Level(_) => None,
            FirstHit::Collider(hit) => Some(hit.entity),
        }
    }
}

/// Remembers which entities a swing has already hit, so that a blade that stays in a
/// target for several frames counts it once. Keep one on the character (it is a
/// component) or in a resource, and [`reset`](HitOnce::reset) it when a swing begins.
///
/// ```ignore
/// overlaps.hits_in_capsule(hilt, tip, 0.15, HitFilter::mask(ENEMY), &mut found);
/// for &enemy in &found {
///     if swing.first_time(enemy) {
///         // damage it, once this swing
///     }
/// }
/// ```
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct HitOnce {
    hit: Vec<Entity>,
}

impl HitOnce {
    /// `true` the first time an entity is named after a reset, `false` after that.
    #[inline]
    pub fn first_time(&mut self, entity: Entity) -> bool {
        if self.hit.contains(&entity) {
            return false;
        }
        self.hit.push(entity);
        true
    }

    /// Whether this entity has been hit since the last reset.
    #[inline]
    pub fn contains(&self, entity: Entity) -> bool {
        self.hit.contains(&entity)
    }

    /// The entities hit since the last reset, in the order they were first hit.
    #[inline]
    pub fn hit(&self) -> &[Entity] {
        &self.hit
    }

    /// Forgets them all: a new swing. Keeps its memory.
    #[inline]
    pub fn reset(&mut self) {
        self.hit.clear();
    }
}

/// How much work the hit queries have been: running totals since the game began, as
/// [`CollisionStats`](crate::CollisionStats) is for the level. Take two and subtract
/// them ([`HitStats::since`]) for one frame's share. The level's part of
/// [`Overlaps::first_hit`] and the others counts in `CollisionStats`, not here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitStats {
    /// Questions asked.
    pub queries: u32,
    /// Colliders tested exactly (after the quick test of the boxes around them).
    pub shapes: u32,
}

/// The running totals. (Loads and stores: questions are asked from one thread, and the
/// console's processor has no atomic additions.)
static COUNTS: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

#[inline]
fn count(shapes: u32) {
    COUNTS[0].store(COUNTS[0].load(Relaxed).wrapping_add(1), Relaxed);
    COUNTS[1].store(COUNTS[1].load(Relaxed).wrapping_add(shapes), Relaxed);
}

impl HitStats {
    /// The totals so far.
    #[inline]
    pub fn total() -> HitStats {
        HitStats {
            queries: COUNTS[0].load(Relaxed),
            shapes: COUNTS[1].load(Relaxed),
        }
    }

    /// What was counted between `earlier` and these totals.
    #[inline]
    pub fn since(self, earlier: HitStats) -> HitStats {
        HitStats {
            queries: self.queries.wrapping_sub(earlier.queries),
            shapes: self.shapes.wrapping_sub(earlier.shapes),
        }
    }
}

/// A reach without end would make the far point overflow.
const FAR: f32 = 1.0e6;

impl Overlaps {
    /// The first collider a ray meets: from `from` along `direction` (of any length but
    /// zero), no further than `reach` metres. Only colliders `filter` sees count. A ray
    /// that starts inside one meets it at distance 0.
    ///
    /// The level is not looked at: a collider behind a wall is still met. Ask
    /// [`Overlaps::first_hit`] for "whatever is first".
    #[inline]
    pub fn ray_colliders(
        &self,
        from: Vec3,
        direction: Vec3,
        reach: f32,
        filter: HitFilter,
    ) -> Option<ColliderHit> {
        let length = sqrt(direction.length_squared());
        if length <= 0.0 || reach <= 0.0 {
            return None;
        }
        let to = from + direction * (reach.min(FAR) / length);
        self.sweep_ball_colliders(from, to, 0.0, filter)
    }

    /// The first collider a ball of `radius` meets moving in a straight line from
    /// `from` to `to`. The ball's middle at the touch is `from` moved `distance` metres
    /// towards `to`; `point` is where it touches the collider. A ball that already
    /// overlaps one at `from` meets it at distance 0.
    ///
    /// As with [`Overlaps::ray_colliders`] the level is not looked at.
    #[inline]
    pub fn sweep_ball_colliders(
        &self,
        from: Vec3,
        to: Vec3,
        radius: f32,
        filter: HitFilter,
    ) -> Option<ColliderHit> {
        let radius = radius.max(0.0);
        let (from, to) = (Vec3A::from(from), Vec3A::from(to));
        let along = to - from;
        let reach = Vec3A::splat(radius);
        let (low, high) = (from.min(to) - reach, from.max(to) + reach);
        let mut best: Option<(f32, Vec3A, Entity)> = None;
        let mut tested = 0;
        for solid in self.near(low, high, filter) {
            tested += 1;
            if let Some((part, normal)) = swept(solid, from, along, radius)
                && best.is_none_or(|(known, ..)| part < known)
            {
                best = Some((part, normal, solid.entity));
            }
        }
        count(tested);
        let (part, normal, entity) = best?;
        // The normal is the way from the shape to the ball's middle; when that is
        // nothing (a line, or a middle on the surface) the line's own way back.
        let normal = if normal.length_squared() > 1e-12 {
            normal / sqrt(normal.length_squared())
        } else if along.length_squared() > 0.0 {
            -along / sqrt(along.length_squared())
        } else {
            Vec3A::Y
        };
        let centre = from + along * part;
        Some(ColliderHit {
            entity,
            distance: part * sqrt(along.length_squared()),
            point: (centre - normal * radius).into(),
            normal: normal.into(),
        })
    }

    /// The first thing a ray meets, the level's `level` (if there is one) or a collider
    /// that `filter` sees. The collider is asked first, so the level is only searched
    /// as far as it.
    #[inline]
    pub fn first_hit(
        &self,
        level: Option<&Collision>,
        from: Vec3,
        direction: Vec3,
        reach: f32,
        filter: HitFilter,
    ) -> Option<FirstHit> {
        let length = sqrt(direction.length_squared());
        if length <= 0.0 || reach <= 0.0 {
            return None;
        }
        let to = from + direction * (reach.min(FAR) / length);
        self.first_along(level, from, to, 0.0, filter)
    }

    /// The first thing a ball of `radius` moving from `from` to `to` meets: the level
    /// (if there is one) or a collider. See [`Overlaps::sweep_ball_colliders`].
    #[inline]
    pub fn first_ball_hit(
        &self,
        level: Option<&Collision>,
        from: Vec3,
        to: Vec3,
        radius: f32,
        filter: HitFilter,
    ) -> Option<FirstHit> {
        self.first_along(level, from, to, radius.max(0.0), filter)
    }

    #[inline]
    fn first_along(
        &self,
        level: Option<&Collision>,
        from: Vec3,
        to: Vec3,
        radius: f32,
        filter: HitFilter,
    ) -> Option<FirstHit> {
        let collider = self.sweep_ball_colliders(from, to, radius, filter);
        let Some(level) = level else {
            return collider.map(FirstHit::Collider);
        };
        // Only as far as the collider: a shorter line searches fewer of the level's cells.
        let length = sqrt((to - from).length_squared());
        let end = match collider {
            Some(hit) if length > 0.0 => from + (to - from) * (hit.distance / length),
            _ => to,
        };
        let wall = if radius > 0.0 {
            level.sweep_ball(from, end, radius).map(|hit| Hit {
                distance: hit.distance,
                point: hit.point,
                normal: hit.normal,
            })
        } else {
            level.segment(from, end)
        };
        match (wall, collider) {
            // Level first when the two are at the same distance: the collider is in it.
            (Some(wall), Some(hit)) if wall.distance > hit.distance => {
                Some(FirstHit::Collider(hit))
            }
            (Some(wall), _) => Some(FirstHit::Level(wall)),
            (None, hit) => hit.map(FirstHit::Collider),
        }
    }

    /// Puts every collider that `filter` sees and that overlaps a ball of `radius` at
    /// `centre` into `out`, which is emptied first (a punch, an explosion's reach).
    /// Nothing is allocated while `out` has room. Walls are not looked at: ask
    /// [`Collision::segment`] from the centre to each if they should shield.
    #[inline]
    pub fn hits_in_ball(
        &self,
        centre: Vec3,
        radius: f32,
        filter: HitFilter,
        out: &mut Vec<Entity>,
    ) {
        self.hits_in_capsule(centre, centre, radius, filter, out);
    }

    /// Puts every collider that `filter` sees and that overlaps the capsule from `a` to
    /// `b` (a ball of `radius` round every point of the line between them, in any
    /// direction) into `out`, which is emptied first.
    ///
    /// For a blade, `a` is the hilt and `b` the tip. A fast swing moves the tip further
    /// in a frame than the blade is wide: ask a second time with the tip's place last
    /// frame and this frame as `a` and `b`, so nothing between them is missed. For a
    /// swing in front of a character without a blade, a capsule from the chest to a
    /// point an arm's length ahead.
    #[inline]
    pub fn hits_in_capsule(
        &self,
        a: Vec3,
        b: Vec3,
        radius: f32,
        filter: HitFilter,
        out: &mut Vec<Entity>,
    ) {
        out.clear();
        let radius = radius.max(0.0);
        let (a, b) = (Vec3A::from(a), Vec3A::from(b));
        let reach = Vec3A::splat(radius);
        let mut tested = 0;
        for solid in self.near(a.min(b) - reach, a.max(b) + reach, filter) {
            tested += 1;
            if swept(solid, a, b - a, radius).is_some() {
                out.push(solid.entity);
            }
        }
        count(tested);
    }

    /// The colliders `filter` sees whose boxes overlap the box from `low` to `high`.
    #[inline]
    fn near(&self, low: Vec3A, high: Vec3A, filter: HitFilter) -> impl Iterator<Item = &Solid> {
        let (low, high) = (Vec3::from(low), Vec3::from(high));
        // Sorted by their low x: the first that begins past `high.x` ends the search.
        self.solids
            .iter()
            .take_while(move |solid| solid.low.x <= high.x)
            .filter(move |solid| {
                !(solid.low.cmpgt(high).any() || low.cmpgt(solid.high).any()) && filter.sees(solid)
            })
    }
}

impl View {
    /// What is under the middle of the screen, no further than `reach` metres from the
    /// camera: the level (if there is one) or a collider that `filter` sees. For a
    /// crosshair: skip the player's own collider in `filter`.
    ///
    /// The line starts at the camera. A third-person shot is then fired from the gun
    /// towards the point found (or towards the far end, when nothing is there), so that
    /// what is between the gun and the target is not missed.
    #[inline]
    pub fn aimed_at(
        &self,
        overlaps: &Overlaps,
        level: Option<&Collision>,
        reach: f32,
        filter: HitFilter,
    ) -> Option<FirstHit> {
        let (from, direction) = self.screen_to_ray(Vec2::ZERO);
        overlaps.first_hit(level, from, direction, reach, filter)
    }
}

/// Where a ball of `radius` (0: a point) moving from `from` by `along` first touches
/// `solid`: how far along (0..=1), and the direction from the solid to the ball's middle
/// then (of any length; nothing when the middle is on the surface). 0 when it overlaps
/// at the start. With `along` nothing, whether the ball overlaps.
#[optimize(speed)]
#[inline]
fn swept(solid: &Solid, from: Vec3A, along: Vec3A, radius: f32) -> Option<(f32, Vec3A)> {
    let centre = Vec3A::from(solid.centre);
    if solid.radius >= 0.0 {
        let part = ball(from, along, centre, solid.radius + radius)?;
        return Some((part, from + along * part - centre));
    }
    let (low, high) = (Vec3A::from(solid.low), Vec3A::from(solid.high));
    // The box grown by the radius on every side: the slabs between its faces.
    let (grown_low, grown_high) = (low - radius, high + radius);
    let (mut enter, mut leave) = (0.0f32, 1.0f32);
    let mut face = Vec3A::ZERO;
    for axis in 0..3 {
        let (start, go) = (from[axis], along[axis]);
        if go == 0.0 {
            if start < grown_low[axis] || start > grown_high[axis] {
                return None;
            }
            continue;
        }
        let (mut near, mut far) = (
            (grown_low[axis] - start) / go,
            (grown_high[axis] - start) / go,
        );
        if near > far {
            core::mem::swap(&mut near, &mut far);
        }
        if near > enter {
            enter = near;
            face = Vec3A::ZERO;
            face[axis] = -go.signum();
        }
        leave = leave.min(far);
        if enter > leave {
            return None;
        }
    }
    let at = from + along * enter;
    // Past the box on two or three axes at once: near an edge or a corner of the
    // grown box, which is rounded there (Ericson, Real-Time Collision Detection, 5.5.7).
    // The ball then meets the capsules round the edges that meet there.
    let below = at.cmplt(low).bitmask();
    let above = at.cmpgt(high).bitmask();
    let outside = below | above;
    let part = if radius > 0.0 && outside.count_ones() >= 2 {
        let mut corner = low;
        for axis in 0..3 {
            if above & (1 << axis) != 0 {
                corner[axis] = high[axis];
            }
        }
        let mut best: Option<f32> = None;
        for axis in 0..3 {
            // Two axes past: the one edge along the third. Three: the three edges.
            if outside.count_ones() == 2 && outside & (1 << axis) != 0 {
                continue;
            }
            let mut start = corner;
            start[axis] = low[axis];
            if let Some(part) = edge(from, along, start, axis, high[axis] - low[axis], radius)
                && best.is_none_or(|known| part < known)
            {
                best = Some(part);
            }
        }
        best?
    } else {
        enter
    };
    let middle = from + along * part;
    let out = middle - middle.clamp(low, high);
    Some((
        part,
        if out.length_squared() > 1e-12 {
            out
        } else {
            face
        },
    ))
}

/// How far along (0..=1) a point moving from `from` by `along` first comes within
/// `radius` of `centre`; 0 if it starts within.
#[inline]
fn ball(from: Vec3A, along: Vec3A, centre: Vec3A, radius: f32) -> Option<f32> {
    let start = from - centre;
    let outside = start.length_squared() - radius * radius;
    if outside <= 0.0 {
        return Some(0.0);
    }
    let towards = start.dot(along);
    let speed = along.length_squared();
    // Moving away, or not at all.
    if towards >= 0.0 || speed <= 0.0 {
        return None;
    }
    let room = towards * towards - speed * outside;
    if room < 0.0 {
        return None;
    }
    let part = (-towards - sqrt(room)) / speed;
    (part <= 1.0).then_some(part)
}

/// How far along (0..=1) a point moving from `from` by `along` first comes within
/// `radius` of the edge from `start`, `length` metres along the world axis `axis`.
#[inline]
fn edge(
    from: Vec3A,
    along: Vec3A,
    start: Vec3A,
    axis: usize,
    length: f32,
    radius: f32,
) -> Option<f32> {
    let mut end = start;
    end[axis] += length;
    // The two ends, then the round side between them.
    let mut best = ball(from, along, start, radius);
    if let Some(part) = ball(from, along, end, radius)
        && best.is_none_or(|known| part < known)
    {
        best = Some(part);
    }
    // The side, seen along the edge: a circle.
    let mut flat_start = from - start;
    let mut flat_along = along;
    flat_start[axis] = 0.0;
    flat_along[axis] = 0.0;
    let outside = flat_start.length_squared() - radius * radius;
    let side = if outside <= 0.0 {
        Some(0.0)
    } else {
        let towards = flat_start.dot(flat_along);
        let speed = flat_along.length_squared();
        let room = towards * towards - speed * outside;
        (towards < 0.0 && speed > 0.0 && room >= 0.0)
            .then(|| (-towards - sqrt(room)) / speed)
            .filter(|&part| part <= 1.0)
    };
    if let Some(part) = side {
        let there = from[axis] + along[axis] * part;
        if there >= start[axis] && there <= end[axis] && best.is_none_or(|known| part < known) {
            best = Some(part);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collide::{Collider, OverlapEnded, OverlapStarted, overlaps};
    use bevy_ecs::message::Messages;
    use bevy_ecs::schedule::Schedule;
    use bevy_transform::components::GlobalTransform;

    /// A world with colliders put in place by the overlap pass.
    fn world(colliders: &[(Collider, Vec3)]) -> (World, Vec<Entity>) {
        let mut world = World::new();
        world.init_resource::<Overlaps>();
        world.init_resource::<Messages<OverlapStarted>>();
        world.init_resource::<Messages<OverlapEnded>>();
        let entities = colliders
            .iter()
            .map(|&(collider, at)| {
                world
                    .spawn((collider, GlobalTransform::from_translation(at)))
                    .id()
            })
            .collect();
        let mut schedule = Schedule::default();
        schedule.add_systems(overlaps);
        schedule.run(&mut world);
        (world, entities)
    }

    fn near(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn a_ray_finds_the_nearest_collider_and_says_whose() {
        let (world, e) = world(&[
            (Collider::sphere(1.0), Vec3::new(0.0, 0.0, -10.0)),
            (
                Collider::cuboid(Vec3::splat(0.5)),
                Vec3::new(0.0, 0.0, -5.0),
            ),
            (Collider::sphere(1.0), Vec3::new(5.0, 0.0, -3.0)),
        ]);
        let overlaps = world.resource::<Overlaps>();
        let hit = overlaps
            .ray_colliders(Vec3::ZERO, Vec3::NEG_Z * 3.0, 50.0, HitFilter::ALL)
            .unwrap();
        assert_eq!(hit.entity, e[1]);
        assert!((hit.distance - 4.5).abs() < 1e-5, "{hit:?}");
        assert!(near(hit.point, Vec3::new(0.0, 0.0, -4.5)));
        assert!(near(hit.normal, Vec3::Z));
        // Too short to reach it.
        assert!(
            overlaps
                .ray_colliders(Vec3::ZERO, Vec3::NEG_Z, 4.4, HitFilter::ALL)
                .is_none()
        );
        // Sideways to the ball: its near side, facing back along the ray.
        let hit = overlaps
            .ray_colliders(Vec3::new(0.0, 0.0, -3.0), Vec3::X, 50.0, HitFilter::ALL)
            .unwrap();
        assert_eq!(hit.entity, e[2]);
        assert!((hit.distance - 4.0).abs() < 1e-5 && near(hit.normal, Vec3::NEG_X));
    }

    #[test]
    fn layers_the_shooter_and_triggers_are_honoured() {
        const ENEMY: u16 = 2;
        let (world, e) = world(&[
            (Collider::sphere(0.5), Vec3::ZERO),
            (
                Collider::cuboid(Vec3::ONE).as_trigger(),
                Vec3::new(0.0, 0.0, -3.0),
            ),
            (
                Collider::sphere(0.5).with_layers(1, 0),
                Vec3::new(0.0, 0.0, -6.0),
            ),
            (
                Collider::sphere(0.5).with_layers(ENEMY, 0),
                Vec3::new(0.0, 0.0, -9.0),
            ),
        ]);
        let overlaps = world.resource::<Overlaps>();
        let shoot = |filter| overlaps.ray_colliders(Vec3::ZERO, Vec3::NEG_Z, 50.0, filter);
        // From inside the shooter: it is met at once unless skipped.
        assert_eq!(shoot(HitFilter::ALL).unwrap().entity, e[0]);
        assert_eq!(shoot(HitFilter::ALL).unwrap().distance, 0.0);
        let skip = HitFilter::ALL.skipping(e[0]);
        assert_eq!(shoot(skip).unwrap().entity, e[2]);
        assert_eq!(shoot(skip.with_triggers()).unwrap().entity, e[1]);
        assert_eq!(shoot(HitFilter::mask(ENEMY)).unwrap().entity, e[3]);
        assert!(shoot(HitFilter::mask(4)).is_none());
    }

    #[test]
    fn a_ball_meets_a_box_on_its_face_edge_and_corner() {
        let (world, _) = world(&[(Collider::cuboid(Vec3::ONE), Vec3::ZERO)]);
        let overlaps = world.resource::<Overlaps>();
        let sweep = |from: Vec3, to: Vec3| {
            overlaps
                .sweep_ball_colliders(from, to, 0.5, HitFilter::ALL)
                .unwrap()
        };
        // Face: stops half a metre out.
        let hit = sweep(Vec3::new(5.0, 0.0, 0.0), Vec3::new(-5.0, 0.0, 0.0));
        assert!(
            (hit.distance - 3.5).abs() < 1e-5 && near(hit.normal, Vec3::X),
            "{hit:?}"
        );
        assert!(near(hit.point, Vec3::new(1.0, 0.0, 0.0)));
        // Edge: along z past the edge at x = 1, y = 1 by 0.3 on each: the grown box would
        // stop it at x = 1.5, the rounded edge lets it come to where it is 0.5 away.
        let hit = sweep(Vec3::new(5.0, 1.3, 0.0), Vec3::new(-5.0, 1.3, 0.0));
        let x = 1.0 + sqrt(0.25 - 0.09);
        assert!((hit.distance - (5.0 - x)).abs() < 1e-4, "{hit:?}");
        assert!(near(hit.point, Vec3::new(1.0, 1.0, 0.0)));
        // Past the corner's ball altogether: no touch, though the grown box is crossed.
        assert!(
            overlaps
                .sweep_ball_colliders(
                    Vec3::new(5.0, 1.4, 1.4),
                    Vec3::new(-5.0, 1.4, 1.4),
                    0.5,
                    HitFilter::ALL
                )
                .is_none()
        );
        // Corner, straight at it along the diagonal.
        let from = Vec3::splat(4.0);
        let hit = sweep(from, Vec3::ZERO);
        let distance = (from - Vec3::ONE).length() - 0.5;
        assert!((hit.distance - distance).abs() < 1e-4, "{hit:?}");
        assert!(near(hit.point, Vec3::ONE));
        // Already touching: distance 0.
        assert_eq!(sweep(Vec3::new(1.2, 0.0, 0.0), Vec3::ZERO).distance, 0.0);
    }

    #[test]
    fn balls_and_capsules_find_everything_they_overlap_once() {
        let (world, e) = world(&[
            (Collider::sphere(0.5), Vec3::new(1.0, 1.0, -1.5)),
            (
                Collider::cuboid(Vec3::splat(0.5)),
                Vec3::new(-1.2, 1.0, -1.6),
            ),
            (Collider::sphere(0.5), Vec3::new(0.0, 1.0, 3.0)),
            (Collider::cuboid(Vec3::splat(0.5)), Vec3::new(1.7, 1.0, 0.0)),
        ]);
        let overlaps = world.resource::<Overlaps>();
        let mut found = Vec::new();
        overlaps.hits_in_ball(Vec3::new(0.0, 1.0, 0.0), 1.25, HitFilter::ALL, &mut found);
        assert_eq!(found, [e[3]]);
        // A swing in front of the character (facing −z): the two ahead, not the one
        // behind nor the one beside.
        let chest = Vec3::new(0.0, 1.0, 0.0);
        overlaps.hits_in_capsule(
            chest,
            chest + Vec3::NEG_Z * 1.5,
            0.8,
            HitFilter::ALL,
            &mut found,
        );
        found.sort();
        let mut wanted = [e[0], e[1]];
        wanted.sort();
        assert_eq!(found, wanted);
        // Counted once a swing, over several frames.
        let mut swing = HitOnce::default();
        let mut counted = 0;
        for _ in 0..3 {
            counted += found.iter().filter(|&&hit| swing.first_time(hit)).count();
        }
        assert_eq!(counted, 2);
        swing.reset();
        assert!(swing.first_time(e[0]));
    }

    #[test]
    fn the_first_thing_is_the_level_or_a_collider() {
        // A wall across z = −5.
        let wall = Collision::from_triangles(alloc::vec![
            [
                Vec3::new(-5.0, -5.0, -5.0),
                Vec3::new(5.0, -5.0, -5.0),
                Vec3::new(5.0, 5.0, -5.0)
            ],
            [
                Vec3::new(-5.0, -5.0, -5.0),
                Vec3::new(5.0, 5.0, -5.0),
                Vec3::new(-5.0, 5.0, -5.0)
            ],
        ]);
        let (world, e) = world(&[
            (Collider::sphere(0.5), Vec3::new(0.0, 0.0, -3.0)),
            (Collider::sphere(0.5), Vec3::new(2.0, 0.0, -8.0)),
        ]);
        let overlaps = world.resource::<Overlaps>();
        let first = |to: Vec3| {
            overlaps
                .first_hit(Some(&wall), Vec3::ZERO, to, 50.0, HitFilter::ALL)
                .unwrap()
        };
        let target = first(Vec3::NEG_Z);
        assert_eq!(target.entity(), Some(e[0]));
        assert!((target.distance() - 2.5).abs() < 1e-5);
        // Behind the wall: the wall is met first.
        let behind = first(Vec3::new(2.0, 0.0, -8.0));
        assert!(behind.entity().is_none() && near(behind.normal(), Vec3::Z));
        // Without a level the one behind is found.
        let through = overlaps
            .first_hit(
                None,
                Vec3::ZERO,
                Vec3::new(2.0, 0.0, -8.0),
                50.0,
                HitFilter::ALL,
            )
            .unwrap();
        assert_eq!(through.entity(), Some(e[1]));
        // A ball: the wall stops it half a metre out.
        let ball = overlaps
            .first_ball_hit(
                Some(&wall),
                Vec3::new(3.0, 0.0, 0.0),
                Vec3::new(3.0, 0.0, -10.0),
                0.5,
                HitFilter::ALL,
            )
            .unwrap();
        assert!(
            ball.entity().is_none() && (ball.distance() - 4.5).abs() < 1e-4,
            "{ball:?}"
        );
    }

    #[test]
    fn the_middle_of_the_screen_is_aimed_at() {
        use crate::Camera3d;
        use bevy_transform::components::Transform;
        let (world, e) = world(&[(Collider::sphere(0.5), Vec3::new(0.0, 1.0, -10.0))]);
        let overlaps = world.resource::<Overlaps>();
        let eye = Transform::from_xyz(0.0, 1.0, 0.0);
        let view = View::of(Camera3d::default(), eye, Vec2::new(320.0, 224.0), 4.0 / 3.0);
        let aimed = view.aimed_at(overlaps, None, 50.0, HitFilter::ALL).unwrap();
        assert_eq!(aimed.entity(), Some(e[0]));
        assert!((aimed.distance() - 9.5).abs() < 1e-4);
        assert!(view.aimed_at(overlaps, None, 9.0, HitFilter::ALL).is_none());
    }

    #[test]
    fn questions_are_counted() {
        let (world, _) = world(&[
            (Collider::sphere(0.5), Vec3::new(0.0, 0.0, -3.0)),
            (Collider::sphere(0.5), Vec3::new(100.0, 0.0, -3.0)),
        ]);
        let overlaps = world.resource::<Overlaps>();
        let before = HitStats::total();
        overlaps.ray_colliders(Vec3::ZERO, Vec3::NEG_Z, 10.0, HitFilter::ALL);
        let cost = HitStats::total().since(before);
        // The one far to the side is not tested.
        assert_eq!(
            cost,
            HitStats {
                queries: 1,
                shapes: 1
            }
        );
    }
}
