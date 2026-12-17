//! P52, IMU realign, option 3 (REFSMMAT), of the simplified CMC (APS-112), after Comanche055's
//! [SRC-02 `P51-P53.agc` PROG52, R51, R52, R53, R54 CHKSDATA, R55; `STAR_TABLES.agc` CATLOG;
//! `COMGEOM1` SXTNB, NB1NB2].
//!
//! 1. V04N06 flashes the option code (R1 00001) and the option (R2): 00003, the REFSMMAT, which
//!    V22 can load; PRO.
//! 2. V50N25 flashes 00015, celestial body acquisition: ENTR for the crew's choice.
//! 3. For each of two stars: V01N70 flashes the star code (octal, 01–45), which V21 loads; PRO.
//!    With the optics mode switch at CMC the computer drives the sextant to the star and shows
//!    V06N92 (the shaft and trunnion it wants). At MANUAL, V51 flashes: please mark. MARK takes
//!    the star's direction from the optics and IMU angles; V50N25 00016 flashes: PRO accepts the
//!    mark, MARK REJECT takes it back. V01N71 flashes the star code; PRO.
//! 4. V06N05 flashes the star angle difference: the angle between the two marked directions
//!    less the angle between the two catalogue stars; PRO (ENTR skips the torquing).
//! 5. V06N93 flashes the gyro torquing angles: the turn that brings the stable member onto the
//!    REFSMMAT; PRO torques the gyros, at 3200 pulses a second of 2⁻²¹ revolution on each
//!    axis.
//! 6. V50N25 flashes 00014: PRO aligns again, ENTR ends in P00.
//!
//! Simplifications: no automatic star pair (PRO on 00015 is refused); no Sun, Earth, Moon or
//! planet (codes 46–50, 00); one mark a star; the torquing angles come from the two stars'
//! directions (TRIAD) rather than AXISGEN's; the gyros turn on all three axes at once; no
//! alarm 407 or 404.

use super::conic::{Vector, cross, dot, norm, scale, sub, unit};
use super::navigation::Matrix;
use crate::io::{Optics, OpticsMode};
use crate::trig::{asin, atan2, cos, sin};

/// The navigation stars, unit vectors in the basic reference system [SRC-01 CONTROLLED_CONSTANTS,
/// STAR 1 to 37; SRC-02 `STAR_TABLES.agc` CATLOG: the same 37 stars].
pub const CATALOGUE: [[f64; 3]; 37] = [
    [0.8748658918, 0.0260879174, 0.4836621670],
    [0.9342640400, 0.1735073142, -0.3115219339],
    [0.4775639450, 0.1166004340, 0.8708254803],
    [0.4917678276, 0.2204887125, -0.8423473935],
    [0.0130968840, 0.0078062795, 0.9998837600],
    [0.5450107404, 0.5314955466, -0.6484410356],
    [0.7032235469, 0.7075846047, 0.0692868685],
    [0.4105636020, 0.4988110001, 0.7632988371],
    [0.3507315038, 0.8926333307, 0.2831839492],
    [0.2011399589, 0.9690337941, -0.1432348512],
    [0.1371725575, 0.6813721061, 0.7189685267],
    [-0.0614937230, 0.6031563286, -0.7952489957],
    [-0.1820751783, 0.9404899869, -0.2869271926],
    [-0.4118589524, 0.9065485360, 0.0924226975],
    [-0.3612508532, 0.5747270840, -0.7342932655],
    [-0.4657947941, 0.4774785033, 0.7450164351],
    [-0.7742591356, 0.6152504197, -0.1482892839],
    [-0.8608205219, 0.4636213989, 0.2098647835],
    [-0.9656605484, 0.0525933156, 0.2544280809],
    [-0.9525211695, -0.0593434796, -0.2986331746],
    [-0.4523440203, -0.0493710140, -0.8904759346],
    [-0.9170097662, -0.3502146628, -0.1908999176],
    [-0.5812035376, -0.2909171294, 0.7599800468],
    [-0.6898393233, -0.4182330640, -0.5909338474],
    [-0.7861763936, -0.5217996305, 0.3311371675],
    [-0.5326876930, -0.7160644554, 0.4511047742],
    [-0.3516499609, -0.8240752703, -0.4441196390],
    [-0.1146237858, -0.3399692557, -0.9334250333],
    [-0.1124304773, -0.9694934200, 0.2178116072],
    [0.1217293692, -0.7702732847, 0.6259880410],
    [0.2069525789, -0.8719885748, -0.4436288486],
    [0.4537196908, -0.8779508801, 0.1527766153],
    [0.5520184464, -0.7933187400, -0.2567508745],
    [0.3201817378, -0.4436021946, -0.8370786986],
    [0.4541086270, -0.5392368197, 0.7092312789],
    [0.8139832631, -0.5557243189, 0.1691204557],
    [0.8342971408, -0.2392481515, -0.4966976975],
];

/// NB1NB2, cos and sin of the shaft axis' tilt from +Z toward +X [SRC-02 `COMGEOM1`].
pub const NB1NB2: (f64, f64) = (0.843_175_692_0, 0.537_638_124_1);

/// One gyro torquing pulse, rad: 2⁻²¹ revolution [SRC-02 IMUPULSE].
pub const GYRO_PULSE: f64 = std::f64::consts::TAU / 2_097_152.0;
/// The share of the optics' error each drive asks for [SRC-02 OPTDRIVE].
pub const OPTICS_GAIN: f64 = 0.25;
/// The optics drive's period, s [SRC-02 OPTDRIVE].
pub const OPTICS_PERIOD: f64 = 0.48;
/// The most CDU counts one drive asks for [SRC-02 OPTDRIVE].
pub const OPTICS_MOST: f64 = 165.0;
/// One optics shaft CDU count, rad: a turn over 2^15.
pub const SHAFT_COUNT: f64 = std::f64::consts::TAU / 32_768.0;
/// One optics trunnion CDU count, rad: 90° over 2^15.
pub const TRUNNION_COUNT: f64 = std::f64::consts::TAU / 4.0 / 32_768.0;

/// The gyro torquing pulse rate, a second [SRC-02 IMUPULSE].
pub const GYRO_RATE: f64 = 3200.0;

/// The star line of sight at shaft `shaft` and trunnion `trunnion` (rad), body axes [SRC-02
/// SXTNB].
pub fn line_of_sight(shaft: f64, trunnion: f64) -> Vector {
    let (c, s) = NB1NB2;
    let st = sin(trunnion);
    let o = [cos(shaft) * st, sin(shaft) * st, cos(trunnion)];
    [c * o[0] + s * o[2], o[1], c * o[2] - s * o[0]]
}

/// The shaft and trunnion angles (rad) putting the line of sight on `direction`, body axes, the
/// shaft within ±180°.
pub fn optics_angles(direction: Vector) -> [f64; 2] {
    let (c, s) = NB1NB2;
    let d = unit(direction);
    let o = [c * d[0] - s * d[2], d[1], s * d[0] + c * d[2]];
    [
        atan2(o[1], o[0]),
        atan2((o[0] * o[0] + o[1] * o[1]).sqrt(), o[2]),
    ]
}

/// Navigation star `code` (its number, 1–37; keyed in octal) in the reference frame.
pub fn star(code: u8) -> Option<Vector> {
    let n = usize::from(code);
    (1..=CATALOGUE.len()).contains(&n).then(|| CATALOGUE[n - 1])
}

/// `m` times `v`.
fn apply(m: &Matrix, v: Vector) -> Vector {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

/// `m`'s transpose times `v`.
fn apply_t(m: &Matrix, v: Vector) -> Vector {
    let mut r = [0.0; 3];
    for (i, row) in m.iter().enumerate() {
        for k in 0..3 {
            r[k] += row[k] * v[i];
        }
    }
    r
}

/// The direction a mark sees, stable-member axes: the line of sight of `optics`, turned by the
/// body-to-stable matrix `body` the IMU angles give.
pub fn sighting(body: &Matrix, optics: &Optics) -> Vector {
    apply(body, line_of_sight(optics.shaft, optics.trunnion))
}

/// The angle between two unit vectors, rad.
fn angle(a: Vector, b: Vector) -> f64 {
    atan2(norm(cross(a, b)), dot(a, b))
}

/// The star angle difference (rad): the angle between the marked directions less the angle
/// between the catalogue's, in absolute value [SRC-02 R54].
pub fn star_angle_difference(marked: [Vector; 2], catalogue: [Vector; 2]) -> f64 {
    (angle(marked[0], marked[1]) - angle(catalogue[0], catalogue[1])).abs()
}

/// The triad of two directions: the first, the normal to both, and the third (columns).
fn triad(a: Vector, b: Vector) -> [Vector; 3] {
    let x = unit(a);
    let y = unit(cross(a, b));
    [x, y, cross(x, y)]
}

/// The gyro torquing angles (rad, about the stable member's axes): the turn that takes the
/// stable member's directions of the stars, `desired` (from the REFSMMAT), to the measured ones,
/// `marked`. Torqued by it, the stable member lies on the REFSMMAT.
pub fn torquing_angles(marked: [Vector; 2], desired: [Vector; 2]) -> Vector {
    if norm(cross(marked[0], marked[1])) < 1e-9 || norm(cross(desired[0], desired[1])) < 1e-9 {
        // The same star twice: no alignment from it.
        return [0.0; 3];
    }
    let m = triad(marked[0], marked[1]);
    let d = triad(desired[0], desired[1]);
    // R = M·Dᵀ, with the triads' vectors as columns.
    let r = |i: usize, j: usize| (0..3).map(|k| m[k][i] * d[k][j]).sum::<f64>();
    let v = [
        (r(2, 1) - r(1, 2)) * 0.5,
        (r(0, 2) - r(2, 0)) * 0.5,
        (r(1, 0) - r(0, 1)) * 0.5,
    ];
    let s = norm(v);
    if s < 1e-15 {
        return v;
    }
    scale(v, asin(s.min(1.0)) / s)
}

/// Where P52 stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// V04N06: the option.
    Option,
    /// V50N25 00015: celestial body acquisition.
    Acquisition,
    /// V01N70: the star code.
    StarCode,
    /// V06N92: the computer drives the optics to the star.
    AutoOptics,
    /// V51: please mark.
    Mark,
    /// V50N25 00016: the mark taken, to accept.
    Marked,
    /// V01N71: the star code marked.
    Sighted,
    /// V06N05: the star angle difference.
    Difference,
    /// V06N93: the torquing angles.
    Angles,
    /// V06N93 shown while the gyros turn.
    Torquing,
    /// V50N25 00014: align again or end.
    Again,
}

/// A program's display: verb, noun, and whether it flashes.
pub type Request = (u8, u8, bool);

/// P52's progress and its results.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct P52 {
    /// Where it stands.
    pub stage: Stage,
    /// The option loaded in N06 R2.
    pub option: u8,
    /// The star being sighted, 0 or 1.
    pub index: usize,
    /// The star codes, the stars' numbers (1–37).
    pub codes: [u8; 2],
    /// The marked directions, stable-member axes.
    pub marks: [Option<Vector>; 2],
    /// The mark taken, not yet accepted.
    pub pending: Option<Vector>,
    /// The star angle difference, rad.
    pub difference: f64,
    /// The torquing angles, rad, about X, Y and Z.
    pub torquing: Vector,
    /// The torquing still to do, rad.
    pub remaining: Vector,
    /// The optics angles wanted, rad (N92).
    pub wanted: [f64; 2],
    /// The time since the last optics drive, s.
    pub drive_clock: f64,
}

impl Default for P52 {
    fn default() -> Self {
        P52 {
            stage: Stage::Option,
            option: 3,
            index: 0,
            codes: [0; 2],
            marks: [None; 2],
            pending: None,
            difference: 0.0,
            torquing: [0.0; 3],
            remaining: [0.0; 3],
            wanted: [0.0; 2],
            drive_clock: 0.0,
        }
    }
}

/// What a key did to P52.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Taken.
    Done,
    /// Refused: OPR ERR.
    Refused,
    /// P52 ended: back to P00.
    Ended,
}

impl P52 {
    /// The display P52 asks for.
    pub fn request(&self) -> Request {
        match self.stage {
            Stage::Option => (4, 6, true),
            Stage::Acquisition | Stage::Marked | Stage::Again => (50, 25, true),
            Stage::StarCode => (1, 70, true),
            Stage::AutoOptics => (6, 92, false),
            Stage::Mark => (51, 0, true),
            Stage::Sighted => (1, 71, true),
            Stage::Difference => (6, 5, true),
            Stage::Angles => (6, 93, true),
            Stage::Torquing => (6, 93, false),
        }
    }

    /// The checklist code V50N25 shows.
    pub fn checklist(&self) -> u32 {
        match self.stage {
            Stage::Marked => 0o16,
            Stage::Again => 0o14,
            _ => 0o15,
        }
    }

    /// The star code shown on N70 and N71.
    pub fn code(&self) -> u8 {
        self.codes[self.index]
    }

    /// A star code loaded into N70 or N71.
    pub fn load_code(&mut self, code: u8) {
        self.codes[self.index] = code;
    }

    /// PRO (V33).
    pub fn proceed(&mut self, refsmmat: &Matrix) -> Outcome {
        match self.stage {
            Stage::Option if self.option == 3 => self.stage = Stage::Acquisition,
            Stage::StarCode | Stage::Sighted if star(self.code()).is_none() => {
                return Outcome::Refused;
            }
            Stage::StarCode => self.stage = Stage::AutoOptics,
            Stage::Marked => {
                self.marks[self.index] = self.pending.take();
                self.stage = Stage::Sighted;
            }
            Stage::Sighted if self.index == 0 => {
                self.index = 1;
                self.stage = Stage::StarCode;
            }
            Stage::Sighted => self.compute(refsmmat),
            Stage::Difference => self.stage = Stage::Angles,
            Stage::Angles => {
                self.remaining = self.torquing;
                self.stage = Stage::Torquing;
            }
            Stage::Again => {
                *self = P52 {
                    stage: Stage::Acquisition,
                    ..P52::default()
                };
            }
            _ => return Outcome::Refused,
        }
        Outcome::Done
    }

    /// ENTR on a flashing display.
    pub fn enter(&mut self) -> Outcome {
        match self.stage {
            Stage::Acquisition => {
                self.index = 0;
                self.stage = Stage::StarCode;
            }
            Stage::Difference | Stage::Angles => self.stage = Stage::Again,
            Stage::Again => return Outcome::Ended,
            _ => return Outcome::Refused,
        }
        Outcome::Done
    }

    /// The star angle difference and the torquing angles from the two marks.
    fn compute(&mut self, refsmmat: &Matrix) {
        let (Some(a), Some(b)) = (self.marks[0], self.marks[1]) else {
            return;
        };
        let desired = self
            .codes
            .map(|c| apply(refsmmat, star(c).unwrap_or([1.0, 0.0, 0.0])));
        self.difference = star_angle_difference([a, b], desired);
        self.torquing = torquing_angles([a, b], desired);
        self.stage = Stage::Difference;
    }

    /// One step of `dt` seconds with the optics read in `optics` and the body-to-stable matrix
    /// `body`: the optics drive (shaft, trunnion, rad) and the gyro torquing (rad).
    pub fn step(
        &mut self,
        dt: f64,
        optics: &Optics,
        body: &Matrix,
        refsmmat: &Matrix,
    ) -> ([f64; 2], [f64; 3]) {
        let mut drive = [0.0; 2];
        let mut gyro = [0.0; 3];
        match self.stage {
            Stage::AutoOptics => {
                if optics.mode == OpticsMode::Manual {
                    self.stage = Stage::Mark;
                } else if let Some(s) = star(self.code()) {
                    let body_star = apply_t(body, apply(refsmmat, s));
                    self.wanted = optics_angles(body_star);
                    if optics.mode == OpticsMode::Cmc {
                        self.drive_clock += dt;
                    }
                    if optics.mode == OpticsMode::Cmc && self.drive_clock >= OPTICS_PERIOD {
                        // As OPTDRIVE: every 480 ms, a quarter of the error into the optics
                        // error counters, at most 165 CDU counts.
                        self.drive_clock -= OPTICS_PERIOD;
                        let pi = std::f64::consts::PI;
                        let shaft = (self.wanted[0] - optics.shaft + pi).rem_euclid(2.0 * pi) - pi;
                        let most = |count: f64| OPTICS_MOST * count;
                        drive = [
                            (shaft * OPTICS_GAIN).clamp(-most(SHAFT_COUNT), most(SHAFT_COUNT)),
                            ((self.wanted[1] - optics.trunnion) * OPTICS_GAIN)
                                .clamp(-most(TRUNNION_COUNT), most(TRUNNION_COUNT)),
                        ];
                    }
                }
            }
            Stage::Mark if optics.mark => {
                self.pending = Some(sighting(body, optics));
                self.stage = Stage::Marked;
            }
            Stage::Marked if optics.reject => {
                self.pending = None;
                self.stage = Stage::Mark;
            }
            Stage::Torquing => {
                let most = GYRO_RATE * GYRO_PULSE * dt;
                for (k, g) in gyro.iter_mut().enumerate() {
                    *g = self.remaining[k].clamp(-most, most);
                }
                self.remaining = sub(self.remaining, gyro);
                if norm(self.remaining) < 1e-12 {
                    self.stage = Stage::Again;
                }
            }
            _ => {}
        }
        (drive, gyro)
    }
}

#[cfg(test)]
#[path = "p52_tests.rs"]
mod tests;
