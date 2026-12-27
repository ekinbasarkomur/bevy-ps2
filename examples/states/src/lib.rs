//! Animation from a state machine: the game writes what a character is doing, and the
//! engine's [`AnimateByState`] plays the animation that goes with it.
//!
//! ```text
//! make-assets.py   makes the figure (run it again to change it)
//! assets/          characters/CH_States.glb   boxes on fourteen bones; animations
//!                                             "Idle", "Walk", "Run", "Jump", "Aim"
//! src/             this file
//! ```
//!
//! Two state machines, both components of this example (enums on the entity):
//!
//! - [`Move`]: `Idle`, `Walk`, `Run` or `Jump { left }`, from the left stick, □ and ✕;
//! - [`Upper`]: `Relaxed` or `Aim`, from R1.
//!
//! The only system that knows the controller, [`drive`], writes those two components
//! and nothing else. Nothing in this file calls an `AnimationPlayer`, an
//! `AnimationBlend` or an `AnimationLayers`: three tables do.
//!
//! - The figure on the left has `AnimateByState<Move>` (the whole body: each state its
//!   animation, cross-faded) and `AnimateByState<Upper>` on a layer masked from
//!   "Torso" (the upper body aims whatever the legs do).
//! - The figure on the right has only the `Move` table: what the left one's legs must
//!   match, and what its upper body must match when it is not aiming.
//! - The sprite at the bottom has `SpriteAnimByState<Move>`: the same state chooses
//!   frames of a sprite sheet (made in code).
//!
//! And a third state machine, [`Feat`], whose animation is not played but *set*:
//!
//! - The figure at the far left does a move tied to the game's own clock: every four
//!   seconds or so it goes through "Jump" and back out of it, slowly, by a time that
//!   [`pull`] writes into its table each frame ([`StateClip::driven`]). The table
//!   cross-fades to the animation as to any other and never moves it on.
//! - The figure at the far right has no table: its `AnimationPlayer` stands in "Jump"
//!   at the same time, set by hand. It is what the left one's pose must match.
//! - The small sprite beside the first has `SpriteAnimByState<Feat>` with driven
//!   frames ([`StateFrames::driven`]): the same time chooses its frame.
//!
//! Left stick (WASD on a keyboard): walk. □ (C) held: run. ✕ (Space): jump. R1 (E)
//! held: aim. In a test a [`Recording`] holds the controller.
#![no_std]
extern crate alloc;
use alloc::format;
use alloc::vec::Vec;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    AnimateByState, AnimationBlend, AnimationLayers, AnimationPlayer, BoneMask, Camera3d,
    ClearColor, Clock, Color, Controllers, Display, DisplaySettings, FrameStats, Mesh, Mesh3d,
    Meshes, Port, Ps2Plugin, Recording, SceneId, Scenes, SpriteAnimByState, SpriteAnimation,
    SpriteSheet, StateClip, StateFrames, StateKey, Text,
};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 170, 200);
/// The frame the checks run in; the recording ends just before it.
const CHECK_FRAME: u32 = 560;
/// The layer slot of the upper body: the game numbers its own.
const UPPER_SLOT: usize = 0;
/// The upper body: the torso and all under it (head, arms).
const UPPER_BODY: BoneMask = BoneMask::from_bone("Torso");
/// Seconds the changes take: any state (the table's own), to a run, to a jump, and the
/// aim coming in or going out.
const BLEND: f32 = 0.2;
const RUN_BLEND: f32 = 0.3;
const JUMP_BLEND: f32 = 0.1;
const AIM_BLEND: f32 = 0.25;
/// How fast the walk plays: the table's `pace`, which a game would work out from how
/// fast the character moves over the ground.
const WALK_PACE: f32 = 1.25;
/// Seconds a jump lasts: longer than its animation (0.4 s), which then holds its end.
const JUMP_SECONDS: f32 = 0.8;
/// The move by the game's clock: frames in one round, the frame of a round it begins
/// in, and the seconds of "Jump" it goes through and back (the animation's length).
const FEAT_ROUND: u32 = 240;
const FEAT_FROM: u32 = 120;
const FEAT_SECONDS: f32 = 0.4;
/// Seconds each frame of the driven sprite is due for, and its frames in the sheet.
const FEAT_FRAME_SECONDS: f32 = 0.1;
const FEAT_FRAMES: (u32, u32) = (8, 11);
/// The figure's bones, as make-assets.py names them; the first six are under the mask.
const MASKED: [&str; 6] = [
    "Torso",
    "Head",
    "UpperArm.L",
    "LowerArm.L",
    "UpperArm.R",
    "LowerArm.R",
];
const UNMASKED: [&str; 8] = [
    "Root", "Hips", "Thigh.L", "Shin.L", "Foot.L", "Thigh.R", "Shin.R", "Foot.R",
];

/// What the body does: the first state machine. A jump carries the seconds it has
/// left; to the tables it is one state however many those are (see `key`).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Move {
    Idle,
    Walk,
    Run,
    Jump { left: f32 },
}

impl StateKey for Move {
    fn key(&self) -> u32 {
        match self {
            Move::Idle => 0,
            Move::Walk => 1,
            Move::Run => 2,
            Move::Jump { .. } => 3,
        }
    }
}

/// The animation each `Move` plays, by its number ([`StateKey::key`]), and the
/// seconds the change to it takes.
const MOVES: [(&str, f32); 4] = [
    ("Idle", BLEND),
    ("Walk", BLEND),
    ("Run", RUN_BLEND),
    ("Jump", JUMP_BLEND),
];
/// The sprite sheet's frames for each `Move`: first and last.
const SPRITE_FRAMES: [(u32, u32); 4] = [(0, 3), (4, 7), (4, 7), (8, 11)];

/// What the upper body does: the second state machine, independent of the first.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Upper {
    Relaxed,
    Aim,
}

impl StateKey for Upper {
    fn key(&self) -> u32 {
        *self as u32
    }
}

/// What the third figure does: the third state machine. Its move's time is the
/// game's, not the animation player's.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Feat {
    Waiting,
    PullUp,
}

impl StateKey for Feat {
    fn key(&self) -> u32 {
        *self as u32
    }
}

/// The game's clock for the move: the seconds into "Jump" that frame `frame` shows,
/// or `None` while the figure waits. Up to the animation's end in a second, and back
/// down in another: no animation player plays that.
fn feat_time(frame: u32) -> Option<f32> {
    let into = (frame % FEAT_ROUND).checked_sub(FEAT_FROM)?;
    let half = (FEAT_ROUND - FEAT_FROM) / 2;
    let steps = if into <= half { into } else { 2 * half - into };
    Some(FEAT_SECONDS * steps as f32 / half as f32)
}

/// The figure whose "Jump" is driven by its table, and the one whose player is set by
/// hand to compare it with.
#[derive(Component)]
struct Puller;
#[derive(Component)]
struct Shadow;

/// The figure with both tables, and the one with the `Move` table only.
#[derive(Component)]
struct Hero;
#[derive(Component)]
struct Twin;

#[derive(Component)]
struct Hud;

#[derive(Resource)]
struct Figure(SceneId);

/// What the checks have seen so far.
#[derive(Resource, Default)]
struct Story {
    /// Frames watched, and those spent in each `Move`.
    frames: u32,
    in_state: [u32; 4],
    /// The state last frame, and how often it became another.
    last: Option<u32>,
    changes: u32,
    /// Frames in which the body played neither its state's animation nor a cross-fade
    /// to it.
    wrong_clip: u32,
    /// Cross-fades that began, and each finished one: the state it went to and the
    /// seconds it took.
    fades_begun: u32,
    fading: Option<(u32, f32)>,
    fades: Vec<(u32, f32)>,
    /// The frame's time, for the tolerance of the fades' lengths.
    frame_seconds: f32,
    /// Frames the walk played alone at another speed than the pace; frames it played
    /// alone at all.
    walk_off_pace: u32,
    walk_frames: u32,
    was_alone: bool,
    /// Frames the jump stood on its last pose while the state was still `Jump`.
    jump_held: u32,
    /// The upper body. Frames compared; the most the bones outside the mask differed
    /// from the twin's; the most the masked bones differed while relaxed (and how many
    /// frames that was); the most they differed while aiming.
    unmasked_off: f32,
    relaxed_frames: u32,
    relaxed_off: f32,
    aim_frames: u32,
    aimed: f32,
    /// The aim layer's fades: seconds each took.
    layer_fading: Option<f32>,
    layer_fades: Vec<f32>,
    /// The sprite: frames outside its state's run of the sheet; changes of state, and
    /// those after which it did not show the run's first frame at once; frames a
    /// finished jump stood on its last.
    sprite_wrong: u32,
    sprite_changes: u32,
    sprite_late: u32,
    sprite_last: Option<u32>,
    sprite_jump_ended: u32,
    /// The driven move. Frames in it; those in which its animation was not where the
    /// game's clock had put it (in the blend while it fades in, in the player after),
    /// or was given a speed; frames it faded in; frames the time came down again.
    feat_frames: u32,
    feat_off_time: u32,
    feat_fading: u32,
    feat_backwards: u32,
    feat_last_time: f32,
    feat_was_alone: bool,
    /// Frames its pose was compared with the figure set by hand, and the most any bone
    /// differed.
    feat_compared: u32,
    feat_pose_off: f32,
    /// The driven sprite: frames it showed another frame than the one due.
    feat_sprite_frames: u32,
    feat_sprite_wrong: u32,
}

fn main() {
    println!("states");
    App::new()
        // One TV frame per update: the fades' lengths are the same on every run, however
        // busy the machine is.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (drive, pull, hud))
        .add_systems(
            First,
            (watch, watch_upper, watch_sprite, watch_feat, checks).chain(),
        )
        .run();
}

/// What the controller does in a test. The numbers at the right are the frames each
/// step covers (the recording starts in frame 2).
fn script() -> Recording {
    use GamepadButton::*;
    let up = Vec2::Y;
    let none = Vec2::ZERO;
    Recording::new()
        .wait(38) //                                   2-39    idle
        .stick(0.0, 1.0, 60) //                       40-99    walk
        .state(up, none, &[West], 60) //             100-159   run
        .state(up, none, &[West, South], 1) //       160       jump, from the run
        .state(up, none, &[West], 69) //             161-229   ... and run on after it
        .wait(40) //                                 230-269   idle
        .hold(RightTrigger, 60) //                   270-329   idle, aiming
        .state(up, none, &[RightTrigger], 60) //     330-389   walk, aiming
        .stick(0.0, 1.0, 40) //                      390-429   walk, relaxed again
        .wait(40) //                                 430-469   idle
        .hold(South, 1) //                           470       jump, from standing
        .wait(88) //                                 471-558   ... and idle after it
}

/// A pixel as the graphics chip stores it: alpha 0x80 is opaque, 0 transparent.
const fn pixel(r: u32, g: u32, b: u32, a: u32) -> u32 {
    r | g << 8 | b << 16 | a << 24
}

/// The sprite sheet: 4 by 4 frames of 16 by 16 texels. Row 0 stands (a block that
/// breathes), row 1 walks (two feet that step), row 2 jumps (the block rises); row 3
/// is empty.
fn sheet_pixels() -> Vec<u32> {
    let mut pixels = alloc::vec![0u32; 64 * 64];
    let mut rect = |frame: u32, x: u32, y: u32, w: u32, h: u32, colour: u32| {
        let (left, top) = (frame % 4 * 16, frame / 4 * 16);
        for py in y..(y + h).min(16) {
            for px in x..(x + w).min(16) {
                pixels[((top + py) * 64 + left + px) as usize] = colour;
            }
        }
    };
    let body = pixel(230, 150, 60, 0x80);
    let feet = pixel(70, 50, 40, 0x80);
    for step in 0..4 {
        // Standing: the body a texel taller on two of the four frames.
        let tall = [0, 1, 1, 0][step as usize];
        rect(step, 4, 3 - tall, 8, 9 + tall, body);
        rect(step, 4, 12, 3, 3, feet);
        rect(step, 9, 12, 3, 3, feet);
        // Walking: the feet apart, together, apart the other way, together.
        let (a, b) = [(2, 11), (5, 8), (11, 2), (8, 5)][step as usize];
        rect(4 + step, 4, 3, 8, 9, body);
        rect(4 + step, a, 12, 3, 3, feet);
        rect(4 + step, b, 12, 3, 2, feet);
        // Jumping: up, and held there.
        let up = [0, 2, 3, 3][step as usize];
        rect(8 + step, 4, 3 - up, 8, 9, body);
        rect(8 + step, 4, 12 - up, 3, 2, feet);
        rect(8 + step, 9, 12 - up, 3, 2, feet);
    }
    pixels
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let ground = meshes.add(Mesh::cuboid(Vec3::new(8.0, 0.2, 4.0)));
    commands.spawn((
        Mesh3d::new(ground, Color(110, 140, 95)),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));
    let figure = scenes
        .load("characters/CH_States.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the figure: {error:?}"));

    // The body's table: one line a state. A name is enough; a `StateClip` says more.
    let moves = || {
        AnimateByState::<Move>::new()
            .with_blend(BLEND)
            .with(Move::Idle, "Idle")
            .with(Move::Walk, StateClip::named("Walk").paced())
            .with(Move::Run, StateClip::named("Run").with_blend(RUN_BLEND))
            .with(
                Move::Jump { left: 0.0 },
                StateClip::named("Jump").once().with_blend(JUMP_BLEND),
            )
    };
    // The upper body's: a layer on the bones from "Torso" down, in while aiming.
    let upper = AnimateByState::<Upper>::new()
        .on_layer(UPPER_SLOT, UPPER_BODY)
        .with_blend(AIM_BLEND)
        .with(Upper::Aim, "Aim")
        .with(Upper::Relaxed, StateClip::off());

    let hero = commands
        .spawn((
            Hero,
            Move::Idle,
            Upper::Relaxed,
            AnimationBlend::new(),
            AnimationLayers::new(),
            moves(),
            upper,
            Transform::from_xyz(-0.9, 0.0, 0.0),
        ))
        .id();
    scenes.spawn_under(figure, hero, &mut commands);
    let twin = commands
        .spawn((
            Twin,
            Move::Idle,
            AnimationBlend::new(),
            moves(),
            Transform::from_xyz(0.9, 0.0, 0.0),
        ))
        .id();
    scenes.spawn_under(figure, twin, &mut commands);
    commands.insert_resource(Figure(figure));

    // The third state machine: its "Jump" is driven. The table switches to it and
    // cross-fades as for any state; the time is `by_state.time`, which `pull` writes.
    let puller = commands
        .spawn((
            Puller,
            Feat::Waiting,
            AnimationBlend::new(),
            AnimateByState::<Feat>::new()
                .with_blend(BLEND)
                .with(Feat::Waiting, "Idle")
                .with(Feat::PullUp, StateClip::named("Jump").driven().once()),
            Transform::from_xyz(-2.4, 0.0, -0.6),
        ))
        .id();
    scenes.spawn_under(figure, puller, &mut commands);
    // What it is compared with: no table, no blend. `pull` sets its player by hand.
    let shadow = commands
        .spawn((Shadow, Transform::from_xyz(2.4, 0.0, -0.6)))
        .id();
    scenes.spawn_under(figure, shadow, &mut commands);

    // The same state machine on a 2D sprite: frames of a sheet in place of animations.
    let sheet = SpriteSheet::grid(display.load_texture(64, 64, &sheet_pixels()), 16, 16, 4, 4);
    commands.spawn((
        Move::Idle,
        sheet.sprite(0, Vec2::splat(64.0)),
        SpriteAnimation::new(sheet, 0, 3, 0.2),
        SpriteAnimByState::<Move>::new()
            .with(Move::Idle, StateFrames::range(0, 3).with_seconds(0.2))
            .with(Move::Walk, StateFrames::range(4, 7).with_seconds(0.12))
            .with(
                Move::Run,
                StateFrames::range(4, 7).with_seconds(0.12).with_speed(2.0),
            )
            .with(
                Move::Jump { left: 0.0 },
                StateFrames::range(8, 11).with_seconds(0.08).once(),
            ),
        Transform::from_xyz(0.0, 56.0 - display.screen.height as f32 / 2.0, 1.0),
    ));
    // The driven move on a sprite: the frame due at the same time.
    commands.spawn((
        Feat::Waiting,
        sheet.sprite(0, Vec2::splat(48.0)),
        SpriteAnimation::new(sheet, 0, 3, 0.2),
        SpriteAnimByState::<Feat>::new()
            .with(Feat::Waiting, StateFrames::range(0, 3).with_seconds(0.2))
            .with(
                Feat::PullUp,
                StateFrames::range(FEAT_FRAMES.0, FEAT_FRAMES.1)
                    .with_seconds(FEAT_FRAME_SECONDS)
                    .driven()
                    .once(),
            ),
        Transform::from_xyz(-96.0, 56.0 - display.screen.height as f32 / 2.0, 1.0),
    ));

    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 0.3,
            far: 40.0,
        },
        Transform::from_xyz(0.0, 1.5, 5.0).looking_at(Vec3::new(0.0, 0.9, 0.0), Vec3::Y),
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
}

/// The two state machines: the controller in, states out. This is all the game does
/// about animation. It writes the states every frame, changed or not: a table only
/// acts when a state's number differs from the one it last set.
fn drive(
    time: Res<Time>,
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut controllers: ResMut<Controllers>,
    mut movers: Query<(&mut Move, Option<&mut AnimateByState<Move>>)>,
    mut uppers: Query<&mut Upper>,
) {
    if stats.frame == 1 && bevy_ps2::self_play() {
        // Nobody holds a controller in a test: a recording does, from frame 2.
        controllers.play(Port::ONE, script());
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    let moving = gamepad.left_stick().length() > 0.3;
    let on_the_ground = match (moving, gamepad.pressed(GamepadButton::West)) {
        (false, _) => Move::Idle,
        (true, false) => Move::Walk,
        (true, true) => Move::Run,
    };
    for (mut state, by_state) in &mut movers {
        *state = match *state {
            Move::Jump { left } if left > time.delta_secs() => Move::Jump {
                left: left - time.delta_secs(),
            },
            _ if gamepad.just_pressed(GamepadButton::South) => Move::Jump { left: JUMP_SECONDS },
            _ => on_the_ground,
        };
        // How fast the walk steps. (A game would write its speed over the ground
        // divided by the speed the walk was animated for.)
        if let Some(mut by_state) = by_state
            && by_state.pace != WALK_PACE
        {
            by_state.pace = WALK_PACE;
        }
    }
    for mut state in &mut uppers {
        *state = if gamepad.pressed(GamepadButton::RightTrigger) {
            Upper::Aim
        } else {
            Upper::Relaxed
        };
    }
}

/// The third state machine, and the time of its move: the game's own clock (here the
/// frame's number), written into the tables. Nothing else is needed to drive a clip.
#[allow(clippy::type_complexity)]
fn pull(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    figure: Option<Res<Figure>>,
    mut feats: Query<(
        &mut Feat,
        Option<&mut AnimateByState<Feat>>,
        Option<&mut SpriteAnimByState<Feat>>,
    )>,
    mut shadows: Query<&mut AnimationPlayer, With<Shadow>>,
) {
    let time = feat_time(stats.frame);
    for (mut feat, by_state, sprite_by_state) in &mut feats {
        let now = match time {
            Some(_) => Feat::PullUp,
            None => Feat::Waiting,
        };
        if *feat != now {
            *feat = now;
        }
        let Some(time) = time else {
            continue;
        };
        if let Some(mut by_state) = by_state {
            by_state.time = time;
        }
        if let Some(mut by_state) = sprite_by_state {
            by_state.time = time;
        }
    }
    // The figure to compare with: a plain player standing in "Jump" at the same time.
    // (Only for the checks: a game has no use for it.)
    let jump = figure.and_then(|figure| scenes.animation(figure.0, "Jump"));
    for mut player in &mut shadows {
        if let Some(jump) = jump
            && player.playing() != Some(jump)
        {
            player.play(jump);
            (player.speed, player.repeat) = (0.0, false);
        }
        player.time = time.unwrap_or(0.0);
    }
}

/// Follows the left figure's body: which animation plays in each state, and how long
/// the cross-fades take.
fn watch(
    time: Res<Time>,
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    figure: Option<Res<Figure>>,
    mut story: ResMut<Story>,
    heroes: Query<(&Move, &AnimationPlayer, &AnimationBlend), With<Hero>>,
) {
    let (Some(figure), Ok((state, player, blend))) = (figure, heroes.single()) else {
        return;
    };
    if stats.frame < 3 || stats.frame > CHECK_FRAME {
        return;
    }
    let story = &mut *story;
    let key = state.key();
    let (name, _) = MOVES[key as usize];
    let clip = scenes.animation(figure.0, name);
    let length = clip.map_or(0.0, |clip| scenes.animation_length(figure.0, clip));
    story.frames += 1;
    story.frame_seconds = time.delta_secs();
    story.in_state[key as usize] += 1;
    if story.last.is_some_and(|last| last != key) {
        story.changes += 1;
    }
    story.last = Some(key);

    let alone = player.playing() == clip && blend.animation().is_none();
    let fading_in = blend.fading() && blend.animation() == clip;
    if !alone && !fading_in {
        story.wrong_clip += 1;
    }
    // A cross-fade: from the frame it is first seen to the frame the player has taken
    // the animation over. The frame it began in is before the first it is seen in.
    match (story.fading, fading_in) {
        (None, true) => {
            story.fades_begun += 1;
            story.fading = Some((key, 2.0 * time.delta_secs()));
        }
        (Some((to, seconds)), true) if to == key => {
            story.fading = Some((to, seconds + time.delta_secs()));
        }
        (Some(_), true) => {
            // (Another fade before the last ended: the script leaves time, so no.)
            story.fades_begun += 1;
            story.fading = Some((key, 2.0 * time.delta_secs()));
        }
        (Some(done), false) => {
            story.fades.push(done);
            story.fading = None;
        }
        (None, false) => {}
    }
    // (Not in the frame the cross-fade arrived: the table gives the player its entry's
    // speed in the next, before that frame is played.)
    if alone && key == 1 && story.was_alone {
        story.walk_frames += 1;
        if player.speed != WALK_PACE {
            story.walk_off_pace += 1;
        }
    }
    story.was_alone = alone;
    if alone && key == 3 && !player.repeat && player.time >= length {
        story.jump_held += 1;
    }
}

/// How far apart two poses of a bone are: how far apart their turns are as four
/// numbers (q and −q are the same turn), plus the distance between their places.
fn apart(a: &Transform, b: &Transform) -> f32 {
    let turn = (a.rotation - b.rotation)
        .length()
        .min((a.rotation + b.rotation).length());
    turn + a.translation.distance(b.translation)
}

/// Compares the left figure's bones with the right one's, which has no upper-body
/// state.
fn watch_upper(
    time: Res<Time>,
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    mut story: ResMut<Story>,
    heroes: Query<(&Upper, &AnimationPlayer, &AnimationLayers), With<Hero>>,
    twins: Query<&AnimationPlayer, With<Twin>>,
    transforms: Query<&Transform>,
) {
    let (Ok((upper, hero, layers)), Ok(twin)) = (heroes.single(), twins.single()) else {
        return;
    };
    if stats.frame < 3 || stats.frame > CHECK_FRAME {
        return;
    }
    let bone = |player: &AnimationPlayer, name: &str| -> Option<Transform> {
        transforms
            .get(scenes.entity_named(player, name)?)
            .ok()
            .copied()
    };
    let most = |names: &[&str]| {
        names
            .iter()
            .map(|name| match (bone(hero, name), bone(twin, name)) {
                (Some(a), Some(b)) => apart(&a, &b),
                _ => f32::MAX,
            })
            .fold(0.0, f32::max)
    };
    let story = &mut *story;
    story.unmasked_off = story.unmasked_off.max(most(&UNMASKED));
    let layer = layers.get(UPPER_SLOT);
    let weight = layer.map_or(0.0, |layer| layer.weight);
    let fading = layer.is_some_and(|layer| layer.fading());
    match (story.layer_fading, fading) {
        (None, true) => story.layer_fading = Some(2.0 * time.delta_secs()),
        (Some(seconds), true) => story.layer_fading = Some(seconds + time.delta_secs()),
        (Some(seconds), false) => {
            story.layer_fades.push(seconds);
            story.layer_fading = None;
        }
        (None, false) => {}
    }
    if fading {
        return;
    }
    if *upper == Upper::Relaxed && weight == 0.0 {
        story.relaxed_frames += 1;
        story.relaxed_off = story.relaxed_off.max(most(&MASKED));
    }
    if *upper == Upper::Aim && weight == 1.0 {
        story.aim_frames += 1;
        story.aimed = story.aimed.max(most(&MASKED));
    }
}

/// Follows the sprite: its frame must be one of its state's.
fn watch_sprite(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    sprites: Query<(&Move, &SpriteAnimation)>,
) {
    let Ok((state, animation)) = sprites.single() else {
        return;
    };
    if stats.frame < 3 || stats.frame > CHECK_FRAME {
        return;
    }
    let key = state.key();
    let (first, last) = SPRITE_FRAMES[key as usize];
    let frame = animation.frame();
    if frame < first || frame > last {
        story.sprite_wrong += 1;
    }
    // Idle to walk, walk to jump and so on change the frames (walk to run does not:
    // the same run of the sheet, faster).
    if let Some(before) = story.sprite_last
        && before != key
        && SPRITE_FRAMES[before as usize] != (first, last)
    {
        story.sprite_changes += 1;
        if frame != first {
            story.sprite_late += 1;
        }
    }
    story.sprite_last = Some(key);
    if key == 3 && animation.finished() && frame == last {
        story.sprite_jump_ended += 1;
    }
}

/// Follows the driven move: where its animation's time is, and whether the pose is
/// the animation's at that time. This runs at the start of a frame and sees what the
/// frame before left, so the time to expect is that frame's.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn watch_feat(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    figure: Option<Res<Figure>>,
    mut story: ResMut<Story>,
    pullers: Query<(&Feat, &AnimationPlayer, &AnimationBlend), With<Puller>>,
    shadows: Query<&AnimationPlayer, With<Shadow>>,
    sprites: Query<(&Feat, &SpriteAnimation)>,
    transforms: Query<&Transform>,
) {
    let (Some(figure), Ok((feat, player, blend)), Ok(shadow)) =
        (figure, pullers.single(), shadows.single())
    else {
        return;
    };
    if stats.frame < 3 || stats.frame > CHECK_FRAME {
        return;
    }
    let (Some(time), Feat::PullUp) = (feat_time(stats.frame - 1), *feat) else {
        return;
    };
    let story = &mut *story;
    let jump = scenes.animation(figure.0, "Jump");
    story.feat_frames += 1;
    if time < story.feat_last_time {
        story.feat_backwards += 1;
    }
    story.feat_last_time = time;
    // While it fades in the animation is the blend's; after, the player's. Either way
    // it stands exactly at the game's time, at no speed. (The speed is not asked in
    // the frame the cross-fade arrived: the table gives the player its entry's speed
    // in the next, before that frame is played. The time is asked in every frame.)
    let fading_in = blend.fading() && blend.animation() == jump;
    let alone = player.playing() == jump && blend.animation().is_none();
    let right = if fading_in {
        blend.time == time && blend.speed == 0.0
    } else {
        alone && player.time == time && (player.speed == 0.0 || !story.feat_was_alone)
    };
    if !right {
        story.feat_off_time += 1;
    }
    story.feat_was_alone = alone;
    if fading_in {
        story.feat_fading += 1;
    }
    // The pose: every bone as the figure set by hand has it.
    if alone {
        let off = MASKED
            .iter()
            .chain(&UNMASKED)
            .map(|name| {
                let bone = |player: &AnimationPlayer| {
                    transforms.get(scenes.entity_named(player, name)?).ok()
                };
                match (bone(player), bone(shadow)) {
                    (Some(a), Some(b)) => apart(a, b),
                    _ => f32::MAX,
                }
            })
            .fold(0.0, f32::max);
        story.feat_compared += 1;
        story.feat_pose_off = story.feat_pose_off.max(off);
    }
    // The sprite: the frame due at that time, the last one from the end on.
    for (feat, animation) in &sprites {
        if *feat != Feat::PullUp {
            continue;
        }
        let due = ((time / FEAT_FRAME_SECONDS) as u32).min(FEAT_FRAMES.1 - FEAT_FRAMES.0);
        story.feat_sprite_frames += 1;
        if animation.frame() != FEAT_FRAMES.0 + due {
            story.feat_sprite_wrong += 1;
        }
    }
}

fn hud(
    stats: Res<FrameStats>,
    heroes: Query<(&Move, &Upper, &AnimationLayers), With<Hero>>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    let Ok((state, upper, layers)) = heroes.single() else {
        return;
    };
    if stats.frame % 5 != 0 {
        return;
    }
    let weight = layers.get(UPPER_SLOT).map_or(0.0, |layer| layer.weight);
    let lines = [
        format!(
            "{}   STICK: WALK  SQUARE: RUN  X: JUMP",
            MOVES[state.key() as usize].0
        ),
        format!("{upper:?} {weight:.2}   R1: AIM"),
    ];
    for (line, mut text) in lines.into_iter().zip(texts.iter_mut()) {
        text.text = line;
    }
}

fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    heroes: Query<(&AnimateByState<Move>, &AnimationLayers), With<Hero>>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let dt = story.frame_seconds;
    let picked = heroes
        .single()
        .ok()
        .and_then(|(_, layers)| layers.get(UPPER_SLOT))
        .map_or(0, |layer| layer.mask_size());
    println!(
        "frame {}: {} frames watched, in idle/walk/run/jump {:?}; {} changes of state, \
         {} cross-fades begun; {} frames with the wrong animation; walk off its pace on \
         {} of {} frames; the jump held its end for {} frames",
        stats.frame,
        story.frames,
        story.in_state,
        story.changes,
        story.fades_begun,
        story.wrong_clip,
        story.walk_off_pace,
        story.walk_frames,
        story.jump_held
    );
    for (to, seconds) in &story.fades {
        let (name, set) = MOVES[*to as usize];
        println!("  cross-fade to {name}: {seconds:.3} s (set {set:.2} s)");
    }
    println!(
        "  upper body: mask picked {picked}; bones outside it off the twin's by {:.6}; \
         relaxed {} frames, off by {:.6}; aiming {} frames, off by {:.3}; layer fades {:?} s \
         (set {AIM_BLEND:.2} s); frame {dt:.4} s",
        story.unmasked_off,
        story.relaxed_frames,
        story.relaxed_off,
        story.aim_frames,
        story.aimed,
        story.layer_fades
    );
    println!(
        "  sprite: {} frames outside its state's; {} changes, {} of them late; a finished \
         jump stood for {} frames; work {} us",
        story.sprite_wrong,
        story.sprite_changes,
        story.sprite_late,
        story.sprite_jump_ended,
        stats.work_micros
    );
    println!(
        "  driven move: {} frames, its time off the game's on {}; faded in for {} frames; \
         the time came down on {} frames; pose compared on {} frames, off by {:.6}; its \
         sprite off the frame due on {} of {} frames",
        story.feat_frames,
        story.feat_off_time,
        story.feat_fading,
        story.feat_backwards,
        story.feat_compared,
        story.feat_pose_off,
        story.feat_sprite_wrong,
        story.feat_sprite_frames
    );
    t.check(
        "the script went through idle, walk, run and jump",
        story.in_state.iter().all(|&frames| frames > 20),
    );
    t.check(
        "every state plays its own animation, or is cross-fading to it",
        story.frames > 500 && story.wrong_clip == 0,
    );
    t.check(
        "nine changes of state began nine cross-fades, though the state is written every frame",
        story.changes == 9 && story.fades_begun == 9 && story.fades.len() == 9,
    );
    t.check(
        "each cross-fade lasts the time its entry sets (within a frame)",
        !story.fades.is_empty()
            && story
                .fades
                .iter()
                .all(|&(to, seconds)| (seconds - MOVES[to as usize].1).abs() <= dt * 1.01),
    );
    t.check(
        "the paced walk plays at the table's pace",
        story.walk_frames > 40 && story.walk_off_pace == 0,
    );
    t.check(
        "the jump plays once and holds its last pose while the state stays",
        story.jump_held > 20,
    );
    t.check(
        "the table knows the state it last set",
        heroes
            .single()
            .is_ok_and(|(by_state, _)| by_state.current() == Some(Move::Idle.key())),
    );
    t.check(
        "the upper-body state never moves a bone outside its mask (1e-5)",
        picked == MASKED.len() && story.unmasked_off <= 1e-5,
    );
    t.check(
        "aiming moves the masked bones, over idle and over the walk",
        story.aim_frames > 60 && story.aimed > 0.5,
    );
    t.check(
        "relaxed, the upper body is the body's animation again (1e-5)",
        story.relaxed_frames > 200 && story.relaxed_off <= 1e-5,
    );
    t.check(
        "the aim eases in and out over its time (within a frame)",
        story.layer_fades.len() == 2
            && story
                .layer_fades
                .iter()
                .all(|seconds| (seconds - AIM_BLEND).abs() <= dt * 1.01),
    );
    t.check(
        "the sprite only shows frames of its state",
        story.sprite_wrong == 0,
    );
    t.check(
        "a new state's first frame shows in the frame the state changed",
        story.sprite_changes == 8 && story.sprite_late == 0,
    );
    t.check(
        "the sprite's jump plays once and stands on its last frame",
        story.sprite_jump_ended > 10,
    );
    t.check(
        "a driven clip stands at the time the game wrote, on every frame, and is never played",
        story.feat_frames > 200 && story.feat_off_time == 0,
    );
    t.check(
        "it is cross-faded to like any other clip, at the game's time while it fades in",
        story.feat_fading >= 2 * ((BLEND / dt) as u32 - 2),
    );
    t.check(
        "the game's time ran backwards as well as forwards, and the clip followed",
        story.feat_backwards > 100,
    );
    t.check(
        "its pose is the animation's pose at the game's time, bone for bone (1e-5)",
        story.feat_compared > 150 && story.feat_pose_off <= 1e-5,
    );
    t.check(
        "a driven sprite shows the frame due at the game's time",
        story.feat_sprite_frames > 200 && story.feat_sprite_wrong == 0,
    );
    t.check("something was drawn", stats.triangles > 100);
    t.report(); // the test runner stops here; the figures are yours from now on
}
