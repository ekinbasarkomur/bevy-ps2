//! A model of VU1 that runs the assembled programs (`vu/*.bin`) on a PC, for tests only.
//!
//! The four programs are written by hand in the vector unit's assembly, and the only
//! machine that runs them is a console. This model lets `cargo test` run the very bytes a
//! console loads and compare what they write with the Rust references in `vu1.rs`, so
//! that a program that was never on a console can at least be checked step for step.
//!
//! What it models, from the open documentation (PCSX2's VU sources, ps2tek):
//! - each 64-bit instruction is an upper half (float maths) and a lower half (memory,
//!   integers, branches, division), issued together; both read their registers before
//!   either writes;
//! - a float result (and a quadword loaded with `lq`) is ready four cycles after its
//!   instruction; an instruction that reads it sooner waits (the model counts those
//!   cycles, so a test can say that a program "never waits");
//! - the MAC flags (sign and zero per field) and the clipping flags are seen by `fmand`,
//!   `fcand` and `fcor` only once the instruction that set them is four cycles old;
//!   `max`, `mini`, `ftoi` and `clip` leave the MAC flags as they are;
//! - `div` puts its result into Q seven cycles later; until then Q holds the old value,
//!   and `waitq` waits for it;
//! - a branch runs the instruction behind it before it jumps, and so does the end bit.
//!
//! Float maths is the PC's (IEEE single precision, round to nearest): the console rounds
//! towards zero and has no infinities, so the model is exact only where the numbers are,
//! as in the tests' batches. What it cannot tell: the console's exact timing beyond these
//! rules, and anything about the graphics chip.

use alloc::vec::Vec;

/// The result of a run: VU1 memory afterwards, where `xgkick` pointed, and cycle counts.
pub struct Run {
    pub memory: Vec<u128>,
    pub kicked: Option<usize>,
    pub cycles: u64,
    /// Cycles spent waiting for a float result (not counting `waitq`), with the
    /// instruction (its index in the program) that waited.
    pub stalls: Vec<(usize, u64)>,
}

#[derive(Clone, Copy, Default)]
struct Pending {
    // The cycle from which the flags are seen, the MAC flags (None: left as they were),
    // and a clipping test's six bits (None: no test).
    at: u64,
    mac: Option<u32>,
    clip: Option<u32>,
}

struct Vu {
    vf: [[f32; 4]; 32],
    vi: [u16; 16],
    acc: [f32; 4],
    // Per register and field: the cycle from which the value may be read.
    ready: [[u64; 4]; 32],
    q: f32,
    q_next: Option<(u64, f32)>,
    mac: u32,
    clip: u32,
    pending: Vec<Pending>,
    cycle: u64,
    memory: Vec<u128>,
    itop: u16,
}

fn field(q: u128, i: usize) -> f32 {
    f32::from_bits((q >> (32 * i)) as u32)
}

/// The fields an instruction names, x first (the instruction keeps x in bit 24).
fn dest(word: u32) -> [bool; 4] {
    [24, 23, 22, 21].map(|bit| word >> bit & 1 != 0)
}

fn sign_extend(value: u32, bits: u32) -> i32 {
    ((value << (32 - bits)) as i32) >> (32 - bits)
}

impl Vu {
    fn vf_read(&self, reg: usize, fields: [bool; 4]) -> u64 {
        (0..4)
            .filter(|&i| fields[i])
            .map(|i| self.ready[reg][i])
            .max()
            .unwrap_or(0)
    }

    fn settle_flags(&mut self) {
        let now = self.cycle;
        let (done, waiting): (Vec<Pending>, Vec<Pending>) =
            self.pending.iter().partition(|p| p.at <= now);
        for p in done {
            if let Some(mac) = p.mac {
                self.mac = mac;
            }
            if let Some(bits) = p.clip {
                self.clip = (self.clip << 6 | bits) & 0xFF_FFFF;
            }
        }
        self.pending = waiting;
        if let Some((at, value)) = self.q_next
            && at <= now
        {
            self.q = value;
            self.q_next = None;
        }
    }
}

/// What the upper half reads and writes, worked out before anything is written.
enum Upper {
    Nop,
    Write {
        reg: usize,
        fields: [bool; 4],
        value: [f32; 4],
        flags: bool,
    },
    Acc {
        value: [f32; 4],
        fields: [bool; 4],
    },
    Clip(u32),
}

/// Runs a program on VU1 memory `memory` (1024 quadwords at most) with ITOP = `itop`
/// and TOP = 0, from its first instruction until its end bit.
pub fn run(program: &[u8], memory: &[u128], itop: u16) -> Run {
    let code: Vec<u64> = program
        .chunks(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .collect();
    let mut vu = Vu {
        vf: [[0.0; 4]; 32],
        vi: [0; 16],
        acc: [0.0; 4],
        ready: [[0; 4]; 32],
        q: 0.0,
        q_next: None,
        mac: 0,
        clip: 0,
        pending: Vec::new(),
        cycle: 0,
        memory: {
            let mut m = memory.to_vec();
            m.resize(1024, 0);
            m
        },
        itop,
    };
    vu.vf[0] = [0.0, 0.0, 0.0, 1.0];
    let mut stalls = Vec::new();
    let mut kicked = None;
    let mut pc = 0usize;
    let mut branch_to: Option<usize> = None;
    let mut ending = false;
    let mut steps = 0;
    loop {
        steps += 1;
        assert!(steps < 1_000_000, "the program does not end");
        let instruction = code[pc];
        let (lower, upper) = (instruction as u32, (instruction >> 32) as u32);

        // Wait for the registers this pair reads.
        let reads = reads(upper, lower);
        let ready_at = reads
            .iter()
            .map(|&(reg, fields)| vu.vf_read(reg, fields))
            .max()
            .unwrap_or(0);
        if ready_at > vu.cycle {
            stalls.push((pc, ready_at - vu.cycle));
            vu.cycle = ready_at;
        }
        if lower == WAITQ
            && let Some((at, _)) = vu.q_next
        {
            vu.cycle = vu.cycle.max(at);
        }
        vu.settle_flags();

        let up = execute_upper(&vu, upper);
        let jump = execute_lower(&mut vu, lower, pc, &mut kicked);
        let now = vu.cycle;
        match up {
            Upper::Nop => {}
            Upper::Write {
                reg,
                fields,
                value,
                flags,
            } => {
                let mut mac = 0;
                for i in 0..4 {
                    if fields[i] {
                        if reg != 0 {
                            vu.vf[reg][i] = value[i];
                            vu.ready[reg][i] = now + 4;
                        }
                        let bit = 3 - i;
                        if value[i] == 0.0 {
                            mac |= 1 << bit;
                        }
                        if value[i].is_sign_negative() {
                            mac |= 1 << (bit + 4);
                        }
                    }
                }
                vu.pending.push(Pending {
                    at: now + 4,
                    mac: flags.then_some(mac),
                    clip: None,
                });
            }
            Upper::Acc { value, fields } => {
                let mut mac = 0;
                for i in 0..4 {
                    if fields[i] {
                        vu.acc[i] = value[i];
                        let bit = 3 - i;
                        if value[i] == 0.0 {
                            mac |= 1 << bit;
                        }
                        if value[i].is_sign_negative() {
                            mac |= 1 << (bit + 4);
                        }
                    }
                }
                vu.pending.push(Pending {
                    at: now + 4,
                    mac: Some(mac),
                    clip: None,
                });
            }
            Upper::Clip(bits) => vu.pending.push(Pending {
                at: now + 4,
                mac: None,
                clip: Some(bits),
            }),
        }
        vu.cycle += 1;

        let end_bit = upper >> 30 & 1 != 0;
        if ending {
            break;
        }
        if end_bit {
            ending = true;
        }
        pc = match branch_to.take() {
            Some(target) => target,
            None => pc + 1,
        };
        branch_to = jump;
    }
    Run {
        memory: vu.memory,
        kicked,
        cycles: vu.cycle,
        stalls,
    }
}

const WAITQ: u32 = 0x8000_03BF;

/// The float registers (and fields) an instruction pair reads.
fn reads(upper: u32, lower: u32) -> Vec<(usize, [bool; 4])> {
    let mut out = Vec::new();
    let d = dest(upper);
    let ft = (upper >> 16 & 31) as usize;
    let fs = (upper >> 11 & 31) as usize;
    let op = upper & 0x3F;
    let bc_field = |bc: u32| {
        let mut f = [false; 4];
        f[bc as usize] = true;
        f
    };
    if op < 0x3C {
        match op {
            0x00..=0x1B => {
                out.push((fs, d));
                out.push((ft, bc_field(op & 3)));
            }
            0x1C..=0x27 => out.push((fs, d)),
            0x28..=0x2F => {
                out.push((fs, d));
                out.push((ft, d));
            }
            _ => {}
        }
    } else {
        match upper & 0x7FF {
            0x2FF => {}
            0x13C..=0x17F => out.push((fs, d)), // itof, ftoi
            0x1FF => {
                out.push((fs, [true, true, true, false]));
                out.push((ft, [false, false, false, true]));
            }
            0x03C..=0x0FF | 0x1BC..=0x1BF => {
                out.push((fs, d));
                out.push((ft, bc_field(upper & 3)));
            }
            0x1FC => out.push((fs, d)),
            _ => {
                out.push((fs, d));
                out.push((ft, d));
            }
        }
    }
    let top = lower >> 25;
    let lfs = (lower >> 11 & 31) as usize;
    let lft = (lower >> 16 & 31) as usize;
    match top {
        0x01 => out.push((lfs, dest(lower))), // sq
        0x40 => match lower & 0x7FF {
            0x3BC => {
                out.push((lfs, bc_field(lower >> 21 & 3)));
                out.push((lft, bc_field(lower >> 23 & 3)));
            }
            0x3FC => out.push((lfs, bc_field(lower >> 21 & 3))), // mtir
            _ => {}
        },
        _ => {}
    }
    out
}

fn execute_upper(vu: &Vu, upper: u32) -> Upper {
    let d = dest(upper);
    let ft = vu.vf[(upper >> 16 & 31) as usize];
    let fs = vu.vf[(upper >> 11 & 31) as usize];
    let fd = (upper >> 6 & 31) as usize;
    let fd_ft = (upper >> 16 & 31) as usize;
    let op = upper & 0x3F;
    let map = |f: &dyn Fn(usize) -> f32| [0, 1, 2, 3].map(f);
    let write = |reg, value, flags| Upper::Write {
        reg,
        fields: d,
        value,
        flags,
    };
    if op < 0x3C {
        let bc = ft[(op & 3) as usize];
        return match op {
            0x00..=0x03 => write(fd, map(&|i| fs[i] + bc), true),
            0x04..=0x07 => write(fd, map(&|i| fs[i] - bc), true),
            0x08..=0x0B => write(fd, map(&|i| vu.acc[i] + fs[i] * bc), true),
            0x0C..=0x0F => write(fd, map(&|i| vu.acc[i] - fs[i] * bc), true),
            0x10..=0x13 => write(fd, map(&|i| fs[i].max(bc)), false),
            0x14..=0x17 => write(fd, map(&|i| fs[i].min(bc)), false),
            0x18..=0x1B => write(fd, map(&|i| fs[i] * bc), true),
            0x1C => write(fd, map(&|i| fs[i] * vu.q), true),
            0x20 => write(fd, map(&|i| fs[i] + vu.q), true),
            0x28 => write(fd, map(&|i| fs[i] + ft[i]), true),
            0x29 => write(fd, map(&|i| vu.acc[i] + fs[i] * ft[i]), true),
            0x2A => write(fd, map(&|i| fs[i] * ft[i]), true),
            0x2B => write(fd, map(&|i| fs[i].max(ft[i])), false),
            0x2C => write(fd, map(&|i| fs[i] - ft[i]), true),
            0x2D => write(fd, map(&|i| vu.acc[i] - fs[i] * ft[i]), true),
            0x2E => {
                // opmsub: the cross product's second half, from ACC.
                let v = [
                    vu.acc[0] - fs[1] * ft[2],
                    vu.acc[1] - fs[2] * ft[0],
                    vu.acc[2] - fs[0] * ft[1],
                    0.0,
                ];
                write(fd, v, true)
            }
            0x2F => write(fd, map(&|i| fs[i].min(ft[i])), false),
            _ => panic!("upper instruction {upper:#010x} is not in the model"),
        };
    }
    let bc = ft[(upper & 3) as usize];
    let acc = |value| Upper::Acc { value, fields: d };
    let ftoi = |shift: f32| {
        let v = map(&|i| f32::from_bits((fs[i] * shift) as i32 as u32));
        Upper::Write {
            reg: fd_ft,
            fields: d,
            value: v,
            flags: false,
        }
    };
    match upper & 0x7FF {
        0x2FF => Upper::Nop,
        0x03C..=0x03F => acc(map(&|i| fs[i] + bc)),
        0x0BC..=0x0BF => acc(map(&|i| vu.acc[i] + fs[i] * bc)),
        0x1BC..=0x1BF => acc(map(&|i| fs[i] * bc)),
        0x17C => ftoi(1.0),
        0x17D => ftoi(16.0),
        0x1FF => {
            let w = ft[3].abs();
            let mut bits = 0;
            for (i, value) in fs[..3].iter().enumerate() {
                if *value > w {
                    bits |= 1 << (2 * i);
                }
                if *value < -w {
                    bits |= 2 << (2 * i);
                }
            }
            Upper::Clip(bits)
        }
        0x2BE => acc(map(&|i| fs[i] * ft[i])),
        0x2BD => acc(map(&|i| vu.acc[i] + fs[i] * ft[i])),
        0x2BC => acc(map(&|i| fs[i] + ft[i])),
        0x2FE => acc([fs[1] * ft[2], fs[2] * ft[0], fs[0] * ft[1], 0.0]), // opmula
        _ => panic!("upper instruction {upper:#010x} is not in the model"),
    }
}

/// Runs the lower half. Returns where a branch goes (after the instruction behind it).
fn execute_lower(vu: &mut Vu, lower: u32, pc: usize, kicked: &mut Option<usize>) -> Option<usize> {
    let top = lower >> 25;
    let it = (lower >> 16 & 31) as usize;
    let is = (lower >> 11 & 31) as usize;
    let id = (lower >> 6 & 31) as usize;
    let imm11 = sign_extend(lower & 0x7FF, 11);
    let d = dest(lower);
    let vi = |vu: &Vu, r: usize| vu.vi[r & 15];
    let set_vi = |vu: &mut Vu, r: usize, v: u16| {
        if r & 15 != 0 {
            vu.vi[r & 15] = v;
        }
    };
    let address = |vu: &Vu, base: usize| ((vi(vu, base) as i32 + imm11) as usize) & 1023;
    let now = vu.cycle;
    match top {
        0x00 => {
            // lq ft, imm(is)
            let q = vu.memory[address(vu, is)];
            for i in 0..4 {
                if d[i] && it != 0 {
                    vu.vf[it][i] = field(q, i);
                    vu.ready[it][i] = now + 4;
                }
            }
        }
        0x01 => {
            // sq fs, imm(it)
            let at = address(vu, it);
            let mut q = vu.memory[at];
            for i in 0..4 {
                if d[i] {
                    q &= !(0xFFFF_FFFFu128 << (32 * i));
                    q |= (vu.vf[is][i].to_bits() as u128) << (32 * i);
                }
            }
            vu.memory[at] = q;
        }
        0x04 => {
            // ilw it, imm(is): the low 16 bits of the one field named
            let q = vu.memory[address(vu, is)];
            let i = d.iter().position(|&f| f).unwrap();
            set_vi(vu, it, (q >> (32 * i)) as u16);
        }
        0x05 => {
            // isw it, imm(is): into every field named, the upper 16 bits cleared
            let at = address(vu, is);
            let mut q = vu.memory[at];
            for (i, named) in d.iter().enumerate() {
                if *named {
                    q &= !(0xFFFF_FFFFu128 << (32 * i));
                    q |= (vi(vu, it) as u128) << (32 * i);
                }
            }
            vu.memory[at] = q;
        }
        0x08 => {
            let imm = (lower & 0x7FF) | (lower >> 10 & 0x7800);
            let v = vi(vu, is).wrapping_add(imm as u16);
            set_vi(vu, it, v);
        }
        0x12 => vu.vi[1] = (vu.clip & lower & 0xFF_FFFF != 0) as u16, // fcand
        0x13 => vu.vi[1] = ((vu.clip | lower) & 0xFF_FFFF == 0xFF_FFFF) as u16, // fcor
        0x1A => {
            let v = (vu.mac as u16) & vi(vu, is);
            set_vi(vu, it, v); // fmand
        }
        0x29 => {
            // ibne
            if vi(vu, it) != vi(vu, is) {
                return Some((pc as i32 + 1 + imm11) as usize);
            }
        }
        0x28 => {
            if vi(vu, it) == vi(vu, is) {
                return Some((pc as i32 + 1 + imm11) as usize);
            }
        }
        0x20 => return Some((pc as i32 + 1 + imm11) as usize), // b
        0x40 => match lower & 0x3F {
            0x30 => set_vi(vu, id, vi(vu, is).wrapping_add(vi(vu, it))),
            0x31 => set_vi(vu, id, vi(vu, is).wrapping_sub(vi(vu, it))),
            0x32 => {
                let imm = sign_extend(lower >> 6 & 31, 5);
                set_vi(vu, it, (vi(vu, is) as i32 + imm) as u16)
            }
            0x34 => set_vi(vu, id, vi(vu, is) & vi(vu, it)),
            0x35 => set_vi(vu, id, vi(vu, is) | vi(vu, it)),
            _ => match lower & 0x7FF {
                0x33C | 0x3BF => {} // nop, waitq
                0x3BC => {
                    let num = vu.vf[is][(lower >> 21 & 3) as usize];
                    let den = vu.vf[it][(lower >> 23 & 3) as usize];
                    vu.q_next = Some((now + 7, num / den));
                }
                0x3FC => {
                    let v = vu.vf[is][(lower >> 21 & 3) as usize].to_bits() as u16;
                    set_vi(vu, it, v);
                }
                0x6BC => set_vi(vu, it, 0),       // xtop: batches at 0
                0x6BD => set_vi(vu, it, vu.itop), // xitop
                0x6FC => *kicked = Some(vi(vu, is) as usize), // xgkick
                _ => panic!("lower instruction {lower:#010x} is not in the model"),
            },
        },
        _ => panic!("lower instruction {lower:#010x} is not in the model"),
    }
    None
}
