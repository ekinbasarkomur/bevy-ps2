//! Screens and menus: a title screen, an options screen, a game and a pause screen.
//!
//! Which screen the game is on is a Bevy *state* ([`Screen`], from the `bevy_state`
//! crate). Three things follow from that, and they are all a menu needs:
//!
//! - `OnEnter(Screen::Title)` runs a system once when the title screen opens: it spawns
//!   the screen's text.
//! - Everything spawned for a screen carries `DespawnOnExit(that screen)`, so it is gone
//!   when the screen closes. Nothing is cleaned up by hand.
//! - `.run_if(in_state(Screen::Game))` makes a system run on that screen only: the game
//!   stands still while the pause screen is open because its system simply is not run.
//!
//! A menu is a list of [`Item`]s; the one the [`Cursor`] is on is drawn brighter, with a
//! marker. The whole user interface is [`Text`] and two [`Quad`]s.
//!
//! D-pad or left stick: move and change values. ✕: choose. △: back. START: pause.
//! (Web: arrows, Z, V, Enter.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and a script presses
//! the buttons: through the options, into the game, pause, and back out. The automatic
//! checks compare the screens it passed through with the ones it should have.
//!
//! `bevy_state` is the one dependency this example adds to the engine's list. It builds
//! for the console without `std` and without reflection (see `Cargo.toml`). It is not
//! free: built for the console (release), this program takes 2490 KiB of the 4096 KiB a
//! program may have, where `examples/bricks`, a 2D game of similar size without states,
//! takes 2228 KiB.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{ClearColor, Color, FrameStats, Ps2Plugin, Quad, Text};
use bevy_state::prelude::*;
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const PAPER: Color = Color(28, 30, 54);
const BRIGHT: Color = Color(255, 232, 150);
const PLAIN: Color = Color(150, 156, 200);
const TITLE: Color = Color(255, 255, 255);
/// Frame at which the automatic checks run; a script presses the buttons until then.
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

/// A menu line: its place in the list (0 is the top).
#[derive(Component)]
struct Line(usize);

/// Which line of the open menu is picked, and how many lines there are.
#[derive(Resource, Default)]
struct Cursor {
    line: usize,
    lines: usize,
}

/// What the options screen sets. The game reads it.
#[derive(Resource)]
struct Settings {
    /// 0 to 10.
    volume: u32,
    trail: bool,
}

/// The buttons that went down this frame, from the controller or from the script.
#[derive(Resource, Default, Clone, Copy)]
struct Pressed {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    choose: bool,
    back: bool,
    pause: bool,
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
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(PAPER))
        .insert_resource(Settings {
            volume: 7,
            trail: true,
        })
        .init_resource::<Cursor>()
        .init_resource::<Pressed>()
        .init_resource::<Drift>()
        .init_resource::<Visited>()
        .init_state::<Screen>()
        .add_systems(OnEnter(Screen::Title), open_title)
        .add_systems(OnEnter(Screen::Options), open_options)
        .add_systems(OnEnter(Screen::Game), open_game)
        .add_systems(OnEnter(Screen::Paused), open_paused)
        // Leaving the game for the title screen (not for the pause screen) ends it.
        .add_systems(OnEnter(Screen::Title), end_game)
        .add_systems(
            Update,
            (
                buttons,
                (move_cursor, choose, show_lines)
                    .chain()
                    .run_if(not(in_state(Screen::Game))),
                play.run_if(in_state(Screen::Game)),
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}

/// Spawns a screen's heading and its menu lines, all of which go when the screen closes.
fn open_menu(
    commands: &mut Commands,
    cursor: &mut Cursor,
    visited: &mut Visited,
    screen: Screen,
    heading: &str,
    items: &[Item],
) {
    visited.0.push(screen);
    *cursor = Cursor {
        line: 0,
        lines: items.len(),
    };
    commands.spawn((
        DespawnOnExit(screen),
        Text::new(heading, 4, TITLE),
        Transform::from_xyz(0.0, 130.0, 2.0),
    ));
    for (line, item) in items.iter().enumerate() {
        commands.spawn((
            DespawnOnExit(screen),
            *item,
            Line(line),
            Text::new("", 2, PLAIN),
            Transform::from_xyz(0.0, 30.0 - 40.0 * line as f32, 2.0),
        ));
    }
}

fn open_title(mut commands: Commands, mut cursor: ResMut<Cursor>, mut visited: ResMut<Visited>) {
    let items = [Item::Play, Item::Options];
    open_menu(
        &mut commands,
        &mut cursor,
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

fn open_options(mut commands: Commands, mut cursor: ResMut<Cursor>, mut visited: ResMut<Visited>) {
    let items = [Item::Volume, Item::Trail, Item::Back];
    open_menu(
        &mut commands,
        &mut cursor,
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

fn open_paused(mut commands: Commands, mut cursor: ResMut<Cursor>, mut visited: ResMut<Visited>) {
    let items = [Item::Resume, Item::Quit];
    open_menu(
        &mut commands,
        &mut cursor,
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

/// Reads the controller, or, for the first frames, plays the script.
fn buttons(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut pressed: ResMut<Pressed>,
    mut stick_was: Local<(i32, i32)>,
) {
    *pressed = Pressed::default();
    if stats.frame <= CHECK_FRAME {
        // (frame, button). Title: down to OPTIONS, choose. Options: volume up twice,
        // down to TRAIL, switch it off, back. Title: PLAY. Game: pause after a second.
        // Paused: RESUME. Game: pause again, QUIT.
        match stats.frame {
            10 | 50 | 160 => pressed.down = true,
            20 | 55 | 80 | 130 | 170 => pressed.choose = true,
            30 | 40 => pressed.right = true,
            60 => pressed.back = true,
            120 | 150 => pressed.pause = true,
            _ => {}
        }
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    // The stick counts as a d-pad press at the moment it is pushed over.
    let stick = gamepad.left_stick();
    let now = ((stick.x * 1.6) as i32, (stick.y * 1.6) as i32);
    let pushed = |now: i32, was: i32, way: i32| now == way && was != way;
    *pressed = Pressed {
        up: gamepad.just_pressed(GamepadButton::DPadUp) || pushed(now.1, stick_was.1, 1),
        down: gamepad.just_pressed(GamepadButton::DPadDown) || pushed(now.1, stick_was.1, -1),
        left: gamepad.just_pressed(GamepadButton::DPadLeft) || pushed(now.0, stick_was.0, -1),
        right: gamepad.just_pressed(GamepadButton::DPadRight) || pushed(now.0, stick_was.0, 1),
        choose: gamepad.just_pressed(GamepadButton::South),
        back: gamepad.just_pressed(GamepadButton::North),
        pause: gamepad.just_pressed(GamepadButton::Start),
    };
    *stick_was = now;
}

/// Up and down move the cursor, round and round.
fn move_cursor(pressed: Res<Pressed>, mut cursor: ResMut<Cursor>) {
    if cursor.lines == 0 {
        return;
    }
    if pressed.down {
        cursor.line = (cursor.line + 1) % cursor.lines;
    }
    if pressed.up {
        cursor.line = (cursor.line + cursor.lines - 1) % cursor.lines;
    }
}

/// Acts on the picked line: ✕ chooses it, left and right change a value, △ goes back.
fn choose(
    pressed: Res<Pressed>,
    cursor: Res<Cursor>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    mut settings: ResMut<Settings>,
    items: Query<(&Item, &Line)>,
) {
    let picked = items
        .iter()
        .find(|(_, line)| line.0 == cursor.line)
        .map(|(item, _)| *item);
    let Some(item) = picked else { return };
    match item {
        Item::Volume if pressed.right => settings.volume = (settings.volume + 1).min(10),
        Item::Volume if pressed.left => settings.volume = settings.volume.saturating_sub(1),
        Item::Trail if pressed.left || pressed.right || pressed.choose => {
            settings.trail = !settings.trail
        }
        Item::Play | Item::Resume if pressed.choose => next.set(Screen::Game),
        Item::Options if pressed.choose => next.set(Screen::Options),
        Item::Back | Item::Quit if pressed.choose => next.set(Screen::Title),
        _ => {}
    }
    // △ leaves a screen the way its last line would.
    if pressed.back {
        match screen.get() {
            Screen::Options => next.set(Screen::Title),
            Screen::Paused => next.set(Screen::Game),
            _ => {}
        }
    }
}

/// Writes every menu line: its words, its value, and whether the cursor is on it.
fn show_lines(
    cursor: Res<Cursor>,
    settings: Res<Settings>,
    mut lines: Query<(&Item, &Line, &mut Text)>,
) {
    for (item, line, mut text) in &mut lines {
        let words: String = match item {
            Item::Play => "PLAY".into(),
            Item::Options => "OPTIONS".into(),
            Item::Volume => format!("VOLUME < {:2} >", settings.volume),
            Item::Trail => format!("TRAIL < {} >", if settings.trail { "ON" } else { "OFF" }),
            Item::Back => "BACK".into(),
            Item::Resume => "RESUME".into(),
            Item::Quit => "QUIT TO TITLE".into(),
        };
        let picked = line.0 == cursor.line;
        let shown = if picked {
            format!("* {words} *")
        } else {
            words
        };
        // Only touch the text when it differs: writing to a component marks it changed.
        if text.text != shown {
            text.text = shown;
            text.color = if picked { BRIGHT } else { PLAIN };
        }
    }
}

/// The game: the square drifts in a slow figure of eight; START opens the pause screen.
fn play(
    time: Res<Time>,
    pressed: Res<Pressed>,
    settings: Res<Settings>,
    mut drift: ResMut<Drift>,
    mut next: ResMut<NextState<Screen>>,
    mut squares: Query<(&mut Transform, &mut Quad), With<Drifter>>,
    mut clocks: Query<&mut Text, With<Clock>>,
) {
    if pressed.pause {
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
    if stats.frame != CHECK_FRAME {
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
