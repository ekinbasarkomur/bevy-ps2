//! Scenes made in a 3D program such as Blender: objects, meshes, materials, textures,
//! a camera, a sun, and animations.
//!
//! The route from Blender to the console:
//! 1. In Blender, File > Export > glTF 2.0 (`.glb`). Put the file in the game's `assets/`.
//! 2. `./x` runs `tools/gltf2scene.py`, which turns it into a `.scn` file plus one `.qoi`
//!    picture per texture, small enough for a PS2 and quick to read (no text parsing on
//!    the console).
//! 3. The game loads and spawns it:
//!
//! ```ignore
//! fn setup(mut commands: Commands, mut scenes: ResMut<Scenes>,
//!          mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
//!     let level = scenes.load("level.scn", &mut display, &mut meshes).unwrap();
//!     scenes.spawn(level, &mut commands);
//! }
//! ```
//!
//! Spawning makes one entity per object, with Blender's names ([`Name`]), parents and
//! transforms; objects with a mesh get a [`Mesh3d`], a camera object gets a [`Camera3d`],
//! and a sun sets the [`Light`]. The root entity carries an [`AnimationPlayer`] that plays
//! the scene's animations on those entities.
//!
//! # File format (`.scn`, version 1)
//!
//! Little-endian, no padding. Text is one length byte followed by UTF-8.
//!
//! ```text
//! "P2SC", u16 version, u16 textures, materials, meshes, objects, animations
//! texture:   text file name, u8 repeat
//! material:  u8 r, g, b, a; i16 texture (-1 none); u8 flags; u8 alpha cutoff
//!            flags: 1 unlit, 2 double-sided, bits 2-3 alpha mode (0 opaque, 1 cut-out, 2 blend)
//! mesh:      u16 material, u16 corners, u16 triangles, u8 has (1 normals, 2 uvs, 4 colours),
//!            u8 0, f32 radius; then corners x 3 f32 positions, [3 f32 normals], [2 f32 uvs],
//!            [4 u8 colours]; then triangles x 3 u16
//! object:    text name; i16 parent (-1 none, always an earlier object); u16 first mesh,
//!            u16 mesh count; u8 kind (0 empty, 1 mesh, 2 camera, 3 sun, 4 point light), u8 0;
//!            3 f32 position, 4 f32 rotation (x, y, z, w), 3 f32 scale, 4 f32 extra
//!            (camera: vertical field of view in radians, near, far; light: r, g, b, strength)
//! animation: text name; f32 length in seconds; u16 channels; each channel: u16 object,
//!            u8 what (0 position, 1 rotation, 2 scale), u8 step (1 = jump, 0 = glide),
//!            u16 keys, keys x f32 times, keys x (3 or 4) f32 values
//! ```
use crate::Color;
use crate::render::{Display, ImageError, TextureId};
use crate::render3d::{AlphaMode, Camera3d, Light, Mesh, Mesh3d, MeshId, Meshes};
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::name::Name;
use bevy_ecs::prelude::*;
use bevy_math::{Quat, Vec2, Vec3};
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
}

/// Every scene loaded so far.
#[derive(Resource, Default)]
pub struct Scenes(Vec<SceneData>);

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

impl Scenes {
    /// Loads a scene file (see the module documentation) with its textures and meshes.
    /// `name` is looked up like any asset: see `ps2_rt::fs::asset`.
    pub fn load(
        &mut self,
        name: &str,
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<SceneId, SceneError> {
        let file = ps2_rt::fs::asset(name).map_err(SceneError::File)?;
        self.load_bytes(&file, display, meshes)
    }

    /// Like [`Scenes::load`], from the contents of a scene file already in memory (for
    /// example built into the program with `include_bytes!`). Textures are still read as assets.
    pub fn load_bytes(
        &mut self,
        file: &[u8],
        display: &mut Display,
        meshes: &mut Meshes,
    ) -> Result<SceneId, SceneError> {
        let mut r = Reader(file);
        if r.bytes(4)? != b"P2SC" || r.u16()? != 1 {
            return Err(SceneError::Format);
        }
        let counts = [r.u16()?, r.u16()?, r.u16()?, r.u16()?, r.u16()?].map(usize::from);
        let [
            texture_count,
            material_count,
            mesh_count,
            object_count,
            clip_count,
        ] = counts;

        let mut textures = Vec::with_capacity(texture_count);
        for _ in 0..texture_count {
            let file_name = r.text()?;
            let repeat = r.u8()? != 0;
            let texture = display
                .load_image_asset(&file_name)
                .map_err(SceneError::Texture)?;
            textures.push((texture, repeat));
        }

        let mut materials = Vec::with_capacity(material_count);
        for _ in 0..material_count {
            let color = Color(r.u8()?, r.u8()?, r.u8()?);
            let opacity = r.u8()?;
            let texture = r.i16()?;
            let flags = r.u8()?;
            let cutoff = r.u8()?;
            materials.push(Material {
                color,
                opacity,
                texture: match texture {
                    -1 => None,
                    index => Some(*textures.get(index as usize).ok_or(SceneError::Format)?),
                },
                unlit: flags & 1 != 0,
                double_sided: flags & 2 != 0,
                alpha_mode: match flags >> 2 & 3 {
                    0 => AlphaMode::Opaque,
                    1 => AlphaMode::Cutout(cutoff),
                    _ => AlphaMode::Blend,
                },
            });
        }

        let mut scene_meshes = Vec::with_capacity(mesh_count);
        for _ in 0..mesh_count {
            let material = r.u16()? as usize;
            let (corners, triangles) = (r.u16()? as usize, r.u16()? as usize);
            let has = r.u8()?;
            r.u8()?;
            r.f32()?; // radius: worked out again from the positions
            if material >= materials.len() {
                return Err(SceneError::Format);
            }
            let mut positions = Vec::with_capacity(corners);
            for _ in 0..corners {
                positions.push(r.vec3()?);
            }
            let mut normals = Vec::new();
            if has & 1 != 0 {
                normals.reserve_exact(corners);
                for _ in 0..corners {
                    normals.push(r.vec3()?);
                }
            }
            let mut uvs = Vec::new();
            if has & 2 != 0 {
                uvs.reserve_exact(corners);
                for _ in 0..corners {
                    uvs.push(Vec2::new(r.f32()?, r.f32()?));
                }
            }
            let mut colors = Vec::new();
            if has & 4 != 0 {
                colors.reserve_exact(corners);
                for _ in 0..corners {
                    let rgba = r.bytes(4)?;
                    colors.push(Color(rgba[0], rgba[1], rgba[2]));
                }
            }
            let mut indices = Vec::with_capacity(triangles);
            for _ in 0..triangles {
                let triangle = [r.u16()?, r.u16()?, r.u16()?];
                if triangle.iter().any(|&i| i as usize >= corners) {
                    return Err(SceneError::Format);
                }
                indices.push(triangle);
            }
            let mut mesh = Mesh::new(positions, indices);
            let has_normals = !normals.is_empty();
            if has_normals {
                mesh = mesh.with_normals(normals);
            }
            if !uvs.is_empty() {
                mesh = mesh.with_uvs(uvs);
            }
            if !colors.is_empty() {
                mesh = mesh.with_corner_colors(colors);
            }
            scene_meshes.push((meshes.add(mesh), material, has_normals));
        }

        let mut objects = Vec::with_capacity(object_count);
        for index in 0..object_count {
            let name = r.text()?;
            let parent = r.i16()?;
            let (first, count) = (r.u16()? as usize, r.u16()? as usize);
            let kind = r.u8()?;
            r.u8()?;
            let translation = r.vec3()?;
            let rotation = Quat::from_xyzw(r.f32()?, r.f32()?, r.f32()?, r.f32()?);
            let scale = r.vec3()?;
            let extra = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
            if first + count > scene_meshes.len() || parent >= index as i16 {
                return Err(SceneError::Format);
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

        self.0.push(SceneData {
            materials,
            meshes: scene_meshes,
            objects,
            clips,
        });
        Ok(SceneId(self.0.len() - 1))
    }

    /// Number of objects in a scene.
    pub fn object_count(&self, scene: SceneId) -> usize {
        self.0[scene.0].objects.len()
    }

    /// The names of a scene's animations, in file order.
    pub fn animations(&self, scene: SceneId) -> impl Iterator<Item = &str> {
        self.0[scene.0].clips.iter().map(|clip| clip.name.as_str())
    }

    /// The number of the animation called `name`, for [`AnimationPlayer::play`].
    pub fn animation(&self, scene: SceneId, name: &str) -> Option<usize> {
        self.0[scene.0].clips.iter().position(|c| c.name == name)
    }

    /// Length of an animation in seconds.
    pub fn animation_length(&self, scene: SceneId, animation: usize) -> f32 {
        self.0[scene.0].clips[animation].length
    }

    /// Makes the scene's entities. Returns the root: an entity with an identity transform
    /// that every top-level object is a child of, so moving, turning or scaling the root
    /// moves the whole scene, and despawning it removes all of it. The root also carries
    /// the scene's [`AnimationPlayer`].
    ///
    /// Each object becomes an entity with its [`Name`], `Transform` and parent. Mesh
    /// objects get a [`Mesh3d`] (an object with several materials gets one child per
    /// extra material), the first camera object a [`Camera3d`], and the first sun sets
    /// the [`Light`]'s direction.
    pub fn spawn(&self, scene: SceneId, commands: &mut Commands) -> Entity {
        let data = &self.0[scene.0];
        let root = commands
            .spawn((Transform::IDENTITY, Name::new("scene")))
            .id();
        let mut entities: Vec<Entity> = Vec::with_capacity(data.objects.len());
        let (mut has_camera, mut has_sun) = (false, false);
        for object in &data.objects {
            let parent = object.parent.map_or(root, |index| entities[index]);
            let entity = commands
                .spawn((
                    object.transform,
                    Name::new(object.name.clone()),
                    ChildOf(parent),
                ))
                .id();
            for (n, &(mesh, material, has_normals)) in
                data.meshes[object.meshes.clone()].iter().enumerate()
            {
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
                if n == 0 {
                    commands.entity(entity).insert(part);
                } else {
                    commands.spawn((part, Transform::IDENTITY, ChildOf(entity)));
                }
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
            entities.push(entity);
        }
        commands.entity(root).insert(AnimationPlayer {
            scene,
            entities,
            animation: None,
            time: 0.0,
            speed: 1.0,
            repeat: true,
        });
        root
    }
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
}

impl AnimationPlayer {
    /// Starts an animation from its beginning; its number comes from [`Scenes::animation`].
    pub fn play(&mut self, animation: usize) -> &mut Self {
        self.animation = Some(animation);
        self.time = 0.0;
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
            .and_then(|index| scenes.0[player.scene.0].clips.get(index))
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
    use super::keys_around;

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
