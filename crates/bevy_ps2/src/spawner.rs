//! Spawners: a place that makes objects of a kind over time, bots mostly.
//!
//! A *bot* is a character the game moves: a kind whose setup inserts
//! [`MoveIntent`](crate::MoveIntent) and the game's own brain beside it. A [`Spawner`]
//! makes them where it stands:
//!
//! ```ignore
//! commands.spawn((
//!     Spawner { count: 6, every: 2.0, max_alive: 3, radius: 4.0, ..Spawner::new("Guard") },
//!     Transform::from_xyz(10.0, 0.0, -4.0),
//! ));
//! ```
//!
//! or in Blender, on an empty: `Spawner` = `"Guard"` with `SpawnCount`, `SpawnEvery`,
//! `SpawnMaxAlive`, `SpawnScatter` and `SpawnRespawn` beside it, and
//! `app.property::<Spawner>("Spawner")` in the game. Whatever other properties the
//! spawner's object has are handed to each one it makes, as the values that one sets
//! itself: `Speed` = 3 on the spawner makes guards with that speed.
//!
//! What it makes is a sibling of the spawner (so it goes with the spawner's level),
//! stands at the spawner's place or within `radius` of it, and carries a
//! [`SpawnedBy`]. [`Spawned`] is sent for each one made and [`SpawnedGone`] when one
//! is despawned; [`Spawner::made`] and [`Spawner::gone`] count them. With `respawn`
//! off the dead stay dead: the spawner makes `count` in all and then rests.
//!
//! A spawner whose kind the game has not registered makes nothing: it gets an
//! [`UnknownKind`](crate::UnknownKind) with the name it asked for, one line is
//! printed, and it waits (if the kind is registered or the name corrected later, it
//! begins).
//!
//! One job, on the plugin's list from the first `Spawner` (see [`crate::jobs`]); a
//! game without one has none of this code (every function here is `#[inline]`, as in
//! `hits.rs`). Nothing is allocated in a frame in which nothing is made.
use crate::jobs;
use crate::kinds::{UnknownKind, build_kind};
use crate::level_ref::register_message;
use crate::properties::PropertyComponents;
use crate::scene::{Properties, Value};
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use bevy_transform::components::Transform;
use core::time::Duration;

/// The properties a spawner reads for itself, which what it makes does not get.
const OWN: [&str; 6] = [
    "Spawner",
    "SpawnCount",
    "SpawnEvery",
    "SpawnMaxAlive",
    "SpawnScatter",
    "SpawnRespawn",
];

/// Makes objects of a kind where it stands. See the [module](self).
#[derive(Component, Clone, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct Spawner {
    /// The kind it makes: a name registered with `app.add_kind` or `app.kind`.
    pub kind: String,
    /// How many it makes in all; 0: no end. With `respawn`, one that is gone does not
    /// count.
    pub count: u32,
    /// Seconds between two; 0: as fast as the other limits allow, one a frame.
    pub every: f32,
    /// How many may be alive at once; 0: no limit.
    pub max_alive: u32,
    /// They appear within this many metres of the spawner, on its level; 0: on it.
    pub radius: f32,
    /// Whether one that is gone is made again.
    pub respawn: bool,
    /// How many it has made so far.
    pub made: u32,
    /// How many of them are gone.
    pub gone: u32,
    /// Seconds since the last one was made.
    waited: f32,
    alive: Vec<Entity>,
}

impl Spawner {
    /// A spawner that makes one `kind`, at once, and no more.
    #[inline]
    pub fn new(kind: &str) -> Spawner {
        Spawner {
            kind: String::from(kind),
            count: 1,
            every: 0.0,
            max_alive: 0,
            radius: 0.0,
            respawn: false,
            made: 0,
            gone: 0,
            waited: f32::MAX,
            alive: Vec::new(),
        }
    }

    /// The ones it has made that are still there.
    #[inline]
    pub fn alive(&self) -> &[Entity] {
        &self.alive
    }

    /// Whether it will make no more: it has made its `count` and does not respawn.
    #[inline]
    pub fn finished(&self) -> bool {
        self.count != 0 && self.made - if self.respawn { self.gone } else { 0 } >= self.count
    }

    /// Where the next one stands, from the spawner's own place: on a ring that turns
    /// by the golden angle, so that they do not appear on top of each other.
    #[inline]
    fn offset(&self) -> Vec3 {
        if self.radius <= 0.0 {
            return Vec3::ZERO;
        }
        let angle = self.made as f32 * 2.399_963;
        let reach = self.radius * (0.4 + 0.6 * ((self.made % 5) as f32 / 4.0));
        Vec3::new(
            ps2_rt::float::cos(angle) * reach,
            0.0,
            ps2_rt::float::sin(angle) * reach,
        )
    }
}

/// `app.property::<Spawner>("Spawner")`: the property's text is the kind, and beside it
/// `SpawnCount` (1), `SpawnEvery` (0 s), `SpawnMaxAlive` (0: no limit), `SpawnScatter`
/// (0 m) and `SpawnRespawn` (off).
impl crate::FromProperty for Spawner {
    #[inline]
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let spawner = Spawner::new(value.text()?);
        let whole = |name: &str, otherwise: u32| {
            all.number(name)
                .map_or(otherwise, |number| number.max(0.0) as u32)
        };
        Some(Spawner {
            count: whole("SpawnCount", spawner.count),
            every: all.number("SpawnEvery").unwrap_or(spawner.every),
            max_alive: whole("SpawnMaxAlive", spawner.max_alive),
            radius: all.number("SpawnScatter").unwrap_or(spawner.radius),
            respawn: all.get("SpawnRespawn").is_some_and(Value::is_on),
            ..spawner
        })
    }
}

/// On what a [`Spawner`] made: the spawner's entity.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnedBy(pub Entity);

/// A [`Spawner`] has made one. Sent after the game's `Update`; the entity's kind is
/// built by then.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spawned {
    pub spawner: Entity,
    pub entity: Entity,
    /// Which one of the spawner's it is: 1 for the first.
    pub number: u32,
}

/// One that a [`Spawner`] made is gone (despawned). The entity is no longer there.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnedGone {
    pub spawner: Entity,
    pub entity: Entity,
}

#[inline]
fn enlist(mut world: DeferredWorld, _: HookContext) {
    register_message::<Spawned>(&mut world);
    register_message::<SpawnedGone>(&mut world);
    jobs::enlist::<Spawner>(&mut world, job);
}

/// What a spawner is about to make.
struct Order {
    entity: Entity,
    kind: String,
    properties: Properties,
}

type Spawning<'w, 's> = (
    Commands<'w, 's>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static mut Spawner,
            &'static Transform,
            Option<&'static ChildOf>,
            Option<&'static Properties>,
            Has<UnknownKind>,
        ),
    >,
    Query<'w, 's, (), With<SpawnedBy>>,
    Option<Res<'w, PropertyComponents>>,
    MessageWriter<'w, Spawned>,
    MessageWriter<'w, SpawnedGone>,
);

#[inline]
fn job(world: &mut World, state: &mut jobs::State, delta: Duration) {
    let mut orders = Vec::new();
    jobs::with::<Spawning>(
        world,
        state,
        |(mut commands, mut spawners, there, rules, mut spawned, mut gone)| {
            let kind_property = rules.as_ref().map_or("Kind", |rules| rules.kind_property());
            for (entity, mut spawner, place, parent, properties, idle) in &mut spawners {
                // A kind nobody registered: said once, and nothing is made.
                let known = rules
                    .as_ref()
                    .is_some_and(|rules| rules.kind_fields(&spawner.kind).is_some());
                if known == idle {
                    if idle {
                        commands.entity(entity).remove::<UnknownKind>();
                    } else {
                        ps2_rt::println!("Kind: there is no kind called '{}'", spawner.kind);
                        commands
                            .entity(entity)
                            .insert(UnknownKind(spawner.kind.clone()));
                    }
                }
                if !known {
                    continue;
                }
                // (Looked at without marking the spawner changed, in a frame in which
                // nothing happens to it.)
                if spawner.alive.iter().any(|&one| !there.contains(one)) {
                    let spawner = &mut *spawner;
                    spawner.alive.retain(|&one| {
                        let stays = there.contains(one);
                        if !stays {
                            spawner.gone += 1;
                            gone.write(SpawnedGone {
                                spawner: entity,
                                entity: one,
                            });
                        }
                        stays
                    });
                }
                if spawner.waited < spawner.every {
                    spawner.bypass_change_detection().waited += delta.as_secs_f32();
                }
                let room =
                    spawner.max_alive == 0 || (spawner.alive.len() as u32) < spawner.max_alive;
                if spawner.finished() || !room || spawner.waited < spawner.every {
                    continue;
                }
                let mut at = *place;
                at.translation += spawner.offset();
                let mut new = commands.spawn((at, SpawnedBy(entity)));
                if let Some(parent) = parent {
                    new.insert(ChildOf(parent.parent()));
                }
                let new = new.id();
                spawner.made += 1;
                spawner.waited = 0.0;
                spawner.alive.push(new);
                // What the spawner's object sets beside its own properties is what
                // each one it makes sets.
                let mut hands_on = Properties::default();
                for (name, value) in properties.map_or(&[][..], |properties| &properties.0) {
                    if !OWN.contains(&name.as_str()) && name != kind_property {
                        hands_on.0.push((name.clone(), value.clone()));
                    }
                }
                spawned.write(Spawned {
                    spawner: entity,
                    entity: new,
                    number: spawner.made,
                });
                orders.push(Order {
                    entity: new,
                    kind: spawner.kind.clone(),
                    properties: hands_on,
                });
            }
        },
    );
    for order in orders {
        build_kind(world, order.entity, &order.kind, order.properties);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::Field;
    use crate::kinds::{KindOf, UnknownKind};
    use crate::properties::PropertyApp;
    use bevy_app::App;
    use bevy_ecs::message::Messages;
    use bevy_time::Time;

    #[derive(Component, Debug, PartialEq)]
    struct Bot {
        speed: f32,
    }

    const BOT: &[Field] = &[Field::number("Speed", 2.0)];

    fn game() -> App {
        let mut app = App::new();
        app.insert_resource(jobs::Jobs::default())
            .insert_resource(Time::<()>::default())
            .property::<Spawner>("Spawner")
            .kind("Bot", BOT, |entity, fields| {
                entity.insert(Bot {
                    speed: fields.number("Speed"),
                });
            });
        app
    }

    /// One frame of `seconds`.
    fn frame(app: &mut App, seconds: f32) {
        let world = app.world_mut();
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
        jobs::run(world);
    }

    fn bots(app: &mut App) -> Vec<Entity> {
        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<Bot>>();
        query.iter(world).collect()
    }

    #[test]
    fn a_spawner_keeps_to_its_limits() {
        let mut app = game();
        app.world_mut().insert_resource(crate::Scenes::default());
        let level = app.world_mut().spawn(Transform::IDENTITY).id();
        let spawner = app
            .world_mut()
            .spawn((
                Spawner {
                    count: 4,
                    every: 1.0,
                    max_alive: 2,
                    radius: 3.0,
                    ..Spawner::new("Bot")
                },
                Transform::from_xyz(10.0, 0.0, 0.0),
                ChildOf(level),
                Properties::default()
                    .with("Speed", 5.0)
                    .with("SpawnCount", 4.0),
            ))
            .id();
        app.world_mut().flush();
        // The first at once, the second a second later, and then no more than two.
        frame(&mut app, 0.5);
        assert_eq!(bots(&mut app).len(), 1);
        frame(&mut app, 0.5);
        assert_eq!(bots(&mut app).len(), 1);
        frame(&mut app, 0.5);
        assert_eq!(bots(&mut app).len(), 2);
        for _ in 0..6 {
            frame(&mut app, 0.5);
        }
        let alive = bots(&mut app);
        assert_eq!(alive.len(), 2);
        let world = app.world_mut();
        // Each is of the kind, with the spawner's own values, beside the spawner and
        // within its radius, and knows who made it.
        for &bot in &alive {
            assert_eq!(world.get::<Bot>(bot), Some(&Bot { speed: 5.0 }));
            assert_eq!(world.get::<KindOf>(bot), Some(&KindOf("Bot")));
            assert_eq!(world.get::<SpawnedBy>(bot), Some(&SpawnedBy(spawner)));
            assert_eq!(world.get::<ChildOf>(bot).map(ChildOf::parent), Some(level));
            assert!(world.get::<Spawner>(bot).is_none());
            let from = world.get::<Transform>(bot).unwrap().translation - Vec3::new(10.0, 0.0, 0.0);
            assert!(from.length() <= 3.01 && from.length() > 0.5, "{from}");
        }
        assert_ne!(
            world.get::<Transform>(alive[0]).unwrap().translation,
            world.get::<Transform>(alive[1]).unwrap().translation
        );
        assert_eq!(world.resource::<Messages<Spawned>>().len(), 2);
        // One dies: it is told, and with `respawn` off only `count` are ever made.
        world.despawn(alive[0]);
        frame(&mut app, 0.5);
        assert_eq!(app.world().resource::<Messages<SpawnedGone>>().len(), 1);
        assert_eq!(bots(&mut app).len(), 2);
        let third = *bots(&mut app)
            .iter()
            .find(|bot| !alive.contains(bot))
            .unwrap();
        app.world_mut().despawn(third);
        app.world_mut().despawn(alive[1]);
        for _ in 0..8 {
            frame(&mut app, 0.5);
        }
        assert_eq!(bots(&mut app).len(), 1);
        let state = app.world().get::<Spawner>(spawner).unwrap();
        assert_eq!((state.made, state.gone, state.alive().len()), (4, 3, 1));
        assert!(state.finished());
    }

    #[test]
    fn respawning_and_blender_properties() {
        let mut app = game();
        let text = |text: &str| Value::Text(String::from(text));
        let spawner = app
            .world_mut()
            .spawn((
                Transform::IDENTITY,
                Properties(alloc::vec![
                    (String::from("Spawner"), text("Bot")),
                    (String::from("SpawnCount"), Value::Number(2.0)),
                    (String::from("SpawnMaxAlive"), Value::Number(2.0)),
                    (String::from("SpawnRespawn"), Value::Number(1.0)),
                ]),
            ))
            .id();
        app.world_mut().flush();
        let made = app.world().get::<Spawner>(spawner).unwrap().clone();
        assert_eq!(
            (made.kind.as_str(), made.count, made.max_alive),
            ("Bot", 2, 2)
        );
        assert!(made.respawn && made.every == 0.0 && made.radius == 0.0);
        frame(&mut app, 0.1);
        frame(&mut app, 0.1);
        frame(&mut app, 0.1);
        let alive = bots(&mut app);
        assert_eq!(alive.len(), 2);
        assert_eq!(app.world().get::<Bot>(alive[0]), Some(&Bot { speed: 2.0 }));
        // With `respawn`, one that is gone is made again.
        app.world_mut().despawn(alive[0]);
        frame(&mut app, 0.1);
        frame(&mut app, 0.1);
        assert_eq!(bots(&mut app).len(), 2);
        assert_eq!(app.world().get::<Spawner>(spawner).unwrap().made, 3);
    }

    #[test]
    fn a_spawner_of_an_unknown_kind_makes_nothing() {
        let mut app = game();
        let odd = app
            .world_mut()
            .spawn((Spawner::new("Ghost"), Transform::IDENTITY))
            .id();
        let entities = app.world().entities().len();
        for _ in 0..3 {
            frame(&mut app, 0.1);
        }
        // Marked on the spawner itself, nothing made, nothing told.
        let world = app.world_mut();
        assert_eq!(
            world.get::<UnknownKind>(odd),
            Some(&UnknownKind(String::from("Ghost")))
        );
        let state = world.get::<Spawner>(odd).unwrap();
        assert_eq!((state.made, state.alive().len()), (0, 0));
        assert!(!state.finished());
        assert_eq!(world.entities().len(), entities);
        assert_eq!(world.resource::<Messages<Spawned>>().len(), 0);
        // The name corrected: the mark goes and it begins.
        world.get_mut::<Spawner>(odd).unwrap().kind = String::from("Bot");
        frame(&mut app, 0.1);
        frame(&mut app, 0.1);
        assert!(app.world().get::<UnknownKind>(odd).is_none());
        assert_eq!(bots(&mut app).len(), 1);
    }
}
