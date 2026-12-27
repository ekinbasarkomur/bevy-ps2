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
//! The compiler still thinks of `a * b` as a call, and keeps nothing in the registers a
//! call may change: around every operation it moves numbers to and fro. In a loop that
//! costs, use [`add`], [`sub`], [`mul`] and [`div`]: the same instruction and the same
//! result without the moving. (A ragdoll's rounds over its sticks, hinges and trunk took
//! 37 % less time with only the sticks' loop written so.)
//!
//! On PC and web arithmetic is the machine's own IEEE `f32`, here too. Results
//! can differ from the console in the last bit and for overflow or division by zero.
#[cfg(target_arch = "mips64")]
mod hardware {
    use core::arch::asm;

    macro_rules! fpu_op {
        ($name:ident, $symbol:ident, $ins:literal) => {
            /// Two numbers through one instruction of the console's FPU.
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

/// Adds two numbers (PC and web: the machine's own).
#[cfg(not(target_arch = "mips64"))]
#[inline(always)]
pub fn add(a: f32, b: f32) -> f32 {
    a + b
}

/// Subtracts `b` from `a` (PC and web: the machine's own).
#[cfg(not(target_arch = "mips64"))]
#[inline(always)]
pub fn sub(a: f32, b: f32) -> f32 {
    a - b
}

/// Multiplies two numbers (PC and web: the machine's own).
#[cfg(not(target_arch = "mips64"))]
#[inline(always)]
pub fn mul(a: f32, b: f32) -> f32 {
    a * b
}

/// Divides `a` by `b` (PC and web: the machine's own).
#[cfg(not(target_arch = "mips64"))]
#[inline(always)]
pub fn div(a: f32, b: f32) -> f32 {
    a / b
}

/// Square root (PC and web).
#[cfg(not(target_arch = "mips64"))]
pub fn sqrt(a: f32) -> f32 {
    a.sqrt()
}

/// Sine of an angle in radians, to about four decimal places.
///
/// ```
/// let quarter_turn = core::f32::consts::FRAC_PI_2;
/// assert!((ps2_rt::float::sin(quarter_turn) - 1.0).abs() < 0.001);
/// assert!(ps2_rt::float::cos(quarter_turn).abs() < 0.001);
/// ```
///
/// The usual maths library works these out in double precision, which the PS2 has no
/// hardware for: one call costs as much as dozens of ordinary operations. This uses only
/// `f32` arithmetic: the angle is folded into −π/2..π/2, where a short polynomial is accurate.
pub fn sin(angle: f32) -> f32 {
    use core::f32::consts::{PI, TAU};
    // Fold into −π..π, then into −π/2..π/2 using sin(π − x) = sin(x).
    let turns = angle * (1.0 / TAU);
    let mut x = (turns - round_to_int(turns)) * TAU;
    if x > PI / 2.0 {
        x = PI - x;
    } else if x < -PI / 2.0 {
        x = -PI - x;
    }
    let x2 = x * x;
    x * (1.0
        + x2 * (-0.166_666_55 + x2 * (0.008_333_216 + x2 * (-0.000_198_41 + x2 * 0.000_002_755_7))))
}

/// Cosine of an angle in radians (see [`sin`]).
pub fn cos(angle: f32) -> f32 {
    sin(angle + core::f32::consts::FRAC_PI_2)
}

/// The angle of the point (x, y) seen from the origin, in −π..π, to about three decimal places.
pub fn atan2(y: f32, x: f32) -> f32 {
    use core::f32::consts::{FRAC_PI_2, PI};
    let (ax, ay) = (x.abs(), y.abs());
    if ax == 0.0 && ay == 0.0 {
        return 0.0;
    }
    // atan of a ratio in 0..1, by a polynomial; the other octants follow by symmetry.
    let ratio = ax.min(ay) / ax.max(ay);
    let r2 = ratio * ratio;
    let mut angle = ratio
        * (0.999_866
            + r2 * (-0.330_299_5 + r2 * (0.180_141 + r2 * (-0.085_133 + r2 * 0.020_835_1))));
    if ay > ax {
        angle = FRAC_PI_2 - angle;
    }
    if x < 0.0 {
        angle = PI - angle;
    }
    if y < 0.0 { -angle } else { angle }
}

/// The whole number nearest to `v`, as a float (for values that fit an `i32`).
fn round_to_int(v: f32) -> f32 {
    (if v >= 0.0 { v + 0.5 } else { v - 0.5 }) as i32 as f32
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    #[test]
    fn fast_trigonometry_is_close_to_the_real_thing() {
        for i in -2000..2000 {
            let a = i as f32 * 0.01;
            assert!(
                (sin(a) - a.sin()).abs() < 2e-4,
                "sin({a}) = {} vs {}",
                sin(a),
                a.sin()
            );
            assert!((cos(a) - a.cos()).abs() < 2e-4, "cos({a})");
        }
        for (y, x) in [
            (0.0f32, 1.0f32),
            (1.0, 1.0),
            (1.0, 0.0),
            (1.0, -1.0),
            (0.0, -1.0),
            (-1.0, -1.0),
            (-1.0, 0.0),
            (-0.3, 2.0),
            (5.0, 0.1),
        ] {
            assert!(
                (atan2(y, x) - y.atan2(x)).abs() < 2e-3,
                "atan2({y}, {x}) = {} vs {}",
                atan2(y, x),
                y.atan2(x)
            );
        }
    }
}
