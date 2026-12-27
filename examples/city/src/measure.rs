//! The timing run: only in a build with the feature `measure`
//! (`./x ps2 city --release --features=measure --test`), for the times in
//! `docs/distances.md`. A normal build has none of this.
//!
//! The camera stands at the street corner of the tour (x = 215) and then at the start
//! of the long street (x = 0), and looks east. One set of settings after another
//! ([`ROWS`]) is held for [`HOLD`] frames; the first [`SETTLE`] are left out and the
//! rest averaged. One line of microseconds a set. Everything lives on meanwhile: cars
//! drive and pedestrians walk, so the game's usual setting is measured several times,
//! to show how far two readings of one thing are apart.
//!
//! Two things differ from the example, so that the times are a game's: only the ground
//! in play has meshes (the example hides the other two, and what is hidden is still
//! passed over by the draw distance's job), and the counting for the numbers on screen
//! and for the tour's checks is left out.
use crate::kinds::{Building, Ground, Player};
use crate::{DRAW, PIECES, SLACK, Settings, with};
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{
    Camera3d, DrawDistance, DrawDistanceStats, DrawWithin, FollowCamera, FrameStats, Lod, Mesh3d,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Sums>()
        .add_systems(Startup, awake.after(crate::setup))
        .add_systems(First, add)
        .add_systems(Update, before.after(crate::arrive).before(crate::apply))
        .add_systems(Update, after.after(crate::apply));
}

/// The frame the first set begins (the tiles are in by then), the frames each set is
/// held, and those left out first.
const FIRST: u32 = 300;
const HOLD: u32 = 114;
const SETTLE: u32 = 14;

/// The street corner (the player starts there in this build) and the west end of the
/// long street.
pub(crate) const CORNER: Vec3 = Vec3::new(215.0, 0.0, 5.0);
const STREET: Vec3 = Vec3::new(0.0, 0.0, 5.0);

/// What is unusual about a set.
#[derive(Clone, Copy, PartialEq, Debug)]
enum But {
    Nothing,
    /// The skins of pedestrians out of range are bent all the same. (Must come first:
    /// a game that has asked for resting skins keeps them.)
    Awake,
    /// The distance job looks at a share of the things a frame.
    Every(u8),
    /// The blocks and the hall change version at these distances.
    Lods(f32, f32),
    /// Buildings have a draw distance too, in metres.
    Buildings(f32),
    /// Not measured: the player goes to the west end, and the tiles there come in.
    ToTheStreet,
}

const OFF: usize = DRAW.len() - 1;
const USUAL: Settings = with(2, 1, true);
use But::*;
const ROWS: [(Settings, But); 38] = [
    (USUAL, Awake),
    (USUAL, Nothing),
    // Every distance with every size of piece, without fog.
    (with(0, 0, false), Nothing),
    (with(1, 0, false), Nothing),
    (with(2, 0, false), Nothing),
    (with(3, 0, false), Nothing),
    (with(OFF, 0, false), Nothing),
    (with(0, 1, false), Nothing),
    (with(1, 1, false), Nothing),
    (with(2, 1, false), Nothing),
    (with(3, 1, false), Nothing),
    (with(OFF, 1, false), Nothing),
    (USUAL, Nothing),
    (with(0, 2, false), Nothing),
    (with(1, 2, false), Nothing),
    (with(2, 2, false), Nothing),
    (with(3, 2, false), Nothing),
    (with(OFF, 2, false), Nothing),
    // With its fog.
    (with(0, 1, true), Nothing),
    (with(1, 1, true), Nothing),
    (with(3, 1, true), Nothing),
    (with(OFF, 1, true), Nothing),
    (USUAL, Nothing),
    (USUAL, Every(4)),
    (USUAL, Every(8)),
    (USUAL, Buildings(100.0)),
    // The west end of the street, where most of the city is in view.
    (USUAL, ToTheStreet),
    (USUAL, ToTheStreet),
    (USUAL, ToTheStreet),
    (USUAL, Nothing),
    (with(2, 1, false), Nothing),
    (with(3, 1, false), Nothing),
    (with(OFF, 1, false), Nothing),
    (with(2, 1, false), Lods(20.0, 40.0)),
    (with(2, 1, false), Lods(40.0, 80.0)),
    (with(2, 1, false), Lods(1000.0, 2000.0)),
    (with(2, 1, false), Buildings(100.0)),
    (USUAL, Nothing),
];

const NAMES: &str = "piece  dist   fog |  work   max period systems  late draw3d collect  cpu queue  wait | triangles drawn culled measured";

/// What is summed over the frames of a set.
#[derive(Resource, Default)]
struct Sums {
    frames: u32,
    most: u32,
    sums: [u32; 13],
}

/// The set a frame belongs to, and which of its frames it is.
fn row_of(frame: u32) -> Option<(usize, u32)> {
    let since = frame.checked_sub(FIRST)?;
    let row = (since / HOLD) as usize;
    (row <= ROWS.len()).then_some((row, since % HOLD))
}

/// The first set is without resting skins, so the game must not have asked for them yet.
fn awake(mut commands: Commands) {
    commands.insert_resource(DrawDistance::new(80.0).hysteresis(SLACK));
}

/// Puts the camera and the player in their place, and a set's settings on the d-pad's
/// resource (which `apply` then puts to work).
fn before(
    mut commands: Commands,
    stats: Res<FrameStats>,
    mut settings: ResMut<Settings>,
    mut players: Query<&mut Transform, (With<Player>, Without<Camera3d>)>,
    mut cameras: Query<(Entity, &mut Transform, Has<FollowCamera>), With<Camera3d>>,
) {
    let Ok((camera, mut eye, follows)) = cameras.single_mut() else {
        return;
    };
    if follows {
        commands.entity(camera).remove::<FollowCamera>();
    }
    let place = |eye: &mut Transform, at: Vec3| {
        *eye = Transform::from_translation(at + Vec3::new(-7.0, 3.2, 0.0))
            .looking_at(at + Vec3::new(0.0, 1.4, 0.0), Vec3::Y);
    };
    if stats.frame < FIRST {
        place(&mut eye, CORNER);
    }
    let Some((number, 0)) = row_of(stats.frame) else {
        return;
    };
    let Some((wanted, but)) = ROWS.get(number) else {
        return;
    };
    if *settings != *wanted {
        *settings = *wanted;
    }
    if *but == ToTheStreet {
        place(&mut eye, STREET);
        if let Ok(mut player) = players.single_mut() {
            player.translation = STREET;
        }
    }
}

/// A mesh taken off its entity while its ground is not the one in play.
#[derive(Component)]
struct Aside(Mesh3d);

/// What is unusual about a set, and the grounds: after `apply`.
fn after(
    mut commands: Commands,
    stats: Res<FrameStats>,
    grounds: Query<(Entity, &Ground, Option<&Children>)>,
    shown: Query<&Mesh3d>,
    aside: Query<&Aside>,
    mut buildings: Query<(Option<&mut Lod>, &mut DrawWithin), With<Building>>,
) {
    let Some((number, into)) = row_of(stats.frame) else {
        return;
    };
    let Some((settings, but)) = ROWS.get(number) else {
        return;
    };
    // (Once more a little later: a tile may just have come in.)
    if into == 0 || into == 4 {
        for (entity, ground, children) in &grounds {
            let pieces: Vec<Entity> = children.into_iter().flat_map(|c| c.iter()).collect();
            for piece in core::iter::once(entity).chain(pieces) {
                if ground.pieces == PIECES[settings.pieces] {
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
    }
    if into != 1 {
        return;
    }
    let distance = DRAW[settings.draw];
    if distance > 0.0 && *but != Awake {
        let every = match but {
            Every(frames) => *frames,
            _ => 1,
        };
        commands.insert_resource(
            DrawDistance::new(distance)
                .hysteresis(SLACK)
                .every(every)
                .resting_skins(),
        );
    }
    let (near, far) = match but {
        Lods(near, far) => (*near, *far),
        _ => (27.0, 53.0),
    };
    let within = match but {
        Buildings(metres) => DrawWithin::new(*metres),
        _ => DrawWithin::ALWAYS,
    };
    for (lod, mut own) in &mut buildings {
        *own = within;
        if let Some(mut lod) = lod
            && let [(finest, _), (middle, _), (coarsest, _)] = *lod.levels()
        {
            *lod = Lod::new(finest).then(middle, near).then(coarsest, far);
        }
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
    let Some((settings, but)) = ROWS.get(number) else {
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
        stats.period_micros,
        p.systems_micros,
        p.late_micros,
        stats.draw_3d_micros,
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
        let [
            work,
            period,
            systems,
            late,
            draw,
            collect,
            cpu,
            queue,
            wait,
            triangles,
            drawn,
            culled,
            measured,
        ] = sums.sums.map(|sum| (sum + sums.frames / 2) / sums.frames);
        println!(
            "{:>5} {:>5} {:>5} | {work:>5} {:>5} {period:>6} {systems:>7} {late:>5} {draw:>6} {collect:>7} {cpu:>4} {queue:>5} {wait:>5} | {triangles:>9} {drawn:>5} {culled:>6} {measured:>8}  {but:?}",
            PIECES[settings.pieces], DRAW[settings.draw], settings.fog, sums.most,
        );
    }
}
