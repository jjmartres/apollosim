//! Navigation: where the LM points and where it is, from the IMU.
//!
//! Every step the computer turns the CDU angles into the body-to-stable-member transformation,
//! through their sines and cosines, as CDUTRIG and `*NBSM*` do [SRC-01
//! `POWERED_FLIGHT_SUBROUTINES.agc`]: the inverse of the stable-member-to-body order of `AX*SR*T`
//! ("in the order Y Z X"), the order the simulation's gimbal angles follow (APS-108).
//!
//! Once a state vector is loaded (as by an uplink from the ground), SERVICER brings it forward
//! every 2 seconds [SRC-01 `SERVICER.agc`, READACCS: "2SECS"]: the accelerometer pulses of the last
//! two seconds, 1 cm/s each (KPIP1), make the velocity change Δv, and the average-G step of
//! CALCRVG moves position and velocity:
//!
//! - r₁ = r₀ + Δt (v₀ + (Δv + g₀ Δt) / 2),
//! - v₁ = v₀ + Δv + Δt (g₀ + g₁) / 2, with g₁ the gravity at r₁.
//!
//! The same cycle lowers the LM mass, entered by the crew (N47), by the propellant the velocity
//! change took: m·|Δv|/VE, VE the descent engine's exhaust velocity [SRC-01 `SERVICER.agc`
//! MASSMON, `CONTROLLED_CONSTANTS.agc` DPSVEX].
//!
//! The gravity is the Moon's central field: CALCGRAV leaves out the oblateness term in lunar orbit,
//! and μ = 4.902778 × 10¹² m³/s² [SRC-01 `CONTROLLED_CONSTANTS.agc`: −MUDT1 = μ × 2 s, in
//! centiseconds].
//!
//! Simplifications: REFSMMAT is the identity (the stable member is the reference frame and the
//! simulation frame); coasting also uses average-G, where the flight software used conic (Encke)
//! integration between burns. Only exactly rounded operations are used, with the sines and cosines
//! of [`crate::trig`], so the same inputs give the same bits on every platform.

use std::time::Duration;

use crate::io::{Cdu, Imu};
use crate::trig::{cos, sin};

/// The Moon's gravitational parameter, m³/s² [SRC-01 `CONTROLLED_CONSTANTS.agc`, −MUDT1].
pub const MU_MOON: f64 = 4.902_778e12;
/// The navigation cycle: SERVICER reads the accelerometers every 2 s [SRC-01 `SERVICER.agc`].
pub const CYCLE: Duration = Duration::from_secs(2);
/// One accelerometer pulse, m/s [SRC-01 `SERVICER.agc`, KPIP1].
pub const PULSE: f64 = 0.01;
/// The descent engine exhaust velocity the computer assumes, m/s [SRC-01
/// `CONTROLLED_CONSTANTS.agc`, DPSVEX].
pub const DPS_EXHAUST_VELOCITY: f64 = 2_955.888_68;
/// The ascent engine exhaust velocity the computer assumes, 3,030 m/s ("9942 FT/SEC") [SRC-01
/// `CONTROLLED_CONSTANTS.agc`, APSVEX].
pub const APS_EXHAUST_VELOCITY: f64 = 3_030.0;

/// A 3-vector, stable-member axes.
type Vector = [f64; 3];
/// A 3×3 matrix, by rows.
pub type Matrix = [[f64; 3]; 3];

const IDENTITY: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Position and velocity at an epoch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateVector {
    /// Position from the Moon's centre, m, stable-member axes.
    pub position: [f64; 3],
    /// Velocity, m/s, stable-member axes.
    pub velocity: [f64; 3],
    /// The computer-clock time at which the vector holds.
    pub epoch: Duration,
}

/// The computer's navigation: its attitude and, once loaded, its state vector.
#[derive(Clone, Debug, PartialEq)]
pub struct Navigation {
    state: Option<StateVector>,
    gravity: Vector,
    pulses: [i64; 3],
    attitude: Matrix,
    mass: f64,
    delta_v: f64,
    cycles: u64,
    exhaust_velocity: f64,
    mass_monitor: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Navigation {
            state: None,
            gravity: [0.0; 3],
            pulses: [0; 3],
            attitude: IDENTITY,
            mass: 0.0,
            delta_v: 0.0,
            cycles: 0,
            exhaust_velocity: DPS_EXHAUST_VELOCITY,
            mass_monitor: true,
        }
    }
}

fn add(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: Vector, k: f64) -> Vector {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// The Moon's gravity at `position`, m/s²: −μ r / |r|³; zero at the centre.
pub fn lunar_gravity(position: [f64; 3]) -> [f64; 3] {
    let r2 = position[0] * position[0] + position[1] * position[1] + position[2] * position[2];
    if r2 == 0.0 {
        return [0.0; 3];
    }
    let r = r2.sqrt();
    scale(position, -MU_MOON / (r2 * r))
}

/// The body-to-stable-member matrix of the gimbal angles `cdu`. Its columns are the body axes in
/// stable-member axes: it is the transpose of T = X(outer)·Z(middle)·Y(inner), the
/// stable-member-to-body matrix of `AX*SR*T`.
pub fn body_to_stable(cdu: &Cdu) -> Matrix {
    let (si, ci) = (sin(cdu.inner), cos(cdu.inner));
    let (sm, cm) = (sin(cdu.middle), cos(cdu.middle));
    let (so, co) = (sin(cdu.outer), cos(cdu.outer));
    // The rows of T.
    let x = [cm * ci, sm, -(cm * si)];
    let y = [so * si - co * sm * ci, co * cm, co * sm * si + so * ci];
    let z = [so * sm * ci + co * si, -(so * cm), co * ci - so * sm * si];
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

/// One average-G step of `dt` seconds from `state` (gravity `g0` there) with the velocity change
/// `dv`: the new position and velocity, and the gravity at the new position.
fn average_g(state: &StateVector, dv: Vector, g0: Vector, dt: f64) -> (Vector, Vector, Vector) {
    let half = scale(add(dv, scale(g0, dt)), 0.5);
    let position = add(state.position, scale(add(state.velocity, half), dt));
    let g1 = lunar_gravity(position);
    let velocity = add(add(state.velocity, dv), scale(add(g0, g1), 0.5 * dt));
    (position, velocity, g1)
}

/// `state` coasted (no thrust) to the time `to`, by average-G steps of [`CYCLE`] and a last shorter
/// one; a time before the state's epoch leaves it unchanged. The ignition algorithm uses it as
/// IGNALG's integration of the state forward [SRC-01 `THE_LUNAR_LANDING.agc`].
pub fn coast(state: StateVector, to: Duration) -> StateVector {
    let mut s = state;
    let mut g = lunar_gravity(s.position);
    while s.epoch < to {
        let step = (to - s.epoch).min(CYCLE);
        let (position, velocity, g1) = average_g(&s, [0.0; 3], g, step.as_secs_f64());
        s = StateVector {
            position,
            velocity,
            epoch: s.epoch + step,
        };
        g = g1;
    }
    s
}

impl Navigation {
    /// Replaces the state vector, as an uplink does; pulses summed so far are dropped.
    pub fn load(&mut self, state: StateVector) {
        self.gravity = lunar_gravity(state.position);
        self.pulses = [0; 3];
        self.state = Some(state);
    }

    /// The state vector, if one is loaded, at its latest epoch.
    pub fn state_vector(&self) -> Option<StateVector> {
        self.state
    }

    /// Sets the LM mass, kg, as the crew does with V48 and N47; zero means unknown.
    pub fn set_mass(&mut self, mass: f64) {
        self.mass = mass.max(0.0);
    }

    /// The ascent configuration (APS-102): MASSMON with the ascent engine's exhaust velocity, and
    /// only once `burning` (on the surface the accelerometers feel the Moon's pull, not a burn).
    pub fn set_ascent(&mut self, burning: bool) {
        self.exhaust_velocity = APS_EXHAUST_VELOCITY;
        self.mass_monitor = burning;
    }

    /// The LM mass the computer knows, kg; zero when unknown.
    pub fn mass(&self) -> f64 {
        self.mass
    }

    /// The magnitude of the last cycle's velocity change from the accelerometers, m/s.
    pub fn delta_v(&self) -> f64 {
        self.delta_v
    }

    /// How many navigation cycles have run since the computer started.
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Moves the state vector's position by `delta`, m (the landing radar's position update);
    /// nothing without a state vector.
    pub fn correct_position(&mut self, delta: [f64; 3]) {
        if let Some(state) = &mut self.state {
            state.position = add(state.position, delta);
            self.gravity = lunar_gravity(state.position);
        }
    }

    /// The velocity at `clock`, stable-member axes, m/s: the last cycle's velocity, the
    /// accelerometer pulses summed since, and gravity over the time since its epoch (RODCOMP's
    /// extrapolation); `None` without a state vector.
    pub fn velocity_now(&self, clock: Duration) -> Option<[f64; 3]> {
        let state = self.state?;
        let dt = clock.saturating_sub(state.epoch).as_secs_f64();
        Some(std::array::from_fn(|i| {
            state.velocity[i] + self.pulses[i] as f64 * PULSE + self.gravity[i] * dt
        }))
    }

    /// The body-to-stable-member matrix of the latest gimbal angles.
    pub fn body_to_stable(&self) -> Matrix {
        self.attitude
    }

    /// One computer step ending at `clock`, with the IMU reading of that step: the attitude is
    /// refreshed; with a state vector, the pulses are summed and every cycle that has come due
    /// is run, otherwise they are discarded.
    pub fn step(&mut self, clock: Duration, imu: &Imu) {
        self.attitude = body_to_stable(&imu.cdu);
        let Some(mut state) = self.state else {
            return;
        };
        for (sum, p) in self.pulses.iter_mut().zip(imu.pipa) {
            *sum += i64::from(p);
        }
        while state.epoch + CYCLE <= clock {
            state = self.cycle(state);
        }
        self.state = Some(state);
    }

    /// One average-G cycle of [`CYCLE`] (CALCRVG), using the pulses summed so far.
    fn cycle(&mut self, state: StateVector) -> StateVector {
        let dt = CYCLE.as_secs_f64();
        let dv = self.pulses.map(|p| p as f64 * PULSE);
        self.pulses = [0; 3];
        // MASSMON: the mass the engine burned for this velocity change.
        self.delta_v = (dv[0] * dv[0] + dv[1] * dv[1] + dv[2] * dv[2]).sqrt();
        if self.mass_monitor {
            self.mass -= self.mass * self.delta_v / self.exhaust_velocity;
        }
        let (position, velocity, g1) = average_g(&state, dv, self.gravity, dt);
        self.gravity = g1;
        self.cycles += 1;
        StateVector {
            position,
            velocity,
            epoch: state.epoch + CYCLE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: Duration = Duration::from_millis(20);

    fn product(a: Matrix, b: Matrix) -> Matrix {
        let mut m = [[0.0; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..3).map(|k| a[i][k] * b[k][j]).sum();
            }
        }
        m
    }

    fn transpose(a: Matrix) -> Matrix {
        let mut m = [[0.0; 3]; 3];
        for (i, row) in a.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                m[j][i] = *v;
            }
        }
        m
    }

    /// The platform's version of T = X(outer)·Z(middle)·Y(inner), passive rotations.
    fn platform_t(inner: f64, middle: f64, outer: f64) -> Matrix {
        let (si, ci) = inner.sin_cos();
        let (sm, cm) = middle.sin_cos();
        let (so, co) = outer.sin_cos();
        let ay = [[ci, 0.0, -si], [0.0, 1.0, 0.0], [si, 0.0, ci]];
        let az = [[cm, sm, 0.0], [-sm, cm, 0.0], [0.0, 0.0, 1.0]];
        let ax = [[1.0, 0.0, 0.0], [0.0, co, so], [0.0, -so, co]];
        product(ax, product(az, ay))
    }

    fn worst(a: Matrix, b: Matrix) -> f64 {
        let mut w: f64 = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                w = w.max((a[i][j] - b[i][j]).abs());
            }
        }
        w
    }

    fn cdu(inner: f64, middle: f64, outer: f64) -> Cdu {
        Cdu {
            outer,
            inner,
            middle,
        }
    }

    #[test]
    fn zero_angles_give_the_identity() {
        // US1 scenario 1.
        assert_eq!(body_to_stable(&Cdu::default()), IDENTITY);
        assert_eq!(Navigation::default().body_to_stable(), IDENTITY);
    }

    #[test]
    fn the_matrix_is_the_inverse_of_the_flight_order() {
        // US1 scenario 2; research R4.
        for (i, m, o) in [
            (0.3, 0.2, -0.7),
            (-2.9, -1.2, 3.1),
            (1.0, 0.0, 0.0),
            (0.0, 0.5, 0.0),
        ] {
            let nb_sm = body_to_stable(&cdu(i, m, o));
            assert!(worst(nb_sm, transpose(platform_t(i, m, o))) < 1e-15);
            // Orthonormal: Mᵀ M = I.
            assert!(worst(product(transpose(nb_sm), nb_sm), IDENTITY) < 1e-15);
        }
    }

    #[test]
    fn the_attitude_follows_every_step() {
        // US1 scenario 3: refreshed even with no state vector.
        let mut nav = Navigation::default();
        for k in 1..=5 {
            let imu = Imu {
                cdu: cdu(0.1 * f64::from(k), 0.0, 0.0),
                pipa: [3, 0, 0],
            };
            nav.step(STEP * k, &imu);
            assert_eq!(nav.body_to_stable(), body_to_stable(&imu.cdu));
        }
        // FR-007: no state vector, no navigation.
        assert_eq!(nav.state_vector(), None);
        assert_eq!(nav.pulses, [0; 3]);
    }

    #[test]
    fn coasting_is_the_cycle_without_pulses() {
        let s = orbit();
        let mut nav = Navigation::default();
        nav.load(s);
        fly(&mut nav, 0, 300, [0; 3]);
        assert_eq!(nav.cycles(), 3);
        assert_eq!(
            coast(s, Duration::from_secs(6)),
            nav.state_vector().unwrap()
        );
        // A last shorter step, and no step backwards.
        let c = coast(s, Duration::from_millis(2_500));
        assert_eq!(c.epoch, Duration::from_millis(2_500));
        close(coast(coast(s, CYCLE), Duration::from_millis(2_500)), c);
        assert_eq!(coast(c, Duration::from_secs(1)), c);
    }

    #[test]
    fn the_position_can_be_corrected() {
        let mut nav = Navigation::default();
        nav.correct_position([1.0, 0.0, 0.0]);
        assert_eq!(nav.state_vector(), None);
        nav.load(orbit());
        nav.correct_position([0.0, 0.0, -5.0]);
        let p = nav.state_vector().unwrap().position;
        assert_eq!(p, [orbit().position[0], 0.0, -5.0]);
        assert_eq!(nav.gravity, lunar_gravity(p));
    }

    fn orbit() -> StateVector {
        let r = 1_738_000.0 + 15_000.0;
        StateVector {
            position: [r, 0.0, 0.0],
            velocity: [0.0, 0.0, (MU_MOON / r).sqrt()],
            epoch: Duration::ZERO,
        }
    }

    /// Steps `nav` from `from` to `to` (exclusive start), `pipa` pulses each step.
    fn fly(nav: &mut Navigation, from: u32, to: u32, pipa: [i32; 3]) {
        for k in from + 1..=to {
            let imu = Imu {
                pipa,
                ..Imu::default()
            };
            nav.step(STEP * k, &imu);
        }
    }

    /// The CALCRVG step, written out with the platform's arithmetic for comparison.
    fn calcrvg(s: StateVector, dv: Vector) -> StateVector {
        let dt = 2.0;
        let g = |p: Vector| {
            let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            p.map(|c| -MU_MOON * c / (r * r * r))
        };
        let g0 = g(s.position);
        let r1: Vector = std::array::from_fn(|i| {
            s.position[i] + dt * (s.velocity[i] + (dv[i] + g0[i] * dt) / 2.0)
        });
        let g1 = g(r1);
        let v1 = std::array::from_fn(|i| s.velocity[i] + dv[i] + dt * (g0[i] + g1[i]) / 2.0);
        StateVector {
            position: r1,
            velocity: v1,
            epoch: s.epoch + CYCLE,
        }
    }

    fn close(a: StateVector, b: StateVector) {
        assert_eq!(a.epoch, b.epoch);
        for i in 0..3 {
            assert!((a.position[i] - b.position[i]).abs() < 1e-6, "{a:?} {b:?}");
            assert!((a.velocity[i] - b.velocity[i]).abs() < 1e-9, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_cycle_of_gravity_alone() {
        // US2 scenario 2: nothing until 2 s, then exactly one cycle.
        let mut nav = Navigation::default();
        nav.load(orbit());
        fly(&mut nav, 0, 99, [0; 3]);
        assert_eq!(nav.state_vector(), Some(orbit()));
        fly(&mut nav, 99, 100, [0; 3]);
        close(nav.state_vector().unwrap(), calcrvg(orbit(), [0.0; 3]));
    }

    #[test]
    fn the_velocity_now_adds_the_pulses_and_gravity_since_the_cycle() {
        let mut nav = Navigation::default();
        assert_eq!(nav.velocity_now(Duration::ZERO), None);
        nav.load(orbit());
        // 50 steps (1 s) of 2 pulses on X: +1 m/s, and 1 s of gravity.
        fly(&mut nav, 0, 50, [2, 0, 0]);
        let v = nav.velocity_now(STEP * 50).unwrap();
        let g = lunar_gravity(orbit().position);
        let want = [g[0] + 1.0, 0.0, orbit().velocity[2]];
        for i in 0..3 {
            assert!((v[i] - want[i]).abs() < 1e-12, "{v:?} {want:?}");
        }
    }

    #[test]
    fn pulses_enter_the_velocity_change() {
        // US2 scenario 3: 4 pulses a step on X, −1 on Z: Δv = (4, 0, −1) m/s over 100 steps.
        let mut nav = Navigation::default();
        nav.load(orbit());
        fly(&mut nav, 0, 100, [4, 0, -1]);
        close(
            nav.state_vector().unwrap(),
            calcrvg(orbit(), [4.0, 0.0, -1.0]),
        );
        assert_eq!(nav.pulses, [0; 3]);
    }

    #[test]
    fn an_earlier_epoch_catches_up_and_a_later_one_waits() {
        // US2 scenarios 4 and 5.
        let mut nav = Navigation::default();
        fly(&mut nav, 0, 300, [0; 3]);
        nav.load(orbit());
        fly(&mut nav, 300, 301, [5, 0, 0]);
        let three = calcrvg(
            calcrvg(calcrvg(orbit(), [0.05, 0.0, 0.0]), [0.0; 3]),
            [0.0; 3],
        );
        close(nav.state_vector().unwrap(), three);

        let later = StateVector {
            epoch: Duration::from_secs(10),
            ..orbit()
        };
        nav.load(later);
        fly(&mut nav, 301, 599, [1, 1, 1]);
        assert_eq!(nav.state_vector(), Some(later));
        fly(&mut nav, 599, 600, [0; 3]);
        let sv = nav.state_vector().unwrap();
        assert_eq!(sv.epoch, Duration::from_secs(12));
    }

    #[test]
    fn the_mass_drops_with_the_velocity_gained() {
        // APS-110 US3 scenario 3 (MASSMON).
        let mut nav = Navigation::default();
        assert_eq!(nav.mass(), 0.0);
        nav.set_mass(-5.0);
        assert_eq!(nav.mass(), 0.0);
        nav.set_mass(15_000.0);
        nav.load(orbit());
        fly(&mut nav, 0, 100, [3, 4, 0]);
        // |Δv| = 5 m/s over the cycle.
        assert!((nav.delta_v() - 5.0).abs() < 1e-12);
        let expected = 15_000.0 * (1.0 - 5.0 / DPS_EXHAUST_VELOCITY);
        assert!((nav.mass() - expected).abs() < 1e-9, "{}", nav.mass());
        fly(&mut nav, 100, 200, [0; 3]);
        assert_eq!(nav.delta_v(), 0.0);
        assert!((nav.mass() - expected).abs() < 1e-9);
    }

    #[test]
    fn reloading_drops_the_pulses() {
        // Edge case: a new state vector mid-flight.
        let mut nav = Navigation::default();
        nav.load(orbit());
        fly(&mut nav, 0, 50, [2, 0, 0]);
        nav.load(orbit());
        assert_eq!(nav.pulses, [0; 3]);
        assert_eq!(nav.gravity, lunar_gravity(orbit().position));
    }

    #[test]
    fn gravity_is_central_and_zero_at_the_centre() {
        assert_eq!(lunar_gravity([0.0; 3]), [0.0; 3]);
        let g = lunar_gravity([0.0, 2.0e6, 0.0]);
        assert_eq!(g[0], 0.0);
        assert!((g[1] + MU_MOON / 4.0e12).abs() < 1e-15);
    }

    #[test]
    fn a_cycle_is_pinned() {
        let mut nav = Navigation::default();
        nav.load(orbit());
        fly(&mut nav, 0, 100, [3, -2, 1]);
        let sv = nav.state_vector().unwrap();
        let m = body_to_stable(&cdu(0.4, -0.3, 1.2));
        let bits = [
            sv.position[0],
            sv.position[2],
            sv.velocity[0],
            sv.velocity[2],
            m[1][2],
        ]
        .map(f64::to_bits);
        assert_eq!(
            bits,
            [
                0x413a_bfa7_cf23_7d61,
                0x40aa_2372_2855_1099,
                0xbfc8_6dfb_1943_f2c0,
                0x409a_256f_0a1c_04ca,
                0xbfec_7e3f_19c5_0ae6,
            ],
            "{bits:x?}"
        );
    }
}
