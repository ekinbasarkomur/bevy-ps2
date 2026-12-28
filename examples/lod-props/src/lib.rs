//! Level-of-detail settings as custom properties of one object: the same urn four
//! times, each made into something else by the converter because of the properties it
//! carries in Blender. See `docs/lod.md`; `examples/auto-lod` gives the same settings to
//! a whole game in its `assets/lod.toml`.
//!
//! ```text
//! make-assets.py  makes assets/props/PROP_Urns.glb: four urns of 4,032 triangles
//!                 with one 512x512 texture, as Blender would export them
//! assets/   lod.toml             the game's settings: every model cut to 600
//!                                triangles (`LodTopTriangles`), with one coarser
//!                                version (`LodLevels` = 1)
//!           props/PROP_Urns.glb  `UrnTop`     LodTopTriangles = 1500, LodTopTexture = 64,
//!                                             LodLevels = 0
//!                                `UrnLevels`  LodLevels = 2, LodTextures = [64, 16],
//!                                             LodColours = [32, 4]
//!                                `UrnPlain`   no properties
//!                                `UrnKept`    NoAutoLod = on
//! src/      this file
//! ```
//!
//! What the build makes of them (`tools/gltf2scene.py` with `tools/lod.py`, printed by
//! the build). A property of the object wins over `lod.toml`, which wins over the
//! engine's defaults:
//!
//! - `UrnTop`: 1,500 triangles (its own count, not the file's 600), its texture 64x64
//!   instead of the converter's largest, 256x256, and no coarser version (its own
//!   `LodLevels` = 0, not the file's 1);
//! - `UrnLevels`: 600 triangles (the file's), then `UrnLevels_LOD1` and `UrnLevels_LOD2`
//!   of a quarter and a sixteenth of that, from 15 and 30 m (the engine's defaults),
//!   with textures of 64x64 in at most 32 colours and 16x16 in at most 4;
//! - `UrnPlain`: what the file says and nothing else: 600 triangles and `UrnPlain_LOD1`
//!   of 150 with a texture half the size, 128x128;
//! - `UrnKept`: untouched. All 4,032 triangles and no coarser version, though the file
//!   would have cut it exactly as it cut `UrnPlain`. (Its texture is 256x256: that is
//!   the converter's largest texture for anything, not a level-of-detail setting.)
//!
//! These settings are for the converter: none of them is in the game's scene file, so
//! the game cannot ask an object for its `LodTopTriangles`. What the game can read is
//! what was made, and [`read`] does: each version's triangles (its mesh), the size of
//! its texture ([`Display::texture_size`]) and the distance it is shown from (the
//! `LodDistance` property the converter gives each `_LOD` object). How many colours a
//! texture has cannot be asked of the engine, so the checks count them on screen: each
//! version's texture is drawn as a square at the bottom, and the pixels are read back.
//!
//! On screen: the four urns in a row, `UrnTop` on the left, then `UrnLevels`, `UrnPlain`
//! and `UrnKept`. Under them, for every version the converter made (TOP, LEVELS,
//! LEVELS 1 for `UrnLevels_LOD1`, ...): its triangles, its texture's size, from how far
//! it is shown, and the texture itself. (The engine's [`Lod`] swaps the texture together
//! with the mesh, but only far away, where nobody can judge it: the squares show each
//! texture from near.) The urns slide away to 44 m and back; the line at the
//! top says how far they are and which version of `UrnLevels` and `UrnPlain` is drawn
//! (0 is the top version).
//!
//! Nothing to steer. Everything plays by itself; in the tests the checks come once the
//! urns are back; in the PC's window and on the web page they go on sliding. This
//! example passed on a console on 28 December 2026.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Camera3d, ClearColor, Clock, Color, Display, DisplaySettings, FrameStats, Lod, Mesh, Mesh3d,
    Meshes, Ps2Plugin, SceneId, Scenes, Sprite, Text, TextureId, lods_from_names,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(120, 150, 190);
const GROUND: Color = Color(70, 96, 60);
/// The camera, and the point it looks at.
const EYE: Vec3 = Vec3::new(0.0, 0.8, 3.6);
const LOOK: Vec3 = Vec3::new(0.0, 0.2, -10.0);
/// How far the urns slide away (metres), and in how many frames each way.
const REACH: f32 = 40.0;
const SLIDE_FRAMES: u32 = 300;
/// The frame of the checks: once they are back.
const CHECK_FRAME: u32 = 2 * SLIDE_FRAMES + 20;

/// The urns, as `make-assets.py` names them, from left to right.
const URNS: [&str; 4] = ["UrnTop", "UrnLevels", "UrnPlain", "UrnKept"];
/// The triangles of the urn as the script makes it.
const SOURCE: u32 = 4032;
/// What the properties and `assets/lod.toml` ask for, for the checks: each version's
/// triangle target, texture side and distance. Change a property in `make-assets.py`
/// and the matching check fails until this says the same.
const TOP: [(u32, u32, f32); 1] = [(1500, 64, 0.0)];
const LEVELS: [(u32, u32, f32); 3] = [(600, 256, 0.0), (150, 64, 15.0), (38, 16, 30.0)];
const PLAIN: [(u32, u32, f32); 2] = [(600, 256, 0.0), (150, 128, 15.0)];
const KEPT: [(u32, u32, f32); 1] = [(SOURCE, 256, 0.0)];
/// `LodColours` of `UrnLevels`: the most colours its two coarser versions' textures keep.
const COLOURS: [usize; 2] = [32, 4];
/// The settings' names: none may reach the game.
const SETTINGS: [&str; 8] = [
    "LodTopTriangles",
    "LodTopTexture",
    "LodLevels",
    "LodTriangles",
    "LodTextures",
    "LodColours",
    "LodDistances",
    "NoAutoLod",
];

/// One version of an urn, as the converter made it and the game loaded it.
#[derive(Clone, Copy, Debug)]
struct Version {
    /// Which of [`URNS`], and which version of it (0: the object itself, 1: `_LOD1`, ...).
    urn: usize,
    level: usize,
    triangles: u32,
    /// Its texture's width and height.
    texture: (u32, u32),
    /// From how far it is shown: its `LodDistance` (0 for the object itself).
    from: f32,
    /// The middle of its square on screen, and half the square's side.
    square: (i32, i32, i32),
}

/// What the loaded prop holds.
#[derive(Resource, Default)]
struct Made {
    versions: Vec<Version>,
    /// How many objects the file has.
    objects: usize,
    /// Whether any object carries one of [`SETTINGS`] among its properties.
    settings_in_game: bool,
}

impl Made {
    /// The versions of one urn as (triangles, texture side, distance).
    fn of(&self, urn: usize) -> Vec<(u32, u32, f32)> {
        self.versions
            .iter()
            .filter(|version| version.urn == urn)
            .map(|v| (v.triangles, v.texture.0.max(v.texture.1), v.from))
            .collect()
    }
}

/// The root the prop was spawned under: it is what slides.
#[derive(Component)]
struct Slider;

#[derive(Component)]
struct Hud;

/// What each frame showed: for `UrnLevels` and `UrnPlain`, (distance, version).
#[derive(Resource, Default)]
struct Seen {
    levels: Vec<(f32, usize)>,
    plain: Vec<(f32, usize)>,
    /// Triangles drawn up close (the first frame noted) and at the far end.
    near: u32,
    far: u32,
}

fn main() {
    println!("lod-props");
    App::new()
        // The frame clock: the slide is the same frame by frame on every machine.
        .insert_resource(DisplaySettings {
            clock: Clock::Frame,
            ..Default::default()
        })
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Seen>()
        .init_resource::<Made>()
        .add_systems(Startup, setup)
        // Every scene spawned gets its `Lod`s from the names of its objects.
        .add_systems(Update, (slide, lods_from_names, hud))
        .add_systems(First, (note, checks).chain())
        .run();
}

/// Reads what the converter made of each urn from the loaded scene, without spawning
/// it: the object itself and every `<name>_LOD<k>` after it.
fn read(scenes: &Scenes, scene: SceneId, display: &Display, meshes: &Meshes) -> Made {
    let mut made = Made {
        objects: scenes.object_count(scene),
        ..Default::default()
    };
    for (name, _, properties) in scenes.objects(scene) {
        made.settings_in_game |= SETTINGS.iter().any(|setting| properties.has(setting));
        // `UrnLevels_LOD2` is version 2 of `UrnLevels`.
        let (base, level) = match name.rsplit_once("_LOD") {
            Some((base, level)) => (base, level.parse().unwrap_or(0)),
            None => (name, 0),
        };
        let (Some(urn), Some(part)) = (
            URNS.iter().position(|&urn| urn == base),
            scenes.mesh_named(scene, name),
        ) else {
            continue;
        };
        made.versions.push(Version {
            urn,
            level,
            triangles: meshes.get(part.mesh).map_or(0, Mesh::triangle_count) as u32,
            texture: part.texture.map_or((0, 0), |t| display.texture_size(t)),
            from: properties.number("LodDistance").unwrap_or(0.0),
            square: (0, 0, 0),
        });
    }
    made.versions.sort_by_key(|v| (v.urn, v.level));
    made
}

fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut made: ResMut<Made>,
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
    let scene = scenes.load_prop("Urns", &mut display, &mut meshes).unwrap();
    *made = read(&scenes, scene, &display, &meshes);
    let root = commands.spawn((Slider, Transform::IDENTITY)).id();
    scenes.spawn_under(scene, root, &mut commands);

    // Under the urns: one column per version, with its numbers and its texture.
    let count = made.versions.len().max(1) as i32;
    // Each column is a whole number of the font's 8-pixel characters wide.
    let letters = (624 / count / 8).clamp(4, 11);
    let (pitch, side) = (letters * 8, (letters * 8 - 8).min(80));
    let bottom = -(display.screen.height as i32) / 2;
    let mut lines = [const { String::new() }; 4];
    let textures: Vec<Option<TextureId>> = made
        .versions
        .iter()
        .map(|v| {
            let object = if v.level == 0 {
                String::from(URNS[v.urn])
            } else {
                format!("{}_LOD{}", URNS[v.urn], v.level)
            };
            scenes.mesh_named(scene, &object).and_then(|m| m.texture)
        })
        .collect();
    let width = letters as usize;
    for (i, version) in made.versions.iter_mut().enumerate() {
        let short = URNS[version.urn][3..].to_uppercase();
        let fields = [
            if version.level == 0 {
                short
            } else {
                format!("{short} {}", version.level)
            },
            format!("{} TRI", version.triangles),
            format!("{}X{}", version.texture.0, version.texture.1),
            if version.level == 0 {
                String::from("UP CLOSE")
            } else {
                format!("FROM {} M", version.from)
            },
        ];
        for (line, field) in lines.iter_mut().zip(fields) {
            line.push_str(&format!("{field:^width$.width$}"));
        }
        let x = (2 * i as i32 - (count - 1)) * pitch / 2;
        let y = bottom + 12 + side / 2;
        version.square = (x, y, side / 2);
        if let Some(texture) = textures[i] {
            commands.spawn((
                Sprite::new(texture, Vec2::splat(side as f32)),
                Transform::from_xyz(x as f32, y as f32, 1.0),
            ));
        }
    }
    for (row, line) in lines.into_iter().enumerate() {
        commands.spawn((
            Text::new(line, 1, Color(255, 255, 255)),
            Transform::from_xyz(0.0, (bottom + side + 58 - 11 * row as i32) as f32, 2.0),
        ));
    }
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 2.0),
    ));
}

/// How far out the urns are at a frame: out to `REACH` and back, at an even pace, and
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

/// The `Lod` of the object called `name`, and how far it is from the camera.
fn version_of(lods: &Query<(&Name, &Lod, &GlobalTransform)>, name: &str) -> Option<(usize, f32)> {
    lods.iter()
        .find(|(n, ..)| n.as_str() == name)
        .map(|(_, lod, at)| (lod.level(), (at.translation() - EYE).length()))
}

fn hud(
    stats: Res<FrameStats>,
    lods: Query<(&Name, &Lod, &GlobalTransform)>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 5 != 0 {
        return;
    }
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let show = |name: &str| version_of(&lods, name).map_or(0, |(level, _)| level);
    text.text = format!(
        "{:.0} M   LEVELS {}   PLAIN {}",
        out_at(stats.frame) + EYE.z,
        show("UrnLevels"),
        show("UrnPlain")
    );
}

/// Notes what the frame before showed.
fn note(
    stats: Res<FrameStats>,
    mut seen: ResMut<Seen>,
    lods: Query<(&Name, &Lod, &GlobalTransform)>,
) {
    if stats.frame < 2 || stats.frame > CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    if let Some((level, distance)) = version_of(&lods, "UrnLevels") {
        seen.levels.push((distance, level));
    }
    if let Some((level, distance)) = version_of(&lods, "UrnPlain") {
        seen.plain.push((distance, level));
    }
    if seen.near == 0 {
        seen.near = stats.triangles;
    }
    if stats.frame == SLIDE_FRAMES {
        seen.far = stats.triangles;
    }
}

/// Whether each version was shown only where its distances say (10% past a distance
/// going away, 10% inside it coming back: `Lod::hysteresis`).
fn followed(seen: &[(f32, usize)], wanted: &[(u32, u32, f32)]) -> bool {
    seen.len() > 500
        && seen.iter().all(|&(distance, level)| {
            let count = |by: f32| {
                let starts = wanted.iter().skip(1);
                starts.filter(|rung| distance >= rung.2 * by).count()
            };
            (count(1.1)..=count(0.9)).contains(&level)
        })
}

fn switches(seen: &[(f32, usize)]) -> Vec<(usize, usize)> {
    seen.windows(2)
        .filter(|pair| pair[0].1 != pair[1].1)
        .map(|pair| (pair[0].1, pair[1].1))
        .collect()
}

/// How many different colours the picture shows inside a square (a few pixels in from
/// its edge).
fn colours_in(snap: &Snapshot, half_height: i32, (x, y, half): (i32, i32, i32)) -> usize {
    let mut found: Vec<u32> = Vec::new();
    for row in (half_height - y - half + 3)..(half_height - y + half - 3) {
        for column in (320 + x - half + 3)..(320 + x + half - 3) {
            let colour = snap.pixel(column as u32, row as u32) & 0x00FF_FFFF;
            if let Err(place) = found.binary_search(&colour) {
                found.insert(place, colour);
            }
        }
    }
    found.len()
}

fn checks(
    stats: Res<FrameStats>,
    seen: Res<Seen>,
    made: Res<Made>,
    display: Res<Display>,
    lods: Query<(&Name, &Lod, &GlobalTransform)>,
    drawn: Query<&Name, With<Mesh3d>>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let [top, levels, plain, kept] = [0, 1, 2, 3].map(|urn| made.of(urn));
    let snap = Snapshot::take(&display.screen);
    let half_height = display.screen.height as i32 / 2;
    let colours: Vec<usize> = made
        .versions
        .iter()
        .filter(|version| version.urn == 1)
        .map(|version| colours_in(&snap, half_height, version.square))
        .collect();
    println!("UrnTop {top:?}; UrnLevels {levels:?}; UrnPlain {plain:?}; UrnKept {kept:?}");
    println!(
        "colours on screen of UrnLevels' textures {:?}; switches: UrnLevels {:?}, UrnPlain {:?}; triangles drawn near {} far {}",
        colours,
        switches(&seen.levels),
        switches(&seen.plain),
        seen.near,
        seen.far
    );
    // Triangles: at the target or up to a tenth off it (the simplifier stops where one
    // more step would tear a seam; the build warns past a tenth). Distance: exactly.
    let triangles = |got: &[(u32, u32, f32)], wanted: &[(u32, u32, f32)]| {
        got.len() == wanted.len()
            && got.iter().zip(wanted).all(|(got, wanted)| {
                (got.0 as f32 - wanted.0 as f32).abs() <= wanted.0 as f32 * 0.1 && got.2 == wanted.2
            })
    };
    // The same, and each texture's side exactly.
    let matches = |got: &[(u32, u32, f32)], wanted: &[(u32, u32, f32)]| {
        triangles(got, wanted)
            && got
                .iter()
                .zip(wanted)
                .all(|(got, wanted)| got.1 == wanted.1)
    };
    t.check(
        "the prop has seven objects: four urns and the three versions the converter added",
        made.objects == 7 && made.versions.len() == 7,
    );
    t.check(
        "LodTopTriangles: UrnTop has 1,500 triangles, not the 600 of lod.toml, and no coarser version",
        matches(&top, &TOP) && top[0].0 > 1400,
    );
    t.check(
        "LodTopTexture: UrnTop's texture is 64x64, the others' top versions' 256x256",
        top.first().is_some_and(|v| v.1 == TOP[0].1)
            && [&levels, &plain, &kept]
                .iter()
                .all(|urn| urn.first().is_some_and(|v| v.1 == 256)),
    );
    t.check(
        "LodLevels: UrnLevels has two coarser versions, a quarter and a sixteenth of its 600 triangles, from 15 and 30 m",
        triangles(&levels, &LEVELS),
    );
    t.check(
        "LodTextures: the textures of UrnLevels' versions are 256, 64 and 16 a side",
        levels.iter().map(|v| v.1).collect::<Vec<u32>>()
            == LEVELS.iter().map(|v| v.1).collect::<Vec<u32>>(),
    );
    t.check(
        "LodColours: on screen UrnLevels' textures show over 32 colours, then at most 32, then at most 4",
        colours.len() == 3
            && colours[0] > COLOURS[0]
            && (COLOURS[1] + 1..=COLOURS[0]).contains(&colours[1])
            && (2..=COLOURS[1]).contains(&colours[2]),
    );
    t.check(
        "with no properties, UrnPlain is what lod.toml says: 600 triangles and one version of 150 with a 128x128 texture",
        matches(&plain, &PLAIN),
    );
    t.check(
        "NoAutoLod: UrnKept keeps all 4,032 triangles and gets no coarser version, though lod.toml cut its twin",
        kept == KEPT && plain.first().is_some_and(|v| v.0 < SOURCE / 4),
    );
    t.check(
        "none of the settings is among an object's properties in the game",
        !made.settings_in_game,
    );
    t.check(
        "UrnLevels goes through its three versions by distance, each way once",
        followed(&seen.levels, &LEVELS)
            && switches(&seen.levels) == [(0, 1), (1, 2), (2, 1), (1, 0)],
    );
    t.check(
        "UrnPlain changes to its one coarser version and back; UrnTop and UrnKept have no Lod",
        followed(&seen.plain, &PLAIN)
            && switches(&seen.plain) == [(0, 1), (1, 0)]
            && version_of(&lods, "UrnTop").is_none()
            && version_of(&lods, "UrnKept").is_none(),
    );
    t.check(
        "no _LOD object is drawn by itself, and fewer triangles are drawn far away",
        !drawn.iter().any(|name| name.as_str().contains("_LOD")) && seen.far < seen.near,
    );
    t.report();
}
