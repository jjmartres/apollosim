//! Apollo Guidance Computer for apollosim.
//!
//! This crate will define the `Agc` trait — the only interface between the
//! rest of the simulator and the computer (APS-31) — and its two
//! implementations: a simplified Lunar Guidance Computer (APS-30) and a
//! cycle-level emulator running Luminary099 (APS-80). It never depends on the
//! terminal front-end or on the simulation crate.
//!
//! Today it holds the DSKY display model ([`dsky`]); the `Agc` trait comes with APS-31.

pub mod dsky;

/// Name of this crate, as published in the workspace.
pub const CRATE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod tests {
    #[test]
    fn crate_name_is_published() {
        assert_eq!(super::CRATE, "apollosim-agc");
    }
}
