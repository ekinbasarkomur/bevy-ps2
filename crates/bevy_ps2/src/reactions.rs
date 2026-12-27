//! Reactions: what a thing does when something happens to it, said with a component
//! instead of a system of the game.
//!
//! - a sound: [`SoundOnHit`], [`SoundOnEvent`] (a moment of an animation: a footstep,
//!   a swing), [`SoundOnEnter`] (something enters a trigger);
//! - particles: [`BurstOnHit`] (sparks at the point of the hit, thrown off the
//!   surface), [`BurstOnEvent`] (dust at a foot);
//! - [`FlashOnHit`]: its colour changes for a moment;
//! - clean-up: [`DespawnWhenFinished`] (a one-shot sound, burst, sprite animation or
//!   delay that removes its entity when it is over).
//!
//! Each listens to a message the engine already sends ([`HitLanded`],
//! [`AnimationEvent`], [`OverlapStarted`]) and reacts for its own entity, or for
//! another one it names (`of`): so a thing can have several reactions of one kind, each
//! on a child entity of its own.
//!
//! These are the ones that are only what is seen and heard of something the engine
//! itself reports. What answers a *rule* of the game (a death, the push of a hit) is
//! not here: the example library `crates/rules` has `SoundOnDeath`, `BurstOnDeath`,
//! `DespawnOnDeath` and `KnockOnHit`, written the same way on [`Cue`], [`burst_at`] and
//! [`HitWhen`], which are public for that.
//!
//! The reactions run after the game's `Update`, before transforms are passed down, and
//! hear what was sent up to then: a hit of one frame is answered in the next, the same
//! frame a system of the game in `Update` would read it.
//!
//! Each kind has a job of its own, put on the list by its component's `on_add` hook: a
//! game has the code of the kinds it uses and of no other. They only read messages.
//!
//! Every function here is `#[inline]`: see the note at the top of `hits.rs`.
//!
//! `docs/hits.md` has the guide, in "Reactions".
use crate::Color;
use crate::animation::AnimationEvent;
use crate::audio::{Audio, SoundEmitter};
use crate::collide::OverlapStarted;
use crate::damage::{self, HitLanded};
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

/// Half a millisecond: a wait of an eighth of a second at 60 frames a second is over
/// after the frames it should take, not one more because the last bit of the additions
/// fell the other way.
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

/// Which hits a reaction answers: a part of [`SoundOnHit`], [`BurstOnHit`] and
/// [`FlashOnHit`], and of a reaction of the game's own. The default: every hit on the
/// entity.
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
///     Collider::sphere(0.5),
///     SoundOnHit::new(Cue::new(sounds.thud).with_pitch_spread(0.1)),
///     Transform::IDENTITY,
/// ));
/// ```
///
/// A hit is answered whether or not the game's rules made anything of it: a target
/// that is safe for a moment after a hit still sounds. (To answer only what hurt, read
/// the message the game's health sends, in a system.)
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

/// Plays a sound each time the entity's animation plays through the event of this
/// name: a footstep, the swish of a swing. The entity is the one with the
/// [`AnimationPlayer`](crate::AnimationPlayer) or anything under it (an object of the
/// figure, where a property from Blender puts this component). The one with the player
/// needs [`AnimationEvents`](crate::AnimationEvents) for its events to be sent at all.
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
    /// Whose events, when not this entity's own or those of the figure it is a part of.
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

/// Whether the events of `figure` are those `entity` answers: the ones of `of`, or
/// else its own or those of the figure it is a part of.
#[inline]
fn is_about(figure: Entity, entity: Entity, of: Option<Entity>, parents: &Query<&ChildOf>) -> bool {
    match of {
        Some(of) => of == figure,
        None => crate::hitbox::is_under(entity, figure, parents),
    }
}

fn enlist_sound_on_event(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<SoundOnEvent>(&mut world, sound_on_event);
}

type EventSounds<'w, 's> = (
    MessageReader<'w, 's, AnimationEvent>,
    Res<'w, Scenes>,
    Query<'w, 's, (Entity, &'static mut SoundOnEvent)>,
    Query<'w, 's, &'static ChildOf>,
    ResMut<'w, Audio>,
    Local<'s, Rng>,
);

fn sound_on_event(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<EventSounds>(
        world,
        state,
        |(mut events, scenes, mut sounds, parents, mut audio, mut chance)| {
            for event in events.read() {
                let name = scenes.event_name(event);
                for (entity, mut sound) in &mut sounds {
                    if sound.event == name
                        && is_about(event.entity, entity, sound.of, &parents)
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
    /// Where the burst starts, when not at this entity (or at `of`, if that is set).
    pub at: Option<Entity>,
    /// Whose events, when not this entity's own or those of the figure it is a part of.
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
    Query<'w, 's, &'static ChildOf>,
    Query<'w, 's, &'static GlobalTransform>,
    Query<'w, 's, &'static mut Emitter>,
);

fn burst_on_event(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<EventBursts>(
        world,
        state,
        |(mut events, scenes, mut bursts, parents, places, mut emitters)| {
            for event in events.read() {
                let name = scenes.event_name(event);
                for (entity, mut burst) in &mut bursts {
                    if burst.event != name || !is_about(event.entity, entity, burst.of, &parents) {
                        continue;
                    }
                    let ours = burst.of.unwrap_or(entity);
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
    use crate::damage::Damage;
    use crate::damage::testing::{frame, world};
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
    fn an_event_is_answered_by_the_figure_and_by_every_object_under_it() {
        let mut world = World::new();
        // What a scene from Blender is: the root with the player, objects under it.
        let figure = world.spawn_empty().id();
        let arm = world.spawn(ChildOf(figure)).id();
        let hand = world.spawn(ChildOf(arm)).id();
        let other = world.spawn_empty().id();
        let about = |world: &mut World, entity: Entity, of: Option<Entity>| {
            let mut state = bevy_ecs::system::SystemState::<Query<&ChildOf>>::new(world);
            is_about(figure, entity, of, &state.get(world).unwrap())
        };
        for part in [figure, arm, hand] {
            assert!(about(&mut world, part, None));
        }
        assert!(!about(&mut world, other, None));
        // `of` says whose, whoever stands where.
        assert!(about(&mut world, other, Some(figure)));
        assert!(!about(&mut world, hand, Some(other)));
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
            (String::from("SoundOnEvent"), text("sounds/hit")),
            (String::from("SoundEvent"), text("step")),
            (String::from("SoundOnEnter"), text("sounds/none")),
            (String::from("BurstOnHit"), text("Sparks")),
            (String::from("HitBurstCount"), Value::Number(12.0)),
            (String::from("BurstOnEvent"), text("Sparks")),
            (String::from("BurstEvent"), text("land")),
            (String::from("FlashOnHit"), text("1 0 0")),
            (String::from("FlashSeconds"), Value::Number(0.25)),
        ]);
        let pot = world.spawn_empty().id();
        place_for_test::<SoundOnHit>(&mut world, pot, "SoundOnHit", &all, &scene);
        place_for_test::<SoundOnEvent>(&mut world, pot, "SoundOnEvent", &all, &scene);
        place_for_test::<SoundOnEnter>(&mut world, pot, "SoundOnEnter", &all, &scene);
        assert_eq!(
            world.get::<SoundOnHit>(pot).unwrap().cue,
            Cue::new(sound).with_volume(128)
        );
        let on_event = world.get::<SoundOnEvent>(pot).unwrap();
        assert_eq!((&*on_event.event, on_event.cue), ("step", Cue::new(sound)));
        // A file that is not there: no component, and the name is not tried again.
        assert!(world.get::<SoundOnEnter>(pot).is_none());
        assert_eq!(world.resource::<NamedSounds>().0.len(), 2);

        place_for_test::<BurstOnHit>(&mut world, pot, "BurstOnHit", &all, &scene);
        place_for_test::<BurstOnEvent>(&mut world, pot, "BurstOnEvent", &all, &scene);
        assert_eq!(
            world.get::<BurstOnHit>(pot),
            Some(&BurstOnHit::new(sparks, 12))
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
