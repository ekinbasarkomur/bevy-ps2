//! The game plays itself, and checks itself.
//!
//! When no controller is found on the title screen (which is so in the test runners:
//! `./x pc|web gleamway --test`; on a console, take the controller out of port 1), a
//! [`Recording`] is played in place of the controller. The game cannot tell: the script
//! works the menus, walks, jumps and pauses through the same buttons a player has, from
//! the title to the end and round again from the save. [`watch`] and [`checks`] look on
//! and report when the recording is over.
//!
//! In the PC's window and on the web page, where the keyboard always counts as a
//! controller, the game is the player's from the first frame, with no wait. A player who
//! asked for the game to play by itself (F1 in the window, "Play by itself" on the page)
//! gets the script after the same wait, keyboard or not.
//!
//! While the script holds the controller the clock goes one PAL frame a frame
//! (`TimeUpdateStrategy::ManualDuration`, as in `examples/tiles`), so that the same
//! buttons give the same walk on a console as on a PC. A player gets the real clock.

use alloc::{format, string::String, vec::Vec};
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Audio, Autosave, Autosaved, Bar, Controllers, Display, Fade, FollowCamera, FrameStats, Levels,
    Menu, MenuChosen, Meshes, NineSlice, Port, Recording, SafeArea, SaveData, SaveNotice, Saves,
    Scenes, SettingsFile, Slot, Text, TextBox, TextStyle,
};
use bevy_state::prelude::*;
use bevy_time::TimeUpdateStrategy;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

use crate::world::{
    self, CAMERA_DISTANCE, CAMERA_HEIGHT, GLINTS, Gate, HUM_RANGE, HudBar, HudCount, HudPanel,
    HudPlace, PAD_AT, Player, SPEED, WALL_Z,
};
use crate::{CURTAIN, Progress, Run, Screen, Settings, listed};

/// Frames the title waits for a controller before the script takes over.
const ATTRACT: u32 = 50;
/// Metres the character walks in one frame of the script's clock.
const STRIDE: f32 = SPEED * 0.02;
/// A frame's work must fit a PAL frame: microseconds.
const BUDGET: u32 = 20_000;

/// Who holds the controller.
#[derive(Resource, Default)]
pub struct Demo {
    waited: u32,
    decided: bool,
    /// The script is playing, or has played.
    running: bool,
    /// Frames since the script ended.
    over: u32,
    reported: bool,
}

/// The script: a recording being put together, and where the character will be.
struct Script {
    recording: Recording,
    at: Vec2,
}

impl Script {
    fn then(&mut self, step: impl FnOnce(Recording) -> Recording) -> &mut Self {
        self.recording = step(core::mem::take(&mut self.recording));
        self
    }

    fn wait(&mut self, frames: u32) -> &mut Self {
        self.then(|recording| recording.wait(frames))
    }

    /// A short press, and time for the game to answer.
    fn tap(&mut self, button: GamepadButton) -> &mut Self {
        self.then(|recording| recording.hold(button, 1).wait(3))
    }

    fn taps(&mut self, button: GamepadButton, times: u32) -> &mut Self {
        for _ in 0..times {
            self.tap(button);
        }
        self
    }

    /// The stick that walks towards (x, z), and the frames it takes. The camera stands
    /// to the south (+z), so up on the stick is north.
    fn towards(&self, x: f32, z: f32) -> (Vec2, u32) {
        let way = Vec2::new(x, z) - self.at;
        let frames = bevy_math::ops::round(way.length() / STRIDE) as u32;
        let stick = way.normalize_or_zero();
        (Vec2::new(stick.x, -stick.y), frames)
    }

    /// Walks `frames` with the stick held, and notes where that leads: a stick has 127
    /// steps each way, so it does not point exactly where it was asked to.
    fn hold_stick(&mut self, stick: Vec2, jump: bool, frames: u32) -> &mut Self {
        if frames == 0 {
            return self;
        }
        let buttons: &[GamepadButton] = if jump { &[GamepadButton::South] } else { &[] };
        let step = |v: f32| bevy_math::ops::round(v * 127.0) / 127.0;
        let as_read = Vec2::new(step(stick.x), step(stick.y));
        self.at += Vec2::new(as_read.x, -as_read.y) * STRIDE * frames as f32;
        self.then(|recording| recording.state(stick, Vec2::ZERO, buttons, frames))
    }

    fn walk_to(&mut self, x: f32, z: f32) -> &mut Self {
        let (stick, frames) = self.towards(x, z);
        self.hold_stick(stick, false, frames).wait(4)
    }

    /// Walks `run_up` metres towards (x, z), jumps, and keeps the stick there until the
    /// character is over the place; then stands for a moment.
    fn hop_to(&mut self, x: f32, z: f32, run_up: f32) -> &mut Self {
        let (stick, _) = self.towards(x, z);
        let first = bevy_math::ops::round(run_up / STRIDE) as u32;
        self.hold_stick(stick, false, first);
        let (stick, frames) = self.towards(x, z);
        self.hold_stick(stick, true, 1)
            .hold_stick(stick, false, frames.saturating_sub(1))
            .wait(16)
    }
}

/// The whole game, as presses of a controller.
fn script() -> Recording {
    use GamepadButton::{DPadDown, DPadLeft, DPadRight, North, South, Start};
    let mut script = Script {
        recording: Recording::new(),
        at: Vec2::ZERO,
    };
    // The title: down to OPTIONS. Every slider up to its top (wherever an earlier run
    // left it), and back.
    // (A slider moves two at a press: five presses from one end to the other.)
    script.wait(10).taps(DPadDown, 2).tap(South);
    script.taps(DPadRight, 5).tap(DPadDown);
    script.taps(DPadRight, 5).tap(DPadDown);
    script.taps(DPadRight, 5).tap(North).wait(8);
    // NEW GAME: the fade, the loading screen, and the story in two pages (a press shows
    // the rest of a page, another turns it).
    script.tap(South).wait(50).taps(South, 4).wait(6);

    // The hamlet: the five glints. The fourth opens the gate, and the fifth lies
    // before it.
    script.at = Vec2::new(0.0, 8.0);
    for glint in GLINTS {
        script.walk_to(glint.x, glint.z);
    }
    // Through the gate (it stops nothing from the moment it begins to sink) and onto
    // the plate. Then the fade, the loading screen, and the autosave's notice.
    script.walk_to(PAD_AT.x, PAD_AT.z).wait(90);

    // The pond. Pause and resume; pause again, and into the options.
    script.at = Vec2::new(0.0, 0.8);
    script.tap(Start).wait(6).tap(South).wait(10);
    script.tap(Start).tap(DPadDown).tap(South);
    // MUSIC down to nothing: then only what else plays is heard.
    script.taps(DPadLeft, 5).wait(30);
    // EFFECTS one step down and up again: each change plays a note in that group.
    script
        .tap(DPadDown)
        .tap(DPadLeft)
        .wait(10)
        .tap(DPadRight)
        .wait(10);
    // VOICE down to nothing (its note plays, and is not heard) and up again.
    script.tap(DPadDown).taps(DPadLeft, 5).wait(12);
    script.taps(DPadRight, 5).wait(12);
    // Back to the pause menu, and resume. The settings are stored while it waits.
    script.tap(North).tap(South).wait(34);
    // Over the stepping stones to the isle, towards the hum, and up to the beacon.
    script.walk_to(0.0, -1.4);
    script.hop_to(0.0, -4.6, 0.0);
    script.hop_to(1.8, -8.0, 0.5);
    script.hop_to(-0.8, -11.2, 0.6);
    script.hop_to(1.2, -14.6, 0.3);
    script.hop_to(0.0, -18.2, 0.4);
    script.walk_to(0.0, -20.2).wait(10);
    // The end: one page. Then the fade back to the title.
    script.taps(South, 2).wait(50);

    // CONTINUE: the save leads straight back to the pond.
    script.tap(DPadDown).tap(South).wait(55);
    // Pause, and TITLE.
    script.tap(Start).taps(DPadDown, 2).tap(South).wait(45);
    // The options once more: the music back up, for the next run. Then long enough for the
    // settings to settle (25 frames) and for a memory card to be written beside the game.
    script.taps(DPadDown, 2).tap(South);
    script.taps(DPadRight, 5).tap(North).wait(200);
    core::mem::take(&mut script.recording)
}

/// On the title screen: decides, once, who holds the controller.
pub fn attract(
    mut demo: ResMut<Demo>,
    gamepads: Query<(), With<Gamepad>>,
    mut controllers: ResMut<Controllers>,
    mut clock: ResMut<TimeUpdateStrategy>,
) {
    if demo.decided {
        return;
    }
    demo.waited += 1;
    let asked = bevy_ps2::self_play_asked();
    if !bevy_ps2::self_play() || (!gamepads.is_empty() && !asked) {
        // A player: the real clock from here on.
        demo.decided = true;
        *clock = TimeUpdateStrategy::Automatic;
        println!("a controller is plugged in: the game is yours");
    } else if demo.waited >= ATTRACT {
        demo.decided = true;
        demo.running = true;
        let script = script();
        let why = if asked { "asked" } else { "no controller" };
        println!("{why}: the game plays itself, {} frames", script.frames());
        controllers.play(Port::ONE, script);
    }
}

/// Work per frame on one kind of screen.
#[derive(Default, Clone, Copy)]
struct Phase {
    frames: u32,
    micros: u64,
    worst: u32,
}

/// What a store of the settings left on the card: the resource then, and what reading
/// the save back gave.
type Stored = (Settings, Option<Settings>);

/// Everything the checks look at, noted while the script plays.
#[derive(Resource, Default)]
pub struct Probe {
    /// The screens, in the order they came: a letter each.
    trail: String,
    /// Every choice made in a menu: the screen's letter and the item's place.
    choices: String,
    title_focus: Vec<usize>,
    /// Settings after the first visit to the options.
    first_options: Option<Settings>,
    stores: Vec<Stored>,
    was_pending: bool,
    loaded_at_start: Option<bool>,

    /// The loudest sample while only the title's music played.
    title_music: i16,
    /// With the music control at nothing, in the options: the loudest sample while no
    /// voice played, how many such frames there were, and whether the music went on.
    muted: i16,
    muted_frames: u32,
    music_went_on: bool,
    /// The note of the effects slider, the note of the voice slider with its control
    /// at nothing (and whether a voice was busy then), and with it up again.
    effects_note: i16,
    voice_muted: i16,
    voice_muted_busy: bool,
    voice_was_muted: bool,
    voice_note: i16,
    /// The beacon's hum by distance: the loudest sample while nothing else played, for
    /// each quarter of its range and beyond it.
    hum: [i16; 5],
    hum_frames: [u32; 5],
    /// The stone of the hamlet, where the music plays too: the fewest voices busy
    /// while the character was out of its range, and while it was in range.
    stone_voices: (Option<usize>, Option<usize>),

    /// The gate: how far a ray from before it reaches while it is shut, and once open.
    ray_shut: Option<f32>,
    ray_open: Option<Option<f32>>,
    /// On leaving the hamlet: glints, the HUD's words, the bar, the gate's height,
    /// where the character was.
    hamlet: Option<(u32, String, f32, f32, f32)>,
    pond_glints: u32,
    /// The camera: frames looked at, frames in which a wall was in the way of where it
    /// wanted to be, frames in which something was between it and the character.
    camera_frames: u32,
    camera_held_back: u32,
    camera_blocked: u32,
    gate_camera_frames: u32,

    /// Free video memory, meshes and scenes: on each arrival in a level, and on the
    /// title screen.
    arrivals: Vec<(usize, u32, usize, usize)>,
    titles: Vec<(u32, usize, usize)>,
    here: u32,
    loading_frames: Vec<u32>,
    bar_steps: Vec<u32>,
    bar: f32,
    /// Fades: how many covered the screen, and how many of those showed nothing but
    /// the curtain in the corners.
    covered: u32,
    covered_clean: u32,
    was_covered: bool,
    hud_safe: Option<bool>,
    story_pages: usize,

    /// The autosave: its result, what the slot then held, and what the notice said.
    autosaved: Option<bool>,
    slot: Option<(String, u32, Option<Progress>)>,
    expected: Option<Progress>,
    notice_shown: u32,
    notice_before_write: bool,
    /// The run that began from the save: its level and the glints it carried.
    continued: Option<(usize, u32)>,

    last_busy: usize,
    phases: [Phase; 5],
    last_screen: Option<(Screen, usize)>,
}

const PHASES: [&str; 5] = ["menus", "loading", "text box", "hamlet", "pond"];

fn letter(screen: Screen) -> char {
    match screen {
        Screen::Title => 'T',
        Screen::Options => 'O',
        Screen::Loading => 'L',
        Screen::Talk => 'K',
        Screen::Game => 'G',
        Screen::Paused => 'P',
        Screen::Ending => 'E',
    }
}

/// Notes what the game did this frame. Runs after the game's systems.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn watch(
    demo: Res<Demo>,
    mut probe: ResMut<Probe>,
    state: Res<State<Screen>>,
    run: Res<Run>,
    (display, meshes, scenes, levels): (Res<Display>, Res<Meshes>, Res<Scenes>, Res<Levels>),
    (saves, settings, file, autosave, safe): (
        Res<Saves>,
        Res<Settings>,
        Res<SettingsFile<Settings>>,
        Res<Autosave>,
        Res<SafeArea>,
    ),
    mut chosen: MessageReader<MenuChosen>,
    mut autosaved: MessageReader<Autosaved>,
    menus: Query<&Menu>,
    boxes: Query<&TextBox>,
    notices: Query<&Text, With<SaveNotice>>,
    (players, gates, panels, counts, bars, place_names): (
        Query<&Transform, With<Player>>,
        Query<&Transform, With<Gate>>,
        Query<(&GlobalTransform, &NineSlice), With<HudPanel>>,
        Query<(&GlobalTransform, &Text), With<HudCount>>,
        Query<&Bar, With<HudBar>>,
        Query<(&GlobalTransform, &Text), With<HudPlace>>,
    ),
) {
    if !demo.running {
        chosen.clear();
        autosaved.clear();
        return;
    }
    let probe = &mut *probe;
    let screen = *state.get();
    if probe.loaded_at_start.is_none() {
        // How reading the settings went before `Startup`: read, or not there yet.
        probe.loaded_at_start = Some(file.loaded.is_some());
    }
    if !probe.trail.ends_with(letter(screen)) {
        // Leaving the options for the first time: every slider is at its top.
        if probe.trail == "TO" {
            probe.first_options = Some(*settings);
        }
        probe.trail.push(letter(screen));
        probe.here = 0;
    }
    probe.here += 1;
    for message in chosen.read() {
        probe
            .choices
            .push_str(&format!("{}{} ", letter(screen), message.index));
    }
    if screen == Screen::Title
        && let Some(menu) = menus.iter().next()
        && probe.title_focus.last() != Some(&menu.focus)
    {
        probe.title_focus.push(menu.focus);
    }
    if let Some(story) = boxes.iter().next()
        && screen == Screen::Talk
    {
        probe.story_pages = story.pages();
    }

    // The settings: each time a change has been written, read the save back.
    if probe.was_pending && !file.pending() {
        probe
            .stores
            .push((*settings, saves.load_data::<Settings>("settings").ok()));
    }
    probe.was_pending = file.pending();

    // Memory: a few frames into a level, and on the title screen.
    let figures = (display.free_texture_kb(), meshes.len(), scenes.len());
    if screen == Screen::Game && probe.here == 10 && !probe.trail.ends_with("PG") {
        probe
            .arrivals
            .push((run.level, figures.0, figures.1, figures.2));
        if probe.arrivals.len() == 3 {
            probe.continued = Some((run.level, run.carried));
        }
    }
    if screen == Screen::Title && probe.here == 10 && !probe.trail.ends_with("OT") {
        probe.titles.push(figures);
    }
    if screen == Screen::Loading {
        if probe.here == 1 {
            probe.loading_frames.push(0);
            probe.bar_steps.push(0);
            probe.bar = -1.0;
        }
        if let (Some(done), Some(frames), Some(steps)) = (
            levels.progress(),
            probe.loading_frames.last_mut(),
            probe.bar_steps.last_mut(),
        ) {
            *frames += 1;
            if done > probe.bar {
                *steps += 1;
                probe.bar = done;
            }
        }
    }

    // The gate: a ray from the glint before it northwards, against the game's collision.
    if let Some(works) = run.works.and_then(|works| scenes.collision(works)) {
        let hit = works
            .ray(GLINTS[4].with_y(1.0), Vec3::NEG_Z, 6.0)
            .map(|hit| hit.distance);
        if !run.gate_open && probe.ray_shut.is_none() {
            probe.ray_shut = hit;
        }
        if run.gate_open && probe.ray_open.is_none() {
            probe.ray_open = Some(hit);
        }
    }
    if run.leaving && run.level == 0 && probe.hamlet.is_none() {
        probe.hamlet = Some((
            run.glints,
            counts
                .iter()
                .next()
                .map(|(_, text)| text.text.clone())
                .unwrap_or_default(),
            bars.iter().next().map_or(-1.0, |bar| bar.value),
            gates.iter().next().map_or(0.0, |at| at.translation.y),
            players.iter().next().map_or(0.0, |at| at.translation.z),
        ));
    }
    if run.level == 1 && probe.arrivals.len() == 2 {
        probe.pond_glints = probe.pond_glints.max(run.glints);
    }

    // The HUD, once it has been placed: every part inside the safe area.
    if screen == Screen::Game && probe.here == 20 && probe.hud_safe.is_none() {
        let half = Vec2::new(
            display.screen.width as f32 / 2.0 - safe.x,
            display.screen.height as f32 / 2.0 - safe.y,
        );
        let inside = |middle: Vec3, size: Vec2| {
            let (low, high) = (
                middle.truncate() - size / 2.0,
                middle.truncate() + size / 2.0,
            );
            low.x >= -half.x && low.y >= -half.y && high.x <= half.x && high.y <= half.y
        };
        let words = |at: &GlobalTransform, text: &Text| {
            let (wide, tall) = display.measure_text(&text.text, text.scale, &TextStyle::default());
            inside(at.translation(), Vec2::new(wide as f32, tall as f32))
        };
        let panel = panels
            .iter()
            .next()
            .is_some_and(|(at, panel)| inside(at.translation(), panel.size));
        let count = counts
            .iter()
            .next()
            .is_some_and(|(at, text)| words(at, text));
        let place = place_names
            .iter()
            .next()
            .is_some_and(|(at, text)| words(at, text));
        // ... and in the corners they were asked for.
        let cornered = panels.iter().next().is_some_and(|(at, panel)| {
            (at.translation().x - panel.size.x / 2.0 + half.x).abs() < 1.0
                && (at.translation().y + panel.size.y / 2.0 - half.y).abs() < 1.0
        });
        probe.hud_safe = Some(panel && count && place && cornered);
    }

    // The autosave: the notice is on before the write, and the slot holds the progress.
    let noticed = notices.iter().any(|text| !text.text.is_empty());
    if noticed {
        probe.notice_shown += 1;
    }
    if run.save_due {
        probe.expected = Some(Progress {
            level: 1,
            glints: run.carried as u16,
            seconds: run.seconds,
        });
    }
    for Autosaved(result) in autosaved.read() {
        probe.autosaved = Some(result.is_ok());
        // The notice has been drawn at least once by the frame of the write.
        probe.notice_before_write = probe.notice_shown >= 1 && autosave.showing();
        if let Slot::Used(info) = saves.slot(0) {
            let progress = saves
                .load_slot(0)
                .and_then(|bytes| Progress::from_bytes(&bytes))
                .ok();
            probe.slot = Some((info.summary, info.stamp, progress));
        }
    }
}

/// Listens to and looks at the frame that was just shown, and reports once the script
/// is over. Runs first in a frame.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn checks(
    mut demo: ResMut<Demo>,
    mut probe: ResMut<Probe>,
    state: Res<State<Screen>>,
    run: Res<Run>,
    (stats, display, audio, fade): (Res<FrameStats>, Res<Display>, Res<Audio>, Res<Fade>),
    (scenes, levels, settings, saves, autosave): (
        Res<Scenes>,
        Res<Levels>,
        Res<Settings>,
        Res<Saves>,
        Res<Autosave>,
    ),
    controllers: Res<Controllers>,
    mut clock: ResMut<TimeUpdateStrategy>,
    players: Query<&Transform, With<Player>>,
    cameras: Query<(&Transform, &FollowCamera)>,
    in_use: Query<&bevy_ps2::CameraPriority, With<world::GateCamera>>,
    notices: Query<&Text, With<SaveNotice>>,
) {
    let probe = &mut *probe;
    let screen = *state.get();
    let peak = audio.peak();
    if !demo.decided {
        // Nothing has been pressed yet: the music is all there is to hear.
        probe.title_music = probe.title_music.max(peak);
    }
    if !demo.running || demo.reported {
        return;
    }

    // What a frame costs, by the kind of screen it was spent on.
    if let Some((screen, level)) = probe.last_screen {
        let phase = &mut probe.phases[match screen {
            Screen::Loading => 1,
            Screen::Talk | Screen::Ending => 2,
            Screen::Game => 3 + level.min(1),
            _ => 0,
        }];
        phase.frames += 1;
        phase.micros += stats.work_micros as u64;
        phase.worst = phase.worst.max(stats.work_micros);
    }
    probe.last_screen = Some((screen, run.level));

    // Sound, in the options opened from the pause menu, with the music control at
    // nothing: what is heard is what the other two groups play.
    // (The mix heard now is the last frame's: a voice counts as busy for it if it was
    // busy then, so only frames with the same voices before and after are listened to.)
    let busy = audio.playing();
    let steady = busy == probe.last_busy;
    probe.last_busy = busy;
    if settings.music == 0 && matches!(screen, Screen::Options | Screen::Paused) {
        if busy == 0 && steady {
            probe.muted = probe.muted.max(peak);
            probe.muted_frames += 1;
            probe.music_went_on |= audio.music_seconds().is_some();
        }
        if settings.effects == 8 {
            probe.effects_note = probe.effects_note.max(peak);
        }
        if settings.voice == 0 {
            probe.voice_was_muted = true;
            probe.voice_muted = probe.voice_muted.max(peak);
            probe.voice_muted_busy |= busy > 0;
        } else if probe.voice_was_muted && settings.effects == 10 {
            probe.voice_note = probe.voice_note.max(peak);
        }
    }
    // The beacon's hum, while the music is silent and no other sound plays: by how far
    // the character is from it.
    if let (Screen::Game, 1, 0, Ok(player), Some(level)) = (
        screen,
        run.level,
        settings.music,
        players.single(),
        levels.scene(),
    ) && let Some(goal) = scenes.marker(level, "Goal")
    {
        // In range the beacon holds a voice, so one busy voice is the beacon alone;
        // out of range it holds none.
        let away = player.translation.distance(goal.translation);
        let quarter = ((away / (HUM_RANGE / 4.0)) as usize).min(4);
        // (Not right at the edge of the range, where the voice is just being taken or
        // given back.)
        let at_the_edge = (away - HUM_RANGE).abs() < 0.5;
        if steady && !at_the_edge && busy == if quarter < 4 { 1 } else { 0 } {
            probe.hum[quarter] = probe.hum[quarter].max(peak);
            probe.hum_frames[quarter] += 1;
        }
    }
    if let (Screen::Game, 0, Ok(player)) = (screen, run.level, players.single()) {
        // The stone of the hamlet: in range it always holds a voice; out of range
        // there are frames in which no voice is busy at all.
        let away = player.translation.distance(world::STONE_AT);
        let least = |so_far: Option<usize>| Some(so_far.map_or(busy, |least| least.min(busy)));
        if away > HUM_RANGE + 1.0 {
            probe.stone_voices.0 = least(probe.stone_voices.0);
        } else if away < HUM_RANGE - 1.0 {
            probe.stone_voices.1 = least(probe.stone_voices.1);
        }
    }

    // The camera: nothing of the level between the character's head and it, in any
    // frame of play. (How often a wall held it back shows that this was not for free.)
    if let (Screen::Game, Ok(player), Some((eye, follow)), Some(collision)) = (
        screen,
        players.single(),
        cameras.single().ok(),
        levels.scene().and_then(|level| scenes.collision(level)),
    ) && probe.here > 1
    {
        let head = player.translation + Vec3::Y * follow.look_height;
        probe.camera_frames += 1;
        if collision.segment(head, eye.translation).is_some() {
            probe.camera_blocked += 1;
        }
        let wanted = player.translation + Vec3::new(0.0, CAMERA_HEIGHT, CAMERA_DISTANCE);
        if collision.segment(head, wanted).is_some() {
            probe.camera_held_back += 1;
        }
        if in_use.iter().any(|priority| priority.0 > 1) {
            probe.gate_camera_frames += 1;
        }
    }

    // A fade that covers the screen: the corners show the curtain and nothing else.
    if fade.covered() && !probe.was_covered {
        probe.covered += 1;
        let (right, bottom) = (display.screen.width - 5, display.screen.height - 5);
        let curtain = CURTAIN.pixel() & 0xFF_FFFF;
        // (Only the two rows the corners are in: reading the whole picture back takes the
        // console 15 ms, and this frame is timed like any other.)
        if [4, bottom].iter().all(|&y| {
            let row = Snapshot::row(&display.screen, y);
            [4, right]
                .iter()
                .all(|&x| row[x as usize] & 0xFF_FFFF == curtain)
        }) {
            probe.covered_clean += 1;
        }
    }
    probe.was_covered = fade.covered();

    // The script is over: give it a moment, then say how it went.
    if controllers.playing(Port::ONE) {
        return;
    }
    demo.over += 1;
    if demo.over < 5 {
        return;
    }
    demo.reported = true;
    // From here on the clock is the real one again, for whoever plugs a controller in.
    *clock = TimeUpdateStrategy::Automatic;

    println!("screens {}; choices {}", probe.trail, probe.choices);
    println!(
        "title focus {}; story pages {}",
        listed(&probe.title_focus),
        probe.story_pages
    );
    println!(
        "hamlet on leaving {:?}; pond glints {}; gate ray shut {:?}, open {:?}",
        probe.hamlet, probe.pond_glints, probe.ray_shut, probe.ray_open
    );
    println!(
        "camera: {} frames, held back by a wall in {}, blocked in {}, at the gate for {}",
        probe.camera_frames, probe.camera_held_back, probe.camera_blocked, probe.gate_camera_frames
    );
    println!(
        "arrivals (level, video KB free, meshes, scenes) {}; titles {}; loading frames {}, bar steps {}",
        listed(&probe.arrivals),
        listed(&probe.titles),
        listed(&probe.loading_frames),
        listed(&probe.bar_steps)
    );
    println!(
        "save: {:?}, slot {:?}, expected {:?}; notice shown for {} frames; continued {:?}",
        probe.autosaved, probe.slot, probe.expected, probe.notice_shown, probe.continued
    );
    println!(
        "settings: at first {:?}, stores {}",
        probe.first_options,
        listed(&probe.stores)
    );
    println!(
        "sound: title music {}, muted {} in {} frames, effects note {}, voice note muted {} and up {}; hum by quarter of its range {} in {} frames; stone voices {:?}",
        probe.title_music,
        probe.muted,
        probe.muted_frames,
        probe.effects_note,
        probe.voice_muted,
        probe.voice_note,
        listed(&probe.hum),
        listed(&probe.hum_frames),
        probe.stone_voices
    );
    for (name, phase) in PHASES.iter().zip(&probe.phases) {
        println!(
            "frame work, {name}: {} frames, {} us on average, {} us at worst",
            phase.frames,
            phase.micros / phase.frames.max(1) as u64,
            phase.worst
        );
    }
    println!(
        "memory: {} KB of heap in use, {} KB at its peak; {} KB of video memory free",
        ps2_rt::heap::used() / 1024,
        ps2_rt::heap::peak() / 1024,
        display.free_texture_kb()
    );

    let mut t = Checks::new();
    // Menus.
    t.check(
        "the screens came in the script's order",
        probe.trail == "TOTLKGLGPGPOPGETLGPTOT",
    );
    t.check(
        "the title menu's focus starts on NEW GAME and goes down to OPTIONS",
        probe.title_focus.starts_with(&[0, 1, 2, 0]),
    );
    t.check(
        "every choice was the item the focus was on",
        probe.choices == "T2 T0 P0 P1 P0 T1 P2 T2 ",
    );
    t.check(
        "the story is two pages in a text box",
        probe.story_pages == 2,
    );
    // The hamlet.
    t.check(
        "five glints are counted, on the HUD and its bar too",
        probe
            .hamlet
            .as_ref()
            .is_some_and(|(glints, words, bar, ..)| {
                *glints == 5 && words == "GLINTS 5/5" && *bar == 1.0
            }),
    );
    t.check(
        "a ray stops at the shut gate",
        probe
            .ray_shut
            .is_some_and(|reach| (reach - 2.85).abs() < 0.01),
    );
    t.check(
        "the same ray goes through once it is open",
        probe.ray_open == Some(None),
    );
    t.check(
        "the gate has sunk, and the character has walked through it",
        probe
            .hamlet
            .as_ref()
            .is_some_and(|&(.., gate, player)| gate < -2.0 && player < WALL_Z - 1.0),
    );
    t.check(
        "the view went over to the camera at the gate, and came back",
        probe.gate_camera_frames > 30 && in_use.iter().all(|priority| priority.0 == 0),
    );
    t.check(
        "the camera is never behind a wall of the level",
        probe.camera_frames > 500 && probe.camera_blocked == 0,
    );
    t.check(
        "... though walls were in its way",
        probe.camera_held_back > 20,
    );
    t.check(
        "the HUD is inside the safe area, in its corners",
        probe.hud_safe == Some(true),
    );
    // Levels.
    t.check(
        "three levels came in behind a loading screen whose bar grew",
        levels.switches() == 3
            && probe.loading_frames.len() == 3
            && probe.loading_frames.iter().all(|&frames| frames >= 5)
            && probe.bar_steps.iter().all(|&steps| steps >= 4),
    );
    t.check(
        "the pond takes the same video memory, meshes and scenes on the second visit",
        probe.arrivals.len() == 3
            && probe.arrivals[1] == probe.arrivals[2]
            && probe.arrivals[0].1 != probe.arrivals[1].1,
    );
    // (The first title has more video memory free than any later one: the depth
    // buffer is taken when the first 3D camera is spawned, and kept.)
    t.check(
        "back on the title, the levels' video memory and meshes have been given back",
        probe.titles.len() == 3
            && probe.titles[1] == probe.titles[2]
            && probe.titles[1].0 > probe.arrivals[0].1
            && probe.titles[1].0 >= probe.arrivals[1].1
            && (probe.titles[1].1, probe.titles[1].2) == (probe.titles[0].1, probe.titles[0].2)
            && levels.scene().is_none(),
    );
    t.check(
        "every fade covered the whole screen",
        probe.covered == 5 && probe.covered_clean == 5,
    );
    // The save.
    t.check(
        "the autosave was written, with its notice on screen first",
        probe.autosaved == Some(true)
            && probe.notice_before_write
            && autosave.writes() == 1
            && autosave.last() == Some(Ok(())),
    );
    t.check(
        "the notice stayed for a second and is gone",
        probe.notice_shown >= 50 && notices.iter().all(|text| text.text.is_empty()),
    );
    t.check(
        "the slot reads back with its summary and the progress",
        probe.expected.is_some()
            && probe
                .slot
                .as_ref()
                .is_some_and(|(summary, stamp, progress)| {
                    summary == "THE POND  5 GLINTS"
                        && *progress == probe.expected
                        && Some(*stamp) == probe.expected.map(|progress| progress.seconds as u32)
                }),
    );
    t.check(
        "CONTINUE leads to the pond with the five glints",
        probe.continued == Some((1, 5)) && saves.newest_slot(3) == Some(0),
    );
    // The settings.
    let top = Settings::default();
    let quiet = Settings { music: 0, ..top };
    t.check(
        "the settings were read, or were not there yet, before the game began",
        probe.loaded_at_start == Some(true),
    );
    t.check(
        "the sliders set them",
        probe.first_options == Some(top) && *settings == top,
    );
    t.check(
        "each change was stored once it had settled, and reads back",
        probe.stores.len() >= 2
            && probe.stores[probe.stores.len() - 2..] == [(quiet, Some(quiet)), (top, Some(top))],
    );
    // Sound.
    t.check("the sound output opened", audio.available());
    t.check("the title's music plays", probe.title_music > 2000);
    t.check(
        "with its control at nothing the music is silent, and plays on",
        probe.muted == 0 && probe.muted_frames > 20 && probe.music_went_on,
    );
    t.check(
        "the effects slider's note is in the effects group: it is heard",
        probe.effects_note > 2000,
    );
    t.check(
        "the voice slider's note is in the voice group: silent at nothing, heard above",
        probe.voice_muted == 0 && probe.voice_muted_busy && probe.voice_note > 2000,
    );
    t.check(
        "the beacon is not heard beyond its range, and louder with every quarter nearer",
        probe.hum_frames.iter().all(|&frames| frames > 0)
            && probe.hum[4] == 0
            && probe.hum.windows(2).all(|pair| pair[0] > pair[1]),
    );
    t.check(
        "the stone holds a voice only in earshot",
        probe.stone_voices.0 == Some(0) && probe.stone_voices.1.is_some_and(|least| least >= 1),
    );
    t.check(
        "four of the pond's five glints were taken on the way",
        probe.pond_glints >= 4,
    );
    // Time and memory.
    // What a frame of play costs is the console's to say, and only there is it a check.
    // On a PC and in a browser the picture is drawn by the software model of the
    // graphics chip, whose speed is the machine's and its other work's (and the clock
    // stops just short of one frame): the worst frame is printed beside the budget, to
    // be looked at, and the check is only that every phase was timed.
    let play = [probe.phases[3], probe.phases[4]];
    let enforced = cfg!(target_arch = "mips64");
    let fits = play.iter().all(|phase| phase.worst < BUDGET - 1);
    println!(
        "worst frame of play against {BUDGET} us: {} ({})",
        if fits { "inside" } else { "at or over" },
        if enforced {
            "checked"
        } else {
            "not a check off the console"
        }
    );
    t.check(
        "frames of play were timed (on a console: and the worst fits a PAL frame)",
        play.iter()
            .all(|phase| phase.frames > 250 && phase.worst > 0)
            && (fits || !enforced),
    );
    t.check(
        "the heap stays far inside the console's",
        ps2_rt::heap::peak() < 8 * 1024 * 1024,
    );
    t.report(); // the test runner stops here; the game is on its title screen
}
