//! 3D rendering: meshes of triangles, one camera, lights, and round shadows on the ground.
//!
//! Spawn a [`Camera3d`] and entities with a [`Mesh3d`], each with a `Transform`. Every frame
//! each triangle is moved into view, lit, clipped and handed to the graphics chip, which
//! hides what is behind other things with a depth buffer. 2D things (quads, sprites, text)
//! are drawn afterwards, on top.
//!
//! Conventions are Bevy's: right-handed, +y up, the camera looks along its −z axis, and a
//! triangle faces you when its corners run counter-clockwise.
//!
//! Meshes that are completely in view are transformed by the PS2's vector unit (VU1);
//! those at the edge of the view are transformed and cut on the main CPU, which is slower.
//!
//! # Light
//!
//! There are three ways a mesh gets its brightness, from the cheapest to the richest:
//!
//! - **Baked**: a mesh with [`Mesh3d::unlit`] set shows its colours exactly as they are:
//!   the entity's colour times the colours painted on its corners, times its texture.
//!   Light and shade painted or baked in a 3D program arrive unchanged and cost nothing
//!   at run time. This is how a level should be lit.
//! - **One white light** ([`Light`], the default): a direction and an amount of light
//!   that reaches everything.
//! - **Coloured lights**: once the [`Ambient`] resource exists, every mesh that is not
//!   baked is lit by up to three [`Sun`]s, each with its own colour, plus the ambient's
//!   sky colour from above and ground colour from below. This is for the things that
//!   move through a baked level, so that they pick up its mood. A [`PointLight`] (a
//!   lantern, a torch) adds its light to the meshes near it, one amount per mesh.
//!
//! A [`BlobShadow`] puts a soft dark patch on the ground under an entity, and a [`Sky`]
//! fills what is behind everything with colours that follow the horizon; a
//! [`SkyPicture`] lays a wide picture over those colours.
//!
//! # Fog and moving textures
//!
//! The [`Fog`] resource fades every mesh into one colour with distance ([`NoFog`] on an
//! entity leaves its mesh out), and a [`UvScroll`] beside a [`Mesh3d`] slides its
//! texture along, for water and the like. On a console both go to the vector unit, with
//! two programs of their own that the fog's job loads (see `Vu1::load_fog_programs`);
//! a moving texture in a game without fog is drawn on the main CPU there. `fog`
//! and `mist` have passed on a console.
use crate::Color;
use crate::render::{Blend, TextureId};
use crate::store::{Store, StoreMark};
use alloc::vec::Vec;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;
use bevy_math::{Mat3, Mat4, Vec2, Vec3, Vec4};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::vu1::{Lights, Setup, Vu1};
use ps2_gs::{Packet, Screen};
use ps2_rt::float::{add, div, mul, sub};

mod cutting;
mod in_view;
mod point_light;
mod shadow_fit;
mod sky_picture;
pub(crate) use in_view::Sight;
pub(crate) use point_light::Lamp;
pub use point_light::PointLight;
pub use sky_picture::SkyPicture;
/// What the plugin's opt-in pieces add to a frame's 3D picture. Their jobs fill it in
/// (see [`crate::jobs`]) before the frame is drawn; in a game that uses none of them it
/// stays empty. It is part of the [`Display`](crate::Display), and the renderer reads
/// it from there: the renderer itself names none of these pieces' components, resources
/// or functions, which is what keeps their code out of a game without them.
#[derive(Default)]
pub(crate) struct Extra3d {
    /// More meshes to draw: the copies of every [`Instances`](crate::Instances).
    pub objects: Vec<(Mesh3d, GlobalTransform, Entity)>,
    /// The frame's [`Billboard`](crate::Billboard)s, and what draws them. (Named here
    /// by the billboards' own job, so that the code is only in a game that has some.)
    pub billboards: Vec<crate::billboard::Item>,
    pub draw_billboards: Option<crate::billboard::Draw>,
    /// The frame's [`BlobShadow`]s, and what draws the fitted ones.
    pub shadows: Vec<Shadow>,
    pub draw_fan: Option<DrawFan>,
    /// The frame's [`PointLight`]s (none without an [`Ambient`]), and what folds them
    /// into a mesh's lights.
    pub lamps: Vec<Lamp>,
    pub lights_for: Option<LightsFor>,
    /// The frame's [`Fog`] and moving textures.
    pub effects: FrameEffects,
    /// The [`SkyPicture`], and what draws it.
    pub sky_picture: Option<(SkyPicture, DrawSkyPicture)>,
    /// The [`Sky`], and what draws it.
    pub sky: Option<(Sky, DrawSky)>,
    /// The coloured lights, in the world: what [`Ambient`] and the [`Sun`]s say.
    pub coloured: Option<Lights>,
    /// The meshes bent by their bones this frame (see [`crate::skin`]), in the order
    /// of their entities' numbers. Emptied when the frame is drawn.
    pub bent: Vec<crate::skin::Bent>,
    /// The entities with [`Hidden`] and everything under them, in the order of their
    /// numbers, and what leaves them out of the frame's meshes.
    pub hidden: Vec<Entity>,
    pub drop_hidden: Option<DropHidden>,
}

/// [`drop_hidden`], through a pointer.
pub(crate) type DropHidden = fn(&mut Vec<Object>, &[Entity]);

/// [`draw_sky`], through a pointer.
pub(crate) type DrawSky = fn(&Screen, &mut Packet, &Sky, &Camera3d, &Transform);

/// The first time a game inserts a [`Sky`], this goes on the plugin's list of late jobs
/// (see [`crate::jobs`]): it hands the renderer the sky as it is this frame (none, once
/// the resource has been removed) and what draws it.
fn enlist_sky(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<Sky>(&mut world, |world, _, _| {
        let sky = world.get_resource::<Sky>().copied();
        if let Some(extra) = crate::render::extra(world) {
            extra.sky = sky.map(|sky| (sky, draw_sky as DrawSky));
        }
    });
}

/// The same for [`Ambient`]: the job works out the frame's coloured lights, once every
/// [`Sun`] has its place in the world. Each sun shines along its entity's own −z axis.
fn enlist_coloured(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<Ambient>(&mut world, |world, state, _| {
        let ambient = world.get_resource::<Ambient>().copied();
        let mut coloured = None;
        if let Some(ambient) = ambient {
            type Suns<'w, 's> = Query<'w, 's, (&'static Sun, &'static GlobalTransform)>;
            crate::jobs::with::<Suns>(world, state, |suns| {
                coloured = Some(coloured_lights(
                    &ambient,
                    suns.iter()
                        .map(|(sun, at)| (*sun, at.affine().matrix3 * bevy_math::Vec3A::NEG_Z))
                        .map(|(sun, direction)| (sun, direction.into())),
                ));
            });
        }
        if let Some(extra) = crate::render::extra(world) {
            extra.coloured = coloured;
        }
    });
}

/// [`shadow_fit::draw`], through a pointer.
pub(crate) type DrawFan = fn(&Screen, &mut Packet, &shadow_fit::Fan, Mat4) -> u32;
/// [`point_light::lights_for`], through a pointer.
pub(crate) type LightsFor = fn(&Lights, &[Lamp], Vec3, f32, Mat3) -> Lights;
/// [`sky_picture::draw`], through a pointer.
pub(crate) type DrawSkyPicture =
    fn(&Screen, &mut Packet, &SkyPicture, (&ps2_gs::Texture, u32, u32), &Camera3d, &Transform, f32);

/// What a game's [`Fog`], [`NoFog`]s and [`UvScroll`]s say for this frame, listed by
/// their job. The lists are in the order of the entities' numbers, to be searched.
#[derive(Default)]
pub(crate) struct FrameEffects {
    /// Whether there is fog or any moving texture: only then are meshes looked up here.
    pub on: bool,
    pub fog: Option<ps2_gs::vu1::Fog>,
    /// The entities fog leaves alone.
    pub clear: Vec<Entity>,
    /// What is added to the texture coordinates of each entity that has a [`UvScroll`].
    pub scrolls: Vec<(Entity, Vec2)>,
}

impl FrameEffects {
    /// For an entity: whether fog leaves it alone, and what is added to its texture
    /// coordinates.
    pub fn of(&self, entity: Entity) -> (bool, Vec2) {
        let clear = !self.clear.is_empty() && self.clear.binary_search(&entity).is_ok();
        let scroll = match self
            .scrolls
            .binary_search_by(|(other, _)| other.cmp(&entity))
        {
            Ok(found) => self.scrolls[found].1,
            Err(_) => Vec2::ZERO,
        };
        (clear, scroll)
    }
}

/// The job of a game with [`Fog`] or a [`UvScroll`]: lists them for the renderer.
/// (`Effects` is only the name it is listed under.)
fn collect_effects(world: &mut World, state: &mut crate::jobs::State, _: core::time::Duration) {
    let Some(extra) = crate::render::extra(world) else {
        return;
    };
    // (Left by the fog's own job, which runs first: this job does not name [`Fog`],
    // so that a game with moving textures only does not carry the fog's code.)
    let fog = extra.effects.fog;
    let (mut clear, mut scrolls) = (
        core::mem::take(&mut extra.effects.clear),
        core::mem::take(&mut extra.effects.scrolls),
    );
    clear.clear();
    scrolls.clear();
    type Listed<'w, 's> = (
        Query<'w, 's, Entity, With<NoFog>>,
        Query<'w, 's, (Entity, &'static UvScroll)>,
    );
    crate::jobs::with::<Listed>(world, state, |(clear_of_fog, scrolling)| {
        // (Only under fog does it matter what fog leaves alone.)
        if fog.is_some() {
            clear.extend(clear_of_fog.iter());
        }
        scrolls.extend(
            scrolling
                .iter()
                .map(|(entity, scroll)| (entity, scroll.offset)),
        );
    });
    crate::jobs::in_entity_order(&mut clear, |entity| *entity);
    crate::jobs::in_entity_order(&mut scrolls, |(entity, _)| *entity);
    if let Some(extra) = crate::render::extra(world) {
        extra.effects = FrameEffects {
            on: fog.is_some() || !scrolls.is_empty(),
            fog,
            clear,
            scrolls,
        };
    }
}

fn enlist_effects(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<FrameEffects>(&mut world, collect_effects);
}

/// The first [`Fog`] of a game: as for any effect, and a job of its own. It hands the
/// renderer the frame's fog (none once the resource is removed), before the effects'
/// job takes it from there, and has the vector unit load its programs with fog and
/// moving textures ([`Vu1::load_fog_programs`]). Only this job names them: the scene
/// loader names [`UvScroll`], so naming them for moving textures would put them into
/// every game with scenes. (On a console, a moving texture in a game without fog is
/// drawn by the CPU.)
fn enlist_fog(mut world: DeferredWorld, context: HookContext) {
    crate::jobs::enlist_late_first::<Fog>(&mut world, crate::jobs::HAND_ON, |world, _, _| {
        let fog = world.get_resource::<Fog>().map(Fog::for_gs);
        if let Some(vu1) = crate::render::vu1(world) {
            vu1.load_fog_programs();
        }
        if let Some(extra) = crate::render::extra(world) {
            extra.effects.fog = fog;
        }
    });
    enlist_effects(world, context);
}

/// The job of a game with a [`BlobShadow`]: finds the ground under each for the
/// renderer.
fn collect_shadows(world: &mut World, state: &mut crate::jobs::State, _: core::time::Duration) {
    let Some(extra) = crate::render::extra(world) else {
        return;
    };
    extra.draw_fan = Some(shadow_fit::draw);
    let mut shadows = core::mem::take(&mut extra.shadows);
    shadows.clear();
    type Shadowed<'w, 's> = (
        Query<'w, 's, (&'static BlobShadow, &'static GlobalTransform)>,
        Res<'w, crate::scene::Scenes>,
    );
    crate::jobs::with::<Shadowed>(world, state, |(blobs, scenes)| {
        for (blob, at) in &blobs {
            let position = at.translation();
            let surface = match blob.ground {
                Some(height) => Some((height, bevy_math::Vec3::Y)),
                // (A floor up to knee height above the entity's origin still counts
                // as under it.)
                None => scenes.surface_under(position, 0.3),
            };
            let Some((height, normal)) = surface else {
                continue;
            };
            // Fainter the higher the entity is, gone at `reach`.
            let above = (position.y - height).max(0.0);
            let share = 1.0 - above / blob.reach.max(1e-3);
            let alpha = (blob.darkness as f32 * share * 0.5) as i32;
            if alpha <= 0 || blob.radius <= 0.0 {
                continue;
            }
            shadows.push(Shadow {
                centre: bevy_math::Vec3::new(position.x, height, position.z),
                normal,
                radius: blob.radius,
                alpha: alpha.min(128) as u8,
                // Laid over the ground point by point, if asked for: the ground is
                // then looked up around the rim too.
                fan: (blob.fitted && blob.ground.is_none()).then(|| {
                    shadow_fit::fit(
                        position,
                        blob.radius,
                        (blob.darkness as f32 * 0.5, blob.reach),
                        (height, normal),
                        &mut |point| scenes.ground_under(point, 0.3),
                    )
                }),
            });
        }
    });
    if let Some(extra) = crate::render::extra(world) {
        extra.shadows = shadows;
    }
}

fn enlist_shadows(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<BlobShadow>(&mut world, collect_shadows);
}

/// Triangles in space. Shared by any number of [`Mesh3d`] entities.
pub struct Mesh {
    positions: Vec<Vec3>,
    /// Three indices into `positions` per triangle, counter-clockwise seen from outside.
    triangles: Vec<[u16; 3]>,
    /// For each triangle, the direction it faces (length 1), worked out once.
    normals: Vec<Vec3>,
    /// A ball that holds every corner: its centre (the middle of the mesh's box, in the
    /// mesh's own space) and its radius. A level piece modelled far from its own origin
    /// would otherwise get a ball reaching all the way back to that origin.
    centre: Vec3,
    radius: f32,
    /// For each position, the average direction of the faces around it: used for smooth shading.
    corner_normals: Vec<Vec3>,
    /// For each position, where it lies on a texture (0..1 across and down); empty if none.
    uvs: Vec<Vec2>,
    /// A colour for each triangle, multiplied with the entity's colour; empty if none.
    face_colors: Vec<Color>,
    /// A colour for each position (painted in a 3D program), multiplied in too; empty if none.
    corner_colors: Vec<Color>,
    /// For a mesh bent by an armature, per position: two bones and the first one's share
    /// of the pull out of 255; empty otherwise.
    bone_weights: Vec<[u8; 3]>,
    /// The triangles laid out for the vector unit, flat-shaded and smooth-shaded: made the
    /// first time the mesh is drawn that way and kept.
    for_vu1: [Option<Vec<u128>>; 2],
    /// The boxes round the triangles, a few at a time: made the first time the mesh is
    /// cut at the edge of the view and kept (see `cutting.rs`). Empty until then, and for
    /// a mesh of a few triangles.
    runs: cutting::Runs,
}

impl Mesh {
    /// A mesh from corner positions and triangles (three indices each, counter-clockwise
    /// seen from outside).
    pub fn new(positions: Vec<Vec3>, triangles: Vec<[u16; 3]>) -> Mesh {
        let normals: Vec<Vec3> = triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| positions[i as usize]);
                (b - a).cross(c - a).normalize_or_zero()
            })
            .collect();
        let (low, high) = positions.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(low, high), p| (low.min(*p), high.max(*p)),
        );
        let centre = if positions.is_empty() {
            Vec3::ZERO
        } else {
            (low + high) * 0.5
        };
        let radius = positions
            .iter()
            .map(|p| (*p - centre).length_squared())
            .fold(0.0, f32::max);
        let radius = ball_radius(radius);
        let mut corner_normals = alloc::vec![Vec3::ZERO; positions.len()];
        for (triangle, normal) in triangles.iter().zip(&normals) {
            for &i in triangle {
                corner_normals[i as usize] += *normal;
            }
        }
        for normal in &mut corner_normals {
            *normal = normal.normalize_or_zero();
        }
        Mesh {
            positions,
            triangles,
            normals,
            centre,
            radius,
            corner_normals,
            uvs: Vec::new(),
            face_colors: Vec::new(),
            corner_colors: Vec::new(),
            bone_weights: Vec::new(),
            for_vu1: [None, None],
            runs: cutting::Runs::default(),
        }
    }

    /// Says which bones each position hangs on (two bones and the first one's share of
    /// the pull, out of 255): see [`Skin`](crate::Skin).
    pub fn with_bone_weights(mut self, weights: Vec<[u8; 3]>) -> Mesh {
        assert!(
            weights.len() == self.positions.len(),
            "one pair of bones per position"
        );
        self.bone_weights = weights;
        self
    }

    /// The positions in rest pose with their smooth-shading directions and bones; empty
    /// for a mesh without bones.
    pub(crate) fn rest_vertices(&self) -> Vec<crate::skin::RestVertex> {
        self.bone_weights
            .iter()
            .enumerate()
            .map(|(i, bones)| (self.positions[i], self.corner_normals[i], *bones))
            .collect()
    }

    /// Which position each corner of each triangle is, in the order
    /// [`Mesh::corners_for_vu1`] lays the corners out.
    pub(crate) fn corner_positions(&self) -> Vec<u16> {
        self.triangles.iter().flatten().copied().collect()
    }

    /// A mesh from triangles in the vector unit's layout (see `ps2_gs::vu1::corner`):
    /// for drawing a bent mesh on the CPU when it reaches past the edge of the view.
    /// Nothing is worked out again: every corner keeps the direction it came with.
    // The loop as it was timed on a console.
    #[allow(clippy::chunks_exact_to_as_chunks)]
    fn from_corners(corners: &[u128]) -> Mesh {
        let count = corners.len() / 3;
        let (mut positions, mut directions) =
            (Vec::with_capacity(count), Vec::with_capacity(count));
        let (mut uvs, mut colors) = (Vec::with_capacity(count), Vec::with_capacity(count));
        for corner in corners.chunks_exact(3) {
            let (position, normal, uv, color) = ps2_gs::vu1::read_corner(corner);
            positions.push(Vec3::from(position));
            directions.push(Vec3::from(normal));
            uvs.push(Vec2::from(uv));
            let byte = |v: f32| (v * 255.0 + 0.5) as u8;
            colors.push(ps2_gs::Rgb(byte(color[0]), byte(color[1]), byte(color[2])));
        }
        let triangles: Vec<[u16; 3]> = (0..count as u16 / 3)
            .map(|t| [t * 3, t * 3 + 1, t * 3 + 2])
            .collect();
        Mesh {
            // A triangle faces the way its first corner does (close enough for deciding
            // which side is seen, and for flat shading of a mesh that bends).
            normals: triangles
                .iter()
                .map(|t| directions[t[0] as usize])
                .collect(),
            positions,
            triangles,
            centre: Vec3::ZERO,
            radius: 0.0,
            corner_normals: directions,
            uvs,
            face_colors: Vec::new(),
            corner_colors: colors,
            bone_weights: Vec::new(),
            for_vu1: [None, None],
            runs: cutting::Runs::default(),
        }
    }

    /// Lays the triangles out for the vector unit (see `ps2_gs::vu1::corner`), once per
    /// shading style. Costs 144 bytes a triangle, and saves doing any of it again per frame.
    fn prepare_for_vu1(&mut self, smooth: bool) {
        if self.for_vu1[smooth as usize].is_none() {
            let corners = self.corners_for_vu1(smooth);
            // Written once, read by the hardware every frame from here on.
            ps2_gs::vu1::settle(&corners);
            self.for_vu1[smooth as usize] = Some(corners);
        }
    }

    /// The triangles laid out for the vector unit (see `ps2_gs::vu1::corner`).
    pub(crate) fn corners_for_vu1(&self, smooth: bool) -> Vec<u128> {
        let unit = |c: Color| [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0];
        let mut data = Vec::with_capacity(self.triangles.len() * 9);
        for (i, triangle) in self.triangles.iter().enumerate() {
            let face = self.face_colors.get(i).map_or([1.0; 3], |c| unit(*c));
            for &index in triangle {
                let index = index as usize;
                let normal = if smooth {
                    self.corner_normals[index]
                } else {
                    self.normals[i]
                };
                let uv = self.uvs.get(index).copied().unwrap_or(Vec2::ZERO);
                let paint = self.corner_colors.get(index).map_or([1.0; 3], |c| unit(*c));
                data.extend(ps2_gs::vu1::corner(
                    self.positions[index].to_array(),
                    normal.to_array(),
                    uv.to_array(),
                    [
                        face[0] * paint[0],
                        face[1] * paint[1],
                        face[2] * paint[2],
                        1.0,
                    ],
                ));
            }
        }
        data
    }

    /// Replaces the smooth-shading directions worked out from the triangles with the ones
    /// a 3D program exported: one per position, each of length 1. Those keep hard edges hard
    /// and round parts round, as the artist set them.
    pub fn with_normals(mut self, normals: Vec<Vec3>) -> Mesh {
        self.for_vu1 = [None, None];
        assert!(
            normals.len() == self.positions.len(),
            "one normal per position"
        );
        self.corner_normals = normals;
        self
    }

    /// Gives each position its own colour (vertex painting), multiplied with the entity's
    /// colour, where white leaves it unchanged.
    pub fn with_corner_colors(mut self, colors: Vec<Color>) -> Mesh {
        self.for_vu1 = [None, None];
        assert!(
            colors.len() == self.positions.len(),
            "one colour per position"
        );
        self.corner_colors = colors;
        self
    }

    /// A box centred on the origin, `size` along x, y and z.
    pub fn cuboid(size: Vec3) -> Mesh {
        // Corner i has x from bit 0, y from bit 1, z from bit 2 (0 = negative side).
        let positions = (0..8)
            .map(|i| {
                Vec3::new(
                    (i & 1) as f32 - 0.5,
                    (i >> 1 & 1) as f32 - 0.5,
                    (i >> 2 & 1) as f32 - 0.5,
                ) * size
            })
            .collect();
        // Each face as four corners, counter-clockwise from outside: +x, −x, +y, −y, +z, −z.
        let faces = [
            [1, 3, 7, 5],
            [0, 4, 6, 2],
            [2, 6, 7, 3],
            [0, 1, 5, 4],
            [4, 5, 7, 6],
            [0, 2, 3, 1],
        ];
        let triangles = faces
            .iter()
            .flat_map(|f| [[f[0], f[1], f[2]], [f[0], f[2], f[3]]])
            .collect();
        Mesh::new(positions, triangles)
    }

    /// A cube with edges of length `size`.
    pub fn cube(size: f32) -> Mesh {
        Self::cuboid(Vec3::splat(size))
    }

    /// The ball round every corner: its middle in the mesh's own space, and its radius.
    pub(crate) fn bounds(&self) -> (Vec3, f32) {
        (self.centre, self.radius)
    }

    /// Whether two meshes are the same to the last bit.
    #[cfg(test)]
    pub(crate) fn same_as(&self, other: &Mesh) -> bool {
        self.positions == other.positions
            && self.triangles == other.triangles
            && self.normals == other.normals
            && self.centre == other.centre
            && self.radius == other.radius
            && self.corner_normals == other.corner_normals
            && self.uvs == other.uvs
            && self.corner_colors.len() == other.corner_colors.len()
            && self.bone_weights == other.bone_weights
    }

    /// How many triangles the mesh has.
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    /// Adds texture coordinates: one per position, 0..1 across and down the texture.
    pub fn with_uvs(mut self, uvs: Vec<Vec2>) -> Mesh {
        self.for_vu1 = [None, None];
        assert!(
            uvs.len() == self.positions.len(),
            "one texture coordinate per position"
        );
        self.uvs = uvs;
        self
    }

    /// Gives each triangle its own colour (multiplied with the entity's colour, where white
    /// leaves it unchanged). Lets one mesh have differently coloured parts.
    pub fn with_face_colors(mut self, colors: Vec<Color>) -> Mesh {
        self.for_vu1 = [None, None];
        assert!(
            colors.len() == self.triangles.len(),
            "one colour per triangle"
        );
        self.face_colors = colors;
        self
    }

    /// Several meshes as one. Each part is (mesh, where to put it, its colour).
    pub fn merged(parts: &[(Mesh, Vec3, Color)]) -> Mesh {
        let (mut positions, mut triangles, mut colors) = (Vec::new(), Vec::new(), Vec::new());
        for (mesh, offset, color) in parts {
            let base = positions.len() as u16;
            positions.extend(mesh.positions.iter().map(|p| *p + *offset));
            triangles.extend(mesh.triangles.iter().map(|t| t.map(|i| i + base)));
            colors.extend(core::iter::repeat_n(*color, mesh.triangles.len()));
        }
        Mesh::new(positions, triangles).with_face_colors(colors)
    }

    /// One mesh made of a copy of this one at each of `places`: for scenery that never
    /// moves and is seen together, such as a patch of grass or a pile of crates. Texture
    /// coordinates, colours and smooth-shading directions are kept.
    ///
    /// Each mesh that is drawn has a fixed cost, whatever its size, and this is the
    /// way round it: a hundred copies of a four-triangle tuft drawn as one mesh are
    /// four hand-offs to the vector unit instead of a hundred. The price is memory, 144
    /// bytes a triangle for every copy once it is drawn, and that the copies are in view
    /// or out of it together: make one such mesh for each patch of ground, not one
    /// for the whole level. For copies that move, see [`Instances`](crate::Instances).
    ///
    /// Panics if the copies together have more than 65 535 positions. (A copy scaled
    /// unevenly keeps its shading directions as they were, only turned.)
    pub fn repeated(&self, places: &[Transform]) -> Mesh {
        let count = self.positions.len() * places.len();
        assert!(count <= u16::MAX as usize, "65 535 positions at most");
        let (mut positions, mut normals) = (Vec::with_capacity(count), Vec::with_capacity(count));
        let mut triangles = Vec::with_capacity(self.triangles.len() * places.len());
        for place in places {
            let base = positions.len() as u16;
            positions.extend(self.positions.iter().map(|p| place.transform_point(*p)));
            normals.extend(self.corner_normals.iter().map(|n| place.rotation * *n));
            triangles.extend(self.triangles.iter().map(|t| t.map(|i| i + base)));
        }
        let all = |list: &Vec<Color>| list.repeat(places.len());
        let mut mesh = Mesh::new(positions, triangles).with_normals(normals);
        if !self.uvs.is_empty() {
            mesh = mesh.with_uvs(self.uvs.repeat(places.len()));
        }
        if !self.corner_colors.is_empty() {
            mesh = mesh.with_corner_colors(all(&self.corner_colors));
        }
        if !self.face_colors.is_empty() {
            mesh = mesh.with_face_colors(all(&self.face_colors));
        }
        mesh
    }

    /// Reads a model in Wavefront OBJ format, the plain-text format every 3D program can
    /// export. Understood: corner positions (`v`), texture coordinates (`vt`) and faces
    /// (`f`) with three or more corners; everything else is skipped. Faces must be listed
    /// counter-clockwise seen from outside, which is the format's convention.
    pub fn from_obj(text: &str) -> Result<Mesh, ObjError> {
        let (mut positions, mut coordinates) = (Vec::new(), Vec::new());
        // OBJ gives each face corner a position and a separate texture coordinate; a mesh
        // here has one texture coordinate per position. Each distinct pair becomes a corner.
        let mut corners: Vec<(usize, Option<usize>)> = Vec::new();
        // Which corner each pair became (a lookup table, so big models load quickly).
        let mut corner_of = alloc::collections::BTreeMap::new();
        let mut triangles = Vec::new();
        let number = |word: Option<&str>| {
            word.and_then(|w| w.parse::<f32>().ok())
                .ok_or(ObjError::BadNumber)
        };
        for line in text.lines() {
            let mut words = line.split_whitespace();
            match words.next() {
                Some("v") => positions.push(Vec3::new(
                    number(words.next())?,
                    number(words.next())?,
                    number(words.next())?,
                )),
                // Texture coordinates count upwards in OBJ and downwards in a texture.
                Some("vt") => coordinates.push(Vec2::new(
                    number(words.next())?,
                    1.0 - number(words.next())?,
                )),
                Some("f") => {
                    let mut face = Vec::new();
                    for word in words {
                        // "7", "7/2" or "7/2/5": position, texture coordinate, normal (unused).
                        // Counted from 1; a negative number counts back from the newest (-1).
                        let mut parts = word.split('/');
                        let index = |part: Option<&str>, count: usize| match part
                            .filter(|p| !p.is_empty())
                        {
                            None => Ok(None),
                            Some(p) => match p.parse::<i32>() {
                                Ok(i) if i >= 1 && i as usize <= count => Ok(Some(i as usize - 1)),
                                Ok(i) if i < 0 && i.unsigned_abs() as usize <= count => {
                                    Ok(Some(count - i.unsigned_abs() as usize))
                                }
                                _ => Err(ObjError::BadIndex),
                            },
                        };
                        let position =
                            index(parts.next(), positions.len())?.ok_or(ObjError::BadIndex)?;
                        let corner = (position, index(parts.next(), coordinates.len())?);
                        let at = *corner_of.entry(corner).or_insert_with(|| {
                            corners.push(corner);
                            corners.len() - 1
                        });
                        face.push(u16::try_from(at).map_err(|_| ObjError::TooLarge)?);
                    }
                    // A face with more than three corners is a fan of triangles.
                    for i in 1..face.len().saturating_sub(1) {
                        triangles.push([face[0], face[i], face[i + 1]]);
                    }
                }
                _ => {}
            }
        }
        if triangles.is_empty() {
            return Err(ObjError::Empty);
        }
        let textured = corners.iter().all(|c| c.1.is_some());
        let mesh = Mesh::new(corners.iter().map(|c| positions[c.0]).collect(), triangles);
        Ok(if textured {
            mesh.with_uvs(corners.iter().map(|c| coordinates[c.1.unwrap()]).collect())
        } else {
            mesh
        })
    }

    /// A ball: `rings` bands from pole to pole, `segments` slices around. With texture
    /// coordinates that wrap a picture around it once.
    pub fn sphere(radius: f32, rings: u16, segments: u16) -> Mesh {
        use bevy_math::ops::{cos, sin};
        let (mut positions, mut uvs, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        for ring in 0..=rings {
            let v = ring as f32 / rings as f32;
            let polar = v * core::f32::consts::PI;
            for segment in 0..=segments {
                let u = segment as f32 / segments as f32;
                let around = u * core::f32::consts::TAU;
                positions.push(
                    Vec3::new(
                        sin(polar) * cos(around),
                        cos(polar),
                        -sin(polar) * sin(around),
                    ) * radius,
                );
                uvs.push(Vec2::new(u, v));
            }
        }
        let row = segments + 1;
        for ring in 0..rings {
            for segment in 0..segments {
                let (a, b) = (ring * row + segment, (ring + 1) * row + segment);
                // The top and bottom bands shrink to a point: one triangle each instead of two.
                if ring != 0 {
                    triangles.push([a, b, a + 1]);
                }
                if ring != rings - 1 {
                    triangles.push([a + 1, b, b + 1]);
                }
            }
        }
        Mesh::new(positions, triangles).with_uvs(uvs)
    }
}

/// Why a model file could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjError {
    /// A coordinate is missing or not a number.
    BadNumber,
    /// A face refers to a corner that does not exist.
    BadIndex,
    /// More corners than a mesh can have (65 536).
    TooLarge,
    /// The file has no faces.
    Empty,
    /// The file could not be read.
    File(ps2_rt::fs::Error),
}

/// A mesh stored in [`Meshes`].
///
/// Once the mesh has been unloaded ([`Meshes::unload_since`]) the id is stale: a
/// [`Mesh3d`] that still has it is not drawn, and the id never comes to mean another mesh.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MeshId(u32);

impl MeshId {
    /// A mesh that is never loaded: a [`Mesh3d`] with it is not drawn.
    pub(crate) const NONE: MeshId = MeshId(u32::MAX);

    #[cfg(test)]
    pub(crate) fn for_test(number: u32) -> MeshId {
        MeshId(number)
    }
}

/// All meshes of the game.
#[derive(Resource, Default)]
pub struct Meshes(Store<Mesh>, Option<cutting::Tools>, cutting::Finder);

/// The meshes a [`Meshes`] held at some moment; see [`Meshes::mark`].
#[derive(Clone, Copy, Debug)]
pub struct MeshMark(StoreMark);

impl Meshes {
    /// Loads one of the game's model files (OBJ) by name; see `ps2_rt::fs::asset`.
    pub fn load_obj(&mut self, name: &str) -> Result<MeshId, ObjError> {
        let file = ps2_rt::fs::asset(name).map_err(ObjError::File)?;
        let text = core::str::from_utf8(&file).map_err(|_| ObjError::BadNumber)?;
        Ok(self.add(Mesh::from_obj(text)?))
    }

    /// Keeps a mesh made in code and gives the number to draw it by.
    pub fn add(&mut self, mesh: Mesh) -> MeshId {
        self.1 = Some(cutting::TOOLS);
        MeshId(self.0.push(mesh))
    }

    /// The mesh, or `None` once it has been unloaded.
    pub fn get(&self, mesh: MeshId) -> Option<&Mesh> {
        self.0.get(mesh.0)
    }

    /// How many meshes are loaded.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// True when no meshes are loaded.
    pub fn is_empty(&self) -> bool {
        self.0.len() == 0
    }

    /// Notes which meshes are loaded now, for [`Meshes::unload_since`].
    pub fn mark(&self) -> MeshMark {
        MeshMark(self.0.mark())
    }

    /// For streaming (see [`crate::Tiles`]): from now on meshes can be given back one at
    /// a time, and while `reuse` is on a new one takes a freed number.
    pub(crate) fn stream(&mut self, reuse: bool) {
        self.0.begin_later();
        self.0.set_reuse(reuse);
    }

    /// Gives back one mesh loaded while streaming; its id is stale from now on.
    pub(crate) fn free(&mut self, mesh: MeshId) {
        self.0.free(mesh.0, Mesh::new(Vec::new(), Vec::new()));
    }

    /// Unloads every mesh added since `mark` was taken, with what was prepared from it
    /// for the vector unit. Their [`MeshId`]s are stale from now on.
    pub fn unload_since(&mut self, mark: MeshMark) {
        self.0.unload_since(mark.0);
    }
}

/// The radius of a mesh's ball, from the square of the distance to its farthest corner: a
/// hair more than that. Rounding, and on the console the last bit is cut off, would
/// otherwise leave the corner just outside the ball.
#[inline]
fn ball_radius(farthest_squared: f32) -> f32 {
    ps2_rt::float::sqrt(farthest_squared) * (1.0 + 8.0 * f32::EPSILON)
}

/// A mesh being worked out a stretch at a time, for streaming (see [`crate::Tiles`]):
/// what [`Mesh::new`] does in one go, with the same numbers. If the mesh comes with
/// its own shading directions, those of [`Mesh::new`], which they would replace, are not
/// worked out at all.
pub(crate) struct MeshMaking {
    mesh: Mesh,
    low: Vec3,
    high: Vec3,
    own_normals: bool,
    /// Which of the passes over the triangles or the positions it is in, and how far.
    pass: u32,
    at: usize,
}

impl MeshMaking {
    pub fn new(positions: Vec<Vec3>, triangles: Vec<[u16; 3]>, own_normals: bool) -> MeshMaking {
        let mut mesh = Mesh::new(Vec::new(), Vec::new());
        mesh.normals = Vec::with_capacity(triangles.len());
        if !own_normals {
            mesh.corner_normals = alloc::vec![Vec3::ZERO; positions.len()];
        }
        (mesh.positions, mesh.triangles) = (positions, triangles);
        MeshMaking {
            mesh,
            low: Vec3::splat(f32::MAX),
            high: Vec3::splat(f32::MIN),
            own_normals,
            pass: 0,
            at: 0,
        }
    }

    /// Goes over at most `work` triangles or positions, taking them off it. The mesh once
    /// it is complete.
    pub fn step(&mut self, work: &mut usize) -> Option<Mesh> {
        let mesh = &mut self.mesh;
        loop {
            let over_triangles = matches!(self.pass, 0 | 3);
            let count = match over_triangles {
                true => mesh.triangles.len(),
                false => mesh.positions.len(),
            };
            let end = count.min(self.at + *work);
            let part = self.at..end;
            *work -= part.len();
            match self.pass {
                0 => {
                    let positions = &mesh.positions;
                    let normals = mesh.triangles[part].iter().map(|t| {
                        let [a, b, c] = t.map(|i| positions[i as usize]);
                        (b - a).cross(c - a).normalize_or_zero()
                    });
                    mesh.normals.extend(normals);
                }
                1 => {
                    for p in &mesh.positions[part] {
                        (self.low, self.high) = (self.low.min(*p), self.high.max(*p));
                    }
                    if end == count && count > 0 {
                        mesh.centre = (self.low + self.high) * 0.5;
                    }
                }
                2 => {
                    let centre = mesh.centre;
                    mesh.radius = mesh.positions[part]
                        .iter()
                        .map(|p| (*p - centre).length_squared())
                        .fold(mesh.radius, f32::max);
                    if end == count {
                        mesh.radius = ball_radius(mesh.radius);
                    }
                }
                3 => {
                    for (triangle, normal) in
                        mesh.triangles[part.clone()].iter().zip(&mesh.normals[part])
                    {
                        for &i in triangle {
                            mesh.corner_normals[i as usize] += *normal;
                        }
                    }
                }
                _ => {
                    for normal in &mut mesh.corner_normals[part] {
                        *normal = normal.normalize_or_zero();
                    }
                }
            }
            self.at = end;
            if end < count {
                return None;
            }
            (self.pass, self.at) = (self.pass + 1, 0);
            if self.pass == if self.own_normals { 3 } else { 5 } {
                let empty = Mesh::new(Vec::new(), Vec::new());
                return Some(core::mem::replace(mesh, empty));
            }
        }
    }
}

/// Draws a mesh at the entity's `Transform`, shaded by the [`Light`].
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Mesh3d {
    /// The mesh to draw.
    pub mesh: MeshId,
    /// The mesh's colour; with a texture or face colours, multiplied with them (white = unchanged).
    pub color: Color,
    /// A picture wrapped over the mesh, which must have texture coordinates.
    pub texture: Option<TextureId>,
    /// Shade smoothly across faces (for round things) instead of each face flat.
    pub smooth: bool,
    /// What the alpha of the texture and colour does; see [`AlphaMode`].
    pub alpha_mode: AlphaMode,
    /// How solid the mesh is, from 0 (invisible) to 255; only matters with
    /// [`AlphaMode::Blend`], or with a [`Blend`] of adding or taking away beside the
    /// mesh (then: how much of its colour is added or taken away).
    pub opacity: u8,
    /// Texture coordinates outside 0..1 tile the texture (true, what 3D programs expect)
    /// or stop at its edge.
    pub repeat: bool,
    /// Draw triangles seen from behind too (for leaves, cloth, anything without thickness).
    pub double_sided: bool,
    /// Ignore the light: show colours and texture exactly as they are.
    pub unlit: bool,
}

/// What a mesh does with alpha (the texture's alpha times the mesh's opacity).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AlphaMode {
    /// Alpha is ignored: every pixel is drawn solid. The fastest.
    #[default]
    Opaque,
    /// Pixels with alpha below this (0..=255) are left out, the rest are solid. For shapes
    /// cut out of a texture: leaves, fences, hair. Costs almost nothing.
    Cutout(u8),
    /// Pixels are mixed over what is behind them. For glass, water, smoke. Such meshes are
    /// drawn last, farthest first.
    Blend,
}

/// A mesh to draw this frame: what it is, where, whose, and how it is mixed with what
/// is behind it ([`Blend::Over`] unless the entity says otherwise).
pub(crate) type Object = (Mesh3d, GlobalTransform, Entity, Blend);

/// Whether a mesh is see-through: mixed with what is behind it instead of covering it.
/// Its alpha mode can say so, and a [`Blend`] of adding or taking away always does.
fn see_through(object: &Mesh3d, blend: Blend) -> bool {
    object.alpha_mode == AlphaMode::Blend || blend != Blend::Over
}

impl Mesh3d {
    /// A flat-shaded mesh in one colour.
    pub fn new(mesh: MeshId, color: Color) -> Self {
        Mesh3d {
            mesh,
            color,
            texture: None,
            smooth: false,
            alpha_mode: AlphaMode::Opaque,
            opacity: 255,
            repeat: true,
            double_sided: false,
            unlit: false,
        }
    }

    /// The same mesh with this picture wrapped over it. The mesh must have texture coordinates.
    pub fn textured(mut self, texture: TextureId) -> Self {
        self.texture = Some(texture);
        self
    }

    /// The same mesh shaded smoothly across faces, for round things.
    pub fn smooth(mut self) -> Self {
        self.smooth = true;
        self
    }
}

/// The viewpoint. Position and direction come from the entity's `Transform`
/// (`Transform::from_xyz(..).looking_at(target, Vec3::Y)`). With several cameras the one
/// with the highest [`CameraPriority`](crate::CameraPriority) is used; without any, the
/// one that was made first.
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Camera3d {
    /// Vertical field of view in degrees.
    pub fov_degrees: f32,
    /// Nearest and farthest distance drawn. Keep `far / near` small: depth has only 16 bits.
    pub near: f32,
    /// The farthest distance drawn, in metres. 100 by default.
    pub far: f32,
}

impl Default for Camera3d {
    fn default() -> Self {
        Camera3d {
            fov_degrees: 60.0,
            near: 1.0,
            far: 100.0,
        }
    }
}

/// One light shining in a direction, like the sun, plus light that reaches everything.
#[derive(Resource, Clone, Copy)]
pub struct Light {
    /// The direction the light travels in.
    pub direction: Vec3,
    /// Brightness of surfaces the light does not reach, from 0 (black) to 1 (no shading).
    pub ambient: f32,
}

impl Default for Light {
    fn default() -> Self {
        Light {
            direction: Vec3::new(-0.4, -1.0, -0.6),
            ambient: 0.3,
        }
    }
}

/// A coloured light that shines in one direction everywhere, like the sun: along the
/// entity's own −z axis (`Transform::default().looking_to(direction, Vec3::Y)`). A sun
/// placed in Blender arrives as an entity with this component.
///
/// Suns are used once the [`Ambient`] resource exists; until then the one white
/// [`Light`] is. Up to three shine at once: with more, the three brightest.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Transform)]
pub struct Sun {
    /// The light's colour: white lights a surface in its own colour.
    pub color: Color,
    /// How strong it is: 1 shows a surface that faces it in its full colour.
    pub brightness: f32,
}

impl Sun {
    /// A sun of this colour at brightness 1.
    pub fn new(color: Color) -> Self {
        Sun {
            color,
            brightness: 1.0,
        }
    }
}

/// The light that reaches every surface from all around: one colour from above (the
/// sky) and one from below (light thrown back by the ground). A surface facing straight
/// up gets `sky`, one facing straight down gets `ground`, a wall gets halfway between.
///
/// Inserting this resource switches lighting from the one white [`Light`] to coloured
/// lights: the [`Sun`]s plus this. Meshes with [`Mesh3d::unlit`] are not affected.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
#[component(on_add = enlist_coloured)]
pub struct Ambient {
    /// The colour of the light from above.
    pub sky: Color,
    /// The colour of the light from below.
    pub ground: Color,
}

impl Ambient {
    /// This colour from above and this one from below.
    pub fn new(sky: Color, ground: Color) -> Self {
        Ambient { sky, ground }
    }

    /// The same colour from every side.
    pub fn flat(color: Color) -> Self {
        Ambient {
            sky: color,
            ground: color,
        }
    }
}

/// A soft, round, dark patch on the ground under the entity: the cheapest shadow there
/// is, and enough to make a moving thing sit in the world instead of floating over it.
///
/// The ground is found straight below the entity in the collision of the levels loaded
/// with [`Scenes::load_level`](crate::Scenes::load_level), and the patch lies flat on
/// the surface it finds, tilted with it. Without a level, set [`BlobShadow::ground`].
/// The patch darkens what is drawn under it: draw order and the depth buffer keep it
/// off things that stand in front.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Transform)]
#[component(on_add = enlist_shadows)]
pub struct BlobShadow {
    /// The patch's radius in metres.
    pub radius: f32,
    /// How dark its middle is, from 0 (nothing) to 255 (black). It fades to nothing at
    /// the rim.
    pub darkness: u8,
    /// The height above the ground at which the shadow has faded away entirely.
    pub reach: f32,
    /// The height of a flat floor to lie on, for a game without a level's collision.
    /// `None`: found from the loaded levels.
    pub ground: Option<f32>,
    /// Lay the patch over the ground point by point instead of flat: it then follows a
    /// change of slope, goes down a stair in pieces and is cut off at a ledge. This asks
    /// for the ground's height 9 to 25 times instead of once; see [`BlobShadow::fitted`].
    /// Does nothing with a [`BlobShadow::ground`] given, which is flat anyway.
    pub fitted: bool,
}

impl BlobShadow {
    /// A shadow of this radius, fairly dark, that fades out 4 metres above the ground.
    pub fn new(radius: f32) -> Self {
        BlobShadow {
            radius,
            darkness: 150,
            reach: 4.0,
            ground: None,
            fitted: false,
        }
    }

    /// The same shadow, laid over the ground point by point: for things that walk on
    /// stairs or along ledges. The ground is asked about under the middle, under eight
    /// points of the rim, and twice more along each of those eight that has left the
    /// middle's floor. Ground on another level gets its piece of the shadow if it is
    /// within [`BlobShadow::reach`] below the entity, fainter the lower it is.
    ///
    /// What it cannot see: anything narrower than a quarter of the radius, and the
    /// exact line of an edge (the shadow stops up to a quarter of its radius short).
    pub fn fitted(mut self) -> Self {
        self.fitted = true;
        self
    }
}

/// The sky behind everything 3D: one colour overhead, one at the horizon, and one below
/// it (what shows where the level ends). The colours stay with the horizon as the camera
/// looks up and down. Without this resource the background is the [`ClearColor`](crate::ClearColor).
///
/// It is drawn first, as a few shaded bands across the screen, and costs next to
/// nothing. The horizon is drawn level: a camera that rolls keeps a level sky.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
#[component(on_add = enlist_sky)]
pub struct Sky {
    /// Straight overhead, and everything higher than 30 degrees above the horizon.
    pub top: Color,
    /// At the horizon.
    pub horizon: Color,
    /// From a little under the horizon downwards.
    pub below: Color,
}

impl Sky {
    /// A sky of these three colours: overhead, at the horizon, and below it.
    pub fn new(top: Color, horizon: Color, below: Color) -> Self {
        Sky {
            top,
            horizon,
            below,
        }
    }
}

/// Fog by distance: every mesh fades into `color` the further it is from the camera.
/// Nearer than `start` (in metres) there is none; from `end` on a mesh is the fog's
/// colour and nothing else. Insert the resource to switch fog on, remove it to switch
/// it off.
///
/// Baked meshes are fogged like lit ones. The [`Sky`] is not: give the fog the sky's
/// horizon colour and the far end of a level melts into the horizon. 2D things are not
/// fogged either, and an entity with [`NoFog`] is left out.
///
/// The distance is measured straight ahead of the camera (depth), not along the line of
/// sight, as on most consoles of the time: turning the camera on the spot can change
/// the fog at the edges of the picture a little.
///
/// Any colour, start and end, changed at any time (insert the resource again). On a
/// console fogged meshes are drawn by the vector unit, whose two programs with fog the
/// first frame with fog loads (1.8 KB, only in a game that names `Fog`).
///
/// Written from the open documentation of the graphics chip. It has run on a console
/// (`examples/city`), where nobody has compared its picture yet.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
#[component(on_add = enlist_fog)]
pub struct Fog {
    /// The colour things fade to with distance.
    pub color: Color,
    /// Where the fog begins and where nothing else is left, in metres from the camera.
    pub start: f32,
    /// Where nothing but the fog's colour is left, in metres from the camera.
    pub end: f32,
}

impl Fog {
    /// Fog of this colour from `start` to `end` metres from the camera.
    pub fn new(color: Color, start: f32, end: f32) -> Self {
        Fog { color, start, end }
    }

    /// The fog as the graphics crate takes it.
    pub(crate) fn for_gs(&self) -> ps2_gs::vu1::Fog {
        ps2_gs::vu1::Fog {
            color: [self.color.0, self.color.1, self.color.2],
            start: self.start,
            end: self.end,
        }
    }
}

/// On an entity with a [`Mesh3d`]: the [`Fog`] leaves this mesh alone. For things that
/// must stay readable at any distance (a beacon, a pickup's marker), and for a sky dome
/// or far mountains modelled as meshes.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoFog;

/// Not drawn: the entity's [`Mesh3d`] and those of its children, their children and
/// so on, until the component is removed. For a player the camera has come too close
/// to (a wall right behind it), a thing that blinks, a model kept for later. Only
/// meshes are left out: a [`BlobShadow`] stays, and the entities go on moving,
/// animating and colliding.
///
/// ```ignore
/// // The camera is inside the player's head: show nothing rather than its inside.
/// if eye.translation.distance(head) < 0.6 {
///     commands.entity(player).insert(Hidden);
/// } else {
///     commands.entity(player).remove::<Hidden>();
/// }
/// ```
///
/// A game that never uses it has none of its code.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[component(on_add = enlist_hidden)]
pub struct Hidden;

fn enlist_hidden(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<Hidden>(&mut world, collect_hidden);
}

/// The job of a game that has used [`Hidden`]: lists the entities it hides, once their
/// children are known.
fn collect_hidden(world: &mut World, state: &mut crate::jobs::State, _: core::time::Duration) {
    let Some(extra) = crate::render::extra(world) else {
        return;
    };
    extra.drop_hidden = Some(drop_hidden);
    let mut hidden = core::mem::take(&mut extra.hidden);
    hidden.clear();
    type Listed<'w, 's> = (
        Query<'w, 's, Entity, With<Hidden>>,
        Query<'w, 's, &'static Children>,
    );
    crate::jobs::with::<Listed>(world, state, |(roots, children)| {
        for root in &roots {
            hidden.push(root);
            hidden.extend(children.iter_descendants(root));
        }
    });
    crate::jobs::in_entity_order(&mut hidden, |entity| *entity);
    hidden.dedup();
    if let Some(extra) = crate::render::extra(world) {
        extra.hidden = hidden;
    }
}

/// Leaves the hidden entities' meshes out of the frame's list. (Also what the draw
/// distance hands the renderer, in a game without a `Hidden`.)
pub(crate) fn drop_hidden(objects: &mut Vec<Object>, hidden: &[Entity]) {
    if !hidden.is_empty() {
        objects.retain(|object| hidden.binary_search(&object.2).is_err());
    }
}

/// On an entity with a textured [`Mesh3d`]: the texture slides over the mesh, for
/// water, lava, conveyor belts, clouds. The mesh's texture must repeat
/// ([`Mesh3d::repeat`], which is the default).
///
/// `offset` is added to every texture coordinate of the mesh when it is drawn, and
/// `speed` moves `offset` along, in turns of the texture a second: `Vec2::new(0.25, 0.0)`
/// slides the picture one full width in four seconds, in the direction that makes it
/// appear to flow towards smaller u. The offset is kept within 0..1 (a whole turn of a
/// repeating texture changes nothing; this also keeps the coordinates within what the
/// graphics chip can address). Set `speed` to zero and write `offset` yourself to place
/// a texture by hand.
///
/// Passed on a console, in `examples/mist` (a game with fog).
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
#[component(on_add = enlist_scroll)]
pub struct UvScroll {
    /// Turns of the texture a second: across, and along its height. (A negative second
    /// number moves a picture that is upright in Blender down, a positive one up.)
    pub speed: Vec2,
    /// What is added to the mesh's texture coordinates right now: 0..1 each way.
    pub offset: Vec2,
}

impl UvScroll {
    /// A texture that moves at this speed, starting where the mesh has it.
    pub fn new(speed: Vec2) -> Self {
        UvScroll {
            speed,
            offset: Vec2::ZERO,
        }
    }
}

/// A number's part after the point, 0 up to (not including) 1; for negative numbers
/// counted from the whole number below, so that −0.25 gives 0.75.
fn wrapped(value: f32) -> f32 {
    let part = value - value as i32 as f32;
    let part = if part < 0.0 { part + 1.0 } else { part };
    // (A tiny negative number plus one rounds to exactly one.)
    if part < 1.0 { part } else { 0.0 }
}

/// The first moving texture of a game puts [`scroll`] on the plugin's list (see
/// [`crate::jobs`]).
fn enlist_scroll(mut world: DeferredWorld, context: HookContext) {
    crate::jobs::enlist::<UvScroll>(&mut world, scroll);
    enlist_effects(world, context);
}

/// Moves every [`UvScroll`] along by its speed, and keeps its offset within one turn.
fn scroll(world: &mut World, state: &mut crate::jobs::State, delta: core::time::Duration) {
    let seconds = delta.as_secs_f32();
    crate::jobs::each::<&mut UvScroll>(world, state, |mut scroll| {
        // (An offset the game wrote itself is brought into 0..1 here as well.)
        let at = scroll.offset + scroll.speed * seconds;
        let at = Vec2::new(wrapped(at.x), wrapped(at.y));
        if at != scroll.offset {
            scroll.offset = at;
        }
    });
}

/// What a frame's fog and moving textures do to its meshes. Only made in a game that
/// has either.
pub(crate) struct Effects<'a> {
    pub fog: Option<ps2_gs::vu1::Fog>,
    /// For an entity: whether fog leaves it alone, and what is added to its texture
    /// coordinates.
    pub of: &'a dyn Fn(Entity) -> (bool, Vec2),
}

/// Draws the [`Sky`] over the whole screen, before anything 3D.
#[optimize(speed)]
pub(crate) fn draw_sky(
    screen: &Screen,
    packet: &mut Packet,
    sky: &Sky,
    lens: &Camera3d,
    eye: &Transform,
) {
    use ps2_rt::float::{atan2, cos, sin, sqrt};
    // How far above the horizon the camera looks, and how much of the sky it sees.
    let forward = eye.rotation * Vec3::NEG_Z;
    let pitch = atan2(
        forward.y,
        sqrt(forward.x * forward.x + forward.z * forward.z),
    );
    let half = lens.fov_degrees.to_radians() / 2.0;
    let spread = sin(half) / cos(half);
    let (width, height) = (screen.width as i32, screen.height as f32);
    // The sky's colours at a few heights, given as the sine of the angle above the
    // horizon, from straight up to straight down.
    let mix = |a: Color, b: Color, share: f32| {
        let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * share + 0.5) as u8;
        ps2_gs::Rgb(channel(a.0, b.0), channel(a.1, b.1), channel(a.2, b.2))
    };
    let stops = [
        (1.0, sky.top),
        (0.5, sky.top),
        (0.2, mix(sky.horizon, sky.top, 0.4)),
        (0.0, sky.horizon),
        (-0.12, sky.below),
        (-1.0, sky.below),
    ];
    // The row of the screen where each of those heights is seen (it can be far off
    // screen: a camera looking down has straight-up behind it).
    let row = |sine: f32| {
        let angle = atan2(sine, sqrt((1.0 - sine * sine).max(0.0))) - pitch;
        let angle = angle.clamp(-1.55, 1.55);
        height / 2.0 - sin(angle) / cos(angle) / spread * (height / 2.0)
    };
    // The same colour, part of the way from one stop to the next.
    let between = |a: Color, b: Color, from: f32, to: f32, at: f32| {
        mix(a, b, ((at - from) / (to - from).max(1e-3)).clamp(0.0, 1.0))
    };
    for pair in stops.windows(2) {
        let ((upper, upper_colour), (lower, lower_colour)) = (pair[0], pair[1]);
        let (from, to) = (row(upper), row(lower));
        // Only the part of the band that is on screen.
        let (top, bottom) = (from.max(0.0), to.min(height));
        if bottom <= top {
            continue;
        }
        let top_colour = between(upper_colour, lower_colour, from, to, top);
        let bottom_colour = between(upper_colour, lower_colour, from, to, bottom);
        let (y0, y1) = (top as i32, (bottom + 0.999) as i32);
        let corner = |x: i32, y: i32, color: Color| ps2_gs::Vertex { x, y, color };
        screen.triangle(
            packet,
            [
                corner(0, y0, top_colour),
                corner(width, y0, top_colour),
                corner(0, y1, bottom_colour),
            ],
        );
        screen.triangle(
            packet,
            [
                corner(width, y0, top_colour),
                corner(width, y1, bottom_colour),
                corner(0, y1, bottom_colour),
            ],
        );
    }
}

/// A [`BlobShadow`] worked out for this frame: where it lies and how dark it is.
#[derive(Clone, Copy)]
pub(crate) struct Shadow {
    /// The middle of the patch, on the ground.
    pub centre: Vec3,
    /// The direction the ground faces there, length 1.
    pub normal: Vec3,
    pub radius: f32,
    /// The alpha of its middle on the graphics chip's scale (128 is solid black).
    pub alpha: u8,
    /// A shadow laid over the ground point by point ([`BlobShadow::fitted`]): drawn
    /// from this instead of as a flat disc.
    pub fan: Option<shadow_fit::Fan>,
}

/// The coloured lights of a frame, in the world: what [`Ambient`] and the [`Sun`]s say.
/// `suns` gives each sun with the direction it shines in.
pub(crate) fn coloured_lights(
    ambient: &Ambient,
    suns: impl Iterator<Item = (Sun, Vec3)>,
) -> Lights {
    let unit = |c: Color| [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0];
    let mut lights = Lights {
        towards: [[0.0; 3]; 3],
        colors: [[0.0; 3]; 3],
        up: [0.0, 1.0, 0.0],
        sky: unit(ambient.sky),
        ground: unit(ambient.ground),
    };
    // How much light each of the three kept so far gives: its brightest channel.
    let mut strength = [0.0f32; 3];
    for (sun, direction) in suns {
        let color = unit(sun.color).map(|v| v * sun.brightness.max(0.0));
        let power = color[0].max(color[1]).max(color[2]);
        // Takes the place of the weakest of the three, if it is stronger.
        let weakest = (0..3)
            .min_by(|&a, &b| strength[a].total_cmp(&strength[b]))
            .unwrap_or(0);
        if power > strength[weakest] {
            strength[weakest] = power;
            lights.colors[weakest] = color;
            lights.towards[weakest] = (-direct(direction)).to_array();
        }
    }
    lights
}

/// A direction at length 1 (zero stays zero), with the console's fast square root.
fn direct(v: Vec3) -> Vec3 {
    let length = ps2_rt::float::sqrt(v.length_squared());
    if length > 1e-12 {
        v / length
    } else {
        Vec3::ZERO
    }
}

/// The lights as a mesh sees them: every direction brought into the mesh's own space
/// (`back` undoes the mesh's turn and scale).
#[inline(never)]
#[optimize(speed)]
fn lights_in_model(lights: &Lights, back: Mat3) -> Lights {
    let there = |v: [f32; 3]| direct(back * Vec3::from(v)).to_array();
    Lights {
        towards: lights.towards.map(there),
        up: there(lights.up),
        ..*lights
    }
}

/// The colour of the light that falls on a surface facing `normal`: red, green and blue
/// as multipliers. The same sum the vector unit works out (see `vu/mesh_lit.vsm`).
#[inline(never)]
#[optimize(speed)]
fn light_on(lights: &Lights, normal: Vec3) -> [f32; 3] {
    let facing = lights
        .towards
        .map(|towards| normal.dot(Vec3::from(towards)).max(0.0));
    let up = normal.dot(Vec3::from(lights.up));
    [0, 1, 2].map(|i| {
        (lights.sky[i] + lights.ground[i]) * 0.5
            + lights.colors[0][i] * facing[0]
            + lights.colors[1][i] * facing[1]
            + lights.colors[2][i] * facing[2]
            + (lights.sky[i] - lights.ground[i]) * 0.5 * up
    })
}

/// How far outside the screen a triangle may reach before it is cut, as a multiple of the
/// screen's half-size. The graphics chip cannot draw a triangle that spans more than 2047
/// pixels: with 3, the widest possible is 2 x 3 x 320 = 1920.
const GUARD: f32 = 3.0;

/// Draws every mesh. Returns the number of triangles sent to the graphics chip.
///
/// A mesh that is completely inside the view goes to the vector unit ([`Vu1`]), which does
/// the vertex maths; one that touches the edge of the view is transformed and cut on the CPU.
#[allow(clippy::too_many_arguments)]
#[optimize(speed)]
pub(crate) fn draw_meshes<'a>(
    screen: &Screen,
    packet: &mut Packet,
    vu1: &mut Option<Vu1>,
    camera: &crate::camera::View,
    meshes: &mut Meshes,
    // `None` for a texture that has been unloaded.
    textures: &dyn Fn(TextureId) -> Option<ps2_gs::Texture>,
    light: &Light,
    // The coloured lights, in the world, if the game has switched them on.
    coloured: Option<&Lights>,
    // The frame's point lights, which each mesh under coloured lights folds into its
    // own, and what does that (both from the point lights' own job).
    (lamps, lights_for): (&[Lamp], Option<LightsFor>),
    // The frame's shadows, and what draws a fitted one.
    shadows: (&[Shadow], Option<DrawFan>),
    // Fog and moving textures, in a game that has them.
    effects: Option<&Effects>,
    objects: &mut [Object],
    // The bent triangles of an entity whose mesh follows an armature (see `crate::skin`).
    // With the ball that holds them this frame (centre and radius, in the mesh's space).
    bent: &dyn Fn(Entity) -> Option<(&'a [u128], Vec3, f32)>,
    profile: &mut crate::render::Profile,
    others: &mut Others,
) -> u32 {
    use ps2_rt::time::{cycles, micros};
    let (lens, eye) = (&camera.lens(), &camera.eye());
    // Solid meshes first, in any order (the depth buffer sorts them out); then see-through
    // ones from the farthest to the nearest, so each is mixed over what is behind it.
    // (Distance to the middle of each mesh, not to its origin: a piece of a level
    // modelled in place has its origin wherever the level's is.)
    let distance = |o: &Object| {
        let middle = meshes.get(o.0.mesh).map_or(Vec3::ZERO, |mesh| mesh.centre);
        (o.1.transform_point(middle) - eye.translation).length_squared()
    };
    // The solid ones keep the order they came in. (Two solid surfaces at exactly the
    // same depth: the one drawn later shows. A sort that is free to swap equal things
    // would make that depend on its own workings, and so on the size of an `Object`.)
    // Nothing is moved, and nothing compared, in a frame without see-through meshes.
    let mut solid = 0;
    for i in 0..objects.len() {
        if !see_through(&objects[i].0, objects[i].3) {
            // (The see-through one that stood there goes to the end of its kind, whose order
            // comes next. Moving all of them up by one instead took milliseconds in a level
            // with a hundred.)
            objects.swap(solid, i);
            solid += 1;
        }
    }
    // (Two at the same distance: by entity, so that the order is the same every time.)
    objects[solid..].sort_unstable_by(|a, b| {
        distance(b)
            .total_cmp(&distance(a))
            .then_with(|| a.2.cmp(&b.2))
    });
    // The alpha test and depth writing currently set on the graphics chip.
    // `None`: not known (nothing set yet, or the vector unit's batches, which carry their
    // own settings, have run since).
    let mut state: Option<(Option<u8>, bool)> = None;
    let view_projection = camera.to_clip;
    // For the vector unit: the same, squeezed and stretched so that one instruction can
    // test a corner against everything the graphics chip cannot draw (see `vu1::guard`).
    let guard_view_projection =
        Mat4::from_cols_array_2d(&ps2_gs::vu1::guard(screen)) * view_projection;
    let to_light = -light.direction.normalize_or_zero();
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    // How much a distance at depth 1 grows on screen, horizontally and vertically.
    let (zoom_x, zoom_y) = (camera.zoom.x, camera.zoom.y);
    let mut drawn = 0;

    // The triangle being cut, what the next cut leaves of it, and its corners on screen.
    let (mut polygon, mut spare) = (Polygon::EMPTY, Polygon::EMPTY);
    let (mut polygon, mut spare) = (&mut polygon, &mut spare);
    let mut on_glass = [ps2_gs::ReadyCorner::default(); 9];

    // The depth-test settings must be in place before VU1 sends its first triangle.
    screen.begin_3d(packet);
    packet.send();

    // How the graphics chip mixes see-through triangles right now: source-over, unless
    // a mesh with another `Blend` has changed it (it is put back at the end).
    let mut mixing = Blend::Over;
    // Shadows lie on the solid things and under the see-through ones: they are drawn
    // once, between the two.
    let mut shadows_waiting = !shadows.0.is_empty();
    let shadow_fog = effects.and_then(|effects| effects.fog);
    // How many triangles have been divided into runs this frame, for cutting.
    let mut divided = 0;
    // How many of `others` have been drawn.
    let mut others_drawn = 0;
    // The solid meshes: the vector unit draws them while the CPU is still going through
    // them, and what the CPU cuts of them waits in the packet until it is done (two that
    // send to the graphics chip at once would change each other's settings). `false` once
    // the packet has grown too large to wait: from there on the vector unit does.
    let mut early = true;
    let mut solid_waiting = true;
    for (object, transform, entity, blend) in objects.iter() {
        // A mesh bent by an armature is drawn from the entity's own bent triangles.
        let bent_now = bent(*entity).filter(|(corners, ..)| !corners.is_empty());
        let bent = bent_now.map(|(corners, ..)| corners);
        let finder = &mut meshes.2;
        let (Some(mesh), Some(tools)) = (meshes.0.get_mut(object.mesh.0), meshes.1) else {
            continue;
        };
        let blended = see_through(object, *blend);
        if blended && solid_waiting {
            solid_waiting = false;
            finish_solid(packet, vu1, early, profile);
            state = None;
        }
        if blended && shadows_waiting {
            shadows_waiting = false;
            drawn += draw_shadows(
                screen,
                packet,
                vu1,
                shadows,
                guard_view_projection,
                shadow_fog.as_ref(),
            );
            state = Some((None, false));
        }
        if blended && others_drawn < others.far_first.len() {
            // Whatever else is see-through and farther away than this mesh comes first.
            let nearer =
                (transform.transform_point(mesh.centre) - eye.translation).length_squared();
            if draw_others(
                screen,
                packet,
                vu1,
                others,
                &mut others_drawn,
                nearer,
                &mut mixing,
            ) {
                state = Some((None, false));
            }
        }
        // First, cheaply: is the mesh (its bounding sphere) in view at all, and is it
        // completely in view with room to spare? Most of a big scene is skipped right here.
        // (Everything here works from the entity's matrix as it is: taking it apart into
        // position, turn and scale would cost three square roots a mesh, before knowing
        // whether the mesh is even in view.)
        let place = transform.affine();
        let position = Vec3::from(place.translation);
        let turn_and_scale = Mat3::from(place.matrix3);
        // The middle of the mesh's ball, in the world.
        // (A bent mesh has its own ball, worked out when it was bent this frame.)
        let (ball_centre, ball_radius) = bent_now
            .map_or((mesh.centre, mesh.radius), |(_, centre, radius)| {
                (centre, radius)
            });
        let middle = position + turn_and_scale * ball_centre;
        let centre = view_projection * middle.extend(1.0);
        // The largest of the three scales: the length of the longest column.
        let scale = ps2_rt::float::sqrt(
            turn_and_scale
                .x_axis
                .length_squared()
                .max(turn_and_scale.y_axis.length_squared())
                .max(turn_and_scale.z_axis.length_squared()),
        );
        let radius = ball_radius * scale;
        let visible = centre.w + radius > lens.near
            && centre.w - radius < lens.far
            && centre.x.abs() - radius * zoom_x < centre.w + radius
            && centre.y.abs() - radius * zoom_y < centre.w + radius;
        if !visible {
            profile.culled_meshes += 1;
            continue;
        }
        let started = cycles();
        if blended && *blend != mixing {
            // The mode is one register of the graphics chip, and it must change between
            // the triangles before this mesh and its own. The vector unit's batches
            // carry no such setting: what is queued for it is drawn first (and so is
            // what waits in the packet), then the register is written. Meshes with the
            // same `Blend` that follow each other pay this once.
            packet.send();
            if let Some(unit) = vu1
                && (!unit.flush() || !unit.wait())
            {
                give_up(vu1);
            }
            screen.blending(packet, blend.register());
            packet.send();
            mixing = *blend;
            state = None;
        }
        // Which of the six cutting planes can the sphere reach? (Same order as `PLANES`:
        // near, far, then the four sides of the guard band.) Usually none, or only "near".
        // (Moving a point by `radius` changes both its clip x and its w, so the sphere's
        // reach towards a side plane "x = ±GUARD·w" is radius·(zoom + GUARD) at most.)
        let (side_x, side_y) = (radius * (zoom_x + GUARD), radius * (zoom_y + GUARD));
        let reach = [
            centre.w - radius <= lens.near,
            centre.w + radius >= lens.far,
            -centre.x + side_x >= GUARD * centre.w,
            centre.x + side_x >= GUARD * centre.w,
            -centre.y + side_y >= GUARD * centre.w,
            centre.y + side_y >= GUARD * centre.w,
        ];
        // The vector unit copes with the far distance itself (it skips what is wholly
        // beyond it and holds the depth of what crosses it); what it cannot do is cut a
        // triangle at the near distance or at the sides.
        let inside = !(reach[0] || reach[2] || reach[3] || reach[4] || reach[5]);
        // Completely in view: the vector unit does everything, from data prepared once.
        // (Not mirrored meshes, whose triangles would all look like they face away.)
        let mirrored = turn_and_scale.determinant() < 0.0;
        // Fog, and how far the mesh's texture has moved (see `Effects`).
        let (fog, scroll) = match effects {
            None => (None, [0.0; 2]),
            Some(effects) => {
                let (clear, scroll) = (effects.of)(*entity);
                let scroll = if object.texture.is_some() {
                    scroll.to_array()
                } else {
                    [0.0; 2]
                };
                (effects.fog.filter(|_| !clear), scroll)
            }
        };
        let moving = scroll != [0.0; 2];
        // Those two need programs of their own on the vector unit, loaded the first
        // time a frame has fog or a moving texture (see `FrameEffects::load_programs`).
        // Until then (and without the vector unit) the CPU draws the whole mesh.
        let unit_can =
            !(fog.is_some() || moving) || vu1.as_ref().is_some_and(|vu1| vu1.fog_ready());
        let on_vu1 = inside && !mirrored && vu1.is_some() && unit_can;
        // At the edge of the view, a solid mesh goes to the vector unit as well: it draws
        // every triangle that is wholly inside and skips the rest, and the CPU then cuts
        // and draws only those. (See-through meshes stay with the CPU alone: a triangle
        // both happen to draw would be mixed in twice.)
        let shared = !inside && !mirrored && !blended && vu1.is_some() && unit_can;
        if !on_vu1 {
            // Why this mesh is cut on the CPU: the first plane its ball reaches.
            let why = if reach[0] {
                0
            } else if inside {
                1 // in view, but mirrored (or no vector unit): counted with "far"
            } else {
                2
            };
            profile.cpu_reasons[why] += 1;
        }
        if (on_vu1 || shared) && bent.is_none() {
            mesh.prepare_for_vu1(object.smooth);
        }
        if !on_vu1 && bent.is_none() {
            (tools.prepare)(mesh, &mut divided);
        }
        let mesh = &*mesh;
        // (Every corner of a bent mesh comes with a texture point and a colour.)
        let cut_bent = bent.filter(|_| !on_vu1);

        let model = Mat4::from(place);
        // Facing and lighting are worked out in the mesh's own space: bring the eye and the
        // light there once, instead of moving every corner into the world. (Lighting
        // assumes the mesh is scaled equally in all directions.)
        let back = turn_and_scale.inverse();
        let eye_in_model = back * (eye.translation - position);
        let light_there = back * to_light;
        let light_in_model =
            light_there / ps2_rt::float::sqrt(light_there.length_squared()).max(1e-12);
        // Coloured lights, for every mesh that is not baked.
        let lights = coloured
            .filter(|_| !object.unlit)
            .map(|lights| match lights_for {
                Some(lights_for) if !lamps.is_empty() => {
                    lights_for(lights, lamps, middle, radius, back)
                }
                _ => lights_in_model(lights, back),
            });
        let texture = match object
            .texture
            .filter(|_| cut_bent.is_some() || !mesh.uvs.is_empty())
        {
            Some(id) => match textures(id) {
                Some(texture) => Some(texture),
                // Its texture has been unloaded: the mesh is not drawn.
                None => continue,
            },
            None => None,
        };
        // Smooth or textured meshes need a colour (and texture point) per corner: the CPU
        // path does those. Flat, untextured ones can go to the vector unit.
        let plain = !object.smooth
            && texture.is_none()
            && cut_bent.is_none()
            && mesh.corner_colors.is_empty()
            && object.alpha_mode == AlphaMode::Opaque
            && !blended
            && !object.double_sided;
        // The alpha test: pixels below this are left out.
        let cutout = match object.alpha_mode {
            AlphaMode::Cutout(least) => Some(least / 2),
            // Fully transparent pixels of a see-through mesh need not be drawn at all.
            _ if blended => Some(1),
            _ => None,
        };
        // The corner alpha the graphics chip gets: 128 is solid.
        let alpha = if blended {
            object.opacity / 2 + (object.opacity & 1)
        } else {
            128
        };

        if on_vu1 || shared {
            // With a texture, 128 means "unchanged" to the graphics chip: halve the colour.
            let scale = if texture.is_some() { 0.5 } else { 1.0 };
            let setup = Setup {
                matrix: (guard_view_projection * model).to_cols_array_2d(),
                to_light: light_in_model.to_array(),
                ambient: if object.unlit { 1.0 } else { light.ambient },
                double_sided: object.double_sided,
                base: [
                    object.color.0 as f32 * scale,
                    object.color.1 as f32 * scale,
                    object.color.2 as f32 * scale,
                    alpha as f32,
                ],
                texture: texture.as_ref().map(|texture| (texture, object.repeat)),
                cutout,
                see_through: blended,
                skip_outside: true,
                lights: lights.as_ref(),
                fog,
                scroll,
            };
            let corners = bent.or(mesh.for_vu1[object.smooth as usize].as_deref());
            let corners = corners.unwrap_or(&[]);
            for part in corners.chunks(ps2_gs::vu1::MAX_TRIANGLES * 9) {
                if let Some(unit) = vu1 {
                    // SAFETY: `part` belongs to a mesh in `meshes`, which is borrowed for
                    // this whole function and not changed again in it; the queue is
                    // flushed before the function returns (see below, twice).
                    // A bent mesh's triangles were rewritten this frame.
                    if !unsafe { unit.draw_shared(screen, &setup, part, bent.is_some()) } {
                        give_up(vu1);
                    }
                }
            }
            if !blended
                && early
                && let Some(unit) = vu1
            {
                unit.start();
            }
            profile.vu1_meshes += 1;
            drawn += mesh.triangles.len() as u32;
            if on_vu1 {
                profile.vu1_queue_micros += micros(cycles().wrapping_sub(started));
                continue;
            }
        }

        // The CPU path: find the triangles that cross an edge of the view (of a see-through
        // mesh, all in view), then cut each to it.
        // (In the same squeezed space the vector unit works in, so that both put a
        // corner on the same spot of the screen.)
        let view = cutting::View {
            to_clip: guard_view_projection * model,
            reach,
            shared,
        };
        // A bent mesh is cut like any other: from a mesh made of those of its bent
        // triangles that may need it.
        let bent_mesh;
        let mesh = match cut_bent {
            Some(corners) => {
                bent_mesh = Mesh::from_corners(&(tools.keep)(&view, corners));
                &bent_mesh
            }
            None => mesh,
        };
        (tools.find)(finder, mesh, &view, eye_in_model, object.double_sided);
        if finder.found.is_empty() {
            // Nothing to draw here, and nothing to wait for.
            profile.cpu_meshes += 1;
            profile.cpu_micros += micros(cycles().wrapping_sub(started));
            continue;
        }
        // How brightly a surface facing `normal` is lit, from `ambient` to 1.
        let brightness = |normal: Vec3| {
            if object.unlit {
                1.0
            } else {
                light.ambient + (1.0 - light.ambient) * normal.dot(light_in_model).max(0.0)
            }
        };
        // The colour of triangle `i`: the entity's colour times the triangle's own, if it has one.
        let base = |i: usize| match mesh.face_colors.get(i) {
            Some(face) => {
                let mix = |a: u8, b: u8| ((a as u16 * b as u16 + 127) / 255) as u8;
                ps2_gs::Rgb(
                    mix(object.color.0, face.0),
                    mix(object.color.1, face.1),
                    mix(object.color.2, face.2),
                )
            }
            None => object.color,
        };
        let lit = |color: Color, amount: f32| {
            let channel = |v: u8| add(mul(amount, v as f32), 0.5).min(255.0) as u8;
            ps2_gs::Rgb(channel(color.0), channel(color.1), channel(color.2))
        };
        if blended {
            // See-through meshes are drawn in order, far to near, whichever way each one
            // goes: what was queued for the vector unit before this one must be on screen
            // first (and so must what is still waiting in the packet before that).
            packet.send();
            if let Some(unit) = vu1
                && (!unit.flush() || !unit.wait())
            {
                give_up(vu1);
            }
            state = None;
        }
        if let Some(texture) = &texture {
            screen.bind_texture(packet, texture, object.repeat);
        }
        if let Some(fog) = &fog {
            let [red, green, blue] = fog.color;
            screen.fog_color(packet, ps2_gs::Rgb(red, green, blue));
        }
        let wanted = (cutout, !blended);
        if state.map(|known| known.0) != Some(wanted.0) {
            screen.cutout(packet, wanted.0);
        }
        if state.map(|known| known.1) != Some(wanted.1) {
            screen.depth_write(packet, wanted.1);
        }
        state = Some(wanted);
        // The colour of corner `index` as a corner of triangle `i`, under the one white light.
        let color_of = |i: usize, front: bool, index: usize| {
            // Seen from behind (double-sided meshes only), a face is lit from its other side.
            let facing = |normal: Vec3| if front { normal } else { -normal };
            let normal = if object.smooth {
                mesh.corner_normals[index]
            } else {
                mesh.normals[i]
            };
            let color = lit(base(i), brightness(facing(normal)));
            let color = match mesh.corner_colors.get(index) {
                Some(paint) => {
                    let mix = |a: u8, b: u8| ((a as u16 * b as u16 + 127) / 255) as u8;
                    ps2_gs::Rgb(
                        mix(color.0, paint.0),
                        mix(color.1, paint.1),
                        mix(color.2, paint.2),
                    )
                }
                None => color,
            };
            // A texture is multiplied by the colour with 128 meaning "unchanged".
            if texture.is_some() {
                ps2_gs::Rgb(color.0 / 2, color.1 / 2, color.2 / 2)
            } else {
                color
            }
        };
        for found in &finder.found {
            let (i, front) = (found.triangle as usize, found.front);
            let triangle = &mesh.triangles[i];
            let [a, b, c] = triangle.map(|i| i as usize);
            // Each corner: where it is, its colour, and its point on the texture.
            let corner_of = |index: usize| {
                let color = if lights.is_some() {
                    // (Coloured lights bring their own: see below.)
                    object.color
                } else {
                    color_of(i, front, index)
                };
                let uv = mesh.uvs.get(index).copied().unwrap_or(Vec2::ZERO);
                // A moving texture: the same sum the vector unit's program makes.
                let uv = if moving {
                    Vec2::new(scroll[0] + uv.x, scroll[1] + uv.y)
                } else {
                    uv
                };
                Point {
                    clip: finder.clip(index),
                    extra: [color.0 as f32, color.1 as f32, color.2 as f32, uv.x, uv.y],
                }
            };
            // Cut away what is behind the camera, beyond the far distance, or far off-screen.
            polygon.len = 3;
            polygon.corners[0] = corner_of(a);
            polygon.corners[1] = corner_of(b);
            polygon.corners[2] = corner_of(c);
            if let Some(lights) = &lights {
                // Coloured lights: the three corners get their colours from those
                // instead (worked out apart, so that the plain case stays as it was).
                relight(
                    polygon,
                    lights,
                    mesh,
                    object,
                    (i, triangle),
                    front,
                    texture.is_some(),
                );
            }
            // Cut only at the planes some corner is beyond; usually that is none.
            for (n, plane) in PLANES.iter().enumerate() {
                if found.crossed >> n & 1 == 1 {
                    polygon.cut(plane, spare);
                    core::mem::swap(&mut polygon, &mut spare);
                }
            }
            // What is left is a flat polygon with 3 to 9 corners: draw it as a fan of triangles.
            let count = polygon.len;
            let points = &polygon.corners[..count];
            // Each corner is worked out once for all its triangles.
            for (point, ready) in points.iter().zip(&mut on_glass) {
                let corner = on_screen(*point, alpha, half_w, half_h);
                *ready = screen.ready(corner);
                if let Some(fog) = &fog {
                    // Its fog value comes from its depth, by the vector unit's sum.
                    *ready = ready.with_fog(fog.at(corner.w));
                }
            }
            let (textured, fogged) = (texture.is_some(), fog.is_some());
            for i in 1..count.saturating_sub(1) {
                let corners = [&on_glass[0], &on_glass[i], &on_glass[i + 1]];
                if plain && !fogged {
                    screen.triangle_3d_flat(packet, corners);
                } else {
                    screen.triangle_3d_ready(packet, corners, textured, blended, fogged);
                }
            }
            drawn += count.saturating_sub(2) as u32;
            if packet.quadwords() > crate::render::PACKET_LIMIT {
                if early && !blended {
                    early = false;
                    if let Some(unit) = vu1
                        && (!unit.flush() || !unit.wait())
                    {
                        give_up(vu1);
                    }
                }
                packet.send();
            }
        }
        profile.cpu_meshes += 1;
        profile.cpu_micros += micros(cycles().wrapping_sub(started));
    }
    if solid_waiting {
        finish_solid(packet, vu1, early, profile);
    }
    if shadows_waiting {
        drawn += draw_shadows(
            screen,
            packet,
            vu1,
            shadows,
            guard_view_projection,
            shadow_fog.as_ref(),
        );
    }
    draw_others(
        screen,
        packet,
        vu1,
        others,
        &mut others_drawn,
        -1.0,
        &mut mixing,
    );
    // Everything 3D must have reached the GS before 2D is drawn over it. (2D sets the
    // tests and depth writing it needs itself: see `Screen::begin_2d`.)
    packet.send();
    let started = cycles();
    if let Some(unit) = vu1 {
        // One transfer for all of this frame's batches, then wait for the last triangle.
        if !unit.flush() || !unit.wait() {
            give_up(vu1);
        }
    }
    profile.vu1_wait_micros += micros(cycles().wrapping_sub(started));
    if mixing != Blend::Over {
        screen.blending(packet, Blend::Over.register());
    }
    screen.begin_2d(packet);
    drawn
}

/// Has every solid mesh on screen: waits for the vector unit to draw the rest of them, and
/// sends the triangles the CPU has cut (`early`: they come after the vector unit's).
#[inline(never)]
fn finish_solid(
    packet: &mut Packet,
    vu1: &mut Option<Vu1>,
    early: bool,
    profile: &mut crate::render::Profile,
) {
    use ps2_rt::time::{cycles, micros};
    let started = cycles();
    if !early {
        packet.send();
    }
    if let Some(unit) = vu1
        && (!unit.flush() || !unit.wait())
    {
        give_up(vu1);
    }
    packet.send();
    profile.vu1_wait_micros += micros(cycles().wrapping_sub(started));
}

/// See-through things that are not meshes (particles), to be drawn among the see-through
/// meshes in order of distance.
pub(crate) struct Others<'a> {
    /// The squared distance from the eye of each and its number, the farthest first.
    pub far_first: &'a [(f32, usize)],
    /// Draws the one with this number into the packet. It finds the depth test on,
    /// depth writing and the alpha test off, and the graphics chip mixing by the mode
    /// given, which it changes (in the packet, and in place) if it needs another.
    pub draw: &'a mut dyn FnMut(usize, &mut Packet, &mut Blend),
}

/// Draws those of `others` not yet drawn that are at least `nearer` (a squared
/// distance) away. Returns whether there were any; if so the graphics chip is left with
/// no alpha test and depth writing off.
#[inline(never)]
#[optimize(speed)]
fn draw_others(
    screen: &Screen,
    packet: &mut Packet,
    vu1: &mut Option<Vu1>,
    others: &mut Others,
    next: &mut usize,
    nearer: f32,
    mixing: &mut Blend,
) -> bool {
    let first = *next;
    while let Some(&(distance, number)) = others.far_first.get(*next)
        && distance >= nearer
    {
        if *next == first {
            // What is behind them must be on screen first: the triangles still waiting
            // in the packet and in the vector unit's queue.
            packet.send();
            if let Some(unit) = vu1
                && (!unit.flush() || !unit.wait())
            {
                give_up(vu1);
            }
            screen.cutout(packet, None);
            screen.depth_write(packet, false);
        }
        (others.draw)(number, packet, mixing);
        *next += 1;
    }
    *next != first
}

/// Gives the corners of a triangle on the CPU path their colours under coloured lights,
/// with the vector unit's sum: the entity's colour times the light, stopped at full
/// brightness, times the mesh's own colours (its triangle's and its corner's, if it has
/// them).
#[inline(never)]
#[optimize(speed)]
fn relight(
    polygon: &mut Polygon,
    lights: &Lights,
    mesh: &Mesh,
    object: &Mesh3d,
    (number, triangle): (usize, &[u16; 3]),
    front: bool,
    textured: bool,
) {
    // A texture is multiplied by the colour with 128 meaning "unchanged".
    let scale = if textured { 0.5 } else { 1.0 };
    let base = [object.color.0, object.color.1, object.color.2];
    let face = mesh.face_colors.get(number);
    for (corner, &index) in polygon.corners.iter_mut().zip(triangle) {
        let index = index as usize;
        let normal = if object.smooth {
            mesh.corner_normals[index]
        } else {
            mesh.normals[number]
        };
        // Seen from behind (double-sided meshes only), a face is lit from its other side.
        let light = light_on(lights, if front { normal } else { -normal });
        let paint = mesh.corner_colors.get(index);
        let own = |pick: fn(&Color) -> u8| {
            face.map_or(255, pick) as f32 * paint.map_or(255, pick) as f32 / (255.0 * 255.0)
        };
        let own = [own(|c| c.0), own(|c| c.1), own(|c| c.2)];
        for k in 0..3 {
            corner.extra[k] = (base[k] as f32 * scale * light[k]).min(255.0) * own[k];
        }
    }
}

/// A corner that has been cut to the view, as the graphics chip wants it.
#[optimize(speed)]
fn on_screen(point: Point, alpha: u8, half_w: f32, half_h: f32) -> ps2_gs::Corner {
    let [x, y, z, w] = point.clip.to_array();
    let e = point.extra;
    // To the screen with the vector unit's own numbers and order of steps
    // (see `ps2_gs::vu1::reference`): the chip's coordinates put the screen's
    // centre at 2048, and the band of 1023 pixels at clip ±1.
    let centre = 2048.0 + 1.0 / 32.0;
    let depth_half = 65535.0 / 32.0;
    let fixed = |ndc: f32, scale: f32, zero: f32| mul(add(mul(ndc, scale), zero), 16.0);
    let byte = |v: f32| add(v, 0.5) as u8;
    ps2_gs::Corner {
        x: fixed(div(x, w), 1023.0, centre) as i32 - (2048 * 16 - mul(half_w, 16.0) as i32),
        y: fixed(div(y, w), -1023.0, centre) as i32 - (2048 * 16 - mul(half_h, 16.0) as i32),
        // Depth 0 is the far plane, 65535 the near plane.
        depth: fixed(div(z, w), -depth_half, depth_half).clamp(0.0, 65535.0) as u32,
        color: ps2_gs::Rgb(byte(e[0]), byte(e[1]), byte(e[2])),
        alpha,
        st: (e[3], e[4]),
        w,
    }
}

/// Sides of a shadow's round patch.
const SHADOW_SIDES: usize = 12;
/// How far a shadow is lifted off the ground it lies on, in metres, and how much nearer
/// it then counts as in the depth buffer (out of 65535): together they keep the ground
/// from showing through it in stripes, near the camera and far from it.
const SHADOW_LIFT: f32 = 0.02;
const SHADOW_NEARER: u32 = 24;

/// Draws the frame's [`BlobShadow`]s over everything solid drawn so far: each a fan of
/// black triangles, solid in the middle and clear at the rim, mixed over the picture.
/// Returns the number of triangles. Leaves the graphics chip with no alpha test and
/// depth writing off.
#[inline(never)]
#[optimize(speed)]
fn draw_shadows(
    screen: &Screen,
    packet: &mut Packet,
    vu1: &mut Option<Vu1>,
    (shadows, draw_fan): (&[Shadow], Option<DrawFan>),
    to_clip: Mat4,
    // Under fog a shadow fades with distance as the ground it lies on does.
    fog: Option<&ps2_gs::vu1::Fog>,
) -> u32 {
    // What the shadows fall on must be on screen first: the triangles still waiting in
    // the packet and in the vector unit's queue.
    packet.send();
    if let Some(unit) = vu1
        && (!unit.flush() || !unit.wait())
    {
        give_up(vu1);
    }
    screen.cutout(packet, None);
    screen.depth_write(packet, false);
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    // A twelfth of a turn: its cosine and sine. Each rim point is the one before, turned.
    let (cos, sin) = (0.866_025_4, 0.5);
    let mut drawn = 0;
    for shadow in shadows {
        if let (Some(fan), Some(draw_fan)) = (&shadow.fan, draw_fan) {
            drawn += draw_fan(screen, packet, fan, to_clip);
            continue;
        }
        // Two directions along the ground, at right angles to each other.
        let normal = shadow.normal;
        let aside = if normal.x.abs() < 0.9 {
            Vec3::X
        } else {
            Vec3::Z
        };
        let along = direct(normal.cross(aside)) * shadow.radius;
        let across = normal.cross(along);
        let middle = shadow.centre + normal * SHADOW_LIFT;
        // The corner's alpha travels where a mesh's corner has its red.
        let point = |at: Vec3, alpha: f32| {
            let clip = to_clip * at.extend(1.0);
            let alpha = match fog {
                Some(fog) => alpha * fog.at(clip.w) as f32 / 255.0,
                None => alpha,
            };
            Point {
                clip,
                extra: [alpha, 0.0, 0.0, 0.0, 0.0],
            }
        };
        let centre = point(middle, shadow.alpha as f32);
        let (mut x, mut y) = (1.0f32, 0.0f32);
        let mut rim = point(middle + along, 0.0);
        for _ in 0..SHADOW_SIDES {
            (x, y) = (x * cos - y * sin, x * sin + y * cos);
            let next = point(middle + along * x + across * y, 0.0);
            let mut polygon = Polygon::triangle(centre, rim, next);
            rim = next;
            for plane in PLANES {
                // (Cutting a polygon that is wholly inside a plane changes nothing.)
                if polygon.corners[..polygon.len]
                    .iter()
                    .any(|corner| plane.dot(corner.clip) < 0.0)
                {
                    polygon.cut_apart(plane);
                }
            }
            let corner = |point: Point| {
                let mut corner = on_screen(
                    Point {
                        extra: [0.0; 5],
                        ..point
                    },
                    (point.extra[0] + 0.5) as u8,
                    half_w,
                    half_h,
                );
                corner.depth = (corner.depth + SHADOW_NEARER).min(65535);
                corner
            };
            for i in 1..polygon.len.saturating_sub(1) {
                let corners = [
                    corner(polygon.corners[0]),
                    corner(polygon.corners[i]),
                    corner(polygon.corners[i + 1]),
                ];
                shadow_triangle(screen, packet, corners);
                drawn += 1;
            }
        }
    }
    drawn
}

/// One see-through triangle of a shadow, flat or fitted: a function that is called, so that
/// there is one of it.
#[inline(never)]
#[optimize(speed)]
fn shadow_triangle(screen: &Screen, packet: &mut Packet, corners: [ps2_gs::Corner; 3]) {
    screen.triangle_3d_shaded(packet, corners, false, true);
}

/// VU1 is stuck: say so once and draw on the CPU from now on.
fn give_up(vu1: &mut Option<Vu1>) {
    ps2_rt::println!("VU1 did not respond: 3D continues on the main CPU");
    *vu1 = None;
}

/// The matrix that turns camera space into clip space: right-handed, looking along −z, with
/// depth 0 at `near` and 1 at `far`.
pub(crate) fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    // (The maths library's `tan` works in software double precision on a PS2.)
    let half = fov_y / 2.0;
    let f = ps2_rt::float::cos(half) / ps2_rt::float::sin(half);
    let range = far / (near - far);
    Mat4::from_cols(
        Vec4::new(f / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, range, -1.0),
        Vec4::new(0.0, 0.0, range * near, 0.0),
    )
}

/// A plane in clip space: a point is kept when `x*v.x + y*v.y + z*v.z + w*v.w >= 0`.
type Plane = Vec4;

/// How much of the 1023 pixels around the screen's centre (all the graphics chip can
/// address) a triangle cut on the CPU may use: 959 pixels each way, so that the widest
/// one spans 1918, under the 2047 the chip can draw.
const BAND: f32 = 0.9375;

/// In "guard" clip space (see `ps2_gs::vu1::guard`), where depth runs from −w (near) to w
/// (far) and the 1023 pixels are at ±w: near, far, and the four sides of the band.
const PLANES: [Plane; 6] = [
    Vec4::new(0.0, 0.0, 1.0, 1.0),
    Vec4::new(0.0, 0.0, -1.0, 1.0),
    Vec4::new(1.0, 0.0, 0.0, BAND),
    Vec4::new(-1.0, 0.0, 0.0, BAND),
    Vec4::new(0.0, 1.0, 0.0, BAND),
    Vec4::new(0.0, -1.0, 0.0, BAND),
];

/// A corner counts as "safely behind the near distance" only this far behind it (as a
/// share of w): the vector unit and the CPU must never both leave a triangle to the
/// other, so where their arithmetic could disagree by a hair, the CPU takes it too.
const NEAR_SAFE: f32 = 1.0 - 1.0 / 256.0;
/// A corner while cutting: its clip-space position and what travels with it (colour as
/// three numbers, then the texture point), blended wherever an edge is cut.
#[derive(Clone, Copy)]
struct Point {
    clip: Vec4,
    extra: [f32; 5],
}

const NOWHERE: Point = Point {
    clip: Vec4::ZERO,
    extra: [0.0; 5],
};

/// A convex polygon in clip space. A triangle cut by six planes has at most nine corners.
#[derive(Clone, Copy)]
struct Polygon {
    corners: [Point; 9],
    len: usize,
}

impl Polygon {
    const EMPTY: Polygon = Polygon {
        corners: [NOWHERE; 9],
        len: 0,
    };

    #[optimize(speed)]
    fn triangle(a: Point, b: Point, c: Point) -> Self {
        let mut corners = [NOWHERE; 9];
        corners[..3].copy_from_slice(&[a, b, c]);
        Polygon { corners, len: 3 }
    }

    /// Puts the part of the polygon on the positive side of `plane` into `out`.
    ///
    /// A function that is called, not built into the mesh loop once for each of the six
    /// planes: those copies pushed the rest of the loop out of the console's 16 KB of
    /// instruction cache. It takes the plane and both polygons where they are, so calling
    /// it copies nothing.
    #[inline(never)]
    #[optimize(speed)]
    fn cut(&self, plane: &Plane, out: &mut Polygon) {
        out.len = 0;
        let corners = &self.corners[..self.len];
        let Some(first) = corners.first() else { return };
        let d_first = cutting::dot4(*plane, first.clip);
        let (mut from, mut d_from) = (first, d_first);
        for i in 1..=corners.len() {
            let (to, d_to) = match corners.get(i) {
                Some(to) => (to, cutting::dot4(*plane, to.clip)),
                None => (first, d_first),
            };
            if d_from >= 0.0 {
                out.push(from);
            }
            // The edge crosses the plane: add the crossing point.
            if (d_from >= 0.0) != (d_to >= 0.0) {
                // `from + (to - from) * t`. (The two ways round of the product: see the
                // top of `cutting.rs`.)
                let t = div(d_from, sub(d_from, d_to));
                let ahead = |from: f32, to: f32| add(from, mul(sub(to, from), t));
                let share = |from: f32, to: f32| add(from, mul(t, sub(to, from)));
                let (f, g) = (&from.extra, &to.extra);
                out.push(&Point {
                    clip: Vec4::new(
                        ahead(from.clip.x, to.clip.x),
                        ahead(from.clip.y, to.clip.y),
                        ahead(from.clip.z, to.clip.z),
                        ahead(from.clip.w, to.clip.w),
                    ),
                    extra: [
                        ahead(f[0], g[0]),
                        ahead(f[1], g[1]),
                        share(f[2], g[2]),
                        share(f[3], g[3]),
                        share(f[4], g[4]),
                    ],
                });
            }
            (from, d_from) = (to, d_to);
        }
    }

    /// [`Polygon::cut`] in place, for code that runs a few times a frame (shadows).
    fn cut_apart(&mut self, plane: Plane) {
        let whole = *self;
        whole.cut(&plane, self);
    }

    #[optimize(speed)]
    fn push(&mut self, corner: &Point) {
        if self.len < self.corners.len() {
            self.corners[self.len] = *corner;
            self.len += 1;
        }
    }
}

// (After everything else in the file, so that no line above it moved when it was added:
// panic messages carry line numbers.)
impl Mesh {
    /// The ball that holds every corner: its centre in the mesh's own space, and its
    /// radius. What the view and the draw distance (`draw_distance.rs`) measure a mesh by.
    #[inline]
    pub fn ball(&self) -> (Vec3, f32) {
        (self.centre, self.radius)
    }

    /// The lowest and the highest corner of the box that holds every corner of the
    /// mesh, in the mesh's own space. Worked out each time it is asked for: what an
    /// [`Occluder`](crate::Occluder) made from its mesh is measured by, once.
    #[inline]
    pub fn corner_box(&self) -> (Vec3, Vec3) {
        if self.positions.is_empty() {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        self.positions.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(low, high), corner| (low.min(*corner), high.max(*corner)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: [f32; 3], b: [f32; 3]) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-3)
    }

    #[test]
    fn a_moving_textures_offset_stays_within_one_turn() {
        assert_eq!(wrapped(0.25), 0.25);
        assert_eq!(wrapped(1.25), 0.25);
        assert_eq!(wrapped(-0.25), 0.75);
        assert_eq!(wrapped(3.0), 0.0);
        assert_eq!(wrapped(-1e-12), 0.0);
        assert!((0.0..1.0).contains(&wrapped(-7.3)));
    }

    #[test]
    fn fog_begins_at_start_and_is_complete_at_end() {
        let fog = Fog::new(Color(1, 2, 3), 10.0, 30.0).for_gs();
        assert_eq!(fog.color, [1, 2, 3]);
        assert_eq!((fog.at(0.0), fog.at(10.0)), (255, 255));
        assert_eq!((fog.at(30.0), fog.at(500.0)), (0, 0));
        assert!((126..=128).contains(&fog.at(20.0)));
        assert!(fog.at(12.0) > fog.at(18.0));
    }

    /// The ball rounds outwards: rounding must not leave the farthest corner outside.
    #[test]
    fn the_ball_holds_every_corner() {
        for size in [0.1f32, 1.0, 3.3, 16.0, 511.7] {
            let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, z)| Vec3::new(x * size + 0.7, 0.0, z * size - 5.0));
            let mesh = Mesh::new(corners.to_vec(), alloc::vec![[0, 2, 1], [0, 3, 2]]);
            for corner in corners {
                let distance = corner.distance(mesh.centre);
                assert!(mesh.radius > distance, "{size}");
                assert!(mesh.radius < distance * 1.00001, "{size}");
            }
        }
    }

    #[test]
    fn a_mesh_is_repeated_at_each_place() {
        let cube = Mesh::cube(1.0).with_uvs(alloc::vec![Vec2::new(0.25, 0.75); 8]);
        let places = [
            Transform::from_xyz(10.0, 0.0, 0.0),
            Transform::from_xyz(0.0, 0.0, -4.0)
                .with_rotation(bevy_math::Quat::from_rotation_y(
                    core::f32::consts::FRAC_PI_2,
                ))
                .with_scale(Vec3::splat(2.0)),
        ];
        let both = cube.repeated(&places);
        assert_eq!((both.positions.len(), both.triangle_count()), (16, 24));
        // The second copy's triangles name the second copy's positions.
        assert!(both.triangles[12..].iter().flatten().all(|&i| i >= 8));
        assert_eq!(both.uvs.len(), 16);
        // The first copy is the cube moved; the second is turned and twice the size.
        assert!(near(both.positions[0].to_array(), [9.5, -0.5, -0.5]));
        let far = both.positions[8..]
            .iter()
            .map(|p| p.x.abs())
            .fold(0.0, f32::max);
        assert!((far - 1.0).abs() < 1e-4);
        // A face of the turned copy faces the turned way, and still outwards.
        let (first, turned) = (both.normals[0], both.normals[12]);
        assert!(near(first.to_array(), [1.0, 0.0, 0.0]));
        assert!(near(turned.to_array(), [0.0, 0.0, -1.0]));
        // The ball holds both copies.
        assert!(both.radius > 5.0);
    }

    #[test]
    fn sky_from_above_ground_from_below_half_of_each_on_a_wall() {
        let lights = coloured_lights(
            &Ambient::new(Color(0, 0, 255), Color(255, 0, 0)),
            core::iter::empty(),
        );
        assert!(near(light_on(&lights, Vec3::Y), [0.0, 0.0, 1.0]));
        assert!(near(light_on(&lights, Vec3::NEG_Y), [1.0, 0.0, 0.0]));
        assert!(near(light_on(&lights, Vec3::X), [0.5, 0.0, 0.5]));
    }

    #[test]
    fn a_sun_lights_only_the_side_that_faces_it() {
        // Shining along −x: it comes from +x.
        let sun = Sun {
            color: Color(255, 128, 0),
            brightness: 2.0,
        };
        let lights = coloured_lights(
            &Ambient::flat(Color(0, 0, 0)),
            [(sun, Vec3::NEG_X * 3.0)].into_iter(),
        );
        assert!(near(
            light_on(&lights, Vec3::X),
            [2.0, 2.0 * 128.0 / 255.0, 0.0]
        ));
        assert!(near(light_on(&lights, Vec3::NEG_X), [0.0; 3]));
        assert!(near(light_on(&lights, Vec3::Y), [0.0; 3]));
    }

    #[test]
    fn the_three_brightest_suns_are_kept() {
        let sun = |brightness: f32| Sun {
            color: Color(255, 255, 255),
            brightness,
        };
        let lights = coloured_lights(
            &Ambient::flat(Color(0, 0, 0)),
            [0.2, 0.9, 0.1, 0.5, 0.7]
                .into_iter()
                .map(|b| (sun(b), Vec3::NEG_Y)),
        );
        let mut kept = lights.colors.map(|c| c[0]);
        kept.sort_by(f32::total_cmp);
        assert!(near(kept, [0.5, 0.7, 0.9]));
    }

    #[test]
    fn lights_follow_a_mesh_into_its_own_space() {
        // A mesh turned a quarter turn about y and scaled by 2: its +x is the world's −z.
        let lights = coloured_lights(
            &Ambient::flat(Color(0, 0, 0)),
            [(Sun::new(Color(255, 255, 255)), Vec3::Z)].into_iter(),
        );
        let turn = Mat3::from_rotation_y(core::f32::consts::FRAC_PI_2) * 2.0;
        let there = lights_in_model(&lights, turn.inverse());
        // The light comes from the world's −z, which is the mesh's +x.
        assert!(near(there.towards[0], [1.0, 0.0, 0.0]));
        assert!(near(there.up, [0.0, 1.0, 0.0]));
    }
}
