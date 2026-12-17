//! Global allocator on top of newlib's heap, which PS2SDK's crt0 has already set up.
//! `memalign` honours any power-of-two alignment and its pointers can be `free`d.
use core::alloc::{GlobalAlloc, Layout};

struct Heap;

unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { ps2_sys::libc::memalign(layout.align() as u32, layout.size() as u32) as *mut u8 }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        unsafe { ps2_sys::libc::free(ptr.cast()) }
    }
}

#[global_allocator]
static HEAP: Heap = Heap;

/// Bytes currently allocated on the heap (Rust and C allocations together).
pub fn used() -> usize {
    unsafe { ps2_sys::libc::mallinfo().uordblks as usize }
}
