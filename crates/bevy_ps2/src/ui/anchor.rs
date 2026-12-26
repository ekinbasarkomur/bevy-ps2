//! Places at the edges of the screen.
//!
//! The screen is 640 pixels wide and 512 (PAL) or 448 (NTSC) high, and a TV with a
//! picture tube does not show all of it: the outermost part is hidden behind the edge
//! of the tube (overscan), more on some sets than on others. So a score belongs neither
//! at a place worked out for one height nor right in the corner. An [`Anchor`] says
//! "top right" and the plugin puts the entity there, inside the [`SafeArea`].
use super::{Bar, NineSlice};
use crate::render::{Display, Parallax, Quad, Sprite, Text};
use crate::text::{Align, TextStyle, VAlign};
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_transform::components::Transform;

/// How much of the picture's edge to keep clear, in pixels: `x` at the left and at the
/// right, `y` at the top and at the bottom. [`Anchor`]s stay inside it.
///
/// The default, 32 and 24, is a twentieth of the picture on each side: the part
/// broadcasters call *action safe*, which nearly every TV with a tube shows. For text
/// that must be readable on every set, twice that (64 and 48, *title safe*) is the
/// cautious choice; on a flat screen, which shows everything, 0 would do. A game can
/// let the player set it.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct SafeArea {
    /// Pixels kept free at the left and at the right. 32 by default.
    pub x: f32,
    /// Pixels kept free at the top and at the bottom. 24 by default.
    pub y: f32,
}

impl Default for SafeArea {
    fn default() -> Self {
        SafeArea { x: 32.0, y: 24.0 }
    }
}

/// Keeps its entity at an edge, a corner or the centre of the screen, on PAL and NTSC
/// alike: the plugin sets the `x` and `y` of the entity's `Transform` every frame (and
/// leaves `z` alone).
///
/// What is lined up is the entity's edge, not its middle: a [`Quad`], [`Sprite`],
/// [`NineSlice`], [`Bar`] or [`Text`] at `TOP_RIGHT` has its top right corner in the
/// safe area's top right corner. An entity with none of those (a [`Menu`](super::Menu),
/// a parent of other things) is a point. `offset` then moves it, +x right and +y up as
/// everywhere.
///
/// An anchored entity stays put when the 2D camera moves ([`Parallax::FIXED`] is added
/// with it). Anchors are for entities without a parent; give children a place relative
/// to an anchored parent.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[require(Transform, Parallax = Parallax::FIXED)]
pub struct Anchor {
    /// Which side: `Left`, `Centre` or `Right`.
    pub x: Align,
    /// `Top`, `Centre` or `Bottom`.
    pub y: VAlign,
    /// Pixels from that place, +x right, +y up.
    pub offset: Vec2,
    /// Stay inside the [`SafeArea`] (true), or go to the very edge of the picture
    /// (false: for a background or a bar across the whole screen).
    pub safe: bool,
}

impl Anchor {
    /// The top left corner of the safe area.
    pub const TOP_LEFT: Anchor = Anchor::new(Align::Left, VAlign::Top);
    /// The middle of the top edge.
    pub const TOP: Anchor = Anchor::new(Align::Centre, VAlign::Top);
    /// The top right corner.
    pub const TOP_RIGHT: Anchor = Anchor::new(Align::Right, VAlign::Top);
    /// The middle of the left edge.
    pub const LEFT: Anchor = Anchor::new(Align::Left, VAlign::Centre);
    /// The centre of the screen.
    pub const CENTRE: Anchor = Anchor::new(Align::Centre, VAlign::Centre);
    /// The middle of the right edge.
    pub const RIGHT: Anchor = Anchor::new(Align::Right, VAlign::Centre);
    /// The bottom left corner.
    pub const BOTTOM_LEFT: Anchor = Anchor::new(Align::Left, VAlign::Bottom);
    /// The middle of the bottom edge.
    pub const BOTTOM: Anchor = Anchor::new(Align::Centre, VAlign::Bottom);
    /// The bottom right corner.
    pub const BOTTOM_RIGHT: Anchor = Anchor::new(Align::Right, VAlign::Bottom);

    /// At this side and this height of the safe area.
    pub const fn new(x: Align, y: VAlign) -> Self {
        Anchor {
            x,
            y,
            offset: Vec2::ZERO,
            safe: true,
        }
    }

    /// The same anchor moved by (`x`, `y`) pixels, +x right, +y up.
    pub const fn offset(mut self, x: f32, y: f32) -> Self {
        self.offset = Vec2::new(x, y);
        self
    }

    /// The same anchor measured from the very edge of the picture.
    pub const fn edge(mut self) -> Self {
        self.safe = false;
        self
    }

    /// Where an entity belongs on a screen of `screen` pixels: the place of its own
    /// point, when what it draws reaches from `low` to `high` around that point (both
    /// in pixels, +x right, +y up; `low` is the bottom left).
    pub fn position(&self, screen: Vec2, safe: SafeArea, low: Vec2, high: Vec2) -> Vec2 {
        let margin = if self.safe {
            // (A margin can leave nothing: then everything is at the centre.)
            Vec2::new(safe.x, safe.y).clamp(Vec2::ZERO, screen / 2.0)
        } else {
            Vec2::ZERO
        };
        let edge = screen / 2.0 - margin;
        let x = match self.x {
            Align::Left => -edge.x - low.x,
            Align::Centre => -(low.x + high.x) / 2.0,
            Align::Right => edge.x - high.x,
        };
        let y = match self.y {
            VAlign::Top => edge.y - high.y,
            VAlign::Centre => -(low.y + high.y) / 2.0,
            VAlign::Bottom => -edge.y - low.y,
        };
        Vec2::new(x, y) + self.offset
    }
}

/// How far a text reaches around its entity's point, given its size and how it is
/// lined up: (bottom left, top right).
pub(crate) fn text_reach(size: Vec2, align: Align, valign: VAlign) -> (Vec2, Vec2) {
    let left = match align {
        Align::Left => 0.0,
        Align::Centre => -size.x / 2.0,
        Align::Right => -size.x,
    };
    let bottom = match valign {
        VAlign::Top => -size.y,
        VAlign::Centre => -size.y / 2.0,
        VAlign::Bottom => 0.0,
    };
    (
        Vec2::new(left, bottom),
        Vec2::new(left + size.x, bottom + size.y),
    )
}

/// What an anchored entity can be drawn as.
type Drawn = (
    Option<&'static Quad>,
    Option<&'static Sprite>,
    Option<&'static NineSlice>,
    Option<&'static Bar>,
    Option<&'static Text>,
    Option<&'static TextStyle>,
);

/// Puts every anchored entity in its place.
pub(crate) fn place(
    display: Res<Display>,
    safe: Res<SafeArea>,
    mut anchored: Query<(&Anchor, &mut Transform, Drawn)>,
) {
    let screen = Vec2::new(display.screen.width as f32, display.screen.height as f32);
    for (anchor, mut transform, (quad, sprite, nine, bar, text, style)) in &mut anchored {
        let scale = transform.scale.truncate();
        // Centred things reach half their size each way.
        let centred = |size: Vec2| (-size * scale / 2.0, size * scale / 2.0);
        let (low, high) = if let Some(quad) = quad {
            centred(quad.size)
        } else if let Some(sprite) = sprite {
            centred(sprite.size)
        } else if let Some(nine) = nine {
            centred(nine.size.round())
        } else if let Some(bar) = bar {
            centred(bar.size.round())
        } else if let Some(text) = text {
            match style {
                Some(style) => {
                    let (width, height) = display.measure_text(&text.text, text.scale, style);
                    text_reach(
                        Vec2::new(width as f32, height as f32),
                        style.align,
                        style.valign,
                    )
                }
                None => {
                    let (width, height) = ps2_gs::Font::measure(&text.text, text.scale);
                    centred(Vec2::new(width as f32, height as f32))
                }
            }
        } else {
            (Vec2::ZERO, Vec2::ZERO)
        };
        let at = anchor.position(screen, *safe, low, high);
        if transform.translation.x != at.x || transform.translation.y != at.y {
            transform.translation.x = at.x;
            transform.translation.y = at.y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAL: Vec2 = Vec2::new(640.0, 512.0);
    const NTSC: Vec2 = Vec2::new(640.0, 448.0);
    const SAFE: SafeArea = SafeArea { x: 32.0, y: 24.0 };

    /// Something 100 by 20 pixels, centred on its entity.
    const LOW: Vec2 = Vec2::new(-50.0, -10.0);
    const HIGH: Vec2 = Vec2::new(50.0, 10.0);

    #[test]
    fn corners_are_inside_the_safe_area_on_both_screens() {
        // Top left: its left edge at −320 + 32, its top edge at half the height − 24.
        assert_eq!(
            Anchor::TOP_LEFT.position(PAL, SAFE, LOW, HIGH),
            Vec2::new(-238.0, 222.0)
        );
        assert_eq!(
            Anchor::TOP_LEFT.position(NTSC, SAFE, LOW, HIGH),
            Vec2::new(-238.0, 190.0)
        );
        assert_eq!(
            Anchor::BOTTOM_RIGHT.position(PAL, SAFE, LOW, HIGH),
            Vec2::new(238.0, -222.0)
        );
        assert_eq!(
            Anchor::BOTTOM_RIGHT.position(NTSC, SAFE, LOW, HIGH),
            Vec2::new(238.0, -190.0)
        );
    }

    #[test]
    fn edges_and_the_centre() {
        assert_eq!(
            Anchor::TOP.position(PAL, SAFE, LOW, HIGH),
            Vec2::new(0.0, 222.0)
        );
        assert_eq!(
            Anchor::BOTTOM.position(NTSC, SAFE, LOW, HIGH),
            Vec2::new(0.0, -190.0)
        );
        assert_eq!(
            Anchor::LEFT.position(NTSC, SAFE, LOW, HIGH),
            Vec2::new(-238.0, 0.0)
        );
        assert_eq!(
            Anchor::RIGHT.position(PAL, SAFE, LOW, HIGH),
            Vec2::new(238.0, 0.0)
        );
        assert_eq!(Anchor::CENTRE.position(PAL, SAFE, LOW, HIGH), Vec2::ZERO);
    }

    #[test]
    fn an_offset_moves_it_and_edge_ignores_the_safe_area() {
        assert_eq!(
            Anchor::TOP_RIGHT
                .offset(-8.0, -4.0)
                .position(PAL, SAFE, LOW, HIGH),
            Vec2::new(230.0, 218.0)
        );
        assert_eq!(
            Anchor::TOP_RIGHT.edge().position(NTSC, SAFE, LOW, HIGH),
            Vec2::new(270.0, 214.0)
        );
        // Another margin.
        let wide = SafeArea { x: 64.0, y: 48.0 };
        assert_eq!(
            Anchor::BOTTOM_LEFT.position(PAL, wide, LOW, HIGH),
            Vec2::new(-206.0, -198.0)
        );
    }

    #[test]
    fn a_point_and_an_entity_that_is_not_centred() {
        // A point: the anchor's place itself.
        assert_eq!(
            Anchor::TOP_LEFT.position(PAL, SAFE, Vec2::ZERO, Vec2::ZERO),
            Vec2::new(-288.0, 232.0)
        );
        // Text of 80 by 16 pixels that ends at its entity and hangs below it.
        let (low, high) = text_reach(Vec2::new(80.0, 16.0), Align::Right, VAlign::Top);
        assert_eq!((low, high), (Vec2::new(-80.0, -16.0), Vec2::ZERO));
        // Top right: the entity is the corner. Bottom left: up and right by the size.
        assert_eq!(
            Anchor::TOP_RIGHT.position(PAL, SAFE, low, high),
            Vec2::new(288.0, 232.0)
        );
        assert_eq!(
            Anchor::BOTTOM_LEFT.position(PAL, SAFE, low, high),
            Vec2::new(-208.0, -216.0)
        );
        // Centred text reaches half its size each way.
        assert_eq!(
            text_reach(Vec2::new(80.0, 16.0), Align::Centre, VAlign::Centre),
            (Vec2::new(-40.0, -8.0), Vec2::new(40.0, 8.0))
        );
    }
}
