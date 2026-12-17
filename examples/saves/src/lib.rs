//! Saved games: writes a save, reads it back, replaces it, and checks what a missing save
//! and a bad name report.
//!
//! On a console this writes to the memory card in slot 1 (or the loader's virtual card):
//! a folder `BASLUS-99011` with the two icon files and one small save. It can be deleted
//! in the console's browser like any save. On a PC the same goes to `saves/` in the run
//! folder. The web build has no saves yet, so this example is not a web test.
#![no_std]
extern crate alloc;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ps2::{ClearColor, Color, FrameStats, Ps2Plugin, SaveError, Saves, Text};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

fn main() {
    println!("saves");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(20, 24, 48)))
        .insert_resource(Saves::new("SLUS_990.11", "Save Test"))
        .add_systems(Startup, setup)
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Text::new("SAVING", 3, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

fn checks(stats: Res<FrameStats>, mut saves: ResMut<Saves>) {
    // A few frames in, so that "SAVING" is on screen while the card is written.
    if stats.frame != 5 {
        return;
    }
    let mut t = Checks::new();
    // 300 bytes that are easy to recognise, and a second version of them.
    let first: Vec<u8> = (0..300u32).map(|i| (i * 7 % 251) as u8).collect();
    let second: Vec<u8> = (0..40u32).map(|i| (i * 13 % 241) as u8).collect();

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
    t.finish();
}
