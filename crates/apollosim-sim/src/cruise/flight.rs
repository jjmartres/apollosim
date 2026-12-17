//! The flight of phase 02 (APS-104): the world, the command module's computer, Mission
//! Control's PADs and uplinks, CAPCOM, the jumps, the burns and the outcome, with the recording
//! that flies it again.

use std::time::Duration;

use apollosim_agc::{
    Agc,
    dsky::{Display, Input},
    io::Crew,
    simplified::cmc::Cmc,
};

use crate::{
    capcom::Callout,
    csm,
    earth::{self, NM},
    events::{EventKind, EventLog, Observation},
    math::{Quat, Vec3},
    scenario::{Act, ComputerChoice, Options, Recording},
    state::State,
    time::{STEP, SimClock},
};

use super::{
    ground::{self, PLANS, Pad, Plan},
    world::{END, START, TLI_IGNITION, World, gravity},
};

/// How close to an event a jump stops, and within which no jump is allowed: 15 minutes.
pub const JUMP_LEAD: Duration = Duration::from_secs(15 * 60);
/// The trace's interval of ground elapsed time.
const TRACE_EVERY: Duration = Duration::from_secs(60);
/// The pericynthion that counts as on course, n.mi.
pub const ON_COURSE: (f64, f64) = (50.0, 75.0);

const FT: f64 = 0.3048;

/// The computer flying the command module.
#[derive(Clone, Debug)]
pub enum CmComputer {
    /// The simplified CMC.
    Simplified(Box<Cmc>),
    /// Comanche055 on the emulator.
    Comanche(Box<apollosim_agc::emulator::comanche::Comanche>),
}

impl CmComputer {
    /// The computer behind the common interface.
    pub fn agc(&self) -> &dyn Agc {
        match self {
            CmComputer::Simplified(c) => c.as_ref(),
            CmComputer::Comanche(c) => c.as_ref(),
        }
    }

    fn agc_mut(&mut self) -> &mut dyn Agc {
        match self {
            CmComputer::Simplified(c) => c.as_mut(),
            CmComputer::Comanche(c) => c.as_mut(),
        }
    }

    /// The ground's uplink of `world`'s state vector, after a jump of `jumped`: in
    /// stable-member axes for the simplified CMC, in the reference frame for Comanche055.
    fn uplink(&mut self, world: &World, jumped: Duration) {
        let get = world.met.elapsed();
        let v3 = |v: Vec3| [v.x, v.y, v.z];
        match self {
            CmComputer::Simplified(c) => {
                let s = world.on_platform(&world.state);
                c.uplink(get, v3(s.position), v3(s.velocity));
            }
            CmComputer::Comanche(c) => {
                let _ = jumped;
                c.uplink(
                    get.as_secs_f64(),
                    v3(world.state.position),
                    v3(world.state.velocity),
                );
            }
        }
    }
}

/// How long after a jump the ground sends the state vector again.
const REUPLINK: Duration = Duration::from_secs(10);

/// One sample of the cruise, every minute of ground elapsed time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CruiseSample {
    /// Ground elapsed time, s.
    pub get: f64,
    /// Distance from the Earth's centre, m.
    pub earth: f64,
    /// Altitude above the Moon's mean radius, m.
    pub moon: f64,
    /// Inertial speed, m/s.
    pub speed: f64,
    /// Position, Earth-centred inertial, m.
    pub position: Vec3,
}

/// A burn flown in the cruise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CruiseBurn {
    /// The plan it carries out, if it was near one's TIG; `None` for the S-IVB's TLI.
    pub plan: Option<Plan>,
    /// Its name.
    pub name: &'static str,
    /// Ignition, ground elapsed time.
    pub ignition: SimClock,
    /// The ΔV gained, m/s (gravity left out).
    pub dv: f64,
    /// How long it burned, s.
    pub duration: f64,
}

/// How the cruise ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// At the time of lunar orbit insertion, the predicted pericynthion within
    /// [`ON_COURSE`]: altitude (m) and time.
    OnCourse {
        /// Pericynthion altitude, m.
        pericynthion: f64,
        /// When, ground elapsed time.
        at: Duration,
    },
    /// The predicted pericynthion outside [`ON_COURSE`].
    OffCourse {
        /// Pericynthion altitude, m.
        pericynthion: f64,
        /// When, ground elapsed time.
        at: Duration,
    },
    /// The trajectory met the Moon or the Earth's atmosphere before the end.
    Impact,
}

impl Outcome {
    /// Whether the spacecraft reached the Moon on course.
    pub fn on_course(&self) -> bool {
        matches!(self, Outcome::OnCourse { .. })
    }

    /// Its name on the debrief.
    pub fn name(&self) -> &'static str {
        match self {
            Outcome::OnCourse { .. } => "On course",
            Outcome::OffCourse { .. } => "Off course",
            Outcome::Impact => "Impact",
        }
    }
}

/// The stable member for the cruise: X along the parking orbit's position at the start, Y
/// opposite its angular momentum, Z completing the triad. The burns, in the orbit's plane,
/// keep the middle gimbal near zero.
pub fn platform(state: &State) -> Quat {
    let x = state.position * (1.0 / state.position.norm());
    let h = state.position.cross(state.velocity);
    let y = h * (-1.0 / h.norm());
    let z = x.cross(y);
    csm::from_axes(x, y, z)
}

/// Apollo 11's phase 02.
#[derive(Clone, Debug)]
pub struct Cruise {
    /// The world.
    pub world: World,
    computer: CmComputer,
    /// What happened, with CAPCOM's calls.
    pub events: EventLog,
    options: Options,
    recording: Recording,
    script: Option<(Recording, usize)>,
    ticks: u64,
    trace: Vec<CruiseSample>,
    burns: Vec<CruiseBurn>,
    pads: Vec<Pad>,
    /// The burn under way: its ignition and the ΔV so far.
    burning: Option<(SimClock, f64)>,
    outcome: Option<Outcome>,
    said: u16,
    residuals_at: Option<SimClock>,
    last_crew: Crew,
    cutoff_at: Option<SimClock>,
    /// When the ground uplinks the state vector once more after a jump.
    reuplink_at: Option<Duration>,
}

impl Cruise {
    /// The cruise with `options`, at 2:34:00 in the parking orbit.
    pub fn new(options: Options) -> Self {
        let mut world = World::new(Quat::IDENTITY);
        world.platform = platform(&world.state);
        let computer = match options.computer {
            ComputerChoice::Simplified => {
                CmComputer::Simplified(Box::new(Cmc::new(csm::sivb_masses().total())))
            }
            ComputerChoice::Luminary099 => CmComputer::Comanche(Box::new(
                apollosim_agc::emulator::comanche::Comanche::apollo11(&comanche_setup(&world)),
            )),
        };
        let world_crew = world.crew;
        let mut cruise = Cruise {
            world,
            computer,
            events: EventLog::new(),
            options,
            recording: Recording {
                options,
                seed: 0,
                steps: 0,
                acts: Vec::new(),
            },
            script: None,
            ticks: 0,
            trace: Vec::new(),
            burns: Vec::new(),
            pads: Vec::new(),
            burning: None,
            outcome: None,
            said: 0,
            residuals_at: None,
            last_crew: world_crew,
            cutoff_at: None,
            reuplink_at: None,
        };
        cruise.uplink(Duration::ZERO);
        cruise.sample();
        cruise
    }

    /// The same cruise again, its recorded acts played back at their ticks.
    pub fn replaying(recording: &Recording) -> Self {
        let mut cruise = Self::new(recording.options);
        cruise.script = Some((recording.clone(), 0));
        cruise
    }

    /// The recorded cruise flown again to its last tick, then the player's.
    pub fn resume(recording: &Recording) -> Self {
        let mut cruise = Self::replaying(recording);
        for _ in 0..recording.steps {
            cruise.step();
        }
        // The acts after the last step: a key or a jump just before the save.
        cruise.play_script();
        cruise.script = None;
        cruise
    }

    /// The ground's state vector uplink, in stable-member axes.
    fn uplink(&mut self, jumped: Duration) {
        self.computer.uplink(&self.world, jumped);
    }

    /// The options flown.
    pub fn options(&self) -> Options {
        self.options
    }

    /// The ground elapsed time.
    pub fn get(&self) -> SimClock {
        self.world.met
    }

    /// The computer.
    pub fn agc(&self) -> &dyn Agc {
        self.computer.agc()
    }

    /// The simplified CMC, if it flies.
    pub fn simplified(&self) -> Option<&Cmc> {
        match &self.computer {
            CmComputer::Simplified(c) => Some(c),
            CmComputer::Comanche(_) => None,
        }
    }

    /// Comanche055, if it flies.
    pub fn comanche(&self) -> Option<&apollosim_agc::emulator::comanche::Comanche> {
        match &self.computer {
            CmComputer::Comanche(c) => Some(c),
            CmComputer::Simplified(_) => None,
        }
    }

    /// Comanche055, to debug it.
    pub fn comanche_mut(&mut self) -> Option<&mut apollosim_agc::emulator::comanche::Comanche> {
        match &mut self.computer {
            CmComputer::Comanche(c) => Some(c),
            CmComputer::Simplified(_) => None,
        }
    }

    /// What the DSKY shows.
    pub fn display(&self) -> &Display {
        self.computer.agc().display()
    }

    /// The major mode shown in PROG.
    pub fn program(&self) -> u8 {
        let d = self.display().prog.0;
        match (d[0].value(), d[1].value()) {
            (Some(a), Some(b)) => a * 10 + b,
            _ => 0,
        }
    }

    /// The recording so far.
    pub fn recording(&self) -> &Recording {
        &self.recording
    }

    /// Whether this is a replay still playing.
    pub fn is_replay(&self) -> bool {
        self.script.is_some()
    }

    /// The cruise every minute.
    pub fn trace(&self) -> &[CruiseSample] {
        &self.trace
    }

    /// The burns flown.
    pub fn burns(&self) -> &[CruiseBurn] {
        &self.burns
    }

    /// The PADs read up so far.
    pub fn pads(&self) -> &[Pad] {
        &self.pads
    }

    /// The next PAD to fly: the last read up whose TIG is not more than ten minutes past.
    pub fn current_pad(&self) -> Option<&Pad> {
        self.pads
            .last()
            .filter(|p| self.world.met.elapsed() < p.plan.tig + Duration::from_secs(600))
    }

    /// How it ended, once it has.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// The score once it has ended ([`score`]).
    pub fn score(&self) -> Option<u8> {
        self.outcome.map(|o| score(o, &self.burns, &self.pads))
    }

    /// The crew's controls.
    pub fn crew_mut(&mut self) -> &mut Crew {
        &mut self.world.crew
    }

    /// A DSKY key, recorded.
    pub fn key(&mut self, input: Input) {
        if self.script.is_some() {
            return;
        }
        self.press(input);
    }

    /// Sends and records a DSKY key.
    fn press(&mut self, input: Input) {
        self.recording.acts.push((self.ticks, Act::Key(input)));
        self.computer.agc_mut().key(input);
    }

    /// The events the next jump would stop before: the S-IVB's ignition, the two burns' TIGs
    /// and the end.
    fn events_ahead(&self) -> impl Iterator<Item = Duration> {
        [TLI_IGNITION]
            .into_iter()
            .chain(PLANS.iter().map(|p| p.tig))
            .chain([END])
    }

    /// Where a jump would go now, or `None` when it is refused: during a burn, before the
    /// S-IVB's cutoff, within [`JUMP_LEAD`] of an event, after the end.
    pub fn jump_target(&self) -> Option<Duration> {
        let now = self.world.met.elapsed();
        if self.outcome.is_some() || self.world.burning() || !self.world.docked() {
            return None;
        }
        let next = self.events_ahead().find(|&t| t > now)?;
        if next == END {
            return Some(END);
        }
        let target = next - JUMP_LEAD;
        (target > now).then_some(target)
    }

    /// Jumps to the next event (recorded), if allowed: the coast propagated without the
    /// computer, its clock advanced and the state vector uplinked. Whether it jumped.
    pub fn jump(&mut self) -> bool {
        if self.script.is_some() || self.jump_target().is_none() {
            return false;
        }
        self.do_jump()
    }

    /// Jumps, recorded.
    fn do_jump(&mut self) -> bool {
        let Some(target) = self.jump_target() else {
            return false;
        };
        self.recording.acts.push((self.ticks, Act::Jump));
        let from = self.world.met.elapsed();
        self.world.jump_to(target);
        self.uplink(target - from);
        // Comanche055 may be integrating its old state vector when the uplink lands and store
        // the result over it: the ground sends it again a little later.
        self.reuplink_at = Some(target + REUPLINK);
        self.sample();
        true
    }

    fn sample(&mut self) {
        let (earth, moon) = self.world.distances();
        self.trace.push(CruiseSample {
            get: self.world.get(),
            earth,
            moon,
            speed: self.world.state.velocity.norm(),
            position: self.world.state.position,
        });
    }

    fn call(&mut self, bit: u16, callout: Callout) {
        if self.said & (1 << bit) == 0 {
            self.said |= 1 << bit;
            self.events
                .record(self.world.met, EventKind::Capcom(callout));
        }
    }

    /// One step: the script's acts, the world and the computer, the burns, the PADs, CAPCOM,
    /// the trace and the end.
    pub fn step(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        self.play_script();
        if self.outcome.is_some() {
            return;
        }
        if self.world.crew != self.last_crew {
            self.recording
                .acts
                .push((self.ticks, Act::Crew(self.world.crew)));
            self.last_crew = self.world.crew;
        }
        let was_docked = self.world.docked();
        let before = self.world.state;
        let get0 = self.world.get();
        self.world.step(self.computer.agc_mut());
        self.ticks += 1;
        self.recording.steps = self.ticks;
        self.watch_burn(&before, get0);
        if !was_docked && self.world.docked() {
            self.cutoff_at = Some(self.world.met);
        }
        self.ground();
        if self
            .reuplink_at
            .is_some_and(|at| self.world.met.elapsed() >= at)
        {
            self.reuplink_at = None;
            self.uplink(Duration::ZERO);
        }
        let get = self.world.met.elapsed();
        let last = self.trace.last().map_or(0.0, |s| s.get);
        if get.as_secs_f64() - last >= TRACE_EVERY.as_secs_f64() {
            self.sample();
        }
        let d = self.display();
        let observation = Observation::new(d, self.world.burning(), false, false);
        self.events.observe(self.world.met, &observation);
        self.finish();
    }

    fn play_script(&mut self) {
        let Some((recording, mut next)) = self.script.take() else {
            return;
        };
        while let Some(&(at, act)) = recording.acts.get(next)
            && at == self.ticks
        {
            match act {
                Act::Key(input) => self.press(input),
                Act::Crew(c) => self.world.crew = c,
                Act::Jump => {
                    self.do_jump();
                }
            }
            next += 1;
        }
        self.script = Some((recording, next));
    }

    /// The ΔV of the step, burns opened and closed on the engine's state.
    fn watch_burn(&mut self, before: &State, get0: f64) {
        let after = self.world.state;
        let g = (gravity(get0, before.position) + gravity(self.world.get(), after.position)) * 0.5;
        let sensed = (after.velocity - before.velocity - g * STEP.as_secs_f64()).norm();
        let burning = self.world.burning();
        match (&mut self.burning, burning) {
            (None, true) => self.burning = Some((self.world.met, sensed)),
            (Some((_, dv)), true) => *dv += sensed,
            (Some((ignition, dv)), false) => {
                let (ignition, dv) = (*ignition, *dv + sensed);
                self.burning = None;
                let plan = PLANS
                    .iter()
                    .find(|p| {
                        let t = ignition.elapsed().as_secs_f64() - p.tig.as_secs_f64();
                        (-600.0..3600.0).contains(&t)
                    })
                    .copied();
                let name = match (plan, ignition.elapsed() < START + Duration::from_secs(1800)) {
                    (_, true) => "TLI",
                    (Some(p), false) => p.name,
                    (None, false) => "SPS",
                };
                self.burns.push(CruiseBurn {
                    plan: if name == "TLI" { None } else { plan },
                    name,
                    ignition,
                    dv,
                    duration: (self.world.met.elapsed() - ignition.elapsed()).as_secs_f64(),
                });
                if name != "TLI" {
                    self.residuals_at = Some(self.world.met);
                }
            }
            (None, false) => {}
        }
    }

    /// Mission Control: CAPCOM's calls and the PADs.
    fn ground(&mut self) {
        let get = self.world.met.elapsed();
        let at = |h: u64, m: u64, s: u64| Duration::from_secs((h * 60 + m) * 60 + s);
        self.call(0, Callout::GoForTli);
        if get >= at(2, 43, 18) && !self.world.docked() {
            self.call(1, Callout::MinuteToIgnition);
        }
        let tli = get.saturating_sub(TLI_IGNITION).as_secs();
        let lit = !self.world.docked() && self.world.burning();
        if lit && tli >= 11 {
            self.call(2, Callout::ConfirmIgnition);
        }
        if lit && tli >= 58 {
            self.call(3, Callout::TliOneMinute);
        }
        if lit && tli >= 130 {
            self.call(4, Callout::TliThrustGood);
        }
        if lit && tli >= 218 {
            self.call(5, Callout::TliThreeAndAHalf);
        }
        if lit && tli >= 302 {
            self.call(6, Callout::TliGoAtFive);
        }
        if let Some(cutoff) = self.cutoff_at
            && self.world.met.elapsed() >= cutoff.elapsed() + Duration::from_secs(32)
        {
            self.call(7, Callout::TliCutoff);
        }
        for (k, plan) in PLANS.iter().enumerate() {
            let bit = 8 + k as u16;
            if get >= plan.read_up
                && get < plan.tig
                && self.world.docked()
                && self.said & (1 << bit) == 0
            {
                let pad = ground::solve(plan, &self.world.state, get);
                let tenths = |v: f64| (v * 10.0).round() as i32;
                let dv = pad.dv_ft();
                self.call(
                    bit,
                    Callout::ManeuverPad {
                        evasive: k == 0,
                        dv: [tenths(dv[0]), tenths(dv[1]), tenths(dv[2])],
                        dvt: tenths(pad.dvt()),
                    },
                );
                self.pads.push(pad);
            }
        }
        if let Some(t) = self.residuals_at
            && self.world.met.elapsed() >= t.elapsed() + Duration::from_secs(60)
        {
            self.residuals_at = None;
            let bit = 10 + self.burns.len().min(5) as u16;
            self.call(bit, Callout::CopiedResiduals);
        }
    }

    /// The end: at the time of lunar orbit insertion, or on an impact.
    fn finish(&mut self) {
        let (earth, moon) = self.world.distances();
        if moon <= 0.0 || (self.world.docked() && earth < earth::ENTRY_INTERFACE) {
            self.outcome = Some(Outcome::Impact);
            return;
        }
        if self.world.met.elapsed() >= END {
            let (pericynthion, at) = ground::predict(&self.world.state, self.world.met.elapsed());
            let nm = pericynthion / NM;
            self.outcome = Some(if (ON_COURSE.0..=ON_COURSE.1).contains(&nm) {
                Outcome::OnCourse { pericynthion, at }
            } else if pericynthion <= 0.0 {
                Outcome::Impact
            } else {
                Outcome::OffCourse { pericynthion, at }
            });
            self.sample();
        }
    }

    /// The EMS ΔV counter: the PAD's ΔV less the ΔV sensed along the spacecraft's X axis since
    /// the current burn started (the TLI PAD's 10,435.6 ft/s before cutoff), ft/s.
    pub fn ems(&self) -> f64 {
        let flown = self.burning.map_or(0.0, |(_, dv)| dv) / FT;
        if !self.world.docked() {
            return 10_435.6 - flown;
        }
        match self.current_pad() {
            Some(pad) => pad.dvt() - flown,
            None => -self.burns.last().map_or(0.0, |b| b.dv) / FT + self.last_pad_dvt(),
        }
    }

    fn last_pad_dvt(&self) -> f64 {
        self.pads.last().map_or(0.0, Pad::dvt)
    }

    /// The SPS propellant left, kg.
    pub fn sps_propellant(&self) -> f64 {
        if self.world.docked() {
            self.world.state.masses.descent
        } else {
            csm::SPS_LOADED
        }
    }

    /// The predicted pericynthion from now: altitude (m) and time. Costly: a propagation to
    /// the Moon.
    pub fn predicted_pericynthion(&self) -> (f64, Duration) {
        ground::predict(&self.world.state, self.world.met.elapsed())
    }
}

/// Apollo 11's predicted pericynthion after MCC-2: 61.5 n.mi. at 75:53:35 [SRC-08 table 7-III].
pub const APOLLO_11_PERICYNTHION: (f64, Duration) =
    (61.5, Duration::from_secs((75 * 60 + 53) * 60 + 35));

/// The cruise's score, out of 100: a game rule. Nothing for an impact; 20 off course; on
/// course 50, plus up to 30 for the pericynthion (30 at Apollo 11's 61.5 n.mi., nothing 13.5
/// n.mi. off, the edge of [`ON_COURSE`]), plus 10 for each burn flown within 2 ft/s of its PAD.
pub fn score(outcome: Outcome, burns: &[CruiseBurn], pads: &[Pad]) -> u8 {
    let pericynthion = match outcome {
        Outcome::Impact => return 0,
        Outcome::OffCourse { .. } => return 20,
        Outcome::OnCourse { pericynthion, .. } => pericynthion / NM,
    };
    let within = burns
        .iter()
        .filter(|b| {
            b.plan.is_some_and(|plan| {
                pads.iter()
                    .any(|p| p.plan.name == plan.name && (b.dv / FT - p.dvt()).abs() < 2.0)
            })
        })
        .count()
        .min(2);
    let closeness = (1.0 - (pericynthion - APOLLO_11_PERICYNTHION.0).abs() / 13.5).clamp(0.0, 1.0);
    (50.0 + 30.0 * closeness + 10.0 * within as f64).round() as u8
}

/// What Comanche055 is loaded with at the start: the state vector, the REFSMMAT, the weights
/// after transposition and docking (63,473.0 and 33,294.5 lb, SRC-08 table B-1) and the
/// ephemerides.
pub fn comanche_setup(world: &World) -> apollosim_agc::emulator::comanche::Setup {
    let p = world.platform;
    // REFSMMAT: the rows are the stable member's axes in the reference (inertial) frame.
    let x = p.rotate(Vec3::new(1.0, 0.0, 0.0));
    let y = p.rotate(Vec3::new(0.0, 1.0, 0.0));
    let z = p.rotate(Vec3::new(0.0, 0.0, 1.0));
    let s = &world.state;
    apollosim_agc::emulator::comanche::Setup {
        position: [s.position.x, s.position.y, s.position.z],
        velocity: [s.velocity.x, s.velocity.y, s.velocity.z],
        refsmmat: [[x.x, x.y, x.z], [y.x, y.y, y.z], [z.x, z.y, z.z]],
        get: world.get(),
        csm_weight: 63_473.0,
        lm_weight: 33_294.5,
        ephemeris: super::padload::ephemeris(),
    }
}

#[cfg(test)]
#[path = "flight_tests.rs"]
mod tests;
