//! Bot: the worked example of the guide "ECS and state machines"
//! (`docs/ecs-and-state-machines.md`), which builds it up in five steps.
//!
//! Two bots stand in a field. Each has a [`Bot`] component, an enum with four values:
//! `Idle`, `Notice`, `Chase` and `Search`. A bot that comes to see the player notices
//! it (yellow) for half a second, then gives chase (red). When the player gets out of
//! its sight it goes to where it last saw the player and searches there (orange) for
//! two seconds, and then it is idle again (blue). Three small systems are the whole
//! machine:
//!
//! - `decide` changes the state, and is the only place that does;
//! - `enter` does what happens once on entering a state (the colour, the timer), found
//!   with `Changed<Bot>`;
//! - `act` does what happens every frame in a state: it moves the bot.
//!
//! Each bot has its own state: the second one stands too far away to see anything, and
//! stays idle the whole time, moved by the same three systems.
//!
//! The whole game has a state too, a Bevy `States` ([`Game`]): `Playing`, and `Caught`
//! when a bot that gives chase reaches the player. The machine runs only while the
//! game is `Playing`; what belongs to `Caught` (the words on the screen) is made when
//! that state is entered and goes when it is left.
//!
//! Between systems there is one message, [`Spotted`]: `decide` writes it when a bot
//! gives chase, and `tell` counts them for the line of text at the top.
//!
//! Everything is a [`Quad`] or a [`Text`]: no files. A bot's sight here is only a
//! distance; `examples/guards` has guards that see with the engine's `LineOfSight`
//! (a range, a cone, walls in the way) and walk on a level with a `MoveIntent`.
//!
//! Left stick or d-pad: move. START, once caught: play again. (Keyboard, on the web
//! and in the PC's window: W A S D or arrows, Enter.)
//!
//! On the console and in the tests a recorded controller plays the first
//! [`at::CHECK`] seconds, so that the automatic checks see the same thing on every
//! machine (the recording is made for the TV's frame rate: the same seconds at 50 and
//! at 60 frames a second). In the PC's window and on the web page the controller is the player's from
//! the start; F1 (or "Play by itself" on the page) starts the recording from the
//! beginning.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{
    ClearColor, Clock, Color, Controllers, Delay, Display, DisplaySettings, FrameStats, Port,
    Ps2Plugin, Quad, Recording, Text,
};
use bevy_state::prelude::*;
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

// ---------------------------------------------------------------------------------
// The game. Everything the guide prints as step 5 is between this line and the next
// one like it.
// ---------------------------------------------------------------------------------

/// Pixels: how far a bot sees, and how near it must come to catch.
const SIGHT: f32 = 150.0;
const TOUCH: f32 = 24.0;
/// Pixels a second.
const PLAYER_SPEED: f32 = 200.0;
const CHASE_SPEED: f32 = 120.0;
const SEARCH_SPEED: f32 = 80.0;
/// Seconds a bot looks before it gives chase, and searches before it gives up.
const NOTICE_SECONDS: f32 = 0.5;
const SEARCH_SECONDS: f32 = 2.0;

/// What a bot is doing. A component: each bot has its own.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Bot {
    /// Stands where it is.
    #[default]
    Idle,
    /// Has seen the player, and looks for [`NOTICE_SECONDS`] before it moves.
    Notice,
    /// Goes after the player.
    Chase,
    /// Goes to where it last saw the player, for [`SEARCH_SECONDS`].
    Search,
}

impl Bot {
    /// How long the state lasts by itself, if it ends by itself.
    fn seconds(self) -> Option<f32> {
        match self {
            Bot::Notice => Some(NOTICE_SECONDS),
            Bot::Search => Some(SEARCH_SECONDS),
            Bot::Idle | Bot::Chase => None,
        }
    }

    fn color(self) -> Color {
        match self {
            Bot::Idle => Color(90, 130, 230),
            Bot::Notice => Color(250, 220, 80),
            Bot::Chase => Color(230, 70, 60),
            Bot::Search => Color(250, 150, 40),
        }
    }
}

/// Where a bot last saw the player.
#[derive(Component, Default)]
struct LastSeen(Vec2);

/// A marker: the one entity the controller moves.
#[derive(Component)]
struct Player;

/// Where an entity stands when a game begins.
#[derive(Component)]
struct Start(Vec2);

/// A bot gives chase. Written by `decide`, read by whoever cares.
#[derive(Message)]
struct Spotted {
    bot: Entity,
}

/// The state of the whole game.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Playing,
    /// A bot has reached the player. START plays again.
    Caught,
}

/// How often a bot has given chase, for the line of text.
#[derive(Resource, Default)]
struct Chases(u32);

fn main() {
    println!("bot");
    App::new()
        // The frame clock: every run moves by the same steps, so the checks can be tight.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(Color(24, 28, 44)))
        .init_resource::<Chases>()
        .init_resource::<Story>()
        .init_state::<Game>()
        .add_message::<Spotted>()
        .add_systems(Startup, setup)
        .add_systems(OnEnter(Game::Playing), begin)
        .add_systems(OnEnter(Game::Caught), say_caught)
        .add_systems(
            Update,
            (
                start_script,
                // The game's rules, in this order, and only while it is played.
                (control, decide, enter, act, catch)
                    .chain()
                    .run_if(in_state(Game::Playing)),
                again.run_if(in_state(Game::Caught)),
                // In every state: a message is read whatever the game is doing.
                tell,
                witness,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}

fn setup(mut commands: Commands) {
    let square = |side: f32, color: Color| Quad {
        size: Vec2::splat(side),
        color,
    };
    let place = |at: Vec2, layer: f32| (Start(at), Transform::from_translation(at.extend(layer)));
    commands.spawn((
        Player,
        square(20.0, Color(240, 240, 230)),
        place(PLAYER_START, 2.0),
    ));
    for at in BOT_STARTS {
        // `Bot::default()` is `Idle`; its colour is set by `enter` in the first frame.
        commands.spawn((
            Bot::default(),
            LastSeen::default(),
            square(28.0, Bot::Idle.color()),
            place(at, 1.0),
        ));
    }
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 190.0, 5.0),
    ));
}

/// A game begins: everything stands where it started, and every bot is idle.
/// (The first time, this runs before `setup` and finds nothing: a game's first state
/// is entered before `Startup`.)
fn begin(
    mut all: Query<(&Start, &mut Transform)>,
    mut bots: Query<&mut Bot>,
    mut chases: ResMut<Chases>,
) {
    for (start, mut at) in &mut all {
        at.translation = start.0.extend(at.translation.z);
    }
    for mut bot in &mut bots {
        if *bot != Bot::Idle {
            *bot = Bot::Idle;
        }
    }
    chases.0 = 0;
}

/// The player's part: the stick moves its square.
fn control(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut players: Query<&mut Transform, With<Player>>,
) {
    let (Some(pad), Ok(mut at)) = (gamepads.iter().next(), players.single_mut()) else {
        return;
    };
    let mut stick = pad.left_stick();
    if stick.length_squared() < 0.04 {
        stick = pad.dpad();
    }
    let step = stick.clamp_length_max(1.0) * PLAYER_SPEED * time.delta_secs();
    at.translation = (at.translation.truncate() + step)
        .clamp(-FIELD, FIELD)
        .extend(at.translation.z);
}

/// Every change of a bot's state is made here and nowhere else: what the bot sees and
/// whether its timer has run out come in, and a state goes out.
fn decide(
    players: Query<&Transform, With<Player>>,
    mut bots: Query<(Entity, &mut Bot, &Transform, &mut LastSeen, Option<&Delay>)>,
    mut spotted: MessageWriter<Spotted>,
) {
    let Ok(player) = players.single() else { return };
    let player = player.translation.truncate();
    for (entity, mut bot, at, mut last, timer) in &mut bots {
        let sees = at.translation.truncate().distance(player) < SIGHT;
        if sees {
            last.0 = player;
        }
        let time_up = timer.is_some_and(Delay::finished);
        let next = match *bot {
            Bot::Idle | Bot::Search if sees => Bot::Notice,
            Bot::Notice if !sees => Bot::Search,
            Bot::Notice if time_up => Bot::Chase,
            Bot::Chase if !sees => Bot::Search,
            Bot::Search if time_up => Bot::Idle,
            same => same,
        };
        // Written only when it is another state: `Changed<Bot>` then means "entered".
        if next != *bot {
            *bot = next;
            if next == Bot::Chase {
                spotted.write(Spotted { bot: entity });
            }
        }
    }
}

/// What happens once, on entering a state. `Changed<Bot>` finds only the bots whose
/// state was written since this system last ran.
fn enter(mut entered: Query<(Entity, &Bot, &mut Quad), Changed<Bot>>, mut commands: Commands) {
    for (entity, &bot, mut quad) in &mut entered {
        quad.color = bot.color();
        // The engine counts a `Delay` down by itself; `decide` asks it.
        match bot.seconds() {
            Some(seconds) => commands.entity(entity).insert(Delay::new(seconds)),
            None => commands.entity(entity).remove::<Delay>(),
        };
    }
}

/// What happens every frame in a state: where the bot goes, and how fast.
fn act(
    time: Res<Time>,
    players: Query<&Transform, (With<Player>, Without<Bot>)>,
    mut bots: Query<(&Bot, &LastSeen, &mut Transform)>,
) {
    let Ok(player) = players.single() else { return };
    for (bot, last, mut at) in &mut bots {
        let (to, speed) = match bot {
            Bot::Idle | Bot::Notice => continue,
            Bot::Chase => (player.translation.truncate(), CHASE_SPEED),
            Bot::Search => (last.0, SEARCH_SPEED),
        };
        let way = to - at.translation.truncate();
        let step = speed * time.delta_secs();
        if way.length() > step {
            at.translation += (way.normalize() * step).extend(0.0);
        }
    }
}

/// A bot that gives chase has reached the player: the whole game changes state.
fn catch(
    players: Query<&Transform, With<Player>>,
    bots: Query<(&Bot, &Transform)>,
    mut next: ResMut<NextState<Game>>,
) {
    let Ok(player) = players.single() else { return };
    let player = player.translation.truncate();
    let caught = bots
        .iter()
        .any(|(bot, at)| *bot == Bot::Chase && at.translation.truncate().distance(player) < TOUCH);
    if caught {
        // Asked for here; the state changes at the start of the next frame.
        next.set(Game::Caught);
    }
}

/// On entering `Game::Caught`: the words. They go when the state is left.
fn say_caught(mut commands: Commands) {
    commands.spawn((
        Text::new("CAUGHT - START: AGAIN", 3, Color(255, 232, 150)),
        Transform::from_xyz(0.0, 0.0, 6.0),
        DespawnOnExit(Game::Caught),
    ));
}

/// In `Game::Caught`: START plays again. (`begin` runs when `Playing` is entered.)
fn again(gamepads: Query<&Gamepad>, mut next: ResMut<NextState<Game>>) {
    if gamepads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::Start))
    {
        next.set(Game::Playing);
    }
}

/// Reads the messages of the frame: counts the chases, and keeps the text up to date.
fn tell(
    mut spotted: MessageReader<Spotted>,
    mut chases: ResMut<Chases>,
    bots: Query<&Bot>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    chases.0 += spotted.read().count() as u32;
    let mut words = alloc::string::String::new();
    for bot in &bots {
        words.push_str(&format!("{bot:?} "));
    }
    let shown = format!("{words}  CHASES {}", chases.0);
    for mut text in &mut texts {
        // Written only when it differs: a write is what makes the engine draw it again.
        if text.text != shown {
            text.text = shown.clone();
        }
    }
}

// ---------------------------------------------------------------------------------
// The rest: where things stand, the recorded controller, and the checks.
// ---------------------------------------------------------------------------------

/// Half the field the player can walk in, in pixels.
const FIELD: Vec2 = Vec2::new(300.0, 170.0);
const PLAYER_START: Vec2 = Vec2::new(-151.0, 0.0);
/// The first bot is the one the script meets; the second is out of sight of the
/// script's whole walk.
const BOT_STARTS: [Vec2; 2] = [Vec2::new(150.0, 0.0), Vec2::new(250.0, 160.0)];

#[derive(Component)]
struct Hud;

/// The script's moments, in tenths of a second from its start (a tenth is a whole
/// number of frames at 50 and at 60 frames a second).
mod at {
    /// The player walks right from here, into the first bot's sight...
    pub const WALK_IN: u32 = 2;
    /// ...and stands, 141 pixels from the bot. The bot notices, then gives chase.
    pub const STAND: u32 = 10;
    /// It runs away to the left, faster than the bot, as far as the field goes...
    pub const RUN: u32 = 18;
    /// ...and stands there, out of sight, until the bot has searched and given up.
    pub const HIDE: u32 = 34;
    /// It walks back into sight...
    pub const BACK: u32 = 56;
    /// ...and stands until it is caught.
    pub const WAIT: u32 = 59;
    /// Caught by now, the stick is pushed for three tenths: nothing may move.
    pub const PUSH: u32 = 75;
    /// START is pressed.
    pub const START: u32 = 80;
    /// The checks report.
    pub const CHECK: u32 = 86;
}

/// The frame of the script that a moment of [`at`] falls on, at `hz` frames a second.
fn frame_of(tenths: u32, hz: u32) -> u32 {
    tenths * hz / 10
}

/// What the recorded controller does, part by part (the moments above).
fn script(hz: u32) -> Recording {
    let frames = |from: u32, to: u32| frame_of(to, hz) - frame_of(from, hz);
    Recording::new()
        .wait(frame_of(at::WALK_IN, hz))
        .stick(1.0, 0.0, frames(at::WALK_IN, at::STAND))
        .wait(frames(at::STAND, at::RUN))
        .stick(-1.0, 0.0, frames(at::RUN, at::HIDE))
        .wait(frames(at::HIDE, at::BACK))
        .stick(1.0, 0.0, frames(at::BACK, at::WAIT))
        .wait(frames(at::WAIT, at::PUSH))
        .stick(-1.0, 0.0, frames(at::PUSH, at::PUSH + 3))
        .wait(frames(at::PUSH + 3, at::START))
        .hold(GamepadButton::Start, 1)
        .wait(frames(at::START, at::CHECK))
}

/// The run so far, for the checks.
#[derive(Resource, Default)]
struct Story {
    /// The frame the recording started on, if it has, and the TV's frames a second.
    start: Option<u32>,
    hz: u32,
    /// How far the first bot was from the player in the frame before it first noticed
    /// it, and in that frame.
    noticed_from: Option<(f32, f32)>,
    last_distance: f32,
    /// The first bot's states, each with the frame (of the script) it was first seen in.
    states: Vec<(Bot, u32)>,
    /// How often `Changed<Bot>` found each of the two bots, once the script had begun.
    entered: [u32; 2],
    /// Frames in which the second bot was anything but idle.
    second_busy: u32,
    /// `Spotted` messages read, and whether each named the first bot.
    spotted: u32,
    spotted_first: bool,
    /// The game's states, each with the frame it was first seen in.
    games: Vec<(Game, u32)>,
    /// The frame `catch` saw the bot at the player.
    touched: Option<u32>,
    /// Frames in which the words of `Game::Caught` were on screen.
    words: u32,
    /// How far the player and the first bot moved in all the frames the game was caught.
    caught_moved: f32,
    last_player: Option<Vec2>,
    /// How far the first bot moved in all the frames it was idle or noticing.
    idle_moved: f32,
    last_place: Option<Vec2>,
}

/// F1 (or "Play by itself") once the game has begun, and the first frame of a test:
/// the recording from the start, in a new game.
fn start_script(
    stats: Res<FrameStats>,
    display: Res<Display>,
    mut story: ResMut<Story>,
    mut controllers: ResMut<Controllers>,
    mut next: ResMut<NextState<Game>>,
) {
    if story.start.is_some() || !bevy_ps2::self_play() {
        return;
    }
    controllers.play(Port::ONE, script(display.hz()));
    *story = Story {
        start: Some(stats.frame + 1),
        hz: display.hz(),
        ..Story::default()
    };
    // Entering the state again runs `begin`.
    next.set(Game::Playing);
}

/// Notes what happened this frame. Runs after the game's systems.
#[allow(clippy::too_many_arguments)]
fn witness(
    stats: Res<FrameStats>,
    game: Res<State<Game>>,
    mut story: ResMut<Story>,
    mut spotted: MessageReader<Spotted>,
    players: Query<&Transform, With<Player>>,
    bots: Query<(Entity, &Bot, &Transform, &Start)>,
    changed: Query<Entity, Changed<Bot>>,
    words: Query<(), With<DespawnOnExit<Game>>>,
) {
    let Some(frame) = story.start.and_then(|start| stats.frame.checked_sub(start)) else {
        spotted.clear();
        return;
    };
    if frame > frame_of(at::CHECK, story.hz) {
        return;
    }
    // The first bot is the one that started at the first place.
    let the_first = bots.iter().find(|(.., start)| start.0 == BOT_STARTS[0]);
    let (Some((first, &state, at, _)), Ok(player)) = (the_first, players.single()) else {
        return;
    };
    if story.states.last().is_none_or(|&(last, _)| last != state) {
        story.states.push((state, frame));
    }
    if story
        .games
        .last()
        .is_none_or(|&(last, _)| last != *game.get())
    {
        story.games.push((*game.get(), frame));
    }
    for entity in &changed {
        story.entered[(entity != first) as usize] += 1;
    }
    story.second_busy += bots
        .iter()
        .filter(|(entity, bot, ..)| *entity != first && **bot != Bot::Idle)
        .count() as u32;
    for message in spotted.read() {
        story.spotted += 1;
        story.spotted_first = message.bot == first;
    }
    let place = at.translation.truncate();
    let distance = place.distance(player.translation.truncate());
    if state == Bot::Notice && story.noticed_from.is_none() {
        story.noticed_from = Some((story.last_distance, distance));
    }
    story.last_distance = distance;
    if state == Bot::Chase
        && story.touched.is_none()
        && place.distance(player.translation.truncate()) < TOUCH
    {
        story.touched = Some(frame);
    }
    if matches!(state, Bot::Idle | Bot::Notice)
        && let Some(last) = story.last_place
        && *game.get() == Game::Playing
        && frame < frame_of(at::START, story.hz)
    {
        story.idle_moved += place.distance(last);
    }
    let player = player.translation.truncate();
    if *game.get() == Game::Caught
        && let (Some(last), Some(last_player)) = (story.last_place, story.last_player)
    {
        story.caught_moved += place.distance(last) + player.distance(last_player);
    }
    story.last_player = Some(player);
    story.last_place = Some(place);
    story.words += words.iter().count() as u32;
}

/// Runs at the start of every frame; reports at [`at::CHECK`].
fn checks(
    stats: Res<FrameStats>,
    time: Res<Time>,
    story: Res<Story>,
    chases: Res<Chases>,
    game: Res<State<Game>>,
    all: Query<(&Start, &Transform)>,
    bots: Query<(&Bot, Has<Delay>)>,
) {
    let Some(frame) = story.start.and_then(|start| stats.frame.checked_sub(start)) else {
        return;
    };
    if frame != frame_of(at::CHECK, story.hz) {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: first bot {:?}, entered {:?}, spotted {}, game {:?}, touched {:?}, words {}, work {} us",
        stats.frame,
        story.states,
        story.entered,
        story.spotted,
        story.games,
        story.touched,
        story.words,
        stats.work_micros
    );
    // The frame a state was first seen in, the `n`th time the first bot was in it.
    let seen = |wanted: Bot, n: usize| {
        story
            .states
            .iter()
            .filter(|(state, _)| *state == wanted)
            .nth(n)
            .map(|&(_, frame)| frame)
    };
    let order: Vec<Bot> = story.states.iter().map(|&(state, _)| state).collect();
    use Bot::{Chase, Idle, Notice, Search};
    t.check(
        "the first bot went idle, notice, chase, search, idle; then notice and chase again, and idle in the new game",
        order == [Idle, Notice, Chase, Search, Idle, Notice, Chase, Idle],
    );
    // Whether `frames` frames are the wait of `seconds`: the first number of frames
    // that is not shorter. (25 at 50 frames a second for half a second; 31 at 60,
    // where 30 frames of the clock are a little under it.)
    let step = time.delta();
    let waited = |frames: u32, seconds: f32| {
        let wait = core::time::Duration::from_secs_f32(seconds);
        step * frames >= wait && step * (frames - 1) < wait
    };
    t.check(
        "it noticed in the frame the player came within its sight",
        story
            .noticed_from
            .is_some_and(|(before, then)| before >= SIGHT && then < SIGHT)
            && seen(Notice, 0).is_some_and(|notice| notice < frame_of(at::STAND, story.hz)),
    );
    t.check(
        "it looked for half a second before it gave chase, both times",
        (0..2).all(|n| {
            seen(Notice, n)
                .zip(seen(Chase, n))
                .is_some_and(|(notice, chase)| waited(chase - notice, NOTICE_SECONDS))
        }),
    );
    t.check(
        "it searched for two seconds after it lost sight of the player, and gave up",
        seen(Search, 0)
            .zip(seen(Idle, 1))
            .is_some_and(|(search, idle)| waited(idle - search, SEARCH_SECONDS))
            && seen(Search, 0).is_some_and(|search| search > frame_of(at::RUN, story.hz)),
    );
    t.check("idle and noticing it stands still", story.idle_moved == 0.0);
    t.check(
        "Changed<Bot> found it once for each state it entered",
        story.entered[0] == order.len() as u32 - 1,
    );
    t.check(
        "the second bot, out of sight, was idle all the time and never entered a state: each bot has its own",
        story.second_busy == 0 && story.entered[1] == 0,
    );
    t.check(
        "a message was written each time it gave chase, and read by another system",
        story.spotted == 2 && story.spotted_first,
    );
    let playing_again = story.games.get(2).map(|&(_, frame)| frame);
    let caught = story.games.get(1).map(|&(_, frame)| frame);
    t.check(
        "the game went playing, caught, playing",
        story
            .games
            .iter()
            .map(|&(game, _)| game)
            .collect::<Vec<_>>()
            == [Game::Playing, Game::Caught, Game::Playing]
            && *game.get() == Game::Playing,
    );
    t.check(
        "the game was caught in the frame after the bot reached the player: a state asked for is entered next frame",
        story.touched.zip(caught).is_some_and(|(touched, caught)| caught == touched + 1),
    );
    t.check(
        "caught, nothing moves though the stick is pushed: the rules run only while the game is played",
        caught.is_some_and(|caught| caught < frame_of(at::PUSH, story.hz))
            && story.caught_moved == 0.0,
    );
    t.check(
        "the words of the caught state were there while it lasted, and went with it",
        caught
            .zip(playing_again)
            .is_some_and(|(caught, again)| story.words == again - caught),
    );
    t.check(
        "START began a new game the frame after: everything at its start, every bot idle, no timer left",
        playing_again == Some(frame_of(at::START, story.hz) + 1)
            && all
                .iter()
                .all(|(start, at)| at.translation.truncate() == start.0)
            && bots.iter().all(|(bot, timer)| *bot == Bot::Idle && !timer)
            && chases.0 == 0,
    );
    t.check("something was drawn", stats.quads == 3 && stats.texts == 1);
    t.report(); // the test runner stops here; the controller is yours from now on
}
