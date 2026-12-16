//! The Apollo 11 powered descent (APS-72): the lunar module ten minutes before powered descent
//! initiation, on the orbit through the mission report's PDI point, with LM-5's masses and the
//! simplified computer already in P63.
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
    dsky::{Input, Key},
    io::{Clicks, Crew, ModeControl},
    simplified::{Lgc, StateVector, coast},
    trig::{asin, cos, sin},
};

use crate::{
    capcom::{Capcom, Situation, latest_alarm},
    dps::{self, Dps},
    events::{EventKind, EventLog, Observation},
    math::Vec3,
    moon::LANDING_SITE_RADIUS,
    rcs::Rcs,
    simulation::{DEFAULT_SEED, Lm, Simulation},
    state::{Masses, State},
    terrain::Terrain,
    time::SimClock,
};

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
    /// Apollo 11's load.
    #[default]
    Apollo11,
    /// 300 lb less.
    Tight,
    /// 600 lb less.
    VeryTight,
}

impl FuelMargin {
    /// The descent propellant taken off Apollo 11's load, kg.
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
            FuelMargin::Apollo11 => "Apollo 11",
            FuelMargin::Tight => "tight",
            FuelMargin::VeryTight => "very tight",
        }
    }
}

/// The difficulty options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// The Apollo 11 computer load: the descent workload and the rendezvous radar stealing its
    /// time, so that a monitor verb overloads it (APS-32).
    pub alarms: bool,
    /// The boulder fields around the site and West crater.
    pub boulders: bool,
    /// The descent propellant.
    pub fuel: FuelMargin,
}

impl Default for Options {
    /// Apollo 11 as flown: the boulders and the full load; the alarms off.
    fn default() -> Self {
        Options {
            alarms: false,
            boulders: true,
            fuel: FuelMargin::Apollo11,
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

/// The state at PDI, in the simulation frame: uprange of the site by the arc between the PDI
/// point and the target, the velocity downrange climbing at the flight-path angle.
pub fn pdi_state() -> (Vec3, Vec3) {
    let th = -arc(PDI_POINT, TARGET);
    let r = LANDING_SITE_RADIUS + PDI_ALTITUDE;
    let radial = Vec3::new(cos(th), 0.0, sin(th));
    let horizontal = Vec3::new(-sin(th), 0.0, cos(th));
    let gamma = PDI_FLIGHT_PATH.to_radians();
    let velocity = (horizontal * cos(gamma) + radial * sin(gamma)) * PDI_SPEED;
    (radial * r, velocity)
}

/// The masses at the start: LM-5 loaded [SRC-08 table B-1, 9-XIII to 9-XV], the descent
/// propellant less descent orbit insertion and the `fuel` offload.
pub fn masses(fuel: FuelMargin) -> Masses {
    let loaded = Dps::loaded().descent;
    let rcs = Rcs::loaded();
    let dry = DOCKED_MASS - loaded - ASCENT_LOAD - rcs[0] - rcs[1];
    // Rocket equation: the mass that DOI's velocity change burned from the docked mass.
    let doi = DOCKED_MASS * (1.0 - (-DOI_DELTA_V / dps::EXHAUST_VELOCITY).exp());
    Masses {
        dry,
        descent: loaded - doi - fuel.offload(),
        ascent: ASCENT_LOAD,
        rcs,
    }
}

/// The state at the start of the scenario, [`LEAD`] before PDI: the PDI state coasted backwards.
pub fn initial_state(fuel: FuelMargin) -> State {
    let (position, velocity) = pdi_state();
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
        masses: masses(fuel),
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

/// The flight every second, for the debrief (APS-73).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// Ground elapsed time, s.
    pub get: f64,
    /// Altitude above the landing-site sphere, ft.
    pub altitude: f64,
    /// Altitude rate, ft/s, positive up.
    pub rate: f64,
    /// Descent propellant, percent of Apollo 11's load.
    pub fuel: f64,
}

/// Steps between two [`Sample`]s: one second.
const SAMPLE_EVERY: u64 = 50;

/// One run of the descent: the world, the computer, the event log and CAPCOM; what the crew did
/// and a trace, to replay and debrief it.
#[derive(Clone, Debug)]
pub struct Flight {
    /// The simulated world; its clock reads the ground elapsed time.
    pub sim: Simulation<Lm>,
    /// The simplified Lunar Guidance Computer.
    pub lgc: Lgc,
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
}

impl Flight {
    /// The Apollo 11 descent with `options`, at GET 102:23:05, the computer in P63.
    pub fn apollo11(options: Options) -> Self {
        Self::seeded(options, DEFAULT_SEED)
    }

    /// The same flight again, its recorded keys and controls played back at their steps, the
    /// player's own ignored; after the recording's end it flies on without input.
    pub fn replaying(recording: &Recording) -> Self {
        let mut flight = Self::seeded(recording.options, recording.seed);
        let crew = flight.last_crew;
        flight.script = Some((recording.clone(), 0, crew));
        flight
    }

    /// The descent with `options`, its random numbers drawn from `seed`.
    fn seeded(options: Options, seed: u64) -> Self {
        let start = initial_state(options.fuel);
        let terrain = Terrain::new(seed).boulders(options.boulders);
        let mut sim = Simulation::new(start, Lm::default(), seed)
            .with_terrain(terrain)
            .starting_at(SimClock::at(START));
        // The computer trims the engine (APS-46): the model's stand-in trim is off.
        sim.model_mut()
            .inner_mut()
            .inner_mut()
            .0
            .set_auto_trim(false);
        let mut lgc = if options.alarms {
            Lgc::apollo11_alarms()
        } else {
            Lgc::new()
        };
        lgc.navigation.set_mass(start.masses.total());
        lgc.navigation.load(StateVector {
            position: [start.position.x, start.position.y, start.position.z],
            velocity: [start.velocity.x, start.velocity.y, start.velocity.z],
            epoch: Duration::ZERO,
        });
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
            lgc,
            events: EventLog::new(),
            capcom: Capcom::new(),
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
            flight.lgc.key(key.input());
        }
        flight.observe();
        flight.sample();
        flight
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
        self.lgc.key(input);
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

    /// Advances the world, the computer, the log and CAPCOM by one step. Clicks are taken once.
    pub fn step(&mut self) {
        let n = self.recording.steps;
        if let Some((recording, next, crew)) = &mut self.script {
            let mut keys = vec![];
            while let Some(&(at, act)) = recording.acts.get(*next)
                && at == n
            {
                match act {
                    Act::Key(input) => keys.push(input),
                    Act::Crew(c) => *crew = c,
                }
                *next += 1;
            }
            let crew = *crew;
            for input in keys {
                self.press(input);
            }
            *self.sim.crew_mut() = crew;
        }
        let crew = *self.sim.crew();
        if crew != self.last_crew {
            self.recording.acts.push((n, Act::Crew(crew)));
            self.last_crew = crew;
        }
        self.sim.step(&mut self.lgc);
        self.recording.steps += 1;
        let crew = self.sim.crew_mut();
        crew.rod_clicks = 0;
        crew.rhc_clicks = Clicks::default();
        self.observe();
        if self.rest.is_none() && self.sim.touchdown().landed() {
            self.rest = Some(self.sim.met());
        }
        if self.recording.steps.is_multiple_of(SAMPLE_EVERY) {
            self.sample();
        }
    }

    /// Adds the flight now to the trace.
    fn sample(&mut self) {
        let s = self.sim.state();
        let r = s.position.norm();
        let up = s.position * (1.0 / r);
        self.trace.push(Sample {
            get: self.get().elapsed().as_secs_f64(),
            altitude: (r - LANDING_SITE_RADIUS) / FT,
            rate: s.velocity.dot(up) / FT,
            fuel: s.masses.descent / Dps::loaded().descent * 100.0,
        });
    }

    /// Logs what changed and lets CAPCOM speak.
    fn observe(&mut self) {
        let dps = &self.sim.model().inner().inner().0;
        let observation = Observation::new(
            self.lgc.display(),
            dps.is_on(),
            dps.low_level(),
            self.sim.touchdown().lunar_contact(),
        );
        let met = self.sim.met();
        self.events.observe(met, &observation);
        let situation = Situation {
            observation,
            alarm: latest_alarm(self.lgc.alarms),
            thrust: self.sim.commands().thrust,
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
        let (p, v) = pdi_state();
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
        let start = initial_state(FuelMargin::Apollo11);
        let mut sim = Simulation::new(start, Lm::default(), DEFAULT_SEED);
        let mut idle = Idle(Default::default());
        let steps = LEAD.as_millis() / 20;
        for _ in 0..steps {
            sim.step(&mut idle);
        }
        let (h, speed, gamma, range) = conditions(sim.state());
        let (ph, pspeed, pgamma, prange) = conditions(&State {
            position: pdi_state().0,
            velocity: pdi_state().1,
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
        let m = masses(FuelMargin::Apollo11);
        let doi = DOCKED_MASS - m.total();
        // About 270 lb for DOI's 76.4 ft/s.
        assert!((doi / LB - 270.0).abs() < 15.0, "{}", doi / LB);
        assert!((m.total() + doi - DOCKED_MASS).abs() < 1.0 * LB);
        assert_eq!(m.ascent, ASCENT_LOAD);
        assert_eq!(m.rcs, Rcs::loaded());
        assert!((m.dry / LB - 9_238.5).abs() < 1.0, "{}", m.dry / LB);
        for (fuel, lb) in [(FuelMargin::Tight, 300.0), (FuelMargin::VeryTight, 600.0)] {
            let less = m.descent - masses(fuel).descent;
            assert!((less / LB - lb).abs() < 1e-9);
        }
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
        assert_eq!(names, ["Apollo 11", "tight", "very tight"]);
    }

    #[test]
    fn the_flight_starts_at_102_23_05_in_p63() {
        let flight = Flight::apollo11(Options::default());
        assert_eq!(flight.get().to_string(), "102:23:05");
        assert_eq!(flight.lgc.program, 63);
        assert_eq!(flight.lgc.display().prog.text(), "63");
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
            let d = *flight.lgc.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                flight.key(Key::Pro.input());
            }
            if flight.sim.touchdown().landed() {
                break;
            }
            assert!(
                flight.get().elapsed() < PDI + Duration::from_secs(1_000),
                "no landing: P{}",
                flight.lgc.program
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
                let d = *flight.lgc.display();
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
            let alarm = latest_alarm(flight.lgc.alarms);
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
            let d = *flight.lgc.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                flight.key(Key::Pro.input());
            }
            assert!(
                flight.get().elapsed() < PDI + Duration::from_secs(1_000),
                "P{} {:?}",
                flight.lgc.program,
                flight.lgc.burn.map(|b| (b.redesignation, b.vdgvert))
            );
        }
    }

    #[test]
    fn the_crew_redesignates_then_flies_p66() {
        let mut flight = Flight::apollo11(Options::default());
        // P64, the crew's PRO answered: redesignation permitted.
        until(&mut flight, |f| f.lgc.burn.is_some_and(|b| b.redesignation));
        assert_eq!(flight.lgc.program, 64);
        let site = |f: &Flight| f.lgc.burn.unwrap().landing.site;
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
        until(&mut flight, |f| f.lgc.program == 65);
        flight.crew_mut().mode_control = ModeControl::AttitudeHold;
        flight.rod(-1);
        until(&mut flight, |f| f.lgc.program == 66);
        flight.step();
        let vd = |f: &Flight| f.lgc.burn.unwrap().vdgvert;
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
            let d = *flight.lgc.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                flight.key(Key::Pro.input());
            }
            let burn = flight.lgc.burn;
            if flight.lgc.program == 64 && burn.is_some_and(|b| b.redesignation) && i % 100 == 0 {
                flight.rhc(Clicks {
                    roll: 1,
                    ..Clicks::default()
                });
            }
            if flight.lgc.program == 65 {
                flight.crew_mut().mode_control = ModeControl::AttitudeHold;
                flight.rod(-1);
            }
            if flight.lgc.program == 66 && i % 250 == 0 {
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
        assert_eq!(replay.lgc.display(), flight.lgc.display());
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
}
