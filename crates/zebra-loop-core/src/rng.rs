//! A small seedable generator with platform-independent output.
//!
//! Everything random in the project goes through [`Rng64`], so a seed reproduces a
//! run exactly on every target. Bounded draws use rejection sampling and never
//! depend on the width of `usize`.

/// The increment of SplitMix64's counter.
const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// The SplitMix64 mixing step: a bijection on `u64` with good avalanche.
fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(GOLDEN_GAMMA);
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
    /// The generator of a seed; every seed is as good as any other.
    pub fn new(seed: u64) -> Rng64 {
        let mut x = seed;
        let mut s = [0u64; 4];
        for word in &mut s {
            *word = splitmix64(x);
            x = x.wrapping_add(GOLDEN_GAMMA);
        }
        Rng64 { s }
    }

    /// The next 64 uniform bits.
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
    ///
    /// # Panics
    /// If `den` is zero.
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

    fn first_words(seed: u64) -> [u64; 4] {
        let mut rng = Rng64::new(seed);
        std::array::from_fn(|_| rng.next_u64())
    }

    // The values are pinned: with other numbers nearly every seed would give
    // another puzzle, which takes a higher `GENERATOR_VERSION` of the generator.

    #[test]
    fn streams_are_pinned() {
        assert_eq!(
            first_words(0),
            [
                0x99EC_5F36_CB75_F2B4,
                0xBF6E_1F78_4956_452A,
                0x1A5F_849D_4933_E6E0,
                0x6AA5_94F1_262D_2D2C,
            ]
        );
        assert_eq!(
            first_words(1),
            [
                0xB3F2_AF6D_0FC7_10C5,
                0x853B_5596_4736_4CEA,
                0x92F8_9756_082A_4514,
                0x642E_1C7B_C266_A3A7,
            ]
        );
        assert_eq!(
            first_words(42),
            [
                0x1578_0B2E_0C2E_C716,
                0x6104_D986_6D11_3A7E,
                0xAE17_5332_39E4_99A1,
                0xECB8_AD47_03B3_60A1,
            ]
        );
        assert_eq!(
            first_words(u64::MAX),
            [
                0x8F55_20D5_2A7E_AD08,
                0xC476_A018_CAA1_802D,
                0x81DE_31C0_D260_469E,
                0xBF65_8D7E_065F_3C2F,
            ]
        );
    }

    #[test]
    fn sub_seeds_are_pinned() {
        assert_eq!(sub_seed(0, 0), 0x98BC_9B3A_9F64_DA94);
        assert_eq!(sub_seed(0, 1), 0xB842_58F5_5889_B9B8);
        assert_eq!(sub_seed(1, 0), 0x1EAE_EEE5_F768_9509);
        assert_eq!(sub_seed(42, 7), 0xB0EC_F310_0B0F_004B);
        assert_eq!(sub_seed(u64::MAX, u64::MAX), 0x1CC5_2041_ED64_1099);
    }

    #[test]
    fn draws_are_pinned() {
        let mut rng = Rng64::new(2024);
        assert_eq!(
            std::array::from_fn(|_| rng.below(100)),
            [18, 93, 41, 11, 63, 97, 12, 56, 65, 24, 76, 51]
        );
        assert_eq!(
            std::array::from_fn(|_| rng.below_u128((1 << 100) + 12345)),
            [
                443_069_152_523_533_643_894_850_264_949,
                1_226_953_836_352_730_546_956_059_206_374,
                500_617_293_484_819_735_159_691_317_973,
            ]
        );
        assert_eq!(
            std::array::from_fn(|_| rng.chance(1, 3)),
            [
                true, false, true, false, false, true, true, true, false, false
            ]
        );
        let mut items: Vec<u32> = (0..10).collect();
        rng.shuffle(&mut items);
        assert_eq!(items, [8, 7, 0, 6, 5, 2, 9, 1, 3, 4]);
        assert_eq!(rng.fork(5).next_u64(), 0x4D39_BD3F_D3E8_A3F3);
        assert_eq!(rng.next_u64(), 0xBFDE_B6BB_CEBC_830E);
    }

    #[test]
    fn below_redraws_the_incomplete_block() {
        // Of 2^64 values only the first 2^63 + 1 are kept, so about half of the
        // draws are taken again; a plain remainder would favour small values.
        let bound = (1 << 63) + 1;
        let mut plain = Rng64::new(5);
        let mut rng = Rng64::new(5);
        for _ in 0..200 {
            let kept = std::iter::repeat_with(|| plain.next_u64()).find(|&x| x < bound);
            assert_eq!(Some(rng.below(bound)), kept);
        }
    }

    #[test]
    fn powers_of_two_take_every_draw() {
        let mut plain = Rng64::new(6);
        let mut rng = Rng64::new(6);
        for _ in 0..50 {
            assert_eq!(rng.below(1 << 63), plain.next_u64() % (1 << 63));
            let wide = u128::from(plain.next_u64()) << 64 | u128::from(plain.next_u64());
            assert_eq!(rng.below_u128(1 << 100), wide % (1 << 100));
        }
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
    fn below_u128_uses_all_bits_for_the_widest_bounds() {
        // Above 2^127 a draw takes two whole words, the first one high, and those
        // that are too large are taken again.
        for bound in [(1 << 127) + 1, 3 << 126, u128::MAX] {
            let mut plain = Rng64::new(8);
            let mut rng = Rng64::new(8);
            for _ in 0..100 {
                let kept = std::iter::repeat_with(|| {
                    u128::from(plain.next_u64()) << 64 | u128::from(plain.next_u64())
                })
                .find(|&x| x < bound);
                assert_eq!(Some(rng.below_u128(bound)), kept);
            }
        }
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
