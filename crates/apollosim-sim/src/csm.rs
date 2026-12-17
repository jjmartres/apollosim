//! The spacecraft of the cruise (APS-104): the S-IVB stack until translunar injection cutoff,
//! then Columbia and Eagle docked, pushed by the service propulsion system (SPS) and turned by
//! the service module's reaction control system (SM RCS).
//!
//! Body axes: X along the spacecraft's long axis toward the docked LM (the SPS pushes along +X),
//! Y and Z across it, as the CSM's axes.
//!
//! - **SPS** [SRC-02 `P40-P47` FENG, 3MDOT]: 20,500 lbf from 63.8 lb/s. The nozzle is gimballed
//!   in pitch and yaw toward the computer's TVC command; the thrust line passes the gimbal
//!   [`GIMBAL_ARM`] behind the centre of gravity, so a gimbal angle turns the spacecraft.
//! - **SM RCS**: 16 jets of 100 lbf in four quads ([`jet`]).
//! - **Inertia**: table B-1's docked moments [SRC-08], scaled with the mass.
//! - **S-IVB** (research R3): the Instrument Unit's burn, at a pitch programme above the local
//!   horizontal in the orbit plane; the stack is held on the thrust line.
//!
//! Masses (research R4): `dry` is everything but the propellants, `descent` the SPS (or S-IVB)
//! propellant, `rcs` the SM RCS propellant in two halves, `ascent` unused.
//!
//! Placeholders, named as such in research.md: the S-IVB thrust, flow and pitch programme, the
//! gimbal rate and arm, and the quad geometry.

use std::time::Duration;

use apollosim_agc::io::{Commands, Engine, Jets};

use crate::{
    dynamics::{Derivative, Model},
    math::{Quat, Vec3},
    state::{Masses, State},
};

/// Pounds to kilograms.
pub const LB: f64 = 0.453_592_37;
/// Pound-force to newtons.
pub const LBF: f64 = 4.448_221_615_260_5;
/// Slug-square-feet to kilogram-square-metres.
pub const SLUG_FT2: f64 = 1.355_817_948;

/// SPS thrust, N [SRC-02 FENG: 20,500 lbf].
pub const SPS_THRUST: f64 = 20_500.0 * LBF;
/// SPS propellant flow, kg/s [SRC-02 3MDOT: 63.8 lb/s].
pub const SPS_FLOW: f64 = 63.8 * LB;
/// The SPS gimbal's travel each way, rad (±6°, placeholder).
pub const GIMBAL_LIMIT: f64 = 6.0 * std::f64::consts::PI / 180.0;
/// The SPS gimbal's slew rate, rad/s (10°/s, placeholder).
pub const GIMBAL_RATE: f64 = 10.0 * std::f64::consts::PI / 180.0;
/// From the centre of gravity back to the gimbal, m: stations 1038 to 833 in (placeholder; the
/// centre of gravity from table B-1 [SRC-08]).
pub const GIMBAL_ARM: f64 = (1038.0 - 833.0) * 0.0254;

/// The SPS thrust line's mechanical bias, pitch and yaw, rad, thrust on [SRC-02 `P40-P47`
/// PBIAS "PITCH MECH BIAS (-2.15 DEG, THRUST ON)", YBIAS "YAW MECH BIAS (+0.95 DEG, THRUST
/// ON)"]: the computers aim the nozzle, not the X axis, along the burn.
pub const SPS_BIAS: [f64; 2] = [
    -2.15 * std::f64::consts::PI / 180.0,
    0.95 * std::f64::consts::PI / 180.0,
];

/// One SM RCS jet's thrust, N (100 lbf).
pub const JET_THRUST: f64 = 100.0 * LBF;
/// One SM RCS jet's flow, kg/s (a specific impulse of 290 s, placeholder).
pub const JET_FLOW: f64 = JET_THRUST / (290.0 * 9.806_65);
/// The quads' distance from the X axis, m (placeholder).
pub const QUAD_RADIUS: f64 = 2.0;
/// The quads' station, m along X from the centre of gravity (placeholder).
pub const QUAD_STATION: f64 = -2.0;

/// Columbia and Eagle docked, after transposition: 96,767.5 lb [SRC-08 table B-1].
pub const DOCKED_MASS: f64 = 96_767.5 * LB;
/// The SPS propellant loaded, 40,803 lb [SRC-08 table 8-X]; none is burned before the evasive
/// manoeuvre.
pub const SPS_LOADED: f64 = 40_803.0 * LB;
/// The SM RCS propellant loaded, 1,340 lb [SRC-08 table 8-XI].
pub const RCS_LOADED: f64 = 1_340.0 * LB;
/// Table B-1's docked moments of inertia, kg m², at [`DOCKED_MASS`] [SRC-08].
pub const DOCKED_INERTIA: Vec3 = Vec3::new(
    57_006.0 * SLUG_FT2,
    532_219.0 * SLUG_FT2,
    534_981.0 * SLUG_FT2,
);

/// The S-IVB stack at translunar injection ignition, kg (placeholder, research R3).
pub const SIVB_MASS: f64 = 140_850.0;
/// The S-IVB's thrust, N (placeholder).
pub const SIVB_THRUST: f64 = 900_000.0;
/// The S-IVB's propellant flow, kg/s (placeholder: an exhaust speed of 4,130 m/s).
pub const SIVB_FLOW: f64 = SIVB_THRUST / 4_130.0;
/// The S-IVB propellant at ignition, kg: enough for 360 s.
pub const SIVB_PROPELLANT: f64 = SIVB_FLOW * 360.0;

/// The masses of the docked spacecraft at the end of transposition and docking.
pub fn docked_masses() -> Masses {
    let half = RCS_LOADED / 2.0;
    Masses {
        dry: DOCKED_MASS - SPS_LOADED - RCS_LOADED,
        descent: SPS_LOADED,
        ascent: 0.0,
        rcs: [half, half],
    }
}

/// The masses of the S-IVB stack at translunar injection ignition.
pub fn sivb_masses() -> Masses {
    Masses {
        dry: SIVB_MASS - SIVB_PROPELLANT,
        descent: SIVB_PROPELLANT,
        ..Masses::default()
    }
}

/// One SM RCS jet: where it sits and which way it pushes, body axes.
///
/// Quads A (+Z), B (+Y), C (−Z) and D (−Y), jets 1–4, 5–8, 9–12 and 13–16. In each quad: +X,
/// −X, then the two roll jets, pushing across the radius for a positive then a negative roll.
pub fn jet(n: u8) -> (Vec3, Vec3) {
    let quad = usize::from((n.clamp(1, 16) - 1) / 4);
    let radial = [
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, -1.0, 0.0),
    ][quad];
    let at = Vec3::new(QUAD_STATION, 0.0, 0.0) + radial * QUAD_RADIUS;
    let roll = Vec3::new(1.0, 0.0, 0.0).cross(radial);
    let direction = match (n.clamp(1, 16) - 1) % 4 {
        0 => Vec3::new(1.0, 0.0, 0.0),
        1 => Vec3::new(-1.0, 0.0, 0.0),
        2 => roll,
        _ => -roll,
    };
    (at, direction)
}

/// The jets that make a rotation (positive or negative about each axis) or a translation along
/// X, from the computer's or crew's choice: the jet couples of [`jet`]'s table.
pub fn jets_for(rotation: [i8; 3], translation_x: i8) -> Jets {
    let mut jets = Jets::NONE;
    let mut add = |numbers: &[u8]| {
        for &n in numbers {
            jets = jets.with(n);
        }
    };
    match rotation[0].signum() {
        1 => add(&[3, 11]),
        -1 => add(&[4, 12]),
        _ => {}
    }
    match rotation[1].signum() {
        // +X on A and −X on C pitch up.
        1 => add(&[1, 10]),
        -1 => add(&[2, 9]),
        _ => {}
    }
    match rotation[2].signum() {
        // +X on D and −X on B yaw right.
        1 => add(&[13, 6]),
        -1 => add(&[14, 5]),
        _ => {}
    }
    match translation_x.signum() {
        1 => add(&[1, 5, 9, 13]),
        -1 => add(&[2, 6, 10, 14]),
        _ => {}
    }
    jets
}

/// The stage flying.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// The S-IVB stack, its J-2 lit from `ignition` (GET) until cutoff.
    Sivb {
        /// The ground elapsed time of ignition.
        ignition: Duration,
        /// Whether the J-2 burns.
        lit: bool,
    },
    /// Columbia and Eagle docked.
    Docked,
}

/// The S-IVB's pitch programme: the thrust above the local horizontal, rad, `t` seconds after
/// ignition (placeholder, fitted to table 7-II's cutoff; research R3).
pub fn sivb_pitch(t: f64) -> f64 {
    (SIVB_PITCH.0 + SIVB_PITCH.1 * t).to_radians()
}

/// The pitch programme's start and rate, degrees and degrees per second: fitted so that the
/// cutoff is at table 7-II's altitude (173.3 n.mi.) and flight path (6.91°) [SRC-08].
pub const SIVB_PITCH: (f64, f64) = (-5.070_026_844, 0.031_657_537);

/// The thrust direction of the S-IVB at `t` after ignition for `state`: in the orbit plane,
/// [`sivb_pitch`] above the local horizontal, inertial.
pub fn sivb_direction(state: &State, t: f64) -> Vec3 {
    let up = state.position * (1.0 / state.position.norm());
    let normal = state.position.cross(state.velocity);
    let normal = normal * (1.0 / normal.norm());
    let forward = normal.cross(up);
    let p = sivb_pitch(t);
    forward * apollosim_agc::trig::cos(p) + up * apollosim_agc::trig::sin(p)
}

/// The attitude whose body X axis points along `direction`, its Z axis as near `down` as it can
/// be: the attitude for a burn along `direction`, heads up.
pub fn pointing(direction: Vec3, down: Vec3) -> Quat {
    let x = direction * (1.0 / direction.norm());
    let mut z = down - x * down.dot(x);
    if z.norm() < 1e-9 {
        // `down` along the direction: any axis across it will do.
        let other = if x.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        z = other - x * other.dot(x);
    }
    let z = z * (1.0 / z.norm());
    let y = z.cross(x);
    from_axes(x, y, z)
}

/// The rotation from body to inertial whose columns are the body axes `x`, `y`, `z`.
pub fn from_axes(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    let (m00, m11, m22) = (x.x, y.y, z.z);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        Quat::new(0.25 * s, (y.z - z.y) / s, (z.x - x.z) / s, (x.y - y.x) / s)
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        Quat::new((y.z - z.y) / s, 0.25 * s, (y.x + x.y) / s, (z.x + x.z) / s)
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        Quat::new((z.x - x.z) / s, (y.x + x.y) / s, 0.25 * s, (z.y + y.z) / s)
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        Quat::new((x.y - y.x) / s, (z.x + x.z) / s, (z.y + y.z) / s, 0.25 * s)
    };
    q.normalized()
}

/// The spacecraft's own forces: the S-IVB's J-2, or the SPS and the SM RCS, with the torques
/// that turn the docked spacecraft.
#[derive(Clone, Debug, PartialEq)]
pub struct Csm {
    /// The stage flying.
    pub stage: Stage,
    /// Whether the SPS fires.
    pub sps: bool,
    /// The SPS gimbal's pitch and yaw, rad.
    pub gimbal: [f64; 2],
    /// The jets firing.
    pub jets: Jets,
}

impl Csm {
    /// The S-IVB stack, to ignite at `ignition`.
    pub fn sivb(ignition: Duration) -> Self {
        Csm {
            stage: Stage::Sivb {
                ignition,
                lit: false,
            },
            sps: false,
            gimbal: [0.0; 2],
            jets: Jets::NONE,
        }
    }

    /// Columbia and Eagle docked, the SPS off.
    pub fn docked() -> Self {
        Csm {
            stage: Stage::Docked,
            sps: false,
            gimbal: [0.0; 2],
            jets: Jets::NONE,
        }
    }

    /// The SPS thrust direction in body axes for the gimbal: pitch turns it about Y, yaw about
    /// Z, so a positive pitch gimbal pitches the spacecraft down.
    pub fn sps_direction(&self) -> Vec3 {
        gimballed(self.gimbal[0] + SPS_BIAS[0], self.gimbal[1] + SPS_BIAS[1])
    }

    /// The moments of inertia at `mass`, kg m²: table B-1's, in proportion to the mass.
    pub fn inertia(mass: f64) -> Vec3 {
        DOCKED_INERTIA * (mass / DOCKED_MASS)
    }
}

/// The direction of a nozzle at `pitch` and `yaw` (rad), body axes: a positive pitch pushes
/// toward −Z, a positive yaw toward +Y.
pub fn gimballed(pitch: f64, yaw: f64) -> Vec3 {
    let (sp, cp) = (
        apollosim_agc::trig::sin(pitch),
        apollosim_agc::trig::cos(pitch),
    );
    let (sy, cy) = (apollosim_agc::trig::sin(yaw), apollosim_agc::trig::cos(yaw));
    Vec3::new(cp * cy, cp * sy, -sp)
}

impl Model for Csm {
    fn derivative(&self, met: Duration, state: &State) -> Derivative {
        let mass = state.masses.total();
        let mut d = Derivative::default();
        if mass <= 0.0 {
            return d;
        }
        match self.stage {
            Stage::Sivb { ignition, lit } => {
                if lit && state.masses.descent > 0.0 {
                    let t = met.saturating_sub(ignition).as_secs_f64();
                    d.acceleration = sivb_direction(state, t) * (SIVB_THRUST / mass);
                    d.flow.descent = -SIVB_FLOW;
                }
            }
            Stage::Docked => {
                let mut force = Vec3::ZERO;
                let mut torque = Vec3::ZERO;
                if self.sps && state.masses.descent > 0.0 {
                    let f = self.sps_direction() * SPS_THRUST;
                    force = force + f;
                    // The centre of gravity lies on the thrust line of the biased nozzle at zero
                    // gimbal: only the gimbal angle turns the spacecraft.
                    let turning = gimballed(self.gimbal[0], self.gimbal[1]) * SPS_THRUST;
                    torque = torque + Vec3::new(-GIMBAL_ARM, 0.0, 0.0).cross(turning);
                    d.flow.descent = -SPS_FLOW;
                }
                let firing = self.jets.count();
                if firing > 0 && state.masses.rcs_total() > 0.0 {
                    for n in 1..=16 {
                        if self.jets.fires(n) {
                            let (at, direction) = jet(n);
                            let f = direction * JET_THRUST;
                            force = force + f;
                            torque = torque + at.cross(f);
                        }
                    }
                    let each = -JET_FLOW * f64::from(firing) / 2.0;
                    d.flow.rcs = [each, each];
                }
                d.acceleration = state.attitude.rotate(force) * (1.0 / mass);
                d.torque = torque;
                let i = Self::inertia(mass);
                let w = state.rates;
                let momentum = Vec3::new(i.x * w.x, i.y * w.y, i.z * w.z);
                let net = torque - w.cross(momentum);
                d.angular_acceleration = Vec3::new(net.x / i.x, net.y / i.y, net.z / i.z);
            }
        }
        d
    }

    fn advance(&mut self, dt: Duration, _state: &State, commands: &Commands) {
        match commands.engine {
            Engine::On => self.sps = true,
            Engine::Off => self.sps = false,
            Engine::NoCommand => {}
        }
        let most = GIMBAL_RATE * dt.as_secs_f64();
        for (axis, target) in commands.tvc.iter().enumerate() {
            let target = target.clamp(-GIMBAL_LIMIT, GIMBAL_LIMIT);
            let gap = (target - self.gimbal[axis]).clamp(-most, most);
            self.gimbal[axis] += gap;
        }
        self.jets = commands.jets;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::STEP;

    fn docked_state() -> State {
        State {
            masses: docked_masses(),
            ..State::default()
        }
    }

    #[test]
    fn the_docked_masses_add_up_to_table_b1() {
        let m = docked_masses();
        assert!((m.total() - DOCKED_MASS).abs() < 1e-9);
        assert!((DOCKED_MASS / LB - 96_767.5).abs() < 1e-9);
        assert!(m.dry > 0.0 && m.ascent == 0.0);
    }

    #[test]
    fn the_sps_gives_its_rated_thrust_along_its_biased_line() {
        let mut csm = Csm::docked();
        csm.advance(
            STEP,
            &docked_state(),
            &Commands {
                engine: Engine::On,
                ..Commands::default()
            },
        );
        let d = csm.derivative(Duration::ZERO, &docked_state());
        let a = SPS_THRUST / DOCKED_MASS;
        assert!((d.acceleration.norm() - a).abs() < 1e-9);
        // 2.15° up in pitch (toward +Z), 0.95° toward +Y: the nozzle's mechanical bias.
        let line = d.acceleration * (1.0 / a);
        assert!(
            (line.z - 2.15f64.to_radians().sin()).abs() < 1e-6,
            "{line:?}"
        );
        assert!((line.y - 0.95f64.to_radians().sin() * 2.15f64.to_radians().cos()).abs() < 1e-6);
        assert!((d.flow.descent + SPS_FLOW).abs() < 1e-12);
        assert!(d.angular_acceleration.norm() < 1e-12);
        assert!((SPS_THRUST - 91_188.5).abs() < 1.0, "{SPS_THRUST}");
    }

    #[test]
    fn the_gimbal_slews_at_its_rate_to_its_limit_and_pitches_the_spacecraft() {
        let mut csm = Csm::docked();
        let command = Commands {
            engine: Engine::On,
            tvc: [1.0, 0.0],
            ..Commands::default()
        };
        csm.advance(STEP, &docked_state(), &command);
        assert!((csm.gimbal[0] - GIMBAL_RATE * 0.02).abs() < 1e-12);
        for _ in 0..100 {
            csm.advance(STEP, &docked_state(), &command);
        }
        assert!((csm.gimbal[0] - GIMBAL_LIMIT).abs() < 1e-12);
        let d = csm.derivative(Duration::ZERO, &docked_state());
        // A positive pitch gimbal pushes along −Z behind the centre of gravity: pitch down.
        assert!(d.angular_acceleration.y < 0.0);
        assert!(d.angular_acceleration.x.abs() < 1e-12 && d.angular_acceleration.z.abs() < 1e-9);
    }

    #[test]
    fn the_jet_couples_turn_without_pushing_and_x_jets_push() {
        let state = docked_state();
        for (rotation, axis) in [([1, 0, 0], 0), ([0, 1, 0], 1), ([0, 0, 1], 2)] {
            let mut csm = Csm::docked();
            csm.jets = jets_for(rotation, 0);
            let d = csm.derivative(Duration::ZERO, &state);
            assert!(d.acceleration.norm() < 1e-12, "{rotation:?}");
            let w = [
                d.angular_acceleration.x,
                d.angular_acceleration.y,
                d.angular_acceleration.z,
            ];
            for (k, value) in w.into_iter().enumerate() {
                if k == axis {
                    assert!(value > 0.0, "{rotation:?}");
                } else {
                    assert!(value.abs() < 1e-12, "{rotation:?}");
                }
            }
        }
        let mut csm = Csm::docked();
        csm.jets = jets_for([0; 3], 1);
        let d = csm.derivative(Duration::ZERO, &state);
        assert!((d.acceleration.x - 4.0 * JET_THRUST / DOCKED_MASS).abs() < 1e-12);
        assert!(d.angular_acceleration.norm() < 1e-12);
        assert!(d.flow.rcs[0] < 0.0);
        let mut negative = Csm::docked();
        negative.jets = jets_for([-1, -1, -1], -1);
        assert_eq!(negative.jets.count(), 8);
    }

    #[test]
    fn the_sivb_pushes_in_the_orbit_plane_once_lit() {
        let state = State {
            position: Vec3::new(6.6e6, 0.0, 0.0),
            velocity: Vec3::new(0.0, 7_800.0, 0.0),
            masses: sivb_masses(),
            ..State::default()
        };
        let ignition = Duration::from_secs(10);
        let csm = Csm::sivb(ignition);
        assert_eq!(csm.derivative(ignition, &state).acceleration, Vec3::ZERO);
        let lit = Csm {
            stage: Stage::Sivb {
                ignition,
                lit: true,
            },
            ..csm
        };
        let d = lit.derivative(ignition, &state);
        let a = d.acceleration;
        assert!(a.z.abs() < 1e-12);
        let pitch = (a.x / a.norm()).asin();
        assert!((pitch - sivb_pitch(0.0)).abs() < 1e-9);
        assert!((a.norm() - SIVB_THRUST / SIVB_MASS).abs() < 1e-9);
        assert!((sivb_masses().total() - SIVB_MASS).abs() < 1e-9);
    }

    #[test]
    fn pointing_puts_x_on_the_direction_and_z_down() {
        let q = pointing(Vec3::new(0.0, 2.0, 0.0), Vec3::new(-1.0, 0.0, 0.3));
        let x = q.rotate(Vec3::new(1.0, 0.0, 0.0));
        let z = q.rotate(Vec3::new(0.0, 0.0, 1.0));
        assert!((x - Vec3::new(0.0, 1.0, 0.0)).norm() < 1e-12);
        assert!((z - Vec3::new(-1.0, 0.0, 0.3) * (1.0 / 1.09f64.sqrt())).norm() < 1e-12);
        for (a, b, c) in [
            (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), 1),
            (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), 2),
            (Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 0.0, -1.0), 3),
            (Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, -1.0), 4),
        ] {
            let q = pointing(a, b);
            assert!(
                (q.rotate(Vec3::new(1.0, 0.0, 0.0)) - a).norm() < 1e-12,
                "{c}"
            );
            assert!((q.norm() - 1.0).abs() < 1e-12);
        }
    }
}
