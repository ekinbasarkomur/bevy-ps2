//! What touches what: rays against a level, shapes against each other, triggers, and
//! a character that walks on a level. Not a physics engine: nothing here pushes
//! bodies about, stacks them or joins them.
//!
//! - [`Collision::ray`] and [`Collision::segment`]: what a line hits first in a level
//!   (line of sight, a shot, a camera that must stay out of walls).
//! - [`Collider`]: a ball or a box on an entity. Once a frame every pair that overlaps
//!   and whose layers ask for it is listed in [`Overlaps`], and [`OverlapStarted`] and
//!   [`OverlapEnded`] say when a pair begins and stops touching. A collider marked as
//!   a trigger is a volume to walk into; Blender makes one with a `Trigger` property.
//! - [`Character`]: walking with walls, steps, slopes, gravity and jumping.
//!
//! `docs/collision.md` is the guide.
use crate::scene::Collision;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::message::{Message, MessageWriter};
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec3;
use bevy_transform::components::GlobalTransform;
use ps2_rt::float::sqrt;

/// Where a ray or a segment first meets a level's [`Collision`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// Metres from the start of the line.
    pub distance: f32,
    /// Where the line meets the surface, in the world.
    pub point: Vec3,
    /// The direction the surface faces there, length 1, on the side the line came from.
    pub normal: Vec3,
}

impl Collision {
    /// The first surface a ray meets: from `from` along `direction` (of any length
    /// but zero), no further than `reach` metres. Surfaces count from both sides.
    pub fn ray(&self, from: Vec3, direction: Vec3, reach: f32) -> Option<Hit> {
        let length = sqrt(direction.length_squared());
        if length <= 0.0 || reach <= 0.0 {
            return None;
        }
        // A reach without end would make the far point overflow.
        self.segment(from, from + direction * (reach.min(1.0e6) / length))
    }

    /// The first surface the straight line from `from` to `to` meets, if there is one:
    /// `None` means the two points see each other. Surfaces count from both sides.
    ///
    /// Only the lookup cells the line passes over are searched, so a short line costs
    /// little however large the level is.
    pub fn segment(&self, from: Vec3, to: Vec3) -> Option<Hit> {
        let along = to - from;
        let (part, normal) = self.cast(from, along)?;
        let normal = if normal.dot(along) > 0.0 {
            -normal
        } else {
            normal
        };
        Some(Hit {
            distance: part * sqrt(along.length_squared()),
            point: from + along * part,
            normal: normal / sqrt(normal.length_squared()),
        })
    }

    /// How far along `along` (0..=1) the line from `from` first meets a triangle, and
    /// that triangle's direction (not of length 1).
    #[optimize(speed)]
    pub(crate) fn cast(&self, from: Vec3, along: Vec3) -> Option<(f32, Vec3)> {
        if let Some(pieces) = &self.pieces {
            return pieces.cast(from, along);
        }
        if self.triangles.is_empty() {
            return None;
        }
        // Seen from above, in cells: where the line starts and how far it goes.
        let at = [
            (from.x - self.origin.x) / self.cell,
            (from.z - self.origin.y) / self.cell,
        ];
        let go = [along.x / self.cell, along.z / self.cell];
        let size = [self.size.0 as i32, self.size.1 as i32];
        // The part of the line that is over the grid.
        let (mut enter, mut leave) = (0.0f32, 1.0f32);
        for axis in 0..2 {
            // (The cells grow so a level fits in 64 a side; a full row is still taken as
            // open-ended, a guard for a corner rounded just past the last cell.)
            let width = if size[axis] == 64 {
                f32::MAX
            } else {
                size[axis] as f32
            };
            if go[axis] == 0.0 {
                if at[axis] < 0.0 || at[axis] > width {
                    return None;
                }
            } else {
                let (a, b) = (-at[axis] / go[axis], (width - at[axis]) / go[axis]);
                enter = enter.max(a.min(b));
                leave = leave.min(a.max(b));
            }
        }
        if enter > leave {
            return None;
        }
        // Walk from cell to cell: `next` is how far along the line the next cell edge
        // is on each axis, `pace` how far apart such edges are.
        let (mut cell, mut step) = ([0i32; 2], [0i32; 2]);
        let (mut next, mut pace) = ([f32::MAX; 2], [f32::MAX; 2]);
        for axis in 0..2 {
            let last = if size[axis] == 64 {
                i32::MAX - 1
            } else {
                size[axis] - 1
            };
            cell[axis] = ((at[axis] + go[axis] * enter) as i32).clamp(0, last);
            if go[axis] > 0.0 {
                step[axis] = 1;
                next[axis] = ((cell[axis] + 1) as f32 - at[axis]) / go[axis];
                pace[axis] = 1.0 / go[axis];
            } else if go[axis] < 0.0 {
                step[axis] = -1;
                next[axis] = (cell[axis] as f32 - at[axis]) / go[axis];
                pace[axis] = -1.0 / go[axis];
            }
        }
        let mut best: Option<(f32, Vec3)> = None;
        let mut searched = usize::MAX;
        let (mut looked, mut found) = (0u32, 0u32);
        loop {
            let index =
                cell[1].min(size[1] - 1) as usize * self.size.0 + cell[0].min(size[0] - 1) as usize;
            if index != searched {
                searched = index;
                looked += 1;
                found += self.cells[index].len() as u32;
                for &number in &self.cells[index] {
                    let found = meets(&self.triangles[number as usize], from, along);
                    if let Some((part, normal)) = found
                        && best.is_none_or(|(known, _)| part < known)
                    {
                        best = Some((part, normal));
                    }
                }
            }
            let axis = if next[0] < next[1] { 0 } else { 1 };
            // Nothing in a later cell can be nearer than a hit before this cell's end.
            if next[axis] > leave || best.is_some_and(|(part, _)| part <= next[axis]) {
                break;
            }
            cell[axis] += step[axis];
            if cell[axis] < 0 || (cell[axis] >= size[axis] && size[axis] < 64) {
                break;
            }
            next[axis] += pace[axis];
        }
        crate::sweep::count(1, looked, found);
        best
    }
}

/// Where the line from `from` to `from + along` crosses a triangle: how far along
/// (0..=1) and the triangle's direction. From either side.
#[optimize(speed)]
fn meets(triangle: &[Vec3; 3], from: Vec3, along: Vec3) -> Option<(f32, Vec3)> {
    let [a, b, c] = *triangle;
    let (ab, ac) = (b - a, c - a);
    let normal = ab.cross(ac);
    let facing = -along.dot(normal);
    // A line along the surface (or a triangle with no area) does not cross it.
    if facing * facing <= 1e-12 * along.length_squared() * normal.length_squared() {
        return None;
    }
    let start = from - a;
    let part = start.dot(normal) / facing;
    if !(0.0..=1.0).contains(&part) {
        return None;
    }
    // Inside the triangle? A hair of slack, so that a line aimed at the seam between
    // two triangles does not slip through.
    let u = start.dot(along.cross(ac)) / facing;
    let v = along.dot(start.cross(ab)) / facing;
    (u >= -1e-5 && v >= -1e-5 && u + v <= 1.0 + 1e-5).then_some((part, normal))
}

/// The shape of a [`Collider`], before the entity's scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A ball.
    Sphere {
        /// Its radius, in metres, before the entity's scale.
        radius: f32,
    },
    /// A box whose sides lie along the world's axes; `half` is half its size.
    Cuboid {
        /// Half its width, height and depth, in metres, before the entity's scale.
        half: Vec3,
    },
}

/// A shape on an entity, for asking what touches what. The entity needs a `Transform`.
///
/// The shape sits at the entity's place plus `offset` and grows with the entity's
/// scale. A box stays in line with the world's axes: on a turned entity it is the box
/// around the turned one.
///
/// Two colliders are a pair when either one's `mask` has a bit of the other's
/// `layers`, and they are not both triggers. Both are 1 unless set: everything
/// notices everything.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct Collider {
    /// What it looks like: a ball or a box.
    pub shape: Shape,
    /// The shape's middle, from the entity's own place, in the entity's own space.
    pub offset: Vec3,
    /// What this is: one bit per kind of thing, the game decides which.
    pub layers: u16,
    /// What this notices: the layers whose colliders it makes pairs with.
    pub mask: u16,
    /// A volume to be in, not a thing: two triggers never make a pair, and in the
    /// messages about a pair with one trigger the trigger is `a`.
    pub trigger: bool,
}

impl Collider {
    /// A ball of `radius` metres.
    pub const fn sphere(radius: f32) -> Collider {
        Collider::new(Shape::Sphere { radius })
    }

    /// A box reaching `half` metres each way from its middle.
    pub const fn cuboid(half: Vec3) -> Collider {
        Collider::new(Shape::Cuboid { half })
    }

    const fn new(shape: Shape) -> Collider {
        Collider {
            shape,
            offset: Vec3::ZERO,
            layers: 1,
            mask: 1,
            trigger: false,
        }
    }

    /// The same with its middle moved from the entity's place.
    pub const fn with_offset(mut self, offset: Vec3) -> Collider {
        self.offset = offset;
        self
    }

    /// The same with what it is (`layers`) and what it notices (`mask`).
    pub const fn with_layers(mut self, layers: u16, mask: u16) -> Collider {
        self.layers = layers;
        self.mask = mask;
        self
    }

    /// The same as a trigger.
    pub const fn as_trigger(mut self) -> Collider {
        self.trigger = true;
        self
    }

    /// Where the shape is this frame, as the overlap pass sees it: the corners of the
    /// box around it and, for a ball, its radius (the ball's middle is the box's).
    #[cfg(any(feature = "debug", test))]
    pub(crate) fn extent(&self, at: &GlobalTransform) -> (Vec3, Vec3, Option<f32>) {
        let solid = Solid::new(Entity::PLACEHOLDER, self, at);
        (
            solid.low,
            solid.high,
            (solid.radius >= 0.0).then_some(solid.radius),
        )
    }

    /// Whether this collider at `at` and `other` at `other_at` overlap right now.
    /// Layers are not looked at. For a question outside the once-a-frame pass: would
    /// this fit there?
    pub fn touches(
        &self,
        at: &GlobalTransform,
        other: &Collider,
        other_at: &GlobalTransform,
    ) -> bool {
        touch(
            &Solid::new(Entity::PLACEHOLDER, self, at),
            &Solid::new(Entity::PLACEHOLDER, other, other_at),
        )
    }
}

/// A collider where it is this frame.
#[derive(Clone, Copy)]
pub(crate) struct Solid {
    pub(crate) entity: Entity,
    /// The box around it.
    pub(crate) low: Vec3,
    pub(crate) high: Vec3,
    pub(crate) centre: Vec3,
    /// For a ball; negative for a box.
    pub(crate) radius: f32,
    pub(crate) layers: u16,
    pub(crate) mask: u16,
    pub(crate) trigger: bool,
}

impl Solid {
    fn new(entity: Entity, collider: &Collider, at: &GlobalTransform) -> Solid {
        let centre = at.transform_point(collider.offset);
        let axes = at.affine().matrix3;
        let (x, y, z) = (
            Vec3::from(axes.x_axis),
            Vec3::from(axes.y_axis),
            Vec3::from(axes.z_axis),
        );
        let (half, radius) = match collider.shape {
            Shape::Sphere { radius } => {
                // A ball stays a ball: it grows with the largest of the three scales.
                let scale = x
                    .length_squared()
                    .max(y.length_squared())
                    .max(z.length_squared());
                let radius = radius * sqrt(scale);
                (Vec3::splat(radius), radius)
            }
            // The box around the scaled, turned box.
            Shape::Cuboid { half } => {
                (x.abs() * half.x + y.abs() * half.y + z.abs() * half.z, -1.0)
            }
        };
        Solid {
            entity,
            low: centre - half,
            high: centre + half,
            centre,
            radius,
            layers: collider.layers,
            mask: collider.mask,
            trigger: collider.trigger,
        }
    }
}

/// Whether two shapes overlap (touching counts).
#[optimize(speed)]
fn touch(a: &Solid, b: &Solid) -> bool {
    if a.low.cmpgt(b.high).any() || b.low.cmpgt(a.high).any() {
        return false;
    }
    // The nearest point of a box to a ball's middle is within the ball?
    let ball_in_box = |ball: &Solid, block: &Solid| {
        let nearest = ball.centre.clamp(block.low, block.high);
        nearest.distance_squared(ball.centre) <= ball.radius * ball.radius
    };
    match (a.radius >= 0.0, b.radius >= 0.0) {
        (true, true) => {
            let reach = a.radius + b.radius;
            a.centre.distance_squared(b.centre) <= reach * reach
        }
        (true, false) => ball_in_box(a, b),
        (false, true) => ball_in_box(b, a),
        // Two boxes overlap when the boxes around them do.
        (false, false) => true,
    }
}

/// Two colliders have begun to overlap. Written after the frame's `Update`, once
/// transforms have settled: a system in `Update` reads it the frame after.
///
/// If one of the two is a trigger it is `a`; otherwise the order is of no meaning.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlapStarted {
    /// One of the two entities; the trigger, if one of them is a trigger.
    pub a: Entity,
    /// The other entity.
    pub b: Entity,
}

/// Two colliders overlap no longer; also when one of them (or its `Collider`) is gone,
/// so an entity named here may not exist any more. See [`OverlapStarted`].
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlapEnded {
    /// One of the two entities; the trigger, if one of them is a trigger.
    pub a: Entity,
    /// The other entity.
    pub b: Entity,
}

/// Every pair of [`Collider`]s that overlapped at the end of the last frame.
///
/// ```ignore
/// fn pick_up(overlaps: Res<Overlaps>, players: Query<Entity, With<Player>>,
///            coins: Query<(), With<Coin>>, mut commands: Commands) {
///     let Ok(player) = players.single() else { return };
///     for other in overlaps.touching(player) {
///         if coins.contains(other) {
///             commands.entity(other).despawn();
///         }
///     }
/// }
/// ```
///
/// The list holds [`Overlaps::capacity`] pairs (256 unless changed) and is never
/// grown during play. When more pairs overlap than fit, the rest are left out for
/// that frame (which ones is not defined) and [`Overlaps::dropped`] says how many: use
/// layers so that fewer things make pairs, or set a larger capacity at startup.
#[derive(Resource)]
pub struct Overlaps {
    /// This frame's pairs, sorted.
    pairs: Vec<(Entity, Entity)>,
    /// Last frame's.
    before: Vec<(Entity, Entity)>,
    /// Every collider where it is this frame, sorted by the low x of the box around
    /// it; kept between frames so nothing is allocated while the number of colliders
    /// stays the same. The hit queries (`hits.rs`) read it.
    pub(crate) solids: Vec<Solid>,
    capacity: usize,
    dropped: usize,
}

impl Default for Overlaps {
    fn default() -> Overlaps {
        // Nothing is allocated until the first collider exists.
        Overlaps {
            pairs: Vec::new(),
            before: Vec::new(),
            solids: Vec::new(),
            capacity: 256,
            dropped: 0,
        }
    }
}

impl Overlaps {
    /// The pairs that overlap, each once. With one trigger in a pair it comes first.
    pub fn pairs(&self) -> &[(Entity, Entity)] {
        &self.pairs
    }

    /// Everything that overlaps `entity`'s collider.
    pub fn touching(&self, entity: Entity) -> impl Iterator<Item = Entity> + '_ {
        self.pairs.iter().filter_map(move |&(a, b)| {
            if a == entity {
                Some(b)
            } else if b == entity {
                Some(a)
            } else {
                None
            }
        })
    }

    /// Whether these two overlap.
    pub fn touch(&self, a: Entity, b: Entity) -> bool {
        self.pairs.binary_search(&(a, b)).is_ok() || self.pairs.binary_search(&(b, a)).is_ok()
    }

    /// How many pairs the list holds.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Changes how many pairs the list holds (16 bytes a pair, twice). Call it at
    /// startup: the memory is taken at the next frame's end.
    pub fn set_capacity(&mut self, pairs: usize) {
        self.capacity = pairs;
    }

    /// How many overlapping pairs did not fit in the list last frame.
    pub fn dropped(&self) -> usize {
        self.dropped
    }
}

/// The first collider of a game puts [`overlaps`] on the plugin's list of late jobs
/// (see [`crate::jobs`]): once every collider has its place in the world. A game
/// without colliders has none of that code.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<Collider>(&mut world, |world, state, _| {
        crate::jobs::with::<Overlapping>(world, state, overlaps);
    });
}

/// What [`overlaps`] reads and changes.
type Overlapping<'w, 's> = (
    ResMut<'w, Overlaps>,
    Query<'w, 's, (Entity, &'static Collider, &'static GlobalTransform)>,
    MessageWriter<'w, OverlapStarted>,
    MessageWriter<'w, OverlapEnded>,
);

/// Finds this frame's overlapping pairs and says which began and which ended.
#[optimize(speed)]
pub(crate) fn overlaps((mut state, colliders, mut started, mut ended): Overlapping) {
    // A game without colliders pays for this line only.
    if colliders.is_empty() && state.pairs.is_empty() {
        // The last collider may have gone while it touched nothing: forget where it was.
        state.solids.clear();
        return;
    }
    let state = &mut *state;
    core::mem::swap(&mut state.pairs, &mut state.before);
    state.pairs.clear();
    state.solids.clear();
    state.dropped = 0;
    // Takes memory the first time (and after `set_capacity`), then never again.
    let capacity = state.capacity;
    if state.pairs.capacity() < capacity {
        state.pairs.reserve_exact(capacity);
    }
    for (entity, collider, at) in &colliders {
        state.solids.push(Solid::new(entity, collider, at));
    }
    // Sorted from left to right, each collider is only compared with those that begin
    // before it ends: far fewer than every pair, unless they all stand in one line
    // from front to back.
    state
        .solids
        .sort_unstable_by(|a, b| a.low.x.total_cmp(&b.low.x));
    for (number, a) in state.solids.iter().enumerate() {
        for b in &state.solids[number + 1..] {
            if b.low.x > a.high.x {
                break;
            }
            let wanted =
                (a.layers & b.mask != 0 || b.layers & a.mask != 0) && !(a.trigger && b.trigger);
            if !wanted || !touch(a, b) {
                continue;
            }
            if state.pairs.len() >= capacity {
                state.dropped += 1;
                continue;
            }
            // A trigger first; otherwise always the same one of the two first.
            let first = if a.trigger != b.trigger {
                a.trigger
            } else {
                a.entity < b.entity
            };
            state.pairs.push(if first {
                (a.entity, b.entity)
            } else {
                (b.entity, a.entity)
            });
        }
    }
    state.pairs.sort_unstable();
    // Both lists are sorted: walk them side by side to find what is new and what is gone.
    let (now, before) = (&state.pairs, &state.before);
    let (mut i, mut j) = (0, 0);
    while i < now.len() || j < before.len() {
        match (now.get(i), before.get(j)) {
            (Some(new), Some(old)) if new == old => (i, j) = (i + 1, j + 1),
            (Some(&(a, b)), old) if old.is_none_or(|old| (a, b) < *old) => {
                started.write(OverlapStarted { a, b });
                i += 1;
            }
            (_, Some(&(a, b))) => {
                ended.write(OverlapEnded { a, b });
                j += 1;
            }
            (_, None) => break,
        }
    }
}

/// A character that walks on a level's [`Collision`]: walls stop it and let it slide
/// along, steps and slopes carry it, gravity pulls it, and it can jump.
///
/// It is a ball of `radius` held `waist` metres above the feet (for walls), a point at
/// the feet (for floors) and a point `height` above them (for ceilings). The entity's
/// `Transform` is where the feet are. Each frame the game says where it wants to go:
///
/// ```ignore
/// fn walk(time: Res<Time>, scenes: Res<Scenes>, level: Res<Level>,
///         mut players: Query<(&mut Transform, &mut Character)>) {
///     let (Ok((mut at, mut character)), Some(collision)) =
///         (players.single_mut(), scenes.collision(level.0)) else { return };
///     let velocity = Vec3::new(stick.x, 0.0, -stick.y) * 4.0; // metres a second
///     at.translation =
///         character.walk(collision, at.translation, velocity, jump_pressed, time.delta_secs());
/// }
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Character {
    /// Half the character's width, in metres.
    pub radius: f32,
    /// How far above the feet the middle of that ball is. Only the ball feels walls:
    /// one lower than `waist - radius` is not felt (keep `step` at least that high, or
    /// the character walks into a ledge it cannot climb), nor is one above
    /// `waist + radius`.
    pub waist: f32,
    /// How tall the character is: a ceiling this far above the feet stops a jump.
    pub height: f32,
    /// A ledge this far above the feet is stepped onto, and one this far below is
    /// walked down without leaving the ground.
    pub step: f32,
    /// The steepest slope that is floor, in degrees from level; anything steeper is a
    /// wall. 60 unless set, which is what [`Collision::ground`] uses.
    pub max_slope: f32,
    /// Metres a second lost each second.
    pub gravity: f32,
    /// Metres a second upwards when a jump starts.
    pub jump: f32,
    /// Metres a second upwards right now. Set it to throw the character up or to stop a fall.
    pub rising: f32,
    /// Whether the feet were on a floor after the last [`Character::walk`].
    pub grounded: bool,
    /// How it feels the level: [`CharacterShape::Ball`] (the first way, and the default)
    /// or [`CharacterShape::Capsule`].
    pub shape: CharacterShape,
    /// The ledge guard. `None` (the default): the character walks off any ledge.
    /// `Some(metres)`: a step that would drop the feet more than that, or over nothing,
    /// is refused; the part of the move that goes along the edge is kept, so the
    /// character slides along it instead of sticking. Jumping is not limited, nor is
    /// a character already in the air.
    pub max_drop: Option<f32>,
    /// Crouched: `crouch_height` is then how tall it is. Set it with
    /// [`Character::crouch`], which stands up only where there is room.
    pub crouching: bool,
    /// How tall the character is while crouching. 1.0 unless set.
    pub crouch_height: f32,
    /// Whether the ledge guard held the character back in the last walk.
    pub held_at_ledge: bool,
}

/// How a [`Character`] feels the level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CharacterShape {
    /// A ball at the waist pushed out of walls, a point at the feet for floors and one at
    /// the top of the head for ceilings. The first way, and the cheapest; a wall lower
    /// than the ball or a beam above it is not felt while walking.
    #[default]
    Ball,
    /// An upright capsule from the feet to the top of the head, moved by sweeps
    /// ([`Collision::sweep_capsule`]) in three stages: up by `step`, forward with
    /// sliding along what it touches (up to four passes), then down to the floor. It
    /// feels a low wall and a beam at head height, and never passes through a thin wall.
    /// Its round bottom rests on the edge of a ledge until its middle is well past it.
    Capsule,
}

/// How level the steepest surface is that can be under a character's feet at all (about
/// 89°), as [`Collision::surface_raw`] wants it. Steeper is a wall for the ball only.
const STEEP: f32 = 1.0e-4;

/// A capsule's move stops this far short of what it touches, so that the next sweep
/// starts outside it.
const SKIN: f32 = 0.002;

impl Default for Character {
    fn default() -> Character {
        Character {
            radius: 0.35,
            waist: 0.65,
            height: 1.7,
            step: 0.3,
            max_slope: 60.0,
            gravity: 20.0,
            jump: 7.5,
            rising: 0.0,
            grounded: false,
            shape: CharacterShape::Ball,
            max_drop: None,
            crouching: false,
            crouch_height: 1.0,
            held_at_ledge: false,
        }
    }
}

impl Character {
    /// How tall the character is now: `crouch_height` while crouching, else `height`.
    pub fn current_height(&self) -> f32 {
        if self.crouching {
            self.crouch_height
        } else {
            self.height
        }
    }

    /// Crouches (`down` true), or stands up (`down` false) if there is room above the
    /// feet for the whole `height`; under a low roof it stays crouched. Returns whether
    /// it is crouching now.
    pub fn crouch(&mut self, collision: &Collision, feet: Vec3, down: bool) -> bool {
        if down {
            self.crouching = true;
        } else if self.crouching && self.room_to_stand(collision, feet) {
            self.crouching = false;
        }
        self.crouching
    }

    /// Whether a character standing at `feet` would fit at its full `height`: nothing
    /// overlaps a capsule a little narrower than it, from above its steps to the top of
    /// its head ([`Collision::overlap_capsule`]).
    pub fn room_to_stand(&self, collision: &Collision, feet: Vec3) -> bool {
        // A little narrower, so that a wall it leans on does not count.
        let radius = self.radius * 0.9;
        let low = (self.crouch_height * 0.5).max(radius + self.step);
        let high = (self.height - radius).max(low);
        let middle = feet + Vec3::Y * ((low + high) * 0.5);
        !collision.overlap_capsule(middle, radius, (high - low) * 0.5)
    }

    /// Moves the character for one frame and returns where its feet end up.
    ///
    /// `feet` is where they are, `velocity` where the game wants to go in metres a
    /// second (only x and z are used: up and down belong to gravity and `jump`),
    /// `jump` starts a jump if the character is on the ground, and `seconds` is the
    /// frame's length (`time.delta_secs()`; more than a twentieth of a second counts
    /// as a twentieth, so a long frame does not drop the character through a floor).
    ///
    /// Over a hole the character falls for ever: the game decides what a fall means
    /// (or sets `max_drop`, and it does not walk off).
    ///
    /// A jump while crouching stands the character up first if there is room, and is
    /// not made if there is not.
    pub fn walk(
        &mut self,
        collision: &Collision,
        feet: Vec3,
        velocity: Vec3,
        jump: bool,
        seconds: f32,
    ) -> Vec3 {
        let mut jump = jump;
        if jump && self.crouching && self.grounded {
            if self.room_to_stand(collision, feet) {
                self.crouching = false;
            } else {
                jump = false;
            }
        }
        let Some(limit) = self.max_drop else {
            // Without a ledge guard: one move, as it always was.
            return self.walk_once(collision, feet, velocity, jump, seconds);
        };
        let before = *self;
        let to = self.walk_once(collision, feet, velocity, jump, seconds);
        self.held_at_ledge = false;
        if !before.grounded || jump || !too_deep(collision, feet, to, limit, self.step) {
            return to;
        }
        // Refused. Try the larger part of the move along one of the level's axes, then
        // the other: along an edge, one of them keeps to the ledge.
        let (along_x, along_z) = (
            velocity.with_y(0.0).with_z(0.0),
            velocity.with_y(0.0).with_x(0.0),
        );
        let parts = if velocity.x.abs() >= velocity.z.abs() {
            [along_x, along_z]
        } else {
            [along_z, along_x]
        };
        for part in parts {
            if part.length_squared() < 1e-4 {
                continue;
            }
            let mut tried = before;
            let there = tried.walk_once(collision, feet, part, false, seconds);
            if !too_deep(collision, feet, there, limit, tried.step) {
                *self = tried;
                self.held_at_ledge = true;
                return there;
            }
        }
        *self = before;
        self.held_at_ledge = true;
        feet
    }

    /// One move, by the character's [`CharacterShape`].
    fn walk_once(
        &mut self,
        collision: &Collision,
        feet: Vec3,
        velocity: Vec3,
        jump: bool,
        seconds: f32,
    ) -> Vec3 {
        match self.shape {
            CharacterShape::Ball => self.walk_ball(collision, feet, velocity, jump, seconds),
            CharacterShape::Capsule => self.walk_capsule(collision, feet, velocity, jump, seconds),
        }
    }

    /// The capsule's move: up by a step, forward and slide, down.
    fn walk_capsule(
        &mut self,
        collision: &Collision,
        feet: Vec3,
        velocity: Vec3,
        jump: bool,
        seconds: f32,
    ) -> Vec3 {
        let seconds = seconds.min(0.05);
        let level = ps2_rt::float::cos(self.max_slope.to_radians());
        let radius = self.radius.max(0.01);
        // The capsule: from the feet to the top of the head.
        let tall = self.current_height().max(2.0 * radius);
        let half = tall * 0.5 - radius;
        let mut centre = feet + Vec3::Y * (tall * 0.5);
        let stood = self.grounded && !jump;
        if jump && self.grounded {
            self.rising = self.jump;
        }
        self.rising -= self.gravity * seconds;
        let rise = self.rising * seconds;
        // 1. Up by a step, if on the ground (a ceiling stops it sooner).
        let low = centre;
        let mut lifted = if self.grounded && self.step > 0.0 {
            capsule_move(collision, &mut centre, Vec3::Y * self.step, radius, half);
            centre.y - low.y
        } else {
            0.0
        };
        // 2. Forward, sliding along what it touches.
        let stride = Vec3::new(velocity.x, 0.0, velocity.z) * seconds;
        let blocked = slide(collision, &mut centre, stride, radius, half, level);
        // Raised by the step, the top of the capsule can catch on what it would have
        // passed under (a beam, crouched): then the move without the step, if that goes
        // further.
        if blocked && lifted > 0.0 {
            let mut under = low;
            slide(collision, &mut under, stride, radius, half, level);
            let gone = |at: Vec3| (at - low).with_y(0.0).length_squared();
            if gone(under) > gone(centre) + 1e-8 {
                centre = under;
                lifted = 0.0;
            }
        }
        // What the capsule can stand on: a floor that is not too steep, or the edge of
        // one (the round bottom then touches the edge, and leans on it).
        let floor = level * level;
        let standable = |hit: &crate::SweepHit| {
            hit.normal.y >= level
                || (hit.normal.y >= 0.25
                    && collision
                        .surface_raw(hit.point + Vec3::Y * 0.01, 0.0, floor)
                        .is_some_and(|(height, _)| (hit.point.y - height).abs() < 0.02))
        };
        // 3. Down: back by what was gone up, by the fall, and by a step more if it was
        // standing (so that it walks down a slope or a kerb without a hop).
        self.grounded = false;
        let down = lifted - rise;
        if stood && down > 0.0 {
            let reach = down + self.step;
            if let Some(hit) =
                collision.sweep_capsule(centre, centre - Vec3::Y * reach, radius, half)
                && standable(&hit)
            {
                centre.y -= (hit.distance - SKIN).max(0.0);
                self.grounded = true;
                self.rising = 0.0;
                return centre - Vec3::Y * (tall * 0.5);
            }
        }
        // Not on a floor within reach: the move itself, sliding down what is too steep
        // to stand on; a floor met on the way is landed on, a ceiling ends a rise.
        let mut motion = Vec3::NEG_Y * down;
        for _ in 0..3 {
            let Some(hit) = capsule_move(collision, &mut centre, motion, radius, half) else {
                break;
            };
            if motion.y < 0.0 && standable(&hit) {
                self.grounded = true;
                self.rising = 0.0;
                break;
            }
            if hit.normal.y < 0.0 && motion.y > 0.0 {
                self.rising = 0.0;
                break;
            }
            let rest = motion * (1.0 - hit.time);
            motion = rest - hit.normal * rest.dot(hit.normal).min(0.0);
        }
        centre - Vec3::Y * (tall * 0.5)
    }

    /// The ball's move.
    fn walk_ball(
        &mut self,
        collision: &Collision,
        feet: Vec3,
        velocity: Vec3,
        jump: bool,
        seconds: f32,
    ) -> Vec3 {
        let seconds = seconds.min(0.05);
        // How level a surface must be to be floor, as `Collision` wants it.
        let level = ps2_rt::float::cos(self.max_slope.to_radians());
        let floor = level * level;
        let mut feet = feet;
        // Sideways, in pieces no longer than the ball's radius, so that a fast
        // character cannot pass through a wall in one frame.
        let stride = Vec3::new(velocity.x, 0.0, velocity.z) * seconds;
        let mut pieces = 1;
        while pieces < 4
            && stride.length_squared() > (pieces * pieces) as f32 * self.radius * self.radius
        {
            pieces += 1;
        }
        for _ in 0..pieces {
            feet += stride / pieces as f32;
            let waist = collision.push_out_of(feet + Vec3::Y * self.waist, self.radius, floor);
            (feet.x, feet.z) = (waist.x, waist.z);
        }
        // Up and down.
        let stood = self.grounded && !jump;
        if jump && self.grounded {
            self.rising = self.jump;
        }
        self.rising -= self.gravity * seconds;
        feet.y += self.rising * seconds;
        self.grounded = false;
        if self.rising > 0.0 {
            // Anything between the waist and the top of the head ends the rise.
            let height = self.current_height();
            let (waist, head) = (feet + Vec3::Y * self.waist, feet + Vec3::Y * height);
            if height > self.waist
                && let Some(hit) = collision.segment(waist, head)
            {
                feet.y = hit.point.y - height;
                self.rising = 0.0;
            }
        } else {
            // What is under the feet, however steep.
            let mut ground = collision.surface_raw(feet, self.step, STEEP);
            if let Some((height, normal)) = ground
                && normal.y * normal.y < floor * normal.length_squared()
            {
                // Too steep to stand on: a wall for the feet. They are moved sideways
                // out of it, which is also how a character that lands on such a slope
                // slides down it. Then: is there floor where they are now?
                if feet.y < height {
                    let out =
                        (height - feet.y) * normal.y / (normal.x * normal.x + normal.z * normal.z);
                    feet.x += normal.x * out;
                    feet.z += normal.z * out;
                }
                ground = collision.surface_raw(feet, self.step, floor);
            }
            // The floor counts if the feet have come down to it (one a small step above
            // them counts too: a kerb is climbed, not bumped), or if the character stood
            // a moment ago and the floor is a small step down: it walks down a slope or
            // off a kerb without a hop.
            if let Some((height, _)) = ground
                && (feet.y <= height || (stood && feet.y - height <= self.step))
            {
                feet.y = height;
                self.rising = 0.0;
                self.grounded = true;
            }
        }
        feet
    }
}

/// Moves a capsule along `motion` (on the level), sliding along what it touches, in up to
/// four sweeps: up a slope it can walk on (`level` is how level that is), along a wall.
/// Returns whether anything was touched.
fn slide(
    collision: &Collision,
    centre: &mut Vec3,
    motion: Vec3,
    radius: f32,
    half: f32,
    level: f32,
) -> bool {
    let mut motion = motion;
    let mut touched = false;
    for _ in 0..4 {
        let Some(hit) = capsule_move(collision, centre, motion, radius, half) else {
            break;
        };
        touched = true;
        let rest = motion * (1.0 - hit.time);
        let normal = if hit.normal.y >= level {
            hit.normal
        } else {
            hit.normal.with_y(0.0).normalize_or_zero()
        };
        motion = rest - normal * rest.dot(normal).min(0.0);
    }
    touched
}

/// For the ledge guard: whether feet moved from `from` to `to` would be over a drop
/// deeper than `limit`, or over nothing. The floor is looked for from a step above the
/// old feet, so a kerb ahead counts as floor.
fn too_deep(collision: &Collision, from: Vec3, to: Vec3, limit: f32, step: f32) -> bool {
    let probe = Vec3::new(to.x, from.y + step.max(0.0) + 0.01, to.z);
    collision
        .ground(probe, 0.0)
        .is_none_or(|floor| from.y - floor > limit)
}

/// Sweeps an upright capsule from `centre` by `motion` and moves it there, or to just
/// short of the first thing it touches, which is returned.
fn capsule_move(
    collision: &Collision,
    centre: &mut Vec3,
    motion: Vec3,
    radius: f32,
    half: f32,
) -> Option<crate::SweepHit> {
    let length_squared = motion.length_squared();
    if length_squared < 1e-12 {
        return None;
    }
    let Some(hit) = collision.sweep_capsule(*centre, *centre + motion, radius, half) else {
        *centre += motion;
        return None;
    };
    *centre += motion * ((hit.distance - SKIN).max(0.0) / sqrt(length_squared));
    Some(hit)
}

/// `app.property::<Character>("Character")`: a character of the usual sizes, changed by
/// the numbers beside the property: `Radius`, `Height`, `Step` and `Jump`. The property
/// is a switch: off (0, not ticked, `off`) makes nothing
/// ([`Value::is_on`](crate::Value::is_on)).
impl crate::FromProperty for Character {
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        let usual = Character::default();
        value.is_on().then_some(Character {
            radius: all.number("Radius").unwrap_or(usual.radius),
            height: all.number("Height").unwrap_or(usual.height),
            step: all.number("Step").unwrap_or(usual.step),
            jump: all.number("Jump").unwrap_or(usual.jump),
            ..usual
        })
    }
}

/// `app.property::<Collider>("Collider")`: a solid collider, something a hit area, a
/// shot or a trigger can meet (a `Trigger` is a volume, and hits pass through it). The
/// property's number is the radius of a ball round the object's place; with
/// `ColliderHalf` beside it, three numbers, it is a box reaching that far each way.
/// `Layers` and `Mask` are what it is and what it notices, 1 unless set, as for a
/// `Trigger`.
impl crate::FromProperty for Collider {
    #[inline]
    fn from_property(value: &crate::Value, all: &crate::Properties) -> Option<Self> {
        let radius = value.number()?;
        // (A vector's axes are turned on the way from Blender: a size has no sign.)
        let shape = match all.get("ColliderHalf").and_then(crate::Value::vector3) {
            Some(half) => Shape::Cuboid { half: half.abs() },
            None if radius > 0.0 => Shape::Sphere { radius },
            None => return None,
        };
        let bits = |name: &str| all.number(name).map_or(1, |number| number as u16);
        Some(Collider::new(shape).with_layers(bits("Layers"), bits("Mask")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_ecs::message::Messages;
    use bevy_ecs::schedule::Schedule;

    /// Two triangles for a four-cornered face; corners anticlockwise seen from the front.
    fn face(a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3]) -> [[Vec3; 3]; 2] {
        let [a, b, c, d] = [a, b, c, d].map(Vec3::from);
        [[a, b, c], [a, c, d]]
    }

    /// A 40 m floor at height 0 with a wall across it at z = -5, 3 m tall, facing +z.
    fn yard() -> Collision {
        let mut triangles = Vec::new();
        triangles.extend(face(
            [-20.0, 0.0, 20.0],
            [20.0, 0.0, 20.0],
            [20.0, 0.0, -20.0],
            [-20.0, 0.0, -20.0],
        ));
        triangles.extend(face(
            [-20.0, 0.0, -5.0],
            [20.0, 0.0, -5.0],
            [20.0, 3.0, -5.0],
            [-20.0, 3.0, -5.0],
        ));
        Collision::from_triangles(triangles)
    }

    #[test]
    fn a_ray_finds_the_first_surface() {
        let yard = yard();
        // Along the ground towards the wall, from 13 m away across several cells.
        let hit = yard
            .ray(Vec3::new(1.0, 1.0, 8.0), Vec3::new(0.0, 0.0, -3.0), 50.0)
            .unwrap();
        assert!((hit.distance - 13.0).abs() < 1e-3, "{hit:?}");
        assert!((hit.point - Vec3::new(1.0, 1.0, -5.0)).length() < 1e-3);
        assert!((hit.normal - Vec3::Z).length() < 1e-4);
        // From behind, the same wall faces the other way.
        let back = yard.ray(Vec3::new(1.0, 1.0, -9.0), Vec3::Z, 50.0).unwrap();
        assert!((back.distance - 4.0).abs() < 1e-3 && (back.normal + Vec3::Z).length() < 1e-4);
        // Too short a reach, or over the top of the wall, meets nothing.
        assert_eq!(yard.ray(Vec3::new(1.0, 1.0, 8.0), Vec3::NEG_Z, 12.9), None);
        assert_eq!(yard.ray(Vec3::new(1.0, 3.5, 8.0), Vec3::NEG_Z, 50.0), None);
        // Straight down: the floor, facing up.
        let down = yard
            .ray(Vec3::new(-7.0, 2.5, 3.0), Vec3::NEG_Y, 10.0)
            .unwrap();
        assert!((down.distance - 2.5).abs() < 1e-4 && (down.normal - Vec3::Y).length() < 1e-4);
        // Aslant, the floor comes before the wall.
        let slant = yard
            .ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, -1.0, -1.0), 50.0)
            .unwrap();
        assert!((slant.point - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-3);
    }

    #[test]
    fn a_segment_says_whether_two_points_see_each_other() {
        let yard = yard();
        let (here, there) = (Vec3::new(-12.0, 1.0, 6.0), Vec3::new(9.0, 1.0, -14.0));
        let hit = yard.segment(here, there).unwrap();
        assert!((hit.point.z + 5.0).abs() < 1e-3);
        assert!((hit.distance - (hit.point - here).length()).abs() < 1e-3);
        // The other way round it is the same wall.
        let back = yard.segment(there, here).unwrap();
        assert!((back.point - hit.point).length() < 1e-3);
        // On the same side of the wall, and from outside the level, nothing is in the way.
        assert_eq!(yard.segment(here, Vec3::new(9.0, 1.0, -4.0)), None);
        assert_eq!(
            yard.segment(Vec3::new(-60.0, 1.0, 30.0), Vec3::new(60.0, 1.0, 30.0)),
            None
        );
        // From outside the level into it.
        let from_outside = yard
            .segment(Vec3::new(50.0, 1.0, 30.0), Vec3::new(0.0, 1.0, -10.0))
            .unwrap();
        assert!((from_outside.point.z + 5.0).abs() < 1e-3);
        assert_eq!(
            Collision::from_triangles(Vec::new()).segment(here, there),
            None
        );
    }

    /// A ray must give what trying every triangle gives, wherever it goes.
    #[test]
    fn the_grid_misses_nothing() {
        // Small upright triangles scattered over 60 m, from a fixed scramble.
        let mut seed = 12345u32;
        let mut random = move |span: f32| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1 << 24) as f32 * span
        };
        let mut triangles = Vec::new();
        for _ in 0..300 {
            let at = Vec3::new(random(60.0) - 30.0, random(2.0), random(60.0) - 30.0);
            let (b, c) = (
                Vec3::new(random(6.0) - 3.0, random(3.0), random(6.0) - 3.0),
                Vec3::new(random(6.0) - 3.0, random(3.0), random(6.0) - 3.0),
            );
            triangles.push([at, at + b, at + c]);
        }
        let level = Collision::from_triangles(triangles.clone());
        let mut hits = 0;
        for _ in 0..500 {
            let from = Vec3::new(random(80.0) - 40.0, random(3.0), random(80.0) - 40.0);
            let to = Vec3::new(random(80.0) - 40.0, random(3.0), random(80.0) - 40.0);
            let slow = triangles
                .iter()
                .filter_map(|triangle| meets(triangle, from, to - from))
                .map(|(part, _)| part)
                .min_by(f32::total_cmp);
            let fast = level.cast(from, to - from).map(|(part, _)| part);
            assert_eq!(fast, slow, "{from:?} to {to:?}");
            hits += fast.is_some() as u32;
        }
        assert!(hits > 100, "only {hits} of the lines hit anything");
    }

    #[test]
    fn shapes_overlap() {
        let at = GlobalTransform::from_xyz;
        let ball = Collider::sphere(1.0);
        let block = Collider::cuboid(Vec3::new(1.0, 0.5, 2.0));
        // Ball and ball.
        assert!(ball.touches(&at(0.0, 0.0, 0.0), &ball, &at(1.9, 0.0, 0.0)));
        assert!(!ball.touches(&at(0.0, 0.0, 0.0), &ball, &at(2.1, 0.0, 0.0)));
        // Apart, though the boxes around them overlap.
        assert!(!ball.touches(&at(0.0, 0.0, 0.0), &ball, &at(1.5, 1.5, 0.0)));
        // Box and box.
        assert!(block.touches(&at(0.0, 0.0, 0.0), &block, &at(1.9, 0.9, 3.9)));
        assert!(!block.touches(&at(0.0, 0.0, 0.0), &block, &at(1.9, 1.1, 0.0)));
        assert!(!block.touches(&at(0.0, 0.0, 0.0), &block, &at(0.0, 0.0, 4.1)));
        // Ball and box, either way round: over a face, and past a corner.
        assert!(ball.touches(&at(0.0, 1.4, 0.0), &block, &at(0.0, 0.0, 0.0)));
        assert!(block.touches(&at(0.0, 0.0, 0.0), &ball, &at(0.0, 1.4, 0.0)));
        assert!(!ball.touches(&at(0.0, 1.6, 0.0), &block, &at(0.0, 0.0, 0.0)));
        assert!(ball.touches(&at(1.5, 1.0, 2.5), &block, &at(0.0, 0.0, 0.0)));
        assert!(!ball.touches(&at(1.7, 1.2, 2.7), &block, &at(0.0, 0.0, 0.0)));
        // The offset moves the shape, the entity's scale grows it.
        let high = ball.with_offset(Vec3::Y * 5.0);
        assert!(high.touches(&at(0.0, 0.0, 0.0), &ball, &at(0.0, 6.5, 0.0)));
        assert!(!high.touches(&at(0.0, 0.0, 0.0), &ball, &at(0.0, 0.0, 0.0)));
        let grown = GlobalTransform::from(
            bevy_transform::components::Transform::from_xyz(0.0, 0.0, 0.0)
                .with_scale(Vec3::new(3.0, 1.0, 1.0)),
        );
        assert!(block.touches(&grown, &block, &at(3.9, 0.0, 0.0)));
        assert!(!block.touches(&grown, &block, &at(4.1, 0.0, 0.0)));
        assert!(ball.touches(&grown, &ball, &at(0.0, 3.9, 0.0)));
    }

    fn world() -> (World, Schedule) {
        let mut world = World::new();
        world.init_resource::<Overlaps>();
        world.init_resource::<Messages<OverlapStarted>>();
        world.init_resource::<Messages<OverlapEnded>>();
        let mut schedule = Schedule::default();
        schedule.add_systems(overlaps);
        (world, schedule)
    }

    fn started(world: &mut World) -> Vec<OverlapStarted> {
        world
            .resource_mut::<Messages<OverlapStarted>>()
            .drain()
            .collect()
    }

    fn ended(world: &mut World) -> Vec<OverlapEnded> {
        world
            .resource_mut::<Messages<OverlapEnded>>()
            .drain()
            .collect()
    }

    #[test]
    fn pairs_start_and_end() {
        let (mut world, mut schedule) = world();
        let ball = world
            .spawn((
                Collider::sphere(0.5),
                GlobalTransform::from_xyz(5.0, 0.0, 0.0),
            ))
            .id();
        let zone = world
            .spawn((
                Collider::cuboid(Vec3::ONE).as_trigger(),
                GlobalTransform::from_xyz(0.0, 0.0, 0.0),
            ))
            .id();
        schedule.run(&mut world);
        assert!(started(&mut world).is_empty());
        assert!(world.resource::<Overlaps>().pairs().is_empty());
        // The ball rolls into the trigger: one message, the trigger named first.
        *world.get_mut::<GlobalTransform>(ball).unwrap() = GlobalTransform::from_xyz(1.2, 0.0, 0.0);
        schedule.run(&mut world);
        assert_eq!(started(&mut world), [OverlapStarted { a: zone, b: ball }]);
        let overlaps = world.resource::<Overlaps>();
        assert!(overlaps.touch(ball, zone) && overlaps.touch(zone, ball));
        assert_eq!(overlaps.touching(ball).collect::<Vec<_>>(), [zone]);
        assert_eq!(overlaps.touching(zone).collect::<Vec<_>>(), [ball]);
        // Still inside: nothing new is said.
        schedule.run(&mut world);
        assert!(started(&mut world).is_empty() && ended(&mut world).is_empty());
        // Out again.
        *world.get_mut::<GlobalTransform>(ball).unwrap() = GlobalTransform::from_xyz(9.0, 0.0, 0.0);
        schedule.run(&mut world);
        assert_eq!(ended(&mut world), [OverlapEnded { a: zone, b: ball }]);
        assert!(started(&mut world).is_empty());
        // In, and then the ball is despawned: that ends it too.
        *world.get_mut::<GlobalTransform>(ball).unwrap() = GlobalTransform::from_xyz(0.0, 0.0, 0.0);
        schedule.run(&mut world);
        assert_eq!(started(&mut world).len(), 1);
        world.despawn(ball);
        schedule.run(&mut world);
        assert_eq!(ended(&mut world), [OverlapEnded { a: zone, b: ball }]);
        assert!(world.resource::<Overlaps>().pairs().is_empty());
    }

    #[test]
    fn layers_choose_the_pairs() {
        const PLAYER: u16 = 1;
        const COIN: u16 = 2;
        const GHOST: u16 = 4;
        let (mut world, mut schedule) = world();
        let here = GlobalTransform::from_xyz(0.0, 0.0, 0.0);
        let player = world
            .spawn((Collider::sphere(1.0).with_layers(PLAYER, COIN), here))
            .id();
        // Coins notice nothing themselves; the player notices them.
        let coin = world
            .spawn((Collider::sphere(1.0).with_layers(COIN, 0), here))
            .id();
        world.spawn((Collider::sphere(1.0).with_layers(COIN, 0), here));
        // Nobody notices a ghost and it notices nobody.
        world.spawn((Collider::sphere(1.0).with_layers(GHOST, 0), here));
        // Two triggers in one place are not a pair, whatever their layers.
        world.spawn((Collider::sphere(1.0).with_layers(8, 8).as_trigger(), here));
        world.spawn((Collider::sphere(1.0).with_layers(8, 8).as_trigger(), here));
        schedule.run(&mut world);
        let overlaps = world.resource::<Overlaps>();
        assert_eq!(overlaps.pairs().len(), 2, "{:?}", overlaps.pairs());
        assert_eq!(overlaps.touching(player).count(), 2);
        assert!(overlaps.touch(player, coin));
        assert_eq!(started(&mut world).len(), 2);
    }

    #[test]
    fn a_full_list_drops_pairs_and_counts_them() {
        let (mut world, mut schedule) = world();
        world.resource_mut::<Overlaps>().set_capacity(4);
        // Four balls in one place: six pairs.
        for _ in 0..4 {
            world.spawn((
                Collider::sphere(1.0),
                GlobalTransform::from_xyz(0.0, 0.0, 0.0),
            ));
        }
        schedule.run(&mut world);
        let overlaps = world.resource::<Overlaps>();
        assert_eq!((overlaps.pairs().len(), overlaps.dropped()), (4, 2));
        // The list did not grow.
        assert_eq!(overlaps.pairs.capacity(), 4);
    }

    /// Walks a character for a number of 1/50 s frames.
    fn frames(
        character: &mut Character,
        level: &Collision,
        feet: &mut Vec3,
        velocity: Vec3,
        count: u32,
    ) {
        for _ in 0..count {
            *feet = character.walk(level, *feet, velocity, false, 0.02);
        }
    }

    /// A floor with, along −z: a kerb 0.25 m high from z = -4, a second one 0.8 m
    /// higher from z = -8, each with its riser.
    fn steps() -> Collision {
        let mut triangles = Vec::new();
        let flat = |y: f32, near: f32, far: f32| {
            face(
                [-6.0, y, near],
                [6.0, y, near],
                [6.0, y, far],
                [-6.0, y, far],
            )
        };
        let riser = |low: f32, high: f32, z: f32| {
            face(
                [-6.0, low, z],
                [6.0, low, z],
                [6.0, high, z],
                [-6.0, high, z],
            )
        };
        triangles.extend(flat(0.0, 6.0, -4.0));
        triangles.extend(riser(0.0, 0.25, -4.0));
        triangles.extend(flat(0.25, -4.0, -8.0));
        triangles.extend(riser(0.25, 1.05, -8.0));
        triangles.extend(flat(1.05, -8.0, -12.0));
        Collision::from_triangles(triangles)
    }

    #[test]
    fn a_character_climbs_a_step_and_stops_at_a_wall() {
        let level = steps();
        let mut character = Character::default();
        let mut feet = Vec3::new(0.0, 0.5, 0.0);
        // It falls to the floor and stands.
        frames(&mut character, &level, &mut feet, Vec3::ZERO, 30);
        assert!(character.grounded && feet.y == 0.0, "{feet:?}");
        // Walking away at 4 m/s for 1.5 s: up the kerb and on.
        frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(
            character.grounded && (feet.y - 0.25).abs() < 1e-4,
            "{feet:?}"
        );
        assert!((feet.z + 6.0).abs() < 0.01, "{feet:?}");
        // The next one is too high: its riser stops the ball a radius away.
        frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(
            (feet.z - (-8.0 + character.radius)).abs() < 0.01,
            "{feet:?}"
        );
        assert!((feet.y - 0.25).abs() < 1e-4);
        // Against the wall at an angle it slides along it.
        let before = feet.x;
        frames(
            &mut character,
            &level,
            &mut feet,
            Vec3::new(3.0, 0.0, -3.0),
            50,
        );
        assert!(feet.x - before > 2.5 && (feet.z - (-8.0 + character.radius)).abs() < 0.01);
        // A jump clears it.
        feet = character.walk(&level, feet, Vec3::NEG_Z * 4.0, true, 0.02);
        assert!(!character.grounded && character.rising > 0.0);
        frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 4.0, 40);
        assert!(
            character.grounded && (feet.y - 1.05).abs() < 1e-4,
            "{feet:?}"
        );
        // Back down both: off the high one it falls, down the kerb it keeps its feet
        // on the ground all the way.
        frames(&mut character, &level, &mut feet, Vec3::Z * 4.0, 60);
        assert!(
            character.grounded && (feet.y - 0.25).abs() < 1e-4,
            "{feet:?}"
        );
        let mut airborne = 0;
        while feet.z < -2.0 {
            feet = character.walk(&level, feet, Vec3::Z * 4.0, false, 0.02);
            airborne += !character.grounded as u32;
        }
        assert!(feet.y == 0.0 && airborne == 0, "{feet:?} {airborne}");
    }

    /// A floor, then along −z from z = 0 a ramp rising `rise` metres for each metre.
    fn ramp(rise: f32) -> Collision {
        let mut triangles = Vec::new();
        triangles.extend(face(
            [-4.0, 0.0, 8.0],
            [4.0, 0.0, 8.0],
            [4.0, 0.0, 0.0],
            [-4.0, 0.0, 0.0],
        ));
        triangles.extend(face(
            [-4.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [4.0, 6.0 * rise, -6.0],
            [-4.0, 6.0 * rise, -6.0],
        ));
        Collision::from_triangles(triangles)
    }

    #[test]
    fn a_character_walks_up_a_slope_but_not_too_steep_a_one() {
        // 30 degrees: up it goes, and down again without leaving the ground.
        let gentle = ramp(0.577);
        let mut character = Character::default();
        let mut feet = Vec3::new(0.0, 0.0, 2.0);
        frames(&mut character, &gentle, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(
            character.grounded && (feet.z + 4.0).abs() < 0.01,
            "{feet:?}"
        );
        assert!((feet.y - 4.0 * 0.577).abs() < 0.01, "{feet:?}");
        let mut airborne = 0;
        for _ in 0..50 {
            feet = character.walk(&gentle, feet, Vec3::Z * 4.0, false, 0.02);
            airborne += !character.grounded as u32;
        }
        assert!(airborne == 0 && (feet.y - 0.0).abs() < 0.01, "{feet:?}");
        // 70 degrees is a wall for the usual limit of 60: the character stays at its foot.
        let steep = ramp(2.75);
        let mut character = Character::default();
        let mut feet = Vec3::new(0.0, 0.0, 2.0);
        frames(&mut character, &steep, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(
            character.grounded && feet.y < 0.01 && feet.z > 0.0,
            "{feet:?}"
        );
        // The same 30 degree ramp is a wall for a character that only takes 20.
        let mut careful = Character {
            max_slope: 20.0,
            ..Character::default()
        };
        let mut feet = Vec3::new(0.0, 0.0, 2.0);
        frames(&mut careful, &gentle, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(
            careful.grounded && feet.y < 0.01 && feet.z > 0.0,
            "{feet:?}"
        );
    }

    #[test]
    fn a_ceiling_ends_a_jump_and_a_hole_is_fallen_into() {
        // A floor with a low roof over it, 2 m up (facing down).
        let mut triangles = Vec::new();
        triangles.extend(face(
            [-4.0, 0.0, 4.0],
            [4.0, 0.0, 4.0],
            [4.0, 0.0, -4.0],
            [-4.0, 0.0, -4.0],
        ));
        triangles.extend(face(
            [-4.0, 2.0, -4.0],
            [4.0, 2.0, -4.0],
            [4.0, 2.0, 4.0],
            [-4.0, 2.0, 4.0],
        ));
        let room = Collision::from_triangles(triangles);
        let mut character = Character::default();
        let mut feet = Vec3::ZERO;
        feet = character.walk(&room, feet, Vec3::ZERO, false, 0.02);
        assert!(character.grounded);
        let mut highest = 0.0f32;
        feet = character.walk(&room, feet, Vec3::ZERO, true, 0.02);
        for _ in 0..60 {
            feet = character.walk(&room, feet, Vec3::ZERO, false, 0.02);
            highest = highest.max(feet.y);
        }
        // A free jump at 7.5 m/s would reach 1.4 m; the roof stops the head at 2 m.
        assert!(
            (highest - (2.0 - character.height)).abs() < 0.01,
            "{highest}"
        );
        assert!(character.grounded && feet.y == 0.0);
        // Past the edge of the floor there is nothing to stand on.
        frames(&mut character, &room, &mut feet, Vec3::X * 4.0, 100);
        assert!(!character.grounded && feet.y < -5.0, "{feet:?}");
    }

    fn capsule() -> Character {
        Character {
            shape: CharacterShape::Capsule,
            ..Character::default()
        }
    }

    #[test]
    fn a_capsule_climbs_a_step_and_stops_at_a_wall() {
        let level = steps();
        let mut character = capsule();
        let mut feet = Vec3::new(0.0, 0.5, 0.0);
        frames(&mut character, &level, &mut feet, Vec3::ZERO, 30);
        assert!(character.grounded && feet.y.abs() < 0.01, "{feet:?}");
        frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(
            character.grounded && (feet.y - 0.25).abs() < 0.01,
            "{feet:?}"
        );
        assert!((feet.z + 6.0).abs() < 0.05, "{feet:?}");
        // The 0.8 m riser stops it a radius away.
        frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(
            (feet.z - (-8.0 + character.radius)).abs() < 0.01,
            "{feet:?}"
        );
        assert!((feet.y - 0.25).abs() < 0.01);
        // At an angle it slides along it.
        let before = feet.x;
        frames(
            &mut character,
            &level,
            &mut feet,
            Vec3::new(3.0, 0.0, -3.0),
            50,
        );
        assert!(
            feet.x - before > 2.5 && (feet.z - (-8.0 + character.radius)).abs() < 0.01,
            "{feet:?}"
        );
        // A jump clears it.
        feet = character.walk(&level, feet, Vec3::NEG_Z * 4.0, true, 0.02);
        assert!(!character.grounded && character.rising > 0.0);
        frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 4.0, 40);
        assert!(
            character.grounded && (feet.y - 1.05).abs() < 0.01,
            "{feet:?}"
        );
        // Down the kerb without leaving the ground.
        frames(&mut character, &level, &mut feet, Vec3::Z * 4.0, 60);
        assert!(
            character.grounded && (feet.y - 0.25).abs() < 0.01,
            "{feet:?}"
        );
        let mut airborne = 0;
        while feet.z < -2.0 {
            feet = character.walk(&level, feet, Vec3::Z * 4.0, false, 0.02);
            airborne += !character.grounded as u32;
        }
        assert!(feet.y.abs() < 0.01 && airborne == 0, "{feet:?} {airborne}");
    }

    #[test]
    fn a_capsule_walks_up_a_slope_but_not_too_steep_a_one() {
        let gentle = ramp(0.577);
        let mut character = capsule();
        let mut feet = Vec3::new(0.0, 0.0, 2.0);
        frames(&mut character, &gentle, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(character.grounded && feet.z < -3.0, "{feet:?}");
        // The round bottom stands on the slope a little below where a point would.
        assert!((feet.y - (-feet.z) * 0.577).abs() < 0.1, "{feet:?}");
        let mut airborne = 0;
        for _ in 0..60 {
            feet = character.walk(&gentle, feet, Vec3::Z * 4.0, false, 0.02);
            airborne += !character.grounded as u32;
        }
        assert!(airborne == 0 && feet.y.abs() < 0.01, "{feet:?}");
        let steep = ramp(2.75);
        let mut character = capsule();
        let mut feet = Vec3::new(0.0, 0.0, 2.0);
        frames(&mut character, &steep, &mut feet, Vec3::NEG_Z * 4.0, 75);
        assert!(feet.y < 0.3 && feet.z > -0.2, "{feet:?}");
    }

    /// A floor, and over z < -2 a roof `high` metres up, facing down.
    fn low_roof(high: f32) -> Collision {
        let mut triangles = Vec::new();
        triangles.extend(face(
            [-6.0, 0.0, 6.0],
            [6.0, 0.0, 6.0],
            [6.0, 0.0, -8.0],
            [-6.0, 0.0, -8.0],
        ));
        triangles.extend(face(
            [-6.0, high, -8.0],
            [6.0, high, -8.0],
            [6.0, high, -2.0],
            [-6.0, high, -2.0],
        ));
        Collision::from_triangles(triangles)
    }

    #[test]
    fn a_crouched_character_stands_up_only_where_there_is_room() {
        for shape in [CharacterShape::Ball, CharacterShape::Capsule] {
            let level = low_roof(1.4);
            let mut character = Character {
                shape,
                ..Character::default()
            };
            let mut feet = Vec3::ZERO;
            frames(&mut character, &level, &mut feet, Vec3::ZERO, 5);
            assert!(character.room_to_stand(&level, feet));
            assert!(character.crouch(&level, feet, true));
            assert_eq!(character.current_height(), character.crouch_height);
            frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 3.0, 70);
            assert!(feet.z < -4.0 && character.grounded, "{shape:?} {feet:?}");
            // Under the roof: it stays down, and a jump is not made.
            assert!(!character.room_to_stand(&level, feet));
            assert!(character.crouch(&level, feet, false), "{shape:?}");
            feet = character.walk(&level, feet, Vec3::ZERO, true, 0.02);
            assert!(character.grounded && character.crouching, "{shape:?}");
            // Out in the open it stands.
            frames(&mut character, &level, &mut feet, Vec3::Z * 3.0, 70);
            assert!(!character.crouch(&level, feet, false), "{shape:?} {feet:?}");
            assert_eq!(character.current_height(), character.height);
        }
        // Standing, a capsule cannot walk under the roof; the ball (which only feels
        // walls at its waist) can.
        let level = low_roof(1.4);
        let mut character = capsule();
        let mut feet = Vec3::ZERO;
        frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 3.0, 70);
        assert!(
            (feet.z - (-2.0 + character.radius)).abs() < 0.02,
            "{feet:?}"
        );
        let mut character = Character::default();
        let mut feet = Vec3::ZERO;
        frames(&mut character, &level, &mut feet, Vec3::NEG_Z * 3.0, 70);
        assert!(feet.z < -4.0, "{feet:?}");
    }

    /// A floor 2 m up, 8 m square, over a wide floor at 0.
    fn platform() -> Collision {
        let mut triangles = Vec::new();
        triangles.extend(face(
            [-20.0, 0.0, 20.0],
            [20.0, 0.0, 20.0],
            [20.0, 0.0, -20.0],
            [-20.0, 0.0, -20.0],
        ));
        triangles.extend(face(
            [-4.0, 2.0, 4.0],
            [4.0, 2.0, 4.0],
            [4.0, 2.0, -4.0],
            [-4.0, 2.0, -4.0],
        ));
        Collision::from_triangles(triangles)
    }

    #[test]
    fn the_ledge_guard_keeps_a_character_on_a_high_floor() {
        for shape in [CharacterShape::Ball, CharacterShape::Capsule] {
            let level = platform();
            let mut character = Character {
                shape,
                max_drop: Some(1.0),
                ..Character::default()
            };
            let mut feet = Vec3::new(0.0, 2.0, 0.0);
            frames(&mut character, &level, &mut feet, Vec3::ZERO, 3);
            // Straight at the edge: it stops there.
            frames(&mut character, &level, &mut feet, Vec3::X * 4.0, 100);
            assert!(
                character.grounded && (feet.y - 2.0).abs() < 0.01 && feet.x > 3.6 && feet.x <= 4.4,
                "{shape:?} {feet:?}"
            );
            assert!(character.held_at_ledge);
            // At an angle: it slides along the edge.
            frames(
                &mut character,
                &level,
                &mut feet,
                Vec3::new(3.0, 0.0, 3.0),
                40,
            );
            assert!(
                character.grounded && (feet.y - 2.0).abs() < 0.01 && feet.z > 2.0,
                "{shape:?} {feet:?}"
            );
            // A jump is not held back.
            feet = character.walk(&level, feet, Vec3::X * 4.0, true, 0.02);
            frames(&mut character, &level, &mut feet, Vec3::X * 4.0, 100);
            assert!(
                character.grounded && feet.y.abs() < 0.01,
                "{shape:?} {feet:?}"
            );
            // A drop within the limit is walked off.
            let mut bold = Character {
                shape,
                max_drop: Some(2.5),
                ..Character::default()
            };
            let mut feet = Vec3::new(0.0, 2.0, 0.0);
            frames(&mut bold, &level, &mut feet, Vec3::X * 4.0, 100);
            assert!(bold.grounded && feet.y.abs() < 0.01, "{shape:?} {feet:?}");
        }
    }

    /// Not a check: prints what a walk costs on this machine, by shape.
    /// `cargo test -p bevy_ps2 --release -- --ignored --nocapture walk_costs`
    #[test]
    #[ignore]
    fn what_a_walk_costs() {
        let level = steps();
        for shape in [CharacterShape::Ball, CharacterShape::Capsule] {
            for guard in [None, Some(1.0)] {
                let mut character = Character {
                    shape,
                    max_drop: guard,
                    ..Character::default()
                };
                let rounds = 300_000u32;
                let start = std::time::Instant::now();
                let mut feet = Vec3::new(0.0, 0.0, 0.0);
                for round in 0..rounds {
                    // Back and forth over the kerb and against the high step.
                    let way = if (round / 150) % 2 == 0 { -4.0 } else { 4.0 };
                    feet =
                        character.walk(&level, feet, Vec3::new(way * 0.25, 0.0, way), false, 0.02);
                }
                let micros = start.elapsed().as_secs_f64() * 1e6 / rounds as f64;
                std::println!("{shape:?}, ledge guard {guard:?}: {micros:.2} us a walk");
            }
        }
    }

    /// Not a check: prints what the once-a-frame pass costs for a crowd.
    /// `cargo test -p bevy_ps2 --release -- --ignored --nocapture crowd`
    #[test]
    #[ignore]
    fn what_a_crowd_costs() {
        for count in [50usize, 200, 500] {
            for (spread, name) in [(1.0f32, "spread out"), (0.0, "in one line front to back")] {
                let (mut world, mut schedule) = world();
                world.resource_mut::<Overlaps>().set_capacity(4096);
                let mut seed = 7u32;
                let mut random = move || {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 8) as f32 / (1 << 24) as f32
                };
                // About one collider to every 4 m square of ground.
                let side = sqrt(count as f32) * 4.0;
                for number in 0..count {
                    let at =
                        GlobalTransform::from_xyz(random() * side * spread, 0.0, random() * side);
                    let shape = if number % 2 == 0 {
                        Collider::sphere(0.5)
                    } else {
                        Collider::cuboid(Vec3::splat(0.5))
                    };
                    world.spawn((shape, at));
                }
                schedule.run(&mut world);
                let pairs = world.resource::<Overlaps>().pairs().len();
                let rounds = 200;
                let start = std::time::Instant::now();
                for _ in 0..rounds {
                    schedule.run(&mut world);
                }
                let micros = start.elapsed().as_secs_f64() * 1e6 / rounds as f64;
                std::println!("{count} colliders {name}: {micros:.1} us a frame, {pairs} pairs");
            }
        }
    }

    #[test]
    fn blender_properties_make_a_solid_collider() {
        use crate::{FromProperty, Properties, Value};
        use alloc::string::String;
        let number = |name: &str, value: f32| (String::from(name), Value::Number(value));
        let make =
            |radius: f32, all: Properties| Collider::from_property(&Value::Number(radius), &all);
        // Alone: a ball on layer 1 that notices layer 1, and not a trigger.
        assert_eq!(
            make(0.4, Properties::default()),
            Some(Collider::sphere(0.4))
        );
        let layers = alloc::vec![number("Layers", 2.0), number("Mask", 0.0)];
        assert_eq!(
            make(0.4, Properties(layers.clone())),
            Some(Collider::sphere(0.4).with_layers(2, 0))
        );
        // A box, with the signs that the turn from Blender's axes leaves taken off.
        let mut boxed = layers;
        boxed.push((
            String::from("ColliderHalf"),
            Value::Text(String::from("0.5 1 -0.25")),
        ));
        assert_eq!(
            make(1.0, Properties(boxed)),
            Some(Collider::cuboid(Vec3::new(0.5, 1.0, 0.25)).with_layers(2, 0))
        );
        // Off, below nothing, or text: none.
        for value in [Value::Number(0.0), Value::Number(-1.0)] {
            assert_eq!(
                Collider::from_property(&value, &Properties::default()),
                None
            );
        }
        let text = Value::Text(String::from("round"));
        assert_eq!(Collider::from_property(&text, &Properties::default()), None);
    }

    #[test]
    fn blender_properties_make_a_character() {
        use crate::{FromProperty, Properties, Value};
        use alloc::string::String;
        let all = Properties(alloc::vec![
            (String::from("Character"), Value::Number(1.0)),
            (String::from("Radius"), Value::Number(0.25)),
            (String::from("Height"), Value::Number(1.2)),
            (String::from("Step"), Value::Number(0.2)),
            (String::from("Jump"), Value::Number(9.0)),
        ]);
        let small = Character::from_property(&Value::Number(1.0), &all).unwrap();
        let usual = Character::default();
        let expected = Character {
            radius: 0.25,
            height: 1.2,
            step: 0.2,
            jump: 9.0,
            ..usual
        };
        assert_eq!(small, expected);
        // Alone: the usual character.
        let plain = Character::from_property(&Value::Number(1.0), &Properties::default());
        assert_eq!(plain, Some(usual));
    }
}
