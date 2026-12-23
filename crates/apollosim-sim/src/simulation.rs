//! The simulation: the mission elapsed time, the vehicle state, the random generator and the force
//! model, advanced together one fixed step at a time.
//!
//! The mission elapsed time (MET) is the single source of time. [`Simulation::step`] advances it by
//! one [`STEP`], integrates the vehicle over that step and steps the guidance computer by the same
//! step: no subsystem keeps a clock of its own.
//!
//! The simulation also holds the terrain, the landing radar and the IMU: each step they read the new
//! state, and its reading goes to the computer with the rest of the sensor data.
//!
//! It keeps the crew's controls, passed to the computer each step, and watches for touchdown
//! ([`Touchdown`]): from the step a footpad reaches the ground the vehicle rests where it is, and the
//! computer keeps running.

use apollosim_agc::{
    Agc,
    io::{Commands, Crew, Sensors},
};

use crate::{
    aps::Aps,
    attitude::RigidBody,
    dps::Dps,
    dynamics::{Coast, Model, rk4},
    imu::{Imu, Platform},
    math::Vec3,
    moon::Gravity,
    radar::LandingRadar,
    rcs::Rcs,
    rng::Rng,
    rr::RendezvousRadar,
    state::State,
    terrain::Terrain,
    time::{STEP, SimClock},
    touchdown::Touchdown,
};

/// The lunar module in flight: the descent engine, the ascent engine and the jets side by side,
/// around the Moon, their torques turning the vehicle.
pub type Lm = RigidBody<Gravity<(Dps, (Aps, Rcs))>>;

/// The seed of a simulation built with [`Simulation::default`].
pub const DEFAULT_SEED: u64 = 0x0A11_0011;

/// The whole simulated world for one run.
#[derive(Clone, Debug)]
pub struct Simulation<M: Model = Coast> {
    met: SimClock,
    state: State,
    rng: Rng,
    model: M,
    commands: Commands,
    terrain: Terrain,
    radar: LandingRadar,
    imu: Imu,
    sensors: Sensors,
    crew: Crew,
    touchdown: Touchdown,
    abort_fault: bool,
    on_surface: bool,
    staged: bool,
    target: Option<State>,
    rendezvous_radar: RendezvousRadar,
    platform: Option<Platform>,
    /// The AOT's MARK X, MARK Y and MARK REJECT pressed for the next step (APS-124).
    aot_marks: [bool; 3],
}

impl Default for Simulation<Coast> {
    fn default() -> Self {
        Simulation::new(State::default(), Coast, DEFAULT_SEED)
    }
}

impl<M: Model> Simulation<M> {
    /// A simulation at MET zero, starting from `state`, moved by `model`, its random numbers,
    /// terrain and radar noise drawn from `seed`.
    pub fn new(state: State, model: M, seed: u64) -> Self {
        Simulation {
            met: SimClock::default(),
            state,
            rng: Rng::seeded(seed),
            model,
            commands: Commands::default(),
            terrain: Terrain::new(seed),
            radar: LandingRadar::new(seed),
            imu: Imu::default(),
            sensors: Sensors::default(),
            crew: Crew::default(),
            touchdown: Touchdown::default(),
            abort_fault: false,
            on_surface: false,
            staged: false,
            target: None,
            rendezvous_radar: RendezvousRadar::default(),
            platform: None,
            aot_marks: [false; 3],
        }
    }

    /// The AOT's MARK X, MARK Y or MARK REJECT pressed (APS-124): sensed at the next step.
    pub fn press_aot(&mut self, marks: [bool; 3]) {
        for (held, pressed) in self.aot_marks.iter_mut().zip(marks) {
            *held |= pressed;
        }
    }

    /// The simulation with an inertial stable member (APS-124): the CDUs and the PIPAs read
    /// against it, the drift and the computer's gyro torquing turn it.
    pub fn with_platform(mut self, platform: Platform) -> Self {
        self.platform = Some(platform);
        self
    }

    /// The inertial stable member, if there is one (APS-124).
    pub fn platform(&self) -> Option<&Platform> {
        self.platform.as_ref()
    }

    /// The inertial stable member, to change (APS-124: the jumps turn it by the drift).
    pub fn platform_mut(&mut self) -> Option<&mut Platform> {
        self.platform.as_mut()
    }

    /// The simulation with a rendezvous target, the command module, coasting from `state` under
    /// the Moon's gravity (APS-103). The rendezvous radar looks for it.
    pub fn with_target(mut self, state: State) -> Self {
        self.target = Some(state);
        self
    }

    /// The rendezvous target's state, if there is one.
    pub fn target(&self) -> Option<&State> {
        self.target.as_ref()
    }

    /// The rendezvous radar.
    pub fn rendezvous_radar(&self) -> &RendezvousRadar {
        &self.rendezvous_radar
    }

    /// Advances everything by one [`STEP`]: the model and the radar antenna take the computer's
    /// latest commands ([`Model::advance`]), the vehicle is integrated from the current MET (held
    /// once landed), the MET moves on, the touchdown watch looks at the new state (bringing the
    /// vehicle to rest at touchdown), the radar and the IMU read it, then the computer is stepped by
    /// the same step with that sensor data and the crew's controls. Its commands are kept for the
    /// next step.
    pub fn step<A: Agc + ?Sized>(&mut self, agc: &mut A) {
        // The manual throttle sums with the computer's command (APS-123).
        let mut commands = self.commands;
        commands.thrust = commands.thrust.max(self.crew.throttle);
        self.model.advance(STEP, &self.state, &commands);
        self.radar.advance(STEP, self.commands.radar_position2);
        if let Some(target) = self.target {
            self.rendezvous_radar.advance(
                STEP,
                &self.commands.rendezvous_radar,
                &self.state,
                target.position,
            );
            self.target = Some(rk4(&Gravity::new(Coast), self.met.elapsed(), &target, STEP));
        }
        let before = self.state;
        if !self.touchdown.landed() {
            self.state = rk4(&self.model, self.met.elapsed(), &before, STEP);
        }
        if self.on_surface {
            // On its pads (APS-102): the vehicle stays put until the thrust lifts it.
            let up = before.position * (1.0 / before.position.norm());
            if self.state.velocity.dot(up) > 0.0 {
                self.on_surface = false;
            } else {
                self.state = State {
                    masses: self.state.masses,
                    ..before
                };
            }
        }
        self.met.step();
        if self
            .touchdown
            .update(&self.state, &self.terrain, &self.crew)
        {
            self.state.velocity = Vec3::ZERO;
            self.state.rates = Vec3::ZERO;
        }
        self.sensors.crew = self.crew;
        // A failed ABORT switch sends the discrete to the computer, not to the crew's hand.
        self.sensors.crew.abort |= self.abort_fault;
        let [mark, mark_y, reject] = std::mem::take(&mut self.aot_marks);
        if self.platform.is_some() {
            self.sensors.optics.mark = mark;
            self.sensors.optics.mark_y = mark_y;
            self.sensors.optics.reject = reject;
        }
        self.sensors.radar = self.radar.measure(&self.state, &self.terrain);
        if let Some(target) = self.target {
            self.sensors.rendezvous_radar = self
                .rendezvous_radar
                .measure(&self.state, (target.position, target.velocity));
        }
        let gravity = (self.model.gravity(&before), self.model.gravity(&self.state));
        self.sensors.imu = match self.platform.as_mut() {
            None => self.imu.measure(&before, &self.state, gravity, STEP),
            Some(platform) => {
                // APS-124: the drift and the last step's torquing turn the stable member; the
                // states and gravity are read in its axes.
                let gyro = self.commands.gyro;
                platform.turn(
                    platform.drift * STEP.as_secs_f64() + Vec3::new(gyro[0], gyro[1], gyro[2]),
                );
                let get = self.met.elapsed().as_secs_f64();
                if self.commands.coarse != [0.0; 3] {
                    platform.coarse(self.commands.coarse, self.state.attitude, get);
                }
                let inverse = platform.at(get).conjugate();
                let on = |s: &State| State {
                    position: inverse.rotate(s.position),
                    velocity: inverse.rotate(s.velocity),
                    attitude: (inverse * s.attitude).normalized(),
                    ..*s
                };
                self.imu.measure(
                    &on(&before),
                    &on(&self.state),
                    (inverse.rotate(gravity.0), inverse.rotate(gravity.1)),
                    STEP,
                )
            }
        };
        self.commands = agc.step(STEP, &self.sensors);
    }

    /// Whether the ABORT switch sends its discrete by itself (APS-113: Apollo 14's failed switch,
    /// a solder ball shorting its contacts). The computer sees ABORT; the crew did not press it,
    /// so the descent does not end.
    pub fn set_abort_fault(&mut self, on: bool) {
        self.abort_fault = on;
    }

    /// The computer started an abort program: the descent ends as an abort (APS-113).
    pub fn computer_abort(&mut self) {
        self.touchdown.computer_abort(&self.state, &self.terrain);
    }

    /// Whether the ABORT switch fault is on.
    #[must_use]
    pub fn abort_fault(&self) -> bool {
        self.abort_fault
    }

    /// The same simulation with the vehicle standing on the surface (APS-102): held where it is
    /// until a thrust lifts it.
    pub fn on_the_surface(mut self) -> Self {
        self.on_surface = true;
        self.touchdown.set_ascending();
        self
    }

    /// The rendezvous target's own burn (APS-123: Columbia's separation): its velocity changed by
    /// `dv`, m/s.
    pub fn push_target(&mut self, dv: Vec3) {
        if let Some(target) = &mut self.target {
            target.velocity = target.velocity + dv;
        }
    }

    /// A jump over a coast (APS-123): the vehicle at `state`, the target (if any) at `target`, the
    /// clock at `met`, both carried there by the caller.
    pub fn relocate(&mut self, state: State, target: Option<State>, met: SimClock) {
        self.state = state;
        if self.target.is_some() {
            self.target = target;
        }
        self.met = met;
    }

    /// The same simulation with the vehicle in orbit (APS-103): no descent to end, meeting the
    /// ground is a crash.
    pub fn in_orbit(mut self) -> Self {
        self.touchdown.set_ascending();
        self
    }

    /// The rendezvous ended with `outcome` (APS-103).
    pub fn end(&mut self, outcome: crate::touchdown::Outcome) {
        self.touchdown.end(&self.state, &self.terrain, outcome);
    }

    /// Whether the vehicle still stands on the surface.
    #[must_use]
    pub fn on_surface(&self) -> bool {
        self.on_surface
    }

    /// Whether the LM has staged.
    #[must_use]
    pub fn staged(&self) -> bool {
        self.staged
    }

    /// The same simulation on `terrain` (APS-72: the boulder option).
    pub fn with_terrain(mut self, terrain: Terrain) -> Self {
        self.terrain = terrain;
        self
    }

    /// The same simulation with its clock at `met`: a run that starts at a ground elapsed time.
    pub fn starting_at(mut self, met: SimClock) -> Self {
        self.met = met;
        self
    }

    /// The mission elapsed time.
    pub fn met(&self) -> SimClock {
        self.met
    }

    /// The vehicle state.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// The random generator. Draw from it between steps, never inside a model.
    pub fn rng(&mut self) -> &mut Rng {
        &mut self.rng
    }

    /// The force model.
    pub fn model(&self) -> &M {
        &self.model
    }

    /// The force model, to change its inputs between steps.
    pub fn model_mut(&mut self) -> &mut M {
        &mut self.model
    }

    /// The commands the computer returned at the last step.
    pub fn commands(&self) -> &Commands {
        &self.commands
    }

    /// The sensor data the computer received at the last step.
    pub fn sensors(&self) -> &Sensors {
        &self.sensors
    }

    /// The terrain.
    pub fn terrain(&self) -> &Terrain {
        &self.terrain
    }

    /// The landing radar.
    pub fn radar(&self) -> &LandingRadar {
        &self.radar
    }

    /// The inertial measurement unit.
    pub fn imu(&self) -> &Imu {
        &self.imu
    }

    /// The crew's controls, as passed to the computer.
    pub fn crew(&self) -> &Crew {
        &self.crew
    }

    /// The crew's controls, to set between steps.
    pub fn crew_mut(&mut self) -> &mut Crew {
        &mut self.crew
    }

    /// The touchdown watch: LUNAR CONTACT, rest and the outcome.
    pub fn touchdown(&self) -> &Touchdown {
        &self.touchdown
    }

    /// The ascent engine cut off: the flight ends in an orbit or short of one (APS-102).
    pub fn insertion(&mut self, orbit: bool) {
        self.touchdown.insertion(&self.state, &self.terrain, orbit);
    }
}

impl Simulation<Lm> {
    /// Stages the LM (APS-102: ABORT STAGE): the descent stage, `descent_structure` kg and its
    /// propellant, stays behind; the descent engine is safed, the ascent engine armed (ENGINE ARM
    /// at ASC). Once only.
    pub fn stage(&mut self, descent_structure: f64) {
        if self.staged {
            return;
        }
        self.staged = true;
        let masses = &mut self.state.masses;
        masses.dry = (masses.dry - descent_structure).max(0.0);
        masses.descent = 0.0;
        let engines = self.model.inner_mut().inner_mut();
        engines.0.safe();
        engines.1.0.arm();
        self.model.set_staged(true);
    }

    /// Safes the descent engine: ENGINE ARM away from DES, as on the surface before lift-off.
    pub fn safe_descent_engine(&mut self) {
        self.model.inner_mut().inner_mut().0.safe();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dynamics::Derivative,
        math::{Quat, Vec3},
        state::Masses,
    };
    use crate::{moon::LANDING_SITE_RADIUS, radar::Antenna};
    use apollosim_agc::{
        dsky::{Display, Input},
        io::{Engine, Jets, LandingRadar, RadarPosition},
    };
    use std::time::Duration;

    /// A computer that records its steps and radar readings, turns the engine on at the third
    /// step and commands the radar antenna to position 2 if told to.
    #[derive(Default)]
    struct Recorder {
        steps: Vec<Duration>,
        display: Display,
        radar: Vec<LandingRadar>,
        position2: bool,
    }

    impl Agc for Recorder {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &Display {
            &self.display
        }
        fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
            self.steps.push(dt);
            self.radar.push(sensors.radar);
            Commands {
                radar_position2: self.position2,
                engine: if self.steps.len() >= 3 {
                    Engine::On
                } else {
                    Engine::Off
                },
                ..Commands::default()
            }
        }
    }

    /// A computer that fires the same jets every step.
    struct Jetter(Jets, Display);

    impl Agc for Jetter {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &Display {
            &self.1
        }
        fn step(&mut self, _dt: Duration, _sensors: &Sensors) -> Commands {
            Commands {
                jets: self.0,
                ..Commands::default()
            }
        }
    }

    /// A computer asking the rendezvous radar to track (APS-103).
    struct Tracker(Display);

    impl Agc for Tracker {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &Display {
            &self.0
        }
        fn step(&mut self, _dt: Duration, _sensors: &Sensors) -> Commands {
            Commands {
                rendezvous_radar: apollosim_agc::io::RadarDrive {
                    track: true,
                    ..Default::default()
                },
                ..Commands::default()
            }
        }
    }

    #[test]
    fn the_target_coasts_and_the_radar_locks_on_it() {
        // APS-103: Columbia on a circular orbit 60 n.mi. up, 20 km ahead (+Z) of the LM.
        let radius = LANDING_SITE_RADIUS + 111_120.0;
        let speed = (crate::moon::MU / radius).sqrt();
        let lm = State {
            position: Vec3::new(radius, 0.0, -20_000.0),
            velocity: Vec3::new(0.0, 0.0, speed),
            ..State::default()
        };
        let csm = State {
            position: Vec3::new(radius, 0.0, 0.0),
            velocity: Vec3::new(0.0, 0.0, speed),
            ..State::default()
        };
        let mut sim = Simulation::new(lm, Gravity::new(Coast), DEFAULT_SEED).with_target(csm);
        assert_eq!(sim.target(), Some(&csm));
        let mut agc = Tracker(Display::default());
        for _ in 0..500 {
            sim.step(&mut agc);
        }
        let target = *sim.target().unwrap();
        assert!((target.position.norm() - radius).abs() < 1e-3);
        assert!(target.position.z > 9_000.0);
        assert!(sim.rendezvous_radar().locked());
        let reading = sim.sensors().rendezvous_radar;
        assert!(reading.data_good && reading.auto);
        let range = (target.position - sim.state().position).norm();
        assert!((reading.range - range).abs() < 1e-6, "{reading:?}");
        // Without a target the radar reads nothing.
        let mut lone = Simulation::new(lm, Gravity::new(Coast), DEFAULT_SEED);
        lone.step(&mut agc);
        assert!(!lone.sensors().rendezvous_radar.data_good);
        assert!(lone.target().is_none());
    }

    /// An Apollo 11 LM in a 15 km orbit, every tank full, the +P jets (4, 7, 12, 15) firing.
    fn lm_run(steps: u32) -> (Simulation<Lm>, State) {
        let start = State {
            position: Vec3::new(LANDING_SITE_RADIUS + 15_000.0, 0.0, 0.0),
            velocity: Vec3::new(0.0, 0.0, 1_680.0),
            masses: Masses {
                dry: 4_100.0,
                ascent: 2_350.0,
                rcs: Rcs::loaded(),
                ..Dps::loaded()
            },
            ..State::default()
        };
        let mut sim = Simulation::new(start, Lm::default(), DEFAULT_SEED);
        let jets = [4, 7, 12, 15].into_iter().fold(Jets::NONE, Jets::with);
        let mut agc = Jetter(jets, Display::default());
        for _ in 0..steps {
            sim.step(&mut agc);
        }
        (sim, start)
    }

    #[test]
    fn the_lm_rolls_when_the_computer_fires_the_p_jets() {
        // US4 scenario 1.
        let (sim, start) = lm_run(250);
        let end = *sim.state();
        assert!(end.rates.x > 0.0, "{:?}", end.rates);
        assert!(end.masses.rcs[0] < start.masses.rcs[0]);
        assert!(end.masses.rcs[1] < start.masses.rcs[1]);
        let gauges = sim.model().inner().inner().1.1.quantities(&end);
        assert!(gauges[0] < 100.0 && gauges[1] < 100.0, "{gauges:?}");
        assert!(sim.model().inner().inner().1.1.firing().fires(15));
        // APS-108: the outer gimbal follows the roll, and the force-free jets give no pulses.
        let imu = sim.sensors().imu;
        assert_eq!(imu.cdu, crate::imu::gimbal_angles(end.attitude));
        assert!(imu.cdu.outer > 0.0, "{imu:?}");
        assert_eq!((imu.cdu.inner, imu.cdu.middle), (0.0, 0.0));
        assert_eq!(imu.pipa, [0; 3]);
        assert_eq!(
            imu.cdu.outer.to_bits(),
            LM_OUTER_GIMBAL,
            "{:x}",
            imu.cdu.outer.to_bits()
        );
    }

    /// The outer gimbal angle at the end of the LM run (APS-108).
    const LM_OUTER_GIMBAL: u64 = 0x3ff1_728f_31e7_b42e;

    /// A computer holding the descent engine on at 40%.
    struct Burner(Display);

    impl Agc for Burner {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &Display {
            &self.0
        }
        fn step(&mut self, _dt: Duration, _sensors: &Sensors) -> Commands {
            Commands {
                engine: Engine::On,
                thrust: 0.4,
                ..Commands::default()
            }
        }
    }

    /// The simplified computer, its descent engine forced on from step `burn_from` at 40%.
    struct Navigator {
        lgc: apollosim_agc::simplified::Lgc,
        steps: u32,
        burn_from: u32,
    }

    impl Agc for Navigator {
        fn key(&mut self, input: Input) {
            self.lgc.key(input);
        }
        fn display(&self) -> &Display {
            self.lgc.display()
        }
        fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
            let mut commands = self.lgc.step(dt, sensors);
            self.steps += 1;
            if self.steps >= self.burn_from {
                commands.engine = Engine::On;
                commands.thrust = 0.4;
            }
            commands
        }
    }

    /// Flies the computer alongside `sim` for `steps`, the true state loaded at the start;
    /// returns the largest position (m) and velocity (m/s) errors at the cycle boundaries.
    fn navigate<M: Model>(sim: &mut Simulation<M>, steps: u32, burn_from: u32) -> (f64, f64) {
        use apollosim_agc::simplified::{Lgc, StateVector};
        let s = *sim.state();
        let mut agc = Navigator {
            lgc: Lgc::new(),
            steps: 0,
            burn_from,
        };
        agc.lgc.navigation.load(StateVector {
            position: [s.position.x, s.position.y, s.position.z],
            velocity: [s.velocity.x, s.velocity.y, s.velocity.z],
            epoch: Duration::ZERO,
        });
        let (mut dr, mut dv) = (0.0_f64, 0.0_f64);
        for k in 1..=steps {
            sim.step(&mut agc);
            if k % 100 == 0 {
                let sv = agc.lgc.navigation.state_vector().unwrap();
                assert_eq!(sv.epoch, agc.lgc.clock);
                let t = sim.state();
                let p = Vec3::new(sv.position[0], sv.position[1], sv.position[2]);
                let v = Vec3::new(sv.velocity[0], sv.velocity[1], sv.velocity[2]);
                dr = dr.max((p - t.position).norm());
                dv = dv.max((v - t.velocity).norm());
            }
        }
        (dr, dv)
    }

    #[test]
    fn navigation_follows_the_truth_through_a_burn() {
        // APS-109 SC-001: 60 s of coast then 60 s of descent-engine burn.
        let (lm, _) = lm_run(0);
        let mut sim = Simulation::new(*lm.state(), Gravity::new(Dps::default()), DEFAULT_SEED);
        let (dr, dv) = navigate(&mut sim, 6_000, 3_000);
        assert!(sim.model().inner().thrust() > 0.0);
        assert!(dr < 10.0 && dv < 0.1, "{dr} m, {dv} m/s");
        assert_eq!(
            [dr.to_bits(), dv.to_bits()],
            [0x3fdb_241a_198a_7c63, 0x3f7e_1c27_3d25_26f9],
            "{:x?}",
            [dr.to_bits(), dv.to_bits()]
        );
    }

    #[test]
    fn navigation_coasts_ten_minutes() {
        // APS-109 SC-002.
        let (lm, _) = lm_run(0);
        let mut sim = Simulation::new(*lm.state(), Gravity::new(Coast), DEFAULT_SEED);
        let (dr, dv) = navigate(&mut sim, 30_000, u32::MAX);
        assert!(dr < 100.0, "{dr} m, {dv} m/s");
    }

    #[test]
    fn navigation_attitude_matches_the_gimbals() {
        // APS-109 SC-003: the computer's body axes from the CDU angles, over 1,000 attitudes.
        use apollosim_agc::simplified::body_to_stable;
        let mut rng = crate::rng::Rng::seeded(109);
        let mut worst: f64 = 0.0;
        for _ in 0..1_000 {
            let mut q = [0.0; 4].map(|_| rng.next_f64() * 2.0 - 1.0);
            let n = q.iter().map(|c| c * c).sum::<f64>().sqrt();
            q = q.map(|c| c / n);
            let q = Quat::new(q[0], q[1], q[2], q[3]);
            let cdu = crate::imu::gimbal_angles(q);
            if cdu.middle.abs() > 80_f64.to_radians() {
                continue;
            }
            let m = body_to_stable(&cdu);
            for (j, axis) in [
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ]
            .into_iter()
            .enumerate()
            {
                let truth = q.rotate(axis);
                let got = Vec3::new(m[0][j], m[1][j], m[2][j]);
                worst = worst.max((got - truth).norm());
            }
        }
        // Each angle is rounded by up to half a count: the axes are within 1.5 counts.
        assert!(
            worst <= 1.5 * crate::imu::CDU_COUNT,
            "{} counts",
            worst / crate::imu::CDU_COUNT
        );
    }

    /// The simplified computer flying the LM with the mode control switch at `mode`, the descent
    /// engine forced to 40% when `burn`.
    struct Pilot {
        lgc: apollosim_agc::simplified::Lgc,
        mode: apollosim_agc::io::ModeControl,
        burn: bool,
        jets: u32,
        /// Hand-controller clicks for the next step only.
        clicks: apollosim_agc::io::Clicks,
        /// Rate-of-descent clicks for the next step only.
        rod: i32,
        /// The hand-controller deflection, held.
        rhc: apollosim_agc::io::Deflection,
    }

    impl Agc for Pilot {
        fn key(&mut self, input: Input) {
            self.lgc.key(input);
        }
        fn display(&self) -> &Display {
            self.lgc.display()
        }
        fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
            let mut s = *sensors;
            s.crew.mode_control = self.mode;
            s.crew.rhc_clicks = std::mem::take(&mut self.clicks);
            s.crew.rod_clicks = std::mem::take(&mut self.rod);
            s.crew.rhc = self.rhc;
            let mut c = self.lgc.step(dt, &s);
            if self.burn {
                c.engine = Engine::On;
                c.thrust = 0.4;
            }
            self.jets += c.jets.count();
            c
        }
    }

    /// The LM of `lm_run` turning at `rates`, its computer knowing its mass and state vector.
    fn autopilot(rates: Vec3, mode: apollosim_agc::io::ModeControl) -> (Simulation<Lm>, Pilot) {
        use apollosim_agc::simplified::{Lgc, StateVector};
        let (lm, _) = lm_run(0);
        let start = State {
            rates,
            ..*lm.state()
        };
        let sim = Simulation::new(start, Lm::default(), DEFAULT_SEED);
        let mut lgc = Lgc::new();
        lgc.navigation.set_mass(start.masses.total());
        lgc.navigation.load(StateVector {
            position: [start.position.x, start.position.y, start.position.z],
            velocity: [start.velocity.x, start.velocity.y, start.velocity.z],
            epoch: Duration::ZERO,
        });
        let pilot = Pilot {
            lgc,
            mode,
            burn: false,
            jets: 0,
            clicks: apollosim_agc::io::Clicks::default(),
            rod: 0,
            rhc: apollosim_agc::io::Deflection::default(),
        };
        (sim, pilot)
    }

    /// The small rotation, body axes, from `from` to `to`.
    fn rotation_between(from: Quat, to: Quat) -> Vec3 {
        let d = from.conjugate() * to;
        let s = if d.w < 0.0 { -2.0 } else { 2.0 };
        Vec3::new(d.x * s, d.y * s, d.z * s)
    }

    #[test]
    fn autopilot_holds_a_tumbling_lm() {
        // APS-110 SC-001: from 1°/s on each axis, 20 s of ATT HOLD.
        use apollosim_agc::io::ModeControl;
        let one = 1_f64.to_radians();
        let (mut sim, mut pilot) = autopilot(Vec3::new(one, one, one), ModeControl::AttitudeHold);
        let held = sim.state().attitude;
        for _ in 0..1_000 {
            sim.step(&mut pilot);
        }
        let s = sim.state();
        let limit = pilot.lgc.dap.deadband() + 0.2_f64.to_radians();
        let e = rotation_between(held, s.attitude);
        for (rate, error) in [(s.rates.x, e.x), (s.rates.y, e.y), (s.rates.z, e.z)] {
            assert!(rate.abs().to_degrees() < 0.2, "{:?}", s.rates * 57.3);
            assert!(error.abs() < limit, "{:?}", e * 57.3);
        }
        assert!(pilot.jets > 0);
    }

    #[test]
    fn autopilot_turns_the_thrust_axis() {
        // APS-110 SC-002: 30° at 2°/s within 25 s, never faster than 2.5°/s.
        use apollosim_agc::io::ModeControl;
        let (mut sim, mut pilot) = autopilot(Vec3::ZERO, ModeControl::Auto);
        let thirty = 30_f64.to_radians();
        let goal = Vec3::new(thirty.cos(), 0.0, thirty.sin());
        pilot.lgc.dap.point([goal.x, goal.y, goal.z]);
        let mut peak: f64 = 0.0;
        for _ in 0..1_250 {
            sim.step(&mut pilot);
            peak = peak.max(sim.state().rates.norm());
        }
        let x = sim.state().attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
        let off = x.dot(goal).min(1.0).acos().to_degrees();
        let limit = pilot.lgc.dap.deadband().to_degrees() + 0.2;
        assert!(off < limit, "{off}°");
        assert!(peak.to_degrees() <= 2.5, "{}°/s", peak.to_degrees());
        assert!(sim.state().rates.norm().to_degrees() < 0.2);
        // The attitude and the RCS propellant left, bit for bit.
        let b = bits(sim.state());
        let pinned = [b[6], b[7], b[8], b[9], b[16], b[17]];
        assert_eq!(
            pinned,
            [
                0x3fee_e4bd_45c1_8a92,
                0x3ef9_61ef_ba01_03d7,
                0xbfd0_af29_3e57_c9e4,
                0xbf24_602c_2feb_d16c,
                0x4061_ec6d_843a_4525,
                0x4061_ec6d_843a_4525,
            ],
            "{pinned:x?}"
        );
    }

    #[test]
    fn autopilot_trims_the_descent_engine() {
        // APS-110 SC-003: 60 s at 40% with the stand-in trim off.
        use apollosim_agc::io::ModeControl;
        let (mut sim, mut pilot) = autopilot(Vec3::ZERO, ModeControl::AttitudeHold);
        sim.model_mut()
            .inner_mut()
            .inner_mut()
            .0
            .set_auto_trim(false);
        pilot.burn = true;
        let angle = |sim: &Simulation<Lm>| {
            let dps = &sim.model().inner().inner().0;
            let f = dps.thrust_vector();
            let c = dps.centre_of_gravity(sim.state());
            (f.dot(c) / (f.norm() * c.norm()))
                .min(1.0)
                .acos()
                .to_degrees()
        };
        // The engine starts centred, along +X.
        let c = sim.model().inner().inner().0.centre_of_gravity(sim.state());
        let start = (c.x / c.norm()).min(1.0).acos().to_degrees();
        for _ in 0..3_000 {
            sim.step(&mut pilot);
        }
        let end = angle(&sim);
        assert!(start > 0.3, "{start}°");
        assert!(end < 0.3, "{start}° → {end}°");
    }

    /// Presses `keys` on `lgc`: V N E P digits, as on the DSKY.
    fn press(lgc: &mut apollosim_agc::simplified::Lgc, keys: &str) {
        use apollosim_agc::dsky::Key;
        for c in keys.chars() {
            let key = match c {
                'V' => Key::Verb,
                'N' => Key::Noun,
                'E' => Key::Entr,
                'P' => Key::Pro,
                ' ' => continue,
                d => Key::Digit(d.to_digit(10).unwrap() as u8),
            };
            lgc.key(key.input());
        }
    }

    /// The Apollo 11 LM of `lm_run` on a 15 × 110 km orbit, 600 s of coasting before its perilune
    /// 480 km before the landing site, with its computer knowing its mass and state vector and
    /// the autopilot in AUTO, the stand-in trim off.
    fn pre_pdi() -> (Simulation<Lm>, Pilot) {
        use apollosim_agc::simplified::{Lgc, MU_MOON, StateVector, coast};
        use apollosim_agc::trig::{cos, sin};
        let rp = LANDING_SITE_RADIUS + 15_000.0;
        let a = rp + 47_500.0;
        let vp = (MU_MOON * (2.0 / rp - 1.0 / a)).sqrt();
        let th = -480_000.0 / LANDING_SITE_RADIUS;
        // Coast backwards: reverse the velocity, coast, reverse again.
        let back = coast(
            StateVector {
                position: [rp * cos(th), 0.0, rp * sin(th)],
                velocity: [vp * sin(th), 0.0, -vp * cos(th)],
                epoch: Duration::ZERO,
            },
            Duration::from_secs(600),
        );
        let (lm, _) = lm_run(0);
        let start = State {
            position: Vec3::new(back.position[0], back.position[1], back.position[2]),
            velocity: -Vec3::new(back.velocity[0], back.velocity[1], back.velocity[2]),
            ..*lm.state()
        };
        let mut sim = Simulation::new(start, Lm::default(), DEFAULT_SEED);
        sim.model_mut()
            .inner_mut()
            .inner_mut()
            .0
            .set_auto_trim(false);
        let mut lgc = Lgc::new();
        lgc.navigation.set_mass(start.masses.total());
        lgc.navigation.load(StateVector {
            position: [start.position.x, start.position.y, start.position.z],
            velocity: [start.velocity.x, start.velocity.y, start.velocity.z],
            epoch: Duration::ZERO,
        });
        let pilot = Pilot {
            lgc,
            mode: apollosim_agc::io::ModeControl::Auto,
            burn: false,
            jets: 0,
            clicks: apollosim_agc::io::Clicks::default(),
            rod: 0,
            rhc: apollosim_agc::io::Deflection::default(),
        };
        (sim, pilot)
    }

    #[test]
    fn p63_flies_the_braking_phase_to_high_gate() {
        // APS-34 SC-001 to SC-004, SC-006: only PRO at V99.
        let (mut sim, mut pilot) = pre_pdi();
        press(&mut pilot.lgc, "V37E63E");
        assert_eq!(pilot.lgc.program, 63);
        let tig = pilot.lgc.burn.unwrap().ignition.tig;
        let mut down = None;
        let mut zoomed = false;
        loop {
            sim.step(&mut pilot);
            let lgc = &pilot.lgc;
            if lgc.display().verb.text() == "99" && lgc.display().flashing {
                press(&mut pilot.lgc, "P");
            }
            let t = pilot.lgc.clock;
            let thrust = sim.commands().thrust;
            // SC-004: never between the throttleable limit and the FTP.
            assert!(!(thrust > 0.65 && thrust < 1.0), "{thrust} at {t:?}");
            if thrust == 1.0 {
                zoomed = true;
            }
            if zoomed && down.is_none() && thrust < 0.65 {
                down = Some(t - tig);
            }
            if pilot.lgc.program == 64 || t > tig + Duration::from_secs(700) {
                break;
            }
        }
        let lit = pilot.lgc.burn.unwrap().lit.unwrap();
        // SC-001: ignition at the computed TIG.
        assert!(lit >= tig && lit - tig <= STEP, "{tig:?} {lit:?}");
        // SC-002: throttle-down between 360 and 410 s (Apollo 11: 386 s).
        let down = down.expect("no throttle-down").as_secs_f64();
        assert!((360.0..410.0).contains(&down), "{down}");
        // SC-003: P64 between 480 and 560 s, 2.0–2.7 km high, slower than 200 m/s, 7–9.5 km from
        // the site.
        assert_eq!(pilot.lgc.program, 64);
        let s = *sim.state();
        let hg = (pilot.lgc.clock - tig).as_secs_f64();
        let site = Vec3::new(LANDING_SITE_RADIUS, 0.0, 0.0);
        let altitude = s.position.norm() - LANDING_SITE_RADIUS;
        let range = (s.position - site).norm();
        let speed = s.velocity.norm();
        assert!((480.0..560.0).contains(&hg), "{hg}");
        assert!((2_000.0..2_700.0).contains(&altitude), "{altitude}");
        assert!(speed < 200.0, "{speed}");
        assert!((7_000.0..9_500.0).contains(&range), "{range}");
        // SC-006: pinned.
        assert_eq!(
            [s.position.x, s.position.z, s.velocity.x, s.velocity.z].map(f64::to_bits),
            P63_HIGH_GATE,
            "{:x?}",
            [s.position.x, s.position.z, s.velocity.x, s.velocity.z].map(f64::to_bits)
        );
    }

    #[test]
    fn the_landing_radar_corrects_the_altitude_after_v57() {
        // APS-34 SC-005: the state vector loaded 100 m too high; with V57 the error falls below
        // 30 m within 60 s of good radar range data.
        use apollosim_agc::simplified::StateVector;
        let (mut sim, mut pilot) = pre_pdi();
        let s = pilot.lgc.navigation.state_vector().unwrap();
        let r = s.position[0].hypot(s.position[2]);
        pilot.lgc.navigation.load(StateVector {
            position: s.position.map(|c| c * (r + 100.0) / r),
            ..s
        });
        press(&mut pilot.lgc, "V57E V37E63E");
        assert!(pilot.lgc.lr_updates);
        // The radial error, compared when the navigation epoch is the clock (just after a cycle).
        let error = |sim: &Simulation<Lm>, pilot: &Pilot| {
            let s = pilot.lgc.navigation.state_vector().unwrap();
            (s.epoch == pilot.lgc.clock).then(|| {
                let nav = s.position;
                (nav[0] * nav[0] + nav[1] * nav[1] + nav[2] * nav[2]).sqrt()
                    - sim.state().position.norm()
            })
        };
        let mut good_since = None;
        loop {
            sim.step(&mut pilot);
            if pilot.lgc.display().verb.text() == "99" && pilot.lgc.display().flashing {
                press(&mut pilot.lgc, "P");
            }
            let t = pilot.lgc.clock;
            let e = error(&sim, &pilot);
            if good_since.is_none()
                && sim.sensors().radar.range_good
                && let Some(e) = e
            {
                good_since = Some(t);
                assert!(e > 90.0, "{e}");
            }
            if let (Some(g), Some(e)) = (good_since, e)
                && t >= g + Duration::from_secs(60)
            {
                assert!(e.abs() < 30.0, "{e}");
                break;
            }
            assert!(t < Duration::from_secs(1_300), "no radar data");
        }
    }

    #[test]
    fn p64_redesignates_and_p65_nulls_the_velocity() {
        // APS-35 SC-001 to SC-005: PRO at V99 and at the flashing V06N64, five clicks right 60 s
        // into P64, five more after TREDES is zero.
        use apollosim_agc::io::{Clicks, RadarPosition};
        let (mut sim, mut pilot) = pre_pdi();
        press(&mut pilot.lgc, "V57E V37E63E");
        let (mut commanded, mut reached) = (None, None);
        let mut p64: Option<Duration> = None;
        let mut p65: Option<Duration> = None;
        let mut redesignated: Option<Duration> = None;
        let mut lpd_time = 99.0;
        let mut late_clicks = false;
        loop {
            let site = pilot.lgc.burn.unwrap().landing.site;
            sim.step(&mut pilot);
            let t = pilot.lgc.clock;
            let lgc = &pilot.lgc;
            let d = *lgc.display();
            let burn = lgc.burn.unwrap();
            let g = lgc.guidance;
            // SC-001: position 2 commanded in the braking phase, reached within 22 s.
            if commanded.is_none() && sim.commands().radar_position2 {
                assert_eq!(lgc.program, 63);
                commanded = Some(t);
            }
            if reached.is_none() && sim.sensors().radar.position == RadarPosition::Two {
                reached = Some(t);
            }
            if p64.is_none() && lgc.program == 64 {
                // SC-002: TTF moved by DELTTFAP; V06N64 flashing until PRO.
                p64 = Some(t);
                assert!((-174.0..-170.0).contains(&g.time_to_go), "{}", g.time_to_go);
                assert_eq!((d.verb.text(), d.noun.text()), ("06".into(), "64".into()));
                assert!(d.flashing && g.lpd_time == 99.0);
            }
            if d.flashing {
                press(&mut pilot.lgc, "P");
            }
            let lgc = &pilot.lgc;
            if let Some(start) = p64
                && lgc.program == 64
            {
                // SC-002: TREDES counts down to 0; the LPD angle is readable and the site lies
                // in the LPD plane (body X–Z).
                // TTF is solved anew each pass: TREDES may gain a second.
                assert!(g.lpd_time <= lpd_time + 1.0, "{} {lpd_time}", g.lpd_time);
                lpd_time = g.lpd_time;
                let settled = t > start + Duration::from_secs(12)
                    && redesignated.is_none_or(|r| t > r + Duration::from_secs(12));
                if g.lpd_time > 0.0 && settled {
                    assert!((25.0..=65.0).contains(&g.lpd_angle), "{}", g.lpd_angle);
                    let s = *sim.state();
                    let los = Vec3::new(site[0], site[1], site[2]) - s.position;
                    let ynb = s.attitude.rotate(Vec3::new(0.0, 1.0, 0.0));
                    let off = (los.dot(ynb) / los.norm()).asin().to_degrees();
                    assert!(off.abs() < 2.0, "{off} at {t:?}");
                }
                // SC-003: five clicks right 60 s in; the site turns 10° as seen from the LM.
                if t >= start + Duration::from_secs(60) && redesignated.is_none() {
                    if burn.landing.site != site {
                        let r = lgc.navigation.state_vector().unwrap().position;
                        let before = Vec3::new(site[0] - r[0], site[1] - r[1], site[2] - r[2]);
                        let s2 = burn.landing.site;
                        let after = Vec3::new(s2[0] - r[0], s2[1] - r[1], s2[2] - r[2]);
                        let turn = before.cross(after).norm().atan2(before.dot(after));
                        assert!(
                            (turn.to_degrees() - 10.0).abs() < 0.2,
                            "{}",
                            turn.to_degrees()
                        );
                        assert!(s2[1] > site[1]);
                        redesignated = Some(t);
                    } else if pilot.clicks == Clicks::default() && !late_clicks {
                        pilot.clicks = Clicks {
                            roll: 5,
                            ..Clicks::default()
                        };
                        late_clicks = true;
                    }
                }
                // Once TREDES is zero, clicks move nothing.
                if g.lpd_time == 0.0 {
                    assert_eq!(burn.landing.site, site);
                    pilot.clicks = Clicks {
                        roll: 5,
                        pitch: -3,
                        ..Clicks::default()
                    };
                }
            }
            if p65.is_none() && pilot.lgc.program == 65 {
                p65 = Some(t);
                // SC-004: low gate.
                let (Some(p64), Some(_)) = (p64, redesignated) else {
                    panic!("no P64 or no redesignation");
                };
                let s = *sim.state();
                let site = pilot.lgc.burn.unwrap().landing.site;
                let up = s.position * (1.0 / s.position.norm());
                let altitude = s.position.norm() - LANDING_SITE_RADIUS;
                let ground = (s.velocity - up * s.velocity.dot(up)).norm();
                let range = (s.position - Vec3::new(site[0], site[1], site[2])).norm();
                let after = (t - p64).as_secs_f64();
                assert!((140.0..190.0).contains(&after), "{after}");
                assert!((20.0..120.0).contains(&altitude), "{altitude}");
                assert!(ground < 10.0 && range < 300.0, "{ground} {range}");
                let d = *pilot.lgc.display();
                assert_eq!((d.verb.text(), d.noun.text()), ("06".into(), "60".into()));
                assert_eq!(
                    [s.position.x, s.position.y, s.position.z, s.velocity.x].map(f64::to_bits),
                    P65_LOW_GATE,
                    "{:x?}",
                    [s.position.x, s.position.y, s.position.z, s.velocity.x].map(f64::to_bits)
                );
            }
            if let Some(low) = p65
                && t >= low + Duration::from_secs(20)
            {
                // SC-004: 20 s into P65, 3 ft/s down.
                let s = *sim.state();
                let up = s.position * (1.0 / s.position.norm());
                let error = (s.velocity + up * 0.9144).norm();
                assert!(error < 0.5, "{error}");
                break;
            }
            assert!(t < Duration::from_secs(1_400), "no P65");
        }
        let (Some(c), Some(r)) = (commanded, reached) else {
            panic!("antenna never commanded or never in position 2");
        };
        assert!(r > c && r - c <= Duration::from_secs(22), "{c:?} {r:?}");
        assert_eq!(lpd_time, 0.0);
    }

    #[test]
    fn p66_lands_on_the_rod_switch_and_p68_confirms() {
        // APS-36 SC-001 to SC-005: a ROD click in AUTO is dropped; ATT HOLD alone keeps P65; ATT
        // HOLD and a DESCENT− click give P66; five DESCENT+ clicks; a pitch pulse there and back;
        // three DESCENT− clicks down to the surface; V37E68E.
        use apollosim_agc::io::ModeControl;
        const FT: f64 = 0.3048;
        let (mut sim, mut pilot) = pre_pdi();
        press(&mut pilot.lgc, "V57E V37E63E");
        let at = |t: Duration, from: Duration, s: f64| t == from + Duration::from_secs_f64(s);
        let tilt = |sim: &Simulation<Lm>| {
            let s = sim.state();
            let up = s.position * (1.0 / s.position.norm());
            let x = s.attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
            x.dot(up).clamp(-1.0, 1.0).acos().to_degrees()
        };
        let hdot = |sim: &Simulation<Lm>| {
            let s = sim.state();
            s.velocity.dot(s.position * (1.0 / s.position.norm()))
        };
        let mut p65 = None;
        let mut p66: Option<Duration> = None;
        let mut before = 0.0;
        let mut upright = 0.0;
        let mut checks = 0;
        loop {
            sim.step(&mut pilot);
            let d = *pilot.lgc.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                press(&mut pilot.lgc, "P");
            }
            let t = pilot.lgc.clock;
            let program = pilot.lgc.program;
            if p65.is_none() && program == 65 {
                p65 = Some(t);
                // A click in AUTO: dropped at the next pass.
                pilot.rod = -1;
            }
            let Some(low) = p65 else {
                assert!(t < Duration::from_secs(1_400), "no P65");
                continue;
            };
            if at(t, low, 3.0) {
                pilot.mode = ModeControl::AttitudeHold;
            }
            if p66.is_none() {
                // SC-005: neither the click in AUTO nor ATT HOLD alone selects P66.
                if t < low + Duration::from_secs(7) {
                    assert_eq!(program, 65, "{t:?}");
                }
                if at(t, low, 7.0) {
                    pilot.rod = -1;
                    before = hdot(&sim);
                }
                if program == 66 {
                    // SC-001: within one pass, the entry rate minus 1 ft/s.
                    assert!(t <= low + Duration::from_secs(9), "{t:?}");
                    let vd = pilot.lgc.burn.unwrap().vdgvert;
                    assert!((vd - (before - FT)).abs() < 0.1, "{vd} {before}");
                    p66 = Some(t);
                }
                continue;
            }
            let entry = p66.unwrap();
            let burn = pilot.lgc.burn;
            let vd = burn.map_or(0.0, |b| b.vdgvert);
            // SC-002: 10 s after each change the altitude rate follows the command.
            for k in [10.0, 30.0, 70.0] {
                if at(t, entry, k) {
                    assert!((hdot(&sim) - vd).abs() < 0.3, "{} {vd} at {k}", hdot(&sim));
                    checks += 1;
                }
            }
            if at(t, entry, 20.0) {
                before = vd;
                pilot.rod = 5;
            }
            if at(t, entry, 22.0) {
                assert_eq!(vd - before, 5.0 * FT);
            }
            // SC-003: a full pitch pulse for 1 s turns the LM 20°, held; then back.
            if at(t, entry, 35.0) {
                upright = tilt(&sim);
                pilot.rhc.pitch = 42;
            }
            if at(t, entry, 36.0) || at(t, entry, 51.0) {
                pilot.rhc.pitch = 0;
            }
            if at(t, entry, 45.0) {
                let turned = tilt(&sim) - upright;
                assert!((turned - 20.0).abs() < 2.0, "{turned}");
                before = tilt(&sim);
            }
            if at(t, entry, 50.0) {
                assert!((tilt(&sim) - before).abs() < 1.0, "{} {before}", tilt(&sim));
                pilot.rhc.pitch = -42;
            }
            if at(t, entry, 60.0) {
                pilot.rod = -3;
            }
            if let Some(landed) = sim
                .touchdown()
                .assessment()
                .filter(|_| sim.touchdown().landed())
            {
                // SC-004: down slower than 1 m/s, on the command (APS-45: the run ends at
                // touchdown, the first footpad on the ground).
                let rate = -landed.vertical;
                assert!(rate < 0.0 && rate > -1.0, "{rate}");
                assert!((rate - vd).abs() < 0.3, "{rate} {vd}");
                assert_eq!(checks, 3);
                break;
            }
            assert!(t < entry + Duration::from_secs(200), "no touchdown");
        }
        // SC-004: P68 confirms the landing.
        press(&mut pilot.lgc, "V37E68E");
        sim.step(&mut pilot);
        let lgc = &pilot.lgc;
        let d = *lgc.display();
        assert_eq!(lgc.program, 68);
        assert!(lgc.burn.is_none() && d.flashing);
        assert_eq!(sim.commands().engine, apollosim_agc::io::Engine::Off);
        assert_eq!((d.verb.text(), d.noun.text()), ("06".into(), "43".into()));
        let g = lgc.guidance;
        assert!((g.latitude - 0.71).abs() < 0.05, "{}", g.latitude);
        assert!((g.longitude - 23.71).abs() < 0.05, "{}", g.longitude);
        assert!(g.altitude.abs() < 0.1 * 1852.0, "{}", g.altitude);
        press(&mut pilot.lgc, "P");
        assert!(!pilot.lgc.display().flashing);
        let s = *sim.state();
        assert_eq!(
            [s.position.x, s.position.y, s.position.z, s.velocity.x].map(f64::to_bits),
            P68_LANDED,
            "{:x?}",
            [s.position.x, s.position.y, s.position.z, s.velocity.x].map(f64::to_bits)
        );
    }

    /// The state at P68 of the P66 run: at rest since touchdown (APS-45), hence the zero velocity;
    /// the radar flying over West crater (APS-52) moved it.
    const P68_LANDED: [u64; 4] = [
        0x413a_7974_0649_ccb7,
        0x4061_4b02_da91_3962,
        0xc086_4d46_ea00_d696,
        0,
    ];

    #[test]
    fn a_failed_abort_switch_reaches_the_computer_but_does_not_end_the_flight() {
        // APS-113 FR-004: Apollo 14's ABORT discrete, sent with nobody pressing the button.
        let (mut sim, mut pilot) = pre_pdi();
        assert!(!sim.abort_fault());
        sim.set_abort_fault(true);
        sim.step(&mut pilot);
        assert!(sim.abort_fault());
        assert!(sim.sensors().crew.abort && !sim.crew().abort);
        assert!(sim.touchdown().assessment().is_none());
    }

    #[test]
    fn the_crew_aborts_through_the_simulation() {
        // APS-45 FR-007, FR-012: the crew's controls reach the computer and end the descent.
        use crate::touchdown::Outcome;
        let (mut sim, mut pilot) = pre_pdi();
        sim.step(&mut pilot);
        assert!(sim.touchdown().assessment().is_none());
        sim.crew_mut().abort_stage = true;
        sim.step(&mut pilot);
        assert!(sim.crew().abort_stage && sim.sensors().crew.abort_stage);
        let a = sim.touchdown().assessment().unwrap();
        assert_eq!(a.outcome, Outcome::Abort);
        assert!(!sim.touchdown().landed() && !sim.touchdown().lunar_contact());
    }

    #[test]
    fn a_levelled_p66_landing_is_nominal() {
        // APS-45 SC-001: from P65, ATT HOLD and a DESCENT− click; then the pilot levels the LM,
        // nulls the drift with the hand controller and holds −2 ft/s with the ROD switch.
        use crate::touchdown::{Outcome, PROBE_LENGTH};
        use apollosim_agc::io::ModeControl;
        const FT: f64 = 0.3048;
        let (mut sim, mut pilot) = pre_pdi();
        press(&mut pilot.lgc, "V57E V37E63E");
        let mut p65 = None;
        let mut lit = None;
        let mut last_click = Duration::ZERO;
        while !sim.touchdown().landed() {
            sim.step(&mut pilot);
            let d = *pilot.lgc.display();
            if d.flashing && (d.verb.text() == "99" || d.noun.text() == "64") {
                press(&mut pilot.lgc, "P");
            }
            let t = pilot.lgc.clock;
            assert!(t < Duration::from_secs(1_600), "no touchdown");
            if p65.is_none() && pilot.lgc.program == 65 {
                p65 = Some(t);
                pilot.mode = ModeControl::AttitudeHold;
            }
            let Some(low) = p65 else { continue };
            if pilot.lgc.program != 66 {
                if t == low + Duration::from_secs(4) {
                    pilot.rod = -1;
                }
                continue;
            }
            let s = *sim.state();
            let up = s.position * (1.0 / s.position.norm());
            let drift = s.velocity - up * s.velocity.dot(up);
            let lean = (drift * 0.05).norm().min(0.12);
            let away = if drift.norm() > 0.0 {
                drift * (lean / drift.norm())
            } else {
                Vec3::ZERO
            };
            let want = s.attitude.conjugate().rotate(up - away);
            let counts = |e: f64| ((e * 300.0).round() as i32).clamp(-42, 42);
            pilot.rhc.pitch = counts(-want.z);
            pilot.rhc.yaw = counts(want.y);
            let vd = pilot.lgc.burn.map_or(0.0, |b| b.vdgvert);
            if t >= last_click + Duration::from_secs(1) && (vd - -2.0 * FT).abs() > 0.5 * FT {
                pilot.rod = if vd < -2.0 * FT { 1 } else { -1 };
                last_click = t;
            }
            if lit.is_none() && sim.touchdown().lunar_contact() {
                lit = Some((
                    t,
                    Terrain::coordinates(s.position).map(|_| sim.terrain().altitude(s.position)),
                ));
            }
        }
        let a = sim.touchdown().assessment().unwrap();
        assert_eq!(a.outcome, Outcome::Nominal, "{a:?}");
        assert!(a.vertical > 0.0 && a.vertical < 3.0 * FT, "{a:?}");
        // LUNAR CONTACT before touchdown, the probes a probe length lower than the footpads.
        let (when, altitude) = lit.unwrap();
        assert!(pilot.lgc.clock > when + Duration::from_secs(1), "{when:?}");
        let pivot = altitude.unwrap();
        let expected = crate::touchdown::FOOTPAD_DEPTH + PROBE_LENGTH;
        assert!((pivot - expected).abs() < 0.2, "{pivot} {expected}");
        // At rest.
        let rest = *sim.state();
        sim.step(&mut pilot);
        assert_eq!(*sim.state(), rest);
    }

    /// The state at the switch to P64 of the braking-phase run.
    const P63_HIGH_GATE: [u64; 4] = [
        0x413a_82c9_3c7a_2549,
        0xc0bf_d187_5f28_a0ab,
        0xc046_0d81_627c_5f5d,
        0x4063_e8b7_cf91_a344,
    ];

    /// The state at the switch to P65 of the approach run.
    const P65_LOW_GATE: [u64; 4] = [
        0x413a_7997_e40a_2164,
        0x4076_7a56_babe_5f9f,
        0x4044_830a_c4f8_1fea,
        0xbff0_bc25_1c71_b287,
    ];

    #[test]
    fn autopilot_off_fires_nothing() {
        // APS-110 SC-004.
        use apollosim_agc::io::ModeControl;
        let one = 1_f64.to_radians();
        let (mut sim, mut pilot) = autopilot(Vec3::new(one, 0.0, 0.0), ModeControl::Off);
        pilot.burn = true;
        for _ in 0..500 {
            sim.step(&mut pilot);
            assert_eq!(sim.commands().jets, Jets::NONE);
            assert_eq!(sim.commands().trim, apollosim_agc::io::TrimDrive::default());
        }
        assert_eq!(pilot.jets, 0);
    }

    /// A computer that torques the gyros once, by `0` rad about each stable-member axis.
    struct Torquer(Display, Option<[f64; 3]>);

    impl Agc for Torquer {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &Display {
            &self.0
        }
        fn step(&mut self, _dt: Duration, _sensors: &Sensors) -> Commands {
            Commands {
                gyro: self.1.take().unwrap_or_default(),
                ..Commands::default()
            }
        }
    }

    /// Eagle at rest on the site at `get` (s), with an inertial stable member on the site's axes
    /// then, drifting at `drift` rad/s.
    fn on_the_site(get: f64, drift: Vec3) -> Simulation<Gravity<Coast>> {
        let start = State {
            position: Vec3::new(LANDING_SITE_RADIUS, 0.0, 0.0),
            ..State::default()
        };
        Simulation::new(start, Gravity::new(Coast), DEFAULT_SEED)
            .starting_at(SimClock::at(Duration::from_secs_f64(get)))
            .on_the_surface()
            .with_platform(crate::imu::Platform {
                basic: crate::sky::to_site(get).conjugate(),
                drift,
            })
    }

    /// The angle between two orientations, rad.
    fn apart(a: Quat, b: Quat) -> f64 {
        let q = a.conjugate() * b;
        2.0 * (q.x * q.x + q.y * q.y + q.z * q.z).sqrt().atan2(q.w.abs())
    }

    #[test]
    fn the_site_turns_under_an_inertial_stable_member() {
        // APS-124: the Moon turns once in 27.32 days, about 0.549° an hour.
        let get = 102.0 * 3600.0;
        let sim = on_the_site(get, Vec3::ZERO);
        let platform = sim.platform().unwrap();
        let up = Vec3::new(1.0, 0.0, 0.0);
        let now = platform.at(get).conjugate().rotate(up);
        let later = platform.at(get + 3600.0).conjugate().rotate(up);
        let turned = now.cross(later).norm().atan2(now.dot(later)).to_degrees();
        assert!((turned - 0.549).abs() < 0.01, "{turned}");
        assert!((now - up).norm() < 1e-9, "{now:?}");
    }

    #[test]
    fn on_the_site_the_pipas_sense_the_ground_holding_eagle_up() {
        let mut sim = on_the_site(102.0 * 3600.0, Vec3::ZERO);
        let mut agc = Torquer(Display::default(), None);
        let mut pulses = [0i32; 3];
        for _ in 0..500 {
            sim.step(&mut agc);
            for (p, n) in pulses.iter_mut().zip(sim.sensors().imu.pipa) {
                *p += n;
            }
        }
        // 10 s of 1.62 m/s² up, in 1 cm/s pulses, along the stable member's X.
        assert!((pulses[0] - 1_623).abs() < 10, "{pulses:?}");
        assert!(pulses[1].abs() < 2 && pulses[2].abs() < 2, "{pulses:?}");
        assert_eq!(
            sim.sensors().imu.cdu,
            crate::imu::gimbal_angles(Quat::IDENTITY)
        );
    }

    #[test]
    fn the_drift_and_the_torquing_turn_the_stable_member() {
        let mut sim = on_the_site(102.0 * 3600.0, Vec3::new(1e-4, 0.0, 0.0));
        let start = sim.platform().unwrap().basic;
        let mut agc = Torquer(Display::default(), None);
        for _ in 0..500 {
            sim.step(&mut agc);
        }
        let drifted = apart(start, sim.platform().unwrap().basic);
        assert!((drifted - 1e-3).abs() < 1e-6, "{drifted}");
        sim.platform_mut().unwrap().drift = Vec3::ZERO;
        let before = sim.platform().unwrap().basic;
        let mut agc = Torquer(Display::default(), Some([0.0, 2e-3, 0.0]));
        sim.step(&mut agc);
        sim.step(&mut agc);
        let torqued = apart(before, sim.platform().unwrap().basic);
        assert!((torqued - 2e-3).abs() < 1e-9, "{torqued}");
    }

    /// A computer lighting the descent engine at its minimum, 10%.
    struct Idler(Display);

    impl Agc for Idler {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &Display {
            &self.0
        }
        fn step(&mut self, _dt: Duration, _sensors: &Sensors) -> Commands {
            Commands {
                engine: Engine::On,
                thrust: crate::dps::MIN_THROTTLE,
                ..Commands::default()
            }
        }
    }

    #[test]
    fn the_manual_throttle_raises_the_descent_engine_above_the_computer() {
        // APS-123: DOI at 10% from the computer, then 40% by the crew's throttle.
        let (lm, _) = lm_run(0);
        let mut sim = Simulation::new(*lm.state(), Gravity::new(Dps::default()), DEFAULT_SEED);
        let mut agc = Idler(Display::default());
        for _ in 0..200 {
            sim.step(&mut agc);
        }
        let rated = crate::dps::RATED_THRUST;
        let low = sim.model().inner().thrust() / rated;
        assert!((low - 0.10).abs() < 0.005, "{low}");
        sim.crew_mut().throttle = 0.40;
        for _ in 0..200 {
            sim.step(&mut agc);
        }
        let high = sim.model().inner().thrust() / rated;
        assert!((high - 0.40).abs() < 0.005, "{high}");
        // Back below the computer's command: the computer's 10% stays.
        sim.crew_mut().throttle = 0.05;
        for _ in 0..200 {
            sim.step(&mut agc);
        }
        let back = sim.model().inner().thrust() / rated;
        assert!((back - 0.10).abs() < 0.005, "{back}");
    }

    #[test]
    fn the_computer_counts_the_descent_engine_thrust() {
        // APS-108 US3 scenario 1: 20 s of burn in orbit; pulses sum to the thrust's velocity gain.
        // Without the rigid body, the engine's torque does not turn the vehicle off +X.
        let (lm, _) = lm_run(0);
        let mut sim = Simulation::new(*lm.state(), Gravity::new(Dps::default()), DEFAULT_SEED);
        let mut agc = Burner(Display::default());
        let mut pulses = [0_i64; 3];
        let mut gained = 0.0;
        for _ in 0..1_000 {
            let mass = sim.state().masses.total();
            sim.step(&mut agc);
            gained += sim.model().inner().thrust() / mass * STEP.as_secs_f64();
            for (p, n) in pulses.iter_mut().zip(sim.sensors().imu.pipa) {
                *p += i64::from(n);
            }
        }
        let counted = pulses[0] as f64 * crate::imu::PULSE;
        assert!(gained > 10.0, "{gained}");
        assert!(
            (counted / gained - 1.0).abs() < 0.01,
            "{counted} vs {gained}"
        );
        // The gimbal tilts the thrust a little toward the centre of gravity.
        let side = pulses[0] / 50;
        assert!(
            pulses[1].abs() < side && pulses[2].abs() < side,
            "{pulses:?}"
        );
    }

    /// The exact state after 5 s of the LM run. A change means the arithmetic is no longer
    /// reproducible, or the RCS or attitude model changed on purpose.
    const LM_REFERENCE: [u64; 18] = [
        0x413ab3ecb9f4cf24,
        0x0000000000000000,
        0x40c067fbe6dc643a,
        0xc020023a52566fc5,
        0x0000000000000000,
        0x409a3fec5422ed83,
        0x3feb5c44c24e58ad,
        0x3fe0986be993e3cb,
        0x0000000000000000,
        0x0000000000000000,
        0x3fdc07387a0a1cfe,
        0x0000000000000000,
        0x0000000000000000,
        0x40b0040000000000,
        0x40c01c0fd3f661c7,
        0x40a25c0000000000,
        0x4061c763bf2a6432,
        0x4061c763bf2a6432,
    ];

    #[test]
    fn lm_run_bits_are_pinned() {
        // US4 scenario 2, SC-005.
        let (sim, _) = lm_run(250);
        assert_eq!(bits(sim.state()), LM_REFERENCE, "{:x?}", bits(sim.state()));
    }

    /// Lunar gravity, a body-fixed thrust set by `throttle`, a constant torque and a matching
    /// propellant flow: every part of the state moves.
    struct Descent {
        throttle: f64,
    }

    const MU: f64 = 4.902_800_1e12;

    impl Model for Descent {
        fn derivative(&self, _met: Duration, s: &State) -> Derivative {
            let r = s.position.norm();
            let gravity = s.position * (-MU / (r * r * r));
            let thrust = s
                .attitude
                .rotate(Vec3::new(45_000.0 * self.throttle, 0.0, 0.0));
            Derivative {
                acceleration: gravity + thrust * (1.0 / s.masses.total()),
                angular_acceleration: Vec3::new(0.001, -0.002, 0.0005),
                torque: Vec3::ZERO,
                flow: Masses {
                    descent: -15.0 * self.throttle,
                    rcs: [-0.01, 0.0],
                    ..Masses::default()
                },
            }
        }
    }

    fn start() -> State {
        State {
            position: Vec3::new(1_752_000.0, 0.0, 0.0),
            velocity: Vec3::new(0.0, 1_690.0, 0.0),
            attitude: Quat::new(0.9, 0.1, -0.3, 0.2).normalized(),
            rates: Vec3::new(0.01, 0.0, -0.02),
            masses: Masses {
                dry: 4_100.0,
                descent: 8_200.0,
                ascent: 2_350.0,
                rcs: [287.0, 0.0],
            },
        }
    }

    /// Runs `steps` steps, setting the throttle from a random draw before each one.
    fn run(steps: u32, seed: u64) -> State {
        let mut sim = Simulation::new(start(), Descent { throttle: 0.0 }, seed);
        let mut agc = Recorder::default();
        for _ in 0..steps {
            let draw = sim.rng().next_f64();
            sim.model_mut().throttle = 0.1 + 0.5 * draw;
            sim.step(&mut agc);
        }
        *sim.state()
    }

    fn bits(s: &State) -> [u64; 18] {
        let (p, v, q, w, m) = (s.position, s.velocity, s.attitude, s.rates, s.masses);
        [
            p.x, p.y, p.z, v.x, v.y, v.z, q.w, q.x, q.y, q.z, w.x, w.y, w.z, m.dry, m.descent,
            m.ascent, m.rcs[0], m.rcs[1],
        ]
        .map(f64::to_bits)
    }

    #[test]
    fn two_runs_with_the_same_seed_are_bit_identical() {
        // SC-001
        let (a, b) = (run(10_000, 7), run(10_000, 7));
        assert_eq!(bits(&a), bits(&b));
        assert_ne!(bits(&a), bits(&run(10_000, 8)));
    }

    /// The exact final state of a 3,000-step (60 s) reference run. The CI runs this on Linux,
    /// macOS and Windows: a change here means the arithmetic is no longer reproducible, or the
    /// integrator changed on purpose (then pin the new bits).
    const REFERENCE: [u64; 18] = [
        0x413ab444aad14b8d,
        0x40f8a5c0ae2280b6,
        0x409185f898f00ea0,
        0xc052c8c2c6bef819,
        0x4099f7898a218a70,
        0x4033cb0b8200eac7,
        0xbfe89b8e7529f1d4,
        0x3fd4b8f9524034db,
        0xbfe0d7938f6e6b1f,
        0xbfc4f52ec198bc1b,
        0x3fb1eb851eb851f7,
        0xbfbeb851eb851d89,
        0x3f847ae147ae127d,
        0x40b0040000000000,
        0x40becc503cba2f18,
        0x40a25c0000000000,
        0x4071e66666666508,
        0x0000000000000000,
    ];

    #[test]
    fn reference_run_bits_are_pinned() {
        // SC-002, FR-010
        let end = run(3_000, DEFAULT_SEED);
        assert_eq!(bits(&end), REFERENCE, "{end:?}");
    }

    #[test]
    fn the_met_drives_the_computer() {
        // US3: 50 steps, one second, the computer stepped 50 times by 20 ms.
        let mut sim = Simulation::default();
        let mut agc = Recorder::default();
        assert_eq!(sim.met().elapsed(), Duration::ZERO);
        sim.step(&mut agc);
        assert_eq!(sim.commands().engine, Engine::Off);
        for _ in 1..50 {
            sim.step(&mut agc);
        }
        assert_eq!(sim.met().elapsed(), Duration::from_secs(1));
        assert_eq!(sim.met().steps(), 50);
        assert_eq!(agc.steps, vec![STEP; 50]);
        assert_eq!(sim.commands().engine, Engine::On);
    }

    #[test]
    fn the_default_simulation_coasts_from_rest() {
        let mut sim = Simulation::default();
        assert_eq!(*sim.model(), Coast);
        assert_eq!(*sim.rng(), Rng::seeded(DEFAULT_SEED));
        let mut agc = Recorder::default();
        for _ in 0..10 {
            sim.step(&mut agc);
        }
        assert_eq!(*sim.state(), State::default());
    }

    /// A model that records what `advance` was given.
    #[derive(Default)]
    struct Listener {
        seen: Vec<(Duration, Engine)>,
    }

    impl Model for Listener {
        fn derivative(&self, _met: Duration, _state: &State) -> Derivative {
            Derivative::default()
        }
        fn advance(&mut self, dt: Duration, _state: &State, commands: &Commands) {
            self.seen.push((dt, commands.engine));
        }
    }

    #[test]
    fn the_model_gets_the_previous_commands_once_per_step() {
        let mut sim = Simulation::new(State::default(), Listener::default(), 1);
        let mut agc = Recorder::default();
        for _ in 0..4 {
            sim.step(&mut agc);
        }
        // The recorder commands OFF for its first two steps, then ON.
        let engines: Vec<Engine> = sim.model().seen.iter().map(|s| s.1).collect();
        assert_eq!(
            engines,
            [Engine::NoCommand, Engine::Off, Engine::Off, Engine::On]
        );
        assert!(sim.model().seen.iter().all(|s| s.0 == STEP));
    }

    /// 1,000 m above the landing site, +X up, drifting downrange.
    fn hovering() -> State {
        State {
            position: Vec3::new(LANDING_SITE_RADIUS + 1_000.0, 0.0, 0.0),
            velocity: Vec3::new(0.0, 0.0, 5.0),
            ..State::default()
        }
    }

    #[test]
    fn the_computer_receives_the_radar_reading() {
        // US4-1.
        let mut sim = Simulation::new(hovering(), Coast, 3);
        let mut agc = Recorder::default();
        sim.step(&mut agc);
        let got = agc.radar[0];
        assert_eq!(got, sim.sensors().radar);
        assert!(got.range_good && got.velocity_good);
        assert_eq!(got.position, RadarPosition::One);
        let truth = sim.radar().slant_range(sim.state(), sim.terrain()).unwrap();
        assert!((got.altitude - truth).abs() < 6.0 * (0.01 * truth + 1.5));
        assert_eq!(sim.terrain().seed(), 3);
    }

    #[test]
    fn the_computer_moves_the_antenna() {
        // US4-2: the command of one step reaches the antenna at the next.
        let mut sim = Simulation::new(hovering(), Coast, 4);
        let mut agc = Recorder {
            position2: true,
            ..Recorder::default()
        };
        for _ in 0..300 {
            sim.step(&mut agc);
        }
        let positions: Vec<RadarPosition> = agc.radar.iter().map(|r| r.position).collect();
        assert_eq!(positions[0], RadarPosition::One);
        assert_eq!(positions[1], RadarPosition::Neither);
        // 5 s of travel: 250 steps, the first of them the step after the command.
        assert_eq!(positions[249], RadarPosition::Neither);
        assert_eq!(positions[250], RadarPosition::Two);
        assert!(agc.radar[1..250].iter().all(|r| !r.range_good));
        assert!(agc.radar[250].range_good);
        assert_eq!(sim.radar().antenna(), Antenna::Two);
    }

    #[test]
    fn the_default_simulation_sees_no_radar_data() {
        // US4-3: at the origin, inside the Moon.
        let mut sim = Simulation::default();
        let mut agc = Recorder::default();
        for _ in 0..10 {
            sim.step(&mut agc);
        }
        assert!(agc.radar.iter().all(|r| !r.range_good && !r.velocity_good));
        assert_eq!(sim.sensors().radar.altitude, 0.0);
        // APS-108: aligned and still, the IMU reads nothing.
        assert_eq!(sim.sensors().imu, apollosim_agc::io::Imu::default());
        assert_eq!(*sim.imu(), crate::imu::Imu::default());
    }

    /// Eagle on the surface before lift-off (APS-102): the ascent stage, 10,776.6 lb, over the
    /// descent stage with its 770 lb of propellant.
    fn on_the_pad() -> Simulation<Lm> {
        const LB: f64 = 0.453_592_37;
        let state = State {
            position: Vec3::new(LANDING_SITE_RADIUS, 0.0, 0.0),
            masses: Masses {
                dry: (5_223.6 + 4_606.6) * LB,
                descent: 770.0 * LB,
                ascent: 5_238.0 * LB,
                rcs: [157.5 * LB, 157.5 * LB],
            },
            ..State::default()
        };
        let mut sim = Simulation::new(state, Lm::default(), 7).on_the_surface();
        sim.safe_descent_engine();
        sim
    }

    #[test]
    fn without_staging_the_lm_stays_on_the_surface() {
        let mut sim = on_the_pad();
        let start = *sim.state();
        let mut agc = Recorder::default();
        for _ in 0..200 {
            sim.step(&mut agc);
        }
        assert_eq!(sim.commands().engine, Engine::On);
        assert!(sim.on_surface() && !sim.staged());
        assert_eq!(sim.state().position, start.position);
        assert_eq!(sim.state().masses, start.masses, "neither engine fired");
    }

    #[test]
    fn staging_leaves_the_descent_stage_and_the_ascent_engine_lifts_off() {
        const LB: f64 = 0.453_592_37;
        let mut sim = on_the_pad();
        sim.stage(4_606.6 * LB);
        sim.stage(4_606.6 * LB);
        let m = sim.state().masses;
        assert!(
            (m.total() / LB - 10_776.6).abs() < 0.1,
            "{}",
            m.total() / LB
        );
        assert_eq!(m.descent, 0.0);
        assert!(sim.staged());
        let mut agc = Recorder::default();
        for _ in 0..100 {
            sim.step(&mut agc);
        }
        assert!(!sim.on_surface());
        let s = sim.state();
        assert!(s.position.x > LANDING_SITE_RADIUS + 1.0, "{:?}", s.position);
        assert!(s.masses.ascent < 5_238.0 * LB);
        assert!(sim.model().inner().inner().0.safed());
        assert!(sim.model().inner().inner().1.0.is_on());
    }
}
