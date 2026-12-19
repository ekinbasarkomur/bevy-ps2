//! The controllers in ports 1 and 2, presented to Bevy as `Gamepad`s.
//!
//! Each frame we compare each controller's state with the previous frame and write the
//! differences straight into the `Gamepad` component that game code queries
//! (`gamepad.pressed(GamepadButton::South)`), as Bevy's own gamepad systems would from
//! raw events with settings that pass everything through. Bevy's `InputPlugin` is not
//! used: its message types and two systems are program the console does not need.
//! The entity of a controller also carries a [`Port`], which says which socket it is in.
//!
//! Button names: ✕ = South, ○ = East, △ = North, □ = West, L1/R1 = LeftTrigger/RightTrigger,
//! L2/R2 = LeftTrigger2/RightTrigger2, L3/R3 = LeftThumb/RightThumb.
//!
//! [`Controllers`] is where a game sets what goes beyond that: a dead zone for the
//! sticks, button pressures, and a [`Recording`] played in place of a controller. The
//! motors are driven with Bevy's `GamepadRumbleRequest`.
use crate::record::Recording;
use alloc::string::String;
use bevy_app::AppExit;
use bevy_ecs::message::MessageCursor;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{
    Gamepad, GamepadAxis, GamepadButton, GamepadConnection, GamepadConnectionEvent,
    GamepadRumbleRequest,
};
use bevy_math::Vec2;
use bevy_time::Time;
use core::time::Duration;
use ps2_pad::{Buttons, Input, Pad};

/// Which controller port a `Gamepad` entity stands for: `Port::ONE` or `Port::TWO`, as
/// the sockets are numbered on the console. The number inside counts from 0.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Port(pub u8);

impl Port {
    /// The left socket: player 1.
    pub const ONE: Port = Port(0);
    /// The right socket: player 2.
    pub const TWO: Port = Port(1);

    /// 0 or 1, for indexing.
    pub(crate) fn index(self) -> usize {
        (self.0 as usize).min(1)
    }
}

/// How much of a stick's travel around its centre counts as "not touched", and how much
/// at the rim as "all the way". A worn stick never rests at exactly 0, and few reach 1
/// in every direction.
///
/// Measured on the stick as a whole (its distance from the centre), not per axis, so a
/// direction is not bent: up to `inner` the stick reads (0, 0); from there the reading
/// grows evenly and reaches length 1 at `outer`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DeadZone {
    /// Up to this distance from the centre (0 to 1) the stick reads as centred.
    pub inner: f32,
    /// From this distance on the stick reads as pushed all the way.
    pub outer: f32,
}

impl DeadZone {
    /// Sticks are reported as the controller sends them. The setting at the start.
    pub const NONE: DeadZone = DeadZone {
        inner: 0.0,
        outer: 1.0,
    };

    /// A dead zone from `inner` to `outer`, both between 0 and 1. `DeadZone::new(0.2,
    /// 0.95)` suits a controller that has seen use.
    pub fn new(inner: f32, outer: f32) -> Self {
        let inner = inner.clamp(0.0, 0.99);
        DeadZone {
            inner,
            outer: outer.clamp(inner + 0.01, 1.0),
        }
    }

    /// What a stick at `stick` (each axis −1 to 1) reads as.
    pub fn apply(self, stick: Vec2) -> Vec2 {
        if self == DeadZone::NONE {
            return stick;
        }
        let length = stick.length();
        if length <= self.inner {
            return Vec2::ZERO;
        }
        let scaled = ((length - self.inner) / (self.outer - self.inner)).min(1.0);
        stick * (scaled / length)
    }
}

impl Default for DeadZone {
    fn default() -> Self {
        DeadZone::NONE
    }
}

/// One rumble that is running: how long it still lasts and how strong it is.
#[derive(Clone, Copy)]
struct Rumble {
    left: Duration,
    strong: f32,
    weak: f32,
}

const NO_RUMBLE: Rumble = Rumble {
    left: Duration::ZERO,
    strong: 0.0,
    weak: 0.0,
};
/// Rumbles that can run on one controller at a time. One more replaces the one that
/// would end first.
const RUMBLES: usize = 4;

/// What the running rumbles add up to for the controller's two motors: the small one
/// is on or off, the large one has a strength from 0 to 255.
fn motors(rumbles: &[Rumble; RUMBLES]) -> (bool, u8) {
    let (mut strong, mut weak) = (0.0, 0.0);
    for rumble in rumbles.iter().filter(|rumble| !rumble.left.is_zero()) {
        strong += rumble.strong;
        weak += rumble.weak;
    }
    (weak > 0.0, (strong.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
}

/// A recording being played and how far it has got.
struct Playback {
    recording: Recording,
    run: usize,
    /// Frames of the current entry already played.
    used: u16,
}

impl Playback {
    /// The next frame's state, or `None` at the end of the recording.
    fn next(&mut self) -> Option<Option<Input>> {
        loop {
            let (frames, input) = self.recording.run(self.run)?;
            if self.used < frames {
                self.used += 1;
                return Some(input);
            }
            (self.run, self.used) = (self.run + 1, 0);
        }
    }
}

/// What Bevy was last told about a controller: each button's value (0 = released, up
/// to 255 = pressed, or pressed hard where the controller measures it) and the four
/// stick axes.
#[derive(Clone, Copy, PartialEq)]
struct Shown {
    buttons: [u8; 16],
    axes: [f32; 4],
}

const RELEASED: Shown = Shown {
    buttons: [0; 16],
    axes: [0.0; 4],
};

/// One controller port.
struct Slot {
    pad: Option<Pad>,
    /// The Bevy entity standing for the controller; made when one is first plugged in
    /// and kept from then on, so that its settings outlast a pulled plug.
    entity: Option<Entity>,
    connected: bool,
    /// The last reading: buttons and sticks, and button pressures where there are any.
    read: Option<(Input, Option<[u8; 12]>)>,
    shown: Shown,
    dead_zone: DeadZone,
    /// The dead zone changed: what is shown must be worked out again.
    stale: bool,
    playback: Option<Playback>,
    recorder: Option<Recording>,
    rumbles: [Rumble; RUMBLES],
    /// What the motors were last asked to do.
    motors: (bool, u8),
}

impl Slot {
    fn new(pad: Option<Pad>) -> Self {
        Slot {
            pad,
            entity: None,
            connected: false,
            read: None,
            shown: RELEASED,
            dead_zone: DeadZone::NONE,
            stale: false,
            playback: None,
            recorder: None,
            rumbles: [NO_RUMBLE; RUMBLES],
            motors: (false, 0),
        }
    }

    /// Asks the motors for `motors`, if that is news.
    fn drive(&mut self, motors: (bool, u8)) {
        if motors != self.motors {
            self.motors = motors;
            if let Some(pad) = &self.pad {
                pad.set_rumble(motors.0, motors.1);
            }
        }
    }
}

/// The two controller ports: settings for the sticks and buttons, and recordings
/// played in place of a controller or taken from one. A resource `Ps2Plugin` adds.
///
/// ```ignore
/// fn setup(mut controllers: ResMut<Controllers>) {
///     controllers.set_dead_zone(Port::ONE, DeadZone::new(0.2, 0.95));
/// }
/// ```
#[derive(Resource)]
pub struct Controllers {
    slots: [Slot; 2],
    /// How far `rumble` has read Bevy's rumble requests and `AppExit`s.
    heard: Heard,
}

/// What `rumble` has read so far, and the requests of the frame it is carrying out.
#[derive(Default)]
struct Heard {
    requests: MessageCursor<GamepadRumbleRequest>,
    exits: MessageCursor<AppExit>,
    asked: alloc::vec::Vec<GamepadRumbleRequest>,
}

impl Controllers {
    /// Loads the controller drivers and opens both ports. Without drivers the game runs
    /// with no gamepad.
    pub(crate) fn open() -> Self {
        let drivers = ps2_pad::init().is_ok();
        let open = |port| Slot::new(drivers.then(|| Pad::open(port).ok()).flatten());
        Controllers {
            slots: [open(0), open(1)],
            heard: Heard::default(),
        }
    }

    /// Sets the dead zone of the sticks of the controller in `port`. It applies to
    /// what `Gamepad::left_stick` and `right_stick` report from the next frame on, and
    /// stays when the controller is pulled out and put back.
    pub fn set_dead_zone(&mut self, port: Port, zone: DeadZone) {
        let slot = &mut self.slots[port.index()];
        slot.stale |= slot.dead_zone != zone;
        slot.dead_zone = zone;
    }

    /// The dead zone of the sticks of the controller in `port`.
    pub fn dead_zone(&self, port: Port) -> DeadZone {
        self.slots[port.index()].dead_zone
    }

    /// Asks both controllers to report how hard each button is pressed, which a
    /// DualShock 2 measures for the d-pad, the four face buttons and L1, R1, L2, R2.
    /// From a few frames later `Gamepad::get(button)` runs from just above 0 (touched)
    /// to 1 (pressed hard) for those. Without this call, and for other buttons and
    /// controllers, on a PC and on the web, a pressed button reads 1.
    pub fn enable_pressure(&mut self) {
        for slot in &self.slots {
            if let Some(pad) = &slot.pad {
                pad.enable_pressure();
            }
        }
    }

    /// Plays `recording` in place of the controller in `port`, one entry per frame
    /// starting with the next frame. The game cannot tell the difference: buttons,
    /// sticks, plugging in and pulling out all arrive as from a controller. When the
    /// recording ends the real controller is back.
    pub fn play(&mut self, port: Port, recording: Recording) {
        self.slots[port.index()].playback = Some(Playback {
            recording,
            run: 0,
            used: 0,
        });
    }

    /// Ends the playback in `port`, if there is one: the real controller is back.
    pub fn stop_playing(&mut self, port: Port) {
        self.slots[port.index()].playback = None;
    }

    /// True while a recording is being played in `port`.
    pub fn playing(&self, port: Port) -> bool {
        self.slots[port.index()].playback.is_some()
    }

    /// Starts recording what the controller in `port` does, from the next frame on,
    /// for at most `frames` frames. The memory for that many frames (10 bytes each) is
    /// taken here; recording itself takes none.
    pub fn record(&mut self, port: Port, frames: usize) {
        self.slots[port.index()].recorder = Some(Recording::with_capacity(frames));
    }

    /// Ends the recording in `port` and hands it over; `None` if none was running.
    pub fn stop_recording(&mut self, port: Port) -> Option<Recording> {
        self.slots[port.index()].recorder.take()
    }

    /// What the motors of the controller in `port` were last asked to do: (small motor
    /// on, large motor's strength from 0 to 255). For meters and tests.
    pub fn rumble(&self, port: Port) -> (bool, u8) {
        self.slots[port.index()].motors
    }
}

/// PS2 button, Bevy's name for it, and where its pressure is in what a DualShock 2
/// reports (`PLAIN` for the buttons that are switches).
const BUTTONS: [(Buttons, GamepadButton, usize); 16] = [
    (Buttons::CROSS, GamepadButton::South, 6),
    (Buttons::CIRCLE, GamepadButton::East, 5),
    (Buttons::TRIANGLE, GamepadButton::North, 4),
    (Buttons::SQUARE, GamepadButton::West, 7),
    (Buttons::L1, GamepadButton::LeftTrigger, 8),
    (Buttons::L2, GamepadButton::LeftTrigger2, 10),
    (Buttons::R1, GamepadButton::RightTrigger, 9),
    (Buttons::R2, GamepadButton::RightTrigger2, 11),
    (Buttons::SELECT, GamepadButton::Select, PLAIN),
    (Buttons::START, GamepadButton::Start, PLAIN),
    (Buttons::L3, GamepadButton::LeftThumb, PLAIN),
    (Buttons::R3, GamepadButton::RightThumb, PLAIN),
    (Buttons::UP, GamepadButton::DPadUp, 2),
    (Buttons::DOWN, GamepadButton::DPadDown, 3),
    (Buttons::LEFT, GamepadButton::DPadLeft, 1),
    (Buttons::RIGHT, GamepadButton::DPadRight, 0),
];
const PLAIN: usize = usize::MAX;

const AXES: [GamepadAxis; 4] = [
    GamepadAxis::LeftStickX,
    GamepadAxis::LeftStickY,
    GamepadAxis::RightStickX,
    GamepadAxis::RightStickY,
];

/// The PS2 controller's bit for one of Bevy's buttons (none for the ones it lacks).
pub(crate) fn bits(button: GamepadButton) -> Buttons {
    BUTTONS
        .iter()
        .find(|(_, bevy, _)| *bevy == button)
        .map_or(Buttons(0), |(ps2, _, _)| *ps2)
}

/// Stick position −128..127 → −1.0..1.0.
fn axis(v: i8) -> f32 {
    (v as f32 / 127.0).max(-1.0)
}

/// What Bevy is told for a reading: each button's value and the sticks with the dead
/// zone taken out.
fn shown(input: Input, pressures: Option<[u8; 12]>, zone: DeadZone) -> Shown {
    let mut buttons = [0; 16];
    for (value, (ps2, _, pressure)) in buttons.iter_mut().zip(BUTTONS) {
        if input.buttons.pressed(ps2) {
            // A pressed button never reads 0, however lightly the controller says it is held.
            *value = match pressures {
                Some(pressures) if pressure != PLAIN => pressures[pressure].max(1),
                _ => 255,
            };
        }
    }
    // The PS2 reports "down" as positive; Bevy's sticks are positive up.
    let left = zone.apply(Vec2::new(axis(input.left.0), -axis(input.left.1)));
    let right = zone.apply(Vec2::new(axis(input.right.0), -axis(input.right.1)));
    Shown {
        buttons,
        axes: [left.x, left.y, right.x, right.y],
    }
}

/// Writes a change of the buttons and sticks into `gamepad`, as Bevy's
/// `gamepad_event_processing_system` does with settings that pass everything through:
/// the value is kept as it is, and a button with any value above 0 is pressed.
/// (A pressed button is never shown as less than 1/255: see `shown`.)
fn update(gamepad: &mut Gamepad, from: &Shown, to: &Shown) {
    for (i, (_, button, _)) in BUTTONS.iter().enumerate() {
        if to.buttons[i] != from.buttons[i] {
            gamepad
                .analog_mut()
                .set(*button, to.buttons[i] as f32 / 255.0);
            let digital = gamepad.digital_mut();
            if to.buttons[i] == 0 {
                digital.release(*button);
            } else {
                digital.press(*button);
            }
        }
    }
    for (i, which) in AXES.iter().enumerate() {
        if to.axes[i] != from.axes[i] {
            gamepad.analog_mut().set(*which, to.axes[i]);
        }
    }
}

/// Runs first thing every frame.
pub fn read_controller(
    mut controllers: ResMut<Controllers>,
    mut commands: Commands,
    mut gamepads: Query<&mut Gamepad>,
    // Plugging in and pulling out are still told as Bevy's message.
    mut connections: MessageWriter<GamepadConnectionEvent>,
) {
    // What was just pressed or released is so for one frame only. (Bevy's system
    // clears every gamepad first, in the same way.)
    for mut gamepad in &mut gamepads {
        gamepad.bypass_change_detection().digital_mut().clear();
    }
    for (index, slot) in controllers.slots.iter_mut().enumerate() {
        // The real controller is read even while a recording plays: reading is also
        // what carries out requests to it (a change of mode, the motors).
        let mut now = slot.pad.as_ref().and_then(|pad| pad.read_all());
        if let Some(playback) = &mut slot.playback {
            match playback.next() {
                Some(input) => now = input.map(|input| (input, None)),
                None => slot.playback = None,
            }
        }
        if let Some(recorder) = &mut slot.recorder {
            recorder.push(now.map(|(input, _)| input), 1);
        }

        let Some((input, pressures)) = now else {
            // Unplugged (or not ready yet): tell the game once, and let go of the motors.
            // The entity stays, without its `Gamepad`.
            if let (true, Some(entity)) = (slot.connected, slot.entity) {
                let event = GamepadConnectionEvent::new(entity, GamepadConnection::Disconnected);
                connections.write(event);
                commands.entity(entity).remove::<Gamepad>();
                slot.connected = false;
                slot.read = None;
                slot.shown = RELEASED;
                slot.rumbles = [NO_RUMBLE; RUMBLES];
                slot.drive((false, 0));
            }
            continue;
        };
        if slot.connected && slot.read == now && !slot.stale {
            continue; // nothing moved
        }

        let entity = *slot
            .entity
            .get_or_insert_with(|| commands.spawn(Port(index as u8)).id());
        let next = shown(input, pressures, slot.dead_zone);
        if !slot.connected {
            slot.connected = true;
            const NAME: &str = "PS2 controller";
            let connected = GamepadConnection::Connected {
                name: String::from(NAME),
                vendor_id: None,
                product_id: None,
            };
            connections.write(GamepadConnectionEvent::new(entity, connected));
            // A new `Gamepad`, with this frame's reading already in it.
            let mut gamepad = Gamepad::default();
            update(&mut gamepad, &RELEASED, &next);
            commands.entity(entity).insert((Name::new(NAME), gamepad));
        } else if next != slot.shown {
            // (Only then: the `Gamepad` is marked changed, as Bevy's system marks it,
            // when a value changes.)
            if let Ok(mut gamepad) = gamepads.get_mut(entity) {
                update(&mut gamepad, &slot.shown, &next);
            }
        }
        (slot.read, slot.shown, slot.stale) = (now, next, false);
    }
}

/// Carries out Bevy's `GamepadRumbleRequest`s: adds up the rumbles running on each
/// controller, tells its motors when that changes, and stops them when a rumble's time
/// is up or the game ends. Runs last thing every frame.
///
/// It takes the whole world, and keeps its own place in the two lists of messages:
/// written as a system with parameters of its own it is 7 KB more of program, in every
/// game, for the code Bevy makes for each such system.
pub fn rumble(world: &mut World) {
    let Some(mut controllers) = world.get_resource_mut::<Controllers>() else {
        return;
    };
    let mut heard = core::mem::take(&mut controllers.bypass_change_detection().heard);
    if let Some(requests) = world.get_resource::<Messages<GamepadRumbleRequest>>() {
        // Nothing is asked in most frames, and then nothing is copied. (The list keeps
        // its room from one frame to the next.)
        heard.asked.extend(heard.requests.read(requests).cloned());
    }
    let leaving = world
        .get_resource::<Messages<AppExit>>()
        .is_some_and(|exits| heard.exits.read(exits).count() > 0);
    let delta = world.get_resource::<Time>().map(Time::delta);
    let Some(mut controllers) = world.get_resource_mut::<Controllers>() else {
        return;
    };
    let controllers = controllers.bypass_change_detection();
    let slots = &mut controllers.slots;
    for request in heard.asked.drain(..) {
        let gamepad = Some(request.gamepad());
        let Some(slot) = slots
            .iter_mut()
            .find(|slot| slot.connected && slot.entity == gamepad)
        else {
            continue;
        };
        match &request {
            GamepadRumbleRequest::Add {
                duration,
                intensity,
                ..
            } => {
                // A free place, or else the rumble that would end first.
                let place = slot.rumbles.iter_mut().min_by_key(|rumble| rumble.left);
                if let Some(place) = place {
                    *place = Rumble {
                        left: *duration,
                        strong: intensity.strong_motor,
                        weak: intensity.weak_motor,
                    };
                }
            }
            GamepadRumbleRequest::Stop { .. } => slot.rumbles = [NO_RUMBLE; RUMBLES],
        }
    }
    for slot in slots.iter_mut() {
        if leaving {
            slot.rumbles = [NO_RUMBLE; RUMBLES];
        }
        if slot.motors == (false, 0) && slot.rumbles.iter().all(|rumble| rumble.left.is_zero()) {
            continue; // the usual case: nothing rumbles
        }
        slot.drive(motors(&slot.rumbles));
        for rumble in &mut slot.rumbles {
            rumble.left = rumble.left.saturating_sub(delta.unwrap_or_default());
        }
    }
    controllers.heard = heard;
    if leaving {
        // The controller is not read again after the last frame: say it now.
        ps2_pad::stop_rumble();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_app::{App, First};

    fn near(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn no_dead_zone_changes_nothing() {
        for stick in [Vec2::ZERO, Vec2::new(0.02, -0.01), Vec2::new(1.0, 1.0)] {
            assert_eq!(DeadZone::NONE.apply(stick), stick);
        }
    }

    #[test]
    fn a_dead_zone_rests_at_zero_and_reaches_one() {
        let zone = DeadZone::new(0.2, 0.9);
        assert_eq!(zone.apply(Vec2::new(0.1, 0.1)), Vec2::ZERO);
        assert_eq!(zone.apply(Vec2::new(0.0, -0.2)), Vec2::ZERO);
        // Half way between the two edges reads one half, in the same direction.
        assert!(near(zone.apply(Vec2::new(0.55, 0.0)), Vec2::new(0.5, 0.0)));
        assert!(near(
            zone.apply(Vec2::new(0.0, -0.55)),
            Vec2::new(0.0, -0.5)
        ));
        // At the rim and beyond: length 1, whatever the direction.
        assert!(near(zone.apply(Vec2::new(0.9, 0.0)), Vec2::X));
        let corner = zone.apply(Vec2::new(1.0, 1.0));
        assert!((corner.length() - 1.0).abs() < 1e-4 && (corner.x - corner.y).abs() < 1e-4);
    }

    #[test]
    fn a_dead_zone_is_kept_in_order() {
        let zone = DeadZone::new(0.8, 0.3);
        assert!(zone.inner < zone.outer && zone.outer <= 1.0);
        assert!(zone.apply(Vec2::new(0.5, 0.0)) == Vec2::ZERO);
    }

    #[test]
    fn rumbles_add_up() {
        let mut rumbles = [NO_RUMBLE; RUMBLES];
        assert_eq!(motors(&rumbles), (false, 0));
        let second = Duration::from_secs(1);
        rumbles[0] = Rumble {
            left: second,
            strong: 0.5,
            weak: 0.0,
        };
        assert_eq!(motors(&rumbles), (false, 128));
        rumbles[1] = Rumble {
            left: second,
            strong: 0.75,
            weak: 0.2,
        };
        assert_eq!(motors(&rumbles), (true, 255));
        // One whose time is up no longer counts.
        rumbles[1].left = Duration::ZERO;
        assert_eq!(motors(&rumbles), (false, 128));
    }

    /// An app with the plugin's input system and no controller drivers.
    fn app() -> App {
        let mut app = App::new();
        app.add_message::<GamepadConnectionEvent>()
            .insert_resource(Controllers {
                slots: [Slot::new(None), Slot::new(None)],
                heard: Heard::default(),
            })
            .add_systems(First, read_controller);
        app
    }

    fn gamepad(app: &mut App, port: Port) -> Option<Gamepad> {
        let world = app.world_mut();
        let mut query = world.query::<(&Gamepad, &Port)>();
        let found = query.iter(world).find(|(_, at)| **at == port);
        found.map(|(gamepad, _)| clone(gamepad))
    }

    /// `Gamepad` is not `Clone`: copy what the tests look at.
    fn clone(gamepad: &Gamepad) -> Gamepad {
        let mut copy = Gamepad::default();
        *copy.digital_mut() = gamepad.digital().clone();
        for (input, value) in gamepad.analog().all_axes_and_values() {
            copy.analog_mut().set(*input, value);
        }
        copy
    }

    #[test]
    fn a_recording_arrives_as_a_gamepad() {
        let mut app = app();
        let script = Recording::new()
            .hold(GamepadButton::South, 2)
            .stick(0.5, -1.0, 1)
            .unplugged(1)
            .wait(1);
        app.world_mut()
            .resource_mut::<Controllers>()
            .play(Port::TWO, script);

        app.update();
        assert!(gamepad(&mut app, Port::ONE).is_none());
        let pad = gamepad(&mut app, Port::TWO).unwrap();
        assert!(pad.just_pressed(GamepadButton::South) && pad.pressed(GamepadButton::South));
        assert_eq!(pad.get(GamepadButton::South), Some(1.0));

        app.update();
        let pad = gamepad(&mut app, Port::TWO).unwrap();
        assert!(pad.pressed(GamepadButton::South) && !pad.just_pressed(GamepadButton::South));

        app.update();
        let pad = gamepad(&mut app, Port::TWO).unwrap();
        assert!(pad.just_released(GamepadButton::South));
        // 0.5 is stored as 64 of 127 steps; all the way down is exactly −1.
        assert!(near(pad.left_stick(), Vec2::new(64.0 / 127.0, -1.0)));

        app.update();
        assert!(gamepad(&mut app, Port::TWO).is_none());

        app.update();
        let pad = gamepad(&mut app, Port::TWO).unwrap();
        assert_eq!(pad.left_stick(), Vec2::ZERO);
        assert!(app.world().resource::<Controllers>().playing(Port::TWO));

        // The recording is over: the real controller (none here) is back.
        app.update();
        assert!(gamepad(&mut app, Port::TWO).is_none());
        assert!(!app.world().resource::<Controllers>().playing(Port::TWO));
    }

    #[test]
    fn the_smallest_step_of_a_stick_arrives() {
        // Bevy's own filter would drop a change of one step (1/127 is under its 0.01).
        let mut app = app();
        let one_step = 1.0 / 127.0;
        let script = Recording::new().stick(one_step, 0.0, 1).wait(1);
        app.world_mut()
            .resource_mut::<Controllers>()
            .play(Port::ONE, script);
        app.update();
        let pad = gamepad(&mut app, Port::ONE).unwrap();
        assert!(near(pad.left_stick(), Vec2::new(one_step, 0.0)));
        app.update();
        assert_eq!(
            gamepad(&mut app, Port::ONE).unwrap().left_stick(),
            Vec2::ZERO
        );
    }

    #[test]
    fn a_dead_zone_applies_to_the_gamepad() {
        let mut app = app();
        let script = Recording::new().stick(0.1, 0.0, 2).stick(1.0, 0.0, 1);
        let mut controllers = app.world_mut().resource_mut::<Controllers>();
        controllers.play(Port::ONE, script);
        app.update();
        let pad = gamepad(&mut app, Port::ONE).unwrap();
        assert!(near(pad.left_stick(), Vec2::new(13.0 / 127.0, 0.0)));
        // Set while the stick is held still: it applies from the next frame all the same.
        let mut controllers = app.world_mut().resource_mut::<Controllers>();
        controllers.set_dead_zone(Port::ONE, DeadZone::new(0.2, 0.9));
        app.update();
        assert_eq!(
            gamepad(&mut app, Port::ONE).unwrap().left_stick(),
            Vec2::ZERO
        );
        app.update();
        assert!(near(
            gamepad(&mut app, Port::ONE).unwrap().left_stick(),
            Vec2::X
        ));
    }

    #[test]
    fn a_light_press_is_a_press() {
        // What a DualShock 2 in pressure mode says of a button that is barely held.
        let input = Input {
            buttons: Buttons::CROSS | Buttons::START,
            ..Input::default()
        };
        let mut pressures = [0; 12];
        pressures[6] = 40;
        let values = shown(input, Some(pressures), DeadZone::NONE).buttons;
        assert_eq!(values[0], 40); // ✕, as hard as it is pressed
        assert_eq!(values[9], 255); // START is a switch
        let barely = shown(input, Some([0; 12]), DeadZone::NONE).buttons;
        assert_eq!(barely[0], 1);
        // The `Gamepad` calls a button with that value pressed.
        let mut gamepad = Gamepad::default();
        let mut light = RELEASED;
        light.buttons[0] = 1;
        update(&mut gamepad, &RELEASED, &light);
        assert!(gamepad.pressed(GamepadButton::South));
        assert_eq!(gamepad.get(GamepadButton::South), Some(1.0 / 255.0));
        update(&mut gamepad, &light, &RELEASED);
        assert!(!gamepad.pressed(GamepadButton::South));
        assert!(gamepad.just_released(GamepadButton::South));
    }

    #[test]
    fn recording_takes_what_is_played() {
        let mut app = app();
        let script = Recording::new().hold(GamepadButton::East, 3).wait(2);
        let mut controllers = app.world_mut().resource_mut::<Controllers>();
        controllers.play(Port::ONE, script.clone());
        controllers.record(Port::ONE, 16);
        for _ in 0..5 {
            app.update();
        }
        let mut controllers = app.world_mut().resource_mut::<Controllers>();
        let taken = controllers.stop_recording(Port::ONE).unwrap();
        assert_eq!(taken.to_bytes(), script.to_bytes());
        assert!(controllers.stop_recording(Port::ONE).is_none());
    }
}
