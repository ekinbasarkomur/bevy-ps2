//! Reactions: things that sound, spark, blink, are pushed and vanish when something
//! happens to them, all by components. No system here plays a sound, starts a
//! particle or despawns anything: the game spawns things with what they should do, and
//! swings and fires.
//!
//! - **the blade** (middle): an arm the game turns, with a [`Hitbox`] on its blade and
//!   a [`SoundOnHit`] *as attacker*: it rings for every hit it lands. In its arc:
//!   - *front*: at each hit it thuds ([`SoundOnHit`], a little higher or lower each
//!     time), throws sparks from the point of the hit ([`BurstOnHit`]) and blinks white
//!     ([`FlashOnHit`]; so does its hat, another entity that names it). The third hit
//!     kills it: a groan ([`SoundOnDeath`]), smoke ([`BurstOnDeath`]), and half a
//!     second later it is gone ([`DespawnOnDeath`]);
//!   - *fussy*: the same three reactions, each with a condition ([`HitWhen`]): only
//!     fire, only 50 damage or more. The blade's three cuts do nothing to it; the one
//!     ball of fire from the muzzle behind does all three.
//! - **the lane** (right): a ball from a muzzle ([`Launch`]) hits a dummy that is
//!   pushed back by the ball's knock and comes to rest half a metre on
//!   ([`KnockOnHit`]).
//! - **the walker** (near): a figure from Blender's pipeline (`CH_Walker`, made by
//!   `make-assets.py`) whose "Walk" animation has the events `StepL` and `StepR`. Each
//!   plays a step ([`SoundOnEvent`]) and puffs dust at that foot ([`BurstOnEvent`]). On
//!   its way it passes a post with a trigger round it, which chimes ([`SoundOnEnter`]).
//! - **what removes itself** (left): a sound at a place and a crate with a [`Delay`],
//!   each with [`DespawnWhenFinished`]; a second crate without it stays.
//!
//! Square: the blade swings. Cross: the muzzles fire. (C and F on a keyboard.)
//!
//! On the console and in the tests, for the first [`CHECK_FRAME`] frames a script
//! swings and fires, so that the automatic checks see the same thing on every machine.
#![no_std]
extern crate alloc;
use alloc::{format, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Quat, Vec3};
use bevy_ps2::{
    AnimationEvent, AnimationEvents, AnimationPlayer, Audio, BurstOnEvent, BurstOnHit, Camera3d,
    ClearColor, Clock, Collider, Color, Cue, Damage, Delay, DespawnWhenFinished, Display,
    DisplaySettings, Emitter, FlashOnHit, FrameStats, HitFilter, HitLanded, HitWhen, Hitbox,
    Launch, Magazine, Mesh, Mesh3d, Meshes, OverlapStarted, Projectile, Ps2Plugin, Region, Scenes,
    Sound, SoundEmitter, SoundOnEnter, SoundOnEvent, SoundOnHit, Spread, Text,
};
use bevy_transform::components::{GlobalTransform, Transform};
use core::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2};
use ps2_rt::{println, test::Checks};
// Health, what a death does and the push of a hit are rules of the game's, from the
// library beside the engine. The reactions to a hit, an animation event and a trigger
// are the engine's.
use rules::{
    BurstOnDeath, BurstOnDeathPlugin, DespawnOnDeath, DespawnOnDeathPlugin, Died, Health,
    HealthPlugin, KnockOnHit, KnockPlugin, SoundOnDeath, SoundOnDeathPlugin,
};

ps2_rt::entry!(main);

const SKY: Color = Color(150, 190, 225);
const WHITE: Color = Color(255, 255, 255);
/// What a collider is, one bit each: the `layers` of [`Collider`].
const DUMMY: u16 = 2;
const WALKER: u16 = 4;
/// A kind of damage: the game's own number.
const FIRE: u8 = 1;
/// What the blade does, and the two balls.
const SLASH: Damage = Damage::new(10.0);
const BALL: Damage = Damage::new(10.0).with_knock(4.0);
const FIREBALL: Damage = Damage::new(60.0).of_kind(FIRE);
/// The height of the arm, where the blade swings.
const SHOULDER: f32 = 1.2;
const BLADE: f32 = 1.2;
const DUMMY_RADIUS: f32 = 0.3;
/// The two dummies in the blade's arc, a metre from the arm: straight ahead, and 45
/// degrees to the right.
const FRONT: Vec3 = Vec3::new(0.0, SHOULDER, -1.0);
const FUSSY: Vec3 = Vec3::new(FRAC_1_SQRT_2, SHOULDER, -FRAC_1_SQRT_2);
/// The lane: its muzzle, and the dummy the ball pushes.
const LANE_MUZZLE: Vec3 = Vec3::new(2.5, 1.0, 1.5);
const PUSHED: Vec3 = Vec3::new(2.5, 1.0, -3.0);
/// The muzzle that fires the ball of fire at the fussy dummy.
const FIRE_MUZZLE: Vec3 = Vec3::new(FUSSY.x, SHOULDER, 2.0);
/// The walker's way: from here along +x, at this many metres a second; and the post
/// it passes.
const WALK_FROM: Vec3 = Vec3::new(-4.0, 0.0, 2.8);
const WALK_SPEED: f32 = 1.5;
const POST: Vec3 = Vec3::new(-1.5, 0.9, 2.8);
/// How long the flash is, and how long the dead stay.
const FLASH: f32 = 0.125;
const STAY: f32 = 0.5;
/// Particles of each burst.
const SPARKS: u32 = 8;
const SMOKE: u32 = 12;
const DUST: u32 = 4;
/// The blade's swing: from −75 degrees (to the right) 15 degrees a frame for 10
/// frames, with its hit area on; then it rests where it began.
const SWING_FROM: f32 = -75.0;
const SWING_STEP: f32 = 15.0;
const SWING_FRAMES: u32 = 10;
/// The script: the frames the blade swings on, and the ones the muzzles fire on.
const SWING_AT: [u32; 3] = [30, 90, 150];
const LANE_AT: u32 = 40;
const FIRE_AT: u32 = 180;
/// Frame at which the automatic checks run.
const CHECK_FRAME: u32 = 270;

/// A dummy, by its name.
#[derive(Component)]
struct Dummy(&'static str);

/// The front dummy's hat: a second mesh that blinks with it.
#[derive(Component)]
struct Hat;

/// The arm, and the frame its swing began on.
#[derive(Component)]
struct Arm(Option<u32>);

/// The blade's hit area.
#[derive(Component)]
struct Edge;

/// A muzzle, and what it fires.
#[derive(Component)]
struct Muzzle(Damage);

/// The walking figure, and its two feet once its scene is spawned.
#[derive(Component)]
struct Walker;

/// The post's trigger.
#[derive(Component)]
struct Doorway;

/// The three things on the left: the sound, the crate with a time, the one without.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Leftover {
    Pop,
    Timed,
    Kept,
}

/// The emitters the reactions burst.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Effect {
    Sparks,
    Embers,
    Smoke,
    Dust,
}

#[derive(Component)]
struct Hud;

/// How often each reaction of one dummy has happened: sounds, bursts, flashes.
type Counts = (u32, u32, u32);

/// What has happened so far, for the screen and the checks. (A game needs none of
/// this: it is here because the checks look at what the components did.)
#[derive(Resource, Default)]
struct Story {
    /// The messages, with the frame each was read on.
    hits: Vec<(u32, HitLanded)>,
    died: Vec<(u32, Died)>,
    /// Events of the walker's animation heard: "StepL" and "StepR".
    steps: [u32; 2],
    /// Where the walker's feet were on the frame of each step.
    step_points: Vec<(u32, Vec3)>,
    /// Times something entered the doorway.
    entered: u32,
    /// The frames on which the front dummy, its hat and the fussy dummy were white.
    front_white: Vec<u32>,
    hat_white: u32,
    fussy_white: Vec<u32>,
    /// The counters of the front dummy when last seen, with its death's sound and
    /// smoke; and of the fussy one, before the ball of fire and now.
    front: Counts,
    front_death: (u32, u32),
    fussy_before_fire: Option<Counts>,
    fussy: Counts,
    /// The frame each thing was first found gone: the front dummy, and the leftovers.
    front_gone: Option<u32>,
    pop_gone: Option<u32>,
    timed_gone: Option<u32>,
    /// New particles of each effect that started where they should, and elsewhere.
    born: [(u32, u32); 4],
    /// Sparks that flew into the surface instead of off it.
    inward: u32,
    /// All the sounds the reactions say they have played, and the frames on which
    /// that number rose while no voice was busy.
    played: u32,
    silent: u32,
    /// The most voices busy at once.
    voices: usize,
}

fn main() {
    println!("reactions");
    let mut app = App::new();
    // One step per TV frame at 60 Hz: the same story on every machine.
    app.insert_resource(DisplaySettings {
        region: Some(Region::Ntsc),
        clock: Clock::Frame,
        ..Default::default()
    })
    .add_plugins(Ps2Plugin)
    .add_plugins((
        HealthPlugin,
        KnockPlugin,
        SoundOnDeathPlugin,
        BurstOnDeathPlugin,
        DespawnOnDeathPlugin,
    ))
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .add_systems(Startup, setup)
    .add_systems(Update, (shoe, act, record, hud).chain())
    .add_systems(First, checks);
    #[cfg(feature = "debug")]
    {
        app.add_plugins(bevy_ps2::DebugPlugin)
            .add_systems(Update, bevy_ps2::draw_hit_areas);
    }
    app.run();
}

/// An emitter that only bursts: `colour` fading to `end`, thrown along its own +y.
fn effect(speed: f32, cone: f32, size: f32, colour: Color, end: Color) -> Emitter {
    let mut emitter = Emitter::new_3d(96);
    emitter.rate = 0.0;
    emitter.velocity = Vec3::Y * speed;
    emitter.spread = Spread::Cone(cone);
    emitter.lifetime = (0.4, 0.5);
    emitter.gravity = Vec3::Y * -4.0;
    emitter.size = (size, size * 0.3);
    emitter.color(colour, end);
    emitter
}

#[allow(clippy::too_many_lines)]
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Meshes>,
    mut scenes: ResMut<Scenes>,
    mut display: ResMut<Display>,
    mut audio: ResMut<Audio>,
) {
    let ground = meshes.add(Mesh::cuboid(Vec3::new(12.0, 0.2, 10.0)));
    commands.spawn((
        Mesh3d::new(ground, Color(110, 150, 95)),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));

    // The sounds, made here: a game would load its own (`audio.load_wav`).
    let thud = audio.add(Sound::noise(120, 200));
    let ring = audio.add(Sound::tone(1320, 80, 110));
    let groan = audio.add(Sound::tone(160, 300, 200));
    let sizzle = audio.add(Sound::noise(220, 160));
    let step = audio.add(Sound::noise(40, 140));
    let chime = audio.add(Sound::tone(880, 200, 180));
    let pop = audio.add(Sound::tone(660, 150, 200));

    // The effects: one emitter each, whoever bursts it and however often. They stand
    // at the origin; a burst starts where the reaction says.
    let yellow = Color(255, 230, 120);
    let sparks = commands
        .spawn((
            Effect::Sparks,
            effect(3.0, 50.0, 0.12, yellow, Color(200, 60, 30)),
        ))
        .id();
    let embers = commands
        .spawn((
            Effect::Embers,
            effect(2.0, 70.0, 0.18, Color(255, 140, 40), Color(120, 20, 10)),
        ))
        .id();
    let smoke = commands
        .spawn((
            Effect::Smoke,
            effect(1.0, 180.0, 0.3, Color(90, 90, 90), Color(20, 20, 20)),
        ))
        .id();
    let dust = commands
        .spawn((
            Effect::Dust,
            effect(0.8, 60.0, 0.1, Color(120, 105, 80), Color(40, 35, 25)),
        ))
        .id();

    // The front dummy: everything it does when hit and when it dies is on it.
    let ball = meshes.add(Mesh::sphere(DUMMY_RADIUS, 6, 10));
    let body = Collider::sphere(DUMMY_RADIUS).with_layers(DUMMY, 0);
    let front = commands
        .spawn((
            Dummy("front"),
            Health::new(25.0),
            body,
            Mesh3d::new(ball, Color(200, 70, 70)),
            Transform::from_translation(FRONT),
            (
                SoundOnHit::new(Cue::new(thud).with_pitch_spread(0.15)),
                BurstOnHit::new(sparks, SPARKS),
                FlashOnHit::new(WHITE, FLASH),
            ),
            (
                SoundOnDeath::new(groan),
                BurstOnDeath::new(smoke, SMOKE).with_offset(Vec3::Y * 0.2),
                DespawnOnDeath::after(STAY),
            ),
        ))
        .id();
    // Its hat is another entity with a mesh of its own: it blinks for the dummy's hits.
    let hat = meshes.add(Mesh::cuboid(Vec3::new(0.3, 0.12, 0.3)));
    commands.spawn((
        Hat,
        Mesh3d::new(hat, Color(60, 60, 70)),
        FlashOnHit::new(WHITE, FLASH).of(front),
        Transform::from_xyz(0.0, DUMMY_RADIUS + 0.06, 0.0),
        ChildOf(front),
    ));

    // The fussy dummy: the same reactions, each only for some hits.
    commands.spawn((
        Dummy("fussy"),
        Health::new(100.0),
        body,
        Mesh3d::new(ball, Color(70, 110, 200)),
        Transform::from_translation(FUSSY),
        SoundOnHit::new(sizzle).when(HitWhen::ANY.of_kind(FIRE)),
        BurstOnHit::new(embers, SPARKS).when(HitWhen::ANY.at_least(50.0)),
        FlashOnHit::new(WHITE, FLASH).when(HitWhen::ANY.of_kind(FIRE).at_least(50.0)),
    ));

    // The pushed dummy, in the lane.
    let big = meshes.add(Mesh::sphere(0.5, 6, 10));
    commands.spawn((
        Dummy("pushed"),
        Health::new(100.0),
        Collider::sphere(0.5).with_layers(DUMMY, 0),
        Mesh3d::new(big, Color(90, 170, 110)),
        Transform::from_translation(PUSHED),
        KnockOnHit::new(1.0),
        SoundOnHit::new(thud),
        BurstOnHit::new(sparks, SPARKS),
    ));

    // The arm and its blade. The hit area rings for the hits it lands.
    let blade = meshes.add(Mesh::cuboid(Vec3::new(0.06, 0.06, BLADE)));
    let arm = commands
        .spawn((
            Arm(None),
            Transform::from_xyz(0.0, SHOULDER, 0.0)
                .with_rotation(Quat::from_rotation_y(SWING_FROM.to_radians())),
        ))
        .with_child((
            Mesh3d::new(blade, Color(220, 220, 230)),
            Transform::from_xyz(0.0, 0.0, -BLADE / 2.0),
        ))
        .id();
    commands.spawn((
        Edge,
        Hitbox::capsule(Vec3::ZERO, Vec3::NEG_Z * BLADE, 0.06, SLASH)
            .with_filter(HitFilter::mask(DUMMY)),
        SoundOnHit::new(Cue::new(ring).with_volume(180)).when(HitWhen::ANY.as_attacker()),
        Transform::IDENTITY,
        ChildOf(arm),
    ));

    // The muzzles look along −z. Each has two rounds made ahead, so its ball is seen.
    let barrel = meshes.add(Mesh::cuboid(Vec3::new(0.3, 0.3, 0.6)));
    let round = meshes.add(Mesh::sphere(0.12, 5, 8));
    for (at, damage, colour) in [
        (LANE_MUZZLE, BALL, Color(250, 220, 90)),
        (FIRE_MUZZLE, FIREBALL, Color(255, 120, 40)),
    ] {
        let rounds = [0, 1].map(|_| {
            commands
                .spawn((Mesh3d::new(round, colour), Transform::IDENTITY))
                .id()
        });
        commands.spawn((
            Muzzle(damage),
            Magazine::new(rounds),
            Mesh3d::new(barrel, Color(70, 70, 80)),
            Transform::from_translation(at),
        ));
    }

    // The walker: the scene under an entity of our own, which the game moves.
    // `AnimationEvents` makes its animation's events into messages; `shoe` adds what
    // answers them once the scene's objects exist.
    let scene = scenes
        .load("characters/CH_Walker.scn", &mut display, &mut meshes)
        .unwrap_or_else(|error| panic!("could not load the walker: {error:?}"));
    let walker = commands
        .spawn((
            Walker,
            AnimationEvents::default(),
            Collider::sphere(0.3)
                .with_offset(Vec3::Y * 0.9)
                .with_layers(WALKER, 0),
            Transform::from_translation(WALK_FROM).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
        ))
        .id();
    scenes.spawn_under(scene, walker, &mut commands);
    commands.insert_resource(Kit { step, dust });

    // The post, with a trigger round it that notices walkers and chimes.
    let post = meshes.add(Mesh::cuboid(Vec3::new(0.08, POST.y * 2.0, 0.08)));
    commands.spawn((
        Mesh3d::new(post, Color(230, 200, 90)),
        Transform::from_xyz(POST.x, POST.y, POST.z - 0.6),
    ));
    commands.spawn((
        Doorway,
        Collider::sphere(0.5).with_layers(0, WALKER).as_trigger(),
        SoundOnEnter::new(chime),
        Transform::from_translation(POST),
    ));

    // What removes itself: a sound at a place, and a crate that lasts a second. The
    // other crate has the same delay and nothing that acts on it.
    let crate_mesh = meshes.add(Mesh::cuboid(Vec3::splat(0.5)));
    commands.spawn((
        Leftover::Pop,
        SoundEmitter::new(pop, 60.0),
        DespawnWhenFinished::sound(),
        Transform::from_xyz(-2.6, 1.0, -1.5),
    ));
    commands.spawn((
        Leftover::Timed,
        Mesh3d::new(crate_mesh, Color(170, 120, 70)),
        Delay::new(1.0),
        DespawnWhenFinished::delay(),
        Transform::from_xyz(-2.6, 0.25, -1.5),
    ));
    commands.spawn((
        Leftover::Kept,
        Mesh3d::new(crate_mesh, Color(120, 90, 60)),
        Delay::new(1.0),
        Transform::from_xyz(-1.8, 0.25, -1.5),
    ));

    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 0.3,
            far: 60.0,
        },
        Transform::from_xyz(0.0, 5.0, 7.5).looking_at(Vec3::new(0.0, 0.7, -0.2), Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("", 2, WHITE),
        Transform::from_xyz(0.0, display.screen.height as f32 / 2.0 - 24.0, 0.0),
    ));
}

/// What `shoe` hands the walker's feet.
#[derive(Resource)]
struct Kit {
    step: bevy_ps2::SoundId,
    dust: Entity,
}

/// The walker's feet, for the checks.
#[derive(Component)]
struct Feet([Entity; 2]);

/// Once the walker's scene is spawned: starts its walk and gives each step its sound
/// and its dust. The left step's are on the walker itself; the right step's, being a
/// second reaction of the same kinds, on a child that names it. The dust starts at
/// the foot (an object of the figure).
fn shoe(
    scenes: Res<Scenes>,
    kit: Res<Kit>,
    mut walkers: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    mut commands: Commands,
) {
    for (walker, mut player) in &mut walkers {
        if let Some(walk) = scenes.animation(player.scene(), "Walk") {
            player.play(walk);
            player.repeat = true;
        }
        let (Some(left), Some(right)) = (
            scenes.entity_named(&player, "FootL"),
            scenes.entity_named(&player, "FootR"),
        ) else {
            continue;
        };
        let step = Cue::new(kit.step).with_volume(170).with_pitch_spread(0.1);
        commands.entity(walker).insert((
            Feet([left, right]),
            SoundOnEvent::new("StepL", step),
            BurstOnEvent::new("StepL", kit.dust, DUST).at(left),
        ));
        commands.spawn((
            SoundOnEvent::new("StepR", step).of(walker),
            BurstOnEvent::new("StepR", kit.dust, DUST)
                .of(walker)
                .at(right),
            ChildOf(walker),
        ));
    }
}

/// Swings, fires and walks, by the script or the buttons. This is all the game does.
fn act(
    stats: Res<FrameStats>,
    gamepads: Query<&Gamepad>,
    mut arms: Query<(&mut Arm, &mut Transform), Without<Walker>>,
    mut edges: Query<&mut Hitbox, With<Edge>>,
    muzzles: Query<(Entity, &Muzzle)>,
    mut walkers: Query<&mut Transform, With<Walker>>,
    mut commands: Commands,
) {
    let scripted = stats.frame <= CHECK_FRAME && bevy_ps2::self_play();
    let pressed = |button| !scripted && gamepads.iter().any(|gamepad| gamepad.just_pressed(button));
    let swing = pressed(GamepadButton::West) || (scripted && SWING_AT.contains(&stats.frame));
    let fire = pressed(GamepadButton::South);
    for (mut arm, mut place) in &mut arms {
        if swing {
            arm.0 = Some(stats.frame);
        }
        // The arm's turn for this frame of the swing, with the hit area on; after the
        // last one it is back where it began, with the hit area off.
        let step = arm.0.map(|began| stats.frame - began);
        let swinging = step.is_some_and(|step| step <= SWING_FRAMES);
        let turned = SWING_FROM + SWING_STEP * step.filter(|_| swinging).unwrap_or(0) as f32;
        place.rotation = Quat::from_rotation_y(turned.to_radians());
        for mut edge in &mut edges {
            if edge.active != swinging {
                edge.active = swinging;
            }
        }
    }
    for (muzzle, &Muzzle(damage)) in &muzzles {
        let at = if damage == BALL { LANE_AT } else { FIRE_AT };
        if fire || (scripted && stats.frame == at) {
            let round = Projectile::new(Vec3::ZERO, damage)
                .with_radius(0.12)
                .with_filter(HitFilter::mask(DUMMY))
                .with_life(2.0);
            commands.entity(muzzle).insert(Launch::new(round, 30.0));
        }
    }
    // The walker goes along +x, and round again past the post when it is far out.
    for mut place in &mut walkers {
        place.translation.x += WALK_SPEED / 60.0;
        if place.translation.x > 4.0 {
            place.translation.x = WALK_FROM.x;
        }
    }
}

/// Looks at what the components did, for the screen and the checks.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn record(
    stats: Res<FrameStats>,
    scenes: Res<Scenes>,
    audio: Res<Audio>,
    mut hits: MessageReader<HitLanded>,
    mut died: MessageReader<Died>,
    mut events: MessageReader<AnimationEvent>,
    mut overlaps: MessageReader<OverlapStarted>,
    mut story: ResMut<Story>,
    dummies: Query<(
        Entity,
        &Dummy,
        &GlobalTransform,
        &Mesh3d,
        Option<&SoundOnHit>,
        Option<&BurstOnHit>,
        Option<&FlashOnHit>,
        Option<&SoundOnDeath>,
        Option<&BurstOnDeath>,
    )>,
    hats: Query<&Mesh3d, With<Hat>>,
    others: Query<AnyOf<(&SoundOnHit, &SoundOnEvent, &SoundOnEnter)>, Without<Dummy>>,
    doorways: Query<Entity, With<Doorway>>,
    feet: Query<&Feet>,
    places: Query<&GlobalTransform>,
    leftovers: Query<&Leftover>,
    effects: Query<(&Effect, &Emitter)>,
) {
    let frame = stats.frame;
    // The steps first: their dust starts in the frame the event is sent, which is the
    // frame before the game reads it.
    let walker_feet = feet.iter().next().map(|feet| feet.0);
    for event in events.read() {
        let foot = match scenes.event_name(event) {
            "StepL" => 0,
            "StepR" => 1,
            _ => continue,
        };
        story.steps[foot] += 1;
        if let Some(place) = walker_feet.and_then(|feet| places.get(feet[foot]).ok()) {
            story.step_points.push((frame, place.translation()));
        }
    }
    // Where the particles born last frame should have started: the points of the
    // hits and the places of the dead that were read then, and of the feet whose
    // steps were read just now.
    let mut expected: [Vec<(Vec3, Option<Vec3>)>; 4] = Default::default();
    for (_, hit) in story.hits.iter().filter(|(read, _)| read + 1 == frame) {
        let name = dummies.get(hit.target).map_or("", |dummy| dummy.1.0);
        match name {
            "front" | "pushed" => expected[0].push((hit.point, Some(hit.normal))),
            "fussy" => expected[1].push((hit.point, None)),
            _ => {}
        }
    }
    for (_, dead) in story.died.iter().filter(|(read, _)| read + 1 == frame) {
        if let Ok(place) = places.get(dead.entity) {
            expected[2].push((place.translation() + Vec3::Y * 0.2, None));
        }
    }
    for (_, point) in story.step_points.iter().filter(|(read, _)| *read == frame) {
        expected[3].push((*point, None));
    }
    for (effect, emitter) in &effects {
        let which = *effect as usize;
        // A particle that has lived one frame of at least 0.4 s: under a twentieth.
        for particle in emitter.particles().iter().filter(|p| p.age < 0.05) {
            let from = expected[which]
                .iter()
                .find(|(point, _)| (particle.position - *point).length() < 0.25);
            match from {
                Some((_, normal)) => {
                    story.born[which].0 += 1;
                    if normal.is_some_and(|normal| particle.velocity.dot(normal) <= 0.0) {
                        story.inward += 1;
                    }
                }
                None => story.born[which].1 += 1,
            }
        }
    }

    story.hits.extend(hits.read().map(|hit| (frame, *hit)));
    story.died.extend(died.read().map(|died| (frame, *died)));
    let doorway = doorways.single().ok();
    story.entered += overlaps
        .read()
        .filter(|overlap| Some(overlap.a) == doorway || Some(overlap.b) == doorway)
        .count() as u32;

    // The counters of the reactions, and who is white.
    let (mut played, mut front_seen) = (0, false);
    for (_, dummy, _, mesh, sound, burst, flash, death_sound, death_burst) in &dummies {
        let counts = (
            sound.map_or(0, |sound| sound.played),
            burst.map_or(0, |burst| burst.bursts),
            flash.map_or(0, |flash| flash.flashes),
        );
        played += counts.0 + death_sound.map_or(0, |sound| sound.played);
        match dummy.0 {
            "front" => {
                front_seen = true;
                story.front = counts;
                story.front_death = (
                    death_sound.map_or(0, |sound| sound.played),
                    death_burst.map_or(0, |burst| burst.bursts),
                );
                if mesh.color == WHITE {
                    story.front_white.push(frame);
                }
            }
            "fussy" => {
                story.fussy = counts;
                if frame == FIRE_AT {
                    story.fussy_before_fire = Some(counts);
                }
                if mesh.color == WHITE {
                    story.fussy_white.push(frame);
                }
            }
            _ => {}
        }
    }
    // (The front dummy's sounds still count when it is gone.)
    if !front_seen {
        played += story.front.0 + story.front_death.0;
        story.front_gone.get_or_insert(frame);
    }
    story.hat_white += hats.iter().filter(|mesh| mesh.color == WHITE).count() as u32;
    for (on_hit, on_event, on_enter) in &others {
        played += on_hit.map_or(0, |sound| sound.played)
            + on_event.map_or(0, |sound| sound.played)
            + on_enter.map_or(0, |sound| sound.played);
    }
    if played > story.played && audio.playing() == 0 {
        story.silent += 1;
    }
    story.played = played;
    story.voices = story.voices.max(audio.playing());
    if !leftovers.iter().any(|left| *left == Leftover::Pop) {
        story.pop_gone.get_or_insert(frame);
    }
    if !leftovers.iter().any(|left| *left == Leftover::Timed) {
        story.timed_gone.get_or_insert(frame);
    }
}

/// Rewrites the line of text ten times a second.
fn hud(stats: Res<FrameStats>, story: Res<Story>, mut texts: Query<&mut Text, With<Hud>>) {
    if stats.frame % 6 != 0 {
        return;
    }
    if let Ok(mut text) = texts.single_mut() {
        text.text = format!(
            "HITS {}  SOUNDS {}  STEPS {}  CHIMES {}",
            story.hits.len(),
            story.played,
            story.steps[0] + story.steps[1],
            story.entered,
        );
    }
}

/// The stretches of frames that follow one another in `frames`: first and last of each.
fn stretches(frames: &[u32]) -> Vec<(u32, u32)> {
    let mut found: Vec<(u32, u32)> = Vec::new();
    for &frame in frames {
        match found.last_mut() {
            Some((_, last)) if *last + 1 == frame => *last = frame,
            _ => found.push((frame, frame)),
        }
    }
    found
}

/// Runs once, at the start of frame `CHECK_FRAME`.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn checks(
    stats: Res<FrameStats>,
    story: Res<Story>,
    dummies: Query<(Entity, &Dummy, &Transform, &Health, Option<&KnockOnHit>)>,
    edges: Query<(Entity, &SoundOnHit), With<Edge>>,
    steps: Query<(&SoundOnEvent, &BurstOnEvent)>,
    doorways: Query<&SoundOnEnter, With<Doorway>>,
    leftovers: Query<&Leftover>,
) {
    if stats.frame != CHECK_FRAME || !bevy_ps2::self_play() {
        return;
    }
    let mut t = Checks::new();
    let dummy = |name: &str| dummies.iter().find(|(_, dummy, ..)| dummy.0 == name);
    let entity = |name: &str| dummy(name).map(|(entity, ..)| entity);
    let fussy = entity("fussy");
    let pushed = entity("pushed");
    // The front dummy is gone by now: it is the target that is neither of the others.
    let on_front = |hit: &HitLanded| Some(hit.target) != fussy && Some(hit.target) != pushed;
    let front_hits: Vec<u32> = story
        .hits
        .iter()
        .filter(|(_, hit)| on_front(hit))
        .map(|(frame, _)| *frame)
        .collect();
    let blade_on_fussy = story
        .hits
        .iter()
        .filter(|(_, hit)| Some(hit.target) == fussy && hit.damage == SLASH)
        .count();
    let fire_on_fussy: Vec<u32> = story
        .hits
        .iter()
        .filter(|(_, hit)| Some(hit.target) == fussy && hit.damage == FIREBALL)
        .map(|(frame, _)| *frame)
        .collect();
    let front_white = stretches(&story.front_white);
    let fussy_white = stretches(&story.fussy_white);
    let died_at = story.died.first().map(|(frame, _)| *frame);
    println!(
        "frame {}: {} hits ({:?} on the front dummy, {} cuts and fire at {:?} on the fussy one), \
         died {:?}, gone {:?}; front {:?} death {:?} white {:?}; fussy before fire {:?} now {:?} \
         white {:?}; born (right place, elsewhere) sparks {:?} embers {:?} smoke {:?} dust {:?}, \
         {} inward; steps {:?}, entered {}; sounds {} (most voices {}, silent {}); \
         pop gone {:?}, crate gone {:?}",
        stats.frame,
        story.hits.len(),
        front_hits,
        blade_on_fussy,
        fire_on_fussy,
        died_at,
        story.front_gone,
        story.front,
        story.front_death,
        front_white,
        story.fussy_before_fire,
        story.fussy,
        fussy_white,
        story.born[0],
        story.born[1],
        story.born[2],
        story.born[3],
        story.inward,
        story.steps,
        story.entered,
        story.played,
        story.voices,
        story.silent,
        story.pop_gone,
        story.timed_gone,
    );

    // A flash of an eighth of a second is 8 frames at 60 a second (7.5, and whole frames).
    let flash_frames = 8;
    t.check(
        "the blade hit both dummies in its arc once a swing, and the ball its dummy once",
        front_hits.len() == 3 && blade_on_fussy == 3 && story.hits.len() == 3 + 3 + 1 + 1,
    );
    t.check(
        "the front dummy thudded, sparked and blinked at each of its three hits",
        story.front == (3, 3, 3),
    );
    t.check(
        "each flash began the frame after the hit was read and lasted an eighth of a second",
        front_white.len() == 3
            && front_white
                .iter()
                .zip(&front_hits)
                .all(|(&(on, off), &hit)| on == hit + 1 && off - on + 1 == flash_frames),
    );
    t.check(
        "the hat, another entity, blinked with it",
        story.hat_white == story.front_white.len() as u32,
    );
    t.check(
        "every spark started at the point of its hit and flew off the surface",
        story.born[0] == (SPARKS * 4, 0) && story.inward == 0,
    );
    t.check(
        "the third hit killed it: one groan, one puff of smoke where it stood",
        story.died.len() == 1
            && died_at == front_hits.get(2).copied()
            && story.front_death == (1, 1)
            && story.born[2] == (SMOKE, 0),
    );
    t.check(
        "it was gone half a second after it died, and not before",
        // (Thirty frames, and the frame the game first finds it gone.)
        died_at.is_some_and(|died| story.front_gone == Some(died + 31)),
    );
    t.check(
        "the fussy dummy answered none of the blade's three cuts",
        story.fussy_before_fire == Some((0, 0, 0)),
    );
    t.check(
        "and all three reactions answered the ball of fire, once",
        fire_on_fussy.len() == 1
            && story.fussy == (1, 1, 1)
            && story.born[1] == (SPARKS, 0)
            && fussy_white == [(fire_on_fussy[0] + 1, fire_on_fussy[0] + flash_frames)],
    );
    t.check(
        "the blade rang for each of the six hits it landed, and not for the balls'",
        edges.single().is_ok_and(|(_, ring)| ring.played == 6),
    );
    t.check(
        "the ball's knock of 4 pushed its dummy half a metre on, and it came to rest",
        dummy("pushed").is_some_and(|(_, _, place, health, knock)| {
            let moved = place.translation - PUSHED;
            (moved.z + 0.5).abs() < 0.03
                && moved.x.abs() < 0.01
                && moved.y.abs() < 0.01
                && health.now == 90.0
                && knock.is_some_and(|knock| knock.velocity == Vec3::ZERO)
        }),
    );
    t.check(
        "nothing pushed the dummies that have no knock on them",
        dummy("fussy").is_some_and(|(_, _, place, health, _)| {
            place.translation == FUSSY && health.now == 10.0
        }),
    );
    let steps_played = |name: &str| {
        steps
            .iter()
            .find(|(sound, _)| sound.event == name)
            .map(|(sound, burst)| (sound.played, burst.bursts))
    };
    t.check(
        "every step of the walk played its sound and puffed its dust, left and right",
        story.steps[0] >= 6
            && story.steps[1] >= 6
            && steps_played("StepL") == Some((story.steps[0], story.steps[0]))
            && steps_played("StepR") == Some((story.steps[1], story.steps[1])),
    );
    t.check(
        "the dust started at the foot that stepped",
        story.born[3] == (DUST * (story.steps[0] + story.steps[1]), 0),
    );
    t.check(
        "the post chimed once, when the walker came by",
        story.entered == 1 && doorways.single().is_ok_and(|chime| chime.played == 1),
    );
    t.check(
        "a sound was heard whenever a reaction said it played one",
        // Three thuds, a groan, a sizzle, six rings, the pushed dummy's thud, a chime,
        // and the steps.
        story.played == 3 + 1 + 1 + 6 + 1 + 1 + story.steps[0] + story.steps[1]
            && story.silent == 0
            && story.voices >= 2,
    );
    t.check(
        "the one-shot sound removed its entity when it had played",
        // 150 ms of sound: 9 frames, and a few for starting and noticing.
        story.pop_gone.is_some_and(|gone| (9..=16).contains(&gone)),
    );
    t.check(
        "the crate with a time was gone after its second; the one without stayed",
        story
            .timed_gone
            .is_some_and(|gone| (60..=63).contains(&gone))
            && leftovers.iter().any(|left| *left == Leftover::Kept),
    );
    t.check("something was drawn", stats.triangles > 20);
    t.report(); // the test runner stops here; swing with Square and fire with Cross from now on
}
