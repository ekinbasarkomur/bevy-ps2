//! Kinds of damage: names for the numbers in [`Damage::kind`], and a target that takes
//! more or less of some kinds.
//!
//! - [`Damage::PHYSICAL`] (0, what a `Damage` is unless told otherwise) and
//!   [`Damage::FIRE`] (1); a game's own kinds start at [`Damage::OWN`];
//! - [`Resistance`]: on a target, the share it takes of each kind: half of fire, none
//!   of poison, twice of ice.
//!
//! A hit carries one kind. An attack of two kinds is two hits: a burning blade is a
//! [`Hitbox`](crate::Hitbox) of physical damage with a
//! [`BlastOnHit`](crate::BlastOnHit) of fire, and the target takes each as its
//! `Resistance` says.
//!
//! A game that names no kind and has no `Resistance` has none of this code, and every
//! hit is taken as it was before there were kinds: the job is put on the list by the
//! component's `on_add` hook.
//!
//! Every function here is `#[inline]`: see the note at the top of `hits.rs`.
//!
//! `docs/blast.md` has the guide, in "Kinds of damage".
use crate::damage::{Damage, HitLanded};
use crate::jobs::{self, State};
use crate::scene::{Properties, Value};
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::message::{MessageCursor, Messages};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use core::time::Duration;

impl Damage {
    /// The kind of a blade, a fist, a fall: 0, what a [`Damage`] is unless
    /// [`of_kind`](Damage::of_kind) says otherwise.
    pub const PHYSICAL: u8 = 0;
    /// The kind of fire: 1.
    pub const FIRE: u8 = 1;
    /// The first number that is a game's own to name (`const ICE: u8 = Damage::OWN;`,
    /// `const POISON: u8 = Damage::OWN + 1;`). The numbers below it are the engine's.
    pub const OWN: u8 = 4;
}

/// On a target: the share it takes of each kind of damage. Each [`HitLanded`] on the
/// entity has its [`Damage::amount`] multiplied by the share for its
/// [`Damage::kind`] before [`Health`](crate::Health) takes it, so [`Hurt`](crate::Hurt)
/// and what the reactions read next frame carry the amount after resistance. The push
/// ([`Damage::knock`]) is left as it is.
///
/// ```ignore
/// // Half of fire, nothing of poison, twice of ice; everything else as it comes.
/// commands.entity(salamander).insert(
///     Resistance::NONE.taking(Damage::FIRE, 0.5).taking(POISON, 0.0).taking(ICE, 2.0),
/// );
/// ```
///
/// It is looked for on the hit's target: the owner a [`Hurtbox`](crate::Hurtbox)
/// names, not the part.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct Resistance {
    /// The share taken of each of the first [`Resistance::KINDS`] kinds, by its
    /// number: 1 as it comes, 0.5 half, 0 none, 2 twice. A kind past them is taken as
    /// it comes.
    pub shares: [f32; Resistance::KINDS],
}

impl Resistance {
    /// How many kinds a `Resistance` has a share for: kinds 0 to 7.
    pub const KINDS: usize = 8;

    /// Everything as it comes.
    pub const NONE: Resistance = Resistance {
        shares: [1.0; Resistance::KINDS],
    };

    /// The same, taking `share` of damage of `kind` (a kind past
    /// [`Resistance::KINDS`]: nothing changes).
    #[inline]
    pub const fn taking(mut self, kind: u8, share: f32) -> Resistance {
        if (kind as usize) < Resistance::KINDS {
            self.shares[kind as usize] = share;
        }
        self
    }

    /// The share taken of `kind`.
    #[inline]
    pub fn share_of(&self, kind: u8) -> f32 {
        self.shares.get(kind as usize).copied().unwrap_or(1.0)
    }
}

impl Default for Resistance {
    #[inline]
    fn default() -> Resistance {
        Resistance::NONE
    }
}

/// The late rank of the job: after everything that sends a hit in the frame (the hit
/// areas and shots, then the blasts), before the job that takes hits into
/// [`Health`](crate::Health).
const BEFORE_HEALTH: u8 = u8::MAX - 1;

#[inline]
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late_first::<Resistance>(&mut world, BEFORE_HEALTH, resist);
}

// The hits are looked for, not asked for: whatever sends a hit makes the message
// known, and a game in which nothing does has nothing to scale. (Making it known from
// here as well would put Bevy's code for that into the program a second time, 14 KiB
// on the console.)
type Resisting<'w, 's> = (
    Option<ResMut<'w, Messages<HitLanded>>>,
    Local<'s, MessageCursor<HitLanded>>,
    Query<'w, 's, &'static Resistance>,
);

/// The job of a game with a [`Resistance`]: scales each hit of the frame on a target
/// that has one, where it lies.
#[inline]
fn resist(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Resisting>(world, state, |(hits, mut read, resistances)| {
        let Some(mut hits) = hits else {
            return;
        };
        for hit in read.read_mut(&mut hits) {
            if let Ok(resistance) = resistances.get(hit.target) {
                let share = resistance.share_of(hit.damage.kind);
                if share != 1.0 {
                    hit.damage.amount *= share;
                }
            }
        }
    });
}

/// `app.property::<Resistance>("Resistance")`: the property's number is the share
/// taken of one kind of damage, `ResistanceKind` beside it says which (1, fire, unless
/// set). Resistance to several kinds is set in code.
impl crate::FromProperty for Resistance {
    #[inline]
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let share = value.number()?;
        let kind = all.number("ResistanceKind").unwrap_or(1.0);
        (0.0..Resistance::KINDS as f32)
            .contains(&kind)
            .then(|| Resistance::NONE.taking(kind as u8, share))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::damage::testing::{frame, sent, world};
    use crate::damage::{Health, Hurt, Hurtbox};
    use bevy_math::Vec3;

    fn hit(target: Entity, collider: Entity, damage: Damage) -> HitLanded {
        HitLanded {
            attacker: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            target,
            collider,
            damage,
            point: Vec3::ZERO,
            normal: Vec3::Y,
        }
    }

    #[test]
    fn a_hit_is_scaled_by_the_share_for_its_kind_before_health_takes_it() {
        let mut world = world();
        // The health first: the order on the list is by rank, not by who came first.
        let target = world.spawn(Health::new(100.0)).id();
        let plain = world.spawn(Health::new(100.0)).id();
        world.flush();
        world.entity_mut(target).insert(
            Resistance::NONE
                .taking(Damage::FIRE, 0.5)
                .taking(Damage::OWN, 0.0),
        );
        // A part of the target with a resistance of its own, which is not looked at.
        let part = world
            .spawn((
                Hurtbox::of(target),
                Resistance::NONE.taking(Damage::FIRE, 0.0),
            ))
            .id();
        world.flush();
        let fire = Damage::new(20.0).of_kind(Damage::FIRE).with_knock(3.0);
        for (to, collider, damage) in [
            (target, target, fire),
            (target, part, fire),
            (target, target, Damage::new(20.0)),
            (target, target, Damage::new(20.0).of_kind(Damage::OWN)),
            (plain, plain, fire),
        ] {
            world.write_message(hit(to, collider, damage));
        }
        frame(&mut world, 0.02);
        let now = |entity| world.get::<Health>(entity).map(|health| health.now);
        // 10 and 10 of fire, 20 physical, nothing of its own kind.
        assert_eq!((now(target), now(plain)), (Some(60.0), Some(80.0)));
        let hurts = sent::<Hurt>(&world);
        let amounts: alloc::vec::Vec<_> = hurts.iter().map(|hurt| hurt.damage.amount).collect();
        assert_eq!(amounts, [10.0, 10.0, 20.0, 0.0, 20.0]);
        // The push is left as it was, and the message itself says what was taken.
        assert_eq!(hurts[0].damage.knock, 3.0);
        assert_eq!(sent::<HitLanded>(&world)[0].damage.amount, 10.0);
        // The next frame scales nothing a second time.
        frame(&mut world, 0.02);
        assert_eq!(sent::<HitLanded>(&world)[0].damage.amount, 10.0);
    }

    #[test]
    fn shares_are_by_kind_and_a_kind_without_room_is_taken_whole() {
        let resistance = Resistance::NONE.taking(3, 2.0).taking(8, 0.0);
        assert_eq!(resistance.share_of(3), 2.0);
        assert_eq!(resistance.share_of(Damage::PHYSICAL), 1.0);
        assert_eq!(resistance.share_of(8), 1.0);
        assert_eq!(resistance.share_of(255), 1.0);
        assert_eq!(Resistance::default(), Resistance::NONE);
        const { assert!((Damage::OWN as usize) < Resistance::KINDS) };
    }
}
