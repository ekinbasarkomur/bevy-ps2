//! Aim assist by property: put [`AimTarget`] on whatever may be aimed at (in code, or
//! with the custom property `AimTarget` in Blender once the game has registered it, see
//! [`PropertyApp`](crate::PropertyApp)), put [`AimAssist`] on the camera, and read the
//! camera's [`AimHelp`] each frame. No list of targets is passed anywhere: the engine
//! finds every entity that carries the component.
//!
//! Underneath is the plain [`Assist::help_scored`] (and [`Assist::help`]), for tests and
//! for a game that keeps its own list. A game that never makes an [`AimAssist`] has none
//! of this code: the job is enlisted from the component's `on_add` (see
//! [`crate::jobs`]). (Measured on the console build, 26 December 2026: with
//! `#[require(AimHelp)]` on `AimAssist`, `quads`, which uses none of this, came out
//! 1.5 KB larger, so the hook adds the `AimHelp` instead. Marking these functions
//! `#[inline]` as in `hits.rs` made the web build of `quads` 7 KB larger, so they are
//! not.)
//!
//! `docs/collision.md`, "Aim assist by property", is the guide.
use crate::hits::{Assist, AssistHelp};
use crate::jobs;
use crate::scene::{Properties, SceneId, Scenes, Value};
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Vec2, Vec3};
use bevy_time::Time;
use bevy_transform::components::GlobalTransform;
use ps2_rt::float::{atan2, sqrt};

/// Something that may be aimed at: every [`AimAssist`] camera is helped onto entities
/// that carry this (and a `GlobalTransform`). Remove it and the entity no longer pulls.
///
/// From Blender: the custom property `AimTarget` (its value, if a number, is the
/// priority; an on/off switch arrives as 1) and, beside it, `AimHeight` (metres above
/// the object's origin to aim at). The game registers it once:
/// `app.property::<AimTarget>("AimTarget")`.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct AimTarget {
    /// How much this target is preferred: each step adds [`AimAssist::priority`] to its
    /// score. 0 for an ordinary target; more for a boss, less (negative) for a crate.
    pub priority: f32,
    /// Where on the entity to aim, from its origin in its own space (a figure's origin is
    /// at its feet: aim at its chest).
    pub offset: Vec3,
}

impl Default for AimTarget {
    fn default() -> Self {
        AimTarget {
            priority: 0.0,
            offset: Vec3::ZERO,
        }
    }
}

impl crate::FromProperty for AimTarget {
    /// `AimTarget` = a number is the priority (a switch's on is 1, text is 0);
    /// `AimHeight` beside it lifts the aim point. Off (0, not ticked, `off`) is not a
    /// target ([`Value::is_on`]).
    fn from_property(value: &Value, all: &Properties) -> Option<Self> {
        value.is_on().then_some(AimTarget {
            priority: value.number().unwrap_or(0.0),
            offset: Vec3::Y * all.number("AimHeight").unwrap_or(0.0),
        })
    }
}

/// Where an [`AimAssist`] looks from.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum AimFrom {
    /// The entity's own `GlobalTransform`: its place and the way its −z axis points. Right
    /// for a camera whose transform is set from its angles every frame (first person).
    #[default]
    Transform,
    /// Angles the game writes each frame: the eye, and the yaw and pitch the camera is
    /// *told* to have (see [`Assist`]: a camera that eases towards its angles must give
    /// these, not the eased view). Yaw 0 looks along −z, more turns left; pitch is
    /// radians above level.
    Angles { eye: Vec3, yaw: f32, pitch: f32 },
}

/// Aim assist on a camera (or any entity that aims): every frame the engine looks at
/// every [`AimTarget`] and writes the help into this entity's [`AimHelp`], which the
/// game adds to its yaw and pitch.
///
/// ```ignore
/// commands.spawn((Camera3d::default(), Transform::default(), AimAssist::default()));
///
/// fn look(mut cameras: Query<(&AimHelp, &mut Look)>) {
///     for (help, mut look) in &mut cameras {
///         look.yaw += help.turn.x;
///         look.pitch += help.turn.y;
///     }
/// }
/// ```
///
/// The help is worked out once a frame after the game's `Update`, when every entity's
/// place is known, so the game reads in its `Update` what the last frame left. An
/// [`AimHelp`] is added with it (when its commands are applied); removing the component
/// sets that back to [`AimHelp::NONE`].
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_aim, on_remove = forget_aim)]
pub struct AimAssist {
    /// The cone, pull, slow-down, reach and preference ([`Assist`]).
    pub assist: Assist,
    /// Where it looks from.
    pub from: AimFrom,
    /// What one step of [`AimTarget::priority`] adds to a target's score. A target's
    /// closeness counts from 0 (at the edge of the cone, or of the reach for
    /// [`AssistPrefer::Nearest`](crate::AssistPrefer::Nearest)) to 1 (dead centre, or at
    /// the eye), so with 1 (the default) a higher priority always wins inside the cone;
    /// 0.2 lets it win only between targets about equally close.
    pub priority: f32,
    /// What the target that helped last frame adds to its score: a lead the others must
    /// beat before the help moves to them, so that between two targets about equally
    /// close it does not flip from one to the other every frame. 0 turns it off.
    pub stick: f32,
    /// A level whose walls hide targets (a target behind one does not pull).
    pub level: Option<SceneId>,
}

impl Default for AimAssist {
    fn default() -> Self {
        AimAssist {
            assist: Assist::default(),
            from: AimFrom::Transform,
            priority: 1.0,
            stick: 0.25,
            level: None,
        }
    }
}

/// What an [`AimAssist`] made of this frame: add `turn` to the yaw (`x`) and pitch (`y`),
/// multiply the stick's turn by `slow`. `target` is the entity that helps (for a
/// crosshair that changes over it, and for the stickiness).
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct AimHelp {
    pub turn: Vec2,
    pub slow: f32,
    pub target: Option<Entity>,
}

impl AimHelp {
    /// No target: no turn, the stick at its usual speed.
    pub const NONE: AimHelp = AimHelp {
        turn: Vec2::ZERO,
        slow: 1.0,
        target: None,
    };
}

impl Default for AimHelp {
    fn default() -> Self {
        AimHelp::NONE
    }
}

/// The eye, yaw and pitch of a view that looks along `forward` from `eye`.
fn angles_of(eye: Vec3, forward: Vec3) -> (Vec3, f32, f32) {
    let flat = sqrt(forward.x * forward.x + forward.z * forward.z);
    (eye, atan2(-forward.x, -forward.z), atan2(forward.y, flat))
}

/// Each [`AimAssist`] gets an [`AimHelp`] beside it (unless it has one), and the first
/// puts [`aim`] on the late list. (Not `#[require(AimHelp)]`: that put code into every
/// game, `quads` 1.5 KB larger on the console.)
fn enlist_aim(mut world: DeferredWorld, context: HookContext) {
    world
        .commands()
        .entity(context.entity)
        .insert_if_new(AimHelp::NONE);
    jobs::enlist_late::<AimAssist>(&mut world, |world, state, _| {
        jobs::with::<Aiming>(world, state, |(time, scenes, cameras, targets)| {
            aim(time, scenes, cameras, targets)
        });
    });
}

/// Without its assist, an entity is helped no more.
fn forget_aim(mut world: DeferredWorld, context: HookContext) {
    if let Some(mut help) = world.get_mut::<AimHelp>(context.entity) {
        *help = AimHelp::NONE;
    }
}

/// What [`aim`] reads and changes.
type Aiming<'w, 's> = (
    Res<'w, Time>,
    Option<Res<'w, Scenes>>,
    Query<
        'w,
        's,
        (
            &'static AimAssist,
            Option<&'static GlobalTransform>,
            &'static mut AimHelp,
        ),
    >,
    Query<'w, 's, (Entity, &'static AimTarget, &'static GlobalTransform)>,
);

/// One frame of aim assist for every [`AimAssist`], among every [`AimTarget`]. Nothing
/// is allocated: the targets are walked once to choose, and the chosen one is found
/// again by its place in the walk.
fn aim(
    time: Res<Time>,
    scenes: Option<Res<Scenes>>,
    mut cameras: Query<(&AimAssist, Option<&GlobalTransform>, &mut AimHelp)>,
    targets: Query<(Entity, &AimTarget, &GlobalTransform)>,
) {
    let seconds = time.delta_secs();
    for (aim, place, mut help) in &mut cameras {
        let (eye, yaw, pitch) = match (aim.from, place) {
            (AimFrom::Angles { eye, yaw, pitch }, _) => (eye, yaw, pitch),
            (AimFrom::Transform, Some(place)) => {
                angles_of(place.translation(), place.forward().into())
            }
            (AimFrom::Transform, None) => {
                *help = AimHelp::NONE;
                continue;
            }
        };
        let level = aim
            .level
            .and_then(|level| scenes.as_deref()?.collision(level));
        let last = help.target;
        let points = targets.iter().map(|(entity, target, at)| {
            let bonus =
                target.priority * aim.priority + if Some(entity) == last { aim.stick } else { 0.0 };
            (at.transform_point(target.offset), bonus)
        });
        let found = aim
            .assist
            .help_scored(eye, yaw, pitch, points, level, seconds);
        *help = to_aim_help(found, |index| targets.iter().nth(index).map(|(e, ..)| e));
    }
}

/// An [`AssistHelp`] with the target's index turned into its entity.
fn to_aim_help(found: AssistHelp, entity: impl FnOnce(usize) -> Option<Entity>) -> AimHelp {
    AimHelp {
        turn: found.turn,
        slow: found.slow,
        target: found.target.and_then(entity),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FromProperty;
    use alloc::string::String;
    use alloc::vec;

    #[test]
    fn a_blender_property_makes_a_target() {
        let all = Properties(vec![
            (String::from("AimTarget"), Value::Number(3.0)),
            (String::from("AimHeight"), Value::Number(1.2)),
        ]);
        let target = AimTarget::from_property(&Value::Number(3.0), &all).unwrap();
        assert_eq!(target.priority, 3.0);
        assert_eq!(target.offset, Vec3::new(0.0, 1.2, 0.0));
        // Text, or no height: priority 0, aimed at the origin.
        let plain =
            AimTarget::from_property(&Value::Text(String::from("yes")), &Properties::default());
        assert_eq!(plain, Some(AimTarget::default()));
    }

    #[test]
    fn a_view_along_minus_z_has_no_yaw_or_pitch() {
        let (_, yaw, pitch) = angles_of(Vec3::ZERO, Vec3::NEG_Z);
        assert!(yaw.abs() < 1e-6 && pitch.abs() < 1e-6);
        // Looking left (−x) is a quarter turn of yaw; up a little is pitch above 0.
        let (_, yaw, pitch) = angles_of(Vec3::ZERO, Vec3::new(-1.0, 0.1, 0.0));
        assert!((yaw - core::f32::consts::FRAC_PI_2).abs() < 1e-4 && pitch > 0.09);
    }
}
