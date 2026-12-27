//! Animation layers: the legs walk while the upper body holds an aim, with a mask of
//! bones and the engine's [`AnimationLayers`].
//!
//! ```text
//! make-assets.py   makes the figure (run it again to change it)
//! assets/          characters/CH_Layered.glb   boxes on fourteen bones; animations
//!                                              "Walk", "Aim", "Breathe"
//! src/             this file
//! ```
//!
//! Five copies of one figure stand in a row at the front, left to right:
//!
//! 1. **walk, aim on top**: the player plays "Walk"; a layer plays "Aim" on the bones of
//!    [`BoneMask::from_bone`]`("Torso")` (the torso, the head and the arms), eased in
//!    over half a second ([`Layer::fade_to`]);
//! 2. **walk**: "Walk" alone, as without layers: the base to compare with;
//! 3. **walk, layer at weight 0**: the same layer held at 0: must be the base exactly;
//! 4. **aim**: "Aim" alone, over the whole body: what the masked bones must match;
//! 5. **walk, aim, breathe**: as the first, and a second layer adds "Breathe" on top
//!    ([`LayerMode::Additive`]), on every bone ([`BoneMask::all`]).
//!
//! Behind them stand three more, each walking with the aim layer on from the start and
//! losing it halfway through the test, each another way: eased out over 0.3 seconds
//! ([`Layer::fade_to`]), over no time at all, and stopped ([`Layer::stop`]). From then
//! on they must be the second copy exactly: "Walk" does not move the head, so a layer
//! that left its last pose behind would leave the head turned.
//!
//! Every frame the checks compare the bones of the copies: under the mask the first
//! copy's are the fourth's, outside it the second's; the third's are the second's
//! exactly; the fifth's torso is the first's turned a few degrees about its x axis.
//!
//! ✕ (Space on a keyboard): ease the first copy's aim layer out, or in again. □ (C):
//! the fifth copy's breathing, off or on.
#![no_std]
extern crate alloc;
use alloc::format;
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    AnimationLayers, AnimationPlayer, BoneMask, Camera3d, ClearColor, Color, Display, FrameStats,
    LayerMode, Mesh, Mesh3d, Meshes, Ps2Plugin, SceneId, Scenes, Text,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 170, 200);
const CHECK_FRAME: u32 = 300;
/// The layer slots: the game numbers its own.
const AIM: usize = 0;
const BREATHE: usize = 1;
/// The upper body: the torso and all under it (head, arms).
const UPPER: BoneMask = BoneMask::from_bone("Torso");
/// The seconds the aim takes to come in.
const FADE: f32 = 0.5;
/// How many copies there are, and the frame the last four lose their aim layer.
const COPIES: usize = 9;
const TAKE_OUT_FRAME: u32 = 150;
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

/// Which copy an entity is (0..5, left to right; 5..9 behind them).
#[derive(Component, Clone, Copy)]
struct Place(usize);

#[derive(Component)]
struct Hud;

#[derive(Resource)]
struct Figure(SceneId);

/// What the checks have seen so far.
#[derive(Resource, Default)]
struct Story {
    started: bool,
    /// Frames compared (from the end of the fade on), and the most the bones differed:
    /// masked bones of copy 1 from copy 4, the others of copy 1 from copy 2 (angle in
    /// the turns' difference plus the distance in metres); copy 3 from copy 2, counted in frames that
    /// differ at all.
    frames: u32,
    masked_off: f32,
    unmasked_off: f32,
    weight_zero_differs: u32,
    /// The most the legs of copy 2 turned from where they stand at rest (radians): they
    /// must be walking for the rest to mean anything.
    stride: f32,
    /// The breath: the most the fifth copy's torso was turned from the first's, and the
    /// most that turn was off the x axis (radians).
    breath: f32,
    breath_off_axis: f32,
    /// The four copies whose layer was taken out (eased, at once, stopped, and the
    /// whole `AnimationLayers` component removed): frames compared since it was out,
    /// and the most their masked bones were off the walk alone.
    out_frames: [u32; 4],
    left_behind: [f32; 4],
}

fn main() {
    println!("layers");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (start, controls, take_out, hud))
        .add_systems(First, (watch, checks).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    let ground = meshes.add(Mesh::cuboid(Vec3::new(12.0, 0.2, 4.0)));
    commands.spawn((
        Mesh3d::new(ground, Color(110, 140, 95)),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));
    let figure = scenes
        .load("characters/CH_Layered.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the figure: {error:?}"));
    for n in 0..COPIES {
        let at = if n < 5 {
            Vec3::new((n as f32 - 2.0) * 1.3, 0.0, 0.0)
        } else {
            Vec3::new((n as f32 - 6.0) * 1.3, 0.0, -1.6)
        };
        let mut entity = commands.spawn((Place(n), Transform::from_translation(at)));
        if n != 1 && n != 3 {
            entity.insert(AnimationLayers::new());
        }
        let root = entity.id();
        scenes.spawn_under(figure, root, &mut commands);
    }
    commands.insert_resource(Figure(figure));
    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 0.3,
            far: 40.0,
        },
        Transform::from_xyz(0.0, 1.6, 6.5).looking_at(Vec3::new(0.0, 0.9, 0.0), Vec3::Y),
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

/// Once all the players are there, starts them in the same frame, so that every
/// animation is as far through as the others.
fn start(
    scenes: Res<Scenes>,
    figure: Option<Res<Figure>>,
    mut story: ResMut<Story>,
    mut copies: Query<(&Place, &mut AnimationPlayer, Option<&mut AnimationLayers>)>,
) {
    let Some(figure) = figure else { return };
    if story.started || copies.iter().count() < COPIES {
        return;
    }
    let number = |name: &str| {
        scenes
            .animation(figure.0, name)
            .unwrap_or_else(|| panic!("no animation {name}"))
    };
    let (walk, aim, breathe) = (number("Walk"), number("Aim"), number("Breathe"));
    for (copy, mut player, layers) in &mut copies {
        player.play(if copy.0 == 3 { aim } else { walk });
        let Some(mut layers) = layers else { continue };
        match copy.0 {
            0 => {
                layers.layer(AIM, aim, 0.0, UPPER).fade_to(1.0, FADE);
            }
            2 => {
                layers.layer(AIM, aim, 0.0, UPPER);
            }
            5.. => {
                layers.layer(AIM, aim, 1.0, UPPER);
            }
            _ => {
                layers.layer(AIM, aim, 1.0, UPPER);
                layers
                    .layer(BREATHE, breathe, 1.0, BoneMask::all())
                    .with_mode(LayerMode::Additive);
            }
        }
    }
    story.started = true;
}

/// The pad, once the checks are done (or when a person plays).
fn controls(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut copies: Query<(&Place, &mut AnimationLayers)>,
) {
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else {
        return;
    };
    for (copy, mut layers) in &mut copies {
        if copy.0 == 0
            && gamepad.just_pressed(GamepadButton::South)
            && let Some(layer) = layers.get_mut(AIM)
        {
            let to = if layer.weight > 0.5 { 0.0 } else { 1.0 };
            layer.fade_to(to, FADE);
        }
        if copy.0 == 4
            && gamepad.just_pressed(GamepadButton::West)
            && let Some(layer) = layers.get_mut(BREATHE)
        {
            let to = if layer.weight > 0.5 { 0.0 } else { 1.0 };
            layer.fade_to(to, 0.3);
        }
    }
}

/// Halfway through the test the four copies at the back lose their aim layer, each
/// another way.
fn take_out(
    stats: Res<FrameStats>,
    mut copies: Query<(Entity, &Place, &mut AnimationLayers)>,
    mut commands: Commands,
) {
    if stats.frame != TAKE_OUT_FRAME {
        return;
    }
    for (entity, copy, mut layers) in &mut copies {
        if copy.0 == 8 {
            // The component itself goes: the bones only its layer moved go back too.
            commands.entity(entity).remove::<AnimationLayers>();
            continue;
        }
        let Some(layer) = layers.get_mut(AIM) else {
            continue;
        };
        match copy.0 {
            5 => {
                layer.fade_to(0.0, 0.3);
            }
            6 => {
                layer.fade_to(0.0, 0.0);
            }
            7 => layer.stop(),
            _ => {}
        }
    }
}

/// How far apart two poses of a bone are: how far apart their turns are as four
/// numbers (q and −q are the same turn), plus the distance between their places in
/// metres. (Not the angle between the turns: worked out with an arc cosine, that is
/// a thousandth of a radian off for two equal turns.)
fn apart(a: &Transform, b: &Transform) -> f32 {
    let turn = (a.rotation - b.rotation)
        .length()
        .min((a.rotation + b.rotation).length());
    turn + a.translation.distance(b.translation)
}

/// Compares the copies' bones every frame.
fn watch(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    mut story: ResMut<Story>,
    copies: Query<(&Place, &AnimationPlayer, Option<&AnimationLayers>)>,
    transforms: Query<&Transform>,
) {
    if !story.started || stats.frame > CHECK_FRAME {
        return;
    }
    let mut players: [Option<&AnimationPlayer>; COPIES] = [None; COPIES];
    let mut fading = false;
    // Whether each of the last four copies' layers is out: no weight left, stopped, or
    // the component gone.
    let mut out = [false; 4];
    for (copy, player, layers) in &copies {
        players[copy.0] = Some(player);
        if copy.0 == 8 {
            out[3] = layers.is_none();
        } else if copy.0 >= 5 {
            out[copy.0 - 5] = layers
                .and_then(|layers| layers.get(AIM))
                .is_some_and(|layer| layer.animation().is_none() || layer.weight == 0.0);
        }
        if copy.0 == 0 {
            fading = layers
                .and_then(|layers| layers.get(AIM))
                .is_none_or(|layer| layer.fading() || layer.weight < 1.0);
        }
    }
    let bone = |copy: usize, name: &str| -> Option<Transform> {
        let entity = scenes.entity_named(players[copy]?, name)?;
        transforms.get(entity).ok().copied()
    };
    let rest = |name: &str| -> Option<Transform> {
        let scene = players[1]?.scene();
        let object = scenes.object_named(scene, name)?;
        scenes.objects(scene).nth(object).map(|(_, at, _)| *at)
    };
    // Weight 0 is the base exactly, from the first frame on.
    for name in MASKED.iter().chain(&UNMASKED) {
        if bone(2, name) != bone(1, name) {
            story.weight_zero_differs += 1;
            break;
        }
    }
    for name in ["Thigh.L", "Thigh.R"] {
        if let (Some(now), Some(rest)) = (bone(1, name), rest(name)) {
            story.stride = story.stride.max(now.rotation.angle_between(rest.rotation));
        }
    }
    for (n, out) in out.into_iter().enumerate() {
        if !out || stats.frame <= TAKE_OUT_FRAME {
            continue;
        }
        story.out_frames[n] += 1;
        for name in MASKED {
            let off = match (bone(5 + n, name), bone(1, name)) {
                (Some(a), Some(b)) => apart(&a, &b),
                _ => f32::MAX,
            };
            story.left_behind[n] = story.left_behind[n].max(off);
        }
    }
    if fading {
        return;
    }
    story.frames += 1;
    for name in MASKED {
        if let (Some(a), Some(b)) = (bone(0, name), bone(3, name)) {
            story.masked_off = story.masked_off.max(apart(&a, &b));
        } else {
            story.masked_off = f32::MAX;
        }
    }
    for name in UNMASKED {
        if let (Some(a), Some(b)) = (bone(0, name), bone(1, name)) {
            story.unmasked_off = story.unmasked_off.max(apart(&a, &b));
        } else {
            story.unmasked_off = f32::MAX;
        }
    }
    if let (Some(aimed), Some(breathing)) = (bone(0, "Torso"), bone(4, "Torso")) {
        // The breath is a turn after the aim's own: aimed × turn = breathing.
        let turn: Quat = aimed.rotation.inverse() * breathing.rotation;
        let angle = aimed.rotation.angle_between(breathing.rotation);
        story.breath = story.breath.max(angle);
        if angle > 0.01 {
            let (axis, _) = turn.to_axis_angle();
            let off = axis.abs().angle_between(Vec3::X);
            story.breath_off_axis = story.breath_off_axis.max(off);
        }
    }
}

fn hud(
    stats: Res<FrameStats>,
    copies: Query<(&Place, &AnimationLayers)>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let weight = |n: usize, slot: usize| {
        copies
            .iter()
            .find(|(copy, _)| copy.0 == n)
            .and_then(|(_, layers)| layers.get(slot))
            .map_or(0.0, |layer| layer.weight)
    };
    let lines = [
        format!("AIM LAYER {:.2}   X: AIM IN/OUT", weight(0, AIM)),
        format!("BREATH {:.2}   SQUARE: BREATHE", weight(4, BREATHE)),
    ];
    for (line, mut text) in lines.into_iter().zip(texts.iter_mut()) {
        text.text = line;
    }
}

fn checks(stats: Res<FrameStats>, story: Res<Story>, copies: Query<(&Place, &AnimationLayers)>) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let layers = |n: usize| copies.iter().find(|(copy, _)| copy.0 == n).map(|(_, l)| l);
    let aim = layers(0).and_then(|layers| layers.get(AIM));
    println!(
        "frame {}: {} frames compared; masked bones from the aim alone {:.6}, the others \
         from the walk alone {:.6}; weight 0 differed on {} frames; stride {:.3} rad; \
         breath {:.4} rad, {:.4} rad off the x axis; mask picked {} objects; layers taken \
         out (eased, at once, stopped, component removed) left {:?} behind over {:?} frames; \
         work {} us",
        stats.frame,
        story.frames,
        story.masked_off,
        story.unmasked_off,
        story.weight_zero_differs,
        story.stride,
        story.breath,
        story.breath_off_axis,
        aim.map_or(0, |layer| layer.mask_size()),
        story.left_behind,
        story.out_frames,
        stats.work_micros
    );
    t.check(
        "the mask from \"Torso\" picked the torso, the head and the four arm bones",
        aim.is_some_and(|layer| layer.mask_size() == MASKED.len()),
    );
    t.check(
        "the aim layer eased in and holds at weight 1",
        aim.is_some_and(|layer| layer.weight == 1.0 && !layer.fading()),
    );
    t.check(
        "the legs walk (more than 0.3 rad from rest)",
        story.stride > 0.3,
    );
    t.check(
        "bones under the mask follow the layer's animation (1e-4)",
        story.frames > 200 && story.masked_off <= 1e-4,
    );
    t.check(
        "bones outside the mask follow the base (1e-4)",
        story.frames > 200 && story.unmasked_off <= 1e-4,
    );
    t.check(
        "a layer at weight 0 leaves the base exactly as it is",
        story.weight_zero_differs == 0,
    );
    t.check(
        "the additive breath turns the torso up to 4 degrees, about its x axis only",
        story.breath > 0.05 && story.breath < 0.0705 && story.breath_off_axis < 0.01,
    );
    t.check(
        "a layer taken out leaves no pose behind: eased out, at once, or stopped (1e-6)",
        story.out_frames[..3].iter().all(|&frames| frames > 100)
            && story.left_behind[..3].iter().all(|&off| off <= 1e-6),
    );
    t.check(
        "removing the whole AnimationLayers component leaves no pose behind either (1e-6)",
        story.out_frames[3] > 100 && story.left_behind[3] <= 1e-6,
    );
    t.check("something was drawn", stats.triangles > 100);
    t.report(); // the test runner stops here; the copies are yours from now on
}
