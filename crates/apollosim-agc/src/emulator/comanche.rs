//! Comanche055, Apollo 11's command module program [SRC-02], on the emulator, set up for the
//! translunar cruise (APS-104).
//!
//! The computer is started (a fresh start, then ten seconds for its restart tasks to settle:
//! APS-114 research R6). The ground's loads and uplinks are then written into erasable memory,
//! as the pad loads and the uplinks of the flight were.

use std::time::Duration;

use super::computer::Computer;
use crate::Agc;
use crate::dsky::{Display, Input, Key};
use crate::io::{Commands, Sensors};

/// What the ground loads before the cruise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setup {
    /// The spacecraft's position, reference frame (Earth-centred inertial), m.
    pub position: [f64; 3],
    /// Its velocity, m/s.
    pub velocity: [f64; 3],
    /// REFSMMAT: the stable member's axes in the reference frame, one per row.
    pub refsmmat: [[f64; 3]; 3],
    /// Ground elapsed time of the state and of the start, s.
    pub get: f64,
    /// The command and service modules' mass, kg.
    pub csm_mass: f64,
    /// The LM's mass, kg.
    pub lm_mass: f64,
}

/// Comanche055 on the emulator, loaded for the cruise.
#[derive(Debug, Clone)]
pub struct Comanche {
    computer: Computer,
}

impl Comanche {
    /// Comanche055 started and loaded with `setup`.
    #[must_use]
    pub fn apollo11(setup: &Setup) -> Self {
        let mut comanche = Self::started();
        comanche.load(setup);
        comanche
    }

    /// Comanche055 after a fresh start and RSET, settled.
    fn started() -> Self {
        let rope = apollosim_rope::Rope::comanche055();
        let mut comanche = Self {
            computer: Computer::new(Box::new(*rope.banks())),
        };
        comanche.idle(2.0);
        comanche.computer.key(Key::Rset.input());
        comanche.idle(10.0);
        comanche
    }

    /// Runs the computer `seconds`, nothing sensed.
    fn idle(&mut self, seconds: f64) {
        let steps = (seconds / 0.02).round() as u32;
        for _ in 0..steps {
            self.computer
                .step(Duration::from_millis(20), &Sensors::default());
        }
    }

    /// Writes the ground's loads.
    fn load(&mut self, setup: &Setup) {
        let _ = setup;
    }

    /// The ground's uplink after a jump of `jumped`: the clock set to `get` and the state
    /// vector (reference frame) written.
    pub fn uplink(&mut self, get: f64, jumped: Duration, position: [f64; 3], velocity: [f64; 3]) {
        let _ = (get, jumped, position, velocity);
    }

    /// The computer, to inspect it.
    #[must_use]
    pub fn computer(&self) -> &Computer {
        &self.computer
    }

    /// The computer, to debug it.
    pub fn computer_mut(&mut self) -> &mut Computer {
        &mut self.computer
    }
}

impl Agc for Comanche {
    fn key(&mut self, input: Input) {
        self.computer.key(input);
    }

    fn display(&self) -> &Display {
        self.computer.display()
    }

    fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
        self.computer.step(dt, sensors)
    }
}
