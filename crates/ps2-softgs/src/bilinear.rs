//! Smooth (bilinear) texture sampling: a CANDIDATE, NOT MEASURED ON A CONSOLE.
//!
//! Everything else this crate draws follows arithmetic that was measured on a console
//! first. This module does not: it is what the open-source descriptions of the chip say,
//! written down so that the measurement (`examples/bilin`, `tools/fit-bilinear.py`,
//! `console-todo/bilinear.md`) has something to be compared with. It is reached only
//! when a program writes "linear" into the TEX1 register, and nothing in `ps2-gs` or
//! `bevy_ps2` does: no game can turn it on. It must stay that way until the measurement
//! has converged.
//!
//! Where the formula comes from, and how sure it is:
//! - PCSX2's software renderer (as remembered, not copied): the coordinate is moved back
//!   by half a texel, its whole part names the first of two texels and the next 4 bits
//!   are the weight of the second; the four texels are mixed per channel with two
//!   straight-line steps, across first and then down, each `a + ((b - a) * w >> 4)`
//!   with the shift rounding down. Texels outside the texture are wrapped or stopped at
//!   the edge one by one, after the half texel is taken off. A palette texture is looked
//!   up first and the colours are mixed; alpha is mixed like the colours; the result is
//!   then multiplied by the corner colour as an unsmoothed texel is. Fairly sure of the
//!   half texel and the 4 bits; less sure of the rounding and of the order.
//! - DobieStation's software renderer (as remembered): the same half texel and 4-bit
//!   weights, but one sum of the four texels times their weights, shifted down by 8.
//!   This is [`Mix::Taps`]; it differs from the two steps by one in some results.
//! - PCSX2 again, for which of the two TEX1 filters counts: without mipmaps (MXL = 0)
//!   the one for enlarging (MMAG) alone decides, whatever the picture's size on screen;
//!   a note there says this was tried on a console. [`Choice::ByK`] is the other
//!   reading of the register's description.
//!
//! Not known from any of them: which bits of the chip's stepped coordinate (see
//! `Texturing`) make the weight on a triangle. Here the coordinate is worked out with
//! [`FINE`] more bits by the measured divider and the top bits of those are taken.
//!
//! Each uncertain choice is a field of [`Bilinear`], and [`CANDIDATE`] is the set in
//! use. The fitting script tries every combination against a console's dumps; the
//! result is ported by changing `CANDIDATE` (and this text).

/// Fraction bits of a texture coordinate as the filter gets it: 1/256 of a texel.
pub(crate) const FINE: u32 = 8;

/// How the four texels are mixed.
// Only the candidate's own choice is built outside the tests; the others are what
// the fit may put in its place.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Mix {
    /// Two straight-line steps: left with right in both rows, then the two results.
    /// Each step is cut to a whole number.
    AcrossThenDown,
    /// The same, the other way round: upper with lower in both columns first.
    DownThenAcross,
    /// One sum of the four texels times their weights, cut once.
    Taps,
}

/// Which of TEX1's two filters applies when there are no mipmaps.
// Only the candidate's own choice is built outside the tests; the others are what
// the fit may put in its place.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Choice {
    /// The one for enlarging (MMAG), always.
    Mag,
    /// By the sign of the register's K (taken as the level of detail): MMIN above
    /// zero, MMAG otherwise.
    ByK,
}

/// The uncertain choices of the candidate.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Bilinear {
    /// What is taken off a coordinate before it is split into texel and weight, in
    /// sixteenths of a texel. 8 is half a texel: a pixel that looks at the middle of a
    /// texel shows that texel alone.
    pub offset: i32,
    /// How many bits the weight has (1..=[`FINE`]): the top bits of the fraction.
    pub weight_bits: u32,
    pub mix: Mix,
    /// Half is added before a product is shifted down (round to nearest) instead of
    /// cutting (round down).
    pub round: bool,
    pub choice: Choice,
}

/// The candidate in use. NOT MEASURED ON A CONSOLE.
pub(crate) const CANDIDATE: Bilinear = Bilinear {
    offset: 8,
    weight_bits: 4,
    mix: Mix::AcrossThenDown,
    round: false,
    choice: Choice::Mag,
};

impl Bilinear {
    /// Whether a TEX1 value asks for smooth sampling. Bits: LCM 0, MXL 2-4, MMAG 5,
    /// MMIN 6-8, K 32-43 (signed, 4 fraction bits).
    pub fn linear(&self, tex1: u64) -> bool {
        let (mag, min) = (tex1 >> 5 & 1 == 1, tex1 >> 6 & 7 == 1);
        match self.choice {
            Choice::Mag => mag,
            Choice::ByK => {
                // 12 bits, two's complement.
                let k = ((tex1 >> 32 & 0xFFF) as i32) << 20 >> 20;
                if k > 0 { min } else { mag }
            }
        }
    }

    /// Splits a coordinate with [`FINE`] fraction bits: the first of the two texels
    /// (before wrapping or stopping at an edge; the second is the next one) and the
    /// weight of the second, `0..1 << weight_bits`.
    pub fn tap(&self, fine: i32) -> (i32, i32) {
        let moved = fine - (self.offset << (FINE - 4));
        (
            moved >> FINE,
            (moved & ((1 << FINE) - 1)) >> (FINE - self.weight_bits),
        )
    }

    /// One channel (0..=255) of the mixed texel. `texels` are upper left, upper right,
    /// lower left, lower right; `across` and `down` the weights from [`Bilinear::tap`].
    pub fn channel(&self, texels: [i32; 4], across: i32, down: i32) -> i32 {
        let bits = self.weight_bits;
        let one = 1 << bits;
        let half = |bits: u32| if self.round { 1 << (bits - 1) } else { 0 };
        let step = |a: i32, b: i32, w: i32| a + (((b - a) * w + half(bits)) >> bits);
        let [ul, ur, ll, lr] = texels;
        match self.mix {
            Mix::AcrossThenDown => step(step(ul, ur, across), step(ll, lr, across), down),
            Mix::DownThenAcross => step(step(ul, ll, down), step(ur, lr, down), across),
            Mix::Taps => {
                (ul * (one - across) * (one - down)
                    + ur * across * (one - down)
                    + ll * (one - across) * down
                    + lr * across * down
                    + half(2 * bits))
                    >> (2 * bits)
            }
        }
    }

    /// The mixed texel (R, G, B, A from the low byte), every channel on its own.
    pub fn mix(&self, texels: [u32; 4], across: i32, down: i32) -> u32 {
        (0..4).fold(0, |rgba, i| {
            let part = texels.map(|t| (t >> (8 * i) & 0xFF) as i32);
            rgba | (self.channel(part, across, down) as u32) << (8 * i)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_STEPS: Bilinear = CANDIDATE;
    const fn with(mix: Mix, round: bool) -> Bilinear {
        Bilinear {
            mix,
            round,
            ..CANDIDATE
        }
    }

    /// A coordinate in texels and 256ths.
    fn fine(texel: i32, part: i32) -> i32 {
        texel * 256 + part
    }

    #[test]
    fn the_candidate_is_the_one_described() {
        assert_eq!(
            CANDIDATE,
            Bilinear {
                offset: 8,
                weight_bits: 4,
                mix: Mix::AcrossThenDown,
                round: false,
                choice: Choice::Mag,
            }
        );
    }

    #[test]
    fn half_a_texel_is_taken_off_before_the_split() {
        // The middle of texel 3: texel 3 alone.
        assert_eq!(TWO_STEPS.tap(fine(3, 128)), (3, 0));
        // Its left edge: half of texel 2, half of texel 3.
        assert_eq!(TWO_STEPS.tap(fine(3, 0)), (2, 8));
        // One sixteenth before the middle: 15/16 of texel 3.
        assert_eq!(TWO_STEPS.tap(fine(3, 112)), (2, 15));
        // Left of the first texel's middle the first tap is texel -1.
        assert_eq!(TWO_STEPS.tap(fine(0, 16)), (-1, 9));
        assert_eq!(TWO_STEPS.tap(fine(-1, 200)), (-1, 4));
        // Fraction bits below the weight's are dropped, not rounded.
        assert_eq!(TWO_STEPS.tap(fine(3, 128 + 15)), (3, 0));
        assert_eq!(TWO_STEPS.tap(fine(3, 128 + 16)), (3, 1));
    }

    #[test]
    fn the_offset_is_a_choice() {
        let none = Bilinear {
            offset: 0,
            ..CANDIDATE
        };
        assert_eq!(none.tap(fine(3, 128)), (3, 8));
        assert_eq!(none.tap(fine(3, 0)), (3, 0));
        let seven = Bilinear {
            offset: 7,
            ..CANDIDATE
        };
        // 7/16 = 112/256.
        assert_eq!(seven.tap(fine(3, 112)), (3, 0));
        assert_eq!(seven.tap(fine(3, 111)), (2, 15));
    }

    #[test]
    fn the_weight_width_is_a_choice() {
        let width = |weight_bits: u32| Bilinear {
            weight_bits,
            ..CANDIDATE
        };
        // 128 + 200 - 256 = 72/256 past the middle of texel 4.
        assert_eq!(width(4).tap(fine(4, 200)), (4, 4));
        assert_eq!(width(5).tap(fine(4, 200)), (4, 9));
        assert_eq!(width(6).tap(fine(4, 200)), (4, 18));
        assert_eq!(width(8).tap(fine(4, 200)), (4, 72));
        assert_eq!(width(1).tap(fine(4, 200)), (4, 0));
        // 255 * 9 / 32 = 71.7; 255 * 72 / 256 = 71.7
        assert_eq!(width(5).channel([0, 255, 0, 0], 9, 0), 71);
        assert_eq!(width(8).channel([0, 255, 0, 0], 72, 0), 71);
    }

    #[test]
    fn two_steps_cut_twice() {
        let c = TWO_STEPS;
        // Whole weights give the texels themselves.
        assert_eq!(c.channel([10, 20, 30, 40], 0, 0), 10);
        // A single bright texel: 255 * 5 / 16 = 79.69 -> 79.
        assert_eq!(c.channel([0, 255, 0, 0], 5, 0), 79);
        // Going down the shift rounds towards minus infinity:
        // 255 + ((0 - 255) * 5 >> 4) = 255 - 80 = 175 (not 176).
        assert_eq!(c.channel([255, 0, 0, 0], 5, 0), 175);
        // Both: upper 100 + (155 * 3 >> 4) = 129, lower 7 + (-7 * 3 >> 4) = 5,
        // then 129 + ((5 - 129) * 9 >> 4) = 129 - 70 = 59.
        assert_eq!(c.channel([100, 255, 7, 0], 3, 9), 59);
        // The same four the other way round: left 100 + (-93 * 9 >> 4) = 47,
        // right 255 + (-255 * 9 >> 4) = 111, then 47 + (64 * 3 >> 4) = 59.
        assert_eq!(
            with(Mix::DownThenAcross, false).channel([100, 255, 7, 0], 3, 9),
            59
        );
    }

    #[test]
    fn the_order_of_the_steps_shows_in_some_results() {
        let (across, down) = (
            with(Mix::AcrossThenDown, false),
            with(Mix::DownThenAcross, false),
        );
        // Across first: upper 0 + (255 * 1 >> 4) = 15, lower 0; 15 + (-15 * 1 >> 4) = 14.
        assert_eq!(across.channel([0, 255, 0, 0], 1, 1), 14);
        // Down first: left 0, right 255 + (-255 >> 4) = 239; 0 + (239 >> 4) = 14.
        assert_eq!(down.channel([0, 255, 0, 0], 1, 1), 14);
        // Across first: upper 1 + (-1 * 8 >> 4) = 0, lower 0 + (255 * 8 >> 4) = 127;
        // 0 + (127 * 1 >> 4) = 7.
        assert_eq!(across.channel([1, 0, 0, 255], 8, 1), 7);
        // Down first: left 1 + (-1 >> 4) = 0, right 0 + (255 >> 4) = 15;
        // 0 + (15 * 8 >> 4) = 7.
        assert_eq!(down.channel([1, 0, 0, 255], 8, 1), 7);
        // Across first: upper 0 + (16 * 15 >> 4) = 15, lower 0; 15 + (-15 * 15 >> 4) = 0.
        assert_eq!(across.channel([0, 16, 0, 0], 15, 15), 0);
        // Down first: right 16 + (-16 * 15 >> 4) = 1; 0 + (1 * 15 >> 4) = 0.
        assert_eq!(down.channel([0, 16, 0, 0], 15, 15), 0);
        // Across first: upper 0 + (40 * 4 >> 4) = 10, lower 255 + (-255 * 4 >> 4) = 191;
        // 10 + (181 * 4 >> 4) = 55.
        assert_eq!(across.channel([0, 40, 255, 0], 4, 4), 55);
        // Down first: left 0 + (255 * 4 >> 4) = 63, right 40 + (-40 * 4 >> 4) = 30;
        // 63 + (-33 * 4 >> 4) = 63 - 9 = 54.
        assert_eq!(down.channel([0, 40, 255, 0], 4, 4), 54);
    }

    #[test]
    fn one_sum_cuts_once() {
        let c = with(Mix::Taps, false);
        // 255 * 1 * 15 / 256 = 14.94 -> 14.
        assert_eq!(c.channel([0, 255, 0, 0], 1, 1), 14);
        // 255 * 11 * 11 / 256 = 120.5 -> 120.
        assert_eq!(c.channel([255, 0, 0, 0], 5, 5), 120);
        // (100 * 13 * 7 + 255 * 3 * 7 + 7 * 13 * 9) / 256 = 15274 / 256 = 59.66 -> 59.
        assert_eq!(c.channel([100, 255, 7, 0], 3, 9), 59);
        // (40 * 4 * 12 + 255 * 12 * 4) / 256 = 14160 / 256 = 55.3 -> 55.
        assert_eq!(c.channel([0, 40, 255, 0], 4, 4), 55);
        // Where one sum and two steps part: 100 * 6 * 6 / 256 = 14.06 -> 14, but two
        // steps give 100 * 6 >> 4 = 37 in the lower row, then 37 * 6 >> 4 = 13.
        assert_eq!(c.channel([0, 0, 0, 100], 6, 6), 14);
        assert_eq!(TWO_STEPS.channel([0, 0, 0, 100], 6, 6), 13);
    }

    #[test]
    fn rounding_to_nearest_is_a_choice() {
        // 255 * 5 / 16 = 79.69: cut 79, rounded 80.
        assert_eq!(
            with(Mix::AcrossThenDown, true).channel([0, 255, 0, 0], 5, 0),
            80
        );
        // 255 - 79.69 = 175.3: cut (downwards) 175, rounded 255 + ((-1275 + 8) >> 4) = 175.
        assert_eq!(
            with(Mix::AcrossThenDown, true).channel([255, 0, 0, 0], 5, 0),
            175
        );
        // 255 * 3 / 16 = 47.8: cut 47, rounded 48; from above 255 - 47.8 = 207.2:
        // cut 207, rounded 207.
        assert_eq!(TWO_STEPS.channel([0, 255, 0, 0], 3, 0), 47);
        assert_eq!(
            with(Mix::AcrossThenDown, true).channel([0, 255, 0, 0], 3, 0),
            48
        );
        assert_eq!(TWO_STEPS.channel([255, 0, 0, 0], 3, 0), 207);
        assert_eq!(
            with(Mix::DownThenAcross, true).channel([255, 0, 0, 0], 3, 0),
            207
        );
        // One sum: 255 * 1 * 15 / 256 = 14.94: cut 14, rounded 15.
        assert_eq!(with(Mix::Taps, true).channel([0, 255, 0, 0], 1, 1), 15);
        // 3 * 64 / 256 = 0.75: cut 0, rounded 1.
        assert_eq!(with(Mix::Taps, true).channel([0, 3, 0, 0], 8, 8), 1);
    }

    #[test]
    fn channels_do_not_touch_each_other() {
        // R 0 -> 255, G 255 -> 0, B 16 kept, A 0x80 -> 0x40, at 5/16.
        let mixed = TWO_STEPS.mix([0x8010_FF00, 0x4010_00FF, 0, 0], 5, 0);
        assert_eq!(mixed, 0x6C10_AF4F);
    }

    #[test]
    fn which_filter_applies() {
        let tex1 = |lcm: u64, mag: u64, min: u64, k: i64| {
            lcm | mag << 5 | min << 6 | ((k & 0xFFF) as u64) << 32
        };
        let (mag_only, by_k) = (
            CANDIDATE,
            Bilinear {
                choice: Choice::ByK,
                ..CANDIDATE
            },
        );
        // Nearest in both: never. Linear in both: always.
        for c in [mag_only, by_k] {
            for k in [-16, 0, 16] {
                assert!(!c.linear(tex1(1, 0, 0, k)));
                assert!(c.linear(tex1(1, 1, 1, k)));
            }
        }
        // They differ: the candidate looks at MMAG alone ...
        assert!(mag_only.linear(tex1(1, 1, 0, 16)));
        assert!(!mag_only.linear(tex1(1, 0, 1, 16)));
        // ... the other reading at MMIN once K is above zero.
        assert!(!by_k.linear(tex1(1, 1, 0, 16)));
        assert!(by_k.linear(tex1(1, 0, 1, 16)));
        assert!(by_k.linear(tex1(1, 1, 0, 0)));
        assert!(by_k.linear(tex1(1, 1, 0, -16)));
        assert!(!by_k.linear(tex1(1, 0, 1, -1)));
        assert!(by_k.linear(tex1(1, 0, 1, 1)));
    }
}
