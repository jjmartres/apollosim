//! The simplified Lunar Guidance Computer: a Rust re-implementation of the descent-relevant
//! behaviour of Luminary099 (SRC-01), behind the [`Agc`](crate::Agc) trait.
//!
//! Today it runs the verb/noun processor ([`pinball`] subset, APS-33) in P00, on an executive with
//! the flight computer's limits and alarms (APS-32, [`Executive`]), and navigates from the IMU
//! once a state vector is loaded (APS-109, [`Navigation`]); its digital autopilot ([`Dap`],
//! APS-110) holds or turns the attitude and trims the descent engine. P63 ([`Burn`], APS-34) flies
//! the braking phase from ignition to high gate, P64 the approach with landing point
//! redesignation and P65 velocity nulling at low gate (APS-35), P66 the rate of descent on the
//! crew's ROD switch and P68 the landing confirmation (APS-36). P12 ([`Ascent`], APS-102) flies
//! the ascent from the surface to the insertion orbit.
//! R10 ([`LandingDisplays`], APS-62, APS-63) drives the altitude and altitude-rate indicators and
//! the X-pointer.
//! [`Lgc::apollo11_alarms`] carries the landing programs' workload so that the Apollo 11 1202 alarm
//! can be re-lived.

pub mod aot;
mod burnbaby;
pub mod cmc;
pub mod conic;
mod dap;
pub mod entry;
mod executive;
mod landing;
mod navigation;
mod nouns;
mod p12;
pub mod p40;
pub mod p52;
pub mod p57;
mod pinball;
mod r10;
pub mod rendezvous;

pub use burnbaby::{Burn, Stage, ULLAGE_JETS};
pub use dap::{
    DAP_CYCLE, Dap, GIMBAL_RATE, JETS_MINUS_P, JETS_MINUS_U, JETS_MINUS_V, JETS_PLUS_P,
    JETS_PLUS_U, JETS_PLUS_V, MANEUVER_RATES, NARROW_DEADBAND, POWERED_DEADBAND, TORKJET1,
    WIDE_DEADBAND, one_jet_accelerations, pivot_to_cg, translation_jets, uv_times,
};
pub use executive::{CORE_SETS, CycleSteal, Executive, VAC_AREAS, WAITLIST, Workload};
pub use landing::{
    APPROACH, BRAKING, FTP_COMMAND, HIGHCRIT, HIGHESTF, Ignition, LANDING_SITE, LEADTIME, LOWCRIT,
    Landing, MIN_THROTTLE, Phase, RATED_THRUST, Targets, Throttle, ZOOMTIME, acceleration, frame,
    ignition, lpd_angle, thrust_acceleration, time_to_go,
};
pub use navigation::{
    APS_EXHAUST_VELOCITY, CYCLE, DPS_EXHAUST_VELOCITY, MU_MOON, Matrix, Navigation, PULSE,
    StateVector, body_to_stable, coast, lunar_gravity,
};
pub use p12::{
    Ascent, AscentStage, AscentTargets, CUTOFF_LEAD, HINJECT, INITIAL_ACCELERATION, RDOTDNOM,
    Steering, VERTICAL_RISE, VINJNOM, one_minus_exp_neg, steer,
};
pub use r10::{LandingDisplays, Outputs, PASS, Source};

use std::collections::BTreeMap;
use std::time::Duration;

use crate::Agc;
use crate::dsky::{Display, Input, Pair};
use crate::io::{Commands, Engine, Jets, LandingRadar, ModeControl, RadarPosition, Sensors};
use crate::reference::Reference;

/// The guidance quantities the descent nouns show, in SI units. They stay at zero until the
/// landing programs compute them (APS-34 to APS-36).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Guidance {
    /// Horizontal velocity, m/s (N60 R1, VHORIZ).
    pub horizontal_velocity: f64,
    /// Absolute value of the velocity, m/s (N63 R1, ABVEL).
    pub speed: f64,
    /// Altitude rate, m/s (N60, N63, N64 R2, HDOTDISP).
    pub altitude_rate: f64,
    /// Computed altitude, m (N60, N63, N64 R3, HCALC).
    pub altitude: f64,
    /// Time left for landing point redesignation, s (N64 R1 D1D2).
    pub lpd_time: f64,
    /// Landing point designator angle, degrees (N64 R1 D4D5).
    pub lpd_angle: f64,
    /// Slant range to the landing site, m (N68 R1, RANGEDSP).
    pub slant_range: f64,
    /// Time to go in the braking phase, s (N68 R2, TTFDISP).
    pub time_to_go: f64,
    /// Landing radar altitude minus computed altitude, m (N68 R3, DELTAH).
    pub delta_h: f64,
    /// Time from ignition, s, negative before TIG (N61, N62 R2, TTOGO).
    pub time_from_ignition: f64,
    /// The landing site's distance out of the orbital plane at ignition, m (N61 R3, OUTOFPLN).
    pub crossrange: f64,
    /// The velocity gained since ignition, m/s (N62 R3, DVTOTAL).
    pub delta_v_total: f64,
    /// Latitude of the LM, degrees (N43 R1, LAT).
    pub latitude: f64,
    /// Longitude of the LM, degrees (N43 R2, LONG).
    pub longitude: f64,
    /// Yaw after the vertical rise, degrees (N74 R2, YAW).
    pub yaw: f64,
    /// Pitch after the vertical rise, degrees on 360 (N74 R3, PITCH).
    pub pitch: f64,
}

/// The simplified Lunar Guidance Computer.
#[derive(Clone, Debug)]
pub struct Lgc {
    /// The computer clock (TIME2), advanced by every step; V25 N36 loads it.
    pub clock: Duration,
    /// The alarm codes shown by N09 (FAILREG), octal words.
    pub alarms: [u16; 3],
    /// The quantities the descent nouns show.
    pub guidance: Guidance,
    /// The current program (major mode), shown in PROG.
    pub program: u8,
    /// Whether landing radar updates are permitted (V57 sets it, V36 clears it).
    pub lr_updates: bool,
    /// LETABORT (FLAGWRD9 bit 400): the abort programs are enabled. P63IGN sets it at ignition,
    /// P68 clears it (APS-113).
    pub let_abort: bool,
    /// Erasable words loaded by nouns 01 and 07 that this computer does not model otherwise.
    erasable: BTreeMap<u16, u16>,
    /// Attitude and state vector from the IMU (SERVICER); load a state vector to start it.
    pub navigation: Navigation,
    /// The digital autopilot: runs with the mode control switch at AUTO or ATT HOLD.
    pub dap: Dap,
    /// The P63 burn, from V37E63E to the end of the landing programs.
    pub burn: Option<Burn>,
    /// P12, from V37E12E to insertion (APS-102).
    pub ascent: Option<Ascent>,
    /// The time of ignition, computer clock (N33, TIG).
    pub tig: Duration,
    /// The ascent's insertion targets (N76).
    pub ascent_targets: AscentTargets,
    /// R10, the landing analog displays (altitude meter).
    pub landing_displays: LandingDisplays,
    /// The rendezvous programs P20, P32–P35 and P41 (APS-103).
    pub rendezvous: rendezvous::Rendezvous,
    /// P30 and P40, the external ΔV maneuver with the descent engine (APS-123).
    pub external: p40::External,
    /// P57, the lunar surface alignment (APS-124).
    pub surface: p57::Surface,
    /// An ENGINE OFF to send at the next step (a burn called off).
    engine_off: bool,
    display: Display,
    pinball: pinball::Pinball,
    executive: Executive,
}

impl Default for Lgc {
    fn default() -> Self {
        Self::new()
    }
}

impl Lgc {
    /// A computer idling in P00: PROG 00, the rest blank and dark, the clock at zero, no recurring
    /// work and no stolen time.
    pub fn new() -> Self {
        let mut display = Display::default();
        display.prog = Pair::number(0).unwrap_or(Pair::BLANK);
        Lgc {
            clock: Duration::ZERO,
            alarms: [0; 3],
            guidance: Guidance::default(),
            program: 0,
            lr_updates: false,
            let_abort: false,
            erasable: BTreeMap::new(),
            navigation: Navigation::default(),
            dap: Dap::default(),
            burn: None,
            ascent: None,
            tig: Duration::ZERO,
            ascent_targets: AscentTargets::default(),
            landing_displays: LandingDisplays::default(),
            rendezvous: rendezvous::Rendezvous::default(),
            external: p40::External::default(),
            surface: p57::Surface::default(),
            engine_off: false,
            display,
            pinball: pinball::Pinball::default(),
            executive: Executive::default(),
        }
    }
}

/// MODREG, Luminary099's major mode register: the program number, in binary [SRC-01].
pub const MODREG: u16 = 0o1011;
/// FLAGWRD9, the flag word of LETABORT [SRC-01].
pub const FLAGWRD9: u16 = 0o105;
/// LETABBIT: LETABORT's bit in FLAGWRD9 (flag 141).
pub const LETABBIT: u16 = 0o400;

impl Lgc {
    /// The erasable word at `address` as nouns 01 and 07 see it: MODREG is the program, FLAGWRD9
    /// carries LETABORT in bit 400; any other word is the one last loaded there, else zero.
    pub fn read_erasable(&self, address: u16) -> u16 {
        let kept = self.erasable.get(&address).copied().unwrap_or(0);
        match address {
            MODREG => u16::from(self.program),
            FLAGWRD9 if self.let_abort => kept | LETABBIT,
            FLAGWRD9 => kept & !LETABBIT,
            _ => kept,
        }
    }

    /// Loads the erasable word at `address` (nouns 01 and 07). Loading MODREG changes the program
    /// the computer checks but not the one PROG shows, as in Luminary099, where only NEWMODEX
    /// displays it (Apollo 14's workaround relied on that).
    pub fn write_erasable(&mut self, address: u16, word: u16) {
        let word = word & 0o77777;
        match address {
            MODREG => self.program = u8::try_from(word & 0o177).unwrap_or(0),
            FLAGWRD9 => {
                self.let_abort = word & LETABBIT != 0;
                self.erasable.insert(address, word & !LETABBIT);
            }
            _ => {
                self.erasable.insert(address, word);
            }
        }
    }

    /// The ground's landing site update (APS-106): moves the landing site of the burn under way
    /// `downrange` metres downrange. Apollo 12's crew keyed such a correction with Noun 69 in
    /// Luminary116; Luminary099, which this computer follows, has no Noun 69, so the ground
    /// uplinks it. Returns whether a burn took it: without one there is no site to move.
    pub fn uplink_landing_site(&mut self, downrange: f64) -> bool {
        match &mut self.burn {
            Some(burn) => {
                burn.landing.shift_downrange(downrange);
                true
            }
            None => false,
        }
    }

    /// The landing radar on a navigation cycle: ΔH from good range data with the antenna in a
    /// known position (N68 R3), and, after V57, the altitude update (POSUPDAT).
    fn radar_update(&mut self, radar: &LandingRadar) {
        let beam = match radar.position {
            RadarPosition::One => landing::BEAM_POSITION_1,
            RadarPosition::Two => landing::BEAM_POSITION_2,
            RadarPosition::Neither => return,
        };
        let Some(state) = self.navigation.state_vector() else {
            return;
        };
        // HIGATASK: no radar data from the position-2 command until the antenna gets there.
        let (repositioning, after_high_gate) = self.burn.map_or((false, false), |b| {
            (
                b.position2 && radar.position != RadarPosition::Two,
                b.landing.phase != landing::Phase::Braking,
            )
        });
        if !radar.range_good || repositioning {
            return;
        }
        let attitude = self.navigation.body_to_stable();
        let (delta_h, correction) =
            landing::altitude_update(radar.altitude, beam, &attitude, state.position);
        self.guidance.delta_h = delta_h;
        // After high gate, altitude data off by more than DELQFIX + H/8 are not believed.
        let reasonable = !after_high_gate || landing::reasonable(delta_h, state.position);
        if self.lr_updates && reasonable {
            self.navigation.correct_position(correction);
        }
    }
}

impl Agc for Lgc {
    fn key(&mut self, input: Input) {
        self.press(input);
    }

    fn display(&self) -> &Display {
        &self.display
    }

    fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
        self.clock += dt;
        let cycles = self.navigation.cycles();
        self.navigation.step(self.clock, &sensors.imu);
        let cycled = self.navigation.cycles() != cycles;
        if cycled {
            self.radar_update(&sensors.radar);
        }
        self.redesignation_clicks(
            sensors.crew.rhc_clicks,
            sensors.crew.mode_control == ModeControl::Auto,
        );
        let mut burn = self.burn_step(cycled, sensors);
        let ascent = self.ascent_step(cycled, sensors);
        self.rendezvous_step(cycled, sensors);
        if ascent != Engine::NoCommand {
            burn.engine = ascent;
        }
        let external = self.p40_step(dt, cycled, sensors);
        if external.engine != Engine::NoCommand {
            burn.engine = external.engine;
            burn.thrust = external.thrust;
        }
        burn.ullage |= external.ullage;
        let gyro = self.p57_step(dt, sensors);
        let (mut jets, trim) = self.dap.step(
            sensors,
            &self.navigation.body_to_stable(),
            self.navigation.mass(),
            self.navigation.delta_v(),
        );
        if burn.ullage {
            jets = Jets(jets.0 | ULLAGE_JETS.0);
        }
        let lit = self.burn.is_some_and(|b| b.lit.is_some())
            || self.external.stage == p40::Stage::Burning
            || self.ascent.is_some_and(|a| a.lit.is_some());
        let source = if lit && sensors.crew.mode_select_pgncs {
            match (
                self.navigation.state_vector(),
                self.navigation.velocity_now(self.clock),
            ) {
                (Some(state), Some(velocity)) => Some(Source {
                    altitude: self.guidance.altitude,
                    rate: self.guidance.altitude_rate,
                    position: state.position,
                    velocity,
                    outer: sensors.imu.cdu.outer,
                }),
                _ => None,
            }
        } else {
            None
        };
        let displays = self.landing_displays.step(dt, source, cycled);
        self.tick();
        self.run_executive(dt);
        Commands {
            engine: burn.engine,
            thrust: burn.thrust,
            radar_position2: burn.position2,
            jets,
            trim,
            needles: self.dap.needles(),
            altitude_meter: displays.altitude_meter,
            cross_pointer: displays.cross_pointer,
            rendezvous_radar: self.rendezvous.drive,
            tvc: [0.0; 2],
            optics: [0.0; 2],
            gyro,
            coarse: [0.0; 3],
        }
    }

    fn reference(&self) -> Reference {
        REFERENCE
    }
}

/// The verbs, nouns and programs of this computer: Luminary099's, those it implements.
pub(crate) const REFERENCE: Reference = Reference {
    verbs: pinball::VERBS,
    nouns: nouns::NOUNS,
    programs: pinball::PROGRAMS,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockAgc;
    use crate::reference::Base;

    #[test]
    fn the_landing_site_uplink_needs_a_burn() {
        let mut lgc = Lgc::new();
        assert!(!lgc.uplink_landing_site(1_000.0));
        lgc.navigation.load(landing::tests::pre_pdi(480_000.0, 600));
        lgc.navigation.set_mass(15_100.0);
        pinball::tests::keys(&mut lgc, "V37E63E");
        assert!(lgc.uplink_landing_site(1_000.0));
        let site = lgc.burn.map(|b| b.landing.site).unwrap_or_default();
        assert!(site[2] > 999.0 && site[2] < 1_000.0, "{site:?}");
    }

    #[test]
    fn a_new_computer_idles_in_p00_like_the_stand_in() {
        let lgc = Lgc::new();
        assert_eq!(*lgc.display(), MockAgc::p00().display);
        assert_eq!(lgc.program, 0);
        assert_eq!(Lgc::default().clock, Duration::ZERO);
    }

    #[test]
    fn steps_advance_the_clock_and_command_nothing() {
        let mut lgc = Lgc::new();
        let c = lgc.step(Duration::from_millis(20), &Sensors::default());
        assert_eq!(c, Commands::default());
        assert_eq!(lgc.clock, Duration::from_millis(20));
    }

    #[test]
    fn the_reference_names_every_verb_noun_and_program() {
        let r = Lgc::new().reference();
        let verbs: Vec<u8> = r.verbs.iter().map(|v| v.number).collect();
        assert_eq!(
            verbs,
            [
                1, 2, 3, 4, 5, 6, 11, 12, 13, 14, 15, 16, 21, 22, 23, 24, 25, 32, 33, 34, 35, 36,
                37, 57
            ]
        );
        let nouns: Vec<u8> = r.nouns.iter().map(|n| n.number).collect();
        assert_eq!(
            nouns,
            [
                1, 4, 5, 6, 7, 9, 11, 13, 18, 22, 25, 33, 34, 36, 37, 40, 42, 43, 45, 54, 55, 58,
                59, 60, 61, 62, 63, 64, 68, 70, 71, 72, 74, 75, 76, 79, 81, 82, 85, 89, 93
            ]
        );
        let programs: Vec<u8> = r.programs.iter().map(|p| p.number).collect();
        assert_eq!(
            programs,
            [
                0, 12, 20, 30, 32, 33, 34, 35, 40, 41, 57, 63, 64, 65, 66, 68
            ]
        );
        assert!(r.verbs.iter().all(|v| !v.name.is_empty()));
        assert!(r.programs.iter().all(|p| !p.name.is_empty()));
        for n in r.nouns {
            assert!(!n.name.is_empty());
            assert!(
                n.components.iter().all(|c| !c.name.is_empty()),
                "N{}",
                n.number
            );
        }
        let v16 = r.verbs.iter().find(|v| v.number == 16).unwrap();
        assert_eq!(v16.name, "MONITOR DECIMAL");
        let n36 = r.nouns.iter().find(|n| n.number == 36).unwrap();
        assert_eq!(n36.name, "TIME OF AGC CLOCK");
        let formats = n36.components.map(|c| (c.format.layout(), c.format.unit()));
        assert_eq!(formats, [("00XXX", "h"), ("000XX", "min"), ("0XX.XX", "s")]);
        assert_eq!((n36.base, n36.loadable), (Base::Decimal, true));
        assert_eq!(r.programs[0].name, "LGC IDLING");
        assert!(!r.is_empty());
        assert!(MockAgc::p00().reference().is_empty());
        assert_eq!(MockAgc::default().reference(), Reference::EMPTY);
    }
}
