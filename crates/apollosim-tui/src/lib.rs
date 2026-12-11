//! Terminal front-end of apollosim.
//!
//! This crate renders the simulator with [ratatui]: layout, widgets, the
//! Catppuccin [`theme`] and input mapping. It sits at the top of the layering
//! and may depend on the simulation and AGC crates, never the other way round.

pub mod color;
pub mod layout;
pub mod theme;
pub mod tone;
pub mod widgets;
