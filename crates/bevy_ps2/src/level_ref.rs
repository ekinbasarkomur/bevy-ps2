//! Which level an entity is in, for the jobs that need a level's [`Collision`]: the ones
//! that move characters ([`MoveIntent`](crate::MoveIntent)) and whatever else comes to
//! ask the same question.
//!
//! A game with one level says nothing: [`collision_for`] finds it. A game with several
//! levels loaded at once puts a [`WalkOn`] on each entity that walks.
//!
//! Here too is [`register_message`], with which a component's hook makes a message
//! known the first time the component is used, so that a game without the component
//! has no code for the message.
//!
//! Every function here is `#[inline]`, as in `hits.rs` and for the same reason: the
//! code is then compiled only into a game that uses it.
use crate::levels::Levels;
use crate::scene::{Collision, SceneId, Scenes};
use bevy_ecs::message::{Message, MessageRegistry, Messages};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;

/// The level an entity walks on: the scene whose [`Collision`] the engine's jobs use
/// for it. Only needed when more than one level with collision is loaded and the
/// entity is not in the one that [`Levels`] has in play; see [`collision_for`].
///
/// ```ignore
/// // Two arenas loaded at once: say which one each fighter is in.
/// commands.spawn((MoveIntent::default(), WalkOn(arena_two), Transform::from_xyz(40.0, 0.0, 0.0)));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalkOn(pub SceneId);

/// The collision an entity's jobs use, by these rules, the first that gives one:
///
/// 1. the level its [`WalkOn`] names (and nothing, if that level has been unloaded);
/// 2. the level in play, when the game switches levels with [`Levels`];
/// 3. the one loaded scene that has collision (a level loaded with
///    [`Scenes::load_level`], or made in code and handed over with
///    [`Scenes::add_collision`]).
///
/// `None` when there is no collision at all, and when several scenes have some and
/// neither of the first two rules says which: put a [`WalkOn`] on the entity then.
///
/// ```ignore
/// // In a job or an exclusive system of your own:
/// let walk_on = world.get::<WalkOn>(entity);
/// if let Some(collision) = collision_for(world, walk_on) {
///     let floor = collision.ground(feet, 0.3);
/// }
/// ```
#[inline]
pub fn collision_for<'w>(world: &'w World, walk_on: Option<&WalkOn>) -> Option<&'w Collision> {
    let scenes = world.get_resource::<Scenes>()?;
    if let Some(&WalkOn(level)) = walk_on {
        return scenes.collision(level);
    }
    let in_play = world
        .get_resource::<Levels>()
        .and_then(Levels::scene)
        .and_then(|level| scenes.collision(level));
    in_play.or_else(|| scenes.only_collision())
}

/// For a component's `on_add` hook: makes the message `M` known to the world, unless it
/// is. From then on it can be written and read like one added with
/// `app.add_message::<M>()`, and is cleared the same way.
///
/// It takes effect when the commands that added the component are carried out. A
/// system with a `MessageReader<M>` that may run before the first such component
/// exists needs `app.add_message::<M>()` in the game as well: without the message's
/// storage Bevy refuses to run the system. (Both together are fine.)
#[inline]
pub fn register_message<M: Message>(world: &mut DeferredWorld) {
    if world.get_resource::<Messages<M>>().is_some() {
        return;
    }
    world.commands().queue(known::<M>);
}

/// (Not `#[inline]`: a message two components share would be made known by two copies.)
#[inline(never)]
fn known<M: Message>(world: &mut World) {
    if !world.contains_resource::<Messages<M>>() {
        MessageRegistry::register_message::<M>(world);
    }
}

/// `app.property_in_scene::<WalkOn>("WalkOn")`: the object walks on, and looks through,
/// the level it is placed in, whatever level is in play. Off (0) gives none.
impl crate::FromScene for WalkOn {
    fn from_scene(
        value: &crate::Value,
        _: &crate::Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if value.is_on() {
            entity.insert(WalkOn(scene.id()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use bevy_math::Vec3;

    fn floor(height: f32) -> Collision {
        let (a, b, c, d) = (
            Vec3::new(-5.0, height, -5.0),
            Vec3::new(-5.0, height, 5.0),
            Vec3::new(5.0, height, 5.0),
            Vec3::new(5.0, height, -5.0),
        );
        Collision::from_triangles(vec![[a, b, c], [a, c, d]])
    }

    fn height(collision: Option<&Collision>) -> Option<f32> {
        collision?.ground(Vec3::new(0.0, 10.0, 0.0), 20.0)
    }

    #[test]
    fn one_level_is_found_and_two_need_naming() {
        let mut world = World::new();
        assert!(collision_for(&world, None).is_none());
        world.insert_resource(Scenes::default());
        world.insert_resource(Levels::default());
        assert!(collision_for(&world, None).is_none());
        let low = world.resource_mut::<Scenes>().add_collision(floor(0.0));
        assert_eq!(height(collision_for(&world, None)), Some(0.0));
        let high = world.resource_mut::<Scenes>().add_collision(floor(3.0));
        assert!(collision_for(&world, None).is_none());
        assert_eq!(height(collision_for(&world, Some(&WalkOn(low)))), Some(0.0));
        assert_eq!(
            height(collision_for(&world, Some(&WalkOn(high)))),
            Some(3.0)
        );
    }

    #[derive(Message)]
    struct Ping;

    #[derive(Component)]
    #[component(on_add = known)]
    struct Pinger;

    fn known(mut world: DeferredWorld, _: bevy_ecs::lifecycle::HookContext) {
        register_message::<Ping>(&mut world);
    }

    #[test]
    fn a_message_is_registered_by_the_first_component() {
        let mut world = World::new();
        assert!(world.write_message(Ping).is_none());
        world.spawn(Pinger);
        world.flush();
        assert!(world.write_message(Ping).is_some());
        world.spawn(Pinger);
        world.flush();
        assert_eq!(world.resource::<Messages<Ping>>().len(), 1);
    }

    #[test]
    fn walking_on_the_level_the_object_is_in() {
        use crate::properties::place_for_test;
        use crate::{Properties, Value};
        use alloc::string::String;
        let mut world = World::new();
        let (walker, other) = (world.spawn_empty().id(), world.spawn_empty().id());
        let set =
            |value: f32| Properties(alloc::vec![(String::from("WalkOn"), Value::Number(value))]);
        place_for_test::<WalkOn>(&mut world, walker, "WalkOn", &set(1.0), &[]);
        assert_eq!(
            world.get::<WalkOn>(walker).map(|on| on.0),
            Some(SceneId::for_test(7))
        );
        place_for_test::<WalkOn>(&mut world, other, "WalkOn", &set(0.0), &[]);
        assert!(world.get::<WalkOn>(other).is_none());
    }
}
