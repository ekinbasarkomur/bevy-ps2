//! What a hit carries, whose it is, and the message that says so.
//!
//! - [`Damage`]: how much, of which kind, with how much push: three numbers the game
//!   gives meaning to. Carried by whatever hits: a [`Hitbox`](crate::Hitbox), a
//!   [`Projectile`](crate::Projectile), a [`Shoot`](crate::Shoot).
//! - [`HitLanded`]: the message each of those sends when it meets a
//!   [`Collider`](crate::Collider): who, whom, with what, where.
//! - [`Hurtbox`]: on a collider that is a part of something (a head, a shield): whose
//!   part it is.
//! - [`HitGate`]: a function of the game's that is asked before a hit is made, and can
//!   say that there is none (the same side, a ghost).
//! - [`HitSides`]: the two questions above as a system parameter, for a system of the
//!   game's that sends hits of its own.
//! - [`InLevel`]: which level's walls a shot or a projectile meets, when it is not the
//!   one [`Levels`] has in play.
//!
//! **What a hit means is not here.** Health, kinds of damage and resistance, teams,
//! what a death does: those are rules of a game, and the engine has none of them. A
//! game writes its own from [`HitLanded`], or uses the example library `crates/rules`
//! (`docs/rules.md` teaches it step by step). The test for what belongs in the engine:
//! every game uses it, and a game could not do it by reading a message.
//!
//! The target's shape is its `Collider`, and its layer says what may hit it (the
//! [`HitFilter`](crate::HitFilter) of the hitbox or projectile names the layers it
//! sees). Nothing here runs by itself: the jobs are those of the hitboxes and
//! projectiles, and the message is registered by their hooks (see [`message`]).
//!
//! Every function here is `#[inline]`: see the note at the top of `hits.rs`.
//!
//! `docs/hits.md` is the guide.
use crate::levels::Levels;
use crate::scene::{Collision, Properties, SceneId, Scenes, Value};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;

/// What a hit does to its target: carried by a [`Hitbox`](crate::Hitbox), a
/// [`Projectile`](crate::Projectile) or a [`Shoot`](crate::Shoot), and handed on in
/// the [`HitLanded`] message.
///
/// ```ignore
/// const SLASH: Damage = Damage::new(12.0).of_kind(BLADE).with_knock(3.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Damage {
    /// How much: a number the game gives meaning to (the health it takes, in a game
    /// with health). The engine only carries it.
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

/// On an entity with a [`Collider`](crate::Collider) that is a part of something else:
/// a hit on this collider is a hit on `owner`. A head, a shield, the parts of a large
/// enemy.
///
/// Several parts of one owner count as one target: a blade that passes through the
/// body and the head hits once in a swing (whichever part it met first), and
/// [`HitLanded::collider`] says which part that was. What a hit on a part is worth is
/// a rule of the game's, read from there (the example library's `HurtScale` is one).
///
/// ```ignore
/// commands.spawn((Hurtbox::of(enemy), Collider::sphere(0.2).with_layers(ENEMY, 0), ChildOf(head)));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hurtbox {
    /// Who is hit.
    pub owner: Entity,
}

impl Hurtbox {
    /// A part of `owner`.
    pub const fn of(owner: Entity) -> Hurtbox {
        Hurtbox { owner }
    }
}

/// Which level's collision this entity's shots and projectiles meet, and its
/// [`AimProbe`](crate::AimProbe): for a level made in code ([`Scenes::add_collision`])
/// or loaded without [`Levels`]. Without it, the level `Levels` has in play; with
/// neither, only colliders are met.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct InLevel(pub SceneId);

/// A [`Hitbox`](crate::Hitbox), a [`Projectile`](crate::Projectile) or a
/// [`Shoot`](crate::Shoot) has met a target. This is all the engine says about a hit;
/// what it does to the target is the game's to decide, by reading it. A game may also
/// write one itself (a trap, an explosion), and whatever reads hits takes it the same
/// way.
///
/// Sent after the game's `Update`: a system in `Update` reads it the frame after, and
/// one in `PostUpdate` after [`Ps2Systems::LateJobs`](crate::Ps2Systems) reads a
/// blade's or a shot's hit in the frame it lands. Such a system may also change the
/// message where it lies (Bevy's `MessageMutator`): what is read later sees the
/// change. Either entity may be gone by then: ask with `Query::get`.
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
    /// What it carries, as the attack said it.
    pub damage: Damage,
    /// Where: a point of the target's collider.
    pub point: Vec3,
    /// The direction from the target towards what hit it there, length 1.
    pub normal: Vec3,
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

/// Makes [`HitLanded`] known to a world in which nothing that sends one exists yet: a
/// system of the game's that reads hits (its health, its score) may then run from the
/// first frame. The engine does the same when the first hit area, projectile or blast
/// appears; calling this as well does no harm.
///
/// ```ignore
/// bevy_ps2::expect_hits(app.world_mut());
/// app.add_systems(PostUpdate, take_hits.after(Ps2Systems::LateJobs));
/// ```
///
/// (The code that makes a message known is some 7 KiB for each message, and once more
/// for each crate it is compiled in. This function is `#[inline]`, like the hooks that
/// do the same for the engine's components: all of them are compiled into the game,
/// and the game has that code once.)
#[inline]
pub fn expect_hits(world: &mut World) {
    message::<HitLanded>(&mut DeferredWorld::from(&mut *world));
    world.flush();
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
}

impl HitSides<'_, '_> {
    /// Who a hit by `attacker` on the collider of `collider` is a hit on: the owner its
    /// [`Hurtbox`] names, or the collider's own entity. `None` when it is no hit: the
    /// attacker itself, or one its [`HitGate`] does not send.
    #[inline]
    pub fn target_of(&self, attacker: Entity, collider: Entity) -> Option<Entity> {
        let target = self.owner_of(collider);
        (target != attacker && self.sends(attacker, target)).then_some(target)
    }

    /// The entity a collider is a part of: the owner its [`Hurtbox`] names, or itself.
    #[inline]
    pub fn owner_of(&self, collider: Entity) -> Entity {
        self.hurtboxes
            .get(collider)
            .map_or(collider, |part| part.owner)
    }

    /// Whether the game lets a hit by `attacker` on `target` through: `false` only
    /// when both have a [`HitGate`] and the attacker's function says so.
    #[inline]
    pub fn sends(&self, attacker: Entity, target: Entity) -> bool {
        match (self.gates.get(attacker), self.gates.get(target)) {
            (Ok(ours), Ok(theirs)) => (ours.sends)(ours.key, theirs.key),
            _ => true,
        }
    }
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
    use crate::jobs;
    use bevy_ecs::message::{MessageRegistry, Messages};
    use bevy_time::Time;
    use bevy_transform::components::{GlobalTransform, Transform};
    use core::time::Duration;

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

    /// Something that takes hits, for the tests of what sends them: what is `left` goes
    /// down by the amount of every [`HitLanded`] on the entity, in the frame it is
    /// sent, and not below nothing. (Health is a rule of games, and lives outside the engine.)
    #[derive(Component)]
    #[component(on_add = enlist_target)]
    pub(crate) struct Target {
        pub(crate) left: f32,
    }

    impl Target {
        pub(crate) fn new(whole: f32) -> Target {
            Target { left: whole }
        }
    }

    fn enlist_target(mut world: DeferredWorld, _: bevy_ecs::lifecycle::HookContext) {
        message::<HitLanded>(&mut world);
        // After every other late job: a blade's or a shot's hit counts this frame.
        jobs::enlist_late_first::<Target>(&mut world, u8::MAX, |world, state, _| {
            type Taking<'w, 's> = (
                MessageReader<'w, 's, HitLanded>,
                Query<'w, 's, &'static mut Target>,
            );
            jobs::with::<Taking>(world, state, |(mut hits, mut targets)| {
                for hit in hits.read() {
                    if let Ok(mut target) = targets.get_mut(hit.target) {
                        target.left = (target.left - hit.damage.amount).max(0.0);
                    }
                }
            });
        });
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
/// object of the same scene (the body a head belongs to). The object needs a
/// `Collider`.
impl crate::FromScene for Hurtbox {
    fn from_scene(
        value: &Value,
        _: &Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(owner) = scene.named(value) {
            entity.insert(Hurtbox::of(owner));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let all = Properties(alloc::vec![(
            String::from("Hurtbox"),
            Value::Text(String::from("Body"))
        )]);
        place_for_test::<Hurtbox>(&mut world, head, "Hurtbox", &all, &[("Body", body)]);
        assert_eq!(world.get::<Hurtbox>(head), Some(&Hurtbox::of(body)));
        // A name that no object has gives nothing.
        place_for_test::<Hurtbox>(&mut world, hand, "Hurtbox", &all, &[]);
        assert!(world.get::<Hurtbox>(hand).is_none());
    }

    #[test]
    fn a_gate_is_asked_with_the_attackers_function_and_the_two_keys() {
        use bevy_ecs::system::SystemState;
        fn up_only(attacker: u32, target: u32) -> bool {
            attacker < target
        }
        fn never(_: u32, _: u32) -> bool {
            false
        }
        let mut world = World::new();
        let low = world
            .spawn(HitGate {
                key: 1,
                sends: up_only,
            })
            .id();
        let high = world
            .spawn(HitGate {
                key: 2,
                sends: never,
            })
            .id();
        let open = world.spawn_empty().id();
        let part = world.spawn(Hurtbox::of(high)).id();
        let mut state = SystemState::<HitSides>::new(&mut world);
        let sides = state.get(&world).unwrap();
        // The attacker's function decides; the target's own is not asked.
        assert_eq!(sides.target_of(low, high), Some(high));
        assert_eq!(sides.target_of(high, low), None);
        // A part is its owner, and the owner's gate is the one looked at.
        assert_eq!(sides.target_of(low, part), Some(high));
        assert_eq!(sides.target_of(high, part), None);
        // Without a gate on both sides nothing is asked; nothing hits itself.
        assert_eq!(sides.target_of(high, open), Some(open));
        assert_eq!(sides.target_of(open, low), Some(low));
        assert_eq!(sides.target_of(open, open), None);
    }
}
