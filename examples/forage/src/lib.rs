//! Dew Run: a beetle gathers dewdrops from a lawn before the morning is over.
//!
//! A small top-down game that shows [`Sprite`]s at work: a texture holding several
//! animation frames side by side (a sprite sheet). The beetle's legs are moved by a
//! [`SpriteAnimation`]; the drops' glint is picked by hand with [`Sprite::region`], to
//! show what the animation does for you. Sprites enlarged, drawn over quads and under text; a score and a
//! clock. The art is drawn in code, so the example needs no files: the beetle from two
//! small pictures written as text and turned to face four ways, the dewdrop from a
//! formula.
//!
//! Left stick or d-pad: walk. START: play again once the clock has run out.
//! (Keyboard, on the web and in the PC's window: W A S D or arrows, Enter.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames the controller
//! is ignored and the beetle walks to the nearest drop by itself, so that the automatic
//! checks see the same game on every machine. Then it is yours. In the PC's window and on
//! the web page it is yours from the start; F1 (or "Play by itself" on the page) starts
//! the game again with the beetle walking by itself.
#![no_std]
extern crate alloc;
use alloc::{format, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    Audio, ClearColor, Color, Display, FrameStats, Ps2Plugin, Quad, Rng, Sound, SoundId, Sprite,
    SpriteAnimation, SpriteSheet, Text, TextureId,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const LAWN: Color = Color(46, 110, 62);
const PATCH: Color = Color(40, 98, 56);
const INK: Color = Color(244, 248, 230);
/// The size of one frame in both sprite sheets, in texels, and how large it is drawn.
const FRAME: u32 = 16;
const BEETLE_SIZE: f32 = 48.0;
const DROP_SIZE: f32 = 32.0;
const DROPS: usize = 8;
/// Pixels a second.
const SPEED: f32 = 170.0;
/// How close the beetle's centre must come to a drop's to drink it, in pixels.
const REACH: f32 = 26.0;
/// Seconds a round lasts.
const MORNING: f32 = 45.0;
/// Half the size of the lawn the beetle may walk on, in pixels (it fits an NTSC screen too).
const FIELD: Vec2 = Vec2::new(280.0, 170.0);
/// Frame at which the automatic checks run; the beetle walks by itself until then.
const CHECK_FRAME: u32 = 250;

/// The beetle seen from above, facing up, in two poses: the legs swap between them.
/// `#` shell outline, `o` shell, `w` wing line, `h` head, `e` eye, `l` leg, `.` nothing.
const BEETLE: [[&str; 16]; 2] = [
    [
        "................",
        "..l...hhhh...l..",
        "...l.hehheh.l...",
        "....lhhhhhhl....",
        "....########....",
        ".ll#oooowooo#...",
        "...#oooowooo#ll.",
        "...#oooowooo#...",
        "...#oooowooo#...",
        ".ll#oooowooo#...",
        "...#oooowooo#ll.",
        "...#oooowooo#...",
        "....#ooowoo#....",
        "...l.######.l...",
        "..l..........l..",
        "................",
    ],
    [
        "................",
        "...l..hhhh..l...",
        "...l.hehheh.l...",
        "....lhhhhhhl....",
        "....########....",
        "...#oooowooo#ll.",
        ".ll#oooowooo#...",
        "...#oooowooo#...",
        "...#oooowooo#...",
        "...#oooowooo#ll.",
        ".ll#oooowooo#...",
        "...#oooowooo#...",
        "....#ooowoo#....",
        "....l######l....",
        "....l......l....",
        "................",
    ],
];

/// A pixel as the graphics chip stores it: alpha 0x80 is opaque, 0 transparent.
const fn pixel(r: u32, g: u32, b: u32) -> u32 {
    r | g << 8 | b << 16 | 0x80 << 24
}

/// The beetle's sprite sheet, 128x16: eight frames in a row, two poses for each of the
/// four ways it can face (up, right, down, left), made by turning the pictures above.
fn beetle_sheet() -> Vec<u32> {
    let mut sheet = vec![0u32; (8 * FRAME * FRAME) as usize];
    let last = FRAME as usize - 1;
    for facing in 0..4 {
        for (pose, art) in BEETLE.iter().enumerate() {
            let frame = facing * 2 + pose;
            for (y, row) in art.iter().enumerate() {
                for (x, letter) in row.bytes().enumerate() {
                    let colour = match letter {
                        b'#' => pixel(40, 20, 30),
                        b'o' => pixel(200, 50, 60),
                        b'w' => pixel(120, 26, 40),
                        b'h' => pixel(50, 40, 50),
                        b'e' => pixel(250, 240, 200),
                        b'l' => pixel(30, 20, 24),
                        _ => continue,
                    };
                    // A quarter turn clockwise, `facing` times.
                    let (tx, ty) = match facing {
                        0 => (x, y),
                        1 => (last - y, x),
                        2 => (last - x, last - y),
                        _ => (y, last - x),
                    };
                    sheet[ty * 8 * FRAME as usize + frame * FRAME as usize + tx] = colour;
                }
            }
        }
    }
    sheet
}

/// The dewdrop's sprite sheet, 32x16: a round drop, and the same with its glint grown.
fn drop_sheet() -> Vec<u32> {
    let mut sheet = vec![0u32; (2 * FRAME * FRAME) as usize];
    for frame in 0..2 {
        for y in 0..FRAME as i32 {
            for x in 0..FRAME as i32 {
                // Distances from the centre, which sits between pixels, doubled to stay whole.
                let (dx, dy) = (2 * x - 15, 2 * y - 15);
                let far = dx * dx + dy * dy;
                if far > 13 * 13 {
                    continue;
                }
                // The glint: up and to the left of the middle.
                let (gx, gy) = (dx + 5, dy + 5);
                let glint = gx * gx + gy * gy <= if frame == 0 { 6 } else { 20 };
                let colour = if glint {
                    pixel(255, 255, 255)
                } else if far > 10 * 10 {
                    pixel(70, 150, 220)
                } else {
                    pixel(130, 205, 250)
                };
                sheet[(y * 2 * FRAME as i32 + frame * FRAME as i32 + x) as usize] = colour;
            }
        }
    }
    sheet
}

#[derive(Component)]
struct Beetle {
    /// 0 up, 1 right, 2 down, 3 left: which pair of frames is shown.
    facing: u32,
}

#[derive(Component)]
struct Drop;

#[derive(Component)]
enum Label {
    Score,
    Clock,
    Message,
}

/// The state of play.
#[derive(Resource)]
struct Round {
    score: u32,
    /// Seconds left.
    left: f32,
    /// Drops drunk one right after another make a rising run of notes.
    run: usize,
}

/// A place on the lawn. The engine's [`Rng`], seeded in `main`, gives the same sequence
/// of places in every run.
fn place(rng: &mut Rng) -> Vec2 {
    let mut next = |range: u32| (rng.next_u32() % range) as f32;
    Vec2::new(next(520) - 260.0, next(300) - 150.0)
}

/// Where the beetle is asked to go this frame: a direction no longer than 1.
#[derive(Resource, Default)]
struct Intent {
    walk: Vec2,
    restart: bool,
}

#[derive(Resource)]
struct Sounds {
    notes: [SoundId; 5],
    over: SoundId,
}

fn main() {
    println!("forage");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(LAWN))
        .insert_resource(Rng::new(0x9E37_79B9))
        .init_resource::<Intent>()
        .add_systems(Startup, setup)
        .add_systems(Update, (control, walk, gather, glisten, labels).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut display: ResMut<Display>,
    mut audio: ResMut<Audio>,
    mut rng: ResMut<Rng>,
) {
    let beetle = display.load_texture(8 * FRAME, FRAME, &beetle_sheet());
    let drop = display.load_texture(2 * FRAME, FRAME, &drop_sheet());
    let round = Round {
        score: 0,
        left: MORNING,
        run: 0,
    };
    // Darker patches of grass, behind everything (z below the sprites').
    for _ in 0..14 {
        let at = place(&mut rng);
        commands.spawn((
            Quad {
                size: Vec2::new(60.0, 36.0),
                color: PATCH,
            },
            Transform::from_xyz(at.x, at.y, 0.0),
        ));
    }
    for _ in 0..DROPS {
        let at = place(&mut rng);
        commands.spawn((
            Drop,
            Sprite::new(drop, Vec2::splat(DROP_SIZE)),
            Transform::from_xyz(at.x, at.y, 1.0),
        ));
    }
    commands.spawn((
        Beetle { facing: 0 },
        Sprite {
            region: Some((0, 0, FRAME, FRAME)),
            ..Sprite::new(beetle, Vec2::splat(BEETLE_SIZE))
        },
        // Eight steps a second: two pictures, each for an eighth of a second. Which two
        // is decided in `walk`.
        SpriteAnimation::new(SpriteSheet::grid(beetle, FRAME, FRAME, 8, 1), 0, 1, 0.125),
        Transform::from_xyz(0.0, 0.0, 2.0),
    ));
    commands.insert_resource(round);
    commands.insert_resource(Sheets { beetle, drop });
    // A run of five notes going up, and a low one for the end of the round.
    commands.insert_resource(Sounds {
        notes: [523, 587, 659, 784, 880].map(|hz| audio.add(Sound::tone(hz, 90, 180))),
        over: audio.add(Sound::tone(131, 500, 200)),
    });

    let top = display.screen.height as f32 / 2.0 - 20.0;
    commands.spawn((
        Label::Score,
        Text::new("DEW 000", 2, INK),
        Transform::from_xyz(-230.0, top, 5.0),
    ));
    commands.spawn((
        Label::Clock,
        Text::new("45", 2, INK),
        Transform::from_xyz(280.0, top, 5.0),
    ));
    commands.spawn((
        Label::Message,
        Text::new("", 2, INK),
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));
}

/// The two textures, kept for the checks.
#[derive(Resource)]
struct Sheets {
    beetle: TextureId,
    drop: TextureId,
}

/// Turns the controller (or, during the first frames, the script) into an [`Intent`].
fn control(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    beetles: Query<&Transform, With<Beetle>>,
    drops: Query<&Transform, With<Drop>>,
    mut intent: ResMut<Intent>,
) {
    *intent = Intent::default();
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: walk straight to the nearest drop.
        let Ok(beetle) = beetles.single() else { return };
        let here = beetle.translation.truncate();
        let nearest = drops
            .iter()
            .map(|drop| drop.translation.truncate() - here)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        intent.walk = nearest.map_or(Vec2::ZERO, Vec2::normalize_or_zero);
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let mut walk = gamepad.left_stick();
    if walk.length_squared() < 0.04 {
        walk = gamepad.dpad(); // a worn stick never rests exactly at the centre
    }
    intent.walk = walk.clamp_length_max(1.0);
    intent.restart = gamepad.just_pressed(GamepadButton::Start);
}

/// Moves the beetle, turns it to face the way it walks, and moves its legs.
fn walk(
    time: Res<Time>,
    intent: Res<Intent>,
    round: Res<Round>,
    mut beetles: Query<(&mut Transform, &mut SpriteAnimation, &mut Beetle)>,
) {
    let Ok((mut at, mut legs, mut beetle)) = beetles.single_mut() else {
        return;
    };
    let walking = round.left > 0.0 && intent.walk != Vec2::ZERO;
    if walking {
        let step = intent.walk * SPEED * time.delta_secs();
        at.translation.x = (at.translation.x + step.x).clamp(-FIELD.x, FIELD.x);
        at.translation.y = (at.translation.y + step.y).clamp(-FIELD.y, FIELD.y);
        beetle.facing = if intent.walk.x.abs() > intent.walk.y.abs() {
            if intent.walk.x > 0.0 { 1 } else { 3 }
        } else if intent.walk.y > 0.0 {
            0
        } else {
            2
        };
    }
    // The legs move only while the beetle does, through the two pictures for the way it faces.
    if legs.paused == walking {
        legs.paused = !walking;
    }
    legs.play(beetle.facing * 2, beetle.facing * 2 + 1);
}

/// Drinks the drops the beetle reaches (each comes back somewhere else) and runs the clock.
#[allow(clippy::too_many_arguments)]
fn gather(
    time: Res<Time>,
    intent: Res<Intent>,
    mut round: ResMut<Round>,
    mut rng: ResMut<Rng>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
    beetles: Query<&Transform, (With<Beetle>, Without<Drop>)>,
    mut drops: Query<&mut Transform, With<Drop>>,
) {
    if round.left <= 0.0 {
        if intent.restart {
            round.score = 0;
            round.left = MORNING;
        }
        return;
    }
    let Ok(beetle) = beetles.single() else { return };
    let here = beetle.translation.truncate();
    for mut drop in &mut drops {
        if drop.translation.truncate().distance_squared(here) > REACH * REACH {
            continue;
        }
        let place = place(&mut rng);
        drop.translation.x = place.x;
        drop.translation.y = place.y;
        round.score += 1;
        let note = sounds.notes[round.run % sounds.notes.len()];
        round.run += 1;
        audio.play(note, 230);
    }
    round.left -= time.delta_secs();
    if round.left <= 0.0 {
        round.left = 0.0;
        audio.play(sounds.over, 255);
    }
}

/// Makes the drops glint, each in its own rhythm.
fn glisten(stats: Res<FrameStats>, mut drops: Query<(Entity, &mut Sprite), With<Drop>>) {
    for (entity, mut sprite) in &mut drops {
        // A glint lasts 8 frames out of every 64, starting at a moment that depends on
        // which drop it is.
        let moment = (stats.frame + entity.index_u32() * 11) % 64;
        let left = if moment < 8 { FRAME } else { 0 };
        sprite.region = Some((left, 0, left + FRAME, FRAME));
    }
}

/// Rewrites the text when what it shows has changed.
fn labels(round: Res<Round>, mut labels: Query<(&Label, &mut Text)>, mut shown: Local<(u32, u32)>) {
    let now = (round.score, round.left as u32 + (round.left > 0.0) as u32);
    if *shown == now {
        return;
    }
    *shown = now;
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Score => format!("DEW {:03}", round.score),
            Label::Clock => format!("{:02}", now.1),
            Label::Message if round.left > 0.0 => "".into(),
            Label::Message => format!("THE SUN IS UP: {} DROPS - START: AGAIN", round.score),
        };
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    round: Option<Res<Round>>,
    sheets: Option<Res<Sheets>>,
    beetles: Query<(&Transform, &Sprite, &Beetle)>,
    drops: Query<&Transform, With<Drop>>,
    mut poses: Local<[bool; 8]>,
) {
    let (Some(round), Some(sheets)) = (round, sheets) else {
        return;
    };
    let beetle = beetles.single().ok();
    // Which of the eight frames have been shown so far.
    if let Some((
        _,
        Sprite {
            region: Some(region),
            ..
        },
        _,
    )) = beetle
    {
        poses[(region.0 / FRAME) as usize] = true;
    }
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: {} drops drunk, {:.1} s left, {} sprites, work {} us",
        stats.frame, round.score, round.left, stats.sprites, stats.work_micros
    );
    t.check(
        "the sprite sheets are in video memory at their sizes",
        display.texture_size(sheets.beetle) == (8 * FRAME, FRAME)
            && display.texture_size(sheets.drop) == (2 * FRAME, FRAME),
    );
    t.check("the script drinks drops", round.score >= 3);
    t.check(
        "a drunk drop comes back: there are always eight",
        drops.iter().count() == DROPS,
    );
    t.check(
        "the beetle stays on the lawn",
        beetle.is_some_and(|(at, ..)| {
            at.translation.x.abs() <= FIELD.x && at.translation.y.abs() <= FIELD.y
        }),
    );
    t.check(
        "walking moves the legs: both poses were shown",
        poses.chunks(2).any(|facing| facing[0] && facing[1]),
    );
    t.check(
        "the beetle turned to face more than one way",
        poses
            .chunks(2)
            .filter(|facing| facing[0] || facing[1])
            .count()
            >= 2,
    );
    t.check(
        "the clock runs",
        round.left < MORNING - 3.0 && round.left > MORNING - 6.5,
    );
    // Fourteen patches of grass; the beetle and eight drops; three lines of text.
    t.check(
        "everything is drawn",
        (stats.quads, stats.sprites, stats.texts) == (14, 1 + DROPS as u32, 3),
    );
    // The picture: the beetle's shell is at its centre (the wing line, two texels wide
    // on screen as six pixels), and a corner of the screen is plain lawn.
    let snap = Snapshot::take(&display.screen);
    let half_height = display.screen.height as f32 / 2.0;
    if let Some((at, ..)) = beetle {
        let (x, y) = (320.0 + at.translation.x, half_height - at.translation.y);
        let shell = snap.pixel(x as u32 + 6, y as u32 + 6) & 0x00FF_FFFF;
        t.check(
            "the beetle's shell is where the beetle is",
            shell == pixel(200, 50, 60) & 0x00FF_FFFF,
        );
    }
    t.check(
        "the lawn is behind everything",
        snap.pixel(2, display.screen.height - 2) == LAWN.pixel(),
    );
    t.report(); // the test runner stops here; the game goes on, with the beetle in your hands
}
