//! PC and web stand-in for controller port 1.
//!
//! The window or web page translates a keyboard or gamepad into an [`Input`] and stores it
//! with [`set`]; the game reads it through the same [`Pad`] API as on the console.
#[cfg(target_arch = "wasm32")]
use crate::Buttons;
use crate::{Error, Input};

/// State of the stand-in controller; `None` = unplugged. One thread, as on the PS2.
static mut STATE: Option<Input> = None;

/// Reports the controller's state (`None` = unplugged).
pub fn set(input: Option<Input>) {
    unsafe { STATE = input };
}

/// Nothing to load on a PC.
pub fn init() -> Result<(), Error> {
    Ok(())
}

/// Controller port 1 (the only one the stand-in has).
pub struct Pad {
    port: i32,
}

impl Pad {
    pub fn open(port: i32) -> Result<Pad, Error> {
        Ok(Pad { port })
    }

    /// The driver's state code, with the console's values: 6 = ready, 0 = unplugged.
    pub fn state(&self) -> i32 {
        if self.connected() { 6 } else { 0 }
    }

    pub fn failed(&self) -> bool {
        false
    }

    pub fn connected(&self) -> bool {
        self.read().is_some()
    }

    pub fn read(&self) -> Option<Input> {
        if self.port == 0 {
            unsafe { STATE }
        } else {
            None
        }
    }
}

/// Web: the page's JavaScript calls this every frame with the keyboard/gamepad state.
/// `buttons` uses the same bits as [`Buttons`]; sticks are −128..127.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn ps2_set_pad(connected: u32, buttons: u32, lx: i32, ly: i32, rx: i32, ry: i32) {
    let input = Input {
        buttons: Buttons(buttons as u16),
        left: (lx as i8, ly as i8),
        right: (rx as i8, ry as i8),
    };
    set((connected != 0).then_some(input));
}
