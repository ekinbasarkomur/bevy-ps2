//! HitLanded areas: an invisible shape that moves with a blade, a fist or a foot and hurts
//! what it passes through, while it is switched on.
//!
//! - [`Hitbox`]: the shape (a capsule, a ball or a box in the entity's own space), the
//!   [`Damage`] it carries, which colliders it sees and whether it is on. It follows
//!   its entity's `GlobalTransform`: put it on the blade, on a child of the hand bone,
//!   or on the character with the shape out in front. While on, it is *swept* from
//!   where it was last frame to where it is now, so a fast swing does not pass through
//!   a thin target between two frames; each target is hit once until it is switched
//!   off and on again. Every hit is a [`HitLanded`] message.
//! - [`HitboxWindow`]: switches a hitbox on for a part of an attack, between two
//!   animation events (`hit_on` and `hit_off` in the attack's clip) or for a stretch of
//!   time after the attack starts.
//! - [`AimProbe`] on a camera: what is under the middle of the screen each frame, as
//!   the component [`Aimed`].
//!
//! The colliders are where the once-a-frame overlap pass last put them (see `hits.rs`).
//! A game that uses none of these components has none of this code: each job is put on
//! the list by its component's `on_add` hook.
//!
//! Every function here is `#[inline]`: see the note at the top of `hits.rs`.
//!
//! `docs/hits.md` is the guide.
use crate::camera::View;
use crate::collide::{Overlaps, Solid};
use crate::damage::{self, Damage, HitLanded, HitSides, InLevel};
use crate::hits::{FirstHit, HitFilter};
use crate::jobs::{self, State};
use crate::levels::Levels;
use crate::scene::{Properties, Scenes, Value};
use alloc::borrow::Cow;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use bevy_transform::components::GlobalTransform;
use core::time::Duration;
use ps2_rt::float::sqrt;

/// The shape of a [`Hitbox`], in its entity's own space (metres before the entity's
/// scale). It turns and moves with the entity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HitShape {
    /// A ball of `radius` round every point of the line from `a` to `b`: a blade from
    /// hilt to tip, a leg from knee to foot.
    Capsule { a: Vec3, b: Vec3, radius: f32 },
    /// A ball: a fist, a blast.
    Ball { centre: Vec3, radius: f32 },
    /// A box reaching `half` each way from `centre`, turned with the entity: a wide
    /// shove, a stomp.
    Box { centre: Vec3, half: Vec3 },
}

/// A hit area on an entity: while `active`, every collider that `filter` sees and that
/// the shape touches or has passed through since last frame is hit, once, and a
/// [`HitLanded`] message says so. The entity needs a `Transform`.
///
/// Switch it on for the part of an attack that cuts: set `active` yourself, or let a
/// [`HitboxWindow`] on the same entity do it. Switching it off and on again starts a
/// new swing: the same targets can be hit again. A character may have several (two
/// blades, a kick), each on its own entity.
///
/// The hit counts for `owner` (the character) when one is named: the owner is never
/// hit by its own hitbox, and its [`HitGate`](crate::HitGate) is the one that is asked.
///
/// ```ignore
/// // On the blade, which is a child of the hand: from hilt to tip along its own −z.
/// commands.spawn((
///     Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * 1.2, 0.08, Damage::new(12.0))
///         .with_filter(HitFilter::mask(ENEMY))
///         .owned_by(player),
///     HitboxWindow::events("hit_on", "hit_off"),
///     Transform::IDENTITY,
///     ChildOf(blade),
/// ));
/// ```
#[derive(Component, Clone, Debug)]
#[component(on_add = enlist_hitbox)]
pub struct Hitbox {
    pub shape: HitShape,
    /// What each hit does. Change it between attacks (a light and a heavy cut).
    pub damage: Damage,
    /// Which colliders are hit.
    pub filter: HitFilter,
    /// Whether it hits now.
    pub active: bool,
    /// Who attacks, when that is not this entity: named in [`HitLanded::attacker`].
    pub owner: Option<Entity>,
    /// The most shapes tested between last frame's place and this frame's, when it has
    /// moved further than its own thickness (4 unless set; 0: only where it is now).
    pub sweep: u8,
    /// Where the shape was last frame while active: the two ends of its line (a box:
    /// its middle, twice).
    last: Option<(Vec3, Vec3)>,
    /// Whether it was active last frame.
    swinging: bool,
    /// Whom this swing has hit.
    once: Vec<Entity>,
}

impl Hitbox {
    /// A hit area of this shape, switched off, seeing every collider that is not a
    /// trigger.
    pub const fn new(shape: HitShape, damage: Damage) -> Hitbox {
        Hitbox {
            shape,
            damage,
            filter: HitFilter::ALL,
            active: false,
            owner: None,
            sweep: 4,
            last: None,
            swinging: false,
            once: Vec::new(),
        }
    }

    /// A capsule from `a` to `b` (see [`HitShape::Capsule`]).
    pub const fn capsule(a: Vec3, b: Vec3, radius: f32, damage: Damage) -> Hitbox {
        Hitbox::new(HitShape::Capsule { a, b, radius }, damage)
    }

    /// A ball at `centre`.
    pub const fn ball(centre: Vec3, radius: f32, damage: Damage) -> Hitbox {
        Hitbox::new(HitShape::Ball { centre, radius }, damage)
    }

    /// A box reaching `half` each way from `centre`.
    pub const fn cuboid(centre: Vec3, half: Vec3, damage: Damage) -> Hitbox {
        Hitbox::new(HitShape::Box { centre, half }, damage)
    }

    /// The same, hitting only what `filter` sees.
    pub const fn with_filter(mut self, filter: HitFilter) -> Hitbox {
        self.filter = filter;
        self
    }

    /// The same, attacking for `owner`.
    pub const fn owned_by(mut self, owner: Entity) -> Hitbox {
        self.owner = Some(owner);
        self
    }

    /// The same, testing at most `shapes` places between two frames.
    pub const fn with_sweep(mut self, shapes: u8) -> Hitbox {
        self.sweep = shapes;
        self
    }

    /// The same, switched on from the start (a spike that always hurts).
    pub const fn on(mut self) -> Hitbox {
        self.active = true;
        self
    }

    /// Whom it has hit since it was last switched on, in the order they were hit.
    pub fn hit(&self) -> &[Entity] {
        &self.once
    }

    /// Where the shape is in the world for an entity at `at`.
    pub fn placed(&self, at: &GlobalTransform) -> PlacedHitbox {
        let axes = at.affine().matrix3;
        let lengths = [
            sqrt(axes.x_axis.length_squared()),
            sqrt(axes.y_axis.length_squared()),
            sqrt(axes.z_axis.length_squared()),
        ];
        // A ball stays a ball: it grows with the largest of the three scales.
        let scale = lengths[0].max(lengths[1]).max(lengths[2]);
        match self.shape {
            HitShape::Capsule { a, b, radius } => PlacedHitbox::Capsule {
                a: at.transform_point(a),
                b: at.transform_point(b),
                radius: radius.max(0.0) * scale,
            },
            HitShape::Ball { centre, radius } => {
                let centre = at.transform_point(centre);
                PlacedHitbox::Capsule {
                    a: centre,
                    b: centre,
                    radius: radius.max(0.0) * scale,
                }
            }
            HitShape::Box { centre, half } => {
                let unit = |axis: bevy_math::Vec3A, length: f32, fallback: Vec3| {
                    if length > 1e-6 {
                        Vec3::from(axis) / length
                    } else {
                        fallback
                    }
                };
                PlacedHitbox::Box {
                    centre: at.transform_point(centre),
                    axes: [
                        unit(axes.x_axis, lengths[0], Vec3::X),
                        unit(axes.y_axis, lengths[1], Vec3::Y),
                        unit(axes.z_axis, lengths[2], Vec3::Z),
                    ],
                    half: half.abs() * Vec3::from(lengths),
                }
            }
        }
    }
}

/// A [`Hitbox`]'s shape where it is in the world ([`Hitbox::placed`]): for drawing it,
/// or for a test of your own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlacedHitbox {
    /// A capsule from `a` to `b`; a ball when the two are the same point.
    Capsule { a: Vec3, b: Vec3, radius: f32 },
    /// A box: `half[n]` metres each way from `centre` along `axes[n]` (each of
    /// length 1).
    Box {
        centre: Vec3,
        axes: [Vec3; 3],
        half: Vec3,
    },
}

fn enlist_hitbox(mut world: DeferredWorld, _: HookContext) {
    damage::message::<HitLanded>(&mut world);
    jobs::enlist_late::<Hitbox>(&mut world, swing);
}

type Swinging<'w, 's> = (
    Query<'w, 's, (Entity, &'static mut Hitbox, &'static GlobalTransform)>,
    Res<'w, Overlaps>,
    HitSides<'w, 's>,
    MessageWriter<'w, HitLanded>,
    Local<'s, Vec<Entity>>,
);

/// The job of a game with a [`Hitbox`]: once every entity's place in the world is
/// known, tests each active one and sends its hits.
#[optimize(speed)]
fn swing(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Swinging>(
        world,
        state,
        |(mut hitboxes, overlaps, sides, mut hits, mut found)| {
            for (entity, mut hitbox, at) in &mut hitboxes {
                if !hitbox.active {
                    if hitbox.swinging {
                        let hitbox = hitbox.bypass_change_detection();
                        hitbox.swinging = false;
                        hitbox.last = None;
                    }
                    continue;
                }
                // What the job keeps for itself is no change to the component.
                let hitbox = hitbox.bypass_change_detection();
                if !hitbox.swinging {
                    hitbox.swinging = true;
                    hitbox.last = None;
                    hitbox.once.clear();
                }
                let attacker = hitbox.owner.unwrap_or(entity);
                let (filter, harm, most) = (hitbox.filter, hitbox.damage, hitbox.sweep);
                let (placed, last) = (hitbox.placed(at), hitbox.last);
                let once = &mut hitbox.once;
                // Every collider in the capsule from `a` to `b` is hit, if this swing
                // has not hit its owner yet.
                let mut test = |a: Vec3, b: Vec3, radius: f32| {
                    overlaps.hits_in_capsule(a, b, radius, filter, &mut found);
                    for &collider in found.iter() {
                        let from = (a, b);
                        land(
                            &overlaps, &sides, &mut hits, once, attacker, entity, collider, harm,
                            from,
                        );
                    }
                };
                match placed {
                    PlacedHitbox::Capsule { a, b, radius } => {
                        if let Some((was_a, was_b)) = last {
                            let moved = (a - was_a)
                                .length_squared()
                                .max((b - was_b).length_squared());
                            let steps = steps(moved, radius, most);
                            if steps > 0 {
                                // The paths of its two ends, and the shape at places
                                // between where it was and where it is.
                                test(was_b, b, radius);
                                test(was_a, a, radius);
                                for step in 1..steps {
                                    let part = step as f32 / steps as f32;
                                    test(was_a.lerp(a, part), was_b.lerp(b, part), radius);
                                }
                            }
                        }
                        test(a, b, radius);
                        hitbox.last = Some((a, b));
                    }
                    PlacedHitbox::Box { centre, axes, half } => {
                        // Between frames: a ball that fits in the box, along the path
                        // of its middle.
                        let thin = half.min_element();
                        if let Some((was, _)) = last
                            && steps((centre - was).length_squared(), thin, most) > 0
                        {
                            test(was, centre, thin);
                        }
                        // Where it is: the turned box itself.
                        let reach = axes[0].abs() * half.x
                            + axes[1].abs() * half.y
                            + axes[2].abs() * half.z;
                        let (low, high) = (centre - reach, centre + reach);
                        for solid in overlaps
                            .solids
                            .iter()
                            .take_while(|solid| solid.low.x <= high.x)
                        {
                            let seen = solid.layers & filter.mask != 0
                                && filter.skip != Some(solid.entity)
                                && (filter.triggers || !solid.trigger);
                            if seen
                                && !(solid.low.cmpgt(high).any() || low.cmpgt(solid.high).any())
                                && box_touches(centre, &axes, half, solid)
                            {
                                let from = (centre, centre);
                                land(
                                    &overlaps,
                                    &sides,
                                    &mut hits,
                                    once,
                                    attacker,
                                    entity,
                                    solid.entity,
                                    harm,
                                    from,
                                );
                            }
                        }
                        hitbox.last = Some((centre, centre));
                    }
                }
            }
        },
    );
}

/// How many places between last frame's and this frame's a shape that moved (the square
/// of how far) is tested at: none when it barely moved, otherwise one for each of its
/// own `thickness` it moved, at most `most`.
fn steps(moved_squared: f32, thickness: f32, most: u8) -> u32 {
    let thickness = thickness.max(0.01);
    if most == 0 || moved_squared <= thickness * thickness * 0.0625 {
        return 0;
    }
    ((sqrt(moved_squared) / thickness) as u32 + 1).min(most as u32)
}

/// Sends the hit of `collider` by the hitbox on `source`, unless it is none (see
/// [`HitSides::target_of`]) or this swing has hit that target before. `line` is the part
/// of the hit area that found it: the hit's place is the point of the collider nearest
/// to it.
#[allow(clippy::too_many_arguments)]
fn land(
    overlaps: &Overlaps,
    sides: &HitSides,
    hits: &mut MessageWriter<HitLanded>,
    once: &mut Vec<Entity>,
    attacker: Entity,
    source: Entity,
    collider: Entity,
    harm: Damage,
    (a, b): (Vec3, Vec3),
) {
    let Some(target) = sides.target_of(attacker, collider) else {
        return;
    };
    if once.contains(&target) {
        return;
    }
    once.push(target);
    let (point, normal) = overlaps
        .solids
        .iter()
        .find(|solid| solid.entity == collider)
        .map_or((b, Vec3::Y), |solid| {
            // The point of the line nearest to the middle of the shape.
            let along = b - a;
            let length = along.length_squared();
            let from = if length <= 1e-12 {
                a
            } else {
                a + along * ((solid.centre - a).dot(along) / length).clamp(0.0, 1.0)
            };
            contact(solid, from)
        });
    hits.write(HitLanded {
        attacker,
        source,
        target,
        collider,
        damage: harm,
        point,
        normal,
    });
}

/// The point of a collider's shape nearest to `from`, and the direction from there
/// towards `from` (up, when `from` is inside the shape).
fn contact(solid: &Solid, from: Vec3) -> (Vec3, Vec3) {
    let unit = |way: Vec3| {
        let length = way.length_squared();
        (length > 1e-12).then(|| way / sqrt(length))
    };
    if solid.radius >= 0.0 {
        let out = from - solid.centre;
        return match unit(out) {
            Some(way) if out.length_squared() > solid.radius * solid.radius => {
                (solid.centre + way * solid.radius, way)
            }
            way => (from, way.unwrap_or(Vec3::Y)),
        };
    }
    let point = from.clamp(solid.low, solid.high);
    (point, unit(from - point).unwrap_or(Vec3::Y))
}

/// Whether a turned box (`half[n]` each way from `centre` along `axes[n]`) and a
/// collider's shape overlap; touching counts.
#[optimize(speed)]
fn box_touches(centre: Vec3, axes: &[Vec3; 3], half: Vec3, solid: &Solid) -> bool {
    if solid.radius >= 0.0 {
        // The nearest point of the box to the ball's middle is within the ball?
        let to = solid.centre - centre;
        let mut nearest = centre;
        for axis in 0..3 {
            nearest += axes[axis] * to.dot(axes[axis]).clamp(-half[axis], half[axis]);
        }
        return nearest.distance_squared(solid.centre) <= solid.radius * solid.radius;
    }
    // Two boxes, one in line with the world: they are apart when one of fifteen
    // directions separates them (Ericson, Real-Time Collision Detection, 4.4.1).
    let other = (solid.high - solid.low) * 0.5;
    let to = centre - (solid.low + solid.high) * 0.5;
    // `turn[i][j]`: the box's axis j along the world's axis i. A little is added to
    // the sizes so that two edges in line do not divide the boxes by rounding.
    let turn = |i: usize, j: usize| axes[j][i];
    let size = |i: usize, j: usize| axes[j][i].abs() + 1e-5;
    for i in 0..3 {
        let reach = other[i] + half.x * size(i, 0) + half.y * size(i, 1) + half.z * size(i, 2);
        if to[i].abs() > reach {
            return false;
        }
    }
    for j in 0..3 {
        let reach = other.x * size(0, j) + other.y * size(1, j) + other.z * size(2, j) + half[j];
        if to.dot(axes[j]).abs() > reach {
            return false;
        }
    }
    for i in 0..3 {
        let (i1, i2) = ((i + 1) % 3, (i + 2) % 3);
        for j in 0..3 {
            let (j1, j2) = ((j + 1) % 3, (j + 2) % 3);
            let reach = other[i1] * size(i2, j)
                + other[i2] * size(i1, j)
                + half[j1] * size(i, j2)
                + half[j2] * size(i, j1);
            if (to[i2] * turn(i1, j) - to[i1] * turn(i2, j)).abs() > reach {
                return false;
            }
        }
    }
    true
}

/// When a [`Hitbox`] on the same entity is on: it sets [`Hitbox::active`], so that an
/// attack hurts only during its cut.
///
/// - **By animation events** ([`HitboxWindow::events`]): on at the event called `on`,
///   off at the one called `off`, in whatever clip they are (every attack clip can use
///   the same two names: in Blender, custom properties `Event.<clip>.hit_on` and
///   `Event.<clip>.hit_off`). The events are those of `player`, or with none named, of
///   the hitbox's own entity or any entity it is a child of (the character's root with
///   the `AnimationPlayer` and [`AnimationEvents`](crate::AnimationEvents)).
/// - **By time** ([`HitboxWindow::time`]): on from `from` to `to` seconds after
///   [`HitboxWindow::start`] is called (when the attack begins).
///
/// ```ignore
/// commands.spawn((Hitbox::ball(Vec3::NEG_Z, 0.4, PUNCH), HitboxWindow::time(0.1, 0.25), Transform::IDENTITY, ChildOf(player)));
/// // when the punch begins:
/// window.start();
/// ```
#[derive(Component, Clone, Debug, PartialEq)]
#[component(on_add = enlist_window)]
pub struct HitboxWindow {
    /// The name of the animation event that switches the hitbox on ("": none).
    pub on: Cow<'static, str>,
    /// The name of the one that switches it off.
    pub off: Cow<'static, str>,
    /// Whose animation events count; `None`: this entity's and its parents'.
    pub player: Option<Entity>,
    /// The stretch of time it is on after [`start`](HitboxWindow::start), in seconds
    /// (nothing when `to` is not after `from`).
    pub from: f32,
    pub to: f32,
    /// Seconds since `start`, while the timed window runs.
    clock: Option<f32>,
    /// Both events came in one frame: the hitbox is on for this frame, off the next.
    closing: bool,
}

impl HitboxWindow {
    /// On between the animation events called `on` and `off`.
    pub fn events(on: impl Into<Cow<'static, str>>, off: impl Into<Cow<'static, str>>) -> Self {
        HitboxWindow {
            on: on.into(),
            off: off.into(),
            player: None,
            from: 0.0,
            to: 0.0,
            clock: None,
            closing: false,
        }
    }

    /// On from `from` to `to` seconds after each [`start`](HitboxWindow::start).
    pub const fn time(from: f32, to: f32) -> Self {
        HitboxWindow {
            on: Cow::Borrowed(""),
            off: Cow::Borrowed(""),
            player: None,
            from,
            to,
            clock: None,
            closing: false,
        }
    }

    /// The same, listening to the animation events of `player` only.
    pub fn of_player(mut self, player: Entity) -> Self {
        self.player = Some(player);
        self
    }

    /// The attack begins now: the timed window counts from here. (Starting again
    /// before it is over begins a new swing.)
    pub fn start(&mut self) {
        self.clock = Some(0.0);
    }

    /// Stops the timed window where it is and leaves the hitbox off (the attack was
    /// interrupted).
    pub fn cancel(&mut self) {
        self.clock = Some(f32::INFINITY);
    }

    /// Whether the timed window is still running (on, or waiting to be).
    pub fn running(&self) -> bool {
        self.clock.is_some()
    }

    /// Moves the timed window on by `seconds`: whether the hitbox is on for this
    /// frame, or `None` when the window is not running. A window shorter than the
    /// frame that passes it is still on for that one frame.
    fn tick(&mut self, seconds: f32) -> Option<bool> {
        let before = self.clock?;
        let now = before + seconds;
        if before >= self.to || self.to <= self.from {
            self.clock = None;
            return Some(false);
        }
        self.clock = Some(now);
        Some(now >= self.from)
    }
}

fn enlist_window(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<HitboxWindow>(&mut world, open_windows);
}

type Opening<'w, 's> = (
    Query<'w, 's, (Entity, &'static mut HitboxWindow, &'static mut Hitbox)>,
    MessageReader<'w, 's, crate::AnimationEvent>,
    Res<'w, Scenes>,
    Query<'w, 's, &'static ChildOf>,
);

/// How far up its parents a thing looks for the entity an animation event is about.
const PARENTS: usize = 16;

/// Whether `entity` is `figure`, or stands somewhere under it. An animation's events
/// are about the entity with the player, and in a scene that is the root the scene was
/// spawned under: every object of the scene, and all a file from Blender can put a
/// property on, is under it.
#[inline]
pub(crate) fn is_under(entity: Entity, figure: Entity, parents: &Query<&ChildOf>) -> bool {
    let mut at = entity;
    for _ in 0..PARENTS {
        if at == figure {
            return true;
        }
        let Ok(parent) = parents.get(at) else {
            return false;
        };
        at = parent.parent();
    }
    at == figure
}

/// The job of a game with a [`HitboxWindow`]: switches hitboxes on and off.
fn open_windows(world: &mut World, state: &mut State, delta: Duration) {
    jobs::with::<Opening>(
        world,
        state,
        |(mut windows, mut events, scenes, parents)| {
            let seconds = delta.as_secs_f32();
            for (_, mut window, mut hitbox) in &mut windows {
                if window.closing {
                    window.closing = false;
                    hitbox.active = false;
                }
                if window.clock.is_some()
                    && let Some(on) = window.tick(seconds)
                    && hitbox.active != on
                {
                    hitbox.active = on;
                }
            }
            for event in events.read() {
                let name = scenes.event_name(event);
                if name.is_empty() {
                    continue;
                }
                for (entity, mut window, mut hitbox) in &mut windows {
                    let (on, off) = (window.on == name, window.off == name);
                    if !(on || off) {
                        continue;
                    }
                    let listens = match window.player {
                        Some(player) => player == event.entity,
                        None => is_under(entity, event.entity, &parents),
                    };
                    if !listens {
                        continue;
                    }
                    if on {
                        // A new swing even if the last was never switched off.
                        if hitbox.active {
                            hitbox.bypass_change_detection().swinging = false;
                        }
                        hitbox.active = true;
                        window.closing = false;
                    } else if hitbox.active && !hitbox.swinging {
                        // Switched on this very frame: the hit area has not been tested
                        // yet. It stays on for this frame.
                        window.closing = true;
                    } else {
                        hitbox.active = false;
                    }
                }
            }
        },
    );
}

/// On a camera: each frame, what is under the middle of the screen is written to the
/// [`Aimed`] component beside it (added with this one). For a crosshair that changes
/// over a target, a name under the sight, or where a shot will go.
///
/// It asks [`View::aimed_at`]: the view is the one the last frame was drawn from, what
/// the player sees. The level is the camera entity's [`InLevel`] or the one in play.
///
/// ```ignore
/// commands.spawn((Camera3d::default(), AimProbe { reach: 60.0, filter: HitFilter::mask(ENEMY).skipping(player) }, Transform::IDENTITY));
/// // in a system:
/// let on_target = aimed.single().is_ok_and(|aimed| aimed.entity().is_some());
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_probe)]
#[require(Aimed)]
pub struct AimProbe {
    /// How far it looks, in metres from the camera.
    pub reach: f32,
    /// Which colliders it sees: skip the player's own.
    pub filter: HitFilter,
}

impl Default for AimProbe {
    fn default() -> AimProbe {
        AimProbe {
            reach: 100.0,
            filter: HitFilter::ALL,
        }
    }
}

/// What an [`AimProbe`] found under the middle of the screen this frame: the level or
/// a collider, or nothing within reach. Counts as changed only when it differs.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Aimed(pub Option<FirstHit>);

impl Aimed {
    /// The entity whose collider is aimed at; `None` for the level or for nothing.
    pub fn entity(&self) -> Option<Entity> {
        self.0.and_then(|hit| hit.entity())
    }

    /// The point aimed at.
    pub fn point(&self) -> Option<Vec3> {
        self.0.map(|hit| hit.point())
    }
}

fn enlist_probe(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late::<AimProbe>(&mut world, probe);
}

type Probing<'w, 's> = (
    Query<
        'w,
        's,
        (
            &'static AimProbe,
            &'static mut Aimed,
            Option<&'static InLevel>,
        ),
    >,
    Res<'w, View>,
    Res<'w, Overlaps>,
    Res<'w, Scenes>,
    Res<'w, Levels>,
);

/// The job of a game with an [`AimProbe`].
fn probe(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Probing>(
        world,
        state,
        |(mut probes, view, overlaps, scenes, levels)| {
            for (probe, mut aimed, own) in &mut probes {
                let level = damage::level_of(&scenes, &levels, own);
                let found = view.aimed_at(&overlaps, level, probe.reach, probe.filter);
                if aimed.0 != found {
                    aimed.0 = found;
                }
            }
        },
    );
}

/// `app.property::<Hitbox>("Hitbox")`: a capsule from the object's own place along its
/// −z. The property's number is the radius; beside it `HitLength` (metres along −z, 0
/// for a ball), `Damage` (the amount, 1 unless set), `DamageKind`, `Knock`, and `Mask`
/// (which collider layers it hits; all unless set). With `HitHalf` (three numbers, the
/// metres it reaches each way) it is a box round the object's place instead, and the
/// radius and length are not used. Switched off, as from
/// [`Hitbox::capsule`]: a [`HitboxWindow`] or the game switches it on.
impl crate::FromProperty for Hitbox {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let radius = value.number()?;
        let number = |name| all.number(name);
        let mut damage =
            Damage::new(number("Damage").unwrap_or(1.0)).with_knock(number("Knock").unwrap_or(0.0));
        damage.kind = number("DamageKind").unwrap_or(0.0) as u8;
        let end = Vec3::NEG_Z * number("HitLength").unwrap_or(0.0);
        let filter = match number("Mask") {
            Some(mask) => HitFilter::mask(mask as u16),
            None => HitFilter::ALL,
        };
        // (A vector's axes are turned on the way from Blender: a size has no sign.)
        let shape = match all.get("HitHalf").and_then(Value::vector3) {
            Some(half) => HitShape::Box {
                centre: Vec3::ZERO,
                half: half.abs(),
            },
            None => HitShape::Capsule {
                a: Vec3::ZERO,
                b: end,
                radius,
            },
        };
        Some(Hitbox::new(shape, damage).with_filter(filter))
    }
}

/// `app.property_in_scene::<Hitbox>("Hitbox")` instead of `app.property`: the same hit
/// area, and `HitOwner` beside it names the object it attacks for (the character whose
/// blade it is), which is then never hit by it ([`Hitbox::owned_by`]).
impl crate::FromScene for Hitbox {
    fn from_scene(
        value: &Value,
        all: &Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        use crate::FromProperty;
        let Some(mut hitbox) = Hitbox::from_property(value, all) else {
            return;
        };
        hitbox.owner = all
            .text("HitOwner")
            .filter(|name| !name.is_empty())
            .and_then(|name| scene.entity(name));
        entity.insert(hitbox);
    }
}

/// `app.property::<HitboxWindow>("HitboxWindow")`: on between two animation events.
/// The property's text is the name of the event that switches the hitbox on, and
/// `HitboxWindowOff` beside it the one that switches it off; a switch or a number
/// instead of text, or no `HitboxWindowOff`, means `hit_on` and `hit_off`. With
/// `HitboxTo` beside it (seconds, after `HitboxFrom`, which is 0 unless set) it is a
/// timed window instead ([`HitboxWindow::time`]): on for that stretch after each
/// [`HitboxWindow::start`], whatever the animation says.
impl crate::FromProperty for HitboxWindow {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let from = all.number("HitboxFrom").unwrap_or(0.0);
        if let Some(to) = all.number("HitboxTo").filter(|&to| to > from) {
            return Some(HitboxWindow::time(from, to));
        }
        let on = value.text().unwrap_or("hit_on");
        let off = all.text("HitboxWindowOff").unwrap_or("hit_off");
        Some(HitboxWindow::events(
            alloc::string::String::from(on),
            alloc::string::String::from(off),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collide::Collider;
    use crate::damage::testing::Target;
    use crate::damage::testing::{frame, sent, world};
    use crate::damage::{HitGate, Hurtbox};
    use bevy_math::Quat;
    use bevy_transform::components::Transform;

    const FRAME: f32 = 0.02;

    fn solid(low: Vec3, high: Vec3, radius: f32) -> Solid {
        Solid {
            entity: Entity::PLACEHOLDER,
            low,
            high,
            centre: (low + high) * 0.5,
            radius,
            layers: 1,
            mask: 1,
            trigger: false,
        }
    }

    #[test]
    fn a_turned_box_meets_what_its_corner_reaches_and_not_what_its_outline_would() {
        // A flat box turned 45 degrees about y: its corner points along x.
        let turn = Quat::from_rotation_y(core::f32::consts::FRAC_PI_4);
        let axes = [turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z];
        let half = Vec3::new(1.0, 0.1, 1.0);
        let cube = |at: Vec3| solid(at - 0.1, at + 0.1, -1.0);
        let ball = |at: Vec3| solid(at - 0.1, at + 0.1, 0.1);
        // The corner is 1.414 out along x.
        for shape in [cube, ball] {
            assert!(box_touches(Vec3::ZERO, &axes, half, &shape(Vec3::X * 1.45)));
            assert!(!box_touches(Vec3::ZERO, &axes, half, &shape(Vec3::X * 1.6)));
            // Inside the box round the turned box, outside the turned box itself.
            assert!(!box_touches(
                Vec3::ZERO,
                &axes,
                half,
                &shape(Vec3::new(1.2, 0.0, 1.2))
            ));
            assert!(box_touches(
                Vec3::ZERO,
                &axes,
                half,
                &shape(Vec3::new(0.6, 0.0, 0.6))
            ));
            assert!(!box_touches(Vec3::ZERO, &axes, half, &shape(Vec3::Y * 0.4)));
        }
    }

    #[test]
    fn steps_between_frames_follow_how_far_it_moved() {
        assert_eq!(steps(0.0, 0.1, 4), 0);
        assert_eq!(steps(0.02 * 0.02, 0.1, 4), 0);
        assert_eq!(steps(0.05 * 0.05, 0.1, 4), 1);
        assert_eq!(steps(0.25 * 0.25, 0.1, 4), 3);
        assert_eq!(steps(9.0, 0.1, 4), 4);
        assert_eq!(steps(9.0, 0.1, 0), 0);
    }

    #[test]
    fn a_timed_window_is_on_for_its_stretch_and_at_least_one_frame() {
        let mut window = HitboxWindow::time(0.05, 0.09);
        assert_eq!(window.tick(FRAME), None);
        window.start();
        let on: Vec<_> = (0..6).map(|_| window.tick(FRAME)).collect();
        assert_eq!(
            on,
            [
                Some(false),
                Some(false),
                Some(true),
                Some(true),
                Some(true),
                Some(false)
            ]
        );
        assert!(!window.running());
        // Shorter than a frame, between two frames: on for the frame that passes it.
        let mut short = HitboxWindow::time(0.021, 0.022);
        short.start();
        assert_eq!(
            [short.tick(FRAME), short.tick(FRAME), short.tick(FRAME)],
            [Some(false), Some(true), Some(false)]
        );
    }

    /// A blade on an arm at the origin, pointing along −z, `length` long.
    fn blade(world: &mut World, length: f32, sweep: u8) -> Entity {
        world
            .spawn((
                Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * length, 0.05, Damage::new(10.0))
                    .with_sweep(sweep),
                Transform::IDENTITY,
                GlobalTransform::IDENTITY,
            ))
            .id()
    }

    fn dummy(world: &mut World, at: Vec3, radius: f32) -> Entity {
        world
            .spawn((
                Target::new(100.0),
                Collider::sphere(radius),
                Transform::from_translation(at),
                GlobalTransform::IDENTITY,
            ))
            .id()
    }

    fn turn(world: &mut World, blade: Entity, degrees: f32) {
        if let Some(mut place) = world.get_mut::<Transform>(blade) {
            place.rotation = Quat::from_rotation_y(degrees.to_radians());
        }
    }

    fn health(world: &World, entity: Entity) -> f32 {
        world
            .get::<Target>(entity)
            .map_or(-1.0, |target| target.left)
    }

    #[test]
    fn a_swing_hits_what_is_in_its_arc_once_and_only_while_on() {
        let mut world = world();
        let blade = blade(&mut world, 1.0, 4);
        let front = dummy(&mut world, Vec3::new(0.0, 0.0, -0.8), 0.2);
        let behind = dummy(&mut world, Vec3::new(0.0, 0.0, 0.8), 0.2);
        // Off: the blade lies in the target in front and does nothing.
        frame(&mut world, FRAME);
        frame(&mut world, FRAME);
        assert_eq!(health(&world, front), 100.0);
        // On, swung from 60 degrees right to 60 left over 13 frames.
        for swing in 0..2 {
            turn(&mut world, blade, -60.0);
            frame(&mut world, FRAME);
            world.get_mut::<Hitbox>(blade).unwrap().active = true;
            for step in 0..=12 {
                turn(&mut world, blade, -60.0 + 10.0 * step as f32);
                frame(&mut world, FRAME);
            }
            world.get_mut::<Hitbox>(blade).unwrap().active = false;
            frame(&mut world, FRAME);
            // In it for several frames, hit once a swing; a new swing hits again.
            assert_eq!(health(&world, front), 90.0 - 10.0 * swing as f32);
        }
        assert_eq!(health(&world, behind), 100.0);
    }

    #[test]
    fn a_fast_swing_does_not_pass_through_a_thin_target() {
        for (sweep, expected) in [(4, 90.0), (0, 100.0)] {
            let mut world = world();
            let blade = blade(&mut world, 1.2, sweep);
            // A thin post straight ahead; the blade is never nearer than 25 degrees
            // from it on a frame.
            let post = dummy(&mut world, Vec3::new(0.0, 0.0, -0.9), 0.04);
            turn(&mut world, blade, -75.0);
            frame(&mut world, FRAME);
            world.get_mut::<Hitbox>(blade).unwrap().active = true;
            for degrees in [-75.0, -25.0, 25.0, 75.0] {
                turn(&mut world, blade, degrees);
                frame(&mut world, FRAME);
            }
            assert_eq!(health(&world, post), expected, "sweep {sweep}");
        }
    }

    #[test]
    fn parts_count_for_their_owner_and_a_gate_can_refuse_a_hit() {
        let mut world = world();
        let blade = blade(&mut world, 1.0, 4);
        // A gate as a game's teams would make it: the same key is not hit.
        fn others(attacker: u32, target: u32) -> bool {
            attacker != target
        }
        let side = HitGate {
            key: 1,
            sends: others,
        };
        world.entity_mut(blade).insert(side);
        // An enemy whose head is a part of it, in front of its body.
        let enemy = dummy(&mut world, Vec3::new(0.0, 0.0, -0.9), 0.1);
        let head = world
            .spawn((
                Hurtbox::of(enemy),
                Collider::sphere(0.1),
                Transform::from_xyz(0.0, 0.0, -0.5),
                GlobalTransform::IDENTITY,
            ))
            .id();
        let friend = dummy(&mut world, Vec3::new(0.0, 0.0, -0.2), 0.1);
        world.entity_mut(friend).insert(side);
        frame(&mut world, FRAME);
        world.get_mut::<Hitbox>(blade).unwrap().active = true;
        frame(&mut world, FRAME);
        frame(&mut world, FRAME);
        let hits = sent::<HitLanded>(&world);
        // One hit on the enemy, whichever part was found first; none on the friend.
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].target, enemy);
        assert!(hits[0].collider == enemy || hits[0].collider == head);
        assert_eq!(health(&world, enemy), 90.0);
        assert_eq!(health(&world, friend), 100.0);
        assert_eq!(world.get::<Hitbox>(blade).unwrap().hit(), [enemy]);
    }

    #[test]
    fn a_hit_says_where_on_the_target() {
        let mut world = world();
        let blade = blade(&mut world, 1.0, 4);
        dummy(&mut world, Vec3::new(0.3, 0.0, -0.5), 0.28);
        frame(&mut world, FRAME);
        world.get_mut::<Hitbox>(blade).unwrap().active = true;
        frame(&mut world, FRAME);
        let hits = sent::<HitLanded>(&world);
        assert_eq!(hits.len(), 1);
        // The side of the ball that faces the blade.
        assert!((hits[0].point - Vec3::new(0.02, 0.0, -0.5)).length() < 1e-4);
        assert!((hits[0].normal - Vec3::NEG_X).length() < 1e-4);
    }

    #[test]
    fn a_box_hits_as_it_is_turned() {
        let mut world = world();
        let shove = world
            .spawn((
                Hitbox::cuboid(Vec3::ZERO, Vec3::new(1.0, 0.1, 1.0), Damage::new(10.0)).on(),
                Transform::from_rotation(Quat::from_rotation_y(core::f32::consts::FRAC_PI_4)),
                GlobalTransform::IDENTITY,
            ))
            .id();
        let at_corner = dummy(&mut world, Vec3::X * 1.4, 0.1);
        let beside = dummy(&mut world, Vec3::new(1.1, 0.0, 1.1), 0.1);
        frame(&mut world, FRAME);
        frame(&mut world, FRAME);
        assert_eq!(health(&world, at_corner), 90.0);
        assert_eq!(health(&world, beside), 100.0);
        assert_eq!(world.get::<Hitbox>(shove).unwrap().hit(), [at_corner]);
    }

    #[test]
    fn blender_properties_make_a_hitbox_and_its_window() {
        use crate::FromProperty;
        use alloc::string::String;
        let all = Properties(alloc::vec![
            (String::from("Hitbox"), Value::Number(0.08)),
            (String::from("HitLength"), Value::Number(1.2)),
            (String::from("Damage"), Value::Number(10.0)),
            (String::from("DamageKind"), Value::Number(1.0)),
            (String::from("Knock"), Value::Number(3.0)),
            (String::from("Mask"), Value::Number(2.0)),
            (
                String::from("HitboxWindowOff"),
                Value::Text(String::from("done"))
            ),
        ]);
        let hitbox = Hitbox::from_property(&Value::Number(0.08), &all).unwrap();
        assert_eq!(
            hitbox.shape,
            HitShape::Capsule {
                a: Vec3::ZERO,
                b: Vec3::new(0.0, 0.0, -1.2),
                radius: 0.08
            }
        );
        assert_eq!(hitbox.damage, Damage::new(10.0).of_kind(1).with_knock(3.0));
        assert_eq!(hitbox.filter, HitFilter::mask(2));
        assert!(!hitbox.active);
        // Alone: a ball that does 1 to every collider. Text is no radius.
        let plain = Hitbox::from_property(&Value::Number(0.5), &Properties::default()).unwrap();
        assert_eq!(plain.damage, Damage::new(1.0));
        assert_eq!(plain.filter, HitFilter::ALL);
        let text = Value::Text(String::from("cut"));
        assert!(Hitbox::from_property(&text, &all).is_none());
        // The window: the property's text and `HitboxWindowOff`, or the usual names.
        let window = HitboxWindow::from_property(&text, &all).unwrap();
        assert_eq!(window, HitboxWindow::events("cut", "done"));
        let usual = HitboxWindow::from_property(&Value::Number(1.0), &Properties::default());
        assert_eq!(usual, Some(HitboxWindow::events("hit_on", "hit_off")));
    }

    #[test]
    fn a_box_a_timed_window_and_an_owner_from_properties() {
        use crate::FromProperty;
        use crate::properties::place_for_test;
        use alloc::string::String;
        let text = |text: &str| Value::Text(String::from(text));
        let all = Properties(alloc::vec![
            (String::from("Hitbox"), Value::Number(0.2)),
            (String::from("HitLength"), Value::Number(1.2)),
            // As the converter hands it over: Blender's (0.5, 1, 0.25) with its axes turned.
            (String::from("HitHalf"), text("0.5 0.25 -1")),
            (String::from("HitboxFrom"), Value::Number(0.1)),
            (String::from("HitboxTo"), Value::Number(0.3)),
            (String::from("HitOwner"), text("Guard")),
        ]);
        let hitbox = Hitbox::from_property(&Value::Number(0.2), &all).unwrap();
        let half = Vec3::new(0.5, 0.25, 1.0);
        assert_eq!(
            hitbox.shape,
            HitShape::Box {
                centre: Vec3::ZERO,
                half
            }
        );
        assert_eq!(hitbox.owner, None);
        let window = HitboxWindow::from_property(&text("cut"), &all).unwrap();
        assert_eq!(window, HitboxWindow::time(0.1, 0.3));
        // An end that is not after the start is no timed window: the events again.
        let events = Properties(alloc::vec![(String::from("HitboxTo"), Value::Number(0.0))]);
        let window = HitboxWindow::from_property(&text("cut"), &events).unwrap();
        assert_eq!(window, HitboxWindow::events("cut", "hit_off"));
        // The owner, by the rule that waits for the scene.
        let mut world = World::new();
        world.insert_resource(jobs::Jobs::default());
        let (guard, blade, loose) = (
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
        );
        place_for_test::<Hitbox>(&mut world, blade, "Hitbox", &all, &[("Guard", guard)]);
        let made = world.get::<Hitbox>(blade).unwrap();
        assert_eq!((made.owner, made.shape), (Some(guard), hitbox.shape));
        place_for_test::<Hitbox>(&mut world, loose, "Hitbox", &all, &[]);
        assert_eq!(world.get::<Hitbox>(loose).unwrap().owner, None);
    }
}
