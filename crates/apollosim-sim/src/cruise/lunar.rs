//! Lunar orbit insertion (APS-122): Apollo 11's phase 03, from 075:35:00 on the approach to the
//! Moon to the orbit after LOI-2.
//!
//! - **The Moon-fixed frame** (research R2, a placeholder): taken at LOI-1's ignition, X toward
//!   the Earth, Z along the normal of the Moon's geocentric orbit (for the Moon's pole, 1.5°
//!   from it), Y completing; the Moon's rotation is neglected. Table 7-II's selenographic state
//!   is placed in it on the simulation's own ephemeris [SRC-08 1971 edition].
//! - **The start**: table 7-II's LOI-1 ignition state coasted back to 075:35:00 under the full
//!   gravity (research R3).
//! - **The ground's targeting** (research R5): each PAD keeps Apollo 11's time of ignition and
//!   ΔV direction in local vertical axes about the Moon [SRC-47]; its size and a pitch of a few
//!   degrees within the orbit plane are solved on the finite burn the computers fly (thrust
//!   fixed in inertial space, cut off when the sensed ΔV reaches the PAD's) so that the orbit
//!   is table 7-V's.

use std::time::Duration;

use apollosim_agc::{
    simplified::cmc::vg_at_ignition,
    trig::{asin, atan2, cos, sin},
};

use crate::{
    csm::{self, LB, RCS_LOADED, SPS_FLOW, SPS_LOADED, SPS_THRUST},
    earth::NM,
    ephemeris::{self, MOON_RADIUS, MU_MOON},
    math::{Quat, Vec3},
    state::{Masses, State},
};

use super::{
    ground::{Pad, Plan},
    world::{coast, gravity},
};

const FT: f64 = 0.3048;

const fn get(h: u64, m: u64, s: u64, ms: u64) -> Duration {
    Duration::from_millis(((h * 60 + m) * 60 + s) * 1000 + ms)
}

/// The phase's start, 075:35:00 GET, a quarter of an hour before LOI-1.
pub const START: Duration = get(75, 35, 0, 0);
/// The phase's end: 080:35:00 GET, after Houston acquires the signal once LOI-2 is flown.
pub const END: Duration = get(80, 35, 0, 0);
/// How long after LOI-1's TIG the phase ends if LOI-1 was not flown.
pub const NO_LOI_AFTER: Duration = Duration::from_secs(600);
/// LOI-1's ignition in table 7-II, 075:49:50.4 GET [SRC-08 1971 edition].
pub const LOI1_IGNITION: Duration = get(75, 49, 50, 400);
/// Loss of signal behind the Moon, 075:41:23 GET [SRC-47].
pub const LOS: Duration = get(75, 41, 23, 0);
/// Acquisition of signal after LOI-1, 076:15:29 GET [SRC-47].
pub const AOS: Duration = get(76, 15, 29, 0);
/// McCandless before the first LOS, 075:40:33 GET [SRC-47].
pub const AROUND_THE_CORNER: Duration = get(75, 40, 33, 0);
/// McCandless calling at AOS, 076:15:48 GET [SRC-47].
pub const DO_YOU_READ: Duration = get(76, 15, 48, 0);
/// McCandless copying LOI-1's burn status report, 076:22:35 GET [SRC-47].
pub const BURN_STATUS: Duration = get(76, 22, 35, 0);
/// McCandless two minutes before the LOS of LOI-2, 079:46:23 GET [SRC-47].
pub const LOS2_CALL: Duration = get(79, 46, 23, 0);
/// The LOS before LOI-2, two minutes after his call, 079:48:23 GET [SRC-47].
pub const LOS2: Duration = get(79, 48, 23, 0);
/// The AOS after LOI-2, 080:33:21 GET, as McCandless read it up [SRC-47].
pub const AOS2: Duration = get(80, 33, 21, 0);

/// Table 7-II's LOI-1 ignition state in the Moon reference [SRC-08 1971 edition]: latitude and
/// longitude (degrees, north and east positive), altitude (n.mi.), space-fixed speed (ft/s),
/// flight path angle and heading (degrees).
pub const LOI1_STATE: [f64; 6] = [-1.57, -169.58, 86.7, 8_250.0, -9.99, -62.80];

/// LOI-1: the PAD at 072:51:24, "LOI-1, SPS/G&N: 62710, plus 0.98, minus 0.19; GETI
/// 075:49:49.65; Noun 81: minus 2889.7, minus 0394.4, minus 0068.6 … HA 0169.2, HP plus
/// 0061.0; Delta-VT 2917.3, 6:02" [SRC-47]; 2,917.5 ft/s in 357.5 s to 169.7 × 60.0 n.mi.
/// [SRC-08 table 7-V].
pub const LOI1: Plan = Plan {
    name: "LOI-1",
    read_up: get(72, 51, 24, 0),
    tig: get(75, 49, 49, 650),
    pad: [-2_889.7, -394.4, -68.6],
    weight: 62_710.0 + 33_294.5,
    pericynthion: 60.0,
    flown: (2_917.5, 357.5),
    orbit: Some((169.7, 60.0)),
};

/// LOI-2: the PAD at 078:58:58, "LOI-2, SPS/G&N: 38320, plus 1.66, minus 0.81; TIG
/// 080:11:36.03. Noun 81; minus 0140.8, minus all balls, minus 0074.3 … 0065.7, plus 0053.7.
/// Delta-VT; 0159.2, 0:17" [SRC-47]; 158.8 ft/s in 16.8 s to 66.1 × 54.5 n.mi. [SRC-08 table
/// 7-V].
pub const LOI2: Plan = Plan {
    name: "LOI-2",
    read_up: get(78, 58, 58, 0),
    tig: get(80, 11, 36, 30),
    pad: [-140.8, 0.0, -74.3],
    weight: 38_320.0 + 33_294.5,
    pericynthion: 54.5,
    flown: (158.8, 16.8),
    orbit: Some((66.1, 54.5)),
};

/// The burns of the phase, in order.
pub const PLANS: [Plan; 2] = [LOI1, LOI2];

/// The Moon-fixed frame's axes in the inertial frame: X toward the Earth, Y, Z (research R2).
pub fn frame() -> (Vec3, Vec3, Vec3) {
    let t = LOI1_IGNITION.as_secs_f64();
    let moon = ephemeris::moon(t);
    let x = moon * (-1.0 / moon.norm());
    let h = moon.cross(ephemeris::moon_velocity(t));
    let z = h * (1.0 / h.norm());
    let y = z.cross(x);
    (x, y, z)
}

/// The local north and east of the radial `up` for headings: the inertial frame's pole (the
/// Earth's) projected on the local horizontal. Table 7-II's space-fixed headings in the Moon
/// reference are measured from it: from the Moon's own north, its −62.80° at LOI-1 would cross
/// 9° of latitude during the burn where the table's track crosses 1.7°; from the Earth's, it
/// heads 91° west of the Moon's north, along the near-equatorial orbit [SRC-08].
fn space_fixed_north(up: Vec3) -> (Vec3, Vec3) {
    let pole = Vec3::new(0.0, 0.0, 1.0);
    let north = pole - up * pole.dot(up);
    let north = north * (1.0 / north.norm());
    (north, north.cross(up))
}

/// The inertial (Earth-centred) state of a selenographic flight state at `get`: latitude and
/// longitude (degrees), altitude above [`MOON_RADIUS`] (m), space-fixed speed (m/s), flight
/// path angle and heading from the space-fixed north ([`space_fixed_north`], degrees).
pub fn from_flight(
    latitude: f64,
    longitude: f64,
    altitude: f64,
    speed: f64,
    flight_path: f64,
    heading: f64,
    get: f64,
) -> (Vec3, Vec3) {
    let (x, y, z) = frame();
    let (sb, cb) = (sin(latitude.to_radians()), cos(latitude.to_radians()));
    let (sl, cl) = (sin(longitude.to_radians()), cos(longitude.to_radians()));
    let up = x * (cb * cl) + y * (cb * sl) + z * sb;
    let (north, east) = space_fixed_north(up);
    let (sg, cg) = (sin(flight_path.to_radians()), cos(flight_path.to_radians()));
    let (sh, ch) = (sin(heading.to_radians()), cos(heading.to_radians()));
    let position = ephemeris::moon(get) + up * (MOON_RADIUS + altitude);
    let velocity =
        ephemeris::moon_velocity(get) + (up * sg + (north * ch + east * sh) * cg) * speed;
    (position, velocity)
}

/// The selenographic flight state of an inertial state at `get`: latitude, longitude
/// (degrees), altitude (m), speed (m/s), flight path angle and heading (degrees).
pub fn flight(position: Vec3, velocity: Vec3, get: f64) -> [f64; 6] {
    let (r, v) = relative(position, velocity, get);
    let (x, y, z) = frame();
    let n = r.norm();
    let up = r * (1.0 / n);
    let latitude = asin(up.dot(z).clamp(-1.0, 1.0));
    let longitude = atan2(up.dot(y), up.dot(x));
    let (north, east) = space_fixed_north(up);
    let speed = v.norm();
    let flight_path = asin((v.dot(up) / speed).clamp(-1.0, 1.0));
    let heading = atan2(v.dot(east), v.dot(north));
    [
        latitude.to_degrees(),
        longitude.to_degrees(),
        n - MOON_RADIUS,
        speed,
        flight_path.to_degrees(),
        heading.to_degrees(),
    ]
}

/// The position and velocity relative to the Moon at `get`.
pub fn relative(position: Vec3, velocity: Vec3, get: f64) -> (Vec3, Vec3) {
    (
        position - ephemeris::moon(get),
        velocity - ephemeris::moon_velocity(get),
    )
}

/// The osculating apolune and perilune about the Moon of an inertial state at `get`, m above
/// [`MOON_RADIUS`]; the apolune is infinite on an escape.
pub fn apsides(position: Vec3, velocity: Vec3, get: f64) -> (f64, f64) {
    let (r, v) = relative(position, velocity, get);
    apsides_relative(r, v)
}

/// The osculating apsides of a Moon-relative state, m above [`MOON_RADIUS`].
pub fn apsides_relative(r: Vec3, v: Vec3) -> (f64, f64) {
    let n = r.norm();
    let energy = v.dot(v) / 2.0 - MU_MOON / n;
    let h = r.cross(v).norm();
    let e = (1.0 + 2.0 * energy * h * h / (MU_MOON * MU_MOON))
        .max(0.0)
        .sqrt();
    let p = h * h / MU_MOON;
    let peri = p / (1.0 + e);
    let apo = if e < 1.0 {
        p / (1.0 - e)
    } else {
        f64::INFINITY
    };
    (apo - MOON_RADIUS, peri - MOON_RADIUS)
}

/// The masses at the start (research R4, a placeholder): the PAD's 62,710 lb and the LM's
/// 33,294.5 lb; the SPS propellant loaded less what the weight lost since MCC-2's 63,473 lb.
pub fn start_masses() -> Masses {
    let total = LOI1.weight * LB;
    let sps = SPS_LOADED - (63_473.0 - 62_710.0) * LB;
    let half = RCS_LOADED / 2.0;
    Masses {
        dry: total - sps - RCS_LOADED,
        descent: sps,
        ascent: 0.0,
        rcs: [half, half],
    }
}

/// One RK4 step of `h` seconds (negative to go back) under the full gravity, with an extra
/// acceleration `thrust(t)` at the time `t` since the step's start.
fn step(r: Vec3, v: Vec3, t0: f64, h: f64, thrust: &dyn Fn(f64) -> Vec3) -> (Vec3, Vec3) {
    let a = |t: f64, r: Vec3| gravity(t0 + t, r) + thrust(t);
    let (k1r, k1v) = (v, a(0.0, r));
    let (k2r, k2v) = (v + k1v * (h / 2.0), a(h / 2.0, r + k1r * (h / 2.0)));
    let (k3r, k3v) = (v + k2v * (h / 2.0), a(h / 2.0, r + k2r * (h / 2.0)));
    let (k4r, k4v) = (v + k3v * h, a(h, r + k3r * h));
    (
        r + (k1r + k2r * 2.0 + k3r * 2.0 + k4r) * (h / 6.0),
        v + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (h / 6.0),
    )
}

/// Table 7-II's LOI-1 ignition state, inertial.
pub fn ignition_state() -> (Vec3, Vec3) {
    let [lat, lon, alt, speed, gamma, heading] = LOI1_STATE;
    from_flight(
        lat,
        lon,
        alt * NM,
        speed * FT,
        gamma,
        heading,
        LOI1_IGNITION.as_secs_f64(),
    )
}

/// The state at [`START`]: table 7-II's ignition state coasted back under the full gravity, the
/// stack heads down and retrograde (research R3).
pub fn start_state() -> State {
    let (mut r, mut v) = ignition_state();
    let t1 = LOI1_IGNITION.as_secs_f64();
    let span = t1 - START.as_secs_f64();
    let n = (span * 2.0).ceil() as u32;
    let h = -span / f64::from(n);
    for k in 0..n {
        (r, v) = step(r, v, t1 + h * f64::from(k), h, &|_| Vec3::ZERO);
    }
    let t0 = START.as_secs_f64();
    let (rr, vr) = relative(r, v, t0);
    State {
        position: r,
        velocity: v,
        attitude: csm::pointing(-vr, -rr),
        rates: Vec3::ZERO,
        masses: start_masses(),
    }
}

/// The stable member for the phase: X along the Moon-relative position at LOI-1's ignition, Y
/// opposite the orbit's angular momentum, Z completing (research R3).
pub fn platform() -> Quat {
    let (r, v) = ignition_state();
    let (r, v) = relative(r, v, LOI1_IGNITION.as_secs_f64());
    let x = r * (1.0 / r.norm());
    let h = r.cross(v);
    let y = h * (-1.0 / h.norm());
    let z = x.cross(y);
    csm::from_axes(x, y, z)
}

/// The local vertical axes about the Moon of an inertial state at `get`: forward, opposite the
/// angular momentum, down.
pub fn local_vertical(position: Vec3, velocity: Vec3, get: f64) -> (Vec3, Vec3, Vec3) {
    let (r, v) = relative(position, velocity, get);
    super::ground::local_vertical(r, v)
}

/// The velocity to be gained at ignition, inertial, for the external ΔV `dv` (inertial) at
/// `state` and `tig`: the computers' turn of the ΔV by half the burn's arc about the Moon
/// ([`vg_at_ignition`]).
pub fn thrust_line(state: &State, tig: Duration, dv: Vec3) -> Vec3 {
    let (r, v) = relative(state.position, state.velocity, tig.as_secs_f64());
    let a = |v: Vec3| [v.x, v.y, v.z];
    let g = vg_at_ignition(a(dv), a(r), a(v), state.masses.total());
    Vec3::new(g[0], g[1], g[2])
}

/// A finite SPS burn from `state` at `tig` along the fixed inertial `direction`, cut off when
/// the sensed ΔV reaches `dv` (m/s): the state at cutoff, its time and the burn's duration.
pub fn burn(state: &State, tig: Duration, direction: Vec3, dv: f64) -> (State, Duration, f64) {
    let m0 = state.masses.total();
    let (mut r, mut v) = (state.position, state.velocity);
    let mut t = 0.0;
    let mut sensed = 0.0;
    let t0 = tig.as_secs_f64();
    const H: f64 = 1.0;
    while sensed < dv {
        let m = m0 - SPS_FLOW * t;
        // The step that reaches the ΔV: dv = c ln(m / (m − ṁ h)).
        let c = SPS_THRUST / SPS_FLOW;
        let left = dv - sensed;
        let h = (m / SPS_FLOW * (1.0 - (-left / c).exp())).min(H);
        let start = t;
        let thrust = |s: f64| direction * (SPS_THRUST / (m0 - SPS_FLOW * (start + s)));
        (r, v) = step(r, v, t0 + t, h, &thrust);
        sensed += c * (m / (m - SPS_FLOW * h)).ln();
        t += h;
        if h < H {
            break;
        }
    }
    let mut after = *state;
    after.position = r;
    after.velocity = v;
    after.masses.descent -= SPS_FLOW * t;
    (after, tig + Duration::from_secs_f64(t), t)
}

/// The PAD for a lunar `plan` from `state` at `now` (before the TIG): Apollo 11's ΔV direction
/// pitched within the orbit plane and sized so that the finite burn reaches the plan's orbit
/// (research R5).
pub fn solve(plan: &Plan, state: &State, now: Duration) -> Pad {
    let at_tig = coast(state, now, plan.tig);
    let t = plan.tig.as_secs_f64();
    let (x, y, z) = local_vertical(at_tig.position, at_tig.velocity, t);
    let pad = Vec3::new(plan.pad[0], plan.pad[1], plan.pad[2]) * FT;
    let (apo, peri) = plan.orbit.expect("a lunar plan aims at an orbit");
    let target = [apo * NM, peri * NM];
    // The LVLH direction pitched by `pitch` (rad) about Y, then its inertial image.
    let lvlh = |pitch: f64| {
        let (s, c) = (sin(pitch), cos(pitch));
        let d = Vec3::new(pad.x * c - pad.z * s, pad.y, pad.x * s + pad.z * c);
        d * (1.0 / d.norm())
    };
    let inertial = |d: Vec3| x * d.x + y * d.y + z * d.z;
    let fly = |k: f64, pitch: f64| {
        let vg = thrust_line(&at_tig, plan.tig, inertial(lvlh(pitch)) * k);
        let (s, cutoff, duration) = burn(&at_tig, plan.tig, vg * (1.0 / vg.norm()), k);
        let orbit = apsides(s.position, s.velocity, cutoff.as_secs_f64());
        (orbit, duration)
    };
    let error = |k: f64, pitch: f64| {
        let ((a, p), _) = fly(k, pitch);
        [a - target[0], p - target[1]]
    };
    let limit = 10f64.to_radians();
    let (mut k, mut pitch) = (pad.norm(), 0.0);
    for _ in 0..12 {
        let e = error(k, pitch);
        if e[0].abs() < 0.2 * NM && e[1].abs() < 0.2 * NM {
            break;
        }
        let (dk, dp) = (0.5, 0.05f64.to_radians());
        let ek = error(k + dk, pitch);
        let ep = error(k, pitch + dp);
        let j = [
            [(ek[0] - e[0]) / dk, (ep[0] - e[0]) / dp],
            [(ek[1] - e[1]) / dk, (ep[1] - e[1]) / dp],
        ];
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if !det.is_finite() || det.abs() < 1e-12 {
            break;
        }
        let step_k = (j[1][1] * e[0] - j[0][1] * e[1]) / det;
        let step_p = (-j[1][0] * e[0] + j[0][0] * e[1]) / det;
        k = (k - step_k).clamp(0.0, 2.0 * pad.norm());
        pitch = (pitch - step_p).clamp(-limit, limit);
    }
    let dv = lvlh(pitch) * k;
    let (orbit, duration) = fly(k, pitch);
    Pad {
        plan: *plan,
        dv,
        burn_time: duration,
        pericynthion: (orbit.1, plan.tig),
        orbit: Some(orbit),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cruise::world::coast;

    #[test]
    fn the_plans_hold_apollo_11_s_pads() {
        let dvt = |p: &Plan| Vec3::new(p.pad[0], p.pad[1], p.pad[2]).norm();
        assert!((dvt(&LOI1) - 2_917.3).abs() < 0.2, "{}", dvt(&LOI1));
        assert!((dvt(&LOI2) - 159.2).abs() < 0.2, "{}", dvt(&LOI2));
        assert!(START < LOS && LOS < LOI1.tig && LOI1.tig < AOS && AOS < LOI2.read_up);
        assert!(LOS2_CALL < LOS2 && LOS2 < LOI2.tig && LOI2.tig < AOS2 && AOS2 < END);
    }

    #[test]
    fn the_moon_frame_is_right_handed_and_points_at_the_earth() {
        let (x, y, z) = frame();
        assert!((x.cross(y) - z).norm() < 1e-12);
        let moon = ephemeris::moon(LOI1_IGNITION.as_secs_f64());
        assert!(x.dot(moon) < -0.999 * moon.norm());
    }

    #[test]
    fn table_7_ii_s_state_round_trips_through_the_moon_frame() {
        let (r, v) = ignition_state();
        let f = flight(r, v, LOI1_IGNITION.as_secs_f64());
        let [lat, lon, alt, speed, gamma, heading] = LOI1_STATE;
        assert!((f[0] - lat).abs() < 1e-9, "{f:?}");
        assert!((f[1] - lon).abs() < 1e-9, "{f:?}");
        assert!((f[2] - alt * NM).abs() < 1e-3, "{f:?}");
        assert!((f[3] - speed * FT).abs() < 1e-6, "{f:?}");
        assert!((f[4] - gamma).abs() < 1e-9, "{f:?}");
        assert!((f[5] - heading).abs() < 1e-9, "{f:?}");
    }

    #[test]
    fn a_circular_orbit_has_equal_apsides() {
        let r = MOON_RADIUS + 100.0 * NM;
        let v = (MU_MOON / r).sqrt();
        let (a, p) = apsides_relative(Vec3::new(r, 0.0, 0.0), Vec3::new(0.0, v, 0.0));
        assert!(
            (a - 100.0 * NM).abs() < 1.0 && (p - 100.0 * NM).abs() < 1.0,
            "{a} {p}"
        );
        let (a, _) = apsides_relative(Vec3::new(r, 0.0, 0.0), Vec3::new(0.0, 1.5 * v, 0.0));
        assert!(a.is_infinite());
    }

    #[test]
    fn the_start_state_coasts_to_table_7_ii_s_ignition_state() {
        let s = start_state();
        let at = coast(&s, START, LOI1_IGNITION);
        let (r, v) = ignition_state();
        assert!(
            (at.position - r).norm() < 50.0,
            "{}",
            (at.position - r).norm()
        );
        assert!(
            (at.velocity - v).norm() < 0.1,
            "{}",
            (at.velocity - v).norm()
        );
        // On the approach: hyperbolic about the Moon, 15 minutes out.
        let (apo, peri) = apsides(s.position, s.velocity, START.as_secs_f64());
        assert!(apo.is_infinite());
        assert!(peri / NM > 50.0 && peri / NM < 90.0, "{}", peri / NM);
        let total = s.masses.total() / LB;
        assert!((total - 96_004.5).abs() < 1.0, "{total}");
    }

    #[test]
    fn the_ground_s_loi_pads_reach_table_7_v_s_orbits() {
        let s = start_state();
        let pad = solve(&LOI1, &s, START);
        let (apo, peri) = pad.orbit.unwrap();
        assert!((apo / NM - 169.7).abs() < 0.5, "{}", apo / NM);
        assert!((peri / NM - 60.0).abs() < 0.5, "{}", peri / NM);
        assert!((pad.dvt() - 2_917.3).abs() < 100.0, "{}", pad.dvt());
        assert!((pad.burn_time - 357.5).abs() < 15.0, "{}", pad.burn_time);
        // LOI-2 from the orbit LOI-1 leaves.
        let at = coast(&s, START, LOI1.tig);
        let x = local_vertical(at.position, at.velocity, LOI1.tig.as_secs_f64());
        let d = pad.dv;
        let vg = thrust_line(&at, LOI1.tig, x.0 * d.x + x.1 * d.y + x.2 * d.z);
        let (after, cutoff, _) = burn(&at, LOI1.tig, vg * (1.0 / vg.norm()), pad.dv.norm());
        let pad2 = solve(&LOI2, &after, cutoff);
        let (apo, peri) = pad2.orbit.unwrap();
        assert!((apo / NM - 66.1).abs() < 0.5, "{}", apo / NM);
        assert!((peri / NM - 54.5).abs() < 0.5, "{}", peri / NM);
        assert!((pad2.dvt() - 159.2).abs() < 40.0, "{}", pad2.dvt());
        assert!((pad2.burn_time - 16.8).abs() < 3.0, "{}", pad2.burn_time);
    }

    #[test]
    fn apollo_11_s_own_loi_1_pad_ends_at_table_7_ii_s_cutoff() {
        let s = start_state();
        let at = coast(&s, START, LOI1.tig);
        let t = LOI1.tig.as_secs_f64();
        let (x, y, z) = local_vertical(at.position, at.velocity, t);
        let pad = Vec3::new(LOI1.pad[0], LOI1.pad[1], LOI1.pad[2]) * FT;
        let vg = thrust_line(&at, LOI1.tig, x * pad.x + y * pad.y + z * pad.z);
        let (after, cutoff, _) = burn(&at, LOI1.tig, vg * (1.0 / vg.norm()), pad.norm());
        // Table 7-II's cutoff: 60.1 n.mi., 5,479.0 ft/s, −0.20°.
        let f = flight(after.position, after.velocity, cutoff.as_secs_f64());
        assert!((f[2] / NM - 60.1).abs() < 1.0, "{f:?}");
        assert!((f[3] / FT - 5_479.0).abs() < 5.0, "{f:?}");
        assert!((f[4] + 0.20).abs() < 0.5, "{f:?}");
        // Unturned, the inertially held thrust would dive below the surface.
        let d = (x * pad.x + y * pad.y + z * pad.z) * (1.0 / pad.norm());
        let (after, cutoff, _) = burn(&at, LOI1.tig, d, pad.norm());
        let (_, perilune) = apsides(after.position, after.velocity, cutoff.as_secs_f64());
        assert!(perilune < 0.0, "{}", perilune / NM);
    }
}
