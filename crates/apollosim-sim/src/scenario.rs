//! The powered descent (APS-72): the lunar module ten minutes before powered descent initiation,
//! on the orbit through the mission report's PDI point, with its masses and the computer already
//! in P63. The mission chosen (Apollo 11, or Apollo 12 since APS-106) gives the data: see
//! [`crate::mission`]; Apollo 11's are described here.
//!
//! [`Flight`] holds everything one run needs: the simulated world, the computer, the event log
//! and CAPCOM. [`Flight::step`] advances them together by one step; the crew's controls are set
//! through [`Flight::crew_mut`], [`Flight::rod`] and [`Flight::rhc`].
//!
//! Sources: [SRC-08], the Apollo 11 Mission Report (1971 edition):
//! - table 5-III, best-estimate trajectory at PDI: 1.037°N, 39.371°E, 49,376 ft;
//! - table 7-II, PDI at 102:33:05: space-fixed velocity 5,564.9 ft/s, flight-path angle 0.03°;
//! - table 5-IV, lunar module target: 0.691°N, 23.72°E;
//! - table 7-V, descent orbit insertion: 30.0 s, 76.4 ft/s;
//! - table B-1, the LM at transposition and docking: 33,294.5 lb (unmanned, every tank full);
//! - tables 9-XIII to 9-XV, the loads: descent 6,975 lb fuel and 11,209 lb oxidizer, ascent
//!   5,238 lb, RCS 634 lb.
//!
//! Derived and simplified (listed in `docs/sources.md`):
//! - the PDI point is placed in the orbit plane, at the great-circle angle between it and the
//!   target, in the simulation frame (site on +X, downrange +Z); the Moon does not rotate (APS-41),
//!   so the space-fixed velocity is used as is;
//! - the descent propellant at PDI is the load less what descent orbit insertion burned, from the
//!   rocket equation with table 7-V's velocity change;
//! - the crew is not weighed (table B-1 weighs the LM unmanned) and the RCS propellant used before
//!   PDI is not reported: both tanks are full.

use std::time::Duration;

use apollosim_agc::{
    Agc,
    dsky::{Display, Input, Key, Pair},
    emulator::{Descent, Luminary, Orbit, Surface, luminary::Stay as LuminaryStay},
    io::{Clicks, Crew, Deflection, ModeControl, OpticsMode, Translation},
    simplified::{Lgc, StateVector, coast},
    trig::{asin, cos, sin},
};

use crate::{
    aot::{Aot, FieldStar},
    capcom::{Callout, Capcom, Situation, latest_alarm},
    doi,
    dps::{self, Dps},
    events::{EventKind, EventLog, Observation},
    fast::{self, Attention, Refusal, Step},
    insertion::Insertion,
    math::Vec3,
    mission::{self, Ascent, MassData, Mission, Rendezvous},
    moon::LANDING_SITE_RADIUS,
    rcs::Rcs,
    rendezvous::{self, BurnRecord, Burns, Relative},
    simulation::{DEFAULT_SEED, Lm, Simulation},
    state::{Masses, State},
    surface::{self, Stay},
    terrain::Terrain,
    time::{STEP, SimClock},
    touchdown::{FOOTPAD_DEPTH, Outcome},
    undocking::{Action, Ground},
};

/// Phase 04's jump before DOI goes this long before its TIG (APS-123).
pub const UNDOCKING_JUMP_LEAD: Duration = Duration::from_secs(15 * 60);

/// One foot, m.
const FT: f64 = 0.3048;
/// One pound, kg.
const LB: f64 = 0.453_592_37;

/// Ground elapsed time of powered descent initiation [SRC-08 table 7-II].
pub const PDI: Duration = Duration::from_secs(102 * 3600 + 33 * 60 + 5);
/// How long before PDI the scenario starts: time to look around and prepare.
pub const LEAD: Duration = Duration::from_secs(600);
/// Ground elapsed time at the start of the scenario: 102:23:05.
pub const START: Duration = PDI.saturating_sub(LEAD);

/// Altitude at PDI above the landing site, m [SRC-08 table 5-III, best estimate: 49,376 ft].
pub const PDI_ALTITUDE: f64 = 49_376.0 * FT;
/// Space-fixed speed at PDI, m/s [SRC-08 table 7-II: 5,564.9 ft/s].
pub const PDI_SPEED: f64 = 5_564.9 * FT;
/// Flight-path angle at PDI, degrees [SRC-08 table 7-II].
pub const PDI_FLIGHT_PATH: f64 = 0.03;
/// Latitude and longitude of the PDI point, degrees [SRC-08 table 5-III, best estimate].
pub const PDI_POINT: (f64, f64) = (1.037, 39.371);
/// Latitude and longitude of the lunar module's target, degrees [SRC-08 table 5-IV].
pub const TARGET: (f64, f64) = (0.691, 23.72);

/// The LM at transposition and docking, kg: unmanned, every tank full [SRC-08 table B-1].
pub const DOCKED_MASS: f64 = 33_294.5 * LB;
/// Ascent propellant loaded, kg [SRC-08 table 9-XIV].
pub const ASCENT_LOAD: f64 = 5_238.0 * LB;
/// Velocity change of descent orbit insertion, m/s [SRC-08 table 7-V: 76.4 ft/s].
pub const DOI_DELTA_V: f64 = 76.4 * FT;

/// How much descent propellant the run starts with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FuelMargin {
    /// The mission's own load.
    #[default]
    Apollo11,
    /// 300 lb less.
    Tight,
    /// 600 lb less.
    VeryTight,
}

impl FuelMargin {
    /// The descent propellant taken off the mission's load, kg.
    pub fn offload(self) -> f64 {
        match self {
            FuelMargin::Apollo11 => 0.0,
            FuelMargin::Tight => 300.0 * LB,
            FuelMargin::VeryTight => 600.0 * LB,
        }
    }

    /// The next margin, wrapping: Apollo 11, tight, very tight.
    pub fn next(self) -> FuelMargin {
        match self {
            FuelMargin::Apollo11 => FuelMargin::Tight,
            FuelMargin::Tight => FuelMargin::VeryTight,
            FuelMargin::VeryTight => FuelMargin::Apollo11,
        }
    }

    /// Its name on screen.
    pub fn name(self) -> &'static str {
        match self {
            FuelMargin::Apollo11 => "as flown",
            FuelMargin::Tight => "tight",
            FuelMargin::VeryTight => "very tight",
        }
    }
}

/// The mission and the difficulty options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// The mission flown (APS-106).
    pub mission: Mission,
    /// Whether the ground uplinks the landing site update, on missions that have one (Apollo
    /// 12): without it the navigation error stays.
    pub site_update: bool,
    /// The Apollo 11 computer load: the descent workload and the rendezvous radar stealing its
    /// time, so that a monitor verb overloads it (APS-32); with Luminary099, the rendezvous
    /// radar CDUs' cycle stealing (APS-86).
    pub alarms: bool,
    /// The boulder fields around the site and West crater.
    pub boulders: bool,
    /// The descent propellant.
    pub fuel: FuelMargin,
    /// The computer that flies it.
    pub computer: ComputerChoice,
    /// The mission phase flown (APS-102).
    pub phase: FlightPhase,
}

impl Options {
    /// The ground elapsed time the flight starts at.
    pub fn start(&self) -> Duration {
        match (self.phase, self.mission.ascent(), self.mission.rendezvous()) {
            (FlightPhase::Ascent, Some(ascent), _) => ascent.start,
            (FlightPhase::Rendezvous, _, Some(rendezvous)) => rendezvous.start,
            (FlightPhase::Translunar, _, _) => crate::cruise::world::START,
            (FlightPhase::Entry, _, _) => crate::cruise::reentry::START,
            (FlightPhase::LunarOrbit, _, _) => crate::cruise::lunar::START,
            (FlightPhase::Undocking, _, _) => crate::doi::START,
            (FlightPhase::Surface, _, _) => crate::surface::START,
            (FlightPhase::Launch, _, _) => crate::cruise::launch::START,
            _ => self.mission.descent().start(),
        }
    }

    /// The ascent flown, if this is one.
    pub fn ascent(&self) -> Option<&'static Ascent> {
        match self.phase {
            FlightPhase::Ascent => self.mission.ascent(),
            FlightPhase::Descent
            | FlightPhase::Rendezvous
            | FlightPhase::Translunar
            | FlightPhase::LunarOrbit
            | FlightPhase::Undocking
            | FlightPhase::Surface
            | FlightPhase::Launch
            | FlightPhase::Entry => None,
        }
    }

    /// The rendezvous flown, if this is one (APS-103).
    pub fn rendezvous(&self) -> Option<&'static Rendezvous> {
        match self.phase {
            FlightPhase::Rendezvous => self.mission.rendezvous(),
            FlightPhase::Descent
            | FlightPhase::Ascent
            | FlightPhase::Translunar
            | FlightPhase::LunarOrbit
            | FlightPhase::Undocking
            | FlightPhase::Surface
            | FlightPhase::Launch
            | FlightPhase::Entry => None,
        }
    }

    /// Whether this is undocking and descent orbit insertion (APS-123).
    pub fn undocking(&self) -> bool {
        self.phase == FlightPhase::Undocking
    }

    /// Whether this is the stay on the lunar surface (APS-124).
    pub fn surface(&self) -> bool {
        self.phase == FlightPhase::Surface
    }
}

/// The mission phase a flight flies (APS-102).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlightPhase {
    /// Phase 05: the powered descent.
    #[default]
    Descent,
    /// Phase 07: the ascent to orbit.
    Ascent,
    /// Phase 08: the rendezvous with the command module (APS-103).
    Rendezvous,
    /// Phase 02: translunar injection and the midcourse corrections, in the command module
    /// (APS-104), flown by [`crate::cruise::Cruise`].
    Translunar,
    /// Phase 09: the entry and splashdown, in the command module (APS-105), flown by
    /// [`crate::cruise::Cruise`] too.
    Entry,
    /// Phase 03: lunar orbit insertion, LOI-1 and LOI-2, in the command module (APS-122),
    /// flown by [`crate::cruise::Cruise`].
    LunarOrbit,
    /// Phase 04: undocking and descent orbit insertion, in the lunar module (APS-123).
    Undocking,
    /// Phase 06: the stay on the lunar surface, in the lunar module (APS-124).
    Surface,
    /// Phase 01: the launch and Earth orbit, in the command module (APS-121), flown by
    /// [`crate::cruise::Cruise`].
    Launch,
}

impl FlightPhase {
    /// Whether the command module flies it, as a [`crate::cruise::Cruise`].
    pub fn command_module(self) -> bool {
        matches!(
            self,
            FlightPhase::Translunar
                | FlightPhase::LunarOrbit
                | FlightPhase::Entry
                | FlightPhase::Launch
        )
    }
}

impl Default for Options {
    /// Apollo 11 as flown: the boulders and the full load; the alarms off; the simplified
    /// computer.
    fn default() -> Self {
        Options {
            mission: Mission::Apollo11,
            site_update: true,
            alarms: false,
            boulders: true,
            fuel: FuelMargin::Apollo11,
            computer: ComputerChoice::Simplified,
            phase: FlightPhase::Descent,
        }
    }
}

/// The computer that flies the descent (APS-87).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComputerChoice {
    /// The simplified Lunar Guidance Computer (`apollosim_agc::simplified`).
    #[default]
    Simplified,
    /// Luminary099, the Apollo 11 flight software, on the emulator (`apollosim_agc::emulator`).
    Luminary099,
}

impl ComputerChoice {
    /// Its name on the mission select screen.
    pub fn name(self) -> &'static str {
        match self {
            ComputerChoice::Simplified => "simplified",
            ComputerChoice::Luminary099 => "Luminary099",
        }
    }

    /// The other one.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            ComputerChoice::Simplified => ComputerChoice::Luminary099,
            ComputerChoice::Luminary099 => ComputerChoice::Simplified,
        }
    }

    /// Its word in a saved flight.
    fn word(self) -> &'static str {
        match self {
            ComputerChoice::Simplified => "simplified",
            ComputerChoice::Luminary099 => "luminary099",
        }
    }
}

/// The landing time loaded into Luminary099 (TLAND): 12 min 35 s after PDI, Apollo 11's
/// planned powered descent [SRC-08].
pub const LANDING: Duration = Duration::from_secs(PDI.as_secs() + 755);

/// The computer flying: the simplified one or Luminary099.
#[derive(Clone, Debug)]
enum Computer {
    Simplified(Box<Lgc>),
    Luminary(Box<Luminary>),
}

impl Computer {
    fn agc(&self) -> &dyn Agc {
        match self {
            Computer::Simplified(lgc) => lgc.as_ref(),
            Computer::Luminary(luminary) => luminary.as_ref(),
        }
    }

    fn agc_mut(&mut self) -> &mut dyn Agc {
        match self {
            Computer::Simplified(lgc) => lgc.as_mut(),
            Computer::Luminary(luminary) => luminary.as_mut(),
        }
    }
}

/// The great-circle angle between two (latitude, longitude) points in degrees, radians.
pub fn arc((lat1, lon1): (f64, f64), (lat2, lon2): (f64, f64)) -> f64 {
    let rad = |d: f64| d.to_radians();
    let half = |a: f64| sin(a / 2.0) * sin(a / 2.0);
    let h = half(rad(lat2 - lat1)) + cos(rad(lat1)) * cos(rad(lat2)) * half(rad(lon2 - lon1));
    2.0 * asin(h.sqrt())
}

/// The state at PDI of `descent`, in the simulation frame: uprange of the site by the arc between
/// the PDI point and the target, the velocity downrange climbing at the flight-path angle.
pub fn pdi_state(descent: &mission::Descent) -> (Vec3, Vec3) {
    let th = -arc(descent.pdi_point, descent.target);
    let r = LANDING_SITE_RADIUS + descent.altitude * FT;
    let radial = Vec3::new(cos(th), 0.0, sin(th));
    let horizontal = Vec3::new(-sin(th), 0.0, cos(th));
    let gamma = descent.flight_path.to_radians();
    let velocity = (horizontal * cos(gamma) + radial * sin(gamma)) * (descent.speed * FT);
    (radial * r, velocity)
}

/// The descent propellant `descent`'s LM was loaded with, kg: the full mark of its fuel gauge.
pub fn descent_loaded(descent: &mission::Descent) -> f64 {
    match descent.masses {
        MassData::Docked { .. } => Dps::loaded().descent,
        MassData::AfterDoi { descent_loaded, .. } => descent_loaded * LB,
    }
}

/// The masses at the start of `descent`, less the `fuel` offload from the descent propellant.
/// Apollo 11: LM-5 loaded [SRC-08 table B-1, 9-XIII to 9-XV], the descent propellant less
/// descent orbit insertion from the rocket equation. Apollo 12: LM-6 after DOI [SRC-32 table
/// A-I, §8.13].
pub fn masses(descent: &mission::Descent, fuel: FuelMargin) -> Masses {
    match descent.masses {
        MassData::Docked {
            docked,
            ascent,
            doi,
        } => {
            let (docked, ascent) = (docked * LB, ascent * LB);
            let loaded = Dps::loaded().descent;
            let rcs = Rcs::loaded();
            let dry = docked - loaded - ascent - rcs[0] - rcs[1];
            // Rocket equation: the mass that DOI's velocity change burned from the docked mass.
            let doi = docked * (1.0 - (-doi * FT / dps::EXHAUST_VELOCITY).exp());
            Masses {
                dry,
                descent: loaded - doi - fuel.offload(),
                ascent,
                rcs,
            }
        }
        MassData::AfterDoi {
            total,
            descent_loaded,
            doi_burned,
            ascent,
            rcs,
        } => {
            let descent = (descent_loaded - doi_burned) * LB;
            let (ascent, rcs) = (ascent * LB, [rcs * LB / 2.0; 2]);
            Masses {
                dry: total * LB - descent - ascent - rcs[0] - rcs[1],
                descent: descent - fuel.offload(),
                ascent,
                rcs,
            }
        }
    }
}

/// The state at the start of `descent`, [`LEAD`] before PDI: the PDI state coasted backwards.
pub fn initial_state(descent: &mission::Descent, fuel: FuelMargin) -> State {
    let (position, velocity) = pdi_state(descent);
    // Coast backwards: reverse the velocity, coast, reverse again.
    let back = coast(
        StateVector {
            position: [position.x, position.y, position.z],
            velocity: [-velocity.x, -velocity.y, -velocity.z],
            epoch: Duration::ZERO,
        },
        LEAD,
    );
    State {
        position: Vec3::new(back.position[0], back.position[1], back.position[2]),
        velocity: -Vec3::new(back.velocity[0], back.velocity[1], back.velocity[2]),
        masses: masses(descent, fuel),
        ..State::default()
    }
}

/// What the crew did at one step (APS-73).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// A DSKY key, before the step.
    Key(Input),
    /// The crew's controls as set for the step.
    Crew(Crew),
    /// A jump to the next event of the cruise, before the step (APS-104).
    Jump,
    /// The optics' controls as set for the step (APS-112).
    Optics(OpticsControls),
    /// MARK, or MARK REJECT, before the step (APS-112).
    Mark {
        /// MARK REJECT rather than MARK.
        reject: bool,
    },
    /// The LM's alignment optical telescope, before the step (APS-124).
    Aot(AotAct),
}

/// What the crew does with the AOT (APS-124).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AotAct {
    /// The next detent.
    Detent,
    /// The cursor turned one step, + or −.
    Cursor(i8),
    /// The spiral turned one step, + or −.
    Spiral(i8),
    /// Coarse or fine steps.
    Step,
    /// MARK X.
    MarkX,
    /// MARK Y.
    MarkY,
    /// MARK REJECT.
    Reject,
}

impl AotAct {
    fn text(self) -> String {
        match self {
            AotAct::Detent => "detent".into(),
            AotAct::Cursor(d) => format!("cursor {d}"),
            AotAct::Spiral(d) => format!("spiral {d}"),
            AotAct::Step => "step".into(),
            AotAct::MarkX => "markx".into(),
            AotAct::MarkY => "marky".into(),
            AotAct::Reject => "reject".into(),
        }
    }

    fn from_text(text: &str) -> Option<Self> {
        let sign = |s: &str| s.parse::<i8>().ok().filter(|d| matches!(d, -1 | 1));
        Some(match text.split_once(' ') {
            Some(("cursor", d)) => AotAct::Cursor(sign(d)?),
            Some(("spiral", d)) => AotAct::Spiral(sign(d)?),
            None => match text {
                "detent" => AotAct::Detent,
                "step" => AotAct::Step,
                "markx" => AotAct::MarkX,
                "marky" => AotAct::MarkY,
                "reject" => AotAct::Reject,
                _ => return None,
            },
            _ => return None,
        })
    }
}

/// The command module's optics controls (APS-112): the mode switch and the optics hand
/// controller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpticsControls {
    /// The optics mode switch.
    pub mode: OpticsMode,
    /// The hand controller's fast rate.
    pub fast: bool,
    /// The hand controller on the shaft and the trunnion: −1, 0 or +1.
    pub hand: [i8; 2],
}

impl OpticsControls {
    fn text(self) -> String {
        let mode = match self.mode {
            OpticsMode::Zero => "zero",
            OpticsMode::Cmc => "cmc",
            OpticsMode::Manual => "manual",
        };
        format!(
            "mode={mode} fast={} hand={},{}",
            u8::from(self.fast),
            self.hand[0],
            self.hand[1]
        )
    }

    fn from_text(text: &str, n: usize) -> Result<Self, String> {
        let bad = || format!("line {n}: optics {text}");
        let mut c = OpticsControls::default();
        let mut seen = 0;
        for part in text.split(' ') {
            let (key, value) = part.split_once('=').ok_or_else(bad)?;
            match key {
                "mode" => {
                    c.mode = match value {
                        "zero" => OpticsMode::Zero,
                        "cmc" => OpticsMode::Cmc,
                        "manual" => OpticsMode::Manual,
                        _ => return Err(bad()),
                    };
                }
                "fast" => c.fast = value == "1",
                "hand" => {
                    let (a, b) = value.split_once(',').ok_or_else(bad)?;
                    let axis = |v: &str| {
                        v.parse::<i8>()
                            .ok()
                            .filter(|v| (-1..=1).contains(v))
                            .ok_or_else(bad)
                    };
                    c.hand = [axis(a)?, axis(b)?];
                }
                _ => return Err(bad()),
            }
            seen += 1;
        }
        if seen == 3 { Ok(c) } else { Err(bad()) }
    }
}

/// A flight's inputs: enough to fly it again exactly (APS-73).
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    /// The options it was built with.
    pub options: Options,
    /// The seed of its terrain, radar noise and other random numbers.
    pub seed: u64,
    /// Steps flown.
    pub steps: u64,
    /// The keys and the control changes, with the number of steps flown before them, in order.
    pub acts: Vec<(u64, Act)>,
}

/// The first line of a saved flight, with the format's version (APS-74).
const HEADER: &str = "apollosim-flight 1";

impl Recording {
    /// The recording as lines of text: what a saved flight holds (APS-74).
    pub fn to_text(&self) -> String {
        let o = self.options;
        let fuel = match o.fuel {
            FuelMargin::Apollo11 => "apollo11",
            FuelMargin::Tight => "tight",
            FuelMargin::VeryTight => "very-tight",
        };
        let mut text = format!(
            "{HEADER}\noptions alarms={} boulders={} fuel={fuel} computer={} mission={} \
             site_update={}\nseed {}\nsteps {}\n",
            o.alarms,
            o.boulders,
            o.computer.word(),
            o.mission.word(),
            o.site_update,
            self.seed,
            self.steps
        );
        // Written only for an ascent or a rendezvous: a descent's saved flight reads as before
        // APS-102.
        let phase = match o.phase {
            FlightPhase::Descent => None,
            FlightPhase::Ascent => Some("ascent"),
            FlightPhase::Rendezvous => Some("rendezvous"),
            FlightPhase::Translunar => Some("translunar"),
            FlightPhase::Entry => Some("entry"),
            FlightPhase::LunarOrbit => Some("loi"),
            FlightPhase::Undocking => Some("doi"),
            FlightPhase::Surface => Some("surface"),
            FlightPhase::Launch => Some("launch"),
        };
        if let Some(phase) = phase {
            text = text.replacen(" site_update=", &format!(" phase={phase} site_update="), 1);
        }
        for (at, act) in &self.acts {
            let line = match act {
                Act::Key(Input::Keycode(code)) => format!("key {at} keycode {code}"),
                Act::Key(Input::Pro) => format!("key {at} pro"),
                Act::Crew(c) => format!("crew {at} {}", crew_text(c)),
                Act::Jump => format!("jump {at}"),
                Act::Optics(c) => format!("optics {at} {}", c.text()),
                Act::Mark { reject: false } => format!("mark {at}"),
                Act::Mark { reject: true } => format!("reject {at}"),
                Act::Aot(a) => format!("aot {at} {}", a.text()),
            };
            text.push_str(&line);
            text.push('\n');
        }
        text
    }

    /// The ground elapsed time it reaches.
    pub fn get(&self) -> SimClock {
        let flown = u32::try_from(self.steps).map_or(Duration::MAX, |n| STEP * n);
        SimClock::at(self.options.start().saturating_add(flown))
    }

    /// Reads a recording written by [`Recording::to_text`], or says in one line why it cannot.
    pub fn from_text(text: &str) -> Result<Recording, String> {
        let mut lines = text
            .lines()
            .enumerate()
            .map(|(i, l)| (i + 1, l.trim()))
            .filter(|(_, l)| !l.is_empty());
        match lines.next() {
            Some((_, HEADER)) => {}
            Some((_, l)) if l.starts_with("apollosim-flight ") => {
                return Err(format!("unknown saved flight version: {l}"));
            }
            _ => return Err("not a saved flight".into()),
        }
        let mut field = |name: &str| -> Result<(usize, String), String> {
            match lines.next() {
                Some((n, l)) => match l.strip_prefix(name).and_then(|r| r.strip_prefix(' ')) {
                    Some(rest) => Ok((n, rest.to_owned())),
                    None => Err(format!("line {n}: expected {name}")),
                },
                None => Err(format!("missing {name}")),
            }
        };
        let (n, options) = field("options")?;
        let words = pairs(&options, n)?;
        let flag = |name| match get(&words, name, n)? {
            "true" => Ok(true),
            "false" => Ok(false),
            v => Err(format!("line {n}: {name}={v}")),
        };
        let fuel = match get(&words, "fuel", n)? {
            "apollo11" => FuelMargin::Apollo11,
            "tight" => FuelMargin::Tight,
            "very-tight" => FuelMargin::VeryTight,
            v => return Err(format!("line {n}: fuel={v}")),
        };
        // Absent from flights saved before APS-87: the simplified computer.
        let computer = match words.iter().find(|(k, _)| *k == "computer") {
            None => ComputerChoice::Simplified,
            Some((_, "simplified")) => ComputerChoice::Simplified,
            Some((_, "luminary099")) => ComputerChoice::Luminary099,
            Some((_, v)) => return Err(format!("line {n}: computer={v}")),
        };
        // Absent from flights saved before APS-106: Apollo 11, with the update.
        let mission = match words.iter().find(|(k, _)| *k == "mission") {
            None => Mission::Apollo11,
            Some((_, v)) => {
                Mission::from_word(v).ok_or_else(|| format!("line {n}: mission={v}"))?
            }
        };
        let site_update = match words.iter().find(|(k, _)| *k == "site_update") {
            None => true,
            Some(_) => flag("site_update")?,
        };
        // Absent from flights saved before APS-102, and from descents: the descent.
        let phase = match words.iter().find(|(k, _)| *k == "phase") {
            None | Some((_, "descent")) => FlightPhase::Descent,
            Some((_, "ascent")) if mission.ascent().is_some() => FlightPhase::Ascent,
            Some((_, "rendezvous")) if mission.rendezvous().is_some() => FlightPhase::Rendezvous,
            Some((_, "translunar")) if mission == Mission::Apollo11 => FlightPhase::Translunar,
            Some((_, "entry")) if mission == Mission::Apollo11 => FlightPhase::Entry,
            Some((_, "loi")) if mission == Mission::Apollo11 => FlightPhase::LunarOrbit,
            Some((_, "doi")) if mission == Mission::Apollo11 => FlightPhase::Undocking,
            Some((_, "surface")) if mission == Mission::Apollo11 => FlightPhase::Surface,
            Some((_, "launch")) if mission == Mission::Apollo11 => FlightPhase::Launch,
            Some((_, v)) => return Err(format!("line {n}: phase={v}")),
        };
        let options = Options {
            mission,
            site_update,
            alarms: flag("alarms")?,
            boulders: flag("boulders")?,
            fuel,
            computer,
            phase,
        };
        let (n, seed) = field("seed")?;
        let seed = number(&seed, n)?;
        let (n, steps) = field("steps")?;
        let steps = number(&steps, n)?;
        let mut acts: Vec<(u64, Act)> = vec![];
        for (n, line) in lines {
            let mut parts = line.splitn(3, ' ');
            let (kind, at, rest) = (parts.next(), parts.next(), parts.next().unwrap_or(""));
            let at: u64 = number(at.unwrap_or(""), n)?;
            if at > steps || acts.last().is_some_and(|(last, _)| *last > at) {
                return Err(format!("line {n}: step {at} out of order"));
            }
            let act = match (kind, rest) {
                (Some("key"), "pro") => Act::Key(Input::Pro),
                (Some("key"), rest) => match rest.strip_prefix("keycode ") {
                    Some(code) => match number::<u8>(code, n)? {
                        code @ 0..32 => Act::Key(Input::Keycode(code)),
                        code => return Err(format!("line {n}: keycode {code}")),
                    },
                    None => return Err(format!("line {n}: key {rest}")),
                },
                (Some("crew"), rest) => Act::Crew(crew_from(rest, n)?),
                (Some("jump"), "")
                    if phase.command_module()
                        || matches!(phase, FlightPhase::Undocking | FlightPhase::Surface) =>
                {
                    Act::Jump
                }
                (Some("optics"), rest) if phase.command_module() => {
                    Act::Optics(OpticsControls::from_text(rest, n)?)
                }
                (Some("mark"), "") if phase.command_module() => Act::Mark { reject: false },
                (Some("reject"), "") if phase.command_module() => Act::Mark { reject: true },
                (Some("aot"), rest) if phase == FlightPhase::Surface => Act::Aot(
                    AotAct::from_text(rest).ok_or_else(|| format!("line {n}: aot {rest}"))?,
                ),
                _ => return Err(format!("line {n}: {line}")),
            };
            acts.push((at, act));
        }
        Ok(Recording {
            options,
            seed,
            steps,
            acts,
        })
    }
}

/// The crew's controls as `name=value` words.
fn crew_text(c: &Crew) -> String {
    // Every field named, so that a new one cannot be forgotten here.
    let Crew {
        abort,
        abort_stage,
        engine_armed,
        auto_throttle,
        lgc_in_control,
        mode_select_pgncs,
        mode_control,
        rod_clicks,
        rhc_clicks,
        rhc,
        thc,
        throttle,
        // Set by the simulation each step, not by the crew (APS-121).
        on_pad: _,
    } = *c;
    let bit = u8::from;
    let mode = match mode_control {
        ModeControl::Off => "off",
        ModeControl::AttitudeHold => "att-hold",
        ModeControl::Auto => "auto",
    };
    // The THC only when out of its centre (APS-103), so that older saves read the same.
    let thc = if thc.active() {
        format!(" thc={},{},{}", thc.x, thc.y, thc.z)
    } else {
        String::new()
    };
    // The manual throttle only when set (APS-123), in whole percent.
    let throttle = if throttle > 0.0 {
        format!(" throttle={}", (throttle * 100.0).round() as i64)
    } else {
        String::new()
    };
    format!(
        "abort={} abort_stage={} engine_armed={} auto_throttle={} lgc={} pgncs={} mode={mode} \
         rod={rod_clicks} clicks={},{},{} rhc={},{},{}{thc}{throttle}",
        bit(abort),
        bit(abort_stage),
        bit(engine_armed),
        bit(auto_throttle),
        bit(lgc_in_control),
        bit(mode_select_pgncs),
        rhc_clicks.pitch,
        rhc_clicks.yaw,
        rhc_clicks.roll,
        rhc.roll,
        rhc.pitch,
        rhc.yaw,
    )
}

/// The crew's controls from [`crew_text`]'s words, on line `n`.
fn crew_from(text: &str, n: usize) -> Result<Crew, String> {
    let words = pairs(text, n)?;
    let bit = |name| match get(&words, name, n)? {
        "1" => Ok(true),
        "0" => Ok(false),
        v => Err(format!("line {n}: {name}={v}")),
    };
    let three = |name| -> Result<[i32; 3], String> {
        let v = get(&words, name, n)?;
        let parts: Vec<i32> = v
            .split(',')
            .map(|x| number(x, n))
            .collect::<Result<_, _>>()?;
        parts
            .try_into()
            .map_err(|_| format!("line {n}: {name}={v}"))
    };
    let mode_control = match get(&words, "mode", n)? {
        "off" => ModeControl::Off,
        "att-hold" => ModeControl::AttitudeHold,
        "auto" => ModeControl::Auto,
        v => return Err(format!("line {n}: mode={v}")),
    };
    let [pitch, yaw, roll] = three("clicks")?;
    let rhc = three("rhc")?;
    let thc = if words.iter().any(|(name, _)| *name == "thc") {
        let [x, y, z] = three("thc")?;
        let axis = |v: i32| -> Result<i8, String> {
            match v {
                -1..=1 => Ok(v as i8),
                _ => Err(format!("line {n}: thc={x},{y},{z}")),
            }
        };
        Translation {
            x: axis(x)?,
            y: axis(y)?,
            z: axis(z)?,
        }
    } else {
        Translation::default()
    };
    let throttle = match words.iter().find(|(name, _)| *name == "throttle") {
        Some((_, v)) => match number(v, n)? {
            p @ 0..=100 => f64::from(p) / 100.0,
            _ => return Err(format!("line {n}: throttle={v}")),
        },
        None => 0.0,
    };
    Ok(Crew {
        throttle,
        abort: bit("abort")?,
        abort_stage: bit("abort_stage")?,
        engine_armed: bit("engine_armed")?,
        auto_throttle: bit("auto_throttle")?,
        lgc_in_control: bit("lgc")?,
        mode_select_pgncs: bit("pgncs")?,
        mode_control,
        rod_clicks: number(get(&words, "rod", n)?, n)?,
        rhc_clicks: Clicks { pitch, yaw, roll },
        rhc: Deflection {
            roll: rhc[0],
            pitch: rhc[1],
            yaw: rhc[2],
        },
        thc,
        on_pad: false,
    })
}

/// The `name=value` words of a line `n`.
fn pairs(text: &str, n: usize) -> Result<Vec<(&str, &str)>, String> {
    text.split_whitespace()
        .map(|w| w.split_once('=').ok_or(format!("line {n}: {w}")))
        .collect()
}

/// The value of `name` among `words`, on line `n`.
fn get<'a>(words: &[(&str, &'a str)], name: &str, n: usize) -> Result<&'a str, String> {
    words
        .iter()
        .find(|(k, _)| *k == name)
        .map(|(_, v)| *v)
        .ok_or(format!("line {n}: missing {name}"))
}

/// A number on line `n`.
fn number<T: std::str::FromStr>(text: &str, n: usize) -> Result<T, String> {
    text.parse()
        .map_err(|_| format!("line {n}: not a number: {text}"))
}

/// The flight every second, for the debrief (APS-73).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Ground elapsed time, s.
    pub get: f64,
    /// Altitude above the landing-site sphere, ft; in a rendezvous, the range to the command
    /// module, ft.
    pub altitude: f64,
    /// Altitude rate, ft/s, positive up; in a rendezvous, the range rate, positive opening.
    pub rate: f64,
    /// Descent propellant, percent of Apollo 11's load; in an ascent, the ascent propellant,
    /// percent of its load; in a rendezvous, the RCS propellant, percent of what the ascent left.
    pub fuel: f64,
}

/// Steps between two [`Sample`]s: one second.
const SAMPLE_EVERY: u64 = 50;

/// How long one press holds the THC out of detent (APS-103).
pub const THC_PRESS: Duration = Duration::from_millis(500);

/// One run of the descent: the world, the computer, the event log and CAPCOM; what the crew did
/// and a trace, to replay and debrief it.
#[derive(Clone, Debug)]
pub struct Flight {
    /// The simulated world; its clock reads the ground elapsed time.
    pub sim: Simulation<Lm>,
    /// The computer flying it.
    computer: Computer,
    /// What happened, with CAPCOM's call-outs.
    pub events: EventLog,
    capcom: Capcom,
    options: Options,
    /// What the crew did so far.
    recording: Recording,
    /// The controls as last recorded.
    last_crew: Crew,
    /// While replaying: the recording played back, the next act and the controls it sets.
    script: Option<(Recording, usize, Crew)>,
    /// The flight every second.
    trace: Vec<Sample>,
    /// When the vehicle came to rest on the surface.
    rest: Option<SimClock>,
    /// Whether the ground's landing site update has been uplinked (APS-106).
    site_updated: bool,
    /// In an ascent: whether the ascent engine has lit (APS-102).
    ascent_lit: bool,
    /// In an ascent: the insertion, at the ascent engine's cutoff.
    insertion: Option<Insertion>,
    /// In a rendezvous: the burns flown (APS-103).
    burns: Burns,
    /// The THC axes held by [`Flight::thc`]: the direction and the step it is released at.
    thc_held: [Option<(i8, u64)>; 3],
    /// In phase 04: the ground and the DOI burn (APS-123).
    undocking: Option<Box<Ground>>,
    /// In phase 06: the ground and the alignments (APS-124).
    stay: Option<Box<Stay>>,
    /// In phase 06: the alignment optical telescope.
    aot: Aot,
}

impl Flight {
    /// The descent of `options.mission` with `options`, ten minutes before PDI, the computer in
    /// P63.
    pub fn new(options: Options) -> Self {
        Self::seeded(options, DEFAULT_SEED)
    }

    /// The Apollo 11 descent with `options`, at GET 102:23:05, the computer in P63.
    pub fn apollo11(options: Options) -> Self {
        Self::new(Options {
            mission: Mission::Apollo11,
            ..options
        })
    }

    /// The same flight again, its recorded keys and controls played back at their steps, the
    /// player's own ignored; after the recording's end it flies on without input.
    pub fn replaying(recording: &Recording) -> Self {
        let mut flight = Self::seeded(recording.options, recording.seed);
        let crew = flight.last_crew;
        flight.script = Some((recording.clone(), 0, crew));
        flight
    }

    /// The recorded flight flown again to its last step, then the player's: the same state,
    /// to the bit, as when it was recorded (APS-74).
    pub fn resume(recording: &Recording) -> Self {
        let mut flight = Self::replaying(recording);
        for _ in 0..recording.steps {
            flight.step();
        }
        flight.script = None;
        flight
    }

    /// The descent with `options`, its random numbers drawn from `seed`.
    fn seeded(options: Options, seed: u64) -> Self {
        if let Some(ascent) = options.ascent() {
            return Self::seeded_ascent(options, seed, ascent);
        }
        if let Some(rendezvous) = options.rendezvous() {
            return Self::seeded_rendezvous(options, seed, rendezvous);
        }
        if options.undocking() {
            return Self::seeded_undocking(options, seed);
        }
        if options.surface() {
            return Self::seeded_surface(options, seed);
        }
        let descent = options.mission.descent();
        let start = initial_state(descent, options.fuel);
        let terrain = Terrain::new(seed).boulders(options.boulders);
        let mut sim = Simulation::new(start, Lm::default(), seed)
            .with_terrain(terrain)
            .starting_at(SimClock::at(descent.start()));
        sim.set_abort_fault(descent.abort_fault);
        // The computer trims the engine (APS-46): the model's stand-in trim is off.
        sim.model_mut()
            .inner_mut()
            .inner_mut()
            .0
            .set_auto_trim(false);
        let position = [start.position.x, start.position.y, start.position.z];
        let velocity = [start.velocity.x, start.velocity.y, start.velocity.z];
        let computer = match options.computer {
            ComputerChoice::Simplified => {
                let mut lgc = if options.alarms {
                    Lgc::apollo11_alarms()
                } else {
                    Lgc::new()
                };
                lgc.navigation.set_mass(start.masses.total());
                lgc.navigation.load(StateVector {
                    position,
                    velocity,
                    epoch: Duration::ZERO,
                });
                Computer::Simplified(Box::new(lgc))
            }
            ComputerChoice::Luminary099 => {
                let mut luminary = Luminary::apollo11(&Descent {
                    position,
                    velocity,
                    get: descent.start().as_secs_f64(),
                    mass: start.masses.total(),
                    landing: (descent.pdi + descent.landing).as_secs_f64(),
                });
                luminary.set_radar_cdu_jitter(options.alarms);
                Computer::Luminary(Box::new(luminary))
            }
        };
        // The descent configuration: the computer in control, attitude in AUTO, the engine
        // armed under the computer's throttle.
        *sim.crew_mut() = Crew {
            engine_armed: true,
            auto_throttle: true,
            lgc_in_control: true,
            mode_control: ModeControl::Auto,
            ..Crew::default()
        };
        let crew = *sim.crew();
        let mut flight = Flight {
            sim,
            computer,
            events: EventLog::new(),
            capcom: Capcom::new(options.mission),
            options,
            recording: Recording {
                options,
                seed,
                steps: 0,
                acts: vec![],
            },
            last_crew: crew,
            script: None,
            trace: vec![],
            rest: None,
            site_updated: false,
            ascent_lit: false,
            insertion: None,
            burns: Burns::default(),
            thc_held: [None; 3],
            undocking: None,
            stay: None,
            aot: Aot::default(),
        };
        // V37E63E: the crew selects the braking phase program.
        for key in [
            Key::Verb,
            Key::Digit(3),
            Key::Digit(7),
            Key::Entr,
            Key::Digit(6),
            Key::Digit(3),
            Key::Entr,
        ] {
            flight.computer.agc_mut().key(key.input());
        }
        // The navigation error (Apollo 12): the computer holds the LM further downrange of its
        // site than it is, by the distance the update corrects. Guidance flies the LM relative to
        // the site, so the error is kept as the site, uprange of the target by that distance.
        if let Some(update) = descent.update {
            flight.move_site(-update.downrange * FT);
        }
        flight.observe();
        flight.sample();
        flight
    }

    /// The ascent from the surface (APS-102): the LM at rest at the descent's target, about four
    /// minutes before TIG; the descent engine safed; the computer in P12 at the flashing V06N33,
    /// the PAD's TIG loaded. The crew loads the PAD's insertion targets at the flashing V06N76.
    fn seeded_ascent(options: Options, seed: u64, ascent: &Ascent) -> Self {
        let terrain = Terrain::new(seed).boulders(options.boulders);
        let ground = terrain.ground(Vec3::new(LANDING_SITE_RADIUS, 0.0, 0.0));
        let start = State {
            position: Vec3::new(LANDING_SITE_RADIUS + ground + FOOTPAD_DEPTH, 0.0, 0.0),
            masses: Masses {
                dry: (ascent.ascent_dry + ascent.descent_structure) * LB,
                descent: ascent.descent_propellant * LB,
                ascent: ascent.ascent_propellant * LB,
                rcs: [ascent.rcs / 2.0 * LB; 2],
            },
            ..State::default()
        };
        let mut sim = Simulation::new(start, Lm::default(), seed)
            .with_terrain(terrain)
            .starting_at(SimClock::at(ascent.start))
            .on_the_surface();
        sim.safe_descent_engine();
        let position = [start.position.x, start.position.y, start.position.z];
        let mass = ascent.lift_off_mass() * LB;
        let computer = match options.computer {
            ComputerChoice::Simplified => {
                let mut lgc = Lgc::new();
                lgc.clock = ascent.start;
                lgc.tig = ascent.tig;
                lgc.navigation.set_mass(mass);
                lgc.navigation.load(StateVector {
                    position,
                    velocity: [0.0; 3],
                    epoch: ascent.start,
                });
                Computer::Simplified(Box::new(lgc))
            }
            ComputerChoice::Luminary099 => {
                Computer::Luminary(Box::new(Luminary::apollo11_ascent(&Surface {
                    position,
                    get: ascent.start.as_secs_f64(),
                    tig: ascent.tig.as_secs_f64(),
                    mass,
                })))
            }
        };
        *sim.crew_mut() = Crew {
            lgc_in_control: true,
            mode_control: ModeControl::Auto,
            ..Crew::default()
        };
        let crew = *sim.crew();
        let mut flight = Flight {
            sim,
            computer,
            events: EventLog::new(),
            capcom: Capcom::ascent(options.mission),
            options,
            recording: Recording {
                options,
                seed,
                steps: 0,
                acts: vec![],
            },
            last_crew: crew,
            script: None,
            trace: vec![],
            rest: None,
            site_updated: false,
            ascent_lit: false,
            insertion: None,
            burns: Burns::default(),
            thc_held: [None; 3],
            undocking: None,
            stay: None,
            aot: Aot::default(),
        };
        // V37E12E: the crew selects powered ascent guidance.
        for key in [
            Key::Verb,
            Key::Digit(3),
            Key::Digit(7),
            Key::Entr,
            Key::Digit(1),
            Key::Digit(2),
            Key::Entr,
        ] {
            flight.computer.agc_mut().key(key.input());
        }
        flight.observe();
        flight.sample();
        flight
    }

    /// The rendezvous (APS-103): Eagle after insertion at 124:51:00, staged, Columbia ahead on
    /// its orbit; the computer in P00 with both state vectors, the radar in LGC mode, attitude in
    /// AUTO. The crew keys P20, then the coelliptic sequence.
    fn seeded_rendezvous(options: Options, seed: u64, rendezvous: &Rendezvous) -> Self {
        let (start, csm) = rendezvous::initial(rendezvous);
        let mut sim = Simulation::new(start, Lm::default(), seed)
            .with_target(csm)
            .starting_at(SimClock::at(rendezvous.start))
            .in_orbit();
        sim.stage(0.0);
        let at = |v: Vec3| [v.x, v.y, v.z];
        let mass = start.masses.total();
        let computer = match options.computer {
            ComputerChoice::Simplified => {
                let mut lgc = Lgc::new();
                lgc.clock = rendezvous.start;
                lgc.navigation.set_mass(mass);
                lgc.navigation.set_ascent(false);
                lgc.dap.set_ascent();
                // The coast's wide deadband, kept through the burns.
                lgc.dap
                    .set_deadband(apollosim_agc::simplified::WIDE_DEADBAND);
                lgc.navigation.load(StateVector {
                    position: at(start.position),
                    velocity: at(start.velocity),
                    epoch: rendezvous.start,
                });
                lgc.load_target(at(csm.position), at(csm.velocity), rendezvous.start);
                Computer::Simplified(Box::new(lgc))
            }
            ComputerChoice::Luminary099 => {
                Computer::Luminary(Box::new(Luminary::apollo11_rendezvous(&Orbit {
                    position: at(start.position),
                    velocity: at(start.velocity),
                    csm_position: at(csm.position),
                    csm_velocity: at(csm.velocity),
                    get: rendezvous.start.as_secs_f64(),
                    mass,
                })))
            }
        };
        *sim.crew_mut() = Crew {
            lgc_in_control: true,
            mode_select_pgncs: true,
            mode_control: ModeControl::Auto,
            ..Crew::default()
        };
        let crew = *sim.crew();
        let mut flight = Flight {
            sim,
            computer,
            events: EventLog::new(),
            capcom: Capcom::rendezvous(options.mission),
            options,
            recording: Recording {
                options,
                seed,
                steps: 0,
                acts: vec![],
            },
            last_crew: crew,
            script: None,
            trace: vec![],
            rest: None,
            site_updated: false,
            ascent_lit: false,
            insertion: None,
            burns: Burns::default(),
            thc_held: [None; 3],
            undocking: None,
            stay: None,
            aot: Aot::default(),
        };
        flight.observe();
        flight.sample();
        flight
    }

    /// Phase 04 (APS-123): Eagle just undocked from Columbia at 100:12:00, Columbia alongside
    /// and 40 ft ahead; the descent stage attached; the computer in P00 with both state vectors,
    /// its clock at GET.
    fn seeded_undocking(options: Options, seed: u64) -> Self {
        let start = doi::start_state(options.fuel);
        let along = start.velocity * (1.0 / start.velocity.norm());
        let csm = State {
            position: start.position + along * (40.0 * FT),
            ..start
        };
        let mut sim = Simulation::new(start, Lm::default(), seed)
            .with_target(csm)
            .starting_at(SimClock::at(doi::START))
            .in_orbit();
        // The computer trims the engine (APS-46): the model's stand-in trim is off.
        sim.model_mut()
            .inner_mut()
            .inner_mut()
            .0
            .set_auto_trim(false);
        let at = |v: Vec3| [v.x, v.y, v.z];
        let mass = start.masses.total();
        let computer = match options.computer {
            ComputerChoice::Simplified => {
                let mut lgc = Lgc::new();
                lgc.clock = doi::START;
                lgc.navigation.set_mass(mass);
                lgc.dap
                    .set_deadband(apollosim_agc::simplified::WIDE_DEADBAND);
                lgc.navigation.load(StateVector {
                    position: at(start.position),
                    velocity: at(start.velocity),
                    epoch: doi::START,
                });
                lgc.load_target(at(csm.position), at(csm.velocity), doi::START);
                Computer::Simplified(Box::new(lgc))
            }
            ComputerChoice::Luminary099 => {
                Computer::Luminary(Box::new(Luminary::apollo11_doi(&Orbit {
                    position: at(start.position),
                    velocity: at(start.velocity),
                    csm_position: at(csm.position),
                    csm_velocity: at(csm.velocity),
                    get: doi::START.as_secs_f64(),
                    mass,
                })))
            }
        };
        *sim.crew_mut() = Crew {
            engine_armed: true,
            auto_throttle: true,
            lgc_in_control: true,
            mode_select_pgncs: true,
            mode_control: ModeControl::Auto,
            ..Crew::default()
        };
        let crew = *sim.crew();
        let mut flight = Flight {
            sim,
            computer,
            events: EventLog::new(),
            capcom: Capcom::quiet(options.mission),
            options,
            recording: Recording {
                options,
                seed,
                steps: 0,
                acts: vec![],
            },
            last_crew: crew,
            script: None,
            trace: vec![],
            rest: None,
            site_updated: false,
            ascent_lit: false,
            insertion: None,
            burns: Burns::default(),
            thc_held: [None; 3],
            undocking: Some(Box::default()),
            stay: None,
            aot: Aot::default(),
        };
        flight.observe();
        flight.sample();
        flight
    }

    /// Phase 06 (APS-124): Eagle at rest at Tranquility Base at 102:46:00, with phase 07's
    /// masses, the descent engine safed; its platform inertial, a little off the REFSMMAT; the
    /// computer in P00, its REFSMMAT the lift-off orientation (the site's axes at TIG), its
    /// clock at GET, TIG loaded.
    fn seeded_surface(options: Options, seed: u64) -> Self {
        let ascent = Mission::Apollo11.ascent().expect("Apollo 11 has an ascent");
        let terrain = Terrain::new(seed).boulders(options.boulders);
        let ground = terrain.ground(Vec3::new(LANDING_SITE_RADIUS, 0.0, 0.0));
        let start = State {
            position: Vec3::new(LANDING_SITE_RADIUS + ground + FOOTPAD_DEPTH, 0.0, 0.0),
            masses: Masses {
                dry: (ascent.ascent_dry + ascent.descent_structure) * LB,
                descent: ascent.descent_propellant * LB,
                ascent: ascent.ascent_propellant * LB,
                rcs: [ascent.rcs / 2.0 * LB; 2],
            },
            ..State::default()
        };
        let mut sim = Simulation::new(start, Lm::default(), seed)
            .with_terrain(terrain)
            .starting_at(SimClock::at(surface::START))
            .on_the_surface()
            .with_platform(surface::start_platform());
        sim.safe_descent_engine();
        let get = surface::START.as_secs_f64();
        let rows = surface::site_rows(get);
        let refsmmat = surface::site_rows(surface::TIG.as_secs_f64());
        let spin = surface::spin(get);
        let mass = start.masses.total();
        let computer = match options.computer {
            ComputerChoice::Simplified => {
                let mut lgc = Lgc::new();
                lgc.clock = surface::START;
                lgc.tig = surface::TIG;
                lgc.navigation.set_mass(mass);
                lgc.surface.moon = Some(apollosim_agc::simplified::p57::Moon {
                    epoch: surface::START,
                    site: rows,
                    spin,
                });
                lgc.surface.refsmmat = refsmmat;
                Computer::Simplified(Box::new(lgc))
            }
            ComputerChoice::Luminary099 => {
                // The flight software's frame: Moon-centred, basic axes.
                let mut luminary = Luminary::apollo11_surface(&LuminaryStay {
                    get,
                    refsmmat,
                    lm: surface::lm_state(get, start.position.norm()),
                    csm: surface::csm_state(),
                    mass,
                });
                luminary.set_tig(surface::TIG.as_secs_f64());
                Computer::Luminary(Box::new(luminary))
            }
        };
        *sim.crew_mut() = Crew {
            mode_select_pgncs: true,
            ..Crew::default()
        };
        let crew = *sim.crew();
        let mut flight = Flight {
            sim,
            computer,
            events: EventLog::new(),
            capcom: Capcom::quiet(options.mission),
            options,
            recording: Recording {
                options,
                seed,
                steps: 0,
                acts: vec![],
            },
            last_crew: crew,
            script: None,
            trace: vec![],
            rest: None,
            site_updated: false,
            ascent_lit: false,
            insertion: None,
            burns: Burns::default(),
            thc_held: [None; 3],
            undocking: None,
            stay: Some(Box::default()),
            aot: Aot::default(),
        };
        flight.observe();
        flight.sample();
        flight
    }

    /// In phase 06, the ground and the alignments (APS-124).
    pub fn stay(&self) -> Option<&Stay> {
        self.stay.as_deref()
    }

    /// In phase 06, the alignment optical telescope (APS-124).
    pub fn aot(&self) -> Option<&Aot> {
        self.stay.is_some().then_some(&self.aot)
    }

    /// In phase 06, the stars in the AOT's field (APS-124).
    pub fn aot_field(&self) -> Vec<FieldStar> {
        if self.stay.is_none() {
            return vec![];
        }
        self.aot.field(
            self.get().elapsed().as_secs_f64(),
            self.sim.state().attitude,
        )
    }

    /// The crew's hand on the AOT (APS-124), recorded; ignored while replaying or off the
    /// surface.
    pub fn aot_act(&mut self, act: AotAct) {
        if self.script.is_some() || self.stay.is_none() {
            return;
        }
        self.recording
            .acts
            .push((self.recording.steps, Act::Aot(act)));
        self.apply_aot(act);
    }

    fn apply_aot(&mut self, act: AotAct) {
        match act {
            AotAct::Detent => self.aot.next_detent(),
            AotAct::Cursor(d) => self.aot.turn_cursor(f64::from(d)),
            AotAct::Spiral(d) => self.aot.turn_spiral(f64::from(d)),
            AotAct::Step => self.aot.coarse = !self.aot.coarse,
            AotAct::MarkX => self.sim.press_aot([true, false, false]),
            AotAct::MarkY => self.sim.press_aot([false, true, false]),
            AotAct::Reject => self.sim.press_aot([false, false, true]),
        }
    }

    /// Phase 06's step (APS-124): the calls, the alignments followed, the end.
    fn surface_step(&mut self) {
        let get = self.get().elapsed();
        let met = self.sim.met();
        let program = Some(self.program());
        let display = *self.display();
        let Some(platform) = self.sim.platform().map(|p| p.basic) else {
            return;
        };
        let Some(stay) = self.stay.as_mut() else {
            return;
        };
        for action in stay.step(get, program, &display, platform) {
            match action {
                surface::Action::Call(callout) => {
                    self.events.record(met, EventKind::Capcom(callout));
                }
            }
        }
        if self.rest.is_none()
            && get >= surface::END
            && let Some(stay) = self.stay.as_mut()
        {
            let outcome = stay.end(platform);
            self.sim.end(outcome);
            self.rest = Some(met);
        }
    }

    /// In phase 04, the ground and the DOI burn (APS-123).
    pub fn undocking(&self) -> Option<&Ground> {
        self.undocking.as_deref()
    }

    /// Phase 04's step (APS-123): the ground's calls and uplinks, Columbia's separation, the
    /// DOI burn's record, the end.
    fn undocking_step(&mut self, before: &State) {
        let get = self.get().elapsed();
        let met = self.sim.met();
        let firing = self.sim.model().inner().inner().0.is_on();
        let after = *self.sim.state();
        let csm = self.sim.target().copied();
        let fuel = self.options.fuel;
        let Some(ground) = self.undocking.as_mut() else {
            return;
        };
        let actions = ground.step(
            get,
            STEP.as_secs_f64(),
            (before, &after),
            firing,
            csm.as_ref(),
            fuel,
        );
        for action in actions {
            match action {
                Action::Call(callout) => self.events.record(met, EventKind::Capcom(callout)),
                Action::Signal(acquired) => self.events.record(met, EventKind::Signal(acquired)),
                Action::Uplink => self.uplink_undocking(),
                Action::Separation(dv) => self.sim.push_target(dv),
            }
        }
        if self.rest.is_some() {
            return;
        }
        let Some(ground) = self.undocking.as_mut() else {
            return;
        };
        let outcome = if get >= doi::END {
            ground.end_miss = Some(doi::miss(&after, fuel));
            let (_, perilune) = doi::apsides(after.position, after.velocity);
            Some(if ground.burn.is_none() {
                Outcome::NoDoi
            } else if perilune < 0.0 {
                Outcome::Crash
            } else {
                Outcome::DescentOrbit
            })
        } else if ground.burn.is_none() && !ground.burning() && get >= doi::TIG + doi::NO_DOI_AFTER
        {
            Some(Outcome::NoDoi)
        } else {
            None
        };
        if let Some(outcome) = outcome {
            self.sim.end(outcome);
            self.rest = Some(met);
        }
    }

    /// Houston's uplink in phase 04: the LM's state vector and Columbia's, to the computer;
    /// none during a burn.
    fn uplink_undocking(&mut self) {
        let get = self.get().elapsed();
        let lm = *self.sim.state();
        let csm = self.sim.target().copied().unwrap_or(lm);
        let at = |v: Vec3| [v.x, v.y, v.z];
        match &mut self.computer {
            Computer::Simplified(lgc) => {
                if lgc.external.stage == apollosim_agc::simplified::p40::Stage::Burning {
                    return;
                }
                lgc.navigation.load(StateVector {
                    position: at(lm.position),
                    velocity: at(lm.velocity),
                    epoch: get,
                });
                lgc.load_target(at(csm.position), at(csm.velocity), get);
            }
            Computer::Luminary(luminary) => {
                luminary.uplink_orbit(
                    get.as_secs_f64(),
                    (at(lm.position), at(lm.velocity)),
                    (at(csm.position), at(csm.velocity)),
                );
            }
        }
    }

    /// Where a jump would go now in phase 04 (APS-123), or `None` when it is refused: during a
    /// burn, past an unflown DOI, after the end. Before DOI: to the DOI PAD's read-up, then to
    /// [`UNDOCKING_JUMP_LEAD`] before its TIG; after DOI: to the AOS, then to the end. In phase
    /// 06 (APS-124), to the stay's next event, never during a P57 nor past an alignment still to
    /// fly.
    pub fn jump_target(&self) -> Option<Duration> {
        if let Some(stay) = self.stay.as_deref() {
            if self.rest.is_some() {
                return None;
            }
            return stay.jump_target(self.get().elapsed(), self.program() == 57);
        }
        let ground = self.undocking.as_deref()?;
        if self.rest.is_some() || ground.burning() || self.sim.model().inner().inner().0.is_on() {
            return None;
        }
        if let Some(lgc) = self.simplified() {
            use apollosim_agc::simplified::p40::Stage;
            if matches!(
                lgc.external.stage,
                Stage::Countdown | Stage::Enable | Stage::Burning
            ) {
                return None;
            }
        }
        let now = self.get().elapsed();
        let target = if ground.burn.is_some() {
            if now < doi::AOS2 { doi::AOS2 } else { doi::END }
        } else if now < doi::DOI_PAD {
            doi::DOI_PAD
        } else {
            doi::TIG - UNDOCKING_JUMP_LEAD
        };
        (target > now).then_some(target)
    }

    /// The phase's steps for the fast-forward (APS-125, research R2): PDI, the ascent's TIG, the
    /// rendezvous burns' TIGs, DOI's PAD, TIG, AOS and end, the stay's calls.
    pub fn steps(&self) -> Vec<Step> {
        if let Some(stay) = self.stay.as_deref() {
            return stay.steps();
        }
        if let Some(ascent) = self.options.ascent() {
            return vec![Step::new(ascent.tig, "TIG")];
        }
        if let Some(rendezvous) = self.options.rendezvous() {
            return rendezvous
                .burns
                .iter()
                .map(|b| Step::new(b.tig, format!("TIG {}", b.name)))
                .collect();
        }
        if self.options.undocking() {
            return vec![
                Step::new(doi::DOI_PAD, "DOI PAD"),
                Step::new(doi::TIG, "TIG DOI"),
                Step::new(doi::AOS2, "AOS"),
                Step::new(doi::END, "end of phase"),
            ];
        }
        vec![Step::new(self.options.mission.descent().pdi, "PDI")]
    }

    /// Where a fast-forward would go now (APS-125, research R3), or why it is refused: after the
    /// end, during a burn or a P57, or with no step more than two minutes ahead.
    pub fn next_step(&self) -> Result<Step, Refusal> {
        let (burning, over) = self.burning_and_over();
        if over || self.rest.is_some() {
            Err(Refusal::Over)
        } else if burning {
            Err(Refusal::Burning)
        } else if self.stay.is_some() && self.program() == 57 {
            Err(Refusal::Alignment)
        } else {
            fast::next_of(self.steps(), self.get().elapsed())
        }
    }

    /// What needs the player now, for the fast-forward's early stop (APS-125, research R4).
    pub fn attention(&self) -> Attention {
        let (engine, over) = self.burning_and_over();
        let d = self.display();
        Attention {
            flashing: d.flashing,
            prog: d.light(apollosim_agc::dsky::Light::Prog),
            alarms: self.alarms().iter().filter(|&&a| a != 0).count(),
            engine,
            pads: self
                .undocking
                .as_deref()
                .map_or(0, |g| usize::from(g.pad.is_some())),
            over: over || self.rest.is_some(),
        }
    }

    /// Whether the phase's engine burns, and whether the flight is lost (a descent's crash).
    fn burning_and_over(&self) -> (bool, bool) {
        let dps = self.sim.model().inner().inner().0.is_on();
        match self.options.phase {
            FlightPhase::Ascent => (self.aps().is_on(), false),
            FlightPhase::Rendezvous | FlightPhase::Surface => (false, false),
            FlightPhase::Undocking => (dps, false),
            _ => {
                let touchdown = self.sim.touchdown();
                (dps, touchdown.assessment().is_some() && !touchdown.landed())
            }
        }
    }

    /// Jumps to the next event (recorded), if allowed: both spacecraft coasted, the computer's
    /// clock moved on and the state vectors uplinked. Whether it jumped.
    pub fn jump(&mut self) -> bool {
        if self.script.is_some() {
            return false;
        }
        self.do_jump()
    }

    fn do_jump(&mut self) -> bool {
        let Some(target) = self.jump_target() else {
            return false;
        };
        self.recording.acts.push((self.recording.steps, Act::Jump));
        let from = self.get().elapsed();
        if self.stay.is_some() {
            // On the surface: the LM stays, the gyros drift over the jump, the clocks move on.
            let dt = (target - from).as_secs_f64();
            if let Some(platform) = self.sim.platform_mut() {
                platform.turn(platform.drift * dt);
            }
            let lm = *self.sim.state();
            self.sim.relocate(lm, None, SimClock::at(target));
            let get = target.as_secs_f64();
            let radius = lm.position.norm();
            match &mut self.computer {
                Computer::Simplified(lgc) => lgc.clock = target,
                // The ground's vectors, as Houston gave them at 121:43: P00 has no hours of
                // orbit to catch up on.
                Computer::Luminary(luminary) => luminary.uplink_surface(
                    get,
                    surface::lm_state(get, radius),
                    surface::csm_state(),
                ),
            }
            self.sample();
            return true;
        }
        let lm = doi::coasted(self.sim.state(), from, target);
        let csm = self.sim.target().map(|c| doi::coasted(c, from, target));
        self.sim.relocate(lm, csm, SimClock::at(target));
        match &mut self.computer {
            Computer::Simplified(lgc) => lgc.clock = target,
            Computer::Luminary(luminary) => luminary.set_get(target.as_secs_f64()),
        }
        self.uplink_undocking();
        self.sample();
        true
    }

    /// In a rendezvous, the burns flown so far (APS-103).
    pub fn burns(&self) -> &[BurnRecord] {
        self.burns.records()
    }

    /// In a rendezvous, the command module seen from the LM (APS-103).
    pub fn relative(&self) -> Option<Relative> {
        let csm = self.sim.target()?;
        Some(rendezvous::relative(self.sim.state(), csm))
    }

    /// In an ascent, the insertion once the ascent engine has cut off (APS-102).
    pub fn insertion(&self) -> Option<Insertion> {
        self.insertion
    }

    /// The ascent engine.
    fn aps(&self) -> &crate::aps::Aps {
        &self.sim.model().inner().inner().1.0
    }

    /// What the crew did so far: the options, the seed, the keys and the control changes.
    pub fn recording(&self) -> &Recording {
        &self.recording
    }

    /// Whether this flight plays a recording back.
    pub fn is_replay(&self) -> bool {
        self.script.is_some()
    }

    /// The flight every second since the start.
    pub fn trace(&self) -> &[Sample] {
        &self.trace
    }

    /// How long the vehicle has rested on the surface, if it has.
    pub fn at_rest(&self) -> Option<Duration> {
        self.rest
            .map(|at| self.get().elapsed().saturating_sub(at.elapsed()))
    }

    /// The options it was built with.
    pub fn options(&self) -> Options {
        self.options
    }

    /// The ground elapsed time.
    pub fn get(&self) -> SimClock {
        self.sim.met()
    }

    /// The computer flying, to read it.
    pub fn agc(&self) -> &dyn Agc {
        self.computer.agc()
    }

    /// What the DSKY shows.
    pub fn display(&self) -> &Display {
        self.computer.agc().display()
    }

    /// The program running, 0 if none.
    pub fn program(&self) -> u8 {
        match &self.computer {
            Computer::Simplified(lgc) => lgc.program,
            Computer::Luminary(luminary) => luminary
                .program()
                .and_then(|p| u8::try_from(p).ok())
                .unwrap_or(0),
        }
    }

    /// The last three program alarm codes, oldest first.
    pub fn alarms(&self) -> [u16; 3] {
        match &self.computer {
            Computer::Simplified(lgc) => lgc.alarms,
            Computer::Luminary(luminary) => luminary.alarms(),
        }
    }

    /// The simplified computer, when it flies.
    pub fn simplified(&self) -> Option<&Lgc> {
        match &self.computer {
            Computer::Simplified(lgc) => Some(lgc),
            Computer::Luminary(_) => None,
        }
    }

    /// Luminary099, when it flies.
    pub fn luminary(&self) -> Option<&Luminary> {
        match &self.computer {
            Computer::Simplified(_) => None,
            Computer::Luminary(luminary) => Some(luminary),
        }
    }

    /// Luminary099, when it flies, to debug it (APS-88).
    pub fn luminary_mut(&mut self) -> Option<&mut Luminary> {
        match &mut self.computer {
            Computer::Simplified(_) => None,
            Computer::Luminary(luminary) => Some(luminary),
        }
    }

    /// Whether the computer is halted by its debugger: the flight then holds still.
    #[must_use]
    pub fn halted(&self) -> bool {
        self.luminary()
            .is_some_and(|luminary| luminary.computer().halted())
    }

    /// A DSKY key, to the computer, recorded; ignored in a replay.
    pub fn key(&mut self, input: Input) {
        if self.script.is_none() {
            self.press(input);
        }
    }

    /// Sends and records a DSKY key.
    fn press(&mut self, input: Input) {
        self.recording
            .acts
            .push((self.recording.steps, Act::Key(input)));
        self.computer.agc_mut().key(input);
    }

    /// The crew's switches, read by the computer and the vehicle at each step.
    pub fn crew_mut(&mut self) -> &mut Crew {
        self.sim.crew_mut()
    }

    /// Rate-of-descent switch clicks for the next step: positive DESCENT+ (slower), negative
    /// DESCENT−.
    pub fn rod(&mut self, clicks: i32) {
        self.sim.crew_mut().rod_clicks += clicks;
    }

    /// Hand-controller clicks for the next step.
    pub fn rhc(&mut self, clicks: Clicks) {
        let c = &mut self.sim.crew_mut().rhc_clicks;
        c.roll += clicks.roll;
        c.pitch += clicks.pitch;
        c.yaw += clicks.yaw;
    }

    /// The THC pushed on body `axis` (0 X, 1 Y, 2 Z) towards `direction` (±1) for [`THC_PRESS`];
    /// pushed again the same way, it is held that much longer (APS-103).
    pub fn thc(&mut self, axis: usize, direction: i8) {
        let Some(held) = self.thc_held.get_mut(axis) else {
            return;
        };
        let press = (THC_PRESS.as_secs_f64() / STEP.as_secs_f64()).round() as u64;
        let now = self.recording.steps;
        let until = match *held {
            Some((d, until)) if d == direction && until > now => until + press,
            _ => now + press,
        };
        *held = Some((direction, until));
        let thc = &mut self.sim.crew_mut().thc;
        *[&mut thc.x, &mut thc.y, &mut thc.z][axis] = direction;
    }

    /// Advances the world, the computer, the log and CAPCOM by one step. Clicks are taken once.
    /// A computer halted by its debugger holds the flight still (APS-88).
    pub fn step(&mut self) {
        if self.halted() {
            return;
        }
        let n = self.recording.steps;
        let mut jumps = 0;
        let mut aot = vec![];
        if let Some((recording, next, crew)) = &mut self.script {
            let mut keys = vec![];
            while let Some(&(at, act)) = recording.acts.get(*next)
                && at == n
            {
                match act {
                    Act::Key(input) => keys.push(input),
                    Act::Crew(c) => *crew = c,
                    Act::Jump => jumps += 1,
                    Act::Aot(a) => aot.push(a),
                    Act::Optics(_) | Act::Mark { .. } => {}
                }
                *next += 1;
            }
            let crew = *crew;
            for input in keys {
                self.press(input);
            }
            for _ in 0..jumps {
                self.do_jump();
            }
            *self.sim.crew_mut() = crew;
        }
        for act in aot {
            self.apply_aot(act);
        }
        // The THC back in detent once a press is over.
        for (axis, held) in self.thc_held.iter_mut().enumerate() {
            if held.is_some_and(|(_, until)| n >= until) {
                *held = None;
                let thc = &mut self.sim.crew_mut().thc;
                *[&mut thc.x, &mut thc.y, &mut thc.z][axis] = 0;
            }
        }
        let crew = *self.sim.crew();
        if crew != self.last_crew {
            self.recording.acts.push((n, Act::Crew(crew)));
            self.last_crew = crew;
        }
        self.uplink_site_update();
        // ABORT STAGE in an ascent: the stages separate, the descent stage stays (APS-102).
        if let Some(ascent) = self.options.ascent()
            && crew.abort_stage
        {
            self.sim.stage(ascent.descent_structure * LB);
        }
        let before = *self.sim.state();
        self.sim.step(self.computer.agc_mut());
        if self.options.undocking() {
            self.undocking_step(&before);
        }
        if self.options.surface() {
            self.surface_step();
        }
        if self.options.rendezvous().is_some() {
            let get = self.get().elapsed().as_secs_f64();
            let translating = self.sim.crew().thc.active();
            let guided = self.program() == 41;
            self.burns.step(
                get,
                STEP.as_secs_f64(),
                (&before, self.sim.state()),
                translating,
                guided,
            );
        }
        // An abort program shown in PROG ends the descent (APS-113).
        let prog = self.display().prog;
        if [70, 71].into_iter().any(|p| Pair::number(p) == Some(prog)) {
            self.sim.computer_abort();
        }
        self.recording.steps += 1;
        let crew = self.sim.crew_mut();
        crew.rod_clicks = 0;
        crew.rhc_clicks = Clicks::default();
        self.observe();
        if self.rest.is_none() && self.sim.touchdown().landed() {
            self.rest = Some(self.sim.met());
        }
        self.watch_insertion();
        self.watch_rendezvous();
        if self.recording.steps.is_multiple_of(SAMPLE_EVERY) {
            self.sample();
        }
    }

    /// In a rendezvous: station-keeping, or a missed rendezvous; the flight then ends.
    fn watch_rendezvous(&mut self) {
        let Some(rendezvous) = self.options.rendezvous() else {
            return;
        };
        if self.rest.is_some() {
            return;
        }
        let Some(csm) = self.sim.target() else {
            return;
        };
        let get = self.get().elapsed().as_secs_f64();
        if let Some(outcome) = rendezvous::judge(rendezvous, get, self.sim.state(), csm) {
            self.burns.close();
            self.sim.end(outcome);
            self.rest = Some(self.sim.met());
            // The flight ends there: Houston's "Standing by" said at once [SRC-39 127:52:00].
            if outcome == Outcome::StationKeeping {
                let met = self.sim.met();
                self.events
                    .record(met, EventKind::Capcom(Callout::StandingBy));
            }
        }
    }

    /// In an ascent: the insertion at the ascent engine's cutoff; the flight then ends.
    fn watch_insertion(&mut self) {
        let Some(ascent) = self.options.ascent() else {
            return;
        };
        let on = self.aps().is_on();
        self.ascent_lit |= on;
        if !self.ascent_lit || on || self.insertion.is_some() || self.rest.is_some() {
            return;
        }
        let insertion = Insertion::new(
            self.get().elapsed().as_secs_f64(),
            self.sim.state(),
            ascent.ascent_propellant * LB,
        );
        self.insertion = Some(insertion);
        self.sim.insertion(insertion.orbit());
        self.rest = Some(self.sim.met());
    }

    /// The ground's landing site update, once its time has come (APS-106): the computer's site
    /// moves downrange and CAPCOM says so. Off with [`Options::site_update`].
    fn uplink_site_update(&mut self) {
        let Some(update) = self.options.mission.descent().update else {
            return;
        };
        if self.site_updated || !self.options.site_update || self.get().elapsed() < update.at {
            return;
        }
        self.site_updated = true;
        self.move_site(update.downrange * FT);
        let met = self.sim.met();
        self.events
            .record(met, EventKind::Capcom(Callout::SiteUpdate));
    }

    /// Moves the computer's landing site `distance` metres downrange.
    fn move_site(&mut self, distance: f64) {
        match &mut self.computer {
            Computer::Simplified(lgc) => {
                lgc.uplink_landing_site(distance);
            }
            Computer::Luminary(luminary) => {
                luminary.uplink_landing_site(distance);
            }
        }
    }

    /// Whether the ground's landing site update has been uplinked.
    pub fn site_updated(&self) -> bool {
        self.site_updated
    }

    /// What the player can see, for the next-action hints (APS-115). Reads only.
    pub fn situation(&self) -> crate::hints::Situation {
        use crate::hints::{Context, Events, Situation};
        let (burning, lost) = self.burning_and_over();
        let (context, over) = match self.options.phase {
            FlightPhase::Ascent => (Context::Ascent, self.rest.is_some()),
            FlightPhase::Rendezvous => (Context::Rendezvous, self.rest.is_some()),
            FlightPhase::Undocking => (Context::Undocking, self.rest.is_some()),
            FlightPhase::Surface => (Context::Surface, self.rest.is_some()),
            _ => (Context::Descent(self.options.mission), lost),
        };
        Situation {
            context,
            display: *self.display(),
            program: self.program(),
            alarm: latest_alarm(self.alarms()),
            get: self.get().elapsed(),
            pad: self.undocking.as_deref().and_then(|g| {
                let pad = g.pad.filter(|_| g.burn.is_none())?;
                Some(crate::hints::PadLoads::new("DOI", doi::TIG, pad.dv_ft()))
            }),
            jump: self.jump_target().is_some(),
            events: Events {
                burning,
                burns_flown: self
                    .burns()
                    .iter()
                    .filter(|b| b.name != rendezvous::BRAKING)
                    .count(),
                landed: self.sim.touchdown().landed(),
                site_update: self.options.site_update
                    && self.options.mission.descent().update.is_some()
                    && !self.site_updated,
                over,
                surface: self.surface_aim(),
                ..Events::default()
            },
        }
    }

    /// On the surface, what the hint needs (APS-124).
    fn surface_aim(&self) -> Option<crate::hints::SurfaceAim> {
        let stay = self.stay.as_deref()?;
        let flown = stay.flown();
        let (option, technique, preferred) = surface::PLAN[flown.min(2)];
        let get = self.get().elapsed().as_secs_f64();
        let attitude = self.sim.state().attitude;
        let sighted = stay.sighted();
        // The star being sighted once V54N71 has shown, else the next to choose.
        let star = if stay.marked() {
            sighted.last().copied()
        } else {
            surface::choose(get, attitude, sighted, preferred)
        };
        let hundredths = |v: f64| (v * 100.0).round() as i64;
        let on_star = star.and_then(|(n, _)| {
            self.aot_field()
                .into_iter()
                .find(|s| s.number == Some(n))
                .map(|s| (hundredths(s.reticle.0), hundredths(s.reticle.1)))
        });
        Some(crate::hints::SurfaceAim {
            flown,
            option,
            technique,
            star,
            marked: stay.marked(),
            detent: self.aot.detent,
            counters: (hundredths(self.aot.cursor), hundredths(self.aot.spiral)),
            on_star,
            coarse: self.aot.coarse,
        })
    }

    /// Adds the flight now to the trace.
    fn sample(&mut self) {
        let s = self.sim.state();
        if let (Some(rendezvous), Some(rel)) = (self.options.rendezvous(), self.relative()) {
            self.trace.push(Sample {
                get: self.get().elapsed().as_secs_f64(),
                altitude: rel.range / FT,
                rate: rel.range_rate / FT,
                fuel: s.masses.rcs_total() / (rendezvous.rcs * LB) * 100.0,
            });
            return;
        }
        let r = s.position.norm();
        let up = s.position * (1.0 / r);
        self.trace.push(Sample {
            get: self.get().elapsed().as_secs_f64(),
            altitude: (r - LANDING_SITE_RADIUS) / FT,
            rate: s.velocity.dot(up) / FT,
            fuel: match self.options.ascent() {
                Some(ascent) => s.masses.ascent / (ascent.ascent_propellant * LB) * 100.0,
                None => s.masses.descent / descent_loaded(self.options.mission.descent()) * 100.0,
            },
        });
    }

    /// Logs what changed and lets CAPCOM speak.
    fn observe(&mut self) {
        let dps = &self.sim.model().inner().inner().0;
        let (engine_on, des_qty) = if self.options.ascent().is_some() {
            (self.aps().is_on(), false)
        } else if self.options.rendezvous().is_some() {
            (false, false)
        } else {
            (dps.is_on(), dps.low_level())
        };
        let observation = Observation::new(
            self.computer.agc().display(),
            engine_on,
            des_qty,
            self.sim.touchdown().lunar_contact(),
        );
        let met = self.sim.met();
        self.events.observe(met, &observation);
        let situation = Situation {
            observation,
            alarm: latest_alarm(self.alarms()),
            thrust: self.sim.commands().thrust,
            range: self.relative().map(|r| (r.range, -r.range_rate)),
            burns: self
                .burns()
                .iter()
                .filter(|b| b.name != rendezvous::BRAKING)
                .count(),
        };
        for callout in self.capcom.step(met, &situation) {
            self.events.record(met, EventKind::Capcom(callout));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capcom::Callout;
    use apollosim_agc::io::{Commands, Sensors};

    /// A computer that does nothing.
    struct Idle(apollosim_agc::dsky::Display);

    impl Agc for Idle {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &apollosim_agc::dsky::Display {
            &self.0
        }
        fn step(&mut self, _dt: Duration, _sensors: &Sensors) -> Commands {
            Commands::default()
        }
    }

    /// Altitude above the site, speed, flight-path angle (degrees) and ground range to the
    /// target of `s`.
    fn conditions(s: &State) -> (f64, f64, f64, f64) {
        let r = s.position.norm();
        let up = s.position * (1.0 / r);
        let gamma = (s.velocity.dot(up) / s.velocity.norm()).asin().to_degrees();
        let range = up.x.clamp(-1.0, 1.0).acos() * LANDING_SITE_RADIUS;
        (r - LANDING_SITE_RADIUS, s.velocity.norm(), gamma, range)
    }

    #[test]
    fn the_pdi_point_is_the_mission_report_s() {
        let (p, v) = pdi_state(&mission::APOLLO11);
        let s = State {
            position: p,
            velocity: v,
            ..State::default()
        };
        let (h, speed, gamma, range) = conditions(&s);
        assert!((h / FT - 49_376.0).abs() < 1e-6, "{}", h / FT);
        assert!((speed / FT - 5_564.9).abs() < 1e-6);
        assert!((gamma - 0.03).abs() < 1e-9, "{gamma}");
        // 15.65° of arc: about 474 km uprange.
        assert!((range / 1000.0 - 474.5).abs() < 1.0, "{}", range / 1000.0);
        assert_eq!(p.y, 0.0);
        assert!(p.z < 0.0 && v.z > 0.0, "uprange, flying downrange");
    }

    #[test]
    fn coasting_the_lead_time_reaches_pdi() {
        let start = initial_state(&mission::APOLLO11, FuelMargin::Apollo11);
        let mut sim = Simulation::new(start, Lm::default(), DEFAULT_SEED);
        let mut idle = Idle(Default::default());
        let steps = LEAD.as_millis() / 20;
        for _ in 0..steps {
            sim.step(&mut idle);
        }
        let (h, speed, gamma, range) = conditions(sim.state());
        let (ph, pspeed, pgamma, prange) = conditions(&State {
            position: pdi_state(&mission::APOLLO11).0,
            velocity: pdi_state(&mission::APOLLO11).1,
            ..State::default()
        });
        assert!((h - ph).abs() < 100.0 * FT, "{} ft", (h - ph) / FT);
        assert!(
            (speed - pspeed).abs() < 1.0 * FT,
            "{}",
            (speed - pspeed) / FT
        );
        assert!((gamma - pgamma).abs() < 0.05, "{gamma}");
        assert!((range - prange).abs() < 1_000.0, "{}", range - prange);
        // Ten minutes before, the LM is higher and farther.
        let (h0, ..) = conditions(&start);
        assert!(h0 > ph);
    }

    #[test]
    fn the_masses_are_lm_5_s() {
        let m = masses(&mission::APOLLO11, FuelMargin::Apollo11);
        let doi = DOCKED_MASS - m.total();
        // About 270 lb for DOI's 76.4 ft/s.
        assert!((doi / LB - 270.0).abs() < 15.0, "{}", doi / LB);
        assert!((m.total() + doi - DOCKED_MASS).abs() < 1.0 * LB);
        assert_eq!(m.ascent, ASCENT_LOAD);
        assert_eq!(m.rcs, Rcs::loaded());
        assert!((m.dry / LB - 9_238.5).abs() < 1.0, "{}", m.dry / LB);
        for (fuel, lb) in [(FuelMargin::Tight, 300.0), (FuelMargin::VeryTight, 600.0)] {
            let less = m.descent - masses(&mission::APOLLO11, fuel).descent;
            assert!((less / LB - lb).abs() < 1e-9);
        }
    }

    #[test]
    fn apollo12_starts_ten_minutes_before_its_pdi() {
        let options = Options {
            mission: Mission::Apollo12,
            ..Options::default()
        };
        let flight = Flight::new(options);
        assert_eq!(flight.get().to_string(), "110:10:38");
        assert_eq!(flight.options().mission, Mission::Apollo12);
        assert!(!flight.site_updated());
        // The state at PDI: table 5-III's altitude, speed and flight-path angle [SRC-32].
        let d = Mission::Apollo12.descent();
        let (p, v) = pdi_state(d);
        let s = State {
            position: p,
            velocity: v,
            ..State::default()
        };
        let (altitude, speed, gamma, range) = conditions(&s);
        assert!((altitude - 8.0 * 1852.0).abs() < 0.01, "{altitude}");
        assert!((speed - 5_566.0 * FT).abs() < 1e-9);
        assert!((gamma + 0.02).abs() < 1e-9);
        assert!((range - arc(d.pdi_point, d.target) * LANDING_SITE_RADIUS).abs() < 1e-6);
        // LM-6 after DOI [SRC-32 table A-I, §8.13].
        let m = masses(d, FuelMargin::Apollo11);
        assert!((m.total() - 33_719.3 * LB).abs() < 1e-6, "{m:?}");
        assert!((m.descent - 18_176.5 * LB).abs() < 1e-6);
        assert!((descent_loaded(d) - 18_429.0 * LB).abs() < 1e-9);
        // The start is the PDI state coasted ten minutes back.
        assert_eq!(flight.trace()[0].get, d.start().as_secs_f64());
    }

    #[test]
    fn fuel_margins_cycle_and_have_names() {
        let mut f = FuelMargin::default();
        let mut names = vec![];
        for _ in 0..3 {
            names.push(f.name());
            f = f.next();
        }
        assert_eq!(f, FuelMargin::Apollo11);
        assert_eq!(names, ["as flown", "tight", "very tight"]);
    }

    #[test]
    fn the_flight_starts_at_102_23_05_in_p63() {
        let flight = Flight::apollo11(Options::default());
        assert_eq!(flight.get().to_string(), "102:23:05");
        assert_eq!(flight.program(), 63);
        assert_eq!(flight.display().prog.text(), "63");
        assert_eq!(flight.options(), Options::default());
        assert!(flight.sim.terrain().has_boulders());
        let smooth = Flight::apollo11(Options {
            boulders: false,
            ..Options::default()
        });
        assert!(!smooth.sim.terrain().has_boulders());
        let events: Vec<_> = flight.events.events().map(|e| e.kind).collect();
        assert!(events.contains(&EventKind::Program(63)), "{events:?}");
    }

    /// Flies `flight` answering PRO to the computer's requests only, until it rests on the
    /// ground; returns the distance from the target, m, and the GET of contact.
    fn fly(flight: &mut Flight) -> (f64, Duration) {
        loop {
            flight.step();
            let d = *flight.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                flight.key(Key::Pro.input());
            }
            if flight.sim.touchdown().landed() {
                break;
            }
            assert!(
                flight.get().elapsed() < PDI + Duration::from_secs(1_000),
                "no landing: P{}",
                flight.program()
            );
        }
        let s = flight.sim.state();
        let site = Vec3::new(LANDING_SITE_RADIUS, 0.0, 0.0);
        let up = s.position * (1.0 / s.position.norm());
        let distance = (up * LANDING_SITE_RADIUS - site).norm();
        (distance, flight.get().elapsed())
    }

    #[test]
    fn with_no_input_the_computer_lands_near_the_target() {
        let mut flight = Flight::apollo11(Options::default());
        let (distance, landed) = fly(&mut flight);
        assert!(distance < 1_000.0, "{distance} m");
        // Apollo 11 touched down at 102:45:40 after a long manual flight; the computer alone is
        // about a minute earlier.
        let get = landed.as_secs_f64() - PDI.as_secs_f64();
        assert!((600.0..800.0).contains(&get), "{get} s after PDI");
        let a = flight.sim.touchdown().assessment().unwrap();
        assert!(a.vertical.abs() < 1.5, "{a:?}");
        let kinds: Vec<_> = flight.events.events().map(|e| e.kind).collect();
        for kind in [
            EventKind::Engine(true),
            EventKind::Program(64),
            EventKind::Program(65),
            EventKind::Contact,
            EventKind::Capcom(Callout::GoForLanding),
        ] {
            assert!(kinds.contains(&kind), "{kind:?} missing: {kinds:?}");
        }
        // Ignition near the flown time.
        let lit = flight
            .events
            .events()
            .find(|e| e.kind == EventKind::Engine(true))
            .unwrap()
            .met
            .elapsed();
        let early = PDI.as_secs_f64() - lit.as_secs_f64();
        assert!(early.abs() < 60.0, "ignition {early} s before 102:33:05");
    }

    #[test]
    fn the_other_options_land_near_the_target_too() {
        // The alarms only weigh on the computer when a monitor verb is keyed; the boulders only
        // change the ground; the least fuel, with both, still lands.
        let options = Options {
            alarms: true,
            boulders: false,
            fuel: FuelMargin::VeryTight,
            ..Options::default()
        };
        let mut flight = Flight::apollo11(options);
        let (distance, _) = fly(&mut flight);
        assert!(distance < 1_000.0, "{options:?}: {distance} m");
        let left = flight
            .sim
            .model()
            .inner()
            .inner()
            .0
            .propellant(flight.sim.state());
        assert!(left.fuel > 0.0 && left.oxidizer > 0.0, "{left:?}");
    }

    #[test]
    fn with_the_alarms_a_monitor_verb_overloads_the_computer() {
        for alarms in [false, true] {
            let mut flight = Flight::apollo11(Options {
                alarms,
                ..Options::default()
            });
            // Through ignition, then V16N68 as Aldrin keyed it.
            while flight.get().elapsed() < PDI + Duration::from_secs(60) {
                flight.step();
                let d = *flight.display();
                if d.flashing && d.verb.text() == "99" {
                    flight.key(Key::Pro.input());
                }
            }
            for key in [
                Key::Verb,
                Key::Digit(1),
                Key::Digit(6),
                Key::Noun,
                Key::Digit(6),
                Key::Digit(8),
                Key::Entr,
            ] {
                flight.key(key.input());
            }
            // CAPCOM answers the first alarm 27 s after it.
            for _ in 0..3_000 {
                flight.step();
            }
            let alarm = latest_alarm(flight.alarms());
            if alarms {
                assert!(matches!(alarm, Some(0o1201 | 0o1202)), "{alarm:?}");
                let kinds: Vec<_> = flight.events.events().map(|e| e.kind).collect();
                assert!(
                    kinds.contains(&EventKind::Capcom(Callout::GoOnThatAlarm)),
                    "{kinds:?}"
                );
            } else {
                assert_eq!(alarm, None);
            }
        }
    }

    /// Steps `flight`, answering PRO, until `done` holds.
    fn until(flight: &mut Flight, done: impl Fn(&Flight) -> bool) {
        while !done(flight) {
            flight.step();
            let d = *flight.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                flight.key(Key::Pro.input());
            }
            assert!(
                flight.get().elapsed() < PDI + Duration::from_secs(1_000),
                "P{} {:?}",
                flight.program(),
                flight
                    .simplified()
                    .unwrap()
                    .burn
                    .map(|b| (b.redesignation, b.vdgvert))
            );
        }
    }

    #[test]
    fn the_crew_redesignates_then_flies_p66() {
        let mut flight = Flight::apollo11(Options::default());
        // P64, the crew's PRO answered: redesignation permitted.
        until(&mut flight, |f| {
            f.simplified()
                .unwrap()
                .burn
                .is_some_and(|b| b.redesignation)
        });
        assert_eq!(flight.program(), 64);
        let site = |f: &Flight| f.simplified().unwrap().burn.unwrap().landing.site;
        let before = site(&flight);
        // Five clicks to the right, one per step, then the next guidance passes.
        for _ in 0..5 {
            flight.rhc(Clicks {
                roll: 1,
                ..Clicks::default()
            });
            flight.step();
        }
        for _ in 0..250 {
            flight.step();
        }
        let after = site(&flight);
        assert!(after[1] > before[1] + 50.0, "{before:?} {after:?}");
        // P65, then ATT HOLD and a DESCENT- click: P66.
        until(&mut flight, |f| f.program() == 65);
        flight.crew_mut().mode_control = ModeControl::AttitudeHold;
        flight.rod(-1);
        until(&mut flight, |f| f.program() == 66);
        flight.step();
        let vd = |f: &Flight| f.simplified().unwrap().burn.unwrap().vdgvert;
        let v0 = vd(&flight);
        flight.rod(1);
        // Taken at the next guidance pass.
        for _ in 0..150 {
            flight.step();
        }
        assert!((vd(&flight) - v0 - FT).abs() < 1e-6, "{v0} {}", vd(&flight));
    }

    /// Flies with keys and control changes: PRO answers, five clicks right in P64, ATT HOLD and
    /// ROD clicks in P65; `steps` steps in all.
    fn piloted(flight: &mut Flight, steps: u64) {
        for i in 0..steps {
            let d = *flight.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                flight.key(Key::Pro.input());
            }
            let burn = flight.simplified().unwrap().burn;
            if flight.program() == 64 && burn.is_some_and(|b| b.redesignation) && i % 100 == 0 {
                flight.rhc(Clicks {
                    roll: 1,
                    ..Clicks::default()
                });
            }
            if flight.program() == 65 {
                flight.crew_mut().mode_control = ModeControl::AttitudeHold;
                flight.rod(-1);
            }
            if flight.program() == 66 && i % 250 == 0 {
                flight.rod(1);
            }
            flight.step();
        }
    }

    fn bits(f: &Flight) -> Vec<u64> {
        let s = f.sim.state();
        [
            s.position.x,
            s.position.y,
            s.position.z,
            s.velocity.x,
            s.velocity.y,
            s.velocity.z,
            s.attitude.w,
            s.attitude.x,
            s.masses.descent,
            s.masses.rcs[0],
        ]
        .map(f64::to_bits)
        .to_vec()
    }

    #[test]
    fn a_replay_flies_the_same_flight_to_the_bit() {
        let mut flight = Flight::apollo11(Options {
            alarms: true,
            ..Options::default()
        });
        let steps = (PDI - START + Duration::from_secs(700)).as_millis() as u64 / 20;
        piloted(&mut flight, steps);
        let recording = flight.recording().clone();
        assert_eq!(recording.steps, steps);
        assert_eq!(recording.seed, DEFAULT_SEED);
        let keys = recording
            .acts
            .iter()
            .filter(|(_, a)| matches!(a, Act::Key(_)));
        assert!(keys.count() >= 2, "PRO twice at least");
        assert!(
            recording.acts.iter().any(
                |(_, a)| matches!(a, Act::Crew(c) if c.mode_control == ModeControl::AttitudeHold)
            ),
            "{:?}",
            recording.acts
        );
        let mut replay = Flight::replaying(&recording);
        assert!(replay.is_replay() && !flight.is_replay());
        for _ in 0..steps {
            // The player's own inputs do nothing in a replay.
            replay.key(Key::Rset.input());
            replay.crew_mut().abort = true;
            replay.rod(5);
            replay.step();
        }
        assert_eq!(bits(&replay), bits(&flight));
        assert_eq!(replay.display(), flight.display());
        assert_eq!(replay.trace(), flight.trace());
        assert_eq!(
            replay.recording(),
            &recording,
            "the replay records the same flight"
        );
        // After the recording, it flies on.
        replay.step();
        assert_eq!(replay.recording().steps, steps + 1);
    }

    #[test]
    fn a_recording_reads_back_from_its_text() {
        let crew = Crew {
            abort_stage: true,
            mode_select_pgncs: true,
            mode_control: ModeControl::AttitudeHold,
            rod_clicks: -3,
            rhc_clicks: Clicks {
                pitch: 1,
                yaw: -2,
                roll: 3,
            },
            rhc: Deflection {
                roll: -42,
                pitch: 7,
                yaw: 0,
            },
            ..Crew::default()
        };
        let recording = Recording {
            options: Options {
                mission: Mission::Apollo12,
                site_update: false,
                alarms: true,
                boulders: false,
                fuel: FuelMargin::VeryTight,
                computer: ComputerChoice::Luminary099,
                phase: FlightPhase::Descent,
            },
            seed: u64::MAX,
            steps: 900,
            acts: vec![
                (0, Act::Key(Key::Verb.input())),
                (0, Act::Key(Input::Pro)),
                (10, Act::Crew(crew)),
                (900, Act::Crew(Crew::default())),
            ],
        };
        let text = recording.to_text();
        assert!(
            text.starts_with(
                "apollosim-flight 1\noptions alarms=true boulders=false fuel=very-tight \
                 computer=luminary099 mission=apollo12 site_update=false\n"
            ),
            "{text}"
        );
        assert_eq!(Recording::from_text(&text), Ok(recording.clone()));
        for fuel in [FuelMargin::Apollo11, FuelMargin::Tight] {
            let r = Recording {
                options: Options {
                    fuel,
                    ..Options::default()
                },
                ..recording.clone()
            };
            assert_eq!(Recording::from_text(&r.to_text()), Ok(r));
        }
        let apollo14 = Recording {
            options: Options {
                mission: Mission::Apollo14,
                ..recording.options
            },
            ..recording.clone()
        };
        let saved = apollo14.to_text();
        assert!(saved.contains("mission=apollo14"), "{saved}");
        assert_eq!(Recording::from_text(&saved), Ok(apollo14));
        // Blank lines and spaces at the ends are let through.
        let loose = text.replace('\n', " \n\n");
        assert_eq!(Recording::from_text(&loose), Ok(recording));
    }

    #[test]
    fn an_ascent_saves_its_phase_and_resumes_to_the_bit() {
        let options = Options {
            phase: FlightPhase::Ascent,
            ..Options::default()
        };
        let mut flight = Flight::new(options);
        assert_eq!(flight.get().to_string(), "124:18:00");
        for _ in 0..200 {
            flight.step();
        }
        flight.key(Key::Pro.input());
        flight.crew_mut().abort_stage = true;
        for _ in 0..100 {
            flight.step();
        }
        let text = flight.recording().to_text();
        assert!(text.contains(" phase=ascent "), "{text}");
        let recording = Recording::from_text(&text).unwrap();
        assert_eq!(recording, *flight.recording());
        assert_eq!(recording.get(), flight.get());
        let resumed = Flight::resume(&recording);
        assert_eq!(resumed.sim.state(), flight.sim.state());
        assert!(resumed.sim.staged());
        // A descent's saved flight says nothing of the phase; an ascent of Apollo 12 is refused.
        let descent = Flight::new(Options::default()).recording().to_text();
        assert!(!descent.contains("phase="));
        let bad = text.replace("mission=apollo11", "mission=apollo12");
        assert!(
            Recording::from_text(&bad)
                .unwrap_err()
                .contains("phase=ascent")
        );
    }

    #[test]
    fn a_rendezvous_saves_its_phase_and_thc_and_resumes_to_the_bit() {
        let options = Options {
            phase: FlightPhase::Rendezvous,
            ..Options::default()
        };
        let mut flight = Flight::new(options);
        assert_eq!(flight.get().to_string(), "124:51:00");
        assert!(flight.relative().is_some() && flight.burns().is_empty());
        for _ in 0..100 {
            flight.step();
        }
        // One press: half a second forward; two presses up: a second.
        flight.thc(2, 1);
        flight.thc(0, 1);
        flight.thc(0, 1);
        flight.step();
        let thc = flight.sim.crew().thc;
        assert_eq!((thc.x, thc.y, thc.z), (1, 0, 1));
        // Held 25 steps, back in detent as the next one starts.
        for _ in 0..25 {
            flight.step();
        }
        let thc = flight.sim.crew().thc;
        assert_eq!((thc.x, thc.z), (1, 0), "forward released after 0.5 s");
        for _ in 0..25 {
            flight.step();
        }
        assert!(!flight.sim.crew().thc.active(), "up released after 1 s");
        // Saved with a translation under way.
        flight.thc(1, -1);
        flight.step();
        let text = flight.recording().to_text();
        assert!(text.contains(" phase=rendezvous "), "{text}");
        assert!(text.contains(" thc=0,-1,0"), "{text}");
        let recording = Recording::from_text(&text).unwrap();
        assert_eq!(recording, *flight.recording());
        let resumed = Flight::resume(&recording);
        assert_eq!(resumed.sim.state(), flight.sim.state());
        assert_eq!(resumed.sim.target(), flight.sim.target());
        // Only Apollo 11's rendezvous can be flown.
        let bad = text.replace("mission=apollo11", "mission=apollo12");
        assert!(
            Recording::from_text(&bad)
                .unwrap_err()
                .contains("phase=rendezvous")
        );
    }

    #[test]
    fn a_bad_saved_flight_says_why() {
        let good = "apollosim-flight 1\noptions alarms=false boulders=true fuel=apollo11\nseed 7\nsteps 10\n";
        // Saved before APS-87, without the computer: the simplified one.
        let old = Recording::from_text(good).unwrap();
        assert_eq!(old.options.computer, ComputerChoice::Simplified);
        // Saved before APS-106, without the mission: Apollo 11, with the update.
        assert_eq!(
            (old.options.mission, old.options.site_update),
            (Mission::Apollo11, true)
        );
        let missions = good.replace("apollo11\n", "apollo11 mission=apollo11 site_update=true\n");
        assert_eq!(Recording::from_text(&missions), Ok(old.clone()));
        let simplified = good.replace("apollo11\n", "apollo11 computer=simplified\n");
        assert_eq!(Recording::from_text(&simplified), Ok(old));
        let crew = "crew 5 abort=0 abort_stage=0 engine_armed=1 auto_throttle=1 lgc=1 pgncs=1 mode=auto rod=0 clicks=0,0,0 rhc=0,0,0";
        assert!(Recording::from_text(&format!("{good}{crew}\n")).is_ok());
        for (text, why) in [
            ("", "not a saved flight"),
            ("hello", "not a saved flight"),
            ("apollosim-flight 2\n", "unknown saved flight version"),
            ("apollosim-flight 1\n", "missing options"),
            ("apollosim-flight 1\nseed 1\n", "line 2: expected options"),
            (
                &good.replace("alarms=false", "alarms=no"),
                "line 2: alarms=no",
            ),
            (
                &good.replace("fuel=apollo11", "fuel=lots"),
                "line 2: fuel=lots",
            ),
            (
                &good.replace("fuel=apollo11", "fuel=apollo11 mission=apollo13"),
                "line 2: mission=apollo13",
            ),
            (
                &good.replace("fuel=apollo11", "fuel=apollo11 site_update=maybe"),
                "line 2: site_update=maybe",
            ),
            (
                &good.replace("fuel=apollo11", "fuel=apollo11 computer=hal"),
                "line 2: computer=hal",
            ),
            (&good.replace(" fuel=apollo11", ""), "line 2: missing fuel"),
            (
                &good.replace("boulders=true", "boulders"),
                "line 2: boulders",
            ),
            (&good.replace("seed 7", "seed x"), "line 3: not a number: x"),
            (&good.replace("steps 10\n", ""), "missing steps"),
            (
                &format!("{good}key 11 pro\n"),
                "line 5: step 11 out of order",
            ),
            (
                &format!("{good}key 5 pro\nkey 4 pro\n"),
                "line 6: step 4 out of order",
            ),
            (&format!("{good}key 1 keycode 40\n"), "line 5: keycode 40"),
            (&format!("{good}key 1 enter\n"), "line 5: key enter"),
            (&format!("{good}jump 1\n"), "line 5: jump 1"),
            (&format!("{good}key x pro\n"), "line 5: not a number: x"),
            (
                &format!("{good}{}\n", crew.replace("mode=auto", "mode=up")),
                "line 5: mode=up",
            ),
            (
                &format!("{good}{}\n", crew.replace("abort=0", "abort=2")),
                "line 5: abort=2",
            ),
            (
                &format!("{good}{}\n", crew.replace("rhc=0,0,0", "rhc=0,0")),
                "line 5: rhc=0,0",
            ),
            (
                &format!("{good}{}\n", crew.replace("rod=0", "rod=a")),
                "line 5: not a number: a",
            ),
        ] {
            let error = Recording::from_text(text).unwrap_err();
            assert!(error.starts_with(why), "{text:?}: {error}");
        }
    }

    #[test]
    fn a_resumed_flight_is_the_saved_one_and_flies_on_the_same() {
        let mut flight = Flight::apollo11(Options::default());
        let steps = (PDI - START + Duration::from_secs(620)).as_millis() as u64 / 20;
        piloted(&mut flight, steps);
        let text = flight.recording().to_text();
        let mut resumed = Flight::resume(&Recording::from_text(&text).unwrap());
        assert_eq!(flight.recording().get(), flight.get());
        assert!(!resumed.is_replay(), "the player's again");
        assert_eq!(bits(&resumed), bits(&flight));
        assert_eq!(resumed.display(), flight.display());
        assert_eq!(resumed.program(), flight.program());
        assert!(resumed.events.events().eq(flight.events.events()));
        assert_eq!(resumed.trace(), flight.trace());
        assert_eq!(resumed.recording(), flight.recording());
        // Both fly on alike under the same inputs.
        piloted(&mut flight, 3_000);
        piloted(&mut resumed, 3_000);
        assert_eq!(bits(&resumed), bits(&flight));
        assert_eq!(resumed.at_rest(), flight.at_rest());
        // The player's inputs count after a resume.
        resumed.key(Key::Rset.input());
        assert_eq!(
            resumed.recording().acts.len(),
            flight.recording().acts.len() + 1
        );
    }

    #[test]
    #[ignore = "timing; run in release"]
    fn a_twenty_minute_flight_resumes_quickly() {
        let mut flight = Flight::apollo11(Options::default());
        for _ in 0..60_000 {
            flight.step();
        }
        let start = std::time::Instant::now();
        let resumed = Flight::resume(flight.recording());
        let took = start.elapsed();
        println!("resume of 20 min: {took:?}");
        assert_eq!(resumed.get(), flight.get());
        assert!(took < Duration::from_secs(5), "{took:?}");
    }

    #[test]
    fn the_trace_samples_every_second() {
        let mut flight = Flight::apollo11(Options::default());
        for _ in 0..250 {
            flight.step();
        }
        let trace = flight.trace();
        assert_eq!(trace.len(), 6, "at the start, then every second");
        assert_eq!(trace[0].get, START.as_secs_f64());
        assert_eq!(trace[5].get, START.as_secs_f64() + 5.0);
        let first = trace[0];
        assert!((first.fuel - 98.5).abs() < 0.5, "{first:?}");
        assert!(first.altitude > 49_376.0 && first.rate < 0.0, "{first:?}");
        assert_eq!(flight.at_rest(), None);
    }

    #[test]
    fn crew_clicks_last_one_step() {
        let mut flight = Flight::apollo11(Options::default());
        flight.rod(-1);
        flight.rhc(Clicks {
            roll: 2,
            pitch: -1,
            yaw: 1,
        });
        flight.rhc(Clicks {
            roll: 1,
            ..Clicks::default()
        });
        assert_eq!(flight.sim.crew().rod_clicks, -1);
        assert_eq!(flight.sim.crew().rhc_clicks.roll, 3);
        flight.step();
        assert_eq!(flight.sim.crew().rod_clicks, 0);
        assert_eq!(flight.sim.crew().rhc_clicks, Clicks::default());
        flight.crew_mut().abort = true;
        flight.step();
        assert!(flight.sim.crew().abort);
    }

    #[test]
    fn the_situation_reads_a_fresh_flight_of_each_lm_phase() {
        use crate::hints::Context;
        let descent = Flight::new(Options::default());
        let s = descent.situation();
        assert_eq!(s.context, Context::Descent(Mission::Apollo11));
        assert_eq!(s.display, *descent.display());
        assert_eq!(
            (s.program, s.get),
            (descent.program(), descent.get().elapsed())
        );
        assert!(s.pad.is_none() && !s.jump && s.alarm.is_none());
        assert!(!s.events.burning && !s.events.landed && !s.events.over);
        for (phase, context) in [
            (FlightPhase::Ascent, Context::Ascent),
            (FlightPhase::Rendezvous, Context::Rendezvous),
        ] {
            let flight = Flight::new(Options {
                phase,
                ..Options::default()
            });
            let s = flight.situation();
            assert_eq!(s.context, context);
            assert_eq!((s.events.burns_flown, s.events.over), (0, false));
        }
    }

    #[test]
    fn a_lunar_orbit_insertion_saves_and_reads_back_as_phase_03() {
        let options = Options {
            phase: FlightPhase::LunarOrbit,
            ..Options::default()
        };
        assert!(FlightPhase::LunarOrbit.command_module());
        assert_eq!(options.start(), crate::cruise::lunar::START);
        let recording = Recording {
            options,
            seed: 0,
            steps: 3,
            acts: vec![(1, Act::Jump)],
        };
        let text = recording.to_text();
        assert!(text.contains(" phase=loi "), "{text}");
        assert_eq!(Recording::from_text(&text), Ok(recording));
    }

    #[test]
    fn the_launch_saves_and_reads_back_as_phase_01() {
        let options = Options {
            phase: FlightPhase::Launch,
            ..Options::default()
        };
        assert!(FlightPhase::Launch.command_module());
        assert_eq!(options.start(), Duration::ZERO);
        let recording = Recording {
            options,
            seed: 0,
            steps: 3,
            acts: vec![(1, Act::Jump)],
        };
        let text = recording.to_text();
        assert!(text.contains(" phase=launch "), "{text}");
        assert_eq!(Recording::from_text(&text), Ok(recording));
    }

    #[test]
    fn undocking_saves_and_reads_back_as_phase_04() {
        let options = Options {
            phase: FlightPhase::Undocking,
            ..Options::default()
        };
        assert!(!FlightPhase::Undocking.command_module());
        assert!(options.undocking());
        assert_eq!(options.start(), crate::doi::START);
        let recording = Recording {
            options,
            seed: 0,
            steps: 3,
            acts: vec![(1, Act::Jump)],
        };
        let text = recording.to_text();
        assert!(text.contains(" phase=doi "), "{text}");
        assert_eq!(Recording::from_text(&text), Ok(recording));
    }

    #[test]
    fn the_surface_saves_and_reads_back_as_phase_06() {
        let options = Options {
            phase: FlightPhase::Surface,
            ..Options::default()
        };
        assert!(!FlightPhase::Surface.command_module());
        assert!(options.surface());
        assert_eq!(options.start(), crate::surface::START);
        let recording = Recording {
            options,
            seed: 0,
            steps: 3,
            acts: vec![(1, Act::Jump)],
        };
        let text = recording.to_text();
        assert!(text.contains(" phase=surface "), "{text}");
        assert_eq!(Recording::from_text(&text), Ok(recording));
    }

    #[test]
    fn the_manual_throttle_is_recorded_and_read_back() {
        let crew = Crew {
            throttle: 0.4,
            ..Crew::default()
        };
        let recording = Recording {
            options: Options {
                phase: FlightPhase::Undocking,
                ..Options::default()
            },
            seed: 0,
            steps: 3,
            acts: vec![(1, Act::Crew(crew)), (2, Act::Crew(Crew::default()))],
        };
        let text = recording.to_text();
        assert!(text.contains(" throttle=40"), "{text}");
        assert_eq!(Recording::from_text(&text), Ok(recording));
        assert!(Recording::from_text(&text.replace("throttle=40", "throttle=140")).is_err());
    }

    fn undocking() -> Flight {
        Flight::new(Options {
            phase: FlightPhase::Undocking,
            ..Options::default()
        })
    }

    #[test]
    fn phase_04_jumps_to_the_pad_then_before_doi_and_replays_the_same() {
        let mut flight = undocking();
        assert_eq!(flight.get().elapsed(), doi::START);
        assert_eq!(flight.jump_target(), Some(doi::DOI_PAD));
        assert!(flight.jump());
        assert_eq!(flight.get().elapsed(), doi::DOI_PAD);
        for _ in 0..10 {
            flight.step();
        }
        // The PAD read up on the flight's state.
        assert!(flight.undocking().and_then(|g| g.pad).is_some());
        assert_eq!(flight.jump_target(), Some(doi::TIG - UNDOCKING_JUMP_LEAD));
        assert!(flight.jump());
        flight.step();
        // The missed calls and both uplinks come at once after a jump.
        let uplinks = flight.undocking().unwrap();
        assert!(uplinks.done(5) && uplinks.done(11));
        // No jump past an unflown DOI.
        assert_eq!(flight.jump_target(), None);
        assert!(!flight.jump());
        // Columbia separated: its range opens.
        assert!(flight.relative().unwrap().range > 12.0);
        let replay = Flight::resume(flight.recording());
        assert_eq!(replay.get(), flight.get());
        assert_eq!(replay.sim.state(), flight.sim.state());
        assert_eq!(replay.sim.target(), flight.sim.target());
    }

    #[test]
    fn phase_06_jumps_wait_for_each_alignment_and_the_aot_replays() {
        let mut flight = Flight::new(Options {
            phase: FlightPhase::Surface,
            ..Options::default()
        });
        assert_eq!(flight.get().elapsed(), surface::START);
        assert_eq!(flight.aot().map(|a| a.detent), Some(2));
        // To T2, then no further before the first alignment.
        assert!(flight.jump());
        let at = flight.get().elapsed();
        assert!(at > surface::START && at < Duration::from_secs(103 * 3600));
        assert_eq!(flight.jump_target(), None);
        assert!(!flight.jump());
        // The call missed in the jump comes at once, Stay for T1; T2 five seconds later.
        for _ in 0..300 {
            flight.step();
        }
        let calls = flight
            .events
            .events()
            .filter(|e| matches!(e.kind, EventKind::Capcom(_)))
            .count();
        assert_eq!(calls, 2);
        // No jump during a P57.
        for key in [Key::Verb, Key::Digit(3), Key::Digit(7), Key::Entr] {
            flight.key(key.input());
            flight.step();
        }
        for key in [Key::Digit(5), Key::Digit(7), Key::Entr] {
            flight.key(key.input());
            flight.step();
        }
        assert_eq!(flight.program(), 57);
        assert_eq!(flight.jump_target(), None);
        // The AOT's acts are recorded and replayed.
        flight.aot_act(AotAct::Detent);
        flight.aot_act(AotAct::Cursor(1));
        flight.aot_act(AotAct::Step);
        flight.aot_act(AotAct::Spiral(-1));
        flight.step();
        let aot = *flight.aot().unwrap();
        assert_eq!((aot.detent, aot.cursor, aot.spiral), (3, 1.0, 359.99));
        let text = flight.recording().to_text();
        assert!(text.contains(" phase=surface "), "{text}");
        assert!(
            text.contains("aot 307 detent\naot 307 cursor 1\n"),
            "{text}"
        );
        let recording = Recording::from_text(&text).unwrap();
        assert_eq!(&recording, flight.recording());
        let replay = Flight::resume(&recording);
        assert_eq!(replay.get(), flight.get());
        assert_eq!(replay.aot(), flight.aot());
        assert_eq!(replay.sim.platform(), flight.sim.platform());
    }

    #[test]
    fn phase_04_without_doi_ends_ten_minutes_after_tig() {
        let mut flight = undocking();
        assert!(flight.jump() && flight.jump());
        while flight.sim.touchdown().assessment().is_none() {
            flight.step();
            assert!(flight.get().elapsed() < doi::TIG + doi::NO_DOI_AFTER + STEP * 2);
        }
        let outcome = flight.sim.touchdown().assessment().map(|a| a.outcome);
        assert_eq!(outcome, Some(Outcome::NoDoi));
        assert_eq!(flight.jump_target(), None);
    }

    #[test]
    fn each_lunar_module_phase_fast_forwards_to_its_steps() {
        use crate::fast::{self, Step};
        use crate::mission::Mission;
        let first = |o: Options| Flight::new(o).next_step().map(|s| (s.name, s.at));
        let after =
            |o: Options, t: Duration| fast::next_of(Flight::new(o).steps(), t).map(|s| s.name);
        for mission in [Mission::Apollo11, Mission::Apollo12, Mission::Apollo14] {
            let options = Options {
                mission,
                ..Options::default()
            };
            assert_eq!(
                first(options),
                Ok(("PDI".to_owned(), mission.descent().pdi))
            );
        }
        let descent = Flight::new(Options::default());
        let calm = descent.attention();
        assert!(!calm.engine && !calm.over && calm.pads == 0, "{calm:?}");
        let ascent = Options {
            phase: FlightPhase::Ascent,
            ..Options::default()
        };
        let tig = Mission::Apollo11.ascent().unwrap().tig;
        assert_eq!(first(ascent), Ok(("TIG".to_owned(), tig)));
        let rendezvous = Options {
            phase: FlightPhase::Rendezvous,
            ..Options::default()
        };
        let burns = Mission::Apollo11.rendezvous().unwrap().burns;
        assert_eq!(first(rendezvous), Ok(("TIG CSI".to_owned(), burns[0].tig)));
        assert_eq!(after(rendezvous, burns[0].tig).unwrap(), "TIG CDH");
        let undocking = Options {
            phase: FlightPhase::Undocking,
            ..Options::default()
        };
        assert_eq!(first(undocking), Ok(("DOI PAD".to_owned(), doi::DOI_PAD)));
        assert_eq!(after(undocking, doi::DOI_PAD).unwrap(), "TIG DOI");
        assert_eq!(after(undocking, doi::TIG).unwrap(), "AOS");
        assert_eq!(after(undocking, doi::AOS2).unwrap(), "end of phase");
        let surface = Options {
            phase: FlightPhase::Surface,
            ..Options::default()
        };
        let stay = Flight::new(surface);
        assert_eq!(
            stay.next_step().map(|s| s.at),
            Ok(Duration::from_secs(102 * 3600 + 51 * 60 + 40))
        );
        assert!(stay.steps().iter().all(|s: &Step| s.name == "CAPCOM call"));
    }
}
