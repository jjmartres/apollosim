//! The flight of phase 02 (APS-104): the world, the command module's computer, Mission
//! Control's PADs and uplinks, CAPCOM, the jumps, the burns and the outcome, with the recording
//! that flies it again.
//!
//! Phase 09, the entry (APS-105), is flown by the same flight: Columbia alone from 194:40:00,
//! CM/SM separation on the crew's PRO at P62's request, the entry and the parachutes to
//! splashdown.

use std::time::Duration;

use apollosim_agc::{
    Agc,
    dsky::{Display, Input, Light},
    io::Crew,
    simplified::cmc::{Cmc, Primary},
};

use crate::{
    capcom::Callout,
    csm,
    earth::{self, NM},
    events::{EventKind, EventLog, Observation},
    fast::{self, Attention, Refusal, Step},
    imu,
    math::{Quat, Vec3},
    saturn,
    scenario::{Act, ComputerChoice, FlightPhase, OpticsControls, Options, Recording},
    state::State,
    time::{STEP, SimClock},
};

use super::{
    ground::{self, PLANS, Pad, Plan},
    launch::{self, Insertion},
    lunar, reentry,
    world::{END, START, TLI_IGNITION, World, drift, gravity},
};

/// Houston's P52 before MCC-2 (APS-112): the spacecraft at its P52 and optics calibration
/// attitude, 24:02:00 GET [SRC-41 GET 024:02:10].
pub const P52_EVENT: Duration = Duration::from_secs(24 * 3600 + 2 * 60);
/// Houston's call for the state vector after P52, 24:16:58 GET [SRC-41].
const P52_UPLINK_CALL: Duration = Duration::from_secs(24 * 3600 + 16 * 60 + 58);
/// The two stars of Apollo 11's P52 at 24:16: Vega (code 36, star 30) and Nunki (37, 31)
/// [SRC-41].
pub const P52_STARS: [u8; 2] = [30, 31];

/// A P52 flown in the cruise, as the DSKY showed it, and the platform's misalignment after it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Alignment {
    /// The two star codes marked, as the crew read them (octal digits: 36 for Vega).
    pub stars: [Option<u16>; 2],
    /// The star angle difference, degrees (N05).
    pub difference: Option<f64>,
    /// The gyro torquing angles, degrees (N93), X, Y and Z.
    pub torquing: Option<[f64; 3]>,
    /// The stable member's misalignment from the REFSMMAT once the P52 ended, degrees.
    pub residual: Option<f64>,
    /// The misalignment before it, degrees.
    pub before: Option<f64>,
}

/// The attitude for Apollo 11's P52 on the simulation's REFSMMAT: the sextant's shaft axis on the
/// middle of the two stars, both then within 33° of it (the auto optics' 50° trunnion limit),
/// turned about that axis to keep the middle gimbal angle smallest. Apollo 11's own attitude
/// (roll 330.5, pitch 86.3, yaw 0, read up at 22:55:09 [SRC-41]) was on its PTC REFSMMAT, which
/// the simulation does not fly.
pub fn p52_attitude(platform: Quat) -> Quat {
    p52_attitude_on(platform, P52_STARS)
}

/// [`p52_attitude`] for the catalogue's `stars` (APS-121: Menkent and Nunki at 0:45).
pub fn p52_attitude_on(platform: Quat, stars: [u8; 2]) -> Quat {
    let star = |n: u8| {
        let [x, y, z] = apollosim_agc::simplified::p52::CATALOGUE[usize::from(n) - 1];
        Vec3::new(x, y, z)
    };
    let (a, b) = (star(stars[0]), star(stars[1]));
    let m = a + b;
    let m = m * (1.0 / m.norm());
    let n0 = a.cross(b);
    let n0 = n0 * (1.0 / n0.norm());
    let (c, s) = apollosim_agc::simplified::p52::NB1NB2;
    let mut best = (f64::MAX, Quat::IDENTITY);
    for k in 0..72 {
        let roll = f64::from(k) * 5.0_f64.to_radians();
        // The normal turned about m by `roll`.
        let n = n0 * apollosim_agc::trig::cos(roll) + m.cross(n0) * apollosim_agc::trig::sin(roll);
        let p = n.cross(m);
        let x = p * c + m * s;
        let z = m * c - p * s;
        let q = csm::from_axes(x, n, z);
        let cdu = imu::gimbal_angles(platform.conjugate() * q);
        if cdu.middle.abs() < best.0 {
            best = (cdu.middle.abs(), q);
        }
    }
    best.1
}

/// How close to an event a jump stops, and within which no jump is allowed: 15 minutes.
pub const JUMP_LEAD: Duration = Duration::from_secs(15 * 60);
/// The trace's interval of ground elapsed time.
const TRACE_EVERY: Duration = Duration::from_secs(60);
/// The entry's trace, finer for its ground track (APS-105).
const ENTRY_TRACE_EVERY: Duration = Duration::from_secs(5);
/// Lunar orbit insertion's trace, finer for the orbit drawn about the Moon (APS-122).
const LUNAR_TRACE_EVERY: Duration = Duration::from_secs(20);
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
    ///
    /// About the Moon if `moon` (APS-122): the state vector relative to the Moon, and the
    /// simplified CMC's mass brought up to date for the next burn.
    fn uplink(&mut self, world: &World, jumped: Duration, moon: bool) {
        let get = world.met.elapsed();
        let v3 = |v: Vec3| [v.x, v.y, v.z];
        let s = &world.state;
        let (position, velocity) = if moon {
            lunar::relative(s.position, s.velocity, world.get())
        } else {
            (s.position, s.velocity)
        };
        match self {
            CmComputer::Simplified(c) => {
                // In the stable member the computer believes in: the REFSMMAT's.
                let r = world.refsmmat.conjugate();
                let primary = if moon {
                    c.mass = s.masses.total();
                    Primary::Moon
                } else {
                    Primary::Earth
                };
                c.uplink_about(get, v3(r.rotate(position)), v3(r.rotate(velocity)), primary);
            }
            CmComputer::Comanche(c) => {
                let _ = jumped;
                c.uplink_about(get.as_secs_f64(), v3(position), v3(velocity), moon);
            }
        }
    }
}

impl CmComputer {
    /// The spacecraft turned outside the simulation: the computer holds its new attitude.
    fn place(&mut self, world: &World) {
        match self {
            CmComputer::Simplified(c) => c.hold_new_attitude(),
            CmComputer::Comanche(c) => {
                c.place(imu::gimbal_angles(world.on_platform(&world.state).attitude));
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
    /// The entry (APS-105): the command module on the water, `miss_target` and `miss_apollo`
    /// n.mi. from the target and from Apollo 11's landing point, at the peak load `peak_g`.
    Splashdown {
        /// From the splash target, n.mi.
        miss_target: f64,
        /// From Apollo 11's landing point, n.mi.
        miss_apollo: f64,
        /// The peak load, g.
        peak_g: f64,
    },
    /// The entry lost: no separation, a skip-out to the phase's end, or a crushing load.
    Lost,
    /// Lunar orbit insertion (APS-122): in orbit about the Moon at the end, its apolune and
    /// perilune (m above the Moon's mean radius).
    LunarOrbit {
        /// Apolune, m.
        apolune: f64,
        /// Perilune, m.
        perilune: f64,
    },
    /// Lunar orbit insertion not performed: the spacecraft swung past the Moon.
    NoLoi,
    /// The launch (APS-121): in the parking orbit at phase 02's start, the platform aligned;
    /// its apogee and perigee (m above the equatorial radius).
    ParkingOrbit {
        /// Apogee, m.
        apogee: f64,
        /// Perigee, m.
        perigee: f64,
    },
    /// The launch: in orbit, the platform not realigned, `misalignment` degrees off.
    NotAligned {
        /// The stable member's misalignment from the REFSMMAT, degrees.
        misalignment: f64,
    },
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
            Outcome::Splashdown { .. } => "Splashdown",
            Outcome::Lost => "Lost",
            Outcome::LunarOrbit { .. } => "Lunar orbit",
            Outcome::NoLoi => "No LOI",
            Outcome::ParkingOrbit { .. } => "Parking orbit",
            Outcome::NotAligned { .. } => "Not aligned",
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
    said: u64,
    residuals_at: Option<SimClock>,
    last_crew: Crew,
    cutoff_at: Option<SimClock>,
    /// When the ground uplinks the state vector once more after a jump.
    reuplink_at: Option<Duration>,
    /// The optics controls last recorded.
    last_optics: OpticsControls,
    /// The P52 flown, once its stars are marked.
    alignment: Alignment,
    /// The star N71 shows, 0 or 1, while it shows it.
    sighting: Option<usize>,
    /// The ticks at which the optics hand controller lets go, shaft and trunnion (0: held
    /// by no press).
    hand_release: [u64; 2],
    roll_release: u64,
    /// The orbit about the Moon after each lunar burn, apolune and perilune, m (APS-122).
    orbits: Vec<(f64, f64)>,
    /// The launch's insertion, once reached (APS-121).
    insertion: Option<Insertion>,
    /// The launch: V16N44 (R30) has shown.
    orbit_checked: bool,
}

/// One press of the optics hand controller holds it this many steps: half a second.
const HAND_PRESS: u64 = 25;

impl Cruise {
    /// The cruise with `options`, at 2:34:00 in the parking orbit.
    pub fn new(options: Options) -> Self {
        let launching = options.phase == FlightPhase::Launch;
        let mut world = if launching {
            World::launch(launch::misalignment())
        } else if options.phase == FlightPhase::Entry {
            // The platform aligned for the entry; its drift since is left out.
            World::entry(reentry::entry_platform())
        } else if options.phase == FlightPhase::LunarOrbit {
            World::lunar_orbit()
        } else {
            let mut world = World::new(Quat::IDENTITY);
            world.platform = platform(&world.state);
            world.refsmmat = world.platform;
            world.drift = drift();
            world
        };
        if !launching {
            world.refsmmat = world.platform;
        }
        let mut computer = match options.computer {
            ComputerChoice::Simplified => {
                let mass = world.state.masses.total();
                let mut cmc = if launching {
                    Cmc::launch(mass)
                } else {
                    Cmc::new(mass)
                };
                cmc.refsmmat = comanche_setup(&world).refsmmat;
                CmComputer::Simplified(Box::new(cmc))
            }
            ComputerChoice::Luminary099 if launching => CmComputer::Comanche(Box::new(
                apollosim_agc::emulator::comanche::Comanche::apollo11_launch(
                    &comanche_launch_setup(&world),
                    imu::gimbal_angles(world.on_platform(&world.state).attitude),
                ),
            )),
            ComputerChoice::Luminary099 => CmComputer::Comanche(Box::new(
                apollosim_agc::emulator::comanche::Comanche::apollo11(&match options.phase {
                    FlightPhase::Entry => comanche_entry_setup(&world),
                    FlightPhase::LunarOrbit => comanche_lunar_setup(&world),
                    _ => comanche_setup(&world),
                }),
            )),
        };
        if launching && let CmComputer::Comanche(_) = computer {
            // The CDUs where the platform really is: P01 aligned it on its own figures.
            computer.place(&world);
        }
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
            last_optics: OpticsControls::default(),
            alignment: Alignment::default(),
            sighting: None,
            hand_release: [0; 2],
            roll_release: 0,
            orbits: Vec::new(),
            insertion: None,
            orbit_checked: false,
        };
        cruise.last_optics = cruise.optics_controls();
        // On the pad Comanche055's P11 computes its own state vector at lift-off; the simplified
        // CMC gets the pad's.
        if !(launching && matches!(cruise.computer, CmComputer::Comanche(_))) {
            cruise.uplink(Duration::ZERO);
        }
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
        let moon = self.is_lunar();
        self.computer.uplink(&self.world, jumped, moon);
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
        self.outcome.map(|o| match o {
            Outcome::Splashdown { .. } | Outcome::Lost => entry_score(o),
            Outcome::LunarOrbit { .. } | Outcome::NoLoi => lunar_score(o),
            Outcome::ParkingOrbit { .. } | Outcome::NotAligned { .. } => {
                launch_score(o, self.insertion, &self.alignment)
            }
            _ => score(o, &self.burns, &self.pads, &self.alignment),
        })
    }

    /// The crew's controls.
    pub fn crew_mut(&mut self) -> &mut Crew {
        &mut self.world.crew
    }

    /// The optics' controls: the mode switch and the hand controller.
    pub fn optics_controls(&self) -> OpticsControls {
        let o = &self.world.optics;
        OpticsControls {
            mode: o.mode,
            fast: o.fast,
            hand: o.hand,
        }
    }

    /// Sets the optics' controls, recorded with the next step.
    pub fn set_optics(&mut self, c: OpticsControls) {
        if self.script.is_some() {
            return;
        }
        let o = &mut self.world.optics;
        (o.mode, o.fast, o.hand) = (c.mode, c.fast, c.hand);
    }

    /// One press of the optics hand controller on `axis` (0 shaft, 1 trunnion) toward
    /// `direction` (−1 or +1): held half a second, recorded.
    pub fn press_hand(&mut self, axis: usize, direction: i8) {
        if self.script.is_some() || axis > 1 {
            return;
        }
        self.world.optics.hand[axis] = direction.signum();
        self.hand_release[axis] = self.ticks + HAND_PRESS;
    }

    /// MARK, or MARK REJECT, recorded.
    pub fn mark(&mut self, reject: bool) {
        if self.script.is_some() {
            return;
        }
        self.press_mark(reject);
    }

    fn press_mark(&mut self, reject: bool) {
        self.recording.acts.push((self.ticks, Act::Mark { reject }));
        self.world.press_mark(reject);
    }

    /// The P52 flown so far.
    pub fn alignment(&self) -> Alignment {
        self.alignment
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
        let separation = self.separation_requested() && input == Input::Pro;
        self.computer.agc_mut().key(input);
        if separation {
            // The crew fires the CM/SM separation (research R6).
            self.world.separate();
        }
    }

    /// Whether P62 asks for CM/SM separation: a flashing V50N25 with 00041 in R1.
    pub fn separation_requested(&self) -> bool {
        let d = self.display();
        self.options.phase == FlightPhase::Entry
            && !self.world.separated()
            && d.flashing
            && d.verb.text() == "50"
            && d.noun.text() == "25"
            && d.r[0]
                .text()
                .chars()
                .filter(char::is_ascii_digit)
                .collect::<String>()
                == "00041"
    }

    /// The RHC rolled `direction` (±1) for [`ROLL_PRESS`] (APS-105): it fires the CM's roll
    /// jets at ATT HOLD (the crew's change is recorded).
    pub fn roll(&mut self, direction: i8) {
        if self.script.is_some() {
            return;
        }
        self.world.crew.rhc.roll = i32::from(direction.signum()) * 42;
        self.roll_release = self.ticks + ROLL_PRESS;
    }

    /// Whether this is the entry (APS-105).
    pub fn is_entry(&self) -> bool {
        self.options.phase == FlightPhase::Entry
    }

    /// Whether this is the launch (APS-121).
    pub fn is_launch(&self) -> bool {
        self.options.phase == FlightPhase::Launch
    }

    /// The launch's insertion, once reached (APS-121).
    pub fn insertion(&self) -> Option<Insertion> {
        self.insertion
    }

    /// Whether this is lunar orbit insertion (APS-122).
    pub fn is_lunar(&self) -> bool {
        self.options.phase == FlightPhase::LunarOrbit
    }

    /// The burns the ground plans in this phase.
    pub fn plans(&self) -> &'static [Plan] {
        if self.is_lunar() {
            &lunar::PLANS
        } else {
            &PLANS
        }
    }

    /// Whether the burn named `name` was flown.
    fn flown(&self, name: &str) -> bool {
        self.burns.iter().any(|b| b.name == name)
    }

    /// The orbit about the Moon after each lunar burn, apolune and perilune, m (APS-122).
    pub fn orbits(&self) -> &[(f64, f64)] {
        &self.orbits
    }

    /// The orbit about the Moon now, apolune and perilune, m.
    pub fn lunar_orbit(&self) -> (f64, f64) {
        let s = &self.world.state;
        lunar::apsides(s.position, s.velocity, self.world.get())
    }

    /// The events the next jump would stop before, with how far before: the S-IVB's ignition
    /// and the two burns' TIGs ([`JUMP_LEAD`]), the P52 and the end (at them).
    fn events_ahead(&self) -> impl Iterator<Item = (Duration, Duration)> {
        [(TLI_IGNITION, JUMP_LEAD)]
            .into_iter()
            .chain(PLANS.iter().map(|p| (p.tig, JUMP_LEAD)))
            .chain([(P52_EVENT, Duration::ZERO), (END, Duration::ZERO)])
            .collect::<Vec<_>>()
            .into_iter()
    }

    /// What the player can see, for the next-action hints (APS-115). Reads only.
    pub fn situation(&self) -> crate::hints::Situation {
        use crate::hints::{Context, Events, PadLoads, Situation};
        let now = self.world.met.elapsed();
        let pad = self
            .current_pad()
            .filter(|p| !self.burns.iter().any(|b| b.name == p.plan.name))
            .map(|p| PadLoads::new(p.plan.name, p.plan.tig, p.dv_ft()));
        Situation {
            context: if self.is_entry() {
                Context::Entry
            } else if self.is_launch() {
                Context::Launch
            } else if self.is_lunar() {
                Context::LunarOrbit
            } else {
                Context::Translunar
            },
            display: *self.display(),
            program: self.program(),
            alarm: None,
            get: now,
            pad,
            jump: self.jump_target().is_some(),
            events: Events {
                tli_over: self.is_entry()
                    || (self.is_launch() && self.insertion.is_some())
                    || now >= super::world::TLI_CUTOFF,
                burning: self.world.burning(),
                p52_due: !self.is_lunar()
                    && now
                        >= if self.is_launch() {
                            launch::P52_NIGHT_PASS
                        } else {
                            P52_EVENT
                        }
                    && self.alignment.residual.is_none(),
                inserted: self.insertion.is_some(),
                orbit_checked: self.orbit_checked,
                separated: self.world.separated(),
                over: self.outcome.is_some(),
                ..Events::default()
            },
        }
    }

    /// Whether P52 runs: shown on PROG, and not ended (Comanche ends it on a flashing V37).
    fn in_p52(&self) -> bool {
        let d = self.display();
        self.program() == 52 && !(d.verb.text() == "37" && d.flashing)
    }

    /// Where a jump would go now, or `None` when it is refused: during a burn, before the
    /// S-IVB's cutoff, within [`JUMP_LEAD`] of a burn, during P52, after the end.
    pub fn jump_target(&self) -> Option<Duration> {
        let now = self.world.met.elapsed();
        if self.is_entry() {
            return self.entry_jump_target(now);
        }
        if self.is_lunar() {
            return self.lunar_jump_target(now);
        }
        if self.is_launch() {
            return self.launch_jump_target(now);
        }
        if self.outcome.is_some() || self.world.burning() || !self.world.docked() || self.in_p52() {
            return None;
        }
        let mut events: Vec<_> = self.events_ahead().filter(|&(t, _)| t > now).collect();
        events.sort();
        let &(next, lead) = events.first()?;
        let target = next - lead;
        (target > now).then_some(target)
    }

    /// The phase's steps for the fast-forward (APS-125, research R2), in no particular order.
    pub fn steps(&self) -> Vec<Step> {
        let plans = |plans: &[Plan]| -> Vec<Step> {
            plans
                .iter()
                .flat_map(|p| {
                    [
                        Step::new(p.read_up, format!("PAD {}", p.name)),
                        Step::new(p.tig, format!("TIG {}", p.name)),
                    ]
                })
                .collect()
        };
        if self.is_entry() {
            vec![
                Step::new(reentry::SEPARATION, "CM/SM separation"),
                Step::new(reentry::ENTRY_INTERFACE, "entry interface"),
            ]
        } else if self.is_launch() {
            launch::STEPS
                .iter()
                .map(|&(at, name)| Step::new(at, name))
                .collect()
        } else if self.is_lunar() {
            let mut steps = plans(&lunar::PLANS);
            steps.extend([
                Step::new(lunar::AOS2, "AOS"),
                Step::new(lunar::END, "end of phase"),
            ]);
            steps
        } else {
            let mut steps = vec![Step::new(TLI_IGNITION, "TLI")];
            steps.extend(plans(&PLANS));
            steps.extend([Step::new(P52_EVENT, "P52"), Step::new(END, "end of phase")]);
            steps
        }
    }

    /// Where a fast-forward would go now (APS-125, research R3), or why it is refused: after the
    /// end, during the boost, a burn or a P52, or with no step more than two minutes ahead.
    pub fn next_step(&self) -> Result<Step, Refusal> {
        if self.outcome.is_some() {
            Err(Refusal::Over)
        } else if self.is_launch() && self.insertion.is_none() {
            Err(Refusal::Boost)
        } else if self.world.burning() {
            Err(Refusal::Burning)
        } else if self.in_p52() {
            Err(Refusal::Alignment)
        } else {
            fast::next_of(self.steps(), self.world.met.elapsed())
        }
    }

    /// What needs the player now, for the fast-forward's early stop (APS-125, research R4).
    pub fn attention(&self) -> Attention {
        let d = self.display();
        Attention {
            flashing: d.flashing,
            prog: d.light(Light::Prog),
            alarms: 0,
            engine: self.world.burning(),
            pads: self.pads.len(),
            over: self.outcome.is_some(),
        }
    }

    /// The entry's jumps (research R11): on the coast only, to two minutes before Apollo 11's
    /// separation, then once separated to two minutes before the entry interface.
    fn entry_jump_target(&self, now: Duration) -> Option<Duration> {
        if self.outcome.is_some() || self.world.reentry.interface.is_some() {
            return None;
        }
        let lead = Duration::from_secs(120);
        let target = if self.world.separated() {
            reentry::ENTRY_INTERFACE - lead
        } else {
            reentry::SEPARATION - lead
        };
        (target > now).then_some(target)
    }

    /// The launch's jumps (research R7): once inserted, to the next of [`launch::JUMPS`]; none
    /// during the boost or a P52, or after the end.
    fn launch_jump_target(&self, now: Duration) -> Option<Duration> {
        if self.outcome.is_some() || self.insertion.is_none() || self.in_p52() {
            return None;
        }
        launch::JUMPS.into_iter().find(|&t| t > now)
    }

    /// Lunar orbit insertion's jumps (research R8): none before LOI-1 is flown; then to the
    /// LOI-2 PAD's read-up and to [`JUMP_LEAD`] before its TIG; once LOI-2 is flown, to the
    /// AOS. None during a burn or after the end.
    fn lunar_jump_target(&self, now: Duration) -> Option<Duration> {
        if self.outcome.is_some() || self.world.burning() || !self.flown(lunar::LOI1.name) {
            return None;
        }
        let target = if self.flown(lunar::LOI2.name) {
            lunar::AOS2
        } else if now < lunar::LOI2.read_up {
            lunar::LOI2.read_up
        } else {
            lunar::LOI2.tig - JUMP_LEAD
        };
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

    fn call(&mut self, bit: u32, callout: Callout) {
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
        if self.roll_release != 0 && self.ticks >= self.roll_release {
            self.roll_release = 0;
            self.world.crew.rhc.roll = 0;
        }
        if self.world.crew != self.last_crew {
            self.recording
                .acts
                .push((self.ticks, Act::Crew(self.world.crew)));
            self.last_crew = self.world.crew;
        }
        for (k, release) in self.hand_release.iter_mut().enumerate() {
            if *release != 0 && self.ticks >= *release {
                *release = 0;
                self.world.optics.hand[k] = 0;
            }
        }
        let optics = self.optics_controls();
        if optics != self.last_optics {
            self.recording.acts.push((self.ticks, Act::Optics(optics)));
            self.last_optics = optics;
        }
        let was_docked = self.world.docked();
        let before = self.world.state;
        let get0 = self.world.get();
        self.world.step(self.computer.agc_mut());
        self.ticks += 1;
        self.recording.steps = self.ticks;
        if !self.is_launch() {
            self.watch_burn(&before, get0);
        }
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
        let every = if self.is_entry() {
            ENTRY_TRACE_EVERY
        } else if self.is_lunar() {
            LUNAR_TRACE_EVERY
        } else {
            TRACE_EVERY
        };
        if get.as_secs_f64() - last >= every.as_secs_f64() {
            self.sample();
        }
        self.watch_p52();
        if self.is_launch() {
            let d = self.display();
            self.orbit_checked |= d.verb.text() == "16" && d.noun.text() == "44";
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
                Act::Optics(c) => {
                    let o = &mut self.world.optics;
                    (o.mode, o.fast, o.hand) = (c.mode, c.fast, c.hand);
                }
                Act::Mark { reject } => self.press_mark(reject),
                Act::Aot(_) => {}
            }
            next += 1;
        }
        self.script = Some((recording, next));
    }

    /// The P52 as the DSKY shows it: the star codes on N71, the star angle difference on N05,
    /// the torquing angles on N93, the misalignment before and after.
    fn watch_p52(&mut self) {
        let d = *self.display();
        let (verb, noun) = (d.verb.text(), d.noun.text());
        // A register is read once its five digits show: the display fills in over a few
        // steps, and the last full reading stands.
        let value = |k: usize| {
            let text = d.r[k].text();
            let digits: String = text.chars().filter(char::is_ascii_digit).collect();
            if digits.len() != 5 {
                return None;
            }
            let v: f64 = digits.parse().ok()?;
            Some(if text.starts_with('-') { -v } else { v })
        };
        let misalignment = || self.world.misalignment().norm().to_degrees();
        let shown = (verb.as_str(), noun.as_str(), d.flashing);
        if shown != ("01", "71", true) {
            self.sighting = None;
        }
        match shown {
            ("01", "70", true) if self.alignment.before.is_none() => {
                self.alignment.before = Some(misalignment());
            }
            ("01", "71", true) => {
                let stars = &mut self.alignment.stars;
                let k = *self
                    .sighting
                    .get_or_insert_with(|| usize::from(stars[0].is_some()));
                if let Some(code) = value(0) {
                    stars[k] = Some(code as u16);
                }
            }
            ("06", "05", true) => {
                if let Some(v) = value(0) {
                    self.alignment.difference = Some(v / 100.0);
                }
            }
            ("06", "93", true) => {
                if let (Some(x), Some(y), Some(z)) = (value(0), value(1), value(2)) {
                    self.alignment.torquing = Some([x / 1000.0, y / 1000.0, z / 1000.0]);
                }
            }
            ("50", "25", true) if self.alignment.torquing.is_some() && value(0) == Some(14.0) => {
                self.alignment.residual = Some(misalignment());
            }
            _ => {}
        }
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
                let plan = self
                    .plans()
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
                if self.is_lunar() {
                    let orbit = self.lunar_orbit();
                    self.orbits.push(orbit);
                } else if name != "TLI" {
                    self.residuals_at = Some(self.world.met);
                }
            }
            (None, false) => {}
        }
    }

    /// Mission Control: CAPCOM's calls and the PADs.
    fn ground(&mut self) {
        if self.is_entry() {
            self.entry_ground();
            return;
        }
        if self.is_lunar() {
            self.lunar_ground();
            return;
        }
        if self.is_launch() {
            self.launch_ground();
            return;
        }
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
            let bit = 8 + k as u32;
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
        if get >= P52_EVENT && self.said & (1 << 16) == 0 && self.world.docked() {
            // The PTC stopped and the spacecraft turned to the P52 attitude (not flown).
            self.world.state.attitude = p52_attitude(self.world.platform);
            self.world.state.rates = Vec3::ZERO;
            self.world.model.csm.jets = apollosim_agc::io::Jets::NONE;
            self.world.commands.jets = apollosim_agc::io::Jets::NONE;
            self.computer.place(&self.world);
            self.call(16, Callout::P52Attitude);
        }
        if get >= P52_UPLINK_CALL && self.said & (1 << 16) != 0 {
            self.call(17, Callout::UplinkAfterP52);
        }
        if let Some(t) = self.residuals_at
            && self.world.met.elapsed() >= t.elapsed() + Duration::from_secs(60)
        {
            self.residuals_at = None;
            let bit = 10 + self.burns.len().min(5) as u32;
            self.call(bit, Callout::CopiedResiduals);
        }
    }

    /// The launch's ground (research R7) [SRC-50]: the calls of [`launch::SCRIPT`] at their cues
    /// with the flight's figures, the insertion recorded, the state vector uplinked at 1:43:57
    /// and Go for TLI at 2:26:38.
    fn launch_ground(&mut self) {
        use crate::capcom::LaunchCall as C;
        let get = self.world.get();
        let Some(saturn) = self.world.saturn.as_deref() else {
            return;
        };
        if self.insertion.is_none()
            && let Some(at) = saturn.insertion()
            && get >= at
        {
            let s = &self.world.state;
            self.insertion = Some(Insertion::of(
                self.world.met.elapsed(),
                s.position,
                s.velocity,
            ));
        }
        let tenths = |m: f64| (m / NM * 10.0).round() as i32;
        let s = self.world.state;
        let (apogee, perigee) = launch::apsides(s.position, s.velocity);
        // The DSKY's N44 counts from the pad's radius, not the equator's.
        let above_pad = earth::RADIUS - saturn::pad(0.0).0.norm();
        let (pad_apogee, pad_perigee) = (apogee + above_pad, perigee + above_pad);
        let mut due = Vec::new();
        for (k, &(cue, call)) in launch::SCRIPT.iter().enumerate() {
            if self.said & (1 << k) != 0 || !launch::due(cue, get, saturn) {
                continue;
            }
            let call = match call {
                C::PredictedCutoff(_) => C::PredictedCutoff(saturn.guidance.cutoff.round() as u16),
                C::Seco { .. } => C::Seco {
                    perigee: tenths(pad_perigee),
                    apogee: tenths(pad_apogee),
                },
                C::CopySeco { .. } => C::CopySeco {
                    perigee: tenths(pad_perigee),
                    apogee: tenths(pad_apogee),
                },
                C::InsertionVelocity(_) => match self.insertion {
                    Some(i) => C::InsertionVelocity((i.velocity / FT).round() as u16),
                    None => continue,
                },
                C::RadarOrbit { .. } => C::RadarOrbit {
                    apogee: tenths(apogee),
                    perigee: tenths(perigee),
                },
                C::AlignmentResults { .. } | C::AnglesLookGood => match self.alignment.torquing {
                    Some(n93) if self.alignment.residual.is_some() => match call {
                        C::AnglesLookGood => call,
                        _ => C::AlignmentResults {
                            torquing: n93.map(|a| (a * 1000.0).round() as i32),
                        },
                    },
                    _ => continue,
                },
                other => other,
            };
            due.push((k as u32, call));
        }
        for (bit, call) in due {
            self.call(bit, Callout::Launch(call));
            if call == C::StateVectorUpdate {
                self.uplink(Duration::ZERO);
                self.reuplink_at = Some(self.world.met.elapsed() + REUPLINK);
            }
        }
        if self.world.met.elapsed() >= launch::P52_NIGHT_PASS && self.said & (1 << 62) == 0 {
            // The spacecraft turned to the P52's attitude for the night pass (not flown).
            self.said |= 1 << 62;
            self.world.state.attitude = p52_attitude_on(self.world.platform, launch::P52_STARS);
            self.world.state.rates = Vec3::ZERO;
            self.world.model.csm.jets = apollosim_agc::io::Jets::NONE;
            self.world.commands.jets = apollosim_agc::io::Jets::NONE;
            self.computer.place(&self.world);
        }
        if self.world.met.elapsed() >= launch::GO_FOR_TLI {
            self.call(63, Callout::GoForTli);
        }
    }

    /// Lunar orbit insertion's ground (research R8) [SRC-47]: the LOI-1 PAD read up before the
    /// start, McCandless's calls at Apollo 11's times, the radio lost behind the Moon, and the
    /// LOI-2 PAD with a fresh state vector once LOI-1 is flown.
    fn lunar_ground(&mut self) {
        let get = self.world.met.elapsed();
        let tenths = |v: f64| (v * 10.0).round() as i32;
        if self.said & 1 == 0 {
            let pad = lunar::solve(&lunar::LOI1, &self.world.state, get);
            let dv = pad.dv_ft();
            self.call(
                0,
                Callout::LunarPad {
                    loi2: false,
                    dv: [tenths(dv[0]), tenths(dv[1]), tenths(dv[2])],
                    dvt: tenths(pad.dvt()),
                },
            );
            self.pads.push(pad);
        }
        if get >= lunar::AROUND_THE_CORNER {
            self.call(1, Callout::AroundTheCorner);
        }
        if get >= lunar::LOS {
            self.signal(2, false);
        }
        if get >= lunar::AOS {
            self.signal(3, true);
        }
        if get >= lunar::DO_YOU_READ {
            self.call(4, Callout::DoYouRead);
        }
        let loi1 = self.flown(lunar::LOI1.name);
        if get >= lunar::BURN_STATUS && loi1 {
            self.call(5, Callout::BurnStatusCopied);
        }
        if get >= lunar::LOI2.read_up && loi1 && self.said & (1 << 6) == 0 {
            // A fresh state vector, then the PAD on it.
            self.uplink(Duration::ZERO);
            let pad = lunar::solve(&lunar::LOI2, &self.world.state, get);
            let dv = pad.dv_ft();
            self.call(
                6,
                Callout::LunarPad {
                    loi2: true,
                    dv: [tenths(dv[0]), tenths(dv[1]), tenths(dv[2])],
                    dvt: tenths(pad.dvt()),
                },
            );
            self.pads.push(pad);
        }
        if get >= lunar::LOS2_CALL && loi1 {
            self.call(7, Callout::LosBeforeLoi2);
        }
        if get >= lunar::LOS2 && loi1 {
            self.signal(8, false);
        }
        if get >= lunar::AOS2 && loi1 {
            self.signal(9, true);
            self.call(10, Callout::DoYouRead);
        }
    }

    /// Houston's radio acquired or lost, logged once under `bit`.
    fn signal(&mut self, bit: u32, acquired: bool) {
        if self.said & (1 << bit) == 0 {
            self.said |= 1 << bit;
            self.events
                .record(self.world.met, EventKind::Signal(acquired));
        }
    }

    /// The entry's calls [SRC-43], at Apollo 11's times on the coast, then on the flight's
    /// own blackout, drogues, mains and splashdown.
    fn entry_ground(&mut self) {
        let get = self.world.met.elapsed();
        let at = |h: u64, m: u64, s: u64| Duration::from_secs((h * 60 + m) * 60 + s);
        let e = self.world.reentry;
        if get >= at(194, 48, 54) {
            self.call(0, Callout::ReadyForSep);
        }
        if get >= at(194, 50, 42) && self.world.separated() {
            self.call(1, Callout::ClearedForLanding);
        }
        if get >= at(195, 3, 1) {
            self.call(2, Callout::OverTheHill);
        }
        if get >= at(195, 3, 6) {
            self.call(3, Callout::SeeYouLater);
        }
        if e.blackout_span.1.is_some() {
            self.call(4, Callout::ThroughAria);
        }
        if e.drogues.is_some_and(|t| get >= t) {
            self.call(5, Callout::Drogues);
        }
        if e.mains.is_some_and(|t| get >= t + Duration::from_secs(120)) {
            let (lat, lon) = reentry::ground(self.world.state.position, self.world.get());
            self.call(
                6,
                Callout::HelloHornet {
                    latitude: (lat * 100.0).round() as i32,
                    longitude: (-lon * 100.0).round() as i32,
                },
            );
        }
        if let Some(splash) = e.splash {
            self.call(7, Callout::Splashdown);
            if get >= splash.at + Duration::from_secs(30) {
                self.call(8, Callout::StableTwo);
            }
        }
    }

    /// The entry's end: 40 s after splashdown; lost without separation at 300,000 ft, at a
    /// load of 15 g, or at the phase's end.
    fn entry_finish(&mut self) {
        let e = self.world.reentry;
        let now = self.world.met.elapsed();
        if let Some(splash) = e.splash {
            if now >= splash.at + Duration::from_secs(40) {
                self.outcome = Some(Outcome::Splashdown {
                    miss_target: reentry::miss(splash.place, reentry::TARGET),
                    miss_apollo: reentry::miss(splash.place, reentry::APOLLO_11_LANDING),
                    peak_g: e.peak_g,
                });
                self.sample();
            }
            return;
        }
        let low = earth::altitude(self.world.state.position) < 300_000.0 * FT;
        if (low && !self.world.separated()) || e.peak_g >= LOST_G || now >= reentry::END {
            self.outcome = Some(Outcome::Lost);
            self.sample();
        }
    }

    /// Lunar orbit insertion's end (research R9): an impact on the Moon; no LOI ten minutes past
    /// LOI-1's TIG without it; else at [`lunar::END`], in orbit or not.
    /// The launch's end at 2:34:00 (research R7): in the parking orbit, the platform aligned
    /// within [`launch::ALIGNED`] of the REFSMMAT or not; an orbit that decays is an impact.
    fn launch_finish(&mut self) {
        if self.insertion.is_some() && self.world.state.position.norm() < earth::ENTRY_INTERFACE {
            self.outcome = Some(Outcome::Impact);
            return;
        }
        if self.world.met.elapsed() < launch::START_OF_PHASE_02 {
            return;
        }
        let s = &self.world.state;
        let (apogee, perigee) = launch::apsides(s.position, s.velocity);
        let misalignment = self.world.misalignment().norm().to_degrees();
        self.outcome = Some(if misalignment <= launch::ALIGNED {
            Outcome::ParkingOrbit { apogee, perigee }
        } else {
            Outcome::NotAligned { misalignment }
        });
        self.sample();
    }

    fn lunar_finish(&mut self) {
        let (_, moon) = self.world.distances();
        let now = self.world.met.elapsed();
        if moon <= 0.0 {
            self.outcome = Some(Outcome::Impact);
        } else if !self.flown(lunar::LOI1.name)
            && !self.world.burning()
            && now >= lunar::LOI1.tig + lunar::NO_LOI_AFTER
        {
            self.outcome = Some(Outcome::NoLoi);
        } else if now >= lunar::END {
            let (apolune, perilune) = self.lunar_orbit();
            self.outcome = Some(if apolune.is_finite() {
                Outcome::LunarOrbit { apolune, perilune }
            } else {
                Outcome::NoLoi
            });
        }
        if self.outcome.is_some() {
            self.sample();
        }
    }

    /// The end: at the time of lunar orbit insertion, or on an impact.
    fn finish(&mut self) {
        if self.is_entry() {
            self.entry_finish();
            return;
        }
        if self.is_lunar() {
            self.lunar_finish();
            return;
        }
        if self.is_launch() {
            self.launch_finish();
            return;
        }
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

/// How long one RHC roll press fires the roll jets, steps (0.5 s).
pub const ROLL_PRESS: u64 = 25;

/// The load that loses the entry, g.
pub const LOST_G: f64 = 15.0;

/// The entry's score, out of 100 (APS-105), a game rule: nothing lost; on the water 40, plus
/// up to 30 for the miss (30 within 2 n.mi. of the target, nothing at 50) and up to 30 for the
/// peak load (30 below 10 g, nothing at [`LOST_G`]).
pub fn entry_score(outcome: Outcome) -> u8 {
    let Outcome::Splashdown {
        miss_target,
        peak_g,
        ..
    } = outcome
    else {
        return 0;
    };
    let near = (1.0 - (miss_target - 2.0).max(0.0) / 48.0).clamp(0.0, 1.0);
    let gentle = (1.0 - (peak_g - 10.0).max(0.0) / (LOST_G - 10.0)).clamp(0.0, 1.0);
    (40.0 + 30.0 * near + 30.0 * gentle).round() as u8
}

/// Lunar orbit insertion's score, out of 100 (APS-122, research R9), a game rule: in lunar
/// orbit 40, plus up to 30 each for the apolune and the perilune (30 within 5 n.mi. of table
/// 7-V's 66.1 × 54.5 n.mi., 3 less per n.mi. beyond); nothing without LOI.
pub fn lunar_score(outcome: Outcome) -> u8 {
    let Outcome::LunarOrbit { apolune, perilune } = outcome else {
        return 0;
    };
    let (apo, peri) = lunar::LOI2.orbit.unwrap_or((66.1, 54.5));
    let points = |miss: f64| (30.0 - 3.0 * (miss - 5.0).max(0.0)).clamp(0.0, 30.0);
    (40.0 + points((apolune / NM - apo).abs()) + points((perilune / NM - peri).abs())).round() as u8
}

/// The launch's score, out of 100 (APS-121, research R7), a game rule: in orbit 40, plus 30
/// for an insertion within the spec's tolerances of Apollo 11's (none when not known), plus 30
/// for a P52 torqued within [`GOOD_ALIGNMENT`] that left the platform aligned at the end.
pub fn launch_score(outcome: Outcome, insertion: Option<Insertion>, alignment: &Alignment) -> u8 {
    let aligned = match outcome {
        Outcome::ParkingOrbit { .. } => true,
        Outcome::NotAligned { .. } => false,
        _ => return 0,
    };
    let inserted = insertion.is_some_and(|i| i.on_target());
    let p52 = aligned
        && alignment.residual.is_some()
        && alignment
            .difference
            .is_some_and(|d| d.abs() <= GOOD_ALIGNMENT);
    40 + if inserted { 30 } else { 0 } + if p52 { 30 } else { 0 }
}

/// The star angle difference a P52 must reach to score, degrees.
pub const GOOD_ALIGNMENT: f64 = 0.05;

/// The cruise's score, out of 100: a game rule. Nothing for an impact; 20 off course; on
/// course 50, plus up to 25 for the pericynthion (25 at Apollo 11's 61.5 n.mi., nothing 13.5
/// n.mi. off, the edge of [`ON_COURSE`]), plus 10 for each burn flown within 2 ft/s of its PAD,
/// plus 5 for a P52 torqued with a star angle difference within [`GOOD_ALIGNMENT`] (APS-112).
pub fn score(outcome: Outcome, burns: &[CruiseBurn], pads: &[Pad], alignment: &Alignment) -> u8 {
    let pericynthion = match outcome {
        Outcome::Impact => return 0,
        Outcome::Splashdown { .. } | Outcome::Lost => return entry_score(outcome),
        Outcome::LunarOrbit { .. } | Outcome::NoLoi => return lunar_score(outcome),
        Outcome::ParkingOrbit { .. } | Outcome::NotAligned { .. } => {
            return launch_score(outcome, None, alignment);
        }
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
    let aligned = alignment.residual.is_some()
        && alignment
            .difference
            .is_some_and(|d| d.abs() <= GOOD_ALIGNMENT);
    (50.0 + 25.0 * closeness + 10.0 * within as f64 + if aligned { 5.0 } else { 0.0 }).round() as u8
}

/// What Comanche055 is loaded with at the start: the state vector, the REFSMMAT, the weights
/// after transposition and docking (63,473.0 and 33,294.5 lb, SRC-08 table B-1) and the
/// ephemerides.
pub fn comanche_setup(world: &World) -> apollosim_agc::emulator::comanche::Setup {
    let p = world.refsmmat;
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
        entry: None,
        launch: None,
        moon: false,
    }
}

/// What Comanche055 is loaded with on the pad (APS-121, research R6): the pad loads; P11
/// computes its own state vector and REFSMMAT at lift-off.
pub fn comanche_launch_setup(world: &World) -> apollosim_agc::emulator::comanche::Setup {
    apollosim_agc::emulator::comanche::Setup {
        launch: Some(launch::comanche_pad()),
        ..comanche_setup(world)
    }
}

/// What Comanche055 is loaded with for lunar orbit insertion (APS-122): the state vector
/// relative to the Moon (CMOONFLG and MOONFLAG set), the LOI REFSMMAT, LOI-1's PAD weight
/// (62,710 lb) and the LM's 33,294.5 lb [SRC-47, SRC-08 table B-1].
pub fn comanche_lunar_setup(world: &World) -> apollosim_agc::emulator::comanche::Setup {
    let s = &world.state;
    let (r, v) = lunar::relative(s.position, s.velocity, world.get());
    apollosim_agc::emulator::comanche::Setup {
        position: [r.x, r.y, r.z],
        velocity: [v.x, v.y, v.z],
        csm_weight: 62_710.0,
        moon: true,
        ..comanche_setup(world)
    }
}

/// What Comanche055 is loaded with for the entry (APS-105, research R10): the CSM alone
/// (26,656.5 lb), the entry REFSMMAT and the pad loads: L/D 0.30 and 0.18 (the lexicon's
/// nominals), the trim α (160.06° from the heat shield's axis, so −19.94°), the 0.05 g
/// altitude and the splash target.
pub fn comanche_entry_setup(world: &World) -> apollosim_agc::emulator::comanche::Setup {
    apollosim_agc::emulator::comanche::Setup {
        csm_weight: 26_656.5,
        lm_weight: 0.0,
        entry: Some(apollosim_agc::emulator::comanche::EntryPad {
            lad: 0.3,
            lod: 0.18,
            alpha: crate::entry::aero::TRIM_ALPHA - 180.0,
            ems_altitude: reentry::EMS_ALTITUDE,
            target: reentry::TARGET,
            azo: reentry::azo(super::padload::ephemeris().tephem),
        }),
        ..comanche_setup(world)
    }
}

#[cfg(test)]
#[path = "flight_tests.rs"]
mod tests;
