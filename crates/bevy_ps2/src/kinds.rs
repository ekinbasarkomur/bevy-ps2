//! The [`Kind`] trait; what kinds leave on entities and send: [`KindOf`], [`UnknownKind`], [`Ready`],
//! [`SceneReady`]; making a kind by hand ([`KindCommands`]); and [`Model`], with which
//! a kind (or a property) says which prop or character an entity looks like.
//!
//! The kinds themselves are registered with `app.kind` and described in
//! [`crate::properties`], which also says in which order everything happens.
//!
//! Every function here is `#[inline]`, as in `hits.rs` and for the same reason.
use crate::fields::{Field, Fields, KindInfo};
use crate::properties::PropertyComponents;
use crate::render::Display;
use crate::render3d::Meshes;
use crate::scene::{Properties, SceneId, Scenes, Value};
use alloc::format;
use alloc::string::String;
use bevy_app::App;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_ecs::world::DeferredWorld;
use bevy_transform::components::Transform;

/// A kind as a type: what a script class is elsewhere. The type is the component every
/// object of the kind carries; beside it are the kind's name, its parameters, what
/// sets an object up, and the systems that run all objects of the kind. One file a
/// kind keeps it together:
///
/// ```ignore
/// // src/kinds/guard.rs
/// #[derive(Component)]
/// pub struct Guard { round: Vec<Entity>, next: usize }
///
/// impl Kind for Guard {
///     const NAME: &'static str = "Guard";
///     const FIELDS: &'static [Field] = &[
///         Field::number("Speed", 2.0).unit(Unit::MetresPerSecond),
///         Field::objects("Round").about("The points it walks between"),
///     ];
///
///     // Once for each object, when its scene is spawned.
///     fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
///         entity.insert(MoveIntent::default().speeds(fields.number("Speed"), 5.0, 1.0));
///         Guard { round: fields.entities("Round"), next: 0 }
///     }
///
///     // Once for the game, from `add_kind`.
///     fn systems(app: &mut App) {
///         app.add_systems(Update, patrol);
///     }
/// }
///
/// // Every frame, over every guard there is.
/// fn patrol(mut guards: Query<(&mut Guard, &mut MoveIntent, &Transform)>) { .. }
///
/// // src/lib.rs
/// app.add_kind::<Guard>().add_kind::<Lamp>();
/// ```
///
/// There is no object of the kind with methods of its own for each thing in the level:
/// each has one small component, and one system goes over all of them. A kind the game
/// never adds is not in the program.
pub trait Kind: Component + Sized {
    /// The name objects ask for it by: `Kind = "Guard"` in Blender.
    const NAME: &'static str;
    /// The kind's parameters, with their defaults.
    const FIELDS: &'static [Field] = &[];

    /// Sets one object up: returns its component, made from the parameters, and may
    /// insert others beside it. Called once the object's whole scene is spawned, so
    /// [`Fields::entity`] finds the other objects it names.
    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self;

    /// Adds what runs the kind: its systems, messages, resources. Called once, from
    /// [`PropertyApp::add_kind`](crate::PropertyApp::add_kind).
    #[allow(unused_variables)]
    fn systems(app: &mut App) {}

    /// What the tools show of the kind: a description, a heading, how it looks in
    /// Blender. Costs nothing in a game (see [`KindInfo`]).
    #[inline]
    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
    }
}

/// On every entity a kind was built on: the kind's name. `Query<&KindOf>` finds them all,
/// and a system of the game's finds its own with the component the kind's function
/// inserted (`Query<.., With<Guard>>`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct KindOf(pub &'static str);

/// On an entity whose `Kind` property names a kind that the game has not registered
/// (a typing mistake in Blender, or a kind taken out of the code): the name it asked
/// for. A line is printed too. The converter catches the same mistake before the game
/// runs, when the game has its `assets/properties.json`.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct UnknownKind(pub String);

/// A scene has been spawned under `root` and everything in it is set up: every object
/// is an entity with its components, references to other objects are found, kinds are
/// built. For a scene with copies of props in it, each copy's `Ready` comes before the
/// scene's own: children first.
///
/// The message is there once the game has registered a property or a kind
/// (`app.property`, `app.kind`); a game that reads it without doing either adds it
/// with `app.add_message::<Ready>()`, and then nothing sends it.
///
/// ```ignore
/// fn count(mut ready: MessageReader<Ready>, levels: Res<Levels>) {
///     for ready in ready.read() {
///         if Some(ready.root) == levels.root() {
///             // the level and every prop in it are complete
///         }
///     }
/// }
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ready {
    /// The entity the scene was spawned under: a level's root, a copy's marker, the
    /// entity `spawn_prop` returned.
    pub root: Entity,
    /// The scene that was spawned.
    pub scene: SceneId,
}

/// On the root of a scene that is set up, from the moment [`Ready`] is sent for it:
/// for `Added<SceneReady>`, and for asking later whether a root is complete. (It holds
/// the entity of the scene's first object.)
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneReady(pub(crate) Entity);

/// Making an entity of a kind in code: what a level does for an object with a `Kind`
/// property.
pub trait KindCommands {
    /// Spawns an entity at `place` and builds the kind `name` on it. `properties` are
    /// the values this one sets itself; everything else is the kind's defaults. The
    /// entity keeps them as its [`Properties`], so the game's property rules apply
    /// too. If there is no such kind the entity is still there, with an
    /// [`UnknownKind`].
    ///
    /// ```ignore
    /// let guard = commands.spawn_kind("Guard", Transform::from_xyz(4.0, 0.0, 2.0),
    ///     Properties::default().with("Speed", 3.0));
    /// ```
    fn spawn_kind(&mut self, name: &str, place: Transform, properties: Properties) -> Entity;
}

impl KindCommands for Commands<'_, '_> {
    #[inline]
    fn spawn_kind(&mut self, name: &str, place: Transform, properties: Properties) -> Entity {
        let entity = self.spawn(place).id();
        let name = String::from(name);
        self.queue(move |world: &mut World| build_kind(world, entity, &name, properties));
        entity
    }
}

/// Builds the kind `name` on `entity`, which gets `properties` as its own.
#[inline]
pub(crate) fn build_kind(world: &mut World, entity: Entity, name: &str, properties: Properties) {
    let known = world.get_resource::<PropertyComponents>().is_some();
    let mut built = false;
    if known {
        world.resource_scope(|world, rules: Mut<PropertyComponents>| {
            let mut commands = world.commands();
            built = rules.build_kind(name, &properties, &mut commands.entity(entity));
        });
    }
    if let Ok(mut entity) = world.get_entity_mut(entity) {
        if !built {
            entity.insert(UnknownKind(String::from(name)));
        }
        // (Its property rules run as these arrive.)
        entity.insert(properties);
    }
    world.flush();
}

impl Properties {
    /// The same properties with `name` set to `value` (a number, a switch or text).
    #[inline]
    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Properties {
        let value = value.into();
        match self.0.iter_mut().find(|(has, _)| has == name) {
            Some(entry) => entry.1 = value,
            None => self.0.push((String::from(name), value)),
        }
        self
    }
}

impl From<f32> for Value {
    #[inline]
    fn from(number: f32) -> Value {
        Value::Number(number)
    }
}

impl From<bool> for Value {
    #[inline]
    fn from(on: bool) -> Value {
        Value::Number(if on { 1.0 } else { 0.0 })
    }
}

impl From<&str> for Value {
    #[inline]
    fn from(text: &str) -> Value {
        Value::Text(String::from(text))
    }
}

/// The entity looks like a prop or a character: the scene file is loaded (once, however
/// many entities name it) and spawned under the entity, which gets the scene's
/// [`AnimationPlayer`](crate::AnimationPlayer). The usual way for a kind to say what
/// it looks like, and for a level to place a character:
///
/// ```ignore
/// app.kind("Guard", GUARD, |entity, fields| {
///     entity.insert((Model::character("Guard"), MoveIntent::default()));
/// });
/// app.property::<Model>("Model");     // or in Blender: Model = "CH_Guard"
/// ```
///
/// The file is read when the component is added, which stops the game for a moment
/// the first time: load it while the level loads to keep that out of play
/// (`Levels::with_prop` for a prop, `Scenes::load` for a character). A file that
/// cannot be loaded prints a line and leaves the entity as it was. The scene's
/// [`Ready`] follows as for any scene.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
#[component(on_add = load_model)]
pub struct Model(pub String);

impl Model {
    /// The prop `PROP_<name>`.
    #[inline]
    pub fn prop(name: &str) -> Model {
        Model(format!("props/PROP_{name}.scn"))
    }

    /// The character `CH_<name>`.
    #[inline]
    pub fn character(name: &str) -> Model {
        Model(format!("characters/CH_{name}.scn"))
    }

    /// A collection by its whole name, `PROP_Lantern` or `CH_Walker`: the prefix says
    /// which folder its file is in. `None` for any other name.
    #[inline]
    pub fn collection(name: &str) -> Option<Model> {
        let folder = if name.starts_with("PROP_") {
            "props"
        } else if name.starts_with("CH_") {
            "characters"
        } else {
            return None;
        };
        Some(Model(format!("{folder}/{name}.scn")))
    }
}

/// `app.property::<Model>("Model")`: the property's text is a collection's whole name
/// (`CH_Walker`, `PROP_Lantern`).
impl crate::FromProperty for Model {
    #[inline]
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Model::collection(value.text()?)
    }
}

#[inline]
fn load_model(mut world: DeferredWorld, context: HookContext) {
    let entity = context.entity;
    world.commands().queue(move |world: &mut World| {
        let Some(Model(path)) = world.get::<Model>(entity).cloned() else {
            return;
        };
        if !(world.contains_resource::<Scenes>()
            && world.contains_resource::<Display>()
            && world.contains_resource::<Meshes>())
        {
            return;
        }
        world.resource_scope(|world, mut scenes: Mut<Scenes>| {
            let loaded = world.resource_scope(|world, mut display: Mut<Display>| {
                let mut meshes = world.resource_mut::<Meshes>();
                scenes.load(&path, &mut display, &mut meshes)
            });
            match loaded {
                Ok(scene) => scenes.spawn_under(scene, entity, &mut world.commands()),
                Err(error) => ps2_rt::println!("Model: could not load {}: {:?}", path, error),
            }
        });
        world.flush();
    });
}
