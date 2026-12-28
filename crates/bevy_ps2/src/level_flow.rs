//! Level flow by components and messages: doors that lead to another level, entities
//! that are put on a spawn point when a level arrives, and what [`Levels`] is doing as a
//! phase and as messages, for a game's own state machine to follow.
//!
//! ```ignore
//! // A door: a trigger that leads to the level "Yard", to its spawn point "from hall".
//! commands.spawn((
//!     LevelExit::new("Yard", "from hall"),
//!     Collider::cuboid(Vec3::new(1.0, 1.0, 0.3)).as_trigger(),
//!     Transform::from_xyz(0.0, 1.0, -6.0),
//! ));
//! // Who may use doors, and where it stands when the first level arrives.
//! commands.spawn((Player, Traveller, PlaceAtSpawn::new("start"),
//!                 Collider::sphere(0.4), Transform::IDENTITY));
//! levels.switch_to("Hall");
//!
//! // The game's own state follows the messages.
//! fn follow(mut loaded: MessageReader<LevelLoaded>, mut next: ResMut<NextState<Game>>) {
//!     if loaded.read().last().is_some() {
//!         next.set(Game::Playing);
//!     }
//! }
//! ```
//!
//! What happens when a [`Traveller`] walks into a [`LevelExit`]:
//!
//! 1. [`LevelExitTaken`] is sent and the phase is [`LevelPhase::FadingOut`]. With a
//!    [`LevelFade`] resource (and `UiPlugin`'s [`Fade`]) the screen is covered first.
//! 2. [`Levels::switch_to`] is called for the exit's level and the traveller gets a
//!    [`PlaceAtSpawn`] with the exit's spawn point: [`LevelPhase::Loading`].
//!    [`LevelUnloaded`] is sent for the level that went.
//! 3. The level arrives: [`LevelLoaded`] is sent, every entity with a [`PlaceAtSpawn`]
//!    is put on its spawn point, the screen clears: [`LevelPhase::FadingIn`].
//! 4. [`LevelPhase::Idle`] again. Only now does an exit take a traveller again.
//!
//! Every change of phase is also a [`LevelPhaseChanged`] message. A switch the game asks
//! for itself with [`Levels::switch_to`] goes through the same phases from `Loading` on.
//!
//! All of it is one job, on the plugin's list from the first [`LevelExit`] or
//! [`PlaceAtSpawn`] of a game, or from [`LevelFlowPlugin`] (see [`crate::jobs`]). It runs
//! before the game's `Update`, right after [`Levels`]' own job, so a level is placed the
//! frame it arrives and a system in `Update` reads a message the same frame;
//! the job itself does nothing but compare two numbers while no level is on its way.
//! A game that names none of these types has none of this code (every function here is
//! `#[inline]`, so that it is compiled only into a game that uses it: without that the
//! module's mere presence made `quads` 10 KB and `rally` 17 KB larger on the web; see
//! `hits.rs`). Nothing is allocated
//! per frame: the level names in the messages are copied when a level comes or goes.
//!
//! The engine does not depend on `bevy_state`. A game maps [`LevelPhase`] or the
//! messages to its own `States`; `docs/levels.md` and `examples/doors` show how.
use crate::collide::OverlapStarted;
use crate::jobs;
use crate::levels::Levels;
use crate::scene::{Properties, SceneId, Scenes};
use crate::ui::Fade;
use alloc::string::String;
use bevy_app::{App, Plugin};
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::message::{MessageRegistry, Messages};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::Rgb as Color;

/// What the level flow is doing. A resource, there from the first [`LevelExit`] or
/// [`PlaceAtSpawn`], or from [`LevelFlowPlugin`]; read it, do not write it.
///
/// ```ignore
/// fn walk(phase: Res<LevelPhase>) {
///     if *phase != LevelPhase::Idle {
///         return;     // a level is on its way: nobody moves
///     }
/// }
/// ```
///
/// The phases always come in this order, and each lasts one frame at least:
/// `Idle` → `FadingOut` → `Loading` → `FadingIn` → `Idle`. A switch that begins with
/// [`Levels::switch_to`] and not with a [`LevelExit`] has no `FadingOut`.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum LevelPhase {
    /// A level is in play (or none was asked for), and exits are open.
    #[default]
    Idle,
    /// A traveller has taken an exit; the screen is being covered ([`LevelFade`]).
    FadingOut,
    /// The level in play has gone and the next one is coming in ([`Levels::progress`]).
    Loading,
    /// The new level is in and everything is on its spawn point; the screen clears.
    FadingIn,
}

/// [`LevelPhase`] has changed. The way for a game's own `States` to follow it.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelPhaseChanged {
    pub from: LevelPhase,
    pub to: LevelPhase,
}

/// A level has arrived: it is loaded and spawned, and every entity with a
/// [`PlaceAtSpawn`] is on its spawn point.
///
/// Unlike other messages, which Bevy drops after two frames, this one **stays until
/// its level goes**: every reader gets it once, whenever it first runs while the level
/// is in play. So a system that only runs in the game's "playing" state, which begins
/// a few frames after the level arrived, still reads it:
///
/// ```ignore
/// app.add_systems(Update, greet.run_if(in_state(Game::Playing)));
///
/// fn greet(mut loaded: MessageReader<LevelLoaded>) {
///     for level in loaded.read() {
///         // once for each level, in the first frame of play in it
///     }
/// }
/// ```
///
/// A reader that runs every frame gets it in the frame the level arrives, as before.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct LevelLoaded {
    /// The level's name, as it was given to [`Levels::switch_to`].
    pub level: String,
    /// Its scene, for [`Scenes::collision`], [`Scenes::markers`] and the like.
    pub scene: SceneId,
    /// Its root entity ([`Levels::root`]).
    pub root: Entity,
}

/// The level that was in play has gone: its entities are despawned and what was loaded
/// for it is unloaded.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct LevelUnloaded {
    pub level: String,
}

/// A [`Traveller`] has walked into a [`LevelExit`], and the switch has begun. Sent once
/// for each use of an exit. (The exit's entity goes with its level a few frames later.)
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LevelExitTaken {
    pub exit: Entity,
    pub traveller: Entity,
}

/// A way out of the level: when a [`Traveller`]'s collider begins to overlap this
/// entity's, the game switches to the level `to`, and the traveller is put on its spawn
/// point `at`.
///
/// The entity needs a [`Collider`](crate::Collider) (a trigger, mostly), and so does the
/// traveller; their layers and masks must make them a pair. In Blender: an object with
/// the custom properties `Trigger`, `LevelExit` = the level's name and `SpawnAt` = the
/// spawn point's name; see [`LevelExit::from_properties`].
///
/// Exits are open only in [`LevelPhase::Idle`]. A traveller put down inside an exit
/// does not take it: it has to leave and come in again.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[component(on_add = enlist)]
pub struct LevelExit {
    /// The level to switch to: the name [`Levels::switch_to`] takes.
    pub to: String,
    /// The spawn point of that level where the traveller is put: a name as
    /// [`Scenes::spawn_point`] knows it. Empty: the level's first spawn point.
    pub at: String,
}

impl LevelExit {
    /// An exit to the spawn point `at` of the level `to`.
    #[inline]
    pub fn new(to: &str, at: &str) -> LevelExit {
        LevelExit {
            to: String::from(to),
            at: String::from(at),
        }
    }

    /// The exit that an object's custom properties ask for: `LevelExit` (text, the
    /// level's name) and `SpawnAt` (text, the spawn point's name; without it, the
    /// level's first spawn point). `None` for an object without a `LevelExit` text.
    ///
    /// ```ignore
    /// fn doors(new: Query<(Entity, &Properties), Added<Properties>>, mut commands: Commands) {
    ///     for (entity, properties) in &new {
    ///         if let Some(exit) = LevelExit::from_properties(properties) {
    ///             commands.entity(entity).insert(exit);
    ///         }
    ///     }
    /// }
    /// ```
    #[inline]
    pub fn from_properties(properties: &Properties) -> Option<LevelExit> {
        let to = properties.text("LevelExit")?;
        Some(LevelExit::new(to, properties.text("SpawnAt").unwrap_or("")))
    }
}

/// `app.property::<LevelExit>("LevelExit")` makes every object with the property a door:
/// its text is the level, and a `SpawnAt` property beside it the spawn point.
impl crate::FromProperty for LevelExit {
    #[inline]
    fn from_property(_: &crate::Value, all: &Properties) -> Option<Self> {
        LevelExit::from_properties(all)
    }
}

/// On an entity that may use a [`LevelExit`]: the player, mostly. Anything else that
/// overlaps an exit is ignored. The entity needs a [`Collider`](crate::Collider), and
/// should not be part of a level (it would go with it): spawn it before the first
/// switch, as a game does with what stays.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Traveller;

/// Puts the entity on a spawn point of the level in play: its `Transform` gets the
/// spawn point's place and turn (its own scale stays). Done once, before the game's
/// next `Update`: at once if a level is in play, otherwise when the next one arrives. Then
/// this component is removed.
///
/// ```ignore
/// commands.entity(player).insert(PlaceAtSpawn::new("checkpoint 2"));
/// ```
///
/// The name is the one [`Scenes::spawn_point`] knows (the `SpawnPoint` property's text,
/// or the object's name); an empty name is the level's first spawn point. If the level
/// has no such spawn point the entity stays where it is, and a line says so.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[component(on_add = enlist)]
pub struct PlaceAtSpawn(pub String);

impl PlaceAtSpawn {
    /// To the spawn point called `name`.
    #[inline]
    pub fn new(name: &str) -> PlaceAtSpawn {
        PlaceAtSpawn(String::from(name))
    }

    /// To the level's first spawn point, whatever its name.
    #[inline]
    pub fn first() -> PlaceAtSpawn {
        PlaceAtSpawn(String::new())
    }
}

/// With this resource, taking a [`LevelExit`] covers the screen with [`Fade`] before the
/// level goes and clears it once the next one is in. Needs `UiPlugin` (the fade is
/// its); without this resource, or without the plugin, the level changes at once.
///
/// ```ignore
/// app.insert_resource(LevelFade { color: Color(0, 0, 0), seconds: 0.3 });
/// ```
///
/// The fade's sprite is in front of everything below [`Fade::Z`]: a loading screen that
/// should be seen meanwhile needs a higher `translation.z`.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct LevelFade {
    /// What the screen fades to.
    pub color: Color,
    /// How long each way; 0 or less: no fade.
    pub seconds: f32,
}

impl Default for LevelFade {
    /// To black, a quarter of a second each way.
    #[inline]
    fn default() -> LevelFade {
        LevelFade {
            color: Color(0, 0, 0),
            seconds: 0.25,
        }
    }
}

/// For a game whose systems read the level flow's messages or [`LevelPhase`] before (or
/// without) any [`LevelExit`] or [`PlaceAtSpawn`]: registers the four messages and
/// inserts [`LevelPhase`] when the app is built, and starts the job. Add it after
/// `Ps2Plugin`.
///
/// ```ignore
/// App::new().add_plugins((Ps2Plugin, LevelFlowPlugin))
/// ```
///
/// Without it the first [`LevelExit`] or [`PlaceAtSpawn`] does the same, as it is
/// added; a system that asks for `MessageReader<LevelLoaded>` before that fails Bevy's
/// check of its parameters.
pub struct LevelFlowPlugin;

impl Plugin for LevelFlowPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        let world = app.world_mut();
        install(world);
        jobs::enlist_early_last::<LevelPhase>(&mut DeferredWorld::from(&mut *world), job);
        world.flush();
    }
}

/// The messages and the phase, unless they are there.
#[inline]
fn install(world: &mut World) {
    #[inline]
    fn message<M: Message>(world: &mut World) {
        if !world.contains_resource::<Messages<M>>() {
            MessageRegistry::register_message::<M>(world);
        }
    }
    if world.contains_resource::<LevelPhase>() {
        return;
    }
    message::<LevelPhaseChanged>(world);
    message::<LevelUnloaded>(world);
    message::<LevelExitTaken>(world);
    // `LevelLoaded` is not on Bevy's list of messages to drop after two frames (and is
    // taken off it, if the game put it there with `add_message`): the job drops it
    // when its level goes.
    MessageRegistry::deregister_messages::<LevelLoaded>(world);
    world.insert_resource(Messages::<LevelLoaded>::default());
    world.insert_resource(LevelPhase::default());
}

/// The first [`LevelExit`] or [`PlaceAtSpawn`] of a game puts the level flow's job on
/// the plugin's list and makes what it writes to.
#[inline]
fn enlist(mut world: DeferredWorld, _: HookContext) {
    if !world.contains_resource::<LevelPhase>() {
        world.commands().queue(install);
    }
    jobs::enlist_early_last::<LevelPhase>(&mut world, job);
}

/// An exit that has been taken, until the screen is covered.
struct Travel {
    to: String,
    at: String,
    traveller: Entity,
}

/// What the job keeps between frames.
#[derive(Default)]
struct Flow {
    /// False until the job has run once.
    begun: bool,
    /// [`Levels::switches`] when last looked at.
    switches: u32,
    /// The level whose arrival has been told, until its going is told.
    level: Option<String>,
    travel: Option<Travel>,
    /// The screen was covered for this switch, and is to be cleared after it.
    faded: bool,
}

type Writers<'w> = (
    MessageWriter<'w, LevelPhaseChanged>,
    // (The buffer itself and not a writer: the job also empties it.)
    ResMut<'w, Messages<LevelLoaded>>,
    MessageWriter<'w, LevelUnloaded>,
    MessageWriter<'w, LevelExitTaken>,
);

type Flowing<'w, 's> = (
    Commands<'w, 's>,
    ResMut<'w, Levels>,
    Res<'w, Scenes>,
    ResMut<'w, LevelPhase>,
    Option<ResMut<'w, Fade>>,
    Option<Res<'w, LevelFade>>,
    MessageReader<'w, 's, OverlapStarted>,
    Writers<'w>,
    Query<'w, 's, &'static LevelExit>,
    Query<'w, 's, (), With<Traveller>>,
    Query<'w, 's, (Entity, &'static PlaceAtSpawn, &'static mut Transform)>,
    Local<'s, Flow>,
);

#[inline]
fn job(world: &mut World, state: &mut jobs::State, _: Duration) {
    jobs::with::<Flowing>(world, state, run);
}

#[inline]
fn run(
    (
        mut commands,
        mut levels,
        scenes,
        mut phase,
        mut fade,
        settings,
        mut overlaps,
        (mut changed, mut loaded, mut unloaded, mut taken),
        exits,
        travellers,
        mut placed,
        mut flow,
    ): bevy_ecs::system::SystemParamItem<Flowing>,
) {
    let flow = &mut *flow;
    let mut set = |phase: &mut ResMut<LevelPhase>, to: LevelPhase| {
        changed.write(LevelPhaseChanged { from: **phase, to });
        **phase = to;
    };

    // What `Levels` has done since the last look: a level gone, a level come.
    if !core::mem::replace(&mut flow.begun, true) && !levels.just_loaded() {
        // The job began in the middle of a level: that one's arrival is old news.
        flow.switches = levels.switches();
        flow.level = levels.name().map(String::from);
    }
    let came = levels.switches() != flow.switches;
    if (came || levels.name().is_none())
        && let Some(level) = flow.level.take()
    {
        unloaded.write(LevelUnloaded { level });
        // Its `LevelLoaded` has waited until now for readers that had not run yet.
        loaded.clear();
    }
    let mut arrived = false;
    if came {
        flow.switches = levels.switches();
        if let (Some(name), Some(scene), Some(root)) =
            (levels.name(), levels.scene(), levels.root())
        {
            flow.level = Some(String::from(name));
            loaded.write(LevelLoaded {
                level: String::from(name),
                scene,
                root,
            });
            arrived = true;
        }
    }

    // Onto the spawn points, unless the level in play is about to go.
    if let Some(scene) = levels.scene()
        && !levels.is_loading()
    {
        for (entity, spawn, mut at) in &mut placed {
            let place = if spawn.0.is_empty() {
                scenes.spawn_points(scene).next().map(|(_, place)| place)
            } else {
                scenes.spawn_point(scene, &spawn.0)
            };
            match place {
                Some(place) => {
                    at.translation = place.translation;
                    at.rotation = place.rotation;
                }
                None => ps2_rt::println!(
                    "PlaceAtSpawn: the level has no spawn point called '{}'",
                    spawn.0
                ),
            }
            commands.entity(entity).remove::<PlaceAtSpawn>();
        }
    }

    // Exits: open only while nothing else is going on. (The messages are read in any
    // case, so that an overlap from the time in between is not acted on later.)
    let open = *phase == LevelPhase::Idle && !levels.is_loading();
    for overlap in overlaps.read() {
        if !open || flow.travel.is_some() {
            continue;
        }
        for (exit, traveller) in [(overlap.a, overlap.b), (overlap.b, overlap.a)] {
            let Ok(leads) = exits.get(exit) else {
                continue;
            };
            if !travellers.contains(traveller) {
                continue;
            }
            flow.travel = Some(Travel {
                to: leads.to.clone(),
                at: leads.at.clone(),
                traveller,
            });
            taken.write(LevelExitTaken { exit, traveller });
            break;
        }
    }
    let seconds = settings.as_ref().map_or(0.0, |settings| settings.seconds);
    if flow.travel.is_some() && *phase == LevelPhase::Idle {
        if let (Some(fade), Some(settings)) = (&mut fade, settings.as_deref())
            && seconds > 0.0
        {
            fade.cover(settings.color, seconds);
            flow.faded = true;
        }
        set(&mut phase, LevelPhase::FadingOut);
        return;
    }

    match *phase {
        LevelPhase::Idle => {
            if arrived {
                // (The job began in the frame a level came in.)
                set(&mut phase, LevelPhase::FadingIn);
            } else if levels.is_loading() {
                set(&mut phase, LevelPhase::Loading);
            }
        }
        LevelPhase::FadingOut => {
            // (A fade the game has taken over and cleared does not hold the door shut.)
            let covered = !flow.faded
                || fade
                    .as_ref()
                    .is_none_or(|fade| fade.covered() || !fade.active());
            if covered {
                let Some(travel) = flow.travel.take() else {
                    set(&mut phase, LevelPhase::Idle);
                    return;
                };
                levels.switch_to(&travel.to);
                commands
                    .entity(travel.traveller)
                    .try_insert(PlaceAtSpawn(travel.at));
                set(&mut phase, LevelPhase::Loading);
            }
        }
        LevelPhase::Loading => {
            // In, or given up (`Levels::error`), or only unloaded.
            if arrived || !levels.is_loading() {
                if flow.faded
                    && let Some(fade) = &mut fade
                {
                    fade.uncover(seconds);
                }
                set(&mut phase, LevelPhase::FadingIn);
            }
        }
        LevelPhase::FadingIn => {
            if levels.is_loading() {
                // The game has asked for another level already.
                set(&mut phase, LevelPhase::Loading);
            } else if !flow.faded || fade.as_ref().is_none_or(|fade| !fade.active()) {
                flow.faded = false;
                set(&mut phase, LevelPhase::Idle);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Value;
    use alloc::vec;

    #[test]
    fn an_exit_is_read_from_properties() {
        let door = Properties(vec![
            (String::from("Trigger"), Value::Number(1.0)),
            (String::from("LevelExit"), Value::Text(String::from("Yard"))),
            (
                String::from("SpawnAt"),
                Value::Text(String::from("from hall")),
            ),
        ]);
        assert_eq!(
            LevelExit::from_properties(&door),
            Some(LevelExit::new("Yard", "from hall"))
        );
        // Without `SpawnAt`: the level's first spawn point.
        let plain = Properties(vec![(
            String::from("LevelExit"),
            Value::Text(String::from("Yard")),
        )]);
        assert_eq!(
            LevelExit::from_properties(&plain),
            Some(LevelExit::new("Yard", ""))
        );
        // A number names no level, and neither does nothing.
        let number = Properties(vec![(String::from("LevelExit"), Value::Number(2.0))]);
        assert_eq!(LevelExit::from_properties(&number), None);
        assert_eq!(LevelExit::from_properties(&Properties(vec![])), None);
    }

    #[test]
    fn the_plugin_installs_messages_and_phase() {
        let mut app = App::new();
        app.insert_resource(jobs::Jobs::default())
            .add_plugins(LevelFlowPlugin);
        let world = app.world();
        assert_eq!(*world.resource::<LevelPhase>(), LevelPhase::Idle);
        assert!(world.contains_resource::<Messages<LevelLoaded>>());
        assert!(world.contains_resource::<Messages<LevelUnloaded>>());
        assert!(world.contains_resource::<Messages<LevelPhaseChanged>>());
        assert!(world.contains_resource::<Messages<LevelExitTaken>>());
    }

    #[test]
    fn level_loaded_stays_when_bevy_drops_the_other_messages() {
        let level = |name: &str| String::from(name);
        // Whether the game registered the message itself first, or not.
        for registered_by_game in [true, false] {
            let mut app = App::new();
            if registered_by_game {
                app.add_message::<LevelLoaded>();
            }
            app.insert_resource(jobs::Jobs::default())
                .add_plugins(LevelFlowPlugin);
            let root = app.world_mut().spawn_empty().id();
            let scene = Scenes::default()
                .add_collision(crate::Collision::from_triangles(alloc::vec::Vec::new()));
            app.world_mut().write_message(LevelLoaded {
                level: level("Hall"),
                scene,
                root,
            });
            app.world_mut().write_message(LevelUnloaded {
                level: level("Yard"),
            });
            // Bevy drops a message at the second update after it was written.
            for _ in 0..4 {
                app.update();
            }
            let world = app.world();
            assert_eq!(world.resource::<Messages<LevelUnloaded>>().len(), 0);
            assert_eq!(world.resource::<Messages<LevelLoaded>>().len(), 1);
        }
    }

    #[test]
    fn the_first_component_installs_the_same() {
        let mut world = World::new();
        world.insert_resource(jobs::Jobs::default());
        world.spawn(PlaceAtSpawn::first());
        world.flush();
        assert_eq!(*world.resource::<LevelPhase>(), LevelPhase::Idle);
        assert!(world.contains_resource::<Messages<LevelLoaded>>());
    }
}
