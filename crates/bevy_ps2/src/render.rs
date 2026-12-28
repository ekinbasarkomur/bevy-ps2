//! Rendering: 3D meshes first (see [`crate::render3d`]), then 2D on top: quads (filled
//! rectangles), sprites (textures), tile maps and text.
//!
//! Every frame the [`draw`] system collects all entities that have a `Transform` and one of
//! [`Quad`], [`Sprite`], [`TileMap`] or [`Text`], sorts them by `translation.z` (higher is
//! on top) and sends them to the graphics chip. Quads, sprites and text are centred on the
//! entity's position; a tile map starts at it.
//!
//! Where an entity is on screen is its `Transform` (or, for an entity with a parent, its
//! `GlobalTransform`), less the [`Camera2d`]'s position times the entity's [`Parallax`].
use crate::Color;
use crate::camera::{CameraPriority, View};
use crate::options::{Aspect, Clock, DisplaySettings};
use crate::render3d::{Camera3d, Light, Mesh3d, Meshes};
use crate::store::{Store, StoreMark};
use crate::text::{Align, FontId, Metrics, PictureFont, TextStyle, VAlign};
use alloc::string::String;
use alloc::vec::Vec;
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::prelude::*;
use bevy_math::{Vec2, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use ps2_gs::{Font, Packet, Screen, Texture};
use ps2_rt::time;

/// A filled rectangle. Solid; with a [`Blend`] beside it, its colour is added to or
/// taken away from what is behind it instead.
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Quad {
    /// Width and height in pixels.
    pub size: Vec2,
    /// The colour it is filled with.
    pub color: Color,
}

/// How something is mixed with what is already drawn behind it. Put it on an entity
/// next to its [`Quad`], [`Sprite`] or [`Mesh3d`]; an entity without it is drawn as it
/// always was ([`Blend::Over`]).
///
/// "Source" below is what is being drawn: a quad's colour, a sprite's texel times its
/// tint, a mesh's lit and textured colour. Its alpha is 1 for a quad, the texture's
/// alpha times the opacity for a sprite or a mesh.
///
/// The arithmetic of `Add` and `Subtract` was measured on a console (`examples/blends`):
/// a PC draws them as the graphics chip does (see `docs/effects.md`).
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Blend {
    /// The usual: the source covers what is behind it, by its alpha.
    #[default]
    Over,
    /// The source, times its alpha, is added to what is behind it: light on top of
    /// light. Black adds nothing; a channel stops at full brightness. For glows, fire,
    /// sparks, beams.
    Add,
    /// The source, times its alpha, is taken away from what is behind it. Black takes
    /// nothing; a channel stops at zero. For dark smoke, shade, ink.
    Subtract,
}

impl Blend {
    /// The graphics chip's ALPHA register for this mode.
    pub(crate) fn register(self) -> u64 {
        match self {
            Blend::Over => ps2_gs::regs::ALPHA_SOURCE_OVER,
            Blend::Add => ps2_gs::regs::ALPHA_ADD,
            Blend::Subtract => ps2_gs::regs::ALPHA_SUBTRACT,
        }
    }
}

/// A texture loaded with [`Display::load_texture`] or [`Display::load_image`].
///
/// Once the texture has been unloaded ([`Display::unload_since`]) the id is stale:
/// whatever still uses it is not drawn, and the id never comes to mean another texture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TextureId(pub(crate) u32);

impl TextureId {
    /// A handle that names no texture, for tests of code that only passes handles on.
    #[cfg(test)]
    pub(crate) fn for_tests(number: u32) -> Self {
        TextureId(number)
    }
}

/// Mirrors the [`Sprite`] on the same entity inside its rectangle: `x` left to right,
/// `y` top to bottom. One picture of a character facing right is then enough for both ways.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Flip {
    /// Mirrored left to right.
    pub x: bool,
    /// Mirrored top to bottom.
    pub y: bool,
}

impl Flip {
    /// Mirrored left to right.
    pub const X: Flip = Flip { x: true, y: false };
    /// Mirrored top to bottom.
    pub const Y: Flip = Flip { x: false, y: true };
}

/// The point of the 2D world that is at the centre of the screen. Moving it scrolls
/// everything 2D: quads, sprites, tile maps and text. The default, (0, 0), is the plain
/// screen. Keep it on whole pixels, or what is drawn is moved by the nearest whole pixel.
#[derive(Resource, Clone, Copy, PartialEq, Debug, Default)]
pub struct Camera2d {
    /// The point of the 2D world at the centre of the screen, in pixels. (0, 0) by default.
    pub position: Vec2,
}

/// How much of the [`Camera2d`]'s movement an entity follows, left-right and up-down.
/// Without this component an entity is part of the world: it moves across the screen as
/// fast as the camera moves (1, 1). With (0, 0) it stays where it is on the screen, as a
/// score does; with something in between it moves more slowly, as far-off hills do.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub struct Parallax(pub Vec2);

impl Parallax {
    /// Stays put on the screen whatever the camera does: for scores, meters and menus.
    pub const FIXED: Parallax = Parallax(Vec2::ZERO);
}

/// A textured rectangle, blended over what is behind it by the texture's alpha (or, with
/// a [`Blend`] beside it, added to it or taken away from it).
#[derive(Component, Clone, Copy)]
#[require(Transform)]
pub struct Sprite {
    /// The picture it shows.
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
    /// The characters to show.
    pub text: String,
    /// Each character is `8 * scale` pixels wide and tall.
    pub scale: i32,
    /// The colour of the characters.
    pub color: Color,
}

impl Text {
    /// This text, with characters of `8 * scale` pixels, in this colour.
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
    /// The screen: its size, its TV system and its two buffers.
    pub screen: Screen,
    packet: Packet,
    font: Font,
    /// The vector unit, once 3D is in use; `None` if it is not used or did not respond.
    vu1: Option<ps2_gs::vu1::Vu1>,
    /// Whether 3D on the vector unit has been tried yet.
    vu1_tried: bool,
    /// Each texture with the size of the picture in it (which can be smaller than the
    /// texture, whose sides must be powers of two).
    textures: Store<(Texture, u32, u32)>,
    /// Fonts made from pictures; see [`Display::load_font`].
    fonts: Store<PictureFont>,
    /// The shape of the TV the picture is drawn for.
    aspect: Aspect,
    /// What the game's `Time` follows.
    clock: Clock,
    /// What the emitters have listed for this frame; empty in a game without one.
    /// (Here, and not a resource of its own: one more parameter of the drawing system
    /// makes every game larger.)
    pub(crate) particles: crate::particles::Queue,
    /// What the other opt-in pieces have listed for this frame, 3D and 2D; empty in a
    /// game without them. (Here for the same reason.)
    pub(crate) extra: crate::render3d::Extra3d,
    pub(crate) flat: Extra2d,
    /// What the game had decided about the screen when it was opened, if anything.
    pub(crate) asked: Option<DisplaySettings>,
}

/// The textures and fonts a [`Display`] held at some moment, and the video memory they
/// took; see [`Display::mark`].
#[derive(Clone, Copy, Debug)]
pub struct DisplayMark {
    textures: StoreMark,
    fonts: StoreMark,
    video: ps2_gs::TextureMark,
}

impl Display {
    pub(crate) fn new(settings: DisplaySettings) -> Self {
        let mut screen = match settings.region {
            Some(region) => Screen::init_in(region),
            None => Screen::init(),
        };
        #[cfg(not(target_arch = "mips64"))]
        ps2_gs::host::set_wide(settings.aspect == Aspect::Wide);
        let font = Font::load(&mut screen);
        screen.keep_textures();
        Display {
            aspect: settings.aspect,
            clock: settings.clock,
            screen,
            packet: Packet::new(),
            font,
            vu1: None,
            vu1_tried: false,
            textures: Store::default(),
            fonts: Store::default(),
            particles: Default::default(),
            extra: Default::default(),
            flat: Default::default(),
            asked: None,
        }
    }

    /// Pictures a second, which is also updates of the game a second: 50 on a PAL
    /// screen, 60 on an NTSC one.
    pub fn hz(&self) -> u32 {
        self.screen.region.hz()
    }

    /// What the game's `Time` follows, as chosen in [`DisplaySettings`].
    pub fn clock(&self) -> Clock {
        self.clock
    }

    /// The shape of the TV the picture is drawn for.
    pub fn aspect(&self) -> Aspect {
        self.aspect
    }

    /// Draws for a TV of another shape from the next frame on: what a "wide screen"
    /// line in a game's options does. The 3D camera sees more or less to the sides; the
    /// window of a PC and the web page change shape as a TV's setting would. Nothing 2D
    /// moves: see [`Aspect::squeeze`].
    pub fn set_aspect(&mut self, aspect: Aspect) {
        self.aspect = aspect;
        #[cfg(not(target_arch = "mips64"))]
        ps2_gs::host::set_wide(aspect == Aspect::Wide);
    }

    /// Copies an image into video memory for use by [`Sprite`]s.
    ///
    /// `pixels` holds `width * height` pixels row by row, each `0xAABBGGRR` with alpha
    /// 0x80 = opaque and 0 = transparent. Width and height must be powers of two up to 256.
    /// Video memory is limited (about 1.4 MB for textures); running out panics.
    /// (A PC or web build started with more, for experiments, has more: see
    /// [`Display::video_memory_kb`].)
    pub fn load_texture(&mut self, width: u32, height: u32, pixels: &[u32]) -> TextureId {
        let texture = self.screen.upload(width, height, pixels);
        TextureId(self.textures.push((texture, width, height)))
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
        TextureId(self.textures.push((texture, image.width, image.height)))
    }

    /// The second half of [`Display::load_image`] for a picture whose palette was found
    /// piece by piece while streaming: `size` is the picture's, `canvas` the texture's
    /// (powers of two).
    pub(crate) fn load_indexed(
        &mut self,
        size: (u32, u32),
        canvas: (u32, u32),
        found: &ps2_image::Indexer,
    ) -> TextureId {
        let texture =
            self.screen
                .upload_indexed(canvas.0, canvas.1, &found.indices, &found.palette);
        TextureId(self.textures.push((texture, size.0, size.1)))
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

    /// Width and height in pixels of the picture in a texture ((0, 0) for one that has
    /// been unloaded).
    pub fn texture_size(&self, texture: TextureId) -> (u32, u32) {
        self.textures
            .get(texture.0)
            .map_or((0, 0), |&(_, width, height)| (width, height))
    }

    /// Whether the texture is still loaded.
    pub fn has_texture(&self, texture: TextureId) -> bool {
        self.textures.get(texture.0).is_some()
    }

    /// Notes which textures and fonts are loaded now. [`Display::unload_since`] later
    /// unloads everything loaded after this moment and gives its video memory back.
    pub fn mark(&self) -> DisplayMark {
        DisplayMark {
            textures: self.textures.mark(),
            fonts: self.fonts.mark(),
            video: self.screen.texture_mark(),
        }
    }

    /// Unloads every texture and font loaded since `mark` was taken; their video memory
    /// is free again at once. Textures are stacked in video memory, so this is the one
    /// way to unload: everything after a moment, never one from the middle. Load what
    /// stays for the whole game first, take a mark, then load what comes and goes.
    ///
    /// The [`TextureId`]s and [`FontId`]s of what was unloaded are stale: a sprite, mesh
    /// or tile map that still has one is not drawn, text falls back to the built-in font,
    /// and the ids are never given to anything loaded later.
    pub fn unload_since(&mut self, mark: DisplayMark) {
        self.textures.unload_since(mark.textures);
        self.fonts.unload_since(mark.fonts);
        self.screen.free_textures_since(mark.video);
    }

    /// For streaming (see [`crate::Tiles`]): from now on textures can be given back one
    /// at a time, and while `reuse` is on a new one takes a freed number.
    pub(crate) fn stream(&mut self, reuse: bool) {
        self.textures.begin_later();
        self.textures.set_reuse(reuse);
    }

    /// Gives back one texture loaded while streaming: its id is stale from now on. Its
    /// video memory is in a stretch of its own, emptied by whoever made the stretch.
    pub(crate) fn free_texture(&mut self, texture: TextureId) {
        if let Some(&entry) = self.textures.get(texture.0) {
            self.textures.free(texture.0, entry);
        }
    }

    /// Takes `kb` kilobytes of video memory off the stack for good, as a stretch that
    /// [`Display::set_texture_stretch`] fills: its first block and its end.
    pub(crate) fn reserve_texture_stretch(&mut self, kb: u32) -> (u32, u32) {
        let blocks = kb * 4;
        let start = self.screen.reserve_texture_blocks(blocks);
        (start, start + blocks)
    }

    /// Textures loaded from now on go into this stretch (its next free block and its
    /// end), or onto the stack again with `None`. Returns the stretch as it was.
    pub(crate) fn set_texture_stretch(
        &mut self,
        stretch: Option<(u32, u32)>,
    ) -> Option<(u32, u32)> {
        let before = self.screen.texture_arena();
        self.screen.set_texture_arena(stretch);
        before
    }

    /// Makes a font from a texture that holds the characters from space to `~` (ASCII
    /// 32 to 126) in a grid: sixteen to a row, six rows, row by row, each in a cell of
    /// `cell` texels (width, height) with the character at the left of its cell.
    /// `widths` says how far each character moves the pen, in texels, in the same order.
    /// Use it with [`TextStyle::font`]. White characters take the text's colour.
    pub fn load_font(
        &mut self,
        texture: TextureId,
        cell: (u32, u32),
        widths: &[u8; crate::text::FONT_GLYPHS],
    ) -> FontId {
        let (width, height) = self.texture_size(texture);
        assert!(
            cell.0 * crate::text::FONT_COLUMNS <= width && cell.1 * 6 <= height,
            "a font's picture holds 16 by 6 cells"
        );
        FontId(self.fonts.push(PictureFont {
            texture,
            cell,
            widths: *widths,
        }))
    }

    /// Loads a picture as a texture and makes a font from it as [`Display::load_font`]
    /// does, measuring the widths from the picture: each character is as wide as its
    /// drawing plus one texel, and the space half a cell.
    pub fn load_font_image(&mut self, image: &ps2_image::Image, cell: (u32, u32)) -> FontId {
        let widths = crate::text::measure_glyphs(&image.pixels, image.width, cell);
        let texture = self.load_image(image);
        self.load_font(texture, cell, &widths)
    }

    /// Width and height in pixels that `text` takes at `scale` when drawn with `style`:
    /// the widest line, and all lines together. (For plain text pass
    /// `&TextStyle::default()`.)
    pub fn measure_text(&self, text: &str, scale: i32, style: &TextStyle) -> (i32, i32) {
        let font = style.font.and_then(|font| self.fonts.get(font.0));
        Metrics::of(font, scale).measure(text, style.wrap)
    }

    /// What laying text out needs to know about a font at a size.
    pub(crate) fn metrics(&self, font: Option<FontId>, scale: i32) -> Metrics<'_> {
        Metrics::of(font.and_then(|font| self.fonts.get(font.0)), scale)
    }

    /// Whether 3D vertex work is running on the vector unit (false: on the main CPU).
    pub fn uses_vu1(&self) -> bool {
        self.vu1.is_some()
    }

    /// Kilobytes of video memory still free for textures.
    pub fn free_texture_kb(&self) -> u32 {
        self.screen.free_texture_blocks() / 4
    }

    /// The screen, the packet being built and the built-in font, for drawing straight
    /// to the screen once the frame's own drawing is done.
    #[cfg(any(feature = "debug", test))]
    pub(crate) fn debug_parts(&mut self) -> (&Screen, &mut Packet, &Font) {
        (&self.screen, &mut self.packet, &self.font)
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
    /// Tiles of tile maps drawn in the last frame: the ones on screen that are not empty.
    pub tiles: u32,
    /// Particles sent to the graphics chip in the last frame (see `Emitter`).
    pub particles: u32,
    /// 3D triangles handed to the graphics hardware in the last frame: every triangle
    /// of each mesh in view (the vector unit drops the ones facing away or outside), plus
    /// the pieces the CPU cut from triangles that cross the edge of the view.
    pub triangles: u32,
    /// [`Billboard`](crate::Billboard)s drawn in the last frame: the ones in view.
    pub billboards: u32,
    /// Copies of [`Instances`](crate::Instances) handed to the renderer in the last
    /// frame, in view or not (their triangles are counted in `triangles`).
    pub instances: u32,
    /// Entities with a [`Lod`](crate::Lod) that showed a coarser mesh than their
    /// finest in the last frame.
    pub lod_reduced: u32,
    /// Microseconds the last frame spent drawing 3D, and drawing 2D (both part of `work_micros`).
    pub draw_3d_micros: u32,
    /// Microseconds the last frame spent drawing 2D (part of `work_micros`).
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
    /// Microseconds from the start of `PreUpdate` to the start of `PostUpdate`: the game's
    /// systems, fixed-step schedules, state changes.
    pub update_micros: u32,
    /// Microseconds from the start of `PostUpdate` to the start of drawing: animation,
    /// passing transforms down, bones.
    pub late_micros: u32,
    /// Listing what there is to draw and where.
    pub collect_micros: u32,
    /// Meshes cut on the CPU at the edge of the view, and how many there were.
    pub cpu_micros: u32,
    /// How many meshes were cut on the CPU.
    pub cpu_meshes: u32,
    /// Why those meshes were on the CPU: they reached the near plane; they were mirrored
    /// (a negative scale); or they reached the sides of what the graphics chip can draw.
    pub cpu_reasons: [u32; 3],
    /// Handing meshes to the vector unit, and how many there were.
    pub vu1_queue_micros: u32,
    /// How many meshes were handed to the vector unit.
    pub vu1_meshes: u32,
    /// Sending the queue and waiting for the vector unit and the graphics chip to finish.
    pub vu1_wait_micros: u32,
    /// Meshes skipped because they were out of view.
    pub culled_meshes: u32,
    /// Quads and 2D sprites skipped because nothing of them was on the screen.
    pub culled_2d: u32,
    /// Billboards skipped because they were out of view: nearer than the camera's near
    /// distance, beyond the far one, or wholly off the sides of the screen.
    pub culled_billboards: u32,
    /// Particles: moving every emitter's particles on and listing them (part of
    /// `late_micros`), and sending them to the graphics chip (part of
    /// `draw_3d_micros` for 3D emitters, of `draw_2d_micros` for 2D ones).
    pub particle_step_micros: u32,
    /// Microseconds spent sending particles to the graphics chip.
    pub particle_draw_micros: u32,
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
        blend: Blend,
    },
    Sprite {
        rect: (i32, i32, i32, i32),
        sprite: Sprite,
        flip: (bool, bool),
        blend: Blend,
    },
    /// The text itself is looked up again when drawing, to avoid copying strings every
    /// frame. (x, y) is its top-left corner.
    Text { entity: Entity, x: i32, y: i32 },
    /// Text with a [`TextStyle`], which is the one with this number in this frame's
    /// list of them: (x, y) is where its entity is, in screen pixels.
    StyledText {
        entity: Entity,
        style: usize,
        x: f32,
        y: f32,
    },
    /// The tile map with this number in this frame's list; (x, y) is its top-left corner.
    TileMap { index: usize, x: i32, y: i32 },
    /// The particles of a 2D emitter: a batch of this frame's `particles::Queue`.
    Particles { batch: usize },
}

/// What says where a 2D entity is: its own `Transform`, how much of the camera's
/// movement it follows, and, if it has a parent, its place in the world.
pub(crate) type Place = (
    &'static Transform,
    Option<&'static Parallax>,
    Option<(&'static ChildOf, &'static GlobalTransform)>,
);

/// What a query for a [`Place`] gives for one entity.
pub(crate) type PlaceItem<'a> = (
    &'a Transform,
    Option<&'a Parallax>,
    Option<(&'a ChildOf, &'a GlobalTransform)>,
);

/// Where a 2D entity is in the 2D world and how it is scaled (its own `Transform`, or
/// with a parent its place after the parent's), and how much of the camera's movement
/// it follows.
#[optimize(speed)]
pub(crate) fn placed((own, parallax, parent): PlaceItem) -> (Vec3, Vec3, Vec2) {
    let (at, scale) = match parent {
        Some((_, world)) => {
            let world = world.compute_transform();
            (world.translation, world.scale)
        }
        None => (own.translation, own.scale),
    };
    (at, scale, parallax.map_or(Vec2::ONE, |parallax| parallax.0))
}

/// What the plugin's opt-in 2D pieces add to a frame. Their jobs fill it in (see
/// [`crate::jobs`]) before the frame is drawn; in a game that uses none of them it stays
/// empty. Like [`Extra3d`](crate::render3d::Extra3d), it is how the renderer draws
/// things whose components and code it does not name.
#[derive(Default)]
pub(crate) struct Extra2d {
    /// The [`TextStyle`] of each entity that has one, in the order of the entities'
    /// numbers, and what draws a text with one.
    pub styles: Vec<(Entity, TextStyle)>,
    pub draw_styled: Option<DrawStyled>,
    /// The frame's tile maps, and what draws one. Emptied when the frame is drawn.
    pub maps: Vec<crate::tilemap::Listed>,
    pub draw_map: Option<crate::tilemap::Draw>,
}

/// [`draw_styled_text`], through a pointer.
pub(crate) type DrawStyled = fn(
    &Screen,
    &mut Packet,
    &Font,
    &Store<(Texture, u32, u32)>,
    &Store<PictureFont>,
    &Text,
    &TextStyle,
    (f32, f32),
);

/// For the jobs of the opt-in 3D pieces: the vector unit, once the renderer has started
/// it (`None` before the first 3D frame, without it, or in a world without the plugin).
pub(crate) fn vu1(world: &mut World) -> Option<&mut ps2_gs::vu1::Vu1> {
    let display = world.get_resource_mut::<Display>()?;
    display.into_inner().vu1.as_mut()
}

/// For the jobs of the opt-in 3D pieces: where they leave things for the renderer.
/// `None` in a world without the plugin.
pub(crate) fn extra(world: &mut World) -> Option<&mut crate::render3d::Extra3d> {
    let display = world.get_resource_mut::<Display>()?;
    Some(&mut display.into_inner().extra)
}

/// The same for the opt-in 2D pieces.
pub(crate) fn flat(world: &mut World) -> Option<&mut Extra2d> {
    let display = world.get_resource_mut::<Display>()?;
    Some(&mut display.into_inner().flat)
}

/// Everything 2D there is to draw, and the camera that scrolls it.
type Flat<'w, 's> = (
    Query<'w, 's, (&'static Quad, Option<&'static Blend>, Place)>,
    Query<
        'w,
        's,
        (
            &'static Sprite,
            Option<&'static Flip>,
            Option<&'static Blend>,
            Place,
        ),
    >,
    Query<'w, 's, (Entity, &'static Text, Place)>,
    Res<'w, Camera2d>,
);

/// The cameras there are to draw from, and the viewpoint that was chosen.
type Viewpoints<'w, 's> = (
    Query<
        'w,
        's,
        (
            Entity,
            &'static Camera3d,
            &'static GlobalTransform,
            Option<&'static CameraPriority>,
        ),
    >,
    ResMut<'w, View>,
);

/// The GS treats 128 as "unchanged"; our colours treat 255 as that.
pub(crate) fn half(v: u8) -> u8 {
    v / 2 + (v & 1)
}

pub(crate) fn half_color(color: Color) -> Color {
    ps2_gs::Rgb(half(color.0), half(color.1), half(color.2))
}

/// How far short of a whole pixel a place in 2D may be and still count as that pixel.
///
/// The console cuts its sums and products off towards zero where a PC rounds them. After
/// 267 steps of 3 pixels a sprite is at 801 on a PC and at 800.996 on a console, and half
/// of 179 can come out below 89.5: without this either would be drawn a pixel off.
const HAIR: f32 = 1.0 / 32.0;

/// `v` moved a [`HAIR`] away from zero.
fn nudged(v: f32) -> f32 {
    v + HAIR.copysign(v)
}

/// The whole pixels of `v`, cut off towards zero, a [`HAIR`] short of one counted as it.
fn whole(v: f32) -> i32 {
    nudged(v) as i32
}

/// Draws a [`Text`] that has a [`TextStyle`]. (x, y) is where its entity is on screen.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_styled_text(
    screen: &Screen,
    packet: &mut Packet,
    built_in: &Font,
    textures: &Store<(Texture, u32, u32)>,
    fonts: &Store<PictureFont>,
    text: &Text,
    style: &TextStyle,
    (x, y): (f32, f32),
) {
    // (A font that has been unloaded: the built-in one.)
    let picture = style.font.and_then(|font| fonts.get(font.0));
    let metrics = Metrics::of(picture, text.scale);
    let (_, height) = metrics.measure(&text.text, style.wrap);
    let top = match style.valign {
        VAlign::Top => whole(y),
        VAlign::Centre => whole(y - height as f32 / 2.0),
        VAlign::Bottom => whole(y - height as f32),
    };
    // The whole text once, moved by (dx, dy) pixels, in one colour.
    let mut pass = |dx: i32, dy: i32, color: Color| {
        let mut line_y = top + dy;
        for (line, width) in metrics.lines(&text.text, style.wrap) {
            let line_x = dx
                + match style.align {
                    Align::Left => whole(x),
                    Align::Centre => whole(x - width as f32 / 2.0),
                    Align::Right => whole(x - width as f32),
                };
            match picture {
                None => built_in.draw(screen, packet, line, line_x, line_y, text.scale, color),
                Some(font) => {
                    // (Its picture unloaded from under it: no characters to show.)
                    let texture = textures.get(font.texture.0);
                    if let Some((texture, ..)) = texture {
                        screen.sprites_begin(packet, texture, half_color(color), 128);
                    }
                    let mut pen = line_x;
                    for c in line.chars().filter(|_| texture.is_some()) {
                        let glyph = PictureFont::glyph(c);
                        let advance = font.widths[glyph as usize] as u32;
                        // No wider than its cell, or the next character would show.
                        let wide = advance.min(font.cell.0);
                        if c != ' ' && wide > 0 {
                            let (u, v) = (
                                glyph % crate::text::FONT_COLUMNS * font.cell.0,
                                glyph / crate::text::FONT_COLUMNS * font.cell.1,
                            );
                            screen.sprites_add(
                                packet,
                                (
                                    pen,
                                    line_y,
                                    pen + wide as i32 * text.scale,
                                    line_y + metrics.line_height(),
                                ),
                                (u, v, u + wide, v + font.cell.1),
                                (false, false),
                            );
                        }
                        pen += advance as i32 * text.scale;
                    }
                }
            }
            line_y += metrics.line_height();
        }
    };
    // One font pixel is `scale` screen pixels.
    let unit = text.scale;
    if let Some(color) = style.shadow {
        pass(unit, unit, color);
    }
    if let Some(color) = style.outline {
        for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            pass(dx * unit, dy * unit, color);
        }
    }
    pass(0, 0, text.color);
}

/// Send the packet before it grows past this many quadwords (it is sent whole each time).
pub(crate) const PACKET_LIMIT: usize = 30_000;

/// Builds and sends the frame: clear, then everything from back to front.
// A Bevy system: its parameters are what it reads.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
#[optimize(speed)]
pub(crate) fn draw(
    mut display: ResMut<Display>,
    clear: Res<ClearColor>,
    (quads, sprites, texts, camera_2d): Flat,
    (cameras, mut view): Viewpoints,
    objects: Query<(Entity, &Mesh3d, &GlobalTransform, Option<&Blend>)>,
    mut objects_3d: Local<Vec<crate::render3d::Object>>,
    mut meshes: ResMut<Meshes>,
    light: Res<Light>,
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
        fonts,
        vu1,
        vu1_tried,
        aspect,
        particles,
        extra,
        flat,
        ..
    } = &mut *display;
    // What the opt-in pieces have listed for this frame: all empty in a game without them.
    let crate::render3d::Extra3d {
        objects: instances,
        billboards,
        draw_billboards,
        shadows,
        draw_fan,
        lamps,
        lights_for,
        effects: frame_effects,
        sky_picture,
        sky,
        coloured,
        bent,
        hidden,
        drop_hidden,
    } = extra;
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    // Where an entity is in the 2D world and how it is scaled: its own `Transform`, or
    // with a parent its place after the parent's. Then the camera moves it, by whole pixels.
    let scroll = camera_2d.position;
    let scrolled = |mut at: Vec3, follows: Vec2| {
        if scroll != Vec2::ZERO {
            at.x -= bevy_math::ops::round(nudged(scroll.x * follows.x));
            at.y -= bevy_math::ops::round(nudged(scroll.y * follows.y));
        }
        at
    };
    let place = |place: PlaceItem| {
        let (at, scale, follows) = placed(place);
        (scrolled(at, follows), scale)
    };
    // Bevy: origin at the centre, y up. Screen: origin top-left, y down.
    let rect = |(at, scale): (Vec3, Vec3), size: Vec2| {
        let (w, h) = (size.x * scale.x, size.y * scale.y);
        let x0 = whole(half_w + at.x - w / 2.0);
        let y0 = whole(half_h - at.y - h / 2.0);
        (x0, y0, x0 + whole(w), y0 + whole(h))
    };

    // A rectangle wholly off the screen is not listed: nothing of it would be drawn.
    // (And it must not be sent: the graphics chip's coordinates come round again every
    // 4096 pixels, so one far enough off a side used to show up on the other.)
    let mut culled_2d = 0;
    let mut in_view = |rect: (i32, i32, i32, i32)| {
        let off = rect.0.max(rect.2) <= 0
            || rect.1.max(rect.3) <= 0
            || rect.0.min(rect.2) >= screen.width as i32
            || rect.1.min(rect.3) >= screen.height as i32;
        culled_2d += off as u32;
        !off
    };
    order.clear();
    for (quad, blend, at) in &quads {
        let at = place(at);
        let rect = rect(at, quad.size);
        if !in_view(rect) {
            continue;
        }
        order.push((
            at.0.z,
            Item::Quad {
                rect,
                color: quad.color,
                blend: blend.copied().unwrap_or_default(),
            },
        ));
    }
    for (sprite, flip, blend, at) in &sprites {
        let at = place(at);
        let rect = rect(at, sprite.size);
        if !in_view(rect) {
            continue;
        }
        order.push((
            at.0.z,
            Item::Sprite {
                rect,
                sprite: *sprite,
                flip: flip.map_or((false, false), |flip| (flip.x, flip.y)),
                blend: blend.copied().unwrap_or_default(),
            },
        ));
    }
    for (entity, text, at) in &texts {
        let at = place(at);
        // Its `TextStyle`, in a game that has any: from the styles' own job.
        let style = match flat.styles.is_empty() {
            true => None,
            false => flat
                .styles
                .binary_search_by(|(other, _)| other.cmp(&entity))
                .ok(),
        };
        let item = match style {
            // Laid out when it is drawn, around the point its entity is at.
            Some(style) => Item::StyledText {
                entity,
                style,
                x: half_w + at.0.x,
                y: half_h - at.0.y,
            },
            None => {
                let (w, h) = Font::measure(&text.text, text.scale);
                let (x, y, _, _) = rect(at, Vec2::new(w as f32, h as f32));
                Item::Text { entity, x, y }
            }
        };
        order.push((at.0.z, item));
    }
    // The tile maps, in a game that has any: from their own job.
    for (index, listed) in flat.maps.iter().enumerate() {
        let at = scrolled(listed.at, listed.follows);
        let (x, y) = (
            bevy_math::ops::floor(half_w + at.x + HAIR) as i32,
            bevy_math::ops::floor(half_h - at.y + HAIR) as i32,
        );
        order.push((at.z, Item::TileMap { index, x, y }));
    }
    // What the emitters' job has listed for this frame, in a game that has emitters.
    for (batch, listed) in particles.batches.iter().enumerate() {
        if !listed.three_d {
            order.push((listed.origin.z, Item::Particles { batch }));
        }
    }
    stats.particles = 0;
    stats.quads = quads.iter().len() as u32;
    stats.sprites = sprites.iter().len() as u32;
    stats.texts = texts.iter().len() as u32;
    stats.tiles = 0;
    // Stable sort: things with the same z keep their order.
    order.sort_by(|a, b| a.0.total_cmp(&b.0));

    // A camera, if there is one, turns 3D on; that needs a depth buffer. Which one: what
    // the cameras' own job has left for this frame (a blend, a shake), or else the one
    // with the highest priority, which without priorities is the one made first.
    let camera = view.next.take().or_else(|| {
        crate::camera::pick(cameras.iter().map(|(entity, lens, at, priority)| {
            let priority = priority.map_or(0, |priority| priority.0);
            (priority, entity, (*lens, at.compute_transform()))
        }))
    });
    if let Some((lens, eye)) = camera {
        *view = View::of(lens, eye, Vec2::new(half_w, half_h), aspect.ratio());
    }
    let camera = camera.map(|_| &*view);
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
    // The 3D emitters, the farthest from the camera first. (Through a pointer, like
    // their drawing: the sorting is then part of a game only if it has an emitter.)
    particles.far_first.clear();
    if let (Some(camera), Some(order)) = (camera, particles.order) {
        order(particles, camera.eye().translation);
    }
    let particles = &*particles;
    // Particles drawn in 3D, and the time that took, in cycles.
    let mut particles_3d = (0u32, 0u32);
    screen.clear(packet, clear.0);
    let started_3d = time::cycles();
    let (frame, pre, post) = (stats.presented_at, stats.stamps[0], stats.stamps[1]);
    let mut profile = Profile {
        systems_micros: time::micros(started_3d.wrapping_sub(frame)),
        early_micros: time::micros(pre.wrapping_sub(frame)),
        update_micros: time::micros(post.wrapping_sub(pre)),
        late_micros: time::micros(started_3d.wrapping_sub(post)),
        culled_2d,
        ..Profile::default()
    };
    stats.triangles = match camera {
        Some(camera) => {
            let (lens, eye) = (camera.lens(), camera.eye());
            // The sky's colours, in a game that has a `Sky`.
            if let Some((sky, draw)) = sky {
                draw(screen, packet, sky, &lens, &eye);
            }
            // A picture over the sky's colours, in a game that has one (not one whose
            // texture has been unloaded).
            if let Some((picture, draw)) = sky_picture
                && let Some((texture, width, height)) = textures.get(picture.texture.0)
            {
                let texture = (texture, *width, *height);
                draw(
                    screen,
                    packet,
                    picture,
                    texture,
                    &lens,
                    &eye,
                    aspect.ratio(),
                );
            }
            objects_3d.clear();
            // What is certainly out of view is left out at once (and counted, unless it is
            // hidden: then it is not even that). Bent meshes have a ball of their own.
            let sight = crate::render3d::Sight::new(camera);
            let mut in_view = |entity: Entity, mesh: &Mesh3d, at: &GlobalTransform| {
                let listed = sight.may_show(&meshes, mesh, at)
                    || bent.binary_search_by(|(e, ..)| e.cmp(&entity)).is_ok();
                if !listed && (hidden.is_empty() || hidden.binary_search(&entity).is_err()) {
                    profile.culled_meshes += 1;
                }
                listed
            };
            for (entity, mesh, at, blend) in &objects {
                if in_view(entity, mesh, at) {
                    objects_3d.push((*mesh, *at, entity, blend.copied().unwrap_or_default()));
                }
            }
            // The copies of meshes that are not entities (none, in most games).
            for &(mesh, at, entity) in instances.iter() {
                if in_view(entity, &mesh, &at) {
                    objects_3d.push((mesh, at, entity, Blend::default()));
                }
            }
            stats.instances = instances.len() as u32;
            // What is hidden, in a game that has hidden anything.
            if let Some(drop_hidden) = drop_hidden {
                drop_hidden(&mut objects_3d, hidden);
            }
            profile.collect_micros = time::micros(time::cycles().wrapping_sub(started_3d));
            let texture_of = |id: TextureId| textures.get(id.0).map(|&(texture, ..)| texture);
            // Fog and moving textures: looked up per mesh only in a game that has either.
            let effects_of = |entity: Entity| frame_effects.of(entity);
            let effects = frame_effects.on.then_some(crate::render3d::Effects {
                fog: frame_effects.fog,
                of: &effects_of,
            });
            let triangles = crate::render3d::draw_meshes(
                screen,
                packet,
                vu1,
                camera,
                &mut meshes,
                &texture_of,
                &light,
                coloured.as_ref(),
                // Point lights and shadows, with what works them out: from their own
                // jobs, in a game that has them.
                (lamps, *lights_for),
                (shadows, *draw_fan),
                effects.as_ref(),
                &mut objects_3d,
                // The meshes bent by bones, in a game that has any: from their own job.
                &|entity| {
                    if bent.is_empty() {
                        return None;
                    }
                    let found = bent.binary_search_by(|(other, ..)| other.cmp(&entity));
                    let (_, corners, centre, radius) = &bent[found.ok()?];
                    Some((corners.as_slice(), *centre, *radius))
                },
                &mut clip_space,
                &mut outside,
                &mut profile,
                &mut crate::render3d::Others {
                    far_first: &particles.far_first,
                    draw: &mut |batch, packet, mixing| {
                        let Some(draw) = particles.draw else { return };
                        let started = time::cycles();
                        let wanted = particles.batches[batch].blend;
                        if wanted != *mixing {
                            screen.blending(packet, wanted.register());
                            *mixing = wanted;
                        }
                        let space = crate::particles::Space::World(camera);
                        particles_3d.0 += draw(particles, batch, &space, screen, packet, textures);
                        particles_3d.1 += time::cycles().wrapping_sub(started);
                    },
                },
            );
            // Billboards, in a game that has any, over the finished 3D picture.
            stats.billboards = match draw_billboards {
                Some(draw) if !billboards.is_empty() => {
                    let texture_of = |id: TextureId| textures.get(id.0).copied();
                    let (drawn, culled) = draw(screen, packet, camera, &texture_of, billboards);
                    profile.culled_billboards = culled;
                    drawn
                }
                _ => 0,
            };
            triangles
        }
        None => 0,
    };
    stats.particles = particles_3d.0;
    profile.particle_step_micros = particles.step_micros;
    profile.particle_draw_micros = time::micros(particles_3d.1);
    let started_2d = time::cycles();
    stats.draw_3d_micros = time::micros(started_2d.wrapping_sub(started_3d));
    stats.profile = profile;
    // How the graphics chip mixes blended things right now. Everything expects
    // source-over; a `Blend` on a quad or sprite changes it for as long as needed, and
    // it is put back before anything else is drawn. (Without any `Blend` nothing is
    // ever sent for this.)
    let mut mixing = Blend::Over;
    for (_, item) in order.iter() {
        let wanted = match item {
            // A plain quad is solid: it is not mixed at all, whatever the mode.
            Item::Quad {
                blend: Blend::Over, ..
            } => mixing,
            Item::Quad { blend, .. } | Item::Sprite { blend, .. } => *blend,
            Item::Particles { batch } => particles.batches[*batch].blend,
            _ => Blend::Over,
        };
        if wanted != mixing {
            screen.blending(packet, wanted.register());
            mixing = wanted;
        }
        match item {
            Item::Quad {
                rect,
                color,
                blend: Blend::Over,
            } => screen.rect(packet, rect.0, rect.1, rect.2, rect.3, *color),
            // Added to or taken away from the picture, in full (alpha 128).
            Item::Quad { rect, color, .. } => {
                screen.rect_blended(packet, rect.0, rect.1, rect.2, rect.3, *color, 128)
            }
            Item::Sprite {
                rect, sprite, flip, ..
            } => {
                // (A texture that has been unloaded: nothing to show.)
                let Some((texture, width, height)) = textures.get(sprite.texture.0) else {
                    continue;
                };
                let region = sprite.region.unwrap_or((0, 0, *width, *height));
                let (tint, alpha) = (half_color(sprite.tint), half(sprite.opacity));
                screen.sprites_begin(packet, texture, tint, alpha);
                screen.sprites_add(packet, *rect, region, *flip);
            }
            Item::Text { entity, x, y } => {
                if let Ok((_, text, _)) = texts.get(*entity) {
                    font.draw(screen, packet, &text.text, *x, *y, text.scale, text.color);
                }
            }
            Item::StyledText {
                entity,
                style,
                x,
                y,
            } => {
                if let (Ok((_, text, _)), Some((_, style)), Some(draw)) = (
                    texts.get(*entity),
                    flat.styles.get(*style),
                    flat.draw_styled,
                ) {
                    draw(screen, packet, font, textures, fonts, text, style, (*x, *y));
                }
            }
            Item::Particles { batch } => {
                if let Some(draw) = particles.draw {
                    let started = time::cycles();
                    let space = crate::particles::Space::Flat { scroll };
                    stats.particles += draw(particles, *batch, &space, screen, packet, textures);
                    stats.profile.particle_draw_micros +=
                        time::micros(time::cycles().wrapping_sub(started));
                }
            }
            Item::TileMap { index, x, y } => {
                if let (Some(listed), Some(draw)) = (flat.maps.get(*index), flat.draw_map) {
                    stats.tiles += draw(&listed.map, (*x, *y), screen, packet, textures);
                }
            }
        }
        if packet.quadwords() > PACKET_LIMIT {
            packet.send();
        }
    }
    if mixing != Blend::Over {
        screen.blending(packet, Blend::Over.register());
    }
    packet.send_and_finish();
    // (The maps listed share their cells with the maps themselves until here: a map
    // changed after this is changed in place.)
    flat.maps.clear();
    // (The same for the triangles of bent meshes.)
    bent.clear();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hair_short_of_a_pixel_is_that_pixel() {
        assert_eq!([0.0, 319.0, -7.0].map(whole), [0, 319, -7]);
        // What a console made of 320 (a chick's 267 steps) and of 32 times 1.
        assert_eq!([319.9973, 31.999998, -6.998].map(whole), [320, 32, -7]);
        // Everything else is cut off as it was.
        assert_eq!(
            [319.5, 319.96, 0.5, -0.5, -7.5].map(whole),
            [319, 319, 0, 0, -7]
        );
        let scrolled = |v: f32| bevy_math::ops::round(nudged(v));
        assert_eq!(
            [89.5, 89.49999, 89.4, -89.5].map(scrolled),
            [90.0, 90.0, 89.0, -90.0]
        );
    }
}
