//! Pond Hop: cross a pond on stepping stones, picking up five gems on the way.
//!
//! A small 3D platform game on the Blender layout, and the example to read for jumping:
//!
//! ```text
//! art/      Pond.blend: the source, one collection per file below
//! assets/   levels/LVL_Pond.glb          banks, stones, water, a beacon; markers with properties
//!           collision/COL_Pond.glb       plain shapes to stand on and bump into (never drawn)
//!           props/PROP_Gem.glb           a gem; its own object has a `Rotate` property
//!           characters/CH_Hopper.glb     the player: a body with eyes and feet as children
//! src/      this file
//! ```
//!
//! What the level's custom properties do here:
//! - `SpawnPoint` on an empty: where the hopper starts, and returns to after a splash;
//! - `PropSpawn = "Gem"` on five empties: a gem appears at each. They also carry a
//!   property of this game's own, `Pickup`. `app.property::<Pickup>("Pickup")` makes it a
//!   component of this game ([`Pickup`]), and the code finds the gems with a query;
//! - `Rotate` on the beacon's vane, and on the gem inside its prop: they turn by themselves;
//! - `Goal`, another property of this game's own, on an empty at the far bank: the
//!   component [`Goal`], by the same rule.
//!
//! No system here moves the hopper. It has a [`MoveIntent`] (where it wants to go and
//! whether to jump) and the engine walks its [`Character`] by it: a ball at waist height
//! is kept out of walls, gravity pulls, and the floor under the feet carries it, a small
//! step up or down included. [`FaceMovement`] turns it the way it goes. Who writes the
//! intent changes: the script ([`script`]) for the first frames, and then the player's
//! controller, through [`PlayerInput`] and [`MoveFromAction`], which the hopper is
//! given when the script ends ([`hand_over`]). What the game adds is its own rules:
//! the water ([`splash`]), the gems and the goal ([`collect`]), and a sound for each
//! jump, which the engine tells with a [`Jumped`] message. Falling in the water costs
//! nothing but time.
//!
//! (The same walk with `Character::walk` called by the game itself is in
//! `examples/scene` and `examples/walker`.)
//!
//! Left stick or d-pad: move. ✕: jump. START: start again.
//! (Keyboard, on the web and in the PC's window: W A S D or arrows, Space, Enter.)
//!
//! For the first [`CHECK_FRAME`] frames the controller is ignored and a script walks and
//! jumps towards the next gem, so that the automatic checks see a crossing in progress.
//! In the PC's window and on the web page there is no script: the hopper is the player's
//! from the first frame. F1 (or "Play by itself" on the page) starts the game again with
//! the script.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::GamepadButton;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Action, ActionState, Actions, Audio, Binding, Camera3d, Character, ClearColor, Collision,
    Color, Display, FaceMovement, FollowCamera, FrameStats, FromProperty, Jumped, Meshes,
    MoveFromAction, MoveIntent, PlayerInput, Port, Properties, PropertyApp, Ps2Plugin, Rotate,
    SceneId, Scenes, Sound, SoundId, Swing, Text, Value,
};
use bevy_time::Time;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 200, 235);
/// Metres a second on the ground and in the air.
const SPEED: f32 = 4.5;
/// How quickly the hopper turns to face its way, in radians a second.
const TURN: f32 = 12.0;
/// Metres a second upwards when a jump starts, and metres a second lost each second.
const JUMP: f32 = 7.5;
const GRAVITY: f32 = 20.0;
/// The hopper for collisions: a ball this wide, this far above its feet.
const RADIUS: f32 = 0.35;
const WAIST: f32 = 0.5;
/// A ledge this far above the feet can still be stepped onto.
const STEP: f32 = 0.3;
/// Below this height the hopper is in the water.
const DROWNED: f32 = -1.2;
/// How close the hopper's middle must come to a gem to take it, and to the goal to finish.
const REACH: f32 = 0.9;
const GEMS: u32 = 5;
/// Where the camera sits relative to the hopper: behind and above.
const CAMERA: Vec3 = Vec3::new(0.0, 3.4, 6.5);
/// Frame at which the automatic checks run; a script plays until then.
const CHECK_FRAME: u32 = 350;

/// What the player can do. Each is bound to buttons once, in [`setup`].
const MOVE: Action = Action(0);
const HOP: Action = Action(1);
const AGAIN: Action = Action(2);

/// What `setup` loaded and how the crossing is going.
#[derive(Resource)]
struct Run {
    level: SceneId,
    hopper: SceneId,
    start: Vec3,
    gems: u32,
    splashes: u32,
    seconds: f32,
    finished: bool,
}

/// The player. How it stands and falls is in its [`Character`].
#[derive(Component)]
struct Hopper;

/// The entity all of the level hangs under: despawning it removes the level.
#[derive(Component)]
struct Pond;

/// Something to take, from the level's `Pickup` property. Its number is the place in
/// the order the script takes them in.
#[derive(Component)]
struct Pickup(f32);

impl FromProperty for Pickup {
    fn from_property(value: &Value, _: &Properties) -> Option<Self> {
        Some(Pickup(value.number()?))
    }
}

/// Where the crossing ends, from the level's `Goal` property.
#[derive(Component)]
struct Goal;

impl FromProperty for Goal {
    fn from_property(_: &Value, _: &Properties) -> Option<Self> {
        Some(Goal)
    }
}

/// The hopper's size and strength, standing still.
fn character() -> Character {
    Character {
        radius: RADIUS,
        waist: WAIST,
        height: 1.0,
        step: STEP,
        gravity: GRAVITY,
        jump: JUMP,
        ..Character::default()
    }
}

#[derive(Component)]
struct Hud;

#[derive(Resource)]
struct Sounds {
    jump: SoundId,
    gem: SoundId,
    splash: SoundId,
    done: SoundId,
}

fn main() {
    println!("hopper");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        // What is set in Blender arrives as components of this game.
        .property::<Pickup>("Pickup")
        .property::<Goal>("Goal")
        .add_systems(Startup, setup)
        // The engine walks the hopper after `Update`. So the game's rules come first
        // in a frame, and look at where the last frame's walk ended; then the intent
        // for this frame's walk is written.
        .add_systems(
            Update,
            (
                one_camera, splash, collect, tick, script, hand_over, restart, stretch, jump_sound,
                hud,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut audio: ResMut<Audio>,
    mut actions: ResMut<Actions>,
) {
    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
    actions.bind(HOP, Binding::Button(GamepadButton::South));
    actions.bind(AGAIN, Binding::Button(GamepadButton::Start));

    // LVL_Pond with COL_Pond, and the gems its PropSpawn objects ask for.
    let level = scenes.load_level("Pond", &mut display, &mut meshes);
    let hopper = scenes.load("characters/CH_Hopper.scn", &mut display, &mut meshes);
    let (Ok(level), Ok(hopper)) = (level, hopper) else {
        panic!("could not load the level or the character: {level:?} {hopper:?}");
    };
    // Where the hopper starts: the level's spawn point.
    let Some((_, start)) = scenes.spawn_points(level).next() else {
        panic!("the level needs an object with SpawnPoint");
    };
    let start = start.translation;
    let root = scenes.spawn(level, &mut commands);
    commands.entity(root).insert(Pond);
    commands.insert_resource(Run {
        level,
        hopper,
        start,
        gems: 0,
        splashes: 0,
        seconds: 0.0,
        finished: false,
    });
    // The hopper: an intent, a character of its own size for the engine to walk by it,
    // and a turn towards where it goes. The level's collision is the only one there
    // is, so the engine finds it by itself.
    let player = commands
        .spawn((
            Hopper,
            MoveIntent::default().speeds(SPEED, SPEED, SPEED),
            FaceMovement { turn_speed: TURN },
            character(),
            Transform::from_translation(start),
        ))
        .id();
    if !bevy_ps2::self_play() {
        // No script: the hopper is the player's from the first frame.
        commands.entity(player).insert(by_controller());
    }
    scenes.spawn_under(hopper, player, &mut commands);
    // The engine's follow camera, always on the same side of the hopper.
    let mut follows = FollowCamera::new(player)
        .at(CAMERA.z, CAMERA.y)
        .swing(Swing::Fixed);
    follows.speed = 4.0;
    commands.spawn((
        follows,
        Camera3d {
            fov_degrees: 55.0,
            near: 0.5,
            far: 70.0,
        },
        Transform::from_translation(start + CAMERA).looking_at(start + Vec3::Y, Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
    commands.insert_resource(Sounds {
        jump: audio.add(Sound::tone(330, 70, 150)),
        gem: audio.add(Sound::tone(988, 120, 190)),
        splash: audio.add(Sound::noise(400, 210)),
        done: audio.add(Sound::tone(659, 500, 200)),
    });
}

/// What makes the hopper the player's: the controller in port 1 fills its actions, and
/// its actions are written into its `MoveIntent`. The stick's "up" is the world's −z,
/// which is away from the camera here: the camera stays on one side.
fn by_controller() -> (PlayerInput, MoveFromAction) {
    (PlayerInput(Port::ONE), MoveFromAction::new(MOVE).jump(HOP))
}

/// The level brings a camera of its own (handy for looking at it in Blender); the game
/// uses the one that follows the hopper.
fn one_camera(
    mut commands: Commands,
    level_cameras: Query<Entity, (With<Camera3d>, Without<FollowCamera>)>,
) {
    for camera in &level_cameras {
        commands.entity(camera).remove::<Camera3d>();
    }
}

/// The water: a hopper that has fallen in is back at the start.
fn splash(
    mut run: ResMut<Run>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
    mut hoppers: Query<(&mut Transform, &mut Character), With<Hopper>>,
) {
    for (mut at, mut hopper) in &mut hoppers {
        if at.translation.y < DROWNED {
            audio.play(sounds.splash, 255);
            run.splashes += 1;
            at.translation = run.start;
            hopper.rising = 0.0;
        }
    }
}

/// Takes the gems the hopper reaches, and notices the goal.
fn collect(
    mut commands: Commands,
    mut run: ResMut<Run>,
    mut audio: ResMut<Audio>,
    sounds: Res<Sounds>,
    hoppers: Query<&Transform, With<Hopper>>,
    gems: Query<(Entity, &GlobalTransform), With<Pickup>>,
    goals: Query<&Transform, With<Goal>>,
) {
    let Ok(hopper) = hoppers.single() else { return };
    let middle = hopper.translation + Vec3::Y * WAIST;
    for (marker, at) in &gems {
        if at.translation().distance(middle) < REACH {
            // The gem is the marker's child: it goes with it.
            commands.entity(marker).despawn();
            run.gems += 1;
            audio.play(sounds.gem, 230);
        }
    }
    // (The goal's own `Transform`: it is an object of the level, and the level stands
    // at the world's origin.)
    let at_goal = goals
        .iter()
        .any(|goal| hopper.translation.distance(goal.translation) < 1.4);
    if !run.finished && at_goal {
        run.finished = true;
        audio.play(sounds.done, 255);
    }
}

/// The clock of the crossing.
fn tick(time: Res<Time>, mut run: ResMut<Run>) {
    if !run.finished {
        // A long frame counts as a twentieth of a second, as it does for the character.
        run.seconds += time.delta_secs().min(0.05);
    }
}

/// During the first frames: the script writes the hopper's intent. It heads for the gem
/// with the lowest `Pickup` number, or the goal when none is left, and jumps wherever
/// the floor ahead is not the floor underfoot.
fn script(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    run: Res<Run>,
    mut hoppers: Query<(&Transform, &Character, &mut MoveIntent), With<Hopper>>,
    gems: Query<(&GlobalTransform, &Pickup)>,
    goals: Query<&Transform, With<Goal>>,
) {
    if stats.frame > CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let (Ok((at, hopper, mut intent)), Some(collision)) =
        (hoppers.single_mut(), scenes.collision(run.level))
    else {
        return;
    };
    let next_gem = gems
        .iter()
        .map(|(at, pickup)| (pickup.0, at.translation()))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let goal = goals.iter().next().map(|goal| goal.translation);
    let Some(target) = next_gem.map(|(_, place)| place).or(goal) else {
        return;
    };
    let way = (target - at.translation).with_y(0.0).normalize_or_zero();
    // `way` is a unit vector already; written as the wish it is (x to the right, y
    // forwards, which is -z).
    intent.wish = Vec2::new(way.x, -way.z);
    let ahead = collision.ground(at.translation + way * 0.9 + Vec3::Y * 2.0, 0.0);
    intent.jump = hopper.grounded
        && stats.frame > 20
        && ahead.is_none_or(|floor| (floor - at.translation.y).abs() > 0.05);
}

/// The script is over: the hopper stops and is handed to the player.
#[allow(clippy::type_complexity)]
fn hand_over(
    mut commands: Commands,
    stats: Res<FrameStats>,
    mut hoppers: Query<(Entity, &mut MoveIntent), (With<Hopper>, Without<PlayerInput>)>,
) {
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        return;
    }
    for (hopper, mut intent) in &mut hoppers {
        intent.stop();
        commands.entity(hopper).insert(by_controller());
    }
}

/// START: the level is taken away and spawned again (which brings the gems back), and
/// the hopper returns to the start.
fn restart(
    mut commands: Commands,
    scenes: Res<Scenes>,
    mut run: ResMut<Run>,
    levels: Query<Entity, With<Pond>>,
    mut hoppers: Query<(&ActionState, &mut Transform, &mut Character), With<Hopper>>,
) {
    let Ok((actions, mut at, mut hopper)) = hoppers.single_mut() else {
        return;
    };
    if !actions.just_pressed(AGAIN) {
        return;
    }
    for level in &levels {
        commands.entity(level).despawn();
    }
    let root = scenes.spawn(run.level, &mut commands);
    commands.entity(root).insert(Pond);
    (run.gems, run.splashes, run.seconds, run.finished) = (0, 0, 0.0, false);
    at.translation = run.start;
    *hopper = character();
}

/// The hopper stretches a little with the jump, by how fast it rises or falls.
fn stretch(mut hoppers: Query<(&mut Transform, &Character), With<Hopper>>) {
    for (mut at, hopper) in &mut hoppers {
        let stretch = (hopper.rising * 0.03).clamp(-0.2, 0.25);
        let scale = Vec3::new(1.0 - stretch * 0.5, 1.0 + stretch, 1.0 - stretch * 0.5);
        if at.scale != scale {
            at.scale = scale;
        }
    }
}

/// A sound for each jump the engine made last frame.
fn jump_sound(mut jumped: MessageReader<Jumped>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
    for _ in jumped.read() {
        audio.play(sounds.jump, 200);
    }
}

/// Rewrites the line of text ten times a second.
fn hud(stats: Res<FrameStats>, run: Res<Run>, mut texts: Query<&mut Text, With<Hud>>) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let (seconds, tenths) = (run.seconds as u32, (run.seconds * 10.0) as u32 % 10);
    text.text = if run.finished {
        format!(
            "ACROSS IN {seconds}.{tenths} S WITH {} OF {GEMS} GEMS - START: AGAIN",
            run.gems
        )
    } else {
        format!(
            "GEMS {}/{GEMS}   SPLASHES {}   {seconds}.{tenths} S",
            run.gems, run.splashes
        )
    };
}

/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    run: Option<Res<Run>>,
    hoppers: Query<(&Transform, &Character), With<Hopper>>,
    gems: Query<(), With<Pickup>>,
    turning: Query<&Rotate>,
    cameras: Query<&Camera3d>,
    mut highest: Local<f32>,
) {
    let Some(run) = run else { return };
    let hopper = hoppers.single().ok();
    if let Some((at, _)) = hopper {
        *highest = highest.max(at.translation.y);
    }
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    println!("  {:?}", stats.profile);
    println!(
        "frame {}: {} gems, {} splashes, hopper at {:?}, highest {:.2}, {} triangles, work {} us",
        stats.frame,
        run.gems,
        run.splashes,
        hopper.map(|(at, _)| at.translation),
        *highest,
        stats.triangles,
        stats.work_micros
    );
    t.check(
        "the level has its 19 objects",
        scenes.object_count(run.level) == 19 && scenes.object_count(run.hopper) == 7,
    );
    // The start is the object marked SpawnPoint: 0.8 m this side of the bank's middle.
    t.check(
        "the hopper started on the spawn point",
        (run.start - Vec3::new(0.0, 0.0, 0.8)).length() < 0.001,
    );
    let collision: Option<&Collision> = scenes.collision(run.level);
    // COL_Pond: four eight-sided stones of 28 triangles and two banks of 12.
    t.check(
        "the level's collision came with it",
        collision.is_some_and(|c| c.len() == 4 * 28 + 2 * 12),
    );
    if let Some(collision) = collision {
        t.check(
            "the bank is under the start, the water is not ground",
            collision.ground(run.start + Vec3::Y * WAIST, 0.0) == Some(0.0)
                && collision.ground(Vec3::new(6.0, 1.0, -6.0), 0.0).is_none(),
        );
        // The far bank's near wall is at z = −17: a ball 0.2 m from it is pushed out
        // to its radius.
        let pushed = collision.push_out(Vec3::new(0.0, 0.5, -16.8), RADIUS);
        t.check(
            "the far bank's wall pushes back",
            (pushed.z - (-17.0 + RADIUS)).abs() < 0.01,
        );
        // The first stone's top is 0.3 m up: feet 0.2 m below it are within a step of
        // it, feet a metre lower are not.
        let over_stone = Vec3::new(0.0, 0.1, -4.6);
        let top = |floor: Option<f32>| floor.is_some_and(|floor| (floor - 0.3).abs() < 0.001);
        t.check(
            "a ledge within a step counts as floor",
            top(collision.ground(over_stone, STEP))
                && !top(collision.ground(over_stone - Vec3::Y, STEP)),
        );
    }
    t.check("the script jumps", *highest > 1.0);
    t.check(
        "the script takes gems, and a taken gem is gone",
        run.gems >= 2 && gems.iter().count() as u32 == GEMS - run.gems,
    );
    t.check(
        "the hopper is out of the water",
        hopper.is_some_and(|(at, _)| at.translation.y > DROWNED),
    );
    // The beacon's vane and every gem still there turn by their Rotate properties.
    t.check(
        "Rotate properties arrived, on the level and inside the prop",
        turning.iter().count() as u32 == 1 + GEMS - run.gems,
    );
    t.check(
        "only the following camera is in use",
        cameras.iter().count() == 1,
    );
    let snap = Snapshot::take(&display.screen);
    t.check("sky above the pond", snap.pixel(6, 6) == SKY.pixel());
    t.report(); // the test runner stops here; the game goes on, in your hands
}
