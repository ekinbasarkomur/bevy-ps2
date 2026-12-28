//! Thicket: a small game whose every rule is the game's own.
//!
//! A gardener clears a walled garden, seen from above. The engine (`bevy_ps2`) does
//! what every game needs: it walks the gardener against the walls, finds what the hoe
//! touches and where a thrown jar comes down, finds who is within reach of a blast and
//! behind which wall, loads the garden from its file, and says all of it in messages.
//! It has no idea what any of it *means*. That is the game's, and here it comes from
//! the rules library beside the engine (`crates/rules`), one small file a rule:
//!
//! - **health** ([`Health`]): the gardener has five, and 0.6 seconds without harm
//!   after each hurt; the bar at the top shows it;
//! - **kinds of damage** ([`kind`], [`Resistance`]): the hoe is physical and the
//!   **beetle**'s shell takes a quarter of it; an ember jar is fire and the
//!   **mossling** takes it twice;
//! - **sides** ([`Team`]): the hoe passes through the scarecrow, a friend;
//! - **bursting at death** ([`BlastOnDeath`]): the **spore pods**, which set each
//!   other off a frame apart;
//! - **healing** ([`HealOnTouch`]): the **dewdrop**;
//! - **coming back** ([`ComeBack`], [`Revived`]): at the gate, a second and a half
//!   after dying;
//! - **clean-up** ([`DespawnOnDeath`]) and **the push of a hit** ([`KnockOnHit`]).
//!
//! Each thing in the garden is a kind, one file in `src/kinds/`, and which rules it
//! has is the few lines of its `setup`. The scarecrow has no such lines: its rules
//! are typed in Blender, as the library's own properties.
//!
//! `docs/rules.md` builds this game step by step.
//!
//! Left stick: walk. Square: swing the hoe. Circle: throw an ember jar. (Keyboard, on
//! the web and in the PC's window: W A S D walk, C swings, F throws.)
//!
//! On the console and in the tests the game plays itself by a script and then checks
//! what happened. In the PC's window and on the web page the gardener is the player's
//! from the start; F1 (or "Play by itself" on the page) runs the script.
#![no_std]
extern crate alloc;
use alloc::{format, string::String, vec::Vec};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{
    Bar, Blasted, Camera3d, ClearColor, Clock, Color, Display, DisplaySettings, FrameStats,
    HitGate, HitLanded, KindOf, LevelFlowPlugin, LevelLoaded, Levels, Mesh, Meshes, MoveIntent,
    PropertyApp, Ps2Plugin, Quad, Region, Spawner, Text, UiPlugin,
};
use bevy_transform::components::Transform;
use ps2_rt::{println, test::Checks};
// The rules: none of these is the engine's.
use rules::{
    BlastOnDeath, BlastOnDeathPlugin, ComeBack, ComeBackPlugin, DespawnOnDeath,
    DespawnOnDeathPlugin, Died, HealOnTouchPlugin, Health, HealthPlugin, Hurt, KnockOnHit,
    KnockPlugin, Resistance, ResistancePlugin, Revived, Team, TellRevivedPlugin, kind,
};

pub mod kinds;
use kinds::gardener::JarLook;
use kinds::{Beetle, Dewdrop, Gardener, Gate, Mossling, Scarecrow, Sporepod, Wish};

ps2_rt::entry!(main);

/// What a collider is, one bit each: the engine carries the bits and gives them no
/// meaning.
pub mod layer {
    pub const GARDENER: u16 = 2;
    pub const PEST: u16 = 4;
    pub const PICKUP: u16 = 8;
}

/// The sides: the numbers in [`Team`].
pub mod side {
    pub const GARDENER: u8 = 1;
    pub const PESTS: u8 = 2;
}

/// A kind of damage of this game's own: spores. The first number the library leaves
/// to games.
pub const SPORE: u8 = kind::OWN;

const SKY: Color = Color(40, 60, 50);
const BAR: Vec2 = Vec2::new(120.0, 10.0);

fn main() {
    println!("thicket");
    let mut app = App::new();
    // One step per TV frame at 60 Hz: the same story on every machine.
    app.insert_resource(DisplaySettings {
        region: Some(Region::Ntsc),
        clock: Clock::Frame,
        ..DisplaySettings::default()
    })
    // (The UI kit draws the health bar.)
    .add_plugins((Ps2Plugin, UiPlugin, LevelFlowPlugin))
    // The rules this game uses, each one a plugin of the library's. A rule that is
    // not added here is not in the program.
    .add_plugins((
        HealthPlugin,
        ResistancePlugin,
        KnockPlugin,
        DespawnOnDeathPlugin,
        BlastOnDeathPlugin,
        ComeBackPlugin,
        TellRevivedPlugin,
        HealOnTouchPlugin,
    ))
    .insert_resource(ClearColor(SKY))
    .init_resource::<Story>()
    .init_resource::<Script>()
    // The kinds: each brings its fields, its setup and its systems.
    .add_kind::<Gardener>()
    .add_kind::<Gate>()
    .add_kind::<Beetle>()
    .add_kind::<Mossling>()
    .add_kind::<Sporepod>()
    .add_kind::<Dewdrop>()
    .add_kind::<Scarecrow>()
    // The engine's spawner, for the burrow.
    .property::<Spawner>("Spawner")
    .add_systems(Startup, setup)
    .add_systems(
        Update,
        (
            arrive,
            (control, script).before(kinds::gardener::act),
            record,
            hud,
        ),
    )
    .add_systems(First, checks);
    // The rules' own Blender properties, for the objects that are set up in the file:
    // each call registers a rule's properties with the game and describes them for the
    // add-on (`assets/properties.json`).
    rules::health::properties(&mut app);
    rules::team::properties(&mut app);
    rules::knock::properties(&mut app);
    rules::resist::properties(&mut app);
    rules::death::despawn_properties(&mut app);
    app.run();
}

/// The marker of the health bar and of the line under it.
#[derive(Component)]
struct HealthBar;
#[derive(Component)]
struct Line;

fn setup(
    mut commands: Commands,
    mut levels: ResMut<Levels>,
    mut meshes: ResMut<Meshes>,
    display: Res<Display>,
) {
    // From above, a little from the south.
    commands.spawn((
        Camera3d {
            fov_degrees: 50.0,
            near: 0.3,
            far: 80.0,
        },
        Transform::from_xyz(0.0, 17.0, 9.0).looking_at(Vec3::new(0.0, 0.0, 0.6), Vec3::Y),
    ));
    commands.insert_resource(JarLook(meshes.add(Mesh::sphere(0.12, 4, 6))));
    let top = display.screen.height as f32 / 2.0;
    commands.spawn((
        HealthBar,
        Bar::new(BAR, Color(220, 60, 60), Color(60, 30, 30)),
        Transform::from_xyz(0.0, top - 16.0, 0.0),
    ));
    commands.spawn((
        Line,
        Text::new("", 1, Color(255, 255, 255)),
        Transform::from_xyz(0.0, top - 30.0, 0.0),
    ));
    levels.switch_to("Garden");
}

/// The player's part: the pad, copied into what the gardener wants. (While the script
/// plays, it writes the same two components instead.)
fn control(
    script: Res<Script>,
    gamepads: Query<&Gamepad>,
    mut gardeners: Query<(&mut MoveIntent, &mut Wish), With<Gardener>>,
) {
    if script.playing {
        return;
    }
    let Some(pad) = gamepads.iter().next() else {
        return;
    };
    for (mut intent, mut wish) in &mut gardeners {
        let mut stick = pad.left_stick();
        if stick.length_squared() < 0.04 {
            stick = pad.dpad();
        }
        intent.wish = stick;
        wish.swing |= pad.just_pressed(GamepadButton::West);
        wish.throw |= pad.just_pressed(GamepadButton::East);
    }
}

/// The bar shows the gardener's health, written only when the health changes.
fn hud(
    gardeners: Query<(&Health, &Gardener), Changed<Health>>,
    mut bars: Query<&mut Bar, With<HealthBar>>,
    mut lines: Query<&mut Text, With<Line>>,
    mut story: ResMut<Story>,
) {
    for (health, _) in &gardeners {
        for mut bar in &mut bars {
            if bar.value != health.fraction() {
                bar.value = health.fraction();
                story.bar.push(bar.value);
            }
        }
        for mut line in &mut lines {
            line.text = format!("health {} of {}", health.now, health.max);
        }
    }
}

// ---------------------------------------------------------------------------------
// From here on: the script that plays the game by itself, and the checks. Nothing
// below is needed to play.
// ---------------------------------------------------------------------------------

/// One thing the script has the gardener do.
#[derive(Clone, Copy)]
enum Step {
    /// Stand for so many frames.
    Wait(u32),
    /// Walk to this place on the ground (x, z).
    Go(f32, f32),
    Swing,
    Throw,
}

/// What the script does, from the moment the garden is there.
const SCRIPT: &[Step] = &[
    Step::Wait(30),
    // The beetle, 2.8 metres north of the gate: a jar, which comes down on it.
    Step::Throw,
    Step::Wait(70),
    // Nearer: it sees the gardener, comes and bites. Four blows of the hoe.
    Step::Go(0.0, 4.4),
    Step::Wait(70),
    Step::Swing,
    Step::Wait(20),
    Step::Swing,
    Step::Wait(20),
    Step::Swing,
    Step::Wait(20),
    Step::Swing,
    Step::Wait(40),
    // The mosslings: one in the open, one behind the hedge. A jar from the south.
    Step::Go(4.2, 3.6),
    Step::Go(4.2, 2.8),
    Step::Wait(10),
    Step::Throw,
    Step::Wait(70),
    // The row of pods, from the east: one blow.
    Step::Go(-1.0, 1.0),
    Step::Go(-2.0, 1.0),
    Step::Wait(10),
    Step::Swing,
    Step::Wait(60),
    // The dewdrop.
    Step::Go(-1.0, 3.0),
    Step::Wait(20),
    // The scarecrow, a friend: the hoe passes through it.
    Step::Go(-3.0, -2.4),
    Step::Go(-3.0, -3.3),
    Step::Wait(10),
    Step::Swing,
    Step::Wait(30),
    // The deathcap: one blow, and its burst.
    Step::Go(-5.0, -1.5),
    Step::Go(-5.0, -2.3),
    Step::Wait(10),
    Step::Swing,
    // Dead; back at the gate after a second and a half.
    Step::Wait(150),
];

#[derive(Resource)]
struct Script {
    /// Whether the script has the gardener: from the start when nobody plays.
    playing: bool,
    step: usize,
    waited: u32,
}

impl Default for Script {
    fn default() -> Script {
        Script {
            playing: bevy_ps2::self_play(),
            step: 0,
            waited: 0,
        }
    }
}

/// Plays [`SCRIPT`]: writes what the pad would.
fn script(
    mut script: ResMut<Script>,
    mut story: ResMut<Story>,
    stats: Res<FrameStats>,
    mut gardeners: Query<(&Transform, &mut MoveIntent, &mut Wish), With<Gardener>>,
) {
    if !script.playing {
        return;
    }
    let Ok((at, mut intent, mut wish)) = gardeners.single_mut() else {
        return;
    };
    let Some(&step) = SCRIPT.get(script.step) else {
        // Over: the checks run next frame, and the gardener is the player's.
        script.playing = false;
        story.check_at = Some(stats.frame + 1);
        return;
    };
    let done = match step {
        Step::Wait(frames) => {
            intent.wish = Vec2::ZERO;
            script.waited += 1;
            script.waited >= frames
        }
        Step::Go(x, z) => {
            let far = intent.head_for(at.translation, Vec3::new(x, at.translation.y, z));
            // Slower over the last steps, so as to stop on the spot.
            intent.wish *= (far / 0.4).clamp(0.2, 1.0);
            far < 0.06
        }
        Step::Swing => {
            wish.swing = true;
            story.swung.push(stats.frame);
            true
        }
        Step::Throw => {
            wish.throw = true;
            true
        }
    };
    if done {
        script.step += 1;
        script.waited = 0;
    }
}

/// What happened, for the checks: every message with the frame it was read on (the
/// frame after it was sent: the rules send theirs at the end of a frame).
#[derive(Resource, Default)]
struct Story {
    /// The level's objects by name, as they were when the garden arrived.
    cast: Vec<(String, Entity, Vec3)>,
    /// What stood in the garden when it arrived, by kind.
    kinds: Vec<&'static str>,
    hits: Vec<(u32, HitLanded)>,
    hurts: Vec<(u32, Hurt)>,
    died: Vec<(u32, Died)>,
    revived: Vec<(u32, Entity)>,
    blasted: Vec<(u32, Blasted)>,
    /// The first frame each of the cast was no longer there.
    gone: Vec<(Entity, u32)>,
    /// The frames the script swung the hoe on.
    swung: Vec<u32>,
    /// Every value the health bar was given.
    bar: Vec<f32>,
    /// What the checks of the first frame found.
    first: Option<AtFirst>,
    /// Where the gardener was when it died, and where the frame before it came back.
    fell_at: Option<Vec3>,
    lay_at: Option<Vec3>,
    check_at: Option<u32>,
    reported: bool,
}

/// What the components were when the garden arrived.
#[derive(Clone, Copy, Default)]
struct AtFirst {
    gardener: bool,
    beetle: bool,
    mossling: bool,
    scarecrow: bool,
    deathcap: bool,
}

/// What `arrive` reads of the new garden.
type Arrived<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static Name,
            &'static ChildOf,
            &'static Transform,
            Option<&'static KindOf>,
        ),
    >,
    Query<'w, 's, (&'static Health, &'static ComeBack, &'static HitGate), With<Gardener>>,
    Query<'w, 's, (&'static Health, &'static Resistance), With<Beetle>>,
    Query<'w, 's, (&'static Health, &'static Resistance), With<Mossling>>,
    Query<
        'w,
        's,
        (
            &'static Health,
            &'static Team,
            &'static KnockOnHit,
            &'static DespawnOnDeath,
            &'static Resistance,
        ),
        With<Scarecrow>,
    >,
    Query<'w, 's, &'static BlastOnDeath>,
);

/// The garden has arrived: who is in it, and what they were given.
fn arrive(
    mut loaded: MessageReader<LevelLoaded>,
    mut story: ResMut<Story>,
    (names, gardeners, beetles, mosslings, scarecrows, bursts): Arrived,
) {
    for level in loaded.read() {
        for (entity, name, parent, at, kind) in &names {
            if parent.parent() != level.root {
                continue;
            }
            story
                .cast
                .push((String::from(name.as_str()), entity, at.translation));
            if let Some(kind) = kind {
                story.kinds.push(kind.0);
            }
        }
        let gate = story.entity("Gate");
        let deathcap = story.entity("Deathcap");
        story.first = Some(AtFirst {
            gardener: gardeners.iter().any(|(health, back, gate_)| {
                (health.now, health.max, health.invulnerable) == (5.0, 5.0, 0.6)
                    && (back.after, back.at) == (1.5, Some(gate))
                    && gate_.key == side::GARDENER as u32
            }),
            beetle: beetles.iter().any(|(health, shell)| {
                health.max == 6.0
                    && shell.share_of(kind::PHYSICAL) == 0.25
                    && shell.share_of(kind::FIRE) == 1.0
            }),
            mossling: mosslings.iter().count() == 2
                && mosslings.iter().all(|(health, burns)| {
                    health.max == 4.0
                        && burns.share_of(kind::FIRE) == 2.0
                        && burns.share_of(kind::PHYSICAL) == 1.0
                }),
            scarecrow: scarecrows.iter().any(|(health, team, knock, stay, proof)| {
                health.max == 2.0
                    && team.0 == side::GARDENER
                    && knock.scale == 1.0
                    && stay.after == 0.5
                    && proof.share_of(kind::FIRE) == 0.0
            }),
            deathcap: bursts.get(deathcap).is_ok_and(|burst| {
                burst.blast.radius == 3.0
                    && burst.blast.damage.amount == 5.0
                    && burst.blast.damage.kind == SPORE
            }) && bursts
                .get(story.entity("Pod.A"))
                .is_ok_and(|burst| burst.blast.radius == 2.0 && burst.blast.damage.amount == 2.0),
        });
    }
}

impl Story {
    /// The entity the level's object `name` was.
    fn entity(&self, name: &str) -> Entity {
        self.cast
            .iter()
            .find(|(has, ..)| has == name)
            .map_or(Entity::PLACEHOLDER, |(_, entity, _)| *entity)
    }

    /// Where it stood when the garden arrived.
    fn place(&self, name: &str) -> Vec3 {
        self.cast
            .iter()
            .find(|(has, ..)| has == name)
            .map_or(Vec3::NAN, |(_, _, at)| *at)
    }
}

/// Writes down what the engine and the rules report.
#[allow(clippy::too_many_arguments)]
fn record(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    mut hits: MessageReader<HitLanded>,
    mut hurts: MessageReader<Hurt>,
    mut died: MessageReader<Died>,
    mut revived: MessageReader<Revived>,
    mut blasted: MessageReader<Blasted>,
    entities: Query<Entity>,
    gardeners: Query<(&Transform, &Health), With<Gardener>>,
) {
    let frame = stats.frame;
    story.hits.extend(hits.read().map(|hit| (frame, *hit)));
    story.hurts.extend(hurts.read().map(|hurt| (frame, *hurt)));
    let gardener = story.entity("Gardener");
    for death in died.read() {
        story.died.push((frame, *death));
        if death.entity == gardener {
            story.fell_at = gardeners.get(gardener).ok().map(|(at, _)| at.translation);
        }
    }
    if let Ok((at, health)) = gardeners.get(gardener)
        && health.is_dead()
    {
        story.lay_at = Some(at.translation);
    }
    story
        .revived
        .extend(revived.read().map(|back| (frame, back.entity)));
    story
        .blasted
        .extend(blasted.read().map(|blast| (frame, *blast)));
    let story = &mut *story;
    for (_, entity, _) in &story.cast {
        if !entities.contains(*entity) && !story.gone.iter().any(|(gone, _)| gone == entity) {
            story.gone.push((*entity, frame));
        }
    }
}

/// What the checks read of the garden as it is at the end.
type Ending<'w, 's> = (
    Query<'w, 's, (&'static Transform, &'static Health, &'static Gardener)>,
    Query<'w, 's, &'static Health, With<Mossling>>,
    Query<'w, 's, &'static Spawner>,
    Query<'w, 's, (&'static Health, &'static Resistance), With<Beetle>>,
    Query<'w, 's, (Entity, &'static Bar), With<HealthBar>>,
    Query<'w, 's, (&'static Quad, &'static ChildOf)>,
);

fn checks(
    stats: Res<FrameStats>,
    mut story: ResMut<Story>,
    (gardeners, mosslings, spawners, beetles, bars, quads): Ending,
) {
    if story.reported || story.check_at.is_none_or(|at| stats.frame < at) {
        return;
    }
    story.reported = true;
    let story = &*story;
    let mut t = Checks::new();
    let who = |name: &str| story.entity(name);
    let gardener = who("Gardener");
    // What `target` was hurt by: the frame it was read on, how much, which kind, how
    // much was left.
    let hurts = |target: Entity| -> Vec<(u32, f32, u8, f32)> {
        story
            .hurts
            .iter()
            .filter(|(_, hurt)| hurt.target == target)
            .map(|(frame, hurt)| (*frame, hurt.damage.amount, hurt.damage.kind, hurt.left))
            .collect()
    };
    // The hits that landed on `target`, with their frames.
    let landed = |target: Entity| -> Vec<(u32, HitLanded)> {
        story
            .hits
            .iter()
            .filter(|(_, hit)| hit.target == target)
            .copied()
            .collect()
    };
    let died = |entity: Entity| {
        story
            .died
            .iter()
            .find(|(_, death)| death.entity == entity)
            .map(|(frame, _)| *frame)
    };
    let gone = |entity: Entity| {
        story
            .gone
            .iter()
            .find(|(gone, _)| *gone == entity)
            .map(|(_, frame)| *frame)
    };
    let burst = |source: Entity| {
        story
            .blasted
            .iter()
            .find(|(_, blast)| blast.source == source)
            .map(|(frame, blast)| (*frame, *blast))
    };
    let first = story.first.unwrap_or_default();

    // -- The garden, as its file and the kinds made it ---------------------------------
    let count = |kind: &str| story.kinds.iter().filter(|has| **has == kind).count();
    let counts = [
        "Gardener",
        "Gate",
        "Beetle",
        "Mossling",
        "Sporepod",
        "Dewdrop",
        "Scarecrow",
    ]
    .map(count);
    println!("the garden: {counts:?} of the seven kinds");
    t.check(
        "the garden arrived: a gardener, a gate, a beetle, two mosslings, four pods, a dewdrop, a scarecrow",
        counts == [1, 1, 1, 2, 4, 1, 1],
    );
    t.check(
        "the gardener: 5 health, 0.6 s without harm after a hurt, back at the gate 1.5 s after dying, on side 1",
        first.gardener,
    );
    t.check(
        "the beetle: 6 health and a shell that takes a quarter of physical damage and all of fire",
        first.beetle,
    );
    t.check("the mosslings: 4 health, and fire twice", first.mossling);
    t.check(
        "the scarecrow's rules were typed in Blender: 2 health, side 1, pushed by hits, gone 0.5 s after dying, no fire",
        first.scarecrow,
    );
    t.check(
        "a pod bursts for 2 within 2 metres; the deathcap's own values make it 5 within 3, of spores",
        first.deathcap,
    );

    // -- The beetle: a jar, then the hoe against its shell ------------------------------
    let beetle = who("Beetle.A");
    let on_beetle = hurts(beetle);
    println!(
        "the beetle was hurt {on_beetle:?}, died {:?}, gone {:?}",
        died(beetle),
        gone(beetle)
    );
    t.check(
        "the jar struck the beetle: 1 of fire and the embers' 3, both in one frame and whole through the shell",
        on_beetle.len() >= 2
            && (on_beetle[0].1, on_beetle[0].2, on_beetle[0].3) == (1.0, kind::FIRE, 5.0)
            && (on_beetle[1].1, on_beetle[1].2, on_beetle[1].3) == (3.0, kind::FIRE, 2.0)
            && on_beetle[0].0 == on_beetle[1].0,
    );
    let blows: Vec<_> = on_beetle.iter().skip(2).collect();
    t.check(
        "the hoe's 2 was half a point to it, four times: 1.5, 1, 0.5 and nothing left",
        blows.len() == 4
            && blows
                .iter()
                .all(|blow| (blow.1, blow.2) == (0.5, kind::PHYSICAL))
            && blows.iter().map(|blow| blow.3).eq([1.5, 1.0, 0.5, 0.0]),
    );
    t.check(
        "six hits landed on it and all six hurt, each by what its HitLanded says once the shell's rule has been at it",
        landed(beetle)
            .iter()
            .map(|(frame, hit)| (*frame, hit.damage.amount, hit.damage.kind))
            .eq(on_beetle.iter().map(|hurt| (hurt.0, hurt.1, hurt.2)))
            && on_beetle.len() == 6,
    );
    t.check(
        "it died of the fourth blow, once, and was gone 0.3 s later",
        died(beetle).is_some_and(|at| at == blows.last().map_or(0, |blow| blow.0))
            && story
                .died
                .iter()
                .filter(|(_, death)| death.entity == beetle)
                .count()
                == 1
            && gone(beetle) == died(beetle).map(|at| at + 19),
    );
    let on_gardener = hurts(gardener);
    println!("the gardener was hurt {on_gardener:?}");
    let bites: Vec<_> = on_gardener
        .iter()
        .filter(|hurt| hurt.2 == kind::PHYSICAL)
        .collect();
    t.check(
        "the beetle bit twice, a second apart, 1 each: the gardener had 3",
        bites.len() == 2
            && bites[1].0 == bites[0].0 + 60
            && bites
                .iter()
                .map(|bite| (bite.1, bite.3))
                .eq([(1.0, 4.0), (1.0, 3.0)]),
    );

    // -- The mosslings: fire twice, and a hedge ----------------------------------------
    let (open, hidden) = (who("Mossling.A"), who("Mossling.B"));
    let on_open = hurts(open);
    let embers = story
        .blasted
        .iter()
        .filter(|(_, blast)| blast.attacker == gardener)
        .nth(1);
    println!("the mossling in the open was hurt {on_open:?}; the embers {embers:?}");
    t.check(
        "the mossling in the open took the jar's 1 as 2 and the embers' 3 as 6, and died",
        on_open
            .iter()
            .map(|hurt| (hurt.1, hurt.2))
            .eq([(2.0, kind::FIRE), (6.0, kind::FIRE)])
            && died(open).is_some(),
    );
    let reach = embers.map(|(_, blast)| blast.centre.distance(story.place("Mossling.B")));
    println!("the mossling behind the hedge was {reach:?} m from the embers");
    t.check(
        "the one behind the hedge was within the embers' 2.5 metres, and the hedge sheltered it: nothing landed",
        reach.is_some_and(|reach| reach < 2.5)
            && landed(hidden).is_empty()
            && mosslings.iter().any(|health| health.now == 4.0),
    );

    // -- The pods: a chain, a frame apart ------------------------------------------------
    let pods = ["Pod.A", "Pod.B", "Pod.C"].map(who);
    let bursts = pods.map(burst);
    println!(
        "the pods died {:?}, burst {:?}, gone {:?}",
        pods.map(died),
        bursts.map(|burst| burst.map(|(frame, _)| frame)),
        pods.map(gone)
    );
    let first_burst = bursts[0].map_or(0, |(frame, _)| frame);
    t.check(
        "one blow killed the first pod; it burst the frame after it died, the second a frame later, the third a frame after that",
        died(pods[0]).is_some()
            && bursts
                .iter()
                .enumerate()
                .all(|(n, burst)| burst.is_some_and(|(frame, _)| frame == first_burst + n as u32))
            && died(pods[0]) == Some(first_burst - 1)
            && died(pods[1]) == Some(first_burst)
            && died(pods[2]) == Some(first_burst + 1),
    );
    t.check(
        "each pod was gone in the frame it burst",
        (0..3).all(|n| gone(pods[n]) == Some(first_burst + n as u32)),
    );
    let spores: Vec<_> = on_gardener.iter().filter(|hurt| hurt.2 == SPORE).collect();
    t.check(
        "the first burst took 2 of spores from the gardener: 1 left",
        spores
            .first()
            .is_some_and(|hurt| (hurt.0, hurt.1, hurt.3) == (first_burst, 2.0, 1.0)),
    );
    let second = landed(gardener)
        .iter()
        .any(|(frame, hit)| hit.source == pods[1] && *frame == first_burst + 1);
    t.check(
        "the second burst landed on the gardener a frame later and did not hurt: the time without harm",
        second && !on_gardener.iter().any(|hurt| hurt.0 == first_burst + 1),
    );

    // -- The dewdrop ---------------------------------------------------------------------
    let dew = who("Dew.A");
    // The bar's values are divided here as the game divides them, while it runs: a console
    // cuts the last bit off (3 / 5 is 0.59999996 there), and the compiler would round it.
    let full = core::hint::black_box(5.0_f32);
    let [one, three, four] = [1.0, 3.0, 4.0].map(|now: f32| now / full);
    t.check(
        "the dewdrop gave 2 and was gone: the bar went from a fifth to three fifths",
        gone(dew).is_some() && story.bar.windows(2).any(|pair| pair == [one, three]),
    );

    // -- The scarecrow and the deathcap ---------------------------------------------------
    let (scarecrow, deathcap) = (who("Scarecrow"), who("Deathcap"));
    let at_scarecrow = story.swung.get(5).copied().unwrap_or(0);
    let from_gardener = landed(scarecrow)
        .iter()
        .filter(|(_, hit)| hit.attacker == gardener)
        .count();
    println!(
        "the hoe swung at the scarecrow on frame {at_scarecrow}; hits on it {:?}",
        landed(scarecrow)
            .iter()
            .map(|(frame, hit)| (*frame, hit.damage.amount, hit.damage.kind))
            .collect::<Vec<_>>()
    );
    t.check(
        "the hoe passed through the scarecrow, which is on the gardener's side: no hit was sent",
        story.swung.len() == 7 && from_gardener == 0,
    );
    let cap = burst(deathcap);
    let cap_frame = cap.map_or(0, |(frame, _)| frame);
    t.check(
        "the deathcap's burst took 5 of spores from the gardener, who had 3, and killed it",
        spores
            .last()
            .is_some_and(|hurt| (hurt.0, hurt.1, hurt.3) == (cap_frame, 5.0, 0.0))
            && died(gardener) == Some(cap_frame),
    );
    let pushed = landed(scarecrow)
        .iter()
        .find(|(_, hit)| hit.source == deathcap)
        .map(|(_, hit)| (hit.damage.knock, hit.normal));
    println!(
        "the scarecrow: {pushed:?}, died {:?}, gone {:?}",
        died(scarecrow),
        gone(scarecrow)
    );
    t.check(
        "and the scarecrow, 2.2 metres from it: spores are no side's, so it died too, and was gone 0.5 s later",
        died(scarecrow) == Some(cap_frame) && gone(scarecrow) == Some(cap_frame + 31),
    );
    t.check(
        "the burst said how hard it pushes (3) and which way: away from its middle",
        pushed.is_some_and(|(knock, normal)| {
            let away = (story.place("Scarecrow") - story.place("Deathcap")).with_y(0.0);
            knock == 3.0 && normal.with_y(0.0).dot(away) < 0.0
        }),
    );

    // -- Coming back -----------------------------------------------------------------------
    let end = gardeners.get(gardener).ok();
    println!(
        "the gardener fell at {:?}, lay at {:?}, revived {:?}, is at {:?} with {:?}",
        story.fell_at,
        story.lay_at,
        story.revived,
        end.map(|(at, ..)| at.translation),
        end.map(|(_, health, _)| health.now)
    );
    t.check(
        "dead, the gardener lay where it fell",
        story
            .fell_at
            .zip(story.lay_at)
            .is_some_and(|(fell, lay)| fell.distance(lay) < 0.01),
    );
    t.check(
        "a second and a half after dying it stood at the gate, whole",
        end.is_some_and(|(at, health, _)| {
            at.translation
                .with_y(0.0)
                .distance(story.place("Gate").with_y(0.0))
                < 0.01
                && health.now == 5.0
        }) && story.revived.len() == 1
            && story.revived[0] == (died(gardener).unwrap_or(0) + 91, gardener),
    );
    println!("the bar showed {:?}", story.bar);
    t.check(
        "the bar showed every step: 0.8, 0.6, 0.2, 0.6, 0 and 1",
        story.bar == [four, three, one, three, 0.0, 1.0]
            && bars.iter().all(|(_, bar)| bar.value == 1.0),
    );
    // (The kit draws a bar as two rectangles, its children: the back, and the filled part.)
    let drawn: Vec<f32> = quads
        .iter()
        .filter(|(_, parent)| bars.contains(parent.parent()))
        .map(|(quad, _)| quad.size.x)
        .collect();
    t.check(
        "the bar is on the screen: its back, and in front of it as much as is filled, all of it now",
        drawn == [BAR.x, BAR.x],
    );

    // -- The burrow ----------------------------------------------------------------------
    let burrow = spawners.iter().next();
    println!(
        "the burrow made {:?}, {:?} alive; beetles now {}",
        burrow.map(|burrow| burrow.made),
        burrow.map(|burrow| burrow.alive().len()),
        beetles.iter().count()
    );
    t.check(
        "the burrow made two beetles and waits with the third: two at a time",
        burrow.is_some_and(|burrow| burrow.made == 2 && burrow.alive().len() == 2)
            && beetles.iter().count() == 2
            && beetles
                .iter()
                .all(|(health, shell)| health.now == 6.0 && shell.share_of(kind::PHYSICAL) == 0.25),
    );
    println!(
        "in all: {} hits landed, {} hurt, {} died, {} blasts",
        story.hits.len(),
        story.hurts.len(),
        story.died.len(),
        story.blasted.len()
    );
    t.check(
        "in all the engine sent 18 hits; the rules let 17 of them hurt, and 8 things died",
        (story.hits.len(), story.hurts.len(), story.died.len()) == (18, 17, 8),
    );
    t.check("something was drawn", stats.triangles > 100);
    t.finish();
}
