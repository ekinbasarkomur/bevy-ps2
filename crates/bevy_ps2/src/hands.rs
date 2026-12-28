//! Hands that reach points in the world: a character's arms turned at the shoulder and
//! the elbow ([`two_bone_ik`](crate::two_bone_ik)) so that its hands hold a ledge, rest
//! on a wall being vaulted, or grip whatever the game says.
//!
//! [`HandIk`] is a job (see [`crate::jobs`]): a game that never makes one has none of its
//! code.
use crate::ik::{Ankle, Climb, Leg, direction, rotation_of, two_bone_ik};
use crate::jobs::{self, State};
use crate::scene::{AnimationPlayer, Scenes};
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Quat, Vec3, Vec3A};
use bevy_transform::components::Transform;
use core::time::Duration;

/// Hands on points in the world: put it on the entity a character was spawned under (the
/// one with its [`AnimationPlayer`]) and set [`targets`](Self::targets) every frame.
///
/// An arm is described as a [`Leg`] is: the upper arm (turns at the shoulder), the
/// forearm (turns at the elbow), and where the hand is: a hand bone, or a point along the
/// forearm for an armature without hand bones.
///
/// ```ignore
/// commands.entity(hero).insert(HandIk::new([
///     Leg::without_foot("UpperArm.L", "LowerArm.L", 0.25),
///     Leg::without_foot("UpperArm.R", "LowerArm.R", 0.25),
/// ]));
/// // While climbing (and FootIk's weight at 0: there is no floor under the feet):
/// hand_ik.targets = climb.hands(&rules).map(Some);
/// ```
///
/// Every frame, after the animations, blends and [`FootIk`](crate::FootIk) have posed the
/// bones (when both are used, make the `FootIk` first, or set its weight to 0 while the
/// hands hold something: it may move the hips), each arm with a target is turned so its
/// hand comes to the target, or as near as the arm reaches. The elbow bends towards
/// [`pole`](Self::pole) and out to its own side. The hand bone, if there is one, keeps
/// the turn the animation gives it in the world.
#[derive(Component, Clone, Debug)]
#[component(on_add = enlist)]
pub struct HandIk {
    /// The arms, by their bones' names in Blender.
    pub arms: [Leg; 2],
    /// Where each hand is to be, in the world; `None`: as the animation has it.
    pub targets: [Option<Vec3>; 2],
    /// Which way the elbows bend, in the character's own axes: backwards (−z) by default.
    /// Each elbow also goes out to its own side.
    pub pole: Vec3,
    /// How much of the correction is used: 0 is the animation alone, 1 all of it.
    pub weight: f32,
    found: Found,
    touched: [(Entity, Transform, Transform); 6],
    touched_count: u8,
    solved: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Found {
    Waiting,
    /// For each arm: upper arm, forearm, hand bone (or none).
    Bones([[Option<Entity>; 3]; 2]),
    Missing,
}

impl HandIk {
    /// Hands on points for a character with these arms; no targets yet.
    pub fn new(arms: [Leg; 2]) -> HandIk {
        HandIk {
            arms,
            targets: [None; 2],
            pole: Vec3::NEG_Z,
            weight: 1.0,
            found: Found::Waiting,
            touched: [(
                Entity::PLACEHOLDER,
                Transform::IDENTITY,
                Transform::IDENTITY,
            ); 6],
            touched_count: 0,
            solved: 0,
        }
    }

    /// How many hands were placed last frame.
    pub fn solved(&self) -> u8 {
        self.solved
    }

    /// Whether every bone it names was found. `None` until the scene has been spawned.
    pub fn bones_found(&self) -> Option<bool> {
        match self.found {
            Found::Waiting => None,
            Found::Bones(_) => Some(true),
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

/// The first [`HandIk`] puts [`place_hands`] on the plugin's list, after every job that
/// moves things.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_first::<HandIk>(&mut world, jobs::POSE, place_hands);
}

type Placing<'w, 's> = (
    Option<Res<'w, Scenes>>,
    Query<'w, 's, (Entity, &'static AnimationPlayer, &'static mut HandIk)>,
    Query<'w, 's, (&'static mut Transform, Option<&'static ChildOf>)>,
    Local<'s, Climb>,
);

type Places<'w, 's> = Query<'w, 's, (&'static mut Transform, Option<&'static ChildOf>)>;

fn place_hands(world: &mut World, state: &mut State, _: Duration) {
    jobs::with::<Placing>(
        world,
        state,
        |(scenes, mut characters, mut places, mut climb)| {
            let Some(scenes) = scenes else { return };
            for (root, player, mut ik) in &mut characters {
                let ik = &mut *ik;
                // Back to the animation's pose what it did not pose again (as FootIk does).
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
                if ik.found == Found::Waiting && player.entity(0).is_some() {
                    ik.found = find_bones(&ik.arms, &scenes, player);
                }
                let Found::Bones(arms) = ik.found else {
                    continue;
                };
                let weight = ik.weight.clamp(0.0, 1.0);
                if weight <= 0.0 {
                    continue;
                }
                climb.forget();
                let character = climb.world(root, &places);
                let pole = Vec3A::from(rotation_of(&character) * ik.pole);
                let shoulders =
                    arms.map(|bones| bones[0].map(|e| climb.world(e, &places).translation));
                for side in 0..2 {
                    let (Some(target), [Some(upper), Some(lower), hand]) =
                        (ik.targets[side], arms[side])
                    else {
                        continue;
                    };
                    // (The hand first: the others are on the way up from it.)
                    let hand_at = hand.map(|hand| climb.world(hand, &places).translation);
                    let lower_place = climb.world(lower, &places);
                    let end = match (&ik.arms[side].ankle, hand_at) {
                        (_, Some(hand)) => hand,
                        (Ankle::AlongShin(length), _) => {
                            lower_place.transform_point3a(Vec3A::new(0.0, *length, 0.0))
                        }
                        _ => continue,
                    };
                    let shoulder = climb.world(upper, &places).translation;
                    let elbow = lower_place.translation;
                    // Out to its own side: away from the other shoulder.
                    let outward = shoulders[1 - side]
                        .and_then(|other| direction(shoulder - other))
                        .unwrap_or(Vec3A::ZERO);
                    let target = end.lerp(Vec3A::from(target), weight);
                    let (first, second) =
                        two_bone_ik(shoulder, elbow, end, target, pole + outward * 0.5);
                    let parents = [Some(upper), Some(lower), hand].map(|bone| {
                        bone.map_or(Quat::IDENTITY, |bone| {
                            rotation_of(&climb.above(bone, &places))
                        })
                    });
                    turn_arm(
                        ik,
                        (upper, lower, hand),
                        (first, second),
                        parents,
                        &mut places,
                    );
                    climb.forget();
                    ik.solved += 1;
                }
            }
        },
    );
}

/// Puts the two world turns into the bones' own rotations, as FootIk does for a leg.
fn turn_arm(
    ik: &mut HandIk,
    (upper, lower, hand): (Entity, Entity, Option<Entity>),
    (first, second): (Quat, Quat),
    // How the parents of the three are turned.
    [above_upper, above_lower, above_hand]: [Quat; 3],
    places: &mut Places,
) {
    let upper_turn = crate::turn_in_parent(first, above_upper);
    let lower_turn = crate::turn_in_parent(second, first * above_lower);
    let hand_turn = hand
        .map(|_| crate::turn_in_parent((second * first).inverse(), second * first * above_hand));
    for (entity, by) in [(upper, upper_turn), (lower, lower_turn)]
        .into_iter()
        .chain(hand.zip(hand_turn))
    {
        if let Ok((mut transform, _)) = places.get_mut(entity) {
            let before = *transform;
            transform.rotation = (by * transform.rotation).normalize();
            let after = *transform;
            ik.touch(entity, before, after);
        }
    }
}

fn find_bones(arms: &[Leg; 2], scenes: &Scenes, player: &AnimationPlayer) -> Found {
    let mut missing = false;
    let mut find = |name: &str| {
        let entity = scenes.entity_named(player, name);
        if entity.is_none() {
            ps2_rt::println!("HandIk: no bone called {:?}", name);
            missing = true;
        }
        entity
    };
    let mut found = [[None; 3]; 2];
    for (arm, bones) in arms.iter().zip(&mut found) {
        bones[0] = find(&arm.hip);
        bones[1] = find(&arm.knee);
        if let Ankle::Bone(name) = &arm.ankle {
            bones[2] = find(name);
        }
    }
    if missing {
        Found::Missing
    } else {
        Found::Bones(found)
    }
}
