//! Input as a component: what an entity's player, or whatever stands in for one, is
//! doing with the game's actions this frame.
//!
//! - [`PlayerInput`]: which controller port drives this entity;
//! - [`ActionState`]: the entity's actions this frame: pressed, just pressed, just
//!   released, how long held, values and directions, and whether an action was pressed
//!   a moment ago (a buffered press). Filled at the start of every frame from the
//!   port's part of the action map ([`Actions`]), or written by the game for an entity
//!   that no controller drives: a guard, a replay, a demo. Everything that reads it
//!   (the game's systems, [`MoveFromAction`]) cannot tell the two apart;
//! - [`MoveFromAction`]: writes the entity's [`MoveIntent`] from its `ActionState`, so
//!   a character that walks, runs, jumps and crouches needs no system of the game's.
//!
//! ```ignore
//! const MOVE: Action = Action(0);
//! const JUMP: Action = Action(1);
//!
//! fn setup(mut commands: Commands, mut actions: ResMut<Actions>) {
//!     actions.bind(MOVE, Binding::LeftStick);
//!     actions.bind(JUMP, Binding::Button(GamepadButton::South));
//!     // One character for each controller, and nothing else to write.
//!     for port in [Port::ONE, Port::TWO] {
//!         commands.spawn((PlayerInput(port), MoveFromAction::new(MOVE).jump(JUMP)));
//!     }
//! }
//!
//! fn attack(fighters: Query<(Entity, &ActionState)>) {
//!     for (fighter, actions) in &fighters {
//!         if actions.just_pressed(ATTACK) { /* this fighter swings, whoever plays it */ }
//!     }
//! }
//! ```
//!
//! The job that fills the states runs in `PreUpdate`, after the action map has been
//! worked out, so every system from `Update` on sees this frame's input. The job that
//! writes the intents runs after `Update` and before [`jobs::MOVE`]. A game that names
//! none of these components has none of this code.
//!
//! Every function here is `#[inline]`, as in `hits.rs` and for the same reason.
//!
//! `docs/input.md` ("Input as a component: ActionState") is the guide.
use crate::actions::{Action, ActionMap, Actions};
use crate::collide::Character;
use crate::input::Port;
use crate::jobs::{self, State};
use crate::motor::MoveIntent;
use bevy_ecs::component::{ComponentId, Mutable, RequiredComponentsRegistrator, StorageType};
use bevy_ecs::lifecycle::{ComponentHook, HookContext};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec2;
use core::time::Duration;

/// How many actions a state holds: as many as the action map.
const ACTIONS: usize = Actions::MAX_ACTIONS;
/// How far a value or a direction must be pushed to count as pressed, as in the
/// action map.
const PRESS_AT: f32 = 0.5;
/// "Seconds since the press" of an action that was never pressed. (A number and not
/// infinity: the console's arithmetic has none.)
const NEVER: f32 = 1.0e9;

/// The controller port that drives this entity: `PlayerInput(Port::ONE)`. Every frame
/// the entity's [`ActionState`] (which this component brings with it) is filled from
/// that port's part of the action map, with that player's own bindings.
///
/// Several entities may have the same port (a character and its cursor), and the
/// component can be added, changed and removed while the game runs: that is how a
/// character is handed from one player to another, or to the game. When it is removed
/// every action is let go, so the entity stops, until something else writes its
/// `ActionState`.
///
/// ```ignore
/// commands.spawn((Hero, PlayerInput(Port::ONE)));
///
/// // Cut scene: the game takes the hero over.
/// commands.entity(hero).remove::<PlayerInput>();
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerInput(pub Port);

// Written out, where `#[derive(Component)]` with `#[require(ActionState)]` would do
// the same: the derive's `register_required_components` is not `#[inline]`, and with
// it in the crate `quads` and `rally`, which use none of this, came out 13 KB and
// 18 KB larger on the web (measured on a Mac, 27 December 2026; the hooks alone cost
// nothing). The same for `MoveFromAction` below.
impl Component for PlayerInput {
    const STORAGE_TYPE: StorageType = StorageType::Table;
    type Mutability = Mutable;

    #[inline]
    fn on_remove() -> Option<ComponentHook> {
        Some(let_go)
    }

    #[inline]
    fn register_required_components(_: ComponentId, required: &mut RequiredComponentsRegistrator) {
        required.register_required(ActionState::default);
    }
}

/// What is asked of each action, by a controller or by the game, until the next frame
/// takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wanted {
    /// One bit an action.
    pressed: u16,
    value: [f32; ACTIONS],
    axis: [Vec2; ACTIONS],
}

impl Wanted {
    /// Nothing asked: everything up.
    const NOTHING: Wanted = Wanted {
        pressed: 0,
        value: [0.0; ACTIONS],
        axis: [Vec2::ZERO; ACTIONS],
    };

    /// Every action as a map has it.
    #[inline]
    fn of(map: &ActionMap) -> Wanted {
        let mut wanted = Wanted::NOTHING;
        for index in 0..ACTIONS {
            let action = Action(index as u8);
            if map.pressed(action) {
                wanted.pressed |= 1 << index;
            }
            wanted.value[index] = map.value(action);
            wanted.axis[index] = map.axis(action);
        }
        wanted
    }
}

/// An entity's actions this frame. The questions are those of the action map
/// ([`ActionMap`]): [`pressed`](Self::pressed), [`just_pressed`](Self::just_pressed),
/// [`just_released`](Self::just_released), [`value`](Self::value) and
/// [`axis`](Self::axis); and two that need a memory: [`held`](Self::held), for how
/// long, and [`pressed_within`](Self::pressed_within), a press of a moment ago.
///
/// With a [`PlayerInput`] beside it, it is that port's actions. Without one the game
/// writes it, with [`press`](Self::press), [`release`](Self::release),
/// [`tap`](Self::tap), [`set_value`](Self::set_value) and
/// [`set_axis`](Self::set_axis):
///
/// ```ignore
/// // A guard that walks at the player and jumps when it is near: the same component
/// // a player's controller fills, read by the same systems.
/// fn guard(player: Single<&Transform, With<Player>>,
///          mut guards: Query<(&Transform, &mut ActionState), With<Guard>>) {
///     for (at, mut actions) in &mut guards {
///         let way = player.translation - at.translation;
///         actions.set_axis(MOVE, Vec2::new(way.x, -way.z).normalize_or_zero());
///         if way.length() < 2.0 {
///             actions.tap(JUMP);
///         }
///     }
/// }
/// ```
///
/// What is written counts from the start of the next frame, and lasts until it is
/// written again: a press is `just_pressed` for exactly one frame, for every system,
/// whatever order they run in. That is also how a controller's press arrives.
///
/// The state is worked out again every frame, so `Changed<ActionState>` says nothing.
/// It holds [`Actions::MAX_ACTIONS`] actions in about half a kilobyte, and nothing is
/// allocated.
#[derive(Component, Clone, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct ActionState {
    wanted: Wanted,
    /// Actions to let go by themselves once they have been pressed for a frame.
    taps: u16,
    /// This frame, one bit an action, and the frame before.
    pressed: u16,
    was: u16,
    value: [f32; ACTIONS],
    axis: [Vec2; ACTIONS],
    /// Seconds each action has been down.
    held: [f32; ACTIONS],
    /// Seconds since each action last went down.
    since: [f32; ACTIONS],
}

impl Default for ActionState {
    #[inline]
    fn default() -> ActionState {
        ActionState {
            wanted: Wanted::NOTHING,
            taps: 0,
            pressed: 0,
            was: 0,
            value: [0.0; ACTIONS],
            axis: [Vec2::ZERO; ACTIONS],
            held: [0.0; ACTIONS],
            since: [NEVER; ACTIONS],
        }
    }
}

impl ActionState {
    /// The action's place in the tables; a number past the end counts as the last, as
    /// in the action map.
    #[inline]
    fn index(action: Action) -> usize {
        (action.0 as usize).min(ACTIONS - 1)
    }

    #[inline]
    fn bit(action: Action) -> u16 {
        1 << Self::index(action)
    }

    /// True while the action is held.
    #[inline]
    pub fn pressed(&self, action: Action) -> bool {
        self.pressed & Self::bit(action) != 0
    }

    /// True only in the frame the action goes down.
    #[inline]
    pub fn just_pressed(&self, action: Action) -> bool {
        self.pressed & !self.was & Self::bit(action) != 0
    }

    /// True only in the frame the action comes up.
    #[inline]
    pub fn just_released(&self, action: Action) -> bool {
        !self.pressed & self.was & Self::bit(action) != 0
    }

    /// The action as one number: see the table at [`Binding`](crate::Binding).
    #[inline]
    pub fn value(&self, action: Action) -> f32 {
        self.value[Self::index(action)]
    }

    /// The action as a direction, length up to 1, right and up positive.
    #[inline]
    pub fn axis(&self, action: Action) -> Vec2 {
        self.axis[Self::index(action)]
    }

    /// For how many seconds the action has been down: 0 in the frame it goes down,
    /// growing by the frame's time while it is held. In the frame it comes up
    /// ([`just_released`]) this is how long it was held in all (ten frames down are
    /// ten frames' time), for a shot that is charged and let go; after that it is 0.
    ///
    /// [`just_released`]: Self::just_released
    #[inline]
    pub fn held(&self, action: Action) -> f32 {
        self.held[Self::index(action)]
    }

    /// True if the action went down in this frame or within the `seconds` before it,
    /// held since or not, and the press has not been [used](Self::consume). This is a
    /// buffered press: a jump pressed a moment before the feet touch the ground still
    /// jumps, an attack pressed during the last frames of another still comes.
    ///
    /// ```ignore
    /// if actions.pressed_within(ATTACK, 0.2) && fighter.can_attack() {
    ///     actions.consume(ATTACK); // or the same press attacks again next frame
    ///     fighter.attack();
    /// }
    /// ```
    ///
    /// `pressed_within(action, 0.0)` is [`just_pressed`](Self::just_pressed) of a press
    /// not yet used.
    #[inline]
    pub fn pressed_within(&self, action: Action, seconds: f32) -> bool {
        self.since[Self::index(action)] <= seconds
    }

    /// Uses the action's last press up: [`pressed_within`](Self::pressed_within) is
    /// false from now until the action goes down again. Nothing else changes.
    #[inline]
    pub fn consume(&mut self, action: Action) {
        self.since[Self::index(action)] = NEVER;
    }

    /// Asks for the action as one number and whether it counts as pressed.
    #[inline]
    fn want(&mut self, action: Action, pressed: bool, value: f32, axis: Vec2) {
        let (index, bit) = (Self::index(action), Self::bit(action));
        self.taps &= !bit;
        if pressed {
            self.wanted.pressed |= bit;
        } else {
            self.wanted.pressed &= !bit;
        }
        self.wanted.value[index] = value;
        self.wanted.axis[index] = axis;
    }

    /// For an entity the game drives: the action is down from the next frame on, with
    /// the value 1, until [`release`](Self::release).
    #[inline]
    pub fn press(&mut self, action: Action) {
        self.want(action, true, 1.0, Vec2::X);
    }

    /// The action is up from the next frame on.
    #[inline]
    pub fn release(&mut self, action: Action) {
        self.want(action, false, 0.0, Vec2::ZERO);
    }

    /// [`press`](Self::press) or [`release`](Self::release), by `down`.
    #[inline]
    pub fn set_pressed(&mut self, action: Action, down: bool) {
        if down {
            self.press(action);
        } else {
            self.release(action);
        }
    }

    /// The action is down for the next frame alone and lets go by itself: one
    /// `just_pressed`, then one `just_released`.
    #[inline]
    pub fn tap(&mut self, action: Action) {
        self.press(action);
        self.taps |= Self::bit(action);
    }

    /// The action as one number from −1 to 1 (a wheel, a throttle), from the next
    /// frame on. It counts as pressed from half way, either way, as a stick's axis
    /// does in the action map.
    #[inline]
    pub fn set_value(&mut self, action: Action, value: f32) {
        let value = value.clamp(-1.0, 1.0);
        self.want(
            action,
            value.abs() >= PRESS_AT,
            value,
            Vec2::new(value, 0.0),
        );
    }

    /// The action as a direction (a stick), from the next frame on: right and up
    /// positive, a length of 1 is all the way and longer counts as 1. It counts as
    /// pressed from half way, as a stick does in the action map.
    #[inline]
    pub fn set_axis(&mut self, action: Action, axis: Vec2) {
        let axis = axis.clamp_length_max(1.0);
        let length = axis.length();
        self.want(action, length >= PRESS_AT, length, axis);
    }

    /// Every action is up from the next frame on.
    #[inline]
    pub fn release_all(&mut self) {
        self.taps = 0;
        self.wanted = Wanted::NOTHING;
    }

    /// Asks for every action as `map` has it: what the engine does each frame for an
    /// entity with a [`PlayerInput`], with that port's map. For an action map of your
    /// own (a replay kept by the game, say).
    #[inline]
    pub fn read(&mut self, map: &ActionMap) {
        (self.wanted, self.taps) = (Wanted::of(map), 0);
    }

    /// A frame begins: what was asked for becomes what is, and the times move on by
    /// `seconds`. The engine calls this once a frame for every `ActionState`; call it
    /// yourself only for a state that is not a component (in a test, or a simulation
    /// that runs ahead).
    #[inline]
    pub fn step(&mut self, seconds: f32) {
        self.was = self.pressed;
        self.pressed = self.wanted.pressed;
        self.value = self.wanted.value;
        self.axis = self.wanted.axis;
        for index in 0..ACTIONS {
            let bit = 1 << index;
            let (down, before) = (self.pressed & bit != 0, self.was & bit != 0);
            if down && !before {
                (self.held[index], self.since[index]) = (0.0, 0.0);
                continue;
            }
            if down || before {
                // (In the frame it comes up too: it was down until now.)
                self.held[index] += seconds;
            } else {
                self.held[index] = 0.0;
            }
            self.since[index] = (self.since[index] + seconds).min(NEVER);
        }
        // A tap has had its frame.
        while self.taps != 0 {
            let index = self.taps.trailing_zeros() as usize;
            self.taps &= self.taps - 1;
            self.wanted.pressed &= !(1 << index);
            (self.wanted.value[index], self.wanted.axis[index]) = (0.0, Vec2::ZERO);
        }
    }
}

/// Writes the entity's [`MoveIntent`] from its [`ActionState`], after the game's
/// `Update` systems and before the engine walks the characters: with this a character
/// walks, runs, jumps and crouches by its actions and the game writes no system for it.
/// It brings the `ActionState` and the `MoveIntent` with it (and that one a
/// `Character`).
///
/// ```ignore
/// // The whole of a player on foot. Speeds are the intent's, the camera's side is
/// // `MoveRelativeTo`'s, the turning `FaceMovement`'s: as without this component.
/// let player = commands
///     .spawn((
///         PlayerInput(Port::ONE),
///         MoveFromAction::new(MOVE).run(RUN).jump(JUMP).crouch(CROUCH).buffer(0.15),
///         MoveIntent::default().speeds(3.5, 6.0, 2.0),
///         FaceMovement::default(),
///     ))
///     .id();
/// ```
///
/// Without a `PlayerInput` it moves whatever writes the `ActionState`: a guard's
/// system, a replay. Each frame it sets `wish`, `run` and `crouch`, and sets `jump`
/// when one is due; the speeds are left alone. A system of the game's that also writes
/// those four fields is overruled: remove this component while the game drives the
/// intent itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveFromAction {
    /// The action whose direction ([`ActionState::axis`]) is the intent's `wish`: one
    /// bound to a stick, the d-pad or both.
    pub stick: Action,
    /// Held: run. `None`: never.
    pub run: Option<Action>,
    /// Pressed: jump, if the feet are on the ground. `None`: never.
    pub jump: Option<Action>,
    /// Held: crouch. `None`: never.
    pub crouch: Option<Action>,
    /// A jump pressed in the air up to this many seconds before landing is made on
    /// landing. 0.0 unless set: only a press with the feet on the ground jumps.
    /// 0.1 to 0.2 is what most games on foot use.
    pub jump_buffer: f32,
}

impl Component for MoveFromAction {
    const STORAGE_TYPE: StorageType = StorageType::Table;
    type Mutability = Mutable;

    #[inline]
    fn on_add() -> Option<ComponentHook> {
        Some(enlist_glue)
    }

    #[inline]
    fn register_required_components(_: ComponentId, required: &mut RequiredComponentsRegistrator) {
        required.register_required(ActionState::default);
        required.register_required(MoveIntent::default);
    }
}

impl MoveFromAction {
    /// Walks by this action's direction; no running, jumping or crouching until the
    /// actions for them are named.
    #[inline]
    pub fn new(stick: Action) -> MoveFromAction {
        MoveFromAction {
            stick,
            run: None,
            jump: None,
            crouch: None,
            jump_buffer: 0.0,
        }
    }

    /// Runs while this action is held.
    #[inline]
    pub fn run(mut self, action: Action) -> Self {
        self.run = Some(action);
        self
    }

    /// Jumps when this action is pressed.
    #[inline]
    pub fn jump(mut self, action: Action) -> Self {
        self.jump = Some(action);
        self
    }

    /// Crouches while this action is held.
    #[inline]
    pub fn crouch(mut self, action: Action) -> Self {
        self.crouch = Some(action);
        self
    }

    /// A jump pressed up to `seconds` before landing is made on landing.
    #[inline]
    pub fn buffer(mut self, seconds: f32) -> Self {
        self.jump_buffer = seconds;
        self
    }
}

#[inline]
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_early_last::<ActionState>(&mut world, fill);
}

#[inline]
fn enlist_glue(mut world: DeferredWorld, _: HookContext) {
    // With `Rotate`'s rank: before `MOVE`, whichever component came first.
    jobs::enlist_first::<MoveFromAction>(&mut world, jobs::ROTATE, drive);
}

/// A [`PlayerInput`] is taken away (or its entity is going): nobody holds anything.
#[inline]
fn let_go(mut world: DeferredWorld, context: HookContext) {
    if let Some(mut state) = world.get_mut::<ActionState>(context.entity) {
        state.release_all();
    }
}

/// The early job: every state with a [`PlayerInput`] reads its port's actions, and
/// every state begins its frame.
///
/// (The two players' actions are copied out first and the states are then walked with
/// a plain query, as in `motor.rs`: written as a system with a resource and a query
/// for parameters, this job made games that have no `ActionState` larger.)
#[inline]
fn fill(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    let ports = world
        .get_resource::<Actions>()
        .map(|actions| [Port::ONE, Port::TWO].map(|port| Wanted::of(actions.player(port))));
    jobs::each::<(&mut ActionState, Option<&PlayerInput>)>(world, state, |(mut state, player)| {
        if let Some(&PlayerInput(port)) = player {
            match &ports {
                Some(ports) => (state.wanted, state.taps) = (ports[port.index()], 0),
                None => state.release_all(),
            }
        }
        state.step(seconds);
    });
}

/// The job before [`jobs::MOVE`]: every [`MoveFromAction`] writes its entity's intent,
/// and only when it is different, so `Changed<MoveIntent>` still means something.
#[inline]
fn drive(world: &mut World, state: &mut State, _: Duration) {
    type Movers = (
        &'static MoveFromAction,
        &'static mut ActionState,
        &'static mut MoveIntent,
        &'static Character,
    );
    jobs::each::<Movers>(
        world,
        state,
        |(from, mut actions, mut intent, character)| {
            let mut next = *intent;
            next.wish = actions.axis(from.stick);
            next.run = from.run.is_some_and(|run| actions.pressed(run));
            next.crouch = from.crouch.is_some_and(|crouch| actions.pressed(crouch));
            if let Some(jump) = from.jump
                && character.grounded
                && actions.pressed_within(jump, from.jump_buffer)
            {
                next.jump = true;
                // One press, one jump.
                actions.consume(jump);
            }
            if *intent != next {
                *intent = next;
            }
        },
    );
}

/// `app.property::<PlayerInput>("Player")`: the property's number is the player, 1 for
/// the controller in port 1 and 2 for the one in port 2. Any other value gives none.
impl crate::FromProperty for PlayerInput {
    #[inline]
    fn from_property(value: &crate::Value, _: &crate::Properties) -> Option<Self> {
        match value.number()? {
            1.0 => Some(PlayerInput(Port::ONE)),
            2.0 => Some(PlayerInput(Port::TWO)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::Binding;
    use crate::levels::Levels;
    use crate::motor::{CharacterState, Jumped};
    use crate::scene::{Collision, Scenes};
    use alloc::vec;
    use bevy_app::{App, PostUpdate, PreUpdate};
    use bevy_ecs::message::Messages;
    use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
    use bevy_math::Vec3;
    use bevy_transform::components::Transform;

    const MOVE: Action = Action(0);
    const JUMP: Action = Action(1);
    const RUN: Action = Action(2);
    const CROUCH: Action = Action(3);
    const WHEEL: Action = Action(4);

    /// The seconds of a test frame.
    const FRAME: f32 = 0.02;

    #[test]
    fn what_is_written_counts_from_the_next_frame_and_has_edges() {
        let mut state = ActionState::default();
        assert!(!state.pressed(JUMP) && !state.pressed_within(JUMP, 100.0));
        state.press(JUMP);
        // Not yet: the frame that is running saw nothing.
        assert!(!state.pressed(JUMP));
        state.step(FRAME);
        assert!(state.pressed(JUMP) && state.just_pressed(JUMP));
        assert_eq!((state.value(JUMP), state.held(JUMP)), (1.0, 0.0));
        state.step(FRAME);
        assert!(state.pressed(JUMP) && !state.just_pressed(JUMP));
        state.release(JUMP);
        state.step(FRAME);
        assert!(!state.pressed(JUMP) && state.just_released(JUMP));
        state.step(FRAME);
        assert!(!state.just_released(JUMP));
        assert_eq!(state.value(JUMP), 0.0);
        // The other actions never moved.
        assert!(!state.pressed(RUN) && !state.just_released(RUN));
    }

    #[test]
    fn held_counts_the_seconds_and_is_still_there_on_release() {
        let mut state = ActionState::default();
        state.press(RUN);
        state.step(FRAME);
        for _ in 0..10 {
            state.step(FRAME);
        }
        assert!((state.held(RUN) - 0.2).abs() < 1e-5);
        state.release(RUN);
        state.step(FRAME);
        // Eleven frames down, the first to the last: eleven frames' time.
        assert!(state.just_released(RUN));
        assert!((state.held(RUN) - 0.22).abs() < 1e-5);
        state.step(FRAME);
        assert_eq!(state.held(RUN), 0.0);
    }

    #[test]
    fn a_tap_is_one_frame_down() {
        let mut state = ActionState::default();
        state.tap(JUMP);
        state.step(FRAME);
        assert!(state.just_pressed(JUMP));
        state.step(FRAME);
        assert!(state.just_released(JUMP));
        state.step(FRAME);
        assert!(!state.pressed(JUMP) && !state.just_released(JUMP));
        // A press after a tap holds.
        state.tap(JUMP);
        state.press(JUMP);
        state.step(FRAME);
        state.step(FRAME);
        assert!(state.pressed(JUMP));
    }

    #[test]
    fn a_press_is_remembered_for_a_while_and_used_once() {
        let mut state = ActionState::default();
        state.tap(JUMP);
        state.step(FRAME);
        assert!(state.pressed_within(JUMP, 0.0));
        for _ in 0..5 {
            state.step(FRAME);
        }
        // A tenth of a second later, long let go.
        assert!(!state.pressed(JUMP));
        assert!(!state.pressed_within(JUMP, 0.0) && !state.pressed_within(JUMP, 0.09));
        assert!(state.pressed_within(JUMP, 0.11));
        state.consume(JUMP);
        assert!(!state.pressed_within(JUMP, 0.11) && !state.pressed_within(JUMP, 1.0e6));
        // The next press counts again.
        state.tap(JUMP);
        state.step(FRAME);
        assert!(state.pressed_within(JUMP, 0.11));
        // Never pressed, and a long time ago, stay "never" however long the game runs.
        for _ in 0..1000 {
            state.step(1.0e7);
        }
        assert!(!state.pressed_within(JUMP, 1.0e8) && !state.pressed_within(RUN, 1.0e8));
    }

    #[test]
    fn values_and_directions_press_from_half_way() {
        let mut state = ActionState::default();
        state.set_axis(MOVE, Vec2::new(0.3, 0.0));
        state.set_value(WHEEL, -0.75);
        state.step(FRAME);
        assert_eq!(state.axis(MOVE), Vec2::new(0.3, 0.0));
        assert!(!state.pressed(MOVE));
        assert_eq!(state.value(WHEEL), -0.75);
        assert_eq!(state.axis(WHEEL), Vec2::new(-0.75, 0.0));
        assert!(state.just_pressed(WHEEL));
        // Too long a direction counts as all the way.
        state.set_axis(MOVE, Vec2::new(0.0, 3.0));
        state.set_value(WHEEL, 5.0);
        state.step(FRAME);
        assert_eq!(state.axis(MOVE), Vec2::Y);
        assert_eq!(state.value(MOVE), 1.0);
        assert!(state.just_pressed(MOVE));
        assert_eq!(state.value(WHEEL), 1.0);
        state.release_all();
        state.step(FRAME);
        assert!(state.just_released(MOVE) && state.just_released(WHEEL));
        assert_eq!(state.axis(MOVE), Vec2::ZERO);
        // A number past the last action is the last action, as in the map.
        state.press(Action(200));
        state.step(FRAME);
        assert!(state.pressed(Action(15)));
    }

    /// A controller with these buttons down and the left stick here.
    fn pad(buttons: &[GamepadButton], stick: Vec2) -> Gamepad {
        let mut gamepad = Gamepad::default();
        for &button in buttons {
            gamepad.digital_mut().press(button);
            gamepad.analog_mut().set(button, 1.0);
        }
        gamepad.analog_mut().set(GamepadAxis::LeftStickX, stick.x);
        gamepad.analog_mut().set(GamepadAxis::LeftStickY, stick.y);
        gamepad
    }

    #[test]
    fn a_map_is_read_as_it_is() {
        let mut map = ActionMap::default();
        map.bind(MOVE, Binding::LeftStick);
        map.bind(JUMP, Binding::Button(GamepadButton::South));
        map.update(Some(&pad(&[GamepadButton::South], Vec2::new(0.0, -1.0))));
        let mut state = ActionState::default();
        state.press(RUN);
        state.read(&map);
        state.step(FRAME);
        assert!(state.just_pressed(JUMP) && state.just_pressed(MOVE));
        assert_eq!(state.axis(MOVE), Vec2::NEG_Y);
        // The map has no word of it: let go.
        assert!(!state.pressed(RUN));
    }

    /// The plugin's part: both job lists, a clock that moves 20 ms a frame, a floor,
    /// the actions bound and a controller in each port.
    fn app() -> (App, [Entity; 2]) {
        crate::time::install();
        let mut app = App::new();
        app.add_plugins(bevy_time::TimePlugin)
            .insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(20),
            ))
            .init_resource::<jobs::Jobs>()
            .insert_resource(Scenes::default())
            .insert_resource(Levels::default())
            .insert_resource(Actions::default())
            .add_systems(PreUpdate, jobs::run_early)
            .add_systems(PostUpdate, jobs::run);
        let (a, b, c, d) = (
            Vec3::new(-20.0, 0.0, -20.0),
            Vec3::new(-20.0, 0.0, 20.0),
            Vec3::new(20.0, 0.0, 20.0),
            Vec3::new(20.0, 0.0, -20.0),
        );
        let world = app.world_mut();
        world
            .resource_mut::<Scenes>()
            .add_collision(Collision::from_triangles(vec![[a, b, c], [a, c, d]]));
        let mut actions = world.resource_mut::<Actions>();
        actions.bind(MOVE, Binding::LeftStick);
        actions.bind(JUMP, Binding::Button(GamepadButton::South));
        actions.bind(RUN, Binding::Button(GamepadButton::RightTrigger));
        actions.bind(CROUCH, Binding::Button(GamepadButton::East));
        let pads = [Port::ONE, Port::TWO].map(|port| world.spawn((Gamepad::default(), port)).id());
        // The first update has no time in it: the clock starts here.
        app.update();
        (app, pads)
    }

    /// Sets what a controller holds from now on.
    fn hold(app: &mut App, gamepad: Entity, buttons: &[GamepadButton], stick: Vec2) {
        *app.world_mut().get_mut::<Gamepad>(gamepad).unwrap() = pad(buttons, stick);
    }

    fn frames(app: &mut App, count: u32) {
        for _ in 0..count {
            app.update();
        }
    }

    fn state(app: &App, entity: Entity) -> &ActionState {
        app.world().get::<ActionState>(entity).unwrap()
    }

    fn feet(app: &App, entity: Entity) -> Vec3 {
        app.world().get::<Transform>(entity).unwrap().translation
    }

    #[test]
    fn each_port_fills_its_own_entity_in_the_frame_of_the_press() {
        let (mut app, [one, two]) = app();
        let world = app.world_mut();
        // Spawned after the bindings and after a frame: the order the jobs were listed
        // in must not matter.
        let first = world.spawn(PlayerInput(Port::ONE)).id();
        let second = world.spawn(PlayerInput(Port::TWO)).id();
        let nobody = world.spawn(ActionState::default()).id();
        hold(&mut app, one, &[GamepadButton::South], Vec2::X);
        frames(&mut app, 1);
        // No frame late: the map was worked out first.
        assert!(state(&app, first).just_pressed(JUMP));
        assert_eq!(state(&app, first).axis(MOVE), Vec2::X);
        assert!(!state(&app, second).pressed(JUMP) && !state(&app, nobody).pressed(JUMP));
        assert_eq!(state(&app, second).axis(MOVE), Vec2::ZERO);
        frames(&mut app, 1);
        assert!(state(&app, first).pressed(JUMP) && !state(&app, first).just_pressed(JUMP));
        hold(&mut app, one, &[], Vec2::ZERO);
        hold(&mut app, two, &[GamepadButton::South], Vec2::ZERO);
        frames(&mut app, 1);
        assert!(state(&app, first).just_released(JUMP));
        assert!(state(&app, second).just_pressed(JUMP));
        // Its own bindings too: player two jumps with △.
        app.world_mut()
            .resource_mut::<Actions>()
            .player_mut(Port::TWO)
            .rebind(JUMP, Binding::Button(GamepadButton::North));
        frames(&mut app, 1);
        assert!(state(&app, second).just_released(JUMP));
    }

    #[test]
    fn the_state_listed_before_the_map_is_no_frame_late() {
        crate::time::install();
        let mut app = App::new();
        app.add_plugins(bevy_time::TimePlugin)
            .init_resource::<jobs::Jobs>()
            .insert_resource(Levels::default())
            .insert_resource(Actions::default())
            .add_systems(PreUpdate, jobs::run_early);
        let world = app.world_mut();
        // The entity first: its job is on the list before the map's has been asked for.
        let player = world.spawn(PlayerInput(Port::ONE)).id();
        world.flush();
        world
            .resource_mut::<Actions>()
            .bind(JUMP, Binding::Button(GamepadButton::South));
        world.spawn((pad(&[GamepadButton::South], Vec2::ZERO), Port::ONE));
        app.update();
        assert!(state(&app, player).just_pressed(JUMP));
    }

    #[test]
    fn a_character_walks_by_its_actions_alone() {
        let (mut app, [one, two]) = app();
        let world = app.world_mut();
        let glue = MoveFromAction::new(MOVE).run(RUN).jump(JUMP).crouch(CROUCH);
        let first = world.spawn((PlayerInput(Port::ONE), glue)).id();
        let second = world
            .spawn((
                PlayerInput(Port::TWO),
                glue,
                Transform::from_xyz(5.0, 0.0, 0.0),
            ))
            .id();
        frames(&mut app, 2);
        hold(&mut app, one, &[], Vec2::Y);
        frames(&mut app, 50);
        // Fifty frames at 4 m/s along −z, and the other has not moved.
        assert!((feet(&app, first).z + 4.0).abs() < 0.01);
        assert_eq!(feet(&app, second), Vec3::new(5.0, 0.0, 0.0));
        let character = |app: &App, who| *app.world().get::<CharacterState>(who).unwrap();
        assert_eq!(character(&app, first), CharacterState::Walking);
        hold(&mut app, one, &[GamepadButton::RightTrigger], Vec2::Y);
        frames(&mut app, 1);
        assert_eq!(character(&app, first), CharacterState::Running);
        hold(&mut app, one, &[GamepadButton::East], Vec2::ZERO);
        hold(&mut app, two, &[GamepadButton::South], Vec2::ZERO);
        frames(&mut app, 1);
        assert_eq!(character(&app, first), CharacterState::Crouching);
        assert_eq!(character(&app, second), CharacterState::Rising);
        // Held on: one press is one jump.
        assert_eq!(jumps(&mut app, 100), 1);
        assert_eq!(character(&app, second), CharacterState::Idle);
    }

    /// Runs `count` frames and returns how many jumps were told of in them.
    fn jumps(app: &mut App, count: u32) -> usize {
        let mut told = 0;
        for _ in 0..count {
            app.update();
            let mut jumped = app.world_mut().resource_mut::<Messages<Jumped>>();
            told += jumped.drain().count();
        }
        told
    }

    /// Jumps, then presses again `early` frames before it lands; returns how many
    /// jumps were made, with this buffer.
    fn jumps_with(buffer: f32, early: u32) -> usize {
        let (mut app, _) = app();
        let walker = app
            .world_mut()
            .spawn(MoveFromAction::new(MOVE).jump(JUMP).buffer(buffer))
            .id();
        frames(&mut app, 2);
        let mut actions = app.world_mut().get_mut::<ActionState>(walker).unwrap();
        actions.tap(JUMP);
        // When it comes down, counted in frames from the tap.
        let mut landing = 0;
        for frame in 1..200 {
            app.update();
            let state = *app.world().get::<CharacterState>(walker).unwrap();
            if frame > 3 && state.grounded() {
                landing = frame;
                break;
            }
        }
        assert!(landing > 20, "{landing}");
        jumps(&mut app, 20);
        // The same again, and this time a second press in the air.
        let mut actions = app.world_mut().get_mut::<ActionState>(walker).unwrap();
        actions.tap(JUMP);
        let first = jumps(&mut app, landing - early - 1);
        let mut actions = app.world_mut().get_mut::<ActionState>(walker).unwrap();
        actions.tap(JUMP);
        first + jumps(&mut app, early + 20)
    }

    #[test]
    fn a_jump_pressed_just_before_landing_is_made_with_a_buffer() {
        // Four frames early is 0.08 s.
        assert_eq!(jumps_with(0.15, 4), 2);
        assert_eq!(jumps_with(0.0, 4), 1);
        assert_eq!(jumps_with(0.05, 4), 1);
        // And too early for the buffer.
        assert_eq!(jumps_with(0.15, 12), 1);
    }

    #[test]
    fn taking_the_player_away_lets_go() {
        let (mut app, [one, _]) = app();
        let player = app
            .world_mut()
            .spawn((PlayerInput(Port::ONE), MoveFromAction::new(MOVE)))
            .id();
        hold(&mut app, one, &[GamepadButton::South], Vec2::X);
        frames(&mut app, 10);
        assert!(feet(&app, player).x > 0.5);
        app.world_mut().entity_mut(player).remove::<PlayerInput>();
        frames(&mut app, 1);
        assert!(state(&app, player).just_released(JUMP));
        assert_eq!(state(&app, player).axis(MOVE), Vec2::ZERO);
        let at = feet(&app, player);
        frames(&mut app, 10);
        assert_eq!(feet(&app, player), at);
        // The game writes it now, and the same glue moves it.
        app.world_mut()
            .get_mut::<ActionState>(player)
            .unwrap()
            .set_axis(MOVE, Vec2::NEG_X);
        frames(&mut app, 10);
        assert!(feet(&app, player).x < at.x - 0.5);
        // Handed to the other port, which holds nothing.
        app.world_mut()
            .entity_mut(player)
            .insert(PlayerInput(Port::TWO));
        let at = feet(&app, player);
        frames(&mut app, 10);
        assert!((feet(&app, player).x - at.x).abs() < 0.1);
    }

    #[test]
    fn a_blender_property_makes_a_player() {
        use crate::{FromProperty, Properties, Value};
        let none = Properties::default();
        let player = |number| PlayerInput::from_property(&Value::Number(number), &none);
        assert_eq!(player(1.0), Some(PlayerInput(Port::ONE)));
        assert_eq!(player(2.0), Some(PlayerInput(Port::TWO)));
        assert_eq!(player(3.0), None);
        let text = Value::Text(alloc::string::String::from("one"));
        assert_eq!(PlayerInput::from_property(&text, &none), None);
    }
}
