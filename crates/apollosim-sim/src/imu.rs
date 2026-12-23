//! The inertial measurement unit (IMU): its gimbal angles and its accelerometer pulses.
//!
//! The stable member is aligned to the landing site for the descent (the landing REFSMMAT): its
//! axes are the simulation frame's. Three gimbals let the vehicle turn around it. The flight
//! software goes from the stable member to the vehicle by turning about Y by the inner gimbal
//! angle, then about Z by the middle one, then about X by the outer one [SRC-01
//! `POWERED_FLIGHT_SUBROUTINES.agc`, `AX*SR*T`: "in the order Y Z X"]. The CDUs read the angles in
//! counts of 2⁻¹⁵ revolution [SRC-01; SRC-11 §2.1].
//!
//! Three pulse-integrating accelerometers (PIPAs) on the stable member count the velocity change
//! from every force but gravity, in pulses of 1 cm/s [SRC-01 `SERVICER.agc`: "ABDELV =
//! CM/SEC*2(-14)"]; the fraction of a pulse is carried to the next step.
//!
//! Simplifications: a perfect IMU (no drift, bias, scale-factor error or misalignment), aligned
//! once; the CDUs read instantly; gimbal lock and the NO ATT light are not modelled. The angles
//! come from the deterministic arctangent of [`apollosim_agc::trig`], so they are bit-identical
//! on every platform.

use std::{f64::consts::PI, time::Duration};

use apollosim_agc::{
    io::{Cdu, Imu as Reading},
    trig::atan2,
};

use crate::{
    math::{Quat, Vec3},
    state::State,
};

/// One CDU count, 2⁻¹⁵ revolution, in radians [SRC-01; SRC-11 §2.1].
pub const CDU_COUNT: f64 = 2.0 * PI / 32_768.0;
/// One PIPA pulse, 1 cm/s, in m/s [SRC-01 `SERVICER.agc`].
pub const PULSE: f64 = 0.01;

/// Half a revolution, in CDU counts.
const HALF_TURN: f64 = 16_384.0;

/// `angle`, in radians, rounded to the nearest CDU count and wrapped into (−π, π].
fn quantize(angle: f64) -> f64 {
    let mut counts = (angle / CDU_COUNT + 0.5).floor();
    if counts <= -HALF_TURN {
        counts += 2.0 * HALF_TURN;
    } else if counts > HALF_TURN {
        counts -= 2.0 * HALF_TURN;
    }
    counts * CDU_COUNT
}

/// The gimbal angles of `attitude` (body to stable member), as the CDUs read them.
///
/// The rows of the stable-member-to-body matrix T = X(outer)·Z(middle)·Y(inner) are the body
/// axes in stable-member axes, so middle = asin T₀₁, inner = atan2(−T₀₂, T₀₀) and
/// outer = atan2(−T₂₁, T₁₁).
pub fn gimbal_angles(attitude: Quat) -> Cdu {
    let exact = exact_gimbal_angles(attitude);
    Cdu {
        outer: quantize(exact.outer),
        inner: quantize(exact.inner),
        middle: quantize(exact.middle),
    }
}

/// The gimbal angles of `attitude` (body to stable member), unrounded.
pub fn exact_gimbal_angles(attitude: Quat) -> Cdu {
    let x = attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
    let y = attitude.rotate(Vec3::new(0.0, 1.0, 0.0));
    let z = attitude.rotate(Vec3::new(0.0, 0.0, 1.0));
    Cdu {
        outer: atan2(-z.y, y.y),
        inner: atan2(-x.z, x.x),
        middle: atan2(x.y, (x.x * x.x + x.z * x.z).sqrt()),
    }
}

/// The body-to-stable-member attitude at the gimbal angles `cdu` (APS-124: the coarse
/// alignment): turning about Y by the inner angle, Z by the middle one, X by the outer one.
pub fn attitude_at(cdu: Cdu) -> Quat {
    let about = |axis: Vec3, angle: f64| crate::optics::turn(axis * angle);
    (about(Vec3::new(0.0, 1.0, 0.0), cdu.inner)
        * about(Vec3::new(0.0, 0.0, 1.0), cdu.middle)
        * about(Vec3::new(1.0, 0.0, 0.0), cdu.outer))
    .normalized()
}

/// One PIPA pulse of the command module's IMU, 5.85 cm/s, in m/s [SRC-02 `SERVICER207.agc`
/// KPIP1: "1 PULSE = 5.85 CM/SEC"] (APS-104).
pub const CM_PULSE: f64 = 0.0585;

/// An inertial stable member (APS-124): on the lunar surface the site turns under the platform
/// with the Moon. Elsewhere the stable member is the simulation frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Platform {
    /// The stable member's orientation: stable-member axes to the basic reference system.
    pub basic: Quat,
    /// The gyros' drift, rad/s about the stable member's axes.
    pub drift: Vec3,
}

impl Platform {
    /// The stable member in the simulation frame at ground elapsed time `get` (s): stable-member
    /// axes to simulation axes.
    pub fn at(&self, get: f64) -> Quat {
        (crate::sky::to_site(get) * self.basic).normalized()
    }

    /// Drives the gimbals by `turns` (rad: outer, inner, middle) for the vehicle at `attitude`
    /// (body to simulation frame) at `get`: the coarse alignment, the stable member turned so
    /// that the gimbal angles move by `turns`.
    pub fn coarse(&mut self, turns: [f64; 3], attitude: Quat, get: f64) {
        let site = crate::sky::to_site(get);
        let in_sm = ((site * self.basic).conjugate() * attitude).normalized();
        let now = exact_gimbal_angles(in_sm);
        let target = attitude_at(Cdu {
            outer: now.outer + turns[0],
            inner: now.inner + turns[1],
            middle: now.middle + turns[2],
        });
        let platform = (attitude * target.conjugate()).normalized();
        self.basic = (site.conjugate() * platform).normalized();
    }

    /// Turns the stable member by `angles` (rad) about its own axes: the drift over a step and
    /// the computer's gyro torquing.
    pub fn turn(&mut self, angles: Vec3) {
        self.basic = (self.basic * crate::optics::turn(angles)).normalized();
    }
}

/// The IMU: its pulse size and the pulse fractions it carries between steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Imu {
    /// One pulse, m/s.
    pulse: f64,
    /// Per stable-member axis, the part of a pulse not yet sent, in [−0.5, 0.5).
    fraction: [f64; 3],
}

impl Default for Imu {
    /// The LM's IMU: pulses of [`PULSE`].
    fn default() -> Self {
        Imu {
            pulse: PULSE,
            fraction: [0.0; 3],
        }
    }
}

impl Imu {
    /// The command module's IMU: pulses of [`CM_PULSE`].
    pub fn cm() -> Self {
        Imu {
            pulse: CM_PULSE,
            ..Imu::default()
        }
    }

    /// The reading over a step of `dt` from `before` to `after`, with the gravity the force model
    /// applied at both ends: the gimbal angles at the end, and the whole pulses of the
    /// non-gravitational velocity change (gravity integrated by the trapezoidal rule).
    pub fn measure(
        &mut self,
        before: &State,
        after: &State,
        gravity: (Vec3, Vec3),
        dt: Duration,
    ) -> Reading {
        let h = dt.as_secs_f64();
        let sensed = (after.velocity - before.velocity) - (gravity.0 + gravity.1) * (0.5 * h);
        let mut pipa = [0; 3];
        for (axis, dv) in [sensed.x, sensed.y, sensed.z].into_iter().enumerate() {
            let total = self.fraction[axis] + dv / self.pulse;
            let pulses = (total + 0.5).floor();
            self.fraction[axis] = total - pulses;
            pipa[axis] = pulses as i32;
        }
        Reading {
            cdu: gimbal_angles(after.attitude),
            pipa,
        }
    }

    /// The part of a pulse carried on each axis.
    pub fn fraction(&self) -> [f64; 3] {
        self.fraction
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dynamics::{Coast, Derivative, Model, rk4},
        moon::{Gravity, LANDING_SITE_RADIUS, MU},
        rng::Rng,
        time::STEP,
    };

    fn about(axis: Vec3, angle: f64) -> Quat {
        let s = (angle / 2.0).sin();
        Quat::new((angle / 2.0).cos(), axis.x * s, axis.y * s, axis.z * s)
    }

    /// The attitude reached from the stable member by inner about Y, middle about Z, outer about X.
    fn attitude(inner: f64, middle: f64, outer: f64) -> Quat {
        about(Vec3::new(0.0, 1.0, 0.0), inner)
            * about(Vec3::new(0.0, 0.0, 1.0), middle)
            * about(Vec3::new(1.0, 0.0, 0.0), outer)
    }

    /// The difference of two angles, wrapped into (−π, π].
    fn gap(a: f64, b: f64) -> f64 {
        let d = (a - b).rem_euclid(2.0 * PI);
        if d > PI { d - 2.0 * PI } else { d }
    }

    #[test]
    fn aligned_reads_zero() {
        // US1 scenario 1.
        let c = gimbal_angles(Quat::IDENTITY);
        assert_eq!((c.outer, c.inner, c.middle), (0.0, 0.0, 0.0));
    }

    #[test]
    fn known_angles_read_back() {
        // US1 scenario 2.
        let c = gimbal_angles(attitude(
            30_f64.to_radians(),
            20_f64.to_radians(),
            -45_f64.to_radians(),
        ));
        for (got, want) in [(c.inner, 30.0), (c.middle, 20.0), (c.outer, -45.0)] {
            assert!(
                (got.to_degrees() - want).abs() <= CDU_COUNT.to_degrees(),
                "{c:?}"
            );
        }
    }

    #[test]
    fn a_thousand_attitudes_round_trip() {
        // SC-001: within one count, away from gimbal lock.
        let mut rng = Rng::seeded(108);
        for _ in 0..1_000 {
            let inner = (rng.next_f64() * 2.0 - 1.0) * PI;
            let middle = (rng.next_f64() * 2.0 - 1.0) * 80_f64.to_radians();
            let outer = (rng.next_f64() * 2.0 - 1.0) * PI;
            let c = gimbal_angles(attitude(inner, middle, outer));
            for (got, want) in [(c.inner, inner), (c.middle, middle), (c.outer, outer)] {
                assert!(
                    gap(got, want).abs() <= CDU_COUNT * 0.5 + 1e-12,
                    "{got} vs {want}"
                );
                let counts = got / CDU_COUNT;
                assert!(
                    (counts - counts.round()).abs() < 1e-9,
                    "{got} is a whole count"
                );
                assert!(got > -PI && got <= PI);
            }
        }
    }

    #[test]
    fn angles_wrap_at_half_a_turn() {
        assert_eq!(quantize(PI), PI);
        assert_eq!(quantize(-PI), PI);
        assert_eq!(quantize(-PI + CDU_COUNT), -PI + CDU_COUNT);
        assert_eq!(quantize(3.0 * PI / 2.0), -PI / 2.0);
        assert_eq!(quantize(CDU_COUNT * 0.49), 0.0);
        assert_eq!(quantize(CDU_COUNT * 0.51), CDU_COUNT);
    }

    #[test]
    fn angle_bits_are_pinned() {
        // US1 scenario 4.
        let c = gimbal_angles(Quat::new(0.9, 0.1, -0.3, 0.2).normalized());
        let bits = [c.outer, c.inner, c.middle].map(f64::to_bits);
        assert_eq!(
            bits,
            [
                0x3fd5_b57a_3729_6373,
                0xbfe6_5d8d_77ec_eb61,
                0x3fd4_914f_2d75_cae7,
            ],
            "{bits:x?}"
        );
    }

    // User story 2: pulses.

    /// A constant body-fixed acceleration of `a` m/s² along X, with or without gravity.
    struct Push(f64);

    impl Model for Push {
        fn derivative(&self, _met: Duration, state: &State) -> Derivative {
            Derivative {
                acceleration: state.attitude.rotate(Vec3::new(self.0, 0.0, 0.0)),
                ..Derivative::default()
            }
        }
    }

    /// Flies `model` for `steps` from `start`, returning the summed pulses and the IMU.
    fn fly<M: Model>(model: &M, start: State, steps: u32) -> ([i64; 3], Imu, State) {
        let mut imu = Imu::default();
        let mut state = start;
        let mut sum = [0_i64; 3];
        let mut met = Duration::ZERO;
        for _ in 0..steps {
            let next = rk4(model, met, &state, STEP);
            let g = (model.gravity(&state), model.gravity(&next));
            let r = imu.measure(&state, &next, g, STEP);
            for (s, p) in sum.iter_mut().zip(r.pipa) {
                *s += i64::from(p);
            }
            state = next;
            met += STEP;
        }
        (sum, imu, state)
    }

    fn orbit() -> State {
        let r = LANDING_SITE_RADIUS + 15_000.0;
        State {
            position: Vec3::new(r, 0.0, 0.0),
            velocity: Vec3::new(0.0, 0.0, (MU / r).sqrt()),
            ..State::default()
        }
    }

    #[test]
    fn free_fall_gives_no_pulses() {
        // US2 scenario 1: one minute of orbit.
        let (sum, _, _) = fly(&Gravity::new(Coast), orbit(), 3_000);
        assert_eq!(sum, [0, 0, 0]);
    }

    #[test]
    fn thrust_is_counted_with_or_without_gravity() {
        // US2 scenario 2, SC-002: 2 m/s² along X for 10 s and 60 s gives 2,000 and 12,000 pulses.
        for (steps, expected) in [(500, 2_000), (3_000, 12_000)] {
            let (sum, _, _) = fly(&Push(2.0), State::default(), steps);
            assert!((sum[0] - expected).abs() <= 1, "{sum:?}");
            assert_eq!((sum[1], sum[2]), (0, 0));
            let (sum, _, _) = fly(&Gravity::new(Push(2.0)), orbit(), steps);
            assert!((sum[0] - expected).abs() <= 1, "{sum:?}");
            assert!(sum[1].abs() <= 1 && sum[2].abs() <= 1, "{sum:?}");
        }
    }

    #[test]
    fn fractions_are_carried() {
        // US2 scenario 3: 0.1 m/s² gives 0.2 pulse per step, a pulse every five steps.
        let mut imu = Imu::default();
        let before = State::default();
        let after = State {
            velocity: Vec3::new(0.002, 0.0, 0.0),
            ..State::default()
        };
        let pulses: Vec<i32> = (0..10)
            .map(|_| {
                imu.measure(&before, &after, (Vec3::ZERO, Vec3::ZERO), STEP)
                    .pipa[0]
            })
            .collect();
        assert_eq!(pulses.iter().sum::<i32>(), 2, "{pulses:?}");
        assert!(pulses.iter().all(|p| *p == 0 || *p == 1));
        assert!(imu.fraction()[0].abs() < 0.5);
    }

    #[test]
    fn deceleration_gives_negative_pulses() {
        // US2 scenario 4.
        let (sum, imu, _) = fly(&Push(-1.5), State::default(), 500);
        assert!((sum[0] + 1_500).abs() <= 1, "{sum:?}");
        assert!(imu.fraction().iter().all(|f| (-0.5..0.5).contains(f)));
    }

    #[test]
    fn the_reading_carries_the_final_attitude() {
        let mut imu = Imu::default();
        let after = State {
            attitude: attitude(0.2, 0.1, -0.3),
            ..State::default()
        };
        let r = imu.measure(&State::default(), &after, (Vec3::ZERO, Vec3::ZERO), STEP);
        assert_eq!(r.cdu, gimbal_angles(after.attitude));
        assert_eq!(r.pipa, [0; 3]);
    }

    #[test]
    fn the_gimbal_angles_give_back_their_attitude() {
        let cdu = Cdu {
            outer: 0.7,
            inner: -2.1,
            middle: 0.3,
        };
        let back = exact_gimbal_angles(attitude_at(cdu));
        for (a, b) in [
            (back.outer, cdu.outer),
            (back.inner, cdu.inner),
            (back.middle, cdu.middle),
        ] {
            assert!((a - b).abs() < 1e-12, "{back:?}");
        }
    }

    #[test]
    fn the_coarse_alignment_moves_the_gimbals_by_the_turns() {
        // APS-124: the vehicle still, the stable member driven.
        let get = 103.0 * 3600.0;
        let attitude = crate::optics::turn(Vec3::new(0.1, 0.2, -0.3));
        let mut platform = Platform {
            basic: crate::sky::to_site(get).conjugate(),
            drift: Vec3::ZERO,
        };
        let before = exact_gimbal_angles((platform.at(get).conjugate() * attitude).normalized());
        platform.coarse([0.5, -0.4, 0.2], attitude, get);
        let after = exact_gimbal_angles((platform.at(get).conjugate() * attitude).normalized());
        assert!((after.outer - before.outer - 0.5).abs() < 1e-12);
        assert!((after.inner - before.inner + 0.4).abs() < 1e-12);
        assert!((after.middle - before.middle - 0.2).abs() < 1e-12);
    }
}
