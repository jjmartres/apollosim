//! Mission Control's targeting for the cruise (APS-104): the maneuver PADs read up before the
//! evasive burn and the midcourse correction, and the trajectory's predicted pericynthion.
//!
//! Each PAD keeps Apollo 11's time of ignition and ΔV direction in local vertical axes [SRC-41].
//! Its size is solved on the simulation's own trajectory (secant method, impulsive burn) so that
//! the coast reaches the pericynthion of SRC-08 table 7-III: 180.8 n.mi. after the evasive burn,
//! 61.5 n.mi. after the midcourse correction (research R6).
//!
//! Local vertical axes, as the CMC's P30 takes them: X horizontal along the motion, Y opposite
//! the orbit's angular momentum, Z down.

use std::time::Duration;

use crate::{
    csm::{LB, SPS_THRUST},
    earth::NM,
    math::Vec3,
    state::State,
};

use super::world::{END, coast, pericynthion};

const FT: f64 = 0.3048;

/// How long after the end the ground looks for the pericynthion.
const LOOK_PAST_END: Duration = Duration::from_secs(12 * 3600);

/// A burn the ground plans: Apollo 11's PAD and the pericynthion it aims at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// The burn's name in the flight plan.
    pub name: &'static str,
    /// When CAPCOM reads the PAD up (GET).
    pub read_up: Duration,
    /// The time of ignition (GET).
    pub tig: Duration,
    /// Apollo 11's PAD ΔV in local vertical axes, ft/s [SRC-41].
    pub pad: [f64; 3],
    /// Apollo 11's PAD weight, lb [SRC-41, N47].
    pub weight: f64,
    /// The pericynthion aimed at, n.mi. [SRC-08 table 7-III].
    pub pericynthion: f64,
    /// The ΔV Apollo 11 flew, ft/s, and the firing time, s [SRC-08 table 7-III].
    pub flown: (f64, f64),
    /// The orbit aimed at about the Moon, apolune and perilune, n.mi. [SRC-08 table 7-V]: the
    /// lunar burns only (APS-122).
    pub orbit: Option<(f64, f64)>,
}

const fn get(h: u64, m: u64, s: u64, ms: u64) -> Duration {
    Duration::from_millis(((h * 60 + m) * 60 + s) * 1000 + ms)
}

/// The evasive burn after separation from the S-IVB: the PAD at 003:59:24, "SPS G&N; 63481 …
/// GETI 004:40:01.00; plus 0005.1, plus all balls, plus 0019.0" [SRC-41]; 19.7 ft/s in 2.9 s
/// for a pericynthion of 180.8 n.mi. [SRC-08 table 7-III].
pub const EVASIVE: Plan = Plan {
    name: "Evasive",
    read_up: get(3, 59, 24, 0),
    tig: get(4, 40, 1, 0),
    pad: [5.1, 0.0, 19.0],
    weight: 63_481.0 + 33_290.0,
    pericynthion: 180.8,
    flown: (19.7, 2.9),
    orbit: None,
};

/// The second midcourse correction (the first was cancelled): the PAD at 025:49:20, "SPS/G&N;
/// 63059 … GET ignition 026:44:57.92; plus 0011.8, minus 0000.3, plus 0017.7" [SRC-41];
/// 20.9 ft/s in 3.1 s for a pericynthion of 61.5 n.mi. [SRC-08 table 7-III].
pub const MCC2: Plan = Plan {
    name: "MCC-2",
    read_up: get(25, 49, 20, 0),
    tig: get(26, 44, 57, 920),
    pad: [11.8, -0.3, 17.7],
    weight: 63_059.0 + 33_302.0,
    pericynthion: 61.5,
    flown: (20.9, 3.1),
    orbit: None,
};

/// The burns of the phase, in order.
pub const PLANS: [Plan; 2] = [EVASIVE, MCC2];

/// A maneuver PAD as the ground reads it up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    /// The plan it comes from.
    pub plan: Plan,
    /// ΔV in local vertical axes at TIG, m/s.
    pub dv: Vec3,
    /// The burn's duration on the SPS, s.
    pub burn_time: f64,
    /// The pericynthion it reaches on the ground's prediction: altitude (m) and time.
    pub pericynthion: (f64, Duration),
    /// The orbit about the Moon it reaches on the ground's prediction, apolune and perilune, m
    /// (APS-122).
    pub orbit: Option<(f64, f64)>,
}

impl Pad {
    /// The total ΔV, ft/s.
    pub fn dvt(&self) -> f64 {
        self.dv.norm() / FT
    }

    /// The ΔV in local vertical axes, ft/s.
    pub fn dv_ft(&self) -> [f64; 3] {
        [self.dv.x / FT, self.dv.y / FT, self.dv.z / FT]
    }
}

/// The local vertical axes of `position` and `velocity`, inertial unit vectors: forward,
/// opposite the angular momentum, down.
pub fn local_vertical(position: Vec3, velocity: Vec3) -> (Vec3, Vec3, Vec3) {
    let z = position * (-1.0 / position.norm());
    let h = position.cross(velocity);
    let y = h * (-1.0 / h.norm());
    let x = y.cross(z);
    (x, y, z)
}

/// `dv` in local vertical axes turned inertial at `state`.
pub fn inertial(state: &State, dv: Vec3) -> Vec3 {
    let (x, y, z) = local_vertical(state.position, state.velocity);
    x * dv.x + y * dv.y + z * dv.z
}

/// The predicted pericynthion of the coast from `state` at `now`: altitude (m) and time.
pub fn predict(state: &State, now: Duration) -> (f64, Duration) {
    pericynthion(state, now, END + LOOK_PAST_END)
}

/// The PAD for `plan` from `state` at `now` (before the TIG): Apollo 11's ΔV direction, scaled
/// so that the trajectory reaches the plan's pericynthion.
pub fn solve(plan: &Plan, state: &State, now: Duration) -> Pad {
    let at_tig = coast(state, now, plan.tig);
    let pad = Vec3::new(plan.pad[0], plan.pad[1], plan.pad[2]) * FT;
    let direction = pad * (1.0 / pad.norm());
    let target = plan.pericynthion * NM;
    let reach = |k: f64| {
        let mut s = at_tig;
        s.velocity = s.velocity + inertial(&s, direction * k);
        predict(&s, plan.tig)
    };
    let error = |k: f64| reach(k).0 - target;
    let (mut k0, mut k1) = (pad.norm(), pad.norm() * 1.2);
    let (mut e0, mut e1) = (error(k0), error(k1));
    for _ in 0..30 {
        if e1.abs() < 0.05 * NM || (e1 - e0).abs() < 1e-9 {
            break;
        }
        let k2 = (k1 - e1 * (k1 - k0) / (e1 - e0)).clamp(0.0, 60.0);
        (k0, e0) = (k1, e1);
        k1 = k2;
        e1 = error(k1);
    }
    let dv = direction * k1;
    let mass = plan.weight * LB;
    Pad {
        plan: *plan,
        dv,
        burn_time: k1 * mass / SPS_THRUST,
        pericynthion: reach(k1),
        orbit: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_vertical_axes_are_forward_across_and_down() {
        let (x, y, z) = local_vertical(Vec3::new(7e6, 0.0, 0.0), Vec3::new(0.0, 7.5e3, 100.0));
        assert!((z - Vec3::new(-1.0, 0.0, 0.0)).norm() < 1e-12);
        assert!(x.y > 0.99 && x.x.abs() < 1e-12);
        assert!(y.z < -0.99);
        assert!((x.cross(y) - z).norm() < 1e-12);
    }

    #[test]
    fn the_plans_hold_apollo_11_s_pads() {
        assert_eq!(EVASIVE.pad, [5.1, 0.0, 19.0]);
        assert_eq!(MCC2.tig, Duration::from_millis(96_297_920));
        let dvt = Vec3::new(5.1, 0.0, 19.0).norm();
        assert!((dvt - 19.7).abs() < 0.05, "{dvt}");
        let dvt = Vec3::new(11.8, -0.3, 17.7).norm();
        assert!((dvt - 21.3).abs() < 0.05, "{dvt}");
    }

    #[test]
    fn a_pad_converts_to_feet_per_second() {
        let pad = Pad {
            plan: EVASIVE,
            dv: Vec3::new(FT, 0.0, 2.0 * FT),
            burn_time: 3.0,
            pericynthion: (0.0, Duration::ZERO),
            orbit: None,
        };
        assert!((pad.dvt() - 5f64.sqrt()).abs() < 1e-12);
        assert_eq!(pad.dv_ft()[2], 2.0);
    }
}
