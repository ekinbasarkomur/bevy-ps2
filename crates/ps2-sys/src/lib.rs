//! Raw FFI declarations for the PS2SDK C libraries (linked by the ps2dev GCC).
//!
//! Hand-written and kept small on purpose: only functions this workspace calls.
//! Signatures follow the PS2SDK headers (`ee/kernel/include/kernel.h`,
//! `ee/debug/include/debug.h`, newlib). ABI: n32, so `int`/`long`/pointers are
//! 32-bit, `long long` is 64-bit in one register, `float` travels in FPU registers.
#![no_std]
// These are PS2 functions: on a PC or the web this crate is empty.
#![cfg(target_arch = "mips64")]

use core::ffi::{c_char, c_int, c_uint, c_void};

/// newlib (libc)
pub mod libc {
    use super::*;
    unsafe extern "C" {
        pub fn printf(fmt: *const c_char, ...) -> c_int;
        pub fn memalign(align: c_uint, size: c_uint) -> *mut c_void;
        pub fn free(ptr: *mut c_void);
        /// Grows or shrinks a block from `memalign`/`malloc` in place if it can, else
        /// moves it. The result is aligned for any ordinary type (16 bytes).
        pub fn realloc(ptr: *mut c_void, size: c_uint) -> *mut c_void;
        /// `flags`: see the `O_*` constants. Paths start with a device, e.g. `host:file` or `mc0:/dir/file`.
        pub fn open(path: *const c_char, flags: c_int, ...) -> c_int;
        pub fn read(fd: c_int, buf: *mut c_void, len: c_uint) -> c_int;
        pub fn write(fd: c_int, buf: *const c_void, len: c_uint) -> c_int;
        pub fn close(fd: c_int) -> c_int;
        /// Creates a folder. 0 on success.
        pub fn mkdir(path: *const c_char, mode: c_int) -> c_int;
        /// Moves the read position; `whence` 0 = from the start, 2 = from the end.
        /// Returns the new position.
        pub fn lseek(fd: c_int, offset: c_int, whence: c_int) -> c_int;
        /// Deletes a file. 0 on success, except that the ROM's
        /// memory-card driver answers 0 for a file that is not there too.
        pub fn unlink(path: *const c_char) -> c_int;
        /// Deletes an empty folder. 0 on success.
        pub fn rmdir(path: *const c_char) -> c_int;
    }
    /// Heap statistics, as returned by [`mallinfo`]. All values in bytes unless noted.
    #[repr(C)]
    pub struct MallInfo {
        /// Total size of the heap taken from the system so far.
        pub arena: c_int,
        pub ordblks: c_int,
        pub smblks: c_int,
        pub hblks: c_int,
        pub hblkhd: c_int,
        pub usmblks: c_int,
        pub fsmblks: c_int,
        /// Bytes currently allocated.
        pub uordblks: c_int,
        /// Bytes free inside the heap.
        pub fordblks: c_int,
        pub keepcost: c_int,
    }
    unsafe extern "C" {
        pub fn mallinfo() -> MallInfo;
    }
    pub const O_RDONLY: c_int = 0;
    pub const O_WRONLY: c_int = 1;
    pub const O_CREAT: c_int = 0x200;
    pub const O_TRUNC: c_int = 0x400;
}

/// EE kernel (libkernel)
pub mod kernel {
    use super::*;

    /// Parameters for [`CreateSema`].
    #[repr(C)]
    pub struct Sema {
        pub count: c_int,
        pub max_count: c_int,
        pub init_count: c_int,
        pub wait_threads: c_int,
        pub attr: c_uint,
        pub option: c_uint,
    }

    /// [`ResetEE`] bit: the second vector unit.
    pub const INIT_VU1: c_uint = 2;
    /// [`ResetEE`] bit: VIF1, the port that feeds VU1.
    pub const INIT_VIF1: c_uint = 4;

    /// What [`ReferThreadStatus`] reports about a thread.
    #[repr(C)]
    pub struct ThreadStatus {
        pub status: c_int,
        pub func: *mut c_void,
        pub stack: *mut c_void,
        pub stack_size: c_int,
        pub gp_reg: *mut c_void,
        pub initial_priority: c_int,
        pub current_priority: c_int,
        pub attr: c_uint,
        pub option: c_uint,
        pub wait_type: c_uint,
        pub wait_id: c_uint,
        pub wakeup_count: c_uint,
    }

    /// Interrupt source: start of vertical blank (once per TV field).
    pub const INTC_VBLANK_START: c_int = 2;
    unsafe extern "C" {
        /// Disable interrupts. Returns non-zero if they were enabled before the call.
        pub fn DIntr() -> c_int;
        /// Enable interrupts. Returns non-zero if they were enabled before the call.
        pub fn EIntr() -> c_int;
        /// Put the current thread to sleep forever (until WakeupThread).
        pub fn SleepThread() -> c_int;
        /// Resets parts of the hardware (`INIT_*` bits) to their power-on state.
        pub fn ResetEE(devices: c_uint);
        /// Id of the calling thread.
        pub fn GetThreadId() -> c_int;
        /// Fills in `status` for a thread; negative if there is no such thread.
        pub fn ReferThreadStatus(id: c_int, status: *mut ThreadStatus) -> c_int;
        /// Sets a thread's priority: 1 is the most urgent, 127 the least.
        pub fn ChangeThreadPriority(id: c_int, priority: c_int) -> c_int;
        /// Creates a semaphore; returns its id or a negative error.
        pub fn CreateSema(sema: *mut Sema) -> c_int;
        /// Blocks the calling thread until the semaphore is signalled. Other threads run meanwhile.
        pub fn WaitSema(id: c_int) -> c_int;
        /// Takes the semaphore if it is available, without blocking (negative if it was not).
        pub fn PollSema(id: c_int) -> c_int;
        /// Signals a semaphore from inside an interrupt handler.
        pub fn iSignalSema(id: c_int) -> c_int;
        /// Registers `handler` for an interrupt source (`INTC_*`). Returns a handler id.
        pub fn AddIntcHandler(
            cause: c_int,
            handler: extern "C" fn(c_int) -> c_int,
            next: c_int,
        ) -> c_int;
        pub fn EnableIntc(cause: c_int) -> c_int;
        /// Write the data cache back to RAM for an address range (needed before DMA reads it).
        pub fn SyncDCache(start: *mut c_void, end: *mut c_void);
        /// BIOS call that sets the TV mode. `mode`: 2 = NTSC, 3 = PAL. `field`: 0 = field, 1 = frame.
        pub fn SetGsCrt(interlace: i16, mode: i16, field: i16);
        /// Sets the GS interrupt mask register (not writable directly from user code).
        pub fn GsPutIMR(imr: u64) -> u64;
        /// Where the heap ends, which is where the stack's lowest byte is.
        pub fn EndOfHeap() -> *mut c_void;
        /// Sets what runs when the CPU faults on a memory-map miss (kinds 1 to 3).
        pub fn SetVTLBRefillHandler(kind: c_int, handler: *const c_void);
        /// Sets what runs when the CPU faults in another way (kinds 4 to 7 and 10 to 13).
        pub fn SetVCommonHandler(kind: c_int, handler: *const c_void);
        /// Copies the console's ROM version string (at least 14 bytes); byte 4 is the region letter.
        pub fn GetRomName(name: *mut c_char) -> *mut c_char;
    }
}

/// On-screen debug text (libdebug)
pub mod debug {
    use super::*;
    unsafe extern "C" {
        pub fn init_scr();
        pub fn scr_printf(fmt: *const c_char, ...);
        /// Reads pixels back from video memory into `dest`. `vram_addr` is in 2048-pixel pages
        /// (the FBP value), `psm` 0 = 32-bit colour. Returns non-zero on success.
        pub fn ps2_screenshot(
            dest: *mut c_void,
            vram_addr: c_uint,
            x: c_uint,
            y: c_uint,
            width: c_uint,
            height: c_uint,
            psm: c_uint,
        ) -> c_int;
    }
}

/// Folders through the console's basic file service (`fileio.h`, part of libkernel).
/// The C library's `open`/`read`/`write` go through the same service.
/// The declarations follow PS2SDK's `ee/kernel/include/fileio.h`
/// and `common/include/io_common.h`.
pub mod fio {
    use super::*;

    /// What is known about one file (`io_stat_t`): 40 bytes.
    #[repr(C)]
    pub struct Stat {
        /// What kind of entry it is; the bits depend on the device.
        pub mode: c_uint,
        pub attr: c_uint,
        /// Size in bytes (the low 32 bits).
        pub size: c_uint,
        pub ctime: [u8; 8],
        pub atime: [u8; 8],
        pub mtime: [u8; 8],
        pub hisize: c_uint,
    }

    /// One entry of a folder (`io_dirent_t`): 300 bytes, on cache lines of its own (64
    /// bytes each), because the I/O processor writes it straight into memory.
    #[repr(C, align(64))]
    pub struct DirEntry {
        pub stat: Stat,
        /// The name, NUL-terminated.
        pub name: [u8; 256],
        pub unknown: c_uint,
    }

    /// `Stat::mode`: the entry is a folder (`FIO_SO_IFDIR`; a memory card's
    /// `sceMcFileAttrSubdir` is the same bit).
    pub const FIO_SO_IFDIR: c_uint = 0x0020;

    unsafe extern "C" {
        /// Opens a folder for listing. Returns a handle, or a negative error.
        pub fn fioDopen(name: *const c_char) -> c_int;
        pub fn fioDclose(fd: c_int) -> c_int;
        /// Fetches the next entry. More than 0: `entry` was filled in; 0: the end;
        /// negative: an error.
        pub fn fioDread(fd: c_int, entry: *mut DirEntry) -> c_int;
    }
}

/// The memory card (libmc; link with `-lmc`). Needs the IOP modules `rom0:SIO2MAN`,
/// `rom0:MCMAN` and `rom0:MCSERV`. The
/// declarations follow PS2SDK's `ee/rpc/memorycard/include/libmc.h`.
pub mod mc {
    use super::*;

    /// For [`mcInit`]: the drivers in the console's ROM (`MCMAN`/`MCSERV`).
    pub const MC_TYPE_MC: c_int = 0;
    /// What [`mcSync`] reports after [`mcGetInfo`]: 0 = the card that was there before,
    /// -1 = a formatted card put in since the last call (also the first call),
    /// -2 = an unformatted card, lower = no card or one that cannot be read.
    pub const MC_UNFORMATTED: c_int = -2;

    unsafe extern "C" {
        /// Connects to the card driver. Once. 0 on success.
        pub fn mcInit(kind: c_int) -> c_int;
        /// Asks about the card in `port` (0 = slot 1): its kind, its free room in
        /// clusters of 1024 bytes, and whether it is formatted. Only starts the
        /// question: the answers are in place after [`mcSync`], whose `result` says how
        /// it went (see [`MC_UNFORMATTED`]). 0 if the question was sent.
        pub fn mcGetInfo(
            port: c_int,
            slot: c_int,
            kind: *mut c_int,
            free: *mut c_int,
            format: *mut c_int,
        ) -> c_int;
        /// With `mode` 0: waits for the call sent last to be answered. With 1: does not
        /// wait, and returns 0 while the card is busy. Returns 1 when it is done; `result`
        /// then holds that call's own result.
        pub fn mcSync(mode: c_int, cmd: *mut c_int, result: *mut c_int) -> c_int;
        /// Opens a file (`/FOLDER/name`); `mode` is the C library's `open` flags. The
        /// result is a handle, or negative. (Like all of these, it only sends the call:
        /// 0 if it was sent, the result from [`mcSync`].)
        pub fn mcOpen(port: c_int, slot: c_int, name: *const c_char, mode: c_int) -> c_int;
        /// Closes a file, writing what the driver still held back.
        pub fn mcClose(fd: c_int) -> c_int;
        /// Moves the position; `origin` 0 = from the start, 2 = from the end. The result
        /// is the new position.
        pub fn mcSeek(fd: c_int, offset: c_int, origin: c_int) -> c_int;
        /// Reads into `buffer`, which must have cache lines (64 bytes) of its own and be
        /// left alone until the call is done. The result is how many bytes came.
        pub fn mcRead(fd: c_int, buffer: *mut c_void, size: c_int) -> c_int;
        /// Writes from `buffer`, which must stay unchanged until the call is done. The
        /// result is how many bytes were written.
        pub fn mcWrite(fd: c_int, buffer: *const c_void, size: c_int) -> c_int;
        /// Creates a folder.
        pub fn mcMkDir(port: c_int, slot: c_int, name: *const c_char) -> c_int;
        /// Deletes a file (`/FOLDER/name`). The result is -4 if there is none.
        pub fn mcDelete(port: c_int, slot: c_int, name: *const c_char) -> c_int;
    }
}

/// Talking to the I/O processor (IOP), the second CPU that runs the device drivers.
pub mod sif {
    use super::*;
    unsafe extern "C" {
        /// Starts the remote-call link to the IOP. Safe to call more than once.
        /// (PS2SDK's header maps the name `SifInitRpc` to this symbol.)
        #[link_name = "sceSifInitRpc"]
        pub fn SifInitRpc(mode: c_int);
        /// Loads and starts a driver module on the IOP. Returns its id, or a negative error.
        pub fn SifLoadModule(path: *const c_char, arg_len: c_int, args: *const c_char) -> c_int;
    }
}

/// Controllers (libpad). Needs the IOP modules `rom0:SIO2MAN` and `rom0:PADMAN`.
pub mod pad {
    use super::*;

    /// What the controller reports. Layout fixed by the pad driver (32 bytes).
    #[repr(C, packed)]
    #[derive(Clone, Copy)]
    pub struct ButtonStatus {
        /// 0 when the data is valid.
        pub ok: u8,
        pub mode: u8,
        /// One bit per button, 0 = pressed.
        pub buttons: u16,
        pub right_x: u8,
        pub right_y: u8,
        pub left_x: u8,
        pub left_y: u8,
        /// Pressure of each button on a DualShock 2 (0 = not touched, 255 = pressed hard),
        /// in the order right, left, up, down, △, ○, ✕, □, L1, R1, L2, R2; then 12
        /// reserved bytes. Only filled in once the controller is in pressure mode
        /// ([`padEnterPressMode`]): the low four bits of `mode` are then 9.
        pub pressures: [u8; 24],
    }

    /// Controller is not plugged in.
    pub const STATE_DISCONNECTED: c_int = 0;
    /// Plugged in and ready, digital-only controller.
    pub const STATE_FIND_CTP1: c_int = 2;
    /// Plugged in and ready.
    pub const STATE_STABLE: c_int = 6;
    /// Busy carrying out a request (a change of mode, a motor set-up).
    pub const STATE_EXECCMD: c_int = 5;
    pub const STATE_ERROR: c_int = 7;
    /// [`padGetReqState`]: the last request is still being carried out.
    pub const REQUEST_BUSY: u8 = 2;
    pub const MODE_TABLE: c_int = 4;
    /// Analog mode (sticks report positions).
    pub const MODE_DUALSHOCK: c_int = 1;
    /// The player cannot switch the mode back with the ANALOG button.
    pub const MODE_LOCK: c_int = 3;

    unsafe extern "C" {
        pub fn padInit(mode: c_int) -> c_int;
        /// `area`: 256 bytes, 64-byte aligned, must stay alive while the port is open.
        pub fn padPortOpen(port: c_int, slot: c_int, area: *mut c_void) -> c_int;
        pub fn padGetState(port: c_int, slot: c_int) -> c_int;
        /// Returns non-zero on success.
        pub fn padRead(port: c_int, slot: c_int, data: *mut ButtonStatus) -> u8;
        /// With `info` = [`MODE_TABLE`] and `index` = -1: how many modes the controller
        /// has (0 for a digital-only one).
        pub fn padInfoMode(port: c_int, slot: c_int, info: c_int, index: c_int) -> c_int;
        /// Asks the controller to switch mode; the driver carries it out over the next
        /// frames. Returns non-zero if the request was accepted.
        pub fn padSetMainMode(port: c_int, slot: c_int, mode: c_int, lock: c_int) -> c_int;
        /// How the last request (mode, pressure, motor set-up) went: 0 = done,
        /// 1 = failed, [`REQUEST_BUSY`] = still at it. One request at a time.
        pub fn padGetReqState(port: c_int, slot: c_int) -> u8;
        /// 1 if the controller has pressure-sensitive buttons (a DualShock 2).
        pub fn padInfoPressMode(port: c_int, slot: c_int) -> c_int;
        /// Asks the controller to report button pressures. Non-zero if accepted.
        pub fn padEnterPressMode(port: c_int, slot: c_int) -> c_int;
        /// With `actuator` = -1 and `command` = 0: how many motors the controller has.
        pub fn padInfoAct(port: c_int, slot: c_int, actuator: c_int, command: c_int) -> u8;
        /// Says which byte of [`padSetActDirect`]'s data drives which motor: `[0, 1,
        /// 0xff, 0xff, 0xff, 0xff]` puts the small motor in byte 0 and the large one in
        /// byte 1. Once per plugged-in controller. Non-zero if accepted.
        pub fn padSetActAlign(port: c_int, slot: c_int, align: *const c_char) -> c_int;
        /// Sets the motors: byte 0 = small motor (0 or 1), byte 1 = large motor (0-255),
        /// after the layout given to [`padSetActAlign`]. Non-zero on success.
        pub fn padSetActDirect(port: c_int, slot: c_int, data: *const c_char) -> c_int;
    }
}
