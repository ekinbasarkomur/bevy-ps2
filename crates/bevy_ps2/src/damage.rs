//! Damage and health: what a hit carries, who takes it, and the messages that say so.
//!
//! - [`Damage`]: how much, of which kind, with how much push. Carried by whatever hits:
//!   a [`Hitbox`](crate::Hitbox), a [`Projectile`](crate::Projectile), a
//!   [`Shoot`](crate::Shoot).
//! - [`HitLanded`]: the message each of those sends when it meets a
//!   [`Collider`](crate::Collider). Always sent, whether or not the target has health.
//! - [`Health`]: on a target, lowered by the hits on it; [`Hurt`] says by how much,
//!   [`Died`] that it reached zero. A time without harm after each hit is a setting.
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
/// decides what dying is (an animation, a ragdoll, a respawn).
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

    /// Gives back `amount`, never past `max`. (Also brings the dead back.)
    pub fn heal(&mut self, amount: f32) {
        self.now = (self.now + amount).min(self.max);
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

/// Registers the message `M` the first time something that sends it appears, from that
/// component's `on_add` hook: a game without such a component has no code for the
/// message.
///
/// A system that reads the message (`MessageReader<M>`) and may run before the first
/// such component exists needs the message registered already: the game adds
/// `app.add_message::<M>()`, which does no harm beside this.
#[inline]
pub(crate) fn message<M: Message>(world: &mut DeferredWorld) {
    // (The one function for it, the public one: a game or a library that makes a
    // message known the same way shares this code.)
    crate::level_ref::register_message::<M>(world);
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

/// A rule of the game's about which hits are sent at all, as a number and a function:
/// the engine carries the number and asks the function, and gives neither a meaning.
///
/// When the attacker (a hitbox's or projectile's `owner`, or the entity itself when it
/// has none) and the target (after [`Hurtbox`]) both have one, the attacker's `sends`
/// is asked with the two keys before the hit is made. `false`: there is no hit. No
/// [`HitLanded`] is sent, a projectile flies on through without using up a pierce, and
/// a swing has not counted the target. Something without a gate hits and is hit by
/// anything its layers allow.
///
/// Sides that do not hit their own, factions, a duel in which only two may hurt each
/// other: each is a function of two numbers. (The example library's `Team` is this
/// with "the keys differ".)
///
/// ```ignore
/// fn foes(mine: u32, theirs: u32) -> bool {
///     mine != theirs
/// }
/// commands.entity(guard).insert(HitGate { key: 2, sends: foes });
/// ```
///
/// A game that puts none on anything has no code of its own for it, and the function
/// is in the program only because the game named it.
#[derive(Component, Clone, Copy, Debug)]
pub struct HitGate {
    /// A number the game gives meaning to: a team, a faction, a phase.
    pub key: u32,
    /// Whether a hit by the one with the first key on the one with the second is sent.
    pub sends: fn(attacker: u32, target: u32) -> bool,
}

/// What the jobs that send [`HitLanded`]s ask about the two sides: which entity a
/// collider is a part of ([`Hurtbox`]) and whether the game lets the hit through
/// ([`HitGate`]). A system parameter, for a system of the game's that sends hits of
/// its own (a trap, a spell) by the same rules:
///
/// ```ignore
/// fn spikes(sides: HitSides, mut hits: MessageWriter<HitLanded>, /* ... */) {
///     // `collider` touches the spikes of `trap`.
///     if let Some(target) = sides.target_of(trap, collider) {
///         hits.write(HitLanded { attacker: trap, source: trap, target, collider, damage, point, normal });
///     }
/// }
/// ```
#[derive(bevy_ecs::system::SystemParam)]
pub struct HitSides<'w, 's> {
    hurtboxes: Query<'w, 's, &'static Hurtbox>,
    gates: Query<'w, 's, &'static HitGate>,
    teams: Query<'w, 's, &'static Team>,
}

impl HitSides<'_, '_> {
    /// Who a hit by `attacker` on the collider of `collider` is a hit on: the owner its
    /// [`Hurtbox`] names, or the collider's own entity. `None` when it is no hit: the
    /// attacker itself, or one its [`HitGate`] does not send.
    #[inline]
    pub fn target_of(&self, attacker: Entity, collider: Entity) -> Option<Entity> {
        self.scaled(attacker, collider, Damage::default())
            .map(|(target, _)| target)
    }

    #[inline]
    pub(crate) fn scaled(
        &self,
        attacker: Entity,
        collider: Entity,
        mut damage: Damage,
    ) -> Option<(Entity, Damage)> {
        let mut target = collider;
        if let Ok(part) = self.hurtboxes.get(collider) {
            target = part.owner;
            damage.amount *= part.scale;
        }
        if target == attacker {
            return None;
        }
        if let (Ok(ours), Ok(theirs)) = (self.gates.get(attacker), self.gates.get(target))
            && !(ours.sends)(ours.key, theirs.key)
        {
            return None;
        }
        if let (Ok(ours), Ok(theirs)) = (self.teams.get(attacker), self.teams.get(target))
            && ours == theirs
        {
            return None;
        }
        Some((target, damage))
    }
}

pub(crate) type Sides<'w, 's> = HitSides<'w, 's>;

/// Who a hit by `attacker` on the collider of `collider` is a hit on, and with what
/// damage: see [`HitSides::target_of`].
#[inline]
pub(crate) fn target_of(
    sides: &Sides,
    attacker: Entity,
    collider: Entity,
    damage: Damage,
) -> Option<(Entity, Damage)> {
    sides.scaled(attacker, collider, damage)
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
    use bevy_ecs::message::{MessageRegistry, Messages};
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
