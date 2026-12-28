//! Kinds of damage: names for the numbers in [`Damage::kind`](bevy_ps2::Damage), and a
//! target that takes more or less of some kinds.
//!
//! Not the engine: a rule from the example library `rules`. Depend on the crate or
//! copy this file into your game. To the engine a kind is a bare number that it
//! carries from the attack to the [`HitLanded`] message; which number is fire, and
//! what fire does to whom, is said here.
//!
//! - [`kind::PHYSICAL`] (0, what a `Damage` is unless told otherwise) and
//!   [`kind::FIRE`] (1); a game's own kinds start at [`kind::OWN`];
//! - [`Resistance`]: on a target, the share it takes of each kind: half of fire, none
//!   of poison, twice of ice;
//! - [`ResistancePlugin`]: adds [`resist`] in [`RuleSet::Resist`], before
//!   [`Health`](crate::Health) takes the frame's hits.
//!
//! A hit carries one kind. An attack of two kinds is two hits: a burning blade is a
//! [`Hitbox`](bevy_ps2::Hitbox) of physical damage with a second hit of fire.
use crate::RuleSet;
use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_ps2::{Field, FromProperty, HitLanded, Properties, PropertyApp, Value};

/// Names for kinds of damage: the numbers a game puts in
/// [`Damage::of_kind`](bevy_ps2::Damage::of_kind).
pub mod kind {
    /// The kind of a blade, a fist, a fall: 0, what a `Damage` is unless `of_kind`
    /// says otherwise.
    pub const PHYSICAL: u8 = 0;
    /// The kind of fire: 1.
    pub const FIRE: u8 = 1;
    /// The first number that is a game's own to name (`const ICE: u8 = kind::OWN;`,
    /// `const POISON: u8 = kind::OWN + 1;`). The numbers below it are this library's.
    pub const OWN: u8 = 4;
}

/// On a target: the share it takes of each kind of damage. Each [`HitLanded`] on the
/// entity has its amount multiplied by the share for its kind before
/// [`Health`](crate::Health) takes it, so [`Hurt`](crate::Hurt) and what reads the
/// message afterwards carry the amount after resistance. The push
/// ([`Damage::knock`](bevy_ps2::Damage)) is left as it is.
///
/// ```ignore
/// // Half of fire, nothing of poison, twice of ice; everything else as it comes.
/// commands.entity(salamander).insert(
///     Resistance::NONE.taking(kind::FIRE, 0.5).taking(POISON, 0.0).taking(ICE, 2.0),
/// );
/// ```
///
/// It is looked for on the hit's target: the owner a [`Hurtbox`](bevy_ps2::Hurtbox)
/// names, not the part.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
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
    pub const fn taking(mut self, kind: u8, share: f32) -> Resistance {
        if (kind as usize) < Resistance::KINDS {
            self.shares[kind as usize] = share;
        }
        self
    }

    /// The share taken of `kind`.
    pub fn share_of(&self, kind: u8) -> f32 {
        self.shares.get(kind as usize).copied().unwrap_or(1.0)
    }
}

impl Default for Resistance {
    fn default() -> Resistance {
        Resistance::NONE
    }
}

/// Adds [`resist`] in [`RuleSet::Resist`].
pub struct ResistancePlugin;

impl Plugin for ResistancePlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::expect_hits(app);
        crate::order(app);
        app.add_systems(PostUpdate, resist.in_set(RuleSet::Resist));
    }
}

/// Scales each hit of the frame on a target that has a [`Resistance`], where the
/// message lies.
pub fn resist(mut hits: MessageMutator<HitLanded>, resistances: Query<&Resistance>) {
    for hit in hits.read() {
        if let Ok(resistance) = resistances.get(hit.target) {
            let share = resistance.share_of(hit.damage.kind);
            if share != 1.0 {
                hit.damage.amount *= share;
            }
        }
    }
}

/// `app.property::<Resistance>("Resistance")`: the property's number is the share
/// taken of one kind of damage, `ResistanceKind` beside it says which (1, fire, unless
/// set). Resistance to several kinds is set in code.
impl FromProperty for Resistance {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let share = value.number()?;
        let kind = all.number("ResistanceKind").unwrap_or(1.0);
        (0.0..Resistance::KINDS as f32)
            .contains(&kind)
            .then(|| Resistance::NONE.taking(kind as u8, share))
    }
}

/// Registers the Blender properties of this rule and describes them for the tools:
/// `Resistance` and `ResistanceKind`.
pub fn properties(app: &mut App) {
    app.property::<Resistance>("Resistance")
        .describe(
            Field::number("Resistance", 0.5)
                .range(0.0, 100.0)
                .group("Rules")
                .on("an object with Health")
                .about("The share it takes of one kind of damage: 0.5 half, 0 none, 2 twice."),
        )
        .describe(
            Field::whole("ResistanceKind", 1)
                .range(0.0, 7.0)
                .group("Rules")
                .companion_of("Resistance")
                .about("Which kind of damage: 0 physical, 1 fire, 4 and up the game's own."),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{app, frame, hit, keep, send, sent};
    use crate::{Health, HealthPlugin, Hurt};
    use alloc::string::String;
    use alloc::vec::Vec;
    use bevy_ps2::{Damage, Hurtbox};

    #[test]
    fn a_hit_is_scaled_by_the_share_for_its_kind_before_health_takes_it() {
        let mut app = app();
        // The health first: the order is by set, not by which plugin came first.
        app.add_plugins((HealthPlugin, ResistancePlugin));
        keep::<Hurt>(&mut app);
        keep::<HitLanded>(&mut app);
        let target = app
            .world_mut()
            .spawn((
                Health::new(100.0),
                Resistance::NONE
                    .taking(kind::FIRE, 0.5)
                    .taking(kind::OWN, 0.0),
            ))
            .id();
        let plain = app.world_mut().spawn(Health::new(100.0)).id();
        // A part of the target with a resistance of its own, which is not looked at.
        let part = app
            .world_mut()
            .spawn((
                Hurtbox::of(target),
                Resistance::NONE.taking(kind::FIRE, 0.0),
            ))
            .id();
        let fire = Damage::new(20.0).of_kind(kind::FIRE).with_knock(3.0);
        for (to, collider, damage) in [
            (target, target, fire),
            (target, part, fire),
            (target, target, Damage::new(20.0)),
            (target, target, Damage::new(20.0).of_kind(kind::OWN)),
            (plain, plain, fire),
        ] {
            send(&mut app, hit(to, collider, damage));
        }
        frame(&mut app, 0.02);
        let now = |app: &App, entity| app.world().get::<Health>(entity).map(|health| health.now);
        // 10 and 10 of fire, 20 physical, nothing of its own kind.
        assert_eq!(
            (now(&app, target), now(&app, plain)),
            (Some(60.0), Some(80.0))
        );
        let hurts = sent::<Hurt>(&app);
        let amounts: Vec<_> = hurts.iter().map(|hurt| hurt.damage.amount).collect();
        assert_eq!(amounts, [10.0, 10.0, 20.0, 0.0, 20.0]);
        // The push is left as it was, and the message itself says what was taken.
        assert_eq!(hurts[0].damage.knock, 3.0);
        assert_eq!(sent::<HitLanded>(&app)[0].damage.amount, 10.0);
        // The next frame scales nothing a second time.
        frame(&mut app, 0.02);
        assert_eq!(now(&app, target), Some(60.0));
    }

    #[test]
    fn shares_are_by_kind_and_a_kind_without_room_is_taken_whole() {
        let resistance = Resistance::NONE.taking(3, 2.0).taking(8, 0.0);
        assert_eq!(resistance.share_of(3), 2.0);
        assert_eq!(resistance.share_of(kind::PHYSICAL), 1.0);
        assert_eq!(resistance.share_of(8), 1.0);
        assert_eq!(Resistance::default(), Resistance::NONE);
    }

    #[test]
    fn blender_properties_make_a_resistance_to_one_kind() {
        let all = Properties(alloc::vec![(
            String::from("ResistanceKind"),
            Value::Number(2.0)
        )]);
        assert_eq!(
            Resistance::from_property(&Value::Number(0.25), &all),
            Some(Resistance::NONE.taking(2, 0.25))
        );
        // Fire unless said.
        assert_eq!(
            Resistance::from_property(&Value::Number(2.0), &Properties::default()),
            Some(Resistance::NONE.taking(kind::FIRE, 2.0))
        );
        let past = Properties(alloc::vec![(
            String::from("ResistanceKind"),
            Value::Number(9.0)
        )]);
        assert!(Resistance::from_property(&Value::Number(0.5), &past).is_none());
        let text = Value::Text(String::from("some"));
        assert!(Resistance::from_property(&text, &all).is_none());
    }
}
