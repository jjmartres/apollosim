//! The rendezvous radar (APS-103): an antenna on two axes, shaft and trunnion, that slews where
//! the computer drives it, locks on the command module's transponder once it is in the beam, then
//! follows it and measures its range and range rate [SRC-01 `P20-P25.agc`, `LEM_GEOMETRY.agc`;
//! SRC-10 §2.1].
//!
//! The angles are the antenna's in the navigation base (taken as the body axes): with both zero
//! the beam points along +Z; the line of sight is (sin S cos T, −sin T, cos S cos T)
//! [SRC-01 `LEM_GEOMETRY.agc` RRNB].
//!
//! Placeholders: the lock-on cone ([`BEAM`]) stands for the main lobe and the search the radar
//! made by itself; the side lobes and the radar's noise are left out.

use std::time::Duration;

use apollosim_agc::{io, trig::atan2};

use crate::{math::Vec3, moon::LANDING_SITE_RADIUS, state::State};

/// The half-angle of the cone in which the radar finds the transponder and locks on, rad
/// (placeholder: about half the main lobe of the 2-ft dish).
pub const BEAM: f64 = 2.0 * std::f64::consts::PI / 180.0;

/// The greatest range at which the radar locks on, m: 400 n.mi., the range P20 checks before
/// designating [SRC-01 `P20-P25.agc` alarm 526].
pub const MAX_RANGE: f64 = 400.0 * 1852.0;

/// Above this range the radar is on its high range scale (channel 33 bit 3), m. Its low scale
/// counts 9.38 ft per bit in 15 bits, about 50.6 n.mi. [SRC-01 `P20-P25.agc` RANGCONV].
pub const HIGH_SCALE_ABOVE: f64 = 46.0 * 1852.0;

/// The line of sight in body axes for shaft `s` and trunnion `t`, rad.
pub fn line_of_sight(shaft: f64, trunnion: f64) -> Vec3 {
    use apollosim_agc::trig::{cos, sin};
    Vec3::new(
        sin(shaft) * cos(trunnion),
        -sin(trunnion),
        cos(shaft) * cos(trunnion),
    )
}

/// The shaft and trunnion angles (mode 1, |T| ≤ 90°) that point the beam along the body-axis
/// direction `los`, rad.
pub fn angles(los: Vec3) -> (f64, f64) {
    let shaft = atan2(los.x, los.z);
    let trunnion = atan2(-los.y, (los.x * los.x + los.z * los.z).sqrt());
    (shaft, trunnion)
}

/// Whether the Moon hides `b` from `a` (the segment between them dips below the Moon's radius).
pub fn occulted(a: Vec3, b: Vec3) -> bool {
    let d = b - a;
    let length2 = d.dot(d);
    if length2 == 0.0 {
        return false;
    }
    let t = (-a.dot(d) / length2).clamp(0.0, 1.0);
    let closest = a + d * t;
    closest.norm() < LANDING_SITE_RADIUS
}

/// The angle between two directions, rad.
fn angle_between(a: Vec3, b: Vec3) -> f64 {
    atan2(a.cross(b).norm(), a.dot(b))
}

/// The rendezvous radar: its antenna and whether it is locked on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RendezvousRadar {
    shaft: f64,
    trunnion: f64,
    locked: bool,
}

impl RendezvousRadar {
    /// The antenna's shaft angle, rad.
    pub fn shaft(&self) -> f64 {
        self.shaft
    }

    /// The antenna's trunnion angle, rad.
    pub fn trunnion(&self) -> f64 {
        self.trunnion
    }

    /// Whether the radar is locked on the transponder.
    pub fn locked(&self) -> bool {
        self.locked
    }

    /// Moves the antenna by `dt` with the computer's `drive`, the LM in `lm` and the transponder
    /// at `target`: locks on when tracking is enabled and the transponder is in the beam, within
    /// range and in view; then follows it; otherwise slews at the commanded rates.
    pub fn advance(&mut self, dt: Duration, drive: &io::RadarDrive, lm: &State, target: Vec3) {
        let world = target - lm.position;
        let body = lm.attitude.conjugate().rotate(world);
        let range = world.norm();
        let visible = range > 0.0 && range < MAX_RANGE && !occulted(lm.position, target);
        let in_beam = angle_between(line_of_sight(self.shaft, self.trunnion), body) < BEAM;
        if !drive.track || !visible {
            self.locked = false;
        } else if in_beam {
            self.locked = true;
        }
        if self.locked {
            (self.shaft, self.trunnion) = angles(body);
        } else if drive.error_counters {
            let dt = dt.as_secs_f64();
            self.shaft = wrap(self.shaft + drive.shaft_rate * dt);
            self.trunnion = wrap(self.trunnion + drive.trunnion_rate * dt);
        }
    }

    /// What the computer reads: the antenna angles always, range and range rate when locked on
    /// the transponder whose state is `target` (position, velocity).
    pub fn measure(&self, lm: &State, target: (Vec3, Vec3)) -> io::RendezvousRadar {
        let mut reading = io::RendezvousRadar {
            shaft: self.shaft,
            trunnion: self.trunnion,
            auto: true,
            ..io::RendezvousRadar::default()
        };
        if self.locked {
            let r = target.0 - lm.position;
            let v = target.1 - lm.velocity;
            let range = r.norm();
            reading.range = range;
            reading.range_rate = r.dot(v) / range;
            reading.data_good = true;
            reading.high_scale = range > HIGH_SCALE_ABOVE;
        }
        reading
    }
}

/// An angle brought within (−π, π].
fn wrap(angle: f64) -> f64 {
    use std::f64::consts::PI;
    let mut a = angle;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a <= -PI {
        a += 2.0 * PI;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Quat;

    const ALTITUDE: f64 = 100_000.0;

    fn lm() -> State {
        State {
            position: Vec3::new(LANDING_SITE_RADIUS + ALTITUDE, 0.0, 0.0),
            velocity: Vec3::new(0.0, 0.0, 1_600.0),
            attitude: Quat::IDENTITY,
            ..State::default()
        }
    }

    fn track() -> io::RadarDrive {
        io::RadarDrive {
            track: true,
            ..io::RadarDrive::default()
        }
    }

    fn step() -> Duration {
        Duration::from_millis(20)
    }

    #[test]
    fn angles_and_line_of_sight_agree() {
        assert!((line_of_sight(0.0, 0.0) - Vec3::new(0.0, 0.0, 1.0)).norm() < 1e-15);
        // Positive shaft toward +X, positive trunnion toward −Y.
        assert!(line_of_sight(0.3, 0.0).x > 0.0);
        assert!(line_of_sight(0.0, 0.3).y < 0.0);
        for (s, t) in [(0.4, -0.2), (-1.0, 0.7), (1.2, 0.1)] {
            let (s2, t2) = angles(line_of_sight(s, t));
            assert!((s - s2).abs() < 1e-12 && (t - t2).abs() < 1e-12);
        }
    }

    #[test]
    fn the_moon_hides_what_is_behind_it() {
        let a = Vec3::new(LANDING_SITE_RADIUS + 20_000.0, 0.0, 0.0);
        let behind = Vec3::new(-LANDING_SITE_RADIUS - 20_000.0, 0.0, 0.0);
        let ahead = Vec3::new(LANDING_SITE_RADIUS + 30_000.0, 0.0, 50_000.0);
        assert!(occulted(a, behind));
        assert!(!occulted(a, ahead));
        assert!(!occulted(a, a));
    }

    #[test]
    fn it_locks_on_in_the_beam_and_measures() {
        let lm = lm();
        // Ahead (+Z) and slightly above: within the beam of the antenna at rest.
        let target = lm.position + Vec3::new(500.0, 0.0, 30_000.0);
        let target_velocity = lm.velocity + Vec3::new(0.0, 0.0, -10.0);
        let mut rr = RendezvousRadar::default();
        rr.advance(step(), &io::RadarDrive::default(), &lm, target);
        assert!(!rr.locked(), "no lock-on without tracking enabled");
        assert!(!rr.measure(&lm, (target, target_velocity)).data_good);
        rr.advance(step(), &track(), &lm, target);
        assert!(rr.locked());
        let reading = rr.measure(&lm, (target, target_velocity));
        assert!(reading.data_good && reading.auto && !reading.high_scale);
        assert!((reading.range - (target - lm.position).norm()).abs() < 1e-6);
        assert!(reading.range_rate < -9.9 && reading.range_rate > -10.0);
        // Locked, the antenna follows the line of sight.
        assert!((rr.shaft() - atan2(500.0, 30_000.0)).abs() < 1e-12);
        assert_eq!(rr.trunnion(), 0.0);
        // Far away: high scale.
        let far = lm.position + Vec3::new(0.0, 0.0, 200_000.0);
        rr.advance(step(), &track(), &lm, far);
        assert!(rr.measure(&lm, (far, target_velocity)).high_scale);
    }

    #[test]
    fn out_of_the_beam_beyond_range_or_hidden_there_is_no_lock() {
        let lm = lm();
        let aside = lm.position + Vec3::new(30_000.0, 0.0, 30_000.0);
        let mut rr = RendezvousRadar::default();
        rr.advance(step(), &track(), &lm, aside);
        assert!(!rr.locked());
        let far = lm.position + Vec3::new(0.0, 0.0, MAX_RANGE + 1.0);
        rr.advance(step(), &track(), &lm, far);
        assert!(!rr.locked());
        let behind = Vec3::new(-LANDING_SITE_RADIUS - 20_000.0, 0.0, 1.0);
        rr.advance(step(), &track(), &lm, behind);
        assert!(!rr.locked());
        // Locked, then tracking disabled: lock lost.
        let ahead = lm.position + Vec3::new(0.0, 0.0, 30_000.0);
        rr.advance(step(), &track(), &lm, ahead);
        assert!(rr.locked());
        rr.advance(step(), &io::RadarDrive::default(), &lm, ahead);
        assert!(!rr.locked());
    }

    #[test]
    fn the_drive_slews_the_antenna() {
        let lm = lm();
        let aside = lm.position + Vec3::new(30_000.0, 0.0, 30_000.0);
        let mut rr = RendezvousRadar::default();
        let drive = io::RadarDrive {
            error_counters: true,
            shaft_rate: 0.1,
            trunnion_rate: -0.05,
            track: false,
        };
        for _ in 0..50 {
            rr.advance(step(), &drive, &lm, aside);
        }
        assert!((rr.shaft() - 0.1).abs() < 1e-12);
        assert!((rr.trunnion() + 0.05).abs() < 1e-12);
        // Without the error counters enabled the antenna does not move.
        let still = io::RadarDrive {
            error_counters: false,
            ..drive
        };
        rr.advance(step(), &still, &lm, aside);
        assert!((rr.shaft() - 0.1).abs() < 1e-12);
        // Slewed onto the target with tracking: locks on (45° to the side).
        let onto = io::RadarDrive {
            error_counters: true,
            shaft_rate: 1.0,
            trunnion_rate: 0.0,
            track: true,
        };
        rr = RendezvousRadar::default();
        rr.trunnion = 0.0;
        for _ in 0..40 {
            rr.advance(step(), &onto, &lm, aside);
        }
        assert!(rr.locked());
        assert!((rr.shaft() - std::f64::consts::FRAC_PI_4).abs() < 1e-12);
        assert_eq!(wrap(4.0), 4.0 - 2.0 * std::f64::consts::PI);
        assert_eq!(wrap(-4.0), -4.0 + 2.0 * std::f64::consts::PI);
    }
}
