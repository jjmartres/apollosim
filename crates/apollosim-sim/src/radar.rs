//! The landing radar: slant range along the altimeter beam and velocity on the antenna axes,
//! with noise, data-good flags, antenna position and range scale.
//!
//! The antenna has two positions, rotated about the body X axis then Y as loaded in LM-5's computer
//! [SRC-26 table LM5/4.5.1-1, LRALPHA, LRBETA1, LRALPHA2, LRBETA2]. The computer turns antenna
//! vectors into navigation-base vectors with its stable-member-to-navigation-base transform (Y,
//! then Z, then X; Z rotation zero) [SRC-01 SERVICER.agc SETPOS, POWERED_FLIGHT_SUBROUTINES.agc
//! AX*SR*T]. The altimeter beam is HBEAMANT in antenna coordinates [SRC-01 CONTROLLED_CONSTANTS.agc].
//! The radar reports the velocity relative to the surface on the antenna axes and the slant range
//! [SRC-15 pp. 2–3].
//!
//! The constants below are those vectors, computed once with trigonometry from the loaded angles
//! (and checked against it in the tests), so the simulation itself needs none. The navigation base
//! is taken aligned with the body axes.
//!
//! Simplifications, all documented in the spec:
//! - the three Doppler beams are not modelled one by one: the radar's own conversion to antenna
//!   axes is taken as exact;
//! - no acquisition delay or lock hysteresis, no reflectivity model, the radar always powered;
//! - the accuracy figures of the LM handbook are a gap: the noise is assumed at 1% of the reading
//!   plus a floor.

use std::time::Duration;

use apollosim_agc::io::{self, RadarPosition};

use crate::{math::Vec3, rng::Rng, state::State, terrain::Terrain};

/// One foot, in metres.
const FT: f64 = 0.3048;

/// Source: [SRC-08 §9.11] — Apollo 11 acquired range at a slant range of about 44,000 ft. Range
/// data are good up to this slant range, in metres.
pub const RANGE_LIMIT: f64 = 44_000.0 * FT;

/// Source: [SRC-08 §9.11] — velocity was acquired at a slant range of about 28,000 ft. Velocity
/// data are good up to this slant range, in metres.
pub const VELOCITY_LIMIT: f64 = 28_000.0 * FT;

/// Source: [SRC-15 table I; SRC-08 table 5-I] — the altimeter switches to its low scale below
/// 2,500 ft, in metres.
pub const LOW_SCALE: f64 = 2_500.0 * FT;

/// Below this speed relative to the surface (1 ft/s, in m/s) the velocity trackers lose lock
/// (zero Doppler). Assumption: Apollo 11 lost the tracker briefly at 240 and 75 ft while hovering
/// [SRC-08 §9.11]; the threshold itself is not documented.
pub const ZERO_DOPPLER: f64 = FT;

/// Source: [SRC-08 table 5-I] — P64 (which commands position 2) at 102:41:32, the antenna in
/// position 2 at 102:41:37: the antenna's travel time.
pub const TRANSIT: Duration = Duration::from_secs(5);

/// Assumed noise, one standard deviation: a fraction of the reading plus a floor (m, m/s).
const RANGE_NOISE: (f64, f64) = (0.01, 1.5);
const VELOCITY_NOISE: (f64, f64) = (0.01, 0.15);

/// How far the beam search may step before giving up (bounds the cost of a reading).
const MAX_MARCH: u32 = 1_000;

/// The random stream of the radar, independent of every other one.
const STREAM: u64 = 0x1a4d_a7a2;

/// The antenna geometry in one position, in body (navigation base) axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    /// The altimeter beam, a unit vector.
    pub beam: Vec3,
    /// The antenna X, Y and Z axes, unit vectors: the velocity is reported along them.
    pub axes: [Vec3; 3],
}

/// Position 1, tilted for the braking phase: LRALPHA 0.0163371759 rev about X, LRBETA1
/// 0.0665287037 rev about Y [SRC-26]. The beam is 44.3° off −X.
pub const POSITION_1: Geometry = Geometry {
    beam: Vec3::new(
        -0.715_322_881_441_634_6,
        -0.071_604_962_252_077_74,
        -0.695_115_751_375_318_8,
    ),
    axes: [
        Vec3::new(
            0.913_897_692_760_797_9,
            0.041_596_869_878_361_184,
            0.403_807_760_676_801_35,
        ),
        Vec3::new(0.0, 0.994_736_164_195_613_8, -0.102_469_330_247_625),
        Vec3::new(
            -0.405_944_586_324_895_05,
            0.093_646_484_492_048_72,
            0.909_087_085_364_097_8,
        ),
    ],
};

/// Position 2, the hover position: LRALPHA2 0.0161680555 rev about X, LRBETA2 0.0001361111 rev
/// about Y [SRC-26]. The beam is 20.4° off −X.
pub const POSITION_2: Geometry = Geometry {
    beam: Vec3::new(
        -0.937_105_442_512_419_1,
        -0.035_397_581_696_052_234,
        -0.347_246_891_946_973_3,
    ),
    axes: [
        Vec3::new(
            0.999_999_634_306_869_6,
            8.672_888_893_831e-5,
            0.000_850_802_108_020_874_9,
        ),
        Vec3::new(0.0, 0.994_844_488_000_026_6, -0.101_412_251_212_390_28),
        Vec3::new(
            -0.000_855_211_159_415_754_1,
            0.101_412_214_126_626_67,
            0.994_844_124_192_231_4,
        ),
    ],
};

/// Where the antenna is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Antenna {
    /// Position 1, where it starts.
    One,
    /// Travelling to position 2.
    Moving {
        /// Time until it reaches position 2.
        left: Duration,
    },
    /// Position 2, where it stays.
    Two,
}

/// The landing radar.
#[derive(Clone, Debug, PartialEq)]
pub struct LandingRadar {
    antenna: Antenna,
    rng: Rng,
}

impl Default for LandingRadar {
    fn default() -> Self {
        LandingRadar::new(crate::simulation::DEFAULT_SEED)
    }
}

impl LandingRadar {
    /// A radar in position 1, its noise drawn from its own stream of `seed`.
    pub fn new(seed: u64) -> Self {
        LandingRadar {
            antenna: Antenna::One,
            rng: Rng::stream(seed, STREAM),
        }
    }

    /// Where the antenna is.
    pub fn antenna(&self) -> Antenna {
        self.antenna
    }

    /// The antenna geometry, or `None` while it moves.
    pub fn geometry(&self) -> Option<&'static Geometry> {
        match self.antenna {
            Antenna::One => Some(&POSITION_1),
            Antenna::Moving { .. } => None,
            Antenna::Two => Some(&POSITION_2),
        }
    }

    /// Moves the antenna over `dt`: the position 2 command (LR POSITION 2 COMMAND) starts its
    /// travel, which ends [`TRANSIT`] later. In position 2 it stays.
    pub fn advance(&mut self, dt: Duration, position2: bool) {
        if self.antenna == Antenna::One && position2 {
            self.antenna = Antenna::Moving { left: TRANSIT };
        }
        if let Antenna::Moving { left } = self.antenna {
            let left = left.saturating_sub(dt);
            self.antenna = if left.is_zero() {
                Antenna::Two
            } else {
                Antenna::Moving { left }
            };
        }
    }

    /// The true slant range along the altimeter beam to the first point of the terrain it meets,
    /// in metres, if within [`RANGE_LIMIT`]; `None` while the antenna moves, from inside the
    /// ground, or when the beam meets nothing within the limit.
    pub fn slant_range(&self, state: &State, terrain: &Terrain) -> Option<f64> {
        let geometry = self.geometry()?;
        let beam = state.attitude.rotate(geometry.beam);
        march(state.position, beam, terrain)
    }

    /// One reading for `state` above `terrain`, with noise drawn from the radar's stream.
    pub fn measure(&mut self, state: &State, terrain: &Terrain) -> io::LandingRadar {
        // Always the same number of draws: a reading never shifts the next one's noise.
        let noise = [(); 4].map(|()| self.rng.normal());
        let position = match self.antenna {
            Antenna::One => RadarPosition::One,
            Antenna::Moving { .. } => RadarPosition::Neither,
            Antenna::Two => RadarPosition::Two,
        };
        let (Some(geometry), Some(range)) = (self.geometry(), self.slant_range(state, terrain))
        else {
            return io::LandingRadar {
                position,
                ..io::LandingRadar::default()
            };
        };
        // The Moon does not rotate: the velocity relative to the surface is the inertial one.
        let v = state.attitude.conjugate().rotate(state.velocity);
        let velocity_good = range <= VELOCITY_LIMIT && v.norm() >= ZERO_DOPPLER;
        let mut velocity = [0.0; 3];
        if velocity_good {
            for ((out, axis), n) in velocity.iter_mut().zip(geometry.axes).zip(&noise[1..]) {
                let along = v.dot(axis);
                *out = along + n * (VELOCITY_NOISE.0 * along.abs() + VELOCITY_NOISE.1);
            }
        }
        io::LandingRadar {
            altitude: range + noise[0] * (RANGE_NOISE.0 * range + RANGE_NOISE.1),
            velocity,
            range_good: true,
            velocity_good,
            low_scale: range < LOW_SCALE,
            position,
        }
    }
}

/// The distance from `from` along the unit vector `beam` to the first point below the terrain,
/// up to [`RANGE_LIMIT`].
///
/// Steps of half the altitude (at least 0.5 m) never jump through the ground, since the terrain's
/// slopes stay below 1; the crossing is then refined by bisection.
fn march(from: Vec3, beam: Vec3, terrain: &Terrain) -> Option<f64> {
    let altitude = |t: f64| terrain.altitude(from + beam * t);
    let (mut t, mut above) = (0.0, altitude(0.0));
    if above <= 0.0 {
        return None;
    }
    for _ in 0..MAX_MARCH {
        let next = (t + (above * 0.5).max(0.5)).min(RANGE_LIMIT);
        let h = altitude(next);
        if h <= 0.0 {
            let (mut lo, mut hi) = (t, next);
            for _ in 0..40 {
                let mid = (lo + hi) * 0.5;
                if altitude(mid) > 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            return Some((lo + hi) * 0.5);
        }
        if next >= RANGE_LIMIT {
            return None;
        }
        (t, above) = (next, h);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{math::Quat, moon::LANDING_SITE_RADIUS, simulation::DEFAULT_SEED, time::STEP};

    const R: f64 = LANDING_SITE_RADIUS;

    /// The antenna-to-body transform for rotations `alpha` about X then `beta` about Y, in
    /// revolutions, with the AGC's passive matrices: `A = Rx(alpha)·Ry(beta)`.
    fn transform(alpha: f64, beta: f64, v: [f64; 3]) -> Vec3 {
        let (a, b) = (alpha * std::f64::consts::TAU, beta * std::f64::consts::TAU);
        let (ca, sa, cb, sb) = (a.cos(), a.sin(), b.cos(), b.sin());
        let y = [cb * v[0] - sb * v[2], v[1], sb * v[0] + cb * v[2]];
        Vec3::new(y[0], ca * y[1] + sa * y[2], -sa * y[1] + ca * y[2])
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).norm() < 1e-12
    }

    #[test]
    fn the_geometry_comes_from_the_loaded_angles() {
        // HBEAMANT, stored at scale 1/2 [SRC-01 CONTROLLED_CONSTANTS.agc].
        let h = [-0.468_701_804_1 * 2.0, 0.0, -0.174_122_427_1 * 2.0];
        for (g, alpha, beta) in [
            (POSITION_1, 0.016_337_175_9, 0.066_528_703_7),
            (POSITION_2, 0.016_168_055_5, 0.000_136_111_1),
        ] {
            assert!(close(g.beam, transform(alpha, beta, h)), "{g:?}");
            for (i, axis) in g.axes.iter().enumerate() {
                let mut e = [0.0; 3];
                e[i] = 1.0;
                assert!(close(*axis, transform(alpha, beta, e)), "{i} {g:?}");
                assert!((axis.norm() - 1.0).abs() < 1e-12);
            }
            assert!((g.beam.norm() - 1.0).abs() < 1e-8);
        }
        let off = |g: Geometry| (-g.beam.x).acos().to_degrees();
        assert!((off(POSITION_1) - 44.33).abs() < 0.01);
        assert!((off(POSITION_2) - 20.43).abs() < 0.01);
    }

    /// Above the landing site, +X up (identity attitude), at `altitude` m, moving at `velocity`.
    fn above(altitude: f64, velocity: Vec3) -> State {
        State {
            position: Vec3::new(R + altitude, 0.0, 0.0),
            velocity,
            ..State::default()
        }
    }

    /// A radar settled in position 2.
    fn in_position_2() -> LandingRadar {
        let mut radar = LandingRadar::new(9);
        radar.advance(TRANSIT, true);
        assert_eq!(radar.antenna(), Antenna::Two);
        radar
    }

    /// The exact distance along the position 2 beam from `state` to the landing-site sphere.
    fn sphere_range(state: &State) -> f64 {
        let (p, b) = (state.position, state.attitude.rotate(POSITION_2.beam));
        let pb = p.dot(b);
        -pb - (pb * pb - (p.dot(p) - R * R)).sqrt()
    }

    #[test]
    fn over_flat_ground_the_range_is_the_geometric_one() {
        // US3-1, SC-003.
        let flat = Terrain::flat();
        let state = above(10_000.0 * FT, Vec3::new(0.0, 0.0, 20.0));
        let mut radar = in_position_2();
        let truth = sphere_range(&state);
        assert!((radar.slant_range(&state, &flat).unwrap() - truth).abs() < 1e-6);
        // About altitude / cos(20.4°), the sphere dropping away a little.
        assert!((truth - 10_000.0 * FT / 0.937_105).abs() < 2.0, "{truth}");
        let sigma = RANGE_NOISE.0 * truth + RANGE_NOISE.1;
        let mut inside = 0;
        for _ in 0..1_000 {
            let r = radar.measure(&state, &flat);
            assert!(r.range_good && !r.low_scale);
            assert_eq!(r.position, RadarPosition::Two);
            if (r.altitude - truth).abs() < 3.0 * sigma {
                inside += 1;
            }
        }
        assert!(inside >= 990, "{inside}");
    }

    #[test]
    fn low_scale_below_2500_ft() {
        // US3-2.
        let flat = Terrain::flat();
        let mut radar = in_position_2();
        let r = radar.measure(&above(2_000.0 * FT, Vec3::new(0.0, 0.0, 5.0)), &flat);
        assert!(r.range_good && r.low_scale && r.velocity_good);
    }

    #[test]
    fn a_beam_pointing_at_the_sky_sees_nothing() {
        // US3-3: face-down, +X pointing at the centre of the Moon; the beam goes up.
        let flat = Terrain::flat();
        let state = State {
            attitude: Quat::new(0.0, 0.0, 1.0, 0.0),
            ..above(10_000.0, Vec3::new(0.0, 0.0, 100.0))
        };
        let mut radar = in_position_2();
        assert_eq!(radar.slant_range(&state, &flat), None);
        let r = radar.measure(&state, &flat);
        assert!(!r.range_good && !r.velocity_good && !r.low_scale);
        assert_eq!((r.altitude, r.velocity), (0.0, [0.0; 3]));
    }

    #[test]
    fn velocity_and_range_have_their_own_limits() {
        // US3-4: slant ranges of about 40,000, 50,000 and 27,000 ft.
        let flat = Terrain::flat();
        let mut radar = in_position_2();
        let v = Vec3::new(-30.0, 0.0, 200.0);
        let r = radar.measure(&above(40_000.0 * FT * 0.937_1, v), &flat);
        assert!(r.range_good && !r.velocity_good);
        let r = radar.measure(&above(50_000.0 * FT * 0.937_1, v), &flat);
        assert!(!r.range_good && !r.velocity_good);
        let r = radar.measure(&above(27_000.0 * FT * 0.937_1, v), &flat);
        assert!(r.range_good && r.velocity_good);
    }

    #[test]
    fn velocity_is_projected_on_the_antenna_axes() {
        // US3-5: an attitude and a velocity in every axis.
        let flat = Terrain::flat();
        let attitude = Quat::new(0.98, 0.05, -0.15, 0.1).normalized();
        let v = Vec3::new(-12.0, 4.0, 35.0);
        let state = State {
            attitude,
            ..above(3_000.0, v)
        };
        let mut radar = in_position_2();
        let body = attitude.conjugate().rotate(v);
        let r = radar.measure(&state, &flat);
        assert!(r.velocity_good);
        for (measured, axis) in r.velocity.iter().zip(POSITION_2.axes) {
            let along = body.dot(axis);
            let sigma = VELOCITY_NOISE.0 * along.abs() + VELOCITY_NOISE.1;
            assert!(
                (measured - along).abs() < 6.0 * sigma,
                "{measured} vs {along}"
            );
        }
    }

    #[test]
    fn hovering_loses_velocity_but_not_range() {
        // US3-6: zero Doppler.
        let flat = Terrain::flat();
        let mut radar = in_position_2();
        let r = radar.measure(&above(70.0 * FT, Vec3::new(0.1, 0.1, 0.0)), &flat);
        assert!(r.range_good && !r.velocity_good && r.low_scale);
    }

    #[test]
    fn the_antenna_takes_five_seconds_to_reach_position_2() {
        // US3-7, SC-005.
        let flat = Terrain::flat();
        let state = above(1_000.0, Vec3::new(0.0, 0.0, 10.0));
        let mut radar = LandingRadar::new(1);
        radar.advance(STEP, false);
        assert_eq!(radar.antenna(), Antenna::One);
        assert_eq!(radar.measure(&state, &flat).position, RadarPosition::One);
        let mut steps = 0;
        loop {
            radar.advance(STEP, true);
            steps += 1;
            let r = radar.measure(&state, &flat);
            if radar.antenna() == Antenna::Two {
                assert_eq!(r.position, RadarPosition::Two);
                assert!(r.range_good);
                break;
            }
            assert_eq!(r.position, RadarPosition::Neither);
            assert!(!r.range_good && !r.velocity_good);
            assert_eq!(radar.geometry(), None);
        }
        let t = STEP * steps;
        assert!(t >= Duration::from_millis(5_000) && t <= Duration::from_millis(5_100));
        // It stays, whatever the command.
        radar.advance(STEP, false);
        assert_eq!(radar.antenna(), Antenna::Two);
    }

    #[test]
    fn position_1_sees_the_ground_in_a_braking_attitude() {
        // Windows up, +X pitched 60° back from vertical toward −Z (thrust against the motion):
        // the tilted beam reaches the ground.
        let flat = Terrain::flat();
        let half = 30_f64.to_radians();
        let state = State {
            attitude: Quat::new(half.cos(), 0.0, half.sin(), 0.0),
            ..above(8_000.0, Vec3::new(-40.0, 0.0, 600.0))
        };
        let mut radar = LandingRadar::new(2);
        let r = radar.measure(&state, &flat);
        assert_eq!(r.position, RadarPosition::One);
        assert!(r.range_good && r.velocity_good, "{r:?}");
    }

    #[test]
    fn the_beam_stops_at_the_first_surface() {
        // Over craters the range differs from the sphere's, and the point found is on the ground.
        let terrain = Terrain::new(DEFAULT_SEED);
        let radar = in_position_2();
        let mut differs = 0;
        for i in 0..200 {
            let state = State {
                position: Vec3::new(R + 1_500.0, 0.0, -20_000.0 - f64::from(i) * 211.0),
                ..State::default()
            };
            let r = radar.slant_range(&state, &terrain).unwrap();
            if (r - sphere_range(&state)).abs() > 1.0 {
                differs += 1;
            }
            let hit = state.position + state.attitude.rotate(POSITION_2.beam) * r;
            assert!(
                terrain.altitude(hit).abs() < 1e-3,
                "{}",
                terrain.altitude(hit)
            );
        }
        assert!(differs > 20, "{differs}");
    }

    #[test]
    fn inside_the_moon_or_at_its_centre_nothing_is_good() {
        let mut radar = in_position_2();
        for p in [Vec3::ZERO, Vec3::new(R - 10.0, 0.0, 0.0)] {
            let state = State {
                position: p,
                ..State::default()
            };
            let r = radar.measure(&state, &Terrain::flat());
            assert!(!r.range_good && !r.velocity_good);
        }
    }

    #[test]
    fn readings_are_reproducible_and_pinned() {
        // US3-8, SC-002.
        let read = |seed| {
            let mut radar = LandingRadar::new(seed);
            radar.advance(TRANSIT, true);
            let state = above(2_000.0, Vec3::new(-15.0, 3.0, 60.0));
            let r = radar.measure(&state, &Terrain::new(seed));
            [r.altitude, r.velocity[0], r.velocity[1], r.velocity[2]].map(f64::to_bits)
        };
        assert_eq!(read(5), read(5));
        assert_ne!(read(5), read(6));
        assert_eq!(read(DEFAULT_SEED), PINNED);
        assert_eq!(LandingRadar::default(), LandingRadar::new(DEFAULT_SEED));
    }

    const PINNED: [u64; 4] = [
        0x40a0613983e1853f,
        0xc02f3d905ae7a75d,
        0xc009e310ebd24e38,
        0x404e950eaa0b808e,
    ];

    #[test]
    #[ignore = "timing: run in release (SC-006)"]
    fn radar_reading_is_fast() {
        let terrain = Terrain::new(1);
        let mut radar = LandingRadar::new(1);
        let half = 30_f64.to_radians();
        let state = State {
            attitude: Quat::new(half.cos(), 0.0, half.sin(), 0.0),
            ..above(12_000.0, Vec3::new(-40.0, 0.0, 600.0))
        };
        let n = 2_000;
        let start = std::time::Instant::now();
        for _ in 0..n {
            std::hint::black_box(radar.measure(&state, &terrain));
        }
        let each = start.elapsed() / n;
        assert!(each < Duration::from_millis(1), "{each:?} per reading");
    }
}
