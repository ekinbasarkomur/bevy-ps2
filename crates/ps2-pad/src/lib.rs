//! PS2 controllers.
//!
//! The controller ports hang off the I/O processor, so this crate loads two driver modules
//! from the console's ROM (`SIO2MAN`, `PADMAN`) and talks to them through PS2SDK's libpad.
//!
//! On PC and web there is no controller port: whoever owns the window or page reports the
//! state of a keyboard or gamepad with [`host::set`], and [`Pad`] returns it.
//!
//! ```ignore
//! ps2_pad::init().unwrap();
//! let pad = ps2_pad::Pad::open(0).unwrap();
//! if let Some(input) = pad.read() {
//!     if input.buttons.pressed(Buttons::CROSS) { /* jump */ }
//! }
//! ```
#![no_std]
extern crate alloc;

#[cfg(not(target_arch = "mips64"))]
pub mod host;
#[cfg(target_arch = "mips64")]
pub use console::{Pad, init};
#[cfg(not(target_arch = "mips64"))]
pub use host::{Pad, init};

/// Something went wrong setting up controllers. Holds the driver's return code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// A driver module failed to load.
    Module(i32),
    /// The pad library failed to start.
    Init(i32),
    /// The port could not be opened.
    Open(i32),
}

/// A set of buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Buttons(pub u16);

impl Buttons {
    pub const SELECT: Buttons = Buttons(0x0001);
    pub const L3: Buttons = Buttons(0x0002);
    pub const R3: Buttons = Buttons(0x0004);
    pub const START: Buttons = Buttons(0x0008);
    pub const UP: Buttons = Buttons(0x0010);
    pub const RIGHT: Buttons = Buttons(0x0020);
    pub const DOWN: Buttons = Buttons(0x0040);
    pub const LEFT: Buttons = Buttons(0x0080);
    pub const L2: Buttons = Buttons(0x0100);
    pub const R2: Buttons = Buttons(0x0200);
    pub const L1: Buttons = Buttons(0x0400);
    pub const R1: Buttons = Buttons(0x0800);
    pub const TRIANGLE: Buttons = Buttons(0x1000);
    pub const CIRCLE: Buttons = Buttons(0x2000);
    pub const CROSS: Buttons = Buttons(0x4000);
    pub const SQUARE: Buttons = Buttons(0x8000);

    /// True if every button in `which` is held down.
    pub fn pressed(self, which: Buttons) -> bool {
        self.0 & which.0 == which.0
    }
}

/// One reading of a controller.
#[derive(Clone, Copy, Debug)]
pub struct Input {
    /// Buttons held down right now.
    pub buttons: Buttons,
    /// Left stick, x and y from -128 (left/up) to 127 (right/down); 0 is centred.
    pub left: (i8, i8),
    /// Right stick, same range.
    pub right: (i8, i8),
}

/// The real thing: PS2SDK's libpad and the console's drivers.
#[cfg(target_arch = "mips64")]
mod console {
    use super::{Buttons, Error, Input};
    use alloc::boxed::Box;
    use core::sync::atomic::Ordering::Relaxed;
    use ps2_sys::{pad as sys, sif};

    /// Loads the controller drivers. Call once, before [`Pad::open`].
    pub fn init() -> Result<(), Error> {
        unsafe {
            sif::SifInitRpc(0);
            for module in [c"rom0:SIO2MAN", c"rom0:PADMAN"] {
                let id = sif::SifLoadModule(module.as_ptr(), 0, core::ptr::null());
                if id < 0 {
                    return Err(Error::Module(id));
                }
            }
            match sys::padInit(0) {
                1 => Ok(()),
                code => Err(Error::Init(code)),
            }
        }
    }

    /// The buffer the driver shares with us for one port. Size and alignment are fixed by libpad.
    #[repr(C, align(64))]
    struct Area([u8; 256]);

    /// An open controller port.
    pub struct Pad {
        port: i32,
        /// Kept alive (and at a fixed address) for as long as the port is open.
        _area: Box<Area>,
        /// Whether the plugged-in controller has been asked to switch to analog mode.
        analog_asked: core::sync::atomic::AtomicBool,
    }

    impl Pad {
        /// Opens controller port `port` (0 or 1). Works with nothing plugged in.
        pub fn open(port: i32) -> Result<Pad, Error> {
            let mut area = Box::new(Area([0; 256]));
            let ok = unsafe { sys::padPortOpen(port, 0, (&mut *area as *mut Area).cast()) };
            if ok == 0 {
                Err(Error::Open(ok))
            } else {
                Ok(Pad {
                    port,
                    _area: area,
                    analog_asked: core::sync::atomic::AtomicBool::new(false),
                })
            }
        }

        /// The driver's state code for this port (see `ps2_sys::pad::STATE_*`).
        pub fn state(&self) -> i32 {
            unsafe { sys::padGetState(self.port, 0) }
        }

        /// True if the driver reports a fault on this port.
        pub fn failed(&self) -> bool {
            self.state() == sys::STATE_ERROR
        }

        /// True once a controller is plugged in and ready.
        pub fn connected(&self) -> bool {
            matches!(self.state(), sys::STATE_STABLE | sys::STATE_FIND_CTP1)
        }

        /// The current buttons and sticks, or `None` if no controller is ready.
        pub fn read(&self) -> Option<Input> {
            if !self.connected() {
                // Unplugged (or busy switching mode): a newly plugged controller is asked again.
                if self.state() == sys::STATE_DISCONNECTED {
                    self.analog_asked.store(false, Relaxed);
                }
                return None;
            }
            // A controller starts in digital mode, where the sticks report nothing until
            // the player presses ANALOG. Ask it once to switch to analog and stay there;
            // the driver does that over the next few frames.
            if !self.analog_asked.load(Relaxed) && self.state() == sys::STATE_STABLE {
                let has_modes = unsafe { sys::padInfoMode(self.port, 0, sys::MODE_TABLE, -1) } > 0;
                let accepted = !has_modes
                    || unsafe {
                        sys::padSetMainMode(self.port, 0, sys::MODE_DUALSHOCK, sys::MODE_LOCK)
                    } != 0;
                self.analog_asked.store(accepted, Relaxed);
            }
            let mut raw: sys::ButtonStatus = unsafe { core::mem::zeroed() };
            if unsafe { sys::padRead(self.port, 0, &mut raw) } == 0 || raw.ok != 0 {
                return None;
            }
            let stick = |v: u8| (v as i16 - 128) as i8;
            // A digital-only controller reports no stick data: treat it as centred.
            let analog = raw.mode >> 4 == 7;
            let axis = |v: u8| if analog { stick(v) } else { 0 };
            Some(Input {
                buttons: Buttons(!raw.buttons), // the driver reports 0 = pressed
                left: (axis(raw.left_x), axis(raw.left_y)),
                right: (axis(raw.right_x), axis(raw.right_y)),
            })
        }
    }
}
