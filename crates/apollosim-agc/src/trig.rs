//! Deterministic elementary functions, shared by the computer and the simulation.
//!
//! The platform's `atan2`, `sin` or `cos` may differ in their last bit between Windows, macOS and
//! Linux, which would break bit-identical runs (constitution III). These are built only from the
//! operations IEEE 754 rounds exactly (`+`, `-`, `*`, `/`, `sqrt`) and comparisons, so they give
//! the same bits everywhere.
//!
//! The arctangent is the Cephes library's: two range reductions, then a rational approximation
//! of degree 4/5, accurate to about one unit in the last place. Sine and cosine are Cephes's too:
//! reduction to an eighth of a turn by π/4 split in three parts, then a polynomial of degree 6 in
//! x². The reduction loses accuracy for angles of thousands of turns, which nothing here needs.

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

/// π/4 in three parts, exact in their products by small integers (Cephes DP1, DP2, DP3).
const DP1: f64 = 7.853_981_256_484_985e-1;
const DP2: f64 = 3.774_894_707_930_798e-8;
const DP3: f64 = 2.695_151_429_079_06e-15;
/// 4/π.
const FOUR_OVER_PI: f64 = 1.273_239_544_735_162_8;

const SIN: [f64; 6] = [
    1.589_623_015_765_465_7e-10,
    -2.505_074_776_285_780_7e-8,
    2.755_731_362_138_572_4e-6,
    -1.984_126_982_958_954e-4,
    8.333_333_333_322_119e-3,
    -1.666_666_666_666_663e-1,
];

const COS: [f64; 6] = [
    -1.135_853_652_138_768_2e-11,
    2.087_570_084_197_473e-9,
    -2.755_731_417_929_674e-7,
    2.480_158_728_885_170_5e-5,
    -1.388_888_888_887_305_6e-3,
    4.166_666_666_666_659_3e-2,
];

fn polynomial(c: &[f64; 6], z: f64) -> f64 {
    ((((c[0] * z + c[1]) * z + c[2]) * z + c[3]) * z + c[4]) * z + c[5]
}

/// `x` reduced to [−π/4, π/4] and its octant (0 to 7, even).
fn reduce(x: f64) -> (f64, u64) {
    let mut y = (x * FOUR_OVER_PI).floor();
    let mut j = (y as u64) & 7;
    if j & 1 == 1 {
        j += 1;
        y += 1.0;
    }
    (((x - y * DP1) - y * DP2) - y * DP3, j & 7)
}

/// sin z and cos z for |z| ≤ π/4.
fn kernels(z: f64) -> (f64, f64) {
    let zz = z * z;
    let sin = z + z * zz * polynomial(&SIN, zz);
    let cos = 1.0 - 0.5 * zz + zz * zz * polynomial(&COS, zz);
    (sin, cos)
}

/// The sine of `x`, in radians.
pub fn sin(x: f64) -> f64 {
    if !x.is_finite() {
        return f64::NAN;
    }
    let negative = x < 0.0;
    let (z, j) = reduce(x.abs());
    let (s, c) = kernels(z);
    let y = match j {
        0 => s,
        2 => c,
        4 => -s,
        _ => -c,
    };
    if negative { -y } else { y }
}

/// The cosine of `x`, in radians.
pub fn cos(x: f64) -> f64 {
    if !x.is_finite() {
        return f64::NAN;
    }
    let (z, j) = reduce(x.abs());
    let (s, c) = kernels(z);
    match j {
        0 => c,
        2 => -s,
        4 => -c,
        _ => s,
    }
}

/// Cephes's `exp` numerator and denominator coefficients, a Padé form in x².
const EXP_P: [f64; 3] = [
    1.261_771_930_748_105_9e-4,
    3.029_944_077_074_419_6e-2,
    9.999_999_999_999_999_9e-1,
];
const EXP_Q: [f64; 4] = [
    3.001_985_051_386_644_5e-6,
    2.524_483_403_496_841e-3,
    2.272_655_482_081_550_3e-1,
    2.0,
];
/// ln 2 split in two parts, the first exact in a few bits (Cephes's C1 and C2).
const LN2_HI: f64 = 6.931_457_519_531_25e-1;
const LN2_LO: f64 = 1.428_606_820_309_417_2e-6;

/// 2 to the integer power `n`, exactly, for the normal range.
fn two_to(n: i64) -> f64 {
    if n > 1023 {
        f64::INFINITY
    } else if n < -1022 {
        // Below the normal range: two steps to keep the subnormals.
        two_to(n + 1022) * two_to(-1022)
    } else {
        f64::from_bits(((n + 1023) as u64) << 52)
    }
}

/// e to the power `x` (APS-105: the atmosphere): Cephes's reduction by ln 2 then a Padé
/// approximation, to about one unit in the last place.
pub fn exp(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x > 709.78 {
        return f64::INFINITY;
    }
    if x < -745.2 {
        return 0.0;
    }
    let n = (x * std::f64::consts::LOG2_E + 0.5).floor();
    let r = x - n * LN2_HI - n * LN2_LO;
    let rr = r * r;
    let px = r * ((EXP_P[0] * rr + EXP_P[1]) * rr + EXP_P[2]);
    let q = ((EXP_Q[0] * rr + EXP_Q[1]) * rr + EXP_Q[2]) * rr + EXP_Q[3];
    let y = 1.0 + 2.0 * (px / (q - px));
    y * two_to(n as i64)
}

/// The natural logarithm of `x` (APS-105): the mantissa brought within [√½, √2), then
/// 2 atanh((m − 1)/(m + 1)) by its series, to about one unit in the last place.
pub fn ln(x: f64) -> f64 {
    if x.is_nan() || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    if x.is_infinite() {
        return f64::INFINITY;
    }
    let (mut m, mut e) = if x < f64::MIN_POSITIVE {
        let bits = (x * two_to(54)).to_bits();
        (bits, -54_i64)
    } else {
        (x.to_bits(), 0)
    };
    e += ((m >> 52) & 0x7ff) as i64 - 1023;
    m = (m & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000;
    let mut m = f64::from_bits(m);
    if m > std::f64::consts::SQRT_2 {
        m *= 0.5;
        e += 1;
    }
    let s = (m - 1.0) / (m + 1.0);
    let ss = s * s;
    let mut term = s;
    let mut sum = 0.0;
    let mut k = 1.0;
    while k < 40.0 {
        sum += term / k;
        term *= ss;
        k += 2.0;
    }
    let e = e as f64;
    2.0 * sum + e * LN2_HI + e * LN2_LO
}

/// `x` to the power `y`, for `x` > 0, through [`exp`] and [`ln`].
pub fn powf(x: f64, y: f64) -> f64 {
    exp(y * ln(x))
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
    fn sin_and_cos_match_the_platform() {
        // SC-004 (APS-109): over ±8 turns.
        let mut worst: f64 = 0.0;
        for i in -100_000..=100_000 {
            let x = f64::from(i) * 0.000_502_7;
            worst = worst.max((sin(x) - x.sin()).abs());
            worst = worst.max((cos(x) - x.cos()).abs());
        }
        for x in [0.0, 1e-300, FRAC_PI_4, FRAC_PI_2, PI, -PI, 2.0 * PI] {
            worst = worst.max((sin(x) - x.sin()).abs());
            worst = worst.max((cos(x) - x.cos()).abs());
        }
        assert!(worst < 1e-15, "{worst}");
        assert!(sin(f64::INFINITY).is_nan() && cos(f64::NAN).is_nan());
        assert_eq!((sin(0.0), cos(0.0)), (0.0, 1.0));
    }

    #[test]
    fn sin_and_cos_are_pinned() {
        let bits = [sin(0.5), cos(0.5), sin(-2.5), cos(3.0)].map(f64::to_bits);
        assert_eq!(
            bits,
            [
                0x3fde_aee8_744b_05f0,
                0x3fec_1528_065b_7d50,
                0xbfe3_26af_0dcf_cab0,
                0xbfef_ae04_be85_e5d2,
            ],
            "{bits:x?}"
        );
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
    #[test]
    fn exp_ln_and_powf_match_the_platform() {
        // APS-105: within a few units in the last place over the atmosphere's range and beyond.
        for i in -4000..=4000 {
            let x = f64::from(i) * 0.173_1;
            let want = x.exp();
            assert!(((exp(x) - want) / want).abs() < 4e-16, "exp({x})");
        }
        for i in 1..=4000 {
            let x = f64::from(i) * 0.731 * 1.7_f64.powi(i % 50 - 25);
            assert!(
                (ln(x) - x.ln()).abs() <= 4e-16 * x.ln().abs().max(1.0),
                "ln({x})"
            );
        }
        assert!(
            (powf(216.65 / 288.15, 5.255_876) - (216.65_f64 / 288.15).powf(5.255_876)).abs()
                < 1e-15
        );
        assert_eq!(exp(0.0), 1.0);
        assert_eq!(ln(1.0), 0.0);
        assert!(exp(f64::NAN).is_nan() && ln(-1.0).is_nan());
        assert_eq!(exp(1000.0), f64::INFINITY);
        assert_eq!(exp(-1000.0), 0.0);
        assert_eq!(ln(0.0), f64::NEG_INFINITY);
        assert_eq!(ln(f64::INFINITY), f64::INFINITY);
        assert!((ln(1e-310) - 1e-310_f64.ln()).abs() < 1e-12);
        assert!(exp(-740.0) > 0.0);
    }
}
