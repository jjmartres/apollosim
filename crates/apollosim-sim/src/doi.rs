//! Undocking and descent orbit insertion (APS-123): phase 04 of Apollo 11, in the lunar module.
//!
//! The phase opens at undocking (100:12:00) and ends where phase 05 starts (102:23:05, ten
//! minutes before PDI). Its start state is built backwards from phase 05's own start: coasted
//! back to DOI's cutoff, DOI undone, coasted back to undocking. So a DOI flown as the PAD says
//! ends on phase 05's start (research R2).
//!
//! Sources:
//! - [SRC-08], the Apollo 11 Mission Report (1971 edition): the event list (undocking 100:12:00,
//!   separation 100:39:52.9, DOI 101:36:14), table 7-II (the undocking state), table 7-V (the
//!   separation, 1.4 ft/s in 5.2 s; DOI, 76.4 ft/s in 30.0 s);
//! - [SRC-48], the Apollo Flight Journal, day 5: the DOI PAD (TIG 101:36:14.07, N81 −75.8, 0,
//!   +9.8 ft/s, HA 57.2, HP 8.5 n.mi.), the PDI PAD, CAPCOM Charlie Duke's calls, LOS and AOS.
//!
//! Simplified (listed in `docs/sources.md`): the separation burn's direction (radially down, as
//! Apollo 11's), the DOI burn's throttle (15 s at 10%, then 40%, as the crew did) in the ground's
//! model, central lunar gravity (no mascons).

use std::time::Duration;

use apollosim_agc::simplified::{StateVector, coast};

use crate::{
    dps::{self, EXHAUST_VELOCITY, RATED_THRUST},
    earth::NM,
    math::Vec3,
    mission,
    moon::{LANDING_SITE_RADIUS, MU},
    rendezvous::lv_axes,
    scenario::{self, FuelMargin},
    state::{Masses, State},
};

/// One foot, m.
const FT: f64 = 0.3048;

const fn get(h: u64, m: u64, s: u64) -> Duration {
    Duration::from_secs(h * 3600 + m * 60 + s)
}

/// The phase opens at undocking [SRC-08 event list].
pub const START: Duration = get(100, 12, 0);
/// Houston acquires the signal on revolution 13 [SRC-48].
pub const AOS1: Duration = get(100, 16, 0);
/// "The Eagle has wings." [SRC-48 GET 100:18:04].
pub const WINGS: Duration = get(100, 18, 4);
/// "If you'll give us P00 and Data, we've got some loads for you." [SRC-48 GET 100:18:09]: the
/// LM state vector uplink.
pub const LOADS: Duration = get(100, 18, 9);
/// The DOI PAD read up [SRC-48 GET 100:20:32].
pub const DOI_PAD: Duration = get(100, 20, 32);
/// The PDI PAD read up [SRC-48 GET 100:22:05].
pub const PDI_PAD: Duration = get(100, 22, 5);
/// "You are Go for separation, Columbia." [SRC-48 GET 100:33:47].
pub const GO_SEPARATION: Duration = get(100, 33, 47);
/// Columbia's separation burn, SM RCS [SRC-08 event list: 100:39:52.9].
pub const SEPARATION: Duration = Duration::from_millis((100 * 3600 + 39 * 60 + 52) * 1000 + 900);
/// The separation burn's firing time, s [SRC-08 table 7-V].
pub const SEPARATION_TIME: f64 = 5.2;
/// The separation burn's velocity change, m/s [SRC-08 table 7-V: 1.4 ft/s].
pub const SEPARATION_DV: f64 = 1.4 * FT;
/// "Eagle, Houston. You are Go for DOI." [SRC-48 GET 101:17:53].
pub const GO_DOI: Duration = get(101, 17, 53);
/// "Twelve minutes 'til ignition." [SRC-48 GET 101:24:13].
pub const TWELVE_MINUTES: Duration = get(101, 24, 13);
/// "Three minutes to LOS. Both looking good going over the hill." [SRC-48 GET 101:25:27].
pub const LOS_CALL: Duration = get(101, 25, 27);
/// Loss of signal behind the Moon [SRC-48: "LOS at 101:28"].
pub const LOS: Duration = get(101, 28, 0);
/// DOI's time of ignition [SRC-48 DOI PAD: 101:36:14.07].
pub const TIG: Duration = Duration::from_millis((101 * 3600 + 36 * 60 + 14) * 1000 + 70);
/// Acquisition of signal after DOI [SRC-48: "AOS, 102:16"].
pub const AOS2: Duration = get(102, 16, 0);
/// The phase's end: phase 05's start, ten minutes before PDI.
pub const END: Duration = scenario::START;
/// Without DOI this long after its time of ignition, the phase ends: "No DOI".
pub const NO_DOI_AFTER: Duration = Duration::from_secs(600);

/// Apollo 11's DOI PAD: N81, ft/s, local vertical (forward, right, down) [SRC-48].
pub const PAD_DV: [f64; 3] = [-75.8, 0.0, 9.8];
/// The PAD's apolune and perilune, n.mi. above the landing site [SRC-48: HA 57.2, HP 8.5].
pub const PAD_ORBIT: (f64, f64) = (57.2, 8.5);
/// The PAD's burn time, s [SRC-48: 0:30].
pub const PAD_BURN_TIME: f64 = 30.0;
/// The PAD's attitude, roll and pitch, degrees [SRC-48: 000, 293].
pub const PAD_ATTITUDE: (u16, u16) = (0, 293);
/// DOI as flown: velocity change, ft/s, and firing time, s [SRC-08 table 7-V].
pub const FLOWN: (f64, f64) = (76.4, 30.0);
/// The time at 10% before the crew raised the throttle, s [SRC-48 research R7].
pub const LOW_THROTTLE_FOR: f64 = 15.0;
/// The throttle the crew raised to, as a fraction of the rated thrust.
pub const HIGH_THROTTLE: f64 = 0.40;

/// The ground's integration step during a burn, s.
const BURN_STEP: f64 = 0.1;

/// The ground's PAD: the ΔV solved on the flight's own state, and what it gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoiPad {
    /// ΔV, m/s, local vertical (forward, right, down) at the time of ignition.
    pub dv: [f64; 3],
    /// The orbit after the burn, apolune and perilune, m above the landing site.
    pub orbit: (f64, f64),
    /// The burn's firing time, s.
    pub burn_time: f64,
}

impl DoiPad {
    /// ΔV in ft/s, as N81 shows it.
    pub fn dv_ft(&self) -> [f64; 3] {
        self.dv.map(|v| v / FT)
    }

    /// |ΔV|, ft/s.
    pub fn dvt(&self) -> f64 {
        let [x, y, z] = self.dv;
        (x * x + y * y + z * z).sqrt() / FT
    }
}

/// The throttle the crew sets `t` seconds after ignition, as Apollo 11's did.
pub fn throttle(t: f64) -> f64 {
    if t < LOW_THROTTLE_FOR {
        dps::MIN_THROTTLE
    } else {
        HIGH_THROTTLE
    }
}

/// The osculating apolune and perilune of a state, m above the landing site; the apolune is
/// infinite on an escape.
pub fn apsides(position: Vec3, velocity: Vec3) -> (f64, f64) {
    let energy = velocity.dot(velocity) / 2.0 - MU / position.norm();
    let h = position.cross(velocity).norm();
    let p = h * h / MU;
    if energy >= 0.0 {
        return (f64::INFINITY, p / 2.0 - LANDING_SITE_RADIUS);
    }
    let a = -MU / (2.0 * energy);
    let e = (1.0 - p / a).max(0.0).sqrt();
    (
        a * (1.0 + e) - LANDING_SITE_RADIUS,
        a * (1.0 - e) - LANDING_SITE_RADIUS,
    )
}

/// `state` coasted from `from` to `to` (backwards if `to` is earlier), central gravity.
pub fn coasted(state: &State, from: Duration, to: Duration) -> State {
    let v3 = |v: Vec3| [v.x, v.y, v.z];
    let back = to < from;
    let sign = if back { -1.0 } else { 1.0 };
    let s = coast(
        StateVector {
            position: v3(state.position),
            velocity: v3(state.velocity * sign),
            epoch: Duration::ZERO,
        },
        if back { from - to } else { to - from },
    );
    State {
        position: Vec3::new(s.position[0], s.position[1], s.position[2]),
        velocity: Vec3::new(s.velocity[0], s.velocity[1], s.velocity[2]) * sign,
        ..*state
    }
}

/// The inertial direction and size of a local vertical ΔV at `state`.
pub fn inertial(state: &State, dv: [f64; 3]) -> Vec3 {
    let [f, r, d] = lv_axes(state);
    f * dv[0] + r * dv[1] + d * dv[2]
}

/// One step of the burn's equations: position, velocity, mass under `thrust` N along `dir`.
fn derivative(p: Vec3, v: Vec3, m: f64, thrust: f64, dir: Vec3) -> (Vec3, Vec3, f64) {
    let g = p * (-MU / p.norm().powi(3));
    (v, g + dir * (thrust / m), -thrust / EXHAUST_VELOCITY)
}

/// One RK4 step of `h` seconds (negative backwards) at `thrust` along `dir`.
fn rk4(p: Vec3, v: Vec3, m: f64, thrust: f64, dir: Vec3, h: f64) -> (Vec3, Vec3, f64) {
    let (a1, b1, c1) = derivative(p, v, m, thrust, dir);
    let (a2, b2, c2) = derivative(
        p + a1 * (h / 2.0),
        v + b1 * (h / 2.0),
        m + c1 * h / 2.0,
        thrust,
        dir,
    );
    let (a3, b3, c3) = derivative(
        p + a2 * (h / 2.0),
        v + b2 * (h / 2.0),
        m + c2 * h / 2.0,
        thrust,
        dir,
    );
    let (a4, b4, c4) = derivative(p + a3 * h, v + b3 * h, m + c3 * h, thrust, dir);
    (
        p + (a1 + a2 * 2.0 + a3 * 2.0 + a4) * (h / 6.0),
        v + (b1 + b2 * 2.0 + b3 * 2.0 + b4) * (h / 6.0),
        m + (c1 + 2.0 * c2 + 2.0 * c3 + c4) * h / 6.0,
    )
}

/// The firing time of a ΔV of `dv` m/s from `mass` kg on Apollo 11's throttle profile, s.
pub fn burn_time(mass: f64, dv: f64) -> f64 {
    // Sensed ΔV over the profile, in closed form per segment (rocket equation).
    let low = dps::MIN_THROTTLE * RATED_THRUST;
    let flow = low / EXHAUST_VELOCITY;
    let low_dv = EXHAUST_VELOCITY * (mass / (mass - flow * LOW_THROTTLE_FOR)).ln();
    if dv <= low_dv {
        return mass * (1.0 - (-dv / EXHAUST_VELOCITY).exp()) / flow;
    }
    let m1 = mass - flow * LOW_THROTTLE_FOR;
    let high_flow = HIGH_THROTTLE * RATED_THRUST / EXHAUST_VELOCITY;
    LOW_THROTTLE_FOR + m1 * (1.0 - (-(dv - low_dv) / EXHAUST_VELOCITY).exp()) / high_flow
}

/// `state` at the time of ignition burned with a ΔV `dv` (inertial, m/s) held along its
/// direction on Apollo 11's throttle profile, to cutoff; returns the state at cutoff and the
/// firing time.
pub fn burn(state: &State, dv: Vec3) -> (State, f64) {
    let dir = dv * (1.0 / dv.norm().max(1e-12));
    let duration = burn_time(state.masses.total(), dv.norm());
    let (mut p, mut v, mut m) = (state.position, state.velocity, state.masses.total());
    let mut t = 0.0;
    while t < duration - 1e-9 {
        // Never step across the throttle change or the cutoff.
        let edge = if t < LOW_THROTTLE_FOR {
            LOW_THROTTLE_FOR.min(duration)
        } else {
            duration
        };
        let h = BURN_STEP.min(edge - t);
        (p, v, m) = rk4(p, v, m, throttle(t) * RATED_THRUST, dir, h);
        t += h;
    }
    let mut masses = state.masses;
    masses.descent -= state.masses.total() - m;
    (
        State {
            position: p,
            velocity: v,
            masses,
            ..*state
        },
        duration,
    )
}

/// The burn undone: from `state` at cutoff, flown backwards for `duration` s along `dir` with
/// the profile's thrust; the mass grows back.
fn unburn(state: &State, dir: Vec3, duration: f64) -> State {
    let (mut p, mut v, mut m) = (state.position, state.velocity, state.masses.total());
    let mut t = duration;
    while t > 1e-9 {
        let edge = if t > LOW_THROTTLE_FOR {
            LOW_THROTTLE_FOR
        } else {
            0.0
        };
        let h = BURN_STEP.min(t - edge);
        (p, v, m) = rk4(p, v, m, throttle(t - h / 2.0) * RATED_THRUST, dir, -h);
        t -= h;
    }
    let mut masses = state.masses;
    masses.descent += m - state.masses.total();
    State {
        position: p,
        velocity: v,
        masses,
        ..*state
    }
}

/// Phase 05's starting state, which this phase ends on.
pub fn phase_05_start(fuel: FuelMargin) -> State {
    scenario::initial_state(&mission::APOLLO11, fuel)
}

/// The state before DOI at its time of ignition, and the inertial ΔV that leads from it to
/// phase 05's start: Apollo 11's PAD direction and |ΔV| (table 7-V's 76.4 ft/s), undone.
pub fn pre_doi(fuel: FuelMargin) -> (State, Vec3) {
    let end = phase_05_start(fuel);
    let dv = FLOWN.0 * FT;
    // The firing time from the mass after the burn: the mass before is the one that burns dv.
    let after = end.masses.total();
    let before = after * (dv / EXHAUST_VELOCITY).exp();
    let duration = burn_time(before, dv);
    let cutoff_at = TIG + Duration::from_secs_f64(duration);
    let cutoff = coasted(&end, END, cutoff_at);
    // The direction is the PAD's local vertical one on the state before the burn: iterate.
    let pad = Vec3::new(PAD_DV[0], PAD_DV[1], PAD_DV[2]);
    let unit = pad * (1.0 / pad.norm());
    let mut dir = inertial(&cutoff, [unit.x, unit.y, unit.z]);
    let mut pre = unburn(&cutoff, dir, duration);
    for _ in 0..4 {
        dir = inertial(&pre, [unit.x, unit.y, unit.z]);
        pre = unburn(&cutoff, dir, duration);
    }
    (pre, dir * dv)
}

/// The state at undocking: before DOI, coasted back to [`START`].
pub fn start_state(fuel: FuelMargin) -> State {
    let (pre, _) = pre_doi(fuel);
    coasted(&pre, TIG, START)
}

/// The position and velocity misses of `state` at [`END`] to phase 05's start, m and m/s.
pub fn miss(state: &State, fuel: FuelMargin) -> (f64, f64) {
    let target = phase_05_start(fuel);
    (
        (state.position - target.position).norm(),
        (state.velocity - target.velocity).norm(),
    )
}

/// `state` at `now` (before the time of ignition) flown through a DOI of `dv` (local vertical
/// at ignition, m/s) and coasted to [`END`].
pub fn fly(state: &State, now: Duration, dv: [f64; 3]) -> (State, State, f64) {
    let at_tig = coasted(state, now, TIG);
    let (cutoff, duration) = burn(&at_tig, inertial(&at_tig, dv));
    let at_end = coasted(&cutoff, TIG + Duration::from_secs_f64(duration), END);
    (cutoff, at_end, duration)
}

/// The ground's DOI PAD on the flight's state at `now` (research R4): the three local vertical
/// components solved by Newton so that the coasted state at [`END`] reaches phase 05's start
/// position, from Apollo 11's PAD.
pub fn solve(state: &State, now: Duration, fuel: FuelMargin) -> DoiPad {
    let target = phase_05_start(fuel).position;
    let mut dv = PAD_DV.map(|v| v * FT);
    let error = |dv: [f64; 3]| fly(state, now, dv).1.position - target;
    for _ in 0..8 {
        let e = error(dv);
        if e.norm() < 1.0 {
            break;
        }
        // Finite-difference Jacobian, columns per component.
        let h = 0.01;
        let cols: Vec<Vec3> = (0..3)
            .map(|k| {
                let mut d = dv;
                d[k] += h;
                (error(d) - e) * (1.0 / h)
            })
            .collect();
        let step = solve3([cols[0], cols[1], cols[2]], e);
        for k in 0..3 {
            dv[k] -= step[k];
        }
    }
    let (cutoff, _, burn_time) = fly(state, now, dv);
    DoiPad {
        dv,
        orbit: apsides(cutoff.position, cutoff.velocity),
        burn_time,
    }
}

/// Solves `[c0 c1 c2] x = b` (columns), Cramer's rule.
fn solve3(c: [Vec3; 3], b: Vec3) -> [f64; 3] {
    let det = c[0].dot(c[1].cross(c[2]));
    if det.abs() < 1e-12 {
        return [0.0; 3];
    }
    [
        b.dot(c[1].cross(c[2])) / det,
        c[0].dot(b.cross(c[2])) / det,
        c[0].dot(c[1].cross(b)) / det,
    ]
}

/// Altitude above the mean lunar radius.
pub fn altitude(position: Vec3) -> f64 {
    position.norm() - LANDING_SITE_RADIUS
}

/// The phase's starting masses: phase 05's plus what DOI burns.
pub fn start_masses(fuel: FuelMargin) -> Masses {
    start_state(fuel).masses
}

/// One nautical mile, m, re-exported for the tests and the debrief.
pub const NAUTICAL_MILE: f64 = NM;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timeline_holds_apollo_11_s_order() {
        let times = [
            START,
            AOS1,
            WINGS,
            LOADS,
            DOI_PAD,
            PDI_PAD,
            GO_SEPARATION,
            SEPARATION,
            GO_DOI,
            TWELVE_MINUTES,
            LOS_CALL,
            LOS,
            TIG,
            AOS2,
            END,
        ];
        assert!(times.windows(2).all(|w| w[0] < w[1]), "{times:?}");
        assert_eq!(END, get(102, 23, 5));
    }

    #[test]
    fn the_throttle_profile_flies_table_7_v_s_firing_time() {
        let m = scenario::DOCKED_MASS;
        let t = burn_time(m, FLOWN.0 * FT);
        assert!((t - FLOWN.1).abs() < 1.5, "{t}");
        assert_eq!(throttle(5.0), dps::MIN_THROTTLE);
        assert_eq!(throttle(20.0), HIGH_THROTTLE);
    }

    #[test]
    fn the_pad_s_burn_from_the_start_state_ends_on_phase_05_s_start() {
        let fuel = FuelMargin::default();
        let start = start_state(fuel);
        let (_, dv) = pre_doi(fuel);
        let at_tig = coasted(&start, START, TIG);
        let (cutoff, duration) = burn(&at_tig, dv);
        let end = coasted(&cutoff, TIG + Duration::from_secs_f64(duration), END);
        let (dr, dvel) = miss(&end, fuel);
        assert!(dr < 200.0 && dvel < 0.2, "{dr} m {dvel} m/s");
        // The mass at the end is phase 05's.
        let m = phase_05_start(fuel).masses.total();
        assert!(
            (end.masses.total() - m).abs() < 1.0,
            "{}",
            end.masses.total() - m
        );
        // The orbit after DOI is near the PAD's.
        let (ha, hp) = apsides(cutoff.position, cutoff.velocity);
        println!(
            "after DOI {:.1} x {:.1} n.mi., {duration:.1} s",
            ha / NM,
            hp / NM
        );
        assert!((ha / NM - PAD_ORBIT.0).abs() < 5.0 && (hp / NM - PAD_ORBIT.1).abs() < 2.0);
    }

    #[test]
    fn the_undocking_state_is_near_table_7_ii_s() {
        let s = start_state(FuelMargin::default());
        let h = altitude(s.position) / NM;
        let v = s.velocity.norm() / FT;
        let (ha, hp) = apsides(s.position, s.velocity);
        println!(
            "undocking {h:.1} n.mi. {v:.1} ft/s, orbit {:.1} x {:.1}",
            ha / NM,
            hp / NM
        );
        // Table 7-II: 62.9 n.mi., 5,333.8 ft/s.
        assert!((h - 62.9).abs() < 3.0, "{h}");
        assert!((v - 5_333.8).abs() < 15.0, "{v}");
    }

    #[test]
    fn the_ground_solves_doi_onto_phase_05_s_start() {
        let fuel = FuelMargin::default();
        let mut start = start_state(fuel);
        // A perturbed state: a metre per second off.
        start.velocity = start.velocity + Vec3::new(0.0, 0.3, 0.5);
        let pad = solve(&start, START, fuel);
        let (_, end, _) = fly(&start, START, pad.dv);
        let (dr, _) = miss(&end, fuel);
        assert!(dr < 100.0, "{dr}");
        println!(
            "PAD {:?} ft/s, {:.1} s, {:.1} x {:.1}",
            pad.dv_ft(),
            pad.burn_time,
            pad.orbit.0 / NM,
            pad.orbit.1 / NM
        );
        // From the unperturbed start, the PAD is Apollo 11's within a foot per second.
        let pad = solve(&start_state(fuel), START, fuel);
        let ft = pad.dv_ft();
        assert!((pad.dvt() - FLOWN.0).abs() < 1.0, "{}", pad.dvt());
        assert!(
            (ft[0] - PAD_DV[0]).abs() < 1.5 && (ft[2] - PAD_DV[2]).abs() < 1.5,
            "{ft:?}"
        );
        assert!(
            (pad.orbit.1 / NM - PAD_ORBIT.1).abs() < 1.0,
            "{}",
            pad.orbit.1 / NM
        );
    }
}
