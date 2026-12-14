//! Force models and the fixed-step fourth-order Runge–Kutta integrator.
//!
//! A [`Model`] says how the state changes at a given time: the inertial acceleration, the body
//! angular acceleration, the torque about the centre of gravity and the flow of each propellant.
//! Two models side by side, `(A, B)`, are a model too: their effects add. The torque turns into
//! angular acceleration only through [`crate::attitude::RigidBody`]. Position and attitude follow from the
//! state's own velocity and angular rates. [`rk4`] advances a state over one step.
//!
//! A model is evaluated four times per step and must be a pure function of its arguments: random
//! draws happen once per step, outside the integrator.

use std::{ops::Add, time::Duration};

use apollosim_agc::io::Commands;

use crate::{
    math::{Quat, Vec3},
    state::{Masses, State},
};

/// How fast the state changes, as a [`Model`] reports it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Derivative {
    /// Acceleration in m/s², in the inertial frame.
    pub acceleration: Vec3,
    /// Angular acceleration about the body axes, in rad/s².
    pub angular_acceleration: Vec3,
    /// Torque about the centre of gravity, body axes, in N·m. The integrator ignores it:
    /// [`crate::attitude::RigidBody`] turns it into angular acceleration.
    pub torque: Vec3,
    /// Mass flow of each part, in kg/s; negative drains.
    pub flow: Masses,
}

/// Field by field.
impl Add for Derivative {
    type Output = Derivative;

    fn add(self, o: Derivative) -> Derivative {
        Derivative {
            acceleration: self.acceleration + o.acceleration,
            angular_acceleration: self.angular_acceleration + o.angular_acceleration,
            torque: self.torque + o.torque,
            flow: self.flow.add_scaled(o.flow, 1.0),
        }
    }
}

/// The forces acting on the vehicle.
pub trait Model {
    /// The rates of change at mission elapsed time `met` for `state`.
    fn derivative(&self, met: Duration, state: &State) -> Derivative;

    /// Called once per step, before the integration, with the step length, the state at its
    /// start and the computer's latest commands: the place for discrete changes (valves, throttle
    /// travel, gimbal drive) that must stay constant over the four integrator stages. Does
    /// nothing by default.
    fn advance(&mut self, dt: Duration, state: &State, commands: &Commands) {
        let _ = (dt, state, commands);
    }

    /// The gravitational acceleration this model includes in [`Derivative::acceleration`] for
    /// `state`, m/s², inertial: what the accelerometers cannot feel. None by default.
    fn gravity(&self, state: &State) -> Vec3 {
        let _ = state;
        Vec3::ZERO
    }
}

/// Two models acting together: their derivatives add, and each receives the commands every step,
/// the first one first.
impl<A: Model, B: Model> Model for (A, B) {
    fn derivative(&self, met: Duration, state: &State) -> Derivative {
        self.0.derivative(met, state) + self.1.derivative(met, state)
    }

    fn advance(&mut self, dt: Duration, state: &State, commands: &Commands) {
        self.0.advance(dt, state, commands);
        self.1.advance(dt, state, commands);
    }

    fn gravity(&self, state: &State) -> Vec3 {
        self.0.gravity(state) + self.1.gravity(state)
    }
}

/// No force, no torque, no flow: the vehicle drifts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Coast;

impl Model for Coast {
    fn derivative(&self, _met: Duration, _state: &State) -> Derivative {
        Derivative::default()
    }
}

/// Advances `state`, valid at `met`, by `dt` with the classic fourth-order Runge–Kutta method.
///
/// The attitude is renormalised and the propellant masses clamped at zero afterwards. Only exactly
/// rounded `f64` operations are used, so the result is the same on every platform.
pub fn rk4<M: Model + ?Sized>(model: &M, met: Duration, state: &State, dt: Duration) -> State {
    let h = dt.as_secs_f64();
    let mid = met + dt / 2;
    let k1 = Rates::at(model, met, state);
    let k2 = Rates::at(model, mid, &advance(state, &k1, h / 2.0));
    let k3 = Rates::at(model, mid, &advance(state, &k2, h / 2.0));
    let k4 = Rates::at(model, met + dt, &advance(state, &k3, h));
    let sum = k1.plus(&k2.twice()).plus(&k3.twice()).plus(&k4);
    let next = advance(state, &sum, h / 6.0);
    State {
        attitude: next.attitude.normalized(),
        masses: next.masses.clamped(),
        ..next
    }
}

/// The time derivative of every field of a [`State`].
struct Rates {
    position: Vec3,
    velocity: Vec3,
    attitude: Quat,
    rates: Vec3,
    masses: Masses,
}

impl Rates {
    fn at<M: Model + ?Sized>(model: &M, met: Duration, state: &State) -> Rates {
        let d = model.derivative(met, state);
        Rates {
            position: state.velocity,
            velocity: d.acceleration,
            attitude: state.attitude.derivative(state.rates),
            rates: d.angular_acceleration,
            masses: d.flow,
        }
    }

    fn plus(&self, o: &Rates) -> Rates {
        Rates {
            position: self.position + o.position,
            velocity: self.velocity + o.velocity,
            attitude: self.attitude.add_scaled(o.attitude, 1.0),
            rates: self.rates + o.rates,
            masses: self.masses.add_scaled(o.masses, 1.0),
        }
    }

    fn twice(&self) -> Rates {
        self.plus(self)
    }
}

/// `state + k·rates`, field by field.
fn advance(state: &State, rates: &Rates, k: f64) -> State {
    State {
        position: state.position + rates.position * k,
        velocity: state.velocity + rates.velocity * k,
        attitude: state.attitude.add_scaled(rates.attitude, k),
        rates: state.rates + rates.rates * k,
        masses: state.masses.add_scaled(rates.masses, k),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: Duration = Duration::from_millis(20);

    /// A constant derivative.
    struct Constant(Derivative);

    impl Model for Constant {
        fn derivative(&self, _met: Duration, _state: &State) -> Derivative {
            self.0
        }
    }

    /// x'' = −x on the X axis.
    struct Oscillator;

    impl Model for Oscillator {
        fn derivative(&self, _met: Duration, state: &State) -> Derivative {
            Derivative {
                acceleration: Vec3::new(-state.position.x, 0.0, 0.0),
                ..Derivative::default()
            }
        }
    }

    fn run<M: Model>(model: &M, mut state: State, dt: Duration, steps: u32) -> State {
        let mut met = Duration::ZERO;
        for _ in 0..steps {
            state = rk4(model, met, &state, dt);
            met += dt;
        }
        state
    }

    /// Counts its advances.
    #[derive(Default)]
    struct Counter(u32);

    impl Model for Counter {
        fn derivative(&self, _met: Duration, _state: &State) -> Derivative {
            Derivative {
                torque: Vec3::new(1.0, 2.0, 3.0),
                ..Derivative::default()
            }
        }

        fn advance(&mut self, _dt: Duration, _state: &State, _commands: &Commands) {
            self.0 += 1;
        }
    }

    #[test]
    fn derivatives_add_field_by_field() {
        let a = Derivative {
            acceleration: Vec3::new(1.0, 0.0, 0.0),
            angular_acceleration: Vec3::new(0.0, 1.0, 0.0),
            torque: Vec3::new(0.0, 0.0, 1.0),
            flow: Masses {
                descent: -1.0,
                rcs: [-0.5, 0.0],
                ..Masses::default()
            },
        };
        let b = Derivative {
            acceleration: Vec3::new(2.0, 0.0, 0.0),
            torque: Vec3::new(0.0, 0.0, 3.0),
            flow: Masses {
                rcs: [0.0, -0.25],
                ..Masses::default()
            },
            ..Derivative::default()
        };
        let sum = a + b;
        assert_eq!(sum.acceleration, Vec3::new(3.0, 0.0, 0.0));
        assert_eq!(sum.angular_acceleration, Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(sum.torque, Vec3::new(0.0, 0.0, 4.0));
        assert_eq!(sum.flow.descent, -1.0);
        assert_eq!(sum.flow.rcs, [-0.5, -0.25]);
    }

    #[test]
    fn two_models_add_and_both_advance() {
        // FR-009
        let mut pair = (Counter::default(), Counter::default());
        let d = pair.derivative(Duration::ZERO, &State::default());
        assert_eq!(d.torque, Vec3::new(2.0, 4.0, 6.0));
        pair.advance(STEP, &State::default(), &Commands::default());
        pair.advance(STEP, &State::default(), &Commands::default());
        assert_eq!((pair.0.0, pair.1.0), (2, 2));
        assert_eq!(pair.gravity(&State::default()), Vec3::ZERO);
        let coast = (Coast, Coast);
        assert_eq!(
            coast.derivative(Duration::ZERO, &State::default()),
            Derivative::default()
        );
    }

    #[test]
    fn the_integrator_ignores_the_torque() {
        let end = run(&Counter::default(), State::default(), STEP, 50);
        assert_eq!(end.rates, Vec3::ZERO);
    }

    #[test]
    fn a_constant_acceleration_is_integrated_exactly() {
        let a = Vec3::new(1.5, -2.0, 0.25);
        let start = State {
            position: Vec3::new(100.0, 50.0, -20.0),
            velocity: Vec3::new(3.0, 0.0, -1.0),
            ..State::default()
        };
        let model = Constant(Derivative {
            acceleration: a,
            ..Derivative::default()
        });
        let end = run(&model, start, STEP, 500); // 10 s
        let t = 10.0;
        let position = start.position + start.velocity * t + a * (0.5 * t * t);
        let velocity = start.velocity + a * t;
        assert!((end.position - position).norm() < 1e-11, "{end:?}");
        assert!((end.velocity - velocity).norm() < 1e-12, "{end:?}");
    }

    #[test]
    fn the_oscillator_error_shows_fourth_order() {
        let start = State {
            position: Vec3::new(1.0, 0.0, 0.0),
            ..State::default()
        };
        let error = |ms: u64, steps: u32| {
            let end = run(&Oscillator, start, Duration::from_millis(ms), steps);
            (end.position.x - 10.0_f64.cos()).abs()
        };
        let coarse = error(40, 250);
        let fine = error(20, 500);
        let ratio = coarse / fine;
        assert!((14.0..18.0).contains(&ratio), "{coarse} / {fine} = {ratio}");
    }

    #[test]
    fn a_constant_spin_matches_the_exact_rotation() {
        let w = 0.1;
        let start = State {
            rates: Vec3::new(0.0, 0.0, w),
            ..State::default()
        };
        let end = run(&Coast, start, STEP, 500); // 10 s, 1 rad
        let half = w * 10.0 / 2.0;
        let exact = Quat::new(half.cos(), 0.0, 0.0, half.sin());
        let q = end.attitude;
        let diff =
            ((q.w - exact.w).powi(2) + q.x.powi(2) + q.y.powi(2) + (q.z - exact.z).powi(2)).sqrt();
        assert!(diff < 1e-9, "{q:?} vs {exact:?}");
        assert!((q.norm() - 1.0).abs() < 1e-12);
        assert_eq!(end.rates, start.rates);
    }

    #[test]
    fn a_constant_flow_drains_and_stops_at_zero() {
        let start = State {
            masses: Masses {
                dry: 4000.0,
                descent: 10.0,
                ascent: 2000.0,
                rcs: [120.0, 80.0],
            },
            ..State::default()
        };
        let model = Constant(Derivative {
            flow: Masses {
                descent: -2.0,
                ..Masses::default()
            },
            ..Derivative::default()
        });
        let half = run(&model, start, STEP, 125); // 2.5 s
        assert!(
            (half.masses.descent - 5.0).abs() < 1e-12,
            "{:?}",
            half.masses
        );
        let end = run(&model, start, STEP, 400); // 8 s: would be −6 kg
        assert_eq!(end.masses.descent, 0.0);
        assert_eq!(
            (end.masses.dry, end.masses.ascent, end.masses.rcs),
            (4000.0, 2000.0, [120.0, 80.0])
        );
    }

    #[test]
    fn coasting_keeps_velocity_rates_and_masses() {
        let start = State {
            position: Vec3::new(1_737_000.0, 0.0, 15_000.0),
            velocity: Vec3::new(0.0, 1_600.0, -10.0),
            attitude: Quat::new(1.0, 2.0, 2.0, 4.0).normalized(),
            rates: Vec3::ZERO,
            masses: Masses {
                dry: 4000.0,
                descent: 8000.0,
                ascent: 2300.0,
                rcs: [140.0, 140.0],
            },
        };
        let end = run(&Coast, start, STEP, 50);
        assert_eq!(end.velocity, start.velocity);
        assert_eq!(end.rates, start.rates);
        assert_eq!(end.masses, start.masses);
        assert!((end.position - (start.position + start.velocity * 1.0)).norm() < 1e-9);
        let q = end.attitude;
        let s = start.attitude;
        assert!(
            (q.w - s.w).abs() + (q.x - s.x).abs() + (q.y - s.y).abs() + (q.z - s.z).abs() < 1e-15
        );
    }

    #[test]
    fn the_model_sees_the_stage_times() {
        use std::cell::RefCell;
        struct Times(RefCell<Vec<Duration>>);
        impl Model for Times {
            fn derivative(&self, met: Duration, _state: &State) -> Derivative {
                self.0.borrow_mut().push(met);
                Derivative::default()
            }
        }
        let model = Times(RefCell::new(Vec::new()));
        rk4(&model, Duration::from_secs(1), &State::default(), STEP);
        let ms: Vec<u128> = model.0.borrow().iter().map(Duration::as_millis).collect();
        assert_eq!(ms, [1000, 1010, 1010, 1020]);
    }
}
