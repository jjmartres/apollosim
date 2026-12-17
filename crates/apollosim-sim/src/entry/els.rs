//! The Earth landing system (research R8) [SRC-44].
//!
//! At 24,000 ft by the baroswitches the forward heat shield goes and, 1.6 s later, the two
//! 16.5-ft conical ribbon drogues open, reefed for 10 s. At 11,000 ft the drogues are released
//! and three pilot chutes pull the three 83.5-ft ringsail mains, reefed and disreefed in two
//! stages at 6 and 10 s. The CM lands at 32 ft/s on three mains.
//!
//! Placeholders: the drogues' drag area (two of the nominal 16.5-ft canopy area at a drag
//! coefficient of 0.5), the reefed fractions; the mains' full drag area is fitted to the
//! 32 ft/s splashdown.

use crate::atmosphere;

const FT: f64 = 0.3048;
/// The baroswitch altitude of the drogues, m (24,000 ft) [SRC-44].
pub const DROGUE_ALTITUDE: f64 = 24_000.0 * FT;
/// The baroswitch altitude of the mains, m (11,000 ft) [SRC-44].
pub const MAIN_ALTITUDE: f64 = 11_000.0 * FT;
/// From the forward heat shield's jettison to the drogues' mortar firing, s [SRC-44].
pub const DROGUE_DELAY: f64 = 1.6;
/// The drogues' reefed time, s [SRC-44].
pub const DROGUE_REEFED: f64 = 10.0;
/// The mains' disreefing times, s [SRC-44].
pub const MAIN_DISREEF: [f64; 2] = [6.0, 10.0];
/// The splashdown speed on three mains, m/s (32 ft/s) [SRC-44].
pub const SPLASHDOWN_SPEED: f64 = 32.0 * FT;
/// The CM's mass at landing, kg (10,873.0 lb) [SRC-08].
pub const LANDING_MASS: f64 = 10_873.0 * 0.453_592_37;
/// Standard gravity, m/s².
const G0: f64 = 9.806_65;

/// Both drogues' drag area, m²: twice a 16.5-ft canopy's area at a drag coefficient of 0.5
/// (placeholder).
pub const DROGUE_AREA: f64 = 2.0 * 0.5 * std::f64::consts::PI / 4.0 * (16.5 * FT) * (16.5 * FT);
/// The drogues' drag area while reefed, a fraction of the full (placeholder).
pub const DROGUE_REEFED_FRACTION: f64 = 0.4;
/// The mains' drag area while reefed, then after the first disreef, fractions of the full
/// (placeholder).
pub const MAIN_REEFED_FRACTIONS: [f64; 2] = [0.1, 0.35];
/// The command module's own subsonic drag area, m² (table I at Mach 0.4) [SRC-45, SRC-46].
pub fn body_area() -> f64 {
    super::aero::coefficients(0.0).1 * super::aero::REFERENCE_AREA
}

/// The three mains' full drag area, m²: fitted so that the CM at its landing mass, with its own
/// drag, comes down at [`SPLASHDOWN_SPEED`] at sea level.
pub fn main_area() -> f64 {
    let rho = atmosphere::at(0.0).density;
    2.0 * LANDING_MASS * G0 / (rho * SPLASHDOWN_SPEED * SPLASHDOWN_SPEED) - body_area()
}

/// The parachutes, by stage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Chutes {
    /// Still stowed.
    #[default]
    Stowed,
    /// The forward heat shield gone at `jettison` s, the drogues out 1.6 s later.
    Drogues {
        /// When the baroswitch fired, s (the flight's clock).
        jettison: f64,
    },
    /// The mains out at `deployed` s.
    Mains {
        /// When they were pulled, s.
        deployed: f64,
    },
}

impl Chutes {
    /// The next stage at time `t` (s) and pressure `pressure` (Pa): the baroswitches close at
    /// their altitudes' pressures in the standard atmosphere.
    #[must_use]
    pub fn step(self, t: f64, pressure: f64) -> Chutes {
        match self {
            Chutes::Stowed if pressure >= atmosphere::at(DROGUE_ALTITUDE).pressure => {
                Chutes::Drogues { jettison: t }
            }
            Chutes::Drogues { .. } if pressure >= atmosphere::at(MAIN_ALTITUDE).pressure => {
                Chutes::Mains { deployed: t }
            }
            other => other,
        }
    }

    /// The parachutes' drag area at time `t` (s), m².
    pub fn drag_area(self, t: f64) -> f64 {
        match self {
            Chutes::Stowed => 0.0,
            Chutes::Drogues { jettison } => {
                let open = t - jettison - DROGUE_DELAY;
                if open < 0.0 {
                    0.0
                } else if open < DROGUE_REEFED {
                    DROGUE_AREA * DROGUE_REEFED_FRACTION
                } else {
                    DROGUE_AREA
                }
            }
            Chutes::Mains { deployed } => {
                let open = t - deployed;
                if open < MAIN_DISREEF[0] {
                    main_area() * MAIN_REEFED_FRACTIONS[0]
                } else if open < MAIN_DISREEF[1] {
                    main_area() * MAIN_REEFED_FRACTIONS[1]
                } else {
                    main_area()
                }
            }
        }
    }

    /// When the drogues' mortars fire, s, if they have.
    pub fn drogues_at(self) -> Option<f64> {
        match self {
            Chutes::Drogues { jettison } => Some(jettison + DROGUE_DELAY),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_baroswitches_fire_at_their_altitudes() {
        let p = |feet: f64| atmosphere::at(feet * FT).pressure;
        let c = Chutes::Stowed.step(0.0, p(24_100.0));
        assert_eq!(c, Chutes::Stowed);
        let c = c.step(10.0, p(23_990.0));
        assert_eq!(c, Chutes::Drogues { jettison: 10.0 });
        assert_eq!(c.drogues_at(), Some(11.6));
        assert_eq!(c.step(20.0, p(11_100.0)), c);
        assert_eq!(c.step(60.0, p(10_990.0)), Chutes::Mains { deployed: 60.0 });
        // Mains do not come back to drogues.
        assert_eq!(
            Chutes::Mains { deployed: 1.0 }
                .step(2.0, p(30_000.0))
                .drogues_at(),
            None
        );
    }

    #[test]
    fn reefing_opens_the_canopies_in_stages() {
        let d = Chutes::Drogues { jettison: 0.0 };
        assert_eq!(d.drag_area(1.0), 0.0);
        assert!((d.drag_area(2.0) - DROGUE_AREA * 0.4).abs() < 1e-12);
        assert_eq!(d.drag_area(12.0), DROGUE_AREA);
        let m = Chutes::Mains { deployed: 0.0 };
        assert!(m.drag_area(1.0) < m.drag_area(7.0));
        assert!(m.drag_area(7.0) < m.drag_area(11.0));
        assert_eq!(Chutes::Stowed.drag_area(5.0), 0.0);
    }

    #[test]
    fn three_mains_bring_the_cm_down_at_32_feet_a_second() {
        let total = main_area() + body_area();
        let rho = atmosphere::at(0.0).density;
        let v = (2.0 * LANDING_MASS * G0 / (rho * total)).sqrt();
        assert!((v - SPLASHDOWN_SPEED).abs() < 1e-9);
        assert!(
            main_area() > 700.0 && main_area() < 900.0,
            "{}",
            main_area()
        );
    }
}
