//! Gleamway: a whole small game, made of the engine's parts and nothing else.
//!
//! Find the glints in the hamlet. Four of them open the gate in the wall; the plate
//! behind it leads on to the pond, where stepping stones cross to a humming beacon.
//!
//! | | Controller | Keyboard and mouse (web, and the PC's window) |
//! |---|---|---|
//! | Walk | left stick or d-pad | W A S D, or arrow keys |
//! | Jump | ✕ | Space |
//! | Swing the camera | right stick, or L1 and R1 | the mouse, or Q and E |
//! | Pause | START | Enter |
//! | Menus | d-pad, ✕ to choose, △ or ○ to go back | arrows, Space, F or V |
//!
//! How its parts use the engine is told feature by feature in `docs/showcase.md`. In
//! short: this file is the screens (a Bevy state), the menus, the settings and the save;
//! [`world`] is what happens in a level; [`demo`] is the script that plays the whole
//! game when there is no controller, and the checks that watch it. In the PC's window
//! and on the web page the game waits for the player; F1 (or "Play by itself" on the
//! page) starts it again playing by itself.
//!
//! The levels, the character and the props are this project's own, from
//! `examples/scene` and `examples/hopper`. The wall, the gate, the humming stone, the
//! glints of the first level and every sound effect are made in code; the pictures and
//! the two tunes in `assets/` are written by `make-art.py`.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{GamepadAxis, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    Action, Actions, Align, Anchor, Audio, Autosave, AutosavePlugin, Bar, Binding, ClearColor,
    Color, Display, Fade, FadeCovered, Group, Levels, Menu, MenuBack, MenuChanged, MenuChosen,
    MenuItem, NineSlice, Playback, Port, PropertyApp, Ps2Plugin, SaveData, SaveError, SaveNotice,
    SaveReader, SaveWriter, Saves, SettingsPlugin, Slot, Sound, SoundId, Text, TextBox,
    TextBoxFinished, TextStyle, TextureId, UiPlugin, VAlign, Volumes,
};
use bevy_state::prelude::*;
use bevy_time::{Time, TimeUpdateStrategy, Virtual};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_rt::println;

mod demo;
mod world;

ps2_rt::entry!(main);

/// The disc's ID (also in `Cargo.toml`): it names the folder of the saves.
const GAME_ID: &str = "SLUS_990.30";
const TITLE: &str = "Gleamway";

const NIGHT: Color = Color(18, 20, 40);
const INK: Color = Color(240, 240, 230);
const GOLD: Color = Color(255, 226, 120);
const PLAIN: Color = Color(150, 156, 200);
/// What the screen fades to between screens, and how long each way, in seconds.
const CURTAIN: Color = Color(0, 0, 0);
const FADE: f32 = 0.3;
/// Seconds the music takes to change places.
const CROSSFADE: u32 = 1200;

/// Layers of the 2D things (`translation.z`): a higher one is drawn on top. The fade is
/// at `Fade::Z` (1000), so the loading screen and the save notice are above it.
const Z_HUD: f32 = 10.0;
const Z_MENU: f32 = 30.0;
const Z_TALK: f32 = 40.0;
const Z_LOADING: f32 = Fade::Z + 1.0;
const Z_NOTICE: f32 = Fade::Z + 5.0;

/// What the player can do. Each is bound to buttons once, in [`setup`].
const MOVE: Action = Action(0);
const JUMP: Action = Action(1);
const PAUSE: Action = Action(2);
const SWING: Action = Action(3);

/// A level: its file (`LVL_<name>`), what the HUD calls it, its tune and its sky.
struct Place {
    name: &'static str,
    title: &'static str,
    tune: &'static str,
    sky: Color,
}

const PLACES: [Place; 2] = [
    Place {
        name: "Hamlet",
        title: "THE HAMLET",
        tune: "hamlet.wav",
        sky: Color(150, 200, 235),
    },
    Place {
        name: "Pond",
        title: "THE POND",
        tune: "pond.wav",
        sky: Color(120, 150, 200),
    },
];

/// Which screen is up. The game's own systems run on `Game` only; the menus always.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Screen {
    #[default]
    Title,
    Options,
    Loading,
    /// The text box at the start of a new game.
    Talk,
    Game,
    Paused,
    /// The text box at the end.
    Ending,
}

/// The player's settings: three volume controls, each 0 to 10. `SettingsPlugin` reads
/// them from their own save before `Startup` and writes them back after a change.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
struct Settings {
    music: u8,
    effects: u8,
    voice: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            music: 10,
            effects: 10,
            voice: 10,
        }
    }
}

impl SaveData for Settings {
    const TAG: [u8; 4] = *b"GWST";
    const VERSION: u16 = 1;

    fn write(&self, save: &mut SaveWriter) {
        save.u8(self.music).u8(self.effects).u8(self.voice);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Settings {
            music: save.u8()?.min(10),
            effects: save.u8()?.min(10),
            voice: save.u8()?.min(10),
        })
    }
}

impl Settings {
    /// The mixer's controls for these settings: 0 to 10 becomes 0 to 255.
    fn volumes(&self) -> Volumes {
        let full = |steps: u8| (steps as u32 * 255 / 10) as u8;
        Volumes {
            master: 255,
            music: full(self.music),
            effects: full(self.effects),
            voice: full(self.voice),
        }
    }
}

/// What the save slot holds: the level reached, the glints found before it, and the
/// seconds played.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Progress {
    level: u8,
    glints: u16,
    seconds: f32,
}

impl SaveData for Progress {
    const TAG: [u8; 4] = *b"GWPR";
    const VERSION: u16 = 1;

    fn write(&self, save: &mut SaveWriter) {
        save.u8(self.level).u16(self.glints).f32(self.seconds);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Progress {
            level: save.u8()?,
            glints: save.u16()?,
            seconds: save.f32()?,
        })
    }
}

impl Progress {
    /// The line the title screen shows for the slot.
    fn summary(&self) -> String {
        let place = &PLACES[(self.level as usize).min(PLACES.len() - 1)];
        format!("{}  {} GLINTS", place.title, self.glints)
    }
}

/// One play through: what is carried from level to level, and what belongs to the level
/// in play.
#[derive(Resource, Default)]
struct Run {
    level: usize,
    /// Glints found in this level, how many it has, and how many open its gate (0: it
    /// has no gate).
    glints: u32,
    total: u32,
    needed: u32,
    /// Glints found in the levels before.
    carried: u32,
    seconds: f32,
    gate_open: bool,
    /// The way on has been stepped on: nothing more happens in this level.
    leaving: bool,
    /// Whether to tell the story first (a new game) and to save on arrival (a level
    /// reached on foot, not from the save).
    fresh: bool,
    save_due: bool,
    /// The collision of what the game built in the level: the wall and its gate.
    works: Option<bevy_ps2::SceneId>,
    start: bevy_math::Vec3,
}

/// What happens when the fade has covered the screen.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Go {
    Level(usize),
    Title,
}

#[derive(Resource, Default)]
struct Pending(Option<Go>);

/// The screen the options were opened from, to go back to.
#[derive(Resource)]
struct OptionsFrom(Screen);

/// Which of the tunes is playing.
#[derive(Resource, Default)]
struct Tune(Option<usize>);

/// Everything loaded or made once, before the first level, that stays for the whole
/// game (docs/levels.md, "The rule").
#[derive(Resource)]
struct Kept {
    walker: bevy_ps2::SceneId,
    glint: bevy_ps2::MeshId,
    wall: bevy_ps2::MeshId,
    gate: bevy_ps2::MeshId,
    stone: bevy_ps2::MeshId,
    pad: bevy_ps2::MeshId,
    wall_picture: TextureId,
    gate_picture: TextureId,
    stone_picture: TextureId,
    pad_picture: TextureId,
    panel: TextureId,
}

/// The sound effects, made in code. `speak` is played in the voice group, the others in
/// the effects group; `hum` is what the emitters in the world loop.
#[derive(Resource)]
struct Sounds {
    pick: SoundId,
    gate: SoundId,
    leave: SoundId,
    splash: SoundId,
    step: SoundId,
    choose: SoundId,
    refuse: SoundId,
    speak: SoundId,
    hum: SoundId,
}

/// Marks what belongs to one play through and is removed on the way back to the title.
#[derive(Component)]
struct Session;

#[derive(Component, Clone, Copy, PartialEq)]
enum TitleItem {
    New,
    Continue,
    Options,
}

#[derive(Component, Clone, Copy, PartialEq)]
enum PauseItem {
    Resume,
    Options,
    Title,
}

#[derive(Component, Clone, Copy, PartialEq)]
enum OptionsItem {
    Music,
    Effects,
    Voice,
    Back,
}

/// The bar of the loading screen.
#[derive(Component)]
struct LoadingBar;

fn main() {
    println!("gleamway");
    // (Not `App::new()`: this game is large. With the engine's `reflect` feature on,
    // `App::new()` would put Bevy's list of reflected types into it, 400 KB it never
    // reads; without the feature, the default, the two are the same.)
    bevy_ps2::small_app()
        .add_plugins((
            Ps2Plugin,
            UiPlugin,
            AutosavePlugin,
            bevy_state::app::StatesPlugin,
        ))
        // `Saves` first: the settings are read from it before `Startup`.
        .insert_resource(Saves::new(GAME_ID, TITLE))
        .add_plugins(SettingsPlugin::<Settings>::new("settings").in_background())
        // The notice two frames ahead of a write and a second after it; a write every
        // five seconds at most.
        .insert_resource(Autosave::new(2, 50, 250).in_background())
        .insert_resource(ClearColor(NIGHT))
        // What the pond's file marks with a property is a component of this game.
        .property::<world::Pickup>("Pickup")
        .property::<world::Goal>("Goal")
        .init_resource::<Run>()
        .init_resource::<Pending>()
        .init_resource::<Tune>()
        .insert_resource(OptionsFrom(Screen::Title))
        .init_resource::<demo::Demo>()
        .init_resource::<demo::Probe>()
        // Until it is known whether a player or the script holds the controller, the
        // clock goes one PAL frame a frame; `demo::attract` hands it back to a player.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .init_state::<Screen>()
        .add_systems(Startup, setup)
        .add_systems(OnEnter(Screen::Title), open_title)
        .add_systems(OnEnter(Screen::Options), open_options)
        .add_systems(OnEnter(Screen::Loading), open_loading)
        .add_systems(
            OnExit(Screen::Loading),
            (world::arrive, world::furnish, world::open_hud).chain(),
        )
        .add_systems(OnEnter(Screen::Talk), open_talk)
        .add_systems(OnEnter(Screen::Ending), open_talk)
        .add_systems(OnEnter(Screen::Game), resume_clock)
        .add_systems(OnEnter(Screen::Paused), open_paused)
        .add_systems(
            Update,
            (
                demo::attract.run_if(in_state(Screen::Title)),
                // The menus answer the kit's messages on whatever screen they are.
                (title_menu, options_menu, pause_menu, curtain, talk),
                loading.run_if(in_state(Screen::Loading)),
                // The game itself stands still on every other screen.
                (
                    world::walk,
                    world::pick_up,
                    world::gate,
                    world::ways_on,
                    pause,
                )
                    .chain()
                    .run_if(in_state(Screen::Game)),
                (world::tidy, world::hud, volumes),
                demo::watch,
            )
                .chain(),
        )
        .add_systems(First, demo::checks)
        .run();
}

/// Loads and makes what stays for the whole game, and binds the buttons.
fn setup(
    mut commands: Commands,
    mut scenes: ResMut<bevy_ps2::Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<bevy_ps2::Meshes>,
    mut audio: ResMut<Audio>,
    mut actions: ResMut<Actions>,
    settings: Res<Settings>,
) {
    let walker = scenes
        .load("characters/CH_Walker.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the character: {error:?}"));
    let mut picture = |name: &str| {
        display
            .load_image_asset(name)
            .unwrap_or_else(|error| panic!("could not load {name}: {error:?}"))
    };
    commands.insert_resource(Kept {
        walker,
        glint: meshes.add(world::glint_mesh()),
        wall: meshes.add(world::wall_mesh()),
        gate: meshes.add(world::gate_mesh()),
        stone: meshes.add(world::stone_mesh()),
        pad: meshes.add(world::pad_mesh()),
        wall_picture: picture("wall.qoi"),
        gate_picture: picture("gate.qoi"),
        stone_picture: picture("hum.qoi"),
        pad_picture: picture("pad.qoi"),
        panel: picture("panel.qoi"),
    });
    commands.insert_resource(Sounds {
        pick: audio.add(Sound::tone(1320, 90, 200)),
        gate: audio.add(Sound::noise(500, 220)),
        leave: audio.add(Sound::tone(660, 300, 180)),
        splash: audio.add(Sound::noise(250, 200)),
        step: audio.add(Sound::noise(40, 70)),
        choose: audio.add(Sound::tone(880, 60, 160)),
        refuse: audio.add(Sound::tone(165, 150, 180)),
        speak: audio.add(Sound::tone(440, 140, 180)),
        hum: audio.add(Sound::tone(110, 1000, 200)),
    });
    audio.set_volumes(settings.volumes());

    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
    actions.bind(JUMP, Binding::Button(GamepadButton::South));
    actions.bind(PAUSE, Binding::Button(GamepadButton::Start));
    // L1 and R1 swing the camera too, at a steady speed: on a keyboard they are Q and E,
    // beside the mouse that is the right stick.
    actions.bind(
        SWING,
        Binding::Pair(GamepadButton::LeftTrigger, GamepadButton::RightTrigger),
    );
    actions.bind(SWING, Binding::Axis(GamepadAxis::RightStickX));

    // The autosave's notice: the engine fills in the words while they are due. Above
    // the fade, so that it is read during a level change too.
    commands.spawn((
        SaveNotice::new("SAVING - DO NOT REMOVE THE MEMORY CARD"),
        Text::new("", 1, INK),
        Anchor::BOTTOM,
        Transform::from_xyz(0.0, 0.0, Z_NOTICE),
    ));
}

/// Starts `tune` unless it is the one playing: it fades in while the other fades out.
fn play_tune(tune: usize, playing: &mut Tune, audio: &mut Audio) {
    if playing.0 != Some(tune)
        && audio
            .crossfade_music(PLACES[tune].tune, true, CROSSFADE)
            .is_ok()
    {
        playing.0 = Some(tune);
    }
}

/// Fades out; [`curtain`] does `go` when nothing of the screen is left.
fn leave(go: Go, fade: &mut Fade, pending: &mut Pending) {
    fade.cover(CURTAIN, FADE);
    pending.0 = Some(go);
}

/// The title screen: ends a play through if there was one, and puts up the menu.
#[allow(clippy::too_many_arguments)]
fn open_title(
    mut commands: Commands,
    mut clear: ResMut<ClearColor>,
    mut clock: ResMut<Time<Virtual>>,
    mut levels: ResMut<Levels>,
    mut run: ResMut<Run>,
    mut tune: ResMut<Tune>,
    mut audio: ResMut<Audio>,
    saves: Res<Saves>,
    session: Query<Entity, With<Session>>,
) {
    for entity in &session {
        commands.entity(entity).despawn();
    }
    if levels.scene().is_some() || levels.is_loading() {
        levels.unload();
    }
    *run = Run::default();
    clock.unpause();
    clear.0 = NIGHT;
    play_tune(0, &mut tune, &mut audio);

    commands.spawn((
        Text::new("GLEAMWAY", 6, GOLD),
        TextStyle {
            shadow: Some(Color(120, 80, 30)),
            ..Default::default()
        },
        Anchor::TOP.offset(0.0, -48.0),
        Transform::from_xyz(0.0, 0.0, Z_MENU),
        DespawnOnExit(Screen::Title),
    ));
    commands
        .spawn((
            Menu::list(40.0),
            Anchor::CENTRE.offset(0.0, 20.0),
            Transform::from_xyz(0.0, 0.0, Z_MENU),
            DespawnOnExit(Screen::Title),
        ))
        .with_children(|menu| {
            menu.spawn((TitleItem::New, MenuItem::button("NEW GAME")));
            menu.spawn((TitleItem::Continue, MenuItem::button("CONTINUE")));
            menu.spawn((TitleItem::Options, MenuItem::button("OPTIONS")));
        });
    // What "continue" would load. Read once, when the screen opens.
    let slot = match saves.slot(0) {
        Slot::Used(info) => format!("SAVED: {}  {} MIN", info.summary, info.stamp / 60),
        Slot::Damaged => String::from("THE SAVE IS DAMAGED"),
        Slot::Empty => String::from("NO SAVE YET"),
    };
    commands.spawn((
        Text::new(slot, 1, PLAIN),
        Anchor::BOTTOM.offset(0.0, 40.0),
        Transform::from_xyz(0.0, 0.0, Z_MENU),
        DespawnOnExit(Screen::Title),
    ));
}

/// Answers the title menu.
#[allow(clippy::too_many_arguments)]
fn title_menu(
    mut chosen: MessageReader<MenuChosen>,
    items: Query<&TitleItem>,
    mut menus: Query<&mut Menu>,
    saves: Res<Saves>,
    sounds: Res<Sounds>,
    mut audio: ResMut<Audio>,
    mut run: ResMut<Run>,
    mut fade: ResMut<Fade>,
    mut pending: ResMut<Pending>,
    mut from: ResMut<OptionsFrom>,
    mut next: ResMut<NextState<Screen>>,
) {
    for message in chosen.read() {
        let Ok(item) = items.get(message.item) else {
            continue;
        };
        let level = match item {
            TitleItem::New => {
                *run = Run {
                    fresh: true,
                    ..Run::default()
                };
                0
            }
            TitleItem::Continue => {
                // Whatever is wrong with the slot, `from_bytes` says so: no panic and no
                // half-filled progress.
                let progress = saves
                    .load_slot(0)
                    .and_then(|bytes| Progress::from_bytes(&bytes));
                let Ok(progress) = progress else {
                    audio.play(sounds.refuse, 255);
                    continue;
                };
                *run = Run {
                    carried: progress.glints as u32,
                    seconds: progress.seconds,
                    ..Run::default()
                };
                (progress.level as usize).min(PLACES.len() - 1)
            }
            TitleItem::Options => {
                audio.play(sounds.choose, 255);
                from.0 = Screen::Title;
                next.set(Screen::Options);
                continue;
            }
        };
        audio.play(sounds.choose, 255);
        // The menu stops listening while the screen fades.
        if let Ok(mut menu) = menus.get_mut(message.menu) {
            menu.active = false;
        }
        leave(Go::Level(level), &mut fade, &mut pending);
    }
}

/// The options: a slider for each volume control.
fn open_options(mut commands: Commands, settings: Res<Settings>, kept: Res<Kept>) {
    commands.spawn((
        NineSlice::new(kept.panel, 4, Vec2::new(380.0, 230.0)).scale(2),
        Anchor::CENTRE,
        Transform::from_xyz(0.0, 0.0, Z_MENU),
        DespawnOnExit(Screen::Options),
    ));
    commands.spawn((
        Text::new("OPTIONS", 3, GOLD),
        Anchor::CENTRE.offset(0.0, 84.0),
        Transform::from_xyz(0.0, 0.0, Z_MENU + 1.0),
        DespawnOnExit(Screen::Options),
    ));
    // Two at a press: five presses from silent to full.
    let slider = |label: &str, value: u8| MenuItem::slider(label, value as i32, 0, 10).step(2);
    commands
        .spawn((
            Menu::list(36.0),
            Anchor::CENTRE.offset(0.0, 36.0),
            Transform::from_xyz(0.0, 0.0, Z_MENU + 1.0),
            DespawnOnExit(Screen::Options),
        ))
        .with_children(|menu| {
            menu.spawn((OptionsItem::Music, slider("MUSIC", settings.music)));
            menu.spawn((OptionsItem::Effects, slider("EFFECTS", settings.effects)));
            menu.spawn((OptionsItem::Voice, slider("VOICE", settings.voice)));
            menu.spawn((OptionsItem::Back, MenuItem::button("BACK")));
        });
}

/// Answers the options: a slider changes the settings (which `SettingsPlugin` stores a
/// moment later) and plays a sound of its group, so that the new level is heard.
#[allow(clippy::too_many_arguments)]
fn options_menu(
    mut changed: MessageReader<MenuChanged>,
    mut chosen: MessageReader<MenuChosen>,
    mut back: MessageReader<MenuBack>,
    items: Query<&OptionsItem>,
    state: Res<State<Screen>>,
    from: Res<OptionsFrom>,
    sounds: Res<Sounds>,
    mut settings: ResMut<Settings>,
    mut audio: ResMut<Audio>,
    mut next: ResMut<NextState<Screen>>,
) {
    for message in changed.read() {
        let value = message.value.clamp(0, 10) as u8;
        let sample = match items.get(message.item) {
            Ok(OptionsItem::Music) => {
                settings.music = value;
                None
            }
            Ok(OptionsItem::Effects) => {
                settings.effects = value;
                Some((sounds.pick, Group::Effects))
            }
            Ok(OptionsItem::Voice) => {
                settings.voice = value;
                Some((sounds.speak, Group::Voice))
            }
            _ => None,
        };
        // The controls first, so that the sample is heard at the new level.
        audio.set_volumes(settings.volumes());
        if let Some((sound, group)) = sample {
            audio.play_with(
                sound,
                Playback {
                    group,
                    ..Default::default()
                },
            );
        }
    }
    let mut close = back.read().count() > 0;
    for message in chosen.read() {
        close |= items.get(message.item) == Ok(&OptionsItem::Back);
    }
    if close && *state.get() == Screen::Options {
        next.set(from.0);
    }
}

/// Keeps the mixer's controls equal to the settings, whoever changed them.
fn volumes(settings: Res<Settings>, mut audio: ResMut<Audio>) {
    if settings.is_changed() && audio.volumes() != settings.volumes() {
        audio.set_volumes(settings.volumes());
    }
}

/// The fade has covered the screen: do what was waiting for it.
fn curtain(
    mut covered: MessageReader<FadeCovered>,
    mut pending: ResMut<Pending>,
    mut levels: ResMut<Levels>,
    mut run: ResMut<Run>,
    mut fade: ResMut<Fade>,
    mut next: ResMut<NextState<Screen>>,
) {
    if covered.read().count() == 0 {
        return;
    }
    match pending.0.take() {
        Some(Go::Level(level)) => {
            // The level in play goes, with the wall and the glints the game put into it
            // (children of its root), and the next comes in a part each frame.
            run.level = level;
            run.works = None;
            levels.switch_to(PLACES[level].name);
            next.set(Screen::Loading);
        }
        Some(Go::Title) => {
            next.set(Screen::Title);
            fade.uncover(FADE);
        }
        None => fade.uncover(FADE),
    }
}

/// The loading screen: a word and a bar, above the fade.
fn open_loading(mut commands: Commands) {
    commands.spawn((
        Text::new("LOADING", 3, GOLD),
        Anchor::CENTRE.offset(0.0, 30.0),
        Transform::from_xyz(0.0, 0.0, Z_LOADING),
        DespawnOnExit(Screen::Loading),
    ));
    commands.spawn((
        LoadingBar,
        Bar::new(Vec2::new(400.0, 16.0), GOLD, Color(60, 64, 100)).value(0.0),
        Anchor::CENTRE.offset(0.0, -20.0),
        Transform::from_xyz(0.0, 0.0, Z_LOADING),
        DespawnOnExit(Screen::Loading),
    ));
}

/// Moves the bar, and opens the level when it is in.
fn loading(
    levels: Res<Levels>,
    run: Res<Run>,
    mut bars: Query<&mut Bar, With<LoadingBar>>,
    mut fade: ResMut<Fade>,
    mut next: ResMut<NextState<Screen>>,
) {
    if let Some(error) = levels.error() {
        panic!("could not load the level: {error:?}");
    }
    match levels.progress() {
        Some(done) => {
            for mut bar in &mut bars {
                if bar.value != done {
                    bar.value = done;
                }
            }
        }
        // No switch under way any more: the level is in play.
        None if levels.scene().is_some() => {
            next.set(if run.fresh {
                Screen::Talk
            } else {
                Screen::Game
            });
            fade.uncover(FADE);
        }
        None => {}
    }
}

const STORY: &str = "THE GATE OF THE HAMLET IS SHUT. FIND FOUR GLINTS AND IT WILL OPEN. \
                     THEN STEP ON THE PLATE BEHIND IT, AND FOLLOW THE HUM ACROSS THE POND.";
const THE_END: &str = "THE BEACON HUMS FOR YOU. THAT IS ALL THERE IS: THANK YOU FOR PLAYING.";

/// A text box on a panel along the bottom: the story at the start, a line at the end.
fn open_talk(
    mut commands: Commands,
    state: Res<State<Screen>>,
    kept: Res<Kept>,
    sounds: Res<Sounds>,
    mut audio: ResMut<Audio>,
) {
    let screen = *state.get();
    let words = if screen == Screen::Talk {
        STORY
    } else {
        THE_END
    };
    commands
        .spawn((
            NineSlice::new(kept.panel, 4, Vec2::new(560.0, 104.0)).scale(2),
            Anchor::BOTTOM.offset(0.0, 16.0),
            Transform::from_xyz(0.0, 0.0, Z_TALK),
            DespawnOnExit(screen),
        ))
        .with_child((
            // 30 letters a second, three lines to a page. Placed from the panel's
            // middle: this is the box's top left corner.
            TextBox::new(words, 30.0, 3).prompt("PRESS X"),
            Text::new("", 2, INK),
            TextStyle {
                align: Align::Left,
                valign: VAlign::Top,
                wrap: 520,
                ..Default::default()
            },
            Transform::from_xyz(-260.0, 36.0, 1.0),
        ));
    // A voice, in the voice group: its own slider in the options.
    audio.play_with(
        sounds.speak,
        Playback {
            group: Group::Voice,
            ..Default::default()
        },
    );
}

/// The text box has been read to its end.
fn talk(
    mut finished: MessageReader<TextBoxFinished>,
    state: Res<State<Screen>>,
    mut run: ResMut<Run>,
    mut fade: ResMut<Fade>,
    mut pending: ResMut<Pending>,
    mut next: ResMut<NextState<Screen>>,
) {
    if finished.read().count() == 0 {
        return;
    }
    match state.get() {
        Screen::Talk => {
            run.fresh = false;
            next.set(Screen::Game);
        }
        Screen::Ending if pending.0.is_none() => leave(Go::Title, &mut fade, &mut pending),
        _ => {}
    }
}

/// START pauses.
fn pause(actions: Res<Actions>, fade: Res<Fade>, mut next: ResMut<NextState<Screen>>) {
    if actions.player(Port::ONE).just_pressed(PAUSE) && !fade.active() {
        next.set(Screen::Paused);
    }
}

/// Stops the game's clock, and with it everything the engine moves by itself (tweens,
/// animations); the menu runs on real time.
fn open_paused(mut commands: Commands, mut clock: ResMut<Time<Virtual>>, kept: Res<Kept>) {
    clock.pause();
    commands.spawn((
        NineSlice::new(kept.panel, 4, Vec2::new(300.0, 200.0)).scale(2),
        Anchor::CENTRE,
        Transform::from_xyz(0.0, 0.0, Z_MENU),
        DespawnOnExit(Screen::Paused),
    ));
    commands.spawn((
        Text::new("PAUSED", 3, GOLD),
        Anchor::CENTRE.offset(0.0, 68.0),
        Transform::from_xyz(0.0, 0.0, Z_MENU + 1.0),
        DespawnOnExit(Screen::Paused),
    ));
    commands
        .spawn((
            Menu::list(36.0),
            Anchor::CENTRE.offset(0.0, 16.0),
            Transform::from_xyz(0.0, 0.0, Z_MENU + 1.0),
            DespawnOnExit(Screen::Paused),
        ))
        .with_children(|menu| {
            menu.spawn((PauseItem::Resume, MenuItem::button("RESUME")));
            menu.spawn((PauseItem::Options, MenuItem::button("OPTIONS")));
            menu.spawn((PauseItem::Title, MenuItem::button("TITLE")));
        });
}

fn resume_clock(mut clock: ResMut<Time<Virtual>>) {
    clock.unpause();
}

/// Answers the pause menu. Back, and START again, resume.
#[allow(clippy::too_many_arguments)]
fn pause_menu(
    mut chosen: MessageReader<MenuChosen>,
    mut back: MessageReader<MenuBack>,
    items: Query<&PauseItem>,
    mut menus: Query<&mut Menu>,
    state: Res<State<Screen>>,
    actions: Res<Actions>,
    mut from: ResMut<OptionsFrom>,
    mut fade: ResMut<Fade>,
    mut pending: ResMut<Pending>,
    mut next: ResMut<NextState<Screen>>,
) {
    let mut choice = None;
    for message in chosen.read() {
        if let Ok(item) = items.get(message.item) {
            choice = Some((*item, message.menu));
        }
    }
    let backed = back.read().count() > 0;
    if *state.get() != Screen::Paused || pending.0.is_some() {
        return;
    }
    match choice {
        Some((PauseItem::Resume, _)) => next.set(Screen::Game),
        Some((PauseItem::Options, _)) => {
            from.0 = Screen::Paused;
            next.set(Screen::Options);
        }
        Some((PauseItem::Title, menu)) => {
            if let Ok(mut menu) = menus.get_mut(menu) {
                menu.active = false;
            }
            leave(Go::Title, &mut fade, &mut pending);
        }
        None if backed || actions.player(Port::ONE).just_pressed(PAUSE) => next.set(Screen::Game),
        None => {}
    }
}

/// A list of numbers as text, for the lines the checks print.
fn listed<T: core::fmt::Debug>(values: &[T]) -> String {
    let parts: Vec<String> = values.iter().map(|value| format!("{value:?}")).collect();
    parts.join(" ")
}
