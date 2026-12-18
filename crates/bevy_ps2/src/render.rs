//! Rendering: 3D meshes first (see [`crate::render3d`]), then 2D on top: quads (filled
//! rectangles), sprites (textures) and text.
//!
//! Every frame the [`draw`] system collects all entities that have a `Transform` and one of
//! [`Quad`], [`Sprite`] or [`Text`], sorts them by `translation.z` (higher is on top) and
//! sends them to the graphics chip. All three are centred on the entity's position.
use crate::Color;
use crate::render3d::{Ambient, BlobShadow, Camera3d, Light, Mesh3d, Meshes, Shadow, Sky, Sun};
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::{Font, Packet, Screen, Texture};
use ps2_rt::time;

/// A filled rectangle.
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Quad {
    /// Width and height in pixels.
    pub size: Vec2,
    pub color: Color,
}

/// A texture loaded with [`Display::load_texture`] or [`Display::load_image`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TextureId(usize);

/// A textured rectangle, blended over what is behind it by the texture's alpha.
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Sprite {
    pub texture: TextureId,
    /// Width and height on screen, in pixels. The texture is stretched to fit, without smoothing.
    pub size: Vec2,
    /// Part of the texture to show, as (left, top, right, bottom) in texels; `None` = all of it.
    pub region: Option<(u32, u32, u32, u32)>,
    /// Multiplies the texture's colour: white leaves it unchanged, darker colours darken it.
    pub tint: Color,
    /// 255 = as opaque as the texture says, 0 = invisible.
    pub opacity: u8,
}

impl Sprite {
    /// The whole texture at `size` pixels, untinted.
    pub fn new(texture: TextureId, size: Vec2) -> Self {
        Sprite {
            texture,
            size,
            region: None,
            tint: ps2_gs::Rgb(255, 255, 255),
            opacity: 255,
        }
    }
}

/// Text in the built-in font (capitals, digits, punctuation; see `ps2_gs::font`).
#[derive(Component, Clone)]
#[require(Transform)]
pub struct Text {
    pub text: String,
    /// Each character is `8 * scale` pixels wide and tall.
    pub scale: i32,
    pub color: Color,
}

impl Text {
    pub fn new(text: impl Into<String>, scale: i32, color: Color) -> Self {
        Text {
            text: text.into(),
            scale,
            color,
        }
    }
}

/// The colour the screen is cleared to before each frame.
#[derive(Resource, Clone, Copy)]
pub struct ClearColor(pub Color);

impl Default for ClearColor {
    fn default() -> Self {
        ClearColor(ps2_gs::Rgb(0, 0, 0))
    }
}

/// The screen, its textures and the packet being built for the current frame.
#[derive(Resource)]
pub struct Display {
    pub screen: Screen,
    packet: Packet,
    font: Font,
    /// The vector unit, once 3D is in use; `None` if it is not used or did not respond.
    vu1: Option<ps2_gs::vu1::Vu1>,
    /// Whether 3D on the vector unit has been tried yet.
    vu1_tried: bool,
    /// Each texture with the size of the picture in it (which can be smaller than the
    /// texture, whose sides must be powers of two).
    textures: Vec<(Texture, u32, u32)>,
}

impl Display {
    pub(crate) fn new() -> Self {
        let mut screen = Screen::init();
        let font = Font::load(&mut screen);
        screen.keep_textures();
        Display {
            screen,
            packet: Packet::new(),
            font,
            vu1: None,
            vu1_tried: false,
            textures: Vec::new(),
        }
    }

    /// Copies an image into video memory for use by [`Sprite`]s.
    ///
    /// `pixels` holds `width * height` pixels row by row, each `0xAABBGGRR` with alpha
    /// 0x80 = opaque and 0 = transparent. Width and height must be powers of two up to 256.
    /// Video memory is limited (about 1.4 MB for textures); running out panics.
    /// (A PC or web build started with more, for experiments, has more: see
    /// [`Display::video_memory_kb`].)
    pub fn load_texture(&mut self, width: u32, height: u32, pixels: &[u32]) -> TextureId {
        self.textures
            .push((self.screen.upload(width, height, pixels), width, height));
        TextureId(self.textures.len() - 1)
    }

    /// Copies a decoded image into video memory for use by [`Sprite`]s and meshes. The image
    /// may have any size up to 512x512; it is padded to power-of-two sides, and sprites show
    /// only the picture itself.
    ///
    /// An image with at most 256 different colours becomes an 8-bit palette texture, which
    /// takes a quarter of the video memory; `tools/img2qoi.py` reduces pictures to that.
    pub fn load_image(&mut self, image: &ps2_image::Image) -> TextureId {
        let padded = image.padded_to_power_of_two();
        // At most 256 colours: store it as an 8-bit palette texture, a quarter of the size.
        let texture = match padded.indexed() {
            Some((indices, palette)) => {
                self.screen
                    .upload_indexed(padded.width, padded.height, &indices, &palette)
            }
            None => self
                .screen
                .upload(padded.width, padded.height, &padded.pixels),
        };
        self.textures.push((texture, image.width, image.height));
        TextureId(self.textures.len() - 1)
    }

    /// Reads a QOI image file (for example `host:hero.qoi` or `mass:/art/hero.qoi`) and loads
    /// it as a texture. Convert images to QOI with `tools/img2qoi.py`.
    pub fn load_image_file(&mut self, path: &str) -> Result<TextureId, ImageError> {
        let file = ps2_rt::fs::read(path).map_err(ImageError::File)?;
        let image = ps2_image::Image::from_qoi(&file).map_err(ImageError::Format)?;
        Ok(self.load_image(&image))
    }

    /// Loads one of the game's picture files (QOI) by name; see `ps2_rt::fs::asset`.
    pub fn load_image_asset(&mut self, name: &str) -> Result<TextureId, ImageError> {
        let file = ps2_rt::fs::asset(name).map_err(ImageError::File)?;
        let image = ps2_image::Image::from_qoi(&file).map_err(ImageError::Format)?;
        Ok(self.load_image(&image))
    }

    /// Width and height in pixels of the picture in a texture.
    pub fn texture_size(&self, texture: TextureId) -> (u32, u32) {
        let (_, width, height) = self.textures[texture.0];
        (width, height)
    }

    /// Whether 3D vertex work is running on the vector unit (false: on the main CPU).
    pub fn uses_vu1(&self) -> bool {
        self.vu1.is_some()
    }

    /// Kilobytes of video memory still free for textures.
    pub fn free_texture_kb(&self) -> u32 {
        self.screen.free_texture_blocks() / 4
    }

    /// Kilobytes of video memory there are in all, the screen's own buffers included:
    /// 4096 on a console. More only on a PC or the web, when the program was started with
    /// more for an experiment (`PS2_VRAM_MB`, `?vram=`, or `vram_mb` in the game's
    /// Cargo.toml); what fits then may not fit on a console.
    pub fn video_memory_kb(&self) -> u32 {
        self.screen.video_memory_blocks() / 4
    }
}

/// Why [`Display::load_image_file`] failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageError {
    /// The file could not be read.
    File(ps2_rt::fs::Error),
    /// The file is not a usable QOI image.
    Format(ps2_image::Error),
}

/// Timing and counts of the previous frame, for on-screen meters and tests.
#[derive(Resource, Default, Clone, Copy)]
pub struct FrameStats {
    /// Frames presented so far.
    pub frame: u32,
    /// Microseconds of work (all systems + drawing) in the last frame, not counting the
    /// wait for the vertical blank. Must stay under the frame period to hold full frame rate.
    /// Only meaningful on the PS2: a PC is far faster.
    pub work_micros: u32,
    /// Microseconds from the previous vertical blank to the last one: the real frame period.
    pub period_micros: u32,
    /// Quads drawn in the last frame.
    pub quads: u32,
    /// Sprites drawn in the last frame.
    pub sprites: u32,
    /// Text entities drawn in the last frame.
    pub texts: u32,
    /// 3D triangles handed to the graphics hardware in the last frame: every triangle
    /// of each mesh in view (the vector unit drops the ones facing away or outside), plus
    /// the pieces the CPU cut from triangles that cross the edge of the view.
    pub triangles: u32,
    /// Microseconds the last frame spent drawing 3D, and drawing 2D (both part of `work_micros`).
    pub draw_3d_micros: u32,
    pub draw_2d_micros: u32,
    /// Where the last frame's time went, in more detail: for finding what to speed up.
    pub profile: Profile,
    /// Cycle counter when the last frame was presented.
    presented_at: u32,
    /// Cycle counter at the start of this frame's `PreUpdate` and `PostUpdate`.
    stamps: [u32; 2],
}

/// Microseconds of the last frame by what was being done (console timings; a PC is far
/// faster). The first is everything before drawing: the game's systems, animation, bones
/// and passing transforms down to children. The rest add up to `draw_3d_micros`.
#[derive(Clone, Copy, Default, Debug)]
pub struct Profile {
    /// Game systems, animation, bones, transform propagation: all of the frame before drawing.
    pub systems_micros: u32,
    /// That time in three parts: from the start of the frame to the start of `PreUpdate`
    /// (the clock, the controller, Bevy's own bookkeeping); from there to the start of
    /// `PostUpdate` (the game's systems, fixed-step schedules, state changes); and from
    /// there to the start of drawing (animation, passing transforms down, bones).
    pub early_micros: u32,
    pub update_micros: u32,
    pub late_micros: u32,
    /// Listing what there is to draw and where.
    pub collect_micros: u32,
    /// Meshes cut on the CPU at the edge of the view, and how many there were.
    pub cpu_micros: u32,
    pub cpu_meshes: u32,
    /// Why those meshes were on the CPU: they reached the near plane; they were mirrored
    /// (a negative scale); or they reached the sides of what the graphics chip can draw.
    pub cpu_reasons: [u32; 3],
    /// Handing meshes to the vector unit, and how many there were.
    pub vu1_queue_micros: u32,
    pub vu1_meshes: u32,
    /// Sending the queue and waiting for the vector unit and the graphics chip to finish.
    pub vu1_wait_micros: u32,
    /// Meshes skipped because they were out of view.
    pub culled_meshes: u32,
}

/// Notes when `PreUpdate` starts, for [`Profile`].
pub(crate) fn stamp_pre_update(mut stats: ResMut<FrameStats>) {
    stats.stamps[0] = time::cycles();
}

/// Notes when `PostUpdate` starts, for [`Profile`].
pub(crate) fn stamp_post_update(mut stats: ResMut<FrameStats>) {
    stats.stamps[1] = time::cycles();
}

/// One thing to draw, with everything needed to draw it.
pub(crate) enum Item {
    Quad {
        rect: (i32, i32, i32, i32),
        color: Color,
    },
    Sprite {
        rect: (i32, i32, i32, i32),
        sprite: Sprite,
    },
    /// The text itself is looked up again when drawing, to avoid copying strings every frame.
    Text { entity: Entity, x: i32, y: i32 },
}

/// Send the packet before it grows past this many quadwords (it is sent whole each time).
pub(crate) const PACKET_LIMIT: usize = 30_000;

/// Builds and sends the frame: clear, then everything from back to front.
pub(crate) fn draw(
    mut display: ResMut<Display>,
    clear: Res<ClearColor>,
    quads: Query<(&Quad, &Transform)>,
    sprites: Query<(&Sprite, &Transform)>,
    texts: Query<(Entity, &Text, &Transform)>,
    cameras: Query<(&Camera3d, &GlobalTransform)>,
    objects: Query<(Entity, &Mesh3d, &GlobalTransform)>,
    skins: Query<&crate::skin::Skin>,
    mut objects_3d: Local<Vec<(Mesh3d, GlobalTransform, Entity)>>,
    mut meshes: ResMut<Meshes>,
    (light, ambient, suns, sky): (
        Res<Light>,
        Option<Res<Ambient>>,
        Query<(&Sun, &GlobalTransform)>,
        Option<Res<Sky>>,
    ),
    (blobs, scenes, mut shadows): (
        Query<(&BlobShadow, &GlobalTransform)>,
        Res<crate::scene::Scenes>,
        Local<Vec<Shadow>>,
    ),
    mut stats: ResMut<FrameStats>,
    mut order: Local<Vec<(f32, Item)>>,
    mut clip_space: Local<Vec<bevy_math::Vec4>>,
    mut outside: Local<Vec<u8>>,
) {
    let Display {
        screen,
        packet,
        font,
        textures,
        vu1,
        vu1_tried,
    } = &mut *display;
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    // Bevy: origin at the centre, y up. Screen: origin top-left, y down.
    let rect = |t: &Transform, size: Vec2| {
        let (w, h) = (size.x * t.scale.x, size.y * t.scale.y);
        let x0 = (half_w + t.translation.x - w / 2.0) as i32;
        let y0 = (half_h - t.translation.y - h / 2.0) as i32;
        (x0, y0, x0 + w as i32, y0 + h as i32)
    };

    order.clear();
    for (quad, t) in &quads {
        order.push((
            t.translation.z,
            Item::Quad {
                rect: rect(t, quad.size),
                color: quad.color,
            },
        ));
    }
    for (sprite, t) in &sprites {
        order.push((
            t.translation.z,
            Item::Sprite {
                rect: rect(t, sprite.size),
                sprite: *sprite,
            },
        ));
    }
    for (entity, text, t) in &texts {
        let (w, h) = Font::measure(&text.text, text.scale);
        let (x, y, _, _) = rect(t, Vec2::new(w as f32, h as f32));
        order.push((t.translation.z, Item::Text { entity, x, y }));
    }
    stats.quads = quads.iter().len() as u32;
    stats.sprites = sprites.iter().len() as u32;
    stats.texts = texts.iter().len() as u32;
    // Stable sort: things with the same z keep their order.
    order.sort_by(|a, b| a.0.total_cmp(&b.0));

    // The first camera, if there is one, turns 3D on; that needs a depth buffer.
    let camera = cameras
        .iter()
        .next()
        .map(|(lens, at)| (*lens, at.compute_transform()));
    if camera.is_some() && !screen.has_depth() {
        screen.enable_depth();
    }
    if camera.is_some() && !*vu1_tried {
        *vu1_tried = true;
        *vu1 = ps2_gs::vu1::Vu1::new();
        if vu1.is_none() {
            ps2_rt::println!("VU1 did not respond: 3D runs on the main CPU");
        }
    }
    screen.clear(packet, clear.0);
    let started_3d = time::cycles();
    let (frame, pre, post) = (stats.presented_at, stats.stamps[0], stats.stamps[1]);
    let mut profile = Profile {
        systems_micros: time::micros(started_3d.wrapping_sub(frame)),
        early_micros: time::micros(pre.wrapping_sub(frame)),
        update_micros: time::micros(post.wrapping_sub(pre)),
        late_micros: time::micros(started_3d.wrapping_sub(post)),
        ..Profile::default()
    };
    stats.triangles = match camera {
        Some(camera) => {
            let camera = &camera;
            if let Some(sky) = sky.as_deref() {
                crate::render3d::draw_sky(screen, packet, sky, &camera.0, &camera.1);
            }
            objects_3d.clear();
            objects_3d.extend(
                objects
                    .iter()
                    .map(|(entity, mesh, at)| (*mesh, *at, entity)),
            );
            // Coloured lights, if the game has asked for them: each sun shines along its
            // entity's own −z axis.
            let coloured = ambient.as_deref().map(|ambient| {
                crate::render3d::coloured_lights(
                    ambient,
                    suns.iter()
                        .map(|(sun, at)| (*sun, at.affine().matrix3 * bevy_math::Vec3A::NEG_Z))
                        .map(|(sun, direction)| (sun, direction.into())),
                )
            });
            // Shadows: where the ground is under each entity that has one.
            shadows.clear();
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
                });
            }
            profile.collect_micros = time::micros(time::cycles().wrapping_sub(started_3d));
            let texture_of = |id: TextureId| textures[id.0].0;
            crate::render3d::draw_meshes(
                screen,
                packet,
                vu1,
                (&camera.0, &camera.1),
                &mut meshes,
                &texture_of,
                &light,
                coloured.as_ref(),
                &shadows,
                &mut objects_3d,
                &|entity| {
                    skins.get(entity).ok().map(|skin| {
                        let (centre, radius) = skin.ball();
                        (skin.corners(), centre, radius)
                    })
                },
                &mut clip_space,
                &mut outside,
                &mut profile,
            )
        }
        None => 0,
    };
    let started_2d = time::cycles();
    stats.draw_3d_micros = time::micros(started_2d.wrapping_sub(started_3d));
    stats.profile = profile;
    for (_, item) in order.iter() {
        match item {
            Item::Quad { rect, color } => {
                screen.rect(packet, rect.0, rect.1, rect.2, rect.3, *color)
            }
            Item::Sprite { rect, sprite } => {
                let (texture, width, height) = &textures[sprite.texture.0];
                let region = sprite.region.unwrap_or((0, 0, *width, *height));
                // The GS treats 128 as "unchanged"; our colours treat 255 as that.
                let half = |v: u8| v / 2 + (v & 1);
                let tint = ps2_gs::Rgb(
                    half(sprite.tint.0),
                    half(sprite.tint.1),
                    half(sprite.tint.2),
                );
                screen.sprite(packet, texture, *rect, region, tint, half(sprite.opacity));
            }
            Item::Text { entity, x, y } => {
                if let Ok((_, text, _)) = texts.get(*entity) {
                    font.draw(screen, packet, &text.text, *x, *y, text.scale, text.color);
                }
            }
        }
        if packet.quadwords() > PACKET_LIMIT {
            packet.send();
        }
    }
    packet.send_and_finish();
    stats.draw_2d_micros = time::micros(time::cycles().wrapping_sub(started_2d));
}

/// Ends the frame: wait for the vertical blank, then put the finished picture on screen.
pub(crate) fn present(mut display: ResMut<Display>, mut stats: ResMut<FrameStats>) {
    let work_done = time::cycles();
    display.screen.wait_vsync();
    display.screen.flip();
    // PC and web: the clock moves one TV frame per frame (see `ps2_rt::time`).
    #[cfg(not(target_arch = "mips64"))]
    time::frame_boundary(if display.screen.height == 512 { 50 } else { 60 });
    let now = time::cycles();
    if stats.frame > 0 {
        stats.work_micros = time::micros(work_done.wrapping_sub(stats.presented_at));
        stats.period_micros = time::micros(now.wrapping_sub(stats.presented_at));
    }
    stats.presented_at = now;
    stats.frame += 1;
}
