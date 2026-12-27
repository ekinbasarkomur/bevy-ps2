//! Moves: what a character does that is not a walk on a stick, without taking it away
//! from the engine. Every character here has a [`MoveIntent`] and is walked by the
//! engine; no system calls `Character::walk`. The game gives it a velocity for a
//! while with a component, and the engine walks it by that on the same collision.
//!
//! - **the player** (yellow): ○ is a dash ([`MoveOverride::timed`]: 12 metres a second
//!   the way it faces for a fifth of a second), □ a slide ([`MoveOverride::slowing`]:
//!   10 metres a second that lose 10 each second, crouched, so it passes under the
//!   beam), △ in the air a plunge ([`MoveOverride::down`]: straight down at 20
//!   metres a second until it lands). Its own state, [`Doing`], says which move it is
//!   in; the engine's [`CharacterState`] is `Driven` while one moves it on the ground;
//! - **the twin** (grey): jumps with the player and never plunges: it lands later;
//! - **the lunger** (red): walks, and at one moment lunges (a dash of a tenth of a
//!   second) and then is held still for its recovery ([`MoveOverride::hold`]), though
//!   its intent wishes to go on all the while;
//! - **the pair** (blue): the same wish in the same frames. The dark one has a
//!   [`Momentum`]: it takes half a second to reach its speed and a quarter to lose it.
//!   The light one has none: full speed at once, as a `MoveIntent` always moved;
//! - **the struck** (green) and **the crate**: a trap hits both. Each has a
//!   [`KnockOnHit`] (a rule from the library beside the engine, `crates/rules`). The
//!   character's push is handed to the engine in a [`MovePush`] by three lines
//!   (`carry`), so the wall behind it stops it. The crate is moved by the reaction
//!   itself, through the wall.
//!
//! Left stick or d-pad: walk. ✕: jump. ○: dash. □: slide. △ in the air: plunge.
//! (Keyboard, on the web and in the PC's window: W A S D walk, Space is ✕, V is ○,
//! C is □, F is △.)
//!
//! On the console and in the tests a recorded controller plays the first
//! [`CHECK_FRAME`] frames, so that the automatic checks see the same thing on every
//! machine. In the PC's window and on the web page the controller is the player's from
//! the start; F1 (or "Play by itself" on the page) starts the recording.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Camera3d, Character, CharacterShape, CharacterState, ClearColor, Clock, Collision, Color,
    Controllers, Damage, Display, DisplaySettings, FaceMovement, FrameStats, HitLanded, Jumped,
    Landed, Mesh, Mesh3d, Meshes, Momentum, MoveIntent, MoveOverride, MovePush, Port, Ps2Plugin,
    Recording, Region, Scenes, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
// The push of a hit is a rule of the game, not the engine's: from the library beside it.
use ps2_rt::{println, test::Checks};
use rules::{KnockOnHit, KnockPlugin};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 185, 220);

/// The player's moves. A dash: metres a second, and for how many seconds.
const DASH_SPEED: f32 = 12.0;
const DASH_SECONDS: f32 = 0.2;
/// A slide: metres a second at its start, and how many of them it loses each second.
const SLIDE_SPEED: f32 = 10.0;
const SLIDE_SLOWING: f32 = 10.0;
/// A plunge: metres a second, straight down.
const PLUNGE_SPEED: f32 = 20.0;
/// The lunger's attack: a lunge, then a recovery in which it stands.
const LUNGE_SPEED: f32 = 10.0;
const LUNGE_SECONDS: f32 = 0.1;
const RECOVER_SECONDS: f32 = 0.3;
/// The dark walker's momentum: metres a second gained, and lost, each second.
const GAIN: f32 = 8.0;
const LOSS: f32 = 16.0;
/// The trap's push, in metres a second: with the usual drag of 8 it carries a metre.
const KNOCK: f32 = 8.0;

/// Where each one's feet start. Everyone faces −z, away from the camera.
const PLAYER_START: Vec3 = Vec3::new(0.0, 0.0, 12.0);
const TWIN_START: Vec3 = Vec3::new(-3.0, 0.0, 6.0);
const HEAVY_START: Vec3 = Vec3::new(5.0, 0.0, 12.0);
const LIGHT_START: Vec3 = Vec3::new(6.5, 0.0, 12.0);
const LUNGER_START: Vec3 = Vec3::new(9.5, 0.0, 12.0);
const STRUCK_START: Vec3 = Vec3::new(-9.2, 0.0, 2.0);
const CRATE_START: Vec3 = Vec3::new(-9.2, 0.4, 3.4);

/// The face of the wall the player dashes into, and of the one behind the struck.
const DASH_WALL: f32 = -8.5;
const KNOCK_WALL: f32 = -10.0;
/// The beam the player slides under: 1.25 m above the ground, from z = 2 to z = 4.
const BEAM: (f32, f32) = (2.0, 4.0);

/// The boxes of the level: (low corner, high corner, colour).
const BLOCKS: [(Vec3, Vec3, Color); 4] = [
    // The ground.
    (
        Vec3::new(-16.0, -0.5, -12.0),
        Vec3::new(16.0, 0.0, 14.0),
        Color(100, 150, 95),
    ),
    // The beam, held up by nothing: too low to pass standing.
    (
        Vec3::new(-2.5, 1.25, BEAM.0),
        Vec3::new(2.5, 1.55, BEAM.1),
        Color(130, 100, 80),
    ),
    // The wall at the end of the player's lane.
    (
        Vec3::new(-2.5, 0.0, DASH_WALL - 0.5),
        Vec3::new(2.5, 2.5, DASH_WALL),
        Color(170, 160, 150),
    ),
    // The wall behind the struck and the crate.
    (
        Vec3::new(KNOCK_WALL - 0.5, 0.0, 0.5),
        Vec3::new(KNOCK_WALL, 2.0, 4.5),
        Color(160, 150, 170),
    ),
];

/// The script's frames, counted from its start: what happens in each, and where each
/// part is checked. A check in frame `n` sees the world as frame `n − 1` left it.
mod at {
    /// The pair and the lunger begin to walk, and the player too.
    pub const WALK: u32 = 20;
    /// ○: the first dash, on open ground. Over twelve frames later.
    pub const DASH: u32 = 50;
    pub const DASH_OVER: u32 = 62;
    /// The trap goes off.
    pub const TRAP: u32 = 60;
    /// □: the slide. Under the beam thirty frames in; at rest sixty frames later.
    pub const SLIDE: u32 = 80;
    pub const UNDER: u32 = 110;
    pub const SLIDE_OVER: u32 = 140;
    /// The lunger lunges; then stands; then walks on.
    pub const LUNGE: u32 = 100;
    pub const LUNGE_OVER: u32 = 106;
    pub const RECOVERED: u32 = 124;
    pub const WALKS_ON: u32 = 130;
    /// The pair's wish ends here.
    pub const LET_GO: u32 = 144;
    /// The player stands again after its slide.
    pub const STANDS: u32 = 150;
    /// ✕: the player and the twin jump. △, twenty frames into the jump: the plunge.
    pub const JUMP: u32 = 160;
    pub const PLUNGE: u32 = JUMP + 20;
    pub const PLUNGED: u32 = 186;
    /// The player walks on. ○ again, and ✕ in the middle of that dash.
    pub const SECOND_DASH: u32 = 250;
    pub const JUMP_IN_DASH: u32 = 256;
    pub const SECOND_OVER: u32 = 262;
    /// ○ a third time, towards the wall, which is nearer than the dash is long.
    pub const WALL_DASH: u32 = 290;
    pub const AT_WALL: u32 = 302;
}
const CHECK_FRAME: u32 = 330;

/// What the recorded controller does, part by part (the frames above).
fn script() -> Recording {
    use GamepadButton::{East, North, South, West};
    let (up, none) = (Vec2::Y, Vec2::ZERO);
    Recording::new()
        .wait(20) //                           0: stands
        .stick(0.0, 1.0, 30) //               20: walks
        .state(up, none, &[East], 1) //       50: dashes
        .stick(0.0, 1.0, 29) //               51: ... and walks on after it
        .state(up, none, &[West], 1) //       80: slides, under the beam
        .wait(79) //                          81: lets the stick go
        .hold(South, 1) //                   160: jumps
        .wait(19) //                         161
        .hold(North, 1) //                   180: plunges
        .wait(9) //                          181
        .stick(0.0, 1.0, 60) //              190: walks
        .state(up, none, &[East], 1) //      250: dashes
        .stick(0.0, 1.0, 5) //               251
        .state(up, none, &[South], 1) //     256: asks for a jump in the dash
        .stick(0.0, 1.0, 33) //              257
        .state(up, none, &[East], 1) //      290: dashes at the wall
        .stick(0.0, 1.0, 39) //              291: ... and pushes against it
}

/// Who a character is: for the words on the screen and the counts.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Cast {
    Player = 0,
    Twin = 1,
    Heavy = 2,
    Light = 3,
    Lunger = 4,
    Struck = 5,
}
const CAST: usize = 6;

/// The player's own state machine: the move it is in. The game writes it when it
/// gives the move, and puts it back to `Free` when the engine has taken the
/// `MoveOverride` away.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Doing {
    #[default]
    Free,
    Dashing,
    Sliding,
    Plunging,
}

/// The lunger's: its attack.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Attack {
    #[default]
    Ready,
    Lunging,
    Recovering,
}

/// The crate beside the struck: no character, only a `Transform`.
#[derive(Component)]
struct Crate;

#[derive(Component)]
struct Hud;

/// The run so far, for the checks. The lists are by [`Cast`].
#[derive(Resource, Default)]
struct Story {
    /// The frame the recording started on, if it has.
    start: Option<u32>,
    jumped: [u32; CAST],
    /// The script's frame each one first landed in, and how fast.
    landed: [Option<(u32, f32)>; CAST],
    /// The player's states, in the order they came.
    states: Vec<CharacterState>,
    /// Frames that began with a character `Driven` without a `MoveOverride`, or with
    /// one on the ground and not `Driven`.
    state_lies: u32,
    /// Places kept from one check for a later one.
    kept: [Vec3; 8],
    /// The struck: whether it was ever anything but `Idle`, or turned.
    struck_acted: bool,
    /// The heavy walker: the frames it was `Idle` and still moving.
    glided: u32,
    results: Vec<(&'static str, bool)>,
}

fn main() {
    println!("moves");
    App::new()
        // One step per TV frame at 60 Hz: the same moves on every machine.
        .insert_resource(DisplaySettings {
            region: Some(Region::Ntsc),
            clock: Clock::Frame,
            ..Default::default()
        })
        // (The plugin also makes the message of a hit known: the trap writes hits itself,
        // perhaps before anything that sends one exists.)
        .add_plugins((Ps2Plugin, KnockPlugin))
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                start_script,
                control,
                twin,
                pair,
                lunger,
                trap,
                carry,
                tally,
                watch,
                hud,
            )
                .chain(),
        )
        .add_systems(First, checks)
        .run();
}

/// The twelve triangles of a box from `low` to `high`, corners anticlockwise from outside.
fn block(low: Vec3, high: Vec3) -> [[Vec3; 3]; 12] {
    let corner = |i: usize| {
        Vec3::new(
            if i & 1 == 0 { low.x } else { high.x },
            if i & 2 == 0 { low.y } else { high.y },
            if i & 4 == 0 { low.z } else { high.z },
        )
    };
    const FACES: [[usize; 4]; 6] = [
        [1, 3, 7, 5],
        [0, 4, 6, 2],
        [2, 6, 7, 3],
        [0, 1, 5, 4],
        [4, 5, 7, 6],
        [0, 2, 3, 1],
    ];
    let mut triangles = [[Vec3::ZERO; 3]; 12];
    for (n, face) in FACES.iter().enumerate() {
        triangles[n * 2] = [corner(face[0]), corner(face[1]), corner(face[2])];
        triangles[n * 2 + 1] = [corner(face[0]), corner(face[2]), corner(face[3])];
    }
    triangles
}

/// A body and a head under `parent`, whose `Transform` is where the feet are.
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
    mut controllers: ResMut<Controllers>,
    mut story: ResMut<Story>,
    display: Res<Display>,
) {
    // The level: each box is a mesh to see and twelve triangles to bump into. Handed
    // to `Scenes`, it is the one level there is, and every `MoveIntent` finds it.
    let mut triangles = Vec::new();
    for (low, high, color) in BLOCKS {
        triangles.extend(block(low, high));
        let mesh = meshes.add(Mesh::cuboid(high - low));
        commands.spawn((
            Mesh3d::new(mesh, color),
            Transform::from_translation((low + high) * 0.5),
        ));
    }
    scenes.add_collision(Collision::from_triangles(triangles));

    // The player: a capsule, so that the beam stops it standing. Nothing here says
    // how it dashes or slides: `control` gives it a `MoveOverride` when a button asks.
    let player = commands
        .spawn((
            Cast::Player,
            Doing::Free,
            MoveIntent::default(),
            FaceMovement::default(),
            Character {
                shape: CharacterShape::Capsule,
                ..Character::default()
            },
            Transform::from_translation(PLAYER_START),
        ))
        .id();
    figure(&mut commands, &mut meshes, player, Color(240, 200, 60));

    // The twin: jumps when the player does, and comes down by gravity alone.
    let twin = commands
        .spawn((
            Cast::Twin,
            MoveIntent::default(),
            Transform::from_translation(TWIN_START),
        ))
        .id();
    figure(&mut commands, &mut meshes, twin, Color(150, 150, 150));

    // The pair. `Momentum` is the whole difference between them.
    let heavy = commands
        .spawn((
            Cast::Heavy,
            MoveIntent::default(),
            Momentum::new(GAIN, LOSS),
            Transform::from_translation(HEAVY_START),
        ))
        .id();
    figure(&mut commands, &mut meshes, heavy, Color(50, 80, 200));
    let light = commands
        .spawn((
            Cast::Light,
            MoveIntent::default(),
            Transform::from_translation(LIGHT_START),
        ))
        .id();
    figure(&mut commands, &mut meshes, light, Color(130, 170, 250));

    // The lunger.
    let lunger = commands
        .spawn((
            Cast::Lunger,
            Attack::Ready,
            MoveIntent::default(),
            FaceMovement::default(),
            Transform::from_translation(LUNGER_START),
        ))
        .id();
    figure(&mut commands, &mut meshes, lunger, Color(220, 80, 70));

    // The struck: its `KnockOnHit` keeps the push and does not move it (`carried`);
    // `carry` copies the push into the `MovePush`, and the engine walks it by that.
    let struck = commands
        .spawn((
            Cast::Struck,
            MoveIntent::default(),
            FaceMovement::default(),
            MovePush::default(),
            KnockOnHit::new(1.0).carried(),
            Transform::from_translation(STRUCK_START),
        ))
        .id();
    figure(&mut commands, &mut meshes, struck, Color(110, 200, 110));
    // The crate: the same reaction, moving the `Transform` itself. Nothing stops it.
    let crate_mesh = meshes.add(Mesh::cube(0.8));
    commands.spawn((
        Crate,
        KnockOnHit::new(1.0),
        Mesh3d::new(crate_mesh, Color(190, 150, 90)),
        Transform::from_translation(CRATE_START),
    ));

    commands.spawn((
        Camera3d {
            fov_degrees: 60.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_xyz(0.0, 15.0, 22.0).looking_at(Vec3::new(0.0, 0.0, 1.0), Vec3::Y),
    ));
    for line in 0..2 {
        commands.spawn((
            Hud,
            Text::new("", 2, Color(255, 255, 255)),
            Transform::from_xyz(
                0.0,
                display.screen.height as f32 / 2.0 - 24.0 - 20.0 * line as f32,
                0.0,
            ),
        ));
    }
    if bevy_ps2::self_play() {
        controllers.play(Port::ONE, script());
        story.start = Some(0);
    }
}

/// Where each one's feet start.
fn start_of(who: Cast) -> Vec3 {
    match who {
        Cast::Player => PLAYER_START,
        Cast::Twin => TWIN_START,
        Cast::Heavy => HEAVY_START,
        Cast::Light => LIGHT_START,
        Cast::Lunger => LUNGER_START,
        Cast::Struck => STRUCK_START,
    }
}

/// F1 (or "Play by itself") once the game has begun: the recording from the start,
/// with everyone back where they began.
#[allow(clippy::type_complexity)]
fn start_script(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut controllers: ResMut<Controllers>,
    mut cast: Query<(
        Entity,
        &Cast,
        &mut Transform,
        &mut Character,
        &mut MoveIntent,
        Option<&mut Momentum>,
        Option<&mut Doing>,
        Option<&mut Attack>,
    )>,
    mut crates: Query<(&mut Transform, &mut KnockOnHit), (With<Crate>, Without<Cast>)>,
    mut commands: Commands,
) {
    if story.start.is_some() || !bevy_ps2::self_play() {
        return;
    }
    controllers.play(Port::ONE, script());
    *story = Story {
        start: Some(stats.frame + 1),
        ..Story::default()
    };
    for (entity, &who, mut at, mut character, mut intent, momentum, doing, attack) in &mut cast {
        *at = Transform::from_translation(start_of(who));
        (character.crouching, character.rising) = (false, 0.0);
        intent.stop();
        // A character put somewhere else has no speed left, and no move under way.
        if let Some(mut momentum) = momentum {
            momentum.velocity = Vec3::ZERO;
        }
        if let Some(mut doing) = doing {
            *doing = Doing::Free;
        }
        if let Some(mut attack) = attack {
            *attack = Attack::Ready;
        }
        commands.entity(entity).remove::<MoveOverride>();
    }
    for (mut at, mut knock) in &mut crates {
        (at.translation, knock.velocity) = (CRATE_START, Vec3::ZERO);
    }
}

/// The frame of the script, if it is running.
fn script_frame(stats: &FrameStats, story: &Story) -> Option<u32> {
    stats
        .frame
        .checked_sub(story.start?)
        .filter(|&frame| frame < CHECK_FRAME)
}

/// The player's part: the controller into the `MoveIntent`, as in `examples/motor`,
/// and a `MoveOverride` when a button asks for a move.
#[allow(clippy::type_complexity)]
fn control(
    gamepads: Query<&Gamepad>,
    mut players: Query<(
        Entity,
        &Cast,
        &Transform,
        &CharacterState,
        &mut MoveIntent,
        &mut Doing,
        Has<MoveOverride>,
    )>,
    mut commands: Commands,
) {
    let Some(pad) = gamepads.iter().next() else {
        return;
    };
    for (player, who, at, state, mut intent, mut doing, overridden) in &mut players {
        if *who != Cast::Player {
            continue;
        }
        let mut stick = pad.left_stick();
        if stick.length_squared() < 0.04 {
            stick = pad.dpad();
        }
        intent.wish = stick;
        intent.jump = pad.just_pressed(GamepadButton::South);
        // A move is over when the engine has taken its override away.
        if !overridden && *doing != Doing::Free {
            *doing = Doing::Free;
        }
        // One move at a time. The way it faces is its −z.
        let front = at.rotation * Vec3::NEG_Z;
        if *doing == Doing::Free {
            if pad.just_pressed(GamepadButton::East) {
                commands
                    .entity(player)
                    .insert(MoveOverride::timed(front * DASH_SPEED, DASH_SECONDS));
                *doing = Doing::Dashing;
            } else if pad.just_pressed(GamepadButton::West) && state.grounded() {
                commands
                    .entity(player)
                    .insert(MoveOverride::slowing(front * SLIDE_SPEED, SLIDE_SLOWING));
                *doing = Doing::Sliding;
            } else if pad.just_pressed(GamepadButton::North) && state.airborne() {
                commands
                    .entity(player)
                    .insert(MoveOverride::down(PLUNGE_SPEED));
                *doing = Doing::Plunging;
            }
        }
        // A slide is low: the intent's crouch is obeyed during an override.
        intent.crouch = *doing == Doing::Sliding;
    }
}

/// The twin's part: it jumps when the player does.
fn twin(gamepads: Query<&Gamepad>, mut twins: Query<(&Cast, &mut MoveIntent)>) {
    let Some(pad) = gamepads.iter().next() else {
        return;
    };
    for (who, mut intent) in &mut twins {
        if *who == Cast::Twin && pad.just_pressed(GamepadButton::South) {
            intent.jump = true;
        }
    }
}

/// The pair's part: both wish to go forwards in the same frames, and to stand in the
/// same frame. (Without the script they walk whenever the player's stick is pushed.)
fn pair(
    stats: Res<FrameStats>,
    story: Res<Story>,
    gamepads: Query<&Gamepad>,
    mut walkers: Query<(&Cast, &mut MoveIntent)>,
) {
    let go = match script_frame(&stats, &story) {
        Some(frame) => (at::WALK..at::LET_GO).contains(&frame),
        None => gamepads
            .iter()
            .any(|pad| pad.left_stick().length() > 0.3 || pad.dpad() != Vec2::ZERO),
    };
    for (who, mut intent) in &mut walkers {
        if matches!(who, Cast::Heavy | Cast::Light) {
            intent.wish = if go { Vec2::Y } else { Vec2::ZERO };
        }
    }
}

/// The lunger's part: it wishes to walk on the whole time; its attack is two
/// overrides, one after the other.
fn lunger(
    stats: Res<FrameStats>,
    story: Res<Story>,
    gamepads: Query<&Gamepad>,
    mut lungers: Query<(
        Entity,
        &Transform,
        &mut Attack,
        &mut MoveIntent,
        Has<MoveOverride>,
    )>,
    mut commands: Commands,
) {
    let frame = script_frame(&stats, &story);
    // By the script, or with the player's dash.
    let attack_now = match frame {
        Some(frame) => frame == at::LUNGE,
        None => gamepads
            .iter()
            .any(|pad| pad.just_pressed(GamepadButton::East)),
    };
    for (entity, at, mut attack, mut intent, overridden) in &mut lungers {
        let walks = frame.is_none_or(|frame| (at::WALK..at::SECOND_DASH).contains(&frame));
        intent.wish = if walks { Vec2::Y } else { Vec2::ZERO };
        match *attack {
            Attack::Ready if attack_now => {
                let front = at.rotation * Vec3::NEG_Z;
                commands
                    .entity(entity)
                    .insert(MoveOverride::timed(front * LUNGE_SPEED, LUNGE_SECONDS));
                *attack = Attack::Lunging;
            }
            // The lunge is over: the engine removed it. Now the recovery.
            Attack::Lunging if !overridden => {
                commands
                    .entity(entity)
                    .insert(MoveOverride::hold(RECOVER_SECONDS));
                *attack = Attack::Recovering;
            }
            Attack::Recovering if !overridden => *attack = Attack::Ready,
            _ => {}
        }
    }
}

/// The trap: a hit the game writes itself, on the struck and on the crate, from their
/// +x side. (Without the script: whenever the player plunges.)
fn trap(
    stats: Res<FrameStats>,
    story: Res<Story>,
    gamepads: Query<&Gamepad>,
    targets: Query<(Entity, &Transform, Option<&Cast>), With<KnockOnHit>>,
    mut hits: MessageWriter<HitLanded>,
) {
    let now = match script_frame(&stats, &story) {
        Some(frame) => frame == at::TRAP,
        None => gamepads
            .iter()
            .any(|pad| pad.just_pressed(GamepadButton::North)),
    };
    if !now {
        return;
    }
    for (target, at, who) in &targets {
        if who.is_some_and(|who| *who != Cast::Struck) {
            continue;
        }
        hits.write(HitLanded {
            attacker: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            target,
            collider: target,
            damage: Damage::new(0.0).with_knock(KNOCK),
            point: at.translation + Vec3::X * 0.35,
            // From the target towards what hit it: it is pushed the other way, −x.
            normal: Vec3::X,
        });
    }
}

/// A hit's push, handed to the engine: the reaction keeps it (and slows it), the
/// `MovePush` is what the character is walked by, so the wall stops it.
fn carry(mut hit: Query<(&KnockOnHit, &mut MovePush)>) {
    for (knock, mut push) in &mut hit {
        if push.0 != knock.velocity {
            push.0 = knock.velocity;
        }
    }
}

/// Counts the messages of the frame before, by who they are about.
fn tally(
    stats: Res<FrameStats>,
    mut jumped: MessageReader<Jumped>,
    mut landed: MessageReader<Landed>,
    cast: Query<&Cast>,
    mut story: ResMut<Story>,
) {
    let frame = stats.frame.saturating_sub(story.start.unwrap_or(0));
    for jump in jumped.read() {
        if let Ok(&who) = cast.get(jump.entity) {
            story.jumped[who as usize] += 1;
        }
    }
    for landing in landed.read() {
        if let Ok(&who) = cast.get(landing.entity) {
            story.landed[who as usize].get_or_insert((frame, landing.speed));
        }
    }
}

/// Follows the states: the player's in order, through `Changed<CharacterState>`.
fn watch(
    changed: Query<(&Cast, &CharacterState), Changed<CharacterState>>,
    all: Query<(&Cast, &CharacterState, &Transform, Option<&Momentum>)>,
    mut story: ResMut<Story>,
) {
    for (&who, &state) in &changed {
        if who == Cast::Player {
            story.states.push(state);
        }
    }
    for (&who, &state, at, momentum) in &all {
        if who == Cast::Struck {
            story.struck_acted |= state != CharacterState::Idle || at.rotation != Quat::IDENTITY;
        }
        if let Some(momentum) = momentum
            && state == CharacterState::Idle
            && momentum.velocity != Vec3::ZERO
        {
            story.glided += 1;
        }
    }
}

#[allow(clippy::type_complexity)]
fn hud(
    stats: Res<FrameStats>,
    cast: Query<(
        &Cast,
        &CharacterState,
        Option<&Doing>,
        Option<&Attack>,
        Option<&Momentum>,
    )>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let mut lines = [const { alloc::string::String::new() }; 2];
    for (&who, &state, doing, attack, momentum) in &cast {
        match (who, doing, attack, momentum) {
            (Cast::Player, Some(doing), ..) => lines[0] = format!("YOU {state:?} {doing:?}"),
            (Cast::Lunger, _, Some(attack), _) => {
                lines[1] = format!("LUNGER {state:?} {attack:?}  {}", lines[1])
            }
            (Cast::Heavy, .., Some(momentum)) => {
                lines[1] = format!("{}HEAVY {:.1} M/S", lines[1], momentum.velocity.length())
            }
            _ => {}
        }
    }
    for (line, mut text) in lines.into_iter().zip(texts.iter_mut()) {
        text.text = line;
    }
}

/// Runs at the start of every frame: checks each part at its frame, and reports at
/// [`CHECK_FRAME`].
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    time: Res<Time>,
    mut story: ResMut<Story>,
    cast: Query<(
        &Cast,
        &Transform,
        &Character,
        &CharacterState,
        &MoveIntent,
        Has<MoveOverride>,
    )>,
    momenta: Query<&Momentum>,
    doings: Query<&Doing>,
    crates: Query<&Transform, With<Crate>>,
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
    let (Some(player), Some(twin), Some(heavy), Some(light), Some(lunger), Some(struck)) = (
        find(Cast::Player),
        find(Cast::Twin),
        find(Cast::Heavy),
        find(Cast::Light),
        find(Cast::Lunger),
        find(Cast::Struck),
    ) else {
        return;
    };
    let (Ok(momentum), Ok(&doing), Ok(crate_at)) =
        (momenta.single(), doings.single(), crates.single())
    else {
        return;
    };
    let (_, at, character, &state, intent, overridden) = player;
    let feet = at.translation;
    // A frame's length, and how far a walk goes in one.
    let dt = time.delta_secs();
    let pace = intent.walk_speed * dt;
    let story = &mut *story;
    let mut results = core::mem::take(&mut story.results);
    let mut note = |name: &'static str, ok: bool| {
        if !ok {
            println!(
                "frame {frame}: {name}: player {feet:?} {state:?} {doing:?} override {overridden}, \
                 heavy {:?} {:?}, light {:?}, lunger {:?} {:?}, struck {:?}, crate {:?}",
                heavy.1.translation,
                momentum.velocity,
                light.1.translation,
                lunger.1.translation,
                lunger.3,
                struck.1.translation,
                crate_at.translation
            );
        }
        results.push((name, ok));
    };
    let near = |a: f32, b: f32, within: f32| (a - b).abs() <= within;
    // As the engine left the last frame: `Driven` exactly while an override is there
    // and the feet are down.
    for (_, _, _, &state, _, overridden) in &cast {
        if (state == CharacterState::Driven) != (overridden && state.grounded()) {
            story.state_lies += 1;
        }
    }
    // Places a later check starts from.
    let keeps = [
        (at::DASH, 0, feet),
        (at::TRAP, 1, struck.1.translation),
        (at::SLIDE, 2, feet),
        (at::LUNGE, 3, lunger.1.translation),
        (
            at::LET_GO,
            4,
            Vec3::new(heavy.1.translation.z, light.1.translation.z, 0.0),
        ),
        (at::PLUNGE, 5, feet),
        (at::SECOND_DASH, 6, feet),
        (at::WALL_DASH, 7, feet),
    ];
    for (when, slot, place) in keeps {
        if frame == when {
            story.kept[slot] = place;
        }
    }
    match frame {
        // The pair, one frame into their walk.
        f if f == at::WALK + 1 => note(
            "without Momentum a walker is at full speed in its first frame; with it, at a frame's gain",
            near(LIGHT_START.z - light.1.translation.z, pace, 1e-4)
                && near(HEAVY_START.z - heavy.1.translation.z, GAIN * dt * dt, 1e-4)
                && *heavy.3 == CharacterState::Walking,
        ),
        // 4 m/s at 8 m/s²: half a second, thirty frames.
        f if f == at::WALK + 30 => note(
            "Momentum reaches the walk's speed after speed ÷ acceleration seconds, having covered half the way",
            near(momentum.velocity.length(), intent.walk_speed, 1e-3)
                && near(
                    HEAVY_START.z - heavy.1.translation.z,
                    0.5 * (LIGHT_START.z - light.1.translation.z) + 0.5 * pace,
                    0.01,
                ),
        ),
        f if f == at::DASH + 6 => note(
            "in a dash the character is Driven, has its override, and moves at the dash's speed",
            state == CharacterState::Driven
                && overridden
                && doing == Doing::Dashing
                && near(story.kept[0].z - feet.z, 6.0 * DASH_SPEED * dt, 0.01),
        ),
        at::DASH_OVER => {
            note(
                "a dash covers speed × seconds and then the engine removes it: the state is the wish's again",
                near(story.kept[0].z - feet.z, DASH_SPEED * DASH_SECONDS, 0.01)
                    && !overridden
                    && state == CharacterState::Walking,
            );
        }
        at::UNDER => note(
            "a slide with the intent's crouch passes under the beam that stops a standing capsule",
            state == CharacterState::Driven
                && character.crouching
                && feet.z > BEAM.0
                && feet.z < BEAM.1
                && feet.y.abs() < 0.01,
        ),
        at::SLIDE_OVER => {
            // Each frame goes at the speed it began with: half a frame more than
            // speed² ÷ (2 × slowing).
            let carries =
                SLIDE_SPEED * SLIDE_SPEED / (2.0 * SLIDE_SLOWING) + 0.5 * SLIDE_SPEED * dt;
            note(
                "a slide slows to rest after speed² ÷ (2 × slowing) metres and is over by itself",
                near(story.kept[2].z - feet.z, carries, 0.03) && !overridden,
            );
        }
        at::LUNGE_OVER => {
            note(
                "the lunge carried the lunger its metre, faster than it walks",
                near(
                    story.kept[3].z - lunger.1.translation.z,
                    LUNGE_SPEED * LUNGE_SECONDS,
                    0.01,
                ),
            );
            story.kept[3] = lunger.1.translation;
        }
        f if f == at::LUNGE_OVER + 9 => note(
            "held by an override it is Driven and stands, though its intent wishes to walk",
            *lunger.3 == CharacterState::Driven
                && lunger.5
                && lunger.4.wish == Vec2::Y
                && lunger.1.translation == story.kept[3],
        ),
        at::RECOVERED => note(
            "the hold lasted its 0.3 seconds, and not a frame of walking slipped in",
            lunger.1.translation == story.kept[3] && !lunger.5,
        ),
        at::WALKS_ON => note(
            "after its recovery the lunger walks on by the wish it had all along",
            *lunger.3 == CharacterState::Walking
                && near(
                    story.kept[3].z - lunger.1.translation.z,
                    (at::WALKS_ON - at::RECOVERED) as f32 * pace,
                    1e-3,
                ),
        ),
        f if f == at::LET_GO + 1 => note(
            "let go, the walker without Momentum stands in that frame; the one with it goes on",
            light.1.translation.z == story.kept[4].y
                && near(
                    story.kept[4].x - heavy.1.translation.z,
                    (intent.walk_speed - LOSS * dt) * dt,
                    1e-4,
                )
                && *heavy.3 == CharacterState::Idle,
        ),
        at::STANDS => note(
            "out from under the beam the player stands up again, its move over",
            state == CharacterState::Idle && !character.crouching && doing == Doing::Free,
        ),
        f if f == at::PLUNGE + 3 => note(
            "a plunge falls at exactly its speed, whatever gravity had made of the jump",
            state == CharacterState::Falling
                && overridden
                && near(story.kept[5].y - feet.y, 3.0 * PLUNGE_SPEED * dt, 1e-3),
        ),
        at::PLUNGED => note(
            "the plunge is over when the feet are down, and the landing says how fast",
            state == CharacterState::Idle
                && !overridden
                && feet.y.abs() < 0.01
                && story.landed[0].is_some_and(|(_, speed)| near(speed, PLUNGE_SPEED, 1e-3)),
        ),
        at::SECOND_OVER => note(
            "a jump asked for in a dash is taken and not made",
            near(story.kept[6].z - feet.z, DASH_SPEED * DASH_SECONDS, 0.01)
                && feet.y.abs() < 0.01
                && story.jumped[0] == 1
                && !intent.jump,
        ),
        f if f == at::JUMP_IN_DASH + 2 => note(
            "... nor does it leave the ground in that dash",
            state == CharacterState::Driven && character.grounded,
        ),
        at::AT_WALL => note(
            "a dash into a wall is stopped by it, and still ends on time",
            near(feet.z, DASH_WALL + character.radius, 0.05)
                && story.kept[7].z - feet.z < DASH_SPEED * DASH_SECONDS - 0.5
                && !overridden,
        ),
        _ => {}
    }
    story.results = results;
    if frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    let struck_went = story.kept[1].x - struck.1.translation.x;
    let crate_went = CRATE_START.x - crate_at.translation.x;
    let trailing = heavy.1.translation.z - light.1.translation.z;
    println!(
        "frame {}: frame time {dt:.5} s; player {feet:?} {:?}; jumps {:?}, landings {:?}; \
         the heavy walker trails by {trailing:.3} m and glided {} frames; pushed: the struck \
         {struck_went:.3} m, the crate {crate_went:.3} m; {} frames with a state that lied; \
         work {} us",
        stats.frame,
        story.states,
        story.jumped,
        story.landed,
        story.glided,
        story.state_lies,
        stats.work_micros
    );
    for &(name, ok) in &story.results {
        t.check(name, ok);
    }
    t.check("every part was checked", story.results.len() == 17);
    use CharacterState::{Crouching, Driven, Falling, Idle, Rising, Walking};
    t.check(
        "Changed<CharacterState> showed the player's states once each, Driven for each move on the ground",
        story.states
            == [
                Idle, Walking, Driven, Walking, Driven, Crouching, Idle, Rising, Falling, Idle,
                Walking, Driven, Walking, Driven, Walking,
            ],
    );
    t.check(
        "on every frame, for everyone: Driven exactly while a MoveOverride is there and the feet are down",
        story.state_lies == 0,
    );
    t.check(
        "the plunging player landed long before its twin, which jumped in the same frame",
        match (story.landed[0], story.landed[1]) {
            (Some((player, _)), Some((twin, speed))) => {
                player < at::PLUNGED && twin >= player + 15 && speed < 10.0
            }
            _ => false,
        } && twin.1.translation == TWIN_START,
    );
    // Reaching 4 m/s took it 30 frames at half the speed on average; losing it, 15.
    let lost_gaining = 0.5 * intent.walk_speed * (intent.walk_speed / GAIN) - 0.5 * pace;
    let won_losing = 0.5 * intent.walk_speed * (intent.walk_speed / LOSS) - 0.5 * pace;
    t.check(
        "Momentum cost the heavy walker speed²÷(2×gain) on the way up and gave back speed²÷(2×loss) at the end",
        near(trailing, lost_gaining - won_losing, 0.01)
            && momentum.velocity == Vec3::ZERO
            && story.glided >= 14,
    );
    t.check(
        "a hit's push carried in a MovePush is stopped by the wall; the same push on a Transform goes through",
        near(
            struck.1.translation.x,
            KNOCK_WALL + struck.2.radius,
            0.02,
        ) && crate_at.translation.x < KNOCK_WALL
            && near(crate_went, KNOCK / 8.0, 0.02),
    );
    t.check(
        "pushed, the struck stayed Idle and kept its facing: a push is done to it, not by it",
        !story.struck_acted && struck_went > 0.3,
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the controller is yours from now on
}
