//! Touchdown: the landing gear, the LUNAR CONTACT light and the assessment of the landing.
//!
//! The LM stands on four footpads, on its forward (+Z, the ladder), aft (−Z), right (+Y) and left
//! (−Y) axes, 167.57 in from the X axis. A 5.6 ft lunar-surface-sensing probe hangs below every
//! footpad but the forward one, removed for fear it would foul the ladder [SRC-28]. When a probe
//! tip reaches the ground, LUNAR CONTACT lights and stays lit; when the first footpad reaches it,
//! the vehicle has touched down.
//!
//! At touchdown the landing is assessed against the landing gear's design [SRC-28], the first rule
//! that applies deciding:
//!
//! - crash: the vertical velocity above 1.35 × 10 ft/s (the ultimate safety factor of the gear on
//!   its 10 ft/s design limit);
//! - tip-over: the effective slope under the footpads above 12°, the X axis more than 12° from the
//!   vertical, or the horizontal velocity above 1.35 × 4 ft/s;
//! - hard landing: outside the final "10-7-4" touchdown-velocity envelope (up to 7 ft/s down with
//!   4 ft/s across, then 4/3·(10 − down) ft/s across up to 10 ft/s down), more than 5.7° from the
//!   vertical or a pitch or roll rate above 6°/s (the 3σ touchdown conditions of figure 12), or a
//!   boulder above 24 in under a footpad (the surface relief of the specification);
//! - otherwise nominal.
//!
//! Pressing ABORT or ABORT STAGE, or running the descent tanks dry, before touchdown ends the
//! descent first. Once decided, the outcome never changes.
//!
//! Simplifications: the vehicle comes to rest at touchdown (no strut stroke, sliding or
//! toppling motion; the outcome says what would happen); velocities are relative to the
//! simulation's non-rotating Moon; the footpad depth below the gimbal pivot is a placeholder
//! ([`FOOTPAD_DEPTH`]).

use apollosim_agc::{io::Crew, trig::atan2};

use crate::{math::Vec3, moon::LANDING_SITE_RADIUS, state::State, terrain::Terrain};

const FT: f64 = 0.3048;
const INCH: f64 = 0.0254;
const DEG: f64 = std::f64::consts::PI / 180.0;

/// The distance of each footpad centre from the X axis: the tread radius, 167.57 in [SRC-28].
pub const TREAD_RADIUS: f64 = 167.57 * INCH;
/// The length of a lunar-surface-sensing probe below its footpad: 5.6 ft [SRC-28].
pub const PROBE_LENGTH: f64 = 5.6 * FT;
/// The engine skirt's height above a flat surface, no strut stroked: 19 in [SRC-28].
pub const SKIRT_CLEARANCE: f64 = 19.0 * INCH;
/// The nozzle exit below the gimbal pivot: a placeholder (gap of the source inventory).
pub const NOZZLE_EXIT: f64 = 1.5;
/// The footpads' bottom below the gimbal pivot (the body origin), along −X.
pub const FOOTPAD_DEPTH: f64 = NOZZLE_EXIT + SKIRT_CLEARANCE;

/// The landing gear's design vertical velocity, 10 ft/s, and the horizontal one, 4 ft/s, of the
/// final 10-7-4 envelope; the knee at 7 ft/s [SRC-28].
const DESIGN_VERTICAL: f64 = 10.0 * FT;
const DESIGN_HORIZONTAL: f64 = 4.0 * FT;
const KNEE_VERTICAL: f64 = 7.0 * FT;
/// The ultimate safety factor of the landing gear [SRC-28].
const SAFETY_FACTOR: f64 = 1.35;
/// The effective slope of the surface specification, and the tilt taken for the same limit.
const MAX_SLOPE: f64 = 12.0 * DEG;
/// The 3σ touchdown attitude (pitch 5.69°, roll 5.72°) and pitch and roll rates [SRC-28 fig. 12].
const MAX_TILT: f64 = 5.7 * DEG;
const MAX_RATE: f64 = 6.0 * DEG;
/// The surface relief within the footprint of the specification: 24 in [SRC-28].
const MAX_RELIEF: f64 = 24.0 * INCH;

/// A landing-gear leg.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    /// +Z, the ladder: no probe.
    Forward,
    /// −Z.
    Aft,
    /// +Y.
    Right,
    /// −Y.
    Left,
}

impl Leg {
    /// The four legs.
    pub const ALL: [Leg; 4] = [Leg::Forward, Leg::Aft, Leg::Right, Leg::Left];

    /// The bottom of its footpad in body axes, from the gimbal pivot.
    pub fn footpad(self) -> Vec3 {
        let (y, z) = match self {
            Leg::Forward => (0.0, TREAD_RADIUS),
            Leg::Aft => (0.0, -TREAD_RADIUS),
            Leg::Right => (TREAD_RADIUS, 0.0),
            Leg::Left => (-TREAD_RADIUS, 0.0),
        };
        Vec3::new(-FOOTPAD_DEPTH, y, z)
    }

    /// Whether it carries a probe: all but the forward leg on LM-5.
    pub fn has_probe(self) -> bool {
        self != Leg::Forward
    }
}

/// Where a point of the vehicle at `body` (body axes, from the gimbal pivot) is.
fn at(state: &State, body: Vec3) -> Vec3 {
    state.position + state.attitude.rotate(body)
}

/// The bottom of `leg`'s footpad, in the simulation frame.
pub fn footpad(state: &State, leg: Leg) -> Vec3 {
    at(state, leg.footpad())
}

/// The tip of `leg`'s probe, in the simulation frame; `None` for the forward leg.
pub fn probe_tip(state: &State, leg: Leg) -> Option<Vec3> {
    leg.has_probe()
        .then(|| at(state, leg.footpad() + Vec3::new(-PROBE_LENGTH, 0.0, 0.0)))
}

/// The height of `p` above the ground below it, boulders included.
fn clearance(p: Vec3, terrain: &Terrain) -> f64 {
    p.norm() - (LANDING_SITE_RADIUS + terrain.ground(p))
}

/// How a descent ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Within the landing gear's design.
    Nominal,
    /// Survived, outside the design.
    HardLanding,
    /// The vehicle would topple.
    TipOver,
    /// Beyond what the structure survives.
    Crash,
    /// The crew aborted before touchdown.
    Abort,
    /// The descent tanks ran dry before touchdown.
    FuelExhausted,
    /// The ascent reached a lunar orbit (APS-102).
    Orbit,
    /// The ascent engine cut off short of an orbit (APS-102).
    NoOrbit,
    /// The LM is station-keeping with the command module (APS-103).
    StationKeeping,
    /// The rendezvous was not reached in time, or the RCS ran dry (APS-103).
    MissedRendezvous,
    /// Descent orbit insertion flown: on the descent orbit at the phase's end (APS-123).
    DescentOrbit,
    /// Descent orbit insertion not flown in time (APS-123).
    NoDoi,
    /// The stay on the surface ended with the platform aligned for lift-off (APS-124).
    ReadyForLiftOff,
    /// The stay on the surface ended without the platform aligned for lift-off (APS-124).
    NotAligned,
}

/// The outcome and what it was decided on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Assessment {
    /// The outcome.
    pub outcome: Outcome,
    /// Vertical velocity, m/s, positive down.
    pub vertical: f64,
    /// Horizontal velocity, m/s.
    pub horizontal: f64,
    /// The X axis's angle from the local vertical, rad.
    pub tilt: f64,
    /// The effective slope of the ground under the footpads, boulders included, rad.
    pub slope: f64,
    /// Body rates, rad/s (yaw about X, pitch about Y, roll about Z).
    pub rates: Vec3,
    /// The highest boulder under a footpad, m.
    pub boulder: f64,
}

impl Assessment {
    /// The landing's outcome from the measured values, the first rule that applies.
    fn judge(&self) -> Outcome {
        let (down, across) = (self.vertical, self.horizontal);
        let envelope = if down <= KNEE_VERTICAL {
            DESIGN_HORIZONTAL
        } else {
            DESIGN_HORIZONTAL / (DESIGN_VERTICAL - KNEE_VERTICAL) * (DESIGN_VERTICAL - down)
        };
        if down > SAFETY_FACTOR * DESIGN_VERTICAL {
            Outcome::Crash
        } else if self.slope > MAX_SLOPE
            || self.tilt > MAX_SLOPE
            || across > SAFETY_FACTOR * DESIGN_HORIZONTAL
        {
            Outcome::TipOver
        } else if across > envelope
            || self.tilt > MAX_TILT
            || self.rates.y.abs() > MAX_RATE
            || self.rates.z.abs() > MAX_RATE
            || self.boulder > MAX_RELIEF
        {
            Outcome::HardLanding
        } else {
            Outcome::Nominal
        }
    }
}

/// The landing assessed for the vehicle in `state` over `terrain`.
pub fn assess(state: &State, terrain: &Terrain) -> Assessment {
    let up = state.position * (1.0 / state.position.norm());
    let climb = state.velocity.dot(up);
    let horizontal = (state.velocity - up * climb).norm();
    let x = state.attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
    let tilt = atan2(x.cross(up).norm(), x.dot(up));
    let ground = Leg::ALL.map(|leg| terrain.ground(footpad(state, leg)));
    let span = 2.0 * TREAD_RADIUS;
    let (along, across) = (
        (ground[0] - ground[1]) / span,
        (ground[2] - ground[3]) / span,
    );
    let slope = atan2((along * along + across * across).sqrt(), 1.0);
    let boulder = Leg::ALL
        .map(|leg| {
            Terrain::coordinates(footpad(state, leg)).map_or(0.0, |(d, c)| terrain.boulder(d, c))
        })
        .into_iter()
        .fold(0.0, f64::max);
    let mut assessment = Assessment {
        outcome: Outcome::Nominal,
        vertical: -climb,
        horizontal,
        tilt,
        slope,
        rates: state.rates,
        boulder,
    };
    assessment.outcome = assessment.judge();
    assessment
}

/// The touchdown of one descent: the light, the rest and the outcome.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Touchdown {
    ascending: bool,
    armed: bool,
    contact: bool,
    landed: bool,
    assessment: Option<Assessment>,
}

impl Touchdown {
    /// The monitor of an ascent (APS-102): the ABORT STAGE switch stages and the descent tanks
    /// are left behind, so neither ends the flight; meeting the ground again is a crash.
    pub fn set_ascending(&mut self) {
        self.ascending = true;
    }

    /// The ascent engine cut off: the flight ends in an orbit, or short of one (APS-102).
    pub fn insertion(&mut self, state: &State, terrain: &Terrain, orbit: bool) {
        if self.assessment.is_none() {
            self.assessment = Some(Assessment {
                outcome: if orbit {
                    Outcome::Orbit
                } else {
                    Outcome::NoOrbit
                },
                ..assess(state, terrain)
            });
        }
    }

    /// The rendezvous ended (APS-103): station-keeping, or missed.
    pub fn end(&mut self, state: &State, terrain: &Terrain, outcome: Outcome) {
        if self.assessment.is_none() {
            self.assessment = Some(Assessment {
                outcome,
                ..assess(state, terrain)
            });
        }
    }

    /// LUNAR CONTACT: a probe has reached the ground.
    pub fn lunar_contact(&self) -> bool {
        self.contact
    }

    /// A footpad has reached the ground: the vehicle is at rest.
    pub fn landed(&self) -> bool {
        self.landed
    }

    /// The outcome and its values, once decided.
    pub fn assessment(&self) -> Option<Assessment> {
        self.assessment
    }

    /// The computer started an abort program (P70, P71) before touchdown: the descent ends as an
    /// abort, as when the crew presses ABORT (APS-113).
    pub fn computer_abort(&mut self, state: &State, terrain: &Terrain) {
        if self.assessment.is_none() && !self.landed {
            self.assessment = Some(Assessment {
                outcome: Outcome::Abort,
                ..assess(state, terrain)
            });
        }
    }

    /// Looks at the vehicle after a step, once it has been above the ground: lights LUNAR CONTACT, decides an abort or empty tanks,
    /// and at touchdown assesses the landing. `true` at the touchdown step only: the caller then
    /// brings the vehicle to rest.
    pub fn update(&mut self, state: &State, terrain: &Terrain, crew: &Crew) -> bool {
        // Armed once every footpad has been above the ground: a vehicle set inside the Moon (a
        // test's default state) never lands.
        if !self.armed {
            self.armed = Leg::ALL
                .iter()
                .all(|&leg| clearance(footpad(state, leg), terrain) > 0.0);
        }
        if self.landed || !self.armed {
            return false;
        }
        if !self.contact && !self.ascending {
            self.contact = Leg::ALL
                .iter()
                .filter_map(|&leg| probe_tip(state, leg))
                .any(|tip| clearance(tip, terrain) <= 0.0);
        }
        if Leg::ALL
            .iter()
            .any(|&leg| clearance(footpad(state, leg), terrain) <= 0.0)
        {
            self.landed = true;
            if self.assessment.is_none() {
                let mut assessment = assess(state, terrain);
                if self.ascending {
                    assessment.outcome = Outcome::Crash;
                }
                self.assessment = Some(assessment);
            }
            return true;
        }
        if self.assessment.is_none() && !self.ascending {
            let ended = if crew.abort || crew.abort_stage {
                Some(Outcome::Abort)
            } else if state.masses.descent <= 0.0 {
                Some(Outcome::FuelExhausted)
            } else {
                None
            };
            if let Some(outcome) = ended {
                self.assessment = Some(Assessment {
                    outcome,
                    ..assess(state, terrain)
                });
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{math::Quat, state::Masses};

    /// Upright over the site, the footpads `height` metres above the ground, moving down at
    /// `down` and sideways (+Y) at `across`, ft/s.
    fn above(height: f64, down: f64, across: f64) -> State {
        State {
            position: Vec3::new(LANDING_SITE_RADIUS + FOOTPAD_DEPTH + height, 0.0, 0.0),
            velocity: Vec3::new(-down * FT, across * FT, 0.0),
            attitude: Quat::IDENTITY,
            rates: Vec3::ZERO,
            masses: Masses {
                dry: 4_000.0,
                descent: 300.0,
                ascent: 2_300.0,
                rcs: [130.0; 2],
            },
        }
    }

    /// Turned by `angle` about body Y.
    fn pitched(mut s: State, angle: f64) -> State {
        let h = angle / 2.0;
        s.attitude = Quat::new(
            apollosim_agc::trig::cos(h),
            0.0,
            apollosim_agc::trig::sin(h),
            0.0,
        );
        s
    }

    fn outcome(s: &State) -> Outcome {
        assess(s, &Terrain::flat()).outcome
    }

    #[test]
    fn the_gear_matches_lm_5() {
        assert!((TREAD_RADIUS - 4.256_278).abs() < 1e-6);
        assert!((PROBE_LENGTH - 1.706_88).abs() < 1e-9);
        assert_eq!(Leg::ALL.iter().filter(|l| l.has_probe()).count(), 3);
        let s = above(0.0, 0.0, 0.0);
        assert!(probe_tip(&s, Leg::Forward).is_none());
        let right = footpad(&s, Leg::Right);
        assert_eq!(right.y, TREAD_RADIUS);
        assert_eq!(right.x, LANDING_SITE_RADIUS);
        let tip = probe_tip(&s, Leg::Aft).unwrap();
        assert!((right.x - tip.x - PROBE_LENGTH).abs() < 1e-9);
    }

    #[test]
    fn the_probe_lights_lunar_contact_then_a_footpad_lands() {
        let (terrain, crew) = (Terrain::flat(), Crew::default());
        let mut t = Touchdown::default();
        assert!(!t.update(&above(2.0, 1.7, 2.1), &terrain, &crew));
        assert!(!t.lunar_contact() && t.assessment().is_none());
        // The probes reach the ground 5.6 ft above it: lit, still flying.
        assert!(!t.update(&above(1.0, 1.7, 2.1), &terrain, &crew));
        assert!(t.lunar_contact() && !t.landed());
        // Latched.
        assert!(!t.update(&above(1.5, 1.7, 2.1), &terrain, &crew));
        assert!(t.lunar_contact());
        // A footpad: touchdown, Apollo 11's 1.7 ft/s down and 2.1 ft/s across is nominal.
        assert!(t.update(&above(-0.01, 1.7, 2.1), &terrain, &crew));
        let a = t.assessment().unwrap();
        assert_eq!(a.outcome, Outcome::Nominal);
        assert!((a.vertical - 1.7 * FT).abs() < 1e-12 && (a.horizontal - 2.1 * FT).abs() < 1e-12);
        assert_eq!((a.tilt, a.slope, a.boulder), (0.0, 0.0, 0.0));
        // Once landed, nothing changes.
        let pressed = Crew {
            abort: true,
            ..Crew::default()
        };
        assert!(!t.update(&above(-0.01, 20.0, 0.0), &terrain, &pressed));
        assert_eq!(t.assessment(), Some(a));
    }

    #[test]
    fn the_forward_leg_has_no_probe() {
        // Pitched 30° nose down (+Z toward the ground): the forward footpad, without a probe,
        // reaches the ground before any probe.
        let s = pitched(above(0.0, 1.0, 0.0), -30.0 * DEG);
        let pads = Leg::ALL.map(|leg| clearance(footpad(&s, leg), &Terrain::flat()));
        assert!(pads[0] < pads[1], "{pads:?}");
        let mut low = s;
        low.position = low.position + Vec3::new(-pads[0] + 0.01, 0.0, 0.0);
        let mut t = Touchdown::default();
        assert!(!t.update(&low, &Terrain::flat(), &Crew::default()));
        assert!(!t.lunar_contact());
    }

    #[test]
    fn each_rule_decides_its_outcome() {
        // Crash: 14 ft/s down.
        assert_eq!(outcome(&above(0.0, 14.0, 0.0)), Outcome::Crash);
        assert_eq!(outcome(&above(0.0, 13.4, 0.0)), Outcome::HardLanding);
        // Hard: 8 ft/s down and 3 ft/s across, outside 10-7-4 (2.67 ft/s allowed at 8).
        assert_eq!(outcome(&above(0.0, 8.0, 3.0)), Outcome::HardLanding);
        assert_eq!(outcome(&above(0.0, 8.0, 2.5)), Outcome::Nominal);
        assert_eq!(outcome(&above(0.0, 6.9, 4.0)), Outcome::Nominal);
        assert_eq!(outcome(&above(0.0, 3.0, 4.5)), Outcome::HardLanding);
        // Tip-over: sliding beyond 1.35 × 4 ft/s.
        assert_eq!(outcome(&above(0.0, 3.0, 5.5)), Outcome::TipOver);
        // Tilt: 5° nominal, 8° hard, 13° tip-over.
        assert_eq!(
            outcome(&pitched(above(0.0, 1.0, 0.0), 5.0 * DEG)),
            Outcome::Nominal
        );
        assert_eq!(
            outcome(&pitched(above(0.0, 1.0, 0.0), 8.0 * DEG)),
            Outcome::HardLanding
        );
        assert_eq!(
            outcome(&pitched(above(0.0, 1.0, 0.0), 13.0 * DEG)),
            Outcome::TipOver
        );
        // Rates: 7°/s of roll is hard, 7°/s of yaw is not.
        let mut s = above(0.0, 1.0, 0.0);
        s.rates = Vec3::new(7.0 * DEG, 0.0, 0.0);
        assert_eq!(outcome(&s), Outcome::Nominal);
        s.rates = Vec3::new(0.0, 0.0, 7.0 * DEG);
        assert_eq!(outcome(&s), Outcome::HardLanding);
        s.rates = Vec3::new(0.0, -7.0 * DEG, 0.0);
        assert_eq!(outcome(&s), Outcome::HardLanding);
    }

    /// Upright, the footpads at the ground of `terrain` around (down, cross).
    fn standing(terrain: &Terrain, down: f64, cross: f64) -> State {
        let mut s = above(0.0, 1.0, 0.0);
        let k = LANDING_SITE_RADIUS + FOOTPAD_DEPTH + terrain.height(down, cross);
        s.position = Vec3::new(k, cross, down);
        s
    }

    #[test]
    fn steep_ground_tips_over_and_boulders_land_hard() {
        let terrain = Terrain::new(0x0A11_0011);
        // A crater wall steeper than 15° and a footpad on a boulder above 24 in.
        let (mut steep, mut rock) = (None, None);
        'search: for i in 0..400 {
            for j in 0..400 {
                let (d, c) = (300.0 + f64::from(i) * 2.5, 300.0 + f64::from(j) * 2.5);
                let a = assess(&standing(&terrain, d, c), &terrain);
                if steep.is_none() && a.slope > 15.0 * DEG && a.boulder == 0.0 {
                    steep = Some(a);
                }
                if rock.is_none() && a.boulder > MAX_RELIEF && a.slope <= MAX_SLOPE {
                    rock = Some(a);
                }
                if steep.is_some() && rock.is_some() {
                    break 'search;
                }
            }
        }
        assert_eq!(steep.unwrap().outcome, Outcome::TipOver);
        assert_eq!(rock.unwrap().outcome, Outcome::HardLanding);
    }

    #[test]
    fn a_vehicle_never_above_the_ground_is_not_watched() {
        let mut t = Touchdown::default();
        let mut s = above(0.0, 1.0, 0.0);
        s.position = Vec3::ZERO;
        s.masses.descent = 0.0;
        assert!(!t.update(&s, &Terrain::flat(), &Crew::default()));
        assert_eq!((t.landed(), t.assessment()), (false, None));
    }

    #[test]
    fn abort_and_empty_tanks_end_the_descent_before_touchdown() {
        let terrain = Terrain::flat();
        let mut t = Touchdown::default();
        let crew = Crew {
            abort_stage: true,
            ..Crew::default()
        };
        assert!(!t.update(&above(50.0, 3.0, 0.0), &terrain, &crew));
        assert_eq!(t.assessment().unwrap().outcome, Outcome::Abort);
        // Kept, even when the tanks run dry; touchdown still brings it to rest.
        let mut dry = above(-0.1, 3.0, 0.0);
        dry.masses.descent = 0.0;
        assert!(t.update(&dry, &terrain, &Crew::default()));
        assert!(t.landed());
        assert_eq!(t.assessment().unwrap().outcome, Outcome::Abort);
        // Empty tanks in flight.
        let mut t = Touchdown::default();
        let mut s = above(30.0, 3.0, 0.0);
        s.masses.descent = 0.0;
        assert!(!t.update(&s, &terrain, &Crew::default()));
        let a = t.assessment().unwrap();
        assert_eq!(a.outcome, Outcome::FuelExhausted);
        assert!((a.vertical - 3.0 * FT).abs() < 1e-12);
        // ABORT alone.
        let mut t = Touchdown::default();
        let crew = Crew {
            abort: true,
            ..Crew::default()
        };
        t.update(&above(30.0, 3.0, 0.0), &terrain, &crew);
        assert_eq!(t.assessment().unwrap().outcome, Outcome::Abort);
    }
}
