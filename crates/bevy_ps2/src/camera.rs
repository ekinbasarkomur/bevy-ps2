//! Cameras that place themselves, and what the picture's viewpoint is.
//!
//! A [`Camera3d`] is drawn from wherever its entity's `Transform` puts it. The
//! components here move that `Transform` for you, once a frame, after the game's
//! `Update` systems:
//!
//! - [`FollowCamera`]: third person, behind and above a target, out of the walls;
//! - [`FixedCamera`]: stays where it is and turns to look at a target;
//! - [`RailCamera`]: slides along a short line of points as the target moves;
//! - [`FirstPerson`]: looks around from a stick, with limits up and down.
//!
//! Three more say which camera the picture is drawn from, and how:
//! [`CameraPriority`] (the highest wins; without any, the camera made first),
//! [`CameraBlend`] (the view glides to a camera that takes over) and [`CameraShake`]
//! (a shake on top of wherever the camera is). They change what is drawn, never a
//! camera's `Transform`, so whatever places the camera is not disturbed.
//!
//! [`View`] is the viewpoint the last frame was drawn from, with the two conversions a
//! game wants: a point of the world to the 2D screen, and a point of the screen to a
//! ray into the world.
//!
//! Each kind is moved by a job of its own (see `jobs`): a game that never makes a
//! [`RailCamera`] has no code for one, and a game with none of these pays nothing.
use crate::input::Port;
use crate::jobs::{self, State};
use crate::render::Display;
use crate::render3d::{Camera3d, perspective};
use crate::scene::{Collision, SceneId, Scenes};
use crate::tween::{Ease, ease_at};
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::component::Mutable;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryState;
use bevy_ecs::world::DeferredWorld;
use bevy_input::gamepad::Gamepad;
use bevy_math::{Mat4, Quat, Vec2, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;
use ps2_rt::float::{atan2, cos, sin, sqrt};

// ---------------------------------------------------------------- the view

/// The viewpoint a frame is drawn from: which way the camera looks and how wide.
///
/// As a resource (`Res<View>`) it is what the last frame was drawn from, shake and
/// blend included, so a marker placed with it sits exactly on what is on screen.
/// [`View::new`] makes one for any camera, for this frame's place of a camera that the
/// game moves itself.
///
/// ```ignore
/// fn name_tag(view: Res<View>, heroes: Query<&GlobalTransform, With<Hero>>,
///             mut tags: Query<&mut Transform, With<NameTag>>) {
///     let (Ok(hero), Ok(mut tag)) = (heroes.single(), tags.single_mut()) else { return };
///     // Two metres above the feet; `None` when that is behind the camera.
///     if let Some(at) = view.world_to_screen(hero.translation() + Vec3::Y * 2.0) {
///         tag.translation = at.extend(tag.translation.z);
///     }
/// }
/// ```
#[derive(Resource, Clone, Copy)]
pub struct View {
    lens: Camera3d,
    eye: Transform,
    /// Half the screen's width and height, in pixels.
    half: Vec2,
    /// World to clip space: the projection times the camera's inverse.
    pub(crate) to_clip: Mat4,
    /// How much a distance at depth 1 grows on screen, across and up.
    pub(crate) zoom: Vec2,
    /// What the cameras' late job has chosen for the frame about to be drawn (shake
    /// and blend applied). The renderer takes it; without one it picks a camera itself.
    pub(crate) next: Option<(Camera3d, Transform)>,
}

impl View {
    /// The view from a camera at its place in the world.
    pub fn new(lens: &Camera3d, eye: &GlobalTransform, display: &Display) -> View {
        View::of(
            *lens,
            eye.compute_transform(),
            half_screen(display),
            display.aspect().ratio(),
        )
    }

    /// The same from plain values; `half` is half the screen's size in pixels and
    /// `aspect` the width over the height of the TV's picture (not of its pixels: a
    /// TV shows 640 by 512 and 640 by 448 at the same shape). This is the one place
    /// that shape enters the 3D maths.
    pub(crate) fn of(lens: Camera3d, eye: Transform, half: Vec2, aspect: f32) -> View {
        let projection = perspective(lens.fov_degrees.to_radians(), aspect, lens.near, lens.far);
        View {
            lens,
            eye,
            half,
            to_clip: projection * eye.to_matrix().inverse(),
            zoom: Vec2::new(projection.x_axis.x, projection.y_axis.y),
            next: None,
        }
    }

    /// The camera's field of view and distances.
    pub fn lens(&self) -> Camera3d {
        self.lens
    }

    /// Where the camera is in the world and which way it looks (along its −z).
    pub fn eye(&self) -> Transform {
        self.eye
    }

    /// Where a point of the world is on screen, in the coordinates of [`Quad`],
    /// [`Sprite`] and [`Text`]: (0, 0) is the centre, +y is up, one unit is one pixel.
    /// `None` if the point is behind the camera or nearer than its `near` distance.
    /// A point off to a side still has a place, outside the screen.
    ///
    /// [`Quad`]: crate::Quad
    /// [`Sprite`]: crate::Sprite
    /// [`Text`]: crate::Text
    pub fn world_to_screen(&self, point: Vec3) -> Option<Vec2> {
        let clip = self.to_clip * point.extend(1.0);
        // In clip space w is the distance in front of the camera.
        if clip.w < self.lens.near || clip.w <= 0.0 {
            return None;
        }
        Some(Vec2::new(clip.x, clip.y) / clip.w * self.half)
    }

    /// The line into the world that is seen at a point of the screen (in the same 2D
    /// coordinates): where it starts, which is the camera's own place, and its
    /// direction, of length 1. Hand both to [`Collision::ray`] to find what is there.
    pub fn screen_to_ray(&self, point: Vec2) -> (Vec3, Vec3) {
        let across = point / self.half / self.zoom;
        let direction = self.eye.rotation * Vec3::new(across.x, across.y, -1.0);
        (self.eye.translation, direction.normalize())
    }

    /// Half the screen's width and height in pixels: the 2D coordinates of its top
    /// right corner.
    pub fn half_size(&self) -> Vec2 {
        self.half
    }
}

pub(crate) fn half_screen(display: &Display) -> Vec2 {
    Vec2::new(
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    )
}

/// Which camera the picture is drawn from when there are several: the one with the
/// highest number. A camera without this component counts as 0, and among equals the
/// one that was made first wins, so a game with one camera needs none of this.
///
/// ```ignore
/// // Cut to the camera over the door, and back.
/// commands.entity(door_camera).insert(CameraPriority(1));
/// commands.entity(door_camera).insert(CameraPriority(-1));
/// ```
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CameraPriority(pub i32);

/// The candidate with the highest priority; among equals, the entity made first.
///
/// (Not simply the first the query finds: the order in which a query meets entities of
/// different make-up that appeared in the same frame is not the same on every platform.)
pub(crate) fn pick<T>(candidates: impl Iterator<Item = (i32, Entity, T)>) -> Option<T> {
    let mut best: Option<(i32, Entity, T)> = None;
    for (priority, entity, candidate) in candidates {
        let better = best.as_ref().is_none_or(|(most, first, _)| {
            priority > *most || (priority == *most && entity.index_u32() < first.index_u32())
        });
        if better {
            best = Some((priority, entity, candidate));
        }
    }
    best.map(|(.., candidate)| candidate)
}

// ---------------------------------------------------------------- placing cameras

/// A turn about the upright axis.
fn about_y(angle: f32) -> Quat {
    Quat::from_xyzw(0.0, sin(angle / 2.0), 0.0, cos(angle / 2.0))
}

/// What a camera's step can look at besides its own entity.
pub(crate) struct Frame<'w> {
    world: &'w World,
    /// The right sticks of the two controllers.
    right: [Vec2; 2],
    seconds: f32,
}

impl Frame<'_> {
    /// Where an entity is in the world, and how it is turned. For an entity without a
    /// parent that is its `Transform` as the game has just left it; a child's place is
    /// the one worked out for the last frame.
    fn place(&self, entity: Entity) -> Option<(Vec3, Quat)> {
        let entity = self.world.get_entity(entity).ok()?;
        if entity.contains::<ChildOf>() {
            let (_, turn, at) = entity
                .get::<GlobalTransform>()?
                .to_scale_rotation_translation();
            Some((at, turn))
        } else {
            let own = entity.get::<Transform>()?;
            Some((own.translation, own.rotation))
        }
    }

    fn stick(&self, port: Option<Port>) -> Vec2 {
        port.map_or(Vec2::ZERO, |port| self.right[port.index()])
    }
}

/// What a placing job keeps between frames.
struct Placer<C: Component> {
    cameras: QueryState<(Entity, &'static C, &'static Transform)>,
    pads: QueryState<(&'static Gamepad, &'static Port)>,
    /// This frame's results, kept so that nothing is allocated per frame.
    moved: Vec<(Entity, C, Transform)>,
}

/// The body of each placing job: works out every camera of one kind, then writes the
/// ones that changed (a camera that stays put is not marked as moved).
fn place<C>(
    world: &mut World,
    state: &mut State,
    delta: Duration,
    step: fn(&Frame, &mut C, &mut Transform),
) where
    C: Component<Mutability = Mutable> + Copy + PartialEq,
{
    let state = state.get_or_insert_with(|| {
        Box::new(Placer::<C> {
            cameras: world.query(),
            pads: world.query(),
            moved: Vec::new(),
        })
    });
    let Some(placer) = state.downcast_mut::<Placer<C>>() else {
        return;
    };
    let mut right = [Vec2::ZERO; 2];
    for (pad, port) in placer.pads.iter(world) {
        right[port.index()] = pad.right_stick();
    }
    let frame = Frame {
        world,
        right,
        seconds: delta.as_secs_f32(),
    };
    placer.moved.clear();
    for (entity, camera, eye) in placer.cameras.iter(world) {
        let (mut now, mut placed) = (*camera, *eye);
        step(&frame, &mut now, &mut placed);
        if now != *camera || placed != *eye {
            placer.moved.push((entity, now, placed));
        }
    }
    for (entity, camera, eye) in placer.moved.drain(..) {
        let Ok(mut entity) = world.get_entity_mut(entity) else {
            continue;
        };
        if let Some(mut own) = entity.get_mut::<C>()
            && *own != camera
        {
            *own = camera;
        }
        if let Some(mut own) = entity.get_mut::<Transform>()
            && *own != eye
        {
            *own = eye;
        }
    }
}

/// Where a [`FollowCamera`] stands around its target.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Swing {
    /// On the side of the target it is already on: when the target walks sideways the
    /// camera swings round gently instead of snapping behind it. For characters on foot.
    #[default]
    Free,
    /// Behind the target's back (the target faces its own −z), turning as it turns.
    /// For cars and anything else that goes where it points.
    Behind,
    /// Always on the same side, whatever the target does: `yaw` says which.
    Fixed,
}

/// A third-person camera: behind and above `target`, looking at it.
///
/// Put it on the camera's entity. Each frame, after `Update`, it moves the entity's
/// `Transform` part of the way to where it wants to be and turns it to the target. The
/// `Transform` is all the state it has: set it yourself to put the camera somewhere at
/// once (a new level, a respawn) and it carries on from there.
///
/// ```ignore
/// commands.spawn((
///     Camera3d::default(),
///     FollowCamera::new(player).walls(level),
///     Transform::from_xyz(0.0, 3.5, 7.0),
/// ));
/// ```
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[component(on_add = enlist_follow)]
#[require(Transform)]
pub struct FollowCamera {
    /// The entity the camera follows and looks at.
    pub target: Entity,
    /// Metres from the target, along the ground.
    pub distance: f32,
    /// Metres above the target's origin (for a character, its feet).
    pub height: f32,
    /// The camera looks at a point this far above the target's origin.
    pub look_height: f32,
    /// ... and this far in front of the target, the way it faces: more of the road
    /// ahead is in view.
    pub look_ahead: f32,
    /// How quickly it closes the gap to where it wants to be: each frame it moves
    /// `speed` times the frame's length of the way (5.0 is most of the way in half a
    /// second). 0.0: no easing, it is always exactly there.
    pub speed: f32,
    /// Which side of the target it stands on.
    pub swing: Swing,
    /// For [`Swing::Fixed`]: the side it stands on, as an angle in radians about the
    /// upright axis (0 is the +z side, looking along −z). For [`Swing::Behind`]: an
    /// angle away from straight behind. For [`Swing::Free`], while aiming: the side it
    /// keeps. The stick changes it; so can the game.
    pub yaw: f32,
    /// The controller whose right stick swings the camera round the target, if any.
    pub stick: Option<Port>,
    /// Radians a second at full stick.
    pub turn_speed: f32,
    /// The level whose collision keeps the camera out of walls, if any: when
    /// something is between the target and the camera, the camera comes forward to
    /// just this side of it, and eases back out at `speed` when the way is clear.
    pub walls: Option<SceneId>,
    /// How far in front of a wall it stops, in metres; also the nearest it comes to
    /// the target. (Not used when `radius` is more than 0.)
    pub margin: f32,
    /// The wall test. 0 (the default): a line from the point looked at to the camera,
    /// with `margin`. More than 0: a ball of this radius is swept along that line
    /// ([`Collision::sweep_ball`]) and the camera stops where it touches, so it also
    /// stays out of a room's corner, where a line slips past and the picture's near
    /// edge cuts into the walls. The lens's `near` distance, or a little more, is right.
    pub radius: f32,
    /// How far it is tilted up from where `height` puts it (radians; up is higher,
    /// looking down more steeply). The right stick's up and down change it when
    /// `tilt_speed` is more than 0; the game can set it too.
    pub pitch: f32,
    /// Radians a second of tilt at full stick (pushed up: the view looks up, so the
    /// camera goes down). 0 (the default): the stick does not tilt it.
    pub tilt_speed: f32,
    /// The lowest and highest the camera may be tilted to, as angles in radians above
    /// the point it looks at: −0.35 is a little below it, 1.2 nearly overhead.
    pub pitch_limits: (f32, f32),
    /// How far the game wants it to be in its aiming place: 0 (the default) not at
    /// all, 1 wholly. Set it each frame (1 while the aim button is held).
    pub aim: f32,
    /// How far it is in its aiming place right now: follows `aim` at `aim_speed`.
    pub aiming: f32,
    /// How quickly `aiming` follows `aim` (as `speed`: 10 is most of the way in a fifth
    /// of a second).
    pub aim_speed: f32,
    /// In the aiming place the camera is this many metres from the point it looks at...
    pub aim_distance: f32,
    /// ... and that point is this far to the right of the target: the view is over the
    /// shoulder.
    pub shoulder: f32,
    /// Eases with a critically damped spring rather than closing a share of the gap
    /// each frame: it starts and stops gently and never goes past. `speed` is how stiff
    /// the spring is. Off unless set.
    pub spring: bool,
    /// The spring's speed, in metres a second (kept between frames).
    pub velocity: Vec3,
}

impl FollowCamera {
    /// Seven metres behind and three and a half above, looking at a point one metre
    /// above the target's origin.
    pub fn new(target: Entity) -> Self {
        FollowCamera {
            target,
            distance: 7.0,
            height: 3.5,
            look_height: 1.0,
            look_ahead: 0.0,
            speed: 5.0,
            swing: Swing::Free,
            yaw: 0.0,
            stick: None,
            turn_speed: 2.5,
            walls: None,
            margin: 0.3,
            radius: 0.0,
            pitch: 0.0,
            tilt_speed: 0.0,
            pitch_limits: (-0.35, 1.2),
            aim: 0.0,
            aiming: 0.0,
            aim_speed: 10.0,
            aim_distance: 2.0,
            shoulder: 0.5,
            spring: false,
            velocity: Vec3::ZERO,
        }
    }

    /// Tilted up and down by the right stick at this many radians a second, within
    /// `pitch_limits`.
    pub fn tilt(mut self, speed: f32) -> Self {
        self.tilt_speed = speed;
        self
    }

    /// Its aiming place (see `aim`): this far from the point it looks at, which is this
    /// far to the right of the target.
    pub fn aim_place(mut self, distance: f32, shoulder: f32) -> Self {
        (self.aim_distance, self.shoulder) = (distance, shoulder);
        self
    }

    /// Kept out of walls by a ball of this radius rather than a line (see `radius`).
    pub fn ball(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Eased by a critically damped spring (see `spring`).
    pub fn spring(mut self) -> Self {
        self.spring = true;
        self
    }

    /// At this distance behind and this height above.
    pub fn at(mut self, distance: f32, height: f32) -> Self {
        (self.distance, self.height) = (distance, height);
        self
    }

    /// Standing on this side of the target; see [`Swing`].
    pub fn swing(mut self, swing: Swing) -> Self {
        self.swing = swing;
        self
    }

    /// Swung round the target by this controller's right stick.
    pub fn stick(mut self, port: Port) -> Self {
        self.stick = Some(port);
        self
    }

    /// Kept out of this level's walls. (For a level made in code, see
    /// [`Scenes::add_collision`].)
    pub fn walls(mut self, level: SceneId) -> Self {
        self.walls = Some(level);
        self
    }

    /// One frame: moves `eye` on. `target` and `facing` are where the target is and how
    /// it is turned, `stick` the right stick's left-right reading (−1 to 1), `walls`
    /// what the camera must not look through, `seconds` the frame's length. The job
    /// calls this; it is public for a game that wants to drive a camera by hand.
    pub fn step(
        &mut self,
        eye: &mut Transform,
        target: (Vec3, Quat),
        stick: f32,
        walls: Option<&Collision>,
        seconds: f32,
    ) {
        self.look(eye, target, Vec2::new(stick, 0.0), walls, seconds);
    }

    /// [`FollowCamera::step`] with the whole right stick: its up and down tilt the
    /// camera when `tilt_speed` is more than 0. The job calls this.
    pub fn look(
        &mut self,
        eye: &mut Transform,
        (target, facing): (Vec3, Quat),
        stick: Vec2,
        walls: Option<&Collision>,
        seconds: f32,
    ) {
        let level = |v: Vec3| v.with_y(0.0).try_normalize();
        // To the right of a camera on the `side` of the target, on the level.
        let right_of = |side: Vec3| Vec3::new(side.z, 0.0, -side.x);
        // Stick to the right: the view turns right, so the camera goes round to the left.
        let swung = -stick.x * self.turn_speed * seconds;
        let direction = match self.swing {
            Swing::Free if self.aim == 0.0 && self.aiming == 0.0 => {
                let side = level(eye.translation - target).unwrap_or(Vec3::Z);
                if swung == 0.0 {
                    side
                } else {
                    about_y(swung) * side
                }
            }
            // While it aims, a free camera keeps its side in `yaw`, taken from where it
            // was when aiming began: over the shoulder, its place no longer says it.
            Swing::Free => {
                if self.aiming == 0.0 {
                    let side = level(eye.translation - target).unwrap_or(Vec3::Z);
                    self.yaw = atan2(side.x, side.z);
                }
                self.yaw += swung;
                Vec3::new(sin(self.yaw), 0.0, cos(self.yaw))
            }
            Swing::Behind => {
                self.yaw += swung;
                let back = level(facing * Vec3::Z).unwrap_or(Vec3::Z);
                if self.yaw == 0.0 {
                    back
                } else {
                    about_y(self.yaw) * back
                }
            }
            Swing::Fixed => {
                self.yaw += swung;
                Vec3::new(sin(self.yaw), 0.0, cos(self.yaw))
            }
        };
        let mut wanted = target + direction * self.distance + Vec3::Y * self.height;
        let head = target + Vec3::Y * self.look_height;
        // Tilt and aim, for a camera that uses them; without, the place is as above.
        let rise = self.height - self.look_height;
        if self.tilt_speed != 0.0 {
            let start = atan2(rise, self.distance);
            let (low, high) = self.pitch_limits;
            self.pitch = (self.pitch - stick.y * self.tilt_speed * seconds)
                .clamp(low - start, (high - start).max(low - start));
        }
        if self.aim != self.aiming {
            let closer = (self.aim - self.aiming) * (self.aim_speed * seconds).min(1.0);
            self.aiming = if (self.aim - self.aiming - closer).abs() < 1e-3 {
                self.aim
            } else {
                self.aiming + closer
            };
        }
        let mut pivot = head;
        if self.pitch != 0.0 || self.aiming != 0.0 {
            let arm = sqrt(self.distance * self.distance + rise * rise);
            let angle = atan2(rise, self.distance) + self.pitch;
            let reach = arm + (self.aim_distance - arm) * self.aiming;
            pivot += right_of(direction) * (self.shoulder * self.aiming);
            wanted = pivot + (direction * cos(angle) + Vec3::Y * sin(angle)) * reach;
        }
        let mut position = if self.speed <= 0.0 {
            wanted
        } else if self.spring {
            let (now, velocity) =
                spring_step(eye.translation, self.velocity, wanted, self.speed, seconds);
            self.velocity = velocity;
            now
        } else {
            eye.translation
                .lerp(wanted, (self.speed * seconds).min(1.0))
        };
        if let Some(walls) = walls {
            let free = position;
            if self.radius > 0.0 {
                (pivot, position) = keep_out_ball(walls, head, pivot, position, self.radius);
            } else {
                position = keep_out(walls, pivot, position, self.margin);
            }
            // Brought in by a wall: the spring starts again from rest.
            if position != free {
                self.velocity = Vec3::ZERO;
            }
        }
        let mut focus = pivot;
        if self.look_ahead != 0.0 {
            focus += level(facing * Vec3::NEG_Z).unwrap_or(Vec3::NEG_Z) * self.look_ahead;
        }
        if self.radius > 0.0 && (focus - position).length_squared() < 1e-6 {
            // Pushed right up to the point it looks at: it keeps looking the same way.
            *eye = Transform::from_translation(position).looking_to(pivot - wanted, Vec3::Y);
        } else {
            *eye = Transform::from_translation(position).looking_at(focus, Vec3::Y);
        }
    }
}

/// One step of a critically damped spring pulling `now` (moving at `velocity`)
/// towards `wanted`, `stiffness` being how quickly: where it is after `seconds`, and
/// how fast it then moves. It never goes past `wanted`.
fn spring_step(
    now: Vec3,
    velocity: Vec3,
    wanted: Vec3,
    stiffness: f32,
    seconds: f32,
) -> (Vec3, Vec3) {
    let x = stiffness * seconds;
    // e^-x, closely enough (Game Programming Gems 4, "Critically damped ease-in/out").
    let fade = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
    let gap = now - wanted;
    let push = (velocity + gap * stiffness) * seconds;
    (
        wanted + (gap + push) * fade,
        (velocity - push * stiffness) * fade,
    )
}

/// For a camera kept out by a ball: the point looked at, brought back towards `head`
/// if a wall is between them (over the shoulder, against a wall), and the camera's
/// place, as far towards `wanted` as a ball of `radius` gets from that point.
fn keep_out_ball(
    walls: &Collision,
    head: Vec3,
    pivot: Vec3,
    wanted: Vec3,
    radius: f32,
) -> (Vec3, Vec3) {
    // Stop a hair short of the touch, so the ball is never in a wall.
    const SKIN: f32 = 0.002;
    let short_of = |from: Vec3, to: Vec3| {
        let Some(hit) = walls.sweep_ball(from, to, radius) else {
            return to;
        };
        let away = to - from;
        from + away * ((hit.distance - SKIN).max(0.0) / sqrt(away.length_squared()))
    };
    let pivot = if pivot == head {
        pivot
    } else {
        short_of(head, pivot)
    };
    (pivot, short_of(pivot, wanted))
}

/// Where a camera that wants to be at `wanted` can be and still see `head`: `wanted`
/// itself if nothing is between the two, or else `margin` metres this side of the first
/// thing that is (and no nearer to `head` than `margin`).
fn keep_out(walls: &Collision, head: Vec3, wanted: Vec3, margin: f32) -> Vec3 {
    let Some(hit) = walls.segment(head, wanted) else {
        return wanted;
    };
    let away = wanted - head;
    let length = away.length();
    if length <= margin {
        return wanted;
    }
    head + away * ((hit.distance - margin).max(margin) / length)
}

fn enlist_follow(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<FollowCamera>(&mut world, |world, state, delta| {
        place::<FollowCamera>(world, state, delta, |frame, camera, eye| {
            let Some(target) = frame.place(camera.target) else {
                return;
            };
            let walls = camera.walls.and_then(|level| {
                frame
                    .world
                    .get_resource::<Scenes>()
                    .and_then(|scenes| scenes.collision(level))
            });
            let stick = frame.stick(camera.stick);
            camera.look(eye, target, stick, walls, frame.seconds);
        });
    });
}

/// A camera that stays where its `Transform` puts it and turns to look at `target`: a
/// security camera, a view from a corner of the room.
///
/// ```ignore
/// commands.spawn((
///     Camera3d::default(),
///     FixedCamera::new(player),
///     Transform::from_xyz(6.0, 4.0, 6.0),
/// ));
/// ```
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[component(on_add = enlist_fixed)]
#[require(Transform)]
pub struct FixedCamera {
    /// The entity the camera keeps looking at.
    pub target: Entity,
    /// The camera looks at a point this far above the target's origin.
    pub look_height: f32,
}

impl FixedCamera {
    /// Looks at a point one metre above the target's origin.
    pub fn new(target: Entity) -> Self {
        FixedCamera {
            target,
            look_height: 1.0,
        }
    }
}

fn enlist_fixed(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<FixedCamera>(&mut world, |world, state, delta| {
        place::<FixedCamera>(world, state, delta, |frame, camera, eye| {
            if let Some((target, _)) = frame.place(camera.target) {
                eye.look_at(target + Vec3::Y * camera.look_height, Vec3::Y);
            }
        });
    });
}

/// A camera on a rail: it moves along a line through a few points, to the place on the
/// line that is nearest to `target`, and looks at the target. For a corridor or a
/// street seen from one side.
///
/// ```ignore
/// let rail = [Vec3::new(-10.0, 4.0, 8.0), Vec3::new(0.0, 5.0, 10.0), Vec3::new(10.0, 4.0, 8.0)];
/// commands.spawn((Camera3d::default(), RailCamera::new(player, &rail), Transform::from_translation(rail[0])));
/// ```
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[component(on_add = enlist_rail)]
#[require(Transform)]
pub struct RailCamera {
    /// The entity the camera keeps looking at, and stays beside along the rail.
    pub target: Entity,
    points: [Vec3; Self::POINTS],
    count: usize,
    /// The camera looks at a point this far above the target's origin.
    pub look_height: f32,
    /// How quickly it moves to its place on the rail, as [`FollowCamera::speed`];
    /// 0.0: no easing.
    pub speed: f32,
}

impl RailCamera {
    /// How many points a rail can hold.
    pub const POINTS: usize = 8;

    /// A rail through these points in order: [`RailCamera::POINTS`] at most, more are left out.
    pub fn new(target: Entity, points: &[Vec3]) -> Self {
        let count = points.len().min(Self::POINTS);
        let mut rail = [Vec3::ZERO; Self::POINTS];
        rail[..count].copy_from_slice(&points[..count]);
        RailCamera {
            target,
            points: rail,
            count,
            look_height: 1.0,
            speed: 5.0,
        }
    }

    /// The rail's points.
    pub fn points(&self) -> &[Vec3] {
        &self.points[..self.count]
    }

    /// The place on the rail that is nearest to `to`.
    pub fn nearest(&self, to: Vec3) -> Vec3 {
        let points = self.points();
        let mut best = points.first().copied().unwrap_or(to);
        let mut least = (best - to).length_squared();
        for pair in points.windows(2) {
            let along = pair[1] - pair[0];
            let length = along.length_squared();
            let part = if length > 0.0 {
                ((to - pair[0]).dot(along) / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let on_rail = pair[0] + along * part;
            let gap = (on_rail - to).length_squared();
            if gap < least {
                (best, least) = (on_rail, gap);
            }
        }
        best
    }
}

fn enlist_rail(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<RailCamera>(&mut world, |world, state, delta| {
        place::<RailCamera>(world, state, delta, |frame, camera, eye| {
            let Some((target, _)) = frame.place(camera.target) else {
                return;
            };
            let wanted = camera.nearest(target);
            let position = if camera.speed > 0.0 {
                eye.translation
                    .lerp(wanted, (camera.speed * frame.seconds).min(1.0))
            } else {
                wanted
            };
            *eye = Transform::from_translation(position)
                .looking_at(target + Vec3::Y * camera.look_height, Vec3::Y);
        });
    });
}

/// Looking around in first person: turns the entity's `Transform` to `yaw` and `pitch`,
/// which a controller's right stick changes. Where the entity is stays yours: make the
/// camera a child of the player at the height of the eyes, or move it yourself.
///
/// ```ignore
/// commands.spawn((Player, Transform::from_xyz(0.0, 0.0, 5.0))).with_child((
///     Camera3d::default(),
///     FirstPerson::new(Port::ONE),
///     Transform::from_xyz(0.0, 1.6, 0.0),
/// ));
/// // Walk the way the camera looks:
/// let step = look.forward() * stick.y + look.right() * stick.x;
/// ```
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[component(on_add = enlist_first_person)]
#[require(Transform)]
pub struct FirstPerson {
    /// Radians about the upright axis: 0 looks along −z, more turns left.
    pub yaw: f32,
    /// Radians above the horizon (below, if negative).
    pub pitch: f32,
    /// The controller whose right stick looks around, if any. Without one, set `yaw`
    /// and `pitch` yourself or call [`FirstPerson::turn`].
    pub stick: Option<Port>,
    /// Radians a second at full stick.
    pub turn_speed: f32,
    /// The furthest it looks up and down, in radians from the horizon.
    pub pitch_limit: f32,
    /// Stick up looks down, as in a plane.
    pub invert: bool,
}

impl FirstPerson {
    /// Looks along −z, level; turned by this controller's right stick, up to 80° up
    /// and down.
    pub fn new(port: Port) -> Self {
        FirstPerson {
            yaw: 0.0,
            pitch: 0.0,
            stick: Some(port),
            turn_speed: 2.5,
            pitch_limit: 1.4,
            invert: false,
        }
    }

    /// Turns by a stick's reading (right and up are positive) for a frame of this length.
    pub fn turn(&mut self, stick: Vec2, seconds: f32) {
        let up = if self.invert { -stick.y } else { stick.y };
        self.yaw -= stick.x * self.turn_speed * seconds;
        self.pitch = (self.pitch + up * self.turn_speed * seconds)
            .clamp(-self.pitch_limit, self.pitch_limit);
    }

    /// The rotation that looks this way.
    pub fn rotation(&self) -> Quat {
        let half = self.pitch / 2.0;
        about_y(self.yaw) * Quat::from_xyzw(sin(half), 0.0, 0.0, cos(half))
    }

    /// The way it looks, along the ground, length 1: the direction to walk "forward".
    pub fn forward(&self) -> Vec3 {
        Vec3::new(-sin(self.yaw), 0.0, -cos(self.yaw))
    }

    /// To its right along the ground, length 1.
    pub fn right(&self) -> Vec3 {
        Vec3::new(cos(self.yaw), 0.0, -sin(self.yaw))
    }
}

fn enlist_first_person(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist::<FirstPerson>(&mut world, |world, state, delta| {
        place::<FirstPerson>(world, state, delta, |frame, camera, eye| {
            camera.turn(frame.stick(camera.stick), frame.seconds);
            eye.rotation = camera.rotation();
        });
    });
}

// ---------------------------------------------------------------- shake and blends

/// A shake of the picture, on a camera's entity: it is drawn shaken while that camera
/// is the one in use (it fades whether in use or not). The camera's `Transform` is
/// left alone.
///
/// `trauma` is how hard it shakes, from 0 to 1, and it fades by itself. The picture
/// moves by the square of it, so a little trauma is a tremble and a lot is a jolt.
/// The movement is a smooth wobble worked out from the time alone, the same on every
/// platform; it uses no random numbers of the game's.
///
/// ```ignore
/// commands.spawn((Camera3d::default(), CameraShake::default()));
///
/// fn crash(mut shakes: Query<&mut CameraShake>) {
///     for mut shake in &mut shakes {
///         shake.add(0.6);
///     }
/// }
/// ```
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[component(on_add = enlist_rig)]
pub struct CameraShake {
    /// How hard it shakes now, 0 to 1.
    pub trauma: f32,
    /// How much trauma goes away each second.
    pub decay: f32,
    /// The furthest the camera moves sideways and up at full trauma, in metres.
    pub offset: f32,
    /// The furthest it turns at full trauma, in radians.
    pub turn: f32,
    /// Wobbles a second.
    pub speed: f32,
    /// Seconds it has been shaking: where in the wobble it is.
    seconds: f32,
}

impl Default for CameraShake {
    /// Still; at full trauma 0.3 m and about 3°, 15 wobbles a second, gone in a
    /// little over a second.
    fn default() -> Self {
        CameraShake {
            trauma: 0.0,
            decay: 0.8,
            offset: 0.3,
            turn: 0.05,
            speed: 15.0,
            seconds: 0.0,
        }
    }
}

impl CameraShake {
    /// Shakes harder by this much (1.0 is the most there is).
    pub fn add(&mut self, trauma: f32) {
        self.trauma = (self.trauma + trauma).clamp(0.0, 1.0);
    }

    /// Whether it is shaking at all.
    pub fn shaking(&self) -> bool {
        self.trauma > 0.0
    }

    /// Where the shake puts a camera right now: how far it is moved (in the camera's
    /// own right, up and forward) and how it is turned.
    pub fn now(&self) -> (Vec3, Quat) {
        let strength = self.trauma * self.trauma;
        if strength <= 0.0 {
            return (Vec3::ZERO, Quat::IDENTITY);
        }
        let at = self.seconds * self.speed;
        let moved = Vec3::new(wobble(0, at), wobble(1, at), 0.0) * (self.offset * strength);
        // Small angles: half of each goes straight into the rotation, no trigonometry.
        let half = self.turn * strength * 0.5;
        let turned = Quat::from_xyzw(
            wobble(2, at) * half,
            wobble(3, at) * half,
            wobble(4, at) * half,
            1.0,
        )
        .normalize();
        (moved, turned)
    }

    /// Moves the shake on by a frame: the wobble goes on and the trauma fades. The
    /// engine calls this once a frame.
    pub fn tick(&mut self, seconds: f32) {
        self.seconds += seconds;
        self.trauma = (self.trauma - self.decay * seconds).max(0.0);
        if self.trauma <= 0.0 {
            // At rest: the next shake starts from the same place every time.
            self.seconds = 0.0;
        }
    }

    /// A camera's place with the shake on top.
    fn apply(&self, eye: Transform) -> Transform {
        let (moved, turned) = self.now();
        Transform {
            translation: eye.translation + eye.rotation * moved,
            rotation: eye.rotation * turned,
            scale: eye.scale,
        }
    }
}

/// A smooth wobble between −1 and 1: a number for each whole `at` (and each
/// `channel`), made by scrambling the bits of the two, and an easy curve from one to
/// the next. Only integer arithmetic makes the numbers, so every platform has the same.
fn wobble(channel: u32, at: f32) -> f32 {
    let knot = |index: u32| {
        let mut bits = index
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add(channel.wrapping_mul(0x85EB_CA6B))
            ^ 0x2545_F491;
        bits ^= bits >> 15;
        bits = bits.wrapping_mul(0x2C1B_3C6D);
        bits ^= bits >> 12;
        bits = bits.wrapping_mul(0x297A_2D39);
        bits ^= bits >> 15;
        (bits >> 8) as f32 * (2.0 / (1 << 24) as f32) - 1.0
    };
    let whole = at as u32;
    let part = at - whole as f32;
    let (from, to) = (knot(whole), knot(whole.wrapping_add(1)));
    from + (to - from) * (part * part * (3.0 - 2.0 * part))
}

/// A glide to this camera: when it becomes the one the picture is drawn from (see
/// [`CameraPriority`]), the view moves over from where it was, in `seconds`, along
/// `ease`. Place, direction, field of view and distances all blend. Without this
/// component the change is a cut.
///
/// ```ignore
/// commands.spawn((
///     Camera3d::default(),
///     CameraBlend::new(1.5).ease(Ease::CubicInOut),
///     Transform::from_xyz(6.0, 4.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
/// ));
/// ```
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[component(on_add = enlist_rig)]
pub struct CameraBlend {
    /// How long the move from one camera to the next takes, in seconds.
    pub seconds: f32,
    /// The curve the move follows. `CameraBlend::new` gives `Ease::QuadraticInOut`.
    pub ease: Ease,
}

impl CameraBlend {
    /// Over this many seconds, slow at both ends (`Ease::QuadraticInOut`).
    pub fn new(seconds: f32) -> Self {
        CameraBlend {
            seconds,
            ease: Ease::QuadraticInOut,
        }
    }

    /// Along this curve instead.
    pub fn ease(mut self, ease: Ease) -> Self {
        self.ease = ease;
        self
    }
}

/// A viewpoint part of the way from one to another: `share` 0 is `from`, 1 is `to`.
fn mix(
    from: (Camera3d, Transform),
    to: (Camera3d, Transform),
    share: f32,
) -> (Camera3d, Transform) {
    let between = |a: f32, b: f32| a + (b - a) * share;
    (
        Camera3d {
            fov_degrees: between(from.0.fov_degrees, to.0.fov_degrees),
            near: between(from.0.near, to.0.near),
            far: between(from.0.far, to.0.far),
        },
        Transform {
            translation: from.1.translation.lerp(to.1.translation, share),
            rotation: from.1.rotation.slerp(to.1.rotation, share),
            scale: to.1.scale,
        },
    )
}

/// A blend that is under way.
#[derive(Clone, Copy)]
struct Blending {
    /// The camera the view is leaving, as long as it exists; `None`: the view the
    /// blend started from, kept in `start`.
    from: Option<Entity>,
    start: (Camera3d, Transform),
    elapsed: f32,
    blend: CameraBlend,
}

impl Blending {
    /// The view now, on the way from `from` to `to`; `None` once the time is up.
    /// Then moves on by a frame. The first frame shows the start, as a tween does.
    fn step(
        &mut self,
        from: (Camera3d, Transform),
        to: (Camera3d, Transform),
        seconds: f32,
    ) -> Option<(Camera3d, Transform)> {
        if self.elapsed >= self.blend.seconds {
            return None;
        }
        let share = ease_at(self.blend.ease, self.elapsed / self.blend.seconds);
        self.elapsed += seconds;
        Some(mix(from, to, share))
    }
}

/// What a camera is, for the job that chooses one.
type Candidate = (
    Entity,
    &'static Camera3d,
    &'static GlobalTransform,
    Option<&'static CameraPriority>,
    Option<&'static CameraBlend>,
    Option<&'static mut CameraShake>,
);

/// What the late job keeps between frames.
struct Rig {
    cameras: QueryState<Candidate>,
    /// The camera in use last frame, and the view it gave (blended, not shaken).
    active: Option<Entity>,
    last: (Camera3d, Transform),
    blending: Option<Blending>,
}

/// The late job of [`CameraBlend`] and [`CameraShake`]: once every camera has its place
/// for the frame, chooses the one in use, blends towards it if it has just taken over,
/// shakes it, and leaves the result for the renderer in [`View`].
fn rig(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    let state = state.get_or_insert_with(|| {
        Box::new(Rig {
            cameras: world.query(),
            active: None,
            last: (Camera3d::default(), Transform::IDENTITY),
            blending: None,
        })
    });
    let Some(rig) = state.downcast_mut::<Rig>() else {
        return;
    };
    let viewpoint = |lens: &Camera3d, at: &GlobalTransform| (*lens, at.compute_transform());
    let chosen = pick(
        rig.cameras
            .iter(world)
            .map(|(entity, lens, at, priority, blend, _)| {
                let priority = priority.map_or(0, |priority| priority.0);
                (
                    priority,
                    entity,
                    (entity, viewpoint(lens, at), blend.copied()),
                )
            }),
    );
    let Some((entity, to, blend)) = chosen else {
        rig.active = None;
        rig.blending = None;
        return;
    };
    // A camera that has just taken over from another: glide to it, if it asks for that.
    if rig.active != Some(entity) {
        rig.blending = match (rig.active, blend) {
            (Some(previous), Some(blend)) => Some(Blending {
                // Leaving a blend half-way: from where the view was, standing still.
                from: rig.blending.is_none().then_some(previous),
                start: rig.last,
                elapsed: 0.0,
                blend,
            }),
            _ => None,
        };
        rig.active = Some(entity);
    }
    let mut shown = to;
    if let Some(blending) = &mut rig.blending {
        let from = blending
            .from
            .and_then(|from| rig.cameras.get(world, from).ok())
            .map_or(blending.start, |(_, lens, at, ..)| viewpoint(lens, at));
        match blending.step(from, to, seconds) {
            Some(between) => shown = between,
            None => rig.blending = None,
        }
    }
    rig.last = shown;
    // Every shake fades, in use or not: a camera that takes over later does not bring
    // an old shake with it. Only the one in use shows.
    for (other, .., shake) in rig.cameras.iter_mut(world) {
        let Some(mut shake) = shake else { continue };
        if !shake.shaking() {
            continue;
        }
        if other == entity {
            shown.1 = shake.apply(shown.1);
        }
        shake.tick(seconds);
    }
    if let Some(mut view) = world.get_resource_mut::<View>() {
        view.next = Some(shown);
    }
}

/// Stands for the late job in the list of jobs: one for both components.
struct RigJob;

fn enlist_rig(mut world: DeferredWorld, _: HookContext) {
    jobs::enlist_late::<RigJob>(&mut world, rig);
}

/// `app.property_in_scene::<FollowCamera>("FollowCamera")`: on the level's camera
/// object, the property names the object the camera follows. Beside it: `CameraDistance`
/// and `CameraHeight`, in metres (7 and 3.5 unless set).
impl crate::FromScene for FollowCamera {
    fn from_scene(
        value: &crate::Value,
        all: &crate::Properties,
        scene: &crate::InScene,
        entity: &mut bevy_ecs::system::EntityCommands,
    ) {
        if let Some(target) = scene.named(value) {
            let usual = FollowCamera::new(target);
            let distance = all.number("CameraDistance").unwrap_or(usual.distance);
            let height = all.number("CameraHeight").unwrap_or(usual.height);
            entity.insert(usual.at(distance, height));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    const HALF: Vec2 = Vec2::new(320.0, 224.0);

    fn view() -> View {
        let eye = Transform::from_xyz(3.0, 4.0, 9.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y);
        View::of(Camera3d::default(), eye, HALF, 4.0 / 3.0)
    }

    #[test]
    fn the_point_looked_at_is_the_centre_of_the_screen() {
        let at = view().world_to_screen(Vec3::new(0.0, 1.0, 0.0)).unwrap();
        assert!(at.length() < 1e-3, "{at}");
    }

    #[test]
    fn up_is_up_and_right_is_right() {
        let eye = Transform::from_xyz(0.0, 0.0, 10.0);
        let view = View::of(Camera3d::default(), eye, HALF, 4.0 / 3.0);
        let right = view.world_to_screen(Vec3::new(1.0, 0.0, 0.0)).unwrap();
        let up = view.world_to_screen(Vec3::new(0.0, 1.0, 0.0)).unwrap();
        assert!(right.x > 1.0 && right.y.abs() < 1e-3);
        assert!(up.y > 1.0 && up.x.abs() < 1e-3);
        // 60° up and down: the top of the screen is tan(30°) of the distance away.
        let top = view
            .world_to_screen(Vec3::new(0.0, 10.0 * 0.577_350_3, 0.0))
            .unwrap();
        assert!((top.y - HALF.y).abs() < 0.01, "{top}");
        // A 4:3 picture: the right edge is 4/3 of that to the side.
        let edge = view
            .world_to_screen(Vec3::new(10.0 * 0.577_350_3 * 4.0 / 3.0, 0.0, 0.0))
            .unwrap();
        assert!((edge.x - HALF.x).abs() < 0.01, "{edge}");
    }

    #[test]
    fn a_wide_screen_shows_more_to_the_sides_and_the_same_up_and_down() {
        let eye = Transform::from_xyz(0.0, 0.0, 10.0);
        let standard = View::of(Camera3d::default(), eye, HALF, 4.0 / 3.0);
        let wide = View::of(Camera3d::default(), eye, HALF, 16.0 / 9.0);
        let point = Vec3::new(2.0, 2.0, 0.0);
        let (a, b) = (
            standard.world_to_screen(point).unwrap(),
            wide.world_to_screen(point).unwrap(),
        );
        // In the frame buffer the point is at three quarters of the way sideways (the
        // TV stretches it back), and no higher or lower.
        assert!((b.x - a.x * 0.75).abs() < 1e-3, "{a} {b}");
        assert!((b.y - a.y).abs() < 1e-3, "{a} {b}");
        // The right edge of the screen is 16/9 of the top's height away.
        let edge = wide
            .world_to_screen(Vec3::new(10.0 * 0.577_350_3 * 16.0 / 9.0, 0.0, 0.0))
            .unwrap();
        assert!((edge.x - HALF.x).abs() < 0.01, "{edge}");
        // And a point of the screen still names the line it is seen along.
        let (from, along) = wide.screen_to_ray(b);
        let reached = from + along * (point - from).length();
        assert!((reached - point).length() < 1e-3, "{reached}");
    }

    #[test]
    fn behind_the_camera_is_nowhere() {
        let eye = Transform::from_xyz(0.0, 0.0, 10.0);
        let view = View::of(Camera3d::default(), eye, HALF, 4.0 / 3.0);
        assert!(view.world_to_screen(Vec3::new(0.0, 0.0, 11.0)).is_none());
        // Nearer than `near` (1 m) is not drawn either.
        assert!(view.world_to_screen(Vec3::new(0.0, 0.0, 9.5)).is_none());
        assert!(view.world_to_screen(Vec3::new(0.0, 0.0, 8.0)).is_some());
    }

    #[test]
    fn a_ray_through_a_points_place_on_screen_passes_through_the_point() {
        let view = view();
        for point in [
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-2.5, 0.0, 1.0),
            Vec3::new(4.0, 3.0, -6.0),
            Vec3::new(1.0, -2.0, 3.5),
        ] {
            let on_screen = view.world_to_screen(point).unwrap();
            let (origin, direction) = view.screen_to_ray(on_screen);
            assert!((direction.length() - 1.0).abs() < 1e-5);
            let along = (point - origin).dot(direction);
            let miss = (origin + direction * along - point).length();
            assert!(along > 0.0 && miss < 1e-3, "{point}: missed by {miss}");
            // And back again.
            let back = view.world_to_screen(origin + direction * 5.0).unwrap();
            assert!((back - on_screen).length() < 1e-2);
        }
    }

    #[test]
    fn the_highest_priority_wins_and_the_first_made_among_equals() {
        let entity = |index: u32| Entity::from_raw_u32(index).unwrap();
        let (a, b, c) = (entity(1), entity(2), entity(3));
        // In whatever order they are met.
        assert_eq!(
            pick([(0, b, 'b'), (0, a, 'a'), (0, c, 'c')].into_iter()),
            Some('a')
        );
        assert_eq!(
            pick([(0, a, 'a'), (2, c, 'c'), (2, b, 'b')].into_iter()),
            Some('b')
        );
        assert_eq!(pick([(-1, a, 'a'), (0, b, 'b')].into_iter()), Some('b'));
        assert_eq!(pick::<char>([].into_iter()), None);
    }

    fn follow() -> FollowCamera {
        FollowCamera::new(Entity::PLACEHOLDER)
    }

    #[test]
    fn a_follow_camera_closes_the_gap_and_stays_there() {
        let mut camera = follow();
        let mut eye = Transform::from_xyz(20.0, 0.0, 30.0);
        let target = (Vec3::new(1.0, 0.0, 2.0), Quat::IDENTITY);
        let mut gap = f32::MAX;
        for _ in 0..200 {
            camera.step(&mut eye, target, 0.0, None, 1.0 / 50.0);
            let level = (eye.translation - target.0).with_y(0.0).length();
            let now = (level - camera.distance).abs() + (eye.translation.y - camera.height).abs();
            assert!(now <= gap + 1e-4, "the gap never grows");
            gap = now;
        }
        assert!(gap < 1e-3, "{gap}");
        // It looks at the point above the target's origin.
        let to_focus = (target.0 + Vec3::Y - eye.translation).normalize();
        assert!((eye.rotation * Vec3::NEG_Z).dot(to_focus) > 0.9999);
    }

    #[test]
    fn without_easing_it_is_there_at_once() {
        let mut camera = follow().swing(Swing::Fixed);
        camera.speed = 0.0;
        let mut eye = Transform::from_xyz(20.0, 0.0, 30.0);
        camera.step(&mut eye, (Vec3::X, Quat::IDENTITY), 0.0, None, 0.02);
        assert!((eye.translation - Vec3::new(1.0, 3.5, 7.0)).length() < 1e-4);
    }

    #[test]
    fn behind_follows_the_targets_back() {
        let mut camera = follow().swing(Swing::Behind);
        camera.speed = 0.0;
        let mut eye = Transform::IDENTITY;
        // Facing +x (a quarter turn to the right): its back is towards −x.
        let facing = about_y(-core::f32::consts::FRAC_PI_2);
        camera.step(&mut eye, (Vec3::ZERO, facing), 0.0, None, 0.02);
        assert!((eye.translation - Vec3::new(-7.0, 3.5, 0.0)).length() < 1e-4);
        // Looking ahead moves the point looked at along the way it faces.
        camera.look_ahead = 4.0;
        camera.step(&mut eye, (Vec3::ZERO, facing), 0.0, None, 0.02);
        let to_focus = (Vec3::new(4.0, 1.0, 0.0) - eye.translation).normalize();
        assert!((eye.rotation * Vec3::NEG_Z).dot(to_focus) > 0.9999);
    }

    #[test]
    fn the_stick_swings_it_round() {
        let mut camera = follow().swing(Swing::Fixed);
        camera.speed = 0.0;
        let mut eye = Transform::IDENTITY;
        // Full right for as long as a quarter turn takes.
        let seconds = core::f32::consts::FRAC_PI_2 / camera.turn_speed;
        camera.step(&mut eye, (Vec3::ZERO, Quat::IDENTITY), 1.0, None, seconds);
        // The camera has gone round to the −x side: the view has turned right.
        assert!((eye.translation - Vec3::new(-7.0, 3.5, 0.0)).length() < 1e-4);
        // A free camera turns as far, from wherever it is.
        let mut camera = follow();
        camera.speed = 0.0;
        let mut eye = Transform::from_xyz(0.0, 3.5, 7.0);
        camera.step(&mut eye, (Vec3::ZERO, Quat::IDENTITY), 1.0, None, seconds);
        assert!((eye.translation - Vec3::new(-7.0, 3.5, 0.0)).length() < 1e-4);
    }

    /// A wall across z = 3, from the ground to 5 m up, 20 m wide.
    fn wall() -> Collision {
        let corner = |x: f32, y: f32| Vec3::new(x, y, 3.0);
        Collision::from_triangles(vec![
            [corner(-10.0, 0.0), corner(10.0, 0.0), corner(10.0, 5.0)],
            [corner(-10.0, 0.0), corner(10.0, 5.0), corner(-10.0, 5.0)],
        ])
    }

    #[test]
    fn a_wall_pulls_the_camera_in_and_it_eases_back_out() {
        let walls = wall();
        let mut camera = follow().swing(Swing::Fixed);
        let mut eye = Transform::from_xyz(0.0, 3.5, 7.0);
        let target = (Vec3::ZERO, Quat::IDENTITY);
        for _ in 0..50 {
            camera.step(&mut eye, target, 0.0, Some(&walls), 0.02);
            // In front of the wall on every frame, and nothing in the way.
            assert!(eye.translation.z < 3.0, "{}", eye.translation);
            assert!(walls.segment(Vec3::Y, eye.translation).is_none());
        }
        // The margin is along the line of sight, so a little less than that off the wall.
        assert!(eye.translation.z > 2.6 && eye.translation.y > 1.0);
        // The wall goes away: back out, part of the way each frame.
        camera.step(&mut eye, target, 0.0, None, 0.02);
        assert!(eye.translation.z > 3.0 && eye.translation.z < 4.0);
        for _ in 0..200 {
            camera.step(&mut eye, target, 0.0, None, 0.02);
        }
        assert!((eye.translation - Vec3::new(0.0, 3.5, 7.0)).length() < 1e-3);
    }

    #[test]
    fn the_stick_tilts_it_within_its_limits() {
        let mut camera = follow().swing(Swing::Fixed).tilt(2.0);
        camera.speed = 0.0;
        let mut eye = Transform::IDENTITY;
        let target = (Vec3::ZERO, Quat::IDENTITY);
        let head = Vec3::Y * camera.look_height;
        let arm = (Vec3::new(0.0, 3.5, 7.0) - head).length();
        // Stick up for a long time: the view looks up, the camera goes down to its lowest.
        for _ in 0..100 {
            camera.look(&mut eye, target, Vec2::Y, None, 0.02);
        }
        let low = eye.translation - head;
        assert!((low.length() - arm).abs() < 1e-3, "{low}");
        assert!(
            (low.y / arm - sin(camera.pitch_limits.0)).abs() < 1e-3,
            "{low}"
        );
        // Down: as high as it may go.
        for _ in 0..200 {
            camera.look(&mut eye, target, Vec2::NEG_Y, None, 0.02);
        }
        let high = eye.translation - head;
        assert!(
            (high.y / arm - sin(camera.pitch_limits.1)).abs() < 1e-3,
            "{high}"
        );
        assert!(high.z > 0.0 && high.x.abs() < 1e-4);
        // A camera without tilt ignores the stick's up and down.
        let mut plain = follow().swing(Swing::Fixed);
        plain.speed = 0.0;
        plain.look(&mut eye, target, Vec2::Y, None, 0.02);
        assert!((eye.translation - Vec3::new(0.0, 3.5, 7.0)).length() < 1e-4);
    }

    #[test]
    fn aiming_brings_it_over_the_shoulder_and_back() {
        let mut camera = follow().aim_place(2.0, 0.5);
        let mut eye = Transform::from_xyz(0.0, 3.5, 7.0);
        let target = (Vec3::ZERO, Quat::IDENTITY);
        camera.aim = 1.0;
        for _ in 0..200 {
            camera.step(&mut eye, target, 0.0, None, 0.02);
        }
        assert_eq!(camera.aiming, 1.0);
        // The point looked at is half a metre to the right (+x, seen from +z), and the
        // camera two metres from it, still on the +z side: aiming did not swing it.
        let pivot = Vec3::new(0.5, camera.look_height, 0.0);
        let away = eye.translation - pivot;
        assert!((away.length() - 2.0).abs() < 1e-2, "{}", eye.translation);
        assert!(away.x.abs() < 1e-2 && away.z > 1.5, "{}", eye.translation);
        let to_pivot = (pivot - eye.translation).normalize();
        assert!((eye.rotation * Vec3::NEG_Z).dot(to_pivot) > 0.9999);
        camera.aim = 0.0;
        for _ in 0..300 {
            camera.step(&mut eye, target, 0.0, None, 0.02);
        }
        assert_eq!(camera.aiming, 0.0);
        // Back where it was, but for a hair of turn (a free camera takes its side from
        // where it is, and it was still coming back from the shoulder).
        assert!(
            (eye.translation - Vec3::new(0.0, 3.5, 7.0)).length() < 0.05
                && (eye.translation.with_y(0.0).length() - 7.0).abs() < 1e-3,
            "{}",
            eye.translation
        );
    }

    /// Two walls meeting in a corner behind the camera's place: x = 1 and z = 3.
    fn corner() -> Collision {
        let mut triangles = wall_triangles();
        let side = |z: f32, y: f32| Vec3::new(1.0, y, z);
        triangles.push([side(-10.0, 0.0), side(10.0, 0.0), side(10.0, 5.0)]);
        triangles.push([side(-10.0, 0.0), side(10.0, 5.0), side(-10.0, 5.0)]);
        Collision::from_triangles(triangles)
    }

    fn wall_triangles() -> Vec<[Vec3; 3]> {
        let corner = |x: f32, y: f32| Vec3::new(x, y, 3.0);
        vec![
            [corner(-10.0, 0.0), corner(10.0, 0.0), corner(10.0, 5.0)],
            [corner(-10.0, 0.0), corner(10.0, 5.0), corner(-10.0, 5.0)],
        ]
    }

    #[test]
    fn a_ball_keeps_the_camera_off_the_walls_in_a_corner() {
        let walls = corner();
        let radius = 0.3;
        // The target stands in the corner's inside, the camera wants to be past both.
        let target = (Vec3::new(0.2, 0.0, 2.0), Quat::IDENTITY);
        for ball in [false, true] {
            let mut camera = follow().swing(Swing::Fixed);
            camera.yaw = 0.6;
            if ball {
                camera = camera.ball(radius);
            }
            let mut eye = Transform::from_xyz(0.2, 3.5, 2.0);
            let mut too_near = 0;
            for _ in 0..50 {
                camera.step(&mut eye, target, 0.0, Some(&walls), 0.02);
                too_near += walls.overlap_ball(eye.translation, radius - 0.01) as u32;
            }
            // A line lets the camera's near edge into the wall; the ball does not.
            assert_eq!(too_near == 0, ball, "ball {ball}: {}", eye.translation);
        }
    }

    #[test]
    fn a_spring_eases_without_going_past() {
        let mut camera = follow().swing(Swing::Fixed).spring();
        let mut eye = Transform::from_xyz(20.0, 3.5, 7.0);
        let target = (Vec3::ZERO, Quat::IDENTITY);
        let wanted = Vec3::new(0.0, 3.5, 7.0);
        let mut gap = f32::MAX;
        for _ in 0..300 {
            camera.step(&mut eye, target, 0.0, None, 0.02);
            let now = eye.translation.x - wanted.x;
            assert!(now >= -1e-4 && now <= gap + 1e-4, "{now}");
            gap = now;
        }
        assert!(
            (eye.translation - wanted).length() < 1e-2,
            "{}",
            eye.translation
        );
        // Through a wall: in at once, and out again gently.
        let walls = wall();
        let mut eye = Transform::from_translation(wanted);
        camera.step(&mut eye, target, 0.0, Some(&walls), 0.02);
        assert!(eye.translation.z < 3.0 && camera.velocity == Vec3::ZERO);
        camera.step(&mut eye, target, 0.0, None, 0.02);
        assert!(eye.translation.z < 3.5, "{}", eye.translation);
    }

    #[test]
    fn a_rail_camera_stays_on_its_rail() {
        let rail = [
            Vec3::new(-10.0, 4.0, 8.0),
            Vec3::new(0.0, 4.0, 8.0),
            Vec3::new(0.0, 4.0, -8.0),
        ];
        let camera = RailCamera::new(Entity::PLACEHOLDER, &rail);
        assert_eq!(camera.points(), &rail);
        // Beside the first stretch, past its end, beside the second, past the last point.
        assert_eq!(
            camera.nearest(Vec3::new(-4.0, 0.0, 9.0)),
            Vec3::new(-4.0, 4.0, 8.0)
        );
        assert_eq!(camera.nearest(Vec3::new(-30.0, 0.0, 8.0)), rail[0]);
        assert_eq!(
            camera.nearest(Vec3::new(3.0, 0.0, 1.0)),
            Vec3::new(0.0, 4.0, 1.0)
        );
        assert_eq!(camera.nearest(Vec3::new(0.0, 0.0, -20.0)), rail[2]);
        // More points than fit: the first eight.
        let long = RailCamera::new(Entity::PLACEHOLDER, &[Vec3::X; 12]);
        assert_eq!(long.points().len(), RailCamera::POINTS);
        // None at all: wherever the target is.
        let none = RailCamera::new(Entity::PLACEHOLDER, &[]);
        assert_eq!(none.nearest(Vec3::X), Vec3::X);
    }

    #[test]
    fn first_person_turns_and_stops_at_its_limits() {
        let mut look = FirstPerson::new(Port::ONE);
        assert!((look.rotation() * Vec3::NEG_Z - Vec3::NEG_Z).length() < 1e-4);
        assert!((look.forward() - Vec3::NEG_Z).length() < 1e-4);
        assert!((look.right() - Vec3::X).length() < 1e-4);
        // A quarter turn to the right.
        look.turn(Vec2::X, core::f32::consts::FRAC_PI_2 / look.turn_speed);
        assert!((look.rotation() * Vec3::NEG_Z - Vec3::X).length() < 1e-4);
        assert!((look.forward() - Vec3::X).length() < 1e-4);
        assert!((look.right() - Vec3::Z).length() < 1e-4);
        // Up for a long time: no further than the limit.
        look.turn(Vec2::Y, 10.0);
        assert_eq!(look.pitch, look.pitch_limit);
        assert!((look.rotation() * Vec3::NEG_Z).y > 0.9);
        look.invert = true;
        look.turn(Vec2::Y, 20.0);
        assert_eq!(look.pitch, -look.pitch_limit);
    }

    #[test]
    fn a_shake_fades_away_and_stays_in_bounds() {
        let mut shake = CameraShake::default();
        assert_eq!(shake.now(), (Vec3::ZERO, Quat::IDENTITY));
        shake.add(0.7);
        shake.add(0.7);
        assert_eq!(shake.trauma, 1.0);
        let (mut frames, mut moved_at_all, mut last) = (0, false, 1.0);
        while shake.shaking() {
            let (moved, turned) = shake.now();
            let strength = shake.trauma * shake.trauma;
            assert!(moved.x.abs() <= shake.offset * strength + 1e-6);
            assert!(moved.y.abs() <= shake.offset * strength + 1e-6);
            assert!(turned.angle_between(Quat::IDENTITY) <= shake.turn * strength * 1.8);
            moved_at_all |= moved.length() > 0.01;
            shake.tick(0.02);
            assert!(shake.trauma < last);
            last = shake.trauma;
            frames += 1;
        }
        // 1.0 of trauma at 0.8 a second: 1.25 s, which is 62.5 frames of a fiftieth.
        assert!((62..=64).contains(&frames), "{frames}");
        assert!(moved_at_all);
        assert_eq!(shake.now(), (Vec3::ZERO, Quat::IDENTITY));
    }

    #[test]
    fn a_shake_is_the_same_every_time_and_leaves_the_camera_alone() {
        let run = || {
            let mut shake = CameraShake::default();
            shake.add(0.8);
            let eye = Transform::from_xyz(1.0, 2.0, 3.0);
            let mut places = vec![];
            for _ in 0..20 {
                places.push(shake.apply(eye).translation);
                shake.tick(0.02);
            }
            (places, eye)
        };
        let (first, eye) = run();
        assert_eq!(first, run().0);
        assert_eq!(eye, Transform::from_xyz(1.0, 2.0, 3.0));
        assert!(
            first
                .iter()
                .any(|at| (*at - eye.translation).length() > 0.02)
        );
        // The wobble is smooth: no jump from one frame to the next.
        for pair in first.windows(2) {
            assert!((pair[0] - pair[1]).length() < 0.15);
        }
    }

    #[test]
    fn a_blend_starts_at_one_camera_and_ends_at_the_other() {
        let from = (
            Camera3d::default(),
            Transform::from_xyz(0.0, 2.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        );
        let to = (
            Camera3d {
                fov_degrees: 30.0,
                near: 2.0,
                far: 50.0,
            },
            Transform::from_xyz(8.0, 6.0, 0.0).looking_at(Vec3::ZERO, Vec3::Y),
        );
        let same = |a: (Camera3d, Transform), b: (Camera3d, Transform)| {
            (a.1.translation - b.1.translation).length() < 1e-5
                && a.1.rotation.angle_between(b.1.rotation) < 1e-3
                && (a.0.fov_degrees - b.0.fov_degrees).abs() < 1e-4
                && (a.0.near - b.0.near).abs() < 1e-5
                && (a.0.far - b.0.far).abs() < 1e-4
        };
        assert!(same(mix(from, to, 0.0), from));
        assert!(same(mix(from, to, 1.0), to));
        let half = mix(from, to, 0.5);
        assert_eq!(half.0.fov_degrees, 45.0);
        assert!((half.1.translation - Vec3::new(4.0, 4.0, 5.0)).length() < 1e-5);

        // Over one second at 50 frames a second: the first frame is the start, the
        // fiftieth is not yet the end, and after that the blend is over.
        let mut blending = Blending {
            from: None,
            start: from,
            elapsed: 0.0,
            blend: CameraBlend::new(1.0).ease(Ease::Linear),
        };
        let first = blending.step(from, to, 0.02).unwrap();
        assert!(same(first, from));
        let mut shown = 1;
        let mut last = first;
        while let Some(now) = blending.step(from, to, 0.02) {
            assert!(now.1.translation.x > last.1.translation.x);
            last = now;
            shown += 1;
        }
        assert!((49..=51).contains(&shown), "{shown}");
        assert!((last.1.translation - to.1.translation).length() < 0.5);
    }

    #[test]
    fn a_follow_camera_names_its_target() {
        use crate::properties::place_for_test;
        use crate::{Properties, Value};
        use alloc::string::String;
        let mut world = World::new();
        world.insert_resource(jobs::Jobs::default());
        let (camera, player) = (world.spawn_empty().id(), world.spawn_empty().id());
        let all = Properties(alloc::vec![
            (
                String::from("FollowCamera"),
                Value::Text(String::from("Player"))
            ),
            (String::from("CameraDistance"), Value::Number(9.0)),
        ]);
        place_for_test::<FollowCamera>(
            &mut world,
            camera,
            "FollowCamera",
            &all,
            &[("Player", player)],
        );
        let follow = world.get::<FollowCamera>(camera).unwrap();
        let usual = FollowCamera::new(player);
        assert_eq!(follow.target, player);
        assert_eq!((follow.distance, follow.height), (9.0, usual.height));
        let other = world.spawn_empty().id();
        place_for_test::<FollowCamera>(&mut world, other, "FollowCamera", &all, &[]);
        assert!(world.get::<FollowCamera>(other).is_none());
    }
}
