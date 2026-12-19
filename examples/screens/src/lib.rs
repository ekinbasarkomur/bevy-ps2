//! Screens: the menu and HUD kit of `bevy_ps2` ([`UiPlugin`]) in one small program.
//!
//! - A title [`Menu`], and an options menu with a toggle, a slider and a button that
//!   opens a list of levels longer than its box, so it scrolls.
//! - A "game" (a square that drifts) with a HUD that needs no coordinates worked out by
//!   hand: a [`NineSlice`] panel with an icon and a health [`Bar`] at the top left, the
//!   score at the top right, the level at the bottom left, all placed by [`Anchor`]s
//!   inside the TV's [`SafeArea`], on PAL and NTSC alike.
//! - START pauses: a pause state in which the game's systems do not run and the game's
//!   clock stands still, while the pause menu works.
//! - ✕ in the game opens a [`TextBox`] that types two pages of text.
//! - Going into the game and back to the title screen [`Fade`]s to a colour and back;
//!   the screen behind is swapped at the moment it is covered ([`FadeCovered`]).
//!
//! Which screen is open is a Bevy state (`bevy_state`), as in `examples/menu`; the kit
//! itself does not need states.
//!
//! D-pad or left stick: move, change values. ✕: confirm. △ or ○: back. START: pause.
//! (Keyboard, on the web and in the PC's window: W A S D or arrows, Space, F or V,
//! Enter.)
//!
//! At first a [`Recording`] plays in place of the controller and goes through all of
//! this once; while it does, every frame counts as a fiftieth of a second (Bevy's
//! `TimeUpdateStrategy`), so the automatic checks see the same thing on every machine.
//! Then the clock runs again and the controller is yours. In the PC's window and on the
//! web page the controller is yours and the clock runs from the start; F1 (or "Play by
//! itself" on the page) starts the program again, playing by itself.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::{ChildOf, Children};
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    Align, Anchor, Bar, ClearColor, Color, Controllers, Display, Fade, FadeCovered, FadeFinished,
    FrameStats, Menu, MenuBack, MenuChanged, MenuChosen, MenuItem, NineSlice, Parallax, Port,
    Ps2Plugin, Quad, Recording, SafeArea, SpriteSheet, Text, TextBox, TextBoxFinished, TextStyle,
    UiPlugin, VAlign,
};
use bevy_state::prelude::*;
use bevy_time::{Time, TimeUpdateStrategy, Virtual};
use bevy_transform::components::Transform;
use core::time::Duration;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const PAPER: Color = Color(28, 30, 54);
const INK: Color = Color(240, 240, 230);
const TITLE: Color = Color(255, 255, 255);
const PLAIN: Color = Color(150, 156, 200);
/// The health bar: what is left, and what is gone.
const HEALTH: Color = Color(220, 60, 70);
const SPENT: Color = Color(60, 20, 40);
/// The colour the screen fades to between the title screen and the game.
const CURTAIN: Color = Color(0, 0, 0);
/// Seconds the fade takes each way.
const FADE: f32 = 0.3;
/// The HUD's panel, in pixels, and the bar on it.
const HUD: Vec2 = Vec2::new(200.0, 40.0);
const HEALTH_BAR: Vec2 = Vec2::new(140.0, 12.0);
/// Where the bar's middle is, from the panel's middle.
const HEALTH_AT: f32 = 20.0;
/// The box the text is typed in: its width for the words, and lines to a page.
const TALK_WIDTH: u32 = 528;
const TALK_LINES: usize = 3;
const PROMPT: &str = "PRESS X";
const STORY: &str = "WELCOME, TRAVELLER. THIS BOX TYPES ITS TEXT OUT LETTER BY LETTER AND \
    WAITS AT THE END OF EVERY PAGE. PRESS ONCE TO SEE THE WHOLE PAGE, AGAIN TO TURN IT. \
    THIS IS THE LAST PAGE.";
const LEVELS: [&str; 8] = [
    "MEADOW", "CAVES", "HARBOUR", "ROOFTOPS", "FOUNDRY", "GLACIER", "ORCHARD", "SUMMIT",
];

/// A pixel as the graphics chip stores it: alpha 0x80 is opaque, 0 transparent.
const fn pixel(r: u32, g: u32, b: u32) -> u32 {
    r | g << 8 | b << 16 | 0x80 << 24
}

/// The colours of the panel's picture: its rim, the line inside the rim, and the rest.
const RIM: u32 = pixel(20, 22, 40);
const LINE: u32 = pixel(250, 210, 110);
const FILL: u32 = pixel(48, 54, 110);
const HEART: u32 = pixel(230, 50, 70);
const COIN: u32 = pixel(250, 200, 60);

/// Two icons of 8 by 8 texels: a heart and a coin.
const ICONS: [[&str; 8]; 2] = [
    [
        ".hh..hh.", "hhhhhhhh", "hhhhhhhh", "hhhhhhhh", ".hhhhhh.", "..hhhh..", "...hh...",
        "........",
    ],
    [
        "..cccc..", ".cccccc.", "cckccccc", "cckccccc", "cckccccc", "cckccccc", ".cccccc.",
        "..cccc..",
    ],
];

/// The one texture of this program, 32 by 16 texels: the two icons at the left, and at
/// the right a panel of 16 by 16 with rounded corners (the corner texel is empty), a
/// dark rim and a bright line inside it. Its corners are 4 by 4 texels.
fn art() -> Vec<u32> {
    let mut texels = vec![0u32; 32 * 16];
    for (icon, rows) in ICONS.iter().enumerate() {
        for (y, row) in rows.iter().enumerate() {
            for (x, letter) in row.bytes().enumerate() {
                texels[y * 32 + icon * 8 + x] = match letter {
                    b'h' => HEART,
                    b'c' => COIN,
                    b'k' => RIM,
                    _ => continue,
                };
            }
        }
    }
    for y in 0..16usize {
        for x in 0..16usize {
            // How far from the nearest side of the panel.
            let inside = x.min(y).min(15 - x).min(15 - y);
            let corner = (x == 0 || x == 15) && (y == 0 || y == 15);
            texels[y * 32 + 16 + x] = match inside {
                _ if corner => 0,
                0 => RIM,
                1 => LINE,
                _ => FILL,
            };
        }
    }
    texels
}

/// Which screen is open.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Screen {
    #[default]
    Title,
    Options,
    Game,
    Paused,
    Talk,
}

/// What a menu item is for.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Play,
    Options,
    Music,
    Volume,
    Level,
    Back,
    Resume,
    Quit,
}

/// The options menu, and the list of levels beside it.
#[derive(Component)]
struct OptionsMenu;
#[derive(Component)]
struct LevelList;

/// What the options screen sets.
#[derive(Resource)]
struct Settings {
    music: bool,
    /// 0 to 10.
    volume: i32,
    level: usize,
}

/// The texture, as the panel's picture and as the sheet of icons.
#[derive(Resource, Clone, Copy)]
struct Art {
    panel: NineSlice,
    icons: SpriteSheet,
}

impl Art {
    /// A panel of this size.
    fn panel(&self, width: f32, height: f32) -> NineSlice {
        NineSlice {
            size: Vec2::new(width, height),
            ..self.panel
        }
    }
}

/// The game: how long it has run, and what the HUD shows of it.
#[derive(Resource, Default)]
struct Round {
    seconds: f32,
    score: u32,
    health: f32,
}

/// Everything of the game: it outlives the game screen (the pause screen and the text
/// box show it), so it is removed when the title screen opens.
#[derive(Component)]
struct InGame;
#[derive(Component)]
struct Drifter;
#[derive(Component)]
struct HudPanel;
#[derive(Component)]
struct HealthBar;
#[derive(Component)]
struct Heart;
#[derive(Component)]
struct Score;

/// The screen to open when the fade has covered this one.
#[derive(Resource, Default)]
struct Leaving(Option<Screen>);

/// What the automatic checks look at: everything that happened while the script ran.
#[derive(Resource, Default)]
struct Seen {
    /// The frame the checks run in: just after the script ends.
    check_frame: u32,
    screens: Vec<Screen>,
    /// Every message of the kit, in order.
    messages: Vec<String>,
    /// The level list when a level was chosen: its focus, its scroll, the words in view.
    list: (usize, usize, Vec<String>),
    /// The game's clock when it was paused, and when it went on.
    paused_at: Vec<f32>,
    resumed_at: Vec<f32>,
    clock_stood_still: bool,
    /// The picture of the HUD, read back once in the game.
    hud: Option<Hud>,
    /// The pixels of the frame the fade covered: (the centre and four corners, which
    /// screen was open then).
    covered: Vec<([u32; 5], Screen)>,
    /// The text box: pages, a half-typed page, the first page complete, and whether the
    /// prompt was seen shown and hidden while a page waited.
    pages: usize,
    half_typed: bool,
    first_page: String,
    prompt_on: bool,
    prompt_off: bool,
}

/// Pixels of the HUD, and where its parts were put.
struct Hud {
    /// The panel's four corner texels (which are empty), the rim and the line beside
    /// each, the middle of the top edge (rim, line), and the panel's middle.
    corners: [u32; 4],
    rims: [u32; 4],
    lines: [u32; 4],
    top_edge: [u32; 2],
    middle: u32,
    /// The bar: its first pixel, the last filled one, the first empty one, the last.
    bar: [u32; 4],
    heart: u32,
    /// Where the panel and the score are (their `Transform`s), and how full the bar is.
    panel_at: Vec2,
    score_at: Vec2,
    filled: f32,
}

fn main() {
    println!("screens");
    App::new()
        .add_plugins((Ps2Plugin, UiPlugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(PAPER))
        .insert_resource(Settings {
            music: true,
            volume: 5,
            level: 0,
        })
        .init_resource::<Round>()
        .init_resource::<Leaving>()
        .init_resource::<Seen>()
        // The script's clock: one PAL frame a frame. `checks` hands time back. A player
        // gets the real clock from the start.
        .insert_resource(if bevy_ps2::self_play() {
            TimeUpdateStrategy::ManualDuration(Duration::from_millis(20))
        } else {
            TimeUpdateStrategy::Automatic
        })
        .init_state::<Screen>()
        .add_systems(Startup, setup)
        .add_systems(OnEnter(Screen::Title), (end_game, open_title).chain())
        .add_systems(OnEnter(Screen::Options), open_options)
        .add_systems(OnEnter(Screen::Game), open_game)
        .add_systems(OnEnter(Screen::Paused), open_paused)
        .add_systems(OnExit(Screen::Paused), close_paused)
        .add_systems(OnEnter(Screen::Talk), open_talk)
        .add_systems(
            Update,
            (
                // These work on every screen: they only answer the kit's messages.
                menus,
                fades,
                talk.run_if(in_state(Screen::Talk)),
                // The game itself stands still on every other screen.
                play.run_if(in_state(Screen::Game)),
                watch,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}

/// Presses `button` for two frames and lets go for eight.
fn tap(script: Recording, button: GamepadButton) -> Recording {
    script.hold(button, 2).wait(8)
}

/// What the script does, from the title screen through everything and back.
fn script() -> Recording {
    use GamepadButton::*;
    let mut script = Recording::new().wait(10);
    // Title: up from PLAY goes round to OPTIONS; confirm.
    script = tap(tap(script, DPadUp), South);
    // Options: MUSIC off; VOLUME up for as long as right is held (0.6 s: at once,
    // after 0.4 s and 0.12 s later: three steps); LEVEL opens the list.
    script = tap(tap(script, DPadRight), DPadDown);
    script = script.hold(DPadRight, 30).wait(8);
    script = tap(tap(script, DPadDown), South);
    // The list: down four times with the stick, confirm; ○ leaves the options.
    for _ in 0..4 {
        script = script.stick(0.0, -1.0, 2).wait(8);
    }
    script = tap(tap(script, South), East);
    // Title: PLAY. The fade, and a second of the game.
    script = tap(script, South).wait(90);
    // START pauses; half a second later △ goes back to the game.
    script = tap(script, Start).wait(25);
    script = tap(script, North).wait(10);
    // ✕ in the game opens the text box. After a few letters ✕ shows the whole page,
    // and the prompt blinks for a second; ✕ turns the page; the second page is typed
    // to its end; ✕ closes the box.
    script = tap(script, South).wait(10);
    script = tap(script, South).wait(50);
    script = tap(script, South).wait(110);
    script = tap(script, South).wait(10);
    // START, down to QUIT, confirm: the fade back to the title screen.
    script = tap(tap(tap(script, Start), DPadDown), South);
    script.wait(60)
}

fn setup(
    mut commands: Commands,
    mut display: ResMut<Display>,
    mut controllers: ResMut<Controllers>,
    mut seen: ResMut<Seen>,
) {
    let texture = display.load_texture(32, 16, &art());
    commands.insert_resource(Art {
        // The panel is the right half of the texture; its corners, 4 texels, are drawn
        // at twice their size.
        panel: NineSlice::new(texture, 4, Vec2::ZERO)
            .region((16, 0, 32, 16))
            .scale(2),
        icons: SpriteSheet::grid(texture, 8, 8, 2, 1),
    });
    let script = script();
    seen.check_frame = script.frames() + 5;
    if bevy_ps2::self_play() {
        controllers.play(Port::ONE, script);
    }
}

/// A screen's heading, under the top of the safe area.
fn heading(words: &str) -> impl Bundle {
    (
        Text::new(words, 4, TITLE),
        Anchor::TOP.offset(0.0, -70.0),
        Transform::from_xyz(0.0, 0.0, 6.0),
    )
}

/// A line of help at the bottom of the safe area.
fn hint(words: &str) -> impl Bundle {
    (Text::new(words, 1, PLAIN), Anchor::BOTTOM)
}

fn open_title(mut commands: Commands, mut seen: ResMut<Seen>) {
    seen.screens.push(Screen::Title);
    let here = DespawnOnExit(Screen::Title);
    commands.spawn((here.clone(), heading("SCREENS")));
    commands.spawn((here.clone(), hint("D-PAD: MOVE   X: CHOOSE")));
    // A menu is a point: its first item is there, the others 40 pixels apart below.
    commands
        .spawn((here, Menu::list(40.0), Anchor::CENTRE))
        .with_children(|menu| {
            menu.spawn((Item::Play, MenuItem::button("PLAY")));
            menu.spawn((Item::Options, MenuItem::button("OPTIONS")));
        });
}

fn open_options(
    mut commands: Commands,
    mut seen: ResMut<Seen>,
    settings: Res<Settings>,
    art: Res<Art>,
) {
    seen.screens.push(Screen::Options);
    let here = DespawnOnExit(Screen::Options);
    commands.spawn((here.clone(), heading("OPTIONS")));
    commands.spawn((
        here.clone(),
        hint("LEFT AND RIGHT: CHANGE   /\\ OR O: BACK"),
    ));
    commands
        .spawn((
            here.clone(),
            OptionsMenu,
            Menu::list(40.0),
            Anchor::CENTRE.offset(-130.0, 50.0),
        ))
        .with_children(|menu| {
            menu.spawn((Item::Music, MenuItem::toggle("MUSIC", settings.music)));
            menu.spawn((
                Item::Volume,
                MenuItem::slider("VOLUME", settings.volume, 0, 10),
            ));
            menu.spawn((Item::Level, MenuItem::button("LEVEL")));
            menu.spawn((Item::Back, MenuItem::button("BACK")));
        });
    // The levels: eight of them in a box of three rows. Not active until LEVEL is chosen.
    commands.spawn((
        here.clone(),
        art.panel(230.0, 130.0),
        Anchor::CENTRE.offset(170.0, 10.0),
        Transform::from_xyz(0.0, 0.0, -1.0),
    ));
    let mut list = Menu::list(32.0).rows(3).no_wrap();
    list.active = false;
    list.focus = settings.level;
    commands
        .spawn((here, LevelList, list, Anchor::CENTRE.offset(170.0, 42.0)))
        .with_children(|menu| {
            for name in LEVELS {
                menu.spawn(MenuItem::button(name));
            }
        });
}

/// Opening the game screen: starts a new game, or carries on the one that was paused.
fn open_game(
    mut commands: Commands,
    mut seen: ResMut<Seen>,
    mut round: ResMut<Round>,
    settings: Res<Settings>,
    art: Res<Art>,
    running: Query<(), With<InGame>>,
) {
    seen.screens.push(Screen::Game);
    if !running.is_empty() {
        return;
    }
    *round = Round {
        health: 1.0,
        ..Round::default()
    };
    commands.spawn((
        InGame,
        Drifter,
        Quad {
            size: Vec2::splat(36.0),
            color: Color(255, 232, 150),
        },
        Transform::from_xyz(-200.0, 0.0, 0.0),
    ));
    // The HUD. Top left: a panel, and on it (as its children, placed from its middle)
    // a heart and the health bar.
    let panel = commands
        .spawn((
            InGame,
            HudPanel,
            art.panel(HUD.x, HUD.y),
            Anchor::TOP_LEFT,
            Transform::from_xyz(0.0, 0.0, 3.0),
        ))
        .id();
    commands.spawn((
        Heart,
        art.icons.sprite(0, Vec2::splat(16.0)),
        Parallax::FIXED,
        Transform::from_xyz(-76.0, 0.0, 0.1),
        ChildOf(panel),
    ));
    commands.spawn((
        HealthBar,
        Bar::new(HEALTH_BAR, HEALTH, SPENT),
        Parallax::FIXED,
        Transform::from_xyz(HEALTH_AT, 0.0, 0.1),
        ChildOf(panel),
    ));
    // Top right: the score, which ends at the corner however many digits it has.
    commands.spawn((
        InGame,
        Score,
        Text::new("0", 2, INK),
        TextStyle {
            align: Align::Right,
            valign: VAlign::Top,
            shadow: Some(Color(0, 0, 0)),
            ..TextStyle::default()
        },
        Anchor::TOP_RIGHT,
        Transform::from_xyz(0.0, 0.0, 3.0),
    ));
    // Bottom left: a coin and the level's name beside it.
    commands.spawn((
        InGame,
        art.icons.sprite(1, Vec2::splat(16.0)),
        Anchor::BOTTOM_LEFT,
        Transform::from_xyz(0.0, 0.0, 3.0),
    ));
    commands.spawn((
        InGame,
        Text::new(LEVELS[settings.level], 2, INK),
        TextStyle {
            align: Align::Left,
            valign: VAlign::Bottom,
            ..TextStyle::default()
        },
        Anchor::BOTTOM_LEFT.offset(24.0, 0.0),
        Transform::from_xyz(0.0, 0.0, 3.0),
    ));
}

/// The pause screen: the game's clock stops, and a menu opens over the game.
fn open_paused(
    mut commands: Commands,
    mut seen: ResMut<Seen>,
    mut clock: ResMut<Time<Virtual>>,
    round: Res<Round>,
    art: Res<Art>,
) {
    seen.screens.push(Screen::Paused);
    seen.paused_at.push(round.seconds);
    clock.pause();
    let here = DespawnOnExit(Screen::Paused);
    commands.spawn((
        here.clone(),
        art.panel(340.0, 230.0),
        Anchor::CENTRE,
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));
    commands.spawn((
        here.clone(),
        Text::new("PAUSED", 4, TITLE),
        Anchor::CENTRE.offset(0.0, 60.0),
        Transform::from_xyz(0.0, 0.0, 6.0),
    ));
    commands
        .spawn((
            here,
            Menu::list(40.0),
            Anchor::CENTRE.offset(0.0, -10.0),
            Transform::from_xyz(0.0, 0.0, 6.0),
        ))
        .with_children(|menu| {
            menu.spawn((Item::Resume, MenuItem::button("RESUME")));
            menu.spawn((Item::Quit, MenuItem::button("QUIT TO TITLE")));
        });
}

fn close_paused(mut clock: ResMut<Time<Virtual>>, mut seen: ResMut<Seen>, round: Res<Round>) {
    seen.clock_stood_still = clock.is_paused();
    seen.resumed_at.push(round.seconds);
    clock.unpause();
}

/// The text box: a panel along the bottom of the safe area, and the text on it.
fn open_talk(mut commands: Commands, mut seen: ResMut<Seen>, art: Res<Art>) {
    seen.screens.push(Screen::Talk);
    let here = DespawnOnExit(Screen::Talk);
    let panel = commands
        .spawn((
            here,
            art.panel(560.0, 108.0),
            Anchor::BOTTOM,
            Transform::from_xyz(0.0, 0.0, 5.0),
        ))
        .id();
    // The box's top left corner, from the panel's middle. 50 letters a second.
    commands.spawn((
        TextBox::new(STORY, 50.0, TALK_LINES).prompt(PROMPT),
        Text::new("", 2, INK),
        TextStyle {
            align: Align::Left,
            valign: VAlign::Top,
            wrap: TALK_WIDTH,
            ..TextStyle::default()
        },
        Parallax::FIXED,
        Transform::from_xyz(-(TALK_WIDTH as f32) / 2.0, 42.0, 0.1),
        ChildOf(panel),
    ));
}

/// The game's entities go when the title screen opens.
fn end_game(mut commands: Commands, running: Query<Entity, With<InGame>>) {
    for entity in &running {
        commands.entity(entity).despawn();
    }
}

/// Answers the menus' messages.
#[allow(clippy::too_many_arguments)]
fn menus(
    mut chosen: MessageReader<MenuChosen>,
    mut changed: MessageReader<MenuChanged>,
    mut back: MessageReader<MenuBack>,
    items: Query<&Item>,
    texts: Query<&Text>,
    mut all_menus: Query<(&mut Menu, &Children, Has<OptionsMenu>, Has<LevelList>)>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    mut settings: ResMut<Settings>,
    mut fade: ResMut<Fade>,
    mut leaving: ResMut<Leaving>,
    mut seen: ResMut<Seen>,
) {
    // Hands the controller from the options to the list of levels, or back.
    let mut to_list = None;
    for message in changed.read() {
        let item = items.get(message.item).ok();
        seen.messages
            .push(format!("changed {item:?} {}", message.value));
        match item {
            Some(Item::Music) => settings.music = message.value == 1,
            Some(Item::Volume) => settings.volume = message.value,
            _ => {}
        }
    }
    for message in chosen.read() {
        let Ok(item) = items.get(message.item) else {
            // An item without a purpose of its own: one of the levels.
            seen.messages.push(format!("chose level {}", message.index));
            settings.level = message.index;
            if let Ok((menu, children, ..)) = all_menus.get(message.menu) {
                let words = children.iter().filter_map(|child| texts.get(child).ok());
                seen.list = (
                    menu.focus,
                    menu.scroll,
                    words
                        .filter(|text| !text.text.is_empty())
                        .map(|text| text.text.clone())
                        .collect(),
                );
            }
            to_list = Some(false);
            continue;
        };
        seen.messages
            .push(format!("chose {item:?} {}", message.index));
        match item {
            Item::Options => next.set(Screen::Options),
            Item::Back => next.set(Screen::Title),
            Item::Resume => next.set(Screen::Game),
            Item::Level => to_list = Some(true),
            // Into the game and out of it: behind a fade. The menu stops listening.
            Item::Play | Item::Quit => {
                leaving.0 = Some(if *item == Item::Play {
                    Screen::Game
                } else {
                    Screen::Title
                });
                fade.start(CURTAIN, FADE);
                if let Ok((mut menu, ..)) = all_menus.get_mut(message.menu) {
                    menu.active = false;
                }
            }
            _ => {}
        }
    }
    for message in back.read() {
        let in_list = all_menus.get(message.menu).is_ok_and(|(.., list)| list);
        seen.messages.push(format!("back {:?}", screen.get()));
        match screen.get() {
            Screen::Options if in_list => to_list = Some(false),
            Screen::Options => next.set(Screen::Title),
            Screen::Paused => next.set(Screen::Game),
            _ => {}
        }
    }
    if let Some(to_list) = to_list {
        for (mut menu, _, options, list) in &mut all_menus {
            if options {
                menu.active = !to_list;
            } else if list {
                menu.active = to_list;
            }
        }
    }
}

/// Swaps the screen behind the fade at the moment it is covered.
fn fades(
    mut covered: MessageReader<FadeCovered>,
    mut finished: MessageReader<FadeFinished>,
    mut leaving: ResMut<Leaving>,
    mut next: ResMut<NextState<Screen>>,
    screen: Res<State<Screen>>,
    display: Res<Display>,
    mut seen: ResMut<Seen>,
) {
    for _ in covered.read() {
        seen.messages.push("covered".into());
        // The frame on the TV now is the one the fade covered.
        let snap = Snapshot::take(&display.screen);
        let (right, bottom) = (snap.width - 1, snap.height - 1);
        seen.covered.push((
            [
                snap.pixel(snap.width / 2, snap.height / 2),
                snap.pixel(0, 0),
                snap.pixel(right, 0),
                snap.pixel(0, bottom),
                snap.pixel(right, bottom),
            ],
            *screen.get(),
        ));
        if let Some(screen) = leaving.0.take() {
            next.set(screen);
        }
    }
    for _ in finished.read() {
        seen.messages.push("fade over".into());
    }
}

/// The text box is done: back to the game.
fn talk(
    mut finished: MessageReader<TextBoxFinished>,
    mut next: ResMut<NextState<Screen>>,
    mut seen: ResMut<Seen>,
    boxes: Query<(&TextBox, &Text, &Children)>,
    prompts: Query<&Text, Without<TextBox>>,
) {
    for _ in finished.read() {
        seen.messages.push("text box finished".into());
        next.set(Screen::Game);
    }
    // For the checks: what the box shows while it types and while it waits.
    let Ok((text_box, text, children)) = boxes.single() else {
        return;
    };
    seen.pages = text_box.pages();
    if text_box.page() == 0 && !text_box.waiting() && !text.text.is_empty() {
        seen.half_typed = true;
    }
    if text_box.page() == 0 && text_box.waiting() {
        if seen.first_page != text.text {
            seen.first_page = text.text.clone();
        }
        let shown = children
            .iter()
            .filter_map(|child| prompts.get(child).ok())
            .any(|prompt| prompt.text == PROMPT);
        seen.prompt_on |= shown;
        seen.prompt_off |= !shown;
    }
}

/// The game: the square drifts, the score counts up and the health down. START pauses;
/// ✕ opens the text box.
#[allow(clippy::too_many_arguments)]
fn play(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    fade: Res<Fade>,
    mut round: ResMut<Round>,
    mut next: ResMut<NextState<Screen>>,
    mut squares: Query<&mut Transform, With<Drifter>>,
    mut bars: Query<&mut Bar, With<HealthBar>>,
    mut scores: Query<&mut Text, With<Score>>,
) {
    round.seconds += time.delta_secs();
    for mut at in &mut squares {
        at.translation.x = 200.0 * ps2_rt::float::sin(round.seconds * 0.9);
        at.translation.y = 70.0 * ps2_rt::float::sin(round.seconds * 1.8);
    }
    // A tenth of the health goes every half second, down to a tenth.
    let lost = (round.seconds * 2.0) as u32;
    round.health = (10 - lost.min(9)) as f32 / 10.0;
    round.score = (round.seconds * 10.0) as u32;
    // Only written when they differ: a write is what makes the plugin redraw them.
    if let Ok(mut bar) = bars.single_mut()
        && bar.value != round.health
    {
        bar.value = round.health;
    }
    if let Ok(mut text) = scores.single_mut() {
        let shown = format!("{}", round.score);
        if text.text != shown {
            text.text = shown;
        }
    }
    // Not while the fade into the game is still clearing.
    if fade.active() {
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    if gamepad.just_pressed(GamepadButton::Start) {
        next.set(Screen::Paused);
    } else if gamepad.just_pressed(GamepadButton::South) {
        next.set(Screen::Talk);
    }
}

/// For the checks: reads the HUD back from the picture, once, a second into the game.
#[allow(clippy::too_many_arguments)]
fn watch(
    stats: Res<FrameStats>,
    display: Res<Display>,
    round: Res<Round>,
    screen: Res<State<Screen>>,
    panels: Query<&Transform, With<HudPanel>>,
    scores: Query<&Transform, With<Score>>,
    bars: Query<&Bar, With<HealthBar>>,
    mut seen: ResMut<Seen>,
    mut last: Local<(f32, u32)>,
) {
    if stats.frame > seen.check_frame || seen.hud.is_some() || *screen.get() != Screen::Game {
        return;
    }
    // The picture on the TV is the one of the frame before: wait for a frame after
    // one in which the bar did not change.
    let (health_before, frames) = *last;
    let frames = if health_before == round.health {
        frames + 1
    } else {
        0
    };
    *last = (round.health, frames);
    let (Ok(panel), Ok(score), Ok(bar)) = (panels.single(), scores.single(), bars.single()) else {
        return;
    };
    if round.seconds < 1.0 || frames < 2 {
        return;
    }
    let snap = Snapshot::take(&display.screen);
    let px = |x: i32, y: i32| snap.pixel(x as u32, y as u32) & 0x00FF_FFFF;
    // The panel's sides on screen: (0, 0) is the top left there, and y runs down.
    let (left, top) = (
        (320.0 + panel.translation.x - HUD.x / 2.0) as i32,
        (snap.height as f32 / 2.0 - panel.translation.y - HUD.y / 2.0) as i32,
    );
    let (right, bottom) = (left + HUD.x as i32 - 1, top + HUD.y as i32 - 1);
    // A texel of a corner is two pixels: the rim is the texel beside the corner
    // texel, and the line is one texel further in, diagonally.
    let corner = |x: i32, y: i32, dx: i32, dy: i32| {
        (px(x, y), px(x + 2 * dx, y), px(x + 2 * dx, y + 2 * dy))
    };
    let all = [
        corner(left, top, 1, 1),
        corner(right, top, -1, 1),
        corner(left, bottom, 1, -1),
        corner(right, bottom, -1, -1),
    ];
    let middle_x = left + HUD.x as i32 / 2;
    let bar_left = middle_x + HEALTH_AT as i32 - HEALTH_BAR.x as i32 / 2;
    let bar_y = top + HUD.y as i32 / 2;
    let filled = bar.filled() as i32;
    seen.hud = Some(Hud {
        corners: all.map(|(corner, ..)| corner),
        rims: all.map(|(_, rim, _)| rim),
        lines: all.map(|(.., line)| line),
        top_edge: [px(middle_x, top + 1), px(middle_x, top + 2)],
        // Between the heart and the bar.
        middle: px(left + 40, bar_y),
        bar: [
            px(bar_left, bar_y),
            px(bar_left + filled - 1, bar_y),
            px(bar_left + filled, bar_y),
            px(bar_left + HEALTH_BAR.x as i32 - 1, bar_y),
        ],
        // The heart is 16 pixels at 76 left of the panel's middle; its texel (3, 3).
        heart: px(middle_x - 76 - 8 + 7, bar_y - 8 + 7),
        panel_at: panel.translation.truncate(),
        score_at: score.translation.truncate(),
        filled: bar.filled(),
    });
}

/// Runs once, just after the script has ended.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    screen: Res<State<Screen>>,
    settings: Res<Settings>,
    safe: Res<SafeArea>,
    fade: Res<Fade>,
    seen: Res<Seen>,
    menus: Query<&Menu>,
    lines: Query<&Text, With<MenuItem>>,
    running: Query<(), With<InGame>>,
    mut clock: ResMut<TimeUpdateStrategy>,
) {
    if stats.frame != seen.check_frame || !bevy_ps2::self_play() {
        return;
    }
    *clock = TimeUpdateStrategy::Automatic;
    let mut t = Checks::new();
    let rgb = |pixel: u32| pixel & 0x00FF_FFFF;
    println!("screens opened: {:?}", seen.screens);
    println!("messages: {:?}", seen.messages);
    println!(
        "music {}, volume {}, level {}; list {:?}",
        settings.music, settings.volume, settings.level, seen.list
    );

    // Menus.
    use Screen::*;
    t.check(
        "the script passed through every screen in order",
        seen.screens
            == [
                Title, Options, Title, Game, Paused, Game, Talk, Game, Paused, Title,
            ],
    );
    t.check(
        "every choice, change and step back was reported, in order",
        seen.messages
            == [
                // Up from PLAY wrapped round to OPTIONS, the second item.
                "chose Options 1",
                "changed Some(Music) 0",
                "changed Some(Volume) 6",
                "changed Some(Volume) 7",
                "changed Some(Volume) 8",
                "chose Level 2",
                "chose level 4",
                "back Options",
                "chose Play 0",
                "covered",
                "fade over",
                "back Paused",
                "text box finished",
                "chose Quit 1",
                "covered",
                "fade over",
            ],
    );
    t.check(
        "the toggle, the slider and the list set the options",
        !settings.music && settings.volume == 8 && settings.level == 4,
    );
    t.check(
        "a held direction repeated after a delay: three steps in 0.6 s",
        seen.messages
            .iter()
            .filter(|message| message.starts_with("changed Some(Volume)"))
            .count()
            == 3,
    );
    t.check(
        "the list scrolled to keep the focus in view: three of eight levels shown",
        seen.list
            == (
                4,
                2,
                vec!["HARBOUR".into(), "ROOFTOPS".into(), "* FOUNDRY *".into()],
            ),
    );
    t.check(
        "it ends on the title screen with the focus on PLAY",
        *screen.get() == Title
            && menus.iter().count() == 1
            && menus.iter().all(|menu| menu.focus == 0 && menu.active)
            && lines.iter().any(|text| text.text == "* PLAY *")
            && lines.iter().any(|text| text.text == "OPTIONS"),
    );
    // The title screen's heading, two menu items and the hint; no fade, no game.
    println!(
        "{} texts, {} sprites, {} quads",
        stats.texts, stats.sprites, stats.quads
    );
    t.check(
        "a closed screen, the game and the fade leave nothing behind",
        (stats.texts, stats.sprites, stats.quads) == (4, 0, 0)
            && running.is_empty()
            && !fade.active(),
    );

    // Pause.
    println!(
        "paused at {:?}, resumed at {:?}",
        seen.paused_at, seen.resumed_at
    );
    t.check(
        "the game stood still while it was paused, and its clock too",
        seen.paused_at.len() == 2
            && seen.paused_at == seen.resumed_at
            && seen.clock_stood_still
            && seen.paused_at[0] > 1.0
            && seen.paused_at[1] > seen.paused_at[0],
    );

    // The HUD.
    let (half_w, half_h) = (320.0, display.screen.height as f32 / 2.0);
    match &seen.hud {
        Some(hud) => {
            println!(
                "panel at {}, score at {}, bar filled {}: {:x?}",
                hud.panel_at, hud.score_at, hud.filled, hud.bar
            );
            t.check(
                "the panel is in the top left corner of the safe area",
                hud.panel_at
                    == Vec2::new(
                        -half_w + safe.x + HUD.x / 2.0,
                        half_h - safe.y - HUD.y / 2.0,
                    ),
            );
            t.check(
                "the score ends in the top right corner of the safe area",
                hud.score_at == Vec2::new(half_w - safe.x, half_h - safe.y),
            );
            t.check(
                "nine-slice: the four corner texels are empty",
                hud.corners.iter().all(|pixel| *pixel == rgb(PAPER.pixel())),
            );
            t.check(
                "nine-slice: each corner shows its own corner of the picture",
                hud.rims.iter().all(|pixel| *pixel == rgb(RIM))
                    && hud.lines.iter().all(|pixel| *pixel == rgb(LINE)),
            );
            t.check(
                "nine-slice: the edge between two corners is stretched, the middle filled",
                hud.top_edge == [rgb(RIM), rgb(LINE)] && hud.middle == rgb(FILL),
            );
            t.check(
                "the bar is filled as far as the health says, to the pixel",
                hud.filled == 112.0
                    && hud.bar
                        == [
                            rgb(HEALTH.pixel()),
                            rgb(HEALTH.pixel()),
                            rgb(SPENT.pixel()),
                            rgb(SPENT.pixel()),
                        ],
            );
            t.check("the icon is a frame of the sheet", hud.heart == rgb(HEART));
        }
        None => t.check("the HUD was read back", false),
    }

    // The fade.
    println!("covered: {:x?}", seen.covered);
    t.check(
        "the fade covered the whole screen in its colour, twice",
        seen.covered.len() == 2
            && seen.covered.iter().all(|(pixels, _)| {
                pixels
                    .iter()
                    .all(|pixel| rgb(*pixel) == rgb(CURTAIN.pixel()))
            }),
    );
    t.check(
        "the screen was swapped only once it was covered",
        seen.covered
            .iter()
            .map(|(_, screen)| *screen)
            .eq([Title, Paused]),
    );

    // The text box.
    println!("{} pages; the first: {:?}", seen.pages, seen.first_page);
    let first: Vec<&str> = seen.first_page.split('\n').collect();
    t.check(
        "the text box broke the text into two pages of three lines",
        seen.pages == 2
            && first.len() == TALK_LINES
            && first.iter().all(|line| {
                !line.is_empty() && line.len() * 16 <= TALK_WIDTH as usize && !line.ends_with(' ')
            })
            && STORY.starts_with(&first.join(" ")),
    );
    t.check(
        "it typed letter by letter, and the prompt blinked while the page waited",
        seen.half_typed && seen.prompt_on && seen.prompt_off,
    );
    t.report(); // the test runner stops here; the menus are yours from now on
}
