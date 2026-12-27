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
//!
//! # Kinds
//!
//! A *kind* is what a "script on a node" is elsewhere: the game says once what a
//! `Guard` is made of, and every object whose custom property `Kind` is `"Guard"`
//! becomes one. The kind's parameters are [`Field`]s, declared once with their
//! defaults and read through [`Fields`]. A kind is a type ([`Kind`]):
//!
//! ```ignore
//! #[derive(Component)]
//! struct Guard { round: Vec<Entity>, next: usize }
//!
//! impl Kind for Guard {
//!     const NAME: &'static str = "Guard";
//!     const FIELDS: &'static [Field] = &[Field::number("Speed", 2.0), Field::objects("Round")];
//!     fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
//!         entity.insert(MoveIntent::default().speeds(fields.number("Speed"), 5.0, 1.0));
//!         Guard { round: fields.entities("Round"), next: 0 }
//!     }
//!     fn systems(app: &mut App) {
//!         app.add_systems(Update, patrol);
//!     }
//! }
//!
//! app.add_kind::<Guard>();
//! // Or, for a small kind without a type of its own:
//! app.kind("Crate", &[], |entity, _| { entity.insert(Pushable); });
//! ```
//!
//! Kinds and property rules compose: an object gets both. Every entity a kind was
//! built on carries a [`KindOf`] with its name, so `Query<&KindOf>` finds them (what a
//! group is elsewhere). A `Kind` that no `app.kind` has registered leaves an
//! [`UnknownKind`] on the entity and prints a line.
//!
//! # Copies of a prop, and what they may change
//!
//! The properties on the first top-level object of a `PROP_` collection (its *root*)
//! are the defaults of every copy. A copy's marker in a level (the object with
//! `PropSpawn`) may set some of them again: a property on the marker that the prop
//! also has, on its root or as a field of its root's kind, is that copy's value and
//! reaches the root's [`Properties`], components and kind. Any other property on the
//! marker is the marker's own, as on every object. So a value comes from, the first
//! that has one: the copy's marker, the prop's root, the game-wide value
//! (`app.property_default`), the field's declared default.
//!
//! A rule whose component the prop's own value made and the copy's value does not
//! (`from_property` gives `None` for it) leaves that copy without the component: it
//! is taken off before the copy's values are applied.
//!
//! The same holds for a scene spawned later under something that has properties:
//! under an entity with [`Properties`] of its own (a [`Model`](crate::Model) on an
//! object or on what a [`Spawner`](crate::Spawner) made; that entity's kind stays its
//! own), and under a child of a marker (a prop of a world in [`Tiles`](crate::Tiles),
//! which arrives after its marker was settled, so the marker has kept every rule's
//! component too, and names in those values are not looked up). A `PropSpawn`
//! component put on an entity by hand spawns nothing and its rules wait for a scene
//! that never comes: in code, put the values in the entity's `Properties` and a
//! `Model` beside them.
//!
//! # The order, and `Ready`
//!
//! When a scene is spawned ([`Scenes::spawn`](crate::Scenes::spawn), a level
//! switch, `spawn_prop`):
//!
//! 1. Its objects become entities in file order, a parent always before its children,
//!    and each gets its property rules' components as it gets its [`Properties`]
//!    (a copy's marker waits for step 2).
//! 2. Once every object of the scene exists, they are gone through in file order
//!    again. A copy's marker first has its whole prop settled, by these same steps
//!    (so a copy is ready before the scene it stands in), then the marker's own
//!    properties are applied. An object's references to other objects
//!    (`app.property_object`) are found, then its kind is built.
//! 3. [`Ready`] is sent for the scene's root, which also gets a [`SceneReady`].
//!
//! A level's [`LevelLoaded`](crate::LevelLoaded) comes after its `Ready`. A model a
//! kind asks for with [`Model`] is spawned after the kind is built, and has a `Ready`
//! of its own later in the same frame.
use crate::fields::{Field, Fields, parts};
use crate::kinds::{KindOf, Ready, SceneReady, UnknownKind};
use crate::scene::{AnimationPlayer, PropSpawn, Properties, SceneId, Scenes, Value};
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_app::App;
use bevy_ecs::entity_disabling::DefaultQueryFilters;
use bevy_ecs::message::{MessageRegistry, Messages};
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use core::any::TypeId;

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
/// Says whether the value makes one.
type Make = Box<dyn Fn(&Value, &Properties, &mut EntityCommands, Pass) -> bool + Send + Sync>;

/// What a rule is asked to do.
#[derive(Clone, Copy, PartialEq)]
enum Pass {
    /// Put the component on the entity, if the value makes one.
    Make,
    /// Only say whether the value makes one.
    Ask,
    /// Take the component off the entity, if the value makes none.
    Withdraw,
}
/// What a rule for references does with the entities the property names.
type Refer = Box<dyn Fn(Vec<Entity>, &mut EntityCommands) + Send + Sync>;
/// What builds a kind on an entity.
type Build = Box<dyn Fn(&mut EntityCommands, &Fields) + Send + Sync>;

/// [`PropertyComponents::refer_all`], as the registry keeps it.
type Refers = fn(&PropertyComponents, &Properties, &Find, SceneId, &mut EntityCommands);
/// [`PropertyComponents::build_named`], as the registry keeps it.
type Builds = fn(&PropertyComponents, &Properties, &Find, &mut EntityCommands) -> bool;

struct KindRule {
    name: &'static str,
    fields: &'static [Field],
    build: Build,
}

/// What a game has registered: property names and what each becomes, kinds, and the
/// game-wide values of their fields.
#[derive(Resource)]
pub struct PropertyComponents {
    rules: Vec<(&'static str, Make)>,
    refers: Vec<(&'static str, Refer)>,
    placed: Vec<(&'static str, Place)>,
    kinds: Vec<KindRule>,
    /// What finds the objects that properties name, and what builds a kind: set by the
    /// first rule of that sort and the first kind, so a game with neither has neither
    /// function (see `docs/inside/program-size.md`).
    refer: Option<Refers>,
    build: Option<Builds>,
    kind_property: &'static str,
    pub(crate) settings: Vec<(&'static str, Value)>,
    #[cfg(feature = "describe")]
    pub(crate) described: Vec<Field>,
    #[cfg(feature = "describe")]
    pub(crate) kinds_about: Vec<crate::fields::KindInfo>,
}

impl Default for PropertyComponents {
    #[inline]
    fn default() -> Self {
        PropertyComponents {
            rules: Vec::new(),
            refers: Vec::new(),
            placed: Vec::new(),
            kinds: Vec::new(),
            refer: None,
            build: None,
            kind_property: "Kind",
            settings: Vec::new(),
            #[cfg(feature = "describe")]
            described: Vec::new(),
            #[cfg(feature = "describe")]
            kinds_about: Vec::new(),
        }
    }
}

impl PropertyComponents {
    /// How many property rules there are.
    pub fn len(&self) -> usize {
        self.rules.len() + self.refers.len() + self.placed.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The names of the kinds, in the order they were registered.
    #[inline]
    pub fn kinds(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.kinds.iter().map(|kind| kind.name)
    }

    /// The fields of the kind `name`, if there is such a kind.
    #[inline]
    pub fn kind_fields(&self, name: &str) -> Option<&'static [Field]> {
        self.kinds
            .iter()
            .find(|kind| kind.name == name)
            .map(|kind| kind.fields)
    }

    /// The custom property that names an object's kind: `Kind`, unless the game chose
    /// another with `app.kind_property`.
    #[inline]
    pub fn kind_property(&self) -> &'static str {
        self.kind_property
    }

    /// The kinds with their fields, for the list file.
    #[cfg(feature = "describe")]
    pub(crate) fn kind_rules(&self) -> impl Iterator<Item = (&'static str, &'static [Field])> + '_ {
        self.kinds.iter().map(|kind| (kind.name, kind.fields))
    }

    /// The names of the property rules, for the list file.
    #[cfg(feature = "describe")]
    pub(crate) fn rule_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        let rules = self.rules.iter().map(|(name, _)| *name);
        let refers = self.refers.iter().map(|(name, _)| *name);
        rules
            .chain(refers)
            .chain(self.placed.iter().map(|(name, _)| *name))
    }

    /// Gives `entity` the components its properties call for.
    fn apply(&self, properties: &Properties, entity: &mut EntityCommands) {
        for (name, make) in &self.rules {
            if let Some(value) = properties.get(name) {
                make(value, properties, entity, Pass::Make);
            }
        }
    }

    /// For the root of a copy whose marker set some values: takes off the components
    /// that the prop's own values (`before`) made and the copy's (`after`) do not.
    /// (Those the copy's values do make are put on when `after` is inserted.)
    fn withdraw(&self, before: &Properties, after: &Properties, entity: &mut EntityCommands) {
        for (name, make) in &self.rules {
            if let (Some(old), Some(new)) = (before.get(name), after.get(name))
                && make(old, before, entity, Pass::Ask)
            {
                make(new, after, entity, Pass::Withdraw);
            }
        }
    }

    /// Of what a copy's marker (or whatever a prop was spawned under) sets, `all`:
    /// what goes to the prop's root, whose own properties are `root`, and what stays.
    /// A property goes to the root if the root has it too or it is a field of the
    /// root's kind; with `kind_too`, also if it is a field of the kind that `all`
    /// gives the root in place of its own.
    fn split(
        &self,
        root: Option<&Properties>,
        all: &Properties,
        kind_too: bool,
    ) -> (Properties, Properties) {
        let fields_of = |properties: Option<&Properties>| {
            properties
                .and_then(|properties| properties.text(self.kind_property))
                .and_then(|kind| self.kind_fields(kind))
                .unwrap_or(&[])
        };
        let renamed = kind_too && root.is_some_and(|root| root.has(self.kind_property));
        let before = fields_of(root);
        let after = if renamed { fields_of(Some(all)) } else { &[] };
        let (mut over, mut mine) = (Properties::default(), Properties::default());
        for (name, value) in &all.0 {
            let theirs = (kind_too || name != self.kind_property)
                && (root.is_some_and(|root| root.has(name))
                    || before.iter().chain(after).any(|field| field.name == name));
            let list = if theirs { &mut over } else { &mut mine };
            list.0.push((name.clone(), value.clone()));
        }
        (over, mine)
    }

    /// Gives `entity` the components its references to other objects call for, if the
    /// game has a rule for references.
    fn refer(
        &self,
        properties: &Properties,
        find: &Find,
        scene: SceneId,
        entity: &mut EntityCommands,
    ) {
        if let Some(refer) = self.refer {
            refer(self, properties, find, scene, entity);
        }
    }

    /// Builds the kind the properties name on `entity`, if the game has kinds and the
    /// properties name one. `false` when they name a kind nobody registered.
    fn build(&self, properties: &Properties, find: &Find, entity: &mut EntityCommands) -> bool {
        match self.build {
            Some(build) => build(self, properties, find, entity),
            None => properties.text(self.kind_property).is_none(),
        }
    }

    /// What [`PropertyComponents::refer`] does in a game with a rule for references.
    fn refer_all(
        &self,
        properties: &Properties,
        find: &Find,
        scene: SceneId,
        entity: &mut EntityCommands,
    ) {
        for (name, refer) in &self.refers {
            let Some(names) = properties.text(name) else {
                continue;
            };
            let mut found = Vec::new();
            for target in parts(names) {
                match find.entity(name, target) {
                    Some(entity) => found.push(entity),
                    None => ps2_rt::println!("{}: there is no object called '{}'", name, target),
                }
            }
            refer(found, entity);
        }
        for (name, place) in &self.placed {
            if let Some(value) = properties.get(name) {
                let scene = InScene {
                    find,
                    property: name,
                    scene,
                };
                place(value, properties, &scene, entity);
            }
        }
    }

    /// What [`PropertyComponents::build`] does in a game with kinds.
    fn build_named(
        &self,
        properties: &Properties,
        find: &Find,
        entity: &mut EntityCommands,
    ) -> bool {
        let Some(name) = properties.text(self.kind_property) else {
            return true;
        };
        let Some(kind) = self.kinds.iter().find(|kind| kind.name == name) else {
            ps2_rt::println!("Kind: there is no kind called '{}'", name);
            entity.insert(UnknownKind(String::from(name)));
            return false;
        };
        let fields = Fields {
            properties,
            fields: kind.fields,
            settings: &self.settings,
            lookup: find.lookup,
            outer: find.outer,
        };
        (kind.build)(entity, &fields);
        entity.insert(KindOf(kind.name));
        true
    }

    /// Makes an entity of the kind `name` by hand, with `properties` as the values it
    /// sets itself: what [`KindCommands::spawn_kind`](crate::KindCommands::spawn_kind)
    /// and a [`Spawner`](crate::Spawner) do. `false` when there is no such kind.
    #[inline]
    pub fn build_kind(
        &self,
        name: &str,
        properties: &Properties,
        entity: &mut EntityCommands,
    ) -> bool {
        let Some(kind) = self.kinds.iter().find(|kind| kind.name == name) else {
            ps2_rt::println!("Kind: there is no kind called '{}'", name);
            return false;
        };
        let nothing = |_: &str| None;
        let fields = Fields {
            properties,
            fields: kind.fields,
            settings: &self.settings,
            lookup: &nothing,
            outer: None,
        };
        (kind.build)(entity, &fields);
        entity.insert(KindOf(kind.name));
        true
    }
}

/// What a rule that waits for the object's whole scene is made from: the property's
/// value, the object's other properties, a way to find the scene's other objects, and
/// the object's entity. Where [`FromProperty`] returns a component, this puts on the
/// entity whatever it makes, and may queue a command for what needs the world (a sound
/// to load, the meshes under the object). Registered with
/// [`PropertyApp::property_in_scene`].
///
/// ```ignore
/// #[derive(Component)]
/// struct Guards { whom: Entity, how_near: f32 }
///
/// impl FromScene for Guards {
///     fn from_scene(value: &Value, all: &Properties, scene: &InScene, entity: &mut EntityCommands) {
///         // `Guards = "Gate"` in Blender, picked from the scene's objects.
///         if let Some(whom) = scene.named(value) {
///             entity.insert(Guards { whom, how_near: all.number("HowNear").unwrap_or(3.0) });
///         }
///     }
/// }
///
/// app.property_in_scene::<Guards>("Guards");
/// ```
pub trait FromScene: 'static {
    fn from_scene(value: &Value, all: &Properties, scene: &InScene, entity: &mut EntityCommands);
}

/// The scene an object is in, for looking its other objects up by the names they have
/// in Blender. See [`FromScene`].
pub struct InScene<'a, 'b> {
    find: &'a Find<'b>,
    property: &'a str,
    scene: SceneId,
}

impl InScene<'_, '_> {
    /// The entity of the object called `name` (on a copy of a prop, a name the copy's
    /// marker set is looked up in the marker's scene). `None`, with a printed line, if
    /// there is none.
    #[inline]
    pub fn entity(&self, name: &str) -> Option<Entity> {
        let found = self.find.entity(self.property, name);
        if found.is_none() {
            ps2_rt::println!("{}: there is no object called '{}'", self.property, name);
        }
        found
    }

    /// [`InScene::entity`] for the property's value: `None` without a line if the
    /// value is not text or is empty.
    #[inline]
    pub fn named(&self, value: &Value) -> Option<Entity> {
        match value.text() {
            Some(name) if !name.is_empty() => self.entity(name),
            _ => None,
        }
    }

    /// The scene the object is in: for an object of a level, the level.
    #[inline]
    pub fn id(&self) -> SceneId {
        self.scene
    }
}

/// Runs `T`'s rule for the property `name` of `entity`, with `objects` as the scene's
/// names: for the unit tests of the components that are made this way.
#[cfg(test)]
pub(crate) fn place_for_test<T: FromScene>(
    world: &mut World,
    entity: Entity,
    name: &str,
    all: &Properties,
    objects: &[(&str, Entity)],
) {
    let lookup = |name: &str| {
        objects
            .iter()
            .find(|(has, _)| *has == name)
            .map(|found| found.1)
    };
    let find = Find {
        lookup: &lookup,
        outer: None,
    };
    let scene = InScene {
        find: &find,
        property: name,
        scene: SceneId::for_test(7),
    };
    let mut commands = world.commands();
    if let Some(value) = all.get(name) {
        T::from_scene(value, all, &scene, &mut commands.entity(entity));
    }
    world.flush();
}

/// What a rule for the whole scene does.
type Place = Box<dyn Fn(&Value, &Properties, &InScene, &mut EntityCommands) + Send + Sync>;

/// Where the names in an object's properties are looked up.
struct Find<'a> {
    lookup: crate::fields::Lookup<'a>,
    /// For a copy's root: the properties its marker set, and the marker's scene.
    outer: Option<(&'a Properties, crate::fields::Lookup<'a>)>,
}

impl Find<'_> {
    fn entity(&self, field: &str, name: &str) -> Option<Entity> {
        match self.outer {
            Some((set, lookup)) if set.has(field) => lookup(name),
            _ => (self.lookup)(name),
        }
    }
}

/// Registering properties as components and kinds, on Bevy's `App`.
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

    /// The custom property `name` names another object of the scene, and the object
    /// that has it gets a `T` made from that object's entity, once the whole scene is
    /// spawned (see the [module](self) for the order). An object that names nothing
    /// that exists gets no `T`.
    ///
    /// ```ignore
    /// #[derive(Component)]
    /// struct Opens(Entity);
    /// app.property_object("Opens", Opens);
    /// ```
    fn property_object<T: Component>(
        &mut self,
        name: &'static str,
        make: fn(Entity) -> T,
    ) -> &mut Self;

    /// The same for a list of objects (their names with commas between): the object
    /// gets a `T` made from the entities, in order.
    fn property_objects<T: Component>(
        &mut self,
        name: &'static str,
        make: fn(Vec<Entity>) -> T,
    ) -> &mut Self;

    /// Objects with the custom property `name` are handed to
    /// [`FromScene::from_scene`] once every object of their scene exists: for a
    /// component that names another object, or needs the world to be made.
    fn property_in_scene<T: FromScene>(&mut self, name: &'static str) -> &mut Self;

    /// Objects whose `Kind` property is `name` are built by `build`, which reads the
    /// kind's parameters `fields` (see [`Fields`]). The entity also gets a [`KindOf`].
    /// The short form, for a kind that needs no type of its own; see [`Kind`].
    fn kind(
        &mut self,
        name: &'static str,
        fields: &'static [Field],
        build: impl Fn(&mut EntityCommands, &Fields) + Send + Sync + 'static,
    ) -> &mut Self;

    /// Adds a kind that is a type: objects whose `Kind` property is `T::NAME` are set
    /// up by `T::setup` and carry a `T`, and `T::systems` is called now. See [`Kind`].
    fn add_kind<T: crate::kinds::Kind>(&mut self) -> &mut Self;

    /// Names the custom property that says which kind an object is (`Kind` unless
    /// this is called).
    fn kind_property(&mut self, name: &'static str) -> &mut Self;

    /// A game-wide value for the field `name` of every kind: what an object that does
    /// not set it gets, in place of the field's declared default.
    fn property_default(&mut self, name: &'static str, value: impl Into<Value>) -> &mut Self;

    /// Tells the tools about a property (its type, default, range, what it is for), for
    /// `assets/properties.json`. In a game it does nothing and costs nothing: only a
    /// build with the `describe` feature keeps it.
    fn describe(&mut self, field: Field) -> &mut Self;

    /// Tells the tools what a kind is and how to show it in Blender. As
    /// [`PropertyApp::describe`]: nothing in a game.
    fn describe_kind(&mut self, kind: crate::fields::KindInfo) -> &mut Self;
}

impl PropertyApp for App {
    #[inline]
    fn property<T: FromProperty>(&mut self, name: &'static str) -> &mut Self {
        self.property_with(name, T::from_property)
    }

    #[inline]
    fn property_with<T: Component>(
        &mut self,
        name: &'static str,
        make: fn(&Value, &Properties) -> Option<T>,
    ) -> &mut Self {
        let rule: Make = Box::new(move |value, all, entity, pass| {
            let made = make(value, all);
            match (made, pass) {
                (Some(component), Pass::Make) => {
                    entity.insert(component);
                    true
                }
                (None, Pass::Withdraw) => {
                    take_off(entity, TypeId::of::<T>());
                    false
                }
                (made, _) => made.is_some(),
            }
        });
        registry(self.world_mut()).rules.push((name, rule));
        self
    }

    #[inline]
    fn property_object<T: Component>(
        &mut self,
        name: &'static str,
        make: fn(Entity) -> T,
    ) -> &mut Self {
        let rule: Refer = Box::new(move |found, entity| {
            if let Some(&first) = found.first() {
                entity.insert(make(first));
            }
        });
        let mut registry = registry(self.world_mut());
        registry.refer = Some(PropertyComponents::refer_all);
        registry.refers.push((name, rule));
        self
    }

    #[inline]
    fn property_objects<T: Component>(
        &mut self,
        name: &'static str,
        make: fn(Vec<Entity>) -> T,
    ) -> &mut Self {
        let rule: Refer = Box::new(move |found, entity| {
            entity.insert(make(found));
        });
        let mut registry = registry(self.world_mut());
        registry.refer = Some(PropertyComponents::refer_all);
        registry.refers.push((name, rule));
        self
    }

    #[inline]
    fn property_in_scene<T: FromScene>(&mut self, name: &'static str) -> &mut Self {
        let place: Place = Box::new(T::from_scene);
        let mut registry = registry(self.world_mut());
        registry.refer = Some(PropertyComponents::refer_all);
        registry.placed.push((name, place));
        self
    }

    #[inline]
    fn kind(
        &mut self,
        name: &'static str,
        fields: &'static [Field],
        build: impl Fn(&mut EntityCommands, &Fields) + Send + Sync + 'static,
    ) -> &mut Self {
        let mut registry = registry(self.world_mut());
        registry.build = Some(PropertyComponents::build_named);
        registry.kinds.push(KindRule {
            name,
            fields,
            build: Box::new(build),
        });
        self
    }

    #[inline]
    fn add_kind<T: crate::kinds::Kind>(&mut self) -> &mut Self {
        self.kind(T::NAME, T::FIELDS, |entity, fields| {
            let component = T::setup(entity, fields);
            entity.insert(component);
        });
        self.describe_kind(T::info());
        T::systems(self);
        self
    }

    #[inline]
    fn kind_property(&mut self, name: &'static str) -> &mut Self {
        registry(self.world_mut()).kind_property = name;
        self
    }

    #[inline]
    fn property_default(&mut self, name: &'static str, value: impl Into<Value>) -> &mut Self {
        let mut registry = registry(self.world_mut());
        registry.settings.retain(|(setting, _)| *setting != name);
        registry.settings.push((name, value.into()));
        self
    }

    #[inline]
    #[allow(unused_variables)]
    fn describe(&mut self, field: Field) -> &mut Self {
        #[cfg(feature = "describe")]
        registry(self.world_mut()).described.push(field);
        self
    }

    #[inline]
    #[allow(unused_variables)]
    fn describe_kind(&mut self, kind: crate::fields::KindInfo) -> &mut Self {
        #[cfg(feature = "describe")]
        registry(self.world_mut()).kinds_about.push(kind);
        self
    }
}

/// Takes the component of the type `component` off the entity, if it has one: what
/// `entity.remove::<T>()` does, as one function for every rule in place of one for each
/// rule's type.
fn take_off(entity: &mut EntityCommands, component: TypeId) {
    entity.queue_handled(
        move |mut entity: EntityWorldMut| {
            if let Some(id) = entity.world().components().get_valid_id(component) {
                entity.remove_by_id(id);
            }
        },
        bevy_ecs::error::warn,
    );
}

/// The game's rules; the first time, with the two observers and the message.
#[inline]
fn registry(world: &mut World) -> Mut<'_, PropertyComponents> {
    if !world.contains_resource::<PropertyComponents>() {
        world.insert_resource(PropertyComponents::default());
        world.add_observer(on_properties);
        world.add_observer(on_scene);
        if !world.contains_resource::<Messages<Ready>>() {
            MessageRegistry::register_message::<Ready>(world);
        }
    }
    world.resource_mut::<PropertyComponents>()
}

/// An entity's properties and whether it is a copy's marker, as a query would give
/// them: nothing for an entity that is gone or disabled.
///
/// The two observers below read the world this way, and take `&World` in place of
/// queries. A query is code of its own for each set of components it names, and one
/// that names `ChildOf` brings everything a hierarchy needs into a game that has none
/// (see `docs/inside/program-size.md`).
fn object(world: &World, entity: Entity) -> Option<(Option<&Properties>, bool)> {
    let entity = world.get_entity(entity).ok()?;
    if let Some(filters) = world.get_resource::<DefaultQueryFilters>()
        && filters.disabling_ids().any(|id| entity.contains_id(id))
    {
        return None;
    }
    Some((entity.get::<Properties>(), entity.contains::<PropSpawn>()))
}

/// Whenever an entity is given [`Properties`]: the components they call for. (A
/// copy's marker waits until its prop is spawned: see [`on_scene`].)
fn on_properties(inserted: On<Insert<Properties>>, world: &World, mut commands: Commands) {
    let entity = inserted.entity;
    if let Some(rules) = world.get_resource::<PropertyComponents>()
        && let Some((Some(properties), false)) = object(world, entity)
    {
        rules.apply(properties, &mut commands.entity(entity));
    }
}

/// What [`settle`] reads.
struct Settling<'a> {
    rules: &'a PropertyComponents,
    scenes: &'a Scenes,
    world: &'a World,
}

/// Whenever a scene has been spawned under an entity (it gets the scene's
/// [`AnimationPlayer`] last of all): overrides, references, kinds, then [`Ready`].
fn on_scene(inserted: On<Insert<AnimationPlayer>>, world: &World, mut commands: Commands) {
    let root = inserted.entity;
    let (Some(rules), Some(scenes)) = (
        world.get_resource::<PropertyComponents>(),
        world.get_resource::<Scenes>(),
    ) else {
        return;
    };
    let (Some((own, marker)), Some(player)) =
        (object(world, root), world.get::<AnimationPlayer>(root))
    else {
        return;
    };
    // A copy's marker is settled by the scene it stands in. And a player given to a
    // root for the second time (another animation on the same entities) is no new
    // scene.
    let done = world.get::<SceneReady>(root);
    if marker || done.is_some_and(|done| Some(done.0) == player.entities.first().copied()) {
        return;
    }
    let settling = Settling {
        rules,
        scenes,
        world,
    };
    // A scene spawned outside a level's own spawning, on an entity that has properties
    // (a `Model` on an object or on what a spawner made) or under a copy's marker
    // (a prop streamed in later): what that entity sets of the scene's root's values
    // is this copy's.
    let above = || {
        let (set, marker) = object(world, world.get::<ChildOf>(root)?.parent())?;
        set.filter(|_| marker)
    };
    let set = own
        .map(|own| (own, false))
        .or_else(|| Some((above()?, true)));
    let over = set.map(|(set, kind_too)| {
        let root_has = player
            .entities
            .first()
            .and_then(|&first| object(world, first))
            .and_then(|(properties, _)| properties);
        rules.split(root_has, set, kind_too).0
    });
    let nothing = |_: &str| None;
    let copy = over.as_ref().map(|over| (over, &nothing as _));
    settle(&settling, root, player, copy, &mut commands);
}

/// Steps 2 and 3 of the [module](self)'s order for the scene spawned under `root`.
/// `copy` is, for a prop's copy, what its marker sets on the prop's root and where the
/// marker's own names are looked up.
fn settle(
    settling: &Settling,
    root: Entity,
    player: &AnimationPlayer,
    copy: Option<(&Properties, crate::fields::Lookup)>,
    commands: &mut Commands,
) {
    let Settling {
        rules,
        scenes,
        world,
    } = *settling;
    // (In a part of a scene, spawned by itself in a world of tiles, the objects of
    // other parts have no entity.)
    let lookup = |name: &str| {
        scenes
            .entity_named(player, name)
            .filter(|&entity| entity != Entity::PLACEHOLDER)
    };
    let here = Find {
        lookup: &lookup,
        outer: None,
    };
    for (number, &entity) in player.entities.iter().enumerate() {
        let Some((own, marker)) = object(world, entity) else {
            continue;
        };
        if marker {
            let Some(all) = own else { continue };
            // The marker's properties that its prop also has go to the prop's root;
            // the rest are the marker's own.
            let mine;
            if let Some(inner) = world.get::<AnimationPlayer>(entity) {
                let root_has = inner
                    .entities
                    .first()
                    .and_then(|&first| object(world, first))
                    .and_then(|(properties, _)| properties);
                let (over, rest) = rules.split(root_has, all, true);
                mine = rest;
                settle(settling, entity, inner, Some((&over, &lookup)), commands);
            } else {
                mine = all.clone();
            }
            let entity = &mut commands.entity(entity);
            rules.apply(&mine, entity);
            rules.refer(&mine, &here, player.scene, entity);
            rules.build(&mine, &here, entity);
            continue;
        }
        // The root of a copy: its own properties, and over them what the marker set.
        let merged;
        let (properties, find) = match copy {
            Some((over, outer)) if number == 0 && !over.0.is_empty() => {
                let mut all = own.cloned().unwrap_or_default();
                for (name, value) in &over.0 {
                    match all.0.iter_mut().find(|(has, _)| has == name) {
                        Some(entry) => entry.1 = value.clone(),
                        None => all.0.push((name.clone(), value.clone())),
                    }
                }
                merged = all;
                // (Inserting them runs the property rules again, on the new values;
                // what only the old values made is taken off first.)
                if let Some(own) = own {
                    rules.withdraw(own, &merged, &mut commands.entity(entity));
                }
                commands.entity(entity).insert(merged.clone());
                let find = Find {
                    lookup: &lookup,
                    outer: Some((over, outer)),
                };
                (&merged, find)
            }
            _ => match own {
                Some(own) => (
                    own,
                    Find {
                        lookup: &lookup,
                        outer: None,
                    },
                ),
                None => continue,
            },
        };
        let entity = &mut commands.entity(entity);
        rules.refer(properties, &find, player.scene, entity);
        rules.build(properties, &find, entity);
    }
    if let Some(&first) = player.entities.first() {
        commands.entity(root).insert(SceneReady(first));
    }
    // (Written when the commands above are carried out: an observer that reads the
    // whole world cannot write to it.)
    let ready = Ready {
        root,
        scene: player.scene,
    };
    commands.queue(move |world: &mut World| {
        world.write_message(ready);
    });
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

    use crate::fields::Field;
    use crate::kinds::{KindCommands, KindOf, Ready, SceneReady, UnknownKind};
    use crate::scene::{PropSpawn, Scenes};
    use bevy_ecs::message::Messages;
    use bevy_ecs::name::Name;
    use bevy_transform::components::Transform;

    #[derive(Component, Debug, PartialEq)]
    struct Lamp {
        brightness: f32,
        warm: bool,
    }

    #[derive(Component, Debug, PartialEq)]
    struct Guard {
        speed: f32,
        home: Option<Entity>,
        round: Vec<Entity>,
    }

    #[derive(Component, Debug, PartialEq)]
    struct Opens(Entity);

    #[derive(Component, Debug, PartialEq)]
    struct Visits(Vec<Entity>);

    /// The order kinds were built in, by the objects' `Tag` property.
    #[derive(Resource, Default)]
    struct Built(Vec<String>);

    const LAMP: &[Field] = &[
        Field::number("Brightness", 1.0),
        Field::switch("Warm", false),
    ];
    const GUARD: &[Field] = &[
        Field::number("Speed", 2.0),
        Field::object("Home"),
        Field::objects("Round"),
    ];

    fn text(text: &str) -> Value {
        Value::Text(String::from(text))
    }

    fn game() -> App {
        let mut app = App::new();
        app.init_resource::<Built>()
            .property::<Points>("Points")
            .property_object("Opens", Opens)
            .property_objects("Visits", Visits)
            .kind("Lamp", LAMP, |entity, fields| {
                let tag = String::from(fields.properties().text("Tag").unwrap_or("?"));
                entity.insert(Lamp {
                    brightness: fields.number("Brightness"),
                    warm: fields.switch("Warm"),
                });
                entity
                    .commands()
                    .queue(move |world: &mut World| world.resource_mut::<Built>().0.push(tag));
            })
            .kind("Guard", GUARD, |entity, fields| {
                entity.insert(Guard {
                    speed: fields.number("Speed"),
                    home: fields.entity("Home"),
                    round: fields.entities("Round"),
                });
            });
        app
    }

    /// The entity named `name` among the children of `parent` (any depth).
    fn named(world: &mut World, name: &str, under: Entity) -> Entity {
        let mut query = world.query::<(Entity, &Name, &ChildOf)>();
        let found: Vec<(Entity, Entity)> = query
            .iter(world)
            .filter(|(_, has, _)| has.as_str() == name)
            .map(|(entity, _, parent)| (entity, parent.parent()))
            .collect();
        for (entity, mut parent) in found {
            loop {
                if parent == under {
                    return entity;
                }
                match world.get::<ChildOf>(parent) {
                    Some(above) => parent = above.parent(),
                    None => break,
                }
            }
        }
        panic!("no {name}");
    }

    #[test]
    fn kinds_overrides_references_and_ready_in_order() {
        let mut app = game();
        app.property_default("Brightness", 3.0);
        let mut scenes = Scenes::default();
        // A lamp: the root has the kind and one value of its own; its glass is a part.
        let lamp = scenes.scene_for_test(
            &[
                (
                    "Lamp",
                    None,
                    &[
                        ("Kind", text("Lamp")),
                        ("Tag", text("prop")),
                        ("Points", Value::Number(5.0)),
                    ],
                ),
                ("Glass", Some(0), &[]),
            ],
            &[],
        );
        // A bare prop: its root has no properties at all.
        let post = scenes.scene_for_test(&[("Post", None, &[])], &[]);
        let yard = scenes.scene_for_test(
            &[
                (
                    "Gate",
                    None,
                    &[
                        ("Kind", text("Lamp")),
                        ("Tag", text("gate")),
                        ("Brightness", Value::Number(9.0)),
                    ],
                ),
                // A copy that changes nothing, and one that changes two values and
                // has a property of its own.
                ("Lamp.A", None, &[("PropSpawn", text("Lamp"))]),
                (
                    "Lamp.B",
                    None,
                    &[
                        ("PropSpawn", text("Lamp")),
                        ("Warm", Value::Number(1.0)),
                        ("Points", Value::Number(50.0)),
                        ("Tag", text("copy")),
                        ("Opens", text("Gate")),
                    ],
                ),
                (
                    "Guard",
                    Some(0),
                    &[
                        ("Kind", text("Guard")),
                        ("Home", text("Gate")),
                        ("Round", text("Lamp.A, Nowhere, Lamp.B")),
                        ("Visits", text("Lamp.B,Gate")),
                    ],
                ),
                ("Ghost", None, &[("Kind", text("Gost"))]),
                // A copy of a prop without properties, whose marker says a kind: the
                // marker's own.
                (
                    "Post.A",
                    None,
                    &[
                        ("PropSpawn", text("Post")),
                        ("Kind", text("Lamp")),
                        ("Tag", text("post")),
                    ],
                ),
            ],
            &[(1, lamp), (2, lamp), (5, post)],
        );
        let world = app.world_mut();
        let root = scenes.spawn(yard, &mut world.commands());
        world.insert_resource(scenes);
        world.flush();

        let gate = named(world, "Gate", root);
        let (a, b) = (named(world, "Lamp.A", root), named(world, "Lamp.B", root));
        let (lamp_a, lamp_b) = (named(world, "Lamp", a), named(world, "Lamp", b));
        // The level's own lamp: its own value. The first copy: the game-wide value,
        // since neither it nor the prop sets one. The second: what its marker set.
        assert_eq!(
            world.get::<Lamp>(gate),
            Some(&Lamp {
                brightness: 9.0,
                warm: false
            })
        );
        assert_eq!(
            world.get::<Lamp>(lamp_a),
            Some(&Lamp {
                brightness: 3.0,
                warm: false
            })
        );
        assert_eq!(
            world.get::<Lamp>(lamp_b),
            Some(&Lamp {
                brightness: 3.0,
                warm: true
            })
        );
        assert_eq!(world.get::<KindOf>(lamp_b), Some(&KindOf("Lamp")));
        // A property rule follows the copy's value, on the prop's root and not on the
        // marker; the marker's own reference stays the marker's.
        assert_eq!(world.get::<Points>(lamp_a), Some(&Points(5)));
        assert_eq!(world.get::<Points>(lamp_b), Some(&Points(50)));
        assert!(world.get::<Points>(b).is_none() && world.get::<Lamp>(b).is_none());
        assert_eq!(world.get::<Opens>(b), Some(&Opens(gate)));
        assert!(world.get::<Opens>(lamp_b).is_none());
        assert_eq!(
            world.get::<Properties>(lamp_b).unwrap().number("Points"),
            Some(50.0)
        );
        assert_eq!(
            world.get::<Properties>(lamp_b).unwrap().text("Tag"),
            Some("copy")
        );
        assert!(
            world
                .get::<Properties>(lamp_b)
                .unwrap()
                .get("Opens")
                .is_none()
        );
        assert!(world.get::<PropSpawn>(b).is_some());
        // References: found by name in the scene, the missing one left out.
        let guard = named(world, "Guard", root);
        assert_eq!(
            world.get::<Guard>(guard),
            Some(&Guard {
                speed: 2.0,
                home: Some(gate),
                round: alloc::vec![a, b]
            })
        );
        assert_eq!(
            world.get::<Visits>(guard),
            Some(&Visits(alloc::vec![b, gate]))
        );
        // An unknown kind is marked; a marker of a prop without that property is the
        // kind itself.
        let ghost = named(world, "Ghost", root);
        assert_eq!(
            world.get::<UnknownKind>(ghost),
            Some(&UnknownKind(String::from("Gost")))
        );
        assert!(world.get::<KindOf>(ghost).is_none());
        let post = named(world, "Post.A", root);
        assert_eq!(
            world.get::<Lamp>(post),
            Some(&Lamp {
                brightness: 3.0,
                warm: false
            })
        );
        // Built in file order, each copy when its marker is reached.
        assert_eq!(
            world.resource::<Built>().0,
            ["gate", "prop", "copy", "post"]
        );
        // Ready: every copy before the level.
        let ready: Vec<Entity> = world
            .resource_mut::<Messages<Ready>>()
            .drain()
            .map(|ready| ready.root)
            .collect();
        assert_eq!(ready, [a, b, post, root]);
        assert!(world.get::<SceneReady>(root).is_some() && world.get::<SceneReady>(a).is_some());
        // The player given again (another animation) is no new scene.
        let again = world
            .get::<crate::AnimationPlayer>(root)
            .unwrap()
            .clone_for_another_animation();
        world.entity_mut(root).insert(again);
        world.flush();
        assert_eq!(world.resource::<Messages<Ready>>().len(), 0);
        assert_eq!(world.resource::<Built>().0.len(), 4);
    }

    /// A rule that makes nothing of a negative number.
    #[derive(Component, Debug, PartialEq)]
    struct Worth(u32);

    impl FromProperty for Worth {
        fn from_property(value: &Value, _: &Properties) -> Option<Self> {
            let worth = value.number()?;
            (worth >= 0.0).then_some(Worth(worth as u32))
        }
    }

    /// A game with property rules and no kinds: copies are settled and `Ready` is
    /// sent all the same, and a `Kind` property is one more property.
    #[test]
    fn rules_without_kinds_settle_copies_and_send_ready() {
        let mut app = App::new();
        app.property::<Points>("Points").property::<Worth>("Worth");
        let mut scenes = Scenes::default();
        let coin = scenes.scene_for_test(
            &[(
                "Coin",
                None,
                &[
                    ("Points", Value::Number(1.0)),
                    ("Worth", Value::Number(5.0)),
                    ("Kind", text("Coin")),
                ],
            )],
            &[],
        );
        let yard = scenes.scene_for_test(
            &[
                (
                    "Coin.A",
                    None,
                    &[
                        ("PropSpawn", text("Coin")),
                        ("Points", Value::Number(9.0)),
                        ("Worth", Value::Number(-1.0)),
                    ],
                ),
                ("Sign", None, &[("Kind", text("Sign"))]),
            ],
            &[(0, coin)],
        );
        let world = app.world_mut();
        let root = scenes.spawn(yard, &mut world.commands());
        world.insert_resource(scenes);
        world.flush();
        let marker = named(world, "Coin.A", root);
        let coin = named(world, "Coin", marker);
        assert_eq!(world.get::<Points>(coin), Some(&Points(9)));
        assert_eq!(world.get::<Worth>(coin), None);
        assert!(world.get::<Points>(marker).is_none());
        let sign = named(world, "Sign", root);
        assert!(world.get::<UnknownKind>(sign).is_none() && world.get::<KindOf>(sign).is_none());
        assert!(world.get::<UnknownKind>(coin).is_none());
        let ready: Vec<Entity> = world
            .resource_mut::<Messages<Ready>>()
            .drain()
            .map(|ready| ready.root)
            .collect();
        assert_eq!(ready, [marker, root]);
        assert!(world.get::<SceneReady>(root).is_some());
        // A disabled object is passed over, as a query would pass it over.
        let hidden = world
            .spawn((
                bevy_ecs::entity_disabling::Disabled,
                properties(&[("Points", Value::Number(3.0))]),
            ))
            .id();
        world.flush();
        assert!(world.get::<Points>(hidden).is_none());
    }

    #[test]
    fn a_copy_whose_value_makes_nothing_loses_the_component() {
        let mut app = game();
        app.property::<Worth>("Worth");
        let mut scenes = Scenes::default();
        let coin = scenes.scene_for_test(
            &[(
                "Coin",
                None,
                &[
                    ("Worth", Value::Number(5.0)),
                    ("Points", Value::Number(1.0)),
                ],
            )],
            &[],
        );
        let yard = scenes.scene_for_test(
            &[
                ("Coin.A", None, &[("PropSpawn", text("Coin"))]),
                (
                    "Coin.B",
                    None,
                    &[("PropSpawn", text("Coin")), ("Worth", Value::Number(-1.0))],
                ),
                (
                    "Coin.C",
                    None,
                    &[("PropSpawn", text("Coin")), ("Worth", Value::Number(9.0))],
                ),
            ],
            &[(0, coin), (1, coin), (2, coin)],
        );
        let world = app.world_mut();
        let root = scenes.spawn(yard, &mut world.commands());
        world.insert_resource(scenes);
        world.flush();
        let coin_of = |world: &mut World, marker: &str| {
            let marker = named(world, marker, root);
            named(world, "Coin", marker)
        };
        let (a, b, c) = (
            coin_of(world, "Coin.A"),
            coin_of(world, "Coin.B"),
            coin_of(world, "Coin.C"),
        );
        assert_eq!(world.get::<Worth>(a), Some(&Worth(5)));
        // The copy's value makes nothing: what the prop's own value made is gone, and
        // the components of its other properties stay.
        assert_eq!(world.get::<Worth>(b), None);
        assert_eq!(world.get::<Points>(b), Some(&Points(1)));
        assert_eq!(world.get::<Worth>(c), Some(&Worth(9)));
    }

    #[test]
    fn a_scene_under_an_entity_with_properties_is_its_copy() {
        let mut app = game();
        let mut scenes = Scenes::default();
        let lamp = scenes.scene_for_test(
            &[(
                "Lamp",
                None,
                &[("Kind", text("Lamp")), ("Points", Value::Number(5.0))],
            )],
            &[],
        );
        let world = app.world_mut();
        // By hand: an entity with the values this copy sets, and the prop under it.
        let holder = world
            .spawn((
                Transform::IDENTITY,
                Properties::default()
                    .with("Brightness", 7.0)
                    .with("Points", 70.0)
                    .with("Kind", "Guard")
                    .with("Speed", 4.0),
            ))
            .id();
        // Streamed: the marker is there first, the prop comes under a child of it.
        let marker = world
            .spawn((
                Transform::IDENTITY,
                PropSpawn {
                    prop: String::from("Lamp"),
                },
                Properties::default()
                    .with("PropSpawn", "Lamp")
                    .with("Warm", true),
            ))
            .id();
        let child = world.spawn((Transform::IDENTITY, ChildOf(marker))).id();
        scenes.spawn_under(lamp, holder, &mut world.commands());
        scenes.spawn_under(lamp, child, &mut world.commands());
        world.insert_resource(scenes);
        world.flush();
        let under_holder = named(world, "Lamp", holder);
        assert_eq!(
            world.get::<Lamp>(under_holder),
            Some(&Lamp {
                brightness: 7.0,
                warm: false
            })
        );
        assert_eq!(world.get::<Points>(under_holder), Some(&Points(70)));
        // The holder's kind is its own: the prop's root stays a lamp.
        assert_eq!(world.get::<KindOf>(under_holder), Some(&KindOf("Lamp")));
        assert!(world.get::<Guard>(under_holder).is_none());
        assert_eq!(world.get::<Points>(holder), Some(&Points(70)));
        let streamed = named(world, "Lamp", child);
        assert_eq!(
            world.get::<Lamp>(streamed),
            Some(&Lamp {
                brightness: 1.0,
                warm: true
            })
        );
        let ready: Vec<Entity> = world
            .resource_mut::<Messages<Ready>>()
            .drain()
            .map(|ready| ready.root)
            .collect();
        assert_eq!(ready, [holder, child]);
    }

    #[test]
    fn one_object_of_a_scene_spawned_by_itself_is_settled() {
        let mut app = game();
        let mut scenes = Scenes::default();
        // A tile: two top-level objects, each a piece spawned by distance.
        let tile = scenes.scene_for_test(
            &[
                (
                    "Hut",
                    None,
                    &[("Kind", text("Guard")), ("Home", text("Well"))],
                ),
                (
                    "Well",
                    None,
                    &[("Kind", text("Lamp")), ("Brightness", Value::Number(2.0))],
                ),
                (
                    "Bucket",
                    Some(1),
                    &[("Kind", text("Guard")), ("Home", text("Well"))],
                ),
            ],
            &[],
        );
        let world = app.world_mut();
        let (first, second) = (
            world.spawn(Transform::IDENTITY).id(),
            world.spawn(Transform::IDENTITY).id(),
        );
        scenes.spawn_part(tile, first, &mut world.commands(), Some(0), Some(&[]));
        scenes.spawn_part(tile, second, &mut world.commands(), Some(1), Some(&[]));
        world.insert_resource(scenes);
        world.flush();
        // Each piece's objects have their kinds; a name is found within the piece, and
        // an object of another piece is not there to be found.
        let hut = named(world, "Hut", first);
        assert_eq!(world.get::<Guard>(hut).map(|guard| guard.home), Some(None));
        let well = named(world, "Well", second);
        assert_eq!(
            world.get::<Lamp>(well).map(|lamp| lamp.brightness),
            Some(2.0)
        );
        let bucket = named(world, "Bucket", second);
        assert_eq!(
            world.get::<Guard>(bucket).map(|guard| guard.home),
            Some(Some(well))
        );
        let ready: Vec<Entity> = world
            .resource_mut::<Messages<Ready>>()
            .drain()
            .map(|ready| ready.root)
            .collect();
        assert_eq!(ready, [first, second]);
    }

    #[test]
    fn a_kind_made_by_hand() {
        let mut app = game();
        let world = app.world_mut();
        let made = world.commands().spawn_kind(
            "Lamp",
            bevy_transform::components::Transform::IDENTITY,
            Properties::default().with("Warm", true).with("Points", 4.0),
        );
        let wrong = world.commands().spawn_kind(
            "Lantern",
            bevy_transform::components::Transform::IDENTITY,
            Properties::default(),
        );
        world.flush();
        assert_eq!(
            world.get::<Lamp>(made),
            Some(&Lamp {
                brightness: 1.0,
                warm: true
            })
        );
        assert_eq!(world.get::<KindOf>(made), Some(&KindOf("Lamp")));
        assert_eq!(world.get::<Points>(made), Some(&Points(4)));
        assert_eq!(
            world.get::<UnknownKind>(wrong),
            Some(&UnknownKind(String::from("Lantern")))
        );
        let rules = world.resource::<PropertyComponents>();
        assert_eq!(rules.kinds().collect::<Vec<_>>(), ["Lamp", "Guard"]);
        assert_eq!(rules.kind_property(), "Kind");
    }

    #[derive(Component, Debug, PartialEq)]
    struct Door {
        open: bool,
    }

    #[derive(Resource)]
    struct DoorsAdded;

    impl crate::kinds::Kind for Door {
        const NAME: &'static str = "Door";
        const FIELDS: &'static [Field] = &[Field::switch("Open", true)];

        fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
            entity.insert(Glows);
            Door {
                open: fields.switch("Open"),
            }
        }

        fn systems(app: &mut App) {
            app.insert_resource(DoorsAdded);
        }
    }

    #[test]
    fn a_kind_that_is_a_type() {
        let mut app = App::new();
        app.add_kind::<Door>();
        let world = app.world_mut();
        assert!(world.contains_resource::<DoorsAdded>());
        let door = world.commands().spawn_kind(
            "Door",
            bevy_transform::components::Transform::IDENTITY,
            Properties::default(),
        );
        let shut = world.commands().spawn_kind(
            "Door",
            bevy_transform::components::Transform::IDENTITY,
            Properties::default().with("Open", false),
        );
        world.flush();
        assert_eq!(world.get::<Door>(door), Some(&Door { open: true }));
        assert_eq!(world.get::<Door>(shut), Some(&Door { open: false }));
        assert!(world.get::<Glows>(door).is_some());
        assert_eq!(world.get::<KindOf>(door), Some(&KindOf("Door")));
    }

    #[test]
    fn the_kind_property_can_have_another_name() {
        let mut app = game();
        app.kind_property("Type");
        let world = app.world_mut();
        let mut scenes = Scenes::default();
        let scene = scenes.scene_for_test(
            &[
                ("A", None, &[("Type", text("Lamp"))]),
                ("B", None, &[("Kind", text("Lamp"))]),
            ],
            &[],
        );
        let root = scenes.spawn(scene, &mut world.commands());
        world.insert_resource(scenes);
        world.flush();
        let (a, b) = (named(world, "A", root), named(world, "B", root));
        assert!(world.get::<Lamp>(a).is_some() && world.get::<Lamp>(b).is_none());
    }

    #[derive(Component, Debug, PartialEq)]
    struct Guards {
        whom: Entity,
        how_near: f32,
        scene: SceneId,
    }

    impl FromScene for Guards {
        fn from_scene(
            value: &Value,
            all: &Properties,
            scene: &InScene,
            entity: &mut EntityCommands,
        ) {
            if let Some(whom) = scene.named(value) {
                entity.insert(Guards {
                    whom,
                    how_near: all.number("HowNear").unwrap_or(3.0),
                    scene: scene.id(),
                });
            }
        }
    }

    #[test]
    fn a_rule_that_waits_for_the_scene_finds_objects_spawned_after_its_own() {
        let mut app = game();
        let before = app.world().resource::<PropertyComponents>().len();
        app.property_in_scene::<Guards>("Guards");
        assert_eq!(
            app.world().resource::<PropertyComponents>().len(),
            before + 1
        );
        let mut scenes = Scenes::default();
        // The dog is before the gate in the file, and the cat names nobody there is.
        let yard = scenes.scene_for_test(
            &[
                (
                    "Dog",
                    None,
                    &[("Guards", text("Gate")), ("HowNear", Value::Number(5.0))],
                ),
                ("Cat", None, &[("Guards", text("Moon"))]),
                ("Gate", None, &[]),
            ],
            &[],
        );
        let world = app.world_mut();
        let root = world.spawn(Transform::IDENTITY).id();
        scenes.spawn_under(yard, root, &mut world.commands());
        world.insert_resource(scenes);
        world.flush();
        let (dog, cat, gate) = (
            named(world, "Dog", root),
            named(world, "Cat", root),
            named(world, "Gate", root),
        );
        assert_eq!(
            world.get::<Guards>(dog),
            Some(&Guards {
                whom: gate,
                how_near: 5.0,
                scene: yard
            })
        );
        assert!(world.get::<Guards>(cat).is_none());
    }
}
