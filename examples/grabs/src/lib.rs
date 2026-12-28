//! Grabs: which edges of a level from Blender can be grabbed, and the two custom
//! properties that change it. A small yard made by `make-assets.py` as Blender would
//! export it: `assets/levels/LVL_Grabs.glb` is what is drawn and
//! `assets/collision/COL_Grabs.glb` what is collided with. The asset converter finds the
//! grab points (ledges) in the `COL_` file when the game is built and writes them at its
//! end; the game reads them with [`Ledges::load`]. Nothing in the code says which edges:
//!
//! - **the usual rule**: `Block` is a box. Its top meets four walls below it, so its
//!   four top edges are grab points;
//! - **`NoGrab`**: `BlockNoGrab` is the same box, and its copy in the `COL_` collection
//!   has the custom property `NoGrab` ticked: none of its edges are grab points. It
//!   still collides. `BlockOff` has the tick box unticked, which is the same as not
//!   having it;
//! - **`Ledge`**: `Plank` is a single face in the air, with no wall below its edges:
//!   the usual rule finds nothing. `PlankLedge` is the same face with `Ledge` ticked:
//!   its four open edges are grab points;
//! - **both**: `PlankBoth` has `Ledge` and `NoGrab`; `NoGrab` wins.
//!
//! Every grab point the file holds is drawn as a yellow bar along its edge, with a short
//! tick pointing out of the wall. A figure stands in front of one object at a time and
//! asks what the game's ✕ button would ask ([`vault_check`]): the blocks are low enough
//! to vault onto, the planks are grabbed and hung from, and where there are no grab
//! points there is nothing to do. The figure is green when there is a move and grey when
//! there is none. On screen: the count of grab points in the file, the object and how
//! many metres of grab points it has, and the answer.
//!
//! The build prints the count for the `COL_` file:
//! `gltf2scene:   ledges: 16 pieces, 24.0 m in all, in 4x1 squares of 4 m (548 bytes)`.
//!
//! Left stick or d-pad, left and right: the figure steps to the next object. (Keyboard,
//! on the web and in the PC's window: A and D.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames the controller
//! is ignored and the figure goes along the row by itself, so that the automatic checks
//! see the same thing on every machine. In the PC's window and on the web page the
//! figure is the player's from the start; F1 (or "Play by itself" on the page) starts
//! the script. It passed on a console on 28 December 2026.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Climber, Color, Display, FrameStats, LedgeMove, Ledges, Mesh, Mesh3d,
    Meshes, Ps2Plugin, SceneId, Scenes, Text, View, vault_check,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(40, 60, 100);
/// The colour of a grab point's bar.
const MARK: Color = Color(255, 230, 40);
/// How thick a bar is, in metres.
const BAR: f32 = 0.14;
/// The figure when ✕ would do something, and when it would not.
const CAN: Color = Color(60, 220, 90);
const CANNOT: Color = Color(150, 150, 150);
/// The figure: the engine's usual character (1.8 m tall; vaults ledges 0.5 to 1.3 m
/// above its feet, grabs them up to 2.3 m).
const BODY: Climber = Climber {
    radius: 0.35,
    height: 1.8,
    reach: 0.5,
    vault_low: 0.5,
    vault_high: 1.3,
    grab_high: 2.3,
    hands_up: 2.0,
    over: 1.0,
};
/// How far in front of an object's front edge the figure stands.
const STAND: f32 = 0.6;

/// What an object is. The sizes are those of `make-assets.py` (its `BLOCK` and `PLANK`).
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// A box 2 m across and deep, 1.1 m high.
    Block,
    /// One face 2 m across and deep, 2 m up.
    Plank,
}

impl Shape {
    /// Half its size across and deep, and the height of its edges above its origin.
    fn size(self) -> (f32, f32) {
        match self {
            Shape::Block => (1.0, 1.1),
            Shape::Plank => (1.0, 2.0),
        }
    }
}

/// The objects of `LVL_Grabs`, left to right, by name. Their places are read from the
/// level; what each one's copy in `COL_Grabs` says is only in the file.
const OBJECTS: [(&str, Shape); 6] = [
    ("Block", Shape::Block),
    ("BlockNoGrab", Shape::Block),
    ("BlockOff", Shape::Block),
    ("PlankLedge", Shape::Plank),
    ("Plank", Shape::Plank),
    ("PlankBoth", Shape::Plank),
];
/// The pieces the converter wrote, as the build prints them (`ledges: 16 pieces`).
const PIECES: usize = 16;

/// The script stands this many frames in front of each object.
const STAY: u32 = 30;
/// Frame at which the automatic checks run; the script plays until then.
const CHECK_FRAME: u32 = 200;

/// The level and its grab points.
#[derive(Resource)]
struct Yard {
    level: SceneId,
    ledges: Ledges,
}

/// What ✕ would do in front of an object.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Answer {
    Nothing,
    /// Up onto it (true) or over it, and how high the edge is above the feet.
    Vault(bool, f32),
    /// Hang from it, and how high the edge is above the feet.
    Grab(f32),
}

/// What happened, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    /// The object the figure stands in front of.
    at: usize,
    /// The stick was to a side last frame (a step is taken once for each push).
    pushed: bool,
    /// The answer the figure got in front of each object, once it has stood there.
    answers: [Option<Answer>; 6],
}

/// The figure that asks.
#[derive(Component)]
struct Figure;

#[derive(Component)]
struct Hud(usize);

fn main() {
    println!("grabs");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (stand, hud).chain())
        .add_systems(First, checks)
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    // LVL_Grabs and, for its collision, COL_Grabs.
    let level = scenes
        .load_level("Grabs", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the yard: {error:?}"));
    scenes.spawn(level, &mut commands);
    // The grab points the converter wrote at the end of COL_Grabs: once, here.
    let ledges = Ledges::load("Grabs");
    println!(
        "{} ledge pieces, in lookup squares of {} m",
        ledges.len(),
        ledges.cell_size()
    );

    // A bar along every grab point, and a tick out of its wall. One cube, stretched.
    let cube = meshes.add(Mesh::cuboid(Vec3::ONE));
    for ledge in ledges.iter() {
        let middle = Vec3::from((ledge.start + ledge.end) * 0.5);
        let (along, out) = (Vec3::from(ledge.along()), Vec3::from(ledge.out));
        commands.spawn((
            Mesh3d::new(cube, MARK),
            Transform::from_translation(middle)
                .with_rotation(Quat::from_rotation_arc(Vec3::X, along))
                .with_scale(Vec3::new(ledge.length(), BAR, BAR)),
        ));
        commands.spawn((
            Mesh3d::new(cube, MARK),
            Transform::from_translation(middle + out * 0.2)
                .with_rotation(Quat::from_rotation_arc(Vec3::X, out))
                .with_scale(Vec3::new(0.4, BAR * 0.5, BAR * 0.5)),
        ));
    }
    commands.insert_resource(Yard { level, ledges });

    // The figure: a box as tall and wide as the character, its origin at its feet.
    let body = meshes.add(Mesh::cuboid(Vec3::new(
        BODY.radius * 2.0,
        BODY.height,
        BODY.radius * 2.0,
    )));
    commands
        .spawn((Figure, Transform::default()))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d::new(body, CANNOT),
                Transform::from_xyz(0.0, BODY.height * 0.5, 0.0),
            ));
        });
    commands.spawn((
        Camera3d {
            fov_degrees: 55.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_xyz(0.0, 8.0, 15.0).looking_at(Vec3::new(0.0, 0.6, 0.0), Vec3::Y),
    ));
    let top = display.screen.height as f32 / 2.0 - 24.0;
    for line in 0..3 {
        commands.spawn((
            Hud(line),
            Text::new("", 2, Color(255, 255, 255)),
            Transform::from_xyz(0.0, top - 20.0 * line as f32, 0.0),
        ));
    }
}

/// Where the object called `name` is in the level.
fn place(objects: &Query<(&Name, &GlobalTransform)>, name: &str) -> Option<Vec3> {
    objects
        .iter()
        .find(|(n, _)| n.as_str() == name)
        .map(|(_, at)| at.translation())
}

/// Where the figure's feet are in front of an object at `place`: on the ground, on the
/// camera's side of it.
fn feet(place: Vec3, shape: Shape) -> Vec3 {
    place + Vec3::Z * (shape.size().0 + STAND)
}

/// The grab points of the object at `place`, each with its length: those that lie
/// within its outline, seen from above.
fn of_object(ledges: &Ledges, place: Vec3, shape: Shape) -> impl Iterator<Item = (Vec3, f32)> {
    let reach = shape.size().0 + 0.05;
    ledges
        .iter()
        .filter(move |ledge| {
            [ledge.start, ledge.end]
                .iter()
                .all(|p| (p.x - place.x).abs() <= reach && (p.z - place.z).abs() <= reach)
        })
        .map(|ledge| (Vec3::from(ledge.out), ledge.length()))
}

/// What ✕ would do for a character standing in front of the object at `place`.
fn ask(scenes: &Scenes, yard: &Yard, place: Vec3, shape: Shape) -> Answer {
    let Some(collision) = scenes.collision(yard.level) else {
        return Answer::Nothing;
    };
    match vault_check(collision, &yard.ledges, feet(place, shape), -Vec3::Z, &BODY) {
        Some(LedgeMove::Vault(vault)) => Answer::Vault(vault.onto, vault.height),
        Some(LedgeMove::Grab(grab)) => Answer::Grab(grab.height),
        None => Answer::Nothing,
    }
}

/// The figure steps along the row (the script's turn, or the stick's), stands in front
/// of an object and asks.
#[allow(clippy::too_many_arguments)]
fn stand(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    yard: Option<Res<Yard>>,
    gamepads: Query<&Gamepad>,
    objects: Query<(&Name, &GlobalTransform)>,
    mut figures: Query<(&mut Transform, &Children), With<Figure>>,
    mut bodies: Query<&mut Mesh3d>,
    mut story: ResMut<Story>,
) {
    let Some(yard) = yard else { return };
    if bevy_ps2::self_play() && stats.frame < CHECK_FRAME {
        story.at = ((stats.frame / STAY) as usize).min(OBJECTS.len() - 1);
    } else if let Some(gamepad) = gamepads.iter().next() {
        let side = gamepad.left_stick().x;
        let step =
            |button, way: f32| gamepad.just_pressed(button) || (!story.pushed && side * way > 0.5);
        if step(GamepadButton::DPadRight, 1.0) {
            story.at = (story.at + 1).min(OBJECTS.len() - 1);
        } else if step(GamepadButton::DPadLeft, -1.0) {
            story.at = story.at.saturating_sub(1);
        }
        story.pushed = side.abs() > 0.5;
    }
    let (name, shape) = OBJECTS[story.at];
    let Some(place) = place(&objects, name) else {
        return;
    };
    let answer = ask(&scenes, &yard, place, shape);
    let at = story.at;
    story.answers[at] = Some(answer);
    for (mut figure, children) in &mut figures {
        figure.translation = feet(place, shape);
        for child in children.iter() {
            if let Ok(mut body) = bodies.get_mut(child) {
                body.color = if answer == Answer::Nothing {
                    CANNOT
                } else {
                    CAN
                };
            }
        }
    }
}

/// Three lines: the file's count, the object and its grab points, the answer.
fn hud(
    stats: Res<FrameStats>,
    yard: Option<Res<Yard>>,
    story: Res<Story>,
    objects: Query<(&Name, &GlobalTransform)>,
    mut texts: Query<(&Hud, &mut Text)>,
) {
    let Some(yard) = yard else { return };
    if stats.frame % 5 != 0 {
        return;
    }
    let (name, shape) = OBJECTS[story.at];
    let metres: f32 = place(&objects, name).map_or(0.0, |place| {
        of_object(&yard.ledges, place, shape)
            .map(|(_, length)| length)
            .sum()
    });
    for (line, mut text) in &mut texts {
        text.text = match line.0 {
            0 => format!("GRAB POINTS IN COL_GRABS: {} PIECES", yard.ledges.len()),
            1 => format!("{name}: {metres:.1} M OF GRAB POINTS"),
            _ => match story.answers[story.at] {
                Some(Answer::Vault(true, height)) => format!("X: VAULT ONTO IT, {height:.1} M UP"),
                Some(Answer::Vault(false, height)) => format!("X: VAULT OVER IT, {height:.1} M UP"),
                Some(Answer::Grab(height)) => format!("X: GRAB IT, {height:.1} M UP"),
                _ => "X: NOTHING TO GRAB".into(),
            },
        };
    }
}

/// Whether a pixel is the yellow of a bar, in light or in shade: its red and its green
/// are both well above its blue (the yard's own colours are grey, brown and green).
fn yellow(pixel: u32) -> bool {
    let (red, green, blue) = (pixel & 0xFF, pixel >> 8 & 0xFF, pixel >> 16 & 0xFF);
    red >= blue + 80 && green >= blue + 80
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    view: Res<View>,
    scenes: Res<Scenes>,
    yard: Option<Res<Yard>>,
    story: Res<Story>,
    objects: Query<(&Name, &GlobalTransform)>,
) {
    let Some(yard) = yard else { return };
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let ledges = &yard.ledges;
    let mut t = Checks::new();
    let places: Vec<Vec3> = OBJECTS
        .iter()
        .map(|(name, _)| place(&objects, name).unwrap_or(Vec3::splat(1000.0)))
        .collect();
    // For each object: the metres of grab points it has, and whether each of its four
    // sides has one along the middle of its edge, facing out of it.
    let metres = |i: usize| -> f32 {
        of_object(ledges, places[i], OBJECTS[i].1)
            .map(|(_, length)| length)
            .sum()
    };
    let sides = |i: usize| {
        let (half, height) = OBJECTS[i].1.size();
        [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z]
            .iter()
            .filter(|&&side| {
                let middle = places[i] + side * half + Vec3::Y * height;
                let mut near = ledges.near(middle, 0.05).peekable();
                near.peek().is_some() && near.all(|point| (point.normal - side).length() < 1e-4)
            })
            .count()
    };
    let all_round = |i: usize| sides(i) == 4 && (metres(i) - 8.0).abs() < 1e-3;
    let none = |i: usize| sides(i) == 0 && metres(i) == 0.0;
    let answers: Vec<Answer> = (0..OBJECTS.len())
        .map(|i| ask(&scenes, &yard, places[i], OBJECTS[i].1))
        .collect();

    // The picture: the pixel at the middle of each object's front edge, where a bar is
    // if the edge is a grab point. (The figure stands at the last object by now.)
    let snap = Snapshot::take(&display.screen);
    let half = view.half_size();
    let pixels: Vec<u32> = (0..OBJECTS.len())
        .map(|i| {
            let (reach, height) = OBJECTS[i].1.size();
            view.world_to_screen(places[i] + Vec3::Z * reach + Vec3::Y * height)
                .map(|at| Vec2::new(half.x + at.x, half.y - at.y))
                .filter(|at| {
                    at.x >= 0.0 && at.y >= 0.0 && at.x < half.x * 2.0 && at.y < half.y * 2.0
                })
                .map_or(0, |at| snap.pixel(at.x as u32, at.y as u32) & 0xFF_FFFF)
        })
        .collect();
    let mark = MARK.pixel() & 0xFF_FFFF;
    println!(
        "frame {}: {} ledge pieces, {:.1} m in all; metres {:?}; answers {answers:?}; \
         front edges {pixels:06x?} (a bar in full light is {mark:06x})",
        stats.frame,
        ledges.len(),
        ledges.iter().map(|ledge| ledge.length()).sum::<f32>(),
        (0..OBJECTS.len()).map(metres).collect::<Vec<_>>(),
    );

    t.check(
        "the level's collision file holds the grab points the build printed: 16 pieces",
        ledges.len() == PIECES && scenes.collision(yard.level).is_some(),
    );
    t.check(
        "an ordinary block has a grab point along each of its four top edges, facing out",
        all_round(0),
    );
    t.check("the same block with NoGrab has none", none(1));
    t.check(
        "with NoGrab unticked it has them all, as if the property were not there",
        all_round(2),
    );
    t.check(
        "a plank of one face with Ledge has its four open edges as grab points",
        all_round(3),
    );
    t.check("the same plank without Ledge has none", none(4));
    t.check("with both properties NoGrab wins: none", none(5));
    t.check(
        "nothing else has any: the ground, one face without Ledge, has no grab points",
        (ledges.iter().map(|ledge| ledge.length()).sum::<f32>() - 24.0).abs() < 1e-3,
    );
    // NoGrab takes the grab points away, not the collision.
    let top = |i: usize| {
        scenes
            .collision(yard.level)
            .and_then(|c| c.ground(places[i] + Vec3::Y * (OBJECTS[i].1.size().1 + 0.1), 0.2))
    };
    t.check(
        "the block with NoGrab and the plain plank still collide: they can be stood on",
        top(1).is_some_and(|y| (y - 1.1).abs() < 1e-3)
            && top(4).is_some_and(|y| (y - 2.0).abs() < 1e-3),
    );
    t.check(
        "in front of the ordinary block the vault check says: vault onto it, 1.1 m up",
        matches!(answers[0], Answer::Vault(true, h) if (h - 1.1).abs() < 1e-3)
            && answers[2] == answers[0],
    );
    t.check(
        "in front of the plank with Ledge it says: grab it, 2 m up",
        matches!(answers[3], Answer::Grab(h) if (h - 2.0).abs() < 1e-3),
    );
    t.check(
        "in front of the block with NoGrab, the plain plank and the one with both: nothing",
        [1, 4, 5].iter().all(|&i| answers[i] == Answer::Nothing),
    );
    t.check(
        "the figure got the same answers as it went along the row",
        (0..OBJECTS.len()).all(|i| story.answers[i] == Some(answers[i])),
    );
    t.check(
        "on screen a yellow bar lies on the front edge of each object that has grab points, and on no other",
        [0, 2, 3].iter().all(|&i| yellow(pixels[i]))
            && [1, 4].iter().all(|&i| !yellow(pixels[i])),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; the figure is yours from now on
}
