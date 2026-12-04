//! The one deterministic generator the whole project uses.
//!
//! Terrain, weathering and the atlas all draw from this, so the same seed
//! gives the same country, the same town and the same textures on every
//! machine (D19, D35, D36).

/// SplitMix64 — small, fast, and identical everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in `[lo, hi)`.
    pub fn range_f64(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }

    /// Uniform integer in `[0, n)`.
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next_u64() % n
        }
    }

    /// A generator derived from this one and a label, so that two features
    /// with the same seed do not share a stream.
    pub fn fork(&self, label: &str) -> Self {
        let mut h = self.state;
        for b in label.as_bytes() {
            h = h.wrapping_mul(0x100_0000_01B3).wrapping_add(*b as u64);
        }
        Self::new(h)
    }
}

#[cfg(test)]
mod tests {
    use super::SplitMix64;

    #[test]
    fn the_same_seed_gives_the_same_stream() {
        let mut a = SplitMix64::new(7);
        let mut b = SplitMix64::new(7);
        for _ in 0..64 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn a_different_seed_gives_a_different_stream() {
        let mut a = SplitMix64::new(7);
        let mut b = SplitMix64::new(8);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn floats_stay_inside_the_unit_interval() {
        let mut r = SplitMix64::new(11);
        for _ in 0..10_000 {
            let f = r.next_f64();
            assert!((0.0..1.0).contains(&f));
        }
    }

    #[test]
    fn below_is_bounded() {
        let mut r = SplitMix64::new(3);
        for _ in 0..1_000 {
            assert!(r.below(5) < 5);
        }
    }

    #[test]
    fn a_fork_does_not_repeat_the_parent_stream() {
        let parent = SplitMix64::new(42);
        let mut child = parent.fork("mesa");
        let mut other = parent.fork("butte");
        assert_ne!(child.next_u64(), other.next_u64());
    }
}
