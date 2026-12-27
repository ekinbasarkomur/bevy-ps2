//! Two levels, switched back and forth behind a loading screen.
//!
//! The example to read for a game with more than one level:
//!
//! - **What stays** is loaded first, in [`setup`]: here a character. Everything loaded
//!   after the first [`Levels::switch_to`] belongs to a level and goes with it. The
//!   character's entity is found by its marker, [`Player`].
//! - **Switching** is one call, `levels.switch_to("Pond")`. The level in play is
//!   despawned and unloaded; memory and video memory come back.
//! - **The loading screen** is ordinary text and two quads. The next level arrives a
//!   part each frame, so the bar moves; [`Levels::progress`] says how far it is.
//! - **Which screen is up** is a Bevy state ([`Game`]). What belongs to a state carries
//!   `DespawnOnExit(that state)`: the loading screen, and the line of text over a level.
//! - **Markers and templates**: when a level has arrived, [`arrive`] puts the character
//!   on its spawn point and one copy of a prop at every object whose name starts with
//!   the level's marker name (`Scenes::markers`, `Scenes::spawn_prop`). The copies share
//!   one set of meshes, and are children of the level's root, so they leave with it.
//!
//! This example switches by calling [`Levels`] and asking it every frame how far it is:
//! it is the example of those calls (steps 2 to 6 of `docs/levels.md`), and stays that
//! way on purpose. The same by components and messages (`LevelExit`, `Traveller`,
//! `PlaceAtSpawn`, `LevelLoaded`) is `examples/doors`.
//!
//! The levels and props are the ones of `examples/scene` and `examples/hopper`.
//!
//! ✕: the other level. (Keyboard, on the web and in the PC's window: Space.)
//!
//! Before the first frame, [`setup`] loads and unloads a level five times by hand and
//! notes the memory in use. Then, for twelve visits, a script switches by itself, and
//! the automatic checks compare the memory in use each time round; after that the
//! button is yours. In the PC's window and on the web page there is no script: the
//! button is yours from the first level, and the checks do not run. F1 (or "Play by
//! itself" on the page) starts the game again with the script.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    AnimationPlayer, ClearColor, Color, Display, FrameStats, Levels, Mesh, Mesh3d, MeshId, Meshes,
    Ps2Plugin, Quad, SceneId, Scenes, Sprite, Text, TextureId,
};
use bevy_state::prelude::*;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 200, 235);
const PAPER: Color = Color(24, 26, 48);
const BRIGHT: Color = Color(255, 232, 150);

/// A level, the prop the game puts into it, and the start of the names of the objects
/// that say where.
struct Place {
    level: &'static str,
    template: &'static str,
    markers: &'static str,
}

const PLACES: [Place; 2] = [
    // A gem over each of the hamlet's two lanterns.
    Place {
        level: "Hamlet",
        template: "Gem",
        markers: "Lantern.",
    },
    // A lantern on each of the pond's four stepping stones.
    Place {
        level: "Pond",
        template: "Lantern",
        markers: "Stone.",
    },
];

/// Frames the script stays in a level, and the frame of a stay at which it measures.
const STAY: u32 = 40;
const MEASURE: u32 = 30;
/// Visits the script makes: hamlet, pond, hamlet, ... six rounds.
const VISITS: usize = 12;
/// The first two rounds (four visits) let Bevy's and the renderer's own lists grow to
/// the size they keep: the table of entities, the list of what to draw. The third round
/// is the reference, and the three rounds after it must match it to the byte.
const SETTLED: usize = 4;
/// Where the picture of a texture of the first level is shown: left of the top middle.
const GHOST_AT: Vec2 = Vec2::new(-120.0, 190.0);

/// Loading or playing.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Game {
    #[default]
    Loading,
    Playing,
}

/// What was loaded before the first level, and stays.
#[derive(Resource)]
struct Kept {
    walker: SceneId,
}

/// The character: it stays for the whole game, and is found by this marker (no
/// resource keeps its entity).
#[derive(Component)]
struct Player;

/// The bar of the loading screen.
#[derive(Component)]
struct Bar;

/// The line of text over a level.
#[derive(Component)]
struct Caption;

/// What one visit to a level measured.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Figures {
    heap: usize,
    video_kb: u32,
    entities: usize,
    meshes: usize,
    scenes: usize,
}

/// Ids of things that were unloaded, deliberately kept.
#[derive(Clone, Copy)]
struct Stale {
    scene: SceneId,
    mesh: MeshId,
    texture: TextureId,
}

/// Bytes of memory in use and kilobytes of video memory free.
type Memory = (usize, u32);

/// How the tour is going: what the checks look at.
#[derive(Resource, Default)]
struct Tour {
    /// Visits begun so far (the one in play is `visit - 1`).
    visit: usize,
    frames_here: u32,
    figures: Vec<Figures>,
    /// Frames the loading screen was up, and how often the bar grew, for each visit.
    loading_frames: Vec<u32>,
    bar_steps: Vec<u32>,
    bar: f32,
    /// Frames in which `Levels::just_loaded` was true.
    arrivals: u32,
    /// Copies of the template put into each level, and whether making them loaded
    /// nothing new.
    copies: Vec<usize>,
    copies_shared: bool,
    /// Whether the entity found by name was the one with that name.
    named: Option<bool>,
    on_spawn_point: bool,
    /// Before the first frame: memory with nothing loaded, and with the hamlet loaded,
    /// five times over.
    empty: [Memory; 5],
    loaded: [Memory; 5],
    /// Ids from before the very first unload, and ids from the first visit.
    early: Option<Stale>,
    stale: Option<Stale>,
    /// The pixel in the middle of the stale picture: on the first visit, when it was
    /// still loaded, and on the third and fifth.
    ghost_pixels: Vec<u32>,
    reported: bool,
}

fn main() {
    println!("levels");
    App::new()
        .add_plugins((Ps2Plugin, bevy_state::app::StatesPlugin))
        .insert_resource(ClearColor(PAPER))
        // (Room for the script's notes is taken now, so that they do not show up in the
        // memory they are about.)
        .insert_resource(Tour {
            figures: Vec::with_capacity(VISITS),
            loading_frames: Vec::with_capacity(VISITS),
            bar_steps: Vec::with_capacity(VISITS),
            copies: Vec::with_capacity(VISITS),
            ghost_pixels: Vec::with_capacity(3),
            ..Tour::default()
        })
        .init_state::<Game>()
        .add_systems(Startup, setup)
        .add_systems(OnEnter(Game::Loading), open_loading_screen)
        .add_systems(OnEnter(Game::Playing), arrive)
        .add_systems(
            Update,
            (
                loading_screen.run_if(in_state(Game::Loading)),
                play.run_if(in_state(Game::Playing)),
            ),
        )
        .add_systems(First, checks)
        .run();
}

/// Loads what stays for the whole game, then asks for the first level.
fn setup(
    mut commands: Commands,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut levels: ResMut<Levels>,
    mut tour: ResMut<Tour>,
) {
    let walker = scenes
        .load("characters/CH_Walker.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the character: {error:?}"));
    let player = commands.spawn((Player, Transform::IDENTITY)).id();
    scenes.spawn_under(walker, player, &mut commands);
    commands.insert_resource(Kept { walker });

    // Unloading by hand, without `Levels` and without any entity: load a level and a
    // mesh and a texture of the game's own, look at the memory, unload, five times.
    let mark = scenes.mark(&display, &meshes);
    for round in 0..5 {
        tour.empty[round] = (ps2_rt::heap::used(), display.free_texture_kb());
        let scene = scenes
            .load_level(PLACES[0].level, &mut display, &mut meshes)
            .unwrap_or_else(|error| panic!("could not load the level: {error:?}"));
        let mesh = meshes.add(Mesh::cube(1.0));
        let texture = display.load_texture(8, 8, &[0x80ff_ffff; 64]);
        tour.loaded[round] = (ps2_rt::heap::used(), display.free_texture_kb());
        if round == 0 {
            // Kept on purpose, on two entities that are never despawned: these ids are
            // stale from the first frame on.
            tour.early = Some(Stale {
                scene,
                mesh,
                texture,
            });
            commands.spawn((
                Mesh3d::new(mesh, Color(255, 0, 255)).textured(texture),
                Transform::from_xyz(0.0, 2.0, 0.0),
            ));
            commands.spawn((
                Sprite::new(texture, Vec2::splat(64.0)),
                Transform::from_xyz(0.0, 0.0, 6.0),
            ));
        }
        scenes.unload_since(mark, &mut display, &mut meshes);
    }
    println!("by hand: empty {:?}, loaded {:?}", tour.empty, tour.loaded);

    // From here on, what is loaded belongs to a level.
    levels
        .switch_to(PLACES[0].level)
        .with_prop(PLACES[0].template);
}

/// The loading screen: a word, and a bar in a frame. All of it is gone when the state
/// is left.
fn open_loading_screen(mut commands: Commands, mut clear: ResMut<ClearColor>) {
    clear.0 = PAPER;
    commands.spawn((
        Text::new("LOADING", 3, BRIGHT),
        Transform::from_xyz(0.0, 40.0, 2.0),
        DespawnOnExit(Game::Loading),
    ));
    commands.spawn((
        Quad {
            size: Vec2::new(408.0, 28.0),
            color: Color(70, 74, 110),
        },
        Transform::from_xyz(0.0, -20.0, 1.0),
        DespawnOnExit(Game::Loading),
    ));
    commands.spawn((
        Bar,
        Quad {
            size: Vec2::new(0.0, 20.0),
            color: BRIGHT,
        },
        Transform::from_xyz(-200.0, -20.0, 2.0),
        DespawnOnExit(Game::Loading),
    ));
}

/// Moves the bar, and opens the game when the level is in.
fn loading_screen(
    levels: Res<Levels>,
    mut tour: ResMut<Tour>,
    mut bars: Query<(&mut Quad, &mut Transform), With<Bar>>,
    mut next: ResMut<NextState<Game>>,
) {
    if let Some(error) = levels.error() {
        panic!("could not load the level: {error:?}");
    }
    let Some(done) = levels.progress() else {
        // No switch under way any more: the level is in play.
        if levels.just_loaded() {
            tour.arrivals += 1;
        }
        next.set(Game::Playing);
        return;
    };
    // The bar grows from its left end.
    if let Ok((mut bar, mut at)) = bars.single_mut() {
        bar.size.x = 400.0 * done;
        at.translation.x = -200.0 + 200.0 * done;
    }
    let visit = tour.visit;
    if tour.loading_frames.len() <= visit {
        tour.loading_frames.push(0);
        tour.bar_steps.push(0);
        tour.bar = 0.0;
    }
    tour.loading_frames[visit] += 1;
    if done > tour.bar {
        tour.bar_steps[visit] += 1;
        tour.bar = done;
    }
}

/// A level has arrived: the character goes to its spawn point, and a copy of the
/// level's template to each of its markers.
#[allow(clippy::too_many_arguments)]
fn arrive(
    mut commands: Commands,
    levels: Res<Levels>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut meshes: ResMut<Meshes>,
    mut tour: ResMut<Tour>,
    mut clear: ResMut<ClearColor>,
    mut walkers: Query<&mut Transform, With<Player>>,
    (players, names, parts): (
        Query<&AnimationPlayer>,
        Query<(Entity, &Name)>,
        Query<&Mesh3d>,
    ),
) {
    let (Some(level), Some(root)) = (levels.scene(), levels.root()) else {
        return;
    };
    let place = &PLACES[tour.visit % 2];
    clear.0 = SKY;
    // The spawn point, by the name its object has in Blender.
    let start = scenes.spawn_point(level, "Start");
    if let (Some(start), Ok(mut player)) = (start, walkers.single_mut()) {
        *player = start;
    }
    tour.on_spawn_point = start.is_some();

    // One copy of the template at every marker. The prop was loaded with the level
    // (`with_prop`), so nothing is read here, and every copy draws from the same meshes
    // and textures. As children of the level's root the copies leave with the level.
    let before = (meshes.len(), scenes.len(), display.free_texture_kb());
    let markers: Vec<Transform> = scenes
        .markers(level, place.markers)
        .map(|(_, at)| at)
        .collect();
    for at in &markers {
        let above = Transform::from_translation(at.translation + Vec3::Y * 1.6);
        let copy = scenes
            .spawn_prop(
                place.template,
                above,
                &mut commands,
                &mut display,
                &mut meshes,
            )
            .unwrap_or_else(|error| panic!("could not spawn {}: {error:?}", place.template));
        commands.entity(copy).insert(ChildOf(root));
    }
    tour.copies.push(markers.len());
    tour.copies_shared = before == (meshes.len(), scenes.len(), display.free_texture_kb());

    commands.spawn((
        Caption,
        Text::new(
            format!("{}  VISIT {}", place.level, tour.visit + 1),
            2,
            Color(255, 255, 255),
        ),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 5.0),
        DespawnOnExit(Game::Playing),
    ));

    if tour.visit == 0 {
        // An entity of the level by its Blender name: the same one a walk over every
        // name finds.
        let hut = players
            .get(root)
            .ok()
            .and_then(|player| scenes.entity_named(player, "Hut"));
        let scanned = names
            .iter()
            .find(|(_, name)| name.as_str() == "Hut")
            .map(|(entity, _)| entity);
        tour.named = Some(hut.is_some() && hut == scanned);
        // For the checks: a mesh and a texture of this level, kept on two entities that
        // do not belong to the level. Once the level is unloaded their ids are stale.
        // (Of this level: not the ones `setup` left behind.)
        let textured = parts
            .iter()
            .filter(|part| meshes.get(part.mesh).is_some())
            .find_map(|part| Some((part.mesh, part.texture?)));
        if let Some((mesh, texture)) = textured {
            tour.stale = Some(Stale {
                scene: level,
                mesh,
                texture,
            });
            commands.spawn((
                Mesh3d::new(mesh, Color(255, 255, 255)).textured(texture),
                Transform::from_xyz(0.0, 3.0, 0.0),
            ));
            commands.spawn((
                Sprite::new(texture, Vec2::splat(48.0)),
                Transform::from_translation(GHOST_AT.extend(4.0)),
            ));
        }
    }
    tour.visit += 1;
    tour.frames_here = 0;
}

/// In a level: the script (or ✕) moves on to the other one.
#[allow(clippy::too_many_arguments)]
fn play(
    mut levels: ResMut<Levels>,
    mut tour: ResMut<Tour>,
    mut next: ResMut<NextState<Game>>,
    (display, meshes, scenes): (Res<Display>, Res<Meshes>, Res<Scenes>),
    gamepads: Query<&Gamepad>,
    entities: Query<Entity>,
    mut captions: Query<&mut Text, With<Caption>>,
) {
    tour.frames_here += 1;
    let figures = Figures {
        heap: ps2_rt::heap::used(),
        video_kb: display.free_texture_kb(),
        entities: entities.iter().len(),
        meshes: meshes.len(),
        scenes: scenes.len(),
    };
    if tour.frames_here == MEASURE && tour.figures.len() < tour.visit {
        tour.figures.push(figures);
        println!("visit {}: {figures:?}", tour.visit);
    }
    if tour.frames_here == 2
        && let Ok(mut caption) = captions.single_mut()
    {
        caption.text = format!(
            "{}  VISIT {}  {} KB VIDEO FREE",
            PLACES[(tour.visit + 1) % 2].level,
            tour.visit,
            figures.video_kb
        );
    }
    let scripted = tour.visit < VISITS && bevy_ps2::self_play();
    let pressed = gamepads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::South));
    if (scripted && tour.frames_here == STAY) || (!scripted && pressed) {
        let place = &PLACES[tour.visit % 2];
        levels.switch_to(place.level).with_prop(place.template);
        next.set(Game::Loading);
    }
}

/// The automatic checks, once the script's last visit has been measured.
#[allow(clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    display: Res<Display>,
    scenes: Res<Scenes>,
    meshes: Res<Meshes>,
    levels: Res<Levels>,
    kept: Option<Res<Kept>>,
    mut tour: ResMut<Tour>,
    parts: Query<&Mesh3d>,
) {
    let Some(kept) = kept else { return };
    if !bevy_ps2::self_play() {
        return;
    }
    // The pixel under the stale picture, late in the first, third and fifth visit
    // (all to the hamlet).
    if tour.frames_here == MEASURE + 2 && tour.visit % 2 == 1 && tour.ghost_pixels.len() < 3 {
        let snap = Snapshot::take(&display.screen);
        let pixel = snap.pixel(
            (320.0 + GHOST_AT.x) as u32,
            (display.screen.height as f32 / 2.0 - GHOST_AT.y) as u32,
        );
        if tour.ghost_pixels.len() == tour.visit / 2 {
            tour.ghost_pixels.push(pixel & 0xFF_FFFF);
        }
    }
    if tour.reported || tour.visit < VISITS || tour.frames_here < MEASURE + 3 {
        return;
    }
    tour.reported = true;
    let mut t = Checks::new();
    println!(
        "frame {}: {} visits, loading frames {:?}, bar steps {:?}, work {} us",
        stats.frame, tour.visit, tour.loading_frames, tour.bar_steps, stats.work_micros
    );
    t.check(
        "twelve levels came in, one after another",
        levels.switches() == VISITS as u32 && tour.arrivals == VISITS as u32,
    );
    t.check(
        "the loading screen was up for several frames each time",
        tour.loading_frames.len() == VISITS && tour.loading_frames.iter().all(|&n| n >= 5),
    );
    t.check(
        "the bar grew part by part",
        tour.bar_steps.iter().all(|&steps| steps >= 4),
    );
    // By hand, before the first frame. The first unload of a program's life moves its
    // lists of meshes, textures and scenes over to the kind whose places are used again,
    // and those lists keep their room (a few kilobytes, once). From the second load on
    // nothing differs: loaded, it is the same to the byte four times running, and
    // unloaded three times.
    t.check(
        "by hand: memory is back exactly after load, unload, load, three times",
        tour.loaded[1..].iter().all(|&now| now == tour.loaded[1])
            && tour.empty[2..].iter().all(|&now| now == tour.empty[2])
            && tour.loaded[1].0 > tour.empty[2].0 + 10_000,
    );
    t.check(
        "by hand: video memory is back exactly every time, the first included",
        tour.loaded.iter().all(|&(_, kb)| kb == tour.loaded[0].1)
            && tour.empty.iter().all(|&(_, kb)| kb == tour.empty[0].1)
            && tour.loaded[0].1 < tour.empty[0].1,
    );
    // Round by round, entities and all: the third round is the reference (see `SETTLED`).
    let same_from = |first: usize, what: fn(&Figures) -> usize| {
        tour.figures.len() == VISITS
            && tour
                .figures
                .iter()
                .enumerate()
                .skip(first)
                .all(|(visit, figures)| what(figures) == what(&tour.figures[first + visit % 2]))
    };
    let same = |what: fn(&Figures) -> usize| same_from(0, what);
    t.check(
        "memory in use is the same to the byte, three rounds running",
        same_from(SETTLED, |f| f.heap),
    );
    t.check(
        "free video memory is the same on every visit",
        same(|f| f.video_kb as usize),
    );
    t.check(
        "the two levels take different amounts of video memory",
        tour.figures.len() == VISITS && tour.figures[0].video_kb != tour.figures[1].video_kb,
    );
    t.check("no entity is left behind by a level", same(|f| f.entities));
    t.check(
        "no mesh or scene is left behind by a level",
        same(|f| f.meshes) && same(|f| f.scenes),
    );
    t.check(
        "the character is put on the level's spawn point",
        tour.on_spawn_point,
    );
    t.check(
        "a template at every marker: two gems, four lanterns",
        tour.copies.len() == VISITS
            && tour
                .copies
                .iter()
                .enumerate()
                .all(|(visit, &copies)| copies == [2, 4][visit % 2]),
    );
    t.check(
        "the copies share the template's meshes and textures",
        tour.copies_shared,
    );
    t.check(
        "an entity is found by its Blender name",
        tour.named == Some(true),
    );
    t.check(
        "the level's collision came with it",
        levels
            .scene()
            .and_then(|level| scenes.collision(level))
            .is_some_and(|collision| !collision.is_empty()),
    );
    t.check(
        "what was loaded before the first level is still there",
        scenes.is_loaded(kept.walker) && scenes.object_count(kept.walker) == 6,
    );
    // The ids that were kept: they name nothing now, and nothing went wrong in the
    // hundreds of frames four entities have carried them.
    let gone = |stale: Option<Stale>| {
        stale.is_some_and(|stale| {
            !scenes.is_loaded(stale.scene)
                && scenes.collision(stale.scene).is_none()
                && scenes.object_count(stale.scene) == 0
                && scenes.marker(stale.scene, "Hut").is_none()
                && meshes.get(stale.mesh).is_none()
                && !display.has_texture(stale.texture)
                && display.texture_size(stale.texture) == (0, 0)
        })
    };
    let (early, stale) = (tour.early, tour.stale);
    t.check(
        "ids from before the first unload name nothing now",
        gone(early),
    );
    t.check("ids of the first visit name nothing now", gone(stale));
    t.check(
        "the entities that still carry them are there, and harmless",
        [early, stale].iter().all(|stale| {
            stale.is_some_and(|stale| parts.iter().any(|part| part.mesh == stale.mesh))
        }),
    );
    t.check(
        "a sprite with an unloaded texture is not drawn",
        tour.ghost_pixels.len() == 3
            && tour.ghost_pixels[0] != tour.ghost_pixels[1]
            && tour.ghost_pixels[1] == tour.ghost_pixels[2],
    );
    println!("ghost pixels {:x?}", tour.ghost_pixels);
    println!(
        "framebuffer crc32 = {:#010x}",
        Snapshot::take(&display.screen).crc32()
    );
    t.report(); // the test runner stops here; the button is yours from now on
}
