//! A small seedable generator with platform-independent output.
//!
//! Everything random in the lab goes through [`Rng64`], so a seed reproduces a
//! run exactly on every target. Bounded draws use rejection sampling and never
//! depend on the width of `usize`.

/// The SplitMix64 mixing step: a bijection on `u64` with good avalanche.
pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The seed of sub-stream `index` of `seed`, e.g. one per generation attempt.
pub fn sub_seed(seed: u64, index: u64) -> u64 {
    splitmix64(seed ^ splitmix64(index.wrapping_add(0xD1B5_4A32_D192_ED03)))
}

/// xoshiro256** seeded through SplitMix64.
#[derive(Clone, Debug)]
pub struct Rng64 {
    s: [u64; 4],
}

impl Rng64 {
    pub fn new(seed: u64) -> Rng64 {
        let mut x = seed;
        let mut s = [0u64; 4];
        for word in &mut s {
            x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            *word = z ^ (z >> 31);
        }
        Rng64 { s }
    }

    pub fn next_u64(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    /// Uniform in `0..bound`.
    ///
    /// # Panics
    /// If `bound` is zero.
    pub fn below(&mut self, bound: u64) -> u64 {
        assert!(bound > 0, "bound must be positive");
        // Reject the incomplete block at the top of the range.
        let limit = u64::MAX - (u64::MAX % bound + 1) % bound;
        loop {
            let x = self.next_u64();
            if x <= limit {
                return x % bound;
            }
        }
    }

    /// Uniform in `0..bound` for bounds that do not fit in 64 bits.
    ///
    /// # Panics
    /// If `bound` is zero.
    pub fn below_u128(&mut self, bound: u128) -> u128 {
        assert!(bound > 0, "bound must be positive");
        if let Ok(small) = u64::try_from(bound) {
            return u128::from(self.below(small));
        }
        let bits = 128 - (bound - 1).leading_zeros();
        let mask = if bits == 128 {
            u128::MAX
        } else {
            (1u128 << bits) - 1
        };
        loop {
            let x = ((u128::from(self.next_u64()) << 64) | u128::from(self.next_u64())) & mask;
            if x < bound {
                return x;
            }
        }
    }

    /// Uniform index into a collection of `len` items.
    ///
    /// # Panics
    /// If `len` is zero.
    pub fn index(&mut self, len: usize) -> usize {
        self.below(len as u64) as usize
    }

    /// True with probability `num / den`.
    pub fn chance(&mut self, num: u64, den: u64) -> bool {
        self.below(den) < num
    }

    /// Fisher–Yates shuffle.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.index(i + 1);
            items.swap(i, j);
        }
    }

    /// An independent generator for a named sub-task; advances `self` once.
    pub fn fork(&mut self, stream: u64) -> Rng64 {
        Rng64::new(sub_seed(self.next_u64(), stream))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let mut a = Rng64::new(42);
        let mut b = Rng64::new(42);
        let xs: Vec<u64> = (0..8).map(|_| a.next_u64()).collect();
        let ys: Vec<u64> = (0..8).map(|_| b.next_u64()).collect();
        assert_eq!(xs, ys);
        assert_ne!(
            xs,
            (0..8)
                .map(|_| Rng64::new(43).next_u64())
                .collect::<Vec<_>>()
        );
        // Pinned so that an accidental change of the algorithm is noticed.
        assert_eq!(Rng64::new(0).next_u64(), 0x99EC_5F36_CB75_F2B4);
    }

    #[test]
    fn below_is_in_range_and_covers() {
        let mut rng = Rng64::new(7);
        let mut seen = [0u32; 7];
        for _ in 0..7000 {
            seen[rng.below(7) as usize] += 1;
        }
        assert!(seen.iter().all(|&k| (800..1200).contains(&k)), "{seen:?}");
        assert_eq!(rng.below(1), 0);
    }

    #[test]
    fn below_u128_handles_wide_bounds() {
        let mut rng = Rng64::new(1);
        let bound = (1u128 << 100) + 12345;
        let mut high = 0;
        for _ in 0..2000 {
            let x = rng.below_u128(bound);
            assert!(x < bound);
            if x >= bound / 2 {
                high += 1;
            }
        }
        assert!((850..1150).contains(&high), "{high}");
        assert!(rng.below_u128(10) < 10);
    }

    #[test]
    fn shuffle_is_a_permutation() {
        let mut rng = Rng64::new(3);
        let mut v: Vec<u32> = (0..50).collect();
        rng.shuffle(&mut v);
        assert_ne!(v, (0..50).collect::<Vec<_>>());
        v.sort_unstable();
        assert_eq!(v, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn forks_differ() {
        let mut rng = Rng64::new(9);
        let mut a = rng.clone().fork(1);
        let mut b = rng.fork(2);
        assert_ne!(a.next_u64(), b.next_u64());
        assert_ne!(sub_seed(5, 0), sub_seed(5, 1));
    }
}
