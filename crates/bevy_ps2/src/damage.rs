//! Damage and health: what a hit carries, who takes it, and the messages that say so.
//!
//! - [`Damage`]: how much, of which kind, with how much push. Carried by whatever hits:
//!   a [`Hitbox`](crate::Hitbox), a [`Projectile`](crate::Projectile), a
//!   [`Shoot`](crate::Shoot).
//! - [`HitLanded`]: the message each of those sends when it meets a
//!   [`Collider`](crate::Collider). Always sent, whether or not the target has health.
//! - [`Health`]: on a target, lowered by the hits on it; [`Hurt`] says by how much,
//!   [`Died`] that it reached zero. A time without harm after each hit is a setting.
//!   [`Health::revive`] stands the dead up again, and [`Revived`] says so for an entity
//!   with a [`TellRevived`].
//! - [`Hurtbox`]: on a collider that is a part of something (a head, a shield): whose
//!   health its hits count for, and how much more or less they hurt.
//! - [`Team`]: things of the same team do not hit each other.
//! - [`InLevel`]: which level's walls a shot or a projectile meets, when it is not the
//!   one [`Levels`] has in play.
//!
//! The target's shape is its `Collider`, and its layer says what may hit it (the
//! [`HitFilter`](crate::HitFilter) of the hitbox or projectile names the layers it
//! sees). Nothing here runs in a game that uses none of these components: each one's
//! job is put on the list by the component's `on_add` hook, and the messages are
//! registered by the same hooks (see [`messages`]).
//!
//! Every function here is `#[inline]`: see the note at the top of `hits.rs`.
//!
//! `docs/hits.md` is the guide.
use crate::jobs::{self, State};
use crate::levels::Levels;
use crate::scene::{Collision, Properties, SceneId, Scenes, Value};
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::message::{MessageRegistry, Messages};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use core::time::Duration;

/// What a hit does to its target: carried by a [`Hitbox`](crate::Hitbox), a
/// [`Projectile`](crate::Projectile) or a [`Shoot`](crate::Shoot), and handed on in
/// the [`HitLanded`] message.
///
/// ```ignore
/// const SLASH: Damage = Damage::new(12.0).of_kind(BLADE).with_knock(3.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Damage {
    /// How much health it takes.
    pub amount: f32,
    /// Which kind of damage, a number the game gives meaning to (0 unless set): a
    /// blade, fire, a fall. The engine only carries it.
    pub kind: u8,
    /// How hard it pushes, in metres a second, for the game to apply to what it hit
    /// (away from [`HitLanded::normal`]). The engine only carries it.
    pub knock: f32,
}

impl Damage {
    /// This much damage, of kind 0, with no push.
    pub const fn new(amount: f32) -> Damage {
        Damage {
            amount,
            kind: 0,
            knock: 0.0,
        }
    }

    /// The same, of this kind.
    pub const fn of_kind(mut self, kind: u8) -> Damage {
        self.kind = kind;
        self
    }

    /// The same, with this push.
    pub const fn with_knock(mut self, knock: f32) -> Damage {
        self.knock = knock;
        self
    }
}

/// Something that can be worn down by hits. The entity (or a [`Hurtbox`] that names
/// it) needs a [`Collider`](crate::Collider) for anything to hit it.
///
/// Every [`HitLanded`] on the entity takes its [`Damage::amount`] from `now`, unless the
/// entity is `safe` or already at zero. Each hit that counts sends [`Hurt`]; the one
/// that brings `now` to zero also sends [`Died`]. The entity is not despawned: the game
/// decides what dying is (an animation, a ragdoll, a respawn). To stand it up again,
/// call [`Health::revive`] (or [`Health::reset`], for a new round); the next death
/// sends `Died` again.
///
/// ```ignore
/// commands.spawn((Health::new(30.0).invulnerable_for(0.5), Collider::sphere(0.5), Transform::IDENTITY));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_health)]
pub struct Health {
    /// What is left. 0: dead.
    pub now: f32,
    /// What it is when whole.
    pub max: f32,
    /// A setting: after a hit that counts, the seconds during which no other does.
    /// 0 (the default): every hit counts.
    pub invulnerable: f32,
    /// The seconds left during which no hit counts. Set by a hit (to `invulnerable`),
    /// counted down each frame; a game can set it itself (a dodge, a spawn).
    pub safe: f32,
}

impl Health {
    /// Whole, with this much health.
    pub const fn new(max: f32) -> Health {
        Health {
            now: max,
            max,
            invulnerable: 0.0,
            safe: 0.0,
        }
    }

    /// The same, safe for `seconds` after each hit that counts.
    pub const fn invulnerable_for(mut self, seconds: f32) -> Health {
        self.invulnerable = seconds;
        self
    }

    /// Whether nothing is left.
    pub fn is_dead(&self) -> bool {
        self.now <= 0.0
    }

    /// What is left as a share of the whole, 0 to 1: for a bar.
    pub fn fraction(&self) -> f32 {
        if self.max > 0.0 {
            (self.now / self.max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Gives back `amount`, never past `max`. (It brings the dead back too, as
    /// [`Health::revive`] does; `revive` is the one that says what it is doing.)
    pub fn heal(&mut self, amount: f32) {
        self.now = (self.now + amount).min(self.max);
    }

    /// Stands the dead up again with `amount` of health (never more than `max`), safe
    /// for its `invulnerable` seconds as after a hit, so that what killed it does not
    /// kill it again in the same frame. `true` if it was dead and now is not. The
    /// living are left as they are: call it without asking first.
    ///
    /// No message is owed for the old death: its [`Died`] was sent when it died. The
    /// next time `now` reaches zero, `Died` is sent again. A game that wants to hear
    /// of the standing up puts a [`TellRevived`] beside the health.
    ///
    /// ```ignore
    /// fn respawn(mut fallen: Query<(&mut Health, &mut Transform, &Checkpoint)>) {
    ///     for (mut health, mut place, checkpoint) in &mut fallen {
    ///         let whole = health.max;
    ///         if health.revive(whole) {
    ///             place.translation = checkpoint.0;
    ///         }
    ///     }
    /// }
    /// ```
    pub fn revive(&mut self, amount: f32) -> bool {
        if self.now > 0.0 || amount <= 0.0 {
            return false;
        }
        self.now = amount.min(self.max);
        self.safe = self.invulnerable;
        self.now > 0.0
    }

    /// As new: whole, and with no safe time running. For a new round or a level
    /// started again, dead or not.
    pub fn reset(&mut self) {
        (self.now, self.safe) = (self.max, 0.0);
    }

    /// Takes `amount` as a hit would: nothing while safe or dead; otherwise `now` goes
    /// down (not below 0) and the safe time starts. `true` if it counted. The job calls
    /// this for each [`HitLanded`]; a game may call it for harm that is no hit (a fall).
    pub fn take(&mut self, amount: f32) -> bool {
        if self.safe > 0.0 || self.now <= 0.0 {
            return false;
        }
        self.now = (self.now - amount).max(0.0);
        self.safe = self.invulnerable;
        true
    }
}

/// On an entity with a [`Collider`](crate::Collider) that is a part of something else:
/// a hit on this collider is a hit on `owner`, with its damage multiplied by `scale`.
/// A head with twice the damage, a shield with none, the parts of a large enemy.
///
/// Several parts of one owner count as one target: a blade that passes through the
/// body and the head hits once in a swing (whichever part it met first).
///
/// ```ignore
/// commands.spawn((Hurtbox::of(enemy).scaled(2.0), Collider::sphere(0.2).with_layers(ENEMY, 0), ChildOf(head)));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Hurtbox {
    /// Who is hit.
    pub owner: Entity,
    /// What the damage's amount is multiplied by (1: as it is).
    pub scale: f32,
}

impl Hurtbox {
    /// A part of `owner`, hurt as much as the hit says.
    pub const fn of(owner: Entity) -> Hurtbox {
        Hurtbox { owner, scale: 1.0 }
    }

    /// The same, with the damage multiplied by `scale`.
    pub const fn scaled(mut self, scale: f32) -> Hurtbox {
        self.scale = scale;
        self
    }
}

/// Which side something is on, a number the game chooses. An attacker and a target
/// with the same team do not hit each other: no [`HitLanded`] is sent. Something without a
/// team can hit and be hit by anything its layers allow.
///
/// It is looked for on the attacker (a hitbox's or projectile's `owner`, or the entity
/// itself when it has none) and on the target (after [`Hurtbox`]).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Team(pub u8);

/// `app.property::<Team>("Team")`: the property's number is the team (0 to 255).
impl crate::FromProperty for Team {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        let team = value.number()?;
        (0.0..=255.0).contains(&team).then_some(Team(team as u8))
    }
}

/// `app.property::<Health>("Health")`: the property's number is the health when whole;
/// `Invulnerable` beside it the seconds without harm after each hit that counts.
impl crate::FromProperty for Health {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let max = value.number()?;
        Some(Health::new(max).invulnerable_for(all.number("Invulnerable").unwrap_or(0.0)))
    }
}

/// Which level's collision this entity's shots and projectiles meet, and its
/// [`AimProbe`](crate::AimProbe): for a level made in code ([`Scenes::add_collision`])
/// or loaded without [`Levels`]. Without it, the level `Levels` has in play; with
/// neither, only colliders are met.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct InLevel(pub SceneId);

/// A [`Hitbox`](crate::Hitbox), a [`Projectile`](crate::Projectile) or a
/// [`Shoot`](crate::Shoot) has met a target. Sent whether or not the target has
/// [`Health`]; a game may also write one itself (a trap, an explosion), and `Health`
/// takes it the same way.
///
/// Sent after the game's `Update`: a system in `Update` reads it the frame after.
/// Either entity may be gone by then: ask with `Query::get`.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct HitLanded {
    /// Who hit: the `owner` of the hitbox or projectile, or `source` when it has none.
    pub attacker: Entity,
    /// The entity with the hitbox, the projectile itself, or the one that shot.
    pub source: Entity,
    /// Who was hit: the collider's entity, or the owner its [`Hurtbox`] names.
    pub target: Entity,
    /// The entity whose collider was met.
    pub collider: Entity,
    /// What it does, after the hurtbox's scale.
    pub damage: Damage,
    /// Where: a point of the target's collider.
    pub point: Vec3,
    /// The direction from the target towards what hit it there, length 1.
    pub normal: Vec3,
}

/// A [`HitLanded`] has lowered a target's [`Health`]. Not sent for a hit that did not count
/// (the target was safe, or dead already).
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Hurt {
    pub target: Entity,
    pub attacker: Entity,
    pub damage: Damage,
    /// The health left.
    pub left: f32,
}

/// A target's [`Health`] has reached zero. Sent once, with the hit that did it.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Died {
    pub entity: Entity,
    /// The attacker of the last hit.
    pub by: Entity,
}

/// A [`Health`] that had reached zero has health again: after [`Health::revive`],
/// [`Health::reset`], [`Health::heal`], or `now` written by the game. Sent once for
/// each death, after the game's `Update` (a system in `Update` reads it the frame
/// after), and before the frame's hits are taken: one that is stood up and struck
/// down in the same frame sends `Revived`, then [`Died`].
///
/// **Only for an entity with a [`TellRevived`]**. Without one nothing keeps track of
/// the dead and nothing is sent.
///
/// ```ignore
/// commands.spawn((Health::new(100.0).invulnerable_for(1.0), TellRevived::default()));
///
/// fn stand_up(mut revived: MessageReader<Revived>, mut states: Query<&mut Doing>) {
///     for back in revived.read() {
///         if let Ok(mut doing) = states.get_mut(back.entity) {
///             *doing = Doing::GettingUp;
///         }
///     }
/// }
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Revived {
    pub entity: Entity,
}

/// Component, beside a [`Health`]: tells when the dead stand up. With it a
/// [`Revived`] message is sent each time the entity's health, having been at zero, is
/// above it again.
///
/// It keeps one thing: whether the entity is down (its [`Died`] was sent, or its
/// health was seen at zero after an `Update`). A game without a `TellRevived` has no
/// code for any of this; the message is made known when the first one is added (a
/// system that reads `Revived` and may run before that needs
/// `app.add_message::<Revived>()`, as for the other messages).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[component(on_add = enlist_revived)]
pub struct TellRevived {
    /// Down: a `Revived` is owed when it has health again.
    fallen: bool,
}

impl TellRevived {
    /// Whether the entity is down, as this component last saw it.
    pub fn fallen(&self) -> bool {
        self.fallen
    }
}

/// Registers the message `M` the first time something that sends it appears, from that
/// component's `on_add` hook: a game without such a component has no code for the
/// message.
///
/// A system that reads the message (`MessageReader<M>`) and may run before the first
/// such component exists needs the message registered already: the game adds
/// `app.add_message::<M>()`, which does no harm beside this.
pub(crate) fn message<M: Message>(world: &mut DeferredWorld) {
    if world.contains_resource::<Messages<M>>() {
        return;
    }
    world.commands().queue(|world: &mut World| {
        if !world.contains_resource::<Messages<M>>() {
            MessageRegistry::register_message::<M>(world);
        }
    });
}

/// The late rank of the job that takes hits into [`Health`]: after every other late
/// job, so that a blade's or a shot's hit this frame lowers the health this frame.
const AFTER_HITS: u8 = u8::MAX;

fn enlist_health(mut world: DeferredWorld, _: HookContext) {
    message::<HitLanded>(&mut world);
    message::<Hurt>(&mut world);
    message::<Died>(&mut world);
    jobs::enlist_late_first::<Health>(&mut world, AFTER_HITS, take_hits);
}

type Taking<'w, 's> = (
    MessageReader<'w, 's, HitLanded>,
    Query<'w, 's, &'static mut Health>,
    MessageWriter<'w, Hurt>,
    MessageWriter<'w, Died>,
);

/// The job of a game with a [`Health`]: counts the safe times down, then takes each
/// [`HitLanded`] of the frame.
fn take_hits(world: &mut World, state: &mut State, delta: Duration) {
    jobs::with::<Taking>(
        world,
        state,
        |(mut hits, mut healths, mut hurt, mut died)| {
            let seconds = delta.as_secs_f32();
            for mut health in &mut healths {
                // (Looked at before it is written: an entity nothing happens to does not
                // count as changed.)
                if health.safe > 0.0 {
                    health.safe = (health.safe - seconds).max(0.0);
                }
            }
            for hit in hits.read() {
                let Ok(mut health) = healths.get_mut(hit.target) else {
                    continue;
                };
                if health.safe > 0.0 || health.now <= 0.0 || !health.take(hit.damage.amount) {
                    continue;
                }
                hurt.write(Hurt {
                    target: hit.target,
                    attacker: hit.attacker,
                    damage: hit.damage,
                    left: health.now,
                });
                if health.now <= 0.0 {
                    died.write(Died {
                        entity: hit.target,
                        by: hit.attacker,
                    });
                }
            }
        },
    );
}

fn enlist_revived(mut world: DeferredWorld, _: HookContext) {
    message::<Died>(&mut world);
    message::<Revived>(&mut world);
    // Before the hits of the frame are taken: see `Revived`.
    jobs::enlist_late_first::<TellRevived>(&mut world, AFTER_HITS - 1, tell_revived);
}

type Telling<'w, 's> = (
    MessageReader<'w, 's, Died>,
    Query<'w, 's, (Entity, &'static Health, &'static mut TellRevived)>,
    MessageWriter<'w, Revived>,
);

/// The job of a game with a [`TellRevived`]: notes who died, and says who of them has
/// health again.
fn tell_revived(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Telling>(world, state, |(mut died, mut told, mut revived)| {
        // A death told last frame counts even if the game has stood it up since.
        for death in died.read() {
            if let Ok((_, _, mut tell)) = told.get_mut(death.entity)
                && !tell.fallen
            {
                tell.fallen = true;
            }
        }
        for (entity, health, mut tell) in &mut told {
            let down = health.now <= 0.0;
            if down != tell.fallen {
                if !down {
                    revived.write(Revived { entity });
                }
                tell.fallen = down;
            }
        }
    });
}

/// What the jobs that send [`HitLanded`]s ask about the two sides.
pub(crate) type Sides<'w, 's> = (
    Query<'w, 's, &'static Hurtbox>,
    Query<'w, 's, &'static Team>,
);

/// Who a hit by `attacker` on the collider of `collider` is a hit on, and with what
/// damage: through the collider's [`Hurtbox`] if it has one. `None` when it is no hit:
/// the attacker itself, or one of its own [`Team`].
pub(crate) fn target_of(
    (hurtboxes, teams): &Sides,
    attacker: Entity,
    collider: Entity,
    mut damage: Damage,
) -> Option<(Entity, Damage)> {
    let mut target = collider;
    if let Ok(part) = hurtboxes.get(collider) {
        target = part.owner;
        damage.amount *= part.scale;
    }
    if target == attacker {
        return None;
    }
    if let (Ok(ours), Ok(theirs)) = (teams.get(attacker), teams.get(target))
        && ours == theirs
    {
        return None;
    }
    Some((target, damage))
}

/// The level an entity's shots meet: its own [`InLevel`], or the one in play.
pub(crate) fn level_of<'a>(
    scenes: &'a Scenes,
    levels: &Levels,
    own: Option<&InLevel>,
) -> Option<&'a Collision> {
    let scene = own.map(|level| level.0).or_else(|| levels.scene())?;
    scenes.collision(scene)
}

/// A world with what the jobs of this module, `hitbox` and `projectile` need, for
/// their tests: no plugin, no schedule; a test moves time on and runs the lists itself.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::collide::{OverlapEnded, OverlapStarted, Overlaps};
    use bevy_time::Time;
    use bevy_transform::components::{GlobalTransform, Transform};

    pub(crate) fn world() -> World {
        let mut world = World::new();
        world.insert_resource(jobs::Jobs::default());
        world.insert_resource(Time::<()>::default());
        world.insert_resource(Overlaps::default());
        world.insert_resource(Scenes::default());
        world.insert_resource(Levels::default());
        MessageRegistry::register_message::<OverlapStarted>(&mut world);
        MessageRegistry::register_message::<OverlapEnded>(&mut world);
        MessageRegistry::register_message::<crate::AnimationEvent>(&mut world);
        world
    }

    /// One frame of `seconds`: the jobs before transforms are passed down, every root
    /// entity's `GlobalTransform` set from its `Transform`, then the late jobs.
    pub(crate) fn frame(world: &mut World, seconds: f32) {
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
        jobs::run(world);
        let mut places =
            world.query_filtered::<(&Transform, &mut GlobalTransform), Without<ChildOf>>();
        for (own, mut place) in places.iter_mut(world) {
            *place = GlobalTransform::from(*own);
        }
        jobs::run_late(world);
        world.flush();
    }

    /// Every message of one kind sent so far and not yet cleared.
    pub(crate) fn sent<M: Message + Clone>(world: &World) -> alloc::vec::Vec<M> {
        world
            .get_resource::<Messages<M>>()
            .map(|messages| messages.iter_current_update_messages().cloned().collect())
            .unwrap_or_default()
    }
}

/// `app.property_in_scene::<Hurtbox>("Hurtbox")`: the property names the owner, an
/// object of the same scene (the body a head belongs to), and `HurtScale` beside it is
/// what the damage is multiplied by (1 unless set). The object needs a `Collider`.
impl crate::FromScene for Hurtbox {
    fn from_scene(
        value: &Value,
        all: &Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(owner) = scene.named(value) {
            let scale = all.number("HurtScale").unwrap_or(1.0);
            entity.insert(Hurtbox::of(owner).scaled(scale));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{frame, sent, world};
    use super::*;

    fn hit(target: Entity, amount: f32) -> HitLanded {
        HitLanded {
            attacker: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            target,
            collider: target,
            damage: Damage::new(amount),
            point: Vec3::ZERO,
            normal: Vec3::Y,
        }
    }

    #[test]
    fn health_takes_hits_and_dies_once() {
        let mut world = world();
        let target = world.spawn(Health::new(25.0)).id();
        world.flush();
        for round in 0..4 {
            world.write_message(hit(target, 10.0));
            frame(&mut world, 0.02);
            let left = [15.0, 5.0, 0.0, 0.0][round];
            assert_eq!(
                world.get::<Health>(target).map(|health| health.now),
                Some(left)
            );
        }
        // Three hits counted; the fourth found it dead.
        assert_eq!(sent::<Hurt>(&world).len(), 3);
        assert_eq!(
            sent::<Died>(&world),
            [Died {
                entity: target,
                by: Entity::PLACEHOLDER
            }]
        );
    }

    #[test]
    fn a_safe_time_follows_each_hit_that_counts() {
        let mut world = world();
        let target = world.spawn(Health::new(100.0).invulnerable_for(0.1)).id();
        world.flush();
        let mut lefts = alloc::vec::Vec::new();
        // A hit every frame of 0.04 s: one in three counts.
        for _ in 0..9 {
            world.write_message(hit(target, 10.0));
            frame(&mut world, 0.04);
            lefts.push(world.get::<Health>(target).map_or(0.0, |health| health.now));
        }
        assert_eq!(
            lefts,
            [90.0, 90.0, 90.0, 80.0, 80.0, 80.0, 70.0, 70.0, 70.0]
        );
    }

    #[test]
    fn a_hit_on_something_without_health_is_only_a_message() {
        let mut world = world();
        let healthy = world.spawn(Health::new(5.0)).id();
        let plain = world.spawn_empty().id();
        world.flush();
        world.write_message(hit(plain, 10.0));
        frame(&mut world, 0.02);
        assert!(sent::<Hurt>(&world).is_empty());
        assert_eq!(
            world.get::<Health>(healthy).map(|health| health.now),
            Some(5.0)
        );
    }

    #[test]
    fn healing_stops_at_the_whole() {
        let mut health = Health::new(10.0);
        assert!(health.take(4.0));
        assert_eq!(health.fraction(), 0.6);
        health.heal(100.0);
        assert_eq!(health.now, 10.0);
        assert!(health.take(50.0) && health.is_dead() && !health.take(1.0));
    }

    #[test]
    fn the_revived_die_again_and_only_the_dead_are_revived() {
        let mut health = Health::new(10.0).invulnerable_for(0.5);
        // The living are left alone: no health given, no safe time started.
        assert!(health.take(4.0));
        health.safe = 0.0;
        assert!(!health.revive(10.0));
        assert_eq!((health.now, health.safe), (6.0, 0.0));
        assert!(health.take(6.0) && health.is_dead());
        // Nothing is no health to stand up with; more than the whole is the whole.
        assert!(!health.revive(0.0) && health.is_dead());
        assert!(health.revive(25.0));
        assert_eq!((health.now, health.safe), (10.0, 0.5));
        // Safe as after a hit; then it can be hurt, and die, again.
        assert!(!health.take(3.0));
        health.safe = 0.0;
        assert!(health.take(30.0) && health.is_dead());
        // As new, dead or alive.
        health.reset();
        assert_eq!(health, Health::new(10.0).invulnerable_for(0.5));
    }

    #[test]
    fn each_death_is_told_once_and_a_revival_only_where_it_is_asked_for() {
        for asked in [false, true] {
            let mut world = world();
            let target = world.spawn(Health::new(10.0).invulnerable_for(0.1)).id();
            let other = world.spawn(Health::new(10.0)).id();
            if asked {
                world.entity_mut(target).insert(TellRevived::default());
            }
            world.flush();
            let frame_with = |world: &mut World, hits: &[Entity]| {
                for &target in hits {
                    world.write_message(hit(target, 10.0));
                }
                frame(world, 0.04);
                (sent::<Died>(world).len(), sent::<Revived>(world).len())
            };
            // Both die. More hits on the dead: nothing more is said.
            assert_eq!(frame_with(&mut world, &[target, other]), (2, 0));
            assert_eq!(frame_with(&mut world, &[target]), (2, 0));
            // One stands up. It is safe at first: the hit of this frame does not count.
            let stand = |world: &mut World| world.get_mut::<Health>(target).unwrap().revive(4.0);
            assert!(stand(&mut world) && !stand(&mut world));
            let told = usize::from(asked);
            assert_eq!(frame_with(&mut world, &[target]), (2, told));
            assert_eq!(world.get::<Health>(target).unwrap().now, 4.0);
            // Still told once, however long it lives; the other is despawned dead.
            world.despawn(other);
            assert_eq!(frame_with(&mut world, &[]), (2, told));
            assert_eq!(frame_with(&mut world, &[]), (2, told));
            // Its safe time is over: the next hit kills it, and that is a new death.
            assert_eq!(frame_with(&mut world, &[target]), (3, told));
            // Whole again by `reset`, and struck down in the frame it is told of.
            world.get_mut::<Health>(target).unwrap().reset();
            assert_eq!(frame_with(&mut world, &[target]), (4, 2 * told));
            let down = world.get::<TellRevived>(target).map(TellRevived::fallen);
            assert_eq!(down, asked.then_some(false));
            frame_with(&mut world, &[]);
            let down = world.get::<TellRevived>(target).map(TellRevived::fallen);
            assert_eq!(down, asked.then_some(true));
        }
    }

    #[test]
    fn a_death_the_game_made_itself_is_seen_and_its_revival_told() {
        let mut world = world();
        // Dead when the component arrives; and one that never dies.
        let mut dead = Health::new(10.0);
        dead.now = 0.0;
        let target = world.spawn((dead, TellRevived::default())).id();
        let other = world
            .spawn((Health::new(10.0), TellRevived::default()))
            .id();
        world.flush();
        frame(&mut world, 0.04);
        assert!(sent::<Revived>(&world).is_empty());
        world.get_mut::<Health>(target).unwrap().heal(1.0);
        frame(&mut world, 0.04);
        assert_eq!(sent::<Revived>(&world), [Revived { entity: target }]);
        // Killed by the game's own hand (no hit, no `Died`), seen at the frame's end.
        world.get_mut::<Health>(target).unwrap().now = 0.0;
        frame(&mut world, 0.04);
        assert!(world.get_mut::<Health>(target).unwrap().revive(5.0));
        frame(&mut world, 0.04);
        assert_eq!(sent::<Revived>(&world).len(), 2);
        assert!(!world.get::<TellRevived>(other).unwrap().fallen());
    }

    #[test]
    fn blender_properties_make_health_and_a_team() {
        use crate::FromProperty;
        use alloc::string::String;
        let all = Properties(alloc::vec![
            (String::from("Health"), Value::Number(30.0)),
            (String::from("Invulnerable"), Value::Number(0.5)),
        ]);
        let health = Health::from_property(&Value::Number(30.0), &all).unwrap();
        assert_eq!(health, Health::new(30.0).invulnerable_for(0.5));
        let plain = Health::from_property(&Value::Number(8.0), &Properties::default());
        assert_eq!(plain, Some(Health::new(8.0)));
        let text = Value::Text(String::from("lots"));
        assert!(Health::from_property(&text, &all).is_none());
        assert_eq!(
            Team::from_property(&Value::Number(2.0), &all),
            Some(Team(2))
        );
        assert!(Team::from_property(&Value::Number(300.0), &all).is_none());
        assert!(Team::from_property(&text, &all).is_none());
    }

    #[test]
    fn a_hurtbox_names_its_owner() {
        use crate::properties::place_for_test;
        use alloc::string::String;
        let mut world = World::new();
        let (body, head, hand) = (
            world.spawn_empty().id(),
            world.spawn_empty().id(),
            world.spawn_empty().id(),
        );
        let all = Properties(alloc::vec![
            (String::from("Hurtbox"), Value::Text(String::from("Body"))),
            (String::from("HurtScale"), Value::Number(2.0)),
        ]);
        place_for_test::<Hurtbox>(&mut world, head, "Hurtbox", &all, &[("Body", body)]);
        assert_eq!(
            world.get::<Hurtbox>(head),
            Some(&Hurtbox::of(body).scaled(2.0))
        );
        // A name that no object has gives nothing; alone, the damage is as it is.
        let alone = Properties(alloc::vec![(
            String::from("Hurtbox"),
            Value::Text(String::from("Body"))
        )]);
        place_for_test::<Hurtbox>(&mut world, hand, "Hurtbox", &alone, &[]);
        assert!(world.get::<Hurtbox>(hand).is_none());
        place_for_test::<Hurtbox>(&mut world, hand, "Hurtbox", &alone, &[("Body", body)]);
        assert_eq!(world.get::<Hurtbox>(hand), Some(&Hurtbox::of(body)));
    }
}
