//! A stand-in computer for tests.
//!
//! [`MockAgc`] shows the display and returns the commands a test gives it, and records every key
//! and step it receives. The application also fits one, showing P00, until the simplified computer
//! exists.

use std::time::Duration;

use crate::Agc;
use crate::dsky::{Display, Input, Pair};
use crate::io::{Commands, Sensors};

/// One recorded step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    /// Its length.
    pub dt: Duration,
    /// Its sensor data.
    pub sensors: Sensors,
}

/// A computer that does nothing but show, return and record what it is told.
#[derive(Clone, Debug, PartialEq)]
pub struct MockAgc {
    /// What it shows.
    pub display: Display,
    /// What every step returns.
    pub commands: Commands,
    /// Whether keys and steps are recorded.
    pub log: bool,
    /// The keys received, in order (when `log`).
    pub keys: Vec<Input>,
    /// The steps received, in order (when `log`).
    pub steps: Vec<Step>,
}

impl Default for MockAgc {
    /// A blank display, no commands, recording.
    fn default() -> Self {
        MockAgc {
            display: Display::default(),
            commands: Commands::default(),
            log: true,
            keys: Vec::new(),
            steps: Vec::new(),
        }
    }
}

impl MockAgc {
    /// A computer idling in P00, the idle program: PROG 00, the rest blank and dark. It keeps no
    /// log, so it can run for as long as the application does.
    pub fn p00() -> Self {
        let mut agc = MockAgc {
            log: false,
            ..MockAgc::default()
        };
        agc.display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
        agc
    }
}

impl Agc for MockAgc {
    fn key(&mut self, input: Input) {
        if self.log {
            self.keys.push(input);
        }
    }

    fn display(&self) -> &Display {
        &self.display
    }

    fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
        if self.log {
            self.steps.push(Step {
                dt,
                sensors: *sensors,
            });
        }
        self.commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsky::{Pair, Register};
    use crate::io::{Engine, Jets};

    #[test]
    fn records_keys_and_steps_in_order() {
        let mut agc = MockAgc::default();
        assert!(agc.log);
        agc.key(Input::Keycode(0o21));
        agc.key(Input::Pro);
        let mut sensors = Sensors::default();
        sensors.imu.pipa = [1, -2, 3];
        let dt = Duration::from_millis(20);
        agc.step(dt, &Sensors::default());
        agc.step(dt * 2, &sensors);
        assert_eq!(agc.keys, [Input::Keycode(0o21), Input::Pro]);
        assert_eq!(
            agc.steps,
            [
                Step {
                    dt,
                    sensors: Sensors::default()
                },
                Step {
                    dt: dt * 2,
                    sensors
                }
            ]
        );
    }

    #[test]
    fn returns_the_preset_display_and_commands() {
        let mut agc = MockAgc::default();
        agc.display.verb = Pair::number(16).unwrap();
        agc.display.r[0] = Register::from_value(-123).unwrap();
        agc.commands.engine = Engine::On;
        agc.commands.thrust = 0.1;
        agc.commands.jets = Jets::NONE.with(3);
        assert_eq!(agc.display().verb, Pair::number(16).unwrap());
        assert_eq!(agc.display().r[0], Register::from_value(-123).unwrap());
        let c = agc.step(Duration::from_millis(20), &Sensors::default());
        assert_eq!(c, agc.commands);
    }

    #[test]
    fn p00_shows_prog_00_and_keeps_no_log() {
        let mut agc = MockAgc::p00();
        assert_eq!(agc.display().prog, Pair::number(0).unwrap());
        assert_eq!(agc.display().verb, Pair::BLANK);
        assert_eq!(agc.display().noun, Pair::BLANK);
        assert!(agc.display().lit().next().is_none());
        agc.key(Input::Keycode(0o21));
        agc.step(Duration::from_millis(20), &Sensors::default());
        assert!(agc.keys.is_empty() && agc.steps.is_empty());
        assert_eq!(
            agc.step(Duration::ZERO, &Sensors::default()),
            Commands::default()
        );
    }
}
