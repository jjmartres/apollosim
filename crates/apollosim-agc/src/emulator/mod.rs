//! A cycle-level emulator of the Block II Apollo Guidance Computer, to run the Luminary099 rope
//! (epic APS-80).
//!
//! - [`word`]: 15-bit words, the 16-bit accumulator and ones'-complement arithmetic.
//! - [`cpu`]: registers, memory banks, channels, the instruction set and its timing (APS-82);
//!   the timers, counters stealing cycles, and the hardware alarms that restart it (APS-83).
//! - [`computer`]: the CPU behind the [`crate::Agc`] interface, wired to the DSKY (APS-84).
//! - [`spacecraft`]: the LM's sensors and effectors on the counters and channels (APS-86).
//! - [`luminary`]: Luminary099 loaded for the Apollo 11 descent (APS-87).
//! - [`debug`]: where the computer is in fixed memory, breakpoints and single steps (APS-88).
//!
//! The rope itself comes from `apollosim-rope` (ADR 0002); the CPU takes it as banks of words.

pub mod comanche;
pub mod computer;
pub mod cpu;
pub mod debug;
pub mod luminary;
pub mod spacecraft;
pub mod word;

pub use computer::Computer;
pub use cpu::{Alarm, Cpu, Fixed, Interrupt, NEWJOB, Sequence};
pub use debug::Location;
pub use luminary::{Descent, Luminary, Orbit, Surface};
pub use spacecraft::Spacecraft;

/// One memory cycle (MCT): 12 pulses of the 1.024 MHz clock, 11.71875 µs.
pub const MCT_NANOS: u64 = 11_719;

#[cfg(test)]
mod tests;
