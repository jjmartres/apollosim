//! The rendezvous programs (APS-103), as Luminary099 sequenced them for the crew [SRC-01
//! `P20-P25.agc`, `P32-P35_P72-P75.agc`, `P34-35_P74-75.agc`, `P40-P47.agc`]:
//!
//! - **P20**, rendezvous navigation: points the LM's +Z axis at the command module (V50N18 first
//!   when the line of sight is more than 15° away), designates the rendezvous radar, asks the crew
//!   to verify the lock-on (V50N72), then tracks (V16N54) and counts the marks. It keeps tracking
//!   in the background of P32–P35.
//! - **P32**, coelliptic sequence initiation: V06N11 (TCSI), V06N55 (NN, E), V06N37 (TTPI), then
//!   V06N75, V06N81, V06N82 and V16N45, twice (the second pass is the final one).
//! - **P33**, constant differential height: V06N13 (TCDH), V06N75, V06N81, V16N45 twice.
//! - **P34**, terminal phase initiation: V06N37, V06N55, the time found on the elevation angle
//!   shown again in V06N37, then V06N58, V06N81, V06N59, V16N45 twice.
//! - **P35**, the midcourse corrections: TIG fifteen minutes on, V06N81, V06N59, V16N45 twice.
//! - **P41**, RCS thrusting: V50N18 (PRO turns +Z along the burn, ENTER goes on), V16N85 (the
//!   velocity to be gained in body axes), blanked from TIG−35 s, flashing from TIG; the crew
//!   nulls it with the translation controller and ends with PRO.
//!
//! The sequence's solutions are two-body conics ([`super::conic`]): the CSI's horizontal ΔV found
//! by iteration so that, after a CDH half an orbit later that makes the orbit coelliptic with the
//! command module, the line of sight at TTPI is at the elevation angle E; CDH from the coelliptic
//! conditions (same apsides line, the radial rate scaled by (a/a')^3/2); TPI and the midcourses
//! from Lambert's problem to where the command module will be once it has moved 130°.
//!
//! Simplifications: the computer's state vectors are exact (the simulation's gravity is the
//! computer's), so the radar marks are counted but not incorporated; no V06N49. NN is taken as 1
//! (CDH half an orbit after CSI, Luminary's near-circular case); no plane change (the two orbits
//! are coplanar).

use std::f64::consts::PI;
use std::time::Duration;

use super::Lgc;
use super::conic::{
    Conic, Vector, add, apsides, central_angle, cross, dot, elevation, kepler, lambert,
    local_vertical, norm, period, scale, semi_major_axis, sub, unit,
};
use super::navigation::{MU_MOON, Matrix, StateVector};
use crate::dsky::{Pair, Register};
use crate::io::{RadarDrive, RendezvousRadar, Sensors};
use crate::trig::atan2;

/// The elevation angle of the line of sight at TPI that the crew loads in N55 by default, rad
/// (26.6° for the LM, SRC-01 `P34-35_P74-75.agc` and SRC-08 §5.7).
pub const ELEVATION: f64 = 26.6 * PI / 180.0;
/// The central angle the command module travels from TPI to intercept, rad (130°).
pub const CENTRAL_ANGLE: f64 = 130.0 * PI / 180.0;
/// The time from now to a midcourse correction's ignition in P35 (ATIGINC), 15 minutes.
pub const ATIGINC: Duration = Duration::from_secs(15 * 60);
/// R61: farther than this from +Z, the line of sight needs the crew's go-ahead (V50N18), rad.
pub const POINTING_LIMIT: f64 = 15.0 * PI / 180.0;
/// The interval between radar marks while tracking (about 30 s after an incorporated mark,
/// SRC-01 `P20-P25.agc` R65CNTR).
pub const MARK_INTERVAL: Duration = Duration::from_secs(30);
/// The antenna's rate limit, rad/s: ±384 error-counter pulses (about 10°/s).
pub const ANTENNA_RATE: f64 = 10.0 * PI / 180.0;
/// The designation gain: nulls about 0.7 of the error in 0.5 s, per second.
const DESIGNATE_GAIN: f64 = 1.4;
/// The DSKY blanks this long before TIG.
const BLANK: Duration = Duration::from_secs(35);
/// ... and comes back this long before TIG.
const UNBLANK: Duration = Duration::from_secs(30);
/// The landing site's radius, m (perilune heights in N58 are above it).
pub const LANDING_SITE_RADIUS: f64 = 1_735_016.737;
/// An attitude maneuver is done when within the deadband and this of its goal, rad.
const MANEUVER_DONE: f64 = 1.0 * PI / 180.0;
/// While tracking, the LM turns again once the line of sight is this far beyond the deadband
/// from +Z, rad (the radar's antenna follows in between).
const TRACKING_SLACK: f64 = 3.0 * PI / 180.0;

/// The command module's state vector, as uplinked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    /// Position and velocity at the epoch.
    pub conic: Conic,
    /// The computer-clock time at which it holds.
    pub epoch: Duration,
}

impl Target {
    /// The command module at clock time `t`.
    pub fn at(&self, t: Duration) -> Conic {
        kepler(self.conic, seconds(t, self.epoch))
    }
}

/// The sequence's inputs, as the crew loads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Targets {
    /// CSI time (N11).
    pub tcsi: Duration,
    /// CDH time (N13).
    pub tcdh: Duration,
    /// TPI time (N37).
    pub ttpi: Duration,
    /// The number of apsidal crossings from CSI to CDH (N55 R1).
    pub nn: u8,
    /// The elevation angle at TPI, rad (N55 R2).
    pub elevation: f64,
    /// The command module's central angle from TPI to intercept, rad (N55 R3).
    pub central_angle: f64,
}

impl Default for Targets {
    fn default() -> Self {
        Targets {
            tcsi: Duration::ZERO,
            tcdh: Duration::ZERO,
            ttpi: Duration::ZERO,
            nn: 1,
            elevation: ELEVATION,
            central_angle: CENTRAL_ANGLE,
        }
    }
}

/// What the targeting programs computed, in display units' physical counterparts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Solution {
    /// The burn in local vertical axes (N81): forward, −normal (right of the plane), down, m/s.
    pub dv_lv: Vector,
    /// CDH's burn in local vertical axes (N82), m/s.
    pub dv_cdh: Vector,
    /// The burn in line-of-sight axes (N59), m/s.
    pub dv_los: Vector,
    /// The differential height at CDH (N75 R1), m.
    pub diff_alt: f64,
    /// N75 R2 and R3, s (CSI to CDH and CDH to TPI in P32; TPI less CDH, TPI less TTPI in P33).
    pub times: [f64; 2],
    /// The perilune after TPI (N58 R1), m above the landing site's radius.
    pub post_tpi_perilune: f64,
    /// ΔV at TPI and at intercept (N58 R2, R3), m/s.
    pub dv_tpi: f64,
    /// ΔV at intercept, m/s.
    pub dv_tpf: f64,
    /// The middle gimbal angle at the burn attitude (N45 R3), rad; −0.01° on a non-final pass.
    pub mga: f64,
}

/// A burn handed to P41: its time and its velocity change, stable-member axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Maneuver {
    /// Time of ignition.
    pub tig: Duration,
    /// The velocity change, m/s.
    pub delta_v: Vector,
    /// Which program computed it (32 to 35).
    pub program: u8,
}

/// Where a rendezvous program is in its exchange with the crew.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// Nothing asked of the crew.
    #[default]
    Idle,
    /// V50N18 flashing: PRO to maneuver, ENTER to go on as is.
    Maneuver,
    /// V06N18 while the LM turns.
    Maneuvering,
    /// P20: the radar being designated.
    Designating,
    /// P20: V50N72 flashing, PRO once the lock-on is verified.
    VerifyLock,
    /// P20: tracking (V16N54).
    Tracking,
    /// A targeting program's flashing V06 display of the noun, waiting for PRO.
    Display(u8),
    /// V16N45 flashing; on the final pass when `true`.
    Final(bool),
    /// P41: V16N85 until TIG, then flashing; PRO ends the burn.
    Burn,
}

/// The rendezvous programs' state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rendezvous {
    /// The command module's state vector.
    pub target: Option<Target>,
    /// The sequence's inputs.
    pub targets: Targets,
    /// The last solution.
    pub solution: Solution,
    /// The burn handed to P41, if any.
    pub maneuver: Option<Maneuver>,
    /// The time at which TPI's (and the midcourses') intercept is aimed.
    pub intercept: Option<Duration>,
    /// Where the program is.
    pub stage: Stage,
    /// The displays still to come in the targeting program, in order.
    queue: Vec<Item>,
    /// P20 runs (in the foreground or behind P32–P35).
    pub tracking: bool,
    /// The radar has been locked on since designation.
    pub locked: bool,
    /// The number of radar marks (N45 R1).
    pub marks: u32,
    next_mark: Duration,
    /// The radar drive for this step.
    pub drive: RadarDrive,
    /// The radar's last reading.
    pub radar: RendezvousRadar,
    /// The ball angles shown in N18, rad (outer, inner, middle as roll, pitch, yaw).
    pub ball: [f64; 3],
    /// P41's display blanked (TIG−35 to TIG−30 s).
    blanked: bool,
    /// P41 has reached TIG (V16N85 flashing).
    at_tig: bool,
    /// The velocity to be gained in body axes (N85), m/s.
    pub vg_body: Vector,
    /// The LM at TIG as P41 found it, before any thrusting.
    planned: Option<Conic>,
}

/// One step of a targeting program's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Show(u8),
    Compute,
    TpiTime,
}

impl Lgc {
    /// Loads the command module's state vector (the uplink before the rendezvous).
    pub fn load_target(&mut self, position: Vector, velocity: Vector, epoch: Duration) {
        self.rendezvous.target = Some(Target {
            conic: Conic { position, velocity },
            epoch,
        });
    }

    /// The LM's state vector now as a conic, and the command module's, both at clock `t`.
    fn conics_at(&self, t: Duration) -> Option<(Conic, Conic)> {
        let lm = self.navigation.state_vector()?;
        let target = self.rendezvous.target?;
        let lm = kepler(
            Conic {
                position: lm.position,
                velocity: lm.velocity,
            },
            seconds(t, lm.epoch),
        );
        Some((lm, target.at(t)))
    }

    /// N54: the range and range rate (the radar's when it has good data, else the state
    /// vectors') and theta, the line of sight's elevation above the LM's local horizontal.
    pub(crate) fn rendezvous_range(&self) -> (f64, f64, f64) {
        let Some((lm, csm)) = self.conics_at(self.clock) else {
            return (0.0, 0.0, 0.0);
        };
        let los = sub(csm.position, lm.position);
        let theta = elevation(lm, csm.position);
        let radar = self.rendezvous.radar;
        if radar.data_good {
            return (radar.range, radar.range_rate, theta);
        }
        let rate = dot(sub(csm.velocity, lm.velocity), unit(los));
        (norm(los), rate, theta)
    }

    /// V37 to a rendezvous program: `false` (refused) when it cannot run.
    pub(crate) fn start_rendezvous(&mut self, program: u8) -> bool {
        if self.navigation.state_vector().is_none() || self.rendezvous.target.is_none() {
            return false;
        }
        let r = &mut self.rendezvous;
        r.queue.clear();
        r.blanked = false;
        r.at_tig = false;
        match program {
            20 => {
                r.tracking = true;
                r.locked = false;
                r.stage = Stage::Idle;
                self.p20_point(true);
            }
            32..=35 => {
                // P20FLGON: the background tracking comes back with the targeting programs.
                r.tracking = true;
                r.queue = match program {
                    32 => vec![
                        Item::Show(11),
                        Item::Show(55),
                        Item::Show(37),
                        Item::Compute,
                        Item::Show(75),
                        Item::Show(81),
                        Item::Show(82),
                    ],
                    33 => vec![
                        Item::Show(13),
                        Item::Compute,
                        Item::Show(75),
                        Item::Show(81),
                    ],
                    34 => vec![
                        Item::Show(37),
                        Item::Show(55),
                        Item::TpiTime,
                        Item::Show(37),
                        Item::Compute,
                        Item::Show(58),
                        Item::Show(81),
                        Item::Show(59),
                    ],
                    _ => vec![Item::Compute, Item::Show(81), Item::Show(59)],
                };
                if program == 34 && r.targets.ttpi == Duration::ZERO {
                    r.targets.ttpi = self.clock;
                }
                if program == 35 {
                    r.targets.ttpi = self.clock + ATIGINC;
                }
                r.stage = Stage::Idle;
            }
            41 => {
                if r.maneuver.is_none() {
                    return false;
                }
                // TRACKFLG off: no marks during the burn; the radar stays locked.
                r.stage = Stage::Maneuver;
                let tig = r.maneuver.map(|m| m.tig);
                self.rendezvous.planned = tig.and_then(|t| self.conics_at(t)).map(|(lm, _)| lm);
                self.burn_attitude_angles();
            }
            _ => return false,
        }
        true
    }

    /// The next step of a targeting program's script, after PRO or at its start.
    fn advance_queue(&mut self, program: u8) {
        loop {
            let Some(item) =
                (!self.rendezvous.queue.is_empty()).then(|| self.rendezvous.queue.remove(0))
            else {
                self.rendezvous.stage = Stage::Final(false);
                self.compute(program, false);
                self.flash(16, 45);
                return;
            };
            match item {
                Item::Show(noun) => {
                    self.rendezvous.stage = Stage::Display(noun);
                    self.flash(6, noun);
                    return;
                }
                Item::Compute => self.compute(program, false),
                Item::TpiTime => self.tpi_time(),
            }
        }
    }

    /// The program's computation, `final_pass` on the second V16N45.
    fn compute(&mut self, program: u8, final_pass: bool) {
        match program {
            32 => self.compute_csi(),
            33 => self.compute_cdh(),
            34 | 35 => self.compute_tpi(program == 35),
            _ => {}
        }
        if !final_pass {
            self.rendezvous.solution.mga = -0.01 * PI / 180.0;
        } else if let Some(m) = self.rendezvous.maneuver {
            let attitude = burn_attitude(m.delta_v, self.navigation.state_vector());
            self.rendezvous.solution.mga = gimbal_angles(&attitude)[2];
        }
    }

    /// P32: the CSI burn by secant iteration on its horizontal ΔV.
    fn compute_csi(&mut self) {
        let t = self.rendezvous.targets;
        let Some((lm, csm)) = self.conics_at(t.tcsi) else {
            return;
        };
        let (up, forward, normal) = local_vertical(lm);
        let after = |dv: f64| -> Option<(f64, f64, Conic, Conic, f64)> {
            let post = Conic {
                position: lm.position,
                velocity: add(lm.velocity, scale(forward, dv)),
            };
            let half = period(post) / 2.0 * f64::from(t.nn.max(1));
            let lm2 = kepler(post, half);
            let csm2 = kepler(csm, half);
            let (dv_cdh, dh) = coelliptic(lm2, csm2);
            let lm2 = Conic {
                position: lm2.position,
                velocity: add(lm2.velocity, dv_cdh),
            };
            let rest = seconds(t.ttpi, t.tcsi) - half;
            let lm3 = kepler(lm2, rest);
            let csm3 = kepler(csm2, rest);
            Some((
                elevation(lm3, csm3.position) - t.elevation,
                half,
                lm2,
                Conic {
                    position: lm2.position,
                    velocity: sub(lm2.velocity, dv_cdh),
                },
                dh,
            ))
        };
        let (mut x0, mut x1) = (10.0, 20.0);
        let Some(mut f0) = after(x0).map(|a| a.0) else {
            return;
        };
        let Some(mut f1) = after(x1).map(|a| a.0) else {
            return;
        };
        for _ in 0..30 {
            if (f1 - f0).abs() < 1e-15 {
                break;
            }
            let x2 = x1 - f1 * (x1 - x0) / (f1 - f0);
            x0 = x1;
            f0 = f1;
            x1 = x2.clamp(-150.0, 150.0);
            let Some(f) = after(x1).map(|a| a.0) else {
                return;
            };
            f1 = f;
            if f1.abs() < 1e-9 {
                break;
            }
        }
        let Some((_, half, coelliptic_lm, before_cdh, dh)) = after(x1) else {
            return;
        };
        let dv = scale(forward, x1);
        let cdh = sub(coelliptic_lm.velocity, before_cdh.velocity);
        let tcdh = t.tcsi + duration(half);
        self.rendezvous.targets.tcdh = tcdh;
        let s = &mut self.rendezvous.solution;
        s.dv_lv = to_lv(dv, up, forward, normal);
        let (up2, forward2, normal2) = local_vertical(before_cdh);
        s.dv_cdh = to_lv(cdh, up2, forward2, normal2);
        s.diff_alt = dh;
        s.times = [half, seconds(t.ttpi, tcdh)];
        s.dv_los = los_components(dv, lm, csm.position);
        self.rendezvous.maneuver = Some(Maneuver {
            tig: t.tcsi,
            delta_v: dv,
            program: 32,
        });
    }

    /// P33: the CDH burn at TCDH.
    fn compute_cdh(&mut self) {
        let t = self.rendezvous.targets;
        let Some((lm, csm)) = self.conics_at(t.tcdh) else {
            return;
        };
        let (dv, dh) = coelliptic(lm, csm);
        let (up, forward, normal) = local_vertical(lm);
        let after = Conic {
            position: lm.position,
            velocity: add(lm.velocity, dv),
        };
        let nominal = t.ttpi;
        let found = tpi_time(after, csm, t.tcdh, t.elevation, nominal).unwrap_or(nominal);
        let s = &mut self.rendezvous.solution;
        s.dv_lv = to_lv(dv, up, forward, normal);
        s.diff_alt = dh;
        s.times = [seconds(found, t.tcdh), seconds(found, nominal)];
        s.dv_los = los_components(dv, lm, csm.position);
        self.rendezvous.maneuver = Some(Maneuver {
            tig: t.tcdh,
            delta_v: dv,
            program: 33,
        });
    }

    /// P34: TTPI from the elevation angle (E non-zero).
    fn tpi_time(&mut self) {
        let t = self.rendezvous.targets;
        if t.elevation == 0.0 {
            return;
        }
        let Some((lm, csm)) = self.conics_at(self.clock) else {
            return;
        };
        if let Some(found) = tpi_time(lm, csm, self.clock, t.elevation, t.ttpi) {
            self.rendezvous.targets.ttpi = found;
        }
    }

    /// P34 (TPI at TTPI, a new intercept) and P35 (a midcourse at TTPI, the same intercept).
    fn compute_tpi(&mut self, midcourse: bool) {
        let t = self.rendezvous.targets;
        let Some((lm, csm)) = self.conics_at(t.ttpi) else {
            return;
        };
        let (_, _, normal) = local_vertical(lm);
        let intercept = match (midcourse, self.rendezvous.intercept) {
            (true, Some(at)) if at > t.ttpi => at,
            _ => t.ttpi + duration(time_to_travel(csm, t.central_angle)),
        };
        self.rendezvous.intercept = Some(intercept);
        let tf = seconds(intercept, t.ttpi);
        let aim = kepler(csm, tf);
        let Some((v1, v2)) = lambert(lm.position, aim.position, tf, normal) else {
            return;
        };
        let dv = sub(v1, lm.velocity);
        let (up, forward, normal) = local_vertical(lm);
        let after = Conic {
            position: lm.position,
            velocity: v1,
        };
        let s = &mut self.rendezvous.solution;
        s.dv_lv = to_lv(dv, up, forward, normal);
        s.dv_los = los_components(dv, lm, csm.position);
        s.dv_tpi = norm(dv);
        s.dv_tpf = norm(sub(aim.velocity, v2));
        s.post_tpi_perilune = apsides(after).1 - LANDING_SITE_RADIUS;
        self.rendezvous.maneuver = Some(Maneuver {
            tig: t.ttpi,
            delta_v: dv,
            program: if midcourse { 35 } else { 34 },
        });
    }

    /// PRO for a rendezvous program; `false` when none is waiting for it.
    pub(crate) fn rendezvous_proceed(&mut self) -> bool {
        if self.loading() || !matches!(self.program, 20 | 32..=35 | 41) {
            return false;
        }
        let program = self.program;
        match self.rendezvous.stage {
            Stage::Maneuver => {
                self.rendezvous.stage = Stage::Maneuvering;
                self.display.flashing = false;
                self.take_dsky();
                self.request_display(6, 18);
                self.start_maneuver();
            }
            Stage::VerifyLock => {
                self.rendezvous.stage = Stage::Tracking;
                self.display.flashing = false;
                self.take_dsky();
                self.request_display(16, 54);
            }
            Stage::Display(_) => {
                self.display.flashing = false;
                self.advance_queue(program);
            }
            Stage::Final(false) => {
                self.rendezvous.stage = Stage::Final(true);
                self.compute(program, true);
                self.flash(16, 45);
            }
            Stage::Final(true) | Stage::Burn => {
                if self.rendezvous.stage == Stage::Burn {
                    self.rendezvous.maneuver = None;
                    self.rendezvous.marks = 0;
                }
                self.rendezvous.stage = Stage::Idle;
                self.display.flashing = false;
                self.go_to_p00();
            }
            _ => return false,
        }
        true
    }

    /// ENTER at a flashing V50N18: go on without (or after) the maneuver.
    pub(crate) fn rendezvous_enter(&mut self) -> bool {
        if self.rendezvous.stage != Stage::Maneuver || !matches!(self.program, 20 | 41) {
            return false;
        }
        self.display.flashing = false;
        if self.program == 20 {
            self.rendezvous.stage = Stage::Designating;
            self.take_dsky();
            self.request_display(16, 54);
        } else {
            self.rendezvous.stage = Stage::Burn;
            self.take_dsky();
            self.request_display(16, 85);
        }
        true
    }

    fn go_to_p00(&mut self) {
        self.program = 0;
        self.display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
        self.dap.hold();
    }

    /// A flashing display of `noun` with `verb` (V50 shows as a V06 display with its verb).
    fn flash(&mut self, verb: u8, noun: u8) {
        self.take_dsky();
        let shown = if verb == 50 { 6 } else { verb };
        self.request_display(shown, noun);
        if verb == 50 {
            self.display.verb = Pair::number(50).unwrap_or(Pair::BLANK);
        }
        self.display.flashing = true;
    }

    /// P20's or P41's first display, once V37 has shown the program.
    pub(crate) fn rendezvous_first_display(&mut self) {
        match self.awaited() {
            Some((verb, noun)) => self.flash(verb, noun),
            None => {
                self.take_dsky();
                self.request_display(16, 54);
            }
        }
    }

    /// The flashing display the stage waits on, if any.
    fn awaited(&self) -> Option<(u8, u8)> {
        match self.rendezvous.stage {
            Stage::Maneuver => Some((50, 18)),
            Stage::VerifyLock => Some((50, 72)),
            Stage::Display(noun) => Some((6, noun)),
            Stage::Final(_) => Some((16, 45)),
            _ => None,
        }
    }

    /// R61 in P20's foreground: the maneuver needs the crew's go-ahead when the line of sight is
    /// far from +Z (`asking`), else the LM turns and the radar is designated.
    fn p20_point(&mut self, asking: bool) {
        let Some(los) = self.line_of_sight() else {
            return;
        };
        let z = column(&self.navigation.body_to_stable(), 2);
        let off = angle(z, los);
        self.ball_for(tracking_attitude(los, self.navigation.state_vector()));
        if asking && off > POINTING_LIMIT {
            self.rendezvous.stage = Stage::Maneuver;
            self.flash(50, 18);
        } else {
            self.rendezvous.stage = Stage::Designating;
            self.take_dsky();
            self.request_display(16, 54);
        }
    }

    /// The line of sight to the command module now, stable-member axes.
    fn line_of_sight(&self) -> Option<Vector> {
        let (lm, csm) = self.conics_at(self.clock)?;
        Some(sub(csm.position, lm.position))
    }

    /// The DAP turns +Z to the burn (P41) or to the line of sight (P20).
    fn start_maneuver(&mut self) {
        if self.program == 41 {
            if let Some(m) = self.rendezvous.maneuver {
                let attitude = burn_attitude(m.delta_v, self.navigation.state_vector());
                self.dap.point(column(&attitude, 0));
                self.dap.turn_window(column(&attitude, 2));
            }
        } else if let Some(los) = self.line_of_sight() {
            let attitude = tracking_attitude(los, self.navigation.state_vector());
            self.dap.point(column(&attitude, 0));
            self.dap.turn_window(los);
        }
    }

    /// N18 for P41: the ball angles of the burn attitude.
    fn burn_attitude_angles(&mut self) {
        if let Some(m) = self.rendezvous.maneuver {
            self.ball_for(burn_attitude(m.delta_v, self.navigation.state_vector()));
            self.flash(50, 18);
        }
    }

    fn ball_for(&mut self, attitude: Matrix) {
        let [outer, inner, middle] = gimbal_angles(&attitude);
        self.rendezvous.ball = [outer, inner, middle];
    }

    /// One step of the rendezvous programs: the flashing displays coming back after the crew's,
    /// the maneuvers, the radar and its marks, P41's timeline. Called every step.
    pub(crate) fn rendezvous_step(&mut self, cycled: bool, sensors: &Sensors) {
        if !matches!(self.program, 20 | 32..=35 | 41) {
            self.rendezvous.tracking = false;
            if self.rendezvous.stage != Stage::Idle {
                self.rendezvous.stage = Stage::Idle;
                self.rendezvous.queue.clear();
            }
        }
        // A targeting program's first display, once selected.
        if matches!(self.program, 32..=35) && self.rendezvous.stage == Stage::Idle {
            let program = self.program;
            if self.keyboard_idle() {
                self.advance_queue(program);
            }
        }
        // GOFLASH: after the crew's own display or load, the flashing request comes back.
        if let Some((verb, noun)) = self.awaited()
            && self.keyboard_idle()
            && !self.display.flashing
            && !self.monitoring()
        {
            self.flash(verb, noun);
        }
        let radar = sensors.rendezvous_radar;
        self.rendezvous.radar = radar;
        match self.rendezvous.stage {
            Stage::Maneuvering if cycled => {
                let goal = if self.program == 41 {
                    self.rendezvous.maneuver.map(|m| m.delta_v)
                } else {
                    self.line_of_sight()
                };
                let z = column(&self.navigation.body_to_stable(), 2);
                let done = self.dap.deadband() + MANEUVER_DONE;
                if goal.is_some_and(|g| angle(z, g) < done) {
                    self.rendezvous.stage = Stage::Maneuver;
                    self.flash(50, 18);
                }
            }
            Stage::Designating if radar.data_good => {
                self.rendezvous.locked = true;
                self.rendezvous.stage = Stage::VerifyLock;
                self.flash(50, 72);
            }
            Stage::Burn => self.p41_step(),
            _ => {}
        }
        // R61: the LM's front kept on the command module while tracking, outside the burn: a turn
        // once the line of sight has moved off, then the attitude held.
        let tracking = self.rendezvous.tracking && self.program != 41;
        if tracking
            && cycled
            && !matches!(self.rendezvous.stage, Stage::Maneuver | Stage::Maneuvering)
            && let Some(los) = self.line_of_sight()
        {
            let off = angle(column(&self.dap.target(), 2), los);
            if self.dap.goal().is_none() && off > self.dap.deadband() + TRACKING_SLACK {
                let attitude = tracking_attitude(los, self.navigation.state_vector());
                self.dap.point(column(&attitude, 0));
                self.dap.turn_window(los);
            } else if self.dap.goal().is_some() && off < MANEUVER_DONE {
                self.dap.hold();
            }
        }
        // The radar: designated toward the line of sight, tracking enabled; locked, it follows.
        self.rendezvous.drive = if self.rendezvous.tracking || self.rendezvous.locked {
            self.designate(sensors)
        } else {
            RadarDrive::default()
        };
        if tracking && radar.data_good && self.clock >= self.rendezvous.next_mark {
            if self.rendezvous.next_mark != Duration::ZERO {
                self.rendezvous.marks += 1;
            }
            self.rendezvous.next_mark = self.clock + MARK_INTERVAL;
        }
        if !radar.data_good {
            self.rendezvous.next_mark = Duration::ZERO;
        }
    }

    /// The radar drive that slews the antenna toward the computed line of sight.
    fn designate(&self, sensors: &Sensors) -> RadarDrive {
        let radar = sensors.rendezvous_radar;
        let mut drive = RadarDrive {
            error_counters: !radar.data_good,
            track: true,
            ..RadarDrive::default()
        };
        if radar.data_good {
            return drive;
        }
        if let Some(los) = self.line_of_sight() {
            let body = transpose_times(&self.navigation.body_to_stable(), unit(los));
            let shaft = atan2(body[0], body[2]);
            let trunnion = atan2(-body[1], (body[0] * body[0] + body[2] * body[2]).sqrt());
            let rate = |want: f64, now: f64| {
                (wrap(want - now) * DESIGNATE_GAIN).clamp(-ANTENNA_RATE, ANTENNA_RATE)
            };
            drive.shaft_rate = rate(shaft, radar.shaft);
            drive.trunnion_rate = rate(trunnion, radar.trunnion);
        }
        drive
    }

    /// P41's timeline: the DSKY blanked from TIG−35 s, N85 kept current.
    fn p41_step(&mut self) {
        let Some(m) = self.rendezvous.maneuver else {
            return;
        };
        let now = self.clock;
        if now + BLANK >= m.tig && now + UNBLANK < m.tig {
            if !self.rendezvous.blanked {
                self.rendezvous.blanked = true;
                self.stop_monitor();
                self.display.verb = Pair::BLANK;
                self.display.noun = Pair::BLANK;
                self.display.r = [Register::BLANK; 3];
            }
        } else if self.rendezvous.blanked && now + UNBLANK >= m.tig {
            self.rendezvous.blanked = false;
            self.take_dsky();
            self.request_display(16, 85);
        }
        if now >= m.tig && !self.rendezvous.at_tig {
            self.rendezvous.at_tig = true;
            self.flash(16, 85);
        }
        if let Some(vg) = self.velocity_to_be_gained(m) {
            self.rendezvous.vg_body = transpose_times(&self.navigation.body_to_stable(), vg);
        }
    }

    /// The velocity still to be gained: the burn's impulsive result carried to now, less the
    /// present velocity, stable-member axes.
    fn velocity_to_be_gained(&self, m: Maneuver) -> Option<Vector> {
        let state = self.navigation.state_vector()?;
        let now = self.clock;
        let before = kepler(
            Conic {
                position: state.position,
                velocity: self.navigation.velocity_now(now).unwrap_or(state.velocity),
            },
            0.0,
        );
        let at_tig = self.planned_at_tig(m)?;
        let required = kepler(
            Conic {
                position: at_tig.position,
                velocity: add(at_tig.velocity, m.delta_v),
            },
            seconds(now, m.tig),
        );
        Some(sub(required.velocity, before.velocity))
    }

    /// The LM's state at TIG as planned (before the burn).
    fn planned_at_tig(&self, m: Maneuver) -> Option<Conic> {
        if let Some(planned) = self.rendezvous.planned {
            return Some(planned);
        }
        let lm = self.navigation.state_vector()?;
        Some(kepler(
            Conic {
                position: lm.position,
                velocity: lm.velocity,
            },
            seconds(m.tig, lm.epoch),
        ))
    }
}

/// The coelliptic burn at the LM's state `lm` with the command module at `csm` (same time): the
/// velocity change and the differential height ΔH, m.
pub fn coelliptic(lm: Conic, csm: Conic) -> (Vector, f64) {
    let (up, forward, normal) = local_vertical(lm);
    // The command module carried to the LM's radius line.
    let mut c = csm;
    for _ in 0..8 {
        let mut d = central_angle(c.position, lm.position, normal);
        if d > PI {
            d -= 2.0 * PI;
        }
        let r = norm(c.position);
        let n = (MU_MOON / (r * r * r)).sqrt();
        c = kepler(c, d / n);
    }
    let rl = norm(lm.position);
    let dh = norm(c.position) - rl;
    let a_c = semi_major_axis(c);
    let a_l = a_c - dh;
    let vr_c = dot(c.velocity, unit(c.position));
    let vr_l = vr_c * (a_c / a_l).powf(1.5);
    let v2 = MU_MOON * (2.0 / rl - 1.0 / a_l);
    let vh_l = (v2 - vr_l * vr_l).max(0.0).sqrt();
    let wanted = add(scale(up, vr_l), scale(forward, vh_l));
    let _ = normal;
    (sub(wanted, lm.velocity), dh)
}

/// The time near `guess` when the line of sight from the LM (`lm` at `t0`) to the command module
/// (`csm` at `t0`) rises through the elevation angle `e`.
pub fn tpi_time(lm: Conic, csm: Conic, t0: Duration, e: f64, guess: Duration) -> Option<Duration> {
    let f = |t: f64| {
        let dt = t - t0.as_secs_f64();
        elevation(kepler(lm, dt), kepler(csm, dt).position) - e
    };
    let g = guess.as_secs_f64();
    let start = (g - 1800.0).max(t0.as_secs_f64());
    let mut a = start;
    let mut fa = f(a);
    let mut b = a;
    let mut found = false;
    while b < g + 3600.0 {
        b = a + 20.0;
        let fb = f(b);
        if fa < 0.0 && fb >= 0.0 {
            found = true;
            break;
        }
        a = b;
        fa = fb;
    }
    if !found {
        return None;
    }
    for _ in 0..40 {
        let m = (a + b) / 2.0;
        if f(m) < 0.0 {
            a = m;
        } else {
            b = m;
        }
    }
    Some(Duration::from_secs_f64(b))
}

/// The time for the command module at `csm` to travel `angle` about its orbit normal, s.
pub fn time_to_travel(csm: Conic, angle: f64) -> f64 {
    let (_, _, normal) = local_vertical(csm);
    let (mut lo, mut hi) = (0.0, period(csm) * 0.99);
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        if central_angle(csm.position, kepler(csm, m).position, normal) < angle {
            lo = m;
        } else {
            hi = m;
        }
    }
    (lo + hi) / 2.0
}

/// `v` in the local vertical axes of N81: forward, −normal, down.
fn to_lv(v: Vector, up: Vector, forward: Vector, normal: Vector) -> Vector {
    [dot(v, forward), -dot(v, normal), -dot(v, up)]
}

/// `dv` along the line of sight from `lm` to `target`, its normal in the orbit plane, and out of
/// the plane (N59).
fn los_components(dv: Vector, lm: Conic, target: Vector) -> Vector {
    let los = unit(sub(target, lm.position));
    let (_, _, normal) = local_vertical(lm);
    let across = cross(normal, los);
    [dot(dv, los), dot(dv, across), dot(dv, normal)]
}

/// The attitude (body to stable) with +Z along `los` and +X as near the local vertical as allowed.
pub fn tracking_attitude(los: Vector, state: Option<StateVector>) -> Matrix {
    let z = unit(los);
    let up = state.map_or([1.0, 0.0, 0.0], |s| unit(s.position));
    let mut x = sub(up, scale(z, dot(up, z)));
    if norm(x) < 1e-6 {
        x = sub([0.0, 1.0, 0.0], scale(z, z[1]));
    }
    let x = unit(x);
    let y = cross(z, x);
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

/// The burn attitude: +Z along the velocity change.
pub fn burn_attitude(delta_v: Vector, state: Option<StateVector>) -> Matrix {
    tracking_attitude(delta_v, state)
}

/// The gimbal angles (outer, inner, middle) of the body-to-stable matrix `m`, inverse of
/// [`super::navigation::body_to_stable`].
pub fn gimbal_angles(m: &Matrix) -> [f64; 3] {
    // T = transpose(m): T[i][j] = m[j][i].
    let t = |i: usize, j: usize| m[j][i];
    let middle = atan2(t(0, 1), (t(0, 0) * t(0, 0) + t(0, 2) * t(0, 2)).sqrt());
    let inner = atan2(-t(0, 2), t(0, 0));
    let outer = atan2(-t(2, 1), t(1, 1));
    [outer, inner, middle]
}

fn column(m: &Matrix, k: usize) -> Vector {
    [m[0][k], m[1][k], m[2][k]]
}

/// Mᵀ v: a stable-member vector in body axes.
fn transpose_times(m: &Matrix, v: Vector) -> Vector {
    [0, 1, 2].map(|k| dot(column(m, k), v))
}

fn angle(a: Vector, b: Vector) -> f64 {
    atan2(norm(cross(a, b)), dot(a, b))
}

fn wrap(a: f64) -> f64 {
    let mut a = a;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a <= -PI {
        a += 2.0 * PI;
    }
    a
}

/// Signed seconds from `b` to `a`.
fn seconds(a: Duration, b: Duration) -> f64 {
    if a >= b {
        (a - b).as_secs_f64()
    } else {
        -(b - a).as_secs_f64()
    }
}

fn duration(s: f64) -> Duration {
    Duration::from_secs_f64(s.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Agc;
    use crate::io::Sensors;
    use crate::simplified::pinball::tests::keys;

    const STEP: Duration = Duration::from_millis(20);
    const FPS: f64 = 0.3048;

    fn get(h: u64, m: u64, s: f64) -> Duration {
        Duration::from_secs((h * 60 + m) * 60) + Duration::from_secs_f64(s)
    }

    /// Eagle and Columbia at 124:51:00, as the scenario places them (research R2).
    fn after_insertion() -> Lgc {
        let mut lgc = Lgc::new();
        lgc.clock = get(124, 51, 0.0);
        lgc.navigation.load(StateVector {
            position: [-38_282.43, 0.0, 1_787_267.81],
            velocity: [-1_656.029, 0.0, -3.038],
            epoch: lgc.clock,
        });
        lgc.navigation.set_mass(2_689.2);
        lgc.load_target(
            [-335_716.76, 0.0, 1_818_562.61],
            [-1_598.853, 0.0, -298.288],
            lgc.clock,
        );
        lgc
    }

    fn vn(lgc: &Lgc) -> (String, String) {
        (lgc.display().verb.text(), lgc.display().noun.text())
    }

    fn run(lgc: &mut Lgc, seconds: f64) {
        for _ in 0..(seconds * 50.0).round() as u32 {
            lgc.step(STEP, &Sensors::default());
        }
    }

    #[test]
    fn the_rendezvous_programs_need_both_state_vectors() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V37E32E");
        assert_eq!(lgc.program, 0);
        let mut lgc = after_insertion();
        keys(&mut lgc, "V37E32E");
        assert_eq!(lgc.program, 32);
        // P41 needs a computed burn.
        let mut lgc = after_insertion();
        keys(&mut lgc, "V37E41E");
        assert_eq!(lgc.program, 0);
    }

    #[test]
    fn p32_steps_through_its_displays_and_solves_csi() {
        let mut lgc = after_insertion();
        keys(&mut lgc, "V37E32E");
        run(&mut lgc, 0.1);
        assert_eq!(vn(&lgc), ("06".into(), "11".into()));
        assert!(lgc.display().flashing);
        // The PAD's TIG, loaded over the flashing display, then PRO.
        keys(&mut lgc, "V25N11E+00125E+00019E+03470E");
        run(&mut lgc, 0.1);
        assert_eq!(vn(&lgc), ("06".into(), "11".into()));
        assert!(lgc.display().flashing);
        keys(&mut lgc, "P");
        assert_eq!(vn(&lgc), ("06".into(), "55".into()));
        keys(&mut lgc, "P");
        assert_eq!(vn(&lgc), ("06".into(), "37".into()));
        keys(&mut lgc, "V25N37E+00126E+00057E+00000E");
        run(&mut lgc, 0.1);
        keys(&mut lgc, "P");
        assert_eq!(vn(&lgc), ("06".into(), "75".into()));
        let s = lgc.rendezvous.solution;
        let dv = s.dv_lv;
        // Apollo 11: 51.5 ft/s posigrade.
        assert!(
            (dv[0] / FPS - 51.5).abs() < 5.0,
            "CSI {:?}",
            dv.map(|v| v / FPS)
        );
        assert!(dv[1].abs() < 0.01 && dv[2].abs() < 0.01);
        // CDH half an orbit later, near 126:17:46.
        let tcdh = lgc.rendezvous.targets.tcdh.as_secs_f64();
        assert!(
            (tcdh - get(126, 17, 46.0).as_secs_f64()).abs() < 300.0,
            "{tcdh}"
        );
        // ΔH about 15 n.mi.
        assert!((s.diff_alt / 1852.0 - 15.0).abs() < 3.0, "{}", s.diff_alt);
        for noun in ["81", "82"] {
            keys(&mut lgc, "P");
            assert_eq!(vn(&lgc), ("06".into(), noun.into()));
        }
        keys(&mut lgc, "P");
        assert_eq!(vn(&lgc), ("16".into(), "45".into()));
        keys(&mut lgc, "P");
        assert_eq!(vn(&lgc), ("16".into(), "45".into()));
        assert!(lgc.rendezvous.solution.mga.abs() < PI);
        keys(&mut lgc, "P");
        assert_eq!(lgc.program, 0);
        let m = lgc.rendezvous.maneuver.expect("the CSI burn");
        assert_eq!(m.program, 32);
        assert_eq!(m.tig, get(125, 19, 34.7));
    }

    #[test]
    fn the_crew_can_monitor_and_the_display_comes_back() {
        let mut lgc = after_insertion();
        keys(&mut lgc, "V37E32E");
        run(&mut lgc, 0.1);
        keys(&mut lgc, "V16N36E");
        run(&mut lgc, 1.0);
        assert_eq!(vn(&lgc), ("16".into(), "36".into()));
        keys(&mut lgc, "K");
        run(&mut lgc, 0.1);
        assert_eq!(vn(&lgc), ("06".into(), "11".into()));
        assert!(lgc.display().flashing);
    }

    #[test]
    fn coelliptic_makes_the_orbits_parallel() {
        let lgc = after_insertion();
        let (lm, csm) = lgc.conics_at(get(126, 17, 46.0)).unwrap();
        // A circular LM below a circular CSM: the burn circularises at the LM's radius.
        let r = norm(lm.position);
        let circ = Conic {
            position: lm.position,
            velocity: scale(local_vertical(lm).1, (MU_MOON / r).sqrt()),
        };
        let csm_r = norm(csm.position);
        let csm_c = Conic {
            position: scale(unit(lm.position), csm_r),
            velocity: scale(local_vertical(lm).1, (MU_MOON / csm_r).sqrt()),
        };
        let (dv, dh) = coelliptic(circ, csm_c);
        assert!(norm(dv) < 0.01, "{dv:?}");
        assert!((dh - (csm_r - r)).abs() < 1.0);
    }

    #[test]
    fn tpi_time_finds_the_elevation_crossing() {
        let lgc = after_insertion();
        let (lm, csm) = lgc.conics_at(lgc.clock).unwrap();
        // Whatever comes first: the found time has the elevation.
        if let Some(t) = tpi_time(
            lm,
            csm,
            lgc.clock,
            0.1,
            lgc.clock + Duration::from_secs(600),
        ) {
            let dt = seconds(t, lgc.clock);
            let e = elevation(kepler(lm, dt), kepler(csm, dt).position);
            assert!((e - 0.1).abs() < 1e-6);
        }
    }

    #[test]
    fn the_command_module_travels_130_degrees_in_about_43_minutes() {
        let lgc = after_insertion();
        let (_, csm) = lgc.conics_at(lgc.clock).unwrap();
        let t = time_to_travel(csm, CENTRAL_ANGLE);
        assert!((t / 60.0 - 42.6).abs() < 1.5, "{}", t / 60.0);
    }

    #[test]
    fn gimbal_angles_invert_the_attitude() {
        use crate::io::Cdu;
        use crate::simplified::navigation::body_to_stable;
        let cdu = Cdu {
            inner: 0.3,
            middle: -0.2,
            outer: 1.1,
        };
        let [outer, inner, middle] = gimbal_angles(&body_to_stable(&cdu));
        assert!((outer - 1.1).abs() < 1e-9);
        assert!((inner - 0.3).abs() < 1e-9);
        assert!((middle + 0.2).abs() < 1e-9);
    }

    #[test]
    fn p20_asks_to_maneuver_then_designates_and_verifies_the_lock() {
        let mut lgc = after_insertion();
        keys(&mut lgc, "V37E20E");
        assert_eq!(lgc.program, 20);
        // +Z (the identity attitude's) is far from the line of sight: V50N18.
        assert_eq!(vn(&lgc), ("50".into(), "18".into()));
        assert!(lgc.display().flashing);
        keys(&mut lgc, "E");
        assert_eq!(lgc.rendezvous.stage, Stage::Designating);
        let c = lgc.step(STEP, &Sensors::default());
        assert!(c.rendezvous_radar.track);
        assert!(c.rendezvous_radar.error_counters);
        // The radar locks on.
        let mut sensors = Sensors::default();
        sensors.rendezvous_radar.data_good = true;
        sensors.rendezvous_radar.range = 50_000.0;
        lgc.step(STEP, &sensors);
        assert_eq!(vn(&lgc), ("50".into(), "72".into()));
        keys(&mut lgc, "P");
        assert_eq!(vn(&lgc), ("16".into(), "54".into()));
        for _ in 0..(70 * 50) {
            lgc.step(STEP, &sensors);
        }
        assert!(lgc.rendezvous.marks >= 2, "{}", lgc.rendezvous.marks);
        let c = lgc.step(STEP, &sensors);
        assert!(c.rendezvous_radar.track && !c.rendezvous_radar.error_counters);
        assert_eq!(lgc.display().r[0].text(), "+00270");
    }

    #[test]
    fn p41_shows_the_velocity_to_be_gained_and_blanks_before_tig() {
        let mut lgc = after_insertion();
        let tig = lgc.clock + Duration::from_secs(60);
        lgc.rendezvous.maneuver = Some(Maneuver {
            tig,
            delta_v: [0.0, 0.0, 10.0 * FPS],
            program: 34,
        });
        keys(&mut lgc, "V37E41E");
        assert_eq!(lgc.program, 41);
        assert_eq!(vn(&lgc), ("50".into(), "18".into()));
        keys(&mut lgc, "E");
        run(&mut lgc, 0.1);
        assert_eq!(vn(&lgc), ("16".into(), "85".into()));
        // Identity attitude: body = stable member, so VG is along +Z.
        let vg = lgc.rendezvous.vg_body;
        assert!((vg[2] / FPS - 10.0).abs() < 0.1, "{vg:?}");
        run(&mut lgc, 27.0);
        assert_eq!(lgc.display().verb.text(), "  ");
        run(&mut lgc, 6.0);
        assert_eq!(vn(&lgc), ("16".into(), "85".into()));
        run(&mut lgc, 30.0);
        assert!(lgc.display().flashing);
        keys(&mut lgc, "P");
        assert_eq!(lgc.program, 0);
        assert!(lgc.rendezvous.maneuver.is_none());
    }
}
