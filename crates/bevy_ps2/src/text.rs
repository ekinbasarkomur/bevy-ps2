//! Laying text out: measuring it, breaking it into lines, lining the lines up, and fonts
//! made from a picture.
//!
//! A [`crate::Text`] alone is drawn as it always was: in the built-in font, centred on
//! its entity. A [`TextStyle`] beside it adds the rest. Nothing here takes memory while
//! the game runs: lines are found again each time they are needed, as slices of the text.
use crate::Color;
use crate::render::TextureId;
use bevy_ecs::lifecycle::HookContext;
use bevy_ecs::prelude::*;
use bevy_ecs::world::DeferredWorld;

/// The first and last characters a [`FontId`] font has pictures for: space to `~`.
const FIRST: u32 = 32;
const LAST: u32 = 126;
/// How many characters that is.
pub const FONT_GLYPHS: usize = (LAST - FIRST + 1) as usize;
/// Characters in each row of a font's picture.
pub const FONT_COLUMNS: u32 = 16;

/// Where a text's lines are, left to right, relative to its entity.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Align {
    /// Every line starts at the entity.
    Left,
    /// Every line is centred on the entity.
    #[default]
    Centre,
    /// Every line ends at the entity.
    Right,
}

/// Where a text is, top to bottom, relative to its entity.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum VAlign {
    /// The first line's top is at the entity.
    Top,
    /// The lines together are centred on the entity.
    #[default]
    Centre,
    /// The last line's bottom is at the entity.
    Bottom,
}

/// How a [`crate::Text`] on the same entity is laid out and drawn. Everything is off by
/// default; set the fields you want and leave the rest to `..Default::default()`.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[component(on_add = enlist)]
pub struct TextStyle {
    /// Where the lines are, left to right, relative to the entity. `Centre` by default.
    pub align: Align,
    /// Where the text is, top to bottom, relative to the entity. `Centre` by default.
    pub valign: VAlign,
    /// Lines longer than this many pixels are broken between words; 0 = never.
    pub wrap: u32,
    /// A copy of the text in this colour, one font pixel to the right and down, behind it.
    pub shadow: Option<Color>,
    /// Copies of the text in this colour one font pixel up, down, left and right, behind it.
    pub outline: Option<Color>,
    /// A font loaded with `Display::load_font`; `None` = the built-in one.
    pub font: Option<FontId>,
}

/// A font made from a picture, loaded with `Display::load_font` or `Display::load_font_image`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FontId(pub(crate) u32);

/// A font made from a picture: the characters from space to `~` in a grid of cells,
/// sixteen to a row, each character at the left of its cell.
#[derive(Clone, Copy)]
pub(crate) struct PictureFont {
    pub texture: TextureId,
    /// Width and height of a cell, in texels.
    pub cell: (u32, u32),
    /// How far each character moves the pen, in texels.
    pub widths: [u8; FONT_GLYPHS],
}

impl PictureFont {
    /// Which cell a character is in: its own, or `?`'s if the font does not have it.
    pub fn glyph(c: char) -> u32 {
        match c as u32 {
            code @ FIRST..=LAST => code - FIRST,
            _ => '?' as u32 - FIRST,
        }
    }
}

/// Widths for a font whose picture is `pixels` (`0xAABBGGRR`, `width` to a row): each
/// character is as wide as its drawing, measured from the left of its cell to its last
/// pixel that is not transparent, plus one texel of space. A cell with nothing in it
/// (the space) is half a cell wide.
pub(crate) fn measure_glyphs(pixels: &[u32], width: u32, cell: (u32, u32)) -> [u8; FONT_GLYPHS] {
    let mut widths = [0u8; FONT_GLYPHS];
    for (glyph, advance) in widths.iter_mut().enumerate() {
        let (left, top) = (
            glyph as u32 % FONT_COLUMNS * cell.0,
            glyph as u32 / FONT_COLUMNS * cell.1,
        );
        let inked = |x: u32| {
            (0..cell.1).any(|y| {
                pixels
                    .get(((top + y) * width + left + x) as usize)
                    .is_some_and(|pixel| pixel >> 24 != 0)
            })
        };
        *advance = match (0..cell.0).rev().find(|x| inked(*x)) {
            Some(last) => (last + 2).min(255) as u8,
            None => (cell.0 / 2).min(255) as u8,
        };
    }
    widths
}

/// What laying text out needs to know about a font at a size.
#[derive(Clone, Copy)]
pub(crate) struct Metrics<'a> {
    /// `None`: every character is `cell_width` wide (the built-in font).
    pub widths: Option<&'a [u8; FONT_GLYPHS]>,
    /// Texels.
    pub cell: (u32, u32),
    /// Pixels a texel.
    pub scale: i32,
}

impl<'a> Metrics<'a> {
    /// The built-in font: 8x8 cells, every character as wide as its cell.
    pub fn built_in(scale: i32) -> Self {
        Metrics {
            widths: None,
            cell: (ps2_gs::font::CELL, ps2_gs::font::CELL),
            scale,
        }
    }

    pub fn of(font: Option<&'a PictureFont>, scale: i32) -> Self {
        match font {
            Some(font) => Metrics {
                widths: Some(&font.widths),
                cell: font.cell,
                scale,
            },
            None => Self::built_in(scale),
        }
    }

    /// Pixels a character moves the pen.
    pub fn advance(&self, c: char) -> i32 {
        let texels = match self.widths {
            Some(widths) => widths[PictureFont::glyph(c) as usize] as i32,
            None => self.cell.0 as i32,
        };
        texels * self.scale
    }

    /// Pixels from one line to the next.
    pub fn line_height(&self) -> i32 {
        self.cell.1 as i32 * self.scale
    }

    /// The lines `text` makes when no line may be wider than `wrap` pixels (0: only
    /// `\n` breaks a line).
    pub fn lines(self, text: &'a str, wrap: u32) -> Lines<'a> {
        Lines {
            metrics: self,
            rest: Some(text),
            wrap: wrap as i32,
        }
    }

    /// Width of the widest line and height of all lines, in pixels.
    pub fn measure(self, text: &'a str, wrap: u32) -> (i32, i32) {
        let (mut widest, mut lines) = (0, 0);
        for (_, width) in self.lines(text, wrap) {
            widest = widest.max(width);
            lines += 1;
        }
        (widest, lines * self.line_height())
    }
}

/// Goes through a text line by line: each line with its width in pixels. There is always
/// at least one line, and `\n` always starts another, even an empty one.
pub(crate) struct Lines<'a> {
    metrics: Metrics<'a>,
    /// What has not been given out yet; `None` once the last line has been.
    rest: Option<&'a str>,
    wrap: i32,
}

impl<'a> Iterator for Lines<'a> {
    type Item = (&'a str, i32);

    fn next(&mut self) -> Option<Self::Item> {
        let text = self.rest?;
        let mut width = 0;
        // The last space a line could be broken at: where it is and the width before it.
        let mut gap: Option<(usize, i32)> = None;
        for (index, c) in text.char_indices() {
            if c == '\n' {
                self.rest = Some(&text[index + 1..]);
                return Some((&text[..index], width));
            }
            let advance = self.metrics.advance(c);
            if self.wrap > 0 && index > 0 && width + advance > self.wrap && c != ' ' {
                // Too long: break at the last space, or inside the word if it has none.
                let (end, width, next) = match gap {
                    Some((space, before)) => (space, before, space + 1),
                    None => (index, width, index),
                };
                // The spaces a line is broken at are not carried to the next line.
                self.rest = Some(text[next..].trim_start_matches(' '));
                return Some((&text[..end], width));
            }
            if c == ' ' {
                // (Several spaces in a row: break before the first.)
                if !text[..index].ends_with(' ') {
                    gap = Some((index, width));
                }
            }
            width += advance;
        }
        self.rest = None;
        Some((text, width))
    }
}

/// The first [`TextStyle`] of a game puts [`list`] on the plugin's list of late jobs
/// (see [`crate::jobs`]): a game without one has no code for laying text out.
fn enlist(mut world: DeferredWorld, _: HookContext) {
    crate::jobs::enlist_late::<TextStyle>(&mut world, list);
}

/// The styles' job: lists every entity's [`TextStyle`] for the renderer, in the order
/// of the entities' numbers.
fn list(world: &mut World, state: &mut crate::jobs::State, _: core::time::Duration) {
    let Some(flat) = crate::render::flat(world) else {
        return;
    };
    flat.draw_styled = Some(crate::render::draw_styled_text);
    let mut styles = core::mem::take(&mut flat.styles);
    styles.clear();
    crate::jobs::each::<(Entity, &TextStyle)>(world, state, |(entity, style)| {
        // Grows until it has held the most styles there have been at once.
        styles.push((entity, *style));
    });
    crate::jobs::in_entity_order(&mut styles, |(entity, _)| *entity);
    if let Some(flat) = crate::render::flat(world) {
        flat.styles = styles;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    fn lines(text: &str, wrap: u32) -> Vec<(&str, i32)> {
        Metrics::built_in(1).lines(text, wrap).collect()
    }

    #[test]
    fn measuring_agrees_with_the_built_in_font() {
        for text in ["", "A", "HELLO", "TWO\nLINES", "A\n\nB", "END\n"] {
            for scale in [1, 2, 3] {
                assert_eq!(
                    Metrics::built_in(scale).measure(text, 0),
                    ps2_gs::Font::measure(text, scale),
                    "{text:?} at {scale}"
                );
            }
        }
    }

    #[test]
    fn newlines_break_lines() {
        assert_eq!(lines("", 0), [("", 0)]);
        assert_eq!(lines("AB\nC", 0), [("AB", 16), ("C", 8)]);
        assert_eq!(lines("AB\n", 0), [("AB", 16), ("", 0)]);
    }

    #[test]
    fn long_lines_break_between_words() {
        // Six characters fit in 48 pixels.
        assert_eq!(
            lines("THE QUICK FOX", 48),
            [("THE", 24), ("QUICK", 40), ("FOX", 24)]
        );
        // "THE FOX" is seven characters wide; "A BC D" is exactly six.
        assert_eq!(lines("A BC D", 48), [("A BC D", 48)]);
        assert_eq!(lines("A BC DE", 48), [("A BC", 32), ("DE", 16)]);
        // A line that ends in a space that does not fit keeps going on the next line
        // without it.
        assert_eq!(lines("ABCDEF GH", 48), [("ABCDEF", 48), ("GH", 16)]);
    }

    #[test]
    fn a_word_longer_than_the_box_is_cut() {
        assert_eq!(
            lines("ABCDEFGHIJ K", 32),
            [("ABCD", 32), ("EFGH", 32), ("IJ K", 32)]
        );
        // Narrower than one character: one character a line, never none.
        assert_eq!(lines("ABC", 4), [("A", 8), ("B", 8), ("C", 8)]);
    }

    #[test]
    fn wrapping_keeps_newlines() {
        assert_eq!(
            lines("AB CD\nEF GH IJ", 40),
            [("AB CD", 40), ("EF GH", 40), ("IJ", 16)]
        );
        assert_eq!(Metrics::built_in(2).measure("AB CD EF", 80), (80, 32));
    }

    #[test]
    fn a_picture_font_has_its_own_widths() {
        let mut font = PictureFont {
            texture: TextureId::for_tests(0),
            cell: (8, 10),
            widths: [6; FONT_GLYPHS],
        };
        font.widths[PictureFont::glyph('i') as usize] = 2;
        font.widths[PictureFont::glyph(' ') as usize] = 3;
        let metrics = Metrics::of(Some(&font), 2);
        assert_eq!(metrics.measure("Hi", 0), (16, 20));
        assert_eq!(metrics.measure("i i\nii", 0), (14, 40));
        // A character the font does not have is as wide as its "?".
        assert_eq!(metrics.advance('\u{e9}'), metrics.advance('?'));
    }

    #[test]
    fn glyph_widths_are_measured_from_the_picture() {
        // Cells of 4x2 texels, sixteen to a row: "!" (cell 1) is one texel wide, "#"
        // (cell 3) fills its cell, and "0" (cell 16, the second row) is two wide.
        let width = 64;
        let mut pixels = alloc::vec![0u32; (width * 12) as usize];
        pixels[4] = 0x8000_0000;
        for x in 12..16 {
            pixels[(width + x) as usize] = 0x80FF_FFFF;
        }
        pixels[(2 * width + 1) as usize] = 0x80FF_FFFF;
        let widths = measure_glyphs(&pixels, width, (4, 2));
        assert_eq!(widths[0], 2); // the space: half a cell
        assert_eq!(widths[1], 2); // one texel and one of space
        assert_eq!(widths[3], 5);
        assert_eq!(widths[16], 3);
    }
}
