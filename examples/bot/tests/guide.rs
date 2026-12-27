//! The code of the guide "ECS and state machines" (docs/ecs-and-state-machines.md,
//! docs/ecs/the-bot.md and docs/ecs/before-and-after.md), compiled.
//!
//! The guide quotes three kinds of code: pieces of real examples (this one, guards,
//! states, actors, doors, lifecycle, bricks, hopper, bumps, gleamway), the earlier
//! steps of the bot (the example itself is the last step), and a few pieces as they
//! were before an example was moved to components ("before and after"). The second and
//! third kind live here, so that they are compiled with the workspace. The test at the
//! end reads the guide and fails if a Rust snippet in it is in none of those places: a
//! snippet that was edited in the guide alone, and may no longer compile.
//!
//! Run it with `cargo test -p bot --test guide`.
#![allow(dead_code, unused_imports, unused_mut, unused_variables, clippy::all)]

use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{Color, Delay, Ps2Plugin, Quad};
use bevy_state::prelude::*;
use bevy_time::Time;
use bevy_transform::components::Transform;

const SIGHT: f32 = 150.0;
const PLAYER_SPEED: f32 = 200.0;
const CHASE_SPEED: f32 = 120.0;
const SEARCH_SPEED: f32 = 80.0;
const NOTICE_SECONDS: f32 = 0.5;
const SEARCH_SECONDS: f32 = 2.0;

const WHITE: Color = Color(240, 240, 230);
const BLUE: Color = Color(90, 130, 230);
const YELLOW: Color = Color(250, 220, 80);
const RED: Color = Color(230, 70, 60);
const ORANGE: Color = Color(250, 150, 40);

fn square(side: f32, color: Color) -> Quad {
    Quad {
        size: Vec2::splat(side),
        color,
    }
}

/// The stick moves the player's square. The same in every step.
fn control(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut players: Query<&mut Transform, With<step_1::Player>>,
) {
    let (Some(pad), Ok(mut at)) = (gamepads.iter().next(), players.single_mut()) else {
        return;
    };
    let step = pad.left_stick().clamp_length_max(1.0) * PLAYER_SPEED * time.delta_secs();
    at.translation += step.extend(0.0);
}

/// Step 1: components are data, a marker says what a thing is, a system is a function
/// over a query.
mod step_1 {
    use super::*;

    /// A marker: no data, it only says "this entity is the player".
    #[derive(Component)]
    pub struct Player;

    /// Data: how fast this entity goes after the player, in pixels a second.
    #[derive(Component)]
    struct Chaser {
        speed: f32,
    }

    fn main() {
        App::new()
            .add_plugins(Ps2Plugin)
            .add_systems(Startup, setup)
            .add_systems(Update, (control, chase).chain())
            .run();
    }

    fn setup(mut commands: Commands) {
        // An entity is what its components say it is: a white square the stick moves...
        commands.spawn((
            Player,
            square(20.0, WHITE),
            Transform::from_xyz(-150.0, 0.0, 2.0),
        ));
        // ...and two blue ones that come after it, one slower than the other.
        for (x, speed) in [(150.0, 120.0), (250.0, 60.0)] {
            commands.spawn((
                Chaser { speed },
                square(28.0, BLUE),
                Transform::from_xyz(x, 0.0, 1.0),
            ));
        }
    }

    /// Runs once a frame, for every entity with a `Chaser` and a `Transform`.
    fn chase(
        time: Res<Time>,
        players: Query<&Transform, (With<Player>, Without<Chaser>)>,
        mut chasers: Query<(&Chaser, &mut Transform)>,
    ) {
        let Ok(player) = players.single() else { return };
        for (chaser, mut at) in &mut chasers {
            let way = (player.translation - at.translation).truncate();
            let step = chaser.speed * time.delta_secs();
            if way.length() > step {
                at.translation += (way.normalize() * step).extend(0.0);
            }
        }
    }
}

/// Step 2: a state for each bot, in a component; one system changes it, one acts on it.
mod step_2 {
    use super::step_1::Player;
    use super::*;

    /// What a bot is doing. A component: each bot has its own.
    #[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
    enum Bot {
        #[default]
        Idle,
        Chase,
    }

    fn main() {
        App::new()
            .add_plugins(Ps2Plugin)
            .add_systems(Startup, setup)
            .add_systems(Update, (control, decide, act).chain())
            .run();
    }

    fn setup(mut commands: Commands) {
        commands.spawn((
            Player,
            square(20.0, WHITE),
            Transform::from_xyz(-150.0, 0.0, 2.0),
        ));
        for x in [150.0, 250.0] {
            commands.spawn((
                Bot::Idle,
                square(28.0, BLUE),
                Transform::from_xyz(x, 0.0, 1.0),
            ));
        }
    }

    /// Changes the state: the only system that does.
    fn decide(players: Query<&Transform, With<Player>>, mut bots: Query<(&mut Bot, &Transform)>) {
        let Ok(player) = players.single() else { return };
        for (mut bot, at) in &mut bots {
            let sees = at.translation.distance(player.translation) < SIGHT;
            let next = if sees { Bot::Chase } else { Bot::Idle };
            if next != *bot {
                *bot = next;
            }
        }
    }

    /// Does what the state says, every frame.
    fn act(
        time: Res<Time>,
        players: Query<&Transform, (With<Player>, Without<Bot>)>,
        mut bots: Query<(&Bot, &mut Transform, &mut Quad)>,
    ) {
        let Ok(player) = players.single() else { return };
        for (bot, mut at, mut quad) in &mut bots {
            match bot {
                Bot::Idle => quad.color = BLUE,
                Bot::Chase => {
                    quad.color = RED;
                    let way = (player.translation - at.translation).truncate();
                    let step = CHASE_SPEED * time.delta_secs();
                    if way.length() > step {
                        at.translation += (way.normalize() * step).extend(0.0);
                    }
                }
            }
        }
    }
}

/// Step 3: a state that ends by itself (a timer), and what happens once on entering.
mod step_3 {
    use super::step_1::Player;
    use super::*;

    #[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
    enum Bot {
        #[default]
        Idle,
        /// Has seen the player, and looks for half a second before it moves.
        Notice,
        Chase,
    }

    impl Bot {
        fn color(self) -> Color {
            match self {
                Bot::Idle => BLUE,
                Bot::Notice => YELLOW,
                Bot::Chase => RED,
            }
        }
    }

    fn main() {
        App::new()
            .add_plugins(Ps2Plugin)
            .add_systems(Startup, setup)
            .add_systems(Update, (control, decide, enter, act).chain())
            .run();
    }

    fn setup(mut commands: Commands) {
        commands.spawn((
            Player,
            square(20.0, WHITE),
            Transform::from_xyz(-150.0, 0.0, 2.0),
        ));
        for x in [150.0, 250.0] {
            commands.spawn((
                Bot::Idle,
                square(28.0, BLUE),
                Transform::from_xyz(x, 0.0, 1.0),
            ));
        }
    }

    fn decide(
        players: Query<&Transform, With<Player>>,
        mut bots: Query<(&mut Bot, &Transform, Option<&Delay>)>,
    ) {
        let Ok(player) = players.single() else { return };
        for (mut bot, at, timer) in &mut bots {
            let sees = at.translation.distance(player.translation) < SIGHT;
            let time_up = timer.is_some_and(Delay::finished);
            let next = match *bot {
                Bot::Idle if sees => Bot::Notice,
                Bot::Notice if time_up => Bot::Chase,
                Bot::Notice | Bot::Chase if !sees => Bot::Idle,
                same => same,
            };
            // Written only when it is another state: `Changed<Bot>` then means "entered".
            if next != *bot {
                *bot = next;
            }
        }
    }

    /// What happens once, on entering a state.
    fn enter(mut entered: Query<(Entity, &Bot, &mut Quad), Changed<Bot>>, mut commands: Commands) {
        for (entity, &bot, mut quad) in &mut entered {
            quad.color = bot.color();
            // The engine counts a `Delay` down by itself; `decide` asks it.
            if bot == Bot::Notice {
                commands.entity(entity).insert(Delay::new(NOTICE_SECONDS));
            } else {
                commands.entity(entity).remove::<Delay>();
            }
        }
    }

    fn act(
        time: Res<Time>,
        players: Query<&Transform, (With<Player>, Without<Bot>)>,
        mut bots: Query<(&Bot, &mut Transform)>,
    ) {
        let Ok(player) = players.single() else { return };
        for (bot, mut at) in &mut bots {
            if *bot != Bot::Chase {
                continue;
            }
            let way = (player.translation - at.translation).truncate();
            let step = CHASE_SPEED * time.delta_secs();
            if way.length() > step {
                at.translation += (way.normalize() * step).extend(0.0);
            }
        }
    }
}

/// Step 4: a state that needs something remembered, and a message to other systems.
mod step_4 {
    use super::step_1::Player;
    use super::*;

    #[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
    enum Bot {
        #[default]
        Idle,
        Notice,
        Chase,
        /// Goes to where it last saw the player, for two seconds.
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
                Bot::Idle => BLUE,
                Bot::Notice => YELLOW,
                Bot::Chase => RED,
                Bot::Search => ORANGE,
            }
        }
    }

    /// Where a bot last saw the player.
    #[derive(Component, Default)]
    struct LastSeen(Vec2);

    /// A bot gives chase. Written by `decide`, read by whoever cares.
    #[derive(Message)]
    struct Spotted {
        bot: Entity,
    }

    #[derive(Resource, Default)]
    struct Chases(u32);

    fn main() {
        App::new()
            .add_plugins(Ps2Plugin)
            .init_resource::<Chases>()
            .add_message::<Spotted>()
            .add_systems(Startup, setup)
            .add_systems(Update, (control, decide, enter, act, tell).chain())
            .run();
    }

    fn setup(mut commands: Commands) {
        commands.spawn((
            Player,
            square(20.0, WHITE),
            Transform::from_xyz(-150.0, 0.0, 2.0),
        ));
        for x in [150.0, 250.0] {
            commands.spawn((
                Bot::Idle,
                LastSeen::default(),
                square(28.0, BLUE),
                Transform::from_xyz(x, 0.0, 1.0),
            ));
        }
    }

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
            if next != *bot {
                *bot = next;
                if next == Bot::Chase {
                    spotted.write(Spotted { bot: entity });
                }
            }
        }
    }

    fn enter(mut entered: Query<(Entity, &Bot, &mut Quad), Changed<Bot>>, mut commands: Commands) {
        for (entity, &bot, mut quad) in &mut entered {
            quad.color = bot.color();
            match bot.seconds() {
                Some(seconds) => commands.entity(entity).insert(Delay::new(seconds)),
                None => commands.entity(entity).remove::<Delay>(),
            };
        }
    }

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

    /// Another system hears of it, the same frame (it runs after `decide`).
    fn tell(mut spotted: MessageReader<Spotted>, mut chases: ResMut<Chases>) {
        chases.0 += spotted.read().count() as u32;
    }
}

/// Pieces of examples as they were before they were moved to components and states,
/// shortened to what the guide shows. (What they are now is in the examples.)
mod before {
    use super::*;
    use bevy_ps2::{PropSpawn, Properties};
    use bevy_transform::components::GlobalTransform;

    /// examples/bricks: the phase was a field, and one system did every phase's work.
    mod one_function {
        use super::*;

        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Phase {
            Serve,
            Play,
            Lost,
        }

        #[derive(Resource)]
        struct Game {
            phase: Phase,
            score: u32,
        }

        #[derive(Resource, Default)]
        struct Intent {
            serve: bool,
            restart: bool,
        }

        #[derive(Component)]
        struct Ball {
            velocity: Vec2,
        }

        const BALL_SPEED: f32 = 190.0;

        fn hang_the_wall(commands: &mut Commands) {}

        fn play(
            mut commands: Commands,
            intent: Res<Intent>,
            mut game: ResMut<Game>,
            mut balls: Query<(&mut Transform, &mut Ball)>,
        ) {
            let Ok((mut at, mut ball)) = balls.single_mut() else {
                return;
            };
            match game.phase {
                Phase::Serve => {
                    if intent.serve {
                        ball.velocity = Vec2::new(0.45, 1.0).normalize() * BALL_SPEED;
                        game.phase = Phase::Play;
                    }
                    return;
                }
                Phase::Lost => {
                    if intent.restart {
                        hang_the_wall(&mut commands);
                        game.score = 0;
                        game.phase = Phase::Serve;
                    }
                    return;
                }
                Phase::Play => {}
            }
            // Sixty lines of the ball's flight follow, in the same function.
        }
    }

    /// examples/hopper: what a thing is was asked of its properties, by name, in every
    /// system that cared, every frame.
    mod by_name {
        use super::*;

        const REACH: f32 = 0.9;

        #[derive(Resource)]
        struct Run {
            gems: u32,
        }

        #[derive(Component)]
        struct Hopper;

        fn collect(
            mut commands: Commands,
            mut run: ResMut<Run>,
            hoppers: Query<&Transform, With<Hopper>>,
            gems: Query<(Entity, &GlobalTransform, &Properties), With<PropSpawn>>,
        ) {
            let Ok(hopper) = hoppers.single() else { return };
            for (marker, at, properties) in &gems {
                if properties.has("Pickup") && at.translation().distance(hopper.translation) < REACH
                {
                    commands.entity(marker).despawn();
                    run.gems += 1;
                }
            }
        }
    }

    /// examples/hopper: the game walked its character itself.
    mod by_hand {
        use super::*;
        use bevy_math::Quat;
        use bevy_ps2::{Character, SceneId, Scenes};

        const SPEED: f32 = 4.0;

        #[derive(Resource, Default)]
        struct Intent {
            walk: Vec2,
            jump: bool,
        }

        #[derive(Resource)]
        struct Run {
            level: SceneId,
        }

        #[derive(Component)]
        struct Hopper;

        fn hop(
            time: Res<Time>,
            intent: Res<Intent>,
            scenes: Res<Scenes>,
            run: Res<Run>,
            mut hoppers: Query<(&mut Transform, &mut Character), With<Hopper>>,
        ) {
            let (Ok((mut at, mut hopper)), Some(collision)) =
                (hoppers.single_mut(), scenes.collision(run.level))
            else {
                return;
            };
            let dt = time.delta_secs().min(0.05);
            let velocity = Vec3::new(intent.walk.x, 0.0, -intent.walk.y) * SPEED;
            at.translation = hopper.walk(collision, at.translation, velocity, intent.jump, dt);
            if velocity.length_squared() > 0.0 {
                let facing = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.normalize());
                at.rotation = at.rotation.slerp(facing, (12.0 * dt).min(1.0));
            }
        }
    }

    /// examples/gleamway: the character that stays from level to level was an entity
    /// kept in a resource.
    mod by_handle {
        use super::*;
        use bevy_ps2::Character;

        #[derive(Resource, Default)]
        struct Run {
            player: Option<Entity>,
        }

        fn arrive(
            mut commands: Commands,
            mut run: ResMut<Run>,
            mut players: Query<(&mut Transform, &mut Character)>,
        ) {
            let start = Vec3::ZERO;
            let player = match run.player {
                Some(player) => {
                    if let Ok((mut at, mut character)) = players.get_mut(player) {
                        *at = Transform::from_translation(start);
                        character.rising = 0.0;
                    }
                    player
                }
                None => {
                    let player = commands.spawn(Transform::from_translation(start)).id();
                    run.player = Some(player);
                    player
                }
            };
        }
    }
}

/// The common mistakes of the guide's last part, each as it is made and as it is put
/// right.
mod mistakes {
    use super::step_1::Player;
    use super::*;

    #[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
    enum Bot {
        #[default]
        Idle,
        Chase,
    }

    #[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
    enum Game {
        #[default]
        Playing,
        Caught,
    }

    /// One fact in two places.
    mod two_places {
        use super::*;

        #[derive(Component)]
        struct Chasing(bool);

        // Wrong: the same fact twice. Nothing keeps them alike.
        fn spawn_wrong(mut commands: Commands) {
            commands.spawn((Bot::Chase, Chasing(false)));
        }

        // Right: one component is the state, and what follows from it is asked of it.
        fn is_chasing(bot: &Bot) -> bool {
            *bot == Bot::Chase
        }
    }

    /// A state asked for is not the state yet.
    mod same_frame {
        use super::*;

        // Wrong: `set` asks for the state; `state` is what it was when the frame began.
        fn catch_wrong(state: Res<State<Game>>, mut next: ResMut<NextState<Game>>) {
            next.set(Game::Caught);
            if *state.get() == Game::Caught {
                // never in this frame
            }
        }

        // Right: what belongs to the new state is a system of its own.
        fn main() {
            App::new()
                .add_systems(OnEnter(Game::Caught), say_caught)
                .add_systems(Update, comfort.run_if(in_state(Game::Caught)));
        }

        fn say_caught() {}
        fn comfort() {}
    }

    /// Two systems about the same thing, in no order.
    mod unordered {
        use super::*;

        fn decide() {}
        fn enter() {}
        fn act() {}

        // Wrong: three systems, in whatever order Bevy picks, and it may pick another
        // one in the next build.
        fn main_wrong() {
            App::new().add_systems(Update, (decide, enter, act));
        }

        // Right: said once, where the systems are added.
        fn main() {
            App::new().add_systems(Update, (decide, enter, act).chain());
        }
    }

    /// A message read behind a run condition.
    mod gated_reader {
        use super::*;
        use bevy_ps2::LevelLoaded;

        fn level_in(mut loaded: MessageReader<LevelLoaded>) {}

        // Wrong: the level arrives while the game is not `Playing`; two frames later
        // the message is gone, and this reader has never run.
        fn main_wrong() {
            App::new().add_systems(Update, level_in.run_if(in_state(Game::Playing)));
        }

        // Right: the reader runs in every state, and decides inside what to do.
        fn main() {
            App::new().add_systems(Update, level_in);
        }
    }
}

fn lines(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

#[test]
fn every_snippet_of_the_guide_is_compiled_code() {
    let sources = [
        lines(include_str!("../src/lib.rs")),
        lines(include_str!("guide.rs")),
        lines(include_str!("../../guards/src/lib.rs")),
        lines(include_str!("../../states/src/lib.rs")),
        lines(include_str!("../../actors/src/lib.rs")),
        lines(include_str!("../../doors/src/lib.rs")),
        lines(include_str!("../../lifecycle/src/lib.rs")),
        lines(include_str!("../../bricks/src/lib.rs")),
        lines(include_str!("../../hopper/src/lib.rs")),
        lines(include_str!("../../bumps/src/lib.rs")),
        lines(include_str!("../../gleamway/src/lib.rs")),
        lines(include_str!("../../gleamway/src/world.rs")),
    ];
    // The chapter is three pages, read as one.
    let page = concat!(
        include_str!("../../../docs/ecs-and-state-machines.md"),
        include_str!("../../../docs/ecs/the-bot.md"),
        include_str!("../../../docs/ecs/before-and-after.md"),
    );
    let (mut snippets, mut missing) = (0, Vec::new());
    // Odd pieces between the fences are snippets.
    for (at, snippet) in page.split("```").enumerate() {
        let Some(code) = snippet.strip_prefix("rust\n") else {
            continue;
        };
        assert!(at % 2 == 1, "a fence is not closed");
        snippets += 1;
        let wanted = lines(code);
        // A line of three dots stands for lines left out.
        for piece in wanted.split(|line| *line == "...") {
            let found = piece.is_empty()
                || sources
                    .iter()
                    .any(|source| source.windows(piece.len()).any(|run| run == piece));
            if !found {
                missing.push(format!(
                    "snippet {snippets}, from the line `{}`",
                    piece.first().copied().unwrap_or_default()
                ));
            }
        }
    }
    assert!(
        snippets >= 48,
        "the guide has {snippets} Rust snippets: fewer than it had"
    );
    assert!(
        missing.is_empty(),
        "snippets of the guide that are compiled nowhere:\n{}",
        missing.join("\n")
    );
}
