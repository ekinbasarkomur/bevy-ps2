//! Everything a game does with saves beyond one named blob: three numbered slots with a
//! line each for the list, a slot deleted, a damaged save told from a good one, settings
//! kept in a save of their own, the card's free room, a save kept in two copies so that
//! a write cut short leaves the one before it, and an autosave that shows its notice
//! before it writes.
//!
//! The whole run is a script: nothing needs a controller. What it leaves behind (a
//! folder `BASLUS-99012` with `slot-0` to `slot-2`, `settings` and `old`) is cleared at
//! the start of the next run, except `settings`, which that run reads as a game would.
//!
//! On a console this writes to the memory card in slot 1, about twenty small writes: the
//! picture stands still for a few seconds on frame 3.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_ps2::{
    Autosave, AutosavePlugin, Autosaved, ClearColor, Color, Ps2Plugin, SaveData, SaveError,
    SaveNotice, SaveReader, SaveWriter, Saves, SettingsFile, SettingsPlugin, Slot, Text,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const GAME_ID: &str = "SLUS_990.12";
const TITLE: &str = "Save Slots";
const NOTICE: &str = "SAVING - DO NOT REMOVE THE MEMORY CARD";

/// The frame the script is on, counted from 1 at the start of each frame.
#[derive(Resource, Default)]
struct Frame(u32);

/// The script's frames. The card work is on `CARD_FRAME`, a few frames in so that the
/// screen says so; the settings are changed on that frame and the two after it.
const CARD_FRAME: u32 = 3;
/// Frames the settings must stay the same before they are written.
const SETTLE: u32 = 10;
/// The autosave: asked for on `ASK_FRAME`, with the notice `LEAD` frames ahead of the
/// write and `HOLD` after it, and `INTERVAL` frames between writes at least.
const ASK_FRAME: u32 = 30;
const LEAD: u32 = 3;
const HOLD: u32 = 10;
const INTERVAL: u32 = 40;
const WRITE_FRAME: u32 = ASK_FRAME + LEAD;
const END_FRAME: u32 = WRITE_FRAME + INTERVAL + LEAD + HOLD + 4;

/// What a slot holds: the player's progress.
#[derive(Clone, Debug, PartialEq)]
struct Progress {
    level: u32,
    health: f32,
    name: String,
    /// New in version 2 of the save. A version 1 save has no coins: they count as 0.
    coins: u16,
}

impl SaveData for Progress {
    const TAG: [u8; 4] = *b"PRGS";
    const VERSION: u16 = 2;

    fn write(&self, save: &mut SaveWriter) {
        save.u32(self.level)
            .f32(self.health)
            .str(&self.name)
            .u16(self.coins);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Progress {
            level: save.u32()?,
            health: save.f32()?,
            name: save.str()?.into(),
            coins: if save.version() >= 2 { save.u16()? } else { 0 },
        })
    }
}

impl Progress {
    fn of(level: u32) -> Progress {
        Progress {
            level,
            health: 0.25 * level as f32,
            name: format!("PLAYER {level}"),
            coins: (level * 111) as u16,
        }
    }

    /// The line the slot list shows, and the seconds played (the stamp).
    fn summary(&self) -> String {
        format!("LEVEL {}  {} COINS", self.level, self.coins)
    }

    fn seconds(&self) -> u32 {
        self.level * 600
    }
}

/// How loud each kind of sound is, 0 to 100: four plain numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Volumes {
    master: u8,
    music: u8,
    effects: u8,
    voice: u8,
}

/// What the options screen sets. Kept apart from progress, in a save of its own.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
struct Settings {
    volumes: Volumes,
    invert_camera: bool,
    vibration: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            volumes: Volumes {
                master: 100,
                music: 80,
                effects: 90,
                voice: 100,
            },
            invert_camera: false,
            vibration: true,
        }
    }
}

impl SaveData for Settings {
    const TAG: [u8; 4] = *b"SETT";
    const VERSION: u16 = 1;

    fn write(&self, save: &mut SaveWriter) {
        let v = self.volumes;
        save.u8(v.master).u8(v.music).u8(v.effects).u8(v.voice);
        save.bool(self.invert_camera).bool(self.vibration);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Settings {
            volumes: Volumes {
                master: save.u8()?,
                music: save.u8()?,
                effects: save.u8()?,
                voice: save.u8()?,
            },
            invert_camera: save.bool()?,
            vibration: save.bool()?,
        })
    }
}

/// The checks, gathered over the run, and what the script saw on the way.
#[derive(Resource)]
struct Report {
    checks: Checks,
    /// The settings as they were read at the start, before the script changed them.
    settings_at_start: Settings,
    /// The settings were still waiting, unwritten, while they kept changing.
    settings_waited: bool,
    /// For every frame: was the autosave's notice due, and did the text show it?
    showing: [bool; 128],
    words: [bool; 128],
    /// The frame on which each autosave was written, and its result.
    written: Vec<(u32, Result<(), SaveError>)>,
}

#[derive(Component)]
enum Line {
    Slot(u8),
    Settings,
    Free,
}

fn main() {
    println!("slots");
    let mut settings = SettingsPlugin::<Settings>::new("settings");
    settings.settle_frames = SETTLE;
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(18, 22, 40)))
        .insert_resource(Saves::new(GAME_ID, TITLE))
        .add_plugins((AutosavePlugin, settings))
        .insert_resource(Autosave::new(LEAD, HOLD, INTERVAL))
        .insert_resource(Report {
            checks: Checks::new(),
            settings_at_start: Settings::default(),
            settings_waited: false,
            showing: [false; 128],
            words: [false; 128],
            written: Vec::new(),
        })
        .init_resource::<Frame>()
        .add_systems(Startup, setup)
        .add_systems(First, |mut frame: ResMut<Frame>| frame.0 += 1)
        .add_systems(Update, (card_work, change_settings, ask_for_autosaves))
        .add_systems(PostUpdate, lines)
        .add_systems(Last, (watch, finish).chain())
        .run();
}

fn setup(mut commands: Commands, settings: Res<Settings>, mut report: ResMut<Report>) {
    // The plugin has read the settings by now (it does so before `Startup`).
    report.settings_at_start = *settings;
    let white = Color(240, 244, 250);
    let soft = Color(150, 180, 210);
    commands.spawn((
        Text::new("SAVE SLOTS", 3, white),
        Transform::from_xyz(0.0, 170.0, 0.0),
    ));
    for slot in 0..3u8 {
        commands.spawn((
            Line::Slot(slot),
            Text::new("", 2, Color(255, 214, 110)),
            Transform::from_xyz(0.0, 90.0 - 40.0 * slot as f32, 0.0),
        ));
    }
    commands.spawn((
        Line::Settings,
        Text::new("", 1, soft),
        Transform::from_xyz(0.0, -60.0, 0.0),
    ));
    commands.spawn((
        Line::Free,
        Text::new("USING THE MEMORY CARD", 1, soft),
        Transform::from_xyz(0.0, -90.0, 0.0),
    ));
    // The autosave's notice: the engine fills in the words while it is due.
    commands.spawn((
        SaveNotice::new(NOTICE),
        Text::new("", 2, white),
        Transform::from_xyz(0.0, -160.0, 0.0),
    ));
}

/// Frame 3: slots, deleting, damage, versions, and what a missing or full card says.
fn card_work(frame: Res<Frame>, mut saves: ResMut<Saves>, mut report: ResMut<Report>) {
    if frame.0 != CARD_FRAME {
        return;
    }
    let t = &mut report.checks;

    let free = saves.free_space();
    println!("free space: {free:?}");
    if free.is_err() {
        println!("no usable memory card: most checks below will fail");
    }
    t.check("free space is reported", free.is_ok_and(|bytes| bytes > 0));

    // What an earlier run left behind goes first (the settings stay: see `finish`).
    for slot in 0..3 {
        let _ = saves.delete_slot(slot);
    }
    let _ = saves.delete("old");
    t.check(
        "after clearing up, all three slots are empty",
        saves.slots(3) == [Slot::Empty, Slot::Empty, Slot::Empty] && saves.newest_slot(3).is_none(),
    );

    // Slot 1 has been played longest: it is the one "continue" would pick.
    let games = [Progress::of(2), Progress::of(7), Progress::of(4)];
    let mut stored = true;
    for (slot, game) in games.iter().enumerate() {
        let result = saves.store_slot(
            slot as u8,
            &game.summary(),
            game.seconds(),
            &game.to_bytes(),
        );
        stored &= result.is_ok();
    }
    t.check("three slots are written", stored);

    let list = saves.slots(3);
    for (slot, entry) in list.iter().enumerate() {
        println!("slot {slot}: {entry:?}");
    }
    let listed = list.iter().zip(&games).all(|(entry, game)| match entry {
        Slot::Used(info) => {
            info.summary == game.summary()
                && info.stamp == game.seconds()
                && info.size as usize == game.to_bytes().len()
        }
        _ => false,
    });
    t.check("the list shows each slot's summary, stamp and size", listed);
    t.check(
        "the newest slot is found by its stamp",
        saves.newest_slot(3) == Some(1),
    );
    t.check(
        "a slot loads as the progress that was saved",
        saves
            .load_slot(2)
            .and_then(|bytes| Progress::from_bytes(&bytes))
            == Ok(games[2].clone()),
    );

    let deleted = saves.delete_slot(1);
    t.check(
        "a deleted slot is empty, and the others are not",
        deleted.is_ok()
            && saves.slot(1) == Slot::Empty
            && saves.load_slot(1) == Err(SaveError::NotFound)
            && matches!(saves.slot(0), Slot::Used(_))
            && saves.newest_slot(3) == Some(2),
    );
    t.check(
        "deleting it again reports that there is nothing",
        saves.delete_slot(1) == Err(SaveError::NotFound),
    );
    let names = saves.list();
    println!("saves in the folder: {names:?}");
    t.check(
        "the folder's list has the two slots that are left",
        names.iter().any(|name| name == "slot-0")
            && names.iter().any(|name| name == "slot-2")
            && !names.iter().any(|name| name == "slot-1")
            && !names.iter().any(|name| name.starts_with("icon")),
    );

    // Damage: one byte of slot 0 changed, and slot 2 cut short, as a write that was
    // interrupted would leave it.
    let mut changed = saves.load("slot-0").unwrap_or_default();
    let cut_short = saves.load("slot-2").unwrap_or_default();
    if let Some(byte) = changed.last_mut() {
        *byte ^= 0x01;
    }
    let _ = saves.store("slot-0", &changed);
    let _ = saves.store("slot-2", &cut_short[..cut_short.len().saturating_sub(5)]);
    t.check(
        "a save with one byte changed is reported as damaged",
        saves.slot(0) == Slot::Damaged && saves.load_slot(0) == Err(SaveError::Damaged),
    );
    t.check(
        "a save cut short is reported as damaged",
        saves.slot(2) == Slot::Damaged
            && saves.load_slot(2) == Err(SaveError::Damaged)
            && saves.newest_slot(3).is_none(),
    );
    // A damaged slot can be written over like an empty one.
    let _ = saves.store_slot(
        0,
        &games[0].summary(),
        games[0].seconds(),
        &games[0].to_bytes(),
    );
    let _ = saves.store_slot(
        2,
        &games[2].summary(),
        games[2].seconds(),
        &games[2].to_bytes(),
    );

    // What version 1 of this game wrote: no coins yet.
    let mut old = SaveWriter::new(Progress::TAG, 1);
    old.u32(5).f32(1.0).str("VETERAN");
    let _ = saves.store("old", &old.finish());
    let veteran = Progress {
        level: 5,
        health: 1.0,
        name: "VETERAN".into(),
        coins: 0,
    };
    t.check(
        "a save from an older version still loads",
        saves.load_data::<Progress>("old") == Ok(veteran),
    );
    t.check(
        "a save of another kind is refused",
        saves.load_data::<Settings>("old") == Err(SaveError::Damaged),
    );

    // Two copies: a write that is cut short leaves the save before it. The same folder,
    // as the next version of the game would open it.
    let mut twice = Saves::new(GAME_ID, TITLE).in_two_copies();
    let _ = twice.delete("twice");
    let _ = saves.store("twice", &Progress::of(1).to_bytes());
    let before = twice.load_data::<Progress>("twice");
    let stored = [2, 3].map(|level| twice.store_data("twice", &Progress::of(level)));
    t.check(
        "with two copies, a save from before there were any loads, and so do new ones",
        before == Ok(Progress::of(1))
            && stored == [Ok(()), Ok(())]
            && twice.load_data("twice") == Ok(Progress::of(3)),
    );
    // The newest copy (the third write, which is in the first file) loses its end.
    let newest = saves.load("twice").unwrap_or_default();
    let _ = saves.store("twice", &newest[..newest.len() / 2]);
    let after_cut = twice.load_data::<Progress>("twice");
    let again = twice.store_data("twice", &Progress::of(4));
    println!("two copies: after a cut {after_cut:?}, then {again:?}");
    t.check(
        "a write cut short leaves the save before it, and the next one works",
        after_cut == Ok(Progress::of(2))
            && again == Ok(())
            && twice.load_data("twice") == Ok(Progress::of(4)),
    );
    t.check(
        "two copies are one save in the list, and are deleted together",
        twice.list().iter().filter(|name| *name == "twice").count() == 1
            && twice.delete("twice") == Ok(())
            && !twice.list().iter().any(|name| name == "twice")
            && twice.delete("twice") == Err(SaveError::NotFound),
    );

    // The card's states, pretended: each is refused before anything is written.
    let big = [7u8; 3000];
    saves.pretend_card(Some(Err(SaveError::NoCard)));
    let no_card = saves.store("big", &big);
    saves.pretend_card(Some(Err(SaveError::NotFormatted)));
    let unformatted = (saves.store("big", &big), saves.free_space());
    saves.pretend_card(Some(Ok(2048)));
    let full = saves.store("big", &big);
    saves.pretend_card(None);
    println!("no card: {no_card:?}; unformatted: {unformatted:?}; 2 KB left: {full:?}");
    t.check(
        "no card, an unformatted card and a full card each have their error",
        no_card == Err(SaveError::NoCard)
            && unformatted == (Err(SaveError::NotFormatted), Err(SaveError::NotFormatted))
            && full == Err(SaveError::CardFull)
            && !saves.exists("big"),
    );
}

/// Frames 3 to 5: the options screen's slider moves three steps and a switch is thrown.
fn change_settings(
    frame: Res<Frame>,
    file: Res<SettingsFile<Settings>>,
    mut settings: ResMut<Settings>,
    mut report: ResMut<Report>,
) {
    let frame = frame.0;
    if (CARD_FRAME..CARD_FRAME + 3).contains(&frame) {
        // Different in every run, whatever the last run stored.
        settings.volumes.music = (settings.volumes.music + 7) % 101;
        if frame == CARD_FRAME {
            settings.invert_camera = !settings.invert_camera;
        }
    }
    // A write `SETTLE` frames after the first change would be done by now: it is still
    // waiting, because the value moved twice more.
    if frame == CARD_FRAME + SETTLE + 1 {
        report.settings_waited = file.pending() && file.stored.is_none();
    }
}

/// Three requests: one on `ASK_FRAME`, then two right after its write, of which the
/// later one counts and has to wait for the interval.
fn ask_for_autosaves(frame: Res<Frame>, mut autosave: ResMut<Autosave>) {
    let ask = |autosave: &mut Autosave, level: u32| {
        let game = Progress::of(level);
        autosave.request_slot(1, &game.summary(), game.seconds(), game.to_bytes());
    };
    match frame.0 {
        ASK_FRAME => ask(&mut autosave, 8),
        f if f == WRITE_FRAME + 1 => ask(&mut autosave, 9),
        f if f == WRITE_FRAME + 3 => ask(&mut autosave, 10),
        _ => {}
    }
}

/// Notes, at the end of every frame, what is about to be drawn.
fn watch(
    frame: Res<Frame>,
    autosave: Res<Autosave>,
    mut done: MessageReader<Autosaved>,
    notices: Query<&Text, With<SaveNotice>>,
    mut report: ResMut<Report>,
) {
    let frame = frame.0;
    if let Some(showing) = report.showing.get_mut(frame as usize) {
        *showing = autosave.showing();
    }
    if let Some(words) = report.words.get_mut(frame as usize) {
        *words = notices.iter().all(|text| text.text == NOTICE);
    }
    for Autosaved(result) in done.read() {
        println!("frame {frame}: autosave {result:?}");
        report.written.push((frame, *result));
    }
}

fn lines(
    frame: Res<Frame>,
    saves: Res<Saves>,
    settings: Res<Settings>,
    autosave: Res<Autosave>,
    mut writes: Local<u32>,
    mut lines: Query<(&Line, &mut Text)>,
) {
    // The card is only read when something on it has changed.
    let card_changed = frame.0 == CARD_FRAME || *writes != autosave.writes();
    *writes = autosave.writes();
    if !card_changed && !settings.is_changed() {
        return;
    }
    for (line, mut text) in &mut lines {
        match line {
            Line::Slot(slot) if card_changed => {
                text.text = match saves.slot(*slot) {
                    Slot::Empty => format!("SLOT {}  EMPTY", slot + 1),
                    Slot::Damaged => format!("SLOT {}  DAMAGED", slot + 1),
                    Slot::Used(info) => format!(
                        "SLOT {}  {}  {}:{:02}",
                        slot + 1,
                        info.summary,
                        info.stamp / 3600,
                        info.stamp / 60 % 60
                    ),
                };
            }
            Line::Free if card_changed => {
                text.text = match saves.free_space() {
                    Ok(bytes) => format!("{} KB FREE", bytes / 1024),
                    Err(error) => format!("{error}"),
                };
            }
            Line::Settings => {
                let v = settings.volumes;
                text.text = format!(
                    "VOLUME {} {} {} {}   CAMERA {}   VIBRATION {}",
                    v.master,
                    v.music,
                    v.effects,
                    v.voice,
                    if settings.invert_camera {
                        "INVERTED"
                    } else {
                        "NORMAL"
                    },
                    if settings.vibration { "ON" } else { "OFF" },
                );
            }
            _ => {}
        }
    }
}

fn finish(
    frame: Res<Frame>,
    saves: Res<Saves>,
    settings: Res<Settings>,
    file: Res<SettingsFile<Settings>>,
    autosave: Res<Autosave>,
    mut report: ResMut<Report>,
) {
    if frame.0 != END_FRAME {
        return;
    }
    let report = &mut *report;
    let t = &mut report.checks;

    // Settings: read at the start (a first run finds none and uses the defaults; a
    // later run finds what the run before stored), written once after the last change.
    println!(
        "settings: read {:?}, at start {:?}, now {:?}, written {:?}",
        file.loaded, report.settings_at_start, *settings, file.stored
    );
    t.check(
        "settings were read at the start, or there were none yet",
        match file.loaded {
            Some(Ok(())) => true,
            Some(Err(SaveError::NotFound)) => report.settings_at_start == Settings::default(),
            _ => false,
        },
    );
    t.check(
        "changed settings wait until they stop changing",
        report.settings_waited,
    );
    t.check(
        "then they are stored, and read back the same",
        file.stored == Some(Ok(()))
            && !file.pending()
            && *settings != report.settings_at_start
            && saves.load_data::<Settings>("settings") == Ok(*settings),
    );

    // The autosave. The notice is drawn at the end of a frame, the write happens in a
    // later frame's update: so `LEAD` frames show it before the game stands still.
    let shown: Vec<u32> = (0..END_FRAME)
        .filter(|f| report.showing[*f as usize])
        .collect();
    let second = report.written.get(1).map_or(0, |(frame, _)| *frame);
    println!(
        "autosaves: {:?}; notice from frame {:?} to {:?}",
        report.written,
        shown.first(),
        shown.last()
    );
    t.check(
        "the first autosave is written when its notice has been up for 3 frames",
        report.written.first() == Some(&(WRITE_FRAME, Ok(())))
            && (ASK_FRAME..WRITE_FRAME).all(|f| report.showing[f as usize])
            && !report.showing[ASK_FRAME as usize - 1],
    );
    t.check(
        "the notice stays for 10 more frames, then goes",
        (WRITE_FRAME..WRITE_FRAME + HOLD).all(|f| report.showing[f as usize])
            && !report.showing[(WRITE_FRAME + HOLD) as usize],
    );
    t.check(
        "the notice's text holds the words exactly while it is due",
        (0..END_FRAME).all(|f| report.showing[f as usize] == report.words[f as usize]),
    );
    t.check(
        "requests made right after wait for the interval, and the last one is written",
        report.written.len() == 2
            && report.written[1].1 == Ok(())
            && second >= WRITE_FRAME + INTERVAL
            && (second - LEAD..second + HOLD).all(|f| report.showing[f as usize])
            && autosave.writes() == 2
            && autosave.last() == Some(Ok(()))
            && !autosave.pending()
            && saves
                .load_slot(1)
                .and_then(|bytes| Progress::from_bytes(&bytes))
                == Ok(Progress::of(10)),
    );
    let t = core::mem::take(&mut report.checks);
    t.report(); // the test runner stops here; the picture stays
}
