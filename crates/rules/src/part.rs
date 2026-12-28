//! A part that hurts more or less: a head with twice the damage, a shell with a
//! quarter, a shield with none.
//!
//! Not the engine: a rule from the example library `rules`. Depend on the crate or
//! copy this file into your game.
//!
//! The engine knows which collider was met and whose part it is
//! ([`Hurtbox`](bevy_ps2::Hurtbox): geometry). How much a hit on that part is worth is
//! a rule: [`HurtScale`] on the collider's entity, and [`scale_parts`], which rewrites
//! each [`HitLanded`] of the frame where it lies, before anything takes its amount
//! ([`RuleSet::Parts`]).
use crate::RuleSet;
use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_ps2::{Field, FromProperty, HitLanded, Properties, PropertyApp, Value};

/// On an entity with a [`Collider`](bevy_ps2::Collider): the amount of every hit that
/// meets this collider is multiplied by the number. Usually beside a
/// [`Hurtbox`](bevy_ps2::Hurtbox), on a part of something larger; it works on a whole
/// target too.
///
/// ```ignore
/// commands.spawn((
///     Hurtbox::of(enemy),
///     HurtScale(2.0),
///     Collider::sphere(0.2).with_layers(ENEMY, 0),
///     ChildOf(head),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct HurtScale(pub f32);

/// Adds [`scale_parts`] in [`RuleSet::Parts`].
pub struct HurtScalePlugin;

impl Plugin for HurtScalePlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::expect_hits(app);
        crate::order(app);
        app.add_systems(PostUpdate, scale_parts.in_set(RuleSet::Parts));
    }
}

/// Multiplies the amount of each hit of the frame by the [`HurtScale`] of the collider
/// it met. The message itself is changed, so whatever reads it afterwards
/// ([`Health`](crate::Health), a reaction, the game) sees the amount after the scale.
pub fn scale_parts(mut hits: MessageMutator<HitLanded>, scales: Query<&HurtScale>) {
    for hit in hits.read() {
        if let Ok(scale) = scales.get(hit.collider) {
            hit.damage.amount *= scale.0;
        }
    }
}

/// `app.property::<HurtScale>("HurtScale")`: the property's number is what the damage
/// of a hit on the object's collider is multiplied by.
impl FromProperty for HurtScale {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(HurtScale(value.number()?))
    }
}

/// Registers the Blender property of this rule and describes it for the tools:
/// `HurtScale`.
pub fn properties(app: &mut App) {
    app.property::<HurtScale>("HurtScale").describe(
        Field::number("HurtScale", 1.0)
            .range(0.0, 100.0)
            .group("Rules")
            .on("an object with a collider")
            .about("What the damage of a hit on this part is multiplied by."),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{app, frame, hit, keep, send, sent};
    use crate::{Health, HealthPlugin, Hurt};
    use alloc::vec::Vec;
    use bevy_ps2::{Damage, Hurtbox};

    #[test]
    fn a_hit_on_a_part_is_scaled_before_health_takes_it() {
        let mut app = app();
        // The health first: the order is by set, not by which plugin came first.
        app.add_plugins((HealthPlugin, HurtScalePlugin));
        keep::<Hurt>(&mut app);
        keep::<HitLanded>(&mut app);
        let body = app.world_mut().spawn(Health::new(100.0)).id();
        let head = app
            .world_mut()
            .spawn((Hurtbox::of(body), HurtScale(2.0)))
            .id();
        let shield = app
            .world_mut()
            .spawn((Hurtbox::of(body), HurtScale(0.0)))
            .id();
        for collider in [body, head, shield] {
            send(
                &mut app,
                hit(body, collider, Damage::new(10.0).with_knock(3.0)),
            );
        }
        frame(&mut app, 0.02);
        assert_eq!(app.world().get::<Health>(body).unwrap().now, 70.0);
        let amounts: Vec<_> = sent::<Hurt>(&app)
            .iter()
            .map(|hurt| hurt.damage.amount)
            .collect();
        assert_eq!(amounts, [10.0, 20.0, 0.0]);
        // The message itself says what was taken; the push is left as it was.
        let landed = sent::<HitLanded>(&app);
        assert_eq!(landed[1].damage, Damage::new(20.0).with_knock(3.0));
        // The next frame scales nothing a second time.
        frame(&mut app, 0.02);
        assert_eq!(app.world().get::<Health>(body).unwrap().now, 70.0);
    }

    #[test]
    fn a_blender_property_makes_the_scale() {
        let none = Properties::default();
        assert_eq!(
            HurtScale::from_property(&Value::Number(2.0), &none),
            Some(HurtScale(2.0))
        );
        let text = Value::Text(alloc::string::String::from("lots"));
        assert!(HurtScale::from_property(&text, &none).is_none());
    }
}
