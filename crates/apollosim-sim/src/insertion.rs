//! Orbit insertion: where the ascent engine left the LM, and the orbit it is in (APS-102).
//!
//! At cutoff the altitude, radial and horizontal velocity are read against the landing site's
//! radius, as the mission report's insertion table does [SRC-08 table 5-V]; the orbit follows from
//! the two-body energy and angular momentum: semi-major axis a = −μ/2ε, eccentricity from
//! p = h²/μ, apolune a(1 + e) and perilune a(1 − e), as heights above the site's radius.

use crate::{math::Vec3, moon::LANDING_SITE_RADIUS, moon::MU, state::State};

const FT: f64 = 0.3048;
const NMI: f64 = 1_852.0;

/// The perilune height under which the LM is not in an orbit, n.mi.: below the site's radius it
/// would meet the surface.
pub const LOWEST_PERILUNE: f64 = 0.0;

/// The insertion: the LM at ascent engine cutoff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insertion {
    /// Ground elapsed time at cutoff, s.
    pub get: f64,
    /// Altitude above the site, ft.
    pub altitude: f64,
    /// Radial velocity, ft/s.
    pub radial: f64,
    /// Horizontal velocity, ft/s.
    pub horizontal: f64,
    /// Apolune height above the site's radius, n.mi.; infinite on an escape path.
    pub apolune: f64,
    /// Perilune height above the site's radius, n.mi.
    pub perilune: f64,
    /// The ascent propellant left, per cent of the load.
    pub propellant: f64,
}

impl Insertion {
    /// The insertion of the LM in `state` at `get` s, with `loaded` kg of ascent propellant
    /// loaded.
    pub fn new(get: f64, state: &State, loaded: f64) -> Self {
        let (r, v) = (state.position, state.velocity);
        let radius = r.norm();
        let up = r * (1.0 / radius);
        let radial = v.dot(up);
        let horizontal = (v - up * radial).norm();
        let (apolune, perilune) = apsides(r, v);
        Insertion {
            get,
            altitude: (radius - LANDING_SITE_RADIUS) / FT,
            radial: radial / FT,
            horizontal: horizontal / FT,
            apolune: (apolune - LANDING_SITE_RADIUS) / NMI,
            perilune: (perilune - LANDING_SITE_RADIUS) / NMI,
            propellant: if loaded > 0.0 {
                state.masses.ascent / loaded * 100.0
            } else {
                0.0
            },
        }
    }

    /// Whether the LM is in a lunar orbit: closed, the perilune above the surface.
    pub fn orbit(&self) -> bool {
        self.apolune.is_finite() && self.perilune > LOWEST_PERILUNE
    }
}

/// Apolune and perilune radii of the two-body path through `r`, `v`, m; the apolune infinite
/// when it is open.
fn apsides(r: Vec3, v: Vec3) -> (f64, f64) {
    let energy = v.dot(v) / 2.0 - MU / r.norm();
    let h = r.cross(v).norm();
    let p = h * h / MU;
    if energy >= 0.0 {
        return (f64::INFINITY, p / 2.0);
    }
    let a = -MU / (2.0 * energy);
    let e = (1.0 - p / a).max(0.0).sqrt();
    (a * (1.0 + e), a * (1.0 - e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(altitude_ft: f64, radial_fps: f64, horizontal_fps: f64) -> State {
        State {
            position: Vec3::new(LANDING_SITE_RADIUS + altitude_ft * FT, 0.0, 0.0),
            velocity: Vec3::new(radial_fps * FT, 0.0, horizontal_fps * FT),
            ..State::default()
        }
    }

    #[test]
    fn apollo_11_s_insertion_is_an_orbit_of_about_47_by_9() {
        let i = Insertion::new(0.0, &at(60_300.0, 32.0, 5_537.0), 1.0);
        assert!((i.altitude - 60_300.0).abs() < 1e-6);
        assert!((i.radial - 32.0).abs() < 1e-9 && (i.horizontal - 5_537.0).abs() < 1e-9);
        // The mission report's 47.3 by 9.5 n.mi. is heights above a mean radius; above the site's
        // the same path is within a few miles.
        assert!((i.apolune - 47.3).abs() < 4.0, "{}", i.apolune);
        assert!((i.perilune - 9.5).abs() < 3.0, "{}", i.perilune);
        assert!(i.orbit());
    }

    #[test]
    fn too_slow_is_no_orbit_and_too_fast_escapes() {
        assert!(!Insertion::new(0.0, &at(30_000.0, 0.0, 4_000.0), 1.0).orbit());
        let escape = Insertion::new(0.0, &at(60_000.0, 0.0, 9_000.0), 1.0);
        assert!(escape.apolune.is_infinite() && !escape.orbit());
    }
}
