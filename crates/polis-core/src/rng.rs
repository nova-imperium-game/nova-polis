//! A seeded random generator that gives the same numbers on every machine
//! (`SplitMix64`). The rules never use any other source of chance.

/// The generator; its whole state is one number, stored with the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Rng {
    state: u64,
}

// The constants of SplitMix64 (Steele, Lea, Flood 2014); not game numbers.
const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const MIX_ONE: u64 = 0xBF58_476D_1CE4_E5B9;
const MIX_TWO: u64 = 0x94D0_49BB_1331_11EB;
const SHIFT_ONE: u32 = 30;
const SHIFT_TWO: u32 = 27;
const SHIFT_THREE: u32 = 31;

impl Rng {
    /// A generator that starts from `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The next number.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GAMMA);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> SHIFT_ONE)).wrapping_mul(MIX_ONE);
        mixed = (mixed ^ (mixed >> SHIFT_TWO)).wrapping_mul(MIX_TWO);
        mixed ^ (mixed >> SHIFT_THREE)
    }

    /// A number from `0` to `bound - 1`; `0` for a bound of zero.
    pub fn below(&mut self, bound: u64) -> u64 {
        if bound == 0 {
            return 0;
        }
        self.next_u64() % bound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sequence_is_fixed() {
        // The reference values of SplitMix64 for the seed 1234567.
        let mut rng = Rng::new(1_234_567);
        assert_eq!(rng.next_u64(), 6_457_827_717_110_365_317);
        assert_eq!(rng.next_u64(), 3_203_168_211_198_807_973);
        assert_eq!(rng.next_u64(), 9_817_491_932_198_370_423);
    }

    #[test]
    fn below_stays_below() {
        let mut rng = Rng::new(7);
        assert_eq!(rng.below(0), 0);
        let mut seen = [false; 6];
        for _ in 0..1000 {
            let value = rng.below(6);
            assert!(value < 6);
            seen[usize::try_from(value).unwrap()] = true;
        }
        assert_eq!(seen, [true; 6], "every value comes up");
        assert_eq!(rng.below(1), 0);
    }

    #[test]
    fn the_same_seed_gives_the_same_numbers() {
        let mut first = Rng::new(42);
        let mut second = Rng::new(42);
        for _ in 0..10 {
            assert_eq!(first.next_u64(), second.next_u64());
        }
    }
}
