//! Something that bursts when it dies: a barrel, a mine, a spore pod.
//!
//! Not the engine: a rule from the example library `rules`. Depend on the crate or
//! copy this file into your game. The engine has the blast itself
//! ([`Blast`](bevy_ps2::Blast): who is in reach, how far, behind which wall, and the
//! share each takes) and a way for a system to set one off ([`Blasts`]). *When* one
//! goes off is the game's to say, and "when it dies" needs to know what dying is: that
//! is [`Health`](crate::Health)'s [`Died`], so the rule is here.
//!
//! - [`BlastOnDeath`]: the component, holding the blast;
//! - [`BlastOnDeathPlugin`]: adds [`blast_on_death`] in [`RuleSet::React`], before the
//!   clean-up, so that what dies bursts before a
//!   [`DespawnOnDeath`](crate::DespawnOnDeath) of no seconds removes it.
//!
//! The whole rule is one loop over the deaths. A blast for any other moment of your
//! game (a fuse, a switch, the end of a spell) is the same loop over another message.
use crate::{Died, RuleSet};
use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use bevy_ps2::{
    Blast, BlastHit, Blasted, Blasts, Field, FromProperty, InLevel, Properties, PropertyApp, Unit,
    Value,
};
use bevy_transform::components::GlobalTransform;

/// Sets a [`Blast`] off when the entity's [`Health`](crate::Health) reaches zero
/// ([`Died`]).
///
/// ```ignore
/// commands.spawn((
///     Health::new(10.0),
///     Collider::sphere(0.5),
///     BlastOnDeath::new(Blast::new(4.0, Damage::new(30.0).of_kind(kind::FIRE))),
///     DespawnOnDeath::after(0.0),
///     Transform::from_translation(place),
/// ));
/// ```
///
/// It bursts in the frame after the one it died in, where it then is. So a row of
/// barrels goes up one frame after the other, not all in one: each blast's hits are
/// taken at the end of its frame, and the deaths they cause are answered in the next.
///
/// The blast attacks for its own [`owner`](Blast::owner) if it has one, otherwise for
/// the entity itself: it hurts every side, the one that killed it too. It is applied
/// once: its `every`, `life` and `despawn` are not looked at.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct BlastOnDeath {
    /// The blast, as it would be on an entity at this one's place.
    pub blast: Blast,
    /// Its middle, from the entity's place, in the entity's own space.
    pub offset: Vec3,
}

impl BlastOnDeath {
    /// Bursts with `blast` when it dies.
    pub const fn new(blast: Blast) -> BlastOnDeath {
        BlastOnDeath {
            blast,
            offset: Vec3::ZERO,
        }
    }

    /// The same, with the blast's middle moved from the entity's place.
    pub const fn with_offset(mut self, offset: Vec3) -> BlastOnDeath {
        self.offset = offset;
        self
    }
}

/// Adds [`blast_on_death`]. (And makes the blast's three messages known: the engine
/// does that itself only for an entity with a `Blast` or a `BlastOnHit`.)
pub struct BlastOnDeathPlugin;

impl Plugin for BlastOnDeathPlugin {
    fn build(&self, app: &mut App) {
        crate::expect_hits(app);
        crate::order(app);
        let world = app.world_mut();
        let mut deferred = DeferredWorld::from(&mut *world);
        bevy_ps2::register_message::<BlastHit>(&mut deferred);
        bevy_ps2::register_message::<Blasted>(&mut deferred);
        world.flush();
        // Before the push of a hit: something beside a barrel is pushed in the frame
        // the barrel goes up.
        app.add_message::<Died>().add_systems(
            PostUpdate,
            blast_on_death
                .in_set(RuleSet::React)
                .before(crate::knock::knock_on_hit),
        );
    }
}

/// The rule: each death of something with a [`BlastOnDeath`] sets its blast off where
/// it stands. The hits are [`HitLanded`](bevy_ps2::HitLanded)s like any other, taken into
/// [`Health`](crate::Health) at the end of this frame.
pub fn blast_on_death(
    mut deaths: MessageReader<Died>,
    on_deaths: Query<(&BlastOnDeath, &GlobalTransform, Option<&InLevel>)>,
    mut blasts: Blasts,
) {
    for died in deaths.read() {
        if let Ok((on_death, at, level)) = on_deaths.get(died.entity) {
            let centre = at.transform_point(on_death.offset);
            blasts.set_off(&on_death.blast, centre, died.entity, level);
        }
    }
}

/// `BlastOnDeath = 2.5` in Blender: the property's number is the radius in metres;
/// beside it the engine's properties of a blast (`BlastDamage`, `BlastKind`,
/// `BlastKnock`, `BlastInner`, `BlastEdge`, `BlastFalloff`, `BlastMask`,
/// `BlastWalls`), read by [`Blast::from_properties`].
impl FromProperty for BlastOnDeath {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        Some(BlastOnDeath::new(Blast::from_properties(
            value.number()?,
            all,
        )))
    }
}

/// Registers the property with the game and describes it for the tools: call it from
/// `main` beside the plugin if levels set it.
pub fn properties(app: &mut App) {
    app.property::<BlastOnDeath>("BlastOnDeath").describe(
        Field::number("BlastOnDeath", 2.5)
            .range(0.0, 1000.0)
            .unit(Unit::Metres)
            .group("Rules")
            .on("an object with Health")
            .about("It bursts when it dies, hurting everything in reach by its distance: how far the blast reaches."),
    );
}

// (That a row of these goes up a frame apart, and that the one that died is not hurt
// by its own blast, is checked where there are colliders and a level: `examples/blast`
// and `examples/thicket`.)
#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use bevy_ps2::{Damage, Falloff, HitFilter};

    #[test]
    fn blender_properties_make_a_blast_for_a_death() {
        let number = |name: &str, value: f32| (String::from(name), Value::Number(value));
        let all = Properties(alloc::vec![
            number("BlastDamage", 30.0),
            number("BlastKind", 1.0),
            number("BlastKnock", 6.0),
            number("BlastInner", 1.0),
            number("BlastEdge", 0.2),
            (
                String::from("BlastFalloff"),
                Value::Text(String::from("Smooth"))
            ),
            number("BlastMask", 6.0),
            number("BlastWalls", 1.0),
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
        // Alone: one of damage, in a straight line, through walls.
        assert_eq!(
            BlastOnDeath::from_property(&radius, &Properties::default()),
            Some(BlastOnDeath::new(Blast::new(4.0, Damage::new(1.0))))
        );
        let word = Value::Text(String::from("big"));
        assert!(BlastOnDeath::from_property(&word, &all).is_none());
        assert_eq!(
            BlastOnDeath::new(wanted).with_offset(Vec3::Y).offset,
            Vec3::Y
        );
    }
}
