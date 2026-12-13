//! The simulation: the mission elapsed time, the vehicle state, the random generator and the force
//! model, advanced together one fixed step at a time.
//!
//! The mission elapsed time (MET) is the single source of time. [`Simulation::step`] advances it by
//! one [`STEP`], integrates the vehicle over that step and steps the guidance computer by the same
//! step: no subsystem keeps a clock of its own.

use apollosim_agc::{
    Agc,
    io::{Commands, Sensors},
};

use crate::{
    dynamics::{Coast, Model, rk4},
    rng::Rng,
    state::State,
    time::{STEP, SimClock},
};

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
}

impl Default for Simulation<Coast> {
    fn default() -> Self {
        Simulation::new(State::default(), Coast, DEFAULT_SEED)
    }
}

impl<M: Model> Simulation<M> {
    /// A simulation at MET zero, starting from `state`, moved by `model`, its random numbers drawn
    /// from `seed`.
    pub fn new(state: State, model: M, seed: u64) -> Self {
        Simulation {
            met: SimClock::default(),
            state,
            rng: Rng::seeded(seed),
            model,
            commands: Commands::default(),
        }
    }

    /// Advances everything by one [`STEP`]: the model takes the computer's latest commands
    /// ([`Model::advance`]), the vehicle is integrated from the current MET, the
    /// MET moves on, then the computer is stepped by the same step with the sensor data of the new
    /// state. Its commands are kept for the models of the next step.
    pub fn step<A: Agc + ?Sized>(&mut self, agc: &mut A) {
        self.model.advance(STEP, &self.state, &self.commands);
        self.state = rk4(&self.model, self.met.elapsed(), &self.state, STEP);
        self.met.step();
        // Neutral until the IMU, radar and crew models exist (APS-43, APS-44).
        self.commands = agc.step(STEP, &Sensors::default());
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dynamics::Derivative,
        math::{Quat, Vec3},
        state::Masses,
    };
    use apollosim_agc::{
        dsky::{Display, Input},
        io::Engine,
    };
    use std::time::Duration;

    /// A computer that records its steps and turns the engine on at the third.
    #[derive(Default)]
    struct Recorder {
        steps: Vec<Duration>,
        display: Display,
    }

    impl Agc for Recorder {
        fn key(&mut self, _input: Input) {}
        fn display(&self) -> &Display {
            &self.display
        }
        fn step(&mut self, dt: Duration, _sensors: &Sensors) -> Commands {
            self.steps.push(dt);
            Commands {
                engine: if self.steps.len() >= 3 {
                    Engine::On
                } else {
                    Engine::Off
                },
                ..Commands::default()
            }
        }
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
                flow: Masses {
                    descent: -15.0 * self.throttle,
                    rcs: -0.01,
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
                rcs: 287.0,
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

    fn bits(s: &State) -> [u64; 17] {
        let (p, v, q, w, m) = (s.position, s.velocity, s.attitude, s.rates, s.masses);
        [
            p.x, p.y, p.z, v.x, v.y, v.z, q.w, q.x, q.y, q.z, w.x, w.y, w.z, m.dry, m.descent,
            m.ascent, m.rcs,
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
    const REFERENCE: [u64; 17] = [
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
}
