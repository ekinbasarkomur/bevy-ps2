//! Fitting the console's picture into a window, the way a TV shows it.
//!
//! A PS2 picture is 640 pixels wide and 448 (NTSC) or 512 (PAL) high, and a TV shows
//! either on a 4:3 screen: its pixels are not square. So does the window: the picture
//! fills the largest 4:3 rectangle that fits, with black bars beside or above it. A game
//! that draws for a wide TV (`Aspect::Wide`) gets a 16:9 rectangle instead: the same
//! pixels, stretched sideways, as a TV set to wide shows them.
use std::vec::Vec;

/// The shape of a TV: 4 by 3, or 16 by 9 for a wide one.
pub const fn shape(wide: bool) -> (usize, usize) {
    if wide { (16, 9) } else { (4, 3) }
}

/// The largest rectangle of a TV's `shape` inside a window of `width` by `height`,
/// centred: (left, top, width, height).
pub fn fit(width: usize, height: usize, shape: (usize, usize)) -> (usize, usize, usize, usize) {
    let (w, h) = if width * shape.1 >= height * shape.0 {
        (height * shape.0 / shape.1, height)
    } else {
        (width, width * shape.1 / shape.0)
    };
    ((width - w) / 2, (height - h) / 2, w, h)
}

/// Draws `picture` (`from.0` by `from.1` pixels) into `window` (`to.0` by `to.1`): scaled
/// to the TV-shaped rectangle, each of its points taking the nearest pixel of the picture,
/// the rest black.
pub fn scale(
    picture: &[u32],
    from: (usize, usize),
    window: &mut Vec<u32>,
    to: (usize, usize),
    shape: (usize, usize),
) {
    window.clear();
    window.resize(to.0 * to.1, 0);
    let (left, top, width, height) = fit(to.0, to.1, shape);
    if width == 0 || height == 0 || from.0 == 0 || from.1 == 0 {
        return;
    }
    for y in 0..height {
        let source = &picture[y * from.1 / height * from.0..][..from.0];
        let row = &mut window[(top + y) * to.0 + left..][..width];
        for (x, pixel) in row.iter_mut().enumerate() {
            *pixel = source[x * from.0 / width];
        }
    }
}

/// A pixel as the graphics chip holds it (red in the low byte) as a window wants it
/// (blue in the low byte, nothing above red).
pub fn for_window(pixel: u32) -> u32 {
    (pixel & 0xff) << 16 | (pixel & 0xff00) | (pixel >> 16 & 0xff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_keeps_a_tv_shape() {
        let tv = shape(false);
        assert_eq!(fit(960, 720, tv), (0, 0, 960, 720));
        // Too wide: bars left and right. Too high: bars above and below.
        assert_eq!(fit(1280, 720, tv), (160, 0, 960, 720));
        assert_eq!(fit(640, 512, tv), (0, 16, 640, 480));
        assert_eq!(fit(0, 0, tv), (0, 0, 0, 0));
    }

    #[test]
    fn a_wide_picture_keeps_a_wide_tv_shape() {
        let tv = shape(true);
        assert_eq!(fit(1280, 720, tv), (0, 0, 1280, 720));
        // A 4:3 window: bars above and below. A very wide one: bars left and right.
        assert_eq!(fit(960, 720, tv), (0, 90, 960, 540));
        assert_eq!(fit(1600, 720, tv), (160, 0, 1280, 720));
        // The same 2x2 picture fills a 16x9 window from edge to edge.
        let mut window = Vec::new();
        scale(&[1, 2, 3, 4], (2, 2), &mut window, (16, 9), tv);
        assert_eq!(
            window[..16],
            [1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2]
        );
        assert_eq!(window[8 * 16], 3);
    }

    #[test]
    fn scaling_takes_the_nearest_pixel() {
        // A 2x2 picture in an 8x3 window: the 4:3 rectangle is 4x3, two bars of two.
        let picture = [1, 2, 3, 4];
        let mut window = Vec::new();
        scale(&picture, (2, 2), &mut window, (8, 3), shape(false));
        #[rustfmt::skip]
        assert_eq!(window, [
            0, 0, 1, 1, 2, 2, 0, 0,
            0, 0, 1, 1, 2, 2, 0, 0,
            0, 0, 3, 3, 4, 4, 0, 0,
        ]);
        // At its own size nothing changes.
        scale(&picture, (2, 2), &mut window, (4, 3), shape(false));
        assert_eq!(window[..4], [1, 1, 2, 2]);
    }

    #[test]
    fn colours_change_places() {
        assert_eq!(for_window(0x8033_2211), 0x0011_2233);
    }
}
