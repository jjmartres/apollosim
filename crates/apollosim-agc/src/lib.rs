//! Apollo Guidance Computer for apollosim.
//!
//! This crate will define the `Agc` trait — the only interface between the
//! rest of the simulator and the computer (APS-31) — and its two
//! implementations: a simplified Lunar Guidance Computer (APS-30) and a
//! cycle-level emulator running Luminary099 (APS-80). It never depends on the
//! terminal front-end or on the simulation crate.
//!
//! - [`Agc`]: the interface. Every computer implements it, and the rest of the simulator holds a
//!   computer only through it.
//! - [`dsky`]: the DSKY display and keys.
//! - [`emulator`]: the cycle-level AGC that runs the Luminary099 rope (in progress, APS-80).
//! - [`io`]: sensor data in, commands out, one step at a time.
//! - [`mock`]: a stand-in computer for tests.
//! - [`reference`]: the verbs, nouns and programs a computer understands, for the cheat sheet.
//! - [`simplified`]: the simplified Lunar Guidance Computer.
//! - [`trig`]: arctangents with the same bits on every platform, shared with the simulation.
//!
//! The design is recorded in `docs/adr/0001-agc-trait.md`.

pub mod dsky;
pub mod emulator;
pub mod io;
pub mod mock;
pub mod reference;
pub mod simplified;
pub mod trig;

use std::time::Duration;

/// A guidance computer, as the rest of the simulator sees it.
///
/// The trait is object-safe, so a computer can be chosen at run time (`Box<dyn Agc>`).
pub trait Agc {
    /// A DSKY key press, delivered at once and in press order, even while the clock is paused:
    /// a channel-15 keycode (KEYRUPT1), or PRO (channel 32 bit 14).
    fn key(&mut self, input: dsky::Input);

    /// What the DSKY shows now.
    fn display(&self) -> &dsky::Display;

    /// Advances the computer by `dt` of mission time with the sensor data valid over that step,
    /// and returns the commands for the next step.
    ///
    /// The caller steps at a fixed `dt` (20 ms in the application) and never merges steps: a
    /// stall is caught up with several calls. Accelerometer pulses and switch clicks in `sensors`
    /// are those of this step only.
    fn step(&mut self, dt: Duration, sensors: &io::Sensors) -> io::Commands;

    /// The verbs, nouns and programs this computer understands: the tables it works from, so a
    /// cheat sheet drawn from them cannot drift. None by default.
    fn reference(&self) -> reference::Reference {
        reference::Reference::EMPTY
    }
}

/// Name of this crate, as published in the workspace.
pub const CRATE: &str = env!("CARGO_PKG_NAME");

#[cfg(test)]
mod tests {
    use super::*;
    use dsky::{Display, Input, Pair};
    use io::{Commands, Engine, Sensors};
    use std::time::Duration;

    /// Another implementation: shows how many keys it got in R1 and turns the engine on once
    /// stepped.
    #[derive(Default)]
    struct Echo {
        display: Display,
        keys: i32,
    }

    impl Agc for Echo {
        fn key(&mut self, _input: Input) {
            self.keys += 1;
            self.display.r[0] = dsky::Register::from_value(self.keys).unwrap();
        }
        fn display(&self) -> &Display {
            &self.display
        }
        fn step(&mut self, _dt: Duration, _sensors: &Sensors) -> Commands {
            Commands {
                engine: Engine::On,
                ..Commands::default()
            }
        }
    }

    /// Keys V16 and steps once, through the interface only.
    fn drive(agc: &mut dyn Agc) -> Commands {
        for code in [0o21, 0o01, 0o06] {
            agc.key(Input::Keycode(code));
        }
        agc.step(Duration::from_millis(20), &Sensors::default())
    }

    #[test]
    fn any_implementation_is_driven_through_the_interface() {
        let mut echo = Echo::default();
        assert_eq!(drive(&mut echo).engine, Engine::On);
        assert_eq!(echo.display().r[0].text(), "+00003");

        let mut mock = mock::MockAgc::default();
        mock.display.verb = Pair::number(16).unwrap();
        assert_eq!(drive(&mut mock), Commands::default());
        assert_eq!(mock.keys.len(), 3);
        assert_eq!(mock.steps.len(), 1);

        // Chosen at run time.
        let mut computers: Vec<Box<dyn Agc>> = vec![Box::new(Echo::default()), Box::new(mock)];
        for agc in &mut computers {
            drive(agc.as_mut());
        }
        assert_eq!(computers[0].display().r[0].text(), "+00003");
        assert_eq!(computers[1].display().verb, Pair::number(16).unwrap());
    }

    #[test]
    fn crate_name_is_published() {
        assert_eq!(super::CRATE, "apollosim-agc");
    }
}
