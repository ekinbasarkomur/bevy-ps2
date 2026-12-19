//! An action map: the game asks "is *jump* pressed?", not "is ✕ pressed?".
//!
//! A game names what a player can do ([`Action`]) and binds each to buttons, sticks or
//! d-pad directions ([`Binding`]). From then on it reads actions, per player, and never
//! a button: which button it is can change at run time (an options screen), and the
//! keyboard of the PC and web builds comes along for free, because it arrives as the
//! same controller.
//!
//! ```ignore
//! const JUMP: Action = Action(0);
//! const MOVE: Action = Action(1);
//!
//! fn setup(mut actions: ResMut<Actions>) {
//!     actions.bind(JUMP, Binding::Button(GamepadButton::South));
//!     actions.bind(MOVE, Binding::LeftStick);
//!     actions.bind(MOVE, Binding::Dpad);
//! }
//!
//! fn play(actions: Res<Actions>) {
//!     let player = actions.player(Port::ONE);
//!     if player.just_pressed(JUMP) { /* … */ }
//!     let walk = player.axis(MOVE);
//! }
//! ```
//!
//! Everything has a fixed size ([`Actions::MAX_ACTIONS`] actions with
//! [`Actions::MAX_BINDINGS`] bindings each, for two players), so nothing is allocated,
//! and a game that binds nothing pays nothing.
use crate::input::Port;
use crate::jobs;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy_math::Vec2;
use core::time::Duration;

/// One thing a player can do, by number: `const JUMP: Action = Action(0);`. Numbers run
/// from 0 to [`Actions::MAX_ACTIONS`] − 1; give each of the game's actions its own.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Action(pub u8);

/// What on a controller an action is bound to.
///
/// Every binding answers all of an action's questions; the table says how.
///
/// | Binding | `pressed` | `value` | `axis` |
/// |---|---|---|---|
/// | `Button` | the button is down | 1, or how hard it is pressed where the controller measures that | (value, 0) |
/// | `Pair(negative, positive)` | one of the two is down | −1, 0 or 1 | (value, 0) |
/// | `Axis` | pushed at least half way, either way | −1 to 1 | (value, 0) |
/// | `Positive`, `Negative` | pushed at least half way in that direction | 0 to 1 | (value, 0) |
/// | `LeftStick`, `RightStick`, `Dpad` | pushed at least half way, any direction | how far, 0 to 1 | the direction, length up to 1 |
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Binding {
    /// One button (the d-pad's four directions are buttons too: `DPadUp`…).
    Button(GamepadButton),
    /// Two buttons as one axis: the first is −1, the second +1 (`Pair(DPadLeft,
    /// DPadRight)`, or L1 and R1 to lean).
    Pair(GamepadButton, GamepadButton),
    /// One axis of a stick, both ways (`GamepadAxis::LeftStickX` to steer).
    Axis(GamepadAxis),
    /// One axis of a stick, counted only towards right or up.
    Positive(GamepadAxis),
    /// One axis of a stick, counted only towards left or down ("menu down" on
    /// `Negative(LeftStickY)`).
    Negative(GamepadAxis),
    /// The left stick as a direction.
    LeftStick,
    /// The right stick as a direction.
    RightStick,
    /// The d-pad as a direction.
    Dpad,
}

/// How far a stick must be pushed to count as "pressed".
const PRESS_AT: f32 = 0.5;

/// What one binding says right now: pressed, its value, its direction.
type Reading = (bool, f32, Vec2);

impl Binding {
    fn read(self, gamepad: &Gamepad) -> Reading {
        // A button's value: 0 when up, otherwise 1 or the pressure on it.
        let button = |which| {
            if gamepad.pressed(which) {
                gamepad.get(which).unwrap_or(1.0)
            } else {
                0.0
            }
        };
        let axis = |which: GamepadAxis| gamepad.get(which).unwrap_or(0.0);
        let one = |value: f32| (value.abs() >= PRESS_AT, value, Vec2::new(value, 0.0));
        let two = |stick: Vec2| {
            let stick = stick.clamp_length_max(1.0);
            let length = stick.length();
            (length >= PRESS_AT, length, stick)
        };
        match self {
            Binding::Button(which) => {
                let value = button(which);
                (gamepad.pressed(which), value, Vec2::new(value, 0.0))
            }
            Binding::Pair(negative, positive) => {
                let value = button(positive) - button(negative);
                let pressed = gamepad.pressed(negative) != gamepad.pressed(positive);
                (pressed, value, Vec2::new(value, 0.0))
            }
            Binding::Axis(which) => one(axis(which)),
            Binding::Positive(which) => one(axis(which).max(0.0)),
            Binding::Negative(which) => one((-axis(which)).max(0.0)),
            Binding::LeftStick => two(gamepad.left_stick()),
            Binding::RightStick => two(gamepad.right_stick()),
            Binding::Dpad => two(gamepad.dpad()),
        }
    }
}

/// An action this frame, and whether it was pressed the frame before.
#[derive(Clone, Copy, Default)]
struct State {
    pressed: bool,
    was: bool,
    value: f32,
    axis: Vec2,
}

const ACTIONS: usize = 16;
const BINDINGS: usize = 4;

/// One player's bindings and what they say this frame. Get it from
/// [`Actions::player`].
pub struct ActionMap {
    bindings: [[Option<Binding>; BINDINGS]; ACTIONS],
    state: [State; ACTIONS],
    /// Bindings in all: with none there is nothing to work out.
    bound: u16,
}

impl Default for ActionMap {
    fn default() -> Self {
        ActionMap {
            bindings: [[None; BINDINGS]; ACTIONS],
            state: [State::default(); ACTIONS],
            bound: 0,
        }
    }
}

impl ActionMap {
    /// The action's place in the tables; a number past the end counts as the last.
    fn index(action: Action) -> usize {
        (action.0 as usize).min(ACTIONS - 1)
    }

    /// Adds a binding to an action, beside the ones it has. False if the action already
    /// has [`Actions::MAX_BINDINGS`]; true if it was added or was there already.
    pub fn bind(&mut self, action: Action, binding: Binding) -> bool {
        let slots = &mut self.bindings[Self::index(action)];
        if slots.contains(&Some(binding)) {
            return true;
        }
        let Some(free) = slots.iter_mut().find(|slot| slot.is_none()) else {
            return false;
        };
        *free = Some(binding);
        self.bound += 1;
        true
    }

    /// Takes one binding away from an action.
    pub fn unbind(&mut self, action: Action, binding: Binding) {
        for slot in &mut self.bindings[Self::index(action)] {
            if *slot == Some(binding) {
                *slot = None;
                self.bound -= 1;
            }
        }
    }

    /// Takes all bindings away from an action.
    pub fn clear(&mut self, action: Action) {
        for slot in &mut self.bindings[Self::index(action)] {
            if slot.take().is_some() {
                self.bound -= 1;
            }
        }
    }

    /// Makes `binding` the action's only binding: what an options screen does when the
    /// player picks a new button.
    pub fn rebind(&mut self, action: Action, binding: Binding) {
        self.clear(action);
        self.bind(action, binding);
    }

    /// The action's bindings, for showing them.
    pub fn bindings(&self, action: Action) -> impl Iterator<Item = Binding> + '_ {
        self.bindings[Self::index(action)].iter().flatten().copied()
    }

    /// True while the action is held.
    pub fn pressed(&self, action: Action) -> bool {
        self.state[Self::index(action)].pressed
    }

    /// True only in the frame the action goes down.
    pub fn just_pressed(&self, action: Action) -> bool {
        let state = self.state[Self::index(action)];
        state.pressed && !state.was
    }

    /// True only in the frame the action comes up.
    pub fn just_released(&self, action: Action) -> bool {
        let state = self.state[Self::index(action)];
        !state.pressed && state.was
    }

    /// The action as one number: see the table at [`Binding`]. Of several bindings the
    /// one furthest from 0 counts.
    pub fn value(&self, action: Action) -> f32 {
        self.state[Self::index(action)].value
    }

    /// The action as a direction, length up to 1, right and up positive. Of several
    /// bindings (a stick and the d-pad, say) the one pushed furthest counts.
    pub fn axis(&self, action: Action) -> Vec2 {
        self.state[Self::index(action)].axis
    }

    /// Works out every action from the player's controller; `None` = none plugged in,
    /// which reads as everything let go. The plugin calls this once a frame.
    pub fn update(&mut self, gamepad: Option<&Gamepad>) {
        for (slots, state) in self.bindings.iter().zip(&mut self.state) {
            let mut next = State {
                was: state.pressed,
                ..State::default()
            };
            if let Some(gamepad) = gamepad {
                for binding in slots.iter().flatten() {
                    let (pressed, value, axis) = binding.read(gamepad);
                    next.pressed |= pressed;
                    if value.abs() > next.value.abs() {
                        next.value = value;
                    }
                    if axis.length_squared() > next.axis.length_squared() {
                        next.axis = axis;
                    }
                }
            }
            *state = next;
        }
    }
}

/// The action map of both players. A resource `Ps2Plugin` adds; see the
/// [module](self) text for how to use it.
#[derive(Resource, Default)]
pub struct Actions {
    players: [ActionMap; 2],
    /// What works the actions out every frame, from the first binding until the plugin
    /// has taken it (see [`crate::jobs`]): a game without bindings has none of that code.
    job: jobs::Request,
}

impl Actions {
    /// How many actions a game can have: `Action(0)` to `Action(15)`.
    pub const MAX_ACTIONS: usize = ACTIONS;
    /// How many bindings one action can have per player.
    pub const MAX_BINDINGS: usize = BINDINGS;

    /// Adds a binding to an action for both players. False if it did not fit for one
    /// of them (see [`ActionMap::bind`]).
    pub fn bind(&mut self, action: Action, binding: Binding) -> bool {
        self.job = Some(job);
        let [one, two] = &mut self.players;
        one.bind(action, binding) & two.bind(action, binding)
    }

    /// The bindings and actions of the player whose controller is in `port`.
    pub fn player(&self, port: Port) -> &ActionMap {
        &self.players[port.index()]
    }

    /// The same, for changing that player's bindings.
    pub fn player_mut(&mut self, port: Port) -> &mut ActionMap {
        self.job = Some(job);
        &mut self.players[port.index()]
    }
}

/// The job a binding has asked for, if the plugin has not taken it yet.
pub(crate) fn requested(world: &mut World) -> jobs::Request {
    let mut actions = world.get_resource_mut::<Actions>()?;
    actions.bypass_change_detection().job.take()
}

/// [`update`] as an early job.
fn job(world: &mut World, state: &mut jobs::State, _: Duration) {
    jobs::with::<(ResMut<Actions>, Query<(&Gamepad, &Port)>)>(
        world,
        state,
        |(actions, gamepads)| update(actions, gamepads),
    );
}

/// Works out the actions from this frame's controllers. Runs in `PreUpdate`, after
/// Bevy has taken in the frame's input.
pub fn update(mut actions: ResMut<Actions>, gamepads: Query<(&Gamepad, &Port)>) {
    if actions.players.iter().all(|player| player.bound == 0) {
        return;
    }
    let actions = actions.bypass_change_detection();
    for (index, player) in actions.players.iter_mut().enumerate() {
        let gamepad = gamepads.iter().find(|(_, port)| port.index() == index);
        player.update(gamepad.map(|(gamepad, _)| gamepad));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JUMP: Action = Action(0);
    const MOVE: Action = Action(1);
    const STEER: Action = Action(2);
    const DOWN: Action = Action(3);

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
    fn a_button_has_edges() {
        let mut map = ActionMap::default();
        map.bind(JUMP, Binding::Button(GamepadButton::South));
        let (up, down) = (
            pad(&[], Vec2::ZERO),
            pad(&[GamepadButton::South], Vec2::ZERO),
        );

        map.update(Some(&up));
        assert!(!map.pressed(JUMP) && !map.just_pressed(JUMP));
        map.update(Some(&down));
        assert!(map.pressed(JUMP) && map.just_pressed(JUMP));
        assert_eq!(map.value(JUMP), 1.0);
        map.update(Some(&down));
        assert!(map.pressed(JUMP) && !map.just_pressed(JUMP));
        map.update(Some(&up));
        assert!(!map.pressed(JUMP) && map.just_released(JUMP));
        map.update(Some(&up));
        assert!(!map.just_released(JUMP));
    }

    #[test]
    fn pressure_is_the_value_of_a_button() {
        let mut map = ActionMap::default();
        map.bind(JUMP, Binding::Button(GamepadButton::South));
        let mut gamepad = pad(&[GamepadButton::South], Vec2::ZERO);
        gamepad.analog_mut().set(GamepadButton::South, 0.25);
        map.update(Some(&gamepad));
        assert!(map.pressed(JUMP));
        assert_eq!(map.value(JUMP), 0.25);
    }

    #[test]
    fn the_binding_pushed_furthest_counts() {
        let mut map = ActionMap::default();
        map.bind(MOVE, Binding::LeftStick);
        map.bind(MOVE, Binding::Dpad);

        map.update(Some(&pad(&[], Vec2::new(0.3, 0.0))));
        assert_eq!(map.axis(MOVE), Vec2::new(0.3, 0.0));
        assert!(!map.pressed(MOVE));

        // The d-pad wins over a stick that is barely off centre.
        map.update(Some(&pad(&[GamepadButton::DPadUp], Vec2::new(0.3, 0.0))));
        assert_eq!(map.axis(MOVE), Vec2::Y);
        assert!(map.pressed(MOVE) && map.just_pressed(MOVE));
        assert_eq!(map.value(MOVE), 1.0);

        // A diagonal on the d-pad is no faster than straight.
        let both = pad(
            &[GamepadButton::DPadUp, GamepadButton::DPadRight],
            Vec2::ZERO,
        );
        map.update(Some(&both));
        assert!((map.axis(MOVE).length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn axes_and_pairs_are_signed() {
        let mut map = ActionMap::default();
        map.bind(STEER, Binding::Axis(GamepadAxis::LeftStickX));
        map.bind(
            STEER,
            Binding::Pair(GamepadButton::DPadLeft, GamepadButton::DPadRight),
        );
        map.bind(DOWN, Binding::Negative(GamepadAxis::LeftStickY));

        map.update(Some(&pad(&[], Vec2::new(-0.75, -0.8))));
        assert_eq!(map.value(STEER), -0.75);
        assert!(map.pressed(STEER));
        assert_eq!(map.value(DOWN), 0.8);
        assert!(map.just_pressed(DOWN));

        map.update(Some(&pad(&[GamepadButton::DPadRight], Vec2::new(0.0, 0.9))));
        assert_eq!(map.value(STEER), 1.0);
        assert_eq!(map.value(DOWN), 0.0);
        assert!(map.just_released(DOWN));

        // Left and right together cancel.
        let both = pad(
            &[GamepadButton::DPadLeft, GamepadButton::DPadRight],
            Vec2::ZERO,
        );
        map.update(Some(&both));
        assert_eq!(map.value(STEER), 0.0);
        assert!(!map.pressed(STEER));
    }

    #[test]
    fn bindings_change_at_run_time() {
        let mut map = ActionMap::default();
        map.bind(JUMP, Binding::Button(GamepadButton::South));
        let circle = pad(&[GamepadButton::East], Vec2::ZERO);
        map.update(Some(&circle));
        assert!(!map.pressed(JUMP));

        map.rebind(JUMP, Binding::Button(GamepadButton::East));
        assert!(
            map.bindings(JUMP)
                .eq([Binding::Button(GamepadButton::East)])
        );
        map.update(Some(&circle));
        assert!(map.just_pressed(JUMP));

        map.unbind(JUMP, Binding::Button(GamepadButton::East));
        assert_eq!(map.bindings(JUMP).count(), 0);
        assert_eq!(map.bound, 0);
        map.update(Some(&circle));
        assert!(map.just_released(JUMP));
    }

    #[test]
    fn an_action_holds_four_bindings() {
        let mut map = ActionMap::default();
        let buttons = [
            GamepadButton::South,
            GamepadButton::East,
            GamepadButton::West,
            GamepadButton::North,
        ];
        for button in buttons {
            assert!(map.bind(JUMP, Binding::Button(button)));
        }
        assert!(map.bind(JUMP, Binding::Button(GamepadButton::South))); // there already
        assert!(!map.bind(JUMP, Binding::Button(GamepadButton::Start)));
        assert_eq!(map.bound, 4);
    }

    #[test]
    fn an_unplugged_controller_lets_go() {
        let mut map = ActionMap::default();
        map.bind(JUMP, Binding::Button(GamepadButton::South));
        map.update(Some(&pad(&[GamepadButton::South], Vec2::ZERO)));
        assert!(map.pressed(JUMP));
        map.update(None);
        assert!(!map.pressed(JUMP) && map.just_released(JUMP));
    }

    #[test]
    fn players_have_their_own_bindings() {
        let mut actions = Actions::default();
        actions.bind(JUMP, Binding::Button(GamepadButton::South));
        actions
            .player_mut(Port::TWO)
            .rebind(JUMP, Binding::Button(GamepadButton::North));
        let cross = pad(&[GamepadButton::South], Vec2::ZERO);
        for player in &mut actions.players {
            player.update(Some(&cross));
        }
        assert!(actions.player(Port::ONE).pressed(JUMP));
        assert!(!actions.player(Port::TWO).pressed(JUMP));
    }
}
