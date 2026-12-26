//! Particles: sparks, fire, smoke, dust. Many small squares that are born, fly and die.
//!
//! An [`Emitter`] is one component that holds all of its particles in an array of a
//! fixed size, made once when the emitter is. A particle is not an entity: nothing is
//! spawned, despawned or allocated while an emitter runs.
//!
//! Every frame, after transforms have been passed down, the emitters' job moves each
//! emitter's particles on by the frame's time, starts new ones (so many a second, or a
//! burst on demand) and lists what there is to draw. The renderer then draws each
//! emitter as one run of rectangles of the graphics chip:
//!
//! - a **2D** emitter ([`Emitter::new_2d`]) lives in the 2D world, in pixels, and is
//!   drawn among the quads and sprites by its `translation.z`;
//! - a **3D** emitter ([`Emitter::new_3d`]) lives in the 3D world, in metres. Each
//!   particle is put on screen through the camera with a size that shrinks with
//!   distance, and is hidden by whatever solid is in front of it. Emitters are drawn
//!   after the solid meshes, among the see-through ones, the farthest first.
//!
//! Why rectangles and not two triangles that face the camera: a rectangle is two
//! corners, one depth and no perspective, which is exactly what a square that faces the
//! camera is. It costs 3 register writes (5 with a texture) straight from the CPU; two
//! triangles cost 12 to 18, need four points put through the camera instead of one, and
//! have to be cut at the edge of the view.
//!
//! Each emitter has its own random numbers ([`Rng`]), seeded from a counter (or by
//! [`Emitter::seed`]), so the same game gives the same particles in every run.
//!
//! All of this is behind the emitter's `on_add` hook (see `jobs`): a game that never
//! makes an [`Emitter`] has none of this code, and pays for one empty list a frame.
use crate::Color;
use crate::camera::View;
use crate::jobs::{self, State};
use crate::random::Rng;
use crate::render::{Blend, Display, PACKET_LIMIT, Parallax, TextureId};
use crate::sheet::SpriteSheet;
use crate::store::Store;
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Mat3, Mat4, Vec2, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use core::time::Duration;
use ps2_gs::{Packet, Screen, Texture};
use ps2_rt::float::{cos, sin, sqrt};

/// One particle of an [`Emitter`].
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Particle {
    /// Where it is: pixels (2D) or metres (3D). In the world, or from the emitter's own
    /// place if the emitter is [`local`](Emitter::local).
    pub position: Vec3,
    /// Units a second.
    pub velocity: Vec3,
    /// How much of its life is over: 0 when it starts, 1 when it ends.
    pub age: f32,
    /// What a second adds to `age`: one over its lifetime.
    aging: f32,
}

/// How the start velocities of an [`Emitter`]'s particles differ from one another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spread {
    /// Not at all: every particle starts with [`Emitter::velocity`].
    None,
    /// The direction is turned away from [`Emitter::velocity`] by up to this many
    /// degrees, any way round: 10 is a jet, 90 half of all directions, 180 all of them.
    /// (For a 2D emitter: to the left or right in the plane of the screen, a fan.)
    Cone(f32),
    /// Each of x, y and z gets up to this much more or less, in units a second.
    Box(Vec3),
}

/// A source of particles. Put it on an entity; its `Transform` says where particles
/// start, and its turn and scale turn and scale their start velocity.
///
/// The fields are the settings and can be changed at any time; a change applies to
/// particles from then on (colours and sizes: to all).
///
/// ```ignore
/// // A fountain of sparks in a 2D game: 100 a second, flying up and falling.
/// let mut sparks = Emitter::new_2d(128);
/// sparks.rate = 100.0;
/// sparks.lifetime = (0.8, 1.2);
/// sparks.velocity = Vec3::new(0.0, 400.0, 0.0);
/// sparks.spread = Spread::Cone(15.0);
/// sparks.gravity = Vec3::new(0.0, -500.0, 0.0);
/// sparks.size = (6.0, 2.0);
/// sparks.color(Color(255, 220, 110), Color(110, 36, 44));
/// commands.spawn((sparks, Transform::from_xyz(0.0, -150.0, 5.0)));
/// ```
///
/// Particles are added to the picture ([`Blend::Add`]) unless the entity has a
/// [`Blend`] of its own beside the emitter.
#[derive(Component, Clone)]
#[component(on_add = enlist)]
#[require(Transform)]
pub struct Emitter {
    /// New particles a second while [`emitting`](Emitter::emitting). 0: only bursts.
    pub rate: f32,
    /// Whether the rate is running. Bursts work either way.
    pub emitting: bool,
    /// Seconds a particle lasts: each gets a time between the two.
    pub lifetime: (f32, f32),
    /// The velocity a particle starts with, in units a second (pixels for a 2D
    /// emitter, metres for a 3D one), before [`spread`](Emitter::spread).
    pub velocity: Vec3,
    /// How the start velocities differ from one particle to the next.
    pub spread: Spread,
    /// The start speed is multiplied by a number between these two: (1, 1) for none.
    pub speed: (f32, f32),
    /// Particles start anywhere in a box this far each way around the emitter.
    /// Zero: all at the emitter's own place.
    pub area: Vec3,
    /// Added to every particle's velocity each second: (0, -500, 0) falls, in 2D.
    pub gravity: Vec3,
    /// The share of its speed a particle loses a second: 0 for none, 2 slows it to a
    /// crawl in about a second.
    pub drag: f32,
    /// A particle's width and height when it starts and when it ends, in pixels (2D)
    /// or metres (3D).
    pub size: (f32, f32),
    /// A particle's colour over its life: at the start, a third of the way, two thirds
    /// and the end, with even steps in between. [`Emitter::color`] fills it from two.
    pub colors: [Color; 4],
    /// How strongly a particle is drawn when it starts and when it ends: 255 in full, 0
    /// not at all.
    pub opacity: (u8, u8),
    /// The picture of a particle: a frame of a sheet. `None`: a plain square.
    pub texture: Option<(SpriteSheet, u32)>,
    /// `false` (the usual): a particle, once started, is on its own, and stays behind
    /// when the emitter moves: a trail. `true`: particles move with the emitter (its
    /// place, not its turn): a flame on a torch that is carried.
    pub local: bool,
    /// The entity is despawned once the emitter has [`finished`](Emitter::finished):
    /// for a burst that is made, plays and is gone.
    pub once: bool,
    three_d: bool,
    particles: Box<[Particle]>,
    live: usize,
    /// Parts of a particle the rate has earned but not yet started.
    owed: f32,
    /// Particles asked for with [`Emitter::burst`] that start at the next step.
    waiting: u32,
    rng: Rng,
    /// Whether the game chose the seed (otherwise the emitter gets one when it is added).
    seeded: bool,
}

/// The longest step an emitter takes at once, in seconds: a frame that took longer (a
/// level was loading) must not fling particles across the screen.
const LONGEST_STEP: f32 = 0.1;
/// The shortest life, in seconds.
const SHORTEST_LIFE: f32 = 0.001;
/// A thousandth of a particle of slack when the rate's particles are counted out, so
/// that 100 a second at 50 frames a second is 2 every frame whichever way the last bit
/// of the multiplication is rounded.
const SLACK: f32 = 0.001;
/// A particle is at most this many pixels wide on screen (one very near the camera
/// would otherwise cover everything, and leave what the graphics chip can address).
const WIDEST: f32 = 512.0;

impl Emitter {
    /// The most particles one emitter can hold, and the most that are drawn in a frame
    /// from all emitters together; particles past that are not drawn. (Their records
    /// for the renderer are one array of this size, made once; at 5 register writes each
    /// they also all fit in one packet for the graphics chip.)
    pub const MOST: usize = 4096;

    /// An emitter for the 2D world: pixels, +y up, drawn among quads and sprites by its
    /// `translation.z`. It can hold `capacity` particles at a time (at most
    /// [`Emitter::MOST`]); when it is full, new ones are not started.
    pub fn new_2d(capacity: usize) -> Self {
        Emitter {
            rate: 30.0,
            emitting: true,
            lifetime: (1.0, 1.0),
            velocity: Vec3::new(0.0, 200.0, 0.0),
            spread: Spread::Cone(20.0),
            speed: (1.0, 1.0),
            area: Vec3::ZERO,
            gravity: Vec3::ZERO,
            drag: 0.0,
            size: (6.0, 2.0),
            colors: [ps2_gs::Rgb(255, 255, 255); 4],
            opacity: (255, 255),
            texture: None,
            local: false,
            once: false,
            three_d: false,
            particles: vec![Particle::default(); capacity.min(Self::MOST)].into_boxed_slice(),
            live: 0,
            owed: 0.0,
            waiting: 0,
            rng: Rng::default(),
            seeded: false,
        }
    }

    /// An emitter for the 3D world: metres, drawn through the camera, hidden by what is
    /// in front of it. Otherwise as [`Emitter::new_2d`].
    pub fn new_3d(capacity: usize) -> Self {
        Emitter {
            velocity: Vec3::new(0.0, 2.0, 0.0),
            size: (0.2, 0.05),
            three_d: true,
            ..Self::new_2d(capacity)
        }
    }

    /// A burst and nothing else: `count` particles at once, and the entity despawned
    /// when the last of them has died. `emitter` gives the settings.
    pub fn burst_once(mut emitter: Emitter, count: u32) -> Self {
        emitter.rate = 0.0;
        emitter.once = true;
        emitter.burst(count);
        emitter
    }

    /// Starts `count` particles at once, at the emitter's next step, with the settings
    /// it has then. What does not fit is left out.
    pub fn burst(&mut self, count: u32) {
        self.waiting = self.waiting.saturating_add(count);
    }

    /// Sets [`colors`](Emitter::colors) to run evenly from `start` to `end`.
    pub fn color(&mut self, start: Color, end: Color) {
        let mix =
            |a: u8, b: u8, thirds: u16| ((a as u16 * (3 - thirds) + b as u16 * thirds) / 3) as u8;
        self.colors = core::array::from_fn(|i| {
            let thirds = i as u16;
            ps2_gs::Rgb(
                mix(start.0, end.0, thirds),
                mix(start.1, end.1, thirds),
                mix(start.2, end.2, thirds),
            )
        });
    }

    /// Starts the emitter's random numbers from this seed: two emitters with the same
    /// seed and settings make the same particles. Without it an emitter gets a seed of
    /// its own when it is added to the world: the first one always the same, the second
    /// one always the same, and so on.
    pub fn seed(&mut self, seed: u32) {
        self.rng = Rng::new(seed);
        self.seeded = true;
    }

    /// The particles alive now.
    pub fn particles(&self) -> &[Particle] {
        &self.particles[..self.live]
    }

    /// How many particles are alive now.
    pub fn live(&self) -> usize {
        self.live
    }

    /// How many it can hold.
    pub fn capacity(&self) -> usize {
        self.particles.len()
    }

    /// Whether this is a 3D emitter.
    pub fn is_3d(&self) -> bool {
        self.three_d
    }

    /// Removes every particle at once (and forgets bursts not yet started).
    pub fn clear(&mut self) {
        self.live = 0;
        self.waiting = 0;
        self.owed = 0.0;
    }

    /// Nothing alive, no burst waiting and no rate running (it is 0, or
    /// [`emitting`](Emitter::emitting) is off): nothing more will ever show unless the
    /// game asks for it.
    pub fn finished(&self) -> bool {
        self.live == 0 && self.waiting == 0 && !(self.emitting && self.rate > 0.0)
    }

    /// Moves the emitter on by `seconds`, as the plugin does every frame with the
    /// frame's time; `at` is where the emitter is. For a game this is the way to let a
    /// fire burn for a moment before it is first seen:
    ///
    /// ```ignore
    /// for _ in 0..50 {
    ///     fire.step(0.02, &place);
    /// }
    /// commands.spawn((fire, place));
    /// ```
    pub fn step(&mut self, seconds: f32, at: &Transform) {
        let turn = Mat3::from_quat(at.rotation) * Mat3::from_diagonal(at.scale);
        self.advance(seconds, at.translation, &turn);
    }

    /// The step itself: `origin` is the emitter's place in the world, `turn` its turn
    /// and scale.
    fn advance(&mut self, seconds: f32, origin: Vec3, turn: &Mat3) {
        let dt = seconds.clamp(0.0, LONGEST_STEP);
        // The living first: older, and gone at the end of their time; the others faster
        // or slower, and further.
        let fall = self.gravity * dt;
        let keep = (1.0 - self.drag * dt).max(0.0);
        let mut i = 0;
        while i < self.live {
            let particle = &mut self.particles[i];
            particle.age += dt * particle.aging;
            if particle.age >= 1.0 {
                // The last one takes its place: no gaps, and no order to keep.
                self.live -= 1;
                self.particles[i] = self.particles[self.live];
                continue;
            }
            particle.velocity = (particle.velocity + fall) * keep;
            particle.position += particle.velocity * dt;
            i += 1;
        }
        // Then the new ones: bursts in full, and what the rate has earned.
        let mut count = core::mem::take(&mut self.waiting);
        if self.emitting && self.rate > 0.0 {
            self.owed += self.rate * dt;
            let whole = (self.owed + SLACK) as u32;
            self.owed = (self.owed - whole as f32).max(0.0);
            count = count.saturating_add(whole);
        }
        let room = (self.particles.len() - self.live) as u32;
        // A local emitter's particles are placed from the emitter, wherever it is.
        let origin = if self.local { Vec3::ZERO } else { origin };
        for _ in 0..count.min(room) {
            let particle = self.launch(origin, turn);
            self.particles[self.live] = particle;
            self.live += 1;
        }
    }

    /// A new particle.
    fn launch(&mut self, origin: Vec3, turn: &Mat3) -> Particle {
        let rng = &mut self.rng;
        let life = rng
            .range(self.lifetime.0, self.lifetime.1)
            .max(SHORTEST_LIFE);
        let velocity = match self.spread {
            Spread::None => self.velocity,
            Spread::Box(by) => {
                self.velocity
                    + Vec3::new(
                        rng.range(-by.x, by.x),
                        rng.range(-by.y, by.y),
                        rng.range(-by.z, by.z),
                    )
            }
            Spread::Cone(degrees) if !self.three_d => {
                // A fan: the velocity turned in the plane of the screen.
                let angle = rng.range(-degrees, degrees).to_radians();
                let (s, c) = (sin(angle), cos(angle));
                let v = self.velocity;
                Vec3::new(v.x * c - v.y * s, v.x * s + v.y * c, v.z)
            }
            Spread::Cone(degrees) => {
                // Any direction of the cone as likely as any other: the cosine of the
                // angle away from the middle is spread evenly, and so is the way round.
                let least = cos(degrees.clamp(0.0, 180.0).to_radians());
                let along = rng.range(least, 1.0);
                let aside = sqrt((1.0 - along * along).max(0.0));
                let round = rng.range(0.0, core::f32::consts::TAU);
                let speed = sqrt(self.velocity.length_squared());
                let axis = if speed > 0.0 {
                    self.velocity / speed
                } else {
                    Vec3::Y
                };
                let (a, b) = axis.any_orthonormal_pair();
                (axis * along + (a * cos(round) + b * sin(round)) * aside) * speed
            }
        };
        let velocity = velocity * rng.range(self.speed.0, self.speed.1);
        let offset = Vec3::new(
            rng.range(-self.area.x, self.area.x),
            rng.range(-self.area.y, self.area.y),
            rng.range(-self.area.z, self.area.z),
        );
        Particle {
            position: origin + *turn * offset,
            velocity: *turn * velocity,
            age: 0.0,
            aging: 1.0 / life,
        }
    }

    /// A particle's width and height at `age` (0 to 1).
    pub fn size_at(&self, age: f32) -> f32 {
        self.size.0 + (self.size.1 - self.size.0) * age
    }

    /// A particle's colour and opacity (255 in full) at `age` (0 to 1).
    pub fn color_at(&self, age: f32) -> (Color, u8) {
        // Whole-number arithmetic from here on: 256 steps between two colours.
        let along = age.clamp(0.0, 1.0) * 3.0;
        let step = (along as usize).min(2);
        let share = ((along - step as f32) * 256.0) as u32;
        let (from, to) = (self.colors[step], self.colors[step + 1]);
        let mix =
            |a: u8, b: u8, share: u32| ((a as u32 * (256 - share) + b as u32 * share) >> 8) as u8;
        let faded = (age.clamp(0.0, 1.0) * 256.0) as u32;
        (
            ps2_gs::Rgb(
                mix(from.0, to.0, share),
                mix(from.1, to.1, share),
                mix(from.2, to.2, share),
            ),
            mix(self.opacity.0, self.opacity.1, faded),
        )
    }

    /// Lists the living particles for the renderer, until `out` is full. `origin` is
    /// the emitter's place in the world. Returns how many were listed.
    fn list(&self, origin: Vec3, out: &mut Vec<Point>) -> usize {
        let origin = if self.local { origin } else { Vec3::ZERO };
        let textured = self.texture.is_some();
        let room = out.capacity() - out.len();
        let listed = self.live.min(room);
        for particle in &self.particles[..listed] {
            let (color, opacity) = self.color_at(particle.age);
            // The graphics chip's alpha: 128 is "in full". A texture is multiplied by
            // the colour with 128 for "unchanged" as well.
            let (r, g, b) = if textured {
                (half(color.0), half(color.1), half(color.2))
            } else {
                (color.0, color.1, color.2)
            };
            out.push(Point {
                at: particle.position + origin,
                size: self.size_at(particle.age),
                rgba: r as u32 | (g as u32) << 8 | (b as u32) << 16 | (half(opacity) as u32) << 24,
            });
        }
        listed
    }
}

/// The graphics chip treats 128 as "in full"; our colours treat 255 as that.
fn half(v: u8) -> u8 {
    v / 2 + (v & 1)
}

/// The seed of the `count`th emitter that did not choose one: far apart from its
/// neighbours', and never 0.
fn seed_for(count: u32) -> u32 {
    count.wrapping_mul(0x9E37_79B9) ^ Rng::SEED
}

// ---------------------------------------------------------------- the renderer's list

/// One particle as the renderer wants it.
#[derive(Clone, Copy)]
pub(crate) struct Point {
    /// In the world: pixels (2D) or metres (3D).
    at: Vec3,
    size: f32,
    /// The graphics chip's colour and alpha.
    rgba: u32,
}

/// The particles of one emitter in [`Queue::points`], and how to draw them.
pub(crate) struct Batch {
    first: usize,
    count: usize,
    pub blend: Blend,
    pub three_d: bool,
    /// The texture and the part of it, in texels.
    texture: Option<(TextureId, (u32, u32, u32, u32))>,
    /// Where the emitter is: its `z` orders a 2D one among quads and sprites, its
    /// distance from the camera a 3D one among see-through meshes.
    pub origin: Vec3,
    /// 2D: how much of the camera's movement the particles follow.
    follows: Vec2,
}

/// Where a batch is drawn.
pub(crate) enum Space<'a> {
    /// The 2D world, with the 2D camera at `scroll`.
    Flat { scroll: Vec2 },
    /// The 3D world, seen through this camera.
    World(&'a View),
}

/// Draws one batch; returns how many particles it sent to the graphics chip.
pub(crate) type Draw = fn(&Queue, usize, &Space, &Screen, &mut Packet, &Textures) -> u32;

pub(crate) type Textures = Store<(Texture, u32, u32)>;

/// What the emitters' job leaves for the renderer each frame: part of the [`Display`].
/// In every game, and empty (with no code behind it) in one that has no emitter.
#[derive(Default)]
pub(crate) struct Queue {
    /// Room for [`Emitter::MOST`], made when the first emitter is.
    points: Vec<Point>,
    pub batches: Vec<Batch>,
    /// How to draw a batch: set by the first emitter, so that the code is part of a
    /// game only if the game has an emitter.
    pub draw: Option<Draw>,
    /// Fills in `far_first` for a camera at this place; set like `draw`.
    pub order: Option<fn(&mut Queue, Vec3)>,
    /// The 3D batches for this frame's camera, the farthest first: squared distance and
    /// number. Filled in by the renderer.
    pub far_first: Vec<(f32, usize)>,
    /// Microseconds the job took this frame.
    pub step_micros: u32,
    /// Emitters added so far that did not choose a seed.
    unseeded: u32,
    /// Emitters to despawn this frame.
    finished: Vec<Entity>,
}

fn enlist(mut world: DeferredWorld, context: HookContext) {
    jobs::enlist_late::<Emitter>(&mut world, run);
    let Some(mut display) = world.get_resource_mut::<Display>() else {
        return;
    };
    let queue = &mut display.particles;
    queue.draw = Some(draw);
    queue.order = Some(order);
    if queue.points.capacity() == 0 {
        queue.points.reserve_exact(Emitter::MOST);
    }
    let count = queue.unseeded;
    if let Some(mut emitter) = world.get_mut::<Emitter>(context.entity)
        && !emitter.seeded
    {
        emitter.rng = Rng::new(seed_for(count));
        if let Some(mut display) = world.get_resource_mut::<Display>() {
            display.particles.unseeded += 1;
        }
    }
}

/// What the job needs of each emitter's entity.
type Emitting = (
    Entity,
    &'static mut Emitter,
    &'static GlobalTransform,
    Option<&'static Blend>,
    Option<&'static Parallax>,
);

/// The emitters' job: moves every emitter on, lists its particles for the renderer and
/// despawns the ones that are done. A late job: every emitter's place in the world is
/// known.
fn run(world: &mut World, state: &mut State, delta: Duration) {
    let started = ps2_rt::time::cycles();
    // The list is taken out of the world while the emitters are gone through.
    let Some(mut queue) = world
        .get_resource_mut::<Display>()
        .map(|mut display| core::mem::take(&mut display.particles))
    else {
        return;
    };
    queue.points.clear();
    queue.batches.clear();
    queue.far_first.clear();
    let seconds = delta.as_secs_f32();
    jobs::each::<Emitting>(
        world,
        state,
        |(entity, mut emitter, at, blend, parallax)| {
            let place = at.affine();
            let origin = Vec3::from(place.translation);
            emitter.advance(seconds, origin, &Mat3::from(place.matrix3));
            let first = queue.points.len();
            let count = emitter.list(origin, &mut queue.points);
            if count > 0 {
                queue.batches.push(Batch {
                    first,
                    count,
                    // Light on light, unless the game says otherwise.
                    blend: blend.copied().unwrap_or(Blend::Add),
                    three_d: emitter.three_d,
                    texture: emitter
                        .texture
                        .map(|(sheet, frame)| (sheet.texture, sheet.region(frame))),
                    origin,
                    follows: parallax.map_or(Vec2::ONE, |parallax| parallax.0),
                });
            }
            if emitter.once && emitter.finished() {
                queue.finished.push(entity);
            }
        },
    );
    for entity in queue.finished.drain(..) {
        world.despawn(entity);
    }
    queue.step_micros = ps2_rt::time::micros(ps2_rt::time::cycles().wrapping_sub(started));
    world.resource_mut::<Display>().particles = queue;
}

/// Lists the 3D batches by their emitters' distance from `eye`, the farthest first.
fn order(queue: &mut Queue, eye: Vec3) {
    let Queue {
        batches, far_first, ..
    } = queue;
    far_first.extend(
        batches
            .iter()
            .enumerate()
            .filter(|(_, batch)| batch.three_d)
            .map(|(number, batch)| ((batch.origin - eye).length_squared(), number)),
    );
    far_first.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
}

/// Sends one batch to the graphics chip as a run of rectangles. The caller has set how
/// they are mixed and tested against the depth buffer.
fn draw(
    queue: &Queue,
    batch: usize,
    space: &Space,
    screen: &Screen,
    packet: &mut Packet,
    textures: &Textures,
) -> u32 {
    let batch = &queue.batches[batch];
    let points = &queue.points[batch.first..batch.first + batch.count];
    let (texture, region) = match batch.texture {
        Some((id, region)) => match textures.get(id.0) {
            Some((texture, ..)) => (Some(texture), Some(region)),
            // Its texture has been unloaded: nothing to show.
            None => return 0,
        },
        None => (None, None),
    };
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    // The screen in sixteenths of a pixel, the graphics chip's unit.
    let (right, bottom) = (screen.width as i32 * 16, screen.height as i32 * 16);
    let widest = WIDEST * 8.0;
    let mut drawn = 0;
    screen.points_begin(packet, texture);
    // One rectangle around (x, y), `half_x` and `half_y` to each side, all in
    // sixteenths of a pixel. One that is wholly off the screen is left out.
    let mut put = |x: f32, y: f32, half_x: f32, half_y: f32, depth: u32, rgba: u32| {
        let (half_x, half_y) = (half_x.min(widest) as i32, half_y.min(widest) as i32);
        let (x, y) = (x as i32, y as i32);
        let dst = (x - half_x, y - half_y, x + half_x, y + half_y);
        if dst.2 <= 0 || dst.0 >= right || dst.3 <= 0 || dst.1 >= bottom {
            return;
        }
        screen.points_add(packet, dst, depth, rgba, region);
        drawn += 1;
        // A packet that has grown too long is sent, and the run begun again.
        if packet.quadwords() > PACKET_LIMIT {
            packet.send();
            screen.points_begin(packet, texture);
        }
    };
    match space {
        Space::Flat { scroll } => {
            // Bevy: origin at the centre, y up. Screen: origin top-left, y down. The
            // camera moves everything by whole pixels, as it does quads and sprites.
            let left = half_w - bevy_math::ops::round(scroll.x * batch.follows.x);
            let top = half_h + bevy_math::ops::round(scroll.y * batch.follows.y);
            for point in points {
                let half = point.size * 8.0;
                put(
                    (left + point.at.x) * 16.0,
                    (top - point.at.y) * 16.0,
                    half,
                    half,
                    0,
                    point.rgba,
                );
            }
        }
        Space::World(view) => {
            // To the screen exactly as a mesh's corner goes (see `render3d`), so that a
            // particle's depth is the depth a wall has at the same place.
            let to_clip = Mat4::from_cols_array_2d(&ps2_gs::vu1::guard(screen)) * view.to_clip;
            let lens = view.lens();
            let centre = 2048.0 + 1.0 / 32.0;
            let depth_half = 65535.0 / 32.0;
            let (shift_x, shift_y) = (
                2048 * 16 - (half_w * 16.0) as i32,
                2048 * 16 - (half_h * 16.0) as i32,
            );
            // Half a metre at distance 1, in sixteenths of a pixel.
            let (zoom_x, zoom_y) = (view.zoom.x * half_w * 8.0, view.zoom.y * half_h * 8.0);
            for point in points {
                let clip = to_clip * point.at.extend(1.0);
                // In clip space w is the distance in front of the camera.
                if clip.w < lens.near || clip.w > lens.far {
                    continue;
                }
                let ndc = clip.truncate() / clip.w;
                let x = ((centre + ndc.x * 1023.0) * 16.0) as i32 - shift_x;
                let y = ((centre + ndc.y * -1023.0) * 16.0) as i32 - shift_y;
                let depth = ((depth_half + ndc.z * -depth_half) * 16.0).clamp(0.0, 65535.0) as u32;
                let across = point.size / clip.w;
                put(
                    x as f32,
                    y as f32,
                    across * zoom_x,
                    across * zoom_y,
                    depth,
                    point.rgba,
                );
            }
        }
    }
    drawn
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 0.02;

    /// A 2D emitter with nothing random about it, at 100 particles a second.
    fn plain(capacity: usize) -> Emitter {
        let mut emitter = Emitter::new_2d(capacity);
        emitter.rate = 100.0;
        emitter.lifetime = (0.99, 0.99);
        emitter.velocity = Vec3::new(0.0, 100.0, 0.0);
        emitter.spread = Spread::None;
        emitter
    }

    fn run(emitter: &mut Emitter, steps: usize) {
        for _ in 0..steps {
            emitter.step(FRAME, &Transform::IDENTITY);
        }
    }

    #[test]
    fn the_rate_adds_up_over_frames() {
        // 100 a second at 50 frames a second: two a frame, exactly.
        let mut emitter = plain(1000);
        for frame in 1..=40 {
            emitter.step(FRAME, &Transform::IDENTITY);
            assert_eq!(emitter.live(), frame * 2);
        }
        // 30 a second: three every five frames, none lost and none made up.
        let mut slow = plain(1000);
        slow.rate = 30.0;
        run(&mut slow, 5);
        assert_eq!(slow.live(), 3);
        run(&mut slow, 20);
        assert_eq!(slow.live(), 15);
        // A rate that is switched off earns nothing meanwhile.
        slow.emitting = false;
        run(&mut slow, 10);
        slow.emitting = true;
        run(&mut slow, 5);
        assert_eq!(slow.live(), 18);
    }

    #[test]
    fn a_particle_lives_its_time_and_is_removed() {
        let mut emitter = plain(1000);
        // 0.99 seconds is gone at its 50th step: 50 frames' worth are alive, no more.
        run(&mut emitter, 50);
        assert_eq!(emitter.live(), 100);
        run(&mut emitter, 200);
        assert_eq!(emitter.live(), 100);
        assert!(emitter.particles().iter().all(|p| p.age < 1.0));
        // With the rate off the last ones die 50 frames later, not before.
        emitter.emitting = false;
        run(&mut emitter, 49);
        assert_eq!(emitter.live(), 2);
        assert!(!emitter.finished());
        run(&mut emitter, 1);
        assert_eq!(emitter.live(), 0);
        assert!(emitter.finished());
    }

    #[test]
    fn lifetimes_lie_between_the_two() {
        let mut emitter = plain(64);
        emitter.rate = 0.0;
        emitter.lifetime = (0.5, 1.5);
        emitter.burst(64);
        run(&mut emitter, 1);
        let lives: Vec<f32> = emitter.particles().iter().map(|p| 1.0 / p.aging).collect();
        assert!(lives.iter().all(|life| (0.5..=1.5).contains(life)));
        assert!(lives.iter().any(|life| *life < 0.8) && lives.iter().any(|life| *life > 1.2));
    }

    #[test]
    fn a_burst_comes_at_once() {
        let mut emitter = plain(100);
        emitter.rate = 0.0;
        assert!(emitter.finished());
        emitter.burst(30);
        assert!(!emitter.finished());
        assert_eq!(emitter.live(), 0); // at the next step
        run(&mut emitter, 1);
        assert_eq!(emitter.live(), 30);
        assert!(emitter.particles().iter().all(|p| p.age == 0.0));
        run(&mut emitter, 49);
        assert_eq!(emitter.live(), 30);
        run(&mut emitter, 1);
        assert_eq!(emitter.live(), 0);
        let once = Emitter::burst_once(plain(8), 5);
        assert!(once.once && once.rate == 0.0 && !once.finished());
    }

    #[test]
    fn a_full_emitter_starts_no_more() {
        let mut emitter = plain(10);
        emitter.burst(25);
        run(&mut emitter, 1);
        assert_eq!((emitter.live(), emitter.capacity()), (10, 10));
        run(&mut emitter, 30);
        assert_eq!(emitter.live(), 10);
        // The burst that did not fit is forgotten, and room is used again when there is some.
        run(&mut emitter, 20);
        assert_eq!(emitter.live(), 2);
        // Never more than the most, whatever is asked for.
        assert_eq!(Emitter::new_2d(1_000_000).capacity(), Emitter::MOST);
        // The renderer's list stops when it is full, too.
        let mut out = Vec::with_capacity(4);
        let mut emitter = plain(10);
        emitter.burst(10);
        run(&mut emitter, 1);
        assert_eq!(emitter.list(Vec3::ZERO, &mut out), 4);
        assert_eq!(emitter.list(Vec3::ZERO, &mut out), 0);
        assert_eq!((out.len(), out.capacity()), (4, 4));
    }

    #[test]
    fn the_same_seed_gives_the_same_particles() {
        let lively = |seed: u32, three_d: bool| {
            let mut emitter = if three_d {
                Emitter::new_3d(300)
            } else {
                Emitter::new_2d(300)
            };
            emitter.rate = 130.0;
            emitter.lifetime = (0.3, 1.1);
            emitter.spread = Spread::Cone(40.0);
            emitter.speed = (0.5, 1.5);
            emitter.area = Vec3::new(3.0, 1.0, 2.0);
            emitter.gravity = Vec3::new(0.0, -9.0, 0.0);
            emitter.drag = 0.7;
            emitter.seed(seed);
            emitter
        };
        for three_d in [false, true] {
            let (mut a, mut b) = (lively(7, three_d), lively(7, three_d));
            let mut other = lively(8, three_d);
            for step in 0..120 {
                if step == 60 {
                    a.burst(40);
                    b.burst(40);
                    other.burst(40);
                }
                let at = Transform::from_xyz(step as f32 * 0.1, 0.0, 0.0);
                a.step(FRAME, &at);
                b.step(FRAME, &at);
                other.step(FRAME, &at);
            }
            assert!(a.live() > 50);
            assert_eq!(a.particles(), b.particles());
            assert_ne!(a.particles(), other.particles());
        }
        // Emitters that choose no seed get different ones, the same in every run.
        assert_ne!(seed_for(0), seed_for(1));
        assert!((0..1000).all(|count| seed_for(count) != 0));
    }

    #[test]
    fn a_cone_keeps_to_its_angle() {
        for three_d in [false, true] {
            let mut emitter = if three_d {
                Emitter::new_3d(500)
            } else {
                Emitter::new_2d(500)
            };
            emitter.rate = 0.0;
            emitter.velocity = Vec3::new(3.0, 4.0, 0.0);
            emitter.spread = Spread::Cone(30.0);
            emitter.burst(500);
            run(&mut emitter, 1);
            let axis = emitter.velocity / 5.0;
            let least = emitter
                .particles()
                .iter()
                .map(|p| {
                    assert!((p.velocity.length() - 5.0).abs() < 1e-3);
                    p.velocity.dot(axis) / 5.0
                })
                .fold(1.0, f32::min);
            // cos 30° = 0.866: nothing outside the cone, and something near its rim.
            assert!((0.866..0.9).contains(&least), "{least}");
            let flat = emitter.particles().iter().all(|p| p.velocity.z == 0.0);
            assert_eq!(flat, !three_d);
        }
    }

    #[test]
    fn size_and_colour_run_from_start_to_end() {
        let mut emitter = plain(4);
        emitter.size = (8.0, 2.0);
        assert_eq!(emitter.size_at(0.0), 8.0);
        assert_eq!(emitter.size_at(0.5), 5.0);
        assert_eq!(emitter.size_at(1.0), 2.0);
        emitter.color(ps2_gs::Rgb(255, 30, 0), ps2_gs::Rgb(0, 60, 90));
        assert_eq!(emitter.colors[0], ps2_gs::Rgb(255, 30, 0));
        assert_eq!(emitter.colors[1], ps2_gs::Rgb(170, 40, 30));
        assert_eq!(emitter.colors[3], ps2_gs::Rgb(0, 60, 90));
        emitter.opacity = (255, 0);
        assert_eq!(emitter.color_at(0.0), (ps2_gs::Rgb(255, 30, 0), 255));
        assert_eq!(emitter.color_at(1.0), (ps2_gs::Rgb(0, 60, 90), 0));
        // Half way: between the second and the third colour, and half as strong.
        let (middle, opacity) = emitter.color_at(0.5);
        assert_eq!(middle, ps2_gs::Rgb(127, 45, 45));
        assert_eq!(opacity, 127);
        // A table of four: each colour exactly at its place.
        emitter.colors = [
            ps2_gs::Rgb(255, 255, 255),
            ps2_gs::Rgb(255, 200, 0),
            ps2_gs::Rgb(200, 0, 0),
            ps2_gs::Rgb(0, 0, 0),
        ];
        assert_eq!(emitter.color_at(1.0 / 3.0).0, ps2_gs::Rgb(255, 200, 0));
        assert_eq!(emitter.color_at(2.0 / 3.0).0, ps2_gs::Rgb(200, 0, 0));
        // What the renderer gets: the chip's alpha (128 in full), and with a texture
        // the colour halved (128 leaves a texel unchanged).
        emitter.opacity = (255, 255);
        emitter.rate = 0.0;
        emitter.burst(1);
        run(&mut emitter, 1);
        let mut out = Vec::with_capacity(2);
        emitter.list(Vec3::ZERO, &mut out);
        assert_eq!(out[0].rgba, 0x80FF_FFFF);
        assert_eq!(out[0].size, 8.0);
        emitter.texture = Some((SpriteSheet::grid(TextureId::for_tests(0), 8, 8, 1, 1), 0));
        emitter.list(Vec3::ZERO, &mut out);
        assert_eq!(out[1].rgba, 0x8080_8080);
    }

    #[test]
    fn particles_stay_behind_or_come_along() {
        let listed = |local: bool| {
            let mut emitter = plain(8);
            emitter.rate = 0.0;
            emitter.velocity = Vec3::ZERO;
            emitter.local = local;
            emitter.burst(1);
            emitter.step(FRAME, &Transform::from_xyz(10.0, 0.0, 0.0));
            emitter.burst(1);
            emitter.step(FRAME, &Transform::from_xyz(50.0, 0.0, 0.0));
            let mut out = Vec::with_capacity(8);
            emitter.list(Vec3::new(50.0, 0.0, 0.0), &mut out);
            (out[0].at.x, out[1].at.x)
        };
        // In the world: the first one is still where the emitter was.
        assert_eq!(listed(false), (10.0, 50.0));
        // Local: both are where the emitter is now.
        assert_eq!(listed(true), (50.0, 50.0));
    }

    #[test]
    fn the_emitters_turn_turns_the_start() {
        let mut emitter = plain(4);
        emitter.rate = 0.0;
        emitter.burst(1);
        // A quarter turn to the left about z: "up" becomes "left"; twice the size,
        // twice the speed.
        let at = Transform::from_xyz(0.0, 0.0, 0.0)
            .with_rotation(bevy_math::Quat::from_rotation_z(
                core::f32::consts::FRAC_PI_2,
            ))
            .with_scale(Vec3::splat(2.0));
        emitter.step(FRAME, &at);
        let velocity = emitter.particles()[0].velocity;
        assert!((velocity - Vec3::new(-200.0, 0.0, 0.0)).length() < 1e-3);
    }

    #[test]
    fn gravity_and_drag() {
        let mut emitter = plain(4);
        emitter.rate = 0.0;
        emitter.velocity = Vec3::new(100.0, 0.0, 0.0);
        emitter.gravity = Vec3::new(0.0, -50.0, 0.0);
        emitter.burst(1);
        run(&mut emitter, 26); // started in the first step, moved in 25: half a second
        let p = emitter.particles()[0];
        assert!((p.position.x - 50.0).abs() < 0.01);
        assert!((p.velocity.y + 25.0).abs() < 0.01);
        assert!((p.age - 0.5 / 0.99).abs() < 1e-4);
        emitter.drag = 100.0; // loses everything at once
        run(&mut emitter, 1);
        assert_eq!(emitter.particles()[0].velocity, Vec3::ZERO);
        // A frame that took far too long counts as a tenth of a second.
        let mut late = plain(400);
        late.step(5.0, &Transform::IDENTITY);
        assert_eq!(late.live(), 10);
    }
}
