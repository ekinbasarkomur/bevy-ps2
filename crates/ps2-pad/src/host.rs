//! PC and web stand-in for the two controller ports.
//!
//! The window or web page translates a keyboard or gamepad into an [`Input`] and stores it
//! with [`set`] (port 1) or [`set_port`]; the game reads it through the same [`Pad`] API
//! as on the console. What the game asks of the motors is kept here, for the page to
//! pass on to a real gamepad ([`rumble`]) and for tests to look at.
#[cfg(target_arch = "wasm32")]
use crate::Buttons;
use crate::{Error, Input};

/// State of the stand-in controllers; `None` = unplugged. One thread, as on the PS2.
static mut STATE: [Option<Input>; 2] = [None; 2];
/// What each port's motors were last told: (small motor on, large motor's strength).
static mut RUMBLE: [(bool, u8); 2] = [(false, 0); 2];

/// Reports the state of the controller in port 1 (`None` = unplugged).
pub fn set(input: Option<Input>) {
    set_port(0, input);
}

/// Reports the state of the controller in `port` (0 or 1; `None` = unplugged).
pub fn set_port(port: usize, input: Option<Input>) {
    if port < 2 {
        unsafe { STATE[port] = input };
        if input.is_none() {
            unsafe { RUMBLE[port] = (false, 0) }; // unplugged: no motor runs
        }
    }
}

/// What the game last told the motors of `port`: (small motor on, large motor's
/// strength 0-255).
pub fn rumble(port: usize) -> (bool, u8) {
    if port < 2 {
        unsafe { RUMBLE[port] }
    } else {
        (false, 0)
    }
}

/// Stops every motor, on both ports.
pub fn stop_rumble() {
    unsafe { RUMBLE = [(false, 0); 2] };
}

/// Nothing to load on a PC.
pub fn init() -> Result<(), Error> {
    Ok(())
}

/// A controller port of the stand-in.
pub struct Pad {
    port: usize,
}

impl Pad {
    /// Opens controller port `port` (0 or 1). Never fails on the stand-in.
    pub fn open(port: i32) -> Result<Pad, Error> {
        Ok(Pad {
            port: port as usize,
        })
    }

    /// The driver's state code, with the console's values: 6 = ready, 0 = unplugged.
    pub fn state(&self) -> i32 {
        if self.connected() { 6 } else { 0 }
    }

    /// True if the driver reports a fault on this port: never, on the stand-in.
    pub fn failed(&self) -> bool {
        false
    }

    /// True while the stand-in has a controller on this port.
    pub fn connected(&self) -> bool {
        self.read().is_some()
    }

    /// The current buttons and sticks, or `None` if no controller is there.
    pub fn read(&self) -> Option<Input> {
        if self.port < 2 {
            unsafe { STATE[self.port] }
        } else {
            None
        }
    }

    /// The stand-in has no pressure-sensitive buttons: the second part is always `None`.
    pub fn read_all(&self) -> Option<(Input, Option<[u8; 12]>)> {
        self.read().map(|input| (input, None))
    }

    /// Nothing to ask for here.
    pub fn enable_pressure(&self) {}

    /// Notes what the motors are told, for [`rumble`] to report. Also with nothing
    /// plugged in: a test that plays recorded input has no controller, and still wants
    /// to see the request.
    pub fn set_rumble(&self, small: bool, large: u8) {
        if self.port < 2 {
            unsafe { RUMBLE[self.port] = (small, large) };
        }
    }

    /// What the motors were last told: (small motor on, large motor's strength).
    pub fn rumble(&self) -> (bool, u8) {
        rumble(self.port)
    }
}

/// A port that is let go of leaves its motors off.
impl Drop for Pad {
    fn drop(&mut self) {
        if self.port < 2 {
            unsafe { RUMBLE[self.port] = (false, 0) };
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn input(buttons: u32, lx: i32, ly: i32, rx: i32, ry: i32) -> Input {
    Input {
        buttons: Buttons(buttons as u16),
        left: (lx as i8, ly as i8),
        right: (rx as i8, ry as i8),
    }
}

/// Web: the page's JavaScript calls this every frame with the keyboard/gamepad state.
/// `buttons` uses the same bits as [`Buttons`]; sticks are −128..127.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn ps2_set_pad(connected: u32, buttons: u32, lx: i32, ly: i32, rx: i32, ry: i32) {
    set((connected != 0).then_some(input(buttons, lx, ly, rx, ry)));
}

/// Web: the same for the controller in port 2 (a second gamepad).
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn ps2_set_pad2(connected: u32, buttons: u32, lx: i32, ly: i32, rx: i32, ry: i32) {
    set_port(
        1,
        (connected != 0).then_some(input(buttons, lx, ly, rx, ry)),
    );
}

/// Web: what the game wants of the motors of `port` (0 or 1), for the page to pass on
/// to a gamepad that can vibrate: bit 8 = small motor on, bits 0-7 = large motor's strength.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn ps2_pad_rumble(port: u32) -> u32 {
    let (small, large) = rumble(port as usize);
    (small as u32) << 8 | large as u32
}
