//! The timing run: only in a build with the feature `measure`
//! (`./x ps2 draw-distance --release --features=measure --test`), for the times in
//! `docs/draw-distance.md` and `docs/distances.md`. A normal build has none of this.
//!
//! The camera stands at the start of the flight and looks along the ground. One set of
//! settings after another ([`ROWS`]) is held for [`HOLD`] frames; the first [`SETTLE`]
//! are left out and the rest averaged. One line of microseconds a set.
//!
//! Two things differ from the example, so that the times are a game's:
//!
//! - Only the ground being measured has meshes. The example hides the other three,
//!   and what is hidden is still passed over by the draw distance's job.
//! - Nothing has a `DrawWithin`, so until the first `DrawDistance` is inserted the job
//!   does not run at all: "off" is a game that does not use it.
use crate::{GROUNDS, SKY, SLACK};
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_ps2::{DrawDistance, DrawDistanceStats, Fog, FrameStats, Hidden, Mesh3d};
use ps2_rt::{println, test::Checks};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Sums>()
        .add_systems(First, add)
        .add_systems(Update, switch);
}

/// The frame the first set begins, the frames each is held, and those left out first.
const FIRST: u32 = 20;
const HOLD: u32 = 62;
const SETTLE: u32 = 12;

/// One set of settings: which of [`GROUNDS`], the draw distance in metres (0: off),
/// its `every`, and where the fog ends (0: no fog; it begins at half the distance to
/// its end).
struct Row(usize, f32, u8, f32);

/// (Off comes first: once there has been a `DrawDistance`, its job stays.)
const ROWS: [Row; 30] = [
    Row(0, 0.0, 1, 0.0),
    Row(1, 0.0, 1, 0.0),
    Row(2, 0.0, 1, 0.0),
    Row(3, 0.0, 1, 0.0),
    Row(2, 0.0, 1, 108.0),
    Row(0, 40.0, 1, 0.0),
    Row(0, 60.0, 1, 0.0),
    Row(0, 80.0, 1, 0.0),
    Row(0, 120.0, 1, 0.0),
    Row(1, 40.0, 1, 0.0),
    Row(1, 60.0, 1, 0.0),
    Row(1, 80.0, 1, 0.0),
    Row(1, 120.0, 1, 0.0),
    Row(2, 40.0, 1, 0.0),
    Row(2, 60.0, 1, 0.0),
    Row(2, 80.0, 1, 0.0),
    Row(2, 120.0, 1, 0.0),
    Row(3, 40.0, 1, 0.0),
    Row(3, 60.0, 1, 0.0),
    Row(3, 80.0, 1, 0.0),
    Row(3, 120.0, 1, 0.0),
    Row(2, 60.0, 1, 54.0),
    Row(2, 80.0, 1, 72.0),
    Row(2, 120.0, 1, 108.0),
    Row(2, 60.0, 4, 0.0),
    Row(2, 60.0, 8, 0.0),
    Row(3, 60.0, 4, 0.0),
    Row(3, 60.0, 8, 0.0),
    // The two ends once more: how far two readings of one thing are apart.
    Row(2, 40.0, 1, 0.0),
    Row(2, 60.0, 1, 0.0),
];

const NAMES: &str = "piece  dist every fog |  work   max draw3d  late collect  cpu queue  wait | triangles drawn culled measured";

/// What is summed over the frames of a set.
#[derive(Resource, Default)]
struct Sums {
    frames: u32,
    most: u32,
    sums: [u32; 11],
}

/// The set a frame belongs to, and which of its frames it is.
fn row_of(frame: u32) -> Option<(usize, u32)> {
    let since = frame.checked_sub(FIRST)?;
    let row = (since / HOLD) as usize;
    (row <= ROWS.len()).then_some((row, since % HOLD))
}

/// A mesh taken off its entity while its ground is not the one measured.
#[derive(Component)]
struct Aside(Mesh3d);

/// Puts a set's settings to work in its first frame.
fn switch(
    mut commands: Commands,
    stats: Res<FrameStats>,
    grounds: Query<(Entity, &Name, Option<&Children>)>,
    shown: Query<&Mesh3d>,
    aside: Query<&Aside>,
) {
    let Some((number, 0)) = row_of(stats.frame) else {
        return;
    };
    let Some(Row(ground, metres, every, fog)) = ROWS.get(number) else {
        return;
    };
    for (entity, name, children) in &grounds {
        let Some(which) = GROUNDS.iter().position(|(g, _)| name.as_str() == *g) else {
            continue;
        };
        commands.entity(entity).remove::<Hidden>();
        let pieces: Vec<Entity> = children.into_iter().flat_map(|c| c.iter()).collect();
        for piece in core::iter::once(entity).chain(pieces) {
            if which == *ground {
                if let Ok(Aside(mesh)) = aside.get(piece) {
                    commands.entity(piece).insert(*mesh).remove::<Aside>();
                }
            } else if let Ok(mesh) = shown.get(piece) {
                commands
                    .entity(piece)
                    .insert(Aside(*mesh))
                    .remove::<Mesh3d>();
            }
        }
    }
    if *metres > 0.0 {
        commands.insert_resource(
            DrawDistance::new(*metres)
                .hysteresis(SLACK)
                .every(*every)
                .resting_skins(),
        );
    }
    if *fog > 0.0 {
        commands.insert_resource(Fog::new(SKY, *fog * 0.5, *fog));
    } else {
        commands.remove_resource::<Fog>();
    }
}

/// Adds the frame before to its set, and prints a set when it is over.
fn add(stats: Res<FrameStats>, left_out: Option<Res<DrawDistanceStats>>, mut sums: ResMut<Sums>) {
    // (`First` sees the numbers of the frame before.)
    let Some((number, into)) = stats.frame.checked_sub(1).and_then(row_of) else {
        return;
    };
    if stats.frame == FIRST + 1 {
        println!("microseconds, the mean of {} frames each", HOLD - SETTLE);
        println!("{NAMES}");
    }
    let Some(Row(ground, metres, every, fog)) = ROWS.get(number) else {
        if into == 0 {
            let mut t = Checks::new();
            t.check("every set was measured", true);
            t.report();
        }
        return;
    };
    if into < SETTLE {
        if into == 0 {
            *sums = Sums::default();
        }
        return;
    }
    let p = &stats.profile;
    let values = [
        stats.work_micros,
        stats.draw_3d_micros,
        p.late_micros,
        p.collect_micros,
        p.cpu_micros,
        p.vu1_queue_micros,
        p.vu1_wait_micros,
        stats.triangles,
        p.vu1_meshes + p.cpu_meshes,
        p.culled_meshes,
        left_out.map_or(0, |left_out| left_out.measured),
    ];
    for (sum, value) in sums.sums.iter_mut().zip(values) {
        *sum += value;
    }
    sums.frames += 1;
    sums.most = sums.most.max(stats.work_micros);
    if into == HOLD - 1 {
        let mean = sums.sums.map(|sum| (sum + sums.frames / 2) / sums.frames);
        let [
            work,
            draw,
            late,
            collect,
            cpu,
            queue,
            wait,
            triangles,
            drawn,
            culled,
            measured,
        ] = mean;
        println!(
            "{:>5} {metres:>5} {every:>5} {fog:>3} | {work:>5} {:>5} {draw:>6} {late:>5} {collect:>7} {cpu:>4} {queue:>5} {wait:>5} | {triangles:>9} {drawn:>5} {culled:>6} {measured:>8}",
            GROUNDS[*ground].1, sums.most,
        );
    }
}
