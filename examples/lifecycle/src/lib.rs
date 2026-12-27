//! Lifecycle: how a game's code runs, written down by the game itself.
//!
//! A tiny game with states (title, playing, paused, over). Every system, state schedule,
//! hook and observer in it adds one line to a [`Log`] when it runs, so the log of a frame
//! is the order in which things ran in that frame. The screen shows two of those lists:
//! on the left the last frame in which a state changed, on the right the frame before
//! this one. The checks compare the lists of chosen frames with what they must be.
//!
//! What to look for, and where it is in this file:
//!
//! - **Once, at the start**: [`load`] then [`build`] in `Startup` (`.chain()` gives the
//!   order), `PreStartup` before them and `PostStartup` after. `OnEnter` of the first
//!   state runs before all three.
//! - **Every frame**: `First`, `PreUpdate`, the state changes, `FixedUpdate`, `Update`,
//!   `PostUpdate`, `Last`. In `Update` three sets run in a fixed order ([`Order`]).
//! - **States**: [`Game`], its sub-state [`Play`] (running or paused) and the computed
//!   state [`Menus`]. `OnExit`, `OnTransition` and `OnEnter` run when a state changes;
//!   `in_state` lets a system run in one state only. A state asked for in `Update` is
//!   there the next frame ([`menus`]); one asked for in `PreUpdate` the same frame
//!   ([`pause_button`]).
//! - **Things that come and go**: a [`Star`] is spawned with commands by [`press`], which
//!   cannot see it yet. Its `on_add` hook and the observer [`star_arrived`] run when the
//!   commands are carried out; [`welcome`], later in the frame, finds it with
//!   `Added<Star>`. Stars carry `DespawnOnExit(Game::Playing)`: they go with the state,
//!   the `on_remove` hook runs, and [`farewell`] reads `RemovedComponents<Star>`.
//! - **Messages**: [`press`] writes [`Caught`]. [`count`], which runs after it, reads it in
//!   the same frame; [`early_reader`], which runs before it, the frame after.
//! - **Pausing**: the sets `Order::Input` and `Order::Rules` stop, the rest goes on; the
//!   game's clock (`Time<Virtual>`) is paused, so what the engine moves stands still.
//! - **The engine's own work**: the controller is read before `PreUpdate`; tweens and
//!   `Rotate` move things after `Update` (a system in `Update` sees last frame's place,
//!   [`after_transforms`] this frame's); overlaps are found after that, so
//!   `OverlapStarted` is read in `Update` the frame after; drawing is in `Last`.
//! - **Ordering against the engine**: [`Ps2Systems`] names the engine's systems.
//!   [`follow_mover`] runs `.after(Ps2Systems::Jobs)` and sees where the tween put the
//!   square in this frame; [`hits_now`] runs `.after(Ps2Systems::LateJobs)` and reads
//!   `OverlapStarted` in the frame of the overlap; [`pad_early`] and [`pad_read`] sit on
//!   either side of `Ps2Systems::ReadInput`, [`count_drawn`] and [`end_frame`] after
//!   `Ps2Systems::Draw` and `Ps2Systems::Present`.
//!
//! START: begin, pause, resume, back to the title. ✕: catch a star (three end the game).
//! On the title: □ asks for the state the game is already in with `set`, △ with
//! `set_if_different`. (Keyboard, on the web and in the PC's window: Enter, Space, C, F.)
//!
//! For the first frames a [`Recording`] presses the buttons, and at frame [`CHECK_FRAME`]
//! the checks run. In the PC's window and on the web page the game is the player's from
//! the first frame; F1 (or "Play by itself" on the page) starts it again with the
//! recording.
//!
//! The guide to all of this is `docs/lifecycle/`.
#![no_std]
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::tween::Rotation;
use bevy_ps2::{
    Align, ClearColor, Clock, Collider, Color, Controllers, DisplaySettings, FrameStats,
    OverlapStarted, Port, Ps2Plugin, Ps2Systems, Quad, Recording, Repeat, Rotate, Text, TextStyle,
    Tween, VAlign,
};
use bevy_state::prelude::*;
use bevy_time::{Real, Time, Timer, TimerMode, Virtual};
use bevy_transform::TransformSystems;
use bevy_transform::components::{GlobalTransform, Transform};
use core::fmt::Write;
use core::time::Duration;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const PAPER: Color = Color(20, 24, 44);
const BRIGHT: Color = Color(255, 232, 150);
const PLAIN: Color = Color(170, 178, 220);
/// Frame at which the checks run; a recording presses the buttons until then.
const CHECK_FRAME: u32 = 80;
/// The longest line a column of the screen shows.
const COLUMN: usize = 38;
/// Lines of a list the screen shows.
const ROWS: usize = 28;
/// Stars that end the game.
const ENOUGH: u32 = 3;

// --- States -----------------------------------------------------------------------------

/// Which part of the game is on.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Title,
    Playing,
    Over,
}

/// A sub-state: it exists only while the game is `Game::Playing`. Pausing changes this
/// one, so `Game::Playing` is never left by a pause and what belongs to it stays.
#[derive(SubStates, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[source(Game = Game::Playing)]
enum Play {
    #[default]
    Running,
    Paused,
}

/// A computed state: there while the game is on the title or on the last screen.
/// Nobody sets it; Bevy works it out from [`Game`] whenever that changes, or is set again.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Menus;

impl ComputedStates for Menus {
    type SourceStates = Game;
    /// Going from one menu to the other leaves `Menus` as it is. (Bevy's own choice is
    /// `true`: `OnExit(Menus)` and `OnEnter(Menus)` would then run every time `Game` is
    /// set, even to a state that keeps `Menus` the same.)
    const ALLOW_SAME_STATE_TRANSITIONS: bool = false;

    fn compute(game: Game) -> Option<Menus> {
        matches!(game, Game::Title | Game::Over).then_some(Menus)
    }
}

/// The three steps of `Update`, always in this order.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Order {
    /// What the player asked for.
    Input,
    /// What follows from it.
    Rules,
    /// What is shown. This one also runs while the game is paused.
    Show,
}

// --- Components, messages, events, resources ---------------------------------------------

/// A star the player caught. The hooks run at the very moment the component is put on
/// an entity or taken off it, whoever does that.
#[derive(Component)]
#[component(on_add = star_added, on_remove = star_removed)]
struct Star;

/// The square that slides along the bottom, moved by the engine's tweens.
#[derive(Component)]
struct Mover;

/// Keeps to the mover, as a camera of the game's own would: see [`follow_mover`].
#[derive(Component)]
struct Follower;

/// On the mover and the catcher: what gets a `Rotate` after the first star.
#[derive(Component)]
struct Turns;

/// The ring the stars land in: a collider, so that the engine finds the overlap.
#[derive(Component)]
struct Catcher;

/// Which text of the screen an entity is.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Hud {
    /// The state and the score, at the top.
    Status,
    /// The headings of the two lists.
    Change,
    Frame,
    /// A line of the left list (the last frame in which a state changed).
    ChangeLine(usize),
    /// A line of the right list (the frame before this one).
    FrameLine(usize),
}

/// A message: "the player caught a star". Whoever cares reads it.
#[derive(Message)]
struct Caught;

/// A message written whether the game runs or not, with the frame it was written in:
/// two of them are sent while the game is paused, to see how long they are kept.
#[derive(Message)]
struct Whisper(u32);

/// An event for an observer: "the score went up". The observer runs when the command
/// that triggers it is carried out, not when a schedule comes round to it.
#[derive(Event)]
struct Scored;

#[derive(Resource, Default)]
struct Score(u32);

/// Rings once for every half second of the game's time.
#[derive(Resource)]
struct HalfSecond(Timer);

/// Made by a `Startup` system, to show what is there when.
#[derive(Resource)]
struct Palette {
    star: Color,
}

/// What ran, in the order it ran.
#[derive(Resource)]
struct Log {
    /// The number of the frame being worked on: 0 is the first.
    frame: u32,
    /// This frame so far.
    now: Vec<&'static str>,
    /// The whole of the frame before.
    last: Vec<&'static str>,
    /// The whole of the last frame in which a state changed, and which frame that was.
    change: Vec<&'static str>,
    change_frame: u32,
    /// A state schedule ran in this frame.
    changed: bool,
    /// The texts on screen must be written again.
    redraw: bool,
    /// Every line of the frames before [`CHECK_FRAME`], for the checks.
    kept: Vec<(u32, &'static str)>,
}

impl Log {
    /// Room for everything, so that nothing is allocated while the game runs.
    fn new() -> Log {
        Log {
            frame: 0,
            now: Vec::with_capacity(64),
            last: Vec::with_capacity(64),
            change: Vec::with_capacity(64),
            change_frame: 0,
            changed: false,
            redraw: true,
            kept: Vec::with_capacity(2048),
        }
    }

    /// Writes down that something ran.
    fn note(&mut self, what: &'static str) {
        if self.now.len() < self.now.capacity() {
            self.now.push(what);
        }
        if self.frame < CHECK_FRAME && self.kept.len() < self.kept.capacity() {
            self.kept.push((self.frame, what));
        }
    }

    /// The same for a state's schedule: the frame is one to show on the left.
    fn state(&mut self, what: &'static str) {
        self.changed = true;
        self.note(what);
    }

    /// What ran in a frame, in order.
    fn of(&self, frame: u32) -> impl Iterator<Item = &'static str> + '_ {
        let kept = self.kept.iter().filter(move |(at, _)| *at == frame);
        kept.map(|(_, what)| *what)
    }

    /// The place of a line in a frame's list.
    fn place(&self, frame: u32, what: &str) -> Option<usize> {
        self.of(frame).position(|line| line == what)
    }
}

/// Numbers the checks look at that are not an order.
#[derive(Resource, Default)]
struct Facts {
    /// `Gamepad` entities a `Startup` system found, and the first `Update` found.
    gamepads_at_startup: usize,
    gamepads_in_first_update: usize,
    /// For each frame: how far `Time` moved, and `Time<Real>`.
    deltas: Vec<(Duration, Duration)>,
    /// The frames in which the half-second timer rang.
    rang: Vec<u32>,
    /// Frames in which `FixedUpdate` ran.
    fixed: Vec<u32>,
    /// The mover's x as `Update` saw it and as [`after_transforms`] saw it, by frame.
    seen: Vec<(u32, f32, f32)>,
    /// Frames in which [`before_jobs`] found the mover where `Update` had seen it.
    not_moved_yet: u32,
    /// Frames in which the follower, placed by [`follow_mover`], was where the mover
    /// was when the frame's transforms had been passed down.
    followed: u32,
    /// The frames in which START was "just pressed" for a system before the engine
    /// read the controller, and for one after.
    start_before_read: Vec<u32>,
    start_after_read: Vec<u32>,
    /// The [`Whisper`]s the rules heard: the frame heard in, the frame written in.
    heard: Vec<(u32, u32)>,
    /// Quads the engine had drawn when [`count_drawn`] ran, by frame.
    drawn: Vec<u32>,
    /// Frames in which the engine had shown the picture when [`end_frame`] ran.
    shown: u32,
    /// Frames in which the mover's `GlobalTransform` was its `Transform` after transforms.
    settled: u32,
    /// With a `Rotate` on the mover: frames watched, and frames in which the rotation
    /// was the tween's to the bit (the tween ran after `Rotate`).
    turned: u32,
    tween_last: u32,
    /// How far the catcher, with only a `Rotate`, has turned.
    catcher_turn: f32,
    /// Stars `press` counted in the frame it asked for one, each time.
    counted_by_press: Vec<usize>,
    /// Stars still there when `OnExit(Game::Playing)` ran.
    stars_at_exit: usize,
    /// Stars and movers alive in the last frame of the pause.
    kept_through_pause: usize,
    /// `Caught` messages a reader got that had not run before the game was over.
    late_reader: usize,
    /// Quads the engine drew in the frame before each frame.
    quads: Vec<u32>,
    /// In the title's frames: how often `left` ran before `right`, and how often after.
    left_first: u32,
    right_first: u32,
    left_ran: bool,
}

fn main() {
    println!("lifecycle");
    App::new()
        // (A clock that steps one TV frame per update: every run is the same.)
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..DisplaySettings::default()
        })
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        // Resources that state schedules use are made here, not in `Startup`: the first
        // state's `OnEnter` runs before `Startup`.
        .insert_resource(ClearColor(PAPER))
        .insert_resource(Log::new())
        .insert_resource(Facts::default())
        .insert_resource(Score::default())
        .insert_resource(HalfSecond(Timer::new(
            Duration::from_millis(500),
            TimerMode::Repeating,
        )))
        .init_state::<Game>()
        .add_sub_state::<Play>()
        .add_computed_state::<Menus>()
        .add_message::<Caught>()
        .add_message::<Whisper>()
        .add_observer(star_arrived)
        .add_observer(cheer)
        // Once, before the first frame.
        .add_systems(PreStartup, says("PreStartup"))
        .add_systems(Startup, (load, build).chain())
        .add_systems(PostStartup, ready)
        // When a state changes.
        .add_systems(OnEnter(Game::Title), open_title)
        .add_systems(OnExit(Game::Title), marks("OnExit(Game::Title)"))
        .add_systems(OnEnter(Game::Playing), start_round)
        .add_systems(OnExit(Game::Playing), end_round)
        .add_systems(OnEnter(Game::Over), open_over)
        .add_systems(OnExit(Game::Over), marks("OnExit(Game::Over)"))
        .add_systems(OnEnter(Play::Running), marks("OnEnter(Play::Running)"))
        .add_systems(OnExit(Play::Running), marks("OnExit(Play::Running)"))
        .add_systems(OnEnter(Play::Paused), pause_clock)
        .add_systems(OnExit(Play::Paused), resume_clock)
        .add_systems(OnEnter(Menus), marks("OnEnter(Menus)"))
        .add_systems(OnExit(Menus), marks("OnExit(Menus)"))
        .add_systems(
            OnTransition {
                exited: Game::Title,
                entered: Game::Playing,
            },
            marks("OnTransition(Title -> Playing)"),
        )
        .add_systems(
            OnTransition {
                exited: Game::Playing,
                entered: Game::Over,
            },
            marks("OnTransition(Playing -> Over)"),
        )
        .add_systems(
            OnTransition {
                exited: Game::Over,
                entered: Game::Title,
            },
            marks("OnTransition(Over -> Title)"),
        )
        // Every frame.
        .add_systems(First, (first, checks).chain())
        // On either side of the engine's reading of the controller.
        .add_systems(
            First,
            (
                pad_early.before(Ps2Systems::ReadInput),
                pad_read.after(Ps2Systems::ReadInput),
            ),
        )
        .add_systems(PreUpdate, pause_button)
        .add_systems(FixedUpdate, fixed)
        // The three steps of `Update` in order; the first two only while the game runs.
        .configure_sets(Update, (Order::Input, Order::Rules, Order::Show).chain())
        .configure_sets(
            Update,
            (Order::Input, Order::Rules).run_if(in_state(Play::Running)),
        )
        .add_systems(
            Update,
            (
                always.before(Order::Input),
                menus
                    .after(always)
                    .before(Order::Input)
                    .run_if(in_state(Menus)),
                // No order between these two: Bevy may run either first.
                (left, right).run_if(in_state(Game::Title)),
                (early_reader, press).chain().in_set(Order::Input),
                (
                    count,
                    welcome,
                    twinkle.run_if(any_with_component::<Star>),
                    half_seconds,
                )
                    .chain()
                    .in_set(Order::Rules),
                ear.in_set(Order::Rules),
                (hits, farewell, late_reader, watch, hud)
                    .chain()
                    .in_set(Order::Show),
            ),
        )
        .add_systems(
            PostUpdate,
            after_transforms.after(TransformSystems::Propagate),
        )
        // Ordered against the engine's own work, by name.
        .add_systems(
            PostUpdate,
            (
                before_jobs.before(Ps2Systems::Jobs),
                // Where a camera of the game's own goes: after everything the engine
                // moves, before transforms are passed down to children.
                follow_mover
                    .after(Ps2Systems::Jobs)
                    .before(TransformSystems::Propagate),
                // After the engine has found this frame's overlaps.
                hits_now.after(Ps2Systems::LateJobs).after(after_transforms),
            ),
        )
        .add_systems(
            Last,
            (
                count_drawn.after(Ps2Systems::Draw),
                end_frame.after(Ps2Systems::Present),
            ),
        )
        .run();
}

/// A system that only writes its name down.
fn says(what: &'static str) -> impl Fn(ResMut<Log>) {
    move |mut log: ResMut<Log>| log.note(what)
}

/// The same for a schedule of a state.
fn marks(what: &'static str) -> impl Fn(ResMut<Log>) {
    move |mut log: ResMut<Log>| log.state(what)
}

/// True if the button went down in this frame on any controller.
fn pressed(gamepads: &Query<&Gamepad>, button: GamepadButton) -> bool {
    gamepads.iter().any(|pad| pad.just_pressed(button))
}

// --- Once, at the start -------------------------------------------------------------------

/// The first `Startup` system: what the others need.
fn load(
    mut commands: Commands,
    mut controllers: ResMut<Controllers>,
    gamepads: Query<&Gamepad>,
    mut log: ResMut<Log>,
    mut facts: ResMut<Facts>,
) {
    log.note("Startup: load");
    // The engine has not read a controller yet: there is no `Gamepad` to find.
    facts.gamepads_at_startup = gamepads.iter().count();
    // A resource made with commands is there once the commands are carried out: after
    // this system, before `build`, because the two are chained.
    commands.insert_resource(Palette {
        star: Color(255, 220, 90),
    });
    if bevy_ps2::self_play() {
        controllers.play(Port::ONE, script());
    }
}

/// The second: it can use what `load` made.
fn build(mut commands: Commands, palette: Res<Palette>, mut log: ResMut<Log>) {
    log.note("Startup: build (has what load made)");
    let column = |hud: Hud, x: f32, y: f32, scale: i32| {
        (
            hud,
            Text::new("", scale, if scale > 1 { palette.star } else { PLAIN }),
            TextStyle {
                align: Align::Left,
                valign: VAlign::Top,
                ..TextStyle::default()
            },
            Transform::from_xyz(x, y, 1.0),
        )
    };
    commands.spawn(column(Hud::Status, -304.0, 212.0, 2));
    commands.spawn(column(Hud::Change, -304.0, 176.0, 1));
    commands.spawn(column(Hud::Frame, 8.0, 176.0, 1));
    for row in 0..ROWS {
        let y = 160.0 - 11.0 * row as f32;
        commands.spawn(column(Hud::ChangeLine(row), -304.0, y, 1));
        commands.spawn(column(Hud::FrameLine(row), 8.0, y, 1));
    }
}

/// `PostStartup`: everything `Startup` spawned is there.
fn ready(huds: Query<&Hud>, mut log: ResMut<Log>) {
    log.note(if huds.iter().count() == 3 + 2 * ROWS {
        "PostStartup: Startup's entities exist"
    } else {
        "PostStartup: nothing spawned yet"
    });
}

/// What the recording presses, and in which frame.
fn script() -> Recording {
    use GamepadButton::{North, South, Start, West};
    let presses = [
        (4, North),  // the same state again, with `set_if_different`
        (6, West),   // the same state again, with `set`
        (10, Start), // begin
        (20, South), // a star
        (30, Start), // pause
        (40, Start), // resume
        (50, South),
        (60, South), // the third star: over
        (70, Start), // back to the title
    ];
    let mut recording = Recording::new();
    for (frame, button) in presses {
        let gap = frame - recording.frames();
        recording = recording.wait(gap).hold(button, 1);
    }
    recording.wait(1)
}

// --- When a state changes -----------------------------------------------------------------

/// `OnEnter(Game::Title)`: the title's text, which goes when the title is left.
fn open_title(mut commands: Commands, palette: Option<Res<Palette>>, mut log: ResMut<Log>) {
    log.state("OnEnter(Game::Title)");
    // The first time this runs is before `Startup`: what `Startup` makes is not there.
    log.note(if palette.is_some() {
        "  Startup's resource is there"
    } else {
        "  Startup's resource is NOT there yet"
    });
    commands.spawn((
        DespawnOnExit(Game::Title),
        Text::new("START: PLAY", 2, BRIGHT),
        Transform::from_xyz(0.0, -190.0, 1.0),
    ));
}

/// `OnEnter(Game::Playing)`: a new round. Everything spawned here goes with the state.
fn start_round(
    mut commands: Commands,
    mut score: ResMut<Score>,
    mut half: ResMut<HalfSecond>,
    mut log: ResMut<Log>,
) {
    log.state("OnEnter(Game::Playing)");
    score.0 = 0;
    half.0.reset();
    let (left, right) = (
        Vec3::new(-250.0, -190.0, 0.0),
        Vec3::new(250.0, -190.0, 0.0),
    );
    commands.spawn((
        Mover,
        Turns,
        DespawnOnExit(Game::Playing),
        Quad {
            size: Vec2::splat(20.0),
            color: BRIGHT,
        },
        // The engine moves these after `Update`, every frame.
        Tween::translate(left, right, 2.0).repeat(Repeat::PingPong),
        Tween::rotate(Quat::IDENTITY, Quat::from_rotation_y(1.0), 2.0).repeat(Repeat::PingPong),
        Transform::from_translation(left),
    ));
    commands.spawn((
        Catcher,
        Turns,
        DespawnOnExit(Game::Playing),
        Collider::sphere(30.0),
        Transform::from_xyz(260.0, 196.0, 0.0),
    ));
    commands.spawn((
        Follower,
        DespawnOnExit(Game::Playing),
        Transform::from_translation(left),
    ));
}

/// `OnExit(Game::Playing)`.
fn end_round(stars: Query<(), With<Star>>, mut log: ResMut<Log>, mut facts: ResMut<Facts>) {
    log.state("OnExit(Game::Playing)");
    facts.stars_at_exit = stars.iter().count();
}

/// `OnEnter(Game::Over)`.
fn open_over(mut commands: Commands, mut log: ResMut<Log>) {
    log.state("OnEnter(Game::Over)");
    commands.spawn((
        DespawnOnExit(Game::Over),
        Text::new("THREE STARS. START: TITLE", 2, BRIGHT),
        Transform::from_xyz(0.0, -190.0, 1.0),
    ));
}

/// `OnEnter(Play::Paused)`: the game's clock stops, and with it everything the engine
/// moves by `Time`: tweens, delays, animations, `FixedUpdate`.
fn pause_clock(mut commands: Commands, mut clock: ResMut<Time<Virtual>>, mut log: ResMut<Log>) {
    log.state("OnEnter(Play::Paused)");
    clock.pause();
    commands.spawn((
        DespawnOnExit(Play::Paused),
        Text::new("PAUSED", 3, BRIGHT),
        Transform::from_xyz(0.0, -150.0, 2.0),
    ));
}

/// `OnExit(Play::Paused)`: whichever way the pause ends, the clock runs again.
fn resume_clock(mut clock: ResMut<Time<Virtual>>, mut log: ResMut<Log>) {
    log.state("OnExit(Play::Paused)");
    clock.unpause();
}

// --- Every frame ---------------------------------------------------------------------------

/// `First`. (The engine reads the controller in this schedule too.)
fn first(stats: Res<FrameStats>, mut log: ResMut<Log>, mut facts: ResMut<Facts>) {
    log.note("First");
    if log.frame < CHECK_FRAME {
        facts.quads.push(stats.quads);
    }
}

/// `First`, before the engine reads the controller: the `Gamepad` still says what it
/// said last frame.
fn pad_early(gamepads: Query<&Gamepad>, log: Res<Log>, mut facts: ResMut<Facts>) {
    if pressed(&gamepads, GamepadButton::Start) && log.frame < CHECK_FRAME {
        facts.start_before_read.push(log.frame);
    }
}

/// `First`, after the engine has read the controller: this frame's buttons.
fn pad_read(gamepads: Query<&Gamepad>, log: Res<Log>, mut facts: ResMut<Facts>) {
    if pressed(&gamepads, GamepadButton::Start) && log.frame < CHECK_FRAME {
        facts.start_after_read.push(log.frame);
    }
}

/// `PreUpdate`: START pauses and resumes. States change between `PreUpdate` and
/// `Update`, so the state asked for here is the state of this frame's `Update`.
fn pause_button(
    gamepads: Query<&Gamepad>,
    play: Option<Res<State<Play>>>,
    mut next: ResMut<NextState<Play>>,
    mut log: ResMut<Log>,
) {
    log.note("PreUpdate");
    if !pressed(&gamepads, GamepadButton::Start) {
        return;
    }
    log.note("  START went down this frame");
    // (There is a `State<Play>` only while the game is `Game::Playing`.)
    match play.as_deref().map(State::get) {
        Some(Play::Running) => {
            log.note("  asks for Play::Paused");
            next.set(Play::Paused);
        }
        Some(Play::Paused) => {
            log.note("  asks for Play::Running");
            next.set(Play::Running);
        }
        None => {}
    }
}

/// `FixedUpdate`: once for each step of the fixed clock. With the frame clock that is
/// once a frame, and not at all while the game's clock is paused.
fn fixed(mut log: ResMut<Log>, mut facts: ResMut<Facts>) {
    log.note("FixedUpdate");
    if log.frame < CHECK_FRAME {
        let frame = log.frame;
        facts.fixed.push(frame);
    }
}

/// `Update`, in every state, paused or not.
fn always(
    time: Res<Time>,
    real: Res<Time<Real>>,
    gamepads: Query<&Gamepad>,
    mut whispers: MessageWriter<Whisper>,
    mut log: ResMut<Log>,
    mut facts: ResMut<Facts>,
) {
    log.note("Update: always");
    // The game is paused in frames 30 to 39, and its rules run again in frame 40.
    if log.frame == 33 || log.frame == 39 {
        whispers.write(Whisper(log.frame));
    }
    if log.frame == 0 {
        facts.gamepads_in_first_update = gamepads.iter().count();
    }
    if log.frame < CHECK_FRAME {
        facts.deltas.push((time.delta(), real.delta()));
    }
}

/// `Update`, only while [`Menus`] is there: START goes on. The state asked for here is
/// there in the next frame.
fn menus(
    gamepads: Query<&Gamepad>,
    game: Res<State<Game>>,
    mut next: ResMut<NextState<Game>>,
    mut log: ResMut<Log>,
) {
    log.note("Update: menus (in_state(Menus))");
    if pressed(&gamepads, GamepadButton::Start) {
        log.note("  START: asks for the next state");
        next.set(match game.get() {
            Game::Title => Game::Playing,
            _ => Game::Title,
        });
    }
    if *game.get() == Game::Title {
        // The state the game is in already. `set` leaves it and enters it again;
        // `set_if_different` does nothing.
        if pressed(&gamepads, GamepadButton::West) {
            log.note("  set(Game::Title), already there");
            next.set(Game::Title);
        }
        if pressed(&gamepads, GamepadButton::North) {
            log.note("  set_if_different(Game::Title)");
            next.set_if_different(Game::Title);
        }
    }
}

/// Two systems with no order between them.
fn left(mut facts: ResMut<Facts>) {
    facts.left_ran = true;
}

fn right(mut facts: ResMut<Facts>) {
    if facts.left_ran {
        facts.left_first += 1;
    } else {
        facts.right_first += 1;
    }
    facts.left_ran = false;
}

/// `Order::Input`, before [`press`]: it reads what [`press`] wrote, a frame late.
fn early_reader(
    mut caught: MessageReader<Caught>,
    new: Query<(), Added<Star>>,
    mut log: ResMut<Log>,
) {
    log.note("Input: early_reader");
    if caught.read().count() > 0 {
        log.note("  reads the Caught of last frame");
    }
    if !new.is_empty() {
        log.note("  Added<Star>: last frame's star");
    }
}

/// `Order::Input`: ✕ catches a star.
fn press(
    gamepads: Query<&Gamepad>,
    stars: Query<(), With<Star>>,
    palette: Res<Palette>,
    mut commands: Commands,
    mut caught: MessageWriter<Caught>,
    mut log: ResMut<Log>,
    mut facts: ResMut<Facts>,
) {
    log.note("Input: press");
    if !pressed(&gamepads, GamepadButton::South) {
        return;
    }
    let had = stars.iter().count();
    caught.write(Caught);
    // A command: carried out later, when this system has returned.
    commands.spawn((
        Star,
        DespawnOnExit(Game::Playing),
        Quad {
            size: Vec2::splat(14.0),
            color: palette.star,
        },
        Collider::sphere(7.0),
        Transform::from_xyz(240.0 + 20.0 * had as f32, 196.0, 0.0),
    ));
    log.note("  writes Caught, asks for a Star");
    // So this system's own query does not find the star it has just asked for.
    facts.counted_by_press.push(stars.iter().count());
}

/// `Order::Rules`, after [`press`]: it reads the message in the frame it was written.
/// `Order::Rules`, so not while paused: which whispers were still there when the rules
/// ran again. A message is kept for two frames, paused or not.
fn ear(mut whispers: MessageReader<Whisper>, log: Res<Log>, mut facts: ResMut<Facts>) {
    for whisper in whispers.read() {
        facts.heard.push((log.frame, whisper.0));
    }
}

fn count(
    mut caught: MessageReader<Caught>,
    mut score: ResMut<Score>,
    mut next: ResMut<NextState<Game>>,
    turning: Query<Entity, With<Turns>>,
    mut commands: Commands,
    mut log: ResMut<Log>,
) {
    log.note("Rules: count");
    for _ in caught.read() {
        score.0 += 1;
        log.note("  reads Caught the frame it was sent");
        commands.trigger(Scored);
        if score.0 == 1 {
            // From now on the engine turns these two as well (see `after_transforms`).
            for entity in &turning {
                commands.entity(entity).insert(Rotate { speed: 1.0 });
            }
        }
        if score.0 == ENOUGH {
            log.note("  asks for Game::Over");
            next.set(Game::Over);
        }
    }
}

/// `Order::Rules`, after [`press`] and the commands it gave: the star is there now.
fn welcome(new: Query<(), Added<Star>>, mut log: ResMut<Log>) {
    log.note("Rules: welcome");
    if !new.is_empty() {
        log.note("  Added<Star>: this frame's star");
    }
}

/// Runs only while there is a star at all.
fn twinkle(mut log: ResMut<Log>) {
    log.note("Rules: twinkle (a Star exists)");
}

/// A timer of the game's own: it moves only when a system ticks it.
fn half_seconds(
    time: Res<Time>,
    mut half: ResMut<HalfSecond>,
    log: Res<Log>,
    mut facts: ResMut<Facts>,
) {
    if half.0.tick(time.delta()).just_finished() && log.frame < CHECK_FRAME {
        facts.rang.push(log.frame);
    }
}

/// `Order::Show`: the engine looks for overlaps after `Update`, so its message about
/// the star that landed in the catcher is read here a frame after the star appeared.
fn hits(mut started: MessageReader<OverlapStarted>, mut log: ResMut<Log>) {
    log.note("Show: hits");
    if started.read().count() > 0 {
        log.note("  OverlapStarted, sent last frame");
    }
}

/// `Order::Show`: what went since this system last ran.
fn farewell(mut gone: RemovedComponents<Star>, mut log: ResMut<Log>) {
    if gone.read().count() > 0 {
        log.note("Show: RemovedComponents<Star>");
    }
}

/// A reader that reads for the first time when the game is over: the messages of the
/// frames before are gone by then.
fn late_reader(
    game: Res<State<Game>>,
    mut done: Local<bool>,
    mut caught: MessageReader<Caught>,
    mut facts: ResMut<Facts>,
) {
    if *game.get() != Game::Over || *done {
        return;
    }
    *done = true;
    facts.late_reader = caught.read().count();
}

/// `Order::Show`: where `Update` finds the mover. The engine has not moved it yet in
/// this frame.
fn watch(
    movers: Query<&Transform, With<Mover>>,
    stars: Query<(), With<Star>>,
    play: Option<Res<State<Play>>>,
    log: Res<Log>,
    mut facts: ResMut<Facts>,
) {
    if log.frame >= CHECK_FRAME {
        return;
    }
    if let Ok(at) = movers.single() {
        let frame = log.frame;
        facts.seen.push((frame, at.translation.x, f32::NAN));
    }
    if play.is_some_and(|play| *play.get() == Play::Paused) {
        facts.kept_through_pause = stars.iter().count() + movers.iter().count();
    }
}

/// `PostUpdate`, after transforms have been passed down: the engine's jobs have run, and
/// every `GlobalTransform` is this frame's.
#[allow(clippy::type_complexity)]
fn after_transforms(
    movers: Query<(&Transform, &GlobalTransform, &Tween<Rotation>, Has<Rotate>), With<Mover>>,
    catchers: Query<&Transform, (With<Catcher>, With<Rotate>)>,
    mut log: ResMut<Log>,
    mut facts: ResMut<Facts>,
) {
    log.note("PostUpdate: after transforms");
    if log.frame >= CHECK_FRAME {
        return;
    }
    if let Ok((at, global, tween, rotates)) = movers.single() {
        let frame = log.frame;
        if let Some(seen) = facts.seen.last_mut().filter(|seen| seen.0 == frame) {
            seen.2 = at.translation.x;
        }
        facts.settled += (global.translation() == at.translation) as u32;
        if rotates {
            // `Rotate` turns it and the tween sets its rotation. Whichever runs last
            // wins: the tween's job, although `Rotate` came to the game later.
            facts.turned += 1;
            facts.tween_last += (at.rotation == tween.get()) as u32;
        }
    }
    if let Ok(catcher) = catchers.single() {
        facts.catcher_turn = catcher.rotation.to_axis_angle().1;
    }
}

/// `PostUpdate`, before the engine's jobs: nothing has moved yet in this frame.
fn before_jobs(movers: Query<&Transform, With<Mover>>, log: Res<Log>, mut facts: ResMut<Facts>) {
    let (Ok(at), Some(seen)) = (movers.single(), facts.seen.last()) else {
        return;
    };
    if seen.0 == log.frame && seen.1 == at.translation.x {
        facts.not_moved_yet += 1;
    }
}

/// `PostUpdate`, after the engine's jobs and before transforms are passed down: the
/// tween has moved the square, and the follower is put where it is now. A camera of
/// the game's own that follows a character goes in this place.
fn follow_mover(
    movers: Query<&Transform, (With<Mover>, Without<Follower>)>,
    mut followers: Query<&mut Transform, With<Follower>>,
) {
    if let (Ok(mover), Ok(mut follower)) = (movers.single(), followers.single_mut()) {
        follower.translation = mover.translation;
    }
}

/// `PostUpdate`, after the engine's late jobs: the overlaps of this frame have been
/// found, and their messages are read in the frame they were sent.
fn hits_now(
    mut started: MessageReader<OverlapStarted>,
    movers: Query<&GlobalTransform, With<Mover>>,
    followers: Query<&GlobalTransform, With<Follower>>,
    mut log: ResMut<Log>,
    mut facts: ResMut<Facts>,
) {
    if started.read().count() > 0 {
        log.note("PostUpdate: OverlapStarted this frame");
    }
    if let (Ok(mover), Ok(follower)) = (movers.single(), followers.single())
        && log.frame < CHECK_FRAME
    {
        facts.followed += (mover.translation() == follower.translation()) as u32;
    }
}

/// `Last`, after the engine has drawn: the count is this frame's.
fn count_drawn(stats: Res<FrameStats>, log: Res<Log>, mut facts: ResMut<Facts>) {
    if log.frame < CHECK_FRAME {
        facts.drawn.push(stats.quads);
    }
}

/// `Last`, after the engine has shown the picture: the frame is over.
fn end_frame(stats: Res<FrameStats>, mut log: ResMut<Log>, mut facts: ResMut<Facts>) {
    log.note("Last");
    // (The engine counts a frame when it has shown it.)
    if log.frame < CHECK_FRAME {
        facts.shown += (stats.frame == log.frame + 1) as u32;
    }
    let log = &mut *log;
    core::mem::swap(&mut log.now, &mut log.last);
    log.now.clear();
    if log.changed {
        log.change.clone_from(&log.last);
        log.change_frame = log.frame;
        log.changed = false;
    }
    log.redraw = true;
    log.frame += 1;
}

// --- Hooks and observers --------------------------------------------------------------------

/// `Star`'s `on_add` hook.
fn star_added(mut world: DeferredWorld, _: HookContext) {
    world.resource_mut::<Log>().note("  hook: on_add of Star");
}

/// `Star`'s `on_remove` hook.
fn star_removed(mut world: DeferredWorld, _: HookContext) {
    world
        .resource_mut::<Log>()
        .note("  hook: on_remove of Star");
}

/// An observer: runs whenever a `Star` is added to any entity.
fn star_arrived(_: On<Add<Star>>, mut log: ResMut<Log>) {
    log.note("  observer: On<Add<Star>>");
}

/// An observer of the game's own event.
fn cheer(_: On<Scored>, mut log: ResMut<Log>) {
    log.note("  observer: On<Scored>");
}

// --- The screen -----------------------------------------------------------------------------

/// Writes the two lists and the line above them, when they have changed.
fn hud(
    game: Res<State<Game>>,
    play: Option<Res<State<Play>>>,
    score: Res<Score>,
    mut log: ResMut<Log>,
    mut texts: Query<(&Hud, &mut Text)>,
) {
    if !log.redraw {
        return;
    }
    log.redraw = false;
    for (hud, mut text) in &mut texts {
        let text: &mut String = &mut text.text;
        text.clear();
        let line = match hud {
            Hud::Status => {
                // (Writing into a `String` cannot fail.)
                let _ = match play.as_deref().map(State::get) {
                    Some(play) => {
                        write!(text, "{:?} / {:?}   STARS {}", game.get(), play, score.0)
                    }
                    None => write!(text, "{:?}", game.get()),
                };
                continue;
            }
            Hud::Change => {
                let _ = write!(text, "FRAME {}: A STATE CHANGED", log.change_frame);
                continue;
            }
            Hud::Frame => {
                let _ = write!(text, "FRAME {}", log.frame.saturating_sub(1));
                continue;
            }
            Hud::ChangeLine(row) => log.change.get(*row),
            Hud::FrameLine(row) => log.last.get(*row),
        };
        text.push_str(line.copied().unwrap_or(""));
    }
}

// --- The checks -----------------------------------------------------------------------------

/// Prints a frame's list when it is not the expected one, and says whether it was.
fn frame_is(log: &Log, frame: u32, expected: &[&str]) -> bool {
    let same = log.of(frame).eq(expected.iter().copied());
    if !same {
        println!("frame {frame} ran:");
        for line in log.of(frame) {
            println!("    {line:?},");
        }
    }
    same
}

/// The checks, at [`CHECK_FRAME`]: the order of chosen frames, line by line.
fn checks(log: Res<Log>, facts: Res<Facts>, mut done: Local<bool>) {
    if *done || log.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    *done = true;
    let mut t = Checks::new();
    // What every frame has, whatever the state.
    const BEGIN: [&str; 2] = ["First", "PreUpdate"];
    const END: [&str; 2] = ["PostUpdate: after transforms", "Last"];
    const TITLE: [&str; 3] = [
        "Update: always",
        "Update: menus (in_state(Menus))",
        "Show: hits",
    ];
    const RUNNING: [&str; 6] = [
        "Update: always",
        "Input: early_reader",
        "Input: press",
        "Rules: count",
        "Rules: welcome",
        "Show: hits",
    ];
    let list = |parts: &[&[&'static str]]| parts.concat();

    t.check(
        "the first frame: the first state is entered, then the startup schedules, then a whole frame",
        frame_is(
            &log,
            0,
            &list(&[
                &[
                    "OnEnter(Game::Title)",
                    "  Startup's resource is NOT there yet",
                    "OnEnter(Menus)",
                    "PreStartup",
                    "Startup: load",
                    "Startup: build (has what load made)",
                    "PostStartup: Startup's entities exist",
                ],
                &BEGIN,
                &TITLE,
                &END,
            ]),
        ),
    );
    t.check(
        "a frame in which nothing happens: the schedules in order, with FixedUpdate before Update",
        frame_is(&log, 2, &list(&[&BEGIN, &["FixedUpdate"], &TITLE, &END])),
    );
    t.check(
        "set_if_different with the state the game is in changes nothing",
        log.place(4, "  set_if_different(Game::Title)").is_some()
            && frame_is(&log, 5, &list(&[&BEGIN, &["FixedUpdate"], &TITLE, &END])),
    );
    t.check(
        "set with the state the game is in leaves it and enters it again, the frame after",
        log.place(6, "  set(Game::Title), already there").is_some()
            && frame_is(
                &log,
                7,
                &list(&[
                    &BEGIN,
                    &[
                        "OnExit(Game::Title)",
                        "OnEnter(Game::Title)",
                        "  Startup's resource is there",
                        "FixedUpdate",
                    ],
                    &TITLE,
                    &END,
                ]),
            ),
    );
    t.check(
        "a button is down for one frame, and a state asked for in Update is not there yet",
        frame_is(
            &log,
            10,
            &[
                "First",
                "PreUpdate",
                "  START went down this frame",
                "FixedUpdate",
                "Update: always",
                "Update: menus (in_state(Menus))",
                "  START: asks for the next state",
                "Show: hits",
                "PostUpdate: after transforms",
                "Last",
            ],
        ) && log.place(9, "  START went down this frame").is_none()
            && log.place(11, "  START went down this frame").is_none(),
    );
    t.check(
        "the frame after: exits from the leaf up, the transition, enters from the root down, then Update in the new state",
        frame_is(
            &log,
            11,
            &list(&[
                &BEGIN,
                &[
                    "OnExit(Menus)",
                    "OnExit(Game::Title)",
                    "OnTransition(Title -> Playing)",
                    "OnEnter(Game::Playing)",
                    "OnEnter(Play::Running)",
                    "FixedUpdate",
                ],
                &RUNNING,
                &END,
            ]),
        ),
    );
    t.check(
        "a star: its hook and its observer run when the commands are carried out, between the sets; the message is read in the same frame by the system after",
        frame_is(
            &log,
            20,
            &list(&[
                &BEGIN,
                &[
                    "FixedUpdate",
                    "Update: always",
                    "Input: early_reader",
                    "Input: press",
                    "  writes Caught, asks for a Star",
                    "  hook: on_add of Star",
                    "  observer: On<Add<Star>>",
                    "Rules: count",
                    "  reads Caught the frame it was sent",
                    "  observer: On<Scored>",
                    "Rules: welcome",
                    "  Added<Star>: this frame's star",
                    "Rules: twinkle (a Star exists)",
                    "Show: hits",
                    "PostUpdate: after transforms",
                    "PostUpdate: OverlapStarted this frame",
                    "Last",
                ],
            ]),
        ),
    );
    t.check(
        "the frame after: the system before the writer reads the message and sees the star; the engine's overlap message arrives",
        frame_is(
            &log,
            21,
            &list(&[
                &BEGIN,
                &[
                    "FixedUpdate",
                    "Update: always",
                    "Input: early_reader",
                    "  reads the Caught of last frame",
                    "  Added<Star>: last frame's star",
                    "Input: press",
                    "Rules: count",
                    "Rules: welcome",
                    "Rules: twinkle (a Star exists)",
                    "Show: hits",
                    "  OverlapStarted, sent last frame",
                ],
                &END,
            ]),
        ),
    );
    t.check(
        "press could not see the star it asked for: its query counted 0, 1 and 2",
        facts.counted_by_press == [0, 1, 2],
    );
    t.check(
        "a pause asked for in PreUpdate is there in the same frame: the sets Input and Rules do not run",
        frame_is(
            &log,
            30,
            &[
                "First",
                "PreUpdate",
                "  START went down this frame",
                "  asks for Play::Paused",
                "OnExit(Play::Running)",
                "OnEnter(Play::Paused)",
                "FixedUpdate",
                "Update: always",
                "Show: hits",
                "PostUpdate: after transforms",
                "Last",
            ],
        ),
    );
    t.check(
        "while paused: no FixedUpdate, no Input, no Rules; the rest goes on",
        (31..40).all(|frame| {
            log.of(frame).eq([
                "First",
                "PreUpdate",
                "Update: always",
                "Show: hits",
                "PostUpdate: after transforms",
                "Last",
            ])
        }),
    );
    t.check(
        "resuming: the sets run again in the frame START is pressed; nothing of Game::Playing was entered again",
        frame_is(
            &log,
            40,
            &list(&[
                &[
                    "First",
                    "PreUpdate",
                    "  START went down this frame",
                    "  asks for Play::Running",
                    "OnExit(Play::Paused)",
                    "OnEnter(Play::Running)",
                    "Update: always",
                    "Input: early_reader",
                    "Input: press",
                    "Rules: count",
                    "Rules: welcome",
                    "Rules: twinkle (a Star exists)",
                    "Show: hits",
                ],
                &END,
            ]),
        ),
    );
    t.check(
        "the pause left Game::Playing alone: the star and the mover were still there",
        facts.kept_through_pause == 2,
    );
    t.check(
        "the third star asks for Game::Over in Update, and the frame goes on as it was",
        log.place(60, "  asks for Game::Over").is_some()
            && log.place(60, "Rules: welcome") > log.place(60, "  asks for Game::Over")
            && log.of(60).all(|line| !line.starts_with("On")),
    );
    // (Bevy despawns what carries `DespawnOnExit` in the same step as it runs `OnExit`,
    // and does not say which comes first: the hooks' lines are counted, and only looked
    // for between the first exit and the transition.)
    const GONE: &str = "  hook: on_remove of Star";
    let without_hooks = log.of(61).filter(|line| *line != GONE);
    let hooks = log.of(61).enumerate().filter(|(_, line)| *line == GONE);
    let hooks: Vec<usize> = hooks.map(|(at, _)| at).collect();
    let (exits, transition) = (
        log.place(61, "OnExit(Play::Running)"),
        log.place(61, "OnTransition(Playing -> Over)"),
    );
    t.check(
        "the frame after: the sub-state exits first, the stars go with Game::Playing before anything is entered, and Update finds them removed",
        without_hooks.eq(list(&[
            &BEGIN,
            &[
                "OnExit(Play::Running)",
                "OnExit(Game::Playing)",
                "OnTransition(Playing -> Over)",
                "OnEnter(Game::Over)",
                "OnEnter(Menus)",
                "FixedUpdate",
                "Update: always",
                "Update: menus (in_state(Menus))",
                "Show: hits",
                "  OverlapStarted, sent last frame",
                "Show: RemovedComponents<Star>",
            ],
            &END,
        ])) && hooks.len() == 3
            && hooks
                .iter()
                .all(|at| Some(*at) > exits && Some(*at) < transition),
    );
    println!(
        "stars still there in OnExit(Game::Playing): {}; a late reader got {} of 3 messages",
        facts.stars_at_exit, facts.late_reader
    );
    t.check(
        "a reader that first read when the game was over got only the last frame's message, 1 of 3",
        facts.late_reader == 1,
    );
    t.check(
        "from Over to Title the computed state Menus stays: it is neither left nor entered",
        frame_is(
            &log,
            71,
            &list(&[
                &BEGIN,
                &[
                    "OnExit(Game::Over)",
                    "OnTransition(Over -> Title)",
                    "OnEnter(Game::Title)",
                    "  Startup's resource is there",
                    "FixedUpdate",
                ],
                &TITLE,
                &END,
            ]),
        ),
    );
    t.check(
        "Startup found no Gamepad; the first Update found the one the engine made in First",
        facts.gamepads_at_startup == 0 && facts.gamepads_in_first_update == 1,
    );

    // Time. One step of the frame clock, and how many of them make half a second.
    let step = facts.deltas.get(1).map_or(Duration::ZERO, |delta| delta.0);
    println!("one frame of Time is {step:?}");
    t.check(
        "Time has not moved in the first frame, and moves one TV frame in every frame after",
        facts.deltas.first().is_some_and(|delta| delta.0.is_zero())
            && (step == Duration::from_millis(20) || step == Duration::from_nanos(16_666_666))
            && (1..30).all(|frame| facts.deltas[frame].0 == step),
    );
    t.check(
        "paused: Time stands still from the frame after the pause to the frame of the resume, Time<Real> goes on",
        (31..=40).all(|frame| facts.deltas[frame].0.is_zero() && facts.deltas[frame].1 == step)
            && facts.deltas[30].0 == step
            && facts.deltas[41].0 == step,
    );
    println!(
        "whispers of frames 33 and 39, heard as (frame, written in): {:?}",
        facts.heard
    );
    t.check(
        "paused: a message is still dropped after two frames; the rules hear only the one of the frame before the resume",
        facts.heard == [(40, 39)],
    );
    let mut steps = 1;
    while step * steps < Duration::from_millis(500) {
        steps += 1;
    }
    // The round began in frame 11; frames 30 (after the pause) to 40 ticked nothing.
    let rings = |nth: u32| {
        let frames = steps * nth;
        10 + frames + if frames > 19 { 11 } else { 0 }
    };
    println!("the half-second timer rang in frames {:?}", facts.rang);
    t.check(
        "the game's own timer rang after each half second of game time, pause not counted",
        !facts.rang.is_empty()
            && facts
                .rang
                .iter()
                .zip(1..)
                .all(|(frame, nth)| *frame == rings(nth)),
    );
    t.check(
        "FixedUpdate ran once in every frame in which Time moved, and in no other",
        facts
            .fixed
            .iter()
            .copied()
            .eq((1..CHECK_FRAME).filter(|frame| !(31..=40).contains(frame))),
    );

    // The engine's place in the frame.
    let moving = |frame: u32| !(31..=40).contains(&frame);
    let pairs = facts.seen.windows(2);
    t.check(
        "the tween moved the square after Update: Update saw the place of the frame before",
        facts.seen.len() == 50
            && pairs.clone().all(|pair| pair[1].1 == pair[0].2)
            && facts
                .seen
                .iter()
                .all(|seen| (seen.2 != seen.1) == (moving(seen.0) && seen.0 != 11)),
    );
    if facts.seen.len() != 50 || facts.settled != 50 {
        println!("seen {:?}, settled {}", facts.seen, facts.settled);
    }
    t.check(
        "after transforms, the GlobalTransform is this frame's",
        facts.settled == 50,
    );
    println!(
        "with a Rotate: {} frames, the tween had the last word in {}; the catcher turned {}",
        facts.turned, facts.tween_last, facts.catcher_turn
    );
    t.check(
        "Rotate runs before tweens whichever came first: the tween's rotation stood in every frame",
        facts.turned == 41 && facts.tween_last == facts.turned,
    );
    t.check(
        "and Rotate did run: the entity with only a Rotate turned",
        facts.catcher_turn > 0.1,
    );
    t.check(
        "what a state's OnEnter spawns is drawn in that frame: no quad before frame 11, one in it",
        facts.quads[..12].iter().all(|quads| *quads == 0) && facts.quads[12] == 1,
    );

    // Ordered against the engine by name (`Ps2Systems`).
    println!(
        "START just pressed before the engine's read in frames {:?}, after it in {:?}",
        facts.start_before_read, facts.start_after_read
    );
    t.check(
        "after Ps2Systems::ReadInput a press is seen in its frame, before it a frame late",
        facts.start_after_read == [10, 30, 40, 70] && facts.start_before_read == [11, 31, 41, 71],
    );
    t.check(
        "before Ps2Systems::Jobs the square is where Update saw it",
        facts.not_moved_yet == 50,
    );
    t.check(
        "a follower placed after Ps2Systems::Jobs is on the square in every frame, not one behind",
        facts.followed == 50,
    );
    t.check(
        "after Ps2Systems::LateJobs the overlap of frame 20 is read in frame 20",
        log.place(20, "PostUpdate: OverlapStarted this frame")
            .is_some()
            && log
                .place(21, "PostUpdate: OverlapStarted this frame")
                .is_none(),
    );
    t.check(
        "after Ps2Systems::Draw the frame's quads are counted; after Ps2Systems::Present it is shown",
        facts.drawn[..11].iter().all(|quads| *quads == 0)
            && facts.drawn[11] == 1
            && facts.shown == CHECK_FRAME,
    );
    println!(
        "left ran before right {} times, after it {} times",
        facts.left_first, facts.right_first
    );
    t.check(
        "two systems without an order both ran in every frame of the title",
        facts.left_first + facts.right_first == 11 + 9,
    );
    t.check(
        "every line fits a column of the screen",
        log.kept.iter().all(|(_, line)| line.len() <= COLUMN),
    );
    t.report(); // the test runner stops here; the game goes on
}
