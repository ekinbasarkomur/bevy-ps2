//! `f32` arithmetic on the PS2's hardware FPU.
//!
//! The PS2's FPU is single-precision only and not IEEE 754: no NaN, no infinity
//! (results clamp to ±MAX), no denormals. Because of that the compiler does not
//! emit `add.s`/`mul.s`… for this CPU; it calls software routines named
//! `__addsf3`, `__mulsf3`… (hundreds of cycles each).
//!
//! This module defines those routines itself, as one hardware instruction each.
//! The linker picks these over the software ones, so every `a * b` in Rust becomes
//! a short call to `mul.s`, with the same results as C code built by the PS2 GCC.
//! (Approach learned from the MIT-licensed ps2-rust project; see NOTICE.md.)
//!
//! `f64` has no hardware at all: it works, but in slow software. Avoid it.
//!
//! On PC and web only [`sqrt`] exists here; arithmetic is the machine's own IEEE `f32`. Results
//! can differ from the console in the last bit and for overflow or division by zero.
#[cfg(target_arch = "mips64")]
mod hardware {
    use core::arch::asm;

    macro_rules! fpu_op {
        ($name:ident, $symbol:ident, $ins:literal) => {
            #[inline(always)]
            pub fn $name(a: f32, b: f32) -> f32 {
                let r: f32;
                unsafe {
                    asm!(concat!($ins, " {r}, {a}, {b}"), r = out(freg) r, a = in(freg) a, b = in(freg) b,
                         options(pure, nomem, nostack));
                }
                r
            }

            #[unsafe(no_mangle)]
            extern "C" fn $symbol(a: f32, b: f32) -> f32 {
                $name(a, b)
            }
        };
    }

    fpu_op!(add, __addsf3, "add.s");
    fpu_op!(sub, __subsf3, "sub.s");
    fpu_op!(mul, __mulsf3, "mul.s");
    fpu_op!(div, __divsf3, "div.s");

    /// Square root on the FPU. Written as a raw instruction word because the PS2 encodes
    /// the operand in a different field than standard MIPS, and the Rust assembler would
    /// encode it the standard way. `0x460C0004` = `sqrt.s $f0, $f12`.
    #[inline(always)]
    pub fn sqrt(a: f32) -> f32 {
        let r: f32;
        unsafe {
            asm!(".word 0x460C0004", out("$f0") r, in("$f12") a, options(pure, nomem, nostack))
        };
        r
    }
}

#[cfg(target_arch = "mips64")]
pub use hardware::{add, div, mul, sqrt, sub};

/// Square root (PC and web).
#[cfg(not(target_arch = "mips64"))]
pub fn sqrt(a: f32) -> f32 {
    a.sqrt()
}
