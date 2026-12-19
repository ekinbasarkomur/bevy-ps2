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
//! A custom property on an object in Blender arrives with it. Six are understood here
//! and become components (a property's value is its one parameter):
//!
//! | Property | Value | Component |
//! |---|---|---|
//! | `SpawnPoint` | anything | [`SpawnPoint`]: where the player starts |
//! | `Rotate` | speed, radians a second | [`Rotate`]: turns about its own up axis |
//! | `ColliderMarker` | anything | [`ColliderMarker`]: a surface to collide with, not drawn |
//! | `PropSpawn` | a prop's name | [`PropSpawn`]: `PROP_<name>` appears there |
//! | `Trigger` | anything, or `"sphere"` | a [`Collider`] that is a trigger, the size of the object; not drawn |
//! | `Blend` | `"add"` or `"subtract"` | [`Blend`] on the object's meshes: added to, or taken away from, what is behind them |
//!
//! Every property, these and any others, is also kept in a [`Properties`] component for
//! the game's own systems to read.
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
//! ```
use crate::Color;
use crate::collide::{Collider, Shape};
use crate::render::{Blend, Display, ImageError, TextureId};
use crate::render3d::{AlphaMode, Camera3d, Light, Mesh, Mesh3d, MeshId, Meshes, Sun};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneId(usize);

struct Material {
    color: Color,
    opacity: u8,
    texture: Option<(TextureId, bool)>,
    unlit: bool,
    double_sided: bool,
    alpha_mode: AlphaMode,
}

struct Object {
    name: String,
    parent: Option<usize>,
    meshes: core::ops::Range<usize>,
    kind: u8,
    transform: Transform,
    extra: [f32; 4],
    properties: Vec<(String, Value)>,
    /// The armature that bends this object's mesh, if one does.
    armature: Option<usize>,
    /// For an object with a `Trigger` property and a mesh: the middle and half the size
    /// of the box around the mesh, in the object's own space.
    bounds: Option<(Vec3, Vec3)>,
}

/// The value of a custom property.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f32),
    Text(String),
}

/// An object's custom properties from Blender, by name.
#[derive(Component, Clone, Debug, Default)]
pub struct Properties(pub Vec<(String, Value)>);

impl Properties {
    fn find(&self, name: &str) -> Option<&Value> {
        self.0.iter().find(|(n, _)| n == name).map(|(_, v)| v)
    }

    /// Whether the object has a property by that name.
    pub fn has(&self, name: &str) -> bool {
        self.find(name).is_some()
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

/// Where the player starts (custom property `SpawnPoint`).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct SpawnPoint;

/// Turns the object about its own up axis (custom property `Rotate`).
#[derive(Component, Clone, Copy, Debug)]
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

struct Clip {
    name: String,
    length: f32,
    channels: Vec<Channel>,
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
}

/// Every scene loaded so far.
#[derive(Resource, Default)]
pub struct Scenes {
    scenes: Vec<SceneData>,
    /// Scenes loaded by file path, so that a prop used many times is loaded once.
    by_path: Vec<(String, SceneId)>,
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

    let mut meshes = Vec::with_capacity(mesh_count);
    for _ in 0..mesh_count {
        let material = r.u16()? as usize;
        let (corners, triangle_count) = (r.u16()? as usize, r.u16()? as usize);
        let has = r.u8()?;
        r.u8()?;
        r.f32()?; // radius: worked out again from the positions
        if material >= materials.len() {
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
        meshes.push(mesh);
    }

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
    Ok(Parsed {
        textures,
        materials,
        meshes,
        objects,
        clips,
        armatures,
    })
}

impl Parsed {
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
    object
        .properties
        .iter()
        .any(|(name, _)| name == "ColliderMarker")
}

fn is_trigger(object: &Object) -> bool {
    object.properties.iter().any(|(name, _)| name == "Trigger")
}

/// Whether an object's meshes are left out of the picture: collision surfaces and
/// trigger volumes are.
fn is_unseen(object: &Object) -> bool {
    is_collider(object) || is_trigger(object)
}

impl Scenes {
    /// Loads a scene file with its textures and meshes. `path` is the file's place in
    /// the game's `assets/` folder (`props/PROP_Barrel.scn`); see `ps2_rt::fs::asset`.
    /// A file loaded before is not loaded again: the same scene is returned.
    pub fn load(
        &mut self,
        path: &str,
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<SceneId, SceneError> {
        if let Some((_, scene)) = self.by_path.iter().find(|(known, _)| known == path) {
            return Ok(*scene);
        }
        let file = ps2_rt::fs::asset(path).map_err(SceneError::File)?;
        let scene = self.load_bytes(&file, display, meshes)?;
        self.by_path.push((String::from(path), scene));
        Ok(scene)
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
        let scene = self.load(&format!("levels/LVL_{name}.scn"), display, meshes)?;
        if self.scenes[scene.0].collision.is_none() {
            let mut triangles = Vec::new();
            // The collision collection is optional: a level without one has no walls.
            if let Ok(file) = ps2_rt::fs::asset(&format!("collision/COL_{name}.scn")) {
                parse(&file)?.triangles(|_| true, &mut triangles);
            }
            let file =
                ps2_rt::fs::asset(&format!("levels/LVL_{name}.scn")).map_err(SceneError::File)?;
            parse(&file)?.triangles(is_collider, &mut triangles);
            self.scenes[scene.0].collision = Some(Collision::from_triangles(triangles));
        }
        Ok(scene)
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
        let mut parsed = parse(file)?;
        // A trigger with a mesh is as large as the box around that mesh.
        for object in &mut parsed.objects {
            if !is_trigger(object) {
                continue;
            }
            let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for corner in parsed.meshes[object.meshes.clone()]
                .iter()
                .flat_map(|mesh| &mesh.positions)
            {
                (low, high) = (low.min(*corner), high.max(*corner));
            }
            if low.x <= high.x {
                object.bounds = Some(((low + high) * 0.5, (high - low) * 0.5));
            }
        }
        let mut textures = Vec::with_capacity(parsed.textures.len());
        for (path, repeat) in &parsed.textures {
            let texture = display
                .load_image_asset(path)
                .map_err(SceneError::Texture)?;
            textures.push((texture, *repeat));
        }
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
        // Meshes of collision-only objects and of triggers are never drawn: they are not
        // handed over.
        let mut drawn = alloc::vec![false; parsed.meshes.len()];
        for object in parsed.objects.iter().filter(|object| !is_unseen(object)) {
            drawn[object.meshes.clone()].fill(true);
        }
        let mut scene_meshes = Vec::with_capacity(parsed.meshes.len());
        for (raw, drawn) in parsed.meshes.into_iter().zip(drawn) {
            let has_normals = !raw.normals.is_empty();
            let mut mesh = if drawn {
                Mesh::new(raw.positions, raw.triangles)
            } else {
                Mesh::new(Vec::new(), Vec::new())
            };
            if drawn && has_normals {
                mesh = mesh.with_normals(raw.normals);
            }
            if drawn && !raw.uvs.is_empty() {
                mesh = mesh.with_uvs(raw.uvs);
            }
            if drawn && !raw.colors.is_empty() {
                mesh = mesh.with_corner_colors(raw.colors);
            }
            if drawn && !raw.weights.is_empty() {
                mesh = mesh.with_bone_weights(raw.weights);
            }
            scene_meshes.push((meshes.add(mesh), raw.material, has_normals));
        }
        // The props this scene's objects ask for.
        let mut props = Vec::new();
        for (index, object) in parsed.objects.iter().enumerate() {
            for (name, value) in &object.properties {
                if let ("PropSpawn", Value::Text(prop)) = (name.as_str(), value) {
                    let scene = self.load(&format!("props/PROP_{prop}.scn"), display, meshes)?;
                    props.push((index, scene));
                }
            }
        }
        self.scenes.push(SceneData {
            materials,
            meshes: scene_meshes,
            objects: parsed.objects,
            clips: parsed.clips,
            armatures: parsed.armatures,
            collision: None,
            props,
        });
        Ok(SceneId(self.scenes.len() - 1))
    }

    /// What to collide with in a level loaded by [`Scenes::load_level`].
    pub fn collision(&self, level: SceneId) -> Option<&Collision> {
        self.scenes[level.0].collision.as_ref()
    }

    /// The floor under `point` in any loaded level: its height and the direction it
    /// faces. The highest one, if levels overlap. (For [`BlobShadow`](crate::BlobShadow).)
    pub(crate) fn surface_under(&self, point: Vec3, step: f32) -> Option<(f32, Vec3)> {
        self.scenes
            .iter()
            .filter_map(|scene| scene.collision.as_ref()?.surface(point, step))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Number of objects in a scene.
    pub fn object_count(&self, scene: SceneId) -> usize {
        self.scenes[scene.0].objects.len()
    }

    /// A scene's objects as they are in the file: name, transform (relative to its
    /// parent) and custom properties. For reading what a level says before, or
    /// without, spawning it: a path's waypoints, say.
    pub fn objects(&self, scene: SceneId) -> impl Iterator<Item = (&str, &Transform, Properties)> {
        self.scenes[scene.0].objects.iter().map(|object| {
            (
                object.name.as_str(),
                &object.transform,
                Properties(object.properties.clone()),
            )
        })
    }

    /// The names of a scene's animations, in file order.
    pub fn animations(&self, scene: SceneId) -> impl Iterator<Item = &str> {
        self.scenes[scene.0]
            .clips
            .iter()
            .map(|clip| clip.name.as_str())
    }

    /// The number of the animation called `name`, for [`AnimationPlayer::play`].
    pub fn animation(&self, scene: SceneId, name: &str) -> Option<usize> {
        self.scenes[scene.0]
            .clips
            .iter()
            .position(|c| c.name == name)
    }

    /// Length of an animation in seconds.
    pub fn animation_length(&self, scene: SceneId, animation: usize) -> f32 {
        self.scenes[scene.0].clips[animation].length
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
        let data = &self.scenes[scene.0];
        let mut entities: Vec<Entity> = Vec::with_capacity(data.objects.len());
        let (mut has_camera, mut has_sun) = (false, false);
        // Mesh parts that follow an armature: the entity and the armature's number.
        let mut bent: Vec<(Entity, usize)> = Vec::new();
        for object in &data.objects {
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
            for (n, &(mesh, material, has_normals)) in parts.iter().enumerate() {
                let material = &data.materials[material];
                let mut part = Mesh3d::new(mesh, material.color);
                part.texture = material.texture.map(|(texture, _)| texture);
                part.repeat = material.texture.is_none_or(|(_, repeat)| repeat);
                // Exported normals already say which edges are hard and which are round.
                part.smooth = has_normals;
                part.alpha_mode = material.alpha_mode;
                part.opacity = material.opacity;
                part.double_sided = material.double_sided;
                part.unlit = material.unlit;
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
                if properties.has("SpawnPoint") {
                    entity.insert(SpawnPoint);
                }
                if let Some(speed) = properties.number("Rotate") {
                    entity.insert(Rotate { speed });
                }
                if collider {
                    entity.insert(ColliderMarker);
                }
                if properties.has("Trigger") {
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
        for &(object, prop) in &data.props {
            self.spawn_under(prop, entities[object], commands);
        }
        commands.entity(root).insert(AnimationPlayer {
            scene,
            entities,
            animation: None,
            time: 0.0,
            speed: 1.0,
            repeat: true,
            fresh: false,
        });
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
}

/// Side of a lookup cell in metres.
pub(crate) const CELL: f32 = 4.0;

/// A surface counts as floor when it is within 60° of level: the square of the least
/// upward part of a floor's direction of length 1.
pub(crate) const FLOOR: f32 = 0.25;

impl Collision {
    /// Collision made of triangles of your own (corners anticlockwise seen from the
    /// front), for a level built in code. At most 65 535 triangles are kept. Building
    /// allocates: do it when a level starts or changes, not every frame.
    pub fn from_triangles(mut triangles: Vec<[Vec3; 3]>) -> Collision {
        triangles.truncate(u16::MAX as usize);
        let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for corner in triangles.iter().flatten() {
            low = low.min(Vec2::new(corner.x, corner.z));
            high = high.max(Vec2::new(corner.x, corner.z));
        }
        if triangles.is_empty() {
            (low, high) = (Vec2::ZERO, Vec2::ZERO);
        }
        // At most 64 cells a side, however large the level is.
        let cell = |v: f32| ((v / CELL) as usize).min(63);
        let size = (cell(high.x - low.x) + 1, cell(high.y - low.y) + 1);
        let mut cells = alloc::vec![Vec::new(); size.0 * size.1];
        for (number, triangle) in triangles.iter().enumerate() {
            let xs = triangle.map(|c| c.x - low.x);
            let zs = triangle.map(|c| c.z - low.y);
            let least = |v: [f32; 3]| v[0].min(v[1]).min(v[2]).max(0.0);
            let most = |v: [f32; 3]| v[0].max(v[1]).max(v[2]).max(0.0);
            for z in cell(least(zs))..=cell(most(zs)).min(size.1 - 1) {
                for x in cell(least(xs))..=cell(most(xs)).min(size.0 - 1) {
                    cells[z * size.0 + x].push(number as u16);
                }
            }
        }
        Collision {
            triangles,
            cells,
            origin: low,
            size,
        }
    }

    /// Number of collision triangles.
    pub fn len(&self) -> usize {
        self.triangles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    /// The triangles over the ground square that holds (x, z).
    pub(crate) fn near(&self, x: f32, z: f32) -> impl Iterator<Item = &[Vec3; 3]> {
        let (cx, cz) = ((x - self.origin.x) / CELL, (z - self.origin.y) / CELL);
        let inside =
            cx >= 0.0 && cz >= 0.0 && (cx as usize) < self.size.0 && (cz as usize) < self.size.1;
        let cell = if inside {
            &self.cells[cz as usize * self.size.0 + cx as usize][..]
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
        let mut best: Option<(f32, Vec3)> = None;
        for [a, b, c] in self.near(point.x, point.z) {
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
        let mut centre = centre;
        // Twice, so that a corner between two walls settles.
        for _ in 0..2 {
            // Every ground square the ball reaches: a wall just across the edge of the
            // ball's own square counts too. (A triangle met twice pushes once.)
            let (xs, zs) = (
                cells(centre.x - self.origin.x, radius, self.size.0),
                cells(centre.z - self.origin.y, radius, self.size.1),
            );
            for z in zs {
                for x in xs.clone() {
                    for &number in &self.cells[z * self.size.0 + x] {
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
/// from the first cell's edge and there are `count` cells. Empty outside the level.
fn cells(at: f32, radius: f32, count: usize) -> core::ops::Range<usize> {
    let (low, high) = ((at - radius) / CELL, (at + radius) / CELL);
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
pub struct AnimationPlayer {
    scene: SceneId,
    /// The entity of each object, in file order.
    entities: Vec<Entity>,
    animation: Option<usize>,
    /// Seconds into the animation.
    pub time: f32,
    /// 1 is normal speed, 2 twice as fast, 0 paused, negative backwards.
    pub speed: f32,
    /// Start over at the end (true) or stop on the last pose.
    pub repeat: bool,
    /// An animation has just been started: before its first pose, every object goes
    /// back to how it stands in the file.
    fresh: bool,
}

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
        }
    }

    /// The scene these entities were spawned from.
    pub fn scene(&self) -> SceneId {
        self.scene
    }
}

/// Moves every playing animation forward and poses its objects.
pub(crate) fn animate(
    time: Res<Time>,
    scenes: Res<Scenes>,
    mut players: Query<&mut AnimationPlayer>,
    mut transforms: Query<&mut Transform>,
) {
    for mut player in &mut players {
        let Some(clip) = player
            .animation
            .and_then(|index| scenes.scenes[player.scene.0].clips.get(index))
        else {
            continue;
        };
        let mut at = player.time + time.delta_secs() * player.speed;
        if clip.length > 0.0 && (at > clip.length || at < 0.0) {
            at = if player.repeat {
                // Wrap around without a division-heavy modulo: animations rarely skip laps.
                let mut wrapped = at;
                while wrapped > clip.length {
                    wrapped -= clip.length;
                }
                while wrapped < 0.0 {
                    wrapped += clip.length;
                }
                wrapped
            } else {
                at.clamp(0.0, clip.length)
            };
        }
        player.time = at;
        if player.fresh {
            player.fresh = false;
            let objects = &scenes.scenes[player.scene.0].objects;
            for (object, &entity) in objects.iter().zip(&player.entities) {
                if let Ok(mut transform) = transforms.get_mut(entity) {
                    *transform = object.transform;
                }
            }
        }
        for channel in &clip.channels {
            let Some(mut transform) = player
                .entities
                .get(channel.object)
                .and_then(|&entity| transforms.get_mut(entity).ok())
            else {
                continue;
            };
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
                    transform.rotation = (a + (b - a) * blend).normalize();
                }
                what => {
                    let key = |k: usize| Vec3::new(v[k * 3], v[k * 3 + 1], v[k * 3 + 2]);
                    let value = key(from) + (key(to) - key(from)) * blend;
                    if what == Property::Position {
                        transform.translation = value;
                    } else {
                        transform.scale = value;
                    }
                }
            }
        }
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
}
