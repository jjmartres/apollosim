//! Deterministic elementary functions, shared by the computer and the simulation.
//!
//! The platform's `atan2`, `sin` or `cos` may differ in their last bit between Windows, macOS and
//! Linux, which would break bit-identical runs (constitution III). These are built only from the
//! operations IEEE 754 rounds exactly (`+`, `-`, `*`, `/`, `sqrt`) and comparisons, so they give
//! the same bits everywhere.
//!
//! The arctangent is the Cephes library's: two range reductions, then a rational approximation
//! of degree 4/5, accurate to about one unit in the last place.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// tan(3π/8).
const TAN_3PI_8: f64 = 2.414_213_562_373_095;
/// The low-order bits of π/4 lost in `FRAC_PI_4`, added back after a reduction.
const MOREBITS: f64 = 6.123_233_995_736_766e-17;

const P: [f64; 5] = [
    -8.750_608_600_031_904e-1,
    -1.615_753_718_733_365e1,
    -7.500_855_792_314_705e1,
    -1.228_866_684_490_136_2e2,
    -6.485_021_904_942_025e1,
];

const Q: [f64; 5] = [
    2.485_846_490_142_306_3e1,
    1.650_270_098_316_988_6e2,
    4.328_810_604_912_903e2,
    4.853_903_996_359_137e2,
    1.945_506_571_482_614e2,
];

/// The arctangent of `x`, in (−π/2, π/2).
pub fn atan(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    let negative = x < 0.0;
    let mut x = x.abs();
    let (base, extra) = if x > TAN_3PI_8 {
        x = -1.0 / x;
        (FRAC_PI_2, 2.0 * MOREBITS)
    } else if x > 0.66 {
        x = (x - 1.0) / (x + 1.0);
        (FRAC_PI_4, MOREBITS)
    } else {
        (0.0, 0.0)
    };
    let z = x * x;
    let p = (((P[0] * z + P[1]) * z + P[2]) * z + P[3]) * z + P[4];
    let q = ((((z + Q[0]) * z + Q[1]) * z + Q[2]) * z + Q[3]) * z + Q[4];
    let y = base + (x * z * p / q + extra) + x;
    if negative { -y } else { y }
}

/// The angle of the point (`x`, `y`) from the +x axis, in (−π, π]; zero at the origin.
pub fn atan2(y: f64, x: f64) -> f64 {
    if x == 0.0 {
        return if y > 0.0 {
            FRAC_PI_2
        } else if y < 0.0 {
            -FRAC_PI_2
        } else {
            0.0
        };
    }
    let a = atan(y / x);
    if x > 0.0 {
        a
    } else if y < 0.0 {
        a - PI
    } else {
        a + PI
    }
}

/// The arcsine of `x`, in [−π/2, π/2]; `x` is held within [−1, 1].
pub fn asin(x: f64) -> f64 {
    let x = x.clamp(-1.0, 1.0);
    atan2(x, ((1.0 - x) * (1.0 + x)).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atan_matches_the_platform() {
        // SC-003: within 1e-15 rad across the reductions and far out.
        let mut worst: f64 = 0.0;
        for i in -20_000..=20_000 {
            let x = f64::from(i) * 0.000_731;
            worst = worst.max((atan(x) - x.atan()).abs());
        }
        for x in [
            1e-300,
            1e-8,
            0.66,
            0.660_000_1,
            TAN_3PI_8,
            1e8,
            1e300,
            f64::INFINITY,
        ] {
            worst = worst.max((atan(x) - x.atan()).abs());
            worst = worst.max((atan(-x) - (-x).atan()).abs());
        }
        assert!(worst < 1e-15, "{worst}");
        assert!(atan(f64::NAN).is_nan());
        assert_eq!(atan(0.0), 0.0);
    }

    #[test]
    fn atan2_covers_every_quadrant() {
        let mut worst: f64 = 0.0;
        for i in 0..3_600 {
            let t = f64::from(i) * 0.1_f64.to_radians() - PI + 1e-9;
            for r in [1e-6, 1.0, 1e6] {
                let (y, x) = (r * t.sin(), r * t.cos());
                worst = worst.max((atan2(y, x) - y.atan2(x)).abs());
            }
        }
        assert!(worst < 2e-15, "{worst}");
        assert_eq!(atan2(0.0, 0.0), 0.0);
        assert_eq!(atan2(1.0, 0.0), FRAC_PI_2);
        assert_eq!(atan2(-1.0, 0.0), -FRAC_PI_2);
        assert_eq!(atan2(0.0, -1.0), PI);
    }

    #[test]
    fn asin_matches_the_platform_and_clamps() {
        let mut worst: f64 = 0.0;
        for i in -1_000..=1_000 {
            let x = f64::from(i) / 1_000.0;
            worst = worst.max((asin(x) - x.asin()).abs());
        }
        assert!(worst < 2e-15, "{worst}");
        assert_eq!(asin(2.0), FRAC_PI_2);
        assert_eq!(asin(-2.0), -FRAC_PI_2);
    }

    #[test]
    fn values_are_pinned() {
        // The same bits on every platform (checked in the three-OS CI).
        let bits = [atan(0.5), atan(3.0), atan2(-2.0, -7.0), asin(0.3)].map(f64::to_bits);
        assert_eq!(
            bits,
            [
                0x3fdd_ac67_0561_bb4f,
                0x3ff3_fc17_6b7a_8561,
                0xc006_e806_2854_db5e,
                0x3fd3_8015_9e14_f6ff,
            ],
            "{bits:x?}"
        );
    }
}
