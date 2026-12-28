//! Saving without being asked: an autosave that shows its notice first, and settings
//! that are stored when they change.
//!
//! Both are plugins a game adds itself; a game without them runs none of this.
//!
//! ```ignore
//! app.insert_resource(Saves::new("SLUS_990.02", "Pebble Rally"))
//!     .add_plugins(AutosavePlugin)
//!     .add_plugins(SettingsPlugin::<Settings>::new("settings"));
//!
//! // A line of text that is only there while the card is in use:
//! commands.spawn((
//!     SaveNotice::new("SAVING - DO NOT REMOVE THE MEMORY CARD"),
//!     Text::new("", 1, Color(255, 255, 255)),
//!     Transform::from_xyz(0.0, -200.0, 5.0),
//! ));
//!
//! fn checkpoint(mut autosave: ResMut<Autosave>, progress: Res<Progress>) {
//!     autosave.request("progress", progress.to_bytes());
//! }
//! ```
use crate::savedata::SaveData;
use crate::saves::{slot_file, slot_name};
use crate::{SaveError, Saves, Text};
use alloc::string::String;
use alloc::vec::Vec;
use bevy_app::{App, Plugin, PostUpdate, PreStartup};
use bevy_ecs::component::Mutable;
use bevy_ecs::message::{Message, MessageWriter};
use bevy_ecs::prelude::*;
use core::marker::PhantomData;

/// Adds [`Autosave`]: the resource, the system that writes when a save is due, the
/// [`Autosaved`] message and the [`SaveNotice`] component.
pub struct AutosavePlugin;

impl Plugin for AutosavePlugin {
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        app.init_resource::<Autosave>()
            .add_message::<Autosaved>()
            .add_systems(PostUpdate, (run, show_notice).chain());
    }
}

/// Where a requested save goes.
enum Target {
    Name(String),
    Slot {
        slot: u8,
        summary: String,
        stamp: u32,
    },
}

enum Stage {
    /// Nothing is going on.
    Idle,
    /// The notice has been drawn this many times; the write comes after `lead_frames`.
    Lead(u32),
    /// The save with this id is being written in the background.
    Writing(u32),
    /// The write is done; the notice stays for this many more frames.
    Hold(u32),
}

/// Writes saves the game asks for, at moments it does not choose itself: the notice is
/// on screen first, and writes keep a distance from each other.
///
/// [`Autosave::request`] only notes what to save. The write happens in a later frame:
/// once [`Autosave::interval_frames`] have passed since the last one, the notice shows
/// for [`Autosave::lead_frames`] frames, then the save is written (the game stands
/// still meanwhile, with the notice on screen, unless it is written
/// [in the background](Autosave::in_background)), then the notice stays for
/// [`Autosave::hold_frames`] more. The result arrives as an [`Autosaved`] message and
/// stays in [`Autosave::last`].
#[derive(Resource)]
pub struct Autosave {
    /// Frames the notice is on screen before the write starts. At least 1 is used.
    pub lead_frames: u32,
    /// Frames the notice stays after the write, so that it can be read: a write of a
    /// small save takes a blink on a PC.
    pub hold_frames: u32,
    /// The fewest frames from one write to the next. A request made sooner waits; one
    /// made while another waits replaces it.
    pub interval_frames: u32,
    /// Whether the game goes on while the card is written (see
    /// [`Autosave::in_background`]).
    pub background: bool,
    pending: Option<(Target, Vec<u8>)>,
    stage: Stage,
    /// Frames since the last write.
    since: u32,
    last: Option<Result<(), SaveError>>,
    writes: u32,
    /// Whether the card's driver has been loaded for writing in the background.
    awake: bool,
}

impl Default for Autosave {
    /// The notice 2 frames ahead and 50 after; a write every 1500 frames (half a
    /// minute at 50 Hz) at most.
    fn default() -> Self {
        Autosave {
            lead_frames: 2,
            hold_frames: 50,
            interval_frames: 1500,
            background: false,
            pending: None,
            stage: Stage::Idle,
            since: u32::MAX,
            last: None,
            writes: 0,
            awake: false,
        }
    }
}

impl Autosave {
    /// An autosave with its own timing, in frames; see the fields of the same names.
    pub fn new(lead_frames: u32, hold_frames: u32, interval_frames: u32) -> Autosave {
        Autosave {
            lead_frames,
            hold_frames,
            interval_frames,
            ..Default::default()
        }
    }

    /// The save is written while the game goes on, instead of the game standing still for
    /// it: on a memory card the smallest save takes some forty frames. The notice stays
    /// on screen until the card is done, and [`Autosave::hold_frames`] more. The files
    /// and their order are the same.
    ///
    /// ```ignore
    /// app.insert_resource(Autosave::default().in_background())
    /// ```
    pub fn in_background(mut self) -> Autosave {
        self.background = true;
        self
    }

    /// Asks for `data` to be stored under `name` (as [`Saves::store`] would) when the
    /// next write is due.
    pub fn request(&mut self, name: &str, data: Vec<u8>) {
        self.pending = Some((Target::Name(name.into()), data));
    }

    /// Asks for `data` to be stored in a slot (as [`Saves::store_slot`] would) when
    /// the next write is due.
    pub fn request_slot(&mut self, slot: u8, summary: &str, stamp: u32, data: Vec<u8>) {
        let summary = summary.into();
        self.pending = Some((
            Target::Slot {
                slot,
                summary,
                stamp,
            },
            data,
        ));
    }

    /// Whether the notice belongs on screen in this frame: shortly before, during and
    /// shortly after a write. A [`SaveNotice`] follows this by itself.
    pub fn showing(&self) -> bool {
        !matches!(self.stage, Stage::Idle)
    }

    /// Whether a request is waiting to be written.
    pub fn pending(&self) -> bool {
        self.pending.is_some()
    }

    /// How the last write went; `None` before the first.
    pub fn last(&self) -> Option<Result<(), SaveError>> {
        self.last
    }

    /// How many writes have been tried so far.
    pub fn writes(&self) -> u32 {
        self.writes
    }
}

/// Sent when an autosave has been written, or could not be.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Autosaved(pub Result<(), SaveError>);

/// Put this beside a [`Text`]: the text is these words while [`Autosave::showing`],
/// and empty otherwise. Style and place the `Text` as you like.
///
/// A console game says here that the memory card must stay in: "SAVING - DO NOT REMOVE
/// THE MEMORY CARD".
#[derive(Component)]
pub struct SaveNotice {
    /// The words the text shows while a save is being written.
    pub words: String,
    /// Whether the text holds the words now.
    shown: bool,
}

impl SaveNotice {
    /// A notice with these words, not shown yet.
    pub fn new(words: impl Into<String>) -> SaveNotice {
        SaveNotice {
            words: words.into(),
            shown: false,
        }
    }
}

/// Moves the autosave along by one frame. Runs after the game's `Update`, before the
/// frame is drawn.
fn run(
    mut autosave: ResMut<Autosave>,
    mut saves: Option<ResMut<Saves>>,
    mut done: MessageWriter<Autosaved>,
) {
    let autosave = autosave.bypass_change_detection();
    if autosave.background
        && !autosave.awake
        && let Some(saves) = &saves
    {
        // Wakes the card's driver while the game is still starting.
        autosave.awake = true;
        let _ = saves.free_space();
    }
    autosave.since = autosave.since.saturating_add(1);
    match autosave.stage {
        Stage::Idle => {
            if autosave.pending.is_some() && autosave.since >= autosave.interval_frames {
                // The notice is drawn at the end of this frame for the first time.
                autosave.stage = Stage::Lead(1);
            }
            return;
        }
        Stage::Lead(drawn) if drawn < autosave.lead_frames => {
            autosave.stage = Stage::Lead(drawn + 1);
            return;
        }
        Stage::Hold(left) => {
            autosave.stage = if left > 1 {
                Stage::Hold(left - 1)
            } else {
                Stage::Idle
            };
            return;
        }
        Stage::Lead(_) | Stage::Writing(_) => {}
    }
    // The frame on screen says what is happening: now the card may be written.
    let result = 'written: {
        // No `Saves` resource: nowhere to write to.
        let Some(saves) = &mut saves else {
            break 'written Err(SaveError::NoCard);
        };
        let saves = saves.bypass_change_detection();
        let id = match autosave.stage {
            Stage::Writing(id) => id,
            _ => {
                let (name, data) = match autosave.pending.take() {
                    Some((Target::Name(name), data)) => (name, data),
                    Some((
                        Target::Slot {
                            slot,
                            summary,
                            stamp,
                        },
                        data,
                    )) => (slot_name(slot), slot_file(&summary, stamp, &data)),
                    None => break 'written Err(SaveError::NoCard),
                };
                match saves.begin(&name, data, false) {
                    Ok(id) => id,
                    Err(error) => break 'written Err(error),
                }
            }
        };
        if autosave.background {
            saves.go_on();
        } else {
            // The game stands still for it.
            saves.finish();
        }
        match saves.ended(id) {
            Some(result) => result,
            None => {
                autosave.stage = Stage::Writing(id);
                return;
            }
        }
    };
    autosave.last = Some(result);
    autosave.writes += 1;
    autosave.since = 0;
    autosave.stage = match autosave.hold_frames {
        0 => Stage::Idle,
        frames => Stage::Hold(frames),
    };
    done.write(Autosaved(result));
}

/// Puts the words into every [`SaveNotice`]'s text when the notice comes on, and takes
/// them out when it goes off. Touches nothing in between.
fn show_notice(autosave: Res<Autosave>, mut notices: Query<(&mut SaveNotice, &mut Text)>) {
    let showing = autosave.showing();
    for (mut notice, mut text) in &mut notices {
        if notice.shown != showing || (showing && text.text.is_empty()) {
            notice.shown = showing;
            text.text.clear();
            if showing {
                text.text.push_str(&notice.words);
            }
        }
    }
}

/// Keeps a resource of settings (volumes, an inverted camera, vibration) in a save of
/// its own, apart from the player's progress.
///
/// `T` is a resource that is [`SaveData`] and has a `Default`. The plugin reads it from
/// the save `name` before `Startup` (the defaults stay if there is none, or it is
/// damaged), and stores it again after it has changed and then stayed the same for
/// [`SettingsPlugin::settle_frames`]: a slider moved ten steps is one write, not ten.
/// [`SettingsFile`] says how reading and writing went.
///
/// Insert [`Saves`] before the app runs.
pub struct SettingsPlugin<T> {
    name: &'static str,
    /// Frames the settings must stay unchanged before they are written. 25 by default.
    pub settle_frames: u32,
    background: Option<InBackground>,
    marker: PhantomData<fn() -> T>,
}

impl<T> SettingsPlugin<T> {
    /// `name` is the save's name in the game's folder (`"settings"`).
    pub fn new(name: &'static str) -> Self {
        SettingsPlugin {
            name,
            settle_frames: 25,
            background: None,
            marker: PhantomData,
        }
    }

    /// The settings are written while the game goes on, instead of the game standing
    /// still for them: on a memory card a write takes some forty frames.
    /// [`SettingsFile::pending`] stays true until the card is done.
    ///
    /// ```ignore
    /// app.add_plugins(SettingsPlugin::<Settings>::new("settings").in_background())
    /// ```
    pub fn in_background(mut self) -> Self {
        self.background = Some(write_settings_on);
        self
    }
}

/// Writes settings while the game goes on. With bytes it begins a write, without it goes
/// on with the one that has the id. The result, once there is one; the id is set while
/// there is not. A pointer to it is kept, so that only a game with
/// [`SettingsPlugin::in_background`] has the code.
type InBackground =
    fn(&mut Saves, &str, Option<Vec<u8>>, &mut Option<u32>) -> Option<Result<(), SaveError>>;

fn write_settings_on(
    saves: &mut Saves,
    name: &str,
    bytes: Option<Vec<u8>>,
    writing: &mut Option<u32>,
) -> Option<Result<(), SaveError>> {
    if let Some(bytes) = bytes {
        match saves.begin(name, bytes, false) {
            Ok(id) => *writing = Some(id),
            Err(error) => return Some(Err(error)),
        }
    }
    saves.go_on();
    // (Where a write takes no time it is done already.)
    let result = saves.ended((*writing)?)?;
    *writing = None;
    Some(result)
}

impl<T: Resource<Mutability = Mutable> + SaveData + Default> Plugin for SettingsPlugin<T> {
    #[optimize(size)]
    fn build(&self, app: &mut App) {
        app.init_resource::<T>()
            .insert_resource(SettingsFile::<T> {
                name: self.name,
                settle_frames: self.settle_frames,
                loaded: None,
                stored: None,
                on_card: Vec::new(),
                quiet: None,
                background: self.background,
                writing: None,
                marker: PhantomData,
            })
            .add_systems(PreStartup, load_settings::<T>)
            .add_systems(PostUpdate, keep_settings::<T>);
    }
}

/// How the settings `T` of a [`SettingsPlugin`] got on with the card.
#[derive(Resource)]
pub struct SettingsFile<T> {
    name: &'static str,
    settle_frames: u32,
    /// How reading at the start went: `Err(NotFound)` on a first run (the defaults are
    /// in use then), `None` before it was tried.
    pub loaded: Option<Result<(), SaveError>>,
    /// How the last write went; `None` if there was none yet.
    pub stored: Option<Result<(), SaveError>>,
    /// The bytes last read or written, to tell a real change from a touch.
    on_card: Vec<u8>,
    /// Frames since the settings last changed, while a write is due.
    quiet: Option<u32>,
    background: Option<InBackground>,
    /// The write under way in the background.
    writing: Option<u32>,
    marker: PhantomData<fn() -> T>,
}

impl<T> SettingsFile<T> {
    /// Whether a change is waiting to be written, or being written in the background.
    /// Show your notice while this is true: the write comes at the end of it.
    pub fn pending(&self) -> bool {
        self.quiet.is_some() || self.writing.is_some()
    }
}

fn load_settings<T: Resource<Mutability = Mutable> + SaveData + Default>(
    mut settings: ResMut<T>,
    mut file: ResMut<SettingsFile<T>>,
    saves: Option<Res<Saves>>,
) {
    let loaded = match saves {
        Some(saves) => saves.load_data::<T>(file.name),
        None => Err(SaveError::NoCard),
    };
    file.loaded = Some(loaded.as_ref().map(|_| ()).map_err(|error| *error));
    if let Ok(loaded) = loaded {
        *settings = loaded;
    }
    file.on_card = settings.to_bytes();
}

fn keep_settings<T: Resource<Mutability = Mutable> + SaveData + Default>(
    settings: Res<T>,
    mut file: ResMut<SettingsFile<T>>,
    mut saves: Option<ResMut<Saves>>,
) {
    let mut writing = file.writing;
    if let (Some(write_on), Some(_), Some(saves)) = (file.background, writing, &mut saves) {
        let saves = saves.bypass_change_detection();
        if let Some(result) = write_on(saves, file.name, None, &mut writing) {
            file.writing = None;
            file.stored = Some(result);
        }
    }
    if settings.is_changed() {
        // Something wrote to the settings. Only different values are worth a write.
        let differs = settings.to_bytes() != file.on_card;
        file.bypass_change_detection().quiet = differs.then_some(0);
        return;
    }
    let Some(quiet) = file.quiet else { return };
    if quiet + 1 < file.settle_frames {
        file.bypass_change_detection().quiet = Some(quiet + 1);
        return;
    }
    // One write at a time: the next begins when the last one is on the card.
    if file.writing.is_some() {
        return;
    }
    let bytes = settings.to_bytes();
    let stored = match (saves, file.background) {
        (Some(mut saves), Some(write_on)) => {
            let result = write_on(&mut saves, file.name, Some(bytes.clone()), &mut writing);
            file.writing = writing;
            result
        }
        (Some(mut saves), None) => Some(saves.store(file.name, &bytes)),
        (None, _) => Some(Err(SaveError::NoCard)),
    };
    file.quiet = None;
    if stored.is_some() {
        file.stored = stored;
    }
    file.on_card = bytes;
}
