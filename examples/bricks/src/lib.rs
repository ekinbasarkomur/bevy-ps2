//! Lantern Wall: a bat-and-ball game. Put out a wall of paper lanterns hung in staggered rows.
//!
//! A complete small 2D game made of nothing but [`Quad`]s, [`Text`] and generated sounds:
//! no files, no textures. It shows the usual shape of a game on this engine:
//!
//! - **what the game is doing** is a Bevy state, [`Phase`]: the ball rides on the bat,
//!   it flies, the game is lost or the wall is cleared. Each system runs in the phases
//!   it belongs to (`run_if(in_state(..))`), and a new game is set up by the schedule
//!   that runs when the lost or cleared phase is left (`OnExit`);
//! - **what the player asks for** is a component on the bat, [`Wish`], as the engine's
//!   `MoveIntent` is on a character. [`control`] fills it from the bat's actions
//!   ([`ActionState`], which the engine fills from the controller in port 1 because the
//!   bat has a [`PlayerInput`]) or, in the first frames, from a script. The systems
//!   that move things read the wish and cannot tell who wrote it;
//! - **the score** is a resource, [`Game`]: there is one, and it belongs to no entity.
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
use bevy_input::gamepad::{GamepadAxis, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    Action, ActionState, Actions, Audio, Binding, ClearColor, Color, Display, FrameStats,
    PlayerInput, Port, Ps2Plugin, Quad, Sound, SoundId, Text,
};
use bevy_state::prelude::*;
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

/// What the player can do. Each is bound to buttons once, in [`setup`].
const STEER: Action = Action(0);
const SERVE: Action = Action(1);
const AGAIN: Action = Action(2);

#[derive(Component)]
struct Bat;

/// What the player (or the script) asks of the bat this frame.
#[derive(Component, Default)]
struct Wish {
    /// −1 (left) to 1 (right).
    steer: f32,
    serve: bool,
    again: bool,
}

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

/// What the game is doing: its state machine. A change asked for with
/// `NextState<Phase>` is made at the start of the next frame.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Phase {
    /// The ball rides on the bat until it is served.
    #[default]
    Serve,
    Play,
    Lost,
    Cleared,
}

/// The score.
#[derive(Resource)]
struct Game {
    score: u32,
    lives: u32,
    broken: u32,
    /// Half the height of the screen: 256 on a PAL console, 224 on an NTSC one.
    half_height: f32,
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
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(NIGHT))
        .init_state::<Phase>()
        .add_systems(Startup, setup)
        // Leaving either end of a game begins a new one.
        .add_systems(OnExit(Phase::Lost), new_game)
        .add_systems(OnExit(Phase::Cleared), new_game)
        .add_systems(
            Update,
            (
                control,
                steer,
                serve.run_if(in_state(Phase::Serve)),
                fly.run_if(in_state(Phase::Play)),
                again.run_if(in_state(Phase::Lost).or_else(in_state(Phase::Cleared))),
                // Both are asked every frame (`or_eager`): each remembers when it last looked.
                labels.run_if(resource_exists_and_changed::<Game>.or_eager(state_changed::<Phase>)),
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    display: Res<Display>,
    mut audio: ResMut<Audio>,
    mut actions: ResMut<Actions>,
) {
    // The left stick or the d-pad steers; a worn stick that never rests exactly at the
    // centre loses to a d-pad that is pressed.
    actions.bind(STEER, Binding::Axis(GamepadAxis::LeftStickX));
    actions.bind(
        STEER,
        Binding::Pair(GamepadButton::DPadLeft, GamepadButton::DPadRight),
    );
    actions.bind(SERVE, Binding::Button(GamepadButton::South));
    actions.bind(AGAIN, Binding::Button(GamepadButton::Start));

    let half_height = display.screen.height as f32 / 2.0;
    commands.insert_resource(Game {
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

    // The bat is the player's: its actions are those of the controller in port 1.
    commands.spawn((
        Bat,
        PlayerInput(Port::ONE),
        Wish::default(),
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

/// Turns the bat's actions (or, during the first frames, the script) into its [`Wish`].
fn control(
    stats: Res<FrameStats>,
    balls: Query<&Transform, With<Ball>>,
    mut bats: Query<(&Transform, &ActionState, &mut Wish), With<Bat>>,
) {
    let Ok((bat, actions, mut wish)) = bats.single_mut() else {
        return;
    };
    *wish = Wish::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: serve at once, and keep the bat under the ball. A little to one
        // side, changing every second, so that the ball leaves at different angles.
        let Ok(ball) = balls.single() else {
            return;
        };
        let aim = ball.translation.x + ((stats.frame / 50) % 3) as f32 * 16.0 - 16.0;
        wish.steer = ((aim - bat.translation.x) / 8.0).clamp(-1.0, 1.0);
        wish.serve = stats.frame > 10;
        return;
    }
    wish.steer = actions.value(STEER).clamp(-1.0, 1.0);
    wish.serve = actions.just_pressed(SERVE);
    wish.again = actions.just_pressed(AGAIN);
}

/// Moves the bat, in every phase.
fn steer(time: Res<Time>, mut bats: Query<(&Wish, &mut Transform), With<Bat>>) {
    // A long frame (a memory card write, say) must not throw the bat across the field.
    let dt = time.delta_secs().min(0.05);
    let reach = HALF_WIDTH - BAT_SIZE.x / 2.0;
    for (wish, mut bat) in &mut bats {
        bat.translation.x = (bat.translation.x + wish.steer * BAT_SPEED * dt).clamp(-reach, reach);
    }
}

/// [`Phase::Serve`]: the ball rides on the bat until it is served.
fn serve(
    bats: Query<(&Wish, &Transform), With<Bat>>,
    mut balls: Query<(&mut Transform, &mut Ball), Without<Bat>>,
    mut next: ResMut<NextState<Phase>>,
) {
    let (Ok((wish, bat)), Ok((mut at, mut ball))) = (bats.single(), balls.single_mut()) else {
        return;
    };
    at.translation.x = bat.translation.x;
    at.translation.y = bat.translation.y + (BAT_SIZE.y + BALL_SIZE) / 2.0;
    if wish.serve {
        ball.velocity = Vec2::new(0.45, 1.0).normalize() * BALL_SPEED;
        // From the next frame on `fly` runs, and this system no longer does.
        next.set(Phase::Play);
    }
}

/// [`Phase::Lost`] and [`Phase::Cleared`]: START leaves the phase, and leaving it sets
/// up a new game ([`new_game`]).
fn again(bats: Query<&Wish, With<Bat>>, mut next: ResMut<NextState<Phase>>) {
    if bats.iter().any(|wish| wish.again) {
        next.set(Phase::Serve);
    }
}

/// Runs when a game that is over is left: the wall is hung again and the score is 0.
fn new_game(mut commands: Commands, mut game: ResMut<Game>, bricks: Query<Entity, With<Brick>>) {
    for brick in &bricks {
        commands.entity(brick).despawn();
    }
    build_wall(&mut commands, game.half_height);
    (game.score, game.lives, game.broken) = (0, LIVES, 0);
}

/// [`Phase::Play`]: moves the ball, and settles what it hits.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn fly(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
    mut next: ResMut<NextState<Phase>>,
    bats: Query<&Transform, With<Bat>>,
    mut balls: Query<(&mut Transform, &mut Ball), Without<Bat>>,
    bricks: Query<(Entity, &Transform, &Brick), (Without<Bat>, Without<Ball>)>,
) {
    let (Ok(bat), Ok((mut at, mut ball))) = (bats.single(), balls.single_mut()) else {
        return;
    };
    // A long frame (a memory card write, say) must not throw the ball through a wall.
    let dt = time.delta_secs().min(0.05);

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
            next.set(Phase::Cleared);
        }
        break;
    }
    // Past the bat: a life is gone.
    if p.y < -game.half_height {
        audio.play(sounds.lost, 255);
        game.lives -= 1;
        ball.velocity = Vec2::ZERO;
        next.set(if game.lives == 0 {
            Phase::Lost
        } else {
            Phase::Serve
        });
    }
    at.translation.x = p.x;
    at.translation.y = p.y;
}

/// Rewrites the text. Runs when what it shows has changed: the score or the phase.
fn labels(game: Res<Game>, phase: Res<State<Phase>>, mut labels: Query<(&Label, &mut Text)>) {
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Score => format!("SCORE {:04}", game.score),
            Label::Lives => format!("LIVES {}", game.lives),
            Label::Message => match phase.get() {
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
    phase: Res<State<Phase>>,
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
        game.lives == LIVES && *phase.get() == Phase::Play,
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
