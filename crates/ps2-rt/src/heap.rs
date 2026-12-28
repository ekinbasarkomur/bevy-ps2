//! The heap, with the same size limit on every platform.
//!
//! A PS2 has 32 MiB of RAM. The first megabyte belongs to the BIOS kernel, the program's own
//! code and data come next, and the stack sits at the top. What is left is the heap:
//!
//! ```text
//! 32 MiB total = 1 MiB kernel + up to 4 MiB program + 1 MiB stack and margin + 26 MiB heap
//! ```
//!
//! [`LIMIT`] is that 26 MiB. The allocator refuses to go past it on the PS2, on a PC and on
//! the web alike, so a game that fits on one fits on all. (`./x` checks the other half: that
//! the PS2 program is no larger than [`PROGRAM_LIMIT`].)
//!
//! On a PC and on the web the limit can be raised for trying things a PS2 could not hold
//! (larger models, say): `PS2_RAM_MB=64 ./x pc game --run`, or `?ram=64` in the page's
//! address. The number is the machine's whole RAM in megabytes, of which the heap gets all
//! but the 6 MiB above. The default is a PS2's 32, and a build run with anything else says
//! so when it starts: what fits then proves nothing about the console. Video memory is not
//! part of the heap and has a setting of its own (`PS2_VRAM_MB`, see `ps2_gs::host`).
use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Most bytes the heap may hold at once.
pub const LIMIT: usize = 26 * 1024 * 1024;
/// Largest PS2 program (code + data) the memory budget allows for.
pub const PROGRAM_LIMIT: usize = 4 * 1024 * 1024;

// Plain load-then-store is enough: allocation happens on one thread on every platform, and
// the PS2 has no atomic read-modify-write instructions.
static USED: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static REPORTED: AtomicBool = AtomicBool::new(false);
/// The limit in force. Only ever changed off-console, before the game starts.
static NOW: AtomicUsize = AtomicUsize::new(LIMIT);

/// Megabytes of RAM a PS2 has.
pub const PS2_RAM_MB: usize = 32;

/// Most bytes the heap may hold at once right now: [`LIMIT`] unless it was changed.
pub fn limit() -> usize {
    NOW.load(Ordering::Relaxed)
}

/// PC and web: pretends the machine has `megabytes` of RAM instead of a PS2's 32 (never
/// less: a game must at least get what the console gives it). Call before the game starts.
#[cfg(not(target_arch = "mips64"))]
pub fn set_ram_megabytes(megabytes: usize) {
    let megabytes = megabytes.clamp(PS2_RAM_MB, 1024);
    NOW.store(
        LIMIT + (megabytes - PS2_RAM_MB) * 1024 * 1024,
        Ordering::Relaxed,
    );
    if megabytes != PS2_RAM_MB {
        crate::println!(
            "RAM limit set to {megabytes} MB (a PS2 has {PS2_RAM_MB}): what fits now may not fit on the console"
        );
    }
}

/// Bytes currently allocated through Rust (`Box`, `Vec`, ...).
pub fn used() -> usize {
    USED.load(Ordering::Relaxed)
}

/// The most bytes ever allocated at once since the program started.
pub fn peak() -> usize {
    PEAK.load(Ordering::Relaxed)
}

/// Records that a block of `before` bytes became one of `after` bytes.
///
/// A PS2 program allocates from one thread, and its CPU has no instruction to add to a
/// shared number in one step; a PC program (the test harness, for one) may allocate from
/// several threads at once, and there the count must not lose an update.
fn count(before: usize, after: usize) {
    #[cfg(target_has_atomic = "ptr")]
    {
        let used = USED.fetch_add(after, Ordering::Relaxed) + after;
        USED.fetch_sub(before, Ordering::Relaxed);
        PEAK.fetch_max(used.saturating_sub(before), Ordering::Relaxed);
    }
    #[cfg(not(target_has_atomic = "ptr"))]
    {
        let used = used() - before + after;
        USED.store(used, Ordering::Relaxed);
        if used > peak() {
            PEAK.store(used, Ordering::Relaxed);
        }
    }
}

// PC: threads that are not the game's (see `uncounted_thread`).
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
std::thread_local! {
    static UNCOUNTED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// PC: from now on, what this thread allocates is not the game's: it neither counts
/// against the limit nor shows in [`used`]. For the threads that stand in for hardware a
/// console has outside its RAM: the window that is the TV, the sound device's callback.
/// Such a thread must free what it allocated itself, and nothing the game allocated.
#[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
pub fn uncounted_thread() {
    UNCOUNTED.with(|flag| flag.set(true));
}

/// Whether the calling thread's allocations are left out of the count.
#[inline]
fn uncounted() -> bool {
    #[cfg(not(any(target_arch = "mips64", target_arch = "wasm32")))]
    return UNCOUNTED.with(|flag| flag.get());
    #[cfg(any(target_arch = "mips64", target_arch = "wasm32"))]
    false
}

struct Heap;

unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if uncounted() {
            return unsafe { raw::alloc(layout) };
        }
        let used = used() + layout.size();
        if used > limit() {
            // Say why, once: what follows is Rust's generic "memory allocation failed" abort.
            if !REPORTED.swap_plain(true) {
                crate::println!(
                    "OUT OF MEMORY: {} bytes requested with {} of {} in use.{}",
                    layout.size(),
                    used - layout.size(),
                    limit(),
                    if limit() == LIMIT {
                        " A PS2 has no more."
                    } else {
                        ""
                    }
                );
            }
            return core::ptr::null_mut();
        }
        let ptr = unsafe { raw::alloc(layout) };
        if !ptr.is_null() {
            count(0, layout.size());
        }
        ptr
    }

    // Not inlined: a game has thousands of places where something is dropped.
    #[inline(never)]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { raw::dealloc(ptr, layout) };
        if !uncounted() {
            count(layout.size(), 0);
        }
    }

    /// Growing a `Vec` asks for this. The default would allocate a new block, copy and
    /// free; the C library can often just extend the block where it is.
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if uncounted() {
            return unsafe { raw::realloc(ptr, layout, new_size) };
        }
        let used = used() - layout.size() + new_size;
        if used > limit() {
            return core::ptr::null_mut();
        }
        let moved = unsafe { raw::realloc(ptr, layout, new_size) };
        if !moved.is_null() {
            count(layout.size(), new_size);
        }
        moved
    }
}

#[global_allocator]
static HEAP: Heap = Heap;

/// `AtomicBool::swap` needs compare-and-swap hardware the PS2 lacks; this is the same thing
/// for a single thread.
trait SwapPlain {
    fn swap_plain(&self, value: bool) -> bool;
}

impl SwapPlain for AtomicBool {
    fn swap_plain(&self, value: bool) -> bool {
        let old = self.load(Ordering::Relaxed);
        self.store(value, Ordering::Relaxed);
        old
    }
}

/// Where the memory really comes from.
mod raw {
    use core::alloc::Layout;

    /// PS2: newlib's heap, set up by PS2SDK's startup code. `memalign` honours any
    /// power-of-two alignment and its pointers can be `free`d.
    #[cfg(target_arch = "mips64")]
    pub unsafe fn alloc(layout: Layout) -> *mut u8 {
        unsafe { ps2_sys::libc::memalign(layout.align() as u32, layout.size() as u32) as *mut u8 }
    }

    #[cfg(target_arch = "mips64")]
    pub unsafe fn dealloc(ptr: *mut u8, _layout: Layout) {
        unsafe { ps2_sys::libc::free(ptr.cast()) }
    }

    /// PS2: the C library's `realloc` keeps alignments up to 16 bytes, which covers nearly
    /// everything; for larger ones (DMA buffers aligned to 64) a new block is made.
    #[cfg(target_arch = "mips64")]
    pub unsafe fn realloc(ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if layout.align() <= 16 {
            return unsafe { ps2_sys::libc::realloc(ptr.cast(), new_size as u32) as *mut u8 };
        }
        let new = unsafe { alloc(Layout::from_size_align_unchecked(new_size, layout.align())) };
        if !new.is_null() {
            unsafe {
                core::ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
                dealloc(ptr, layout);
            }
        }
        new
    }

    #[cfg(not(target_arch = "mips64"))]
    pub unsafe fn realloc(ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        unsafe { std::alloc::GlobalAlloc::realloc(&std::alloc::System, ptr, layout, new_size) }
    }

    // The C library guards its heap with a lock, and its lock asks the kernel four times
    // per allocation (who am I, wait, who am I, signal). These two replace it: switching
    // interrupts off for the moment keeps every other thread out just as well, and costs
    // two instructions. Calls can nest, so the depth is counted.
    #[cfg(target_arch = "mips64")]
    static mut LOCK_DEPTH: u32 = 0;
    #[cfg(target_arch = "mips64")]
    static mut INTERRUPTS_WERE_ON: bool = false;

    #[cfg(target_arch = "mips64")]
    #[unsafe(no_mangle)]
    extern "C" fn __malloc_lock(_reent: *mut core::ffi::c_void) {
        unsafe {
            let were_on = ps2_sys::kernel::DIntr() != 0;
            if LOCK_DEPTH == 0 {
                INTERRUPTS_WERE_ON = were_on;
            }
            LOCK_DEPTH += 1;
        }
    }

    #[cfg(target_arch = "mips64")]
    #[unsafe(no_mangle)]
    extern "C" fn __malloc_unlock(_reent: *mut core::ffi::c_void) {
        unsafe {
            LOCK_DEPTH -= 1;
            if LOCK_DEPTH == 0 && INTERRUPTS_WERE_ON {
                ps2_sys::kernel::EIntr();
            }
        }
    }

    #[cfg(not(target_arch = "mips64"))]
    pub unsafe fn alloc(layout: Layout) -> *mut u8 {
        unsafe { std::alloc::GlobalAlloc::alloc(&std::alloc::System, layout) }
    }

    #[cfg(not(target_arch = "mips64"))]
    pub unsafe fn dealloc(ptr: *mut u8, layout: Layout) {
        unsafe { std::alloc::GlobalAlloc::dealloc(&std::alloc::System, ptr, layout) }
    }
}
