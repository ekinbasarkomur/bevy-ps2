//! The gardener: the one the player walks.
//!
//! In Blender: an empty with `Kind` = `Gardener`; `Gate` names the object it comes
//! back to.
//!
//! The rules it is given, each from the library and each one line of `setup`:
//!
//! - [`Health`]: five, and 0.6 seconds in which nothing hurts after something did;
//! - [`Team`]: the gardener's side. The hoe and the jar attack for the gardener, so
//!   they pass through anything else on that side (the scarecrow);
//! - [`ComeBack`]: a second and a half after dying it stands at the gate, whole;
//! - [`TellRevived`]: a [`Revived`](rules::Revived) message says when, for the game.
//!
//! What it does to others is the engine's: the hoe is a [`Hitbox`] that is on for a
//! fifth of a second after a swing begins ([`HitboxWindow`]); a jar is a
//! [`Projectile`] with a [`BlastOnHit`], a blast where it ends. What they *carry* is
//! data, the two constants below: how much, and which kind.
use crate::{layer, side};
use bevy_app::prelude::*;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::prelude::*;
use bevy_ecs::system::EntityCommands;
use bevy_math::Vec3;
use bevy_ps2::{
    Blast, BlastOnHit, Collider, Color, Damage, FaceMovement, Field, Fields, HitFilter, Hitbox,
    HitboxWindow, Kind, KindInfo, KindShape, Mesh3d, MeshId, Model, MoveIntent, Projectile, Unit,
};
use bevy_transform::components::Transform;
use rules::{ComeBack, Health, Team, TellRevived, kind};

/// A blow of the hoe: 2, physical (the kind a `Damage` is unless it says otherwise).
pub const HOE: Damage = Damage::new(2.0);
/// What a jar does to the one it strikes: 1, fire.
pub const JAR: Damage = Damage::new(1.0).of_kind(kind::FIRE);
/// And the embers where it breaks: 3 of fire at the middle, less further out, nothing
/// past two and a half metres, and nothing behind a wall.
pub const EMBERS: Blast = Blast::new(2.5, Damage::new(3.0).of_kind(kind::FIRE)).blocked_by_walls();
/// How a jar leaves the hand: metres a second forwards and upwards. It comes down
/// about 2.8 metres ahead.
const THROW: (f32, f32) = (4.0, 2.0);

/// What every gardener carries.
#[derive(Component, Debug)]
pub struct Gardener {
    /// The entity with the hoe's hit area.
    pub hoe: Entity,
    /// How many times it has swung, and how many jars it has thrown.
    pub swings: u32,
    pub jars: u32,
}

/// What the gardener is asked to do this frame, by the pad or by the script. (Where to
/// walk is its `MoveIntent`.)
#[derive(Component, Debug, Default)]
pub struct Wish {
    pub swing: bool,
    pub throw: bool,
}

/// What a thrown jar looks like: made once, by the game's `setup`.
#[derive(Resource)]
pub struct JarLook(pub MeshId);

impl Kind for Gardener {
    const NAME: &'static str = "Gardener";
    const FIELDS: &'static [Field] = &[
        Field::number("Health", 5.0)
            .range(1.0, 100.0)
            .about("How much it takes before it dies"),
        Field::number("Safe", 0.6)
            .range(0.0, 10.0)
            .unit(Unit::Seconds)
            .about("After something hurt it, nothing does for this long"),
        Field::number("Speed", 4.0)
            .range(0.0, 10.0)
            .unit(Unit::MetresPerSecond)
            .about("How fast it walks"),
        Field::number("Back", 1.5)
            .range(0.0, 60.0)
            .unit(Unit::Seconds)
            .about("How long after dying it comes back"),
        Field::object("Gate").about("The object it comes back to"),
    ];

    fn setup(entity: &mut EntityCommands, fields: &Fields) -> Self {
        let gardener = entity.id();
        let speed = fields.number("Speed");
        // The hoe: from the hands to the blade along the gardener's own -z, attacking
        // for the gardener, seeing the pests' layer.
        let hoe = entity
            .commands()
            .spawn((
                Hitbox::capsule(
                    Vec3::new(0.0, 0.6, -0.3),
                    Vec3::new(0.0, 0.6, -1.25),
                    0.25,
                    HOE,
                )
                .with_filter(HitFilter::mask(layer::PEST))
                .owned_by(gardener),
                HitboxWindow::time(0.0, 0.2),
                Transform::IDENTITY,
                ChildOf(gardener),
            ))
            .id();
        let mut back = ComeBack::after(fields.number("Back"));
        back.at = fields.entity("Gate");
        entity.insert((
            Model::prop("Gardener"),
            MoveIntent::default().speeds(speed, speed, speed),
            FaceMovement::default(),
            Collider::sphere(0.35)
                .with_offset(Vec3::Y * 0.5)
                .with_layers(layer::GARDENER, 0),
            Wish::default(),
            // The rules.
            Health::new(fields.number("Health")).invulnerable_for(fields.number("Safe")),
            Team(side::GARDENER),
            back,
            TellRevived::default(),
        ));
        Gardener {
            hoe,
            swings: 0,
            jars: 0,
        }
    }

    fn systems(app: &mut App) {
        app.add_systems(Update, act);
    }

    fn info() -> KindInfo {
        KindInfo::new(Self::NAME)
            .about("The one the player walks: a hoe, ember jars, five health")
            .group("Garden")
            .shape(KindShape::Cone, 0.6)
            .color(Color(70, 110, 190))
            .model("PROP_Gardener")
    }
}

/// Every frame: what the gardener was asked to do. A dead gardener does nothing.
pub fn act(
    mut commands: Commands,
    look: Option<Res<JarLook>>,
    mut gardeners: Query<(
        Entity,
        &mut Gardener,
        &mut Wish,
        &mut MoveIntent,
        &Transform,
        &Health,
    )>,
    mut hoes: Query<&mut HitboxWindow>,
) {
    for (entity, mut gardener, mut wish, mut intent, at, health) in &mut gardeners {
        let (swing, throw) = (wish.swing, wish.throw);
        (wish.swing, wish.throw) = (false, false);
        if health.is_dead() {
            intent.stop();
            continue;
        }
        if swing && let Ok(mut window) = hoes.get_mut(gardener.hoe) {
            // The hit area is on for the next fifth of a second, and hits each thing
            // once in that time.
            window.start();
            gardener.swings += 1;
        }
        if throw {
            let forwards = at.rotation * Vec3::NEG_Z;
            let jar = commands
                .spawn((
                    Projectile::new(forwards * THROW.0 + Vec3::Y * THROW.1, JAR)
                        .with_radius(0.12)
                        .with_gravity(9.8)
                        .with_life(3.0)
                        .with_filter(HitFilter::mask(layer::PEST))
                        .owned_by(entity),
                    // Where it ends, on a pest or on the ground: the embers, for the
                    // gardener, who is not burnt by them.
                    BlastOnHit::new(EMBERS.owned_by(entity)),
                    Transform::from_translation(at.translation + Vec3::Y + forwards * 0.5),
                ))
                .id();
            if let Some(look) = &look {
                commands
                    .entity(jar)
                    .insert(Mesh3d::new(look.0, Color(230, 120, 40)));
            }
            gardener.jars += 1;
        }
    }
}
