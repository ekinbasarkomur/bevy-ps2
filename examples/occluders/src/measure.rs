//! The timing run: only in a build with the feature `measure`
//! (`./x ps2 occluders --release --features=measure --test`), for the times in
//! `docs/occluders.md`. A normal build has none of this.
//!
//! The camera stands at one place after another ([`HERE`]), and at each the same view is
//! drawn with occlusion off, with the usual eight occluders at most, and with four.
//! Each is held for [`HOLD`] frames; the first [`SETTLE`] are left out and the rest
//! averaged. One line of microseconds a set. The things move as in the example; the
//! numbers on screen and the notes for the checks are left out.
use crate::{ABOVE, PLACES, START, eye_at_place, settings};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{Camera3d, FrameStats, Occlusion, OcclusionStats};
use bevy_transform::components::Transform;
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

/// The places: those of the example that are at street level, the roof and high above
/// (by their number in `PLACES`), and the player's view from above.
const HERE: [Option<usize>; 9] = [
    Some(0),
    Some(1),
    Some(2),
    Some(3),
    Some(4),
    Some(5),
    Some(10),
    Some(7),
    None,
];
/// The most occluders used, 0 for occlusion off.
const MOST: [u8; 3] = [0, 8, 4];
const ROWS: usize = HERE.len() * MOST.len();

const NAMES: &str = "place                   most |  work   max  late collect draw3d  cpu queue  wait | triangles drawn culled used tested hidden copies";

/// What is summed over the frames of a set.
#[derive(Resource, Default)]
struct Sums {
    frames: u32,
    most: u32,
    sums: [u32; 14],
}

/// The set a frame belongs to, and which of its frames it is.
fn row_of(frame: u32) -> Option<(usize, u32)> {
    let since = frame.checked_sub(FIRST)?;
    let row = (since / HOLD) as usize;
    (row <= ROWS).then_some((row, since % HOLD))
}

/// Puts a set's camera and occlusion in place in its first frame.
fn switch(
    mut commands: Commands,
    stats: Res<FrameStats>,
    mut cameras: Query<&mut Transform, With<Camera3d>>,
) {
    let Some((row, 0)) = row_of(stats.frame) else {
        return;
    };
    let Some(here) = HERE.get(row / MOST.len()) else {
        return;
    };
    if let Ok(mut eye) = cameras.single_mut() {
        *eye = match here {
            Some(number) => eye_at_place(*number),
            None => Transform::from_xyz(START, ABOVE, 0.0)
                .looking_to(Vec3::new(0.62, -0.78, 0.0), Vec3::Y),
        };
    }
    match MOST[row % MOST.len()] {
        0 => commands.remove_resource::<Occlusion>(),
        most => commands.insert_resource(settings().max_occluders(most)),
    }
}

/// Adds the frame before to its set, and prints a set when it is over.
fn add(stats: Res<FrameStats>, left_out: Option<Res<OcclusionStats>>, mut sums: ResMut<Sums>) {
    // (`First` sees the numbers of the frame before.)
    let Some((row, into)) = stats.frame.checked_sub(1).and_then(row_of) else {
        return;
    };
    if stats.frame == FIRST + 1 {
        println!("microseconds, the mean of {} frames each", HOLD - SETTLE);
        println!("{NAMES}");
    }
    let Some(here) = HERE.get(row / MOST.len()) else {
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
    let [used, tested, hidden, copies] = left_out.map_or([0; 4], |left_out| {
        [
            left_out.used,
            left_out.tested,
            left_out.hidden,
            left_out.copies,
        ]
    });
    let values = [
        stats.work_micros,
        p.late_micros,
        p.collect_micros,
        stats.draw_3d_micros,
        p.cpu_micros,
        p.vu1_queue_micros,
        p.vu1_wait_micros,
        stats.triangles,
        p.vu1_meshes + p.cpu_meshes,
        p.culled_meshes,
        used,
        tested,
        hidden,
        copies,
    ];
    for (sum, value) in sums.sums.iter_mut().zip(values) {
        *sum += value;
    }
    sums.frames += 1;
    sums.most = sums.most.max(stats.work_micros);
    if into == HOLD - 1 {
        let [
            work,
            late,
            collect,
            draw,
            cpu,
            queue,
            wait,
            triangles,
            drawn,
            culled,
            used,
            tested,
            hidden,
            copies,
        ] = sums.sums.map(|sum| (sum + sums.frames / 2) / sums.frames);
        println!(
            "{:<23} {:>4} | {work:>5} {:>5} {late:>5} {collect:>7} {draw:>6} {cpu:>4} {queue:>5} {wait:>5} | {triangles:>9} {drawn:>5} {culled:>6} {used:>4} {tested:>6} {hidden:>6} {copies:>6}",
            here.map_or("60 M UP, LOOKING DOWN", |number| PLACES[number].name),
            MOST[row % MOST.len()],
            sums.most,
        );
    }
}
