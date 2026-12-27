//! Playground: things that hit, follow, walk, sound and come back, set up in Blender
//! alone.
//!
//! No component is chosen in this file for any object of the level. Every object says
//! what it does in its custom properties (`make-assets.py` writes them as Blender
//! would), and this program says once which names it understands ([`understand`]). The
//! families, from left to right:
//!
//! - **hits**: a machine (`PROP_Swinger`) swings a blade between two events of its
//!   animation; a guard with a head that takes twice the damage; a ram whose hit area is
//!   on for a stretch of time, and a crate it pushes. What is hit sounds, sparks and
//!   blinks; what dies groans, smokes and comes back at its place;
//! - **a character** with a size, a step, a jump, a pace that builds up, and the
//!   controller that drives it;
//! - **following**: the camera, a drone on a loose spring, and the camera of the 2D
//!   strip at the bottom of the screen;
//! - **touching**: thorns that hurt, a doorway that chimes, a dewdrop that heals.
//!
//! The text at the top shows the nearest object's properties as they were typed.
//!
//! Left stick: walk (Circle: run). Cross: jump. Square: the ram. (Keyboard, on the web
//! and in the PC's window: W A S D, V runs, Space jumps, C rams.)
//!
//! On the console and in the tests a script walks the hero past everything, and then
//! the checks run. In the PC's window and on the web page F1 (or "Play by itself")
//! starts it.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::GamepadButton;
use bevy_math::{Quat, Vec2, Vec3};
use bevy_ps2::{
    Action, ActionState, Actions, AnimationEvents, AnimationPlayer, Binding, Blast, BurstOnEvent,
    BurstOnHit, Camera2d, Camera3d, Character, CharacterState, ClearColor, Clock, Collider, Color,
    Controllers, DespawnWhenFinished, Display, DisplaySettings, Emitter, FaceMovement, Field,
    FlashOnHit, Follow2d, FollowCamera, FrameStats, Ground, GroundProbe, HitLanded, Hitbox,
    HitboxWindow, Hurtbox, Mesh3d, Meshes, Momentum, MoveFromAction, MoveIntent, MoveRelativeTo,
    Parallax, PlayerInput, Port, Properties, PropertyApp, Ps2Plugin, Quad, Recording, Region,
    Scenes, SoundOnEnter, SoundOnEvent, SoundOnHit, Spread, SpringFollow, Text, Value, WalkOn,
};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_rt::{println, test::Checks};
// What a hit, a death and a touch mean is the game's: rules from the library beside the
// engine, each with properties of its own.
use rules::{
    BurstOnDeath, BurstOnDeathPlugin, ComeBack, ComeBackPlugin, Died, HealOnTouchPlugin, Health,
    HealthPlugin, HurtScalePlugin, KnockPlugin, SoundOnDeath, SoundOnDeathPlugin,
};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 225);
const WHITE: Color = Color(255, 255, 255);
const MOVE: Action = Action(0);
const RUN: Action = Action(1);
const JUMP: Action = Action(2);
const RAM: Action = Action(3);
/// The ram goes by itself every this many frames.
const RAM_EVERY: u32 = 90;

fn main() {
    println!("playground");
    let mut app = App::new();
    // One step per TV frame at 60 Hz: the same story on every machine.
    app.insert_resource(DisplaySettings {
        region: Some(Region::Ntsc),
        clock: Clock::Frame,
        ..DisplaySettings::default()
    })
    .add_plugins(Ps2Plugin)
    .add_plugins((
        HealthPlugin,
        HurtScalePlugin,
        KnockPlugin,
        SoundOnDeathPlugin,
        BurstOnDeathPlugin,
        ComeBackPlugin,
        HealOnTouchPlugin,
    ))
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .add_systems(Startup, setup)
    .add_systems(
        Update,
        (tell, animate, ram, walk, near, record, checks).chain(),
    );
    understand(&mut app);
    app.run();
}

/// Every property this game gives a meaning to. A property that names another object
/// of the scene, or a file, is registered with `property_in_scene`.
fn understand(app: &mut App) {
    // Hits, and what answers them.
    app.property::<Collider>("Collider")
        .property_in_scene::<Hurtbox>("Hurtbox")
        .property_in_scene::<Hitbox>("Hitbox")
        .property::<HitboxWindow>("HitboxWindow")
        .property_in_scene::<SoundOnHit>("SoundOnHit")
        .property_in_scene::<BurstOnHit>("BurstOnHit")
        .property_in_scene::<FlashOnHit>("FlashOnHit")
        .property_in_scene::<SoundOnEvent>("SoundOnEvent")
        .property_in_scene::<BurstOnEvent>("BurstOnEvent")
        .property_in_scene::<SoundOnEnter>("SoundOnEnter")
        .property::<DespawnWhenFinished<Emitter>>("DespawnWhenFinished")
        .property::<Blast>("Blast");
    // A character.
    app.property::<Character>("Character")
        .property::<MoveIntent>("MoveIntent")
        .property::<FaceMovement>("FaceMovement")
        .property::<Momentum>("Momentum")
        .property::<PlayerInput>("Player")
        .property_in_scene::<MoveRelativeTo>("MoveRelativeTo")
        .property_in_scene::<WalkOn>("WalkOn");
    // Following, and feeling for the ground.
    app.property_in_scene::<FollowCamera>("FollowCamera")
        .property_in_scene::<SpringFollow>("Follow")
        .property_in_scene::<Follow2d>("Follow2d")
        .property::<GroundProbe>("GroundProbe");
    // The rules library's: each file registers and describes its own.
    rules::health::properties(app);
    rules::part::properties(app);
    rules::knock::properties(app);
    rules::death::properties(app);
    rules::pickup::properties(app);
    rules::revive::properties(app);
    // And one of this game's own: a particle emitter of a colour.
    app.property_with("Puff", puff)
        .describe(
            Field::color("Puff", WHITE)
                .group("Effects")
                .on("an empty")
                .about("A particle emitter of this colour, for the bursts that name it."),
        )
        .describe(
            Field::whole("PuffNow", 0)
                .range(0.0, 64.0)
                .group("Effects")
                .companion_of("Puff")
                .about("This many particles at once when the object appears."),
        );
}

/// `Puff`: an emitter that only bursts, fading from the property's colour.
fn puff(value: &Value, all: &Properties) -> Option<Emitter> {
    let mut emitter = Emitter::new_3d(64);
    emitter.rate = 0.0;
    emitter.velocity = Vec3::Y * 2.0;
    emitter.spread = Spread::Cone(60.0);
    emitter.lifetime = (0.4, 0.5);
    emitter.gravity = Vec3::Y * -4.0;
    emitter.size = (0.14, 0.04);
    emitter.color(value.color()?, Color(30, 25, 25));
    emitter.burst(all.number("PuffNow").unwrap_or(0.0) as u32);
    Some(emitter)
}

/// A line of the text at the top.
#[derive(Component)]
struct Hud;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Meshes>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut actions: ResMut<Actions>,
) {
    // Two levels in memory: the hero's `WalkOn` says that it walks on its own.
    for name in ["Playground", "Annexe"] {
        let level = match scenes.load_level(name, &mut display, &mut meshes) {
            Ok(level) => level,
            Err(error) => panic!("could not load the level {name}: {error:?}"),
        };
        scenes.spawn(level, &mut commands);
    }
    actions.bind(MOVE, Binding::LeftStick);
    actions.bind(MOVE, Binding::Dpad);
    actions.bind(RUN, Binding::Button(GamepadButton::East));
    actions.bind(JUMP, Binding::Button(GamepadButton::South));
    actions.bind(RAM, Binding::Button(GamepadButton::West));

    let top = display.screen.height as f32 / 2.0;
    commands.spawn((
        Hud,
        Parallax::FIXED,
        Text::new("", 1, WHITE),
        Transform::from_xyz(-160.0, 0.0, 2.0),
    ));
    // The strip: a row of marks in the 2D world, 16 pixels apart, and a pointer that
    // stays in the middle of the screen.
    for mark in -30..=30_i32 {
        let tall = if mark % 5 == 0 { 16.0 } else { 8.0 };
        commands.spawn((
            Quad {
                size: Vec2::new(2.0, tall),
                color: WHITE,
            },
            Transform::from_xyz(mark as f32 * 16.0, 24.0 - top, 1.0),
        ));
    }
    commands.spawn((
        Quad {
            size: Vec2::new(4.0, 20.0),
            color: Color(230, 70, 60),
        },
        Parallax::FIXED,
        Transform::from_xyz(0.0, 24.0 - top, 2.0),
    ));
}

/// An object's properties in one text, as they were typed.
fn typed(properties: &Properties, between: &str) -> String {
    let mut text = String::new();
    for (name, value) in &properties.0 {
        if !text.is_empty() {
            text.push_str(between);
        }
        match value {
            Value::Number(number) => text.push_str(&format!("{name} = {number}")),
            Value::Text(words) => text.push_str(&format!("{name} = {words}")),
        }
    }
    text
}

/// Prints what every object was given in Blender, as it arrives.
fn tell(new: Query<(&Name, &Properties), Added<Properties>>, mut story: ResMut<Story>) {
    for (name, properties) in &new {
        println!("  {name}: {}", typed(properties, ", "));
        story.typed += properties.0.len();
    }
}

/// Starts the animation of whatever arrived with one, and has its events sent. (There
/// is no property for this: when a figure moves is the game's to say.)
fn animate(
    mut players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    scenes: Res<Scenes>,
    mut commands: Commands,
) {
    for (entity, mut player) in &mut players {
        if let Some(swing) = scenes.animation(player.scene(), "Swing") {
            player.play(swing);
            player.repeat = true;
            commands.entity(entity).insert(AnimationEvents::default());
        }
    }
}

/// Starts every hit area that is on for a stretch of time: every second and a half, and
/// when the player asks.
fn ram(
    stats: Res<FrameStats>,
    heroes: Query<&ActionState, With<Character>>,
    mut windows: Query<&mut HitboxWindow>,
    mut story: ResMut<Story>,
) {
    let asked = heroes.iter().any(|actions| actions.just_pressed(RAM));
    if !stats.frame.is_multiple_of(RAM_EVERY) && !asked {
        return;
    }
    for mut window in windows.iter_mut().filter(|window| window.to > 0.0) {
        window.start();
        story.rammed.push(stats.frame);
    }
}

/// What the script has the hero do.
#[derive(Clone, Copy)]
enum Step {
    /// Walk to this x and z.
    Go(f32, f32),
    /// Push that way for this many frames.
    Push(f32, f32, u32),
    /// Jump, wishing for nothing more, and wait for this many frames.
    Hop(u32),
    /// Stand for this many frames.
    Wait(u32),
    /// The stick of the controller pushed up for this many frames: nothing but the
    /// hero's `Player` property moves it.
    Stick(u32),
}

const SCRIPT: [Step; 17] = [
    Step::Wait(30),
    // A look at the machine and the ram, and back.
    Step::Go(-5.2, 0.8),
    Step::Wait(90),
    Step::Go(0.6, 2.0),
    // Up on the kerb and down again, then against the wall and round it.
    Step::Go(2.6, 2.0),
    Step::Go(4.2, 2.0),
    Step::Push(1.0, 0.0, 40),
    Step::Go(4.4, 3.8),
    // The thorns, the doorway, and a hop under the roof.
    Step::Go(6.4, 3.6),
    Step::Go(9.0, 3.6),
    Step::Wait(30),
    Step::Hop(60),
    // The dewdrop, and a hop with a run-up in the open.
    Step::Go(12.0, 3.6),
    Step::Hop(60),
    Step::Wait(120),
    Step::Stick(40),
    Step::Wait(180),
];

/// Walks the hero by the script; then, or when nobody runs it, by the controller.
#[allow(clippy::type_complexity)]
fn walk(
    mut heroes: Query<
        (
            Entity,
            &GlobalTransform,
            &mut MoveIntent,
            Option<&MoveRelativeTo>,
            Has<MoveFromAction>,
        ),
        With<Character>,
    >,
    places: Query<&GlobalTransform>,
    mut controllers: ResMut<Controllers>,
    mut story: ResMut<Story>,
    mut commands: Commands,
) {
    let Ok((hero, at, mut intent, eye, by_hand)) = heroes.single_mut() else {
        return;
    };
    let step = SCRIPT.get(story.step).copied();
    let step = step.filter(|_| bevy_ps2::self_play());
    // The stick and the buttons make the intent: at the script's last steps, and
    // always for a player.
    let hand = matches!(step, None | Some(Step::Stick(_)));
    if hand != by_hand {
        if hand {
            let from = MoveFromAction::new(MOVE).run(RUN).jump(JUMP).buffer(0.15);
            commands.entity(hero).insert(from);
        } else {
            commands.entity(hero).remove::<MoveFromAction>();
        }
    }
    let Some(step) = step else {
        return;
    };
    let first = story.waited == 0;
    let mut way = Vec3::ZERO;
    let done = match step {
        Step::Go(x, z) => {
            way = Vec3::new(x, 0.0, z) - at.translation().with_y(0.0);
            // (It gives up after five seconds, so that the checks can say what is wrong.)
            way.length() < 0.2 || story.waited > 300
        }
        Step::Push(x, z, frames) => {
            way = Vec3::new(x, 0.0, z);
            story.waited + 1 >= frames
        }
        Step::Hop(frames) => {
            intent.jump = first;
            story.waited + 1 >= frames
        }
        Step::Wait(frames) => story.waited + 1 >= frames,
        Step::Stick(frames) => {
            if first {
                let up = Recording::new().stick(0.0, 1.0, frames);
                controllers.play(Port::ONE, up);
            }
            // (Two frames more: the recording begins in the next one.)
            story.waited + 1 >= frames + 2
        }
    };
    // The wish is the stick's: forwards is away from what `MoveRelativeTo` names.
    if !hand {
        let eye = eye.and_then(|eye| places.get(eye.0).ok());
        let forwards = (eye.map_or(Quat::IDENTITY, |eye| eye.rotation()) * Vec3::NEG_Z)
            .with_y(0.0)
            .normalize_or_zero();
        let right = Vec3::new(-forwards.z, 0.0, forwards.x);
        let wish = Vec2::new(way.dot(right), way.dot(forwards));
        intent.wish = wish.normalize_or_zero();
    }
    story.waited += 1;
    if done {
        (story.step, story.waited) = (story.step + 1, 0);
    }
}

/// Shows the properties of the object nearest to the hero.
fn near(
    stats: Res<FrameStats>,
    heroes: Query<(Entity, &GlobalTransform), With<Character>>,
    objects: Query<(Entity, &Name, &GlobalTransform, &Properties)>,
    mut texts: Query<(&mut Text, &mut Transform), With<Hud>>,
    display: Res<Display>,
) {
    if !stats.frame.is_multiple_of(10) {
        return;
    }
    let (Ok((hero, here)), Ok((mut text, mut middle))) = (heroes.single(), texts.single_mut())
    else {
        return;
    };
    let far = |at: &GlobalTransform| (at.translation() - here.translation()).length_squared();
    let nearest = objects
        .iter()
        // (Not what is only solid, nor the drone, which is always near.)
        .filter(|(entity, _, _, said)| {
            *entity != hero && !said.has("ColliderMarker") && !said.has("Follow")
        })
        .min_by(|a, b| far(a.2).total_cmp(&far(b.2)));
    if let Some((_, name, _, said)) = nearest {
        text.text = format!("{name}\n{}", typed(said, "\n"));
        // (A text is placed by its middle: the first line stays where it is.)
        let lines = text.text.split('\n').count() as f32;
        middle.translation.y = display.screen.height as f32 / 2.0 - 16.0 - 4.0 * lines;
    }
}

/// What has happened so far, for the script and the checks.
#[derive(Resource, Default)]
struct Story {
    step: usize,
    waited: u32,
    typed: usize,
    rammed: Vec<u32>,
    reported: bool,
    hits: Vec<(u32, HitLanded)>,
    died: Vec<(u32, Entity)>,
    /// The frames the ram's hit area was on.
    ram_on: Vec<u32>,
    /// The frames the guard's box was white.
    white: Vec<u32>,
    /// Where the guard and the crate were on the frame before each came back, and then.
    back: Vec<(Entity, u32, Vec3, Vec3)>,
    last: Vec<(Entity, u32, Vec3)>,
    /// The hero: its height on the kerb, how far right it came at the wall, how high it
    /// hopped under the roof and in the open, its least and last health.
    kerb: f32,
    wall: f32,
    hops: [f32; 2],
    health: (f32, f32),
    /// The most speed it gained in a frame, and lost, on the ground and in the air.
    gained: f32,
    lost: [f32; 2],
    velocity: Vec3,
    air: bool,
    /// The most it turned in a frame, in radians.
    turned: f32,
    facing: Vec3,
    /// How far the drone swung past its place while the hero stood.
    swung: f32,
    /// Where the hero was when the stick went up, and the way it then went.
    stick_from: Option<Vec3>,
    /// The strip's camera: the most it moved in a frame, and how far it got.
    scrolled: f32,
    reach: f32,
    strip: f32,
    crackers: Option<u32>,
}

/// Looks at what the properties did.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn record(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut hits: MessageReader<HitLanded>,
    mut died: MessageReader<Died>,
    named: Query<(Entity, &Name)>,
    places: Query<&GlobalTransform>,
    boxes: Query<&Mesh3d>,
    windows: Query<(&HitboxWindow, &Hitbox)>,
    heroes: Query<(Option<&Momentum>, &Health, &CharacterState), With<Character>>,
    backs: Query<(Entity, &ComeBack)>,
    strip: Res<Camera2d>,
) {
    let frame = stats.frame;
    let story = &mut *story;
    story.hits.extend(hits.read().map(|hit| (frame, *hit)));
    story
        .died
        .extend(died.read().map(|died| (frame, died.entity)));
    let find = |name: &str| {
        let found = named.iter().find(|(_, has)| has.as_str() == name);
        found.map(|(entity, _)| entity)
    };
    let place = |entity: Entity| places.get(entity).map_or(Vec3::ZERO, |at| at.translation());
    if windows
        .iter()
        .any(|(window, area)| window.to > 0.0 && area.active)
    {
        story.ram_on.push(frame);
    }
    if let Some(mesh) = find("Guard").and_then(|guard| boxes.get(guard).ok())
        && mesh.color == WHITE
    {
        story.white.push(frame);
    }
    for (entity, back) in &backs {
        let here = place(entity);
        match story.last.iter_mut().find(|(who, ..)| *who == entity) {
            Some((_, times, was)) => {
                if *times != back.times {
                    story.back.push((entity, frame, *was, here));
                }
                (*times, *was) = (back.times, here);
            }
            None => story.last.push((entity, back.times, here)),
        }
    }
    if find("Firecracker").is_none() && frame > 5 {
        story.crackers.get_or_insert(frame);
    }
    let moved = (strip.position.x - story.strip).abs();
    story.scrolled = story.scrolled.max(moved);
    story.strip = strip.position.x;
    story.reach = story.reach.max(moved.max(strip.position.x.abs()));

    // The hero.
    let (Some(hero), Ok((momentum, health, state))) = (find("Hero"), heroes.single()) else {
        return;
    };
    let at = place(hero);
    let air = matches!(state, CharacterState::Rising | CharacterState::Falling);
    let velocity = momentum.map_or(Vec3::ZERO, |momentum| momentum.velocity);
    let change = velocity.length() - story.velocity.length();
    if change > 0.0 {
        story.gained = story.gained.max(change);
    } else {
        // (What counts is where its feet were before this step.)
        let lost = &mut story.lost[usize::from(story.air)];
        *lost = lost.max(-change);
    }
    (story.velocity, story.air) = (velocity, air);
    let facing = places
        .get(hero)
        .map_or(Vec3::Z, |at| at.rotation() * Vec3::NEG_Z);
    if story.facing != Vec3::ZERO {
        story.turned = story.turned.max(facing.angle_between(story.facing));
    }
    story.facing = facing;
    if story.health == (0.0, 0.0) {
        story.health.0 = health.now;
    }
    story.health = (story.health.0.min(health.now), health.now);
    // (By the step of [`SCRIPT`] it is at.)
    match story.step {
        4 | 5 => story.kerb = story.kerb.max(at.y),
        6 => story.wall = story.wall.max(at.x),
        11 => story.hops[0] = story.hops[0].max(at.y),
        13 | 14 => {
            story.hops[1] = story.hops[1].max(at.y);
            // Landed and standing: the drone comes to its place, swings past it and
            // settles.
            if let Some(drone) = find("Drone") {
                let past = place(drone).x - (at.x - 0.8);
                story.swung = story.swung.max(past);
            }
        }
        15 => {
            story.stick_from.get_or_insert(at);
        }
        _ => {}
    }
}

/// Runs once, when the script is over.
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::type_complexity
)]
fn checks(
    mut story: ResMut<Story>,
    named: Query<(Entity, &Name)>,
    places: Query<&GlobalTransform>,
    sounds: Query<(
        Option<&SoundOnHit>,
        Option<&SoundOnEvent>,
        Option<&SoundOnEnter>,
        Option<&SoundOnDeath>,
    )>,
    bursts: Query<(
        Option<&BurstOnHit>,
        Option<&BurstOnEvent>,
        Option<&BurstOnDeath>,
    )>,
    grounds: Query<&Ground>,
    cameras: Query<Entity, With<Camera3d>>,
    drones: Query<&SpringFollow>,
) {
    if story.reported || story.step < SCRIPT.len() || !bevy_ps2::self_play() {
        return;
    }
    story.reported = true;
    let find = |name: &str| {
        let found = named.iter().find(|(_, has)| has.as_str() == name);
        found.map_or(Entity::PLACEHOLDER, |(entity, _)| entity)
    };
    let place = |name: &str| {
        places
            .get(find(name))
            .map_or(Vec3::NAN, |at| at.translation())
    };
    let of = |name: &str| sounds.get(find(name)).unwrap_or_default();
    let burst = |name: &str| bursts.get(find(name)).unwrap_or_default();
    let near = |a: f32, b: f32, by: f32| (a - b).abs() <= by;

    let (guard, head, crate_) = (find("Guard"), find("Head"), find("Crate"));
    let on = |target: Entity| {
        let hits = story
            .hits
            .iter()
            .filter(move |(_, hit)| hit.target == target);
        hits.collect::<Vec<_>>()
    };
    let (cuts, blows) = (on(guard), on(crate_));
    let deaths = |who: Entity| {
        story
            .died
            .iter()
            .filter(move |(_, dead)| *dead == who)
            .count()
    };
    let back = |who: Entity| story.back.iter().filter(move |(back, ..)| *back == who);
    println!(
        "{} properties; {} cuts, {} blows, deaths {} and {}; ram started {:?}, on {} frames; \
         white {} frames; back {:?}",
        story.typed,
        cuts.len(),
        blows.len(),
        deaths(guard),
        deaths(crate_),
        story.rammed,
        story.ram_on.len(),
        story.white.len(),
        story.back,
    );
    println!(
        "memory: {} KB of heap at its peak",
        ps2_rt::heap::peak() / 1024
    );
    println!(
        "kerb {} wall {} hops {:?} health {:?} gained {} lost {:?} turned {} swung {} scrolled {} \
         reach {} cracker gone {:?} drone {:?}",
        story.kerb,
        story.wall,
        story.hops,
        story.health,
        story.gained,
        story.lost,
        story.turned,
        story.swung,
        story.scrolled,
        story.reach,
        story.crackers,
        drones.iter().next(),
    );

    let mut t = Checks::new();
    // Hits.
    t.check(
        "the blade met the guard's head, a part of the guard, and never its own machine",
        cuts.len() >= 3
            && cuts.iter().all(|(_, hit)| {
                hit.collider == head && hit.attacker == find("Swinger") && hit.damage.kind == 0
            })
            && on(find("Swinger")).is_empty(),
    );
    t.check(
        "its 2 of damage counted twice there: the third cut killed a guard with 10",
        story
            .died
            .iter()
            .find(|(_, who)| *who == guard)
            .is_some_and(|(died, _)| cuts.iter().filter(|(hit, _)| hit <= died).count() == 3),
    );
    let first = story.rammed.get(1).copied().unwrap_or(0);
    let on_for = |from: u32, to: u32| (from..=to).all(|frame| story.ram_on.contains(&frame));
    t.check(
        "the ram's hit area was on from 0.2 to 0.5 seconds after each start",
        on_for(first + 14, first + 28)
            && !story.ram_on.contains(&(first + 10))
            && !story.ram_on.contains(&(first + 32)),
    );
    t.check(
        "it is a box, and its blows are of kind 1 with 1 of damage",
        !blows.is_empty()
            && blows
                .iter()
                .all(|(_, hit)| hit.damage.kind == 1 && hit.damage.amount == 1.0),
    );
    let pushed = back(crate_).next().map(|(_, _, was, _)| *was);
    t.check(
        "the knock of 1.5 pushed the crate away, a fifth of a metre a blow",
        pushed.is_some_and(|was| {
            near(was.z, -3.0 - 3.0 * 1.5 / 8.0, 0.05) && near(was.x, -3.5, 0.02)
        }),
    );
    // Reactions.
    t.check(
        "the guard sounded and sparked at every cut, and blinked white for 0.15 seconds",
        of("Guard")
            .0
            .is_some_and(|sound| sound.played == cuts.len() as u32 && sound.cue.volume == 160)
            && burst("Guard")
                .0
                .is_some_and(|burst| burst.bursts == cuts.len() as u32 && burst.count == 6)
            && near(
                story.white.len() as f32,
                9.0 * cuts.len() as f32,
                2.0 * cuts.len() as f32,
            ),
    );
    t.check(
        "each swing swished, and dust flew at the blade's tip: events of the machine's animation",
        of("Arm")
            .1
            .is_some_and(|sound| sound.played >= cuts.len() as u32 && sound.cue.volume == 120)
            && burst("Tip")
                .1
                .is_some_and(|burst| burst.bursts >= cuts.len() as u32 && burst.count == 3),
    );
    t.check(
        "it groaned and smoked at each death",
        of("Guard")
            .3
            .is_some_and(|sound| sound.played as usize == deaths(guard) && sound.played > 0)
            && burst("Guard")
                .2
                .is_some_and(|burst| burst.bursts as usize == deaths(guard)),
    );
    t.check(
        "the firecracker was removed once its particles were gone",
        story.crackers.is_some_and(|gone| (24..=40).contains(&gone)),
    );
    // Coming back.
    let stood_up = |who: Entity, post: &str, seconds: f32| {
        let died = story.died.iter().find(|(_, dead)| *dead == who);
        died.zip(back(who).next())
            .is_some_and(|((died, _), (_, up, was, now))| {
                let post = place(post);
                near((up - died) as f32, seconds * 60.0, 3.0)
                    && (*was - post).length() > 0.05
                    && (*now - post).length() < 0.001
            })
    };
    t.check(
        "the guard came back at its post a second after it died, the crate after half a second",
        stood_up(guard, "GuardPost", 1.0) && stood_up(crate_, "CrateSpot", 0.5),
    );
    // The character.
    t.check(
        "the hero stepped up on the kerb of 0.4 metres (its Step is 0.45)",
        near(story.kerb, 0.4, 0.01),
    );
    t.check(
        "the wall stopped it a quarter of a metre off, its Radius",
        near(story.wall, 4.75, 0.02),
    );
    t.check(
        "under the roof its head stopped the jump: 2.2 metres less its Height of 1.6",
        near(story.hops[0], 0.6, 0.05),
    );
    t.check(
        "in the open a Jump of 6 carried it 0.9 metres up",
        near(story.hops[1], 0.9, 0.06),
    );
    t.check(
        "its pace built up by 12 and fell by 18 metres a second each second, in the air by 0.3 of it",
        near(story.gained, 12.0 / 60.0, 0.005)
            && near(story.lost[0], 18.0 / 60.0, 0.005)
            && near(story.lost[1], 0.3 * 18.0 / 60.0, 0.005),
    );
    t.check(
        "it turned the way it went, 6 radians a second at most",
        near(story.turned, 6.0 / 60.0, 0.005),
    );
    let stick = story
        .stick_from
        .map_or(Vec3::ZERO, |from| place("Hero") - from);
    let away = (place("Hero") - place("Camera")).with_y(0.0);
    t.check(
        "the stick of controller 1, pushed up, moved it away from the camera",
        stick.length() > 1.0 && stick.with_y(0.0).angle_between(away) < 0.1,
    );
    // Touching.
    t.check(
        "the thorns hurt it, and the dewdrop gave 2 back and was gone",
        story.health.0 < 5.0
            && near(story.health.1, (story.health.0 + 2.0).min(5.0), 0.001)
            && find("Dew") == Entity::PLACEHOLDER,
    );
    t.check(
        "the doorway chimed once, when it went through",
        of("Doorway")
            .2
            .is_some_and(|chime| chime.played == 1 && chime.cue.volume == 140),
    );
    // Following.
    let eye = place("Camera") - place("Hero");
    t.check(
        "the camera stands 6 metres from it and 3 above",
        near(eye.with_y(0.0).length(), 6.0, 0.1)
            && near(eye.y, 3.0, 0.1)
            && cameras.single().ok() == Some(find("Camera")),
    );
    let beside = place("Drone") - place("Hero");
    t.check(
        "the drone swung past its place on its loose spring, and settled there",
        story.swung > 0.1 && (beside - Vec3::new(-0.8, 1.9, 0.4)).length() < 0.15,
    );
    let below = |name: &str| grounds.get(find(name)).ok().copied().unwrap_or_default();
    t.check(
        "it knows how high it is, and the boulder that it is 0.7 metres in the ground",
        below("Drone").found
            && near(below("Drone").distance, place("Drone").y, 0.05)
            && below("Boulder").found
            && near(below("Boulder").distance, -0.7, 0.001),
    );
    t.check(
        "the strip's camera went after its pin at 30 pixels a second, never faster",
        near(story.scrolled, 0.5, 0.01) && story.reach > 20.0,
    );
    t.finish();
}
