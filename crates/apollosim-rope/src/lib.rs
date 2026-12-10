//! AGC core rope for apollosim.
//!
//! This crate will assemble or load the core rope memory of the Apollo
//! Guidance Computer (Luminary099, Comanche055) for the emulator (APS-81). It
//! sits at the bottom of the layering and depends on no other apollosim
//! crate.
//!
//! It is a placeholder until APS-81.

/// Name of this crate, as published in the workspace.
pub const CRATE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod tests {
    #[test]
    fn crate_name_is_published() {
        assert_eq!(super::CRATE, "apollosim-rope");
    }
}
