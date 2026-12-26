//! Custom properties from Blender become components of the game's choosing.
//!
//! A game says once, while it builds its `App`, which property becomes which
//! component, and from then on every object spawned from a scene with that property
//! gets the component:
//!
//! ```ignore
//! App::new()
//!     .add_plugins(Ps2Plugin)
//!     .property::<AimTarget>("AimTarget")      // an engine component
//!     .property::<Points>("Points")            // the game's own, with `FromProperty`
//!     .property_with("Team", |value, _| Some(Team(value.text()?.into())))
//! ```
//!
//! The component is made from the property's value ([`FromProperty`]), and may read the
//! object's other properties too. Then systems find what carries it with a query
//! (`Query<.., With<Points>>`): nothing passes lists of objects around, and what an
//! object does is set in Blender.
//!
//! The asset converter keeps every custom property of an object (a number, an on/off
//! switch as 1 or 0, or text) in the scene file whether the engine knows it or not, and
//! the loader puts them all in the entity's [`Properties`]. The rules here act whenever
//! a [`Properties`] is inserted, by the loader or by hand, through one observer that the
//! first call adds. A game that registers none has none of this code. The built-in
//! properties (`SpawnPoint`, `Rotate`, `PropSpawn`, `Trigger` and the rest, see
//! [`crate::scene`]) work as before, without registering.
use crate::scene::{Properties, Value};
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;

/// A component that can be made from a custom property: its value, and the object's
/// other properties beside it. `None` leaves the object without the component (a value
/// of the wrong kind, say).
///
/// ```ignore
/// #[derive(Component)]
/// struct Points(u32);
///
/// impl FromProperty for Points {
///     fn from_property(value: &Value, _: &Properties) -> Option<Self> {
///         Some(Points(value.number()? as u32))
///     }
/// }
/// ```
///
/// For a marker with nothing in it, `Some(Marker)` whatever the value.
pub trait FromProperty: Component + Sized {
    fn from_property(value: &Value, all: &Properties) -> Option<Self>;
}

/// What one rule does: makes the component from the value and puts it on the entity.
type Make = Box<dyn Fn(&Value, &Properties, &mut EntityCommands) + Send + Sync>;

/// The rules a game has registered: property names and what each becomes.
#[derive(Resource, Default)]
pub struct PropertyComponents {
    rules: Vec<(&'static str, Make)>,
}

impl PropertyComponents {
    /// How many rules there are.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Gives `entity` the components its properties call for.
    fn apply(&self, properties: &Properties, entity: &mut EntityCommands) {
        for (name, make) in &self.rules {
            if let Some(value) = properties.get(name) {
                make(value, properties, entity);
            }
        }
    }
}

/// Registering properties as components, on Bevy's `App`.
pub trait PropertyApp {
    /// Objects with the custom property `name` get a `T`, made by
    /// [`FromProperty::from_property`].
    fn property<T: FromProperty>(&mut self, name: &'static str) -> &mut Self;

    /// The same with a function of the game's instead of the trait (for a component of
    /// another crate, or two properties that make the same component differently).
    fn property_with<T: Component>(
        &mut self,
        name: &'static str,
        make: fn(&Value, &Properties) -> Option<T>,
    ) -> &mut Self;
}

impl PropertyApp for App {
    fn property<T: FromProperty>(&mut self, name: &'static str) -> &mut Self {
        self.property_with(name, T::from_property)
    }

    fn property_with<T: Component>(
        &mut self,
        name: &'static str,
        make: fn(&Value, &Properties) -> Option<T>,
    ) -> &mut Self {
        add_rule(self.world_mut(), name, make);
        self
    }
}

/// Adds a rule, and the observer the first time.
fn add_rule<T: Component>(
    world: &mut World,
    name: &'static str,
    make: fn(&Value, &Properties) -> Option<T>,
) {
    if !world.contains_resource::<PropertyComponents>() {
        world.insert_resource(PropertyComponents::default());
        world.add_observer(on_properties);
    }
    let rule: Make = Box::new(move |value, all, entity| {
        if let Some(component) = make(value, all) {
            entity.insert(component);
        }
    });
    world
        .resource_mut::<PropertyComponents>()
        .rules
        .push((name, rule));
}

/// Whenever an entity is given [`Properties`]: the components they call for.
fn on_properties(
    inserted: On<Insert<Properties>>,
    rules: Res<PropertyComponents>,
    properties: Query<&Properties>,
    mut commands: Commands,
) {
    let entity = inserted.entity;
    if let Ok(properties) = properties.get(entity) {
        rules.apply(properties, &mut commands.entity(entity));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[derive(Component, Debug, PartialEq)]
    struct Points(u32);

    impl FromProperty for Points {
        fn from_property(value: &Value, _: &Properties) -> Option<Self> {
            Some(Points(value.number()? as u32))
        }
    }

    #[derive(Component, Debug, PartialEq)]
    struct Team(String);

    #[derive(Component)]
    struct Glows;

    fn properties(list: &[(&str, Value)]) -> Properties {
        Properties(
            list.iter()
                .map(|(name, value)| (String::from(*name), value.clone()))
                .collect(),
        )
    }

    #[test]
    fn registered_properties_become_components() {
        let mut app = App::new();
        app.property::<Points>("Points")
            .property_with("Team", |value, _| Some(Team(String::from(value.text()?))))
            .property_with("Glows", |_, _| Some(Glows));
        assert_eq!(app.world().resource::<PropertyComponents>().len(), 3);
        let text = |text: &str| Value::Text(String::from(text));
        let world = app.world_mut();
        let both = world
            .spawn(properties(&[
                ("Points", Value::Number(50.0)),
                ("Team", text("red")),
                ("Other", Value::Number(1.0)),
            ]))
            .id();
        let marker = world
            .spawn(properties(&[("Glows", Value::Number(1.0))]))
            .id();
        // A value of the wrong kind makes nothing; an unknown property makes nothing.
        let wrong = world
            .spawn(properties(&[
                ("Points", text("many")),
                ("Team", Value::Number(2.0)),
            ]))
            .id();
        let none = world
            .spawn(properties(&[("Speed", Value::Number(3.0))]))
            .id();
        world.flush();
        assert_eq!(world.get::<Points>(both), Some(&Points(50)));
        assert_eq!(world.get::<Team>(both), Some(&Team(String::from("red"))));
        assert!(world.get::<Glows>(marker).is_some() && world.get::<Points>(marker).is_none());
        assert!(world.get::<Points>(wrong).is_none() && world.get::<Team>(wrong).is_none());
        assert!(world.get::<Points>(none).is_none() && world.get::<Glows>(none).is_none());
        // Properties inserted again (a respawn): the component follows the new value.
        world
            .entity_mut(both)
            .insert(properties(&[("Points", Value::Number(7.0))]));
        world.flush();
        assert_eq!(world.get::<Points>(both), Some(&Points(7)));
    }

    #[test]
    fn a_game_that_registers_nothing_has_no_rules() {
        let mut world = World::new();
        let entity = world
            .spawn(properties(&[("Points", Value::Number(1.0))]))
            .id();
        world.flush();
        assert!(world.get::<Points>(entity).is_none());
        assert!(!world.contains_resource::<PropertyComponents>());
    }
}
