//! A save that counts: how many times this program has been started, and how many times
//! ✕ has been pressed in all those runs together.
//!
//! `examples/saves` checks that storing and loading work; this one shows how a game uses
//! them. Three things worth copying:
//!
//! - **Fields written in order.** There is no `serde` here: a save is a handful of
//!   numbers, and `Progress`'s [`SaveData`] says exactly which. The engine puts a tag, a
//!   version and a checksum in front, so a later version of the game can tell an old
//!   save from a damaged one.
//! - **A save from before still loads.** The first version of this program laid its
//!   save out by hand, without a checksum. [`Progress::from_bytes`] still reads that.
//! - **"Saving" goes on screen before the write.** A memory card is slow and the game
//!   stands still while it is written, so the frame before must already say so. The
//!   engine's [`Autosave`] sees to that.
//! - **A missing save is the normal first run**, not an error; a card that is not there
//!   is reported and the game carries on without saving.
//!
//! On a console the save goes to the memory card in slot 1 (folder `BASLUS-99021`), on a
//! PC into `saves/` where the program runs, on the web into the browser's storage.
//!
//! ✕: count a press and save. △: start counting from nothing again. (Keyboard, on the web
//! and in the PC's window: Space and F.)
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_ps2::{
    Autosave, AutosavePlugin, Autosaved, ClearColor, Color, FrameStats, Ps2Plugin, SaveData,
    SaveError, SaveReader, SaveWriter, Saves, Text,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// The disc ID the save folder is named after, and the title the console's browser shows.
const GAME_ID: &str = "SLUS_990.21";
const TITLE: &str = "Launch Counter";
/// The save's name inside the game's folder.
const SAVE: &str = "progress";
/// The first frames show "LOADING"; the card is read and written on this one.
const LOAD_FRAME: u32 = 3;
const CHECK_FRAME: u32 = 6;

/// What is kept between runs.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Progress {
    launches: u32,
    presses: u32,
}

impl SaveData for Progress {
    const TAG: [u8; 4] = *b"LCNT";
    const VERSION: u16 = 1;

    fn write(&self, save: &mut SaveWriter) {
        save.u32(self.launches).u32(self.presses);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Progress {
            launches: save.u32()?,
            presses: save.u32()?,
        })
    }
}

impl Progress {
    /// The save's bytes: a tag, a version and a checksum, then the two numbers.
    fn to_bytes(self) -> Vec<u8> {
        SaveData::to_bytes(&self)
    }

    /// `None` for anything that is not a save of this program.
    fn from_bytes(bytes: &[u8]) -> Option<Progress> {
        if let Ok(progress) = <Progress as SaveData>::from_bytes(bytes) {
            return Some(progress);
        }
        // What this program wrote before it had a checksum: the letters "LC", a
        // version of 1, then the two numbers, low byte first. Eleven bytes exactly.
        let [b'L', b'C', 1, l0, l1, l2, l3, p0, p1, p2, p3] = *bytes else {
            return None;
        };
        Some(Progress {
            launches: u32::from_le_bytes([l0, l1, l2, l3]),
            presses: u32::from_le_bytes([p0, p1, p2, p3]),
        })
    }
}

/// How the last read and write went, for the screen and the checks.
#[derive(Resource, Default)]
struct Card {
    loaded: Option<Result<Progress, SaveError>>,
    stored: Option<Result<(), SaveError>>,
}

#[derive(Component)]
enum Line {
    Headline,
    Launches,
    Presses,
    Status,
}

fn main() {
    println!("launches");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(16, 30, 44)))
        .insert_resource(Saves::new(GAME_ID, TITLE))
        // The notice one frame ahead of a write and half a second after it; a write a
        // second at most, however fast the button is pressed.
        .add_plugins(AutosavePlugin)
        .insert_resource(Autosave::new(1, 25, 50))
        .init_resource::<Progress>()
        .init_resource::<Card>()
        .add_systems(Startup, setup)
        .add_systems(Update, (load_once, written, buttons, lines).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands) {
    let white = Color(240, 244, 250);
    let soft = Color(150, 180, 210);
    for (line, text, scale, color, y) in [
        (Line::Headline, "LAUNCH COUNTER", 3, white, 120.0),
        (Line::Launches, "", 3, Color(255, 214, 110), 40.0),
        (Line::Presses, "", 2, white, -20.0),
        (Line::Status, "LOADING", 2, soft, -90.0),
    ] {
        commands.spawn((
            line,
            Text::new(text, scale, color),
            Transform::from_xyz(0.0, y, 0.0),
        ));
    }
    commands.spawn((
        Text::new("X: COUNT A PRESS   /\\: START OVER", 1, soft),
        Transform::from_xyz(0.0, -150.0, 0.0),
    ));
}

/// Once, a few frames in: reads the save, counts this launch, and asks for it to be written.
fn load_once(
    stats: Res<FrameStats>,
    saves: Res<Saves>,
    mut progress: ResMut<Progress>,
    mut card: ResMut<Card>,
    mut autosave: ResMut<Autosave>,
) {
    if stats.frame != LOAD_FRAME {
        return;
    }
    let loaded = match saves.load(SAVE) {
        // Something by that name that this version did not write counts as no save.
        Ok(bytes) => Progress::from_bytes(&bytes).ok_or(SaveError::NotFound),
        Err(error) => Err(error),
    };
    println!("loaded: {loaded:?}");
    *progress = loaded.unwrap_or_default();
    progress.launches += 1;
    card.loaded = Some(loaded);
    autosave.request(SAVE, progress.to_bytes());
}

/// Notes how each write went. The engine's [`Autosave`] does the writing: one frame
/// after it was asked for, so that the frame on screen during the write already says
/// "SAVING".
fn written(mut done: MessageReader<Autosaved>, mut card: ResMut<Card>) {
    for Autosaved(stored) in done.read() {
        if *stored == Err(SaveError::NoCard) {
            println!("no memory card to write to: counting goes on without saving");
        }
        card.stored = Some(*stored);
    }
}

fn buttons(
    gamepads: Query<&Gamepad>,
    mut progress: ResMut<Progress>,
    card: Res<Card>,
    mut autosave: ResMut<Autosave>,
) {
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    if card.loaded.is_none() {
        return;
    }
    let before = *progress;
    if gamepad.just_pressed(GamepadButton::South) {
        progress.presses += 1;
    }
    if gamepad.just_pressed(GamepadButton::North) {
        *progress = Progress {
            launches: 1,
            presses: 0,
        };
    }
    // A request made while another waits replaces it: the newest numbers are written.
    if *progress != before {
        autosave.request(SAVE, progress.to_bytes());
    }
}

fn lines(
    progress: Res<Progress>,
    card: Res<Card>,
    autosave: Res<Autosave>,
    mut was_saving: Local<bool>,
    mut lines: Query<(&Line, &mut Text)>,
) {
    // From the frame a save is asked for until its notice has gone.
    let saving = autosave.pending() || autosave.showing();
    if !progress.is_changed() && !card.is_changed() && saving == *was_saving {
        return;
    }
    *was_saving = saving;
    for (line, mut text) in &mut lines {
        let new: String = match line {
            Line::Headline => continue,
            Line::Launches if card.loaded.is_none() => "".into(),
            Line::Launches => format!("THIS IS LAUNCH {}", progress.launches),
            Line::Presses if card.loaded.is_none() => "".into(),
            Line::Presses => format!("X PRESSED {} TIMES IN ALL", progress.presses),
            Line::Status => match (card.loaded, saving, card.stored) {
                (None, ..) => "LOADING".into(),
                (_, true, _) => "SAVING - DO NOT REMOVE THE MEMORY CARD".into(),
                (_, _, Some(Err(_))) => "NO MEMORY CARD: NOT SAVED".into(),
                (Some(Err(_)), ..) => "FIRST RUN: A NEW SAVE WAS MADE".into(),
                _ => "SAVED".into(),
            },
        };
        text.text = new;
    }
}

fn checks(stats: Res<FrameStats>, progress: Res<Progress>, card: Res<Card>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "launch {}, {} presses; read {:?}, write {:?}",
        progress.launches, progress.presses, card.loaded, card.stored
    );
    let sample = Progress {
        launches: 0x0102_0304,
        presses: 77,
    };
    t.check(
        "a save's bytes turn back into what was saved",
        Progress::from_bytes(&sample.to_bytes()) == Some(sample),
    );
    t.check(
        "bytes that are not a save are refused",
        Progress::from_bytes(b"LC\x02 another version").is_none()
            && Progress::from_bytes(&sample.to_bytes()[..7]).is_none(),
    );
    t.check(
        "the first read found a save or reported none",
        matches!(card.loaded, Some(Ok(_)) | Some(Err(SaveError::NotFound))),
    );
    t.check(
        "this launch was counted",
        progress.launches
            == card
                .loaded
                .and_then(Result::ok)
                .map_or(1, |p| p.launches + 1),
    );
    t.check("the save was written", card.stored == Some(Ok(())));
    // What a later run will find: read through a `Saves` of its own, as that run will.
    let later = Saves::new(GAME_ID, TITLE);
    t.check(
        "a later run finds this launch on the card",
        later
            .load(SAVE)
            .ok()
            .and_then(|bytes| Progress::from_bytes(&bytes))
            == Some(*progress),
    );
    t.report(); // the test runner stops here; the buttons work from now on
}
