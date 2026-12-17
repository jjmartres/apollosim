//! The digital autopilot (DAP): attitude hold, automatic maneuvers and descent engine trim.
//!
//! Every 100 ms [SRC-01 `P-AXIS_RCS_AUTOPILOT.agc`: "EVERY 100 MS"] the autopilot compares the
//! attitude from the gimbal angles with a target attitude and fires RCS jets to bring the error
//! within the deadband: 0.3°, 1° in powered flight or 5° [SRC-01 `DAP_INTERFACE_SUBROUTINES.agc`
//! NARROWDB, PFLITEDB, WIDEDB]. Roll (P axis) uses two-jet couples taken from the flight
//! software's P-axis policies (+P 4 7 12 15, −P 3 8 11 16). Pitch and yaw are controlled about the
//! U and V axes, the non-orthogonal axes about which the jet pairs produce no cross-coupling
//! [SRC-01 `Q_R-AXIS_RCS_AUTOPILOT.agc`, ROT-TOUV]: +U fires jets 5 and 14, −U 6 and 13, +V 1 and
//! 10, −V 2 and 9 (ALLJETS).
//!
//! The jet accelerations come from the LM mass by the flight software's curve fits, and so does
//! the distance from the engine gimbal pivot to the centre of gravity [SRC-01
//! `AOSTASK_AND_AOSJOB.agc`, INERCONA/B/C, L,PVT-CG]. With the descent engine thrusting, the
//! autopilot trims the engine gimbal every 2 s: the offset angular acceleration divided by the rate
//! at which the gimbal changes it, ACCDOT = T·L/I × gimbal rate, gives the drive time, at most 2 s
//! [SRC-01 `TRIM_GIMBAL_CONTROL_SYSTEM.agc` TIMEGMBL; gimbal rate 0.2°/s, SRC-25]. A positive
//! drive lowers the acceleration on its axis: pitch on Q, roll on R ("POSITIVE ROTATION, NEGATIVE
//! Q(R)ACCDOT").
//!
//! With the mode control switch at ATT HOLD the attitude at engagement is held, and a hand-controller
//! deflection turns it at the commanded rate of the flight software's linear/quadratic law, 20°/s
//! at full deflection (RHCACTIV, STIKLOAD); at AUTO, a
//! commanded thrust direction is reached by the shortest rotation at the maneuver rate (0.5, 2, 5
//! or 10°/s [SRC-01 `ATTITUDE_MANEUVER_ROUTINE.agc`]), then turned about the thrust axis at the
//! same rate to bring the window (+Z) toward a commanded window vector (FINDCDUW), if any; at OFF
//! nothing fires and the target follows the vehicle.
//!
//! Every other cycle the autopilot's errors go to the FDAI error needles, the next cycle showing
//! what the last one computed [SRC-01 `DAPIDLER_PROGRAM.agc` ALTDSPLY, NEEDLER].
//!
//! Simplifications: the attitude, rate and offset acceleration of each axis come from a
//! three-state filter on the gimbal-angle attitude that knows the commanded jet effect (the flight
//! software's estimator is more elaborate); the switching law is a single curve (the flight
//! software's TJETLAW has more zones); only the trim drive-time law is modelled (the full trim
//! attitude-control law is not: the jets hold the attitude); no translation jets, jet failures or
//! system selection; the hand-controller rate command works in ATT HOLD only; the 2°/s default maneuver rate is an
//! assumption. The autopilot steps with the computer's 20 ms step.

use std::f64::consts::{FRAC_PI_4, PI};
use std::time::Duration;

use super::navigation::Matrix;
use crate::io::{
    Deflection, Jets, ModeControl, NEEDLE_COUNT, NEEDLE_LIMIT, Sensors, Translation, Trim,
    TrimDrive,
};
use crate::trig::{atan2, cos, sin};

/// The autopilot cycle [SRC-01 `P-AXIS_RCS_AUTOPILOT.agc`].
pub const DAP_CYCLE: Duration = Duration::from_millis(100);
/// The computer step the jets and the trim are commanded in.
const STEP: f64 = 0.02;
/// Computer steps in an autopilot cycle.
const STEPS_PER_CYCLE: u32 = 5;
/// Autopilot cycles between trim decisions: 2 s.
const CYCLES_PER_TRIM: u32 = 20;
/// The longest trim drive, in steps: 2 s [SRC-01 TIMEGMBL].
const TRIM_LIMIT: i32 = 100;

const DEG: f64 = PI / 180.0;
/// The narrow deadband, 0.3° [SRC-01 NARROWDB].
pub const NARROW_DEADBAND: f64 = 0.3 * DEG;
/// The powered-flight deadband, 1° [SRC-01 PFLITEDB].
pub const POWERED_DEADBAND: f64 = 1.0 * DEG;
/// The wide deadband, 5° [SRC-01 WIDEDB].
pub const WIDE_DEADBAND: f64 = 5.0 * DEG;
/// The maneuver rates the crew can select, rad/s [SRC-01 `ATTITUDE_MANEUVER_ROUTINE.agc`].
pub const MANEUVER_RATES: [f64; 4] = [0.5 * DEG, 2.0 * DEG, 5.0 * DEG, 10.0 * DEG];
/// The descent engine gimbal rate the computer assumes, 0.2°/s [SRC-25 p. GN-3].
pub const GIMBAL_RATE: f64 = 0.2 * DEG;
/// The torque of one jet the computer assumes, 550 ft·lbf, in N·m [SRC-01 TORKJET1].
pub const TORKJET1: f64 = 550.0 * 0.3048 * 4.448_221_615_260_5;
/// Rate errors below this are left alone inside the deadband, rad/s.
const RATE_DEADBAND: f64 = 0.1 * DEG;

/// Filter gains on the attitude residual: angle, rate, offset acceleration.
const GAINS: [f64; 3] = [0.5, 0.1, 0.005];

const fn jets(numbers: [u8; 2]) -> Jets {
    Jets((1 << (numbers[0] - 1)) | (1 << (numbers[1] - 1)))
}

/// +P couple: jets 7 and 15, from the +P policy 4 7 12 15 [SRC-01 `P-AXIS_RCS_AUTOPILOT.agc`].
pub const JETS_PLUS_P: Jets = jets([7, 15]);
/// −P couple: jets 3 and 11, from the −P policy 3 8 11 16.
pub const JETS_MINUS_P: Jets = jets([3, 11]);
/// +U: jets 5 and 14 [SRC-01 `Q_R-AXIS_RCS_AUTOPILOT.agc` ALLJETS].
pub const JETS_PLUS_U: Jets = jets([5, 14]);
/// −U: jets 6 and 13.
pub const JETS_MINUS_U: Jets = jets([6, 13]);
/// +V: jets 1 and 10.
pub const JETS_PLUS_V: Jets = jets([1, 10]);
/// −V: jets 2 and 9.
pub const JETS_MINUS_V: Jets = jets([2, 9]);

/// The jets that translate along +X (up): the four down-firing jets, 2, 6, 10 and 14
/// [SRC-01 `Q_R-AXIS_RCS_AUTOPILOT.agc` SENSEGET; the simulation's jet table].
pub const TRANSLATE_PLUS_X: Jets = Jets(1 << 1 | 1 << 5 | 1 << 9 | 1 << 13);
/// The jets that translate along −X: the four up-firing jets, 1, 5, 9 and 13.
pub const TRANSLATE_MINUS_X: Jets = Jets(1 | 1 << 4 | 1 << 8 | 1 << 12);
/// The jets that translate along +Y: the left-firing jets 12 and 16.
pub const TRANSLATE_PLUS_Y: Jets = jets([12, 16]);
/// The jets that translate along −Y: the right-firing jets 4 and 8.
pub const TRANSLATE_MINUS_Y: Jets = jets([4, 8]);
/// The jets that translate along +Z (forward): the aft-firing jets 7 and 11.
pub const TRANSLATE_PLUS_Z: Jets = jets([7, 11]);
/// The jets that translate along −Z: the forward-firing jets 3 and 15.
pub const TRANSLATE_MINUS_Z: Jets = jets([3, 15]);

/// The jets the thrust/translation controller's position `thc` fires (APS-103).
pub fn translation_jets(thc: Translation) -> Jets {
    let pick = |v: i8, plus: Jets, minus: Jets| match v.signum() {
        1 => plus.0,
        -1 => minus.0,
        _ => 0,
    };
    Jets(
        pick(thc.x, TRANSLATE_PLUS_X, TRANSLATE_MINUS_X)
            | pick(thc.y, TRANSLATE_PLUS_Y, TRANSLATE_MINUS_Y)
            | pick(thc.z, TRANSLATE_PLUS_Z, TRANSLATE_MINUS_Z),
    )
}

/// The descent curve fits of the one-jet accelerations, P, Q and R: (A, B, C) of
/// π/4·(A·2¹⁶ / (m + C·2¹⁶) + B) rad/s² [SRC-01 `AOSTASK_AND_AOSJOB.agc`, INERCONA/B/C].
const FITS: [(f64, f64, f64); 3] = [
    (0.005_934_767_4, 0.002_989, 0.008_721),
    (0.001_497_926_4, 0.018_791, -0.068_163),
    (0.001_045_188_9, 0.021_345, -0.066_027),
];
/// The descent fit of the pivot-to-centre-of-gravity distance, scaled at 8 ft [SRC-01 L,PVT-CG].
const PIVOT_FIT: (f64, f64, f64) = (0.041_051_191_7, 0.155_044, -0.025_233);
const B16: f64 = 65_536.0;

/// The angular acceleration of one jet about P, Q and R for an LM of `mass` kg, rad/s².
pub fn one_jet_accelerations(mass: f64) -> [f64; 3] {
    FITS.map(|(a, b, c)| FRAC_PI_4 * (a * B16 / (mass + c * B16) + b))
}

/// The ascent curve fits, as [`FITS`] [SRC-01 `AOSTASK_AND_AOSJOB.agc`, INERCONA/B/C, ascent].
const ASCENT_FITS: [(f64, f64, f64); 3] = [
    (0.006_544_385_2, 0.000_032, -0.006_923),
    (0.003_578_435_4, 0.162_862, 0.002_588),
    (0.005_694_663_1, 0.009_312, -0.023_608),
];

/// The angular acceleration of one jet about P, Q and R for the ascent stage of `mass` kg, held
/// within the computer's ascent range (LOASCENT 2,200 kg, HIASCENT 5,023.6 kg), rad/s².
pub fn ascent_one_jet_accelerations(mass: f64) -> [f64; 3] {
    let m = mass.clamp(2_200.0, 5_023.6);
    ASCENT_FITS.map(|(a, b, c)| FRAC_PI_4 * (a * B16 / (m + c * B16) + b))
}

/// The distance from the descent engine gimbal pivot to the centre of gravity for an LM of `mass`
/// kg, m.
pub fn pivot_to_cg(mass: f64) -> f64 {
    let (a, b, c) = PIVOT_FIT;
    8.0 * 0.3048 * (a * B16 / (mass + c * B16) + b)
}

/// Firing times (s) of the U and V groups for rate changes `dq`, `dr` about Q and R, with one-jet
/// accelerations `aq`, `ar`: a U pair gives (2aq, 2ar), a V pair (−2aq, 2ar).
pub fn uv_times(dq: f64, dr: f64, aq: f64, ar: f64) -> (f64, f64) {
    let q = dq / (2.0 * aq);
    let r = dr / (2.0 * ar);
    ((q + r) * 0.5, (r - q) * 0.5)
}

/// The maximum rate the hand controller commands, 20°/s at full deflection (normal scaling)
/// [SRC-01 STIKLOAD].
pub const RHC_MAX_RATE: f64 = 20.0 * DEG;
/// LINRAT: the linear part of the hand-controller law, counts [SRC-01].
const LINRAT: f64 = 46.0;

/// The body rate commanded by a hand-controller deflection of `counts`, rad/s: the flight
/// software's linear/quadratic law WC = A·(B + |D|)·D (RHCACTIV, 4|D| + 46 in its units), 20°/s
/// at 42 counts.
pub fn commanded_rate(counts: i32) -> f64 {
    let d = f64::from(counts.clamp(-Deflection::FULL, Deflection::FULL));
    let full = f64::from(Deflection::FULL);
    RHC_MAX_RATE * (LINRAT + 4.0 * d.abs()) * d / ((LINRAT + 4.0 * full) * full)
}

/// The estimate of one axis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Axis {
    /// Attitude error from the target, rad.
    angle: f64,
    /// Body rate, rad/s.
    rate: f64,
    /// Offset angular acceleration (engine, unmodelled), rad/s².
    offset: f64,
}

type Vector = [f64; 3];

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

fn column(m: &Matrix, j: usize) -> Vector {
    [m[0][j], m[1][j], m[2][j]]
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    m
}

fn transpose(a: &Matrix) -> Matrix {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in a.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            m[j][i] = *v;
        }
    }
    m
}

/// The rotation by `angle` about the unit vector `u` (Rodrigues).
fn rotation(u: Vector, angle: f64) -> Matrix {
    let (s, c) = (sin(angle), cos(angle));
    let k = 1.0 - c;
    [
        [
            c + u[0] * u[0] * k,
            u[0] * u[1] * k - u[2] * s,
            u[0] * u[2] * k + u[1] * s,
        ],
        [
            u[1] * u[0] * k + u[2] * s,
            c + u[1] * u[1] * k,
            u[1] * u[2] * k - u[0] * s,
        ],
        [
            u[2] * u[0] * k - u[1] * s,
            u[2] * u[1] * k + u[0] * s,
            c + u[2] * u[2] * k,
        ],
    ]
}

/// The small rotation, body axes, from `target` to `attitude` (both body to stable member).
fn error(target: &Matrix, attitude: &Matrix) -> Vector {
    let e = product(&transpose(target), attitude);
    [
        0.5 * (e[2][1] - e[1][2]),
        0.5 * (e[0][2] - e[2][0]),
        0.5 * (e[1][0] - e[0][1]),
    ]
}

fn signum(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// Whole steps (at most a cycle) nearest to `seconds`, signed.
fn steps(seconds: f64) -> i32 {
    let n = (seconds.abs() / STEP + 0.5)
        .floor()
        .min(f64::from(STEPS_PER_CYCLE));
    (signum(seconds) * n) as i32
}

/// The digital autopilot.
#[derive(Clone, Debug, PartialEq)]
pub struct Dap {
    deadband: f64,
    rate: f64,
    target: Matrix,
    goal: Option<Vector>,
    window: Option<Vector>,
    axes: [Axis; 3],
    engaged: bool,
    step: u32,
    cycle: u32,
    /// Signed steps left for the P, U and V groups.
    burns: [i32; 3],
    /// Signed steps left for the pitch and roll trim drives.
    trims: [i32; 2],
    /// The acceleration change per second of the pitch (Q) and roll (R) drives, rad/s³.
    accdot: [f64; 2],
    /// The rate change (P, Q, R) the jets fired this cycle give, and the angle they add by the
    /// next cycle.
    applied: [(f64, f64); 3],
    /// Whether this cycle shows the needles (ALTDSPLY's display alternation, DSPLYALT).
    display: bool,
    /// The errors computed on the last cycle, waiting to be shown, counts.
    pending: [i16; 3],
    /// The FDAI error needle drive, counts.
    needles: [i16; 3],
    /// The ascent stage alone (APSFLAG): its own jet accelerations.
    ascent: bool,
}

impl Default for Dap {
    fn default() -> Self {
        Dap {
            deadband: NARROW_DEADBAND,
            rate: MANEUVER_RATES[1],
            target: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            goal: None,
            window: None,
            axes: [Axis::default(); 3],
            engaged: false,
            step: 0,
            cycle: 0,
            burns: [0; 3],
            trims: [0; 2],
            accdot: [0.0; 2],
            applied: [(0.0, 0.0); 3],
            display: false,
            pending: [0; 3],
            needles: [0; 3],
            ascent: false,
        }
    }
}

impl Dap {
    /// The deadband, rad.
    pub fn deadband(&self) -> f64 {
        self.deadband
    }

    /// Selects the deadband: the nearest of 0.3°, 1° and 5°.
    pub fn set_deadband(&mut self, deadband: f64) {
        self.deadband = nearest(
            &[NARROW_DEADBAND, POWERED_DEADBAND, WIDE_DEADBAND],
            deadband,
        );
    }

    /// The maneuver rate, rad/s.
    pub fn maneuver_rate(&self) -> f64 {
        self.rate
    }

    /// Selects the maneuver rate: the nearest of 0.5, 2, 5 and 10°/s.
    pub fn set_maneuver_rate(&mut self, rate: f64) {
        self.rate = nearest(&MANEUVER_RATES, rate);
    }

    /// The ascent stage's jet accelerations from now on (APSFLAG, APS-102).
    pub fn set_ascent(&mut self) {
        self.ascent = true;
    }

    /// Asks for the thrust axis (body +X) to point along `direction`, stable-member axes; taken up
    /// in AUTO. A zero direction is ignored.
    pub fn point(&mut self, direction: [f64; 3]) {
        let n = dot(direction, direction).sqrt();
        if n > 0.0 {
            self.goal = Some(direction.map(|c| c / n));
        }
    }

    /// Asks for the window (body +Z) to turn toward `window` about the thrust axis, stable-member
    /// axes (FINDCDUW); taken up in AUTO with a commanded direction. A zero vector is ignored.
    pub fn turn_window(&mut self, window: [f64; 3]) {
        let n = dot(window, window).sqrt();
        if n > 0.0 {
            self.window = Some(window.map(|c| c / n));
        }
    }

    /// The commanded window direction, if any.
    pub fn window(&self) -> Option<[f64; 3]> {
        self.window
    }

    /// Forgets the commanded direction and window: the target attitude is held.
    pub fn hold(&mut self) {
        self.goal = None;
        self.window = None;
    }

    /// The commanded thrust direction, if any.
    pub fn goal(&self) -> Option<[f64; 3]> {
        self.goal
    }

    /// The target attitude, body to stable member.
    pub fn target(&self) -> Matrix {
        self.target
    }

    /// The FDAI attitude error needle drive, P, Q and R error counter counts (command minus
    /// present attitude); zero with the autopilot off.
    pub fn needles(&self) -> [i16; 3] {
        self.needles
    }

    /// Whether the autopilot is running.
    pub fn engaged(&self) -> bool {
        self.engaged
    }

    /// One computer step: the jets to fire and the trim to drive, from the mode control switch,
    /// the gimbal-angle `attitude`, the LM `mass` (kg, zero when unknown) and the last navigation
    /// cycle's velocity change `delta_v` (m/s over 2 s).
    pub fn step(
        &mut self,
        sensors: &Sensors,
        attitude: &Matrix,
        mass: f64,
        delta_v: f64,
    ) -> (Jets, TrimDrive) {
        let mode = sensors.crew.mode_control;
        if mode == ModeControl::Off || mass <= 0.0 {
            self.engaged = false;
            self.target = *attitude;
            self.burns = [0; 3];
            self.trims = [0; 2];
            self.needles = [0; 3];
            self.pending = [0; 3];
            self.display = false;
            return (Jets::NONE, TrimDrive::default());
        }
        if !self.engaged {
            self.engaged = true;
            self.target = *attitude;
            self.axes = [Axis::default(); 3];
            self.applied = [(0.0, 0.0); 3];
            self.step = 0;
            self.cycle = 0;
        }
        if self.step == 0 {
            self.run_cycle(mode, sensors.crew.rhc, attitude, mass, delta_v);
        }
        self.step = (self.step + 1) % STEPS_PER_CYCLE;
        // The translations the crew commands go out with the attitude jets (APS-103).
        let jets = Jets(self.fire().0 | translation_jets(sensors.crew.thc).0);
        (jets, self.drive())
    }

    /// The jets of this step, counting the burns down.
    fn fire(&mut self) -> Jets {
        const GROUPS: [(Jets, Jets); 3] = [
            (JETS_PLUS_P, JETS_MINUS_P),
            (JETS_PLUS_U, JETS_MINUS_U),
            (JETS_PLUS_V, JETS_MINUS_V),
        ];
        let mut jets = Jets::NONE;
        for (burn, (plus, minus)) in self.burns.iter_mut().zip(GROUPS) {
            if *burn > 0 {
                jets = Jets(jets.0 | plus.0);
                *burn -= 1;
            } else if *burn < 0 {
                jets = Jets(jets.0 | minus.0);
                *burn += 1;
            }
        }
        jets
    }

    /// The trim of this step, counting the drives down; the offset estimates follow the drives.
    fn drive(&mut self) -> TrimDrive {
        let mut out = [Trim::Hold; 2];
        for (k, trim) in out.iter_mut().enumerate() {
            let n = self.trims[k];
            if n == 0 {
                continue;
            }
            let sign = signum(f64::from(n));
            *trim = if n > 0 { Trim::Plus } else { Trim::Minus };
            self.trims[k] -= sign as i32;
            // A positive drive lowers the acceleration on its axis (pitch: Q, roll: R).
            self.axes[k + 1].offset -= sign * self.accdot[k] * STEP;
        }
        TrimDrive {
            pitch: out[0],
            roll: out[1],
        }
    }

    fn run_cycle(
        &mut self,
        mode: ModeControl,
        rhc: Deflection,
        attitude: &Matrix,
        mass: f64,
        delta_v: f64,
    ) {
        let t = DAP_CYCLE.as_secs_f64();
        let alpha = if self.ascent {
            ascent_one_jet_accelerations(mass)
        } else {
            one_jet_accelerations(mass)
        };

        // The target turns toward the commanded direction (AUTO only).
        let mut target_rate = [0.0; 3];
        if let (ModeControl::Auto, Some(goal)) = (mode, self.goal) {
            let x = column(&self.target, 0);
            let axis = cross(x, goal);
            let s = dot(axis, axis).sqrt();
            let angle = atan2(s, dot(x, goal));
            if angle > 0.0 {
                let turn = angle.min(self.rate * t);
                let u = if s > 1e-12 {
                    axis.map(|c| c / s)
                } else {
                    column(&self.target, 1)
                };
                self.target = product(&rotation(u, turn), &self.target);
                let body = [
                    dot(column(&self.target, 0), u),
                    dot(column(&self.target, 1), u),
                    dot(column(&self.target, 2), u),
                ];
                target_rate = body.map(|c| c * turn / t);
            }
            // Then the window turns toward its vector about the thrust axis.
            if let Some(w) = self.window {
                let x = column(&self.target, 0);
                let z = column(&self.target, 2);
                let along = dot(w, x);
                let wp = [
                    w[0] - along * x[0],
                    w[1] - along * x[1],
                    w[2] - along * x[2],
                ];
                let angle = atan2(dot(cross(z, wp), x), dot(z, wp));
                if dot(wp, wp) > 1e-12 && angle != 0.0 {
                    let turn = if angle > 0.0 {
                        angle.min(self.rate * t)
                    } else {
                        angle.max(-self.rate * t)
                    };
                    self.target = product(&rotation(x, turn), &self.target);
                    target_rate[0] += turn / t;
                }
            }
        }
        // ATT HOLD with the hand controller out of detent: the target turns at the commanded
        // body rates (RHCACTIV), and is held where it is left.
        if mode == ModeControl::AttitudeHold && rhc.out_of_detent() {
            let rates = [rhc.roll, rhc.pitch, rhc.yaw].map(commanded_rate);
            for (k, rate) in rates.into_iter().enumerate() {
                if rate != 0.0 {
                    let mut axis = [0.0; 3];
                    axis[k] = 1.0;
                    self.target = product(&self.target, &rotation(axis, rate * t));
                    target_rate[k] += rate;
                }
            }
        }
        // The estimates: predict with the jets fired, the offsets and the target's motion, then
        // correct with the measured error.
        let measured = error(&self.target, attitude);
        // The needles: every 100 ms ALTDSPLY alternates between computing the DAP's errors and
        // showing them (NEEDLER), command minus present [SRC-01 `DAPIDLER_PROGRAM.agc`].
        self.display = !self.display;
        if self.display {
            self.needles = self.pending;
        } else {
            self.pending = measured.map(needle_counts);
        }
        for (k, axis) in self.axes.iter_mut().enumerate() {
            let (dw, dangle) = self.applied[k];
            axis.angle += (axis.rate - target_rate[k]) * t + 0.5 * axis.offset * t * t + dangle;
            axis.rate += axis.offset * t + dw;
            let residual = measured[k] - axis.angle;
            axis.angle += GAINS[0] * residual;
            axis.rate += GAINS[1] * residual / t;
            axis.offset += GAINS[2] * residual / (t * t);
        }
        // The law: per axis, the rate change toward the switching curve.
        let authority = [2.0 * alpha[0], 2.0 * alpha[1], 2.0 * alpha[2]];
        let mut change = [0.0; 3];
        for k in 0..3 {
            let a = self.axes[k];
            let relative = a.rate - target_rate[k];
            let wanted = if a.angle.abs() > self.deadband {
                -signum(a.angle)
                    * (0.5 * authority[k] * (a.angle.abs() - self.deadband))
                        .sqrt()
                        .min(self.rate)
            } else {
                0.0
            };
            // Coasting inside the deadband there is no engine torque to lead (APS-103: the
            // offset estimate's noise kept the light ascent stage's jets chattering).
            let lead = if delta_v == 0.0 && a.angle.abs() <= self.deadband {
                0.0
            } else {
                a.offset * t
            };
            let dw = wanted - relative - lead;
            // Coasting inside the deadband, a slow drift back toward the centre is left alone: the
            // limit cycle between the deadband's edges (APS-103; nulling it at the edge chattered).
            let inward = delta_v == 0.0
                && relative * a.angle < 0.0
                && relative.abs() <= RATE_DEADBAND.max(2.0 * authority[k] * STEP);
            change[k] = if a.angle.abs() <= self.deadband && (dw.abs() < RATE_DEADBAND || inward) {
                0.0
            } else {
                dw
            };
        }
        // Jet on-times: P couples, then U and V groups.
        let (tu, tv) = uv_times(change[1], change[2], alpha[1], alpha[2]);
        self.burns = [steps(change[0] / authority[0]), steps(tu), steps(tv)];
        // A pulse that would leave the rate further off than it is is not fired: the light
        // ascent stage's 20 ms pulse is more than the rate deadband (APS-103).
        let p = authority[0] * f64::from(self.burns[0]) * STEP;
        if (change[0] - p).abs() >= change[0].abs() {
            self.burns[0] = 0;
        }
        let (nu, nv) = (f64::from(self.burns[1]), f64::from(self.burns[2]));
        let (q, r) = (
            authority[1] * (nu - nv) * STEP,
            authority[2] * (nu + nv) * STEP,
        );
        if (change[1] - q).hypot(change[2] - r) >= change[1].hypot(change[2]) {
            self.burns[1] = 0;
            self.burns[2] = 0;
        }
        let groups = [
            (self.burns[0], [authority[0], 0.0, 0.0]),
            (self.burns[1], [0.0, authority[1], authority[2]]),
            (self.burns[2], [0.0, -authority[1], authority[2]]),
        ];
        self.applied = [(0.0, 0.0); 3];
        for (n, accel) in groups {
            let on = f64::from(n.abs()) * STEP;
            let sign = signum(f64::from(n));
            for k in 0..3 {
                let dw = sign * accel[k] * on;
                self.applied[k].0 += dw;
                self.applied[k].1 += dw * (t - 0.5 * on);
            }
        }
        // Trim: every 2 s with the engine thrusting.
        self.cycle = (self.cycle + 1) % CYCLES_PER_TRIM;
        if self.cycle == 0 && delta_v > 0.0 {
            let thrust = mass * delta_v / 2.0;
            let arm = pivot_to_cg(mass);
            for k in 0..2 {
                self.accdot[k] = thrust * arm * GIMBAL_RATE * alpha[k + 1] / TORKJET1;
                let offset = self.axes[k + 1].offset;
                let n = if self.accdot[k] > 0.0 {
                    ((offset / self.accdot[k]).abs() / STEP + 0.5)
                        .floor()
                        .min(f64::from(TRIM_LIMIT)) as i32
                } else {
                    0
                };
                // Positive offset: drive positively, which lowers it.
                self.trims[k] = if offset > 0.0 { n } else { -n };
            }
        }
    }
}

/// The error counter counts for an attitude error `present − command`, rad: rounded, limited
/// to the counter's DACLIMIT.
fn needle_counts(error: f64) -> i16 {
    let limit = f64::from(NEEDLE_LIMIT);
    (-error / NEEDLE_COUNT + 0.5).floor().clamp(-limit, limit) as i16
}

fn nearest(choices: &[f64], value: f64) -> f64 {
    let mut best = choices[0];
    for c in choices {
        if (c - value).abs() < (best - value).abs() {
            best = *c;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::Cdu;
    use crate::io::Crew;
    use crate::simplified::navigation::body_to_stable;

    const IDENTITY: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    fn sensors(mode: ModeControl) -> Sensors {
        Sensors {
            crew: Crew {
                mode_control: mode,
                ..Crew::default()
            },
            ..Sensors::default()
        }
    }

    fn attitude(inner: f64, middle: f64, outer: f64) -> Matrix {
        body_to_stable(&Cdu {
            outer,
            inner,
            middle,
        })
    }

    #[test]
    fn jet_groups_are_the_flight_softwares() {
        let numbers = |j: Jets| (1..=16).filter(|n| j.fires(*n)).collect::<Vec<u8>>();
        assert_eq!(numbers(JETS_PLUS_P), [7, 15]);
        assert_eq!(numbers(JETS_MINUS_P), [3, 11]);
        assert_eq!(numbers(JETS_PLUS_U), [5, 14]);
        assert_eq!(numbers(JETS_MINUS_U), [6, 13]);
        assert_eq!(numbers(JETS_PLUS_V), [1, 10]);
        assert_eq!(numbers(JETS_MINUS_V), [2, 9]);
    }

    #[test]
    fn the_thc_adds_its_translation_jets() {
        let numbers = |j: Jets| (1..=16).filter(|n| j.fires(*n)).collect::<Vec<u8>>();
        let t = |x, y, z| translation_jets(Translation { x, y, z });
        assert_eq!(numbers(t(1, 0, 0)), [2, 6, 10, 14]);
        assert_eq!(numbers(t(-1, 0, 0)), [1, 5, 9, 13]);
        assert_eq!(numbers(t(0, 1, 0)), [12, 16]);
        assert_eq!(numbers(t(0, -1, 0)), [4, 8]);
        assert_eq!(numbers(t(0, 0, 1)), [7, 11]);
        assert_eq!(numbers(t(0, 0, -1)), [3, 15]);
        assert_eq!(t(0, 0, 0), Jets::NONE);
        assert_eq!(numbers(t(1, 0, 1)), [2, 6, 7, 10, 11, 14]);
        // In attitude hold the DAP fires them with its own jets; off, nothing fires.
        let mut dap = Dap::default();
        let mut s = sensors(ModeControl::AttitudeHold);
        s.crew.thc.z = 1;
        let (jets, _) = dap.step(&s, &IDENTITY, 2_700.0, 0.0);
        assert!(jets.fires(7) && jets.fires(11), "{jets:?}");
        s.crew.mode_control = ModeControl::Off;
        assert_eq!(dap.step(&s, &IDENTITY, 2_700.0, 0.0).0, Jets::NONE);
    }

    #[test]
    fn fits_follow_the_mass() {
        // The same fits as the simulation's inertia (APS-43): lighter turns faster.
        let heavy = one_jet_accelerations(15_000.0);
        let light = one_jet_accelerations(8_000.0);
        for k in 0..3 {
            assert!(light[k] > heavy[k] && heavy[k] > 0.0);
        }
        assert!(
            (heavy[0]
                - FRAC_PI_4 * (0.005_934_767_4 * B16 / (15_000.0 + 0.008_721 * B16) + 0.002_989))
                .abs()
                < 1e-15
        );
        let l = pivot_to_cg(15_000.0);
        assert!(l > 0.5 && l < 1.5, "{l}");
        const { assert!(TORKJET1 > 745.0 && TORKJET1 < 746.0) };
    }

    #[test]
    fn u_and_v_split_without_cross_coupling() {
        let (aq, ar) = (0.02, 0.03);
        for (dq, dr) in [(0.01, 0.0), (0.0, -0.02), (0.004, 0.007)] {
            let (tu, tv) = uv_times(dq, dr, aq, ar);
            // U gives (2aq, 2ar), V (−2aq, 2ar).
            assert!((2.0 * aq * (tu - tv) - dq).abs() < 1e-15);
            assert!((2.0 * ar * (tu + tv) - dr).abs() < 1e-15);
        }
    }

    #[test]
    fn off_or_massless_commands_nothing() {
        // US1 scenarios 1 and 5.
        let tilted = attitude(0.3, 0.1, -0.2);
        let mut dap = Dap::default();
        for k in 0..50 {
            let (j, t) = dap.step(&sensors(ModeControl::Off), &tilted, 15_000.0, 3.0);
            assert_eq!((j, t), (Jets::NONE, TrimDrive::default()), "{k}");
            let (j, t) = dap.step(&sensors(ModeControl::Auto), &tilted, 0.0, 3.0);
            assert_eq!((j, t), (Jets::NONE, TrimDrive::default()));
        }
        assert!(!dap.engaged());
        assert_eq!(dap.target(), tilted);
    }

    /// Engages at identity, then steps a cycle with the vehicle at `attitude`.
    fn fire_at(attitude: &Matrix) -> Vec<Jets> {
        let mut dap = Dap::default();
        let s = sensors(ModeControl::AttitudeHold);
        let mut out = Vec::new();
        dap.step(&s, &IDENTITY, 15_000.0, 0.0);
        for _ in 0..4 {
            dap.step(&s, &IDENTITY, 15_000.0, 0.0);
        }
        for _ in 0..5 {
            out.push(dap.step(&s, attitude, 15_000.0, 0.0).0);
        }
        out
    }

    #[test]
    fn a_roll_error_fires_only_the_p_jets() {
        // US1 scenario 3: rolled +2° about X: −P.
        let jets = fire_at(&attitude(0.0, 0.0, 2.0 * DEG));
        assert!(jets[0] == JETS_MINUS_P, "{jets:?}");
        assert!(jets.iter().all(|j| *j == JETS_MINUS_P || *j == Jets::NONE));
    }

    #[test]
    fn pitch_and_yaw_errors_fire_only_u_and_v() {
        // US1 scenario 4: pitched +2° about Y: both U and V groups, no P.
        for att in [
            attitude(2.0 * DEG, 0.0, 0.0),
            attitude(0.0, -2.0 * DEG, 0.0),
        ] {
            let jets = fire_at(&att);
            let all = jets.iter().fold(0, |a, j| a | j.0);
            assert_ne!(all, 0);
            assert_eq!(all & (JETS_PLUS_P.0 | JETS_MINUS_P.0), 0, "{jets:?}");
            let uv = JETS_PLUS_U.0 | JETS_MINUS_U.0 | JETS_PLUS_V.0 | JETS_MINUS_V.0;
            assert_eq!(all & !uv, 0);
        }
    }

    /// Steps `cycles` autopilot cycles, engaged at identity, with the vehicle at `attitude`;
    /// the needles after each cycle.
    fn needles_at(attitude: &Matrix, cycles: usize) -> Vec<[i16; 3]> {
        let mut dap = Dap::default();
        let s = sensors(ModeControl::AttitudeHold);
        for _ in 0..STEPS_PER_CYCLE {
            dap.step(&s, &IDENTITY, 15_000.0, 0.0);
        }
        (0..cycles)
            .map(|_| {
                for _ in 0..STEPS_PER_CYCLE {
                    dap.step(&s, attitude, 15_000.0, 0.0);
                }
                dap.needles()
            })
            .collect()
    }

    #[test]
    fn the_needles_show_the_error_toward_the_target() {
        // US2 scenario 1: pitched +2° (about Y, Q), the needle drive is 2° back toward the target.
        let n = needles_at(&attitude(2.0 * DEG, 0.0, 0.0), 4);
        let last = n[3];
        let deg = f64::from(last[1]) * NEEDLE_COUNT / DEG;
        assert!((deg + 2.0).abs() < 0.2, "{n:?}");
        assert!(last[0].abs() <= 1 && last[2].abs() <= 1, "{n:?}");
        // Yawed about X (P) and rolled about Z (R).
        let p = needles_at(&attitude(0.0, 0.0, 2.0 * DEG), 4)[3];
        assert!(
            (f64::from(p[0]) * NEEDLE_COUNT / DEG + 2.0).abs() < 0.2,
            "{p:?}"
        );
        let r = needles_at(&attitude(0.0, 2.0 * DEG, 0.0), 4)[3];
        assert!(
            (f64::from(r[2]) * NEEDLE_COUNT / DEG + 2.0).abs() < 0.2,
            "{r:?}"
        );
    }

    #[test]
    fn the_needles_refresh_every_other_cycle_and_are_limited() {
        // The display alternates: errors computed on one cycle are shown on the next, so the
        // needles change at most every 200 ms.
        let n = needles_at(&attitude(2.0 * DEG, 0.0, 0.0), 6);
        let changes: Vec<usize> = (1..n.len()).filter(|&i| n[i] != n[i - 1]).collect();
        assert!(!changes.is_empty(), "{n:?}");
        assert!(changes.iter().all(|i| i % 2 == changes[0] % 2), "{n:?}");
        assert_ne!(n[5], [0; 3]);
        // A large error is limited to the counter's 384 counts.
        let big = needles_at(&attitude(60.0 * DEG, 0.0, 0.0), 4)[3];
        assert_eq!(big[1], -NEEDLE_LIMIT, "{big:?}");
    }

    #[test]
    fn the_needles_are_zero_with_the_autopilot_off() {
        // US2 scenario 2.
        let mut dap = Dap::default();
        let tilted = attitude(0.3, 0.1, -0.2);
        let hold = sensors(ModeControl::AttitudeHold);
        dap.step(&hold, &IDENTITY, 15_000.0, 0.0);
        for _ in 0..20 {
            dap.step(&hold, &tilted, 15_000.0, 0.0);
        }
        assert_ne!(dap.needles(), [0; 3]);
        dap.step(&sensors(ModeControl::Off), &tilted, 15_000.0, 0.0);
        assert_eq!(dap.needles(), [0; 3]);
    }

    #[test]
    fn selections_snap_to_the_flight_values() {
        let mut dap = Dap::default();
        assert_eq!(dap.deadband(), NARROW_DEADBAND);
        assert_eq!(dap.maneuver_rate(), MANEUVER_RATES[1]);
        dap.set_deadband(0.9 * DEG);
        assert_eq!(dap.deadband(), POWERED_DEADBAND);
        dap.set_deadband(1.0);
        assert_eq!(dap.deadband(), WIDE_DEADBAND);
        dap.set_maneuver_rate(9.0 * DEG);
        assert_eq!(dap.maneuver_rate(), MANEUVER_RATES[3]);
        dap.point([0.0; 3]);
        assert_eq!(dap.goal(), None);
        dap.point([0.0, 0.0, 2.0]);
        assert_eq!(dap.goal(), Some([0.0, 0.0, 1.0]));
        dap.hold();
        assert_eq!(dap.goal(), None);
    }

    #[test]
    fn the_target_turns_at_the_maneuver_rate_in_auto_only() {
        // US2: the target, not the vehicle, moves 0.2° a cycle toward +Z at 2°/s.
        let goal = [0.0, 0.0, 1.0];
        let mut dap = Dap::default();
        dap.point(goal);
        for _ in 0..50 {
            dap.step(
                &sensors(ModeControl::AttitudeHold),
                &IDENTITY,
                15_000.0,
                0.0,
            );
        }
        assert_eq!(dap.target(), IDENTITY);
        for _ in 0..50 {
            dap.step(&sensors(ModeControl::Auto), &IDENTITY, 15_000.0, 0.0);
        }
        let x = column(&dap.target(), 0);
        let turned = atan2(cross([1.0, 0.0, 0.0], x)[1].abs(), x[0]);
        assert!(
            (turned - 10.0 * 0.2 * DEG).abs() < 1e-12,
            "{}",
            turned / DEG
        );
        // Opposite goal: still turns (any perpendicular axis).
        let mut dap = Dap::default();
        dap.point([-1.0, 0.0, 0.0]);
        dap.step(&sensors(ModeControl::Auto), &IDENTITY, 15_000.0, 0.0);
        assert!(dap.target()[0][0] < 1.0);
    }

    #[test]
    fn the_window_turns_about_the_thrust_axis() {
        // FINDCDUW: thrust axis on its goal, the window (+Z) rolls toward its vector at the
        // maneuver rate, the thrust axis left in place.
        let mut dap = Dap::default();
        dap.point([1.0, 0.0, 0.0]);
        dap.turn_window([0.0, 0.0, 0.0]);
        assert_eq!(dap.window(), None);
        dap.turn_window([3.0, 1.0, 1.0]);
        assert!(dap.window().is_some());
        for _ in 0..50 {
            dap.step(&sensors(ModeControl::Auto), &IDENTITY, 15_000.0, 0.0);
        }
        let z = column(&dap.target(), 2);
        let rolled = atan2(-z[1], z[2]);
        assert!(
            (rolled.abs() - 10.0 * 0.2 * DEG).abs() < 1e-12,
            "{}",
            rolled / DEG
        );
        for _ in 0..2_000 {
            dap.step(&sensors(ModeControl::Auto), &IDENTITY, 15_000.0, 0.0);
        }
        let z = column(&dap.target(), 2);
        let h = std::f64::consts::FRAC_1_SQRT_2;
        assert!((z[1] - h).abs() < 1e-9 && (z[2] - h).abs() < 1e-9, "{z:?}");
        assert!((dap.target()[0][0] - 1.0).abs() < 1e-12);
        // ATT HOLD: no turn; hold forgets the window.
        let before = dap.target();
        dap.turn_window([0.0, 0.0, 1.0]);
        dap.step(
            &sensors(ModeControl::AttitudeHold),
            &IDENTITY,
            15_000.0,
            0.0,
        );
        assert_eq!(dap.target(), before);
        dap.hold();
        assert_eq!(dap.window(), None);
    }

    #[test]
    fn the_hand_controller_turns_the_target_in_att_hold() {
        // RHCACTIV: 20°/s at 42 counts, 0.5°/s per degree near detent (46/214 of linear).
        assert!((commanded_rate(42) - RHC_MAX_RATE).abs() < 1e-15);
        assert_eq!(commanded_rate(-42), -commanded_rate(42));
        assert_eq!(commanded_rate(99), commanded_rate(42));
        assert_eq!(commanded_rate(0), 0.0);
        assert!((commanded_rate(1) - RHC_MAX_RATE * 50.0 / (214.0 * 42.0)).abs() < 1e-15);
        let stick = |pitch: i32, mode: ModeControl| Sensors {
            crew: Crew {
                mode_control: mode,
                rhc: Deflection {
                    pitch,
                    ..Deflection::default()
                },
                ..Crew::default()
            },
            ..Sensors::default()
        };
        // One second of full pitch: the target turns 20° about body Y.
        let mut dap = Dap::default();
        for _ in 0..50 {
            dap.step(
                &stick(42, ModeControl::AttitudeHold),
                &IDENTITY,
                15_000.0,
                0.0,
            );
        }
        let x = column(&dap.target(), 0);
        let pitched = atan2(-x[2], x[0]);
        assert!((pitched - 20.0 * DEG).abs() < 1e-9, "{}", pitched / DEG);
        // Released: held.
        let held = dap.target();
        dap.step(
            &stick(0, ModeControl::AttitudeHold),
            &IDENTITY,
            15_000.0,
            0.0,
        );
        assert_eq!(dap.target(), held);
        // In AUTO the stick is not read.
        let mut dap = Dap::default();
        for _ in 0..50 {
            dap.step(&stick(42, ModeControl::Auto), &IDENTITY, 15_000.0, 0.0);
        }
        assert_eq!(dap.target(), IDENTITY);
    }

    #[test]
    fn trim_drives_against_the_offset() {
        // US3: a positive pitch offset drives +pitch, for |offset/ACCDOT|, at most 2 s.
        let mut dap = Dap::default();
        let s = sensors(ModeControl::AttitudeHold);
        dap.step(&s, &IDENTITY, 15_000.0, 3.0);
        dap.axes[1].offset = 1e-3;
        dap.axes[2].offset = -1.0;
        let mut pitch = 0;
        let mut roll = 0;
        for _ in 0..(STEPS_PER_CYCLE * CYCLES_PER_TRIM * 2) {
            dap.axes[1].offset = dap.axes[1].offset.max(1e-3);
            let (_, t) = dap.step(&s, &IDENTITY, 15_000.0, 3.0);
            pitch += i32::from(t.pitch == Trim::Plus) - i32::from(t.pitch == Trim::Minus);
            roll += i32::from(t.roll == Trim::Plus) - i32::from(t.roll == Trim::Minus);
        }
        assert!(pitch > 0, "{pitch}");
        assert!((-2 * TRIM_LIMIT..0).contains(&roll), "{roll}");
        // No thrust, no trim.
        let mut dap = Dap::default();
        for _ in 0..200 {
            let (_, t) = dap.step(&s, &IDENTITY, 15_000.0, 0.0);
            assert_eq!(t, TrimDrive::default());
        }
    }
}
