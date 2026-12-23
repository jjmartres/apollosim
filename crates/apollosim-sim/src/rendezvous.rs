//! The rendezvous with the command module (APS-103): where Eagle and Columbia are at the start,
//! the burns as the crew flew them, and how the chase ends.
//!
//! - **Orbits** (research R1): the LM on its post-insertion orbit, 47.3 by 9.5 n.mi. above the
//!   landing site's radius with its perilune over the site, phased so that it is at its apolune
//!   at the CSI PAD's TIG (125:19:34.7), where the coelliptic plan puts CSI; Columbia on a 62.4 by
//!   56.6 n.mi. orbit in the same plane, its perilune 240° along the orbit from the site, placed
//!   ahead of the LM by the mission's lead.
//!   The simulation frame's orbit runs from +X (the site) toward +Z; its normal is −Y.
//! - **Burns**: the velocity change that gravity does not explain while the crew translates with
//!   the THC (the attitude jets' small translations left out), step by step; a burn is a run of
//!   such changes with no pause longer than [`BURN_GAP`]; it is kept when larger than
//!   [`BURN_MIN`]. Those flown in P41 are named in order (CSI, CDH, TPI, MCC1, MCC2); the rest
//!   add up as the braking. Components are in the local vertical axes at the burn's start (N81:
//!   forward, right, down).
//! - **End**: station-keeping within the mission's range and rate; a missed rendezvous at the
//!   deadline or with the RCS dry.

use apollosim_agc::simplified::conic::{Conic, kepler};

use std::f64::consts::PI;

use crate::math::{Quat, Vec3};
use crate::mission;
use crate::moon::{LANDING_SITE_RADIUS, MU, gravity};
use crate::state::{Masses, State};
use crate::touchdown::Outcome;

const FT: f64 = 0.3048;
const LB: f64 = 0.453_592_37;
const NM: f64 = 1852.0;

/// Two quiet spells this long split two burns, s.
pub const BURN_GAP: f64 = 30.0;
/// How long after the THC is released a burn under way still counts its jets, s.
pub const THC_TAIL: f64 = 0.5;
/// Smaller burns are not kept, m/s (0.1 ft/s).
pub const BURN_MIN: f64 = 0.03;
/// A step's velocity change above this is thrust, m/s.
const THRUSTING: f64 = 1e-4;
/// The burns flown in P41, in order.
pub const BURN_NAMES: [&str; 5] = ["CSI", "CDH", "TPI", "MCC1", "MCC2"];
/// The braking's name: all the translations outside P41, added up.
pub const BRAKING: &str = "Braking";

/// The state on an orbit `apo` by `peri` n.mi. above the landing site's radius, its perilune at
/// `perilune` rad from +X toward +Z, at true anomaly `nu`.
pub fn orbit_state(apo: f64, peri: f64, perilune: f64, nu: f64) -> (Vec3, Vec3) {
    let (ra, rp) = (
        LANDING_SITE_RADIUS + apo * NM,
        LANDING_SITE_RADIUS + peri * NM,
    );
    let a = (ra + rp) / 2.0;
    let e = (ra - rp) / (ra + rp);
    let p = a * (1.0 - e * e);
    let r = p / (1.0 + e * nu.cos());
    let at = perilune + nu;
    let up = Vec3::new(at.cos(), 0.0, at.sin());
    let forward = Vec3::new(-at.sin(), 0.0, at.cos());
    let k = (MU / p).sqrt();
    (
        up * r,
        up * (k * e * nu.sin()) + forward * (k * (1.0 + e * nu.cos())),
    )
}

/// `state` after a two-body coast of `dt` seconds.
pub fn coast((position, velocity): (Vec3, Vec3), dt: f64) -> (Vec3, Vec3) {
    let c = kepler(
        Conic {
            position: [position.x, position.y, position.z],
            velocity: [velocity.x, velocity.y, velocity.z],
        },
        dt,
    );
    let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]);
    (v(c.position), v(c.velocity))
}

/// The LM and Columbia at the start of the rendezvous: positions, velocities, the LM's masses
/// and an attitude with +Z on the command module, +X up.
pub fn initial(r: &mission::Rendezvous) -> (State, State) {
    let (apo, peri) = r.lm_orbit;
    // At its apolune at TCSI: back from there to the start.
    let lm = coast(
        orbit_state(apo, peri, 0.0, PI),
        -(r.tcsi - r.start).as_secs_f64(),
    );
    let along = lm.0.z.atan2(lm.0.x) + r.lead.to_radians();
    let perilune = r.csm_perilune.to_radians();
    let (capo, cperi) = r.csm_orbit;
    let csm = orbit_state(capo, cperi, perilune, along - perilune);
    let masses = Masses {
        dry: (r.mass - r.ascent_propellant - r.rcs) * LB,
        descent: 0.0,
        ascent: r.ascent_propellant * LB,
        rcs: [r.rcs / 2.0 * LB; 2],
    };
    let lm_state = State {
        position: lm.0,
        velocity: lm.1,
        attitude: facing(lm.0, csm.0 - lm.0),
        masses,
        ..State::default()
    };
    let csm_state = State {
        position: csm.0,
        velocity: csm.1,
        ..State::default()
    };
    (lm_state, csm_state)
}

/// The attitude with body +Z along `los` and +X as near the local vertical at `position` as it
/// can be.
pub fn facing(position: Vec3, los: Vec3) -> Quat {
    let z = los * (1.0 / los.norm());
    let up = position * (1.0 / position.norm());
    let x = up - z * up.dot(z);
    let x = x * (1.0 / x.norm());
    let y = z.cross(x);
    from_axes(x, y, z)
}

/// The rotation taking body X, Y, Z to `x`, `y`, `z` (an orthonormal right-handed triad).
fn from_axes(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    let (m00, m11, m22) = (x.x, y.y, z.z);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        Quat::new(s / 4.0, (y.z - z.y) / s, (z.x - x.z) / s, (x.y - y.x) / s)
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        Quat::new((y.z - z.y) / s, s / 4.0, (y.x + x.y) / s, (z.x + x.z) / s)
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        Quat::new((z.x - x.z) / s, (y.x + x.y) / s, s / 4.0, (z.y + y.z) / s)
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        Quat::new((x.y - y.x) / s, (z.x + x.z) / s, (z.y + y.z) / s, s / 4.0)
    };
    q.normalized()
}

/// The command module seen from the LM.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Relative {
    /// Range, m.
    pub range: f64,
    /// Range rate, m/s, positive opening.
    pub range_rate: f64,
    /// Relative speed, m/s.
    pub speed: f64,
}

/// The command module `csm` seen from the LM `lm`.
pub fn relative(lm: &State, csm: &State) -> Relative {
    let d = csm.position - lm.position;
    let v = csm.velocity - lm.velocity;
    let range = d.norm();
    Relative {
        range,
        range_rate: if range > 0.0 { v.dot(d) / range } else { 0.0 },
        speed: v.norm(),
    }
}

/// A burn as flown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BurnRecord {
    /// CSI, CDH, TPI, MCC1, MCC2 or Braking.
    pub name: &'static str,
    /// Its start, ground elapsed seconds.
    pub start: f64,
    /// Its velocity change in the local vertical axes at its start (forward, right, down), ft/s.
    pub components: [f64; 3],
    /// Its magnitude, ft/s.
    pub total: f64,
}

/// The burn being flown.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Running {
    guided: bool,
    start: f64,
    last: f64,
    delta: Vec3,
    axes: [Vec3; 3],
}

/// The burns, found from the velocity changes gravity does not explain.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Burns {
    done: Vec<BurnRecord>,
    running: Option<Running>,
    /// Since the THC was last out of detent, s.
    released: f64,
}

impl Burns {
    /// One step of `dt` seconds ending at `get` (s), from `before` to `after`, `translating`
    /// with the THC, `guided` by P41.
    pub fn step(
        &mut self,
        get: f64,
        dt: f64,
        (before, after): (&State, &State),
        translating: bool,
        guided: bool,
    ) {
        let g = (gravity(before.position) + gravity(after.position)) * 0.5;
        let thrust = after.velocity - before.velocity - g * dt;
        // The jets answer the THC a DAP cycle late and stop a cycle late (Luminary): a burn
        // under way goes on a little after the THC is released.
        self.released = if translating { 0.0 } else { self.released + dt };
        let translating = translating || (self.running.is_some() && self.released < THC_TAIL);
        if translating && thrust.norm() > THRUSTING {
            if self.running.is_some_and(|r| r.guided != guided) {
                self.close();
            }
            let running = self.running.get_or_insert_with(|| Running {
                guided,
                start: get - dt,
                last: get,
                delta: Vec3::default(),
                axes: lv_axes(before),
            });
            running.delta = running.delta + thrust;
            running.last = get;
        } else if self.running.is_some_and(|r| get - r.last > BURN_GAP) {
            self.close();
        }
    }

    /// Ends the burn being flown, keeping it if large enough.
    pub fn close(&mut self) {
        let Some(r) = self.running.take() else {
            return;
        };
        if r.delta.norm() < BURN_MIN {
            return;
        }
        let components = r.axes.map(|a| a.dot(r.delta) / FT);
        if !r.guided
            && let Some(braking) = self.done.iter_mut().find(|b| b.name == BRAKING)
        {
            braking.components = std::array::from_fn(|k| braking.components[k] + components[k]);
            braking.total += r.delta.norm() / FT;
            return;
        }
        let guided = self.done.iter().filter(|b| b.name != BRAKING).count();
        let name = if r.guided {
            BURN_NAMES.get(guided).copied().unwrap_or("Midcourse")
        } else {
            BRAKING
        };
        self.done.push(BurnRecord {
            name,
            start: r.start,
            components,
            total: r.delta.norm() / FT,
        });
    }

    /// The burns flown so far (the one under way excluded). Braking's total is the sum of its
    /// parts' magnitudes.
    pub fn records(&self) -> &[BurnRecord] {
        &self.done
    }
}

/// The local vertical axes of `state`, the N81 axes: forward, right (against the orbit's normal),
/// down.
pub fn lv_axes(state: &State) -> [Vec3; 3] {
    let up = state.position * (1.0 / state.position.norm());
    let normal = state.position.cross(state.velocity);
    let normal = normal * (1.0 / normal.norm());
    let forward = normal.cross(up);
    [forward, -normal, -up]
}

/// How the chase ends, if it does now: station-keeping within the range and rate, or missed at
/// the deadline or with the RCS dry.
pub fn judge(r: &mission::Rendezvous, get: f64, lm: &State, csm: &State) -> Option<Outcome> {
    let rel = relative(lm, csm);
    if rel.range < r.station_range * FT && rel.speed < r.station_rate * FT {
        Some(Outcome::StationKeeping)
    } else if get >= r.deadline.as_secs_f64() || lm.masses.rcs_total() <= 0.0 {
        Some(Outcome::MissedRendezvous)
    } else {
        None
    }
}

/// Apolune and perilune of `state`, n.mi. above the landing site's radius.
pub fn apsides(state: &State) -> (f64, f64) {
    let r = state.position.norm();
    let v2 = state.velocity.dot(state.velocity);
    let a = 1.0 / (2.0 / r - v2 / MU);
    let h = state.position.cross(state.velocity).norm();
    let e = (1.0 - h * h / (MU * a)).max(0.0).sqrt();
    (
        (a * (1.0 + e) - LANDING_SITE_RADIUS) / NM,
        (a * (1.0 - e) - LANDING_SITE_RADIUS) / NM,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::APOLLO11_RENDEZVOUS;

    #[test]
    fn the_orbits_are_apollo_11_s() {
        let (lm, csm) = initial(&APOLLO11_RENDEZVOUS);
        let (a, p) = apsides(&lm);
        assert!((a - 47.3).abs() < 0.01 && (p - 9.5).abs() < 0.01, "{a} {p}");
        let (a, p) = apsides(&csm);
        assert!(
            (a - 62.4).abs() < 0.01 && (p - 56.6).abs() < 0.01,
            "{a} {p}"
        );
        // Coplanar, normal −Y.
        for s in [&lm, &csm] {
            let n = s.position.cross(s.velocity);
            assert!(n.y < 0.0 && n.x.abs() < 1e-6 && n.z.abs() < 1e-6);
        }
        // The calibrated start (research R1).
        assert!(
            (lm.position.x + 38_282.43).abs() < 50.0,
            "{:?}",
            lm.position
        );
        assert!(
            (csm.position.x + 335_716.76).abs() < 50.0,
            "{:?}",
            csm.position
        );
        let rel = relative(&lm, &csm);
        assert!(rel.range / NM > 150.0 && rel.range / NM < 400.0);
        // +Z on Columbia.
        let z = lm.attitude.rotate(Vec3::new(0.0, 0.0, 1.0));
        let los = (csm.position - lm.position) * (1.0 / rel.range);
        assert!(z.dot(los) > 0.999_999);
        let x = lm.attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
        assert!(x.dot(lm.position) > 0.0);
    }

    #[test]
    fn a_burn_is_found_and_named() {
        let (lm, _) = initial(&APOLLO11_RENDEZVOUS);
        let mut burns = Burns::default();
        let dt = 0.02;
        let mut s = lm;
        let mut t = 0.0;
        let push = |s: &State, dv: Vec3| {
            let (p, v) = coast((s.position, s.velocity), dt);
            State {
                position: p,
                velocity: v + dv,
                ..*s
            }
        };
        // 1 m/s forward over 2 s, then quiet for a minute.
        let axes = lv_axes(&s);
        for k in 0..(70 * 50) {
            let dv = if k < 100 {
                axes[0] * 0.01
            } else {
                Vec3::default()
            };
            let next = push(&s, dv);
            t += dt;
            burns.step(t, dt, (&s, &next), true, true);
            s = next;
        }
        let b = burns.records();
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].name, "CSI");
        assert!((b[0].total - 1.0 / FT).abs() < 0.05, "{:?}", b[0]);
        assert!((b[0].components[0] - 1.0 / FT).abs() < 0.05);
        // A tiny one is not kept.
        for k in 0..(40 * 50) {
            let dv = if k < 2 {
                axes[2] * 0.01
            } else {
                Vec3::default()
            };
            let next = push(&s, dv);
            t += dt;
            burns.step(t, dt, (&s, &next), true, true);
            s = next;
        }
        assert_eq!(burns.records().len(), 1);
        // Outside P41: braking, added up.
        for _ in 0..2 {
            for k in 0..(40 * 50) {
                let dv = if k < 50 {
                    axes[0] * -0.01
                } else {
                    Vec3::default()
                };
                let next = push(&s, dv);
                t += dt;
                burns.step(t, dt, (&s, &next), true, false);
                s = next;
            }
        }
        let b = burns.records();
        assert_eq!(b.len(), 2);
        assert_eq!(b[1].name, BRAKING);
        assert!((b[1].total - 1.0 / FT).abs() < 0.05, "{:?}", b[1]);
    }

    #[test]
    fn station_keeping_or_missed() {
        let r = &APOLLO11_RENDEZVOUS;
        let (lm, csm) = initial(r);
        assert_eq!(judge(r, r.start.as_secs_f64(), &lm, &csm), None);
        let near = State {
            position: csm.position + Vec3::new(30.0, 0.0, 0.0),
            velocity: csm.velocity + Vec3::new(0.1, 0.0, 0.0),
            ..lm
        };
        assert_eq!(
            judge(r, r.start.as_secs_f64(), &near, &csm),
            Some(Outcome::StationKeeping)
        );
        assert_eq!(
            judge(r, r.deadline.as_secs_f64(), &lm, &csm),
            Some(Outcome::MissedRendezvous)
        );
        let dry = State {
            masses: Masses {
                rcs: [0.0; 2],
                ..lm.masses
            },
            ..lm
        };
        assert_eq!(
            judge(r, r.start.as_secs_f64(), &dry, &csm),
            Some(Outcome::MissedRendezvous)
        );
    }
}
