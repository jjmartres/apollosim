//! The launch (APS-121): P02 on the pad, P11 from lift-off, and R30 (V82) [SRC-02 `P11.agc`,
//! `R30.agc`].
//!
//! - **P02**: the computer on the pad shows program 02 (gyrocompassing itself is not modelled:
//!   the platform is held where the simulation puts it).
//! - **P11**: started by the lift-off discrete (or V75, the crew's backup) in P02. The REFSMMAT
//!   is the launch orientation already loaded, the state vector the pad's (uplinked at GET 0);
//!   the clock keeps the ground elapsed time (Comanche zeroes its own at lift-off, 0.6 s after
//!   range zero). V06N62 shows the inertial velocity (ft/s), the altitude rate (ft/s) and the
//!   altitude above the pad radius (tenths of n.mi.), recomputed every 2 s.
//! - **R30**: V82 flashes V16N44, the apogee and perigee above the pad radius (tenths of n.mi.)
//!   and the time of free fall to 300,000 ft (mm:ss, −59:59 when the orbit does not come
//!   down to it), recomputed every 2 s; PRO ends it.

use std::time::Duration;

use super::super::conic::{dot, norm};
use super::{Cmc, Register, minutes_seconds, register};
use crate::dsky::Pair;
use crate::io::Sensors;

const FT: f64 = 0.3048;
const NM: f64 = 1852.0;
/// The display's cycle in P11 and R30, s.
const CYCLE: Duration = Duration::from_secs(2);
/// The altitude the time of free fall counts to, m (300,000 ft).
const FREE_FALL_ALTITUDE: f64 = 300_000.0 * FT;

impl Cmc {
    /// The computer on the pad (APS-121): P02 shown, the spacecraft's `mass` loaded (kg).
    pub fn launch(mass: f64) -> Self {
        let mut cmc = Cmc::new(mass);
        cmc.program = 2;
        cmc.display.prog = Pair::number(2).unwrap_or(Pair::BLANK);
        cmc
    }

    /// P11: the pad radius taken from the state vector, the display started.
    pub(super) fn p11(&mut self) {
        self.request = None;
        self.shown = None;
        self.program = 11;
        self.display.prog = Pair::number(11).unwrap_or(Pair::BLANK);
        self.pad_radius = self.nav.map(|n| norm(n.position));
        self.cycle_at = None;
    }

    /// The launch's part of a step: P02 goes to P11 on the lift-off discrete; P11's and R30's
    /// displays are recomputed every 2 s.
    pub(super) fn launch_step(&mut self, sensors: &Sensors) {
        if self.program == 2 && !sensors.crew.on_pad {
            self.p11();
        }
        if self.program != 11 && !self.r30 {
            return;
        }
        if self.cycle_at.is_none_or(|at| self.clock >= at) {
            self.cycle_at = Some(self.clock + CYCLE);
            self.cycled = [self.p11_n62(), self.n44()];
        }
    }

    /// V75: the backup lift-off, in P02 only.
    pub(super) fn backup_liftoff(&mut self) {
        if self.program == 2 {
            self.p11();
        } else {
            self.error();
        }
    }

    /// V82: R30's V16N44, flashing.
    pub(super) fn v82(&mut self) {
        if self.nav.is_none() {
            self.error();
            return;
        }
        self.shown = None;
        self.r30 = true;
        self.cycle_at = None;
        self.cycled[1] = self.n44();
    }

    /// The radius the launch's altitudes count from: the pad's in P11 and after, the Earth's
    /// otherwise.
    fn launch_radius(&self) -> f64 {
        self.pad_radius.unwrap_or(super::EARTH_RADIUS)
    }

    /// N62 in P11: VI, HDOT and H above the pad radius.
    fn p11_n62(&self) -> Option<[Register; 3]> {
        let n = self.nav?;
        let r = norm(n.position);
        Some([
            register(norm(n.velocity) / FT),
            register(dot(n.position, n.velocity) / r / FT),
            register((r - self.launch_radius()) / NM * 10.0),
        ])
    }

    /// N44: HAPO, HPER and TFF.
    pub(super) fn n44(&self) -> Option<[Register; 3]> {
        let n = self.nav?;
        let mu = self.primary.mu();
        let (r, v) = (norm(n.position), norm(n.velocity));
        let energy = v * v / 2.0 - mu / r;
        let h = super::super::conic::cross(n.position, n.velocity);
        let p = dot(h, h) / mu;
        let base = self.launch_radius();
        let tenths = |radius: f64| ((radius - base) / NM * 10.0).clamp(-99_999.0, 99_999.0);
        if energy >= 0.0 {
            return Some([
                register(99_999.0),
                register(tenths(p / 2.0)),
                minutes_seconds(-(59.0 * 60.0 + 59.0)),
            ]);
        }
        let a = -mu / (2.0 * energy);
        let e = (1.0 - p / a).max(0.0).sqrt();
        let (apo, peri) = (a * (1.0 + e), a * (1.0 - e));
        Some([
            register(tenths(apo)),
            register(tenths(peri)),
            minutes_seconds(-free_fall(r, dot(n.position, n.velocity), a, e, mu, base)),
        ])
    }

    /// The registers of P11's N62 or R30's N44, as last computed.
    pub(super) fn cycled(&self, noun: u8) -> Option<[Register; 3]> {
        match noun {
            62 if self.program == 11 => self.cycled[0],
            44 if self.r30 => self.cycled[1],
            _ => None,
        }
    }
}

/// The time of free fall (s) from radius `r` with radial velocity `rdot` on an ellipse of
/// semi-major axis `a` and eccentricity `e` down to 300,000 ft above `base`, or 59:59 when the
/// ellipse stays above it.
fn free_fall(r: f64, rdot: f64, a: f64, e: f64, mu: f64, base: f64) -> f64 {
    let never = 59.0 * 60.0 + 59.0;
    let target = base + FREE_FALL_ALTITUDE;
    if e < 1e-9 || a * (1.0 - e) >= target {
        return never;
    }
    let anomaly = |radius: f64| ((1.0 - radius / a) / e).clamp(-1.0, 1.0).acos();
    let tau = std::f64::consts::TAU;
    // The present eccentric anomaly, past apogee when coming down.
    let e0 = if rdot >= 0.0 {
        anomaly(r)
    } else {
        tau - anomaly(r)
    };
    // The target on the way down.
    let e1 = tau - anomaly(target);
    let mean = |big_e: f64| big_e - e * big_e.sin();
    let n = (mu / (a * a * a)).sqrt();
    let mut dm = mean(e1) - mean(e0);
    if dm < 0.0 {
        dm += tau;
    }
    (dm / n).min(never)
}

#[cfg(test)]
#[path = "p11_tests.rs"]
mod tests;
