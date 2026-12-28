//! Placing a limb so that its end reaches a point (inverse kinematics, "IK"), and feet
//! that stand on the ground under them.
//!
//! - [`two_bone_ik`] works out how to turn the two bones of an arm or a leg (upper arm
//!   and forearm, thigh and shin) so that the hand or the ankle comes to a point, with
//!   the elbow or knee bending towards a side you choose. It is plain arithmetic on
//!   three points; use it on any bones.
//! - [`FootIk`] uses it every frame on a character's legs: after the animation has
//!   posed the bones, each foot is raised or lowered to the floor under it (a step, a
//!   slope), and the hips come down when one foot has to reach lower.
//!
//! No `acos` or `asin` is used: on the console every one would be a long call to a
//! software routine. The knee's place comes from the law of cosines on squared
//! lengths, and the turns are built from directions (two frames of three axes, made
//! into a rotation), which needs only square roots, which the console's FPU does in
//! one instruction.
//!
//! [`FootIk`] is a job (see [`crate::jobs`]): a game that never makes one has none of
//! its code.
use crate::jobs::{self, State};
use crate::scene::{AnimationPlayer, Scenes};
use alloc::borrow::Cow;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Affine3A, Mat3A, Quat, Vec3, Vec3A};
use bevy_transform::components::Transform;
use core::time::Duration;

/// Square root on the console's FPU (one instruction) and the usual one elsewhere.
#[inline]
fn sqrt(value: f32) -> f32 {
    ps2_rt::float::sqrt(value)
}

/// `v` made length 1, or `None` if it is too short to have a direction.
#[inline]
pub(crate) fn direction(v: Vec3A) -> Option<Vec3A> {
    let squared = v.length_squared();
    (squared > 1e-12).then(|| v * (1.0 / sqrt(squared)))
}

/// The turn that takes the frame (`from`, `normal_from`) onto (`to`, `normal_to`). Each
/// pair must be two directions of length 1 at right angles. Unlike the shortest turn
/// between two directions, this one also says how the limb rolls about itself, and it
/// works when the two directions point opposite ways.
fn frame_turn(from: Vec3A, normal_from: Vec3A, to: Vec3A, normal_to: Vec3A) -> Quat {
    let old = Mat3A::from_cols(from, normal_from, from.cross(normal_from));
    let new = Mat3A::from_cols(to, normal_to, to.cross(normal_to));
    // `old` is a pure rotation, so its inverse is its transpose.
    Quat::from_mat3a(&(new * old.transpose())).normalize()
}

/// Turns a two-bone limb so that its end reaches `target`.
///
/// `root`, `mid` and `end` are where the limb's three joints are now, in the world (a
/// shoulder, an elbow and a wrist; a hip, a knee and an ankle). `pole` is a direction
/// in the world that says which way the middle joint should bend: forwards for a knee,
/// backwards for an elbow. Only its part across the line from `root` to `target` counts.
/// If it lies along that line, the side the limb bends to now is kept.
///
/// Gives two turns in the world's axes:
/// - the first turns the whole limb about `root`: `mid` goes to
///   `root + first * (mid - root)`;
/// - the second then turns the lower bone about the middle joint's new place: the end
///   goes to `new_mid + second * first * (end - mid)`.
///
/// Out of reach, the limb points straight at the target; nearer than the two bones can
/// fold, it folds as far as they allow. The bones' lengths never change.
///
/// To turn a bone this way when it has a parent, see [`turn_in_parent`].
pub fn two_bone_ik(
    root: Vec3A,
    mid: Vec3A,
    end: Vec3A,
    target: Vec3A,
    pole: Vec3A,
) -> (Quat, Quat) {
    let (upper, lower) = (mid - root, end - mid);
    let (a2, b2) = (upper.length_squared(), lower.length_squared());
    if a2 < 1e-12 || b2 < 1e-12 {
        return (Quat::IDENTITY, Quat::IDENTITY);
    }
    let (a, b) = (sqrt(a2), sqrt(b2));
    let u1 = upper * (1.0 / a);
    // Where to reach: along `d`, `c` from the root, as far as the bones allow.
    let to_target = target - root;
    let d = direction(to_target)
        .or_else(|| direction(end - root))
        .unwrap_or(u1);
    let c = sqrt(to_target.length_squared()).clamp((a - b).abs(), a + b);
    // Which side the middle joint goes: the pole's part across the line, else the side
    // the limb bends to now, else any side.
    let across = |v: Vec3A| direction(v - d * v.dot(d));
    let side = across(pole)
        .or_else(|| across(upper))
        .unwrap_or_else(|| d.any_orthonormal_vector());
    // Law of cosines with squared lengths: the middle joint is `x` along the line and
    // `h` to the side of it. `h` is worked out as Heron's formula has it (a product of
    // sums that are never negative) and not as `a² − x²`, which loses most of its digits
    // when the limb is nearly straight.
    let half = 0.5 / c.max(1e-12);
    let x = (a2 - b2 + c * c) * half;
    let heron = (b - a + c).max(0.0) * (a + b - c).max(0.0) * (a - b + c).max(0.0) * (a + b + c);
    let h = sqrt(heron) * half;
    let new_mid = root + d * x + side * h;
    let new_end = root + d * c;
    // The plane of the limb, before and after (its normal across it).
    let normal_after = d.cross(side);
    let normal_before = direction(lower.cross(upper))
        .or_else(|| direction(u1.cross(pole - u1 * pole.dot(u1))))
        .unwrap_or_else(|| u1.any_orthonormal_vector());
    let u2 = direction(new_mid - root).unwrap_or(d);
    let first = frame_turn(u1, normal_before, u2, normal_after);
    // The lower bone, as the first turn left it, onto its place; about the plane's normal.
    let lower_now = direction(first * lower).unwrap_or(u2);
    let lower_wanted = direction(new_end - new_mid).unwrap_or(d);
    let second = frame_turn(lower_now, normal_after, lower_wanted, normal_after);
    (first, second)
}

/// A turn given in the world's axes, as a bone's own rotation is written: for a bone
/// whose parent is turned `parent` in the world, the rotation to put before the bone's
/// own `Transform::rotation` so that it turns by `turn` in the world.
///
/// ```ignore
/// bone.rotation = turn_in_parent(turn, parent_rotation) * bone.rotation;
/// ```
#[inline]
pub fn turn_in_parent(turn: Quat, parent: Quat) -> Quat {
    (parent.inverse() * turn * parent).normalize()
}

/// The rotation part of a place in the world, without its scale.
pub(crate) fn rotation_of(place: &Affine3A) -> Quat {
    let m = place.matrix3;
    let unit = |v: Vec3A| v * (1.0 / sqrt(v.length_squared()).max(1e-12));
    Quat::from_mat3a(&Mat3A::from_cols(
        unit(m.x_axis),
        unit(m.y_axis),
        unit(m.z_axis),
    ))
    .normalize()
}

/// One leg of a [`FootIk`]: its bones by their names in Blender.
#[derive(Clone, Debug)]
pub struct Leg {
    /// The thigh: the bone that turns at the hip.
    pub hip: Cow<'static, str>,
    /// The shin: the bone that turns at the knee.
    pub knee: Cow<'static, str>,
    /// Where the leg ends.
    pub ankle: Ankle,
}

/// Where a [`Leg`] ends.
#[derive(Clone, Debug)]
pub enum Ankle {
    /// At a foot bone (its head is the ankle). The foot keeps the turn the animation
    /// gives it in the world, so it stays flat when the knee bends.
    Bone(Cow<'static, str>),
    /// At a point this far along the shin bone (its own y axis, from the knee), for an
    /// armature without foot bones. In the bone's own units: metres, unless the
    /// armature is scaled in Blender.
    AlongShin(f32),
}

impl Leg {
    /// A leg with a foot bone: thigh, shin and foot, by name.
    pub fn new(
        hip: impl Into<Cow<'static, str>>,
        knee: impl Into<Cow<'static, str>>,
        ankle: impl Into<Cow<'static, str>>,
    ) -> Leg {
        Leg {
            hip: hip.into(),
            knee: knee.into(),
            ankle: Ankle::Bone(ankle.into()),
        }
    }

    /// A leg without a foot bone: it ends `shin` along the shin from the knee.
    pub fn without_foot(
        hip: impl Into<Cow<'static, str>>,
        knee: impl Into<Cow<'static, str>>,
        shin: f32,
    ) -> Leg {
        Leg {
            hip: hip.into(),
            knee: knee.into(),
            ankle: Ankle::AlongShin(shin),
        }
    }
}

/// Feet on the ground: put it on the entity a character was spawned under (the one with
/// its [`AnimationPlayer`]), whose `Transform` is where its feet are on flat ground.
///
/// ```ignore
/// let hero = commands.spawn((Character::default(), Transform::default())).id();
/// scenes.spawn_under(skeleton, hero, &mut commands);
/// commands.entity(hero).insert(FootIk::new(
///     "Hips",
///     [Leg::new("Thigh.L", "Shin.L", "Foot.L"), Leg::new("Thigh.R", "Shin.R", "Foot.R")],
/// ));
/// ```
///
/// Every frame, after the animations (and blends) have posed the bones and before the
/// mesh is bent:
/// 1. under each ankle, the floor of the loaded levels is found (the highest floor at
///    most [`max_lift`](Self::max_lift) above the character's feet);
/// 2. each foot is to be raised or lowered by how far that floor is above or below the
///    character's own, at most `max_lift` up and [`max_drop`](Self::max_drop) down;
///    where there is no floor, it is left where the animation has it;
/// 3. if a foot has to go down, the hips (the bone `pelvis`) go down by as much, so the
///    leg can reach;
/// 4. each leg is turned at the hip and the knee ([`two_bone_ik`]) so its ankle comes
///    to the new place. The knee bends the way the animation bends it, or towards
///    [`pole`](Self::pole) where the animation has the leg straight.
///
/// Changes in the floor are followed smoothly ([`follow`](Self::follow)), and the whole
/// is mixed with the animation's pose by [`weight`](Self::weight): set it to 0 to turn
/// the feet off (in a jump, say) and back towards 1 to bring them in. The animation's
/// own steps and lifts are kept: a walking foot rises from the step it is on.
#[derive(Component, Clone, Debug)]
#[component(on_add = enlist)]
pub struct FootIk {
    /// The bone that carries both legs (the hips), moved down when a foot must reach
    /// lower than the character stands. `None`: the hips stay; a foot that cannot reach
    /// stays short.
    pub pelvis: Option<Cow<'static, str>>,
    /// The legs.
    pub legs: [Leg; 2],
    /// Which way the knees bend where the animation holds a leg straight, in the
    /// character's own axes. Forwards (+z, as Blender's −y exports) by default.
    pub pole: Vec3,
    /// How far a foot may be raised, in metres (the highest step it climbs): 0.5.
    pub max_lift: f32,
    /// How far a foot may be lowered, in metres: 0.5.
    pub max_drop: f32,
    /// How much of the correction is used: 0 is the animation alone, 1 all of it.
    pub weight: f32,
    /// How quickly the feet follow a change in the floor under them: the share of the
    /// way covered in a second, as a rate (15: nearly there in a fifth of a second).
    /// 0 jumps there at once.
    pub follow: f32,
    found: Found,
    /// For each leg: how far its foot is raised now (smoothed).
    rise: [f32; 2],
    /// The bones this changed last frame: each one's entity, its `Transform` before the
    /// change and after it.
    touched: [(Entity, Transform, Transform); 7],
    touched_count: u8,
    solved: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Found {
    Waiting,
    /// The pelvis, then for each leg hip, knee and the foot bone (or none).
    Bones(Option<Entity>, [[Option<Entity>; 3]; 2]),
    /// The scene is there and a bone is missing.
    Missing,
}

impl FootIk {
    /// Feet on the ground for a character whose hips are the bone `pelvis`.
    pub fn new(pelvis: impl Into<Cow<'static, str>>, legs: [Leg; 2]) -> FootIk {
        FootIk {
            pelvis: Some(pelvis.into()),
            legs,
            pole: Vec3::Z,
            max_lift: 0.5,
            max_drop: 0.5,
            weight: 1.0,
            follow: 15.0,
            found: Found::Waiting,
            rise: [0.0; 2],
            touched: [(
                Entity::PLACEHOLDER,
                Transform::IDENTITY,
                Transform::IDENTITY,
            ); 7],
            touched_count: 0,
            solved: 0,
        }
    }

    /// The same with [`max_lift`](Self::max_lift) and [`max_drop`](Self::max_drop) set:
    /// how far up and down (in metres) a foot may be moved to the floor.
    pub fn reach(mut self, lift: f32, drop: f32) -> FootIk {
        (self.max_lift, self.max_drop) = (lift, drop);
        self
    }

    /// The same with [`pole`](Self::pole) set.
    pub fn pole(mut self, pole: Vec3) -> FootIk {
        self.pole = pole;
        self
    }

    /// How many feet were placed last frame (0 while the weight is 0, before the scene
    /// is spawned, or if a bone was not found).
    pub fn solved(&self) -> u8 {
        self.solved
    }

    /// How far each foot is raised now (negative: lowered), in metres, before the weight.
    pub fn rise(&self) -> [f32; 2] {
        self.rise
    }

    /// Whether every bone it names was found in the character's scene. `None` until the
    /// scene has been spawned.
    pub fn bones_found(&self) -> Option<bool> {
        match self.found {
            Found::Waiting => None,
            Found::Bones(..) => Some(true),
            Found::Missing => Some(false),
        }
    }

    fn touch(&mut self, entity: Entity, before: Transform, after: Transform) {
        if let Some(slot) = self.touched.get_mut(self.touched_count as usize) {
            *slot = (entity, before, after);
            self.touched_count += 1;
        }
    }
}

/// The first [`FootIk`] of a game puts [`place_feet`] on the plugin's list, after every
/// other job that moves things: the animations and blends have posed the bones by then.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_first::<FootIk>(&mut world, jobs::POSE, place_feet);
}

/// What [`place_feet`] reads and changes.
type Placing<'w, 's> = (
    Option<Res<'w, Scenes>>,
    Query<'w, 's, (Entity, &'static AnimationPlayer, &'static mut FootIk)>,
    Query<'w, 's, (&'static mut Transform, Option<&'static ChildOf>)>,
    Local<'s, Climb>,
);

/// Where `entity` is in the world now, from the `Transform`s of it and its parents
/// (their `GlobalTransform`s are last frame's until transforms are passed down).
pub(crate) fn world_of(
    entity: Entity,
    places: &Query<(&mut Transform, Option<&ChildOf>)>,
) -> Affine3A {
    let mut climb = Climb::default();
    climb.world(entity, places)
}

/// The most parents looked at, in case of a loop.
const HIGHEST: usize = 64;

/// The way from a bone up to the root it hangs from, with each one's own matrix: a limb's
/// joints are all on the way up from its end, so the hierarchy is climbed once for the
/// hand and the elbow and the shoulder are found on the way.
///
/// Good for as long as no `Transform` on the way changes: [`Climb::forget`] it then.
#[derive(Default)]
pub(crate) struct Climb(Vec<(Entity, Affine3A)>);

impl Climb {
    /// What was climbed counts no more: something on the way has moved.
    pub(crate) fn forget(&mut self) {
        self.0.clear();
    }

    /// Where `entity` is in the world now (see [`world_of`]).
    pub(crate) fn world(
        &mut self,
        entity: Entity,
        places: &Query<(&mut Transform, Option<&ChildOf>)>,
    ) -> Affine3A {
        let from = self.find(entity, places);
        self.from(from)
    }

    /// Where the parent of `entity` is; no place at all if it has none.
    pub(crate) fn above(
        &mut self,
        entity: Entity,
        places: &Query<(&mut Transform, Option<&ChildOf>)>,
    ) -> Affine3A {
        let from = self.find(entity, places);
        self.from(from + 1)
    }

    /// Where on the way `entity` is: climbed from there if it is not on it.
    fn find(
        &mut self,
        entity: Entity,
        places: &Query<(&mut Transform, Option<&ChildOf>)>,
    ) -> usize {
        if let Some(found) = self.0.iter().position(|(on, _)| *on == entity) {
            return found;
        }
        self.0.clear();
        let mut at = Some(entity);
        while let Some(this) = at
            && self.0.len() < HIGHEST
            && let Ok((transform, parent)) = places.get(this)
        {
            self.0.push((this, transform.compute_affine()));
            at = parent.map(ChildOf::parent);
        }
        0
    }

    /// The matrices from number `from` up, multiplied: from the bone's own side, as they
    /// were before there was a list of them, so that nothing rounds otherwise.
    fn from(&self, from: usize) -> Affine3A {
        let Some(((_, first), above)) = self.0.get(from..).and_then(<[_]>::split_first) else {
            return Affine3A::IDENTITY;
        };
        above.iter().fold(*first, |place, (_, parent)| {
            ps2_rt::vu0::affine_mul_affine(parent, &place)
        })
    }
}

pub(crate) fn parent_of(
    entity: Entity,
    places: &Query<(&mut Transform, Option<&ChildOf>)>,
) -> Option<Entity> {
    places.get(entity).ok()?.1.map(ChildOf::parent)
}

/// Places the feet of every [`FootIk`].
fn place_feet(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    jobs::with::<Placing>(
        world,
        state,
        |(scenes, mut characters, mut places, mut climb)| {
            let Some(scenes) = scenes else { return };
            for (root, player, mut ik) in &mut characters {
                let ik = &mut *ik;
                // What the animation did not pose again since last frame goes back to the
                // animation's pose: the change is made afresh every frame, never piled up.
                for &(entity, before, after) in ik.touched[..ik.touched_count as usize].iter().rev()
                {
                    if let Ok((mut transform, _)) = places.get_mut(entity)
                        && *transform == after
                    {
                        *transform = before;
                    }
                }
                ik.touched_count = 0;
                ik.solved = 0;
                if ik.found == Found::Waiting {
                    ik.found = find_bones(ik, &scenes, player);
                }
                let Found::Bones(pelvis, legs) = ik.found else {
                    continue;
                };
                climb.forget();
                place_one(
                    ik,
                    root,
                    pelvis,
                    legs,
                    &scenes,
                    &mut places,
                    &mut climb,
                    seconds,
                );
            }
        },
    );
}

fn find_bones(ik: &FootIk, scenes: &Scenes, player: &AnimationPlayer) -> Found {
    if player.entity(0).is_none() {
        return Found::Waiting;
    }
    let named = |name: &str| scenes.entity_named(player, name);
    let mut missing = false;
    let mut find = |name: &str| {
        let entity = named(name);
        if entity.is_none() {
            ps2_rt::println!("FootIk: no bone called {:?}", name);
            missing = true;
        }
        entity
    };
    let pelvis = ik.pelvis.as_deref().and_then(&mut find);
    let mut legs = [[None; 3]; 2];
    for (leg, found) in ik.legs.iter().zip(&mut legs) {
        found[0] = find(&leg.hip);
        found[1] = find(&leg.knee);
        if let Ankle::Bone(name) = &leg.ankle {
            found[2] = find(name);
        }
    }
    if missing {
        Found::Missing
    } else {
        Found::Bones(pelvis, legs)
    }
}

/// One leg's joints as the animation posed them, in the world.
struct Joints {
    hip: Vec3A,
    knee: Vec3A,
    ankle: Vec3A,
    /// How the parents of the thigh, the shin and the foot are turned.
    parents: [Quat; 3],
}

#[allow(clippy::too_many_arguments)]
fn place_one(
    ik: &mut FootIk,
    root: Entity,
    pelvis: Option<Entity>,
    legs: [[Option<Entity>; 3]; 2],
    scenes: &Scenes,
    places: &mut Query<(&mut Transform, Option<&ChildOf>)>,
    climb: &mut Climb,
    seconds: f32,
) {
    let weight = ik.weight.clamp(0.0, 1.0);
    let character = climb.world(root, places);
    let floor = character.translation.y;
    // 1 and 2: how far each foot should rise, from the floor under its ankle.
    let mut joints = [None, None];
    let mut wanted = [0.0f32; 2];
    for (side, bones) in legs.iter().enumerate() {
        let (Some(hip), Some(knee)) = (bones[0], bones[1]) else {
            continue;
        };
        // (The foot first: the others are on the way up from it.)
        let foot = bones[2].map(|foot| climb.world(foot, places).translation);
        let knee_place = climb.world(knee, places);
        let ankle = match (&ik.legs[side].ankle, foot) {
            (_, Some(foot)) => foot,
            (Ankle::AlongShin(length), _) => {
                knee_place.transform_point3a(Vec3A::new(0.0, *length, 0.0))
            }
            _ => continue,
        };
        let at = Vec3::new(ankle.x, floor, ankle.z);
        wanted[side] = scenes.ground_under(at, ik.max_lift).map_or(0.0, |ground| {
            (ground - floor).clamp(-ik.max_drop, ik.max_lift)
        });
        joints[side] = Some(Joints {
            hip: climb.world(hip, places).translation,
            knee: knee_place.translation,
            ankle,
            // (Now, while the way up is known. What happens below does not turn them:
            // the hips are only moved down, and a leg is not under the other.)
            parents: if weight > 0.0 {
                [Some(hip), Some(knee), bones[2]].map(|bone| {
                    bone.map_or(Quat::IDENTITY, |bone| {
                        rotation_of(&climb.above(bone, places))
                    })
                })
            } else {
                [Quat::IDENTITY; 3]
            },
        });
    }
    let share = if ik.follow > 0.0 {
        (ik.follow * seconds).min(1.0)
    } else {
        1.0
    };
    for (rise, wanted) in ik.rise.iter_mut().zip(wanted) {
        *rise += (wanted - *rise) * share;
    }
    if weight <= 0.0 {
        return;
    }
    let rise = ik.rise.map(|rise| rise * weight);
    // 3. The hips come down as far as the lower foot must go.
    let lower = if pelvis.is_some() {
        rise[0].min(rise[1]).min(0.0)
    } else {
        0.0
    };
    if let Some(pelvis) = pelvis
        && lower < 0.0
    {
        let parent = parent_of(pelvis, places).map_or(Affine3A::IDENTITY, |p| world_of(p, places));
        let by = parent
            .inverse()
            .transform_vector3a(Vec3A::new(0.0, lower, 0.0));
        if let Ok((mut transform, _)) = places.get_mut(pelvis) {
            let before = *transform;
            transform.translation += Vec3::from(by);
            let after = *transform;
            ik.touch(pelvis, before, after);
        }
    }
    let down = Vec3A::new(0.0, lower, 0.0);
    let pole = Vec3A::from(rotation_of(&character) * ik.pole);
    // 4. Each leg.
    for (side, joints) in joints.iter().enumerate() {
        let Some(Joints {
            hip,
            knee,
            ankle,
            parents: [thigh_parent, shin_parent, foot_parent],
        }) = joints
        else {
            continue;
        };
        let [Some(thigh), Some(shin), foot] = legs[side] else {
            continue;
        };
        let (hip, knee) = (*hip + down, *knee + down);
        let target = *ankle + Vec3A::new(0.0, rise[side], 0.0);
        let ankle = *ankle + down;
        // The knee bends the way the animation bends it: its side of the line from hip
        // to ankle, with a little of the pole so that a straight leg has a side too.
        let length = (knee - hip)
            .length_squared()
            .max((ankle - knee).length_squared());
        let line = direction(ankle - hip).unwrap_or(Vec3A::NEG_Y);
        let bent = (knee - hip) - line * (knee - hip).dot(line);
        let bend = bent + pole * (0.02 * sqrt(length));
        let (first, second) = two_bone_ik(hip, knee, ankle, target, bend);
        // Into each bone's own rotation (the parents' turns in the world are as the
        // animation left them; moving the hips down does not turn them).
        let thigh_turn = turn_in_parent(first, *thigh_parent);
        // The shin's parent has just been turned by `first` as well.
        let shin_turn = turn_in_parent(second, first * *shin_parent);
        // The foot's parent is turned by both: undo that, so it keeps its turn.
        let foot_turn =
            foot.map(|_| turn_in_parent((second * first).inverse(), second * first * *foot_parent));
        for (entity, by) in [(thigh, thigh_turn), (shin, shin_turn)]
            .into_iter()
            .chain(foot.zip(foot_turn))
        {
            if let Ok((mut transform, _)) = places.get_mut(entity) {
                let before = *transform;
                transform.rotation = (by * transform.rotation).normalize();
                let after = *transform;
                ik.touch(entity, before, after);
            }
        }
        ik.solved += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The textbook way, with `acos`: the angle at the root from the law of cosines,
    /// and the middle joint swung by it towards the pole. Gives where the middle joint
    /// and the end should be. In `f64`, so that it is the true answer to within far less
    /// than the tolerance (in `f32`, `acos` near a straight limb is itself off by more).
    fn reference(
        root: Vec3A,
        mid: Vec3A,
        end: Vec3A,
        target: Vec3A,
        pole: Vec3A,
    ) -> (Vec3A, Vec3A) {
        use bevy_math::DVec3;
        let wide = |v: Vec3A| DVec3::new(v.x as f64, v.y as f64, v.z as f64);
        let (root, mid, end, target, pole) =
            (wide(root), wide(mid), wide(end), wide(target), wide(pole));
        let (a, b) = ((mid - root).length(), (end - mid).length());
        let t = target - root;
        let c = t.length().clamp((a - b).abs(), a + b);
        let d = t.normalize();
        let side = (pole - d * pole.dot(d)).normalize();
        let cos = ((a * a + c * c - b * b) / (2.0 * a * c)).clamp(-1.0, 1.0);
        let angle = cos.acos();
        let new_mid = root + (d * angle.cos() + side * angle.sin()) * a;
        let narrow = |v: DVec3| Vec3A::new(v.x as f32, v.y as f32, v.z as f32);
        (narrow(new_mid), narrow(root + d * c))
    }

    fn apply(root: Vec3A, mid: Vec3A, end: Vec3A, turns: (Quat, Quat)) -> (Vec3A, Vec3A) {
        let (first, second) = turns;
        let new_mid = root + first * (mid - root);
        let new_end = new_mid + second * (first * (end - mid));
        (new_mid, new_end)
    }

    fn close(a: Vec3A, b: Vec3A) -> bool {
        (a - b).length() < 1e-4
    }

    /// A pseudo-random number in -1..1 (the same every run).
    fn noise(seed: &mut u32) -> f32 {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (*seed >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }

    #[test]
    fn matches_the_acos_way_within_a_tenth_of_a_millimetre() {
        let mut seed = 7;
        let mut v =
            |scale: f32| Vec3A::new(noise(&mut seed), noise(&mut seed), noise(&mut seed)) * scale;
        for _ in 0..20_000 {
            let root = v(2.0);
            let mid = root + v(1.0);
            let end = mid + v(1.0);
            let target = root + v(2.5);
            let pole = v(1.0);
            let d = (target - root).normalize();
            // (Skip poles along the line: no side to compare.)
            if (pole - d * pole.dot(d)).length() < 0.05 || (target - root).length() < 0.05 {
                continue;
            }
            let (want_mid, want_end) = reference(root, mid, end, target, pole);
            let (got_mid, got_end) =
                apply(root, mid, end, two_bone_ik(root, mid, end, target, pole));
            assert!(close(got_mid, want_mid), "mid {got_mid} {want_mid}");
            assert!(close(got_end, want_end), "end {got_end} {want_end}");
        }
    }

    #[test]
    fn reaches_a_point_in_reach_and_keeps_the_lengths() {
        let (hip, knee, ankle) = (
            Vec3A::new(0.0, 1.0, 0.0),
            Vec3A::new(0.0, 0.55, 0.05),
            Vec3A::new(0.0, 0.1, 0.0),
        );
        let target = Vec3A::new(0.1, 0.3, 0.1);
        let (mid, end) = apply(
            hip,
            knee,
            ankle,
            two_bone_ik(hip, knee, ankle, target, Vec3A::Z),
        );
        assert!(close(end, target), "{end}");
        assert!(((mid - hip).length() - (knee - hip).length()).abs() < 1e-5);
        assert!(((end - mid).length() - (ankle - knee).length()).abs() < 1e-5);
        // The knee is in front (+z, the pole) of the line from hip to ankle.
        let line = (end - hip).normalize();
        let side = (mid - hip) - line * (mid - hip).dot(line);
        assert!(side.z > 0.05, "{side}");
    }

    #[test]
    fn out_of_reach_points_straight_at_the_target() {
        let (hip, knee, ankle) = (
            Vec3A::ZERO,
            Vec3A::new(0.0, -0.5, 0.1),
            Vec3A::new(0.0, -1.0, 0.0),
        );
        let target = Vec3A::new(3.0, -3.0, 0.0);
        let (mid, end) = apply(
            hip,
            knee,
            ankle,
            two_bone_ik(hip, knee, ankle, target, Vec3A::Z),
        );
        let (a, b) = ((knee - hip).length(), (ankle - knee).length());
        let along = (target - hip).normalize();
        assert!(close(end, hip + along * (a + b)), "{end}");
        assert!(close(mid, hip + along * a), "{mid}");
        assert!(end.is_finite() && mid.is_finite());
    }

    #[test]
    fn too_close_folds_as_far_as_it_can() {
        let (hip, knee, ankle) = (
            Vec3A::ZERO,
            Vec3A::new(0.0, -0.5, 0.0),
            Vec3A::new(0.0, -0.8, 0.0),
        );
        // The target at the hip itself, and just next to it.
        for target in [hip, Vec3A::new(0.0, -0.01, 0.0)] {
            let (mid, end) = apply(
                hip,
                knee,
                ankle,
                two_bone_ik(hip, knee, ankle, target, Vec3A::Z),
            );
            assert!(mid.is_finite() && end.is_finite());
            assert!(((end - hip).length() - 0.2).abs() < 1e-4, "{end}");
            assert!(((mid - hip).length() - 0.5).abs() < 1e-4);
        }
    }

    #[test]
    fn a_straight_leg_bends_towards_the_pole() {
        let (hip, knee, ankle) = (
            Vec3A::ZERO,
            Vec3A::new(0.0, -0.5, 0.0),
            Vec3A::new(0.0, -1.0, 0.0),
        );
        let target = Vec3A::new(0.0, -0.8, 0.0);
        for pole in [Vec3A::Z, Vec3A::NEG_Z, Vec3A::X] {
            let (mid, end) = apply(
                hip,
                knee,
                ankle,
                two_bone_ik(hip, knee, ankle, target, pole),
            );
            assert!(close(end, target));
            assert!(mid.dot(pole) > 0.25, "{pole}: {mid}");
        }
        // A pole along the leg has no side: it still bends somewhere, and reaches.
        let (mid, end) = apply(
            hip,
            knee,
            ankle,
            two_bone_ik(hip, knee, ankle, target, Vec3A::Y),
        );
        assert!(close(end, target) && mid.is_finite());
    }

    #[test]
    fn already_there_changes_nothing() {
        let (hip, knee, ankle) = (
            Vec3A::ZERO,
            Vec3A::new(0.0, -0.5, 0.1),
            Vec3A::new(0.0, -1.0, 0.0),
        );
        let (first, second) = two_bone_ik(hip, knee, ankle, ankle, Vec3A::Z);
        assert!(first.angle_between(Quat::IDENTITY) < 1e-3, "{first}");
        assert!(second.angle_between(Quat::IDENTITY) < 1e-3, "{second}");
    }

    #[test]
    fn a_turn_in_the_world_becomes_a_bone_rotation() {
        // A parent turned a quarter about y; the world turn a quarter about x.
        let parent = Quat::from_rotation_y(core::f32::consts::FRAC_PI_2);
        let own = Quat::from_rotation_z(0.3);
        let turn = Quat::from_rotation_x(core::f32::consts::FRAC_PI_2);
        let world_before = parent * own;
        let world_after = parent * (turn_in_parent(turn, parent) * own);
        assert!(world_after.angle_between(turn * world_before) < 1e-3);
    }
}
