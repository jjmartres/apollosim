//! Where the Moon and the Sun are during the cruise (APS-104): low-precision analytical
//! ephemerides, geocentric, in the Earth-centred inertial frame of [`crate::earth`] (mean equator
//! and equinox of date).
//!
//! - **Moon**: Meeus, *Astronomical Algorithms* (2nd ed.), chapter 47, with the larger periodic
//!   terms of tables 47.A (32 for the longitude and the distance) and 47.B (20 for the latitude).
//!   That is about 0.01° in direction and 10 km in distance.
//! - **Sun**: chapter 25, low accuracy, about 0.01°.
//!
//! The ecliptic of date is turned onto the equator by the mean obliquity (eq. 22.2). Dynamical
//! time runs 40 s ahead of UTC in 1969 (ΔT).
//!
//! Simplifications: no nutation and no aberration. The flight software's own ephemeris for the
//! landing sky is [`crate::sky`]'s, which is coarser.

use apollosim_agc::trig::{cos, sin};

use crate::earth::julian_date;
use crate::math::Vec3;

/// The Moon's gravitational parameter, m³/s² (DE 405).
pub const MU_MOON: f64 = 4.902_800_066e12;

/// The Sun's gravitational parameter, m³/s².
pub const MU_SUN: f64 = 1.327_124_400_18e20;

/// The Moon's mean radius, m.
pub const MOON_RADIUS: f64 = 1_737_400.0;

/// The astronomical unit, m.
pub const AU: f64 = 149_597_870_700.0;

/// ΔT, dynamical time minus UTC in July 1969, s.
const DELTA_T: f64 = 40.0;

/// Longitude and distance terms (table 47.A): D, M, M′, F, Σl (10⁻⁶ °), Σr (10⁻³ km).
const LR: [(i8, i8, i8, i8, f64, f64); 32] = [
    (0, 0, 1, 0, 6_288_774.0, -20_905_355.0),
    (2, 0, -1, 0, 1_274_027.0, -3_699_111.0),
    (2, 0, 0, 0, 658_314.0, -2_955_968.0),
    (0, 0, 2, 0, 213_618.0, -569_925.0),
    (0, 1, 0, 0, -185_116.0, 48_888.0),
    (0, 0, 0, 2, -114_332.0, -3_149.0),
    (2, 0, -2, 0, 58_793.0, 246_158.0),
    (2, -1, -1, 0, 57_066.0, -152_138.0),
    (2, 0, 1, 0, 53_322.0, -170_733.0),
    (2, -1, 0, 0, 45_758.0, -204_586.0),
    (0, 1, -1, 0, -40_923.0, -129_620.0),
    (1, 0, 0, 0, -34_720.0, 108_743.0),
    (0, 1, 1, 0, -30_383.0, 104_755.0),
    (2, 0, 0, -2, 15_327.0, 10_321.0),
    (0, 0, 1, 2, -12_528.0, 0.0),
    (0, 0, 1, -2, 10_980.0, 79_661.0),
    (4, 0, -1, 0, 10_675.0, -34_782.0),
    (0, 0, 3, 0, 10_034.0, -23_210.0),
    (4, 0, -2, 0, 8_548.0, -21_636.0),
    (2, 1, -1, 0, -7_888.0, 24_208.0),
    (2, 1, 0, 0, -6_766.0, 30_824.0),
    (1, 0, -1, 0, -5_163.0, -8_379.0),
    (1, 1, 0, 0, 4_987.0, -16_675.0),
    (2, -1, 1, 0, 4_036.0, -12_831.0),
    (2, 0, 2, 0, 3_994.0, -10_445.0),
    (4, 0, 0, 0, 3_861.0, -11_650.0),
    (2, 0, -3, 0, 3_665.0, 14_403.0),
    (0, 1, -2, 0, -2_689.0, -7_003.0),
    (2, 0, -1, 2, -2_602.0, 0.0),
    (2, -1, -2, 0, 2_390.0, 10_056.0),
    (1, 0, 1, 0, -2_348.0, 6_322.0),
    (2, -2, 0, 0, 2_236.0, -9_884.0),
];

/// Latitude terms (table 47.B): D, M, M′, F, Σb (10⁻⁶ °).
const B: [(i8, i8, i8, i8, f64); 20] = [
    (0, 0, 0, 1, 5_128_122.0),
    (0, 0, 1, 1, 280_602.0),
    (0, 0, 1, -1, 277_693.0),
    (2, 0, 0, -1, 173_237.0),
    (2, 0, -1, 1, 55_413.0),
    (2, 0, -1, -1, 46_271.0),
    (2, 0, 0, 1, 32_573.0),
    (0, 0, 2, 1, 17_198.0),
    (2, 0, 1, -1, 9_266.0),
    (0, 0, 2, -1, 8_822.0),
    (2, -1, 0, -1, 8_216.0),
    (2, 0, -2, -1, 4_324.0),
    (2, 0, 1, 1, 4_200.0),
    (2, 1, 0, -1, -3_359.0),
    (2, -1, -1, 1, 2_463.0),
    (2, -1, 0, 1, 2_211.0),
    (2, -1, -1, -1, 2_065.0),
    (0, 1, -1, -1, -1_870.0),
    (4, 0, -1, -1, 1_828.0),
    (0, 1, 0, 1, -1_794.0),
];

/// The sine of an angle in degrees, reduced to a turn first so the reduction stays exact.
fn sind(degrees: f64) -> f64 {
    sin(degrees.rem_euclid(360.0).to_radians())
}

/// The cosine of an angle in degrees, reduced to a turn first.
fn cosd(degrees: f64) -> f64 {
    cos(degrees.rem_euclid(360.0).to_radians())
}

/// Julian centuries of dynamical time since J2000.0 at Julian date (UTC) `jd`.
fn centuries(jd: f64) -> f64 {
    (jd + DELTA_T / 86_400.0 - 2_451_545.0) / 36_525.0
}

/// The mean obliquity of the ecliptic at `t` centuries, degrees (Meeus eq. 22.2).
fn obliquity(t: f64) -> f64 {
    23.439_291_111 - (46.815_0 * t + 0.000_59 * t * t - 0.001_813 * t * t * t) / 3600.0
}

/// The Moon's geocentric ecliptic longitude and latitude (degrees, mean equinox of date) and
/// distance (km) at Julian date (UTC) `jd`.
pub fn moon_ecliptic(jd: f64) -> (f64, f64, f64) {
    let t = centuries(jd);
    let (t2, t3, t4) = (t * t, t * t * t, t * t * t * t);
    let lp = 218.316_447_7 + 481_267.881_234_21 * t - 0.001_578_6 * t2 + t3 / 538_841.0
        - t4 / 65_194_000.0;
    let d = 297.850_192_1 + 445_267.111_403_4 * t - 0.001_881_9 * t2 + t3 / 545_868.0
        - t4 / 113_065_000.0;
    let m = 357.529_109_2 + 35_999.050_290_9 * t - 0.000_153_6 * t2 + t3 / 24_490_000.0;
    let mp = 134.963_396_4 + 477_198.867_505_5 * t + 0.008_741_4 * t2 + t3 / 69_699.0
        - t4 / 14_712_000.0;
    let f = 93.272_095_0 + 483_202.017_523_3 * t - 0.003_653_9 * t2 - t3 / 3_526_000.0
        + t4 / 863_310_000.0;
    let a1 = 119.75 + 131.849 * t;
    let a2 = 53.09 + 479_264.290 * t;
    let a3 = 313.45 + 481_266.484 * t;
    let e = 1.0 - 0.002_516 * t - 0.000_007_4 * t2;
    let eccentricity = |k: i8| match k.abs() {
        1 => e,
        2 => e * e,
        _ => 1.0,
    };
    let argument = |kd: i8, km: i8, kmp: i8, kf: i8| {
        f64::from(kd) * d + f64::from(km) * m + f64::from(kmp) * mp + f64::from(kf) * f
    };
    let (mut sl, mut sr) = (0.0, 0.0);
    for &(kd, km, kmp, kf, l, r) in &LR {
        let x = argument(kd, km, kmp, kf);
        let k = eccentricity(km);
        sl += l * k * sind(x);
        sr += r * k * cosd(x);
    }
    let mut sb = 0.0;
    for &(kd, km, kmp, kf, b) in &B {
        sb += b * eccentricity(km) * sind(argument(kd, km, kmp, kf));
    }
    sl += 3958.0 * sind(a1) + 1962.0 * sind(lp - f) + 318.0 * sind(a2);
    sb += -2235.0 * sind(lp)
        + 382.0 * sind(a3)
        + 175.0 * sind(a1 - f)
        + 175.0 * sind(a1 + f)
        + 127.0 * sind(lp - mp)
        - 115.0 * sind(lp + mp);
    (
        (lp + sl / 1e6).rem_euclid(360.0),
        sb / 1e6,
        385_000.56 + sr / 1000.0,
    )
}

/// The Sun's geometric ecliptic longitude (degrees, mean equinox of date) and distance (AU) at
/// Julian date (UTC) `jd` (Meeus ch. 25, low accuracy).
pub fn sun_ecliptic(jd: f64) -> (f64, f64) {
    let t = centuries(jd);
    let l0 = 280.466_46 + 36_000.769_83 * t + 0.000_303_2 * t * t;
    let m = 357.529_11 + 35_999.050_29 * t - 0.000_153_7 * t * t;
    let e = 0.016_708_634 - 0.000_042_037 * t - 0.000_000_126_7 * t * t;
    let c = (1.914_602 - 0.004_817 * t - 0.000_014 * t * t) * sind(m)
        + (0.019_993 - 0.000_101 * t) * sind(2.0 * m)
        + 0.000_289 * sind(3.0 * m);
    let v = m + c;
    let r = 1.000_001_018 * (1.0 - e * e) / (1.0 + e * cosd(v));
    ((l0 + c).rem_euclid(360.0), r)
}

/// The equatorial vector of ecliptic `longitude` and `latitude` (degrees) at `distance`, with
/// the obliquity at `t` centuries.
fn equatorial(longitude: f64, latitude: f64, distance: f64, t: f64) -> Vec3 {
    let eps = obliquity(t);
    let (se, ce) = (sind(eps), cosd(eps));
    let (sl, cl) = (sind(longitude), cosd(longitude));
    let (sb, cb) = (sind(latitude), cosd(latitude));
    Vec3::new(
        distance * cb * cl,
        distance * (ce * cb * sl - se * sb),
        distance * (se * cb * sl + ce * sb),
    )
}

/// The Moon's geocentric position at `get` seconds after launch, m, Earth-centred inertial.
pub fn moon(get: f64) -> Vec3 {
    let jd = julian_date(get);
    let (l, b, d) = moon_ecliptic(jd);
    equatorial(l, b, d * 1000.0, centuries(jd))
}

/// The Sun's geocentric position at `get` seconds after launch, m, Earth-centred inertial.
pub fn sun(get: f64) -> Vec3 {
    let jd = julian_date(get);
    let (l, r) = sun_ecliptic(jd);
    equatorial(l, 0.0, r * AU, centuries(jd))
}

/// The Moon's geocentric velocity at `get`, m/s, by a central difference over 60 s.
pub fn moon_velocity(get: f64) -> Vec3 {
    (moon(get + 30.0) - moon(get - 30.0)) * (1.0 / 60.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The UTC Julian date whose dynamical time is `jde`.
    fn utc(jde: f64) -> f64 {
        jde - DELTA_T / 86_400.0
    }

    #[test]
    fn the_moon_matches_meeus_example_47a() {
        // 1992 April 12, 0h TD: λ 133.162655°, β −3.229126°, Δ 368409.7 km.
        let (l, b, d) = moon_ecliptic(utc(2_448_724.5));
        assert!((l - 133.162_655).abs() < 0.02, "{l}");
        assert!((b + 3.229_126).abs() < 0.02, "{b}");
        assert!((d - 368_409.7).abs() < 30.0, "{d}");
    }

    #[test]
    fn the_sun_matches_meeus_example_25a() {
        // 1992 October 13.0 TD: true longitude 199.90988°, R 0.99766 AU.
        let (l, r) = sun_ecliptic(utc(2_448_908.5));
        assert!((l - 199.909_88).abs() < 0.001, "{l}");
        assert!((r - 0.997_66).abs() < 1e-5, "{r}");
    }

    #[test]
    fn the_obliquity_matches_meeus_example_22a() {
        // 1987 April 10, 0h TD: ε0 = 23°26′27.407″.
        let t = centuries(utc(2_446_895.5));
        let eps = obliquity(t);
        assert!(
            (eps - (23.0 + 26.0 / 60.0 + 27.407 / 3600.0)).abs() < 1e-5,
            "{eps}"
        );
    }

    #[test]
    fn the_moon_and_the_sun_agree_with_the_flight_software_s_ephemeris() {
        // Luminary's LSPOS [SRC-01] is coarser but independent: it keeps two of the Moon's
        // periodic terms and leaves out the variation (0.66°), so it is about a degree off.
        for get in [0.0, 100_000.0, 273_000.0] {
            let (lm, ls) = crate::sky::lspos((crate::sky::TEPHEM + get) / 86_400.0);
            let m = moon(get);
            let s = sun(get);
            let angle = |a: Vec3, b: Vec3| (a.dot(b) / a.norm() / b.norm()).acos().to_degrees();
            assert!(angle(m, lm) < 1.5, "moon {get}: {}", angle(m, lm));
            assert!(angle(s, ls) < 0.1, "sun {get}: {}", angle(s, ls));
            let distance = m.norm() / 1000.0;
            assert!((356_000.0..407_000.0).contains(&distance), "{distance}");
        }
    }

    #[test]
    fn the_equatorial_vector_keeps_its_length_and_the_equinox() {
        let v = equatorial(0.0, 0.0, 2.0, 0.0);
        assert!((v - Vec3::new(2.0, 0.0, 0.0)).norm() < 1e-12);
        let w = equatorial(90.0, 0.0, 1.0, 0.0);
        let eps = obliquity(0.0).to_radians();
        assert!((w.y - eps.cos()).abs() < 1e-9 && (w.z - eps.sin()).abs() < 1e-9);
    }

    #[test]
    fn the_moon_moves_about_one_kilometre_a_second() {
        let v = moon_velocity(10_000.0).norm();
        assert!((900.0..1_100.0).contains(&v), "{v}");
    }
}
