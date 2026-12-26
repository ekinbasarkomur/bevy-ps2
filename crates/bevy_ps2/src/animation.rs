//! More for a scene's animations: two at once, mixed; and events at moments in them.
//!
//! An [`AnimationPlayer`] plays one animation. Put an [`AnimationBlend`] on the same
//! entity and a second one can be mixed in: held at some weight (half walk, half run),
//! or faded in over a time until it has taken over (walk becomes run without a jump).
//!
//! An animation can have *events*: named moments, such as the frame a foot lands. Put
//! [`AnimationEvents`] on the player's entity and an [`AnimationEvent`] message is sent
//! each time the animation plays through one. Events come from Blender with the file
//! (see `docs/BLENDER.md`) or are declared in code
//! ([`Scenes::add_animation_event`](crate::Scenes::add_animation_event)).
//!
//! Both are jobs (see [`crate::jobs`]): a game that uses neither has no code for them.
use crate::jobs::{self, State};
use crate::scene::{
    AnimationPlayer, BLEND, Clip, FREE, LAYERS, Object, SceneId, Scenes, Span, advance,
};
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemState;
use bevy_ecs::world::DeferredWorld;
use bevy_transform::components::Transform;
use core::time::Duration;

/// Mixes a second animation into the one the [`AnimationPlayer`] on the same entity
/// plays. Put it on the entity that has the player: the root a scene was spawned under.
///
/// ```ignore
/// commands.entity(hero).insert(AnimationBlend::new());
/// // later, in a system with `Query<(&mut AnimationPlayer, &mut AnimationBlend)>`:
/// player.play(walk);
/// blend.cross_fade(run, 0.3);      // run takes over within 0.3 seconds
/// // or, every frame, by how fast the hero moves:
/// blend.hold(run, speed / top_speed);
/// ```
///
/// Positions and scales are mixed along a straight line, rotations along the shorter
/// way round. An object that one of the two animations does not move counts as standing
/// the way it does in the file. While nothing is mixed in, the player plays as it does
/// without this component.
#[derive(Component, Debug)]
#[component(on_add = enlist_blend, on_remove = release)]
pub struct AnimationBlend {
    /// The animation mixed in, if any.
    animation: Option<usize>,
    /// Seconds into that animation.
    pub time: f32,
    /// Its speed, as [`AnimationPlayer::speed`]. Not used while `in_step` is set.
    pub speed: f32,
    /// Start over at its end (true) or stop on its last pose.
    pub repeat: bool,
    /// How much of the pose is the second animation's: 0 is the player's animation
    /// alone, 1 the second one alone. A cross-fade moves this by itself.
    pub weight: f32,
    /// Keep the second animation as far through its length as the player's is through
    /// its own, whatever their lengths: a walk and a run then put the same foot down
    /// at the same moment while they are mixed.
    pub in_step: bool,
    /// For a cross-fade: how much `weight` grows a second. 0: held.
    rate: f32,
    /// The second animation has just been started.
    fresh: bool,
    /// What the last frame played of the second animation.
    span: Span,
    /// Each object as the two animations pose it this frame (kept to reuse the memory),
    /// and which of the two move it (bit 0: the player's, bit 1: the second).
    poses: Vec<(Transform, Transform, u8)>,
}

impl Default for AnimationBlend {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationBlend {
    /// Nothing mixed in yet.
    pub fn new() -> Self {
        AnimationBlend {
            animation: None,
            time: 0.0,
            speed: 1.0,
            repeat: true,
            weight: 0.0,
            in_step: false,
            rate: 0.0,
            fresh: false,
            span: Span::default(),
            poses: Vec::new(),
        }
    }

    /// The same, keeping the two animations in step (see [`AnimationBlend::in_step`]).
    pub fn in_step(mut self) -> Self {
        self.in_step = true;
        self
    }

    /// Mixes `animation` in at `weight` (0..1) and holds it there. Calling it again
    /// with the same animation only changes the weight, so it can be called every
    /// frame; another animation starts from its beginning.
    pub fn hold(&mut self, animation: usize, weight: f32) -> &mut Self {
        self.start(animation);
        (self.weight, self.rate) = (weight.clamp(0.0, 1.0), 0.0);
        self
    }

    /// Fades `animation` in over `seconds`. When it has taken over completely, the
    /// player plays it alone (its [`AnimationPlayer::playing`] is then `animation`) and
    /// nothing is mixed any more. Asking again for the animation that is already
    /// fading in changes nothing.
    pub fn cross_fade(&mut self, animation: usize, seconds: f32) -> &mut Self {
        if self.animation != Some(animation) || self.rate == 0.0 {
            self.start(animation);
            self.rate = 1.0 / seconds.max(1e-3);
        }
        self
    }

    /// Stops mixing at once: the player's own animation alone.
    pub fn clear(&mut self) {
        (self.animation, self.weight, self.rate) = (None, 0.0, 0.0);
    }

    /// The animation being mixed in, if any.
    pub fn animation(&self) -> Option<usize> {
        self.animation
    }

    /// Whether a cross-fade is under way.
    pub fn fading(&self) -> bool {
        self.animation.is_some() && self.rate > 0.0
    }

    fn start(&mut self, animation: usize) {
        if self.animation != Some(animation) {
            (self.animation, self.time, self.weight) = (Some(animation), 0.0, 0.0);
            self.fresh = true;
        }
    }
}

/// A pose between two: `share` of the way from `a` to `b`. Positions and scales along
/// a straight line; rotations along the shorter way round, brought back to length 1.
pub(crate) fn mix(a: &Transform, b: &Transform, share: f32) -> Transform {
    let rotation = if a.rotation.dot(b.rotation) < 0.0 {
        -b.rotation
    } else {
        b.rotation
    };
    Transform {
        translation: a.translation + (b.translation - a.translation) * share,
        rotation: (a.rotation + (rotation - a.rotation) * share).normalize(),
        scale: a.scale + (b.scale - a.scale) * share,
    }
}

fn enlist_blend(mut world: DeferredWorld, context: HookContext) {
    // From now on the blend's job moves this entity's player, not the plugin's system.
    // (Unless AnimationLayers move it: they move the blend too.)
    if let Some(mut player) = world.get_mut::<AnimationPlayer>(context.entity) {
        player.driven = player.driven.max(BLEND);
    }
    jobs::enlist::<AnimationBlend>(&mut world, run_blends);
}

fn release(mut world: DeferredWorld, context: HookContext) {
    // Back to the plugin's system, unless AnimationLayers move it.
    if let Some(mut player) = world.get_mut::<AnimationPlayer>(context.entity) {
        player.driven &= LAYERS;
    }
}

type BlendState = SystemState<(
    Res<'static, Scenes>,
    Query<'static, 'static, (&'static mut AnimationPlayer, &'static mut AnimationBlend)>,
    Query<'static, 'static, &'static mut Transform>,
)>;

/// Moves and poses every player that has an [`AnimationBlend`].
fn run_blends(world: &mut World, state: &mut State, delta: Duration) {
    let state = state.get_or_insert_with(|| Box::new(BlendState::new(world)));
    let Some(state) = state.downcast_mut::<BlendState>() else {
        return;
    };
    let seconds = delta.as_secs_f32();
    let Ok((scenes, mut players, mut transforms)) = state.get_mut(world) else {
        return;
    };
    for (mut player, mut blend) in &mut players {
        // AnimationLayers on the entity move this player and its blend.
        if player.driven == LAYERS {
            continue;
        }
        // (A player spawned after its blend was added.)
        if player.driven == FREE {
            player.driven = BLEND;
        }
        let (player, blend) = (&mut *player, &mut *blend);
        let clips = scenes.clips_of(player.scene);
        let objects = scenes.objects_of(player.scene);
        let stamp = move_on(player, Some(blend), clips, seconds);
        if player.fresh {
            player.fresh = false;
            for (object, &entity) in objects.iter().zip(&player.entities) {
                if let Ok(mut transform) = transforms.get_mut(entity) {
                    *transform = object.transform;
                }
            }
        }
        let first = player.animation.and_then(|index| clips.get(index));
        let second = blend.animation.and_then(|index| clips.get(index));
        let weight = if second.is_some() { blend.weight } else { 0.0 };
        match (first, second) {
            // The player's animation alone, as without a blend.
            (Some(clip), _) if weight <= 0.0 => clip.pose(player.time, |object, value| {
                if let Some(mut transform) = player
                    .entities
                    .get(object)
                    .and_then(|&entity| transforms.get_mut(entity).ok())
                {
                    value.apply(&mut transform);
                }
            }),
            (first, Some(second)) => {
                pose_both(player, blend, first, second, objects);
                // Only what one of the two moves is touched: the rest is the game's.
                for ((a, b, moved), &entity) in blend.poses.iter().zip(&player.entities) {
                    if *moved == 0 {
                        continue;
                    }
                    let Ok(mut transform) = transforms.get_mut(entity) else {
                        continue;
                    };
                    let now = if weight >= 1.0 { *b } else { mix(a, b, weight) };
                    if *transform != now {
                        *transform = now;
                    }
                }
            }
            _ => {}
        }
        arrive(player, blend, stamp, second.is_some());
    }
}

/// Moves a player, and the blend beside it if any, on by `seconds`; notes the frame's
/// stretch of each for the events. Gives the player's new stamp, for [`arrive`].
#[inline]
pub(crate) fn move_on(
    player: &mut AnimationPlayer,
    blend: Option<&mut AnimationBlend>,
    clips: &[Clip],
    seconds: f32,
) -> u32 {
    let first = player.animation.and_then(|index| clips.get(index));
    let stamp = player.span.stamp.wrapping_add(1);
    if let Some(clip) = first {
        let moved = seconds * player.speed;
        player.span = Span {
            from: player.time,
            moved,
            first: player.fresh,
            stamp,
        };
        player.time = advance(player.time, moved, clip.length, player.repeat);
    }
    let Some(blend) = blend else {
        return stamp;
    };
    if let Some(clip) = blend.animation.and_then(|index| clips.get(index)) {
        // In step: as far through as the first is through its own length.
        let leader = first.filter(|first| blend.in_step && first.length > 0.0);
        let moved = match leader {
            Some(first) => seconds * player.speed / first.length * clip.length,
            None => seconds * blend.speed,
        };
        blend.span = Span {
            from: blend.time,
            moved,
            first: blend.fresh,
            stamp: blend.span.stamp.wrapping_add(1),
        };
        blend.fresh = false;
        blend.time = match leader {
            Some(first) => player.time / first.length * clip.length,
            None => advance(blend.time, moved, clip.length, blend.repeat),
        };
        blend.weight = (blend.weight + blend.rate * seconds).clamp(0.0, 1.0);
    }
    stamp
}

/// Each object as the file has it, then as each of the two animations poses it, into
/// the blend's `poses`.
#[inline]
fn pose_both(
    player: &AnimationPlayer,
    blend: &mut AnimationBlend,
    first: Option<&Clip>,
    second: &Clip,
    objects: &[Object],
) {
    blend.poses.clear();
    blend.poses.extend(
        objects
            .iter()
            .map(|object| (object.transform, object.transform, 0)),
    );
    let poses = &mut blend.poses;
    if let Some(first) = first {
        first.pose(player.time, |object, value| {
            if let Some(pose) = poses.get_mut(object) {
                value.apply(&mut pose.0);
                pose.2 |= 1;
            }
        });
    }
    second.pose(blend.time, |object, value| {
        if let Some(pose) = poses.get_mut(object) {
            value.apply(&mut pose.1);
            pose.2 |= 2;
        }
    });
}

/// The pose the player and its blend (if any) give every object this frame, into
/// `out`: each object's transform, and whether either animation moves it (non-zero if
/// so). What neither moves stands as in the file.
#[inline]
pub(crate) fn pose_base(
    player: &AnimationPlayer,
    blend: Option<&mut AnimationBlend>,
    clips: &[Clip],
    objects: &[Object],
    out: &mut Vec<(Transform, u8)>,
) {
    out.clear();
    out.extend(objects.iter().map(|object| (object.transform, 0)));
    let first = player.animation.and_then(|index| clips.get(index));
    let mixed = blend.and_then(|blend| {
        let second = blend.animation.and_then(|index| clips.get(index))?;
        (blend.weight > 0.0).then_some((blend, second))
    });
    match mixed {
        None => {
            if let Some(clip) = first {
                clip.pose(player.time, |object, value| {
                    if let Some(pose) = out.get_mut(object) {
                        value.apply(&mut pose.0);
                        pose.1 = 1;
                    }
                });
            }
        }
        Some((blend, second)) => {
            pose_both(player, blend, first, second, objects);
            let weight = blend.weight;
            for ((a, b, moved), pose) in blend.poses.iter().zip(out.iter_mut()) {
                if *moved != 0 {
                    *pose = (if weight >= 1.0 { *b } else { mix(a, b, weight) }, *moved);
                }
            }
        }
    }
}

/// A cross-fade that has arrived: the second animation is the player's now.
#[inline]
pub(crate) fn arrive(
    player: &mut AnimationPlayer,
    blend: &mut AnimationBlend,
    stamp: u32,
    mixing: bool,
) {
    if blend.rate > 0.0 && blend.weight >= 1.0 && mixing {
        player.animation = blend.animation;
        player.time = blend.time;
        player.span = Span {
            stamp,
            ..blend.span
        };
        blend.clear();
    }
}

/// Makes the [`AnimationPlayer`] on the same entity send an [`AnimationEvent`] for
/// every event its animation plays through.
///
/// ```ignore
/// commands.entity(hero).insert(AnimationEvents::default());
///
/// fn steps(mut events: MessageReader<AnimationEvent>, scenes: Res<Scenes>, mut audio: ResMut<Audio>) {
///     for event in events.read() {
///         if scenes.event_name(event) == "Step" { /* play the footstep */ }
///     }
/// }
/// ```
///
/// With an [`AnimationBlend`] on the entity, the events are those of whichever of the
/// two animations has more than half the weight: a walk fading into a run does not
/// step twice.
#[derive(Component, Clone, Copy, Debug, Default)]
#[component(on_add = enlist_events)]
pub struct AnimationEvents {
    /// The stretches already looked at: the player's and the blend's.
    seen: (u32, u32),
}

/// An animation has played through one of its events. Read these with a
/// `MessageReader<AnimationEvent>`; [`Scenes::event_name`](crate::Scenes::event_name)
/// gives the event's name.
///
/// An event is sent when the animation's time passes it, forwards or backwards; one at
/// time 0 also when the animation is started, and each time a repeating animation
/// comes round. They arrive in the frame after the one that passed them at the latest.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnimationEvent {
    /// The entity with the [`AnimationPlayer`].
    pub entity: Entity,
    /// The player's scene, and the number of the animation in it.
    pub scene: SceneId,
    /// The number of the animation among the scene's animations, counted from 0.
    pub animation: usize,
    /// The number of the event among that animation's events, in the order of their
    /// times ([`Scenes::animation_events`](crate::Scenes::animation_events)).
    pub event: usize,
}

/// Calls `hit` with the number of every event (`times`, in rising order) that an
/// animation of `length` seconds passes in the stretch `span`: later than where it
/// started, up to and including where it stopped. Forwards and backwards; a repeating
/// animation carries on at its other end.
pub(crate) fn crossed(
    times: impl Iterator<Item = f32> + Clone,
    span: Span,
    length: f32,
    repeat: bool,
    mut hit: impl FnMut(usize),
) {
    let (mut from, mut left) = (span.from, span.moved);
    let mut closed = span.first;
    if left == 0.0 && !closed {
        return;
    }
    let forwards = left >= 0.0;
    // At most a few laps in one frame, however long the frame was.
    for _ in 0..4 {
        let to = if length > 0.0 {
            (from + left).clamp(0.0, length)
        } else {
            from + left
        };
        for (number, time) in times.clone().enumerate() {
            let passed = if forwards {
                (time > from || (closed && time == from)) && time <= to
            } else {
                (time < from || (closed && time == from)) && time >= to
            };
            if passed {
                hit(number);
            }
        }
        left -= to - from;
        // Whatever is left was beyond an end: a repeating animation plays it from the
        // other end, whose own moment counts too.
        let more = if forwards { left > 0.0 } else { left < 0.0 };
        if !repeat || length <= 0.0 || !more {
            return;
        }
        (from, closed) = (if forwards { 0.0 } else { length }, true);
    }
}

fn enlist_events(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<AnimationEvents>(&mut world, send_events);
}

type EventState = SystemState<(
    Res<'static, Scenes>,
    Query<
        'static,
        'static,
        (
            Entity,
            &'static AnimationPlayer,
            Option<&'static AnimationBlend>,
            &'static mut AnimationEvents,
        ),
    >,
    MessageWriter<'static, AnimationEvent>,
)>;

/// Sends the events of what every player with [`AnimationEvents`] played.
fn send_events(world: &mut World, state: &mut State, _: Duration) {
    let state = state.get_or_insert_with(|| Box::new(EventState::new(world)));
    let Some(state) = state.downcast_mut::<EventState>() else {
        return;
    };
    let Ok((scenes, mut players, mut messages)) = state.get_mut(world) else {
        return;
    };
    for (entity, player, blend, mut seen) in &mut players {
        let clips = scenes.clips_of(player.scene);
        let mixed = blend.filter(|blend| blend.animation.is_some());
        let weight = mixed.map_or(0.0, |blend| blend.weight);
        let mut send = |animation: Option<usize>, span: Span, repeat: bool, heard: bool| {
            let Some((animation, clip)) =
                animation.and_then(|number| Some((number, clips.get(number)?)))
            else {
                return;
            };
            if !heard || clip.events.is_empty() {
                return;
            }
            let times = clip.events.iter().map(|(time, _)| *time);
            crossed(times, span, clip.length, repeat, |event| {
                messages.write(AnimationEvent {
                    entity,
                    scene: player.scene,
                    animation,
                    event,
                });
            });
        };
        if player.span.stamp != seen.seen.0 {
            send(player.animation, player.span, player.repeat, weight <= 0.5);
            seen.seen.0 = player.span.stamp;
        }
        if let Some(blend) = mixed
            && blend.span.stamp != seen.seen.1
        {
            send(blend.animation, blend.span, blend.repeat, weight > 0.5);
            seen.seen.1 = blend.span.stamp;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::{Quat, Vec3};

    #[test]
    fn positions_and_scales_mix_along_a_line() {
        let a = Transform::from_xyz(0.0, 2.0, 0.0);
        let b = Transform::from_xyz(4.0, 0.0, -8.0).with_scale(Vec3::splat(3.0));
        let half = mix(&a, &b, 0.5);
        assert_eq!(half.translation, Vec3::new(2.0, 1.0, -4.0));
        assert_eq!(half.scale, Vec3::splat(2.0));
        assert_eq!(mix(&a, &b, 0.0), a);
        assert_eq!(mix(&a, &b, 1.0).translation, b.translation);
    }

    #[test]
    fn rotations_mix_the_shorter_way_round() {
        let turn = |degrees: f32| Quat::from_rotation_y(degrees.to_radians());
        let at = |a: Quat, b: Quat, share: f32| {
            let (a, b) = (Transform::from_rotation(a), Transform::from_rotation(b));
            mix(&a, &b, share).rotation
        };
        // Halfway from 0 to 90 degrees is 45, at length 1.
        let half = at(turn(0.0), turn(90.0), 0.5);
        assert!(half.angle_between(turn(45.0)) < 1e-3, "{half:?}");
        assert!((half.length() - 1.0).abs() < 1e-5);
        // The same turn written the other way (−q is the same rotation as q) must not
        // send the mix the long way round.
        let other = at(turn(0.0), -turn(90.0), 0.5);
        assert!(other.angle_between(turn(45.0)) < 1e-3, "{other:?}");
        // From 170 to −170 degrees is 20 degrees through 180, not 340 through 0.
        let across = at(turn(170.0), turn(-170.0), 0.5);
        assert!(across.angle_between(turn(180.0)) < 1e-3, "{across:?}");
    }

    fn hits(times: &[f32], from: f32, moved: f32, first: bool, repeat: bool) -> Vec<usize> {
        let span = Span {
            from,
            moved,
            first,
            stamp: 1,
        };
        let mut hits = Vec::new();
        crossed(times.iter().copied(), span, 1.0, repeat, |n| hits.push(n));
        hits
    }

    #[test]
    fn an_event_is_sent_once_as_time_passes_it() {
        let times = [0.25, 0.75];
        assert_eq!(hits(&times, 0.0, 0.2, false, true), []);
        assert_eq!(hits(&times, 0.2, 0.1, false, true), [0]);
        // Stopping exactly on an event sends it; starting from there does not again.
        assert_eq!(hits(&times, 0.2, 0.05, false, true), [0]);
        assert_eq!(hits(&times, 0.25, 0.1, false, true), []);
        assert_eq!(hits(&times, 0.2, 0.6, false, true), [0, 1]);
        // Standing still sends nothing.
        assert_eq!(hits(&times, 0.25, 0.0, false, true), []);
    }

    #[test]
    fn events_are_sent_across_the_end_of_a_loop() {
        let times = [0.0, 0.1, 0.9];
        // From 0.85 on by 0.3: 0.9, round the end, 0.0 and 0.1.
        assert_eq!(hits(&times, 0.85, 0.3, false, true), [2, 0, 1]);
        // Not repeating: it stops at the end.
        assert_eq!(hits(&times, 0.85, 0.3, false, false), [2]);
        // Two whole laps in one long frame.
        assert_eq!(hits(&[0.5], 0.4, 2.0, false, true), [0, 0]);
        // An animation that has just been started sends what is at its first moment.
        assert_eq!(hits(&times, 0.0, 0.05, true, true), [0]);
        assert_eq!(hits(&times, 0.0, 0.05, false, true), []);
    }

    #[test]
    fn events_are_sent_playing_backwards_too() {
        let times = [0.1, 0.5, 0.9];
        assert_eq!(hits(&times, 0.6, -0.2, false, true), [1]);
        assert_eq!(hits(&times, 0.5, -0.2, false, true), []);
        // Back past the start: on from the end.
        assert_eq!(hits(&times, 0.2, -0.4, false, true), [0, 2]);
        assert_eq!(hits(&times, 0.2, -0.4, false, false), [0]);
    }
}
