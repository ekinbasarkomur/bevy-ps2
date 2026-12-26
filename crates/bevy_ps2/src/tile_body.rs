//! A body on a tile map: a box that walks, jumps, climbs and bumps into the solid tiles
//! of a [`TileMap`], moved by components alone.
//!
//! - [`TileBody`]: the box, its speed and its gravity. The engine moves it each frame
//!   and stops it at solid tiles, however fast it goes;
//! - [`Move2d`]: what it wants to do (the 2D sibling of [`MoveIntent`](crate::MoveIntent)):
//!   left or right, a jump with coyote time, a buffered press and a height that depends
//!   on how long the button is held, a ladder, a drop through a platform. With no
//!   gravity the same component moves a body seen from above;
//! - [`TileKinds`], on the map: which tile numbers are platforms that can be passed from
//!   below, and which are ladders. (Which are solid the map says itself:
//!   [`TileMap::with_solid`].)
//! - [`TileContact`]: what it touches, written by the engine, for `Changed<TileContact>`;
//! - [`TileJumped`], [`TileLanded`] and [`TileBumped`]: messages for the moments a game
//!   answers with a sound, dust or a broken brick.
//!
//! ```ignore
//! commands.spawn((map.with_solid(&[1, 2]), TileKinds::new().one_way(&[3]), Transform::from_xyz(-320.0, 256.0, 0.0)));
//! commands.spawn((
//!     Hero,
//!     Move2d::default(),
//!     TileBody::new(Vec2::new(12.0, 21.0)),
//!     Transform::from_xyz(-200.0, 0.0, 2.0),
//! ));
//!
//! fn control(gamepads: Query<&Gamepad>, mut heroes: Query<&mut Move2d, With<Hero>>) {
//!     let (Some(pad), Ok(mut intent)) = (gamepads.iter().next(), heroes.single_mut()) else {
//!         return;
//!     };
//!     intent.wish = pad.left_stick();
//!     intent.jump = pad.just_pressed(GamepadButton::South);
//!     intent.jump_held = pad.pressed(GamepadButton::South);
//! }
//! ```
//!
//! Underneath is [`sweep_tiles`], a function without the ECS. The job is a loop over
//! it, at the rank [`jobs::MOVE`]: after the game's `Update` systems and before the
//! jobs of the usual rank. A game without a `TileBody` has none of this code.
//!
//! Every function here is `#[inline]`, as in `hits.rs` and for the same reason.
//!
//! `docs/2d.md` ("A body on a tile map") is the guide.
use crate::jobs::{self, State};
use crate::level_ref::register_message;
use crate::tilemap::{MAX_TILE, TileMap};
use alloc::boxed::Box;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::query::QueryState;
use bevy_ecs::world::DeferredWorld;
use bevy_math::Vec2;
use bevy_math::ops::floor;
use bevy_transform::components::Transform;
use core::time::Duration;

/// How near an edge is to a tile's edge, in pixels, to count as touching it. (Two boxes
/// that touch do not overlap; this is the room given to the rounding of the sums.)
const SKIN: f32 = 1.0 / 32.0;

/// A box that the engine moves against the solid tiles of a [`TileMap`]. The entity's
/// `Transform` is the box's **centre** (as for a [`crate::Sprite`]); only its
/// `translation.x` and `.y` are read and written, so the layer in `.z` is yours.
///
/// Each frame, after the game's `Update` systems, the body's `gravity` is added to its
/// `velocity`, and it is moved by the velocity: first sideways, then up or down, each
/// time as far as the tiles allow. However fast it is, it does not pass through a tile:
/// every cell on its way is looked at. Where it is stopped, that part of its velocity is
/// zero afterwards, and the entity's [`TileContact`] says on which side.
///
/// A body alone is a thing that falls and lies there (a crate, a coin that pops out of a
/// block): set its `velocity` when you throw it. With a [`Move2d`] it is a character.
///
/// Adding it gives the entity a [`TileContact`] and a `Transform`, unless it has them.
///
/// Sizes and speeds are in the pixels of the 2D world, y upwards. The entity should
/// have no parent. While there is no tile map at all, the body stays where it is.
///
/// ```ignore
/// // A crate thrown up and to the right.
/// commands.spawn((
///     TileBody { velocity: Vec2::new(120.0, 300.0), ..TileBody::new(Vec2::splat(8.0)) },
///     Quad { size: Vec2::splat(16.0), color: Color(160, 120, 80) },
///     Transform::from_xyz(0.0, 0.0, 2.0),
/// ));
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist)]
pub struct TileBody {
    /// Half the box's width and height, in pixels. (8, 8) unless set: one 16-pixel tile.
    pub half_size: Vec2,
    /// Pixels a second, y upwards. Written by the engine (gravity, a [`Move2d`], a tile
    /// in the way) and by the game when it likes (a throw, a knock back, a spring).
    pub velocity: Vec2,
    /// Pixels a second lost each second, downwards. 1200.0 unless set. **Zero makes it a
    /// body seen from above**: nothing falls, a [`Move2d`] moves it in both directions
    /// and does not jump.
    pub gravity: f32,
    /// The fastest it falls, in pixels a second. 900.0 unless set; `f32::INFINITY` for
    /// no limit.
    pub max_fall: f32,
    /// The tile map entity it moves on. `None` (the usual): every tile map there is; a
    /// map without solid tiles (far-off hills, a foreground) stops nothing. While the
    /// entity named is not a tile map (it has been despawned), the body stays where it is.
    pub on: Option<Entity>,
}

impl Default for TileBody {
    #[inline]
    fn default() -> TileBody {
        TileBody {
            half_size: Vec2::splat(8.0),
            velocity: Vec2::ZERO,
            gravity: 1200.0,
            max_fall: 900.0,
            on: None,
        }
    }
}

impl TileBody {
    /// A body of this half width and half height that falls (a side view).
    #[inline]
    pub fn new(half_size: Vec2) -> TileBody {
        TileBody {
            half_size,
            ..TileBody::default()
        }
    }

    /// A body of this half width and half height seen from above: no gravity.
    #[inline]
    pub fn top_down(half_size: Vec2) -> TileBody {
        TileBody {
            half_size,
            gravity: 0.0,
            ..TileBody::default()
        }
    }

    /// The same body, moving on this tile map only.
    #[inline]
    pub fn on(mut self, map: Entity) -> TileBody {
        self.on = Some(map);
        self
    }

    /// The same body with this gravity (pixels a second each second) and this fastest
    /// fall (pixels a second).
    #[inline]
    pub fn falling(mut self, gravity: f32, max_fall: f32) -> TileBody {
        (self.gravity, self.max_fall) = (gravity, max_fall);
        self
    }

    /// Seen from above: its gravity is zero.
    #[inline]
    pub fn is_top_down(&self) -> bool {
        self.gravity == 0.0
    }
}

/// What a [`TileBody`] wants to do this frame. The game writes it (from the controller,
/// or from an enemy's logic: the same component for both, on as many entities as the
/// game likes); the engine turns it into the body's velocity before it moves the body.
///
/// Adding it gives the entity a `TileBody` with the usual size, unless it has one.
///
/// **From the side** (the body has gravity): `wish.x` walks, `jump` jumps, `wish.y`
/// climbs a ladder. **From above** (gravity zero): `wish` moves in both directions and
/// `jump` does nothing.
///
/// The jump forgives, as players expect of a platform game:
///
/// - *coyote time*: for `coyote` seconds after walking off an edge a jump is still made;
/// - *buffered*: a press up to `jump_buffer` seconds before landing jumps on landing;
/// - *variable height*: with `variable_jump`, letting go of the button on the way up
///   cuts the jump short (keep `jump_held` up to date for this).
///
/// ```ignore
/// // An enemy that walks to the left, slowly, and never jumps.
/// commands.spawn((
///     Enemy,
///     Move2d { wish: Vec2::NEG_X, speed: 60.0, ..Move2d::default() },
///     TileBody::new(Vec2::new(10.0, 10.0)),
/// ));
///
/// // It turns at walls and at the ends of its platform.
/// fn patrol(mut enemies: Query<(&mut Move2d, &TileContact), With<Enemy>>) {
///     for (mut intent, contact) in &mut enemies {
///         if contact.left || contact.ledge_left {
///             intent.wish.x = 1.0;
///         } else if contact.right || contact.ledge_right {
///             intent.wish.x = -1.0;
///         }
///     }
/// }
/// ```
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(on_add = embody)]
pub struct Move2d {
    /// Where it wants to go, as a stick says it: `x` to the right, `y` upwards, and a
    /// length of 1 is full speed (longer counts as 1, shorter is slower). From the side
    /// only `x` walks; `y` is for ladders (more than 0.3 up or down takes hold of one).
    pub wish: Vec2,
    /// Start a jump. The engine takes it: it is `false` again after the frame's move,
    /// so set it on the frame of the press (`pad.just_pressed(..)`), or every frame to
    /// keep hopping. The press is remembered for `jump_buffer` seconds.
    pub jump: bool,
    /// The jump button is down (`pad.pressed(..)`). Only read with `variable_jump`.
    pub jump_held: bool,
    /// While set, platforms that can be passed from below do not hold it up either: it
    /// drops through the one it stands on. (Down and ✕, in many games.)
    pub drop_through: bool,
    /// Pixels a second at full stick. 150.0 unless set.
    pub speed: f32,
    /// Pixels a second upwards when a jump starts. 430.0 unless set; with the usual
    /// gravity that is 77 pixels high.
    pub jump_speed: f32,
    /// Seconds after leaving a floor without jumping in which a jump is still made.
    /// 0.1 unless set; 0 for none.
    pub coyote: f32,
    /// Seconds a press of `jump` is remembered while no jump can be made. 0.1 unless
    /// set; 0 for none (the press counts on its own frame only).
    pub jump_buffer: f32,
    /// Letting go of the button (`jump_held` false) while rising from a jump leaves
    /// only `jump_cut` of the jump's speed. Off unless set.
    pub variable_jump: bool,
    /// The part of `jump_speed` that is kept when a jump is cut short. 0.4 unless set.
    pub jump_cut: f32,
    /// Pixels a second up and down a ladder at full stick. 90.0 unless set; 0 for a
    /// body that does not climb.
    pub climb_speed: f32,
    /// How quickly the speed along the ground (from above: in both directions) comes to
    /// what `wish` asks, in pixels a second each second. 0 unless set: at once.
    pub acceleration: f32,
}

impl Default for Move2d {
    #[inline]
    fn default() -> Move2d {
        Move2d {
            wish: Vec2::ZERO,
            jump: false,
            jump_held: false,
            drop_through: false,
            speed: 150.0,
            jump_speed: 430.0,
            coyote: 0.1,
            jump_buffer: 0.1,
            variable_jump: false,
            jump_cut: 0.4,
            climb_speed: 90.0,
            acceleration: 0.0,
        }
    }
}

impl Move2d {
    /// With these speeds, in pixels a second: along the ground, and upwards at the
    /// start of a jump.
    #[inline]
    pub fn speeds(mut self, speed: f32, jump_speed: f32) -> Self {
        (self.speed, self.jump_speed) = (speed, jump_speed);
        self
    }

    /// With these seconds of coyote time and of jump buffer.
    #[inline]
    pub fn forgiving(mut self, coyote: f32, jump_buffer: f32) -> Self {
        (self.coyote, self.jump_buffer) = (coyote, jump_buffer);
        self
    }

    /// With a jump whose height depends on how long the button is held.
    #[inline]
    pub fn variable(mut self) -> Self {
        self.variable_jump = true;
        self
    }

    /// Wants to stand: no direction, no jump, no drop.
    #[inline]
    pub fn stop(&mut self) {
        (self.wish, self.jump, self.jump_held, self.drop_through) =
            (Vec2::ZERO, false, false, false);
    }

    /// How high a jump goes with gravity `gravity`, in pixels, when the button is held.
    #[inline]
    pub fn jump_height(&self, gravity: f32) -> f32 {
        if gravity > 0.0 {
            self.jump_speed * self.jump_speed / (2.0 * gravity)
        } else {
            0.0
        }
    }
}

/// One bit per tile number.
type Bits = [u32; (MAX_TILE as usize + 1) / 32];

/// Beside a [`TileMap`], on the same entity: what its tile numbers are to a
/// [`TileBody`], besides solid or not (which the map says itself,
/// [`TileMap::with_solid`]).
///
/// - **one-way**: a platform that holds up what comes down on it and lets through what
///   comes from below or from the side;
/// - **ladder**: a [`Move2d`] with `wish.y` climbs it.
///
/// A tile number can be both: the top tile of a ladder usually is, so that a body can
/// stand at the top and climb down through it.
///
/// ```ignore
/// commands.spawn((
///     TileMap::from_csv(sheet, (32, 32), include_str!("level.csv"))?.with_solid(&[1, 2]),
///     TileKinds::new().one_way(&[3, 5]).ladder(&[4, 5]),
///     Transform::from_xyz(-320.0, 256.0, 0.0),
/// ));
/// ```
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct TileKinds {
    one_way: Bits,
    ladder: Bits,
}

impl Default for TileKinds {
    #[inline]
    fn default() -> TileKinds {
        TileKinds {
            one_way: [0; (MAX_TILE as usize + 1) / 32],
            ladder: [0; (MAX_TILE as usize + 1) / 32],
        }
    }
}

#[inline]
fn set_bit(bits: &mut Bits, tile: u16, on: bool) {
    // (Tile 0 is an empty cell: it is never anything.)
    if tile == 0 || tile > MAX_TILE {
        return;
    }
    let (word, bit) = (tile as usize / 32, 1 << (tile % 32));
    if on {
        bits[word] |= bit;
    } else {
        bits[word] &= !bit;
    }
}

#[inline]
fn bit(bits: &Bits, tile: u16) -> bool {
    tile <= MAX_TILE && bits[tile as usize / 32] >> (tile % 32) & 1 == 1
}

impl TileKinds {
    /// Nothing is a platform or a ladder yet.
    #[inline]
    pub fn new() -> TileKinds {
        TileKinds::default()
    }

    /// The same with these tile numbers as platforms that can be passed from below.
    #[inline]
    pub fn one_way(mut self, tiles: &[u16]) -> TileKinds {
        for tile in tiles {
            self.set_one_way(*tile, true);
        }
        self
    }

    /// The same with these tile numbers as ladders.
    #[inline]
    pub fn ladder(mut self, tiles: &[u16]) -> TileKinds {
        for tile in tiles {
            self.set_ladder(*tile, true);
        }
        self
    }

    /// Says whether tile number `tile` is a platform that can be passed from below.
    #[inline]
    pub fn set_one_way(&mut self, tile: u16, one_way: bool) {
        set_bit(&mut self.one_way, tile, one_way);
    }

    /// Says whether tile number `tile` is a ladder.
    #[inline]
    pub fn set_ladder(&mut self, tile: u16, ladder: bool) {
        set_bit(&mut self.ladder, tile, ladder);
    }

    #[inline]
    pub fn is_one_way(&self, tile: u16) -> bool {
        bit(&self.one_way, tile)
    }

    #[inline]
    pub fn is_ladder(&self, tile: u16) -> bool {
        bit(&self.ladder, tile)
    }
}

/// What a [`TileBody`] touches, written by the engine after each move. It is marked as
/// changed only when one of its fields is different, so `Changed<TileContact>` is the
/// moment something began or ended:
///
/// ```ignore
/// fn pictures(mut moved: Query<(&TileContact, &mut SpriteAnimation), Changed<TileContact>>) {
///     for (contact, mut animation) in &mut moved {
///         if contact.climbing {
///             animation.play(6, 7);
///         } else if !contact.floor {
///             animation.play(3, 3);
///         } else {
///             animation.play(0, 2);
///         }
///     }
/// }
/// ```
///
/// A side is touched when the body was stopped on it in this frame's move: `floor`
/// every frame it stands (gravity pulls it down), a wall while it pushes against it.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct TileContact {
    /// Stopped by a tile under it: it stands. (From above: stopped going down the screen.)
    pub floor: bool,
    /// Stopped by a tile over it.
    pub ceiling: bool,
    /// Stopped by a tile on its left.
    pub left: bool,
    /// Stopped by a tile on its right.
    pub right: bool,
    /// It stands, and there is no floor under its left edge: one more step to the left
    /// and it begins to fall off. For an enemy that turns round at the end of its
    /// platform. Always `false` in the air and from above.
    pub ledge_left: bool,
    /// The same under its right edge.
    pub ledge_right: bool,
    /// A ladder tile is within reach: behind its middle or its feet, or just under them.
    pub ladder: bool,
    /// It holds on to a ladder: gravity does not pull it, `wish.y` moves it up and down.
    pub climbing: bool,
    /// Seconds since it last stood on a floor, for coyote time.
    air: f32,
    /// Seconds a press of the jump button is still remembered.
    buffer: f32,
    /// It is on the way up of a jump that has not been cut short.
    jumped: bool,
    /// It has been moved at least once: what it touches now is news.
    seen: bool,
}

impl PartialEq for TileContact {
    /// By what a game can see: the eight public fields.
    #[inline]
    fn eq(&self, other: &TileContact) -> bool {
        self.sides() == other.sides()
    }
}

impl TileContact {
    #[inline]
    fn sides(&self) -> [bool; 8] {
        [
            self.floor,
            self.ceiling,
            self.left,
            self.right,
            self.ledge_left,
            self.ledge_right,
            self.ladder,
            self.climbing,
        ]
    }

    /// Stopped on any of its four sides.
    #[inline]
    pub fn any(&self) -> bool {
        self.floor || self.ceiling || self.left || self.right
    }

    /// Whether it was stopped on this side.
    #[inline]
    pub fn side(&self, side: TileSide) -> bool {
        match side {
            TileSide::Floor => self.floor,
            TileSide::Ceiling => self.ceiling,
            TileSide::Left => self.left,
            TileSide::Right => self.right,
        }
    }
}

/// A side of a [`TileBody`], as in [`TileContact`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TileSide {
    /// Under it (down the screen).
    Floor,
    /// Over it.
    Ceiling,
    Left,
    Right,
}

/// A [`TileBody`] with a [`Move2d`] left the floor (or a ladder) in a jump: on the frame
/// of the press, or later when the press was buffered.
///
/// The three messages of this module are made known when the first `TileBody` is added.
/// A game whose reading system can run before that adds them itself as well:
/// `app.add_message::<TileJumped>()`.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct TileJumped {
    pub entity: Entity,
}

/// A [`TileBody`] with gravity came down on a floor, from a jump or a fall. (Standing
/// where it was spawned is not a landing, and neither is climbing down a ladder to the
/// ground.)
///
/// ```ignore
/// fn dust(mut landed: MessageReader<TileLanded>, mut audio: ResMut<Audio>, sounds: Res<Sounds>) {
///     for landing in landed.read() {
///         if landing.speed > 500.0 {
///             audio.play(sounds.thud);
///         }
///     }
/// }
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct TileLanded {
    pub entity: Entity,
    /// How fast it was falling, in pixels a second.
    pub speed: f32,
}

/// A [`TileBody`] was stopped by a tile on a side it was not stopped on the frame
/// before. Sent once when it first touches, not every frame it stays there. A landing
/// is a bump on [`TileSide::Floor`] too.
///
/// ```ignore
/// // A brick hit from below breaks.
/// fn bricks(mut bumped: MessageReader<TileBumped>, mut maps: Query<&mut TileMap>) {
///     for bump in bumped.read() {
///         if bump.side == TileSide::Ceiling && bump.tile == BRICK {
///             if let Ok(mut map) = maps.get_mut(bump.map) {
///                 map.set_tile(bump.cell.0, bump.cell.1, 0);
///             }
///         }
///     }
/// }
/// ```
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct TileBumped {
    pub entity: Entity,
    /// The side of the body that met the tile.
    pub side: TileSide,
    /// The tile's number.
    pub tile: u16,
    /// The tile map entity and the tile's cell in it (column, row).
    pub map: Entity,
    pub cell: (u32, u32),
}

/// The tile that stopped a body: see [`sweep_tiles`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileHit {
    /// The side of the body that met the tile.
    pub side: TileSide,
    /// The tile's number, and its cell (column, row).
    pub tile: u16,
    pub cell: (u32, u32),
}

/// Where a box came to: see [`sweep_tiles`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileSweep {
    /// The box's centre after the move.
    pub centre: Vec2,
    /// What stopped it sideways, if anything did.
    pub wall: Option<TileHit>,
    /// What stopped it going up or down, if anything did.
    pub floor: Option<TileHit>,
}

/// Moves a box through a tile map, without the ECS: what the job does for each
/// [`TileBody`], for one map and one move.
///
/// The box is `half_size * 2` pixels large and centred on `centre` in the 2D world; `at`
/// is the map entity's `Transform`. It is moved by `motion` (pixels, y upwards), first
/// sideways and then up or down, each as far as the map's solid tiles allow. Going down
/// it is also stopped by the tiles `kinds` calls one-way, unless `pass_one_way`. A tile
/// the box already overlaps when it starts never stops it, so a box put inside a wall
/// can leave.
///
/// ```ignore
/// // Would a jump from here reach the ledge? Try it without moving anything.
/// let (map, map_at, kinds) = maps.single()?;
/// let up = sweep_tiles(map, Some(kinds), map_at, feet + Vec2::Y * 21.0, Vec2::new(12.0, 21.0), Vec2::Y * 77.0, false);
/// let blocked = up.floor.is_some();
/// ```
#[inline]
pub fn sweep_tiles(
    map: &TileMap,
    kinds: Option<&TileKinds>,
    at: &Transform,
    centre: Vec2,
    half_size: Vec2,
    motion: Vec2,
    pass_one_way: bool,
) -> TileSweep {
    let mut centre = centre;
    let wall;
    (centre.x, wall) = sweep_axis(map, kinds, at, centre, half_size, motion.x, false, true);
    let floor;
    (centre.y, floor) = sweep_axis(
        map,
        kinds,
        at,
        centre,
        half_size,
        motion.y,
        true,
        pass_one_way,
    );
    TileSweep {
        centre,
        wall,
        floor,
    }
}

/// One direction of [`sweep_tiles`]: where the box's centre comes to along x (or along
/// y, if `vertical`) when it is moved by `motion`, and the tile that stopped it. (The
/// place and not the distance: a box that is stopped stands exactly at the tile's edge,
/// with nothing lost to rounding.)
#[allow(clippy::too_many_arguments)]
#[inline]
fn sweep_axis(
    map: &TileMap,
    kinds: Option<&TileKinds>,
    at: &Transform,
    centre: Vec2,
    half_size: Vec2,
    motion: f32,
    vertical: bool,
    pass_one_way: bool,
) -> (f32, Option<TileHit>) {
    let free = if vertical { centre.y } else { centre.x } + motion;
    if motion == 0.0 || map.tile_size.0 == 0 || map.tile_size.1 == 0 {
        return (free, None);
    }
    // In the map's own pixels: from its top-left corner, x right and y down. `along` is
    // the direction of the move, `across` the other one.
    let local = [centre.x - at.translation.x, at.translation.y - centre.y];
    let half = [half_size.x, half_size.y];
    let tile = [map.tile_size.0 as f32, map.tile_size.1 as f32];
    let count = [map.columns() as i32, map.rows() as i32];
    let (along, across) = if vertical { (1, 0) } else { (0, 1) };
    let step = if vertical { -motion } else { motion };
    let sign = if step > 0.0 { 1 } else { -1 };
    // The cells the box reaches into across the move, not counting one it only touches.
    // (Beside the map there is nothing to meet.)
    let first = floor((local[across] - half[across] + SKIN) / tile[across]) as i32;
    let last = floor((local[across] + half[across] - SKIN) / tile[across]) as i32;
    let last = last.max(first);
    if last < 0 || first >= count[across] {
        return (free, None);
    }
    let (first, last) = (first.max(0), last.min(count[across] - 1));
    // The edge that leads, the cell it is in, and the cell it would come to.
    let lead = local[along] + sign as f32 * half[along];
    let inside = floor((lead - sign as f32 * SKIN) / tile[along]) as i32;
    let end = floor((lead + step + sign as f32 * SKIN) / tile[along]) as i32;
    // Every cell on the way, nearest first, as far as the map goes.
    let (mut cell, end) = if sign > 0 {
        ((inside + 1).max(0), end.min(count[along] - 1))
    } else {
        ((inside - 1).min(count[along] - 1), end.max(0))
    };
    while (sign > 0 && cell <= end) || (sign < 0 && cell >= end) {
        for other in first..=last {
            let (column, row) = if vertical {
                (other as u32, cell as u32)
            } else {
                (cell as u32, other as u32)
            };
            let number = map.tile(column, row);
            // A platform stops only what comes down on it from above: its row is
            // looked at only when the feet started over it.
            let stops = map.is_solid(number)
                || (vertical
                    && sign > 0
                    && !pass_one_way
                    && kinds.is_some_and(|kinds| kinds.is_one_way(number)));
            if stops {
                let edge = if sign > 0 { cell } else { cell + 1 } as f32 * tile[along];
                let stopped = edge - sign as f32 * half[along];
                let stopped = if vertical {
                    at.translation.y - stopped
                } else {
                    at.translation.x + stopped
                };
                let side = match (vertical, sign > 0) {
                    (false, true) => TileSide::Right,
                    (false, false) => TileSide::Left,
                    (true, true) => TileSide::Floor,
                    (true, false) => TileSide::Ceiling,
                };
                let hit = TileHit {
                    side,
                    tile: number,
                    cell: (column, row),
                };
                return (stopped, Some(hit));
            }
        }
        cell += sign;
    }
    (free, None)
}

/// The hooks do what `#[require(..)]` would: a body gets its [`TileContact`] and a
/// `Transform`, and a [`Move2d`] its body. (Written out because a `require` on a component of this module
/// made every game larger, with or without the component: `quads` by 10 KB on the web.
/// It changed how the compiler laid out code that all games share.)
#[inline]
fn embody(mut world: DeferredWorld, context: HookContext) {
    world
        .commands()
        .entity(context.entity)
        .insert_if_new(TileBody::default());
}

#[inline]
fn enlist(mut world: DeferredWorld, context: HookContext) {
    world
        .commands()
        .entity(context.entity)
        .insert_if_new((TileContact::default(), Transform::default()));
    jobs::enlist_first::<TileBody>(&mut world, jobs::MOVE, step);
    register_message::<TileJumped>(&mut world);
    register_message::<TileLanded>(&mut world);
    register_message::<TileBumped>(&mut world);
}

/// What the job reads of each body, and of each map.
type Body = (
    Entity,
    &'static TileBody,
    &'static Transform,
    &'static TileContact,
    Option<&'static Move2d>,
);
type Map = (
    Entity,
    &'static TileMap,
    &'static Transform,
    Option<&'static TileKinds>,
);

/// One body's frame, worked out and not yet written.
struct Moved {
    entity: Entity,
    body: TileBody,
    at: Vec2,
    contact: TileContact,
    jumped: bool,
    landed: Option<f32>,
    bumped: [Option<TileBumped>; 2],
}

/// What the job keeps between frames.
struct Tiles {
    bodies: QueryState<Body>,
    maps: QueryState<Map>,
    /// This frame's results, kept so that nothing is allocated per frame.
    moved: Vec<Moved>,
}

/// The maps a body moves on: the one it names, or all of them.
#[inline]
fn each_map<'w>(
    maps: &'w QueryState<Map>,
    world: &'w World,
    on: Option<Entity>,
    mut with: impl FnMut(Entity, &'w TileMap, &'w Transform, Option<&'w TileKinds>),
) {
    match on {
        Some(map) => {
            if let Ok((entity, map, at, kinds)) = maps.get_manual(world, map) {
                with(entity, map, at, kinds);
            }
        }
        None => {
            for (entity, map, at, kinds) in maps.iter_manual(world) {
                with(entity, map, at, kinds);
            }
        }
    }
}

/// `from` brought nearer to `to` by at most `by` (all of the way if `by` is not above
/// zero).
#[inline]
fn approach(from: f32, to: f32, by: f32) -> f32 {
    if by <= 0.0 || (to - from).abs() <= by {
        to
    } else if to > from {
        from + by
    } else {
        from - by
    }
}

/// The job: every [`TileBody`] is worked out against the maps as the game left them,
/// then written (only what changed, so `Changed<..>` means it).
#[inline]
fn step(world: &mut World, state: &mut State, delta: Duration) {
    let seconds = delta.as_secs_f32();
    // A stopped clock: nothing moves, and a jump asked for waits.
    if seconds <= 0.0 {
        return;
    }
    let state = state.get_or_insert_with(|| {
        Box::new(Tiles {
            bodies: world.query(),
            maps: world.query(),
            moved: Vec::new(),
        })
    });
    let Some(Tiles {
        bodies,
        maps,
        moved,
    }) = state.downcast_mut::<Tiles>()
    else {
        return;
    };
    maps.update_archetypes(world);
    let (world_ref, maps) = (&*world, &*maps);
    moved.clear();
    for (entity, body, transform, was, intent) in bodies.iter(world_ref) {
        let (mut body, mut contact) = (*body, *was);
        let mut at = transform.translation.truncate();
        let half = body.half_size;
        let top_down = body.is_top_down();
        // Is there a tile of some kind at a point of the world?
        let mut any_map = false;
        each_map(maps, world_ref, body.on, |_, _, _, _| any_map = true);
        if !any_map {
            continue;
        }
        let ladder_at = |point: Vec2| {
            let mut found = false;
            each_map(maps, world_ref, body.on, |_, map, map_at, kinds| {
                found |= kinds.is_some_and(|kinds| kinds.is_ladder(map.tile_at(map_at, point)));
            });
            found
        };
        let stands_at = |point: Vec2| {
            let mut found = false;
            each_map(maps, world_ref, body.on, |_, map, map_at, kinds| {
                let tile = map.tile_at(map_at, point);
                found |= map.is_solid(tile) || kinds.is_some_and(|kinds| kinds.is_one_way(tile));
            });
            found
        };

        // What it wants, into its velocity.
        let mut jumped = false;
        let mut pass_one_way = false;
        (contact.ladder, contact.ledge_left, contact.ledge_right) = (false, false, false);
        if let Some(intent) = intent {
            let wish = intent.wish.clamp_length_max(1.0);
            let gain = intent.acceleration * seconds;
            if top_down {
                body.velocity.x = approach(body.velocity.x, wish.x * intent.speed, gain);
                body.velocity.y = approach(body.velocity.y, wish.y * intent.speed, gain);
                contact.climbing = false;
            } else {
                body.velocity.x = approach(body.velocity.x, wish.x * intent.speed, gain);
                // Ladders: behind the middle or just above the feet, or just under them.
                if intent.climb_speed > 0.0 {
                    let feet = at - Vec2::Y * half.y;
                    let behind = ladder_at(at) || ladder_at(feet + Vec2::Y);
                    let under = ladder_at(feet - Vec2::Y);
                    contact.ladder = behind || under;
                    if contact.climbing {
                        // Let go where the ladder ends, and on the ground.
                        contact.climbing = contact.ladder && !(was.floor && wish.y <= 0.0);
                    } else {
                        contact.climbing = (wish.y > 0.3 && behind) || (wish.y < -0.3 && under);
                    }
                } else {
                    contact.climbing = false;
                }
                // The jump: a press is remembered, and a floor too.
                if intent.jump {
                    contact.buffer = intent.jump_buffer.max(0.0);
                }
                let can = was.floor || contact.climbing || contact.air <= intent.coyote;
                if (intent.jump || contact.buffer > 0.0) && can && contact.seen {
                    body.velocity.y = intent.jump_speed;
                    (contact.jumped, contact.climbing, contact.buffer) = (true, false, 0.0);
                    // No second one out of the same coyote time.
                    contact.air = f32::INFINITY;
                    jumped = true;
                }
                contact.buffer = (contact.buffer - seconds).max(0.0);
                if contact.climbing {
                    body.velocity.y = wish.y * intent.climb_speed;
                    contact.jumped = false;
                } else if was.climbing && !jumped {
                    // Off the ladder's end. At its top, a tile to stand on is just
                    // under the feet: step down on to it in this same frame, so that
                    // it never hangs in the air there. Anywhere else it falls.
                    let reach = intent.climb_speed * seconds + 2.0;
                    let feet = at - Vec2::Y * half.y;
                    body.velocity.y = if wish.y > 0.0 && stands_at(feet - Vec2::Y * reach) {
                        -reach / seconds
                    } else {
                        body.velocity.y.min(0.0)
                    };
                } else if contact.jumped {
                    // The way up of a jump: cut short, once, when the button is let
                    // go. (Once: a spring that throws it up later is not cut.)
                    if body.velocity.y <= 0.0 {
                        contact.jumped = false;
                    } else if intent.variable_jump && !(intent.jump_held || intent.jump) {
                        body.velocity.y = body.velocity.y.min(intent.jump_speed * intent.jump_cut);
                        contact.jumped = false;
                    }
                }
                pass_one_way = intent.drop_through || contact.climbing;
            }
        } else {
            contact.climbing = false;
        }
        if !top_down && !contact.climbing {
            body.velocity.y = (body.velocity.y - body.gravity * seconds).max(-body.max_fall);
        }
        let falling = -body.velocity.y;

        // The move: sideways, then up or down; on every map, the nearest tile counts.
        let mut hits: [Option<(Entity, TileHit)>; 2] = [None, None];
        for vertical in [false, true] {
            let (from, speed) = if vertical {
                (at.y, body.velocity.y)
            } else {
                (at.x, body.velocity.x)
            };
            let wanted = speed * seconds;
            let mut to = from + wanted;
            let mut nearest = None;
            each_map(
                maps,
                world_ref,
                body.on,
                |map_entity, map, map_at, kinds| {
                    let (can, hit) =
                        sweep_axis(map, kinds, map_at, at, half, wanted, vertical, pass_one_way);
                    if let Some(hit) = hit
                        && (nearest.is_none() || (can - from).abs() < (to - from).abs())
                    {
                        (to, nearest) = (can, Some((map_entity, hit)));
                    }
                },
            );
            if vertical {
                at.y = to;
            } else {
                at.x = to;
            }
            if nearest.is_some() {
                if vertical {
                    body.velocity.y = 0.0;
                } else {
                    body.velocity.x = 0.0;
                }
            }
            hits[vertical as usize] = nearest;
        }
        let touched = |side: TileSide| hits.iter().flatten().any(|(_, hit)| hit.side == side);
        contact.floor = touched(TileSide::Floor);
        contact.ceiling = touched(TileSide::Ceiling);
        contact.left = touched(TileSide::Left);
        contact.right = touched(TileSide::Right);
        if contact.floor {
            (contact.air, contact.jumped) = (0.0, false);
            if !top_down {
                // Is there floor under each edge? (A pixel in from it: an edge that
                // only touches the end of the floor is still on it.)
                let reach = (half.x - 1.0).max(0.0);
                let under = at - Vec2::Y * (half.y + 1.0);
                contact.ledge_left = !stands_at(under - Vec2::X * reach);
                contact.ledge_right = !stands_at(under + Vec2::X * reach);
            }
        } else if !contact.seen {
            // Put into the air: it has left no floor, and has no coyote time.
            contact.air = f32::INFINITY;
        } else if !contact.climbing {
            contact.air += seconds;
        } else {
            contact.air = 0.0;
        }
        // What is new this frame is told. (Nothing on the first frame: where it was
        // put is not news.)
        let mut bumped = [None, None];
        let mut landed = None;
        if contact.seen {
            for (slot, hit) in bumped.iter_mut().zip(hits) {
                if let Some((map, hit)) = hit
                    && !was.side(hit.side)
                {
                    *slot = Some(TileBumped {
                        entity,
                        side: hit.side,
                        tile: hit.tile,
                        map,
                        cell: hit.cell,
                    });
                }
            }
            if contact.floor && !was.floor && !was.climbing && !top_down {
                landed = Some(falling.max(0.0));
            }
        }
        contact.seen = true;
        moved.push(Moved {
            entity,
            body,
            at,
            contact,
            jumped,
            landed,
            bumped,
        });
    }
    for step in moved.drain(..) {
        let Ok(mut entity) = world.get_entity_mut(step.entity) else {
            continue;
        };
        if let Some(mut body) = entity.get_mut::<TileBody>()
            && *body != step.body
        {
            *body = step.body;
        }
        if let Some(mut at) = entity.get_mut::<Transform>()
            && at.translation.truncate() != step.at
        {
            (at.translation.x, at.translation.y) = (step.at.x, step.at.y);
        }
        if let Some(mut contact) = entity.get_mut::<TileContact>() {
            if *contact != step.contact {
                *contact = step.contact;
            } else {
                // The timers behind it are the engine's own: not a change to tell.
                *contact.bypass_change_detection() = step.contact;
            }
        }
        // Taken, and not marked as changed: the game wrote the intent, not the engine.
        if let Some(mut intent) = entity.get_mut::<Move2d>()
            && intent.jump
        {
            intent.bypass_change_detection().jump = false;
        }
        let entity = step.entity;
        if step.jumped {
            world.write_message(TileJumped { entity });
        }
        if let Some(speed) = step.landed {
            world.write_message(TileLanded { entity, speed });
        }
        for bump in step.bumped.into_iter().flatten() {
            world.write_message(bump);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::TextureId;
    use crate::sheet::SpriteSheet;
    use alloc::vec;
    use bevy_app::App;
    use bevy_ecs::message::Messages;

    /// The seconds of a test frame.
    const FRAME: f32 = 0.02;
    /// Tile numbers: stone, a platform, a ladder, a ladder's top (a platform too).
    const STONE: u16 = 1;
    const PLANK: u16 = 2;
    const LADDER: u16 = 3;
    const LADDER_TOP: u16 = 4;

    /// Twelve columns by eight rows of 16-pixel tiles, its corner at (0, 128), so that
    /// the world's x is the map's and the floor's top is at y = 16:
    /// ```text
    /// row 0  # . . . . . . . . . . #
    /// row 1  # . . . . . . . . . . #
    /// row 2  # . . . . . . . . . . #
    /// row 3  # . . = = . . . T # # #     = plank, T ladder top
    /// row 4  # . . . . . . . H . . #     H ladder
    /// row 5  # . . . . . . . H . . #
    /// row 6  # . . . . . . . H . . #
    /// row 7  # # # # # # . # # # # #     a pit in column 6
    /// ```
    fn level() -> (TileMap, TileKinds, Transform) {
        let sheet = SpriteSheet::grid(TextureId::for_tests(0), 16, 16, 4, 4);
        let mut map = TileMap::new(sheet, (16, 16), 12, 8).with_solid(&[STONE]);
        for row in 0..8 {
            map.set_tile(0, row, STONE);
            map.set_tile(11, row, STONE);
        }
        for column in 0..12 {
            if column != 6 {
                map.set_tile(column, 7, STONE);
            }
        }
        map.set_tile(3, 3, PLANK);
        map.set_tile(4, 3, PLANK);
        map.set_tile(8, 3, LADDER_TOP);
        map.set_tile(9, 3, STONE);
        map.set_tile(10, 3, STONE);
        for row in 4..7 {
            map.set_tile(8, row, LADDER);
        }
        let kinds = TileKinds::new()
            .one_way(&[PLANK, LADDER_TOP])
            .ladder(&[LADDER, LADDER_TOP]);
        (map, kinds, Transform::from_xyz(0.0, 128.0, 0.0))
    }

    /// The floor's top, and half of the usual body.
    const FLOOR: f32 = 16.0;
    const HALF: Vec2 = Vec2::new(6.0, 6.0);

    /// The plugin's part, with a clock that moves 20 ms a frame, and the level.
    fn app() -> (App, Entity) {
        use bevy_app::PostUpdate;
        crate::time::install();
        let mut app = App::new();
        app.add_plugins(bevy_time::TimePlugin)
            .insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(20),
            ))
            .init_resource::<jobs::Jobs>()
            .add_systems(PostUpdate, jobs::run);
        let map = app.world_mut().spawn(level()).id();
        // The first update has no time in it: the clock starts here.
        app.update();
        (app, map)
    }

    fn frames(app: &mut App, count: u32) {
        for _ in 0..count {
            app.update();
        }
    }

    /// A body with a `Move2d`, its middle at (x, y).
    fn hero(app: &mut App, x: f32, y: f32) -> Entity {
        let body = TileBody::new(HALF);
        let at = Transform::from_xyz(x, y, 3.0);
        app.world_mut().spawn((Move2d::default(), body, at)).id()
    }

    /// Standing on the floor at x, after two frames.
    fn standing(app: &mut App, x: f32) -> Entity {
        let hero = hero(app, x, FLOOR + HALF.y);
        frames(app, 2);
        hero
    }

    fn at(app: &App, entity: Entity) -> Vec2 {
        let at = app.world().get::<Transform>(entity).unwrap().translation;
        at.truncate()
    }

    fn contact(app: &App, entity: Entity) -> TileContact {
        *app.world().get::<TileContact>(entity).unwrap()
    }

    fn intent(app: &mut App, entity: Entity) -> Mut<'_, Move2d> {
        app.world_mut().get_mut::<Move2d>(entity).unwrap()
    }

    fn body(app: &mut App, entity: Entity) -> Mut<'_, TileBody> {
        app.world_mut().get_mut::<TileBody>(entity).unwrap()
    }

    fn count<M: Message>(app: &mut App) -> usize {
        app.world_mut()
            .resource_mut::<Messages<M>>()
            .drain()
            .count()
    }

    /// Runs frames and gathers the messages of each (they are kept two frames only).
    fn gather<M: Message>(app: &mut App, count: u32) -> Vec<M> {
        let mut all = Vec::new();
        for _ in 0..count {
            app.update();
            all.extend(app.world_mut().resource_mut::<Messages<M>>().drain());
        }
        all
    }

    /// Runs until the body stands again; the highest its middle was, and the frames.
    fn until_landed(app: &mut App, entity: Entity) -> (f32, u32) {
        let mut top = at(app, entity).y;
        for frame in 1..200 {
            app.update();
            top = top.max(at(app, entity).y);
            if contact(app, entity).floor {
                return (top, frame);
            }
        }
        panic!("never landed");
    }

    #[test]
    fn kinds_are_bits_per_tile_number() {
        let mut kinds = TileKinds::new().one_way(&[2, 1023]).ladder(&[3, 2]);
        assert!(kinds.is_one_way(2) && kinds.is_one_way(1023) && !kinds.is_one_way(3));
        assert!(kinds.is_ladder(2) && kinds.is_ladder(3) && !kinds.is_ladder(1023));
        kinds.set_one_way(2, false);
        assert!(!kinds.is_one_way(2) && kinds.is_ladder(2));
        // An empty cell is never anything, and numbers past the last are ignored.
        kinds.set_ladder(0, true);
        kinds.set_one_way(5000, true);
        assert!(!kinds.is_ladder(0) && !kinds.is_one_way(5000));
        assert_eq!(TileKinds::new(), TileKinds::default());
    }

    #[test]
    fn a_sweep_stops_at_the_first_solid_tile_however_long() {
        let (map, kinds, map_at) = level();
        let sweep = |centre: Vec2, motion: Vec2| {
            sweep_tiles(&map, Some(&kinds), &map_at, centre, HALF, motion, false)
        };
        // Free: all of the way.
        let free = sweep(Vec2::new(40.0, 40.0), Vec2::new(20.0, 10.0));
        assert_eq!(free.centre, Vec2::new(60.0, 50.0));
        assert!(free.wall.is_none() && free.floor.is_none());
        // A thousand pixels to the right: stopped at the wall in column 11 (x = 176).
        let right = sweep(Vec2::new(40.0, 40.0), Vec2::new(1000.0, 0.0));
        assert_eq!(right.centre, Vec2::new(176.0 - HALF.x, 40.0));
        let wall = right.wall.unwrap();
        assert_eq!(
            (wall.side, wall.tile, wall.cell),
            (TileSide::Right, STONE, (11, 5))
        );
        // To the left: column 0 ends at x = 16.
        let left = sweep(Vec2::new(40.0, 40.0), Vec2::new(-1000.0, 0.0));
        assert_eq!(left.centre.x, 16.0 + HALF.x);
        assert_eq!(left.wall.unwrap().side, TileSide::Left);
        // Down: the floor. Up: out of the map, where nothing is.
        let down = sweep(Vec2::new(40.0, 40.0), Vec2::new(0.0, -1000.0));
        assert_eq!(down.centre.y, FLOOR + HALF.y);
        assert_eq!(down.floor.unwrap().side, TileSide::Floor);
        let up = sweep(Vec2::new(40.0, 40.0), Vec2::new(0.0, 1000.0));
        assert_eq!(up.centre.y, 1040.0);
        // Under the stone of row 3 (its underside is at y = 64).
        let up = sweep(Vec2::new(152.0, 30.0), Vec2::new(0.0, 500.0));
        assert_eq!(up.centre.y, 64.0 - HALF.y);
        assert_eq!(up.floor.unwrap().side, TileSide::Ceiling);
        // Sideways first, then down: into the corner.
        let corner = sweep(Vec2::new(40.0, 40.0), Vec2::new(-500.0, -500.0));
        assert_eq!(corner.centre, Vec2::new(16.0 + HALF.x, FLOOR + HALF.y));
        assert!(corner.wall.is_some() && corner.floor.is_some());
    }

    #[test]
    fn standing_on_a_floor_it_slides_along_it_and_touching_is_not_hitting() {
        let (map, kinds, map_at) = level();
        let stand = Vec2::new(40.0, FLOOR + HALF.y);
        let along = sweep_tiles(
            &map,
            Some(&kinds),
            &map_at,
            stand,
            HALF,
            Vec2::new(30.0, -0.4),
            false,
        );
        assert_eq!(along.centre, Vec2::new(70.0, FLOOR + HALF.y));
        assert!(along.wall.is_none() && along.floor.is_some());
        // Flush against the left wall and moving up: the wall is only touched.
        let flush = Vec2::new(16.0 + HALF.x, 40.0);
        let up = sweep_tiles(&map, None, &map_at, flush, HALF, Vec2::Y * 20.0, false);
        assert_eq!(up.centre.y, 60.0);
        // A box that starts inside a wall can leave it.
        let inside = sweep_tiles(
            &map,
            None,
            &map_at,
            Vec2::new(10.0, 40.0),
            HALF,
            Vec2::X * 20.0,
            false,
        );
        assert_eq!(inside.centre.x, 30.0);
    }

    #[test]
    fn a_platform_stops_only_what_comes_down_on_it() {
        let (map, kinds, map_at) = level();
        // The plank is row 3 of columns 3 and 4: x 48..80, top at y = 80.
        let sweep = |centre: Vec2, motion: Vec2, pass: bool| {
            sweep_tiles(&map, Some(&kinds), &map_at, centre, HALF, motion, pass)
        };
        let from_below = sweep(Vec2::new(64.0, 40.0), Vec2::Y * 60.0, false);
        assert_eq!(from_below.centre.y, 100.0);
        let from_the_side = sweep(Vec2::new(30.0, 72.0), Vec2::X * 60.0, false);
        assert_eq!(from_the_side.centre.x, 90.0);
        let from_above = sweep(Vec2::new(64.0, 100.0), Vec2::Y * -60.0, false);
        assert_eq!(from_above.centre.y, 80.0 + HALF.y);
        assert_eq!(from_above.floor.unwrap().tile, PLANK);
        // Half way through it, it falls on; and told to pass, it passes.
        let half_way = sweep(Vec2::new(64.0, 82.0), Vec2::Y * -30.0, false);
        assert_eq!(half_way.centre.y, 52.0);
        let passing = sweep(Vec2::new(64.0, 100.0), Vec2::Y * -60.0, true);
        assert_eq!(passing.centre.y, 40.0);
        // Without kinds the plank is nothing at all.
        let plain = sweep_tiles(
            &map,
            None,
            &map_at,
            Vec2::new(64.0, 100.0),
            HALF,
            Vec2::Y * -60.0,
            false,
        );
        assert_eq!(plain.centre.y, 40.0);
    }

    #[test]
    fn a_body_alone_falls_lands_and_tells_once() {
        let (mut app, map) = app();
        let crate_ = app
            .world_mut()
            .spawn((TileBody::new(HALF), Transform::from_xyz(40.0, 60.0, 5.0)))
            .id();
        frames(&mut app, 1);
        assert!(at(&app, crate_).y < 60.0 && !contact(&app, crate_).floor);
        let (_, taken) = until_landed(&mut app, crate_);
        assert!(taken > 5, "{taken}");
        assert_eq!(at(&app, crate_), Vec2::new(40.0, FLOOR + HALF.y));
        assert_eq!(body(&mut app, crate_).velocity, Vec2::ZERO);
        // The layer is the game's.
        let z = app.world().get::<Transform>(crate_).unwrap().translation.z;
        assert_eq!(z, 5.0);
        let landings: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<TileLanded>>()
            .drain()
            .collect();
        assert_eq!(landings.len(), 1);
        // 38 pixels down under 1200 px/s²: about 300 px/s.
        assert!(
            (landings[0].speed - 300.0).abs() < 30.0,
            "{:?}",
            landings[0]
        );
        let bumps: Vec<_> = app
            .world_mut()
            .resource_mut::<Messages<TileBumped>>()
            .drain()
            .collect();
        assert_eq!(
            bumps,
            vec![TileBumped {
                entity: crate_,
                side: TileSide::Floor,
                tile: STONE,
                map,
                cell: (2, 7),
            }]
        );
        // Lying there: no more messages, and the contact is not marked as changed.
        frames(&mut app, 2);
        let last_change = |app: &App| {
            let entity = app.world().entity(crate_);
            entity.get_ref::<TileContact>().unwrap().last_changed()
        };
        let before = last_change(&app);
        frames(&mut app, 5);
        assert_eq!(last_change(&app), before);
        assert_eq!(count::<TileLanded>(&mut app), 0);
        assert_eq!(count::<TileBumped>(&mut app), 0);
        assert!(contact(&app, crate_).floor);
    }

    #[test]
    fn standing_where_it_was_spawned_is_not_a_landing() {
        let (mut app, _) = app();
        let hero = standing(&mut app, 40.0);
        frames(&mut app, 3);
        assert!(contact(&app, hero).floor);
        assert_eq!(at(&app, hero), Vec2::new(40.0, FLOOR + HALF.y));
        assert_eq!(count::<TileLanded>(&mut app), 0);
        assert_eq!(count::<TileBumped>(&mut app), 0);
    }

    #[test]
    fn it_walks_at_its_speed_and_stops_at_a_wall() {
        let (mut app, _) = app();
        let hero = standing(&mut app, 40.0);
        intent(&mut app, hero).wish = Vec2::new(-0.5, 0.0);
        frames(&mut app, 10);
        // Ten frames at half of 150 px/s to the left.
        assert!((at(&app, hero).x - (40.0 - 75.0 * 10.0 * FRAME)).abs() < 0.01);
        assert!(!contact(&app, hero).left);
        intent(&mut app, hero).wish = Vec2::new(-3.0, 0.0);
        let bumps = gather::<TileBumped>(&mut app, 10);
        assert_eq!(at(&app, hero), Vec2::new(16.0 + HALF.x, FLOOR + HALF.y));
        let touching = contact(&app, hero);
        assert!(touching.left && touching.floor && !touching.right && touching.any());
        // Told once, when it first touched.
        assert_eq!(bumps.len(), 1);
        assert_eq!((bumps[0].side, bumps[0].cell), (TileSide::Left, (0, 6)));
        // Letting go: the wall is no longer pushed against.
        intent(&mut app, hero).stop();
        frames(&mut app, 1);
        assert!(!contact(&app, hero).left);
    }

    #[test]
    fn a_fast_body_does_not_pass_through_a_wall_one_tile_thick() {
        let (mut app, _) = app();
        let shot = TileBody {
            velocity: Vec2::new(40_000.0, 0.0),
            ..TileBody::top_down(Vec2::splat(2.0))
        };
        // 800 pixels a frame, at a wall 16 pixels thick.
        let shot = app
            .world_mut()
            .spawn((shot, Transform::from_xyz(40.0, 100.0, 0.0)))
            .id();
        frames(&mut app, 1);
        assert_eq!(at(&app, shot), Vec2::new(176.0 - 2.0, 100.0));
        assert!(contact(&app, shot).right);
        assert_eq!(body(&mut app, shot).velocity, Vec2::ZERO);
        // And one falling at any speed does not pass through the floor.
        let stone = TileBody {
            velocity: Vec2::new(0.0, -90_000.0),
            ..TileBody::new(HALF).falling(1200.0, f32::INFINITY)
        };
        let stone = app
            .world_mut()
            .spawn((stone, Transform::from_xyz(40.0, 100.0, 0.0)))
            .id();
        frames(&mut app, 1);
        assert_eq!(at(&app, stone).y, FLOOR + HALF.y);
    }

    #[test]
    fn a_jump_is_taken_told_and_as_high_as_it_says() {
        let (mut app, _) = app();
        let hero = standing(&mut app, 40.0);
        intent(&mut app, hero).jump = true;
        frames(&mut app, 1);
        assert!(!intent(&mut app, hero).jump);
        assert!(!contact(&app, hero).floor && body(&mut app, hero).velocity.y > 0.0);
        assert_eq!(count::<TileJumped>(&mut app), 1);
        // Asked for again in the air, past the buffer's time: taken, and no jump.
        frames(&mut app, 10);
        intent(&mut app, hero).jump = true;
        intent(&mut app, hero).jump_buffer = 0.0;
        frames(&mut app, 1);
        assert!(!intent(&mut app, hero).jump);
        assert_eq!(count::<TileJumped>(&mut app), 0);
        let (top, _) = until_landed(&mut app, hero);
        let height = intent(&mut app, hero).jump_height(1200.0);
        assert!((height - 77.0).abs() < 0.1);
        let rose = top - (FLOOR + HALF.y);
        assert!(rose > height - 6.0 && rose <= height, "{rose} of {height}");
        assert_eq!(count::<TileLanded>(&mut app), 1);
    }

    #[test]
    fn the_fall_has_a_fastest_speed() {
        let (mut app, _) = app();
        let hero = hero(&mut app, 40.0, 100.0);
        body(&mut app, hero).max_fall = 50.0;
        frames(&mut app, 10);
        assert_eq!(body(&mut app, hero).velocity.y, -50.0);
    }

    #[test]
    fn coyote_time_allows_one_jump_just_after_the_edge() {
        // The pit is column 6 (x 96..112). Walking right from x = 80 the body leaves
        // the floor when its left edge passes x = 96.
        let run = |coyote: f32, late: u32| {
            let (mut app, _) = app();
            let hero = standing(&mut app, 80.0);
            let mut wants = intent(&mut app, hero);
            (wants.wish, wants.coyote, wants.jump_buffer) = (Vec2::X, coyote, 0.0);
            for _ in 0..200 {
                app.update();
                if !contact(&app, hero).floor {
                    break;
                }
            }
            assert!(at(&app, hero).x > 96.0 + HALF.x);
            frames(&mut app, late);
            intent(&mut app, hero).jump = true;
            frames(&mut app, 1);
            let jumped = count::<TileJumped>(&mut app);
            // No second jump from the same time.
            intent(&mut app, hero).jump = true;
            frames(&mut app, 1);
            (jumped, count::<TileJumped>(&mut app))
        };
        assert_eq!(run(0.1, 2), (1, 0));
        // Too late, and without any coyote time.
        assert_eq!(run(0.1, 6), (0, 0));
        assert_eq!(run(0.0, 0), (0, 0));
    }

    #[test]
    fn a_jump_pressed_just_before_landing_is_made_on_landing() {
        let run = |buffer: f32, early: u32| {
            let (mut app, _) = app();
            let hero = standing(&mut app, 40.0);
            intent(&mut app, hero).jump_buffer = buffer;
            intent(&mut app, hero).jump = true;
            frames(&mut app, 1);
            assert_eq!(count::<TileJumped>(&mut app), 1);
            // A first jump to see how many frames one takes; in the second, the
            // button is pressed `early` frames before it ends.
            let (_, length) = until_landed(&mut app, hero);
            frames(&mut app, 3);
            intent(&mut app, hero).jump = true;
            frames(&mut app, 1);
            assert_eq!(count::<TileJumped>(&mut app), 1);
            for frame in 1..length {
                if frame == length - early {
                    intent(&mut app, hero).jump = true;
                }
                app.update();
                assert!(!contact(&app, hero).floor);
            }
            app.update();
            assert!(contact(&app, hero).floor);
            assert_eq!(count::<TileJumped>(&mut app), 0);
            frames(&mut app, 1);
            count::<TileJumped>(&mut app)
        };
        assert_eq!(run(0.1, 3), 1);
        assert_eq!(run(0.1, 8), 0);
        assert_eq!(run(0.0, 1), 0);
    }

    #[test]
    fn letting_go_of_the_button_cuts_a_variable_jump_short() {
        let run = |variable: bool, held: u32| {
            let (mut app, _) = app();
            let hero = standing(&mut app, 40.0);
            let mut wants = intent(&mut app, hero);
            (wants.variable_jump, wants.jump, wants.jump_held) = (variable, true, true);
            let mut top = 0.0f32;
            for frame in 0..60 {
                if frame == held {
                    intent(&mut app, hero).jump_held = false;
                }
                app.update();
                top = top.max(at(&app, hero).y);
            }
            assert!(contact(&app, hero).floor);
            top - (FLOOR + HALF.y)
        };
        let (full, tap, half) = (run(true, 40), run(true, 1), run(true, 8));
        assert!(full > 70.0, "{full}");
        assert!(tap < 0.35 * full, "{tap} of {full}");
        assert!(half > tap + 10.0 && half < full - 10.0, "{half}");
        // Without it the button's length does not matter.
        assert_eq!(run(false, 1), full);
    }

    #[test]
    fn a_platform_is_passed_from_below_stood_on_and_dropped_through() {
        let (mut app, _) = app();
        // Under the plank (x 48..80, top at y = 80), a jump of 77 pixels from y = 16.
        let hero = standing(&mut app, 64.0);
        intent(&mut app, hero).jump = true;
        let (top, _) = until_landed(&mut app, hero);
        assert!(top > 80.0 + HALF.y, "{top}");
        assert_eq!(at(&app, hero).y, 80.0 + HALF.y);
        assert!(!contact(&app, hero).ceiling);
        // Its edges: the plank ends under neither while it is in the middle.
        let on_it = contact(&app, hero);
        assert!(!on_it.ledge_left && !on_it.ledge_right);
        frames(&mut app, 5);
        assert_eq!(at(&app, hero).y, 80.0 + HALF.y);
        // Down through it.
        intent(&mut app, hero).drop_through = true;
        frames(&mut app, 3);
        assert!(at(&app, hero).y < 80.0 + HALF.y);
        intent(&mut app, hero).drop_through = false;
        until_landed(&mut app, hero);
        assert_eq!(at(&app, hero).y, FLOOR + HALF.y);
    }

    #[test]
    fn a_ledge_is_seen_under_the_edge_that_hangs_over_it() {
        let (mut app, _) = app();
        // The plank's right end is x = 80.
        let hero = hero(&mut app, 70.0, 80.0 + HALF.y);
        frames(&mut app, 2);
        let safe = contact(&app, hero);
        assert!(safe.floor && !safe.ledge_right && !safe.ledge_left);
        let mut wants = intent(&mut app, hero);
        (wants.wish, wants.speed) = (Vec2::X, 50.0);
        let mut seen_at = None;
        for _ in 0..20 {
            app.update();
            if contact(&app, hero).ledge_right {
                seen_at = Some(at(&app, hero).x);
                break;
            }
        }
        // As soon as its right edge is more than a pixel past the end, and still on it.
        let x = seen_at.expect("no ledge seen");
        assert!(x + HALF.x > 80.99 && x + HALF.x < 82.01, "{x}");
        assert!(contact(&app, hero).floor && !contact(&app, hero).ledge_left);
    }

    #[test]
    fn a_ladder_is_climbed_stood_on_and_climbed_down() {
        let (mut app, _) = app();
        // The ladder is column 8 (x 128..144), rows 3 to 6: y 16 up to 80.
        let hero = standing(&mut app, 136.0);
        let reach = contact(&app, hero);
        assert!(reach.ladder && !reach.climbing);
        intent(&mut app, hero).wish = Vec2::Y;
        frames(&mut app, 10);
        // Ten frames at 90 px/s, the first of them spent taking hold... all ten move.
        assert!(contact(&app, hero).climbing);
        assert!((at(&app, hero).y - (FLOOR + HALF.y + 18.0)).abs() < 0.01);
        // Hanging still: no gravity.
        intent(&mut app, hero).wish = Vec2::ZERO;
        let hung = at(&app, hero);
        frames(&mut app, 10);
        assert_eq!(at(&app, hero), hung);
        assert_eq!(count::<TileLanded>(&mut app), 0);
        // To the top, where it stands on the ladder's last tile.
        intent(&mut app, hero).wish = Vec2::Y;
        let mut in_the_air = 0;
        for _ in 0..60 {
            app.update();
            let now = contact(&app, hero);
            in_the_air += (!now.floor && !now.climbing) as u32;
            // (Messages are kept two frames: counted as they come.)
            assert_eq!(count::<TileLanded>(&mut app), 0);
        }
        // Stepping off the top it never hangs in the air.
        assert_eq!(in_the_air, 0);
        let on_top = contact(&app, hero);
        assert!(on_top.floor && !on_top.climbing, "{on_top:?}");
        assert_eq!(at(&app, hero).y, 80.0 + HALF.y);
        assert_eq!(count::<TileLanded>(&mut app), 0);
        // Down again, through the top, to the ground, where it lets go.
        intent(&mut app, hero).wish = Vec2::NEG_Y;
        frames(&mut app, 5);
        assert!(contact(&app, hero).climbing && at(&app, hero).y < 80.0 + HALF.y);
        frames(&mut app, 60);
        let down = contact(&app, hero);
        assert!(down.floor && !down.climbing);
        assert_eq!(at(&app, hero).y, FLOOR + HALF.y);
        // A jump lets go of the ladder.
        intent(&mut app, hero).wish = Vec2::Y;
        frames(&mut app, 10);
        intent(&mut app, hero).wish = Vec2::ZERO;
        intent(&mut app, hero).jump = true;
        frames(&mut app, 1);
        assert!(!contact(&app, hero).climbing && body(&mut app, hero).velocity.y > 300.0);
    }

    #[test]
    fn from_above_it_moves_both_ways_and_stops_at_walls() {
        let (mut app, _) = app();
        let body = TileBody::top_down(HALF);
        let at_start = Transform::from_xyz(40.0, 40.0, 0.0);
        let hero = app
            .world_mut()
            .spawn((Move2d::default(), body, at_start))
            .id();
        frames(&mut app, 5);
        // Nothing falls.
        assert_eq!(at(&app, hero), Vec2::new(40.0, 40.0));
        intent(&mut app, hero).wish = Vec2::new(1.0, 1.0);
        frames(&mut app, 10);
        // A stick pushed into the corner is no faster: 150 px/s along the diagonal.
        let moved = at(&app, hero) - Vec2::new(40.0, 40.0);
        assert!((moved.length() - 30.0).abs() < 0.01, "{moved:?}");
        assert!((moved.x - moved.y).abs() < 0.001);
        // A jump is nothing here.
        intent(&mut app, hero).jump = true;
        frames(&mut app, 1);
        assert_eq!(count::<TileJumped>(&mut app), 0);
        // Down the screen to the floor, and along it: it slides.
        intent(&mut app, hero).wish = Vec2::new(-1.0, -1.0);
        let bumps = gather::<TileBumped>(&mut app, 60);
        assert_eq!(at(&app, hero), Vec2::new(16.0 + HALF.x, FLOOR + HALF.y));
        let cornered = contact(&app, hero);
        assert!(cornered.floor && cornered.left);
        assert!(!cornered.ledge_left && !cornered.ledge_right);
        assert_eq!(count::<TileLanded>(&mut app), 0);
        assert_eq!(bumps.len(), 2);
    }

    #[test]
    fn acceleration_brings_the_speed_up_slowly() {
        let (mut app, _) = app();
        let hero = standing(&mut app, 40.0);
        let mut wants = intent(&mut app, hero);
        (wants.wish, wants.acceleration) = (Vec2::X, 500.0);
        frames(&mut app, 5);
        assert!((body(&mut app, hero).velocity.x - 50.0).abs() < 0.01);
        frames(&mut app, 12);
        assert_eq!(body(&mut app, hero).velocity.x, 150.0);
    }

    #[test]
    fn a_named_map_is_the_only_one_and_no_map_means_no_move() {
        let (mut app, first) = app();
        // A second map, one screen to the right, with the same level.
        let (map, kinds, _) = level();
        let far = Transform::from_xyz(1000.0, 128.0, 0.0);
        let second = app.world_mut().spawn((map, kinds, far)).id();
        // With every map: each body finds the floor of the map it is over.
        let here = hero(&mut app, 40.0, 60.0);
        let there = hero(&mut app, 1040.0, 60.0);
        // Named: the first map's floor is not there for a body on the second.
        let named = TileBody::new(HALF).on(second);
        let named = app
            .world_mut()
            .spawn((named, Transform::from_xyz(40.0, 60.0, 0.0)))
            .id();
        frames(&mut app, 40);
        assert_eq!(at(&app, here).y, FLOOR + HALF.y);
        assert_eq!(at(&app, there).y, FLOOR + HALF.y);
        assert!(at(&app, named).y < 0.0);
        // No map left: everything stays where it is.
        app.world_mut().despawn(first);
        app.world_mut().despawn(second);
        let before = at(&app, named);
        frames(&mut app, 5);
        assert_eq!(at(&app, named), before);
        assert_eq!(at(&app, here).y, FLOOR + HALF.y);
    }

    #[test]
    fn a_move2d_alone_brings_its_body_and_a_body_its_contact() {
        let (mut app, _) = app();
        let alone = app.world_mut().spawn(Move2d::default()).id();
        let sized = app
            .world_mut()
            .spawn((Move2d::default(), TileBody::new(HALF)))
            .id();
        let crate_ = app.world_mut().spawn(TileBody::top_down(HALF)).id();
        app.world_mut().flush();
        let world = app.world();
        assert_eq!(world.get::<TileBody>(alone), Some(&TileBody::default()));
        // The body it was given is kept.
        assert_eq!(world.get::<TileBody>(sized).unwrap().half_size, HALF);
        for entity in [alone, sized, crate_] {
            assert!(world.get::<TileContact>(entity).is_some());
            assert!(world.get::<Transform>(entity).is_some());
        }
        assert!(world.get::<Move2d>(crate_).is_none());
    }

    #[test]
    fn put_into_the_air_it_has_no_coyote_time() {
        let (mut app, _) = app();
        let hero = hero(&mut app, 40.0, 60.0);
        frames(&mut app, 1);
        intent(&mut app, hero).jump = true;
        frames(&mut app, 1);
        assert_eq!(count::<TileJumped>(&mut app), 0);
        assert!(body(&mut app, hero).velocity.y < 0.0);
    }

    #[test]
    fn a_jump_is_cut_once_and_a_throw_after_it_is_not() {
        let (mut app, _) = app();
        let hero = standing(&mut app, 40.0);
        let mut wants = intent(&mut app, hero);
        (wants.variable_jump, wants.jump) = (true, true);
        frames(&mut app, 2);
        // Let go at once: 0.4 of 430, less a frame's gravity.
        assert!((body(&mut app, hero).velocity.y - (172.0 - 24.0)).abs() < 0.01);
        // A spring throws it up: the game writes the velocity, and it is kept.
        body(&mut app, hero).velocity.y = 600.0;
        frames(&mut app, 1);
        assert!((body(&mut app, hero).velocity.y - 576.0).abs() < 0.01);
    }

    #[test]
    fn a_stopped_clock_moves_nothing_and_keeps_the_jump() {
        let (mut app, _) = app();
        let hero = standing(&mut app, 40.0);
        app.insert_resource(bevy_time::TimeUpdateStrategy::ManualDuration(
            Duration::ZERO,
        ));
        frames(&mut app, 1);
        intent(&mut app, hero).jump = true;
        frames(&mut app, 3);
        assert!(intent(&mut app, hero).jump);
        assert_eq!(at(&app, hero).y, FLOOR + HALF.y);
    }
}
