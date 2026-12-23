//! The alignment optical telescope's geometry on the lunar surface (APS-124), after Luminary099
//! [SRC-01 `AOTMARK.agc` OANB and SURFSTAR, `P51-P53.agc` R59; pad load AOTAZ, AOTEL].
//!
//! The AOT looks out at one of six detents: an azimuth about the navigation base's X axis (up,
//! the thrust axis) from +Z (forward), at about 45° elevation. Its reticle carries a straight
//! line through the centre, the cursor, and an Archimedes spiral, each turned by a counter read
//! in degrees. On the surface the crew turns the cursor onto the star and reads it, then the
//! spiral, and keys both readings (V06N79). For a star at an angle `sep` from the optic axis:
//!
//! - cursor = the polar angle of the plane through the axis and the star, measured by its
//!   normal OA × star from R59's reference OA × X, plus the detent's azimuth (R59): the star's
//!   own polar angle plus 90°;
//! - spiral = cursor + 12·sep (R59), so SURFSTAR finds sep = (360° + spiral − cursor)/12.
//!
//! Angles here are radians unless named in degrees; vectors are navigation-base unit vectors.

use super::conic::{Vector, cross, dot, norm, scale, sub, unit};
use crate::trig::{atan2, cos, sin};

/// One CDU count, radians: 0o40000 counts are half a revolution.
const CDU: f64 = std::f64::consts::PI / 16_384.0;

/// AOTAZ, the detents' azimuths, pad-loaded words for detents 1 to 6 [SRC-01 pad load].
const AOTAZ: [u16; 6] = [0o65244, 0o77762, 0o12476, 0o25247, 0o37771, 0o52510];

/// AOTEL, the detents' elevations, pad-loaded words for detents 1 to 6 [SRC-01 pad load].
const AOTEL: [u16; 6] = [0o07777, 0o10006, 0o10006, 0o10000, 0o07772, 0o07771];

/// The half field of view: R59 finds a star in the field within 30° of the axis.
pub const HALF_FIELD: f64 = std::f64::consts::PI / 6.0;

/// The detents' names, 1 to 6.
pub const DETENT_NAMES: [&str; 6] = [
    "left front",
    "front",
    "right front",
    "right rear",
    "rear",
    "left rear",
];

/// A single-precision ones' complement word as a signed count.
fn signed(word: u16) -> i32 {
    if word & 0o40000 == 0 {
        i32::from(word)
    } else {
        -i32::from(0o77777 - word)
    }
}

/// The azimuth and the elevation of `detent` (1 to 6), radians; `None` for another code.
pub fn detent(detent: u8) -> Option<(f64, f64)> {
    let i = usize::from(detent.checked_sub(1)?);
    Some((
        f64::from(signed(*AOTAZ.get(i)?)) * CDU,
        f64::from(signed(AOTEL[i])) * CDU,
    ))
}

/// OANB: the optic axis of the detent at `az`, `el` (radians), navigation-base axes.
pub fn optic_axis(az: f64, el: f64) -> Vector {
    [sin(el), cos(el) * sin(az), cos(el) * cos(az)]
}

/// The field's polar axes about the optic axis `oa`: R59's reference OA × X (polar angle 0) and
/// OA × (OA × X) (polar angle 90°).
fn polar_axes(oa: Vector) -> (Vector, Vector) {
    let a = unit(cross(oa, [1.0, 0.0, 0.0]));
    let b = unit(cross(oa, a));
    (a, b)
}

/// A turn in radians brought into [0, 2π).
fn wrap(angle: f64) -> f64 {
    angle.rem_euclid(std::f64::consts::TAU)
}

/// The angle between two unit vectors, radians.
fn angle(a: Vector, b: Vector) -> f64 {
    atan2(norm(cross(a, b)), dot(a, b))
}

/// Where a star stands in the field of the detent at `az`, `el`: its angle from the optic axis
/// and its polar angle from R59's reference, radians; `None` when beyond the field.
pub fn in_field(star: Vector, az: f64, el: f64) -> Option<(f64, f64)> {
    let oa = optic_axis(az, el);
    let sep = angle(oa, star);
    if sep > HALF_FIELD {
        return None;
    }
    let (a, b) = polar_axes(oa);
    let off = sub(star, scale(oa, dot(star, oa)));
    Some((sep, wrap(atan2(dot(off, b), dot(off, a)))))
}

/// R59: the cursor and the spiral (radians, 0 to 2π) that fall on `star` at the detent at `az`,
/// `el`; `None` when the star is beyond the field. A star within half a degree of the axis
/// reads zero on both, as R59 does.
pub fn reticle(star: Vector, az: f64, el: f64) -> Option<(f64, f64)> {
    let (sep, polar) = in_field(star, az, el)?;
    if sep < 0.5_f64.to_radians() {
        return Some((0.0, 0.0));
    }
    let cursor = wrap(polar + az + QUARTER);
    Some((cursor, wrap(cursor + 12.0 * sep)))
}

/// SURFSTAR: the star's direction (navigation base) read as `cursor` and `spiral` (radians) at
/// the detent at `az`, `el`. Both zero puts the star on the axis.
pub fn star(cursor: f64, spiral: f64, az: f64, el: f64) -> Vector {
    let oa = optic_axis(az, el);
    if cursor == 0.0 && spiral == 0.0 {
        return oa;
    }
    let sep = wrap(spiral - cursor) / 12.0;
    let (a, b) = polar_axes(oa);
    let polar = cursor - az - QUARTER;
    let toward = unit([
        a[0] * cos(polar) + b[0] * sin(polar),
        a[1] * cos(polar) + b[1] * sin(polar),
        a[2] * cos(polar) + b[2] * sin(polar),
    ]);
    unit([
        oa[0] * cos(sep) + toward[0] * sin(sep),
        oa[1] * cos(sep) + toward[1] * sin(sep),
        oa[2] * cos(sep) + toward[2] * sin(sep),
    ])
}

/// The polar angle (radians) of the spiral's line at an angle `sep` from the axis, the spiral's
/// counter at `spiral` and the detent at `az`: where the view draws it.
pub fn spiral_polar(spiral: f64, sep: f64, az: f64) -> f64 {
    wrap(spiral - az - QUARTER - 12.0 * sep)
}

/// A quarter turn: R59's cursor reads the normal to the star's plane.
const QUARTER: f64 = std::f64::consts::FRAC_PI_2;

#[cfg(test)]
mod tests {
    use super::*;

    fn deg(r: f64) -> f64 {
        r.to_degrees()
    }

    #[test]
    fn the_detents_are_luminary_s_pad_load() {
        let expect = [-60.06, -0.14, 59.74, 119.96, 179.92, -120.13];
        for (code, az) in (1..=6).zip(expect) {
            let (a, e) = detent(code).unwrap();
            assert!((deg(a) - az).abs() < 0.01, "{code}: {}", deg(a));
            assert!((deg(e) - 45.0).abs() < 0.1, "{code}: {}", deg(e));
        }
        assert_eq!(detent(0), None);
        assert_eq!(detent(7), None);
    }

    #[test]
    fn the_front_detent_looks_forward_and_up() {
        let (az, el) = detent(2).unwrap();
        let oa = optic_axis(az, el);
        assert!((oa[0] - oa[2]).abs() < 0.01 && oa[1].abs() < 0.01, "{oa:?}");
    }

    #[test]
    fn surfstar_inverts_r59_across_the_field() {
        for code in 1..=6 {
            let (az, el) = detent(code).unwrap();
            let oa = optic_axis(az, el);
            let (a, b) = polar_axes(oa);
            for (sep, polar) in [
                (5.0_f64, 10.0_f64),
                (12.0, 135.0),
                (29.0, 250.0),
                (1.0, 359.0),
            ] {
                let (s, p) = (sep.to_radians(), polar.to_radians());
                let target = unit([
                    oa[0] * cos(s) + (a[0] * cos(p) + b[0] * sin(p)) * sin(s),
                    oa[1] * cos(s) + (a[1] * cos(p) + b[1] * sin(p)) * sin(s),
                    oa[2] * cos(s) + (a[2] * cos(p) + b[2] * sin(p)) * sin(s),
                ]);
                let (c, sp) = reticle(target, az, el).unwrap();
                let back = star(c, sp, az, el);
                assert!(deg(angle(back, target)) < 0.001, "{code} {sep} {polar}");
                let (found, polar_found) = in_field(target, az, el).unwrap();
                assert!((deg(found) - sep).abs() < 1e-6);
                assert!((deg(polar_found) - polar).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn a_star_beyond_thirty_degrees_is_out_of_the_field() {
        let (az, el) = detent(2).unwrap();
        // Straight up: 45° from the front detent's axis.
        assert_eq!(reticle([1.0, 0.0, 0.0], az, el), None);
        let (az, el) = detent(5).unwrap();
        assert!(reticle(optic_axis(az, el), az, el).is_some());
    }

    #[test]
    fn a_hundredth_of_a_degree_on_the_spiral_moves_the_star_less_than_a_thousandth() {
        let (az, el) = detent(3).unwrap();
        let oa = optic_axis(az, el);
        let a = star(1.0, 3.0, az, el);
        let b = star(1.0, 3.0 + 0.01_f64.to_radians(), az, el);
        assert!(deg(angle(a, b)) < 0.001);
        assert!(deg(angle(a, oa)) < 30.0);
    }
}
