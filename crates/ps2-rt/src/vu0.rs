//! Vector maths on the PS2's vector unit 0 (VU0), with the same results everywhere else.
//!
//! The PS2's main CPU has a helper for maths on four numbers at once: VU0. Its 32
//! registers each hold four `f32` (x, y, z, w), and one instruction multiplies or adds all
//! four lanes. The CPU hands it instructions directly ("macro mode"), so a 4×4 matrix
//! product is 40 instructions (8 loads, 28 of maths, 4 stores) instead of 112 float
//! operations and their loads and stores.
//!
//! Every function here does one piece of glam maths. On the console it runs on VU0; on PC
//! and web it is the glam expression the engine used before, so PC and web results do not
//! change. Each function documents the glam expression it stands for.
//!
//! ```
//! use glam::{Mat4, Vec3, Vec4};
//! let turn = Mat4::from_rotation_y(0.5);
//! let moved = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
//! // The same as `moved * turn`, worked out on VU0 on the console.
//! let both = ps2_rt::vu0::mat4_mul_mat4(&moved, &turn);
//! assert_eq!(both, moved * turn);
//! assert_eq!(ps2_rt::vu0::mat4_mul_vec4(&both, Vec4::W), Vec4::new(1.0, 2.0, 3.0, 1.0));
//! ```
//!
//! # Why the types matter: `Vec3` and `Vec3A`
//! VU0 loads 16 bytes at once (`lqc2`), and only from an address that is a multiple of 16.
//! glam's `Vec4`, `Vec3A`, `Quat`, `Mat4`, `Mat3A` and `Affine3A` are laid out that way;
//! `Vec3` is 12 bytes with no such alignment, so a `Vec3` has to be copied into a `Vec4`
//! first. Functions here that take `Vec3` do that copy; the others load straight from
//! memory. `docs/vu0.md` has the pictures.
//!
//! # Rounding
//! Neither the FPU nor VU0 follows IEEE 754: both round towards zero, flush denormals to
//! zero and have no infinity or NaN. Each function here does its multiplications and
//! additions in the same order as glam does on the FPU, one rounding per step, so if VU0
//! and the FPU round the same way the results are identical bit for bit. Open sources do
//! not settle whether they always do; `examples/selftest` measures the largest difference
//! on a console.
//!
//! # One thread
//! VU0's registers belong to no one: the console's kernel does not save them when it
//! switches threads, as far as open sources show. Each function loads, computes and
//! stores within one block of instructions; call them from one thread (the game's), not
//! from two threads that can interrupt each other.
use glam::{Affine3A, Mat4, Quat, Vec3, Vec3A, Vec4};

/// Translation, rotation and scale laid out as Bevy's `Transform` is in this engine:
/// translation at byte 0, rotation at 16, scale at 32, 48 bytes in all. Each part starts
/// on a 16-byte boundary, so VU0 loads it straight from the entity's component.
///
/// (`bevy_ps2` patches `Transform` to `#[repr(C)]` and checks at compile time that the two
/// match; it hands its transforms to [`transform_compose`] as this type.)
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformLayout {
    /// Where it is, as in Bevy's `Transform`.
    pub translation: Vec3,
    /// Which way it is turned.
    pub rotation: Quat,
    /// How much bigger or smaller it is along each axis.
    pub scale: Vec3,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<TransformLayout>() == 48 && align_of::<TransformLayout>() == 16);
    assert!(offset_of!(TransformLayout, rotation) == 16);
    assert!(offset_of!(TransformLayout, scale) == 32);
};

/// Whether these functions run on VU0 here (the console) or on glam (PC, web).
pub const ON_VU0: bool = cfg!(target_arch = "mips64");

/// `a * b`.
#[inline]
pub fn mat4_mul_mat4(a: &Mat4, b: &Mat4) -> Mat4 {
    #[cfg(target_arch = "mips64")]
    return hardware::mat4_mul_mat4(a, b);
    #[cfg(not(target_arch = "mips64"))]
    return *a * *b;
}

/// `*m * v`.
#[inline]
pub fn mat4_mul_vec4(m: &Mat4, v: Vec4) -> Vec4 {
    #[cfg(target_arch = "mips64")]
    return hardware::mat4_mul_vec4(m, &v);
    #[cfg(not(target_arch = "mips64"))]
    return *m * v;
}

/// Appends `*m * p.extend(1.0)` to `out` for every point `p`: points into clip space, for
/// example. (The points are `Vec3`, so each is copied into a `Vec4` on the way.)
#[inline]
pub fn mat4_mul_points(m: &Mat4, points: &[Vec3], out: &mut alloc::vec::Vec<Vec4>) {
    out.extend(points.iter().map(|p| mat4_mul_vec4(m, p.extend(1.0))));
}

/// `*a * *b`.
#[inline]
pub fn affine_mul_affine(a: &Affine3A, b: &Affine3A) -> Affine3A {
    #[cfg(target_arch = "mips64")]
    return hardware::affine_mul_affine(a, b);
    #[cfg(not(target_arch = "mips64"))]
    return *a * *b;
}

/// `a.transform_point3a(p)`.
#[inline]
pub fn affine_transform_point3a(a: &Affine3A, p: Vec3A) -> Vec3A {
    #[cfg(target_arch = "mips64")]
    return hardware::affine_transform_point3a(a, &p);
    #[cfg(not(target_arch = "mips64"))]
    return a.transform_point3a(p);
}

/// A child's place in the world from its parent's and its own transform:
/// `*parent * Affine3A::from_scale_rotation_translation(child.scale, child.rotation,
/// child.translation)`, which is what Bevy's `GlobalTransform * Transform` is.
///
/// On the console the rotation matrix is made by glam on the FPU (the quaternion's terms
/// do not line up in lanes); scaling it and multiplying by the parent is done on VU0.
#[inline]
pub fn transform_compose(parent: &Affine3A, child: &TransformLayout) -> Affine3A {
    #[cfg(target_arch = "mips64")]
    return hardware::transform_compose(parent, child, &glam::Mat3A::from_quat(child.rotation));
    #[cfg(not(target_arch = "mips64"))]
    return *parent
        * Affine3A::from_scale_rotation_translation(
            child.scale,
            child.rotation,
            child.translation,
        );
}

/// `a.cross(b)`.
#[inline]
pub fn vec3a_cross(a: Vec3A, b: Vec3A) -> Vec3A {
    #[cfg(target_arch = "mips64")]
    return hardware::vec3a_cross(&a, &b);
    #[cfg(not(target_arch = "mips64"))]
    return a.cross(b);
}

/// One position and its surface direction carried by one or two bones, as a skinned mesh
/// is bent: with `first` alone,
/// `(first.transform_point3(position), first.transform_vector3(normal))`; with a second
/// bone and the first one's share `mix` (0..1), each is mixed:
/// `p * mix + second.transform_point3(position) * (1.0 - mix)`, and the same for the normal.
///
/// The position and normal are `Vec3`, so they are copied into an aligned block first; the
/// bone matrices are loaded straight from where they are.
#[inline]
pub fn skin_point_normal(
    first: &Mat4,
    second: Option<(&Mat4, f32)>,
    position: Vec3,
    normal: Vec3,
) -> (Vec3, Vec3) {
    #[cfg(target_arch = "mips64")]
    return hardware::skin_point_normal(first, second, position, normal);
    #[cfg(not(target_arch = "mips64"))]
    {
        let (mut p, mut n) = (
            first.transform_point3(position),
            first.transform_vector3(normal),
        );
        if let Some((b, mix)) = second {
            p = p * mix + b.transform_point3(position) * (1.0 - mix);
            n = n * mix + b.transform_vector3(normal) * (1.0 - mix);
        }
        (p, n)
    }
}

/// The instruction words for VU0 in macro mode, made at compile time.
///
/// The Rust assembler does not know the PS2's COP2 instructions, so they are written as
/// `.word`s, as `float.rs` does for `sqrt.s`. The encodings are those of GNU binutils'
/// R5900 assembler (`mips64r5900el-ps2-elf-as` of the ps2dev toolchain,
/// `opcodes/mips-opc.c`); the tests below hold them to words that assembler produced, and
/// the lanes each instruction works on follow PCSX2's VU interpreter (`pcsx2/VUops.cpp`).
///
/// Layout of an arithmetic instruction (COP2, "CO" bit set):
/// `010010 1 dest(4) ft(5) fs(5) fd(5) function(6)`, dest = which of x, y, z, w are
/// written (x is the high bit). Broadcast forms (`vmulx` ...) take one lane of `ft` for all
/// four; the lane is added to the function number.
#[cfg_attr(not(target_arch = "mips64"), allow(dead_code))]
mod enc {
    /// Lanes written (the `dest` field).
    pub const XYZ: u32 = 0b1110;
    pub const XYZW: u32 = 0b1111;
    /// The lane broadcast by `vmulx`, `vmuly`, ... .
    pub const X: u32 = 0;
    pub const Y: u32 = 1;
    pub const Z: u32 = 2;
    pub const W: u32 = 3;

    const COP2_CO: u32 = 0x12 << 26 | 1 << 25;

    /// `lqc2 $vf<vf>, offset($<base>)`: 16 bytes from an address that is a multiple of 16.
    pub const fn lqc2(vf: u32, offset: u16, base: u32) -> u32 {
        0x36 << 26 | base << 21 | vf << 16 | offset as u32
    }
    /// `sqc2 $vf<vf>, offset($<base>)`.
    pub const fn sqc2(vf: u32, offset: u16, base: u32) -> u32 {
        0x3E << 26 | base << 21 | vf << 16 | offset as u32
    }
    const fn special1(function: u32, dest: u32, fd: u32, fs: u32, ft: u32) -> u32 {
        COP2_CO | dest << 21 | ft << 16 | fs << 11 | fd << 6 | function
    }
    /// The second table: the function number is split over the `fd` field and the low
    /// two bits, under a function field of 0x3C..0x3F.
    const fn special2(op: u32, dest: u32, fs: u32, ft: u32) -> u32 {
        COP2_CO | dest << 21 | ft << 16 | fs << 11 | (op >> 2) << 6 | 0x3C | (op & 3)
    }
    /// `vadd.dest fd, fs, ft`: fd = fs + ft.
    pub const fn vadd(dest: u32, fd: u32, fs: u32, ft: u32) -> u32 {
        special1(0x28, dest, fd, fs, ft)
    }
    /// `vsub.dest fd, fs, ft`: fd = fs − ft (only for the encoding test).
    #[cfg(test)]
    pub const fn vsub(dest: u32, fd: u32, fs: u32, ft: u32) -> u32 {
        special1(0x2C, dest, fd, fs, ft)
    }
    /// `vmul.dest fd, fs, ft`: fd = fs × ft, lane by lane.
    pub const fn vmul(dest: u32, fd: u32, fs: u32, ft: u32) -> u32 {
        special1(0x2A, dest, fd, fs, ft)
    }
    /// `vadd<lane>.dest fd, fs, ft<lane>`: fd = fs + one lane of ft. With fs = vf0
    /// (0, 0, 0, 1), one lane of ft copied into the others.
    pub const fn vadd_bc(dest: u32, fd: u32, fs: u32, ft: u32, lane: u32) -> u32 {
        special1(lane, dest, fd, fs, ft)
    }
    /// `vmul<lane>.dest fd, fs, ft<lane>`: fd = fs × one lane of ft.
    pub const fn vmul_bc(dest: u32, fd: u32, fs: u32, ft: u32, lane: u32) -> u32 {
        special1(0x18 + lane, dest, fd, fs, ft)
    }
    /// `vopmula.xyz ACC, fs, ft`: ACC = (fs.y·ft.z, fs.z·ft.x, fs.x·ft.y).
    pub const fn vopmula(fs: u32, ft: u32) -> u32 {
        special2(0x2E, XYZ, fs, ft)
    }
    /// `vopmsub.xyz fd, fs, ft`: fd = ACC − (fs.y·ft.z, fs.z·ft.x, fs.x·ft.y).
    pub const fn vopmsub(fd: u32, fs: u32, ft: u32) -> u32 {
        special1(0x2E, XYZ, fd, fs, ft)
    }
    /// `vmula<lane>.dest ACC, fs, ft<lane>` (only for the encoding test of the second table).
    #[cfg(test)]
    pub const fn vmula_bc(dest: u32, fs: u32, ft: u32, lane: u32) -> u32 {
        special2(0x18 + lane, dest, fs, ft)
    }
}

/// Runs VU0 instruction words, given as `enc` expressions, with the operands given first
/// (pointers in fixed registers, which the words name by number).
#[cfg(target_arch = "mips64")]
macro_rules! vu0 {
    ([$($operand:tt)*] $($word:expr),+ $(,)?) => {
        core::arch::asm!(
            $(concat!(".word {}", nothing!($word)),)+
            $(const $word,)+
            $($operand)*
            options(nostack, preserves_flags)
        )
    };
}

/// Expands to nothing: lets `vu0!` repeat one `.word {}` per instruction.
#[cfg(target_arch = "mips64")]
macro_rules! nothing {
    ($ignored:expr) => {
        ""
    };
}

#[cfg(target_arch = "mips64")]
mod hardware {
    use super::TransformLayout;
    use super::enc::*;
    use core::mem::MaybeUninit;
    use glam::{Affine3A, Mat3A, Mat4, Vec3, Vec3A, Vec4};

    // Registers: $4..$7 are the first argument registers; the words below name them.
    const A: u32 = 4;
    const B: u32 = 5;
    const C: u32 = 6;
    const D: u32 = 7;

    pub fn mat4_mul_mat4(a: &Mat4, b: &Mat4) -> Mat4 {
        let mut out = MaybeUninit::<Mat4>::uninit();
        // vf1..4: a's columns; vf5..8: b's. Column j of the result is
        // ((a0·bj.x + a1·bj.y) + a2·bj.z) + a3·bj.w, glam's order; the sixteen products
        // first (vf9..24, four per column), then the sums, so no step waits for the last.
        unsafe {
            vu0!([in("$4") core::ptr::from_ref(a), in("$5") core::ptr::from_ref(b), in("$6") out.as_mut_ptr(),]
                lqc2(1, 0, A), lqc2(2, 16, A), lqc2(3, 32, A), lqc2(4, 48, A),
                lqc2(5, 0, B), lqc2(6, 16, B), lqc2(7, 32, B), lqc2(8, 48, B),
                vmul_bc(XYZW, 9, 1, 5, X), vmul_bc(XYZW, 13, 1, 6, X),
                vmul_bc(XYZW, 17, 1, 7, X), vmul_bc(XYZW, 21, 1, 8, X),
                vmul_bc(XYZW, 10, 2, 5, Y), vmul_bc(XYZW, 14, 2, 6, Y),
                vmul_bc(XYZW, 18, 2, 7, Y), vmul_bc(XYZW, 22, 2, 8, Y),
                vmul_bc(XYZW, 11, 3, 5, Z), vmul_bc(XYZW, 15, 3, 6, Z),
                vmul_bc(XYZW, 19, 3, 7, Z), vmul_bc(XYZW, 23, 3, 8, Z),
                vmul_bc(XYZW, 12, 4, 5, W), vmul_bc(XYZW, 16, 4, 6, W),
                vmul_bc(XYZW, 20, 4, 7, W), vmul_bc(XYZW, 24, 4, 8, W),
                vadd(XYZW, 9, 9, 10), vadd(XYZW, 13, 13, 14),
                vadd(XYZW, 17, 17, 18), vadd(XYZW, 21, 21, 22),
                vadd(XYZW, 9, 9, 11), vadd(XYZW, 13, 13, 15),
                vadd(XYZW, 17, 17, 19), vadd(XYZW, 21, 21, 23),
                vadd(XYZW, 9, 9, 12), vadd(XYZW, 13, 13, 16),
                vadd(XYZW, 17, 17, 20), vadd(XYZW, 21, 21, 24),
                sqc2(9, 0, C), sqc2(13, 16, C), sqc2(17, 32, C), sqc2(21, 48, C),
            );
            out.assume_init()
        }
    }

    pub fn mat4_mul_vec4(m: &Mat4, v: &Vec4) -> Vec4 {
        let mut out = MaybeUninit::<Vec4>::uninit();
        unsafe {
            vu0!([in("$4") core::ptr::from_ref(m), in("$5") core::ptr::from_ref(v), in("$6") out.as_mut_ptr(),]
                lqc2(1, 0, A), lqc2(2, 16, A), lqc2(3, 32, A), lqc2(4, 48, A),
                lqc2(5, 0, B),
                vmul_bc(XYZW, 6, 1, 5, X), vmul_bc(XYZW, 7, 2, 5, Y),
                vmul_bc(XYZW, 8, 3, 5, Z), vmul_bc(XYZW, 9, 4, 5, W),
                vadd(XYZW, 6, 6, 7), vadd(XYZW, 6, 6, 8), vadd(XYZW, 6, 6, 9),
                sqc2(6, 0, C),
            );
            out.assume_init()
        }
    }

    pub fn affine_mul_affine(a: &Affine3A, b: &Affine3A) -> Affine3A {
        let mut out = MaybeUninit::<Affine3A>::uninit();
        // vf1..3: a's columns, vf4: a's translation; vf5..8 the same of b. Each column of
        // the result is (a0·bj.x + a1·bj.y) + a2·bj.z; the translation then gets + a.t.
        unsafe {
            vu0!([in("$4") core::ptr::from_ref(a), in("$5") core::ptr::from_ref(b), in("$6") out.as_mut_ptr(),]
                lqc2(1, 0, A), lqc2(2, 16, A), lqc2(3, 32, A), lqc2(4, 48, A),
                lqc2(5, 0, B), lqc2(6, 16, B), lqc2(7, 32, B), lqc2(8, 48, B),
                vmul_bc(XYZ, 9, 1, 5, X), vmul_bc(XYZ, 12, 1, 6, X),
                vmul_bc(XYZ, 15, 1, 7, X), vmul_bc(XYZ, 18, 1, 8, X),
                vmul_bc(XYZ, 10, 2, 5, Y), vmul_bc(XYZ, 13, 2, 6, Y),
                vmul_bc(XYZ, 16, 2, 7, Y), vmul_bc(XYZ, 19, 2, 8, Y),
                vmul_bc(XYZ, 11, 3, 5, Z), vmul_bc(XYZ, 14, 3, 6, Z),
                vmul_bc(XYZ, 17, 3, 7, Z), vmul_bc(XYZ, 20, 3, 8, Z),
                vadd(XYZ, 9, 9, 10), vadd(XYZ, 12, 12, 13),
                vadd(XYZ, 15, 15, 16), vadd(XYZ, 18, 18, 19),
                vadd(XYZ, 9, 9, 11), vadd(XYZ, 12, 12, 14),
                vadd(XYZ, 15, 15, 17), vadd(XYZ, 18, 18, 20),
                vadd(XYZ, 18, 18, 4),
                sqc2(9, 0, C), sqc2(12, 16, C), sqc2(15, 32, C), sqc2(18, 48, C),
            );
            out.assume_init()
        }
    }

    pub fn affine_transform_point3a(a: &Affine3A, p: &Vec3A) -> Vec3A {
        let mut out = MaybeUninit::<Vec3A>::uninit();
        unsafe {
            vu0!([in("$4") core::ptr::from_ref(a), in("$5") core::ptr::from_ref(p), in("$6") out.as_mut_ptr(),]
                lqc2(1, 0, A), lqc2(2, 16, A), lqc2(3, 32, A), lqc2(4, 48, A),
                lqc2(5, 0, B),
                vmul_bc(XYZ, 6, 1, 5, X), vmul_bc(XYZ, 7, 2, 5, Y), vmul_bc(XYZ, 8, 3, 5, Z),
                vadd(XYZ, 6, 6, 7), vadd(XYZ, 6, 6, 8), vadd(XYZ, 6, 6, 4),
                sqc2(6, 0, C),
            );
            out.assume_init()
        }
    }

    pub fn transform_compose(
        parent: &Affine3A,
        child: &TransformLayout,
        rotation: &Mat3A,
    ) -> Affine3A {
        let mut out = MaybeUninit::<Affine3A>::uninit();
        // vf1..4: the parent; vf5..7: the rotation's columns; vf8: the child's translation,
        // vf21: its scale, and vf22..24 its x, y and z each in three lanes. Columns scaled
        // first (scale.x · rotation.x_axis, ...: the scale is the first operand, as in the
        // compiler's FPU code for glam; see `skin_point_normal` on why it matters), then
        // as in `affine_mul_affine`.
        unsafe {
            vu0!([in("$4") core::ptr::from_ref(parent), in("$5") core::ptr::from_ref(rotation), in("$6") core::ptr::from_ref(child), in("$7") out.as_mut_ptr(),]
                lqc2(1, 0, A), lqc2(2, 16, A), lqc2(3, 32, A), lqc2(4, 48, A),
                lqc2(5, 0, B), lqc2(6, 16, B), lqc2(7, 32, B),
                lqc2(8, 0, C), lqc2(21, 32, C),
                vadd_bc(XYZ, 22, 0, 21, X), vadd_bc(XYZ, 23, 0, 21, Y), vadd_bc(XYZ, 24, 0, 21, Z),
                vmul(XYZ, 5, 22, 5), vmul(XYZ, 6, 23, 6), vmul(XYZ, 7, 24, 7),
                vmul_bc(XYZ, 18, 1, 8, X), vmul_bc(XYZ, 19, 2, 8, Y), vmul_bc(XYZ, 20, 3, 8, Z),
                vmul_bc(XYZ, 9, 1, 5, X), vmul_bc(XYZ, 12, 1, 6, X), vmul_bc(XYZ, 15, 1, 7, X),
                vmul_bc(XYZ, 10, 2, 5, Y), vmul_bc(XYZ, 13, 2, 6, Y), vmul_bc(XYZ, 16, 2, 7, Y),
                vmul_bc(XYZ, 11, 3, 5, Z), vmul_bc(XYZ, 14, 3, 6, Z), vmul_bc(XYZ, 17, 3, 7, Z),
                vadd(XYZ, 18, 18, 19),
                vadd(XYZ, 9, 9, 10), vadd(XYZ, 12, 12, 13), vadd(XYZ, 15, 15, 16),
                vadd(XYZ, 18, 18, 20),
                vadd(XYZ, 9, 9, 11), vadd(XYZ, 12, 12, 14), vadd(XYZ, 15, 15, 17),
                vadd(XYZ, 18, 18, 4),
                sqc2(9, 0, D), sqc2(12, 16, D), sqc2(15, 32, D), sqc2(18, 48, D),
            );
            out.assume_init()
        }
    }

    pub fn vec3a_cross(a: &Vec3A, b: &Vec3A) -> Vec3A {
        let mut out = MaybeUninit::<Vec3A>::uninit();
        // ACC = (a.y·b.z, a.z·b.x, a.x·b.y); then minus (b.y·a.z, b.z·a.x, b.x·a.y).
        unsafe {
            vu0!([in("$4") core::ptr::from_ref(a), in("$5") core::ptr::from_ref(b), in("$6") out.as_mut_ptr(),]
                lqc2(1, 0, A), lqc2(2, 0, B),
                vopmula(1, 2), vopmsub(3, 2, 1),
                sqc2(3, 0, C),
            );
            out.assume_init()
        }
    }

    /// What `skin_point_normal` hands VU0: position, normal, and each bone's share in
    /// all four lanes.
    #[repr(C)]
    struct SkinIn([Vec4; 4]);

    pub fn skin_point_normal(
        first: &Mat4,
        second: Option<(&Mat4, f32)>,
        position: Vec3,
        normal: Vec3,
    ) -> (Vec3, Vec3) {
        let mut out = MaybeUninit::<[Vec4; 2]>::uninit();
        // vf1..4: the first bone's columns. vf9: position, vf10: normal; vf25..27: the
        // position's x, y and z each in three lanes (vf0 is (0, 0, 0, 1), and adding 0
        // changes nothing).
        // Point: ((p.x·a0 + p.y·a1) + p.z·a2) + a3 (glam adds each product to the sum so
        // far); direction: (a0·n.x + a1·n.y) + a2·n.z. The two chains are interleaved.
        //
        // Which side of each product is which matters on the PS2: its multiplier's last
        // bit depends on which operand is the second (`ft`, the one it recodes), for the
        // FPU's `mul.s` and VU0's `vmul` alike. The order here is the one the compiler
        // gives glam's maths on the FPU: point times matrix, matrix times direction, share
        // times position (see docs/vu0.md, "Why the same sum can come out different").
        unsafe {
            match second {
                None => {
                    let input = SkinIn([
                        position.extend(0.0),
                        normal.extend(0.0),
                        Vec4::ZERO,
                        Vec4::ZERO,
                    ]);
                    vu0!([in("$4") core::ptr::from_ref(first), in("$6") core::ptr::from_ref(&input), in("$7") out.as_mut_ptr(),]
                        lqc2(1, 0, A), lqc2(2, 16, A), lqc2(3, 32, A), lqc2(4, 48, A),
                        lqc2(9, 0, C), lqc2(10, 16, C),
                        vadd_bc(XYZ, 25, 0, 9, X), vadd_bc(XYZ, 26, 0, 9, Y),
                        vadd_bc(XYZ, 27, 0, 9, Z),
                        vmul(XYZ, 12, 25, 1), vmul_bc(XYZ, 14, 1, 10, X),
                        vmul(XYZ, 13, 26, 2), vmul_bc(XYZ, 15, 2, 10, Y),
                        vmul(XYZ, 16, 27, 3), vmul_bc(XYZ, 17, 3, 10, Z),
                        vadd(XYZ, 12, 12, 13), vadd(XYZ, 14, 14, 15),
                        vadd(XYZ, 12, 12, 16), vadd(XYZ, 14, 14, 17),
                        vadd(XYZ, 12, 12, 4),
                        sqc2(12, 0, D), sqc2(14, 16, D),
                    );
                }
                Some((b, mix)) => {
                    let input = SkinIn([
                        position.extend(0.0),
                        normal.extend(0.0),
                        Vec4::splat(mix),
                        Vec4::splat(1.0 - mix),
                    ]);
                    // vf5..8: the second bone; vf11: mix, vf24: 1 − mix, in every lane.
                    // Both bones as above (first into vf12/vf14, second into vf18/vf20),
                    // then p = mix·p1 + (1 − mix)·p2, and the same for the direction.
                    vu0!([in("$4") core::ptr::from_ref(first), in("$5") core::ptr::from_ref(b), in("$6") core::ptr::from_ref(&input), in("$7") out.as_mut_ptr(),]
                        lqc2(1, 0, A), lqc2(2, 16, A), lqc2(3, 32, A), lqc2(4, 48, A),
                        lqc2(5, 0, B), lqc2(6, 16, B), lqc2(7, 32, B), lqc2(8, 48, B),
                        lqc2(9, 0, C), lqc2(10, 16, C), lqc2(11, 32, C), lqc2(24, 48, C),
                        vadd_bc(XYZ, 25, 0, 9, X), vadd_bc(XYZ, 26, 0, 9, Y),
                        vadd_bc(XYZ, 27, 0, 9, Z),
                        vmul_bc(XYZ, 14, 1, 10, X), vmul_bc(XYZ, 20, 5, 10, X),
                        vmul(XYZ, 12, 25, 1), vmul(XYZ, 18, 25, 5),
                        vmul_bc(XYZ, 15, 2, 10, Y), vmul_bc(XYZ, 21, 6, 10, Y),
                        vmul(XYZ, 13, 26, 2), vmul(XYZ, 19, 26, 6),
                        vmul_bc(XYZ, 17, 3, 10, Z), vmul_bc(XYZ, 23, 7, 10, Z),
                        vmul(XYZ, 16, 27, 3), vmul(XYZ, 22, 27, 7),
                        vadd(XYZ, 12, 12, 13), vadd(XYZ, 14, 14, 15),
                        vadd(XYZ, 18, 18, 19), vadd(XYZ, 20, 20, 21),
                        vadd(XYZ, 12, 12, 16), vadd(XYZ, 14, 14, 17),
                        vadd(XYZ, 18, 18, 22), vadd(XYZ, 20, 20, 23),
                        vadd(XYZ, 12, 12, 4), vadd(XYZ, 18, 18, 8),
                        vmul(XYZ, 14, 11, 14), vmul(XYZ, 20, 24, 20),
                        vmul(XYZ, 12, 11, 12), vmul(XYZ, 18, 24, 18),
                        vadd(XYZ, 14, 14, 20), vadd(XYZ, 12, 12, 18),
                        sqc2(12, 0, D), sqc2(14, 16, D),
                    );
                }
            }
            let [p, n] = out.assume_init();
            (p.truncate(), n.truncate())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::enc::*;
    use super::*;

    /// Words from the ps2dev toolchain's GNU assembler (`mips64r5900el-ps2-elf-as
    /// -march=r5900`, then `objdump -d`), for the same instructions.
    #[test]
    fn encodings_match_the_gnu_assembler() {
        assert_eq!(lqc2(1, 0, 4), 0xd881_0000); // lqc2 $vf1, 0($a0)
        assert_eq!(lqc2(2, 16, 4), 0xd882_0010); // lqc2 $vf2, 16($a0)
        assert_eq!(lqc2(31, 0x7ff0, 5), 0xd8bf_7ff0); // lqc2 $vf31, 32752($a1)
        assert_eq!(sqc2(1, 0, 6), 0xf8c1_0000); // sqc2 $vf1, 0($a2)
        assert_eq!(sqc2(7, 48, 6), 0xf8c7_0030); // sqc2 $vf7, 48($a2)
        assert_eq!(vmul_bc(XYZW, 3, 1, 2, X), 0x4be2_08d8); // vmulx.xyzw $vf3, $vf1, $vf2x
        assert_eq!(vmul(XYZW, 3, 1, 2), 0x4be2_08ea); // vmul.xyzw $vf3, $vf1, $vf2
        assert_eq!(vmul(XYZ, 3, 1, 2), 0x4bc2_08ea); // vmul.xyz $vf3, $vf1, $vf2
        assert_eq!(vadd(XYZW, 3, 1, 2), 0x4be2_08e8); // vadd.xyzw $vf3, $vf1, $vf2
        assert_eq!(vadd_bc(XYZ, 25, 0, 9, X), 0x4bc9_0640); // vaddx.xyz $vf25, $vf0, $vf9x
        assert_eq!(vadd_bc(XYZ, 26, 0, 9, Y), 0x4bc9_0681); // vaddy.xyz $vf26, $vf0, $vf9y
        assert_eq!(vadd_bc(XYZ, 27, 0, 9, Z), 0x4bc9_06c2); // vaddz.xyz $vf27, $vf0, $vf9z
        assert_eq!(vadd_bc(XYZW, 3, 1, 2, W), 0x4be2_08c3); // vaddw.xyzw $vf3, $vf1, $vf2w
        assert_eq!(vmul(XYZ, 12, 11, 12), 0x4bcc_5b2a); // vmul.xyz $vf12, $vf11, $vf12
        assert_eq!(vsub(XYZW, 3, 1, 2), 0x4be2_08ec); // vsub.xyzw $vf3, $vf1, $vf2
        assert_eq!(vopmula(1, 2), 0x4bc2_0afe); // vopmula.xyz $ACC, $vf1, $vf2
        assert_eq!(vopmsub(3, 1, 2), 0x4bc2_08ee); // vopmsub.xyz $vf3, $vf1, $vf2
        assert_eq!(vmula_bc(XYZW, 1, 2, X), 0x4be2_09bc); // vmulax.xyzw $ACC, $vf1, $vf2x
        assert_eq!(vmula_bc(XYZW, 1, 2, W), 0x4be2_09bf); // vmulaw.xyzw $ACC, $vf1, $vf2w
        let _ = (Y, Z);
    }

    #[test]
    fn the_stand_ins_are_glams_own_maths() {
        let a = Mat4::from_cols_array(&core::array::from_fn(|i| i as f32 * 0.37 - 2.0));
        let b = Mat4::from_scale_rotation_translation(
            Vec3::new(1.0, 2.0, 0.5),
            Quat::from_rotation_y(0.7),
            Vec3::new(3.0, -1.0, 2.0),
        );
        assert_eq!(mat4_mul_mat4(&a, &b), a * b);
        let v = Vec4::new(1.0, -2.0, 0.25, 1.0);
        assert_eq!(mat4_mul_vec4(&a, v), a * v);
        let mut out = alloc::vec::Vec::new();
        mat4_mul_points(&b, &[Vec3::X, Vec3::new(1.0, 2.0, 3.0)], &mut out);
        assert_eq!(
            out,
            [
                b * Vec4::new(1.0, 0.0, 0.0, 1.0),
                b * Vec4::new(1.0, 2.0, 3.0, 1.0)
            ]
        );

        let parent = Affine3A::from_mat4(b);
        let child = TransformLayout {
            translation: Vec3::new(0.5, 1.0, -1.0),
            rotation: Quat::from_rotation_x(0.3),
            scale: Vec3::splat(2.0),
        };
        let child_affine = Affine3A::from_scale_rotation_translation(
            child.scale,
            child.rotation,
            child.translation,
        );
        assert_eq!(transform_compose(&parent, &child), parent * child_affine);
        assert_eq!(
            affine_mul_affine(&parent, &child_affine),
            parent * child_affine
        );
        let p = Vec3A::new(1.0, 2.0, 3.0);
        assert_eq!(
            affine_transform_point3a(&parent, p),
            parent.transform_point3a(p)
        );
        assert_eq!(vec3a_cross(Vec3A::X, Vec3A::Y), Vec3A::Z);

        let (p, n) = skin_point_normal(&b, None, Vec3::ONE, Vec3::Y);
        assert_eq!(
            (p, n),
            (b.transform_point3(Vec3::ONE), b.transform_vector3(Vec3::Y))
        );
        let (p, _) = skin_point_normal(&b, Some((&Mat4::IDENTITY, 0.25)), Vec3::ONE, Vec3::Y);
        assert_eq!(p, b.transform_point3(Vec3::ONE) * 0.25 + Vec3::ONE * 0.75);
        const { assert!(!ON_VU0) };
    }
}
