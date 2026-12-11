//! Flight dynamics, environment and scenarios of apollosim.
//!
//! This crate will hold the deterministic physical model of the spacecraft
//! (fixed time step, seedable randomness), the lunar environment and the
//! mission scenarios. It performs no I/O and never depends on the terminal
//! front-end: `scripts/check-layering.sh` enforces it in CI.
//!
//! Today it holds simulated [`time`]: the fixed-step clock and the control (pause, time
//! acceleration) that the application loop feeds with real elapsed time. The flight dynamics come
//! with the LM flight dynamics epic (APS-40).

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
