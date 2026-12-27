//! Reactions: what a thing does when something happens to it, said with a component
//! instead of a system of the game.
//!
//! - a sound: [`SoundOnHit`], [`SoundOnDeath`], [`SoundOnEvent`] (a moment of an
//!   animation: a footstep, a swing), [`SoundOnEnter`] (something enters a trigger);
//! - particles: [`BurstOnHit`] (sparks at the point of the hit, thrown off the
//!   surface), [`BurstOnEvent`] (dust at a foot), [`BurstOnDeath`];
//! - [`FlashOnHit`]: its colour changes for a moment;
//! - [`KnockOnHit`]: it is pushed back by the hit's [`Damage::knock`](crate::Damage);
//! - clean-up: [`DespawnOnDeath`] (gone a while after it died) and
//!   [`DespawnWhenFinished`] (a one-shot sound, burst, sprite animation or delay that
//!   removes its entity when it is over).
//!
//! Each listens to a message the engine already sends ([`HitLanded`], [`Died`],
//! [`AnimationEvent`], [`OverlapStarted`]) and reacts for its own entity, or for
//! another one it names (`of`): so a thing can have several reactions of one kind, each
//! on a child entity of its own.
//!
//! The reactions run after the game's `Update`, before transforms are passed down, and
//! hear what was sent up to then: a hit of one frame is answered in the next, the same
//! frame a system of the game in `Update` would read it.
//!
//! Each kind has a job of its own, put on the list by its component's `on_add` hook: a
//! game has the code of the kinds it uses and of no other. None of them asks for
//! another feature's component (a [`SoundOnHit`] does not bring [`Health`] in): they
//! only read messages.
//!
//! Every function here is `#[inline]`: see the note at the top of `hits.rs`.
//!
//! `docs/hits.md` has the guide, in "Reactions".
//!
//! [`Health`]: crate::Health
use crate::Color;
use crate::animation::AnimationEvent;
use crate::audio::{Audio, SoundEmitter};
use crate::collide::OverlapStarted;
use crate::damage::{self, Died, HitLanded};
use crate::jobs::{self, State};
use crate::particles::Emitter;
use crate::random::Rng;
use crate::render::{Quad, Sprite};
use crate::render3d::Mesh3d;
use crate::scene::{Properties, Scenes, Value};
use crate::sheet::SpriteAnimation;
use crate::timers::Delay;
use alloc::borrow::Cow;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Quat, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use core::marker::PhantomData;
use core::time::Duration;
use ps2_audio::{Group, Playback, SoundId, Voice};

/// Half a millisecond: a wait of half a second at 60 frames a second is over after 30
/// frames, not 31 because the last bit of thirty additions fell the other way.
const SLACK: f32 = 0.0005;

/// A sound and how a reaction plays it.
///
/// ```ignore
/// let clang = Cue::new(sounds.clang).with_volume(200).with_pitch_spread(0.1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub sound: SoundId,
    /// How loud, 0..=255 (255 unless set).
    pub volume: u8,
    /// How far the pitch may differ from one playing to the next, as a share: 0.1 plays
    /// it anywhere from 10 % lower to 10 % higher, so that ten footsteps are not ten
    /// times the same sound. 0 (the default): always as recorded.
    pub pitch_spread: f32,
    /// The volume control it obeys ([`Group::Effects`] unless set).
    pub group: Group,
    /// When all voices are busy it may take the place of a sound whose priority is not
    /// higher (see [`Playback::priority`]). 0 unless set.
    pub priority: u8,
}

impl Cue {
    /// This sound at full volume, as recorded.
    pub const fn new(sound: SoundId) -> Cue {
        Cue {
            sound,
            volume: 255,
            pitch_spread: 0.0,
            group: Group::Effects,
            priority: 0,
        }
    }

    /// The same, this loud.
    pub const fn with_volume(mut self, volume: u8) -> Cue {
        self.volume = volume;
        self
    }

    /// The same, with a pitch that differs by up to this share each time.
    pub const fn with_pitch_spread(mut self, spread: f32) -> Cue {
        self.pitch_spread = spread;
        self
    }

    /// The same, obeying this volume control.
    pub const fn in_group(mut self, group: Group) -> Cue {
        self.group = group;
        self
    }

    /// The same, with this priority.
    pub const fn with_priority(mut self, priority: u8) -> Cue {
        self.priority = priority;
        self
    }

    /// The pitch of one playing, in thousandths (1000: as recorded), for a number
    /// `chance` between −1 and 1.
    pub fn pitch(&self, chance: f32) -> u32 {
        (1000.0 * (1.0 + self.pitch_spread * chance)).clamp(1.0, 16000.0) as u32
    }

    /// Plays it once. `chance` gives the pitch its difference (it is not asked when
    /// there is no spread). `None`: every voice was busy with something more important.
    pub fn play(&self, audio: &mut Audio, chance: &mut Rng) -> Option<Voice> {
        let voice = audio.play_with(
            self.sound,
            Playback {
                volume: self.volume,
                group: self.group,
                priority: self.priority,
                ..Playback::default()
            },
        )?;
        if self.pitch_spread != 0.0 {
            audio.set_pitch(voice, self.pitch(chance.range(-1.0, 1.0)));
        }
        Some(voice)
    }
}

impl Cue {
    /// The sound a name stands for, loaded the first time it is asked for: `sounds/hit`
    /// is the file `sounds/hit.wav` of the game's assets. A file is loaded once, however
    /// often it is named. `None`, with a printed line the first time, if it cannot be
    /// loaded.
    ///
    /// This is how the engine's own sound properties (`SoundOnHit` and the others) find
    /// their files; a property of the game's that names a sound asks the same way, and
    /// shares what is loaded:
    ///
    /// ```ignore
    /// entity.queue(move |mut entity: EntityWorldMut| {
    ///     if let Some(sound) = entity.world_scope(|world| Cue::named(world, &name)) {
    ///         entity.insert(MySound(Cue::new(sound)));
    ///     }
    /// });
    /// ```
    pub fn named(world: &mut World, name: &str) -> Option<SoundId> {
        sound_named(world, name)
    }
}

impl From<SoundId> for Cue {
    fn from(sound: SoundId) -> Cue {
        Cue::new(sound)
    }
}

/// Which side of a hit a reaction is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum HitSide {
    /// The one that was hit ([`HitLanded::target`]): the usual.
    #[default]
    Target,
    /// The one that hit: [`HitLanded::attacker`], or the entity with the hit area or
    /// the projectile itself ([`HitLanded::source`]). A blade that rings when it lands.
    Attacker,
}

/// Which hits a reaction answers: a part of [`SoundOnHit`], [`BurstOnHit`],
/// [`FlashOnHit`] and [`KnockOnHit`]. The default: every hit on the entity.
///
/// ```ignore
/// // Only fire, and only when it takes 5 or more.
/// SoundOnHit::new(sizzle).when(HitWhen::ANY.of_kind(FIRE).at_least(5.0))
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct HitWhen {
    pub side: HitSide,
    /// Hits whose [`Damage::amount`](crate::Damage) is less than this are not answered
    /// (0: all are).
    pub min_damage: f32,
    /// Only hits of this [`Damage::kind`](crate::Damage) are answered (`None`: of any).
    pub kind: Option<u8>,
}

impl HitWhen {
    /// Every hit on the entity.
    pub const ANY: HitWhen = HitWhen {
        side: HitSide::Target,
        min_damage: 0.0,
        kind: None,
    };

    /// The same, for the hits the entity lands instead of those it takes.
    pub const fn as_attacker(mut self) -> HitWhen {
        self.side = HitSide::Attacker;
        self
    }

    /// The same, only for hits of this much damage or more.
    pub const fn at_least(mut self, damage: f32) -> HitWhen {
        self.min_damage = damage;
        self
    }

    /// The same, only for hits of this kind.
    pub const fn of_kind(mut self, kind: u8) -> HitWhen {
        self.kind = Some(kind);
        self
    }

    /// Whether `hit` is one that `entity` answers.
    pub fn matches(&self, hit: &HitLanded, entity: Entity) -> bool {
        let ours = match self.side {
            HitSide::Target => hit.target == entity,
            HitSide::Attacker => hit.attacker == entity || hit.source == entity,
        };
        ours && hit.damage.amount >= self.min_damage
            && self.kind.is_none_or(|kind| kind == hit.damage.kind)
    }
}

/// Plays a sound each time the entity is hit (or lands a hit: see [`HitWhen`]).
///
/// ```ignore
/// commands.spawn((
///     Health::new(30.0),
///     Collider::sphere(0.5),
///     SoundOnHit::new(Cue::new(sounds.thud).with_pitch_spread(0.1)),
///     Transform::IDENTITY,
/// ));
/// ```
///
/// A hit is answered whether or not it hurt: a target that is safe for a moment after
/// a hit still sounds. (To answer only what hurt, read [`Hurt`](crate::Hurt) in a
/// system.)
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_sound_on_hit)]
pub struct SoundOnHit {
    pub cue: Cue,
    pub when: HitWhen,
    /// Whose hits, when not this entity's own: for a second sound of the same thing,
    /// on a child of it.
    pub of: Option<Entity>,
    /// How many times it has played.
    pub played: u32,
}

impl SoundOnHit {
    /// This sound at every hit on the entity.
    pub fn new(cue: impl Into<Cue>) -> SoundOnHit {
        SoundOnHit {
            cue: cue.into(),
            when: HitWhen::ANY,
            of: None,
            played: 0,
        }
    }

    /// The same, only for these hits.
    pub const fn when(mut self, when: HitWhen) -> SoundOnHit {
        self.when = when;
        self
    }

    /// The same, for the hits of `entity`.
    pub const fn of(mut self, entity: Entity) -> SoundOnHit {
        self.of = Some(entity);
        self
    }
}

fn enlist_sound_on_hit(mut world: DeferredWorld, _: HookContext) {
    damage::message::<HitLanded>(&mut world);
    jobs::enlist::<SoundOnHit>(&mut world, sound_on_hit);
}

type HitSounds<'w, 's> = (
    MessageReader<'w, 's, HitLanded>,
    Query<'w, 's, (Entity, &'static mut SoundOnHit)>,
    ResMut<'w, Audio>,
    Local<'s, Rng>,
);

fn sound_on_hit(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<HitSounds>(
        world,
        state,
        |(mut hits, mut sounds, mut audio, mut chance)| {
            for hit in hits.read() {
                for (entity, mut sound) in &mut sounds {
                    if sound.when.matches(hit, sound.of.unwrap_or(entity))
                        && sound.cue.play(&mut audio, &mut chance).is_some()
                    {
                        sound.played += 1;
                    }
                }
            }
        },
    );
}

/// Plays a sound when the entity's [`Health`](crate::Health) reaches zero ([`Died`]).
///
/// ```ignore
/// commands.entity(enemy).insert((SoundOnDeath::new(sounds.groan), DespawnOnDeath::after(0.5)));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_sound_on_death)]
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

fn enlist_sound_on_death(mut world: DeferredWorld, _: HookContext) {
    damage::message::<Died>(&mut world);
    jobs::enlist::<SoundOnDeath>(&mut world, sound_on_death);
}

type DeathSounds<'w, 's> = (
    MessageReader<'w, 's, Died>,
    Query<'w, 's, (Entity, &'static mut SoundOnDeath)>,
    ResMut<'w, Audio>,
    Local<'s, Rng>,
);

fn sound_on_death(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<DeathSounds>(
        world,
        state,
        |(mut deaths, mut sounds, mut audio, mut chance)| {
            for died in deaths.read() {
                for (entity, mut sound) in &mut sounds {
                    if sound.of.unwrap_or(entity) == died.entity
                        && sound.cue.play(&mut audio, &mut chance).is_some()
                    {
                        sound.played += 1;
                    }
                }
            }
        },
    );
}

/// Plays a sound each time the entity's animation plays through the event of this
/// name: a footstep, the swish of a swing. The entity is the one with the
/// [`AnimationPlayer`](crate::AnimationPlayer), and it needs
/// [`AnimationEvents`](crate::AnimationEvents) for its events to be sent at all.
///
/// ```ignore
/// commands.entity(hero).insert((
///     AnimationEvents::default(),
///     SoundOnEvent::new("Step", Cue::new(sounds.step).with_volume(160).with_pitch_spread(0.08)),
/// ));
/// // A second event of the same figure: on a child, naming the figure.
/// commands.spawn((SoundOnEvent::new("Swing", sounds.swish).of(hero), ChildOf(hero)));
/// ```
#[derive(Component, Clone, Debug, PartialEq)]
#[component(on_add = enlist_sound_on_event)]
pub struct SoundOnEvent {
    /// The event's name, as in Blender (`Event.Walk.Step`: "Step") or in
    /// [`Scenes::add_animation_event`]. Of whichever animation the player plays.
    pub event: Cow<'static, str>,
    pub cue: Cue,
    /// Whose events, when not this entity's own.
    pub of: Option<Entity>,
    /// How many times it has played.
    pub played: u32,
}

impl SoundOnEvent {
    /// This sound at every event of this name.
    pub fn new(event: impl Into<Cow<'static, str>>, cue: impl Into<Cue>) -> SoundOnEvent {
        SoundOnEvent {
            event: event.into(),
            cue: cue.into(),
            of: None,
            played: 0,
        }
    }

    /// The same, for the events of `entity`'s animation.
    pub fn of(mut self, entity: Entity) -> SoundOnEvent {
        self.of = Some(entity);
        self
    }
}

fn enlist_sound_on_event(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<SoundOnEvent>(&mut world, sound_on_event);
}

type EventSounds<'w, 's> = (
    MessageReader<'w, 's, AnimationEvent>,
    Res<'w, Scenes>,
    Query<'w, 's, (Entity, &'static mut SoundOnEvent)>,
    ResMut<'w, Audio>,
    Local<'s, Rng>,
);

fn sound_on_event(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<EventSounds>(
        world,
        state,
        |(mut events, scenes, mut sounds, mut audio, mut chance)| {
            for event in events.read() {
                let name = scenes.event_name(event);
                for (entity, mut sound) in &mut sounds {
                    if sound.of.unwrap_or(entity) == event.entity
                        && sound.event == name
                        && sound.cue.play(&mut audio, &mut chance).is_some()
                    {
                        sound.played += 1;
                    }
                }
            }
        },
    );
}

/// Plays a sound each time something begins to overlap the entity's
/// [`Collider`](crate::Collider) ([`OverlapStarted`]): a chime at a doorway, a splash
/// at a pool, a pick-up. What counts as "something" is what the collider's mask lets
/// it notice.
///
/// ```ignore
/// commands.spawn((
///     Collider::sphere(1.5).with_layers(0, PLAYER).as_trigger(),
///     SoundOnEnter::new(sounds.chime),
///     Transform::from_xyz(4.0, 1.0, -6.0),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_sound_on_enter)]
pub struct SoundOnEnter {
    pub cue: Cue,
    /// Whose collider, when not this entity's own.
    pub of: Option<Entity>,
    /// How many times it has played.
    pub played: u32,
}

impl SoundOnEnter {
    /// This sound whenever something enters.
    pub fn new(cue: impl Into<Cue>) -> SoundOnEnter {
        SoundOnEnter {
            cue: cue.into(),
            of: None,
            played: 0,
        }
    }

    /// The same, for what enters the collider of `entity`.
    pub const fn of(mut self, entity: Entity) -> SoundOnEnter {
        self.of = Some(entity);
        self
    }
}

fn enlist_sound_on_enter(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<SoundOnEnter>(&mut world, sound_on_enter);
}

type EnterSounds<'w, 's> = (
    MessageReader<'w, 's, OverlapStarted>,
    Query<'w, 's, (Entity, &'static mut SoundOnEnter)>,
    ResMut<'w, Audio>,
    Local<'s, Rng>,
);

fn sound_on_enter(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<EnterSounds>(
        world,
        state,
        |(mut overlaps, mut sounds, mut audio, mut chance)| {
            for overlap in overlaps.read() {
                for (entity, mut sound) in &mut sounds {
                    let ours = sound.of.unwrap_or(entity);
                    if (ours == overlap.a || ours == overlap.b)
                        && sound.cue.play(&mut audio, &mut chance).is_some()
                    {
                        sound.played += 1;
                    }
                }
            }
        },
    );
}

/// Starts `count` particles of `emitter` at `point`, now, whatever the emitter's own
/// place is. With `along`, the emitter's settings are turned so that its +y points
/// that way: an emitter that throws upwards throws along it. This is what the
/// `BurstOn…` components do; a game can call it for a burst of its own.
///
/// The emitter must not be [`local`](Emitter::local) (its particles would be placed
/// from the emitter's entity).
pub fn burst_at(emitter: &mut Emitter, count: u32, point: Vec3, along: Option<Vec3>) {
    let turn = along
        .and_then(Vec3::try_normalize)
        .map_or(Quat::IDENTITY, |along| {
            Quat::from_rotation_arc(Vec3::Y, along)
        });
    emitter.burst(count);
    // A step of no time: nothing moves, and what waits is started, here.
    emitter.step(
        0.0,
        &Transform {
            translation: point,
            rotation: turn,
            scale: Vec3::ONE,
        },
    );
}

/// Throws particles from where the entity is hit: sparks off a shield, dust off a
/// wall, at [`HitLanded::point`], away from the surface ([`HitLanded::normal`]).
///
/// `effect` is an entity with an [`Emitter`] that holds the settings and the
/// particles: one emitter serves every hit of every thing that names it, and nothing
/// is spawned or allocated for a hit. Give it room for a few bursts at once, a rate of
/// 0 and a velocity along its own +y.
///
/// ```ignore
/// let mut sparks = Emitter::new_3d(96);
/// sparks.rate = 0.0;
/// sparks.velocity = Vec3::Y * 3.0;
/// sparks.spread = Spread::Cone(50.0);
/// let sparks = commands.spawn(sparks).id();
/// commands.entity(enemy).insert(BurstOnHit::new(sparks, 12));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_burst_on_hit)]
pub struct BurstOnHit {
    /// The entity with the [`Emitter`].
    pub effect: Entity,
    /// Particles a hit.
    pub count: u32,
    /// Whether the burst is turned to fly off the surface (the usual). Off: as the
    /// emitter's settings say, upright.
    pub along_normal: bool,
    pub when: HitWhen,
    /// Whose hits, when not this entity's own.
    pub of: Option<Entity>,
    /// How many bursts it has started.
    pub bursts: u32,
}

impl BurstOnHit {
    /// `count` particles of `effect` at every hit on the entity.
    pub const fn new(effect: Entity, count: u32) -> BurstOnHit {
        BurstOnHit {
            effect,
            count,
            along_normal: true,
            when: HitWhen::ANY,
            of: None,
            bursts: 0,
        }
    }

    /// The same, only for these hits.
    pub const fn when(mut self, when: HitWhen) -> BurstOnHit {
        self.when = when;
        self
    }

    /// The same, not turned to the surface.
    pub const fn upright(mut self) -> BurstOnHit {
        self.along_normal = false;
        self
    }

    /// The same, for the hits of `entity`.
    pub const fn of(mut self, entity: Entity) -> BurstOnHit {
        self.of = Some(entity);
        self
    }
}

fn enlist_burst_on_hit(mut world: DeferredWorld, _: HookContext) {
    damage::message::<HitLanded>(&mut world);
    jobs::enlist::<BurstOnHit>(&mut world, burst_on_hit);
}

type HitBursts<'w, 's> = (
    MessageReader<'w, 's, HitLanded>,
    Query<'w, 's, (Entity, &'static mut BurstOnHit)>,
    Query<'w, 's, &'static mut Emitter>,
);

fn burst_on_hit(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<HitBursts>(world, state, |(mut hits, mut bursts, mut emitters)| {
        for hit in hits.read() {
            for (entity, mut burst) in &mut bursts {
                if !burst.when.matches(hit, burst.of.unwrap_or(entity)) {
                    continue;
                }
                let Ok(mut emitter) = emitters.get_mut(burst.effect) else {
                    continue;
                };
                let along = burst.along_normal.then_some(hit.normal);
                burst_at(&mut emitter, burst.count, hit.point, along);
                burst.bursts += 1;
            }
        }
    });
}

/// Throws particles each time the entity's animation plays through the event of this
/// name: dust where a foot lands. See [`SoundOnEvent`] for which entity and what it
/// needs, and [`BurstOnHit`] for `effect`.
///
/// The burst starts where the entity is, or where `at` is (a foot, a hand: an object
/// of the figure, from [`Scenes::entity_named`]), turned as that entity is.
///
/// ```ignore
/// commands.entity(hero).insert(BurstOnEvent::new("Step", dust, 6));
/// ```
#[derive(Component, Clone, Debug, PartialEq)]
#[component(on_add = enlist_burst_on_event)]
pub struct BurstOnEvent {
    pub event: Cow<'static, str>,
    /// The entity with the [`Emitter`].
    pub effect: Entity,
    /// Particles an event.
    pub count: u32,
    /// Where the burst starts, when not at the entity whose events these are.
    pub at: Option<Entity>,
    /// Whose events, when not this entity's own.
    pub of: Option<Entity>,
    /// How many bursts it has started.
    pub bursts: u32,
}

impl BurstOnEvent {
    /// `count` particles of `effect` at every event of this name.
    pub fn new(event: impl Into<Cow<'static, str>>, effect: Entity, count: u32) -> BurstOnEvent {
        BurstOnEvent {
            event: event.into(),
            effect,
            count,
            at: None,
            of: None,
            bursts: 0,
        }
    }

    /// The same, starting where `entity` is.
    pub fn at(mut self, entity: Entity) -> BurstOnEvent {
        self.at = Some(entity);
        self
    }

    /// The same, for the events of `entity`'s animation.
    pub fn of(mut self, entity: Entity) -> BurstOnEvent {
        self.of = Some(entity);
        self
    }
}

fn enlist_burst_on_event(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<BurstOnEvent>(&mut world, burst_on_event);
}

type EventBursts<'w, 's> = (
    MessageReader<'w, 's, AnimationEvent>,
    Res<'w, Scenes>,
    Query<'w, 's, (Entity, &'static mut BurstOnEvent)>,
    Query<'w, 's, &'static GlobalTransform>,
    Query<'w, 's, &'static mut Emitter>,
);

fn burst_on_event(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<EventBursts>(
        world,
        state,
        |(mut events, scenes, mut bursts, places, mut emitters)| {
            for event in events.read() {
                let name = scenes.event_name(event);
                for (entity, mut burst) in &mut bursts {
                    let ours = burst.of.unwrap_or(entity);
                    if ours != event.entity || burst.event != name {
                        continue;
                    }
                    let (Ok(place), Ok(mut emitter)) = (
                        places.get(burst.at.unwrap_or(ours)),
                        emitters.get_mut(burst.effect),
                    ) else {
                        continue;
                    };
                    let (_, turn, point) = place.to_scale_rotation_translation();
                    burst_at(&mut emitter, burst.count, point, Some(turn * Vec3::Y));
                    burst.bursts += 1;
                }
            }
        },
    );
}

/// Throws particles when the entity's [`Health`](crate::Health) reaches zero
/// ([`Died`]): from where the entity is, moved by `offset`, as the emitter's settings
/// say (upright). See [`BurstOnHit`] for `effect`.
///
/// ```ignore
/// commands.entity(enemy).insert((
///     BurstOnDeath::new(smoke, 24).with_offset(Vec3::Y * 0.8),
///     DespawnOnDeath::after(0.3),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_burst_on_death)]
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

fn enlist_burst_on_death(mut world: DeferredWorld, _: HookContext) {
    damage::message::<Died>(&mut world);
    jobs::enlist::<BurstOnDeath>(&mut world, burst_on_death);
}

type DeathBursts<'w, 's> = (
    MessageReader<'w, 's, Died>,
    Query<'w, 's, (Entity, &'static mut BurstOnDeath)>,
    Query<'w, 's, &'static GlobalTransform>,
    Query<'w, 's, &'static mut Emitter>,
);

fn burst_on_death(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<DeathBursts>(
        world,
        state,
        |(mut deaths, mut bursts, places, mut emitters)| {
            for died in deaths.read() {
                for (entity, mut burst) in &mut bursts {
                    let ours = burst.of.unwrap_or(entity);
                    if ours != died.entity {
                        continue;
                    }
                    let (Ok(place), Ok(mut emitter)) =
                        (places.get(ours), emitters.get_mut(burst.effect))
                    else {
                        continue;
                    };
                    let point = place.translation() + burst.offset;
                    burst_at(&mut emitter, burst.count, point, None);
                    burst.bursts += 1;
                }
            }
        },
    );
}

/// Shows the entity in another colour for a moment each time it is hit: the white
/// blink of something that took a blow.
///
/// It changes the colour of the [`Mesh3d`] or [`Quad`], or the tint of the
/// [`Sprite`], on its own entity, and puts back what was there when the time is up
/// (a hit during a flash starts the time again). For a figure whose meshes are other
/// entities (the objects of a scene), put one on each mesh that should blink, naming
/// the figure with [`of`](FlashOnHit::of). A colour the game sets during a flash is
/// overwritten when the flash ends: set it after, or [`cancel`](FlashOnHit::cancel)
/// the flash first.
///
/// ```ignore
/// commands.spawn((
///     Mesh3d::new(ball, Color(200, 60, 60)),
///     Collider::sphere(0.5),
///     FlashOnHit::new(Color(255, 255, 255), 0.1),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_flash_on_hit)]
pub struct FlashOnHit {
    pub color: Color,
    /// How long, in seconds. The flash is seen for at least one frame, and for whole
    /// frames: 0.1 s is 6 frames at 60 a second.
    pub seconds: f32,
    pub when: HitWhen,
    /// Whose hits, when not this entity's own.
    pub of: Option<Entity>,
    /// How many flashes it has started.
    pub flashes: u32,
    /// The seconds left of the flash that is on.
    left: f32,
    /// The colour to put back, while a flash is on.
    kept: Option<Color>,
}

impl FlashOnHit {
    /// This colour for `seconds` at every hit on the entity.
    pub const fn new(color: Color, seconds: f32) -> FlashOnHit {
        FlashOnHit {
            color,
            seconds,
            when: HitWhen::ANY,
            of: None,
            flashes: 0,
            left: 0.0,
            kept: None,
        }
    }

    /// The same, only for these hits.
    pub const fn when(mut self, when: HitWhen) -> FlashOnHit {
        self.when = when;
        self
    }

    /// The same, for the hits of `entity`.
    pub const fn of(mut self, entity: Entity) -> FlashOnHit {
        self.of = Some(entity);
        self
    }

    /// Whether a flash is on now.
    pub fn flashing(&self) -> bool {
        self.kept.is_some()
    }

    /// Ends the flash that is on, if any, without putting the old colour back: for a
    /// game that is about to set the colour itself.
    pub fn cancel(&mut self) {
        self.left = 0.0;
        self.kept = None;
    }
}

fn enlist_flash_on_hit(mut world: DeferredWorld, _: HookContext) {
    damage::message::<HitLanded>(&mut world);
    jobs::enlist::<FlashOnHit>(&mut world, flash_on_hit);
}

type Flashes<'w, 's> = (
    MessageReader<'w, 's, HitLanded>,
    Query<
        'w,
        's,
        (
            Entity,
            &'static mut FlashOnHit,
            Option<&'static mut Mesh3d>,
            Option<&'static mut Sprite>,
            Option<&'static mut Quad>,
        ),
    >,
);

/// Sets the colour of whichever the entity has.
fn paint(
    mesh: Option<Mut<Mesh3d>>,
    sprite: Option<Mut<Sprite>>,
    quad: Option<Mut<Quad>>,
    color: Color,
) -> Option<Color> {
    if let Some(mut mesh) = mesh {
        return Some(core::mem::replace(&mut mesh.color, color));
    }
    if let Some(mut sprite) = sprite {
        return Some(core::mem::replace(&mut sprite.tint, color));
    }
    quad.map(|mut quad| core::mem::replace(&mut quad.color, color))
}

fn flash_on_hit(world: &mut World, state: &mut State, delta: Duration) {
    jobs::with::<Flashes>(world, state, |(mut hits, mut flashes)| {
        // The flashes that are on: nearer their end, and at it the old colour again.
        let seconds = delta.as_secs_f32();
        for (_, mut flash, mesh, sprite, quad) in &mut flashes {
            if flash.kept.is_none() {
                continue;
            }
            flash.left -= seconds;
            if flash.left <= SLACK
                && let Some(kept) = flash.kept.take()
            {
                paint(mesh, sprite, quad, kept);
            }
        }
        for hit in hits.read() {
            for (entity, mut flash, mesh, sprite, quad) in &mut flashes {
                if !flash.when.matches(hit, flash.of.unwrap_or(entity)) {
                    continue;
                }
                let Some(before) = paint(mesh, sprite, quad, flash.color) else {
                    continue;
                };
                // (A hit during a flash: the colour to put back is the first one.)
                if flash.kept.is_none() {
                    flash.kept = Some(before);
                }
                flash.left = flash.seconds;
                flash.flashes += 1;
            }
        }
    });
}

/// Pushes the entity back when it is hit, by the hit's
/// [`Damage::knock`](crate::Damage): away from what hit it, at `knock × scale` metres
/// a second, slowing down by `drag`.
///
/// The push is kept in [`velocity`](KnockOnHit::velocity). With
/// [`moves`](KnockOnHit::moves) on (the default) the entity's `Transform` is moved by
/// it, through anything in the way: right for a dummy, a crate, an enemy on open
/// ground. A thing that walks on a level with a [`Character`](crate::Character)
/// switches `moves` off ([`carried`](KnockOnHit::carried)) and adds `velocity` to the
/// velocity it hands to [`Character::walk`](crate::Character::walk), so that walls
/// stop it.
///
/// ```ignore
/// commands.entity(dummy).insert(KnockOnHit::new(1.0));
/// // With a character:
/// commands.entity(enemy).insert(KnockOnHit::new(1.0).carried());
/// // ... in the enemy's walking system:
/// place.translation = character.walk(level, place.translation, wish + knock.velocity, false, seconds);
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_knock_on_hit)]
pub struct KnockOnHit {
    /// What the hit's knock is multiplied by: 1 as the attack says, 0.3 for something
    /// heavy, 0 for none.
    pub scale: f32,
    /// The share of its speed the push loses a second (8 unless set). A push of 4
    /// metres a second with a drag of 8 carries about half a metre: speed ÷ drag.
    pub drag: f32,
    /// Whether the entity's `Transform` is moved by the push.
    pub moves: bool,
    pub when: HitWhen,
    /// Whose hits, when not this entity's own.
    pub of: Option<Entity>,
    /// The push now, in metres a second, in the world's directions. Zero when at rest.
    pub velocity: Vec3,
}

impl KnockOnHit {
    /// Pushed by `scale` times each hit's knock, and moved by it.
    pub const fn new(scale: f32) -> KnockOnHit {
        KnockOnHit {
            scale,
            drag: 8.0,
            moves: true,
            when: HitWhen::ANY,
            of: None,
            velocity: Vec3::ZERO,
        }
    }

    /// The same, losing this share of its speed a second.
    pub const fn with_drag(mut self, drag: f32) -> KnockOnHit {
        self.drag = drag;
        self
    }

    /// The same, not moved: the game reads `velocity` and moves the thing itself.
    pub const fn carried(mut self) -> KnockOnHit {
        self.moves = false;
        self
    }

    /// The same, only for these hits.
    pub const fn when(mut self, when: HitWhen) -> KnockOnHit {
        self.when = when;
        self
    }

    /// The same, for the hits of `entity`.
    pub const fn of(mut self, entity: Entity) -> KnockOnHit {
        self.of = Some(entity);
        self
    }

    /// The push `hit` gives: away from what hit, for the one that was hit; the other
    /// way for the one that hit (a recoil).
    pub fn push_of(&self, hit: &HitLanded) -> Vec3 {
        let away = match self.when.side {
            HitSide::Target => -hit.normal,
            HitSide::Attacker => hit.normal,
        };
        away * (hit.damage.knock * self.scale)
    }

    /// Moves the push on by `seconds`: returns how far it carries in that time, and
    /// slows it. The job calls this each frame.
    pub fn step(&mut self, seconds: f32) -> Vec3 {
        if self.velocity == Vec3::ZERO {
            return Vec3::ZERO;
        }
        let moved = self.velocity * seconds;
        self.velocity *= (1.0 - self.drag * seconds).max(0.0);
        // Slower than a centimetre a second: at rest.
        if self.velocity.length_squared() < 1.0e-4 {
            self.velocity = Vec3::ZERO;
        }
        moved
    }
}

fn enlist_knock_on_hit(mut world: DeferredWorld, _: HookContext) {
    damage::message::<HitLanded>(&mut world);
    jobs::enlist::<KnockOnHit>(&mut world, knock_on_hit);
}

type Knocks<'w, 's> = (
    MessageReader<'w, 's, HitLanded>,
    Query<'w, 's, (Entity, &'static mut KnockOnHit, &'static mut Transform)>,
);

fn knock_on_hit(world: &mut World, state: &mut State, delta: Duration) {
    jobs::with::<Knocks>(world, state, |(mut hits, mut knocks)| {
        for hit in hits.read() {
            for (entity, mut knock, _) in &mut knocks {
                if knock.when.matches(hit, knock.of.unwrap_or(entity)) {
                    let push = knock.push_of(hit);
                    if push != Vec3::ZERO {
                        knock.velocity += push;
                    }
                }
            }
        }
        let seconds = delta.as_secs_f32();
        for (_, mut knock, mut place) in &mut knocks {
            if knock.velocity == Vec3::ZERO {
                continue;
            }
            let moved = knock.step(seconds);
            if knock.moves {
                place.translation += moved;
            }
        }
    });
}

/// Despawns the entity (with its children) `after` seconds after its
/// [`Health`](crate::Health) reached zero ([`Died`]). The engine never removes what
/// dies by itself; this is the usual answer for an enemy, a crate, a pot.
///
/// With 0 it is gone in the frame its other reactions answer the death, after them:
/// a [`SoundOnDeath`] and a [`BurstOnDeath`] on it still happen.
///
/// ```ignore
/// commands.spawn((Health::new(30.0), Collider::sphere(0.5), DespawnOnDeath::after(0.5), Transform::IDENTITY));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_despawn_on_death)]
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

fn enlist_despawn_on_death(mut world: DeferredWorld, _: HookContext) {
    damage::message::<Died>(&mut world);
    // After the other reactions of the frame: what they need of the entity is there.
    jobs::enlist_first::<DespawnOnDeath>(&mut world, jobs::POSE, despawn_on_death);
}

type DeathDespawns<'w, 's> = (
    MessageReader<'w, 's, Died>,
    Query<'w, 's, (Entity, &'static mut DespawnOnDeath)>,
    Commands<'w, 's>,
);

fn despawn_on_death(world: &mut World, state: &mut State, delta: Duration) {
    jobs::with::<DeathDespawns>(world, state, |(mut deaths, mut waits, mut commands)| {
        let seconds = delta.as_secs_f32();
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
    });
}

/// Something that plays once and is then over: what [`DespawnWhenFinished`] waits for.
/// It is implemented for [`SoundEmitter`] (a sound that is not looped has played),
/// [`Emitter`] (no particle left and none to come), [`SpriteAnimation`] (a
/// [`Repeat::Once`](crate::Repeat) animation has reached its end) and [`Delay`] (the
/// time is up); a game can implement it for a component of its own.
pub trait Finishes: Component {
    /// Whether it is over.
    fn finished(&self) -> bool;
}

impl Finishes for SoundEmitter {
    fn finished(&self) -> bool {
        SoundEmitter::finished(self)
    }
}

impl Finishes for Emitter {
    fn finished(&self) -> bool {
        Emitter::finished(self)
    }
}

impl Finishes for SpriteAnimation {
    fn finished(&self) -> bool {
        SpriteAnimation::finished(self)
    }
}

impl Finishes for Delay {
    fn finished(&self) -> bool {
        Delay::finished(self)
    }
}

/// Despawns the entity (with its children) once the `T` beside it is over: a sound at
/// a place that removes itself when it has played, an explosion's sprite, anything
/// with a [`Delay`] for a lifetime. See [`Finishes`] for what `T` can be.
///
/// ```ignore
/// // A sound where the pot broke, gone when it has played.
/// commands.spawn((SoundEmitter::new(sounds.crash, 20.0), DespawnWhenFinished::sound(), Transform::from_translation(at)));
/// // Debris that lies for three seconds.
/// commands.spawn((Mesh3d::new(shard, GREY), Delay::new(3.0), DespawnWhenFinished::delay(), Transform::from_translation(at)));
/// ```
///
/// (An [`Emitter`] made with [`Emitter::burst_once`] does this by itself. One with a
/// rate of 0 and no burst waiting is over from the start.)
#[derive(Component)]
#[component(on_add = enlist_despawn_when_finished::<T>)]
pub struct DespawnWhenFinished<T: Finishes>(PhantomData<fn() -> T>);

impl<T: Finishes> DespawnWhenFinished<T> {
    /// Waits for the `T` on the same entity.
    pub const fn new() -> DespawnWhenFinished<T> {
        DespawnWhenFinished(PhantomData)
    }
}

impl<T: Finishes> Default for DespawnWhenFinished<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl DespawnWhenFinished<SoundEmitter> {
    /// Gone when the entity's [`SoundEmitter`] has played.
    pub const fn sound() -> Self {
        Self::new()
    }
}

impl DespawnWhenFinished<Emitter> {
    /// Gone when the entity's [`Emitter`] has no particle left and none to come.
    pub const fn particles() -> Self {
        Self::new()
    }
}

impl DespawnWhenFinished<SpriteAnimation> {
    /// Gone when the entity's [`SpriteAnimation`] has reached its end.
    pub const fn sprite_animation() -> Self {
        Self::new()
    }
}

impl DespawnWhenFinished<Delay> {
    /// Gone when the entity's [`Delay`] is up.
    pub const fn delay() -> Self {
        Self::new()
    }
}

fn enlist_despawn_when_finished<T: Finishes>(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_first::<DespawnWhenFinished<T>>(&mut world, jobs::POSE, despawn_finished::<T>);
}

type Finished<'w, 's, T> = (
    Query<'w, 's, (Entity, &'static T), With<DespawnWhenFinished<T>>>,
    Commands<'w, 's>,
);

fn despawn_finished<T: Finishes>(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Finished<T>>(world, state, |(things, mut commands)| {
        for (entity, thing) in &things {
            if thing.finished() {
                commands.entity(entity).try_despawn();
            }
        }
    });
}

/// `app.property::<KnockOnHit>("KnockOnHit")`: the property's number is the scale (on
/// alone is 1); `KnockDrag` beside it the share of its speed lost a second, and
/// `HitKind` and `MinDamage` which hits count ([`HitWhen`]).
impl crate::FromProperty for KnockOnHit {
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        let mut when = HitWhen::ANY.at_least(all.number("MinDamage").unwrap_or(0.0));
        if let Some(kind) = all.number("HitKind") {
            when = when.of_kind(kind as u8);
        }
        let knock = KnockOnHit::new(value.number()?).when(when);
        Some(knock.with_drag(all.number("KnockDrag").unwrap_or(knock.drag)))
    }
}

/// `app.property::<DespawnOnDeath>("DespawnOnDeath")`: the property's number is the
/// seconds between dying and going.
impl crate::FromProperty for DespawnOnDeath {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(DespawnOnDeath::after(value.number()?))
    }
}

/// The sounds loaded for properties, by the names the properties gave: a file is
/// loaded once, however many objects name it.
#[derive(Resource, Default)]
struct NamedSounds(alloc::vec::Vec<(alloc::string::String, Option<SoundId>)>);

/// The sound a property names: `sounds/hit` is the file `sounds/hit.wav` of the game's
/// assets. `None`, with a printed line the first time, if it cannot be loaded.
fn sound_named(world: &mut World, name: &str) -> Option<SoundId> {
    if let Some(known) = world.get_resource::<NamedSounds>()
        && let Some((_, sound)) = known.0.iter().find(|(has, _)| has == name)
    {
        return *sound;
    }
    let mut file = alloc::string::String::from(name);
    if !name.ends_with(".wav") {
        file.push_str(".wav");
    }
    let sound = world
        .get_resource_mut::<Audio>()
        .and_then(|mut audio| audio.load_wav(&file));
    if sound.is_none() {
        ps2_rt::println!("no sound could be loaded from '{}'", file);
    }
    world
        .get_resource_or_insert_with(NamedSounds::default)
        .0
        .push((alloc::string::String::from(name), sound));
    sound
}

/// Puts on the entity what `make` makes of the sound `value` names, at `volume`
/// (0 to 255; full unless set), once the sound is loaded.
fn with_cue<T: Component>(
    value: &Value,
    volume: Option<f32>,
    entity: &mut bevy_ecs::system::EntityCommands,
    make: impl FnOnce(Cue) -> T + Send + 'static,
) {
    let Some(name) = value.text().filter(|name| !name.is_empty()) else {
        return;
    };
    let name = alloc::string::String::from(name);
    entity.queue(move |mut entity: EntityWorldMut| {
        if let Some(sound) = entity.world_scope(|world| sound_named(world, &name)) {
            let volume = volume.map_or(255.0, |volume| volume.clamp(0.0, 255.0));
            entity.insert(make(Cue::new(sound).with_volume(volume as u8)));
        }
    });
}

/// `app.property_in_scene::<SoundOnHit>("SoundOnHit")`: the property names a sound
/// file of the game's assets (`sounds/hit` is `sounds/hit.wav`), played at every hit
/// on the object; `HitSoundVolume` beside it is how loud (0 to 255, full unless set).
impl crate::FromScene for SoundOnHit {
    fn from_scene(
        value: &Value,
        all: &Properties,
        _: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        with_cue(value, all.number("HitSoundVolume"), entity, SoundOnHit::new);
    }
}

/// `app.property_in_scene::<SoundOnDeath>("SoundOnDeath")`: the sound file played when
/// the object dies; `DeathSoundVolume` beside it.
impl crate::FromScene for SoundOnDeath {
    fn from_scene(
        value: &Value,
        all: &Properties,
        _: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        with_cue(
            value,
            all.number("DeathSoundVolume"),
            entity,
            SoundOnDeath::new,
        );
    }
}

/// `app.property_in_scene::<SoundOnEvent>("SoundOnEvent")`: the sound file played at
/// the animation event `SoundEvent` names (without one there is nothing to wait for,
/// and no component); `EventSoundVolume` beside it.
impl crate::FromScene for SoundOnEvent {
    fn from_scene(
        value: &Value,
        all: &Properties,
        _: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(event) = all.text("SoundEvent").filter(|event| !event.is_empty()) {
            let event = alloc::string::String::from(event);
            let volume = all.number("EventSoundVolume");
            with_cue(value, volume, entity, move |cue| {
                SoundOnEvent::new(event, cue)
            });
        }
    }
}

/// `app.property_in_scene::<SoundOnEnter>("SoundOnEnter")`: the sound file played each
/// time something begins to overlap the object's collider; `EnterSoundVolume` beside
/// it.
impl crate::FromScene for SoundOnEnter {
    fn from_scene(
        value: &Value,
        all: &Properties,
        _: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        with_cue(
            value,
            all.number("EnterSoundVolume"),
            entity,
            SoundOnEnter::new,
        );
    }
}

/// How many particles a burst named by a property has: the companion's number, or 8.
fn burst_count(all: &Properties, name: &str) -> u32 {
    all.number(name).map_or(8, |count| count.max(0.0) as u32)
}

/// `app.property_in_scene::<BurstOnHit>("BurstOnHit")`: the property names the object
/// with the [`Emitter`] (an object of the same scene), and `HitBurstCount` beside it
/// how many particles each hit throws (8 unless set).
impl crate::FromScene for BurstOnHit {
    fn from_scene(
        value: &Value,
        all: &Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(effect) = scene.named(value) {
            entity.insert(BurstOnHit::new(effect, burst_count(all, "HitBurstCount")));
        }
    }
}

/// `app.property_in_scene::<BurstOnDeath>("BurstOnDeath")`: the object with the
/// [`Emitter`], and `DeathBurstCount` beside it.
impl crate::FromScene for BurstOnDeath {
    fn from_scene(
        value: &Value,
        all: &Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(effect) = scene.named(value) {
            entity.insert(BurstOnDeath::new(
                effect,
                burst_count(all, "DeathBurstCount"),
            ));
        }
    }
}

/// `app.property_in_scene::<BurstOnEvent>("BurstOnEvent")`: the object with the
/// [`Emitter`], thrown at the animation event `BurstEvent` names (without one, no
/// component); `EventBurstCount` beside it.
impl crate::FromScene for BurstOnEvent {
    fn from_scene(
        value: &Value,
        all: &Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        let event = all.text("BurstEvent").filter(|event| !event.is_empty());
        if let (Some(event), Some(effect)) = (event, scene.named(value)) {
            let count = burst_count(all, "EventBurstCount");
            entity.insert(BurstOnEvent::new(
                alloc::string::String::from(event),
                effect,
                count,
            ));
        }
    }
}

/// `app.property_in_scene::<FlashOnHit>("FlashOnHit")`: the property is the colour,
/// and `FlashSeconds` beside it how long (0.1 s unless set). The flash goes on every
/// mesh of the object: the object itself if it is drawn, and each drawn thing under
/// it (a Blender object's meshes are its children), all answering the object's hits.
impl crate::FromScene for FlashOnHit {
    fn from_scene(
        value: &Value,
        all: &Properties,
        _: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        let Some(color) = value.color() else {
            return;
        };
        let seconds = all.number("FlashSeconds").unwrap_or(0.1);
        entity.queue(move |mut entity: EntityWorldMut| {
            let hit = entity.id();
            entity.world_scope(|world| {
                let mut drawn = alloc::vec::Vec::new();
                let mut open = alloc::vec![hit];
                while let Some(next) = open.pop() {
                    if world.get::<Mesh3d>(next).is_some() {
                        drawn.push(next);
                    }
                    if let Some(children) = world.get::<Children>(next) {
                        open.extend(children.iter());
                    }
                }
                for mesh in drawn {
                    world
                        .entity_mut(mesh)
                        .insert(FlashOnHit::new(color, seconds).of(hit));
                }
            });
        });
    }
}

/// `app.property::<DespawnWhenFinished<Emitter>>("DespawnWhenFinished")` (or of a
/// `SoundEmitter`, a `SpriteAnimation`, a `Delay`): switched on, the object is removed
/// once the `T` beside it is over.
impl<T: Finishes> crate::FromProperty for DespawnWhenFinished<T> {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        value.is_on().then(DespawnWhenFinished::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::damage::testing::{frame, world};
    use crate::damage::{Damage, Health};
    use ps2_audio::Sound;

    const FRAME: f32 = 1.0 / 60.0;
    const FIRE: u8 = 3;

    fn hit(target: Entity, damage: Damage) -> HitLanded {
        HitLanded {
            attacker: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            target,
            collider: target,
            damage,
            point: Vec3::new(1.0, 2.0, 3.0),
            normal: Vec3::X,
        }
    }

    fn with_sound() -> (World, SoundId) {
        let mut world = world();
        let mut audio = Audio::default();
        let sound = audio.add(Sound::tone(440, 500, 200));
        world.insert_resource(audio);
        (world, sound)
    }

    #[test]
    fn which_hits_are_answered() {
        let (me, other) = (Entity::from_raw_u32(7).unwrap(), Entity::PLACEHOLDER);
        let blow = hit(me, Damage::new(8.0).of_kind(FIRE));
        assert!(HitWhen::ANY.matches(&blow, me));
        assert!(!HitWhen::ANY.matches(&blow, other));
        assert!(HitWhen::ANY.at_least(8.0).matches(&blow, me));
        assert!(!HitWhen::ANY.at_least(8.5).matches(&blow, me));
        assert!(HitWhen::ANY.of_kind(FIRE).matches(&blow, me));
        assert!(!HitWhen::ANY.of_kind(FIRE + 1).matches(&blow, me));
        // The other side: whoever hit, or what it hit with.
        assert!(!HitWhen::ANY.as_attacker().matches(&blow, me));
        let mut landed = blow;
        landed.source = me;
        landed.target = other;
        assert!(HitWhen::ANY.as_attacker().matches(&landed, me));
    }

    #[test]
    fn a_pitch_spread_stays_within_its_share() {
        let cue = Cue::new(with_sound().1).with_pitch_spread(0.1);
        assert_eq!(
            (cue.pitch(-1.0), cue.pitch(0.0), cue.pitch(1.0)),
            (900, 1000, 1100)
        );
    }

    #[test]
    fn a_sound_plays_for_its_own_hits_and_only_those_it_is_for() {
        let (mut world, sound) = with_sound();
        let plain = world.spawn(SoundOnHit::new(sound)).id();
        let picky = world
            .spawn(SoundOnHit::new(sound).when(HitWhen::ANY.of_kind(FIRE).at_least(5.0)))
            .id();
        let child = world.spawn(SoundOnHit::new(sound).of(plain)).id();
        world.flush();
        let played = |world: &World| {
            [plain, picky, child].map(|entity| world.get::<SoundOnHit>(entity).unwrap().played)
        };
        // A plain hit on each: the picky one stays silent.
        world.write_message(hit(plain, Damage::new(10.0)));
        world.write_message(hit(picky, Damage::new(10.0)));
        frame(&mut world, FRAME);
        assert_eq!(played(&world), [1, 0, 1]);
        assert_eq!(world.resource::<Audio>().playing(), 2);
        // Fire, too weak and strong enough.
        world.write_message(hit(picky, Damage::new(4.0).of_kind(FIRE)));
        world.write_message(hit(picky, Damage::new(5.0).of_kind(FIRE)));
        frame(&mut world, FRAME);
        assert_eq!(played(&world), [1, 1, 1]);
        // Nothing more without a hit.
        frame(&mut world, FRAME);
        assert_eq!(played(&world), [1, 1, 1]);
    }

    #[test]
    fn a_death_sounds_once_and_the_dead_go_when_their_time_is_up() {
        let (mut world, sound) = with_sound();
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
        world.flush();
        world.write_message(hit(slow, Damage::new(9.0)));
        world.write_message(hit(quick, Damage::new(9.0)));
        // The frame of the hits: health takes them at its end. Nobody has reacted yet.
        frame(&mut world, FRAME);
        assert!(world.get::<Health>(quick).is_some_and(Health::is_dead));
        assert_eq!(world.resource::<Audio>().playing(), 0);
        // The frame after: both sound; the quick one and the bar are gone.
        frame(&mut world, FRAME);
        assert_eq!(world.resource::<Audio>().playing(), 2);
        assert_eq!(world.get::<SoundOnDeath>(slow).map(|s| s.played), Some(1));
        assert!(world.get_entity(quick).is_err() && world.get_entity(bar).is_err());
        // The slow one: six frames of a sixtieth are a tenth of a second.
        for _ in 0..5 {
            frame(&mut world, FRAME);
            assert!(world.get_entity(slow).is_ok());
        }
        frame(&mut world, FRAME);
        assert!(world.get_entity(slow).is_err());
        assert!(world.get_entity(bystander).is_ok());
        assert_eq!(world.resource::<Audio>().playing(), 2);
    }

    #[test]
    fn something_entering_a_trigger_sounds() {
        let (mut world, sound) = with_sound();
        let door = world.spawn(SoundOnEnter::new(sound)).id();
        let other = world.spawn(SoundOnEnter::new(sound)).id();
        let walker = world.spawn_empty().id();
        world.flush();
        world.write_message(OverlapStarted { a: door, b: walker });
        frame(&mut world, FRAME);
        let played = |entity| world.get::<SoundOnEnter>(entity).map(|sound| sound.played);
        assert_eq!((played(door), played(other)), (Some(1), Some(0)));
    }

    fn sparks(world: &mut World) -> Entity {
        let mut sparks = Emitter::new_3d(32);
        sparks.rate = 0.0;
        sparks.velocity = Vec3::Y * 2.0;
        sparks.spread = crate::Spread::None;
        world.spawn(sparks).id()
    }

    #[test]
    fn a_burst_starts_at_the_hit_and_flies_off_the_surface() {
        let mut world = world();
        let effect = sparks(&mut world);
        let target = world.spawn(BurstOnHit::new(effect, 5)).id();
        let upright = world.spawn(BurstOnHit::new(effect, 3).upright()).id();
        world.flush();
        world.write_message(hit(target, Damage::new(1.0)));
        frame(&mut world, FRAME);
        let emitter = world.get::<Emitter>(effect).unwrap();
        assert_eq!(emitter.live(), 5);
        for particle in emitter.particles() {
            // Born at the point; the frame's own step has not run without a display.
            assert!((particle.position - Vec3::new(1.0, 2.0, 3.0)).length() < 1.0e-4);
            assert!((particle.velocity - Vec3::X * 2.0).length() < 1.0e-4);
        }
        assert_eq!(world.get::<BurstOnHit>(target).map(|b| b.bursts), Some(1));
        // The other one, not turned: upwards, as the emitter says.
        world.write_message(hit(upright, Damage::new(1.0)));
        frame(&mut world, FRAME);
        let emitter = world.get::<Emitter>(effect).unwrap();
        assert_eq!(emitter.live(), 8);
        let last = emitter.particles()[7];
        assert!((last.velocity - Vec3::Y * 2.0).length() < 1.0e-4);
    }

    #[test]
    fn a_death_bursts_where_the_dead_stand() {
        let mut world = world();
        let effect = sparks(&mut world);
        let target = world
            .spawn((
                Health::new(1.0),
                BurstOnDeath::new(effect, 4).with_offset(Vec3::Y),
                DespawnOnDeath::after(0.0),
                Transform::from_xyz(5.0, 0.0, -2.0),
                GlobalTransform::IDENTITY,
            ))
            .id();
        world.flush();
        world.write_message(hit(target, Damage::new(1.0)));
        frame(&mut world, FRAME);
        frame(&mut world, FRAME);
        let emitter = world.get::<Emitter>(effect).unwrap();
        assert_eq!(emitter.live(), 4);
        assert!((emitter.particles()[0].position - Vec3::new(5.0, 1.0, -2.0)).length() < 1.0e-4);
        // It burst although it was despawned in the same frame.
        assert!(world.get_entity(target).is_err());
    }

    fn mesh(color: Color) -> Quad {
        Quad {
            size: bevy_math::Vec2::ONE,
            color,
        }
    }

    #[test]
    fn a_flash_lasts_its_time_and_gives_the_colour_back() {
        const RED: Color = Color(200, 40, 40);
        const WHITE: Color = Color(255, 255, 255);
        let mut world = world();
        let target = world.spawn((mesh(RED), FlashOnHit::new(WHITE, 0.1))).id();
        let part = world
            .spawn((mesh(RED), FlashOnHit::new(WHITE, 0.1).of(target)))
            .id();
        let fireproof = world
            .spawn((
                mesh(RED),
                FlashOnHit::new(WHITE, 0.1).when(HitWhen::ANY.of_kind(FIRE)),
            ))
            .id();
        world.flush();
        world.write_message(hit(target, Damage::new(1.0)));
        world.write_message(hit(fireproof, Damage::new(1.0)));
        let mut colours = alloc::vec::Vec::new();
        for _ in 0..8 {
            frame(&mut world, FRAME);
            colours.push(world.get::<Quad>(target).unwrap().color);
            assert_eq!(
                world.get::<Quad>(part).unwrap().color,
                world.get::<Quad>(target).unwrap().color
            );
            assert_eq!(world.get::<Quad>(fireproof).unwrap().color, RED);
        }
        // Six frames of a sixtieth: a tenth of a second.
        assert_eq!(
            colours,
            [WHITE, WHITE, WHITE, WHITE, WHITE, WHITE, RED, RED]
        );
        let flash = world.get::<FlashOnHit>(target).unwrap();
        assert!(flash.flashes == 1 && !flash.flashing());
        // A hit during a flash starts the time again, and the first colour comes back.
        world.write_message(hit(target, Damage::new(1.0)));
        frame(&mut world, FRAME);
        frame(&mut world, FRAME);
        world.write_message(hit(target, Damage::new(1.0)));
        let mut white = 2;
        loop {
            frame(&mut world, FRAME);
            if world.get::<Quad>(target).unwrap().color == RED {
                break;
            }
            white += 1;
        }
        assert_eq!(white, 2 + 6);
    }

    #[test]
    fn a_knock_pushes_away_from_the_hit_and_comes_to_rest() {
        let mut world = world();
        let target = world
            .spawn((KnockOnHit::new(0.5), Transform::IDENTITY))
            .id();
        let carried = world
            .spawn((KnockOnHit::new(1.0).carried(), Transform::IDENTITY))
            .id();
        world.flush();
        // A knock of 4 from +x: pushed towards −x at 2 metres a second.
        world.write_message(hit(target, Damage::new(1.0).with_knock(4.0)));
        world.write_message(hit(carried, Damage::new(1.0).with_knock(4.0)));
        frame(&mut world, FRAME);
        let knock = *world.get::<KnockOnHit>(target).unwrap();
        assert!(knock.velocity.x < -1.5 && knock.velocity.x > -2.0);
        let moved = world.get::<Transform>(target).unwrap().translation;
        assert!((moved - Vec3::NEG_X * 2.0 * FRAME).length() < 1.0e-5);
        for _ in 0..120 {
            frame(&mut world, FRAME);
        }
        // About speed ÷ drag: a quarter of a metre, and then still.
        let place = world.get::<Transform>(target).unwrap().translation;
        assert!((place.x + 0.25).abs() < 0.03 && place.y == 0.0 && place.z == 0.0);
        assert_eq!(
            world.get::<KnockOnHit>(target).unwrap().velocity,
            Vec3::ZERO
        );
        // The carried one felt the push and was left where it was.
        assert_eq!(
            world.get::<Transform>(carried).unwrap().translation,
            Vec3::ZERO
        );
    }

    #[test]
    fn what_is_finished_removes_itself() {
        let mut world = world();
        let timed = world
            .spawn((Delay::new(0.05), DespawnWhenFinished::delay()))
            .id();
        let kept = world.spawn(Delay::new(0.05)).id();
        let mut burst = Emitter::new_3d(8);
        burst.rate = 0.0;
        burst.burst(3);
        let particles = world.spawn((burst, DespawnWhenFinished::particles())).id();
        world.flush();
        frame(&mut world, FRAME);
        assert!(world.get_entity(timed).is_ok() && world.get_entity(particles).is_ok());
        // The burst's particles are gone (cleared here: no display, so no emitter job).
        world.get_mut::<Emitter>(particles).unwrap().clear();
        for _ in 0..4 {
            frame(&mut world, FRAME);
        }
        assert!(world.get_entity(timed).is_err() && world.get_entity(particles).is_err());
        assert!(world.get_entity(kept).is_ok());
    }

    #[test]
    fn blender_properties_make_a_push_and_a_clean_up() {
        use crate::FromProperty;
        use alloc::string::String;
        let all = Properties(alloc::vec![
            (String::from("KnockDrag"), Value::Number(4.0)),
            (String::from("HitKind"), Value::Number(2.0)),
            (String::from("MinDamage"), Value::Number(5.0)),
        ]);
        let knock = KnockOnHit::from_property(&Value::Number(1.5), &all).unwrap();
        let when = HitWhen::ANY.of_kind(2).at_least(5.0);
        assert_eq!(knock, KnockOnHit::new(1.5).with_drag(4.0).when(when));
        let plain = KnockOnHit::from_property(&Value::Number(1.0), &Properties::default());
        assert_eq!(plain, Some(KnockOnHit::new(1.0)));
        let text = Value::Text(String::from("hard"));
        assert!(KnockOnHit::from_property(&text, &all).is_none());
        let gone = DespawnOnDeath::from_property(&Value::Number(0.5), &all);
        assert_eq!(gone, Some(DespawnOnDeath::after(0.5)));
        assert!(DespawnOnDeath::from_property(&text, &all).is_none());
    }

    #[test]
    fn reactions_that_name_things_from_properties() {
        use crate::FromProperty;
        use crate::properties::place_for_test;
        use alloc::string::String;
        let text = |text: &str| Value::Text(String::from(text));
        let (mut world, sound) = with_sound();
        // (The file is not read twice: the name is already known.)
        world.insert_resource(NamedSounds(alloc::vec![(
            String::from("sounds/hit"),
            Some(sound)
        )]));
        let sparks = world.spawn_empty().id();
        let scene = [("Sparks", sparks)];
        let all = Properties(alloc::vec![
            (String::from("SoundOnHit"), text("sounds/hit")),
            (String::from("HitSoundVolume"), Value::Number(128.0)),
            (String::from("SoundOnDeath"), text("sounds/hit")),
            (String::from("SoundOnEvent"), text("sounds/hit")),
            (String::from("SoundEvent"), text("step")),
            (String::from("SoundOnEnter"), text("sounds/none")),
            (String::from("BurstOnHit"), text("Sparks")),
            (String::from("HitBurstCount"), Value::Number(12.0)),
            (String::from("BurstOnDeath"), text("Sparks")),
            (String::from("BurstOnEvent"), text("Sparks")),
            (String::from("BurstEvent"), text("land")),
            (String::from("FlashOnHit"), text("1 0 0")),
            (String::from("FlashSeconds"), Value::Number(0.25)),
        ]);
        let pot = world.spawn_empty().id();
        place_for_test::<SoundOnHit>(&mut world, pot, "SoundOnHit", &all, &scene);
        place_for_test::<SoundOnDeath>(&mut world, pot, "SoundOnDeath", &all, &scene);
        place_for_test::<SoundOnEvent>(&mut world, pot, "SoundOnEvent", &all, &scene);
        place_for_test::<SoundOnEnter>(&mut world, pot, "SoundOnEnter", &all, &scene);
        assert_eq!(
            world.get::<SoundOnHit>(pot).unwrap().cue,
            Cue::new(sound).with_volume(128)
        );
        assert_eq!(world.get::<SoundOnDeath>(pot).unwrap().cue, Cue::new(sound));
        let on_event = world.get::<SoundOnEvent>(pot).unwrap();
        assert_eq!((&*on_event.event, on_event.cue), ("step", Cue::new(sound)));
        // A file that is not there: no component, and the name is not tried again.
        assert!(world.get::<SoundOnEnter>(pot).is_none());
        assert_eq!(world.resource::<NamedSounds>().0.len(), 2);

        place_for_test::<BurstOnHit>(&mut world, pot, "BurstOnHit", &all, &scene);
        place_for_test::<BurstOnDeath>(&mut world, pot, "BurstOnDeath", &all, &scene);
        place_for_test::<BurstOnEvent>(&mut world, pot, "BurstOnEvent", &all, &scene);
        assert_eq!(
            world.get::<BurstOnHit>(pot),
            Some(&BurstOnHit::new(sparks, 12))
        );
        assert_eq!(
            world.get::<BurstOnDeath>(pot),
            Some(&BurstOnDeath::new(sparks, 8))
        );
        let on_event = world.get::<BurstOnEvent>(pot).unwrap();
        assert_eq!(
            (&*on_event.event, on_event.effect, on_event.count),
            ("land", sparks, 8)
        );
        // Without the emitter's object, or without the event's name: nothing.
        let other = world.spawn_empty().id();
        place_for_test::<BurstOnHit>(&mut world, other, "BurstOnHit", &all, &[]);
        let no_event = Properties(alloc::vec![(String::from("BurstOnEvent"), text("Sparks"))]);
        place_for_test::<BurstOnEvent>(&mut world, other, "BurstOnEvent", &no_event, &scene);
        assert!(world.get::<BurstOnHit>(other).is_none());
        assert!(world.get::<BurstOnEvent>(other).is_none());

        // The flash: on each mesh under the object, for the object's hits.
        let mesh = |world: &mut World, parent: Entity| {
            let id = world
                .resource_mut::<crate::Meshes>()
                .add(crate::Mesh::cube(1.0));
            world
                .spawn((Mesh3d::new(id, Color(10, 20, 30)), ChildOf(parent)))
                .id()
        };
        world.insert_resource(crate::Meshes::default());
        let (lid, body) = (mesh(&mut world, pot), mesh(&mut world, pot));
        let empty = world.spawn(ChildOf(pot)).id();
        place_for_test::<FlashOnHit>(&mut world, pot, "FlashOnHit", &all, &scene);
        for part in [lid, body] {
            let flash = world.get::<FlashOnHit>(part).unwrap();
            assert_eq!(
                (flash.color, flash.seconds, flash.of),
                (Color(255, 0, 0), 0.25, Some(pot))
            );
        }
        assert!(world.get::<FlashOnHit>(pot).is_none());
        assert!(world.get::<FlashOnHit>(empty).is_none());

        assert!(DespawnWhenFinished::<Delay>::from_property(&Value::Number(1.0), &all).is_some());
        assert!(DespawnWhenFinished::<Delay>::from_property(&Value::Number(0.0), &all).is_none());
    }
}
