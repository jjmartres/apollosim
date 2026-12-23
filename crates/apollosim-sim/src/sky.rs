//! The sky at the landing site: the Sun, the Earth and the stars, as the flown computer knew them.
//!
//! The Sun and the Moon come from Luminary's ephemeris, LSPOS [SRC-01
//! LUNAR_AND_SOLAR_EPHEMERIDES_SUBROUTINES], with its constants "for 1969 - 1970" [SRC-01
//! CONTROLLED_CONSTANTS, KONMAT to VAL67]: unit vectors in the basic reference system (Earth's mean
//! equator and equinox) at T days from midnight 1 July 1969. The Moon-fixed frame comes from MOONMX
//! [SRC-01 PLANETARY_INERTIAL_ORIENTATION], the Cassini laws with its constants (BSUBO to NODIO,
//! COSI, SINI). Mission time counts from launch, TEPHEM after that midnight [SRC-26]. The stars are
//! the computer's 37 navigation stars [SRC-01 CONTROLLED_CONSTANTS, STAR 1 to 37].
//!
//! Everything is turned into the simulation frame at the site: X up through the landing site (RLS,
//! [SRC-26]), Y north, Z west (downrange).
//!
//! Simplifications: the Moon's physical libration (the pad-loaded vector 504LM, tenths of a
//! milliradian) and the Sun's parallax (0.15°, which LSPOS ignores too) are left out; the Earth sits
//! at the mean Earth–Moon distance REMDIST.

use std::f64::consts::TAU;

use apollosim_agc::trig::{cos, sin};

use crate::math::Vec3;

/// TEPHEM: from midnight 1 July 1969 to launch, 16 July 13:32 GMT, in seconds (134 472 000 cs)
/// [SRC-26 table LM5/4.5.1-1, TEPHEM, addresses 1706–1710].
pub const TEPHEM: f64 = 1_344_720.0;

/// Touchdown, ground elapsed time 102:45:40, in seconds [SRC-08].
pub const TOUCHDOWN: f64 = 102.0 * 3600.0 + 45.0 * 60.0 + 40.0;

/// REMDIST: the mean Earth–Moon distance, in metres [SRC-01 CONTROLLED_CONSTANTS].
pub const REMDIST: f64 = 384_402_000.0;

/// RSUBE: the Earth's radius, in metres [SRC-01 CONTROLLED_CONSTANTS].
pub const RSUBE: f64 = 6_378_166.0;

/// RLS: the landing site, Moon-fixed, in metres [SRC-26, addresses 2022–2027].
const RLS: [f64; 3] = [1_588_471.994, 697_547.495_4, 21_616.999_8];

/// The navigation stars, unit vectors in the basic reference system [SRC-01 CONTROLLED_CONSTANTS]:
/// the flight software's own table, kept with the computers ([`apollosim_agc::simplified::p52`]).
pub const CATALOGUE: [[f64; 3]; 37] = apollosim_agc::simplified::p52::CATALOGUE;

/// The Sun and the Earth seen from the landing site.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// Unit vector toward the Sun, simulation frame.
    pub sun: Vec3,
    /// Unit vector toward the Earth's centre, simulation frame.
    pub earth: Vec3,
    /// The Earth's lit fraction seen from the Moon, 0 (new) to 1 (full).
    pub earth_phase: f64,
    /// The Earth's apparent angular radius, in radians.
    pub earth_radius: f64,
}

/// The sky at ground elapsed time `get`, in seconds.
pub fn sky(get: f64) -> Sky {
    let t = TEPHEM + get;
    let (moon, sun) = lspos(t / 86_400.0);
    let local = Local::at(t);
    // From the site: the Earth at REMDIST from the Moon's centre, the site off that centre.
    let site = local.up_reference * crate::moon::LANDING_SITE_RADIUS;
    let earth = -(moon * REMDIST) - site;
    let distance = earth.norm();
    Sky {
        sun: local.turn(sun),
        earth: local.turn(earth * distance.recip()),
        earth_phase: (1.0 + sun.dot(moon)) / 2.0,
        earth_radius: apollosim_agc::trig::asin(RSUBE / distance),
    }
}

/// The navigation stars at ground elapsed time `get`, unit vectors in the simulation frame.
pub fn stars(get: f64) -> [Vec3; 37] {
    let local = Local::at(TEPHEM + get);
    CATALOGUE.map(|[x, y, z]| local.turn(Vec3::new(x, y, z)))
}

/// The turn from the basic reference system to the simulation frame at ground elapsed time
/// `get` (s): `to_site(get).rotate(v)` is the reference-system direction `v` seen at the site
/// (APS-124: an inertial stable member under the turning site).
pub fn to_site(get: f64) -> crate::math::Quat {
    let local = Local::at(TEPHEM + get);
    let column = |k: usize| {
        let pick = |row: Vec3| [row.x, row.y, row.z][k];
        unit(Vec3::new(
            pick(local.rows[0]),
            pick(local.rows[1]),
            pick(local.rows[2]),
        ))
    };
    crate::csm::from_axes(column(0), column(1), column(2))
}

/// LSPOS: the unit vectors toward the Moon and the Sun from the Earth, basic reference system, at
/// `days` from midnight 1 July 1969. Angles in revolutions, as the computer keeps them.
pub(crate) fn lspos(days: f64) -> (Vec3, Vec3) {
    let s = |rev: f64| sin(TAU * rev);
    let c = |rev: f64| cos(TAU * rev);
    // AMOD, AARG, 1/27; BMOD, BARG, 1/32; CMOD, CARG, 1/365.
    let periodic_moon = 0.017_266_666_66 * s(days * 0.036_291_712 + 0.530_784_445)
        + 0.003_505_277 * s(days * 0.031_25 + 0.585_365_625);
    let periodic_sun = 0.005_325_277 * s(days * 0.002_737_925 - 0.011_063_410_36);
    // LOMO + LOMR T, LOSO + LOSR T, LONO + LONR T.
    let lom = 0.815_282_336 + 0.036_600_98 * days - periodic_moon;
    let los = 0.274_674_910 + 0.002_737_79 * days - periodic_sun;
    let lon = 0.986_209_499 - 0.000_147_19 * days;
    // KONMAT: K1 cos(OBL), K2 −sin(OBL) sin(IM), K3 sin(OBL), K4 cos(OBL) sin(IM).
    let (k1, k2, k3, k4) = (0.917_45, -0.035_71, 0.397_84, 0.082_354);
    let konmat = |a: f64, b: f64, d: f64| unit(Vec3::new(a, k1 * b + k2 * d, k3 * b + k4 * d));
    (
        konmat(c(lom), s(lom), s(lom - lon)),
        konmat(c(los), s(los), 0.0),
    )
}

/// The site's local axes in the basic reference system, and the turn into the simulation frame.
struct Local {
    up_reference: Vec3,
    /// Rows: up, north, west, as reference-system vectors.
    rows: [Vec3; 3],
}

impl Local {
    /// At `t` seconds from midnight 1 July 1969.
    fn at(t: f64) -> Local {
        let m = moonmx(t);
        // Moon-fixed to reference: the transpose of M.
        let to_reference = |v: Vec3| m[0] * v.x + m[1] * v.y + m[2] * v.z;
        let up = unit(Vec3::new(RLS[0], RLS[1], RLS[2]));
        let pole = Vec3::new(0.0, 0.0, 1.0);
        let north = unit(pole - up * pole.dot(up));
        let west = up.cross(north);
        Local {
            up_reference: to_reference(up),
            rows: [to_reference(up), to_reference(north), to_reference(west)],
        }
    }

    /// A reference-system direction in the simulation frame, as a unit vector (the listing's
    /// constants make M orthonormal to about 1e-8 only).
    fn turn(&self, v: Vec3) -> Vec3 {
        unit(Vec3::new(
            self.rows[0].dot(v),
            self.rows[1].dot(v),
            self.rows[2].dot(v),
        ))
    }
}

/// MOONMX: the rows of M, which turns reference-system vectors into Moon-fixed ones, at `t`
/// seconds from midnight 1 July 1969. Each angle is X0 + Ẋ t (radians, the listing's values).
fn moonmx(t: f64) -> [Vec3; 3] {
    let b = 0.409_161_902_99 - 7.197_573_01e-14 * t;
    let f = 5.209_329_478_29 + 2.672_404_10e-6 * t;
    let node = 6.196_536_630_41 - 1.070_470_11e-8 * t;
    let (cos_i, sin_i) = (0.999_641_73, 0.026_765_79);
    let (cb, sb, cn, sn) = (cos(b), sin(b), cos(node), sin(node));
    let a = Vec3::new(cn, cb * sn, sb * sn);
    let bv = Vec3::new(-sn, cb * cn, sb * cn);
    let c = Vec3::new(0.0, -sb, cb);
    let d = bv * cos_i - c * sin_i;
    [
        -(a * cos(f) + d * sin(f)),
        a * sin(f) - d * cos(f),
        bv * sin_i + c * cos_i,
    ]
}

fn unit(v: Vec3) -> Vec3 {
    v * v.norm().recip()
}

#[cfg(test)]
mod tests {
    use apollosim_agc::trig::{asin, atan2};

    use super::*;

    const DEG: f64 = std::f64::consts::PI / 180.0;

    /// Elevation and azimuth (from north toward east), degrees, of a simulation-frame direction.
    fn horizontal(v: Vec3) -> (f64, f64) {
        (asin(v.x) / DEG, atan2(-v.z, v.y) / DEG)
    }

    #[test]
    fn the_sun_matches_the_mission_report() {
        // Touchdown: 11.1° derived from SRC-08 (APS-52); in the east.
        let (el, az) = horizontal(sky(TOUCHDOWN).sun);
        assert!((el - 11.1).abs() < 0.5, "{el}");
        assert!((az - 90.0).abs() < 2.0, "{az}");
        // The start of the EVA, 109:24: 14.5° to 16° [SRC-08 §11].
        let (el, _) = horizontal(sky(109.0 * 3600.0 + 24.0 * 60.0).sun);
        assert!((el - 14.5).abs() < 0.5, "{el}");
    }

    #[test]
    fn the_earth_stands_high_in_the_west() {
        let s = sky(TOUCHDOWN);
        let (el, az) = horizontal(s.earth);
        assert!((el - 58.7).abs() < 0.5, "{el}");
        assert!((az + 88.0).abs() < 2.0, "{az}");
        assert!((s.earth_phase - 0.67).abs() < 0.01, "{}", s.earth_phase);
        // 1.9° across.
        assert!((2.0 * s.earth_radius / DEG - 1.9).abs() < 0.05);
        for v in [s.sun, s.earth] {
            assert!((v.norm() - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn the_catalogue_turns_rigidly() {
        let a = stars(TOUCHDOWN);
        let b = stars(0.0);
        assert_eq!(a.len(), 37);
        for (u, v) in a.iter().zip(&b) {
            assert!((u.norm() - 1.0).abs() < 1e-9);
            assert!((v.norm() - 1.0).abs() < 1e-9);
        }
        // Angles between stars do not change with time.
        let ab = a[0].dot(a[12]);
        let bb = b[0].dot(b[12]);
        assert!((ab - bb).abs() < 1e-7);
        // Pure functions of time.
        assert_eq!(sky(TOUCHDOWN), sky(TOUCHDOWN));
    }
}
