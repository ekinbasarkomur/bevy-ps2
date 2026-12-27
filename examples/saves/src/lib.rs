//! Saved games: writes a save, reads it back, replaces it, and checks what a missing save
//! and a bad name report. Then two saves are written in the background, while a square
//! goes on moving: on a console the card is busy for seconds and no frame is late.
//!
//! On a console this writes to the memory card in slot 1 (or the loader's virtual card):
//! a folder `BASLUS-99011` with the two icon files and three saves, 26 KB in all. It can
//! be deleted in the console's browser like any save. On a PC the same goes to `saves/`
//! in the run folder, and on the web into the browser's storage.
#![no_std]
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ps2::{
    BackgroundSavesPlugin, ClearColor, Color, FrameStats, Ps2Plugin, Quad, SaveError, SaveWritten,
    Saves, Text,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// The frame of the saves the game stands still for: a few frames in, so that "SAVING"
/// is on screen.
const STORE_FRAME: u32 = 5;
/// The frame on which the saves in the background are asked for.
const ASK_FRAME: u32 = 10;
/// How many bytes the large one has. Standing still for it would take seconds.
const LARGE: usize = 20_000;
/// Where the test gives up: a minute at 50 Hz.
const LAST_FRAME: u32 = 3000;
/// One frame at 50 Hz, in microseconds.
const BUDGET: u32 = 20_000;

/// What the background part saw.
#[derive(Resource, Default)]
struct Background {
    checks: Checks,
    /// Every message, in order: the save's name, its result and the frame.
    written: Vec<(String, Result<(), SaveError>, u32)>,
    /// Frames drawn while a save was on its way, and the longest one's work.
    frames: u32,
    worst: u32,
    /// Whether the save read back whole while it was still on its way.
    seen_on_the_way: bool,
    /// A save was on its way at the end of the last frame.
    writing: bool,
    ended: bool,
}

#[derive(Component)]
struct Mover;

fn main() {
    println!("saves");
    App::new()
        .add_plugins((Ps2Plugin, BackgroundSavesPlugin))
        .insert_resource(ClearColor(Color(20, 24, 48)))
        .insert_resource(Saves::new("SLUS_990.11", "Save Test"))
        .init_resource::<Background>()
        .add_systems(Startup, setup)
        .add_systems(First, (stand_still, in_background).chain())
        .add_systems(Update, slide)
        .add_systems(Last, written)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Text::new("SAVING", 3, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    commands.spawn((
        Mover,
        Quad {
            size: bevy_math::Vec2::splat(24.0),
            color: Color(255, 190, 60),
        },
        Transform::from_xyz(-200.0, -80.0, 0.0),
    ));
}

/// Something that moves: it stands still when the game does.
fn slide(stats: Res<FrameStats>, mut movers: Query<&mut Transform, With<Mover>>) {
    for mut at in &mut movers {
        at.translation.x = (stats.frame * 4 % 400) as f32 - 200.0;
    }
}

/// `length` bytes that are easy to recognise.
fn pattern(length: usize, step: usize, modulo: usize) -> Vec<u8> {
    (0..length).map(|i| (i * step % modulo) as u8).collect()
}

/// `store` and `load`: the game stands still until the card is done.
fn stand_still(
    stats: Res<FrameStats>,
    mut saves: ResMut<Saves>,
    mut background: ResMut<Background>,
) {
    if stats.frame != STORE_FRAME {
        return;
    }
    let t = &mut background.checks;
    // 300 bytes, and a second version of them.
    let first = pattern(300, 7, 251);
    let second = pattern(40, 13, 241);

    let stored = saves.store("progress", &first);
    if stored == Err(SaveError::NoCard) {
        println!("no memory card to write to: nothing more can be checked");
    }
    t.check("a save is written", stored.is_ok());
    t.check(
        "it reads back byte for byte",
        saves.load("progress").as_deref() == Ok(&first[..]),
    );
    t.check(
        "a second write replaces it",
        saves.store("progress", &second).is_ok(),
    );
    t.check(
        "the newer, shorter save is what loads",
        saves.load("progress").as_deref() == Ok(&second[..]),
    );
    t.check("the save exists", saves.exists("progress"));
    t.check(
        "a save that was never written is reported missing",
        saves.load("nothing").err() == Some(SaveError::NotFound),
    );
    t.check(
        "a name that is not a file name is refused",
        saves.store("a/b", &first) == Err(SaveError::BadName),
    );
}

/// `store_in_background`: the card is written while the game goes on.
fn in_background(
    stats: Res<FrameStats>,
    mut saves: ResMut<Saves>,
    mut background: ResMut<Background>,
) {
    let background = &mut *background;
    let large = || pattern(LARGE, 31, 253);
    if stats.frame == ASK_FRAME {
        let asked = saves.store_in_background("large", large());
        // This one waits for the first, and is replaced before its turn comes.
        let _ = saves.store_in_background("small", pattern(10, 1, 256));
        let _ = saves.store_in_background("small", pattern(60, 3, 256));
        background.checks.check(
            "saves are taken on for the background, except by a bad name",
            asked.is_ok()
                && saves.writing()
                && saves.store_in_background("a/b", Vec::new()) == Err(SaveError::BadName),
        );
        // What is on its way is what loads.
        background.seen_on_the_way = saves.load("large").as_deref() == Ok(&large()[..])
            && saves.load("small").as_deref() == Ok(&pattern(60, 3, 256)[..]);
        return;
    }
    if stats.frame <= ASK_FRAME || background.ended {
        return;
    }
    // The work of the frame before this one, which began with a save on its way.
    if background.writing {
        background.frames += 1;
        background.worst = background.worst.max(stats.work_micros);
    }
    background.writing = saves.writing();
    if background.writing && stats.frame < LAST_FRAME {
        return;
    }
    background.ended = true;

    println!(
        "in the background: {} frames, {} us of work in the worst; written {:?}",
        background.frames, background.worst, background.written
    );
    let t = &mut background.checks;
    t.check(
        "until it is written, a save loads as what is on its way",
        background.seen_on_the_way,
    );
    let order: Vec<(&str, bool)> = background
        .written
        .iter()
        .map(|(name, result, _)| (&**name, result.is_ok()))
        .collect();
    t.check(
        "they are written one after the other, with a message for each",
        order == [("large", true), ("small", true)],
    );
    t.check(
        "both read back byte for byte",
        saves.load("large").as_deref() == Ok(&large()[..])
            && saves.load("small").as_deref() == Ok(&pattern(60, 3, 256)[..]),
    );
    // Off the console a file is written in no time: there is nothing to go on during.
    t.check(
        "the game went on meanwhile (on a console: for many frames, none of them late)",
        !cfg!(target_arch = "mips64") || (background.frames > 20 && background.worst < BUDGET),
    );
    let t = core::mem::take(&mut background.checks);
    t.finish();
}

/// Notes the messages.
fn written(
    stats: Res<FrameStats>,
    mut messages: MessageReader<SaveWritten>,
    mut background: ResMut<Background>,
) {
    for SaveWritten { name, result } in messages.read() {
        background
            .written
            .push((name.clone(), *result, stats.frame));
    }
}
