//! The command module's optics (APS-112): the sextant's star line of sight and the scanning
//! telescope, both turned by the shaft and the trunnion, with the optics mode switch and the
//! optics hand controller.
//!
//! - **Geometry** [SRC-02 `COMGEOM1` SXTNB, NB1NB2]: the star line of sight is
//!   NB1NB2·(cos S sin T, sin S sin T, cos T) in body (navigation base) axes, with NB1NB2 a turn
//!   of 32.52° about Y: the shaft axis lies in the X–Z plane, 32.52° from +Z toward +X.
//! - **Limits**: shaft ±270° [SRC-02 `270DEG`], trunnion 0 to 90°.
//! - **Modes**: at ZERO both angles drive to zero; at CMC the computer's drive turns them; at
//!   MANUAL the hand controller does, slow or fast.
//! - **Views**: the sextant's field is 1.8° across (28 power), the telescope's 60° (unity power);
//!   the telescope follows the shaft and the sextant's trunnion.
//!
//! Simplifications: one line of sight (the landmark line is not modelled); the telescope looks
//! where the sextant does; the servos turn at a fixed rate; the hand controller is a three-way
//! switch on each axis. The rates are placeholders (research R6).

use apollosim_agc::{
    io::{Optics as Reading, OpticsMode},
    trig::{atan2, cos, sin},
};

use crate::math::{Quat, Vec3};

/// cos and sin of the shaft axis' tilt from +Z [SRC-02 NB1NB2].
const NB: (f64, f64) = (0.843_175_692_0, 0.537_638_124_1);

/// The shaft's travel, rad: ±270°.
pub const SHAFT_LIMIT: f64 = 270.0 * DEG;
/// The trunnion's travel, rad: 90°.
pub const TRUNNION_LIMIT: f64 = 90.0 * DEG;
/// The sextant's field of view, rad.
pub const SEXTANT_FIELD: f64 = 1.8 * DEG;
/// The telescope's field of view, rad.
pub const TELESCOPE_FIELD: f64 = 60.0 * DEG;
/// The servos' rates, shaft and trunnion, rad/s (placeholder).
pub const SERVO_RATE: [f64; 2] = [20.0 * DEG, 10.0 * DEG];
/// The hand controller's slow rate, rad/s (placeholder).
pub const HAND_SLOW: f64 = 0.05 * DEG;
/// The hand controller's fast rate, rad/s (placeholder).
pub const HAND_FAST: f64 = 2.0 * DEG;

const DEG: f64 = std::f64::consts::PI / 180.0;

/// The optics.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Optics {
    /// The shaft angle, rad.
    pub shaft: f64,
    /// The trunnion angle, rad.
    pub trunnion: f64,
    /// The optics mode switch.
    pub mode: OpticsMode,
    /// The hand controller's fast rate selected.
    pub fast: bool,
    /// The hand controller held on the shaft and the trunnion: −1, 0 or +1 each.
    pub hand: [i8; 2],
    /// The optics error counters: the turn the computer asked for and the servos have yet to
    /// make, rad, shaft and trunnion.
    pub error: [f64; 2],
}

impl Optics {
    /// The star line of sight, body axes.
    pub fn line_of_sight(&self) -> Vec3 {
        line_of_sight(self.shaft, self.trunnion)
    }

    /// The view's axes, body axes: the line of sight, then the image's right (toward a growing
    /// shaft angle) and up (toward a growing trunnion angle); right × up points back at the eye.
    pub fn frame(&self) -> (Vec3, Vec3, Vec3) {
        let u = self.line_of_sight();
        let (s, c) = (sin(self.shaft), cos(self.shaft));
        let up = nb(Vec3::new(
            c * cos(self.trunnion),
            s * cos(self.trunnion),
            -sin(self.trunnion),
        ));
        let right = u.cross(up);
        (u, right, up)
    }

    /// One step of `dt` seconds: the switch's mode turns the optics: at CMC the computer's
    /// `drive` (shaft, trunnion, rad) adds to the error counters the servos null.
    pub fn step(&mut self, dt: f64, drive: [f64; 2]) {
        let limit = |k: usize| SERVO_RATE[k] * dt;
        let turn = match self.mode {
            OpticsMode::Zero => {
                self.error = [0.0; 2];
                [-self.shaft, -self.trunnion]
            }
            OpticsMode::Cmc => {
                // The drive adds to the error counters; the servos turn to null them.
                let mut turn = [0.0; 2];
                for k in 0..2 {
                    self.error[k] += drive[k];
                    turn[k] = self.error[k].clamp(-limit(k), limit(k));
                    self.error[k] -= turn[k];
                }
                turn
            }
            OpticsMode::Manual => {
                self.error = [0.0; 2];
                let rate = if self.fast { HAND_FAST } else { HAND_SLOW };
                [
                    f64::from(self.hand[0]) * rate * dt,
                    f64::from(self.hand[1]) * rate * dt,
                ]
            }
        };
        self.shaft =
            (self.shaft + turn[0].clamp(-limit(0), limit(0))).clamp(-SHAFT_LIMIT, SHAFT_LIMIT);
        self.trunnion =
            (self.trunnion + turn[1].clamp(-limit(1), limit(1))).clamp(0.0, TRUNNION_LIMIT);
    }

    /// What the computer reads, with the MARK and MARK REJECT buttons.
    pub fn reading(&self, mark: bool, reject: bool) -> Reading {
        Reading {
            shaft: self.shaft,
            trunnion: self.trunnion,
            mode: self.mode,
            mark,
            reject,
        }
    }
}

/// `v` turned by NB1NB2: optics axes to body axes.
fn nb(v: Vec3) -> Vec3 {
    let (c, s) = NB;
    Vec3::new(c * v.x + s * v.z, v.y, c * v.z - s * v.x)
}

/// The star line of sight at shaft `shaft` and trunnion `trunnion`, body axes [SRC-02 SXTNB].
pub fn line_of_sight(shaft: f64, trunnion: f64) -> Vec3 {
    let st = sin(trunnion);
    nb(Vec3::new(cos(shaft) * st, sin(shaft) * st, cos(trunnion)))
}

/// The shaft and trunnion angles that put the line of sight on `direction` (body axes), the
/// shaft within ±180°; `None` past the trunnion's 90°.
pub fn angles_to(direction: Vec3) -> Option<[f64; 2]> {
    let (c, s) = NB;
    let d = direction * (1.0 / direction.norm());
    // NB1NB2's transpose: body to optics axes.
    let o = Vec3::new(c * d.x - s * d.z, d.y, s * d.x + c * d.z);
    let trunnion = atan2((o.x * o.x + o.y * o.y).sqrt(), o.z);
    if trunnion > TRUNNION_LIMIT {
        return None;
    }
    Some([atan2(o.y, o.x), trunnion])
}

/// The turn about `angles`' direction by their length (rad): a rotation vector as a quaternion.
pub fn turn(angles: Vec3) -> Quat {
    let a = angles.norm();
    if a < 1e-12 {
        return Quat::new(1.0, angles.x * 0.5, angles.y * 0.5, angles.z * 0.5).normalized();
    }
    let k = sin(a * 0.5) / a;
    Quat::new(cos(a * 0.5), angles.x * k, angles.y * k, angles.z * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec3, b: Vec3, tol: f64) -> bool {
        (a - b).norm() < tol
    }

    #[test]
    fn at_zero_the_line_of_sight_is_the_shaft_axis_32_5_degrees_from_z() {
        let u = line_of_sight(0.0, 0.0);
        assert!(close(u, Vec3::new(NB.1, 0.0, NB.0), 1e-12));
        let tilt = u.dot(Vec3::new(0.0, 0.0, 1.0)).acos().to_degrees();
        assert!((tilt - 32.52).abs() < 0.01, "{tilt}");
    }

    #[test]
    fn the_angles_to_a_direction_invert_the_line_of_sight() {
        for (s, t) in [(10.0, 20.0), (-120.0, 45.0), (170.0, 80.0), (0.0, 5.0)] {
            let (s, t) = (f64::to_radians(s), f64::to_radians(t));
            let [s2, t2] = angles_to(line_of_sight(s, t)).unwrap();
            assert!((s - s2).abs() < 1e-9 && (t - t2).abs() < 1e-9, "{s} {t}");
        }
        // Behind the shaft axis: past the trunnion's travel.
        assert!(angles_to(Vec3::new(-NB.1, 0.0, -NB.0)).is_none());
    }

    #[test]
    fn the_frame_faces_the_eye_and_follows_the_shaft_and_trunnion() {
        let o = Optics {
            shaft: 0.7,
            trunnion: 0.4,
            ..Optics::default()
        };
        let (u, right, up) = o.frame();
        assert!(
            u.dot(right).abs() < 1e-9 && u.dot(up).abs() < 1e-9,
            "{}",
            u.dot(up)
        );
        assert!(close(right.cross(up), -u, 1e-9));
        let ahead = line_of_sight(0.7, 0.4 + 1e-6);
        assert!((ahead - u).dot(up) > 0.0);
        let side = line_of_sight(0.7 + 1e-6, 0.4);
        assert!((side - u).dot(right) > 0.0);
    }

    #[test]
    fn zero_drives_both_angles_home_at_the_servo_rate() {
        let mut o = Optics {
            shaft: 0.5,
            trunnion: 0.3,
            mode: OpticsMode::Zero,
            ..Optics::default()
        };
        o.step(0.02, [0.0; 2]);
        assert!((o.shaft - (0.5 - SERVO_RATE[0] * 0.02)).abs() < 1e-12);
        for _ in 0..500 {
            o.step(0.02, [0.0; 2]);
        }
        assert_eq!((o.shaft, o.trunnion), (0.0, 0.0));
    }

    #[test]
    fn the_computer_drives_at_cmc_and_the_hand_controller_at_manual() {
        let mut o = Optics {
            mode: OpticsMode::Cmc,
            ..Optics::default()
        };
        o.step(0.02, [0.001, 0.002]);
        assert_eq!((o.shaft, o.trunnion), (0.001, 0.002));
        // A drive past the servo's rate stays in the error counters, made over the next steps.
        o.step(0.02, [0.0, 1.0]);
        let step = SERVO_RATE[1] * 0.02;
        assert!((o.trunnion - 0.002 - step).abs() < 1e-12);
        assert!((o.error[1] - (1.0 - step)).abs() < 1e-12);
        for _ in 0..1000 {
            o.step(0.02, [0.0; 2]);
        }
        assert!(
            (o.trunnion - 1.002).abs() < 1e-12 && o.error[1].abs() < 1e-12,
            "{o:?}"
        );
        o.trunnion = 0.002;
        o.mode = OpticsMode::Manual;
        o.hand = [1, -1];
        o.step(1.0, [1.0, 1.0]);
        assert!((o.shaft - 0.001 - HAND_SLOW).abs() < 1e-12);
        assert!((o.trunnion - (0.002 - HAND_SLOW)).abs() < 1e-12);
        o.step(10.0, [0.0; 2]);
        assert_eq!(o.trunnion, 0.0, "stops at zero");
        o.fast = true;
        o.hand = [-1, 1];
        o.step(1.0, [0.0; 2]);
        assert!((o.trunnion - HAND_FAST).abs() < 1e-12);
    }

    #[test]
    fn the_optics_stop_at_their_limits() {
        let mut o = Optics {
            shaft: SHAFT_LIMIT - 0.01,
            trunnion: TRUNNION_LIMIT - 0.01,
            mode: OpticsMode::Cmc,
            ..Optics::default()
        };
        o.step(1.0, [1.0, 1.0]);
        assert_eq!((o.shaft, o.trunnion), (SHAFT_LIMIT, TRUNNION_LIMIT));
        let r = o.reading(true, false);
        assert!(r.mark && !r.reject && r.mode == OpticsMode::Cmc);
    }

    #[test]
    fn a_turn_vector_turns_about_itself() {
        let q = turn(Vec3::new(0.0, 0.0, std::f64::consts::FRAC_PI_2));
        assert!(close(
            q.rotate(Vec3::new(1.0, 0.0, 0.0)),
            Vec3::new(0.0, 1.0, 0.0),
            1e-12
        ));
        let small = turn(Vec3::new(1e-13, 0.0, 0.0));
        assert!((small.norm() - 1.0).abs() < 1e-15);
    }
}
