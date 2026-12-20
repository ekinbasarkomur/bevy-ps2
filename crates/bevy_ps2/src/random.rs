//! Random numbers that are the same on every platform.
//!
//! The generator is Marsaglia's xorshift32 with the shifts 13, 17 and 5: three shifts and
//! three exclusive-ors on one 32-bit number, no multiplication and no division, which is
//! what suits the console. It visits every 32-bit number but 0 once before it repeats
//! (2^32 - 1 numbers). That is plenty for where things appear, what a thing does next or
//! how a spark flies; it is not for secrets.
//!
//! Only integer arithmetic makes the numbers, so a seed gives the same sequence on the
//! console, on a PC and on the web.
use bevy_ecs::prelude::*;

/// A seeded random number generator. The plugin adds one as a resource with the seed
/// [`Rng::SEED`], so a game that never seeds it sees the same numbers in every run.
///
/// ```ignore
/// fn scatter(mut rng: ResMut<Rng>, mut commands: Commands) {
///     for _ in 0..10 {
///         let at = Vec2::new(rng.range(-300.0, 300.0), rng.range(-200.0, 200.0));
///         // ...
///     }
/// }
/// ```
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Rng(u32);

impl Default for Rng {
    fn default() -> Self {
        Self::new(Self::SEED)
    }
}

impl Rng {
    /// The seed the plugin's generator starts from.
    pub const SEED: u32 = 0x2545_F491;

    /// A generator that starts from this seed. The seed 0 is replaced by [`Rng::SEED`]: the
    /// generator would give nothing but 0 from it.
    pub const fn new(seed: u32) -> Self {
        Self(if seed == 0 { Self::SEED } else { seed })
    }

    /// Starts again from this seed. For a different game every time, seed with something
    /// the player decides without knowing: the frame number at the first button press.
    pub fn seed(&mut self, seed: u32) {
        *self = Self::new(seed);
    }

    /// The next number: any u32 but 0.
    pub fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// A number from 0 up to, but not including, 1. Made from the top 24 bits, which is
    /// all an f32 can hold exactly.
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / (1 << 24) as f32)
    }

    /// A whole number from 0 up to, but not including, `count` (0 when `count` is 0).
    /// It scales the next number down instead of taking a remainder: no division, and the
    /// better upper bits decide.
    pub fn below(&mut self, count: u32) -> u32 {
        ((self.next_u32() as u64 * count as u64) >> 32) as u32
    }

    /// A number from `low` up to, but not including, `high`.
    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next_f32()
    }

    /// True with this probability: `chance(0.25)` is true one time in four.
    pub fn chance(&mut self, probability: f32) -> bool {
        self.next_f32() < probability
    }

    /// One element of the slice, each as likely as the others; `None` if it is empty.
    pub fn choose<'a, T>(&mut self, from: &'a [T]) -> Option<&'a T> {
        if from.is_empty() {
            return None;
        }
        from.get(self.below(from.len() as u32) as usize)
    }

    /// Puts the slice in a random order, every order as likely as the others
    /// (Fisher-Yates).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            let other = self.below(last as u32 + 1) as usize;
            items.swap(last, other);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sequence_is_xorshift32() {
        // The seed of Marsaglia's paper, whose first number, 723471715, is printed there.
        // The others follow from the three shifts; every platform must give these.
        let mut rng = Rng::new(2463534242);
        let first: [u32; 4] = core::array::from_fn(|_| rng.next_u32());
        assert_eq!(first, [723471715, 2497366906, 2064144800, 2008045182]);
    }

    #[test]
    fn the_same_seed_gives_the_same_numbers() {
        let (mut a, mut b) = (Rng::new(77), Rng::new(77));
        for _ in 0..100 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
        assert_ne!(Rng::new(1).next_u32(), Rng::new(2).next_u32());
        assert_eq!(Rng::new(0), Rng::default());
    }

    #[test]
    fn numbers_stay_in_their_ranges() {
        let mut rng = Rng::default();
        for _ in 0..10_000 {
            let unit = rng.next_f32();
            assert!((0.0..1.0).contains(&unit));
            assert!(rng.below(7) < 7);
            let wide = rng.range(-3.0, 5.0);
            assert!((-3.0..5.0).contains(&wide));
        }
        assert_eq!(rng.below(0), 0);
        assert_eq!(rng.below(1), 0);
    }

    #[test]
    fn below_reaches_every_number() {
        let mut rng = Rng::default();
        let mut seen = [0u32; 6];
        for _ in 0..6000 {
            seen[rng.below(6) as usize] += 1;
        }
        assert!(
            seen.iter().all(|&count| (800..1200).contains(&count)),
            "{seen:?}"
        );
    }

    #[test]
    fn choose_and_shuffle() {
        let mut rng = Rng::default();
        assert_eq!(rng.choose::<u8>(&[]), None);
        assert_eq!(rng.choose(&[9]), Some(&9));
        let mut cards = [0, 1, 2, 3, 4, 5, 6, 7];
        rng.shuffle(&mut cards);
        assert_ne!(cards, [0, 1, 2, 3, 4, 5, 6, 7]);
        cards.sort();
        assert_eq!(cards, [0, 1, 2, 3, 4, 5, 6, 7]);
    }
}
