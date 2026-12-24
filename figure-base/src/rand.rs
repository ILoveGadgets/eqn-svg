//! A seeded random generator that gives the same stream on every platform.
//!
//! [`SplitMix64`] is Sebastiano Vigna's SplitMix64 (public domain): a 64-bit counter
//! stepped by the golden gamma and mixed by two multiply-xorshift rounds. It uses only
//! wrapping integer arithmetic, so equal seeds give equal streams everywhere.
//!
//! Changing the stream bumps [`PRNG_VERSION`].

/// The version of the generator's stream. It changes whenever any output for any seed does.
pub const PRNG_VERSION: u32 = 1;

/// The golden-ratio increment, `2^64 / phi` rounded to odd.
const GAMMA: u64 = 0x9e37_79b9_7f4a_7c15;

/// The SplitMix64 generator.
///
/// ```
/// use figure_base::rand::SplitMix64;
///
/// let mut g = SplitMix64::new(0);
/// assert_eq!(g.next_u64(), 0xe220a8397b1dcdaf);
/// assert!((0.0..1.0).contains(&g.next_f64()));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// A generator that starts from `seed`. Every seed is valid.
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64 { state: seed }
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GAMMA);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// The next float in [0, 1): the top 53 bits of [`next_u64`](Self::next_u64) times 2^-53.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9007199254740992.0)
    }
}
