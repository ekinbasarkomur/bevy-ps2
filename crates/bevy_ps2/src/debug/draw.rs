//! Lines, shapes and labels for one frame: [`DebugDraw`].
//!
//! The graphics chip has a line primitive, but the software model of it that the PC and
//! the web draw with has no line rasteriser, and the project's rule is that chip
//! arithmetic is measured on a console before it is modelled. A debug view does not need
//! the chip's exact lines, so a line here is a thin quad: two flat triangles, one pixel
//! wide, which the model already draws as the console does.
use crate::Color;
use crate::camera::View;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3, Vec4};
use ps2_gs::{Font, Packet, Screen};
use ps2_rt::float::sqrt;

/// Characters a label keeps; the rest of a longer text is left out.
pub(crate) const LABEL_BYTES: usize = 32;

/// Lines a circle is made of.
const SEGMENTS: usize = 16;

/// (cos, sin) of each sixteenth of a turn, so that a circle needs no trigonometry.
#[rustfmt::skip]
const TURN: [(f32, f32); SEGMENTS] = [
    (1.0, 0.0), (0.923_879_5, 0.382_683_43), (0.707_106_77, 0.707_106_77),
    (0.382_683_43, 0.923_879_5), (0.0, 1.0), (-0.382_683_43, 0.923_879_5),
    (-0.707_106_77, 0.707_106_77), (-0.923_879_5, 0.382_683_43), (-1.0, 0.0),
    (-0.923_879_5, -0.382_683_43), (-0.707_106_77, -0.707_106_77),
    (-0.382_683_43, -0.923_879_5), (0.0, -1.0), (0.382_683_43, -0.923_879_5),
    (0.707_106_77, -0.707_106_77), (0.923_879_5, -0.382_683_43),
];

/// How much nearer than it is a depth-tested line counts (out of 65535), so that a line
/// lying on a surface is not half hidden by it.
const NEARER: f32 = 48.0;

/// Pixels past the screen's edges a line is kept to: enough for its width.
const MARGIN: f32 = 2.0;

#[derive(Clone, Copy)]
struct Line {
    a: Vec3,
    b: Vec3,
    color: Color,
    /// In the 2D world (pixels) instead of the 3D one.
    flat: bool,
}

#[derive(Clone, Copy)]
struct Label {
    at: Vec3,
    color: Color,
    flat: bool,
    len: u8,
    text: [u8; LABEL_BYTES],
}

/// Writes text into a label's bytes, as far as it fits. Only ASCII is kept (the built-in
/// font has nothing else); other characters become `?`.
struct Writer<'a>(&'a mut Label);

impl core::fmt::Write for Writer<'_> {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for c in text.chars() {
            let len = self.0.len as usize;
            if len == LABEL_BYTES {
                break;
            }
            self.0.text[len] = if c.is_ascii() { c as u8 } else { b'?' };
            self.0.len += 1;
        }
        Ok(())
    }
}

/// Lines, shapes and labels drawn over the picture for one frame: say every frame what
/// you want to see, from any system, and it is drawn after the scene and forgotten.
/// Added by [`DebugPlugin`](crate::DebugPlugin).
///
/// Positions are in the 3D world, in metres, and are seen through the camera in use;
/// the `_2d` ones are in the 2D world, in pixels, and scroll with the
/// [`Camera2d`](crate::Camera2d). Room for lines and labels is set aside once
/// ([`DebugDraw::set_capacity`]); what does not fit is left out and counted
/// ([`DebugDraw::dropped`]), and nothing is allocated while the game runs.
///
/// ```ignore
/// fn show(mut debug: ResMut<DebugDraw>, enemies: Query<&Transform, With<Enemy>>) {
///     for enemy in &enemies {
///         debug.sphere(enemy.translation, 4.0, Color(255, 80, 80)); // how far it sees
///         debug.label(enemy.translation + Vec3::Y * 2.0, "GUARD", Color(255, 255, 255));
///     }
/// }
/// ```
#[derive(Resource)]
pub struct DebugDraw {
    /// With `false` nothing is drawn (and what is asked for is forgotten at once).
    pub enabled: bool,
    /// `false` (the default): lines are drawn over everything, also what is in front of
    /// them. `true`: lines in the 3D world are hidden by nearer things, as meshes are.
    pub depth_test: bool,
    /// Draw every [`Collider`](crate::Collider)'s shape each frame.
    pub colliders: bool,
    /// Draw the triangles of every level's [`Collision`](crate::Collision) each frame:
    /// all of a small level, of a large one those around the camera.
    pub level: bool,
    /// The colours those are drawn in: colliders, triggers, level collision.
    pub collider_color: Color,
    /// The colour triggers are drawn in.
    pub trigger_color: Color,
    /// The colour level collision is drawn in.
    pub level_color: Color,
    lines: Vec<Line>,
    labels: Vec<Label>,
    /// How many of each there is room for.
    room: (usize, usize),
    dropped: u32,
    /// What the last frame drew and left out: (lines, labels, dropped).
    last: (u32, u32, u32),
}

impl Default for DebugDraw {
    fn default() -> Self {
        DebugDraw::with_capacity(2048, 64)
    }
}

impl DebugDraw {
    /// Room for this many lines and labels a frame. (A line takes 32 bytes, a label 52.)
    pub fn with_capacity(lines: usize, labels: usize) -> Self {
        DebugDraw {
            enabled: true,
            depth_test: false,
            colliders: false,
            level: false,
            collider_color: ps2_gs::Rgb(80, 255, 80),
            trigger_color: ps2_gs::Rgb(255, 220, 0),
            level_color: ps2_gs::Rgb(90, 160, 255),
            lines: Vec::with_capacity(lines),
            labels: Vec::with_capacity(labels),
            room: (lines, labels),
            dropped: 0,
            last: (0, 0, 0),
        }
    }

    /// Changes how many lines and labels fit in a frame. This allocates: do it once.
    pub fn set_capacity(&mut self, lines: usize, labels: usize) {
        self.lines = Vec::with_capacity(lines);
        self.labels = Vec::with_capacity(labels);
        self.room = (lines, labels);
    }

    /// How many lines and labels fit in a frame.
    pub fn capacity(&self) -> (usize, usize) {
        self.room
    }

    /// Lines and labels asked for so far this frame.
    pub fn queued(&self) -> (usize, usize) {
        (self.lines.len(), self.labels.len())
    }

    /// Lines and labels the last frame drew: the ones that were in view.
    pub fn drawn(&self) -> (u32, u32) {
        (self.last.0, self.last.1)
    }

    /// Lines and labels the last frame left out because there was no room for them.
    pub fn dropped(&self) -> u32 {
        self.last.2
    }

    fn push(&mut self, a: Vec3, b: Vec3, color: Color, flat: bool) {
        if !self.enabled {
            return;
        }
        if self.lines.len() < self.room.0 {
            self.lines.push(Line { a, b, color, flat });
        } else {
            self.dropped += 1;
        }
    }

    /// A line from `a` to `b`.
    pub fn line(&mut self, a: Vec3, b: Vec3, color: Color) {
        self.push(a, b, color, false);
    }

    /// A line from `from`, as long as `direction` is and the way it points, with a dot at
    /// its far end.
    pub fn ray(&mut self, from: Vec3, direction: Vec3, color: Color) {
        self.push(from, from + direction, color, false);
        self.point(from + direction, color);
    }

    /// A dot, the same few pixels across however far away it is.
    pub fn point(&mut self, at: Vec3, color: Color) {
        self.push(at, at, color, false);
    }

    /// Three short lines along the world's axes that cross at `at`, each `size` long.
    pub fn cross(&mut self, at: Vec3, size: f32, color: Color) {
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            self.push(
                at - axis * (size / 2.0),
                at + axis * (size / 2.0),
                color,
                false,
            );
        }
    }

    /// The edges of the box from `low` to `high`, along the world's axes.
    pub fn aabb(&mut self, low: Vec3, high: Vec3, color: Color) {
        let corner = |i: usize| {
            Vec3::new(
                if i & 1 == 0 { low.x } else { high.x },
                if i & 2 == 0 { low.y } else { high.y },
                if i & 4 == 0 { low.z } else { high.z },
            )
        };
        for i in 0..8 {
            // From each corner to the three that differ from it in one direction.
            for bit in [1, 2, 4] {
                if i & bit == 0 {
                    self.push(corner(i), corner(i | bit), color, false);
                }
            }
        }
    }

    /// The edges of the box that reaches `half` each way from `centre`.
    pub fn cuboid(&mut self, centre: Vec3, half: Vec3, color: Color) {
        self.aabb(centre - half, centre + half, color);
    }

    /// A circle round `centre` in the plane of the two directions `across` and `up`
    /// (each of length 1; the radius is `radius`).
    pub fn circle(&mut self, centre: Vec3, across: Vec3, up: Vec3, radius: f32, color: Color) {
        let at = |(cos, sin): (f32, f32)| centre + (across * cos + up * sin) * radius;
        for i in 0..SEGMENTS {
            self.push(at(TURN[i]), at(TURN[(i + 1) % SEGMENTS]), color, false);
        }
    }

    /// A ball: three circles, one round each of the world's axes.
    pub fn sphere(&mut self, centre: Vec3, radius: f32, color: Color) {
        self.circle(centre, Vec3::X, Vec3::Y, radius, color);
        self.circle(centre, Vec3::X, Vec3::Z, radius, color);
        self.circle(centre, Vec3::Z, Vec3::Y, radius, color);
    }

    /// An upright capsule (as [`Collision::sweep_capsule`](crate::Collision::sweep_capsule)
    /// has it): a ball of `radius` round every point from `half_height` below `centre`
    /// to as far above. Its two end balls, and four lines down its sides.
    pub fn capsule(&mut self, centre: Vec3, radius: f32, half_height: f32, color: Color) {
        let up = Vec3::Y * half_height;
        self.sphere(centre + up, radius, color);
        self.sphere(centre - up, radius, color);
        for side in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
            self.push(
                centre - up + side * radius,
                centre + up + side * radius,
                color,
                false,
            );
        }
    }

    /// The triangles of a level's collision that have a part within `reach` metres of
    /// `centre` (a box, seen along the world's axes), as their three edges. For a level
    /// too large to draw whole (as the `level` flag does round the camera). Not counted in
    /// [`CollisionStats`](crate::CollisionStats).
    pub fn collision_near(
        &mut self,
        collision: &crate::Collision,
        centre: Vec3,
        reach: f32,
        color: Color,
    ) {
        collision.each_near(centre, Vec3::splat(reach), |corners| {
            for i in 0..3 {
                self.push(corners[i], corners[(i + 1) % 3], color, false);
            }
        });
    }

    /// The grab points ([`Ledges`](crate::Ledges)) with a point within `reach` metres of
    /// `centre`: each a line along the edge, with a short tick out of the wall from its
    /// middle.
    pub fn ledges(&mut self, ledges: &crate::Ledges, centre: Vec3, reach: f32, color: Color) {
        for near in ledges.near(centre, reach) {
            let Some(ledge) = ledges.get(near.ledge) else {
                continue;
            };
            let (start, end) = (Vec3::from(ledge.start), Vec3::from(ledge.end));
            self.push(start, end, color, false);
            let middle = (start + end) * 0.5;
            self.push(middle, middle + Vec3::from(ledge.out) * 0.2, color, false);
        }
    }

    /// Where a sweep stopped: the shape where it touches (a capsule of `radius` and
    /// `half_height`, a ball if that is 0), a cross on the point touched, and a short
    /// line out of the surface along the normal.
    pub fn sweep_hit(
        &mut self,
        hit: &crate::SweepHit,
        radius: f32,
        half_height: f32,
        color: Color,
    ) {
        if half_height > 0.0 {
            self.capsule(hit.centre, radius, half_height, color);
        } else {
            self.sphere(hit.centre, radius, color);
        }
        self.cross(hit.point, radius.max(0.1), color);
        self.ray(hit.point, hit.normal * radius.max(0.25), color);
    }

    /// A capsule from `a` to `b` in any direction (as
    /// [`Overlaps::hits_in_capsule`](crate::Overlaps::hits_in_capsule) has it): its two
    /// end balls and four lines along its sides.
    pub fn capsule_between(&mut self, a: Vec3, b: Vec3, radius: f32, color: Color) {
        self.sphere(a, radius, color);
        self.sphere(b, radius, color);
        let along = b - a;
        // Two directions across the capsule, of length 1.
        let side = if along.length_squared() > 1e-12 {
            (along / sqrt(along.length_squared())).any_orthonormal_pair()
        } else {
            (Vec3::X, Vec3::Z)
        };
        for offset in [side.0, side.1, -side.0, -side.1] {
            self.push(a + offset * radius, b + offset * radius, color, false);
        }
    }

    /// A shot from `from` towards `to` and what it met first (from
    /// [`Overlaps::first_hit`](crate::Overlaps::first_hit) and the like): the line as far
    /// as the hit, a cross on the point and a short line out along the normal; the whole
    /// line, without a cross, when it met nothing.
    pub fn first_hit(&mut self, from: Vec3, to: Vec3, hit: Option<&crate::FirstHit>, color: Color) {
        match hit {
            Some(hit) => {
                self.push(from, hit.point(), color, false);
                self.cross(hit.point(), 0.2, color);
                self.push(hit.point(), hit.point() + hit.normal() * 0.3, color, false);
            }
            None => self.push(from, to, color, false),
        }
    }

    /// A level square of lines round `centre`, `size` metres a side with a line every
    /// `step` metres: something to judge distances by.
    pub fn grid(&mut self, centre: Vec3, size: f32, step: f32, color: Color) {
        if step <= 0.0 || size <= 0.0 {
            return;
        }
        let half = size / 2.0;
        // (Counted in whole steps, so that the last line is there whatever the rounding.)
        let lines = (size / step + 0.5) as u32;
        for i in 0..=lines {
            let along = (i as f32 * step).min(size) - half;
            self.push(
                centre + Vec3::new(along, 0.0, -half),
                centre + Vec3::new(along, 0.0, half),
                color,
                false,
            );
            self.push(
                centre + Vec3::new(-half, 0.0, along),
                centre + Vec3::new(half, 0.0, along),
                color,
                false,
            );
        }
    }

    /// Text at a point of the world, in the built-in font (capitals, digits and
    /// punctuation), centred over the point. At most 32 characters.
    pub fn label(&mut self, at: Vec3, text: &str, color: Color) {
        self.label_args(at, color, format_args!("{text}"));
    }

    /// The same for text put together on the spot, without allocating:
    /// `debug.label_args(at, colour, format_args!("HP {}", health))`.
    pub fn label_args(&mut self, at: Vec3, color: Color, text: core::fmt::Arguments) {
        self.write(at, color, text, false);
    }

    /// A line in the 2D world: pixels, (0, 0) at the centre, +y up, as a
    /// [`Quad`](crate::Quad)'s position.
    pub fn line_2d(&mut self, a: Vec2, b: Vec2, color: Color) {
        self.push(a.extend(0.0), b.extend(0.0), color, true);
    }

    /// The outline of a rectangle in the 2D world, `size` pixels, centred on `centre`:
    /// the frame round a [`Quad`](crate::Quad) or a [`Sprite`](crate::Sprite).
    pub fn rect_2d(&mut self, centre: Vec2, size: Vec2, color: Color) {
        let half = size / 2.0;
        let corners = [
            centre + Vec2::new(-half.x, -half.y),
            centre + Vec2::new(half.x, -half.y),
            centre + Vec2::new(half.x, half.y),
            centre + Vec2::new(-half.x, half.y),
        ];
        for i in 0..4 {
            self.line_2d(corners[i], corners[(i + 1) % 4], color);
        }
    }

    /// Text at a point of the 2D world.
    pub fn label_2d(&mut self, at: Vec2, text: &str, color: Color) {
        self.write(at.extend(0.0), color, format_args!("{text}"), true);
    }

    fn write(&mut self, at: Vec3, color: Color, text: core::fmt::Arguments, flat: bool) {
        if !self.enabled {
            return;
        }
        if self.labels.len() >= self.room.1 {
            self.dropped += 1;
            return;
        }
        let mut label = Label {
            at,
            color,
            flat,
            len: 0,
            text: [0; LABEL_BYTES],
        };
        let _ = core::fmt::Write::write_fmt(&mut Writer(&mut label), text);
        self.labels.push(label);
    }

    /// Whether there is anything to draw this frame.
    pub(crate) fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.labels.is_empty()
    }

    /// Forgets this frame's lines and labels, keeping the counts for the next frame to read.
    pub(crate) fn clear(&mut self, drawn: (u32, u32)) {
        self.last = (drawn.0, drawn.1, self.dropped);
        self.dropped = 0;
        self.lines.clear();
        self.labels.clear();
    }

    /// Sends this frame's lines and labels to the graphics chip. `scroll` is where the 2D
    /// camera is. Returns how many lines and labels were in view.
    pub(crate) fn flush(
        &self,
        screen: &Screen,
        packet: &mut Packet,
        font: &Font,
        view: &View,
        scroll: Vec2,
    ) -> (u32, u32) {
        let size = Vec2::new(screen.width as f32, screen.height as f32);
        let half = size / 2.0;
        let (low, high) = (Vec2::splat(-MARGIN), size + MARGIN);
        let scroll = Vec2::new(
            bevy_math::ops::round(scroll.x),
            bevy_math::ops::round(scroll.y),
        );
        let near = view.lens().near;
        // A point of the 2D world on the screen, and one of the 3D world as the camera
        // sees it (before the division by its distance).
        let flat = |at: Vec3| Vec2::new(half.x + at.x - scroll.x, half.y - at.y + scroll.y);
        let seen = |at: Vec3| view.to_clip * at.extend(1.0);
        let tested = self.depth_test && screen.has_depth();
        if tested {
            // Hidden by what is nearer, without hiding anything themselves.
            screen.begin_3d(packet);
            screen.depth_write(packet, false);
        }
        let mut drawn = (0, 0);
        for line in &self.lines {
            let ends = if line.flat {
                Some(((flat(line.a), 65535.0), (flat(line.b), 65535.0)))
            } else {
                clip_near(seen(line.a), seen(line.b), near)
                    .map(|(a, b)| (on_screen(a, half), on_screen(b, half)))
            };
            let Some(((a, depth_a), (b, depth_b))) = ends else {
                continue;
            };
            // A dot is a line with no length: a square three pixels across.
            let dot = (b - a).length_squared() < 0.01;
            let (a, b, width) = if dot {
                (a - Vec2::X, b + Vec2::X, 3.0)
            } else {
                (a, b, 1.0)
            };
            let Some((from, to)) = clip_to_rect(a, b, low, high) else {
                continue;
            };
            let part = |t: f32| (a + (b - a) * t, depth_a + (depth_b - depth_a) * t);
            let ((a, depth_a), (b, depth_b)) = (part(from), part(to));
            let corners = ribbon(a, b, width);
            let depth = |depth: f32| (depth + NEARER).clamp(0.0, 65535.0) as u32;
            let (near_a, near_b) = (depth(depth_a), depth(depth_b));
            let corner = |i: usize, depth: u32| (corners[i].0, corners[i].1, depth);
            screen.triangle_3d(
                packet,
                [corner(0, near_a), corner(1, near_a), corner(2, near_b)],
                line.color,
            );
            screen.triangle_3d(
                packet,
                [corner(0, near_a), corner(2, near_b), corner(3, near_b)],
                line.color,
            );
            drawn.0 += 1;
            if packet.quadwords() > crate::render::PACKET_LIMIT {
                packet.send();
            }
        }
        if tested {
            screen.begin_2d(packet);
        }
        for label in &self.labels {
            let at = if label.flat {
                Some(flat(label.at))
            } else {
                let clip = seen(label.at);
                (clip.w >= near && clip.w > 0.0).then(|| on_screen(clip, half).0)
            };
            let text = core::str::from_utf8(&label.text[..label.len as usize]).unwrap_or("");
            let (width, height) = Font::measure(text, 1);
            // Centred over the point, and only if all of it is on the screen.
            let Some(at) = at.map(|at| at - Vec2::new(width as f32 / 2.0, height as f32 + 2.0))
            else {
                continue;
            };
            let fits = at.x >= 0.0
                && at.y >= 0.0
                && at.x + width as f32 <= size.x
                && at.y + height as f32 <= size.y;
            if !fits {
                continue;
            }
            font.draw(
                screen,
                packet,
                text,
                at.x as i32,
                at.y as i32,
                1,
                label.color,
            );
            drawn.1 += 1;
            if packet.quadwords() > crate::render::PACKET_LIMIT {
                packet.send();
            }
        }
        drawn
    }
}

/// A point the camera sees (clip space, in front of it) as a place on the screen in
/// pixels from the top left, and its depth as the graphics chip counts it: 65535 at the
/// camera's `near` distance, 0 at `far`.
fn on_screen(clip: Vec4, half: Vec2) -> (Vec2, f32) {
    let ndc = clip.truncate() / clip.w;
    (
        Vec2::new(half.x + ndc.x * half.x, half.y - ndc.y * half.y),
        65535.0 * (1.0 - ndc.z),
    )
}

/// The part of the line from `a` to `b` (both as the camera sees them: `w` is the
/// distance in front of it) that is at least `near` in front of the camera. `None` if
/// all of it is nearer or behind.
pub(crate) fn clip_near(a: Vec4, b: Vec4, near: f32) -> Option<(Vec4, Vec4)> {
    let near = near.max(1e-4);
    match (a.w >= near, b.w >= near) {
        (true, true) => Some((a, b)),
        (false, false) => None,
        (a_in, _) => {
            let cut = a + (b - a) * ((near - a.w) / (b.w - a.w));
            Some(if a_in { (a, cut) } else { (cut, b) })
        }
    }
}

/// The part of the line from `a` to `b` inside the rectangle from `low` to `high`, as
/// how far along the line it starts and ends (0 is `a`, 1 is `b`). `None` if the line
/// misses the rectangle.
pub(crate) fn clip_to_rect(a: Vec2, b: Vec2, low: Vec2, high: Vec2) -> Option<(f32, f32)> {
    let (mut from, mut to) = (0.0f32, 1.0f32);
    let along = b - a;
    // One side at a time: `step` is how fast the line moves towards the side, `gap` how
    // far inside it the start is.
    for (step, gap) in [
        (-along.x, a.x - low.x),
        (along.x, high.x - a.x),
        (-along.y, a.y - low.y),
        (along.y, high.y - a.y),
    ] {
        if step == 0.0 {
            if gap < 0.0 {
                return None;
            }
        } else if step < 0.0 {
            from = from.max(gap / step);
        } else {
            to = to.min(gap / step);
        }
    }
    (from <= to).then_some((from, to))
}

/// The four corners of a line `width` pixels wide from `a` to `b`, in sixteenths of a
/// pixel from the top left of the screen, in order round it. The ends reach half the
/// width past `a` and `b`, so that lines that meet leave no gap at a corner.
pub(crate) fn ribbon(a: Vec2, b: Vec2, width: f32) -> [(i32, i32); 4] {
    ribbon_towards(a, b, (b - a).try_normalize().unwrap_or(Vec2::X), width)
}

/// [`ribbon`] for a line whose direction, a vector of length 1, is known.
///
/// The two ends and the half width become sixteenths each on their own, to the nearest
/// one, and only then are they added. So a level line one pixel wide is 16 sixteenths
/// high whatever the last bit of `direction` is. It has to be: a shape of 15 can lie
/// between two rows of pixels and draw nothing. (The console's floats give
/// 0.99999994 for the length of some directions where the PC's give 1.)
fn ribbon_towards(a: Vec2, b: Vec2, direction: Vec2, width: f32) -> [(i32, i32); 4] {
    // To the nearest whole number: moved up to where all are positive, since a cast
    // cuts towards zero, and back.
    let nearest = |v: f32| (v + 4096.5) as i32 - 4096;
    let sixteenths = |v: Vec2| (nearest(v.x * 16.0), nearest(v.y * 16.0));
    let along = sixteenths(direction * (width / 2.0));
    let side = (-along.1, along.0);
    // The chip draws the pixels whose top left corner is inside a shape. Half a pixel
    // up and left (less a sixteenth) puts the pixel a point is in under the line.
    let fine = |at: Vec2| {
        let (x, y) = sixteenths(at);
        (x - 7, y - 7)
    };
    let (a, b) = (fine(a), fine(b));
    [
        (a.0 - along.0 + side.0, a.1 - along.1 + side.1),
        (a.0 - along.0 - side.0, a.1 - along.1 - side.1),
        (b.0 + along.0 - side.0, b.1 + along.1 - side.1),
        (b.0 + along.0 + side.0, b.1 + along.1 + side.1),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = ps2_gs::Rgb(255, 0, 0);

    #[test]
    fn a_line_inside_the_screen_is_kept_whole() {
        let (low, high) = (Vec2::ZERO, Vec2::new(640.0, 512.0));
        let whole = clip_to_rect(Vec2::new(10.0, 10.0), Vec2::new(600.0, 500.0), low, high);
        assert_eq!(whole, Some((0.0, 1.0)));
    }

    #[test]
    fn a_line_across_the_screen_is_cut_at_its_edges() {
        let (low, high) = (Vec2::ZERO, Vec2::new(640.0, 512.0));
        let (a, b) = (Vec2::new(-640.0, 100.0), Vec2::new(1280.0, 100.0));
        let (from, to) = clip_to_rect(a, b, low, high).unwrap();
        let at = |t: f32| a + (b - a) * t;
        assert!((at(from).x - 0.0).abs() < 1e-3 && (at(to).x - 640.0).abs() < 1e-3);
        // Steeply through a corner: cut by two different sides.
        let (a, b) = (Vec2::new(-10.0, -20.0), Vec2::new(30.0, 60.0));
        let (from, to) = clip_to_rect(a, b, low, high).unwrap();
        assert!((at_of(a, b, from) - Vec2::new(0.0, 0.0)).length() < 1e-3);
        assert_eq!(to, 1.0);
    }

    fn at_of(a: Vec2, b: Vec2, t: f32) -> Vec2 {
        a + (b - a) * t
    }

    #[test]
    fn a_line_that_misses_the_screen_is_dropped() {
        let (low, high) = (Vec2::ZERO, Vec2::new(640.0, 512.0));
        // Beside it, above it, and past a corner without touching.
        for (a, b) in [
            (Vec2::new(-5.0, 0.0), Vec2::new(-5.0, 512.0)),
            (Vec2::new(0.0, -1.0), Vec2::new(640.0, -1.0)),
            (Vec2::new(-100.0, 50.0), Vec2::new(50.0, -100.0)),
            (Vec2::new(700.0, 600.0), Vec2::new(900.0, 800.0)),
        ] {
            assert_eq!(clip_to_rect(a, b, low, high), None);
        }
        // A dot (no length) is kept inside and dropped outside.
        let dot = Vec2::new(5.0, 5.0);
        assert_eq!(clip_to_rect(dot, dot, low, high), Some((0.0, 1.0)));
        let dot = Vec2::new(-5.0, 5.0);
        assert_eq!(clip_to_rect(dot, dot, low, high), None);
    }

    #[test]
    fn a_line_through_the_camera_is_cut_in_front_of_it() {
        let (front, behind) = (
            Vec4::new(0.0, 0.0, 0.0, 5.0),
            Vec4::new(4.0, 0.0, 0.0, -3.0),
        );
        let (a, b) = clip_near(front, behind, 1.0).unwrap();
        assert_eq!(a, front);
        assert!((b.w - 1.0).abs() < 1e-5 && (b.x - 2.0).abs() < 1e-5);
        let (a, b) = clip_near(behind, front, 1.0).unwrap();
        assert!((a.w - 1.0).abs() < 1e-5 && b == front);
        assert!(clip_near(behind, behind, 1.0).is_none());
        assert_eq!(clip_near(front, front, 1.0), Some((front, front)));
    }

    #[test]
    fn a_level_line_covers_one_row_of_pixels() {
        // The pixels whose top left corner (a whole number) is inside are drawn: for a
        // line along y = 100.5, that is row 100 and no other.
        let corners = ribbon(Vec2::new(10.0, 100.5), Vec2::new(20.0, 100.5), 1.0);
        let ys = corners.map(|corner| corner.1);
        let (top, bottom) = (*ys.iter().min().unwrap(), *ys.iter().max().unwrap());
        assert_eq!(bottom - top, 16);
        assert!(top > 99 * 16 && top <= 100 * 16 && bottom > 100 * 16 && bottom <= 101 * 16);
        // And it reaches half a pixel past each end.
        let xs = corners.map(|corner| corner.0);
        assert_eq!(xs.iter().max().unwrap() - xs.iter().min().unwrap(), 11 * 16);
    }

    #[test]
    fn the_last_bit_of_a_line_does_not_move_it() {
        // What a console made of (1, 0) and (0, -1), and of whole numbers of pixels: a
        // line that lost a sixteenth of its width there was not drawn at all.
        let less = |v: f32| f32::from_bits(v.to_bits() - 1);
        let (a, b) = (Vec2::new(20.0, 456.0), Vec2::new(120.0, 456.0));
        let level = ribbon(a, b, 1.0);
        assert_eq!(
            level,
            [(305, 7297), (305, 7281), (1921, 7281), (1921, 7297)]
        );
        assert_eq!(ribbon_towards(a, b, Vec2::new(less(1.0), 0.0), 1.0), level);
        assert_eq!(ribbon(a.map(less), b.map(less), 1.0), level);
        let (a, b) = (Vec2::new(320.0, 192.9455), Vec2::new(320.0, 152.5505));
        let upright = ribbon_towards(a, b, Vec2::NEG_Y, 1.0);
        assert_eq!(
            ribbon_towards(a, b, Vec2::new(0.0, -less(1.0)), 1.0),
            upright
        );
        // Off the screen, where the numbers are negative, it is as wide.
        let corners = ribbon(Vec2::new(-2.0, -1.3), Vec2::new(9.0, -1.3), 1.0);
        assert_eq!(corners[0].1 - corners[1].1, 16);
    }

    #[test]
    fn more_than_there_is_room_for_is_counted_not_kept() {
        let mut debug = DebugDraw::with_capacity(10, 2);
        for i in 0..25 {
            debug.line(Vec3::ZERO, Vec3::splat(i as f32), RED);
        }
        for _ in 0..5 {
            debug.label(Vec3::ZERO, "A LABEL", RED);
        }
        assert_eq!(debug.queued(), (10, 2));
        debug.clear((10, 2));
        assert_eq!(debug.dropped(), 18);
        assert_eq!(debug.queued(), (0, 0));
        assert_eq!(debug.drawn(), (10, 2));
        // A sphere into room for ten lines: ten are kept, nothing breaks.
        debug.sphere(Vec3::ZERO, 1.0, RED);
        assert_eq!(debug.queued().0, 10);
        debug.clear((0, 0));
        assert_eq!(debug.dropped(), (SEGMENTS * 3 - 10) as u32);
    }

    #[test]
    fn shapes_are_made_of_the_lines_they_should_be() {
        let mut debug = DebugDraw::default();
        debug.aabb(Vec3::ZERO, Vec3::ONE, RED);
        assert_eq!(debug.queued().0, 12);
        debug.cross(Vec3::ZERO, 1.0, RED);
        assert_eq!(debug.queued().0, 15);
        debug.sphere(Vec3::ZERO, 1.0, RED);
        assert_eq!(debug.queued().0, 15 + 3 * SEGMENTS);
        // Every point of a circle is at its radius.
        let ring = &debug.lines[15..15 + SEGMENTS];
        assert!(ring.iter().all(|line| (line.a.length() - 1.0).abs() < 1e-5));
        debug.clear((0, 0));
        // Four metres in steps of one: five lines each way.
        debug.grid(Vec3::ZERO, 4.0, 1.0, RED);
        assert_eq!(debug.queued().0, 10);
        debug.clear((0, 0));
        debug.rect_2d(Vec2::ZERO, Vec2::splat(8.0), RED);
        assert_eq!(debug.queued().0, 4);
    }

    #[test]
    fn a_label_keeps_what_fits_and_nothing_is_drawn_when_switched_off() {
        let mut debug = DebugDraw::default();
        debug.label_args(Vec3::ZERO, RED, format_args!("HP {} OF {}", 7, 10));
        let label = debug.labels[0];
        assert_eq!(&label.text[..label.len as usize], b"HP 7 OF 10");
        debug.label(Vec3::ZERO, &"X".repeat(100), RED);
        assert_eq!(debug.labels[1].len as usize, LABEL_BYTES);
        debug.label(Vec3::ZERO, "CAFÉ", RED);
        assert_eq!(&debug.labels[2].text[..4], b"CAF?");
        debug.clear((0, 0));
        debug.enabled = false;
        debug.line(Vec3::ZERO, Vec3::ONE, RED);
        debug.label(Vec3::ZERO, "NO", RED);
        assert!(debug.is_empty());
    }
}
