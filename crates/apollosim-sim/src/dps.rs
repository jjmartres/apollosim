//! The descent propulsion system (DPS): the throttleable, gimbaled descent engine and its four
//! propellant tanks, as a force [`Model`].
//!
//! The engine reads the computer's commands once per step ([`Model::advance`]): ENGINE ON / OFF,
//! the thrust request and the gimbal trim drives. It then gives the integrator the thrust and the
//! propellant flow. Every figure comes from the source inventory (`docs/sources.md`):
//!
//! - rated thrust 10,500 lbf, throttleable from 10% to 65%, the fixed throttle point (FTP) at
//!   92.5%, the range between a non-operating region; gimbal ±6° [SRC-13 pp. 7, 9];
//! - four tanks fed in parallel, gauged from 0 to 95%, a low-level warning latched at 5.6% in any
//!   tank [SRC-13 pp. 5, 6, 29];
//! - the Apollo 11 load and the mixture ratio of use [SRC-08 p. 9-32];
//! - the exhaust velocity, the 0.2 s engine response lag and the throttle rate that the flight
//!   software assumed [SRC-01 `CONTROLLED_CONSTANTS`, `THROTTLE_CONTROL_ROUTINES`];
//! - the gimbal drive rate, 0.2°/s [SRC-25 p. GN-3], and its purpose, keeping the thrust through
//!   the centre of gravity as propellant burns [SRC-11 §2.1.1.3.6].
//!
//! Simplifications: constant specific impulse; a pure delay then rate-limited travel (no start or
//! shutdown transient); identical tanks of each propellant holding the same amount; centre of
//! gravity positions that are placeholders until the LM-5 mass properties are checked (SRC-17);
//! a stand-in trim loop for runs without the computer's autopilot (APS-110 trims; turn it off then). The engine reports its torque about
//! the centre of gravity, which turns the vehicle when flown inside
//! [`crate::attitude::RigidBody`]. Gimbal angles are held as their tangents, so no trigonometry is
//! needed and runs stay bit-identical.

use std::{collections::VecDeque, time::Duration};

use apollosim_agc::io::{Commands, Engine, Trim};

use crate::{
    dynamics::{Derivative, Model},
    math::Vec3,
    state::{MassLayout, Masses, State},
};

/// One pound-force, in newtons.
const LBF: f64 = 4.448_221_615_260_5;
/// One pound, in kilograms.
const LB: f64 = 0.453_592_37;

/// Maximum rated thrust, 10,500 lbf, in newtons [SRC-13 p. 7].
pub const RATED_THRUST: f64 = 10_500.0 * LBF;
/// The minimum throttle point, as a fraction of rated thrust [SRC-13 p. 9].
pub const MIN_THROTTLE: f64 = 0.10;
/// The top of the throttleable range; 65 to 92.5% is a non-operating region [SRC-13 p. 9].
pub const MAX_THROTTLEABLE: f64 = 0.65;
/// The fixed throttle point, the maximum operational thrust [SRC-13 p. 7].
pub const FTP: f64 = 0.925;
/// Exhaust velocity in m/s, Luminary099 `DPSVEX` (about 301 s of specific impulse) [SRC-01].
pub const EXHAUST_VELOCITY: f64 = 2_955.888_68;
/// Oxidizer to fuel mass ratio of use on Apollo 11: 10,690 lb over 6,724 lb [SRC-08 p. 9-32].
pub const MIXTURE_RATIO: f64 = 10_690.0 / 6_724.0;
/// Apollo 11 fuel load, 6,975 lb, in kilograms [SRC-08 p. 9-32].
pub const LOADED_FUEL: f64 = 6_975.0 * LB;
/// Apollo 11 oxidizer load, 11,209 lb, in kilograms [SRC-08 p. 9-32].
pub const LOADED_OXIDIZER: f64 = 11_209.0 * LB;
/// Tank level, in percent, below which the low-level detector warns the crew [SRC-13 p. 6].
pub const LOW_LEVEL: f64 = 5.6;
/// Top of the propellant quantity gauging range, in percent [SRC-13 p. 6].
pub const GAUGE_MAX: f64 = 95.0;
/// The gimbal stop, ±6°, as the tangent of the angle [SRC-13 p. 7; SRC-25 p. GN-3].
pub const GIMBAL_LIMIT: f64 = 0.105_104_235_265_676_47;
/// Gimbal drive rate, 0.2°/s, in rad/s [SRC-25 p. GN-3].
pub const GIMBAL_RATE: f64 = 0.003_490_658_503_988_659;
/// Engine response lag, Luminary099 `THROTLAG` [SRC-01].
pub const RESPONSE_LAG: Duration = Duration::from_millis(200);
/// Throttle travel in N/s: 32 increments per centisecond (`FRATE`) at 0.0797959872 increments per
/// newton (`SCALEFAC`) [SRC-01].
pub const THROTTLE_RATE: f64 = 3_200.0 / 0.079_795_987_2;

/// The two gimbal tilts of the engine bell, as tangents of the angles: `roll` tilts the thrust
/// toward body +Y (the actuator along Y), `pitch` toward body +Z (the actuator along Z).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gimbal {
    /// Tangent of the roll tilt.
    pub roll: f64,
    /// Tangent of the pitch tilt.
    pub pitch: f64,
}

/// Fuel and oxidizer left, and what the tank gauges see.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Propellant {
    /// Fuel (Aerozine 50), kg.
    pub fuel: f64,
    /// Oxidizer (nitrogen tetroxide), kg.
    pub oxidizer: f64,
    /// Fuel 1, fuel 2, oxidizer 1, oxidizer 2, in percent of the Apollo 11 load.
    pub tanks: [f64; 4],
}

impl Propellant {
    /// The gauge readings: the tank levels, topped at [`GAUGE_MAX`].
    pub fn gauges(&self) -> [f64; 4] {
        self.tanks.map(|t| t.min(GAUGE_MAX))
    }
}

/// The descent engine: its valves, throttle and gimbal, and the warning light on its tanks.
#[derive(Clone, Debug)]
pub struct Dps {
    on: bool,
    /// Thrust targets (N) waiting out the response lag, with the time (µs) they take effect.
    requests: VecDeque<(u64, f64)>,
    target: f64,
    thrust: f64,
    gimbal: Gimbal,
    auto_trim: bool,
    low_level: bool,
    layout: MassLayout,
    clock_us: u64,
    safed: bool,
}

/// Off, gimbal centred, the stand-in trim on, the placeholder layout.
impl Default for Dps {
    fn default() -> Self {
        Dps {
            on: false,
            requests: VecDeque::new(),
            target: 0.0,
            thrust: 0.0,
            gimbal: Gimbal::default(),
            auto_trim: true,
            low_level: false,
            layout: MassLayout::default(),
            clock_us: 0,
            safed: false,
        }
    }
}

/// The thrust the throttle goes to for a request, a fraction of rated thrust: never below the
/// minimum, never in the non-operating region (above it, the hardware stop at the FTP).
fn operating_thrust(request: f64) -> f64 {
    let level = if request > MAX_THROTTLEABLE {
        FTP
    } else {
        request.max(MIN_THROTTLE)
    };
    level * RATED_THRUST
}

/// One gimbal axis driven for `dt` seconds: the angle moves at [`GIMBAL_RATE`], so its tangent
/// moves at the rate times (1 + tan²), within the stops.
fn drive(slope: f64, trim: Trim, dt: f64) -> f64 {
    let step = GIMBAL_RATE * (1.0 + slope * slope) * dt;
    let moved = match trim {
        Trim::Plus => slope + step,
        Trim::Minus => slope - step,
        Trim::Hold => slope,
    };
    moved.clamp(-GIMBAL_LIMIT, GIMBAL_LIMIT)
}

/// The opposite drive.
fn reversed(trim: Trim) -> Trim {
    match trim {
        Trim::Plus => Trim::Minus,
        Trim::Minus => Trim::Plus,
        Trim::Hold => Trim::Hold,
    }
}

/// The drive that brings `slope` toward `wanted`, holding within half a step of it.
fn toward(slope: f64, wanted: f64, dt: f64) -> Trim {
    let half_step = GIMBAL_RATE * (1.0 + slope * slope) * dt / 2.0;
    if wanted > slope + half_step {
        Trim::Plus
    } else if wanted < slope - half_step {
        Trim::Minus
    } else {
        Trim::Hold
    }
}

impl Dps {
    /// Masses with full Apollo 11 descent tanks and nothing else; set the other parts with
    /// struct update syntax.
    pub fn loaded() -> Masses {
        Masses {
            descent: LOADED_FUEL + LOADED_OXIDIZER,
            ..Masses::default()
        }
    }

    /// Whether ENGINE ON is latched.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The thrust the engine produces now, in newtons, if it has propellant.
    pub fn thrust(&self) -> f64 {
        self.thrust
    }

    /// The bell's tilts.
    pub fn gimbal(&self) -> Gimbal {
        self.gimbal
    }

    /// Whether the propellant low-level warning has latched.
    pub fn low_level(&self) -> bool {
        self.low_level
    }

    /// Safes the engine for good: ENGINE ARM away from DES, or the descent stage left behind
    /// (APS-102). It stops at once and ignores ENGINE ON from then on.
    pub fn safe(&mut self) {
        self.safed = true;
        self.on = false;
        self.requests.clear();
        self.target = 0.0;
        self.thrust = 0.0;
    }

    /// Whether the engine is safed.
    pub fn safed(&self) -> bool {
        self.safed
    }

    /// Whether the stand-in trim loop drives the gimbal (else the computer's trim drives do).
    pub fn auto_trim(&self) -> bool {
        self.auto_trim
    }

    /// Turns the stand-in trim loop on or off.
    pub fn set_auto_trim(&mut self, on: bool) {
        self.auto_trim = on;
    }

    /// Where the parts of the vehicle sit, for the centre of gravity.
    pub fn layout(&self) -> &MassLayout {
        &self.layout
    }

    /// Changes where the parts of the vehicle sit.
    pub fn set_layout(&mut self, layout: MassLayout) {
        self.layout = layout;
    }

    /// Fuel and oxidizer left in `state`. Both drain at [`MIXTURE_RATIO`] from the Apollo 11
    /// load, so fuel runs out first; whatever descent propellant is not fuel is oxidizer. The two
    /// tanks of each propellant hold the same amount.
    pub fn propellant(&self, state: &State) -> Propellant {
        let descent = state.masses.descent.max(0.0);
        let used = LOADED_FUEL + LOADED_OXIDIZER - descent;
        let fuel = (LOADED_FUEL - used / (1.0 + MIXTURE_RATIO)).clamp(0.0, descent);
        let oxidizer = descent - fuel;
        let f = fuel / LOADED_FUEL * 100.0;
        let o = oxidizer / LOADED_OXIDIZER * 100.0;
        Propellant {
            fuel,
            oxidizer,
            tanks: [f, f, o, o],
        }
    }

    /// The centre of gravity in body axes, from the gimbal pivot; zero for a massless state.
    pub fn centre_of_gravity(&self, state: &State) -> Vec3 {
        self.layout.centre_of_gravity(&state.masses)
    }

    /// The thrust in body axes, newtons: along +X, tilted by the gimbal.
    pub fn thrust_vector(&self) -> Vec3 {
        let Gimbal { roll, pitch } = self.gimbal;
        let direction = Vec3::new(1.0, roll, pitch);
        direction * (self.thrust / direction.norm())
    }

    /// The engine's torque about the centre of gravity, body axes, N·m. Zero when the thrust
    /// line goes through it.
    pub fn torque(&self, state: &State) -> Vec3 {
        (-self.centre_of_gravity(state)).cross(self.thrust_vector())
    }

    fn starved(&self, state: &State) -> bool {
        let p = self.propellant(state);
        p.fuel <= 0.0 || p.oxidizer <= 0.0
    }
}

impl Model for Dps {
    fn derivative(&self, _met: Duration, state: &State) -> Derivative {
        if self.thrust == 0.0 || self.starved(state) || state.masses.total() <= 0.0 {
            return Derivative::default();
        }
        let force = state.attitude.rotate(self.thrust_vector());
        Derivative {
            acceleration: force * (1.0 / state.masses.total()),
            torque: self.torque(state),
            flow: Masses {
                descent: -self.thrust / EXHAUST_VELOCITY,
                ..Masses::default()
            },
            ..Derivative::default()
        }
    }

    fn advance(&mut self, dt: Duration, state: &State, commands: &Commands) {
        let dt_us = u64::try_from(dt.as_micros()).unwrap_or(u64::MAX);
        let lag_us = RESPONSE_LAG.as_micros() as u64;
        let seconds = dt.as_secs_f64();
        // Valves and throttle: the request takes effect after the lag, then the throttle travels.
        match commands.engine {
            Engine::On => self.on = !self.safed,
            Engine::Off => self.on = false,
            Engine::NoCommand => {}
        }
        let request = if self.on {
            operating_thrust(commands.thrust)
        } else {
            0.0
        };
        self.requests.push_back((self.clock_us + lag_us, request));
        while let Some(&(due, thrust)) = self.requests.front() {
            if due > self.clock_us {
                break;
            }
            self.target = thrust;
            self.requests.pop_front();
        }
        let travel = THROTTLE_RATE * seconds;
        self.thrust = if self.target > self.thrust {
            (self.thrust + travel).min(self.target)
        } else {
            (self.thrust - travel).max(self.target)
        };
        // Gimbal: the stand-in trim aims the thrust line at the centre of gravity.
        let (roll, pitch) = if self.auto_trim {
            let c = self.centre_of_gravity(state);
            if c.x > 0.0 {
                (
                    toward(self.gimbal.roll, c.y / c.x, seconds),
                    toward(self.gimbal.pitch, c.z / c.x, seconds),
                )
            } else {
                (Trim::Hold, Trim::Hold)
            }
        } else {
            // A positive drive turns the bell positively about its axis [SRC-01 AOSTASK: "POSITIVE
            // ROTATION, NEGATIVE Q(R)ACCDOT"]: about Y it tilts the thrust toward −Z, about Z
            // toward +Y.
            (commands.trim.roll, reversed(commands.trim.pitch))
        };
        self.gimbal = Gimbal {
            roll: drive(self.gimbal.roll, roll, seconds),
            pitch: drive(self.gimbal.pitch, pitch, seconds),
        };
        // The low-level detector latches a relay.
        if self.propellant(state).tanks.iter().any(|t| *t < LOW_LEVEL) {
            self.low_level = true;
        }
        self.clock_us += dt_us;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{math::Quat, simulation::Simulation, time::STEP};
    use apollosim_agc::{
        Agc,
        dsky::{Display, Input},
        io::{Engine, Sensors, Trim, TrimDrive},
    };

    fn cmd(engine: Engine, thrust: f64) -> Commands {
        Commands {
            engine,
            thrust,
            ..Commands::default()
        }
    }

    fn full() -> State {
        State {
            masses: Masses {
                dry: 4_100.0,
                ascent: 2_350.0,
                rcs: [287.0, 0.0],
                ..Dps::loaded()
            },
            ..State::default()
        }
    }

    /// Runs `steps` advances with the same command; returns the thrust after each.
    fn run(dps: &mut Dps, state: &State, c: Commands, steps: usize) -> Vec<f64> {
        (0..steps)
            .map(|_| {
                dps.advance(STEP, state, &c);
                dps.thrust()
            })
            .collect()
    }

    fn settle(dps: &mut Dps, request: f64) -> f64 {
        let state = full();
        run(dps, &state, cmd(Engine::On, request), 200);
        dps.thrust()
    }

    #[test]
    fn requests_map_to_the_operating_range() {
        // FR-002: 10–65 % throttleable, above to the FTP, below to 10 %.
        for (request, level) in [
            (0.05, MIN_THROTTLE),
            (0.10, 0.10),
            (0.40, 0.40),
            (0.65, 0.65),
            (0.80, FTP),
            (1.00, FTP),
        ] {
            let thrust = settle(&mut Dps::default(), request);
            assert_eq!(thrust, level * RATED_THRUST, "{request}");
        }
        assert!((FTP * RATED_THRUST - 43_203.35).abs() < 0.01);
    }

    #[test]
    fn the_thrust_waits_for_the_lag_then_travels_at_the_throttle_rate() {
        // SC-003
        let mut dps = Dps::default();
        let thrusts = run(&mut dps, &full(), cmd(Engine::On, 0.40), 60);
        assert!(thrusts[..10].iter().all(|t| *t == 0.0), "{thrusts:?}");
        let per_step = THROTTLE_RATE * 0.02;
        assert!((thrusts[10] - per_step).abs() < 1e-9);
        assert!((thrusts[11] - 2.0 * per_step).abs() < 1e-9);
        let target = 0.40 * RATED_THRUST;
        let settled = thrusts.iter().position(|t| *t == target).unwrap();
        assert!(settled <= 10 + 25, "settled at step {settled}"); // within 0.5 s of the lag
        assert!((THROTTLE_RATE - 40_102.27).abs() < 0.01);
    }

    #[test]
    fn off_stops_and_no_command_keeps_the_state() {
        let mut dps = Dps::default();
        let state = full();
        settle(&mut dps, 0.5);
        assert!(dps.is_on());
        run(&mut dps, &state, cmd(Engine::NoCommand, 0.5), 50);
        assert_eq!(dps.thrust(), 0.5 * RATED_THRUST);
        run(&mut dps, &state, cmd(Engine::Off, 0.5), 100);
        assert!(!dps.is_on());
        assert_eq!(dps.thrust(), 0.0);
        assert_eq!(
            dps.derivative(Duration::ZERO, &state),
            Derivative::default()
        );
        run(&mut dps, &state, cmd(Engine::NoCommand, 0.5), 50);
        assert_eq!(dps.thrust(), 0.0);
    }

    #[test]
    fn a_later_request_replaces_an_earlier_one_after_the_lag() {
        let mut dps = Dps::default();
        let state = full();
        run(&mut dps, &state, cmd(Engine::On, 0.6), 3);
        run(&mut dps, &state, cmd(Engine::On, 0.2), 200);
        assert_eq!(dps.thrust(), 0.2 * RATED_THRUST);
    }

    #[test]
    fn the_ftp_thrust_and_flow_match_the_sources() {
        // SC-001
        let mut dps = Dps::default();
        let mut state = full();
        state.attitude = Quat::new(1.0, 0.0, 0.0, 1.0).normalized();
        dps.set_auto_trim(false);
        settle(&mut dps, 1.0);
        let d = dps.derivative(Duration::ZERO, &state);
        assert!((-d.flow.descent - 14.616).abs() < 0.015, "{:?}", d.flow);
        assert_eq!(
            (d.flow.dry, d.flow.ascent, d.flow.rcs),
            (0.0, 0.0, [0.0; 2])
        );
        // Body +X turned a quarter turn about Z: the thrust pushes along inertial +Y.
        let a = d.acceleration * state.masses.total();
        assert!(
            (a - Vec3::new(0.0, FTP * RATED_THRUST, 0.0)).norm() < 1e-6,
            "{a:?}"
        );
        assert_eq!(d.angular_acceleration, Vec3::ZERO);
    }

    #[test]
    fn a_full_load_reads_95_percent_on_every_gauge() {
        let p = Dps::default().propellant(&full());
        assert!((p.fuel - 3_163.806_780_75).abs() < 1e-6);
        assert!((p.oxidizer - 5_084.316_875_33).abs() < 1e-6);
        assert_eq!(p.tanks, [100.0; 4]);
        assert_eq!(p.gauges(), [GAUGE_MAX; 4]);
        let empty = Dps::default().propellant(&State::default());
        assert_eq!(
            (empty.fuel, empty.oxidizer, empty.tanks),
            (0.0, 0.0, [0.0; 4])
        );
    }

    /// A computer that keeps the engine on at a fixed request.
    struct Burn(f64, Display);

    impl Agc for Burn {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &Display {
            &self.1
        }
        fn step(&mut self, _dt: Duration, _sensors: &Sensors) -> Commands {
            cmd(Engine::On, self.0)
        }
    }

    #[test]
    fn a_full_burn_at_the_ftp_lights_low_level_then_starves() {
        // SC-002, US2 scenarios 1, 3 and 4.
        let mut sim = Simulation::new(full(), Dps::default(), 0);
        let mut agc = Burn(1.0, Display::default());
        let ftp = FTP * RATED_THRUST;
        let (mut settled, mut light, mut out) = (None, None, None);
        let mut last = sim.model().propellant(sim.state());
        while sim.met().elapsed() < Duration::from_secs(600) {
            sim.step(&mut agc);
            let t = sim.met().elapsed().as_secs_f64();
            let dps = sim.model();
            let p = dps.propellant(sim.state());
            if settled.is_none() && dps.thrust() == ftp {
                settled = Some(t);
            }
            if light.is_none() && dps.low_level() {
                light = Some(t);
            }
            if out.is_none() && p.fuel == 0.0 {
                out = Some(t);
            }
            // Fuel and oxidizer drain in the mixture ratio while both remain.
            let (df, dox) = (last.fuel - p.fuel, last.oxidizer - p.oxidizer);
            if p.fuel > 0.0 && df > 0.0 {
                assert!((dox / df - MIXTURE_RATIO).abs() < 1e-6);
            }
            last = p;
        }
        let (settled, light, out) = (settled.unwrap(), light.unwrap(), out.unwrap());
        assert!(
            (light - settled - 529.2).abs() < 1.0,
            "light {light}, settled {settled}"
        );
        assert!(
            (out - settled - 560.6).abs() < 1.0,
            "out {out}, settled {settled}"
        );
        // Starved: no more flow, the oxidizer left stays.
        let dps = sim.model();
        let state = *sim.state();
        assert_eq!(
            dps.derivative(Duration::ZERO, &state),
            Derivative::default()
        );
        let p = dps.propellant(&state);
        assert!(p.oxidizer > 50.0 && p.fuel == 0.0, "{p:?}");
        assert!(dps.low_level());
    }

    #[test]
    fn the_low_level_light_latches() {
        let mut dps = Dps::default();
        let mut low = full();
        low.masses.descent = (LOADED_FUEL + LOADED_OXIDIZER) * 0.05;
        dps.advance(STEP, &low, &Commands::default());
        assert!(dps.low_level());
        dps.advance(STEP, &full(), &Commands::default());
        assert!(dps.low_level(), "the relay stays latched");
        let mut fresh = Dps::default();
        fresh.advance(STEP, &full(), &Commands::default());
        assert!(!fresh.low_level());
    }

    fn degrees(slope: f64) -> f64 {
        slope.atan().to_degrees()
    }

    fn trim(pitch: Trim, roll: Trim) -> Commands {
        Commands {
            trim: TrimDrive { pitch, roll },
            ..Commands::default()
        }
    }

    #[test]
    fn trim_drives_move_the_gimbal_at_its_rate_up_to_its_stop() {
        // SC-004
        let mut dps = Dps::default();
        dps.set_auto_trim(false);
        assert!(!dps.auto_trim());
        let state = full();
        for _ in 0..500 {
            dps.advance(STEP, &state, &trim(Trim::Plus, Trim::Minus));
        }
        let g = dps.gimbal();
        // +pitch tilts the thrust toward −Z, −roll toward −Y.
        assert!(
            (degrees(g.pitch) + 2.0).abs() < 0.05,
            "{}",
            degrees(g.pitch)
        );
        assert!((degrees(g.roll) + 2.0).abs() < 0.05, "{}", degrees(g.roll));
        for _ in 0..5000 {
            dps.advance(STEP, &state, &trim(Trim::Plus, Trim::Minus));
        }
        let g = dps.gimbal();
        assert_eq!((g.pitch, g.roll), (-GIMBAL_LIMIT, -GIMBAL_LIMIT));
        assert!((degrees(GIMBAL_LIMIT) - 6.0).abs() < 1e-12);
        dps.advance(STEP, &state, &trim(Trim::Hold, Trim::Hold));
        assert_eq!(dps.gimbal(), g);
    }

    #[test]
    fn the_thrust_follows_the_tilted_bell() {
        let mut dps = Dps::default();
        dps.set_auto_trim(false);
        let state = full();
        for _ in 0..1000 {
            dps.advance(
                STEP,
                &state,
                &Commands {
                    engine: Engine::On,
                    thrust: 0.4,
                    trim: TrimDrive {
                        pitch: Trim::Plus,
                        roll: Trim::Hold,
                    },
                    ..Commands::default()
                },
            );
        }
        let f = dps.thrust_vector();
        assert!((f.norm() - 0.4 * RATED_THRUST).abs() < 1e-6);
        assert_eq!(f.y, 0.0);
        assert!(f.z < 0.0, "{f:?}");
        assert!((f.z / f.x - dps.gimbal().pitch).abs() < 1e-15);
    }

    fn angle_to_cg(dps: &Dps, state: &State) -> f64 {
        let f = dps.thrust_vector();
        let c = dps.centre_of_gravity(state);
        let cos = f.dot(c) / (f.norm() * c.norm());
        cos.min(1.0).acos().to_degrees()
    }

    #[test]
    fn the_stand_in_trim_keeps_the_thrust_through_the_centre_of_gravity() {
        // SC-005: a 200 s burn, the c.g. moving as the descent propellant goes.
        let mut sim = Simulation::new(full(), Dps::default(), 0);
        let mut agc = Burn(0.6, Display::default());
        let start = sim.model().centre_of_gravity(sim.state());
        for i in 0..10_000 {
            sim.step(&mut agc);
            if i >= 1_500 {
                let (dps, state) = (sim.model(), sim.state());
                assert!(
                    angle_to_cg(dps, state) < 0.01,
                    "step {i}: {}",
                    angle_to_cg(dps, state)
                );
                let lever = dps.centre_of_gravity(state).norm();
                assert!(dps.torque(state).norm() < dps.thrust() * lever * 2e-4);
            }
        }
        let end = sim.model().centre_of_gravity(sim.state());
        assert!(
            (end - start).norm() > 0.05,
            "the c.g. moved {start:?} → {end:?}"
        );
    }

    #[test]
    fn without_the_stand_in_and_without_drives_the_gimbal_stays() {
        let mut dps = Dps::default();
        dps.set_auto_trim(false);
        run(&mut dps, &full(), cmd(Engine::On, 0.5), 500);
        assert_eq!(dps.gimbal(), Gimbal::default());
        assert!(
            dps.torque(&full()).norm() > 0.0,
            "the c.g. is off the engine axis"
        );
        // APS-43 FR-007: the derivative reports that torque.
        let d = dps.derivative(Duration::ZERO, &full());
        assert_eq!(d.torque, dps.torque(&full()));
        assert_eq!(d.angular_acceleration, Vec3::ZERO);
    }

    #[test]
    fn the_centre_of_gravity_weighs_the_parts() {
        let mut dps = Dps::default();
        let layout = MassLayout {
            dry: Vec3::new(2.0, 0.0, 0.0),
            descent: Vec3::new(1.0, 0.0, 0.0),
            ascent: Vec3::new(4.0, 1.0, 0.0),
            rcs: Vec3::new(4.0, 0.0, 1.0),
        };
        dps.set_layout(layout);
        assert_eq!(*dps.layout(), layout);
        let state = State {
            masses: Masses {
                dry: 1.0,
                descent: 1.0,
                ascent: 1.0,
                rcs: [0.5, 0.5],
            },
            ..State::default()
        };
        assert_eq!(dps.centre_of_gravity(&state), Vec3::new(2.75, 0.25, 0.25));
        assert_eq!(dps.centre_of_gravity(&State::default()), Vec3::ZERO);
    }
}
