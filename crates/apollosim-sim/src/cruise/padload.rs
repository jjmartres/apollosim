//! The ground's pre-launch erasable load for Comanche055 (APS-104): the lunar and solar
//! ephemerides fitted to the simulation's own ([`crate::ephemeris`]).
//!
//! As in the flight program [SRC-02 `LUNAR_AND_SOLAR_EPHEMERIDES_SUBROUTINES.agc`], the Moon's
//! position is a ninth-degree polynomial in time over a range of about fifteen days centred on
//! TIMEMO, here interpolated at the ten Chebyshev nodes of ±7.4 days (u in ±0.95, `u = τ /
//! 2^26`, τ in centiseconds); the Sun's is its position and velocity at TIMEMO, turned at its
//! mean rate. TEPHEM counts from 1 July 1969, 0h UT, the epoch is otherwise free: only the
//! difference with TIMEMO enters the ephemerides.

use apollosim_agc::emulator::comanche::Ephemeris;

use crate::{earth::LAUNCH_JD, ephemeris, math::Vec3};

/// The Julian date of 1 July 1969, 0h UT.
const EPOCH_JD: f64 = 2_440_403.5;
/// The polynomial's centre, ground elapsed time: 40 h, mid-cruise.
pub const CENTRE: f64 = 40.0 * 3600.0;
/// Seconds per unit of `u`: 2^26 centiseconds.
const U: f64 = 67_108_864.0 / 100.0;

/// The ephemerides Comanche055 is loaded with.
pub fn ephemeris() -> Ephemeris {
    let tephem = (LAUNCH_JD - EPOCH_JD) * 86_400.0;
    let nodes: Vec<f64> = (0..10)
        .map(|j| 0.95 * apollosim_agc::trig::cos(f64::from(2 * j + 1) * 9.0))
        .collect();
    let moon: Vec<Vec3> = nodes
        .iter()
        .map(|&u| ephemeris::moon(CENTRE + u * U))
        .collect();
    let mut coefficients = [[0.0; 3]; 10];
    for axis in 0..3 {
        let values: Vec<f64> = moon.iter().map(|m| [m.x, m.y, m.z][axis]).collect();
        let solved = solve_vandermonde(&nodes, &values);
        for (k, c) in solved.into_iter().enumerate() {
            coefficients[k][axis] = c;
        }
    }
    let sun = ephemeris::sun(CENTRE);
    let dt = 60.0;
    let velocity = (ephemeris::sun(CENTRE + dt) - ephemeris::sun(CENTRE - dt)) * (0.5 / dt);
    Ephemeris {
        tephem,
        timemo: tephem + CENTRE,
        moon: coefficients,
        sun: [sun.x, sun.y, sun.z],
        sun_velocity: [velocity.x, velocity.y, velocity.z],
    }
}

/// The Moon's position from the polynomial at ground elapsed time `get`, s: what Comanche055
/// computes.
pub fn moon(e: &Ephemeris, get: f64) -> Vec3 {
    let u = (get + e.tephem - e.timemo) / U;
    let mut p = [0.0; 3];
    for c in e.moon.iter().rev() {
        for axis in 0..3 {
            p[axis] = p[axis] * u + c[axis];
        }
    }
    Vec3::new(p[0], p[1], p[2])
}

/// The coefficients `c` of the polynomial through (`x[i]`, `y[i]`): Gaussian elimination with
/// partial pivoting on the Vandermonde matrix.
fn solve_vandermonde(x: &[f64], y: &[f64]) -> Vec<f64> {
    let n = x.len();
    let mut a: Vec<Vec<f64>> = x
        .iter()
        .zip(y)
        .map(|(&xi, &yi)| {
            let mut row: Vec<f64> = (0..n).map(|k| xi.powi(k as i32)).collect();
            row.push(yi);
            row
        })
        .collect();
    for col in 0..n {
        let pivot = (col..n)
            .max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))
            .unwrap_or(col);
        a.swap(col, pivot);
        for row in col + 1..n {
            let f = a[row][col] / a[col][col];
            for k in col..=n {
                a[row][k] -= f * a[col][k];
            }
        }
    }
    let mut c = vec![0.0; n];
    for row in (0..n).rev() {
        let s: f64 = (row + 1..n).map(|k| a[row][k] * c[k]).sum();
        c[row] = (a[row][n] - s) / a[row][row];
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_polynomial_follows_the_moon_through_the_cruise() {
        let e = ephemeris();
        let mut worst: f64 = 0.0;
        for h in 0..=80 {
            let get = f64::from(h) * 3600.0;
            worst = worst.max((moon(&e, get) - ephemeris::moon(get)).norm());
        }
        assert!(worst < 20_000.0, "{worst} m");
        // Every coefficient fits Comanche's scaling, metres B-31.
        for c in e.moon.iter().flatten() {
            assert!(c.abs() < 2f64.powi(31), "{c}");
        }
        assert!((e.timemo - e.tephem - CENTRE).abs() < 1e-6);
        // Launch 15 d 13 h 32 min after 1 July 1969.
        assert!((e.tephem - (15.0 * 86_400.0 + 13.533_3 * 3_600.0)).abs() < 10.0);
    }
}
