//! Hit areas: an invisible shape on a blade that hurts what it passes through, only
//! while the attack cuts. All by components: nothing here asks a hit query for the
//! game's sake or counts whom a swing has hit.
//!
//! - **the fencer** (left): a figure from Blender's pipeline (`CH_Fencer`, made by
//!   `make-assets.py`) whose "Slash" animation turns its arm. A [`Hitbox`] on the blade
//!   carries the [`Damage`]; a [`HitboxWindow`] switches it on at the animation's event
//!   `hit_on` and off at `hit_off`, so only the cut hurts, not the follow-through.
//!   Round it stand dummies with [`Health`]:
//!   - *front*, in the arc: hit once a swing, dead after the third ([`Died`]);
//!   - *tough*, in the arc too, safe for a second and a half after each hit that
//!     counts: the second swing meets it ([`HitLanded`]) and does not hurt it ([`Hurt`]);
//!   - *after*, where the follow-through passes: the blade goes through it with the
//!     hit area off, and nothing happens;
//!   - *behind*: never touched.
//! - **the flail** (right): an arm turned in code 50 degrees a frame, with two hit
//!   areas on its blade, switched on by time ([`HitboxWindow::time`]). A thin post
//!   stands where the blade never is on any frame: the swept hit area finds it, the
//!   one with its sweep switched off ([`Hitbox::with_sweep`]) does not.
//! - **the phoenix** (the orange ball at the front): what happens after a death. A
//!   trap strikes it (a [`HitLanded`] the game writes itself) and it dies; the game
//!   stands it up again with [`Health::revive`], which also starts its safe time, so
//!   the next strike does not count; a later one kills it again, and that death is
//!   told again; then [`Health::reset`] makes it whole. Because it has a
//!   [`TellRevived`], each standing up is told too ([`Revived`]).
//!
//! Square: the fencer slashes. Cross: the flail swings. Triangle: the trap strikes the
//! phoenix. Circle: the phoenix stands up again. (C, Space, F and V on a keyboard.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script
//! swings, so that the automatic checks see the same thing on every machine.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    AnimationEvents, AnimationPlayer, Camera3d, ClearColor, Clock, Collider, Color, Damage, Died,
    Display, DisplaySettings, FrameStats, Health, HitFilter, HitLanded, Hitbox, HitboxWindow, Hurt,
    Mesh, Mesh3d, Meshes, Overlaps, PlacedHitbox, Ps2Plugin, Region, Revived, SceneId, Scenes,
    TellRevived, Text,
};
use bevy_transform::components::{GlobalTransform, Transform};
use core::f32::consts::FRAC_1_SQRT_2;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 225);
/// What a collider is, one bit each: the `layers` of [`Collider`].
const DUMMY: u16 = 2;
/// The height of the fencer's shoulder, where its blade swings.
const SHOULDER: f32 = 1.2;
/// What the blade does. (A game with several attacks sets `hitbox.damage` when each
/// one begins.)
const SLASH: Damage = Damage::new(10.0).with_knock(2.0);
/// The blade's hit area in the blade's own space: along its length, a little thicker
/// than the steel.
const EDGE: (Vec3, Vec3, f32) = (Vec3::new(0.0, 0.0, 0.55), Vec3::new(0.0, 0.0, -0.6), 0.08);
/// A point a metre from the fencer's shoulder, `degrees` to the left of straight ahead.
const fn around(degrees: f32, sin: f32, cos: f32) -> (f32, Vec3) {
    (degrees, Vec3::new(-sin, SHOULDER, -cos))
}
/// The fencer's dummies: name, where (see the top of the file), health, and the
/// seconds each is safe after a hit. The cut runs from −80 to +40 degrees, the
/// follow-through on to +110.
const DUMMIES: [(&str, (f32, Vec3), f32, f32); 4] = [
    ("front", around(0.0, 0.0, 1.0), 25.0, 0.0),
    (
        "tough",
        around(-45.0, -FRAC_1_SQRT_2, FRAC_1_SQRT_2),
        100.0,
        1.5,
    ),
    ("after", around(95.0, 0.9962, -0.0872), 100.0, 0.0),
    ("behind", around(180.0, 0.0, -1.0), 100.0, 0.0),
];
const DUMMY_RADIUS: f32 = 0.3;
/// The flail: where its arm turns, how long its blade is, and the post in its way.
const FLAIL: Vec3 = Vec3::new(5.0, SHOULDER, 0.0);
const FLAIL_BLADE: f32 = 1.2;
const POST: Vec3 = Vec3::new(5.0, SHOULDER, -0.9);
const POST_RADIUS: f32 = 0.04;
/// The flail's swing, in degrees, frame by frame from the one it starts on: the blade
/// is never nearer than 25 degrees to the post, which stands at 0.
const FLAIL_SWING: [f32; 4] = [-75.0, -25.0, 25.0, 75.0];
/// The script: the frames the fencer slashes on, and the one the flail swings on.
const SLASH_AT: [u32; 3] = [30, 90, 150];
const FLAIL_AT: u32 = 60;
/// The phoenix: where it is (out of every blade's reach), its health, the seconds it
/// is safe after a hit that counts or after standing up, and what the trap does.
const PHOENIX: Vec3 = Vec3::new(2.5, SHOULDER, 1.6);
const PHOENIX_HEALTH: f32 = 10.0;
const PHOENIX_SAFE: f32 = 0.5;
const TRAP: Damage = Damage::new(10.0);
/// Its script. The trap strikes on these frames: the first kills it, the second falls
/// in the safe time after it stood up, the third kills it again.
const TRAP_AT: [u32; 3] = [40, 80, 120];
/// It is stood up on this frame with `revive`, asked to stand up once more (alive) on
/// the next, and made whole with `reset` on the last.
const REVIVE_AT: u32 = 70;
const REVIVE_AGAIN_AT: u32 = 75;
const RESET_AT: u32 = 160;
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 230;

/// The figure, and its scene (for the animation's number).
#[derive(Component)]
struct Fencer(SceneId);

/// The fencer's hit area.
#[derive(Component)]
struct BladeEdge;

/// A dummy, by its name.
#[derive(Component)]
struct Dummy(&'static str);

/// The flail's arm, and the frame its swing began on.
#[derive(Component)]
struct FlailArm(Option<u32>);

/// The flail's two hit areas: the swept one and the one that is not.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum FlailEdge {
    Swept,
    Unswept,
}

/// The one that dies and stands up again.
#[derive(Component)]
struct Phoenix;

#[derive(Component)]
struct Hud;

/// What has happened so far, for the screen and the checks.
#[derive(Resource, Default)]
struct Story {
    hits: Vec<HitLanded>,
    hurts: Vec<Hurt>,
    died: Vec<Died>,
    /// The frames on which the fencer's hit area was on.
    edge_on: Vec<u32>,
    /// Frames on which the fencer's blade was in the dummy "after" with its hit area
    /// off, and frames on which either of the flail's was in the post.
    off_in_after: u32,
    flail_in_post: u32,
    /// The phoenix, kept apart from the blades' story: the hits written on it, those
    /// that hurt, the frames its deaths and its standings up were heard in, what
    /// `revive` answered each time it was called, and its health ten frames after the
    /// strike that fell in its safe time.
    phoenix_hits: u32,
    phoenix_hurts: u32,
    phoenix_died: Vec<u32>,
    phoenix_revived: Vec<u32>,
    revive_said: Vec<bool>,
    phoenix_after_safe_hit: f32,
}

fn main() {
    println!("hitboxes");
    let mut app = App::new();
    // One step per TV frame at 60 Hz: the same swings on every machine.
    app.insert_resource(DisplaySettings {
        region: Some(Region::Ntsc),
        clock: Clock::Frame,
        ..Default::default()
    })
    .add_plugins(Ps2Plugin)
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .add_systems(Startup, setup)
    .add_systems(Update, (arm, attack, phoenix, record, hud).chain())
    .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, bevy_ps2::draw_hit_areas);
    }
    app.run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Meshes>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
) {
    let ground = meshes.add(Mesh::cuboid(Vec3::new(14.0, 0.2, 8.0)));
    commands.spawn((
        Mesh3d::new(ground, Color(110, 150, 95)),
        Transform::from_xyz(2.5, -0.1, 0.0),
    ));

    // The fencer: the scene under an entity of our own. `AnimationEvents` makes its
    // animation's events into messages, which the hit area's window listens to.
    let scene = scenes
        .load("characters/CH_Fencer.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the fencer: {error:?}"));
    let fencer = commands
        .spawn((
            Fencer(scene),
            AnimationEvents::default(),
            Transform::IDENTITY,
        ))
        .id();
    scenes.spawn_under(scene, fencer, &mut commands);

    // The dummies: balls on the dummy layer, with health. Their mask is 0: they notice
    // nothing themselves.
    let ball = meshes.add(Mesh::sphere(DUMMY_RADIUS, 6, 10));
    for (name, (_, at), health, safe) in DUMMIES {
        commands.spawn((
            Dummy(name),
            Health::new(health).invulnerable_for(safe),
            Collider::sphere(DUMMY_RADIUS).with_layers(DUMMY, 0),
            Mesh3d::new(ball, Color(240, 240, 240)),
            Transform::from_translation(at),
        ));
    }

    // The flail: an arm the game turns, a blade on it, and two hit areas on the blade,
    // each on from the moment its window is started for a fifth of a second.
    let blade = meshes.add(Mesh::cuboid(Vec3::new(0.06, 0.06, FLAIL_BLADE)));
    let arm = commands
        .spawn((
            FlailArm(None),
            Transform::from_translation(FLAIL)
                .with_rotation(Quat::from_rotation_y(FLAIL_SWING[0].to_radians())),
        ))
        .with_child((
            Mesh3d::new(blade, Color(220, 220, 230)),
            Transform::from_xyz(0.0, 0.0, -FLAIL_BLADE / 2.0),
        ))
        .id();
    for (edge, sweep) in [(FlailEdge::Swept, 4), (FlailEdge::Unswept, 0)] {
        commands.spawn((
            edge,
            Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * FLAIL_BLADE, 0.05, SLASH)
                .with_filter(HitFilter::mask(DUMMY))
                .with_sweep(sweep),
            HitboxWindow::time(0.0, 0.2),
            Transform::IDENTITY,
            ChildOf(arm),
        ));
    }
    let post = meshes.add(Mesh::cuboid(Vec3::new(
        POST_RADIUS * 2.0,
        SHOULDER + 0.3,
        POST_RADIUS * 2.0,
    )));
    commands.spawn((
        Dummy("post"),
        Health::new(100.0),
        Collider::sphere(POST_RADIUS).with_layers(DUMMY, 0),
        Transform::from_translation(POST),
    ));
    commands.spawn((
        Mesh3d::new(post, Color(240, 240, 240)),
        Transform::from_xyz(POST.x, (SHOULDER + 0.3) / 2.0, POST.z),
    ));

    // The phoenix: health and nothing a blade could meet. Its hits are written by the
    // game (`phoenix`, below). `TellRevived` asks for a `Revived` message when it
    // stands up: without it nothing keeps track of the dead.
    commands.spawn((
        Phoenix,
        Health::new(PHOENIX_HEALTH).invulnerable_for(PHOENIX_SAFE),
        TellRevived::default(),
        Mesh3d::new(ball, Color(250, 160, 60)),
        Transform::from_translation(PHOENIX),
    ));

    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 0.3,
            far: 60.0,
        },
        Transform::from_xyz(2.5, 6.5, 5.5).looking_at(Vec3::new(2.5, 0.8, -0.3), Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, Color(255, 255, 255)),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// Once the fencer's scene is spawned: puts the hit area on its blade, as a child of
/// the object called `Blade`. From here on the engine does the rest: the window hears
/// the events of the animation player above it, and the hit area follows the blade.
fn arm(
    scenes: Res<Scenes>,
    fencers: Query<(Entity, &AnimationPlayer), Added<AnimationPlayer>>,
    mut commands: Commands,
) {
    for (fencer, player) in &fencers {
        let Some(blade) = scenes.entity_named(player, "Blade") else {
            continue;
        };
        let (hilt, tip, radius) = EDGE;
        commands.spawn((
            BladeEdge,
            Hitbox::capsule(hilt, tip, radius, SLASH)
                .with_filter(HitFilter::mask(DUMMY))
                .owned_by(fencer),
            HitboxWindow::events("hit_on", "hit_off"),
            Transform::IDENTITY,
            ChildOf(blade),
        ));
    }
}

/// Starts the attacks, by the script or the buttons: the fencer's animation, and the
/// flail's swing with its hit areas' windows.
fn attack(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    gamepads: Query<&Gamepad>,
    mut fencers: Query<(&Fencer, &mut AnimationPlayer)>,
    mut arms: Query<(&mut FlailArm, &mut Transform)>,
    mut windows: Query<&mut HitboxWindow, With<FlailEdge>>,
) {
    let scripted = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    let pressed = |button| !scripted && gamepads.iter().any(|gamepad| gamepad.just_pressed(button));
    let slash = pressed(GamepadButton::West) || (scripted && SLASH_AT.contains(&stats.frame));
    let swing = pressed(GamepadButton::South) || (scripted && stats.frame == FLAIL_AT);
    if slash {
        for (fencer, mut player) in &mut fencers {
            if let Some(number) = scenes.animation(fencer.0, "Slash") {
                player.play(number);
                player.repeat = false;
            }
        }
    }
    for (mut arm, mut place) in &mut arms {
        if swing {
            arm.0 = Some(stats.frame);
            for mut window in &mut windows {
                window.start();
            }
        }
        // The arm's turn for this frame of the swing; it stays at the last.
        if let Some(began) = arm.0 {
            let step = ((stats.frame - began) as usize).min(FLAIL_SWING.len() - 1);
            place.rotation = Quat::from_rotation_y(FLAIL_SWING[step].to_radians());
        }
    }
}

/// The phoenix's part, by the script or the buttons: the trap's strike is a hit the
/// game writes itself, and standing up is one call on its `Health`.
fn phoenix(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut story: ResMut<Story>,
    mut birds: Query<(Entity, &mut Health, &Transform), With<Phoenix>>,
    mut hits: MessageWriter<HitLanded>,
) {
    let scripted = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    let pressed = |button| !scripted && gamepads.iter().any(|gamepad| gamepad.just_pressed(button));
    let strike = pressed(GamepadButton::North) || (scripted && TRAP_AT.contains(&stats.frame));
    let revive = pressed(GamepadButton::East)
        || (scripted && [REVIVE_AT, REVIVE_AGAIN_AT].contains(&stats.frame));
    let reset = scripted && stats.frame == RESET_AT;
    for (bird, mut health, at) in &mut birds {
        if strike {
            hits.write(HitLanded {
                attacker: Entity::PLACEHOLDER,
                source: Entity::PLACEHOLDER,
                target: bird,
                collider: bird,
                damage: TRAP,
                point: at.translation + Vec3::Y * DUMMY_RADIUS,
                normal: Vec3::Y,
            });
        }
        if revive {
            // With all its health, and safe for its half second as after a hit. It
            // says whether it was dead: the living are left as they are.
            let whole = health.max;
            let stood_up = health.revive(whole);
            story.revive_said.push(stood_up);
        }
        if reset {
            // As new: whole, and no safe time running.
            health.reset();
        }
        if scripted && stats.frame == TRAP_AT[1] + 10 {
            story.phoenix_after_safe_hit = health.now;
        }
    }
}

/// Reads what the engine says happened and colours the dummies; and, for the checks,
/// asks where the blades are (a game would not).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn record(
    stats: Res<FrameStats>,
    overlaps: Res<Overlaps>,
    mut hits: MessageReader<HitLanded>,
    mut hurts: MessageReader<Hurt>,
    mut died: MessageReader<Died>,
    mut revived: MessageReader<Revived>,
    mut story: ResMut<Story>,
    mut dummies: Query<(Entity, &Dummy, &Health, Option<&mut Mesh3d>)>,
    mut birds: Query<(Entity, &mut Mesh3d), (With<Phoenix>, Without<Dummy>)>,
    edges: Query<(&Hitbox, &GlobalTransform, Has<BladeEdge>)>,
    mut found: Local<Vec<Entity>>,
) {
    // The phoenix's messages are its own story; the rest is the blades'.
    let bird = birds.single().map(|(bird, _)| bird).ok();
    for hit in hits.read() {
        if Some(hit.target) == bird {
            story.phoenix_hits += 1;
        } else {
            story.hits.push(*hit);
        }
    }
    for death in died.read() {
        if Some(death.entity) == bird {
            story.phoenix_died.push(stats.frame);
        } else {
            story.died.push(*death);
        }
    }
    for back in revived.read() {
        if Some(back.entity) == bird {
            story.phoenix_revived.push(stats.frame);
        }
    }
    // Dark while it is dead, its own colour again when it has stood up.
    if let Ok((_, mut mesh)) = birds.single_mut() {
        let dead = story.phoenix_died.len() > story.phoenix_revived.len();
        let color = if dead {
            Color(60, 50, 50)
        } else {
            Color(250, 160, 60)
        };
        if mesh.color != color {
            mesh.color = color;
        }
    }
    for hurt in hurts.read() {
        if Some(hurt.target) == bird {
            story.phoenix_hurts += 1;
            continue;
        }
        story.hurts.push(*hurt);
        if let Ok((_, _, health, Some(mut mesh))) = dummies.get_mut(hurt.target) {
            let left = (health.fraction() * 200.0) as u8;
            mesh.color = if health.is_dead() {
                Color(60, 50, 50)
            } else {
                Color(240, 40 + left, 40 + left)
            };
        }
    }
    let entity = |name: &str| {
        dummies
            .iter()
            .find(|(_, dummy, ..)| dummy.0 == name)
            .map(|(entity, ..)| entity)
    };
    let (after, post) = (entity("after"), entity("post"));
    for (hitbox, at, fencers) in &edges {
        let PlacedHitbox::Capsule { a, b, radius } = hitbox.placed(at) else {
            continue;
        };
        overlaps.hits_in_capsule(a, b, radius, HitFilter::mask(DUMMY), &mut found);
        if fencers {
            if hitbox.active {
                story.edge_on.push(stats.frame);
            } else if after.is_some_and(|after| found.contains(&after)) {
                story.off_in_after += 1;
            }
        } else if post.is_some_and(|post| found.contains(&post)) {
            story.flail_in_post += 1;
        }
    }
}

/// Rewrites the line of text ten times a second.
fn hud(
    stats: Res<FrameStats>,
    story: Res<Story>,
    dummies: Query<(&Dummy, &Health)>,
    mut texts: Query<&mut Text, With<Hud>>,
) {
    if stats.frame % 6 != 0 {
        return;
    }
    let left = |name: &str| {
        dummies
            .iter()
            .find(|(dummy, _)| dummy.0 == name)
            .map_or(0.0, |(_, health)| health.now)
    };
    if let Ok(mut text) = texts.single_mut() {
        text.text = format!(
            "FRONT {:.0}  TOUGH {:.0}  AFTER {:.0}  POST {:.0}  HITS {}  HURT {}",
            left("front"),
            left("tough"),
            left("after"),
            left("post"),
            story.hits.len(),
            story.hurts.len()
        );
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    dummies: Query<(Entity, &Dummy, &Health)>,
    fencers: Query<Entity, With<Fencer>>,
    flails: Query<(Entity, &FlailEdge, &Hitbox)>,
    birds: Query<&Health, With<Phoenix>>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let dummy = |name: &str| {
        dummies
            .iter()
            .find(|(_, dummy, _)| dummy.0 == name)
            .map(|(entity, _, health)| (entity, health.now))
    };
    let left = |name: &str| dummy(name).map_or(-1.0, |(_, left)| left);
    let entity = |name: &str| dummy(name).map(|(entity, _)| entity);
    let hits_on = |name: &str| {
        story
            .hits
            .iter()
            .filter(|hit| Some(hit.target) == entity(name))
            .count()
    };
    let hurts_on = |name: &str| {
        story
            .hurts
            .iter()
            .filter(|hurt| Some(hurt.target) == entity(name))
            .count()
    };
    // The stretches of frames the fencer's hit area was on: one a swing.
    let mut swings: Vec<(u32, u32)> = Vec::new();
    for &frame in &story.edge_on {
        match swings.last_mut() {
            Some((_, last)) if *last + 1 == frame => *last = frame,
            _ => swings.push((frame, frame)),
        }
    }
    println!(
        "frame {}: {} hits, {} hurt, {} died; front {} tough {} after {} behind {} post {}; \
         hit area on {:?}; blade in 'after' while off {} frames, flail in the post {} frames",
        stats.frame,
        story.hits.len(),
        story.hurts.len(),
        story.died.len(),
        left("front"),
        left("tough"),
        left("after"),
        left("behind"),
        left("post"),
        swings,
        story.off_in_after,
        story.flail_in_post,
    );

    t.check(
        "the hit area was on once a swing, for the fifth of a second between the two events",
        swings.len() == 3
            && swings.iter().zip(SLASH_AT).all(|(&(on, off), began)| {
                (11..=14).contains(&(off - on + 1)) && (5..=8).contains(&(on - began))
            }),
    );
    t.check(
        "a dummy in the arc was hit exactly once a swing",
        hits_on("front") == 3 && hits_on("tough") == 3,
    );
    t.check(
        "three hits of 10 took the front dummy's 25 health, and it died once, by the fencer",
        hurts_on("front") == 3
            && left("front") == 0.0
            && story
                .died
                .iter()
                .map(|died| (Some(died.entity), Some(died.by)))
                .eq([(entity("front"), fencers.single().ok())]),
    );
    t.check(
        "a dummy safe for a second and a half was hurt by the first and third swings only",
        hurts_on("tough") == 2 && left("tough") == 80.0,
    );
    t.check(
        "the dummy behind was never hit",
        hits_on("behind") == 0 && left("behind") == 100.0,
    );
    t.check(
        "the blade passed through a dummy with its hit area off, and did nothing to it",
        story.off_in_after >= 6 && hits_on("after") == 0 && left("after") == 100.0,
    );
    t.check(
        "a hit says where: a point of the dummy's surface, and the way out of it",
        story
            .hits
            .iter()
            .filter(|hit| Some(hit.target) == entity("front"))
            .all(|hit| {
                let centre = DUMMIES[0].1.1;
                ((hit.point - centre).length() - DUMMY_RADIUS).abs() < 0.01
                    && (hit.normal.length() - 1.0).abs() < 0.01
                    && hit.normal.dot(hit.point - centre) > 0.0
                    && hit.damage == SLASH
            }),
    );
    // The flail.
    let edge = |which: FlailEdge| flails.iter().find(|(_, edge, _)| **edge == which);
    let hits_by = |which: FlailEdge| {
        story
            .hits
            .iter()
            .filter(|hit| edge(which).is_some_and(|(entity, ..)| entity == hit.source))
            .count()
    };
    t.check(
        "the fast blade was never in the thin post on a frame",
        story.flail_in_post == 0,
    );
    t.check(
        "the swept hit area found the post between two frames, once; the other did not",
        hits_by(FlailEdge::Swept) == 1
            && hits_by(FlailEdge::Unswept) == 0
            && left("post") == 90.0
            && edge(FlailEdge::Swept).is_some_and(|(.., hitbox)| {
                hitbox.hit() == [entity("post").unwrap_or(Entity::PLACEHOLDER)]
            })
            && edge(FlailEdge::Unswept).is_some_and(|(.., hitbox)| hitbox.hit().is_empty()),
    );
    t.check(
        "the flail's hit areas switched themselves off when their time was up",
        flails.iter().all(|(.., hitbox)| !hitbox.active),
    );
    t.check(
        "altogether: 7 hits, 6 of them hurt, 1 death",
        (story.hits.len(), story.hurts.len(), story.died.len()) == (7, 6, 1),
    );
    // The phoenix.
    println!(
        "  phoenix: {} strikes, {} hurt; died heard in frames {:?}, revived in {:?}; revive \
         answered {:?}; health {} after the strike in its safe time; now {:?}",
        story.phoenix_hits,
        story.phoenix_hurts,
        story.phoenix_died,
        story.phoenix_revived,
        story.revive_said,
        story.phoenix_after_safe_hit,
        birds.single().ok()
    );
    // A message written after `Update` is read in the next frame's.
    let heard =
        |frames: &[u32], at: &[u32]| frames.iter().map(|frame| frame - 1).eq(at.iter().copied());
    t.check(
        "stood up again by revive, the phoenix died again, and each death was told once",
        heard(&story.phoenix_died, &[TRAP_AT[0], TRAP_AT[2]]) && story.revive_said == [true, false],
    );
    t.check(
        "revive starts the safe time: of three strikes the one that fell in it did not count",
        (story.phoenix_hits, story.phoenix_hurts) == (3, 2)
            && story.phoenix_after_safe_hit == PHOENIX_HEALTH,
    );
    t.check(
        "Revived was told for each standing up, by revive and by reset, and reset left it as new",
        heard(&story.phoenix_revived, &[REVIVE_AT, RESET_AT])
            && birds.single().is_ok_and(|health| {
                *health == Health::new(PHOENIX_HEALTH).invulnerable_for(PHOENIX_SAFE)
            }),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; swing with Square and Cross from now on
}
