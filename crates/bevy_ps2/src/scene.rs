//! Scenes made in Blender: objects, meshes, materials, textures, a camera, a sun,
//! animations, and the custom properties that give objects behaviour.
//!
//! # From Blender to the game
//!
//! A game keeps its Blender files in `art/` and what Blender exports in `assets/`; the
//! game only ever reads `assets/`. Each collection is exported as one glTF file (`.glb`,
//! with custom properties included) named after the collection, and the collection's
//! prefix says what it is and where it goes:
//!
//! | Prefix | What | Exported to |
//! |---|---|---|
//! | `LVL_` | the part of a level you see | `assets/levels/` |
//! | `COL_` | surfaces to collide with, never drawn | `assets/collision/` |
//! | `PROP_` | a thing used on its own | `assets/props/` |
//! | `CH_` | a character | `assets/characters/` |
//! | `DEV_` or none | not exported | |
//!
//! A level is the pair with the same name: `LVL_Island` and `COL_Island`. The build turns
//! every `.glb` into a compact `.scn` file plus palette textures (nothing is parsed as
//! text on the console), and the game loads it:
//!
//! ```ignore
//! fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
//!          mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
//!     let island = scenes.load_level("Island", &mut display, &mut meshes).unwrap();
//!     scenes.spawn(island, &mut commands);
//! }
//! ```
//!
//! Spawning makes one entity per object, with Blender's names ([`Name`]), parents and
//! transforms; objects with a mesh get a [`Mesh3d`], a camera object gets a [`Camera3d`],
//! and a sun gets a [`Sun`] with its colour and strength (the first sun also sets the
//! direction of the plain white [`Light`]). The root entity carries an
//! [`AnimationPlayer`] that plays the scene's animations on those entities.
//!
//! A material made with an Emission shader, or with a colour plugged straight into the
//! material's output, is *baked*: its meshes get [`Mesh3d::unlit`] and show their
//! painted corner colours and texture exactly as they are (see `docs/BLENDER.md`).
//!
//! # Behaviour: custom properties
//!
//! A custom property on an object in Blender arrives with it. These are understood here
//! and become components (a property's value is its one parameter):
//!
//! | Property | Value | Component |
//! |---|---|---|
//! | `SpawnPoint` | anything; text names it | [`SpawnPoint`]: where the player starts ([`Scenes::spawn_point`]) |
//! | `Rotate` | speed, radians a second | [`Rotate`]: turns about its own up axis |
//! | `ColliderMarker` | anything | [`ColliderMarker`]: a surface to collide with, not drawn |
//! | `PropSpawn` | a prop's name | [`PropSpawn`]: `PROP_<name>` appears there |
//! | `Trigger` | anything, or `"sphere"` | a [`Collider`] that is a trigger, the size of the object; not drawn |
//! | `Blend` | `"add"` or `"subtract"` | [`Blend`] on the object's meshes: added to, or taken away from, what is behind them |
//! | `ScrollU`, `ScrollV` | speed, turns of the texture a second | [`UvScroll`]: the texture slides across (U) or along its height (V; a negative number moves an upright picture down) |
//! | `NoFog` | anything | [`NoFog`]: the [`Fog`](crate::Fog) leaves the object alone |
//!
//! Every property, these and any others, is also kept in a [`Properties`] component for
//! the game's own systems to read, and a game can have any property become a component
//! of its choosing: `app.property::<AimTarget>("AimTarget")` (see
//! [`PropertyApp`](crate::PropertyApp)).
//!
//! # File format (`.scn`, version 3)
//!
//! Little-endian, no padding. Text is one length byte followed by UTF-8.
//!
//! ```text
//! "P2SC", u16 version, u16 textures, materials, meshes, objects, animations, armatures
//! texture:   text file path inside assets/, u8 repeat
//! material:  u8 r, g, b, a; i16 texture (-1 none); u8 flags; u8 alpha cutoff
//!            flags: 1 unlit, 2 double-sided, bits 2-3 alpha mode (0 opaque, 1 cut-out, 2 blend)
//! mesh:      u16 material, u16 corners, u16 triangles, u8 has (1 normals, 2 uvs, 4 colours,
//!            8 bone weights), u8 0, f32 radius; then corners x 3 f32 positions,
//!            [3 f32 normals], [2 f32 uvs], [4 u8 colours], [u8 bone, u8 bone, u8 share of
//!            the first out of 255, u8 0]; then triangles x 3 u16
//! object:    text name; i16 parent (-1 none, always an earlier object); u16 first mesh,
//!            u16 mesh count; u8 kind (0 empty, 1 mesh, 2 camera, 3 sun, 4 point light),
//!            u8 armature that bends its mesh (number + 1, 0 none);
//!            3 f32 position, 4 f32 rotation (x, y, z, w), 3 f32 scale, 4 f32 extra
//!            (camera: vertical field of view in radians, near, far; light: r, g, b as
//!            the screen shows them, 0..1, and strength, where 1 is full brightness);
//!            u8 properties, each: text name, u8 kind (0 number: f32, 1 text: text)
//! animation: text name; f32 length in seconds; u16 channels; each channel: u16 object,
//!            u8 what (0 position, 1 rotation, 2 scale), u8 step (1 = jump, 0 = glide),
//!            u16 keys, keys x f32 times, keys x (3 or 4) f32 values
//! armature:  u16 bones, each: u16 object, 16 f32 (the matrix from the mesh's rest pose
//!            into the bone's space, column by column)
//! events:    only in a file that has any, after the last armature: u16 count, each:
//!            u16 animation, f32 time in seconds, text name (see [`AnimationEvent`])
//! cell:      only in a `COL_` file, after the events (a count of 0 if there are none):
//!            "CELL", f32 the lookup cell the converter chose for its triangles in
//!            metres, then figures for `--report` only (f32 the triangles' middle size;
//!            u16 cells across, deep, most triangles in one, f32 mean; the same three
//!            u16 and f32 for cells of 4 m). Older readers stop before it.
//! ledges:    only in a `COL_` file that has grab points, after the cell: the grab
//!            points (laid out as `grab.rs` says), then u32 their length in bytes, then
//!            "LDGE", so that they are found from the end of the file. This reader
//!            stops before them: only [`Ledges::load`](crate::Ledges::load) reads them.
//! ```
use crate::Color;
use crate::collide::{Collider, Shape};
use crate::render::{Blend, Display, DisplayMark, ImageError, TextureId};
use crate::render3d::{
    AlphaMode, Camera3d, Light, Mesh, Mesh3d, MeshId, MeshMark, Meshes, NoFog, Sun, UvScroll,
};
use crate::store::{Store, StoreMark};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Mat4, Quat, Vec2, Vec3};
use bevy_time::Time;
use bevy_transform::components::Transform;

/// Why a scene could not be loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneError {
    /// The scene file could not be read.
    File(ps2_rt::fs::Error),
    /// The file is not a scene, is cut short, or is a version this engine does not read.
    Format,
    /// One of the scene's textures could not be loaded.
    Texture(ImageError),
}

/// A loaded scene; see [`Scenes`].
///
/// Once the scene has been unloaded ([`Scenes::unload_since`]) the id is stale: asking
/// [`Scenes`] about it gives `None` or nothing, spawning it gives an empty root, and the
/// id never comes to mean another scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneId(u32);

#[cfg(test)]
impl SceneId {
    pub(crate) const fn for_test(number: u32) -> SceneId {
        SceneId(number)
    }
}

struct Material {
    color: Color,
    opacity: u8,
    texture: Option<(TextureId, bool)>,
    unlit: bool,
    double_sided: bool,
    alpha_mode: AlphaMode,
}

pub(crate) struct Object {
    pub(crate) name: String,
    pub(crate) parent: Option<usize>,
    meshes: core::ops::Range<usize>,
    kind: u8,
    pub(crate) transform: Transform,
    extra: [f32; 4],
    properties: Vec<(String, Value)>,
    /// The armature that bends this object's mesh, if one does.
    armature: Option<usize>,
    /// For an object with a `Trigger` property and a mesh: the middle and half the size
    /// of the box around the mesh, in the object's own space.
    bounds: Option<(Vec3, Vec3)>,
}

#[cfg(test)]
impl Object {
    /// An object with only a name and a parent, standing at the origin.
    pub(crate) fn for_test(name: String, parent: Option<usize>) -> Object {
        Object {
            name,
            parent,
            meshes: 0..0,
            kind: 0,
            transform: Transform::IDENTITY,
            extra: [0.0; 4],
            properties: Vec::new(),
            armature: None,
            bounds: None,
        }
    }
}

/// An object of a scene made by hand for a test: its name, its parent's place in the
/// list, and its properties.
#[cfg(test)]
pub(crate) type TestObject<'a> = (&'a str, Option<usize>, &'a [(&'a str, Value)]);

#[cfg(test)]
impl Scenes {
    /// A scene made by hand for a test: each object's name, parent and properties,
    /// and which of its objects are markers of which prop scenes.
    pub(crate) fn scene_for_test(
        &mut self,
        objects: &[TestObject],
        props: &[(usize, SceneId)],
    ) -> SceneId {
        let objects: Vec<Object> = objects
            .iter()
            .map(|(name, parent, properties)| Object {
                properties: properties
                    .iter()
                    .map(|(name, value)| (String::from(*name), value.clone()))
                    .collect(),
                ..Object::for_test(String::from(*name), *parent)
            })
            .collect();
        let mut by_name: Vec<u16> = (0..objects.len() as u16).collect();
        by_name.sort_unstable_by(|&a, &b| name_order(&objects, a, b));
        SceneId(self.scenes.push(SceneData {
            materials: Vec::new(),
            meshes: Vec::new(),
            objects,
            clips: Vec::new(),
            armatures: Vec::new(),
            collision: None,
            props: props.to_vec(),
            by_name,
            ledges: None,
        }))
    }
}

#[cfg(test)]
impl Scenes {
    /// A scene of these objects and nothing else, for a test in another module.
    pub(crate) fn add_objects_for_test(&mut self, objects: Vec<Object>) -> SceneId {
        SceneId(self.scenes.push(SceneData {
            objects,
            ..SceneData::empty()
        }))
    }
}

/// The value of a custom property: a number (an on/off switch arrives as 1 or 0) or text.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number.
    Number(f32),
    /// Text.
    Text(String),
}

impl Value {
    /// The number, if it is one.
    pub fn number(&self) -> Option<f32> {
        match self {
            Value::Number(value) => Some(*value),
            Value::Text(_) => None,
        }
    }

    /// The text, if it is text.
    pub fn text(&self) -> Option<&str> {
        match self {
            Value::Text(value) => Some(value),
            Value::Number(_) => None,
        }
    }

    /// Whether it is switched on. Off is the number 0 (a tick box in Blender that is
    /// not ticked arrives as 0), and the words `off`, `no`, `false`, `0` and no text at
    /// all, in capitals or not, with spaces around them or not. Anything else is on.
    ///
    /// Every property that only switches something on is read through this, by the
    /// engine (`SpawnPoint`, `ColliderMarker`, `Trigger`, `NoFog`) and by the converter
    /// (`NoGrab`, `Ledge`, `NoAutoLod`); use it, or [`Properties::on`], for your own:
    ///
    /// ```
    /// # use bevy_ps2::Value;
    /// assert!(Value::Number(1.0).is_on() && Value::Text("sphere".into()).is_on());
    /// assert!(!Value::Number(0.0).is_on() && !Value::Text(" Off ".into()).is_on());
    /// ```
    pub fn is_on(&self) -> bool {
        match self {
            Value::Number(value) => *value != 0.0,
            Value::Text(value) => {
                let word = value.trim();
                !["", "0", "off", "no", "false"]
                    .iter()
                    .any(|off| word.eq_ignore_ascii_case(off))
            }
        }
    }
}

/// Whether the switch `name` is among `properties` and on (see [`Value::is_on`]).
fn switched_on(properties: &[(String, Value)], name: &str) -> bool {
    properties
        .iter()
        .any(|(n, value)| n == name && value.is_on())
}

/// An object's custom properties from Blender, by name.
#[derive(Component, Clone, Debug, Default)]
pub struct Properties(pub Vec<(String, Value)>);

impl Properties {
    fn find(&self, name: &str) -> Option<&Value> {
        self.0.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    /// The property's value, whatever kind it is.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.find(name)
    }

    /// Whether the object has a property by that name, whatever its value. For a
    /// property that switches something on, ask [`on`](Self::on).
    pub fn has(&self, name: &str) -> bool {
        self.find(name).is_some()
    }

    /// Whether the switch `name` is there and on: there, and not 0, not an unticked
    /// box, and not one of the words `off`, `no`, `false` ([`Value::is_on`]).
    ///
    /// ```
    /// # use bevy_ps2::{Properties, Value};
    /// let properties = Properties(vec![
    ///     ("Trigger".into(), Value::Number(1.0)),
    ///     ("NoFog".into(), Value::Text("off".into())),
    /// ]);
    /// assert!(properties.on("Trigger"));
    /// assert!(!properties.on("NoFog") && properties.has("NoFog"));
    /// assert!(!properties.on("SpawnPoint"));
    /// ```
    pub fn on(&self, name: &str) -> bool {
        switched_on(&self.0, name)
    }

    /// The property as a number, if it is one.
    pub fn number(&self, name: &str) -> Option<f32> {
        match self.find(name) {
            Some(Value::Number(value)) => Some(*value),
            _ => None,
        }
    }

    /// The property as text, if it is text.
    pub fn text(&self, name: &str) -> Option<&str> {
        match self.find(name) {
            Some(Value::Text(value)) => Some(value),
            _ => None,
        }
    }
}

/// Where the player starts (custom property `SpawnPoint`). A level with several gives
/// each a name, the property's text; see [`Scenes::spawn_points`].
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct SpawnPoint;

/// Turns the object about its own up axis (custom property `Rotate`).
#[derive(Component, Clone, Copy, Debug)]
#[component(on_add = enlist_rotate)]
pub struct Rotate {
    /// Radians a second; negative turns the other way.
    pub speed: f32,
}

/// A surface to collide with: part of the level's [`Collision`], and not drawn
/// (custom property `ColliderMarker`).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct ColliderMarker;

/// A prop appears here: the collection `PROP_<prop>`, spawned as this object's child
/// (custom property `PropSpawn`).
#[derive(Component, Clone, Debug)]
pub struct PropSpawn {
    /// The prop's name: the collection `PROP_<prop>` is what appears.
    pub prop: String,
}

/// The keys of one property of one object.
struct Channel {
    object: usize,
    what: Property,
    step: bool,
    times: Vec<f32>,
    /// Three numbers per key for position and scale, four for rotation.
    values: Vec<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Property {
    Position,
    Rotation,
    Scale,
}

pub(crate) struct Clip {
    name: String,
    pub(crate) length: f32,
    channels: Vec<Channel>,
    /// Moments in the animation that the game is told about (see [`AnimationEvent`]):
    /// seconds and a name, in the order of their times.
    pub(crate) events: Vec<(f32, String)>,
}

/// What an animation says about one object at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Posed {
    Position(Vec3),
    Rotation(Quat),
    Scale(Vec3),
}

impl Clip {
    /// Every object the animation moves, as it stands `at` seconds in: `set` is called
    /// with the object's number and its position, rotation or scale.
    #[inline]
    #[optimize(speed)]
    pub(crate) fn pose(&self, at: f32, mut set: impl FnMut(usize, Posed)) {
        for channel in &self.channels {
            let Some((from, to, blend)) = keys_around(&channel.times, at, channel.step) else {
                continue;
            };
            let v = &channel.values;
            match channel.what {
                Property::Rotation => {
                    let key = |k: usize| {
                        Quat::from_xyzw(v[k * 4], v[k * 4 + 1], v[k * 4 + 2], v[k * 4 + 3])
                    };
                    let (a, b) = (key(from), key(to));
                    // Blend along the shorter way round, then bring the length back to 1.
                    // (Cheaper than a true spherical blend and indistinguishable between
                    // keys as close together as an exporter writes them.)
                    let b = if a.dot(b) < 0.0 { -b } else { b };
                    set(
                        channel.object,
                        Posed::Rotation((a + (b - a) * blend).normalize()),
                    );
                }
                what => {
                    let key = |k: usize| Vec3::new(v[k * 3], v[k * 3 + 1], v[k * 3 + 2]);
                    let value = key(from) + (key(to) - key(from)) * blend;
                    set(
                        channel.object,
                        if what == Property::Position {
                            Posed::Position(value)
                        } else {
                            Posed::Scale(value)
                        },
                    );
                }
            }
        }
    }
}

impl Posed {
    /// Puts the value into a transform.
    #[inline]
    #[optimize(speed)]
    pub(crate) fn apply(self, transform: &mut Transform) {
        match self {
            Posed::Position(value) => transform.translation = value,
            Posed::Rotation(value) => transform.rotation = value,
            Posed::Scale(value) => transform.scale = value,
        }
    }
}

/// The time an animation of `length` seconds is at after `moved` more seconds (less,
/// if negative): around again at either end if it repeats, stopped there if not.
#[inline]
pub(crate) fn advance(time: f32, moved: f32, length: f32, repeat: bool) -> f32 {
    let mut at = time + moved;
    if length > 0.0 && (at > length || at < 0.0) {
        at = if repeat {
            // Wrap around without a division-heavy modulo: animations rarely skip laps.
            let mut wrapped = at;
            while wrapped > length {
                wrapped -= length;
            }
            while wrapped < 0.0 {
                wrapped += length;
            }
            wrapped
        } else {
            at.clamp(0.0, length)
        };
    }
    at
}

/// The stretch of an animation that one frame played: for finding the events in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Span {
    /// Where the animation was, in seconds, and how far it then moved (backwards if
    /// negative; not wrapped around).
    pub from: f32,
    pub moved: f32,
    /// The animation had just been started: the moment `from` itself counts too.
    pub first: bool,
    /// Counts the frames that played something, so that no stretch is looked at twice.
    pub stamp: u32,
}

struct SceneData {
    materials: Vec<Material>,
    /// Each mesh with its material and whether it came with normals.
    meshes: Vec<(MeshId, usize, bool)>,
    objects: Vec<Object>,
    clips: Vec<Clip>,
    armatures: Vec<Armature>,
    /// For a level: what to collide with.
    collision: Option<Collision>,
    /// Objects with a `PropSpawn` property, and the prop scene each one spawns.
    props: Vec<(usize, SceneId)>,
    /// The objects' numbers in the order of their names, for finding one by name.
    by_name: Vec<u16>,
    /// For a level whose `COL_` file has grab points: that block of the file as it is
    /// (see [`Scenes::ledges`](crate::Scenes::ledges)), read only if a game asks.
    pub(crate) ledges: Option<Kept<[u8]>>,
}

/// A mesh as it comes out of a scene file.
struct RawMesh {
    material: usize,
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    colors: Vec<Color>,
    /// For a mesh bent by an armature, per corner: two bones and the first one's share
    /// of the pull (0..=255; the second has the rest).
    weights: Vec<[u8; 3]>,
    triangles: Vec<[u16; 3]>,
}

impl RawMesh {
    #[inline(always)]
    fn into_mesh(mut self) -> Mesh {
        let (positions, triangles) = (
            core::mem::take(&mut self.positions),
            core::mem::take(&mut self.triangles),
        );
        self.dress(Mesh::new(positions, triangles))
    }

    /// Gives the mesh made of these positions and triangles all the rest.
    #[inline(always)]
    fn dress(self, mut mesh: Mesh) -> Mesh {
        if !self.normals.is_empty() {
            mesh = mesh.with_normals(self.normals);
        }
        if !self.uvs.is_empty() {
            mesh = mesh.with_uvs(self.uvs);
        }
        if !self.colors.is_empty() {
            mesh = mesh.with_corner_colors(self.colors);
        }
        if !self.weights.is_empty() {
            mesh = mesh.with_bone_weights(self.weights);
        }
        mesh
    }
}

/// An armature: its bones' objects, and for each the matrix that takes a corner from
/// the mesh's rest pose into that bone's own space.
struct Armature {
    bones: Vec<usize>,
    from_rest: Vec<Mat4>,
}

/// A scene file read into memory, before its textures and meshes are handed to the renderer.
struct Parsed {
    /// Texture file paths and whether each repeats.
    textures: Vec<(String, bool)>,
    /// Colour, opacity, texture number, flags, alpha cutoff.
    materials: Vec<(Color, u8, i16, u8, u8)>,
    meshes: Vec<RawMesh>,
    objects: Vec<Object>,
    clips: Vec<Clip>,
    armatures: Vec<Armature>,
    /// The lookup cell the converter chose, in a `COL_` file.
    cell: Option<f32>,
}

/// Every scene that is loaded.
#[derive(Resource, Default)]
pub struct Scenes {
    scenes: Store<SceneData>,
    /// Scenes loaded by file path, so that a prop used many times is loaded once.
    by_path: Vec<(String, SceneId)>,
    /// How many times something has been unloaded: tells [`despawn_unloaded`] to look.
    unloads: u32,
    /// What despawns the entities of unloaded scenes, from the first unload until the
    /// plugin has taken it (see [`crate::jobs`]).
    sweep: crate::jobs::Request,
    /// Whether a level's collision is built with the cell its `COL_` file names.
    converter_cells: bool,
    /// While streaming loads, the game's `converter_cells` is kept here: see
    /// [`Scenes::stream`].
    streaming_cells: bool,
    /// What keeps the grab points of a level's `COL_` file as it is loaded, once a game
    /// has asked ([`Scenes::keep_ledges`]): a function, so that a game that never asks
    /// has none of its code.
    keep_ledges: Option<KeepLedges>,
}

/// Everything that was loaded at some moment: scenes, meshes, textures, fonts and the
/// video memory in use. See [`Scenes::mark`].
#[derive(Clone, Copy, Debug)]
pub struct LoadMark {
    scenes: StoreMark,
    meshes: MeshMark,
    display: DisplayMark,
}

/// Reads values off the front of a byte slice; running out is a format error.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, count: usize) -> Result<&'a [u8], SceneError> {
        if self.0.len() < count {
            return Err(SceneError::Format);
        }
        let (head, rest) = self.0.split_at(count);
        self.0 = rest;
        Ok(head)
    }
    fn u8(&mut self) -> Result<u8, SceneError> {
        Ok(self.bytes(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, SceneError> {
        Ok(u16::from_le_bytes(self.bytes(2)?.try_into().unwrap()))
    }
    fn i16(&mut self) -> Result<i16, SceneError> {
        Ok(self.u16()? as i16)
    }
    fn f32(&mut self) -> Result<f32, SceneError> {
        Ok(f32::from_le_bytes(self.bytes(4)?.try_into().unwrap()))
    }
    fn vec3(&mut self) -> Result<Vec3, SceneError> {
        Ok(Vec3::new(self.f32()?, self.f32()?, self.f32()?))
    }
    // (A copy in each of its six callers is 0.6 KB more of a console program.)
    #[inline(never)]
    fn text(&mut self) -> Result<String, SceneError> {
        let length = self.u8()? as usize;
        core::str::from_utf8(self.bytes(length)?)
            .map(String::from)
            .map_err(|_| SceneError::Format)
    }
}

/// Reads a scene file. Every length and index is checked: a damaged file is an error.
fn parse(file: &[u8]) -> Result<Parsed, SceneError> {
    let mut r = Reader(file);
    let (mut parsed, counts) = parse_head(&mut r)?;
    for _ in 0..counts.meshes {
        let mesh = parse_mesh(&mut r, parsed.materials.len())?;
        parsed.meshes.push(mesh);
    }
    parse_rest(&mut r, &mut parsed, counts)?;
    Ok(parsed)
}

/// How many of each thing a scene file says it has, after its head.
#[derive(Clone, Copy)]
struct Counts {
    meshes: usize,
    objects: usize,
    clips: usize,
    skins: usize,
}

/// The start of a scene file: the counts, the textures and the materials. The meshes
/// come next, one by one ([`parse_mesh`]), then all the rest ([`parse_rest`]).
#[inline(always)]
fn parse_head(r: &mut Reader) -> Result<(Parsed, Counts), SceneError> {
    if r.bytes(4)? != b"P2SC" || r.u16()? != 3 {
        return Err(SceneError::Format);
    }
    let counts = [r.u16()?, r.u16()?, r.u16()?, r.u16()?, r.u16()?].map(usize::from);
    let skin_count = r.u16()? as usize;
    let [
        texture_count,
        material_count,
        mesh_count,
        object_count,
        clip_count,
    ] = counts;

    let mut textures = Vec::with_capacity(texture_count);
    for _ in 0..texture_count {
        let path = r.text()?;
        textures.push((path, r.u8()? != 0));
    }

    let mut materials = Vec::with_capacity(material_count);
    for _ in 0..material_count {
        let color = Color(r.u8()?, r.u8()?, r.u8()?);
        let opacity = r.u8()?;
        let texture = r.i16()?;
        if texture < -1 || texture >= texture_count as i16 {
            return Err(SceneError::Format);
        }
        materials.push((color, opacity, texture, r.u8()?, r.u8()?));
    }

    let parsed = Parsed {
        textures,
        materials,
        meshes: Vec::with_capacity(mesh_count),
        objects: Vec::new(),
        clips: Vec::new(),
        armatures: Vec::new(),
        cell: None,
    };
    let counts = Counts {
        meshes: mesh_count,
        objects: object_count,
        clips: clip_count,
        skins: skin_count,
    };
    Ok((parsed, counts))
}

/// The next mesh of a scene file with `materials` materials.
#[inline(always)]
fn parse_mesh(r: &mut Reader, materials: usize) -> Result<RawMesh, SceneError> {
    let material = r.u16()? as usize;
    let (corners, triangle_count) = (r.u16()? as usize, r.u16()? as usize);
    let has = r.u8()?;
    r.u8()?;
    r.f32()?; // radius: worked out again from the positions
    if material >= materials {
        return Err(SceneError::Format);
    }
    let mut mesh = RawMesh {
        material,
        positions: Vec::with_capacity(corners),
        normals: Vec::new(),
        uvs: Vec::new(),
        colors: Vec::new(),
        weights: Vec::new(),
        triangles: Vec::with_capacity(triangle_count),
    };
    for _ in 0..corners {
        mesh.positions.push(r.vec3()?);
    }
    if has & 1 != 0 {
        mesh.normals.reserve_exact(corners);
        for _ in 0..corners {
            mesh.normals.push(r.vec3()?);
        }
    }
    if has & 2 != 0 {
        mesh.uvs.reserve_exact(corners);
        for _ in 0..corners {
            mesh.uvs.push(Vec2::new(r.f32()?, r.f32()?));
        }
    }
    if has & 4 != 0 {
        mesh.colors.reserve_exact(corners);
        for _ in 0..corners {
            let rgba = r.bytes(4)?;
            mesh.colors.push(Color(rgba[0], rgba[1], rgba[2]));
        }
    }
    if has & 8 != 0 {
        mesh.weights.reserve_exact(corners);
        for _ in 0..corners {
            let pull = r.bytes(4)?;
            mesh.weights.push([pull[0], pull[1], pull[2]]);
        }
    }
    for _ in 0..triangle_count {
        let triangle = [r.u16()?, r.u16()?, r.u16()?];
        if triangle.iter().any(|&i| i as usize >= corners) {
            return Err(SceneError::Format);
        }
        mesh.triangles.push(triangle);
    }
    Ok(mesh)
}

/// What comes after the meshes: objects, animations, armatures, events and the cell.
#[inline(always)]
fn parse_rest(r: &mut Reader, parsed: &mut Parsed, counts: Counts) -> Result<(), SceneError> {
    let meshes = &parsed.meshes;
    let (object_count, clip_count, skin_count) = (counts.objects, counts.clips, counts.skins);

    let mut objects = Vec::with_capacity(object_count);
    for index in 0..object_count {
        let name = r.text()?;
        let parent = r.i16()?;
        let (first, count) = (r.u16()? as usize, r.u16()? as usize);
        let kind = r.u8()?;
        // The armature that bends this object's mesh: its number plus one, 0 for none.
        let armature = (r.u8()? as usize).checked_sub(1);
        if armature.is_some_and(|number| number >= skin_count) {
            return Err(SceneError::Format);
        }
        let translation = r.vec3()?;
        let rotation = Quat::from_xyzw(r.f32()?, r.f32()?, r.f32()?, r.f32()?);
        let scale = r.vec3()?;
        let extra = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
        if first + count > meshes.len() || parent >= index as i16 {
            return Err(SceneError::Format);
        }
        let mut properties = Vec::new();
        for _ in 0..r.u8()? {
            let key = r.text()?;
            let value = match r.u8()? {
                0 => Value::Number(r.f32()?),
                1 => Value::Text(r.text()?),
                _ => return Err(SceneError::Format),
            };
            properties.push((key, value));
        }
        objects.push(Object {
            name,
            parent: (parent >= 0).then_some(parent as usize),
            meshes: first..first + count,
            kind,
            transform: Transform {
                translation,
                rotation,
                scale,
            },
            extra,
            properties,
            armature,
            bounds: None,
        });
    }

    let mut clips = Vec::with_capacity(clip_count);
    for _ in 0..clip_count {
        let name = r.text()?;
        let length = r.f32()?;
        let channel_count = r.u16()? as usize;
        let mut channels = Vec::with_capacity(channel_count);
        for _ in 0..channel_count {
            let object = r.u16()? as usize;
            let what = match r.u8()? {
                0 => Property::Position,
                1 => Property::Rotation,
                2 => Property::Scale,
                _ => return Err(SceneError::Format),
            };
            let step = r.u8()? != 0;
            let keys = r.u16()? as usize;
            if object >= objects.len() {
                return Err(SceneError::Format);
            }
            let mut times = Vec::with_capacity(keys);
            for _ in 0..keys {
                times.push(r.f32()?);
            }
            let width = if what == Property::Rotation { 4 } else { 3 };
            let mut values = Vec::with_capacity(keys * width);
            for _ in 0..keys * width {
                values.push(r.f32()?);
            }
            channels.push(Channel {
                object,
                what,
                step,
                times,
                values,
            });
        }
        clips.push(Clip {
            name,
            length,
            channels,
            events: Vec::new(),
        });
    }
    let mut armatures = Vec::with_capacity(skin_count);
    for _ in 0..skin_count {
        let count = r.u16()? as usize;
        let (mut bones, mut from_rest) = (Vec::with_capacity(count), Vec::with_capacity(count));
        for _ in 0..count {
            let bone = r.u16()? as usize;
            if bone >= objects.len() {
                return Err(SceneError::Format);
            }
            bones.push(bone);
            let mut matrix = [0.0f32; 16];
            for value in &mut matrix {
                *value = r.f32()?;
            }
            from_rest.push(Mat4::from_cols_array(&matrix));
        }
        armatures.push(Armature { bones, from_rest });
    }
    // Every bone a corner names must exist in the armature its object uses.
    for object in &objects {
        let Some(armature) = object.armature else {
            continue;
        };
        let bones = armatures[armature].bones.len();
        for mesh in &meshes[object.meshes.clone()] {
            if mesh
                .weights
                .iter()
                .any(|w| w[0] as usize >= bones || w[1] as usize >= bones)
            {
                return Err(SceneError::Format);
            }
        }
    }
    // Animation events: only a file that has some carries on after the armatures.
    if !r.0.is_empty() {
        for _ in 0..r.u16()? {
            let (clip, time) = (r.u16()? as usize, r.f32()?);
            let name = r.text()?;
            clips
                .get_mut(clip)
                .ok_or(SceneError::Format)?
                .add_event(time, name);
        }
    }
    parsed.cell = match r.0 {
        [b'C', b'E', b'L', b'L', a, b, c, d, ..] => Some(f32::from_le_bytes([*a, *b, *c, *d])),
        _ => None,
    };
    (parsed.objects, parsed.clips, parsed.armatures) = (objects, clips, armatures);
    Ok(())
}

impl Clip {
    /// Notes an event, keeping the list in the order of its times.
    fn add_event(&mut self, time: f32, name: String) {
        let place = self.events.partition_point(|(known, _)| *known <= time);
        self.events.insert(place, (time, name));
    }
}

impl SceneData {
    fn empty() -> SceneData {
        SceneData {
            materials: Vec::new(),
            meshes: Vec::new(),
            objects: Vec::new(),
            clips: Vec::new(),
            armatures: Vec::new(),
            collision: None,
            props: Vec::new(),
            by_name: Vec::new(),
            ledges: None,
        }
    }

    /// One mesh of the scene as it is drawn: with its material's colour, texture and
    /// settings.
    fn part(&self, &(mesh, material, has_normals): &(MeshId, usize, bool)) -> Mesh3d {
        let material = &self.materials[material];
        let mut part = Mesh3d::new(mesh, material.color);
        part.texture = material.texture.map(|(texture, _)| texture);
        part.repeat = material.texture.is_none_or(|(_, repeat)| repeat);
        // Exported normals already say which edges are hard and which are round.
        part.smooth = has_normals;
        part.alpha_mode = material.alpha_mode;
        part.opacity = material.opacity;
        part.double_sided = material.double_sided;
        part.unlit = material.unlit;
        part
    }
}

impl Parsed {
    /// A trigger with a mesh is as large as the box around that mesh.
    #[inline(always)]
    fn size_triggers(&mut self) {
        for object in &mut self.objects {
            if !is_trigger(object) {
                continue;
            }
            let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for corner in self.meshes[object.meshes.clone()]
                .iter()
                .flat_map(|mesh| &mesh.positions)
            {
                (low, high) = (low.min(*corner), high.max(*corner));
            }
            if low.x <= high.x {
                object.bounds = Some(((low + high) * 0.5, (high - low) * 0.5));
            }
        }
    }

    /// Where each object is in the scene: its own transform after all its parents'.
    fn world_matrices(&self) -> Vec<Mat4> {
        let mut world: Vec<Mat4> = Vec::with_capacity(self.objects.len());
        for object in &self.objects {
            let own = object.transform.to_matrix();
            // Parents always come first in the file.
            world.push(match object.parent {
                Some(parent) => world[parent] * own,
                None => own,
            });
        }
        world
    }

    /// The triangles of the objects `wanted` picks, in the scene's space.
    fn triangles(&self, wanted: impl Fn(&Object) -> bool, out: &mut Vec<[Vec3; 3]>) {
        let world = self.world_matrices();
        for (object, matrix) in self.objects.iter().zip(&world) {
            if !wanted(object) {
                continue;
            }
            for mesh in &self.meshes[object.meshes.clone()] {
                out.extend(mesh.triangles.iter().map(|triangle| {
                    triangle.map(|i| matrix.transform_point3(mesh.positions[i as usize]))
                }));
            }
        }
    }
}

/// The collision triangles of a `COL_` file and the cell the converter chose: for the
/// bench in `sweep.rs`.
#[cfg(test)]
pub(crate) fn collision_file(file: &[u8]) -> Result<(Vec<[Vec3; 3]>, Option<f32>), SceneError> {
    let parsed = parse(file)?;
    let mut triangles = Vec::new();
    parsed.triangles(|_| true, &mut triangles);
    Ok((triangles, parsed.cell))
}

/// What an object's `Blend` property asks for: a glow (the text `add`) or shade
/// (`subtract`). Anything else, or no such property, leaves the object as it is.
fn blend_of(properties: &[(String, Value)]) -> Option<Blend> {
    properties
        .iter()
        .find_map(|(name, value)| match (name.as_str(), value) {
            ("Blend", Value::Text(mode)) if mode.eq_ignore_ascii_case("add") => Some(Blend::Add),
            ("Blend", Value::Text(mode)) if mode.eq_ignore_ascii_case("subtract") => {
                Some(Blend::Subtract)
            }
            _ => None,
        })
}

fn is_collider(object: &Object) -> bool {
    switched_on(&object.properties, "ColliderMarker")
}

fn is_trigger(object: &Object) -> bool {
    switched_on(&object.properties, "Trigger")
}

/// Whether an object's meshes are left out of the picture: collision surfaces and
/// trigger volumes are.
fn is_unseen(object: &Object) -> bool {
    is_collider(object) || is_trigger(object)
}

/// Loading for streaming.
mod arrive;
pub(crate) use arrive::{Arriving, Link, SharedPictures};

/// Bytes of a file read in one part of a [`Loading`].
const PIECE: usize = 64 * 1024;
/// About how many triangles are handed to the renderer in one part.
const BATCH: usize = 2048;

/// A file being read a piece at a time.
struct Reading {
    file: ps2_rt::fs::File,
    data: Vec<u8>,
    at: usize,
}

impl Reading {
    fn open(name: &str) -> Result<Reading, ps2_rt::fs::Error> {
        let mut file = ps2_rt::fs::open_asset(name)?;
        let size = file.size()? as usize;
        Ok(Reading {
            file,
            data: alloc::vec![0; size],
            at: 0,
        })
    }

    /// How many pieces the file is read in.
    fn pieces(&self) -> u32 {
        self.data.len().div_ceil(PIECE).max(1) as u32
    }

    /// Reads the next piece; true once the whole file is in.
    fn step(&mut self) -> Result<bool, ps2_rt::fs::Error> {
        let end = (self.at + PIECE).min(self.data.len());
        if self.file.read(&mut self.data[self.at..end])? < end - self.at {
            // Shorter than it said it was.
            return Err(ps2_rt::fs::Error(-1));
        }
        self.at = end;
        Ok(end == self.data.len())
    }
}

/// How far loading one scene file has come.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Read,
    Textures,
    Meshes,
    Props,
    Finish,
    Collision,
}

/// One scene file on its way in.
struct Job {
    /// The file's path, under which the scene is remembered; `None` for a scene from
    /// bytes in memory.
    path: Option<String>,
    /// For a level, its name: its collision is built too.
    level: Option<String>,
    stage: Stage,
    /// The file being read at the moment: the scene, one of its textures, its collision.
    reading: Option<Reading>,
    parsed: Option<Parsed>,
    /// The meshes not handed over yet, and for all of them whether they are drawn.
    raw: alloc::vec::IntoIter<RawMesh>,
    drawn: Vec<bool>,
    /// The next texture, or the next prop, depending on the stage.
    next: usize,
    textures: Vec<(TextureId, bool)>,
    meshes: Vec<(MeshId, usize, bool)>,
    /// Objects with a `PropSpawn` property and the prop each asks for.
    wanted: Vec<(usize, String)>,
    props: Vec<(usize, SceneId)>,
    /// For a level: the triangles of its own `ColliderMarker` objects.
    own: Vec<[Vec3; 3]>,
    scene: Option<SceneId>,
    /// Whether the props its `PropSpawn` objects ask for are loaded with it (not for a
    /// tile, whose props come and go by distance: see [`crate::Tiles`]).
    with_props: bool,
}

impl Job {
    fn new(path: Option<String>, level: Option<String>) -> Job {
        Job {
            path,
            level,
            stage: Stage::Read,
            reading: None,
            parsed: None,
            raw: Vec::new().into_iter(),
            drawn: Vec::new(),
            next: 0,
            textures: Vec::new(),
            meshes: Vec::new(),
            wanted: Vec::new(),
            props: Vec::new(),
            own: Vec::new(),
            scene: None,
            with_props: true,
        }
    }

    /// Takes the scene file once it has been read. Returns how many parts are left to
    /// do for it: one per texture, the batches of meshes, and putting it together.
    fn accept(&mut self, mut parsed: Parsed) -> u32 {
        parsed.size_triggers();
        if self.level.is_some() {
            parsed.triangles(is_collider, &mut self.own);
        }
        self.take_over(parsed)
    }

    /// The second half of [`Job::accept`], once nothing needs the meshes' corners any more.
    #[inline(always)]
    fn take_over(&mut self, mut parsed: Parsed) -> u32 {
        // Meshes of collision-only objects and of triggers are never drawn: they are not
        // handed over.
        self.drawn = alloc::vec![false; parsed.meshes.len()];
        for object in parsed.objects.iter().filter(|object| !is_unseen(object)) {
            self.drawn[object.meshes.clone()].fill(true);
        }
        for (index, object) in parsed.objects.iter().enumerate() {
            if !self.with_props {
                break;
            }
            for (name, value) in &object.properties {
                if let ("PropSpawn", Value::Text(prop)) = (name.as_str(), value) {
                    self.wanted.push((index, prop.clone()));
                }
            }
        }
        // The batches the meshes will go over in, counted the way `Loading::step` cuts them.
        let (mut batches, mut filled) = (0, BATCH);
        for mesh in &parsed.meshes {
            if filled >= BATCH {
                (batches, filled) = (batches + 1, 0);
            }
            filled += mesh.triangles.len().max(1);
        }
        let parts = parsed.textures.len() as u32 + batches + 1 + self.level.is_some() as u32;
        self.textures.reserve_exact(parsed.textures.len());
        self.meshes.reserve_exact(parsed.meshes.len());
        self.raw = core::mem::take(&mut parsed.meshes).into_iter();
        self.parsed = Some(parsed);
        self.stage = Stage::Textures;
        parts
    }

    /// The scene, once its textures, meshes and props are loaded.
    #[inline(always)]
    fn scene_data(&mut self) -> SceneData {
        let parsed = self.parsed.take().unwrap();
        let textures = &self.textures;
        let materials = parsed
            .materials
            .iter()
            .map(|&(color, opacity, texture, flags, cutoff)| Material {
                color,
                opacity,
                texture: (texture >= 0).then(|| textures[texture as usize]),
                unlit: flags & 1 != 0,
                double_sided: flags & 2 != 0,
                alpha_mode: match flags >> 2 & 3 {
                    0 => AlphaMode::Opaque,
                    1 => AlphaMode::Cutout(cutoff),
                    _ => AlphaMode::Blend,
                },
            })
            .collect();
        let mut by_name: Vec<u16> = (0..parsed.objects.len() as u16).collect();
        by_name.sort_unstable_by(|&a, &b| name_order(&parsed.objects, a, b));
        SceneData {
            materials,
            meshes: core::mem::take(&mut self.meshes),
            objects: parsed.objects,
            clips: parsed.clips,
            armatures: parsed.armatures,
            collision: None,
            props: core::mem::take(&mut self.props),
            by_name,
            ledges: None,
        }
    }
}

/// A scene being loaded a part at a time, so that the game can keep drawing (a loading
/// screen, say) while it comes in. Call [`Loading::step`] once a frame until it returns
/// the scene. ([`Levels`](crate::Levels) does all of this for a game's levels.)
///
/// A part is: one piece of a file (64 KB), one texture decoded and copied to video
/// memory, a batch of meshes (about 2000 triangles), or a level's collision. The props
/// a scene asks for are loaded the same way, part by part, before it is finished.
///
/// What still stops the picture: a part is not interrupted. Reading 64 KB takes as long
/// as the device needs (a disc must first find the file), and a large texture is decoded
/// and copied in one go.
///
/// ```ignore
/// fn load(mut loading: ResMut<MyLoading>, mut scenes: ResMut<Scenes>,
///         mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
///     match loading.0.step(&mut scenes, &mut display, &mut meshes) {
///         Ok(Some(scene)) => { /* loaded: spawn it */ }
///         Ok(None) => { /* loading.0.progress() is how far it is, 0..1 */ }
///         Err(error) => panic!("{error:?}"),
///     }
/// }
/// ```
pub struct Loading {
    /// The scene asked for and, above it, the props being loaded for it.
    jobs: Vec<Job>,
    /// Read each file in one go and do not stop between parts ([`Scenes::load`]).
    whole: bool,
    /// Parts done and parts known of so far.
    done: u32,
    total: u32,
    result: Option<SceneId>,
}

impl Loading {
    fn start(job: Job) -> Loading {
        Loading {
            jobs: alloc::vec![job],
            whole: false,
            done: 0,
            total: 1,
            result: None,
        }
    }

    /// Starts loading a scene file; `path` as for [`Scenes::load`].
    pub fn scene(path: &str) -> Loading {
        Loading::start(Job::new(Some(String::from(path)), None))
    }

    /// Starts loading a level with its collision and props; see [`Scenes::load_level`].
    pub fn level(name: &str) -> Loading {
        Loading::start(Job::new(
            Some(format!("levels/LVL_{name}.scn")),
            Some(String::from(name)),
        ))
    }

    /// Starts loading the prop `PROP_<name>`; see [`Scenes::load_prop`].
    pub fn prop(name: &str) -> Loading {
        Loading::scene(&format!("props/PROP_{name}.scn"))
    }

    /// How much is done, from 0 to 1: parts done out of the parts known of. (The count
    /// grows when a scene turns out to ask for props, so this can step back a little.)
    pub fn progress(&self) -> f32 {
        if self.result.is_some() {
            return 1.0;
        }
        (self.done as f32 / self.total.max(1) as f32).min(1.0)
    }

    /// Does the next part. `Ok(None)`: there is more to do; `Ok(Some(scene))`: loaded
    /// (and every later call says the same). After an error nothing more can be done
    /// with this `Loading`; what it had loaded so far stays loaded until it is unloaded
    /// ([`Scenes::unload_since`]).
    pub fn step(
        &mut self,
        scenes: &mut Scenes,
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<Option<SceneId>, SceneError> {
        loop {
            let Some(job) = self.jobs.last_mut() else {
                return Ok(self.result);
            };
            match job.stage {
                Stage::Read => {
                    let path = job.path.as_deref().unwrap_or_default();
                    // A file loaded before is not loaded again.
                    let known = scenes.by_path.iter().find(|(known, _)| known == path);
                    if let Some(&(_, scene)) = known {
                        if let Some(level) = &job.level
                            && scenes.collision(scene).is_none()
                        {
                            scenes.collision_of_loaded(scene, level)?;
                        }
                        self.done += 1;
                        self.deliver(scene);
                        continue;
                    }
                    let read = read_part(&mut job.reading, path, self.whole, &mut self.total);
                    if let Some(file) = read.map_err(SceneError::File)? {
                        self.total += job.accept(parse(&file)?);
                    }
                }
                Stage::Textures => {
                    let textures = &job.parsed.as_ref().unwrap().textures;
                    let Some((path, repeat)) = textures.get(job.next) else {
                        (job.stage, job.next) = (Stage::Meshes, 0);
                        continue;
                    };
                    let read = read_part(&mut job.reading, path, self.whole, &mut self.total);
                    let file_error = |error| SceneError::Texture(ImageError::File(error));
                    if let Some(file) = read.map_err(file_error)? {
                        let image = ps2_image::Image::from_qoi(&file)
                            .map_err(|error| SceneError::Texture(ImageError::Format(error)))?;
                        job.textures.push((display.load_image(&image), *repeat));
                        job.next += 1;
                    }
                }
                Stage::Meshes => {
                    let mut filled = 0;
                    while filled < BATCH || self.whole {
                        let Some(raw) = job.raw.next() else {
                            break;
                        };
                        filled += raw.triangles.len().max(1);
                        let drawn = job.drawn[job.meshes.len()];
                        let (material, has_normals) = (raw.material, !raw.normals.is_empty());
                        let mesh = if drawn {
                            raw.into_mesh()
                        } else {
                            Mesh::new(Vec::new(), Vec::new())
                        };
                        job.meshes.push((meshes.add(mesh), material, has_normals));
                    }
                    if filled == 0 {
                        (job.stage, job.next) = (Stage::Props, 0);
                        continue;
                    }
                }
                Stage::Props => {
                    // The props this scene's objects ask for, one after another: each is
                    // loaded like the scene itself, and handed back by `deliver`.
                    match job.wanted.get(job.next) {
                        Some((_, prop)) => {
                            let path = format!("props/PROP_{prop}.scn");
                            self.total += 1;
                            self.jobs.push(Job::new(Some(path), None));
                        }
                        None => job.stage = Stage::Finish,
                    }
                    continue;
                }
                Stage::Finish => {
                    let scene = SceneId(scenes.scenes.push(job.scene_data()));
                    if let Some(path) = job.path.take() {
                        scenes.by_path.push((path, scene));
                    }
                    if job.level.is_some() {
                        (job.stage, job.scene) = (Stage::Collision, Some(scene));
                    } else {
                        self.deliver(scene);
                    }
                }
                Stage::Collision => {
                    let name = job.level.as_deref().unwrap_or_default();
                    let path = format!("collision/COL_{name}.scn");
                    // The collision collection is optional: a level without one has no
                    // walls. (A file that cannot be opened is taken for "not there".)
                    let file = if self.whole {
                        ps2_rt::fs::asset(&path).ok()
                    } else {
                        if job.reading.is_none()
                            && let Ok(reading) = Reading::open(&path)
                        {
                            self.total += reading.pieces() - 1;
                            job.reading = Some(reading);
                        }
                        match &mut job.reading {
                            Some(reading) => {
                                if !reading.step().map_err(SceneError::File)? {
                                    self.done += 1;
                                    return Ok(None);
                                }
                                job.reading.take().map(|reading| reading.data)
                            }
                            None => None,
                        }
                    };
                    let mut triangles = Vec::new();
                    let mut cell = None;
                    let mut ledges = None;
                    if let Some(file) = file {
                        let parsed = parse(&file)?;
                        parsed.triangles(|_| true, &mut triangles);
                        cell = parsed.cell;
                        if let Some(keep) = scenes.keep_ledges {
                            ledges = keep(&file);
                        }
                    }
                    triangles.append(&mut job.own);
                    let scene = job.scene.unwrap();
                    let collision = scenes.collision_from(triangles, cell);
                    if let Some(data) = scenes.scenes.get_mut(scene.0) {
                        data.collision = Some(collision);
                        data.ledges = ledges;
                    }
                    self.deliver(scene);
                }
            }
            self.done += 1;
            if !self.whole || self.jobs.is_empty() {
                return Ok(self.result);
            }
        }
    }

    /// The scene on top is loaded: it goes to the scene that asked for it as a prop, or
    /// is the result.
    fn deliver(&mut self, scene: SceneId) {
        self.jobs.pop();
        match self.jobs.last_mut() {
            Some(parent) => {
                parent.props.push((parent.wanted[parent.next].0, scene));
                parent.next += 1;
            }
            None => self.result = Some(scene),
        }
    }

    /// Everything at once.
    fn finish(
        mut self,
        scenes: &mut Scenes,
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<SceneId, SceneError> {
        self.whole = true;
        loop {
            if let Some(scene) = self.step(scenes, display, meshes)? {
                return Ok(scene);
            }
        }
    }
}

/// The grab points at the end of a `COL_` file, as they are in it (the block, its
/// length and "LDGE"), or nothing if it has none: kept beside the level's collision
/// for [`Scenes::ledges`](crate::Scenes::ledges), and only read if a game asks.
fn ledge_block(file: &[u8]) -> Option<Kept<[u8]>> {
    let length = match file {
        [.., a, b, c, d, b'L', b'D', b'G', b'E'] => u32::from_le_bytes([*a, *b, *c, *d]),
        _ => return None,
    };
    let whole = (length as usize).saturating_add(8);
    let start = file.len().checked_sub(whole)?;
    Some(Kept::new(file[start..].into()))
}

/// Reads the next piece of the asset `name` (the whole file if `whole`), opening it
/// first if `reading` is empty. Returns the file once all of it is in.
fn read_part(
    reading: &mut Option<Reading>,
    name: &str,
    whole: bool,
    total: &mut u32,
) -> Result<Option<Vec<u8>>, ps2_rt::fs::Error> {
    if whole {
        return ps2_rt::fs::asset(name).map(Some);
    }
    let file = match reading {
        Some(file) => file,
        None => {
            let file = Reading::open(name)?;
            *total += file.pieces() - 1;
            reading.insert(file)
        }
    };
    Ok(match file.step()? {
        true => reading.take().map(|file| file.data),
        false => None,
    })
}

impl Scenes {
    /// Loads a scene file with its textures and meshes. `path` is the file's place in
    /// the game's `assets/` folder (`props/PROP_Barrel.scn`); see `ps2_rt::fs::asset`.
    /// A file loaded before is not loaded again: the same scene is returned.
    ///
    /// The game stands still until the file is in; [`Loading`] loads the same thing a
    /// part at a time.
    pub fn load(
        &mut self,
        path: &str,
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<SceneId, SceneError> {
        Loading::scene(path).finish(self, display, meshes)
    }

    /// Loads a level: the collection `LVL_<name>` (what you see) and, if it was
    /// exported, `COL_<name>` (what you collide with). Objects of the level with a
    /// `ColliderMarker` property count as collision surfaces too. The props its
    /// `PropSpawn` objects ask for are loaded along with it.
    pub fn load_level(
        &mut self,
        name: &str,
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<SceneId, SceneError> {
        Loading::level(name).finish(self, display, meshes)
    }

    /// Builds the collision of a level whose scene file was loaded before as a plain
    /// scene: the files are read once more for their triangles.
    fn collision_of_loaded(&mut self, scene: SceneId, name: &str) -> Result<(), SceneError> {
        let mut triangles = Vec::new();
        let mut cell = None;
        let mut ledges = None;
        if let Ok(file) = ps2_rt::fs::asset(&format!("collision/COL_{name}.scn")) {
            let parsed = parse(&file)?;
            parsed.triangles(|_| true, &mut triangles);
            cell = parsed.cell;
            if let Some(keep) = self.keep_ledges {
                ledges = keep(&file);
            }
        }
        let file =
            ps2_rt::fs::asset(&format!("levels/LVL_{name}.scn")).map_err(SceneError::File)?;
        parse(&file)?.triangles(is_collider, &mut triangles);
        let collision = self.collision_from(triangles, cell);
        if let Some(data) = self.scenes.get_mut(scene.0) {
            data.collision = Some(collision);
            data.ledges = ledges;
        }
        Ok(())
    }

    /// Like [`Scenes::load`], from the contents of a scene file already in memory (for
    /// example built into the program with `include_bytes!`). Textures and props are
    /// still read as assets.
    pub fn load_bytes(
        &mut self,
        file: &[u8],
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<SceneId, SceneError> {
        let mut job = Job::new(None, None);
        job.accept(parse(file)?);
        Loading::start(job).finish(self, display, meshes)
    }

    /// Levels loaded from now on build their collision with the lookup cell the asset
    /// converter chose for their `COL_` file (about the size of its triangles; the build
    /// prints it), instead of the usual 4 m. Off unless switched on: see
    /// docs/collision.md, "Choosing the cell size". A level whose file names no cell
    /// keeps 4 m.
    pub fn use_converter_cells(&mut self, on: bool) {
        self.converter_cells = on;
    }

    /// A level's collision from its triangles, with the converter's cell if asked for.
    fn collision_from(&self, triangles: Vec<[Vec3; 3]>, cell: Option<f32>) -> Collision {
        match cell {
            Some(cell) if self.converter_cells => {
                Collision::from_triangles_with_cell(triangles, cell)
            }
            _ => Collision::from_triangles(triangles),
        }
    }

    /// What to collide with in a level loaded by [`Scenes::load_level`].
    pub fn collision(&self, level: SceneId) -> Option<&Collision> {
        self.scenes.get(level.0)?.collision.as_ref()
    }

    /// The collision of the one loaded level that has any: `None` when none has, and
    /// when more than one has (which one is meant must then be said).
    #[inline]
    pub(crate) fn only_collision(&self) -> Option<&Collision> {
        let mut all = self
            .scenes
            .iter()
            .filter_map(|scene| scene.collision.as_ref());
        let first = all.next()?;
        all.next().is_none().then_some(first)
    }

    /// The collision of every level there is.
    #[cfg(any(feature = "debug", test))]
    pub(crate) fn collisions(&self) -> impl Iterator<Item = &Collision> {
        self.scenes
            .iter()
            .filter_map(|scene| scene.collision.as_ref())
    }

    /// Hands over the collision of a level made in code, so that it can be named as a
    /// loaded level's can: by a [`FollowCamera`](crate::FollowCamera) that stays out of
    /// its walls, and by [`BlobShadow`](crate::BlobShadow)s, which then find its floor.
    /// The scene it returns has nothing else in it.
    pub fn add_collision(&mut self, collision: Collision) -> SceneId {
        SceneId(self.scenes.push(SceneData {
            materials: Vec::new(),
            meshes: Vec::new(),
            objects: Vec::new(),
            by_name: Vec::new(),
            clips: Vec::new(),
            armatures: Vec::new(),
            collision: Some(collision),
            props: Vec::new(),
            ledges: None,
        }))
    }

    /// Puts new collision in the place of a level's: for a door that has opened. Nothing
    /// happens if the level has been unloaded.
    pub fn set_collision(&mut self, level: SceneId, collision: Collision) {
        if let Some(scene) = self.scenes.get_mut(level.0) {
            scene.collision = Some(collision);
        }
    }

    /// The floor under `point` in any loaded level: its height and the direction it
    /// faces. The highest one, if levels overlap. (For [`BlobShadow`](crate::BlobShadow).)
    pub(crate) fn surface_under(&self, point: Vec3, step: f32) -> Option<(f32, Vec3)> {
        self.scenes
            .iter()
            .filter_map(|scene| scene.collision.as_ref()?.surface(point, step))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The height of the floor under `point` in any loaded level (the highest, if
    /// levels overlap): [`Scenes::surface_under`] without the direction, which saves a
    /// square root. (For a [`BlobShadow`](crate::BlobShadow) that follows the ground.)
    pub(crate) fn ground_under(&self, point: Vec3, step: f32) -> Option<f32> {
        self.scenes
            .iter()
            .filter_map(|scene| scene.collision.as_ref()?.ground(point, step))
            .max_by(f32::total_cmp)
    }

    /// Number of objects in a scene.
    pub fn object_count(&self, scene: SceneId) -> usize {
        self.objects_of(scene).len()
    }

    /// A scene's objects; none for a scene that has been unloaded.
    pub(crate) fn objects_of(&self, scene: SceneId) -> &[Object] {
        self.scenes
            .get(scene.0)
            .map_or(&[], |data| &data.objects[..])
    }

    /// A scene's animations; none for a scene that has been unloaded.
    pub(crate) fn clips_of(&self, scene: SceneId) -> &[Clip] {
        self.scenes.get(scene.0).map_or(&[], |data| &data.clips[..])
    }

    /// A scene's objects as they are in the file: name, transform (relative to its
    /// parent) and custom properties. For reading what a level says before, or
    /// without, spawning it: a path's waypoints, say.
    pub fn objects(&self, scene: SceneId) -> impl Iterator<Item = (&str, &Transform, Properties)> {
        self.objects_of(scene).iter().map(|object| {
            (
                object.name.as_str(),
                &object.transform,
                Properties(object.properties.clone()),
            )
        })
    }

    /// The names of a scene's animations, in file order.
    pub fn animations(&self, scene: SceneId) -> impl Iterator<Item = &str> {
        self.clips_of(scene).iter().map(|clip| clip.name.as_str())
    }

    /// The number of the animation called `name`, for [`AnimationPlayer::play`].
    pub fn animation(&self, scene: SceneId, name: &str) -> Option<usize> {
        self.clips_of(scene).iter().position(|c| c.name == name)
    }

    /// Length of an animation in seconds (0 if there is no such animation).
    pub fn animation_length(&self, scene: SceneId, animation: usize) -> f32 {
        self.clips_of(scene)
            .get(animation)
            .map_or(0.0, |clip| clip.length)
    }

    /// Declares an event in an animation: a moment, `time` seconds in, that the game is
    /// told about with an [`AnimationEvent`] each time a player with
    /// [`AnimationEvents`](crate::AnimationEvents) plays through it (a footstep, the
    /// frame a blow lands). Events made in Blender arrive with the file; this is for
    /// the others. False if there is no such animation.
    pub fn add_animation_event(
        &mut self,
        scene: SceneId,
        animation: usize,
        time: f32,
        name: &str,
    ) -> bool {
        let clip = self
            .scenes
            .get_mut(scene.0)
            .and_then(|data| data.clips.get_mut(animation));
        match clip {
            Some(clip) => {
                clip.add_event(time, String::from(name));
                true
            }
            None => false,
        }
    }

    /// An animation's events in the order of their times: seconds and name.
    pub fn animation_events(
        &self,
        scene: SceneId,
        animation: usize,
    ) -> impl Iterator<Item = (f32, &str)> {
        self.clips_of(scene)
            .get(animation)
            .map_or(&[][..], |clip| &clip.events[..])
            .iter()
            .map(|(time, name)| (*time, name.as_str()))
    }

    /// The name of the event an [`AnimationEvent`] is about ("" once its scene has been
    /// unloaded).
    pub fn event_name(&self, event: &crate::AnimationEvent) -> &str {
        self.clips_of(event.scene)
            .get(event.animation)
            .and_then(|clip| clip.events.get(event.event))
            .map_or("", |(_, name)| name.as_str())
    }

    /// Finds the objects that are a coarser version of another by their names, and
    /// sets them up: for an object `Tree`, an object `Tree_LOD1` (and `Tree_LOD2`,
    /// `Tree_LOD3`) is the same thing with fewer triangles, shown instead from some
    /// distance on. `Tree`'s entity gets a [`Lod`](crate::Lod) with those meshes, and
    /// the `_LOD` objects are no longer drawn themselves. There may be as many as the
    /// artist made (`_LOD1`, `_LOD2`, ... with no gap). The distance at which each
    /// takes over is its custom property `LodDistance` in metres; without one, 20 m
    /// for `_LOD1`, 40 m for `_LOD2`, and 20 m more for each after. A `LodHide`
    /// property (metres) on the finest object hides it beyond that distance. Up to
    /// 31 coarser versions are looked for (`_LOD31`). A
    /// version with a texture of its own (a smaller one) shows it.
    ///
    /// `player` is the [`AnimationPlayer`] of the root the scene was spawned under.
    /// Returns how many objects got a `Lod`. Both objects must have one material; others
    /// are left as they are. The system [`lods_from_names`](crate::lods_from_names) calls this for
    /// every scene that is spawned.
    pub fn apply_lods(&self, player: &AnimationPlayer, commands: &mut Commands) -> usize {
        let Some(data) = self.scenes.get(player.scene.0) else {
            return 0;
        };
        let single = |object: &Object| object.meshes.len() == 1 && !is_unseen(object);
        let mut made = 0;
        for (number, object) in data.objects.iter().enumerate() {
            if !single(object) || crate::lod::coarser_name(&object.name).is_some() {
                continue;
            }
            let Some(entity) = player.entity(number) else {
                continue;
            };
            let finest = data.part(&data.meshes[object.meshes.start]);
            let mut lod = crate::Lod::new(finest.mesh);
            // Each version's own texture: the converter's automatic versions may have a
            // smaller one (`<file>.<n>.qoi`). Swapped only if some version's differs.
            let mut textures = alloc::vec![finest.texture];
            for level in 1..=crate::lod::MOST_VERSIONS {
                let name = format!("{}_LOD{level}", object.name);
                let Some(coarser) = self.object_named(player.scene, &name) else {
                    break;
                };
                let other = &data.objects[coarser];
                if !single(other) {
                    break;
                }
                let distance = other
                    .properties
                    .iter()
                    .find_map(|(name, value)| match value {
                        Value::Number(metres) if name == "LodDistance" => Some(*metres),
                        _ => None,
                    })
                    .unwrap_or(20.0 * level as f32);
                let part = data.part(&data.meshes[other.meshes.start]);
                lod = lod.then(part.mesh, distance);
                textures.push(part.texture);
                if let Some(coarser) = player.entity(coarser) {
                    commands.entity(coarser).remove::<Mesh3d>();
                }
            }
            if textures.iter().any(|texture| *texture != finest.texture) {
                lod = lod.textures(&textures);
            }
            // `LodHide` on the finest: beyond that distance, nothing is drawn.
            let hide = object
                .properties
                .iter()
                .find_map(|(name, value)| match value {
                    Value::Number(metres) if name == "LodHide" => Some(*metres),
                    _ => None,
                });
            if let Some(hide) = hide {
                lod = lod.hide_beyond(hide);
            }
            if lod.levels().len() > 1 || hide.is_some() {
                commands.entity(entity).insert(lod);
                made += 1;
            }
        }
        made
    }

    /// The number of the object called `name` in Blender (file order, as
    /// [`AnimationPlayer::entity`] counts). Names are looked up in a sorted list made
    /// when the scene was loaded: no walk over the objects, let alone over entities.
    pub fn object_named(&self, scene: SceneId, name: &str) -> Option<usize> {
        let data = self.scenes.get(scene.0)?;
        data.by_name
            .binary_search_by(|&object| data.objects[object as usize].name.as_str().cmp(name))
            .ok()
            .map(|place| data.by_name[place] as usize)
    }

    /// The entity spawned for the object called `name` in Blender. `player` is the
    /// [`AnimationPlayer`] on the root the scene was spawned under (it knows which
    /// entities are this copy's: a scene can be spawned many times).
    pub fn entity_named(&self, player: &AnimationPlayer, name: &str) -> Option<Entity> {
        player.entity(self.object_named(player.scene, name)?)
    }

    /// The mesh of the object called `name` as [`Scenes::spawn`] would draw it, with
    /// its material: for drawing it yourself, many times over with
    /// [`Instances`](crate::Instances) or from afar with a [`Lod`](crate::Lod), without
    /// spawning the scene. For an object with several materials, the first one's part.
    /// `None` if there is no such object or it has no mesh that is drawn.
    pub fn mesh_named(&self, scene: SceneId, name: &str) -> Option<Mesh3d> {
        let data = self.scenes.get(scene.0)?;
        let object = &data.objects[self.object_named(scene, name)?];
        let part = data.meshes.get(object.meshes.start)?;
        (!object.meshes.is_empty() && !is_unseen(object)).then(|| data.part(part))
    }

    /// Where object number `object` is in its scene: its own transform after all its
    /// parents'.
    fn place_of(data: &SceneData, object: usize) -> Transform {
        let mut place = data.objects[object].transform;
        let mut parent = data.objects[object].parent;
        while let Some(above) = parent {
            place = data.objects[above].transform.mul_transform(place);
            parent = data.objects[above].parent;
        }
        place
    }

    /// Where the object called `name` is in its scene, read from the file: for placing
    /// something at a marker (an empty in Blender) without looking for its entity.
    /// Relative to the scene's root: if you moved the root, apply its transform too.
    pub fn marker(&self, scene: SceneId, name: &str) -> Option<Transform> {
        let data = self.scenes.get(scene.0)?;
        Some(Self::place_of(data, self.object_named(scene, name)?))
    }

    /// Every object whose name starts with `prefix`, with its place in the scene, in the
    /// order of the names. Blender names copies `Crate`, `Crate.001`, `Crate.002`:
    /// `markers(level, "Crate")` is all of them.
    pub fn markers<'a>(
        &'a self,
        scene: SceneId,
        prefix: &'a str,
    ) -> impl Iterator<Item = (&'a str, Transform)> {
        let data = self.scenes.get(scene.0);
        let names = data.map_or(&[][..], |data| &data.by_name[..]);
        // Names that start with the prefix are next to each other in the sorted list.
        let first = names.partition_point(|&object| {
            data.is_some_and(|data| data.objects[object as usize].name.as_str() < prefix)
        });
        names[first..]
            .iter()
            .map(move |&object| (data.unwrap(), object as usize))
            .take_while(move |(data, object)| data.objects[*object].name.starts_with(prefix))
            .map(|(data, object)| {
                (
                    data.objects[object].name.as_str(),
                    Self::place_of(data, object),
                )
            })
    }

    /// The scene's spawn points (objects with a `SpawnPoint` property) in file order:
    /// each with its name and its place in the scene. The name is the property's value
    /// if that is text (`SpawnPoint = "north gate"`), otherwise the object's own name.
    pub fn spawn_points(&self, scene: SceneId) -> impl Iterator<Item = (&str, Transform)> {
        let data = self.scenes.get(scene.0);
        self.objects_of(scene)
            .iter()
            .enumerate()
            .filter_map(move |(number, object)| {
                let (_, value) = object
                    .properties
                    .iter()
                    .find(|(n, value)| n == "SpawnPoint" && value.is_on())?;
                let name = match value {
                    Value::Text(name) => name.as_str(),
                    Value::Number(_) => object.name.as_str(),
                };
                Some((name, Self::place_of(data?, number)))
            })
    }

    /// The spawn point called `name` (see [`Scenes::spawn_points`]).
    pub fn spawn_point(&self, scene: SceneId, name: &str) -> Option<Transform> {
        self.spawn_points(scene)
            .find(|(known, _)| *known == name)
            .map(|(_, place)| place)
    }

    /// Whether the scene is loaded (false once it has been unloaded).
    pub fn is_loaded(&self, scene: SceneId) -> bool {
        self.scenes.get(scene.0).is_some()
    }

    /// How many scenes are loaded.
    pub fn len(&self) -> usize {
        self.scenes.len()
    }

    /// True when no scenes are loaded.
    pub fn is_empty(&self) -> bool {
        self.scenes.len() == 0
    }

    /// Notes everything that is loaded now: scenes, meshes, textures and fonts, whoever
    /// loaded them. [`Scenes::unload_since`] later unloads everything loaded after this
    /// moment.
    pub fn mark(&self, display: &Display, meshes: &Meshes) -> LoadMark {
        LoadMark {
            scenes: self.scenes.mark(),
            meshes: meshes.mark(),
            display: display.mark(),
        }
    }

    /// Unloads everything loaded since `mark` was taken: scenes with their collision and
    /// animations, their meshes, their textures, and also the meshes, textures and fonts
    /// the game loaded itself in that time. Memory and video memory are free again at
    /// once, and a file unloaded this way is read again when it is next asked for.
    ///
    /// This is the one way to unload, because textures are stacked in video memory:
    /// everything after a moment, never one thing from the middle. Load what stays for
    /// the whole game first, take a mark, then load what comes and goes (a level).
    ///
    /// Every entity with an [`AnimationPlayer`] of an unloaded scene (the root a scene
    /// was spawned under) is despawned by the plugin before the frame is drawn (after
    /// `PostUpdate`), and its children with it. Other entities that still hold a stale [`MeshId`] or
    /// [`TextureId`] are simply not drawn; despawn them yourself.
    pub fn unload_since(&mut self, mark: LoadMark, display: &mut Display, meshes: &mut Meshes) {
        self.scenes.unload_since(mark.scenes);
        let scenes = &self.scenes;
        self.by_path
            .retain(|(_, scene)| scenes.get(scene.0).is_some());
        meshes.unload_since(mark.meshes);
        display.unload_since(mark.display);
        self.unloads = self.unloads.wrapping_add(1);
        self.sweep = Some(sweep);
    }

    /// From now on, what is loaded can be given back one scene at a time
    /// ([`Scenes::release`]) and what is pushed while `reuse` is on takes freed places:
    /// for streaming (see [`crate::Tiles`]).
    /// Keeps the grab points of every level loaded from now on, as they are in its
    /// `COL_` file, for [`Scenes::ledges`] (which reads them without opening the file
    /// again). Call it before the level is loaded; [`crate::Tiles`] does it by itself.
    pub fn keep_ledges(&mut self) {
        self.keep_ledges = Some(ledge_block);
    }

    pub(crate) fn stream(&mut self, display: &mut Display, meshes: &mut Meshes, reuse: bool) {
        self.keep_ledges();
        self.scenes.begin_later();
        self.scenes.set_reuse(reuse);
        // What streams in is built with the converter's cell: a tile is often wider
        // than 64 cells of 4 m. (The game's own setting is kept for its own levels.)
        if reuse {
            self.streaming_cells = core::mem::replace(&mut self.converter_cells, true);
        } else {
            self.converter_cells = self.streaming_cells;
        }
        meshes.stream(reuse);
        display.stream(reuse);
        // Entities of a released scene are despawned like those of an unloaded one.
        if self.sweep.is_none() {
            self.sweep = Some(sweep);
        }
    }

    /// Whether this scene was loaded while streaming, and so can be released.
    pub(crate) fn can_release(&self, scene: SceneId) -> bool {
        self.scenes.can_free(scene.0)
    }

    /// The scene loaded from `path`, if it is loaded.
    pub(crate) fn loaded_path(&self, path: &str) -> Option<SceneId> {
        self.by_path
            .iter()
            .find(|(known, _)| known == path)
            .map(|&(_, scene)| scene)
    }

    /// Gives back one scene loaded while streaming, with its meshes and textures (not
    /// the props it placed: those are scenes of their own). Its entities are despawned
    /// before the frame is drawn, as after [`Scenes::unload_since`]. The video memory of
    /// its textures is the caller's to empty (a slot's stretch, see [`crate::Tiles`]).
    /// The pictures in `shared` stay: other scenes draw with them.
    /// False if the scene cannot be released (loaded before streaming began, or gone).
    pub(crate) fn release(
        &mut self,
        scene: SceneId,
        display: &mut Display,
        meshes: &mut Meshes,
        shared: &SharedPictures,
    ) -> bool {
        if !self.scenes.can_free(scene.0) {
            return false;
        }
        let Some(data) = self.scenes.get_mut(scene.0) else {
            return false;
        };
        let data = core::mem::replace(data, SceneData::empty());
        for &(mesh, _, _) in &data.meshes {
            meshes.free(mesh);
        }
        for material in &data.materials {
            if let Some((texture, _)) = material.texture
                && !shared.iter().any(|&(_, stays)| stays == texture)
            {
                display.free_texture(texture);
            }
        }
        self.scenes.free(scene.0, SceneData::empty());
        self.by_path.retain(|&(_, known)| known != scene);
        self.unloads = self.unloads.wrapping_add(1);
        true
    }

    /// A level's collision, to change in place.
    pub(crate) fn collision_mut(&mut self, level: SceneId) -> Option<&mut Collision> {
        self.scenes.get_mut(level.0)?.collision.as_mut()
    }

    /// The grab-point block of a level's `COL_` file (empty if it has none).
    pub(crate) fn ledge_bytes(&self, level: SceneId) -> &[u8] {
        self.scenes
            .get(level.0)
            .and_then(|data| data.ledges.as_deref())
            .unwrap_or(&[])
    }

    /// Takes a level's collision out of it (for a tile's, which goes into the
    /// collision of every tile: see [`crate::Tiles::collision`]).
    pub(crate) fn take_collision(&mut self, level: SceneId) -> Option<Collision> {
        self.scenes.get_mut(level.0)?.collision.take()
    }

    /// Loads the prop `PROP_<name>` (once: later calls return the same scene).
    pub fn load_prop(
        &mut self,
        name: &str,
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<SceneId, SceneError> {
        self.load(&format!("props/PROP_{name}.scn"), display, meshes)
    }

    /// Makes one more copy of the prop `PROP_<name>` at `place` and returns its root
    /// (see [`Scenes::spawn`]): an enemy, a pickup, anything made once in Blender and
    /// used many times. The file is read the first time only; every copy draws from the
    /// same meshes and textures. To keep that first read out of the middle of play,
    /// call [`Scenes::load_prop`] while the level loads.
    pub fn spawn_prop(
        &mut self,
        name: &str,
        place: Transform,
        commands: &mut Commands,
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<Entity, SceneError> {
        let scene = self.load_prop(name, display, meshes)?;
        let root = commands.spawn((place, Name::new(String::from(name)))).id();
        self.spawn_under(scene, root, commands);
        Ok(root)
    }

    /// Makes the scene's entities. Returns the root: an entity with an identity transform
    /// that every top-level object is a child of, so moving, turning or scaling the root
    /// moves the whole scene, and despawning it removes all of it. The root also carries
    /// the scene's [`AnimationPlayer`].
    ///
    /// Each object becomes an entity with its [`Name`], `Transform` and parent. Mesh
    /// objects get a [`Mesh3d`] (an object with several materials gets one child per
    /// extra material), the first camera object a [`Camera3d`], and every sun a [`Sun`]
    /// with its colour and strength; the first sun also sets the [`Light`]'s direction.
    pub fn spawn(&self, scene: SceneId, commands: &mut Commands) -> Entity {
        let root = commands
            .spawn((Transform::IDENTITY, Name::new("scene")))
            .id();
        self.spawn_under(scene, root, commands);
        root
    }

    /// Makes the scene's entities as children of `root` and gives `root` the scene's
    /// [`AnimationPlayer`]. Use it to put a scene (a prop, a character) on an entity of
    /// your own: `root` needs a `Transform`.
    pub fn spawn_under(&self, scene: SceneId, root: Entity, commands: &mut Commands) {
        self.spawn_part(scene, root, commands, None, None);
    }

    /// [`Scenes::spawn_under`] for one top-level object of the scene and everything
    /// under it (`only`; all of them with `None`), with the props in `props` in place
    /// of those loaded with the scene. Returns the entity of every object, with
    /// `Entity::PLACEHOLDER` for those not made (empty when `only` is `None`).
    ///
    /// Always inlined: in [`Scenes::spawn_under`] both are `None`, and what they would
    /// do is left out, so a game that does not stream spawns with the code it had.
    #[inline(always)]
    pub(crate) fn spawn_part(
        &self,
        scene: SceneId,
        root: Entity,
        commands: &mut Commands,
        only: Option<usize>,
        props: Option<&[(usize, SceneId)]>,
    ) -> Vec<Entity> {
        // (A scene that has been unloaded: nothing to make.)
        let Some(data) = self.scenes.get(scene.0) else {
            return Vec::new();
        };
        let mut entities: Vec<Entity> = Vec::with_capacity(data.objects.len());
        let (mut has_camera, mut has_sun) = (false, false);
        // Mesh parts that follow an armature: the entity and the armature's number.
        let mut bent: Vec<(Entity, usize)> = Vec::new();
        // With `only`: the top-level object above each object.
        let mut tops: Vec<usize> = Vec::new();
        for (number, object) in data.objects.iter().enumerate() {
            if let Some(only) = only {
                let top = object.parent.map_or(number, |index| tops[index]);
                tops.push(top);
                if top != only {
                    entities.push(Entity::PLACEHOLDER);
                    continue;
                }
            }
            let parent = object.parent.map_or(root, |index| entities[index]);
            let entity = commands
                .spawn((
                    object.transform,
                    Name::new(object.name.clone()),
                    ChildOf(parent),
                ))
                .id();
            let collider = is_collider(object);
            // A collision surface is not drawn, and neither is a trigger.
            let parts = if is_unseen(object) {
                &[][..]
            } else {
                &data.meshes[object.meshes.clone()]
            };
            let blend = blend_of(&object.properties);
            // A texture that moves, and fog that stays away (custom properties): they
            // belong on every entity that draws a part of the object.
            let number = |name: &str| {
                object
                    .properties
                    .iter()
                    .find_map(|(key, value)| match value {
                        Value::Number(number) if key == name => Some(*number),
                        _ => None,
                    })
            };
            let speed = Vec2::new(
                number("ScrollU").unwrap_or(0.0),
                number("ScrollV").unwrap_or(0.0),
            );
            let no_fog = switched_on(&object.properties, "NoFog");
            for (n, part) in parts.iter().enumerate() {
                let part = data.part(part);
                let part = if n == 0 {
                    commands.entity(entity).insert(part).id()
                } else {
                    commands
                        .spawn((part, Transform::IDENTITY, ChildOf(entity)))
                        .id()
                };
                if let Some(blend) = blend {
                    commands.entity(part).insert(blend);
                }
                if speed != Vec2::ZERO {
                    commands.entity(part).insert(UvScroll::new(speed));
                }
                if no_fog {
                    commands.entity(part).insert(NoFog);
                }
                if let Some(armature) = object.armature {
                    bent.push((part, armature));
                }
            }
            if object.kind == 3 {
                // A sun shines along its own −z axis, in the colour it has in Blender.
                let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                let [r, g, b, strength] = object.extra;
                commands.entity(entity).insert(Sun {
                    color: Color(byte(r), byte(g), byte(b)),
                    brightness: strength,
                });
            }
            match object.kind {
                2 if !has_camera => {
                    has_camera = true;
                    commands.entity(entity).insert(Camera3d {
                        fov_degrees: object.extra[0].to_degrees(),
                        near: object.extra[1],
                        far: object.extra[2],
                    });
                }
                3 if !has_sun => {
                    has_sun = true;
                    // A sun shines along its own −z axis. (Parents' rotations are not
                    // applied: suns are rarely parented.)
                    commands.insert_resource(Light {
                        direction: object.transform.rotation * Vec3::NEG_Z,
                        ..Light::default()
                    });
                }
                _ => {}
            }
            // Custom properties: all of them for the game to read, and the ones the
            // engine knows as components (`Blend` was given to the meshes above).
            if !object.properties.is_empty() {
                let properties = Properties(object.properties.clone());
                let mut entity = commands.entity(entity);
                if properties.on("SpawnPoint") {
                    entity.insert(SpawnPoint);
                }
                if let Some(speed) = properties.number("Rotate") {
                    entity.insert(Rotate { speed });
                }
                if collider {
                    entity.insert(ColliderMarker);
                }
                if properties.on("Trigger") {
                    // A box as large as the object's mesh, or for an empty one metre
                    // each way from its middle; the object's scale stretches either.
                    let (offset, half) = object.bounds.unwrap_or((Vec3::ZERO, Vec3::ONE));
                    let shape = if properties.text("Trigger") == Some("sphere") {
                        Shape::Sphere {
                            radius: half.max_element(),
                        }
                    } else {
                        Shape::Cuboid { half }
                    };
                    let bits = |name: &str, otherwise: u16| {
                        properties
                            .number(name)
                            .map_or(otherwise, |number| number as u16)
                    };
                    entity.insert(Collider {
                        shape,
                        offset,
                        layers: bits("Layers", 1),
                        mask: bits("Mask", 1),
                        trigger: true,
                    });
                }
                if let Some(prop) = properties.text("PropSpawn") {
                    entity.insert(PropSpawn {
                        prop: String::from(prop),
                    });
                }
                entity.insert(properties);
            }
            entities.push(entity);
        }
        // Meshes bent by an armature: each part gets the entities of its bones.
        for (part, armature) in bent {
            let armature = &data.armatures[armature];
            commands.entity(part).insert(crate::skin::Skin::new(
                armature.bones.iter().map(|&bone| entities[bone]).collect(),
                armature.from_rest.clone(),
            ));
        }
        // Props: each `PropSpawn` object gets its prop's objects as children.
        for &(object, prop) in props.unwrap_or(&data.props) {
            if only.is_some() && entities[object] == Entity::PLACEHOLDER {
                continue;
            }
            self.spawn_under(prop, entities[object], commands);
        }
        let made = if only.is_some() {
            entities.clone()
        } else {
            Vec::new()
        };
        commands.entity(root).insert(AnimationPlayer {
            scene,
            entities,
            animation: None,
            time: 0.0,
            speed: 1.0,
            repeat: true,
            fresh: false,
            span: Span::default(),
            driven: FREE,
        });
        made
    }

    /// The top-level objects of a scene (those without a parent), by number: each with
    /// its place, its properties, the ball round its meshes and those under it (middle
    /// in the scene's space, radius) if it has any, and the objects under it (itself
    /// included) with a `PropSpawn` property: their numbers, places in the scene and
    /// props. For streaming (see [`crate::Tiles`]).
    #[allow(clippy::type_complexity)]
    pub(crate) fn top_objects(
        &self,
        scene: SceneId,
        meshes: &Meshes,
        mut each: impl FnMut(
            usize,
            &Transform,
            &Properties,
            Option<(Vec3, f32)>,
            &[(usize, Transform, String)],
        ),
    ) {
        let Some(data) = self.scenes.get(scene.0) else {
            return;
        };
        // The ball round each top-level object's meshes and those of everything under it.
        let world: Vec<Transform> = {
            let mut world: Vec<Transform> = Vec::with_capacity(data.objects.len());
            for object in &data.objects {
                let place = match object.parent {
                    Some(parent) => world[parent].mul_transform(object.transform),
                    None => object.transform,
                };
                world.push(place);
            }
            world
        };
        let mut balls: Vec<Option<(Vec3, f32)>> = alloc::vec![None; data.objects.len()];
        let mut props: Vec<Vec<(usize, Transform, String)>> =
            (0..data.objects.len()).map(|_| Vec::new()).collect();
        let mut tops: Vec<usize> = Vec::with_capacity(data.objects.len());
        for (number, object) in data.objects.iter().enumerate() {
            let top = object.parent.map_or(number, |index| tops[index]);
            tops.push(top);
            for (name, value) in &object.properties {
                if let ("PropSpawn", Value::Text(prop)) = (name.as_str(), value) {
                    props[top].push((number, world[number], prop.clone()));
                }
            }
            if is_unseen(object) {
                continue;
            }
            for &(mesh, _, _) in &data.meshes[object.meshes.clone()] {
                let Some((centre, radius)) = meshes.get(mesh).map(|mesh| mesh.bounds()) else {
                    continue;
                };
                let place = &world[number];
                let centre = place.transform_point(centre);
                let radius = radius * place.scale.abs().max_element();
                balls[top] = Some(match balls[top] {
                    None => (centre, radius),
                    Some((c, r)) => {
                        // The ball round two balls.
                        let gap = ps2_rt::float::sqrt((centre - c).length_squared());
                        if gap + radius <= r {
                            (c, r)
                        } else if gap + r <= radius {
                            (centre, radius)
                        } else {
                            let reach = (gap + r + radius) / 2.0;
                            let towards = if gap > 0.0 {
                                (centre - c) / gap
                            } else {
                                Vec3::ZERO
                            };
                            (c + towards * (reach - r), reach)
                        }
                    }
                });
            }
        }
        for (number, object) in data.objects.iter().enumerate() {
            if object.parent.is_some() {
                continue;
            }
            let properties = Properties(object.properties.clone());
            each(
                number,
                &object.transform,
                &properties,
                balls[number],
                &props[number],
            );
        }
    }
}

/// Which of two objects' names comes first. (A function of its own, and never made part
/// of its caller: the sort that uses it is otherwise 20 KB of program, the comparison
/// of two names copied into its every step.)
#[inline(never)]
fn name_order(objects: &[Object], a: u16, b: u16) -> core::cmp::Ordering {
    objects[a as usize].name.cmp(&objects[b as usize].name)
}

/// The job an unload has asked for, if the plugin has not taken it yet.
pub(crate) fn requested(world: &mut World) -> crate::jobs::Request {
    let mut scenes = world.get_resource_mut::<Scenes>()?;
    scenes.bypass_change_detection().sweep.take()
}

/// What [`despawn_unloaded`] reads.
type Sweeping<'w, 's> = (
    Commands<'w, 's>,
    Res<'w, Scenes>,
    Local<'s, u32>,
    Query<'w, 's, (Entity, &'static AnimationPlayer)>,
);

/// [`despawn_unloaded`] as a job: after the game's `Update`, before the frame is drawn.
fn sweep(world: &mut World, state: &mut crate::jobs::State, _: core::time::Duration) {
    crate::jobs::with::<Sweeping>(world, state, |(commands, scenes, seen, players)| {
        despawn_unloaded(commands, scenes, seen, players)
    });
}

/// After an unload: despawns every entity that carries the [`AnimationPlayer`] of a
/// scene that is gone (a scene's root, or the entity a scene was spawned under), and
/// its children with it. Returns at once in a frame without an unload.
pub(crate) fn despawn_unloaded(
    mut commands: Commands,
    scenes: Res<Scenes>,
    mut seen: Local<u32>,
    players: Query<(Entity, &AnimationPlayer)>,
) {
    if *seen == scenes.unloads {
        return;
    }
    *seen = scenes.unloads;
    for (entity, player) in &players {
        if !scenes.is_loaded(player.scene) {
            // (A prop inside a level goes with the level's root: not an error.)
            commands.entity(entity).try_despawn();
        }
    }
}

/// Turns every [`Rotate`] object.
pub(crate) fn rotate(time: Res<Time>, mut turning: Query<(&Rotate, &mut Transform)>) {
    for (rotate, mut transform) in &mut turning {
        // A turn about the object's own up axis, built with the fast sine and cosine.
        let half = rotate.speed * time.delta_secs() / 2.0;
        let turn = Quat::from_xyzw(0.0, ps2_rt::float::sin(half), 0.0, ps2_rt::float::cos(half));
        transform.rotation = (transform.rotation * turn).normalize();
    }
}

/// What to collide with in a level: the triangles of its `COL_` collection and of its
/// `ColliderMarker` objects.
///
/// Two questions cover walking around: [`Collision::ground`] (how high is the floor
/// here?) and [`Collision::push_out`] (I am this wide: where can I stand?);
/// [`Character`](crate::Character) asks both for you. [`Collision::ray`] and
/// [`Collision::segment`] say what a line hits first.
pub struct Collision {
    pub(crate) triangles: Vec<[Vec3; 3]>,
    /// The triangles' numbers by square of the ground they are over, for quick lookup.
    pub(crate) cells: Vec<Vec<u16>>,
    /// The corner of the first cell, and how many cells there are across and deep.
    pub(crate) origin: Vec2,
    pub(crate) size: (usize, usize),
    /// Side of a lookup cell in metres: [`CELL`] unless chosen otherwise.
    pub(crate) cell: f32,
    /// For the collision of several levels side by side (the tiles of a large world,
    /// see [`crate::Tiles::collision`]): those levels, asked in place of this one's own
    /// (empty) grid. Behind a pointer that does not say what it points to, so that a game
    /// without tiles has none of that code: only the tiles make one.
    pub(crate) pieces: Option<PiecesBox>,
}

/// A box dropped by a function its maker gave: the code that drops what it holds is
/// linked only into a game that makes one (the tiles' [`Pieces`], the grab points kept
/// after [`Scenes::keep_ledges`]), not into every game that drops what has a place for
/// one ([`Collision`], a scene).
pub(crate) struct Kept<T: ?Sized + 'static> {
    value: core::mem::ManuallyDrop<alloc::boxed::Box<T>>,
    drop: fn(&mut core::mem::ManuallyDrop<alloc::boxed::Box<T>>),
}

/// What takes a level's grab points out of its `COL_` file: see [`Scenes::keep_ledges`].
type KeepLedges = fn(&[u8]) -> Option<Kept<[u8]>>;

/// The tiles' collision behind a [`Kept`] box.
pub(crate) type PiecesBox = Kept<dyn Pieces>;

impl<T: ?Sized + 'static> Kept<T> {
    #[inline]
    pub(crate) fn new(value: alloc::boxed::Box<T>) -> Self {
        Kept {
            value: core::mem::ManuallyDrop::new(value),
            // SAFETY: called once, from `Drop`, and `value` is not used after it.
            drop: |value| unsafe { core::mem::ManuallyDrop::drop(value) },
        }
    }
}

impl<T: ?Sized + 'static> Drop for Kept<T> {
    #[inline]
    fn drop(&mut self) {
        (self.drop)(&mut self.value);
    }
}

impl<T: ?Sized + 'static> core::ops::Deref for Kept<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: ?Sized + 'static> core::ops::DerefMut for Kept<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

/// The collision of several levels, each with its own grid, asked as one: what a
/// [`Collision`] with `pieces` hands every question to. Triangle numbers carry the
/// level's place in their top bits (see [`crate::Tiles`]).
pub(crate) trait Pieces: Send + Sync + 'static {
    fn surface(&self, point: Vec3, step: f32, floor: f32) -> Option<(f32, Vec3)>;
    fn push_out(&self, centre: Vec3, radius: f32, floor: f32) -> Vec3;
    fn cast(&self, from: Vec3, along: Vec3) -> Option<(f32, Vec3)>;
    fn sweep(&self, from: Vec3, to: Vec3, radius: f32, half: f32)
    -> Option<crate::sweep::SweepHit>;
    fn closest(&self, point: Vec3, max_distance: f32) -> Option<crate::sweep::Nearest>;
    fn overlapping(
        &self,
        centre: Vec3,
        radius: f32,
        half: f32,
        each: &mut dyn FnMut(usize) -> bool,
    );
    fn triangle(&self, index: usize) -> Option<[Vec3; 3]>;
    fn len(&self) -> usize;
    /// Every level in it, with the number its triangles' numbers start at.
    fn each(&self, each: &mut dyn FnMut(usize, &Collision));
    fn as_any(&mut self) -> &mut dyn core::any::Any;
}

/// Side of a lookup cell in metres, unless a level asks for another
/// ([`Collision::from_triangles_with_cell`]).
pub(crate) const CELL: f32 = 4.0;

/// A surface counts as floor when it is within 60° of level: the square of the least
/// upward part of a floor's direction of length 1.
pub(crate) const FLOOR: f32 = 0.25;

impl Collision {
    /// Collision made of triangles of your own (corners anticlockwise seen from the
    /// front), for a level built in code. At most 65 535 triangles are kept. Building
    /// allocates: do it when a level starts or changes, not every frame.
    pub fn from_triangles(triangles: Vec<[Vec3; 3]>) -> Collision {
        Collision::from_triangles_with_cell(triangles, CELL)
    }

    /// [`Collision::from_triangles`] with lookup cells of `cell` metres a side instead of
    /// 4 (kept between 0.5 and 32). Cells about the size of the level's triangles make
    /// rays and sweeps look at fewer triangles; [`Collision::suggested_cell`] picks one
    /// the way the asset converter does. A grid still has at most 64 cells a side: for a
    /// level wider than 64 cells the cells are made as large as it takes to cover it
    /// (a level 1536 m across gets cells of 24 m whatever is asked), so every question
    /// still finds its triangles, only more slowly. Cut such a level into tiles.
    pub fn from_triangles_with_cell(triangles: Vec<[Vec3; 3]>, cell: f32) -> Collision {
        let mut collision = Collision::with_empty_cells(triangles, cell);
        collision.fill_cells(0..collision.triangles.len());
        collision
    }

    /// The first part of [`Collision::from_triangles_with_cell`]: the grid, with no triangle
    /// in it yet.
    #[inline(always)]
    fn with_empty_cells(mut triangles: Vec<[Vec3; 3]>, cell: f32) -> Collision {
        // (Also catches a cell that is not a number.)
        let asked = if cell >= 0.5 { cell.min(32.0) } else { CELL };
        triangles.truncate(u16::MAX as usize);
        let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for corner in triangles.iter().flatten() {
            low = low.min(Vec2::new(corner.x, corner.z));
            high = high.max(Vec2::new(corner.x, corner.z));
        }
        if triangles.is_empty() {
            (low, high) = (Vec2::ZERO, Vec2::ZERO);
        }
        // At most 64 cells a side, however large the level is: the cells grow to cover
        // it. (They used to stay as asked, with the far end of the level put in the last
        // cells, but the lookups took a place past the 64th cell for outside the level:
        // a character there fell through the ground.)
        let widest = (high.x - low.x).max(high.y - low.y);
        let cell_size = asked.max(widest / 64.0);
        let cell = |v: f32| ((v / cell_size) as usize).min(63);
        let size = (cell(high.x - low.x) + 1, cell(high.y - low.y) + 1);
        Collision {
            triangles,
            cells: alloc::vec![Vec::new(); size.0 * size.1],
            origin: low,
            size,
            cell: cell_size,
            pieces: None,
        }
    }

    /// Puts the triangles with these numbers in the cells they touch.
    #[inline(always)]
    fn fill_cells(&mut self, numbers: core::ops::Range<usize>) {
        let (low, size, cell_size) = (self.origin, self.size, self.cell);
        let cell = |v: f32| ((v / cell_size) as usize).min(63);
        for number in numbers {
            let triangle = &self.triangles[number];
            let xs = triangle.map(|c| c.x - low.x);
            let zs = triangle.map(|c| c.z - low.y);
            let least = |v: [f32; 3]| v[0].min(v[1]).min(v[2]).max(0.0);
            let most = |v: [f32; 3]| v[0].max(v[1]).max(v[2]).max(0.0);
            for z in cell(least(zs))..=cell(most(zs)).min(size.1 - 1) {
                for x in cell(least(xs))..=cell(most(xs)).min(size.0 - 1) {
                    self.cells[z * size.0 + x].push(number as u16);
                }
            }
        }
    }

    /// The lookup cell the asset converter would choose for these triangles (the rule
    /// in docs/collision.md, "Choosing the cell size"): the middle of their sizes seen
    /// from above, rounded up to half a metre, between 1 and 8 m, and at least the
    /// level's width over 64. For a level built in code; allocates.
    pub fn suggested_cell(triangles: &[[Vec3; 3]]) -> f32 {
        if triangles.is_empty() {
            return CELL;
        }
        let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        let mut sizes: Vec<f32> = triangles
            .iter()
            .map(|t| {
                let (a, b) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
                low = low.min(Vec2::new(a.x, a.z));
                high = high.max(Vec2::new(b.x, b.z));
                (b.x - a.x).max(b.z - a.z)
            })
            .collect();
        let middle = sizes.len() / 2;
        let median = *sizes.select_nth_unstable_by(middle, f32::total_cmp).1;
        let widest = (high.x - low.x).max(high.y - low.y);
        // In half metres, rounded up (the clamp first keeps it a small whole number).
        let halves = (median.max(widest / 64.0) * 2.0).clamp(2.0, 16.0);
        let whole = halves as u32;
        (whole + (whole as f32).lt(&halves) as u32) as f32 / 2.0
    }

    /// The side of this collision's lookup cells, in metres.
    pub fn cell_size(&self) -> f32 {
        self.cell
    }

    /// Number of collision triangles.
    pub fn len(&self) -> usize {
        if let Some(pieces) = &self.pieces {
            return pieces.len();
        }
        self.triangles.len()
    }

    /// True when there are no collision triangles.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The triangles over the ground square that holds (x, z).
    pub(crate) fn near(&self, x: f32, z: f32) -> impl ExactSizeIterator<Item = &[Vec3; 3]> {
        let (cx, cz) = (
            (x - self.origin.x) / self.cell,
            (z - self.origin.y) / self.cell,
        );
        // The cells cover the whole level (they grow for a wide one); a point on its far
        // edge itself, exactly `count` cells out, counts in the last cell.
        let at = |c: f32, count: usize| {
            let c = c as usize;
            if c == count { c - 1 } else { c }
        };
        let (cx, cz) = if cx >= 0.0 && cz >= 0.0 {
            (at(cx, self.size.0), at(cz, self.size.1))
        } else {
            (usize::MAX, usize::MAX)
        };
        let cell = if cx < self.size.0 && cz < self.size.1 {
            &self.cells[cz * self.size.0 + cx][..]
        } else {
            &[]
        };
        cell.iter().map(|&number| &self.triangles[number as usize])
    }

    /// The height of the floor under `point`: the highest walkable surface that is not
    /// above the point by more than `step` (the height of a step one can climb).
    /// `None` over a hole or outside the level.
    pub fn ground(&self, point: Vec3, step: f32) -> Option<f32> {
        self.surface_raw(point, step, FLOOR)
            .map(|(height, _)| height)
    }

    /// Like [`Collision::ground`], with the direction the floor faces there (not of
    /// length 1: the caller scales it if it needs that).
    ///
    /// `floor` is how level a surface must be to count: the square of the least upward
    /// part of its direction ([`FLOOR`] everywhere but for a [`Character`](crate::Character)
    /// with its own steepest slope).
    pub(crate) fn surface_raw(&self, point: Vec3, step: f32, floor: f32) -> Option<(f32, Vec3)> {
        if let Some(pieces) = &self.pieces {
            return pieces.surface(point, step, floor);
        }
        let mut best: Option<(f32, Vec3)> = None;
        let near = self.near(point.x, point.z);
        crate::sweep::count(1, 1, near.len() as u32);
        for [a, b, c] in near {
            // Only surfaces that face up, and enough to stand on (not the underside of a
            // roof or a bridge: a triangle's corners go anticlockwise seen from its front).
            let normal = (*b - *a).cross(*c - *a);
            if normal.y <= 0.0 || normal.y * normal.y < floor * normal.length_squared() {
                continue;
            }
            // Is (x, z) inside the triangle seen from above? Then the three "which side
            // of this edge" values have the same sign.
            let side =
                |p: &Vec3, q: &Vec3| (q.x - p.x) * (point.z - p.z) - (q.z - p.z) * (point.x - p.x);
            let (d0, d1, d2) = (side(a, b), side(b, c), side(c, a));
            let negative = d0 < 0.0 || d1 < 0.0 || d2 < 0.0;
            let positive = d0 > 0.0 || d1 > 0.0 || d2 > 0.0;
            if negative && positive {
                continue;
            }
            // The height of the triangle's plane at (x, z).
            let height = a.y - (normal.x * (point.x - a.x) + normal.z * (point.z - a.z)) / normal.y;
            if height <= point.y + step && best.is_none_or(|(known, _)| height > known) {
                best = Some((height, normal));
            }
        }
        best
    }

    /// The floor under `point`: its height and the direction it faces, length 1.
    pub(crate) fn surface(&self, point: Vec3, step: f32) -> Option<(f32, Vec3)> {
        self.surface_raw(point, step, FLOOR)
            .map(|(height, normal)| {
                let length = ps2_rt::float::sqrt(normal.length_squared());
                (height, normal / length)
            })
    }

    /// Moves a ball of `radius` at `centre` out of any wall it overlaps and returns
    /// where it ends up. Call it with where the player wants to be: sliding along walls
    /// comes for free.
    pub fn push_out(&self, centre: Vec3, radius: f32) -> Vec3 {
        self.push_out_of(centre, radius, FLOOR)
    }

    /// [`Collision::push_out`] with what counts as a wall: every surface less level
    /// than `floor` (see [`Collision::surface_raw`]).
    pub(crate) fn push_out_of(&self, centre: Vec3, radius: f32, floor: f32) -> Vec3 {
        if let Some(pieces) = &self.pieces {
            return pieces.push_out(centre, radius, floor);
        }
        let mut centre = centre;
        // Twice, so that a corner between two walls settles.
        for _ in 0..2 {
            // Every ground square the ball reaches: a wall just across the edge of the
            // ball's own square counts too. (A triangle met twice pushes once.)
            let (xs, zs) = (
                cells(centre.x - self.origin.x, radius, self.size.0, self.cell),
                cells(centre.z - self.origin.y, radius, self.size.1, self.cell),
            );
            crate::sweep::count(1, 0, 0);
            for z in zs {
                for x in xs.clone() {
                    let cell = &self.cells[z * self.size.0 + x];
                    crate::sweep::count(0, 1, cell.len() as u32);
                    for &number in cell {
                        let [a, b, c] = self.triangles[number as usize];
                        // Walls only: floors are handled by `ground`.
                        let normal = (b - a).cross(c - a);
                        if normal.y * normal.y >= floor * normal.length_squared() {
                            continue;
                        }
                        let nearest = closest_point(centre, a, b, c);
                        let away = centre - nearest;
                        let distance_squared = away.length_squared();
                        if distance_squared < radius * radius && distance_squared > 1e-8 {
                            let distance = bevy_math::ops::sqrt(distance_squared);
                            // Push sideways only: walls do not lift or sink the player.
                            let push =
                                Vec3::new(away.x, 0.0, away.z) * ((radius - distance) / distance);
                            centre += push;
                        }
                    }
                }
            }
        }
        centre
    }
}

/// The lookup cells along one axis that `at` ± `radius` reaches, where `at` is measured
/// from the first cell's edge and there are `count` cells of `side` metres. Empty
/// outside the level.
pub(crate) fn cells(at: f32, radius: f32, count: usize, side: f32) -> core::ops::Range<usize> {
    let (low, high) = ((at - radius) / side, (at + radius) / side);
    if high < 0.0 || low >= count as f32 {
        return 0..0;
    }
    low.max(0.0) as usize..(high as usize).min(count - 1) + 1
}

/// The point of triangle `abc` nearest to `p`.
pub(crate) fn closest_point(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let scale = 1.0 / (va + vb + vc);
    a + ab * (vb * scale) + ac * (vc * scale)
}

/// Plays a scene's animations on the entities spawned for it. Lives on the scene's root.
#[derive(Component)]
#[component(on_add = enlist_animate)]
pub struct AnimationPlayer {
    pub(crate) scene: SceneId,
    /// The entity of each object, in file order.
    pub(crate) entities: Vec<Entity>,
    pub(crate) animation: Option<usize>,
    /// Seconds into the animation.
    pub time: f32,
    /// 1 is normal speed, 2 twice as fast, 0 paused, negative backwards.
    pub speed: f32,
    /// Start over at the end (true) or stop on the last pose.
    pub repeat: bool,
    /// An animation has just been started: before its first pose, every object goes
    /// back to how it stands in the file.
    pub(crate) fresh: bool,
    /// What the last frame played, for [`AnimationEvents`](crate::AnimationEvents).
    pub(crate) span: Span,
    /// Who moves and poses this player: [`FREE`] for [`animate`], [`BLEND`] for an
    /// [`AnimationBlend`](crate::AnimationBlend) on the same entity, [`LAYERS`] for
    /// [`AnimationLayers`](crate::AnimationLayers) (which then moves the blend too).
    pub(crate) driven: u8,
}

/// Values of [`AnimationPlayer::driven`].
pub(crate) const FREE: u8 = 0;
pub(crate) const BLEND: u8 = 1;
pub(crate) const LAYERS: u8 = 2;

impl AnimationPlayer {
    /// Starts an animation from its beginning; its number comes from [`Scenes::animation`].
    ///
    /// Objects the new animation does not move return to how they stand in the file.
    /// (Blender leaves out of an export whatever an animation holds still, so an "Idle"
    /// need not say "arms down" for the arms to come down after a "Walk".)
    pub fn play(&mut self, animation: usize) -> &mut Self {
        self.animation = Some(animation);
        self.time = 0.0;
        self.fresh = true;
        self
    }

    /// Stops animating; objects stay as they are.
    pub fn stop(&mut self) {
        self.animation = None;
    }

    /// The animation being played, if any.
    pub fn playing(&self) -> Option<usize> {
        self.animation
    }

    /// The entity spawned for the scene's object number `index` (file order).
    pub fn entity(&self, index: usize) -> Option<Entity> {
        self.entities.get(index).copied()
    }

    /// Another player for the same entities, playing nothing yet. One player plays one
    /// animation; put this on another entity to play a second one at the same time (they
    /// should move different objects, or the later one wins).
    pub fn clone_for_another_animation(&self) -> AnimationPlayer {
        AnimationPlayer {
            scene: self.scene,
            entities: self.entities.clone(),
            animation: None,
            time: 0.0,
            speed: 1.0,
            repeat: true,
            fresh: false,
            span: Span::default(),
            driven: FREE,
        }
    }

    /// The scene these entities were spawned from.
    pub fn scene(&self) -> SceneId {
        self.scene
    }
}

/// The first [`AnimationPlayer`] of a game puts [`animate`] on the plugin's list (see
/// [`crate::jobs`]), ahead of the jobs that move things: a game that spawns no scene
/// has none of that code.
fn enlist_animate(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_first::<AnimationPlayer>(
        &mut world,
        crate::jobs::ANIMATE,
        |world, state, _| {
            crate::jobs::with::<Animating>(world, state, |(time, scenes, players, transforms)| {
                animate(time, scenes, players, transforms)
            });
        },
    );
}

/// What [`animate`] reads and changes.
type Animating<'w, 's> = (
    Res<'w, Time>,
    Res<'w, Scenes>,
    Query<'w, 's, &'static mut AnimationPlayer>,
    Query<'w, 's, &'static mut Transform>,
);

/// The same for [`rotate`], which runs after animations.
fn enlist_rotate(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_first::<Rotate>(&mut world, crate::jobs::ROTATE, |world, state, _| {
        type Turning<'w, 's> = (
            Res<'w, Time>,
            Query<'w, 's, (&'static Rotate, &'static mut Transform)>,
        );
        crate::jobs::with::<Turning>(world, state, |(time, turning)| rotate(time, turning));
    });
}

/// Moves every playing animation forward and poses its objects.
#[optimize(speed)]
pub(crate) fn animate(
    time: Res<Time>,
    scenes: Res<Scenes>,
    mut players: Query<&mut AnimationPlayer>,
    mut transforms: Query<&mut Transform>,
) {
    for mut player in &mut players {
        // (Nothing to play once the scene has been unloaded.)
        let Some(data) = scenes.scenes.get(player.scene.0) else {
            continue;
        };
        if player.driven != FREE {
            continue;
        }
        let Some(clip) = player.animation.and_then(|index| data.clips.get(index)) else {
            continue;
        };
        let moved = time.delta_secs() * player.speed;
        let at = advance(player.time, moved, clip.length, player.repeat);
        player.span = Span {
            from: player.time,
            moved,
            first: player.fresh,
            stamp: player.span.stamp.wrapping_add(1),
        };
        player.time = at;
        if player.fresh {
            player.fresh = false;
            for (object, &entity) in data.objects.iter().zip(&player.entities) {
                if let Ok(mut transform) = transforms.get_mut(entity) {
                    *transform = object.transform;
                }
            }
        }
        clip.pose(at, |object, value| {
            if let Some(mut transform) = player
                .entities
                .get(object)
                .and_then(|&entity| transforms.get_mut(entity).ok())
            {
                value.apply(&mut transform);
            }
        });
    }
}

/// The two keys around time `at` and how far between them it is (0..1). Before the first
/// key or after the last, both are that key.
fn keys_around(times: &[f32], at: f32, step: bool) -> Option<(usize, usize, f32)> {
    let last = times.len().checked_sub(1)?;
    // The first key later than `at`.
    let next = times.partition_point(|&t| t <= at);
    if next == 0 {
        return Some((0, 0, 0.0));
    }
    if next > last {
        return Some((last, last, 0.0));
    }
    let (from, to) = (next - 1, next);
    let span = times[to] - times[from];
    let blend = if step || span <= 0.0 {
        0.0
    } else {
        (at - times[from]) / span
    };
    Some((from, to, blend))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 10 m square floor at height 1 and a wall along its far edge (z = -5).
    fn room() -> Collision {
        let floor =
            |a: [f32; 2], b: [f32; 2], c: [f32; 2]| [a, b, c].map(|p| Vec3::new(p[0], 1.0, p[1]));
        Collision::from_triangles(alloc::vec![
            floor([-5.0, 5.0], [5.0, 5.0], [5.0, -5.0]),
            floor([-5.0, 5.0], [5.0, -5.0], [-5.0, -5.0]),
            [
                Vec3::new(-5.0, 0.0, -5.0),
                Vec3::new(5.0, 0.0, -5.0),
                Vec3::new(5.0, 4.0, -5.0)
            ],
            [
                Vec3::new(-5.0, 0.0, -5.0),
                Vec3::new(5.0, 4.0, -5.0),
                Vec3::new(-5.0, 4.0, -5.0)
            ],
        ])
    }

    #[test]
    fn the_blend_property_names_a_mode() {
        let with = |value: Value| alloc::vec![(String::from("Blend"), value)];
        let text = |mode: &str| Value::Text(String::from(mode));
        assert_eq!(blend_of(&with(text("add"))), Some(Blend::Add));
        assert_eq!(blend_of(&with(text("Subtract"))), Some(Blend::Subtract));
        // Ordinary mixing needs no component, and a number or a misspelling is not a mode.
        assert_eq!(blend_of(&with(text("over"))), None);
        assert_eq!(blend_of(&with(Value::Number(1.0))), None);
        assert_eq!(blend_of(&with(text("glow"))), None);
        assert_eq!(blend_of(&[(String::from("blend"), text("add"))]), None);
        assert_eq!(blend_of(&[]), None);
    }

    #[test]
    fn a_collision_file_names_its_cell() {
        // An empty scene, an empty list of events, and the converter's cell.
        let mut file = alloc::vec::Vec::from(*b"P2SC");
        file.extend(
            [3u16, 0, 0, 0, 0, 0, 0]
                .iter()
                .flat_map(|n| n.to_le_bytes()),
        );
        let plain = file.clone();
        file.extend(0u16.to_le_bytes());
        file.extend(b"CELL");
        file.extend(1.5f32.to_le_bytes());
        file.extend([0u8; 24]);
        assert_eq!(parse(&file).unwrap().cell, Some(1.5));
        assert_eq!(parse(&plain).unwrap().cell, None);
        // Grab points after the cell change nothing here.
        let mut with_ledges = file.clone();
        with_ledges.extend([7u8, 8, 9]);
        with_ledges.extend(3u32.to_le_bytes());
        with_ledges.extend(b"LDGE");
        assert_eq!(parse(&with_ledges).unwrap().cell, Some(1.5));
        // Used only when the game asks.
        let mut scenes = Scenes::default();
        let floor = || alloc::vec![[Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), Vec3::X]];
        assert_eq!(scenes.collision_from(floor(), Some(1.5)).cell_size(), 4.0);
        scenes.use_converter_cells(true);
        assert_eq!(scenes.collision_from(floor(), Some(1.5)).cell_size(), 1.5);
        assert_eq!(scenes.collision_from(floor(), None).cell_size(), 4.0);
    }

    #[test]
    fn the_floor_is_found_and_holes_are_not() {
        let room = room();
        assert_eq!(room.ground(Vec3::new(2.0, 3.0, 1.0), 0.5), Some(1.0));
        // From below the floor (more than a step under it) there is nothing to stand on.
        assert_eq!(room.ground(Vec3::new(2.0, 0.0, 1.0), 0.5), None);
        assert_eq!(room.ground(Vec3::new(20.0, 3.0, 1.0), 0.5), None);
    }

    #[test]
    fn the_floor_says_which_way_it_faces() {
        // A ramp rising one metre over two along x: it faces up and back along x.
        let ramp = Collision::from_triangles(alloc::vec![[
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(2.0, 1.0, 1.0),
        ]]);
        let (height, normal) = ramp.surface(Vec3::new(1.0, 5.0, 0.5), 0.0).unwrap();
        assert!((height - 0.5).abs() < 1e-5);
        assert!((normal.length() - 1.0).abs() < 1e-5);
        assert!(normal.y > 0.8 && normal.x < -0.4 && normal.z.abs() < 1e-5);
        assert_eq!(ramp.ground(Vec3::new(1.0, 5.0, 0.5), 0.0), Some(height));
    }

    #[test]
    fn a_wall_pushes_a_ball_back() {
        let room = room();
        // Half a metre wide ball, 0.2 m from the wall: pushed back to 0.5 m from it.
        let moved = room.push_out(Vec3::new(1.0, 2.0, -4.8), 0.5);
        assert!(
            (moved.z + 4.5).abs() < 0.001 && (moved.x - 1.0).abs() < 0.001,
            "{moved:?}"
        );
        // Far from the wall nothing happens.
        let free = Vec3::new(1.0, 2.0, 0.0);
        assert_eq!(room.push_out(free, 0.5), free);
    }

    /// A scene of objects with these names, parents, places along x and properties.
    #[allow(clippy::type_complexity)]
    fn scene_of(objects: &[(&str, Option<usize>, f32, &[(&str, Value)])]) -> SceneData {
        let objects: Vec<Object> = objects
            .iter()
            .map(|&(name, parent, x, properties)| Object {
                name: String::from(name),
                parent,
                meshes: 0..0,
                kind: 0,
                transform: Transform::from_xyz(x, 0.0, 0.0),
                extra: [0.0; 4],
                properties: properties
                    .iter()
                    .map(|(name, value)| (String::from(*name), value.clone()))
                    .collect(),
                armature: None,
                bounds: None,
            })
            .collect();
        let mut by_name: Vec<u16> = (0..objects.len() as u16).collect();
        by_name.sort_unstable_by(|&a, &b| name_order(&objects, a, b));
        SceneData {
            materials: Vec::new(),
            meshes: Vec::new(),
            objects,
            clips: Vec::new(),
            armatures: Vec::new(),
            collision: None,
            props: Vec::new(),
            by_name,
            ledges: None,
        }
    }

    #[test]
    fn a_switch_is_off_for_nothing_zero_and_the_words_for_off() {
        let text = |text: &str| Value::Text(String::from(text));
        for off in ["", "0", "off", "Off", "OFF", " no ", "false", "False"] {
            assert!(!text(off).is_on(), "{off:?}");
        }
        assert!(!Value::Number(0.0).is_on());
        for on in ["on", "yes", "true", "1", "sphere", "north gate", "offside"] {
            assert!(text(on).is_on(), "{on:?}");
        }
        assert!(Value::Number(1.0).is_on() && Value::Number(-0.5).is_on());
        // The engine's own switches are read that way.
        let mut scenes = Scenes::default();
        let yard = SceneId(scenes.scenes.push(scene_of(&[
            ("A", None, 0.0, &[("SpawnPoint", text("off"))]),
            ("B", None, 1.0, &[("SpawnPoint", Value::Number(0.0))]),
            ("C", None, 2.0, &[("SpawnPoint", Value::Number(1.0))]),
            ("D", None, 3.0, &[("SpawnPoint", text("north gate"))]),
            ("E", None, 4.0, &[("ColliderMarker", text("no"))]),
            ("F", None, 5.0, &[("ColliderMarker", text("yes"))]),
            ("G", None, 6.0, &[("Trigger", text("false"))]),
            ("H", None, 7.0, &[("Trigger", text("sphere"))]),
            ("I", None, 8.0, &[("Trigger", Value::Number(0.0))]),
        ])));
        let names: Vec<&str> = scenes.spawn_points(yard).map(|(name, _)| name).collect();
        assert_eq!(names, ["C", "north gate"]);
        let objects = scenes.objects_of(yard);
        let unseen: Vec<&str> = objects
            .iter()
            .filter(|object| is_unseen(object))
            .map(|object| object.name.as_str())
            .collect();
        assert_eq!(unseen, ["F", "H"]);
        // And a game's own, by name.
        let properties = Properties(objects[0].properties.clone());
        assert!(properties.has("SpawnPoint") && !properties.on("SpawnPoint"));
        assert!(Properties(objects[3].properties.clone()).on("SpawnPoint"));
        assert!(!properties.on("Trigger"));
    }

    fn yard() -> (Scenes, SceneId) {
        let text = |text: &str| Value::Text(String::from(text));
        let mut scenes = Scenes::default();
        let yard = SceneId(scenes.scenes.push(scene_of(&[
            ("Gate", None, 10.0, &[("SpawnPoint", text("north gate"))]),
            ("Crate.001", None, 2.0, &[]),
            ("Wagon", None, 5.0, &[]),
            ("Crate", Some(2), 1.0, &[]),
            ("Start", None, -3.0, &[("SpawnPoint", Value::Number(1.0))]),
            ("Crater", None, 7.0, &[]),
            ("Bat", None, 0.0, &[]),
        ])));
        (scenes, yard)
    }

    #[test]
    fn an_object_is_found_by_its_name() {
        let (scenes, yard) = yard();
        assert_eq!(scenes.object_named(yard, "Wagon"), Some(2));
        assert_eq!(scenes.object_named(yard, "Crate"), Some(3));
        assert_eq!(scenes.object_named(yard, "crate"), None);
        assert_eq!(scenes.object_named(yard, "Crat"), None);
        // A marker's place is its own after its parents': the crate rides the wagon.
        let place = |name: &str| scenes.marker(yard, name).map(|at| at.translation.x);
        assert_eq!(place("Crate"), Some(6.0));
        assert_eq!(place("Crate.001"), Some(2.0));
        assert_eq!(place("Nothing"), None);
    }

    #[test]
    fn markers_are_the_names_that_start_alike_in_order() {
        let (scenes, yard) = yard();
        let names = |prefix: &'static str| -> Vec<&str> {
            scenes.markers(yard, prefix).map(|(name, _)| name).collect()
        };
        assert_eq!(names("Crate"), ["Crate", "Crate.001", "Crater"]);
        assert_eq!(names("Crate."), ["Crate.001"]);
        assert_eq!(names("Z"), [] as [&str; 0]);
        assert_eq!(names("").len(), 7);
        let places: Vec<f32> = scenes
            .markers(yard, "Crate")
            .map(|(_, at)| at.translation.x)
            .collect();
        assert_eq!(places, [6.0, 2.0, 7.0]);
    }

    #[test]
    fn spawn_points_have_names() {
        let (scenes, yard) = yard();
        let names: Vec<&str> = scenes.spawn_points(yard).map(|(name, _)| name).collect();
        // The property's text if it has one, otherwise the object's name.
        assert_eq!(names, ["north gate", "Start"]);
        let place = |name: &str| scenes.spawn_point(yard, name).map(|at| at.translation.x);
        assert_eq!(place("north gate"), Some(10.0));
        assert_eq!(place("Start"), Some(-3.0));
        assert_eq!(place("Gate"), None);
    }

    #[test]
    fn an_unloaded_scene_answers_nothing() {
        let (mut scenes, yard) = yard();
        scenes
            .by_path
            .push((String::from("levels/LVL_Yard.scn"), yard));
        // What `Scenes::unload_since` does to the scenes themselves.
        let mark = scenes.scenes.mark();
        let later = SceneId(scenes.scenes.push(scene_of(&[("Bat", None, 0.0, &[])])));
        assert!(scenes.is_loaded(later) && scenes.len() == 2);
        scenes.scenes.unload_since(mark);
        assert!(scenes.is_loaded(yard) && !scenes.is_loaded(later));
        assert_eq!(scenes.object_named(later, "Bat"), None);
        assert_eq!(scenes.object_count(later), 0);
        assert_eq!(scenes.objects(later).count(), 0);
        assert_eq!(scenes.markers(later, "").count(), 0);
        assert_eq!(scenes.spawn_points(later).count(), 0);
        assert_eq!(scenes.animation(later, "Idle"), None);
        assert_eq!(scenes.animation_length(later, 0), 0.0);
        assert!(scenes.collision(later).is_none() && scenes.marker(later, "Bat").is_none());
        // A scene loaded in its place is another scene.
        let next = SceneId(scenes.scenes.push(scene_of(&[("Owl", None, 0.0, &[])])));
        assert_ne!(next, later);
        assert_eq!(scenes.object_named(next, "Owl"), Some(0));
        assert_eq!(scenes.object_named(later, "Owl"), None);
    }

    #[test]
    fn the_parts_of_a_level_are_counted_before_they_are_loaded() {
        // Three meshes of 1500, 1000 and 10 triangles go over in two batches: a batch
        // ends once it holds 2048, so the first two make one and the third the next.
        let mesh = |triangles: usize| RawMesh {
            material: 0,
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
            weights: Vec::new(),
            triangles: alloc::vec![[0; 3]; triangles],
        };
        let mut job = Job::new(None, Some(String::from("Yard")));
        let parts = job.accept(Parsed {
            textures: alloc::vec![
                (String::from("a.qoi"), false),
                (String::from("b.qoi"), true)
            ],
            materials: Vec::new(),
            meshes: alloc::vec![mesh(1500), mesh(1000), mesh(10)],
            objects: Vec::new(),
            clips: Vec::new(),
            armatures: Vec::new(),
            cell: None,
        });
        // Two textures, two batches, putting it together, and the level's collision.
        assert_eq!(parts, 6);
        assert!(job.stage == Stage::Textures && job.raw.len() == 3);
    }

    /// A scene file with one object and one animation of one key, as `tools/gltf2scene.py`
    /// writes it.
    fn small_file() -> Vec<u8> {
        let mut file = Vec::new();
        file.extend(b"P2SC");
        // Version; no textures, materials or meshes; one object, one animation; no armatures.
        for count in [3u16, 0, 0, 0, 1, 1, 0] {
            file.extend(count.to_le_bytes());
        }
        // The object: "Hip", no parent, no meshes, an empty, no armature.
        file.extend(b"\x03Hip");
        file.extend((-1i16).to_le_bytes());
        file.extend([0u8; 4]);
        file.extend([0u8, 0]);
        for value in [0.0f32, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0] {
            file.extend(value.to_le_bytes());
        }
        file.extend([0u8; 16]);
        file.push(0);
        // The animation: "Walk", one second, one channel: the object's position, one key.
        file.extend(b"\x04Walk");
        file.extend(1.0f32.to_le_bytes());
        file.extend(1u16.to_le_bytes());
        file.extend(0u16.to_le_bytes());
        file.extend([0u8, 0]);
        file.extend(1u16.to_le_bytes());
        for value in [0.0f32, 1.0, 2.0, 3.0] {
            file.extend(value.to_le_bytes());
        }
        file
    }

    #[test]
    fn a_file_may_end_with_animation_events() {
        // Without any, the file ends after the armatures, as it always did.
        let parsed = parse(&small_file()).ok().unwrap();
        assert!(parsed.clips.len() == 1 && parsed.clips[0].events.is_empty());
        // Two events, written out of order: they are kept in the order of their times.
        let mut file = small_file();
        file.extend(2u16.to_le_bytes());
        for (time, name) in [(0.75f32, &b"\x04Step"[..]), (0.25, &b"\x03Hit"[..])] {
            file.extend(0u16.to_le_bytes());
            file.extend(time.to_le_bytes());
            file.extend(name);
        }
        let parsed = parse(&file).ok().unwrap();
        let events: Vec<(f32, &str)> = parsed.clips[0]
            .events
            .iter()
            .map(|(time, name)| (*time, name.as_str()))
            .collect();
        assert_eq!(events, [(0.25, "Hit"), (0.75, "Step")]);
        // An event of an animation that is not there, or a file cut short: an error.
        let mut wrong = small_file();
        wrong.extend(1u16.to_le_bytes());
        wrong.extend(5u16.to_le_bytes());
        wrong.extend(0.5f32.to_le_bytes());
        wrong.extend(b"\x03Hit");
        assert!(matches!(parse(&wrong), Err(SceneError::Format)));
        file.truncate(file.len() - 2);
        assert!(matches!(parse(&file), Err(SceneError::Format)));
    }

    #[test]
    fn the_time_wraps_round_or_stops_at_the_ends() {
        assert_eq!(advance(0.5, 0.25, 2.0, true), 0.75);
        assert_eq!(advance(1.75, 0.5, 2.0, true), 0.25);
        assert_eq!(advance(0.25, -0.5, 2.0, true), 1.75);
        assert_eq!(advance(1.75, 0.5, 2.0, false), 2.0);
        assert_eq!(advance(0.25, -0.5, 2.0, false), 0.0);
    }

    #[test]
    fn keys_are_found_and_blended() {
        let times = [0.0, 1.0, 3.0];
        assert_eq!(keys_around(&times, -1.0, false), Some((0, 0, 0.0)));
        assert_eq!(keys_around(&times, 0.5, false), Some((0, 1, 0.5)));
        assert_eq!(keys_around(&times, 2.0, false), Some((1, 2, 0.5)));
        assert_eq!(keys_around(&times, 2.0, true), Some((1, 2, 0.0)));
        assert_eq!(keys_around(&times, 9.0, false), Some((2, 2, 0.0)));
        assert_eq!(keys_around(&[], 0.0, false), None);
    }
    #[test]
    fn a_level_wider_than_the_grid_is_covered_to_its_far_end() {
        // 1536 m across in squares of 8 m asked: 192 cells, three times what the grid
        // holds. The floor is found at the far corner and in the middle alike.
        let mut triangles = Vec::new();
        let step = 48.0;
        for z in 0..32 {
            for x in 0..32 {
                let (x0, z0) = (x as f32 * step, z as f32 * step);
                let (x1, z1) = (x0 + step, z0 + step);
                let y = 2.0;
                triangles.push([
                    Vec3::new(x0, y, z0),
                    Vec3::new(x0, y, z1),
                    Vec3::new(x1, y, z0),
                ]);
                triangles.push([
                    Vec3::new(x1, y, z0),
                    Vec3::new(x0, y, z1),
                    Vec3::new(x1, y, z1),
                ]);
            }
        }
        let level = Collision::from_triangles_with_cell(triangles, 8.0);
        assert_eq!(level.cell_size(), 24.0);
        for (x, z) in [
            (1.0, 1.0),
            (700.0, 900.0),
            (1535.0, 1535.0),
            (1535.0, 3.0),
            (520.0, 520.0),
        ] {
            assert_eq!(
                level.ground(Vec3::new(x, 5.0, z), 0.5),
                Some(2.0),
                "at {x}, {z}"
            );
            let hit = level.ray(Vec3::new(x, 10.0, z), Vec3::NEG_Y, 20.0);
            assert!(hit.is_some(), "a ray down at {x}, {z}");
        }
        // And outside it there is still nothing.
        assert_eq!(level.ground(Vec3::new(1600.0, 5.0, 10.0), 0.5), None);
    }
}
