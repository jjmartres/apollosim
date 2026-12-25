//! The lunar surface (APS-124): Apollo 11's phase 06, Eagle's stay at Tranquility Base from just
//! after touchdown to the ascent's start, flown on the computer's side: the lunar surface
//! alignments (P57) with the alignment optical telescope, the stay's events as a timeline the
//! crew jumps through [SRC-49, SRC-08].
//!
//! The platform is inertial: the site turns under it with the Moon, about 0.55° an hour, and its
//! gyros drift at a constant rate per axis that reproduces Apollo 11's drift check (the torquing
//! of 122:17:07, −0.699°, +0.695°, −0.628°, after 18.02 hours: research R3). It starts on the
//! REFSMMAT with a small misalignment (a placeholder). The REFSMMAT is the lift-off orientation,
//! the site's axes at the ascent's TIG: Apollo 11's landing site alignment of 104:16 torqued
//! 0.28° and the lift-off one 0.09° [SRC-08 table 9.6-I], so the platform held about that
//! orientation all the stay. The site turns away from it, some 12° by the end.
//!
//! The alignments are followed on the DSKY (the option, the technique, N05 and N93 as shown), so
//! that both computers are judged alike. At 124:18:00, phase 07's start, the platform is compared
//! with the lift-off orientation: the site's axes at the ascent's TIG, 124:22:00, held inertial.

use std::time::Duration;

use apollosim_agc::dsky::Display;

use crate::{capcom::Callout, imu::Platform, math::Quat, math::Vec3, sky, touchdown::Outcome};

const fn get(h: u64, m: u64, s: u64) -> Duration {
    Duration::from_secs(h * 3600 + m * 60 + s)
}

/// GET at the phase's start: just after touchdown (102:45:39.9) and "The Eagle has landed"
/// (102:45:58) [SRC-08, SRC-49].
pub const START: Duration = get(102, 46, 0);
/// GET at the phase's end: phase 07's start, four minutes before the ascent's TIG.
pub const END: Duration = get(124, 18, 0);
/// The ascent's time of ignition [SRC-49 ascent PAD, 122:51:36].
pub const TIG: Duration = get(124, 22, 0);

/// The platform's misalignment from the site's axes at the start, degrees about its axes (a
/// placeholder, research R3).
pub const MISALIGNMENT: [f64; 3] = [0.05, -0.08, 0.03];
/// The gyros' drift, degrees an hour about the stable member's axes (research R3): Apollo 11's
/// drift check torquing over 18.02 hours, reversed.
pub const DRIFT: [f64; 3] = [0.699 / 18.02, -0.695 / 18.02, 0.628 / 18.02];
/// Ready for lift-off within this angle of the lift-off orientation, degrees (research R7).
pub const READY_WITHIN: f64 = 0.1;

/// The calls of the stay, in order: when and what [SRC-49].
pub const CALLS: &[(Duration, Callout)] = &[
    (get(102, 47, 6), Callout::EagleStayForT1),
    (get(102, 51, 45), Callout::StayForT2),
    (get(104, 21, 16), Callout::StayForT3),
    (get(108, 22, 6), Callout::GoForDepress),
    (get(109, 7, 33), Callout::HatchOpen),
    (get(109, 24, 23), Callout::SmallStep),
    (get(111, 39, 13), Callout::HatchClosed),
    (get(112, 49, 53), Callout::WeightAfterJettison),
    (get(114, 52, 51), Callout::FinalGoodNight),
    (get(121, 40, 36), Callout::WakeUp),
    (get(121, 43, 1), Callout::SomeVectors),
    (get(122, 45, 52), Callout::WaitOnThatP57),
    (get(122, 51, 36), Callout::AscentPad),
    (get(122, 54, 52), Callout::CsiPad),
    (get(123, 18, 43), Callout::SiriusAndRigel),
];

/// The jumps before the first alignment: to just before T2.
const BEFORE_FIRST: &[Duration] = &[get(102, 51, 40)];
/// The jumps after the first alignment, to the drift check.
const BEFORE_DRIFT_CHECK: &[Duration] = &[
    get(104, 21, 10),
    get(108, 22, 0),
    get(109, 7, 30),
    get(109, 24, 10),
    get(111, 39, 10),
    get(112, 49, 50),
    get(114, 52, 45),
    get(121, 40, 30),
    get(121, 51, 0),
];
/// The jumps after the drift check, to the lift-off alignment.
const BEFORE_LIFT_OFF: &[Duration] = &[
    get(122, 45, 45),
    get(122, 51, 30),
    get(122, 54, 45),
    get(123, 18, 40),
    get(123, 31, 0),
];

/// Apollo 11's alignments on the surface that the phase flies [SRC-49, SRC-08 table 9.6-I]:
/// the option, the technique, N05 (degrees), N93 (degrees).
pub const APOLLO_11: [(u8, u8, f64, [f64; 3]); 3] = [
    (3, 2, 0.09, [-0.167, 0.186, 0.014]),
    (3, 3, 0.07, [-0.699, 0.695, -0.628]),
    (4, 3, 0.11, [0.089, 0.067, -0.041]),
];

/// The phase's alignments as Apollo 11 flew them: option, technique, the stars it used or
/// planned, by catalogue number (research R2): Rigel and Navi; Capella; Capella.
pub const PLAN: [(u8, u8, &[u8]); 3] = [(3, 2, &[10, 3]), (3, 3, &[11]), (4, 3, &[11])];

/// The flight software's 37 navigation stars, by catalogue number from 1 [SRC-42].
pub const NAMES: [&str; 37] = [
    "Alpheratz",
    "Diphda",
    "Navi",
    "Achernar",
    "Polaris",
    "Acamar",
    "Menkar",
    "Mirfak",
    "Aldebaran",
    "Rigel",
    "Capella",
    "Canopus",
    "Sirius",
    "Procyon",
    "Regor",
    "Dnoces",
    "Alphard",
    "Regulus",
    "Denebola",
    "Gienah",
    "Acrux",
    "Spica",
    "Alkaid",
    "Menkent",
    "Arcturus",
    "Alphecca",
    "Antares",
    "Atria",
    "Rasalhague",
    "Vega",
    "Nunki",
    "Altair",
    "Dabih",
    "Deneb",
    "Enif",
    "Fomalhaut",
    "Peacock",
];

/// A navigation star to sight at `get`, the LM at `attitude`: one of `preferred` if in a
/// detent's field, else the one nearest a detent's axis; between 3° and 25° from the axis, never
/// in the closed detent 5 (the Sun's, Apollo 11's) nor in a detent or a star of `used`.
pub fn choose(get: f64, attitude: Quat, used: &[(u8, u8)], preferred: &[u8]) -> Option<(u8, u8)> {
    let mut seen = vec![];
    for detent in 1..=6u8 {
        if detent == 5 || used.iter().any(|u| u.1 == detent) {
            continue;
        }
        let aot = crate::aot::Aot {
            detent,
            ..crate::aot::Aot::default()
        };
        for s in aot.field(get, attitude) {
            if let Some(n) = s.number
                && s.separation > 3.0
                && s.separation < 25.0
                && !used.iter().any(|u| u.0 == n)
            {
                seen.push((n, detent, s.separation));
            }
        }
    }
    if let Some(&(n, d, _)) = preferred
        .iter()
        .find_map(|p| seen.iter().find(|s| s.0 == *p))
    {
        return Some((n, d));
    }
    seen.sort_by(|a, b| a.2.total_cmp(&b.2));
    seen.first().map(|&(n, d, _)| (n, d))
}

/// One degree, rad.
const DEG: f64 = std::f64::consts::PI / 180.0;

/// The stable member at the start: on the REFSMMAT, the lift-off orientation, turned by the
/// misalignment.
pub fn start_platform() -> Platform {
    let m = Vec3::new(MISALIGNMENT[0], MISALIGNMENT[1], MISALIGNMENT[2]) * DEG;
    Platform {
        basic: (lift_off() * crate::optics::turn(m)).normalized(),
        drift: Vec3::new(DRIFT[0], DRIFT[1], DRIFT[2]) * (DEG / 3600.0),
    }
}

/// The lift-off orientation: the site's axes at TIG, stable member to basic reference.
pub fn lift_off() -> Quat {
    sky::to_site(TIG.as_secs_f64()).conjugate()
}

/// The angle between two orientations, degrees.
pub fn apart(a: Quat, b: Quat) -> f64 {
    let q = a.conjugate() * b;
    let v = (q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
    (2.0 * v.atan2(q.w.abs())).to_degrees()
}

/// The site's axes (rows: up, north, west) in the basic reference system at `get`.
pub fn site_rows(get: f64) -> [[f64; 3]; 3] {
    let back = sky::to_site(get).conjugate();
    [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ]
    .map(|axis| {
        let v = back.rotate(axis);
        [v.x, v.y, v.z]
    })
}

/// The Moon's spin vector in the basic reference system, rad/s, about `get`: the turn of the
/// site's axes over an hour.
pub fn spin(get: f64) -> [f64; 3] {
    let h = 3600.0;
    let w = (sky::to_site(get + h).conjugate() * sky::to_site(get)).normalized();
    let w = if w.w < 0.0 {
        Quat::new(-w.w, -w.x, -w.y, -w.z)
    } else {
        w
    };
    let s = (w.x * w.x + w.y * w.y + w.z * w.z).sqrt();
    let angle = 2.0 * s.atan2(w.w);
    [w.x, w.y, w.z].map(|c| c / s * angle / h)
}

/// The LM's state at `get` in the basic reference system, `radius` (m) from the Moon's centre:
/// on the site's up, turning with the Moon.
pub fn lm_state(get: f64, radius: f64) -> ([f64; 3], [f64; 3]) {
    let w = spin(get);
    let r = site_rows(get)[0].map(|u| u * radius);
    let v = [
        w[1] * r[2] - w[2] * r[1],
        w[2] * r[0] - w[0] * r[2],
        w[0] * r[1] - w[1] * r[0],
    ];
    (r, v)
}

/// Columbia's state for the computer: a circular orbit 60 n.mi. up in the plane of the site's
/// up and west at TIG, heading west, as Apollo 11's lift-off was planned under its track. It
/// fixes P57's landing site orientation (LSORIENT takes its Z axis from the orbit's normal
/// crossed with up) on the site's axes at TIG; Columbia's place in its orbit is not
/// simulated.
pub fn csm_state() -> ([f64; 3], [f64; 3]) {
    let at_tig = site_rows(TIG.as_secs_f64());
    let radius = crate::moon::LANDING_SITE_RADIUS + 60.0 * 1852.0;
    let speed = (crate::moon::MU / radius).sqrt();
    (at_tig[0].map(|u| u * radius), at_tig[2].map(|w| w * speed))
}

/// A surface alignment as the DSKY showed it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Alignment {
    /// The option (N06 R2 of V04N06): 3 REFSMMAT, 4 landing site.
    pub option: u8,
    /// The technique (N06 R2 of V05N06): 2 two stars, 3 gravity and one star.
    pub technique: u8,
    /// The star angle difference shown (N05), degrees.
    pub n05: Option<f64>,
    /// The torquing angles shown (N93), degrees.
    pub n93: Option<[f64; 3]>,
    /// Whether the gyros were torqued.
    pub torqued: bool,
    /// GET at its end.
    pub at: Duration,
}

/// A register's value: its sign and five digits, `None` if not all shown.
fn value(text: &str) -> Option<f64> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if digits.len() != 5 {
        return None;
    }
    let v: f64 = digits.parse().ok()?;
    Some(if text.contains('-') { -v } else { v })
}

/// The pair's two digits as a number.
fn pair(text: &str) -> Option<u8> {
    text.trim().parse().ok()
}

/// What the ground does at a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// A call, logged.
    Call(Callout),
}

/// Phase 06's ground and alignments.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stay {
    said: u64,
    /// The alignments flown.
    pub alignments: Vec<Alignment>,
    /// The alignment under way, followed on the DSKY.
    current: Option<Alignment>,
    /// The platform when N93 showed, to see whether it was torqued.
    at_n93: Option<Quat>,
    /// The stars sighted in the alignment under way: number and detent, from V54N71's R1.
    sighted: Vec<(u8, u8)>,
    /// Marked: the next V06N79 asks for the counters, not R59's aid.
    marked: bool,
    /// The platform's angle to the lift-off orientation at the end, degrees.
    pub final_misalignment: Option<f64>,
    /// The score at the end.
    pub score: Option<u32>,
}

impl Stay {
    /// One step ending at `get` with the computer's `program` and `display`, the platform at
    /// `platform`. The calls due, in order.
    pub fn step(
        &mut self,
        get: Duration,
        program: Option<u8>,
        display: &Display,
        platform: Quat,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        for (bit, &(at, callout)) in CALLS.iter().enumerate() {
            if get >= at && self.said & (1 << bit) == 0 {
                self.said |= 1 << bit;
                actions.push(Action::Call(callout));
            }
        }
        self.follow(get, program, display, platform, &mut actions);
        actions
    }

    /// Follows a P57 on the DSKY.
    fn follow(
        &mut self,
        get: Duration,
        program: Option<u8>,
        display: &Display,
        platform: Quat,
        actions: &mut Vec<Action>,
    ) {
        if program != Some(57) {
            if let Some(mut done) = self.current.take()
                && let Some(shown) = done.n93
            {
                let size = shown.iter().map(|a| a * a).sum::<f64>().sqrt();
                done.torqued = self
                    .at_n93
                    .is_some_and(|before| apart(before, platform) > 0.5 * size);
                done.at = get;
                self.alignments.push(done);
            }
            self.at_n93 = None;
            self.sighted.clear();
            self.marked = false;
            return;
        }
        let current = self.current.get_or_insert_with(Alignment::default);
        let (verb, noun) = (pair(&display.verb.text()), pair(&display.noun.text()));
        let r = |k: usize| value(&display.r[k].text());
        match (verb, noun) {
            // R1 names the code: 00001 the alignment option, 00010 the technique (a display
            // being written over shows neither).
            (Some(4), Some(6)) if r(0) == Some(1.0) => {
                if let Some(option) = r(1) {
                    current.option = option as u8;
                }
            }
            (Some(5), Some(6)) if r(0) == Some(10.0) => {
                if let Some(technique) = r(1) {
                    current.technique = technique as u8;
                }
            }
            (Some(54), Some(71)) => {
                // R1: the detent and the star code, octal digits.
                let code = display.r[0].text();
                let code: String = code.chars().filter(char::is_ascii_digit).collect();
                if let Ok(code) = u16::from_str_radix(&code, 8) {
                    let star = ((code & 0o77) as u8, (code >> 6) as u8);
                    if star.0 > 0 && self.sighted.last() != Some(&star) {
                        self.sighted.push(star);
                    }
                }
                self.marked = true;
            }
            (Some(1), Some(70) | Some(71)) | (Some(6), Some(5)) => self.marked = false,
            _ => {}
        }
        match (verb, noun) {
            (Some(6), Some(5)) => {
                if let Some(n05) = r(0)
                    && current.n05.is_none()
                {
                    current.n05 = Some(n05 / 100.0);
                    actions.push(Action::Call(Callout::StarAngleDifference));
                }
            }
            (Some(6), Some(93)) => {
                if let (Some(x), Some(y), Some(z)) = (r(0), r(1), r(2))
                    && current.n93.is_none()
                {
                    current.n93 = Some([x, y, z].map(|a| a / 1000.0));
                    self.at_n93 = Some(platform);
                    actions.push(Action::Call(Callout::TorqueThem));
                }
            }
            _ => {}
        }
    }

    /// The alignments flown so far.
    pub fn flown(&self) -> usize {
        self.alignments.len()
    }

    /// The stars sighted in the alignment under way: number and detent.
    pub fn sighted(&self) -> &[(u8, u8)] {
        &self.sighted
    }

    /// Whether the crew has marked and V06N79 asks for the counters.
    pub fn marked(&self) -> bool {
        self.marked
    }

    /// Where a jump would go from `now`, or `None`: never during a P57 or past an alignment
    /// still to fly.
    pub fn jump_target(&self, now: Duration, in_p57: bool) -> Option<Duration> {
        if in_p57 {
            return None;
        }
        let targets = match self.flown() {
            0 => BEFORE_FIRST,
            1 => BEFORE_DRIFT_CHECK,
            2 => BEFORE_LIFT_OFF,
            _ => &[END],
        };
        targets.iter().copied().find(|&t| t > now)
    }

    /// The fast-forward's steps (APS-125): the jumps' targets up to the next alignment to fly,
    /// each just before a call, then the end once the three are flown.
    pub fn steps(&self) -> Vec<crate::fast::Step> {
        let targets = match self.flown() {
            0 => BEFORE_FIRST,
            1 => BEFORE_DRIFT_CHECK,
            2 => BEFORE_LIFT_OFF,
            _ => &[END],
        };
        targets
            .iter()
            .map(|&at| {
                crate::fast::Step::new(
                    at,
                    if at == END {
                        "end of phase"
                    } else {
                        "CAPCOM call"
                    },
                )
            })
            .collect()
    }

    /// The end at 124:18:00: the platform `platform` against the lift-off orientation. The
    /// outcome, with the score (research R7): 40, plus up to 30 for the alignments' star angle
    /// differences (full under 0.1°), plus up to 30 for the final misalignment (full under
    /// 0.05°, nothing beyond 0.5°).
    pub fn end(&mut self, platform: Quat) -> Outcome {
        let off = apart(platform, lift_off());
        self.final_misalignment = Some(off);
        let differences: Vec<f64> = self.alignments.iter().filter_map(|a| a.n05).collect();
        let stars = if differences.is_empty() {
            0.0
        } else {
            let each: f64 = differences
                .iter()
                .map(|d| {
                    if *d <= 0.1 {
                        1.0
                    } else {
                        (0.5 - d).max(0.0) / 0.4
                    }
                })
                .sum();
            30.0 * each / differences.len() as f64
        };
        let last = if off <= 0.05 {
            30.0
        } else {
            30.0 * ((0.5 - off).max(0.0) / 0.45)
        };
        let ready = off <= READY_WITHIN;
        self.score = Some(if ready {
            (40.0 + stars + last).round() as u32
        } else {
            (stars + last).round().min(39.0) as u32
        });
        if ready {
            Outcome::ReadyForLiftOff
        } else {
            Outcome::NotAligned
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timeline_holds_apollo_11_s_order() {
        assert!(CALLS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(START < CALLS[0].0 && CALLS[CALLS.len() - 1].0 < END && END < TIG);
        for targets in [BEFORE_FIRST, BEFORE_DRIFT_CHECK, BEFORE_LIFT_OFF] {
            assert!(targets.windows(2).all(|w| w[0] < w[1]));
            assert!(targets.iter().all(|&t| START < t && t < END));
        }
    }

    #[test]
    fn the_drift_reproduces_the_drift_check_over_eighteen_hours() {
        let mut platform = start_platform();
        let start = platform.basic;
        platform.turn(platform.drift * (18.02 * 3600.0));
        let turned = apart(start, platform.basic);
        let expect = DRIFT
            .iter()
            .map(|d| (d * 18.02).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!((turned - expect).abs() < 1e-6, "{turned}");
        assert!((expect - 1.168).abs() < 0.01, "{expect}");
    }

    #[test]
    fn the_start_platform_is_off_the_lift_off_orientation_by_the_misalignment() {
        let off = apart(start_platform().basic, lift_off());
        let expect = MISALIGNMENT.iter().map(|d| d * d).sum::<f64>().sqrt();
        assert!((off - expect).abs() < 1e-9, "{off}");
    }

    #[test]
    fn the_spin_turns_the_site_as_the_sky_does() {
        // A uniform turn from the start holds the site's axes within a thousandth of a degree
        // over the whole stay.
        let start = START.as_secs_f64();
        let w = spin(start);
        let dt = (END - START).as_secs_f64();
        let rows = site_rows(start);
        let later = site_rows(END.as_secs_f64());
        let turn = crate::optics::turn(Vec3::new(w[0], w[1], w[2]) * dt);
        for (row, expect) in rows.iter().zip(later) {
            let v = turn.rotate(Vec3::new(row[0], row[1], row[2]));
            let e = Vec3::new(expect[0], expect[1], expect[2]);
            let angle = v.cross(e).norm().atan2(v.dot(e)).to_degrees();
            assert!(angle < 0.001, "{angle}");
        }
        let rate = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt() * 3600.0 / DEG;
        assert!((rate - 0.549).abs() < 0.01, "{rate}°/h");
    }

    #[test]
    fn the_jumps_wait_for_each_alignment_and_never_run_during_a_p57() {
        let mut stay = Stay::default();
        assert_eq!(stay.jump_target(START, false), Some(get(102, 51, 40)));
        assert_eq!(stay.jump_target(get(102, 52, 0), false), None);
        assert_eq!(stay.jump_target(START, true), None);
        stay.alignments.push(Alignment::default());
        assert_eq!(
            stay.jump_target(get(103, 50, 0), false),
            Some(get(104, 21, 10))
        );
        assert_eq!(stay.jump_target(get(121, 51, 0), false), None);
        stay.alignments.push(Alignment::default());
        assert_eq!(
            stay.jump_target(get(122, 20, 0), false),
            Some(get(122, 45, 45))
        );
        stay.alignments.push(Alignment::default());
        assert_eq!(stay.jump_target(get(123, 50, 0), false), Some(END));
    }

    #[test]
    fn the_end_is_ready_within_a_tenth_of_a_degree() {
        let mut stay = Stay::default();
        stay.alignments.push(Alignment {
            n05: Some(0.02),
            ..Alignment::default()
        });
        let near = (lift_off() * crate::optics::turn(Vec3::new(0.03 * DEG, 0.0, 0.0))).normalized();
        assert_eq!(stay.end(near), Outcome::ReadyForLiftOff);
        assert_eq!(stay.score, Some(100));
        let far = (lift_off() * crate::optics::turn(Vec3::new(0.3 * DEG, 0.0, 0.0))).normalized();
        assert_eq!(stay.end(far), Outcome::NotAligned);
        assert!(stay.score.unwrap() < 40);
    }
}
