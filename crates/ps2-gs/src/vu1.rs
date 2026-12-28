//! Vertex work on the PS2's second vector unit (VU1).
//!
//! The main CPU is slow at float maths; VU1 is a small processor built for exactly this.
//! We hand it a [`Batch`]: one matrix, a light, a base colour, a few graphics-chip
//! settings, and a list of triangles whose corners each have a position, a normal, a
//! texture point and a colour. Its program (`vu/mesh.vsm`) multiplies every corner by the
//! matrix, does the perspective divide, works out the lighting, drops triangles that face
//! away, converts everything to the graphics chip's formats and sends the finished
//! triangles straight to the chip, without the CPU touching them again.
//!
//! Only triangles that are completely inside the view go this way: cutting triangles at
//! the screen's edge is still done on the CPU.
//!
//! On PC and web, [`reference()`] performs the same steps in the same order and the software
//! GS draws the result. The numbers can differ from the console's in the last bit, as with
//! all float maths (see docs/PLATFORMS.md).
//!
//! # How data reaches VU1 (console)
//! Through VIF1, a port with its own tiny command language: "unpack these quadwords into VU1
//! memory at address N", "run the program at address 0", "wait until it has finished". The
//! commands and data travel by DMA channel 1.
use crate::regs::{self, gp};
use crate::{Screen, Texture};
use alloc::vec::Vec;

/// Most triangles in one batch: VU1 has 16 KB of memory (1024 quadwords), and a triangle's
/// output is written over its input, nine quadwords each.
pub const MAX_TRIANGLES: usize = 110;

/// Quadwords of settings in front of the triangles in VU1 memory.
const HEADER: usize = 16;
/// Address (in quadwords) of the first quadword the program sends to the GS.
pub const OUTPUT: usize = 10;
/// The same two for a batch with coloured lights ([`Setup::lights`]), whose settings
/// take five quadwords more.
const LIT_HEADER: usize = 21;
/// Address (in quadwords) of the first quadword the program with coloured lights
/// sends to the GS.
pub const LIT_OUTPUT: usize = 15;
/// The same for the two programs that also do fog and moving texture points
/// (`vu/mesh_fog.vsm` and `vu/mesh_lit_fog.vsm`): one register write more goes to the
/// GS (the fog's colour), and the lit one has a quadword more of settings.
const FOG_HEADER: usize = 17;
/// Address (in quadwords) of the first quadword the fog program sends to the GS.
pub const FOG_OUTPUT: usize = 10;
const LIT_FOG_HEADER: usize = 23;
/// Address (in quadwords) of the first quadword the program with coloured lights and
/// fog sends to the GS.
pub const LIT_FOG_OUTPUT: usize = 16;
/// Quadwords per corner, in and out.
pub const CORNER: usize = 3;

/// What stays the same for every triangle of a batch.
#[derive(Clone, Copy)]
pub struct Setup<'a> {
    /// Model space to "guard" clip space, as four columns: the usual model-view-projection
    /// matrix with [`guard`] in front of it.
    pub matrix: [[f32; 4]; 4],
    /// The direction towards the light, in model space, length 1.
    pub to_light: [f32; 3],
    /// Brightness where the light does not reach: 0 (black) to 1 (no shading at all).
    pub ambient: f32,
    /// Draw and light triangles seen from behind too.
    pub double_sided: bool,
    /// Every corner's colour is multiplied by this: red, green, blue and alpha on the
    /// GS's scale (0..=255; with a texture 128 means "unchanged"; alpha 128 is solid).
    pub base: [f32; 4],
    /// The texture, and whether coordinates outside 0..1 repeat it.
    pub texture: Option<(&'a Texture, bool)>,
    /// Leave out pixels whose alpha is below this.
    pub cutout: Option<u8>,
    /// Mix the triangles over what is already drawn by their alpha, and leave the depth
    /// buffer as it is, so that what is behind them can still be drawn afterwards.
    pub see_through: bool,
    /// Skip triangles that have a corner in front of the near distance or outside the
    /// 1023 pixels around the screen's centre that the graphics chip can address. On for
    /// meshes; off only for pieces that were already cut to fit.
    pub skip_outside: bool,
    /// Coloured lighting instead of the one white light (`to_light` and `ambient` are
    /// then not used). Such a batch is run by a second, slightly slower VU1 program.
    pub lights: Option<&'a Lights>,
    /// Fog by distance. A batch with fog, or with `scroll`, is run by one of two more
    /// programs, which a game loads only if it uses them (see [`Vu1::load_fog_programs`]).
    pub fog: Option<Fog>,
    /// Added to every corner's texture point, across and down, for textures that move
    /// (water, lava). Keep it within 0..1: with a repeating texture a whole turn changes
    /// nothing, and the graphics chip's texture points only reach so far.
    pub scroll: [f32; 2],
}

impl Setup<'_> {
    /// Whether the batch needs one of the programs with fog and moving texture points.
    pub fn extended(&self) -> bool {
        self.fog.is_some() || self.scroll != [0.0; 2]
    }
}

/// Fog by distance: the further away a corner is, the more of the fog's colour it gets.
///
/// The distance is the corner's depth in front of the camera (clip-space w), which the
/// program has anyway, not the length of the line from the eye: a wall seen at an angle
/// is fogged evenly across the screen.
///
/// Any colour, start and end: the value is a straight line over depth, F = 255 nearer
/// than `start` and 0 from `end` on (see [`Fog::line`]). That is all the graphics chip
/// does for fog, and the vector unit works it out for three cycles a triangle more.
///
/// From the open documentation of the graphics chip (ps2tek's GS notes, PCSX2's GS
/// sources): a triangle drawn with PRIM's FGE bit takes a fog value F per corner from
/// XYZF2, steps it across the triangle and shows
/// `(colour * F + FOGCOL * (0x100 - F)) >> 8`. Neither the stepping nor
/// the rounding has been measured, and a console's picture differs a little from this.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fog {
    /// The fog's colour: red, green, blue.
    pub color: [u8; 3],
    /// Nearer than this there is no fog; from `end` on there is nothing else.
    pub start: f32,
    /// From this depth on there is nothing but the fog's colour.
    pub end: f32,
}

impl Fog {
    /// The fog value as a straight line over depth: F = line.0 + w * line.1, then held
    /// within 0..=255 (see [`Fog::at`]). 255 is "no fog", 0 "nothing but fog".
    pub fn line(&self) -> (f32, f32) {
        let slope = -255.0 / (self.end - self.start).max(1e-3);
        (-(self.end * slope), slope)
    }

    /// The fog value of a corner at depth `w`, with the programs' own steps, so that
    /// the CPU's triangles get the same values as the vector unit's.
    pub fn at(&self, w: f32) -> u8 {
        let (offset, scale) = self.line();
        (offset + w * scale).clamp(0.0, 255.0) as u8
    }
}

/// Coloured lighting for a batch: up to three lights that shine from a direction, and
/// light from all around that has one colour from above and another from below.
///
/// Colours are multipliers, red, green and blue: 1 leaves a surface's own colour as it
/// is, more makes it brighter (a channel stops at full brightness), 0 is no light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lights {
    /// The direction towards each light, in model space, length 1.
    pub towards: [[f32; 3]; 3],
    /// Each light's colour; black for a light that is not there.
    pub colors: [[f32; 3]; 3],
    /// The way up, in model space, length 1.
    pub up: [f32; 3],
    /// The light a surface facing straight up gets from all around, and one facing
    /// straight down; surfaces in between get a mix of the two.
    pub sky: [f32; 3],
    /// The light a surface facing straight down gets from all around: red, green, blue.
    pub ground: [f32; 3],
}

/// The matrix to put in front of a projection whose depth runs from 0 (near) to w (far):
/// it squeezes x and y so that "within ±w" means "within 1023 pixels of the screen's
/// centre", and stretches depth to run from −w (near) to w (far). The vector unit's
/// `clipw` instruction then tests a corner against all of that at once. Columns.
pub fn guard(screen: &Screen) -> [[f32; 4]; 4] {
    let (half_w, half_h) = (screen.width as f32 / 2.0, screen.height as f32 / 2.0);
    [
        [half_w / 1023.0, 0.0, 0.0, 0.0],
        [0.0, half_h / 1023.0, 0.0, 0.0],
        [0.0, 0.0, 2.0, 0.0],
        [0.0, 0.0, -1.0, 1.0],
    ]
}

/// One corner as VU1 wants it: three quadwords. `color` is 0..1 per channel and is
/// multiplied with the batch's base colour; `st` is the point on the texture.
pub fn corner(
    position: [f32; 3],
    normal: [f32; 3],
    st: [f32; 2],
    color: [f32; 4],
) -> [u128; CORNER] {
    [
        floats([position[0], position[1], position[2], st[0]]),
        floats([normal[0], normal[1], normal[2], st[1]]),
        floats(color),
    ]
}

/// Moves a corner made by [`corner`]: a new position and normal, the rest unchanged.
pub fn set_corner(corner: &mut [u128], position: [f32; 3], normal: [f32; 3]) {
    // The fourth number of each quadword is the texture point: keep it.
    let keep = |q: u128, v: [f32; 3]| floats([v[0], v[1], v[2], 0.0]) | q & (0xFFFF_FFFF << 96);
    corner[0] = keep(corner[0], position);
    corner[1] = keep(corner[1], normal);
}

/// The position of a corner made by [`corner`].
pub fn corner_position(corner: &[u128]) -> [f32; 3] {
    [0, 32, 64].map(|shift| f32::from_bits((corner[0] >> shift) as u32))
}

/// A corner made by [`corner`], taken apart again: position, normal, texture point, colour.
pub fn read_corner(corner: &[u128]) -> ([f32; 3], [f32; 3], [f32; 2], [f32; 4]) {
    let number = |q: u128, shift: u32| f32::from_bits((q >> shift) as u32);
    (
        corner_position(corner),
        [0, 32, 64].map(|shift| number(corner[1], shift)),
        [number(corner[0], 96), number(corner[1], 96)],
        [0, 32, 64, 96].map(|shift| number(corner[2], shift)),
    )
}

/// Settings and triangles for VU1, laid out exactly as its memory will be.
pub struct Batch {
    /// One quadword per entry: four 32-bit values, x in the lowest bits.
    data: Vec<u128>,
    triangles: usize,
    /// PRIM for the triangles: Gouraud-shaded, textured or not.
    prim: u64,
    /// Quadwords of settings in front of the triangles.
    header: usize,
    /// Which program runs it: with coloured lights, with fog and moving texture points.
    lit: bool,
    extended: bool,
}

fn floats(v: [f32; 4]) -> u128 {
    ints(v.map(f32::to_bits))
}

fn ints(v: [u32; 4]) -> u128 {
    v[0] as u128 | (v[1] as u128) << 32 | (v[2] as u128) << 64 | (v[3] as u128) << 96
}

/// A register write in the GS's "address + data" form.
fn write(register: u8, value: u64) -> u128 {
    value as u128 | (register as u128) << 64
}

/// [`write`] for the register that names a texture: `far` is what its address has past a
/// PS2's 4 MB of video memory (always 0 on a console; see `Texture::far`).
#[inline(always)]
fn write_far(register: u8, value: u64, far: u32) -> u128 {
    write(register, value) | (far as u128) << 96
}

// Depth 65535 at the near plane, 0 at the far plane; in 1/16ths like x and y. Guard
// clip space has depth from -1 (near) to 1 (far): half the range each way.
const DEPTH: f32 = 65535.0 / 16.0;
// The GS's coordinate system puts the screen centre at 2048. The extra 1/32 rounds
// to the nearest 1/16 pixel when the program truncates.
const CENTRE: f32 = 2048.0 + 1.0 / 32.0;

/// What a batch sends to the GS in front of its triangles: a tag for four register
/// writes, the writes, and room for the triangles' own tag (filled in later: see
/// [`finish`]). With them, the PRIM value for the triangles.
#[inline(always)]
fn to_gs(screen: &Screen, setup: &Setup) -> ([u128; 6], u64) {
    let clamped = 1 | 1 << 2;
    // Four register writes that travel with the triangles, so that the batch is drawn
    // with its own texture and tests whatever was drawn before it.
    let (first, wrap) = match setup.texture {
        Some((texture, repeat)) => (
            write_far(gp::TEX0_1, texture.tex0(), texture.far()),
            write(gp::CLAMP_1, if repeat { 0 } else { clamped }),
        ),
        None => (write(gp::TEX1_1, 0), write(gp::CLAMP_1, clamped)),
    };
    let textured = if setup.texture.is_some() {
        regs::PRIM_TEXTURED
    } else {
        0
    };
    (
        [
            4 | 1 << 60 | 0xE << 64,
            first,
            wrap,
            write(
                gp::TEST_1,
                regs::TEST_NEARER | setup.cutout.map_or(0, regs::test_alpha_at_least),
            ),
            // Whether these triangles record their depth.
            write(gp::ZBUF_1, screen.zbuf(!setup.see_through)),
            0, // the GIF tag for the triangles
        ],
        regs::PRIM_TRIANGLE
            | regs::PRIM_GOURAUD
            | textured
            | if setup.see_through {
                regs::PRIM_BLEND
            } else {
                0
            },
    )
}

/// 0.5 for rounding; then two integers: whether to skip triangles that reach outside,
/// and the mark of a triangle seen from its front (0 for a double-sided mesh, where
/// none is skipped for facing away).
#[inline(always)]
fn switches(setup: &Setup) -> u128 {
    ints([
        0.5f32.to_bits(),
        setup.skip_outside as u32,
        if setup.double_sided { 0 } else { FRONT },
        0,
    ])
}

/// The quadwords of settings in front of a batch's triangles (the count and the GIF tag
/// for the triangles are filled in later: see [`finish`]), and the PRIM value for them.
fn settings(screen: &Screen, setup: &Setup) -> ([u128; HEADER], u64) {
    let _ = screen.width;
    // Depth 65535 at the near plane, 0 at the far plane; in 1/16ths like x and y. Guard
    // clip space has depth from -1 (near) to 1 (far): half the range each way.
    let depth = 65535.0 / 16.0;
    // The GS's coordinate system puts the screen centre at 2048. The extra 1/32 rounds
    // to the nearest 1/16 pixel when the program truncates.
    let centre = 2048.0 + 1.0 / 32.0;
    // The light arrives already multiplied by how much of the brightness it accounts for.
    let lit = 1.0 - setup.ambient;
    let [x, y, z] = setup.to_light.map(|v| v * lit);
    let clamped = 1 | 1 << 2;
    // Four register writes that travel with the triangles, so that the batch is drawn
    // with its own texture and tests whatever was drawn before it.
    let (first, wrap) = match setup.texture {
        Some((texture, repeat)) => (
            write_far(gp::TEX0_1, texture.tex0(), texture.far()),
            write(gp::CLAMP_1, if repeat { 0 } else { clamped }),
        ),
        None => (write(gp::TEX1_1, 0), write(gp::CLAMP_1, clamped)),
    };
    let textured = if setup.texture.is_some() {
        regs::PRIM_TEXTURED
    } else {
        0
    };
    let [c0, c1, c2, c3] = setup.matrix.map(floats);
    (
        [
            c0,
            c1,
            c2,
            c3,
            floats([1023.0, -1023.0, -depth / 2.0, 0.0]), // scale
            floats([centre, centre, depth / 2.0, 0.0]),   // offset
            floats([x, y, z, 0.0]),
            floats([setup.ambient, setup.ambient, setup.ambient, 0.0]),
            floats(setup.base),
            // 0.5 for rounding; then two integers: whether to skip triangles that reach
            // outside, and the mark of a triangle seen from its front (0 for a
            // double-sided mesh, where none is skipped for facing away).
            ints([
                0.5f32.to_bits(),
                setup.skip_outside as u32,
                if setup.double_sided { 0 } else { FRONT },
                0,
            ]),
            4 | 1 << 60 | 0xE << 64,
            first,
            wrap,
            write(
                gp::TEST_1,
                regs::TEST_NEARER | setup.cutout.map_or(0, regs::test_alpha_at_least),
            ),
            // Whether these triangles record their depth.
            write(gp::ZBUF_1, screen.zbuf(!setup.see_through)),
            0, // the GIF tag for the triangles
        ],
        regs::PRIM_TRIANGLE
            | regs::PRIM_GOURAUD
            | textured
            | if setup.see_through {
                regs::PRIM_BLEND
            } else {
                0
            },
    )
}

/// The same for the program with coloured lights (see `vu/mesh_lit.vsm` for the layout).
fn lit_settings(screen: &Screen, setup: &Setup, lights: &Lights) -> ([u128; LIT_HEADER], u64) {
    let [c0, c1, c2, c3] = setup.matrix.map(floats);
    let ([tag, first, wrap, test, zbuf, triangles], prim) = to_gs(screen, setup);
    // The four directions side by side: all their x, all their y, all their z.
    let [a, b, c] = lights.towards;
    let side_by_side = |i: usize| floats([a[i], b[i], c[i], lights.up[i]]);
    // The colours arrive already multiplied by the base colour, so that the program has
    // one multiplication less to do per corner.
    let [red, green, blue, alpha] = setup.base;
    let tinted = |v: [f32; 3], w: f32| floats([red * v[0], green * v[1], blue * v[2], w]);
    let (sky, ground) = (lights.sky, lights.ground);
    let between = [0, 1, 2].map(|i| (sky[i] + ground[i]) * 0.5);
    let towards_sky = [0, 1, 2].map(|i| (sky[i] - ground[i]) * 0.5);
    (
        [
            c0,
            c1,
            c2,
            c3,
            // The scale's spare number: the brightest a colour channel may get.
            floats([1023.0, -1023.0, -DEPTH / 2.0, 255.0]),
            floats([CENTRE, CENTRE, DEPTH / 2.0, 0.0]), // offset
            side_by_side(0),
            side_by_side(1),
            side_by_side(2),
            switches(setup),
            // (The fourth number of the first colour is the alpha, which no light changes.)
            tinted(between, alpha),
            tinted(lights.colors[0], 0.0),
            tinted(lights.colors[1], 0.0),
            tinted(lights.colors[2], 0.0),
            tinted(towards_sky, 0.0),
            tag,
            first,
            wrap,
            test,
            zbuf,
            triangles,
        ],
        prim,
    )
}

/// What a batch with fog or moving texture points sends to the GS in front of its
/// triangles: as [`to_gs`], with a fifth register write for the fog's colour.
fn to_gs_extended(screen: &Screen, setup: &Setup) -> ([u128; 7], u64) {
    let ([_, first, wrap, test, zbuf, triangles], prim) = to_gs(screen, setup);
    let color = setup.fog.map_or([0; 3], |fog| fog.color);
    (
        [
            5 | 1 << 60 | 0xE << 64,
            first,
            wrap,
            test,
            zbuf,
            write(
                gp::FOGCOL,
                color[0] as u64 | (color[1] as u64) << 8 | (color[2] as u64) << 16,
            ),
            triangles,
        ],
        prim | if setup.fog.is_some() {
            regs::PRIM_FOG
        } else {
            0
        },
    )
}

/// Scale and offset for the programs with fog. Depth is sixteen times what the other
/// programs make it, because a position with fog (XYZF2) has its depth four bits
/// further up; and the spare numbers hold the fog's line: F = offset + w * scale.
/// Without fog every corner gets 255, which nothing looks at.
fn extended_scale_offset(setup: &Setup) -> [u128; 2] {
    let (fog_offset, fog_scale) = setup.fog.map_or((255.0, 0.0), |fog| fog.line());
    [
        floats([1023.0, -1023.0, -DEPTH * 8.0, fog_scale]),
        floats([CENTRE, CENTRE, DEPTH * 8.0, fog_offset]),
    ]
}

/// The settings for `vu/mesh_fog.vsm` (see there for the layout): one white light, fog
/// and moving texture points.
fn fog_settings(screen: &Screen, setup: &Setup) -> ([u128; FOG_HEADER], u64) {
    let [c0, c1, c2, c3] = setup.matrix.map(floats);
    let ([tag, first, wrap, test, zbuf, fog, triangles], prim) = to_gs_extended(screen, setup);
    let [scale, offset] = extended_scale_offset(setup);
    let lit = 1.0 - setup.ambient;
    let [x, y, z] = setup.to_light.map(|v| v * lit);
    (
        [
            c0,
            c1,
            c2,
            c3,
            scale,
            offset,
            floats([x, y, z, setup.ambient]),
            // What is added to the texture points; the most a fog value may be.
            floats([setup.scroll[0], setup.scroll[1], 0.0, 255.0]),
            floats(setup.base),
            switches(setup),
            tag,
            first,
            wrap,
            test,
            zbuf,
            fog,
            triangles,
        ],
        prim,
    )
}

/// The settings for `vu/mesh_lit_fog.vsm`: coloured lights, fog and moving texture points.
fn lit_fog_settings(
    screen: &Screen,
    setup: &Setup,
    lights: &Lights,
) -> ([u128; LIT_FOG_HEADER], u64) {
    // The lights are laid out as for `mesh_lit.vsm`.
    let (plain, _) = lit_settings(screen, setup, lights);
    let ([tag, first, wrap, test, zbuf, fog, triangles], prim) = to_gs_extended(screen, setup);
    let [scale, offset] = extended_scale_offset(setup);
    let mut settings = [0; LIT_FOG_HEADER];
    settings[..15].copy_from_slice(&plain[..15]);
    settings[4] = scale;
    settings[5] = offset;
    // What is added to the texture points; the brightest a colour channel may get,
    // which is also the most a fog value may be.
    settings[15] = floats([setup.scroll[0], setup.scroll[1], 0.0, 255.0]);
    settings[16..].copy_from_slice(&[tag, first, wrap, test, zbuf, fog, triangles]);
    (settings, prim)
}

/// The mark of a triangle seen from its front: the vector unit's flag for "the last
/// result's z was negative" (a front face has a negative area on screen, where y points
/// down).
const FRONT: u32 = 0x20;

/// Fills in the GIF tag for a batch's triangles, which depends on their number: one loop
/// per corner, end of packet, set PRIM, packed format, three registers per loop: ST (2),
/// RGBAQ (1), XYZ2 (5).
fn finish(settings: &mut [u128], triangles: usize, prim: u64) {
    let last = settings.len() - 1;
    settings[last] =
        (triangles * 3) as u128 | 1 << 15 | 1 << 46 | (prim as u128) << 47 | 3 << 60 | 0x512 << 64;
}

/// [`finish`] for the programs with fog: the position goes to XYZF2 (4), which takes a
/// fog value with it.
fn finish_extended(settings: &mut [u128], triangles: usize, prim: u64) {
    let last = settings.len() - 1;
    settings[last] =
        (triangles * 3) as u128 | 1 << 15 | 1 << 46 | (prim as u128) << 47 | 3 << 60 | 0x412 << 64;
}

impl Batch {
    /// Starts a batch.
    pub fn new(screen: &Screen, setup: &Setup) -> Batch {
        let mut data = Vec::new();
        let extended = setup.extended();
        let prim = match setup.lights {
            None if extended => {
                let (settings, prim) = fog_settings(screen, setup);
                data.extend_from_slice(&settings);
                prim
            }
            Some(lights) if extended => {
                let (settings, prim) = lit_fog_settings(screen, setup, lights);
                data.extend_from_slice(&settings);
                prim
            }
            None => {
                let (settings, prim) = settings(screen, setup);
                data.extend_from_slice(&settings);
                prim
            }
            Some(lights) => {
                let (settings, prim) = lit_settings(screen, setup, lights);
                data.extend_from_slice(&settings);
                prim
            }
        };
        Batch {
            header: data.len(),
            data,
            triangles: 0,
            prim,
            lit: setup.lights.is_some(),
            extended,
        }
    }

    /// Whether the batch has coloured lights: then the second program runs it, its
    /// output starts at [`LIT_OUTPUT`] and [`reference_lit`] says what comes out.
    pub fn lit(&self) -> bool {
        self.lit
    }

    /// Whether the batch has fog or moving texture points: then `mesh_fog.vsm` runs it
    /// (output from [`FOG_OUTPUT`], [`reference_fog`]), or with coloured lights
    /// `mesh_lit_fog.vsm` (output from [`LIT_FOG_OUTPUT`], [`reference_lit_fog`]).
    pub fn extended(&self) -> bool {
        self.extended
    }

    /// What the program would send to the GS for this batch (after [`Batch::finish`]).
    pub fn expected(&self) -> Vec<u128> {
        run(&self.data, self.triangles, self.lit, self.extended)
    }

    /// Adds triangles: nine quadwords each, three per corner as [`corner`] makes them.
    /// Corners run counter-clockwise seen from the front.
    pub fn triangles(&mut self, corners: &[u128]) {
        assert!(
            corners.len().is_multiple_of(3 * CORNER),
            "nine quadwords per triangle"
        );
        self.triangles += corners.len() / (3 * CORNER);
        assert!(self.triangles <= MAX_TRIANGLES, "batch is full");
        self.data.extend_from_slice(corners);
    }

    /// How many triangles the batch holds.
    pub fn len(&self) -> usize {
        self.triangles
    }

    /// True when the batch holds no triangles.
    pub fn is_empty(&self) -> bool {
        self.triangles == 0
    }

    /// How many more triangles fit.
    pub fn room(&self) -> usize {
        MAX_TRIANGLES - self.triangles
    }

    /// The batch as VU1's memory will hold it (after [`Batch::finish`]).
    pub fn memory(&self) -> &[u128] {
        &self.data
    }

    /// Fills in the two entries that depend on the triangle count. [`Vu1::draw`] calls it.
    pub fn finish(&mut self) {
        if self.extended {
            finish_extended(&mut self.data[..self.header], self.triangles, self.prim);
        } else {
            finish(&mut self.data[..self.header], self.triangles, self.prim);
        }
    }
}

/// What the VU1 program computes, step for step: for PC and web, and as documentation.
/// Takes VU1's input memory and the number of triangles in it, and returns the GIF packet
/// the program would send.
pub fn reference(memory: &[u128], count: usize) -> Vec<u128> {
    run(memory, count, false, false)
}

/// a * b as the console's multiplier does it, in this order. It can lose the last bit of
/// a product, even of 1 * b, and not the same one for b * a. The vector unit multiplies
/// the texture point by Q with a real instruction; so must the reference there, where
/// the compiler would otherwise swap the two or leave out a multiplication by 1.
/// Elsewhere it is the plain product.
fn times(a: f32, b: f32) -> f32 {
    #[cfg(target_arch = "mips64")]
    {
        let r: f32;
        // SAFETY: works on the three registers it is given and nothing else.
        unsafe {
            core::arch::asm!("mul.s {r}, {a}, {b}", r = out(freg) r, a = in(freg) a, b = in(freg) b,
                options(pure, nomem, nostack));
        }
        r
    }
    #[cfg(not(target_arch = "mips64"))]
    {
        a * b
    }
}

/// What `vu/mesh_fog.vsm` computes (one white light, fog, moving texture points), step
/// for step. On a console `examples/vu1test` finds the program's output equal to this,
/// bit for bit; PC and web draw what this gives.
pub fn reference_fog(memory: &[u128], count: usize) -> Vec<u128> {
    run(memory, count, false, true)
}

/// The same for `vu/mesh_lit_fog.vsm` (coloured lights, fog, moving texture points).
pub fn reference_lit_fog(memory: &[u128], count: usize) -> Vec<u128> {
    run(memory, count, true, true)
}

/// What the second VU1 program (`vu/mesh_lit.vsm`, coloured lights) computes, step for
/// step, from its input memory and the number of triangles in it.
pub fn reference_lit(memory: &[u128], count: usize) -> Vec<u128> {
    run(memory, count, true, false)
}

/// All four programs: they differ in where the settings lie, in how a corner is lit,
/// and in whether a corner gets a fog value and its texture point is moved (`extended`).
fn run(memory: &[u128], count: usize, lit: bool, extended: bool) -> Vec<u128> {
    let (header, output) = match (lit, extended) {
        (false, false) => (HEADER, OUTPUT),
        (true, false) => (LIT_HEADER, LIT_OUTPUT),
        (false, true) => (FOG_HEADER, FOG_OUTPUT),
        (true, true) => (LIT_FOG_HEADER, LIT_FOG_OUTPUT),
    };
    let vector = |q: u128| [0, 32, 64, 96].map(|shift| f32::from_bits((q >> shift) as u32));
    let word = |q: u128, lane: u32| (q >> (32 * lane)) as u32;
    let columns = [
        vector(memory[0]),
        vector(memory[1]),
        vector(memory[2]),
        vector(memory[3]),
    ];
    let (scale, offset) = (vector(memory[4]), vector(memory[5]));
    let (light, ambient, base) = (vector(memory[6]), vector(memory[7]), vector(memory[8]));
    let half = vector(memory[9])[0];
    let (skip_outside, front) = (word(memory[9], 1), word(memory[9], 2));
    // Coloured lights: the brightest a channel may be, the four directions side by
    // side, and the five colours (see `settings`).
    let brightest = scale[3];
    let directions = [light, ambient, base];
    // The programs with fog: what is added to the texture points and the most a fog
    // value (and a colour channel) may be lie in a quadword of their own, the scale's
    // and offset's spare numbers are the fog's line, and the plain one finds the
    // ambient light beside the light's direction.
    let (scroll, brightest, all_around) = match (extended, lit) {
        (false, _) => ([0.0; 2], brightest, ambient[0]),
        (true, false) => ([ambient[0], ambient[1]], ambient[3], light[3]),
        (true, true) => {
            let extra = vector(memory[15]);
            ([extra[0], extra[1]], extra[3], 0.0)
        }
    };
    let colours = [10, 11, 12, 13, 14].map(|at| if lit { vector(memory[at]) } else { [0.0; 4] });
    let mut out = Vec::with_capacity(header - output + count * 3 * CORNER);
    out.extend_from_slice(&memory[output..header]);
    for triangle in memory[header..header + count * 3 * CORNER].chunks(3 * CORNER) {
        let mut screen = [[0.0f32; 3]; 3];
        let mut stq = [[0.0f32; 3]; 3];
        let mut rgba = [[0u32; 4]; 3];
        // Which sides each corner is outside of, one bit each: right, left, below,
        // above (of the 1023 pixels), beyond far, in front of near.
        let mut outside = [0u32; 3];
        let mut fog = [0u32; 3];
        for k in 0..3 {
            let position = vector(triangle[k * 3]);
            let normal = vector(triangle[k * 3 + 1]);
            let color = vector(triangle[k * 3 + 2]);
            // clip = column0 * x + column1 * y + column2 * z + column3, added in that order.
            let mut clip = [0.0f32; 4];
            for i in 0..4 {
                let mut acc = columns[0][i] * position[0];
                acc += columns[1][i] * position[1];
                acc += columns[2][i] * position[2];
                clip[i] = acc + columns[3][i] * 1.0;
            }
            let limit = clip[3].abs();
            for (i, value) in clip[..3].iter().enumerate() {
                if *value > limit {
                    outside[k] |= 1 << (2 * i);
                }
                if *value < -limit {
                    outside[k] |= 2 << (2 * i);
                }
            }
            let q = 1.0 / clip[3];
            for i in 0..3 {
                screen[k][i] = offset[i] + (clip[i] * q) * scale[i];
            }
            if extended {
                // The fog value: a straight line over the depth in front of the camera,
                // held within 0..=255.
                let value = offset[3] + clip[3] * scale[3];
                fog[k] = (value.max(0.0).min(brightest) * 16.0) as i32 as u32;
            }
            stq[k] = [
                times(scroll[0] + position[3], q),
                times(scroll[1] + normal[3], q),
                times(1.0, q),
            ];
            if lit {
                // How squarely the surface faces each of the three lights, and how far
                // it points up. A light only shines on the side that faces it; "up" may
                // be negative (pointing down).
                let mut facing = [0.0f32; 4];
                for (i, value) in facing.iter_mut().enumerate() {
                    let acc = directions[0][i] * normal[0] + directions[1][i] * normal[1];
                    *value = acc + directions[2][i] * normal[2];
                    if i < 3 {
                        *value = value.max(0.0);
                    }
                }
                for i in 0..4 {
                    // The light from all around, plus each light, plus more sky or more
                    // ground; each already multiplied by the base colour.
                    let mut acc = colours[0][i] * 1.0;
                    acc += colours[1][i] * facing[0];
                    acc += colours[2][i] * facing[1];
                    acc += colours[3][i] * facing[2];
                    let mut light = acc + colours[4][i] * facing[3];
                    if i < 3 {
                        light = light.min(brightest);
                    }
                    rgba[k][i] = (color[i] * light + half) as i32 as u32;
                }
                continue;
            }
            // Brightness: how squarely the surface faces the light, plus what reaches
            // everything.
            let towards = (light[0] * normal[0] + light[1] * normal[1]) + light[2] * normal[2];
            let brightness = towards.max(0.0) + all_around;
            for i in 0..4 {
                let lit = color[i] * base[i];
                let value = if i < 3 {
                    half + lit * brightness
                } else {
                    half + lit * 1.0
                };
                rgba[k][i] = value as i32 as u32;
            }
        }
        // The triangle's area on screen says which way it faces: negative = its front
        // (screen y points down).
        let (e1, e2) = (
            [screen[1][0] - screen[0][0], screen[1][1] - screen[0][1]],
            [screen[2][0] - screen[0][0], screen[2][1] - screen[0][1]],
        );
        let area = e1[0] * e2[1] - e2[0] * e1[1];
        let facing = if area.is_sign_negative() { front } else { 0 };
        // Any corner in front of near or outside the 1023 pixels (bits 0-3 and 5)?
        let reaches_out = (outside[0] | outside[1] | outside[2]) & 0x2F != 0;
        // All three beyond far (bit 4)?
        let beyond = outside[0] & outside[1] & outside[2] & 0x10 != 0;
        let hide = (reaches_out && skip_outside != 0) as u32 + beyond as u32;
        // Drawn only if it is seen from the front (or is double-sided) and nothing above
        // says otherwise; else it carries the "do not draw" flag.
        let flag = if facing == front + hide { 0 } else { 0x8000 };
        for k in 0..3 {
            // Depth is held at the far end for a triangle that crosses it.
            let depth = screen[k][2].max(0.0);
            let fixed = |v: f32| (v * 16.0) as i32 as u32;
            out.push(ints([
                stq[k][0].to_bits(),
                stq[k][1].to_bits(),
                stq[k][2].to_bits(),
                word(triangle[k * 3], 3),
            ]));
            out.push(ints(rgba[k]));
            out.push(ints([
                fixed(screen[k][0]),
                fixed(screen[k][1]),
                fixed(depth),
                // With fog: the fog value in 1/16ths, which puts it where XYZF2 looks.
                fog[k] | if k == 2 { flag } else { 0 },
            ]));
        }
    }
    out
}

/// Makes sure the hardware sees triangle data just written (see `Vu1::draw_shared`): on a
/// console, writes what the CPU's cache still holds out to memory. Nothing to do elsewhere.
pub fn settle(corners: &[u128]) {
    #[cfg(target_arch = "mips64")]
    unsafe {
        ps2_sys::kernel::SyncDCache(
            corners.as_ptr() as *mut core::ffi::c_void,
            corners.as_ptr().add(corners.len()) as *mut core::ffi::c_void,
        );
    }
    #[cfg(not(target_arch = "mips64"))]
    let _ = corners;
}

/// PC and web: "VU1" is the reference above, and its output goes to the software GS.
#[cfg(not(target_arch = "mips64"))]
mod imp {
    use super::Batch;

    /// The vector unit's stand-in on PC and web: it keeps what each batch would send to
    /// the GS.
    pub struct Vu1 {
        /// What the batches queued so far would send to the GS.
        queued: alloc::vec::Vec<alloc::vec::Vec<u128>>,
    }

    impl Vu1 {
        /// Always there off the console.
        pub fn new() -> Option<Vu1> {
            Some(Vu1 {
                queued: alloc::vec::Vec::new(),
            })
        }

        /// Queues a batch; like on the console, nothing is drawn until [`Vu1::flush`].
        pub fn draw(&mut self, batch: &mut Batch) -> bool {
            if !batch.is_empty() {
                batch.finish();
                self.queued.push(batch.expected());
            }
            true
        }

        /// Nothing to wait for off the console: always true.
        pub fn wait(&mut self) -> bool {
            true
        }

        /// Like [`Vu1::draw`] for triangles that already lie in memory in VU1's layout
        /// (`corners`: nine quadwords a triangle, [`super::MAX_TRIANGLES`] at most).
        ///
        /// # Safety
        /// On the console the triangles are not copied: the hardware reads them from
        /// `corners` during [`Vu1::flush`]. They must stay where they are, unchanged,
        /// until then.
        pub unsafe fn draw_shared(
            &mut self,
            screen: &crate::Screen,
            setup: &super::Setup,
            corners: &[u128],
            _changed: bool,
        ) -> bool {
            let mut batch = Batch::new(screen, setup);
            batch.triangles(corners);
            self.draw(&mut batch)
        }

        /// Nothing to start early here: [`Vu1::flush`] draws it all, in the same order.
        pub fn start(&mut self) {}

        /// Draws what [`Vu1::draw`] queued.
        pub fn flush(&mut self) -> bool {
            for packet in self.queued.drain(..) {
                crate::host::gs().run_packet(&packet);
            }
            true
        }

        /// For diagnostics (always idle here).
        pub fn status(&self) -> (u32, u32) {
            (0, 0)
        }

        /// Nothing to load here: the reference does fog and moving texture points
        /// like everything else.
        pub fn load_fog_programs(&mut self) {}

        /// Always: see [`Vu1::load_fog_programs`].
        pub fn fog_ready(&self) -> bool {
            true
        }
    }
}

/// The console: the real VU1.
#[cfg(target_arch = "mips64")]
mod imp {
    use super::Batch;
    use crate::regs::Reg;
    use alloc::vec::Vec;
    use core::ffi::c_void;

    /// The assembled program: one 64-bit instruction per 8 bytes.
    static PROGRAM: &[u8] = include_bytes!("../vu/mesh.bin");
    /// The program for batches with coloured lights. It is loaded right behind the first.
    static LIT_PROGRAM: &[u8] = include_bytes!("../vu/mesh_lit.bin");
    /// Where it starts in VU1's program memory, in instructions.
    const LIT_AT: u32 = (PROGRAM.len() / 8) as u32;
    /// The two programs with fog and moving texture points. Named only by
    /// [`Vu1::load_fog_programs`], so that they are in a game's program only if it has
    /// fog or a moving texture (the renderer reaches that function through a pointer
    /// left by the fog's own job).
    static FOG_PROGRAM: &[u8] = include_bytes!("../vu/mesh_fog.bin");
    static LIT_FOG_PROGRAM: &[u8] = include_bytes!("../vu/mesh_lit_fog.bin");
    // Their lengths, without naming their bytes.
    const LIT_LENGTH: u32 = (include_bytes!("../vu/mesh_lit.bin").len() / 8) as u32;
    const FOG_LENGTH: u32 = (include_bytes!("../vu/mesh_fog.bin").len() / 8) as u32;
    const _: () = assert!(
        include_bytes!("../vu/mesh_fog.bin").len() % 16 == 0
            && include_bytes!("../vu/mesh_lit_fog.bin").len() % 16 == 0,
        "the fog programs travel as whole quadwords"
    );
    /// [`Vu1::draw_shared_extended`], through a pointer.
    type DrawExtended = fn(&mut Vu1, &crate::Screen, &super::Setup, &[u128], bool) -> bool;
    /// Where a batch's program starts: after the two above come the two with fog.
    fn program_at(lit: bool, extended: bool) -> u32 {
        match (extended, lit) {
            (false, false) => 0,
            (false, true) => LIT_AT,
            (true, false) => LIT_AT + LIT_LENGTH,
            (true, true) => LIT_AT + LIT_LENGTH + FOG_LENGTH,
        }
    }

    // DMA channel 1 (memory → VIF1): the same three registers as the GIF's channel 2.
    const D1_CHCR: Reg<u32> = Reg::at(0x1000_9000);
    const D1_MADR: Reg<u32> = Reg::at(0x1000_9010);
    const D1_QWC: Reg<u32> = Reg::at(0x1000_9020);
    /// Where the channel finds its next tag in "chain" mode.
    const D1_TADR: Reg<u32> = Reg::at(0x1000_9030);
    /// Channel control for a chain transfer: from memory, chain mode, pass each tag's
    /// upper half on to VIF1 as two commands, start.
    const CHCR_CHAIN: u32 = 1 | 1 << 2 | 1 << 6 | 1 << 8;

    // In chain mode the channel follows a list of tags, each naming some data to send.
    /// The data follows this tag; the next tag follows the data.
    const CNT: u128 = 1;
    /// The data is elsewhere in memory, at the tag's address; the next tag follows this one.
    const REF: u128 = 3;
    /// The data follows this tag, and the transfer ends after it.
    const END: u128 = 7;

    /// A chain tag: what kind, how many quadwords, where (for `REF`), and the two VIF
    /// commands that travel in its upper half, just in front of the data.
    fn tag(kind: u128, quadwords: usize, address: u32, commands: [u32; 2]) -> u128 {
        quadwords as u128
            | kind << 28
            | (address as u128) << 32
            | (commands[0] as u128) << 64
            | (commands[1] as u128) << 96
    }
    /// VIF1 status: bits 0-1 what it is doing (0 = idle), bit 2 = VU1 is running.
    const VIF1_STAT: Reg<u32> = Reg::at(0x1000_3C00);
    /// GIF status: bits 10-11 which path is sending to the GS (0 = none), bit 9 = output in progress.
    const GIF_STAT: Reg<u32> = Reg::at(0x1000_3020);

    // VIF commands ("VIFcodes"): the command number is in the top byte.
    const NOP: u32 = 0;
    /// How unpacked data is spread over memory: write 1 quadword, skip 0.
    const STCYCL: u32 = 0x0100_0101;
    /// Wait until the program has finished and its output has gone to the GS.
    const FLUSH: u32 = 0x1100_0000;
    /// Run the program at the address in the low bits (0: the plain program).
    const MSCAL: u32 = 0x1400_0000;
    /// The number the program reads with `xitop`: here, how many triangles the batch has.
    const ITOP: u32 = 0x0400_0000;
    /// Where batches are unpacked (`xtop`): address 0, with no second buffer.
    const BASE: u32 = 0x0300_0000;
    const OFFSET: u32 = 0x0200_0000;
    /// Load a program: `num` instructions (bits 16-23) at the address in the low bits.
    const MPG: u32 = 0x4A00_0000;
    /// Copy `num` quadwords (bits 16-23) of four 32-bit values each to an address (bits 0-9).
    const UNPACK_V4_32: u32 = 0x6C00_0000;

    /// Longest we wait for VU1 before giving up on it, in loop turns (roughly a quarter second).
    const PATIENCE: u32 = 4_000_000;

    /// The second vector unit (VU1), with the mesh programs loaded.
    pub struct Vu1 {
        /// The VIF packet being sent; kept to reuse its memory.
        packet: Vec<u128>,
        /// A chain of tags, commands and data queued by `draw`, sent together by `flush`.
        queued: Vec<u128>,
        /// The chain that [`Vu1::start`] sent last: the hardware may still be reading it.
        running: Vec<u128>,
        /// Once the programs with fog and moving texture points have been queued for
        /// loading (see [`Vu1::load_fog_programs`]): what queues a batch for them.
        fog: Option<DrawExtended>,
    }

    /// Waits until `idle` says so. False if it never does: VU1 is stuck.
    fn wait_until(idle: impl Fn() -> bool) -> bool {
        (0..PATIENCE).any(|_| idle())
    }

    impl Vu1 {
        /// Resets VIF1 and VU1 and loads the program. `None` if VU1 does not respond.
        pub fn new() -> Option<Vu1> {
            // The kernel's reset call also switches off interrupt sources that were on (found
            // on a console: the vertical-blank interrupt, after which waiting for the next
            // frame never returned). Note what is enabled, reset, and enable it again.
            const INTC_MASK: Reg<u32> = Reg::at(0x1000_F010);
            let enabled = INTC_MASK.read();
            unsafe {
                ps2_sys::kernel::ResetEE(ps2_sys::kernel::INIT_VU1 | ps2_sys::kernel::INIT_VIF1);
                for source in 0..15 {
                    if enabled >> source & 1 == 1 && INTC_MASK.read() >> source & 1 == 0 {
                        ps2_sys::kernel::EnableIntc(source);
                    }
                }
            }
            let mut vu1 = Vu1 {
                packet: Vec::new(),
                queued: Vec::new(),
                running: Vec::new(),
                fog: None,
            };
            // MPG's data must start on an 8-byte boundary: a NOP in front puts it there.
            let mut words = Vec::new();
            for (program, at) in [(PROGRAM, 0), (LIT_PROGRAM, LIT_AT)] {
                words.extend([NOP, MPG | ((program.len() / 8) as u32) << 16 | at]);
                words.extend(
                    program
                        .chunks_exact(4)
                        .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])),
                );
            }
            // How unpacked data is spread over memory, and where the program finds a
            // batch: set once, they stay.
            words.extend([STCYCL, BASE, OFFSET]);
            vu1.send(&words).then_some(vu1)
        }

        /// Sends VIF commands and data by DMA. False if the transfer never finished.
        fn send(&mut self, words: &[u32]) -> bool {
            self.packet.clear();
            for chunk in words.chunks(4) {
                let mut q = [NOP; 4]; // pad the last quadword with NOPs
                q[..chunk.len()].copy_from_slice(chunk);
                self.packet.push(super::ints(q));
            }
            let start = self.packet.as_mut_ptr();
            unsafe {
                // DMA reads RAM directly: write the cache out first.
                ps2_sys::kernel::SyncDCache(
                    start as *mut c_void,
                    start.add(self.packet.len()) as *mut c_void,
                );
            }
            D1_MADR.write(start as u32);
            D1_QWC.write(self.packet.len() as u32);
            D1_CHCR.write(crate::regs::CHCR_FROM_MEMORY | crate::regs::CHCR_START);
            wait_until(|| D1_CHCR.read() & crate::regs::CHCR_START == 0)
        }

        /// Queues a batch: its data and the command to run the program on it. Nothing is
        /// sent until [`Vu1::flush`], so a frame's batches travel in one transfer and the
        /// CPU does not wait on each of them. Always true (kept for symmetry with `flush`).
        pub fn draw(&mut self, batch: &mut Batch) -> bool {
            if batch.is_empty() {
                return true;
            }
            // Fog and moving texture points need programs that may not be loaded
            // (see `load_fog_programs`); the caller asks `fog_ready` first. Not drawn.
            if batch.extended() && self.fog.is_none() {
                return true;
            }
            batch.finish();
            // Wait until the previous run has ended *and* the GS has read all of its output
            // (the program writes its output over its input, and the GS reads it after the
            // program has stopped), then unpack the batch into VU1 memory from address 0,
            // at most 255 quadwords per command, and start the program.
            for (i, part) in batch.data.chunks(255).enumerate() {
                let unpack = UNPACK_V4_32 | (part.len() as u32) << 16 | (i * 255) as u32;
                let first = if i == 0 { FLUSH } else { NOP };
                self.queued.push(tag(CNT, part.len(), 0, [first, unpack]));
                self.queued.extend_from_slice(part);
            }
            let program = program_at(batch.lit(), batch.extended());
            self.queued.push(tag(
                CNT,
                0,
                0,
                [ITOP | batch.triangles as u32, MSCAL | program],
            ));
            true
        }

        /// Like [`Vu1::draw`] for triangles that already lie in memory in VU1's layout
        /// (`corners`: nine quadwords a triangle, [`super::MAX_TRIANGLES`] at most). They
        /// are not copied: the queue only gets a pointer to them, and the hardware reads
        /// them from where they are. A mesh's triangles are laid out once and then cost
        /// the CPU nothing per frame.
        ///
        /// The hardware reads memory itself, behind the CPU's cache: data the CPU has just
        /// written may not be there yet. `changed` says the triangles were written since
        /// they were last drawn (or since [`super::settle`] was called on them), so that
        /// they are written out first. Unchanging meshes are settled once, when made.
        ///
        /// # Safety
        /// `corners` must stay where it is, unchanged, until [`Vu1::flush`] has returned.
        pub unsafe fn draw_shared(
            &mut self,
            screen: &crate::Screen,
            setup: &super::Setup,
            corners: &[u128],
            changed: bool,
        ) -> bool {
            if corners.is_empty() {
                return true;
            }
            // The hardware reads whole quadwords at addresses that are multiples of 16.
            if corners.as_ptr() as usize % 16 != 0 {
                let mut batch = Batch::new(screen, setup);
                batch.triangles(corners);
                return self.draw(&mut batch);
            }
            if setup.extended() {
                // Through the pointer `load_fog_programs` leaves, so that a game without
                // fog does not carry this path. Until then, not drawn (as in `draw`).
                return match self.fog {
                    Some(extended) => extended(self, screen, setup, corners, changed),
                    None => true,
                };
            }
            if let Some(lights) = setup.lights {
                return self.draw_shared_lit(screen, setup, lights, corners, changed);
            }
            // The settings go straight into the queue: nothing is allocated per batch.
            let (mut settings, prim) = super::settings(screen, setup);
            let triangles = corners.len() / (3 * super::CORNER);
            super::finish(&mut settings, triangles, prim);
            let unpack = |count: usize, at: usize| UNPACK_V4_32 | (count as u32) << 16 | at as u32;
            self.queued.push(tag(
                CNT,
                settings.len(),
                0,
                [FLUSH, unpack(settings.len(), 0)],
            ));
            self.queued.extend_from_slice(&settings);
            if changed {
                super::settle(corners);
            }
            for (i, part) in corners.chunks(255).enumerate() {
                self.queued.push(tag(
                    REF,
                    part.len(),
                    part.as_ptr() as u32,
                    [NOP, unpack(part.len(), settings.len() + i * 255)],
                ));
            }
            self.queued
                .push(tag(CNT, 0, 0, [ITOP | triangles as u32, MSCAL]));
            true
        }

        /// [`Vu1::draw_shared`] for a batch with coloured lights: longer settings, and
        /// the second program. Kept apart so that the plain case stays the code it was.
        #[inline(never)]
        fn draw_shared_lit(
            &mut self,
            screen: &crate::Screen,
            setup: &super::Setup,
            lights: &super::Lights,
            corners: &[u128],
            changed: bool,
        ) -> bool {
            let (mut settings, prim) = super::lit_settings(screen, setup, lights);
            let triangles = corners.len() / (3 * super::CORNER);
            super::finish(&mut settings, triangles, prim);
            let unpack = |count: usize, at: usize| UNPACK_V4_32 | (count as u32) << 16 | at as u32;
            self.queued.push(tag(
                CNT,
                settings.len(),
                0,
                [FLUSH, unpack(settings.len(), 0)],
            ));
            self.queued.extend_from_slice(&settings);
            if changed {
                super::settle(corners);
            }
            for (i, part) in corners.chunks(255).enumerate() {
                self.queued.push(tag(
                    REF,
                    part.len(),
                    part.as_ptr() as u32,
                    [NOP, unpack(part.len(), settings.len() + i * 255)],
                ));
            }
            self.queued
                .push(tag(CNT, 0, 0, [ITOP | triangles as u32, MSCAL | LIT_AT]));
            true
        }

        /// [`Vu1::draw_shared`] for a batch with fog or moving texture points: the
        /// settings and the program of one of the two programs that do those.
        #[inline(never)]
        fn draw_shared_extended(
            &mut self,
            screen: &crate::Screen,
            setup: &super::Setup,
            corners: &[u128],
            changed: bool,
        ) -> bool {
            let triangles = corners.len() / (3 * super::CORNER);
            let unpack = |count: usize, at: usize| UNPACK_V4_32 | (count as u32) << 16 | at as u32;
            let header = match setup.lights {
                Some(lights) => {
                    let (mut settings, prim) = super::lit_fog_settings(screen, setup, lights);
                    super::finish_extended(&mut settings, triangles, prim);
                    self.queued.push(tag(
                        CNT,
                        settings.len(),
                        0,
                        [FLUSH, unpack(settings.len(), 0)],
                    ));
                    self.queued.extend_from_slice(&settings);
                    settings.len()
                }
                None => {
                    let (mut settings, prim) = super::fog_settings(screen, setup);
                    super::finish_extended(&mut settings, triangles, prim);
                    self.queued.push(tag(
                        CNT,
                        settings.len(),
                        0,
                        [FLUSH, unpack(settings.len(), 0)],
                    ));
                    self.queued.extend_from_slice(&settings);
                    settings.len()
                }
            };
            if changed {
                super::settle(corners);
            }
            for (i, part) in corners.chunks(255).enumerate() {
                self.queued.push(tag(
                    REF,
                    part.len(),
                    part.as_ptr() as u32,
                    [NOP, unpack(part.len(), header + i * 255)],
                ));
            }
            let program = program_at(setup.lights.is_some(), true);
            self.queued
                .push(tag(CNT, 0, 0, [ITOP | triangles as u32, MSCAL | program]));
            true
        }

        /// Sends what is queued, if there is enough of it and the transfer before has
        /// ended, and does not wait: VU1 draws while the CPU gets the next batches ready.
        /// What the batches lie in must stay as it is until [`Vu1::flush`] has returned.
        ///
        /// Between this and the end of [`Vu1::flush`] and [`Vu1::wait`], nothing may be sent
        /// to the GS another way: it would land between two batches, and each changes the
        /// settings the other counts on.
        pub fn start(&mut self) {
            // (Each transfer costs a call to the kernel, to write the cache out.)
            const ENOUGH: usize = 100;
            if self.queued.len() >= ENOUGH && D1_CHCR.read() & crate::regs::CHCR_START == 0 {
                self.send_queue();
            }
        }

        /// Sends the queue as one chain. The one before must have been read to its end.
        fn send_queue(&mut self) {
            // The last tag ends the chain; its command waits for the last batch to finish.
            self.queued.push(tag(END, 0, 0, [FLUSH, NOP]));
            core::mem::swap(&mut self.queued, &mut self.running);
            self.queued.clear();
            let start = self.running.as_mut_ptr();
            unsafe {
                ps2_sys::kernel::SyncDCache(
                    start as *mut c_void,
                    start.add(self.running.len()) as *mut c_void,
                );
            }
            D1_QWC.write(0);
            D1_TADR.write(start as u32);
            D1_CHCR.write(CHCR_CHAIN);
        }

        /// Sends what is queued as one transfer, and waits until all of it, and what
        /// [`Vu1::start`] sent, has been read. False if VU1 is stuck.
        pub fn flush(&mut self) -> bool {
            let sent = || wait_until(|| D1_CHCR.read() & crate::regs::CHCR_START == 0);
            if !sent() {
                return false;
            }
            if self.queued.is_empty() {
                return true;
            }
            self.send_queue();
            sent()
        }

        /// Waits until VU1 has finished and everything it sent has reached the GS.
        pub fn wait(&mut self) -> bool {
            wait_until(|| {
                VIF1_STAT.read() & 0b111 == 0 && GIF_STAT.read() & (0b11 << 10 | 1 << 9) == 0
            })
        }

        /// For diagnostics: the VIF1 and GIF status registers.
        pub fn status(&self) -> (u32, u32) {
            (VIF1_STAT.read(), GIF_STAT.read())
        }

        /// Loads the two programs with fog and moving texture points into VU1, behind
        /// the other two: queued in front of the next batches, sent with them by
        /// [`Vu1::flush`] (VIF1 waits for a running program to end before it takes a
        /// new one). Once is enough; later calls do nothing. Their 1.8 KB are in the
        /// game's program only if something names this function.
        pub fn load_fog_programs(&mut self) {
            if self.fog.is_some() {
                return;
            }
            for (program, at) in [
                (FOG_PROGRAM, program_at(false, true)),
                (LIT_FOG_PROGRAM, program_at(true, true)),
            ] {
                let instructions = (program.len() / 8) as u32;
                self.queued.push(tag(
                    CNT,
                    program.len() / 16,
                    0,
                    [FLUSH, MPG | instructions << 16 | at],
                ));
                self.queued.extend(program.chunks_exact(16).map(|q| {
                    let mut bytes = [0; 16];
                    bytes.copy_from_slice(q);
                    u128::from_le_bytes(bytes)
                }));
            }
            self.fog = Some(Vu1::draw_shared_extended);
        }

        /// Whether batches with fog or moving texture points can go to VU1: once
        /// [`Vu1::load_fog_programs`] has been called. Until then the caller draws such
        /// meshes on the CPU.
        pub fn fog_ready(&self) -> bool {
            self.fog.is_some()
        }

        /// For diagnostics: `count` quadwords of VU1's data memory from address `at`.
        /// VU1's memory is visible to the CPU at 0x1100C000 while VU1 is not running.
        pub fn memory(&self, at: usize, count: usize) -> Vec<u128> {
            let base = 0x1100_C000 as *const u128;
            (0..count)
                .map(|i| unsafe { base.add(at + i).read_volatile() })
                .collect()
        }
    }
}

pub use imp::Vu1;

/// A model of VU1 that runs the assembled programs on a PC (tests only).
#[cfg(all(test, not(target_arch = "mips64")))]
#[path = "vu1_model.rs"]
mod model;

/// The assembled programs, run by the model, against their references: the bytes a
/// console loads, checked step for step on a PC.
#[cfg(all(test, not(target_arch = "mips64")))]
mod programs {
    use super::*;
    use crate::{Region, Screen};

    const PLAIN: &[u8] = include_bytes!("../vu/mesh.bin");
    const LIT: &[u8] = include_bytes!("../vu/mesh_lit.bin");
    const FOG: &[u8] = include_bytes!("../vu/mesh_fog.bin");
    const LIT_FOG: &[u8] = include_bytes!("../vu/mesh_lit_fog.bin");

    fn lights() -> Lights {
        Lights {
            towards: [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]],
            colors: [[0.5, 0.0, 0.0], [0.0, 0.25, 0.0], [4.0, 4.0, 4.0]],
            up: [0.0, 1.0, 0.0],
            sky: [0.25, 0.25, 0.5],
            ground: [0.125, 0.0, 0.0],
        }
    }

    /// A small number generator, so that the triangles are the same in every run.
    struct Numbers(u32);
    impl Numbers {
        fn next(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.0 >> 8) as f32 / (1 << 24) as f32
        }
        fn between(&mut self, low: f32, high: f32) -> f32 {
            low + (high - low) * self.next()
        }
    }

    /// Triangles all over the view and beyond it, near and far, both ways round.
    fn triangles(count: usize, seed: u32) -> Vec<u128> {
        let mut n = Numbers(seed);
        let mut data = Vec::new();
        for _ in 0..count {
            let centre = [
                n.between(-1.3, 1.3),
                n.between(-1.3, 1.3),
                n.between(-0.1, 1.2),
            ];
            let normal = {
                let v = [
                    n.between(-1.0, 1.0),
                    n.between(-1.0, 1.0),
                    n.between(-1.0, 1.0),
                ];
                let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-3);
                v.map(|x| x / length)
            };
            let color = [n.next(), n.next(), n.next(), n.next()];
            for _ in 0..3 {
                let position = [
                    centre[0] + n.between(-0.3, 0.3),
                    centre[1] + n.between(-0.3, 0.3),
                    centre[2] + n.between(-0.1, 0.1),
                ];
                data.extend(corner(position, normal, [n.next(), n.next()], color));
            }
        }
        data
    }

    /// Runs one batch through the model and its reference; the model's output must be
    /// the reference's, word for word. Returns cycles per triangle.
    fn same(program: &[u8], setup: &Setup, corners: &[u128]) -> f64 {
        let screen = Screen::init_in(Region::Ntsc);
        let mut batch = Batch::new(&screen, setup);
        batch.triangles(corners);
        batch.finish();
        let expected = batch.expected();
        let output = match (batch.lit(), batch.extended()) {
            (false, false) => OUTPUT,
            (true, false) => LIT_OUTPUT,
            (false, true) => FOG_OUTPUT,
            (true, true) => LIT_FOG_OUTPUT,
        };
        let run = model::run(program, batch.memory(), batch.len() as u16);
        assert_eq!(run.kicked, Some(output), "xgkick names the output");
        let got = &run.memory[output..output + expected.len()];
        let mut differ = 0;
        for (i, (got, want)) in got.iter().zip(&expected).enumerate() {
            if got != want {
                differ += 1;
                std::println!("  output[{i}] = {got:#034x}, reference {want:#034x}");
            }
        }
        assert_eq!(differ, 0, "the program's output differs from its reference");
        assert!(
            run.stalls.is_empty(),
            "the program waits for a result: {:?}",
            run.stalls
        );
        run.cycles as f64 / batch.len() as f64
    }

    fn base() -> Setup<'static> {
        let screen = Screen::init_in(Region::Ntsc);
        // A perspective: w = z + 0.5, so that depth (and fog) differ between corners.
        let [g0, g1, g2, g3] = guard(&screen);
        Setup {
            matrix: [
                g0,
                g1,
                [0, 1, 2, 3].map(|i| g2[i] + g3[i]),
                g3.map(|v| v * 0.5),
            ],
            to_light: [0.0, 0.6, 0.8],
            ambient: 0.25,
            double_sided: false,
            base: [255.0, 200.0, 100.0, 128.0],
            texture: None,
            cutout: None,
            see_through: false,
            skip_outside: true,
            lights: None,
            fog: None,
            scroll: [0.0; 2],
        }
    }

    fn fog() -> Option<Fog> {
        Some(Fog {
            color: [200, 190, 180],
            start: 0.6,
            end: 1.4,
        })
    }

    #[test]
    fn the_plain_programs_equal_their_references() {
        let lights = lights();
        for skip_outside in [true, false] {
            for double_sided in [false, true] {
                let setup = Setup {
                    skip_outside,
                    double_sided,
                    ..base()
                };
                let corners = triangles(MAX_TRIANGLES, 7);
                let plain = same(PLAIN, &setup, &corners);
                let lit = Setup {
                    lights: Some(&lights),
                    ..setup
                };
                let coloured = same(LIT, &lit, &corners);
                std::println!("cycles a triangle: plain {plain:.1}, coloured lights {coloured:.1}");
            }
        }
    }

    /// Fog over a world-sized view: depth (w) from about 40 to 170, a fog from 45 to 95
    /// (a game world's numbers; any work).
    #[test]
    fn fog_over_a_long_view_equals_its_reference() {
        let lights = lights();
        let near = base();
        let [g0, g1, g2, g3] = near.matrix;
        let setup = Setup {
            matrix: [
                g0,
                g1,
                [0, 1, 2, 3].map(|i| g2[i] + g3[i] * 100.0),
                g3.map(|v| v * 50.0),
            ],
            fog: Some(Fog {
                color: [170, 180, 190],
                start: 45.0,
                end: 95.0,
            }),
            ..near
        };
        let corners = triangles(MAX_TRIANGLES, 21);
        let fogged = same(FOG, &setup, &corners);
        let lit = Setup {
            lights: Some(&lights),
            ..setup
        };
        let coloured = same(LIT_FOG, &lit, &corners);
        assert_eq!((fogged.round(), coloured.round()), (73.0, 85.0));
    }

    #[test]
    fn the_programs_with_fog_equal_their_references() {
        let lights = lights();
        for (fog, scroll) in [
            (fog(), [0.0; 2]),
            (fog(), [0.25, 0.5]),
            (None, [0.75, 0.125]),
        ] {
            for skip_outside in [true, false] {
                for double_sided in [false, true] {
                    let setup = Setup {
                        skip_outside,
                        double_sided,
                        fog,
                        scroll,
                        ..base()
                    };
                    for (seed, count) in [(3, MAX_TRIANGLES), (11, 1), (12, 2), (13, 37)] {
                        let corners = triangles(count, seed);
                        let fogged = same(FOG, &setup, &corners);
                        let lit = Setup {
                            lights: Some(&lights),
                            ..setup
                        };
                        let coloured = same(LIT_FOG, &lit, &corners);
                        if count == MAX_TRIANGLES {
                            std::println!(
                                "cycles a triangle: fog {fogged:.1}, coloured lights and fog {coloured:.1}"
                            );
                        }
                    }
                }
            }
        }
    }
}
