//! The reaction control system (RCS): sixteen jets in four quads, fed by two independent systems,
//! as a force [`Model`].
//!
//! The jets read the computer's jet command once per step ([`Model::advance`]) and fire for the
//! whole step. They push the vehicle, turn it about its centre of gravity and drain their own
//! system's propellant. Every figure comes from the source inventory (`docs/sources.md`):
//!
//! - the jet numbers, names and channel bits, from the flight software's jet tables cross-checked
//!   with the handbook's channel table [SRC-01 `Q_R-AXIS_RCS_AUTOPILOT`, `P-AXIS_RCS_AUTOPILOT`,
//!   `RCS_FAILURE_MONITOR`; SRC-11 §2.1];
//! - 100 lbf per jet [SRC-01 `CONTROLLED_CONSTANTS`, `FRCS4`: 400 lbf for four jets; SRC-27];
//! - the plume impingement loss of the down-firing jets on the descent stage, 10.4 lbf [SRC-27];
//! - the lever arm, from the one-jet torque of 550 ft·lbf the computer assumes
//!   [SRC-01 `CONTROLLED_CONSTANTS`, `TORKJET1`];
//! - the Apollo 11 loads, 108 lb of fuel and 209 lb of oxidizer per system [SRC-27 table IX].
//!
//! Body axes: +X up the engine axis, +Z forward, +Y right. A jet is named after its system, its
//! quad and the direction it fires (B4U: system B, quad 4, up-firing); its thrust points the other
//! way. Quad 1 is forward-left, quad 2 aft-left, quad 3 aft-right, quad 4 forward-right.
//!
//! Simplifications: a constant specific impulse of 290 s (assumed: no LM figure in the inventory);
//! firing resolution of one step (the real minimum impulse was shorter); the quads' height above
//! the gimbal pivot is a placeholder, like the other centre-of-gravity positions (SRC-17); the
//! descent stage is always attached (no staging yet); no jet cant, thermal effects, pressure decay,
//! failures, isolation valves or ascent propellant interconnect.

use std::time::Duration;

use apollosim_agc::io::{Commands, Jets};

use crate::{
    dynamics::{Derivative, Model},
    math::Vec3,
    state::{MassLayout, Masses, State},
};

/// One pound-force, in newtons.
const LBF: f64 = 4.448_221_615_260_5;
/// One pound, in kilograms.
const LB: f64 = 0.453_592_37;
/// One foot, in metres.
const FT: f64 = 0.3048;

/// Nominal thrust of one jet, 100 lbf, in newtons [SRC-01 `FRCS4`; SRC-27].
pub const THRUST: f64 = 100.0 * LBF;
/// Thrust a down-firing jet loses to plume impingement on the descent stage, 10.4 lbf, in newtons
/// [SRC-27].
pub const PLUME_LOSS: f64 = 10.4 * LBF;
/// Distance of each quad from the X axis along Y and along Z, 5.5 ft in metres: the computer's
/// one-jet torque of 550 ft·lbf over 100 lbf [SRC-01 `TORKJET1`].
pub const LEVER_ARM: f64 = 5.5 * FT;
/// Height of the quads above the gimbal pivot, in metres. A placeholder, not LM-5 data (SRC-17).
pub const QUAD_HEIGHT: f64 = 2.5;
/// Exhaust velocity in m/s: an assumed specific impulse of 290 s (a gap of the inventory).
pub const EXHAUST_VELOCITY: f64 = 290.0 * 9.806_65;
/// Oxidizer to fuel mass ratio of use [SRC-27 table IX].
pub const MIXTURE_RATIO: f64 = 1.94;
/// Apollo 11 fuel load of one system, 108 lb, in kilograms [SRC-27 table IX].
pub const LOADED_FUEL: f64 = 108.0 * LB;
/// Apollo 11 oxidizer load of one system, 209 lb, in kilograms [SRC-27 table IX].
pub const LOADED_OXIDIZER: f64 = 209.0 * LB;
/// Apollo 11 propellant load of one system, in kilograms.
pub const LOAD: f64 = LOADED_FUEL + LOADED_OXIDIZER;

/// The two independent RCS systems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    /// System A.
    A,
    /// System B.
    B,
}

impl System {
    /// The index of the system's propellant in [`Masses::rcs`].
    pub fn index(self) -> usize {
        match self {
            System::A => 0,
            System::B => 1,
        }
    }
}

/// The direction a jet fires (its exhaust); its thrust points the opposite way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Up (U): pushes toward −X.
    Up,
    /// Down (D): pushes toward +X.
    Down,
    /// Forward (F): pushes toward −Z.
    Forward,
    /// Aft (A): pushes toward +Z.
    Aft,
    /// Left (L): pushes toward +Y.
    Left,
    /// Right (R): pushes toward −Y.
    Right,
}

impl Direction {
    /// The unit vector of the thrust, body axes.
    pub fn thrust_axis(self) -> Vec3 {
        match self {
            Direction::Up => Vec3::new(-1.0, 0.0, 0.0),
            Direction::Down => Vec3::new(1.0, 0.0, 0.0),
            Direction::Forward => Vec3::new(0.0, 0.0, -1.0),
            Direction::Aft => Vec3::new(0.0, 0.0, 1.0),
            Direction::Left => Vec3::new(0.0, 1.0, 0.0),
            Direction::Right => Vec3::new(0.0, -1.0, 0.0),
        }
    }
}

/// One RCS jet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Jet {
    /// The computer's jet number, 1 to 16.
    pub number: u8,
    /// System, quad and firing direction, as in the flight documents.
    pub name: &'static str,
    /// The system feeding it.
    pub system: System,
    /// Its quad, 1 to 4.
    pub quad: u8,
    /// The direction it fires.
    pub direction: Direction,
    /// The computer output channel driving it: 5 (PYJETS) or 6 (ROLLJETS).
    pub channel: u8,
    /// Its bit in that channel, 1 to 8.
    pub bit: u8,
}

impl Jet {
    /// The jet's position in body axes, metres from the gimbal pivot: its quad's corner.
    pub fn position(&self) -> Vec3 {
        let (y, z) = match self.quad {
            1 => (-LEVER_ARM, LEVER_ARM),
            2 => (-LEVER_ARM, -LEVER_ARM),
            3 => (LEVER_ARM, -LEVER_ARM),
            _ => (LEVER_ARM, LEVER_ARM),
        };
        Vec3::new(QUAD_HEIGHT, y, z)
    }

    /// The jet's thrust in body axes, newtons. Down-firing jets lose [`PLUME_LOSS`] to the descent
    /// stage.
    pub fn thrust(&self) -> Vec3 {
        let magnitude = match self.direction {
            Direction::Down => THRUST - PLUME_LOSS,
            _ => THRUST,
        };
        self.direction.thrust_axis() * magnitude
    }
}

const fn jet(
    number: u8,
    name: &'static str,
    system: System,
    quad: u8,
    direction: Direction,
    channel: u8,
    bit: u8,
) -> Jet {
    Jet {
        number,
        name,
        system,
        quad,
        direction,
        channel,
        bit,
    }
}

/// The sixteen jets, in number order. Channel 5 bits 1–8 drive jets 1, 2, 5, 6, 9, 10, 13, 14;
/// channel 6 bits 1–8 drive jets 7, 3, 15, 11, 12, 8, 4, 16 [SRC-01 `ALLJETS`, `TYPEPOLY`,
/// `5FAILTAB`, `6FAILTAB`, P-axis policy table; SRC-11 §2.1 channels 5, 6 and 32].
pub const JETS: [Jet; 16] = {
    use Direction::{Aft, Down, Forward, Left, Right, Up};
    use System::{A, B};
    [
        jet(1, "B4U", B, 4, Up, 5, 1),
        jet(2, "A4D", A, 4, Down, 5, 2),
        jet(3, "B4F", B, 4, Forward, 6, 2),
        jet(4, "A4R", A, 4, Right, 6, 7),
        jet(5, "A3U", A, 3, Up, 5, 3),
        jet(6, "B3D", B, 3, Down, 5, 4),
        jet(7, "B3A", B, 3, Aft, 6, 1),
        jet(8, "A3R", A, 3, Right, 6, 6),
        jet(9, "B2U", B, 2, Up, 5, 5),
        jet(10, "A2D", A, 2, Down, 5, 6),
        jet(11, "A2A", A, 2, Aft, 6, 4),
        jet(12, "B2L", B, 2, Left, 6, 5),
        jet(13, "A1U", A, 1, Up, 5, 7),
        jet(14, "B1D", B, 1, Down, 5, 8),
        jet(15, "A1F", A, 1, Forward, 6, 3),
        jet(16, "B1L", B, 1, Left, 6, 8),
    ]
};

/// What the A and B QUANTITY indicator shows for the propellant `masses` of systems A and B (kg):
/// each system's fuel and oxidizer together, in percent of its load, held within 0–100% [SRC-10
/// §2.4.3.3].
///
/// Simplification: the indicator measured it from the helium's pressure and temperature; this is
/// the true quantity.
pub fn quantity(masses: [f64; 2]) -> [f64; 2] {
    masses.map(|m| (m / LOAD * 100.0).clamp(0.0, 100.0))
}

/// The reaction control system: which jets fire, and where the vehicle's masses sit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rcs {
    firing: Jets,
    layout: MassLayout,
}

/// What the firing jets do to a vehicle, body axes.
struct Effect {
    force: Vec3,
    torque: Vec3,
    flow: [f64; 2],
}

impl Rcs {
    /// Both systems full with the Apollo 11 load, kg, for [`Masses::rcs`].
    pub fn loaded() -> [f64; 2] {
        [LOAD, LOAD]
    }

    /// The jets commanded at the last step.
    pub fn firing(&self) -> Jets {
        self.firing
    }

    /// Where the parts of the vehicle sit, for the centre of gravity.
    pub fn layout(&self) -> &MassLayout {
        &self.layout
    }

    /// Changes where the parts of the vehicle sit.
    pub fn set_layout(&mut self, layout: MassLayout) {
        self.layout = layout;
    }

    /// Each system's propellant in percent of its Apollo 11 load: the RCS A and RCS B gauges.
    pub fn quantities(&self, state: &State) -> [f64; 2] {
        state.masses.rcs.map(|r| r.max(0.0) / LOAD * 100.0)
    }

    /// The total thrust of the firing jets that have propellant, body axes, newtons.
    pub fn force(&self, state: &State) -> Vec3 {
        self.effect(state).force
    }

    /// The torque of the firing jets about the centre of gravity, body axes, N·m.
    pub fn torque(&self, state: &State) -> Vec3 {
        self.effect(state).torque
    }

    fn effect(&self, state: &State) -> Effect {
        let cg = self.layout.centre_of_gravity(&state.masses);
        let mut effect = Effect {
            force: Vec3::ZERO,
            torque: Vec3::ZERO,
            flow: [0.0; 2],
        };
        for jet in JETS.iter().filter(|j| self.firing.fires(j.number)) {
            let system = jet.system.index();
            if state.masses.rcs[system] <= 0.0 {
                continue;
            }
            let thrust = jet.thrust();
            effect.force = effect.force + thrust;
            effect.torque = effect.torque + (jet.position() - cg).cross(thrust);
            effect.flow[system] -= THRUST / EXHAUST_VELOCITY;
        }
        effect
    }
}

impl Model for Rcs {
    fn derivative(&self, _met: Duration, state: &State) -> Derivative {
        let mass = state.masses.total();
        if self.firing == Jets::NONE || mass <= 0.0 {
            return Derivative::default();
        }
        let e = self.effect(state);
        Derivative {
            acceleration: state.attitude.rotate(e.force) * (1.0 / mass),
            torque: e.torque,
            flow: Masses {
                rcs: e.flow,
                ..Masses::default()
            },
            ..Derivative::default()
        }
    }

    fn advance(&mut self, _dt: Duration, _state: &State, commands: &Commands) {
        self.firing = commands.jets;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quantity_is_the_percentage_of_each_load() {
        assert_eq!(quantity(Rcs::loaded()), [100.0, 100.0]);
        let q = quantity([LOAD / 2.0, 0.0]);
        assert!((q[0] - 50.0).abs() < 1e-12 && q[1] == 0.0);
        assert_eq!(quantity([-1.0, 2.0 * LOAD]), [0.0, 100.0]);
    }
    use crate::{dynamics::rk4, math::Quat, time::STEP};

    fn firing(numbers: &[u8]) -> Rcs {
        let mut rcs = Rcs::default();
        let jets = numbers.iter().fold(Jets::NONE, |j, &n| j.with(n));
        rcs.advance(
            STEP,
            &State::default(),
            &Commands {
                jets,
                ..Commands::default()
            },
        );
        rcs
    }

    /// A loaded vehicle whose centre of gravity is at the centre of the quads.
    fn centred() -> (State, MassLayout) {
        let at = Vec3::new(QUAD_HEIGHT, 0.0, 0.0);
        let layout = MassLayout {
            dry: at,
            descent: at,
            ascent: at,
            rcs: at,
        };
        let state = State {
            masses: Masses {
                dry: 4_100.0,
                descent: 8_000.0,
                ascent: 2_350.0,
                rcs: Rcs::loaded(),
            },
            ..State::default()
        };
        (state, layout)
    }

    /// Force and torque of `numbers` firing on the centred vehicle.
    fn group(numbers: &[u8]) -> (Vec3, Vec3) {
        let (state, layout) = centred();
        let mut rcs = firing(numbers);
        rcs.set_layout(layout);
        (rcs.force(&state), rcs.torque(&state))
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).norm() < 1e-9
    }

    #[test]
    fn the_table_is_consistent() {
        // FR-001: numbers in order; names give system, quad and direction.
        for (i, jet) in JETS.iter().enumerate() {
            assert_eq!(usize::from(jet.number), i + 1);
            let name = jet.name.as_bytes();
            let system = match name[0] {
                b'A' => System::A,
                _ => System::B,
            };
            assert_eq!(jet.system, system, "{}", jet.name);
            assert_eq!(name[1] - b'0', jet.quad, "{}", jet.name);
            assert_eq!(jet.quad, 4 - (jet.number - 1) / 4, "{}", jet.name);
            let direction = match name[2] {
                b'U' => Direction::Up,
                b'D' => Direction::Down,
                b'F' => Direction::Forward,
                b'A' => Direction::Aft,
                b'L' => Direction::Left,
                _ => Direction::Right,
            };
            assert_eq!(jet.direction, direction, "{}", jet.name);
            // Up and down jets on channel 5, sideways jets on channel 6.
            let vertical = matches!(jet.direction, Direction::Up | Direction::Down);
            assert_eq!(jet.channel, if vertical { 5 } else { 6 }, "{}", jet.name);
        }
        let bits = |channel| {
            let mut jets: Vec<(u8, u8)> = JETS
                .iter()
                .filter(|j| j.channel == channel)
                .map(|j| (j.bit, j.number))
                .collect();
            jets.sort_unstable();
            jets.into_iter().map(|(_, n)| n).collect::<Vec<_>>()
        };
        assert_eq!(bits(5), [1, 2, 5, 6, 9, 10, 13, 14]);
        assert_eq!(bits(6), [7, 3, 15, 11, 12, 8, 4, 16]);
        // Eight jets per system, one up, one down, two sideways per quad.
        for system in [System::A, System::B] {
            assert_eq!(JETS.iter().filter(|j| j.system == system).count(), 8);
        }
        for quad in 1..=4 {
            let q: Vec<_> = JETS.iter().filter(|j| j.quad == quad).collect();
            assert_eq!(q.len(), 4);
            assert_eq!(q.iter().filter(|j| j.direction == Direction::Up).count(), 1);
            assert_eq!(
                q.iter().filter(|j| j.direction == Direction::Down).count(),
                1
            );
        }
    }

    #[test]
    fn jets_fire_outward_from_their_quad() {
        // FR-002: a sideways jet pushes toward the vehicle's axis.
        for jet in JETS.iter().filter(|j| j.channel == 6) {
            let p = jet.position();
            let outward = Vec3::new(0.0, p.y, p.z);
            assert!(jet.thrust().dot(outward) < 0.0, "{}", jet.name);
            assert_eq!(p.x, QUAD_HEIGHT);
            assert_eq!((p.y.abs(), p.z.abs()), (LEVER_ARM, LEVER_ARM));
        }
    }

    #[test]
    fn the_one_jet_torque_is_the_computers() {
        // 550 ft·lbf [SRC-01 TORKJET1].
        assert!((LEVER_ARM * THRUST - 550.0 * FT * LBF).abs() < 1e-9);
    }

    #[test]
    fn the_u_and_v_pairs_turn_about_their_axes() {
        // SC-001: +U = jets 5 and 14, +V = jets 1 and 10 [SRC-01 ALLJETS]. The pair's torque is
        // along the axis; the forces cancel but for the down-firing jet's plume loss.
        let up = THRUST;
        let down = THRUST - PLUME_LOSS;
        let a = LEVER_ARM * (up + down);
        let loss = Vec3::new(-PLUME_LOSS, 0.0, 0.0);
        for (jets, torque) in [
            ([5, 14], Vec3::new(0.0, a, a)),
            ([6, 13], Vec3::new(0.0, -a, -a)),
            ([1, 10], Vec3::new(0.0, -a, a)),
            ([2, 9], Vec3::new(0.0, a, -a)),
        ] {
            let (f, t) = group(&jets);
            assert!(close(t, torque), "{jets:?}: {t:?}");
            assert!(close(f, loss), "{jets:?}: {f:?}");
        }
    }

    #[test]
    fn the_p_jets_roll_without_pushing() {
        // SC-001: +P = jets 4, 7, 12, 15; −P = 3, 8, 11, 16 [SRC-01 P-axis policies].
        let roll = Vec3::new(4.0 * LEVER_ARM * THRUST, 0.0, 0.0);
        let (f, t) = group(&[4, 7, 12, 15]);
        assert!(close(f, Vec3::ZERO) && close(t, roll), "{f:?} {t:?}");
        let (f, t) = group(&[3, 8, 11, 16]);
        assert!(close(f, Vec3::ZERO) && close(t, -roll), "{f:?} {t:?}");
        // The computer's failure policies are force-free pairs too.
        for pair in [[7, 15], [4, 12], [8, 16], [3, 11]] {
            let (f, t) = group(&pair);
            assert!(close(f, Vec3::ZERO), "{pair:?}");
            assert!(t.x.abs() > 0.0 && close(Vec3::new(0.0, t.y, t.z), Vec3::ZERO));
        }
    }

    #[test]
    fn the_x_jets_translate_without_turning() {
        // SC-001: −X = jets 1, 5, 9, 13 (up-firing); +X = 2, 6, 10, 14 [SRC-01 TYPEPOLY].
        let (f, t) = group(&[1, 5, 9, 13]);
        assert!(close(f, Vec3::new(-4.0 * THRUST, 0.0, 0.0)) && close(t, Vec3::ZERO));
        let (f, t) = group(&[2, 6, 10, 14]);
        let push = 4.0 * (THRUST - PLUME_LOSS);
        assert!(close(f, Vec3::new(push, 0.0, 0.0)) && close(t, Vec3::ZERO));
    }

    #[test]
    fn down_firing_jets_lose_thrust_to_the_descent_stage() {
        // FR-003: 89.6 lbf effective [SRC-27].
        for jet in JETS {
            let expected = if jet.direction == Direction::Down {
                89.6
            } else {
                100.0
            };
            assert!(
                (jet.thrust().norm() / LBF - expected).abs() < 1e-9,
                "{}",
                jet.name
            );
        }
    }

    #[test]
    fn a_sideways_jet_off_the_centre_of_gravity_also_pitches() {
        // FR-002: the default layout puts the centre of gravity below the quads.
        let rcs = firing(&[3]); // B4F pushes toward −Z.
        let (state, _) = centred();
        let below = rcs.layout().centre_of_gravity(&state.masses).x < QUAD_HEIGHT;
        assert!(below);
        let t = rcs.torque(&state);
        assert!(t.x < 0.0 && t.y > 0.0, "{t:?}");
    }

    #[test]
    fn nothing_fires_without_a_command() {
        let (state, _) = centred();
        let rcs = Rcs::default();
        assert_eq!(rcs.firing(), Jets::NONE);
        assert_eq!(
            rcs.derivative(Duration::ZERO, &state),
            Derivative::default()
        );
        let out_of_range = Jets::NONE.with(0).with(17);
        assert_eq!(out_of_range, Jets::NONE);
    }

    #[test]
    fn the_command_is_latched_each_step() {
        let mut rcs = firing(&[4, 7]);
        assert!(rcs.firing().fires(4) && rcs.firing().fires(7));
        rcs.advance(STEP, &State::default(), &Commands::default());
        assert_eq!(rcs.firing(), Jets::NONE);
    }

    #[test]
    fn the_derivative_pushes_in_the_inertial_frame() {
        let (mut state, layout) = centred();
        // Body +X turned onto inertial +Y.
        let h = std::f64::consts::FRAC_1_SQRT_2;
        state.attitude = Quat::new(h, 0.0, 0.0, h);
        let mut rcs = firing(&[2, 6, 10, 14]);
        rcs.set_layout(layout);
        let d = rcs.derivative(Duration::ZERO, &state);
        let a = 4.0 * (THRUST - PLUME_LOSS) / state.masses.total();
        assert!(
            close(d.acceleration, Vec3::new(0.0, a, 0.0)),
            "{:?}",
            d.acceleration
        );
        assert_eq!(d.angular_acceleration, Vec3::ZERO);
        let massless = rcs.derivative(Duration::ZERO, &State::default());
        assert_eq!(massless, Derivative::default());
    }

    // User story 2: propellant.

    fn burn(rcs: &Rcs, mut state: State, steps: u32) -> State {
        let mut met = Duration::ZERO;
        for _ in 0..steps {
            state = rk4(rcs, met, &state, STEP);
            met += STEP;
        }
        state
    }

    #[test]
    fn full_systems_read_100_percent() {
        // US2 scenario 1.
        let (state, _) = centred();
        let q = Rcs::default().quantities(&state);
        assert!(q.iter().all(|p| (p - 100.0).abs() < 1e-12), "{q:?}");
        assert!((LOAD / LB - 317.0).abs() < 1e-9);
        assert!(
            (2.0 * LOAD / LB - 634.0).abs() < 1e-9,
            "Apollo 11 total load"
        );
        assert!((LOADED_OXIDIZER / LOADED_FUEL - MIXTURE_RATIO).abs() < 0.01);
    }

    #[test]
    fn a_jet_drains_its_own_system() {
        // SC-003: 10 s of jet 2 (system A).
        let (state, _) = centred();
        let end = burn(&firing(&[2]), state, 500);
        let used = state.masses.rcs[0] - end.masses.rcs[0];
        let expected = THRUST / EXHAUST_VELOCITY * 10.0;
        assert!((used / expected - 1.0).abs() < 1e-3, "{used} vs {expected}");
        assert_eq!(end.masses.rcs[1], state.masses.rcs[1]);
        let q = Rcs::default().quantities(&end);
        assert!(q[0] < 100.0 && q[1] == 100.0, "{q:?}");
    }

    #[test]
    fn a_dry_system_cannot_fire() {
        // US2 scenario 3: B empty, jets 1 (B4U) and 2 (A4D) commanded.
        let (mut state, layout) = centred();
        state.masses.rcs[1] = 0.0;
        let mut rcs = firing(&[1, 2]);
        rcs.set_layout(layout);
        let f = rcs.force(&state);
        assert!(close(f, Vec3::new(THRUST - PLUME_LOSS, 0.0, 0.0)), "{f:?}");
        let d = rcs.derivative(Duration::ZERO, &state);
        assert_eq!(d.flow.rcs[1], 0.0);
        assert!(d.flow.rcs[0] < 0.0);
    }

    #[test]
    fn a_draining_system_stops_at_zero() {
        // US2 scenario 4.
        let (mut state, _) = centred();
        state.masses.rcs = [0.01, 0.0];
        let end = burn(&firing(&[2, 5]), state, 50);
        assert_eq!(end.masses.rcs, [0.0, 0.0]);
        assert_eq!(Rcs::default().quantities(&end), [0.0, 0.0]);
        let negative = State {
            masses: Masses {
                rcs: [-1.0, LOAD / 2.0],
                ..Masses::default()
            },
            ..State::default()
        };
        assert_eq!(Rcs::default().quantities(&negative), [0.0, 50.0]);
    }

    #[test]
    fn the_thc_jets_translate_along_their_axis() {
        use apollosim_agc::io::Translation;
        use apollosim_agc::simplified::translation_jets;
        let axes = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        for (k, axis) in axes.into_iter().enumerate() {
            for sign in [1i8, -1] {
                let mut thc = Translation::default();
                match k {
                    0 => thc.x = sign,
                    1 => thc.y = sign,
                    _ => thc.z = sign,
                }
                let fired = translation_jets(thc);
                let force = JETS
                    .iter()
                    .filter(|j| fired.fires(j.number))
                    .fold(Vec3::default(), |f, j| f + j.thrust());
                let along = force.dot(axis) * f64::from(sign);
                assert!(along > 0.0, "{thc:?}: {force:?}");
                assert!(
                    (force - axis * force.dot(axis)).norm() < 1e-9,
                    "{thc:?}: {force:?}"
                );
            }
        }
    }
}
