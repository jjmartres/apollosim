//! The LM's outer shape, for its shadow on the ground (APS-55).
//!
//! In body axes from the descent engine's gimbal pivot, as [`crate::touchdown`] places the
//! footpads: an octagonal descent stage, the ascent stage as a block above it, four legs and four
//! footpads. The overall dimensions come from the Grumman structures study guide's figure 1 [SRC-29]:
//! 22 ft 11 in from the footpads to the top, 14 ft 1 in wide with the tankage; the footpads sit on
//! the tread radius and are 37 in across [SRC-28].
//!
//! Simplifications: the split between the stages, the ascent stage's depth and where the legs meet
//! the descent stage are placeholders within those dimensions; antennas, the ladder and the probes
//! are left out.

use std::f64::consts::FRAC_1_SQRT_2;

use crate::{
    math::Vec3,
    touchdown::{FOOTPAD_DEPTH, Leg, TREAD_RADIUS},
};

const FT: f64 = 0.3048;
const INCH: f64 = 0.0254;

/// From the bottom of the footpads to the top of the ascent stage: 22 ft 11 in [SRC-29 fig. 1].
pub const HEIGHT: f64 = 22.0 * FT + 11.0 * INCH;
/// Across the vehicle with its tankage: 14 ft 1 in [SRC-29 fig. 1].
pub const WIDTH: f64 = 14.0 * FT + 1.0 * INCH;
/// A footpad's radius: 37 in across [SRC-28].
pub const FOOTPAD_RADIUS: f64 = 37.0 / 2.0 * INCH;

/// The top of the ascent stage, body X.
const TOP: f64 = HEIGHT - FOOTPAD_DEPTH;
/// The descent stage's bottom and top, body X (placeholders).
const DESCENT: (f64, f64) = (-0.3, 1.4);
/// The descent stage octagon's apothem (placeholder: the full width).
const APOTHEM: f64 = WIDTH / 2.0;
/// The ascent block's half-depth along body Z (placeholder).
const ASCENT_HALF_DEPTH: f64 = 1.5;
/// Where a leg meets the descent stage, body X (placeholder).
const LEG_ROOT: f64 = 1.0;
/// A leg's radius (placeholder).
const LEG_RADIUS: f64 = 0.1;
/// A sphere holding the whole shape.
const BOUND: (Vec3, f64) = (Vec3::new(1.5, 0.0, 0.0), 6.2);

/// Whether the ray from `origin` along the unit vector `direction`, body axes from the gimbal
/// pivot, meets the LM.
pub fn occludes(origin: Vec3, direction: Vec3) -> bool {
    let (centre, radius) = BOUND;
    if !near(origin, direction, centre, radius) {
        return false;
    }
    let x = Vec3::new(1.0, 0.0, 0.0);
    let y = Vec3::new(0.0, 1.0, 0.0);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let d1 = Vec3::new(0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2);
    let d2 = Vec3::new(0.0, FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
    let a = APOTHEM;
    let descent = [
        (x, DESCENT.0, DESCENT.1),
        (y, -a, a),
        (z, -a, a),
        (d1, -a, a),
        (d2, -a, a),
    ];
    let ascent = [
        (x, DESCENT.1, TOP),
        (y, -WIDTH / 2.0, WIDTH / 2.0),
        (z, -ASCENT_HALF_DEPTH, ASCENT_HALF_DEPTH),
    ];
    if slabs(origin, direction, &descent) || slabs(origin, direction, &ascent) {
        return true;
    }
    Leg::ALL.into_iter().any(|leg| {
        let pad = leg.footpad();
        let foot = pad + x * FOOTPAD_RADIUS;
        let outward = Vec3::new(0.0, pad.y, pad.z) * TREAD_RADIUS.recip();
        let root = x * LEG_ROOT + outward * APOTHEM;
        near(origin, direction, foot, FOOTPAD_RADIUS)
            || segment_distance(origin, direction, root, foot) <= LEG_RADIUS
    })
}

/// Whether the ray passes within `radius` of `centre`.
fn near(origin: Vec3, direction: Vec3, centre: Vec3, radius: f64) -> bool {
    let w = centre - origin;
    let along = w.dot(direction);
    let squared = if along < 0.0 {
        w.dot(w)
    } else {
        w.dot(w) - along * along
    };
    squared <= radius * radius
}

/// Whether the ray crosses the convex volume between the planes `n · p = lo` and `n · p = hi` of
/// every slab.
fn slabs(origin: Vec3, direction: Vec3, slabs: &[(Vec3, f64, f64)]) -> bool {
    let (mut enter, mut leave) = (0.0, f64::INFINITY);
    for &(n, lo, hi) in slabs {
        let o = n.dot(origin);
        let d = n.dot(direction);
        if d == 0.0 {
            if o < lo || o > hi {
                return false;
            }
            continue;
        }
        let (a, b) = ((lo - o) / d, (hi - o) / d);
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        enter = f64::max(enter, a);
        leave = f64::min(leave, b);
        if enter > leave {
            return false;
        }
    }
    true
}

/// The distance between the ray and the segment from `a` to `b`.
fn segment_distance(origin: Vec3, direction: Vec3, a: Vec3, b: Vec3) -> f64 {
    let v = b - a;
    let w = origin - a;
    let (bb, c) = (direction.dot(v), v.dot(v));
    let (dd, e) = (direction.dot(w), v.dot(w));
    let denom = c - bb * bb;
    let s = if denom > 0.0 {
        ((bb * e - c * dd) / denom).max(0.0)
    } else {
        0.0
    };
    let t = ((bb * s + e) / c).clamp(0.0, 1.0);
    let s = (bb * t - dd).max(0.0);
    (w + direction * s - v * t).norm()
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Vec3 = Vec3::new(1.0, 0.0, 0.0);

    #[test]
    fn the_dimensions_follow_the_structures_guide() {
        assert!((HEIGHT - 6.985).abs() < 1e-9);
        assert!((WIDTH - 4.2926).abs() < 1e-9);
        // The top stands 5 m above the gimbal pivot.
        assert!((TOP - 5.0).abs() < 0.05, "{TOP}");
    }

    #[test]
    fn rays_meet_the_stages_legs_and_footpads() {
        // Straight up through the middle, and through the ascent stage only.
        assert!(occludes(Vec3::new(-10.0, 0.0, 0.0), UP));
        assert!(occludes(
            Vec3::new(4.0, 0.0, -10.0),
            Vec3::new(0.0, 0.0, 1.0)
        ));
        // Up through a footpad.
        assert!(occludes(Vec3::new(-10.0, 0.0, TREAD_RADIUS), UP));
        // Across the forward leg, halfway down; a little beside it, nothing.
        let pad = Leg::Forward.footpad();
        let mid = (Vec3::new(LEG_ROOT, 0.0, APOTHEM) + pad + UP * FOOTPAD_RADIUS) * 0.5;
        let across = Vec3::new(0.0, -1.0, 0.0);
        assert!(occludes(mid + Vec3::new(0.0, 5.0, 0.0), across));
        assert!(!occludes(mid + Vec3::new(0.0, 5.0, 0.4), across));
        // Beside the vehicle, and away from it.
        assert!(!occludes(Vec3::new(-10.0, 0.0, 8.0), UP));
        assert!(!occludes(Vec3::new(-10.0, 0.0, 0.0), -UP));
        // The octagon's corner is cut: a ray up at the square's corner misses.
        let corner = APOTHEM * 0.95;
        assert!(!occludes(Vec3::new(-10.0, corner, corner), UP));
    }
}
