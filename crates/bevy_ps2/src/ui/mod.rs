//! A menu and HUD kit for a controller: menus moved through with the d-pad, panels and
//! bars, places on the screen that respect the TV's edges, a fade between screens and a
//! box that types text out.
//!
//! None of it is part of [`Ps2Plugin`](crate::Ps2Plugin): a game adds [`UiPlugin`]
//! beside it, and a game that does not has none of this code in its program.
//!
//! - [`Menu`] and [`MenuItem`]: buttons, toggles and sliders, a list that scrolls;
//!   [`MenuChosen`], [`MenuChanged`] and [`MenuBack`] say what the player did.
//! - [`NineSlice`]: a panel of any size from one small picture. [`Bar`]: a meter.
//! - [`Anchor`] and [`SafeArea`]: a place at an edge or corner of the screen, inside the
//!   part of the picture every TV shows.
//! - [`Fade`]: the screen fades to a colour and back; [`FadeCovered`] is the moment to
//!   change what is behind it.
//! - [`TextBox`]: text typed out letter by letter, page by page.
//!
//! Which buttons mean *confirm* and *back* is in [`UiInput`].
mod anchor;
mod fade;
mod menu;
mod panel;
mod textbox;

pub use anchor::{Anchor, SafeArea};
pub use fade::{Fade, FadeCovered, FadeFinished};
pub use menu::{Menu, MenuBack, MenuChanged, MenuChosen, MenuItem, MenuStyle, Widget};
pub use panel::{Bar, NineSlice};
pub use textbox::{TextBox, TextBoxFinished};

use crate::actions::{Action, Actions};
use crate::input::Port;
use bevy_app::{App, Plugin, PostUpdate, PreUpdate};
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_time::{Real, Time};
use bevy_transform::TransformSystems;

/// Menus, panels, bars, anchors, the fade and the text box. Add it beside `Ps2Plugin`:
/// `app.add_plugins((Ps2Plugin, UiPlugin))`.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        app.init_resource::<UiInput>()
            .init_resource::<Pressed>()
            .init_resource::<SafeArea>()
            .init_resource::<Fade>()
            .add_message::<MenuChosen>()
            .add_message::<MenuChanged>()
            .add_message::<MenuBack>()
            .add_message::<FadeCovered>()
            .add_message::<FadeFinished>()
            .add_message::<TextBoxFinished>()
            // In `PreUpdate`: what the player did is known to every system of the game's
            // `Update`, in the same frame.
            .add_systems(
                PreUpdate,
                (read, (menu::navigate, textbox::advance, fade::run))
                    .chain()
                    .after(crate::jobs::Step::Early),
            )
            // After the game's `Update`: what it spawned or changed shows at once.
            .add_systems(
                PostUpdate,
                (menu::show, textbox::show, panel::lay_out, anchor::place)
                    .chain()
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Which buttons work the menus and text boxes, and how a held direction repeats.
///
/// The default is the convention of games from Europe and America: ✕ confirms, △ and ○
/// both go back, the d-pad and the left stick move. For the Japanese convention swap
/// them: `confirm: GamepadButton::East, back: GamepadButton::South, also_back: None`.
///
/// With `actions` set, the buttons here are not read at all: the three actions are, and
/// the game binds them (and can let the player rebind them) like its other
/// [`Actions`].
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct UiInput {
    /// Whose controller works the menus.
    pub port: Port,
    /// The button that confirms. `GamepadButton::South` (✕) by default.
    pub confirm: GamepadButton,
    /// The button that goes back. `GamepadButton::North` (△) by default.
    pub back: GamepadButton,
    /// A second button that goes back.
    pub also_back: Option<GamepadButton>,
    /// Read these actions instead of the buttons above.
    pub actions: Option<UiActions>,
    /// Seconds a direction is held before it starts to repeat; 0 = it never repeats.
    pub repeat_delay: f32,
    /// Seconds between repeats from then on.
    pub repeat_every: f32,
}

/// The three [`Action`]s menus read when [`UiInput::actions`] is set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UiActions {
    /// A direction: bind it to `Binding::Dpad` and `Binding::LeftStick`.
    pub navigate: Action,
    /// Chooses the item the focus is on, and turns a text box's page.
    pub confirm: Action,
    /// Goes back.
    pub back: Action,
}

impl Default for UiInput {
    fn default() -> Self {
        UiInput {
            port: Port::ONE,
            confirm: GamepadButton::South,
            back: GamepadButton::North,
            also_back: Some(GamepadButton::East),
            actions: None,
            repeat_delay: 0.4,
            repeat_every: 0.12,
        }
    }
}

/// A direction of the d-pad.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// How far a stick must be pushed to count as a direction.
const PUSHED: f32 = 0.5;

/// A stick as a d-pad: the direction it is pushed furthest in, if far enough.
pub(crate) fn direction(stick: Vec2) -> Option<Dir> {
    if stick.x.abs().max(stick.y.abs()) < PUSHED {
        None
    } else if stick.x.abs() > stick.y.abs() {
        Some(if stick.x > 0.0 { Dir::Right } else { Dir::Left })
    } else {
        Some(if stick.y > 0.0 { Dir::Up } else { Dir::Down })
    }
}

/// Turns a held direction into steps: one when it is first pushed, another after
/// `delay` seconds, and one every `every` seconds from then on.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct KeyRepeat {
    held: Option<Dir>,
    /// Seconds until the next repeat.
    wait: f32,
}

impl KeyRepeat {
    pub fn step(&mut self, now: Option<Dir>, seconds: f32, delay: f32, every: f32) -> Option<Dir> {
        if now != self.held {
            self.held = now;
            self.wait = delay;
            return now;
        }
        let held = now?;
        if delay <= 0.0 || every <= 0.0 {
            return None;
        }
        self.wait -= seconds;
        if self.wait > 0.0 {
            return None;
        }
        // At most one step a frame, however long the frame was, and none owed after it.
        let next = self.wait + every;
        self.wait = if next > 0.0 { next } else { every };
        Some(held)
    }
}

/// What the player asked of the user interface this frame.
#[derive(Resource, Clone, Copy, Default, Debug)]
pub(crate) struct Pressed {
    /// A step in a direction: a new push, or a repeat of a held one.
    pub step: Option<Dir>,
    pub confirm: bool,
    pub back: bool,
}

/// Works out [`Pressed`] from the controller or the actions.
fn read(
    input: Res<UiInput>,
    actions: Res<Actions>,
    time: Res<Time<Real>>,
    gamepads: Query<(&Gamepad, &Port)>,
    mut pressed: ResMut<Pressed>,
    mut repeat: Local<KeyRepeat>,
) {
    let (held, confirm, back) = match input.actions {
        Some(named) => {
            let player = actions.player(input.port);
            (
                direction(player.axis(named.navigate)),
                player.just_pressed(named.confirm),
                player.just_pressed(named.back),
            )
        }
        None => match gamepads.iter().find(|(_, port)| **port == input.port) {
            Some((gamepad, _)) => {
                let held = if gamepad.pressed(GamepadButton::DPadUp) {
                    Some(Dir::Up)
                } else if gamepad.pressed(GamepadButton::DPadDown) {
                    Some(Dir::Down)
                } else if gamepad.pressed(GamepadButton::DPadLeft) {
                    Some(Dir::Left)
                } else if gamepad.pressed(GamepadButton::DPadRight) {
                    Some(Dir::Right)
                } else {
                    direction(gamepad.left_stick())
                };
                (
                    held,
                    gamepad.just_pressed(input.confirm),
                    gamepad.just_pressed(input.back)
                        || input
                            .also_back
                            .is_some_and(|button| gamepad.just_pressed(button)),
                )
            }
            None => (None, false, false),
        },
    };
    let step = repeat.step(
        held,
        time.delta_secs(),
        input.repeat_delay,
        input.repeat_every,
    );
    let now = Pressed {
        step,
        confirm,
        back,
    };
    // Mostly nothing is pressed: leave the resource unchanged then.
    let pressed = pressed.bypass_change_detection();
    *pressed = now;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_is_a_direction_once_pushed_half_way() {
        assert_eq!(direction(Vec2::new(0.3, -0.4)), None);
        assert_eq!(direction(Vec2::new(0.0, 1.0)), Some(Dir::Up));
        assert_eq!(direction(Vec2::new(0.2, -0.6)), Some(Dir::Down));
        assert_eq!(direction(Vec2::new(-0.9, 0.6)), Some(Dir::Left));
        assert_eq!(direction(Vec2::new(0.5, 0.0)), Some(Dir::Right));
    }

    #[test]
    fn a_held_direction_repeats_after_a_delay() {
        let mut repeat = KeyRepeat::default();
        let frame = 0.02;
        let mut steps = alloc::vec::Vec::new();
        // Held down for a second at 50 frames a second.
        for number in 0..50 {
            if repeat.step(Some(Dir::Down), frame, 0.4, 0.1).is_some() {
                steps.push(number);
            }
        }
        // At once, then after 0.4 s (20 frames), then every 0.1 s (5 frames).
        assert_eq!(steps, [0, 20, 25, 30, 35, 40, 45]);
        // Let go: nothing. Pushed again: at once.
        assert_eq!(repeat.step(None, frame, 0.4, 0.1), None);
        assert_eq!(
            repeat.step(Some(Dir::Down), frame, 0.4, 0.1),
            Some(Dir::Down)
        );
        // Another direction counts as a new push.
        assert_eq!(repeat.step(Some(Dir::Up), frame, 0.4, 0.1), Some(Dir::Up));
        assert_eq!(repeat.step(Some(Dir::Up), frame, 0.4, 0.1), None);
    }

    #[test]
    fn repeating_can_be_switched_off_and_never_bursts() {
        let mut repeat = KeyRepeat::default();
        assert_eq!(
            repeat.step(Some(Dir::Left), 0.02, 0.0, 0.1),
            Some(Dir::Left)
        );
        for _ in 0..200 {
            assert_eq!(repeat.step(Some(Dir::Left), 0.02, 0.0, 0.1), None);
        }
        // A frame that took a whole second is still one step, and the next is not
        // owed at once.
        let mut repeat = KeyRepeat::default();
        repeat.step(Some(Dir::Right), 0.02, 0.4, 0.1);
        assert_eq!(
            repeat.step(Some(Dir::Right), 1.0, 0.4, 0.1),
            Some(Dir::Right)
        );
        assert_eq!(repeat.step(Some(Dir::Right), 0.02, 0.4, 0.1), None);
    }
}
