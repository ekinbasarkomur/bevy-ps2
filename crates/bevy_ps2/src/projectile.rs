//! Things that fly and things that are shot: a ball that moves by itself until it
//! meets something, and a shot that arrives at once.
//!
//! - [`Projectile`]: a ball with a velocity, gravity, a time to live and a [`Damage`].
//!   Each frame it is moved along its path as a swept ball (so it does not pass
//!   through a thin wall or a target between two frames) against the level and the
//!   colliders its filter sees. A target met gets a [`HitLanded`]; then it stops, goes
//!   through or bounces, as [`OnHit`] says. [`ProjectileStopped`] says where it ended.
//! - [`Launch`]: put on a muzzle (any entity with a place in the world), it fires one
//!   projectile from there and takes itself off again. With a [`Magazine`] beside it,
//!   the rounds are entities made once and used in turn: nothing is spawned in play.
//! - [`Shoot`]: the same for a shot without flight (a bullet, a laser): the first
//!   thing on its line is hit at once. [`Shot`] says where the line ended.
//!
//! The colliders are where the once-a-frame overlap pass last put them (see `hits.rs`).
//! A game that uses none of these components has none of this code: each job is put on
//! the list by its component's `on_add` hook.
//!
//! Every function here is `#[inline]`: see the note at the top of `hits.rs`.
//!
//! `docs/hits.md` is the guide.
use crate::collide::Overlaps;
use crate::damage::{self, Damage, HitLanded, InLevel, Sides};
use crate::hits::{FirstHit, HitFilter};
use crate::jobs::{self, State};
use crate::levels::Levels;
use crate::scene::Scenes;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;
use ps2_rt::float::sqrt;

/// What a [`Projectile`] does when it meets a target (a collider its filter sees).
/// The level always stops it, unless it bounces.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum OnHit {
    /// It stops at the first target.
    #[default]
    Stop,
    /// It goes through this many targets, hitting each, and stops at the next.
    Pierce(u8),
    /// It hits and bounces off, from targets and from the level, keeping this share of
    /// its speed (0.6: a rubber ball). It ends when its time is up or it has all but
    /// stopped.
    Bounce(f32),
}

/// A ball that flies: each frame gravity pulls it, it moves by its velocity, and what
/// it meets on the way is hit. The entity needs a `Transform`, which is its place in
/// the world: do not make it a child of something that moves.
///
/// ```ignore
/// commands.spawn((
///     Projectile::new(direction * 30.0, Damage::new(8.0))
///         .with_radius(0.1)
///         .with_gravity(9.8)
///         .with_filter(HitFilter::mask(ENEMY))
///         .owned_by(player),
///     Mesh3d::new(ball, Color(250, 220, 90)),
///     Transform::from_translation(muzzle),
/// ));
/// ```
///
/// A target gets a [`HitLanded`] (and its [`Health`](crate::Health) goes down). When the
/// projectile ends, [`ProjectileStopped`] is sent and the entity is despawned, unless
/// `despawn` is off: then it stays where it stopped, with `flying` off (an arrow in a
/// wall, or a round of a [`Magazine`] waiting to be used again).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_projectile)]
pub struct Projectile {
    /// Metres a second, in the world.
    pub velocity: Vec3,
    /// How fast it is pulled down, in metres a second each second (0: a straight line).
    pub gravity: f32,
    /// The ball's radius in metres (0: a point).
    pub radius: f32,
    /// Seconds left to fly: it ends when they are over.
    pub life: f32,
    /// What it does to a target.
    pub damage: Damage,
    /// Which colliders it meets. With no entity skipped, `owner` is.
    pub filter: HitFilter,
    pub on_hit: OnHit,
    /// Who shot it: named in [`HitLanded::attacker`], never hit by it.
    pub owner: Option<Entity>,
    /// Whether the entity is despawned when the projectile ends.
    pub despawn: bool,
    /// Whether the entity is turned to look along its velocity (an arrow).
    pub turn: bool,
    /// Whether it is still on its way. Off: the job leaves it alone.
    pub flying: bool,
    /// The collider it is going through: not met again while it is still inside.
    passed: Option<Entity>,
    /// The targets it went through last: not hit again through another of their parts.
    struck: [Option<Entity>; STRUCK],
    next: u8,
}

/// How many of the targets a piercing projectile went through it remembers.
const STRUCK: usize = 4;

impl Projectile {
    /// A point that flies in a straight line for 5 seconds, stops at the first thing
    /// it meets and is despawned then.
    #[inline]
    pub const fn new(velocity: Vec3, damage: Damage) -> Projectile {
        Projectile {
            velocity,
            gravity: 0.0,
            radius: 0.0,
            life: 5.0,
            damage,
            filter: HitFilter::ALL,
            on_hit: OnHit::Stop,
            owner: None,
            despawn: true,
            turn: false,
            flying: true,
            passed: None,
            struck: [None; STRUCK],
            next: 0,
        }
    }

    /// The same, as a ball of this radius.
    #[inline]
    pub const fn with_radius(mut self, radius: f32) -> Projectile {
        self.radius = radius;
        self
    }

    /// The same, pulled down this fast.
    #[inline]
    pub const fn with_gravity(mut self, gravity: f32) -> Projectile {
        self.gravity = gravity;
        self
    }

    /// The same, flying for at most `seconds`.
    #[inline]
    pub const fn with_life(mut self, seconds: f32) -> Projectile {
        self.life = seconds;
        self
    }

    /// The same, meeting only what `filter` sees.
    #[inline]
    pub const fn with_filter(mut self, filter: HitFilter) -> Projectile {
        self.filter = filter;
        self
    }

    /// The same, doing this at a target.
    #[inline]
    pub const fn on_hit(mut self, on_hit: OnHit) -> Projectile {
        self.on_hit = on_hit;
        self
    }

    /// The same, shot by `owner`.
    #[inline]
    pub const fn owned_by(mut self, owner: Entity) -> Projectile {
        self.owner = Some(owner);
        self
    }

    /// The same, left where it stops instead of despawned.
    #[inline]
    pub const fn kept(mut self) -> Projectile {
        self.despawn = false;
        self
    }

    /// The same, turned to look along its flight.
    #[inline]
    pub const fn turned(mut self) -> Projectile {
        self.turn = true;
        self
    }
}

/// Why a [`Projectile`] ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoppedBy {
    /// It met a target and did not go on.
    Target(Entity),
    /// It met the level.
    Level,
    /// Its time was up.
    Time,
}

/// A [`Projectile`] has ended: where, and why. The place for a puff of dust, a mark on
/// the wall, the sound of the impact. If the projectile is despawned (the usual), the
/// entity is gone when this is read.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct ProjectileStopped {
    pub projectile: Entity,
    pub by: StoppedBy,
    /// The ball's middle when it ended.
    pub at: Vec3,
    /// The direction the surface it met faces (up, when its time was up).
    pub normal: Vec3,
}

#[inline]
fn enlist_projectile(mut world: DeferredWorld, _: HookContext) {
    damage::message::<HitLanded>(&mut world);
    damage::message::<ProjectileStopped>(&mut world);
    jobs::enlist::<Projectile>(&mut world, fly);
}

type Flying<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static mut Projectile,
            &'static mut Transform,
            Option<&'static InLevel>,
        ),
    >,
    Res<'w, Overlaps>,
    Res<'w, Scenes>,
    Res<'w, Levels>,
    Sides<'w, 's>,
    MessageWriter<'w, HitLanded>,
    MessageWriter<'w, ProjectileStopped>,
    Commands<'w, 's>,
);

/// The most things one projectile meets in a frame (targets gone through, and those
/// of its own side it passes).
const MEETINGS: usize = 4;
/// A bouncing ball slower than this (metres a second) after a bounce has come to rest.
const REST: f32 = 0.5;

/// The job of a game with a [`Projectile`]: moves each one that flies.
#[optimize(speed)]
#[inline]
fn fly(world: &mut World, state: &mut State, delta: Duration) {
    jobs::with::<Flying>(
        world,
        state,
        |(mut flying, overlaps, scenes, levels, sides, mut hits, mut stopped, mut commands)| {
            let seconds = delta.as_secs_f32();
            if seconds <= 0.0 {
                return;
            }
            for (entity, mut projectile, mut place, own) in &mut flying {
                if !projectile.flying {
                    continue;
                }
                let level = damage::level_of(&scenes, &levels, own);
                let attacker = projectile.owner.unwrap_or(entity);
                let mut filter = projectile.filter;
                filter.skip = filter.skip.or(projectile.owner);
                let radius = projectile.radius.max(0.0);
                projectile.velocity.y -= projectile.gravity * seconds;
                let mut from = place.translation;
                let to = from + projectile.velocity * seconds;
                // How it ends this frame, if it does.
                let mut end: Option<(StoppedBy, Vec3)> = None;
                let mut meetings = 0;
                loop {
                    if meetings == MEETINGS {
                        // Too much in one frame's way (targets that overlap): it
                        // flies on, and what is left of the way is not looked at.
                        from = to;
                        break;
                    }
                    meetings += 1;
                    let met = first(
                        &overlaps,
                        level,
                        from,
                        to,
                        radius,
                        filter,
                        projectile.passed,
                    );
                    let Some(met) = met else {
                        from = to;
                        break;
                    };
                    // The ball's middle when it touches.
                    let way = to - from;
                    let length = sqrt(way.length_squared());
                    if length > 0.0 {
                        from += way * (met.distance().min(length) / length);
                    }
                    let normal = met.normal();
                    let hit = met.entity().and_then(|collider| {
                        damage::target_of(&sides, attacker, collider, projectile.damage)
                            .map(|(target, damage)| (collider, target, damage))
                    });
                    if let Some(collider) = met.entity()
                        && hit
                            .is_none_or(|(_, target, _)| projectile.struck.contains(&Some(target)))
                    {
                        // One of its own side, or another part of a target it has
                        // gone through: it flies on through.
                        projectile.passed = Some(collider);
                        continue;
                    }
                    if let Some((collider, target, damage)) = hit {
                        hits.write(HitLanded {
                            attacker,
                            source: entity,
                            target,
                            collider,
                            damage,
                            point: met.point(),
                            normal,
                        });
                        match projectile.on_hit {
                            OnHit::Pierce(left) if left > 0 => {
                                projectile.on_hit = OnHit::Pierce(left - 1);
                                projectile.passed = Some(collider);
                                let next = projectile.next as usize % STRUCK;
                                projectile.struck[next] = Some(target);
                                projectile.next = projectile.next.wrapping_add(1);
                                continue;
                            }
                            OnHit::Bounce(_) => {}
                            _ => {
                                end = Some((StoppedBy::Target(target), normal));
                                break;
                            }
                        }
                    }
                    // The level, or a target it bounces off.
                    let OnHit::Bounce(keep) = projectile.on_hit else {
                        end = Some((StoppedBy::Level, normal));
                        break;
                    };
                    let velocity = projectile.velocity;
                    let into = velocity.dot(normal);
                    if into < 0.0 {
                        projectile.velocity = (velocity - normal * (2.0 * into)) * keep;
                    }
                    projectile.passed = None;
                    if projectile.velocity.length_squared() < REST * REST {
                        let by = met.entity().map_or(StoppedBy::Level, StoppedBy::Target);
                        end = Some((by, normal));
                    }
                    // (The rest of this frame's way is not flown: it leaves next frame.)
                    break;
                }
                place.translation = from;
                if projectile.turn && projectile.velocity.length_squared() > 1e-6 {
                    place.look_to(projectile.velocity, Vec3::Y);
                }
                projectile.life -= seconds;
                if end.is_none() && projectile.life <= 0.0 {
                    end = Some((StoppedBy::Time, Vec3::Y));
                }
                if let Some((by, normal)) = end {
                    projectile.flying = false;
                    stopped.write(ProjectileStopped {
                        projectile: entity,
                        by,
                        at: from,
                        normal,
                    });
                    if projectile.despawn {
                        commands.entity(entity).despawn();
                    }
                }
            }
        },
    );
}

/// The first thing a ball meets from `from` to `to`, not counting the collider it is
/// going through (`passed`).
#[inline]
fn first(
    overlaps: &Overlaps,
    level: Option<&crate::Collision>,
    from: Vec3,
    to: Vec3,
    radius: f32,
    filter: HitFilter,
    passed: Option<Entity>,
) -> Option<FirstHit> {
    let met = overlaps.first_ball_hit(level, from, to, radius, filter)?;
    if passed.is_none() || met.entity() != passed {
        return Some(met);
    }
    // Asked again without that one. (A filter skips one entity: the one it skipped
    // before is seen now, and is left out here.)
    let mut past = filter;
    past.skip = passed;
    overlaps
        .first_ball_hit(level, from, to, radius, past)
        .filter(|met| met.entity().is_none() || met.entity() != filter.skip)
}

/// Fires one [`Projectile`]: put it on an entity with a place in the world (a muzzle,
/// a hand, the character), and after the frame's `Update` the projectile leaves from
/// there and this component is taken off again.
///
/// `round` is the projectile as it will be, its `velocity` added to the shot's (leave
/// it zero, or give it the shooter's own velocity). It flies along `direction`, or
/// with none along the entity's own forward (−z), at `speed`, from the point `from` in
/// the entity's own space. Its owner is this entity unless `round` names one.
///
/// Without a [`Magazine`] on the entity a new entity is spawned for each shot, with
/// only a `Transform` and the `Projectile` (despawned when it ends); with one, the
/// magazine's next round is used and keeps what it has (its mesh). Either way the
/// projectile gets the entity's [`InLevel`], if it has one.
///
/// ```ignore
/// if fire { commands.entity(muzzle).insert(Launch::new(Projectile::new(Vec3::ZERO, Damage::new(5.0)), 40.0)); }
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_launch)]
pub struct Launch {
    pub round: Projectile,
    /// Metres a second along the direction.
    pub speed: f32,
    /// Where it leaves from, in the entity's own space.
    pub from: Vec3,
    /// Which way, in the world; `None`: the entity's forward.
    pub direction: Option<Vec3>,
}

impl Launch {
    /// `round` at `speed` along the entity's forward, from its origin.
    #[inline]
    pub const fn new(round: Projectile, speed: f32) -> Launch {
        Launch {
            round,
            speed,
            from: Vec3::ZERO,
            direction: None,
        }
    }

    /// The same, from this point of the entity's own space.
    #[inline]
    pub const fn from(mut self, from: Vec3) -> Launch {
        self.from = from;
        self
    }

    /// The same, along this direction of the world (towards what an
    /// [`AimProbe`](crate::AimProbe) found, say).
    #[inline]
    pub const fn towards(mut self, direction: Vec3) -> Launch {
        self.direction = Some(direction);
        self
    }
}

/// Rounds made ahead for a [`Launch`] on the same entity: entities the game has
/// spawned once (each with a `Transform` and whatever shows it), used in turn, so that
/// nothing is spawned in play. When every round is in flight the oldest is taken again.
///
/// A round that is not flying is [`Hidden`](crate::Hidden) (before its first shot, and
/// from the frame after it ends until its next turn), unless `hide` is switched off:
/// then it stays in sight where it stopped, an arrow in a wall.
///
/// ```ignore
/// let rounds = (0..8).map(|_| commands.spawn((Mesh3d::new(ball, GOLD), Transform::IDENTITY)).id());
/// commands.entity(muzzle).insert(Magazine::new(rounds));
/// ```
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[component(on_add = enlist_magazine)]
pub struct Magazine {
    /// Whether rounds that are not flying are hidden.
    pub hide: bool,
    rounds: Vec<Entity>,
    next: usize,
}

impl Magazine {
    /// A magazine of these rounds, hidden while they wait.
    #[inline]
    pub fn new(rounds: impl IntoIterator<Item = Entity>) -> Magazine {
        Magazine {
            hide: true,
            rounds: rounds.into_iter().collect(),
            next: 0,
        }
    }

    /// The same, its rounds left in sight where they stop.
    #[inline]
    pub fn in_sight(mut self) -> Magazine {
        self.hide = false;
        self
    }

    /// Its rounds, in the order they are used.
    #[inline]
    pub fn rounds(&self) -> &[Entity] {
        &self.rounds
    }
}

#[inline]
fn enlist_magazine(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late::<Magazine>(&mut world, park);
}

type Parking<'w, 's> = (
    Query<'w, 's, &'static Magazine>,
    Query<'w, 's, (Option<&'static Projectile>, Has<crate::Hidden>)>,
    Commands<'w, 's>,
);

/// The job of a game with a [`Magazine`]: hides the rounds that wait and shows those
/// that fly.
#[inline]
fn park(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Parking>(world, state, |(magazines, rounds, mut commands)| {
        for magazine in &magazines {
            if !magazine.hide {
                continue;
            }
            for &round in &magazine.rounds {
                let Ok((projectile, hidden)) = rounds.get(round) else {
                    continue;
                };
                let flying = projectile.is_some_and(|projectile| projectile.flying);
                if flying && hidden {
                    commands.entity(round).remove::<crate::Hidden>();
                } else if !flying && !hidden {
                    commands.entity(round).insert(crate::Hidden);
                }
            }
        }
    });
}

#[inline]
fn enlist_launch(mut world: DeferredWorld, _: HookContext) {
    // (The projectile's own messages and job come with the first `Projectile`.)
    jobs::enlist_late::<Launch>(&mut world, launch);
}

type Launching<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static Launch,
            &'static GlobalTransform,
            Option<&'static mut Magazine>,
            Option<&'static InLevel>,
        ),
    >,
    Query<'w, 's, &'static mut Transform>,
    Commands<'w, 's>,
);

/// The job of a game with a [`Launch`]: sends each one's projectile off.
#[inline]
fn launch(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Launching>(world, state, |(mut launches, mut places, mut commands)| {
        for (entity, launch, at, magazine, level) in &mut launches {
            let from = at.transform_point(launch.from);
            let direction = unit(launch.direction.unwrap_or_else(|| at.forward().into()));
            let mut round = launch.round;
            round.velocity += direction * launch.speed;
            round.owner = round.owner.or(Some(entity));
            round.flying = true;
            round.passed = None;
            round.struck = [None; STRUCK];
            let mut pooled = None;
            if let Some(mut magazine) = magazine
                && !magazine.rounds.is_empty()
            {
                let next = magazine.next % magazine.rounds.len();
                let used = magazine.rounds[next];
                magazine.next = next + 1;
                if let Ok(mut place) = places.get_mut(used) {
                    place.translation = from;
                    place.look_to(direction, Vec3::Y);
                    round.despawn = false;
                    commands.entity(used).insert(round);
                    pooled = Some(used);
                }
            }
            let fired = pooled.unwrap_or_else(|| {
                let mut place = Transform::from_translation(from);
                place.look_to(direction, Vec3::Y);
                commands.spawn((round, place)).id()
            });
            // It meets the walls its shooter does.
            if let Some(&level) = level {
                commands.entity(fired).insert(level);
            }
            commands.entity(entity).remove::<Launch>();
        }
    });
}

/// A direction of length 1 (forward, for none).
#[inline]
fn unit(way: Vec3) -> Vec3 {
    let length = way.length_squared();
    if length > 1e-12 {
        way / sqrt(length)
    } else {
        Vec3::NEG_Z
    }
}

/// Fires one shot that arrives at once: put it on an entity with a place in the world,
/// and after the frame's `Update` the first thing on its line is found (the level, or
/// a collider `filter` sees), a target gets a [`HitLanded`], a [`Shot`] message says where
/// the line ended, and this component is taken off again.
///
/// The line starts at `from` (in the entity's own space) and runs along `direction`,
/// or with none along the entity's forward (−z), for `reach` metres. The attacker is
/// `owner`, or this entity.
///
/// ```ignore
/// // From the gun towards what the crosshair is over (an `AimProbe` on the camera).
/// let towards = aimed.point().map(|point| point - muzzle_place.translation());
/// commands.entity(muzzle).insert(Shoot { direction: towards, ..Shoot::new(Damage::new(20.0), 80.0) });
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_shoot)]
pub struct Shoot {
    /// Where the line starts, in the entity's own space.
    pub from: Vec3,
    /// Which way, in the world; `None`: the entity's forward.
    pub direction: Option<Vec3>,
    /// How far, in metres.
    pub reach: f32,
    pub damage: Damage,
    /// Which colliders it meets. With no entity skipped, the attacker is.
    pub filter: HitFilter,
    /// Who shoots, when that is not this entity.
    pub owner: Option<Entity>,
}

impl Shoot {
    /// A shot along the entity's forward from its origin.
    #[inline]
    pub const fn new(damage: Damage, reach: f32) -> Shoot {
        Shoot {
            from: Vec3::ZERO,
            direction: None,
            reach,
            damage,
            filter: HitFilter::ALL,
            owner: None,
        }
    }

    /// The same, meeting only what `filter` sees.
    #[inline]
    pub const fn with_filter(mut self, filter: HitFilter) -> Shoot {
        self.filter = filter;
        self
    }

    /// The same, along this direction of the world.
    #[inline]
    pub const fn towards(mut self, direction: Vec3) -> Shoot {
        self.direction = Some(direction);
        self
    }

    /// The same, shot by `owner`.
    #[inline]
    pub const fn owned_by(mut self, owner: Entity) -> Shoot {
        self.owner = Some(owner);
        self
    }
}

/// A [`Shoot`] was fired: the line it took and what it met first, if anything. For a
/// tracer, a flash at the far end, a mark on the wall.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// The entity that had the [`Shoot`].
    pub shooter: Entity,
    pub from: Vec3,
    /// Where the line ended: at what it met, or at its full reach.
    pub to: Vec3,
    pub hit: Option<FirstHit>,
}

#[inline]
fn enlist_shoot(mut world: DeferredWorld, _: HookContext) {
    damage::message::<HitLanded>(&mut world);
    damage::message::<Shot>(&mut world);
    jobs::enlist_late::<Shoot>(&mut world, shoot);
}

type Shooting<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static Shoot,
            &'static GlobalTransform,
            Option<&'static InLevel>,
        ),
    >,
    Res<'w, Overlaps>,
    Res<'w, Scenes>,
    Res<'w, Levels>,
    Sides<'w, 's>,
    MessageWriter<'w, HitLanded>,
    MessageWriter<'w, Shot>,
    Commands<'w, 's>,
);

/// The job of a game with a [`Shoot`]: finds what each shot meets.
#[inline]
fn shoot(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Shooting>(
        world,
        state,
        |(shots, overlaps, scenes, levels, sides, mut hits, mut fired, mut commands)| {
            for (entity, shot, at, own) in &shots {
                let level = damage::level_of(&scenes, &levels, own);
                let attacker = shot.owner.unwrap_or(entity);
                let mut filter = shot.filter;
                filter.skip = filter.skip.or(Some(attacker));
                let from = at.transform_point(shot.from);
                let direction = unit(shot.direction.unwrap_or_else(|| at.forward().into()));
                let met = overlaps.first_hit(level, from, direction, shot.reach, filter);
                if let Some(FirstHit::Collider(met)) = met
                    && let Some((target, damage)) =
                        damage::target_of(&sides, attacker, met.entity, shot.damage)
                {
                    hits.write(HitLanded {
                        attacker,
                        source: entity,
                        target,
                        collider: met.entity,
                        damage,
                        point: met.point,
                        normal: met.normal,
                    });
                }
                fired.write(Shot {
                    shooter: entity,
                    from,
                    to: met.map_or(from + direction * shot.reach, |met| met.point()),
                    hit: met,
                });
                commands.entity(entity).remove::<Shoot>();
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collide::Collider;
    use crate::damage::testing::{frame, sent, world};
    use crate::damage::{Health, Team};
    use crate::scene::Collision;

    const FRAME: f32 = 0.02;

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

    fn health(world: &World, entity: Entity) -> f32 {
        world
            .get::<Health>(entity)
            .map_or(-1.0, |health| health.now)
    }

    /// A wall across the way at z = `z`, facing +z, as a level of its own.
    fn wall(world: &mut World, z: f32) -> InLevel {
        let corners = [
            Vec3::new(-5.0, -5.0, z),
            Vec3::new(5.0, -5.0, z),
            Vec3::new(5.0, 5.0, z),
            Vec3::new(-5.0, 5.0, z),
        ];
        let triangles = alloc::vec![
            [corners[0], corners[1], corners[2]],
            [corners[0], corners[2], corners[3]],
        ];
        let level = world
            .resource_mut::<Scenes>()
            .add_collision(Collision::from_triangles(triangles));
        InLevel(level)
    }

    fn fire(world: &mut World, round: Projectile, extra: impl Bundle) -> Entity {
        let id = world
            .spawn((round, Transform::IDENTITY, GlobalTransform::IDENTITY, extra))
            .id();
        world.flush();
        id
    }

    #[test]
    fn a_fast_projectile_stops_at_a_small_target_and_is_despawned() {
        let mut world = world();
        let target = dummy(&mut world, Vec3::new(0.0, 0.0, -10.0), 0.2);
        let beyond = dummy(&mut world, Vec3::new(0.0, 0.0, -14.0), 0.2);
        frame(&mut world, FRAME);
        // 3 metres a frame: far more than the target is wide.
        let round = Projectile::new(Vec3::NEG_Z * 150.0, Damage::new(10.0)).with_radius(0.05);
        let shot = fire(&mut world, round, ());
        for _ in 0..10 {
            frame(&mut world, FRAME);
        }
        assert_eq!(
            (health(&world, target), health(&world, beyond)),
            (90.0, 100.0)
        );
        assert!(world.get_entity(shot).is_err());
        let stopped = sent::<ProjectileStopped>(&world);
        assert_eq!(stopped.len(), 1);
        assert_eq!(stopped[0].by, StoppedBy::Target(target));
        assert!((stopped[0].at.z + 9.75).abs() < 1e-3);
        let hits = sent::<HitLanded>(&world);
        assert!((hits[0].point.z + 9.8).abs() < 1e-3 && hits[0].normal.z > 0.99);
    }

    #[test]
    fn piercing_goes_through_so_many_and_each_is_hit_once() {
        let mut world = world();
        let row: Vec<_> = (1..=4)
            .map(|n| dummy(&mut world, Vec3::new(0.0, 0.0, -2.0 * n as f32), 0.5))
            .collect();
        frame(&mut world, FRAME);
        // Slow enough to be inside each target for several frames.
        let round = Projectile::new(Vec3::NEG_Z * 10.0, Damage::new(10.0))
            .on_hit(OnHit::Pierce(2))
            .kept();
        let shot = fire(&mut world, round, ());
        for _ in 0..60 {
            frame(&mut world, FRAME);
        }
        let left: Vec<_> = row.iter().map(|&target| health(&world, target)).collect();
        assert_eq!(left, [90.0, 90.0, 90.0, 100.0]);
        // Kept: it lies at the third target's near side, no longer flying.
        let round = world.get::<Projectile>(shot).copied().unwrap();
        assert!(!round.flying);
        let at = world.get::<Transform>(shot).unwrap().translation;
        assert!((at.z + 5.5).abs() < 1e-3);
    }

    #[test]
    fn a_wall_stops_it_and_a_bouncing_one_comes_back() {
        let mut world = world();
        let level = wall(&mut world, -4.0);
        let behind = dummy(&mut world, Vec3::new(0.0, 0.0, -6.0), 0.5);
        frame(&mut world, FRAME);
        let round = Projectile::new(Vec3::NEG_Z * 100.0, Damage::new(10.0)).with_radius(0.1);
        fire(&mut world, round, level);
        let bouncing = fire(
            &mut world,
            round.on_hit(OnHit::Bounce(0.5)).with_life(0.2),
            level,
        );
        for _ in 0..5 {
            frame(&mut world, FRAME);
        }
        assert_eq!(health(&world, behind), 100.0);
        let stopped = sent::<ProjectileStopped>(&world);
        assert_eq!(stopped.len(), 1);
        assert_eq!(stopped[0].by, StoppedBy::Level);
        assert!((stopped[0].at.z + 3.9).abs() < 1e-3 && stopped[0].normal.z > 0.99);
        // The other came back at half its speed.
        let round = world.get::<Projectile>(bouncing).copied().unwrap();
        assert!((round.velocity.z - 50.0).abs() < 1e-3);
        assert!(world.get::<Transform>(bouncing).unwrap().translation.z > -3.9);
        for _ in 0..10 {
            frame(&mut world, FRAME);
        }
        assert_eq!(sent::<ProjectileStopped>(&world)[1].by, StoppedBy::Time);
    }

    #[test]
    fn gravity_bends_the_flight() {
        let mut world = world();
        frame(&mut world, FRAME);
        let round =
            Projectile::new(Vec3::new(0.0, 5.0, -10.0), Damage::new(1.0)).with_gravity(10.0);
        let shot = fire(&mut world, round, ());
        for _ in 0..50 {
            frame(&mut world, FRAME);
        }
        // A second of flight: back at the height it left from, 10 metres on.
        let at = world.get::<Transform>(shot).unwrap().translation;
        assert!((at.z + 10.0).abs() < 1e-3 && at.y.abs() < 0.11, "{at}");
    }

    #[test]
    fn it_passes_its_owner_and_its_own_side() {
        let mut world = world();
        let owner = dummy(&mut world, Vec3::ZERO, 0.5);
        let friend = dummy(&mut world, Vec3::new(0.0, 0.0, -2.0), 0.5);
        let enemy = dummy(&mut world, Vec3::new(0.0, 0.0, -4.0), 0.5);
        world.entity_mut(owner).insert(Team(1));
        world.entity_mut(friend).insert(Team(1));
        world.entity_mut(enemy).insert(Team(2));
        frame(&mut world, FRAME);
        let round = Projectile::new(Vec3::NEG_Z * 20.0, Damage::new(10.0)).owned_by(owner);
        fire(&mut world, round, ());
        for _ in 0..20 {
            frame(&mut world, FRAME);
        }
        assert_eq!(
            [owner, friend, enemy].map(|entity| health(&world, entity)),
            [100.0, 100.0, 90.0]
        );
        assert_eq!(sent::<HitLanded>(&world)[0].attacker, owner);
    }

    #[test]
    fn a_launch_fires_from_the_muzzle_and_a_magazine_reuses_its_rounds() {
        let mut world = world();
        let target = dummy(&mut world, Vec3::new(-10.0, 1.0, 0.0), 0.5);
        // A muzzle at a metre's height, looking along −x.
        let mut place = Transform::from_xyz(0.0, 1.0, 0.0);
        place.look_to(Vec3::NEG_X, Vec3::Y);
        let muzzle = world.spawn((place, GlobalTransform::IDENTITY)).id();
        let round = Projectile::new(Vec3::ZERO, Damage::new(10.0));
        // Without a magazine: a new entity each shot.
        world.entity_mut(muzzle).insert(Launch::new(round, 50.0));
        for _ in 0..15 {
            frame(&mut world, FRAME);
        }
        assert!(world.get::<Launch>(muzzle).is_none());
        assert_eq!(health(&world, target), 90.0);
        assert_eq!(sent::<HitLanded>(&world)[0].attacker, muzzle);
        // With one: its two rounds in turn.
        let rounds = [0, 1].map(|_| {
            world
                .spawn((Transform::IDENTITY, GlobalTransform::IDENTITY))
                .id()
        });
        world.entity_mut(muzzle).insert(Magazine::new(rounds));
        let count = |world: &mut World| world.query::<Entity>().iter(world).count();
        let before = count(&mut world);
        for shot in 0..3 {
            world.entity_mut(muzzle).insert(Launch::new(round, 50.0));
            for _ in 0..15 {
                frame(&mut world, FRAME);
            }
            assert_eq!(health(&world, target), 80.0 - 10.0 * shot as f32);
            let used = world.get::<Projectile>(rounds[shot % 2]).copied().unwrap();
            assert!(!used.flying && !used.despawn);
        }
        assert_eq!(count(&mut world), before);
    }

    #[test]
    fn a_shot_arrives_at_once_and_stops_at_a_wall() {
        let mut world = world();
        let near = dummy(&mut world, Vec3::new(0.0, 0.0, -3.0), 0.5);
        let behind = dummy(&mut world, Vec3::new(0.0, 0.0, -6.0), 0.5);
        let shooter = world
            .spawn((
                Collider::sphere(0.5),
                Transform::IDENTITY,
                GlobalTransform::IDENTITY,
            ))
            .id();
        frame(&mut world, FRAME);
        world
            .entity_mut(shooter)
            .insert(Shoot::new(Damage::new(25.0), 50.0));
        frame(&mut world, FRAME);
        assert!(world.get::<Shoot>(shooter).is_none());
        assert_eq!(
            (health(&world, near), health(&world, behind)),
            (75.0, 100.0)
        );
        let fired = sent::<Shot>(&world);
        assert!((fired[0].to.z + 2.5).abs() < 1e-4);
        // A wall in front of the near one: the shot ends there, nobody is hurt.
        let level = wall(&mut world, -1.0);
        world
            .entity_mut(shooter)
            .insert((level, Shoot::new(Damage::new(25.0), 50.0)));
        frame(&mut world, FRAME);
        assert_eq!(health(&world, near), 75.0);
        let fired = sent::<Shot>(&world);
        assert!(
            matches!(fired[1].hit, Some(FirstHit::Level(_))) && (fired[1].to.z + 1.0).abs() < 1e-4
        );
        // Into the open: the line ends at its reach.
        world
            .entity_mut(shooter)
            .insert(Shoot::new(Damage::new(25.0), 50.0).towards(Vec3::X));
        frame(&mut world, FRAME);
        let fired = sent::<Shot>(&world);
        assert!(fired[2].hit.is_none() && (fired[2].to.x - 50.0).abs() < 1e-3);
    }
}
