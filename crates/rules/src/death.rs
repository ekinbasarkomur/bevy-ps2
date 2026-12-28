//! What a death looks and sounds like, and the clean-up after it.
//!
//! Not the engine: rules from the example library `rules`. Depend on the crate or copy
//! this file into your game. Each is a component and a system of a dozen lines that
//! reads [`Died`], the message [`Health`](crate::Health) sends: the pattern for any
//! answer to a death that a game wants as a component.
//!
//! - [`SoundOnDeath`]: plays a sound;
//! - [`BurstOnDeath`]: throws particles from where the dead stand;
//! - [`DespawnOnDeath`]: the entity is gone a while after it died.
//!
//! Each has a plugin of its own ([`SoundOnDeathPlugin`], [`BurstOnDeathPlugin`],
//! [`DespawnOnDeathPlugin`]). They run in [`RuleSet::React`] and, for the despawn,
//! [`RuleSet::CleanUp`] after it: a death of one frame is answered in the next, and an
//! entity that goes at once has still sounded and burst.
use crate::{Died, RuleSet};
use alloc::string::String;
use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Vec3;
use bevy_ps2::{
    Asset, Audio, Cue, Emitter, Field, FromProperty, FromScene, InScene, Properties, PropertyApp,
    Rng, Unit, Value, burst_at,
};
use bevy_time::Time;
use bevy_transform::components::GlobalTransform;

/// Half a millisecond: a wait of half a second at 60 frames a second is over after 30
/// frames, not 31 because the last bit of thirty additions fell the other way.
pub(crate) const SLACK: f32 = 0.0005;

/// Plays a sound when the entity's [`Health`](crate::Health) reaches zero ([`Died`]).
///
/// ```ignore
/// commands.entity(enemy).insert((SoundOnDeath::new(sounds.groan), DespawnOnDeath::after(0.5)));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SoundOnDeath {
    pub cue: Cue,
    /// Whose death, when not this entity's own.
    pub of: Option<Entity>,
    /// How many times it has played.
    pub played: u32,
}

impl SoundOnDeath {
    /// This sound when the entity dies.
    pub fn new(cue: impl Into<Cue>) -> SoundOnDeath {
        SoundOnDeath {
            cue: cue.into(),
            of: None,
            played: 0,
        }
    }

    /// The same, for the death of `entity`.
    pub const fn of(mut self, entity: Entity) -> SoundOnDeath {
        self.of = Some(entity);
        self
    }
}

/// Adds [`sound_on_death`] in [`RuleSet::React`].
pub struct SoundOnDeathPlugin;

impl Plugin for SoundOnDeathPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::order(app);
        app.add_message::<Died>()
            .add_systems(PostUpdate, sound_on_death.in_set(RuleSet::React));
    }
}

/// Plays the sound of every [`SoundOnDeath`] whose entity has died.
pub fn sound_on_death(
    mut deaths: MessageReader<Died>,
    mut sounds: Query<(Entity, &mut SoundOnDeath)>,
    mut audio: ResMut<Audio>,
    mut chance: Local<Rng>,
) {
    for died in deaths.read() {
        for (entity, mut sound) in &mut sounds {
            if sound.of.unwrap_or(entity) == died.entity
                && sound.cue.play(&mut audio, &mut chance).is_some()
            {
                sound.played += 1;
            }
        }
    }
}

/// Throws particles when the entity's [`Health`](crate::Health) reaches zero
/// ([`Died`]): from where the entity is, moved by `offset`, as the emitter's settings
/// say (upright). `effect` is an entity with an [`Emitter`], shared by everything that
/// bursts the same way.
///
/// ```ignore
/// commands.entity(enemy).insert((
///     BurstOnDeath::new(smoke, 24).with_offset(Vec3::Y * 0.8),
///     DespawnOnDeath::after(0.3),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct BurstOnDeath {
    /// The entity with the [`Emitter`].
    pub effect: Entity,
    pub count: u32,
    /// From the entity's place to where the burst starts, in the world's directions.
    pub offset: Vec3,
    /// Whose death, when not this entity's own.
    pub of: Option<Entity>,
    /// How many bursts it has started.
    pub bursts: u32,
}

impl BurstOnDeath {
    /// `count` particles of `effect` when the entity dies.
    pub const fn new(effect: Entity, count: u32) -> BurstOnDeath {
        BurstOnDeath {
            effect,
            count,
            offset: Vec3::ZERO,
            of: None,
            bursts: 0,
        }
    }

    /// The same, starting this far from the entity's place.
    pub const fn with_offset(mut self, offset: Vec3) -> BurstOnDeath {
        self.offset = offset;
        self
    }

    /// The same, for the death of `entity`.
    pub const fn of(mut self, entity: Entity) -> BurstOnDeath {
        self.of = Some(entity);
        self
    }
}

/// Adds [`burst_on_death`] in [`RuleSet::React`].
pub struct BurstOnDeathPlugin;

impl Plugin for BurstOnDeathPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::order(app);
        app.add_message::<Died>()
            .add_systems(PostUpdate, burst_on_death.in_set(RuleSet::React));
    }
}

/// Starts the burst of every [`BurstOnDeath`] whose entity has died.
pub fn burst_on_death(
    mut deaths: MessageReader<Died>,
    mut bursts: Query<(Entity, &mut BurstOnDeath)>,
    places: Query<&GlobalTransform>,
    mut emitters: Query<&mut Emitter>,
) {
    for died in deaths.read() {
        for (entity, mut burst) in &mut bursts {
            let ours = burst.of.unwrap_or(entity);
            if ours != died.entity {
                continue;
            }
            let (Ok(place), Ok(mut emitter)) = (places.get(ours), emitters.get_mut(burst.effect))
            else {
                continue;
            };
            let point = place.translation() + burst.offset;
            burst_at(&mut emitter, burst.count, point, None);
            burst.bursts += 1;
        }
    }
}

/// Despawns the entity (with its children) `after` seconds after its
/// [`Health`](crate::Health) reached zero ([`Died`]). Nothing removes what dies by
/// itself; this is the usual answer for an enemy, a crate, a pot.
///
/// With 0 it is gone in the frame its other reactions answer the death, after them:
/// a [`SoundOnDeath`] and a [`BurstOnDeath`] on it still happen.
///
/// ```ignore
/// commands.spawn((Health::new(30.0), Collider::sphere(0.5), DespawnOnDeath::after(0.5), Transform::IDENTITY));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DespawnOnDeath {
    /// Seconds from the death to the despawn.
    pub after: f32,
    /// Whose death, when not this entity's own: a health bar that goes with its
    /// owner.
    pub of: Option<Entity>,
    /// The seconds left, once it has died.
    left: Option<f32>,
}

impl DespawnOnDeath {
    /// Gone `seconds` after it died.
    pub const fn after(seconds: f32) -> DespawnOnDeath {
        DespawnOnDeath {
            after: seconds,
            of: None,
            left: None,
        }
    }

    /// The same, after the death of `entity`.
    pub const fn of(mut self, entity: Entity) -> DespawnOnDeath {
        self.of = Some(entity);
        self
    }

    /// The seconds left until it is despawned; `None` while it lives.
    pub fn remaining(&self) -> Option<f32> {
        self.left
    }
}

/// Adds [`despawn_on_death`] in [`RuleSet::CleanUp`].
pub struct DespawnOnDeathPlugin;

impl Plugin for DespawnOnDeathPlugin {
    #[inline]
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        crate::order(app);
        app.add_message::<Died>()
            .add_systems(PostUpdate, despawn_on_death.in_set(RuleSet::CleanUp));
    }
}

/// Counts down the waits that have begun and despawns those that are over, then
/// starts the wait of every [`DespawnOnDeath`] whose entity has died.
pub fn despawn_on_death(
    time: Res<Time>,
    mut deaths: MessageReader<Died>,
    mut waits: Query<(Entity, &mut DespawnOnDeath)>,
    mut commands: Commands,
) {
    let seconds = time.delta_secs();
    for (entity, mut wait) in &mut waits {
        let Some(left) = wait.left else {
            continue;
        };
        if left - seconds <= SLACK {
            commands.entity(entity).try_despawn();
        } else {
            wait.left = Some(left - seconds);
        }
    }
    for died in deaths.read() {
        for (entity, mut wait) in &mut waits {
            if wait.of.unwrap_or(entity) != died.entity || wait.left.is_some() {
                continue;
            }
            wait.left = Some(wait.after);
            if wait.after <= SLACK {
                commands.entity(entity).try_despawn();
            }
        }
    }
}

/// `app.property::<DespawnOnDeath>("DespawnOnDeath")`: the property's number is the
/// seconds between dying and going.
impl FromProperty for DespawnOnDeath {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(DespawnOnDeath::after(value.number()?))
    }
}

/// `app.property_in_scene::<SoundOnDeath>("SoundOnDeath")`: the property names a sound
/// file of the game's assets (`sounds/hit` is `sounds/hit.wav`), played when the
/// object dies; `DeathSoundVolume` beside it is how loud (0 to 255, full unless set).
///
/// The file is found with [`Cue::named`], the way the engine's own sound properties
/// find theirs: loaded once, however many objects name it.
impl FromScene for SoundOnDeath {
    fn from_scene(value: &Value, all: &Properties, _: &InScene, entity: &mut EntityCommands) {
        let Some(name) = value.text().filter(|name| !name.is_empty()) else {
            return;
        };
        let name = String::from(name);
        let volume = all
            .number("DeathSoundVolume")
            .map_or(255.0, |volume| volume.clamp(0.0, 255.0));
        entity.queue(move |mut entity: EntityWorldMut| {
            if let Some(sound) = entity.world_scope(|world| Cue::named(world, &name)) {
                entity.insert(SoundOnDeath::new(Cue::new(sound).with_volume(volume as u8)));
            }
        });
    }
}

/// `app.property_in_scene::<BurstOnDeath>("BurstOnDeath")`: the property names the
/// object with the [`Emitter`] (an object of the same scene), and `DeathBurstCount`
/// beside it how many particles the death throws (8 unless set).
impl FromScene for BurstOnDeath {
    fn from_scene(value: &Value, all: &Properties, scene: &InScene, entity: &mut EntityCommands) {
        if let Some(effect) = scene.named(value) {
            let count = all
                .number("DeathBurstCount")
                .map_or(8, |count| count.max(0.0) as u32);
            entity.insert(BurstOnDeath::new(effect, count));
        }
    }
}

/// Registers the Blender properties of all three and describes them for the tools.
pub fn properties(app: &mut App) {
    despawn_properties(app);
    sound_properties(app);
    burst_properties(app);
}

/// `DespawnOnDeath` alone: for a game that sets only this one in its levels (a
/// property's rule is code in the program, like the component's).
pub fn despawn_properties(app: &mut App) {
    app.property::<DespawnOnDeath>("DespawnOnDeath").describe(
        Field::number("DespawnOnDeath", 0.0)
            .range(0.0, 1.0e6)
            .unit(Unit::Seconds)
            .group("Rules")
            .on("an object with Health")
            .about("The object is removed that long after it died."),
    );
}

/// `SoundOnDeath` and `DeathSoundVolume`.
pub fn sound_properties(app: &mut App) {
    app.property_in_scene::<SoundOnDeath>("SoundOnDeath")
        .describe(
            Field::asset("SoundOnDeath", Asset::Sound, "")
                .group("Rules")
                .on("an object with Health")
                .about("A sound played when the object dies."),
        )
        .describe(
            Field::whole("DeathSoundVolume", 255)
                .range(0.0, 255.0)
                .group("Rules")
                .companion_of("SoundOnDeath")
                .about("How loud the death's sound is."),
        );
}

/// `BurstOnDeath` and `DeathBurstCount`.
pub fn burst_properties(app: &mut App) {
    app.property_in_scene::<BurstOnDeath>("BurstOnDeath")
        .describe(
            Field::object("BurstOnDeath")
                .group("Rules")
                .on("an object with Health")
                .about("The object with the particle emitter that bursts when this one dies."),
        )
        .describe(
            Field::whole("DeathBurstCount", 8)
                .range(0.0, 1000.0)
                .group("Rules")
                .companion_of("BurstOnDeath")
                .about("How many particles the death throws."),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{app, frame, hit, send};
    use crate::{Health, HealthPlugin};
    use bevy_ps2::{Damage, Sound, SoundId, Spread};
    use bevy_transform::components::Transform;

    const FRAME: f32 = 1.0 / 60.0;

    fn with_sound() -> (App, SoundId) {
        let mut app = app();
        let mut audio = Audio::default();
        let sound = audio.add(Sound::tone(440, 500, 200));
        app.insert_resource(audio);
        app.add_plugins((HealthPlugin, SoundOnDeathPlugin, DespawnOnDeathPlugin));
        (app, sound)
    }

    #[test]
    fn a_death_sounds_once_and_the_dead_go_when_their_time_is_up() {
        let (mut app, sound) = with_sound();
        let world = app.world_mut();
        let slow = world
            .spawn((
                Health::new(5.0),
                SoundOnDeath::new(sound),
                DespawnOnDeath::after(0.1),
            ))
            .id();
        let quick = world
            .spawn((
                Health::new(5.0),
                SoundOnDeath::new(sound),
                DespawnOnDeath::after(0.0),
            ))
            .id();
        let bar = world.spawn(DespawnOnDeath::after(0.0).of(slow)).id();
        let bystander = world
            .spawn((Health::new(5.0), DespawnOnDeath::after(0.0)))
            .id();
        send(&mut app, hit(slow, slow, Damage::new(9.0)));
        send(&mut app, hit(quick, quick, Damage::new(9.0)));
        // The frame of the hits: health takes them at its end. Nobody has reacted yet.
        frame(&mut app, FRAME);
        let world = app.world();
        assert!(world.get::<Health>(quick).is_some_and(Health::is_dead));
        assert_eq!(world.resource::<Audio>().playing(), 0);
        // The frame after: both sound; the quick one and the bar are gone.
        frame(&mut app, FRAME);
        let world = app.world();
        assert_eq!(world.resource::<Audio>().playing(), 2);
        assert_eq!(world.get::<SoundOnDeath>(slow).map(|s| s.played), Some(1));
        assert!(world.get_entity(quick).is_err() && world.get_entity(bar).is_err());
        // The slow one: six frames of a sixtieth are a tenth of a second.
        for _ in 0..5 {
            frame(&mut app, FRAME);
            assert!(app.world().get_entity(slow).is_ok());
        }
        frame(&mut app, FRAME);
        let world = app.world();
        assert!(world.get_entity(slow).is_err());
        assert!(world.get_entity(bystander).is_ok());
        assert_eq!(world.resource::<Audio>().playing(), 2);
    }

    #[test]
    fn a_death_bursts_where_the_dead_stand() {
        let mut app = app();
        app.add_plugins((HealthPlugin, DespawnOnDeathPlugin, BurstOnDeathPlugin));
        let world = app.world_mut();
        let mut sparks = Emitter::new_3d(32);
        sparks.rate = 0.0;
        sparks.velocity = Vec3::Y * 2.0;
        sparks.spread = Spread::None;
        let effect = world.spawn(sparks).id();
        let target = world
            .spawn((
                Health::new(1.0),
                BurstOnDeath::new(effect, 4).with_offset(Vec3::Y),
                DespawnOnDeath::after(0.0),
                Transform::from_xyz(5.0, 0.0, -2.0),
                GlobalTransform::from_xyz(5.0, 0.0, -2.0),
            ))
            .id();
        send(&mut app, hit(target, target, Damage::new(1.0)));
        frame(&mut app, FRAME);
        frame(&mut app, FRAME);
        let emitter = app.world().get::<Emitter>(effect).unwrap();
        assert_eq!(emitter.live(), 4);
        assert!((emitter.particles()[0].position - Vec3::new(5.0, 1.0, -2.0)).length() < 1.0e-4);
        // It burst although it was despawned in the same frame.
        assert!(app.world().get_entity(target).is_err());
    }

    #[test]
    fn a_blender_property_makes_a_clean_up() {
        let none = Properties::default();
        let gone = DespawnOnDeath::from_property(&Value::Number(0.5), &none);
        assert_eq!(gone, Some(DespawnOnDeath::after(0.5)));
        let text = Value::Text(String::from("soon"));
        assert!(DespawnOnDeath::from_property(&text, &none).is_none());
    }
}
