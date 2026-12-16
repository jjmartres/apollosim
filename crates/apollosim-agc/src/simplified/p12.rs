//! P12, powered ascent guidance: from the lunar surface to the insertion orbit (APS-102).
//!
//! The crew's view follows Luminary099 [SRC-01 `P12.agc`, `ASCENT_GUIDANCE.agc`,
//! `BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc` P12TABLE]:
//!
//! 1. V06N33 flashes the time of ignition (loadable): PRO;
//! 2. V06N76 flashes the insertion targets, horizontal and radial velocity and the crossrange
//!    (loadable; the nominal VINJNOM 5509.5 ft/s and RDOTDNOM 19.5 ft/s unless the crew keys the
//!    PAD's): PRO;
//! 3. the ignition sequence of BURNBABY: the DSKY blanks at TIG−35 s, V06N74 (time from
//!    ignition, yaw and pitch after the vertical rise) from TIG−30 s, V99N74 flashing from TIG−5 s
//!    until PRO; ENGINE ON at TIG (no ullage), then V06N63 (speed, altitude rate, altitude);
//! 4. the vertical rise until the altitude rate passes 40 ft/s (FLVR), then the ascent guidance
//!    to the injection altitude, 60,000 ft above the site (HINJECT), and the targets;
//! 5. ENGINE OFF when the time to go runs out.
//!
//! The guidance keeps the intent of Luminary's ascent guidance, not its scaling: each navigation
//! cycle it estimates the time to go T from the velocity to be gained and the rocket equation
//! (T = τ(1 − e^(−ΔV/vₑ)), τ = vₑ/a, the acceleration a measured by the accelerometers), then
//! solves radial and out-of-plane thrust accelerations of the form A + B·t that bring the altitude
//! and its rate, and the distance out of the target plane and its rate, to their targets at T, with
//! gravity less centrifugal acceleration held constant over T. What is left of the thrust is
//! horizontal. Under 4 s to go the cutoff is scheduled (as Luminary's waitlist ENGINOFF) and the
//! attitude is held.
//!
//! Simplifications: the target plane is the stable member's X–Z plane (the landing REFSMMAT has
//! downrange on +Z), in place of the CSM's orbit plane; the crossrange shown is the site's
//! distance from it; yaw and pitch after the vertical rise come from the first guidance solution.

use std::time::Duration;

use super::{APS_EXHAUST_VELOCITY, CYCLE, LANDING_SITE, Lgc, MU_MOON, POWERED_DEADBAND};
use crate::dsky::{Pair, Register};
use crate::io::{Engine, Sensors};
use crate::trig::atan2;

/// One foot, m.
const FT: f64 = 0.3048;
/// VINJNOM, the nominal horizontal velocity at injection, 5509.5 ft/s [SRC-01 `P12.agc`].
pub const VINJNOM: f64 = 5_509.5 * FT;
/// RDOTDNOM, the nominal radial velocity at injection, 19.5 ft/s [SRC-01 `P12.agc`].
pub const RDOTDNOM: f64 = 19.5 * FT;
/// HINJECT, the injection altitude: 60,000 ft (18,288 m) [SRC-01 `P70-P71.agc`].
pub const HINJECT: f64 = 18_288.0;
/// The altitude rate that ends the vertical rise, 40 ft/s [SRC-01 `ASCENT_GUIDANCE.agc` 40FPS].
pub const VERTICAL_RISE: f64 = 40.0 * FT;
/// (AT)A, the ascent stage's initial thrust acceleration the computer assumes, 3.2883 m/s²
/// [SRC-01 `CONTROLLED_CONSTANTS.agc`].
pub const INITIAL_ACCELERATION: f64 = 3.2883;
/// The time to go under which the cutoff is scheduled and the steering frozen, s.
pub const CUTOFF_LEAD: f64 = 4.0;
/// The DSKY blanks 35 s before ignition.
const BLANK: Duration = Duration::from_secs(35);
/// V06N74 from 30 s before ignition.
const COUNTDOWN: Duration = Duration::from_secs(30);
/// V99N74 from 5 s before ignition.
const V99: Duration = Duration::from_secs(5);
const SECOND: Duration = Duration::from_secs(1);

/// The insertion targets (N76) and the injection altitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AscentTargets {
    /// Horizontal velocity at insertion, m/s (N76 R1, ZDOTD).
    pub horizontal: f64,
    /// Radial velocity at insertion, m/s (N76 R2, RDOTD).
    pub radial: f64,
    /// The distance out of the target plane, m (N76 R3, XRANGE).
    pub crossrange: f64,
    /// Altitude at insertion above the site, m (HINJECT).
    pub altitude: f64,
}

impl Default for AscentTargets {
    /// Luminary099's nominal targets.
    fn default() -> Self {
        AscentTargets {
            horizontal: VINJNOM,
            radial: RDOTDNOM,
            crossrange: 0.0,
            altitude: HINJECT,
        }
    }
}

/// Where P12 is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AscentStage {
    /// V06N33 flashing.
    Tig,
    /// V06N76 flashing.
    Targets,
    /// Waiting for the ignition time.
    Countdown,
    /// V99N74: waiting for the go-ahead.
    Enable,
    /// The ascent engine burning.
    Burning,
    /// The engine cut off at insertion.
    Done,
}

/// P12 under way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ascent {
    /// Where it is.
    pub stage: AscentStage,
    /// The go-ahead given at V99.
    pub go: bool,
    /// When the engine lit.
    pub lit: Option<Duration>,
    /// In the vertical rise.
    pub vertical: bool,
    /// When the engine is to be cut off.
    pub cutoff_at: Option<Duration>,
    /// When it was.
    pub cut: Option<Duration>,
    /// The time to go, s, at the last guidance pass.
    pub time_to_go: f64,
    blanked: bool,
    next_display: Duration,
    engine_on_sent: bool,
}

/// Unit normal of the target plane: −Y (the X–Z plane, flown toward +Z).
const PLANE: [f64; 3] = [0.0, -1.0, 0.0];

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    a.map(|c| c * k)
}

/// 1 − e^(−x) for 0 ≤ x ≤ 2, from its series (exact operations only, constitution III).
pub fn one_minus_exp_neg(x: f64) -> f64 {
    let x = x.clamp(0.0, 2.0);
    let (mut term, mut sum) = (x, 0.0);
    for n in 1..=24 {
        sum += term;
        term *= -x / f64::from(n + 1);
    }
    sum
}

/// The guidance solution for one pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steering {
    /// The thrust direction, unit, stable-member axes.
    pub direction: [f64; 3],
    /// The time to go, s.
    pub time_to_go: f64,
}

/// Solves `A·T + B·T²/2 = dv` and `A·T²/2 + B·T³/6 = dx` for A, the acceleration now:
/// A = (6·dx − 2·dv·T) / T².
fn linear_law(dv: f64, dx: f64, t: f64) -> f64 {
    (6.0 * dx - 2.0 * dv * t) / (t * t)
}

/// One pass of the ascent guidance from `position` and `velocity` (m, m/s, stable-member axes),
/// the thrust acceleration `acceleration` (m/s²) and the previous time to go `guess` (s), to
/// `targets` above a site at `site_radius` m.
pub fn steer(
    position: [f64; 3],
    velocity: [f64; 3],
    acceleration: f64,
    guess: f64,
    targets: &AscentTargets,
    site_radius: f64,
) -> Steering {
    let r = norm(position);
    let ur = scale(position, 1.0 / r);
    let n = PLANE;
    let uh = cross(n, ur);
    let uh = scale(uh, 1.0 / norm(uh));
    let (rdot, vh, y, ydot) = (
        dot(velocity, ur),
        dot(velocity, uh),
        dot(position, n),
        dot(velocity, n),
    );
    let geff = MU_MOON / (r * r) - vh * vh / r;
    let at = acceleration.max(0.1);
    let ve = APS_EXHAUST_VELOCITY;
    let tau = ve / at;
    let mut t = guess.max(1.0);
    for _ in 0..4 {
        let dh = targets.horizontal - vh;
        let dr = targets.radial - rdot + geff * t;
        let dy = -ydot;
        let dv = (dh * dh + dr * dr + dy * dy).sqrt();
        t = (tau * one_minus_exp_neg(dv / ve)).max(0.0);
    }
    let tt = t.max(CUTOFF_LEAD);
    let r_target = site_radius + targets.altitude;
    let a_r = linear_law(
        targets.radial - rdot + geff * tt,
        r_target - r - rdot * tt + geff * tt * tt / 2.0,
        tt,
    );
    let a_y = linear_law(-ydot, targets.crossrange - y - ydot * tt, tt);
    let side = (a_r * a_r + a_y * a_y).sqrt();
    let limit = 0.9 * at;
    let k = if side > limit { limit / side } else { 1.0 };
    let (a_r, a_y) = (a_r * k, a_y * k);
    let a_h = (at * at - a_r * a_r - a_y * a_y).max(0.0).sqrt();
    let direction = [0, 1, 2].map(|i| a_r * ur[i] + a_h * uh[i] + a_y * n[i]);
    let d = norm(direction);
    Steering {
        direction: scale(direction, 1.0 / d),
        time_to_go: t,
    }
}

/// Signed seconds from `b` to `a`.
fn seconds(a: Duration, b: Duration) -> f64 {
    if a >= b {
        (a - b).as_secs_f64()
    } else {
        -(b - a).as_secs_f64()
    }
}

impl Lgc {
    /// P12 asked for by V37: V06N33 flashes; `false` (refused) without a state vector or a mass.
    pub(crate) fn start_p12(&mut self) -> bool {
        if self.navigation.state_vector().is_none() || self.navigation.mass() <= 0.0 {
            return false;
        }
        if self.burn.is_some() {
            self.burn = None;
        }
        self.navigation.set_ascent(false);
        self.dap.set_deadband(POWERED_DEADBAND);
        self.ascent = Some(Ascent {
            stage: AscentStage::Tig,
            go: false,
            lit: None,
            vertical: true,
            cutoff_at: None,
            cut: None,
            time_to_go: 0.0,
            blanked: false,
            next_display: Duration::ZERO,
            engine_on_sent: false,
        });
        self.ascent_attitude_display();
        true
    }

    /// PRO in P12: on from V06N33 to V06N76, from V06N76 to the countdown, or the go-ahead at
    /// V99; `false` otherwise.
    pub(crate) fn p12_proceed(&mut self) -> bool {
        // PRO during a load ends the load (as V33), not a program step.
        if self.loading() {
            return false;
        }
        let Some(mut ascent) = self.ascent else {
            return false;
        };
        let done = match ascent.stage {
            AscentStage::Tig => {
                // P12LMB: the nominal targets, the crew loads the PAD's over them.
                self.ascent_targets = AscentTargets::default();
                ascent.stage = AscentStage::Targets;
                self.ascent = Some(ascent);
                self.request_display(6, 76);
                self.display.flashing = true;
                return true;
            }
            AscentStage::Targets => {
                ascent.stage = AscentStage::Countdown;
                self.display.flashing = false;
                self.take_dsky();
                true
            }
            AscentStage::Enable if !ascent.go => {
                ascent.go = true;
                self.display.flashing = false;
                self.display.verb = Pair::number(6).unwrap_or(Pair::BLANK);
                true
            }
            _ => false,
        };
        self.ascent = Some(ascent);
        done
    }

    /// Yaw and pitch after the vertical rise (N74) from a guidance solution at the site.
    fn ascent_attitude_display(&mut self) {
        let Some(state) = self.navigation.state_vector() else {
            return;
        };
        let s = steer(
            state.position,
            [0.0; 3],
            INITIAL_ACCELERATION,
            400.0,
            &self.ascent_targets,
            norm(LANDING_SITE),
        );
        let ur = scale(state.position, 1.0 / norm(state.position));
        let up = dot(s.direction, ur);
        let along = (1.0 - up * up).max(0.0).sqrt();
        // PITCH: the angle from the local vertical, negated (DCOMP), on 360°.
        let angle = atan2(along, up).to_degrees();
        self.guidance.pitch = 360.0 - angle;
        self.guidance.yaw = 0.0;
    }

    /// One step of P12: the countdown, the ignition, a guidance pass on each navigation cycle
    /// (`cycled`) and the cutoff. Returns the engine command.
    pub(crate) fn ascent_step(&mut self, cycled: bool, _sensors: &Sensors) -> Engine {
        let Some(mut ascent) = self.ascent else {
            return Engine::NoCommand;
        };
        if self.program != 12 {
            self.ascent = None;
            return Engine::Off;
        }
        let now = self.clock;
        let tig = self.tig;
        self.guidance.time_from_ignition = seconds(now, tig);
        let mut engine = Engine::NoCommand;
        match ascent.stage {
            // GOFLASH: after the crew's own display or load, the flashing request comes back.
            AscentStage::Tig | AscentStage::Targets => {
                if self.keyboard_idle() && !self.display.flashing {
                    self.take_dsky();
                    let noun = if ascent.stage == AscentStage::Tig {
                        33
                    } else {
                        76
                    };
                    self.request_display(6, noun);
                    self.display.flashing = true;
                }
            }
            AscentStage::Countdown => {
                if now + V99 >= tig {
                    ascent.stage = AscentStage::Enable;
                    ascent.next_display = now;
                } else if now + COUNTDOWN >= tig {
                    if now >= ascent.next_display {
                        self.request_display(6, 74);
                        ascent.next_display = now + SECOND;
                    }
                } else if now + BLANK >= tig && !ascent.blanked {
                    ascent.blanked = true;
                    self.display.verb = Pair::BLANK;
                    self.display.noun = Pair::BLANK;
                    self.display.r = [Register::BLANK; 3];
                }
            }
            AscentStage::Enable => {
                if ascent.go && now >= tig {
                    // P12IGN: ascent guidance connected, the ascent configuration.
                    ascent.stage = AscentStage::Burning;
                    ascent.lit = Some(now);
                    self.navigation.set_ascent(true);
                    self.dap.set_ascent();
                    if let Some(state) = self.navigation.state_vector() {
                        self.dap.point(state.position);
                    }
                    self.request_display(6, 63);
                    engine = Engine::On;
                    ascent.engine_on_sent = true;
                } else if now >= ascent.next_display {
                    self.show(6, 74);
                    self.display.verb = Pair::number(99).unwrap_or(Pair::BLANK);
                    self.display.noun = Pair::number(74).unwrap_or(Pair::BLANK);
                    self.display.flashing = !ascent.go;
                    ascent.next_display = now + SECOND;
                }
            }
            AscentStage::Burning => {
                if let Some(at) = ascent.cutoff_at
                    && now >= at
                {
                    ascent.stage = AscentStage::Done;
                    ascent.cut = Some(now);
                    ascent.time_to_go = 0.0;
                    self.guidance.time_to_go = 0.0;
                    self.dap.hold();
                    engine = Engine::Off;
                } else if cycled {
                    self.ascent_pass(&mut ascent);
                }
            }
            AscentStage::Done => {}
        }
        self.ascent = Some(ascent);
        engine
    }

    /// A guidance pass on a navigation cycle, and the N63 display.
    fn ascent_pass(&mut self, ascent: &mut Ascent) {
        let Some(state) = self.navigation.state_vector() else {
            return;
        };
        let site = norm(LANDING_SITE);
        let r = norm(state.position);
        let ur = scale(state.position, 1.0 / r);
        let rdot = dot(state.velocity, ur);
        self.guidance.speed = norm(state.velocity);
        self.guidance.altitude_rate = rdot;
        self.guidance.altitude = r - site;
        if self.display.noun.text() == "63" && !self.display.flashing {
            self.show(6, 63);
        }
        let acceleration = self.navigation.delta_v() / CYCLE.as_secs_f64();
        if ascent.vertical {
            if rdot > VERTICAL_RISE {
                ascent.vertical = false;
            } else {
                self.dap.point(state.position);
                return;
            }
        }
        if ascent.cutoff_at.is_some() {
            return;
        }
        let s = steer(
            state.position,
            state.velocity,
            acceleration,
            if ascent.time_to_go > 0.0 {
                ascent.time_to_go
            } else {
                400.0
            },
            &self.ascent_targets,
            site,
        );
        ascent.time_to_go = s.time_to_go;
        self.guidance.time_to_go = s.time_to_go;
        if s.time_to_go < CUTOFF_LEAD {
            let millis = (s.time_to_go * 1000.0).round().max(0.0) as u64;
            ascent.cutoff_at = Some(state.epoch + Duration::from_millis(millis));
            self.dap.hold();
        } else {
            self.dap.point(s.direction);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Agc;
    use crate::io::Sensors;
    use crate::simplified::StateVector;
    use crate::simplified::pinball::tests::keys;

    const STEP: Duration = Duration::from_millis(20);
    const LB: f64 = 0.453_592_37;

    /// A computer on the surface at the site, four minutes before TIG, the ascent stage's mass.
    fn on_the_pad() -> Lgc {
        let mut lgc = Lgc::new();
        lgc.clock = Duration::from_secs(1_000);
        lgc.tig = lgc.clock + Duration::from_secs(240);
        lgc.navigation.load(StateVector {
            position: LANDING_SITE,
            velocity: [0.0; 3],
            epoch: lgc.clock,
        });
        lgc.navigation.set_mass(10_776.6 * LB);
        lgc
    }

    fn vn(lgc: &Lgc) -> (String, String) {
        (lgc.display().verb.text(), lgc.display().noun.text())
    }

    fn until(lgc: &mut Lgc, t: Duration) -> Engine {
        let mut last = Engine::NoCommand;
        while lgc.clock < t {
            let c = lgc.step(STEP, &Sensors::default());
            if c.engine != Engine::NoCommand {
                last = c.engine;
            }
        }
        last
    }

    #[test]
    fn the_series_is_the_exponential() {
        for (x, e) in [
            (0.0, 0.0),
            (0.5, 0.393_469_340_287_366_6),
            (1.0, 0.632_120_558_828_557_7),
        ] {
            assert!((one_minus_exp_neg(x) - e).abs() < 1e-15, "{x}");
        }
    }

    #[test]
    fn p12_needs_a_state_vector_and_a_mass() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V37E12E");
        assert_ne!(lgc.program, 12);
        assert!(lgc.ascent.is_none());
    }

    #[test]
    fn the_displays_and_the_ignition() {
        let mut lgc = on_the_pad();
        let tig = lgc.tig;
        keys(&mut lgc, "V37E12E");
        assert_eq!(lgc.program, 12);
        assert_eq!(vn(&lgc), ("06".into(), "33".into()));
        assert!(lgc.display().flashing);
        assert_eq!(lgc.display().r[0].text(), "+00000");
        // Load the PAD's targets at the flashing N76, as the crew did.
        keys(&mut lgc, "P");
        assert_eq!(vn(&lgc), ("06".into(), "76".into()));
        assert!(lgc.display().flashing);
        assert_eq!(lgc.display().r[0].text(), "+55095");
        keys(&mut lgc, "V25N76E+55349E+00322E+00000E");
        assert!((lgc.ascent_targets.horizontal / FT - 5_534.9).abs() < 1e-6);
        assert!((lgc.ascent_targets.radial / FT - 32.2).abs() < 1e-6);
        keys(&mut lgc, "V06N76E");
        keys(&mut lgc, "P");
        // The targets checked on a crew display, PRO goes on to the countdown.
        assert_eq!(lgc.ascent.unwrap().stage, AscentStage::Countdown);
        until(&mut lgc, tig - BLANK + STEP);
        assert_eq!(vn(&lgc), ("  ".into(), "  ".into()));
        until(&mut lgc, tig - COUNTDOWN + STEP);
        assert_eq!(vn(&lgc), ("06".into(), "74".into()));
        assert!(lgc.guidance.pitch > 270.0 && lgc.guidance.pitch < 360.0);
        until(&mut lgc, tig - V99 + STEP);
        assert_eq!(vn(&lgc), ("99".into(), "74".into()));
        assert!(lgc.display().flashing);
        keys(&mut lgc, "P");
        assert!(!lgc.display().flashing);
        assert_eq!(until(&mut lgc, tig - STEP), Engine::NoCommand);
        assert_eq!(until(&mut lgc, tig + STEP), Engine::On);
        let a = lgc.ascent.unwrap();
        assert_eq!(a.stage, AscentStage::Burning);
        assert!(a.vertical);
        assert_eq!(vn(&lgc), ("06".into(), "63".into()));
        // The vertical rise points the thrust axis up.
        let goal = lgc.dap.goal().unwrap();
        assert!((goal[0] - 1.0).abs() < 1e-9, "{goal:?}");
    }

    #[test]
    fn another_program_ends_p12() {
        let mut lgc = on_the_pad();
        keys(&mut lgc, "V37E12E");
        keys(&mut lgc, "V37E00E");
        lgc.step(STEP, &Sensors::default());
        assert!(lgc.ascent.is_none());
    }

    /// The guidance flown on a point mass: from the end of the vertical rise to cutoff.
    #[test]
    fn the_guidance_reaches_the_targets() {
        let targets = AscentTargets {
            horizontal: 5_534.9 * FT,
            radial: 32.2 * FT,
            ..AscentTargets::default()
        };
        let site = norm(LANDING_SITE);
        let thrust = 3_464.0 * 4.448_221_615_260_5;
        let ve = 309.4 * 9.806_65;
        let mut mass = 10_776.6 * LB;
        let mut p = [site + 60.0, 0.0, 0.0];
        let mut v = [VERTICAL_RISE + 0.5, 0.0, 0.0];
        let mut dir = [1.0, 0.0, 0.0];
        let mut tgo = 400.0;
        let dt: f64 = 0.02;
        let mut t = 0.0;
        let mut cutoff = None;
        while cutoff.is_none_or(|c| t < c) {
            if ((t / dt).round() as u64).is_multiple_of(100) {
                let s = steer(p, v, thrust / mass, tgo, &targets, site);
                tgo = s.time_to_go;
                if tgo < CUTOFF_LEAD && cutoff.is_none() {
                    cutoff = Some(t + tgo);
                } else if cutoff.is_none() {
                    dir = s.direction;
                }
            }
            let r = norm(p);
            let g = scale(p, -MU_MOON / (r * r * r));
            let a = [0, 1, 2].map(|i| dir[i] * thrust / mass + g[i]);
            v = [0, 1, 2].map(|i| v[i] + a[i] * dt);
            p = [0, 1, 2].map(|i| p[i] + v[i] * dt);
            mass -= thrust / ve * dt;
            t += dt;
            assert!(t < 600.0, "no cutoff");
        }
        let r = norm(p);
        let ur = scale(p, 1.0 / r);
        let altitude = (r - site) / FT;
        let radial = dot(v, ur) / FT;
        let horizontal = (dot(v, v) - dot(v, ur).powi(2)).sqrt() / FT;
        assert!((altitude - 60_000.0).abs() < 1_500.0, "{altitude}");
        assert!((radial - 32.2).abs() < 5.0, "{radial}");
        assert!((horizontal - 5_534.9).abs() < 10.0, "{horizontal}");
        assert!((t - 425.0).abs() < 20.0, "{t}");
        assert!(p[1].abs() < 100.0, "in plane: {}", p[1]);
    }
}
