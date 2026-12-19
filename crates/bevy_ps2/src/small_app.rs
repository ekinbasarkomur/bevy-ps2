//! `small_app`: Bevy's `App` without its list of reflected types.

use bevy_app::App;

/// A Bevy `App` that is 400 KB less of program than `App::new()`: use it in its place
/// when a game comes near the console's 4 MiB for a program.
///
/// ```ignore
/// bevy_ps2::small_app().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
/// ```
///
/// `App::new()` begins with Bevy's list of types that can be looked into at run time
/// (reflection), and puts every number type and `String` on it with what reads, writes
/// and compares each: code that neither Bevy's `no_std` crates nor this plugin ever
/// call, but which is in the program once the list is made. Here the list begins empty.
/// Everything else is as `App::new()` makes it: the same schedules, the same messages.
/// `App::register_type` still works, and puts on the list what the type it is given
/// needs; only a game that looks up `f32` or `String` in the list without registering
/// anything would miss them.
///
/// Reflection is part of the program only with this crate's `reflect` feature (off by
/// default). Without it, `App::new()` makes no list at all and is already this small, and
/// `small_app()` is the same as `App::new()`.
pub fn small_app() -> App {
    #[cfg(feature = "reflect")]
    {
        use bevy_app::Last;
        use bevy_ecs::schedule::ScheduleLabel;
        // What `App::default` does, in its order, but for the list's contents. (To be
        // looked at again with every new version of Bevy; a test compares the two.)
        let mut app = App::empty();
        app.main_mut().update_schedule = Some(bevy_app::Main.intern());
        app.insert_resource(bevy_ecs::reflect::AppTypeRegistry(
            bevy_reflect::TypeRegistryArc {
                internal: bevy_platform::sync::Arc::new(bevy_platform::sync::RwLock::new(
                    bevy_reflect::TypeRegistry::empty(),
                )),
            },
        ));
        app.add_plugins(bevy_app::MainSchedulePlugin);
        app.add_systems(Last, bevy_ecs::system::despawn_unused_registered_systems);
        app.add_message::<bevy_app::AppExit>();
        app
    }
    #[cfg(not(feature = "reflect"))]
    App::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec::Vec;

    /// The names of the schedules and resources of an app, in order.
    fn made_of(app: &App) -> (Vec<String>, Vec<String>) {
        let world = app.world();
        let mut schedules: Vec<String> = world
            .resource::<bevy_ecs::schedule::Schedules>()
            .iter()
            .map(|(label, _)| alloc::format!("{label:?}"))
            .collect();
        schedules.sort();
        let mut resources: Vec<String> = world
            .components()
            .iter_registered()
            .filter(|(id, _)| world.contains_resource_by_id(*id))
            .map(|(_, info)| alloc::format!("{}", info.name()))
            .collect();
        resources.sort();
        (schedules, resources)
    }

    #[cfg(feature = "reflect")]
    #[test]
    fn a_small_app_is_bevys_app_without_the_reflected_types() {
        let (bevys, small) = (App::new(), small_app());
        assert_eq!(made_of(&bevys), made_of(&small));
        let listed = |app: &App| {
            let registry = app.world().resource::<bevy_ecs::reflect::AppTypeRegistry>();
            registry.read().iter().count()
        };
        assert!(listed(&bevys) > 0);
        assert_eq!(listed(&small), 0);
        // What is registered brings what it is made of.
        let mut small = small;
        small.register_type::<bevy_math::Vec2>();
        assert!(listed(&small) >= 2);
    }

    #[cfg(not(feature = "reflect"))]
    #[test]
    fn without_reflection_a_small_app_is_bevys_app() {
        let (bevys, small) = (App::new(), small_app());
        assert_eq!(made_of(&bevys), made_of(&small));
        // Neither has a list of reflected types, nor anything else with "TypeRegistry" in
        // its name: reflection is not in the build.
        let (_, resources) = made_of(&small);
        assert!(!resources.is_empty());
        assert!(!resources.iter().any(|name| name.contains("TypeRegistry")));
    }
}
