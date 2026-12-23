//! The debrief of a flight (APS-73): how it ended, how far from the target, the propellant left,
//! the touchdown speed and a score; and the Apollo 11 profile to compare its trace with.
//!
//! The profile is a set of points, each from a source:
//! - [SRC-08] table 5-III: PDI at 102:33:05, 49,376 ft; tables 9-XIII to 9-XV: 18,184 lb of
//!   descent propellant loaded;
//! - [SRC-06], the Apollo Lunar Surface Journal's landing page (read on 2026-12-16): the
//!   commentary's altitudes after 102:38:32 (33,500 ft), 102:39:50 (21,000), 102:40:47 (16,000)
//!   and 102:40:55 (13,500); the crew's call-outs from "5000 … 100 feet per second" at 102:41:51
//!   to "20 feet, down a half" at 102:45:25; "Contact Light" at 102:45:40; "Eight percent" at
//!   102:44:00, the low-level light latched at 5.6 % at 102:44:31, "Five percent" at 102:44:45;
//!   "about 770 pounds of fuel remaining" at landing, from post-flight analysis.
//!   The commentary's altitudes stand between two lines of the transcript; they are placed at the
//!   earlier one, which may put them up to 20 s early.
//!   Aldrin's "You're at 7000" (102:41:10) is left out: no unit, and 6,500 ft below the
//!   commentary's altitude 15 s earlier.
//!
//! The descent propellant at PDI is this simulation's (table B-1 less DOI, see
//! [`crate::scenario`]). Altitudes are above the landing-site sphere; the call-outs read the
//! radar, above the local ground.
//!
//! Apollo 12's profile (APS-106) is drawn the same way from [SRC-32] and [SRC-33]:
//! - [SRC-32] table 5-III: PDI at 110:20:38, 8.0 n.mi.; table 4-I: P66 at 110:30:50, 368 ft,
//!   −8.8 ft/s; contact at 110:32:36; §8.13: 1,175 lb of the 18,429 lb load left at cutoff;
//! - [SRC-33]: the crew's call-outs, from Conrad's "48,000" at 110:21:39 to Bean's "18 feet,
//!   coming down at 2" at 110:32:29; the fuel percentages Bean read from 110:29:36 (15 %) to
//!   110:31:31 (9 %). Where a line calls several values, the first is placed at its time.
//!   The low-level light's 5.6 % (110:31:59.6) is left out: slosh lit it early [SRC-32 §8.8.3].
//!
//! Apollo 11's ascent (APS-102) is drawn from [SRC-38] and [SRC-08]: lift-off at 124:22:00.8;
//! the crew's call-outs "36 feet per second up" at 124:22:09, "150 up … 9000" at 124:23:37,
//! "170 up … 14,000" at 124:24:06 and "185" at 124:24:38 [SRC-38]; the insertion at the shutdown,
//! 124:29:17, at 60,300 ft and 32 ft/s, with 402 lb of the 5,238 lb of ascent propellant left
//! [SRC-08 table 5-V, §5.6 and the mass properties]. Where a line calls several values, the
//! first is placed at its time.
//!
//! Apollo 11's rendezvous (APS-103) is charted on the range and range rate the crew called
//! [SRC-39]: Armstrong's "at 49,000 feet we're supposed to be 65 feet per second" (127:26:37, the
//! braking gate); Collins' "closing at 32 feet per second and a mile-and-a-half" (127:41:21) and
//! "0.7 mile and I got you at 31 feet per second" (127:43:43); Armstrong's "about 11 feet a
//! second coming in" (127:46:13, no range given) and "We're station-keeping" (127:52:05).
//! Armstrong's "8.2 miles, 40 feet per second" (127:36:14) is left out: 8.2 n.mi. five minutes
//! before 1.5 n.mi. at 32 ft/s cannot be, and the unit is not said. No RCS reading was called.
//!
//! The score is a game rule, not a historical one: see [`score`], [`ascent_score`] and
//! [`rendezvous_score`]; phase 06's is the stay's ([`crate::surface::Stay::end`]).

use crate::{
    insertion::Insertion,
    mission::{self, Mission},
    moon::LANDING_SITE_RADIUS,
    rendezvous::{BRAKING, BurnRecord},
    scenario::{Flight, FuelMargin, descent_loaded, masses},
    touchdown::Outcome,
    undocking::DoiBurn,
};

/// A mission's reference points: altitude (ft), altitude rate (ft/s) and descent propellant
/// (percent of the load), each by GET (s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    /// Altitude, ft.
    pub altitude: &'static [(f64, f64)],
    /// Altitude rate, ft/s, negative down.
    pub rate: &'static [(f64, f64)],
    /// Descent propellant after PDI, percent of the load.
    pub fuel: &'static [(f64, f64)],
}

/// Apollo 11's profile.
pub const APOLLO11: Profile = Profile {
    altitude: &ALTITUDE,
    rate: &RATE,
    fuel: &FUEL,
};

/// Apollo 12's profile.
pub const APOLLO12: Profile = Profile {
    altitude: &ALTITUDE_12,
    rate: &RATE_12,
    fuel: &FUEL_12,
};

/// Apollo 14's profile.
pub const APOLLO14: Profile = Profile {
    altitude: &ALTITUDE_14,
    rate: &RATE_14,
    fuel: &FUEL_14,
};

/// Apollo 14's altitude, ft: PDI [SRC-35 table 6-III], then Mitchell's call-outs [SRC-36], then
/// touchdown at 108:15:09.
pub const ALTITUDE_14: [(f64, f64); 14] = [
    (get(108, 2, 26) + 0.5, 7.8 * 1852.0 / FT),
    (get(108, 10, 23), 14_000.0),
    (get(108, 11, 44), 3_000.0),
    (get(108, 11, 57), 2_000.0),
    (get(108, 12, 11), 1_500.0),
    (get(108, 12, 23), 1_000.0),
    (get(108, 12, 56), 500.0),
    (get(108, 13, 7), 340.0),
    (get(108, 13, 38), 170.0),
    (get(108, 14, 28), 110.0),
    (get(108, 14, 43), 90.0),
    (get(108, 14, 55), 50.0),
    (get(108, 14, 59), 40.0),
    (get(108, 15, 9) + 0.3, 0.0),
];

/// Apollo 14's altitude rate, ft/s, from Mitchell's call-outs [SRC-36].
pub const RATE_14: [(f64, f64); 8] = [
    (get(108, 11, 46), -75.0),
    (get(108, 11, 57), -48.0),
    (get(108, 12, 23), -27.0),
    (get(108, 12, 56), -16.0),
    (get(108, 13, 38), -2.0),
    (get(108, 14, 28), -3.0),
    (get(108, 14, 43), -5.0),
    (get(108, 14, 59), -3.0),
];

/// Apollo 14's descent propellant, percent: Mitchell's call-outs [SRC-36], then the 794.0 lb of
/// the 18,417.2 lb load left at engine cutoff, 108:15:11 [SRC-35 §8.11.1].
pub const FUEL_14: [(f64, f64); 6] = [
    (get(108, 12, 56), 10.0),
    (get(108, 13, 26), 9.0),
    (get(108, 13, 38), 8.0),
    (get(108, 14, 1), 7.0),
    (get(108, 14, 35), 6.0),
    (get(108, 15, 11), 794.0 / 18_417.2 * 100.0),
];

/// One foot, m.
const FT: f64 = 0.3048;

/// Apollo 11's ascent profile.
pub const APOLLO11_ASCENT: Profile = Profile {
    altitude: &ALTITUDE_ASCENT,
    rate: &RATE_ASCENT,
    fuel: &FUEL_ASCENT,
};

/// Apollo 11's ascent altitude, ft, by GET (s) [SRC-38, SRC-08].
pub const ALTITUDE_ASCENT: [(f64, f64); 4] = [
    (get(124, 22, 0) + 0.8, 0.0),
    (get(124, 23, 37), 9_000.0),
    (get(124, 24, 6), 14_000.0),
    (get(124, 29, 17), 60_300.0),
];

/// Apollo 11's ascent altitude rate, ft/s, by GET (s) [SRC-38, SRC-08].
pub const RATE_ASCENT: [(f64, f64); 5] = [
    (get(124, 22, 9), 36.0),
    (get(124, 23, 37), 150.0),
    (get(124, 24, 6), 170.0),
    (get(124, 24, 38), 185.0),
    (get(124, 29, 17), 32.0),
];

/// Apollo 11's ascent propellant, percent of the load, by GET (s): full at lift-off, 402 of
/// 5,238 lb at the shutdown [SRC-08].
pub const FUEL_ASCENT: [(f64, f64); 2] = [
    (get(124, 22, 0) + 0.8, 100.0),
    (get(124, 29, 17), 402.0 / 5_238.0 * 100.0),
];

/// Apollo 11's rendezvous profile: range, ft, and range rate, ft/s, from the crew's calls
/// [SRC-39]; no RCS points.
pub const APOLLO11_RENDEZVOUS: Profile = Profile {
    altitude: &RANGE_RENDEZVOUS,
    rate: &RATE_RENDEZVOUS,
    fuel: &[],
};

/// Apollo 11's range to Columbia, ft, by GET (s) [SRC-39].
pub const RANGE_RENDEZVOUS: [(f64, f64); 4] = [
    (get(127, 26, 37), 49_000.0),
    (get(127, 41, 21), 1.5 * 1852.0 / FT),
    (get(127, 43, 43), 0.7 * 1852.0 / FT),
    (get(127, 52, 5), 0.0),
];

/// Apollo 11's range rate, ft/s, negative closing, by GET (s) [SRC-39].
pub const RATE_RENDEZVOUS: [(f64, f64); 5] = [
    (get(127, 26, 37), -65.0),
    (get(127, 41, 21), -32.0),
    (get(127, 43, 43), -31.0),
    (get(127, 46, 13), -11.0),
    (get(127, 52, 5), 0.0),
];

/// GET in seconds from hours, minutes and seconds.
const fn get(h: u32, m: u32, s: u32) -> f64 {
    (h * 3600 + m * 60 + s) as f64
}

/// Apollo 11's altitude, ft, by GET (s) [SRC-08, SRC-06].
pub const ALTITUDE: [(f64, f64); 30] = [
    (get(102, 33, 5), 49_376.0),
    (get(102, 38, 32), 33_500.0),
    (get(102, 39, 50), 21_000.0),
    (get(102, 40, 47), 16_000.0),
    (get(102, 40, 55), 13_500.0),
    (get(102, 41, 51), 5_000.0),
    (get(102, 42, 13), 3_000.0),
    (get(102, 42, 24), 2_000.0),
    (get(102, 42, 37), 1_000.0),
    (get(102, 43, 1), 750.0),
    (get(102, 43, 7), 700.0),
    (get(102, 43, 11), 600.0),
    (get(102, 43, 16), 540.0),
    (get(102, 43, 26), 400.0),
    (get(102, 43, 33), 350.0),
    (get(102, 43, 35), 330.0),
    (get(102, 43, 46), 300.0),
    (get(102, 43, 52), 270.0),
    (get(102, 44, 7), 250.0),
    (get(102, 44, 16), 220.0),
    (get(102, 44, 24), 200.0),
    (get(102, 44, 31), 160.0),
    (get(102, 44, 40), 120.0),
    (get(102, 44, 45), 100.0),
    (get(102, 44, 54), 75.0),
    (get(102, 45, 8), 60.0),
    (get(102, 45, 17), 40.0),
    (get(102, 45, 21), 30.0),
    (get(102, 45, 25), 20.0),
    (get(102, 45, 40), 0.0),
];

/// Apollo 11's altitude rate, ft/s, negative down, by GET (s): the crew's call-outs [SRC-06].
pub const RATE: [(f64, f64); 24] = [
    (get(102, 41, 51), -100.0),
    (get(102, 42, 13), -70.0),
    (get(102, 42, 24), -50.0),
    (get(102, 42, 37), -30.0),
    (get(102, 43, 1), -23.0),
    (get(102, 43, 7), -21.0),
    (get(102, 43, 11), -19.0),
    (get(102, 43, 16), -15.0),
    (get(102, 43, 26), -9.0),
    (get(102, 43, 33), -4.0),
    (get(102, 43, 35), -3.5),
    (get(102, 43, 46), -3.5),
    (get(102, 43, 52), -1.5),
    (get(102, 44, 7), -2.5),
    (get(102, 44, 16), -3.5),
    (get(102, 44, 24), -4.5),
    (get(102, 44, 26), -5.5),
    (get(102, 44, 31), -6.5),
    (get(102, 44, 33), -5.5),
    (get(102, 44, 45), -3.5),
    (get(102, 44, 54), -0.5),
    (get(102, 45, 8), -2.5),
    (get(102, 45, 17), -2.5),
    (get(102, 45, 25), -0.5),
];

/// Apollo 11's descent propellant, percent of the load, by GET (s), after the PDI point
/// ([`fuel_profile`]): the call-outs, then about 770 lb left at contact, of 18,184 lb loaded
/// [SRC-06; SRC-08 tables 9-XIII to 9-XV].
pub const FUEL: [(f64, f64); 4] = [
    (get(102, 44, 0), 8.0),
    (get(102, 44, 31), 5.6),
    (get(102, 44, 45), 5.0),
    (get(102, 45, 40), 770.0 / 18_184.0 * 100.0),
];

/// Apollo 12's altitude, ft, by GET (s) [SRC-32, SRC-33].
pub const ALTITUDE_12: [(f64, f64); 25] = [
    (get(110, 20, 38), 8.0 * 1852.0 / FT),
    (get(110, 21, 39), 48_000.0),
    (get(110, 23, 10), 44_700.0),
    (get(110, 25, 22), 35_000.0),
    (get(110, 27, 57), 19_000.0),
    (get(110, 28, 43), 12_000.0),
    (get(110, 28, 55), 10_000.0),
    (get(110, 29, 10), 7_000.0),
    (get(110, 29, 36), 3_500.0),
    (get(110, 29, 55), 2_000.0),
    (get(110, 29, 58), 1_800.0),
    (get(110, 30, 8), 1_200.0),
    (get(110, 30, 38), 530.0),
    (get(110, 30, 48), 400.0),
    (get(110, 30, 50), 368.0),
    (get(110, 30, 56), 330.0),
    (get(110, 30, 58), 300.0),
    (get(110, 31, 6), 257.0),
    (get(110, 31, 23), 200.0),
    (get(110, 31, 31), 190.0),
    (get(110, 32, 4), 50.0),
    (get(110, 32, 7), 46.0),
    (get(110, 32, 10), 42.0),
    (get(110, 32, 29), 18.0),
    (get(110, 32, 36), 0.0),
];

/// Apollo 12's altitude rate, ft/s, negative down, by GET (s) [SRC-32, SRC-33].
pub const RATE_12: [(f64, f64); 12] = [
    (get(110, 21, 39), -20.0),
    (get(110, 23, 10), -53.0),
    (get(110, 28, 9), -135.0),
    (get(110, 29, 36), -99.0),
    (get(110, 30, 8), -30.0),
    (get(110, 30, 50), -8.8),
    (get(110, 30, 56), -4.0),
    (get(110, 30, 58), -5.0),
    (get(110, 31, 6), -5.0),
    (get(110, 31, 23), -3.0),
    (get(110, 32, 10), -3.0),
    (get(110, 32, 29), -2.0),
];

/// Apollo 12's descent propellant, percent of the load, by GET (s): Bean's readings, then
/// 1,175 lb of 18,429 lb at cutoff [SRC-33; SRC-32 §8.13].
pub const FUEL_12: [(f64, f64); 6] = [
    (get(110, 29, 36), 15.0),
    (get(110, 30, 8), 14.0),
    (get(110, 30, 58), 11.0),
    (get(110, 31, 6), 10.0),
    (get(110, 31, 31), 9.0),
    (get(110, 32, 36), 1_175.0 / 18_429.0 * 100.0),
];

/// `mission`'s descent propellant, percent of the load: at PDI (this simulation's initial load),
/// then its profile's points.
pub fn fuel_profile(mission: Mission) -> Vec<(f64, f64)> {
    fuel_profile_of(mission, false)
}

/// The propellant points of `mission`'s descent, or of its ascent when `ascent` (APS-102).
pub fn fuel_profile_of(mission: Mission, ascent: bool) -> Vec<(f64, f64)> {
    if let Some(a) = mission.ascent().filter(|_| ascent) {
        return a.profile.fuel.to_vec();
    }
    let d: &mission::Descent = mission.descent();
    let pdi = masses(d, FuelMargin::Apollo11).descent / descent_loaded(d) * 100.0;
    let mut points = vec![(d.pdi.as_secs_f64(), pdi)];
    points.extend(d.profile.fuel);
    points
}

/// How a flight did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Debrief {
    /// How it ended; `None` while in flight.
    pub outcome: Option<Outcome>,
    /// The target's name: "target", or "Surveyor III" for Apollo 12.
    pub target: &'static str,
    /// Distance from the target over the surface, m.
    pub distance: f64,
    /// Descent propellant left, percent of the mission's load.
    pub fuel: f64,
    /// Vertical speed at touchdown, ft/s down; `None` before.
    pub speed: Option<f64>,
    /// Out of 100; `None` while in flight.
    pub score: Option<u8>,
    /// In an ascent, the insertion once the engine has cut off (APS-102).
    pub insertion: Option<Insertion>,
}

impl Debrief {
    /// The debrief of `flight` as it is now.
    pub fn of(flight: &Flight) -> Self {
        if let Some(stay) = flight.stay() {
            // Phase 06 (APS-124): the platform against the lift-off orientation; the score is
            // the stay's (research R7).
            let s = flight.sim.state();
            let outcome = flight.sim.touchdown().assessment().map(|a| a.outcome);
            let ascent = flight.options().mission.ascent();
            return Debrief {
                target: "lift-off orientation",
                outcome,
                distance: 0.0,
                fuel: ascent.map_or(0.0, |a| {
                    s.masses.ascent / (a.ascent_propellant * 0.453_592_37) * 100.0
                }),
                speed: None,
                score: stay.score.map(|n| u8::try_from(n.min(100)).unwrap_or(100)),
                insertion: None,
            };
        }
        if let Some(ground) = flight.undocking() {
            let s = flight.sim.state();
            let outcome = flight.sim.touchdown().assessment().map(|a| a.outcome);
            let descent = flight.options().mission.descent();
            return Debrief {
                target: "phase 05's start",
                outcome,
                distance: ground.end_miss.map_or(0.0, |(position, _)| position),
                fuel: s.masses.descent / descent_loaded(descent) * 100.0,
                speed: None,
                score: outcome.map(|o| doi_score(o, ground.burn.as_ref(), ground.end_miss)),
                insertion: None,
            };
        }
        if let Some(rendezvous) = flight.options().rendezvous() {
            let s = flight.sim.state();
            let outcome = flight.sim.touchdown().assessment().map(|a| a.outcome);
            let rcs = s.masses.rcs_total() / (rendezvous.rcs * 0.453_592_37) * 100.0;
            return Debrief {
                target: "Columbia",
                outcome,
                distance: flight.relative().map_or(0.0, |r| r.range),
                fuel: rcs,
                speed: None,
                score: outcome.map(|o| rendezvous_score(o, flight.burns(), rcs)),
                insertion: None,
            };
        }
        if let Some(ascent) = flight.options().ascent() {
            let s = flight.sim.state();
            let assessment = flight.sim.touchdown().assessment();
            let outcome = assessment.map(|a| a.outcome);
            let insertion = flight.insertion();
            return Debrief {
                target: "insertion target",
                outcome,
                distance: 0.0,
                fuel: s.masses.ascent / (ascent.ascent_propellant * 0.453_592_37) * 100.0,
                speed: None,
                score: outcome.map(|o| ascent_score(o, insertion.as_ref())),
                insertion,
            };
        }
        let s = flight.sim.state();
        let up = s.position * (1.0 / s.position.norm());
        let target = up - crate::math::Vec3::new(1.0, 0.0, 0.0);
        let distance = target.norm() * LANDING_SITE_RADIUS;
        let descent = flight.options().mission.descent();
        let fuel = s.masses.descent / descent_loaded(descent) * 100.0;
        let assessment = flight.sim.touchdown().assessment();
        let outcome = assessment.map(|a| a.outcome);
        let speed = assessment.map(|a| a.vertical / FT);
        Debrief {
            target: descent.target_name,
            outcome,
            distance,
            fuel,
            speed,
            score: outcome.map(|o| score(o, distance, fuel, speed.unwrap_or(0.0))),
            insertion: None,
        }
    }
}

/// The score, out of 100: a game rule, not a historical one. Nothing for a crash, a tip-over, an
/// abort or dry tanks; else 40 for a nominal landing (20 for a hard one), up to 30 for accuracy
/// (30 at the target, nothing at 1 km or more from it, `distance` in m), up to 20 for the
/// propellant left (20 at 10 % of the load or more, `fuel` in percent), up to 10 for softness
/// (10 at rest, nothing at 10 ft/s down or more, `speed` in ft/s).
pub fn score(outcome: Outcome, distance: f64, fuel: f64, speed: f64) -> u8 {
    let base = match outcome {
        Outcome::Nominal => 40.0,
        Outcome::HardLanding => 20.0,
        _ => return 0,
    };
    let share = |x: f64| x.clamp(0.0, 1.0);
    let total = base
        + 30.0 * share(1.0 - distance / 1_000.0)
        + 20.0 * share(fuel / 10.0)
        + 10.0 * share(1.0 - speed.abs() / 10.0);
    // At most 100: the cast cannot truncate.
    total.round() as u8
}

/// The ascent's score, out of 100: a game rule. Nothing short of an orbit; else 40 for the
/// orbit, up to 25 for the altitude (25 at 60,000 ft, nothing 5,000 ft off), up to 25 for the
/// horizontal velocity (25 at Apollo 11's target, 5,534.9 ft/s, nothing 50 ft/s off), up to 10
/// for the propellant left (10 at 7.7 %, Apollo 11's, or more).
pub fn ascent_score(outcome: Outcome, insertion: Option<&Insertion>) -> u8 {
    let (Outcome::Orbit, Some(i)) = (outcome, insertion) else {
        return 0;
    };
    let share = |x: f64| x.clamp(0.0, 1.0);
    let total = 40.0
        + 25.0 * share(1.0 - (i.altitude - 60_000.0).abs() / 5_000.0)
        + 25.0 * share(1.0 - (i.horizontal - 5_534.9).abs() / 50.0)
        + 10.0 * share(i.propellant / (402.0 / 5_238.0 * 100.0));
    total.round() as u8
}

/// Undocking and DOI's score, out of 100 (APS-123, research R10): a game rule. Nothing short of
/// the descent orbit; else 40, up to 30 for the perilune (30 within 2 n.mi. of the PAD's 8.5,
/// 5 less per n.mi. beyond), up to 30 for the end state (30 within 2 km of phase 05's start, 3
/// less per km beyond).
pub fn doi_score(outcome: Outcome, burn: Option<&DoiBurn>, end_miss: Option<(f64, f64)>) -> u8 {
    let (Outcome::DescentOrbit, Some(burn)) = (outcome, burn) else {
        return 0;
    };
    let perilune = burn.orbit.1 / crate::doi::NAUTICAL_MILE;
    let off = ((perilune - crate::doi::PAD_ORBIT.1).abs() - 2.0).max(0.0);
    let perilune_points = (30.0 - 5.0 * off).max(0.0);
    let miss_km = end_miss.map_or(f64::INFINITY, |(position, _)| position / 1_000.0);
    let end_points = (30.0 - 3.0 * (miss_km - 2.0).max(0.0)).max(0.0);
    (40.0 + perilune_points + end_points).round() as u8
}

/// Whether a burn flown is within the full-flight tests' tolerance of Apollo 11's: CSI within
/// 5 ft/s of 51.5, CDH within 8 of 19.9, TPI within 6 of 25.1, a midcourse below 5.
pub fn burn_within(burn: &BurnRecord) -> bool {
    match burn.name {
        "CSI" => (burn.total - 51.5).abs() < 5.0,
        "CDH" => (burn.total - 19.9).abs() < 8.0,
        "TPI" => (burn.total - 25.1).abs() < 6.0,
        _ => burn.total < 5.0,
    }
}

/// The rendezvous' score, out of 100: a game rule. Nothing short of station-keeping; else 40,
/// plus 12 for each of CSI, CDH, TPI, MCC1 and MCC2 flown within [`burn_within`] (a midcourse
/// too small to fly counts as within), less up to 20 for the RCS: nothing off with half the
/// propellant left (`rcs`, percent of what the ascent left), 20 off when it is empty.
pub fn rendezvous_score(outcome: Outcome, burns: &[BurnRecord], rcs: f64) -> u8 {
    if outcome != Outcome::StationKeeping {
        return 0;
    }
    let within = ["CSI", "CDH", "TPI", "MCC1", "MCC2"]
        .iter()
        .filter(|&&name| {
            let flown = burns.iter().find(|b| b.name == name && b.name != BRAKING);
            match flown {
                Some(b) => burn_within(b),
                None => name.starts_with("MCC"),
            }
        })
        .count();
    let overuse = (1.0 - rcs / 50.0).clamp(0.0, 1.0) * 20.0;
    let total = 40.0 + 12.0 * within as f64 - overuse;
    total.round().clamp(0.0, 100.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::{Options, START};
    use apollosim_agc::dsky::Key;

    #[test]
    fn doi_scores_the_perilune_and_the_end_state() {
        let burn = DoiBurn {
            start: 0.0,
            duration: 30.0,
            components: [-75.8, 0.0, 9.8],
            total: 76.4,
            orbit: (57.2 * 1852.0, 8.5 * 1852.0),
        };
        let perfect = doi_score(Outcome::DescentOrbit, Some(&burn), Some((500.0, 0.5)));
        assert_eq!(perfect, 100);
        let low = DoiBurn {
            orbit: (57.2 * 1852.0, 4.5 * 1852.0),
            ..burn
        };
        // 2 n.mi. beyond the tolerance, 4 km beyond: 40 + 20 + 18.
        assert_eq!(
            doi_score(Outcome::DescentOrbit, Some(&low), Some((6_000.0, 3.0))),
            78
        );
        assert_eq!(doi_score(Outcome::NoDoi, Some(&burn), Some((0.0, 0.0))), 0);
        assert_eq!(doi_score(Outcome::DescentOrbit, None, None), 0);
    }

    #[test]
    fn the_profile_is_in_time_order_and_falls() {
        for m in Mission::ALL {
            let p = m.descent().profile;
            for series in [p.altitude, p.rate, p.fuel, &fuel_profile(m)] {
                assert!(series.windows(2).all(|w| w[0].0 < w[1].0), "{series:?}");
            }
            assert!(p.altitude.windows(2).all(|w| w[0].1 > w[1].1));
            assert!(p.rate.iter().all(|&(_, r)| r < 0.0));
            assert_eq!(p.altitude[0].0, m.descent().pdi.as_secs_f64());
        }
        assert_eq!(ALTITUDE[0].1, 49_376.0);
        assert_eq!(ALTITUDE[29].0, get(102, 45, 40));
        assert_eq!(ALTITUDE_12[24].0, get(110, 32, 36));
        let fuel12 = fuel_profile(Mission::Apollo12);
        assert!((fuel12[0].1 - 98.6).abs() < 0.1, "{fuel12:?}");
        assert!((fuel12[6].1 - 6.38).abs() < 0.01);
        let fuel = fuel_profile(Mission::Apollo11);
        assert!((fuel[0].1 - 98.5).abs() < 0.5, "{fuel:?}");
        assert!((fuel[4].1 - 4.23).abs() < 0.01);
    }

    #[test]
    fn the_ascent_profile_rises_in_time_order() {
        let p = Mission::Apollo11.ascent().unwrap().profile;
        for series in [p.altitude, p.rate, p.fuel] {
            assert!(series.windows(2).all(|w| w[0].0 < w[1].0), "{series:?}");
        }
        assert!(p.altitude.windows(2).all(|w| w[0].1 < w[1].1));
        assert!(p.rate.iter().all(|&(_, r)| r > 0.0));
        assert_eq!(fuel_profile_of(Mission::Apollo11, true), p.fuel);
        assert_eq!(
            fuel_profile_of(Mission::Apollo12, true),
            fuel_profile(Mission::Apollo12)
        );
    }

    #[test]
    fn the_rendezvous_score_rule() {
        let burn = |name: &'static str, total: f64| BurnRecord {
            name,
            start: 0.0,
            components: [total, 0.0, 0.0],
            total,
        };
        let apollo11 = [
            burn("CSI", 51.5),
            burn("CDH", 19.9),
            burn("TPI", 25.1),
            burn("MCC1", 1.0),
            burn("MCC2", 1.3),
            burn(BRAKING, 30.0),
        ];
        assert_eq!(
            rendezvous_score(Outcome::StationKeeping, &apollo11, 60.0),
            100
        );
        assert_eq!(
            rendezvous_score(Outcome::StationKeeping, &apollo11, 25.0),
            90
        );
        assert_eq!(
            rendezvous_score(Outcome::StationKeeping, &apollo11, 0.0),
            80
        );
        // No midcourse needed: still within.
        assert_eq!(
            rendezvous_score(Outcome::StationKeeping, &apollo11[..3], 60.0),
            100
        );
        // A CDH far off, no TPI.
        let poor = [burn("CSI", 51.5), burn("CDH", 40.0)];
        assert_eq!(rendezvous_score(Outcome::StationKeeping, &poor, 60.0), 76);
        assert_eq!(
            rendezvous_score(Outcome::MissedRendezvous, &apollo11, 60.0),
            0
        );
        assert!(burn_within(&burn("TPI", 30.0)) && !burn_within(&burn("TPI", 32.0)));
        // Apollo 11's call-outs are in time order, closing.
        let p = APOLLO11_RENDEZVOUS;
        assert!(
            p.altitude
                .windows(2)
                .all(|w| w[0].0 < w[1].0 && w[0].1 > w[1].1)
        );
        assert!(
            p.rate
                .windows(2)
                .all(|w| w[0].0 < w[1].0 && w[0].1 <= w[1].1)
        );
    }

    #[test]
    fn the_ascent_score_rule() {
        let perfect = Insertion {
            get: 0.0,
            altitude: 60_000.0,
            radial: 32.0,
            horizontal: 5_534.9,
            apolune: 45.0,
            perilune: 9.0,
            propellant: 8.0,
        };
        assert_eq!(ascent_score(Outcome::Orbit, Some(&perfect)), 100);
        let off = Insertion {
            altitude: 65_000.0,
            horizontal: 5_600.0,
            propellant: 0.0,
            ..perfect
        };
        assert_eq!(ascent_score(Outcome::Orbit, Some(&off)), 40);
        assert_eq!(ascent_score(Outcome::NoOrbit, Some(&perfect)), 0);
        assert_eq!(ascent_score(Outcome::Crash, None), 0);
    }

    #[test]
    fn the_score_rule() {
        assert_eq!(score(Outcome::Nominal, 0.0, 10.0, 0.0), 100);
        assert_eq!(score(Outcome::Nominal, 2_000.0, 0.0, 12.0), 40);
        assert_eq!(
            score(Outcome::HardLanding, 500.0, 5.0, 5.0),
            20 + 15 + 10 + 5
        );
        for o in [
            Outcome::Crash,
            Outcome::TipOver,
            Outcome::Abort,
            Outcome::FuelExhausted,
        ] {
            assert_eq!(score(o, 0.0, 50.0, 0.0), 0);
        }
    }

    #[test]
    fn in_flight_there_is_no_score_and_the_no_input_landing_scores_well() {
        let mut flight = Flight::apollo11(Options::default());
        let d = Debrief::of(&flight);
        assert_eq!((d.outcome, d.score, d.speed), (None, None, None));
        assert!(d.distance > 400_000.0, "{d:?}");
        assert!(flight.trace()[0].get == START.as_secs_f64());
        while flight.at_rest().is_none() {
            flight.step();
            let display = *flight.display();
            if display.flashing && (display.verb.text() == "99" || display.noun.text() == "64") {
                flight.key(Key::Pro.input());
            }
        }
        let d = Debrief::of(&flight);
        assert_eq!(d.outcome, Some(Outcome::Nominal), "{d:?}");
        assert!(d.distance < 1_000.0 && d.fuel > 0.0, "{d:?}");
        assert!(d.score.unwrap() >= 70, "{d:?}");
    }
}
