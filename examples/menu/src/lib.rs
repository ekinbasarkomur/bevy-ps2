//! Screens and menus: a title screen, an options screen, a game and a pause screen.
//!
//! Which screen the game is on is a Bevy *state* ([`Screen`], from the `bevy_state`
//! crate). Three things follow from that, and they are all a screen needs:
//!
//! - `OnEnter(Screen::Title)` runs a system once when the title screen opens: it spawns
//!   the screen's text and its menu.
//! - Everything spawned for a screen carries `DespawnOnExit(that screen)`, so it is gone
//!   when the screen closes. Nothing is cleaned up by hand.
//! - `.run_if(in_state(Screen::Game))` makes a system run on that screen only: the game
//!   stands still while the pause screen is open because its system simply is not run.
//!
//! The menus themselves are the engine's ([`UiPlugin`]): a [`Menu`] with a [`MenuItem`]
//! for each line. The plugin moves the focus, writes the lines (the one with the focus
//! brighter, with a marker) and says what the player did ([`MenuChosen`],
//! [`MenuChanged`], [`MenuBack`]); `examples/screens` shows the rest of that kit. The
//! whole user interface is [`Text`] and two [`Quad`]s.
//!
//! D-pad or left stick: move and change values. ✕: choose. △ or ○: back. START: pause.
//! (Keyboard, on the web and in the PC's window: arrows or W A S D, Space, F or V, Enter.)
//!
//! For the first frames a [`Recording`] plays in place of the controller: through the
//! options, into the game, pause, and back out. At frame [`CHECK_FRAME`] the automatic
//! checks compare the screens it passed through with the ones it should have. In the
//! PC's window and on the web page nothing plays: the menus are the player's from the
//! first frame. F1 (or "Play by itself" on the page) starts the game again with the
//! recording.
//!
//! `bevy_state` is the one dependency this example adds to the engine's list. It builds
//! for the console without `std` and without reflection (see `Cargo.toml`). It is not
//! free: built for the console (release), this program took 2490 KiB of the 4096 KiB a
//! program may have when its menus were still written by hand, where `examples/bricks`,
//! a 2D game of similar size without states, took 2228 KiB.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    ClearColor, Color, Controllers, FrameStats, Menu, MenuBack, MenuChanged, MenuChosen, MenuItem,
    MenuStyle, Port, Ps2Plugin, Quad, Recording, Text, UiPlugin,
};
use bevy_state::prelude::*;
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const PAPER: Color = Color(28, 30, 54);
const BRIGHT: Color = Color(255, 232, 150);
const PLAIN: Color = Color(150, 156, 200);
const TITLE: Color = Color(255, 255, 255);
/// Frame at which the automatic checks run; a recording presses the buttons until then.
const CHECK_FRAME: u32 = 200;

/// Which screen is open.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Screen {
    #[default]
    Title,
    Options,
    Game,
    Paused,
}

/// What can be chosen in a menu.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Play,
    Options,
    Volume,
    Trail,
    Back,
    Resume,
    Quit,
}

/// Marks a menu line, for the checks.
#[derive(Component)]
struct Line;

/// What the options screen sets. The game reads it.
#[derive(Resource)]
struct Settings {
    /// 0 to 10.
    volume: u32,
    trail: bool,
}

/// The game itself, small as it is: a square that drifts, and how long it has done so.
#[derive(Resource, Default)]
struct Drift {
    seconds: f32,
}

#[derive(Component)]
struct Drifter;

#[derive(Component)]
struct Clock;

/// Every screen opened so far, in order: what the checks look at.
#[derive(Resource, Default)]
struct Visited(Vec<Screen>);

fn main() {
    println!("menu");
    App::new()
        .add_plugins((Ps2Plugin, UiPlugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(PAPER))
        .insert_resource(Settings {
            volume: 7,
            trail: true,
        })
        .init_resource::<Drift>()
        .init_resource::<Visited>()
        .init_state::<Screen>()
        .add_systems(Startup, script)
        .add_systems(OnEnter(Screen::Title), open_title)
        .add_systems(OnEnter(Screen::Options), open_options)
        .add_systems(OnEnter(Screen::Game), open_game)
        .add_systems(OnEnter(Screen::Paused), open_paused)
        // Leaving the game for the title screen (not for the pause screen) ends it.
        .add_systems(OnEnter(Screen::Title), end_game)
        .add_systems(
            Update,
            (
                choose.run_if(not(in_state(Screen::Game))),
                play.run_if(in_state(Screen::Game)),
            ),
        )
        .add_systems(First, checks)
        .run();
}

/// For the first frames a recording plays in place of the controller. Title: down to
/// OPTIONS, choose. Options: volume up twice, down to TRAIL, switch it off, back.
/// Title: PLAY. Game: pause after a second. Paused: RESUME. Game: pause again, QUIT.
fn script(mut controllers: ResMut<Controllers>) {
    if !bevy_ps2::self_play() {
        return;
    }
    use GamepadButton::{DPadDown, DPadRight, North, South, Start};
    // (frame, button): each is pressed for one frame.
    let presses = [
        (10, DPadDown),
        (20, South),
        (30, DPadRight),
        (40, DPadRight),
        (50, DPadDown),
        (55, South),
        (60, North),
        (80, South),
        (120, Start),
        (130, South),
        (150, Start),
        (160, DPadDown),
        (170, South),
    ];
    let mut recording = Recording::new();
    for (frame, button) in presses {
        let gap = frame - recording.frames();
        recording = recording.wait(gap).hold(button, 1);
    }
    // Let go, and then the controller is the player's.
    controllers.play(Port::ONE, recording.wait(1));
}

/// Spawns a screen's heading and its menu, all of which go when the screen closes.
fn open_menu(
    commands: &mut Commands,
    visited: &mut Visited,
    screen: Screen,
    heading: &str,
    items: &[(Item, MenuItem)],
) {
    visited.0.push(screen);
    commands.spawn((
        DespawnOnExit(screen),
        Text::new(heading, 4, TITLE),
        Transform::from_xyz(0.0, 130.0, 2.0),
    ));
    // The first line is at the menu's own place, the others 40 pixels apart below it.
    let look = MenuStyle {
        scale: 2,
        plain: PLAIN,
        focused: BRIGHT,
        marks: ("* ", " *"),
    };
    commands
        .spawn((
            DespawnOnExit(screen),
            Menu::list(40.0).style(look),
            Transform::from_xyz(0.0, 30.0, 2.0),
        ))
        .with_children(|menu| {
            for (item, entry) in items {
                menu.spawn((*item, Line, entry.clone()));
            }
        });
}

fn open_title(mut commands: Commands, mut visited: ResMut<Visited>) {
    let items = [
        (Item::Play, MenuItem::button("PLAY")),
        (Item::Options, MenuItem::button("OPTIONS")),
    ];
    open_menu(
        &mut commands,
        &mut visited,
        Screen::Title,
        "SLOW DRIFT",
        &items,
    );
    commands.spawn((
        DespawnOnExit(Screen::Title),
        Text::new("D-PAD: MOVE   X: CHOOSE", 1, PLAIN),
        Transform::from_xyz(0.0, -170.0, 2.0),
    ));
}

fn open_options(mut commands: Commands, mut visited: ResMut<Visited>, settings: Res<Settings>) {
    let items = [
        (
            Item::Volume,
            MenuItem::slider("VOLUME", settings.volume as i32, 0, 10),
        ),
        (Item::Trail, MenuItem::toggle("TRAIL", settings.trail)),
        (Item::Back, MenuItem::button("BACK")),
    ];
    open_menu(
        &mut commands,
        &mut visited,
        Screen::Options,
        "OPTIONS",
        &items,
    );
    commands.spawn((
        DespawnOnExit(Screen::Options),
        Text::new("LEFT AND RIGHT: CHANGE   /\\: BACK", 1, PLAIN),
        Transform::from_xyz(0.0, -170.0, 2.0),
    ));
}

fn open_paused(mut commands: Commands, mut visited: ResMut<Visited>) {
    let items = [
        (Item::Resume, MenuItem::button("RESUME")),
        (Item::Quit, MenuItem::button("QUIT TO TITLE")),
    ];
    open_menu(
        &mut commands,
        &mut visited,
        Screen::Paused,
        "PAUSED",
        &items,
    );
    // A panel behind the menu and in front of the game, which stays on screen, still.
    commands.spawn((
        DespawnOnExit(Screen::Paused),
        Quad {
            size: Vec2::new(360.0, 260.0),
            color: Color(16, 16, 32),
        },
        Transform::from_xyz(0.0, 50.0, 1.0),
    ));
}

/// Opening the game screen: starts a new game, or carries on the paused one.
fn open_game(
    mut commands: Commands,
    mut visited: ResMut<Visited>,
    drifters: Query<(), With<Drifter>>,
) {
    visited.0.push(Screen::Game);
    if !drifters.is_empty() {
        return; // back from the pause screen
    }
    commands.spawn((
        Drifter,
        Quad {
            size: Vec2::splat(36.0),
            color: BRIGHT,
        },
        Transform::from_xyz(-200.0, 0.0, 0.0),
    ));
    commands.spawn((
        Drifter,
        Clock,
        Text::new("", 2, PLAIN),
        Transform::from_xyz(0.0, 200.0, 0.0),
    ));
}

/// The game's entities outlive the game screen (the pause screen shows them), so they
/// are removed here, when the title screen opens, instead of by `DespawnOnExit`.
fn end_game(
    mut commands: Commands,
    mut drift: ResMut<Drift>,
    drifters: Query<Entity, With<Drifter>>,
) {
    for entity in &drifters {
        commands.entity(entity).despawn();
    }
    drift.seconds = 0.0;
}

/// Acts on what the player did in the open menu: ✕ on a line chose it, left and right
/// changed a value, △ went back.
fn choose(
    mut chosen: MessageReader<MenuChosen>,
    mut changed: MessageReader<MenuChanged>,
    mut back: MessageReader<MenuBack>,
    items: Query<&Item>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    mut settings: ResMut<Settings>,
) {
    for message in changed.read() {
        match items.get(message.item) {
            Ok(Item::Volume) => settings.volume = message.value as u32,
            Ok(Item::Trail) => settings.trail = message.value == 1,
            _ => {}
        }
    }
    for message in chosen.read() {
        match items.get(message.item) {
            Ok(Item::Play | Item::Resume) => next.set(Screen::Game),
            Ok(Item::Options) => next.set(Screen::Options),
            Ok(Item::Back | Item::Quit) => next.set(Screen::Title),
            _ => {}
        }
    }
    // △ leaves a screen the way its last line would.
    for _ in back.read() {
        match screen.get() {
            Screen::Options => next.set(Screen::Title),
            Screen::Paused => next.set(Screen::Game),
            _ => {}
        }
    }
}

/// The game: the square drifts in a slow figure of eight; START opens the pause screen.
fn play(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    settings: Res<Settings>,
    mut drift: ResMut<Drift>,
    mut next: ResMut<NextState<Screen>>,
    mut squares: Query<(&mut Transform, &mut Quad), With<Drifter>>,
    mut clocks: Query<&mut Text, With<Clock>>,
) {
    if gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::Start))
    {
        next.set(Screen::Paused);
        return;
    }
    drift.seconds += time.delta_secs();
    for (mut at, mut quad) in &mut squares {
        at.translation.x = 200.0 * ps2_rt::float::sin(drift.seconds * 0.9);
        at.translation.y = 90.0 * ps2_rt::float::sin(drift.seconds * 1.8);
        // The "trail" option: the square stretches the way it moves.
        let stretch = if settings.trail { 30.0 } else { 0.0 };
        quad.size.x = 36.0 + stretch * ps2_rt::float::cos(drift.seconds * 0.9).abs();
    }
    if let Ok(mut text) = clocks.single_mut() {
        let shown = format!("{:.0} S   START: PAUSE", drift.seconds);
        if text.text != shown {
            text.text = shown;
        }
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    screen: Res<State<Screen>>,
    visited: Res<Visited>,
    settings: Res<Settings>,
    drift: Res<Drift>,
    lines: Query<&Text, With<Line>>,
    drifters: Query<(), With<Drifter>>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    println!("screens opened: {:?}", visited.0);
    println!(
        "now {:?}; volume {}, trail {}; {} texts, {} quads",
        screen.get(),
        settings.volume,
        settings.trail,
        stats.texts,
        stats.quads
    );
    use Screen::*;
    t.check(
        "the script passed through every screen in order",
        visited.0 == [Title, Options, Title, Game, Paused, Game, Paused, Title],
    );
    t.check("it ends on the title screen", *screen.get() == Title);
    t.check(
        "left and right changed the options",
        settings.volume == 9 && !settings.trail,
    );
    // The title screen's heading, two menu lines and the hint; nothing of the other screens.
    t.check(
        "a closed screen leaves nothing behind",
        stats.texts == 4 && stats.quads == 0 && lines.iter().count() == 2,
    );
    t.check(
        "the cursor's line is marked",
        lines
            .iter()
            .filter(|text| text.text.starts_with('*'))
            .count()
            == 1
            && lines
                .iter()
                .any(|text| text.text == "* PLAY *" && text.color == BRIGHT),
    );
    t.check(
        "quitting to the title screen ended the game",
        drifters.is_empty() && drift.seconds == 0.0,
    );
    t.report(); // the test runner stops here; the menus are yours from now on
}
