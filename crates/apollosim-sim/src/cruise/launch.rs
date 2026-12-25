//! Phase 01 of Apollo 11 (APS-121): the launch and Earth orbit, from lift-off on pad 39A to the
//! start of phase 02 at 2:34:00 [SRC-50, SRC-51].

use std::time::Duration;

use crate::{
    earth,
    math::Vec3,
    saturn::{self, Target},
};

use super::world;

/// The phase's start: GET 000:00:00, range zero, 13:32:00 UTC on 16 July 1969 [SRC-08 table 3-I].
pub const START: Duration = Duration::ZERO;
/// Apollo 11's insertion, 0:11:49.3 GET [SRC-51 table 4-5].
pub const APOLLO_11_INSERTION: Duration = Duration::from_millis(11 * 60_000 + 49_300);

/// The gravity of the launch phase: the cruise's (the Earth, the Moon and the Sun) with J2.
pub fn gravity(get: f64, position: Vec3) -> Vec3 {
    world::gravity(get, position) + earth::j2(position)
}

/// Phase 02's start state coasted back to Apollo 11's insertion with J2: position and velocity.
pub fn phase_02_at_insertion() -> (Vec3, Vec3) {
    let s = world::start_state();
    let (mut r, mut v) = (s.position, -s.velocity);
    let span = (START_OF_PHASE_02 - APOLLO_11_INSERTION).as_secs_f64();
    let n = 9000;
    let h = span / f64::from(n);
    // Backward in time: the velocity reversed (gravity alone does not care), coasted forward.
    let a = |t: f64, p: Vec3| gravity(START_OF_PHASE_02.as_secs_f64() - t, p);
    let mut t = 0.0;
    for _ in 0..n {
        let (k1r, k1v) = (v, a(t, r));
        let (k2r, k2v) = (v + k1v * (h / 2.0), a(t + h / 2.0, r + k1r * (h / 2.0)));
        let (k3r, k3v) = (v + k2v * (h / 2.0), a(t + h / 2.0, r + k2r * (h / 2.0)));
        let (k4r, k4v) = (v + k3v * h, a(t + h, r + k3r * h));
        r = r + (k1r + k2r * 2.0 + k3r * 2.0 + k4r) * (h / 6.0);
        v = v + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (h / 6.0);
        t += h;
    }
    (r, -v)
}

/// Apollo 11's torquing angles at 0:48:15, N93 X, Y and Z, degrees [SRC-50 000:53:35].
pub const APOLLO_11_N93: [f64; 3] = [0.016, 0.033, 0.152];

/// Phase 02's start, 2:34:00 GET.
pub const START_OF_PHASE_02: Duration = world::START;

/// The insertion target: Apollo 11's insertion in the plane of phase 02's start state coasted
/// back (research R2).
pub fn target() -> Target {
    let (r, v) = phase_02_at_insertion();
    Target::apollo_11(r.cross(v))
}

/// The Saturn V on the pad, aiming at [`target`].
pub fn saturn() -> saturn::Saturn {
    saturn::Saturn::new(target())
}

/// How many spans of equal length the venting divides the parking orbit into.
pub const VENT_SPANS: usize = 4;

/// The S-IVB's venting in the parking orbit (research R4): a constant inertial acceleration in
/// each of [`VENT_SPANS`] equal spans from the cutoff to phase 02's start.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Venting {
    /// When it starts, GET s.
    pub from: f64,
    /// The accelerations, m/s².
    pub accelerations: [Vec3; VENT_SPANS],
}

impl Venting {
    /// The acceleration at `get` (s).
    pub fn at(&self, get: f64) -> Vec3 {
        let span = (START_OF_PHASE_02.as_secs_f64() - self.from) / VENT_SPANS as f64;
        if get < self.from || span <= 0.0 {
            return Vec3::ZERO;
        }
        let k = (((get - self.from) / span) as usize).min(VENT_SPANS - 1);
        self.accelerations[k]
    }

    /// The largest of its accelerations, m/s².
    pub fn peak(&self) -> f64 {
        self.accelerations
            .iter()
            .map(|a| a.norm())
            .fold(0.0, f64::max)
    }
}

/// The venting that takes `state` at `from` (the S-IVB's cutoff) to phase 02's start state at
/// 2:34:00 (research R4): the smallest accelerations (least squares) that do it, by Newton's
/// method on the coast with J2 as the world flies it. The coast is linear in the accelerations
/// to within their square, so the Jacobian, taken once on a coarse coast (the Earth and J2,
/// 20 s steps), serves both steps.
pub fn venting(state: &crate::state::State, from: Duration) -> Venting {
    const N: usize = 3 * VENT_SPANS;
    let goal = world::start_state();
    let with = |x: &[f64; N]| Venting {
        from: from.as_secs_f64(),
        accelerations: std::array::from_fn(|k| Vec3::new(x[3 * k], x[3 * k + 1], x[3 * k + 2])),
    };
    let miss = |end: (Vec3, Vec3)| {
        let (dr, dv) = (end.0 - goal.position, end.1 - goal.velocity);
        [dr.x, dr.y, dr.z, dv.x, dv.y, dv.z]
    };
    let fine = |x: &[f64; N]| {
        let end = world::parking_coast(state, from, START_OF_PHASE_02, with(x));
        miss((end.position, end.velocity))
    };
    let coarse = |x: &[f64; N]| miss(coarse_coast(state.position, state.velocity, from, with(x)));
    let base = coarse(&[0.0; N]);
    let mut jacobian = [[0.0; N]; 6];
    for k in 0..N {
        let mut probe = [0.0; N];
        probe[k] = 1e-4;
        let moved = coarse(&probe);
        for (row, line) in jacobian.iter_mut().enumerate() {
            line[k] = (moved[row] - base[row]) / 1e-4;
        }
    }
    // The least-norm step: J·Jᵀ·y = −miss, step = Jᵀ·y.
    let jjt: [[f64; 6]; 6] = std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..N).map(|k| jacobian[i][k] * jacobian[j][k]).sum())
    });
    let mut x = [0.0; N];
    for _ in 0..2 {
        let Some(y) = saturn::solve_linear(jjt, fine(&x).map(|m| -m)) else {
            break;
        };
        for (k, xk) in x.iter_mut().enumerate() {
            *xk += (0..6).map(|i| jacobian[i][k] * y[i]).sum::<f64>();
        }
    }
    with(&x)
}

/// A coarse parking-orbit coast from `from` to phase 02's start: the Earth with J2 and the
/// venting, RK4 in 20 s steps; position and velocity.
fn coarse_coast(mut r: Vec3, mut v: Vec3, from: Duration, venting: Venting) -> (Vec3, Vec3) {
    let a = |t: f64, p: Vec3| earth::gravity(p) + earth::j2(p) + venting.at(t);
    let (mut t, end) = (from.as_secs_f64(), START_OF_PHASE_02.as_secs_f64());
    while t < end {
        let h = (end - t).min(20.0);
        let (k1r, k1v) = (v, a(t, r));
        let (k2r, k2v) = (v + k1v * (h / 2.0), a(t + h / 2.0, r + k1r * (h / 2.0)));
        let (k3r, k3v) = (v + k2v * (h / 2.0), a(t + h / 2.0, r + k2r * (h / 2.0)));
        let (k4r, k4v) = (v + k3v * h, a(t + h, r + k3r * h));
        r = r + (k1r + k2r * 2.0 + k3r * 2.0 + k4r) * (h / 6.0);
        v = v + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (h / 6.0);
        t += h;
    }
    (r, v)
}

/// The abort mode at `get` (s) during the boost, as Houston called it [SRC-50]: I-A to One Bravo
/// at 0:00:44, I-B to One-Charlie at 0:01:58, I-C to the tower's jettison, II to the S-IVB's COI
/// capability at 0:05:27, III to Mode IV at 0:09:00, IV to the cutoff.
pub fn abort_mode(get: f64) -> &'static str {
    if get < 44.0 {
        "I-A"
    } else if get < 118.0 {
        "I-B"
    } else if get < saturn::TOWER {
        "I-C"
    } else if get < 327.0 {
        "II"
    } else if get < 540.0 {
        "III"
    } else {
        "IV"
    }
}

/// What the cockpit shows of the boost (data-model `Boost reading`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoostReading {
    /// The stage flying.
    pub stage: saturn::Stage,
    /// The engines lit.
    pub engines: u8,
    /// The altitude above the ellipsoid, m.
    pub altitude: f64,
    /// The inertial velocity, m/s.
    pub velocity: f64,
    /// The altitude rate, m/s.
    pub altitude_rate: f64,
    /// The sensed acceleration, g.
    pub acceleration: f64,
    /// The abort mode, `None` in orbit.
    pub abort_mode: Option<&'static str>,
    /// The next timed event and its GET (s).
    pub next: Option<(saturn::Event, f64)>,
}

/// One g, m/s².
pub const G0: f64 = 9.806_65;

/// The boost as the cockpit shows it, from `world` in the launch phase.
pub fn reading(world: &world::World) -> Option<BoostReading> {
    let saturn = world.saturn.as_ref()?;
    let get = world.get();
    let s = &world.state;
    let (_, _, velocity) = earth::flight(s.position, s.velocity);
    let altitude_rate = s.position.dot(s.velocity) / s.position.norm();
    let burning = saturn.burning(get);
    let acceleration = if burning || get < saturn::RELEASE {
        let mass = s.masses.total();
        let pressure = crate::atmosphere::at(earth::altitude(s.position)).pressure;
        let thrust = saturn::propulsion(get, pressure).0;
        let x = s.attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
        (x * (thrust / mass) + saturn::drag(s.position, s.velocity, mass)).norm() / G0
    } else {
        0.0
    };
    let in_orbit = saturn.cutoff.is_some();
    Some(BoostReading {
        stage: saturn.stage(get),
        engines: if in_orbit { 0 } else { saturn::engines(get) },
        altitude: earth::altitude(s.position),
        velocity,
        altitude_rate,
        acceleration,
        abort_mode: (!in_orbit).then(|| abort_mode(get)),
        next: if in_orbit {
            None
        } else {
            saturn::TIMED
                .iter()
                .copied()
                .find(|&(_, at)| at > get + 1e-9)
        },
    })
}

/// The insertion (data-model `Insertion`): 10 s after the S-IVB's cutoff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insertion {
    /// Its GET.
    pub get: Duration,
    /// The altitude above the ellipsoid, m.
    pub altitude: f64,
    /// The inertial velocity, m/s.
    pub velocity: f64,
    /// The space-fixed flight path angle, degrees.
    pub gamma: f64,
    /// The orbit's inclination to the equator, degrees.
    pub inclination: f64,
    /// The apogee and perigee above the equatorial radius, m.
    pub orbit: (f64, f64),
}

/// Apollo 11's insertion [SRC-51 table 4-5]: 103.2 n.mi., 25,567.9 ft/s, 0.012°, 32.521°, an
/// orbit of 100.4 by 98.9 n.mi.
pub const APOLLO_11: Insertion = Insertion {
    get: APOLLO_11_INSERTION,
    altitude: 103.2 * earth::NM,
    velocity: 25_567.9 * 0.3048,
    gamma: 0.012,
    inclination: 32.521,
    orbit: (100.4 * earth::NM, 98.9 * earth::NM),
};

impl Insertion {
    /// The insertion of `state` at `get`.
    pub fn of(get: Duration, position: Vec3, velocity: Vec3) -> Insertion {
        let (_, gamma, speed) = earth::flight(position, velocity);
        let h = position.cross(velocity);
        Insertion {
            get,
            altitude: earth::altitude(position),
            velocity: speed,
            gamma: gamma.to_degrees(),
            inclination: (h.z / h.norm()).acos().to_degrees(),
            orbit: apsides(position, velocity),
        }
    }

    /// Whether it is within the spec's tolerances of Apollo 11's: 1 n.mi., 15 ft/s, 0.1° of
    /// flight path angle and of inclination.
    pub fn on_target(&self) -> bool {
        (self.altitude - APOLLO_11.altitude).abs() <= earth::NM
            && (self.velocity - APOLLO_11.velocity).abs() <= 15.0 * 0.3048
            && (self.gamma - APOLLO_11.gamma).abs() <= 0.1
            && (self.inclination - APOLLO_11.inclination).abs() <= 0.1
    }
}

/// The apogee and perigee of an Earth orbit above the equatorial radius, m.
pub fn apsides(position: Vec3, velocity: Vec3) -> (f64, f64) {
    let r = position.norm();
    let energy = velocity.dot(velocity) / 2.0 - earth::MU / r;
    let a = -earth::MU / (2.0 * energy);
    let h = position.cross(velocity);
    let e = (1.0 - h.dot(h) / (earth::MU * a)).max(0.0).sqrt();
    (a * (1.0 + e) - earth::RADIUS, a * (1.0 - e) - earth::RADIUS)
}

/// AZO for Comanche055 (revolutions), its Earth angle AZO + WEARTH·(GET + TEPHEM) fitted to the
/// simulation's sidereal time at GET 0; `tephem` in seconds.
pub fn azo(tephem: f64) -> f64 {
    ((earth::gmst(0.0) - super::reentry::WEARTH * tephem) / std::f64::consts::TAU).rem_euclid(1.0)
}

/// What Comanche055 is loaded with on the pad (research R6): pad 39A, its altitude on the
/// ellipsoid, the stable member's X at the flight azimuth, the vehicle's Z at the pad azimuth.
pub fn comanche_pad() -> apollosim_agc::emulator::comanche::LaunchPad {
    apollosim_agc::emulator::comanche::LaunchPad {
        latitude: saturn::PAD.0,
        longitude: saturn::PAD.1,
        altitude: 0.0,
        launch_azimuth: saturn::AZIMUTH,
        azimuth: saturn::PAD_AZIMUTH,
        azo: azo(super::padload::ephemeris().tephem),
    }
}

/// How far the platform may be from the REFSMMAT at the end to count as aligned, degrees
/// (research R7).
pub const ALIGNED: f64 = 0.1;

/// The platform's misalignment at lift-off (rad, about the stable member's axes): the
/// gyrocompassing's error, calibrated so that with the gyros' drift since (the cruise's) the P52
/// at 0:48 measures Apollo 11's N93, +0.016, +0.033, +0.152 [SRC-50] (research R5).
pub fn misalignment() -> Vec3 {
    Vec3::new(-0.034, -0.040, -0.153) * 1f64.to_radians()
}

/// When a call of [`SCRIPT`] is due.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// At this GET, s.
    At(f64),
    /// So long (s) after a Saturn V event.
    After(saturn::Event, f64),
    /// So long (s) after the S-IVB's cutoff.
    Cutoff(f64),
}

use crate::capcom::{LaunchCall as C, Station as S};

/// Phase 01's calls at Apollo 11's times [SRC-50] (research R7). The flight fills in the
/// figures (zeros here) when it makes them; the P52's readback waits for the P52.
pub const SCRIPT: [(Cue, C); 56] = [
    (Cue::At(4.0), C::Clock),
    (Cue::At(13.0), C::RollProgram),
    (Cue::At(15.0), C::Roll),
    (Cue::At(34.0), C::RollComplete),
    (Cue::At(44.0), C::OneBravo),
    (Cue::At(62.0), C::GoodAtOneMinute),
    (Cue::At(118.0), C::ModeOneCharlie),
    (Cue::At(123.0), C::GoForStaging { second: false }),
    (
        Cue::After(saturn::Event::InboardCutoff, 1.8),
        C::InboardCutoff,
    ),
    (
        Cue::After(saturn::Event::S2Ignition, 0.5),
        C::StagingAndIgnition,
    ),
    (Cue::At(175.0), C::ThrustGoAllEngines),
    (Cue::After(saturn::Event::Interstage, 0.7), C::SkirtSep),
    (Cue::After(saturn::Event::Tower, 0.1), C::TowersGone),
    (Cue::At(224.0), C::GuidanceConverged),
    (Cue::At(241.0), C::GoAt(4)),
    (Cue::At(303.0), C::GoAt(5)),
    (Cue::At(327.0), C::SivbToCoi),
    (Cue::At(363.0), C::GoAt(6)),
    (Cue::At(424.0), C::GoAt(7)),
    (
        Cue::After(saturn::Event::S2CentreCutoff, 1.4),
        C::InboardCutoff,
    ),
    (Cue::At(499.0), C::GoAt(8)),
    (
        Cue::After(saturn::Event::MixtureShift, 4.0),
        C::MixtureRatioShift,
    ),
    (Cue::At(532.0), C::GoForStaging { second: true }),
    (Cue::At(541.0), C::ModeFour),
    (
        Cue::After(saturn::Event::SivbIgnition, 2.8),
        C::StagingAndIgnition,
    ),
    (Cue::At(559.0), C::IgnitionConfirmed),
    (Cue::At(601.0), C::GoAt(10)),
    (Cue::At(624.0), C::PredictedCutoff(0)),
    (Cue::At(663.0), C::GoAt(11)),
    (Cue::Cutoff(2.7), C::Shutdown),
    (
        Cue::Cutoff(5.7),
        C::Seco {
            perigee: 0,
            apogee: 0,
        },
    ),
    (
        Cue::Cutoff(11.7),
        C::CopySeco {
            perigee: 0,
            apogee: 0,
        },
    ),
    (Cue::Cutoff(26.7), C::GoForOrbit),
    (Cue::Cutoff(44.7), C::BoosterSafe),
    (Cue::Cutoff(49.7), C::InsertionVelocity(0)),
    (Cue::Cutoff(107.7), C::OrbitalCoast),
    (
        Cue::At(873.0),
        C::NextPass {
            from: S::Vanguard,
            los: 1535,
            to: S::Canary,
            aos: 1630,
        },
    ),
    (
        Cue::At(935.0),
        C::Signal {
            station: S::Vanguard,
            acquired: false,
        },
    ),
    (
        Cue::At(990.0),
        C::Signal {
            station: S::Canary,
            acquired: true,
        },
    ),
    (Cue::At(1098.0), C::Through(S::Canary)),
    (Cue::At(1122.0), C::DeltaAzimuth),
    (
        Cue::At(1361.0),
        C::NextPass {
            from: S::Canary,
            los: 0,
            to: S::Tananarive,
            aos: 3704,
        },
    ),
    (
        Cue::At(1417.0),
        C::Signal {
            station: S::Canary,
            acquired: false,
        },
    ),
    (
        Cue::At(2224.0),
        C::Signal {
            station: S::Tananarive,
            acquired: true,
        },
    ),
    (Cue::At(2330.0), C::Through(S::Tananarive)),
    (
        Cue::At(2349.0),
        C::RadarOrbit {
            apogee: 0,
            perigee: 0,
        },
    ),
    (
        Cue::At(2504.0),
        C::NextPass {
            from: S::Tananarive,
            los: 0,
            to: S::Carnarvon,
            aos: 5215,
        },
    ),
    (
        Cue::At(2593.0),
        C::Signal {
            station: S::Tananarive,
            acquired: false,
        },
    ),
    (
        Cue::At(3135.0),
        C::Signal {
            station: S::Carnarvon,
            acquired: true,
        },
    ),
    (Cue::At(3183.0), C::Through(S::Carnarvon)),
    (Cue::At(3191.0), C::BothLookingGood),
    (Cue::At(3215.0), C::AlignmentResults { torquing: [0; 3] }),
    (Cue::At(3249.0), C::AnglesLookGood),
    (
        Cue::At(3447.0),
        C::NextPass {
            from: S::Carnarvon,
            los: 0,
            to: S::Honeysuckle,
            aos: 5933,
        },
    ),
    (
        Cue::At(3507.0),
        C::Signal {
            station: S::Carnarvon,
            acquired: false,
        },
    ),
    (Cue::At(6237.0), C::StateVectorUpdate),
];

/// The P52's night pass, 0:45:00: the spacecraft at the P52's attitude [SRC-50].
pub const P52_NIGHT_PASS: Duration = Duration::from_secs(45 * 60);

/// The P52's stars by catalogue number: Menkent (code 30, star 24) and Nunki (37, 31), as
/// Aldrin read them down at 0:53:35 [SRC-50].
pub const P52_STARS: [u8; 2] = [24, 31];

/// Go for TLI, 2:26:38 [SRC-50].
pub const GO_FOR_TLI: Duration = Duration::from_secs(2 * 3600 + 26 * 60 + 38);

/// The state vector uplink, 1:43:57 [SRC-50].
pub const UPLINK: Duration = Duration::from_secs(3600 + 43 * 60 + 57);

/// The jumps' targets after the insertion (research R7): the ΔAZ call, the P52's night pass,
/// the uplink, Go for TLI and the end.
pub const JUMPS: [Duration; 5] = [
    Duration::from_secs(18 * 60 + 30),
    Duration::from_secs(45 * 60),
    Duration::from_secs(3600 + 43 * 60 + 50),
    Duration::from_secs(2 * 3600 + 26 * 60 + 30),
    START_OF_PHASE_02,
];

/// The fast-forward's steps after the insertion (APS-125): the ΔAZ call at 0:18:42, the P52's
/// night pass, the uplink, Go for TLI and the end [SRC-50].
pub const STEPS: [(Duration, &str); 5] = [
    (Duration::from_secs(18 * 60 + 42), "ΔAZ call"),
    (P52_NIGHT_PASS, "night pass P52"),
    (UPLINK, "uplink"),
    (GO_FOR_TLI, "Go for TLI"),
    (START_OF_PHASE_02, "end of phase"),
];

/// Whether `cue` is due at `get` (s) on the flight of `saturn`.
pub fn due(cue: Cue, get: f64, saturn: &saturn::Saturn) -> bool {
    match cue {
        Cue::At(t) => get >= t,
        Cue::After(event, delay) => saturn
            .events
            .iter()
            .any(|&(e, t)| e == event && get >= t + delay),
        Cue::Cutoff(delay) => saturn.cutoff.is_some_and(|t| get >= t + delay),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saturn::{Event, LIFTOFF, Stage};

    #[test]
    fn the_world_lifts_off_on_the_saturn_v_and_the_discrete_follows() {
        let mut world = world::World::launch(Vec3::ZERO);
        let mut agc = apollosim_agc::mock::MockAgc::default();
        assert!(world.boosting() && world.sensors.crew.on_pad);
        let pad = world.state.position;
        let r = reading(&world).expect("a reading");
        assert_eq!(
            (r.stage, r.engines, r.abort_mode),
            (Stage::Pad, 5, Some("I-A"))
        );
        while world.get() < LIFTOFF - 0.03 {
            world.step(&mut agc);
            assert!(world.sensors.crew.on_pad);
        }
        world.step(&mut agc);
        assert!(!world.sensors.crew.on_pad, "the lift-off discrete at 0.6 s");
        assert!(world.burning());
        // Climbing at 10 s, the platform on P11's orientation: the stable member's Z down.
        while world.get() < 10.0 {
            world.step(&mut agc);
        }
        let r = reading(&world).unwrap();
        assert!(r.altitude_rate > 20.0 && r.acceleration > 1.1, "{r:?}");
        assert!(world.state.position.norm() > pad.norm() + 50.0);
        let z = world.platform.rotate(Vec3::new(0.0, 0.0, 1.0));
        assert!(z.dot(pad * (1.0 / pad.norm())) < -0.999);
        let saturn = world.saturn.as_ref().unwrap();
        assert!(saturn.passed(Event::Liftoff) && !saturn.passed(Event::Roll));
        assert_eq!(r.next.map(|n| n.0), Some(Event::Roll));
        assert_eq!(abort_mode(50.0), "I-B");
        assert_eq!(abort_mode(250.0), "II");
    }

    #[test]
    fn the_venting_takes_the_insertion_to_phase_02_s_start() {
        // The boost flown alone, then the coast with the venting solved at the cutoff.
        let mut world = world::World::launch(Vec3::ZERO);
        let mut agc = apollosim_agc::mock::MockAgc::default();
        while world.boosting() {
            world.step(&mut agc);
        }
        let venting = world.model.parking.expect("the venting");
        assert!(venting.peak() < 5e-3, "{venting:?}");
        let end = world::parking_coast(
            &world.state,
            world.met.elapsed(),
            START_OF_PHASE_02,
            venting,
        );
        let goal = world::start_state();
        assert!((end.position - goal.position).norm() < 5_000.0);
        assert!((end.velocity - goal.velocity).norm() < 5.0);
        // The world's own jump lands there too.
        world.jump_to(START_OF_PHASE_02);
        assert!(
            (world.state.position - goal.position).norm() < 5_000.0,
            "{:?}",
            world.state.position - goal.position
        );
        assert!((world.state.velocity - goal.velocity).norm() < 5.0);
    }

    #[test]
    fn the_target_is_apollo_11_s_insertion_in_phase_02_s_plane() {
        let t = target();
        let (r, v) = phase_02_at_insertion();
        assert!(t.normal.dot(r).abs() < 1.0 && t.normal.dot(v).abs() < 1e-6);
        let inclination = t.normal.z.acos().to_degrees();
        assert!((inclination - 32.52).abs() < 0.1, "{inclination}");
        assert!((t.speed / 0.3048 - 25_567.9).abs() < 1.0);
    }
}
