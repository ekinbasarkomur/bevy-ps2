//! Teams: things of the same side do not hit each other.
//!
//! Not the engine: a rule from the example library `rules`. Depend on the crate or
//! copy this file into your game.
//!
//! The engine has no sides. It has one generic question it asks before a hit is made,
//! [`HitGate`]: a number on the attacker, a number on the target, and a function of
//! the game's that says whether the hit is sent. A team is the smallest use of it: the
//! number is the team, and the function is "they differ". Because the engine asks
//! before the hit exists, a friend is not hit *at all*: no message is sent, a
//! projectile flies on through its own side without using up a pierce, and a swing
//! has not counted the friend.
//!
//! There is no plugin and no system: a [`Team`] puts the gate beside itself.
use bevy_app::App;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_ps2::{Field, FromProperty, HitGate, Properties, PropertyApp, Value};

/// Which side something is on, a number the game chooses. An attacker and a target
/// with the same team do not hit each other. Something without a team can hit and be
/// hit by anything its layers allow.
///
/// It is looked for on the attacker (a hitbox's or projectile's `owner`, or the entity
/// itself when it has none) and on the target (after
/// [`Hurtbox`](bevy_ps2::Hurtbox)): put it on the character, not on its blade.
///
/// ```ignore
/// commands.entity(player).insert(Team(1));
/// commands.entity(friend).insert(Team(1));
/// commands.entity(enemy).insert(Team(2));
/// ```
///
/// Inserting it (again, with another number: changing sides) puts the matching
/// [`HitGate`] on the entity; removing it takes the gate away.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[component(on_insert = put_gate, on_remove = take_gate)]
pub struct Team(pub u8);

/// What a [`Team`]'s [`HitGate`] asks: a hit is sent when the two teams differ.
pub fn other_team(attacker: u32, target: u32) -> bool {
    attacker != target
}

fn put_gate(mut world: DeferredWorld, context: HookContext) {
    let Some(&Team(team)) = world.get::<Team>(context.entity) else {
        return;
    };
    world.commands().entity(context.entity).insert(HitGate {
        key: team as u32,
        sends: other_team,
    });
}

fn take_gate(mut world: DeferredWorld, context: HookContext) {
    world
        .commands()
        .entity(context.entity)
        .try_remove::<HitGate>();
}

/// `app.property::<Team>("Team")`: the property's number is the team (0 to 255).
impl FromProperty for Team {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        let team = value.number()?;
        (0.0..=255.0).contains(&team).then_some(Team(team as u8))
    }
}

/// Registers the Blender property of this rule and describes it for the tools: `Team`.
pub fn properties(app: &mut App) {
    app.property::<Team>("Team").describe(
        Field::whole("Team", 0)
            .range(0.0, 255.0)
            .group("Rules")
            .on("an attacker or a target")
            .about("The same team does not hit itself."),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn a_team_puts_its_gate_beside_itself_and_takes_it_away() {
        let mut world = World::new();
        let (red, blue) = (world.spawn(Team(1)).id(), world.spawn(Team(2)).id());
        world.flush();
        let gate = |world: &World, entity| world.get::<HitGate>(entity).copied();
        let (ours, theirs) = (gate(&world, red).unwrap(), gate(&world, blue).unwrap());
        assert_eq!((ours.key, theirs.key), (1, 2));
        // Asked as the engine asks: the attacker's function with the two keys.
        assert!((ours.sends)(ours.key, theirs.key));
        assert!(!(ours.sends)(ours.key, ours.key));
        // Changing sides changes the gate; leaving the team removes it.
        world.entity_mut(blue).insert(Team(1));
        world.flush();
        assert_eq!(gate(&world, blue).unwrap().key, 1);
        world.entity_mut(blue).remove::<Team>();
        world.flush();
        assert!(gate(&world, blue).is_none());
    }

    #[test]
    fn a_blender_property_makes_a_team() {
        let none = Properties::default();
        assert_eq!(
            Team::from_property(&Value::Number(2.0), &none),
            Some(Team(2))
        );
        assert!(Team::from_property(&Value::Number(300.0), &none).is_none());
        let text = Value::Text(String::from("red"));
        assert!(Team::from_property(&text, &none).is_none());
    }
}
