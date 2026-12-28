//! Grab points (ledges): edges a character can take hold of, and the questions it asks
//! about them: "which ledges are near me?" ([`Ledges::near`]) and "can I vault over or
//! grab what is in front of me?" ([`vault_check`]).
//!
//! A ledge is where a floor that can be stood on meets a wall below it, with the ground
//! some way down in front of the wall and room for a character above the floor. The
//! asset converter finds them in a level's `COL_` collection and writes them into its
//! file, square by square of the ground (tools/gltf2scene.py, `find_ledges`); a level
//! made in code finds its own with [`Ledges::find`].
//!
//! Nothing here runs unless a game calls it: a game that never asks pays nothing but
//! the bytes of the file it already had.
//!
//! # The data in a `COL_` file
//!
//! After the collision cell (see `scene.rs`), at the very end of the file: the data
//! below, then u32 its length in bytes, then "LDGE". So it is found from the end, and
//! the scene loader, which stops at the cell, never reads it: a game that loads levels
//! but never asks for ledges has none of this code and none of the bytes in memory.
//!
//! ```text
//! f32 side of a square in metres, f32 origin x, f32 origin z (the squares' corner),
//! u16 squares across, u16 deep, u16 ledges;
//! (across x deep + 1) x u16: the first ledge of each square (ledges are sorted by
//! square; the last entry is the count);
//! each ledge: 3 f32 start, 3 f32 end, f32 outward x, f32 outward z (along the ground,
//! length 1). Each lies inside its square: the converter cuts longer ones.
//! ```
use crate::{Collision, SceneId, Scenes};
use alloc::vec::Vec;
use bevy_math::{Vec2, Vec3, Vec3A};
use core::ops::Range;
use ps2_rt::float::sqrt;

/// One straight grab edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    /// One end of the edge, in the world, in metres.
    pub start: Vec3A,
    /// The other end of the edge.
    pub end: Vec3A,
    /// Out of the wall, away from the floor on top: level (no up or down part), length 1.
    pub out: Vec3A,
}

impl Ledge {
    /// The point of the edge nearest `point`, and how far along it is (0 at the start,
    /// 1 at the end).
    pub fn closest(&self, point: Vec3A) -> (Vec3A, f32) {
        let along = self.end - self.start;
        let length = along.length_squared();
        let t = if length > 0.0 {
            ((point - self.start).dot(along) / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (self.start + along * t, t)
    }

    /// Metres from start to end.
    pub fn length(&self) -> f32 {
        sqrt((self.end - self.start).length_squared())
    }

    /// From start to end, length 1. With the outside on the right when looking down.
    pub fn along(&self) -> Vec3A {
        let along = self.end - self.start;
        along / sqrt(along.length_squared()).max(1e-20)
    }
}

/// A point on a ledge near a point asked about, from [`Ledges::near`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LedgePoint {
    /// The nearest point of the ledge.
    pub point: Vec3,
    /// Out of the wall (level, length 1): a character hanging there has its back this way.
    pub normal: Vec3,
    /// Along the ledge (length 1): the way to shuffle while hanging.
    pub along: Vec3,
    /// The height of the floor on top at that point: `point.y`.
    pub height: f32,
    /// Metres from the point asked about.
    pub distance: f32,
    /// Which ledge (see [`Ledges::get`]).
    pub ledge: usize,
}

/// A level's grab points, by square of the ground for quick lookup.
///
/// ```ignore
/// let ledges = Ledges::load("Island"); // once, when the level starts
/// for near in ledges.near(hands, 0.6) { /* near.point, near.normal, near.height */ }
/// ```
#[derive(Clone, Debug, Default)]
pub struct Ledges {
    ledges: Vec<Ledge>,
    /// The first ledge of each square, and one more entry: the count.
    first: Vec<u16>,
    origin: Vec2,
    size: (usize, usize),
    cell: f32,
    /// For the ledges of several levels side by side (the tiles of a large world, see
    /// [`crate::Tiles::ledges`]): each level's, by its place. A ledge's number is then
    /// its place times 65 536 plus its number in that level's, so that it stays the
    /// same while other tiles come and go. Empty otherwise.
    pub(crate) pieces: Vec<Option<Ledges>>,
}

/// Where a piece's ledge numbers start, in [`Ledges::pieces`].
pub(crate) const PIECE_SHIFT: u32 = 16;

/// The rules [`Ledges::find`] keeps to. The defaults are the converter's (its
/// `--ledge-...` options change them for a file).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LedgeRules {
    /// The least upward part of a floor's direction (0.8: within about 37° of level).
    pub top: f32,
    /// The most upward part of a wall's direction (0.35: within about 20° of upright).
    pub wall: f32,
    /// Metres: a shorter piece is no ledge.
    pub min_length: f32,
    /// Metres from the edge down to the ground in front of the wall: less is a step to
    /// walk up, not a ledge.
    pub min_drop: f32,
    /// Metres of room above the floor, a little way in from the edge: a ledge under a
    /// low ceiling is none.
    pub headroom: f32,
    /// Side of a lookup square in metres (larger in a level more than 64 squares wide).
    pub cell: f32,
}

impl Default for LedgeRules {
    fn default() -> Self {
        LedgeRules {
            top: 0.8,
            wall: 0.35,
            min_length: 0.3,
            min_drop: 0.5,
            headroom: 1.8,
            cell: 4.0,
        }
    }
}

/// How far in from the edge the room above is looked for, and how far apart along a
/// ledge (metres). The same as the converter's.
const INSET: f32 = 0.3;
const SAMPLE: f32 = 0.25;

impl Ledges {
    /// The grab points the asset converter wrote into the `COL_` file of the level
    /// `name` (`assets/collision/COL_<name>.scn`, the file
    /// [`Scenes::load_level`](crate::Scenes::load_level) reads for its collision): the
    /// file is read again for them. Empty if there is no such file, if it has none, or
    /// if they are cut short. Reads a file and allocates: once, when the level starts.
    pub fn load(name: &str) -> Ledges {
        ps2_rt::fs::asset(&alloc::format!("collision/COL_{name}.scn"))
            .map(|file| Ledges::from_file(&file))
            .unwrap_or_default()
    }

    /// The grab points at the end of a converted `COL_` file's contents (for a file
    /// built into the program with `include_bytes!`, or read by the game). Empty if it
    /// has none or they are cut short.
    pub fn from_file(file: &[u8]) -> Ledges {
        // The end of the file: the data, u32 its length, "LDGE".
        let Some((rest, b"LDGE")) = file.split_last_chunk::<4>() else {
            return Ledges::default();
        };
        let Some((data, length)) = rest.split_last_chunk::<4>() else {
            return Ledges::default();
        };
        let length = u32::from_le_bytes(*length) as usize;
        data.len()
            .checked_sub(length)
            .and_then(|start| decode(&data[start..]))
            .unwrap_or_default()
    }

    /// Finds the grab points among a level's triangles by the converter's rule: for a
    /// level made in code. The corners of triangles that share an edge must be the same
    /// (to the millimetre). Slow for a large level and allocates: once, when the level
    /// is built.
    pub fn find(collision: &Collision, rules: &LedgeRules) -> Ledges {
        if let Some(pieces) = &collision.pieces {
            // The collision of several tiles: each tile's ledges, in the same places.
            let mut out = Ledges::default();
            pieces.each(&mut |base, piece| {
                let place = base >> PIECE_SHIFT;
                if out.pieces.len() <= place {
                    out.pieces.resize(place + 1, None);
                }
                out.pieces[place] = Some(Ledges::find(piece, rules));
            });
            return out;
        }
        Ledges::from_ledges(find_ledges(collision, rules), rules.cell)
    }

    /// The grab points of a level loaded by [`Scenes::load_level`] (or
    /// [`Levels`](crate::Levels)), from its `COL_` file: once a game has called
    /// [`Scenes::keep_ledges`] before loading it, the loader keeps that part of the file
    /// beside the level's collision, unread until this is called, so nothing is read
    /// twice. Without that, none (use [`Ledges::load`]). Allocates: once, when the
    /// level starts.
    pub fn of_level(scenes: &Scenes, level: SceneId) -> Ledges {
        Ledges::from_file(scenes.ledge_bytes(level))
    }

    /// Moves every ledge by `by` (for a level placed away from where it was exported).
    pub fn translate(&mut self, by: Vec3) {
        let by = Vec3A::from(by);
        for ledge in &mut self.ledges {
            ledge.start += by;
            ledge.end += by;
        }
        self.origin += Vec2::new(by.x, by.z);
        for piece in self.pieces.iter_mut().flatten() {
            piece.translate(by.into());
        }
    }

    /// Leaves out every ledge that lies along the edge of the square from `low` to `high`
    /// (seen from above, within `margin` metres of it, and along it): where a tile meets
    /// the next one, an edge of the ground is no ledge. Returns how many were left out.
    pub fn drop_along_square(&mut self, low: Vec2, high: Vec2, margin: f32) -> usize {
        let on_edge = |a: Vec3A, b: Vec3A| {
            let near = |v: f32, line: f32| (v - line).abs() <= margin;
            (near(a.x, low.x) && near(b.x, low.x))
                || (near(a.x, high.x) && near(b.x, high.x))
                || (near(a.z, low.y) && near(b.z, low.y))
                || (near(a.z, high.y) && near(b.z, high.y))
        };
        let before = self.ledges.len();
        let kept: Vec<Ledge> = self
            .ledges
            .iter()
            .filter(|ledge| !on_edge(ledge.start, ledge.end))
            .copied()
            .collect();
        let dropped = before - kept.len();
        if dropped > 0 {
            let cell = self.cell;
            *self = Ledges::from_ledges(kept, cell);
        }
        dropped
    }

    /// Ledges of your own, put in squares of `cell` metres (a ledge that crosses from
    /// one square into another is cut in two there).
    pub fn from_ledges(ledges: Vec<Ledge>, cell: f32) -> Ledges {
        let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for ledge in &ledges {
            for p in [ledge.start, ledge.end] {
                low = low.min(Vec2::new(p.x, p.z));
                high = high.max(Vec2::new(p.x, p.z));
            }
        }
        if ledges.is_empty() {
            return Ledges::default();
        }
        let wide = (high - low).max_element();
        let cell = if cell >= 0.5 { cell } else { 4.0 }.max(wide / 63.5);
        let size = (
            (((high.x - low.x) / cell) as usize).min(63) + 1,
            (((high.y - low.y) / cell) as usize).min(63) + 1,
        );
        let square = |p: Vec3A| {
            let x = (((p.x - low.x) / cell).max(0.0) as usize).min(size.0 - 1);
            let z = (((p.z - low.y) / cell).max(0.0) as usize).min(size.1 - 1);
            z * size.0 + x
        };
        let mut pieces: Vec<(usize, Ledge)> = Vec::new();
        for ledge in ledges {
            // Where it crosses a line of the grid, as fractions of its length.
            let mut cuts: Vec<f32> = alloc::vec![0.0, 1.0];
            for (a, b, origin) in [
                (ledge.start.x, ledge.end.x, low.x),
                (ledge.start.z, ledge.end.z, low.y),
            ] {
                let (a, b) = (a - origin, b - origin);
                if (b - a).abs() > 1e-9 {
                    let first = (a.min(b) / cell) as i32 + 1;
                    let last = (a.max(b) / cell) as i32;
                    for line in first..=last {
                        let t = (line as f32 * cell - a) / (b - a);
                        if t > 0.0 && t < 1.0 {
                            cuts.push(t);
                        }
                    }
                }
            }
            cuts.sort_unstable_by(f32::total_cmp);
            for pair in cuts.windows(2) {
                if pair[1] - pair[0] < 1e-6 {
                    continue;
                }
                let along = ledge.end - ledge.start;
                let piece = Ledge {
                    start: ledge.start + along * pair[0],
                    end: ledge.start + along * pair[1],
                    out: ledge.out,
                };
                pieces.push((square((piece.start + piece.end) * 0.5), piece));
            }
        }
        pieces.truncate(u16::MAX as usize);
        // (Unstable: smaller code, and the order within a square does not matter.)
        pieces.sort_unstable_by_key(|&(square, _)| square);
        let mut first = Vec::with_capacity(size.0 * size.1 + 1);
        let mut at = 0;
        for square in 0..=size.0 * size.1 {
            while at < pieces.len() && pieces[at].0 < square {
                at += 1;
            }
            first.push(at as u16);
        }
        Ledges {
            ledges: pieces.into_iter().map(|(_, ledge)| ledge).collect(),
            first,
            origin: low,
            size,
            cell,
            pieces: Vec::new(),
        }
    }

    /// Number of ledge pieces.
    pub fn len(&self) -> usize {
        self.ledges.len() + self.pieces.iter().flatten().map(Ledges::len).sum::<usize>()
    }

    /// True when there are no ledge pieces.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// One ledge piece, by its number.
    pub fn get(&self, ledge: usize) -> Option<&Ledge> {
        if !self.pieces.is_empty() {
            let piece = self.pieces.get(ledge >> PIECE_SHIFT)?.as_ref()?;
            return piece.get(ledge & ((1 << PIECE_SHIFT) - 1));
        }
        self.ledges.get(ledge)
    }

    /// Every ledge piece, square by square (with the ledges of several tiles: tile by
    /// tile).
    pub fn iter(&self) -> impl Iterator<Item = &Ledge> {
        self.ledges.iter().chain(
            self.pieces
                .iter()
                .flatten()
                .flat_map(|piece| piece.ledges.iter()),
        )
    }

    /// Side of a lookup square, in metres.
    pub fn cell_size(&self) -> f32 {
        self.cell
    }

    /// The ledges with a point within `reach` metres of `point`, each with its point
    /// nearest to it. Looks only at the squares within `reach`: keep it small (a
    /// character's arm, not the level). Allocates nothing.
    pub fn near(&self, point: Vec3, reach: f32) -> impl Iterator<Item = LedgePoint> + '_ {
        let pieces = self.pieces.iter().enumerate();
        let others = pieces.flat_map(move |(place, piece)| {
            piece.iter().flat_map(move |piece| {
                piece.near_own(point, reach).map(move |mut near| {
                    near.ledge |= place << PIECE_SHIFT;
                    near
                })
            })
        });
        self.near_own(point, reach).chain(others)
    }

    /// [`Ledges::near`] among this level's own ledges.
    fn near_own(&self, point: Vec3, reach: f32) -> impl Iterator<Item = LedgePoint> + '_ {
        let p = Vec3A::from(point);
        let reach = reach.max(0.0);
        let xs = self.span(p.x - reach, p.x + reach, self.origin.x, self.size.0);
        let zs = self.span(p.z - reach, p.z + reach, self.origin.y, self.size.1);
        zs.flat_map(move |z| xs.clone().map(move |x| z * self.size.0 + x))
            .flat_map(move |square| self.first[square] as usize..self.first[square + 1] as usize)
            .filter_map(move |number| {
                let ledge = &self.ledges[number];
                let (q, _) = ledge.closest(p);
                let gap = (q - p).length_squared();
                (gap <= reach * reach).then(|| LedgePoint {
                    point: q.into(),
                    normal: ledge.out.into(),
                    along: ledge.along().into(),
                    height: q.y,
                    distance: sqrt(gap),
                    ledge: number,
                })
            })
    }

    /// The nearest point of any ledge within `reach` metres of `point`.
    pub fn nearest(&self, point: Vec3, reach: f32) -> Option<LedgePoint> {
        self.near(point, reach)
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }

    /// The squares from `low` to `high` along one axis.
    fn span(&self, low: f32, high: f32, origin: f32, count: usize) -> Range<usize> {
        let (low, high) = ((low - origin) / self.cell, (high - origin) / self.cell);
        // (Also an empty set of ledges, and a point that is not a number.)
        if count == 0 || !(high >= 0.0 && low < count as f32) {
            return 0..0;
        }
        low.max(0.0) as usize..(high as usize).min(count - 1) + 1
    }
}

impl Scenes {
    /// The grab points of a level, from its `COL_` file: the same as
    /// [`Ledges::of_level`]. Allocates: once, when the level starts.
    pub fn ledges(&self, level: SceneId) -> Ledges {
        Ledges::of_level(self, level)
    }
}

/// The grab points as the converter writes them (see the top of this file).
fn decode(data: &[u8]) -> Option<Ledges> {
    let mut r = Bytes(data);
    let (cell, x, z) = (r.f32()?, r.f32()?, r.f32()?);
    let (across, deep, count) = (r.u16()?, r.u16()?, r.u16()?);
    if across == 0 || deep == 0 || across > 64 || deep > 64 || cell.is_nan() || cell <= 0.0 {
        return None;
    }
    let mut first = Vec::with_capacity(across * deep + 1);
    for _ in 0..=across * deep {
        let n = r.u16()?;
        // In order, and the last is the count.
        if n > count || first.last().is_some_and(|&last| n < last as usize) {
            return None;
        }
        first.push(n as u16);
    }
    if first.last() != Some(&(count as u16)) {
        return None;
    }
    let mut ledges = Vec::with_capacity(count);
    for _ in 0..count {
        let mut v = [0.0f32; 8];
        for value in &mut v {
            *value = r.f32()?;
        }
        ledges.push(Ledge {
            start: Vec3A::new(v[0], v[1], v[2]),
            end: Vec3A::new(v[3], v[4], v[5]),
            out: Vec3A::new(v[6], 0.0, v[7]),
        });
    }
    Some(Ledges {
        ledges,
        first,
        origin: Vec2::new(x, z),
        size: (across, deep),
        cell,
        pieces: Vec::new(),
    })
}

/// Little-endian numbers from the front of some bytes.
struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }

    fn f32(&mut self) -> Option<f32> {
        self.take().map(f32::from_le_bytes)
    }

    fn u16(&mut self) -> Option<usize> {
        self.take().map(|b| u16::from_le_bytes(b) as usize)
    }
}

/// A corner to the millimetre, so that the corners of separate triangles meet.
fn key(p: Vec3) -> [i32; 3] {
    let mm = |v: f32| {
        let v = v * 1000.0;
        (if v < 0.0 { v - 0.5 } else { v + 0.5 }) as i32
    };
    [mm(p.x), mm(p.y), mm(p.z)]
}

fn unkey(k: [i32; 3]) -> Vec3A {
    Vec3A::new(k[0] as f32, k[1] as f32, k[2] as f32) / 1000.0
}

/// The converter's rule (tools/gltf2scene.py, `find_ledges`), for a level made in code.
fn find_ledges(collision: &Collision, rules: &LedgeRules) -> Vec<Ledge> {
    let triangles = &collision.triangles;
    let normals: Vec<Option<Vec3A>> = triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(Vec3A::from);
            let n = (b - a).cross(c - a);
            let length = sqrt(n.length_squared());
            (length > 1e-12).then(|| n / length)
        })
        .collect();
    // Every edge of every triangle: its two corners in order, the triangle, and the
    // triangle's third corner.
    let mut edges: Vec<([i32; 3], [i32; 3], usize, Vec3)> = Vec::with_capacity(triangles.len() * 3);
    for (number, t) in triangles.iter().enumerate() {
        for j in 0..3 {
            let (ka, kb) = (key(t[j]), key(t[(j + 1) % 3]));
            if ka != kb {
                edges.push((ka.min(kb), ka.max(kb), number, t[(j + 2) % 3]));
            }
        }
    }
    edges.sort_unstable_by_key(|e| (e.0, e.1, e.2));
    // (start key, end key, start, end, out)
    let mut pieces: Vec<([i32; 3], [i32; 3], Ledge)> = Vec::new();
    for users in edges.chunk_by(|a, b| a.0 == b.0 && a.1 == b.1) {
        let (ka, kb) = (users[0].0, users[0].1);
        let (a, b) = (unkey(ka), unkey(kb));
        let across = sqrt((b.x - a.x) * (b.x - a.x) + (b.z - a.z) * (b.z - a.z));
        if across < 1e-4 || (b.y - a.y).abs() > 0.5 * across {
            continue;
        }
        let low = a.y.min(b.y) - 0.05;
        for &(_, _, number, third) in users {
            if normals[number].is_none_or(|n| n.y.abs() < rules.top) {
                continue;
            }
            let wall_below = users.iter().any(|&(_, _, other, corner)| {
                other != number
                    && normals[other].is_some_and(|n| n.y.abs() <= rules.wall)
                    && corner.y < low
            });
            if !wall_below {
                continue;
            }
            let mut out = Vec3A::new((b.z - a.z) / across, 0.0, -(b.x - a.x) / across);
            if out.dot(Vec3A::from(third) - a) > 0.0 {
                out = -out;
            }
            // With the outside on the right.
            let forwards = (b - a).dot(Vec3A::new(-out.z, 0.0, out.x)) >= 0.0;
            let (ks, ke, s, e) = if forwards {
                (ka, kb, a, b)
            } else {
                (kb, ka, b, a)
            };
            pieces.push((
                ks,
                ke,
                Ledge {
                    start: s,
                    end: e,
                    out,
                },
            ));
        }
    }
    // Pieces that carry on from one another in a straight line become one.
    let mut joined = true;
    while joined {
        joined = false;
        'look: for i in 0..pieces.len() {
            for j in 0..pieces.len() {
                let (first, next) = (&pieces[i], &pieces[j]);
                if i != j
                    && first.1 == next.0
                    && (first.2.out - next.2.out).length_squared() < 1e-6
                    && first.2.along().dot(next.2.along()) > 0.999
                {
                    let (end_key, end) = (next.1, next.2.end);
                    pieces[i].1 = end_key;
                    pieces[i].2.end = end;
                    pieces.swap_remove(j);
                    joined = true;
                    break 'look;
                }
            }
        }
    }
    let mut kept = Vec::new();
    for (_, _, ledge) in pieces {
        room_along(collision, ledge, rules, &mut kept);
    }
    kept
}

/// The parts of a ledge with the ground far enough below and room above, looked at
/// every [`SAMPLE`] metres along it.
fn room_along(collision: &Collision, ledge: Ledge, rules: &LedgeRules, kept: &mut Vec<Ledge>) {
    let length = ledge.length();
    let steps = ((length / SAMPLE) as usize + ((length / SAMPLE) % 1.0 > 0.0) as usize).max(1);
    let down = Vec3::NEG_Y;
    let good = |k: usize| {
        let t = (k as f32 + 0.5) / steps as f32;
        let p = ledge.start + (ledge.end - ledge.start) * t;
        let outside: Vec3 = (p + ledge.out * 0.1 - Vec3A::Y * 0.05).into();
        let drop_ok = collision
            .ray(outside, down, 1000.0)
            .is_none_or(|hit| hit.distance + 0.05 >= rules.min_drop);
        let clear = INSET + 0.05;
        let inside: Vec3 = (p - ledge.out * INSET + Vec3A::Y * clear).into();
        let free = rules.headroom <= clear
            || collision
                .ray(inside, Vec3::Y, rules.headroom - clear)
                .is_none();
        drop_ok && free
    };
    let mut k = 0;
    while k < steps {
        if !good(k) {
            k += 1;
            continue;
        }
        let first = k;
        while k < steps && good(k) {
            k += 1;
        }
        let (t0, t1) = (first as f32 / steps as f32, k as f32 / steps as f32);
        if (t1 - t0) * length >= rules.min_length - 1e-4 {
            let along = ledge.end - ledge.start;
            kept.push(Ledge {
                start: ledge.start + along * t0,
                end: ledge.start + along * t1,
                out: ledge.out,
            });
        }
    }
}

/// A character's size and what it can reach, for [`vault_check`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climber {
    /// Its capsule: radius and whole height, feet to head, in metres.
    pub radius: f32,
    /// The capsule's whole height, feet to head, in metres. 1.8 by default.
    pub height: f32,
    /// How far in front of its body its hands reach.
    pub reach: f32,
    /// Ledges from `vault_low` to `vault_high` above the feet are vaulted (waist to
    /// chest); higher ones up to `grab_high` are grabbed. Lower ones are stepped or
    /// jumped onto: not a ledge move.
    pub vault_low: f32,
    /// The highest ledge above the feet that is vaulted, in metres. 1.3 by default.
    pub vault_high: f32,
    /// The highest ledge above the feet that is grabbed, in metres. 2.3 by default.
    pub grab_high: f32,
    /// Feet to hands with the arms up, hanging.
    pub hands_up: f32,
    /// The thickest thing vaulted over (a fence, a low wall), in metres.
    pub over: f32,
}

impl Default for Climber {
    fn default() -> Self {
        Climber {
            radius: 0.35,
            height: 1.8,
            reach: 0.5,
            vault_low: 0.5,
            vault_high: 1.3,
            grab_high: 2.3,
            hands_up: 2.0,
            over: 1.0,
        }
    }
}

/// What a character can do with a ledge in front of it, from [`vault_check`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LedgeMove {
    /// The ledge is low enough to vault: over it, or up onto it.
    Vault(Vault),
    /// The ledge is higher: it can be grabbed and hung from.
    Grab(Grab),
}

/// A vault: over a low wall, or up onto a low block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vault {
    /// Where the feet land: on top (`onto`), or on the far side.
    pub over_to: Vec3,
    /// The point of the ledge vaulted over (put a hand there).
    pub top: Vec3,
    /// How high the ledge is above the feet.
    pub height: f32,
    /// Out of the wall, towards where the character stands (level, length 1).
    pub normal: Vec3,
    /// True when the feet land on top; false when they land beyond.
    pub onto: bool,
}

/// A grab: a ledge too high to vault, hung from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grab {
    /// Where the hands hold: the point of the ledge.
    pub hands: Vec3,
    /// Where the feet are while hanging: below the hands, a radius out from the wall
    /// (no lower than the feet were).
    pub hang: Vec3,
    /// How high the ledge is above the feet that asked.
    pub height: f32,
    /// Out of the wall (level, length 1): the character's back is this way.
    pub normal: Vec3,
    /// Along the ledge (length 1).
    pub along: Vec3,
    /// Where the feet stand after climbing up, if there is room on top (or beyond, for
    /// a thin wall).
    pub up_to: Option<Vec3>,
}

/// Can a character standing with its feet at `feet`, facing `facing` (any length; only
/// its direction along the ground counts), vault over or grab a ledge in front of it?
///
/// It looks for the nearest ledge that the character faces (within 60°), whose edge is
/// within its radius plus `reach` along the ground, from `vault_low` to `grab_high`
/// above its feet:
/// - up to `vault_high`: a [`Vault`], if there is room to land: on top, or beyond a
///   wall no thicker than `over`;
/// - higher: a [`Grab`], if there is room to hang.
///
/// `None` when there is nothing to do. A few lookups and capsule overlaps: cheap enough
/// every frame the jump button is pressed, not needed in between.
pub fn vault_check(
    collision: &Collision,
    ledges: &Ledges,
    feet: Vec3,
    facing: Vec3,
    body: &Climber,
) -> Option<LedgeMove> {
    let facing = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
    if facing == Vec3::ZERO {
        return None;
    }
    let ahead = body.radius + body.reach;
    let span = (body.grab_high - body.vault_low).max(0.0) * 0.5;
    let middle = feet + Vec3::Y * (body.vault_low + span);
    let search = sqrt(ahead * ahead + span * span) + 0.01;
    let mut best: Option<(f32, Vec3, Vec3, Vec3)> = None;
    for near in ledges.near(middle, search) {
        let Some(ledge) = ledges.get(near.ledge) else {
            continue;
        };
        // The point of the edge nearest the feet, seen from above.
        let (q, _) = ledge.closest(Vec3A::new(feet.x, near.point.y, feet.z));
        let height = q.y - feet.y;
        if height < body.vault_low || height > body.grab_high {
            continue;
        }
        let normal: Vec3 = ledge.out.into();
        let off = Vec3::new(feet.x - q.x, 0.0, feet.z - q.z);
        let distance = sqrt(off.length_squared());
        // Too far, standing on top of it, or not facing it.
        if distance > ahead || off.dot(normal) < -0.05 || facing.dot(-normal) < 0.5 {
            continue;
        }
        if best.is_none_or(|(known, ..)| distance < known) {
            best = Some((distance, q.into(), normal, ledge.along().into()));
        }
    }
    let (_, top, normal, along) = best?;
    let height = top.y - feet.y;
    if height <= body.vault_high {
        let (over_to, onto) = landing(collision, top, normal, body)?;
        return Some(LedgeMove::Vault(Vault {
            over_to,
            top,
            height,
            normal,
            onto,
        }));
    }
    let mut hang = top + normal * (body.radius + 0.02);
    hang.y = (top.y - body.hands_up).max(feet.y);
    if !fits(collision, hang, body) {
        return None;
    }
    Some(LedgeMove::Grab(Grab {
        hands: top,
        hang,
        height,
        normal,
        along,
        up_to: landing(collision, top, normal, body).map(|(to, _)| to),
    }))
}

/// Whether the character's capsule, a little slimmer and lifted off the floor, has room
/// with its feet at `feet`.
pub(crate) fn fits(collision: &Collision, feet: Vec3, body: &Climber) -> bool {
    let half = (body.height * 0.5 - body.radius).max(0.0);
    !collision.overlap_capsule(
        feet + Vec3::Y * (half + body.radius + 0.02),
        (body.radius - 0.01).max(0.01),
        half,
    )
}

/// Where the feet land going over the ledge at `top`: on top if the floor goes on and
/// there is room; else beyond a thin wall, on the far side's ground.
pub(crate) fn landing(
    collision: &Collision,
    top: Vec3,
    normal: Vec3,
    body: &Climber,
) -> Option<(Vec3, bool)> {
    let spot = top - normal * (body.radius + 0.1);
    if let Some(y) = collision.ground(Vec3::new(spot.x, top.y + 0.1, spot.z), 0.2)
        && (y - top.y).abs() < 0.15
    {
        let feet = Vec3::new(spot.x, y, spot.z);
        return fits(collision, feet, body).then_some((feet, true));
    }
    // Across the top until the ground falls away: the far side.
    let mut d = body.radius + 0.1;
    while d <= body.over + 0.1 {
        let spot = top - normal * d;
        let below = collision.ground(Vec3::new(spot.x, top.y - 0.05, spot.z), 0.0);
        if below.is_none_or(|y| y < top.y - 0.2) {
            let far = top - normal * (d + body.radius + 0.05);
            // Over the top to there, just above it, nothing in the way: else the ground
            // "falls away" only because the spot is inside something solid (a shelf on a
            // wall, whose far side is the wall's inside).
            let over = top + Vec3::Y * 0.1;
            if collision
                .segment(over + normal * 0.05, Vec3::new(far.x, over.y, far.z))
                .is_some()
            {
                return None;
            }
            let y = collision.ground(Vec3::new(far.x, top.y - 0.05, far.z), 0.0)?;
            let feet = Vec3::new(far.x, y, far.z);
            return fits(collision, feet, body).then_some((feet, false));
        }
        d += 0.15;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    /// The twelve triangles of a box, corners anticlockwise from outside.
    fn block(low: Vec3, high: Vec3) -> [[Vec3; 3]; 12] {
        let corner = |i: usize| {
            Vec3::new(
                if i & 1 == 0 { low.x } else { high.x },
                if i & 2 == 0 { low.y } else { high.y },
                if i & 4 == 0 { low.z } else { high.z },
            )
        };
        const FACES: [[usize; 4]; 6] = [
            [1, 3, 7, 5],
            [0, 4, 6, 2],
            [2, 6, 7, 3],
            [0, 1, 5, 4],
            [4, 5, 7, 6],
            [0, 2, 3, 1],
        ];
        let mut out = [[Vec3::ZERO; 3]; 12];
        for (n, f) in FACES.iter().enumerate() {
            out[n * 2] = [corner(f[0]), corner(f[1]), corner(f[2])];
            out[n * 2 + 1] = [corner(f[0]), corner(f[2]), corner(f[3])];
        }
        out
    }

    /// A ground slab 20 m square, top at 0, with boxes on it.
    fn level(boxes: &[(Vec3, Vec3)]) -> Collision {
        let mut triangles: Vec<[Vec3; 3]> =
            block(Vec3::new(-10.0, -1.0, -10.0), Vec3::new(10.0, 0.0, 10.0)).to_vec();
        for &(low, high) in boxes {
            triangles.extend(block(low, high));
        }
        Collision::from_triangles(triangles)
    }

    fn at_height(ledges: &Ledges, y: f32) -> Vec<Ledge> {
        ledges
            .iter()
            .filter(|l| (l.start.y - y).abs() < 1e-3)
            .copied()
            .collect()
    }

    #[test]
    fn a_box_has_four_ledges_and_a_step_has_none() {
        let collision = level(&[
            (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 1.0, 1.0)),
            // A step: 0.3 m is walked up, not grabbed.
            (Vec3::new(4.0, 0.0, -1.0), Vec3::new(6.0, 0.3, 1.0)),
        ]);
        let ledges = Ledges::find(&collision, &LedgeRules::default());
        let top = at_height(&ledges, 1.0);
        // Four sides, each 2 m (cut where the 4 m squares' lines cross them).
        let length: f32 = top.iter().map(Ledge::length).sum();
        assert!((length - 8.0).abs() < 1e-3, "{length}");
        for ledge in &top {
            // Out is away from the box's middle, level, length 1.
            let middle = (ledge.start + ledge.end) * 0.5;
            assert!(ledge.out.dot(Vec3A::new(middle.x, 0.0, middle.z)) > 0.0);
            assert!((ledge.out.length() - 1.0).abs() < 1e-5 && ledge.out.y == 0.0);
            // The outside on the right, seen from above.
            assert!(
                ledge
                    .along()
                    .dot(Vec3A::new(-ledge.out.z, 0.0, ledge.out.x))
                    > 0.99
            );
        }
        assert!(at_height(&ledges, 0.3).is_empty());
        // The ground slab's own rim is a ledge too (with nothing below it).
        assert!(!at_height(&ledges, 0.0).is_empty());
    }

    #[test]
    fn no_ledge_under_a_low_ceiling() {
        let collision = level(&[
            (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 1.0, 1.0)),
            // A slab 1.2 m above the box's top, wider than it.
            (Vec3::new(-2.0, 2.2, -2.0), Vec3::new(2.0, 2.5, 2.0)),
        ]);
        let ledges = Ledges::find(&collision, &LedgeRules::default());
        assert!(at_height(&ledges, 1.0).is_empty());
        // With less headroom asked for, it is one again.
        let low = LedgeRules {
            headroom: 1.0,
            ..LedgeRules::default()
        };
        assert_eq!(at_height(&Ledges::find(&collision, &low), 1.0).len(), 4);
    }

    #[test]
    fn near_finds_the_nearest_point_in_the_squares_round_it() {
        let collision = level(&[(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 1.0, 1.0))]);
        let ledges = Ledges::find(&collision, &LedgeRules::default());
        let near: Vec<LedgePoint> = ledges.near(Vec3::new(0.3, 1.2, 1.4), 0.5).collect();
        assert_eq!(near.len(), 1);
        let n = near[0];
        assert!((n.point - Vec3::new(0.3, 1.0, 1.0)).length() < 1e-4);
        assert!((n.normal - Vec3::Z).length() < 1e-5 && n.height == 1.0);
        assert!((n.distance - sqrt(0.2 * 0.2 + 0.4 * 0.4)).abs() < 1e-4);
        // Near a corner, both sides; far away, none; outside the grid, none.
        assert_eq!(ledges.near(Vec3::new(1.1, 1.0, 1.1), 0.3).count(), 2);
        assert_eq!(ledges.near(Vec3::new(0.0, 1.0, 5.0), 0.5).count(), 0);
        assert_eq!(ledges.near(Vec3::new(500.0, 1.0, 5.0), 0.5).count(), 0);
        assert_eq!(ledges.near(Vec3::new(f32::NAN, 1.0, 5.0), 0.5).count(), 0);
        let nearest = ledges.nearest(Vec3::new(1.1, 1.0, 0.5), 1.0).unwrap();
        assert!((nearest.normal - Vec3::X).length() < 1e-5);
        assert!(Ledges::default().near(Vec3::ZERO, 10.0).next().is_none());
    }

    #[test]
    fn long_ledges_are_cut_at_the_squares() {
        let ledges = Ledges::from_ledges(
            vec![Ledge {
                start: Vec3A::new(0.0, 1.0, 0.0),
                end: Vec3A::new(10.0, 1.0, 0.0),
                out: Vec3A::NEG_Z,
            }],
            4.0,
        );
        assert_eq!(ledges.len(), 3);
        let total: f32 = ledges.iter().map(Ledge::length).sum();
        assert!((total - 10.0).abs() < 1e-4);
        // A point in the last square finds the piece there.
        let n = ledges.nearest(Vec3::new(9.0, 1.0, 0.5), 1.0).unwrap();
        assert!((n.point - Vec3::new(9.0, 1.0, 0.0)).length() < 1e-5);
    }

    /// The bytes the converter writes for some ledges (tools/gltf2scene.py, ledge_block).
    fn encode(ledges: &Ledges) -> Vec<u8> {
        let mut out = Vec::new();
        for v in [ledges.cell, ledges.origin.x, ledges.origin.y] {
            out.extend(v.to_le_bytes());
        }
        for v in [ledges.size.0, ledges.size.1, ledges.len()] {
            out.extend((v as u16).to_le_bytes());
        }
        for v in &ledges.first {
            out.extend(v.to_le_bytes());
        }
        for l in &ledges.ledges {
            for v in [
                l.start.x, l.start.y, l.start.z, l.end.x, l.end.y, l.end.z, l.out.x, l.out.z,
            ] {
                out.extend(v.to_le_bytes());
            }
        }
        out
    }

    #[test]
    fn ledges_read_from_a_file_are_the_same() {
        let collision = level(&[(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 1.0, 1.0))]);
        let found = Ledges::find(&collision, &LedgeRules::default());
        // The end of a COL_ file: whatever came before, the data, its length, "LDGE".
        let file = |data: &[u8]| {
            let mut file = alloc::vec![1u8, 2, 3];
            file.extend(data);
            file.extend((data.len() as u32).to_le_bytes());
            file.extend(b"LDGE");
            file
        };
        let read = Ledges::from_file(&file(&encode(&found)));
        assert_eq!(read.ledges, found.ledges);
        assert_eq!(read.first, found.first);
        // None there, cut short, or with squares out of order: nothing, rather than
        // wrong ledges.
        assert!(Ledges::from_file(&[1, 2, 3]).is_empty());
        assert!(Ledges::from_file(b"LDGE").is_empty());
        let mut short = encode(&found);
        short.pop();
        assert!(Ledges::from_file(&file(&short)).is_empty());
        let mut wrong = encode(&found);
        wrong[18] = 0xff;
        assert!(Ledges::from_file(&file(&wrong)).is_empty());
        // A file that is not there.
        assert!(Ledges::load("Nowhere").is_empty());
    }

    /// Not a check: the grab points in a converted `COL_` file, against the same rule
    /// run here on its triangles. `LEDGE_FILE=COL_x.scn cargo test -p bevy_ps2 --
    /// --ignored --nocapture converter_ledges`
    #[test]
    #[ignore]
    fn converter_ledges() {
        let Ok(path) = std::env::var("LEDGE_FILE") else {
            std::println!("LEDGE_FILE is not set: nothing to compare");
            return;
        };
        let bytes = std::fs::read(&path).expect("a converted COL_ file");
        let (triangles, _) = crate::scene::collision_file(&bytes).unwrap();
        let collision = Collision::from_triangles(triangles);
        let read = Ledges::from_file(&bytes);
        let found = Ledges::find(&collision, &LedgeRules::default());
        let metres = |l: &Ledges| l.iter().map(Ledge::length).sum::<f32>();
        std::println!(
            "{path}: from the file {} pieces, {:.1} m in {}x{} squares of {} m; found here {} pieces, {:.1} m",
            read.len(),
            metres(&read),
            read.size.0,
            read.size.1,
            read.cell,
            found.len(),
            metres(&found)
        );
        // What the questions cost on this machine (not a console): `near` within 1 m,
        // and `vault_check`, at points scattered over the ledges' squares.
        let (low, size) = (
            read.origin,
            read.cell * Vec2::new(read.size.0 as f32, read.size.1 as f32),
        );
        let mut seed = 7u32;
        let mut random = move || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / (1 << 24) as f32
        };
        let points: Vec<Vec3> = (0..10_000)
            .map(|_| {
                Vec3::new(
                    low.x + size.x * random(),
                    2.0 + 4.0 * random(),
                    low.y + size.y * random(),
                )
            })
            .collect();
        let start = std::time::Instant::now();
        let found_near: usize = points.iter().map(|&p| read.near(p, 1.0).count()).sum();
        let near_time = start.elapsed().as_secs_f64() / points.len() as f64;
        let start = std::time::Instant::now();
        let moves = points
            .iter()
            .filter(|&&p| {
                vault_check(
                    &collision,
                    &read,
                    p - Vec3::Y * 2.0,
                    Vec3::X,
                    &Climber::default(),
                )
                .is_some()
            })
            .count();
        let check_time = start.elapsed().as_secs_f64() / points.len() as f64;
        std::println!(
            "near(1 m): {:.2} us each, {found_near} ledge points found in all; vault_check: {:.2} us each, {moves} moves offered",
            near_time * 1e6,
            check_time * 1e6
        );
    }

    fn vault_level() -> Collision {
        level(&[
            // A fence 0.8 m high and 0.2 m thick, across x.
            (Vec3::new(-0.1, 0.0, -3.0), Vec3::new(0.1, 0.8, 3.0)),
            // A block 1.1 m high.
            (Vec3::new(3.0, 0.0, -1.0), Vec3::new(5.0, 1.1, 1.0)),
            // A block 2.1 m high.
            (Vec3::new(-6.0, 0.0, -1.0), Vec3::new(-4.0, 2.1, 1.0)),
            // A block 3 m high.
            (Vec3::new(-1.0, 0.0, 6.0), Vec3::new(1.0, 3.0, 8.0)),
        ])
    }

    #[test]
    fn vaults_and_grabs() {
        let collision = vault_level();
        let ledges = Ledges::find(&collision, &LedgeRules::default());
        let body = Climber::default();
        // Facing the fence from x = -0.7: over it, landing on the far side.
        let feet = Vec3::new(-0.7, 0.0, 0.5);
        match vault_check(&collision, &ledges, feet, Vec3::X, &body) {
            Some(LedgeMove::Vault(v)) => {
                assert!(!v.onto && (v.height - 0.8).abs() < 1e-4);
                assert!((v.top - Vec3::new(-0.1, 0.8, 0.5)).length() < 1e-4);
                assert!(v.over_to.x > 0.1 + body.radius && v.over_to.y == 0.0);
                assert!((v.normal + Vec3::X).length() < 1e-5);
            }
            other => panic!("{other:?}"),
        }
        // The same with the ledges of several tiles, where a number carries its tile's slot.
        let tiles = Ledges {
            pieces: vec![None, Some(ledges.clone())],
            ..Default::default()
        };
        assert_eq!(
            vault_check(&collision, &tiles, feet, Vec3::X, &body),
            vault_check(&collision, &ledges, feet, Vec3::X, &body)
        );
        // Facing away from it, or too far from it: nothing.
        assert!(vault_check(&collision, &ledges, feet, -Vec3::X, &body).is_none());
        assert!(
            vault_check(
                &collision,
                &ledges,
                Vec3::new(-2.0, 0.0, 0.5),
                Vec3::X,
                &body
            )
            .is_none()
        );
        // The 1.1 m block: onto it.
        match vault_check(
            &collision,
            &ledges,
            Vec3::new(2.4, 0.0, 0.0),
            Vec3::X,
            &body,
        ) {
            Some(LedgeMove::Vault(v)) => {
                assert!(v.onto && (v.over_to.y - 1.1).abs() < 1e-4 && v.over_to.x > 3.0);
            }
            other => panic!("{other:?}"),
        }
        // The 2.1 m block: a grab, hanging a radius out from its wall, with room on top.
        match vault_check(
            &collision,
            &ledges,
            Vec3::new(-3.4, 0.0, 0.2),
            -Vec3::X,
            &body,
        ) {
            Some(LedgeMove::Grab(g)) => {
                assert!((g.hands - Vec3::new(-4.0, 2.1, 0.2)).length() < 1e-4);
                assert!((g.hang.x - (-4.0 + body.radius + 0.02)).abs() < 1e-4);
                assert!((g.hang.y - 0.1).abs() < 1e-4);
                let up = g.up_to.unwrap();
                assert!((up.y - 2.1).abs() < 1e-4 && up.x < -4.0);
            }
            other => panic!("{other:?}"),
        }
        // The 3 m block is out of reach.
        assert!(
            vault_check(
                &collision,
                &ledges,
                Vec3::new(0.0, 0.0, 5.4),
                Vec3::Z,
                &body
            )
            .is_none()
        );
    }
}
