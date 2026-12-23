//! Comanche055, Apollo 11's command module program [SRC-02], on the emulator, set up for the
//! translunar cruise (APS-104).
//!
//! The computer is wired to the command and service modules ([`Computer::wire_csm`]), started
//! (a fresh start, then ten seconds for its restart tasks to settle: APS-114 research R6), and
//! given the DAP data the crew keyed with V48 (N46 configuration CSM/LM, the four quads; N47 the
//! two weights; N48 the trims). The ground's loads are then written into erasable memory, as the
//! pad loads and the uplinks of the flight were:
//!
//! - the CSM's state vector (and the LM's, docked: the same), Earth-centred, rectified at its
//!   epoch, with MOONFLAG and CMOONFLG clear [SRC-02 `ERASABLE_ASSIGNMENTS.agc` RRECTCSM…XKEPCSM];
//! - REFSMMAT, and REFSMFLG set;
//! - the lunar and solar ephemerides: TIMEMO, VECOEM (the Moon's position, a ninth-degree
//!   polynomial in time), RESO, VESO and OMEGAES (the Sun's), with TEPHEM [SRC-02
//!   `LUNAR_AND_SOLAR_EPHEMERIDES_SUBROUTINES.agc`]; the simulation fits them to its own
//!   ephemerides ([`Ephemeris`]);
//! - the clock, TIME2 and TIME1, at the ground elapsed time.
//!
//! Erasable addresses are written `bank << 8 | offset`, the offset within the bank's 256 words.

use std::time::Duration;

use super::computer::Computer;
use crate::Agc;
use crate::dsky::{Display, Input, Key};
use crate::io::{Commands, Optics, OpticsMode, Sensors};
use crate::reference::Reference;

/// STATE (FLAGWRD0), with MOONFLAG at bit 12.
const STATE: u16 = 0o74;
/// FLAGWRD3, with REFSMFLG at bit 13.
const FLAGWRD3: u16 = 0o77;
/// FLAGWRD8, with CMOONFLG at bit 12.
const FLAGWRD8: u16 = 0o104;
/// MOONFLAG: the Moon is the sphere of influence.
const MOONFLAG: u16 = 0o4000;
/// CMOONFLG: the permanent CSM state vector is in the Moon's sphere.
const CMOONFLG: u16 = 0o4000;
/// REFSMFLG: REFSMMAT good.
const REFSMFLG: u16 = 0o10000;
/// OPTMODES, unswitched 1331: the optics modes; bit 10 once zeroed since the last fresh start.
const OPTMODES: u16 = 2 << 8 | 0o331;
/// THETAD, unswitched 1155: the attitude the DAP holds, CDU counts of X, Y and Z.
const THETAD: u16 = 2 << 8 | 0o155;
/// EMSALT, E4,1417: the 0.05 g altitude for P61's EMS data, m B29 (APS-105).
const EMSALT: u16 = 4 << 8 | 0o17;
/// LADPAD, E6,1407: the CM's nominal L/D, single precision.
const LADPAD: u16 = 6 << 8 | 0o7;
/// LODPAD, E6,1410: the final phase's L/D.
const LODPAD: u16 = 6 << 8 | 0o10;
/// ALFAPAD, E6,1411: the trim angle of attack / 180°.
const ALFAPAD: u16 = 6 << 8 | 0o11;
/// LAT(SPL), E7,1400, then LNG(SPL), E7,1402: the splash target / 360°, double precision.
const LAT_SPL: u16 = 7 << 8;
/// AZO, E3,1711: the Earth's angle at GET 0, revolutions B0 (the entry's lat/long).
const AZO: u16 = 3 << 8 | 0o311;
/// UNITW, E3,1713: the Earth's polar axis, full unit vector B0.
const UNITW: u16 = 3 << 8 | 0o313;
/// RN, VN, PIPTIME, GDT/2, unswitched 1170: average-G's state (m B29, m/cs B7, cs B28,
/// m/cs B7).
const RN: u16 = 2 << 8 | 0o170;
/// RN1, VN1, PIPTIME1, unswitched 1231: average-G's next state.
const RN1: u16 = 2 << 8 | 0o231;
/// AZIMUTH, E5,1400: the vehicle's body Z axis (ZNB) azimuth on the pad, revolutions B0
/// (APS-121) [SRC-02 `IMU_CALIBRATION_AND_ALIGNMENT.agc` "AZIMUTH-DP-OF ZNB OF VEHICLE"].
const AZIMUTH: u16 = 5 << 8;
/// LATITUDE, E5,1402: the pad's geodetic latitude, revolutions B0.
const LATITUDE: u16 = 5 << 8 | 0o002;
/// LAUNCHAZ, E5,1633: the stable member X axis's azimuth, revolutions B0 ("NOM=.2").
const LAUNCHAZ: u16 = 5 << 8 | 0o233;
/// PADLONG, unswitched 1263: the pad's longitude, revolutions B0 [SRC-02 `P11.agc`].
const PADLONG: u16 = 2 << 8 | 0o263;
/// PGNCSALT, unswitched 1272: the guidance system's altitude, m B29.
const PGNCSALT: u16 = 2 << 8 | 0o272;
/// MODREG, unswitched 1011: the major mode, octal; 77777 when none.
const MODREG: u16 = 0o1011;
/// The crew's pace on the keyboard, s a key.
const KEY_PACE: f64 = 0.5;
/// The time P01 takes to coarse-align and settle into P02 on the pad, s (about 25 s, APS-121
/// research R6).
const PRELAUNCH: f64 = 40.0;
/// The Earth's gravitational parameter, m³/s².
const MU_EARTH: f64 = 3.986_004_418e14;
/// The Moon's, m³/s² [SRC-02 MUM] (APS-122).
const MU_MOON: f64 = 4.902_778_0e12;
/// TIME2, then TIME1.
const TIME2: u16 = 0o24;
/// RRECTCSM, E3,1554: the CSM's permanent state vector, then the conic and Encke variables.
const RRECTCSM: u16 = 3 << 8 | 0o154;
/// RRECTLEM, E3,1626: the LM's.
const RRECTLEM: u16 = 3 << 8 | 0o226;
/// TEPHEM, E3,1706: the launch time from the ephemeris epoch, cs, triple precision B-42.
const TEPHEM: u16 = 3 << 8 | 0o306;
/// REFSMMAT, E3,1735.
const REFSMMAT: u16 = 3 << 8 | 0o335;
/// TIMEMO, E4,1433: the ephemeris polynomial's centre, cs, triple precision B-42.
const TIMEMO: u16 = 4 << 8 | 0o33;
/// VECOEM, E4,1436: the Moon's polynomial, ten vectors, the highest power first.
const VECOEM: u16 = 4 << 8 | 0o36;
/// RESO, E4,1532: the Sun's position at TIMEMO, m B-38.
const RESO: u16 = 4 << 8 | 0o132;
/// VESO, E4,1540: the Sun's velocity at TIMEMO, m/cs B-9.
const VESO: u16 = 4 << 8 | 0o140;
/// OMEGAES, E4,1546: the Sun's angular rate, rev/cs B+26.
const OMEGAES: u16 = 4 << 8 | 0o146;

/// The ground's lunar and solar ephemerides, in the units the simulation uses; [`Comanche`]
/// scales them [SRC-02 `LUNAR_AND_SOLAR_EPHEMERIDES_SUBROUTINES.agc`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ephemeris {
    /// The launch time from the ephemeris epoch (TEPHEM), s.
    pub tephem: f64,
    /// The centre of the polynomial's range, from the same epoch (TIMEMO), s.
    pub timemo: f64,
    /// The Moon's position, Earth-centred, as a polynomial in `u = τ / 2^26` with τ the time
    /// from TIMEMO in centiseconds: coefficients of `u^0` to `u^9`, m.
    pub moon: [[f64; 3]; 10],
    /// The Sun's position at TIMEMO, m (RESO).
    pub sun: [f64; 3],
    /// The Sun's velocity at TIMEMO, m/s (VESO).
    pub sun_velocity: [f64; 3],
}

/// What the ground loads before the cruise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setup {
    /// The spacecraft's position, reference frame (Earth-centred inertial), m.
    pub position: [f64; 3],
    /// Its velocity, m/s.
    pub velocity: [f64; 3],
    /// REFSMMAT: the stable member's axes in the reference frame, one per row.
    pub refsmmat: [[f64; 3]; 3],
    /// Ground elapsed time of the state and of the start, s.
    pub get: f64,
    /// The command and service modules' weight, lb (N47 R1).
    pub csm_weight: f64,
    /// The LM's weight, lb (N47 R2).
    pub lm_weight: f64,
    /// The lunar and solar ephemerides.
    pub ephemeris: Ephemeris,
    /// The entry's pad loads, for phase 09 (APS-105).
    pub entry: Option<EntryPad>,
    /// The launch's pad loads, for phase 01 (APS-121).
    pub launch: Option<LaunchPad>,
    /// Whether the state vector is Moon-centred (phase 03, APS-122): `position` and `velocity`
    /// are then relative to the Moon.
    pub moon: bool,
}

/// The launch's pad loads (APS-121) [SRC-02 `P11.agc`, `IMU_CALIBRATION_AND_ALIGNMENT.agc`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaunchPad {
    /// LATITUDE: the pad's geodetic latitude, degrees.
    pub latitude: f64,
    /// PADLONG: the pad's longitude, degrees east.
    pub longitude: f64,
    /// PGNCSALT: the guidance system's altitude, m.
    pub altitude: f64,
    /// LAUNCHAZ: the stable member X axis's azimuth, degrees.
    pub launch_azimuth: f64,
    /// AZIMUTH: the vehicle's body Z axis's azimuth on the pad, degrees.
    pub azimuth: f64,
    /// AZO: the Earth's angle at GET 0, revolutions.
    pub azo: f64,
}

/// The entry's pad loads (APS-105, research R10) [SRC-02 `ERASABLE_ASSIGNMENTS.agc`,
/// `ENTRY_LEXICON.agc`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntryPad {
    /// LADPAD: the CM's nominal lift-to-drag ratio.
    pub lad: f64,
    /// LODPAD: the final phase's lift-to-drag ratio.
    pub lod: f64,
    /// ALFAPAD: the hypersonic trim angle of attack, degrees, negative (Comanche's convention,
    /// from the heat shield's axis).
    pub alpha: f64,
    /// EMSALT: the altitude of 0.05 g, m.
    pub ems_altitude: f64,
    /// LAT(SPL) and LNG(SPL): the splash target, degrees, east positive.
    pub target: (f64, f64),
    /// AZO: the Earth's angle from the reference X axis at GET 0, revolutions, such that
    /// AZO + WEARTH·GET is Greenwich's.
    pub azo: f64,
}

/// Comanche055 on the emulator, loaded for the cruise.
#[derive(Debug, Clone)]
pub struct Comanche {
    computer: Computer,
}

impl Comanche {
    /// Comanche055 started and loaded with `setup`.
    #[must_use]
    pub fn apollo11(setup: &Setup) -> Self {
        let mut comanche = Self::started();
        comanche.dap_data(setup);
        comanche.load(setup);
        comanche.zero_optics();
        comanche
    }

    /// Comanche055 on the pad (APS-121): started and loaded with `setup` and its launch pad
    /// loads, the optics zeroed, then V37E01E: P01 coarse-aligns the stable member from the
    /// vehicle's gimbal angles `cdu` and goes to P02, gyrocompassing, on the pad (the lift-off
    /// discrete absent), where it waits for the lift-off.
    ///
    /// The clock runs from zero through P01 and P02 (set back, it would upset the servicer's
    /// timing), and TEPHEM is set back by as long, so that the clock reads the setup's time
    /// (GET 0) from TEPHEM; P11 adds the clock's reading at lift-off to TEPHEM and zeroes the
    /// clock [SRC-02 `P11.agc`].
    #[must_use]
    pub fn apollo11_launch(setup: &Setup, cdu: crate::io::Cdu) -> Self {
        let mut comanche = Self::started();
        comanche.dap_data(setup);
        comanche.load(setup);
        comanche.zero_optics();
        let lead = 7.0 * KEY_PACE + PRELAUNCH;
        comanche.write_clock(0.0);
        let tephem = setup.ephemeris.tephem + setup.get - lead;
        comanche.write_tp(TEPHEM, tephem * 100.0 / 2f64.powi(42));
        comanche.keys("V37E01E");
        comanche.prelaunch(cdu, PRELAUNCH);
        comanche
    }

    /// Runs `seconds` on the pad: the lift-off discrete absent, the IMU CDUs from `cdu` moved by
    /// the computer's coarse alignment.
    fn prelaunch(&mut self, cdu: crate::io::Cdu, seconds: f64) {
        let mut angles = [cdu.outer, cdu.inner, cdu.middle];
        for _ in 0..(seconds / 0.02).round() as u32 {
            let sensors = Sensors {
                crew: crate::io::Crew {
                    on_pad: true,
                    ..crate::io::Crew::default()
                },
                imu: crate::io::Imu {
                    cdu: crate::io::Cdu {
                        outer: angles[0],
                        inner: angles[1],
                        middle: angles[2],
                    },
                    ..crate::io::Imu::default()
                },
                ..Sensors::default()
            };
            let commands = self.computer.step(Duration::from_millis(20), &sensors);
            for (angle, turn) in angles.iter_mut().zip(commands.coarse) {
                *angle += turn;
            }
        }
    }

    /// The major mode Comanche runs (MODREG), `None` when none.
    #[must_use]
    pub fn major_mode(&self) -> Option<u16> {
        let m = self.read(MODREG);
        (m != 0o77777).then_some(m)
    }

    /// Whether the optics were zeroed since the last fresh start (OPTMODES bit 10).
    #[must_use]
    pub fn optics_zeroed(&self) -> bool {
        self.read(OPTMODES) & 0o1000 != 0
    }

    /// Comanche055 wired to the CSM, after a fresh start and RSET, settled.
    fn started() -> Self {
        let rope = apollosim_rope::Rope::comanche055();
        let mut computer = Computer::new(Box::new(*rope.banks()));
        computer.wire_csm();
        let mut comanche = Self { computer };
        comanche.idle(2.0);
        comanche.computer.key(Key::Rset.input());
        comanche.idle(10.0);
        comanche
    }

    /// The crew's ZERO OPTICS (APS-112): the optics mode switch at ZERO for 16 s, which the
    /// computer needs before it drives the optics (alarm 120 otherwise), then at CMC.
    fn zero_optics(&mut self) {
        for (mode, seconds) in [(OpticsMode::Zero, 16.0), (OpticsMode::Cmc, 1.0)] {
            let sensors = Sensors {
                optics: Optics {
                    mode,
                    ..Optics::default()
                },
                ..Sensors::default()
            };
            for _ in 0..(seconds / 0.02_f64).round() as u32 {
                self.computer.step(Duration::from_millis(20), &sensors);
            }
        }
    }

    /// The spacecraft turned to `cdu` outside the simulation (APS-112: placed at the P52
    /// attitude): the IMU CDUs read it at once and the DAP holds it (THETAD).
    pub fn place(&mut self, cdu: crate::io::Cdu) {
        self.computer.set_imu_cdus(cdu);
        for (k, angle) in [cdu.outer, cdu.inner, cdu.middle].into_iter().enumerate() {
            let counts =
                ((angle / std::f64::consts::TAU * 32768.0).round() as i64).rem_euclid(32768) as u16;
            self.write(THETAD + k as u16, counts);
        }
    }

    /// Runs the computer `seconds`, nothing sensed.
    fn idle(&mut self, seconds: f64) {
        let steps = (seconds / 0.02).round() as u32;
        for _ in 0..steps {
            self.computer
                .step(Duration::from_millis(20), &Sensors::default());
        }
    }

    /// Keys `sequence` at the crew's pace (`V`, `N`, `E`, `P` PRO, `R` RSET, `+`, `-`, digits).
    fn keys(&mut self, sequence: &str) {
        for c in sequence.chars() {
            let key = match c {
                'V' => Key::Verb,
                'N' => Key::Noun,
                'E' => Key::Entr,
                'P' => Key::Pro,
                'R' => Key::Rset,
                '+' => Key::Plus,
                '-' => Key::Minus,
                d => Key::Digit(d.to_digit(10).unwrap_or(0) as u8),
            };
            self.computer.key(key.input());
            self.idle(KEY_PACE);
        }
    }

    /// V48, the DAP data load (R03): N46 CSM/LM docked, the four quads; N47 the weights; N48
    /// the trims as they stand. Then V46, which turns the DAP on with them.
    fn dap_data(&mut self, setup: &Setup) {
        self.keys("V48E");
        // R1's first digit: 2 the CSM and the LM docked, 1 the CSM alone (the entry).
        if setup.lm_weight > 0.0 {
            self.keys("V21E21102EV22E01111EP");
        } else {
            self.keys("V21E11102EV22E01111EP");
        }
        let weight = |w: f64| format!("+{:05}", w.round().clamp(0.0, 99_999.0) as u32);
        let n47 = format!(
            "V21E{}EV22E{}EP",
            weight(setup.csm_weight),
            weight(setup.lm_weight)
        );
        self.keys(&n47);
        self.keys("P");
        self.idle(2.0);
        // V46: the DAP takes the new data.
        self.keys("V46E");
        self.idle(2.0);
    }

    /// Writes the ground's loads.
    fn load(&mut self, setup: &Setup) {
        let e = setup.ephemeris;
        let cs = |s: f64| s * 100.0;
        self.write_tp(TEPHEM, cs(e.tephem) / 2f64.powi(42));
        self.write_tp(TIMEMO, cs(e.timemo) / 2f64.powi(42));
        for (k, coefficient) in (0u16..).zip(e.moon.iter().rev()) {
            // Descending powers: VECOEM holds u^9 first, in metres B-31.
            self.write_vector(VECOEM + 6 * k, coefficient.map(|c| c / 2f64.powi(31)));
        }
        self.write_vector(RESO, e.sun.map(|c| c / 2f64.powi(38)));
        self.write_vector(VESO, e.sun_velocity.map(|c| c / 100.0 / 2f64.powi(9)));
        let (r, v) = (e.sun, e.sun_velocity);
        let h = [
            r[1] * v[2] - r[2] * v[1],
            r[2] * v[0] - r[0] * v[2],
            r[0] * v[1] - r[1] * v[0],
        ];
        let square = |a: [f64; 3]| a.iter().map(|c| c * c).sum::<f64>();
        let rate = square(h).sqrt() / square(r);
        self.write_dp(
            OMEGAES,
            rate / std::f64::consts::TAU / 100.0 * 2f64.powi(26),
        );
        for (row, axis) in (0u16..).zip(setup.refsmmat) {
            for (column, value) in (0u16..).zip(axis) {
                self.write_dp(REFSMMAT + 6 * row + 2 * column, value / 2.0);
            }
        }
        self.write(FLAGWRD3, self.read(FLAGWRD3) | REFSMFLG);
        self.set_sphere(setup.moon);
        self.write_states(setup.get, setup.position, setup.velocity);
        self.write_clock(setup.get);
        if let Some(pad) = setup.launch {
            self.write_dp(LATITUDE, pad.latitude / 360.0);
            self.write_dp(PADLONG, pad.longitude / 360.0);
            self.write_dp(PGNCSALT, pad.altitude / 2f64.powi(29));
            self.write_dp(LAUNCHAZ, pad.launch_azimuth / 360.0);
            self.write_dp(AZIMUTH, pad.azimuth / 360.0);
            self.write_dp(AZO, pad.azo.rem_euclid(1.0));
            self.write_vector(UNITW, [0.0, 0.0, 1.0 - 2f64.powi(-28)]);
        }
        if let Some(pad) = setup.entry {
            self.write(LADPAD, Self::words::<1>(pad.lad)[0]);
            self.write(LODPAD, Self::words::<1>(pad.lod)[0]);
            self.write(ALFAPAD, Self::words::<1>(pad.alpha / 180.0)[0]);
            self.write_dp(EMSALT, pad.ems_altitude / 2f64.powi(29));
            self.write_dp(LAT_SPL, pad.target.0 / 360.0);
            self.write_dp(LAT_SPL + 2, pad.target.1 / 360.0);
            self.write_dp(AZO, pad.azo.rem_euclid(1.0));
            // The polar axis: the reference frame's Z, held just below one.
            self.write_vector(UNITW, [0.0, 0.0, 1.0 - 2f64.powi(-28)]);
        }
    }

    /// The ground's uplink after a jump: the clock set to `get` and the state vector
    /// (reference frame) written, rectified at `get`.
    pub fn uplink(&mut self, get: f64, position: [f64; 3], velocity: [f64; 3]) {
        self.uplink_about(get, position, velocity, false);
    }

    /// The ground's uplink of a state vector centred on the Moon if `moon`, else on the Earth
    /// (APS-122): CMOONFLG and MOONFLAG set to match, the vector at the lunar scaling.
    pub fn uplink_about(&mut self, get: f64, position: [f64; 3], velocity: [f64; 3], moon: bool) {
        self.set_sphere(moon);
        self.write_states(get, position, velocity);
        // Average-G running (its last PIPA reading within a cycle or two of the clock): its
        // state is written at that reading's time, moved by the jump, so that its 2 s cycle
        // keeps its phase; else at `get`.
        let lag = self.read_clock() - self.read_dp(RN + 12) * 2f64.powi(28) / 100.0;
        if (0.0..=4.0).contains(&lag) {
            let r = position.iter().map(|c| c * c).sum::<f64>().sqrt();
            let mu = self.mu();
            let g = position.map(|c| -mu * c / (r * r * r));
            let back = |k: usize| position[k] - velocity[k] * lag + 0.5 * g[k] * lag * lag;
            let earlier = [back(0), back(1), back(2)];
            let slower = [0, 1, 2].map(|k| velocity[k] - g[k] * lag);
            self.write_average_g(get - lag, earlier, slower);
        } else {
            self.write_average_g(get, position, velocity);
        }
        self.write_clock(get);
    }

    /// The clock, TIME2 and TIME1, s.
    fn read_clock(&self) -> f64 {
        let cs = (u32::from(self.read(TIME2) & 0o37777) << 14)
            | u32::from(self.read(TIME2 + 1) & 0o37777);
        f64::from(cs) / 100.0
    }

    /// Average-G's state, now and next (RN, VN, PIPTIME and RN1, VN1, PIPTIME1), and its
    /// gravity term GDT/2 for a 2 s cycle: the entry's jumps land while it runs (APS-105).
    fn write_average_g(&mut self, get: f64, position: [f64; 3], velocity: [f64; 3]) {
        let r = position.iter().map(|c| c * c).sum::<f64>().sqrt();
        for base in [RN, RN1] {
            self.write_vector(base, position.map(|c| c / 2f64.powi(29)));
            self.write_vector(base + 6, velocity.map(|c| c / 100.0 / 2f64.powi(7)));
            self.write_dp(base + 12, get * 100.0 / 2f64.powi(28));
        }
        // g·Δt/2 with Δt = 2 s, m/cs.
        let mu = self.mu();
        let gdt = position.map(|c| -mu * c / (r * r * r) / 100.0 / 2f64.powi(7));
        self.write_vector(RN + 14, gdt);
    }

    /// MOONFLAG and CMOONFLG: the Moon's sphere if `moon` (APS-122).
    fn set_sphere(&mut self, moon: bool) {
        let set = |word: u16, bit: u16| if moon { word | bit } else { word & !bit };
        self.write(STATE, set(self.read(STATE), MOONFLAG));
        self.write(FLAGWRD8, set(self.read(FLAGWRD8), CMOONFLG));
    }

    /// Whether the permanent CSM state vector is in the Moon's sphere (CMOONFLG).
    #[must_use]
    pub fn moon_centred(&self) -> bool {
        self.read(FLAGWRD8) & CMOONFLG != 0
    }

    /// The primary body's gravitational parameter, m³/s².
    fn mu(&self) -> f64 {
        if self.moon_centred() {
            MU_MOON
        } else {
            MU_EARTH
        }
    }

    /// The scaling of the permanent state vectors, powers of two of the position (m) and the
    /// velocity (m/cs): B29 and B7 about the Earth, B27 and B5 about the Moon [SRC-02
    /// `ERASABLE_ASSIGNMENTS.agc` "M B29/B27"].
    fn state_scaling(&self) -> (i32, i32) {
        if self.moon_centred() {
            (27, 5)
        } else {
            (29, 7)
        }
    }

    /// The CSM's and the LM's state vectors, centred on the primary body: positions B29 m,
    /// velocities B7 m/cs about the Earth (B27, B5 about the Moon), the epoch B28 cs.
    fn write_states(&mut self, epoch: f64, position: [f64; 3], velocity: [f64; 3]) {
        let (rs, vs) = self.state_scaling();
        for base in [RRECTCSM, RRECTLEM] {
            for i in 0..42 {
                self.write(base + i, 0);
            }
            for i in 0..3 {
                let (r, v) = (
                    position[i] / 2f64.powi(rs),
                    velocity[i] / 100.0 / 2f64.powi(vs),
                );
                let i = 2 * i as u16;
                self.write_dp(base + i, r);
                self.write_dp(base + 6 + i, v);
                self.write_dp(base + 26 + i, r);
                self.write_dp(base + 32 + i, v);
            }
            self.write_dp(base + 12, epoch * 100.0 / 2f64.powi(28));
        }
    }

    /// The CSM's state vector as the computer holds it: position (m), velocity (m/s), its
    /// epoch (s), Earth- or Moon-centred as the computer reckons it.
    #[must_use]
    pub fn csm_state(&self) -> ([f64; 3], [f64; 3], f64) {
        let mut r = [0.0; 3];
        let mut v = [0.0; 3];
        let (rs, vs) = self.state_scaling();
        for i in 0..3 {
            let k = 2 * i as u16;
            r[i] = self.read_dp(RRECTCSM + k) * 2f64.powi(rs);
            v[i] = self.read_dp(RRECTCSM + 6 + k) * 2f64.powi(vs) * 100.0;
        }
        let epoch = self.read_dp(RRECTCSM + 12) * 2f64.powi(28) / 100.0;
        (r, v, epoch)
    }

    fn read_dp(&self, address: u16) -> f64 {
        let value = |w: u16| {
            if w & 0o40000 != 0 {
                -f64::from(!w & 0o37777)
            } else {
                f64::from(w & 0o37777)
            }
        };
        value(self.read(address)) / 16384.0 + value(self.read(address + 1)) / 16384.0 / 16384.0
    }

    fn write_clock(&mut self, get: f64) {
        let centiseconds = (get * 100.0).round() as u32;
        self.write(TIME2, ((centiseconds >> 14) & 0o37777) as u16);
        self.write(TIME2 + 1, (centiseconds & 0o37777) as u16);
    }

    fn read(&self, address: u16) -> u16 {
        self.computer
            .cpu()
            .erasable(usize::from(address >> 8), usize::from(address & 0o377))
    }

    fn write(&mut self, address: u16, word: u16) {
        self.computer.cpu_mut().set_erasable(
            usize::from(address >> 8),
            usize::from(address & 0o377),
            word,
        );
    }

    /// A fraction in (−1, 1) as `N` one's-complement words of 14 bits and a sign, the most
    /// significant first, each carrying the sign.
    fn words<const N: usize>(fraction: f64) -> [u16; N] {
        let negative = fraction < 0.0;
        let mut rest = fraction.abs();
        let mut out = [0u16; N];
        for (i, word) in out.iter_mut().enumerate() {
            rest *= 16384.0;
            let whole = if i + 1 == N {
                rest.round()
            } else {
                rest.floor()
            };
            let magnitude = (whole as u16).min(0o37777);
            rest -= whole;
            *word = if negative {
                !magnitude & 0o77777
            } else {
                magnitude
            };
        }
        out
    }

    fn write_dp(&mut self, address: u16, fraction: f64) {
        let [high, low] = Self::words::<2>(fraction);
        self.write(address, high);
        self.write(address + 1, low);
    }

    fn write_tp(&mut self, address: u16, fraction: f64) {
        for (i, word) in (0u16..).zip(Self::words::<3>(fraction)) {
            self.write(address + i, word);
        }
    }

    fn write_vector(&mut self, address: u16, v: [f64; 3]) {
        for (i, c) in (0u16..).zip(v) {
            self.write_dp(address + 2 * i, c);
        }
    }

    /// The computer, to inspect it.
    #[must_use]
    pub fn computer(&self) -> &Computer {
        &self.computer
    }

    /// The computer, to debug it.
    pub fn computer_mut(&mut self) -> &mut Computer {
        &mut self.computer
    }
}

impl Agc for Comanche {
    fn key(&mut self, input: Input) {
        self.computer.key(input);
    }

    fn display(&self) -> &Display {
        self.computer.display()
    }

    fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
        self.computer.step(dt, sensors)
    }

    /// The command module's verbs, nouns and programs used in the cruise, which Comanche055
    /// has too.
    fn reference(&self) -> Reference {
        crate::simplified::cmc::REFERENCE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DAPDATR1, E6,1466.
    const DAPDATR1: u16 = 6 << 8 | 0o66;
    /// DAPDATR2, E6,1467.
    const DAPDATR2: u16 = 6 << 8 | 0o67;
    /// LEMMASS, E6,1473: kg B16.
    const LEMMASS: u16 = 6 << 8 | 0o73;
    /// CSMMASS, E6,1474: kg B16.
    const CSMMASS: u16 = 6 << 8 | 0o74;

    fn setup() -> Setup {
        let s = std::f64::consts::FRAC_1_SQRT_2;
        Setup {
            position: [7_000_000.0, -1_500_000.0, 250_000.0],
            velocity: [1_200.0, 7_300.0, -400.0],
            refsmmat: [[s, s, 0.0], [-s, s, 0.0], [0.0, 0.0, 1.0]],
            get: 9_240.0,
            csm_weight: 63_473.0,
            lm_weight: 33_294.5,
            ephemeris: Ephemeris {
                tephem: 1_000_000.0,
                timemo: 1_144_000.0,
                moon: [[0.0; 3]; 10],
                sun: [1.5e11, 0.0, 0.0],
                sun_velocity: [0.0, 29_800.0, 0.0],
            },
            entry: None,
            launch: None,
            moon: false,
        }
    }

    #[test]
    fn a_lunar_state_vector_is_held_moon_centred_at_the_lunar_scaling() {
        // 60 n.mi. above the Moon: past B27's reach at B29 it would lose 2 bits.
        let position = [1_848_500.0, -20_000.0, 3_000.0];
        let velocity = [10.0, 1_628.0, -5.0];
        let mut comanche = Comanche::apollo11(&Setup {
            position,
            velocity,
            moon: true,
            ..setup()
        });
        assert!(comanche.moon_centred());
        assert_ne!(comanche.read(STATE) & MOONFLAG, 0, "MOONFLAG");
        let (r, v, _) = comanche.csm_state();
        for i in 0..3 {
            assert!((r[i] - position[i]).abs() < 0.1, "{r:?}");
            assert!((v[i] - velocity[i]).abs() < 1e-3, "{v:?}");
        }
        // B27: the position word reads four times the B29 one.
        assert!((comanche.read_dp(RRECTCSM) * 2f64.powi(27) - position[0]).abs() < 0.1);
        // An Earth uplink clears the flags again.
        comanche.uplink(20_000.0, [8e6, 0.0, 0.0], [0.0, 7_000.0, 0.0]);
        assert!(!comanche.moon_centred());
        assert_eq!(comanche.read(STATE) & MOONFLAG, 0);
        comanche.uplink_about(21_000.0, position, velocity, true);
        let (r, _, epoch) = comanche.csm_state();
        assert!((r[0] - position[0]).abs() < 0.1 && (epoch - 21_000.0).abs() < 0.01);
        // Average-G's gravity is the Moon's: 1.43 m/s² at 60 n.mi.
        let g = -comanche.read_dp(RN + 14) * 2f64.powi(7) * 100.0;
        assert!((g - 1.435).abs() < 0.01, "{g}");
    }

    #[test]
    fn the_entry_set_up_loads_the_pad() {
        let pad = EntryPad {
            lad: 0.3,
            lod: 0.18,
            alpha: -19.94,
            ems_altitude: 88_400.0,
            target: (13.32, -169.15),
            azo: 1.25,
        };
        let comanche = Comanche::apollo11(&Setup {
            entry: Some(pad),
            lm_weight: 0.0,
            csm_weight: 26_656.5,
            ..setup()
        });
        let single = |w: u16| {
            if w & 0o40000 != 0 {
                -f64::from(!w & 0o37777) / 16384.0
            } else {
                f64::from(w) / 16384.0
            }
        };
        assert!((single(comanche.read(LADPAD)) - 0.3).abs() < 1e-4);
        assert!((single(comanche.read(LODPAD)) - 0.18).abs() < 1e-4);
        assert!((single(comanche.read(ALFAPAD)) * 180.0 + 19.94).abs() < 0.02);
        assert!((comanche.read_dp(EMSALT) * 2f64.powi(29) - 88_400.0).abs() < 1.0);
        assert!((comanche.read_dp(LAT_SPL) * 360.0 - 13.32).abs() < 1e-6);
        assert!((comanche.read_dp(LAT_SPL + 2) * 360.0 + 169.15).abs() < 1e-6);
        assert!((comanche.read_dp(AZO) - 0.25).abs() < 1e-8);
        assert!(comanche.read_dp(UNITW + 4) > 0.999_999);
        let mut comanche = comanche;
        comanche.uplink(700_000.0, [6.5e6, 0.0, 0.0], [0.0, 11_000.0, 0.0]);
        assert!((comanche.read_dp(RN) * 2f64.powi(29) - 6.5e6).abs() < 1.0);
        assert!((comanche.read_dp(RN1 + 8) * 2f64.powi(7) * 100.0 - 11_000.0).abs() < 0.01);
        let g = -comanche.read_dp(RN + 14) * 2f64.powi(7) * 100.0;
        assert!((g - 9.43).abs() < 0.01, "{g}");
        // The CSM alone: R1 11102.
        assert_eq!(comanche.read(DAPDATR1), 0o11102);
    }

    #[test]
    fn the_set_up_loads_the_state_vector_refsmmat_and_dap_data() {
        let mut comanche = Comanche::apollo11(&setup());
        let (r, v, epoch) = comanche.csm_state();
        let s = setup();
        for i in 0..3 {
            assert!((r[i] - s.position[i]).abs() < 1.0, "{r:?}");
            assert!((v[i] - s.velocity[i]).abs() < 0.01, "{v:?}");
        }
        assert!((epoch - s.get).abs() < 0.01, "{epoch}");
        let cell = |c: &Comanche, a: u16| c.read_dp(a) * 2.0;
        assert!((cell(&comanche, REFSMMAT) - s.refsmmat[0][0]).abs() < 1e-8);
        assert!((cell(&comanche, REFSMMAT + 2) - s.refsmmat[0][1]).abs() < 1e-8);
        assert!((cell(&comanche, REFSMMAT + 6) - s.refsmmat[1][0]).abs() < 1e-8);
        assert_ne!(comanche.read(FLAGWRD3) & REFSMFLG, 0, "REFSMMAT good");
        assert_eq!(comanche.read(STATE) & MOONFLAG, 0, "Earth-centred");
        // DAP data: CSM and LM docked (R1 21102), the weights in kg B16.
        assert_eq!(comanche.read(DAPDATR1), 0o21102);
        assert_eq!(comanche.read(DAPDATR2), 0o01111);
        let kg = |w: u16| f64::from(w) * 65_536.0 / 16_384.0 / 0.453_592_37;
        assert!((kg(comanche.read(CSMMASS)) - s.csm_weight).abs() < 10.0);
        assert!((kg(comanche.read(LEMMASS)) - s.lm_weight).abs() < 10.0);
        assert_eq!(comanche.computer().cpu().restarts(), 0);
        // The clock reads the GET; the uplink moves it and the state.
        comanche.uplink(20_000.0, [8e6, 0.0, 0.0], [0.0, 7_000.0, 0.0]);
        let (r, _, epoch) = comanche.csm_state();
        assert!((r[0] - 8e6).abs() < 1.0 && (epoch - 20_000.0).abs() < 0.01);
    }

    #[test]
    fn fractions_round_trip_through_their_words() {
        for f in [0.0, 0.5, -0.25, 0.123_456_789, -0.987_654_321] {
            let [h, l] = Comanche::words::<2>(f);
            let value = |w: u16| {
                if w & 0o40000 != 0 {
                    -f64::from(!w & 0o37777)
                } else {
                    f64::from(w)
                }
            };
            let back = value(h) / 16384.0 + value(l) / 16384.0 / 16384.0;
            assert!((back - f).abs() < 1e-8, "{f} {back}");
        }
    }

    #[test]
    fn on_the_pad_p01_goes_to_p02_and_the_lift_off_starts_p11() {
        let pad = LaunchPad {
            latitude: 28.6084,
            longitude: -80.6041,
            altitude: 0.0,
            launch_azimuth: 72.058,
            azimuth: 90.0,
            azo: 0.25,
        };
        let mut c = Comanche::apollo11_launch(
            &Setup {
                get: 0.0,
                launch: Some(pad),
                ..setup()
            },
            crate::io::Cdu::default(),
        );
        assert_eq!(c.major_mode(), Some(2), "P02 on the pad");
        assert!((c.read_dp(LAUNCHAZ) * 360.0 - 72.058).abs() < 1e-6);
        assert!((c.read_dp(PADLONG) * 360.0 + 80.6041).abs() < 1e-6);
        // The lift-off discrete: P11 by itself, V06N62.
        let cdu = c.computer.imu_cdus();
        let sensors = Sensors {
            imu: crate::io::Imu {
                cdu,
                ..crate::io::Imu::default()
            },
            ..Sensors::default()
        };
        for _ in 0..150 {
            c.step(Duration::from_millis(20), &sensors);
        }
        assert_eq!(c.major_mode(), Some(0o13), "P11");
        for _ in 0..400 {
            c.step(Duration::from_millis(20), &sensors);
        }
        let d = c.display();
        assert_eq!((d.verb.text(), d.noun.text()), ("06".into(), "62".into()));
        // The coarse alignment from the vehicle up, its Z axis east, to the stable member's X
        // at 72.058° and Z down: outer −17.9°, inner 90°, middle 0.
        let deg = |a: f64| a.to_degrees().rem_euclid(360.0);
        assert!((deg(cdu.outer) - (360.0 - 17.942)).abs() < 0.3, "{cdu:?}");
        assert!(
            (deg(cdu.inner) - 90.0).abs() < 0.3
                && deg(cdu.middle).min(360.0 - deg(cdu.middle)) < 0.3
        );
    }
}
