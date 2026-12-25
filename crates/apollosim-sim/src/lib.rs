//! Flight dynamics, environment and scenarios of apollosim.
//!
//! This crate holds the deterministic physical model of the spacecraft
//! (fixed time step, seedable randomness) and the lunar environment; the
//! mission scenarios will join it. It performs no I/O and never depends on the terminal
//! front-end: `scripts/check-layering.sh` enforces it in CI.
//!
//! - [`time`]: the fixed-step clock and the control (pause, time acceleration) that the
//!   application loop feeds with real elapsed time;
//! - [`state`]: the vehicle state, in SI units;
//! - [`dynamics`]: force models and the fixed-step fourth-order Runge–Kutta integrator;
//! - [`dps`]: the descent engine, its propellant and its gimbal, as a force model;
//! - [`rcs`]: the sixteen reaction control jets and their two propellant systems, as a force model;
//! - [`attitude`]: the rigid-body rotation, its inertia following the vehicle mass;
//! - [`moon`]: the frame and the Moon's central gravity, added to any force model;
//! - [`sky`]: the Sun, the Earth and the stars at the landing site, from the flown ephemeris;
//! - [`shape`]: the LM's outer shape, for its shadow;
//! - [`terrain`]: the seeded crater and boulder fields around the landing site;
//! - [`touchdown`]: the landing gear, the LUNAR CONTACT light and the landing's outcome;
//! - [`radar`]: the landing radar, its antenna and its readings;
//! - [`imu`]: the inertial measurement unit, its gimbal angles and accelerometer pulses;
//! - [`rng`]: the seedable random generator;
//! - [`simulation`]: the mission elapsed time, the state, the generator and the model, advanced
//!   together, and the guidance computer stepped by the same clock;
//! - [`math`]: vectors and quaternions built from exactly rounded operations only, so a run is
//!   bit-identical on every platform.

pub mod aot;
pub mod aps;
pub mod atmosphere;
pub mod attitude;
pub mod capcom;
pub mod cruise;
pub mod csm;
pub mod debrief;
pub mod doi;
pub mod dps;
pub mod dynamics;
pub mod earth;
pub mod entry;
pub mod ephemeris;
pub mod events;
pub mod fast;
pub mod hints;
pub mod imu;
pub mod insertion;
pub mod math;
pub mod mission;
pub mod moon;
pub mod optics;
pub mod radar;
pub mod rcs;
pub mod rendezvous;
pub mod rng;
pub mod rr;
pub mod saturn;
pub mod scenario;
pub mod shape;
pub mod simulation;
pub mod sky;
pub mod stars;
pub mod state;
pub mod surface;
pub mod terrain;
pub mod time;
pub mod touchdown;
pub mod undocking;

/// Name of this crate, as published in the workspace.
pub const CRATE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod tests {
    #[test]
    fn crate_name_is_published() {
        assert_eq!(super::CRATE, "apollosim-sim");
    }
}
