//! The Saturn V AS-506 (APS-121): Apollo 11's boost from pad 39A to the Earth parking orbit, as a
//! point mass with its three stages, flown by itself.
//!
//! - **Events** at the times of the Saturn V Flight Evaluation Report's table 2-2 [SRC-51]: the
//!   hold-down release at 0.3 s and lift-off at 0.6 s, the roll and pitch programme from 13.2 s,
//!   the S-IC's inboard cutoff at 135.2 s and outboard cutoff at 161.6 s, separation at 162.3 s,
//!   the S-II's ignition at 164.0 s, the aft interstage at 192.3 s, the tower at 197.9 s, the
//!   iterative guidance from 204.1 s, the S-II's centre cutoff at 460.6 s, its mixture ratio
//!   shift at 498.0 s and its cutoff at 548.2 s, the S-IVB's ignition at 552.2 s; the S-IVB cuts
//!   off by guidance (Apollo 11: 699.3 s).
//! - **Masses** from the report's section 20: 2,899,008 kg at the release, the S-II stack's
//!   658,363 kg at its ignition, the S-IVB stack's 166,571 kg at its ignition; the flows fitted
//!   to them (the S-IC's 1,110,189 kg at the inboard cutoff, the S-II's 213,888 kg at its cutoff).
//! - **Thrust**: the F-1's vacuum thrust less the air's pressure on its nozzle exit, the J-2's
//!   vacuum thrust (less after the S-II's mixture ratio shift).
//! - **Drag**: a cylinder of 10.06 m across with a drag coefficient by Mach number, in the air
//!   turning with the Earth (`atmosphere`).
//! - **Steering**: vertical to 13.2 s, then a pitch programme in the plane of the flight azimuth
//!   (72.058°) arrested at 160 s, held to 204.1 s; then a linear-tangent law (the pitch above the
//!   local horizontal as `atan(a + b·t)`, the yaw out of the target's plane as `c + d·t`) solved
//!   every second by shooting the rest of the burn to the insertion target, frozen in the last
//!   ten seconds; the S-IVB cuts off on the target's speed.
//!
//! Simplifications: no thrust build-up or decay, no engine cant or tower-clearance yaw, no wind;
//! the vehicle points along its thrust (no angle of attack in the drag).

use crate::{
    atmosphere, earth,
    math::{Quat, Vec3},
    state::{Masses, State},
};

/// The hold-down arms' release, GET s [SRC-51 table 2-2].
pub const RELEASE: f64 = 0.3;
/// Lift-off: the umbilical's disconnect, GET s.
pub const LIFTOFF: f64 = 0.6;
/// The roll and pitch programme's start, GET s.
pub const ROLL_START: f64 = 13.2;
/// The roll's end, GET s.
pub const ROLL_END: f64 = 31.1;
/// The S-IC's centre engine cutoff, GET s.
pub const INBOARD_CUTOFF: f64 = 135.2;
/// The pitch programme's arrest, GET s.
pub const TILT_ARREST: f64 = 160.0;
/// The S-IC's outboard engines' cutoff, GET s.
pub const OUTBOARD_CUTOFF: f64 = 161.6;
/// S-IC/S-II separation, GET s.
pub const SEPARATION: f64 = 162.3;
/// The S-II's ignition, GET s.
pub const S2_IGNITION: f64 = 164.0;
/// The S-II's aft interstage jettisoned, GET s.
pub const INTERSTAGE: f64 = 192.3;
/// The launch escape tower jettisoned, GET s.
pub const TOWER: f64 = 197.9;
/// The iterative guidance's start, GET s.
pub const IGM: f64 = 204.1;
/// The S-II's centre engine cutoff, GET s.
pub const S2_CENTRE_CUTOFF: f64 = 460.6;
/// The S-II's mixture ratio shift, GET s.
pub const MIXTURE_SHIFT: f64 = 498.0;
/// The S-II's outboard engines' cutoff, GET s.
pub const S2_CUTOFF: f64 = 548.2;
/// S-II/S-IVB separation, GET s.
pub const S2_SEPARATION: f64 = 549.0;
/// The S-IVB's ignition, GET s.
pub const SIVB_IGNITION: f64 = 552.2;
/// Apollo 11's S-IVB guidance cutoff, GET s.
pub const APOLLO_11_CUTOFF: f64 = 699.3;
/// Insertion: ten seconds after the cutoff [SRC-51 table 4-5].
pub const INSERTION_DELAY: f64 = 10.0;

/// The vehicle at the hold-down release, kg [SRC-51 table 20-1].
const RELEASE_MASS: f64 = 2_899_008.0;
/// The S-II stack at its ignition, kg [SRC-51 table 20-3].
const S2_MASS: f64 = 658_363.0;
/// The S-IVB stack at its ignition, kg [SRC-51 table 20-5].
const SIVB_MASS: f64 = 166_571.0;
/// The aft interstage, kg (the S-II's second plane separation).
const INTERSTAGE_MASS: f64 = 3_650.0;
/// The launch escape tower, kg: the spacecraft's 49,735 kg less its 45,693 [SRC-51 table 20-3].
const TOWER_MASS: f64 = 4_042.0;

/// One F-1's vacuum thrust, N: fitted with the pitch programme to table 4-3's separation state
/// (the F-1's nominal 1,748,000 lbf, 7.78 MN, flies a few hundred ft/s short).
const F1_THRUST: f64 = 7_960_000.0;
/// One F-1's propellant flow, kg/s: table 20-1's masses at the release and the inboard cutoff.
const F1_FLOW: f64 = 2_652.0;
/// One F-1's effective nozzle exit area, m²: its sea-level thrust is the vacuum's less the air's
/// pressure on it (6.8 MN, 1.53 million lbf, at sea level).
const F1_EXIT: f64 = 11.5;
/// One J-2's vacuum thrust on the S-II, N: fitted so that the S-IVB cuts off at Apollo 11's time
/// (the J-2's nominal 230,000 lbf, 1.023 MN).
const S2_THRUST: f64 = 1_030_000.0;
/// One J-2's flow on the S-II, kg/s: fitted to the S-II's ignition and cutoff masses.
const S2_FLOW: f64 = 244.0;
/// The S-II's thrust and flow after the mixture ratio shift, as fractions of before.
const SHIFT: (f64, f64) = (0.81, 0.79);
/// The S-IVB's J-2 thrust, N (table 4-1's 6.73 m/s² at the cutoff on 135,182 kg).
const SIVB_THRUST: f64 = 900_000.0;
/// The S-IVB's flow, kg/s: table 20-5's masses at its ignition and its cutoff.
const SIVB_FLOW: f64 = 213.4;

/// The vehicle's cross-section, m²: 10.06 m across.
const AREA: f64 = std::f64::consts::PI * 5.03 * 5.03;
/// The drag coefficient by Mach number: a placeholder shape (subsonic, a transonic peak, falling
/// supersonic), for a drag loss of a few tens of m/s.
const DRAG: [(f64, f64); 9] = [
    (0.0, 0.21),
    (0.8, 0.22),
    (1.0, 0.32),
    (1.2, 0.36),
    (1.5, 0.32),
    (2.0, 0.27),
    (3.0, 0.21),
    (4.0, 0.18),
    (6.0, 0.17),
];

/// The flight azimuth, degrees east of north [SRC-51].
pub const AZIMUTH: f64 = 72.058;
/// The pad azimuth the roll programme starts from, degrees: the vehicle's body Z axis (ZNB) on
/// the pad [SRC-51].
pub const PAD_AZIMUTH: f64 = 90.0;
/// Pad 39A: geodetic latitude and longitude, degrees [SRC-51].
pub const PAD: (f64, f64) = (28.6084, -80.6041);

/// The pitch programme: the tilt from the vertical at its arrest (degrees) and the exponent of
/// its shape in time, fitted to table 4-3's separation state (36.0 n.mi., 9,100.7 ft/s, 19.02°)
/// and max Q (735 psf).
const TILT: (f64, f64) = (79.0, 1.12);

/// Apollo 11's insertion [SRC-51 table 4-5]: the altitude above the ellipsoid (m), the
/// space-fixed speed (m/s) and flight path angle (degrees).
pub const APOLLO_11_INSERTION: (f64, f64, f64) = (191_100.0, 7_793.1, 0.012);

/// The guidance's step in its predictions, s.
const PREDICTION_STEP: f64 = 2.0;
/// The guidance freezes this long before the predicted cutoff, s.
const FREEZE: f64 = 10.0;

/// A moment of the boost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Lift-off.
    Liftoff,
    /// The roll programme starts.
    Roll,
    /// The roll ends; the pitch goes on.
    RollComplete,
    /// Mach 1.
    Mach1,
    /// Maximum dynamic pressure.
    MaxQ,
    /// The S-IC's centre engine cuts off.
    InboardCutoff,
    /// The S-IC's outboard engines cut off.
    OutboardCutoff,
    /// S-IC/S-II separation.
    Staging,
    /// The S-II lights.
    S2Ignition,
    /// The aft interstage goes.
    Interstage,
    /// The launch escape tower goes.
    Tower,
    /// The iterative guidance starts.
    Guidance,
    /// The S-II's centre engine cuts off.
    S2CentreCutoff,
    /// The S-II's mixture ratio shifts.
    MixtureShift,
    /// The S-II cuts off.
    S2Cutoff,
    /// The S-IVB lights.
    SivbIgnition,
    /// The S-IVB cuts off.
    SivbCutoff,
    /// Earth parking orbit insertion.
    Insertion,
}

impl Event {
    /// Its name, for the cockpit and the log.
    pub fn name(self) -> &'static str {
        match self {
            Event::Liftoff => "LIFT-OFF",
            Event::Roll => "ROLL PROGRAM",
            Event::RollComplete => "ROLL COMPLETE",
            Event::Mach1 => "MACH 1",
            Event::MaxQ => "MAX Q",
            Event::InboardCutoff => "INBOARD CUTOFF",
            Event::OutboardCutoff => "OUTBOARD CUTOFF",
            Event::Staging => "STAGING",
            Event::S2Ignition => "S-II IGNITION",
            Event::Interstage => "SKIRT SEP",
            Event::Tower => "TOWER JETTISON",
            Event::Guidance => "IGM",
            Event::S2CentreCutoff => "S-II CENTRE CUTOFF",
            Event::MixtureShift => "MIXTURE RATIO SHIFT",
            Event::S2Cutoff => "S-II CUTOFF",
            Event::SivbIgnition => "S-IVB IGNITION",
            Event::SivbCutoff => "S-IVB CUTOFF",
            Event::Insertion => "INSERTION",
        }
    }
}

/// The timed events and their GET.
pub const TIMED: [(Event, f64); 15] = [
    (Event::Liftoff, LIFTOFF),
    (Event::Roll, ROLL_START),
    (Event::RollComplete, ROLL_END),
    (Event::InboardCutoff, INBOARD_CUTOFF),
    (Event::OutboardCutoff, OUTBOARD_CUTOFF),
    (Event::Staging, SEPARATION),
    (Event::S2Ignition, S2_IGNITION),
    (Event::Interstage, INTERSTAGE),
    (Event::Tower, TOWER),
    (Event::Guidance, IGM),
    (Event::S2CentreCutoff, S2_CENTRE_CUTOFF),
    (Event::MixtureShift, MIXTURE_SHIFT),
    (Event::S2Cutoff, S2_CUTOFF),
    (Event::Staging, S2_SEPARATION),
    (Event::SivbIgnition, SIVB_IGNITION),
];

/// The stage flying.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// On the pad, held down.
    Pad,
    /// The S-IC.
    SIc,
    /// The S-II.
    SII,
    /// The S-IVB's first burn.
    SIvb,
    /// In orbit, the S-IVB cut off.
    Orbit,
}

impl Stage {
    /// The stage at `t` (GET s) before the cutoff.
    pub fn at(t: f64) -> Stage {
        if t < RELEASE {
            Stage::Pad
        } else if t < SEPARATION {
            Stage::SIc
        } else if t < S2_SEPARATION {
            Stage::SII
        } else {
            Stage::SIvb
        }
    }

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Stage::Pad => "PAD",
            Stage::SIc => "S-IC",
            Stage::SII => "S-II",
            Stage::SIvb => "S-IVB",
            Stage::Orbit => "ORBIT",
        }
    }
}

/// The engines lit at `t` (GET s), before the S-IVB's cutoff.
pub fn engines(t: f64) -> u8 {
    if t < INBOARD_CUTOFF {
        5
    } else if t < OUTBOARD_CUTOFF {
        4
    } else if t < S2_IGNITION {
        0
    } else if t < S2_CENTRE_CUTOFF {
        5
    } else if t < S2_CUTOFF {
        4
    } else if t < SIVB_IGNITION {
        0
    } else {
        1
    }
}

/// The thrust (N) and propellant flow (kg/s) at `t` (GET s) in air of `pressure` (Pa), before
/// the cutoff.
pub fn propulsion(t: f64, pressure: f64) -> (f64, f64) {
    let n = f64::from(engines(t));
    if t < OUTBOARD_CUTOFF {
        (n * (F1_THRUST - pressure * F1_EXIT), n * F1_FLOW)
    } else if t < S2_CUTOFF {
        let (thrust, flow) = if t >= MIXTURE_SHIFT {
            SHIFT
        } else {
            (1.0, 1.0)
        };
        (n * S2_THRUST * thrust, n * S2_FLOW * flow)
    } else {
        (n * SIVB_THRUST, n * SIVB_FLOW)
    }
}

/// The vehicle's mass after the jettisons between `from` and `to` (GET s): the stacks' masses at
/// the separations, the interstage and the tower dropped.
pub fn jettison(from: f64, to: f64, mass: f64) -> f64 {
    let passed = |t: f64| from < t && t <= to;
    let mut m = mass;
    if passed(SEPARATION) {
        m = S2_MASS;
    }
    if passed(INTERSTAGE) {
        m -= INTERSTAGE_MASS;
    }
    if passed(TOWER) {
        m -= TOWER_MASS;
    }
    if passed(S2_SEPARATION) {
        m = SIVB_MASS;
    }
    m
}

/// The masses at GET 0: everything as dry mass but the S-IC's propellant to its cutoff.
pub fn initial_masses() -> Masses {
    let mass = RELEASE_MASS + RELEASE * 5.0 * F1_FLOW;
    Masses {
        dry: mass,
        ..Masses::default()
    }
}

/// The drag coefficient at Mach `mach`.
pub fn drag_coefficient(mach: f64) -> f64 {
    let mut last = DRAG[0];
    for &(m, cd) in &DRAG {
        if mach <= m {
            let k = (mach - last.0) / (m - last.0).max(1e-9);
            return last.1 + (cd - last.1) * k.clamp(0.0, 1.0);
        }
        last = (m, cd);
    }
    last.1
}

/// The velocity relative to the air turning with the Earth, m/s.
pub fn air_velocity(position: Vec3, velocity: Vec3) -> Vec3 {
    velocity - Vec3::new(0.0, 0.0, earth::ROTATION).cross(position)
}

/// The dynamic pressure (Pa) and Mach number at `position` with `velocity`.
pub fn air_data(position: Vec3, velocity: Vec3) -> (f64, f64) {
    let air = atmosphere::at(earth::altitude(position));
    let v = air_velocity(position, velocity).norm();
    (0.5 * air.density * v * v, v / air.sound.max(1.0))
}

/// The drag's acceleration on a vehicle of `mass` (kg), m/s².
pub fn drag(position: Vec3, velocity: Vec3, mass: f64) -> Vec3 {
    let rel = air_velocity(position, velocity);
    let v = rel.norm();
    if v < 1e-6 {
        return Vec3::ZERO;
    }
    let (q, mach) = air_data(position, velocity);
    rel * (-q * drag_coefficient(mach) * AREA / (mass * v))
}

/// Pad 39A's position and velocity at `t` (GET s), turning with the Earth.
pub fn pad(t: f64) -> (Vec3, Vec3) {
    let latitude = earth::geocentric(PAD.0);
    let (up, _, _) = earth::local_axes(latitude.to_radians(), PAD.1.to_radians(), t);
    let position = up * earth::ellipsoid_radius(latitude);
    let velocity = Vec3::new(0.0, 0.0, earth::ROTATION).cross(position);
    (position, velocity)
}

/// The launch frame at lift-off, inertial: the local vertical (normal to the ellipsoid) and the
/// horizontal toward the flight azimuth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Up.
    pub up: Vec3,
    /// Downrange.
    pub downrange: Vec3,
    /// North.
    pub north: Vec3,
    /// East.
    pub east: Vec3,
}

impl Frame {
    /// The frame at lift-off.
    pub fn at_liftoff() -> Frame {
        let (up, east, north) = earth::local_axes(PAD.0.to_radians(), PAD.1.to_radians(), LIFTOFF);
        let a = AZIMUTH.to_radians();
        Frame {
            up,
            downrange: north * a.cos() + east * a.sin(),
            north,
            east,
        }
    }

    /// The horizontal at `azimuth` (degrees east of north).
    pub fn horizontal(&self, azimuth: f64) -> Vec3 {
        let a = azimuth.to_radians();
        self.north * a.cos() + self.east * a.sin()
    }

    /// The body Z axis's azimuth through the roll programme at `t` (GET s): the pad azimuth to
    /// 13.2 s, turning to the flight azimuth by 31.1 s.
    pub fn roll_azimuth(t: f64) -> f64 {
        let u = ((t - ROLL_START) / (ROLL_END - ROLL_START)).clamp(0.0, 1.0);
        PAD_AZIMUTH + (AZIMUTH - PAD_AZIMUTH) * u
    }

    /// The stable member at lift-off as P11 sets the REFSMMAT [SRC-02 `P11.agc`]: X downrange,
    /// Z down, Y completing.
    pub fn platform(&self) -> Quat {
        let x = self.downrange;
        let z = -self.up;
        crate::csm::from_axes(x, z.cross(x), z)
    }
}

/// The pitch programme's tilt from the vertical at `t` (GET s), radians.
pub fn tilt(t: f64) -> f64 {
    let u = ((t - ROLL_START) / (TILT_ARREST - ROLL_START)).clamp(0.0, 1.0);
    TILT.0.to_radians() * u.powf(TILT.1)
}

/// The insertion target: the plane, the radius, the speed and the flight path angle at the
/// cutoff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    /// The orbit's unit normal (the angular momentum's direction).
    pub normal: Vec3,
    /// The radius, m.
    pub radius: f64,
    /// The space-fixed speed, m/s.
    pub speed: f64,
    /// The flight path angle, rad.
    pub gamma: f64,
}

impl Target {
    /// Apollo 11's insertion ([`APOLLO_11_INSERTION`]) in the plane of `normal`, at the
    /// insertion's latitude (32.672°N) for the ellipsoid's radius.
    pub fn apollo_11(normal: Vec3) -> Target {
        let (altitude, speed, gamma) = APOLLO_11_INSERTION;
        Target {
            normal: normal * (1.0 / normal.norm()),
            radius: earth::ellipsoid_radius(earth::geocentric(32.672)) + altitude,
            speed,
            gamma: gamma.to_radians(),
        }
    }
}

/// The linear-tangent guidance's coefficients: the pitch above the local horizontal is
/// `atan(pitch[0] + pitch[1]·τ)`, the yaw toward the target's normal `yaw[0] + yaw[1]·τ`, with
/// τ the time since [`IGM`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guidance {
    /// The pitch's tangent and its rate, 1/s.
    pub pitch: [f64; 2],
    /// The yaw (rad) and its rate (rad/s).
    pub yaw: [f64; 2],
    /// Whether it has been solved once.
    pub solved: bool,
    /// Whether it is frozen for the cutoff.
    pub frozen: bool,
    /// The predicted cutoff, GET s.
    pub cutoff: f64,
}

impl Default for Guidance {
    fn default() -> Self {
        Guidance {
            pitch: [0.45, -0.0012],
            yaw: [0.0, 0.0],
            solved: false,
            frozen: false,
            cutoff: APOLLO_11_CUTOFF,
        }
    }
}

impl Guidance {
    /// The thrust's direction at `t` (GET s) at `position`, toward the target of `normal`.
    pub fn direction(&self, t: f64, position: Vec3, normal: Vec3) -> Vec3 {
        let tau = t - IGM;
        let up = position * (1.0 / position.norm());
        let e = normal.cross(up);
        let e = e * (1.0 / e.norm());
        let side = up.cross(e);
        let p = (self.pitch[0] + self.pitch[1] * tau).atan();
        let psi = self.yaw[0] + self.yaw[1] * tau;
        (e * psi.cos() + side * psi.sin()) * p.cos() + up * p.sin()
    }
}

/// The boost: the steering, the guidance and its target, the events passed.
#[derive(Clone, Debug, PartialEq)]
pub struct Saturn {
    /// The launch frame.
    pub frame: Frame,
    /// The insertion target.
    pub target: Target,
    /// The guidance.
    pub guidance: Guidance,
    /// The direction held from the pitch programme's arrest to the guidance.
    held: Option<Vec3>,
    /// The S-IVB's cutoff, GET s, once it has happened.
    pub cutoff: Option<f64>,
    /// The events passed, with their GET s.
    pub events: Vec<(Event, f64)>,
    /// The highest dynamic pressure so far (Pa) and its GET s.
    pub max_q: (f64, f64),
    /// The guidance last solved, GET s.
    solved_at: f64,
}

impl Saturn {
    /// The Saturn V on the pad, aiming at `target`.
    pub fn new(target: Target) -> Saturn {
        Saturn {
            frame: Frame::at_liftoff(),
            target,
            guidance: Guidance::default(),
            held: None,
            cutoff: None,
            events: Vec::new(),
            max_q: (0.0, 0.0),
            solved_at: f64::NEG_INFINITY,
        }
    }

    /// The state at GET 0: on the pad, pointing up, the body Z axis at the pad azimuth.
    pub fn pad_state(&self) -> State {
        let (position, velocity) = pad(0.0);
        State {
            position,
            velocity,
            attitude: crate::csm::pointing(self.frame.up, self.frame.horizontal(PAD_AZIMUTH)),
            rates: Vec3::ZERO,
            masses: initial_masses(),
        }
    }

    /// The stage flying at `t` (GET s).
    pub fn stage(&self, t: f64) -> Stage {
        if self.cutoff.is_some() {
            Stage::Orbit
        } else {
            Stage::at(t)
        }
    }

    /// Whether an engine burns at `t` (GET s).
    pub fn burning(&self, t: f64) -> bool {
        self.cutoff.is_none() && t >= RELEASE && engines(t) > 0
    }

    /// The thrust's direction at `t` (GET s) at `position`.
    pub fn direction(&self, t: f64, position: Vec3) -> Vec3 {
        if t >= IGM {
            return self.guidance.direction(t, position, self.target.normal);
        }
        if t >= TILT_ARREST
            && let Some(held) = self.held
        {
            return held;
        }
        let theta = tilt(t);
        self.frame.up * theta.cos() + self.frame.downrange * theta.sin()
    }

    /// The acceleration of thrust and drag at `t` (GET s), the thrust along `direction`, and
    /// the flow (kg/s).
    fn forces(t: f64, position: Vec3, velocity: Vec3, mass: f64, direction: Vec3) -> (Vec3, f64) {
        let pressure = atmosphere::at(earth::altitude(position)).pressure;
        let (thrust, flow) = propulsion(t, pressure);
        (
            direction * (thrust / mass) + drag(position, velocity, mass),
            flow,
        )
    }

    /// One RK4 step of `h` from `t` (GET s) of the burn along the steering, under `gravity`.
    fn integrate(
        &self,
        state: &State,
        t: f64,
        h: f64,
        gravity: &dyn Fn(f64, Vec3) -> Vec3,
    ) -> (Vec3, Vec3, f64) {
        let f = |tt: f64, r: Vec3, v: Vec3, m: f64| {
            let (a, flow) = Self::forces(tt, r, v, m, self.direction(tt, r));
            (v, a + gravity(tt, r), -flow)
        };
        let (r0, v0, m0) = (state.position, state.velocity, state.masses.total());
        let (k1r, k1v, k1m) = f(t, r0, v0, m0);
        let (k2r, k2v, k2m) = f(
            t + h / 2.0,
            r0 + k1r * (h / 2.0),
            v0 + k1v * (h / 2.0),
            m0 + k1m * h / 2.0,
        );
        let (k3r, k3v, k3m) = f(
            t + h / 2.0,
            r0 + k2r * (h / 2.0),
            v0 + k2v * (h / 2.0),
            m0 + k2m * h / 2.0,
        );
        let (k4r, k4v, k4m) = f(t + h, r0 + k3r * h, v0 + k3v * h, m0 + k3m * h);
        (
            r0 + (k1r + k2r * 2.0 + k3r * 2.0 + k4r) * (h / 6.0),
            v0 + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (h / 6.0),
            m0 + (k1m + k2m * 2.0 + k3m * 2.0 + k4m) * (h / 6.0),
        )
    }

    /// Advances `state` by `h` from `t` (GET s) under `gravity`: held down before the release,
    /// the burn and the jettisons, the events, the guidance, the attitude along the thrust, the
    /// cutoff within the step at the target's speed (a coast for the rest of it). Returns
    /// whether the S-IVB cut off in this step.
    pub fn step(
        &mut self,
        state: &mut State,
        t: f64,
        h: f64,
        gravity: &dyn Fn(f64, Vec3) -> Vec3,
    ) -> bool {
        let end = t + h;
        if self.cutoff.is_some() {
            return false;
        }
        if end <= RELEASE + 1e-9 {
            let (position, velocity) = pad(end);
            state.position = position;
            state.velocity = velocity;
            self.timed(t, end);
            return false;
        }
        if t >= IGM && !self.guidance.frozen && t - self.solved_at >= 1.0 - 1e-9 {
            self.solve(state, t, gravity);
            self.solved_at = t;
        }
        let before = *state;
        let (r, v, m) = self.integrate(state, t, h, gravity);
        let mut cut = false;
        if end > SIVB_IGNITION && v.norm() >= self.target.speed {
            // The cutoff within the step: the burn to the target's speed, a coast after.
            let (v0, v1) = (before.velocity.norm(), v.norm());
            let fraction = if v1 > v0 {
                ((self.target.speed - v0) / (v1 - v0)).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let burnt = h * fraction;
            let (r1, v1, m1) = self.integrate(&before, t, burnt, gravity);
            let mid = State {
                position: r1,
                velocity: v1,
                masses: Masses {
                    dry: m1,
                    ..Masses::default()
                },
                ..before
            };
            let (r2, v2) = coast(&mid, t + burnt, h - burnt, gravity);
            state.position = r2;
            state.velocity = v2;
            state.masses = mid.masses;
            self.cutoff = Some(t + burnt);
            self.events.push((Event::SivbCutoff, t + burnt));
            cut = true;
        } else {
            state.position = r;
            state.velocity = v;
            state.masses = Masses {
                dry: jettison(t, end, m),
                ..Masses::default()
            };
        }
        if (TILT_ARREST - 1e-9..TILT_ARREST + h).contains(&end) && self.held.is_none() {
            self.held = Some(self.direction(TILT_ARREST - 1e-6, state.position));
        }
        if !cut {
            let direction = self.direction(end, state.position);
            state.attitude =
                crate::csm::pointing(direction, self.down(end, direction, state.position));
            state.rates = Vec3::ZERO;
        }
        self.timed(t, end);
        let (q, mach) = air_data(state.position, state.velocity);
        if q > self.max_q.0 {
            self.max_q = (q, end);
        } else if self.max_q.0 > 10_000.0
            && q < self.max_q.0
            && !self.events.iter().any(|e| e.0 == Event::MaxQ)
        {
            self.events.push((Event::MaxQ, self.max_q.1));
        }
        if mach >= 1.0 && !self.events.iter().any(|e| e.0 == Event::Mach1) {
            self.events.push((Event::Mach1, end));
        }
        cut
    }

    /// The body Z axis's direction for a thrust along `direction` at `t`: through the roll
    /// programme toward its azimuth, then toward the ground across the thrust (the crew heads
    /// down, the body Z axis downrange).
    fn down(&self, t: f64, direction: Vec3, position: Vec3) -> Vec3 {
        if t < ROLL_END {
            return self.frame.horizontal(Frame::roll_azimuth(t));
        }
        let up = position * (1.0 / position.norm());
        let across = -up - direction * (-up).dot(direction);
        if across.norm() < 1e-3 {
            self.frame.downrange
        } else {
            -up
        }
    }

    /// The timed events passed between `from` and `to`.
    fn timed(&mut self, from: f64, to: f64) {
        for &(event, at) in &TIMED {
            if from < at && at <= to + 1e-9 {
                self.events.push((event, at));
            }
        }
    }

    /// Whether `event` has happened.
    pub fn passed(&self, event: Event) -> bool {
        self.events.iter().any(|e| e.0 == event)
    }

    /// The insertion's time, GET s, once the S-IVB has cut off.
    pub fn insertion(&self) -> Option<f64> {
        self.cutoff.map(|c| c + INSERTION_DELAY)
    }

    /// The rest of the burn predicted from `state` at `t` with `guidance`: the state at the
    /// cutoff (position, velocity) and its time, or `None` if it does not reach the speed.
    pub fn predict(
        &self,
        state: &State,
        t: f64,
        guidance: &Guidance,
        gravity: &dyn Fn(f64, Vec3) -> Vec3,
    ) -> Option<(Vec3, Vec3, f64)> {
        let normal = self.target.normal;
        let f = |tt: f64, r: Vec3, v: Vec3, m: f64| {
            let (thrust, flow) = propulsion(tt, 0.0);
            let d = guidance.direction(tt, r, normal);
            (v, d * (thrust / m) + gravity(tt, r), -flow)
        };
        let (mut r, mut v, mut m) = (state.position, state.velocity, state.masses.total());
        let mut tt = t;
        let breaks = [
            S2_CENTRE_CUTOFF,
            MIXTURE_SHIFT,
            S2_CUTOFF,
            S2_SEPARATION,
            SIVB_IGNITION,
        ];
        while tt < 1000.0 {
            let next_break = breaks.iter().copied().find(|&b| b > tt + 1e-9);
            let mut h = PREDICTION_STEP;
            if let Some(b) = next_break {
                h = h.min(b - tt);
            }
            let (k1r, k1v, k1m) = f(tt, r, v, m);
            let (k2r, k2v, k2m) = f(
                tt + h / 2.0,
                r + k1r * (h / 2.0),
                v + k1v * (h / 2.0),
                m + k1m * h / 2.0,
            );
            let (k3r, k3v, k3m) = f(
                tt + h / 2.0,
                r + k2r * (h / 2.0),
                v + k2v * (h / 2.0),
                m + k2m * h / 2.0,
            );
            let (k4r, k4v, k4m) = f(tt + h, r + k3r * h, v + k3v * h, m + k3m * h);
            let r1 = r + (k1r + k2r * 2.0 + k3r * 2.0 + k4r) * (h / 6.0);
            let v1 = v + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (h / 6.0);
            let m1 = jettison(
                tt,
                tt + h,
                m + (k1m + k2m * 2.0 + k3m * 2.0 + k4m) * (h / 6.0),
            );
            if tt + h > SIVB_IGNITION && v1.norm() >= self.target.speed {
                let (s0, s1) = (v.norm(), v1.norm());
                let k = ((self.target.speed - s0) / (s1 - s0).max(1e-9)).clamp(0.0, 1.0);
                return Some((r + (r1 - r) * k, v + (v1 - v) * k, tt + h * k));
            }
            (r, v, m, tt) = (r1, v1, m1, tt + h);
        }
        None
    }

    /// The miss at the cutoff predicted with `guidance`: the radius (km), the radial velocity,
    /// the distance out of the plane (km) and the velocity out of it (m/s).
    fn miss(
        &self,
        state: &State,
        t: f64,
        guidance: &Guidance,
        gravity: &dyn Fn(f64, Vec3) -> Vec3,
    ) -> Option<([f64; 4], f64)> {
        let (r, v, at) = self.predict(state, t, guidance, gravity)?;
        let target = &self.target;
        let radial = r.dot(v) / r.norm();
        Some((
            [
                (r.norm() - target.radius) / 1000.0,
                radial - target.speed * target.gamma.sin(),
                r.dot(target.normal) / 1000.0,
                v.dot(target.normal),
            ],
            at,
        ))
    }

    /// The guidance solved from `state` at `t`: Newton's method on the four coefficients against
    /// the predicted miss (eight iterations the first time, one after), frozen near the cutoff.
    fn solve(&mut self, state: &State, t: f64, gravity: &dyn Fn(f64, Vec3) -> Vec3) {
        let iterations = if self.guidance.solved { 1 } else { 8 };
        let deltas = [1e-3, 1e-5, 1e-3, 1e-5];
        for _ in 0..iterations {
            let g = self.guidance;
            let Some((base, at)) = self.miss(state, t, &g, gravity) else {
                return;
            };
            self.guidance.cutoff = at;
            if at - t < FREEZE {
                self.guidance.frozen = true;
                return;
            }
            let mut jacobian = [[0.0; 4]; 4];
            for (k, delta) in deltas.iter().enumerate() {
                let mut p = g;
                match k {
                    0 => p.pitch[0] += delta,
                    1 => p.pitch[1] += delta,
                    2 => p.yaw[0] += delta,
                    _ => p.yaw[1] += delta,
                }
                let Some((miss, _)) = self.miss(state, t, &p, gravity) else {
                    return;
                };
                for row in 0..4 {
                    jacobian[row][k] = (miss[row] - base[row]) / delta;
                }
            }
            let Some(step) = solve_linear(jacobian, base.map(|x| -x)) else {
                return;
            };
            // Damped against a wild first step.
            let scale = (0.5 / step[0].abs().max(step[2].abs()).max(1e-12)).min(1.0);
            self.guidance.pitch[0] += step[0] * scale;
            self.guidance.pitch[1] += step[1] * scale;
            self.guidance.yaw[0] += step[2] * scale;
            self.guidance.yaw[1] += step[3] * scale;
            self.guidance.solved = true;
        }
    }
}

/// A coast of `h` from `t` under `gravity` alone: position and velocity.
fn coast(state: &State, t: f64, h: f64, gravity: &dyn Fn(f64, Vec3) -> Vec3) -> (Vec3, Vec3) {
    if h <= 0.0 {
        return (state.position, state.velocity);
    }
    let a = |tt: f64, r: Vec3| gravity(tt, r);
    let (r, v) = (state.position, state.velocity);
    let (k1r, k1v) = (v, a(t, r));
    let (k2r, k2v) = (v + k1v * (h / 2.0), a(t + h / 2.0, r + k1r * (h / 2.0)));
    let (k3r, k3v) = (v + k2v * (h / 2.0), a(t + h / 2.0, r + k2r * (h / 2.0)));
    let (k4r, k4v) = (v + k3v * h, a(t + h, r + k3r * h));
    (
        r + (k1r + k2r * 2.0 + k3r * 2.0 + k4r) * (h / 6.0),
        v + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (h / 6.0),
    )
}

/// The solution of the N×N system `a·x = b` by Gaussian elimination with partial pivoting, or
/// `None` if it is singular.
pub(crate) fn solve_linear<const N: usize>(
    mut a: [[f64; N]; N],
    mut b: [f64; N],
) -> Option<[f64; N]> {
    for col in 0..N {
        let pivot = (col..N).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if a[pivot][col].abs() < 1e-14 {
            return None;
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        for row in col + 1..N {
            let k = a[row][col] / a[col][col];
            for c in col..N {
                a[row][c] -= k * a[col][c];
            }
            b[row] -= k * b[col];
        }
    }
    let mut x = [0.0; N];
    for row in (0..N).rev() {
        let s: f64 = (row + 1..N).map(|c| a[row][c] * x[c]).sum();
        x[row] = (b[row] - s) / a[row][row];
    }
    Some(x)
}

#[cfg(test)]
#[path = "saturn_tests.rs"]
mod tests;
