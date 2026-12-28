//! Saved games on the memory card.
//!
//! ```ignore
//! app.insert_resource(Saves::new("SLUS_990.02", "Pebble Rally"));
//!
//! fn save(mut saves: ResMut<Saves>, progress: Res<Progress>) {
//!     // One save by name, as bytes or as a type that is `SaveData`:
//!     saves.store_data("progress", &*progress).unwrap();
//!     let back: Progress = saves.load_data("progress").unwrap();
//!     // Or numbered slots the player picks from, each with a line for the list:
//!     saves.store_slot(0, "LEVEL 3  12:40", 760, &progress.to_bytes()).unwrap();
//! }
//! ```
//!
//! On the console a save lives in the game's own folder on the card in slot 1
//! (`mc0:/BASLUS-99002/` for the game ID above), next to the two files the console's
//! browser needs to list it: `icon.sys` (the title and how the icon is lit) and `icon.icn`
//! (the icon itself, a small 3D model; the one written here is a plain gem). With a
//! loader's virtual memory card (OPL's VMC) the same code writes to that instead.
//!
//! On a PC saves go to `saves/<folder>/` in the folder the game runs in. On the web they
//! go to the browser's storage for the page (`localStorage`) and are there again on the
//! next visit, in the same browser.
//!
//! Writing takes a moment (most of a second for the smallest save on a real card), and
//! the game stands still meanwhile: show "saving" before you call [`Saves::store`] (or
//! let `Autosave` do it), and keep saves small. Never switch the console off during a
//! write.
//!
//! [`Saves::store_in_background`] writes while the game goes on; see there.
use crate::save_job::{CopySteps, Disk, Job, SECOND, Step, Writer, from_copies, newest_file};
use crate::savedata::{SaveData, SaveReader, SaveWriter, cut};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_app::{App, Plugin, PostUpdate, Startup};
use bevy_ecs::message::{Message, MessageWriter};
use bevy_ecs::prelude::*;
use ps2_rt::fs;

/// Why saving or loading did not work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// There is no memory card in slot 1, or the folder could not be made or written
    /// to for a reason that is not known.
    NoCard,
    /// There is no save by that name.
    NotFound,
    /// The name is not usable as a file name: use up to 31 letters, digits, `-` or `_`.
    BadName,
    /// The memory card has never been formatted. The console's own browser formats
    /// cards; this engine does not.
    NotFormatted,
    /// The save does not fit in the room that is left. Nothing was written.
    CardFull,
    /// The bytes are not a whole save of the kind asked for: cut short, changed,
    /// written by something else, or by a newer version of the game.
    Damaged,
}

impl core::fmt::Display for SaveError {
    /// A short sentence in capitals, which the built-in font can show as it is.
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.write_str(match self {
            SaveError::NoCard => "NO MEMORY CARD IN SLOT 1",
            SaveError::NotFound => "NO SAVE FOUND",
            SaveError::BadName => "NOT A NAME FOR A SAVE",
            SaveError::NotFormatted => "THE MEMORY CARD IS NOT FORMATTED",
            SaveError::CardFull => "NOT ENOUGH FREE SPACE ON THE MEMORY CARD",
            SaveError::Damaged => "THE SAVE IS DAMAGED",
        })
    }
}

/// What is in one of the numbered slots, as [`Saves::slots`] reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    /// Nothing has been saved here.
    Empty,
    /// A save, whole and unchanged.
    Used(SlotInfo),
    /// There is a file, but it is not a whole save. Offer to overwrite or delete it.
    Damaged,
}

/// What a save in a slot says about itself, for the list the player picks from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotInfo {
    /// The line the game gave to [`Saves::store_slot`]: a level's name, a play time.
    pub summary: String,
    /// The number the game gave: one that only grows, such as the seconds played or
    /// a count of saves. The slot with the highest one is the newest.
    pub stamp: u32,
    /// The size of the game's own data in the slot, in bytes.
    pub size: u32,
}

/// A slot's summary is cut to this many bytes.
pub const SUMMARY_MAX: usize = 64;

/// What `free_space` reports where room is not a concern (a PC, the web): as much as
/// an empty 8 MB card has.
#[cfg(not(target_arch = "mips64"))]
const PLENTY: u32 = 8 * 1024 * 1024;
/// A memory card hands out room in pieces of this many bytes.
pub(crate) const CLUSTER: u32 = 1024;
/// Room a new save folder takes before the first save: the folder itself and the two
/// icon files.
pub(crate) const FOLDER_ROOM: u32 = 5 * CLUSTER;

/// What is known about the card before a write.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Card {
    /// A formatted card with this many bytes free.
    Ready(u32),
    Missing,
    Unformatted,
    /// The driver gave no answer that makes sense: writing is tried anyway.
    #[cfg_attr(not(target_arch = "mips64"), allow(dead_code))]
    Unknown,
}

/// The room `bytes` of data take on a card: whole clusters.
pub(crate) fn room(bytes: usize) -> u32 {
    (bytes as u32).div_ceil(CLUSTER).max(1) * CLUSTER
}

/// The file a numbered slot is kept in.
pub(crate) fn slot_name(slot: u8) -> String {
    format!("slot-{slot}")
}

/// What a slot's file holds.
pub(crate) fn slot_file(summary: &str, stamp: u32, data: &[u8]) -> Vec<u8> {
    let mut file = SaveWriter::new(SLOT_TAG, 1);
    file.u32(stamp).str(cut(summary, SUMMARY_MAX)).bytes(data);
    file.finish()
}

/// The tag of a slot's file, which wraps the game's data with the summary and the stamp.
const SLOT_TAG: [u8; 4] = *b"SLOT";

/// What [`Saves`] does for saves in two copies. Only [`Saves::in_two_copies`] names these
/// functions, so a game without it does not have them in its program.
struct Copies {
    steps: &'static CopySteps<ThisDisk>,
    /// Reads the save of a path from its two files.
    load: fn(&str) -> Result<Vec<u8>, SaveError>,
    /// Deletes both files. False if there was none.
    remove: fn(&str) -> bool,
}

/// The two files of a save.
fn both(path: &str) -> [Option<Vec<u8>>; 2] {
    let second = read_file(&format!("{path}{SECOND}")).ok();
    [read_file(path).ok(), second]
}

fn remove_both(path: &str) -> bool {
    // The older one first: if the power goes in between, the newest is still there, and
    // not the one before it.
    let mut paths = [String::from(path), format!("{path}{SECOND}")];
    if newest_file(&both(path)) == Some(0) {
        paths.reverse();
    }
    paths.map(|path| fs::remove(&path).is_ok()).contains(&true)
}

/// The game's saves. Insert one as a resource; see the module documentation.
#[derive(Resource)]
pub struct Saves {
    /// The folder's path including the device, without a trailing slash.
    folder: String,
    title: String,
    /// Whether the folder and its icon files are known to exist.
    prepared: bool,
    /// A card state to report instead of the real one; see [`Saves::pretend_card`].
    pretend: Option<Result<u32, SaveError>>,
    /// What is done for saves in two copies, if they are kept so.
    copies: Option<&'static Copies>,
    /// The saves on their way.
    writer: Writer<ThisDisk>,
}

impl Saves {
    /// `game_id` is the disc's ID (`SLUS_990.02`): the folder is named after it, which is
    /// how the console matches saves to games. `title` is shown in the console's browser
    /// (up to 32 letters, digits and spaces).
    pub fn new(game_id: &str, title: &str) -> Saves {
        // "SLUS_990.02" -> "BASLUS-99002": region prefix, "_" becomes "-", no dot.
        let mut name = String::from("BA");
        for c in game_id.chars() {
            match c {
                '_' => name.push('-'),
                '.' => {}
                c => name.push(c.to_ascii_uppercase()),
            }
        }
        #[cfg(target_arch = "mips64")]
        let folder = format!("mc0:/{name}");
        #[cfg(not(target_arch = "mips64"))]
        let folder = format!("host:saves/{name}");
        Saves {
            folder,
            title: String::from(title),
            prepared: false,
            pretend: None,
            copies: None,
            writer: Writer::default(),
        }
    }

    /// Keeps every save in two copies, so that switching the console off (or pulling the
    /// card out) during a write costs at most the save being written, never the one
    /// before it. Each write goes to the file that does not hold the newest whole copy;
    /// loading takes the newest whole one. For every save of the game, however it is
    /// written: `store`, the background, `Autosave`, `SettingsPlugin`.
    ///
    /// ```ignore
    /// app.insert_resource(Saves::new("SLUS_990.02", "Pebble Rally").in_two_copies())
    /// ```
    ///
    /// Saves that a version of the game without this wrote load as before; the first
    /// write leaves them alone too. A save takes twice the room, two files (`x` and
    /// `x.2`), and its name may have 29 letters instead of 31. **A game that has shipped
    /// with this keeps it**: without it, the engine takes the first file for a plain save.
    pub fn in_two_copies(mut self) -> Saves {
        self.copies = Some(&Copies {
            steps: CopySteps::ALL,
            load: |path| from_copies(both(path)),
            remove: remove_both,
        });
        self
    }

    fn path(&self, name: &str) -> Result<String, SaveError> {
        let fine = !name.is_empty()
            && name.len()
                <= if self.copies.is_some() {
                    31 - SECOND.len()
                } else {
                    31
                }
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if fine {
            Ok(format!("{}/{name}", self.folder))
        } else {
            Err(SaveError::BadName)
        }
    }

    /// The pretended card, if there is one.
    fn pretended(&self) -> Option<Card> {
        Some(match self.pretend? {
            Ok(free) => Card::Ready(free),
            Err(SaveError::NotFormatted) => Card::Unformatted,
            Err(_) => Card::Missing,
        })
    }

    fn card(&self) -> Card {
        self.pretended().unwrap_or_else(ask_card)
    }

    /// Why a file that should be there could not be read: no card, an unformatted
    /// one, or simply no such save.
    fn why_missing(&self) -> SaveError {
        match self.card() {
            Card::Missing => SaveError::NoCard,
            Card::Unformatted => SaveError::NotFormatted,
            Card::Ready(_) | Card::Unknown => SaveError::NotFound,
        }
    }

    /// How many bytes are free for saves. On the console this asks the memory card
    /// (`NoCard` and `NotFormatted` are the errors); on a PC and the web it is always
    /// 8 MB, as on an empty card.
    ///
    /// [`Saves::store`] checks the room itself; this is for telling the player before
    /// they start ("this game needs 20 KB").
    pub fn free_space(&self) -> Result<u32, SaveError> {
        load_card_driver();
        match self.card() {
            Card::Ready(free) => Ok(free),
            Card::Unformatted => Err(SaveError::NotFormatted),
            Card::Missing | Card::Unknown => Err(SaveError::NoCard),
        }
    }

    /// Makes every call behave as if the card were in this state, on any platform:
    /// `Some(Err(SaveError::NoCard))` for no card, `Some(Err(SaveError::NotFormatted))`,
    /// `Some(Ok(2048))` for a card with 2 KB left. `None` is the real card again.
    ///
    /// For trying out a game's messages without pulling a card out, and for tests.
    pub fn pretend_card(&mut self, state: Option<Result<u32, SaveError>>) {
        self.pretend = state;
    }

    /// Writes a save, replacing one of the same name. The first call also makes the
    /// game's folder and its icon.
    ///
    /// The card is looked at first: without one, with an unformatted one or with too
    /// little room, the matching error comes back and nothing is written.
    ///
    /// Saves on their way in the background are written first.
    pub fn store(&mut self, name: &str, data: &[u8]) -> Result<(), SaveError> {
        let id = self.begin(name, data.into(), false)?;
        self.finish();
        self.writer.take(id).unwrap_or(Err(SaveError::NoCard))
    }

    /// Writes a save while the game goes on: [`Saves::store`], a step at a time. The
    /// same files are written in the same order, but the card works while frames are
    /// drawn. Needs [`BackgroundSavesPlugin`], which moves it along once a frame and
    /// tells the result in a [`SaveWritten`] message. The only error given back at once
    /// is `BadName`.
    ///
    /// ```ignore
    /// saves.store_in_background("progress", progress.to_bytes())?;
    /// // some forty frames later, in a system with a MessageReader<SaveWritten>:
    /// for SaveWritten { name, result } in written.read() { /* hide the notice */ }
    /// ```
    ///
    /// Several can be on their way: they are written one after the other. One that has
    /// not begun is replaced by a newer one of the same name (and one message comes for
    /// both). Until a save is written, [`Saves::load`] gives the bytes that are on
    /// their way. [`Saves::store`] and [`Saves::delete`] wait for all of them.
    ///
    /// **The card must stay in and the console on until the message has come**: show
    /// your notice until then ([`Saves::writing`]). On a PC and the web the save is
    /// written before the end of the frame.
    pub fn store_in_background(&mut self, name: &str, data: Vec<u8>) -> Result<(), SaveError> {
        self.begin(name, data, true).map(|_| ())
    }

    /// [`Saves::store_slot`] in the background; see [`Saves::store_in_background`]. The
    /// message's name is the slot's file, `slot-0` for slot 0.
    pub fn store_slot_in_background(
        &mut self,
        slot: u8,
        summary: &str,
        stamp: u32,
        data: &[u8],
    ) -> Result<(), SaveError> {
        self.store_in_background(&slot_name(slot), slot_file(summary, stamp, data))
    }

    /// Whether a save is on its way in the background.
    pub fn writing(&self) -> bool {
        !self.writer.jobs.is_empty()
    }

    /// Waits until everything on its way in the background is written. The game stands
    /// still meanwhile. The results are told as usual.
    pub fn finish(&mut self) {
        while self.writing() {
            self.go_on();
        }
    }

    /// Lines a save up and gives its id. With `told`, its end is a [`SaveWritten`]
    /// message; without, [`Saves::ended`] has it.
    pub(crate) fn begin(
        &mut self,
        name: &str,
        data: Vec<u8>,
        told: bool,
    ) -> Result<u32, SaveError> {
        self.path(name)?;
        let copies = self.copies.map(|copies| copies.steps);
        let folder = (&*self.folder, &*self.title, self.prepared, copies);
        let job = Job::new((0, name, told), folder, self.pretended(), data);
        Ok(self.writer.add(job))
    }

    /// Moves the saves on their way along as far as the card has come.
    pub(crate) fn go_on(&mut self) {
        if self.writing() {
            self.prepared |= self.writer.poll();
        }
    }

    /// The result of a save that [`Saves::begin`] lined up, once it has one.
    pub(crate) fn ended(&mut self, id: u32) -> Option<Result<(), SaveError>> {
        self.writer.take(id)
    }

    /// Reads a save back. While one of that name is on its way in the background, this
    /// gives what is being written, without asking the card.
    pub fn load(&self, name: &str) -> Result<Vec<u8>, SaveError> {
        let path = self.path(name)?;
        if let Some(data) = self.writer.on_the_way(name) {
            return Ok(data.into());
        }
        load_card_driver();
        if let Some(copies) = self.copies {
            return (copies.load)(&path).map_err(|error| match error {
                SaveError::NotFound => self.why_missing(),
                error => error,
            });
        }
        read_file(&path).map_err(|_| self.why_missing())
    }

    /// Whether a save by that name exists.
    pub fn exists(&self, name: &str) -> bool {
        self.load(name).is_ok()
    }

    /// Deletes a save. `NotFound` if there is none by that name.
    pub fn delete(&mut self, name: &str) -> Result<(), SaveError> {
        let path = self.path(name)?;
        self.finish();
        load_card_driver();
        let removed = match self.copies {
            Some(copies) => (copies.remove)(&path),
            None => fs::remove(&path).is_ok(),
        };
        if removed {
            Ok(())
        } else {
            Err(self.why_missing())
        }
    }

    /// The names of the game's saves, in alphabetical order. Empty without a card.
    pub fn list(&self) -> Vec<String> {
        load_card_driver();
        let mut names: Vec<String> = fs::list(&self.folder)
            .unwrap_or_default()
            .into_iter()
            .map(|mut entry| {
                // A second copy is the same save.
                if entry.name.ends_with(SECOND) {
                    entry.name.truncate(entry.name.len() - SECOND.len());
                }
                entry.name
            })
            .filter(|name| name != "icon.sys" && name != "icon.icn")
            .chain(self.writer.jobs.iter().map(|job| job.name.clone()))
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// Writes a value that is [`SaveData`] as a save: its fields behind a tag, a
    /// version and a checksum.
    pub fn store_data<T: SaveData>(&mut self, name: &str, value: &T) -> Result<(), SaveError> {
        self.store(name, &value.to_bytes())
    }

    /// Reads a value that is [`SaveData`] back. `Damaged` if what is stored under the
    /// name is not a whole save of that kind.
    pub fn load_data<T: SaveData>(&self, name: &str) -> Result<T, SaveError> {
        T::from_bytes(&self.load(name)?)
    }

    /// Writes the game's `data` into a numbered slot, with what the list of slots
    /// shows for it: `summary` is a line of the game's choice (up to
    /// [`SUMMARY_MAX`] bytes), `stamp` a number that only grows, such as the seconds
    /// played, by which the newest slot is found.
    pub fn store_slot(
        &mut self,
        slot: u8,
        summary: &str,
        stamp: u32,
        data: &[u8],
    ) -> Result<(), SaveError> {
        self.store(&slot_name(slot), &slot_file(summary, stamp, data))
    }

    /// The game's data in a slot, as it was given to [`Saves::store_slot`]. `NotFound`
    /// for an empty slot, `Damaged` for one that is not a whole save.
    pub fn load_slot(&self, slot: u8) -> Result<Vec<u8>, SaveError> {
        let file = self.load(&slot_name(slot))?;
        let mut file = SaveReader::new(&file, SLOT_TAG)?;
        file.u32()?;
        file.str()?;
        Ok(file.bytes()?.into())
    }

    /// Empties a slot. `NotFound` if it was empty already.
    pub fn delete_slot(&mut self, slot: u8) -> Result<(), SaveError> {
        self.delete(&slot_name(slot))
    }

    /// What is in slot `slot`: see [`Slot`].
    pub fn slot(&self, slot: u8) -> Slot {
        let file = match self.load(&slot_name(slot)) {
            Ok(file) => file,
            Err(SaveError::Damaged) => return Slot::Damaged,
            Err(_) => return Slot::Empty,
        };
        let info = |file: &[u8]| -> Result<SlotInfo, SaveError> {
            let mut file = SaveReader::new(file, SLOT_TAG)?;
            Ok(SlotInfo {
                stamp: file.u32()?,
                summary: file.str()?.into(),
                size: file.bytes()?.len() as u32,
            })
        };
        info(&file).map_or(Slot::Damaged, Slot::Used)
    }

    /// The first `count` slots (0, 1, 2, ...), for the list the player picks from.
    ///
    /// Every slot is read whole and its checksum checked, so a damaged one shows as
    /// such in the list. On a memory card that takes a moment for each used slot:
    /// call this once when the list is opened, not every frame.
    pub fn slots(&self, count: u8) -> Vec<Slot> {
        (0..count).map(|slot| self.slot(slot)).collect()
    }

    /// The slot among the first `count` that was saved last (the highest stamp), for
    /// "continue". `None` if none holds a whole save.
    pub fn newest_slot(&self, count: u8) -> Option<u8> {
        let stamp = |slot: u8| match self.slot(slot) {
            Slot::Used(info) => Some((info.stamp, slot)),
            _ => None,
        };
        (0..count).filter_map(stamp).max().map(|(_, slot)| slot)
    }
}

/// Moves the saves of [`Saves::store_in_background`] along, once a frame after the game's
/// `Update`, and sends a [`SaveWritten`] for each. It also wakes the card's driver at the
/// start, which takes a few frames' time the first time.
pub struct BackgroundSavesPlugin;

impl Plugin for BackgroundSavesPlugin {
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        app.add_message::<SaveWritten>()
            .add_systems(Startup, wake_card)
            .add_systems(PostUpdate, tell_written);
    }
}

/// A save of [`Saves::store_in_background`] is on the card, or could not be written.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct SaveWritten {
    /// The save's name, `slot-0` for slot 0.
    pub name: String,
    /// How it went: what [`Saves::store`] would have given back.
    pub result: Result<(), SaveError>,
}

/// Connects to the card before a save needs it.
fn wake_card() {
    let _ = ask_card();
}

fn tell_written(saves: Option<ResMut<Saves>>, mut written: MessageWriter<SaveWritten>) {
    let Some(mut saves) = saves else { return };
    let saves = saves.bypass_change_detection();
    saves.go_on();
    for ended in saves.writer.ended.extract_if(.., |ended| ended.told) {
        written.write(SaveWritten {
            name: ended.name,
            result: ended.result,
        });
    }
}

/// Where saves go on this platform.
#[cfg(target_arch = "mips64")]
type ThisDisk = MemoryCard;
#[cfg(not(target_arch = "mips64"))]
type ThisDisk = Files;

/// The memory card in slot 1: every step takes the card a while.
#[cfg(target_arch = "mips64")]
#[derive(Default)]
struct MemoryCard;

#[cfg(target_arch = "mips64")]
impl Disk for MemoryCard {
    const CARD: bool = true;

    unsafe fn begin(&mut self, step: Step) {
        use ps2_rt::card::{Task, begin};
        // (The caller keeps the bytes of a write where they are, as `begin` asks.)
        unsafe {
            begin(match step {
                Step::Card => Task::Info,
                Step::Size(path) => Task::Size(path),
                Step::MakeDir(path) => Task::MakeDir(path),
                Step::Write(path, data) => Task::Write(path, data),
            })
        }
    }

    fn begin_read(&mut self, path: &str) {
        ps2_rt::card::begin_read(path);
    }

    fn poll(&mut self) -> Option<i32> {
        ps2_rt::card::poll()
    }

    fn take_read(&mut self) -> Vec<u8> {
        ps2_rt::card::take_read()
    }

    fn card(&self, answer: i32) -> Card {
        card_of(ps2_rt::card::state(answer))
    }
}

#[cfg(target_arch = "mips64")]
fn card_of(state: ps2_rt::card::State) -> Card {
    use ps2_rt::card::State;
    match state {
        State::Ready(free) => Card::Ready(free),
        State::Unformatted => Card::Unformatted,
        State::Missing => Card::Missing,
        State::Unknown => Card::Unknown,
    }
}

/// Files, on a PC and the web: every step is done as soon as it is begun.
#[cfg(not(target_arch = "mips64"))]
#[derive(Default)]
struct Files {
    answer: i32,
    read: Vec<u8>,
}

#[cfg(not(target_arch = "mips64"))]
impl Disk for Files {
    const CARD: bool = false;

    unsafe fn begin(&mut self, step: Step) {
        let done = |result: Result<(), fs::Error>| if result.is_ok() { 0 } else { -1 };
        self.answer = match step {
            Step::Card => 0,
            Step::Size(path) => fs::read(path).map_or(-1, |data| data.len() as i32),
            Step::MakeDir(path) => done(fs::make_dir(path)),
            Step::Write(path, data) => done(fs::write(path, data)),
        };
    }

    fn begin_read(&mut self, path: &str) {
        let file = fs::read(path);
        self.answer = file.as_ref().map_or(-1, |data| data.len() as i32);
        self.read = file.unwrap_or_default();
    }

    fn poll(&mut self) -> Option<i32> {
        Some(self.answer)
    }

    fn take_read(&mut self) -> Vec<u8> {
        core::mem::take(&mut self.read)
    }

    fn card(&self, _: i32) -> Card {
        ask_card()
    }
}

/// Reads a save's file through the card's own service.
#[cfg(target_arch = "mips64")]
fn read_file(path: &str) -> Result<Vec<u8>, fs::Error> {
    ps2_rt::card::read(path)
}

/// Reads a save's file.
#[cfg(not(target_arch = "mips64"))]
fn read_file(path: &str) -> Result<Vec<u8>, fs::Error> {
    fs::read(path)
}

/// Asks the memory card in slot 1 how it is.
#[cfg(target_arch = "mips64")]
fn ask_card() -> Card {
    card_of(ps2_rt::card::info())
}

/// A PC's disk and a browser's storage have room, and nothing to format.
#[cfg(not(target_arch = "mips64"))]
fn ask_card() -> Card {
    Card::Ready(PLENTY)
}

/// Console: makes sure the memory-card driver is in place.
fn load_card_driver() {
    #[cfg(target_arch = "mips64")]
    ps2_rt::card::load_driver();
}

/// `icon.sys`: 964 bytes that tell the console's browser the save's title, the colours
/// behind the icon, how the icon is lit, and which file holds it.
pub(crate) fn icon_sys(title: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(964);
    out.extend_from_slice(b"PS2D");
    out.extend_from_slice(&0u16.to_le_bytes()); // an ordinary save
    // The title is stored as Japanese double-width characters, two bytes each.
    let wide: Vec<[u8; 2]> = title.chars().take(32).map(double_width).collect();
    // Where the title breaks into a second line, in bytes: after 16 characters at most.
    out.extend_from_slice(&((wide.len().min(16) * 2) as u16).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0x60u32.to_le_bytes()); // how see-through the backdrop is
    // Backdrop colours at the four corners (red, green, blue, unused; 0..255): a dusk sky.
    for corner in [
        [40, 60, 140, 0],
        [40, 60, 140, 0],
        [10, 14, 40, 0],
        [10, 14, 40, 0],
    ] {
        for value in corner {
            let value: i32 = value;
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    let floats = |out: &mut Vec<u8>, values: [f32; 4]| {
        for value in values {
            out.extend_from_slice(&value.to_le_bytes());
        }
    };
    // Three lights: their directions, then their colours, then the light from everywhere.
    for direction in [
        [0.5, 0.5, 0.5, 0.0],
        [0.0, -0.4, -0.1, 0.0],
        [-0.5, -0.5, 0.5, 0.0],
    ] {
        floats(&mut out, direction);
    }
    for color in [
        [0.6, 0.6, 0.6, 0.0],
        [0.4, 0.4, 0.4, 0.0],
        [0.3, 0.3, 0.4, 0.0],
    ] {
        floats(&mut out, color);
    }
    floats(&mut out, [0.5, 0.5, 0.5, 0.0]);
    let mut name = [0u8; 68];
    for (i, pair) in wide.iter().enumerate() {
        name[i * 2..i * 2 + 2].copy_from_slice(pair);
    }
    out.extend_from_slice(&name);
    // The icon shown in the list, while copying and while deleting: the same file.
    for _ in 0..3 {
        let mut file = [0u8; 64];
        file[..8].copy_from_slice(b"icon.icn");
        out.extend_from_slice(&file);
    }
    out.resize(964, 0);
    out
}

/// A character in the double-width form the console's browser shows (Shift-JIS).
/// Letters, digits and a little punctuation; anything else becomes a space.
fn double_width(c: char) -> [u8; 2] {
    let code: u16 = match c {
        '0'..='9' => 0x824F + (c as u16 - '0' as u16),
        'A'..='Z' => 0x8260 + (c as u16 - 'A' as u16),
        'a'..='z' => 0x8281 + (c as u16 - 'a' as u16),
        '-' => 0x815D,
        '.' => 0x8144,
        ':' => 0x8146,
        '!' => 0x8149,
        '?' => 0x8148,
        _ => 0x8140,
    };
    code.to_be_bytes()
}

/// `icon.icn`: the save's icon, a small 3D model. This one is a gem: an eight-sided
/// crystal, amber on top and violet below, in one still pose.
///
/// The file: a header (format mark, number of poses, texture kind, a 1.0, number of
/// corners), then for each corner its position, normal, texture point and colour, then
/// one animation (a single frame), then a 128x128 texture, here plain white and stored
/// as run lengths.
pub(crate) fn icon() -> Vec<u8> {
    let mut out = Vec::new();
    let word = |out: &mut Vec<u8>, value: u32| out.extend_from_slice(&value.to_le_bytes());
    // Positions are in 1/4096 units; in the browser +y points down and the icon stands
    // on y = 0, so the gem floats between y = -400 and y = -5200.
    let (top, bottom) = ([0, -5200, 0], [0, -400, 0]);
    let ring = [
        [2000, -2800, 0],
        [0, -2800, 2000],
        [-2000, -2800, 0],
        [0, -2800, -2000],
    ];
    let amber = [255u8, 190, 60, 128];
    let violet = [150u8, 90, 220, 128];
    let mut triangles: Vec<([[i32; 3]; 3], [u8; 4])> = Vec::new();
    for k in 0..4 {
        let (a, b) = (ring[k], ring[(k + 1) % 4]);
        triangles.push(([top, a, b], amber));
        triangles.push(([bottom, b, a], violet));
    }
    word(&mut out, 0x0001_0000); // format mark
    word(&mut out, 1); // one pose
    word(&mut out, 0x0F); // smooth shading, textured, texture stored as run lengths
    word(&mut out, 1.0f32.to_bits());
    word(&mut out, (triangles.len() * 3) as u32);
    for (corners, color) in &triangles {
        // The triangle's normal, for the browser's lighting, scaled to 4096 = length 1.
        let edge = |p: [i32; 3], q: [i32; 3]| {
            [
                (q[0] - p[0]) as f32,
                (q[1] - p[1]) as f32,
                (q[2] - p[2]) as f32,
            ]
        };
        let (u, v) = (edge(corners[0], corners[1]), edge(corners[0], corners[2]));
        let n = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let length = bevy_math::ops::sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).max(1.0);
        for corner in corners {
            for value in corner {
                out.extend_from_slice(&(*value as i16).to_le_bytes());
            }
            out.extend_from_slice(&1024u16.to_le_bytes());
            for value in n {
                out.extend_from_slice(&((value / length * 4096.0) as i16).to_le_bytes());
            }
            out.extend_from_slice(&1024u16.to_le_bytes());
            // Texture point (the texture is one plain colour, so any point will do).
            out.extend_from_slice(&2048i16.to_le_bytes());
            out.extend_from_slice(&2048i16.to_le_bytes());
            out.extend_from_slice(color);
        }
    }
    // The animation: one frame showing pose 0.
    word(&mut out, 1);
    word(&mut out, 1); // frame length
    word(&mut out, 0.0f32.to_bits()); // speed
    word(&mut out, 0); // start offset
    word(&mut out, 1); // one frame
    word(&mut out, 0); // which pose
    word(&mut out, 1); // one key
    word(&mut out, 0);
    word(&mut out, 1.0f32.to_bits());
    // The texture: 128 x 128 pixels of 16 bits, as runs of "repeat this pixel n times".
    // Plain white takes one run: 4 bytes, behind a length field.
    word(&mut out, 4);
    out.extend_from_slice(&(128u16 * 128).to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_sys_has_the_size_the_console_expects() {
        let file = icon_sys("Pebble Rally");
        assert_eq!(file.len(), 964);
        assert_eq!(&file[..4], b"PS2D");
        // The title starts at byte 192: "P" as a double-width letter.
        assert_eq!(&file[192..194], &[0x82, 0x6F]);
        assert_eq!(&file[260..268], b"icon.icn");
    }

    #[test]
    fn folder_is_named_after_the_game_id() {
        let saves = Saves::new("SLUS_990.02", "x");
        assert!(saves.folder.ends_with("/BASLUS-99002"));
        assert_eq!(saves.path("a/b"), Err(SaveError::BadName));
        assert!(saves.path("slot-1").is_ok());
    }

    #[test]
    fn slots_are_files_with_names_that_pass() {
        let saves = Saves::new("SLUS_990.02", "x");
        assert_eq!(slot_name(0), "slot-0");
        assert_eq!(slot_name(255), "slot-255");
        for slot in [0, 9, 10, 255] {
            assert!(saves.path(&slot_name(slot)).is_ok());
        }
        assert_ne!(slot_name(1), slot_name(11));
    }

    #[test]
    fn room_is_counted_in_whole_clusters() {
        assert_eq!(room(0), 1024);
        assert_eq!(room(1), 1024);
        assert_eq!(room(1024), 1024);
        assert_eq!(room(1025), 2048);
    }

    #[test]
    fn a_pretended_card_decides_before_anything_is_written() {
        let mut saves = Saves::new("SLUS_990.02", "x");
        assert_eq!(saves.free_space(), Ok(PLENTY));
        saves.pretend_card(Some(Err(SaveError::NoCard)));
        assert_eq!(saves.free_space(), Err(SaveError::NoCard));
        assert_eq!(saves.store("a", &[1]), Err(SaveError::NoCard));
        assert_eq!(saves.load("a"), Err(SaveError::NoCard));
        saves.pretend_card(Some(Err(SaveError::NotFormatted)));
        assert_eq!(saves.store("a", &[1]), Err(SaveError::NotFormatted));
        assert_eq!(saves.free_space(), Err(SaveError::NotFormatted));
        // 2 KB left: 1 KB of data and its entry fit, 2 KB of data do not.
        saves.pretend_card(Some(Ok(2048)));
        assert_eq!(saves.store("a", &[0; 2000]), Err(SaveError::CardFull));
        assert_eq!(saves.free_space(), Ok(2048));
    }

    #[test]
    fn icon_has_24_corners() {
        let file = icon();
        assert_eq!(u32::from_le_bytes(file[16..20].try_into().unwrap()), 24);
        // Header, 24 corners of 24 bytes, animation (36 bytes), texture (8 bytes).
        assert_eq!(file.len(), 20 + 24 * 24 + 36 + 8);
    }
}
