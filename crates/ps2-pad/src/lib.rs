//! PS2 controllers.
//!
//! The controller ports hang off the I/O processor, so this crate loads two driver modules
//! from the console's ROM (`SIO2MAN`, `PADMAN`) and talks to them through PS2SDK's libpad.
//!
//! On PC and web there is no controller port: whoever owns the window or page reports the
//! state of a keyboard or gamepad with [`host::set`] (port 1) or [`host::set_port`], and
//! [`Pad`] returns it.
//!
//! Beyond buttons and sticks a [`Pad`] gives the pressure on each button of a DualShock 2
//! ([`Pad::enable_pressure`], [`Pad::read_all`]) and drives the two motors
//! ([`Pad::set_rumble`]). Both are asked of the controller only when a program uses them.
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
pub use console::{Pad, init, stop_rumble};
#[cfg(not(target_arch = "mips64"))]
pub use host::{Pad, init, stop_rumble};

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
    /// SELECT.
    pub const SELECT: Buttons = Buttons(0x0001);
    /// L3: the left stick pressed in.
    pub const L3: Buttons = Buttons(0x0002);
    /// R3: the right stick pressed in.
    pub const R3: Buttons = Buttons(0x0004);
    /// START.
    pub const START: Buttons = Buttons(0x0008);
    /// D-pad up.
    pub const UP: Buttons = Buttons(0x0010);
    /// D-pad right.
    pub const RIGHT: Buttons = Buttons(0x0020);
    /// D-pad down.
    pub const DOWN: Buttons = Buttons(0x0040);
    /// D-pad left.
    pub const LEFT: Buttons = Buttons(0x0080);
    /// L2, the lower left shoulder button.
    pub const L2: Buttons = Buttons(0x0100);
    /// R2, the lower right shoulder button.
    pub const R2: Buttons = Buttons(0x0200);
    /// L1, the upper left shoulder button.
    pub const L1: Buttons = Buttons(0x0400);
    /// R1, the upper right shoulder button.
    pub const R1: Buttons = Buttons(0x0800);
    /// Triangle (△).
    pub const TRIANGLE: Buttons = Buttons(0x1000);
    /// Circle (○).
    pub const CIRCLE: Buttons = Buttons(0x2000);
    /// Cross (✕).
    pub const CROSS: Buttons = Buttons(0x4000);
    /// Square (□).
    pub const SQUARE: Buttons = Buttons(0x8000);

    /// True if every button in `which` is held down.
    pub fn pressed(self, which: Buttons) -> bool {
        self.0 & which.0 == which.0
    }
}

/// `Buttons::CROSS | Buttons::LEFT`: both.
impl core::ops::BitOr for Buttons {
    type Output = Buttons;
    fn bitor(self, other: Buttons) -> Buttons {
        Buttons(self.0 | other.0)
    }
}

/// The buttons a DualShock 2 measures the pressure on, in the order [`Pad::read_all`]
/// reports them. SELECT, START, L3 and R3 are plain switches.
pub const PRESSURE_ORDER: [Buttons; 12] = [
    Buttons::RIGHT,
    Buttons::LEFT,
    Buttons::UP,
    Buttons::DOWN,
    Buttons::TRIANGLE,
    Buttons::CIRCLE,
    Buttons::CROSS,
    Buttons::SQUARE,
    Buttons::L1,
    Buttons::R1,
    Buttons::L2,
    Buttons::R2,
];

/// One reading of a controller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    use core::cell::Cell;
    use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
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

    /// What the motors of each port were last told: small motor in bit 8, large motor in
    /// bits 0-7. Kept apart from [`Pad`] so that [`stop_rumble`] works from anywhere.
    static SENT: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

    fn motors(small: bool, large: u8) -> u32 {
        (small as u32) << 8 | large as u32
    }

    /// Tells the motors of `port`. True if the driver took it.
    fn drive(port: i32, value: u32) -> bool {
        let data = [(value >> 8) as u8, value as u8, 0xff, 0xff, 0xff, 0xff];
        let ok = unsafe { sys::padSetActDirect(port, 0, data.as_ptr().cast()) } != 0;
        if ok {
            SENT[(port & 1) as usize].store(value, Relaxed);
        }
        ok
    }

    /// Stops every motor that is running, on both ports. For the moment a program ends
    /// or fails: a controller left alone keeps doing what it was last told.
    pub fn stop_rumble() {
        for port in 0..2 {
            if SENT[port as usize].load(Relaxed) != 0 {
                drive(port, 0);
            }
        }
    }

    /// The buffer the driver shares with us for one port. Size and alignment are fixed by libpad.
    #[repr(C, align(64))]
    struct Area([u8; 256]);

    /// Steps of setting up a plugged-in controller that are done ([`Setup::done`]).
    const ANALOG: u8 = 1;
    const PRESSURE: u8 = 2;
    const MOTORS: u8 = 4;

    /// Where the plugged-in controller's set-up stands and what the program wants of it.
    #[derive(Clone, Copy, Default)]
    struct Setup {
        /// Steps carried out for the controller that is plugged in now.
        done: u8,
        /// The program asked for button pressures.
        want_pressure: bool,
        /// The program has asked for rumble at least once.
        want_motors: bool,
        /// The controller has motors and knows which byte drives which.
        has_motors: bool,
        /// What the motors should be doing (as in [`SENT`]).
        wanted: u32,
        /// The last good reading, repeated while the controller is busy with a request.
        held: Option<(Input, Option<[u8; 12]>)>,
    }

    /// An open controller port.
    pub struct Pad {
        port: i32,
        /// Kept alive (and at a fixed address) for as long as the port is open.
        _area: Box<Area>,
        setup: Cell<Setup>,
    }

    // Controllers are read from the main thread only, as everything else on the console.
    unsafe impl Sync for Pad {}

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
                    setup: Cell::new(Setup::default()),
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

        /// Asks for the pressure on each button, which a DualShock 2 can measure.
        /// [`Pad::read_all`] reports it from a few frames later on; other controllers
        /// keep reporting none.
        pub fn enable_pressure(&self) {
            let mut setup = self.setup.get();
            setup.want_pressure = true;
            self.setup.set(setup);
        }

        /// Sets the two motors: the small one is on or off, the large one runs at a
        /// strength from 0 to 255. They keep running until told otherwise, so every
        /// rumble needs its `set_rumble(false, 0)`. The first call sets the motors up,
        /// which takes a few frames; a controller without motors ignores all of it.
        /// Carried out by the next [`Pad::read`]s.
        pub fn set_rumble(&self, small: bool, large: u8) {
            let mut setup = self.setup.get();
            setup.wanted = motors(small, large);
            setup.want_motors |= setup.wanted != 0;
            self.setup.set(setup);
        }

        /// What the motors were last told: (small motor on, large motor's strength).
        pub fn rumble(&self) -> (bool, u8) {
            let sent = SENT[(self.port & 1) as usize].load(Relaxed);
            (sent >> 8 != 0, sent as u8)
        }

        /// The current buttons and sticks, or `None` if no controller is ready.
        pub fn read(&self) -> Option<Input> {
            self.read_all().map(|(input, _)| input)
        }

        /// The current buttons and sticks, and the pressure on each button in
        /// [`PRESSURE_ORDER`](super::PRESSURE_ORDER) (0-255) if the controller reports
        /// it (see [`Pad::enable_pressure`]). `None` if no controller is ready.
        pub fn read_all(&self) -> Option<(Input, Option<[u8; 12]>)> {
            let mut setup = self.setup.get();
            let state = self.state();
            if !matches!(state, sys::STATE_STABLE | sys::STATE_FIND_CTP1) {
                if state == sys::STATE_DISCONNECTED {
                    // Unplugged: the next controller is set up from the start, and no
                    // motor is running any more.
                    setup = Setup {
                        want_pressure: setup.want_pressure,
                        ..Setup::default()
                    };
                    SENT[(self.port & 1) as usize].store(0, Relaxed);
                    self.setup.set(setup);
                }
                // Busy with a request of ours (a change of mode takes a few frames):
                // the controller is still there, so repeat what it last said.
                return if state == sys::STATE_EXECCMD {
                    setup.held
                } else {
                    None
                };
            }
            if state == sys::STATE_STABLE {
                self.set_up(&mut setup);
            }
            let mut raw: sys::ButtonStatus = unsafe { core::mem::zeroed() };
            if unsafe { sys::padRead(self.port, 0, &mut raw) } == 0 || raw.ok != 0 {
                self.setup.set(setup);
                return None;
            }
            let stick = |v: u8| (v as i16 - 128) as i8;
            // A digital-only controller reports no stick data: treat it as centred.
            let analog = raw.mode >> 4 == 7;
            let axis = |v: u8| if analog { stick(v) } else { 0 };
            let input = Input {
                buttons: Buttons(!raw.buttons), // the driver reports 0 = pressed
                left: (axis(raw.left_x), axis(raw.left_y)),
                right: (axis(raw.right_x), axis(raw.right_y)),
            };
            // In pressure mode the controller sends 9 words: buttons, sticks, 12 pressures.
            let pressures = (analog && raw.mode & 0xf == 9).then(|| {
                let all = raw.pressures;
                let mut first = [0; 12];
                first.copy_from_slice(&all[..12]);
                first
            });
            setup.held = Some((input, pressures));
            self.setup.set(setup);
            setup.held
        }

        /// Takes the set-up of the plugged-in controller one step further. The driver
        /// carries out one request at a time, over a few frames each.
        fn set_up(&self, setup: &mut Setup) {
            let port = self.port;
            if setup.done & ANALOG == 0 {
                // A controller starts in digital mode, where the sticks report nothing until
                // the player presses ANALOG. Ask it once to switch to analog and stay there;
                // the driver does that over the next few frames.
                let has_modes = unsafe { sys::padInfoMode(port, 0, sys::MODE_TABLE, -1) } > 0;
                let accepted = !has_modes
                    || unsafe { sys::padSetMainMode(port, 0, sys::MODE_DUALSHOCK, sys::MODE_LOCK) }
                        != 0;
                if accepted {
                    setup.done |= ANALOG;
                }
                return;
            }
            let wants_more = (setup.want_pressure && setup.done & PRESSURE == 0)
                || (setup.want_motors && setup.done & MOTORS == 0);
            let motors_differ =
                setup.has_motors && setup.wanted != SENT[(port & 1) as usize].load(Relaxed);
            if !(wants_more || motors_differ)
                || unsafe { sys::padGetReqState(port, 0) } == sys::REQUEST_BUSY
            {
                return;
            }
            if setup.want_pressure && setup.done & PRESSURE == 0 {
                let has = unsafe { sys::padInfoPressMode(port, 0) } == 1;
                if !has || unsafe { sys::padEnterPressMode(port, 0) } != 0 {
                    setup.done |= PRESSURE;
                }
            } else if setup.want_motors && setup.done & MOTORS == 0 {
                if unsafe { sys::padInfoAct(port, 0, -1, 0) } == 0 {
                    setup.done |= MOTORS; // no motors: nothing more to ask
                } else {
                    // Small motor in byte 0 of what `drive` sends, large motor in byte 1.
                    let align = [0u8, 1, 0xff, 0xff, 0xff, 0xff];
                    if unsafe { sys::padSetActAlign(port, 0, align.as_ptr().cast()) } != 0 {
                        setup.done |= MOTORS;
                        setup.has_motors = true;
                    }
                }
            } else {
                drive(port, setup.wanted);
            }
        }
    }

    /// A port that is let go of leaves its motors off.
    impl Drop for Pad {
        fn drop(&mut self) {
            if SENT[(self.port & 1) as usize].load(Relaxed) != 0 {
                drive(self.port, 0);
            }
        }
    }
}
