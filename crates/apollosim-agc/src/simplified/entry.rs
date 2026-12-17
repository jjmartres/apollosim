//! Entry guidance, the entry autopilot and P61–P67 of the simplified CMC (APS-105): a condensed
//! port of Comanche055's [SRC-02 `REENTRY_CONTROL.agc`, `ENTRY_LEXICON.agc`, `P61-P67.agc`,
//! `CM_ENTRY_DIGITAL_AUTOPILOT.agc`].
//!
//! **Guidance** ([`Guidance`]), every two seconds from P63:
//! 1. TARGETNG: the range to the splash target on the turning Earth (the target led by the time
//!    to go while the velocity is inertial), the cross-range (LATANG), the drag from the PIPAs.
//! 2. The phase GOTOADDR points to:
//!    - INITROLL (P63, P64): the lift up or down per HEADSUP until 0.05 g; then the lift held
//!      until the drag reaches KAT, the constant drag controller at D0 until ṙ > −VRCONTRL;
//!    - HUNTEST (P64): the range predicted for an exit at L/D LEWD (Kepler arc, up and down
//!      phases, final phase) against the range to go, accepted within 25 n.mi.; LEWD iterated
//!      by secant; constant drag meanwhile; the final phase if VL < VLMIN;
//!    - UPCONTRL (P65): steering to the exit velocity VL and its reference flight path;
//!    - KEP2 (P66): the roll held while the drag stays under Q7 + 0.5 ft/s²;
//!    - PREDICT3 (P67): the final phase on the 13-point reference trajectory; steering stops
//!      under VQUIT.
//! 3. G-limiter, then the lateral logic (LIMITL/D): roll reversals when the cross-range leaves
//!    the KLAT·V² corridor, the lift kept off pure up or down (L/DCMINR) on the wrong side.
//!
//! The roll command ROLLC is in Comanche's convention: a positive roll turns the CM about its
//! body +X axis (toward the apex, aft with the heat shield forward), which moves the lift to
//! the **left** of the relative wind. The simulation's bank angle (positive to the right) is its
//! opposite: `bank = −ROLLC` ([`roll_angle`]).
//!
//! The quantities are those of the listing, in feet, seconds and radians: the fixed-point
//! scalings are undone in each formula. Ranges are in radians of range angle; one "nautical
//! mile" of the guidance is an arc minute (21,600 to the turn), as in Comanche.
//!
//! Simplifications:
//! - HUNTEST iterates within the pass (at most [`HUNT_ITERATIONS`] secant steps), where
//!   Comanche side-tracks the iteration into a lower-priority job across passes;
//! - no restart protection, no L/DCALC, no downlist;
//! - the entry DAP's predictive roll phase plane is reduced to a rate command limited to
//!   20°/s with the braking parabola of one jet couple (research R9); the extra-atmospheric
//!   attitude hold is EXDAP's bang-bang on error and rate deadbands.

use std::f64::consts::{PI, TAU};

use super::conic::{self, Conic, Vector, add, cross, dot, norm, scale, sub, unit};
use super::navigation::Matrix;
use crate::trig::{asin, atan2, cos, ln, sin};

// ---- Units and lexicon constants ---------------------------------------------------------

/// One foot, m.
pub const FT: f64 = 0.3048;
/// One g as the entry equations count it, ft/s² (805/25) [SRC-02 `REENTRY_CONTROL` scalings].
pub const G: f64 = 32.2;
/// VSAT, the circular speed at the Earth's surface, ft/s [SRC-02 `REENTRY_CONTROL`].
pub const VSAT: f64 = 25_766.197_3;
/// HS, the atmosphere's scale height, ft.
pub const HS: f64 = 28_500.0;
/// RE, the Earth's radius of the range equations, ft.
pub const RE: f64 = 21_202_900.0;
/// C1, the up-phase drag factor.
pub const C1: f64 = 1.25;
/// The guidance's nautical miles per radian of range: 21,600 to the turn.
pub const NM_PER_RAD: f64 = 21_600.0 / TAU;
/// The guidance cycle, s (SERVICER's two-second pass).
pub const CYCLE: f64 = 2.0;

/// LAD, the CM's L/D, from LADPAD [SRC-02 `ENTRY_LEXICON`].
pub const LADPAD: f64 = 0.3;
/// LOD, the final phase's reference L/D, from LODPAD.
pub const LODPAD: f64 = 0.18;
/// COS15, the cosine of 15° as stored (L/DCMINR = LAD COS15).
pub const COS15: f64 = 0.965;
/// LEWD1, the first exit L/D HUNTEST tries.
pub const LEWD1: f64 = 0.15;
/// DLEWD0, its first step.
pub const DLEWD0: f64 = -0.05;
/// VFINAL1: below it at 0.05 g, no up-control: straight to the final phase, ft/s.
pub const VFINAL1: f64 = 27_000.0;
/// VFINAL, of INITROLL's lift up/down choice, ft/s.
pub const VFINAL: f64 = 26_600.0;
/// K44, of INITROLL's lift up/down choice, ft/s.
pub const K44: f64 = 19_749_550.0;
/// VLMIN: an exit slower than this goes to the final phase, ft/s.
pub const VLMIN: f64 = 18_000.0;
/// VRCONT: HUNTEST starts when ṙ > −VRCONT, ft/s.
pub const VRCONT: f64 = 700.0;
/// C18: UPCONTRL ends when V < VL + C18 on the way down, ft/s.
pub const C18: f64 = 500.0;
/// VQUIT: steering ends below it, ft/s.
pub const VQUIT: f64 = 1_000.0;
/// KA1, KA2: KAT = KA1·LEQ³ + KA2, g.
pub const KA1: f64 = 1.3;
/// See [`KA1`], g.
pub const KA2: f64 = 0.2;
/// KALIM, the most KAT can be, g.
pub const KALIM: f64 = 1.5;
/// KA3, KA4: D0 = KA3·LEQ + KA4, ft/s² (LEQ in g).
pub const KA3: f64 = 90.0;
/// See [`KA3`], ft/s².
pub const KA4: f64 = 40.0;
/// Q7F, the drag at the end of up-control, ft/s².
pub const Q7F: f64 = 6.0;
/// KDMIN, the margin over Q7F that ends the Kepler phase, ft/s².
pub const KDMIN: f64 = 0.5;
/// Q7MIN: up-control's gain factor is updated only above this drag, ft/s².
pub const Q7MIN: f64 = 40.0;
/// C20: above this drag no lift down, and rolls go over the top, ft/s².
pub const C20: f64 = 175.0;
/// C21: above this drag up-control suppresses the lateral switch, ft/s².
pub const C21: f64 = 140.0;
/// GMAX, the g-limiter's load, g.
pub const GMAX: f64 = 8.0;
/// The 0.05 g threshold, ft/s².
pub const D05G: f64 = 0.05 * G;
/// The range tolerance of HUNTEST: 25 n.mi., rad.
pub const TOLERANCE: f64 = 25.0 / NM_PER_RAD;
/// Q2 = Q21·LAD + Q22: the final phase's range at VL = 0, n.mi.
pub const Q21: f64 = 500.0;
/// See [`Q21`], n.mi.
pub const Q22: f64 = -1_152.0;
/// Q3, the final phase's range per ft/s of VL, n.mi.
pub const Q3: f64 = 0.07;
/// Q5, the range correction per radian of exit flight path, n.mi.
pub const Q5: f64 = 0.3 * 23_500.0;
/// Q6, the exit flight path of no correction, rad.
pub const Q6: f64 = 0.0349;
/// Q19, the filter on GAMMAL1.
pub const Q19: f64 = 0.5;
/// CH1, the hook's gain.
pub const CH1: f64 = 1.0;
/// CHOOK, the hook's shape.
pub const CHOOK: f64 = 0.25;
/// KB1, up-control's ṙ gain against V.
pub const KB1: f64 = 3.4;
/// KB2, up-control's L/D per ft/s.
pub const KB2: f64 = 0.0034;
/// K1D (C16), the constant drag controller's L/D per ft/s² of drag.
pub const K1D: f64 = 0.01;
/// K2D (C17), its L/D per ft/s of ṙ.
pub const K2D: f64 = 0.001;
/// LATBIAS, the cross-range corridor's floor, as sin of the range angle (about 0.4 n.mi.).
pub const LATBIAS: f64 = 4.0 * 0.000_03;
/// LATSLOPE, KLAT = LATSLOPE·LAD/2.
pub const LATSLOPE: f64 = 1.0 / 12.0;
/// The time to go per radian of range before the final phase, s (KTETA).
pub const ETA_PER_RAD: f64 = 1_000.0;
/// DNRNGERR once past the target, n.mi. (MAXRNG).
pub const MAXRNG: f64 = 9_999.9;
/// The secant steps of HUNTEST in one pass.
pub const HUNT_ITERATIONS: usize = 20;

// ---- The final phase's reference trajectory --------------------------------------------

/// VREFER, the final phase's reference table as stored, 13 points and six functions of them:
/// V/2VS, DRANGE/DA scaled /(2700/805), −DRANGE/DRDOT scaled 2VS/(8·2700) (DEC·2⁻³), RDOTREF
/// scaled 8/2VS (DEC·2³), RTOGO /2700, −AREF/805, DRANGE/D(L/D) /2700 [SRC-02
/// `REENTRY_CONTROL` VREFER].
#[rustfmt::skip]
pub const VREFER: [[f64; 13]; 7] = [
    // V/2VS
    [
        0.019288, 0.040809, 0.076107, 0.122156, 0.165546, 0.196012, 0.271945,
        0.309533, 0.356222, 0.404192, 0.448067, 0.456023, 0.67918,
    ],
    // DRANGE/DA
    [
        -0.010337, -0.016550, -0.026935, -0.042039, -0.058974, -0.070721, -0.098538,
        -0.107482, -0.147762, -0.193289, -0.602557, -0.99999, -0.99999,
    ],
    // -DRANGE/DRDOT
    [
        -0.0478599, -0.0683663, -0.1343468, -0.2759846, -0.4731437, -0.6472087, -1.171693,
        -1.466382, -1.905171, -2.547990, -4.151220, -5.813617, -5.813617,
    ],
    // RDOTREF
    [
        -0.0134001, -0.013947, -0.013462, -0.011813, -0.0095631, -0.00806946, -0.006828,
        -0.00806946, -0.0109791, -0.0151498, -0.0179817, -0.0159061, -0.0159061,
    ],
    // RTOGO
    [
        0.0008067, 0.0032963, 0.0081852, 0.017148, 0.027926, 0.037, 0.063298,
        0.077889, 0.098815, 0.127519, 0.186963, 0.238148, 0.294185185,
    ],
    // -AREF
    [
        -0.051099, -0.074534, -0.101242, -0.116646, -0.122360, -0.127081, -0.147453,
        -0.155528, -0.149565, -0.118509, -0.034907, -0.007950, -0.007950,
    ],
    // DRANGE/D(L/D)
    [
        0.004491, 0.008081, 0.016030, 0.035815, 0.069422, 0.104519, 0.122,
        0.172407, 0.252852, 0.363148, 0.512963, 0.558519, 0.558519,
    ],
];

/// The reference trajectory at `speed` (ft/s), in natural units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reference {
    /// DRANGE/DA, n.mi. per ft/s² of drag.
    pub drange_da: f64,
    /// −DRANGE/DRDOT as the table stores it, n.mi. per ft/s (negative).
    pub minus_drange_drdot: f64,
    /// RDOTREF, ft/s.
    pub rdot: f64,
    /// RTOGO, n.mi.
    pub range: f64,
    /// AREF, the reference drag, ft/s².
    pub drag: f64,
    /// DRANGE/D(L/D), n.mi.
    pub drange_dld: f64,
}

/// The reference trajectory interpolated at `speed` (ft/s), as PREDICT3's lookup: the last
/// point at or below the speed and the next [SRC-02 `REENTRY_CONTROL` PREDICT3].
pub fn reference(speed: f64) -> Reference {
    let two_vs = 2.0 * VSAT;
    let v = |k: usize| VREFER[0][k] * two_vs;
    let mut jj = 12;
    while jj > 0 && v(jj) > speed {
        jj -= 1;
    }
    let jj = jj.min(11);
    let grad = (speed - v(jj)) / (v(jj + 1) - v(jj));
    let f = |row: usize| VREFER[row][jj] + grad * (VREFER[row][jj + 1] - VREFER[row][jj]);
    Reference {
        drange_da: f(1) * 2_700.0 / 805.0,
        minus_drange_drdot: f(2) * 2_700.0 / two_vs,
        rdot: f(3) * two_vs,
        range: f(4) * 2_700.0,
        drag: -f(5) * 805.0,
        drange_dld: f(6) * 2_700.0,
    }
}

// ---- The Earth ---------------------------------------------------------------------------

/// The Earth's rotation rate, rad/s (as the simulation's).
pub const EARTH_RATE: f64 = 7.292_115_146_7e-5;
/// The Earth's equatorial radius, m (WGS 84, as the simulation's).
pub const EARTH_EQUATOR: f64 = 6_378_137.0;
/// The Earth's flattening (WGS 84, as the simulation's).
pub const FLATTENING: f64 = 1.0 / 298.257_223_563;
/// The Fischer ellipsoid's equatorial radius, m [SRC-02 RPAD scale, `CONTROLLED_CONSTANTS`].
pub const FISCHER_RADIUS: f64 = 6_378_166.0;
/// The Fischer ellipsoid's flattening (1960).
pub const FISCHER_FLATTENING: f64 = 1.0 / 298.3;
/// The launch, a Julian date: 16 July 1969 13:32:00 UTC [SRC-08], GET 0.
pub const LAUNCH_JD: f64 = 2_440_418.5 + (13.0 + 32.0 / 60.0) / 24.0;

/// The Greenwich mean sidereal time at `get` seconds after launch, rad in [0, 2π) (IAU 1982,
/// Meeus eq. 12.4): the simulation's formula, so that the computer and the world agree.
pub fn gmst(get: f64) -> f64 {
    let jd = LAUNCH_JD + get / 86_400.0;
    let d = jd - 2_451_545.0;
    let t = d / 36_525.0;
    let degrees =
        280.460_618_37 + 360.985_647_366_29 * d + 0.000_387_933 * t * t - t * t * t / 38_710_000.0;
    degrees.rem_euclid(360.0).to_radians()
}

/// The geocentric latitude (rad) of a geodetic one (rad) on the WGS 84 ellipsoid.
pub fn geocentric(geodetic: f64) -> f64 {
    let k = (1.0 - FLATTENING) * (1.0 - FLATTENING);
    atan2(k * sin(geodetic), cos(geodetic))
}

/// The geodetic latitude (rad) of a geocentric one (rad) on the WGS 84 ellipsoid.
pub fn geodetic(geocentric: f64) -> f64 {
    let k = (1.0 - FLATTENING) * (1.0 - FLATTENING);
    atan2(sin(geocentric), k * cos(geocentric))
}

/// The arc cosine of `x`, clamped to [−1, 1].
pub fn acos(x: f64) -> f64 {
    let x = x.clamp(-1.0, 1.0);
    atan2((1.0 - x * x).max(0.0).sqrt(), x)
}

/// Whether `x` overflows a fraction scaled to `limit` (BOV), or is no number.
fn overflows(x: f64, limit: f64) -> bool {
    x.is_nan() || x.abs() >= limit
}

/// The sign of `x` as the AGC's SIGN takes it: +1 for zero.
fn sgn(x: f64) -> f64 {
    if x < 0.0 { -1.0 } else { 1.0 }
}

/// A point of the Earth: its geodetic latitude and longitude (rad, east positive).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// Geodetic latitude, rad.
    pub latitude: f64,
    /// Longitude, rad, east positive.
    pub longitude: f64,
}

impl Site {
    /// The site at `latitude` and `longitude`, degrees (geodetic, east positive).
    pub fn degrees(latitude: f64, longitude: f64) -> Self {
        Site {
            latitude: latitude.to_radians(),
            longitude: longitude.to_radians(),
        }
    }

    /// Its unit vector in the reference frame (Earth-centred inertial of date, X toward the
    /// equinox, Z toward the pole) at `get` [SRC-02 LALOTORV, from the geodetic latitude].
    pub fn at(&self, get: f64) -> Vector {
        let lat = geocentric(self.latitude);
        let angle = gmst(get) + self.longitude;
        [cos(lat) * cos(angle), cos(lat) * sin(angle), sin(lat)]
    }
}

/// The geodetic latitude and longitude (degrees, east positive in (−180, 180]) under
/// `position` (reference frame) at `get` [SRC-02 LAT-LONG].
pub fn latitude_longitude(position: Vector, get: f64) -> (f64, f64) {
    let r = norm(position);
    let lat = asin((position[2] / r).clamp(-1.0, 1.0));
    let mut lon = (atan2(position[1], position[0]) - gmst(get)).rem_euclid(TAU);
    if lon > PI {
        lon -= TAU;
    }
    (geodetic(lat).to_degrees(), lon.to_degrees())
}

/// The wind of the Earth's rotation at `position`, in the same units: ω × r about `pole`.
pub fn earth_wind(position: Vector, pole: Vector) -> Vector {
    scale(cross(pole, position), EARTH_RATE)
}

// ---- Pad loads ---------------------------------------------------------------------------

/// The entry's pad loads and the crew's N61 [SRC-02 `P61-P67` erasable initialization].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    /// LADPAD, the CM's L/D.
    pub lad: f64,
    /// LODPAD, the final phase's L/D.
    pub lod: f64,
    /// ALFAPAD, the hypersonic trim angle of attack in Comanche's convention, rad (negative:
    /// 180° less the simulation's 160.06°).
    pub alfa: f64,
    /// EMSALT, the 0.05 g altitude above the Fischer ellipsoid, m.
    pub emsalt: f64,
    /// LAT(SPL) and LNG(SPL), the splash target.
    pub target: Site,
    /// HEADSUP: −1 lift up, +1 lift down.
    pub headsup: i32,
}

impl Pad {
    /// Apollo 11's: L/D 0.30, LOD 0.18, α trim 160.06° (ALFAPAD −19.94°), EMSALT 297,431 ft,
    /// the target 13.32° N 169.15° W (geodetic), lift up [SRC-43, research R10].
    pub fn apollo11() -> Self {
        Pad {
            lad: LADPAD,
            lod: LODPAD,
            alfa: (160.06f64 - 180.0).to_radians(),
            emsalt: 297_431.0 * FT,
            target: Site::degrees(13.32, -169.15),
            headsup: -1,
        }
    }
}

impl Default for Pad {
    fn default() -> Self {
        Self::apollo11()
    }
}

// ---- Guidance ----------------------------------------------------------------------------

/// GOTOADDR: the phase the next pass steers in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// INITROLL (P63, P64).
    InitRoll,
    /// HUNTEST (P64).
    HunTest,
    /// UPCONTRL (P65).
    UpControl,
    /// KEP2 (P66, or P64 below VFINAL1).
    Kepler,
    /// PREDICT3 (P67).
    Final,
    /// STEEROFF: under VQUIT, P67.2 only.
    SteerOff,
}

/// What a pass started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// P64: 0.05 g sensed.
    P64,
    /// P65: HUNTEST found an up-control solution (V16N69).
    P65,
    /// P66: the Kepler phase.
    P66,
    /// P67: the final phase.
    P67,
    /// Steering ended under VQUIT (flashing V16N67).
    SteerOff,
}

/// The navigation one pass reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pass {
    /// Ground elapsed time, s.
    pub get: f64,
    /// Position, m, reference frame.
    pub position: Vector,
    /// Inertial velocity, m/s, reference frame.
    pub velocity: Vector,
    /// The magnitude of the ΔV the PIPAs sensed over the last `dt`, m/s.
    pub sensed: f64,
    /// The time the ΔV was sensed over, s.
    pub dt: f64,
}

/// The pole in the reference frame.
const POLE: Vector = [0.0, 0.0, 1.0];

/// The entry guidance: REENTRY_CONTROL's erasables, in feet, seconds and radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guidance {
    /// GOTOADDR.
    pub mode: Mode,
    /// The target.
    pub target: Site,
    /// LAD.
    pub lad: f64,
    /// LOD.
    pub lod: f64,
    /// L/DCMINR = LAD·COS15.
    pub ldcminr: f64,
    /// KLAT = LAD/24.
    pub klat: f64,
    /// Q2 = −1152 + 500 LAD, n.mi.
    pub q2: f64,
    /// L/D commanded.
    pub l_d: f64,
    /// L/D1, after the lateral logic.
    pub l_d1: f64,
    /// ROLLC, rad, Comanche's convention (positive: lift left).
    pub rollc: f64,
    /// K2ROLL, the side the lift rolls to, ±1.
    pub k2roll: f64,
    /// V, ft/s (inertial until RELVELSW, then relative to the Earth).
    pub v: f64,
    /// (V/VSAT)².
    pub vsquare: f64,
    /// LEQ = (V/VSAT)² − 1, g.
    pub leq: f64,
    /// ṙ, ft/s.
    pub rdot: f64,
    /// D, the drag sensed, ft/s².
    pub d: f64,
    /// THETAH, the range angle to the target, rad.
    pub thetah: f64,
    /// LATANG, the sine of the target's angle off the trajectory plane, positive to the right.
    pub latang: f64,
    /// KAT, the drag the initial roll holds to, ft/s².
    pub kat: f64,
    /// D0, the constant drag, ft/s².
    pub d0: f64,
    /// Q7, the drag at the end of up-control, ft/s².
    pub q7: f64,
    /// LEWD, the exit L/D.
    pub lewd: f64,
    /// DLEWD, HUNTEST's step in LEWD.
    pub dlewd: f64,
    /// DIFF, the predicted range less the range to go, rad.
    pub diff: f64,
    /// DIFFOLD.
    pub diffold: f64,
    /// A0, the drag at the bottom of the pull-out, ft/s².
    pub a0: f64,
    /// A1, the drag up-control's gain factor starts from, ft/s².
    pub a1: f64,
    /// V1, the speed at the pull-out, ft/s.
    pub v1: f64,
    /// VL, the exit speed, ft/s.
    pub vl: f64,
    /// ALP.
    pub alp: f64,
    /// FACT1, ft/s.
    pub fact1: f64,
    /// FACT2, s²/ft.
    pub fact2: f64,
    /// GAMMAL1, rad.
    pub gammal1: f64,
    /// GAMMAL, the exit flight path, rad.
    pub gammal: f64,
    /// VS1, ft/s.
    pub vs1: f64,
    /// DVL, ft/s.
    pub dvl: f64,
    /// DHOOK, ft/s².
    pub dhook: f64,
    /// AHOOK·DVL.
    pub ahookdv: f64,
    /// FACTOR, up-control's gain factor.
    pub factor: f64,
    /// VREF, up-control's reference speed, ft/s.
    pub vref: f64,
    /// RDOTREF, ft/s.
    pub rdotref: f64,
    /// ASP, the range predicted by HUNTEST, rad.
    pub asp: f64,
    /// PREDANG, the final phase's predicted range, n.mi.
    pub predang: f64,
    /// DNRNGERR, the predicted range less the range to go, n.mi.
    pub dnrngerr: f64,
    /// RTGON67, the range to go, negative once past the target, rad.
    pub rtgon67: f64,
    /// .05GSW: the drag is above 0.05 g.
    pub gsw05: bool,
    /// INRLSW: INITROLL's first pass after 0.05 g done.
    pub inrlsw: bool,
    /// GONEPAST: no lateral logic; full lift down in the final phase.
    pub gonepast: bool,
    /// GONEBY: the target is behind.
    pub goneby: bool,
    /// RELVELSW: the velocity is relative to the Earth.
    pub relvelsw: bool,
    /// EGSW: the final phase.
    pub egsw: bool,
    /// HIND: HUNTEST is iterating.
    pub hind: bool,
    /// NOSWITCH: no lateral switch this pass.
    pub noswitch: bool,
    /// LATSW: roll reversals take the shortest way; cleared above C20, after which the CM
    /// rolls over the top.
    pub latsw: bool,
}

/// What one HUNTEST iteration concluded.
enum Hunt {
    /// Within 25 n.mi.: up-control.
    Accept,
    /// VL < VLMIN: the final phase.
    Final,
    /// Constant drag this pass; `save` the difference (DCONSTD) or not (BECONSTD).
    ConstD { save: bool },
    /// LEWD stepped: again.
    Again,
}

impl Guidance {
    /// STARTENT and STARTEN1 (P63): the switches, the L/D and the lateral constants, K2ROLL
    /// toward the target, the range from `pass` with the nominal 500 s to the target.
    pub fn start(pad: &Pad, pass: &Pass) -> Self {
        let lad = pad.lad;
        let r = scale(pass.position, 1.0 / FT);
        let v = scale(pass.velocity, 1.0 / FT);
        let unitr = unit(r);
        let rt = pad.target.at(pass.get + 500.0);
        let uni = unit(cross(v, unitr));
        let latang = dot(rt, uni);
        let speed = norm(v);
        Guidance {
            mode: Mode::InitRoll,
            target: pad.target,
            lad,
            lod: pad.lod,
            ldcminr: lad * COS15,
            klat: LATSLOPE * lad / 2.0,
            q2: Q22 + Q21 * lad,
            l_d: -lad * sgn(f64::from(pad.headsup)),
            l_d1: -lad * sgn(f64::from(pad.headsup)),
            rollc: if pad.headsup > 0 { PI } else { 0.0 },
            k2roll: -sgn(latang),
            v: speed,
            vsquare: (speed / VSAT).powi(2),
            leq: (speed / VSAT).powi(2) - 1.0,
            rdot: dot(v, unitr),
            d: 0.0,
            thetah: acos(dot(rt, unitr)),
            latang,
            kat: 0.0,
            d0: 0.0,
            q7: Q7F,
            lewd: LEWD1,
            dlewd: DLEWD0,
            diff: 0.0,
            diffold: 0.0,
            a0: 0.0,
            a1: 0.0,
            v1: 0.0,
            vl: 0.0,
            alp: 0.0,
            fact1: 0.0,
            fact2: 0.0,
            gammal1: 0.0,
            gammal: 0.0,
            vs1: VSAT,
            dvl: 0.0,
            dhook: 0.0,
            ahookdv: 0.0,
            factor: 1.0,
            vref: 0.0,
            rdotref: 0.0,
            asp: 0.0,
            predang: 0.0,
            dnrngerr: 0.0,
            rtgon67: acos(dot(rt, unitr)),
            gsw05: false,
            inrlsw: false,
            gonepast: true,
            goneby: false,
            relvelsw: false,
            egsw: false,
            hind: false,
            noswitch: false,
            latsw: true,
        }
    }

    /// One two-second pass: TARGETNG, then the phase in GOTOADDR, then the roll command.
    /// Returns the programs it started.
    pub fn pass(&mut self, pass: &Pass) -> Vec<Event> {
        self.targeting(pass);
        let mut events = Vec::new();
        match self.mode {
            Mode::InitRoll => self.initroll(&mut events),
            Mode::HunTest => self.huntest(&mut events),
            Mode::UpControl => self.upcontrl(&mut events),
            Mode::Kepler => self.kep2(&mut events),
            Mode::Final => self.predict3(&mut events),
            Mode::SteerOff => {}
        }
        events
    }

    /// The drag sensed, g.
    pub fn g(&self) -> f64 {
        self.d / G
    }

    /// TARGETNG: speed, ṙ, drag, the target led by the time to go, the range and cross-range
    /// [SRC-02 `REENTRY_CONTROL` TARGETNG, GETETA, SUBETA, UPDATERT].
    fn targeting(&mut self, pass: &Pass) {
        let r = scale(pass.position, 1.0 / FT);
        let inertial = scale(pass.velocity, 1.0 / FT);
        let vel = if self.relvelsw {
            sub(inertial, earth_wind(r, POLE))
        } else {
            inertial
        };
        let unitr = unit(r);
        self.v = norm(vel);
        self.vsquare = (self.v / VSAT).powi(2);
        self.leq = self.vsquare - 1.0;
        self.rdot = dot(vel, unitr);
        // D from the PIPAs' ΔV over the pass; one bit if none (SETMIND).
        self.d = (pass.sensed / FT / pass.dt.max(1e-9)).max(1e-9);
        let uni = unit(cross(vel, unitr));
        let eta = if self.relvelsw {
            0.0
        } else {
            // GETETA: the drag led by half a cycle, D + D(−ṙ/HS − 2D/V)·1 s.
            self.d = (self.d + self.d * (-self.rdot / HS - 2.0 * self.d / self.v)).max(1e-9);
            if self.egsw {
                // SUBETA: relative velocity once slower than VSAT/2.
                if self.v < VSAT / 2.0 {
                    self.relvelsw = true;
                }
                self.thetah * RE / self.v
            } else {
                self.thetah * ETA_PER_RAD
            }
        };
        let rt = self.target.at(pass.get + eta);
        self.latang = dot(rt, uni);
        self.goneby = dot(cross(rt, unitr), uni) < 0.0;
        self.thetah = acos(dot(rt, unitr));
        self.rtgon67 = if self.goneby {
            -self.thetah
        } else {
            self.thetah
        };
        self.gsw05 = self.d >= D05G;
    }

    /// INITROLL: the HEADSUP lift until 0.05 g; then KAT, D0 and the lift up or down; the lift
    /// held until KAT, then constant drag until ṙ > −VRCONT [SRC-02 INITROLL, D0EQ, KATEST,
    /// INITRL1].
    fn initroll(&mut self, events: &mut Vec<Event>) {
        if self.inrlsw {
            if self.rdot + VRCONT < 0.0 {
                if self.kat - self.d >= 0.0 {
                    self.limit_ld();
                } else {
                    self.constd();
                }
            } else {
                self.forehunt();
                self.mode = Mode::HunTest;
                self.huntest(events);
            }
            return;
        }
        if !self.gsw05 {
            self.limit_ld();
            return;
        }
        events.push(Event::P64);
        self.kat = ((KA1 * self.leq.powi(3) + KA2) * G).min(KALIM * G);
        self.gonepast = false;
        if self.v < VFINAL1 {
            // Idle in KEP2 until 0.2 g, then the final phase (no P66).
            self.mode = Mode::Kepler;
        } else {
            self.d0 = KA3 * self.leq + KA4;
            self.l_d = self.lad;
            let q = self.v - VFINAL + K44 * (self.rdot / self.v).powi(3);
            if q.abs() < 2.0 * VSAT && q >= 0.0 {
                self.l_d = -self.lad;
            }
        }
        self.inrlsw = true;
        self.limit_ld();
    }

    /// FOREHUNT: HUNTEST's first guesses.
    fn forehunt(&mut self) {
        self.diffold = 0.0;
        self.dlewd = DLEWD0;
        self.lewd = LEWD1;
    }

    /// HUNTEST: iterate on LEWD until the predicted range is within 25 n.mi.
    fn huntest(&mut self, events: &mut Vec<Event>) {
        for _ in 0..HUNT_ITERATIONS {
            match self.hunt() {
                Hunt::Accept => {
                    // GOTOUPSY: P65 and UPCONTRL at once.
                    events.push(Event::P65);
                    self.mode = Mode::UpControl;
                    self.upcontrl(events);
                    return;
                }
                Hunt::Final => {
                    self.prefinal(events);
                    return;
                }
                Hunt::ConstD { save } => {
                    if save {
                        self.diffold = self.diff;
                        self.q7 = Q7F;
                    }
                    self.mode = Mode::HunTest;
                    self.constd();
                    return;
                }
                Hunt::Again => {}
            }
        }
        // Still iterating: the roll command stands until the next pass.
    }

    /// One HUNTEST iteration and RANGER [SRC-02 HUNTEST, HUNTEST1, NEGAMA, RANGER, GETLEWD].
    fn hunt(&mut self) -> Hunt {
        let (d, v, rdot, lad) = (self.d, self.v, self.rdot, self.lad);
        self.a1 = d;
        let tem1b = if rdot < 0.0 { lad } else { self.lewd };
        let mut v1 = v + rdot / tem1b;
        self.a0 = (v1 / v).powi(2) * (d + rdot * rdot / (2.0 * C1 * HS * tem1b));
        if rdot < 0.0 {
            self.a1 = self.a0;
        }
        // V1LEAD.
        if self.l_d < 0.0 {
            v1 -= VQUIT;
        }
        self.v1 = v1;
        let a0 = self.a0;
        self.alp = 2.0 * C1 * HS * a0 / (self.lewd * v1 * v1);
        self.fact1 = v1 / (1.0 - self.alp);
        self.fact2 = self.alp * (self.alp - 1.0) / a0;
        self.vl = self.fact1 * (1.0 - (self.q7 * self.fact2 + self.alp).max(0.0).sqrt());
        self.gammal1 = self.lewd * (v1 - self.vl) / self.vl;
        if self.vl.is_nan() || self.vl < VLMIN {
            return Hunt::Final;
        }
        let mut vbars = (self.vl / VSAT).powi(2);
        if VSAT - self.vl < 0.0 {
            return Hunt::ConstD { save: false };
        }
        self.dvl = VSAT - self.vl;
        self.vs1 = VSAT;
        if v1 < VSAT {
            self.dvl = v1 - self.vl;
            self.vs1 = v1;
        }
        self.dhook = self.hook_drag(self.vs1);
        self.ahookdv = CHOOK * (self.dhook / self.q7 - 1.0);
        let mut gammal = self.gammal1
            - CH1 * G * self.dvl * self.dvl * (1.0 + self.ahookdv)
                / (self.dhook * self.vl * self.vl);
        if gammal < 0.0 {
            // NEGAMA: a lower VL for a level exit, and the Q7 that goes with it.
            let slope = (2.0 / 3.0 + self.ahookdv) * CH1 * G * self.dvl / (self.dhook * self.vl);
            self.vl += (gammal * self.vl / 3.0) / (self.lewd / 3.0 - slope);
            self.q7 = self.hook_drag(self.vl);
            vbars = (self.vl / VSAT).powi(2);
            gammal = 0.0;
        }
        self.gammal = gammal;
        self.gammal1 += Q19 * (gammal - self.gammal1);
        // RANGER: Kepler arc, final phase, up phase, pull-out, flight path correction.
        let cosg = 1.0 - gammal * gammal / 2.0;
        let e = (1.0 + (vbars - 2.0) * vbars * cosg * cosg).max(0.0).sqrt();
        let askep = 2.0 * asin((vbars * cosg * gammal / e).clamp(-1.0, 1.0));
        let asp1 = (self.q2 + Q3 * self.vl) / NM_PER_RAD;
        let x = (self.v1 / self.vl).powi(2) * self.q7 / a0;
        let aspup = HS / (RE * self.gammal1) * -ln(x);
        let aspdwn = -rdot * v / (RE * a0 * lad);
        let asp3 = Q5 * (Q6 - gammal) / NM_PER_RAD;
        self.asp = askep + asp1 + aspup + aspdwn + asp3;
        self.diff = self.asp - self.thetah;
        if !self.diff.is_finite() {
            return Hunt::ConstD { save: false };
        }
        if self.diff.abs() < TOLERANCE {
            return Hunt::Accept;
        }
        if !self.hind && self.diff >= 0.0 {
            return Hunt::ConstD { save: true };
        }
        // GETLEWD: a secant step in LEWD.
        self.dlewd *= self.diff / (self.diffold - self.diff);
        if self.lewd + self.dlewd < 0.0 {
            self.dlewd = -self.lewd / 2.0;
        }
        let lewd = self.lewd + self.dlewd;
        if overflows(lewd, 1.0) || !self.dlewd.is_finite() {
            // LEWDOVFL.
            self.lewd = 1.0 - f64::EPSILON;
            return Hunt::ConstD { save: true };
        }
        self.lewd = lewd;
        // SIDETRAK.
        self.hind = true;
        self.diffold = self.diff;
        self.q7 = Q7F;
        Hunt::Again
    }

    /// DHOOKYQ7: ((1 − x/FACT1)² − ALP)/FACT2, the drag on the exit path at speed `x`.
    fn hook_drag(&self, x: f64) -> f64 {
        ((1.0 - x / self.fact1).powi(2) - self.alp) / self.fact2
    }

    /// UPCONTRL (P65) [SRC-02 UPCONTRL, VLTEST, CONT1, CONT3, CONTINU2, UPCNTRL3].
    fn upcontrl(&mut self, events: &mut Vec<Event>) {
        if self.d >= C21 {
            self.noswitch = true;
        }
        if self.v - self.v1 >= 0.0 {
            self.downcntl();
            return;
        }
        if self.d < self.q7 {
            // KEP.
            events.push(Event::P66);
            self.mode = Mode::Kepler;
            self.kep2(events);
            return;
        }
        if self.rdot < 0.0 && self.v - self.vl - C18 < 0.0 {
            self.prefinal(events);
            return;
        }
        if self.d - self.a0 >= 0.0 {
            self.l_d = self.lad;
            self.limit_ld();
            return;
        }
        self.vref = self.fact1 * (1.0 - (self.fact2 * self.d + self.alp).max(0.0).sqrt());
        self.rdotref = self.lewd * (self.v1 - self.vref);
        if self.vs1 - self.vref >= 0.0 {
            let dv = self.vs1 - self.vref;
            self.rdotref -=
                CH1 * G * (1.0 + dv * self.ahookdv / self.dvl) * dv * dv / (self.dhook * self.vref);
        }
        if self.d - Q7MIN >= 0.0 {
            self.factor = (self.d - self.q7) / (self.a1 - self.q7);
        }
        let f = self.factor;
        let mut dld = -KB2 * f * ((self.v - self.vref) + KB1 * f * (self.rdot - self.rdotref));
        if overflows(dld, 16.0) {
            self.gomax(dld);
            return;
        }
        if dld.abs() >= 0.1 {
            // The non-linear circuit that reduces the high gain.
            dld = sgn(dld) * (0.1 + 0.1 * (dld.abs() - 0.1));
        }
        self.negtests(self.lewd + dld);
    }

    /// DOWNCNTL: before V1, the pull-out toward A0 [SRC-02 DOWNCNTL].
    fn downcntl(&mut self) {
        let rdtr = self.lad * (self.v1 - self.v);
        let dref = (self.v / self.v1).powi(2) * self.a0
            - (self.v1 - self.v).powi(2) * self.lad / (2.0 * C1 * HS);
        let ld = self.lad + K1D * (self.d - dref) - K2D * (self.rdot - rdtr);
        self.negtests(ld);
    }

    /// CONSTD: the constant drag controller at D0 [SRC-02 CONSTD, CONSTD1].
    fn constd(&mut self) {
        let rdotref = -2.0 * HS * self.d0 / self.v;
        let ld = -self.leq * G / self.d0 + K1D * (self.d - self.d0) - K2D * (self.rdot - rdotref);
        self.negtests(ld);
    }

    /// NEGTESTS: above C20, no lift down and rolls over the top.
    fn negtests(&mut self, ld: f64) {
        if overflows(ld, 1.0) {
            self.gomax(ld);
            return;
        }
        self.l_d = ld;
        if self.d - C20 >= 0.0 {
            self.latsw = false;
            if self.l_d < 0.0 {
                self.l_d = 0.0;
            }
        }
        self.limit_ld();
    }

    /// KEP2: the roll held until the drag exceeds Q7F + KDMIN [SRC-02 KEP2].
    fn kep2(&mut self, events: &mut Vec<Event>) {
        if Q7F + KDMIN - self.d < 0.0 {
            self.prefinal(events);
            return;
        }
        if !self.gsw05 {
            self.rollc = 0.0;
        }
    }

    /// PREFINAL: P67 and the final phase.
    fn prefinal(&mut self, events: &mut Vec<Event>) {
        events.push(Event::P67);
        self.egsw = true;
        self.mode = Mode::Final;
        self.predict3(events);
    }

    /// PREDICT3: the final phase on the reference trajectory [SRC-02 PREDICT3, HAVDNRNG,
    /// GONEGLAD].
    fn predict3(&mut self, events: &mut Vec<Event>) {
        if self.v < VQUIT {
            events.push(Event::SteerOff);
            self.mode = Mode::SteerOff;
            return;
        }
        let r = reference(self.v);
        self.predang =
            r.range + r.minus_drange_drdot * (r.rdot - self.rdot) + r.drange_da * (self.d - r.drag);
        let thetah = self.thetah * NM_PER_RAD;
        if self.gonepast || self.goneby {
            if !self.gonepast {
                self.gonepast = true;
                self.dnrngerr = MAXRNG;
            }
            self.gomax(-1.0);
            return;
        }
        self.dnrngerr = self.predang - thetah;
        let x = 4.0 * (thetah - self.predang) / r.drange_dld;
        if overflows(x, 1.0) {
            self.gomax(x);
            return;
        }
        let ld = self.lod + x;
        if overflows(ld, 1.0) {
            self.gomax(ld);
            return;
        }
        self.l_d = ld;
        self.glimiter();
    }

    /// GOMAXL/D: L/D = LAD·sign, then the g-limiter.
    fn gomax(&mut self, x: f64) {
        self.l_d = self.lad * sgn(x);
        self.glimiter();
    }

    /// GLIMITER: full lift up when the load heads above GMAX [SRC-02 GLIMITER].
    fn glimiter(&mut self) {
        let gmax = GMAX * G;
        if gmax / 2.0 - self.d >= 0.0 {
            self.limit_ld();
            return;
        }
        if gmax - self.d < 0.0 {
            self.l_d = self.lad;
            self.limit_ld();
            return;
        }
        let xlim = (2.0 * HS * (gmax - self.d) * (self.leq / GMAX + self.lad)
            + (2.0 * HS * gmax / self.v).powi(2))
        .max(0.0)
        .sqrt();
        if self.rdot + xlim < 0.0 {
            self.l_d = self.lad;
        }
        self.limit_ld();
    }

    /// LIMITL/D: the lateral logic, then ROLLC = ±acos(L/D1 / LAD) [SRC-02 LIMITL/D, L350,
    /// L353, L355, L357].
    fn limit_ld(&mut self) {
        self.l_d1 = self.l_d;
        if !self.gonepast {
            let mut y = self.klat * self.vsquare + LATBIAS;
            let toward = self.latang * sgn(self.k2roll);
            let mut test = true;
            if self.l_d.abs() - self.ldcminr >= 0.0 {
                if toward < 0.0 {
                    // L357: some lift to the side the target is on.
                    self.l_d1 = self.ldcminr * sgn(self.l_d);
                    test = false;
                } else {
                    y /= 2.0;
                }
            }
            if test && toward - y >= 0.0 && !self.noswitch {
                self.k2roll = -self.k2roll;
            }
        }
        self.rollc = acos(self.l_d1 / self.lad) * sgn(self.k2roll);
        self.noswitch = false;
    }
}

// ---- P61 predictions (S61.2) -------------------------------------------------------------

/// The P61 displays: N60 and N63 [SRC-02 `P61-P67` S61.2].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Predictions {
    /// GMAX, the predicted peak load, g.
    pub gmax: f64,
    /// VPRED, the speed at 400,000 ft, ft/s.
    pub vpred: f64,
    /// GAMMAEI, the flight path at 400,000 ft, degrees (negative down).
    pub gammaei: f64,
    /// RTGO, the range from the EMSALT point to the target, n.mi.
    pub rtgo: f64,
    /// VIO, the speed at EMSALT (0.05 g), ft/s.
    pub vio: f64,
    /// The time EMSALT is reached, GET s (TTE counts down to it).
    pub ems_at: f64,
}

/// The Fischer ellipsoid's radius at the geocentric latitude whose sine is `s`, m (GETERAD).
fn fischer_radius(s: f64) -> f64 {
    FISCHER_RADIUS * (1.0 - FISCHER_FLATTENING * s * s)
}

/// The conic from `state` to `altitude` (m) above the Fischer ellipsoid, coming down: the time
/// (s) and the state there, the radius iterated twice on the latitude as S61.2 does.
fn coast_down(state: Conic, mu: f64, altitude: f64) -> Option<(f64, Conic)> {
    let mut radius = fischer_radius(state.position[2] / norm(state.position)) + altitude;
    let mut found = None;
    for _ in 0..2 {
        let below = |t: f64| norm(conic::kepler_about(state, t, mu).position) < radius;
        if below(0.0) {
            return None;
        }
        let (mut lo, mut hi) = (0.0, f64::NAN);
        let mut t = 0.0;
        while t < 6.0 * 3_600.0 {
            t += 30.0;
            if below(t) {
                hi = t;
                break;
            }
            lo = t;
        }
        if hi.is_nan() {
            return None;
        }
        for _ in 0..50 {
            let mid = 0.5 * (lo + hi);
            if below(mid) {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let at = conic::kepler_about(state, hi, mu);
        radius = fischer_radius(at.position[2] / norm(at.position)) + altitude;
        found = Some((hi, at));
    }
    found
}

/// The flight path angle of `state`, rad, positive up.
fn flight_path(state: &Conic) -> f64 {
    let r = unit(state.position);
    asin((dot(r, state.velocity) / norm(state.velocity)).clamp(-1.0, 1.0))
}

/// S61.2: the conic to 400,000 ft (VPRED, GAMMAEI), to 300,000 ft (GMAX) and to EMSALT (VIO,
/// TTE, RTGO) from the state (reference frame, m, m/s) at `get`.
///
/// GMAX = 4(γ − 6.05 − 2.4 V̄²)/(1 + 4.8 V̄²) + 10, γ in degrees down at 300,000 ft, V̄ = (V −
/// 36,000)/20,000 (ft/s); VIO is EMSALT's conic speed less the drag down to 0.05 g on an
/// exponential atmosphere, HS·D/(γ V) with HS·D = 16,369 ft × 0.05 g [SRC-02 GMAXCALC,
/// VEMSCON].
pub fn predictions(position: Vector, velocity: Vector, get: f64, pad: &Pad) -> Option<Predictions> {
    let state = Conic { position, velocity };
    let mu = super::cmc::MU_EARTH;
    let (_, at400) = coast_down(state, mu, 400_000.0 * FT)?;
    let (_, at300) = coast_down(state, mu, 300_000.0 * FT)?;
    let (t_ems, at_ems) = coast_down(state, mu, pad.emsalt)?;
    let gam300 = -flight_path(&at300).to_degrees();
    let vbar2 = ((norm(at300.velocity) / FT - 36_000.0) / 20_000.0).powi(2);
    let gmax = (4.0 * (gam300 - 6.05 - 2.4 * vbar2) / (1.0 + 4.8 * vbar2) + 10.0).max(0.0);
    let v_ems = norm(at_ems.velocity) / FT;
    let gamma_ems = -flight_path(&at_ems);
    let vio = v_ems - 16_369.0 * D05G / (gamma_ems * v_ems);
    // The range from the EMSALT point to the target, the target led by the time to go.
    let unitr = unit(at_ems.position);
    let first = acos(dot(pad.target.at(get + t_ems), unitr));
    let rt = pad.target.at(get + t_ems + first * ETA_PER_RAD);
    Some(Predictions {
        gmax,
        vpred: norm(at400.velocity) / FT,
        gammaei: flight_path(&at400).to_degrees(),
        rtgo: acos(dot(rt, unitr)) * NM_PER_RAD,
        vio,
        ems_at: get + t_ems,
    })
}

// ---- The entry autopilot -----------------------------------------------------------------

/// The entry DAP's period, s [SRC-02 `CM_ENTRY_DIGITAL_AUTOPILOT` READGYMB: each 0.1 s].
pub const DAP_PERIOD: f64 = 0.1;
/// The roll phase plane's attitude deadband, rad (XMIN 4°).
pub const XMIN: f64 = 4.0 * PI / 180.0;
/// The roll phase plane's rate deadband, rad/s (VMIN 2°/s).
pub const ROLL_RATE_DEADBAND: f64 = 2.0 * PI / 180.0;
/// The most roll rate the phase plane commands, rad/s (VM 20°/s).
pub const ROLL_RATE_LIMIT: f64 = 20.0 * PI / 180.0;
/// The roll acceleration of one jet couple the phase plane assumes, rad/s² (A1 4.55°/s²).
pub const ROLL_ACCELERATION: f64 = 4.55 * PI / 180.0;
/// The roll rate tolerance on the way to the command, rad/s (VI 1°/s).
pub const ROLL_RATE_TOLERANCE: f64 = PI / 180.0;
/// The pitch and yaw rate deadband, rad/s (YDOT DZ 2°/s).
pub const RATE_DEADBAND: f64 = 2.0 * PI / 180.0;
/// The extra-atmospheric attitude deadband, rad (YAWLIM 3.6°).
pub const ATTITUDE_DEADBAND: f64 = 3.6 * PI / 180.0;
/// The extra-atmospheric rate limit, rad/s (4D/SLIM 4°/s).
pub const EXO_RATE_LIMIT: f64 = 4.0 * PI / 180.0;
/// The nominal trim the DAP's yaw coordination assumes, rad (COSTRIM, SINTRIM: −20°).
pub const NOMINAL_TRIM: f64 = -20.0 * PI / 180.0;

/// The relative wind's direction `u`, the lift-up direction (the local vertical made
/// perpendicular to `u`) and the right (`u` × up) at `position` with the Earth-relative velocity
/// `relative`.
pub fn wind_axes(position: Vector, relative: Vector) -> (Vector, Vector, Vector) {
    let u = unit(relative);
    let up = unit(position);
    let up = unit(sub(up, scale(u, dot(up, u))));
    (u, up, cross(u, up))
}

/// The trimmed entry attitude (body axes in the frame of `position` and `relative`, as
/// columns) at roll `rollc` (Comanche's convention) and trim `alfa` (ALFAPAD, negative):
/// X = −cos a·u + sin a·L, Z = cos a·L + sin a·u, with a = −ALFAPAD and L the lift, banked
/// by −ROLLC to the right of the wind.
pub fn entry_attitude(position: Vector, relative: Vector, rollc: f64, alfa: f64) -> Matrix {
    let (u, up, right) = wind_axes(position, relative);
    let lift = add(scale(up, cos(rollc)), scale(right, -sin(rollc)));
    let a = -alfa;
    let x = add(scale(u, -cos(a)), scale(lift, sin(a)));
    let z = add(scale(lift, cos(a)), scale(u, sin(a)));
    let y = cross(z, x);
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

/// The roll angle (Comanche's convention: positive lift left; rad, in (−π, π]) of the body
/// `body` (axes as columns, same frame as `position` and `relative`): the lift is body +Z made
/// perpendicular to the wind, and the roll is minus its bank atan2(L·right, L·up).
pub fn roll_angle(body: &Matrix, position: Vector, relative: Vector) -> f64 {
    let (u, up, right) = wind_axes(position, relative);
    let z = [body[0][2], body[1][2], body[2][2]];
    let lift = sub(z, scale(u, dot(z, u)));
    -atan2(dot(lift, right), dot(lift, up))
}

/// The angle (rad) between two attitudes.
pub fn attitude_angle(a: &Matrix, b: &Matrix) -> f64 {
    let trace: f64 = (0..3)
        .map(|k| (0..3).map(|i| a[i][k] * b[i][k]).sum::<f64>())
        .sum();
    acos((trace - 1.0) / 2.0)
}

/// EXDAP's law on one axis: a jet toward the error outside [`ATTITUDE_DEADBAND`] unless the
/// rate is already [`EXO_RATE_LIMIT`], against the rate outside [`RATE_DEADBAND`] [SRC-02
/// BIASEDZ, 4D/SDZ, 2D/SDZ].
pub fn exo_axis(error: f64, rate: f64) -> i8 {
    let mut push = if error.abs() > ATTITUDE_DEADBAND {
        sgn(error)
    } else {
        0.0
    };
    if rate.abs() >= EXO_RATE_LIMIT {
        push = 0.0;
    }
    let brake = if rate.abs() > RATE_DEADBAND {
        sgn(rate)
    } else {
        0.0
    };
    (push - brake).clamp(-1.0, 1.0) as i8
}

/// The roll error ROLLC − ROLL (rad): the shortest way while LATSW is set, otherwise over the
/// top (through lift up): the plain difference of ROLLC, as the guidance gives it in [−π, π],
/// and ROLL, taken in (−π, π], never wrapped, so that the roll never crosses lift down [SRC-02
/// CM/RCS GETLCX]. ROLLC's sign matters there: −180° (lift down reached from the left) is not
/// +180°.
pub fn roll_error(rollc: f64, roll: f64, shortest: bool) -> f64 {
    let wrap = |x: f64| {
        let y = (x + PI).rem_euclid(TAU) - PI;
        if y <= -PI { y + TAU } else { y }
    };
    if shortest {
        wrap(rollc - roll)
    } else {
        rollc.clamp(-PI, PI) - wrap(roll)
    }
}

/// The atmospheric DAP: the roll toward `rollc` about the wind (rate command limited to
/// 20°/s, braking on one jet couple, 4° and 2°/s deadbands); the yaw rate held to the roll
/// rate's coordination r = p·tan(−20°); the pitch rate damped [SRC-02
/// `CM_ENTRY_DIGITAL_AUTOPILOT` CM/RCS, yaw and pitch autopilots]. `bank_rate` is the rate
/// about −u (positive increases ROLL), `rates` the body rates (p, q, r). Returns the jets'
/// rotation signs (roll, pitch, yaw).
pub fn atmospheric(error: f64, bank_rate: f64, rates: Vector) -> [i8; 3] {
    let mut jets = [0i8; 3];
    if error.abs() <= XMIN {
        if bank_rate.abs() > ROLL_RATE_DEADBAND {
            jets[0] = -sgn(bank_rate) as i8;
        }
    } else {
        let braking = (2.0 * ROLL_ACCELERATION * (error.abs() - XMIN / 2.0)).sqrt();
        let wanted = sgn(error) * braking.min(ROLL_RATE_LIMIT);
        let gap = wanted - bank_rate;
        if gap.abs() > ROLL_RATE_TOLERANCE {
            jets[0] = sgn(gap) as i8;
        }
    }
    // YAW ERROR = RREL − PREL TAN(ALFA).
    let yaw = rates[2] - rates[0] * tan(NOMINAL_TRIM);
    if yaw.abs() > RATE_DEADBAND {
        jets[2] = -sgn(yaw) as i8;
    }
    if rates[1].abs() > RATE_DEADBAND {
        jets[1] = -sgn(rates[1]) as i8;
    }
    jets
}

/// tan(x) from the deterministic sine and cosine.
fn tan(x: f64) -> f64 {
    sin(x) / cos(x)
}

/// The attitude error from `body` to `target` (both body axes as columns), body axes, rad:
/// half the sum of the cross products of the present and wanted axes.
pub fn attitude_error(body: &Matrix, target: &Matrix) -> Vector {
    let column = |m: &Matrix, k: usize| [m[0][k], m[1][k], m[2][k]];
    let mut e = [0.0; 3];
    for k in 0..3 {
        e = add(e, cross(column(body, k), column(target, k)));
    }
    let e = scale(e, 0.5);
    [
        dot(column(body, 0), e),
        dot(column(body, 1), e),
        dot(column(body, 2), e),
    ]
}

// ---- P61–P67 -------------------------------------------------------------------------------

/// P62's wait from 45° off the entry attitude to P63, s (NSEC: 65° at 3°/s).
pub const P62_WAIT: f64 = 21.0;
/// The attitude error under which P62 hands over to P63, rad (|cos α| ≥ cos 45°).
pub const P62_ANGLE: f64 = PI / 4.0;
/// P62's checklist code: CM/SM separation (V50N25 R1 00041).
pub const SEPARATION_CHECKLIST: u32 = 0o41;

/// Where P61–P67 stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// P61: V06N61 flashing, the target and HEADSUP (V25 loads them).
    Target,
    /// P61: V06N60 flashing, GMAX, VPRED, GAMMAEI.
    Predicted,
    /// P61: V06N63 flashing, RTGO, VIO, TTE.
    Ems,
    /// P62: V50N25 00041 flashing, CM/SM separation.
    Separation,
    /// P62: V06N61 flashing again; the entry DAP holds the attitude.
    Confirm,
    /// P62: V06N22, the desired gimbal angles, while the CM turns to the entry attitude.
    Turn,
    /// P63 to P67: the guidance's displays.
    Guided,
    /// V16N67 flashing: steering ended; PRO ends the entry.
    Ended,
}

/// What a PRO did to the entry programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Taken.
    Done,
    /// The entry ended: P00.
    Ended,
}

/// What the entry programs read at a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Context {
    /// Ground elapsed time (the computer clock), s.
    pub get: f64,
    /// The step, s.
    pub dt: f64,
    /// The state vector (position, m, and velocity, m/s), stable-member axes.
    pub nav: Option<(Vector, Vector)>,
    /// The body-to-stable matrix the CDUs give.
    pub body: Matrix,
    /// The body rates, rad/s.
    pub rates: Vector,
    /// REFSMMAT: the stable member's axes in the reference frame, one per row.
    pub refsmmat: Matrix,
    /// The ΔV the PIPAs sensed over the step, stable-member axes, m/s.
    pub dv: Vector,
}

impl Context {
    /// The state vector in the reference frame.
    fn reference(&self) -> Option<(Vector, Vector)> {
        let m = &self.refsmmat;
        let t = |v: Vector| {
            [
                m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
                m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
                m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
            ]
        };
        self.nav.map(|(r, v)| (t(r), t(v)))
    }

    /// The Earth's pole in stable-member axes.
    fn pole(&self) -> Vector {
        [
            self.refsmmat[0][2],
            self.refsmmat[1][2],
            self.refsmmat[2][2],
        ]
    }
}

/// P61–P67 on the simplified CMC: the displays, the guidance on its two-second cycle and the
/// entry DAP on its tenth of a second [SRC-02 `P61-P67.agc`].
#[derive(Clone, Debug, PartialEq)]
pub struct Reentry {
    /// The major mode, 61 to 67.
    pub program: u8,
    /// Where the programs stand.
    pub stage: Stage,
    /// The pad loads and the crew's N61.
    pub pad: Pad,
    /// S61.2's predictions (N60, N63).
    pub predictions: Option<Predictions>,
    /// The guidance, from P63.
    pub guidance: Option<Guidance>,
    /// V16N69 flashing: P65's up-control solution, until PRO.
    pub n69: bool,
    /// The entry DAP is on (CM/DAPON at the PRO on 00041).
    pub dap_on: bool,
    /// The attitude held between separation and the turn (body to stable).
    pub hold: Option<Matrix>,
    /// The entry attitude for the present state and roll command (body to stable): N22.
    pub entry_attitude: Option<Matrix>,
    /// When P62 hands over to P63, GET s.
    pub p63_at: Option<f64>,
    /// The roll angle last read, rad (Comanche's convention).
    pub roll: f64,
    /// The jets the DAP holds until its next cycle (roll, pitch, yaw).
    pub jets: [i8; 3],
    dap_clock: f64,
    cycle_clock: f64,
    sensed: Vector,
}

impl Reentry {
    /// P61 (V37E61E): HEADSUP preloaded to lift up, V06N61 flashing.
    pub fn p61(pad: &Pad, ctx: &Context) -> Self {
        let mut pad = *pad;
        pad.headsup = -1;
        let mut r = Self::at(61, Stage::Target, pad);
        r.predict(ctx);
        r
    }

    /// P62 (V37E62E): V50N25 00041 flashing.
    pub fn p62(pad: &Pad) -> Self {
        Self::at(62, Stage::Separation, *pad)
    }

    fn at(program: u8, stage: Stage, pad: Pad) -> Self {
        Reentry {
            program,
            stage,
            pad,
            predictions: None,
            guidance: None,
            n69: false,
            dap_on: false,
            hold: None,
            entry_attitude: None,
            p63_at: None,
            roll: 0.0,
            jets: [0; 3],
            dap_clock: 0.0,
            cycle_clock: 0.0,
            sensed: [0.0; 3],
        }
    }

    /// S61.2 from the present state.
    fn predict(&mut self, ctx: &Context) {
        self.predictions = ctx
            .reference()
            .and_then(|(r, v)| predictions(r, v, ctx.get, &self.pad));
    }

    /// The display the programs ask for: verb, noun, flashing.
    pub fn request(&self) -> (u8, u8, bool) {
        match self.stage {
            Stage::Target | Stage::Confirm => (6, 61, true),
            Stage::Predicted => (6, 60, true),
            Stage::Ems => (6, 63, true),
            Stage::Separation => (50, 25, true),
            Stage::Turn => (6, 22, false),
            Stage::Ended => (16, 67, true),
            Stage::Guided if self.n69 => (16, 69, true),
            Stage::Guided => match self.program {
                63 => (6, 64, false),
                66 => (6, 22, false),
                67 => (6, 66, false),
                _ => (6, 74, false),
            },
        }
    }

    /// The roll command, rad (Comanche's convention): the guidance's, or HEADSUP's before it.
    pub fn rollc(&self) -> f64 {
        match &self.guidance {
            Some(g) => g.rollc,
            None if self.pad.headsup > 0 => PI,
            None => 0.0,
        }
    }

    /// PRO (V33) on the flashing display.
    pub fn proceed(&mut self, ctx: &Context) -> Outcome {
        match self.stage {
            Stage::Target => {
                self.predict(ctx);
                self.stage = Stage::Predicted;
            }
            Stage::Predicted => self.stage = Stage::Ems,
            Stage::Ems => {
                self.program = 62;
                self.stage = Stage::Separation;
            }
            Stage::Separation => {
                // CM/DAPON: the entry DAP holds the attitude; the crew separates.
                self.dap_on = true;
                self.hold = Some(ctx.body);
                self.stage = Stage::Confirm;
            }
            Stage::Confirm => {
                // ROLLC from HEADSUP, ALFACOM = ALFAPAD, BETACOM = 0: the turn.
                self.hold = None;
                self.stage = Stage::Turn;
                if let Some(target) = self.attitude_now(ctx)
                    && attitude_angle(&ctx.body, &target) <= P62_ANGLE
                {
                    self.p63_at = Some(ctx.get);
                }
            }
            Stage::Guided if self.n69 => self.n69 = false,
            Stage::Ended => return Outcome::Ended,
            _ => {}
        }
        Outcome::Done
    }

    /// The entry attitude for the present state and roll command, body to stable.
    fn attitude_now(&self, ctx: &Context) -> Option<Matrix> {
        let (r, v) = ctx.nav?;
        let relative = sub(v, earth_wind(r, ctx.pole()));
        Some(entry_attitude(r, relative, self.rollc(), self.pad.alfa))
    }

    /// One step: P62's hand-over, P63's start, the guidance every two seconds, the entry DAP
    /// every tenth of a second. The jets' rotation signs (roll, pitch, yaw), or `None` while
    /// the entry DAP is off.
    pub fn step(&mut self, ctx: &Context) -> Option<[i8; 3]> {
        self.entry_attitude = self.attitude_now(ctx);
        if self.stage == Stage::Turn {
            if self.p63_at.is_none()
                && let Some(target) = self.entry_attitude
                && attitude_angle(&ctx.body, &target) <= P62_ANGLE
            {
                self.p63_at = Some(ctx.get + P62_WAIT);
            }
            if let Some(at) = self.p63_at
                && ctx.get >= at
                && let Some((r, v)) = ctx.reference()
            {
                // P63: STARTENT.
                let pass = Pass {
                    get: ctx.get,
                    position: r,
                    velocity: v,
                    sensed: 0.0,
                    dt: CYCLE,
                };
                self.guidance = Some(Guidance::start(&self.pad, &pass));
                self.program = 63;
                self.stage = Stage::Guided;
                self.cycle_clock = 0.0;
                self.sensed = [0.0; 3];
            }
        }
        if matches!(self.stage, Stage::Guided | Stage::Ended) {
            self.guide(ctx);
        }
        if !self.dap_on {
            return None;
        }
        self.dap_clock += ctx.dt;
        if self.dap_clock + 1e-9 >= DAP_PERIOD {
            self.dap_clock = 0.0;
            self.jets = self.dap(ctx);
        }
        Some(self.jets)
    }

    /// The guidance's two-second cycle on the ΔV the PIPAs sensed over it.
    fn guide(&mut self, ctx: &Context) {
        self.cycle_clock += ctx.dt;
        self.sensed = add(self.sensed, ctx.dv);
        if self.cycle_clock + 1e-9 < CYCLE {
            return;
        }
        let dt = self.cycle_clock;
        let sensed = norm(self.sensed);
        self.cycle_clock = 0.0;
        self.sensed = [0.0; 3];
        let (Some(g), Some((r, v))) = (&mut self.guidance, ctx.reference()) else {
            return;
        };
        let events = g.pass(&Pass {
            get: ctx.get,
            position: r,
            velocity: v,
            sensed,
            dt,
        });
        for e in events {
            match e {
                Event::P64 => self.program = 64,
                Event::P65 => {
                    self.program = 65;
                    self.n69 = true;
                }
                Event::P66 => self.program = 66,
                Event::P67 => {
                    self.program = 67;
                    self.n69 = false;
                }
                Event::SteerOff => self.stage = Stage::Ended,
            }
        }
    }

    /// The entry DAP's cycle: the attitude held (after separation), the entry attitude held in
    /// three axes before 0.05 g, the roll steered and the pitch and yaw damped after.
    fn dap(&mut self, ctx: &Context) -> [i8; 3] {
        let Some((r, v)) = ctx.nav else {
            return [0; 3];
        };
        let relative = sub(v, earth_wind(r, ctx.pole()));
        self.roll = roll_angle(&ctx.body, r, relative);
        let atmosphere = self.guidance.as_ref().is_some_and(|g| g.gsw05);
        if atmosphere && matches!(self.stage, Stage::Guided | Stage::Ended) {
            let shortest = self.guidance.as_ref().is_none_or(|g| g.latsw);
            let error = roll_error(self.rollc(), self.roll, shortest);
            // The rate about −u, the axis a positive roll turns the lift about.
            let u = unit(relative);
            let b = &ctx.body;
            let u_body = [
                b[0][0] * u[0] + b[1][0] * u[1] + b[2][0] * u[2],
                b[0][1] * u[0] + b[1][1] * u[1] + b[2][1] * u[2],
                b[0][2] * u[0] + b[1][2] * u[1] + b[2][2] * u[2],
            ];
            let bank_rate = -dot(ctx.rates, u_body);
            return atmospheric(error, bank_rate, ctx.rates);
        }
        let target = match (self.stage, self.hold) {
            (Stage::Confirm, Some(h)) => h,
            _ => match self.entry_attitude {
                Some(t) => t,
                None => return [0; 3],
            },
        };
        let e = attitude_error(&ctx.body, &target);
        [
            exo_axis(e[0], ctx.rates[0]),
            exo_axis(e[1], ctx.rates[1]),
            exo_axis(e[2], ctx.rates[2]),
        ]
    }
}

#[cfg(test)]
#[path = "entry_tests.rs"]
mod tests;
