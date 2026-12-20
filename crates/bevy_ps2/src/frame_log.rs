//! The frame log: every timing counter of [`FrameStats`] summed over a fixed run of
//! frames, printed as one block, one line a frame (a console prints slowly: the whole
//! block in one frame took about 17 ms and broke a test's time budget); the game then
//! goes on, so a test that checks later still gives its verdict. For comparing two builds of the same game on a console (docs/performance.md, "Measuring a whole run").
//!
//! Only in a build with the `frame-log` feature of bevy_ps2. The frames are chosen when
//! the game is built: `PS2_FRAME_LOG=100..700` (the default) counts the frames from the
//! 100th up to, not including, the 700th. Nothing is allocated while counting, and nothing
//! the game draws changes.

use crate::render::FrameStats;
use crate::sweep::CollisionStats;
use bevy_ecs::prelude::*;
use ps2_rt::println;

/// The first frame counted and the first one not counted.
const RANGE: (u32, u32) = parse(match option_env!("PS2_FRAME_LOG") {
    Some(text) => text,
    None => "100..700",
});

/// Reads `FROM..TO` (whole numbers, FROM below TO). Anything else stops the build.
const fn parse(text: &str) -> (u32, u32) {
    let bytes = text.as_bytes();
    let mut numbers = [0u32; 2];
    let mut which = 0;
    let mut digits = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b >= b'0' && b <= b'9' {
            numbers[which] = numbers[which] * 10 + (b - b'0') as u32;
            digits += 1;
        } else if b == b'.'
            && which == 0
            && digits > 0
            && i + 1 < bytes.len()
            && bytes[i + 1] == b'.'
        {
            which = 1;
            digits = 0;
            i += 1;
        } else {
            panic!("PS2_FRAME_LOG must be FROM..TO, e.g. 100..700");
        }
        i += 1;
    }
    if which != 1 || digits == 0 || numbers[0] >= numbers[1] {
        panic!("PS2_FRAME_LOG must be FROM..TO with FROM below TO, e.g. 100..700");
    }
    (numbers[0], numbers[1])
}

/// The counters, by the names of their fields in [`FrameStats`].
const NAMES: [&str; 22] = [
    "work_micros",
    "period_micros",
    "draw_3d_micros",
    "draw_2d_micros",
    "systems_micros",
    "early_micros",
    "update_micros",
    "late_micros",
    "collect_micros",
    "cpu_micros",
    "vu1_queue_micros",
    "vu1_wait_micros",
    "particle_step_micros",
    "particle_draw_micros",
    "triangles",
    "cpu_meshes",
    "vu1_meshes",
    "culled_meshes",
    "particles",
    // What the frame's collision questions looked at (see `CollisionStats`); 0 in a
    // game that asks none.
    "collision_queries",
    "collision_cells",
    "collision_triangles",
];

fn values(stats: &FrameStats, collision: CollisionStats) -> [u32; NAMES.len()] {
    let p = &stats.profile;
    [
        stats.work_micros,
        stats.period_micros,
        stats.draw_3d_micros,
        stats.draw_2d_micros,
        p.systems_micros,
        p.early_micros,
        p.update_micros,
        p.late_micros,
        p.collect_micros,
        p.cpu_micros,
        p.vu1_queue_micros,
        p.vu1_wait_micros,
        p.particle_step_micros,
        p.particle_draw_micros,
        stats.triangles,
        p.cpu_meshes,
        p.vu1_meshes,
        p.culled_meshes,
        stats.particles,
        collision.queries,
        collision.cells,
        collision.triangles,
    ]
}

/// Sums and largest values so far.
#[derive(Default)]
pub(crate) struct Totals {
    /// Lines of the block printed so far.
    printed: usize,
    frames: u32,
    /// The collision totals when the last frame ended.
    collision: CollisionStats,
    sums: [u64; NAMES.len()],
    max: [u32; NAMES.len()],
}

impl Totals {
    fn add(&mut self, values: [u32; NAMES.len()]) {
        self.frames += 1;
        for (i, value) in values.into_iter().enumerate() {
            self.sums[i] += value as u64;
            self.max[i] = self.max[i].max(value);
        }
    }

    /// Line `line` of the block: a first line, one line per counter, a last line. The
    /// mean has one decimal. Lines past the last print nothing.
    fn print(&self, line: usize) {
        if line == 0 {
            println!(
                "frame-log begin from={} to={} frames={}",
                RANGE.0, RANGE.1, self.frames
            );
        } else if let Some(name) = NAMES.get(line - 1) {
            let i = line - 1;
            let frames = self.frames.max(1) as u64;
            let tenths = (self.sums[i] * 10 + frames / 2) / frames;
            println!(
                "frame-log {name} frames={} mean={}.{} max={}",
                self.frames,
                tenths / 10,
                tenths % 10,
                self.max[i]
            );
        } else if line == NAMES.len() + 1 {
            println!("frame-log end");
        }
    }
}

/// Runs after the frame is presented, when every counter describes the frame just shown.
pub(crate) fn run(stats: Res<FrameStats>, mut totals: Local<Totals>) {
    let collision = CollisionStats::total();
    let frame = collision.since(totals.collision);
    totals.collision = collision;
    // `frame` counts frames presented: the one just shown is number `frame`.
    if stats.frame >= RANGE.0 && stats.frame < RANGE.1 {
        totals.add(values(&stats, frame));
    } else if stats.frame >= RANGE.1 && totals.printed <= NAMES.len() + 1 {
        totals.print(totals.printed);
        totals.printed += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_range() {
        assert_eq!(parse("100..700"), (100, 700));
        assert_eq!(parse("0..1"), (0, 1));
    }

    #[test]
    #[should_panic]
    fn rejects_a_backward_range() {
        parse("700..100");
    }

    #[test]
    #[should_panic]
    fn rejects_one_number() {
        parse("700");
    }

    #[test]
    fn sums_and_largest() {
        let mut totals = Totals::default();
        let mut a = [0; NAMES.len()];
        a[0] = 10;
        totals.add(a);
        a[0] = 30;
        totals.add(a);
        assert_eq!((totals.frames, totals.sums[0], totals.max[0]), (2, 40, 30));
    }
}
