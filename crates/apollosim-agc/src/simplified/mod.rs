//! The simplified Lunar Guidance Computer: a Rust re-implementation of the descent-relevant
//! behaviour of Luminary099 (SRC-01), behind the [`Agc`](crate::Agc) trait.
//!
//! Today it runs the verb/noun processor ([`pinball`] subset, APS-33) in P00. The landing programs
//! come with APS-34 to APS-36, the executive and its alarms with APS-32.

mod nouns;
mod pinball;

use std::time::Duration;

use crate::Agc;
use crate::dsky::{Display, Input, Pair};
use crate::io::{Commands, Sensors};

/// The guidance quantities the descent nouns show, in SI units. They stay at zero until the
/// landing programs compute them (APS-34 to APS-36).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Guidance {
    /// Horizontal velocity, m/s (N60 R1, VHORIZ).
    pub horizontal_velocity: f64,
    /// Absolute value of the velocity, m/s (N63 R1, ABVEL).
    pub speed: f64,
    /// Altitude rate, m/s (N60, N63, N64 R2, HDOTDISP).
    pub altitude_rate: f64,
    /// Computed altitude, m (N60, N63, N64 R3, HCALC).
    pub altitude: f64,
    /// Time left for landing point redesignation, s (N64 R1 D1D2).
    pub lpd_time: f64,
    /// Landing point designator angle, degrees (N64 R1 D4D5).
    pub lpd_angle: f64,
    /// Slant range to the landing site, m (N68 R1, RANGEDSP).
    pub slant_range: f64,
    /// Time to go in the braking phase, s (N68 R2, TTFDISP).
    pub time_to_go: f64,
    /// Landing radar altitude minus computed altitude, m (N68 R3, DELTAH).
    pub delta_h: f64,
}

/// The simplified Lunar Guidance Computer.
#[derive(Clone, Debug)]
pub struct Lgc {
    /// The computer clock (TIME2), advanced by every step; V25 N36 loads it.
    pub clock: Duration,
    /// The alarm codes shown by N09 (FAILREG), octal words.
    pub alarms: [u16; 3],
    /// The quantities the descent nouns show.
    pub guidance: Guidance,
    /// The current program (major mode), shown in PROG.
    pub program: u8,
    /// Whether landing radar updates are permitted (V57 sets it, V36 clears it).
    pub lr_updates: bool,
    display: Display,
    pinball: pinball::Pinball,
}

impl Default for Lgc {
    fn default() -> Self {
        Self::new()
    }
}

impl Lgc {
    /// A computer idling in P00: PROG 00, the rest blank and dark, the clock at zero.
    pub fn new() -> Self {
        let mut display = Display::default();
        display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
        Lgc {
            clock: Duration::ZERO,
            alarms: [0; 3],
            guidance: Guidance::default(),
            program: 0,
            lr_updates: false,
            display,
            pinball: pinball::Pinball::default(),
        }
    }
}

impl Agc for Lgc {
    fn key(&mut self, input: Input) {
        self.press(input);
    }

    fn display(&self) -> &Display {
        &self.display
    }

    fn step(&mut self, dt: Duration, _sensors: &Sensors) -> Commands {
        self.clock += dt;
        self.tick();
        Commands::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockAgc;

    #[test]
    fn a_new_computer_idles_in_p00_like_the_stand_in() {
        let lgc = Lgc::new();
        assert_eq!(*lgc.display(), MockAgc::p00().display);
        assert_eq!(lgc.program, 0);
        assert_eq!(Lgc::default().clock, Duration::ZERO);
    }

    #[test]
    fn steps_advance_the_clock_and_command_nothing() {
        let mut lgc = Lgc::new();
        let c = lgc.step(Duration::from_millis(20), &Sensors::default());
        assert_eq!(c, Commands::default());
        assert_eq!(lgc.clock, Duration::from_millis(20));
    }
}
