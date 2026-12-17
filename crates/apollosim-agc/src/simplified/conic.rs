//! Two-body conics for the rendezvous programs (APS-103): Kepler's problem, Lambert's problem,
//! the apsides of an orbit and the elevation angle of a line of sight.
//!
//! Luminary099 solved both problems with its conic subroutines (KEPLER, LAMBERT) in universal
//! variables [SRC-01 `CONIC_SUBROUTINES.agc`]; this module does the same, in SI units, with only
//! the exactly rounded operations and [`crate::trig`] so that runs are bit-identical everywhere.

use std::f64::consts::PI;

use super::navigation::MU_MOON;
use crate::trig::{atan2, cos, sin};

/// A position or velocity, m or m/s.
pub type Vector = [f64; 3];

/// a + b.
pub fn add(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// a − b.
pub fn sub(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// k a.
pub fn scale(a: Vector, k: f64) -> Vector {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// a · b.
pub fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// a × b.
pub fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// |a|.
pub fn norm(a: Vector) -> f64 {
    dot(a, a).sqrt()
}

/// `a` scaled to unit length (zero stays zero).
pub fn unit(a: Vector) -> Vector {
    let n = norm(a);
    if n == 0.0 { a } else { scale(a, 1.0 / n) }
}

/// eˣ from exactly rounded operations: x = k ln 2 + r with |r| ≤ ln 2 / 2, then a Taylor series.
fn exp(x: f64) -> f64 {
    const LN2: f64 = std::f64::consts::LN_2;
    let k = (x / LN2).round();
    let r = x - k * LN2;
    let (mut term, mut sum) = (1.0, 1.0);
    for n in 1..=20 {
        term *= r / f64::from(n);
        sum += term;
    }
    // k stays small for the orbits flown here; powi is exact for powers of two.
    sum * 2f64.powi(k as i32)
}

/// The Stumpff functions C(z) and S(z).
fn stumpff(z: f64) -> (f64, f64) {
    if z.abs() < 1e-6 {
        (
            0.5 - z / 24.0 + z * z / 720.0,
            1.0 / 6.0 - z / 120.0 + z * z / 5040.0,
        )
    } else if z > 0.0 {
        let s = z.sqrt();
        ((1.0 - cos(s)) / z, (s - sin(s)) / (s * s * s))
    } else {
        let s = (-z).sqrt();
        let (e, f) = (exp(s), exp(-s));
        let (cosh, sinh) = ((e + f) / 2.0, (e - f) / 2.0);
        ((cosh - 1.0) / -z, (sinh - s) / (s * s * s))
    }
}

/// A state on an orbit: position (m) and velocity (m/s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conic {
    /// Position, m.
    pub position: Vector,
    /// Velocity, m/s.
    pub velocity: Vector,
}

/// Kepler's problem: the state `dt` seconds after `state` on its two-body orbit about the Moon
/// (universal variables, Newton's method).
pub fn kepler(state: Conic, dt: f64) -> Conic {
    kepler_about(state, dt, MU_MOON)
}

/// Kepler's problem about a body of gravitational parameter `mu` (m³/s²): the Earth for the
/// command module's cruise (APS-104).
pub fn kepler_about(state: Conic, dt: f64, mu: f64) -> Conic {
    if dt == 0.0 {
        return state;
    }
    let mu_root = mu.sqrt();
    let (r0, v0) = (state.position, state.velocity);
    let r0n = norm(r0);
    let vr0 = dot(r0, v0) / r0n;
    let alpha = 2.0 / r0n - dot(v0, v0) / mu;
    let mut chi = mu_root * alpha.abs() * dt;
    for _ in 0..50 {
        let z = alpha * chi * chi;
        let (c, s) = stumpff(z);
        let f = r0n * vr0 / mu_root * chi * chi * c
            + (1.0 - alpha * r0n) * chi * chi * chi * s
            + r0n * chi
            - mu_root * dt;
        let df =
            r0n * vr0 / mu_root * chi * (1.0 - z * s) + (1.0 - alpha * r0n) * chi * chi * c + r0n;
        let step = f / df;
        chi -= step;
        if step.abs() < 1e-9 {
            break;
        }
    }
    let z = alpha * chi * chi;
    let (c, s) = stumpff(z);
    let f = 1.0 - chi * chi / r0n * c;
    let g = dt - chi * chi * chi / mu_root * s;
    let r = add(scale(r0, f), scale(v0, g));
    let rn = norm(r);
    let fdot = mu_root / (rn * r0n) * (alpha * chi * chi * chi * s - chi);
    let gdot = 1.0 - chi * chi / rn * c;
    Conic {
        position: r,
        velocity: add(scale(r0, fdot), scale(v0, gdot)),
    }
}

/// Lambert's problem: the velocities at `r1` and at `r2` of the conic that goes from `r1` to `r2`
/// in `dt` seconds, the short or long way as the motion about `normal` (the orbit's angular
/// momentum direction) requires; less than one revolution. `None` if no such conic is found.
pub fn lambert(r1: Vector, r2: Vector, dt: f64, normal: Vector) -> Option<(Vector, Vector)> {
    let (r1n, r2n) = (norm(r1), norm(r2));
    let cos_theta = (dot(r1, r2) / (r1n * r2n)).clamp(-1.0, 1.0);
    let sin_abs = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
    let mut theta = atan2(sin_abs, cos_theta);
    if dot(cross(r1, r2), normal) < 0.0 {
        theta = 2.0 * PI - theta;
    }
    let a = sin(theta) * (r1n * r2n / (1.0 - cos(theta))).sqrt();
    if !a.is_finite() || a == 0.0 {
        return None;
    }
    let y = |z: f64| {
        let (c, s) = stumpff(z);
        r1n + r2n + a * (z * s - 1.0) / c.sqrt()
    };
    let time = |z: f64| {
        let (c, s) = stumpff(z);
        let yz = y(z);
        ((yz / c).powf(1.5) * s + a * yz.sqrt()) / MU_MOON.sqrt()
    };
    let mut hi = 4.0 * PI * PI - 1e-6;
    let mut lo = -4.0 * PI * PI;
    // y must be positive: raise the lower bound to where it is.
    while y(lo) < 0.0 {
        lo = (lo + hi) / 2.0;
        if hi - lo < 1e-9 {
            return None;
        }
    }
    if time(lo) > dt || time(hi) < dt {
        return None;
    }
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        if time(mid) < dt {
            lo = mid;
        } else {
            hi = mid;
        }
        if hi - lo < 1e-12 {
            break;
        }
    }
    let yz = y((lo + hi) / 2.0);
    let f = 1.0 - yz / r1n;
    let g = a * (yz / MU_MOON).sqrt();
    let gdot = 1.0 - yz / r2n;
    let v1 = scale(sub(r2, scale(r1, f)), 1.0 / g);
    let v2 = scale(sub(scale(r2, gdot), r1), 1.0 / g);
    Some((v1, v2))
}

/// The orbit's apocentre and pericentre radii, m (apocentre infinite on an escape).
pub fn apsides(state: Conic) -> (f64, f64) {
    apsides_about(state, MU_MOON)
}

/// The apocentre and pericentre radii about a body of gravitational parameter `mu`, m.
pub fn apsides_about(state: Conic, mu: f64) -> (f64, f64) {
    let r = norm(state.position);
    let a = 1.0 / (2.0 / r - dot(state.velocity, state.velocity) / mu);
    let h = norm(cross(state.position, state.velocity));
    if a <= 0.0 {
        let e = (1.0 - h * h / (mu * a)).max(0.0).sqrt();
        return (f64::INFINITY, h * h / mu / (1.0 + e));
    }
    let e = (1.0 - h * h / (mu * a)).max(0.0).sqrt();
    (a * (1.0 + e), a * (1.0 - e))
}

/// The semi-major axis, m.
pub fn semi_major_axis(state: Conic) -> f64 {
    1.0 / (2.0 / norm(state.position) - dot(state.velocity, state.velocity) / MU_MOON)
}

/// The orbital period, s.
pub fn period(state: Conic) -> f64 {
    let a = semi_major_axis(state);
    2.0 * PI * (a * a * a / MU_MOON).sqrt()
}

/// The local vertical frame of `state`: up (radial), forward (horizontal, along the motion) and
/// the orbit normal (angular momentum).
pub fn local_vertical(state: Conic) -> (Vector, Vector, Vector) {
    let up = unit(state.position);
    let normal = unit(cross(state.position, state.velocity));
    let forward = cross(normal, up);
    (up, forward, normal)
}

/// The elevation angle of the line of sight from `from` to `to` above `from`'s local horizontal,
/// measured toward the direction of motion, rad (0 to π).
pub fn elevation(from: Conic, to: Vector) -> f64 {
    let (up, forward, _) = local_vertical(from);
    let los = sub(to, from.position);
    atan2(dot(los, up), dot(los, forward))
}

/// The central angle swept from `a` to `b` about `normal`, rad, in [0, 2π).
pub fn central_angle(a: Vector, b: Vector, normal: Vector) -> f64 {
    let c = dot(unit(a), unit(b)).clamp(-1.0, 1.0);
    let s = dot(cross(unit(a), unit(b)), unit(normal));
    let angle = atan2(s, c);
    if angle < 0.0 { angle + 2.0 * PI } else { angle }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 1_738_000.0;

    fn circular(radius: f64) -> Conic {
        Conic {
            position: [radius, 0.0, 0.0],
            velocity: [0.0, 0.0, (MU_MOON / radius).sqrt()],
        }
    }

    fn close(a: Vector, b: Vector, tolerance: f64) -> bool {
        norm(sub(a, b)) < tolerance
    }

    #[test]
    fn exp_matches_the_library_closely() {
        for x in [-3.0, -0.5, 0.0, 0.7, 2.5] {
            assert!((exp(x) / x.exp() - 1.0).abs() < 1e-14, "{x}");
        }
    }

    #[test]
    fn a_circular_orbit_comes_back_after_a_period() {
        let start = circular(R + 110_000.0);
        let t = period(start);
        let quarter = kepler(start, t / 4.0);
        assert!(close(quarter.position, [0.0, 0.0, R + 110_000.0], 1e-3));
        let back = kepler(start, t);
        assert!(close(back.position, start.position, 1e-3));
        assert!(close(back.velocity, start.velocity, 1e-6));
        assert_eq!(kepler(start, 0.0), start);
    }

    #[test]
    fn kepler_runs_backward_and_on_ellipses() {
        let start = Conic {
            position: [R + 20_000.0, 0.0, 0.0],
            velocity: [10.0, 0.0, 1_700.0],
        };
        let later = kepler(start, 2_345.0);
        let back = kepler(later, -2_345.0);
        assert!(close(back.position, start.position, 1e-3));
        // Energy and angular momentum are kept.
        let energy = |c: Conic| dot(c.velocity, c.velocity) / 2.0 - MU_MOON / norm(c.position);
        assert!((energy(later) - energy(start)).abs() < 1e-6);
        assert!(
            (norm(cross(later.position, later.velocity))
                - norm(cross(start.position, start.velocity)))
            .abs()
                < 1e-3
        );
    }

    #[test]
    fn kepler_handles_an_escape() {
        let start = Conic {
            position: [R, 0.0, 0.0],
            velocity: [0.0, 0.0, 3_000.0],
        };
        let later = kepler(start, 600.0);
        let energy = |c: Conic| dot(c.velocity, c.velocity) / 2.0 - MU_MOON / norm(c.position);
        assert!((energy(later) - energy(start)).abs() < 1e-5);
        assert_eq!(apsides(start).0, f64::INFINITY);
    }

    #[test]
    fn lambert_recovers_a_kepler_arc() {
        let start = Conic {
            position: [R + 20_000.0, 0.0, 0.0],
            velocity: [5.0, 0.0, 1_690.0],
        };
        for dt in [600.0, 2_600.0, 4_500.0] {
            let end = kepler(start, dt);
            let (v1, v2) = lambert(start.position, end.position, dt, [0.0, -1.0, 0.0]).unwrap();
            assert!(close(v1, start.velocity, 1e-4), "{dt}: {v1:?}");
            assert!(close(v2, end.velocity, 1e-4), "{dt}");
        }
    }

    #[test]
    fn lambert_refuses_the_impossible() {
        let r1 = [R + 20_000.0, 0.0, 0.0];
        // The same point: no plane.
        assert_eq!(lambert(r1, r1, 100.0, [0.0, -1.0, 0.0]), None);
        // Halfway round in one second.
        let r2 = [0.0, 0.0, R + 20_000.0];
        assert_eq!(lambert(r1, r2, 1.0, [0.0, -1.0, 0.0]), None);
    }

    #[test]
    fn apsides_period_and_frames() {
        let c = circular(R + 110_000.0);
        let (apo, peri) = apsides(c);
        assert!((apo - (R + 110_000.0)).abs() < 1.0 && (peri - apo).abs() < 1.0);
        assert!((period(c) - 2.0 * PI * ((R + 110_000.0).powi(3) / MU_MOON).sqrt()).abs() < 1e-6);
        let (up, forward, normal) = local_vertical(c);
        assert!(close(up, [1.0, 0.0, 0.0], 1e-12));
        assert!(close(forward, [0.0, 0.0, 1.0], 1e-12));
        assert!(close(normal, [0.0, -1.0, 0.0], 1e-12));
    }

    #[test]
    fn elevation_and_central_angles() {
        let c = circular(R);
        let ahead_up = [R + 1_000.0, 0.0, 1_000.0];
        assert!((elevation(c, ahead_up) - PI / 4.0).abs() < 1e-12);
        let behind = [R, 0.0, -1_000.0];
        assert!((elevation(c, behind) - PI).abs() < 1e-12);
        let normal = [0.0, -1.0, 0.0];
        assert!((central_angle([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], normal) - PI / 2.0).abs() < 1e-12);
        assert!((central_angle([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], normal) - 1.5 * PI).abs() < 1e-12);
        assert_eq!(unit([0.0; 3]), [0.0; 3]);
    }
}
