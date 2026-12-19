//! Checks that the basics behave on the real console: integers, hardware floats,
//! the heap, formatting and atomics. Run with `./x ps2 selftest --test` (or `pc`, or `web`).
#![no_std]
// The checks compare a value with itself and spell out a number close to pi on purpose:
// they test the CPU's arithmetic and the formatter, not the code's style.
#![allow(clippy::eq_op, clippy::approx_constant)]
extern crate alloc;

use alloc::{boxed::Box, format, string::String, vec::Vec};
use core::hint::black_box as bb;
use portable_atomic::{AtomicU32, AtomicU64, Ordering};
use ps2_rt::{float, println, test::Checks};

ps2_rt::entry!(main);

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn fib(n: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a.wrapping_add(b));
    }
    a
}

fn main() {
    println!("selftest");
    let mut t = Checks::new();

    // Integers: 64-bit and 128-bit maths (the CPU has no 64-bit multiply/divide instruction).
    t.check("u64 add (fib 50)", fib(bb(50)) == 12_586_269_025);
    t.check(
        "u64 mul",
        bb(3_000_000_007u64) * bb(5_000_000_011u64) == 15_000_000_068_000_000_077,
    );
    t.check(
        "u64 div/rem",
        bb(15_000_000_068_000_000_077u64) / bb(5_000_000_011) == 3_000_000_007
            && bb(1_000_000_007u64) % bb(1000) == 7,
    );
    t.check(
        "i64 negative div",
        bb(-7_000_000_000i64) / bb(2) == -3_500_000_000,
    );
    t.check(
        "u128 mul",
        bb(u64::MAX as u128) * bb(3) == 55_340_232_221_128_654_845,
    );
    t.check("u32 div by variable", bb(1_000_000u32) / bb(7) == 142_857);

    // Floats: these go through ps2_rt::float, i.e. the hardware FPU.
    let (a, b) = (bb(1.5f32), bb(2.25f32));
    t.check("f32 add", a + b == 3.75);
    t.check("f32 sub", a - b == -0.75);
    t.check("f32 mul", a * b == 3.375);
    t.check("f32 div", bb(9.0f32) / bb(4.0) == 2.25);
    t.check("f32 sqrt", float::sqrt(bb(144.0)) == 12.0);
    t.check("f32 compare", a < b && b > a && a <= a && a != b);
    t.check("f32 -> i32", (bb(-3.75f32)) as i32 == -3);
    t.check("i32 -> f32", bb(7i32) as f32 == 7.0);
    t.check(
        "f32 min/max",
        bb(1.0f32).max(bb(2.0)) == 2.0 && bb(1.0f32).min(bb(2.0)) == 1.0,
    );
    let mut sum = 0.0f32;
    for i in 0..100 {
        sum += i as f32 * 0.5;
    }
    t.check("f32 loop sum", sum == 2475.0);
    t.check("f64 (software) mul", bb(1.5f64) * bb(2.0) == 3.0);

    // Heap and formatting.
    let boxed = Box::new(bb(42u32));
    t.check("Box", *boxed == 42);
    let v: Vec<u32> = (0..1000).collect();
    t.check("Vec 1000 sum", v.iter().sum::<u32>() == 499_500);
    let mut s = String::from("ps");
    s.push('2');
    t.check("String", s == "ps2");
    t.check(
        "format! int/float",
        format!("{} {:.2}", bb(-17), bb(3.14159f32)) == "-17 3.14",
    );
    #[repr(align(64))]
    #[allow(dead_code)] // Only its address is looked at.
    struct Aligned([u8; 64]);
    let al = Box::new(Aligned([0; 64]));
    t.check(
        "64-byte aligned alloc",
        (&*al as *const Aligned as usize) % 64 == 0,
    );

    // Atomics (interrupts-off critical section underneath).
    let x = AtomicU32::new(5);
    x.fetch_add(3, Ordering::SeqCst);
    t.check("AtomicU32", x.load(Ordering::SeqCst) == 8);
    for _ in 0..10 {
        COUNTER.fetch_add(1 << 33, Ordering::Relaxed);
    }
    t.check("AtomicU64", COUNTER.load(Ordering::Relaxed) == 10 << 33);
    t.check(
        "compare_exchange",
        x.compare_exchange(8, 9, Ordering::SeqCst, Ordering::SeqCst) == Ok(8),
    );

    // The layout of Bevy's `Transform` (patched to `#[repr(C)]`, see
    // patches/bevy_transform/PATCH.md): on the console each field starts on a 16-byte
    // boundary, so vector-unit code can load it with one quadword load. On PC and web the
    // numbers are printed for comparison; glam may use other types there.
    {
        use bevy_transform::components::Transform;
        use core::mem::{align_of, offset_of, size_of};
        let (size, align) = (size_of::<Transform>(), align_of::<Transform>());
        let translation = offset_of!(Transform, translation);
        let rotation = offset_of!(Transform, rotation);
        let scale = offset_of!(Transform, scale);
        println!(
            "Transform: size {size} align {align}, translation at {translation}, rotation at {rotation}, scale at {scale}"
        );
        t.check(
            "Transform layout",
            (size, align, translation, rotation, scale) == (48, 16, 0, 16, 32),
        );
    }

    t.finish();
}
