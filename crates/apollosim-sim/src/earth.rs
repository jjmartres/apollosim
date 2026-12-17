//! The Earth: its gravity, its rotation and the Earth-centred inertial frame of the cruise
//! (APS-104).
//!
//! The frame is Earth-centred and inertial: X toward the mean equinox of date, Z toward the north
//! pole, on the mean equator of date. Ground elapsed time (GET) counts from the launch of
//! Apollo 11, 16 July 1969 13:32:00 UTC [SRC-08].
//!
//! The Earth turns at its sidereal rate from the Greenwich mean sidereal time of the launch
//! (IAU 1982), which places the geographic positions of the mission report's tables.
//!
//! Simplification: the Earth is a point mass, without its J2 flattening, which matters little
//! on a translunar coast. Precession and nutation are left out over the cruise's three days.

use std::f64::consts::TAU;

use apollosim_agc::trig::{cos, sin};

use crate::math::Vec3;

/// The Earth's gravitational parameter, m³/s² (WGS 84).
pub const MU: f64 = 3.986_004_418e14;

/// The Earth's equatorial radius, m (WGS 84).
pub const RADIUS: f64 = 6_378_137.0;

/// The Earth's flattening (WGS 84): the entry measures altitudes above the ellipsoid and
/// latitudes as geodetic, as the mission report does (APS-105).
pub const FLATTENING: f64 = 1.0 / 298.257_223_563;

/// The Earth's rotation rate, rad/s (sidereal).
pub const ROTATION: f64 = 7.292_115_146_7e-5;

/// The top of the sensible atmosphere, 400,000 ft (entry interface) above the radius, m.
pub const ENTRY_INTERFACE: f64 = RADIUS + 400_000.0 * 0.3048;

/// The launch, as a Julian date (UTC): 16 July 1969 13:32:00 [SRC-08].
pub const LAUNCH_JD: f64 = 2_440_418.5 + (13.0 + 32.0 / 60.0) / 24.0;

/// One nautical mile, m.
pub const NM: f64 = 1852.0;

/// The Julian date at `get` seconds after launch.
pub fn julian_date(get: f64) -> f64 {
    LAUNCH_JD + get / 86_400.0
}

/// The Greenwich mean sidereal time at `get` seconds after launch, radians in [0, 2π) (IAU 1982,
/// Meeus eq. 12.4).
pub fn gmst(get: f64) -> f64 {
    let jd = julian_date(get);
    let d = jd - 2_451_545.0;
    let t = d / 36_525.0;
    let degrees =
        280.460_618_37 + 360.985_647_366_29 * d + 0.000_387_933 * t * t - t * t * t / 38_710_000.0;
    degrees.rem_euclid(360.0).to_radians()
}

/// The inertial unit vectors of the local frame at geocentric `latitude` and `longitude`
/// (radians, east positive) at `get`: up, east and north.
pub fn local_axes(latitude: f64, longitude: f64, get: f64) -> (Vec3, Vec3, Vec3) {
    let angle = (gmst(get) + longitude).rem_euclid(TAU);
    let (sl, cl) = (sin(latitude), cos(latitude));
    let (sa, ca) = (sin(angle), cos(angle));
    let up = Vec3::new(cl * ca, cl * sa, sl);
    let east = Vec3::new(-sa, ca, 0.0);
    let north = Vec3::new(-sl * ca, -sl * sa, cl);
    (up, east, north)
}

/// The inertial position and velocity from a trajectory table's line: geocentric `latitude` and
/// `longitude` (degrees, east positive), `altitude` above [`RADIUS`] (m), space-fixed `speed`
/// (m/s), `flight_path` angle above the local horizontal and `heading` east of north (degrees),
/// at `get`.
pub fn from_flight(
    latitude: f64,
    longitude: f64,
    altitude: f64,
    speed: f64,
    flight_path: f64,
    heading: f64,
    get: f64,
) -> (Vec3, Vec3) {
    let (up, east, north) = local_axes(latitude.to_radians(), longitude.to_radians(), get);
    let (sg, cg) = (sin(flight_path.to_radians()), cos(flight_path.to_radians()));
    let (sh, ch) = (sin(heading.to_radians()), cos(heading.to_radians()));
    let position = up * (RADIUS + altitude);
    let velocity = (up * sg + (north * ch + east * sh) * cg) * speed;
    (position, velocity)
}

/// The altitude above [`RADIUS`] (m), the space-fixed flight path angle (radians, above the
/// local horizontal) and the speed (m/s) of an inertial state.
pub fn flight(position: Vec3, velocity: Vec3) -> (f64, f64, f64) {
    let r = position.norm();
    let v = velocity.norm();
    let radial = position.dot(velocity) / r;
    let gamma = apollosim_agc::trig::asin((radial / v).clamp(-1.0, 1.0));
    (r - RADIUS, gamma, v)
}

/// The geocentric latitude and longitude (degrees, east positive, in (−180, 180]) under
/// `position` at `get`.
pub fn geographic(position: Vec3, get: f64) -> (f64, f64) {
    let r = position.norm();
    let latitude = apollosim_agc::trig::asin((position.z / r).clamp(-1.0, 1.0));
    let right_ascension = apollosim_agc::trig::atan2(position.y, position.x);
    let mut longitude = (right_ascension - gmst(get)).rem_euclid(TAU);
    if longitude > std::f64::consts::PI {
        longitude -= TAU;
    }
    (latitude.to_degrees(), longitude.to_degrees())
}

/// The geocentric latitude (degrees) of a geodetic latitude (degrees) on the ellipsoid.
pub fn geocentric(geodetic: f64) -> f64 {
    let p = geodetic.to_radians();
    let k = (1.0 - FLATTENING) * (1.0 - FLATTENING);
    apollosim_agc::trig::atan2(k * sin(p), cos(p)).to_degrees()
}

/// The geodetic latitude (degrees) of a geocentric latitude (degrees) on the ellipsoid.
pub fn geodetic(geocentric: f64) -> f64 {
    let p = geocentric.to_radians();
    let k = (1.0 - FLATTENING) * (1.0 - FLATTENING);
    apollosim_agc::trig::atan2(sin(p), k * cos(p)).to_degrees()
}

/// The ellipsoid's radius (m) at a geocentric latitude (degrees).
pub fn ellipsoid_radius(geocentric: f64) -> f64 {
    let s = sin(geocentric.to_radians());
    let b = RADIUS * (1.0 - FLATTENING);
    let c = cos(geocentric.to_radians());
    RADIUS * b / ((b * c) * (b * c) + (RADIUS * s) * (RADIUS * s)).sqrt()
}

/// The height of `position` above the ellipsoid, m (along the radius, close enough at entry
/// altitudes).
pub fn altitude(position: Vec3) -> f64 {
    let r = position.norm();
    let latitude = apollosim_agc::trig::asin((position.z / r).clamp(-1.0, 1.0));
    r - ellipsoid_radius(latitude.to_degrees())
}

/// The great-circle distance (m, on [`RADIUS`]) between two points given by latitude and
/// longitude, degrees.
pub fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (p1, p2) = (a.0.to_radians(), b.0.to_radians());
    let dl = (b.1 - a.1).to_radians();
    let x = cos(p2) * sin(dl);
    let y = cos(p1) * sin(p2) - sin(p1) * cos(p2) * cos(dl);
    let z = sin(p1) * sin(p2) + cos(p1) * cos(p2) * cos(dl);
    RADIUS * apollosim_agc::trig::atan2((x * x + y * y).sqrt(), z)
}

/// The Earth's gravitational acceleration at `position`, m/s²: −μ r/|r|³.
/// The Earth's second zonal harmonic, J2 (WGS 84).
pub const J2: f64 = 1.082_63e-3;

/// The flattening's pull, J2, at `position` (inertial, the pole on Z), m/s²: the entry's
/// navigation in Comanche055 carries it (APS-105), so its world does.
pub fn j2(position: Vec3) -> Vec3 {
    let r = position.norm();
    if r == 0.0 {
        return Vec3::ZERO;
    }
    let z = position.z / r;
    let k = -1.5 * J2 * MU * RADIUS * RADIUS / r.powi(4);
    Vec3::new(
        k * (1.0 - 5.0 * z * z) * position.x / r,
        k * (1.0 - 5.0 * z * z) * position.y / r,
        k * (3.0 - 5.0 * z * z) * z,
    )
}

/// The Earth's pull as a point mass at `position`, m/s².
pub fn gravity(position: Vec3) -> Vec3 {
    let r = position.norm();
    if r == 0.0 {
        return Vec3::ZERO;
    }
    position * (-MU / (r * r * r))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FT: f64 = 0.3048;

    #[test]
    fn the_launch_epoch_is_16_july_1969_at_13_32_utc() {
        // JD 2440419.063889 (Meeus' algorithm 7.1 for 1969 July 16.5639).
        assert!((LAUNCH_JD - 2_440_419.063_889).abs() < 1e-6);
        assert!((julian_date(86_400.0) - LAUNCH_JD - 1.0).abs() < 1e-12);
    }

    #[test]
    fn j2_pulls_the_equator_and_pushes_the_poles() {
        let equator = j2(Vec3::new(RADIUS, 0.0, 0.0));
        assert!(
            equator.x < 0.0 && (equator.x + 0.0159).abs() < 0.0005,
            "{equator:?}"
        );
        let pole = j2(Vec3::new(0.0, 0.0, RADIUS));
        assert!(pole.z > 0.0 && (pole.z - 0.0318).abs() < 0.001, "{pole:?}");
        assert_eq!(j2(Vec3::ZERO), Vec3::ZERO);
    }

    #[test]
    fn sidereal_time_matches_meeus_example_12a() {
        // 10 April 1987 0h UT: GMST 13h10m46.3668s = 197.693195°.
        let jd = 2_446_895.5;
        let get = (jd - LAUNCH_JD) * 86_400.0;
        let degrees = gmst(get).to_degrees();
        assert!((degrees - 197.693_195).abs() < 1e-4, "{degrees}");
    }

    #[test]
    fn the_sidereal_time_advances_one_turn_a_sidereal_day() {
        let sidereal_day = TAU / ROTATION;
        let a = gmst(1000.0);
        let b = gmst(1000.0 + sidereal_day);
        assert!((a - b).abs() < 1e-5, "{a} {b}");
    }

    #[test]
    fn a_flight_line_round_trips() {
        // SRC-08 table 7-II, translunar injection cutoff.
        let get = 2.0 * 3600.0 + 50.0 * 60.0 + 3.2;
        let (r, v) = from_flight(9.52, -165.61, 173.3 * NM, 35_567.0 * FT, 6.91, 59.93, get);
        let (h, gamma, speed) = flight(r, v);
        assert!((h - 173.3 * NM).abs() < 1e-3);
        assert!((gamma.to_degrees() - 6.91).abs() < 1e-9);
        assert!((speed - 35_567.0 * FT).abs() < 1e-6);
        let (lat, lon) = geographic(r, get);
        assert!(
            (lat - 9.52).abs() < 1e-9 && (lon + 165.61).abs() < 1e-9,
            "{lat} {lon}"
        );
    }

    #[test]
    fn local_axes_are_orthonormal_and_right_handed() {
        let (up, east, north) = local_axes(0.4, 2.0, 500.0);
        for a in [up, east, north] {
            assert!((a.norm() - 1.0).abs() < 1e-12);
        }
        assert!(up.dot(east).abs() < 1e-12 && up.dot(north).abs() < 1e-12);
        assert!((east.cross(north) - up).norm() < 1e-12);
    }

    #[test]
    fn gravity_points_down_with_mu_over_r_squared() {
        let g = gravity(Vec3::new(RADIUS, 0.0, 0.0));
        assert!((g.x + MU / (RADIUS * RADIUS)).abs() < 1e-12 && g.y == 0.0);
        assert_eq!(gravity(Vec3::ZERO), Vec3::ZERO);
    }
    #[test]
    fn the_ellipsoid_s_latitudes_and_radius() {
        // 13.32°N geodetic is 0.085° lower geocentric: 5 n.mi., why the entry needs it.
        assert!(
            (geocentric(13.32) - 13.234).abs() < 0.001,
            "{}",
            geocentric(13.32)
        );
        assert!((geodetic(geocentric(13.32)) - 13.32).abs() < 1e-9);
        assert_eq!(geocentric(0.0), 0.0);
        assert!((ellipsoid_radius(0.0) - RADIUS).abs() < 1e-6);
        assert!((ellipsoid_radius(90.0) - 6_356_752.314).abs() < 0.01);
        let p = Vec3::new(0.0, 0.0, ellipsoid_radius(90.0) + 100.0);
        assert!((altitude(p) - 100.0).abs() < 1e-6);
        // One degree of longitude on the equator: 60 n.mi. on this sphere, about.
        let d = distance((0.0, 10.0), (0.0, 11.0));
        assert!((d - RADIUS * 1f64.to_radians()).abs() < 1e-6);
        assert!(distance((13.3, -169.15), (13.3, -169.15)) < 1e-6);
    }
}
