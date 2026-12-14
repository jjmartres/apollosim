//! Seedable random numbers: xoshiro256** (Blackman and Vigna, 2018), its state filled from a
//! 64-bit seed by SplitMix64, as the authors recommend.
//!
//! Integer-only, so the same seed gives the same sequence on every platform (constitution III).
//! The simulation owns the only generator; force models never draw from it.

/// A xoshiro256** generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng {
    s: [u64; 4],
}

impl Rng {
    /// A generator whose state is filled from `seed` by SplitMix64.
    pub fn seeded(seed: u64) -> Rng {
        let mut x = seed;
        Rng {
            s: [(); 4].map(|()| splitmix64(&mut x)),
        }
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        let s = &mut self.s;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    /// A uniform number in [0, 1), from the top 53 bits.
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A generator for one subsystem, independent of the others drawn from the same `seed`: adding
    /// a subsystem never changes the numbers another one draws.
    pub fn stream(seed: u64, stream: u64) -> Rng {
        let mut x = stream;
        Rng::seeded(seed ^ splitmix64(&mut x))
    }

    /// An approximately standard normal number (mean 0, variance 1): the sum of twelve uniforms
    /// minus six (Irwin–Hall). Additions only, so it is the same on every platform; it never
    /// exceeds ±6.
    pub fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.next_f64()).sum::<f64>() - 6.0
    }
}

/// One SplitMix64 output, advancing `x`.
fn splitmix64(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streams_are_reproducible_and_independent() {
        let mut a = Rng::stream(7, 1);
        let mut b = Rng::stream(7, 1);
        assert_eq!(a.next_u64(), b.next_u64());
        assert_ne!(Rng::stream(7, 2).next_u64(), Rng::stream(7, 1).next_u64());
        assert_ne!(Rng::stream(7, 1).next_u64(), Rng::seeded(7).next_u64());
    }

    #[test]
    fn normal_draws_have_unit_variance() {
        let mut rng = Rng::seeded(42);
        let n = 20_000;
        let draws: Vec<f64> = (0..n).map(|_| rng.normal()).collect();
        let mean = draws.iter().sum::<f64>() / f64::from(n);
        let var = draws.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / f64::from(n);
        assert!(mean.abs() < 0.03, "{mean}");
        assert!((var - 1.0).abs() < 0.05, "{var}");
        assert!(draws.iter().all(|x| x.abs() <= 6.0));
    }

    #[test]
    fn splitmix64_matches_its_reference_outputs() {
        let mut x = 0;
        let out = [(); 3].map(|()| splitmix64(&mut x));
        assert_eq!(
            out,
            [
                0xe220_a839_7b1d_cdaf,
                0x6e78_9e6a_a1b9_65f4,
                0x06c4_5d18_8009_454f
            ]
        );
    }

    #[test]
    fn xoshiro256_starstar_matches_its_reference_outputs() {
        let mut rng = Rng { s: [1, 2, 3, 4] };
        let out = [(); 4].map(|()| rng.next_u64());
        assert_eq!(out, [11520, 0, 1_509_978_240, 1_215_971_899_390_074_240]);
    }

    #[test]
    fn the_same_seed_gives_the_same_sequence() {
        let (mut a, mut b) = (Rng::seeded(1969), Rng::seeded(1969));
        assert_eq!(a, b);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut c = Rng::seeded(1970);
        let mut a = Rng::seeded(1969);
        let first: Vec<u64> = (0..8).map(|_| a.next_u64()).collect();
        let other: Vec<u64> = (0..8).map(|_| c.next_u64()).collect();
        assert_ne!(first, other);
    }

    #[test]
    fn the_seeded_state_comes_from_splitmix64() {
        let rng = Rng::seeded(0);
        assert_eq!(rng.s[0], 0xe220_a839_7b1d_cdaf);
        assert_eq!(rng.s[1], 0x6e78_9e6a_a1b9_65f4);
    }

    #[test]
    fn floats_are_in_the_unit_interval() {
        let mut rng = Rng::seeded(42);
        let mut sum = 0.0;
        for _ in 0..10_000 {
            let x = rng.next_f64();
            assert!((0.0..1.0).contains(&x));
            sum += x;
        }
        assert!((sum / 10_000.0 - 0.5).abs() < 0.02);
        let mut top = Rng { s: [0; 4] };
        assert_eq!(top.next_f64(), 0.0);
    }
}
