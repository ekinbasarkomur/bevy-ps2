//! Moving characters by intent: the game says what a character wants to do, in a
//! component, and the engine walks it.
//!
//! - [`MoveIntent`]: where it wants to go and whether it runs, jumps or crouches, with
//!   its speeds. The player's is written from the controller, a guard's by its own
//!   logic: the same component for both, on as many entities as the game likes;
//! - [`CharacterState`]: what it is doing, written by the engine, for
//!   `Changed<CharacterState>`;
//! - [`FaceMovement`]: it turns to where it is going;
//! - [`MoveRelativeTo`]: "forwards" is away from a camera, not along the world's −z;
//! - [`Jumped`], [`Landed`] and [`HeldAtLedge`]: messages for the moments a game
//!   answers with a sound, dust or a camera shake;
//! - [`MoveOverride`], [`MovePush`] and [`Momentum`]: a velocity the game gives in
//!   place of the wish (a dash, a slide, a plunge, a stop), one added to it (a
//!   knock-back, a conveyor), and a speed that takes time to build and to lose.
//!
//! ```ignore
//! commands.spawn((
//!     MoveIntent::default(),
//!     FaceMovement::default(),
//!     Transform::from_xyz(0.0, 0.0, 9.0),
//! ));
//!
//! fn control(gamepads: Query<&Gamepad>, mut players: Query<&mut MoveIntent, With<Player>>) {
//!     let (Some(pad), Ok(mut intent)) = (gamepads.iter().next(), players.single_mut()) else {
//!         return;
//!     };
//!     intent.wish = pad.left_stick();
//!     intent.run = pad.pressed(GamepadButton::RightTrigger);
//!     intent.jump = pad.just_pressed(GamepadButton::South);
//!     intent.crouch = pad.pressed(GamepadButton::East);
//! }
//! ```
//!
//! Underneath is [`Character::crouch`] and [`Character::walk`], unchanged: the job is a
//! loop over them, at the rank [`jobs::MOVE`], after the game's `Update` systems and
//! before the cameras, so a camera follows this frame's step. A game that calls
//! `walk` itself, with no `MoveIntent` anywhere, has none of this code.
//!
//! The job is written once for two ways of working a walk out ([`Drive`]): from the
//! intent alone ([`Plain`]), which is what a `MoveIntent` puts on the list, and from
//! the intent and the three components of the last line above ([`Given`]). The first of
//! those three a game adds puts the second job in the place of the first
//! ([`jobs::enlist_instead`]). So a game that only ever names `MoveIntent` has no code
//! for them, and its job is the one it always had.
//!
//! Every function here is `#[inline]`, as in `hits.rs` and for the same reason.
//!
//! `docs/collision.md` ("Moving by intent") is the guide.
use crate::camera::{FirstPerson, FollowCamera, Swing};
use crate::collide::Character;
use crate::jobs::{self, State};
use crate::level_ref::{WalkOn, collision_for, register_message};
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryState;
use bevy_ecs::world::{DeferredWorld, EntityWorldMut};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;
use ps2_rt::float::{atan2, cos, sin};

/// What a character wants to do this frame. The game writes it (from the controller,
/// or from a guard's logic); after the game's `Update` systems the engine walks the
/// entity's [`Character`] by it on the level's collision and moves its `Transform`,
/// which is where the feet are.
///
/// Adding it gives the entity a [`Character`] with the usual sizes, a
/// [`CharacterState`] and a `Transform`, unless it has them: add a `Character` of your
/// own beside it for other sizes, a capsule or a ledge guard.
///
/// The level is found by itself when there is one ([`collision_for`] says how); with
/// several loaded, say which with [`WalkOn`]. While no level is found the character
/// stays where it is.
///
/// The entity should have no parent: its `Transform` is taken as its place in the
/// world.
///
/// ```ignore
/// // A guard that runs at the player, with its own speeds.
/// commands.spawn((Guard, MoveIntent::default().speeds(2.0, 5.0, 1.5), FaceMovement::default()));
///
/// fn chase(player: Single<&Transform, With<Player>>,
///          mut guards: Query<(&Transform, &mut MoveIntent), With<Guard>>) {
///     for (at, mut intent) in &mut guards {
///         intent.run = intent.head_for(at.translation, player.translation) > 2.0;
///     }
/// }
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
#[require(Character, CharacterState, Transform)]
pub struct MoveIntent {
    /// Where it wants to go, as a stick says it: `x` to the right, `y` forwards, and a
    /// length of 1 is full speed (longer counts as 1, shorter is slower). Forwards is
    /// the world's −z and right its +x, unless the entity has a [`MoveRelativeTo`].
    pub wish: Vec2,
    /// At `run_speed` rather than `walk_speed`.
    pub run: bool,
    /// Start a jump, if the feet are on the ground. The engine takes it: it is `false`
    /// again after the frame's move, whether a jump was made or not, so set it on the
    /// frame of the press (`pad.just_pressed(..)`), or every frame to keep hopping.
    pub jump: bool,
    /// Crouch. Let go, the character stands up where there is room above it
    /// ([`Character::crouch`]).
    pub crouch: bool,
    /// Metres a second at full stick: walking. 4.0 unless set.
    pub walk_speed: f32,
    /// ... with `run` on. 6.5 unless set.
    pub run_speed: f32,
    /// ... and crouched. 2.5 unless set.
    pub crouch_speed: f32,
}

impl Default for MoveIntent {
    #[inline]
    fn default() -> MoveIntent {
        MoveIntent {
            wish: Vec2::ZERO,
            run: false,
            jump: false,
            crouch: false,
            walk_speed: 4.0,
            run_speed: 6.5,
            crouch_speed: 2.5,
        }
    }
}

impl MoveIntent {
    /// With these speeds, in metres a second: walking, running and crouched.
    #[inline]
    pub fn speeds(mut self, walk: f32, run: f32, crouch: f32) -> Self {
        (self.walk_speed, self.run_speed, self.crouch_speed) = (walk, run, crouch);
        self
    }

    /// Wants to go this way in the world, at full speed (only the direction along the
    /// ground counts; a zero direction stops). For an entity without a
    /// [`MoveRelativeTo`].
    #[inline]
    pub fn go(&mut self, direction: Vec3) {
        self.wish = Vec2::new(direction.x, -direction.z).normalize_or_zero();
    }

    /// Wants to go from `from` (where it is) to `to`, and returns how far that still
    /// is along the ground, in metres. Nearer than 5 cm it wants to stand.
    #[inline]
    pub fn head_for(&mut self, from: Vec3, to: Vec3) -> f32 {
        let way = (to - from).with_y(0.0);
        let far = way.length();
        if far < 0.05 {
            self.wish = Vec2::ZERO;
        } else {
            self.go(way);
        }
        far
    }

    /// Wants to stand: no direction, no running, jumping or crouching.
    #[inline]
    pub fn stop(&mut self) {
        (self.wish, self.run, self.jump, self.crouch) = (Vec2::ZERO, false, false, false);
    }

    /// The speed these settings ask for, in metres a second at full stick.
    #[inline]
    pub fn speed(&self, crouched: bool) -> f32 {
        if crouched {
            self.crouch_speed
        } else if self.run {
            self.run_speed
        } else {
            self.walk_speed
        }
    }
}

/// What a character moved by a [`MoveIntent`] is doing. The engine writes it after each
/// move, and only when it is different, so `Changed<CharacterState>` is the moment
/// something began:
///
/// ```ignore
/// fn animate(mut moved: Query<(&CharacterState, &mut AnimationPlayer), Changed<CharacterState>>,
///            clips: Res<Clips>) {
///     for (state, mut player) in &mut moved {
///         player.play(match state {
///             CharacterState::Idle => clips.idle,
///             CharacterState::Walking | CharacterState::Crouching => clips.walk,
///             CharacterState::Running => clips.run,
///             CharacterState::Rising | CharacterState::Falling => clips.jump,
///             // Only with a `MoveOverride`: the game knows which move it gave.
///             CharacterState::Driven => clips.roll,
///         });
///     }
/// }
/// ```
///
/// The numbers behind it are in the entity's [`Character`]: `grounded`, `rising`,
/// `crouching`, `held_at_ledge`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CharacterState {
    /// On the ground, wanting to go nowhere.
    #[default]
    Idle,
    /// On the ground, wanting to go somewhere at `walk_speed`. (Pushed against a wall
    /// it is walking still: this is the intent, not the distance covered.)
    Walking,
    /// The same at `run_speed`.
    Running,
    /// Crouched on the ground, moving or not.
    Crouching,
    /// In the air and going up.
    Rising,
    /// In the air and going down.
    Falling,
    /// On the ground and moved by a [`MoveOverride`], not by its own wish: a dash, a
    /// slide, a lunge, held still. Which of them it is the game knows: it put the
    /// override there. It is the state for exactly as long as the component is on the
    /// entity: the frame the engine removes the override, the state is the wish's
    /// again. (In the air an overridden character is `Rising` or `Falling` as any
    /// other, and one that is only pushed, by a [`MovePush`], keeps the state of its
    /// wish.) A game without a `MoveOverride` never sees this state.
    Driven,
}

impl CharacterState {
    /// In the air: [`Rising`](Self::Rising) or [`Falling`](Self::Falling).
    #[inline]
    pub fn airborne(self) -> bool {
        matches!(self, CharacterState::Rising | CharacterState::Falling)
    }

    /// On the ground: any of the other five.
    #[inline]
    pub fn grounded(self) -> bool {
        !self.airborne()
    }
}

/// Beside a [`MoveIntent`]: the entity turns about the upright axis until its −z (the
/// front of a model from Blender) points where it wants to go, and keeps its facing
/// while it wants to go nowhere.
///
/// ```ignore
/// commands.spawn((MoveIntent::default(), FaceMovement { turn_speed: 6.0 }));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FaceMovement {
    /// Radians a second. 10.0 unless set: half a turn in a third of a second.
    pub turn_speed: f32,
}

impl Default for FaceMovement {
    #[inline]
    fn default() -> FaceMovement {
        FaceMovement { turn_speed: 10.0 }
    }
}

/// Beside a [`MoveIntent`]: "forwards" on the stick is away from this entity, a camera
/// mostly, along the ground, and "right" is to its right.
///
/// What counts is where the camera has been told to look from, not its `Transform`: an
/// eased camera lags behind, and a direction read from its rotation bends a straight
/// push into a curve. So for a [`FollowCamera`] the direction is from its place to its
/// target ([`Swing::Free`]), from its `yaw` ([`Swing::Fixed`], and a free camera while
/// it aims) or from its target's back ([`Swing::Behind`]); for a [`FirstPerson`] it is
/// its `yaw`. For any other entity it is the way its `Transform` faces (its −z). If the
/// entity is gone, forwards is the world's −z again.
///
/// ```ignore
/// let player = commands.spawn((Player, MoveIntent::default())).id();
/// let camera = commands.spawn((Camera3d::default(), FollowCamera::new(player))).id();
/// commands.entity(player).insert(MoveRelativeTo(camera));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoveRelativeTo(pub Entity);

/// A character moved by a [`MoveIntent`] left the ground in a jump.
///
/// ```ignore
/// fn sounds(mut jumped: MessageReader<Jumped>, mut landed: MessageReader<Landed>,
///           mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
///     for _ in jumped.read() {
///         audio.play(sounds.hop);
///     }
///     for landing in landed.read() {
///         if landing.speed > 6.0 {
///             audio.play(sounds.thud);
///         }
///     }
/// }
/// ```
///
/// The three messages of this module are made known when the first `MoveIntent` is
/// added. A game whose reading system can run before that (the character comes later,
/// with a level) adds them itself as well: `app.add_message::<Jumped>()`.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Jumped {
    pub entity: Entity,
}

/// A character moved by a [`MoveIntent`] came down on a floor, from a jump or a fall.
/// (Walking down steps and slopes it never leaves the ground, and nothing is sent.)
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Landed {
    pub entity: Entity,
    /// How fast it was falling, in metres a second: about 7.5 after a jump on the
    /// level, more after a drop.
    pub speed: f32,
}

/// A character moved by a [`MoveIntent`] was stopped at an edge by its ledge guard
/// (`Character::max_drop`). Sent once when it is first held, not every frame it
/// stays there.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct HeldAtLedge {
    pub entity: Entity,
}

/// Beside a [`MoveIntent`]: the velocity the game gives the character, in place of
/// what its intent wishes, for as long as this component is there. A dash, a roll, a
/// slide, a lunge in an attack, a plunge, a moment held still: moves that are not a
/// walk on a stick, made without taking the character away from the engine.
///
/// ```ignore
/// // A roll: 9 metres a second the way it faces, for a third of a second.
/// commands.entity(player).insert(MoveOverride::timed(front * 9.0, 0.33));
/// // A slide that loses 10 metres a second each second, and is over when it stands.
/// commands.entity(player).insert(MoveOverride::slowing(front * 8.0, 10.0));
/// // In the air: straight down at 20 metres a second, until it lands.
/// commands.entity(player).insert(MoveOverride::down(20.0));
/// // Held where it is for 0.4 s, whatever the stick says (an attack's recovery).
/// commands.entity(player).insert(MoveOverride::hold(0.4));
/// ```
///
/// While it is there the engine walks the character by `velocity` and not by its
/// `wish`, on the same collision: walls stop it and let it slide along, steps carry
/// it, a ledge guard holds it. The intent's `crouch` is still obeyed (a slide under a
/// beam is `crouch` and an override); its `jump` is taken and not made. Gravity pulls
/// as always, unless `vertical` is on. On the ground the [`CharacterState`] is
/// [`Driven`](CharacterState::Driven).
///
/// It is over, and the engine removes it, when its `seconds` have passed, when
/// `slowing` has brought it to rest, or (with `until_landed`) when the feet are on a
/// floor. One made with [`MoveOverride::new`] stays until the game removes it.
/// `Without<MoveOverride>` is how a game asks whether a move is over, and
/// `RemovedComponents<MoveOverride>` the moment it ended. Inserting another replaces
/// the one that is there.
///
/// Adding it brings a [`MoveIntent`] with it, unless the entity has one.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_given)]
#[require(MoveIntent)]
pub struct MoveOverride {
    /// Metres a second, in the world's directions. `x` and `z` move it along the
    /// ground; `y` counts only with `vertical` on.
    pub velocity: Vec3,
    /// Up and down are the override's too: the character rises at `velocity.y` metres
    /// a second (falls, if that is negative; neither, at 0: a dash through the air
    /// that does not drop) and gravity does not pull. Off (the default): gravity as
    /// always, and `velocity.y` is not used.
    pub vertical: bool,
    /// The seconds it still lasts, counted down by the engine. `f32::INFINITY`: no
    /// limit of time.
    pub seconds: f32,
    /// Metres a second its speed along the ground loses each second: a slide. When
    /// that speed has come to nothing the override is over. 0 (the default): it keeps
    /// its speed.
    pub slowing: f32,
    /// It is over when the feet are on a floor: a plunge.
    pub until_landed: bool,
    /// Whether a [`FaceMovement`] turns the character the way the override moves it
    /// (the default). Off: it keeps its facing, as something thrown back does.
    pub turn: bool,
}

impl MoveOverride {
    /// This velocity, until the game removes the component.
    #[inline]
    pub const fn new(velocity: Vec3) -> MoveOverride {
        MoveOverride {
            velocity,
            vertical: false,
            seconds: f32::INFINITY,
            slowing: 0.0,
            until_landed: false,
            turn: true,
        }
    }

    /// This velocity for `seconds`: a dash, a roll, the lunge of an attack. It covers
    /// `speed × seconds` metres, if nothing is in the way.
    #[inline]
    pub const fn timed(velocity: Vec3, seconds: f32) -> MoveOverride {
        MoveOverride::new(velocity).for_seconds(seconds)
    }

    /// Starts at this velocity and loses `rate` metres a second each second, until it
    /// stands (a game's slide). It carries about `speed² ÷ (2 × rate)` metres.
    #[inline]
    pub const fn slowing(velocity: Vec3, rate: f32) -> MoveOverride {
        let mut given = MoveOverride::new(velocity);
        given.slowing = rate;
        given
    }

    /// Straight down at `speed` metres a second, whatever gravity says, until the feet
    /// are on a floor: a plunge. (On the ground already, it is over at once.)
    #[inline]
    pub const fn down(speed: f32) -> MoveOverride {
        MoveOverride::new(Vec3::new(0.0, -speed, 0.0))
            .vertical()
            .until_landed()
    }

    /// No velocity for `seconds`: the character stays where it is whatever its intent
    /// wishes (gravity still pulls it).
    #[inline]
    pub const fn hold(seconds: f32) -> MoveOverride {
        MoveOverride::timed(Vec3::ZERO, seconds)
    }

    /// The same, over after `seconds`.
    #[inline]
    pub const fn for_seconds(mut self, seconds: f32) -> MoveOverride {
        self.seconds = seconds;
        self
    }

    /// The same, with up and down set by `velocity.y` and not by gravity.
    #[inline]
    pub const fn vertical(mut self) -> MoveOverride {
        self.vertical = true;
        self
    }

    /// The same, over when the feet are on a floor.
    #[inline]
    pub const fn until_landed(mut self) -> MoveOverride {
        self.until_landed = true;
        self
    }

    /// The same, not turning the character the way it is moved.
    #[inline]
    pub const fn keep_facing(mut self) -> MoveOverride {
        self.turn = false;
        self
    }

    /// One frame of `seconds` on: the time counted down and the speed along the ground
    /// slowed. `true` if it is over. The job calls this after each move.
    #[inline]
    pub fn step(&mut self, seconds: f32) -> bool {
        self.seconds -= seconds;
        let mut over = self.seconds <= SLACK;
        if self.slowing > 0.0 {
            let along = self.velocity.with_y(0.0);
            let speed = along.length();
            let slower = speed - self.slowing * seconds;
            let keep = if slower > 0.0 { slower / speed } else { 0.0 };
            (self.velocity.x, self.velocity.z) = (along.x * keep, along.z * keep);
            over |= keep == 0.0;
        }
        over
    }
}

/// Half a millisecond: a move of a fifth of a second at 50 frames a second is over
/// after 10 frames, not 11 because the last bit of ten subtractions fell the other way.
const SLACK: f32 = 0.0005;

/// Beside a [`MoveIntent`]: metres a second added to the character's move, whatever
/// it wishes and whether or not a [`MoveOverride`] is there, for as long as the game
/// leaves it: a knock-back, a conveyor belt, wind, the speed of the floor it stands
/// on. Only along the ground (`x` and `z`). It changes neither the
/// [`CharacterState`] nor the way the character faces: it is done to the character,
/// not by it. Walls stop it as they stop a walk.
///
/// The engine never changes it. The game writes it, once or every frame:
///
/// ```ignore
/// // A hit's push, carried by the character so that walls stop it
/// // (`KnockOnHit::carried`: the reaction keeps the push and does not move the entity).
/// commands.spawn((MoveIntent::default(), MovePush::default(), KnockOnHit::new(1.0).carried()));
///
/// fn carry(mut hit: Query<(&KnockOnHit, &mut MovePush)>) {
///     for (knock, mut push) in &mut hit {
///         if push.0 != knock.velocity {
///             push.0 = knock.velocity;
///         }
///     }
/// }
/// ```
///
/// Adding it brings a [`MoveIntent`] with it, unless the entity has one.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
#[component(on_add = enlist_given)]
#[require(MoveIntent)]
pub struct MovePush(pub Vec3);

/// Beside a [`MoveIntent`]: the character's speed along the ground changes at a rate
/// and not at once. Without it a character is at full speed in the frame the stick is
/// pushed and stands in the frame it is let go, which is how a `MoveIntent` has
/// always moved.
///
/// ```ignore
/// // Half a second to reach a run of 6.5 metres a second, a quarter to stop.
/// commands.spawn((MoveIntent::default(), Momentum::new(13.0, 26.0)));
/// ```
///
/// Each frame `velocity` goes towards what the intent wishes, by `acceleration` while
/// it wishes to go somewhere (turning at speed is the same change) and by
/// `deceleration` while it wishes to stand. The [`CharacterState`] is still what the
/// character wants: it is `Idle` while it slides to a stop. While a [`MoveOverride`]
/// is there, `velocity` is the override's, so the character slows down from a dash
/// when the dash is over.
///
/// Adding it brings a [`MoveIntent`] with it, unless the entity has one.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_given)]
#[require(MoveIntent)]
pub struct Momentum {
    /// Metres a second gained each second. 20 unless set: a walk of 4 metres a second
    /// is reached in a fifth of a second.
    pub acceleration: f32,
    /// Metres a second lost each second while it wishes to stand. 30 unless set.
    pub deceleration: f32,
    /// What both are multiplied by while the feet are off the ground: 1 (the default)
    /// steers in the air as on the ground, 0.2 hardly, 0 not at all.
    pub air: f32,
    /// The velocity it has now along the ground, in metres a second. The engine writes
    /// it; a game reads it (the pace of a walk animation) and sets it to zero when it
    /// puts the character somewhere else.
    pub velocity: Vec3,
}

impl Default for Momentum {
    #[inline]
    fn default() -> Momentum {
        Momentum::new(20.0, 30.0)
    }
}

impl Momentum {
    /// With these rates, in metres a second each second; standing.
    #[inline]
    pub const fn new(acceleration: f32, deceleration: f32) -> Momentum {
        Momentum {
            acceleration,
            deceleration,
            air: 1.0,
            velocity: Vec3::ZERO,
        }
    }

    /// The same, with this share of both rates in the air.
    #[inline]
    pub const fn with_air(mut self, share: f32) -> Momentum {
        self.air = share;
        self
    }

    /// The velocity after `seconds` more on the way to `wished`.
    #[inline]
    pub fn towards(&self, wished: Vec3, grounded: bool, seconds: f32) -> Vec3 {
        let rate = if wished.length_squared() > 0.01 {
            self.acceleration
        } else {
            self.deceleration
        };
        let most = rate * if grounded { 1.0 } else { self.air } * seconds;
        let gap = wished - self.velocity;
        let far = gap.length();
        // (Within a tenth of a millimetre a second it is there: sums of small steps
        // do not land on a speed exactly.)
        if far <= most + 1.0e-4 {
            wished
        } else {
            self.velocity + gap * (most / far)
        }
    }
}

#[inline(never)]
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_first::<MoveIntent>(&mut world, jobs::MOVE, walk::<Plain>);
    register_message::<Jumped>(&mut world);
    register_message::<Landed>(&mut world);
    register_message::<HeldAtLedge>(&mut world);
}

/// In a world whose characters are walked by [`Given`]: the job has been changed.
#[derive(Resource)]
struct WalkedAsGiven;

/// The first [`MoveOverride`], [`MovePush`] or [`Momentum`] of a game: from now on the
/// job that walks characters reads those three as well.
#[inline]
fn enlist_given(mut world: DeferredWorld, _: HookContext) {
    if world.contains_resource::<WalkedAsGiven>() {
        return;
    }
    world.commands().queue(|world: &mut World| {
        if !world.contains_resource::<WalkedAsGiven>() {
            world.insert_resource(WalkedAsGiven);
            jobs::enlist_instead::<MoveIntent>(world, jobs::MOVE, walk::<Given>);
        }
    });
}

/// What the job reads of each character.
type Walker = (
    Entity,
    &'static MoveIntent,
    &'static Character,
    &'static Transform,
    &'static CharacterState,
    Option<&'static WalkOn>,
    Option<&'static FaceMovement>,
    Option<&'static MoveRelativeTo>,
);

/// What a character is walked by in a frame.
struct Driven {
    /// Metres a second along the ground.
    velocity: Vec3,
    /// Where a [`FaceMovement`] turns it to: the velocity it wishes for, or its
    /// override's.
    facing: Vec3,
    /// Whether a jump is asked for.
    jump: bool,
}

/// How the velocity of a character's frame is worked out: from its intent alone
/// ([`Plain`]), or also from what the game has put beside it ([`Given`]). The job is
/// compiled once for each a game uses.
trait Drive: 'static {
    /// What is kept from working the frame out until it is written.
    type Left: Send + Sync + 'static;
    /// What `entity` is walked by, wishing for `wished`. May change `character`
    /// before the walk.
    fn drive(
        world: &World,
        entity: Entity,
        wished: Vec3,
        jump: bool,
        character: &mut Character,
        seconds: f32,
    ) -> (Driven, Self::Left);
    /// After the walk. Whether a [`MoveOverride`] moved it and is still there: the
    /// state is [`CharacterState::Driven`] exactly as long as the component is.
    fn walked(left: &mut Self::Left, character: &Character) -> bool;
    /// Writes what was kept.
    fn write(entity: &mut EntityWorldMut, left: Self::Left);
}

/// By the intent alone.
struct Plain;

impl Drive for Plain {
    type Left = ();

    #[inline]
    fn drive(
        _: &World,
        _: Entity,
        wished: Vec3,
        jump: bool,
        _: &mut Character,
        _: f32,
    ) -> (Driven, ()) {
        let driven = Driven {
            velocity: wished,
            facing: wished,
            jump,
        };
        (driven, ())
    }

    #[inline]
    fn walked(_: &mut (), _: &Character) -> bool {
        false
    }

    #[inline]
    fn write(_: &mut EntityWorldMut, _: ()) {}
}

/// By the intent, and by a [`MoveOverride`], a [`MovePush`] and a [`Momentum`] where
/// the entity has them.
struct Given;

/// What [`Given`] keeps of a character's frame.
struct GivenLeft {
    /// The override as it is after this frame, and whether it is over.
    over: Option<(MoveOverride, bool)>,
    /// The velocity for its [`Momentum`], if it has one.
    velocity: Option<Vec3>,
}

impl Drive for Given {
    type Left = GivenLeft;

    #[inline]
    fn drive(
        world: &World,
        entity: Entity,
        wished: Vec3,
        jump: bool,
        character: &mut Character,
        seconds: f32,
    ) -> (Driven, GivenLeft) {
        let mut driven = Driven {
            velocity: wished,
            facing: wished,
            jump,
        };
        let mut left = GivenLeft {
            over: None,
            velocity: None,
        };
        let Ok(also) = world.get_entity(entity) else {
            return (driven, left);
        };
        // A frame as `Character::walk` counts it.
        let step = seconds.min(0.05);
        let momentum = also.get::<Momentum>();
        if let Some(&(mut over)) = also.get::<MoveOverride>() {
            let along = over.velocity.with_y(0.0);
            driven = Driven {
                velocity: along,
                facing: if over.turn { along } else { Vec3::ZERO },
                jump: false,
            };
            if over.vertical {
                // The walk takes a frame of gravity off: given back here, so that it
                // rises at exactly the speed asked for.
                character.rising = over.velocity.y + character.gravity * step;
                if over.velocity.y > 0.0 {
                    // (A character on the ground is kept there by its step down.)
                    character.grounded = false;
                }
            }
            let ended = over.step(seconds);
            left.over = Some((over, ended));
            left.velocity = momentum.map(|_| along);
        } else if let Some(momentum) = momentum {
            driven.velocity = momentum.towards(wished, character.grounded, step);
            left.velocity = Some(driven.velocity);
        }
        if let Some(push) = also.get::<MovePush>() {
            driven.velocity += push.0.with_y(0.0);
        }
        (driven, left)
    }

    #[inline]
    fn walked(left: &mut GivenLeft, character: &Character) -> bool {
        let Some((over, ended)) = &mut left.over else {
            return false;
        };
        *ended |= over.until_landed && character.grounded;
        !*ended
    }

    #[inline]
    fn write(entity: &mut EntityWorldMut, left: GivenLeft) {
        match left.over {
            Some((_, true)) => {
                entity.remove::<MoveOverride>();
            }
            Some((over, false)) => {
                if let Some(mut now) = entity.get_mut::<MoveOverride>()
                    && *now != over
                {
                    *now = over;
                }
            }
            None => {}
        }
        if let Some(velocity) = left.velocity
            && let Some(mut momentum) = entity.get_mut::<Momentum>()
            && momentum.velocity != velocity
        {
            momentum.velocity = velocity;
        }
    }
}

/// One character's frame, worked out and not yet written.
struct Step<L> {
    entity: Entity,
    character: Character,
    at: Transform,
    state: CharacterState,
    jumped: bool,
    landed: Option<f32>,
    held: bool,
    left: L,
}

/// What the job keeps between frames.
struct Motor<L> {
    walkers: QueryState<Walker>,
    /// This frame's results, kept so that nothing is allocated per frame.
    steps: Vec<Step<L>>,
}

/// The job: every character with a [`MoveIntent`] is worked out against the world as
/// the game left it, then written (only what changed, so `Changed<..>` means it).
#[inline]
fn walk<D: Drive>(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    // A stopped clock: nothing moves, and a jump asked for waits.
    if seconds <= 0.0 {
        return;
    }
    let state = state.get_or_insert_with(|| {
        Box::new(Motor::<D::Left> {
            walkers: world.query(),
            steps: Vec::new(),
        })
    });
    let Some(motor) = state.downcast_mut::<Motor<D::Left>>() else {
        return;
    };
    motor.steps.clear();
    for (entity, intent, character, at, was, walk_on, face, relative) in motor.walkers.iter(world) {
        let Some(collision) = collision_for(world, walk_on) else {
            continue;
        };
        let (forwards, right) = relative
            .and_then(|&MoveRelativeTo(camera)| axes(world, camera))
            .unwrap_or((Vec3::NEG_Z, Vec3::X));
        let (mut character, mut at) = (*character, *at);
        // A character that has never walked does not know yet that it stands on
        // anything (`grounded` is only found by walking), so a jump asked for in its
        // first frame was not made, and was forgotten. For that one frame, with a jump
        // wanted: stand first, without moving, to find the ground. (The state tells the
        // two apart: after any walk it is airborne whenever `grounded` is false.)
        if intent.jump && !character.grounded && was.grounded() {
            let mut stood = character;
            let feet = stood.walk(collision, at.translation, Vec3::ZERO, false, seconds);
            if stood.grounded {
                character = stood;
                at.translation = feet;
            }
        }
        let before = character;
        let crouched = character.crouch(collision, at.translation, intent.crouch);
        let wish = intent.wish.clamp_length_max(1.0);
        let wished = (forwards * wish.y + right * wish.x) * intent.speed(crouched);
        let (driven, mut left) =
            D::drive(world, entity, wished, intent.jump, &mut character, seconds);
        // (After the override, which may have set it.)
        let rising = character.rising;
        at.translation = character.walk(
            collision,
            at.translation,
            driven.velocity,
            driven.jump,
            seconds,
        );
        let overridden = D::walked(&mut left, &character);
        // What it wishes for says what it is doing; what moved it, where it turns to.
        let moving = wished.length_squared() > 0.01;
        if let (Some(face), true) = (face, driven.facing.length_squared() > 0.01) {
            let wanted = Quat::from_rotation_y(atan2(-driven.facing.x, -driven.facing.z));
            at.rotation = at
                .rotation
                .rotate_towards(wanted, face.turn_speed * seconds);
        }
        let state = if !character.grounded {
            if character.rising > 0.0 {
                CharacterState::Rising
            } else {
                CharacterState::Falling
            }
        } else if overridden {
            CharacterState::Driven
        } else if character.crouching {
            CharacterState::Crouching
        } else if !moving {
            CharacterState::Idle
        } else if intent.run {
            CharacterState::Running
        } else {
            CharacterState::Walking
        };
        motor.steps.push(Step {
            entity,
            character,
            at,
            state,
            jumped: driven.jump && before.grounded && state == CharacterState::Rising,
            // From the state and not from `grounded`, which is false on a character
            // that has never walked: standing where it was spawned is not a landing.
            landed: (was.airborne() && character.grounded).then(|| {
                // The speed it had come to in this frame, when the floor took it.
                (character.gravity * seconds.min(0.05) - rising).max(0.0)
            }),
            held: character.held_at_ledge && !before.held_at_ledge,
            left,
        });
    }
    for step in motor.steps.drain(..) {
        let Ok(mut entity) = world.get_entity_mut(step.entity) else {
            continue;
        };
        if let Some(mut character) = entity.get_mut::<Character>()
            && *character != step.character
        {
            *character = step.character;
        }
        if let Some(mut at) = entity.get_mut::<Transform>()
            && *at != step.at
        {
            *at = step.at;
        }
        if let Some(mut state) = entity.get_mut::<CharacterState>()
            && *state != step.state
        {
            *state = step.state;
        }
        // Taken, and not marked as changed: the game wrote the intent, not the engine.
        if let Some(mut intent) = entity.get_mut::<MoveIntent>()
            && intent.jump
        {
            intent.bypass_change_detection().jump = false;
        }
        D::write(&mut entity, step.left);
        let entity = step.entity;
        if step.jumped {
            world.write_message(Jumped { entity });
        }
        if let Some(speed) = step.landed {
            world.write_message(Landed { entity, speed });
        }
        if step.held {
            world.write_message(HeldAtLedge { entity });
        }
    }
}

/// "Forwards" and "right" along the ground for a stick read relative to `camera`: see
/// [`MoveRelativeTo`]. `None` if the entity is gone or looks straight up or down.
///
/// (The cameras are looked up by type and not through a query: a query would make
/// their components known to the world, and with them their jobs would be part of
/// every game that moves a character, camera or not.)
#[inline]
fn axes(world: &World, camera: Entity) -> Option<(Vec3, Vec3)> {
    let level = |v: Vec3| v.with_y(0.0).try_normalize();
    let from_yaw = |yaw: f32| Vec3::new(-sin(yaw), 0.0, -cos(yaw));
    let eye = world.get_entity(camera).ok()?;
    let forwards = if let Some(follow) = eye.get::<FollowCamera>() {
        match follow.swing {
            Swing::Fixed => from_yaw(follow.yaw),
            // While it aims, a free camera keeps its side in `yaw`.
            Swing::Free if follow.aiming != 0.0 => from_yaw(follow.yaw),
            Swing::Free => {
                let (target, _) = place(world, follow.target)?;
                level(target - eye.get::<Transform>()?.translation)?
            }
            Swing::Behind => {
                let (_, facing) = place(world, follow.target)?;
                Quat::from_rotation_y(follow.yaw) * level(facing * Vec3::NEG_Z)?
            }
        }
    } else if let Some(look) = eye.get::<FirstPerson>() {
        from_yaw(look.yaw)
    } else {
        level(place(world, camera)?.1 * Vec3::NEG_Z)?
    };
    Some((forwards, Vec3::new(-forwards.z, 0.0, forwards.x)))
}

/// Where an entity is in the world and how it is turned, as the cameras take it: its
/// `Transform` if it has no parent, else the place worked out for the last frame.
#[inline]
fn place(world: &World, entity: Entity) -> Option<(Vec3, Quat)> {
    let entity = world.get_entity(entity).ok()?;
    if entity.contains::<ChildOf>() {
        let (_, turn, at) = entity
            .get::<GlobalTransform>()?
            .to_scale_rotation_translation();
        Some((at, turn))
    } else {
        let own = entity.get::<Transform>()?;
        Some((own.translation, own.rotation))
    }
}

/// `app.property::<MoveIntent>("MoveIntent")`: an intent that wants nothing yet, with
/// the speeds of the numbers beside the property: `WalkSpeed`, `RunSpeed` and
/// `CrouchSpeed` (metres a second; the usual ones unless set). The property is a
/// switch: off (0, not ticked, `off`) makes nothing ([`Value::is_on`](crate::Value::is_on)).
impl crate::FromProperty for MoveIntent {
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        let usual = MoveIntent::default();
        value.is_on().then_some(MoveIntent {
            walk_speed: all.number("WalkSpeed").unwrap_or(usual.walk_speed),
            run_speed: all.number("RunSpeed").unwrap_or(usual.run_speed),
            crouch_speed: all.number("CrouchSpeed").unwrap_or(usual.crouch_speed),
            ..usual
        })
    }
}

/// `app.property::<FaceMovement>("FaceMovement")`: the property's number is the turning
/// speed in radians a second; a switch that is on (it arrives as 1) means the usual 10,
/// and one that is off (0, not ticked, `off`) makes nothing.
impl crate::FromProperty for FaceMovement {
    fn from_property(value: &crate::Value, _: &crate::Properties) -> Option<Self> {
        value.is_on().then_some(match value.number() {
            Some(speed) if speed > 0.0 && speed != 1.0 => FaceMovement { turn_speed: speed },
            _ => FaceMovement::default(),
        })
    }
}

/// `app.property::<Momentum>("Momentum")`: the usual rates, changed by the numbers
/// beside the property: `Acceleration` and `Deceleration` (metres a second each
/// second) and `AirControl` (the share of both in the air). Switched off, it makes
/// nothing.
impl crate::FromProperty for Momentum {
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        let usual = Momentum::default();
        value.is_on().then_some(Momentum {
            acceleration: all.number("Acceleration").unwrap_or(usual.acceleration),
            deceleration: all.number("Deceleration").unwrap_or(usual.deceleration),
            air: all.number("AirControl").unwrap_or(usual.air),
            ..usual
        })
    }
}

/// `app.property_in_scene::<MoveRelativeTo>("MoveRelativeTo")`: the property names the
/// object (a camera, usually) whose facing the stick's "up" follows.
impl crate::FromScene for MoveRelativeTo {
    fn from_scene(
        value: &crate::Value,
        _: &crate::Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(target) = scene.named(value) {
            entity.insert(MoveRelativeTo(target));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::levels::Levels;
    use crate::scene::{Collision, SceneId, Scenes};
    use alloc::vec;
    use bevy_app::App;
    use bevy_ecs::message::Messages;

    /// The seconds of a test frame.
    const FRAME: f32 = 0.02;

    /// A square floor at `height`, 40 m across.
    fn floor(height: f32) -> Collision {
        let (a, b, c, d) = (
            Vec3::new(-20.0, height, -20.0),
            Vec3::new(-20.0, height, 20.0),
            Vec3::new(20.0, height, 20.0),
            Vec3::new(20.0, height, -20.0),
        );
        Collision::from_triangles(vec![[a, b, c], [a, c, d]])
    }

    /// The plugin's part, with a clock that moves 20 ms a frame, and one floor.
    fn app() -> (App, SceneId) {
        use bevy_app::PostUpdate;
        crate::time::install();
        let mut app = App::new();
        app.add_plugins(bevy_time::TimePlugin)
            .insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(20),
            ))
            .init_resource::<jobs::Jobs>()
            .insert_resource(Scenes::default())
            .insert_resource(Levels::default())
            .add_systems(PostUpdate, jobs::run);
        let level = app
            .world_mut()
            .resource_mut::<Scenes>()
            .add_collision(floor(0.0));
        // The first update has no time in it: the clock starts here.
        app.update();
        (app, level)
    }

    fn frames(app: &mut App, count: u32) {
        for _ in 0..count {
            app.update();
        }
    }

    fn feet(app: &App, entity: Entity) -> Vec3 {
        app.world().get::<Transform>(entity).unwrap().translation
    }

    fn state(app: &App, entity: Entity) -> CharacterState {
        *app.world().get::<CharacterState>(entity).unwrap()
    }

    fn intent(app: &mut App, entity: Entity) -> Mut<'_, MoveIntent> {
        app.world_mut().get_mut::<MoveIntent>(entity).unwrap()
    }

    fn count<M: Message>(app: &mut App) -> usize {
        app.world_mut()
            .resource_mut::<Messages<M>>()
            .drain()
            .count()
    }

    #[test]
    fn an_intent_alone_makes_a_character_that_walks() {
        let (mut app, _) = app();
        let walker = app.world_mut().spawn(MoveIntent::default()).id();
        frames(&mut app, 2);
        assert_eq!(state(&app, walker), CharacterState::Idle);
        assert!(app.world().get::<Character>(walker).unwrap().grounded);
        // Standing where it was spawned is not a landing.
        assert_eq!(count::<Landed>(&mut app), 0);
        intent(&mut app, walker).wish = Vec2::Y;
        frames(&mut app, 50);
        // Fifty frames at 4 m/s along −z.
        let at = feet(&app, walker);
        assert!((at.z + 4.0).abs() < 0.01 && at.x == 0.0, "{at:?}");
        assert_eq!(state(&app, walker), CharacterState::Walking);
        intent(&mut app, walker).run = true;
        frames(&mut app, 1);
        assert_eq!(state(&app, walker), CharacterState::Running);
        assert!((feet(&app, walker).z - (at.z - 6.5 * FRAME)).abs() < 0.001);
        // Half a stick is half the speed; a stick pushed too far counts as 1.
        let mut wants = intent(&mut app, walker);
        (wants.run, wants.wish) = (false, Vec2::new(0.5, 0.0));
        let at = feet(&app, walker);
        frames(&mut app, 1);
        assert!((feet(&app, walker).x - (at.x + 2.0 * FRAME)).abs() < 0.001);
        intent(&mut app, walker).wish = Vec2::new(3.0, 0.0);
        let at = feet(&app, walker);
        frames(&mut app, 1);
        assert!((feet(&app, walker).x - (at.x + 4.0 * FRAME)).abs() < 0.001);
        intent(&mut app, walker).stop();
        frames(&mut app, 1);
        assert_eq!(state(&app, walker), CharacterState::Idle);
    }

    #[test]
    fn a_jump_is_taken_and_tells_of_itself() {
        let (mut app, _) = app();
        let walker = app.world_mut().spawn(MoveIntent::default()).id();
        frames(&mut app, 2);
        intent(&mut app, walker).jump = true;
        frames(&mut app, 1);
        assert_eq!(state(&app, walker), CharacterState::Rising);
        assert!(!intent(&mut app, walker).jump);
        assert_eq!(count::<Jumped>(&mut app), 1);
        // Asked for again in the air: taken, and no jump.
        intent(&mut app, walker).jump = true;
        frames(&mut app, 1);
        assert!(!intent(&mut app, walker).jump);
        assert_eq!(count::<Jumped>(&mut app), 0);
        let mut seen = vec![CharacterState::Rising];
        let mut landings = Vec::new();
        for _ in 0..60 {
            app.update();
            let now = state(&app, walker);
            if seen.last() != Some(&now) {
                seen.push(now);
            }
            landings.extend(app.world_mut().resource_mut::<Messages<Landed>>().drain());
        }
        assert_eq!(
            seen,
            [
                CharacterState::Rising,
                CharacterState::Falling,
                CharacterState::Idle
            ]
        );
        assert_eq!(landings.len(), 1);
        assert_eq!(landings[0].entity, walker);
        // It left at 7.5 m/s and comes back about as fast.
        assert!(
            (landings[0].speed - 7.5).abs() < 0.5,
            "{}",
            landings[0].speed
        );
        assert_eq!(feet(&app, walker).y, 0.0);
    }

    #[test]
    fn a_jump_asked_for_in_the_first_frame_is_made() {
        let (mut app, _) = app();
        let jump = MoveIntent {
            jump: true,
            ..MoveIntent::default()
        };
        // On the floor, and never walked: it does not know yet that it stands.
        let walker = app.world_mut().spawn(jump).id();
        frames(&mut app, 1);
        assert_eq!(state(&app, walker), CharacterState::Rising);
        assert!(!intent(&mut app, walker).jump);
        assert_eq!(count::<Jumped>(&mut app), 1);
        // The same height as a jump from a character that had stood for a while.
        let stood = app.world_mut().spawn(MoveIntent::default()).id();
        frames(&mut app, 3);
        let first = app.world_mut().spawn(jump).id();
        intent(&mut app, stood).jump = true;
        frames(&mut app, 1);
        assert_eq!(feet(&app, first).y, feet(&app, stood).y);
        assert_eq!(count::<Jumped>(&mut app), 2);
        // In the air there is nothing to jump from: it falls as one that asked for
        // nothing does, no faster, and tells of no jump.
        let high = Transform::from_xyz(5.0, 3.0, 0.0);
        let asked = app.world_mut().spawn((jump, high)).id();
        let quiet = app.world_mut().spawn((MoveIntent::default(), high)).id();
        frames(&mut app, 1);
        assert_eq!(state(&app, asked), CharacterState::Falling);
        assert_eq!(feet(&app, asked), feet(&app, quiet));
        assert!(feet(&app, asked).y < 3.0);
        assert!(!intent(&mut app, asked).jump);
        assert_eq!(count::<Jumped>(&mut app), 0);
    }

    #[test]
    fn the_state_changes_only_when_it_is_different() {
        let (mut app, _) = app();
        let walker = app.world_mut().spawn(MoveIntent::default()).id();
        #[derive(Resource, Default)]
        struct Changes(u32);
        app.init_resource::<Changes>().add_systems(
            bevy_app::Update,
            |changed: Query<(), Changed<CharacterState>>, mut changes: ResMut<Changes>| {
                changes.0 += changed.iter().count() as u32;
            },
        );
        frames(&mut app, 5);
        // Once: when it was added.
        assert_eq!(app.world().resource::<Changes>().0, 1);
        intent(&mut app, walker).wish = Vec2::X;
        frames(&mut app, 20);
        assert_eq!(app.world().resource::<Changes>().0, 2);
        intent(&mut app, walker).crouch = true;
        frames(&mut app, 20);
        assert_eq!(state(&app, walker), CharacterState::Crouching);
        assert_eq!(app.world().resource::<Changes>().0, 3);
    }

    #[test]
    fn each_walks_on_its_own_level() {
        let (mut app, low) = app();
        let high = app
            .world_mut()
            .resource_mut::<Scenes>()
            .add_collision(floor(3.0));
        let world = app.world_mut();
        let below = world.spawn((MoveIntent::default(), WalkOn(low))).id();
        let above = world
            .spawn((
                MoveIntent::default(),
                WalkOn(high),
                Transform::from_xyz(0.0, 3.0, 0.0),
            ))
            .id();
        // Two levels and no word of which: it stays where it is.
        let lost = world
            .spawn((MoveIntent::default(), Transform::from_xyz(5.0, 1.0, 0.0)))
            .id();
        for walker in [below, above, lost] {
            world.get_mut::<MoveIntent>(walker).unwrap().wish = Vec2::Y;
        }
        frames(&mut app, 25);
        assert!((feet(&app, below) - Vec3::new(0.0, 0.0, -2.0)).length() < 0.01);
        assert!((feet(&app, above) - Vec3::new(0.0, 3.0, -2.0)).length() < 0.01);
        assert_eq!(feet(&app, lost), Vec3::new(5.0, 1.0, 0.0));
    }

    #[test]
    fn it_turns_to_where_it_goes_at_its_speed() {
        let (mut app, _) = app();
        let walker = app
            .world_mut()
            .spawn((MoveIntent::default(), FaceMovement { turn_speed: 5.0 }))
            .id();
        // To the right: a quarter turn, at 0.1 radians a frame.
        intent(&mut app, walker).wish = Vec2::X;
        frames(&mut app, 5);
        let front =
            |app: &App| app.world().get::<Transform>(walker).unwrap().rotation * Vec3::NEG_Z;
        let turned = front(&app).x.asin();
        assert!((turned - 0.5).abs() < 0.01, "{turned}");
        frames(&mut app, 20);
        assert!((front(&app) - Vec3::X).length() < 0.001);
        // Standing, it keeps its facing.
        intent(&mut app, walker).stop();
        frames(&mut app, 5);
        assert!((front(&app) - Vec3::X).length() < 0.001);
    }

    #[test]
    fn forwards_is_where_the_camera_was_told_to_be() {
        let (mut app, _) = app();
        let walker = app.world_mut().spawn(MoveIntent::default()).id();
        frames(&mut app, 2);
        let world = app.world_mut();
        // A fixed camera on the +x side, looking along −x: its `Transform` says
        // something else and is not asked.
        let mut fixed = FollowCamera::new(walker).swing(Swing::Fixed);
        fixed.yaw = core::f32::consts::FRAC_PI_2;
        let camera = world.spawn(Transform::from_xyz(0.0, 3.0, 7.0)).id();
        world.entity_mut(camera).insert(fixed);
        world.entity_mut(walker).insert(MoveRelativeTo(camera));
        let (forwards, right) = axes(world, camera).unwrap();
        assert!((forwards - Vec3::NEG_X).length() < 1e-5 && (right - Vec3::NEG_Z).length() < 1e-5);
        // A free camera: from its place to its target, whichever way it is turned.
        let mut free = FollowCamera::new(walker);
        world.entity_mut(camera).insert((
            free,
            Transform::from_xyz(-6.0, 3.0, 0.0).with_rotation(Quat::from_rotation_y(2.0)),
        ));
        let (forwards, right) = axes(world, camera).unwrap();
        assert!((forwards - Vec3::X).length() < 1e-5 && (right - Vec3::Z).length() < 1e-5);
        // ... and from its `yaw` while it aims.
        (free.aiming, free.yaw) = (0.5, 0.0);
        world.entity_mut(camera).insert(free);
        assert!((axes(world, camera).unwrap().0 - Vec3::NEG_Z).length() < 1e-5);
        // Behind a target that faces +x.
        world
            .entity_mut(walker)
            .insert(Transform::from_rotation(Quat::from_rotation_y(
                -core::f32::consts::FRAC_PI_2,
            )));
        world
            .entity_mut(camera)
            .insert(FollowCamera::new(walker).swing(Swing::Behind));
        assert!((axes(world, camera).unwrap().0 - Vec3::X).length() < 1e-5);
        // A first-person view, by its yaw.
        let mut look = FirstPerson::new(crate::Port::ONE);
        look.yaw = core::f32::consts::PI;
        let head = world.spawn((Transform::IDENTITY, look)).id();
        assert!((axes(world, head).unwrap().0 - Vec3::Z).length() < 1e-5);
        // Anything else, by the way it faces; and nothing for an entity that is gone.
        let sign = world
            .spawn(Transform::from_rotation(Quat::from_rotation_y(
                core::f32::consts::FRAC_PI_2,
            )))
            .id();
        assert!((axes(world, sign).unwrap().0 - Vec3::NEG_X).length() < 1e-5);
        world.despawn(sign);
        assert!(axes(world, sign).is_none());

        // The job uses it: stick up walks along +x for the camera behind.
        world.entity_mut(walker).insert(Transform::IDENTITY);
        world.entity_mut(camera).insert((
            FollowCamera::new(walker).swing(Swing::Fixed),
            Transform::from_xyz(-6.0, 3.0, 0.0),
        ));
        world.get_mut::<FollowCamera>(camera).unwrap().yaw = -core::f32::consts::FRAC_PI_2;
        world.get_mut::<MoveIntent>(walker).unwrap().wish = Vec2::Y;
        // (One frame: the camera's own job runs after this one, and is not the subject.)
        let before = feet(&app, walker);
        frames(&mut app, 1);
        let moved = feet(&app, walker) - before;
        assert!(
            (moved - Vec3::X * 4.0 * FRAME).length() < 0.001,
            "{moved:?}"
        );
    }

    #[test]
    fn a_ledge_guard_tells_once() {
        let (mut app, level) = app();
        // A floor that ends at z = −2, high above nothing.
        let (a, b, c, d) = (
            Vec3::new(-5.0, 0.0, -2.0),
            Vec3::new(-5.0, 0.0, 5.0),
            Vec3::new(5.0, 0.0, 5.0),
            Vec3::new(5.0, 0.0, -2.0),
        );
        app.world_mut()
            .resource_mut::<Scenes>()
            .set_collision(level, Collision::from_triangles(vec![[a, b, c], [a, c, d]]));
        let careful = Character {
            max_drop: Some(1.0),
            ..Character::default()
        };
        let walker = app.world_mut().spawn((MoveIntent::default(), careful)).id();
        intent(&mut app, walker).wish = Vec2::Y;
        let mut told = 0;
        for _ in 0..60 {
            app.update();
            told += count::<HeldAtLedge>(&mut app);
        }
        let at = feet(&app, walker);
        assert!(at.y == 0.0 && at.z >= -2.0 && at.z < -1.5, "{at:?}");
        assert!(app.world().get::<Character>(walker).unwrap().held_at_ledge);
        assert_eq!(told, 1);
    }

    #[test]
    fn a_character_without_an_intent_has_no_job() {
        let (mut app, _) = app();
        let still = app
            .world_mut()
            .spawn((Character::default(), Transform::from_xyz(0.0, 5.0, 0.0)))
            .id();
        frames(&mut app, 10);
        assert_eq!(feet(&app, still).y, 5.0);
        assert!(app.world().get_resource::<Messages<Landed>>().is_none());
        // A stopped clock moves nothing and keeps the jump for later.
        let walker = app.world_mut().spawn(MoveIntent::default()).id();
        frames(&mut app, 2);
        app.insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
            Duration::ZERO,
        ));
        intent(&mut app, walker).jump = true;
        frames(&mut app, 3);
        assert!(intent(&mut app, walker).jump);
        assert_eq!(state(&app, walker), CharacterState::Idle);
    }

    /// A wall across the floor at z = `z`, 3 m high, facing +z.
    fn wall(app: &mut App, level: SceneId, z: f32) {
        let (a, b, c, d) = (
            Vec3::new(-20.0, 0.0, z),
            Vec3::new(20.0, 0.0, z),
            Vec3::new(20.0, 3.0, z),
            Vec3::new(-20.0, 3.0, z),
        );
        let (e, f, g, h) = (
            Vec3::new(-20.0, 0.0, -20.0),
            Vec3::new(-20.0, 0.0, 20.0),
            Vec3::new(20.0, 0.0, 20.0),
            Vec3::new(20.0, 0.0, -20.0),
        );
        let triangles = vec![[e, f, g], [e, g, h], [a, b, c], [a, c, d]];
        app.world_mut()
            .resource_mut::<Scenes>()
            .set_collision(level, Collision::from_triangles(triangles));
    }

    fn given<C: Component + Copy>(app: &App, entity: Entity) -> Option<C> {
        app.world().get::<C>(entity).copied()
    }

    #[test]
    fn a_dash_replaces_the_wish_for_its_time_and_then_is_gone() {
        let (mut app, _) = app();
        let walker = app.world_mut().spawn(MoveIntent::default()).id();
        frames(&mut app, 2);
        // It wishes to go along −z; the dash goes along +x at 10 m/s for 0.2 s.
        intent(&mut app, walker).wish = Vec2::Y;
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::timed(Vec3::X * 10.0, 0.2));
        frames(&mut app, 1);
        assert_eq!(state(&app, walker), CharacterState::Driven);
        assert!((feet(&app, walker) - Vec3::X * 10.0 * FRAME).length() < 1e-4);
        // A jump asked for during it is taken and not made.
        intent(&mut app, walker).jump = true;
        frames(&mut app, 8);
        assert!(!intent(&mut app, walker).jump);
        assert_eq!(count::<Jumped>(&mut app), 0);
        assert!(given::<MoveOverride>(&app, walker).is_some());
        assert_eq!(state(&app, walker), CharacterState::Driven);
        // The tenth frame is its last: 2 m covered, none of them along the wish. The
        // component is gone and the state is the wish's again, in the same frame.
        frames(&mut app, 1);
        assert!(given::<MoveOverride>(&app, walker).is_none());
        let at = feet(&app, walker);
        assert!((at - Vec3::X * 2.0).length() < 1e-3, "{at:?}");
        assert_eq!(state(&app, walker), CharacterState::Walking);
        // From the next frame it walks by its wish.
        frames(&mut app, 1);
        assert!((feet(&app, walker) - (at - Vec3::Z * 4.0 * FRAME)).length() < 1e-4);
    }

    #[test]
    fn a_slide_slows_to_rest_and_a_hold_stands() {
        let (mut app, _) = app();
        let walker = app
            .world_mut()
            .spawn((MoveIntent::default(), FaceMovement::default()))
            .id();
        frames(&mut app, 2);
        // 8 m/s losing 16 a second: half a second, 25 frames, about 8² ÷ 32 = 2 m.
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::slowing(Vec3::NEG_Z * 8.0, 16.0));
        frames(&mut app, 24);
        assert!(given::<MoveOverride>(&app, walker).is_some());
        frames(&mut app, 1);
        assert!(given::<MoveOverride>(&app, walker).is_none());
        let at = feet(&app, walker);
        // (Each frame moves at the speed it began with: half a frame of 8 m/s more.)
        assert!((at.z + 2.0 + 4.0 * FRAME).abs() < 1e-3, "{at:?}");
        assert_eq!(state(&app, walker), CharacterState::Idle);
        // Held: it wishes to go and does not, and does not turn to its wish either.
        let facing = app.world().get::<Transform>(walker).unwrap().rotation;
        intent(&mut app, walker).wish = Vec2::X;
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::hold(0.1));
        frames(&mut app, 4);
        assert_eq!(state(&app, walker), CharacterState::Driven);
        frames(&mut app, 1);
        assert_eq!(feet(&app, walker), at);
        assert_eq!(state(&app, walker), CharacterState::Walking);
        assert_eq!(
            app.world().get::<Transform>(walker).unwrap().rotation,
            facing
        );
        frames(&mut app, 1);
        assert!(feet(&app, walker).x > at.x);
    }

    #[test]
    fn an_override_is_stopped_by_a_wall_and_can_keep_its_facing() {
        let (mut app, level) = app();
        wall(&mut app, level, -1.0);
        let walker = app
            .world_mut()
            .spawn((MoveIntent::default(), FaceMovement::default()))
            .id();
        frames(&mut app, 2);
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::timed(Vec3::NEG_Z * 20.0, 0.2).keep_facing());
        frames(&mut app, 12);
        // 4 m asked for; the wall is a metre away and the character 0.35 m wide.
        let at = feet(&app, walker);
        assert!((at.z + 0.65).abs() < 0.01, "{at:?}");
        assert!(given::<MoveOverride>(&app, walker).is_none());
        assert_eq!(
            app.world().get::<Transform>(walker).unwrap().rotation,
            Quat::IDENTITY
        );
    }

    #[test]
    fn a_plunge_falls_at_its_speed_until_it_lands() {
        let (mut app, _) = app();
        let spawn = |app: &mut App, x: f32| {
            app.world_mut()
                .spawn((MoveIntent::default(), Transform::from_xyz(x, 6.0, 0.0)))
                .id()
        };
        let (plunger, faller) = (spawn(&mut app, 0.0), spawn(&mut app, 3.0));
        frames(&mut app, 1);
        app.world_mut()
            .entity_mut(plunger)
            .insert(MoveOverride::down(25.0));
        let mut high = feet(&app, plunger).y;
        let mut landed = Vec::new();
        let mut took = 0;
        for frame in 1..=60 {
            app.update();
            let now = feet(&app, plunger).y;
            if now > 0.0 {
                // Exactly its speed, every frame, whatever gravity has added up to.
                assert!((high - now - 25.0 * FRAME).abs() < 1e-4, "frame {frame}");
                assert_eq!(state(&app, plunger), CharacterState::Falling);
            } else if took == 0 {
                took = frame;
            }
            high = now;
            landed.extend(app.world_mut().resource_mut::<Messages<Landed>>().drain());
        }
        // 6 m at 25 m/s: 0.24 s, 12 frames. Falling freely takes about 0.77 s and
        // ends at 15.5 m/s.
        assert!((11..=13).contains(&took), "{took}");
        assert!(given::<MoveOverride>(&app, plunger).is_none());
        assert_eq!(state(&app, plunger), CharacterState::Idle);
        assert_eq!(landed.len(), 2);
        assert_eq!(landed[0].entity, plunger);
        assert!((landed[0].speed - 25.0).abs() < 1e-3, "{}", landed[0].speed);
        assert!(landed[1].entity == faller && landed[1].speed < 16.0);
    }

    #[test]
    fn up_and_down_can_be_the_overrides_too() {
        let (mut app, _) = app();
        let walker = app
            .world_mut()
            .spawn((MoveIntent::default(), Transform::from_xyz(0.0, 3.0, 0.0)))
            .id();
        frames(&mut app, 1);
        // A dash through the air: it does not drop.
        let from = feet(&app, walker);
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::timed(Vec3::X * 5.0, 0.2).vertical());
        frames(&mut app, 10);
        let at = feet(&app, walker);
        assert!((at - (from + Vec3::X)).length() < 1e-3, "{at:?}");
        // Thrown up from the ground at 5 m/s for a fifth of a second: a metre, and
        // nothing says it jumped.
        frames(&mut app, 60);
        assert_eq!(feet(&app, walker).y, 0.0);
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::timed(Vec3::Y * 5.0, 0.2).vertical());
        frames(&mut app, 5);
        assert_eq!(state(&app, walker), CharacterState::Rising);
        frames(&mut app, 5);
        assert!((feet(&app, walker).y - 1.0).abs() < 1e-3);
        assert_eq!(count::<Jumped>(&mut app), 0);
        // Without `vertical`, gravity pulls an overridden character as any other.
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::new(Vec3::X));
        frames(&mut app, 40);
        assert_eq!(feet(&app, walker).y, 0.0);
        assert_eq!(state(&app, walker), CharacterState::Driven);
        // One without an end stays until the game removes it.
        assert!(given::<MoveOverride>(&app, walker).is_some());
    }

    #[test]
    fn a_capsule_is_thrown_up_by_an_override_as_a_ball_is() {
        let (mut app, _) = app();
        let capsule = Character {
            shape: crate::CharacterShape::Capsule,
            ..Character::default()
        };
        let walker = app.world_mut().spawn((MoveIntent::default(), capsule)).id();
        frames(&mut app, 3);
        let ground = feet(&app, walker).y;
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::timed(Vec3::Y * 5.0, 0.2).vertical());
        frames(&mut app, 10);
        assert!((feet(&app, walker).y - ground - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_push_is_added_and_changes_neither_state_nor_facing() {
        let (mut app, level) = app();
        wall(&mut app, level, -1.0);
        let walker = app
            .world_mut()
            .spawn((MovePush(Vec3::new(2.0, 9.0, 0.0)), FaceMovement::default()))
            .id();
        frames(&mut app, 10);
        // Pushed along +x at 2 m/s (the 9 upwards is not used), standing all the while.
        let at = feet(&app, walker);
        assert!(
            (at - Vec3::X * 2.0 * 10.0 * FRAME).length() < 1e-3,
            "{at:?}"
        );
        assert_eq!(state(&app, walker), CharacterState::Idle);
        assert_eq!(
            app.world().get::<Transform>(walker).unwrap().rotation,
            Quat::IDENTITY
        );
        // Walking against it at 4 m/s: 2 m/s the other way, and Walking.
        intent(&mut app, walker).wish = Vec2::NEG_X;
        frames(&mut app, 1);
        assert!((feet(&app, walker).x - (at.x - 2.0 * FRAME)).abs() < 1e-4);
        assert_eq!(state(&app, walker), CharacterState::Walking);
        // Into the wall: stopped, as a walk is.
        intent(&mut app, walker).stop();
        app.world_mut().get_mut::<MovePush>(walker).unwrap().0 = Vec3::NEG_Z * 10.0;
        frames(&mut app, 30);
        assert!((feet(&app, walker).z + 0.65).abs() < 0.01);
        // Added to an override as well.
        app.world_mut().get_mut::<MovePush>(walker).unwrap().0 = Vec3::X;
        let at = feet(&app, walker);
        app.world_mut()
            .entity_mut(walker)
            .insert(MoveOverride::timed(Vec3::X * 3.0, 0.1));
        frames(&mut app, 5);
        assert!((feet(&app, walker).x - at.x - 4.0 * 5.0 * FRAME).abs() < 1e-3);
    }

    #[test]
    fn momentum_takes_time_to_reach_a_speed_and_to_lose_it() {
        let (mut app, _) = app();
        let world = app.world_mut();
        let heavy = world.spawn(Momentum::new(8.0, 16.0)).id();
        let light = world
            .spawn((MoveIntent::default(), Transform::from_xyz(3.0, 0.0, 0.0)))
            .id();
        frames(&mut app, 2);
        for walker in [heavy, light] {
            intent(&mut app, walker).wish = Vec2::Y;
        }
        frames(&mut app, 1);
        // Without it: at full speed in the first frame. With it: 8 m/s² × one frame.
        assert!((feet(&app, light).z + 4.0 * FRAME).abs() < 1e-5);
        assert!((feet(&app, heavy).z + 8.0 * FRAME * FRAME).abs() < 1e-5);
        assert_eq!(state(&app, heavy), CharacterState::Walking);
        // 4 m/s is reached after half a second, 25 frames.
        frames(&mut app, 23);
        let speed = |app: &App| given::<Momentum>(app, heavy).unwrap().velocity.length();
        assert!(speed(&app) < 4.0);
        frames(&mut app, 1);
        assert!((speed(&app) - 4.0).abs() < 1e-4);
        let at = feet(&app, heavy);
        frames(&mut app, 1);
        assert!((feet(&app, heavy).z - (at.z - 4.0 * FRAME)).abs() < 1e-4);
        // Let go: the one stands in that frame, the other goes on for a quarter of a
        // second (4 ÷ 16) and half a metre (4² ÷ 32), wishing to stand all the while.
        for walker in [heavy, light] {
            intent(&mut app, walker).stop();
        }
        let (at, light_at) = (feet(&app, heavy), feet(&app, light));
        frames(&mut app, 1);
        assert_eq!(feet(&app, light), light_at);
        assert_eq!(state(&app, heavy), CharacterState::Idle);
        frames(&mut app, 11);
        assert!(speed(&app) > 0.0);
        frames(&mut app, 1);
        assert_eq!(speed(&app), 0.0);
        let went = at.z - feet(&app, heavy).z;
        assert!((went - (0.5 - 2.0 * FRAME)).abs() < 1e-3, "{went}");
    }

    #[test]
    fn a_character_with_momentum_slows_down_from_a_dash() {
        let (mut app, _) = app();
        let walker = app
            .world_mut()
            .spawn((
                Momentum::new(10.0, 10.0),
                MoveOverride::timed(Vec3::X * 6.0, 0.1),
            ))
            .id();
        frames(&mut app, 5);
        assert!(given::<MoveOverride>(&app, walker).is_none());
        let at = feet(&app, walker);
        assert!((at.x - 0.6).abs() < 1e-3, "{at:?}");
        assert_eq!(
            given::<Momentum>(&app, walker).unwrap().velocity,
            Vec3::X * 6.0
        );
        // 6 m/s losing 10 a second: 0.6 s more, 30 frames.
        frames(&mut app, 29);
        assert!(given::<Momentum>(&app, walker).unwrap().velocity.x > 0.0);
        frames(&mut app, 1);
        assert_eq!(
            given::<Momentum>(&app, walker).unwrap().velocity,
            Vec3::ZERO
        );
        assert!(feet(&app, walker).x - at.x > 1.5);
        // In the air with no air control, the stick changes nothing.
        let floaty = app
            .world_mut()
            .spawn((
                Momentum::new(10.0, 10.0).with_air(0.0),
                Transform::from_xyz(0.0, 5.0, 5.0),
            ))
            .id();
        intent(&mut app, floaty).wish = Vec2::X;
        frames(&mut app, 10);
        assert_eq!(feet(&app, floaty).x, 0.0);
    }

    #[test]
    fn whichever_comes_first_the_job_is_the_one_that_reads_them() {
        // The override before any intent, and an intent before any override.
        for override_first in [true, false] {
            let (mut app, _) = app();
            let world = app.world_mut();
            let (plain, dashing);
            if override_first {
                dashing = world.spawn(MoveOverride::new(Vec3::X)).id();
                plain = world.spawn(MoveIntent::default()).id();
            } else {
                plain = world.spawn(MoveIntent::default()).id();
                app.update();
                dashing = app.world_mut().spawn(MoveOverride::new(Vec3::X)).id();
            }
            frames(&mut app, 10);
            assert!(feet(&app, dashing).x > 0.15, "{override_first}");
            assert_eq!(feet(&app, plain), Vec3::ZERO);
            assert_eq!(state(&app, plain), CharacterState::Idle);
        }
    }

    #[test]
    fn blender_properties_make_an_intent_and_its_turning() {
        use crate::{FromProperty, Properties, Value};
        use alloc::string::String;
        let all = Properties(vec![
            (String::from("WalkSpeed"), Value::Number(3.0)),
            (String::from("RunSpeed"), Value::Number(5.0)),
            (String::from("CrouchSpeed"), Value::Number(1.5)),
        ]);
        let on = Value::Number(1.0);
        let intent = MoveIntent::from_property(&on, &all).unwrap();
        assert_eq!(intent, MoveIntent::default().speeds(3.0, 5.0, 1.5));
        let plain = MoveIntent::from_property(&on, &Properties::default());
        assert_eq!(plain, Some(MoveIntent::default()));
        // A switch is the usual turning; another number is radians a second.
        assert_eq!(
            FaceMovement::from_property(&on, &all),
            Some(FaceMovement::default())
        );
        let slow = FaceMovement::from_property(&Value::Number(6.0), &all);
        assert_eq!(slow, Some(FaceMovement { turn_speed: 6.0 }));
        // Momentum, with its rates beside it.
        let rates = Properties(vec![
            (String::from("Acceleration"), Value::Number(12.0)),
            (String::from("AirControl"), Value::Number(0.25)),
        ]);
        let momentum = Momentum::from_property(&on, &rates).unwrap();
        assert_eq!(
            momentum,
            Momentum::new(12.0, Momentum::default().deceleration).with_air(0.25)
        );
        // Switched off, each makes nothing.
        for off in [Value::Number(0.0), Value::Text(String::from("off"))] {
            assert_eq!(MoveIntent::from_property(&off, &all), None);
            assert_eq!(FaceMovement::from_property(&off, &all), None);
            assert_eq!(Momentum::from_property(&off, &all), None);
            assert!(crate::Character::from_property(&off, &all).is_none());
            assert!(crate::AimTarget::from_property(&off, &all).is_none());
        }
        assert!(crate::Character::from_property(&on, &all).is_some());
        assert!(crate::AimTarget::from_property(&on, &all).is_some());
    }

    #[test]
    fn moving_relative_to_a_named_object() {
        use crate::properties::place_for_test;
        use crate::{Properties, Value};
        use alloc::string::String;
        let mut world = World::new();
        let (walker, camera) = (world.spawn_empty().id(), world.spawn_empty().id());
        let name = |name: &str| {
            Properties(alloc::vec![(
                String::from("MoveRelativeTo"),
                Value::Text(String::from(name))
            )])
        };
        place_for_test::<MoveRelativeTo>(
            &mut world,
            walker,
            "MoveRelativeTo",
            &name("Eye"),
            &[("Camera", camera)],
        );
        assert!(world.get::<MoveRelativeTo>(walker).is_none());
        place_for_test::<MoveRelativeTo>(
            &mut world,
            walker,
            "MoveRelativeTo",
            &name("Camera"),
            &[("Camera", camera)],
        );
        assert_eq!(
            world.get::<MoveRelativeTo>(walker).map(|to| to.0),
            Some(camera)
        );
    }
}
