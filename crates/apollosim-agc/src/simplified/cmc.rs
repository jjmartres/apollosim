//! The simplified Command Module Computer (APS-104): the cruise behaviour of Comanche055
//! [SRC-02], re-implemented, behind the [`Agc`] trait.
//!
//! - **Keyboard**:
//!   - V06 and V16 (display, monitor), V21–V25 (load one to three registers), V33 or PRO
//!     (proceed), V34 (terminate), V37 (change program);
//!   - RSET puts out OPR ERR and PROG;
//!   - KEY REL hands the DSKY back to a program's flashing request after the crew used it.
//! - **Navigation**:
//!   - the state vector in stable-member axes, as the ground uplinks it;
//!   - average-G every step from the PIPAs and the Earth's gravity (the Moon's and the Sun's
//!     are left out, as the computer's coasting integration did between uplinks).
//! - **P00**: idle. V16N62 shows the inertial velocity, the altitude rate and the altitude, for
//!   the S-IVB's translunar injection, which Comanche055 had no program to fly (no P15 in its
//!   FCADRMM1 table): Apollo 11's crew watched it in P00 [SRC-41].
//! - **P30**: external ΔV. V06N33 flashes the time of ignition and V06N81 the ΔV in local
//!   vertical axes; either can be loaded with V25. Then V06N42 flashes the apogee, perigee and
//!   ΔVT.
//! - **P40**: the SPS burn.
//!   1. V50N18 flashes the burn attitude; PRO starts the RCS manoeuvre (body X along the ΔV,
//!      heads up).
//!   2. V06N40 counts down; V99N40 flashes at TIG − 5 s. PRO enables the engine, which
//!      ignites at TIG (or at once if TIG has passed).
//!   3. The TVC steers the thrust along the velocity to be gained (VG), and the RCS holds the
//!      roll. The engine is cut off when VG along the thrust is within half a step's ΔV.
//!   4. V16N40 then flashes; PRO shows V16N85, the residual VG in body axes; PRO returns to
//!      P00.
//! - **P47**: V16N83 shows the ΔV gained in body axes since P47 started.
//! - **P52** (APS-112): IMU realign, option 3, on two stars sighted with the sextant
//!   ([`super::p52`]); octal nouns (N06, N25, N70, N71) are loaded without a sign.
//! - **P61–P67** (APS-105): the entry ([`super::entry`]), with Comanche055's displays.
//!   1. P61 (V37E61E): V06N61 flashes the splash target and HEADSUP (−00001 lift up, preloaded;
//!      V25 loads them); PRO: V06N60 (GMAX, VPRED, GAMMAEI); PRO: V06N63 (RTGO, VIO, TTE);
//!      PRO: P62.
//!   2. P62: V50N25 flashes 00041, CM/SM separation; PRO turns the entry DAP on, holding the
//!      attitude (the crew separates); V06N61 flashes again; PRO: V06N22 shows the desired
//!      gimbal angles while the CM turns to the entry attitude (trim, lift per HEADSUP); P63
//!      once within 45° of it (21 s after, if it was not already).
//!   3. P63: V06N64 (G, VI, range to splash); the guidance runs every 2 s; at 0.05 g P64:
//!      V06N74 (ROLLC, VI, G). An up-control solution flashes V16N69 (ROLLC, DL, VL) in P65;
//!      P66 (V06N22) only if the Kepler phase is entered; P67 V06N66 (ROLLC, cross-range and
//!      down-range errors); under 1,000 ft/s V16N67 flashes (range to go, latitude,
//!      longitude); PRO ends the entry in P00.
//!   4. The entry DAP fires the jets of [`jets_for`] every 0.1 s: the attitude held, then the
//!      entry attitude, then the roll toward ROLLC with the pitch and yaw rates damped.
//!
//! Simplifications:
//! - external ΔV guidance only (VG decreased by the ΔV sensed, gravity cancelling out over a
//!   short burn);
//! - no gimbal test, ullage or DSKY blanking at TIG − 35 s;
//! - the DAP is a rate-limited attitude hold with an on/off phase plane on the 16 SM jets of
//!   the simulation's table.

use std::collections::VecDeque;
use std::time::Duration;

use super::conic::{self, Conic, Vector, add, cross, dot, norm, scale, sub, unit};
use super::entry::{self, Reentry};
use super::navigation::{Matrix, body_to_stable};
use super::p52::{self, P52};
use crate::Agc;
use crate::dsky::{Digit, Display, Input, Light, Pair, Register, Sign};
use crate::io::{Commands, Engine, Jets, Sensors};
use crate::reference::{Base, Component, Format, Noun, Program, Reference, Verb};

#[path = "p11.rs"]
mod p11;

/// The Earth's gravitational parameter, m³/s² (WGS 84).
pub const MU_EARTH: f64 = 3.986_004_418e14;

/// The Moon's gravitational parameter, m³/s² [SRC-02 MUM, 4.9027780 E8 m³/cs²] (APS-122).
pub const MU_MOON: f64 = 4.902_778_0e12;
/// The Moon's mean radius, m: the altitudes N42 and N62 show in lunar orbit (APS-122).
pub const MOON_RADIUS: f64 = 1_737_400.0;

/// The body the navigation is centred on, as MOONFLAG tells the flight program [SRC-02]
/// (APS-122).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Primary {
    /// The Earth's sphere of influence.
    #[default]
    Earth,
    /// The Moon's.
    Moon,
}

impl Primary {
    /// The gravitational parameter, m³/s².
    pub fn mu(self) -> f64 {
        match self {
            Primary::Earth => MU_EARTH,
            Primary::Moon => MU_MOON,
        }
    }

    /// The radius the altitudes are measured from, m.
    pub fn radius(self) -> f64 {
        match self {
            Primary::Earth => EARTH_RADIUS,
            Primary::Moon => MOON_RADIUS,
        }
    }
}

/// The Earth's J2 and equatorial radius (WGS 84), for the entry's navigation.
const J2: f64 = 1.082_63e-3;
const J2_RADIUS: f64 = 6_378_137.0;

/// J2's pull at `r` (m) about the unit `pole`, m/s².
fn j2(r: Vector, pole: Vector) -> Vector {
    let n = norm(r);
    let z = dot(r, pole) / n;
    let k = -1.5 * J2 * MU_EARTH * J2_RADIUS * J2_RADIUS / n.powi(4);
    add(
        scale(r, k * (1.0 - 5.0 * z * z) / n),
        scale(pole, 2.0 * k * z),
    )
}
/// The radius altitudes are counted from, m [SRC-01 `CONTROLLED_CONSTANTS` RSUBE].
pub const EARTH_RADIUS: f64 = 6_378_166.0;
/// One PIPA pulse of the CM's IMU, 5.85 cm/s, m/s [SRC-02 `SERVICER207.agc` KPIP1].
const PULSE: f64 = 0.0585;
const FT: f64 = 0.3048;
const NM: f64 = 1852.0;

/// The SPS thrust the computer assumes, N [SRC-02 FENG].
pub const SPS_THRUST: f64 = 20_500.0 * 4.448_221_615_260_5;
/// The SPS gimbal arm, m (the simulation's, research R4).
pub const GIMBAL_ARM: f64 = (1038.0 - 833.0) * 0.0254;
/// The SPS thrust line's mechanical bias, pitch and yaw, rad, thrust on [SRC-02 `P40-P47`
/// PBIAS, YBIAS: −2.15° and +0.95°]: P40 points the nozzle, not the X axis, along VG.
pub const SPS_BIAS: [f64; 2] = [
    -2.15 * std::f64::consts::PI / 180.0,
    0.95 * std::f64::consts::PI / 180.0,
];
/// The docked moments of inertia at the docked mass, kg m² [SRC-08 table B-1].
pub const DOCKED_INERTIA: [f64; 3] = [77_290.0, 721_590.0, 725_330.0];
/// The docked mass the inertia goes with, kg [SRC-08 table B-1].
pub const DOCKED_MASS: f64 = 43_893.3;
/// The manoeuvre rate, rad/s (0.5°/s).
pub const MANEUVER_RATE: f64 = 0.5 * std::f64::consts::PI / 180.0;
/// The rate deadband, rad/s.
const RATE_DEADBAND: f64 = 0.02 * std::f64::consts::PI / 180.0;
/// The attitude deadband, rad: 0.2°, narrower than the DAP data's 0.5° (V48 R1 = 21102) since
/// the simplified P40 does not steer a short burn as Comanche055's does not either, and its
/// pointing is the burn's.
const ATTITUDE_DEADBAND: f64 = 0.2 * std::f64::consts::PI / 180.0;
/// The rate deadband inside the attitude deadband, rad/s.
const HOLD_RATE_DEADBAND: f64 = 0.1 * std::f64::consts::PI / 180.0;
/// The attitude the manoeuvre ends within, rad (1°).
pub const MANEUVER_DONE: f64 = std::f64::consts::PI / 180.0;
/// Steps over which the body rates are measured (0.2 s).
const RATE_WINDOW: usize = 10;

/// A program's request on the DSKY: a verb and a noun, flashing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Request {
    verb: u8,
    noun: u8,
}

/// What the crew is keying.
#[derive(Clone, Debug, Default, PartialEq)]
enum Entry {
    /// Nothing.
    #[default]
    Idle,
    /// The verb's digits.
    Verb(Vec<u8>),
    /// The noun's digits.
    Noun(Vec<u8>),
    /// A program number after V37 ENTR.
    Program(Vec<u8>),
    /// Register `k` of a load: the sign and the digits so far.
    Load {
        /// The noun loaded.
        noun: u8,
        /// The registers to load, in order.
        registers: Vec<usize>,
        /// The register being keyed.
        k: usize,
        /// Its sign.
        sign: Option<i32>,
        /// Its digits.
        digits: Vec<u8>,
    },
}

/// The navigation state, stable-member axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nav {
    /// Position, m.
    pub position: Vector,
    /// Velocity, m/s.
    pub velocity: Vector,
}

/// An external ΔV target, as P30 takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    /// Time of ignition, computer clock.
    pub tig: Duration,
    /// ΔV in local vertical axes at TIG, m/s.
    pub dv: Vector,
}

/// The P40 burn's progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// V50N18 flashing, waiting for PRO.
    Attitude,
    /// Manoeuvring and counting down.
    Countdown,
    /// V99N40 flashing: engine enable requested.
    Enable,
    /// Enabled, waiting for TIG.
    Armed,
    /// The SPS burns.
    Burning,
    /// Cut off: V16N40, then V16N85.
    Done,
}

/// A P40 burn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burn {
    /// The target.
    pub target: Target,
    /// The velocity to be gained, stable-member axes, m/s.
    pub vg: Vector,
    /// The ΔV accumulated since ignition, m/s.
    pub accumulated: f64,
    /// Its progress.
    pub phase: Phase,
    /// Ignition, computer clock.
    pub ignition: Option<Duration>,
    /// Cutoff, computer clock.
    pub cutoff: Option<Duration>,
    /// The thrust direction held through the burn, stable-member axes: VG's at ignition. A
    /// short burn is not steered, as Comanche055's impulsive burns are not [SRC-02 `P40-P47`
    /// DOSTRULL].
    pub axis: Option<Vector>,
}

/// The simplified Command Module Computer.
#[derive(Clone, Debug)]
pub struct Cmc {
    /// The computer clock (ground elapsed time once uplinked).
    pub clock: Duration,
    /// The major mode.
    pub program: u8,
    /// The navigation state, once uplinked.
    pub nav: Option<Nav>,
    /// The spacecraft's mass, kg (pad-loaded, N47).
    pub mass: f64,
    /// P30's target.
    pub target: Option<Target>,
    /// P40's burn.
    pub burn: Option<Burn>,
    /// The last burn flown, for the record.
    pub last_burn: Option<Burn>,
    /// P47's ΔV, body axes, m/s.
    pub p47: Vector,
    display: Display,
    entry: Entry,
    request: Option<Request>,
    /// The crew's own display: verb, noun, and whether it is a monitor (V16).
    shown: Option<(u8, u8)>,
    /// The attitude to hold or turn to, body axes in stable-member axes (columns).
    attitude: Option<Matrix>,
    /// The last attitudes, for the rates.
    attitudes: VecDeque<Matrix>,
    /// The latest body-to-stable matrix and body rates.
    body: Matrix,
    rates: Vector,
    /// The latest ΔV sensed over a step, stable-member axes.
    dv: Vector,
    /// Values loaded into nouns this computer does not use otherwise.
    loads: [[i32; 3]; 100],
    /// REFSMMAT: the stable member's axes in the reference frame, one per row (APS-112).
    pub refsmmat: Matrix,
    /// P52, while it runs.
    pub p52: Option<P52>,
    /// Hold the attitude read at the next step.
    hold_next: bool,
    /// The entry's pad loads (APS-105): LADPAD, LODPAD, ALFAPAD, EMSALT, LAT(SPL), LNG(SPL).
    pub entry_pad: entry::Pad,
    /// P61–P67, while they run (APS-105).
    pub reentry: Option<Reentry>,
    /// The body the state vector is centred on (APS-122).
    pub primary: Primary,
    /// The pad's radius, m, from P11 on (APS-121): the launch's altitudes count from it.
    pad_radius: Option<f64>,
    /// R30 (V82) shows V16N44 (APS-121).
    r30: bool,
    /// When P11's and R30's displays are next recomputed, and their last registers (N62, N44).
    cycle_at: Option<Duration>,
    cycled: [Option<[Register; 3]>; 2],
}

impl Default for Cmc {
    fn default() -> Self {
        let mut display = Display::default();
        display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
        Cmc {
            clock: Duration::ZERO,
            program: 0,
            nav: None,
            mass: DOCKED_MASS,
            target: None,
            burn: None,
            last_burn: None,
            p47: [0.0; 3],
            display,
            entry: Entry::Idle,
            request: None,
            shown: None,
            attitude: None,
            attitudes: VecDeque::new(),
            body: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            rates: [0.0; 3],
            dv: [0.0; 3],
            loads: [[0; 3]; 100],
            refsmmat: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            p52: None,
            hold_next: false,
            entry_pad: entry::Pad::apollo11(),
            reentry: None,
            primary: Primary::Earth,
            pad_radius: None,
            r30: false,
            cycle_at: None,
            cycled: [None; 2],
        }
    }
}

/// `m` times `v`.
fn apply(m: &Matrix, v: Vector) -> Vector {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// `m` transposed times `v`.
fn apply_t(m: &Matrix, v: Vector) -> Vector {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}

/// `a` times `b`.
fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

/// `m` transposed.
fn transpose(m: &Matrix) -> Matrix {
    columns(m[0], m[1], m[2])
}

/// The nozzle's axes in body axes: the first the SPS thrust line with its mechanical bias.
fn nozzle() -> Matrix {
    use crate::trig::{cos, sin};
    let (p, y) = (SPS_BIAS[0], SPS_BIAS[1]);
    pointing([cos(p) * cos(y), cos(p) * sin(y), -sin(p)], [0.0, 0.0, 1.0])
}

/// Column `k` of `m`.
fn column(m: &Matrix, k: usize) -> Vector {
    [m[0][k], m[1][k], m[2][k]]
}

/// The matrix whose columns are `x`, `y`, `z`.
fn columns(x: Vector, y: Vector, z: Vector) -> Matrix {
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

/// The velocity to be gained at ignition for an external ΔV `dv` (stable-member axes) at the
/// state `position`, `velocity` (relative to the primary body) of a spacecraft of `mass` kg:
/// the ΔV's part in the orbit plane turned forward by half the arc the burn sweeps, the arc
/// being the angular rate times the burn time at full thrust, `mass·|ΔV| / F`; the part across
/// kept [SRC-02 `P40-P47.agc` S40.1: "UNIT(VP X UP)SIN(THETAT/2) IN VGTIG"]. A finite burn
/// held on it ends near the impulsive burn's orbit.
pub fn vg_at_ignition(dv: Vector, position: Vector, velocity: Vector, mass: f64) -> Vector {
    let h = cross(velocity, position);
    let up = unit(h);
    let r2 = dot(position, position);
    let theta = norm(h) / r2 * mass * norm(dv) / SPS_THRUST;
    let across = scale(up, dot(dv, up));
    let in_plane = sub(dv, across);
    let size = norm(in_plane);
    if size == 0.0 {
        return dv;
    }
    let half = theta / 2.0;
    let turned = add(
        scale(unit(in_plane), crate::trig::cos(half)),
        scale(unit(cross(in_plane, up)), crate::trig::sin(half)),
    );
    add(scale(turned, size), across)
}

/// The local vertical axes at `nav`: forward, opposite the angular momentum, down.
pub fn local_vertical(nav: &Nav) -> (Vector, Vector, Vector) {
    let z = scale(unit(nav.position), -1.0);
    let y = scale(unit(cross(nav.position, nav.velocity)), -1.0);
    let x = cross(y, z);
    (x, y, z)
}

/// The attitude with body X along `direction` and body Z as near `down` as it can be.
pub fn pointing(direction: Vector, down: Vector) -> Matrix {
    let x = unit(direction);
    let mut z = sub(down, scale(x, dot(down, x)));
    if norm(z) < 1e-9 {
        let other = if x[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        z = sub(other, scale(x, dot(other, x)));
    }
    let z = unit(z);
    columns(x, cross(z, x), z)
}

/// The gimbal angles (outer, inner, middle) of the body-to-stable matrix `m`, radians.
pub fn gimbal_angles(m: &Matrix) -> (f64, f64, f64) {
    use crate::trig::atan2;
    let (x, y, z) = (column(m, 0), column(m, 1), column(m, 2));
    let outer = atan2(-z[1], y[1]);
    let inner = atan2(-x[2], x[0]);
    let middle = atan2(x[1], (x[0] * x[0] + x[2] * x[2]).sqrt());
    (outer, inner, middle)
}

/// The number a two-digit field shows, if both digits are lit.
fn pair_value(pair: Pair) -> Option<u8> {
    Some(pair.0[0].value()? * 10 + pair.0[1].value()?)
}

/// Degrees on [0, 360).
fn degrees360(radians: f64) -> f64 {
    radians.to_degrees().rem_euclid(360.0)
}

/// `value` in octal on a register, no sign.
fn octal(value: u32) -> Register {
    let mut digits = [Digit::BLANK; 5];
    let mut rest = value;
    for digit in digits.iter_mut().rev() {
        *digit = Digit::new((rest % 8) as u8).unwrap_or(Digit::BLANK);
        rest /= 8;
    }
    Register {
        sign: Sign::Blank,
        digits,
    }
}

/// Whether `noun` is shown and loaded in octal.
fn octal_noun(noun: u8) -> bool {
    matches!(noun, 6 | 25 | 70 | 71)
}

/// `value` rounded on a register, saturating at ±99999.
fn register(value: f64) -> Register {
    let v = value.round().clamp(-99_999.0, 99_999.0) as i32;
    Register::from_value(v).unwrap_or(Register::BLANK)
}

/// Minutes and seconds on a register as XXbYY, saturating at 59b59, with its sign.
fn minutes_seconds(seconds: f64) -> Register {
    let total = seconds.abs().round().min(59.0 * 60.0 + 59.0) as u32;
    let (m, s) = (total / 60, total % 60);
    let d = |n: u32| Digit::new((n % 10) as u8).unwrap_or(Digit::BLANK);
    Register {
        sign: if seconds < 0.0 {
            Sign::Minus
        } else {
            Sign::Plus
        },
        digits: [d(m / 10), d(m), Digit::BLANK, d(s / 10), d(s)],
    }
}

impl Cmc {
    /// A computer with the spacecraft's `mass` loaded, kg.
    pub fn new(mass: f64) -> Self {
        Cmc {
            mass,
            ..Self::default()
        }
    }

    /// The ground's uplink: the state vector (stable-member axes) at the computer clock `clock`,
    /// which the computer clock is set to.
    pub fn uplink(&mut self, clock: Duration, position: Vector, velocity: Vector) {
        self.uplink_about(clock, position, velocity, Primary::Earth);
    }

    /// The ground's uplink of a state vector centred on `primary` (APS-122): in lunar orbit
    /// the computer navigates about the Moon.
    pub fn uplink_about(
        &mut self,
        clock: Duration,
        position: Vector,
        velocity: Vector,
        primary: Primary,
    ) {
        self.clock = clock;
        self.primary = primary;
        self.nav = Some(Nav { position, velocity });
    }

    /// The computer's state vector coasted on its primary body to `to` (computer clock).
    pub fn coasted(&self, to: Duration) -> Option<Nav> {
        let nav = self.nav?;
        let dt = to.as_secs_f64() - self.clock.as_secs_f64();
        let c = conic::kepler_about(
            Conic {
                position: nav.position,
                velocity: nav.velocity,
            },
            dt,
            self.primary.mu(),
        );
        Some(Nav {
            position: c.position,
            velocity: c.velocity,
        })
    }

    /// The target's ΔV turned into stable-member axes at TIG.
    pub fn target_dv(&self, target: &Target) -> Option<Vector> {
        let at = self.coasted(target.tig)?;
        let (x, y, z) = local_vertical(&at);
        Some(add(
            add(scale(x, target.dv[0]), scale(y, target.dv[1])),
            scale(z, target.dv[2]),
        ))
    }

    /// Holds the attitude the IMU reads next, unless a burn is under way or coming: the
    /// spacecraft was turned outside the simulation (APS-112).
    pub fn hold_new_attitude(&mut self) {
        if self.burn.is_none_or(|b| b.phase == Phase::Done) {
            self.burn = None;
            self.hold_next = true;
        }
    }

    /// The body-to-stable matrix from the last CDU reading.
    pub fn body(&self) -> Matrix {
        self.body
    }

    /// The body rates measured, rad/s.
    pub fn rates(&self) -> Vector {
        self.rates
    }

    /// The attitude the DAP holds or turns to.
    pub fn attitude_target(&self) -> Option<Matrix> {
        self.attitude
    }

    // ---- Entry (APS-105) --------------------------------------------------------------

    /// What the entry programs read: the clock, the state vector, the CDUs' attitude and rates,
    /// the REFSMMAT and the last step's ΔV.
    fn entry_context(&self, dt: f64) -> entry::Context {
        entry::Context {
            get: self.clock.as_secs_f64(),
            dt,
            nav: self.nav.map(|n| (n.position, n.velocity)),
            body: self.body,
            rates: self.rates,
            refsmmat: self.refsmmat,
            dv: self.dv,
        }
    }

    /// The entry programs end; with them the entry DAP, which leaves no attitude to hold.
    fn end_entry(&mut self) {
        if self.reentry.take().is_some_and(|e| e.dap_on) {
            self.attitude = None;
        }
    }

    /// The present position's geodetic latitude and longitude, degrees.
    fn latitude_longitude(&self) -> Option<(f64, f64)> {
        let n = self.nav?;
        let position = apply_t(&self.refsmmat, n.position);
        Some(entry::latitude_longitude(
            position,
            self.clock.as_secs_f64(),
        ))
    }

    /// The registers of the entry nouns.
    fn entry_noun(&self, noun: u8) -> Option<[Register; 3]> {
        let e = self.reentry.as_ref()?;
        let g = e.guidance.as_ref();
        let rollc = register(degrees360(e.rollc()) * 100.0);
        let nm = |rad: f64| register(rad * entry::NM_PER_RAD * 10.0);
        Some(match noun {
            22 => {
                let (outer, inner, middle) = gimbal_angles(&e.entry_attitude?);
                [
                    register(degrees360(outer) * 100.0),
                    register(degrees360(inner) * 100.0),
                    register(degrees360(middle) * 100.0),
                ]
            }
            60 => {
                let p = e.predictions?;
                [
                    register(p.gmax * 100.0),
                    register(p.vpred),
                    register(p.gammaei * 100.0),
                ]
            }
            61 => [
                register(e.pad.target.latitude.to_degrees() * 100.0),
                register(e.pad.target.longitude.to_degrees() * 100.0),
                register(f64::from(e.pad.headsup)),
            ],
            63 => {
                let p = e.predictions?;
                [
                    register(p.rtgo * 10.0),
                    register(p.vio),
                    minutes_seconds(self.clock.as_secs_f64() - p.ems_at),
                ]
            }
            64 => {
                let g = g?;
                [register(g.g() * 100.0), register(g.v), nm(g.rtgon67)]
            }
            74 => {
                let g = g?;
                [rollc, register(g.v), register(g.g() * 100.0)]
            }
            69 => {
                let g = g?;
                [rollc, register(g.q7 / entry::G * 100.0), register(g.vl)]
            }
            66 => {
                let g = g?;
                [
                    rollc,
                    nm(crate::trig::asin(g.latang.clamp(-1.0, 1.0))),
                    register(g.dnrngerr * 10.0),
                ]
            }
            67 => {
                let g = g?;
                let (lat, lon) = self.latitude_longitude()?;
                [nm(g.rtgon67), register(lat * 100.0), register(lon * 100.0)]
            }
            _ => return None,
        })
    }

    // ---- Keyboard ----------------------------------------------------------------------

    fn press(&mut self, input: Input) {
        let code = match input {
            Input::Pro => {
                self.proceed();
                return;
            }
            Input::Keycode(code) => code,
        };
        match code {
            0o21 => self.entry = Entry::Verb(Vec::new()),
            0o37 => self.entry = Entry::Noun(Vec::new()),
            0o22 => {
                self.display.set_light(Light::OprErr, false);
                self.display.set_light(Light::Prog, false);
            }
            0o31 => {
                // KEY REL: back to the program's request.
                self.shown = None;
                self.entry = Entry::Idle;
                self.display.set_light(Light::KeyRel, false);
            }
            0o36 => {
                if let Entry::Load { digits, sign, .. } = &mut self.entry {
                    digits.clear();
                    *sign = None;
                }
            }
            0o34 => self.enter(),
            0o32 | 0o33 => {
                if let Entry::Load { sign, digits, .. } = &mut self.entry
                    && digits.is_empty()
                {
                    *sign = Some(if code == 0o32 { 1 } else { -1 });
                } else {
                    self.error();
                }
            }
            _ => {
                let digit = if code == 0o20 { 0 } else { code };
                if digit > 9 {
                    return;
                }
                match &mut self.entry {
                    Entry::Verb(d) | Entry::Noun(d) | Entry::Program(d) if d.len() < 2 => {
                        d.push(digit);
                    }
                    Entry::Load { digits, .. } if digits.len() < 5 => digits.push(digit),
                    _ => self.error(),
                }
            }
        }
        self.show_entry();
    }

    fn error(&mut self) {
        self.display.set_light(Light::OprErr, true);
    }

    fn number(digits: &[u8]) -> Option<u8> {
        match digits {
            [a, b] => Some(a * 10 + b),
            _ => None,
        }
    }

    /// The verb and noun keyed so far, shown as they are keyed.
    fn show_entry(&mut self) {
        let pair = |d: &[u8]| {
            let digit = |k: usize| {
                d.get(k)
                    .and_then(|&n| Digit::new(n))
                    .unwrap_or(Digit::BLANK)
            };
            Pair([digit(0), digit(1)])
        };
        match &self.entry {
            Entry::Verb(d) => {
                self.display.verb = pair(d);
                self.display.flashing = false;
            }
            Entry::Noun(d) => self.display.noun = pair(d),
            Entry::Program(d) => self.display.noun = pair(d),
            Entry::Load {
                k, sign, digits, ..
            } => {
                let mut r = Register::BLANK;
                r.sign = match sign {
                    Some(1) => Sign::Plus,
                    Some(_) => Sign::Minus,
                    None => Sign::Blank,
                };
                for (i, &d) in digits.iter().enumerate() {
                    r.digits[i] = Digit::new(d).unwrap_or(Digit::BLANK);
                }
                self.display.r[*k] = r;
            }
            Entry::Idle => {}
        }
    }

    fn enter(&mut self) {
        match std::mem::take(&mut self.entry) {
            Entry::Verb(d) => {
                let verb = Self::number(&d);
                let noun = pair_value(self.display.noun);
                if let Some(verb) = verb {
                    self.verb(verb, noun);
                } else {
                    self.error();
                }
            }
            Entry::Noun(d) => {
                let verb = pair_value(self.display.verb);
                let noun = Self::number(&d);
                if let Some(verb) = verb {
                    self.verb(verb, noun);
                } else {
                    self.error();
                }
            }
            Entry::Program(d) => match Self::number(&d) {
                Some(p) => self.start(p),
                None => self.error(),
            },
            Entry::Load {
                noun,
                registers,
                k,
                sign,
                digits,
            } => {
                let octal_value = octal_noun(noun).then(|| {
                    digits
                        .iter()
                        .try_fold(0i32, |v, &d| (d < 8).then_some(v * 8 + i32::from(d)))
                });
                let sign = if octal_value.is_some() { Some(1) } else { sign };
                let Some(sign) = sign.filter(|_| octal_value != Some(None)) else {
                    self.error();
                    self.entry = Entry::Load {
                        noun,
                        registers,
                        k,
                        sign: None,
                        digits,
                    };
                    return;
                };
                let value = match octal_value {
                    Some(v) => v.unwrap_or(0),
                    None => digits.iter().fold(0, |v, &d| v * 10 + i32::from(d)) * sign,
                };
                let index = registers.iter().position(|&r| r == k).unwrap_or(0);
                self.store(noun, k, value);
                if let Some(&next) = registers.get(index + 1) {
                    self.entry = Entry::Load {
                        noun,
                        registers,
                        k: next,
                        sign: None,
                        digits: Vec::new(),
                    };
                    self.display.r[next] = Register::BLANK;
                } else {
                    self.shown = None;
                    self.display.set_light(Light::KeyRel, false);
                }
            }
            Entry::Idle => {
                if self.shown.is_none()
                    && let Some(p) = &mut self.p52
                {
                    match p.enter() {
                        p52::Outcome::Done => {}
                        p52::Outcome::Refused => self.error(),
                        p52::Outcome::Ended => {
                            self.p52 = None;
                            self.p00();
                        }
                    }
                }
            }
        }
    }

    /// A verb keyed with ENTR, on `noun`.
    fn verb(&mut self, verb: u8, noun: Option<u8>) {
        match verb {
            6 | 16 => match noun {
                Some(n) if self.noun_values(n).is_some() => {
                    self.shown = Some((verb, n));
                    if self.request.is_some() {
                        self.display.set_light(Light::KeyRel, true);
                    }
                }
                _ => self.error(),
            },
            21..=25 => {
                let Some(n) = noun else {
                    self.error();
                    return;
                };
                let registers = match verb {
                    21 => vec![0],
                    22 => vec![1],
                    23 => vec![2],
                    24 => vec![0, 1],
                    _ => vec![0, 1, 2],
                };
                let first = registers[0];
                self.display.verb = Pair::number(verb).unwrap_or(Pair::BLANK);
                self.display.flashing = true;
                self.display.r[first] = Register::BLANK;
                self.entry = Entry::Load {
                    noun: n,
                    registers,
                    k: first,
                    sign: None,
                    digits: Vec::new(),
                };
                self.shown = Some((verb, n));
            }
            33 => self.proceed(),
            34 => self.terminate(),
            75 => self.backup_liftoff(),
            82 => self.v82(),
            37 => {
                self.display.verb = Pair::number(37).unwrap_or(Pair::BLANK);
                self.display.noun = Pair::BLANK;
                self.display.flashing = true;
                self.entry = Entry::Program(Vec::new());
            }
            _ => self.error(),
        }
    }

    /// A loaded register `k` of `noun`, in the noun's units.
    fn store(&mut self, noun: u8, k: usize, value: i32) {
        let v = f64::from(value);
        match noun {
            33 => {
                let mut t = self.target.unwrap_or(Target {
                    tig: self.clock,
                    dv: [0.0; 3],
                });
                let s = t.tig.as_secs_f64();
                let (h, m, sec) = ((s / 3600.0).floor(), (s / 60.0).floor() % 60.0, s % 60.0);
                let (h, m, sec) = match k {
                    0 => (v, m, sec),
                    1 => (h, v, sec),
                    _ => (h, m, v / 100.0),
                };
                t.tig = Duration::from_secs_f64((h * 3600.0 + m * 60.0 + sec).max(0.0));
                self.target = Some(t);
            }
            81 => {
                let mut t = self.target.unwrap_or(Target {
                    tig: self.clock,
                    dv: [0.0; 3],
                });
                t.dv[k] = v / 10.0 * FT;
                self.target = Some(t);
            }
            47 => {
                if k == 0 {
                    self.mass = v * 0.453_592_37;
                }
            }
            6 if k == 1 && self.p52.is_some() => {
                if let Some(p) = &mut self.p52 {
                    p.option = u8::try_from(value).unwrap_or(0);
                }
            }
            61 if self.reentry.is_some() => {
                let pad = &mut self.entry_pad;
                match k {
                    0 => pad.target.latitude = (v / 100.0).to_radians(),
                    1 => pad.target.longitude = (v / 100.0).to_radians(),
                    _ => pad.headsup = if value < 0 { -1 } else { 1 },
                }
                let pad = *pad;
                if let Some(e) = &mut self.reentry {
                    e.pad.target = pad.target;
                    e.pad.headsup = pad.headsup;
                }
            }
            70 | 71 if k == 0 && self.p52.is_some() => {
                if let Some(p) = &mut self.p52 {
                    p.load_code(u8::try_from(value).unwrap_or(0));
                }
            }
            n => self.loads[usize::from(n % 100)][k] = value,
        }
    }

    // ---- Programs ----------------------------------------------------------------------

    fn start(&mut self, program: u8) {
        self.display.flashing = false;
        self.request = None;
        self.shown = None;
        if self.reentry.is_some() {
            self.end_entry();
        }
        match program {
            0 => self.p00(),
            61 => {
                if self.nav.is_none() {
                    self.error();
                    return;
                }
                self.p00();
                self.program = 61;
                let ctx = self.entry_context(0.0);
                self.reentry = Some(Reentry::p61(&self.entry_pad, &ctx));
            }
            62 => {
                self.p00();
                self.program = 62;
                self.reentry = Some(Reentry::p62(&self.entry_pad));
            }
            30 => {
                self.program = 30;
                self.request(6, 33);
            }
            40 => {
                let Some(target) = self.target else {
                    self.error();
                    return;
                };
                let (Some(dv), Some(at)) = (self.target_dv(&target), self.coasted(target.tig))
                else {
                    self.error();
                    return;
                };
                let vg = vg_at_ignition(dv, at.position, at.velocity, self.mass);
                self.program = 40;
                self.burn = Some(Burn {
                    target,
                    vg,
                    accumulated: 0.0,
                    phase: Phase::Attitude,
                    ignition: None,
                    cutoff: None,
                    axis: None,
                });
                self.request(50, 18);
            }
            47 => {
                self.program = 47;
                self.p47 = [0.0; 3];
                self.shown = Some((16, 83));
            }
            52 => {
                self.p00();
                self.program = 52;
                self.p52 = Some(P52::default());
            }
            _ => {
                self.error();
                return;
            }
        }
        self.display.prog = Pair::number(self.program).unwrap_or(Pair::BLANK);
    }

    fn p00(&mut self) {
        self.program = 0;
        self.p52 = None;
        if self.reentry.is_some() {
            self.end_entry();
        }
        self.request = None;
        if self.burn.is_some_and(|b| b.phase != Phase::Burning) {
            self.burn = None;
        }
        self.display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
    }

    fn request(&mut self, verb: u8, noun: u8) {
        self.request = Some(Request { verb, noun });
    }

    fn terminate(&mut self) {
        self.r30 = false;
        if self.burn.is_some_and(|b| b.phase == Phase::Burning) {
            self.cutoff();
        }
        self.burn = None;
        self.shown = None;
        self.p00();
    }

    fn proceed(&mut self) {
        if std::mem::take(&mut self.r30) {
            return;
        }
        if self.reentry.is_some() {
            if self.shown.is_some() {
                self.error();
                return;
            }
            let ctx = self.entry_context(0.0);
            if let Some(e) = &mut self.reentry
                && e.proceed(&ctx) == entry::Outcome::Ended
            {
                self.p00();
            }
            if let Some(e) = &self.reentry {
                self.program = e.program;
                self.display.prog = Pair::number(self.program).unwrap_or(Pair::BLANK);
            }
            return;
        }
        if let Some(p) = &mut self.p52 {
            if self.shown.is_some() {
                self.error();
            } else if p.proceed(&self.refsmmat) == p52::Outcome::Refused {
                self.display.set_light(Light::OprErr, true);
            }
            return;
        }
        let Some(request) = self.request else {
            return;
        };
        if self.shown.is_some() {
            // The crew holds the DSKY: KEY REL first.
            self.error();
            return;
        }
        match (self.program, request.noun) {
            (30, 33) => self.request(6, 81),
            (30, 81) => self.request(6, 42),
            (30, 42) => self.p00(),
            (40, 18) => {
                if let Some(burn) = &mut self.burn {
                    burn.phase = Phase::Countdown;
                    let down = self
                        .nav
                        .map_or([0.0, 0.0, 1.0], |n| scale(unit(n.position), -1.0));
                    // The nozzle along VG [SRC-02 `P40-P47` S40.2,3].
                    let along = pointing(burn.vg, down);
                    self.attitude = Some(product(&along, &transpose(&nozzle())));
                }
                self.request = None;
                self.shown = Some((6, 40));
            }
            (40, 40) => {
                if let Some(burn) = &mut self.burn {
                    match burn.phase {
                        Phase::Enable => {
                            burn.phase = Phase::Armed;
                            self.request = None;
                            self.shown = Some((6, 40));
                        }
                        Phase::Done => self.request(16, 85),
                        _ => {}
                    }
                }
            }
            (40, 85) => {
                self.last_burn = self.burn.take();
                self.p00();
            }
            _ => {}
        }
    }

    fn cutoff(&mut self) {
        if let Some(burn) = &mut self.burn {
            burn.phase = Phase::Done;
            burn.cutoff = Some(self.clock);
            self.last_burn = Some(*burn);
        }
        self.request(16, 40);
        self.shown = None;
    }

    /// The registers of `noun`, as the display shows them; `None` for a noun this computer
    /// does not have.
    fn noun_values(&self, noun: u8) -> Option<[Register; 3]> {
        let nav = self.nav;
        Some(match noun {
            18 => {
                let m = self.attitude.unwrap_or(self.body);
                let (outer, inner, middle) = gimbal_angles(&m);
                [
                    register(degrees360(outer) * 100.0),
                    register(degrees360(inner) * 100.0),
                    register(degrees360(middle) * 100.0),
                ]
            }
            33 => {
                let s = self.target.map_or(0.0, |t| t.tig.as_secs_f64());
                [
                    register((s / 3600.0).floor()),
                    register((s / 60.0).floor() % 60.0),
                    register(((s % 60.0) * 100.0).floor()),
                ]
            }
            40 => {
                let b = self.burn.or(self.last_burn)?;
                let tfi = self.clock.as_secs_f64() - b.target.tig.as_secs_f64();
                let tfi = b
                    .ignition
                    .map_or(tfi, |i| self.clock.as_secs_f64() - i.as_secs_f64());
                [
                    minutes_seconds(tfi),
                    register(norm(b.vg) / FT * 10.0),
                    register(b.accumulated / FT * 10.0),
                ]
            }
            42 => {
                let t = self.target?;
                let at = self.coasted(t.tig)?;
                let dv = self.target_dv(&t)?;
                let (apo, peri) = conic::apsides_about(
                    Conic {
                        position: at.position,
                        velocity: add(at.velocity, dv),
                    },
                    self.primary.mu(),
                );
                let radius = self.primary.radius();
                let altitude = |r: f64| {
                    if r.is_finite() {
                        ((r - radius) / NM * 10.0).min(99_999.0)
                    } else {
                        99_999.0
                    }
                };
                [
                    register(altitude(apo)),
                    register(altitude(peri)),
                    register(norm(t.dv) / FT * 10.0),
                ]
            }
            44 => self.n44()?,
            62 => {
                let n = nav?;
                let r = norm(n.position);
                [
                    register(norm(n.velocity) / FT),
                    register(dot(n.position, n.velocity) / r / FT),
                    register((r - self.primary.radius()) / NM * 10.0),
                ]
            }
            81 => {
                let dv = self.target.map_or([0.0; 3], |t| t.dv);
                [
                    register(dv[0] / FT * 10.0),
                    register(dv[1] / FT * 10.0),
                    register(dv[2] / FT * 10.0),
                ]
            }
            83 => [
                register(self.p47[0] / FT * 10.0),
                register(self.p47[1] / FT * 10.0),
                register(self.p47[2] / FT * 10.0),
            ],
            85 => {
                let b = self.burn.or(self.last_burn)?;
                let body = apply_t(&self.body, b.vg);
                [
                    register(body[0] / FT * 10.0),
                    register(body[1] / FT * 10.0),
                    register(body[2] / FT * 10.0),
                ]
            }
            5 => {
                let p = self.p52?;
                [
                    register(p.difference.to_degrees() * 100.0),
                    Register::BLANK,
                    Register::BLANK,
                ]
            }
            6 if self.p52.is_some() => {
                let p = self.p52?;
                [octal(1), octal(u32::from(p.option)), Register::BLANK]
            }
            25 if self.reentry.is_some() => [
                octal(entry::SEPARATION_CHECKLIST),
                Register::BLANK,
                Register::BLANK,
            ],
            22 | 60 | 61 | 63 | 64 | 66 | 67 | 69 | 74 if self.reentry.is_some() => {
                self.entry_noun(noun)?
            }
            25 if self.p52.is_some() => {
                let p = self.p52?;
                [octal(p.checklist()), Register::BLANK, Register::BLANK]
            }
            70 | 71 if self.p52.is_some() => {
                let p = self.p52?;
                [octal(u32::from(p.code())), Register::BLANK, Register::BLANK]
            }
            92 => {
                let p = self.p52?;
                [
                    register(degrees360(p.wanted[0]) * 100.0),
                    register(p.wanted[1].to_degrees() * 1000.0),
                    Register::BLANK,
                ]
            }
            93 => {
                let p = self.p52?;
                let t = p.torquing.map(|a| register(a.to_degrees() * 1000.0));
                [t[0], t[1], t[2]]
            }
            47 => [
                register(self.mass / 0.453_592_37),
                register(0.0),
                Register::BLANK,
            ],
            n if n < 100 => {
                let l = self.loads[usize::from(n)];
                [
                    register(l[0].into()),
                    register(l[1].into()),
                    register(l[2].into()),
                ]
            }
            _ => return None,
        })
    }

    /// The display after the step: the crew's own display, else the program's request.
    fn refresh(&mut self) {
        if !matches!(self.entry, Entry::Idle) {
            return;
        }
        let own = self
            .p52
            .map(|p| p.request())
            .or_else(|| self.reentry.as_ref().map(Reentry::request));
        let own = own.or(if self.r30 {
            Some((16, 44, true))
        } else if self.program == 11 && self.request.is_none() {
            Some((6, 62, false))
        } else {
            None
        });
        let (verb, noun, flashing) = match (self.shown, self.request, own) {
            (Some((v, n)), _, _) => (v, n, false),
            (None, _, Some(r)) => r,
            (None, Some(r), None) => (r.verb, r.noun, true),
            (None, None, None) => {
                self.display.flashing = false;
                return;
            }
        };
        self.display.verb = Pair::number(verb).unwrap_or(Pair::BLANK);
        self.display.noun = Pair::number(noun).unwrap_or(Pair::BLANK);
        self.display.flashing = flashing;
        if verb == 51 {
            // Please mark: no noun, no registers.
            self.display.noun = Pair::BLANK;
            self.display.r = [Register::BLANK; 3];
            return;
        }
        if let Some(r) = self.cycled(noun).or_else(|| self.noun_values(noun)) {
            self.display.r = r;
        }
    }

    // ---- Navigation, guidance and control -----------------------------------------------

    fn navigate(&mut self, dt: f64, sensors: &Sensors) {
        let pipa = sensors.imu.pipa;
        let dv = [
            f64::from(pipa[0]) * PULSE,
            f64::from(pipa[1]) * PULSE,
            f64::from(pipa[2]) * PULSE,
        ];
        self.dv = dv;
        // The entry's average-G carries J2, as Comanche055's does (CALCGRAV); the pole is the
        // stable member's image of the reference Z.
        let pole = self.reentry.is_some().then(|| {
            [
                self.refsmmat[0][2],
                self.refsmmat[1][2],
                self.refsmmat[2][2],
            ]
        });
        let mu = self.primary.mu();
        if let Some(nav) = &mut self.nav {
            let g = |r: Vector| {
                let point = scale(r, -mu / norm(r).powi(3));
                match pole {
                    Some(p) => add(point, j2(r, p)),
                    None => point,
                }
            };
            let g0 = g(nav.position);
            let half = scale(add(dv, scale(g0, dt)), 0.5);
            let position = add(nav.position, scale(add(nav.velocity, half), dt));
            let g1 = g(position);
            nav.velocity = add(add(nav.velocity, dv), scale(add(g0, g1), 0.5 * dt));
            nav.position = position;
        }
        if self.program == 47 {
            let body = apply_t(&self.body, dv);
            self.p47 = add(self.p47, body);
        }
    }

    fn sense_attitude(&mut self, sensors: &Sensors, dt: f64) {
        self.body = body_to_stable(&sensors.imu.cdu);
        self.attitudes.push_back(self.body);
        if self.attitudes.len() > RATE_WINDOW + 1 {
            self.attitudes.pop_front();
        }
        if let Some(old) = self.attitudes.front()
            && self.attitudes.len() > 1
        {
            let span = dt * (self.attitudes.len() - 1) as f64;
            // R = oldᵀ·body: the turn over the window, in body axes.
            let r = |i: usize, j: usize| dot(column(old, i), column(&self.body, j));
            self.rates = [
                (r(2, 1) - r(1, 2)) / (2.0 * span),
                (r(0, 2) - r(2, 0)) / (2.0 * span),
                (r(1, 0) - r(0, 1)) / (2.0 * span),
            ];
        }
    }

    /// The attitude error to `target`, body axes, rad: half the sum of the cross products of
    /// the present and wanted axes.
    fn attitude_error(&self, target: &Matrix) -> Vector {
        let mut e = [0.0; 3];
        for k in 0..3 {
            e = add(e, cross(column(&self.body, k), column(target, k)));
        }
        apply_t(&self.body, scale(e, 0.5))
    }

    /// The RCS: rate commands toward the held attitude, jets on a rate deadband.
    fn rcs(&self, roll_only: bool) -> Jets {
        let Some(target) = self.attitude else {
            return Jets::NONE;
        };
        let e = self.attitude_error(&target);
        let mut rotation = [0i8; 3];
        for axis in 0..3 {
            if roll_only && axis > 0 {
                continue;
            }
            // Inside the attitude deadband the DAP lets the spacecraft drift, slowly.
            let (wanted, band) = if e[axis].abs() < ATTITUDE_DEADBAND {
                (0.0, HOLD_RATE_DEADBAND)
            } else {
                (
                    (e[axis] * 0.2).clamp(-MANEUVER_RATE, MANEUVER_RATE),
                    RATE_DEADBAND,
                )
            };
            let gap = wanted - self.rates[axis];
            if gap > band {
                rotation[axis] = 1;
            } else if gap < -band {
                rotation[axis] = -1;
            }
        }
        jets_for(rotation)
    }

    /// The TVC gimbal command holding the thrust on `axis`, rad (pitch, yaw).
    fn tvc(&self, axis: Vector) -> [f64; 2] {
        let d = apply_t(&nozzle(), apply_t(&self.body, unit(axis)));
        let scale_inertia = self.mass / DOCKED_MASS;
        let torque = SPS_THRUST * GIMBAL_ARM;
        let (kp, kd) = (1.0, 1.4);
        // Pitch: X toward +Z needs a negative pitch; a positive gimbal pitches down.
        let alpha_pitch = kp * (-d[2]) - kd * self.rates[1];
        let alpha_yaw = kp * d[1] - kd * self.rates[2];
        let limit = 6f64.to_radians();
        [
            (-alpha_pitch * DOCKED_INERTIA[1] * scale_inertia / torque).clamp(-limit, limit),
            (-alpha_yaw * DOCKED_INERTIA[2] * scale_inertia / torque).clamp(-limit, limit),
        ]
    }

    fn guide(&mut self) -> (Engine, [f64; 2]) {
        let clock = self.clock;
        let Some(burn) = &mut self.burn else {
            return (Engine::Off, [0.0; 2]);
        };
        let tig = burn.target.tig;
        match burn.phase {
            Phase::Countdown if clock + Duration::from_secs(5) >= tig => {
                burn.phase = Phase::Enable;
                self.request = Some(Request { verb: 99, noun: 40 });
                self.shown = None;
            }
            Phase::Armed if clock >= tig => {
                burn.phase = Phase::Burning;
                burn.ignition = Some(clock);
                burn.axis = Some(unit(burn.vg));
            }
            Phase::Burning => {
                let sensed = self.dv;
                burn.vg = sub(burn.vg, sensed);
                let thrust_axis = apply(&self.body, column(&nozzle(), 0));
                // Along the thrust: the pulses' rounding cancels out, where their norms add up.
                burn.accumulated += dot(sensed, thrust_axis);
                let along = dot(burn.vg, thrust_axis);
                // Cut off when what is left is within half a step's ΔV.
                if along <= norm(sensed) * 0.5 || along < 0.0 {
                    self.cutoff();
                    return (Engine::Off, [0.0; 2]);
                }
                let axis = burn.axis.unwrap_or(burn.vg);
                return (Engine::On, self.tvc(axis));
            }
            _ => {}
        }
        (Engine::Off, [0.0; 2])
    }

    /// What the DSKY shows.
    pub fn dsky(&self) -> &Display {
        &self.display
    }
}

/// The SM jets for a rotation, on the simulation's jet table: quads A (+Z), B (+Y), C (−Z), D
/// (−Y), jets 1–4, 5–8, 9–12, 13–16, in each +X, −X, +roll, −roll.
pub fn jets_for(rotation: [i8; 3]) -> Jets {
    let mut jets = Jets::NONE;
    let mut add = |numbers: [u8; 2]| {
        for n in numbers {
            jets = jets.with(n);
        }
    };
    match rotation[0].signum() {
        1 => add([3, 11]),
        -1 => add([4, 12]),
        _ => {}
    }
    match rotation[1].signum() {
        1 => add([1, 10]),
        -1 => add([2, 9]),
        _ => {}
    }
    match rotation[2].signum() {
        1 => add([13, 6]),
        -1 => add([14, 5]),
        _ => {}
    }
    jets
}

impl Agc for Cmc {
    fn key(&mut self, input: Input) {
        self.press(input);
        self.refresh();
    }

    fn display(&self) -> &Display {
        &self.display
    }

    fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
        self.clock += dt;
        let h = dt.as_secs_f64();
        if std::mem::take(&mut self.hold_next) {
            // The old attitudes are another spacecraft's: no rates from them.
            self.attitudes.clear();
            self.sense_attitude(sensors, h);
            self.rates = [0.0; 3];
            self.attitude = Some(self.body);
        } else {
            self.sense_attitude(sensors, h);
        }
        self.navigate(h, sensors);
        self.launch_step(sensors);
        let (engine, tvc) = self.guide();
        let burning = engine == Engine::On;
        let entry_jets = if self.reentry.is_some() {
            let ctx = self.entry_context(h);
            let jets = self.reentry.as_mut().and_then(|e| e.step(&ctx));
            if let Some(e) = &self.reentry {
                self.program = e.program;
                self.display.prog = Pair::number(self.program).unwrap_or(Pair::BLANK);
            }
            jets
        } else {
            None
        };
        let jets = match entry_jets {
            Some(rotation) => jets_for(rotation),
            None => self.rcs(burning),
        };
        let (body, refsmmat) = (self.body, self.refsmmat);
        let (optics, gyro) = self.p52.as_mut().map_or(([0.0; 2], [0.0; 3]), |p| {
            p.step(h, &sensors.optics, &body, &refsmmat)
        });
        self.refresh();
        Commands {
            engine,
            jets,
            tvc,
            optics,
            gyro,
            ..Commands::default()
        }
    }

    fn reference(&self) -> Reference {
        REFERENCE
    }
}

/// The verbs, nouns and programs of this computer: Comanche055's, those it implements.
pub const REFERENCE: Reference = Reference {
    verbs: &[
        Verb {
            number: 1,
            name: "DISPLAY OCTAL R1",
        },
        Verb {
            number: 4,
            name: "DISPLAY OCTAL R1, R2",
        },
        Verb {
            number: 6,
            name: "DISPLAY DECIMAL",
        },
        Verb {
            number: 16,
            name: "MONITOR DECIMAL",
        },
        Verb {
            number: 21,
            name: "LOAD R1",
        },
        Verb {
            number: 22,
            name: "LOAD R2",
        },
        Verb {
            number: 23,
            name: "LOAD R3",
        },
        Verb {
            number: 24,
            name: "LOAD R1, R2",
        },
        Verb {
            number: 25,
            name: "LOAD R1, R2, R3",
        },
        Verb {
            number: 33,
            name: "PROCEED",
        },
        Verb {
            number: 34,
            name: "TERMINATE",
        },
        Verb {
            number: 37,
            name: "CHANGE PROGRAM",
        },
        Verb {
            number: 50,
            name: "PLEASE PERFORM",
        },
        Verb {
            number: 51,
            name: "PLEASE MARK",
        },
        Verb {
            number: 75,
            name: "BACKUP LIFTOFF",
        },
        Verb {
            number: 82,
            name: "REQUEST ORBIT PARAM DISPLAY (R30)",
        },
        Verb {
            number: 99,
            name: "ENGINE ENABLE",
        },
    ],
    nouns: &[
        Noun {
            number: 5,
            name: "ANGULAR DIFFERENCE",
            components: [
                Component {
                    name: "STAR ANGLE DIFFERENCE",
                    format: Format::Degrees,
                },
                Component {
                    name: "",
                    format: Format::Degrees,
                },
                Component {
                    name: "",
                    format: Format::Degrees,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 6,
            name: "OPTION CODE",
            components: [
                Component {
                    name: "OPTION CODE",
                    format: Format::Octal,
                },
                Component {
                    name: "OPTION",
                    format: Format::Octal,
                },
                Component {
                    name: "",
                    format: Format::Octal,
                },
            ],
            base: Base::Octal,
            loadable: true,
        },
        Noun {
            number: 18,
            name: "AUTO MANEUVER BALL ANGLES",
            components: [
                Component {
                    name: "OGA",
                    format: Format::Degrees,
                },
                Component {
                    name: "IGA",
                    format: Format::Degrees,
                },
                Component {
                    name: "MGA",
                    format: Format::Degrees,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 22,
            name: "NEW ICDU ANGLES",
            components: [
                Component {
                    name: "OGA",
                    format: Format::Degrees,
                },
                Component {
                    name: "IGA",
                    format: Format::Degrees,
                },
                Component {
                    name: "MGA",
                    format: Format::Degrees,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 25,
            name: "CHECKLIST",
            components: [
                Component {
                    name: "CHECKLIST CODE",
                    format: Format::Octal,
                },
                Component {
                    name: "",
                    format: Format::Octal,
                },
                Component {
                    name: "",
                    format: Format::Octal,
                },
            ],
            base: Base::Octal,
            loadable: false,
        },
        Noun {
            number: 33,
            name: "TIME OF IGNITION",
            components: [
                Component {
                    name: "HOURS",
                    format: Format::Hours,
                },
                Component {
                    name: "MINUTES",
                    format: Format::Minutes,
                },
                Component {
                    name: "SECONDS",
                    format: Format::Centiseconds,
                },
            ],
            base: Base::Decimal,
            loadable: true,
        },
        Noun {
            number: 40,
            name: "TFI, VG, DELTA V",
            components: [
                Component {
                    name: "TIME FROM IGNITION",
                    format: Format::MinSec,
                },
                Component {
                    name: "VG",
                    format: Format::Vel3,
                },
                Component {
                    name: "DELTA V ACCUMULATED",
                    format: Format::Vel3,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 42,
            name: "HAPO, HPER, DELTA V",
            components: [
                Component {
                    name: "APOGEE",
                    format: Format::Pos7,
                },
                Component {
                    name: "PERIGEE",
                    format: Format::Pos7,
                },
                Component {
                    name: "DELTA V",
                    format: Format::Vel3,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 44,
            name: "HAPO, HPER, TFF",
            components: [
                Component {
                    name: "APOGEE",
                    format: Format::Pos7,
                },
                Component {
                    name: "PERIGEE",
                    format: Format::Pos7,
                },
                Component {
                    name: "TIME OF FREE FALL",
                    format: Format::MinSec,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 47,
            name: "CSM WEIGHT",
            components: [
                Component {
                    name: "CSM WEIGHT, LB",
                    format: Format::CompAlt,
                },
                Component {
                    name: "LM WEIGHT, LB",
                    format: Format::CompAlt,
                },
                Component {
                    name: "",
                    format: Format::CompAlt,
                },
            ],
            base: Base::Decimal,
            loadable: true,
        },
        Noun {
            number: 60,
            name: "GMAX, VPRED, GAMMA EI",
            components: [
                Component {
                    name: "GMAX, G",
                    format: Format::Degrees,
                },
                Component {
                    name: "VPRED",
                    format: Format::Vel2,
                },
                Component {
                    name: "GAMMA EI",
                    format: Format::Degrees,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 61,
            name: "IMPACT LAT, LONG, HEADS UP/DN",
            components: [
                Component {
                    name: "LATITUDE",
                    format: Format::Degrees,
                },
                Component {
                    name: "LONGITUDE",
                    format: Format::Degrees,
                },
                Component {
                    name: "HEADS UP/DN",
                    format: Format::CompAlt,
                },
            ],
            base: Base::Decimal,
            loadable: true,
        },
        Noun {
            number: 62,
            name: "VI, HDOT, H",
            components: [
                Component {
                    name: "INERTIAL VELOCITY",
                    format: Format::Vel2,
                },
                Component {
                    name: "ALTITUDE RATE",
                    format: Format::Vel2,
                },
                Component {
                    name: "ALTITUDE",
                    format: Format::Pos7,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 63,
            name: "RTGO EMS, VIO, TFE",
            components: [
                Component {
                    name: "RANGE TO GO",
                    format: Format::Pos7,
                },
                Component {
                    name: "VIO",
                    format: Format::Vel2,
                },
                Component {
                    name: "TIME FROM EMS",
                    format: Format::MinSec,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 64,
            name: "DRAG, VI, RANGE TO SPLASH",
            components: [
                Component {
                    name: "DRAG, G",
                    format: Format::Degrees,
                },
                Component {
                    name: "INERTIAL VELOCITY",
                    format: Format::Vel2,
                },
                Component {
                    name: "RANGE TO SPLASH",
                    format: Format::Pos7,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 66,
            name: "ROLLC, CROSS RANGE, DOWN RANGE",
            components: [
                Component {
                    name: "ROLL COMMAND",
                    format: Format::Degrees,
                },
                Component {
                    name: "CROSS RANGE ERROR",
                    format: Format::Pos7,
                },
                Component {
                    name: "DOWN RANGE ERROR",
                    format: Format::Pos7,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 67,
            name: "RTGO, LAT, LONG",
            components: [
                Component {
                    name: "RANGE TO TARGET",
                    format: Format::Pos7,
                },
                Component {
                    name: "LATITUDE",
                    format: Format::Degrees,
                },
                Component {
                    name: "LONGITUDE",
                    format: Format::Degrees,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 69,
            name: "ROLLC, Q7, VL",
            components: [
                Component {
                    name: "ROLL COMMAND",
                    format: Format::Degrees,
                },
                Component {
                    name: "DL (Q7), G",
                    format: Format::Degrees,
                },
                Component {
                    name: "VL",
                    format: Format::Vel2,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 70,
            name: "STAR CODE",
            components: [
                Component {
                    name: "STAR CODE",
                    format: Format::Octal,
                },
                Component {
                    name: "",
                    format: Format::Octal,
                },
                Component {
                    name: "",
                    format: Format::Octal,
                },
            ],
            base: Base::Octal,
            loadable: true,
        },
        Noun {
            number: 71,
            name: "STAR CODE MARKED",
            components: [
                Component {
                    name: "STAR CODE",
                    format: Format::Octal,
                },
                Component {
                    name: "",
                    format: Format::Octal,
                },
                Component {
                    name: "",
                    format: Format::Octal,
                },
            ],
            base: Base::Octal,
            loadable: true,
        },
        Noun {
            number: 74,
            name: "ROLLC, VI, DRAG",
            components: [
                Component {
                    name: "ROLL COMMAND",
                    format: Format::Degrees,
                },
                Component {
                    name: "INERTIAL VELOCITY",
                    format: Format::Vel2,
                },
                Component {
                    name: "DRAG, G",
                    format: Format::Degrees,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 81,
            name: "DELTA V (LV)",
            components: [
                Component {
                    name: "DELTA V X",
                    format: Format::Vel3,
                },
                Component {
                    name: "DELTA V Y",
                    format: Format::Vel3,
                },
                Component {
                    name: "DELTA V Z",
                    format: Format::Vel3,
                },
            ],
            base: Base::Decimal,
            loadable: true,
        },
        Noun {
            number: 83,
            name: "DELTA V (BODY)",
            components: [
                Component {
                    name: "DELTA V X",
                    format: Format::Vel3,
                },
                Component {
                    name: "DELTA V Y",
                    format: Format::Vel3,
                },
                Component {
                    name: "DELTA V Z",
                    format: Format::Vel3,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 85,
            name: "VG (BODY)",
            components: [
                Component {
                    name: "VG X",
                    format: Format::Vel3,
                },
                Component {
                    name: "VG Y",
                    format: Format::Vel3,
                },
                Component {
                    name: "VG Z",
                    format: Format::Vel3,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 92,
            name: "NEW OPTICS ANGLES",
            components: [
                Component {
                    name: "SHAFT",
                    format: Format::Degrees,
                },
                Component {
                    name: "TRUNNION",
                    format: Format::FineDegrees,
                },
                Component {
                    name: "",
                    format: Format::Degrees,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
        Noun {
            number: 93,
            name: "DELTA GYRO ANGLES",
            components: [
                Component {
                    name: "X",
                    format: Format::FineDegrees,
                },
                Component {
                    name: "Y",
                    format: Format::FineDegrees,
                },
                Component {
                    name: "Z",
                    format: Format::FineDegrees,
                },
            ],
            base: Base::Decimal,
            loadable: false,
        },
    ],
    programs: &[
        Program {
            number: 0,
            name: "CMC IDLING",
        },
        Program {
            number: 2,
            name: "GYROCOMPASSING",
        },
        Program {
            number: 11,
            name: "EARTH ORBIT INSERTION MONITOR",
        },
        Program {
            number: 30,
            name: "EXTERNAL DELTA V",
        },
        Program {
            number: 40,
            name: "SPS THRUSTING",
        },
        Program {
            number: 47,
            name: "THRUST MONITOR",
        },
        Program {
            number: 52,
            name: "IMU REALIGN",
        },
        Program {
            number: 61,
            name: "ENTRY - PREPARATION",
        },
        Program {
            number: 62,
            name: "ENTRY - CM/SM SEPARATION AND PREENTRY MANEUVER",
        },
        Program {
            number: 63,
            name: "ENTRY - INITIALIZATION",
        },
        Program {
            number: 64,
            name: "ENTRY - POST 0.05 G",
        },
        Program {
            number: 65,
            name: "ENTRY - UP CONTROL",
        },
        Program {
            number: 66,
            name: "ENTRY - BALLISTIC",
        },
        Program {
            number: 67,
            name: "ENTRY - FINAL PHASE",
        },
    ],
};

#[cfg(test)]
#[path = "cmc_tests.rs"]
mod tests;
