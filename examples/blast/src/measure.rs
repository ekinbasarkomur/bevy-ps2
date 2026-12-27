//! The timing run: only in a build with the feature `measure`
//! (`./x ps2 blast --release --features=measure --test`), for the times in
//! `docs/blast.md`. A normal build has none of this.
//!
//! Instead of the script, the same thing goes off where the bomb lies, once in
//! [`EVERY`] frames, [`TIMES`] times over, and then the next thing of [`SETS`]. The
//! frame it goes off in, the one after (in which the game reads the hits) and the quiet
//! frames before the next are averaged each by itself. One line of microseconds a set.
//! The dummies take next to nothing, so that they live to the end; the text on the
//! screen, the debug lines and the notes for the checks are left out.
use crate::{BOMB_AT, BOTH, Yard};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ps2::{Blast, Blasted, Damage, FrameStats};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};
use rules::kind;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Sums>()
        .add_systems(First, add)
        .add_systems(Update, light);
}

const FIRST: u32 = 30;
const EVERY: u32 = 8;
const TIMES: u32 = 25;

/// The bomb of the example with next to no damage: without its walls, and with them.
const OPEN: Blast = Blast::new(6.0, Damage::new(0.01).of_kind(kind::FIRE))
    .with_inner(1.0)
    .with_filter(BOTH);
const SHELTERED: Blast = OPEN.blocked_by_walls();
/// What goes off: its name, how many at once, and the blast.
const SETS: [(&str, u32, Blast); 5] = [
    ("nothing", 0, SHELTERED),
    ("one blast, walls shelter", 1, SHELTERED),
    ("one blast, walls do not", 1, OPEN),
    ("ten blasts, walls shelter", 10, SHELTERED),
    ("ten blasts, walls do not", 10, OPEN),
];

/// Work and its part before drawing: summed over the frames of the blast, the frames
/// after it, and the quiet frames; and how many blasts were applied.
#[derive(Resource, Default)]
struct Sums {
    work: [u32; 3],
    late: [u32; 3],
    systems: [u32; 3],
    most: u32,
    quiet: u32,
    applied: u32,
    targets: u32,
}

/// The set a frame belongs to, and how many frames into it.
fn set_of(frame: u32) -> Option<(usize, u32)> {
    let since = frame.checked_sub(FIRST)?;
    let set = (since / (EVERY * TIMES)) as usize;
    (set <= SETS.len()).then_some((set, since % (EVERY * TIMES)))
}

/// Puts the blasts down.
fn light(mut commands: Commands, stats: Res<FrameStats>, yard: Res<Yard>) {
    let Some((set, into)) = set_of(stats.frame) else {
        return;
    };
    if into % EVERY != 0 {
        return;
    }
    if let Some((_, count, blast)) = SETS.get(set) {
        for _ in 0..*count {
            commands.spawn((
                blast.owned_by(yard.owner),
                Transform::from_translation(BOMB_AT),
            ));
        }
    }
}

/// Adds the frame before to its set, and prints a set when it is over.
fn add(stats: Res<FrameStats>, mut blasted: MessageReader<Blasted>, mut sums: ResMut<Sums>) {
    // (`First` sees the numbers of the frame before.)
    let Some((set, into)) = stats.frame.checked_sub(1).and_then(set_of) else {
        blasted.clear();
        return;
    };
    if stats.frame == FIRST + 1 {
        println!("microseconds, the mean of {TIMES} blasts each: work (systems, late)");
    }
    let Some((name, ..)) = SETS.get(set) else {
        if into == 0 {
            let mut t = Checks::new();
            t.check("every set was measured", true);
            t.report();
        }
        return;
    };
    if into == 0 {
        *sums = Sums::default();
    }
    for blast in blasted.read() {
        sums.applied += 1;
        sums.targets += blast.hit as u32;
    }
    let which = match into % EVERY {
        0 => 0,
        1 => 1,
        // (Two frames for what follows from a blast to be over.)
        2 | 3 => return,
        _ => 2,
    };
    sums.work[which] += stats.work_micros;
    sums.late[which] += stats.profile.late_micros;
    sums.systems[which] += stats.profile.systems_micros;
    sums.quiet += (which == 2) as u32;
    if which == 0 {
        sums.most = sums.most.max(stats.work_micros);
    }
    if into == EVERY * TIMES - 1 {
        let of = |sum: [u32; 3]| [sum[0] / TIMES, sum[1] / TIMES, sum[2] / sums.quiet];
        let (work, systems, late) = (of(sums.work), of(sums.systems), of(sums.late));
        println!(
            "{name:<26} its frame {} ({}, {}; most {}), the next {} ({}, {}), quiet {} ({}, {}); {} blasts, {} targets",
            work[0],
            systems[0],
            late[0],
            sums.most,
            work[1],
            systems[1],
            late[1],
            work[2],
            systems[2],
            late[2],
            sums.applied,
            sums.targets,
        );
    }
}
