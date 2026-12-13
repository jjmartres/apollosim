//! The vehicle state the integrator advances, in SI units.

use crate::math::{Quat, Vec3};

/// The vehicle's masses, in kilograms. As a rate of change ([`crate::dynamics::Derivative::flow`])
/// the same fields are in kilograms per second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Masses {
    /// Everything but propellant.
    pub dry: f64,
    /// Descent stage propellant (fuel and oxidizer).
    pub descent: f64,
    /// Ascent stage propellant (fuel and oxidizer).
    pub ascent: f64,
    /// Reaction control system propellant.
    pub rcs: f64,
}

impl Masses {
    /// The vehicle's total mass.
    pub fn total(&self) -> f64 {
        self.dry + self.descent + self.ascent + self.rcs
    }

    pub(crate) fn add_scaled(self, o: Masses, k: f64) -> Masses {
        Masses {
            dry: self.dry + o.dry * k,
            descent: self.descent + o.descent * k,
            ascent: self.ascent + o.ascent * k,
            rcs: self.rcs + o.rcs * k,
        }
    }

    /// Propellants never go below zero; the dry mass is left alone.
    pub(crate) fn clamped(self) -> Masses {
        Masses {
            descent: self.descent.max(0.0),
            ascent: self.ascent.max(0.0),
            rcs: self.rcs.max(0.0),
            ..self
        }
    }
}

/// Position, velocity, attitude, rotation and masses of the vehicle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    /// Position in metres, in a Moon-centred inertial frame.
    pub position: Vec3,
    /// Velocity in metres per second, in the same frame.
    pub velocity: Vec3,
    /// Attitude: the unit quaternion rotating body axes into the inertial frame.
    pub attitude: Quat,
    /// Angular rates about the body axes, in radians per second.
    pub rates: Vec3,
    /// Masses.
    pub masses: Masses,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_total_mass_adds_every_part() {
        let m = Masses {
            dry: 4000.0,
            descent: 8000.0,
            ascent: 2300.0,
            rcs: 280.0,
        };
        assert_eq!(m.total(), 14_580.0);
    }

    #[test]
    fn clamping_stops_propellants_at_zero_only() {
        let m = Masses {
            dry: -1.0,
            descent: -0.5,
            ascent: 3.0,
            rcs: -2.0,
        };
        assert_eq!(
            m.clamped(),
            Masses {
                dry: -1.0,
                descent: 0.0,
                ascent: 3.0,
                rcs: 0.0
            }
        );
    }

    #[test]
    fn the_default_state_is_at_rest_with_no_rotation() {
        let s = State::default();
        assert_eq!(s.attitude, Quat::IDENTITY);
        assert_eq!(
            (s.position, s.velocity, s.rates),
            (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO)
        );
        assert_eq!(s.masses.total(), 0.0);
    }
}
