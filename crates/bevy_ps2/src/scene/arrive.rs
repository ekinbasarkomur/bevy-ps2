//! Loading a scene file in parts small enough for a game in play: what streaming
//! ([`crate::Tiles`]) uses instead of [`Loading`](super::Loading), whose parts are made
//! for a loading screen (64 KB of a file, 2000 triangles, a whole collision). The scene
//! that comes out is the same.
//!
//! Two kinds of part:
//!
//! - **the device's**: one question to the disc, the USB stick or, during development,
//!   the network (open, go to the end, go back, read a piece, close). The game stands
//!   still until the answer is there, and only the length of a piece is ours to choose:
//!   [`Link`] finds it from how long the last ones took;
//! - **the engine's own**: working out what was read, cut by the triangle, the corner
//!   and the pixel, so that each stays around a millisecond on the console, or two.
//!
//! A module of its own, reached only from `tiles.rs`: a game without tiles has none of it.
use super::*;
use crate::render3d::MeshMaking;
use ps2_image::{Decoder, Image, Indexer};

/// Bytes of a scene file made into meshes in one part. (A mesh is not cut: one of 3000
/// triangles would take about 6 ms on the console.)
const PARSE: usize = 24 * 1024;
/// Triangles put into the scene's space for its collision in one part.
const PLACED: usize = 384;
/// Triangles put into the collision's grid in one part.
const GRID: usize = 192;
/// Triangles or corners gone over in one part while a mesh is worked out.
const WORK: usize = 1024;
/// Pixels decoded, or looked up in the palette, in one part.
const PIXELS: usize = 4096;

/// Bytes read in one go: always whole sectors of a disc; what is tried first, and the most.
const SECTOR: usize = 2 * 1024;
const FIRST: usize = 4 * 1024;
const MOST: usize = 64 * 1024;

/// One question to the device.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ask {
    Open,
    Seek,
    /// Of a sector or less: all of a small file, or the end of a large one.
    ReadShort,
    Read,
    Close,
}

/// What is known of the device the files come from: how long each question takes, and
/// how much to read in one go so that the answer is there when the frame needs it.
pub(crate) struct Link {
    /// Microseconds each kind of question takes: the last time's, or a little less than
    /// the worst of the times just before it. 0: none has been put yet.
    expected: [u32; 5],
    piece: usize,
}

impl Default for Link {
    fn default() -> Link {
        Link {
            expected: [0; 5],
            piece: FIRST,
        }
    }
}

impl Link {
    /// Whether a question begun `spent` microseconds into a frame's loading would, by the
    /// last ones, be answered early enough: at most half the budget over it. (The rest up
    /// to twice the budget is for an answer later than the last ones.) One of a kind that
    /// has not been put yet is taken to need the whole budget.
    pub fn fits(&self, ask: Ask, spent: u32, budget: u32) -> bool {
        let expected = match self.expected[ask as usize] {
            0 => budget,
            known => known,
        };
        spent as u64 + expected as u64 <= budget as u64 * 3 / 2
    }

    /// Notes how long a question took; `whole` for a read of a whole piece, which sets
    /// the length of the next: what would have taken a quarter more than the budget,
    /// at least half and at most twice as much, in whole sectors of a disc.
    fn took(&mut self, ask: Ask, micros: u32, whole: bool, budget: u32) {
        let mut micros = micros.max(1);
        if whole {
            let (piece, aim) = (self.piece as u64, budget as u64 * 5 / 4);
            let fits = (piece * aim / micros as u64).clamp(piece / 2, piece * 2) as usize;
            self.piece = ((fits + SECTOR / 2) / SECTOR * SECTOR).clamp(2 * SECTOR, MOST);
            // (At most: a question has a part that does not depend on the length.)
            micros = (micros as u64 * self.piece as u64 / piece) as u32;
        }
        let expected = &mut self.expected[ask as usize];
        *expected = micros.max(*expected - *expected / 8);
    }
}

/// The folder of the pictures several scenes have in common (images called `SHARED_...` in
/// Blender: `tools/gltf2scene.py`).
const SHARED: &str = "shared/";

/// The shared pictures that are in video memory, by their path. They stay.
pub(crate) type SharedPictures = Vec<(String, TextureId)>;

/// Which of the scene's files is being read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum For {
    Scene,
    Texture,
    Collision,
}

/// What the next part is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Next {
    /// Look whether the scene is loaded already.
    Start,
    // The five questions a file takes.
    Open(For),
    End(For),
    Back(For),
    Read(For),
    Close(For),
    Parse(For),
    /// The triangles of the level's own `ColliderMarker` objects.
    Own,
    Decode,
    Index,
    Upload,
    Meshes,
    Finish,
    /// The triangles of the collision file, then the grid over them all.
    Placed,
    Grid,
    Done,
}

/// How far going over a scene's triangles has come.
struct Placing {
    world: Vec<Mat4>,
    object: usize,
    /// The next mesh (its number in the file; `None`: the object's first) and triangle.
    mesh: Option<usize>,
    triangle: usize,
}

impl Placing {
    fn new(parsed: &Parsed) -> Placing {
        Placing {
            world: parsed.world_matrices(),
            object: 0,
            mesh: None,
            triangle: 0,
        }
    }

    /// Puts out about `left` triangles more, in the order of [`Parsed::triangles`]. True
    /// after the last.
    fn step(
        &mut self,
        parsed: &Parsed,
        wanted: fn(&Object) -> bool,
        out: &mut Vec<[Vec3; 3]>,
        mut left: usize,
    ) -> bool {
        while let Some(object) = parsed.objects.get(self.object) {
            let number = self.mesh.unwrap_or(object.meshes.start);
            if number >= object.meshes.end || !wanted(object) {
                (self.object, self.mesh) = (self.object + 1, None);
                continue;
            }
            if left == 0 {
                return false;
            }
            let (mesh, matrix) = (&parsed.meshes[number], &self.world[self.object]);
            let end = mesh.triangles.len().min(self.triangle + left);
            out.extend(mesh.triangles[self.triangle..end].iter().map(|triangle| {
                triangle.map(|i| matrix.transform_point3(mesh.positions[i as usize]))
            }));
            left -= end - self.triangle;
            (self.mesh, self.triangle) = (Some(number), end);
            if end == mesh.triangles.len() {
                (self.mesh, self.triangle) = (Some(number + 1), 0);
            }
        }
        true
    }
}

/// How many triangles the objects `wanted` picks have.
fn count(parsed: &Parsed, wanted: fn(&Object) -> bool) -> usize {
    let picked = parsed.objects.iter().filter(|object| wanted(object));
    picked
        .flat_map(|object| &parsed.meshes[object.meshes.clone()])
        .map(|mesh| mesh.triangles.len())
        .sum()
}

fn every(_: &Object) -> bool {
    true
}

/// A scene file on its way in while the game plays. See the module's own words.
pub(crate) struct Arriving {
    /// The same record [`Loading`](super::Loading) keeps.
    job: Job,
    next: Next,
    file: Option<ps2_rt::fs::File>,
    size: usize,
    data: Vec<u8>,
    /// A scene file being made into meshes, and how far into it that is.
    parsing: Option<(Parsed, Counts, usize)>,
    placing: Option<Placing>,
    decoder: Option<alloc::boxed::Box<Decoder>>,
    /// The picture on its canvas (sides powers of two), and its palette.
    canvas: Option<Image>,
    indexer: Option<alloc::boxed::Box<Indexer>>,
    making: Option<(MeshMaking, RawMesh)>,
    /// The collision's triangles, then the collision with `filled` of them in its grid.
    placed: Vec<[Vec3; 3]>,
    collision: Option<Collision>,
    filled: usize,
    cell: Option<f32>,
    ledges: Option<Kept<[u8]>>,
}

impl Arriving {
    fn new(job: Job) -> Arriving {
        Arriving {
            job,
            next: Next::Start,
            file: None,
            size: 0,
            data: Vec::new(),
            parsing: None,
            placing: None,
            decoder: None,
            canvas: None,
            indexer: None,
            making: None,
            placed: Vec::new(),
            collision: None,
            filled: 0,
            cell: None,
            ledges: None,
        }
    }

    /// The level `LVL_<name>` and its collision, without the props of its `PropSpawn`
    /// objects.
    pub fn level(name: &str) -> Arriving {
        Arriving::new(Job::new(
            Some(format!("levels/LVL_{name}.scn")),
            Some(String::from(name)),
        ))
    }

    /// The prop `PROP_<name>`, without the props its own objects ask for.
    pub fn prop(name: &str) -> Arriving {
        Arriving::new(Job::new(Some(format!("props/PROP_{name}.scn")), None))
    }

    /// The question the next part puts to the device, if it is one.
    pub fn asks(&self) -> Option<Ask> {
        match self.next {
            Next::Open(_) => Some(Ask::Open),
            Next::End(_) | Next::Back(_) => Some(Ask::Seek),
            Next::Read(_) if self.size - self.data.len() <= SECTOR => Some(Ask::ReadShort),
            Next::Read(_) => Some(Ask::Read),
            Next::Close(_) => Some(Ask::Close),
            _ => None,
        }
    }

    /// The path of the file being read.
    fn path(&self, file: For) -> String {
        match file {
            For::Scene => self.job.path.clone().unwrap_or_default(),
            For::Texture => self.job.parsed.as_ref().unwrap().textures[self.job.next]
                .0
                .clone(),
            For::Collision => {
                let name = self.job.level.as_deref().unwrap_or_default();
                format!("collision/COL_{name}.scn")
            }
        }
    }

    /// After a texture, or before the first: the next one that is not there yet, or the
    /// meshes.
    fn textures_or_meshes(&mut self, shared: &SharedPictures) -> Next {
        let textures = &self.job.parsed.as_ref().unwrap().textures;
        while let Some((path, repeat)) = textures.get(self.job.next)
            && let Some((_, texture)) = shared.iter().find(|(known, _)| known == path)
        {
            self.job.textures.push((*texture, *repeat));
            self.job.next += 1;
        }
        match self.job.next < textures.len() {
            true => Next::Open(For::Texture),
            false => Next::Meshes,
        }
    }

    /// Does the next part; the scene once all of it is in. `budget` is the frame's, in
    /// microseconds. After an error nothing more can be done with it.
    pub fn step(
        &mut self,
        scenes: &mut Scenes,
        display: &mut Display,
        meshes: &mut Meshes,
        shared: &mut SharedPictures,
        link: &mut Link,
        budget: u32,
    ) -> Result<Option<SceneId>, SceneError> {
        if let Some(ask) = self.asks() {
            let begin = ps2_rt::time::cycles();
            let before = self.data.len();
            let answer = self.ask(link.piece);
            let micros = ps2_rt::time::micros(ps2_rt::time::cycles().wrapping_sub(begin));
            let whole = ask == Ask::Read && self.data.len() - before == link.piece;
            link.took(ask, micros, whole, budget);
            answer?;
            return Ok(None);
        }
        self.next = match self.next {
            Next::Start => {
                let path = self.job.path.as_deref().unwrap_or_default();
                // A file loaded before is not loaded again.
                if let Some(scene) = scenes.loaded_path(path) {
                    if let Some(level) = &self.job.level
                        && scenes.collision(scene).is_none()
                    {
                        scenes.collision_of_loaded(scene, level)?;
                    }
                    self.job.scene = Some(scene);
                    Next::Done
                } else {
                    Next::Open(For::Scene)
                }
            }
            Next::Parse(file) => {
                if !self.parse()? {
                    return Ok(None);
                }
                let (mut parsed, ..) = self.parsing.take().unwrap();
                match file {
                    For::Collision => {
                        self.cell = parsed.cell;
                        if let Some(keep) = scenes.keep_ledges {
                            self.ledges = keep(&self.data);
                        }
                        self.placing = Some(Placing::new(&parsed));
                        self.job.parsed = Some(parsed);
                    }
                    _ => {
                        parsed.size_triggers();
                        self.job.parsed = Some(parsed);
                    }
                }
                self.data = Vec::new();
                match file {
                    For::Collision => Next::Placed,
                    _ => Next::Own,
                }
            }
            Next::Own => {
                let parsed = self.job.parsed.as_ref().unwrap();
                if self.job.level.is_some() {
                    let own = &mut self.job.own;
                    let placing = self.placing.get_or_insert_with(|| {
                        own.reserve_exact(count(parsed, is_collider));
                        Placing::new(parsed)
                    });
                    if !placing.step(parsed, is_collider, own, PLACED) {
                        return Ok(None);
                    }
                }
                self.placing = None;
                let parsed = self.job.parsed.take().unwrap();
                self.job.with_props = false;
                self.job.take_over(parsed);
                self.textures_or_meshes(shared)
            }
            Next::Decode => {
                let bad = |error| SceneError::Texture(ImageError::Format(error));
                if self.decoder.is_none() {
                    let decoder = Decoder::new(&self.data).map_err(bad)?;
                    self.decoder = Some(alloc::boxed::Box::new(decoder));
                }
                let decoder = self.decoder.as_mut().unwrap();
                if !decoder.step(&self.data, PIXELS).map_err(bad)? {
                    return Ok(None);
                }
                self.data = Vec::new();
                Next::Index
            }
            Next::Index => {
                if self.canvas.is_none() {
                    let image = &self.decoder.as_ref().unwrap().image;
                    let canvas = image.padded_to_power_of_two();
                    let count = canvas.pixels.len();
                    self.indexer = Some(alloc::boxed::Box::new(Indexer::new(count)));
                    self.canvas = Some(canvas);
                }
                let pixels = &self.canvas.as_ref().unwrap().pixels;
                let indexer = self.indexer.as_mut().unwrap();
                let from = indexer.indices.len();
                let end = pixels.len().min(from + PIXELS);
                if !indexer.add(&pixels[from..end]) {
                    // More than 256 colours: it goes over as it is.
                    self.indexer = None;
                } else if end < pixels.len() {
                    return Ok(None);
                }
                Next::Upload
            }
            Next::Upload => {
                let (decoder, canvas) = (self.decoder.take().unwrap(), self.canvas.take().unwrap());
                let image = &decoder.image;
                let (path, repeat) =
                    self.job.parsed.as_ref().unwrap().textures[self.job.next].clone();
                // A shared picture stays when this scene goes: it is not put into the
                // scene's own stretch of video memory.
                let stays = path.starts_with(SHARED);
                let stretch = stays.then(|| display.set_texture_stretch(None));
                let texture = match self.indexer.take() {
                    Some(found) => display.load_indexed(
                        (image.width, image.height),
                        (canvas.width, canvas.height),
                        &found,
                    ),
                    None => display.load_image(image),
                };
                if let Some(stretch) = stretch {
                    display.set_texture_stretch(stretch);
                    shared.push((path, texture));
                }
                self.job.textures.push((texture, repeat));
                self.job.next += 1;
                self.textures_or_meshes(shared)
            }
            Next::Meshes => {
                if !self.make_meshes(meshes) {
                    return Ok(None);
                }
                Next::Finish
            }
            Next::Finish => {
                self.job.raw = Vec::new().into_iter();
                let scene = SceneId(scenes.scenes.push(self.job.scene_data()));
                if let Some(path) = self.job.path.take() {
                    scenes.by_path.push((path, scene));
                }
                self.job.scene = Some(scene);
                match self.job.level.is_some() {
                    true => Next::Open(For::Collision),
                    false => Next::Done,
                }
            }
            Next::Placed => {
                if let (Some(parsed), Some(placing)) = (&self.job.parsed, &mut self.placing) {
                    if self.placed.capacity() == 0 {
                        let all = count(parsed, every) + self.job.own.len();
                        self.placed.reserve_exact(all);
                    }
                    if !placing.step(parsed, every, &mut self.placed, PLACED) {
                        return Ok(None);
                    }
                }
                (self.job.parsed, self.placing) = (None, None);
                // The level's own triangles go behind the collision file's.
                self.placed.append(&mut self.job.own);
                Next::Grid
            }
            Next::Grid => {
                let collision = self.collision.get_or_insert_with(|| {
                    let cell = match self.cell {
                        Some(cell) if scenes.converter_cells => cell,
                        _ => CELL,
                    };
                    Collision::with_empty_cells(core::mem::take(&mut self.placed), cell)
                });
                let end = collision.triangles.len().min(self.filled + GRID);
                collision.fill_cells(self.filled..end);
                self.filled = end;
                if end < collision.triangles.len() {
                    return Ok(None);
                }
                if let Some(data) = self.job.scene.and_then(|s| scenes.scenes.get_mut(s.0)) {
                    data.collision = self.collision.take();
                    data.ledges = self.ledges.take();
                }
                Next::Done
            }
            _ => Next::Done,
        };
        Ok(match self.next {
            Next::Done => self.job.scene,
            _ => None,
        })
    }

    /// Puts the next question to the device.
    fn ask(&mut self, piece: usize) -> Result<(), SceneError> {
        let (file, answer) = match self.next {
            Next::Open(file) => match ps2_rt::fs::open_asset(&self.path(file)) {
                Ok(open) => {
                    self.file = Some(open);
                    self.next = Next::End(file);
                    (file, Ok(()))
                }
                // The collision collection is optional: a level without one has no walls.
                // (A file that cannot be opened is taken for "not there".)
                Err(_) if file == For::Collision => {
                    self.next = Next::Placed;
                    (file, Ok(()))
                }
                Err(error) => (file, Err(error)),
            },
            Next::End(file) => {
                let size = self.file.as_mut().unwrap().seek_end();
                self.next = Next::Back(file);
                (file, size.map(|size| self.size = size as usize))
            }
            Next::Back(file) => {
                self.data = Vec::with_capacity(self.size);
                self.next = match self.size {
                    0 => Next::Close(file),
                    _ => Next::Read(file),
                };
                (file, self.file.as_mut().unwrap().seek(0))
            }
            Next::Read(file) => {
                let at = self.data.len();
                let end = self.size.min(at + piece);
                self.data.resize(end, 0);
                if end == self.size {
                    self.next = Next::Close(file);
                }
                let read = self.file.as_mut().unwrap().read(&mut self.data[at..]);
                (
                    file,
                    match read {
                        // Shorter than it said it was.
                        Ok(count) if count < end - at => Err(ps2_rt::fs::Error(-1)),
                        other => other.map(|_| ()),
                    },
                )
            }
            Next::Close(file) => {
                self.file = None;
                self.next = match file {
                    For::Texture => Next::Decode,
                    _ => Next::Parse(file),
                };
                (file, Ok(()))
            }
            _ => return Ok(()),
        };
        answer.map_err(|error| match file {
            For::Texture => SceneError::Texture(ImageError::File(error)),
            _ => SceneError::File(error),
        })
    }

    /// Reads the head of the scene file, then some meshes, then the rest. True once
    /// `parsing` holds all of it.
    fn parse(&mut self) -> Result<bool, SceneError> {
        let Some((parsed, counts, at)) = &mut self.parsing else {
            let mut r = Reader(&self.data);
            let (parsed, counts) = parse_head(&mut r)?;
            self.parsing = Some((parsed, counts, self.data.len() - r.0.len()));
            return Ok(false);
        };
        let mut r = Reader(&self.data[*at..]);
        while parsed.meshes.len() < counts.meshes {
            let mesh = parse_mesh(&mut r, parsed.materials.len())?;
            parsed.meshes.push(mesh);
            let now = self.data.len() - r.0.len();
            if now - *at >= PARSE {
                *at = now;
                return Ok(false);
            }
        }
        parse_rest(&mut r, parsed, *counts)?;
        Ok(true)
    }

    /// Hands meshes over to the renderer. True after the last.
    fn make_meshes(&mut self, meshes: &mut Meshes) -> bool {
        let job = &mut self.job;
        let mut work = WORK;
        while work > 0 {
            let (making, raw) = match &mut self.making {
                Some(making) => making,
                None => {
                    let Some(mut raw) = job.raw.next() else {
                        return true;
                    };
                    if !job.drawn[job.meshes.len()] {
                        let nothing = meshes.add(Mesh::new(Vec::new(), Vec::new()));
                        job.meshes
                            .push((nothing, raw.material, !raw.normals.is_empty()));
                        work -= 1;
                        continue;
                    }
                    let (positions, triangles) = (
                        core::mem::take(&mut raw.positions),
                        core::mem::take(&mut raw.triangles),
                    );
                    let making = MeshMaking::new(positions, triangles, !raw.normals.is_empty());
                    self.making.insert((making, raw))
                }
            };
            let Some(mesh) = making.step(&mut work) else {
                return false;
            };
            let (material, has_normals) = (raw.material, !raw.normals.is_empty());
            let (_, raw) = self.making.take().unwrap();
            job.meshes
                .push((meshes.add(raw.dress(mesh)), material, has_normals));
            // (A mesh costs something however small it is.)
            work = work.saturating_sub(16);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_is_as_long_as_the_device_is_fast() {
        // A network: about 1.4 ms a question and 0.5 ms a kilobyte.
        let network = |bytes: usize| 1400 + bytes as u32 / 2;
        let mut link = Link::default();
        assert!(link.fits(Ask::Read, 2000, 4000) && !link.fits(Ask::Read, 2001, 4000));
        for _ in 0..20 {
            let micros = network(link.piece);
            assert!(micros <= 5500);
            link.took(Ask::Read, micros, true, 4000);
        }
        assert_eq!(link.piece, 6 * 1024);
        // One such read has room in a frame, and little beside it.
        assert!(link.fits(Ask::Read, 1500, 4000) && !link.fits(Ask::Read, 1700, 4000));
        // An answer that was late: a shorter piece, then as before.
        link.took(Ask::Read, 30_000, true, 4000);
        assert_eq!(link.piece, 4 * 1024);
        for _ in 0..20 {
            link.took(Ask::Read, network(link.piece), true, 4000);
        }
        assert_eq!(link.piece, 6 * 1024);
        assert!(link.fits(Ask::Read, 900, 4000));
        // The other questions have times of their own.
        link.took(Ask::Seek, 1200, false, 4000);
        assert!(link.fits(Ask::Seek, 4800, 4000) && !link.fits(Ask::Open, 2300, 4000));
        // A quick device: up to 64 KB, but the short end of a file says nothing.
        let mut link = Link::default();
        link.took(Ask::Read, 5, false, 4000);
        assert_eq!(link.piece, FIRST);
        for _ in 0..20 {
            link.took(Ask::Read, 0, true, 4000);
        }
        assert_eq!(link.piece, MOST);
    }

    /// A raw mesh: a bumpy sheet of `side` squares a side, with some of the extras.
    fn sheet(side: u16, extras: u8) -> RawMesh {
        let row = side + 1;
        let corners = (row * row) as usize;
        let positions = (0..row * row)
            .map(|i| {
                let (x, z) = ((i % row) as f32, (i / row) as f32);
                Vec3::new(x * 1.3, bevy_math::ops::sin(x * 0.7 + z), z * 0.9 - 4.0)
            })
            .collect();
        let triangles = (0..side * side)
            .flat_map(|i| {
                let a = i / side * row + i % side;
                [[a, a + row, a + 1], [a + 1, a + row, a + row + 1]]
            })
            .collect();
        RawMesh {
            material: 0,
            positions,
            normals: alloc::vec![Vec3::Y; if extras & 1 != 0 { corners } else { 0 }],
            uvs: alloc::vec![Vec2::ONE; if extras & 2 != 0 { corners } else { 0 }],
            colors: alloc::vec![Color(1, 2, 3); if extras & 4 != 0 { corners } else { 0 }],
            weights: Vec::new(),
            triangles,
        }
    }

    #[test]
    fn a_mesh_made_in_parts_is_the_same_mesh() {
        for extras in 0..8 {
            for side in [1, 9, 30] {
                let whole = sheet(side, extras).into_mesh();
                let mut raw = sheet(side, extras);
                let mut making = MeshMaking::new(
                    core::mem::take(&mut raw.positions),
                    core::mem::take(&mut raw.triangles),
                    !raw.normals.is_empty(),
                );
                let mesh = loop {
                    let mut work = 100;
                    if let Some(mesh) = making.step(&mut work) {
                        break mesh;
                    }
                    assert_eq!(work, 0);
                };
                assert!(raw.dress(mesh).same_as(&whole), "side {side}, {extras}");
            }
        }
    }

    #[test]
    fn a_collision_made_in_parts_is_the_same_collision() {
        let object = |name: &str, meshes: core::ops::Range<usize>, x: f32, solid: bool| Object {
            meshes,
            transform: Transform::from_xyz(x, 1.0, -x).with_scale(Vec3::splat(1.5)),
            properties: match solid {
                true => alloc::vec![(String::from("ColliderMarker"), Value::Number(1.0))],
                false => Vec::new(),
            },
            ..Object::for_test(String::from(name), None)
        };
        let parsed = Parsed {
            textures: Vec::new(),
            materials: Vec::new(),
            meshes: alloc::vec![sheet(20, 0), sheet(3, 1), sheet(12, 2)],
            objects: alloc::vec![
                object("Ground", 0..1, 3.0, true),
                object("Seen", 1..2, 9.0, false),
                object("Rock", 1..3, -7.0, true),
            ],
            clips: Vec::new(),
            armatures: Vec::new(),
            cell: None,
        };
        for wanted in [every as fn(&Object) -> bool, is_collider] {
            let mut whole = Vec::new();
            parsed.triangles(wanted, &mut whole);
            assert_eq!(whole.len(), count(&parsed, wanted));
            let (mut parts, mut placing) = (Vec::new(), Placing::new(&parsed));
            let mut steps = 1;
            while !placing.step(&parsed, wanted, &mut parts, 100) {
                assert!(parts.len() <= steps * 100);
                steps += 1;
            }
            assert_eq!(parts, whole);
            // And its grid.
            let at_once = Collision::from_triangles_with_cell(whole, 2.0);
            let mut grid = Collision::with_empty_cells(parts, 2.0);
            let all = grid.triangles.len();
            for from in (0..all).step_by(70) {
                grid.fill_cells(from..all.min(from + 70));
            }
            assert_eq!(grid.cells, at_once.cells);
            assert_eq!((grid.origin, grid.size), (at_once.origin, at_once.size));
        }
    }
}
