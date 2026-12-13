//! Flight dynamics, environment and scenarios of apollosim.
//!
//! This crate holds the deterministic physical model of the spacecraft
//! (fixed time step, seedable randomness); the lunar environment and the
//! mission scenarios will join it. It performs no I/O and never depends on the terminal
//! front-end: `scripts/check-layering.sh` enforces it in CI.
//!
//! - [`time`]: the fixed-step clock and the control (pause, time acceleration) that the
//!   application loop feeds with real elapsed time;
//! - [`state`]: the vehicle state, in SI units;
//! - [`dynamics`]: force models and the fixed-step fourth-order Runge–Kutta integrator;
//! - [`dps`]: the descent engine, its propellant and its gimbal, as a force model;
//! - [`rng`]: the seedable random generator;
//! - [`simulation`]: the mission elapsed time, the state, the generator and the model, advanced
//!   together, and the guidance computer stepped by the same clock;
//! - [`math`]: vectors and quaternions built from exactly rounded operations only, so a run is
//!   bit-identical on every platform.

pub mod dps;
pub mod dynamics;
pub mod math;
pub mod rng;
pub mod simulation;
pub mod state;
pub mod time;

/// Name of this crate, as published in the workspace.
pub const CRATE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod tests {
    #[test]
    fn crate_name_is_published() {
        assert_eq!(super::CRATE, "apollosim-sim");
    }
}
