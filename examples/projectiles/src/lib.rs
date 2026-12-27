//! Projectiles: things that fly and things that are shot, all by components. Six lanes,
//! each with a muzzle at the near end:
//!
//! - **stop** ([`Launch`], [`Magazine`], [`Team`]): three balls, one after the other,
//!   from a magazine of two rounds used in turn. Each passes a friend of the muzzle's
//!   own team, stops at the first dummy and takes 10 of its 30 [`Health`]; the third
//!   kills it ([`Died`]). The dummy behind is never touched;
//! - **pierce** ([`OnHit::Pierce`]): one ball goes through two dummies and stops at the
//!   third, hitting each once; the fourth is safe;
//! - **wall**: a ball stops at the level's wall ([`ProjectileStopped`]), and so does a
//!   shot ([`Shoot`], [`Shot`]); the dummy behind the wall is safe;
//! - **lob** (gravity): a ball thrown upwards comes down over a low wall onto a dummy;
//! - **bounce** ([`OnHit::Bounce`]): a ball dropped from three metres bounces along the
//!   floor until it lies still;
//! - **shot** ([`Shoot`]): two shots that arrive at once; the second kills the dummy.
//!
//! Nothing here asks a hit query or moves a ball itself: the game puts a `Launch` or a
//! `Shoot` on a muzzle, and reads the messages ([`HitLanded`], [`Hurt`], [`Died`],
//! [`ProjectileStopped`], [`Shot`]) to colour the dummies and count.
//!
//! Cross: every lane fires again. (F on a keyboard.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script fires,
//! so that the automatic checks see the same thing on every machine.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec3;
use bevy_ps2::{
    Camera3d, ClearColor, Clock, Collider, Collision, Color, Damage, Display, DisplaySettings,
    FirstHit, FrameStats, Hidden, HitFilter, HitLanded, InLevel, Launch, Magazine, Mesh, Mesh3d,
    Meshes, OnHit, Projectile, ProjectileStopped, Ps2Plugin, Region, Scenes, Shoot, Shot,
    StoppedBy, Text,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};
// Health and teams are rules of the game's, from the library beside the engine.
use rules::{Died, Health, HealthPlugin, Hurt, Team};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 225);
/// What a collider is, one bit each: the `layers` of [`Collider`].
const DUMMY: u16 = 2;
/// The lanes, from left to right, and where each one's muzzle is.
const BOUNCE: usize = 0;
const STOP: usize = 1;
const PIERCE: usize = 2;
const WALL: usize = 3;
const LOB: usize = 4;
const SHOT: usize = 5;
const MUZZLES: [Vec3; 6] = [
    Vec3::new(-9.0, 3.0, 0.0),
    Vec3::new(-6.0, 1.0, 0.0),
    Vec3::new(-3.0, 1.0, 0.0),
    Vec3::new(0.0, 1.0, 0.0),
    Vec3::new(3.0, 1.0, 0.0),
    Vec3::new(6.0, 1.0, 0.0),
];
/// The dummies: a name for the checks, where, and how wide. Each has 30 health, the
/// shot lane's 50.
const DUMMIES: [(&str, Vec3, f32); 10] = [
    ("friend", Vec3::new(-6.0, 1.0, -5.0), 0.5),
    ("stop", Vec3::new(-6.0, 1.0, -12.0), 0.5),
    ("stop behind", Vec3::new(-6.0, 1.0, -15.0), 0.5),
    ("pierce 1", Vec3::new(-3.0, 1.0, -8.0), 0.5),
    ("pierce 2", Vec3::new(-3.0, 1.0, -11.0), 0.5),
    ("pierce 3", Vec3::new(-3.0, 1.0, -14.0), 0.5),
    ("pierce 4", Vec3::new(-3.0, 1.0, -17.0), 0.5),
    ("behind wall", Vec3::new(0.0, 1.0, -13.0), 0.5),
    ("lob", Vec3::new(3.0, 1.0, -9.8), 0.6),
    ("shot", Vec3::new(6.0, 1.0, -8.0), 0.5),
];
/// The level's blocks, from low to high corner: the floor, the wall across the wall
/// lane (its near face at z = −10) and the low wall across the lob lane.
const FLOOR: (Vec3, Vec3) = (Vec3::new(-12.0, -0.5, -24.0), Vec3::new(12.0, 0.0, 4.0));
const HIGH_WALL: (Vec3, Vec3) = (Vec3::new(-1.5, 0.0, -10.5), Vec3::new(1.5, 3.0, -10.0));
const LOW_WALL: (Vec3, Vec3) = (Vec3::new(2.0, 0.0, -5.2), Vec3::new(4.0, 2.0, -5.0));
/// Each ball does this much.
const BALL: Damage = Damage::new(10.0);
const BULLET: Damage = Damage::new(25.0).of_kind(1);
const BALL_RADIUS: f32 = 0.15;
/// The script: the frames the stop lane fires on, the frame the other lanes fire on,
/// and the frames of the shots (the wall lane's, then the shot lane's two).
const STOP_AT: [u32; 3] = [30, 80, 130];
const FIRE_AT: u32 = 30;
const WALL_SHOT_AT: u32 = 100;
const SHOTS_AT: [u32; 2] = [60, 120];
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 260;

/// A muzzle, and which lane's.
#[derive(Component)]
struct Muzzle(usize);

/// A dummy, by its name in [`DUMMIES`].
#[derive(Component)]
struct Dummy(&'static str);

#[derive(Component)]
struct Hud;

/// What has happened so far, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    hits: Vec<HitLanded>,
    hurts: Vec<Hurt>,
    died: Vec<Died>,
    stopped: Vec<ProjectileStopped>,
    shots: Vec<Shot>,
    /// The lob: the highest it flew, and its height as it crossed the low wall.
    lob_peak: f32,
    lob_over_wall: f32,
    /// The bouncing ball: how often it turned upwards, and the lowest it was.
    bounces: u32,
    bounce_low: f32,
    rising: bool,
    /// The most balls of the stop lane in flight at once, and whether every one of
    /// them was a round of the magazine.
    most_rounds: usize,
    only_rounds: bool,
    /// How many entities there were before the first shot.
    entities_before: usize,
}

fn main() {
    println!("projectiles");
    let mut app = App::new();
    // One step per TV frame at 60 Hz: the same flight on every machine.
    app.insert_resource(DisplaySettings {
        region: Some(Region::Ntsc),
        clock: Clock::Frame,
        ..Default::default()
    })
    .add_plugins(Ps2Plugin)
    .add_plugins(HealthPlugin)
    .insert_resource(ClearColor(SKY))
    .insert_resource(Story {
        bounce_low: f32::MAX,
        only_rounds: true,
        ..Default::default()
    })
    // `record` reads these from the first frame, before the first projectile or shot
    // has registered them.
    .add_message::<ProjectileStopped>()
    .add_message::<Shot>()
    .add_systems(Startup, setup)
    .add_systems(Update, (fire, record, watch, hud).chain())
    .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, bevy_ps2::draw_hit_areas);
    }
    app.run();
}

/// The twelve triangles of a box from `low` to `high`, corners anticlockwise from outside.
fn block(low: Vec3, high: Vec3) -> [[Vec3; 3]; 12] {
    let corner = |i: usize| {
        Vec3::new(
            if i & 1 == 0 { low.x } else { high.x },
            if i & 2 == 0 { low.y } else { high.y },
            if i & 4 == 0 { low.z } else { high.z },
        )
    };
    const FACES: [[usize; 4]; 6] = [
        [1, 3, 7, 5],
        [0, 4, 6, 2],
        [2, 6, 7, 3],
        [0, 1, 5, 4],
        [4, 5, 7, 6],
        [0, 2, 3, 1],
    ];
    let mut triangles = [[Vec3::ZERO; 3]; 12];
    for (n, face) in FACES.iter().enumerate() {
        triangles[n * 2] = [corner(face[0]), corner(face[1]), corner(face[2])];
        triangles[n * 2 + 1] = [corner(face[0]), corner(face[2]), corner(face[3])];
    }
    triangles
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Meshes>,
    mut scenes: ResMut<Scenes>,
    display: Res<Display>,
) {
    // The level: each block a mesh to see and triangles to meet. It is made in code,
    // so the muzzles say which level their shots meet (`InLevel`).
    let mut triangles = Vec::new();
    for ((low, high), color) in [
        (FLOOR, Color(110, 150, 95)),
        (HIGH_WALL, Color(160, 130, 110)),
        (LOW_WALL, Color(160, 130, 110)),
    ] {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    let level = InLevel(scenes.add_collision(Collision::from_triangles(triangles)));

    // The muzzles: small boxes that look along −z. The stop lane's is on team 1 and
    // has a magazine of two rounds, made here and never spawned again.
    let barrel = meshes.add(Mesh::cuboid(Vec3::new(0.3, 0.3, 0.6)));
    let ball = meshes.add(Mesh::sphere(BALL_RADIUS, 5, 8));
    for (lane, at) in MUZZLES.into_iter().enumerate() {
        let muzzle = commands
            .spawn((
                Muzzle(lane),
                level,
                Mesh3d::new(barrel, Color(70, 70, 80)),
                Transform::from_translation(at),
            ))
            .id();
        if lane == STOP {
            let rounds = [0, 1].map(|_| {
                commands
                    .spawn((Mesh3d::new(ball, Color(250, 220, 90)), Transform::IDENTITY))
                    .id()
            });
            commands
                .entity(muzzle)
                .insert((Team(1), Magazine::new(rounds)));
        }
    }

    // The dummies: balls on the dummy layer, with health. Their mask is 0: they notice
    // nothing themselves.
    for (name, at, radius) in DUMMIES {
        let mesh = meshes.add(Mesh::sphere(radius, 6, 10));
        let health = if name == "shot" { 50.0 } else { 30.0 };
        let mut dummy = commands.spawn((
            Dummy(name),
            Health::new(health),
            Collider::sphere(radius).with_layers(DUMMY, 0),
            Mesh3d::new(mesh, Color(240, 240, 240)),
            Transform::from_translation(at),
        ));
        if name == "friend" {
            dummy.insert((Team(1), Mesh3d::new(mesh, Color(90, 140, 240))));
        }
    }

    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_xyz(-1.5, 10.0, 11.0).looking_at(Vec3::new(-1.5, 0.5, -8.0), Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// What each lane fires: a `Launch` on its muzzle. The engine does the rest.
fn round(lane: usize) -> Launch {
    let ball = Projectile::new(Vec3::ZERO, BALL)
        .with_radius(BALL_RADIUS)
        .with_filter(HitFilter::mask(DUMMY));
    match lane {
        BOUNCE => Launch::new(
            ball.with_gravity(9.8)
                .on_hit(OnHit::Bounce(0.6))
                .with_life(3.0),
            4.0,
        ),
        PIERCE => Launch::new(ball.on_hit(OnHit::Pierce(2)), 20.0),
        // Up and forwards: it comes down 9.8 metres on.
        LOB => Launch::new(ball.with_gravity(9.8), 10.0).towards(Vec3::new(0.0, 0.6, -0.8)),
        _ => Launch::new(ball, 30.0),
    }
}

/// Puts a `Launch` or a `Shoot` on the muzzles: by the script, or when Cross is pressed.
fn fire(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    muzzles: Query<(Entity, &Muzzle)>,
    mut commands: Commands,
) {
    let scripted = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    let pressed = !scripted
        && gamepads
            .iter()
            .any(|gamepad| gamepad.just_pressed(GamepadButton::South));
    for (muzzle, &Muzzle(lane)) in &muzzles {
        let launch = if scripted {
            match lane {
                STOP => STOP_AT.contains(&stats.frame),
                SHOT => false,
                _ => stats.frame == FIRE_AT,
            }
        } else {
            pressed && lane != SHOT
        };
        let shoot = if scripted {
            (lane == WALL && stats.frame == WALL_SHOT_AT)
                || (lane == SHOT && SHOTS_AT.contains(&stats.frame))
        } else {
            pressed && lane == SHOT
        };
        if launch {
            commands.entity(muzzle).insert(round(lane));
        }
        if shoot {
            let shot = Shoot::new(BULLET, 40.0).with_filter(HitFilter::mask(DUMMY));
            commands.entity(muzzle).insert(shot);
        }
    }
}

/// Reads what the engine says happened, and colours the dummies by their health.
#[allow(clippy::too_many_arguments)]
fn record(
    mut hits: MessageReader<HitLanded>,
    mut hurts: MessageReader<Hurt>,
    mut died: MessageReader<Died>,
    mut stopped: MessageReader<ProjectileStopped>,
    mut shots: MessageReader<Shot>,
    mut story: ResMut<Story>,
    mut dummies: Query<(&Health, &mut Mesh3d), With<Dummy>>,
) {
    story.hits.extend(hits.read().copied());
    story.died.extend(died.read().copied());
    story.stopped.extend(stopped.read().copied());
    story.shots.extend(shots.read().copied());
    for hurt in hurts.read() {
        story.hurts.push(*hurt);
        if let Ok((health, mut mesh)) = dummies.get_mut(hurt.target) {
            let left = (health.fraction() * 200.0) as u8;
            mesh.color = if health.is_dead() {
                Color(60, 50, 50)
            } else {
                Color(240, 40 + left, 40 + left)
            };
        }
    }
}

/// Follows the balls in flight for the checks: the lob's height, the bounces, and how
/// many balls the stop lane has in the air.
fn watch(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    muzzles: Query<(Entity, &Muzzle, Option<&Magazine>)>,
    balls: Query<(Entity, &Projectile, &Transform)>,
    everything: Query<Entity>,
) {
    if stats.frame == FIRE_AT - 1 {
        story.entities_before = everything.iter().count();
    }
    let muzzle = |lane: usize| muzzles.iter().find(|(_, muzzle, _)| muzzle.0 == lane);
    let of = |lane: usize| {
        let owner = muzzle(lane).map(|(entity, ..)| entity);
        balls
            .iter()
            .filter(move |(_, ball, _)| ball.flying && ball.owner == owner)
    };
    for (_, _, at) in of(LOB) {
        story.lob_peak = story.lob_peak.max(at.translation.y);
        if (at.translation.z - LOW_WALL.1.z).abs() < 0.1 {
            story.lob_over_wall = at.translation.y;
        }
    }
    for (_, ball, at) in of(BOUNCE) {
        story.bounce_low = story.bounce_low.min(at.translation.y);
        let rising = ball.velocity.y > 0.0;
        if rising && !story.rising {
            story.bounces += 1;
        }
        story.rising = rising;
    }
    let rounds = muzzle(STOP).and_then(|(.., magazine)| magazine.map(Magazine::rounds));
    let flying = of(STOP).count();
    let only = of(STOP).all(|(ball, ..)| rounds.is_some_and(|rounds| rounds.contains(&ball)));
    story.most_rounds = story.most_rounds.max(flying);
    story.only_rounds &= only;
}

/// Rewrites the line of text ten times a second.
fn hud(stats: Res<FrameStats>, story: Res<Story>, mut texts: Query<&mut Text, With<Hud>>) {
    if stats.frame % 6 != 0 {
        return;
    }
    if let Ok(mut text) = texts.single_mut() {
        text.text = format!(
            "HITS {}  HURT {}  DIED {}  STOPPED {}  SHOTS {}",
            story.hits.len(),
            story.hurts.len(),
            story.died.len(),
            story.stopped.len(),
            story.shots.len()
        );
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    dummies: Query<(Entity, &Dummy, &Health)>,
    muzzles: Query<(Entity, &Muzzle, Option<&Magazine>)>,
    rounds: Query<(&Projectile, Has<Hidden>)>,
    everything: Query<Entity>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let dummy = |name: &str| {
        dummies
            .iter()
            .find(|(_, dummy, _)| dummy.0 == name)
            .map(|(entity, _, health)| (entity, health.now))
    };
    let left = |name: &str| dummy(name).map_or(-1.0, |(_, left)| left);
    let entity = |name: &str| dummy(name).map(|(entity, _)| entity);
    let muzzle = |lane: usize| {
        muzzles
            .iter()
            .find(|(_, muzzle, _)| muzzle.0 == lane)
            .map(|(entity, ..)| entity)
    };
    // How often a dummy was hit, and where the ball that stopped at it (or at the
    // level, in a lane) ended.
    let hits_on = |name: &str| {
        story
            .hits
            .iter()
            .filter(|hit| Some(hit.target) == entity(name))
            .count()
    };
    let stopped_in = |x: f32, by: StoppedBy| {
        story
            .stopped
            .iter()
            .find(|stopped| (stopped.at.x - x).abs() < 0.5 && stopped.by == by)
            .map(|stopped| stopped.at)
    };
    println!(
        "frame {}: {} hits, {} hurt, {} died, {} stopped, {} shots; lob peak {:.2} over the wall at {:.2}; \
         {} bounces, lowest {:.3}; most rounds {}; entities {} then {}",
        stats.frame,
        story.hits.len(),
        story.hurts.len(),
        story.died.len(),
        story.stopped.len(),
        story.shots.len(),
        story.lob_peak,
        story.lob_over_wall,
        story.bounces,
        story.bounce_low,
        story.most_rounds,
        story.entities_before,
        everything.iter().count(),
    );

    // The stop lane.
    t.check(
        "three balls stopped at the first dummy and took all of its health",
        hits_on("stop") == 3 && left("stop") == 0.0,
    );
    t.check(
        "the dummy behind it and the friend on the muzzle's team were not hit",
        left("stop behind") == 30.0 && left("friend") == 30.0 && hits_on("friend") == 0,
    );
    t.check(
        "the third hit killed it, and the message names the muzzle",
        story
            .died
            .iter()
            .filter(|died| Some(died.entity) == entity("stop"))
            .map(|died| Some(died.by) == muzzle(STOP))
            .eq([true]),
    );
    t.check(
        "each ball stopped at the dummy's near side",
        story
            .stopped
            .iter()
            .filter(|stopped| Some(stopped.by) == entity("stop").map(StoppedBy::Target))
            .map(|stopped| (stopped.at.z - (-12.0 + 0.5 + BALL_RADIUS)).abs() < 0.01)
            .eq([true; 3]),
    );
    // The magazine: its two rounds flew in turn, nothing was spawned, and now they
    // wait, hidden.
    let magazine = muzzles
        .iter()
        .find_map(|(_, muzzle, magazine)| magazine.filter(|_| muzzle.0 == STOP));
    t.check(
        "the three balls were the magazine's two rounds, used in turn",
        story.only_rounds && story.most_rounds == 1,
    );
    t.check(
        "the rounds wait hidden, and no entity was added or lost",
        magazine.is_some_and(|magazine| {
            magazine.rounds().len() == 2
                && magazine.rounds().iter().all(|&round| {
                    rounds
                        .get(round)
                        .is_ok_and(|(ball, hidden)| !ball.flying && hidden)
                })
        }) && everything.iter().count() == story.entities_before,
    );
    // The pierce lane.
    t.check(
        "the piercing ball hit three dummies once each and not the fourth",
        ["pierce 1", "pierce 2", "pierce 3"]
            .iter()
            .all(|name| hits_on(name) == 1 && left(name) == 20.0)
            && hits_on("pierce 4") == 0
            && left("pierce 4") == 30.0,
    );
    t.check(
        "it went through two and stopped at the third",
        entity("pierce 3").is_some_and(|third| {
            stopped_in(-3.0, StoppedBy::Target(third))
                .is_some_and(|at| (at.z - (-14.0 + 0.5 + BALL_RADIUS)).abs() < 0.01)
        }),
    );
    // The wall lane.
    t.check(
        "a ball stopped at the wall, touching it",
        stopped_in(0.0, StoppedBy::Level).is_some_and(|at| {
            (at.z - (HIGH_WALL.1.z + BALL_RADIUS)).abs() < 0.01 && (at.y - 1.0).abs() < 0.01
        }),
    );
    let wall_shot = story
        .shots
        .iter()
        .find(|shot| Some(shot.shooter) == muzzle(WALL));
    t.check(
        "a shot stopped at the wall too, and the dummy behind it is whole",
        wall_shot.is_some_and(|shot| {
            matches!(shot.hit, Some(FirstHit::Level(_))) && (shot.to.z - HIGH_WALL.1.z).abs() < 0.01
        }) && left("behind wall") == 30.0,
    );
    // The lob.
    t.check(
        "the lobbed ball flew over the low wall and came down on the dummy",
        story.lob_peak > 2.7
            && story.lob_over_wall > LOW_WALL.1.y + BALL_RADIUS
            && hits_on("lob") == 1
            && left("lob") == 20.0,
    );
    // The bounce.
    t.check(
        "the dropped ball bounced several times and never sank into the floor",
        story.bounces >= 3 && story.bounce_low > BALL_RADIUS - 0.01,
    );
    // It keeps 0.6 of its speed at each bounce: after five it is slower than half a
    // metre a second, which counts as lying still.
    t.check(
        "it came to rest on the floor before its time was up",
        story
            .stopped
            .iter()
            .filter(|stopped| (stopped.at.x - MUZZLES[BOUNCE].x).abs() < 0.5)
            .map(|stopped| (stopped.by, (stopped.at.y - BALL_RADIUS).abs() < 0.01))
            .eq([(StoppedBy::Level, true)]),
    );
    // The shots.
    let shots: Vec<_> = story
        .shots
        .iter()
        .filter(|shot| Some(shot.shooter) == muzzle(SHOT))
        .collect();
    t.check(
        "two shots met the dummy's near side at once",
        shots.len() == 2
            && shots.iter().all(|shot| {
                shot.hit.and_then(|hit| hit.entity()) == entity("shot")
                    && (shot.to.z - (-8.0 + 0.5)).abs() < 0.01
            }),
    );
    t.check(
        "the second shot killed it: two hits of 25 on 50 health, one death",
        hits_on("shot") == 2
            && left("shot") == 0.0
            && story
                .died
                .iter()
                .filter(|died| Some(died.entity) == entity("shot"))
                .count()
                == 1,
    );
    // Altogether.
    t.check(
        "every hit lowered a health: 9 hits, 9 hurts, 2 deaths, 7 balls stopped, 3 shots",
        (
            story.hits.len(),
            story.hurts.len(),
            story.died.len(),
            story.stopped.len(),
            story.shots.len(),
        ) == (9, 9, 2, 7, 3),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; fire with Cross from now on
}
