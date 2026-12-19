//! Lantern Wall: a bat-and-ball game. Put out a wall of paper lanterns hung in staggered rows.
//!
//! A complete small 2D game made of nothing but [`Quad`]s, [`Text`] and generated sounds:
//! no files, no textures. It shows the usual shape of a game on this engine: one resource
//! for the state of play, one system that reads the controller, one that moves things,
//! one that keeps the on-screen text up to date.
//!
//! Left stick or d-pad: move the bat. ✕: serve the ball. START: play again.
//! (Keyboard, on the web and in the PC's window: A D or left and right arrows, Space,
//! Enter.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames the controller
//! is ignored and a script plays, so that the automatic checks see a game in progress
//! whichever machine runs them. Then the bat is yours. In the PC's window and on the web
//! page the game waits for the player instead; F1 (or "Play by itself" on the page)
//! starts it again with the script playing.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    Audio, ClearColor, Color, Display, FrameStats, Ps2Plugin, Quad, Sound, SoundId, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const NIGHT: Color = Color(14, 12, 30);
const FRAME: Color = Color(60, 56, 90);
const BAT: Color = Color(240, 236, 220);
const BALL: Color = Color(255, 250, 200);
/// One colour per row of lanterns, top row first.
const ROWS: [Color; 6] = [
    Color(255, 236, 170),
    Color(255, 200, 96),
    Color(250, 150, 70),
    Color(236, 100, 80),
    Color(214, 70, 110),
    Color(160, 60, 130),
];
/// Lanterns in the even rows; the odd rows hang in the gaps and have one fewer.
const COLUMNS: usize = 10;
/// How many lanterns the wall starts with.
const LANTERNS: u32 = 57;
const BRICK: Vec2 = Vec2::new(40.0, 20.0);
const GAP: Vec2 = Vec2::new(16.0, 6.0);
/// Half the width of the playing field, in pixels: the inner faces of the side walls.
const HALF_WIDTH: f32 = 290.0;
const BAT_SIZE: Vec2 = Vec2::new(84.0, 12.0);
const BALL_SIZE: f32 = 10.0;
/// Pixels a second.
const BAT_SPEED: f32 = 420.0;
const BALL_SPEED: f32 = 300.0;
const BALL_SPEED_MAX: f32 = 420.0;
const LIVES: u32 = 3;
/// Frame at which the automatic checks run; a script plays until then.
const CHECK_FRAME: u32 = 300;

#[derive(Component)]
struct Bat;

#[derive(Component)]
struct Ball {
    /// Pixels a second; zero while the ball rides on the bat.
    velocity: Vec2,
}

/// A lantern, worth 10 points; `row` picks its colour and its sound.
#[derive(Component)]
struct Brick {
    row: usize,
}

/// The three lines of text.
#[derive(Component)]
enum Label {
    Score,
    Lives,
    Message,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// The ball rides on the bat until it is served.
    Serve,
    Play,
    Lost,
    Cleared,
}

/// The state of play.
#[derive(Resource)]
struct Game {
    phase: Phase,
    score: u32,
    lives: u32,
    broken: u32,
    /// Half the height of the screen: 256 on a PAL console, 224 on an NTSC one.
    half_height: f32,
}

/// What the player (or the script) asks for this frame.
#[derive(Resource, Default)]
struct Intent {
    /// −1 (left) to 1 (right).
    steer: f32,
    serve: bool,
    restart: bool,
}

#[derive(Resource)]
struct Sounds {
    rows: [SoundId; 6],
    bat: SoundId,
    wall: SoundId,
    lost: SoundId,
}

fn main() {
    println!("bricks");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(NIGHT))
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, play, labels).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands, display: Res<Display>, mut audio: ResMut<Audio>) {
    let half_height = display.screen.height as f32 / 2.0;
    commands.insert_resource(Game {
        phase: Phase::Serve,
        score: 0,
        lives: LIVES,
        broken: 0,
        half_height,
    });
    // Higher rows sound higher: a scale from the bottom row up.
    let pitches = [784, 659, 587, 523, 440, 392];
    commands.insert_resource(Sounds {
        rows: pitches.map(|hz| audio.add(Sound::tone(hz, 70, 170))),
        bat: audio.add(Sound::tone(196, 60, 200)),
        wall: audio.add(Sound::tone(294, 30, 120)),
        lost: audio.add(Sound::noise(350, 200)),
    });

    // The frame around the field: two side walls and a ceiling, 8 pixels thick.
    let wall =
        |size: Vec2, x: f32, y: f32| (Quad { size, color: FRAME }, Transform::from_xyz(x, y, 0.0));
    let tall = Vec2::new(8.0, half_height * 2.0);
    commands.spawn(wall(tall, -HALF_WIDTH - 4.0, 0.0));
    commands.spawn(wall(tall, HALF_WIDTH + 4.0, 0.0));
    commands.spawn(wall(
        Vec2::new(HALF_WIDTH * 2.0 + 16.0, 8.0),
        0.0,
        ceiling(half_height) + 4.0,
    ));
    build_wall(&mut commands, half_height);

    commands.spawn((
        Bat,
        Quad {
            size: BAT_SIZE,
            color: BAT,
        },
        Transform::from_xyz(0.0, bat_height(half_height), 1.0),
    ));
    commands.spawn((
        Ball {
            velocity: Vec2::ZERO,
        },
        Quad {
            size: Vec2::splat(BALL_SIZE),
            color: BALL,
        },
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));

    let top = half_height - 18.0;
    commands.spawn((
        Label::Score,
        Text::new("SCORE 0000", 2, BAT),
        Transform::from_xyz(-200.0, top, 3.0),
    ));
    commands.spawn((
        Label::Lives,
        Text::new("LIVES 3", 2, BAT),
        Transform::from_xyz(220.0, top, 3.0),
    ));
    commands.spawn((
        Label::Message,
        Text::new("", 2, BALL),
        Transform::from_xyz(0.0, -40.0, 3.0),
    ));
}

/// The y of the ceiling's lower face, and of the bat's centre.
fn ceiling(half_height: f32) -> f32 {
    half_height - 40.0
}
fn bat_height(half_height: f32) -> f32 {
    -half_height + 36.0
}

/// Hangs the lanterns: rows of ten and nine in turn, each row in the gaps of the last.
fn build_wall(commands: &mut Commands, half_height: f32) {
    let pitch = BRICK + GAP;
    for (row, color) in ROWS.into_iter().enumerate() {
        let count = COLUMNS - row % 2;
        let left = -(count as f32 - 1.0) / 2.0 * pitch.x;
        for column in 0..count {
            commands.spawn((
                Brick { row },
                Quad { size: BRICK, color },
                Transform::from_xyz(
                    left + column as f32 * pitch.x,
                    ceiling(half_height) - 30.0 - row as f32 * pitch.y,
                    0.0,
                ),
            ));
        }
    }
}

/// Turns the controller (or, during the first frames, the script) into an [`Intent`].
fn control(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    bats: Query<&Transform, With<Bat>>,
    balls: Query<&Transform, With<Ball>>,
    mut intent: ResMut<Intent>,
) {
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: serve at once, and keep the bat under the ball. A little to one
        // side, changing every second, so that the ball leaves at different angles.
        let (Ok(bat), Ok(ball)) = (bats.single(), balls.single()) else {
            return;
        };
        let aim = ball.translation.x + ((stats.frame / 50) % 3) as f32 * 16.0 - 16.0;
        intent.steer = ((aim - bat.translation.x) / 8.0).clamp(-1.0, 1.0);
        intent.serve = stats.frame > 10;
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut steer = gamepad.left_stick().x;
    if steer.abs() < 0.2 {
        steer = gamepad.dpad().x; // a worn stick never rests exactly at the centre
    }
    intent.steer = steer.clamp(-1.0, 1.0);
    intent.serve = gamepad.just_pressed(GamepadButton::South);
    intent.restart = gamepad.just_pressed(GamepadButton::Start);
}

/// Moves the bat and the ball, and settles what the ball hits.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn play(
    mut commands: Commands,
    time: Res<Time>,
    intent: Res<Intent>,
    mut game: ResMut<Game>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
    mut bats: Query<&mut Transform, With<Bat>>,
    mut balls: Query<(&mut Transform, &mut Ball), Without<Bat>>,
    bricks: Query<(Entity, &Transform, &Brick), (Without<Bat>, Without<Ball>)>,
) {
    let (Ok(mut bat), Ok((mut at, mut ball))) = (bats.single_mut(), balls.single_mut()) else {
        return;
    };
    // A long frame (a memory card write, say) must not throw the ball through a wall.
    let dt = time.delta_secs().min(0.05);
    let reach = HALF_WIDTH - BAT_SIZE.x / 2.0;
    bat.translation.x = (bat.translation.x + intent.steer * BAT_SPEED * dt).clamp(-reach, reach);

    match game.phase {
        Phase::Serve => {
            at.translation.x = bat.translation.x;
            at.translation.y = bat.translation.y + (BAT_SIZE.y + BALL_SIZE) / 2.0;
            if intent.serve {
                ball.velocity = Vec2::new(0.45, 1.0).normalize() * BALL_SPEED;
                game.phase = Phase::Play;
            }
            return;
        }
        Phase::Lost | Phase::Cleared => {
            if intent.restart {
                for (brick, ..) in &bricks {
                    commands.entity(brick).despawn();
                }
                build_wall(&mut commands, game.half_height);
                let half_height = game.half_height;
                *game = Game {
                    phase: Phase::Serve,
                    score: 0,
                    lives: LIVES,
                    broken: 0,
                    half_height,
                };
            }
            return;
        }
        Phase::Play => {}
    }

    let mut p = at.translation.truncate() + ball.velocity * dt;
    let half_ball = BALL_SIZE / 2.0;
    // The side walls and the ceiling send the ball back.
    let side = HALF_WIDTH - half_ball;
    if p.x.abs() > side {
        p.x = p.x.clamp(-side, side);
        ball.velocity.x = -ball.velocity.x;
        audio.play(sounds.wall, 200);
    }
    let top = ceiling(game.half_height) - half_ball;
    if p.y > top {
        p.y = top;
        ball.velocity.y = -ball.velocity.y;
        audio.play(sounds.wall, 200);
    }
    // The bat sends it up again, more to the side the further from the middle it lands.
    let bat_at = bat.translation.truncate();
    let over_bat = (p.x - bat_at.x).abs() < (BAT_SIZE.x + BALL_SIZE) / 2.0;
    if ball.velocity.y < 0.0 && over_bat && (p.y - bat_at.y).abs() < (BAT_SIZE.y + BALL_SIZE) / 2.0
    {
        let off_centre = ((p.x - bat_at.x) / (BAT_SIZE.x / 2.0)).clamp(-1.0, 1.0);
        let speed = ball.velocity.length();
        ball.velocity = Vec2::new(off_centre * 0.9, 1.0).normalize() * speed;
        p.y = bat_at.y + (BAT_SIZE.y + BALL_SIZE) / 2.0;
        audio.play(sounds.bat, 255);
    }
    // One lantern a frame: the first one the ball overlaps. It leaves by the side it
    // entered the least far.
    for (entity, brick_at, brick) in &bricks {
        let apart = p - brick_at.translation.truncate();
        let overlap = (BRICK + Vec2::splat(BALL_SIZE)) / 2.0 - apart.abs();
        if overlap.x <= 0.0 || overlap.y <= 0.0 {
            continue;
        }
        if overlap.x < overlap.y {
            ball.velocity.x = ball.velocity.x.abs() * apart.x.signum();
        } else {
            ball.velocity.y = ball.velocity.y.abs() * apart.y.signum();
        }
        commands.entity(entity).despawn();
        game.broken += 1;
        game.score += 10;
        // Every lantern makes the ball a little faster.
        let speed = (ball.velocity.length() + 3.0).min(BALL_SPEED_MAX);
        ball.velocity = ball.velocity.normalize() * speed;
        audio.play(sounds.rows[brick.row], 220);
        if game.broken == LANTERNS {
            game.phase = Phase::Cleared;
        }
        break;
    }
    // Past the bat: a life is gone.
    if p.y < -game.half_height {
        audio.play(sounds.lost, 255);
        game.lives -= 1;
        ball.velocity = Vec2::ZERO;
        game.phase = if game.lives == 0 {
            Phase::Lost
        } else {
            Phase::Serve
        };
    }
    at.translation.x = p.x;
    at.translation.y = p.y;
}

/// Rewrites the text when what it shows has changed.
fn labels(game: Res<Game>, mut labels: Query<(&Label, &mut Text)>) {
    if !game.is_changed() {
        return;
    }
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Score => format!("SCORE {:04}", game.score),
            Label::Lives => format!("LIVES {}", game.lives),
            Label::Message => match game.phase {
                Phase::Serve => "X: SERVE".into(),
                Phase::Play => "".into(),
                Phase::Lost => "THE NIGHT WINS - START: AGAIN".into(),
                Phase::Cleared => "ALL LIGHTS OUT - START: AGAIN".into(),
            },
        };
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    game: Option<Res<Game>>,
    bricks: Query<&Brick>,
    balls: Query<(&Transform, &Ball)>,
) {
    let Some(game) = game else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let left = bricks.iter().count() as u32;
    println!(
        "frame {}: {} lanterns left, score {}, lives {}, {} quads, work {} us",
        stats.frame, left, game.score, game.lives, stats.quads, stats.work_micros
    );
    t.check("the script knocks lanterns down", game.broken >= 2);
    t.check(
        "every lantern is either standing or counted",
        left + game.broken == LANTERNS,
    );
    t.check("ten points a lantern", game.score == game.broken * 10);
    t.check(
        "the script never lets the ball past",
        game.lives == LIVES && game.phase == Phase::Play,
    );
    let ball = balls.single().ok();
    t.check(
        "the ball is inside the field and moving",
        ball.is_some_and(|(at, ball)| {
            at.translation.x.abs() <= HALF_WIDTH
                && at.translation.y.abs() <= game.half_height
                && ball.velocity.length() >= BALL_SPEED - 1.0
                && ball.velocity.length() <= BALL_SPEED_MAX + 1.0
        }),
    );
    // Three walls, the bat, the ball and the lanterns still standing; three lines of text.
    t.check(
        "everything is drawn",
        stats.quads == left + 5 && stats.texts == 3,
    );
    if cfg!(target_arch = "mips64") {
        let period = if display.screen.height == 512 {
            20_000
        } else {
            16_667
        };
        t.check("a frame's work fits the frame", stats.work_micros < period);
    }
    // The picture: the left wall, and the night sky beside it.
    let snap = Snapshot::take(&display.screen);
    let middle = display.screen.height / 2;
    t.check(
        "the frame around the field is on screen",
        snap.pixel((320.0 - HALF_WIDTH - 4.0) as u32, middle) == FRAME.pixel()
            && snap.pixel(4, middle) == NIGHT.pixel(),
    );
    t.report(); // the test runner stops here; the game goes on, with the bat in your hands
}
