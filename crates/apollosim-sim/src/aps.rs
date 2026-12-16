//! The ascent propulsion system (APS): the ascent stage's fixed-thrust engine, as a force
//! [`Model`] (APS-102).
//!
//! The engine reads ENGINE ON / OFF from the computer once per step ([`Model::advance`]); the
//! thrust request is ignored: the engine has no throttle. It fires only once armed, which staging
//! does (the descent stage gone, the ENGINE ARM switch at ASC). Figures from Apollo 11's mission
//! report [SRC-08 table 9.9-I]: 3,464 lbf at a specific impulse of 309.4 s, the predicted values
//! (the 3,439 lbf measured at 400 s is within 1%).
//!
//! Simplifications: constant thrust and specific impulse, no start or shutdown transient, the
//! thrust along +X through the centre of gravity (the offset torque that SRC-08 §5.6 describes,
//! held by the autopilot, is not modelled), one propellant mass (fuel and oxidizer together).

use std::time::Duration;

use apollosim_agc::io::{Commands, Engine};

use crate::{
    dynamics::{Derivative, Model},
    math::Vec3,
    state::{Masses, State},
};

/// One pound-force, in newtons.
const LBF: f64 = 4.448_221_615_260_5;
/// One pound, in kilograms.
const LB: f64 = 0.453_592_37;
/// Standard gravity, m/s², for the specific impulse.
const G0: f64 = 9.806_65;

/// The ascent engine's thrust, 3,464 lbf, in newtons [SRC-08 table 9.9-I].
pub const THRUST: f64 = 3_464.0 * LBF;
/// Its specific impulse, 309.4 s [SRC-08 table 9.9-I].
pub const SPECIFIC_IMPULSE: f64 = 309.4;
/// Its exhaust velocity, m/s.
pub const EXHAUST_VELOCITY: f64 = SPECIFIC_IMPULSE * G0;
/// Apollo 11's ascent propellant load, 5,238 lb, in kilograms [SRC-08 §9.13.2].
pub const LOADED: f64 = 5_238.0 * LB;

/// The ascent engine.
#[derive(Clone, Debug, Default)]
pub struct Aps {
    armed: bool,
    on: bool,
}

impl Aps {
    /// Masses with a full Apollo 11 ascent load and nothing else.
    pub fn loaded() -> Masses {
        Masses {
            ascent: LOADED,
            ..Masses::default()
        }
    }

    /// Arms the engine: staging done, ENGINE ARM at ASC.
    pub fn arm(&mut self) {
        self.armed = true;
    }

    /// Whether the engine can fire.
    pub fn armed(&self) -> bool {
        self.armed
    }

    /// Whether ENGINE ON is latched on an armed engine.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The thrust, newtons, in `state`: the rated thrust while on with propellant, else zero.
    pub fn thrust(&self, state: &State) -> f64 {
        if self.on && state.masses.ascent > 0.0 && state.masses.total() > 0.0 {
            THRUST
        } else {
            0.0
        }
    }
}

impl Model for Aps {
    fn derivative(&self, _met: Duration, state: &State) -> Derivative {
        let thrust = self.thrust(state);
        if thrust == 0.0 {
            return Derivative::default();
        }
        let force = state.attitude.rotate(Vec3::new(thrust, 0.0, 0.0));
        Derivative {
            acceleration: force * (1.0 / state.masses.total()),
            flow: Masses {
                ascent: -thrust / EXHAUST_VELOCITY,
                ..Masses::default()
            },
            ..Derivative::default()
        }
    }

    fn advance(&mut self, _dt: Duration, _state: &State, commands: &Commands) {
        match commands.engine {
            Engine::On => self.on = self.armed,
            Engine::Off => self.on = false,
            Engine::NoCommand => {}
        }
        if !self.armed {
            self.on = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dynamics::rk4, time::STEP};

    fn cmd(engine: Engine, thrust: f64) -> Commands {
        Commands {
            engine,
            thrust,
            ..Commands::default()
        }
    }

    fn ascent_stage() -> State {
        State {
            masses: Masses {
                dry: 5_223.6 * LB,
                rcs: [157.5 * LB, 157.5 * LB],
                ..Aps::loaded()
            },
            ..State::default()
        }
    }

    #[test]
    fn the_figures_are_apollo_11s() {
        assert!((THRUST - 15_408.6).abs() < 0.1, "{THRUST}");
        assert!((EXHAUST_VELOCITY - 3_034.2).abs() < 0.1);
        // 435 s at full flow burn about 4,870 lb of the 5,238 [SRC-08].
        let burned = THRUST / EXHAUST_VELOCITY * 435.0 / LB;
        assert!((burned - 4_870.0).abs() < 10.0, "{burned}");
    }

    #[test]
    fn it_fires_only_once_armed() {
        let state = ascent_stage();
        let mut aps = Aps::default();
        aps.advance(STEP, &state, &cmd(Engine::On, 1.0));
        assert!(!aps.is_on() && aps.thrust(&state) == 0.0);
        assert_eq!(
            aps.derivative(Duration::ZERO, &state),
            Derivative::default()
        );
        aps.arm();
        assert!(aps.armed());
        // The ON latched before arming is not remembered.
        aps.advance(STEP, &state, &cmd(Engine::NoCommand, 0.0));
        assert!(!aps.is_on());
        aps.advance(STEP, &state, &cmd(Engine::On, 0.0));
        assert!(aps.is_on());
        aps.advance(STEP, &state, &cmd(Engine::Off, 0.0));
        assert!(!aps.is_on());
    }

    #[test]
    fn there_is_no_throttle() {
        let state = ascent_stage();
        let mut aps = Aps::default();
        aps.arm();
        for request in [0.0, 0.1, 0.5, 1.0] {
            aps.advance(STEP, &state, &cmd(Engine::On, request));
            assert_eq!(aps.thrust(&state), THRUST);
        }
    }

    #[test]
    fn it_pushes_along_x_and_burns_ascent_propellant() {
        let state = ascent_stage();
        let mut aps = Aps::default();
        aps.arm();
        aps.advance(STEP, &state, &cmd(Engine::On, 0.0));
        let d = aps.derivative(Duration::ZERO, &state);
        let m = state.masses.total();
        assert!((d.acceleration.x - THRUST / m).abs() < 1e-9);
        assert_eq!((d.acceleration.y, d.acceleration.z), (0.0, 0.0));
        assert!((d.flow.ascent + THRUST / EXHAUST_VELOCITY).abs() < 1e-12);
        assert_eq!(d.flow.descent, 0.0);
        let after = rk4(&aps, Duration::ZERO, &state, STEP);
        assert!(after.masses.ascent < state.masses.ascent);
        // Dry tanks: no thrust.
        let empty = State {
            masses: Masses {
                ascent: 0.0,
                ..state.masses
            },
            ..state
        };
        assert_eq!(aps.thrust(&empty), 0.0);
    }
}
