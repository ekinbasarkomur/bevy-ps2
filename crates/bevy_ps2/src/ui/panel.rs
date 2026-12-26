//! Panels and bars.
//!
//! A [`NineSlice`] makes a panel of any size from one small picture: the picture is cut
//! into three by three pieces; the four corners are drawn as they are, the four edges
//! are stretched along their side, and the middle is stretched both ways. A [`Bar`] is a
//! meter: a rectangle filled from the left as far as its value says.
//!
//! Both are drawn with ordinary [`Sprite`]s and [`Quad`]s: the plugin keeps them as
//! children of the entity (nine for a panel, two for a bar) and sets them again only
//! when the component changes.
use crate::Color;
use crate::render::{Display, Parallax, Quad, Sprite, TextureId};
use bevy_ecs::hierarchy::ChildOf;
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_transform::components::Transform;

/// A rectangle as (left, top, right, bottom).
type Rect<T> = (T, T, T, T);

/// A panel stretched from a picture whose corners keep their size. Centred on its
/// entity, like a [`Sprite`]. Change `size` (or anything else) at any time.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[require(Transform)]
pub struct NineSlice {
    /// The picture the panel is stretched from.
    pub texture: TextureId,
    /// The part of the texture that is the panel's picture, as (left, top, right,
    /// bottom) in texels; `None` = all of it. (A frame of a sheet:
    /// `Some(sheet.region(n))`.)
    pub region: Option<(u32, u32, u32, u32)>,
    /// How many texels from each side of the picture are corner and edge.
    pub border: u32,
    /// Screen pixels a texel of the corners and edges: 2 doubles them.
    pub scale: u32,
    /// Width and height of the whole panel on screen, in pixels.
    pub size: Vec2,
    /// As for a [`Sprite`].
    pub tint: Color,
    /// 255 = as opaque as the texture says, 0 = invisible.
    pub opacity: u8,
}

impl NineSlice {
    /// A panel of `size` pixels from the whole of `texture`, with corners of `border`
    /// texels drawn at their own size.
    pub fn new(texture: TextureId, border: u32, size: Vec2) -> Self {
        NineSlice {
            texture,
            region: None,
            border,
            scale: 1,
            size,
            tint: ps2_gs::Rgb(255, 255, 255),
            opacity: 255,
        }
    }

    /// The same panel from a part of its texture.
    pub fn region(mut self, region: (u32, u32, u32, u32)) -> Self {
        self.region = Some(region);
        self
    }

    /// The same panel with corners and edges `scale` times their size.
    pub fn scale(mut self, scale: u32) -> Self {
        self.scale = scale;
        self
    }
}

/// The nine pieces of a panel of `size` pixels: for each, where it is on the panel
/// (pixels from the panel's top-left corner) and which part of the texture it shows.
/// Row by row from the top left. A panel too small for its corners gets smaller corners.
pub(crate) fn slices(
    region: Rect<u32>,
    border: u32,
    scale: u32,
    size: (i32, i32),
) -> [(Rect<i32>, Rect<u32>); 9] {
    let (left, top, right, bottom) = region;
    let (texels_w, texels_h) = (right.saturating_sub(left), bottom.saturating_sub(top));
    // The border in texels, at most half the picture; and on screen, at most half the panel.
    let (cut_x, cut_y) = (border.min(texels_w / 2), border.min(texels_h / 2));
    let (width, height) = (size.0.max(0), size.1.max(0));
    let scale = scale.max(1) as i32;
    let (edge_x, edge_y) = (
        (cut_x as i32 * scale).min(width / 2),
        (cut_y as i32 * scale).min(height / 2),
    );
    let xs = [0, edge_x, width - edge_x, width];
    let ys = [0, edge_y, height - edge_y, height];
    let us = [left, left + cut_x, right - cut_x, right];
    let vs = [top, top + cut_y, bottom - cut_y, bottom];
    let mut pieces = [((0, 0, 0, 0), (0, 0, 0, 0)); 9];
    for (number, piece) in pieces.iter_mut().enumerate() {
        let (column, row) = (number % 3, number / 3);
        *piece = (
            (xs[column], ys[row], xs[column + 1], ys[row + 1]),
            (us[column], vs[row], us[column + 1], vs[row + 1]),
        );
    }
    pieces
}

/// The nine sprites of a panel, which are its children.
#[derive(Component)]
pub(crate) struct Slices([Entity; 9]);

/// A meter: a rectangle of `size` pixels, centred on its entity, of which the left
/// `value` part is filled. Write `value` when what it shows changes (and only then: a
/// write is what makes the plugin redraw it).
#[derive(Component, Clone, Copy, PartialEq, Debug)]
#[require(Transform)]
pub struct Bar {
    /// Width and height of the whole bar on screen, in pixels.
    pub size: Vec2,
    /// How full: 0 to 1.
    pub value: f32,
    /// The colour of the filled part.
    pub fill: Color,
    /// The colour of the empty part; `None` = nothing is drawn there.
    pub back: Option<Color>,
}

impl Bar {
    /// A full bar of `size` pixels in `fill` over `back`.
    pub fn new(size: Vec2, fill: Color, back: Color) -> Self {
        Bar {
            size,
            value: 1.0,
            fill,
            back: Some(back),
        }
    }

    /// The same bar filled to `value` (0 to 1).
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// Width in pixels of the filled part.
    pub fn filled(&self) -> f32 {
        filled(self.size.x, self.value)
    }
}

/// How many of `width` pixels are filled at `value`: whole pixels, and nothing for a
/// value that is not a number.
pub(crate) fn filled(width: f32, value: f32) -> f32 {
    let value = if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    };
    bevy_math::ops::round(width.max(0.0) * value)
}

/// The two quads of a bar, which are its children: the back and the fill.
#[derive(Component)]
pub(crate) struct BarQuads([Entity; 2]);

/// How far in front of the bar's back its fill is: both are in front of what the
/// bar's own `translation.z` is in front of.
const FILL_Z: f32 = 0.01;

/// A child follows the camera as its parent does. Only said when the child is new or the
/// parent's [`Parallax`] has changed.
fn follow(commands: &mut Commands, child: Entity, parallax: &Option<Ref<Parallax>>, new: bool) {
    if let Some(parallax) = parallax
        && (new || parallax.is_changed())
    {
        commands.entity(child).insert(**parallax);
    }
}

/// Makes or updates the sprites of every panel and the quads of every bar that changed.
#[allow(clippy::type_complexity)]
pub(crate) fn lay_out(
    mut commands: Commands,
    display: Res<Display>,
    panels: Query<
        (Entity, &NineSlice, Option<&Slices>, Option<Ref<Parallax>>),
        Or<(Changed<NineSlice>, Changed<Parallax>)>,
    >,
    bars: Query<
        (Entity, &Bar, Option<&BarQuads>, Option<Ref<Parallax>>),
        Or<(Changed<Bar>, Changed<Parallax>)>,
    >,
    mut sprites: Query<(&mut Sprite, &mut Transform), With<ChildOf>>,
    mut quads: Query<(&mut Quad, &mut Transform), (With<ChildOf>, Without<Sprite>)>,
) {
    for (panel, nine, children, parallax) in &panels {
        let region = nine.region.unwrap_or_else(|| {
            let (width, height) = display.texture_size(nine.texture);
            (0, 0, width, height)
        });
        // Whole pixels, so that the pieces meet without a gap wherever the panel is.
        let (width, height) = (
            bevy_math::ops::round(nine.size.x) as i32,
            bevy_math::ops::round(nine.size.y) as i32,
        );
        let pieces = slices(region, nine.border, nine.scale, (width, height));
        let mut made = [Entity::PLACEHOLDER; 9];
        for (number, (on_panel, texels)) in pieces.iter().enumerate() {
            let size = Vec2::new(
                (on_panel.2 - on_panel.0) as f32,
                (on_panel.3 - on_panel.1) as f32,
            );
            let sprite = Sprite {
                texture: nine.texture,
                size,
                region: Some(*texels),
                tint: nine.tint,
                opacity: nine.opacity,
            };
            // The piece's centre from the panel's centre, +y up.
            let at = Transform::from_xyz(
                (on_panel.0 + on_panel.2) as f32 / 2.0 - width as f32 / 2.0,
                height as f32 / 2.0 - (on_panel.1 + on_panel.3) as f32 / 2.0,
                0.0,
            );
            let child = match children {
                Some(Slices(children)) => {
                    if let Ok((mut old_sprite, mut old_at)) = sprites.get_mut(children[number]) {
                        *old_sprite = sprite;
                        if *old_at != at {
                            *old_at = at;
                        }
                    }
                    children[number]
                }
                None => commands.spawn((sprite, at, ChildOf(panel))).id(),
            };
            follow(&mut commands, child, &parallax, children.is_none());
            made[number] = child;
        }
        if children.is_none() {
            commands.entity(panel).insert(Slices(made));
        }
    }
    for (bar_entity, bar, children, parallax) in &bars {
        let (width, height) = (
            bevy_math::ops::round(bar.size.x),
            bevy_math::ops::round(bar.size.y),
        );
        let full = filled(width, bar.value);
        let back = (
            Quad {
                // No colour for the back: a quad of no size, which draws nothing.
                size: if bar.back.is_some() {
                    Vec2::new(width, height)
                } else {
                    Vec2::ZERO
                },
                color: bar.back.unwrap_or(bar.fill),
            },
            Transform::IDENTITY,
        );
        let fill = (
            Quad {
                size: Vec2::new(full, height),
                color: bar.fill,
            },
            // Its left edge on the bar's left edge.
            Transform::from_xyz((full - width) / 2.0, 0.0, FILL_Z),
        );
        let mut made = [Entity::PLACEHOLDER; 2];
        for (number, (quad, at)) in [back, fill].into_iter().enumerate() {
            let child = match children {
                Some(BarQuads(children)) => {
                    if let Ok((mut old_quad, mut old_at)) = quads.get_mut(children[number]) {
                        *old_quad = quad;
                        if *old_at != at {
                            *old_at = at;
                        }
                    }
                    children[number]
                }
                None => commands.spawn((quad, at, ChildOf(bar_entity))).id(),
            };
            follow(&mut commands, child, &parallax, children.is_none());
            made[number] = child;
        }
        if children.is_none() {
            commands.entity(bar_entity).insert(BarQuads(made));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_is_cut_into_nine() {
        // A 24x24 picture with 8 texels of border, as a 100x60 panel.
        let pieces = slices((0, 0, 24, 24), 8, 1, (100, 60));
        // The corners keep their size and show the picture's corners.
        assert_eq!(pieces[0], ((0, 0, 8, 8), (0, 0, 8, 8)));
        assert_eq!(pieces[2], ((92, 0, 100, 8), (16, 0, 24, 8)));
        assert_eq!(pieces[6], ((0, 52, 8, 60), (0, 16, 8, 24)));
        assert_eq!(pieces[8], ((92, 52, 100, 60), (16, 16, 24, 24)));
        // The edges are stretched along their side only.
        assert_eq!(pieces[1], ((8, 0, 92, 8), (8, 0, 16, 8)));
        assert_eq!(pieces[3], ((0, 8, 8, 52), (0, 8, 8, 16)));
        // The middle is stretched both ways.
        assert_eq!(pieces[4], ((8, 8, 92, 52), (8, 8, 16, 16)));
    }

    #[test]
    fn the_pieces_cover_the_panel_without_gaps_or_overlap() {
        for size in [(100, 60), (17, 16), (5, 300), (0, 0), (33, 7)] {
            let pieces = slices((8, 4, 40, 36), 12, 2, size);
            let area: i32 = pieces
                .iter()
                .map(|(on_panel, _)| (on_panel.2 - on_panel.0) * (on_panel.3 - on_panel.1))
                .sum();
            assert_eq!(area, size.0 * size.1, "{size:?}");
            for row in 0..3 {
                for column in 0..2 {
                    let (this, next) = (pieces[row * 3 + column].0, pieces[row * 3 + column + 1].0);
                    assert_eq!(this.2, next.0);
                    assert!(this.0 <= this.2 && this.1 <= this.3);
                }
            }
        }
    }

    #[test]
    fn a_region_and_a_scale_are_respected() {
        // The picture is texels (32, 0) to (48, 16) of a sheet; corners at twice their size.
        let pieces = slices((32, 0, 48, 16), 4, 2, (64, 32));
        assert_eq!(pieces[0], ((0, 0, 8, 8), (32, 0, 36, 4)));
        assert_eq!(pieces[4], ((8, 8, 56, 24), (36, 4, 44, 12)));
        assert_eq!(pieces[8], ((56, 24, 64, 32), (44, 12, 48, 16)));
    }

    #[test]
    fn a_panel_too_small_for_its_corners_shrinks_them() {
        // 8-pixel corners do not fit in 10 pixels of height: they get 5.
        let pieces = slices((0, 0, 24, 24), 8, 1, (40, 10));
        assert_eq!(pieces[0].0, (0, 0, 8, 5));
        assert_eq!(pieces[3].0, (0, 5, 8, 5));
        assert_eq!(pieces[6].0, (0, 5, 8, 10));
        // A border larger than half the picture is cut down to half of it.
        let pieces = slices((0, 0, 8, 8), 6, 1, (40, 40));
        assert_eq!(pieces[0].1, (0, 0, 4, 4));
        assert_eq!(pieces[4].1, (4, 4, 4, 4));
    }

    #[test]
    fn a_bar_fills_whole_pixels_from_the_left() {
        assert_eq!(filled(100.0, 0.0), 0.0);
        assert_eq!(filled(100.0, 1.0), 100.0);
        assert_eq!(filled(100.0, 0.5), 50.0);
        assert_eq!(filled(75.0, 0.5), 38.0);
        // Out of range, or not a number.
        assert_eq!(filled(100.0, 1.7), 100.0);
        assert_eq!(filled(100.0, -0.2), 0.0);
        assert_eq!(filled(100.0, f32::NAN), 0.0);
        assert_eq!(
            Bar::new(
                Vec2::new(120.0, 10.0),
                ps2_gs::Rgb(0, 0, 0),
                ps2_gs::Rgb(0, 0, 0)
            )
            .value(0.25)
            .filled(),
            30.0
        );
    }
}
