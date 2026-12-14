//! P63 and the master ignition routine, BURNBABY [SRC-01 `THE_LUNAR_LANDING.agc`,
//! `BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc`], with the Apollo 11 load [SRC-26].
//!
//! V37E63E runs the ignition algorithm (IGNALG), shows V06N61 and has the autopilot turn the
//! thrust to the burn direction with the powered-flight deadband (P63SPOT2). Then, from the clock:
//!
//! - TIG−35 s: the DSKY is blanked for 5 s (average-G starts);
//! - TIG−30 s: V06N62, refreshed every second (CLOKTASK);
//! - TIG−7.6 s: ullage, the four +X jets (2, 6, 10, 14), 22.4 s after TIG−30 (P63TABLE);
//! - TIG−5 s: V99N62 flashing, "please enable engine";
//! - PRO at V99: ignition at TIG, or at once if TIG has passed; V34 instead ends in P00;
//! - ignition: ENGINE ON at minimum thrust; ullage off 0.5 s after; V06N63 from each guidance
//!   pass (P63DISPS);
//! - TIG + ZOOMTIME (nominal TIG): throttle up to the FTP and landing guidance starts (P63ZOOM).
//!
//! Simplifications: the burn attitude maneuver needs no crew V50N18 (the autopilot does it in
//! AUTO); the landing radar antenna position-1 check (alarm 500) is left out.

use std::time::Duration;

use super::Lgc;
use super::dap::POWERED_DEADBAND;
use super::landing::{
    FTP_COMMAND, Ignition, LANDING_SITE, Landing, MIN_THROTTLE, Phase, ZOOMTIME, ignition,
};
use crate::dsky::{Pair, Register};
use crate::io::{Engine, Jets};

/// The four +X jets the ullage fires [SRC-01 TYPEPOLY].
pub const ULLAGE_JETS: Jets = Jets(1 << 1 | 1 << 5 | 1 << 9 | 1 << 13);
/// When the DSKY blanks, before TIG.
const BLANK: Duration = Duration::from_secs(35);
/// When V06N62 comes up, before TIG.
const COUNTDOWN: Duration = Duration::from_secs(30);
/// When the ullage starts, before TIG: TIG−30 plus the 2240 cs of P63TABLE.
const ULLAGE: Duration = Duration::from_millis(7_600);
/// When V99 comes up, before TIG.
const V99: Duration = Duration::from_secs(5);
/// How long the ullage runs after light-up.
const ULLAGE_OFF: Duration = Duration::from_millis(500);
/// The countdown display refresh.
const SECOND: Duration = Duration::from_secs(1);

/// Where the ignition sequence is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// Counting down to V99.
    #[default]
    Countdown,
    /// V99 flashing, waiting for the crew or for TIG.
    Enable,
    /// The engine is lit.
    Burning,
}

/// A P63 burn: the ignition and the landing guidance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burn {
    /// The ignition algorithm's result.
    pub ignition: Ignition,
    /// The landing guidance, flying from TIG + ZOOMTIME.
    pub landing: Landing,
    /// Where the sequence is.
    pub stage: Stage,
    /// Whether the crew pressed PRO at V99.
    pub go: bool,
    /// When the engine lit.
    pub lit: Option<Duration>,
    /// Whether the throttle went up to the FTP.
    pub zoomed: bool,
    /// The thrust command, a fraction of rated thrust.
    pub thrust: f64,
    blanked: bool,
    next_display: Duration,
}

impl Burn {
    fn new(ignition: Ignition) -> Burn {
        Burn {
            ignition,
            landing: Landing {
                frame: Some(ignition.frame),
                ..Landing::default()
            },
            stage: Stage::Countdown,
            go: false,
            lit: None,
            zoomed: false,
            thrust: MIN_THROTTLE,
            blanked: false,
            next_display: Duration::ZERO,
        }
    }
}

/// What the burn commands this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BurnCommands {
    pub engine: Engine,
    pub thrust: f64,
    pub ullage: bool,
}

fn norm(a: [f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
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
    /// P63 asked for by V37: the ignition algorithm, the burn attitude; `false` (refused) without
    /// a state vector or a mass.
    pub(crate) fn start_p63(&mut self) -> bool {
        let mass = self.navigation.mass();
        let Some(state) = self.navigation.state_vector() else {
            return false;
        };
        if mass <= 0.0 {
            return false;
        }
        let Some(ign) = ignition(state, mass) else {
            return false;
        };
        self.dap.set_deadband(POWERED_DEADBAND);
        self.dap.point(ign.direction);
        let mut burn = Burn::new(ign);
        burn.landing.ttf = ign.ttf;
        self.guidance.time_to_go = ign.ttf.unwrap_or(0.0);
        self.guidance.crossrange = ign.crossrange;
        self.guidance.delta_v_total = 0.0;
        self.guidance.time_from_ignition = seconds(self.clock, ign.tig);
        self.burn = Some(burn);
        self.engine_off = false;
        true
    }

    /// PRO: the go-ahead at V99; `false` if not at V99.
    pub(crate) fn burn_proceed(&mut self) -> bool {
        match &mut self.burn {
            Some(burn) if burn.stage == Stage::Enable && !burn.go => {
                burn.go = true;
                self.display.flashing = false;
                self.display.verb = Pair::number(6).unwrap_or(Pair::BLANK);
                true
            }
            _ => false,
        }
    }

    /// V34 at V99: the burn is called off and the computer goes to P00; `false` if not at V99.
    pub(crate) fn burn_terminate(&mut self) -> bool {
        if !self
            .burn
            .is_some_and(|b| b.stage == Stage::Enable && b.lit.is_none())
        {
            return false;
        }
        self.end_burn();
        self.program = 0;
        self.display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
        self.display.flashing = false;
        true
    }

    fn end_burn(&mut self) {
        self.burn = None;
        self.engine_off = true;
        self.dap.hold();
    }

    /// One step of the burn: the countdown, the ignition and, on each navigation cycle
    /// (`cycled`), a guidance pass.
    pub(crate) fn burn_step(&mut self, cycled: bool) -> BurnCommands {
        let idle = BurnCommands {
            engine: Engine::NoCommand,
            thrust: 0.0,
            ullage: false,
        };
        if self.burn.is_some() && !matches!(self.program, 63 | 64) {
            self.end_burn();
        }
        let Some(mut burn) = self.burn else {
            let engine = if std::mem::take(&mut self.engine_off) {
                Engine::Off
            } else {
                Engine::NoCommand
            };
            return BurnCommands { engine, ..idle };
        };
        let now = self.clock;
        let tig = burn.ignition.tig;
        self.guidance.time_from_ignition = seconds(now, tig);
        if burn.lit.is_none() {
            self.countdown(&mut burn, now, tig);
        }
        if let Some(lit) = burn.lit {
            if cycled {
                self.guidance.delta_v_total += self.navigation.delta_v();
            }
            if !burn.zoomed && now >= tig + ZOOMTIME {
                burn.zoomed = true;
                burn.thrust = FTP_COMMAND;
            }
            if cycled {
                self.guide(&mut burn);
            }
            self.burn = Some(burn);
            return BurnCommands {
                engine: Engine::On,
                thrust: burn.thrust,
                ullage: now < lit + ULLAGE_OFF,
            };
        }
        self.burn = Some(burn);
        BurnCommands {
            ullage: now + ULLAGE >= tig,
            ..idle
        }
    }

    fn countdown(&mut self, burn: &mut Burn, now: Duration, tig: Duration) {
        if burn.stage == Stage::Countdown {
            if now + V99 >= tig {
                burn.stage = Stage::Enable;
                burn.next_display = now;
            } else if now + COUNTDOWN >= tig {
                if now >= burn.next_display {
                    self.request_display(6, 62);
                    burn.next_display = now + SECOND;
                }
            } else if now + BLANK >= tig && !burn.blanked {
                burn.blanked = true;
                self.display.verb = Pair::BLANK;
                self.display.noun = Pair::BLANK;
                self.display.r = [Register::BLANK; 3];
            }
        }
        if burn.stage == Stage::Enable {
            if burn.go && now >= tig {
                burn.stage = Stage::Burning;
                burn.lit = Some(now);
            } else if now >= burn.next_display {
                // V99N62, the registers refreshed each second; flashing until PRO.
                self.show(6, 62);
                self.display.verb = Pair::number(99).unwrap_or(Pair::BLANK);
                self.display.noun = Pair::number(62).unwrap_or(Pair::BLANK);
                self.display.flashing = !burn.go;
                burn.next_display = now + SECOND;
            }
        }
    }

    /// A guidance pass (from ZOOM) and the burn displays.
    fn guide(&mut self, burn: &mut Burn) {
        let Some(state) = self.navigation.state_vector() else {
            return;
        };
        if burn.zoomed {
            let mass = self.navigation.mass();
            if burn.landing.pass(&state, mass) && burn.landing.phase == Phase::Approach {
                self.program = 64;
                self.display.prog = Pair::number(64).unwrap_or(Pair::BLANK);
            }
            burn.thrust = burn.landing.throttle.command(burn.landing.fcomp);
            self.dap.point(burn.landing.afc);
            self.guidance.time_to_go = burn.landing.ttf.unwrap_or(0.0);
        }
        let r = state.position;
        let v = state.velocity;
        let rn = norm(r);
        let hdot = (r[0] * v[0] + r[1] * v[1] + r[2] * v[2]) / rn;
        let speed = norm(v);
        let g = &mut self.guidance;
        g.altitude = rn - norm(LANDING_SITE);
        g.altitude_rate = hdot;
        g.speed = speed;
        g.horizontal_velocity = (speed * speed - hdot * hdot).max(0.0).sqrt();
        g.slant_range = norm([
            r[0] - LANDING_SITE[0],
            r[1] - LANDING_SITE[1],
            r[2] - LANDING_SITE[2],
        ]);
        self.request_display(6, 63);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Agc;
    use crate::dsky::Light;
    use crate::io::{Commands, Sensors};
    use crate::simplified::landing::tests::pre_pdi;
    use crate::simplified::pinball::tests::keys;

    const STEP: Duration = Duration::from_millis(20);

    /// A computer 600 s of coasting before the perilune 480 km before the site, mass known.
    fn ready() -> Lgc {
        let mut lgc = Lgc::new();
        lgc.navigation.load(pre_pdi(480_000.0, 600));
        lgc.navigation.set_mass(15_100.0);
        lgc
    }

    /// Steps until the clock reaches `t`, returning the last commands.
    fn until(lgc: &mut Lgc, t: Duration) -> Commands {
        let mut c = Commands::default();
        while lgc.clock < t {
            c = lgc.step(STEP, &Sensors::default());
        }
        c
    }

    fn tig(lgc: &Lgc) -> Duration {
        lgc.burn.unwrap().ignition.tig
    }

    fn vn(lgc: &Lgc) -> (String, String) {
        (lgc.display().verb.text(), lgc.display().noun.text())
    }

    #[test]
    fn p63_needs_a_state_vector_and_a_mass() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V37E63E");
        assert!(lgc.display().light(Light::OprErr));
        assert_eq!((lgc.program, lgc.burn), (0, None));
        let mut lgc = ready();
        lgc.navigation.set_mass(0.0);
        keys(&mut lgc, "V37E63E");
        assert!(lgc.display().light(Light::OprErr) && lgc.burn.is_none());
        // P64 cannot be selected.
        let mut lgc = ready();
        keys(&mut lgc, "V37E64E");
        assert!(lgc.display().light(Light::OprErr) && lgc.program == 0);
    }

    #[test]
    fn the_ignition_sequence() {
        let mut lgc = ready();
        keys(&mut lgc, "V37E63E");
        assert_eq!(lgc.program, 63);
        assert_eq!(lgc.display().prog, Pair::number(63).unwrap());
        assert_eq!(vn(&lgc), ("06".into(), "61".into()));
        assert!(!lgc.display().light(Light::OprErr));
        assert_eq!(lgc.dap.goal(), Some(lgc.burn.unwrap().ignition.direction));
        assert_eq!(lgc.dap.deadband(), POWERED_DEADBAND);
        let tig = tig(&lgc);
        // N61: time from ignition counts up to TIG.
        assert!(lgc.guidance.time_from_ignition < -500.0);
        assert!(lgc.guidance.time_to_go < -400.0);
        // TIG−35: blank.
        let c = until(&mut lgc, tig - BLANK + STEP);
        assert_eq!(vn(&lgc), ("  ".into(), "  ".into()));
        assert_eq!(c.jets, Jets::NONE);
        // TIG−30: V06N62, refreshed each second.
        until(&mut lgc, tig - COUNTDOWN + STEP);
        assert_eq!(vn(&lgc), ("06".into(), "62".into()));
        let r2 = lgc.display().r[1].text();
        until(&mut lgc, tig - COUNTDOWN + SECOND + STEP);
        assert_ne!(lgc.display().r[1].text(), r2);
        // TIG−7.6: ullage.
        let c = until(&mut lgc, tig - ULLAGE + STEP);
        assert_eq!(c.jets, ULLAGE_JETS);
        assert_eq!(c.engine, Engine::NoCommand);
        // TIG−5: V99N62 flashing.
        until(&mut lgc, tig - V99 + STEP);
        assert_eq!(vn(&lgc), ("99".into(), "62".into()));
        assert!(lgc.display().flashing);
        keys(&mut lgc, "P");
        assert!(!lgc.display().flashing && lgc.burn.unwrap().go);
        // Ignition at TIG at minimum thrust, ullage on for 0.5 s more.
        let c = until(&mut lgc, tig - STEP);
        assert_eq!(c.engine, Engine::NoCommand);
        let c = until(&mut lgc, tig + STEP);
        assert_eq!(
            (c.engine, c.thrust, c.jets),
            (Engine::On, MIN_THROTTLE, ULLAGE_JETS)
        );
        let lit = lgc.burn.unwrap().lit.unwrap();
        assert!(lit >= tig && lit < tig + STEP + STEP);
        let c = until(&mut lgc, lit + ULLAGE_OFF + STEP);
        assert_eq!(c.jets, Jets::NONE);
        // V06N63 from the next navigation cycle; throttle-up at TIG + 26 s.
        until(&mut lgc, tig + Duration::from_secs(3));
        assert_eq!(vn(&lgc), ("06".into(), "63".into()));
        let c = until(&mut lgc, tig + ZOOMTIME - STEP);
        assert_eq!(c.thrust, MIN_THROTTLE);
        let c = until(&mut lgc, tig + ZOOMTIME + STEP);
        assert_eq!(c.thrust, FTP_COMMAND);
        assert_eq!(lgc.burn.unwrap().stage, Stage::Burning);
        // Guidance runs: a time to go and a direction (no thrust here: the guidance wants FTP).
        let c = until(&mut lgc, tig + ZOOMTIME + Duration::from_secs(3));
        let b = lgc.burn.unwrap();
        assert!(b.landing.ttf.unwrap() < -400.0, "{:?}", b.landing.ttf);
        assert_eq!(lgc.dap.goal().unwrap(), {
            let a = b.landing.afc;
            let n = norm(a);
            a.map(|x| x / n)
        });
        assert_eq!(c.thrust, FTP_COMMAND);
        assert!(lgc.guidance.time_from_ignition > 28.0);
        assert!(lgc.guidance.altitude > 10_000.0 && lgc.guidance.slant_range > 300_000.0);
        assert!(lgc.guidance.speed > 1_600.0 && lgc.guidance.horizontal_velocity > 1_600.0);
    }

    #[test]
    fn a_late_go_ahead_ignites_at_once() {
        let mut lgc = ready();
        keys(&mut lgc, "V37E63E");
        let tig = tig(&lgc);
        until(&mut lgc, tig + Duration::from_secs(3));
        assert!(lgc.burn.unwrap().lit.is_none() && lgc.display().flashing);
        keys(&mut lgc, "P");
        let c = until(&mut lgc, tig + Duration::from_secs(3) + STEP);
        assert_eq!(c.engine, Engine::On);
        assert_eq!(lgc.burn.unwrap().lit, Some(lgc.clock));
        // PRO again does nothing more.
        assert!(!lgc.burn_proceed());
    }

    #[test]
    fn v34_at_v99_ends_in_p00() {
        let mut lgc = ready();
        keys(&mut lgc, "V37E63E");
        let tig = tig(&lgc);
        // Not before V99.
        until(&mut lgc, tig - COUNTDOWN);
        assert!(!lgc.burn_terminate());
        until(&mut lgc, tig - V99 + STEP);
        keys(&mut lgc, "V34E");
        assert_eq!((lgc.program, lgc.burn), (0, None));
        assert_eq!(lgc.display().prog, Pair::number(0).unwrap());
        assert!(!lgc.display().flashing);
        let c = lgc.step(STEP, &Sensors::default());
        assert_eq!((c.engine, c.jets), (Engine::Off, Jets::NONE));
        let c = lgc.step(STEP, &Sensors::default());
        assert_eq!(c.engine, Engine::NoCommand);
    }

    #[test]
    fn another_program_ends_the_burn() {
        let mut lgc = ready();
        keys(&mut lgc, "V37E63E");
        let tig = tig(&lgc);
        until(&mut lgc, tig - V99 + STEP);
        keys(&mut lgc, "P");
        until(&mut lgc, tig + Duration::from_secs(1));
        keys(&mut lgc, "V37E00E");
        let c = lgc.step(STEP, &Sensors::default());
        assert_eq!((c.engine, lgc.burn), (Engine::Off, None));
        assert_eq!(lgc.dap.goal(), None);
        assert_eq!(seconds(Duration::ZERO, SECOND), -1.0);
    }
}
