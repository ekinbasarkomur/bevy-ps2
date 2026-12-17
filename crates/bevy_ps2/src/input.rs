//! The controller in port 1, presented to Bevy as a `Gamepad`.
//!
//! Each frame we compare the controller's state with the previous frame and send Bevy the
//! differences as raw gamepad events. Bevy's own input systems turn those into the `Gamepad`
//! component that game code queries (`gamepad.pressed(GamepadButton::South)`).
//!
//! Button names: ✕ = South, ○ = East, △ = North, □ = West, L1/R1 = LeftTrigger/RightTrigger,
//! L2/R2 = LeftTrigger2/RightTrigger2, L3/R3 = LeftThumb/RightThumb.
use alloc::string::String;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{
    GamepadAxis, GamepadButton, GamepadConnection, GamepadConnectionEvent,
    RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use ps2_pad::{Buttons, Input, Pad};

/// Controller port 1 and what we last told Bevy about it.
#[derive(Resource)]
pub struct Port {
    pad: Option<Pad>,
    /// The Bevy entity standing for the controller, while one is plugged in.
    entity: Option<Entity>,
    last: Input,
}

const RELEASED: Input = Input {
    buttons: Buttons(0),
    left: (0, 0),
    right: (0, 0),
};

impl Port {
    /// Loads the controller drivers and opens port 1. Without drivers the game runs with no gamepad.
    pub fn open() -> Self {
        let pad = ps2_pad::init().ok().and_then(|_| Pad::open(0).ok());
        Port {
            pad,
            entity: None,
            last: RELEASED,
        }
    }
}

const BUTTONS: [(Buttons, GamepadButton); 16] = [
    (Buttons::CROSS, GamepadButton::South),
    (Buttons::CIRCLE, GamepadButton::East),
    (Buttons::TRIANGLE, GamepadButton::North),
    (Buttons::SQUARE, GamepadButton::West),
    (Buttons::L1, GamepadButton::LeftTrigger),
    (Buttons::L2, GamepadButton::LeftTrigger2),
    (Buttons::R1, GamepadButton::RightTrigger),
    (Buttons::R2, GamepadButton::RightTrigger2),
    (Buttons::SELECT, GamepadButton::Select),
    (Buttons::START, GamepadButton::Start),
    (Buttons::L3, GamepadButton::LeftThumb),
    (Buttons::R3, GamepadButton::RightThumb),
    (Buttons::UP, GamepadButton::DPadUp),
    (Buttons::DOWN, GamepadButton::DPadDown),
    (Buttons::LEFT, GamepadButton::DPadLeft),
    (Buttons::RIGHT, GamepadButton::DPadRight),
];

/// Stick position −128..127 → −1.0..1.0.
fn axis(v: i8) -> f32 {
    (v as f32 / 127.0).max(-1.0)
}

/// Runs first thing every frame.
pub fn read_controller(
    mut port: ResMut<Port>,
    mut commands: Commands,
    mut events: MessageWriter<RawGamepadEvent>,
    // Bevy's connection system listens to this message directly, not to the raw stream.
    mut connections: MessageWriter<GamepadConnectionEvent>,
) {
    let port = &mut *port;
    let Some(pad) = &port.pad else { return };

    let Some(now) = pad.read() else {
        // Unplugged (or not ready yet): tell Bevy once.
        if let Some(entity) = port.entity.take() {
            let event = GamepadConnectionEvent::new(entity, GamepadConnection::Disconnected);
            connections.write(event.clone());
            events.write(event.into());
            port.last = RELEASED;
        }
        return;
    };

    let entity = *port.entity.get_or_insert_with(|| {
        let entity = commands.spawn_empty().id();
        let connected = GamepadConnection::Connected {
            name: String::from("PS2 controller"),
            vendor_id: None,
            product_id: None,
        };
        let event = GamepadConnectionEvent::new(entity, connected);
        connections.write(event.clone());
        events.write(event.into());
        entity
    });

    for (ps2, bevy) in BUTTONS {
        let pressed = now.buttons.pressed(ps2);
        if pressed != port.last.buttons.pressed(ps2) {
            let value = if pressed { 1.0 } else { 0.0 };
            events.write(RawGamepadButtonChangedEvent::new(entity, bevy, value).into());
        }
    }
    // The PS2 reports "down" as positive; Bevy's sticks are positive up.
    let sticks = [
        (GamepadAxis::LeftStickX, now.left.0, port.last.left.0, 1.0),
        (GamepadAxis::LeftStickY, now.left.1, port.last.left.1, -1.0),
        (
            GamepadAxis::RightStickX,
            now.right.0,
            port.last.right.0,
            1.0,
        ),
        (
            GamepadAxis::RightStickY,
            now.right.1,
            port.last.right.1,
            -1.0,
        ),
    ];
    for (which, value, before, sign) in sticks {
        if value != before {
            events.write(RawGamepadAxisChangedEvent::new(entity, which, axis(value) * sign).into());
        }
    }
    port.last = now;
}
