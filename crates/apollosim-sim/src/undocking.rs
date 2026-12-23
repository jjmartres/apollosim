//! Phase 04's ground and burn (APS-123): what Houston says and sends between undocking and the
//! descent, Columbia's separation, and the DOI burn as flown.
//!
//! The calls are Charlie Duke's (and Collins', Armstrong's) at Apollo 11's times [SRC-48]; the
//! DOI PAD is the ground's solution on the flight's own state ([`doi::solve`]); the LM state
//! vector is uplinked twice, once after the undocking and once after Columbia's separation, as
//! Apollo 11's was; the radio is lost behind the Moon from 101:28 to 102:16.

use std::time::Duration;

use crate::{
    capcom::Callout,
    doi::{self, DoiPad},
    math::Vec3,
    moon::gravity,
    rendezvous::lv_axes,
    scenario::FuelMargin,
    state::State,
};

/// One foot, m.
const FT: f64 = 0.3048;
/// One nautical mile, m.
const NM: f64 = 1852.0;
/// The first LM state vector lands this long after Duke's request [SRC-48: 100:18:09 to
/// 100:24:39, "We're through with the computer"].
const FIRST_UPLINK: Duration = Duration::from_secs(390);
/// The second, after Columbia's separation, this long after Duke's call [SRC-48: 100:49:07].
const SECOND_UPLINK: Duration = Duration::from_secs(180);
/// A velocity change below this over a step, beyond gravity's, is no thrust, m/s².
const THRUSTING: f64 = 0.05;
/// The jets' thrusting ends this long before the engine lights, at most, to count as its
/// ullage, s.
const ULLAGE_GAP: f64 = 2.0;

/// The DOI burn as flown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoiBurn {
    /// Its start, ground elapsed seconds.
    pub start: f64,
    /// Its firing time, s.
    pub duration: f64,
    /// Its velocity change in the local vertical axes at its start (forward, right, down), ft/s.
    pub components: [f64; 3],
    /// Its magnitude, ft/s.
    pub total: f64,
    /// The orbit after it, apolune and perilune, m above the landing site.
    pub orbit: (f64, f64),
}

/// What the ground does at a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    /// A call, logged.
    Call(Callout),
    /// The radio acquired (`true`) or lost behind the Moon.
    Signal(bool),
    /// The LM's state vector (and Columbia's) sent to the computer.
    Uplink,
    /// Columbia's separation burn: its velocity change, m/s, inertial.
    Separation(Vec3),
}

/// The burn under way.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Running {
    start: f64,
    /// The engine's ignition, once lit.
    lit: Option<f64>,
    last: f64,
    delta: Vec3,
    axes: [Vec3; 3],
}

/// Phase 04's ground and DOI record.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ground {
    said: u32,
    /// The DOI PAD, once read up.
    pub pad: Option<DoiPad>,
    /// The DOI burn, once flown.
    pub burn: Option<DoiBurn>,
    /// The end state's misses to phase 05's start, m and m/s, at the end.
    pub end_miss: Option<(f64, f64)>,
    running: Option<Running>,
}

impl Ground {
    /// One step ending at `get`, the LM going from `before` to `after` in `dt` seconds with the
    /// descent engine `firing`; Columbia at `csm`. The actions due, in order.
    pub fn step(
        &mut self,
        get: Duration,
        dt: f64,
        (before, after): (&State, &State),
        firing: bool,
        csm: Option<&State>,
        fuel: FuelMargin,
    ) -> Vec<Action> {
        let mut actions = Vec::new();
        self.watch_burn(get.as_secs_f64(), dt, (before, after), firing);
        let mut once = |s: &mut Self, bit: u32, action: Action| {
            if s.said & (1 << bit) == 0 {
                s.said |= 1 << bit;
                actions.push(action);
            }
        };
        if get >= doi::AOS1 {
            once(self, 0, Action::Signal(true));
        }
        if get >= doi::WINGS {
            once(self, 1, Action::Call(Callout::Wings));
        }
        if get >= doi::LOADS {
            once(self, 2, Action::Call(Callout::LoadsForYou));
        }
        if get >= doi::DOI_PAD && self.said & (1 << 3) == 0 {
            let pad = doi::solve(after, get, fuel);
            self.pad = Some(pad);
            let tenths = |v: f64| (v * 10.0).round() as i32;
            let dv = pad.dv_ft();
            once(
                self,
                3,
                Action::Call(Callout::DoiPad {
                    dv: dv.map(tenths),
                    dvr: tenths(pad.dvt()),
                    orbit: [tenths(pad.orbit.0 / NM), tenths(pad.orbit.1 / NM)],
                }),
            );
        }
        if get >= doi::PDI_PAD {
            once(self, 4, Action::Call(Callout::PdiPad));
        }
        if get >= doi::LOADS + FIRST_UPLINK && self.said & (1 << 5) == 0 {
            once(self, 5, Action::Uplink);
            once(self, 6, Action::Call(Callout::ThroughWithTheComputer));
        }
        if get >= doi::GO_SEPARATION {
            once(self, 7, Action::Call(Callout::GoForSeparation));
        }
        if get >= doi::SEPARATION - Duration::from_secs(57) {
            once(self, 8, Action::Call(Callout::TakeCare));
        }
        if get >= doi::SEPARATION
            && let Some(csm) = csm
        {
            // Radially down, as Apollo 11's [SRC-08 table 7-V].
            let down = csm.position * (-1.0 / csm.position.norm());
            once(self, 9, Action::Separation(down * doi::SEPARATION_DV));
        }
        let state_vector = doi::SEPARATION + Duration::from_secs(554);
        if get >= state_vector {
            once(self, 10, Action::Call(Callout::StateVectorForYou));
        }
        if get >= state_vector + SECOND_UPLINK {
            once(self, 11, Action::Uplink);
        }
        if get >= doi::GO_DOI {
            once(self, 12, Action::Call(Callout::GoForDoi));
        }
        if get >= doi::TWELVE_MINUTES {
            once(self, 13, Action::Call(Callout::TwelveMinutes));
        }
        if get >= doi::LOS_CALL {
            once(self, 14, Action::Call(Callout::ThreeMinutesToLos));
        }
        if get >= doi::LOS {
            once(self, 15, Action::Signal(false));
        }
        if get >= doi::AOS2 {
            once(self, 16, Action::Signal(true));
        }
        actions
    }

    /// The descent engine's burn: summed while it fires (with the jets' ullage just before),
    /// recorded at its cutoff.
    fn watch_burn(&mut self, get: f64, dt: f64, (before, after): (&State, &State), firing: bool) {
        let g = (gravity(before.position) + gravity(after.position)) * 0.5;
        let thrust = after.velocity - before.velocity - g * dt;
        let thrusting = thrust.norm() > THRUSTING * dt;
        if firing || thrusting {
            let running = self.running.get_or_insert(Running {
                start: get - dt,
                lit: None,
                last: get,
                delta: Vec3::default(),
                axes: lv_axes(before),
            });
            running.delta = running.delta + thrust;
            if thrusting {
                running.last = get;
            }
            if firing {
                running.lit.get_or_insert(get - dt);
            }
        }
        let Some(r) = self.running else {
            return;
        };
        match r.lit {
            // The engine off: the burn is over.
            Some(lit) if !firing => {
                self.running = None;
                if self.burn.is_none() {
                    self.burn = Some(DoiBurn {
                        start: lit,
                        duration: get - dt - lit,
                        components: r.axes.map(|a| a.dot(r.delta) / FT),
                        total: r.delta.norm() / FT,
                        orbit: doi::apsides(after.position, after.velocity),
                    });
                }
            }
            // Jets alone that stopped without the engine lighting: no burn.
            None if get - r.last > ULLAGE_GAP => self.running = None,
            _ => {}
        }
    }

    /// Whether the descent engine is burning.
    pub fn burning(&self) -> bool {
        self.running.is_some_and(|r| r.lit.is_some())
    }

    /// Whether the call or action numbered `bit` has been done (for the jumps' bookkeeping).
    pub fn done(&self, bit: u32) -> bool {
        self.said & (1 << bit) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_calls_at_apollo_11s_times_and_reads_up_the_pad() {
        let mut ground = Ground::default();
        let fuel = FuelMargin::Apollo11;
        let mut state = doi::start_state(fuel);
        let mut csm = state;
        let mut t = doi::START;
        let mut said = vec![];
        while t < doi::TIG - Duration::from_secs(60) {
            let next = t + Duration::from_secs(1);
            let after = doi::coasted(&state, t, next);
            csm = doi::coasted(&csm, t, next);
            for a in ground.step(next, 1.0, (&state, &after), false, Some(&csm), fuel) {
                said.push((next, a));
            }
            state = after;
            t = next;
        }
        let at = |want: fn(&Action) -> bool| said.iter().find(|(_, a)| want(a)).map(|(t, _)| *t);
        assert_eq!(at(|a| *a == Action::Call(Callout::Wings)), Some(doi::WINGS));
        assert_eq!(
            at(|a| matches!(a, Action::Call(Callout::DoiPad { .. }))),
            Some(doi::DOI_PAD)
        );
        assert_eq!(
            at(|a| matches!(a, Action::Separation(_))),
            Some(doi::SEPARATION + Duration::from_millis(100))
        );
        assert_eq!(said.iter().filter(|(_, a)| *a == Action::Uplink).count(), 2);
        let pad = ground.pad.expect("pad");
        let dv = pad.dv_ft();
        assert!(
            (dv[0] + 75.8).abs() < 1.5 && (dv[2] - 9.8).abs() < 1.5,
            "{dv:?}"
        );
        assert!(ground.done(15) && !ground.done(16), "LOS, no AOS yet");
    }

    #[test]
    fn a_burn_is_recorded_at_its_cutoff() {
        let mut ground = Ground::default();
        let fuel = FuelMargin::Apollo11;
        let (pre, dv) = doi::pre_doi(fuel);
        let (cutoff, duration) = doi::burn(&pre, dv);
        // One step of thrust carrying the whole burn, then the cutoff.
        let t0 = doi::TIG;
        ground.step(
            t0 + Duration::from_secs_f64(duration),
            duration,
            (&pre, &cutoff),
            true,
            None,
            fuel,
        );
        assert!(ground.burning());
        ground.step(
            t0 + Duration::from_secs_f64(duration + 0.02),
            0.02,
            (&cutoff, &cutoff),
            false,
            None,
            fuel,
        );
        let burn = ground.burn.expect("burn");
        assert!((burn.total - 76.4).abs() < 1.0, "{}", burn.total);
        assert!(
            burn.orbit.1 / NM > 6.0 && burn.orbit.1 / NM < 11.0,
            "{:?}",
            burn.orbit
        );
    }
}
