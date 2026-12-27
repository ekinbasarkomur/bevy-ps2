//! Draw distance: what is farther from the camera than a set distance is not drawn.
//!
//! It is still there. Its entity stays spawned, and it goes on moving, animating,
//! colliding and thinking; only its drawing stops, before any of its corners are
//! worked on. This is for speed: a large world costs what is near the camera, not
//! everything that exists.
//!
//! - [`DrawDistance`], a resource: the distance for everything drawn in 3D.
//! - [`DrawWithin`], a component: another distance for one entity and what is under it
//!   (farther for a landmark, nearer for clutter, [`DrawWithin::ALWAYS`] for the
//!   player). Without the resource, only what carries it (or is under what does) is
//!   limited.
//! - [`OutOfDrawRange`], a marker: on what is not drawn for being too far, for the
//!   game to read (`Added<OutOfDrawRange>`, `Without<OutOfDrawRange>`).
//! - [`DrawDistanceStats`], a resource: how much was left out of the last frame.
//!
//! The distance is measured to the nearest point of a mesh's ball (the ball that
//! holds all of its corners), not to its origin: a large mesh the camera stands on is
//! at distance 0 and always drawn. A mesh is drawn whole or not at all, so a large
//! level mesh must be made of pieces for any of it to be left out: the converter cuts
//! one into pieces by the `DrawCell` setting (see `docs/draw-distance.md`).
//!
//! How it gets to the renderer: the same list [`Hidden`](crate::Hidden) uses, which
//! the renderer already looks through. The game's own `Hidden` is not touched: what
//! is too far carries [`OutOfDrawRange`] and nothing else, so coming back into range
//! never shows what the game has hidden, and removing `Hidden` never shows what is too
//! far.
//!
//! A game that uses none of this has none of its code: the two jobs are enlisted from
//! the `on_add` of the resource and of the component (see [`crate::jobs`]), and every
//! function here but the hook and the job it enlists is `#[inline]` (see the top of
//! `hits.rs` for why; the two are compiled once, see `enlist`).
//!
//! `docs/draw-distance.md` is the guide.
use crate::camera::{CameraPriority, View};
use crate::jobs::{self, State};
use crate::render::Display;
use crate::render3d::{Camera3d, Mesh3d, Meshes};
use crate::scene::{Properties, Value};
use crate::skin::Skin;
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::system::{SystemParamItem, SystemState};
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Vec3, Vec3A};
use bevy_transform::components::GlobalTransform;
use core::time::Duration;

/// Where the draw distance is measured from.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum DrawFrom {
    /// The camera the frame is drawn from: the [`Camera3d`] with the highest
    /// [`CameraPriority`], as a blend or shake has placed it this frame.
    #[default]
    Camera,
    /// An entity's place (the player, for a camera that swings far out around it).
    /// The camera while the entity does not exist.
    Entity(Entity),
    /// A point in the world.
    Point(Vec3),
}

/// The draw distance of the whole game: nothing 3D farther than `distance` metres is
/// drawn. Insert it to turn the limit on, change it at any time, remove it to turn the
/// limit off (what carries a [`DrawWithin`] is then still limited).
///
/// ```ignore
/// // Nothing past 60 m; the fog has closed by 55 m, so nothing is seen to appear.
/// commands.insert_resource(DrawDistance::new(60.0));
/// commands.insert_resource(Fog::new(SKY, 30.0, 55.0));
/// ```
///
/// What it covers: every [`Mesh3d`] (skinned ones and the pieces of a level
/// included), every copy of an [`Instances`](crate::Instances) on its own, every
/// [`Billboard`](crate::Billboard), [`BlobShadow`](crate::BlobShadow)s and 3D
/// [`Emitter`](crate::Emitter)s. Not lights: a [`PointLight`](crate::PointLight) out of
/// range goes on lighting what is in range. Not 2D things, which are not in the world.
///
/// Not run on a console yet.
#[derive(Resource, Clone, Copy, Debug)]
#[component(on_add = enlist)]
pub struct DrawDistance {
    /// Metres. Measured to the nearest point of a thing's ball, see [`DrawWithin`].
    pub distance: f32,
    /// How far past the distance a thing goes before it is left out, as a share of the
    /// distance, and how far inside it comes before it is drawn again: with 0.1 and
    /// 60 m, out from 66 m and back in from 54 m. So that a thing right at the distance
    /// does not flicker.
    pub hysteresis: f32,
    /// Where from.
    pub from: DrawFrom,
    /// On: height is ignored, the distance is measured along the ground. For a world
    /// seen from high above, where the camera's own height would use up the distance.
    pub flat: bool,
    /// Each thing is looked at once in this many frames, a different share of them each
    /// frame: with 4, a quarter of the world a frame. 1 looks at everything every frame.
    /// A thing leaves or comes back up to that many frames late; what has just been
    /// spawned is always looked at in its first frame.
    pub every: u8,
    /// What takes the bones' work off skinned meshes that are not drawn, if asked for.
    rest: Option<Rest>,
}

impl DrawDistance {
    /// Nothing farther than `distance` metres from the camera is drawn.
    #[inline]
    pub fn new(distance: f32) -> Self {
        DrawDistance {
            distance,
            hysteresis: 0.1,
            from: DrawFrom::Camera,
            flat: false,
            every: 1,
            rest: None,
        }
    }

    /// Measured from here instead of from the camera.
    #[inline]
    pub fn from(mut self, from: DrawFrom) -> Self {
        self.from = from;
        self
    }

    /// Measured along the ground: height is ignored.
    #[inline]
    pub fn flat(mut self) -> Self {
        self.flat = true;
        self
    }

    /// Each thing is looked at once in `frames` frames.
    #[inline]
    pub fn every(mut self, frames: u8) -> Self {
        self.every = frames;
        self
    }

    /// The share of the distance a thing goes past it before it is left out.
    #[inline]
    pub fn hysteresis(mut self, share: f32) -> Self {
        self.hysteresis = share;
        self
    }

    /// A skinned mesh that is not drawn is not bent to its bones either, which is the
    /// costly part of a figure. Its animation goes on all the same: the bones move, the
    /// [`AnimationPlayer`](crate::AnimationPlayer) keeps its time and sends its events,
    /// and whatever is attached to a bone follows. While it rests the entity has no
    /// [`Skin`] (it is kept aside and put back), so [`Skin::bounds`] cannot be asked;
    /// and it is drawn again one frame after it comes back into range, once it has been
    /// bent. This also holds for skinned meshes left out by a [`DrawWithin`].
    #[inline]
    pub fn resting_skins(mut self) -> Self {
        self.rest = Some(rest_skins);
        self
    }
}

/// On an entity: how far away it is still drawn, instead of the game's
/// [`DrawDistance`]. It holds for the entity and for everything under it that has no
/// `DrawWithin` of its own, so one on the root of a prop or a scene covers its meshes.
///
/// ```ignore
/// commands.spawn((tower, DrawWithin::new(400.0)));      // a landmark
/// commands.spawn((pebble, DrawWithin::new(15.0)));      // clutter
/// commands.entity(player).insert(DrawWithin::ALWAYS);   // never left out
/// ```
///
/// Each mesh is measured by itself, from where the distance is measured from to the
/// nearest point of the ball that holds its corners: 0 inside the ball. So the meshes
/// of one prop may leave one after another, each when it is too far itself. What has
/// no mesh (a [`Billboard`](crate::Billboard), an empty root) is measured to its own
/// place, less `radius`.
///
/// From Blender: the custom property `DrawDistance` (metres; 0 for always) and, beside
/// it, `DrawRadius`. The game registers it once:
/// `app.property::<DrawWithin>("DrawDistance")`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct DrawWithin {
    /// Metres; infinite for always.
    pub distance: f32,
    /// How large the thing is around its place, in metres: taken off the distance
    /// measured. For what has no mesh; a mesh's own ball is counted besides.
    pub radius: f32,
}

impl DrawWithin {
    /// Always drawn, however far: the player, the sky's dome, a mountain on the horizon.
    pub const ALWAYS: DrawWithin = DrawWithin {
        distance: f32::INFINITY,
        radius: 0.0,
    };

    /// Drawn within `distance` metres.
    #[inline]
    pub fn new(distance: f32) -> Self {
        DrawWithin {
            distance,
            radius: 0.0,
        }
    }

    /// With its size around its place.
    #[inline]
    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }
}

impl crate::FromProperty for DrawWithin {
    /// `DrawDistance` = metres; 0 (or less) is always. `DrawRadius` beside it is the
    /// radius. Text makes nothing.
    #[inline]
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let distance = value.number()?;
        let within = if distance > 0.0 {
            DrawWithin::new(distance)
        } else {
            DrawWithin::ALWAYS
        };
        Some(within.with_radius(all.number("DrawRadius").unwrap_or(0.0)))
    }
}

/// On an entity that is not drawn because it is too far away: put on and taken off by
/// the engine. It is on the entity that was measured: each entity with a [`Mesh3d`]
/// or a [`Billboard`](crate::Billboard), and each entity with a [`DrawWithin`] (a
/// root without a mesh carries it by its own place, for the game to read; its meshes
/// carry their own).
///
/// ```ignore
/// // Enemies that nobody sees think a little less.
/// fn think(enemies: Query<&mut Enemy, Without<OutOfDrawRange>>) { .. }
/// fn doze(enemies: Query<&mut Enemy, With<OutOfDrawRange>>) { .. }
/// ```
///
/// `Added<OutOfDrawRange>` finds what has just left, `RemovedComponents<OutOfDrawRange>`
/// what has just come back. Removing it by hand does nothing lasting: it is put back
/// the next time the entity is looked at.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutOfDrawRange;

/// What the draw distance left out of the last frame. A resource the engine inserts the
/// first time a game uses a [`DrawDistance`] or a [`DrawWithin`].
#[derive(Resource, Default)]
pub struct DrawDistanceStats {
    /// Entities with [`OutOfDrawRange`] that have a mesh, or stand for one.
    pub entities: u32,
    /// Copies of [`Instances`](crate::Instances) left out.
    pub copies: u32,
    /// [`Billboard`](crate::Billboard)s left out.
    pub billboards: u32,
    /// [`BlobShadow`](crate::BlobShadow)s left out.
    pub shadows: u32,
    /// 3D [`Emitter`](crate::Emitter)s whose particles were left out.
    pub emitters: u32,
    /// Things measured in the last frame (see [`DrawDistance::every`]).
    pub measured: u32,
    /// Skinned meshes that are resting (see [`DrawDistance::resting_skins`]).
    pub resting: u32,
    /// Frames counted, for the shares of [`DrawDistance::every`].
    frame: u32,
    /// The entities left out, in the order of their numbers.
    list: Vec<Entity>,
    /// What rests skinned meshes, once a game has asked for it, and what it keeps.
    rest: Option<Rest>,
    /// The markers to change this frame (kept to reuse its memory).
    marks: Vec<(Entity, bool)>,
    rest_state: State,
    moving: Vec<Entity>,
}

impl DrawDistanceStats {
    /// The entities not drawn for being too far, in the order of their numbers.
    #[inline]
    pub fn undrawn(&self) -> &[Entity] {
        &self.list
    }
}

/// [`rest_skins`], through a pointer: its code is part of a game only if the game calls
/// [`DrawDistance::resting_skins`].
type Rest = fn(&mut World);

/// The hysteresis of a game with [`DrawWithin`]s and no [`DrawDistance`].
const HYSTERESIS: f32 = 0.1;

/// Whether a thing `gap` metres away is out of a range of `limit` metres, given
/// whether it was: out from a little past the limit, back in from a little inside it.
#[inline]
pub(crate) fn out_of_range(gap: f32, limit: f32, hysteresis: f32, was_out: bool) -> bool {
    if was_out {
        gap >= limit * (1.0 - hysteresis)
    } else {
        gap > limit * (1.0 + hysteresis)
    }
}

/// How far `from` is from a ball: 0 inside it. `flat` ignores height.
#[inline]
pub(crate) fn gap(from: Vec3A, flat: bool, centre: Vec3A, radius: f32) -> f32 {
    let mut apart = centre - from;
    if flat {
        apart.y = 0.0;
    }
    (ps2_rt::float::sqrt(apart.length_squared()) - radius).max(0.0)
}

/// A mesh's ball in the world: its centre, and its radius by the largest of the
/// entity's three scales.
#[inline]
fn ball_in_world(at: &GlobalTransform, (centre, radius): (Vec3, f32)) -> (Vec3A, f32) {
    let place = at.affine();
    let turn = place.matrix3;
    let scale = ps2_rt::float::sqrt(
        turn.x_axis
            .length_squared()
            .max(turn.y_axis.length_squared())
            .max(turn.z_axis.length_squared()),
    );
    (
        place.translation + turn * Vec3A::from(centre),
        radius * scale,
    )
}

/// The first [`DrawDistance`] or [`DrawWithin`] of a game puts the two jobs on the
/// plugin's late list: one before the others, one after them all (but the occluders').
///
/// (Not `#[inline]`, and neither is [`limit`]: the hook is named by two components, and
/// marked so a game had the whole job twice, 33 KiB each.)
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late_first::<OutOfDrawRange>(&mut world, jobs::BEND, clear);
    // (One less than the last rank there is: the occluders' job, `occluders.rs`, runs
    // after this one and reads what it has left out.)
    jobs::enlist_late_first::<DrawDistance>(&mut world, u8::MAX - 1, limit);
}

/// Empties the renderer's list of what is not drawn, before the job of
/// [`Hidden`](crate::Hidden) fills it (in a game without a `Hidden`, nothing else
/// would empty it).
#[inline]
fn clear(world: &mut World, _: &mut State, _: Duration) {
    if let Some(extra) = crate::render::extra(world) {
        extra.hidden.clear();
    }
}

/// Up the tree from an entity to the first [`DrawWithin`]: the entity's own, then its
/// parent's and so on.
type Lookup<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static DrawWithin>,
        Option<&'static ChildOf>,
        Has<OutOfDrawRange>,
        Has<Mesh3d>,
    ),
>;

/// The distance that holds for an entity and the radius to take off: from its own
/// [`DrawWithin`] or the nearest one above it, else the game's. `None`: no limit.
#[inline]
fn limit_of(
    own: Option<&DrawWithin>,
    parent: Option<&ChildOf>,
    lookup: &Lookup,
    game: Option<f32>,
) -> Option<(f32, f32)> {
    let mut within = own.copied();
    let mut above = parent.map(ChildOf::parent);
    while within.is_none() {
        let Some(entity) = above else { break };
        let Ok((found, parent, ..)) = lookup.get(entity) else {
            break;
        };
        within = found.copied();
        above = parent.map(ChildOf::parent);
    }
    match within {
        Some(within) => Some((within.distance, within.radius)),
        None => game.map(|distance| (distance, 0.0)),
    }
    .filter(|(distance, _)| distance.is_finite())
}

/// For a run of copies of one `Instances`: its entity, the distance and radius that
/// hold for it, and its mesh's ball.
type Known = (Entity, Option<(f32, f32)>, (Vec3, f32));

/// What [`limit`] reads. Nothing here is changed through it: the job takes what it
/// changes out of the world first (see [`limit`]), so that it can read the game's
/// meshes beside these.
type Reading<'w, 's> = (
    Option<Res<'w, DrawDistance>>,
    Option<Res<'w, View>>,
    // (Not the renderer's own query for its cameras, nor anybody's plain query for
    // places, nor `Res<Meshes>`: a parameter type used in two places is compiled as one
    // function they share, where it was part of its one user before, and `rally`, which
    // has no draw distance, came out 128 bytes larger for each. See
    // docs/inside/program-size.md, "One piece a crate".)
    Query<
        'w,
        's,
        (
            Entity,
            &'static GlobalTransform,
            Option<&'static CameraPriority>,
        ),
        With<Camera3d>,
    >,
    Query<
        'w,
        's,
        (
            Entity,
            Ref<'static, GlobalTransform>,
            &'static Mesh3d,
            Option<&'static DrawWithin>,
            Option<&'static ChildOf>,
            Has<OutOfDrawRange>,
        ),
    >,
    Query<
        'w,
        's,
        (
            Entity,
            Ref<'static, GlobalTransform>,
            &'static DrawWithin,
            Has<OutOfDrawRange>,
        ),
        Without<Mesh3d>,
    >,
    Lookup<'w, 's>,
    Query<'w, 's, (&'static GlobalTransform, Has<OutOfDrawRange>)>,
);

/// What the job thins: the lists the other late jobs have left for the renderer, taken
/// out of the [`Display`] for the while.
struct Lists {
    objects: Vec<(Mesh3d, GlobalTransform, Entity)>,
    billboards: Vec<crate::billboard::Item>,
    shadows: Vec<crate::render3d::Shadow>,
    batches: Vec<crate::particles::Batch>,
    hidden: Vec<Entity>,
}

/// The job: measures what there is to draw, marks what is too far with
/// [`OutOfDrawRange`], and takes it out of what the renderer is handed this frame.
/// It runs after every other late job, so the lists it thins are complete and the
/// camera is where this frame is drawn from.
fn limit(world: &mut World, state: &mut State, _: Duration) {
    if !world.contains_resource::<DrawDistanceStats>() {
        world.insert_resource(DrawDistanceStats::default());
    }
    // What is changed, out of the world: the renderer's lists and the counts.
    let Some(mut display) = world.get_resource_mut::<Display>() else {
        return;
    };
    let display = display.bypass_change_detection();
    let mut lists = Lists {
        objects: core::mem::take(&mut display.extra.objects),
        billboards: core::mem::take(&mut display.extra.billboards),
        shadows: core::mem::take(&mut display.extra.shadows),
        batches: core::mem::take(&mut display.particles.batches),
        hidden: core::mem::take(&mut display.extra.hidden),
    };
    display.extra.drop_hidden = Some(crate::render3d::drop_hidden);
    let mut stats = match world.get_resource_mut::<DrawDistanceStats>() {
        Some(mut stats) => core::mem::take(stats.bypass_change_detection()),
        None => DrawDistanceStats::default(),
    };
    // The rest is only read, the game's meshes beside it.
    let reading = state.get_or_insert_with(|| Box::new(SystemState::<Reading>::new(world)));
    if let Some(reading) = reading.downcast_mut::<SystemState<Reading>>()
        && let Some(meshes) = world.get_resource::<Meshes>()
        && let Ok(params) = reading.get(world)
    {
        limit_with(params, meshes, &mut stats, &mut lists);
    }
    // The markers that changed. (An entity despawned this frame: nothing.)
    let mut marks = core::mem::take(&mut stats.marks);
    for (entity, out) in marks.drain(..) {
        if let Ok(mut entity) = world.get_entity_mut(entity) {
            if out {
                entity.insert(OutOfDrawRange);
            } else {
                entity.remove::<OutOfDrawRange>();
            }
        }
    }
    stats.marks = marks;
    // And everything back where it was taken from.
    if let Some(mut display) = world.get_resource_mut::<Display>() {
        let display = display.bypass_change_detection();
        display.extra.objects = lists.objects;
        display.extra.billboards = lists.billboards;
        display.extra.shadows = lists.shadows;
        display.particles.batches = lists.batches;
        display.extra.hidden = lists.hidden;
    }
    let rest = stats.rest;
    if let Some(mut kept) = world.get_resource_mut::<DrawDistanceStats>() {
        *kept.bypass_change_detection() = stats;
    }
    if let Some(rest) = rest {
        rest(world);
    }
}

#[inline]
fn limit_with(
    (game, view, cameras, parts, holders, lookup, places): SystemParamItem<Reading>,
    meshes: &Meshes,
    stats: &mut DrawDistanceStats,
    lists: &mut Lists,
) {
    let Some(view) = view else {
        return;
    };
    stats.rest = game.as_ref().and_then(|game| game.rest).or(stats.rest);
    // The camera this frame is drawn from: what the cameras' job has left, or else the
    // one the renderer will pick.
    let eye = view.next.map(|(_, eye)| eye.translation).or_else(|| {
        crate::camera::pick(cameras.iter().map(|(entity, at, priority)| {
            (
                priority.map_or(0, |priority| priority.0),
                entity,
                at.translation(),
            )
        }))
    });
    let Some(eye) = eye else {
        return;
    };
    let from = match game.as_ref().map_or(DrawFrom::Camera, |game| game.from) {
        DrawFrom::Camera => eye,
        DrawFrom::Entity(entity) => places.get(entity).map_or(eye, |(at, _)| at.translation()),
        DrawFrom::Point(point) => point,
    };
    let from = Vec3A::from(from);
    let (wide, hysteresis, flat, every) = match game.as_ref() {
        Some(game) => (
            Some(game.distance),
            game.hysteresis,
            game.flat,
            game.every.max(1) as u32,
        ),
        None => (None, HYSTERESIS, false, 1),
    };
    // A setting that has just changed is felt at once, not a share at a time.
    let all = every == 1 || game.as_ref().is_some_and(|game| game.is_changed());
    let frame = stats.frame;
    stats.frame = frame.wrapping_add(1);
    let turn_of = |entity: Entity| entity.index_u32().wrapping_add(frame).is_multiple_of(every);
    let mut list = core::mem::take(&mut stats.list);
    list.clear();
    let mut measured = 0;

    // Every mesh, by its own ball.
    for (entity, at, part, own, parent, was_out) in &parts {
        let out = if all || at.is_added() || turn_of(entity) {
            measured += 1;
            match limit_of(own, parent, &lookup, wide) {
                Some((limit, radius)) => {
                    let ball = meshes
                        .get(part.mesh)
                        .map_or((Vec3::ZERO, 0.0), |mesh| mesh.ball());
                    let (centre, reach) = ball_in_world(&at, ball);
                    let gap = gap(from, flat, centre, reach + radius);
                    out_of_range(gap, limit, hysteresis, was_out)
                }
                None => false,
            }
        } else {
            was_out
        };
        if out != was_out {
            stats.marks.push((entity, out));
        }
        if out {
            list.push(entity);
        }
    }
    // What has a `DrawWithin` and no mesh, by its own place: a billboard, or a root
    // (which leaves nothing out by itself; the marker is for the game).
    for (entity, at, within, was_out) in &holders {
        let out = if all || at.is_added() || turn_of(entity) {
            measured += 1;
            within.distance.is_finite() && {
                let gap = gap(from, flat, at.affine().translation, within.radius);
                out_of_range(gap, within.distance, hysteresis, was_out)
            }
        } else {
            was_out
        };
        if out != was_out {
            stats.marks.push((entity, out));
        }
        if out {
            list.push(entity);
        }
    }
    jobs::in_entity_order(&mut list, |entity| *entity);

    let mut marks = core::mem::take(&mut stats.marks);
    // The copies of `Instances`, each by its own ball, with the distance that holds
    // for their entity. (No memory of the frame before: a copy is left out a little
    // past the distance, like everything else, and comes back at the same place.)
    let before = lists.objects.len();
    if before > 0 {
        let mut known: Option<Known> = None;
        lists.objects.retain(|(part, at, entity)| {
            let (_, limit, ball) = match known {
                Some(known) if known.0 == *entity => known,
                _ => {
                    // (Its own place says nothing about its copies: the entity itself
                    // is never left out whole.)
                    if let Ok(listed) = list.binary_search(entity) {
                        list.remove(listed);
                    }
                    let limit = lookup
                        .get(*entity)
                        .ok()
                        .and_then(|(own, parent, ..)| limit_of(own, parent, &lookup, wide));
                    let ball = meshes
                        .get(part.mesh)
                        .map_or((Vec3::ZERO, 0.0), |mesh| mesh.ball());
                    *known.insert((*entity, limit, ball))
                }
            };
            limit.is_none_or(|(limit, radius)| {
                let (centre, reach) = ball_in_world(at, ball);
                !out_of_range(
                    gap(from, flat, centre, reach + radius),
                    limit,
                    hysteresis,
                    false,
                )
            })
        });
    }
    stats.copies = (before - lists.objects.len()) as u32;
    // Billboards. One with a `DrawWithin` of its own (or a mesh) has been measured
    // above; any other is measured here, every frame, by its place.
    let before = lists.billboards.len();
    lists.billboards.retain(|item| {
        let Ok((own, parent, was_out, has_mesh)) = lookup.get(item.entity) else {
            return true;
        };
        if own.is_some() || has_mesh {
            return list.binary_search(&item.entity).is_err();
        }
        let out = limit_of(None, parent, &lookup, wide).is_some_and(|(limit, radius)| {
            let gap = gap(from, flat, Vec3A::from(item.at), radius);
            out_of_range(gap, limit, hysteresis, was_out)
        });
        if out != was_out {
            marks.push((item.entity, out));
        }
        !out
    });
    stats.billboards = (before - lists.billboards.len()) as u32;
    // Shadows and 3D particles have no entity in the renderer's lists: by where they
    // are, against the game's distance alone.
    (stats.shadows, stats.emitters) = (0, 0);
    if let Some(limit) = wide.filter(|limit| limit.is_finite()) {
        let before = lists.shadows.len();
        lists.shadows.retain(|shadow| {
            let gap = gap(from, flat, Vec3A::from(shadow.centre), shadow.radius);
            !out_of_range(gap, limit, hysteresis, false)
        });
        stats.shadows = (before - lists.shadows.len()) as u32;
        let batches = &mut lists.batches;
        let before = batches.len();
        batches.retain(|batch| {
            !batch.three_d
                || !out_of_range(
                    gap(from, flat, Vec3A::from(batch.origin), 0.0),
                    limit,
                    hysteresis,
                    false,
                )
        });
        stats.emitters = (before - batches.len()) as u32;
    }
    // Onto the list of what is not drawn, beside what the game has hidden.
    if !list.is_empty() {
        lists.hidden.extend_from_slice(&list);
        jobs::in_entity_order(&mut lists.hidden, |entity| *entity);
        lists.hidden.dedup();
    }
    stats.marks = marks;
    stats.entities = list.len() as u32;
    stats.measured = measured;
    stats.list = list;
}

/// A [`Skin`] kept aside while its mesh is not drawn: without it the mesh is not bent.
#[derive(Component)]
struct Resting(Skin);

/// Takes the [`Skin`] off every skinned mesh that is out of range and gives it back
/// to those that have come back. One that has come back stays out of this frame's
/// picture: it is bent from the next frame on.
#[inline]
fn rest_skins(world: &mut World) {
    type Skins<'w, 's> = (
        Query<'w, 's, Entity, With<Skin>>,
        Query<'w, 's, Entity, With<Resting>>,
    );
    let Some(mut stats) = world.get_resource_mut::<DrawDistanceStats>() else {
        return;
    };
    let stats = stats.bypass_change_detection();
    let list = core::mem::take(&mut stats.list);
    let mut state = stats.rest_state.take();
    let mut moving = core::mem::take(&mut stats.moving);
    moving.clear();
    let mut resting = 0;
    jobs::with::<Skins>(world, &mut state, |(awake, asleep)| {
        moving.extend(awake.iter().filter(|e| list.binary_search(e).is_ok()));
        resting = moving.len();
        for entity in &asleep {
            if list.binary_search(&entity).is_err() {
                moving.push(entity);
            } else {
                resting += 1;
            }
        }
    });
    let to_rest = resting.min(moving.len());
    for (number, &entity) in moving.iter().enumerate() {
        let Ok(mut entity_mut) = world.get_entity_mut(entity) else {
            continue;
        };
        if number < to_rest {
            if let Some(skin) = entity_mut.take::<Skin>() {
                entity_mut.insert(Resting(skin));
            }
        } else if let Some(Resting(skin)) = entity_mut.take::<Resting>() {
            entity_mut.insert(skin);
            if let Some(extra) = crate::render::extra(world) {
                extra.hidden.push(entity);
            }
        }
    }
    if moving.len() > to_rest
        && let Some(extra) = crate::render::extra(world)
    {
        jobs::in_entity_order(&mut extra.hidden, |entity| *entity);
        extra.hidden.dedup();
    }
    if let Some(mut stats) = world.get_resource_mut::<DrawDistanceStats>() {
        let stats = stats.bypass_change_detection();
        (stats.list, stats.rest_state, stats.moving) = (list, state, moving);
        stats.resting = resting as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FromProperty;
    use bevy_ecs::system::SystemState;
    use bevy_transform::components::Transform;

    #[test]
    fn a_thing_leaves_past_the_distance_and_returns_inside_it() {
        // 60 m with a tenth of slack: out from 66 m, back from 54 m.
        assert!(!out_of_range(60.0, 60.0, 0.1, false));
        assert!(!out_of_range(66.0, 60.0, 0.1, false));
        assert!(out_of_range(66.1, 60.0, 0.1, false));
        assert!(out_of_range(60.0, 60.0, 0.1, true));
        assert!(out_of_range(54.0, 60.0, 0.1, true));
        assert!(!out_of_range(53.9, 60.0, 0.1, true));
        // Hovering between the two changes nothing either way.
        for gap in [55.0, 58.0, 62.0, 65.0] {
            assert!(!out_of_range(gap, 60.0, 0.1, false) && out_of_range(gap, 60.0, 0.1, true));
        }
    }

    #[test]
    fn the_distance_is_to_the_ball_not_to_its_middle() {
        let from = Vec3A::new(0.0, 0.0, 0.0);
        // Standing on a 512 m ground mesh: inside its ball, at distance 0.
        assert_eq!(gap(from, false, Vec3A::new(100.0, 0.0, 100.0), 362.0), 0.0);
        // A ball of 5 m with its middle 30 m away is 25 m away.
        assert!((gap(from, false, Vec3A::new(30.0, 0.0, 0.0), 5.0) - 25.0).abs() < 1e-4);
        // Height counts, unless told otherwise.
        let high = Vec3A::new(30.0, 40.0, 0.0);
        assert!((gap(from, false, high, 0.0) - 50.0).abs() < 1e-4);
        assert!((gap(from, true, high, 0.0) - 30.0).abs() < 1e-4);
    }

    #[test]
    fn a_ball_follows_its_entity() {
        let at = GlobalTransform::from(
            Transform::from_xyz(10.0, 0.0, 0.0).with_scale(Vec3::new(1.0, 3.0, 2.0)),
        );
        let (centre, radius) = ball_in_world(&at, (Vec3::new(1.0, 1.0, 0.0), 2.0));
        assert!((centre - Vec3A::new(11.0, 3.0, 0.0)).length() < 1e-4);
        assert!((radius - 6.0).abs() < 1e-4);
    }

    #[test]
    fn the_nearest_draw_within_above_an_entity_holds() {
        let mut world = World::new();
        let root = world.spawn(DrawWithin::new(200.0).with_radius(3.0)).id();
        let middle = world.spawn(ChildOf(root)).id();
        let leaf = world.spawn(ChildOf(middle)).id();
        let own = world.spawn((ChildOf(root), DrawWithin::new(20.0))).id();
        let always = world.spawn((ChildOf(root), DrawWithin::ALWAYS)).id();
        let alone = world.spawn_empty().id();
        let mut state = SystemState::<Lookup>::new(&mut world);
        let lookup = state.get(&world).unwrap();
        let of = |entity: Entity, game: Option<f32>| {
            let (own, parent, ..) = lookup.get(entity).unwrap();
            limit_of(own, parent, &lookup, game)
        };
        assert_eq!(of(leaf, Some(60.0)), Some((200.0, 3.0)));
        assert_eq!(of(middle, None), Some((200.0, 3.0)));
        assert_eq!(of(own, Some(60.0)), Some((20.0, 0.0)));
        // Always: no limit, whatever the game's is.
        assert_eq!(of(always, Some(60.0)), None);
        // Nothing above it: the game's distance, or none.
        assert_eq!(of(alone, Some(60.0)), Some((60.0, 0.0)));
        assert_eq!(of(alone, None), None);
    }

    #[test]
    fn the_blender_property_is_metres_and_nought_is_always() {
        let none = Properties(Vec::new());
        let made =
            |value: f32, all: &Properties| DrawWithin::from_property(&Value::Number(value), all);
        assert_eq!(made(35.0, &none), Some(DrawWithin::new(35.0)));
        assert_eq!(made(0.0, &none), Some(DrawWithin::ALWAYS));
        let sized = Properties(alloc::vec![(
            alloc::string::String::from("DrawRadius"),
            Value::Number(4.0)
        )]);
        assert_eq!(
            made(35.0, &sized),
            Some(DrawWithin::new(35.0).with_radius(4.0))
        );
        let text = Value::Text(alloc::string::String::from("far"));
        assert_eq!(DrawWithin::from_property(&text, &none), None);
    }
}
