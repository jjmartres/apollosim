//! P30 and P40 (APS-123): an external ΔV maneuver loaded by the crew and flown with the descent
//! engine, as Apollo 11 flew DOI behind the Moon.
//!
//! P30 (EXTERNAL DELTA V) takes the PAD: V06N33 the time of ignition, V06N81 the velocity change
//! in local vertical axes at TIG, then V06N42 shows the orbit the maneuver gives (apolune,
//! perilune, ΔV) [SRC-01 `P30-P37.agc`]. P40 (DPS THRUSTING) flies it: V50N18 the burn attitude
//! (+X, the thrust axis, along the ΔV) that the autopilot turns to on PRO, the DSKY blanked from
//! TIG−35 s, V06N40 from TIG−30 s (time from ignition, VG, ΔV measured), ullage from TIG−7.6 s,
//! V99N40 at TIG−5 s for the crew's go-ahead, ignition at the minimum throttle (the crew raises
//! it by hand), VG reduced by the sensed velocity change with the thrust held along it, cutoff
//! once VG is spent, then V16N85 (VG in body axes) for the crew to trim the residuals with the
//! RCS; PRO ends in P00 [SRC-01 `P40-P47.agc`, `BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc`].

use std::time::Duration;

use super::Lgc;
use super::burnbaby::BurnCommands;
use super::conic::{Conic, Vector, add, apsides, dot, kepler, local_vertical, norm, scale, sub};
use super::dap::{POWERED_DEADBAND, WIDE_DEADBAND};
use super::landing::MIN_THROTTLE;
use super::navigation::PULSE;
#[cfg(test)]
use super::navigation::body_to_stable;
use super::rendezvous::{LANDING_SITE_RADIUS, gimbal_angles};
use crate::dsky::{Pair, Register};
use crate::io::{Engine, Sensors};

/// The DSKY goes blank this long before TIG.
const BLANK: Duration = Duration::from_secs(35);
/// V06N40 from this long before TIG.
const COUNTDOWN: Duration = Duration::from_secs(30);
/// The ullage jets fire from this long before TIG.
const ULLAGE: Duration = Duration::from_millis(7_600);
/// V99 flashes this long before TIG.
const V99: Duration = Duration::from_secs(5);
/// The ullage jets stop this long after ignition.
const ULLAGE_OFF: Duration = Duration::from_millis(500);
/// The thrust axis is steered along VG until VG is this small, m/s; then held.
const STEER_DOWN_TO: f64 = 1.0;
/// The turn to the burn attitude is done within the deadband and this angle, rad.
const TURN_DONE: f64 = 1.0 * std::f64::consts::PI / 180.0;
/// The engine's shutdown delay the cutoff anticipates, s: the valves close after the response lag
/// and the thrust decays [SRC-17].
const CUTOFF_LEAD: f64 = 0.25;

/// Where P30 or P40 stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// Neither program runs.
    #[default]
    Idle,
    /// P30: V06N33 flashing, the time of ignition.
    Tig,
    /// P30: V06N81 flashing, the velocity change.
    DeltaV,
    /// P30: V06N42 flashing, the orbit after the maneuver.
    Apsides,
    /// P40: V50N18 flashing, the burn attitude.
    Attitude,
    /// P40: the autopilot turning to the burn attitude.
    Turning,
    /// P40: waiting for TIG, blank then V06N40.
    Countdown,
    /// P40: V99N40 until the crew's PRO and TIG.
    Enable,
    /// P40: the descent engine burning.
    Burning,
    /// P40: V16N85 flashing, the residuals to trim.
    Trim,
}

/// The external ΔV maneuver and its burn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct External {
    /// Where the programs stand.
    pub stage: Stage,
    /// The velocity change in local vertical axes at TIG, m/s (N81: forward, −normal, down).
    pub dv_lv: Vector,
    /// The velocity change in stable-member axes, once P30 has taken it (zero before).
    pub delta_v: Vector,
    /// The orbit after the maneuver, apolune and perilune heights above the landing site radius,
    /// m (N42 R1 and R2).
    pub apsides: (f64, f64),
    /// The velocity still to be gained, stable-member axes, m/s.
    pub vg: Vector,
    /// The burn attitude's gimbal angles (outer, inner, middle), rad (N18).
    pub ball: [f64; 3],
    /// The crew's go-ahead at V99.
    pub go: bool,
    /// Ignition, computer clock.
    pub lit: Option<Duration>,
    /// Cutoff, computer clock.
    pub cut: Option<Duration>,
    /// The DSKY blanked before the countdown.
    pub blanked: bool,
    /// The next countdown display refresh.
    next_display: Duration,
}

impl External {
    /// Whether a maneuver has been taken by P30.
    pub fn planned(&self) -> bool {
        norm(self.delta_v) > 0.0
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

/// `v`, local vertical axes (forward, −normal, down) of `state`, in stable-member axes.
pub fn from_lv(v: Vector, state: Conic) -> Vector {
    let (up, forward, normal) = local_vertical(state);
    add(
        add(scale(forward, v[0]), scale(normal, -v[1])),
        scale(up, -v[2]),
    )
}

/// The body-to-stable attitude with +X along `thrust` and +Z (the window) as near `window` as
/// allowed.
fn thrust_attitude(thrust: Vector, window: Vector) -> [[f64; 3]; 3] {
    let x = scale(thrust, 1.0 / norm(thrust));
    let mut z = sub(window, scale(x, dot(window, x)));
    if norm(z) < 1e-6 {
        z = sub([0.0, 0.0, 1.0], scale(x, x[2]));
    }
    let z = scale(z, 1.0 / norm(z));
    let y = [
        z[1] * x[2] - z[2] * x[1],
        z[2] * x[0] - z[0] * x[2],
        z[0] * x[1] - z[1] * x[0],
    ];
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

fn angle(a: Vector, b: Vector) -> f64 {
    let c = dot(a, b) / (norm(a) * norm(b));
    c.clamp(-1.0, 1.0).acos()
}

impl Lgc {
    /// The state vector carried to TIG, if there is one.
    fn at_tig(&self) -> Option<Conic> {
        let s = self.navigation.state_vector()?;
        Some(kepler(
            Conic {
                position: s.position,
                velocity: s.velocity,
            },
            seconds(self.tig, s.epoch),
        ))
    }

    /// P30 asked for by V37: V06N33 flashes; refused without a state vector.
    pub(crate) fn start_p30(&mut self) -> bool {
        if self.navigation.state_vector().is_none() {
            return false;
        }
        self.external.stage = Stage::Tig;
        true
    }

    /// P40 asked for by V37: V50N18 flashes; refused without a maneuver from P30, a state vector
    /// or a mass.
    pub(crate) fn start_p40(&mut self) -> bool {
        if !self.external.planned() || self.navigation.mass() <= 0.0 {
            return false;
        }
        let Some(at_tig) = self.at_tig() else {
            return false;
        };
        let x = self.external;
        let attitude = thrust_attitude(x.delta_v, scale(at_tig.position, -1.0));
        self.external = External {
            stage: Stage::Attitude,
            vg: x.delta_v,
            ball: gimbal_angles(&attitude),
            ..x
        };
        true
    }

    /// The first display of P30 or P40, once V37 has shown the program.
    pub(crate) fn external_first_display(&mut self) {
        match self.external.stage {
            Stage::Tig => self.flash_external(6, 33),
            Stage::Attitude => self.flash_external(50, 18),
            _ => {}
        }
    }

    fn flash_external(&mut self, verb: u8, noun: u8) {
        self.take_dsky();
        let shown = if verb == 50 { 6 } else { verb };
        self.request_display(shown, noun);
        if verb == 50 {
            self.display.verb = Pair::number(50).unwrap_or(Pair::BLANK);
        }
        self.display.flashing = true;
    }

    /// PRO in P30 or P40; `false` when neither waits for it.
    pub(crate) fn external_proceed(&mut self) -> bool {
        if self.loading() || !matches!(self.program, 30 | 40) {
            return false;
        }
        match self.external.stage {
            Stage::Tig => {
                self.external.stage = Stage::DeltaV;
                self.flash_external(6, 81);
            }
            Stage::DeltaV => {
                let Some(at_tig) = self.at_tig() else {
                    return false;
                };
                let dv = from_lv(self.external.dv_lv, at_tig);
                let (ha, hp) = apsides(Conic {
                    position: at_tig.position,
                    velocity: add(at_tig.velocity, dv),
                });
                self.external.delta_v = dv;
                self.external.apsides = (ha - LANDING_SITE_RADIUS, hp - LANDING_SITE_RADIUS);
                self.external.stage = Stage::Apsides;
                self.flash_external(6, 42);
            }
            Stage::Apsides => {
                // P30's end, as Luminary's: V37 flashing for the next program.
                self.external.stage = Stage::Idle;
                self.flash_v37();
            }
            Stage::Attitude => {
                self.external.stage = Stage::Turning;
                self.display.flashing = false;
                self.take_dsky();
                self.request_display(6, 18);
                self.dap.set_deadband(POWERED_DEADBAND);
                if let Some(at_tig) = self.at_tig() {
                    self.dap.point(self.external.delta_v);
                    self.dap.turn_window(scale(at_tig.position, -1.0));
                }
            }
            Stage::Enable if !self.external.go => {
                self.external.go = true;
                self.display.flashing = false;
                self.display.verb = Pair::number(6).unwrap_or(Pair::BLANK);
            }
            Stage::Trim => {
                self.external = External::default();
                self.display.flashing = false;
                self.dap.set_deadband(WIDE_DEADBAND);
                self.external_to_p00();
            }
            _ => return false,
        }
        true
    }

    /// ENTER at P40's V50N18 (R60): the attitude accepted, on to the countdown; `false`
    /// otherwise.
    pub(crate) fn external_enter(&mut self) -> bool {
        if self.program != 40 || self.external.stage != Stage::Attitude {
            return false;
        }
        self.external.stage = Stage::Countdown;
        self.display.flashing = false;
        self.take_dsky();
        self.request_display(6, 18);
        true
    }

    /// V34 in P40 before ignition, or at the trim: the burn called off, P00.
    pub(crate) fn external_terminate(&mut self) -> bool {
        if self.program != 40 || self.external.stage == Stage::Burning {
            return false;
        }
        let planned = self.external;
        self.external = External {
            stage: Stage::Idle,
            dv_lv: planned.dv_lv,
            delta_v: planned.delta_v,
            apsides: planned.apsides,
            ..External::default()
        };
        self.display.flashing = false;
        self.dap.set_deadband(WIDE_DEADBAND);
        self.external_to_p00();
        true
    }

    fn external_to_p00(&mut self) {
        self.program = 0;
        self.display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
        self.dap.hold();
        self.take_dsky();
        self.request_display(6, 36);
        self.stop_monitor();
        self.display.verb = Pair::BLANK;
        self.display.noun = Pair::BLANK;
        self.display.r = [Register::BLANK; 3];
    }

    /// One step of P40: the turn, the countdown, the burn and its cutoff, the residuals. Called
    /// every step; the engine and ullage commands for the step.
    pub(crate) fn p40_step(
        &mut self,
        dt: Duration,
        cycled: bool,
        sensors: &Sensors,
    ) -> BurnCommands {
        let idle = BurnCommands {
            engine: Engine::NoCommand,
            thrust: 0.0,
            ullage: false,
            position2: false,
        };
        // GOFLASH: after the crew's own display or load, the flashing request comes back.
        if let Some((verb, noun)) = self.external_awaited()
            && self.keyboard_idle()
            && !self.display.flashing
            && !self.monitoring()
        {
            self.flash_external(verb, noun);
        }
        if self.program == 30 {
            return idle;
        }
        if self.program != 40 {
            if matches!(
                self.external.stage,
                Stage::Attitude | Stage::Turning | Stage::Countdown | Stage::Enable | Stage::Trim
            ) {
                self.external.stage = Stage::Idle;
            }
            return idle;
        }
        let now = self.clock;
        let tig = self.tig;
        // The velocity sensed this step, stable-member axes (the PIPAs are on the platform).
        let sensed = sensors.imu.pipa.map(|p| f64::from(p) * PULSE);
        let mut x = self.external;
        let mut commands = idle;
        match x.stage {
            Stage::Turning if cycled => {
                let thrust = [0, 1, 2].map(|i| self.navigation.body_to_stable()[i][0]);
                if angle(thrust, x.delta_v) < self.dap.deadband() + TURN_DONE {
                    // R60's end: V50N18 again; ENTER goes on, PRO turns again.
                    x.stage = Stage::Attitude;
                    self.external = x;
                    self.flash_external(50, 18);
                    return idle;
                }
            }
            Stage::Countdown | Stage::Enable => {
                if x.stage == Stage::Countdown {
                    if now + V99 >= tig {
                        x.stage = Stage::Enable;
                        x.next_display = now;
                    } else if now + COUNTDOWN >= tig {
                        if x.blanked || now >= x.next_display {
                            x.blanked = false;
                            self.external = x;
                            self.take_dsky();
                            self.request_display(6, 40);
                            x.next_display = now + Duration::from_secs(1);
                        }
                    } else if now + BLANK >= tig && !x.blanked {
                        x.blanked = true;
                        self.stop_monitor();
                        self.display.verb = Pair::BLANK;
                        self.display.noun = Pair::BLANK;
                        self.display.r = [Register::BLANK; 3];
                    }
                }
                if x.stage == Stage::Enable {
                    if x.go && now >= tig {
                        x.stage = Stage::Burning;
                        x.lit = Some(now);
                        self.request_display(6, 40);
                    } else if now >= x.next_display {
                        self.external = x;
                        self.show(6, 40);
                        self.display.verb = Pair::number(99).unwrap_or(Pair::BLANK);
                        self.display.noun = Pair::number(40).unwrap_or(Pair::BLANK);
                        self.display.flashing = !x.go;
                        x.next_display = now + Duration::from_secs(1);
                    }
                }
                commands.ullage = now + ULLAGE >= tig;
                // Average-G from TIG−30 s: the ullage counts toward VG.
                if now + COUNTDOWN >= tig {
                    x.vg = sub(x.vg, sensed);
                }
            }
            Stage::Burning => {
                let lit = x.lit.unwrap_or(now);
                x.vg = sub(x.vg, sensed);
                // The acceleration of this step, to anticipate the shutdown.
                let accel = norm(sensed) / dt.as_secs_f64().max(1e-3);
                let along = dot(x.vg, x.delta_v) / norm(x.delta_v);
                if along <= accel * CUTOFF_LEAD && now > lit + ULLAGE_OFF {
                    x.stage = Stage::Trim;
                    x.cut = Some(now);
                    commands.engine = Engine::Off;
                    self.external = x;
                    self.dap.hold();
                    self.flash_external(16, 85);
                    return commands;
                }
                if cycled && norm(x.vg) > STEER_DOWN_TO {
                    self.dap.point(x.vg);
                }
                commands.engine = Engine::On;
                commands.thrust = MIN_THROTTLE;
                commands.ullage = now < lit + ULLAGE_OFF;
                if now >= x.next_display {
                    self.external = x;
                    if !self.monitoring() && self.keyboard_idle() {
                        self.show(6, 40);
                    }
                    x.next_display = now + Duration::from_secs(1);
                }
            }
            Stage::Trim => {
                // The RCS trims: VG follows the sensed velocity change.
                x.vg = sub(x.vg, sensed);
            }
            _ => {}
        }
        self.external = x;
        commands
    }

    /// The flashing display the stage waits on, if any.
    fn external_awaited(&self) -> Option<(u8, u8)> {
        if !matches!(self.program, 30 | 40) {
            return None;
        }
        match self.external.stage {
            Stage::Tig => Some((6, 33)),
            Stage::DeltaV => Some((6, 81)),
            Stage::Apsides => Some((6, 42)),
            Stage::Attitude => Some((50, 18)),
            Stage::Trim => Some((16, 85)),
            _ => None,
        }
    }

    /// VG in body axes (N85).
    pub(crate) fn external_vg_body(&self) -> Vector {
        let m = self.navigation.body_to_stable();
        [0, 1, 2].map(|k| dot([m[0][k], m[1][k], m[2][k]], self.external.vg))
    }

    /// N40's registers: time from ignition (s, negative before TIG), |VG|, ΔV measured (m/s).
    pub(crate) fn external_n40(&self) -> (f64, f64, f64) {
        (
            seconds(self.clock, self.tig),
            norm(self.external.vg),
            norm(sub(self.external.delta_v, self.external.vg)),
        )
    }
}

/// The gimbal angles of a CDU reading's attitude, for tests.
#[cfg(test)]
fn ball_of(cdu: &crate::io::Cdu) -> [f64; 3] {
    gimbal_angles(&body_to_stable(cdu))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Agc;
    use crate::simplified::StateVector;
    use crate::simplified::navigation::MU_MOON;
    use crate::simplified::pinball::tests::keys;

    const STEP: Duration = Duration::from_millis(20);

    /// A circular orbit 60 n.mi. up, in the X–Z plane, clock and epoch at `epoch`.
    fn orbit(epoch: Duration) -> Lgc {
        let r = LANDING_SITE_RADIUS + 60.0 * 1852.0;
        let v = (MU_MOON / r).sqrt();
        let mut lgc = Lgc::new();
        lgc.clock = epoch;
        lgc.navigation.set_mass(15_000.0);
        lgc.navigation.load(StateVector {
            position: [r, 0.0, 0.0],
            velocity: [0.0, 0.0, v],
            epoch,
        });
        lgc
    }

    #[test]
    fn p30_takes_the_pad_and_shows_the_orbit() {
        let mut lgc = orbit(Duration::from_secs(1_000));
        keys(&mut lgc, "V37E30E");
        assert_eq!(lgc.program, 30);
        assert_eq!(lgc.display().verb, Pair::number(6).unwrap());
        assert_eq!(lgc.display().noun, Pair::number(33).unwrap());
        assert!(lgc.display().flashing);
        // TIG 0:20:00, then N81 −75.8, 0, +9.8 ft/s.
        keys(&mut lgc, "V25E+00000E+00020E+00000E");
        keys(&mut lgc, "P");
        assert_eq!(lgc.tig, Duration::from_secs(1_200));
        assert_eq!(lgc.display().noun, Pair::number(81).unwrap());
        keys(&mut lgc, "V25E-00758E+00000E+00098E");
        keys(&mut lgc, "P");
        assert_eq!(lgc.display().noun, Pair::number(42).unwrap());
        let (ha, hp) = lgc.external.apsides;
        assert!((ha / 1852.0 - 60.0).abs() < 1.5, "{}", ha / 1852.0);
        assert!(hp / 1852.0 > 5.0 && hp / 1852.0 < 12.0, "{}", hp / 1852.0);
        // The velocity change's size is the PAD's.
        let dv = norm(lgc.external.delta_v) / 0.3048;
        assert!((dv - 76.4).abs() < 0.1, "{dv}");
        keys(&mut lgc, "P");
        assert_eq!(lgc.display().verb, Pair::number(37).unwrap());
        assert!(lgc.display().flashing);
        keys(&mut lgc, "00E");
        assert_eq!(lgc.program, 0);
        assert!(lgc.external.planned());
    }

    #[test]
    fn p40_needs_a_maneuver_from_p30() {
        let mut lgc = orbit(Duration::from_secs(1_000));
        keys(&mut lgc, "V37E40E");
        assert_ne!(lgc.program, 40);
    }

    #[test]
    fn p40_counts_down_ignites_on_pro_and_cuts_off_on_the_velocity() {
        let mut lgc = orbit(Duration::from_secs(1_000));
        keys(
            &mut lgc,
            "V37E30EV25E+00000E+00020E+00000EPV25E-00758E+00000E+00098EPP00E",
        );
        keys(&mut lgc, "V37E40E");
        assert_eq!(lgc.program, 40);
        assert_eq!(lgc.display().verb, Pair::number(50).unwrap());
        assert_eq!(lgc.display().noun, Pair::number(18).unwrap());
        let ball = lgc.external.ball;
        keys(&mut lgc, "P");
        assert_eq!(lgc.external.stage, Stage::Turning);
        // The IMU reads the burn attitude at once: the turn is done at the next cycle.
        let mut sensors = Sensors::default();
        sensors.imu.cdu.outer = ball[0];
        sensors.imu.cdu.inner = ball[1];
        sensors.imu.cdu.middle = ball[2];
        let back = ball_of(&sensors.imu.cdu);
        for k in 0..3 {
            assert!((back[k] - ball[k]).abs() < 1e-9);
        }
        let tig = lgc.tig;
        let mut saw_blank = false;
        let mut saw_ullage = false;
        let mut lit = None;
        let mut cut = None;
        let mut thrust_dv = 0.0;
        let mut carry = [0.0_f64; 3];
        while lgc.clock < tig + Duration::from_secs(60) {
            // The descent engine at 10%: about 0.7 m/s² on 15 t, sensed along +X.
            let firing = lit.is_some() && cut.is_none();
            if firing {
                let x = [0, 1, 2].map(|i| lgc.navigation.body_to_stable()[i][0]);
                let a = 4_670.0 * 2.25 / 15_000.0;
                let dv = a * STEP.as_secs_f64();
                thrust_dv += dv;
                // Whole pulses, the remainder carried.
                for k in 0..3 {
                    carry[k] += x[k] * dv / PULSE;
                    let n = carry[k].trunc();
                    carry[k] -= n;
                    sensors.imu.pipa[k] = n as i32;
                }
            } else {
                sensors.imu.pipa = [0; 3];
            }
            let c = lgc.step(STEP, &sensors);
            if lgc.display().verb == Pair::BLANK && lgc.clock + COUNTDOWN < tig {
                saw_blank = true;
            }
            saw_ullage |= c.jets.0 != 0 && lgc.clock < tig;
            // R60: the turn done, ENTER at the second V50N18.
            if lgc.external.stage == Stage::Attitude && lgc.display().flashing {
                keys(&mut lgc, "E");
            }
            if lgc.display().verb == Pair::number(99).unwrap() && lgc.display().flashing {
                keys(&mut lgc, "P");
            }
            if c.engine == Engine::On && lit.is_none() {
                lit = Some(lgc.clock);
                assert!((c.thrust - MIN_THROTTLE).abs() < 1e-9);
            }
            if c.engine == Engine::Off && cut.is_none() {
                cut = Some(lgc.clock);
            }
        }
        assert!(saw_blank && saw_ullage);
        let lit = lit.expect("ignition");
        assert!(
            lit >= tig && lit < tig + Duration::from_millis(100),
            "{lit:?}"
        );
        assert!(cut.is_some(), "cutoff");
        // The test's engine stops at once: short of the PAD by the cutoff's anticipation.
        let dv = thrust_dv / 0.3048;
        assert!((dv - 76.4).abs() < 1.0, "{dv}");
        assert_eq!(lgc.external.stage, Stage::Trim);
        assert_eq!(lgc.display().verb, Pair::number(16).unwrap());
        assert_eq!(lgc.display().noun, Pair::number(85).unwrap());
        keys(&mut lgc, "P");
        assert_eq!(lgc.program, 0);
    }
}
