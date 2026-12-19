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

    vu0_against_fpu(&mut t);

    t.finish();
}

/// VU0 against the FPU: every function of `ps2_rt::vu0` with the glam maths it stands for,
/// on the same made-up inputs, and the largest difference found, in units in the last
/// place (1 = the two floats are neighbours). On PC and web both sides are glam, so 0.
/// On the console it also prints how many CPU cycles each side took for the same work.
fn vu0_against_fpu(t: &mut Checks) {
    use glam::{Affine3A, Mat4, Quat, Vec3, Vec3A};
    use ps2_rt::vu0::{self, TransformLayout};

    // Made-up numbers in -2..2, the same on every platform.
    let mut seed = 12345u32;
    let mut next = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / (1u32 << 24) as f32 * 4.0 - 2.0
    };
    let mut vec3 = move || Vec3::new(next(), next(), next());
    // Distance between two floats in units in the last place.
    let ulps = |a: f32, b: f32| {
        let key = |x: f32| {
            let bits = x.to_bits() as i32;
            if bits < 0 {
                -((bits & 0x7FFF_FFFF) as i64)
            } else {
                bits as i64
            }
        };
        (key(a) - key(b)).unsigned_abs()
    };
    let most = |a: &[f32], b: &[f32]| {
        a.iter()
            .zip(b)
            .map(|(a, b)| ulps(*a, *b))
            .max()
            .unwrap_or(0)
    };

    let (mut matrices, mut affines, mut points, mut normals, mut parts) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for _ in 0..64 {
        let (scale, rotation, translation) = (vec3(), Quat::from_scaled_axis(vec3()), vec3() * 8.0);
        matrices.push(Mat4::from_scale_rotation_translation(
            scale,
            rotation,
            translation,
        ));
        affines.push(Affine3A::from_scale_rotation_translation(
            scale,
            rotation,
            translation,
        ));
        parts.push(TransformLayout {
            translation,
            rotation,
            scale,
        });
        points.push(vec3() * 4.0);
        normals.push(vec3().normalize_or_zero());
    }
    let (matrices, affines, points, normals, parts) =
        bb((matrices, affines, points, normals, parts));

    let mut worst = [0u64; 7];
    for i in 0..64 {
        let (a, b) = (&matrices[i], &matrices[(i + 1) % 64]);
        let (x, y) = (&affines[i], &affines[(i + 7) % 64]);
        let v = points[i].extend(1.0);
        worst[0] = worst[0].max(most(
            &vu0::mat4_mul_mat4(a, b).to_cols_array(),
            &(*a * *b).to_cols_array(),
        ));
        worst[1] = worst[1].max(most(
            &vu0::mat4_mul_vec4(a, v).to_array(),
            &(*a * v).to_array(),
        ));
        let (vu, fpu) = (vu0::affine_mul_affine(x, y), *x * *y);
        worst[2] = worst[2].max(most(&vu.to_cols_array(), &fpu.to_cols_array()));
        let p = Vec3A::from(points[i]);
        worst[3] = worst[3].max(most(
            &vu0::affine_transform_point3a(x, p).to_array(),
            &x.transform_point3a(p).to_array(),
        ));
        let child = &parts[(i + 3) % 64];
        let fpu = *x
            * Affine3A::from_scale_rotation_translation(
                child.scale,
                child.rotation,
                child.translation,
            );
        worst[4] = worst[4].max(most(
            &vu0::transform_compose(x, child).to_cols_array(),
            &fpu.to_cols_array(),
        ));
        let n = Vec3A::from(normals[i]);
        worst[5] = worst[5].max(most(
            &vu0::vec3a_cross(p, n).to_array(),
            &p.cross(n).to_array(),
        ));
        let mix = (i as f32) / 64.0;
        let (vp, vn) = vu0::skin_point_normal(a, Some((b, mix)), points[i], normals[i]);
        let fp = a.transform_point3(points[i]) * mix + b.transform_point3(points[i]) * (1.0 - mix);
        let fnormal =
            a.transform_vector3(normals[i]) * mix + b.transform_vector3(normals[i]) * (1.0 - mix);
        let (op, on) = vu0::skin_point_normal(a, None, points[i], normals[i]);
        worst[6] = worst[6]
            .max(most(&vp.to_array(), &fp.to_array()))
            .max(most(&vn.to_array(), &fnormal.to_array()))
            .max(most(
                &op.to_array(),
                &a.transform_point3(points[i]).to_array(),
            ))
            .max(most(
                &on.to_array(),
                &a.transform_vector3(normals[i]).to_array(),
            ));
    }
    let names = [
        "mat4*mat4",
        "mat4*vec4",
        "affine*affine",
        "affine point",
        "parent*transform",
        "cross",
        "skin",
    ];
    let mut line = String::new();
    for (name, w) in names.iter().zip(worst) {
        line += &format!(" {name} {w},");
    }
    println!(
        "VU0 vs FPU ({}), largest difference in units in the last place:{}",
        if vu0::ON_VU0 {
            "VU0 on the console"
        } else {
            "glam on both sides here"
        },
        line.trim_end_matches(',')
    );
    // Both round towards zero and in the same order: expected 0. A few units would still
    // be harmless for drawing; more means an instruction or its order is wrong.
    t.check("VU0 agrees with the FPU", worst.iter().all(|w| *w <= 4));
    let mut out = Vec::new();
    vu0::mat4_mul_points(&matrices[0], &points, &mut out);
    t.check(
        "VU0 points into clip space",
        out.iter()
            .zip(&points)
            .all(|(o, p)| most(&o.to_array(), &(matrices[0] * p.extend(1.0)).to_array()) <= 4),
    );

    // How long the same work takes on each (console only: a PC says nothing about it).
    // Both sides of a pair run the same loop: each input goes through `bb` (the compiler
    // cannot know it, so it cannot move the work out of the loop or out of the timed
    // part) and each whole result goes through `bb` (so no part of it can be left out).
    if vu0::ON_VU0 {
        let time = |work: &mut dyn FnMut(usize)| {
            let start = ps2_rt::time::cycles();
            for i in 0..64 {
                work(bb(i));
            }
            ps2_rt::time::cycles().wrapping_sub(start)
        };
        let fpu = time(&mut |i| {
            bb(*bb(&matrices[i]) * *bb(&matrices[63 - i]));
        });
        let vu = time(&mut |i| {
            bb(vu0::mat4_mul_mat4(bb(&matrices[i]), bb(&matrices[63 - i])));
        });
        println!("64 mat4*mat4: FPU {fpu} cycles, VU0 {vu} cycles");
        let fpu = time(&mut |i| {
            let (parent, child) = (bb(&affines[i]), bb(&parts[i]));
            bb(*parent
                * Affine3A::from_scale_rotation_translation(
                    child.scale,
                    child.rotation,
                    child.translation,
                ));
        });
        let vu = time(&mut |i| {
            bb(vu0::transform_compose(bb(&affines[i]), bb(&parts[i])));
        });
        // The rotation matrix alone (made on the FPU on both sides), to tell its share.
        let rotation = time(&mut |i| {
            bb(glam::Mat3A::from_quat(bb(&parts[i]).rotation));
        });
        println!(
            "64 parent*transform: FPU {fpu} cycles, VU0 {vu} cycles (of which the rotation matrix on the FPU {rotation})"
        );
        let fpu = time(&mut |i| {
            let (a, b, p, n, mix) = (
                bb(&matrices[i]),
                bb(&matrices[63 - i]),
                bb(points[i]),
                bb(normals[i]),
                bb(0.5),
            );
            bb((
                a.transform_point3(p) * mix + b.transform_point3(p) * (1.0 - mix),
                a.transform_vector3(n) * mix + b.transform_vector3(n) * (1.0 - mix),
            ));
        });
        let vu = time(&mut |i| {
            bb(vu0::skin_point_normal(
                bb(&matrices[i]),
                Some((bb(&matrices[63 - i]), bb(0.5))),
                bb(points[i]),
                bb(normals[i]),
            ));
        });
        println!("64 two-bone skin vertices: FPU {fpu} cycles, VU0 {vu} cycles");
        let mut out = Vec::with_capacity(64);
        let clip = |work: &mut dyn FnMut()| {
            let start = ps2_rt::time::cycles();
            work();
            ps2_rt::time::cycles().wrapping_sub(start)
        };
        let fpu = clip(&mut || {
            out.clear();
            out.extend(
                bb(&points)
                    .iter()
                    .map(|p| *bb(&matrices[0]) * p.extend(1.0)),
            );
            bb(&out);
        });
        let vu = clip(&mut || {
            out.clear();
            vu0::mat4_mul_points(bb(&matrices[0]), bb(&points), &mut out);
            bb(&out);
        });
        println!("64 points into clip space: FPU {fpu} cycles, VU0 {vu} cycles");
    }
}
