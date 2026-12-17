//! The entry's own state (APS-105): Apollo 11's figures, the start state, and what the world
//! keeps of the entry as it goes — entry interface, sensed load, blackout, entry monitor system,
//! parachutes and splashdown.

use std::time::Duration;

use crate::{
    csm,
    earth::{self, NM},
    math::Vec3,
    state::State,
};

const FT: f64 = 0.3048;
/// Standard gravity, m/s².
pub const G0: f64 = 9.806_65;

const fn get(h: u64, m: u64, s: u64, ms: u64) -> Duration {
    Duration::from_millis(((h * 60 + m) * 60 + s) * 1000 + ms)
}

/// The phase's start, 194:40:00 GET: the CSM coasting home after the second transearth
/// midcourse correction, nine minutes before CM/SM separation.
pub const START: Duration = get(194, 40, 0, 0);
/// Apollo 11's CM/SM separation, 194:49:12.7 GET [SRC-08 table 3-I].
pub const SEPARATION: Duration = get(194, 49, 12, 700);
/// Apollo 11's entry interface, 195:03:05.7 GET [SRC-08 table 7-VII].
pub const ENTRY_INTERFACE: Duration = get(195, 3, 5, 700);
/// Apollo 11's drogue deployment, 195:12:06.9 GET [SRC-08 table 7-VII].
pub const DROGUES: Duration = get(195, 12, 6, 900);
/// Apollo 11's landing, 195:18:35 GET [SRC-08 table 3-I].
pub const LANDING: Duration = get(195, 18, 35, 0);
/// The end of the phase if nothing has landed: an hour after the start.
pub const END: Duration = get(195, 40, 0, 0);

/// The entry interface's altitude above the ellipsoid, m (400,000 ft).
pub const INTERFACE_ALTITUDE: f64 = 400_000.0 * FT;
/// Table 7-VII's entry interface: geodetic latitude and longitude (degrees), space-fixed speed
/// (ft/s), flight path (degrees) and heading (degrees east of north) [SRC-08].
pub const INTERFACE: (f64, f64, f64, f64, f64) = (-3.19, 171.96, 36_194.4, -6.48, 50.18);
/// The splash target, geodetic latitude and longitude (degrees) [SRC-08 table 7-VII].
pub const TARGET: (f64, f64) = (13.32, -169.15);
/// Apollo 11's landing point, geodetic (degrees) [SRC-08 §7.5].
pub const APOLLO_11_LANDING: (f64, f64) = (13.30, -169.15);
/// Apollo 11's peak load, g [SRC-08 §7.5].
pub const APOLLO_11_PEAK_G: f64 = 6.56;
/// The EMS's range to go at 0.05 g, n.mi. (the PAD updated at 194:16:57) [SRC-43].
pub const EMS_RANGE: f64 = 1_403.3;
/// The EMS's speed at 0.05 g, ft/s (the Entry PAD) [SRC-43].
pub const EMS_SPEED: f64 = 36_275.0;
/// The load at which the EMS starts, g.
pub const EMS_START: f64 = 0.05;
/// The plasma's top: Apollo 8 lost its signal at 329,000 ft [research R7].
pub const BLACKOUT_ALTITUDE: f64 = 329_000.0 * FT;
/// The relative speed below which the plasma clears, m/s: a game rule fitted so that the
/// guided entry leaves the blackout at the PAD's entry interface plus 3:51 [SRC-43; research
/// R7].
pub const BLACKOUT_SPEED: f64 = 19_050.0 * FT;

/// The CSM's state at [`START`]: table 7-VII's entry interface coasted back on the Earth alone,
/// heat shield forward, trimmed for lift up on the coming wind.
pub fn start_state() -> State {
    let (lat, lon, speed, gamma, heading) = INTERFACE;
    let t = ENTRY_INTERFACE.as_secs_f64();
    let c = earth::geocentric(lat);
    let altitude = earth::ellipsoid_radius(c) + INTERFACE_ALTITUDE - earth::RADIUS;
    let (r, v) = earth::from_flight(c, lon, altitude, speed * FT, gamma, heading, t);
    let span = (ENTRY_INTERFACE - START).as_secs_f64();
    let n = 2000;
    let h = span / f64::from(n);
    let (mut r, mut v) = (r, -v);
    for _ in 0..n {
        (r, v) = kepler_rk4(r, v, h);
    }
    let v = -v;
    let mut s = State {
        position: r,
        velocity: v,
        masses: csm::csm_masses(),
        ..State::default()
    };
    let wind = csm::relative_wind(&s);
    let u = wind * (1.0 / wind.norm());
    s.attitude = csm::trimmed(u, csm::lift_up(r, u), crate::entry::aero::TRIM_ALPHA);
    s
}

/// EMSALT: the altitude of 0.05 g above the Fischer ellipsoid, m (pad load, SRC-02
/// `P61-P67.agc`). Comanche gives only its scaling; 297,431 ft is the CMC data's nominal, kept
/// as an assumption (unverified for Apollo 11).
pub const EMS_ALTITUDE: f64 = 297_431.0 * FT;

/// Comanche055's Earth rate, WEARTH: 7.29211494e-5 rad/s [SRC-02 `PLANETARY_INERTIAL_ORIENTATION.agc`].
pub const WEARTH: f64 = 7.292_114_94e-5;

/// AZO for Comanche055 (revolutions): its Earth angle is AZO + WEARTH·(GET + TEPHEM)
/// [SRC-02 `PLANETARY_INERTIAL_ORIENTATION.agc` NEWANGLE], fitted to the simulation's sidereal
/// time at the entry interface; `tephem` in seconds.
pub fn azo(tephem: f64) -> f64 {
    let t = ENTRY_INTERFACE.as_secs_f64();
    ((earth::gmst(t) - WEARTH * (t + tephem)) / std::f64::consts::TAU).rem_euclid(1.0)
}

/// The Entry PAD's gimbal angles at 0.05 g, outer (roll), inner (pitch) and middle (yaw),
/// degrees [SRC-43 GET 191:43:57: "roll 000, 152, 001"].
pub const PAD_GIMBALS: [f64; 3] = [0.0, 152.0, 1.0];

/// The CM's attitude at entry interface, trimmed for lift up on table 7-VII's state.
pub fn interface_attitude() -> crate::math::Quat {
    let (lat, lon, speed, gamma, heading) = INTERFACE;
    let c = earth::geocentric(lat);
    let altitude = earth::ellipsoid_radius(c) + INTERFACE_ALTITUDE - earth::RADIUS;
    let t = ENTRY_INTERFACE.as_secs_f64();
    let (r, v) = earth::from_flight(c, lon, altitude, speed * FT, gamma, heading, t);
    let s = State {
        position: r,
        velocity: v,
        ..State::default()
    };
    let wind = csm::relative_wind(&s);
    let u = wind * (1.0 / wind.norm());
    csm::trimmed(u, csm::lift_up(r, u), crate::entry::aero::TRIM_ALPHA)
}

/// The body's turn from the stable member for gimbal angles `outer`, `inner`, `middle` (rad):
/// the inverse of [`crate::imu::gimbal_angles`].
pub fn from_gimbals(outer: f64, inner: f64, middle: f64) -> crate::math::Quat {
    use crate::optics::turn;
    turn(Vec3::new(0.0, inner, 0.0))
        * turn(Vec3::new(0.0, 0.0, middle))
        * turn(Vec3::new(outer, 0.0, 0.0))
}

/// The stable member for the entry (research R10): turned so that the CM, trimmed for lift up
/// at entry interface, reads the Entry PAD's gimbal angles.
pub fn entry_platform() -> crate::math::Quat {
    let [o, i, m] = PAD_GIMBALS.map(f64::to_radians);
    (interface_attitude() * from_gimbals(o, i, m).conjugate()).normalized()
}

/// One RK4 step of `h` seconds on the Earth alone, J2 included.
fn kepler_rk4(r: Vec3, v: Vec3, h: f64) -> (Vec3, Vec3) {
    let a = |r: Vec3| earth::gravity(r) + earth::j2(r);
    let (k1r, k1v) = (v, a(r));
    let (k2r, k2v) = (v + k1v * (h / 2.0), a(r + k1r * (h / 2.0)));
    let (k3r, k3v) = (v + k2v * (h / 2.0), a(r + k2r * (h / 2.0)));
    let (k4r, k4v) = (v + k3v * h, a(r + k3r * h));
    (
        r + (k1r + k2r * 2.0 + k3r * 2.0 + k4r) * (h / 6.0),
        v + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (h / 6.0),
    )
}

/// The geodetic latitude and the longitude (degrees) under `position` at `get` (s).
pub fn ground(position: Vec3, get: f64) -> (f64, f64) {
    let (lat, lon) = earth::geographic(position, get);
    (earth::geodetic(lat), lon)
}

/// The great-circle distance between two geodetic points, n.mi.
pub fn miss(a: (f64, f64), b: (f64, f64)) -> f64 {
    earth::distance((earth::geocentric(a.0), a.1), (earth::geocentric(b.0), b.1)) / NM
}

/// The entry monitor system's g-meter, range to go and speed (research R12).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ems {
    /// When the load first reached 0.05 g.
    pub started: Option<Duration>,
    /// Its speed, m/s: [`EMS_SPEED`] at 0.05 g less the integrated load.
    pub speed: f64,
    /// Its range to go, n.mi.
    pub range: f64,
}

/// The splashdown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Splash {
    /// When.
    pub at: Duration,
    /// Where, geodetic latitude and longitude, degrees.
    pub place: (f64, f64),
}

/// What the world keeps of the entry.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reentry {
    /// When the CM/SM separated.
    pub separated: Option<Duration>,
    /// When the spacecraft crossed the entry interface going down.
    pub interface: Option<Duration>,
    /// The load sensed, g (the non-gravitational acceleration).
    pub g: f64,
    /// The peak load, g.
    pub peak_g: f64,
    /// Whether the plasma cuts the radio.
    pub blackout: bool,
    /// When the blackout began and ended.
    pub blackout_span: (Option<Duration>, Option<Duration>),
    /// The entry monitor system.
    pub ems: Ems,
    /// When the drogues and the mains came out.
    pub drogues: Option<Duration>,
    /// When the mains came out.
    pub mains: Option<Duration>,
    /// The splashdown.
    pub splash: Option<Splash>,
}

impl Reentry {
    /// After a step ending at `now`: `state` the new state, `sensed` the non-gravitational
    /// acceleration (m/s²).
    pub fn update(&mut self, now: Duration, state: &State, sensed: f64, dt: f64) {
        let altitude = earth::altitude(state.position);
        self.g = sensed / G0;
        if self.g > self.peak_g {
            self.peak_g = self.g;
        }
        if self.interface.is_none()
            && altitude < INTERFACE_ALTITUDE
            && state.position.dot(state.velocity) < 0.0
        {
            self.interface = Some(now);
        }
        let speed = csm::relative_wind(state).norm();
        let blackout =
            self.interface.is_some() && altitude < BLACKOUT_ALTITUDE && speed > BLACKOUT_SPEED;
        if blackout && !self.blackout && self.blackout_span.0.is_none() {
            self.blackout_span.0 = Some(now);
        }
        if !blackout && self.blackout && self.blackout_span.1.is_none() {
            self.blackout_span.1 = Some(now);
        }
        self.blackout = blackout;
        if self.ems.started.is_none() && self.g >= EMS_START {
            self.ems = Ems {
                started: Some(now),
                speed: EMS_SPEED * FT,
                range: EMS_RANGE,
            };
        } else if self.ems.started.is_some() && self.splash.is_none() {
            self.ems.speed = (self.ems.speed - sensed * dt).max(0.0);
            self.ems.range -= self.ems.speed * dt / NM;
        }
        if self.splash.is_none() && self.separated.is_some() && altitude <= 0.0 {
            self.splash = Some(Splash {
                at: now,
                place: ground(state.position, now.as_secs_f64()),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_state_coasts_to_table_7_vii() {
        let s = start_state();
        let (mut r, mut v) = (s.position, s.velocity);
        let span = (ENTRY_INTERFACE - START).as_secs_f64();
        for _ in 0..2000 {
            (r, v) = kepler_rk4(r, v, span / 2000.0);
        }
        assert!((earth::altitude(r) - INTERFACE_ALTITUDE).abs() < 1.0);
        let (lat, lon) = ground(r, ENTRY_INTERFACE.as_secs_f64());
        assert!((lat - INTERFACE.0).abs() < 1e-6 && (lon - INTERFACE.1).abs() < 1e-6);
        assert!((v.norm() / FT - INTERFACE.2).abs() < 1e-3);
        // Nine minutes before separation the CSM is still thousands of miles out.
        assert!(earth::altitude(s.position) / NM > 3_000.0);
        assert_eq!(s.masses.total(), csm::CSM_MASS);
    }

    #[test]
    fn apollo_11_landed_about_a_mile_from_the_target() {
        // 0.02° of latitude: 1.2 n.mi. (the report gives 1.69 from the onboard solution).
        let m = miss(APOLLO_11_LANDING, TARGET);
        assert!((m - 1.2).abs() < 0.05, "{m}");
        assert_eq!(miss(TARGET, TARGET), 0.0);
    }

    #[test]
    fn the_entry_record_follows_the_descent() {
        let mut e = Reentry {
            separated: Some(SEPARATION),
            ..Reentry::default()
        };
        let mut s = start_state();
        let up = Vec3::new(1.0, 0.0, 0.0);
        // Above the interface: nothing.
        e.update(START, &s, 0.0, 0.1);
        assert_eq!(e.interface, None);
        // Going down through it, loaded at 0.1 g then 7 g.
        s.position = up * (earth::ellipsoid_radius(0.0) + 100_000.0);
        s.velocity = -up * 100.0 + Vec3::new(0.0, 0.0, 11_000.0);
        e.update(ENTRY_INTERFACE, &s, 0.1 * G0, 0.1);
        assert_eq!(e.interface, Some(ENTRY_INTERFACE));
        assert!(e.ems.started.is_some() && e.ems.range == EMS_RANGE);
        assert!(e.blackout && e.blackout_span.0 == Some(ENTRY_INTERFACE));
        e.update(ENTRY_INTERFACE + Duration::from_secs(1), &s, 7.0 * G0, 1.0);
        assert!((e.peak_g - 7.0).abs() < 1e-12);
        assert!(e.ems.range < EMS_RANGE && e.ems.speed < EMS_SPEED * FT);
        // Slow: the blackout ends.
        s.velocity = -up * 100.0;
        e.update(DROGUES, &s, 1.0, 0.1);
        assert!(!e.blackout && e.blackout_span.1 == Some(DROGUES));
        // On the water.
        s.position = up * (earth::ellipsoid_radius(earth::geocentric(0.0)) - 1.0);
        e.update(LANDING, &s, 1.0, 0.1);
        assert_eq!(e.splash.map(|p| p.at), Some(LANDING));
    }
    #[test]
    fn azo_matches_the_sidereal_time_through_the_entry() {
        let t = ENTRY_INTERFACE.as_secs_f64();
        let tephem = 1.0e7;
        for dt in [-3600.0, 0.0, 3600.0] {
            let comanche = (azo(tephem) * std::f64::consts::TAU + WEARTH * (t + dt + tephem))
                .rem_euclid(std::f64::consts::TAU);
            let d = (comanche - earth::gmst(t + dt)).abs();
            assert!(d.min(std::f64::consts::TAU - d) < 1e-6, "{d}");
        }
    }

    #[test]
    fn the_entry_platform_reads_the_pad_s_gimbal_angles() {
        for (o, i, m) in [
            (0.3, 2.1, 0.4),
            (-1.0, -0.5, 0.2),
            (0.0, 152f64.to_radians(), 0.0175),
        ] {
            let g = crate::imu::gimbal_angles(from_gimbals(o, i, m));
            let wrap = |a: f64| {
                (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
            };
            assert!(wrap(g.outer - o).abs() < 1e-3, "{g:?}");
            assert!(wrap(g.inner - i).abs() < 1e-3, "{g:?}");
            assert!(wrap(g.middle - m).abs() < 1e-3, "{g:?}");
        }
        let p = entry_platform();
        let g = crate::imu::gimbal_angles((p.conjugate() * interface_attitude()).normalized());
        let deg = |a: f64| a.to_degrees().rem_euclid(360.0);
        assert!(deg(g.outer).min(360.0 - deg(g.outer)) < 0.01, "{g:?}");
        assert!((deg(g.inner) - 152.0).abs() < 0.01, "{g:?}");
        assert!((deg(g.middle) - 1.0).abs() < 0.01, "{g:?}");
    }
}
