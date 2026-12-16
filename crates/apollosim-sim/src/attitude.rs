//! Attitude dynamics: the vehicle turns as a rigid body whose inertia follows its mass.
//!
//! [`RigidBody`] wraps any force model and turns the torque it reports about the centre of gravity
//! into angular acceleration with Euler's equations, gyroscopic coupling included:
//! ω̇ = I⁻¹(τ − ω × Iω).
//!
//! The inertia comes from the flight software's own model of the LM. The computer estimates the
//! angular acceleration one jet gives about each axis from the vehicle mass, with curve fits of
//! the form 1JACC = A/(mass + C) + B for the descent configuration [SRC-01
//! `AOSTASK_AND_AOSJOB.agc`, `INERCONA`, `INERCONB`, `INERCONC`]. The inertia is the one-jet torque
//! the computer assumes, 550 ft·lbf [SRC-01 `TORKJET1`], over that acceleration, so a jet turns the
//! simulated LM exactly as fast as the computer expects. The mass is held within the computer's
//! descent range [SRC-01 `LODESCNT`, `HIDESCNT`; SRC-26 `HIASCENT`].
//!
//! Once staged (APS-102) the ascent fits and the computer's ascent range [SRC-01 `LOASCENT`;
//! SRC-26 `HIASCENT`] take over.
//!
//! Simplifications: principal axes along the body axes (products of inertia neglected); the rate
//! of change of the inertia neglected. The LM-5 mass properties (SRC-17) are not checked yet.

use std::{f64::consts::FRAC_PI_4, time::Duration};

use apollosim_agc::io::Commands;

use crate::{
    dynamics::{Derivative, Model},
    math::Vec3,
    state::State,
};

/// The torque of one jet the computer assumes, 550 ft·lbf, in N·m [SRC-01 `TORKJET1`].
pub const ONE_JET_TORQUE: f64 = 550.0 * 0.3048 * 4.448_221_615_260_5;
/// The lowest LM mass of the computer's descent range, kg: the descent stage alone (`LODESCNT`,
/// 1,750 kg) plus the heaviest ascent stage (`HIASCENT`, 5,023.6 kg) [SRC-01; SRC-26].
pub const MASS_MIN: f64 = 1_750.0 + 5_023.6;
/// The highest LM mass of the computer's descent range, kg (`HIDESCNT`) [SRC-01].
pub const MASS_MAX: f64 = 15_300.0;

/// 2¹⁶ kg, the computer's mass scale.
const MASS_SCALE: f64 = 65_536.0;

/// The descent fits (A, B, C) for P, Q and R, as the computer scales them: A at π/4 rad/s² ·
/// 2¹⁶ kg, B at π/4 rad/s², C at 2¹⁶ kg [SRC-01 `AOSTASK_AND_AOSJOB.agc`, `INERCONA/B/C`].
const FITS: [(f64, f64, f64); 3] = [
    (0.005_934_767_4, 0.002_989, 0.008_721),
    (0.001_497_926_4, 0.018_791, -0.068_163),
    (0.001_045_188_9, 0.021_345, -0.066_027),
];

/// The angular acceleration one jet gives about P (X), Q (Y) and R (Z), rad/s², for a vehicle of
/// `mass` kilograms held within [`MASS_MIN`]..=[`MASS_MAX`]: the computer's 1JACC.
pub fn one_jet_acceleration(mass: f64) -> Vec3 {
    jet_acceleration(&FITS, mass.clamp(MASS_MIN, MASS_MAX))
}

/// The lowest ascent-stage mass of the computer's ascent range, kg (`LOASCENT`) [SRC-01].
pub const ASCENT_MASS_MIN: f64 = 2_200.0;
/// The highest, kg: the ascent stage after staging (`HIASCENT`, pad load) [SRC-26].
pub const ASCENT_MASS_MAX: f64 = 5_023.6;

/// The ascent fits (A, B, C) for P, Q and R, scaled as [`FITS`] [SRC-01 `AOSTASK_AND_AOSJOB.agc`,
/// `INERCONA/B/C`, ascent].
const ASCENT_FITS: [(f64, f64, f64); 3] = [
    (0.006_544_385_2, 0.000_032, -0.006_923),
    (0.003_578_435_4, 0.162_862, 0.002_588),
    (0.005_694_663_1, 0.009_312, -0.023_608),
];

/// [`one_jet_acceleration`] for the ascent stage alone, its mass held within
/// [`ASCENT_MASS_MIN`]..=[`ASCENT_MASS_MAX`].
pub fn ascent_one_jet_acceleration(mass: f64) -> Vec3 {
    jet_acceleration(&ASCENT_FITS, mass.clamp(ASCENT_MASS_MIN, ASCENT_MASS_MAX))
}

fn jet_acceleration(fits: &[(f64, f64, f64); 3], m: f64) -> Vec3 {
    let [p, q, r] = fits.map(|(a, b, c)| FRAC_PI_4 * (a * MASS_SCALE / (m + c * MASS_SCALE) + b));
    Vec3::new(p, q, r)
}

/// The principal moments of inertia about X, Y and Z, kg·m², for a vehicle of `mass` kilograms.
pub fn inertia(mass: f64) -> Vec3 {
    moments(one_jet_acceleration(mass))
}

/// [`inertia`] for the ascent stage alone.
pub fn ascent_inertia(mass: f64) -> Vec3 {
    moments(ascent_one_jet_acceleration(mass))
}

fn moments(j: Vec3) -> Vec3 {
    Vec3::new(
        ONE_JET_TORQUE / j.x,
        ONE_JET_TORQUE / j.y,
        ONE_JET_TORQUE / j.z,
    )
}

/// A force model whose torque turns the vehicle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigidBody<M> {
    inner: M,
    staged: bool,
}

impl<M> RigidBody<M> {
    /// `inner`, its torque turning the vehicle.
    pub fn new(inner: M) -> Self {
        RigidBody {
            inner,
            staged: false,
        }
    }

    /// Takes the ascent stage's inertia from now on (APS-102).
    pub fn set_staged(&mut self, staged: bool) {
        self.staged = staged;
    }

    /// The model whose torque turns the vehicle.
    pub fn inner(&self) -> &M {
        &self.inner
    }

    /// The model whose torque turns the vehicle, to change its inputs between steps.
    pub fn inner_mut(&mut self) -> &mut M {
        &mut self.inner
    }
}

impl<M: Model> Model for RigidBody<M> {
    fn derivative(&self, met: Duration, state: &State) -> Derivative {
        let d = self.inner.derivative(met, state);
        let mass = state.masses.total();
        if mass <= 0.0 {
            return d;
        }
        let i = if self.staged {
            ascent_inertia(mass)
        } else {
            inertia(mass)
        };
        let w = state.rates;
        let momentum = Vec3::new(i.x * w.x, i.y * w.y, i.z * w.z);
        let net = d.torque - w.cross(momentum);
        Derivative {
            angular_acceleration: d.angular_acceleration
                + Vec3::new(net.x / i.x, net.y / i.y, net.z / i.z),
            ..d
        }
    }

    fn advance(&mut self, dt: Duration, state: &State, commands: &Commands) {
        self.inner.advance(dt, state, commands);
    }

    fn gravity(&self, state: &State) -> Vec3 {
        self.inner.gravity(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dps::Dps,
        dynamics::{Coast, rk4},
        rcs::{self, Rcs},
        state::{MassLayout, Masses},
        time::STEP,
    };
    use apollosim_agc::io::{Engine, Jets};

    /// A vehicle of `mass` kilograms, its RCS full, its centre of gravity at the quads' centre.
    fn vehicle(mass: f64) -> (State, MassLayout) {
        let rcs = Rcs::loaded();
        let state = State {
            masses: Masses {
                dry: mass - rcs[0] - rcs[1],
                rcs,
                ..Masses::default()
            },
            ..State::default()
        };
        let at = Vec3::new(rcs::QUAD_HEIGHT, 0.0, 0.0);
        let layout = MassLayout {
            dry: at,
            descent: at,
            ascent: at,
            rcs: at,
        };
        (state, layout)
    }

    fn jets(numbers: &[u8]) -> Commands {
        Commands {
            jets: numbers.iter().fold(Jets::NONE, |j, &n| j.with(n)),
            ..Commands::default()
        }
    }

    fn accelerate(mass: f64, numbers: &[u8]) -> Vec3 {
        let (state, layout) = vehicle(mass);
        let mut body = RigidBody::new(Rcs::default());
        body.inner_mut().set_layout(layout);
        body.advance(STEP, &state, &jets(numbers));
        body.derivative(Duration::ZERO, &state).angular_acceleration
    }

    fn run<M: Model>(model: &M, mut state: State, steps: u32) -> State {
        let mut met = Duration::ZERO;
        for _ in 0..steps {
            state = rk4(model, met, &state, STEP);
            met += STEP;
        }
        state
    }

    #[test]
    fn the_fits_give_the_expected_figures() {
        // A full LM turns at about 1.25°/s² per jet; a light one at 2.2–2.8°/s².
        let full = one_jet_acceleration(15_000.0) * (180.0 / std::f64::consts::PI);
        for a in [full.x, full.y, full.z] {
            assert!((1.2..1.3).contains(&a), "{full:?}");
        }
        let light = one_jet_acceleration(MASS_MIN) * (180.0 / std::f64::consts::PI);
        for a in [light.x, light.y, light.z] {
            assert!((2.2..2.8).contains(&a), "{light:?}");
        }
        let i = inertia(15_300.0);
        for moment in [i.x, i.y, i.z] {
            assert!((34_000.0..35_000.0).contains(&moment), "{i:?}");
        }
    }

    #[test]
    fn one_jet_turns_the_lm_as_the_computer_expects() {
        // SC-002: jet 4 (A4R) is a pure +P torque, jet 13 (A1U) −Q −R.
        for mass in [MASS_MIN, 8_000.0, 10_000.0, 12_500.0, MASS_MAX] {
            let j = one_jet_acceleration(mass);
            let p = accelerate(mass, &[4]);
            assert!((p.x / j.x - 1.0).abs() < 1e-3, "{mass}: {p:?} vs {j:?}");
            assert!(p.y.abs() < 1e-12 && p.z.abs() < 1e-12);
            let qr = accelerate(mass, &[13]);
            assert!((qr.y / -j.y - 1.0).abs() < 1e-3, "{mass}: {qr:?}");
            assert!((qr.z / -j.z - 1.0).abs() < 1e-3, "{mass}: {qr:?}");
        }
    }

    #[test]
    fn a_lighter_lm_turns_faster() {
        // US3 scenario 2.
        let heavy = accelerate(15_000.0, &[4, 7, 12, 15]);
        let light = accelerate(9_000.0, &[4, 7, 12, 15]);
        assert!(light.x > heavy.x && heavy.x > 0.0);
    }

    #[test]
    fn the_mass_is_held_within_the_descent_range() {
        // US3 scenario 6.
        assert_eq!(inertia(1_000.0), inertia(MASS_MIN));
        assert_eq!(inertia(20_000.0), inertia(MASS_MAX));
        assert_ne!(inertia(10_000.0), inertia(MASS_MIN));
    }

    #[test]
    fn a_spin_about_one_axis_keeps_its_rate() {
        // US3 scenario 3: 0.1 rad/s about Z for 10 s turns the attitude by 1 rad.
        let (mut state, _) = vehicle(12_000.0);
        state.rates = Vec3::new(0.0, 0.0, 0.1);
        let end = run(&RigidBody::new(Coast), state, 500);
        assert_eq!(end.rates, state.rates);
        let exact = 0.5_f64;
        assert!(
            (end.attitude.w - exact.cos()).abs() < 1e-9,
            "{:?}",
            end.attitude
        );
        assert!(
            (end.attitude.z - exact.sin()).abs() < 1e-9,
            "{:?}",
            end.attitude
        );
    }

    #[test]
    fn a_free_tumble_keeps_its_energy_and_momentum() {
        // SC-004: 100 s of torque-free motion about two axes.
        let mass = 10_000.0;
        let (mut state, _) = vehicle(mass);
        state.rates = Vec3::new(0.1, 0.05, 0.0);
        let i = inertia(mass);
        let energy = |w: Vec3| 0.5 * (i.x * w.x * w.x + i.y * w.y * w.y + i.z * w.z * w.z);
        let momentum = |w: Vec3| Vec3::new(i.x * w.x, i.y * w.y, i.z * w.z).norm();
        let end = run(&RigidBody::new(Coast), state, 5_000);
        let (e0, e1) = (energy(state.rates), energy(end.rates));
        let (h0, h1) = (momentum(state.rates), momentum(end.rates));
        assert!(((e1 - e0) / e0).abs() < 1e-6, "{e0} → {e1}");
        assert!(((h1 - h0) / h0).abs() < 1e-6, "{h0} → {h1}");
        assert!(end.rates.z.abs() > 1e-4, "the axes exchange rates");
    }

    #[test]
    fn the_descent_engine_turns_the_lm_off_its_centre_of_gravity() {
        // US3 scenario 5.
        let masses = Masses {
            dry: 4_100.0,
            ascent: 2_350.0,
            rcs: Rcs::loaded(),
            ..Dps::loaded()
        };
        let state = State {
            masses,
            ..State::default()
        };
        let burn = |layout: MassLayout| {
            let mut dps = Dps::default();
            dps.set_auto_trim(false);
            dps.set_layout(layout);
            let mut body = RigidBody::new(dps);
            let on = Commands {
                engine: Engine::On,
                thrust: 0.4,
                ..Commands::default()
            };
            let mut s = state;
            let mut met = Duration::ZERO;
            for _ in 0..100 {
                body.advance(STEP, &s, &on);
                s = rk4(&body, met, &s, STEP);
                met += STEP;
            }
            s.rates
        };
        let off_axis = burn(MassLayout::default());
        assert!(off_axis.norm() > 1e-4, "{off_axis:?}");
        let axis = Vec3::new(2.0, 0.0, 0.0);
        let on_axis = burn(MassLayout {
            dry: axis,
            descent: axis,
            ascent: axis,
            rcs: axis,
        });
        assert_eq!(on_axis, Vec3::ZERO);
    }

    #[test]
    fn a_massless_vehicle_does_not_turn() {
        let body = RigidBody::new(Coast);
        let still = State {
            rates: Vec3::new(0.1, 0.2, 0.3),
            ..State::default()
        };
        assert_eq!(
            body.derivative(Duration::ZERO, &still),
            Derivative::default()
        );
        assert_eq!(*body.inner(), Coast);
        // Gravity passes through the wrapper.
        let lm = RigidBody::new(crate::moon::Gravity::new(Coast));
        let above = State {
            position: Vec3::new(2.0e6, 0.0, 0.0),
            ..State::default()
        };
        assert_eq!(lm.gravity(&above), crate::moon::gravity(above.position));
    }

    #[test]
    fn the_ascent_stage_turns_faster_and_follows_its_own_fits() {
        // The ascent stage at lift-off, 4,888 kg: lighter, so each jet turns it faster.
        let a = ascent_one_jet_acceleration(4_888.0);
        let d = one_jet_acceleration(15_000.0);
        assert!(a.x > d.x && a.y > d.y && a.z > d.z, "{a:?} {d:?}");
        // Held within the ascent range.
        assert_eq!(
            ascent_one_jet_acceleration(10_000.0),
            ascent_one_jet_acceleration(ASCENT_MASS_MAX)
        );
        assert_eq!(
            ascent_one_jet_acceleration(1_000.0),
            ascent_one_jet_acceleration(ASCENT_MASS_MIN)
        );
        let i = ascent_inertia(4_000.0);
        assert!((i.y * ascent_one_jet_acceleration(4_000.0).y - ONE_JET_TORQUE).abs() < 1e-6);
        // A staged rigid body uses them.
        let state = State {
            masses: Masses {
                dry: 4_000.0,
                ..Masses::default()
            },
            ..State::default()
        };
        let torque = Spin(Vec3::new(0.0, 100.0, 0.0));
        let mut body = RigidBody::new(torque);
        let descent = body.derivative(Duration::ZERO, &state).angular_acceleration;
        body.set_staged(true);
        let ascent = body.derivative(Duration::ZERO, &state).angular_acceleration;
        assert!((ascent.y - 100.0 / i.y).abs() < 1e-12);
        assert!(ascent.y != descent.y);
    }

    /// A constant torque.
    struct Spin(Vec3);

    impl Model for Spin {
        fn derivative(&self, _met: Duration, _state: &State) -> Derivative {
            Derivative {
                torque: self.0,
                ..Derivative::default()
            }
        }
    }
}
