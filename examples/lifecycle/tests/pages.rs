//! The small snippets of the chapter "How a game runs" (docs/lifecycle), compiled.
//!
//! The pages quote two kinds of code: pieces of real examples (examples/lifecycle,
//! examples/doors, examples/workflow), and for each page a smallest snippet written for the page. The
//! second kind lives here, one module a page, laid out as the page prints it, so that
//! it is compiled with the workspace. The test at the end reads the pages and fails if
//! a Rust snippet in them is in neither place: a snippet that was edited in a page
//! alone, and may no longer compile.
//!
//! Run it with `cargo test -p lifecycle --test pages`.
#![allow(dead_code, unused_imports, unused_mut, unused_variables, clippy::all)]

use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::Vec2;
use bevy_ps2::{Color, LevelFlowPlugin, LevelLoaded, Levels, Ps2Plugin, Quad};
use bevy_state::prelude::*;
use bevy_time::Time;
use bevy_transform::components::Transform;
use core::time::Duration;

#[derive(Component)]
struct Cloud;

#[derive(Resource, Default)]
struct Score(u32);

fn nothing() {}

#[rustfmt::skip]
mod index {
    use super::*;

#[derive(Component)]
struct Coin { speed: f32 }

/// Runs once a frame, for all coins at once: there is no `Coin::_process`.
fn fall(time: Res<Time>, mut coins: Query<(&Coin, &mut Transform)>) {
    for (coin, mut at) in &mut coins {
        at.translation.y -= coin.speed * time.delta_secs();
    }
}
}

#[rustfmt::skip]
mod overview {
    use super::*;
    use super::{nothing as setup, nothing as start_round, nothing as play, nothing as end_round};

    #[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
    enum Game { #[default] Title, Playing }

fn main() {
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .init_state::<Game>()
        .add_systems(Startup, setup)                    // once, before the first frame
        .add_systems(OnEnter(Game::Playing), start_round) // once, each time play begins
        .add_systems(Update, play.run_if(in_state(Game::Playing))) // every frame of play
        .add_systems(OnExit(Game::Playing), end_round)  // once, each time play ends
        .run();
}
}

#[rustfmt::skip]
mod startup {
    use super::*;

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Quad { size: Vec2::splat(64.0), color: Color(255, 200, 40) },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}
}

#[rustfmt::skip]
mod update {
    use super::*;

#[derive(Component)]
struct Coin { speed: f32 }

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Update, fall).run();
}

/// Every frame, for every entity with a `Coin` and a `Transform`.
fn fall(time: Res<Time>, mut coins: Query<(&Coin, &mut Transform)>) {
    for (coin, mut at) in &mut coins {
        at.translation.y -= coin.speed * time.delta_secs();
    }
}
}

#[rustfmt::skip]
mod states {
    use super::{nothing as start_round, nothing as play};
    use super::{App, Gamepad, GamepadButton, IntoScheduleConfigs, Ps2Plugin, Query, ResMut, Update};

use bevy_state::prelude::*;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Title,
    Playing,
}

fn main() {
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .init_state::<Game>()                              // begins in Game::Title
        .add_systems(OnEnter(Game::Playing), start_round)  // once, when play begins
        .add_systems(Update, start.run_if(in_state(Game::Title)))
        .add_systems(Update, play.run_if(in_state(Game::Playing)))
        .run();
}

/// On the title: START begins the game.
fn start(gamepads: Query<&Gamepad>, mut next: ResMut<NextState<Game>>) {
    if gamepads.iter().any(|pad| pad.just_pressed(GamepadButton::Start)) {
        next.set(Game::Playing);
    }
}

    /// (Recipes: start the round again.)
    fn again(mut next: ResMut<NextState<Game>>) {
next.set(Game::Playing);    // while playing: a new round
    }
}

#[rustfmt::skip]
mod pause {
    use super::*;
    use super::{nothing as walk, nothing as enemies, nothing as hud};

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game { #[default] Title, Playing, Over }

/// Exists only while the game is `Game::Playing`, and begins as `Running` each time.
#[derive(SubStates, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[source(Game = Game::Playing)]
enum Play { #[default] Running, Paused }

fn main() {
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .init_state::<Game>()
        .add_sub_state::<Play>()
        // The rules of the game stop when it is not running. The HUD does not.
        .add_systems(Update, (walk, enemies).run_if(in_state(Play::Running)))
        .add_systems(Update, hud.run_if(in_state(Game::Playing)))
        .run();
}
}

#[rustfmt::skip]
mod objects {
    use super::*;

#[derive(Component)]
struct Enemy;

#[derive(Component)]
struct Health(u32);

/// Runs every frame; the query is empty unless an `Enemy` was added since last time.
fn equip(new: Query<Entity, Added<Enemy>>, mut commands: Commands) {
    for enemy in &new {
        commands.entity(enemy).insert(Health(3));
    }
}
}

#[rustfmt::skip]
mod messages {
    use super::*;

#[derive(Message)]
struct Caught;

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(Score::default())
        .add_message::<Caught>()                   // once, for each message type
        .add_systems(Update, (catch, cheer).chain())
        .run();
}

fn catch(mut caught: MessageWriter<Caught>) {
    caught.write(Caught);
}

fn cheer(mut caught: MessageReader<Caught>, mut score: ResMut<Score>) {
    for _ in caught.read() {
        score.0 += 1;
    }
}
}

#[rustfmt::skip]
mod commands {
    use super::*;

    #[derive(Component)]
    struct Coin;

fn spawn_coin(mut commands: Commands, coins: Query<(), With<Coin>>) {
    let before = coins.iter().count();
    commands.spawn((Coin, Transform::IDENTITY));
    // Still `before`: the coin does not exist yet.
    assert_eq!(coins.iter().count(), before);
}

    fn keep_the_id(mut commands: Commands) {
let coin = commands.spawn(Coin).id();
commands.entity(coin).insert(Transform::from_xyz(10.0, 0.0, 0.0));
    }
}

#[rustfmt::skip]
mod fixed_frame {
    use super::*;

fn drift(time: Res<Time>, mut clouds: Query<&mut Transform, With<Cloud>>) {
    for mut cloud in &mut clouds {
        // 30 pixels a second, at 50 Hz and at 60 Hz alike.
        cloud.translation.x += 30.0 * time.delta_secs();
    }
}
}

#[rustfmt::skip]
mod levels {
    use super::*;

    #[derive(Component)]
    struct Enemy;

fn main() {
    App::new()
        .add_plugins((Ps2Plugin, LevelFlowPlugin))
        .add_systems(Startup, setup)
        .add_systems(Update, arrive)
        .run();
}

fn setup(mut levels: ResMut<Levels>) {
    levels.switch_to("Hall");            // ask; nothing is loaded yet
}

/// Runs its loop once for each level that arrives.
fn arrive(mut loaded: MessageReader<LevelLoaded>, mut commands: Commands) {
    for level in loaded.read() {
        commands.spawn((Enemy, ChildOf(level.root)));   // goes when the level goes
    }
}
}

#[rustfmt::skip]
mod recipes {
    use super::*;
    use super::{
        nothing as open_title, nothing as start_round, nothing as open_over,
        nothing as pause_clock, nothing as resume_clock, nothing as pause_button,
        nothing as press, nothing as count, nothing as menus, nothing as hud,
        nothing as spawn_wave,
    };

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Title,
    Playing,
    Over,
}

#[derive(SubStates, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[source(Game = Game::Playing)]
enum Play {
    #[default]
    Running,
    Paused,
}

fn main() {
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .insert_resource(Score::default())            // what OnEnter needs: made here
        .init_state::<Game>()
        .add_sub_state::<Play>()
        // Each screen builds itself when entered; `DespawnOnExit` removes it.
        .add_systems(OnEnter(Game::Title), open_title)
        .add_systems(OnEnter(Game::Playing), start_round)
        .add_systems(OnEnter(Game::Over), open_over)
        .add_systems(OnEnter(Play::Paused), pause_clock)
        .add_systems(OnExit(Play::Paused), resume_clock)
        // START: read early, so that a pause is there in the same frame.
        .add_systems(PreUpdate, pause_button)
        // The rules run only while the game runs; what is shown, always.
        .add_systems(Update, (press, count).chain().run_if(in_state(Play::Running)))
        .add_systems(Update, menus.run_if(not(in_state(Game::Playing))))
        .add_systems(Update, hud)
        .run();
}

    mod every {
        use super::*;
use bevy_time::common_conditions::on_timer;

fn main() {
    App::new()
        .add_plugins(Ps2Plugin)
        .add_systems(Update, spawn_wave.run_if(on_timer(Duration::from_millis(200))))
        .run();
}
    }
}

/// The lines of a text without their indents, the empty ones left out.
fn lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

/// Every Rust snippet of the chapter is code that is compiled: a run of lines of one of
/// the examples it quotes, or of this file. (A line of three dots in a snippet stands
/// for lines left out: the pieces on either side are looked for one by one.)
/// The pages say that a game with states and no `StatesPlugin` stops while it is built,
/// with a message that names the plugin. Bevy writes that message; this keeps it true.
#[test]
#[should_panic(expected = "Did you forget to add StatesPlugin")]
fn states_without_the_plugin_stop_with_a_message_that_names_it() {
    #[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
    enum Game {
        #[default]
        Title,
    }
    App::new().init_state::<Game>();
}

#[test]
fn every_snippet_of_the_chapter_is_compiled_code() {
    let sources = [
        lines(include_str!("../src/lib.rs")),
        lines(include_str!("../../doors/src/lib.rs")),
        // (The page on one object quotes the kinds of examples/workflow.)
        lines(include_str!("../../workflow/src/lib.rs")),
        lines(include_str!("../../workflow/src/kinds/lamp.rs")),
        lines(include_str!("pages.rs")),
    ];
    let pages = [
        (
            "README.md",
            include_str!("../../../docs/lifecycle/README.md"),
        ),
        (
            "overview.md",
            include_str!("../../../docs/lifecycle/overview.md"),
        ),
        (
            "startup.md",
            include_str!("../../../docs/lifecycle/startup.md"),
        ),
        (
            "update.md",
            include_str!("../../../docs/lifecycle/update.md"),
        ),
        (
            "states.md",
            include_str!("../../../docs/lifecycle/states.md"),
        ),
        ("pause.md", include_str!("../../../docs/lifecycle/pause.md")),
        (
            "objects.md",
            include_str!("../../../docs/lifecycle/objects.md"),
        ),
        (
            "messages.md",
            include_str!("../../../docs/lifecycle/messages.md"),
        ),
        (
            "commands.md",
            include_str!("../../../docs/lifecycle/commands.md"),
        ),
        (
            "engine.md",
            include_str!("../../../docs/lifecycle/engine.md"),
        ),
        (
            "fixed-frame.md",
            include_str!("../../../docs/lifecycle/fixed-frame.md"),
        ),
        (
            "levels.md",
            include_str!("../../../docs/lifecycle/levels.md"),
        ),
        (
            "recipes.md",
            include_str!("../../../docs/lifecycle/recipes.md"),
        ),
    ];
    let (mut snippets, mut missing) = (0, Vec::new());
    for (name, page) in pages {
        // Odd pieces between the fences are snippets.
        for (at, snippet) in page.split("```").enumerate() {
            let Some(code) = snippet.strip_prefix("rust\n") else {
                continue;
            };
            assert!(at % 2 == 1, "{name}: a fence is not closed");
            snippets += 1;
            let wanted = lines(code);
            for piece in wanted.split(|line| *line == "...") {
                let found = piece.is_empty()
                    || sources
                        .iter()
                        .any(|source| source.windows(piece.len()).any(|run| run == piece));
                if !found {
                    missing.push(format!("{name}: {}", piece[0]));
                }
            }
        }
    }
    assert!(snippets >= 60, "only {snippets} snippets found");
    assert!(
        missing.is_empty(),
        "snippets that are not compiled code, by their first line:\n{}",
        missing.join("\n")
    );
}
