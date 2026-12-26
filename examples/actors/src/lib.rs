//! Actors: input as a component. No system here reads a controller or writes a
//! `MoveIntent`. Each character has an [`ActionState`], something fills it, and
//! [`MoveFromAction`] walks the character by it.
//!
//! - **player one** (yellow): [`PlayerInput`]`(Port::ONE)`. The engine fills its
//!   `ActionState` from the controller in port 1 every frame. Its `MoveFromAction` has a
//!   jump buffer: ✕ pressed a moment before it lands still jumps;
//! - **player two** (blue): `PlayerInput(Port::TWO)`, the controller in port 2, and no
//!   jump buffer: the same early press is lost;
//! - **the robot** (green): no `PlayerInput`. The game's `robot` system writes its
//!   `ActionState` (a direction, a tap on jump) and the same `MoveFromAction` walks it
//!   round a square. Nothing downstream can tell it from a player.
//!
//! `watch` reads all three the same way, `Query<(&Cast, &ActionState)>`, and counts the
//! frames each one's jump was `just_pressed` and `just_released`.
//!
//! Under the script, player two is then taken from its controller (`PlayerInput`
//! removed: it stops, though its stick is still pushed) and handed to port 1 (the same
//! component with another port): one controller now walks two characters.
//!
//! Left stick or d-pad: walk (R1 held: run). ✕: jump. ○ held: crouch. (Keyboard and
//! mouse, on the web and in the PC's window, are the controller in port 1: W A S D
//! walk, Space is ✕, V is ○, E is R1. Player two needs a second gamepad.)
//!
//! On the console and in the tests two recorded controllers play the first
//! [`CHECK_FRAME`] frames, so that the automatic checks see the same thing on every
//! machine. In the PC's window and on the web page the controllers are the players'
//! from the start; F1 (or "Play by itself" on the page) starts the recordings from the
//! beginning.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::GamepadButton;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Action, ActionState, Actions, Binding, Camera3d, CharacterState, ClearColor, Clock, Collision,
    Color, Controllers, Display, DisplaySettings, FaceMovement, FrameStats, Jumped, Mesh, Mesh3d,
    Meshes, MoveFromAction, MoveIntent, PlayerInput, Port, Ps2Plugin, Recording, Scenes, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

/// What a character can do. The bindings are in `setup`, for both players.
const MOVE: Action = Action(0);
const JUMP: Action = Action(1);
const RUN: Action = Action(2);
const CROUCH: Action = Action(3);

const SKY: Color = Color(150, 185, 220);
/// Where each character's feet start, by [`Cast`].
const STARTS: [Vec3; 3] = [
    Vec3::new(-4.0, 0.0, 3.0),
    Vec3::new(4.0, 0.0, 3.0),
    Vec3::new(-1.5, 0.0, -4.0),
];
/// A jump pressed up to this long before landing is still made: player one's.
const BUFFER: f32 = 0.25;
/// The robot's square: it walks each side for this many frames, and hops at each corner.
const SIDE: u32 = 60;

/// The script's frames, counted from its start: where each part ends and what is
/// checked there.
mod at {
    /// Port 1 has walked and then run to the right; port 2 did nothing.
    pub const WALKED: u32 = 60;
    /// Port 1 holds ○.
    pub const CROUCHED: u32 = 72;
    /// Port 1 held ✕ for [`HELD`] frames from 80 and has let go.
    pub const HELD: u32 = 10;
    pub const LET_GO: u32 = 100;
    /// Both press ✕ at 150, and again in the air, three frames before landing (eleven
    /// at 60 frames a second: inside the buffer on both).
    pub const JUMP: u32 = 150;
    pub const AGAIN: u32 = JUMP + 35;
    pub const BOTH_DOWN: u32 = 235;
    /// Port 2 walks up the screen from 250 (and keeps its stick there to the end).
    pub const TWO_FROM: u32 = 250;
    pub const TWO_WALKED: u32 = 290;
    /// The game takes player two's `PlayerInput` away ...
    pub const TAKEN: u32 = 300;
    pub const STILL_FROM: u32 = 305;
    pub const STILL: u32 = 338;
    /// ... and hands the character to port 1, whose stick goes left from 350.
    pub const HANDED: u32 = 340;
    pub const BOTH_FROM: u32 = 350;
    pub const BOTH_WALKED: u32 = 380;
}
const CHECK_FRAME: u32 = 390;

/// What the two recorded controllers do, part by part (the frames above).
fn scripts() -> [Recording; 2] {
    use GamepadButton::{East, RightTrigger, South};
    let (right, left, up) = (Vec2::X, Vec2::NEG_X, Vec2::Y);
    let one = Recording::new()
        .wait(20) // 0: stands
        .stick(1.0, 0.0, 20) // 20: walks right
        .state(right, Vec2::ZERO, &[RightTrigger], 20) // 40: runs
        .hold(East, 15) // 60: crouches
        .wait(5) // 75
        .hold(South, at::HELD) // 80: a jump, ✕ held on
        .wait(60) // 90
        .hold(South, 1) // 150: jumps
        .wait(at::AGAIN - at::JUMP - 1) // 151
        .hold(South, 1) // ✕ again, just before landing
        .wait(at::BOTH_FROM - at::AGAIN - 1)
        .state(left, Vec2::ZERO, &[], 30) // 350: left, for two characters now
        .wait(20); // 380
    let two = Recording::new()
        .wait(at::JUMP) // 0: stands
        .hold(South, 1) // 150: jumps
        .wait(at::AGAIN - at::JUMP - 1) // 151
        .hold(South, 1) // ✕ again, just before landing
        .wait(at::TWO_FROM - at::AGAIN - 1)
        .state(up, Vec2::ZERO, &[], 150); // 250: up the screen, to the end
    [one, two]
}

/// Who a character is: for the words on the screen and the counts.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Cast {
    One = 0,
    Two = 1,
    Robot = 2,
}

#[derive(Component)]
struct Hud;

/// The run so far, for the checks. The lists of three are by [`Cast`].
#[derive(Resource, Default)]
struct Story {
    /// The frame the recordings started on, if they have.
    start: Option<u32>,
    /// Frames in which each one's jump was `just_pressed`, and `just_released`.
    pressed: [u32; 3],
    released: [u32; 3],
    /// What `held(JUMP)` said the last time each one let go, in seconds.
    held: [f32; 3],
    /// Whether each one's run was ever held.
    ran: [bool; 3],
    /// Jumps made, from the engine's messages, and the taps the robot asked for.
    jumped: [u32; 3],
    taps: u32,
    /// Player one's states, in the order they came.
    states: Vec<CharacterState>,
    /// The furthest the robot has been from its start along the ground.
    robot_far: f32,
    /// Where the three were when a part began.
    from: [Vec3; 3],
    results: Vec<(&'static str, bool)>,
}

fn main() {
    println!("actors");
    App::new()
        // The frame clock: every run moves by the same steps, so the checks can be tight.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (start_scripts, hand_over, robot, tally, watch, hud).chain(),
        )
        .add_systems(First, checks)
        .run();
}

/// A body, a head and a nose under `parent`, whose `Transform` is where the feet are.
fn figure(commands: &mut Commands, meshes: &mut Meshes, parent: Entity, color: Color) {
    let body = meshes.add(Mesh::cuboid(Vec3::new(0.6, 1.1, 0.4)));
    let head = meshes.add(Mesh::cube(0.4));
    // The nose shows which way it faces: −z is the front.
    let nose = meshes.add(Mesh::cube(0.12));
    commands.entity(parent).with_children(|parts| {
        parts.spawn((
            Mesh3d::new(body, color),
            Transform::from_xyz(0.0, 0.75, 0.0),
        ));
        parts.spawn((
            Mesh3d::new(head, Color(250, 220, 180)),
            Transform::from_xyz(0.0, 1.5, 0.0),
        ));
        parts.spawn((
            Mesh3d::new(nose, Color(200, 90, 70)),
            Transform::from_xyz(0.0, 1.5, -0.25),
        ));
    });
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut meshes: ResMut<Meshes>,
    mut actions: ResMut<Actions>,
    mut controllers: ResMut<Controllers>,
    mut story: ResMut<Story>,
    display: Res<Display>,
) {
    // The actions, for both players. From here on nothing names a button.
    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
    actions.bind(JUMP, Binding::Button(GamepadButton::South));
    actions.bind(RUN, Binding::Button(GamepadButton::RightTrigger));
    actions.bind(CROUCH, Binding::Button(GamepadButton::East));

    // The level: a floor, to see and to stand on. It is the one level there is, and
    // every character finds it by itself.
    let (low, high) = (Vec3::new(-14.0, -0.5, -12.0), Vec3::new(14.0, 0.0, 10.0));
    let floor = meshes.add(Mesh::cuboid(high - low));
    commands.spawn((
        Mesh3d::new(floor, Color(100, 150, 95)),
        Transform::from_translation((low + high) * 0.5),
    ));
    let corner = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    let (a, b, c, d) = (
        corner(low.x, low.z),
        corner(low.x, high.z),
        corner(high.x, high.z),
        corner(high.x, low.z),
    );
    scenes.add_collision(Collision::from_triangles(alloc::vec![[a, b, c], [a, c, d]]));

    // What every character does with its actions: the same for all three.
    let by_actions = MoveFromAction::new(MOVE).run(RUN).jump(JUMP).crouch(CROUCH);

    // Player one: the controller in port 1, and a jump buffer.
    let one = commands
        .spawn((
            Cast::One,
            PlayerInput(Port::ONE),
            by_actions.buffer(BUFFER),
            FaceMovement::default(),
            Transform::from_translation(STARTS[0]),
        ))
        .id();
    figure(&mut commands, &mut meshes, one, Color(240, 200, 60));

    // Player two: the controller in port 2.
    let two = commands
        .spawn((
            Cast::Two,
            PlayerInput(Port::TWO),
            by_actions,
            FaceMovement::default(),
            Transform::from_translation(STARTS[1]),
        ))
        .id();
    figure(&mut commands, &mut meshes, two, Color(90, 130, 230));

    // The robot: no controller. `robot` writes its `ActionState`. Slower on its feet.
    let machine = commands
        .spawn((
            Cast::Robot,
            by_actions,
            MoveIntent::default().speeds(2.5, 5.0, 1.5),
            FaceMovement { turn_speed: 6.0 },
            Transform::from_translation(STARTS[2]),
        ))
        .id();
    figure(&mut commands, &mut meshes, machine, Color(110, 200, 110));

    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 0.3,
            far: 60.0,
        },
        Transform::from_xyz(0.0, 6.5, 10.5).looking_at(Vec3::new(0.0, 0.5, -0.5), Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 1, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 16.0, 0.0),
    ));
    if bevy_ps2::self_play() {
        let [one, two] = scripts();
        controllers.play(Port::ONE, one);
        controllers.play(Port::TWO, two);
        story.start = Some(0);
    }
}

/// F1 (or "Play by itself") once the game has begun: the recordings from the start,
/// with everyone back where they began and on their own controller.
fn start_scripts(
    mut commands: Commands,
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut controllers: ResMut<Controllers>,
    mut cast: Query<(Entity, &Cast, &mut Transform, &mut ActionState)>,
) {
    if story.start.is_some() || !bevy_ps2::self_play() {
        return;
    }
    let [one, two] = scripts();
    controllers.play(Port::ONE, one);
    controllers.play(Port::TWO, two);
    *story = Story {
        start: Some(stats.frame + 1),
        ..Story::default()
    };
    for (entity, &who, mut at, mut actions) in &mut cast {
        *at = Transform::from_translation(STARTS[who as usize]);
        actions.release_all();
        if who == Cast::Two {
            commands.entity(entity).insert(PlayerInput(Port::TWO));
        }
    }
}

/// The script's part that is the game's: player two is taken from its controller, and
/// later handed to the other one. Two commands; the character itself is not touched.
fn hand_over(
    mut commands: Commands,
    stats: Res<FrameStats>,
    story: Res<Story>,
    cast: Query<(Entity, &Cast)>,
) {
    let Some(frame) = story.start.and_then(|start| stats.frame.checked_sub(start)) else {
        return;
    };
    for (entity, &who) in &cast {
        if who != Cast::Two {
            continue;
        }
        if frame == at::TAKEN {
            commands.entity(entity).remove::<PlayerInput>();
        } else if frame == at::HANDED {
            commands.entity(entity).insert(PlayerInput(Port::ONE));
        }
    }
}

/// The robot's part: its `ActionState`, written as a player's hands would. It walks a
/// square, one side every [`SIDE`] frames, and taps jump a little way along each side.
fn robot(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut machines: Query<(&Cast, &mut ActionState), Without<PlayerInput>>,
) {
    const SIDES: [Vec2; 4] = [Vec2::X, Vec2::NEG_Y, Vec2::NEG_X, Vec2::Y];
    let frame = stats.frame.saturating_sub(story.start.unwrap_or(0));
    for (&who, mut actions) in &mut machines {
        if who != Cast::Robot {
            continue;
        }
        actions.set_axis(MOVE, SIDES[(frame / SIDE) as usize % 4]);
        if frame % SIDE == 10 {
            actions.tap(JUMP);
            story.taps += 1;
        }
    }
}

/// Counts the jumps the engine told of in the frame before, by who made them.
fn tally(mut jumped: MessageReader<Jumped>, cast: Query<&Cast>, mut story: ResMut<Story>) {
    for jump in jumped.read() {
        if let Ok(&who) = cast.get(jump.entity) {
            story.jumped[who as usize] += 1;
        }
    }
}

/// Reads every character's actions the same way, whoever fills them.
fn watch(
    everyone: Query<(&Cast, &ActionState, &Transform)>,
    changed: Query<(&Cast, &CharacterState), Changed<CharacterState>>,
    mut story: ResMut<Story>,
) {
    for (&who, actions, at) in &everyone {
        let who = who as usize;
        if actions.just_pressed(JUMP) {
            story.pressed[who] += 1;
        }
        if actions.just_released(JUMP) {
            story.released[who] += 1;
            story.held[who] = actions.held(JUMP);
        }
        story.ran[who] |= actions.pressed(RUN);
        if who == Cast::Robot as usize {
            let far = (at.translation - STARTS[who]).with_y(0.0).length();
            story.robot_far = story.robot_far.max(far);
        }
    }
    for (&who, &state) in &changed {
        if who == Cast::One {
            story.states.push(state);
        }
    }
}

fn hud(
    stats: Res<FrameStats>,
    story: Res<Story>,
    cast: Query<(&Cast, &CharacterState, Option<&PlayerInput>)>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let mut words = [CharacterState::Idle; 3];
    let mut ports = [0; 3];
    for (&who, &state, player) in &cast {
        words[who as usize] = state;
        ports[who as usize] = player.map_or(0, |&PlayerInput(port)| port.0 + 1);
    }
    text.text = format!(
        "ONE PORT {} {:?}  TWO PORT {} {:?}  ROBOT {:?}  JUMPS {:?}",
        ports[0], words[0], ports[1], words[1], words[2], story.jumped
    );
}

/// Runs at the start of every frame: checks each part at its frame, and reports at
/// [`CHECK_FRAME`].
fn checks(
    stats: Res<FrameStats>,
    time: Res<Time>,
    actions: Res<Actions>,
    mut story: ResMut<Story>,
    cast: Query<(
        &Cast,
        &Transform,
        &ActionState,
        &CharacterState,
        Has<PlayerInput>,
    )>,
) {
    let Some(start) = story.start else {
        return;
    };
    let Some(frame) = stats.frame.checked_sub(start) else {
        return;
    };
    if frame > CHECK_FRAME {
        return;
    }
    let find = |wanted: Cast| cast.iter().find(|found| *found.0 == wanted);
    let (Some(one), Some(two), Some(machine)) =
        (find(Cast::One), find(Cast::Two), find(Cast::Robot))
    else {
        return;
    };
    let feet = [one.1.translation, two.1.translation, machine.1.translation];
    let story = &mut *story;
    let mut results = core::mem::take(&mut story.results);
    let mut note = |name: &'static str, ok: bool| {
        if !ok {
            println!(
                "frame {frame}: {name}: feet {feet:?}, states {:?} {:?}",
                one.3, two.3
            );
        }
        results.push((name, ok));
    };
    let moved = |who: usize| feet[who] - story.from[who];
    let frame_seconds = time.delta_secs();
    match frame {
        at::WALKED => {
            note(
                "the controller in port 1 walks player one, and player two has not moved",
                feet[0].x > STARTS[0].x + 2.5 && feet[0].z == STARTS[0].z && feet[1] == STARTS[1],
            );
            note(
                "run is held for player one alone",
                story.ran == [true, false, false],
            );
        }
        at::CROUCHED => note(
            "crouch held on port 1 crouches it, with no system of the game's",
            *one.3 == CharacterState::Crouching && *two.3 == CharacterState::Idle,
        ),
        at::LET_GO => {
            note(
                "jump held for ten frames was just_pressed in one frame and just_released in one",
                story.pressed[0] == 1 && story.released[0] == 1 && story.jumped[0] == 1,
            );
            note(
                "held says how long it was down: ten frames' time",
                (story.held[0] - at::HELD as f32 * frame_seconds).abs() < 0.001,
            );
        }
        at::BOTH_DOWN => {
            note(
                "both pressed again in the air just before landing: the same presses were seen",
                story.pressed[0] == 3 && story.pressed[1] == 2,
            );
            note(
                "with a jump buffer the early press still jumped; without one it was lost",
                story.jumped[0] == 3 && story.jumped[1] == 1,
            );
        }
        at::TWO_FROM | at::STILL_FROM | at::BOTH_FROM => story.from = feet,
        at::TWO_WALKED => note(
            "the controller in port 2 walks player two, and player one has not moved",
            moved(1).z < -2.5 && moved(1).x == 0.0 && moved(0) == Vec3::ZERO,
        ),
        at::STILL => note(
            "with its PlayerInput removed it stands, though its stick is still pushed",
            !two.4
                && moved(1) == Vec3::ZERO
                && two.2.axis(MOVE) == Vec2::ZERO
                && actions.player(Port::TWO).axis(MOVE).y > 0.9,
        ),
        at::BOTH_WALKED => note(
            "handed to port 1, it walks with player one by the one controller",
            moved(0).x < -1.5 && (moved(0) - moved(1)).length() < 0.001,
        ),
        _ => {}
    }
    story.results = results;
    if frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    println!(
        "frame {}: feet {:?}, pressed {:?}, released {:?}, held {:?}, jumps {:?}, taps {}, \
         one's states {:?}, work {} us",
        stats.frame,
        feet,
        story.pressed,
        story.released,
        story.held,
        story.jumped,
        story.taps,
        story.states,
        stats.work_micros
    );
    for &(name, ok) in &story.results {
        t.check(name, ok);
    }
    t.check("every part was checked", story.results.len() == 10);
    t.check(
        "the robot has no PlayerInput and walked its square by the same component",
        !machine.4 && story.robot_far > 3.0 && !story.ran[2],
    );
    t.check(
        "each tap the game wrote was one just_pressed, one just_released and one jump",
        story.taps >= 6
            && story.pressed[2] >= story.taps - 1
            && story.released[2] == story.pressed[2]
            && story.jumped[2] == story.pressed[2],
    );
    t.check(
        "a tap lasts one frame: held on release is one frame's time",
        (story.held[2] - frame_seconds).abs() < 0.001,
    );
    use CharacterState::{Crouching, Falling, Idle, Rising, Running, Walking};
    t.check(
        "player one's states came from its actions, in order",
        story.states
            == [
                Idle, Walking, Running, Crouching, Idle, Rising, Falling, Idle, Rising, Falling,
                Idle, Rising, Falling, Idle, Walking, Idle,
            ],
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the controllers are the players' from now on
}
