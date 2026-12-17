//! What happens when the CPU itself refuses to go on: a read or write at an address that
//! does not exist, an instruction it does not know, and the like. Rust's own checks turn
//! most mistakes into panics long before that, but `unsafe` code and the stack can still
//! get there.
//!
//! Left alone, the console just stops with the last picture on screen. Here the fault is
//! caught and reported like a panic: what kind, where in the program, which address,
//! on the TV and to the development machine. Then the program ends with status 102.
//!
//! Also here: a guard at the end of the stack (see [`check_stack`]).
use core::ffi::c_void;

/// What the CPU said about the fault, saved by [`ps2_fault_stub`]: the return address,
/// the stack pointer, where the program was, the cause, and the address it could not use.
#[unsafe(no_mangle)]
static mut PS2_FAULT: [u32; 5] = [0; 5];

/// A stack for the report to run on: the program's own may be the thing that broke.
#[repr(C, align(16))]
struct ReportStack([u8; 16 * 1024]);
#[unsafe(no_mangle)]
static mut PS2_FAULT_STACK: ReportStack = ReportStack([0; 16 * 1024]);

// The kernel jumps here on a fault, still in its own privileged mode, with every register
// as the program left it except $k0 and $k1 (26 and 27), which are the kernel's to use.
// The stub notes what happened, then "returns" from the fault not to the instruction that
// failed but to the report below, on the spare stack.
core::arch::global_asm!(
    ".set push",
    ".set noreorder",
    ".set noat",
    ".globl ps2_fault_stub",
    "ps2_fault_stub:",
    "    lui   $26, %hi(PS2_FAULT)",
    "    addiu $26, $26, %lo(PS2_FAULT)",
    "    sw    $31, 0($26)", // return address
    "    sw    $29, 4($26)", // stack pointer
    "    mfc0  $27, $14",    // EPC: the instruction that failed
    "    sw    $27, 8($26)",
    "    mfc0  $27, $13", // Cause
    "    sw    $27, 12($26)",
    "    mfc0  $27, $8", // BadVAddr: the address it could not use
    "    sw    $27, 16($26)",
    "    lui   $27, %hi(ps2_fault_report)",
    "    addiu $27, $27, %lo(ps2_fault_report)",
    "    mtc0  $27, $14", // "return" to the report
    "    sync",
    "    lui   $29, %hi(PS2_FAULT_STACK + 16000)",
    "    addiu $29, $29, %lo(PS2_FAULT_STACK + 16000)",
    "    eret",
    "    nop",
    ".set pop",
);

unsafe extern "C" {
    fn ps2_fault_stub();
}

/// Runs after a fault, as ordinary program code again.
#[unsafe(no_mangle)]
extern "C" fn ps2_fault_report() -> ! {
    #[allow(static_mut_refs)]
    let [ra, sp, pc, cause, address] = unsafe { PS2_FAULT };
    let what = match cause >> 2 & 31 {
        1 => "write to read-only memory",
        2 => "read from an address that does not exist",
        3 => "write to an address that does not exist",
        4 => "read from a misaligned or forbidden address",
        5 => "write to a misaligned or forbidden address",
        6 => "jump to an address that does not exist",
        7 => "access to memory that is not there (bus error)",
        10 => "an instruction this CPU does not have",
        11 => "use of a part of the CPU that is switched off",
        12 => "integer overflow trap",
        13 => "trap instruction",
        _ => "unknown fault",
    };
    // The TV first: the network link may be what was running when the fault happened.
    crate::panic::on_screen(format_args!(
        "\n\n  FAULT: {what}\n  address {address:#010x}\n  at {pc:#010x} (called from {ra:#010x}), stack {sp:#010x}\n  (addr2line -e game.elf turns the two code addresses into lines)\n"
    ));
    crate::println!(
        "FAULT: {what}: address {address:#010x}, at {pc:#010x}, called from {ra:#010x}, stack {sp:#010x}"
    );
    crate::test::finish(102)
}

/// Catches CPU faults from here on. Called once at start-up.
pub(crate) fn install() {
    let stub = ps2_fault_stub as *const c_void;
    unsafe {
        for kind in 1..=3 {
            ps2_sys::kernel::SetVTLBRefillHandler(kind, stub);
        }
        for kind in (4..=7).chain(10..=13) {
            ps2_sys::kernel::SetVCommonHandler(kind, stub);
        }
        // The guard at the end of the stack: a pattern nothing should ever overwrite.
        GUARD = ps2_sys::kernel::EndOfHeap() as *mut u32;
        for i in 0..GUARD_WORDS {
            GUARD.add(i).write_volatile(PATTERN);
        }
    }
}

static mut GUARD: *mut u32 = core::ptr::null_mut();
const GUARD_WORDS: usize = 16;
const PATTERN: u32 = 0x57AC_6A8D;

/// Panics if the stack has reached its end (the guard there has been overwritten).
pub(crate) fn check_stack() {
    let intact = unsafe {
        GUARD.is_null() || (0..GUARD_WORDS).all(|i| GUARD.add(i).read_volatile() == PATTERN)
    };
    if !intact {
        // Put the guard back so that reporting does not trip over it again.
        unsafe { GUARD = core::ptr::null_mut() };
        panic!(
            "stack overflow: the program used more than its {} KB of stack (too deep a call chain, or a large array as a local variable; put large data in a Vec or a static)",
            crate::platform::STACK_LIMIT / 1024
        );
    }
}
