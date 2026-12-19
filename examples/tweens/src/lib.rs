//! Time, tweens and random numbers: one screen with everything `docs/time.md` describes.
//!
//! - **Sixteen easing curves** side by side: each row is a small quad with a
//!   `Tween::translate` that goes right and back for ever ([`Repeat::PingPong`]), every
//!   row along another curve. The two thin lines mark the start and the end, so the
//!   curves that swing past them (back, elastic) can be seen to do so.
//! - **VALUE**: a `Tween<f32>`, a number that changes by itself; the game reads it and
//!   makes it the length of a bar.
//! - **COOLDOWN**: hold ✕ and a shot leaves twice a second, however long the button is
//!   held: a [`Cooldown`]. The bar is its `fraction`. Each shot is moved and coloured by
//!   two tweens and removed when the first has `just_finished`.
//! - **A delay**: 1.5 seconds in, a [`Delay`] runs out and twelve stars pop up where the
//!   seeded [`Rng`] puts them: the same places in every run and on every platform.
//!   Bevy's own `commands.delayed()` writes the words on the right a second later.
//! - **A sequence**: the square at the bottom runs round a path of four steps, each with
//!   a curve of its own, for ever ([`Repeat::Loop`]).
//! - A sprite fades out and in (`Tween::fade`), the title changes colour (`Tween::tint`)
//!   and the cube turns there and back (`Tween::rotate`).
//! - The numbers at the bottom: shots fired, steps of Bevy's `FixedUpdate` schedule
//!   (25 a second here, whatever the TV's frame rate) and beats of a repeating Bevy
//!   `Timer` (4 a second).
//!
//! ✕: fire. (Keyboard, on the web and in the PC's window: Space.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and ✕ counts as held,
//! so that the automatic checks see the same thing every time. In the PC's window and on
//! the web page ✕ is the player's from the start; F1 (or "Play by itself" on the page)
//! starts the program again, playing by itself.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::tween::{self, Opacity, Rotation, Scale, Tint, Translation};
use bevy_ps2::{
    Camera3d, ClearColor, Color, Cooldown, Delay, Display, Ease, FrameStats, Mesh, Mesh3d, Meshes,
    Ps2Plugin, Quad, Repeat, Rng, Sprite, Text, Tween,
};
use bevy_time::{DelayedCommandsExt, Fixed, Time, Timer, TimerMode};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const DARK: Color = Color(16, 18, 34);
const DIM: Color = Color(70, 76, 110);
const PALE: Color = Color(200, 205, 230);
const GOLD: Color = Color(255, 200, 40);
const RED: Color = Color(230, 60, 50);
const GREEN: Color = Color(90, 220, 120);
const BLUE: Color = Color(90, 150, 255);
const STARS: [Color; 4] = [GOLD, RED, GREEN, BLUE];

/// The curves shown, top to bottom, with the names Bevy gives them.
const CURVES: [(&str, Ease); 16] = [
    ("LINEAR", Ease::Linear),
    ("QUADRATIC IN", Ease::QuadraticIn),
    ("QUADRATIC OUT", Ease::QuadraticOut),
    ("QUADRATIC IN OUT", Ease::QuadraticInOut),
    ("CUBIC IN", Ease::CubicIn),
    ("CUBIC OUT", Ease::CubicOut),
    ("CUBIC IN OUT", Ease::CubicInOut),
    ("BACK IN", Ease::BackIn),
    ("BACK OUT", Ease::BackOut),
    ("BACK IN OUT", Ease::BackInOut),
    ("BOUNCE IN", Ease::BounceIn),
    ("BOUNCE OUT", Ease::BounceOut),
    ("BOUNCE IN OUT", Ease::BounceInOut),
    ("ELASTIC IN", Ease::ElasticIn),
    ("ELASTIC OUT", Ease::ElasticOut),
    ("ELASTIC IN OUT", Ease::ElasticInOut),
];
/// Where a row's quad starts and ends, and how long one way takes.
const FROM: f32 = -110.0;
const TO: f32 = 190.0;
const ONE_WAY: f32 = 2.0;
/// The left edge of the words and of the two bars.
const LEFT: f32 = -310.0;
const BARS: f32 = -110.0;
/// The VALUE bar grows to this many pixels in this many seconds.
const VALUE: f32 = 300.0;
const VALUE_SECONDS: f32 = 2.5;
/// Seconds between two shots, and how long a shot flies.
const RELOAD: f32 = 0.5;
const FLIGHT: f32 = 0.8;
/// When the stars appear, how many, and the corner of the patch they appear in.
const STARS_AFTER: f32 = 1.5;
const STAR_COUNT: usize = 12;
const PATCH: Vec2 = Vec2::new(-305.0, -196.0);
/// The corners the square at the bottom runs round, half a second a side.
const PATH: [Vec3; 4] = [
    Vec3::new(-60.0, -185.0, 0.0),
    Vec3::new(10.0, -185.0, 0.0),
    Vec3::new(10.0, -135.0, 0.0),
    Vec3::new(-60.0, -135.0, 0.0),
];
/// The fixed schedule runs every 40 ms and the Bevy timer beats every 250 ms.
const STEP: Duration = Duration::from_millis(40);
const BEAT: f32 = 0.25;
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 200;

/// A row's quad: which curve it follows.
#[derive(Component)]
struct Row(usize);

#[derive(Component)]
struct ValueBar;

#[derive(Component)]
struct ReloadBar;

#[derive(Component)]
struct Launcher;

#[derive(Component)]
struct Shot;

/// The entity whose `Delay` brings the stars.
#[derive(Component)]
struct Scatter;

#[derive(Component)]
struct Star;

/// What Bevy's delayed commands spawned.
#[derive(Component)]
struct Later;

#[derive(Component)]
struct Runner;

#[derive(Component)]
struct Title;

#[derive(Component)]
struct Hud;

/// A Bevy timer the game ticks itself.
#[derive(Resource)]
struct Beat(Timer);

/// What has happened so far.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
struct Counts {
    shots: u32,
    landed: u32,
    scatters: u32,
    steps: u32,
    beats: u32,
}

/// Whether ✕ is held, by the player or by the script.
#[derive(Resource, Default)]
struct Fire(bool);

fn main() {
    println!("tweens");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DARK))
        // Bevy's fixed schedule runs 64 times a second unless told otherwise.
        .insert_resource(Time::<Fixed>::from_duration(STEP))
        .insert_resource(Beat(Timer::from_seconds(BEAT, TimerMode::Repeating)))
        .init_resource::<Counts>()
        .init_resource::<Fire>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, step)
        .add_systems(
            Update,
            (button, fire, land, scatter, beat, bars, hud, checks).chain(),
        )
        .run();
}

/// Words that start at `left`: a `Text` is placed by its middle.
fn words(text: &str, scale: i32, color: Color, left: f32, y: f32) -> (Text, Transform) {
    let middle = left + (text.len() as i32 * 8 * scale) as f32 / 2.0;
    (
        Text::new(text, scale, color),
        Transform::from_xyz(middle, y, 2.0),
    )
}

/// A bar that starts at `BARS` and is `length` pixels long: a `Quad` is placed by its
/// middle too.
fn bar(length: f32, at: &mut Transform, quad: &mut Quad) {
    quad.size.x = length;
    at.translation.x = BARS + length / 2.0;
}

fn setup(mut commands: Commands, mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    // The curves: two lines, and a name and a quad for each.
    for x in [FROM, TO] {
        commands.spawn((
            Quad {
                size: Vec2::new(1.0, 272.0),
                color: DIM,
            },
            Transform::from_xyz(x, 77.0, 0.0),
        ));
    }
    for (row, (name, ease)) in CURVES.into_iter().enumerate() {
        let y = 205.0 - row as f32 * 17.0;
        commands.spawn(words(name, 1, PALE, LEFT, y));
        commands.spawn((
            Row(row),
            Quad {
                size: Vec2::splat(9.0),
                color: STARS[row % 4],
            },
            Tween::translate(Vec3::new(FROM, y, 1.0), Vec3::new(TO, y, 1.0), ONE_WAY)
                .ease(ease)
                .repeat(Repeat::PingPong),
        ));
    }

    // A number that changes by itself, shown as a bar.
    commands.spawn(words("VALUE", 1, PALE, LEFT, -80.0));
    commands.spawn((
        ValueBar,
        Quad {
            size: Vec2::new(0.0, 8.0),
            color: GREEN,
        },
        Transform::from_xyz(BARS, -80.0, 1.0),
        Tween::value(0.0, VALUE, VALUE_SECONDS).ease(Ease::CubicInOut),
    ));

    // The launcher and how far its cooldown has come.
    commands.spawn(words("COOLDOWN", 1, PALE, LEFT, -105.0));
    commands.spawn((Launcher, Cooldown::new(RELOAD)));
    commands.spawn((
        ReloadBar,
        Quad {
            size: Vec2::new(0.0, 8.0),
            color: GOLD,
        },
        Transform::from_xyz(BARS, -105.0, 1.0),
    ));

    // Things that happen later: once with a component, once with Bevy's delayed commands.
    commands.spawn((Scatter, Delay::new(STARS_AFTER)));
    commands
        .delayed()
        .secs(STARS_AFTER + 1.0)
        .spawn((Later, words("DELAYED COMMAND", 1, PALE, 60.0, -195.0)));

    // A sequence: round the path, each side along another curve, for ever.
    commands.spawn((
        Runner,
        Quad {
            size: Vec2::splat(12.0),
            color: BLUE,
        },
        Tween::translate(PATH[0], PATH[1], 0.5)
            .ease(Ease::QuadraticInOut)
            .then(PATH[2], 0.5)
            .ease(Ease::BackOut)
            .then(PATH[3], 0.5)
            .ease(Ease::BounceOut)
            .then(PATH[0], 0.5)
            .repeat(Repeat::Loop),
    ));

    // A sprite that fades out and in, and a title that changes colour.
    let white = display.load_texture(8, 8, &[0x80FF_FFFF; 64]);
    commands.spawn((
        Sprite::new(white, Vec2::splat(28.0)),
        Transform::from_xyz(40.0, -160.0, 1.0),
        Tween::fade(255, 0, 1.0).repeat(Repeat::PingPong),
    ));
    commands.spawn((
        Title,
        words("TWEENS", 2, GOLD, 60.0, -170.0),
        Tween::tint(GOLD, BLUE, 1.5).repeat(Repeat::PingPong),
    ));

    // A cube that turns there and back.
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let cube = meshes.add(Mesh::cube(1.0));
    commands.spawn((
        Mesh3d::new(cube, RED),
        Transform::from_xyz(5.8, -3.3, 0.0),
        Tween::rotate(turned(-0.9), turned(0.9), 1.5)
            .ease(Ease::CubicInOut)
            .repeat(Repeat::PingPong),
    ));

    commands.spawn((
        Hud,
        Text::new("", 1, PALE),
        Transform::from_xyz(-160.0, -212.0, 2.0),
    ));
}

/// The cube's rotation: tipped forwards and turned this far about the upright axis.
fn turned(angle: f32) -> Quat {
    Quat::from_rotation_x(0.5) * Quat::from_rotation_y(angle)
}

fn button(stats: Res<FrameStats>, gamepads: Query<&Gamepad>, mut fire: ResMut<Fire>) {
    fire.0 = (stats.frame <= CHECK_FRAME && bevy_ps2::self_play())
        || gamepads
            .iter()
            .any(|gamepad| gamepad.pressed(GamepadButton::South));
}

/// A shot leaves when ✕ is held and the cooldown lets it.
fn fire(
    mut commands: Commands,
    fire: Res<Fire>,
    mut counts: ResMut<Counts>,
    mut launchers: Query<&mut Cooldown, With<Launcher>>,
) {
    for mut cooldown in &mut launchers {
        if fire.0 && cooldown.trigger() {
            counts.shots += 1;
            commands.spawn((
                Shot,
                Quad {
                    size: Vec2::new(14.0, 6.0),
                    color: GOLD,
                },
                Transform::from_xyz(20.0, -105.0, 1.0),
                Tween::translate(
                    Vec3::new(20.0, -105.0, 1.0),
                    Vec3::new(300.0, -105.0, 1.0),
                    FLIGHT,
                )
                .ease(Ease::QuadraticOut),
                Tween::tint(GOLD, RED, FLIGHT),
            ));
        }
    }
}

/// A shot whose flight is over is removed.
fn land(
    mut commands: Commands,
    mut counts: ResMut<Counts>,
    shots: Query<(Entity, &Tween<Translation>), With<Shot>>,
) {
    for (shot, flight) in &shots {
        if flight.just_finished() {
            counts.landed += 1;
            commands.entity(shot).despawn();
        }
    }
}

/// When the delay runs out, the stars pop up where the generator says.
fn scatter(
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut counts: ResMut<Counts>,
    delays: Query<&Delay, With<Scatter>>,
) {
    if !delays.iter().any(Delay::just_finished) {
        return;
    }
    counts.scatters += 1;
    for _ in 0..STAR_COUNT {
        let at = PATCH + Vec2::new(rng.below(180) as f32, rng.below(66) as f32);
        let color = *rng.choose(&STARS).unwrap_or(&GOLD);
        commands.spawn((
            Star,
            Quad {
                size: Vec2::splat(7.0),
                color,
            },
            Transform::from_xyz(at.x, at.y, 1.0).with_scale(Vec3::ZERO),
            Tween::scale(Vec3::ZERO, Vec3::ONE, 0.4).ease(Ease::BackOut),
        ));
    }
}

/// A Bevy `Timer` moves only when the game ticks it.
fn beat(time: Res<Time>, mut beat: ResMut<Beat>, mut counts: ResMut<Counts>) {
    beat.0.tick(time.delta());
    counts.beats += beat.0.times_finished_this_tick();
}

/// Runs in `FixedUpdate`: every 40 ms of game time, not every frame.
fn step(mut counts: ResMut<Counts>) {
    counts.steps += 1;
}

#[allow(clippy::type_complexity)]
fn bars(
    mut value: Query<(&Tween<f32>, &mut Transform, &mut Quad), With<ValueBar>>,
    mut reload: Query<(&mut Transform, &mut Quad), (With<ReloadBar>, Without<ValueBar>)>,
    launchers: Query<&Cooldown, With<Launcher>>,
) {
    for (tween, mut at, mut quad) in &mut value {
        // Once the tween has finished there is nothing new to write.
        if quad.size.x != tween.get() {
            bar(tween.get(), &mut at, &mut quad);
        }
    }
    for (cooldown, (mut at, mut quad)) in launchers.iter().zip(&mut reload) {
        bar(100.0 * cooldown.fraction(), &mut at, &mut quad);
    }
}

fn hud(counts: Res<Counts>, mut shown: Local<Counts>, mut texts: Query<&mut Text, With<Hud>>) {
    // New words only when a number has changed: writing them allocates.
    if *shown == *counts {
        return;
    }
    *shown = *counts;
    for mut text in &mut texts {
        text.text = format!(
            "SHOTS {}  FIXED STEPS {}  BEATS {}",
            counts.shots, counts.steps, counts.beats
        );
    }
}

/// Where the stars must be: what `Rng::below(180)` and `Rng::below(66)` give, in turn
/// with one `choose` out of four, from the generator's own seed. Worked out apart from
/// the engine; the console, a PC and the web must all agree with it.
const STAR_PLACES: [(f32, f32); STAR_COUNT] = [
    (158.0, 35.0),
    (0.0, 62.0),
    (97.0, 4.0),
    (49.0, 5.0),
    (99.0, 40.0),
    (163.0, 61.0),
    (13.0, 43.0),
    (42.0, 35.0),
    (99.0, 25.0),
    (164.0, 0.0),
    (61.0, 5.0),
    (79.0, 21.0),
];

/// What is left of `seconds` after as many whole periods as fit.
fn wrapped(seconds: f32, period: f32) -> f32 {
    seconds - (seconds / period) as u32 as f32 * period
}

/// Where a tween that goes there and back is, `seconds` after it started: 0 at the
/// start, 1 at the far end.
fn there_and_back(seconds: f32, one_way: f32) -> f32 {
    let into = wrapped(seconds, 2.0 * one_way);
    if into <= one_way {
        into / one_way
    } else {
        2.0 - into / one_way
    }
}

/// Runs once, in frame `CHECK_FRAME`, after the frame's other `Update` systems.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    counts: Res<Counts>,
    rows: Query<(&Row, &Transform)>,
    value: Query<(&Tween<f32>, &Quad), With<ValueBar>>,
    shots: Query<(&Transform, &Quad, &Tween<Tint>), With<Shot>>,
    stars: Query<(&Transform, &Tween<Scale>), With<Star>>,
    later: Query<(), With<Later>>,
    (runner, sprite, title, cube): (
        Query<&Transform, With<Runner>>,
        Query<(&Sprite, &Tween<Opacity>)>,
        Query<&Text, With<Title>>,
        Query<&Transform, With<Tween<Rotation>>>,
    ),
    (delays, launchers): (Query<&Delay>, Query<&Cooldown>),
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let hz = if display.screen.height == 512 {
        50.0
    } else {
        60.0
    };
    // Game time now, and when the tweens last moved: after the last frame's Update.
    let now = time.elapsed_secs();
    let then = now - time.delta_secs();
    println!(
        "frame {}: {now:.3} s, work {} us; {} shots, {} landed, {} fixed steps, {} beats",
        stats.frame, stats.work_micros, counts.shots, counts.landed, counts.steps, counts.beats
    );

    // Time itself.
    t.check(
        "Time matches the frame count",
        (now - CHECK_FRAME as f32 / hz).abs() < 0.3,
    );
    let step = STEP.as_secs_f32();
    t.check(
        "FixedUpdate ran once for every 40 ms of Time",
        (-0.001..step + 0.001).contains(&(now - counts.steps as f32 * step))
            && (fixed.elapsed_secs() - counts.steps as f32 * step).abs() < 0.001,
    );
    t.check(
        "which is about one run for every 2 frames at 50 Hz, 2.4 at 60 Hz",
        counts
            .steps
            .abs_diff((CHECK_FRAME as f32 / hz / step) as u32)
            <= 8,
    );
    t.check(
        "a repeating Timer beat once for every 250 ms",
        (-0.001..BEAT + 0.001).contains(&(now - counts.beats as f32 * BEAT)),
    );

    // Tweens.
    let mut worst = 0.0f32;
    for (row, at) in &rows {
        let way = there_and_back(then, ONE_WAY);
        let wanted = FROM + (TO - FROM) * tween::ease_at(CURVES[row.0].1, way);
        worst = worst.max((at.translation.x - wanted).abs());
    }
    println!("rows: {worst:.3} pixels from their curves at worst");
    t.check(
        "all 16 quads are where their curves say",
        rows.iter().count() == 16 && worst < 1.0,
    );
    let linear = rows.iter().find(|(row, _)| row.0 == 0).map(|(_, at)| at);
    let quadratic = rows.iter().find(|(row, _)| row.0 == 1).map(|(_, at)| at);
    let line = there_and_back(then, ONE_WAY);
    t.check(
        "the linear one by plain arithmetic, the quadratic one by its square",
        linear.is_some_and(|at| (at.translation.x - (FROM + 300.0 * line)).abs() < 1.0)
            && quadratic
                .is_some_and(|at| (at.translation.x - (FROM + 300.0 * line * line)).abs() < 1.0),
    );
    t.check(
        "a finished Tween<f32> holds its end exactly, and the bar took it",
        value.iter().count() == 1
            && value.iter().all(|(tween, quad)| {
                tween.finished()
                    && !tween.just_finished()
                    && tween.get() == VALUE
                    && quad.size.x == VALUE
            }),
    );
    // The square is on one of the four sides of its path, by the clock on the right one.
    let side = (wrapped(then, 2.0) / 0.5) as usize;
    let (from, to) = (PATH[side % 4], PATH[(side + 1) % 4]);
    t.check(
        "the sequence is on the step the clock says, and loops",
        then > 2.0
            && runner.iter().count() == 1
            && runner.iter().all(|at| {
                let p = at.translation;
                let between = |a: f32, b: f32, x: f32| x >= a.min(b) - 8.0 && x <= a.max(b) + 8.0;
                between(from.x, to.x, p.x) && between(from.y, to.y, p.y)
            }),
    );
    let fade = there_and_back(then, 1.0);
    t.check(
        "the sprite's opacity follows its tween",
        sprite.iter().count() == 1
            && sprite.iter().all(|(sprite, tween)| {
                sprite.opacity == tween.get()
                    && (sprite.opacity as f32 - 255.0 * (1.0 - fade)).abs() < 3.0
            }),
    );
    let mix = there_and_back(then, 1.5);
    t.check(
        "the title's colour is between gold and blue, as far as the clock says",
        title.iter().count() == 1
            && title
                .iter()
                .all(|text| (text.color.0 as f32 - (255.0 - 165.0 * mix)).abs() < 3.0),
    );
    let wanted = turned(-0.9).slerp(
        turned(0.9),
        tween::ease_at(Ease::CubicInOut, there_and_back(then, 1.5)),
    );
    t.check(
        "the cube is turned as far as its curve says",
        cube.iter().count() == 1 && cube.iter().all(|at| at.rotation.dot(wanted).abs() > 0.9999),
    );

    // The cooldown: ✕ has been held since the first frame.
    let slowest = RELOAD + 2.0 / hz;
    t.check(
        "holding the button fired a shot every half second, not more",
        counts.shots >= 2
            && (counts.shots - 1) as f32 * RELOAD <= now
            && counts.shots as f32 >= now / slowest
            && launchers.iter().count() == 1,
    );
    t.check(
        "shots are removed when their tween finishes; one or two are in flight",
        counts.landed + shots.iter().count() as u32 == counts.shots
            && (1..=2).contains(&shots.iter().count())
            && counts.landed >= 1,
    );
    t.check(
        "a shot in flight has two tweens at work: its place and its colour",
        shots.iter().all(|(at, quad, tint)| {
            (20.0..300.0).contains(&at.translation.x) && quad.color == tint.get()
        }),
    );

    // The delay, the generator and Bevy's delayed commands.
    t.check(
        "the delay ran out once",
        counts.scatters == 1
            && delays.iter().count() == 1
            && delays
                .iter()
                .all(|delay| delay.finished() && !delay.just_finished()),
    );
    let mut places = [(0.0, 0.0); STAR_COUNT];
    for (place, (at, _)) in places.iter_mut().zip(&stars) {
        *place = (at.translation.x - PATCH.x, at.translation.y - PATCH.y);
    }
    t.check(
        "twelve stars are where the seeded generator puts them on every platform",
        stars.iter().count() == STAR_COUNT && places == STAR_PLACES,
    );
    t.check(
        "and have popped up to full size",
        stars
            .iter()
            .all(|(at, pop)| pop.finished() && at.scale == Vec3::ONE),
    );
    let mut fresh = Rng::default();
    let mut marsaglia = Rng::new(2463534242);
    let mut deck = [0u8, 1, 2, 3, 4, 5, 6, 7];
    Rng::new(1).shuffle(&mut deck);
    println!("shuffled: {deck:?}");
    t.check(
        "the generator's numbers are the known ones",
        [fresh.next_u32(), fresh.next_u32(), fresh.next_u32()]
            == [3777279546, 2342155435, 1692513196]
            && marsaglia.next_u32() == 723471715
            && marsaglia.next_u32() == 2497366906
            && Rng::new(1).next_f32() == 1056.0 / 16777216.0
            && deck == SHUFFLED,
    );
    t.check(
        "Bevy's delayed command was carried out",
        later.iter().count() == 1,
    );

    // The picture of the frame before: the full VALUE bar, and the dark around it.
    let snap = Snapshot::take(&display.screen);
    let middle = display.screen.height / 2;
    t.check(
        "the bar is drawn at its full length",
        snap.pixel(320 - 108, middle + 80) == GREEN.pixel()
            && snap.pixel(320 + 188, middle + 80) == GREEN.pixel()
            && snap.pixel(320 + 196, middle + 80) == DARK.pixel(),
    );
    t.check(
        "everything is drawn",
        stats.quads == 2 + 16 + 2 + 1 + STAR_COUNT as u32 + shots.iter().count() as u32
            && stats.sprites == 1
            && stats.texts == 16 + 2 + 3,
    );
    if cfg!(target_arch = "mips64") {
        let period = if hz == 50.0 { 20_000 } else { 16_667 };
        t.check("a frame's work fits the frame", stats.work_micros < period);
    }
    t.report(); // the test runner stops here; the demo keeps running
}

/// 0 to 7 after `Rng::new(1).shuffle`.
const SHUFFLED: [u8; 8] = [1, 5, 4, 2, 6, 3, 7, 0];
