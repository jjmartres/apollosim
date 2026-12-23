//! Lunar landing guidance: the ignition algorithm and the braking and approach phases of P63 and
//! P64 [SRC-01 `LUNAR_LANDING_GUIDANCE_EQUATIONS.agc`, `THE_LUNAR_LANDING.agc`,
//! `THROTTLE_CONTROL_ROUTINES.agc`], with the Apollo 11 targets and constants [SRC-26].
//!
//! Every 2 s, after the navigation cycle, a guidance pass:
//!
//! - expresses the state in the guidance frame CG (X up through the landing site, Z downrange,
//!   Y across): RG = CG (R − LAND), VG = CG V (CALCRGVG; the Moon does not rotate here);
//! - solves the time to go TTF (negative) from the phase's cubic
//!   J*·t³ + A*·t² + (V* + 6 VGz)·t + 24 (RDGz − RGz) = 0 (TTF/8CL, ROOTPSRS), from the last value
//!   advanced by the elapsed time (TTFINCR);
//! - computes the commanded acceleration with the lead-time compensation of QUADGUID: with
//!   q = (TTF + 2.2 s)/TTF,
//!   ACG = (6q² − 6q + 1) ADG + 6 ((4q² − 3q) VDG + (2q² − q) VG)/TTF + 12 (3q² − 2q)(RDG − RG)/TTF²,
//!   which is the published quadratic guidance for q = 1;
//! - removes gravity, AFC = ACG − g, and keeps the deceleration downrange within what the engine
//!   can give, AFCz ≥ −√((HIGHESTF/m)² − AFCx² − AFCy²) (AFCCALC);
//! - erects the frame for the next pass, unless TTF is within the phase's TCGF of its end
//!   (CGCALC), and switches phase when TTF passes −TEND (EXTLOGIC): the approach starts with TTF
//!   moved by DELTTFAP (STARTP64), and after it P65 nulls the velocity toward V2FG with the time
//!   constant TAUVERT in the frozen frame (VERTGUID).
//!
//! In P66 the guidance pass is not flown: [`rod_acceleration`] gives the thrust for the crew's
//! commanded altitude rate (RODCOMP). [`coordinates`] gives N43's latitude and longitude.
//!
//! The site LAND moves with redesignation (REDESIG); the LPD angle (LOOKANGL) and the time left to
//! redesignate (TREDES, TDISPSET) are given for the displays, and the window vector for the
//! autopilot (EXBRAK, EXNORM).
//!
//! The throttle stays at the fixed throttle position (FTP) until the needed thrust m·|AFC| falls
//! below LOWCRIT, then follows it, and returns to the FTP above HIGHCRIT.
//!
//! Simplifications: the frame leaves out CGCALC's GAINBRAK term (a velocity term that only turns
//! the frame toward the predicted crossrange; its scaling is ambiguous and our trajectories are
//! in-plane), the throttle lag compensation (THROTLAG) is not modelled, and the ignition
//! algorithm starts from a fixed guess instead of TLAND − GUIDDURN.

use std::time::Duration;

use super::navigation::{Matrix, StateVector, coast, lunar_gravity};
use crate::trig::{asin, atan2, cos, sin};

/// One degree, rad.
const DEG: f64 = std::f64::consts::PI / 180.0;

/// One foot, m.
const FT: f64 = 0.3048;
/// One pound-force, N.
const LBF: f64 = 4.448_221_615_260_5;

/// The landing site, stable-member axes: RLS, the site on the simulation's +X axis [SRC-26].
pub const LANDING_SITE: [f64; 3] = [1_735_016.737_308_750_6, 0.0, 0.0];
/// The descent engine's rated thrust, N (10,500 lbf), the throttle command's unit.
pub const RATED_THRUST: f64 = 10_500.0 * LBF;
/// The largest thrust guidance counts on, N: HIGHESTF, 4.34546769 B-12 [SRC-01].
pub const HIGHESTF: f64 = 43_454.676_9;
/// Below this needed thrust the throttle leaves the FTP, N (LOWCRIT, 5,985 lbf) [SRC-26].
pub const LOWCRIT: f64 = 5_985.0 * LBF;
/// Above this needed thrust the throttle returns to the FTP, N (HIGHCRIT, 6,615 lbf) [SRC-26].
pub const HIGHCRIT: f64 = 6_615.0 * LBF;
/// The minimum throttle command, a fraction of rated thrust.
pub const MIN_THROTTLE: f64 = 0.1;
/// The throttle command at the FTP: full, the engine's stop holds it at the FTP.
pub const FTP_COMMAND: f64 = 1.0;
/// LEADTIME, s: how far guidance is projected forward (−220 cs) [SRC-26].
pub const LEADTIME: f64 = -2.2;
/// ZOOMTIME, s: throttle-up after the nominal ignition, and the ignition algorithm's evaluation
/// point after TIG [SRC-26].
pub const ZOOMTIME: Duration = Duration::from_secs(26);

/// The ignition criterion of the Apollo 11 load [SRC-26]: RIGNX, RIGNZ (m), KIGNX, KIGNY (1/m),
/// KIGNV (s), VIGN (m/s).
const RIGNX: f64 = -39_782.453_328;
const RIGNZ: f64 = -436_655.657;
const KIGNX: f64 = -0.617_631;
const KIGNY: f64 = -2.477_034_120_7e-6;
const KIGNV: f64 = -410.0;
const VIGN: f64 = 16.902_562_08 * 100.0;
/// DDUMCRIT, s: the ignition algorithm's convergence criterion (8 cs).
const DDUMCRIT: f64 = 0.08;
/// The ignition algorithm's first guess of TIG + ZOOMTIME, from the state vector's epoch.
const FIRST_GUESS: f64 = 600.0;
/// The first guess of the braking phase's time to go, s.
const FIRST_TTF: f64 = -600.0;
/// DELTTFAP: added to the time to go when the approach phase starts, s [SRC-26: −110 s].
pub const DELTTFAP: f64 = -110.0;
/// How long before the braking phase's end the antenna goes to position 2 (HIGATASK,
/// "APPROXIMATELY 6 SECS PRIOR TO HIGATE"), s.
pub const HIGATE_LEAD: f64 = 6.0;
/// V2FG: the velocity P65 nulls toward, guidance frame, m/s (−3 ft/s up) [SRC-26].
pub const V2FG: Vector = [-3.0 * FT, 0.0, 0.0];
/// TAUVERT: P65's velocity-nulling time constant, s [SRC-26].
pub const TAUVERT: f64 = 10.0;
/// AZEACH: the azimuth step of one hand-controller click, rad (2°) [SRC-01].
pub const AZEACH: f64 = 0.034_91;
/// ELEACH: the elevation step of one hand-controller click, rad (0.5°) [SRC-01].
pub const ELEACH: f64 = 0.008_73;
/// DEPRCRIT: the least depression of a redesignated line of sight [SRC-01].
const DEPRCRIT: f64 = -0.02;
/// PROJMAX: sin 25° [SRC-01].
const PROJMAX: f64 = 0.422_62;
/// PROJMIN: sin 15° [SRC-01].
const PROJMIN: f64 = 0.258_82;
/// TCGFAPPR + 4 s: TREDES is zero two passes before the approach frame freezes [SRC-01 TDISPSET].
const TREDES_END: f64 = 34.0;
/// RODSCALE: the commanded altitude rate change of one ROD click, m/s (1 ft/s) [SRC-26].
pub const RODSCALE: f64 = FT;
/// TAUROD: the P66 altitude-rate time constant, s [SRC-26].
pub const TAUROD: f64 = 1.5;
/// LAG/TAU: the throttle lag over TAUROD [SRC-26].
pub const LAG_TAU: f64 = 0.413_333;
/// MINFORCE: the least thrust P66 commands, N (980 lbf) [SRC-26].
pub const MINFORCE: f64 = 980.0 * LBF;
/// MAXFORCE: the most thrust P66 commands, N (6300 lbf) [SRC-26].
pub const MAXFORCE: f64 = 6_300.0 * LBF;
/// DELQFIX: the altitude data reasonableness limit after high gate, m (200 ft) [SRC-26].
pub const DELQFIX: f64 = 200.0 * FT;

/// A 3-vector.
type Vector = [f64; 3];

/// The targets of a landing phase, guidance frame [SRC-26].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Targets {
    /// RDG, m.
    pub position: Vector,
    /// VDG, m/s.
    pub velocity: Vector,
    /// ADG, m/s².
    pub acceleration: Vector,
    /// The time-to-go cubic's coefficients J*, A*, V* (JDG2TTF, ADG2TTF, VDG2TTF).
    pub cubic: [f64; 3],
    /// TEND, s: the phase ends when TTF passes −TEND.
    pub end: f64,
    /// TCGF, s: the frame is no longer erected once TTF passes −TCGF.
    pub frame_freeze: f64,
}

/// The braking phase (P63): RBRFG, VBRFG, ABRFG, JBRFG*, ABRFG*, VBRFG*, TENDBRAK, TCGFBRAK.
pub const BRAKING: Targets = Targets {
    position: [171.835 * FT, 0.0, -10_678.596 * FT],
    velocity: [-105.876 * FT, 0.0, -1.040 * FT],
    acceleration: [0.6241 * FT, 0.0, -9.1044 * FT],
    cubic: [-0.018_826_77 * FT, -54.6264 * FT, -18.72 * FT],
    end: 62.0,
    frame_freeze: 30.0,
};

/// The approach phase (P64): RAPFG, VAPFG, AAPFG, JAPFG*, AAPFG*, VAPFG*, TENDAPPR, TCGFAPPR.
pub const APPROACH: Targets = Targets {
    position: [111.085 * FT, 0.0, -26.794 * FT],
    velocity: [-4.993 * FT, 0.0, 0.248 * FT],
    acceleration: [-0.2624 * FT, 0.0, -0.5120 * FT],
    cubic: [0.001_807_72 * FT, -3.072 * FT, 4.464 * FT],
    end: 12.0,
    frame_freeze: 30.0,
};

/// The landing phase guidance is flying.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// P63, towards high gate.
    #[default]
    Braking,
    /// P64, towards low gate.
    Approach,
    /// P65, velocity nulling.
    Vertical,
    /// P66, rate of descent: the crew's commanded altitude rate, flown by [`rod_acceleration`].
    Rod,
}

impl Phase {
    /// The phase's targets.
    pub fn targets(self) -> &'static Targets {
        match self {
            Phase::Braking => &BRAKING,
            Phase::Approach | Phase::Vertical | Phase::Rod => &APPROACH,
        }
    }
}

fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn sub(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn norm(a: Vector) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: Vector) -> Option<Vector> {
    let n = norm(a);
    (n > 0.0).then(|| a.map(|c| c / n))
}

/// `m` times `v`.
fn apply(m: &Matrix, v: Vector) -> Vector {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

/// The transpose of `m` times `v`: back from the guidance frame.
fn apply_t(m: &Matrix, v: Vector) -> Vector {
    std::array::from_fn(|i| m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2])
}

/// The guidance frame for the LM at `position` and the landing `site`, by rows: X up through the
/// site, Y normal to the site and the LM, Z = X × Y downrange (CGCALC without its velocity term);
/// `None` when the LM is right above the site.
pub fn frame(site: Vector, position: Vector) -> Option<Matrix> {
    let x = unit(site)?;
    let y = unit(cross(sub(site, position), site))?;
    Some([x, y, cross(x, y)])
}

/// The time to go of `targets` for the guidance-frame state `rg`, `vg`, from `guess`: Newton's
/// method on the phase's cubic (ROOTPSRS).
pub fn time_to_go(targets: &Targets, guess: f64, rg: Vector, vg: Vector) -> f64 {
    let [j, a, v] = targets.cubic;
    let b = v + 6.0 * vg[2];
    let c = 24.0 * (targets.position[2] - rg[2]);
    let mut t = guess;
    for _ in 0..20 {
        let f = ((j * t + a) * t + b) * t + c;
        let d = (3.0 * j * t + 2.0 * a) * t + b;
        if d == 0.0 {
            break;
        }
        let step = f / d;
        t -= step;
        if step.abs() < 1e-6 {
            break;
        }
    }
    t
}

/// The commanded acceleration ACG of quadratic guidance with QUADGUID's lead-time compensation,
/// guidance frame, for the time to go `ttf` (negative) and the guidance-frame state `rg`, `vg`.
pub fn acceleration(targets: &Targets, ttf: f64, rg: Vector, vg: Vector) -> Vector {
    // "SAFEGUARD THE COMPUTATIONS ... BY FORCING -TTF*LEADTIME > OR = ZERO".
    let q = if ttf < 0.0 {
        ((ttf - LEADTIME) / ttf).max(0.0)
    } else {
        0.0
    };
    let c_vg = 2.0 * q * q - q;
    let c_r = 3.0 * q * q - 2.0 * q;
    let c_vdg = 4.0 * q * q - 3.0 * q;
    let c_adg = 6.0 * q * q - 6.0 * q + 1.0;
    std::array::from_fn(|i| {
        let v = 6.0 * (c_vdg * targets.velocity[i] + c_vg * vg[i]) / ttf;
        let r = 12.0 * c_r * (targets.position[i] - rg[i]) / (ttf * ttf);
        c_adg * targets.acceleration[i] + if ttf < 0.0 { v + r } else { 0.0 }
    })
}

/// The commanded thrust acceleration AFC, guidance frame, from ACG and the gravity `g` (guidance
/// frame), the downrange deceleration limited to what HIGHESTF gives the mass `mass` (AFCCALC).
/// Also returns |AFC| before the limit, which the throttle uses.
pub fn thrust_acceleration(acg: Vector, g: Vector, mass: f64) -> (Vector, f64) {
    let mut afc = sub(acg, g);
    let magnitude = norm(afc);
    let total = HIGHESTF / mass;
    let h2 = total * total - afc[0] * afc[0] - afc[1] * afc[1];
    let horizontal = if h2 > 0.0 { h2.sqrt() } else { 0.0 };
    if afc[2] + horizontal < 0.0 {
        afc[2] = -horizontal;
    }
    (afc, magnitude)
}

/// The throttle: at the FTP or following the needed thrust (THROTTLE_CONTROL_ROUTINES).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throttle {
    /// Whether the throttle is held at the FTP.
    pub ftp: bool,
}

impl Default for Throttle {
    fn default() -> Self {
        Throttle { ftp: true }
    }
}

impl Throttle {
    /// The thrust command, a fraction of rated thrust, for the needed thrust `fcomp` (N).
    pub fn command(&mut self, fcomp: f64) -> f64 {
        if self.ftp && fcomp < LOWCRIT {
            self.ftp = false;
        } else if !self.ftp && fcomp > HIGHCRIT {
            self.ftp = true;
        }
        if self.ftp {
            FTP_COMMAND
        } else {
            (fcomp / RATED_THRUST).max(MIN_THROTTLE)
        }
    }
}

/// The landing guidance state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    /// The phase being flown.
    pub phase: Phase,
    /// The time to go of the phase, s (negative); `None` before the first pass of a phase.
    pub ttf: Option<f64>,
    /// The guidance frame, by rows.
    pub frame: Option<Matrix>,
    /// The commanded thrust acceleration, stable-member axes, m/s².
    pub afc: Vector,
    /// The needed thrust m·|AFC|, N.
    pub fcomp: f64,
    /// The throttle.
    pub throttle: Throttle,
    /// The epoch of the last pass.
    pub epoch: Option<Duration>,
    /// The landing site LAND, stable-member axes, m; moved by redesignation.
    pub site: Vector,
}

impl Default for Landing {
    fn default() -> Self {
        Landing {
            phase: Phase::Braking,
            ttf: None,
            frame: None,
            afc: [0.0; 3],
            fcomp: 0.0,
            throttle: Throttle::default(),
            epoch: None,
            site: LANDING_SITE,
        }
    }
}

impl Landing {
    /// One guidance pass on the navigated `state` for the LM `mass`; returns whether the phase
    /// switched. The approach starts with the time to go moved by DELTTFAP (STARTP64); P65 follows
    /// the approach and nulls the velocity toward V2FG in the frozen frame (VERTGUID).
    pub fn pass(&mut self, state: &StateVector, mass: f64) -> bool {
        let targets = self.phase.targets();
        let elapsed = self
            .epoch
            .map_or(0.0, |e| state.epoch.saturating_sub(e).as_secs_f64());
        self.epoch = Some(state.epoch);
        let Some(cg) = self.frame.or_else(|| frame(self.site, state.position)) else {
            return false;
        };
        let rg = apply(&cg, sub(state.position, self.site));
        let vg = apply(&cg, state.velocity);
        let g = apply(&cg, lunar_gravity(state.position));
        if self.phase == Phase::Rod {
            return false;
        }
        if self.phase == Phase::Vertical {
            let acg: Vector = std::array::from_fn(|i| (V2FG[i] - vg[i]) / TAUVERT);
            let (afc, magnitude) = thrust_acceleration(acg, g, mass);
            self.afc = apply_t(&cg, afc);
            self.fcomp = mass * magnitude;
            return false;
        }
        let guess = self.ttf.map_or(FIRST_TTF, |t| t + elapsed);
        let ttf = time_to_go(targets, guess, rg, vg);
        let acg = acceleration(targets, ttf, rg, vg);
        let (afc, magnitude) = thrust_acceleration(acg, g, mass);
        self.afc = apply_t(&cg, afc);
        self.fcomp = mass * magnitude;
        self.ttf = Some(ttf);
        self.frame = if ttf < -targets.frame_freeze {
            frame(self.site, state.position).or(Some(cg))
        } else {
            Some(cg)
        };
        if ttf > -targets.end {
            match self.phase {
                Phase::Braking => {
                    self.phase = Phase::Approach;
                    self.ttf = Some(ttf + DELTTFAP);
                }
                _ => self.phase = Phase::Vertical,
            }
            return true;
        }
        false
    }

    /// The window direction for the autopilot, stable-member axes, for the LM at `position` with
    /// its thrust axis along `xnb`: up in the braking phase (EXBRAK); in the approach, downrange
    /// blended with the line of sight to the site by PROJ = (UNIT(LAND − R) × XNB)·CGY (EXNORM);
    /// `None` in P65, where the last one stays.
    pub fn window(&self, position: Vector, xnb: Vector) -> Option<Vector> {
        match self.phase {
            Phase::Braking => unit(position),
            Phase::Approach => {
                let cg = self.frame?;
                let u = unit(sub(self.site, position))?;
                let proj = dot(cross(u, xnb), cg[1]);
                let a = (PROJMAX - proj).max(0.0);
                let b = (proj - PROJMIN).max(0.0);
                Some(std::array::from_fn(|i| a * cg[2][i] + b * u[i]))
            }
            Phase::Vertical | Phase::Rod => None,
        }
    }

    /// Moves the site `distance` metres downrange over its sphere: a rotation about the
    /// stable member's Y axis, from X towards Z (downrange). The ground's landing site update
    /// (APS-106): Apollo 12's Noun 69 correction, uplinked here, as Luminary099 has no Noun 69.
    pub fn shift_downrange(&mut self, distance: f64) {
        let radius = norm(self.site);
        if radius == 0.0 {
            return;
        }
        let (s, c) = (sin(distance / radius), cos(distance / radius));
        let [x, y, z] = self.site;
        self.site = [x * c - z * s, y, x * s + z * c];
    }

    /// Moves the site by the azimuth `az` and elevation `el` increments (rad) seen from the LM at
    /// `position` with its Y axis along `ynb` (REDESIG): the line of sight
    /// d = UNIT(LAND − R) + AZ·YNB − EL·(UNIT(LAND − R) × YNB), kept DEPRCRIT below the horizontal,
    /// meets the site's level; the site keeps its radius.
    pub fn redesignate(&mut self, position: Vector, ynb: Vector, az: f64, el: f64) {
        let Some(u) = unit(sub(self.site, position)) else {
            return;
        };
        let uy = cross(u, ynb);
        let mut d: Vector = std::array::from_fn(|i| u[i] + az * ynb[i] - el * uy[i]);
        if d[0] - DEPRCRIT >= 0.0 {
            d[0] = DEPRCRIT;
        }
        let k = (self.site[0] - position[0]) / d[0];
        if let Some(n) = unit(std::array::from_fn(|i| position[i] + k * d[i])) {
            let radius = norm(self.site);
            self.site = n.map(|c| c * radius);
        }
    }
}

/// The P66 thrust acceleration /AFC/, m/s² (RODCOMP): the vertical acceleration that brings the
/// altitude rate `hdot` to `vdgvert` in TAUROD, plus the gravity `g` (magnitude), over the thrust
/// axis's vertical component `cos`; then lead for the throttle lag, LAG/TAU times its difference
/// from the `measured` thrust acceleration; within MINFORCE and MAXFORCE for the `mass`.
pub fn rod_acceleration(
    vdgvert: f64,
    hdot: f64,
    g: f64,
    cos: f64,
    measured: f64,
    mass: f64,
) -> f64 {
    let a = ((vdgvert - hdot) / TAUROD + g) / cos.max(0.1);
    let afc = a + LAG_TAU * (a - measured);
    afc.clamp(MINFORCE / mass, MAXFORCE / mass)
}

/// RLS: the Apollo 11 landing site, Moon-fixed, m [SRC-26]; its radius is [`LANDING_SITE`]'s.
const RLS: Vector = [1_588_471.994, 697_547.495_4, 21_616.999_8];

/// The landing site's radius, m (|RLS|).
pub fn site_radius() -> f64 {
    norm(RLS)
}

/// The latitude and longitude, degrees, of the LM at `position` (LAT-LONG): the site's (from RLS)
/// moved by the LM's angle from the site, the guidance frame's across axis (Y) taken as north and
/// downrange (Z) as west, as Apollo 11 approached.
pub fn coordinates(position: Vector) -> (f64, f64) {
    let r = norm(RLS);
    let latitude = asin(RLS[2] / r) / DEG;
    let longitude = atan2(RLS[1], RLS[0]) / DEG;
    let horizontal = (position[0] * position[0] + position[2] * position[2]).sqrt();
    (
        latitude + atan2(position[1], horizontal) / DEG,
        longitude - atan2(position[2], position[0]) / DEG,
    )
}

/// The LPD angle (LOOKANGL), degrees: the depression of the line of sight to the `site` from the
/// LM at `position` below the plane normal to the thrust axis `xnb`, arcsin(UNIT(R − LAND)·XNB).
pub fn lpd_angle(site: Vector, position: Vector, xnb: Vector) -> f64 {
    unit(sub(position, site)).map_or(0.0, |u| asin(dot(u, xnb).clamp(-1.0, 1.0)) / DEG)
}

/// The time left to redesignate (TREDES), s: −TTF − 34 s within 0 and 99 (TDISPSET).
pub fn tredes(ttf: f64) -> f64 {
    (-ttf - TREDES_END).clamp(0.0, 99.0)
}

/// LRWH: the landing radar altitude weight [SRC-26].
pub const LRWH: f64 = 0.35;
/// LRHMAX: no altitude update above this altitude, m (50,000 ft) [SRC-26].
pub const LRHMAX: f64 = 50_000.0 * FT;
/// The altimeter beam in antenna position 1, body axes (HBEAMANT turned by LRALPHA 0.0163371759
/// and LRBETA1 0.0665287037 rev [SRC-26]); the same vector as the simulation's radar.
pub const BEAM_POSITION_1: Vector = [
    -0.715_322_881_441_634_6,
    -0.071_604_962_252_077_74,
    -0.695_115_751_375_318_8,
];
/// The altimeter beam in antenna position 2 (LRALPHA2 0.0161680555, LRBETA2 0.0001361111 rev).
pub const BEAM_POSITION_2: Vector = [
    -0.937_105_442_512_419_1,
    -0.035_397_581_696_052_234,
    -0.347_246_891_946_973_3,
];

/// The landing radar altitude update (POSUPDAT): the altitude from the slant range `slant` along
/// the body-axes `beam`, with the body-to-stable `attitude`, at the navigated `position`. Returns
/// ΔH (radar minus computed altitude, m) and the position correction (m, stable-member axes),
/// zero above [`LRHMAX`]: ΔH·LRWH·(1 − H/HMAX) along the local vertical.
pub fn altitude_update(
    slant: f64,
    beam: Vector,
    attitude: &Matrix,
    position: Vector,
) -> (f64, Vector) {
    let Some(up) = unit(position) else {
        return (0.0, [0.0; 3]);
    };
    let beam_sm = apply(attitude, beam);
    let measured = -slant * dot(beam_sm, up);
    let computed = norm(position) - norm(LANDING_SITE);
    let delta_h = measured - computed;
    if computed >= LRHMAX {
        return (delta_h, [0.0; 3]);
    }
    let k = delta_h * LRWH * (1.0 - computed / LRHMAX);
    (delta_h, up.map(|c| c * k))
}

/// The altitude data reasonableness test after high gate (POSUPDAT): ΔH within DELQFIX plus an
/// eighth of the computed altitude at `position`.
pub fn reasonable(delta_h: f64, position: Vector) -> bool {
    delta_h.abs() <= DELQFIX + (norm(position) - norm(LANDING_SITE)) / 8.0
}

/// The result of the ignition algorithm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ignition {
    /// The time of ignition.
    pub tig: Duration,
    /// The thrust direction at TIG + ZOOMTIME, stable-member axes, unit (R60VSAVE).
    pub direction: Vector,
    /// The landing site's distance out of the LM's orbital plane at ignition, m (OUTOFPLN): + to
    /// the right (north).
    pub crossrange: f64,
    /// The guidance frame at the evaluation point, the first pass's frame.
    pub frame: Matrix,
    /// The braking phase's time to go at the evaluation point, s (N61 before ignition).
    pub ttf: Option<f64>,
}

/// The ignition algorithm (IGNALG): the time of ignition such that the coasting state at
/// TIG + ZOOMTIME meets the Apollo 11 ignition criterion in the guidance frame, by Newton steps
/// DDUM, each after three guidance passes (?GUIDSUB); `None` if the frame cannot be erected.
pub fn ignition(state: StateVector, mass: f64) -> Option<Ignition> {
    let mut tdec = state.epoch.as_secs_f64() + FIRST_GUESS;
    let mut result = None;
    for _ in 0..8 {
        let at = coast(state, Duration::from_secs_f64(tdec.max(0.0)));
        let mut landing = Landing::default();
        let mut cg = frame(LANDING_SITE, at.position)?;
        let (mut rg, mut vg) = ([0.0; 3], [0.0; 3]);
        for _ in 0..3 {
            landing.frame = Some(cg);
            rg = apply(&cg, sub(at.position, LANDING_SITE));
            vg = apply(&cg, at.velocity);
            landing.epoch = None;
            landing.pass(&at, mass);
            cg = landing.frame.unwrap_or(cg);
        }
        let numerator = (RIGNZ - rg[2])
            + KIGNY * rg[1] * rg[1]
            + (rg[0] - RIGNX) * KIGNX
            + (norm(vg) - VIGN) * KIGNV;
        let ddum = numerator / (vg[2] - vg[0] * KIGNX);
        let normal = unit(cross(at.velocity, at.position)).unwrap_or([0.0; 3]);
        result = Some(Ignition {
            tig: Duration::from_secs_f64((tdec - ZOOMTIME.as_secs_f64()).max(0.0)),
            direction: unit(landing.afc).unwrap_or([1.0, 0.0, 0.0]),
            crossrange: dot(normal, LANDING_SITE),
            frame: cg,
            ttf: landing.ttf,
        });
        tdec += ddum;
        if ddum.abs() < DDUMCRIT {
            break;
        }
    }
    result
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::simplified::navigation::MU_MOON;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    /// The LM on a 15 × 110 km orbit, `before` seconds of coasting before perilune, perilune
    /// `downrange` metres before the site.
    pub(crate) fn pre_pdi(downrange: f64, before: u32) -> StateVector {
        let rp = LANDING_SITE[0] + 15_000.0;
        let ra = LANDING_SITE[0] + 110_000.0;
        let a = (rp + ra) / 2.0;
        let vp = (MU_MOON * (2.0 / rp - 1.0 / a)).sqrt();
        let th = -downrange / LANDING_SITE[0];
        let (s, c) = (crate::trig::sin(th), crate::trig::cos(th));
        // Fly backwards by reversing the velocity, then reverse it again.
        let back = coast(
            StateVector {
                position: [rp * c, 0.0, rp * s],
                velocity: [vp * s, 0.0, -vp * c],
                epoch: Duration::ZERO,
            },
            Duration::from_secs(u64::from(before)),
        );
        StateVector {
            position: back.position,
            velocity: back.velocity.map(|v| -v),
            epoch: Duration::ZERO,
        }
    }

    #[test]
    fn the_site_moves_downrange_over_its_sphere() {
        let mut landing = Landing::default();
        landing.shift_downrange(4_200.0 * FT);
        let radius = norm(LANDING_SITE);
        assert!((norm(landing.site) - radius).abs() < 1e-6);
        let arc = landing.site[2].atan2(landing.site[0]) * radius;
        assert!((arc - 4_200.0 * FT).abs() < 1e-6, "{arc}");
        assert_eq!(landing.site[1], 0.0);
        landing.shift_downrange(-4_200.0 * FT);
        assert!((landing.site[0] - radius).abs() < 1e-6 && landing.site[2].abs() < 1e-6);
    }

    #[test]
    fn the_frame_is_up_across_and_downrange() {
        // The LM before the site on −Z, moving +Z.
        let cg = frame(LANDING_SITE, [LANDING_SITE[0] + 10_000.0, 0.0, -400_000.0]).unwrap();
        assert_eq!(cg, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(frame(LANDING_SITE, LANDING_SITE.map(|c| c * 1.01)), None);
    }

    #[test]
    fn time_to_go_solves_the_cubic() {
        let rg = [10_000.0, 0.0, -300_000.0];
        let vg = [-20.0, 0.0, 1_200.0];
        let t = time_to_go(&BRAKING, FIRST_TTF, rg, vg);
        let [j, a, v] = BRAKING.cubic;
        let f = j * t * t * t
            + a * t * t
            + (v + 6.0 * vg[2]) * t
            + 24.0 * (BRAKING.position[2] - rg[2]);
        assert!(t < 0.0 && f.abs() < 1e-3, "{t} {f}");
        // At the target with the target velocity, the time to go is (nearly) zero: the other
        // root of t(A*·t + 24 VDGz) is at −0.46 s.
        let t0 = time_to_go(&BRAKING, -10.0, BRAKING.position, BRAKING.velocity);
        assert!(t0.abs() < 0.5, "{t0}");
    }

    #[test]
    fn without_lead_the_published_equation_is_recovered() {
        // Far from the end, q → 1: ACG ≈ ADG + 6(VDG + VG)/TTF + 12(RDG − RG)/TTF².
        let rg = [5_000.0, 100.0, -100_000.0];
        let vg = [-30.0, 2.0, 600.0];
        let ttf = -1.0e9;
        let acg = acceleration(&BRAKING, ttf, rg, vg);
        for i in 0..3 {
            let published = BRAKING.acceleration[i]
                + 6.0 * (BRAKING.velocity[i] + vg[i]) / ttf
                + 12.0 * (BRAKING.position[i] - rg[i]) / (ttf * ttf);
            assert!(close(acg[i], published, 1e-7), "{i}");
        }
        // The lead lowers the gains: q = (TTF + 2.2)/TTF.
        let ttf = -100.0;
        let q: f64 = 0.978;
        let acg = acceleration(&BRAKING, ttf, rg, vg);
        let expected = (6.0 * q * q - 6.0 * q + 1.0) * BRAKING.acceleration[2]
            + 6.0 * ((4.0 * q * q - 3.0 * q) * BRAKING.velocity[2] + (2.0 * q * q - q) * vg[2])
                / ttf
            + 12.0 * (3.0 * q * q - 2.0 * q) * (BRAKING.position[2] - rg[2]) / (ttf * ttf);
        assert!(close(acg[2], expected, 1e-9), "{} {expected}", acg[2]);
        // Within the lead time, only the target acceleration is left.
        assert_eq!(acceleration(&BRAKING, -1.0, rg, vg), BRAKING.acceleration);
        assert_eq!(acceleration(&BRAKING, 1.0, rg, vg), BRAKING.acceleration);
    }

    #[test]
    fn the_downrange_deceleration_is_limited() {
        let m = 10_000.0;
        let total = HIGHESTF / m;
        // Within the limit: unchanged.
        let (afc, mag) = thrust_acceleration([1.0, 0.0, -2.0], [-1.0, 0.0, 0.0], m);
        assert_eq!(afc, [2.0, 0.0, -2.0]);
        assert!(close(mag, 8.0_f64.sqrt(), 1e-12));
        // Beyond: the downrange part is cut, the vertical kept, |AFC| reported before the cut.
        let (afc, mag) = thrust_acceleration([1.0, 0.0, -10.0], [-1.0, 0.0, 0.0], m);
        assert_eq!(afc[0], 2.0);
        assert!(close(norm(afc), total, 1e-12));
        assert!(close(mag, 104.0_f64.sqrt(), 1e-12));
        // Positive downrange acceleration is not limited.
        let (afc, _) = thrust_acceleration([0.0, 0.0, 10.0], [0.0; 3], m);
        assert_eq!(afc, [0.0, 0.0, 10.0]);
        // A vertical need beyond the limit leaves no deceleration.
        let (afc, _) = thrust_acceleration([10.0, 0.0, -1.0], [0.0; 3], m);
        assert_eq!(afc, [10.0, 0.0, 0.0]);
    }

    #[test]
    fn the_throttle_has_hysteresis() {
        let mut t = Throttle::default();
        assert_eq!(t.command(9_000.0 * LBF), FTP_COMMAND);
        assert_eq!(t.command(6_000.0 * LBF), FTP_COMMAND);
        let c = t.command(5_900.0 * LBF);
        assert!(!t.ftp && close(c, 5_900.0 / 10_500.0, 1e-12));
        assert!(close(t.command(6_600.0 * LBF), 6_600.0 / 10_500.0, 1e-12));
        assert_eq!(t.command(100.0), MIN_THROTTLE);
        assert_eq!(t.command(6_700.0 * LBF), FTP_COMMAND);
        assert!(t.ftp);
    }

    #[test]
    fn the_phase_switches_at_tend() {
        let mut landing = Landing::default();
        // 50 s from the high-gate point: within TENDBRAK.
        let state = StateVector {
            position: [
                LANDING_SITE[0] + BRAKING.position[0] + 50.0 * 32.0,
                0.0,
                BRAKING.position[2] - 50.0 * 60.0,
            ],
            velocity: [-32.0, 0.0, 60.0],
            epoch: Duration::from_secs(100),
        };
        landing.ttf = Some(-50.0);
        assert!(landing.pass(&state, 10_000.0));
        assert_eq!(landing.phase, Phase::Approach);
        // STARTP64: the braking time to go moved by DELTTFAP.
        let ttf = landing.ttf.unwrap();
        assert!((-62.0 + DELTTFAP..-50.0 + DELTTFAP).contains(&ttf), "{ttf}");
        assert!(!landing.pass(&state, 10_000.0));
        assert_eq!(Phase::Approach.targets(), &APPROACH);
        // At TENDAPPR the approach gives way to P65.
        landing.ttf = Some(-5.0);
        landing.epoch = None;
        let low = StateVector {
            position: [
                LANDING_SITE[0] + APPROACH.position[0],
                0.0,
                APPROACH.position[2],
            ],
            velocity: APPROACH.velocity,
            epoch: Duration::from_secs(300),
        };
        assert!(landing.pass(&low, 10_000.0));
        assert_eq!(landing.phase, Phase::Vertical);
        assert_eq!(Phase::Vertical.targets(), &APPROACH);
    }

    #[test]
    fn the_site_is_at_the_apollo_11_coordinates() {
        let (lat, long) = coordinates(LANDING_SITE);
        assert!(
            close(lat, 0.713_88, 1e-4) && close(long, 23.707_77, 1e-4),
            "{lat} {long}"
        );
        // 1 km north (across) and 1 km west (downrange): +0.033°, −0.033°.
        let (n, w) = coordinates([LANDING_SITE[0], 1_000.0, 1_000.0]);
        let deg = 1_000.0 / LANDING_SITE[0] / DEG;
        assert!(
            close(n - lat, deg, 1e-6) && close(long - w, deg, 1e-6),
            "{n} {w}"
        );
        assert!(close(norm(RLS), LANDING_SITE[0], 1e-6));
    }

    #[test]
    fn the_rod_law_brings_the_altitude_rate_to_the_command() {
        let (m, g) = (7_000.0, 1.62);
        // On the command, upright, thrust already right: hover thrust.
        assert!(close(rod_acceleration(-1.0, -1.0, g, 1.0, g, m), g, 1e-12));
        // Descending 1 m/s too fast: 1/1.5 m/s² more, plus the lag lead.
        let a = 1.0 / TAUROD + g;
        assert!(close(rod_acceleration(-1.0, -2.0, g, 1.0, a, m), a, 1e-12));
        assert!(close(
            rod_acceleration(-1.0, -2.0, g, 1.0, g, m),
            a + LAG_TAU * (a - g),
            1e-12
        ));
        // Tilted 60°: twice the thrust.
        assert!(close(
            rod_acceleration(-1.0, -1.0, g, 0.5, 2.0 * g, m),
            2.0 * g,
            1e-12
        ));
        // Limits.
        assert_eq!(rod_acceleration(-1.0, 30.0, g, 1.0, g, m), MINFORCE / m);
        assert_eq!(rod_acceleration(-1.0, -30.0, g, 1.0, g, m), MAXFORCE / m);
        // P66 is not flown by the guidance pass.
        let mut landing = Landing {
            phase: Phase::Rod,
            ..Landing::default()
        };
        let state = StateVector {
            position: [LANDING_SITE[0] + 30.0, 0.0, 0.0],
            velocity: [-1.0, 0.0, 0.0],
            epoch: Duration::ZERO,
        };
        assert!(!landing.pass(&state, m) && landing.afc == [0.0; 3]);
        assert_eq!(Phase::Rod.targets(), &APPROACH);
        assert_eq!(landing.window(state.position, [1.0, 0.0, 0.0]), None);
    }

    #[test]
    fn p65_nulls_the_velocity_toward_v2fg() {
        let mut landing = Landing {
            phase: Phase::Vertical,
            frame: Some([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
            ttf: Some(-10.0),
            ..Landing::default()
        };
        let state = StateVector {
            position: [LANDING_SITE[0] + 30.0, 0.0, 0.0],
            velocity: [-2.0, 0.0, 3.0],
            epoch: Duration::from_secs(10),
        };
        assert!(!landing.pass(&state, 10_000.0));
        let g = lunar_gravity(state.position);
        let want = [
            (V2FG[0] + 2.0) / TAUVERT - g[0],
            -g[1],
            -3.0 / TAUVERT - g[2],
        ];
        for i in 0..3 {
            assert!(close(landing.afc[i], want[i], 1e-12), "{:?}", landing.afc);
        }
        assert_eq!(landing.ttf, Some(-10.0));
        assert!(close(landing.fcomp, 10_000.0 * norm(want), 1e-6));
        assert_eq!(landing.window(state.position, [1.0, 0.0, 0.0]), None);
    }

    /// A LM 2 km up and 6 km uprange of the site, its thrust axis tilted 40° back from the
    /// vertical, windows forward, and its approach frame.
    fn approach_lm() -> (Landing, Vector, Vector, Vector) {
        let position = [LANDING_SITE[0] + 2_000.0, 0.0, -6_000.0];
        let (s, c) = (crate::trig::sin(40.0 * DEG), crate::trig::cos(40.0 * DEG));
        let xnb = [c, 0.0, -s];
        let ynb = [0.0, 1.0, 0.0];
        let landing = Landing {
            phase: Phase::Approach,
            frame: frame(LANDING_SITE, position),
            ..Landing::default()
        };
        (landing, position, xnb, ynb)
    }

    #[test]
    fn the_window_is_up_then_toward_the_site() {
        let (mut landing, position, xnb, _) = approach_lm();
        // The site 18° below the horizon, 58° below the plane normal to the thrust axis: the
        // window vector is the line of sight.
        let w = unit(landing.window(position, xnb).unwrap()).unwrap();
        let u = unit(sub(LANDING_SITE, position)).unwrap();
        assert!(close(dot(w, u), 1.0, 1e-12), "{w:?}");
        // Thrust axis nearly along the line of sight: downrange.
        let along = unit(sub(position, LANDING_SITE)).unwrap();
        let w = unit(landing.window(position, along).unwrap()).unwrap();
        assert!(close(dot(w, [0.0, 0.0, 1.0]), 1.0, 1e-9), "{w:?}");
        // Braking: up.
        landing.phase = Phase::Braking;
        let w = landing.window(position, xnb).unwrap();
        assert!(close(dot(w, unit(position).unwrap()), 1.0, 1e-12));
        landing.phase = Phase::Approach;
        landing.frame = None;
        assert_eq!(landing.window(position, xnb), None);
    }

    #[test]
    fn the_lpd_angle_and_the_redesignation_time() {
        let (_, position, xnb, _) = approach_lm();
        let depression = atan2_deg(2_000.0, 6_000.0);
        let a = lpd_angle(LANDING_SITE, position, xnb);
        assert!(close(a, 40.0 + depression - 0.0, 0.1), "{a} {depression}");
        assert_eq!(lpd_angle(position, position, xnb), 0.0);
        assert_eq!(tredes(-170.0), 99.0);
        assert_eq!(tredes(-100.0), 66.0);
        assert_eq!(tredes(-34.0), 0.0);
        assert_eq!(tredes(-20.0), 0.0);
    }

    fn atan2_deg(y: f64, x: f64) -> f64 {
        crate::trig::atan2(y, x) / DEG
    }

    #[test]
    fn clicks_move_the_site_along_the_line_of_sight() {
        let (mut landing, position, _, ynb) = approach_lm();
        let u0 = unit(sub(landing.site, position)).unwrap();
        // Five azimuth clicks right: the line of sight turns atan(5 AZEACH) ≈ 10° to the right.
        landing.redesignate(position, ynb, 5.0 * AZEACH, 0.0);
        let u1 = unit(sub(landing.site, position)).unwrap();
        let turn = crate::trig::atan2(norm(cross(u0, u1)), dot(u0, u1)) / DEG;
        assert!(close(turn, 10.0, 0.2), "{turn}");
        assert!(landing.site[1] > 0.0);
        assert!(close(norm(landing.site), norm(LANDING_SITE), 1e-6));
        // One elevation click up: farther downrange, 0.5° higher.
        let (mut landing, ..) = approach_lm();
        landing.redesignate(position, ynb, 0.0, ELEACH);
        let u2 = unit(sub(landing.site, position)).unwrap();
        assert!(
            landing.site[2] > LANDING_SITE[2] + 100.0,
            "{:?}",
            landing.site
        );
        let up = crate::trig::asin(u2[0]) - crate::trig::asin(u0[0]);
        assert!(close(up / DEG, 0.5, 0.01), "{}", up / DEG);
        // Not above the horizon: held DEPRCRIT below.
        let (mut landing, ..) = approach_lm();
        landing.redesignate(position, ynb, 0.0, 1.0);
        let d = unit(sub(landing.site, position)).unwrap();
        assert!(
            d[0] < 0.0 && landing.site[2] > 50_000.0,
            "{:?}",
            landing.site
        );
        // Above the site, nothing to redesignate.
        let mut over = Landing::default();
        over.redesignate(LANDING_SITE, ynb, 1.0, 0.0);
        assert_eq!(over.site, LANDING_SITE);
    }

    #[test]
    fn the_radar_altitude_pulls_the_position() {
        // Straight down beam (body −X with identity attitude would be up: use −X body = down when
        // the LM's +X is up).
        let id = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let h = 3_000.0;
        let p = [LANDING_SITE[0] + h, 0.0, 0.0];
        let (dh, c) = altitude_update(h - 100.0, [-1.0, 0.0, 0.0], &id, p);
        assert!(close(dh, -100.0, 1e-9));
        let k = -100.0 * LRWH * (1.0 - h / LRHMAX);
        assert!(close(c[0], k, 1e-9) && c[1] == 0.0 && c[2] == 0.0, "{c:?}");
        // A slanted beam reads a longer range for the same altitude.
        let b = BEAM_POSITION_1;
        let (dh, _) = altitude_update(h / -b[0], b, &id, p);
        assert!(close(dh, 0.0, 1e-9), "{dh}");
        // Above HMAX: ΔH, but no correction.
        let high = [LANDING_SITE[0] + 20_000.0, 0.0, 0.0];
        let (dh, c) = altitude_update(19_000.0, [-1.0, 0.0, 0.0], &id, high);
        assert!(close(dh, -1_000.0, 1e-9) && c == [0.0; 3]);
        assert_eq!(altitude_update(1.0, b, &id, [0.0; 3]), (0.0, [0.0; 3]));
        assert!(close(norm(BEAM_POSITION_2), 1.0, 1e-8));
        // After high gate: 200 ft + H/8.
        let at = [LANDING_SITE[0] + 800.0, 0.0, 0.0];
        assert!(reasonable(DELQFIX + 99.0, at) && reasonable(-DELQFIX - 99.0, at));
        assert!(!reasonable(DELQFIX + 101.0, at));
    }

    #[test]
    fn the_ignition_algorithm_converges_on_the_criterion() {
        let s = pre_pdi(480_000.0, 600);
        let ign = ignition(s, 15_100.0).unwrap();
        let tig = ign.tig.as_secs_f64();
        assert!((550.0..650.0).contains(&tig), "{tig}");
        // At TIG + ZOOMTIME the coasting state meets the criterion.
        let at = coast(s, ign.tig + ZOOMTIME);
        let cg = ign.frame;
        let rg = apply(&cg, sub(at.position, LANDING_SITE));
        let vg = apply(&cg, at.velocity);
        let wanted =
            RIGNZ + KIGNY * rg[1] * rg[1] + KIGNX * (rg[0] - RIGNX) + KIGNV * (norm(vg) - VIGN);
        assert!(close(rg[2], wanted, 200.0), "{} {wanted}", rg[2]);
        // The burn direction is mostly against the velocity, a little up.
        let v = unit(at.velocity).unwrap();
        assert!(dot(ign.direction, v) < -0.9, "{:?}", ign.direction);
        assert!(close(norm(ign.direction), 1.0, 1e-12));
        assert!(close(ign.crossrange, 0.0, 1e-6));
        // Moving the perilune moves TIG by the same coasting time.
        let later = ignition(pre_pdi(490_000.0, 600), 15_100.0).unwrap();
        assert!(later.tig > ign.tig);
    }
}
