//! The Moon: its central gravity and the simulation frame.
//!
//! The simulation frame is Moon-centred and does not rotate. Its X axis goes through the landing
//! site, Z points downrange and Y cross-range, as in the guidance computer's landing-site frame.
//!
//! Simplification: the Moon's rotation is neglected. Over a 12-minute descent it would move the
//! surface by about 3 km and add 4.6 m/s at the equator; the computer and the world share the same
//! frame, so a landing stays consistent.

use std::time::Duration;

use apollosim_agc::io::Commands;

use crate::{
    dynamics::{Derivative, Model},
    math::Vec3,
    state::State,
};

/// Source: [SRC-01 CONTROLLED_CONSTANTS.agc, MUM] — the lunar gravitational parameter the flight
/// software used, 4.9027780 E8 m³/cs², in m³/s².
pub const MU: f64 = 4.902_778_0e12;

/// Source: [SRC-26 table LM5/4.5.1-1, RLS, addresses 2022–2027] — the radius of the landing site
/// loaded in LM-5's computer, |(1588471.994, 697547.4954, 21616.9998)| m. The landing site is at
/// `(LANDING_SITE_RADIUS, 0, 0)` in the simulation frame.
pub const LANDING_SITE_RADIUS: f64 = 1_735_016.737_308_750_6;

/// The Sun's elevation above the landing site's horizon at touchdown, in radians: 11.1°. Derived
/// from [SRC-08 §11: the Sun 14.5° to 16° high during the EVA, which began at 109:24 GET]: the Moon turns 360° per
/// synodic month (29.53 days), 0.508°/h, and touchdown came 6.6 h earlier, at 102:45:40.
pub const SUN_ELEVATION: f64 = 11.1 * std::f64::consts::PI / 180.0;

/// The unit vector toward the Sun at the landing site, in the simulation frame: up by
/// [`SUN_ELEVATION`], in the east, which is uprange (−Z) since Apollo 11 approached flying west.
///
/// Simplification: the Sun stands due east (the site lies 0.7° from the equator) and does not move
/// during a run.
pub fn sun() -> Vec3 {
    use apollosim_agc::trig::{cos, sin};
    Vec3::new(sin(SUN_ELEVATION), 0.0, -cos(SUN_ELEVATION))
}

/// The gravitational acceleration at `position`, in m/s²: −μ r/|r|³. Zero at the centre, where it
/// is undefined.
pub fn gravity(position: Vec3) -> Vec3 {
    let r = position.norm();
    if r == 0.0 {
        return Vec3::ZERO;
    }
    position * (-MU / (r * r * r))
}

/// A force model with the Moon's central gravity added.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gravity<M> {
    inner: M,
}

impl<M> Gravity<M> {
    /// `inner`, flown around the Moon.
    pub fn new(inner: M) -> Self {
        Gravity { inner }
    }

    /// The model gravity is added to.
    pub fn inner(&self) -> &M {
        &self.inner
    }

    /// The model gravity is added to, to change its inputs between steps.
    pub fn inner_mut(&mut self) -> &mut M {
        &mut self.inner
    }
}

impl<M: Model> Model for Gravity<M> {
    fn derivative(&self, met: Duration, state: &State) -> Derivative {
        let d = self.inner.derivative(met, state);
        Derivative {
            acceleration: d.acceleration + gravity(state.position),
            ..d
        }
    }

    fn advance(&mut self, dt: Duration, state: &State, commands: &Commands) {
        self.inner.advance(dt, state, commands);
    }

    fn gravity(&self, state: &State) -> Vec3 {
        self.inner.gravity(state) + gravity(state.position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_stands_low_in_the_east() {
        let s = sun();
        assert!((s.norm() - 1.0).abs() < 1e-15);
        // 11.1° above the horizon, uprange.
        assert!((s.x - 0.192_521).abs() < 1e-6, "{}", s.x);
        assert!(s.z < -0.98 && s.y == 0.0);
    }
    use crate::{
        dps::Dps,
        dynamics::{Coast, rk4},
        state::Masses,
        time::STEP,
    };
    use apollosim_agc::io::Engine;

    #[test]
    fn the_landing_site_radius_is_the_loaded_rls() {
        let rls = Vec3::new(1_588_471.994, 697_547.495_4, 21_616.999_8);
        assert!((rls.norm() - LANDING_SITE_RADIUS).abs() < 1e-6);
    }

    #[test]
    fn gravity_pulls_toward_the_centre_at_mu_over_r_squared() {
        let r = LANDING_SITE_RADIUS + 15_000.0;
        let g = gravity(Vec3::new(r, 0.0, 0.0));
        assert!((g.x + MU / (r * r)).abs() < 1e-12, "{g:?}");
        assert_eq!((g.y, g.z), (0.0, 0.0));
        assert!((g.norm() - 1.61).abs() < 0.01);
        assert_eq!(gravity(Vec3::ZERO), Vec3::ZERO);
    }

    #[test]
    fn a_circular_orbit_closes() {
        // SC-001: 15 km above the landing site, at the circular speed, for one period.
        let r = LANDING_SITE_RADIUS + 15_000.0;
        let v = (MU / r).sqrt();
        let start = State {
            position: Vec3::new(r, 0.0, 0.0),
            velocity: Vec3::new(0.0, 0.0, v),
            ..State::default()
        };
        let period = 2.0 * std::f64::consts::PI * r / v;
        let steps = (period / STEP.as_secs_f64()).round() as u64;
        let model = Gravity::new(Coast);
        let mut state = start;
        let mut met = Duration::ZERO;
        let mut worst: f64 = 0.0;
        for _ in 0..steps {
            state = rk4(&model, met, &state, STEP);
            met += STEP;
            worst = worst.max((state.position.norm() - r).abs());
        }
        assert!(worst < 1.0, "radius drifted by {worst} m");
        // The step grid misses the exact period by under a step: 1.6 km/s × 10 ms.
        let miss = (state.position - start.position).norm();
        assert!(miss < 20.0, "{miss} m from the start");
    }

    #[test]
    fn the_engine_and_gravity_add_up() {
        let state = State {
            position: Vec3::new(LANDING_SITE_RADIUS + 10_000.0, 0.0, 0.0),
            masses: Masses {
                dry: 4_000.0,
                ..Dps::loaded()
            },
            ..State::default()
        };
        let mut model = Gravity::new(Dps::default());
        let on = Commands {
            engine: Engine::On,
            thrust: 0.4,
            ..Commands::default()
        };
        for _ in 0..200 {
            model.advance(STEP, &state, &on);
        }
        assert!(model.inner().thrust() > 0.0);
        let alone = model.inner().derivative(Duration::ZERO, &state);
        let both = model.derivative(Duration::ZERO, &state);
        let g = gravity(state.position);
        assert!((both.acceleration - (alone.acceleration + g)).norm() < 1e-12);
        assert_eq!(both.flow, alone.flow);
        // The wrapper says which gravity it applies; the engine applies none.
        assert_eq!(model.gravity(&state), g);
        assert_eq!(model.inner().gravity(&state), Vec3::ZERO);
        model.inner_mut().set_auto_trim(false);
        assert!(!model.inner().auto_trim());
    }
}
