//! Rules: health, damage and death, written on top of the engine and kept out of it.
//!
//! **This is not the engine.** `bevy_ps2` says who was touched, by what, where and in
//! which frame ([`HitLanded`](bevy_ps2::HitLanded)); what that *means* is a rule of the
//! game. This crate is a small library of such rules, the ones the engine's examples
//! share. Depend on it, or copy the file of a rule into your game and change it: each
//! file stands alone, is short, and uses nothing of the engine that your own code
//! could not use.
//!
//! One rule a file, and a plugin for each, so that a game has the code of the rules it
//! adds and of no other:
//!
//! | Rule | File | Plugin | What it is |
//! |---|---|---|---|
//! | [`Health`], [`Hurt`], [`Died`] | `health.rs` | [`HealthPlugin`] | Hits wear a target down; messages say when it is hurt and when it dies |
//! | [`HurtScale`] | `part.rs` | [`HurtScalePlugin`] | A part that hurts more or less: a head, a shell |
//! | [`Resistance`], [`kind`] | `resist.rs` | [`ResistancePlugin`] | Kinds of damage, and a target that takes more or less of some |
//! | [`Team`] | `team.rs` | none: a component | The same side does not hit itself |
//! | [`KnockOnHit`] | `knock.rs` | [`KnockPlugin`] | Pushed back by a hit |
//! | [`SoundOnDeath`], [`BurstOnDeath`], [`DespawnOnDeath`] | `death.rs` | [`SoundOnDeathPlugin`], [`BurstOnDeathPlugin`], [`DespawnOnDeathPlugin`] | What a death looks and sounds like, and the clean-up |
//! | [`BlastOnDeath`] | `blast.rs` | [`BlastOnDeathPlugin`] | Something that bursts when it dies |
//! | [`ComeBack`], [`TellRevived`], [`Revived`] | `revive.rs` | [`ComeBackPlugin`], [`TellRevivedPlugin`] | The dead stand up again |
//! | [`HealOnTouch`] | `pickup.rs` | [`HealOnTouchPlugin`] | Something that gives health to who walks into it |
//!
//! Where in the frame they run is [`RuleSet`]. `docs/rules.md` is the guide, with the
//! game `examples/thicket` built on these step by step.
#![no_std]

extern crate alloc;

pub mod blast;
pub mod death;
pub mod health;
pub mod knock;
pub mod part;
pub mod pickup;
pub mod resist;
pub mod revive;
pub mod team;

pub use blast::{BlastOnDeath, BlastOnDeathPlugin};
pub use death::{
    BurstOnDeath, BurstOnDeathPlugin, DespawnOnDeath, DespawnOnDeathPlugin, SoundOnDeath,
    SoundOnDeathPlugin,
};
pub use health::{Died, Health, HealthPlugin, Hurt};
pub use knock::{KnockOnHit, KnockPlugin};
pub use part::{HurtScale, HurtScalePlugin};
pub use pickup::{HealOnTouch, HealOnTouchPlugin};
pub use resist::{Resistance, ResistancePlugin, kind};
pub use revive::{ComeBack, ComeBackPlugin, Revived, TellRevived, TellRevivedPlugin};
pub use team::Team;

use bevy_app::{App, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_ps2::Ps2Systems;
use bevy_transform::TransformSystems;

/// When the rules run, all in `PostUpdate`, around the engine's own work there:
///
/// | Set | Where | What runs in it |
/// |---|---|---|
/// | `React` | after [`Ps2Systems::Jobs`], before transforms are passed down | What answers last frame's hits and deaths: [`KnockOnHit`], [`SoundOnDeath`], [`BurstOnDeath`], [`ComeBack`] |
/// | `CleanUp` | after `React` | [`DespawnOnDeath`]: after the others, which may still need the entity |
/// | `Parts` | after [`Ps2Systems::LateJobs`] | [`HurtScale`]: this frame's hits are scaled by the part that was met |
/// | `Resist` | after `Parts` | [`Resistance`]: and by the share the target takes of their kind |
/// | `Health` | after `Resist` | [`Health`] takes them: [`Hurt`] and [`Died`] are sent |
/// | `Touch` | after `Health` | [`HealOnTouch`]: this frame's overlaps |
///
/// So a blade's hit of one frame lowers the health in that same frame, with its final
/// amount, and what reacts to the death does so in the next frame: the same frame in
/// which a system of the game in `Update` reads [`Died`].
///
/// A system of your own goes beside them by name:
///
/// ```ignore
/// app.add_systems(PostUpdate, armour.after(RuleSet::Resist).before(RuleSet::Health));
/// ```
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleSet {
    React,
    CleanUp,
    Parts,
    Resist,
    Health,
    Touch,
}

/// Puts the sets in their places. Every plugin of this crate calls it; doing so again
/// changes nothing.
#[inline]
pub fn order(app: &mut App) {
    app.configure_sets(
        PostUpdate,
        (
            (RuleSet::React, RuleSet::CleanUp)
                .chain()
                .after(Ps2Systems::Jobs)
                .before(TransformSystems::Propagate),
            // (The engine passes transforms down between the two halves. Said here as
            // well, so that the order holds in a world without the engine's plugin: a
            // unit test.)
            (
                RuleSet::CleanUp,
                RuleSet::Parts,
                RuleSet::Resist,
                RuleSet::Health,
                RuleSet::Touch,
            )
                .chain(),
            RuleSet::Parts.after(Ps2Systems::LateJobs),
        ),
    );
}

/// Makes [`HitLanded`](bevy_ps2::HitLanded) known to the world, the way the engine
/// does when the first hitbox or projectile appears: a system that reads it may then
/// run before there is one. (Through the engine's own function, and `#[inline]` like
/// it and like every plugin's `build` here: Bevy's code for making a message known is
/// then compiled once, into the game, and not once more into this crate.)
#[inline]
pub fn expect_hits(app: &mut App) {
    bevy_ps2::expect_hits(app.world_mut());
}

/// What the unit tests of the rules share: an `App` without the engine's plugin, whose
/// clock the test moves on itself.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use alloc::vec::Vec;
    use bevy_app::Last;
    use bevy_ecs::message::Messages;
    use bevy_math::Vec3;
    use bevy_ps2::{Damage, HitLanded};
    use bevy_time::Time;
    use core::time::Duration;

    /// Every message of one kind sent so far.
    #[derive(Resource)]
    pub struct Sent<M: Message>(pub Vec<M>);

    fn collect<M: Message + Clone>(mut read: MessageReader<M>, mut sent: ResMut<Sent<M>>) {
        sent.0.extend(read.read().cloned());
    }

    pub fn app() -> App {
        let mut app = App::new();
        app.insert_resource(Time::<()>::default());
        expect_hits(&mut app);
        app
    }

    /// Keeps every `M` that is sent, for [`sent`].
    pub fn keep<M: Message + Clone>(app: &mut App) {
        app.insert_resource(Sent::<M>(Vec::new()))
            .add_systems(Last, collect::<M>);
    }

    pub fn sent<M: Message + Clone>(app: &App) -> Vec<M> {
        app.world().resource::<Sent<M>>().0.clone()
    }

    /// One frame of `seconds`.
    pub fn frame(app: &mut App, seconds: f32) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
        app.update();
    }

    pub fn hit(target: Entity, collider: Entity, damage: Damage) -> HitLanded {
        HitLanded {
            attacker: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            target,
            collider,
            damage,
            point: Vec3::new(1.0, 2.0, 3.0),
            normal: Vec3::X,
        }
    }

    pub fn send(app: &mut App, hit: HitLanded) {
        app.world_mut()
            .resource_mut::<Messages<HitLanded>>()
            .write(hit);
    }
}
