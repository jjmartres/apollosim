//! P57, the lunar surface alignment (APS-124), after Luminary099 [SRC-01 `P51-P53.agc` P57, R59;
//! `AOTMARK.agc` SURFSTAR; `LUNAR_LANDING_GUIDANCE_EQUATIONS.agc` none].
//!
//! 1. V04N06 flashes the option code (R1 00001) and the option (R2): 00003 for the REFSMMAT the
//!    computer holds, 00004 for the landing site's orientation at a time to come; V22 loads it.
//!    PRO.
//! 2. V05N06 flashes the technique code (R1 00010), the technique (R2) and the flag bits (R3):
//!    00002 for two stars, 00003 for gravity and one star; V22 loads it. PRO.
//! 3. For option 4, V06N34 flashes the alignment time (TALIGN), which V25 loads; PRO.
//! 4. For technique 3, the accelerometers are summed over 40 s (the gravity determination), then
//!    V06N04 flashes the angle between the measured and the expected gravity; PRO. V06N22
//!    flashes the gimbal angles for the alignment (Luminary's coarse alignment, here the angles
//!    as they are: no coarse alignment is needed); PRO.
//! 5. For each star: V01N70 flashes the star code (octal, 01–45), which V21 loads; PRO. With the
//!    star in a detent, R59's acquisition aid V06N79 shows the cursor, the spiral and the detent
//!    where the computer expects it; PRO. V01N71 flashes the detent and the star code (00DCC),
//!    which V21 loads; PRO. V54N71 flashes: MARK X or MARK Y, taken with the IMU angles. V06N79
//!    flashes for the cursor and the spiral the crew read on the reticle, which V24 loads; PRO
//!    takes the star's direction (SURFSTAR), V32 or MARK REJECT marks again.
//! 6. V06N05 flashes the star angle difference (for technique 3, the angle between gravity and the
//!    star less the expected one); PRO.
//! 7. V06N93 flashes the gyro torquing angles; PRO torques the gyros (3,200 pulses a second of
//!    2⁻²¹ revolution), ENTR skips the torquing.
//! 8. V06N89 flashes the landing site (latitude, longitude/2, altitude); PRO ends in P00.
//!
//! V34 ends P57 at any flashing display.
//!
//! Simplifications: the Moon's orientation is the scenario's, a uniform turn about a fixed spin
//! vector from an epoch (Luminary's RLS and WM); techniques 0 and 1 are refused; one mark a star;
//! the torquing angles come from the two directions (TRIAD) rather than AXISGEN's; the gyros
//! turn on all three axes at once; no alarm 404 (a star outside the detents simply gets no
//! acquisition aid).

use std::time::Duration;

use super::Lgc;
use super::aot;
use super::conic::{Vector, cross, dot, norm, unit};
use super::navigation::{Matrix, body_to_stable};
use super::p52::{GYRO_PULSE, GYRO_RATE, star, star_angle_difference, torquing_angles};
use crate::dsky::Pair;
use crate::io::{Cdu, Sensors};
use crate::trig::{atan2, cos, sin};

/// The gravity determination's length.
pub const GRAVITY_TIME: Duration = Duration::from_secs(40);

/// Where P57 stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// P57 does not run.
    #[default]
    Idle,
    /// V04N06: the option.
    Option,
    /// V05N06: the technique.
    Technique,
    /// V06N34: the alignment time (option 4).
    Talign,
    /// The accelerometers summed (technique 3).
    Gravity,
    /// V06N04: the gravity error.
    GravityError,
    /// V06N22: the gimbal angles (technique 3).
    Gimbals,
    /// V01N70: the star code.
    StarCode,
    /// V06N79: R59's acquisition aid.
    Aid,
    /// V01N71: the detent and the star code.
    Detent,
    /// V54N71: mark X or Y.
    Mark,
    /// V06N79: the cursor and the spiral read.
    Reticle,
    /// V06N05: the star angle difference.
    Difference,
    /// V06N93: the torquing angles.
    Angles,
    /// V06N93 shown while the gyros turn.
    Torquing,
    /// V50N25, checklist code 00014 (P57POST): PRO to align again, ENTR to finish.
    Check,
    /// V06N89: the landing site (after a two-star alignment).
    Site,
}

/// The Moon's orientation as the computer knows it: the site's axes (up, north, west) in the
/// basic reference system at an epoch, and the Moon's spin vector there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    /// The epoch, computer clock.
    pub epoch: Duration,
    /// The site's up, north and west at the epoch, basic reference system (rows).
    pub site: Matrix,
    /// The Moon's spin, rad/s, basic reference system.
    pub spin: Vector,
}

/// `v` turned by the rotation vector `w` (rad).
fn rotate(v: Vector, w: Vector) -> Vector {
    let angle = norm(w);
    if angle < 1e-15 {
        return v;
    }
    let k = [w[0] / angle, w[1] / angle, w[2] / angle];
    let (c, s) = (cos(angle), sin(angle));
    let kv = cross(k, v);
    let kd = dot(k, v) * (1.0 - c);
    [
        v[0] * c + kv[0] * s + k[0] * kd,
        v[1] * c + kv[1] * s + k[1] * kd,
        v[2] * c + kv[2] * s + k[2] * kd,
    ]
}

impl Moon {
    /// The site's up, north and west (rows) in the basic reference system at `at`.
    pub fn site_at(&self, at: Duration) -> Matrix {
        let dt = at.as_secs_f64() - self.epoch.as_secs_f64();
        let w = [self.spin[0] * dt, self.spin[1] * dt, self.spin[2] * dt];
        self.site.map(|row| rotate(row, w))
    }
}

/// `m` times `v`.
fn apply(m: &Matrix, v: Vector) -> Vector {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

/// `m` transposed times `v`.
fn apply_t(m: &Matrix, v: Vector) -> Vector {
    let mut out = [0.0; 3];
    for (k, o) in out.iter_mut().enumerate() {
        *o = m[0][k] * v[0] + m[1][k] * v[1] + m[2][k] * v[2];
    }
    out
}

/// The angle between two vectors, rad.
fn angle(a: Vector, b: Vector) -> f64 {
    atan2(norm(cross(a, b)), dot(a, b))
}

/// P57's state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// Where P57 stands.
    pub stage: Stage,
    /// The option: 3 (REFSMMAT) or 4 (landing site).
    pub option: u8,
    /// The technique: 2 (two stars) or 3 (gravity and one star).
    pub technique: u8,
    /// TALIGN, computer clock (N34).
    pub talign: Duration,
    /// The REFSMMAT: basic reference system to stable member (rows: the stable member's axes).
    pub refsmmat: Matrix,
    /// The Moon's orientation, from the scenario; P57 needs it.
    pub moon: Option<Moon>,
    /// The star code being sighted (N70), its number 1–37.
    pub code: u8,
    /// The detent loaded (N71), 1–6.
    pub detent: u8,
    /// The cursor and the spiral loaded (N79), degrees.
    pub reticle: (f64, f64),
    /// R59's acquisition aid: cursor and spiral (degrees) and detent.
    pub aid: (f64, f64, u8),
    /// The IMU angles at the mark.
    mark: Option<Cdu>,
    /// The sightings so far: measured (stable member) and expected directions.
    measured: [Vector; 2],
    expected: [Vector; 2],
    /// How many directions are taken (gravity counts as one).
    taken: usize,
    /// The accelerometer pulses summed and since when.
    pulses: [i64; 3],
    since: Duration,
    /// The gravity error (N04), rad.
    pub gravity_error: f64,
    /// The star angle difference (N05), rad.
    pub difference: f64,
    /// The torquing angles (N93), rad.
    pub angles: Vector,
    /// The torquing still to send, rad.
    remaining: Vector,
    /// The IMU angles at the last step (N22).
    pub gimbals: Cdu,
}

impl Default for Surface {
    fn default() -> Self {
        Surface {
            stage: Stage::Idle,
            option: 3,
            technique: 2,
            talign: Duration::ZERO,
            refsmmat: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            moon: None,
            code: 0,
            detent: 2,
            reticle: (0.0, 0.0),
            aid: (0.0, 0.0, 0),
            mark: None,
            measured: [[0.0; 3]; 2],
            expected: [[0.0; 3]; 2],
            taken: 0,
            pulses: [0; 3],
            since: Duration::ZERO,
            gravity_error: 0.0,
            difference: 0.0,
            angles: [0.0; 3],
            remaining: [0.0; 3],
            gimbals: Cdu::default(),
        }
    }
}

impl Surface {
    /// The directions the alignment needs: two.
    fn needed(&self) -> usize {
        2
    }
}

impl Lgc {
    /// V37E57E: P57 needs the Moon's orientation.
    pub(crate) fn start_p57(&mut self) -> bool {
        if self.surface.moon.is_none() {
            return false;
        }
        let s = &mut self.surface;
        *s = Surface {
            stage: Stage::Option,
            option: 3,
            technique: 2,
            talign: self.clock,
            refsmmat: s.refsmmat,
            moon: s.moon,
            detent: s.detent,
            ..Surface::default()
        };
        true
    }

    pub(crate) fn p57_first_display(&mut self) {
        self.flash_p57(4, 6);
    }

    fn flash_p57(&mut self, verb: u8, noun: u8) {
        self.take_dsky();
        let shown = if matches!(verb, 50 | 54) { 1 } else { verb };
        self.request_display(shown, noun);
        if matches!(verb, 50 | 54) {
            self.display.verb = Pair::number(verb).unwrap_or(Pair::BLANK);
        }
        self.display.flashing = true;
    }

    /// The stage's display.
    fn p57_display(&mut self) {
        match self.surface.stage {
            Stage::Option => self.flash_p57(4, 6),
            Stage::Technique => self.flash_p57(5, 6),
            Stage::Talign => self.flash_p57(6, 34),
            Stage::GravityError => self.flash_p57(6, 4),
            Stage::Gimbals => self.flash_p57(6, 22),
            Stage::StarCode => self.flash_p57(1, 70),
            Stage::Aid | Stage::Reticle => self.flash_p57(6, 79),
            Stage::Detent => self.flash_p57(1, 71),
            Stage::Mark => self.flash_p57(54, 71),
            Stage::Difference => self.flash_p57(6, 5),
            Stage::Angles => self.flash_p57(6, 93),
            Stage::Torquing => {
                self.take_dsky();
                self.request_display(6, 93);
                self.display.flashing = false;
            }
            Stage::Check => self.flash_p57(50, 25),
            Stage::Site => self.flash_p57(6, 89),
            Stage::Gravity | Stage::Idle => {}
        }
    }

    /// The site's up now, stable-member axes of the REFSMMAT.
    fn expected_up(&self) -> Vector {
        let Some(moon) = self.surface.moon else {
            return [1.0, 0.0, 0.0];
        };
        let middle = self.surface.since + GRAVITY_TIME / 2;
        apply(&self.surface.refsmmat, moon.site_at(middle)[0])
    }

    /// After the technique, TALIGN or the gravity: the first star.
    fn p57_next(&mut self) {
        let s = &mut self.surface;
        s.stage = if s.option == 4 && s.stage == Stage::Technique {
            Stage::Talign
        } else if s.technique == 3 && matches!(s.stage, Stage::Technique | Stage::Talign) {
            s.pulses = [0; 3];
            s.since = self.clock;
            Stage::Gravity
        } else {
            Stage::StarCode
        };
        if self.surface.option == 4
            && matches!(self.surface.stage, Stage::Gravity | Stage::StarCode)
            && let Some(moon) = self.surface.moon
        {
            // The new REFSMMAT: the site's axes at TALIGN.
            self.surface.refsmmat = moon.site_at(self.surface.talign);
        }
        self.p57_display();
    }

    /// R59: where the computer expects the star, if in a detent.
    fn acquisition_aid(&self, body: &Matrix) -> Option<(f64, f64, u8)> {
        let catalogue = star(self.surface.code)?;
        let in_body = apply_t(body, apply(&self.surface.refsmmat, catalogue));
        (1..=6)
            .filter_map(|d| {
                let (az, el) = aot::detent(d)?;
                let (sep, _) = aot::in_field(in_body, az, el)?;
                let (c, s) = aot::reticle(in_body, az, el)?;
                Some((sep, (c.to_degrees(), s.to_degrees(), d)))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, aid)| aid)
    }

    /// A direction taken: on to the next star, or to the star angle difference.
    fn take(&mut self, measured: Vector, expected: Vector) {
        let s = &mut self.surface;
        let k = s.taken.min(1);
        s.measured[k] = unit(measured);
        s.expected[k] = unit(expected);
        s.taken += 1;
        if s.taken < s.needed() {
            s.stage = Stage::StarCode;
        } else {
            s.difference = star_angle_difference(s.measured, s.expected);
            s.angles = torquing_angles(s.measured, s.expected);
            s.stage = Stage::Difference;
        }
        self.p57_display();
    }

    /// PRO in P57; `false` when it does not wait for it.
    pub(crate) fn p57_proceed(&mut self) -> bool {
        if self.loading() || self.program != 57 {
            return false;
        }
        match self.surface.stage {
            Stage::Option => {
                // Another option: the display again.
                if matches!(self.surface.option, 3 | 4) {
                    self.surface.stage = Stage::Technique;
                }
                self.p57_display();
            }
            Stage::Technique => {
                if matches!(self.surface.technique, 2 | 3) {
                    self.p57_next();
                } else {
                    self.p57_display();
                }
            }
            Stage::GravityError => {
                self.surface.stage = Stage::Gimbals;
                self.p57_display();
            }
            Stage::Talign | Stage::Gimbals => self.p57_next(),
            Stage::StarCode => {
                if star(self.surface.code).is_none() {
                    return false;
                }
                let body = self.navigation.body_to_stable();
                match self.acquisition_aid(&body) {
                    Some(aid) => {
                        self.surface.aid = aid;
                        self.surface.detent = aid.2;
                        self.surface.stage = Stage::Aid;
                    }
                    None => self.surface.stage = Stage::Detent,
                }
                self.p57_display();
            }
            Stage::Aid => {
                self.surface.stage = Stage::Detent;
                self.p57_display();
            }
            Stage::Detent => {
                if aot::detent(self.surface.detent).is_none() || star(self.surface.code).is_none() {
                    return false;
                }
                self.surface.stage = Stage::Mark;
                self.p57_display();
            }
            Stage::Reticle => {
                let (Some(cdu), Some((az, el)), Some(catalogue)) = (
                    self.surface.mark,
                    aot::detent(self.surface.detent),
                    star(self.surface.code),
                ) else {
                    return false;
                };
                let (cursor, spiral) = self.surface.reticle;
                let los = aot::star(cursor.to_radians(), spiral.to_radians(), az, el);
                let measured = apply(&body_to_stable(&cdu), los);
                let expected = apply(&self.surface.refsmmat, catalogue);
                self.take(measured, expected);
            }
            Stage::Difference => {
                self.surface.stage = Stage::Angles;
                self.p57_display();
            }
            Stage::Angles => {
                self.surface.remaining = self.surface.angles;
                self.surface.stage = Stage::Torquing;
                self.p57_display();
            }
            Stage::Check => {
                // P57JUMP: the technique again.
                let s = &mut self.surface;
                s.taken = 0;
                s.stage = if s.technique == 3 {
                    s.pulses = [0; 3];
                    s.since = self.clock;
                    Stage::Gravity
                } else {
                    Stage::StarCode
                };
                self.p57_display();
            }
            Stage::Site => self.p57_to_p00(),
            Stage::Mark | Stage::Gravity | Stage::Torquing | Stage::Idle => return false,
        }
        true
    }

    /// ENTR (V32) at V06N93: no torquing, to the checklist; at V50N25: the end, through the
    /// landing site after two stars.
    pub(crate) fn p57_enter(&mut self) -> bool {
        if self.program != 57 {
            return false;
        }
        match self.surface.stage {
            Stage::Angles => self.surface.stage = Stage::Check,
            Stage::Check if self.surface.technique == 2 => self.surface.stage = Stage::Site,
            Stage::Check => {
                self.p57_to_p00();
                return true;
            }
            _ => return false,
        }
        self.p57_display();
        true
    }

    /// V32 at V06N79 after the mark: mark again.
    pub(crate) fn p57_recycle(&mut self) -> bool {
        if self.loading() || self.program != 57 || self.surface.stage != Stage::Reticle {
            return false;
        }
        self.surface.mark = None;
        self.surface.stage = Stage::Mark;
        self.p57_display();
        true
    }

    /// V34 in P57: P00.
    pub(crate) fn p57_terminate(&mut self) -> bool {
        if self.program != 57 || self.surface.stage == Stage::Torquing {
            return false;
        }
        self.p57_to_p00();
        true
    }

    fn p57_to_p00(&mut self) {
        self.surface.stage = Stage::Idle;
        self.display.flashing = false;
        self.program = 0;
        self.display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
        self.take_dsky();
        self.stop_monitor();
        self.display.verb = Pair::BLANK;
        self.display.noun = Pair::BLANK;
        self.display.r = [crate::dsky::Register::BLANK; 3];
    }

    /// One step of P57: the marks, the gravity determination and the torquing (rad, about the
    /// stable member's axes).
    pub(crate) fn p57_step(&mut self, dt: Duration, sensors: &Sensors) -> [f64; 3] {
        let mut gyro = [0.0; 3];
        if self.program != 57 {
            return gyro;
        }
        self.surface.gimbals = sensors.imu.cdu;
        // GOFLASH: after the crew's own display or load, the flashing request comes back.
        if !matches!(
            self.surface.stage,
            Stage::Idle | Stage::Gravity | Stage::Torquing
        ) && self.keyboard_idle()
            && !self.display.flashing
            && !self.monitoring()
        {
            self.p57_display();
        }
        let optics = &sensors.optics;
        match self.surface.stage {
            Stage::Mark if optics.mark || optics.mark_y => {
                self.surface.mark = Some(sensors.imu.cdu);
                let aid = self.surface.aid;
                self.surface.reticle = if aid.2 == self.surface.detent {
                    (aid.0, aid.1)
                } else {
                    (0.0, 0.0)
                };
                self.surface.stage = Stage::Reticle;
                self.p57_display();
            }
            Stage::Reticle if optics.reject => {
                self.surface.mark = None;
                self.surface.stage = Stage::Mark;
                self.p57_display();
            }
            Stage::Gravity => {
                for (sum, p) in self.surface.pulses.iter_mut().zip(sensors.imu.pipa) {
                    *sum += i64::from(p);
                }
                if self.clock >= self.surface.since + GRAVITY_TIME {
                    let p = self.surface.pulses.map(|n| n as f64);
                    let expected = self.expected_up();
                    self.surface.gravity_error = angle(p, expected);
                    self.surface.measured[0] = unit(p);
                    self.surface.expected[0] = unit(expected);
                    self.surface.taken = 1;
                    self.surface.stage = Stage::GravityError;
                    self.p57_display();
                }
            }
            Stage::Torquing => {
                let most = GYRO_RATE * GYRO_PULSE * dt.as_secs_f64();
                for (k, g) in gyro.iter_mut().enumerate() {
                    *g = self.surface.remaining[k].clamp(-most, most);
                    self.surface.remaining[k] -= *g;
                }
                if norm(self.surface.remaining) < 1e-12 {
                    self.surface.stage = Stage::Check;
                    self.p57_display();
                }
            }
            _ => {}
        }
        gyro
    }
}

#[cfg(test)]
#[path = "p57_tests.rs"]
mod tests;
