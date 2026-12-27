//! Animation from a state machine: a table from a game's state to the animation that
//! goes with it.
//!
//! A game keeps what each character is doing in a component of its own, an enum
//! (`Idle`, `Walk`, `Run`, `Jump { .. }`): its state machine. An [`AnimateByState<S>`]
//! on the same entity says which animation each state plays, how fast, whether it
//! repeats and how long the change takes; the plugin then starts the right one whenever
//! the state changes, cross-fading with the entity's [`AnimationBlend`]. No system of
//! the game touches the [`AnimationPlayer`].
//!
//! A table can drive a layer of the entity's [`AnimationLayers`] instead of the whole
//! body, so two state machines animate one character: the legs by what it does
//! (`AnimateByState<Move>`), the upper body by whether it aims
//! (`AnimateByState<Upper>` on a masked layer).
//!
//! [`SpriteAnimByState<S>`] is the same for a 2D sprite: a table from a state to frames
//! of the sheet a [`SpriteAnimation`] shows.
//!
//! Both are jobs (see [`crate::jobs`]), made for each state type a game uses: a game
//! that names neither has none of this code. Every function here is `#[inline]`, so
//! that it is compiled only into a game that uses it (see the top of `hits.rs`).
use crate::animation::AnimationBlend;
use crate::jobs::{self, State};
use crate::layers::{AnimationLayers, BoneMask};
use crate::scene::{AnimationPlayer, SceneId, Scenes};
use crate::sheet::{Frames, SpriteAnimation};
use crate::tween::Repeat;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use core::marker::PhantomData;
use core::time::Duration;

/// A state that a table can be looked up by: gives each state a number of its own.
///
/// For an enum without data, the number is the variant:
///
/// ```ignore
/// #[derive(Component, Clone, Copy, PartialEq, Eq)]
/// enum Move { Idle, Walk, Run, Jump }
///
/// impl StateKey for Move {
///     fn key(&self) -> u32 { *self as u32 }
/// }
/// ```
///
/// A state that carries data chooses what counts as "another state": here a jump is
/// one state however fast it rises, so its animation is not started again as `speed`
/// changes.
///
/// ```ignore
/// #[derive(Component)]
/// enum Doing { Standing, Jumping { speed: f32 }, Climbing(Climb) }
///
/// impl StateKey for Doing {
///     fn key(&self) -> u32 {
///         match self {
///             Doing::Standing => 0,
///             Doing::Jumping { .. } => 1,
///             Doing::Climbing(_) => 2,
///         }
///     }
/// }
/// ```
pub trait StateKey: Component {
    /// The state's number. Two values with the same number are the same state to a
    /// table: going from one to the other starts nothing.
    fn key(&self) -> u32;
}

/// Which animation an entry of an [`AnimateByState`] table plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipName {
    /// By its name in Blender; looked up in the entity's scene once
    /// ([`Scenes::animation`]).
    Named(&'static str),
    /// By its number, from [`Scenes::animation`].
    Number(usize),
    /// None: the state stops what the table drives. On the body, the player stops and
    /// the bones stay as they are; on a layer, the layer fades out to the pose under
    /// it.
    Off,
}

/// One entry of an [`AnimateByState`] table: what a state plays, and how.
///
/// ```ignore
/// StateClip::named("Run").with_speed(1.2).with_blend(0.15)
/// StateClip::named("Jump").once()
/// StateClip::named("Walk").paced()                  // speed × the table's `pace`
/// StateClip::named("Aim").on_layer(0, BoneMask::from_bone("Torso"))
/// StateClip::named("Vault").driven().once()         // the game sets its time
/// StateClip::off()                                  // this state plays nothing
/// ```
///
/// A plain name is an entry too: `table.with(Move::Idle, "Idle")`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateClip {
    /// The animation.
    pub clip: ClipName,
    /// Its speed: 1 is normal, 2 twice as fast. 1 unless set.
    pub speed: f32,
    /// Start over at the end (true, the default) or stop on the last pose.
    pub repeat: bool,
    /// Seconds the change to this state takes: a cross-fade on the body, the weight
    /// eased on a layer. 0 switches at once. `None` (the default) is the table's own
    /// [`AnimateByState::blend`].
    pub blend: Option<f32>,
    /// Multiply the speed by the table's [`AnimateByState::pace`], every frame: a walk
    /// that steps as fast as the character moves.
    pub paced: bool,
    /// Play on this layer slot of the entity's [`AnimationLayers`], on the bones of
    /// this mask, and not on the whole body. `None` (the default) is the table's own
    /// ([`AnimateByState::on_layer`]), or the body if the table has none.
    pub layer: Option<(usize, BoneMask)>,
    /// On a layer: the weight the layer is brought to (1 unless set).
    pub weight: f32,
    /// The game sets its time: the animation shows the pose at the table's
    /// [`AnimateByState::time`] and the engine never moves it on (`speed` and `paced`
    /// are not used). See [`StateClip::driven`].
    pub driven: bool,
}

impl StateClip {
    /// The animation called `name` in Blender, at normal speed, repeating.
    pub const fn named(name: &'static str) -> Self {
        Self::of(ClipName::Named(name))
    }

    /// The animation with this number ([`Scenes::animation`]).
    pub const fn number(animation: usize) -> Self {
        Self::of(ClipName::Number(animation))
    }

    /// No animation: see [`ClipName::Off`].
    pub const fn off() -> Self {
        Self::of(ClipName::Off)
    }

    const fn of(clip: ClipName) -> Self {
        StateClip {
            clip,
            speed: 1.0,
            repeat: true,
            blend: None,
            paced: false,
            layer: None,
            weight: 1.0,
            driven: false,
        }
    }

    /// At this speed.
    pub const fn with_speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Played once, stopping on its last pose (a jump, a hit).
    pub const fn once(mut self) -> Self {
        self.repeat = false;
        self
    }

    /// The change to this state takes `seconds` (0: at once).
    pub const fn with_blend(mut self, seconds: f32) -> Self {
        self.blend = Some(seconds);
        self
    }

    /// Its speed follows the table's [`AnimateByState::pace`].
    pub const fn paced(mut self) -> Self {
        self.paced = true;
        self
    }

    /// Played on layer `slot` of the entity's [`AnimationLayers`], on the bones of
    /// `mask`.
    pub const fn on_layer(mut self, slot: usize, mask: BoneMask) -> Self {
        self.layer = Some((slot, mask));
        self
    }

    /// On a layer: brought to this weight (0..1) and not to 1.
    pub const fn with_weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }

    /// The game sets its time. The table switches to the animation and cross-fades to
    /// it as to any other, but never plays it: every frame it shows the pose at the
    /// table's [`AnimateByState::time`], in seconds from the animation's start, which
    /// the game writes. For a move tied to the game's own clock or to a place: a
    /// vault that follows the body over the wall, a pull-up, a door pushed open, an
    /// attack whose hit must fall in an exact frame.
    ///
    /// ```ignore
    /// .with(Move::Vault, StateClip::named("Vault").driven().once())
    ///
    /// // In `Update`, while it vaults: as far through the animation as the body is
    /// // over the wall.
    /// by_state.time = vault.progress * VAULT_SECONDS;
    /// ```
    ///
    /// A time past the animation's end shows its last pose with [`once`](Self::once)
    /// and goes round again without. None of the animation's events is sent: nothing
    /// plays through them.
    pub const fn driven(mut self) -> Self {
        self.driven = true;
        self
    }
}

impl From<&'static str> for StateClip {
    fn from(name: &'static str) -> Self {
        StateClip::named(name)
    }
}

impl From<usize> for StateClip {
    fn from(animation: usize) -> Self {
        StateClip::number(animation)
    }
}

/// An entry with its state's number and its animation's, once looked up.
#[derive(Clone, Copy, Debug)]
struct Entry {
    key: u32,
    clip: StateClip,
    number: Option<usize>,
}

/// The table itself, whatever the state type: all the work is done here, once for
/// every state type of a game.
#[derive(Clone, Debug)]
struct Table {
    entries: Vec<Entry>,
    blend: f32,
    layer: Option<(usize, BoneMask)>,
    /// The state the animation was last set for.
    now: Option<u32>,
    /// The layer slot that state plays on, if it is on a layer.
    slot: Option<usize>,
    /// The scene the entries' names were looked up in.
    scene: Option<SceneId>,
}

/// What [`Table::apply`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Applied {
    /// The state is the one already playing.
    Same,
    /// The state changed and its entry was started.
    Started,
    /// The state changed and the table has no entry for it: nothing was touched.
    NoEntry,
    /// The entry plays on a layer and the entity has no [`AnimationLayers`].
    NoLayers,
}

impl Table {
    fn find(&self, key: u32) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.key == key)
    }

    /// Looks the entries' names up in `scene`, unless that is done.
    fn resolve(&mut self, scene: SceneId, scenes: &Scenes) {
        if self.scene == Some(scene) {
            return;
        }
        for entry in &mut self.entries {
            entry.number = match entry.clip.clip {
                ClipName::Named(name) => scenes.animation(scene, name),
                ClipName::Number(number) => Some(number),
                ClipName::Off => None,
            };
        }
        self.scene = Some(scene);
    }

    /// Sets the animation for the state numbered `key`: starts its entry if the state
    /// is not the one playing, and keeps the speed of what plays at the entry's (times
    /// `pace` if it is paced).
    fn apply(
        &mut self,
        key: u32,
        pace: f32,
        player: &mut AnimationPlayer,
        blend: Option<&mut AnimationBlend>,
        mut layers: Option<&mut AnimationLayers>,
    ) -> Applied {
        let changed = self.now != Some(key);
        let Some(entry) = self.find(key).copied() else {
            self.now = Some(key);
            return if changed {
                Applied::NoEntry
            } else {
                Applied::Same
            };
        };
        let clip = entry.clip;
        // (A driven entry stands still between the times the game gives it.)
        let speed = match (clip.driven, clip.paced) {
            (true, _) => 0.0,
            (false, true) => clip.speed * pace,
            (false, false) => clip.speed,
        };
        let seconds = clip.blend.unwrap_or(self.blend).max(0.0);
        let target = clip.layer.or(self.layer);
        if !changed {
            // The same state: only the speed follows.
            let Some(number) = entry.number else {
                return Applied::Same;
            };
            match target {
                Some((slot, _)) => {
                    if let Some(layer) = layers.and_then(|layers| layers.get_mut(slot))
                        && layer.animation() == Some(number)
                        && layer.speed != speed
                    {
                        layer.speed = speed;
                    }
                }
                None => {
                    if let Some(blend) = blend
                        && blend.animation() == Some(number)
                        && blend.fading()
                        && blend.speed != speed
                    {
                        blend.speed = speed;
                    }
                    // (Also once a cross-fade has arrived: the player then plays the
                    // entry's animation with the speed and repeat it had before.)
                    if player.playing() == Some(number)
                        && (player.speed != speed || player.repeat != clip.repeat)
                    {
                        (player.speed, player.repeat) = (speed, clip.repeat);
                    }
                }
            }
            return Applied::Same;
        }
        if target.is_some() && layers.is_none() {
            // Tried again every frame, until the entity has its layers.
            return Applied::NoLayers;
        }
        // The state before played on a layer that this one does not: that layer goes.
        if let Some(old) = self.slot
            && target.map(|(slot, _)| slot) != Some(old)
            && let Some(layer) = layers.as_deref_mut().and_then(|l| l.get_mut(old))
        {
            fade(layer, 0.0, seconds);
        }
        match (target, layers) {
            (Some((slot, mask)), Some(layers)) => {
                let layer = layers.slot(slot);
                match entry.number {
                    Some(number) => {
                        // From its beginning, unless the layer still shows it.
                        if layer.weight <= 0.0 {
                            layer.time = 0.0;
                        }
                        layer.play(number).mask(mask);
                        (layer.speed, layer.repeat) = (speed, clip.repeat);
                        fade(layer, clip.weight, seconds);
                    }
                    None => fade(layer, 0.0, seconds),
                }
            }
            _ => match entry.number {
                Some(number) => {
                    switch(player, blend, number, seconds, speed, clip.repeat);
                }
                None if clip.clip == ClipName::Off => {
                    if let Some(blend) = blend {
                        blend.clear();
                    }
                    player.stop();
                }
                // (A name the scene does not have: what plays goes on.)
                None => {}
            },
        }
        self.now = Some(key);
        self.slot = target.map(|(slot, _)| slot);
        Applied::Started
    }

    /// [`Table::apply`], and then the time of an entry that is
    /// [`driven`](StateClip::driven): `time` is written wherever the entry's animation
    /// is now, which is the layer it plays on, the blend while a cross-fade to it is
    /// under way, or the player.
    fn apply_at(
        &mut self,
        key: u32,
        pace: f32,
        time: f32,
        player: &mut AnimationPlayer,
        mut blend: Option<&mut AnimationBlend>,
        mut layers: Option<&mut AnimationLayers>,
    ) -> Applied {
        let applied = self.apply(
            key,
            pace,
            player,
            blend.as_deref_mut(),
            layers.as_deref_mut(),
        );
        let Some(entry) = self.find(key).filter(|entry| entry.clip.driven) else {
            return applied;
        };
        let Some(number) = entry.number else {
            return applied;
        };
        let place = match (entry.clip.layer.or(self.layer), blend) {
            (Some((slot, _)), _) => layers
                .and_then(|layers| layers.get_mut(slot))
                .filter(|layer| layer.animation() == Some(number))
                .map(|layer| &mut layer.time),
            (None, Some(blend)) if blend.animation() == Some(number) => Some(&mut blend.time),
            (None, _) if player.playing() == Some(number) => Some(&mut player.time),
            (None, _) => None,
        };
        if let Some(place) = place
            && *place != time
        {
            *place = time;
        }
        applied
    }
}

/// Brings a layer's weight to `weight`, over `seconds` or at once.
fn fade(layer: &mut crate::layers::Layer, weight: f32, seconds: f32) {
    if seconds > 0.0 {
        layer.fade_to(weight, seconds);
    } else {
        layer.hold(weight);
    }
}

/// Makes the body play `animation`: cross-faded over `seconds` if there is a blend to
/// do it with (and something playing to fade from), at once if not.
fn switch(
    player: &mut AnimationPlayer,
    blend: Option<&mut AnimationBlend>,
    animation: usize,
    seconds: f32,
    speed: f32,
    repeat: bool,
) {
    let Some(blend) = blend else {
        if player.playing() != Some(animation) {
            player.play(animation);
        }
        (player.speed, player.repeat) = (speed, repeat);
        return;
    };
    // A blend mixes two animations, and a fade is under way: it cannot go on. The
    // player keeps whichever of the two is nearer to the pose on screen, and the new
    // fade starts from that one.
    if let Some(second) = blend.animation() {
        if blend.fading() && blend.weight >= 0.5 {
            player.animation = Some(second);
            player.time = blend.time;
            (player.speed, player.repeat) = (blend.speed, blend.repeat);
        }
        blend.clear();
    }
    if player.playing() == Some(animation) {
        (player.speed, player.repeat) = (speed, repeat);
    } else if seconds > 0.0 && player.playing().is_some() {
        (blend.speed, blend.repeat) = (speed, repeat);
        blend.cross_fade(animation, seconds);
    } else {
        player.play(animation);
        (player.speed, player.repeat) = (speed, repeat);
    }
}

/// Plays the animation that goes with the state `S` on the same entity: a table from
/// each state to an animation of the entity's scene. Put it on the entity with the
/// [`AnimationPlayer`] (the root a scene was spawned under), beside the state.
///
/// ```ignore
/// #[derive(Component, Clone, Copy, PartialEq, Eq)]
/// enum Move { Idle, Walk, Run, Jump }
/// impl StateKey for Move {
///     fn key(&self) -> u32 { *self as u32 }
/// }
///
/// let hero = commands.spawn((
///     Move::Idle,
///     AnimationBlend::new(),              // for the cross-fades
///     AnimateByState::<Move>::new()
///         .with(Move::Idle, "Idle")
///         .with(Move::Walk, StateClip::named("Walk").paced())
///         .with(Move::Run, StateClip::named("Run").with_blend(0.15))
///         .with(Move::Jump, StateClip::named("Jump").once().with_blend(0.1)),
///     Transform::default(),
/// )).id();
/// scenes.spawn_under(character, hero, &mut commands);
///
/// // From now on a game only writes the state:
/// *state = Move::Run;
/// ```
///
/// Each frame, after the game's `Update` systems, the state's number
/// ([`StateKey::key`]) is compared with the one the animation was last set for. Only
/// when it differs is anything started, so writing the same state again (every frame,
/// if that is simpler) restarts nothing. The change cross-fades over the entry's
/// `blend` seconds (the table's [`blend`](AnimateByState::blend) if it has none) when
/// the entity has an [`AnimationBlend`]; without one, or at 0 seconds, the player
/// switches at once. A state that is not in the table changes nothing: what plays
/// goes on.
///
/// With [`AnimateByState::on_layer`] (or [`StateClip::on_layer`] on single entries)
/// the table drives a layer of the entity's [`AnimationLayers`] instead: the state's
/// animation plays on the masked bones, its weight eased in over the blend time, and
/// [`StateClip::off`] eases it out again. An entity can have several tables, one for
/// each state type: one for the body, one for each layer.
#[derive(Component)]
#[component(on_add = enlist_states::<S>)]
pub struct AnimateByState<S: StateKey> {
    table: Table,
    /// What the speed of [`paced`](StateClip::paced) entries is multiplied by; 1
    /// unless the game writes it. Write how fast the character moves over the speed
    /// its walk was made for, every frame if you like, and the feet keep up with the
    /// ground.
    pub pace: f32,
    /// The seconds into its animation that a [`driven`](StateClip::driven) entry
    /// shows; 0 unless the game writes it. The table reads it each frame after the
    /// game's `Update` systems and before the pose is made: what `Update` wrote is
    /// what the frame shows.
    pub time: f32,
    state: PhantomData<fn() -> S>,
}

impl<S: StateKey> Default for AnimateByState<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: StateKey> AnimateByState<S> {
    /// How long a change of state takes unless the table or the entry says: 0.2 s.
    pub const BLEND: f32 = 0.2;

    /// An empty table: add its entries with [`AnimateByState::with`].
    pub fn new() -> Self {
        AnimateByState {
            table: Table {
                entries: Vec::new(),
                blend: Self::BLEND,
                layer: None,
                now: None,
                slot: None,
                scene: None,
            },
            pace: 1.0,
            time: 0.0,
            state: PhantomData,
        }
    }

    /// Adds an entry: in `state` (any value of it, if it carries data), play `clip`.
    /// A name is enough (`"Walk"`), a [`StateClip`] says more. A second entry for the
    /// same state replaces the first.
    pub fn with(self, state: S, clip: impl Into<StateClip>) -> Self {
        self.with_key(state.key(), clip)
    }

    /// The same by the state's number ([`StateKey::key`]), for a state whose values
    /// are not easily made.
    pub fn with_key(mut self, key: u32, clip: impl Into<StateClip>) -> Self {
        self.set_key(key, clip.into());
        self
    }

    /// The table's own blend time, for entries without one: `seconds` (0: at once).
    pub fn with_blend(mut self, seconds: f32) -> Self {
        self.table.blend = seconds;
        self
    }

    /// The whole table plays on layer `slot` of the entity's [`AnimationLayers`], on
    /// the bones of `mask` (an entry with a layer of its own keeps it).
    pub fn on_layer(mut self, slot: usize, mask: BoneMask) -> Self {
        self.table.layer = Some((slot, mask));
        self
    }

    /// Adds or replaces the entry of `state` while the game runs. If that is the state
    /// playing, the new entry starts at the next change (or after
    /// [`AnimateByState::restart`]).
    pub fn set(&mut self, state: &S, clip: impl Into<StateClip>) {
        self.set_key(state.key(), clip.into());
    }

    fn set_key(&mut self, key: u32, clip: StateClip) {
        let entry = Entry {
            key,
            clip,
            number: None,
        };
        match self.table.entries.iter_mut().find(|e| e.key == key) {
            Some(old) => *old = entry,
            None => self.table.entries.push(entry),
        }
        // (Names are looked up again.)
        self.table.scene = None;
    }

    /// The entry of `state`, if the table has one.
    pub fn get(&self, state: &S) -> Option<&StateClip> {
        self.table.find(state.key()).map(|entry| &entry.clip)
    }

    /// The table's blend time (see [`AnimateByState::with_blend`]).
    pub fn blend(&self) -> f32 {
        self.table.blend
    }

    /// The number ([`StateKey::key`]) of the state the animation was last set for;
    /// `None` before the first.
    pub fn current(&self) -> Option<u32> {
        self.table.now
    }

    /// The number of the animation the state `state` plays in the entity's scene, once
    /// the table has run a frame: `None` before that, for a state without an entry,
    /// for [`StateClip::off`] and for a name the scene does not have.
    pub fn animation(&self, state: &S) -> Option<usize> {
        self.table.find(state.key()).and_then(|entry| entry.number)
    }

    /// Starts the current state's entry again next frame, as if the state had just
    /// been entered: a second jump straight after the first.
    pub fn restart(&mut self) {
        self.table.now = None;
    }
}

fn enlist_states<S: StateKey>(mut world: DeferredWorld, _: HookContext) {
    // After the plugin's own animation job and before the blends' and the layers', so
    // that a blend or a layer started here is posed in the same frame.
    jobs::enlist_first::<AnimateByState<S>>(&mut world, jobs::ROTATE, run_states::<S>);
}

type Animated<'w, 's, S> = (
    Res<'w, Scenes>,
    Query<
        'w,
        's,
        (
            &'static S,
            &'static mut AnimateByState<S>,
            &'static mut AnimationPlayer,
            Option<&'static mut AnimationBlend>,
            Option<&'static mut AnimationLayers>,
        ),
    >,
);

/// Sets the animation of every entity with a state `S` and a table for it.
fn run_states<S: StateKey>(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Animated<S>>(world, state, |(scenes, mut entities)| {
        for (state, mut by_state, mut player, blend, layers) in &mut entities {
            let key = state.key();
            // (Nothing is marked as changed in a frame that changes nothing.)
            let by_state = by_state.bypass_change_detection();
            let (pace, time) = (by_state.pace, by_state.time);
            let table = &mut by_state.table;
            let quiet = table.now == Some(key)
                && table.scene == Some(player.scene())
                && table.find(key).is_none_or(|entry| {
                    !entry.clip.paced && !entry.clip.driven && settled(entry, table.layer, &player)
                });
            if quiet {
                continue;
            }
            table.resolve(player.scene(), &scenes);
            table.apply_at(
                key,
                pace,
                time,
                &mut player,
                blend.map(Mut::into_inner),
                layers.map(Mut::into_inner),
            );
        }
    });
}

/// Whether nothing is left to do for an entry on the body whose state is playing: the
/// player has its speed and repeat (not yet, while a cross-fade to it is under way).
/// An entry on a layer is settled as soon as it is started.
fn settled(entry: &Entry, layer: Option<(usize, BoneMask)>, player: &AnimationPlayer) -> bool {
    let Some(number) = entry.number else {
        return true;
    };
    if entry.clip.layer.or(layer).is_some() {
        return true;
    }
    player.playing() == Some(number)
        && player.speed == entry.clip.speed
        && player.repeat == entry.clip.repeat
}

/// Which frames an entry of a [`SpriteAnimByState`] table shows, and how.
///
/// ```ignore
/// StateFrames::range(4, 7)                          // frames 4 to 7, as the animation is
/// StateFrames::range(8, 11).with_seconds(0.05)      // each for 0.05 s
/// StateFrames::list(&[12, 13, 12, 14]).once()       // these, once
/// StateFrames::range(16, 23).driven().once()        // the game sets its time
/// ```
///
/// A pair is an entry too: `table.with(Move::Walk, (4, 7))`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateFrames {
    /// The frames of the sheet.
    pub frames: Frames,
    /// Seconds each frame is shown; `None` (the default) leaves the animation's own
    /// `frame_seconds`.
    pub frame_seconds: Option<f32>,
    /// What happens after the last frame: `Repeat::Loop` unless set.
    pub repeat: Repeat,
    /// The animation's speed: 1 unless set.
    pub speed: f32,
    /// Multiply the speed by the table's [`SpriteAnimByState::pace`], every frame.
    pub paced: bool,
    /// The game sets its time: the frame shown is the one due at the table's
    /// [`SpriteAnimByState::time`], and the engine never moves it on. See
    /// [`StateFrames::driven`].
    pub driven: bool,
}

impl StateFrames {
    /// Frames `first` to `last` of the sheet, both included, over and over.
    pub const fn range(first: u32, last: u32) -> Self {
        Self::of(Frames::Range { first, last })
    }

    /// These frames in this order, over and over.
    pub const fn list(frames: &'static [u32]) -> Self {
        Self::of(Frames::List(frames))
    }

    const fn of(frames: Frames) -> Self {
        StateFrames {
            frames,
            frame_seconds: None,
            repeat: Repeat::Loop,
            speed: 1.0,
            paced: false,
            driven: false,
        }
    }

    /// Each frame shown for `seconds`.
    pub const fn with_seconds(mut self, seconds: f32) -> Self {
        self.frame_seconds = Some(seconds);
        self
    }

    /// With another rule for what happens after the last frame.
    pub const fn with_repeat(mut self, repeat: Repeat) -> Self {
        self.repeat = repeat;
        self
    }

    /// Played once, stopping on the last frame (a
    /// [`SpriteAnimationFinished`](crate::SpriteAnimationFinished) is sent then).
    pub const fn once(self) -> Self {
        self.with_repeat(Repeat::Once)
    }

    /// At this speed.
    pub const fn with_speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    /// Its speed follows the table's [`SpriteAnimByState::pace`].
    pub const fn paced(mut self) -> Self {
        self.paced = true;
        self
    }

    /// The game sets its time: every frame the sprite shows the frame that is due at
    /// the table's [`SpriteAnimByState::time`] ([`SpriteAnimation::seek`]), and
    /// nothing plays by itself. As [`StateClip::driven`], for a sprite.
    pub const fn driven(mut self) -> Self {
        self.driven = true;
        self
    }
}

impl From<(u32, u32)> for StateFrames {
    fn from((first, last): (u32, u32)) -> Self {
        StateFrames::range(first, last)
    }
}

impl From<&'static [u32]> for StateFrames {
    fn from(frames: &'static [u32]) -> Self {
        StateFrames::list(frames)
    }
}

/// Shows the frames that go with the state `S` on the same entity: a table from each
/// state to frames of the sheet of the entity's [`SpriteAnimation`]. Put it beside the
/// `SpriteAnimation` and the state.
///
/// ```ignore
/// commands.spawn((
///     Move::Idle,
///     hero.sprite(0, Vec2::splat(48.0)),
///     SpriteAnimation::new(hero, 0, 3, 0.15),
///     SpriteAnimByState::<Move>::new()
///         .with(Move::Idle, (0, 3))
///         .with(Move::Walk, StateFrames::range(4, 7).with_seconds(0.1).paced())
///         .with(Move::Jump, StateFrames::range(8, 11).once()),
///     Transform::default(),
/// ));
/// ```
///
/// When the state's number ([`StateKey::key`]) differs from the one last shown, the
/// animation is given the entry's frames and starts at the first of them, in the same
/// frame (frames that already play go on: a walk and a run that share frames keep
/// their step). The same state again restarts nothing; a state that is not in the
/// table changes nothing.
#[derive(Component)]
#[component(on_add = enlist_sprite_states::<S>)]
pub struct SpriteAnimByState<S: StateKey> {
    entries: Vec<(u32, StateFrames)>,
    now: Option<u32>,
    /// What the speed of [`paced`](StateFrames::paced) entries is multiplied by; 1
    /// unless the game writes it.
    pub pace: f32,
    /// The seconds into its frames that a [`driven`](StateFrames::driven) entry
    /// shows; 0 unless the game writes it.
    pub time: f32,
    state: PhantomData<fn() -> S>,
}

impl<S: StateKey> Default for SpriteAnimByState<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: StateKey> SpriteAnimByState<S> {
    /// An empty table: add its entries with [`SpriteAnimByState::with`].
    pub fn new() -> Self {
        SpriteAnimByState {
            entries: Vec::new(),
            now: None,
            pace: 1.0,
            time: 0.0,
            state: PhantomData,
        }
    }

    /// Adds an entry: in `state` (any value of it, if it carries data), show `frames`.
    /// A pair is enough (`(4, 7)`: frames 4 to 7), a [`StateFrames`] says more. A
    /// second entry for the same state replaces the first.
    pub fn with(self, state: S, frames: impl Into<StateFrames>) -> Self {
        self.with_key(state.key(), frames)
    }

    /// The same by the state's number ([`StateKey::key`]).
    pub fn with_key(mut self, key: u32, frames: impl Into<StateFrames>) -> Self {
        let frames = frames.into();
        match self.entries.iter_mut().find(|entry| entry.0 == key) {
            Some(old) => old.1 = frames,
            None => self.entries.push((key, frames)),
        }
        self
    }

    /// The entry of `state`, if the table has one.
    pub fn get(&self, state: &S) -> Option<&StateFrames> {
        find_frames(&self.entries, state.key())
    }

    /// The number ([`StateKey::key`]) of the state last shown; `None` before the
    /// first.
    pub fn current(&self) -> Option<u32> {
        self.now
    }

    /// Starts the current state's frames again next frame, as if the state had just
    /// been entered.
    pub fn restart(&mut self) {
        self.now = None;
    }
}

fn find_frames(entries: &[(u32, StateFrames)], key: u32) -> Option<&StateFrames> {
    entries
        .iter()
        .find(|entry| entry.0 == key)
        .map(|entry| &entry.1)
}

/// Gives `animation` the frames of the state numbered `key`, if that is not the state
/// showing (`now`), and keeps its speed at the entry's (a driven entry: stopped, at the
/// frame due at `time`). True if the state changed.
fn show(
    entries: &[(u32, StateFrames)],
    now: &mut Option<u32>,
    key: u32,
    pace: f32,
    time: f32,
    animation: &mut SpriteAnimation,
) -> bool {
    let changed = *now != Some(key);
    *now = Some(key);
    let Some(entry) = find_frames(entries, key) else {
        return changed;
    };
    if changed {
        animation.repeat = entry.repeat;
        if let Some(seconds) = entry.frame_seconds {
            animation.frame_seconds = seconds;
        }
        // (The frames that already play go on, as with `SpriteAnimation::play`: a walk
        // and a run that share frames keep their step.)
        if animation.frames != entry.frames || animation.finished() {
            animation.frames = entry.frames;
            animation.restart();
        }
    }
    let speed = speed_of(entry, pace);
    if animation.speed != speed {
        animation.speed = speed;
    }
    if entry.driven {
        animation.seek(time);
    }
    changed
}

/// The speed an entry gives its animation: none if the game sets its time.
fn speed_of(entry: &StateFrames, pace: f32) -> f32 {
    match (entry.driven, entry.paced) {
        (true, _) => 0.0,
        (false, true) => entry.speed * pace,
        (false, false) => entry.speed,
    }
}

fn enlist_sprite_states<S: StateKey>(mut world: DeferredWorld, _: HookContext) {
    // Before the sprite animations' own job, so that the first frame of a new state
    // shows in the frame the state changed.
    jobs::enlist_first::<SpriteAnimByState<S>>(&mut world, jobs::ROTATE, run_sprite_states::<S>);
}

type Shown<S> = (
    &'static S,
    &'static mut SpriteAnimByState<S>,
    &'static mut SpriteAnimation,
);

/// Sets the frames of every sprite with a state `S` and a table for it.
fn run_sprite_states<S: StateKey>(world: &mut World, state: &mut State, _: Duration) {
    jobs::each::<Shown<S>>(world, state, |(state, mut by_state, mut animation)| {
        let key = state.key();
        // (Nothing is marked as changed in a frame that changes nothing.)
        let by_state = by_state.bypass_change_detection();
        let changed = by_state.now != Some(key);
        let Some(entry) = find_frames(&by_state.entries, key) else {
            by_state.now = Some(key);
            return;
        };
        let speed = speed_of(entry, by_state.pace);
        // (Looked at on a copy first: a sprite that stays as it is does not count as
        // changed.)
        let mut next = *animation;
        if changed || next.speed != speed || entry.driven {
            show(
                &by_state.entries,
                &mut by_state.now,
                key,
                by_state.pace,
                by_state.time,
                &mut next,
            );
            if changed || next.speed != animation.speed || next.frame() != animation.frame() {
                *animation = next;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::TextureId;
    use crate::sheet::SpriteSheet;

    #[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
    enum Move {
        Idle,
        Walk,
        Jump { rising: bool },
    }

    impl StateKey for Move {
        fn key(&self) -> u32 {
            match self {
                Move::Idle => 0,
                Move::Walk => 1,
                Move::Jump { .. } => 2,
            }
        }
    }

    /// A table whose entries play animations 0 (idle), 1 (walk) and 2 (jump, once).
    fn table() -> Table {
        let mut by_state = AnimateByState::<Move>::new()
            .with(Move::Idle, 0usize)
            .with(Move::Walk, StateClip::number(1).paced())
            .with(
                Move::Jump { rising: true },
                StateClip::number(2).once().with_blend(0.0),
            );
        for entry in &mut by_state.table.entries {
            entry.number = match entry.clip.clip {
                ClipName::Number(number) => Some(number),
                _ => None,
            };
        }
        by_state.table
    }

    fn player() -> AnimationPlayer {
        let scene = Scenes::default().add_collision(crate::Collision::from_triangles(Vec::new()));
        AnimationPlayer {
            scene,
            entities: Vec::new(),
            animation: None,
            time: 0.0,
            speed: 1.0,
            repeat: true,
            fresh: false,
            span: Default::default(),
            driven: 0,
        }
    }

    #[test]
    fn data_in_a_state_is_not_another_state() {
        assert_eq!(
            Move::Jump { rising: true }.key(),
            Move::Jump { rising: false }.key()
        );
        let by_state = AnimateByState::<Move>::new()
            .with(Move::Jump { rising: true }, "Jump")
            .with(Move::Jump { rising: false }, "Fall");
        // The second entry replaced the first.
        assert_eq!(by_state.table.entries.len(), 1);
        assert_eq!(
            by_state.get(&Move::Jump { rising: true }).map(|c| c.clip),
            Some(ClipName::Named("Fall"))
        );
    }

    #[test]
    fn the_first_state_plays_at_once_and_the_same_state_restarts_nothing() {
        let (mut table, mut player, mut blend) = (table(), player(), AnimationBlend::new());
        let applied = table.apply(0, 1.0, &mut player, Some(&mut blend), None);
        assert_eq!(applied, Applied::Started);
        // Nothing was playing: no fade from nothing.
        assert_eq!(player.playing(), Some(0));
        assert!(!blend.fading());
        player.time = 0.7;
        let applied = table.apply(0, 1.0, &mut player, Some(&mut blend), None);
        assert_eq!(applied, Applied::Same);
        assert_eq!((player.playing(), player.time), (Some(0), 0.7));
    }

    #[test]
    fn a_change_cross_fades_and_the_player_gets_the_entry_when_it_arrives() {
        let (mut table, mut player, mut blend) = (table(), player(), AnimationBlend::new());
        table.apply(0, 1.0, &mut player, Some(&mut blend), None);
        table.apply(1, 1.5, &mut player, Some(&mut blend), None);
        assert_eq!(player.playing(), Some(0));
        assert_eq!(blend.animation(), Some(1));
        assert!(blend.fading());
        assert_eq!(blend.speed, 1.5); // paced
        // The pace changes during the fade.
        table.apply(1, 2.0, &mut player, Some(&mut blend), None);
        assert_eq!(blend.speed, 2.0);
        // The fade arrives (what the blend's job does).
        player.animation = Some(1);
        blend.clear();
        assert_eq!(player.speed, 1.0);
        table.apply(1, 2.0, &mut player, Some(&mut blend), None);
        assert_eq!(player.speed, 2.0);
    }

    #[test]
    fn without_a_blend_or_at_zero_seconds_the_player_switches() {
        let (mut table, mut player) = (table(), player());
        table.apply(0, 1.0, &mut player, None, None);
        table.apply(1, 1.0, &mut player, None, None);
        assert_eq!(player.playing(), Some(1));
        let mut blend = AnimationBlend::new();
        table.apply(2, 1.0, &mut player, Some(&mut blend), None);
        assert_eq!(player.playing(), Some(2));
        assert!(!player.repeat);
        assert!(blend.animation().is_none());
    }

    #[test]
    fn a_change_during_a_fade_starts_from_the_nearer_animation() {
        let (mut table, mut player, mut blend) = (table(), player(), AnimationBlend::new());
        table.blend = 0.2;
        table.apply(0, 1.0, &mut player, Some(&mut blend), None);
        // Idle to walk, 30 % through; then back to idle: idle is nearer, so it stays.
        table.apply(1, 1.0, &mut player, Some(&mut blend), None);
        blend.weight = 0.3;
        table.apply(0, 1.0, &mut player, Some(&mut blend), None);
        assert_eq!(player.playing(), Some(0));
        assert!(blend.animation().is_none());
        // Idle to walk, 70 % through; then back to idle: the player takes the walk
        // over where it is, and idle fades in from it.
        table.apply(1, 1.0, &mut player, Some(&mut blend), None);
        (blend.weight, blend.time) = (0.7, 0.25);
        table.apply(0, 1.0, &mut player, Some(&mut blend), None);
        assert_eq!((player.playing(), player.time), (Some(1), 0.25));
        assert_eq!(blend.animation(), Some(0));
        assert!(blend.fading());
    }

    #[test]
    fn a_state_without_an_entry_changes_nothing() {
        let (mut table, mut player) = (table(), player());
        table.apply(1, 1.0, &mut player, None, None);
        assert_eq!(
            table.apply(9, 1.0, &mut player, None, None),
            Applied::NoEntry
        );
        assert_eq!(player.playing(), Some(1));
        assert_eq!(table.now, Some(9));
        // Coming back is a change again.
        player.time = 0.4;
        assert_eq!(
            table.apply(1, 1.0, &mut player, None, None),
            Applied::Started
        );
        // (The same animation: not started over.)
        assert_eq!(player.time, 0.4);
    }

    #[test]
    fn a_table_on_a_layer_fades_the_layer_in_and_out() {
        const MASK: BoneMask = BoneMask::from_bone("Torso");
        let mut by_state = AnimateByState::<Move>::new()
            .on_layer(3, MASK)
            .with_blend(0.25)
            .with(Move::Walk, 4usize)
            .with(Move::Idle, StateClip::off());
        for entry in &mut by_state.table.entries {
            if let ClipName::Number(number) = entry.clip.clip {
                entry.number = Some(number);
            }
        }
        let (mut table, mut player) = (by_state.table, player());
        // Without layers: nothing, and it is tried again.
        assert_eq!(
            table.apply(1, 1.0, &mut player, None, None),
            Applied::NoLayers
        );
        assert_eq!(table.now, None);
        let mut layers = AnimationLayers::new();
        table.apply(1, 1.0, &mut player, None, Some(&mut layers));
        let layer = layers.get(3).unwrap();
        assert_eq!(layer.animation(), Some(4));
        assert!(layer.fading());
        assert_eq!(layer.weight, 0.0);
        // The body is not touched.
        assert_eq!(player.playing(), None);
        layers.get_mut(3).unwrap().hold(1.0);
        table.apply(0, 1.0, &mut player, None, Some(&mut layers));
        let layer = layers.get(3).unwrap();
        assert!(layer.fading());
        assert_eq!(layer.weight, 1.0); // on its way to 0
        assert_eq!(layer.animation(), Some(4));
    }

    #[test]
    fn a_driven_entry_shows_the_games_time_and_is_never_played() {
        let mut by_state = AnimateByState::<Move>::new().with(Move::Idle, 0usize).with(
            Move::Walk,
            StateClip::number(1).driven().once().with_blend(0.2),
        );
        for entry in &mut by_state.table.entries {
            if let ClipName::Number(number) = entry.clip.clip {
                entry.number = Some(number);
            }
        }
        let (mut table, mut player, mut blend) = (by_state.table, player(), AnimationBlend::new());
        table.apply_at(0, 1.0, 0.0, &mut player, Some(&mut blend), None);
        // To the driven state: a cross-fade as to any other, standing at the game's
        // time. What it fades from plays on.
        let applied = table.apply_at(1, 1.0, 0.3, &mut player, Some(&mut blend), None);
        assert_eq!(applied, Applied::Started);
        assert!(blend.fading());
        assert_eq!(
            (blend.animation(), blend.time, blend.speed),
            (Some(1), 0.3, 0.0)
        );
        assert_eq!((player.playing(), player.speed), (Some(0), 1.0));
        // The game's time is followed wherever it goes: backwards too.
        table.apply_at(1, 3.0, 0.1, &mut player, Some(&mut blend), None);
        assert_eq!((blend.time, blend.speed), (0.1, 0.0));
        // The fade arrives (what the blend's job does): now it is the player's time.
        (player.animation, player.time) = (Some(1), blend.time);
        blend.clear();
        table.apply_at(1, 1.0, 0.25, &mut player, Some(&mut blend), None);
        assert_eq!(
            (player.time, player.speed, player.repeat),
            (0.25, 0.0, false)
        );
        // Another state: the driven animation stays where it was while it fades out.
        table.apply_at(0, 1.0, 0.9, &mut player, Some(&mut blend), None);
        assert_eq!((player.playing(), player.time), (Some(1), 0.25));
        assert_eq!((blend.animation(), blend.time), (Some(0), 0.0));
        // Without a blend the player switches, and is at the time in the same call.
        let mut alone = self::player();
        table.now = None;
        table.apply_at(1, 1.0, 0.4, &mut alone, None, None);
        assert_eq!(
            (alone.playing(), alone.time, alone.speed),
            (Some(1), 0.4, 0.0)
        );
    }

    #[test]
    fn a_driven_entry_on_a_layer_sets_the_layers_time() {
        const MASK: BoneMask = BoneMask::from_bone("Torso");
        let mut by_state = AnimateByState::<Move>::new()
            .on_layer(2, MASK)
            .with(Move::Walk, StateClip::number(4).driven());
        by_state.table.entries[0].number = Some(4);
        let (mut table, mut player) = (by_state.table, player());
        let mut layers = AnimationLayers::new();
        table.apply_at(1, 1.0, 0.6, &mut player, None, Some(&mut layers));
        let layer = layers.get(2).unwrap();
        assert_eq!(
            (layer.animation(), layer.time, layer.speed),
            (Some(4), 0.6, 0.0)
        );
        table.apply_at(1, 1.0, 0.2, &mut player, None, Some(&mut layers));
        assert_eq!(layers.get(2).unwrap().time, 0.2);
        // The body is not touched.
        assert_eq!((player.playing(), player.time), (None, 0.0));
    }

    #[test]
    fn driven_frames_show_the_games_time() {
        let sheet = SpriteSheet::grid(TextureId::for_tests(0), 16, 16, 4, 4);
        let mut animation = SpriteAnimation::new(sheet, 0, 3, 0.1);
        let by_state = SpriteAnimByState::<Move>::new().with(
            Move::Walk,
            StateFrames::range(4, 7).with_seconds(0.1).driven().once(),
        );
        let mut now = None;
        assert!(show(
            &by_state.entries,
            &mut now,
            1,
            2.0,
            0.25,
            &mut animation
        ));
        assert_eq!((animation.frame(), animation.speed), (6, 0.0));
        // Never played: time passing changes nothing.
        assert!(!animation.advance(1.0));
        assert_eq!(animation.frame(), 6);
        // Backwards, and past the end (once: the last frame, and nothing is finished).
        assert!(!show(
            &by_state.entries,
            &mut now,
            1,
            2.0,
            0.05,
            &mut animation
        ));
        assert_eq!(animation.frame(), 4);
        show(&by_state.entries, &mut now, 1, 2.0, 9.0, &mut animation);
        assert_eq!(animation.frame(), 7);
        assert!(!animation.finished());
    }

    #[test]
    fn sprite_frames_follow_the_state() {
        let sheet = SpriteSheet::grid(TextureId::for_tests(0), 16, 16, 4, 4);
        let mut animation = SpriteAnimation::new(sheet, 0, 3, 0.1);
        let by_state = SpriteAnimByState::<Move>::new()
            .with(Move::Idle, (0, 3))
            .with(
                Move::Walk,
                StateFrames::range(4, 7).with_seconds(0.05).paced(),
            )
            .with(
                Move::Jump { rising: true },
                StateFrames::list(&[9, 8, 10]).once(),
            );
        let mut now = None;
        assert!(show(
            &by_state.entries,
            &mut now,
            1,
            2.0,
            0.0,
            &mut animation
        ));
        assert_eq!(animation.frame(), 4);
        assert_eq!((animation.frame_seconds, animation.speed), (0.05, 2.0));
        animation.advance(0.05);
        assert_eq!(animation.frame(), 6); // two frames: twice the speed
        // The same state: not started over; the pace is followed.
        assert!(!show(
            &by_state.entries,
            &mut now,
            1,
            1.0,
            0.0,
            &mut animation
        ));
        assert_eq!((animation.frame(), animation.speed), (6, 1.0));
        assert!(show(
            &by_state.entries,
            &mut now,
            2,
            1.0,
            0.0,
            &mut animation
        ));
        assert_eq!((animation.frame(), animation.repeat), (9, Repeat::Once));
        // Not in the table: the frames stay.
        assert!(show(
            &by_state.entries,
            &mut now,
            7,
            1.0,
            0.0,
            &mut animation
        ));
        assert_eq!(animation.frame(), 9);
    }
}
