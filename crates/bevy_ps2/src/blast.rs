//! Damage over an area: a ball round a point that hurts everything in it, most at the
//! middle and less towards the edge.
//!
//! A hit has three parts, and each is a different thing in the engine:
//!
//! 1. *the attack is data*: a [`Damage`] (how much, which kind, how much push) and
//!    when it is on ([`HitboxWindow`](crate::HitboxWindow));
//! 2. *contact says who*: a [`Hitbox`](crate::Hitbox), a
//!    [`Projectile`](crate::Projectile) or a [`Shoot`](crate::Shoot) finds the target,
//!    once a swing;
//! 3. *effects are born*: what a hit, a death or a moment sets off. This module is one
//!    of them.
//!
//! - [`Blast`]: the area itself, on an entity with a `Transform`. Its middle is the
//!   entity's place; [`radius`](Blast::radius), the [`Damage`] at the middle, how it
//!   falls off ([`Falloff`], [`inner`](Blast::inner), [`edge`](Blast::edge)), whom it
//!   may hurt (a [`HitFilter`], the [`Team`](crate::Team) rules of every other hit,
//!   [`hurts_owner`](Blast::hurts_owner)), whether walls shelter ([`BlastWalls`]), and
//!   how long it lives: one application and gone, or one every so many seconds
//!   ([`Blast::burning`]).
//! - [`BlastOnHit`]: on something with a [`Hitbox`](crate::Hitbox), a
//!   [`Projectile`](crate::Projectile) or a [`Shoot`](crate::Shoot): each hit sets a
//!   blast off at the point of contact (a burning sword, a rocket).
//! - [`BlastOnDeath`]: on something with a [`Health`](crate::Health): it bursts when
//!   it dies (a barrel).
//!
//! Every target in the area gets the same [`HitLanded`] every other hit sends, so
//! [`Health`](crate::Health), the reactions ([`KnockOnHit`](crate::KnockOnHit) and the
//! rest) and a game's own readers work unchanged; a [`BlastHit`] beside it says how far
//! from the middle the target was and what share it took, and a [`Blasted`] says where
//! the blast was, once for each application.
//!
//! A target is a [`Collider`](crate::Collider) the filter sees, as for a hit area. How
//! far it is, is measured to the nearest point of its shape, not to its middle: a large
//! thing whose side is in the area is caught.
//!
//! Nothing here runs in a game that uses none of these components: each one's job is
//! put on the list by the component's `on_add` hook, and the question to the level's
//! walls is reached only through [`BlastWalls::LEVEL`].
//!
//! Every function here is `#[inline]`: see the note at the top of `hits.rs`.
//!
//! `docs/blast.md` is the guide; `examples/blast` shows every part.
use crate::collide::{Overlaps, Solid};
use crate::damage::{self, Damage, Died, HitLanded, InLevel, Sides};
use crate::hits::HitFilter;
use crate::jobs::{self, State};
use crate::levels::Levels;
use crate::projectile::{ProjectileStopped, StoppedBy};
use crate::scene::{Collision, Properties, Scenes, Value};
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::message::{MessageCursor, MessageMutator, Messages};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use bevy_transform::components::GlobalTransform;
use core::time::Duration;
use ps2_rt::float::sqrt;

/// Half a millisecond: an application every half second at 60 frames a second comes
/// after 30 frames, not 31 because the last bit of thirty additions fell the other way.
const SLACK: f32 = 0.0005;

/// How a [`Blast`]'s damage goes down between its [`inner`](Blast::inner) radius and
/// its [`radius`](Blast::radius).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Falloff {
    /// It does not: everything in the area takes the whole.
    None,
    /// In a straight line: half way out, half way down.
    #[default]
    Linear,
    /// Along an S: nearly whole for a while, then down quickly, then nearly at its
    /// least for a while (3t² − 2t³). Softer at both ends than [`Falloff::Linear`].
    Smooth,
}

/// Whether a level's walls shelter from a [`Blast`]: [`OFF`](Self::OFF) or
/// [`LEVEL`](Self::LEVEL). (A value of its own and not `true` or `false`, so that the
/// code that asks the level is part of a game only if the game names `LEVEL`, through
/// [`Blast::blocked_by_walls`], the `BlastWalls` property or by hand.)
#[derive(Clone, Copy, Default)]
pub struct BlastWalls(Option<fn(&Collision, Vec3, Vec3) -> bool>);

impl BlastWalls {
    /// Walls are not looked at: a blast goes through them.
    pub const OFF: BlastWalls = BlastWalls(None);
    /// A target is spared when the level's collision is in the straight line from the
    /// blast's middle to the middle of the target's collider. The level is the
    /// [`InLevel`] of the blast's entity (for a [`BlastOnHit`] or a [`BlastOnDeath`],
    /// of the entity that has it), or the one [`Levels`] has in play, or the one
    /// loaded scene that has collision; with none of them nothing shelters.
    pub const LEVEL: BlastWalls = BlastWalls(Some(wall_between));

    /// Whether walls shelter.
    #[inline]
    pub const fn is_on(self) -> bool {
        self.0.is_some()
    }
}

impl PartialEq for BlastWalls {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.is_on() == other.is_on()
    }
}

impl core::fmt::Debug for BlastWalls {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(if self.is_on() { "LEVEL" } else { "OFF" })
    }
}

/// What [`BlastWalls::LEVEL`] holds: whether the level is in the line between two
/// points.
#[inline]
fn wall_between(level: &Collision, from: Vec3, to: Vec3) -> bool {
    level.cast(from, to - from).is_some()
}

/// Damage over an area. On an entity with a `Transform`: after the frame's `Update`,
/// every collider that `filter` sees within `radius` of the entity's place is hit,
/// once, and then the entity is despawned. The nearer to the middle, the more.
///
/// ```ignore
/// // A bomb goes off here: 40 at the middle, 2 metres of it whole, down to nothing at 6.
/// commands.spawn((
///     Blast::new(6.0, Damage::new(40.0).of_kind(Damage::FIRE).with_knock(8.0)).with_inner(2.0),
///     Transform::from_translation(place),
/// ));
/// ```
///
/// Each target gets a [`HitLanded`] (so its [`Health`](crate::Health) goes down and its
/// reactions answer) and a [`BlastHit`]; each application sends one [`Blasted`].
///
/// The damage at a distance is `damage × share`, and so is the push
/// ([`Damage::knock`], away from the middle): see [`Blast::share_at`].
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_blast)]
pub struct Blast {
    /// How far it reaches, in metres from the entity's place.
    pub radius: f32,
    /// What it does at the middle: the amount and the push fall off, the kind is kept.
    pub damage: Damage,
    /// How the damage goes down from `inner` to `radius`: [`Falloff::Linear`].
    pub falloff: Falloff,
    /// Within this many metres of the middle the damage is whole: 0.
    pub inner: f32,
    /// The share of the damage that is left at `radius`, 0 to 1: 0 (it falls to
    /// nothing). With 0.25 a target at the very edge still takes a quarter.
    pub edge: f32,
    /// Which colliders it hits: every one that is not a trigger.
    pub filter: HitFilter,
    /// Who attacks, when that is not this entity: named in [`HitLanded::attacker`], and
    /// its [`Team`](crate::Team) is the one that is looked at.
    pub owner: Option<Entity>,
    /// Whether the owner is hurt too: off. (Others of its team never are.)
    pub hurts_owner: bool,
    /// One target that is not hurt: the one a blade has already hit, say.
    pub spare: Option<Entity>,
    /// Whether the level's walls shelter: [`BlastWalls::OFF`].
    pub walls: BlastWalls,
    /// Seconds between two applications. 0 (the default): it is applied once.
    pub every: f32,
    /// With `every`: for how many seconds it goes on. Without end unless set.
    pub life: f32,
    /// Whether the entity is despawned when the blast is over (the default). Off: only
    /// this component is taken off it.
    pub despawn: bool,
    /// Seconds since the last application, and since the first.
    clock: f32,
    age: f32,
    /// Whether it has been applied at all.
    begun: bool,
}

impl Blast {
    /// A blast reaching `radius` metres, doing `damage` at its middle and falling in a
    /// straight line to nothing at its edge; applied once, then its entity is
    /// despawned.
    #[inline]
    pub const fn new(radius: f32, damage: Damage) -> Blast {
        Blast {
            radius,
            damage,
            falloff: Falloff::Linear,
            inner: 0.0,
            edge: 0.0,
            filter: HitFilter::ALL,
            owner: None,
            hurts_owner: false,
            spare: None,
            walls: BlastWalls::OFF,
            every: 0.0,
            life: f32::INFINITY,
            despawn: true,
            clock: 0.0,
            age: 0.0,
            begun: false,
        }
    }

    /// The same, falling off this way.
    #[inline]
    pub const fn with_falloff(mut self, falloff: Falloff) -> Blast {
        self.falloff = falloff;
        self
    }

    /// The same, whole within `metres` of the middle.
    #[inline]
    pub const fn with_inner(mut self, metres: f32) -> Blast {
        self.inner = metres;
        self
    }

    /// The same, with this share of the damage left at the edge (0 to 1).
    #[inline]
    pub const fn with_edge(mut self, share: f32) -> Blast {
        self.edge = share;
        self
    }

    /// The same, hitting only what `filter` sees.
    #[inline]
    pub const fn with_filter(mut self, filter: HitFilter) -> Blast {
        self.filter = filter;
        self
    }

    /// The same, attacking for `owner`: it and its team are not hurt.
    #[inline]
    pub const fn owned_by(mut self, owner: Entity) -> Blast {
        self.owner = Some(owner);
        self
    }

    /// The same, hurting its owner as well (a grenade at one's own feet).
    #[inline]
    pub const fn hurting_owner(mut self) -> Blast {
        self.hurts_owner = true;
        self
    }

    /// The same, not hurting `target`.
    #[inline]
    pub const fn sparing(mut self, target: Entity) -> Blast {
        self.spare = Some(target);
        self
    }

    /// The same, sheltered from by the level's walls ([`BlastWalls::LEVEL`]).
    #[inline]
    pub const fn blocked_by_walls(mut self) -> Blast {
        self.walls = BlastWalls::LEVEL;
        self
    }

    /// The same, applied again every `every` seconds for `life` seconds: at once, then
    /// after `every`, and so on while no more than `life` has passed (every half
    /// second for two seconds: five times). A burning patch, a cloud of gas. Each
    /// application hurts each target once.
    #[inline]
    pub const fn burning(mut self, every: f32, life: f32) -> Blast {
        self.every = every;
        self.life = life;
        self
    }

    /// The same, with its entity left when it is over (only the component goes).
    #[inline]
    pub const fn kept(mut self) -> Blast {
        self.despawn = false;
        self
    }

    /// The share of the damage a target takes whose nearest point is `distance` metres
    /// from the middle: 1 up to `inner`, down to `edge` at `radius` as `falloff` says,
    /// and `None` further out.
    ///
    /// ```ignore
    /// let blast = Blast::new(6.0, Damage::new(40.0)).with_inner(2.0);
    /// assert_eq!(blast.share_at(4.0), Some(0.5)); // half way from 2 to 6
    /// ```
    #[inline]
    pub fn share_at(&self, distance: f32) -> Option<f32> {
        if distance > self.radius || distance.is_nan() || self.radius.is_nan() {
            return None;
        }
        let inner = self.inner.max(0.0);
        let edge = self.edge.clamp(0.0, 1.0);
        if distance <= inner || self.falloff == Falloff::None {
            return Some(1.0);
        }
        let part = ((distance - inner) / (self.radius - inner)).clamp(0.0, 1.0);
        let down = match self.falloff {
            Falloff::Smooth => part * part * (3.0 - 2.0 * part),
            _ => part,
        };
        Some(1.0 - (1.0 - edge) * down)
    }

    /// Finds whom a blast like this one with its middle at `centre` hits, and puts a
    /// [`BlastHit`] for each into `out` (emptied first): what the jobs do, for a game
    /// that wants the list without the messages. `source` is the entity named as the
    /// hits' source; `level` the collision that shelters, if [`walls`](Blast::walls)
    /// is on.
    ///
    /// Of several colliders that are parts of one target ([`Hurtbox`](crate::Hurtbox)), the one that
    /// takes the most counts.
    #[inline]
    pub fn targets(
        &self,
        centre: Vec3,
        source: Entity,
        overlaps: &Overlaps,
        (hurtboxes, teams): &Sides,
        level: Option<&Collision>,
        out: &mut Vec<BlastHit>,
    ) {
        out.clear();
        if self.radius < 0.0 || self.radius.is_nan() {
            return;
        }
        let attacker = self.owner.unwrap_or(source);
        let reach = Vec3::splat(self.radius);
        let (low, high) = (centre - reach, centre + reach);
        // Sorted by their low x: the first that begins past `high.x` ends the search.
        for solid in overlaps
            .solids
            .iter()
            .take_while(|solid| solid.low.x <= high.x)
        {
            let seen = solid.layers & self.filter.mask != 0
                && self.filter.skip != Some(solid.entity)
                && (self.filter.triggers || !solid.trigger);
            if !seen || solid.low.cmpgt(high).any() || low.cmpgt(solid.high).any() {
                continue;
            }
            let point = nearest(solid, centre);
            let distance = sqrt(point.distance_squared(centre));
            // (A blast born of a hit has its middle on the target's own surface. Rounding
            // leaves the two a ten-millionth of a metre apart: that is no distance.)
            let distance = if distance < TOUCHING { 0.0 } else { distance };
            let Some(share) = self.share_at(distance) else {
                continue;
            };
            let (target, scale) = match hurtboxes.get(solid.entity) {
                Ok(part) => (part.owner, part.scale),
                Err(_) => (solid.entity, 1.0),
            };
            if Some(target) == self.spare {
                continue;
            }
            if target == attacker {
                if !self.hurts_owner {
                    continue;
                }
            } else if let (Ok(ours), Ok(theirs)) = (teams.get(attacker), teams.get(target))
                && ours == theirs
            {
                continue;
            }
            if let (Some(asks), Some(level)) = (self.walls.0, level)
                && asks(level, centre, solid.centre)
            {
                continue;
            }
            let mut harm = self.damage;
            harm.amount *= share * scale;
            harm.knock *= share;
            // The push is away from the middle: measured to the middle of the shape,
            // so that a blast on a thing's own surface pushes it away from there.
            let towards = centre - solid.centre;
            let length = towards.length_squared();
            let normal = if length > 1e-12 {
                towards / sqrt(length)
            } else {
                Vec3::Y
            };
            let hit = BlastHit {
                source,
                attacker,
                target,
                collider: solid.entity,
                damage: harm,
                point,
                normal,
                centre,
                distance,
                share,
            };
            match out.iter_mut().find(|other| other.target == target) {
                Some(other) if other.damage.amount < harm.amount => *other = hit,
                Some(_) => {}
                None => out.push(hit),
            }
        }
    }
}

/// The point of a collider's shape nearest to `from` (`from` itself when it is inside).
#[inline]
fn nearest(solid: &Solid, from: Vec3) -> Vec3 {
    if solid.radius >= 0.0 {
        let out = from - solid.centre;
        let length = out.length_squared();
        if length <= solid.radius * solid.radius {
            return from;
        }
        return solid.centre + out * (solid.radius / sqrt(length));
    }
    from.clamp(solid.low, solid.high)
}

/// A [`Blast`] has hit a target: sent beside the [`HitLanded`] of the same hit, with
/// what only a blast knows. Read it to tell a blast's hits from a blade's, or for the
/// distance (a screen that shakes more the nearer the player was).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct BlastHit {
    /// The entity with the [`Blast`], or the one whose [`BlastOnHit`] or
    /// [`BlastOnDeath`] set it off.
    pub source: Entity,
    /// Who attacks: the blast's `owner`, or `source` when it has none.
    pub attacker: Entity,
    /// Who was hit: the collider's entity, or the owner its
    /// [`Hurtbox`](crate::Hurtbox) names.
    pub target: Entity,
    /// The entity whose collider was in the area.
    pub collider: Entity,
    /// What it does: the blast's damage times `share` (and the hurtbox's scale).
    pub damage: Damage,
    /// The point of the target's collider nearest to the middle.
    pub point: Vec3,
    /// The direction from the target's middle towards the blast's, length 1: the push
    /// is the other way.
    pub normal: Vec3,
    /// The blast's middle.
    pub centre: Vec3,
    /// Metres from the middle to `point`.
    pub distance: f32,
    /// The share of the damage the target took for that distance, 0 to 1
    /// ([`Blast::share_at`]).
    pub share: f32,
}

impl BlastHit {
    /// The [`HitLanded`] sent for this hit.
    #[inline]
    pub fn landed(&self) -> HitLanded {
        HitLanded {
            attacker: self.attacker,
            source: self.source,
            target: self.target,
            collider: self.collider,
            damage: self.damage,
            point: self.point,
            normal: self.normal,
        }
    }
}

/// A [`Blast`] has been applied: where, how large, and to how many. Sent once for each
/// application, also when nothing was in it: the place for the flash, the smoke, the
/// sound, the camera's shake.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Blasted {
    /// As [`BlastHit::source`].
    pub source: Entity,
    /// As [`BlastHit::attacker`].
    pub attacker: Entity,
    /// Its middle.
    pub centre: Vec3,
    /// How far it reached.
    pub radius: f32,
    /// Its damage at the middle.
    pub damage: Damage,
    /// How many targets it hit.
    pub hit: u16,
}

/// Nearer than this, in metres, a blast's middle is on its target.
const TOUCHING: f32 = 1e-4;

/// The late rank of the jobs that set blasts off: after the hit areas and the shots of
/// the frame (so that a blast born of a hit lands in the same frame), before the job
/// that scales hits by [`Resistance`](crate::Resistance) and the one that takes them
/// into [`Health`](crate::Health).
const AFTER_CONTACT: u8 = u8::MAX - 2;

#[inline]
fn messages(world: &mut DeferredWorld) {
    damage::message::<HitLanded>(world);
    damage::message::<BlastHit>(world);
    damage::message::<Blasted>(world);
}

#[inline]
fn enlist_blast(mut world: DeferredWorld, _: HookContext) {
    messages(&mut world);
    jobs::enlist_late_first::<Blast>(&mut world, AFTER_CONTACT, blast);
}

/// What every job here needs to apply a blast.
type Applying<'w, 's> = (
    Res<'w, Overlaps>,
    Sides<'w, 's>,
    Res<'w, Scenes>,
    Res<'w, Levels>,
    MessageWriter<'w, BlastHit>,
    MessageWriter<'w, Blasted>,
    Local<'s, Vec<BlastHit>>,
);

/// Applies `blast` at `centre` for `source`: finds its targets (left in `found`) and
/// sends the [`BlastHit`]s and the [`Blasted`]. The caller sends the [`HitLanded`]s.
#[inline]
fn apply(
    blast: &Blast,
    centre: Vec3,
    source: Entity,
    own: Option<&InLevel>,
    (overlaps, sides, scenes, levels, blast_hits, blasted, found): &mut Applying,
) {
    // The level: the entity's own, the one in play, or the only one there is.
    let level = if blast.walls.is_on() {
        damage::level_of(scenes, levels, own).or_else(|| match own {
            Some(_) => None,
            None => scenes.only_collision(),
        })
    } else {
        None
    };
    blast.targets(centre, source, overlaps, sides, level, found);
    for hit in found.iter() {
        blast_hits.write(*hit);
    }
    blasted.write(Blasted {
        source,
        attacker: blast.owner.unwrap_or(source),
        centre,
        radius: blast.radius,
        damage: blast.damage,
        hit: found.len() as u16,
    });
}

type Blasting<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static mut Blast,
            &'static GlobalTransform,
            Option<&'static InLevel>,
        ),
    >,
    Applying<'w, 's>,
    MessageWriter<'w, HitLanded>,
    Commands<'w, 's>,
);

/// The job of a game with a [`Blast`]: applies each one that is due, and removes those
/// that are over.
#[inline]
fn blast(world: &mut World, state: &mut State, delta: Duration) {
    jobs::with::<Blasting>(
        world,
        state,
        |(mut blasts, mut applying, mut hits, mut commands)| {
            let seconds = delta.as_secs_f32();
            for (entity, mut blast, at, own) in &mut blasts {
                // What the job keeps for itself is no change to the component.
                let blast = blast.bypass_change_detection();
                let due = if blast.begun {
                    blast.clock += seconds;
                    blast.age += seconds;
                    let due = blast.every > 0.0 && blast.clock + SLACK >= blast.every;
                    if due {
                        blast.clock -= blast.every;
                    }
                    due
                } else {
                    blast.begun = true;
                    true
                };
                if due {
                    apply(blast, at.translation(), entity, own, &mut applying);
                    for hit in applying.6.iter() {
                        hits.write(hit.landed());
                    }
                }
                // (Also ends one whose `every` or `life` is not a number.)
                if !(blast.every > 0.0 && blast.age + SLACK < blast.life) {
                    if blast.despawn {
                        commands.entity(entity).despawn();
                    } else {
                        commands.entity(entity).remove::<Blast>();
                    }
                }
            }
        },
    );
}

/// Sets a [`Blast`] off where its entity's hits land. Put it beside a
/// [`Hitbox`](crate::Hitbox), a [`Projectile`](crate::Projectile) or a
/// [`Shoot`](crate::Shoot) (the entity named as [`HitLanded::source`]):
///
/// - each [`HitLanded`] of the entity sets one off at the hit's point, in the same
///   frame, and its hits are taken into [`Health`](crate::Health) with the contact's;
/// - a projectile also sets one off where it ends ([`ProjectileStopped`]): at the
///   target that stopped it (once, not twice, at the point of the hit), at a wall (at
///   the ball's middle, its radius off the wall) and where its time ran out, unless
///   [`when_time_is_up`](BlastOnHit::when_time_is_up) is off.
///
/// ```ignore
/// // A burning blade: 10 where it cuts, and up to 6 of fire to everything within 2 m.
/// commands.spawn((
///     Hitbox::capsule(hilt, tip, 0.08, Damage::new(10.0)).owned_by(player),
///     BlastOnHit::new(Blast::new(2.0, Damage::new(6.0).of_kind(Damage::FIRE))),
///     HitboxWindow::events("hit_on", "hit_off"),
///     Transform::IDENTITY,
///     ChildOf(blade),
/// ));
/// ```
///
/// The blast attacks for its own [`owner`](Blast::owner) if it has one, otherwise for
/// the hit's attacker (the hit area's or the projectile's owner); a projectile that
/// ends without a hit has no attacker to hand on, so give a rocket's blast its owner.
/// The target of the contact is in the middle of the blast and takes it whole, on top
/// of the contact's own damage, unless [`spare_hit`](BlastOnHit::spare_hit) is on.
///
/// The blast is applied once: its `every`, `life` and `despawn` are not looked at. (For
/// a patch that burns on, read [`Blasted`] and spawn a [`Blast::burning`] there.)
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_on_hit, on_remove = keep_on_hit)]
pub struct BlastOnHit {
    /// The blast each hit sets off, as it would be on an entity at the hit's point.
    pub blast: Blast,
    /// Whether the target the contact hit is left out of the blast: off.
    pub spare_hit: bool,
    /// Whether a projectile whose time runs out in the air bursts there: on.
    pub when_time_is_up: bool,
}

impl BlastOnHit {
    /// Sets `blast` off at each hit.
    #[inline]
    pub const fn new(blast: Blast) -> BlastOnHit {
        BlastOnHit {
            blast,
            spare_hit: false,
            when_time_is_up: true,
        }
    }

    /// The same, with the blast not hurting the one the contact hit.
    #[inline]
    pub const fn sparing_the_one_hit(mut self) -> BlastOnHit {
        self.spare_hit = true;
        self
    }

    /// The same, with a projectile whose time runs out ending without a blast.
    #[inline]
    pub const fn only_on_contact(mut self) -> BlastOnHit {
        self.when_time_is_up = false;
        self
    }
}

/// The [`BlastOnHit`]s of entities that have just gone, until the job has looked at
/// the frame's messages: a projectile is despawned before the job that answers its
/// end runs.
#[derive(Resource)]
struct Departed(Vec<(Entity, BlastOnHit, Option<InLevel>)>);

/// How many [`Departed`] are kept: the rockets that end in one frame. (More: the rest
/// end without a blast.)
const DEPARTED: usize = 16;

#[inline]
fn enlist_on_hit(mut world: DeferredWorld, _: HookContext) {
    messages(&mut world);
    if !world.contains_resource::<Departed>() {
        world.commands().queue(|world: &mut World| {
            if !world.contains_resource::<Departed>() {
                world.insert_resource(Departed(Vec::with_capacity(DEPARTED)));
            }
        });
    }
    jobs::enlist_late_first::<BlastOnHit>(&mut world, AFTER_CONTACT, blast_on_hit);
}

#[inline]
fn keep_on_hit(mut world: DeferredWorld, context: HookContext) {
    let entity = context.entity;
    let Some(on_hit) = world.get::<BlastOnHit>(entity).copied() else {
        return;
    };
    let level = world.get::<InLevel>(entity).copied();
    if let Some(mut departed) = world.get_resource_mut::<Departed>()
        && departed.0.len() < DEPARTED
    {
        departed.0.push((entity, on_hit, level));
    }
}

type OnHits<'w, 's> = (
    MessageMutator<'w, 's, HitLanded>,
    // Looked for, not asked for: the first `Projectile` makes the message known, and
    // a game without one (a burning blade only) has no code for it.
    Option<Res<'w, Messages<ProjectileStopped>>>,
    Local<'s, MessageCursor<ProjectileStopped>>,
    Query<'w, 's, (&'static BlastOnHit, Option<&'static InLevel>)>,
    ResMut<'w, Departed>,
    Applying<'w, 's>,
    Local<'s, (Vec<HitLanded>, Vec<ProjectileStopped>)>,
);

/// The job of a game with a [`BlastOnHit`]: answers the frame's hits and ended
/// projectiles.
#[inline]
fn blast_on_hit(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<OnHits>(
        world,
        state,
        |(mut hits, stops, mut stops_read, on_hits, mut departed, mut applying, mut kept)| {
            let (landed, stopped) = &mut *kept;
            landed.clear();
            stopped.clear();
            landed.extend(hits.read().map(|hit| *hit));
            if let Some(stops) = &stops {
                stopped.extend(stops_read.read(stops).copied());
            }
            let find = |entity: Entity| {
                on_hits
                    .get(entity)
                    .map(|(on_hit, level)| (*on_hit, level.copied()))
                    .ok()
                    .or_else(|| {
                        departed
                            .0
                            .iter()
                            .find(|(gone, ..)| *gone == entity)
                            .map(|(_, on_hit, level)| (*on_hit, *level))
                    })
            };
            for stop in stopped.iter() {
                let Some((on_hit, level)) = find(stop.projectile) else {
                    continue;
                };
                if stop.by == StoppedBy::Time && !on_hit.when_time_is_up {
                    continue;
                }
                let mut blast = on_hit.blast;
                let mut centre = stop.at;
                // The hit that stopped it says where on the target, who attacks, and
                // whom to spare.
                if let StoppedBy::Target(target) = stop.by {
                    if let Some(hit) = landed
                        .iter()
                        .find(|hit| hit.source == stop.projectile && hit.target == target)
                    {
                        centre = hit.point;
                        blast.owner = blast.owner.or(Some(hit.attacker));
                    }
                    if on_hit.spare_hit {
                        blast.spare = Some(target);
                    }
                }
                apply(
                    &blast,
                    centre,
                    stop.projectile,
                    level.as_ref(),
                    &mut applying,
                );
                for hit in applying.6.iter() {
                    hits.write(hit.landed());
                }
            }
            for hit in landed.iter() {
                // (The hit that stopped a projectile has been answered above.)
                if stopped.iter().any(|stop| {
                    stop.projectile == hit.source && stop.by == StoppedBy::Target(hit.target)
                }) {
                    continue;
                }
                let Some((on_hit, level)) = find(hit.source) else {
                    continue;
                };
                let mut blast = on_hit.blast;
                blast.owner = blast.owner.or(Some(hit.attacker));
                if on_hit.spare_hit {
                    blast.spare = Some(hit.target);
                }
                apply(&blast, hit.point, hit.source, level.as_ref(), &mut applying);
                for hit in applying.6.iter() {
                    hits.write(hit.landed());
                }
            }
            // The hits written here are not this job's to answer next frame.
            hits.clear();
            departed.0.clear();
        },
    );
}

/// Sets a [`Blast`] off when the entity's [`Health`](crate::Health) reaches zero
/// ([`Died`]): a barrel, a mine, an enemy that goes up.
///
/// ```ignore
/// commands.spawn((
///     Health::new(10.0),
///     Collider::sphere(0.5),
///     BlastOnDeath::new(Blast::new(4.0, Damage::new(30.0).of_kind(Damage::FIRE))),
///     DespawnOnDeath::after(0.0),
///     Transform::from_translation(place),
/// ));
/// ```
///
/// It bursts in the frame after the one it died in, where it then is, before a
/// [`DespawnOnDeath`](crate::DespawnOnDeath) of no seconds removes it. So a row of
/// barrels goes up one frame after the other, not all in one.
///
/// The blast attacks for its own [`owner`](Blast::owner) if it has one, otherwise for
/// the entity itself: it hurts every side, the one that killed it too.
/// The blast is applied once: its `every`, `life` and `despawn` are not looked at.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_on_death)]
pub struct BlastOnDeath {
    /// The blast, as it would be on an entity at this one's place.
    pub blast: Blast,
    /// Its middle, from the entity's place, in the entity's own space.
    pub offset: Vec3,
}

impl BlastOnDeath {
    /// Bursts with `blast` when it dies.
    #[inline]
    pub const fn new(blast: Blast) -> BlastOnDeath {
        BlastOnDeath {
            blast,
            offset: Vec3::ZERO,
        }
    }

    /// The same, with the blast's middle moved from the entity's place.
    #[inline]
    pub const fn with_offset(mut self, offset: Vec3) -> BlastOnDeath {
        self.offset = offset;
        self
    }
}

#[inline]
fn enlist_on_death(mut world: DeferredWorld, _: HookContext) {
    messages(&mut world);
    jobs::enlist::<BlastOnDeath>(&mut world, blast_on_death);
}

type OnDeaths<'w, 's> = (
    // Looked for, not asked for: the first `Health` makes the message known, and
    // nothing dies in a game without one.
    Option<Res<'w, Messages<Died>>>,
    Local<'s, MessageCursor<Died>>,
    Query<
        'w,
        's,
        (
            &'static BlastOnDeath,
            &'static GlobalTransform,
            Option<&'static InLevel>,
        ),
    >,
    Applying<'w, 's>,
    MessageWriter<'w, HitLanded>,
);

/// The job of a game with a [`BlastOnDeath`]: answers the deaths sent up to now. With
/// the reactions, after the game's `Update`: before the entity can be despawned for
/// having died.
#[inline]
fn blast_on_death(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<OnDeaths>(
        world,
        state,
        |(deaths, mut read, on_deaths, mut applying, mut hits)| {
            let Some(deaths) = deaths else {
                return;
            };
            for died in read.read(&deaths) {
                let Ok((on_death, at, own)) = on_deaths.get(died.entity) else {
                    continue;
                };
                let centre = at.transform_point(on_death.offset);
                apply(&on_death.blast, centre, died.entity, own, &mut applying);
                for hit in applying.6.iter() {
                    hits.write(hit.landed());
                }
            }
        },
    );
}

/// The blast a set of properties describes: `radius` from the property that names the
/// component, the rest from those beside it. `BlastDamage` (at the middle, 1 unless
/// set), `BlastKind`, `BlastKnock`, `BlastInner` (metres of whole damage), `BlastEdge`
/// (the share left at the edge), `BlastFalloff` (`none`, `linear` or `smooth`),
/// `BlastMask` (which collider layers; all unless set), `BlastWalls` (on: the level
/// shelters), and for a [`Blast`] itself `BlastEvery` and `BlastLife` (seconds).
#[inline]
fn from_properties(radius: f32, all: &Properties) -> Blast {
    let number = |name| all.number(name);
    let mut harm = Damage::new(number("BlastDamage").unwrap_or(1.0))
        .with_knock(number("BlastKnock").unwrap_or(0.0));
    harm.kind = number("BlastKind").unwrap_or(0.0) as u8;
    let mut blast = Blast::new(radius, harm)
        .with_inner(number("BlastInner").unwrap_or(0.0))
        .with_edge(number("BlastEdge").unwrap_or(0.0));
    if let Some(falloff) = all.text("BlastFalloff") {
        blast.falloff = if falloff.eq_ignore_ascii_case("none") {
            Falloff::None
        } else if falloff.eq_ignore_ascii_case("smooth") {
            Falloff::Smooth
        } else {
            Falloff::Linear
        };
    }
    if let Some(mask) = number("BlastMask") {
        blast.filter = HitFilter::mask(mask as u16);
    }
    if all.on("BlastWalls") {
        blast.walls = BlastWalls::LEVEL;
    }
    blast
}

/// `app.property::<Blast>("Blast")`: an area that hurts from the moment the object is
/// spawned. The property's number is the radius in metres; `BlastEvery` beside it the
/// seconds between two applications and `BlastLife` for how long (without them it is
/// applied once and the object is gone: a mine that goes off as the level starts is
/// seldom wanted, so give a burning patch its `BlastEvery`). The object stays when the
/// blast is over. The other properties are those of [`BlastOnDeath`].
impl crate::FromProperty for Blast {
    #[inline]
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let mut blast = from_properties(value.number()?, all).kept();
        if let Some(every) = all.number("BlastEvery") {
            blast = blast.burning(every, all.number("BlastLife").unwrap_or(f32::INFINITY));
        }
        Some(blast)
    }
}

/// `app.property::<BlastOnDeath>("BlastOnDeath")`: the object bursts when it dies. The
/// property's number is the radius in metres; beside it `BlastDamage` (at the middle,
/// 1 unless set), `BlastKind`, `BlastKnock`, `BlastInner`, `BlastEdge`, `BlastFalloff`
/// (`none`, `linear` or `smooth`), `BlastMask` (which collider layers it hits; all
/// unless set) and `BlastWalls` (on: the level's walls shelter).
impl crate::FromProperty for BlastOnDeath {
    #[inline]
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        Some(BlastOnDeath::new(from_properties(value.number()?, all)))
    }
}

/// `app.property::<BlastOnHit>("BlastOnHit")`: on an object with a `Hitbox`, each hit
/// sets a blast off. The property's number is the radius; the properties beside it are
/// those of [`BlastOnDeath`], and `BlastSpareHit` (on: the one the blade hit is left
/// out of the blast).
impl crate::FromProperty for BlastOnHit {
    #[inline]
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let mut on_hit = BlastOnHit::new(from_properties(value.number()?, all));
        on_hit.spare_hit = all.on("BlastSpareHit");
        Some(on_hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collide::Collider;
    use crate::damage::testing::{frame, sent, world};
    use crate::damage::{Health, Hurt, Hurtbox, Team};
    use crate::hitbox::Hitbox;
    use crate::projectile::Projectile;
    use crate::reactions::{DespawnOnDeath, KnockOnHit};
    use crate::resist::Resistance;
    use crate::{FromProperty, OnHit};
    use alloc::string::String;
    use bevy_transform::components::Transform;

    const FRAME: f32 = 0.02;
    const FIRE: Damage = Damage::new(40.0).of_kind(Damage::FIRE);

    /// A ball of `radius` with 100 health.
    fn dummy(world: &mut World, at: Vec3, radius: f32) -> Entity {
        world
            .spawn((
                Health::new(100.0),
                Collider::sphere(radius),
                Transform::from_translation(at),
                GlobalTransform::IDENTITY,
            ))
            .id()
    }

    fn at(world: &mut World, place: Vec3, what: impl Bundle) -> Entity {
        let id = world
            .spawn((
                what,
                Transform::from_translation(place),
                GlobalTransform::IDENTITY,
            ))
            .id();
        world.flush();
        id
    }

    fn health(world: &World, entity: Entity) -> f32 {
        world
            .get::<Health>(entity)
            .map_or(-1.0, |health| health.now)
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    /// A wall across the x axis at `x`, from the floor to four metres, eight wide.
    fn wall(world: &mut World, x: f32) -> InLevel {
        let corners = [
            Vec3::new(x, 0.0, -4.0),
            Vec3::new(x, 0.0, 4.0),
            Vec3::new(x, 4.0, 4.0),
            Vec3::new(x, 4.0, -4.0),
        ];
        let triangles = alloc::vec![
            [corners[0], corners[1], corners[2]],
            [corners[0], corners[2], corners[3]],
        ];
        InLevel(
            world
                .resource_mut::<Scenes>()
                .add_collision(Collision::from_triangles(triangles)),
        )
    }

    /// A blast born of a hit has its middle on its target's surface, give or take a
    /// rounding: the target takes the whole.
    #[test]
    fn a_hair_from_the_surface_is_no_distance() {
        for (gap, whole) in [(0.0, true), (2e-7, true), (5e-5, true), (0.01, false)] {
            let mut world = world();
            let target = dummy(&mut world, Vec3::new(1.0 + gap, 0.0, 0.0), 1.0);
            world.spawn((Blast::new(3.0, FIRE), Transform::IDENTITY));
            frame(&mut world, FRAME);
            let hits = sent::<BlastHit>(&world);
            assert_eq!(hits.len(), 1, "{gap}");
            assert_eq!(hits[0].target, target);
            assert_eq!(hits[0].damage.amount == FIRE.amount, whole, "{gap}");
        }
    }

    #[test]
    fn the_share_falls_from_the_inner_radius_to_the_edge() {
        let plain = Blast::new(6.0, FIRE).with_inner(2.0);
        // The middle, the inner radius, half way, the edge, outside.
        let shares = |blast: Blast| [0.0, 2.0, 4.0, 6.0, 6.01].map(|d| blast.share_at(d));
        assert_eq!(
            shares(plain),
            [Some(1.0), Some(1.0), Some(0.5), Some(0.0), None]
        );
        assert_eq!(
            shares(plain.with_falloff(Falloff::None)),
            [Some(1.0), Some(1.0), Some(1.0), Some(1.0), None]
        );
        assert_eq!(
            shares(plain.with_falloff(Falloff::Smooth)),
            [Some(1.0), Some(1.0), Some(0.5), Some(0.0), None]
        );
        // The S is above the line near the middle and below it near the edge.
        let smooth = plain.with_falloff(Falloff::Smooth);
        assert!(near(smooth.share_at(3.0).unwrap(), 0.84375));
        assert!(near(smooth.share_at(5.0).unwrap(), 0.15625));
        assert_eq!(plain.share_at(3.0), Some(0.75));
        // A quarter is left at the edge: half way out, five eighths.
        assert_eq!(
            shares(plain.with_edge(0.25)),
            [Some(1.0), Some(1.0), Some(0.625), Some(0.25), None]
        );
        // No radius, or an inner radius as large as the whole: nothing is divided by 0.
        assert_eq!(Blast::new(0.0, FIRE).share_at(0.0), Some(1.0));
        assert_eq!(
            Blast::new(2.0, FIRE).with_inner(2.0).share_at(2.0),
            Some(1.0)
        );
        assert_eq!(Blast::new(f32::NAN, FIRE).share_at(1.0), None);
    }

    #[test]
    fn a_blast_hurts_each_target_once_by_its_distance_and_is_gone() {
        let mut world = world();
        // Balls of half a metre: their near sides are 0, 1, 2, 3, 4 and 5 m away.
        let row: Vec<_> = [0.0, 1.5, 2.5, 3.5, 4.5, 5.5]
            .iter()
            .map(|&x| dummy(&mut world, Vec3::new(x, 0.0, 0.0), 0.5))
            .collect();
        frame(&mut world, FRAME);
        let bomb = at(
            &mut world,
            Vec3::ZERO,
            Blast::new(4.0, FIRE.with_knock(8.0)).with_inner(1.0),
        );
        frame(&mut world, FRAME);
        let left: Vec<_> = row.iter().map(|&target| health(&world, target)).collect();
        let wanted = [
            60.0,
            60.0,
            100.0 - 40.0 * 2.0 / 3.0,
            100.0 - 40.0 / 3.0,
            100.0,
            100.0,
        ];
        assert!(
            left.iter().zip(wanted).all(|(&a, b)| near(a, b)),
            "{left:?}"
        );
        // The one whose near side is exactly at the edge is hit, with nothing.
        let hits = sent::<BlastHit>(&world);
        assert_eq!(hits.len(), 5);
        assert!(
            hits.iter()
                .any(|hit| hit.target == row[4] && hit.damage.amount == 0.0 && hit.share == 0.0)
        );
        let third = hits.iter().find(|hit| hit.target == row[2]).unwrap();
        assert!(near(third.distance, 2.0) && near(third.share, 2.0 / 3.0));
        assert!(near(third.point.x, 2.0) && third.centre == Vec3::ZERO);
        assert_eq!(third.source, bomb);
        // Every one has its `HitLanded`, the same hit.
        let landed = sent::<HitLanded>(&world);
        assert_eq!(landed.len(), 5);
        assert!(
            hits.iter()
                .zip(&landed)
                .all(|(hit, landed)| hit.landed() == *landed)
        );
        assert_eq!(
            sent::<Blasted>(&world),
            [Blasted {
                source: bomb,
                attacker: bomb,
                centre: Vec3::ZERO,
                radius: 4.0,
                damage: FIRE.with_knock(8.0),
                hit: 5,
            }]
        );
        // Applied once: the entity is gone, and nothing more happens.
        assert!(world.get_entity(bomb).is_err());
        for _ in 0..5 {
            frame(&mut world, FRAME);
        }
        assert_eq!(sent::<HitLanded>(&world).len(), 5);
        assert_eq!(health(&world, row[0]), 60.0);
    }

    #[test]
    fn a_large_target_is_caught_by_its_near_side() {
        let mut world = world();
        // A box 4 m wide whose middle is 5 m away: its near side is at 3 m.
        let crate_ = world
            .spawn((
                Health::new(100.0),
                Collider::cuboid(Vec3::new(2.0, 1.0, 1.0)),
                Transform::from_xyz(5.0, 0.0, 0.0),
                GlobalTransform::IDENTITY,
            ))
            .id();
        // And a small one at the same place: out of reach.
        let small = dummy(&mut world, Vec3::new(5.0, 0.0, 3.0), 0.2);
        frame(&mut world, FRAME);
        at(&mut world, Vec3::ZERO, Blast::new(4.0, FIRE));
        frame(&mut world, FRAME);
        assert!(near(health(&world, crate_), 90.0));
        assert_eq!(health(&world, small), 100.0);
        let hit = sent::<BlastHit>(&world)[0];
        assert!(near(hit.distance, 3.0) && near(hit.point.x, 3.0));
    }

    #[test]
    fn its_own_side_and_its_owner_are_not_hurt_unless_it_says_so() {
        let mut world = world();
        let owner = dummy(&mut world, Vec3::new(1.0, 0.0, 0.0), 0.5);
        let friend = dummy(&mut world, Vec3::new(-1.0, 0.0, 0.0), 0.5);
        let enemy = dummy(&mut world, Vec3::new(0.0, 0.0, 1.0), 0.5);
        let spared = dummy(&mut world, Vec3::new(0.0, 0.0, -1.0), 0.5);
        let hidden = world
            .spawn((
                Health::new(100.0),
                Collider::sphere(0.5).with_layers(4, 0),
                Transform::from_xyz(0.0, 1.0, 0.0),
                GlobalTransform::IDENTITY,
            ))
            .id();
        world.entity_mut(owner).insert(Team(1));
        world.entity_mut(friend).insert(Team(1));
        world.entity_mut(enemy).insert(Team(2));
        frame(&mut world, FRAME);
        let blast = Blast::new(3.0, FIRE)
            .with_falloff(Falloff::None)
            .with_filter(HitFilter::mask(1))
            .owned_by(owner)
            .sparing(spared);
        at(&mut world, Vec3::ZERO, blast);
        frame(&mut world, FRAME);
        let left = |world: &World| [owner, friend, enemy, spared, hidden].map(|e| health(world, e));
        assert_eq!(left(&world), [100.0, 100.0, 60.0, 100.0, 100.0]);
        assert_eq!(sent::<HitLanded>(&world)[0].attacker, owner);
        // Hurting its owner: the owner, not the owner's friend.
        at(&mut world, Vec3::ZERO, blast.hurting_owner());
        frame(&mut world, FRAME);
        assert_eq!(left(&world), [60.0, 100.0, 20.0, 100.0, 100.0]);
        // With no owner, the blast's own team is the one looked at.
        at(
            &mut world,
            Vec3::ZERO,
            (Blast::new(3.0, Damage::new(1.0)), Team(2)),
        );
        frame(&mut world, FRAME);
        assert_eq!(health(&world, enemy), 20.0);
        assert!(health(&world, owner) < 60.0);
    }

    #[test]
    fn the_parts_of_one_target_count_once_the_one_that_takes_most() {
        let mut world = world();
        let body = dummy(&mut world, Vec3::new(2.0, 0.0, 0.0), 0.5);
        // A head further away that takes twice, and a shield nearer that takes none.
        for (x, scale) in [(3.0, 2.0), (1.0, 0.0)] {
            world.spawn((
                Hurtbox::of(body).scaled(scale),
                Collider::sphere(0.5),
                Transform::from_xyz(x, 0.0, 0.0),
                GlobalTransform::IDENTITY,
            ));
        }
        frame(&mut world, FRAME);
        at(&mut world, Vec3::ZERO, Blast::new(5.0, Damage::new(50.0)));
        frame(&mut world, FRAME);
        // The body 1.5 m away: 35. The head 2.5 m away: 25 × 2 = 50. The shield: 0.
        let hits = sent::<HitLanded>(&world);
        assert_eq!(hits.len(), 1);
        assert!(near(hits[0].damage.amount, 50.0) && hits[0].target == body);
        assert!(near(health(&world, body), 50.0));
    }

    #[test]
    fn a_burning_area_is_applied_again_and_again_and_then_ends() {
        let mut world = world();
        let target = dummy(&mut world, Vec3::new(1.0, 0.0, 0.0), 0.5);
        frame(&mut world, FRAME);
        let patch = at(
            &mut world,
            Vec3::ZERO,
            Blast::new(2.0, Damage::new(5.0))
                .with_falloff(Falloff::None)
                .burning(0.1, 0.4)
                .kept(),
        );
        // At once, then every five frames for twenty: five times.
        let mut when = Vec::new();
        for step in 0..40 {
            let before = sent::<HitLanded>(&world).len();
            frame(&mut world, FRAME);
            if sent::<HitLanded>(&world).len() > before {
                when.push(step);
            }
        }
        assert_eq!(when, [0, 5, 10, 15, 20]);
        assert_eq!(health(&world, target), 75.0);
        assert_eq!(sent::<Blasted>(&world).len(), 5);
        // Kept: the entity is there, without the component.
        assert!(world.get_entity(patch).is_ok() && world.get::<Blast>(patch).is_none());
        // Not kept, without end: still there after a long while.
        let fire = at(&mut world, Vec3::ZERO, {
            let mut blast = Blast::new(2.0, Damage::new(1.0));
            blast.every = 0.1;
            blast
        });
        for _ in 0..40 {
            frame(&mut world, FRAME);
        }
        assert!(world.get::<Blast>(fire).is_some());
        assert!(health(&world, target) < 70.0);
    }

    #[test]
    fn the_push_is_away_from_the_middle_and_falls_off_the_same_way() {
        let mut world = world();
        let near_one = dummy(&mut world, Vec3::new(1.5, 0.0, 0.0), 0.5);
        let far_one = dummy(&mut world, Vec3::new(0.0, 0.0, -3.5), 0.5);
        world.entity_mut(near_one).insert(KnockOnHit::new(1.0));
        world.entity_mut(far_one).insert(KnockOnHit::new(0.5));
        frame(&mut world, FRAME);
        at(
            &mut world,
            Vec3::ZERO,
            Blast::new(4.0, Damage::new(10.0).with_knock(8.0)),
        );
        frame(&mut world, FRAME);
        let hits = sent::<HitLanded>(&world);
        let hit = |target| *hits.iter().find(|hit| hit.target == target).unwrap();
        // 1 m and 3 m from the middle: three quarters and one quarter of the push.
        assert!(near(hit(near_one).damage.knock, 6.0) && near(hit(far_one).damage.knock, 2.0));
        assert!(hit(near_one).normal.distance(Vec3::NEG_X) < 1e-4);
        assert!(hit(far_one).normal.distance(Vec3::Z) < 1e-4);
        // The reaction answers in the next frame: each is pushed away from the middle.
        frame(&mut world, FRAME);
        let push = |world: &World, entity| world.get::<KnockOnHit>(entity).unwrap().velocity;
        assert!(push(&world, near_one).x > 4.0 && push(&world, near_one).z == 0.0);
        assert!(push(&world, far_one).z < -0.5 && push(&world, far_one).x == 0.0);
        let moved = |world: &World, entity| world.get::<Transform>(entity).unwrap().translation;
        assert!(moved(&world, near_one).x > 1.5 && moved(&world, far_one).z < -3.5);
        // A blast in the very middle of a thing pushes it up, not nowhere.
        let on = dummy(&mut world, Vec3::new(20.0, 0.0, 0.0), 0.5);
        frame(&mut world, FRAME);
        at(
            &mut world,
            Vec3::new(20.0, 0.0, 0.0),
            Blast::new(1.0, Damage::new(1.0).with_knock(1.0)),
        );
        frame(&mut world, FRAME);
        let hits = sent::<HitLanded>(&world);
        assert_eq!(
            hits.iter().find(|hit| hit.target == on).unwrap().normal,
            Vec3::Y
        );
    }

    #[test]
    fn walls_shelter_only_when_asked() {
        let mut world = world();
        let level = wall(&mut world, 2.0);
        let open = dummy(&mut world, Vec3::new(-3.0, 1.0, 0.0), 0.5);
        let behind = dummy(&mut world, Vec3::new(3.0, 1.0, 0.0), 0.5);
        frame(&mut world, FRAME);
        let blast = Blast::new(5.0, FIRE).with_falloff(Falloff::None);
        let centre = Vec3::new(0.0, 1.0, 0.0);
        // Walls off: both. (The level is named, and not looked at.)
        at(&mut world, centre, (blast, level));
        frame(&mut world, FRAME);
        assert_eq!((health(&world, open), health(&world, behind)), (60.0, 60.0));
        // Walls on: the one behind the wall is spared.
        at(&mut world, centre, (blast.blocked_by_walls(), level));
        frame(&mut world, FRAME);
        assert_eq!((health(&world, open), health(&world, behind)), (20.0, 60.0));
        // Walls on and no level named: the only one there is is found.
        at(&mut world, centre, blast.blocked_by_walls());
        frame(&mut world, FRAME);
        assert_eq!((health(&world, open), health(&world, behind)), (0.0, 60.0));
        // A second level, and none named: which one is not known, and nothing shelters.
        wall(&mut world, -50.0);
        at(&mut world, centre, blast.blocked_by_walls());
        frame(&mut world, FRAME);
        assert_eq!(health(&world, behind), 20.0);
        assert!(BlastWalls::LEVEL.is_on() && !BlastWalls::OFF.is_on());
        assert!(BlastWalls::LEVEL != BlastWalls::default());
    }

    #[test]
    fn a_resistance_scales_the_kinds_it_names() {
        let mut world = world();
        let plain = dummy(&mut world, Vec3::new(1.0, 0.0, 0.0), 0.5);
        let proof = dummy(&mut world, Vec3::new(-1.0, 0.0, 0.0), 0.5);
        let weak = dummy(&mut world, Vec3::new(0.0, 0.0, 1.0), 0.5);
        world
            .entity_mut(proof)
            .insert(Resistance::NONE.taking(Damage::FIRE, 0.25));
        world
            .entity_mut(weak)
            .insert(Resistance::NONE.taking(Damage::FIRE, 2.0).taking(200, 0.0));
        frame(&mut world, FRAME);
        let blast = Blast::new(3.0, FIRE).with_falloff(Falloff::None);
        at(&mut world, Vec3::ZERO, blast);
        frame(&mut world, FRAME);
        let left = |world: &World| [plain, proof, weak].map(|e| health(world, e));
        assert_eq!(left(&world), [60.0, 90.0, 20.0]);
        // `Hurt` says what was taken after resistance.
        let hurts = sent::<Hurt>(&world);
        let taken = |target| {
            hurts
                .iter()
                .find(|hurt| hurt.target == target)
                .unwrap()
                .damage
        };
        assert_eq!(taken(proof).amount, 10.0);
        assert_eq!(taken(proof).kind, Damage::FIRE);
        // Another kind is taken as it comes, and so is a kind past those it has room for.
        let mut physical = blast;
        physical.damage = Damage::new(10.0);
        at(&mut world, Vec3::ZERO, physical);
        frame(&mut world, FRAME);
        assert_eq!(left(&world), [50.0, 80.0, 10.0]);
        physical.damage = Damage::new(5.0).of_kind(200);
        at(&mut world, Vec3::ZERO, physical);
        frame(&mut world, FRAME);
        assert_eq!(left(&world), [45.0, 75.0, 5.0]);
        assert_eq!(Resistance::default().share_of(Damage::FIRE), 1.0);
        assert_eq!((Damage::PHYSICAL, Damage::new(1.0).kind), (0, 0));
    }

    #[test]
    fn a_dead_target_is_not_hurt_again() {
        let mut world = world();
        let target = dummy(&mut world, Vec3::new(1.0, 0.0, 0.0), 0.5);
        frame(&mut world, FRAME);
        let blast = Blast::new(3.0, Damage::new(70.0)).with_falloff(Falloff::None);
        for _ in 0..3 {
            at(&mut world, Vec3::ZERO, blast);
            frame(&mut world, FRAME);
        }
        // Three hits met it; two counted; it died once.
        assert_eq!(sent::<HitLanded>(&world).len(), 3);
        assert_eq!(sent::<Hurt>(&world).len(), 2);
        assert_eq!(sent::<Died>(&world).len(), 1);
        assert_eq!(health(&world, target), 0.0);
    }

    #[test]
    fn a_blade_with_a_blast_lands_both_in_the_frame_of_the_contact() {
        let mut world = world();
        // The reaction first, then the health, then the blade: the order they are put
        // on the lists in does not decide the order in the frame.
        let touched = world
            .spawn((
                Resistance::NONE.taking(Damage::FIRE, 0.5),
                Health::new(100.0),
                Collider::sphere(0.5),
                Transform::from_xyz(0.0, 0.0, -1.5),
                GlobalTransform::IDENTITY,
            ))
            .id();
        let beside = dummy(&mut world, Vec3::new(1.5, 0.0, -1.0), 0.5);
        let far = dummy(&mut world, Vec3::new(6.0, 0.0, -1.0), 0.5);
        let player = dummy(&mut world, Vec3::new(0.0, 0.0, 0.5), 0.5);
        let fire = Blast::new(2.0, Damage::new(20.0).of_kind(Damage::FIRE));
        let blade = world
            .spawn((
                BlastOnHit::new(fire),
                Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * 1.2, 0.05, Damage::new(10.0))
                    .with_sweep(0)
                    .owned_by(player),
                Transform::IDENTITY,
                GlobalTransform::IDENTITY,
            ))
            .id();
        frame(&mut world, FRAME);
        assert_eq!(sent::<HitLanded>(&world).len(), 0);
        world.get_mut::<Hitbox>(blade).unwrap().active = true;
        frame(&mut world, FRAME);
        // One frame: the blade's 10 and the whole of the fire (halved) on the one it
        // touched; the fire by distance on the one beside; nothing on the one far off
        // or on the player, who is within reach of the fire.
        // The contact is the blade's tip, which is inside the ball it touched.
        let contact = Vec3::new(0.0, 0.0, -1.2);
        let gap = Vec3::new(1.5, 0.0, -1.0).distance(contact) - 0.5;
        assert!(near(health(&world, touched), 100.0 - 10.0 - 20.0 * 0.5));
        assert!(near(
            health(&world, beside),
            100.0 - 20.0 * (1.0 - gap / 2.0)
        ));
        assert_eq!(
            (health(&world, far), health(&world, player)),
            (100.0, 100.0)
        );
        let hits = sent::<HitLanded>(&world);
        assert_eq!(hits.len(), 3);
        // The contact first, then the blast's; all by the player, from the blade.
        assert_eq!(hits[0].damage, Damage::new(10.0));
        assert!(
            hits.iter()
                .all(|hit| hit.attacker == player && hit.source == blade)
        );
        let blasted = sent::<Blasted>(&world);
        assert_eq!(blasted.len(), 1);
        assert!(blasted[0].centre.distance(contact) < 1e-4 && blasted[0].hit == 2);
        // The swing goes on: no second hit, so no second blast; and the blast's own
        // hits set none off.
        for _ in 0..5 {
            frame(&mut world, FRAME);
        }
        assert_eq!(sent::<HitLanded>(&world).len(), 3);
        assert_eq!(sent::<Blasted>(&world).len(), 1);
        // The next swing, sparing the one the blade hits.
        world.get_mut::<Hitbox>(blade).unwrap().active = false;
        world.get_mut::<BlastOnHit>(blade).unwrap().spare_hit = true;
        frame(&mut world, FRAME);
        world.get_mut::<Hitbox>(blade).unwrap().active = true;
        frame(&mut world, FRAME);
        assert!(near(health(&world, touched), 70.0));
        assert_eq!(sent::<HitLanded>(&world).len(), 5);
    }

    #[test]
    fn a_rocket_bursts_where_it_ends_once() {
        let mut world = world();
        let level = wall(&mut world, 0.0);
        // The wall is across x = 0; the rockets fly along +x from x = −10.
        let by_wall = dummy(&mut world, Vec3::new(-1.5, 1.0, 0.0), 0.5);
        frame(&mut world, FRAME);
        let blast = Blast::new(3.0, FIRE);
        let rocket = |world: &mut World, from: Vec3, on_hit: BlastOnHit, round: Projectile| {
            let id = world
                .spawn((
                    round,
                    on_hit,
                    level,
                    Transform::from_translation(from),
                    GlobalTransform::IDENTITY,
                ))
                .id();
            world.flush();
            id
        };
        let round = Projectile::new(Vec3::X * 50.0, Damage::new(5.0)).with_radius(0.1);
        // Over the dummy's head, into the wall: despawned there, and it bursts there.
        let first = rocket(
            &mut world,
            Vec3::new(-10.0, 3.0, 0.0),
            BlastOnHit::new(blast),
            round,
        );
        for _ in 0..15 {
            frame(&mut world, FRAME);
        }
        assert!(world.get_entity(first).is_err());
        let blasted = sent::<Blasted>(&world);
        assert_eq!(blasted.len(), 1);
        assert!(near(blasted[0].centre.x, -0.1) && blasted[0].source == first);
        // The dummy's nearest point is 1.94 m from there (1.4 along, 2 down, less its
        // half metre).
        let hit = sent::<BlastHit>(&world)[0];
        assert!(hit.target == by_wall && near(hit.share, 1.0 - hit.distance / 3.0));
        assert!(near(hit.distance, sqrt(1.4 * 1.4 + 4.0) - 0.5));
        let after_first = health(&world, by_wall);
        assert!(near(after_first, 100.0 - 40.0 * hit.share));
        // Into the dummy: the contact's 5 and one blast, not two; by the owner.
        let owner = world.spawn_empty().id();
        rocket(
            &mut world,
            Vec3::new(-10.0, 1.0, 0.0),
            BlastOnHit::new(blast),
            round.owned_by(owner),
        );
        for _ in 0..15 {
            frame(&mut world, FRAME);
        }
        assert_eq!(sent::<Blasted>(&world).len(), 2);
        assert!(near(health(&world, by_wall), after_first - 5.0 - 40.0));
        assert_eq!(sent::<Blasted>(&world)[1].attacker, owner);
        // Its time runs out in the air: a blast there, unless it is told not to.
        let short = Projectile::new(Vec3::X * 50.0, Damage::new(5.0)).with_life(0.05);
        let high = Vec3::new(-20.0, 3.0, 0.0);
        rocket(
            &mut world,
            high,
            BlastOnHit::new(blast).only_on_contact(),
            short,
        );
        for _ in 0..6 {
            frame(&mut world, FRAME);
        }
        assert_eq!(sent::<Blasted>(&world).len(), 2);
        rocket(&mut world, high, BlastOnHit::new(blast), short);
        for _ in 0..6 {
            frame(&mut world, FRAME);
        }
        assert_eq!(sent::<Blasted>(&world).len(), 3);
        // One that goes through: a blast at each target it passes, and where it ends.
        let row: Vec<_> = [-8.0, -6.0]
            .iter()
            .map(|&x| dummy(&mut world, Vec3::new(x, 20.0, 0.0), 0.5))
            .collect();
        frame(&mut world, FRAME);
        let small = Blast::new(0.2, Damage::new(1.0)).with_falloff(Falloff::None);
        let piercing = Projectile::new(Vec3::X * 20.0, Damage::new(5.0))
            .on_hit(OnHit::Pierce(1))
            .kept();
        rocket(
            &mut world,
            Vec3::new(-10.0, 20.0, 0.0),
            BlastOnHit::new(small).sparing_the_one_hit(),
            piercing,
        );
        for _ in 0..30 {
            frame(&mut world, FRAME);
        }
        assert_eq!(sent::<Blasted>(&world).len(), 5);
        assert_eq!(
            [row[0], row[1]].map(|target| health(&world, target)),
            [95.0, 95.0]
        );
    }

    #[test]
    fn barrels_go_up_one_frame_after_the_other() {
        let mut world = world();
        let burst = Blast::new(2.0, Damage::new(50.0)).with_falloff(Falloff::None);
        // Three barrels a metre and a half apart, each with 10 health, and a bystander
        // near the last.
        let barrels: Vec<_> = (0..3)
            .map(|n| {
                world
                    .spawn((
                        Health::new(10.0),
                        Collider::sphere(0.4),
                        BlastOnDeath::new(burst),
                        DespawnOnDeath::after(0.0),
                        Transform::from_xyz(1.5 * n as f32, 0.0, 0.0),
                        GlobalTransform::IDENTITY,
                    ))
                    .id()
            })
            .collect();
        let bystander = dummy(&mut world, Vec3::new(4.5, 0.0, 0.0), 0.5);
        frame(&mut world, FRAME);
        // Something kills the first.
        world.write_message(HitLanded {
            attacker: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            target: barrels[0],
            collider: barrels[0],
            damage: Damage::new(10.0),
            point: Vec3::ZERO,
            normal: Vec3::Y,
        });
        let mut story = Vec::new();
        for _ in 0..6 {
            frame(&mut world, FRAME);
            story.push((
                sent::<Died>(&world).len(),
                sent::<Blasted>(&world).len(),
                health(&world, bystander),
            ));
        }
        // Frame 1: the first dies. Frame 2: it bursts, and the second dies. Frame 3:
        // the second bursts, the third dies. Frame 4: the third bursts and hurts the
        // bystander. Then nothing more.
        assert_eq!(
            story,
            [
                (1, 0, 100.0),
                (2, 1, 100.0),
                (3, 2, 100.0),
                (3, 3, 50.0),
                (3, 3, 50.0),
                (3, 3, 50.0)
            ]
        );
        // Each was despawned in the frame it burst, after bursting.
        assert!(
            barrels
                .iter()
                .all(|&barrel| world.get_entity(barrel).is_err())
        );
        // A barrel does not hurt itself, and the dead one beside it is met and not hurt.
        let died = sent::<Died>(&world);
        assert_eq!((died[1].by, died[2].by), (barrels[0], barrels[1]));
    }

    /// Not a check: prints what finding a blast's targets costs on this machine.
    /// `cargo test -p bevy_ps2 --release -- --ignored --nocapture what_a_blast_costs`
    #[test]
    #[ignore]
    fn what_a_blast_costs() {
        use bevy_ecs::system::SystemState;
        for count in [20usize, 100, 500] {
            let mut world = world();
            let level = wall(&mut world, 1000.0);
            // A square of dummies two metres apart, the blast in its middle.
            let side = sqrt(count as f32) as usize + 1;
            for number in 0..count {
                let place = Vec3::new((number % side) as f32, 0.0, (number / side) as f32) * 2.0;
                dummy(
                    &mut world,
                    place - Vec3::new(side as f32, 0.0, side as f32),
                    0.5,
                );
            }
            frame(&mut world, FRAME);
            let mut state = SystemState::<(Res<Overlaps>, Sides, Res<Scenes>)>::new(&mut world);
            let (overlaps, sides, scenes) = state.get(&world).unwrap();
            let mut out = Vec::new();
            for (blast, name) in [
                (Blast::new(6.0, FIRE), "walls off"),
                (Blast::new(6.0, FIRE).blocked_by_walls(), "walls on"),
            ] {
                let rounds = 20_000u32;
                let start = std::time::Instant::now();
                for _ in 0..rounds {
                    let level = scenes.collision(level.0);
                    blast.targets(
                        Vec3::ZERO,
                        Entity::PLACEHOLDER,
                        &overlaps,
                        &sides,
                        level,
                        &mut out,
                    );
                }
                let micros = start.elapsed().as_secs_f64() * 1e6 / rounds as f64;
                std::println!(
                    "{count} colliders, {} in a blast of 6 m, {name}: {micros:.2} us",
                    out.len()
                );
            }
        }
    }

    #[test]
    fn blender_properties_make_blasts_and_a_resistance() {
        let text = |name: &str, value: &str| (String::from(name), Value::Text(String::from(value)));
        let number = |name: &str, value: f32| (String::from(name), Value::Number(value));
        let all = Properties(alloc::vec![
            number("BlastDamage", 30.0),
            number("BlastKind", 1.0),
            number("BlastKnock", 6.0),
            number("BlastInner", 1.0),
            number("BlastEdge", 0.2),
            text("BlastFalloff", "Smooth"),
            number("BlastMask", 6.0),
            number("BlastWalls", 1.0),
            number("BlastSpareHit", 1.0),
            number("BlastEvery", 0.5),
            number("BlastLife", 3.0),
            number("ResistanceKind", 2.0),
        ]);
        let wanted = Blast::new(4.0, Damage::new(30.0).of_kind(1).with_knock(6.0))
            .with_inner(1.0)
            .with_edge(0.2)
            .with_falloff(Falloff::Smooth)
            .with_filter(HitFilter::mask(6))
            .blocked_by_walls();
        let radius = Value::Number(4.0);
        assert_eq!(
            BlastOnDeath::from_property(&radius, &all),
            Some(BlastOnDeath::new(wanted))
        );
        assert_eq!(
            BlastOnHit::from_property(&radius, &all),
            Some(BlastOnHit::new(wanted).sparing_the_one_hit())
        );
        assert_eq!(
            Blast::from_property(&radius, &all),
            Some(wanted.burning(0.5, 3.0).kept())
        );
        // Alone: one of damage, in a straight line, through walls, once.
        let none = Properties::default();
        assert_eq!(
            BlastOnDeath::from_property(&radius, &none),
            Some(BlastOnDeath::new(Blast::new(4.0, Damage::new(1.0))))
        );
        assert_eq!(
            Blast::from_property(&radius, &none),
            Some(Blast::new(4.0, Damage::new(1.0)).kept())
        );
        let word = Value::Text(String::from("big"));
        assert!(Blast::from_property(&word, &all).is_none());
        assert!(BlastOnDeath::from_property(&word, &all).is_none());
        assert!(BlastOnHit::from_property(&word, &all).is_none());
        // Half of kind 2; of fire when no kind is named; a kind there is no room for.
        let half = Value::Number(0.5);
        assert_eq!(
            Resistance::from_property(&half, &all),
            Some(Resistance::NONE.taking(2, 0.5))
        );
        assert_eq!(
            Resistance::from_property(&half, &none),
            Some(Resistance::NONE.taking(Damage::FIRE, 0.5))
        );
        let past = Properties(alloc::vec![number("ResistanceKind", 9.0)]);
        assert!(Resistance::from_property(&half, &past).is_none());
        assert!(Resistance::from_property(&word, &none).is_none());
    }
}
