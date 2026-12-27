//! Blasts: damage over an area, most at the middle and less towards the edge. All by
//! components: nothing here measures a distance for the game's sake or decides who is
//! hurt.
//!
//! A hit has three parts. *The attack is data*: a [`Damage`], and when it is on.
//! *Contact says who*: a [`Hitbox`], a [`Projectile`] or a [`Shoot`] finds the target.
//! *Effects are born*: a [`Blast`], here in four ways.
//!
//! - **the bomb** (left): a ball on a fuse. When the fuse runs out the game puts a
//!   [`Blast`] on it, and the engine does the rest: every dummy within 6 metres is hurt
//!   once, the whole 60 within 1 metre and less in a straight line out to the edge, so
//!   the dummies whose near sides are 1, 2, 3, 4 and 5 metres away take 60, 48, 36, 24
//!   and 12, and the one at 7 nothing. One dummy stands behind a wall and is sheltered
//!   ([`Blast::blocked_by_walls`]); one is the bomb's owner and is spared. The one at
//!   5 metres is pushed away ([`KnockOnHit`]). Where the bomb went off the game leaves
//!   a patch that burns: a [`Blast::burning`], applied every half second for two;
//! - **the blades** (middle): two arms swing. The left blade has a [`BlastOnHit`]
//!   beside its [`Hitbox`]: the dummy it touches takes the blade's 10 and, in the same
//!   frame, the whole of a blast of fire born at the point of contact; the dummies
//!   near it take the fire by their distance, the one with a [`Resistance`] half of
//!   that. The right blade is plain: 10 on the one it touches, and nothing else;
//! - **the rockets** (right): a [`Projectile`] with a [`BlastOnHit`]. One meets a
//!   dummy and bursts at the point of the hit, once; one meets the wall and bursts
//!   there;
//! - **the barrels** (front): three boxes of the level file, made what they are by
//!   custom properties as Blender writes them (`Health`, `BlastOnDeath`,
//!   `BlastDamage` and the rest; see `make-assets.py`). A shot kills the first; each
//!   bursts the frame after it died and kills the next.
//!
//! Cross: a bomb. Square: the blades swing. Circle: the rockets. Triangle: a shot at
//! the first barrel. R1: everything is whole again. (Space, C, V, F and E on a
//! keyboard.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script
//! presses, so that the automatic checks see the same thing on every machine.
//!
//! Built with `--features=measure`, blasts go off one after another instead and the run
//! prints the microseconds of the frame each goes off in (`src/measure.rs`).
#![no_std]
#![cfg_attr(feature = "measure", allow(dead_code))]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    Blast, BlastHit, BlastOnHit, Blasted, Camera3d, ClearColor, Clock, Collider, Color, Damage,
    Display, DisplaySettings, Falloff, FrameStats, HitFilter, HitLanded, Hitbox, HitboxWindow,
    InLevel, Mesh, Mesh3d, MeshId, Meshes, Projectile, Ps2Plugin, Region, Scenes, Shoot, Text,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};
// Health, the names of kinds of damage, a target that takes less of one, the push of a
// hit and a thing that bursts when it dies are rules of the game's, from the library
// beside the engine. The blast itself is the engine's.
use rules::{
    BlastOnDeath, BlastOnDeathPlugin, Died, Health, HealthPlugin, Hurt, KnockOnHit, KnockPlugin,
    Resistance, ResistancePlugin, kind,
};

#[cfg(feature = "measure")]
mod measure;

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 225);
/// What a collider is, one bit each: the `layers` of [`Collider`].
const DUMMY: u16 = 2;
const BARREL: u16 = 4;
/// What the blasts here hit: dummies and barrels.
const BOTH: HitFilter = HitFilter::mask(DUMMY | BARREL);

/// Where the bomb lies, and what it does when its fuse runs out: 60 of fire within a
/// metre, falling in a straight line to nothing at 6; a push of 6 metres a second at
/// the middle; walls shelter.
const BOMB_AT: Vec3 = Vec3::new(-8.0, 1.0, -1.0);
const BOMB: Blast = Blast::new(6.0, Damage::new(60.0).of_kind(kind::FIRE).with_knock(6.0))
    .with_inner(1.0)
    .with_filter(BOTH)
    .blocked_by_walls();
/// The frames from the button to the blast.
const FUSE: u32 = 30;
/// What the bomb leaves: 3 of fire to everything within 1.6 metres, at once and every
/// half second for two seconds.
const PATCH: Blast = Blast::new(1.6, Damage::new(3.0).of_kind(kind::FIRE))
    .with_falloff(Falloff::None)
    .with_filter(BOTH)
    .burning(0.5, 2.0);

/// The two arms, and what their blades do: 10 where they cut. The left one's fire: 12
/// at the point of contact, falling to nothing 2.5 metres from it.
const FIRE_ARM: Vec3 = Vec3::new(0.0, 1.0, 1.0);
const PLAIN_ARM: Vec3 = Vec3::new(4.5, 1.0, 1.0);
const CUT: Damage = Damage::new(10.0);
const FLAME: Blast = Blast::new(2.5, Damage::new(12.0).of_kind(kind::FIRE)).with_filter(BOTH);
const BLADE: f32 = 1.2;
/// An arm's turn, in degrees, frame by frame from the one its swing starts on.
const SWING: [f32; 5] = [-60.0, -30.0, 0.0, 30.0, 60.0];

/// The rockets: where each starts (they fly along −z at 20 metres a second), the 8
/// each does to what it meets, and the blast: 30 of fire, to nothing at 3 metres.
const MUZZLES: [Vec3; 2] = [Vec3::new(9.0, 1.0, 3.0), Vec3::new(14.0, 1.0, 3.0)];
const ROCKET: Damage = Damage::new(8.0);
const ROCKET_RADIUS: f32 = 0.15;
const BURST: Blast =
    Blast::new(3.0, Damage::new(30.0).of_kind(kind::FIRE).with_knock(4.0)).with_filter(BOTH);
/// The near face of the wall the second rocket meets (`Backstop` in the level).
const BACKSTOP: f32 = -5.0;

/// Where the shot at the first barrel comes from; it flies along +x.
const SHOOTER: Vec3 = Vec3::new(0.0, 0.5, 5.5);
const BARREL_RADIUS: f32 = 0.45;

/// The dummies: a name for the screen and the checks, where, and how wide. Each has
/// 100 health. The bomb's are named by how far their near sides are from it.
const DUMMIES: [(&str, Vec3, f32); 19] = [
    ("1 m", Vec3::new(-8.0, 1.0, -2.5), 0.5),
    ("2 m", Vec3::new(-5.5, 1.0, -1.0), 0.5),
    ("3 m", Vec3::new(-11.5, 1.0, -1.0), 0.5),
    ("4 m", Vec3::new(-5.3, 1.0, -4.6), 0.5),
    ("5 m", Vec3::new(-11.3, 1.0, -5.4), 0.5),
    ("7 m", Vec3::new(-8.0, 1.0, -8.5), 0.5),
    // Two metres from the bomb, and its owner.
    ("owner", Vec3::new(-8.0, 1.0, 1.5), 0.5),
    // Three metres from the bomb, behind the wall called `Shelter`.
    ("sheltered", Vec3::new(-5.9, 1.0, 1.8), 0.5),
    // Round the burning blade: in its way, beside its way twice, and far off.
    ("fire touched", Vec3::new(0.0, 1.0, 0.0), 0.3),
    ("fire near", Vec3::new(-0.9, 1.0, -1.0), 0.3),
    ("fire proof", Vec3::new(0.9, 1.0, -1.0), 0.3),
    ("fire far", Vec3::new(0.0, 1.0, -3.5), 0.3),
    // Round the plain blade, the same way.
    ("plain touched", Vec3::new(4.5, 1.0, 0.0), 0.3),
    ("plain near", Vec3::new(3.6, 1.0, -1.0), 0.3),
    ("plain other", Vec3::new(5.4, 1.0, -1.0), 0.3),
    // In the first rocket's way, and beside that one; and by the wall the second meets.
    ("struck", Vec3::new(9.0, 1.0, -3.0), 0.5),
    ("beside", Vec3::new(10.5, 1.0, -3.0), 0.5),
    ("by wall", Vec3::new(15.2, 1.0, -4.2), 0.5),
    // A metre and a half from the last barrel's side.
    ("bystander", Vec3::new(7.0, 0.5, 5.5), 0.5),
];

/// The script: the frame each button is pressed on.
const BOMB_ON: u32 = 30;
const SWING_ON: u32 = 90;
const ROCKETS_ON: [u32; 2] = [150, 180];
const SHOT_ON: u32 = 240;
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 300;

/// A dummy, by its name in [`DUMMIES`].
#[derive(Component)]
struct Dummy(&'static str);

/// A bomb, and the frames left on its fuse.
#[derive(Component)]
struct Fuse(u32);

/// An arm, and the frame its swing began on.
#[derive(Component)]
struct Arm(Option<u32>);

/// A blade's hit area: the burning one or the plain one.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Burning,
    Plain,
}

/// The entity the shot at the barrels comes from.
#[derive(Component)]
struct Shooter;

/// A barrel of the level.
#[derive(Component)]
struct Barrel;

/// A line of the text at the top.
#[derive(Component)]
struct Hud(usize);

/// What the game keeps from setup: the level (for the rockets, which meet its walls),
/// two meshes, and who owns the bombs.
#[derive(Resource)]
struct Yard {
    level: InLevel,
    ball: MeshId,
    round: MeshId,
    owner: Entity,
}

/// What has happened so far, for the screen and the checks: each message with the
/// frame it was read on (the frame after it was sent). A game needs none of this.
#[derive(Resource, Default)]
struct Story {
    hits: Vec<(u32, HitLanded)>,
    hurts: Vec<(u32, Hurt)>,
    died: Vec<(u32, Died)>,
    blasted: Vec<(u32, Blasted)>,
    blast_hits: Vec<(u32, BlastHit)>,
    /// The last bomb, the frame its blast was put on it, and the patch it left.
    bomb: Option<Entity>,
    lit: u32,
    patch: Option<Entity>,
    /// The rockets fired, in order.
    rockets: Vec<Entity>,
    /// Where the dummy 5 metres from the bomb stood before it.
    pushed_from: Vec3,
}

fn main() {
    println!("blast");
    let mut app = App::new();
    // One step per TV frame at 60 Hz: the same story on every machine.
    app.insert_resource(DisplaySettings {
        region: Some(Region::Ntsc),
        clock: Clock::Frame,
        ..Default::default()
    })
    .add_plugins(Ps2Plugin)
    // The game's rules, each one it uses.
    .add_plugins((
        HealthPlugin,
        ResistancePlugin,
        KnockPlugin,
        BlastOnDeathPlugin,
    ))
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .add_systems(Startup, setup);
    // What an object of the level is, is said in Blender: these two custom properties
    // become the rules' components of the same names.
    rules::health::properties(&mut app);
    rules::blast::properties(&mut app);
    #[cfg(not(feature = "measure"))]
    app.add_systems(Update, (dress, act, burn_fuses, swing, record, hud).chain())
        .add_systems(First, checks);
    // (For the times in the documentation only: see `src/measure.rs`.)
    #[cfg(feature = "measure")]
    app.add_systems(Update, dress).add_plugins(measure::plugin);
    #[cfg(all(feature = "debug", not(feature = "measure")))]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, (bevy_ps2::draw_blasts, bevy_ps2::draw_hit_areas));
    }
    app.run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Meshes>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
) {
    // The level: the floor, two walls (seen, and as collision) and three barrels.
    let level = match scenes.load_level("Yard", &mut display, &mut meshes) {
        Ok(level) => level,
        Err(error) => panic!("could not load the level: {error:?}"),
    };
    scenes.spawn(level, &mut commands);

    // The dummies: balls on the dummy layer, with health. Their mask is 0: they notice
    // nothing themselves.
    let wide = meshes.add(Mesh::sphere(0.5, 6, 10));
    let narrow = meshes.add(Mesh::sphere(0.3, 6, 10));
    let mut owner = Entity::PLACEHOLDER;
    for (name, at, radius) in DUMMIES {
        let mesh = if radius > 0.4 { wide } else { narrow };
        let dummy = commands
            .spawn((
                Dummy(name),
                Health::new(100.0),
                Collider::sphere(radius).with_layers(DUMMY, 0),
                Mesh3d::new(mesh, WHOLE),
                Transform::from_translation(at),
            ))
            .id();
        match name {
            "owner" => owner = dummy,
            // Pushed by what hits it, as the hit says.
            "5 m" => {
                commands.entity(dummy).insert(KnockOnHit::new(1.0));
            }
            // Takes half of fire, and everything else as it comes.
            "fire proof" => {
                commands
                    .entity(dummy)
                    .insert(Resistance::NONE.taking(kind::FIRE, 0.5));
            }
            _ => {}
        }
    }

    // The arms: the game turns them; each has a blade, and on the blade a hit area
    // that is on for a sixth of a second from the moment its window is started. The
    // left one's has a `BlastOnHit` beside it, and that is the whole difference.
    let blade = meshes.add(Mesh::cuboid(Vec3::new(0.06, 0.06, BLADE)));
    for (edge, at, color) in [
        (Edge::Burning, FIRE_ARM, Color(255, 140, 40)),
        (Edge::Plain, PLAIN_ARM, Color(220, 220, 230)),
    ] {
        let arm = commands
            .spawn((
                Arm(None),
                Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(SWING[0].to_radians())),
            ))
            .with_child((
                Mesh3d::new(blade, color),
                Transform::from_xyz(0.0, 0.0, -BLADE / 2.0),
            ))
            .id();
        let area = commands
            .spawn((
                edge,
                Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * BLADE, 0.06, CUT)
                    .with_filter(HitFilter::mask(DUMMY))
                    .owned_by(arm),
                HitboxWindow::time(0.0, 0.15),
                Transform::IDENTITY,
                ChildOf(arm),
            ))
            .id();
        if edge == Edge::Burning {
            commands.entity(area).insert(BlastOnHit::new(FLAME));
        }
    }

    // Where the rockets start, and where the shot at the barrels comes from.
    let muzzle = meshes.add(Mesh::cuboid(Vec3::new(0.3, 0.3, 0.6)));
    for at in MUZZLES {
        commands.spawn((
            Mesh3d::new(muzzle, Color(70, 70, 80)),
            Transform::from_translation(at),
        ));
    }
    commands.spawn((
        Shooter,
        Mesh3d::new(muzzle, Color(70, 70, 80)),
        Transform::from_translation(SHOOTER).looking_to(Vec3::X, Vec3::Y),
    ));

    commands.insert_resource(Yard {
        level: InLevel(level),
        ball: meshes.add(Mesh::sphere(0.25, 5, 8)),
        round: meshes.add(Mesh::sphere(ROCKET_RADIUS, 5, 8)),
        owner,
    });
    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_xyz(2.5, 18.0, 16.0).looking_at(Vec3::new(2.5, 0.0, -1.0), Vec3::Y),
    ));
    for line in 0..4 {
        commands.spawn((
            Hud(line),
            Text::new("", 1, Color(255, 255, 255)),
            Transform::from_xyz(
                0.0,
                display.screen.height as f32 / 2.0 - 16.0 - 12.0 * line as f32,
                0.0,
            ),
        ));
    }
}

/// A dummy's colour when whole.
const WHOLE: Color = Color(240, 240, 240);

/// A barrel that came from the level has its health and its blast from the file. The
/// game gives it what the file does not say: a shape to be hit by.
fn dress(mut commands: Commands, barrels: Query<Entity, Added<BlastOnDeath>>) {
    for barrel in &barrels {
        commands.entity(barrel).insert((
            Barrel,
            Collider::sphere(BARREL_RADIUS).with_layers(BARREL, 0),
        ));
    }
}

/// The buttons, or the script: each one starts one thing, and none of them asks who
/// is near what.
#[allow(clippy::too_many_arguments)]
fn act(
    stats: Res<FrameStats>,
    yard: Res<Yard>,
    gamepads: Query<&Gamepad>,
    mut commands: Commands,
    mut story: ResMut<Story>,
    mut arms: Query<&mut Arm>,
    mut windows: Query<&mut HitboxWindow>,
    shooters: Query<Entity, With<Shooter>>,
    mut healths: Query<(&mut Health, Option<&mut Mesh3d>, Has<Dummy>)>,
) {
    let scripted = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    let pressed = |button| !scripted && gamepads.iter().any(|gamepad| gamepad.just_pressed(button));
    let on = |button, frame: u32| pressed(button) || (scripted && stats.frame == frame);

    // A bomb: a ball with a fuse. It is no blast yet.
    if on(GamepadButton::South, BOMB_ON) {
        let bomb = commands
            .spawn((
                Fuse(FUSE),
                Mesh3d::new(yard.ball, Color(40, 40, 45)),
                Transform::from_translation(BOMB_AT),
            ))
            .id();
        story.bomb = Some(bomb);
    }
    // The blades: both arms swing, and both hit areas' windows start.
    if on(GamepadButton::West, SWING_ON) {
        for mut arm in &mut arms {
            arm.0 = Some(stats.frame);
        }
        for mut window in &mut windows {
            window.start();
        }
    }
    // The rockets: a projectile with a blast for where it ends. It is despawned there;
    // the blast is set off all the same.
    for (number, from) in MUZZLES.into_iter().enumerate() {
        if pressed(GamepadButton::East) || (scripted && stats.frame == ROCKETS_ON[number]) {
            let rocket = commands
                .spawn((
                    Projectile::new(Vec3::NEG_Z * 20.0, ROCKET)
                        .with_radius(ROCKET_RADIUS)
                        .with_filter(HitFilter::mask(DUMMY)),
                    BlastOnHit::new(BURST),
                    yard.level,
                    Mesh3d::new(yard.round, Color(250, 220, 90)),
                    Transform::from_translation(from),
                ))
                .id();
            story.rockets.push(rocket);
        }
    }
    // A shot at the first barrel, along the shooter's forward.
    if on(GamepadButton::North, SHOT_ON) {
        for shooter in &shooters {
            commands
                .entity(shooter)
                .insert(Shoot::new(Damage::new(10.0), 4.0).with_filter(HitFilter::mask(BARREL)));
        }
    }
    // Everything whole again (the dead too: a barrel can go up once more).
    if pressed(GamepadButton::RightTrigger) {
        for (mut health, mesh, dummy) in &mut healths {
            let max = health.max;
            health.heal(max);
            if let (Some(mut mesh), true) = (mesh, dummy) {
                mesh.color = WHOLE;
            }
        }
    }
}

/// Counts the fuses down. When one runs out, its ball becomes a blast: the engine
/// applies it after this frame's `Update` and despawns the entity, ball and all.
fn burn_fuses(
    stats: Res<FrameStats>,
    yard: Res<Yard>,
    mut commands: Commands,
    mut story: ResMut<Story>,
    mut fuses: Query<(Entity, &mut Fuse)>,
) {
    for (bomb, mut fuse) in &mut fuses {
        fuse.0 = fuse.0.saturating_sub(1);
        if fuse.0 == 0 {
            commands
                .entity(bomb)
                .remove::<Fuse>()
                .insert(BOMB.owned_by(yard.owner));
            if story.bomb == Some(bomb) {
                story.lit = stats.frame;
            }
        }
    }
}

/// Turns the arms through their swings; each stays at the last turn.
fn swing(stats: Res<FrameStats>, mut arms: Query<(&Arm, &mut Transform)>) {
    for (arm, mut place) in &mut arms {
        if let Some(began) = arm.0 {
            let step = ((stats.frame - began) as usize).min(SWING.len() - 1);
            place.rotation = Quat::from_rotation_y(SWING[step].to_radians());
        }
    }
}

/// Reads what the engine says happened: colours what was hurt, leaves a burning patch
/// where the bomb went off, and keeps everything for the screen and the checks.
#[allow(clippy::too_many_arguments)]
fn record(
    stats: Res<FrameStats>,
    mut hits: MessageReader<HitLanded>,
    mut hurts: MessageReader<Hurt>,
    mut died: MessageReader<Died>,
    mut blasted: MessageReader<Blasted>,
    mut blast_hits: MessageReader<BlastHit>,
    mut story: ResMut<Story>,
    mut commands: Commands,
    mut meshes: Query<(&Health, &mut Mesh3d, Has<Dummy>)>,
    dummies: Query<(&Dummy, &Transform)>,
) {
    let frame = stats.frame;
    if frame == 1 {
        story.pushed_from = DUMMIES[4].1;
    }
    story.hits.extend(hits.read().map(|hit| (frame, *hit)));
    story.died.extend(died.read().map(|died| (frame, *died)));
    story
        .blast_hits
        .extend(blast_hits.read().map(|hit| (frame, *hit)));
    for hurt in hurts.read() {
        story.hurts.push((frame, *hurt));
        if let Ok((health, mut mesh, dummy)) = meshes.get_mut(hurt.target) {
            let left = (health.fraction() * 200.0) as u8;
            mesh.color = match (health.is_dead(), dummy) {
                (true, _) => Color(50, 45, 45),
                (false, true) => Color(240, 40 + left, 40 + left),
                // A barrel keeps its red until it is dead.
                (false, false) => mesh.color,
            };
        }
    }
    for blast in blasted.read() {
        story.blasted.push((frame, *blast));
        // What a blast leaves is the game's to say: where a bomb went off, a patch
        // burns on. (An entity with a `Blast` that is applied again and again.)
        if Some(blast.source) == story.bomb {
            let patch = commands
                .spawn((PATCH, Transform::from_translation(blast.centre)))
                .id();
            story.patch = Some(patch);
        }
    }
    // Before the bomb, where the dummy it will push stands.
    if story.lit == 0
        && let Some((_, place)) = dummies.iter().find(|(dummy, _)| dummy.0 == "5 m")
    {
        story.pushed_from = place.translation;
    }
}

/// Rewrites the lines of text ten times a second: what each dummy has taken.
fn hud(
    stats: Res<FrameStats>,
    story: Res<Story>,
    dummies: Query<(&Dummy, &Health)>,
    barrels: Query<&Health, With<Barrel>>,
    mut texts: Query<(&Hud, &mut Text)>,
) {
    if stats.frame % 6 != 0 {
        return;
    }
    let taken = |name: &str| {
        dummies
            .iter()
            .find(|(dummy, _)| dummy.0 == name)
            .map_or(0.0, |(_, health)| health.max - health.now)
    };
    let alive = barrels.iter().filter(|health| !health.is_dead()).count();
    for (line, mut text) in &mut texts {
        text.text = match line.0 {
            0 => format!(
                "BOMB  1M {:.0}  2M {:.0}  3M {:.0}  4M {:.0}  5M {:.0}  7M {:.0}   OWNER {:.0}  WALL {:.0}",
                taken("1 m"),
                taken("2 m"),
                taken("3 m"),
                taken("4 m"),
                taken("5 m"),
                taken("7 m"),
                taken("owner"),
                taken("sheltered"),
            ),
            1 => format!(
                "FIRE BLADE  HIT {:.1}  NEAR {:.1}  PROOF {:.1}  FAR {:.1}    PLAIN  HIT {:.1}  NEAR {:.1} {:.1}",
                taken("fire touched"),
                taken("fire near"),
                taken("fire proof"),
                taken("fire far"),
                taken("plain touched"),
                taken("plain near"),
                taken("plain other"),
            ),
            2 => format!(
                "ROCKETS  STRUCK {:.1}  BESIDE {:.1}  BY WALL {:.1}",
                taken("struck"),
                taken("beside"),
                taken("by wall"),
            ),
            _ => format!(
                "BARRELS LEFT {}  BYSTANDER {:.1}   BLASTS {}",
                alive,
                taken("bystander"),
                story.blasted.len(),
            ),
        };
    }
}

/// Runs once, at the start of frame `CHECK_FRAME`.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    dummies: Query<(Entity, &Dummy, &Health, &Transform)>,
    barrels: Query<(Entity, &Transform, &Health, &BlastOnDeath), With<Barrel>>,
    edges: Query<(Entity, &Edge)>,
    entities: Query<Entity>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let close = |a: f32, b: f32| (a - b).abs() < 0.02;
    let dummy = |name: &str| {
        dummies
            .iter()
            .find(|(_, dummy, ..)| dummy.0 == name)
            .map(|(entity, _, health, place)| (entity, health.max - health.now, place.translation))
    };
    let entity = |name: &str| dummy(name).map_or(Entity::PLACEHOLDER, |(entity, ..)| entity);
    let taken = |name: &str| dummy(name).map_or(-1.0, |(_, taken, _)| taken);
    // What `name` was hurt by, in order: the frame it was read on, how much, which kind.
    let hurts = |name: &str| -> Vec<(u32, f32, u8)> {
        story
            .hurts
            .iter()
            .filter(|(_, hurt)| hurt.target == entity(name))
            .map(|(frame, hurt)| (*frame, hurt.damage.amount, hurt.damage.kind))
            .collect()
    };
    let met = |name: &str| {
        story
            .hits
            .iter()
            .filter(|(_, hit)| hit.target == entity(name))
            .count()
    };
    // The blasts of one source, and what one of them did to `name`.
    let blasts_of = |source: Entity| -> Vec<(u32, Blasted)> {
        story
            .blasted
            .iter()
            .filter(|(_, blast)| blast.source == source)
            .copied()
            .collect()
    };
    let blast_on = |source: Entity, name: &str| {
        story
            .blast_hits
            .iter()
            .find(|(_, hit)| hit.source == source && hit.target == entity(name))
            .map(|(_, hit)| *hit)
    };
    let gone = |entity: Option<Entity>| entity.is_some_and(|entity| !entities.contains(entity));

    // The bomb.
    let bomb = story.bomb.unwrap_or(Entity::PLACEHOLDER);
    let by_bomb = |name: &str| blast_on(bomb, name);
    let rings = ["1 m", "2 m", "3 m", "4 m", "5 m"];
    let amounts: Vec<f32> = rings
        .iter()
        .map(|name| by_bomb(name).map_or(-1.0, |hit| hit.damage.amount))
        .collect();
    let bombs = blasts_of(bomb);
    println!(
        "frame {}: {} blasts, {} blast hits, {} hits, {} hurt, {} died; the bomb (blast put on \
         it in frame {}, read {:?}) took {:?}; taken now: 1 m {}, 7 m {}, owner {}, sheltered {}",
        stats.frame,
        story.blasted.len(),
        story.blast_hits.len(),
        story.hits.len(),
        story.hurts.len(),
        story.died.len(),
        story.lit,
        bombs.iter().map(|(frame, _)| *frame).collect::<Vec<_>>(),
        amounts,
        taken("1 m"),
        taken("7 m"),
        taken("owner"),
        taken("sheltered"),
    );
    t.check(
        "the bomb took 60, 48, 36, 24 and 12 from the dummies 1 to 5 metres from it",
        amounts
            .iter()
            .zip([60.0, 48.0, 36.0, 24.0, 12.0])
            .all(|(&amount, wanted)| close(amount, wanted)),
    );
    t.check(
        "each blast hit says how far the dummy was and the share it took for that",
        rings.iter().zip(1..).all(|(name, metres)| {
            by_bomb(name).is_some_and(|hit| {
                close(hit.distance, metres as f32)
                    && close(hit.share, 1.2 - 0.2 * metres as f32)
                    && hit.centre == BOMB_AT
                    && hit.damage.kind == kind::FIRE
            })
        }),
    );
    t.check(
        "the dummy 7 metres away was out of reach: never met, nothing taken",
        met("7 m") == 0 && taken("7 m") == 0.0,
    );
    t.check(
        "a wall sheltered the dummy 3 metres away behind it; the other at 3 metres took 36",
        met("sheltered") == 0 && taken("sheltered") == 0.0 && close(taken("3 m"), 36.0),
    );
    t.check(
        "the bomb's owner, 2 metres from it, was not hurt; the other at 2 metres took 48",
        met("owner") == 0 && taken("owner") == 0.0 && close(taken("2 m"), 48.0),
    );
    t.check(
        "it was applied once, in the frame the blast was put on it, to five; and its entity was gone",
        bombs.len() == 1
            && bombs[0].0 == story.lit + 1
            && bombs[0].1.hit == 5
            && bombs[0].1.attacker == entity("owner")
            && story.lit == BOMB_ON + FUSE - 1
            && gone(story.bomb),
    );
    t.check(
        "all five were hurt in that one frame",
        rings
            .iter()
            .all(|name| hurts(name).first().map(|hurt| hurt.0) == Some(story.lit + 1)),
    );
    // 6 metres a second at the middle, a fifth of it at 5 metres: 1.2, which a drag of
    // 8 carries 0.15 metres.
    let pushed = dummy("5 m").map_or(Vec3::ZERO, |(.., at)| at);
    let moved = pushed - story.pushed_from;
    let away = (story.pushed_from - BOMB_AT).normalize();
    println!(
        "the dummy at 5 m moved {:.4} m, {:.4} of it straight away from the bomb",
        moved.length(),
        moved.dot(away)
    );
    t.check(
        "the dummy 5 metres away was pushed 0.15 metres, straight away from the middle",
        (moved.length() - 0.15).abs() < 0.005 && moved.dot(away) > moved.length() * 0.999,
    );

    // The patch the bomb left.
    let patch = story.patch.unwrap_or(Entity::PLACEHOLDER);
    let burns = blasts_of(patch);
    let burn_frames: Vec<u32> = burns.iter().map(|(frame, _)| *frame).collect();
    let burned: Vec<(u32, f32, u8)> = hurts("1 m").into_iter().skip(1).collect();
    println!(
        "the patch burned on frames {burn_frames:?}; the dummy in it took {:?}",
        burned
    );
    t.check(
        "the patch the bomb left burned five times, half a second apart, the first at once",
        burns.len() == 5
            && burn_frames[0] == story.lit + 2
            && burn_frames.windows(2).all(|pair| pair[1] - pair[0] == 30)
            && burns.iter().all(|(_, blast)| blast.hit == 1),
    );
    t.check(
        "each time it took 3 from the dummy standing in it, and nothing from any other: 75 in all",
        burned.len() == 5
            && burned
                .iter()
                .all(|&(_, amount, kind)| amount == 3.0 && kind == kind::FIRE)
            && close(taken("1 m"), 75.0)
            && close(taken("owner"), 0.0)
            && close(taken("2 m"), 48.0),
    );
    t.check(
        "and was gone when its two seconds were over",
        gone(story.patch),
    );

    // The blades.
    let edge = |which: Edge| {
        edges
            .iter()
            .find(|(_, edge)| **edge == which)
            .map_or(Entity::PLACEHOLDER, |(entity, _)| entity)
    };
    let flames = blasts_of(edge(Edge::Burning));
    let flame = flames.first().map(|(_, blast)| *blast);
    let touched = hurts("fire touched");
    let contact = flame.map_or(Vec3::ZERO, |blast| blast.centre);
    let touched_at = DUMMIES[8].1;
    // What the fire does to a dummy of radius 0.3 at `at`, by its distance from the
    // point of contact.
    let fire_at = |at: Vec3| {
        let distance = (at.distance(contact) - 0.3).max(0.0);
        FLAME.share_at(distance).map_or(0.0, |share| 12.0 * share)
    };
    println!(
        "the burning blade touched at {:?}: the one it touched took {:?}, near {:?}, proof {:?}, \
         far {:?}; the plain blade: {:?}, {:?}, {:?}",
        contact,
        touched,
        hurts("fire near"),
        hurts("fire proof"),
        hurts("fire far"),
        hurts("plain touched"),
        hurts("plain near"),
        hurts("plain other"),
    );
    t.check(
        "the burning blade: its 10 and the whole 12 of the fire on the dummy it touched, in one frame",
        touched.len() == 2
            && touched[0].0 == touched[1].0
            && (touched[0].1, touched[0].2) == (10.0, kind::PHYSICAL)
            && (touched[1].1, touched[1].2) == (12.0, kind::FIRE)
            && (SWING_ON + 1..=SWING_ON + 4).contains(&touched[0].0),
    );
    t.check(
        "one blast, born at the point of contact (the blade's, in that dummy), for the arm that swung",
        flames.len() == 1
            && flame.is_some_and(|blast| blast.hit == 3)
            && contact.distance(touched_at) <= 0.3
            && contact.distance(FIRE_ARM) <= BLADE
            && story
                .hits
                .iter()
                .filter(|(_, hit)| hit.source == edge(Edge::Burning))
                .all(|(_, hit)| hit.attacker != hit.source),
    );
    let near = hurts("fire near");
    let proof = hurts("fire proof");
    t.check(
        "the dummy near it took the fire by its distance from there: between 4 and 8",
        near.len() == 1
            && close(near[0].1, fire_at(DUMMIES[9].1))
            && (4.0..8.0).contains(&near[0].1)
            && near[0].0 == touched[0].0,
    );
    t.check(
        "the one that resists fire took half of what its distance gives; the far one nothing",
        proof.len() == 1
            && close(proof[0].1, fire_at(DUMMIES[10].1) * 0.5)
            && (2.0..4.0).contains(&proof[0].1)
            && met("fire far") == 0,
    );
    t.check(
        "the plain blade: 10 on the dummy it touched, nothing round it, and no blast",
        hurts("plain touched")
            .iter()
            .map(|hurt| (hurt.1, hurt.2))
            .eq([(10.0, kind::PHYSICAL)])
            && met("plain near") == 0
            && met("plain other") == 0
            && blasts_of(edge(Edge::Plain)).is_empty(),
    );

    // The rockets.
    let rocket = |number: usize| story.rockets.get(number).copied();
    let first = blasts_of(rocket(0).unwrap_or(Entity::PLACEHOLDER));
    let second = blasts_of(rocket(1).unwrap_or(Entity::PLACEHOLDER));
    let struck = hurts("struck");
    println!(
        "rockets: the first burst at {:?}, struck took {:?}, beside {:?}; the second burst at \
         {:?}, by the wall {:?}",
        first.first().map(|(_, blast)| blast.centre),
        struck,
        hurts("beside"),
        second.first().map(|(_, blast)| blast.centre),
        hurts("by wall"),
    );
    t.check(
        "the rocket that met a dummy: its 8 and the whole 30 of one blast at the point of the hit",
        first.len() == 1
            && first[0].1.centre.distance(Vec3::new(9.0, 1.0, -2.5)) < 0.01
            && struck.len() == 2
            && struck[0].0 == struck[1].0
            && (struck[0].1, struck[0].2) == (8.0, kind::PHYSICAL)
            && (struck[1].1, struck[1].2) == (30.0, kind::FIRE),
    );
    // The dummy beside is 1.5 m to the side and 0.5 m further on: 1.081 m from the
    // point to its near side, so 0.64 of 30.
    t.check(
        "the dummy beside it took 19.19: 30 less what 1.08 metres of 3 takes off",
        hurts("beside").len() == 1 && close(hurts("beside")[0].1, 19.19),
    );
    // The wall's face is at −5; the ball's middle stops its radius short of it.
    let stop = Vec3::new(14.0, 1.0, BACKSTOP + ROCKET_RADIUS);
    t.check(
        "the rocket that met the wall burst there, its radius off the wall",
        second.len() == 1 && second[0].1.centre.distance(stop) < 0.01 && second[0].1.hit == 1,
    );
    t.check(
        "and took 21.35 from the dummy by the wall, 0.86 metres from there",
        hurts("by wall").len() == 1 && close(hurts("by wall")[0].1, 21.35),
    );
    t.check(
        "both rockets were despawned where they ended",
        gone(rocket(0)) && gone(rocket(1)) && story.rockets.len() == 2,
    );

    // The barrels, from left to right.
    let mut row: Vec<_> = barrels.iter().collect();
    row.sort_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x));
    let went: Vec<Vec<u32>> = row
        .iter()
        .map(|(barrel, ..)| blasts_of(*barrel).iter().map(|(frame, _)| *frame).collect())
        .collect();
    println!(
        "barrels: {} of them, each burst on frames {:?}; died {:?}; the bystander took {:?}",
        row.len(),
        went,
        story
            .died
            .iter()
            .map(|(frame, _)| *frame)
            .collect::<Vec<_>>(),
        hurts("bystander"),
    );
    t.check(
        "three barrels came from the level file with the health and the blast its properties give",
        row.len() == 3
            && row.iter().all(|(_, _, health, on_death)| {
                health.max == 10.0
                    && on_death.blast.radius == 2.5
                    && on_death.blast.damage
                        == Damage::new(30.0).of_kind(kind::FIRE).with_knock(4.0)
                    && on_death.blast.filter == BOTH
            }),
    );
    // The shot is fired after frame 240's `Update` and kills the first barrel then.
    // It bursts the frame after, and so on: read here a frame later each.
    t.check(
        "a shot killed the first; each burst the frame after it died, one frame after the other",
        went == [[SHOT_ON + 2], [SHOT_ON + 3], [SHOT_ON + 4]]
            && row.iter().all(|(_, _, health, _)| health.is_dead())
            && story
                .died
                .iter()
                .map(|(frame, died)| (*frame, died.entity))
                .eq(row
                    .iter()
                    .zip(1..)
                    .map(|(barrel, n)| (SHOT_ON + n, barrel.0))),
    );
    t.check(
        "the last took 12 from the bystander 1.5 metres from its side; the others did not reach",
        hurts("bystander")
            .iter()
            .map(|hurt| (hurt.0, hurt.2))
            .eq([(SHOT_ON + 4, kind::FIRE)])
            && close(taken("bystander"), 12.0),
    );
    t.check(
        "altogether 12 blasts: the bomb, its patch five times, one blade, two rockets, three barrels",
        story.blasted.len() == 12 && story.died.len() == 3,
    );
    t.check("something was drawn", stats.triangles > 100);
    t.report(); // the test runner stops here; press the buttons from now on
}
