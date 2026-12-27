//! Automatic levels of detail: a high-detail model, far over what a PS2 should draw of
//! one thing, made ready for the console by the converter, with no version made by hand
//! but one. See `docs/lod.md`.
//!
//! ```text
//! make-assets.py  makes assets/props/PROP_Statue.glb: the source
//! assets/   lod.toml               the game's settings for the converter: top version
//!                                  2,000 triangles and 256x256; three coarser versions
//!                                  of a quarter, a twelfth and a fiftieth of that,
//!                                  textures 128, 64 and 32 a side, from 8, 16 and 30 m
//!           props/PROP_Statue.glb  `Statue` (20,160 triangles, a 512x512 texture);
//!                                  `Column` (3,840 triangles) with settings of its own
//!                                  as custom properties, and `Column_LOD1` made by hand
//! src/      this file
//! ```
//!
//! What the build makes of it (`tools/gltf2scene.py` with `tools/lod.py`, printed by
//! the build): `Statue` with 2,000 triangles and its texture at 256x256, and
//! `Statue_LOD1` (500, 128x128), `Statue_LOD2` (160, 64x64) and `Statue_LOD3` (40, 32x32),
//! each with its `LodDistance`; `Column` and `Column_LOD1` as they are (made by hand
//! wins), and `Column_LOD2` (38 triangles) after them. These are the same objects a
//! person would make in Blender, so the engine needs nothing new: [`lods_from_names`]
//! gives each object its [`Lod`].
//!
//! On screen, the statue and the column slide away from the camera to 45 m and back,
//! changing to their coarser versions on the way. The numbers at the top say which
//! version of the statue is drawn, its triangles and its distance. In the tests, the
//! checks come once it is back; in the PC's window and on the web page it goes on
//! sliding. Nothing here reads the controller.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_ps2::{
    Camera3d, ClearColor, Clock, Color, Display, DisplaySettings, FrameStats, Lod, Mesh, Mesh3d,
    Meshes, Ps2Plugin, Scenes, Text, lods_from_names,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(120, 150, 190);
const GROUND: Color = Color(70, 96, 60);
/// The camera, and the point it looks at.
const EYE: Vec3 = Vec3::new(0.0, 1.6, 5.0);
const LOOK: Vec3 = Vec3::new(0.8, 1.0, -10.0);
/// How far the model slides away (metres), and in how many frames each way.
const REACH: f32 = 40.0;
const SLIDE_FRAMES: u32 = 300;
/// The frame of the checks: once it is back.
const CHECK_FRAME: u32 = 2 * SLIDE_FRAMES + 20;

/// What `assets/lod.toml` and the column's custom properties ask for: each version's
/// triangle target and distance.
const STATUE: [(u32, f32); 4] = [(2000, 0.0), (500, 8.0), (160, 16.0), (40, 30.0)];
/// The column's top version and `_LOD1` are made by hand (3,840 and 128 triangles); its
/// `_LOD2` is a hundredth of the top version.
const COLUMN: [(u32, f32); 3] = [(3840, 0.0), (128, 10.0), (38, 20.0)];

/// The root the model was spawned under: it is what slides.
#[derive(Component)]
struct Slider;

#[derive(Component)]
struct Hud;

/// What each frame showed: for the statue and the column, (distance, version).
#[derive(Resource, Default)]
struct Seen {
    frame: u32,
    statue: Vec<(f32, usize)>,
    column: Vec<(f32, usize)>,
    /// Triangles drawn with the statue at each of its versions (the first frame seen).
    triangles_at: [u32; 4],
    shown: usize,
    /// The texture the statue was drawn with at each of its versions.
    textures: [Option<Option<bevy_ps2::TextureId>>; 4],
}

fn main() {
    println!("auto-lod");
    App::new()
        // The frame clock: the slide is the same frame by frame on every machine.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Seen>()
        .add_systems(Startup, setup)
        // Every scene spawned gets its `Lod`s from the names of its objects.
        .add_systems(Update, (slide, lods_from_names, hud))
        .add_systems(First, (note, checks).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
) {
    commands.spawn((
        Camera3d {
            near: 0.5,
            far: 90.0,
            ..Default::default()
        },
        Transform::from_translation(EYE).looking_at(LOOK, Vec3::Y),
    ));
    let ground = meshes.add(Mesh::cuboid(Vec3::new(20.0, 0.2, 80.0)));
    commands.spawn((
        Mesh3d {
            unlit: true,
            ..Mesh3d::new(ground, GROUND)
        },
        Transform::from_xyz(0.0, -0.1, -30.0),
    ));
    let model = scenes
        .spawn_prop(
            "Statue",
            Transform::IDENTITY,
            &mut commands,
            &mut display,
            &mut meshes,
        )
        .unwrap();
    commands.entity(model).insert(Slider);
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// How far out the model is at a frame: out to `REACH` and back, at an even pace, and
/// again (the tests stop after the first time).
fn out_at(frame: u32) -> f32 {
    let part = (frame % (2 * SLIDE_FRAMES)) as f32 / SLIDE_FRAMES as f32;
    REACH * (1.0 - (part - 1.0).abs())
}

fn slide(stats: Res<FrameStats>, mut sliders: Query<&mut Transform, With<Slider>>) {
    if let Ok(mut place) = sliders.single_mut() {
        place.translation = Vec3::new(0.0, 0.0, -out_at(stats.frame));
    }
}

/// The version of each object with a `Lod`, by its name.
fn versions<'a>(
    lods: &'a Query<(&Name, &Lod, &Mesh3d, &GlobalTransform)>,
    name: &'a str,
) -> Option<(&'a Lod, f32)> {
    let eye = EYE;
    lods.iter()
        .find(|(n, ..)| n.as_str() == name)
        .map(|(_, lod, _, at)| (lod, (at.translation() - eye).length()))
}

fn hud(
    stats: Res<FrameStats>,
    meshes: Res<Meshes>,
    lods: Query<(&Name, &Lod, &Mesh3d, &GlobalTransform)>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let (Ok(mut text), Some((lod, distance))) = (texts.single_mut(), versions(&lods, "Statue"))
    else {
        return;
    };
    let level = lod.level();
    let triangles = meshes
        .get(lod.levels()[level].0)
        .map_or(0, |mesh| mesh.triangle_count());
    text.text = format!("STATUE VERSION {level}  {triangles} TRIANGLES  {distance:.0} M");
}

/// Notes what the frame before showed.
fn note(
    stats: Res<FrameStats>,
    mut seen: ResMut<Seen>,
    lods: Query<(&Name, &Lod, &Mesh3d, &GlobalTransform)>,
) {
    if stats.frame < 2 || stats.frame > CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    seen.frame = stats.frame;
    if let Some((lod, distance)) = versions(&lods, "Statue") {
        seen.statue.push((distance, lod.level()));
        let level = lod.level();
        let texture = lods
            .iter()
            .find(|(n, ..)| n.as_str() == "Statue")
            .map(|(_, _, part, _)| part.texture);
        if let Some(slot) = seen.textures.get_mut(level) {
            slot.get_or_insert(texture.flatten());
        }
        if seen.shown & 1 << level == 0 {
            seen.shown |= 1 << level;
            seen.triangles_at[level] = stats.triangles;
        }
    }
    if let Some((lod, distance)) = versions(&lods, "Column") {
        seen.column.push((distance, lod.level()));
    }
}

/// Whether each version was shown only where its distances say (10% past a distance
/// going away, 10% inside it coming back: `Lod::hysteresis`).
fn followed(seen: &[(f32, usize)], starts: &[f32]) -> bool {
    seen.iter().all(|&(distance, level)| {
        let inside = starts
            .iter()
            .skip(1)
            .filter(|&&from| distance >= from * 1.1)
            .count();
        let beyond = starts
            .iter()
            .skip(1)
            .filter(|&&from| distance >= from * 0.9)
            .count();
        (inside..=beyond).contains(&level)
    })
}

fn switches(seen: &[(f32, usize)]) -> Vec<(usize, usize)> {
    seen.windows(2)
        .filter(|pair| pair[0].1 != pair[1].1)
        .map(|pair| (pair[0].1, pair[1].1))
        .collect()
}

fn checks(
    stats: Res<FrameStats>,
    seen: Res<Seen>,
    meshes: Res<Meshes>,
    lods: Query<(&Name, &Lod, &Mesh3d, &GlobalTransform)>,
    drawn: Query<&Name, With<Mesh3d>>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let ladder = |name: &str| -> Vec<(u32, f32)> {
        versions(&lods, name).map_or(Vec::new(), |(lod, _)| {
            lod.levels()
                .iter()
                .map(|&(mesh, from)| {
                    let count = meshes.get(mesh).map_or(0, |mesh| mesh.triangle_count());
                    (count as u32, from)
                })
                .collect()
        })
    };
    let (statue, column) = (ladder("Statue"), ladder("Column"));
    println!(
        "statue: versions {:?}, switches {:?}, triangles drawn at each {:?}; column: versions {:?}, switches {:?}",
        statue,
        switches(&seen.statue),
        seen.triangles_at,
        column,
        switches(&seen.column)
    );
    // Within a tenth of each target, as the converter promises (it warns past that).
    let within = |got: &[(u32, f32)], wanted: &[(u32, f32)]| {
        got.len() == wanted.len()
            && got.iter().zip(wanted).all(|(&(count, from), &(goal, at))| {
                count > 0 && count as f32 <= goal as f32 * 1.1 + 2.0 && from == at
            })
            && got.windows(2).all(|pair| pair[1].0 < pair[0].0)
    };
    t.check(
        "the statue has a top version and three automatic ones, at their targets and distances",
        within(&statue, &STATUE),
    );
    t.check(
        "the column keeps its versions made by hand and gets one automatic version",
        column.first().is_some_and(|top| top.0 == COLUMN[0].0)
            && column.get(1).is_some_and(|hand| hand.0 == COLUMN[1].0)
            && within(&column, &COLUMN),
    );
    t.check(
        "no _LOD object is drawn by itself",
        !drawn.iter().any(|name| name.as_str().contains("_LOD")),
    );
    let starts = |ladder: &[(u32, f32)]| ladder.iter().map(|level| level.1).collect::<Vec<f32>>();
    t.check(
        "the statue's version follows its distance",
        seen.statue.len() > 500 && followed(&seen.statue, &starts(&STATUE)),
    );
    t.check(
        "the statue went through every version, each way once",
        switches(&seen.statue) == [(0, 1), (1, 2), (2, 3), (3, 2), (2, 1), (1, 0)],
    );
    t.check(
        "the column's version follows its distance, each way once",
        followed(&seen.column, &starts(&COLUMN))
            && switches(&seen.column) == [(0, 1), (1, 2), (2, 1), (1, 0)],
    );
    // Each version has its own smaller texture (lod.toml: 128, 64, 32), drawn with it.
    let textures = seen.textures;
    t.check(
        "each version is drawn with its own texture",
        textures.iter().all(|t| matches!(t, Some(Some(_))))
            && (0..4).all(|a| (a + 1..4).all(|b| textures[a] != textures[b])),
    );
    let at = seen.triangles_at;
    t.check(
        "fewer triangles are drawn the farther it is",
        seen.shown == 0b1111 && at[0] > at[1] && at[1] > at[2] && at[2] > at[3],
    );
    t.check(
        "it is back up close at the end",
        seen.statue.last().is_some_and(|&(_, level)| level == 0),
    );
    t.report();
}
