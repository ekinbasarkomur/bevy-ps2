//! Doors: two small levels, a door in each, and a character that walks through them.
//!
//! The example to read for a level change that is set up with components and followed
//! with messages, with no code of the game's own that switches a level:
//!
//! - **A door** is an object of the level with three custom properties: `Trigger`,
//!   `LevelExit` (the level it leads to) and `SpawnAt` (the spawn point to arrive at).
//!   The engine makes the trigger; `app.property::<LevelExit>("LevelExit")` turns the
//!   other two into a [`LevelExit`].
//! - **Who may use doors** carries [`Traveller`]: the player. The cart that rolls into
//!   each doorway has a collider too, and nothing happens.
//! - **Where things stand** when a level arrives is [`PlaceAtSpawn`]: the player's is
//!   put there by the door, and the pole asks for the level's first spawn point.
//! - **What is going on** arrives as messages: [`LevelExitTaken`], [`LevelUnloaded`],
//!   [`LevelLoaded`], and [`LevelPhaseChanged`] for every step of [`LevelPhase`].
//! - **The game's own state** ([`Game`], a Bevy `States`) follows the phase in
//!   [`follow`], which is ordered after the engine's early jobs
//!   (`Ps2Systems::EarlyJobs`), so the state changes in the frame the phase does.
//!   Everything else hangs on the state: the character walks only in `Game::Playing`,
//!   and the word LOADING belongs to `Game::Loading`.
//! - **A reader that only runs while the game plays** still gets every [`LevelLoaded`]:
//!   the message stays until its level goes. [`greet`] is one.
//! - **The fade** round the change is one resource, [`LevelFade`].
//!
//! The levels are made by `make-assets.py`, as Blender would export them.
//!
//! Left stick or d-pad: walk. (Keyboard, on the web and in the PC's window: W A S D.)
//!
//! On the console and in the tests a recorded controller holds the stick forward: the
//! character walks through the hall's door into the yard, through the yard's door back
//! into the hall, and so on; after the fourth arrival the automatic checks run. In the
//! PC's window and on the web page the walk is the player's; F1 (or "Play by itself"
//! on the page) starts the game again with the recording.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::message::Messages;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::Gamepad;
use bevy_math::Vec3;
use bevy_ps2::{
    Camera3d, Character, ClearColor, Clock, Collider, Color, Controllers, DisplaySettings, Fade,
    FrameStats, LevelExit, LevelExitTaken, LevelFade, LevelFlowPlugin, LevelLoaded, LevelPhase,
    LevelPhaseChanged, LevelUnloaded, Levels, Mesh, Mesh3d, Meshes, OverlapStarted, PlaceAtSpawn,
    Port, PropertyApp, Ps2Plugin, Ps2Systems, Recording, Scenes, Text, Traveller, UiPlugin,
};
use bevy_state::prelude::*;
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(40, 44, 70);
/// Metres a second.
const SPEED: f32 = 4.0;
/// Where the cart starts, beside the doorway, and where it stops, inside it.
const CART_FROM: Vec3 = Vec3::new(3.9, 0.3, -5.0);
const CART_TO: f32 = 2.6;
/// The spawn point the player should stand on at each arrival of the script's walk.
const ARRIVALS: [(&str, &str); 4] = [
    ("Hall", "start"),
    ("Yard", "from hall"),
    ("Hall", "from yard"),
    ("Yard", "from hall"),
];
/// The checks run this many frames into the last arrival's play, or at this frame if
/// the walk never gets there.
const SETTLE: u32 = 30;
const GIVE_UP: u32 = 1500;

/// The game's own state machine. The engine knows nothing of it: [`follow`] moves it
/// along with the level flow's phase.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    /// A level is coming in.
    #[default]
    Loading,
    /// The level is in and the screen is clearing.
    Arriving,
    /// The player walks.
    Playing,
    /// A door was taken and the screen is going dark.
    Leaving,
}

#[derive(Component)]
struct Player;

/// Rolls into the doorway of each level: a collider that is no [`Traveller`].
#[derive(Component)]
struct Cart;

/// Stands on each level's first spawn point.
#[derive(Component)]
struct Pole;

#[derive(Component)]
struct Hud;

/// What has happened so far, for the checks.
#[derive(Resource, Default)]
struct Log {
    /// Every phase the flow went to, in order, and whether each change began where
    /// the one before it ended.
    phases: Vec<LevelPhase>,
    unbroken: bool,
    /// Every state the game was in, in order.
    states: Vec<Game>,
    loaded: Vec<String>,
    unloaded: Vec<String>,
    /// Doors taken, and how many of them by the player.
    taken: u32,
    taken_by_player: u32,
    /// Arrivals at which the player stood on the spawn point the door named, with its
    /// `PlaceAtSpawn` gone.
    on_spawn: u32,
    /// Times the game began to play with the pole on the level's first spawn point.
    pole_on_first: u32,
    /// Levels in which the cart came to overlap the door.
    cart_in_door: u32,
    /// Levels that went while the screen was covered.
    covered: u32,
    /// Frames in which the game's state was not the one that goes with the phase.
    out_of_step: u32,
    /// `LevelLoaded` messages read by [`greet`], which runs only in `Game::Playing`.
    greeted: Vec<String>,
    /// The most `LevelLoaded` messages there were at once.
    most_kept: usize,
    /// The frame the game began to play after the last arrival of [`ARRIVALS`].
    last_play: Option<u32>,
    reported: bool,
}

fn main() {
    println!("doors");
    App::new()
        // (A clock that steps one TV frame per update: the recorded walk is the same
        // on every machine.)
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..DisplaySettings::default()
        })
        // `UiPlugin` for the fade; `LevelFlowPlugin` because systems here read the
        // level flow's messages from the first frame.
        .add_plugins((
            Ps2Plugin,
            UiPlugin,
            LevelFlowPlugin,
            bevy_state::app::StatesPlugin,
        ))
        .insert_resource(ClearColor(SKY))
        .insert_resource(LevelFade {
            color: Color(0, 0, 0),
            seconds: 0.25,
        })
        .insert_resource(Log {
            unbroken: true,
            ..Log::default()
        })
        .init_state::<Game>()
        .add_systems(Startup, setup)
        .property::<LevelExit>("LevelExit")
        // After the level flow (one of the engine's early jobs) and before Bevy changes
        // states (between `PreUpdate` and `Update`): the game's `Update` systems see
        // the state that goes with this frame's phase.
        .add_systems(PreUpdate, follow.after(Ps2Systems::EarlyJobs))
        .add_systems(OnEnter(Game::Loading), loading_word)
        .add_systems(OnEnter(Game::Playing), begin_play)
        .add_systems(
            Update,
            (
                arrive,
                (walk, roll, greet).run_if(in_state(Game::Playing)),
                note,
                hud,
            ),
        )
        .add_systems(First, checks)
        .run();
}

/// What stays for the whole game, then the first level.
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Meshes>,
    mut levels: ResMut<Levels>,
    mut controllers: ResMut<Controllers>,
) {
    // The player: may use doors, and stands on "start" when the first level arrives.
    // Its transform is where its feet are.
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.1, 0.4)));
    let head = meshes.add(Mesh::cube(0.4));
    commands
        .spawn((
            Player,
            Traveller,
            PlaceAtSpawn::new("start"),
            Character::default(),
            Collider::sphere(0.4).with_offset(Vec3::Y * 0.5),
            Transform::IDENTITY,
        ))
        .with_child((
            Mesh3d::new(body, Color(240, 200, 60)),
            Transform::from_xyz(0.0, 0.75, 0.0),
        ))
        .with_child((
            Mesh3d::new(head, Color(250, 220, 180)),
            Transform::from_xyz(0.0, 1.5, 0.0),
        ));
    // The pole: on the first spawn point of whatever level is in play.
    let pole = meshes.add(Mesh::cuboid(Vec3::new(0.15, 2.4, 0.15)));
    commands
        .spawn((Pole, PlaceAtSpawn::first(), Transform::IDENTITY))
        .with_child((
            Mesh3d::new(pole, Color(230, 80, 80)),
            Transform::from_xyz(0.6, 1.2, 0.0),
        ));
    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 60.0,
        },
        Transform::from_xyz(0.0, 8.0, 11.0).looking_at(Vec3::new(0.0, 0.5, -1.0), Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 190.0, 0.0),
    ));
    levels.switch_to("Hall");
    if bevy_ps2::self_play() {
        // The stick held forward, long enough for the walk the checks look at and a
        // few doors more.
        let mut script = Recording::new().wait(10);
        for _ in 0..8 {
            script = script.stick(0.0, 1.0, 250);
        }
        controllers.play(Port::ONE, script);
    }
}

/// The game's state follows the level flow: one arm for each phase.
fn follow(mut changes: MessageReader<LevelPhaseChanged>, mut next: ResMut<NextState<Game>>) {
    for change in changes.read() {
        next.set(match change.to {
            LevelPhase::FadingOut => Game::Leaving,
            LevelPhase::Loading => Game::Loading,
            LevelPhase::FadingIn => Game::Arriving,
            LevelPhase::Idle => Game::Playing,
        });
    }
}

/// The loading screen: one word, above the fade, gone when the state is left.
fn loading_word(mut commands: Commands) {
    commands.spawn((
        Text::new("LOADING", 3, Color(255, 232, 150)),
        Transform::from_xyz(0.0, 0.0, Fade::Z + 1.0),
        DespawnOnExit(Game::Loading),
    ));
}

/// A level has arrived: a cart for its doorway, and the pole to its first spawn point.
#[allow(clippy::too_many_arguments)]
fn arrive(
    mut commands: Commands,
    mut loaded: MessageReader<LevelLoaded>,
    mut meshes: ResMut<Meshes>,
    scenes: Res<Scenes>,
    mut log: ResMut<Log>,
    players: Query<(&Transform, Has<PlaceAtSpawn>), With<Player>>,
    poles: Query<Entity, With<Pole>>,
) {
    for level in loaded.read() {
        // Loaded while this level is in play, so it belongs to it and goes with it; as
        // a child of the level's root the cart goes with it too.
        let cart = meshes.add(Mesh::cube(0.6));
        commands.spawn((
            Cart,
            Collider::sphere(0.3),
            Mesh3d::new(cart, Color(90, 140, 230)),
            Transform::from_translation(CART_FROM),
            ChildOf(level.root),
        ));
        for pole in &poles {
            commands.entity(pole).insert(PlaceAtSpawn::first());
        }
        // For the checks: the player is on the spawn point the door named already.
        let wanted = ARRIVALS.get(log.loaded.len()).and_then(|(_, spawn)| {
            let place = scenes.spawn_point(level.scene, spawn)?;
            Some(place.translation)
        });
        if let (Some(wanted), Ok((at, waiting))) = (wanted, players.single())
            && at.translation.distance(wanted) < 0.001
            && !waiting
        {
            log.on_spawn += 1;
        }
        log.loaded.push(level.level.clone());
    }
}

/// Runs only while the game plays, two frames after the level arrived: its
/// `LevelLoaded` is still there to read, once.
fn greet(mut loaded: MessageReader<LevelLoaded>, mut log: ResMut<Log>) {
    for level in loaded.read() {
        log.greeted.push(level.level.clone());
    }
}

/// The game begins to play in a level. (For the checks: where the pole is.)
fn begin_play(
    stats: Res<FrameStats>,
    levels: Res<Levels>,
    scenes: Res<Scenes>,
    mut log: ResMut<Log>,
    poles: Query<&Transform, With<Pole>>,
) {
    let first = levels
        .scene()
        .and_then(|level| scenes.spawn_points(level).next())
        .map(|(_, place)| place.translation);
    if let (Some(first), Ok(pole)) = (first, poles.single())
        && pole.translation.distance(first) < 0.001
    {
        log.pole_on_first += 1;
    }
    if log.loaded.len() == ARRIVALS.len() && log.last_play.is_none() {
        log.last_play = Some(stats.frame);
    }
}

/// Walks the character: "up" on the stick is away from the camera.
fn walk(
    time: Res<Time>,
    levels: Res<Levels>,
    scenes: Res<Scenes>,
    gamepads: Query<&Gamepad>,
    mut players: Query<(&mut Transform, &mut Character), With<Player>>,
) {
    let Some(collision) = levels.scene().and_then(|level| scenes.collision(level)) else {
        return;
    };
    let (Some(gamepad), Ok((mut at, mut character))) =
        (gamepads.iter().next(), players.single_mut())
    else {
        return;
    };
    let mut stick = gamepad.left_stick();
    if stick.length_squared() < 0.04 {
        stick = gamepad.dpad();
    }
    let stick = stick.clamp_length_max(1.0);
    let velocity = Vec3::new(stick.x, 0.0, -stick.y) * SPEED;
    at.translation = character.walk(
        collision,
        at.translation,
        velocity,
        false,
        time.delta_secs(),
    );
}

/// Rolls the cart into the doorway, where it stays.
fn roll(time: Res<Time>, mut carts: Query<&mut Transform, With<Cart>>) {
    for mut at in &mut carts {
        if at.translation.x > CART_TO {
            at.translation.x = (at.translation.x - 1.5 * time.delta_secs()).max(CART_TO);
        }
    }
}

/// Writes down what the level flow says, for the checks.
#[allow(clippy::too_many_arguments)]
fn note(
    mut log: ResMut<Log>,
    state: Res<State<Game>>,
    phase: Res<LevelPhase>,
    kept: Res<Messages<LevelLoaded>>,
    fade: Res<Fade>,
    mut phases: MessageReader<LevelPhaseChanged>,
    mut unloaded: MessageReader<LevelUnloaded>,
    mut taken: MessageReader<LevelExitTaken>,
    mut overlaps: MessageReader<OverlapStarted>,
    players: Query<(), With<Player>>,
    carts: Query<(), With<Cart>>,
    exits: Query<(), With<LevelExit>>,
) {
    for change in phases.read() {
        let before = log.phases.last().copied().unwrap_or_default();
        log.unbroken &= change.from == before;
        log.phases.push(change.to);
    }
    if log.states.last() != Some(state.get()) {
        log.states.push(*state.get());
    }
    let goes_with = match *phase {
        LevelPhase::FadingOut => Game::Leaving,
        LevelPhase::Loading => Game::Loading,
        LevelPhase::FadingIn => Game::Arriving,
        LevelPhase::Idle => Game::Playing,
    };
    log.out_of_step += (*state.get() != goes_with) as u32;
    log.most_kept = log.most_kept.max(kept.len());
    for level in unloaded.read() {
        log.covered += fade.covered() as u32;
        log.unloaded.push(level.level.clone());
    }
    for door in taken.read() {
        log.taken += 1;
        log.taken_by_player += players.contains(door.traveller) as u32;
    }
    for overlap in overlaps.read() {
        if exits.contains(overlap.a) && carts.contains(overlap.b) {
            log.cart_in_door += 1;
        }
    }
}

fn hud(
    stats: Res<FrameStats>,
    levels: Res<Levels>,
    phase: Res<LevelPhase>,
    state: Res<State<Game>>,
    log: Res<Log>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    if let Ok(mut text) = texts.single_mut() {
        text.text = format!(
            "{}  {:?} / {:?}  DOORS {}",
            levels.name().unwrap_or("-"),
            *phase,
            state.get(),
            log.taken
        );
    }
}

/// The automatic checks, once the game has played a little in the last arrival.
fn checks(stats: Res<FrameStats>, levels: Res<Levels>, mut log: ResMut<Log>) {
    if log.reported || !bevy_ps2::self_play() {
        return;
    }
    let there = log
        .last_play
        .is_some_and(|since| stats.frame >= since + SETTLE);
    if !there && stats.frame < GIVE_UP {
        return;
    }
    log.reported = true;
    println!(
        "frame {}: loaded {:?}, unloaded {:?}, {} doors taken",
        stats.frame, log.loaded, log.unloaded, log.taken
    );
    println!("phases {:?}", log.phases);
    println!("states {:?}", log.states);
    let arrivals = ARRIVALS.len() as u32;
    let mut t = Checks::new();
    t.check(
        "the walk went through three doors and arrived four times",
        log.last_play.is_some(),
    );
    t.check(
        "LevelLoaded arrived for each level in turn",
        log.loaded
            .iter()
            .map(String::as_str)
            .eq(ARRIVALS.map(|(level, _)| level)),
    );
    t.check(
        "LevelUnloaded was sent for each level that went",
        log.unloaded
            .iter()
            .map(String::as_str)
            .eq(["Hall", "Yard", "Hall"]),
    );
    t.check(
        "each door fired once: three doors, three LevelExitTaken",
        log.taken == arrivals - 1,
    );
    t.check(
        "every one of them was taken by the Traveller",
        log.taken_by_player == log.taken,
    );
    t.check(
        "the cart, no Traveller, overlapped the door in every level and nothing happened",
        log.cart_in_door == arrivals,
    );
    // The first level was asked for by the game: no fading out. Then three doors.
    use LevelPhase::{FadingIn, FadingOut, Idle, Loading};
    let mut phases = alloc::vec![Loading, FadingIn, Idle];
    for _ in 1..arrivals {
        phases.extend([FadingOut, Loading, FadingIn, Idle]);
    }
    t.check(
        "the phases went in order: fading out, loading, fading in, idle",
        log.phases == phases && log.unbroken,
    );
    let mut states = alloc::vec![Game::Loading, Game::Arriving, Game::Playing];
    for _ in 1..arrivals {
        states.extend([Game::Leaving, Game::Loading, Game::Arriving, Game::Playing]);
    }
    t.check(
        "the game's own state followed the phases",
        log.states == states,
    );
    println!(
        "frames with the state out of step with the phase: {}; greeted {:?}",
        log.out_of_step, log.greeted
    );
    t.check(
        "ordered after the engine's early jobs, the state changed in the very frame the phase did",
        log.out_of_step == 0,
    );
    t.check(
        "a reader that runs only while playing still got each level's LevelLoaded, once",
        log.greeted
            .iter()
            .map(String::as_str)
            .eq(ARRIVALS.map(|(level, _)| level)),
    );
    t.check(
        "a LevelLoaded is kept only while its level is in play: never more than one at once",
        log.most_kept == 1,
    );
    t.check(
        "at each arrival the traveller stood on the spawn point the door named",
        log.on_spawn == arrivals,
    );
    t.check(
        "an empty PlaceAtSpawn put the pole on each level's first spawn point",
        log.pole_on_first == arrivals,
    );
    t.check(
        "each level went while the fade covered the screen",
        log.covered == arrivals - 1,
    );
    t.check("no level failed to load", levels.error().is_none());
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the walk goes on
}
