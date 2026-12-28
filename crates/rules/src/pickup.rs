//! A pick-up that gives health to who walks into it.
//!
//! Not the engine: a rule from the example library `rules`. Depend on the crate or
//! copy this file into your game. The engine says which colliders overlap
//! ([`Overlaps`]); that an overlap with a dewdrop heals is a rule, written here in one
//! short system. A pick-up for anything else (a key, ammunition, a coin) is the same
//! system with another component and another line in the middle.
use crate::{Health, RuleSet};
use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_ps2::{Field, FromProperty, Overlaps, Properties, PropertyApp, Value};

/// On an entity with a trigger [`Collider`](bevy_ps2::Collider): the first thing with
/// a [`Health`] that touches it while hurt (alive, and not whole) is given `amount`,
/// and the pick-up is despawned. Something whole walks through and leaves it there.
///
/// The collider's layers say who can take it: give it a mask that sees only the
/// player, and an enemy walks through.
///
/// ```ignore
/// commands.spawn((
///     HealOnTouch::new(2.0),
///     Collider::sphere(0.4).as_trigger().with_layers(PICKUP, PLAYER),
///     Transform::from_xyz(2.0, 0.3, -1.0),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct HealOnTouch {
    /// The health it gives.
    pub amount: f32,
    /// Whether it stays after it has been taken (a spring, not a potion).
    pub stays: bool,
    /// How many times it has been taken.
    pub taken: u32,
}

impl HealOnTouch {
    /// Gives `amount` once, then is gone.
    pub const fn new(amount: f32) -> HealOnTouch {
        HealOnTouch {
            amount,
            stays: false,
            taken: 0,
        }
    }

    /// The same, staying where it is: it heals each time something hurt touches it.
    pub const fn staying(mut self) -> HealOnTouch {
        self.stays = true;
        self
    }
}

/// Adds [`heal_on_touch`] in [`RuleSet::Touch`].
pub struct HealOnTouchPlugin;

impl Plugin for HealOnTouchPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::order(app);
        app.add_systems(PostUpdate, heal_on_touch.in_set(RuleSet::Touch));
    }
}

/// Gives each pick-up to the first hurt thing that touches it this frame.
pub fn heal_on_touch(
    overlaps: Res<Overlaps>,
    mut pickups: Query<(Entity, &mut HealOnTouch)>,
    mut healths: Query<&mut Health>,
    mut commands: Commands,
) {
    for (entity, mut pickup) in &mut pickups {
        for other in overlaps.touching(entity) {
            let Ok(mut health) = healths.get_mut(other) else {
                continue;
            };
            if health.is_dead() || health.now >= health.max {
                continue;
            }
            health.heal(pickup.amount);
            pickup.taken += 1;
            if !pickup.stays {
                commands.entity(entity).try_despawn();
                break;
            }
        }
    }
}

/// `app.property::<HealOnTouch>("HealOnTouch")`: the property's number is the health
/// it gives. The object needs a trigger collider.
impl FromProperty for HealOnTouch {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(HealOnTouch::new(value.number()?))
    }
}

/// Registers the Blender property of this rule and describes it for the tools:
/// `HealOnTouch`.
pub fn properties(app: &mut App) {
    app.property::<HealOnTouch>("HealOnTouch").describe(
        Field::number("HealOnTouch", 1.0)
            .range(0.0, 1.0e6)
            .group("Rules")
            .on("an object with a trigger collider")
            .about("Gives that much health to the first hurt thing that touches it, and is gone."),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blender_property_makes_a_pick_up() {
        let none = Properties::default();
        assert_eq!(
            HealOnTouch::from_property(&Value::Number(2.0), &none),
            Some(HealOnTouch::new(2.0))
        );
        let text = Value::Text(alloc::string::String::from("lots"));
        assert!(HealOnTouch::from_property(&text, &none).is_none());
    }
}
