//! The LM's wiring to the emulated computer: sensor data into counters and input channels,
//! output channels and counters back into [`Commands`].
//!
//! Inputs, each step:
//!
//! - **IMU**: the CDU counters CDUX, CDUY and CDUZ (outer, inner, middle gimbal; 2^15 counts a
//!   turn) are pulsed (PCDU/MCDU) toward the gimbal angles, at most 6,400 pulses a second on
//!   each axis, the CDU's fastest count [SRC-31]; the PIPA counters take one PINC or
//!   MINC per accelerometer pulse. Every pulse steals a memory cycle.
//! - **Landing radar**: a read starts when the program sets channel 13 bit 4 with the radar
//!   select bits 1–3 (4–6 velocity X, Y, Z; 7 altitude). After 90 ms (nine TIME5 counts, as the
//!   Virtual AGC engine has it [SRC-31]) the activity bit drops, RNRAD holds the reading and
//!   RADARUPT is requested. Velocities are counts biased by 12288 at −0.644, 1.212 and
//!   0.8668 ft/s a count (X, Y, Z); the altitude is 1.079 ft a count on the low scale, four times
//!   that on the high scale, as the program scales it [SRC-01 `CONTROLLED_CONSTANTS.agc`
//!   LVELBIAS, VXSCAL…, HSCAL; `P20-P25.agc` LRSCK doubles the reading twice]. The data-good,
//!   position and scale bits are on channel 33.
//! - **Crew**: the switches on channels 30 and 31 (inverted: 0 is present), the IMU always
//!   operating with its temperature in limits; rate-of-descent clicks set channel 16 bit 6 or 7
//!   with MARKRUPT, one at a time, 100 ms each; minimum-impulse clicks hold their channel 31 bit
//!   for 150 ms; the hand controller counters (Q-, P- and R-RHCCTR, 042–044) count the
//!   deflection when the program enables them and starts a read (channel 13 bits 8 and 9).
//!
//! Outputs, after each step:
//!
//! - **Engine**: ENGINE ON and OFF on channel 11 bits 13 and 14. THRUST (055) is taken whenever
//!   channel 14 bit 4 is set: each pulse is 12.5338 N (FMAXPOS: 3467 pulses for 43,454.68 N
//!   [SRC-01]), added to the minimum throttle the engine starts at (10%); ENGINE OFF resets it.
//!   The command stops at the hardware stop, FSAT (FMAXODD, 3841 pulses, 48,145 N), and at the
//!   minimum: at full throttle the computer sends 4096 pulses every pass to stay against the stop,
//!   and throttles back down from FMAXODD [SRC-01 `THROTTLE_CONTROL_ROUTINES.agc`].
//! - **Trim** and **LR position 2** from channel 12 bits 9–13.
//! - **RCS jets** from channels 5 and 6: bits 1–8 of channel 5 drive jets 1, 2, 5, 6, 9, 10, 13,
//!   14; of channel 6, jets 7, 3, 15, 11, 12, 8, 4, 16 (the simulation's jet table, SRC-01).
//! - **FDAI needles**: with the error counters enabled (channel 12 bit 6, no coarse align),
//!   CDUXCMD–CDUZCMD are taken while channel 14 bits 15–13 drive them, and summed.
//! - **IMU coarse alignment** (APS-124): with coarse align on (channel 12 bit 4) and the error
//!   counters enabled, CDUXCMD–CDUZCMD are taken while channel 14 bits 15–13 drive them, four
//!   CDU counts a pulse, and the drive bits released.
//! - **Landing analog displays**: ALTM (060) while channel 14 bit 3 is set, as altitude rate
//!   (bit 2 set; bit 15 of the word set for a climb) or altitude; the X-pointer from CDUSCMD
//!   (forward) and CDUTCMD (lateral) while channel 14 bits 11 and 12 drive them, with the radar
//!   error counters enabled (channel 12 bit 2). Both read `None` unless MODE SEL is at PGNCS.
//!
//! - **Rendezvous radar** (APS-103), with the radar in LGC mode (channel 33 bit 2): the antenna
//!   angles count into CDUT (trunnion) and CDUS (shaft) as the IMU's do, 2^15 counts a turn,
//!   and are zeroed while channel 12 bit 1 is set; channel 30 bit 7 says the radar CDUs are
//!   good, channel 33 bit 3 the range scale (1: high) and bit 4 data good (0: good). Reads with
//!   select code 1 (range: 9.38 ft a count, 75.04 on the high scale) and 2 (range rate:
//!   17,000 less the rate over 0.6278 ft/s) answer through RNRAD and RADARUPT as the landing
//!   radar's do [SRC-01 `RADAR_LEADIN_ROUTINES.agc`, `P20-P25.agc`].
//! - **Translation controller**: channel 31 bits 7–12 (+X, −X, +Y, −Y, +Z, −Z; 0 when
//!   deflected).
//!
//! Outputs, besides those above: with the radar in LGC mode, CDUTCMD and CDUSCMD (taken while
//! channel 14 bits 12 and 11 drive them, the error counters enabled by channel 12 bit 2) sum into
//! the antenna's rate commands, about 0.026°/s a count up to ±384; channel 12 bit 14 enables the
//! lock-on and track. Out of LGC mode they drive the X-pointer, as in the descent.
//!
//! **The command and service modules** (APS-104), the wiring Comanche055 sees
//! ([`Spacecraft::csm`]):
//!
//! - channel 30, inverted: liftoff (bit 5), guidance release (bit 6), SPS ready (bit 3), ISS
//!   operate (bit 9), G&N control (bit 10) and the IMU temperature in limits (bit 15) present;
//!   channel 31: bit 15 low when the autopilot is fully enabled (the SC CONT switch at CMC),
//!   bit 13 low for HOLD, bit 14 for FREE, AUTO with neither [SRC-02
//!   `RCS-CSM_DIGITAL_AUTOPILOT.agc` RCSATT]; the hand controllers as on the LM; channel 33
//!   untouched;
//! - the SPS on channel 11 bit 13, on while it is set (Comanche has no engine-off bit);
//! - the SM RCS jets: channel 5 bits 1–8 the pitch and yaw jets, channel 6 bits 1–8 the roll
//!   jets, as Comanche's tables PYTABLE and RTABLE select them [SRC-02
//!   `JET_SELECTION_LOGIC.agc`], each mapped to the simulation's jet that turns the same way
//!   ([`CSM_JETS`]);
//! - the TVC: with TVC enable (channel 12 bit 8), TVCPITCH (054) and TVCYAW (053) are taken
//!   while channel 14 bits 11 and 12 release them, and summed into the actuators' commands,
//!   85.41 arc seconds a count ("1 ASCREV", [SRC-02 `TVCINITIALIZE.agc`]); the release bits
//!   drop once taken, as the counters run out; without TVC enable the commands are zero.
//!
//! Simplifications: output counters are emptied at once instead of being counted down pulse by
//! pulse; the IMU CDU zeroing is not wired; IMU coarse alignment is wired as on the LM
//! (APS-121). The rendezvous radar CDUs can be made to steal cycles as on Apollo 11
//! ([`Spacecraft::jitter`]): 6,400 pulses a second on each of CDUT and CDUS [SRC-31].

use std::collections::VecDeque;
use std::f64::consts::TAU;

use super::cpu::{Cpu, Interrupt, Sequence};
use crate::io::{
    AltitudeMeter, Commands, CrossPointerDrive, Engine, Jets, ModeControl, NEEDLE_LIMIT,
    OpticsMode, RadarPosition, Sensors, Trim, TrimDrive, VELOCITY_LIMIT,
};

/// Memory cycles a second: 1.024 MHz / 12.
const MCT_PER_SECOND: f64 = 1_024_000.0 / 12.0;
/// A radar read, 90 ms, in memory cycles.
const RADAR_CYCLES: u64 = 7_680;
/// The CDU's fastest count, one pulse every 13 memory cycles (6,400 a second) on each axis.
const CDU_CYCLES: u64 = 13;
/// How long a rate-of-descent click holds its bit, 100 ms, in memory cycles.
const ROD_CYCLES: u64 = 8_533;
/// How long a minimum-impulse click holds its bit, 150 ms, in memory cycles.
const CLICK_CYCLES: u64 = 12_800;
/// One thrust pulse, in newtons: FMAXPOS, 3467 pulses for 43,454.6769 N [SRC-01].
pub const THRUST_PULSE: f64 = 43_454.676_9 / 3467.0;
/// The throttle command's stop, in pulses above the minimum throttle: FMAXODD, 3841 pulses
/// (48,145.4 N) [SRC-01], less the minimum throttle's 373.
const THROTTLE_STOP: i32 = 3841 - 373;
/// Rated descent engine thrust, 10,500 lbf, in newtons [SRC-13 p. 7].
const RATED_THRUST: f64 = 10_500.0 * 4.448_221_615_260_5;
/// The minimum throttle the engine starts at, a fraction of rated thrust [SRC-13 p. 9].
const MINIMUM_THROTTLE: f64 = 0.1;
/// Rendezvous radar CDU pulses a second on each of CDUT and CDUS when they jitter [SRC-31].
const JITTER_RATE: f64 = 6_400.0;
/// The rendezvous radar's rate command, rad/s per error counter count (about 0.026°/s).
pub const RR_RATE_PULSE: f64 = 0.026 * std::f64::consts::PI / 180.0;
/// The rate command's limit, counts.
const RR_RATE_LIMIT: i32 = 384;
/// The rendezvous radar's range, metres a count, low and high scale.
const RR_RANGE_LOW: f64 = 9.38 * 0.3048;
/// ... on the high scale.
const RR_RANGE_HIGH: f64 = 75.04 * 0.3048;
/// The range rate's bias, counts, and its scale, ft/s a count.
const RR_RATE_BIAS: f64 = 17_000.0;
/// ... its scale.
const RR_RATE_SCALE: f64 = 0.6278;
/// One foot, in metres.
const FT: f64 = 0.3048;

/// The CDU counters CDUX, CDUY, CDUZ.
const CDUX: u16 = 0o32;
/// The rendezvous radar CDUs, CDUT and CDUS.
const CDUT: u16 = 0o35;
/// The PIPA counters PIPAX, PIPAY, PIPAZ.
const PIPAX: u16 = 0o37;
/// The hand controller counters Q-, P-, R-RHCCTR.
const Q_RHC: u16 = 0o42;
/// The radar input register.
const RNRAD: u16 = 0o46;
/// The IMU error counters CDUXCMD, CDUYCMD, CDUZCMD.
const CDUXCMD: u16 = 0o50;
/// One coarse alignment pulse, rad: four CDU counts of 2⁻¹⁵ revolution (IMUCOARS sends the
/// difference in counts shifted right twice).
const COARSE_PULSE: f64 = 4.0 * TAU / 32_768.0;
/// The radar error counters CDUTCMD (lateral) and CDUSCMD (forward).
const CDUTCMD: u16 = 0o53;
/// The thrust command counter.
const THRUST: u16 = 0o55;
/// The altitude meter register.
const ALTM: u16 = 0o60;

/// A channel bit held for a while, then let go.
#[derive(Debug, Clone, Copy)]
struct Hold {
    channel: u16,
    bits: u16,
    until: u64,
}

/// Comanche055's jet bits, channel 5 then channel 6, as the simulation's jet numbers
/// (the simulation's `csm::jet` table): the jet that turns the spacecraft the way Comanche's
/// tables say the bit does (APS-104).
pub const CSM_JETS: [[u8; 8]; 2] = [
    // +X+pitch (A), −X−pitch (A), −X+pitch (C), +X−pitch (C), +X+yaw, −X−yaw, −X+yaw, +X−yaw.
    [1, 2, 10, 9, 13, 14, 6, 5],
    // +roll, −roll on B and D, then on A and C.
    [7, 8, 15, 16, 3, 4, 11, 12],
];

/// One TVC actuator count, rad: 85.41 arc seconds [SRC-02].
pub const TVC_COUNT: f64 = 85.41 / 3600.0 * std::f64::consts::PI / 180.0;

/// GYROCMD, the gyro torquing pulses to send (APS-112).
const GYROCMD: u16 = 0o47;
/// One gyro torquing pulse every this many memory cycles: 3,200 a second [SRC-02 IMUPULSE].
const GYRO_CYCLES: u64 = 27;
/// One gyro torquing pulse, rad: 2⁻²¹ revolution [SRC-02].
pub const GYRO_PULSE: f64 = TAU / 2_097_152.0;
pub use crate::simplified::p52::{SHAFT_COUNT, TRUNNION_COUNT};

/// TVCYAW, the yaw actuator's output counter (the optics CDU's on the LM).
const TVCYAW: u16 = 0o53;
/// TVCPITCH, the pitch actuator's output counter.
const TVCPITCH: u16 = 0o54;

/// What the spacecraft side of the wiring keeps between steps.
#[derive(Debug, Clone, Default)]
pub struct Spacecraft {
    /// Whether this is the command module's wiring (APS-104).
    csm: bool,
    /// The TVC actuators' commands, counts, pitch and yaw.
    tvc: [i32; 2],
    /// The CDU counts the gimbal angles call for, X, Y, Z.
    cdu: [i32; 3],
    /// The CDU pulses still to send, X, Y, Z.
    cdu_pending: [i32; 3],
    /// The last CDU pulse slot.
    cdu_slot: u64,
    /// The last radar data, for the reads to come.
    radar: crate::io::LandingRadar,
    /// The hand controller deflection, for the reads to come: roll (P), pitch (Q), yaw (R).
    rhc: [i32; 3],
    /// When the current radar read started.
    radar_since: Option<u64>,
    /// Channel bits held for a while: rate-of-descent and minimum-impulse clicks.
    holds: Vec<Hold>,
    /// Rate-of-descent clicks waiting, as their channel 16 bit.
    rod: VecDeque<u16>,
    /// Thrust pulses summed since ENGINE OFF.
    throttle: i32,
    /// The IMU error counters' content, X, Y, Z.
    needles: [i32; 3],
    /// The X-pointer drive (lateral, forward), once driven.
    cross: Option<[i32; 2]>,
    /// The altitude meter, once driven.
    meter: Option<AltitudeMeter>,
    /// Whether MODE SEL is at PGNCS.
    pgncs: bool,
    /// The rendezvous radar CDU jitter: since when, and pulses sent.
    jitter: Option<(u64, u64)>,
    /// The rendezvous radar's last data.
    rr: crate::io::RendezvousRadar,
    /// The radar CDU counts the antenna angles call for, T and S.
    rr_cdu: [i32; 2],
    /// The radar CDU pulses still to send, T and S.
    rr_pending: [i32; 2],
    /// The antenna rate commands, counts, T and S.
    rr_rate: [i32; 2],
    /// The gyro torquing pulses sent since the last step, X, Y and Z (APS-112).
    gyro: [i32; 3],
    /// The last gyro pulse slot.
    gyro_slot: u64,
}

impl Spacecraft {
    /// The command module's wiring instead of the LM's (APS-104).
    pub fn csm(&mut self) {
        self.csm = true;
    }

    /// Sets the IMU CDU counters to `cdu` at once, as if they had always read it: for a
    /// spacecraft turned outside the simulation (APS-112).
    pub fn set_imu_cdus(&mut self, cpu: &mut Cpu, cdu: crate::io::Cdu) {
        for (axis, angle) in [cdu.outer, cdu.inner, cdu.middle].into_iter().enumerate() {
            let counts = ((angle / TAU * 32768.0).round() as i64).rem_euclid(32768) as i32;
            self.cdu[axis] = counts;
            self.cdu_pending[axis] = 0;
            cpu.set_erasable(0, usize::from(CDUX + axis as u16), counts as u16);
        }
    }

    /// The IMU CDU counters' angles, rad.
    pub fn imu_cdus(&self) -> crate::io::Cdu {
        let angle = |counts: i32| f64::from(counts) / 32768.0 * TAU;
        crate::io::Cdu {
            outer: angle(self.cdu[0]),
            inner: angle(self.cdu[1]),
            middle: angle(self.cdu[2]),
        }
    }

    /// Makes the rendezvous radar CDUs steal cycles, as their unsynchronised power supplies did on
    /// Apollo 11, or stops them.
    pub fn jitter(&mut self, on: bool, cpu: &Cpu) {
        self.jitter = on.then(|| self.jitter.unwrap_or((cpu.cycles(), 0)));
    }

    /// Whether the rendezvous radar CDUs steal cycles.
    #[must_use]
    pub fn jittering(&self) -> bool {
        self.jitter.is_some()
    }

    /// Applies one step's sensor data.
    pub fn sense(&mut self, cpu: &mut Cpu, sensors: &Sensors) {
        if self.csm {
            self.sense_csm(cpu, sensors);
            return;
        }
        let crew = &sensors.crew;
        // Channel 30, inverted: a bit is 0 when its signal is present.
        let mut ch30 = cpu.channel(0o30);
        for (bit, present) in [
            (0o1, crew.abort),
            (0o4, crew.engine_armed),
            (0o10, crew.abort_stage),
            (0o20, crew.auto_throttle),
            (0o40, crew.mode_select_pgncs),
            (0o400, true),
            (0o1000, crew.lgc_in_control),
            (0o40000, true),
        ] {
            ch30 = if present { ch30 & !bit } else { ch30 | bit };
        }
        // Bit 7, RR CDU fail: 1 when the radar CDUs are good.
        cpu.set_channel(0o30, ch30 | 0o100);
        self.pgncs = crew.mode_select_pgncs;
        if !self.pgncs {
            self.cross = None;
            self.meter = None;
        }
        // Channel 31: the mode control switch, the controller out of detent, held clicks.
        let mut ch31 = 0o77777;
        match crew.mode_control {
            ModeControl::Off => {}
            ModeControl::AttitudeHold => ch31 &= !0o10000,
            ModeControl::Auto => ch31 &= !0o20000,
        }
        if crew.rhc.out_of_detent() {
            ch31 &= !0o40000;
        }
        let thc = crew.thc;
        for (axis, plus, minus) in [
            (thc.x, 0o100, 0o200),
            (thc.y, 0o400, 0o1000),
            (thc.z, 0o2000, 0o4000),
        ] {
            if axis > 0 {
                ch31 &= !plus;
            } else if axis < 0 {
                ch31 &= !minus;
            }
        }
        cpu.set_channel(0o31, ch31);
        for (clicks, plus, minus) in [
            (crew.rhc_clicks.pitch, 0o1, 0o2),
            (crew.rhc_clicks.yaw, 0o4, 0o10),
            (crew.rhc_clicks.roll, 0o20, 0o40),
        ] {
            if clicks != 0 {
                let bits = if clicks > 0 { plus } else { minus };
                self.hold(0o31, bits, cpu.cycles() + CLICK_CYCLES);
            }
        }
        self.apply_holds(cpu);
        for _ in 0..crew.rod_clicks.unsigned_abs() {
            self.rod
                .push_back(if crew.rod_clicks > 0 { 0o40 } else { 0o100 });
        }
        // The AOT's MARK X, MARK Y and MARK REJECT on channel 16 bits 3, 4 and 5, with MARKRUPT
        // (APS-124) [SRC-01 `AOTMARK.agc` MARKRUPT].
        let aot = &sensors.optics;
        for (pressed, bit) in [(aot.mark, 0o4), (aot.mark_y, 0o10), (aot.reject, 0o20)] {
            if pressed {
                self.rod.push_back(bit);
            }
        }
        self.rhc = [crew.rhc.roll, crew.rhc.pitch, crew.rhc.yaw];
        // Channel 33 bits 5–9, inverted.
        let radar = sensors.radar;
        let mut ch33 = cpu.channel(0o33);
        for (bit, present) in [
            (0o20, radar.range_good),
            (0o40, radar.position == RadarPosition::One),
            (0o100, radar.position == RadarPosition::Two),
            (0o200, radar.velocity_good),
            (0o400, radar.low_scale),
        ] {
            ch33 = if present { ch33 & !bit } else { ch33 | bit };
        }
        // Bits 2–4: the rendezvous radar in LGC mode, its low scale and data good, inverted.
        let rr = sensors.rendezvous_radar;
        for (bit, present) in [(0o2, rr.auto), (0o4, !rr.high_scale), (0o10, rr.data_good)] {
            ch33 = if present { ch33 & !bit } else { ch33 | bit };
        }
        cpu.set_channel(0o33, ch33);
        self.radar = radar;
        self.rr = rr;
        if !rr.auto {
            self.rr_rate = [0; 2];
        }
        // The radar CDUs: zeroed while channel 12 bit 1 is set, else counting to the angles.
        if cpu.channel(0o12) & 0o1 != 0 {
            self.rr_cdu = [0; 2];
            self.rr_pending = [0; 2];
            cpu.set_erasable(0, usize::from(CDUT), 0);
            cpu.set_erasable(0, usize::from(CDUT + 1), 0);
        } else if rr.auto {
            for (axis, angle) in [rr.trunnion, rr.shaft].into_iter().enumerate() {
                let target = (angle / TAU * 32768.0).round() as i64;
                let delta = (target - i64::from(self.rr_cdu[axis])).rem_euclid(32768);
                let delta = if delta >= 16384 { delta - 32768 } else { delta } as i32;
                self.rr_pending[axis] += delta;
                self.rr_cdu[axis] = (self.rr_cdu[axis] + delta).rem_euclid(32768);
            }
        }
        self.imu(cpu, sensors);
    }

    /// The command module's switches, hand controllers and IMU.
    fn sense_csm(&mut self, cpu: &mut Cpu, sensors: &Sensors) {
        let crew = &sensors.crew;
        // Channel 30, inverted: SPS ready, liftoff, guidance release, ISS operate, G&N control
        // and the temperature in limits present; everything else absent. On the pad (APS-121)
        // the lift-off discrete is absent until lift-off.
        let liftoff = if crew.on_pad { 0 } else { 0o20 };
        let present = 0o4 | liftoff | 0o40 | 0o400 | 0o1000 | 0o40000;
        cpu.set_channel(0o30, 0o77777 & !present);
        let mut ch31 = 0o77777;
        match crew.mode_control {
            ModeControl::Off => {}
            ModeControl::AttitudeHold => ch31 &= !(0o40000 | 0o10000),
            ModeControl::Auto => ch31 &= !0o40000,
        }
        let thc = crew.thc;
        for (axis, plus, minus) in [
            (thc.x, 0o100, 0o200),
            (thc.y, 0o400, 0o1000),
            (thc.z, 0o2000, 0o4000),
        ] {
            if axis > 0 {
                ch31 &= !plus;
            } else if axis < 0 {
                ch31 &= !minus;
            }
        }
        cpu.set_channel(0o31, ch31);
        self.optics(cpu, &sensors.optics);
        self.imu(cpu, sensors);
    }

    /// The command module's optics (APS-112): the mode switch on channel 33 bits 4 and 5
    /// (active low: bit 5 at CMC, bit 4 at ZERO), MARK and MARK REJECT on channel 16 bits 6 and
    /// 7 with KEYRUPT2, and the optics CDUs: CDUT counts the trunnion at 90° over 2^15, CDUS
    /// the shaft at a turn over 2^15, both zeroed while channel 12 bit 1 is set. The radar's
    /// CDU fields of the LM carry them.
    fn optics(&mut self, cpu: &mut Cpu, optics: &crate::io::Optics) {
        let mut ch33 = cpu.channel(0o33) | 0o30;
        match optics.mode {
            OpticsMode::Zero => ch33 &= !0o10,
            OpticsMode::Cmc => ch33 &= !0o20,
            OpticsMode::Manual => {}
        }
        cpu.set_channel(0o33, ch33);
        if optics.mark {
            self.rod.push_back(0o40);
        }
        if optics.reject {
            self.rod.push_back(0o100);
        }
        let targets = [
            (optics.trunnion / TRUNNION_COUNT).round() as i64,
            (optics.shaft / SHAFT_COUNT).round() as i64,
        ];
        if cpu.channel(0o12) & 0o1 != 0 {
            // Zeroing: the CDUs send no counts, the software writes the counters (ZEROPCDU:
            // CDUS 0, CDUT −19.775°), and they count the optics' moves from here.
            for (axis, target) in targets.into_iter().enumerate() {
                self.rr_cdu[axis] = target.rem_euclid(32768) as i32;
                self.rr_pending[axis] = 0;
            }
            return;
        }
        for (axis, target) in targets.into_iter().enumerate() {
            let delta = (target - i64::from(self.rr_cdu[axis])).rem_euclid(32768);
            let delta = if delta >= 16384 { delta - 32768 } else { delta } as i32;
            self.rr_pending[axis] += delta;
            self.rr_cdu[axis] = (self.rr_cdu[axis] + delta).rem_euclid(32768);
        }
    }

    /// The IMU: CDU pulses toward the gimbal angles, PIPA pulses.
    fn imu(&mut self, cpu: &mut Cpu, sensors: &Sensors) {
        let cdu = sensors.imu.cdu;
        for (axis, angle) in [cdu.outer, cdu.inner, cdu.middle].into_iter().enumerate() {
            let target = (angle / TAU * 32768.0).round() as i64;
            let delta = (target - i64::from(self.cdu[axis])).rem_euclid(32768);
            let delta = if delta >= 16384 { delta - 32768 } else { delta } as i32;
            self.cdu_pending[axis] += delta;
            self.cdu[axis] = (self.cdu[axis] + delta).rem_euclid(32768);
        }
        for (axis, &pulses) in sensors.imu.pipa.iter().enumerate() {
            let sequence = if pulses > 0 {
                Sequence::Pinc
            } else {
                Sequence::Minc
            };
            for _ in 0..pulses.unsigned_abs() {
                cpu.count(PIPAX + axis as u16, sequence);
            }
        }
    }

    /// Holds `bits` of `channel` (low on the inverted channel 31, high on channel 16) until
    /// `until`.
    fn hold(&mut self, channel: u16, bits: u16, until: u64) {
        self.holds.push(Hold {
            channel,
            bits,
            until,
        });
    }

    /// Puts the held bits on their channels.
    fn apply_holds(&self, cpu: &mut Cpu) {
        for hold in &self.holds {
            let word = cpu.channel(hold.channel);
            let word = if hold.channel == 0o16 {
                word | hold.bits
            } else {
                word & !hold.bits
            };
            cpu.set_channel(hold.channel, word);
        }
    }

    /// What the hardware does between two memory cycles: lets go of held bits, completes radar
    /// reads and hand controller reads, sends rate-of-descent clicks and jitter pulses.
    pub fn tick(&mut self, cpu: &mut Cpu) {
        let now = cpu.cycles();
        if !self.holds.is_empty() {
            let mut released = false;
            self.holds.retain(|hold| {
                let done = now >= hold.until;
                if done {
                    let word = cpu.channel(hold.channel);
                    let word = if hold.channel == 0o16 {
                        word & !hold.bits
                    } else {
                        word | hold.bits
                    };
                    cpu.set_channel(hold.channel, word);
                    released = true;
                }
                !done
            });
            if released {
                self.apply_holds(cpu);
            }
        }
        if !self.rod.is_empty() && !self.holds.iter().any(|hold| hold.channel == 0o16) {
            let bit = self.rod.pop_front().unwrap_or(0o40);
            self.hold(0o16, bit, now + ROD_CYCLES);
            self.apply_holds(cpu);
            cpu.request(Interrupt::Key2);
        }
        if (self.cdu_pending != [0; 3] || self.rr_pending != [0; 2])
            && now / CDU_CYCLES != self.cdu_slot
        {
            self.cdu_slot = now / CDU_CYCLES;
            for (axis, pending) in self.rr_pending.iter_mut().enumerate() {
                if *pending != 0 {
                    let sequence = if *pending > 0 {
                        Sequence::Pcdu
                    } else {
                        Sequence::Mcdu
                    };
                    cpu.count(CDUT + axis as u16, sequence);
                    *pending -= pending.signum();
                }
            }
            for (axis, pending) in self.cdu_pending.iter_mut().enumerate() {
                if *pending != 0 {
                    let sequence = if *pending > 0 {
                        Sequence::Pcdu
                    } else {
                        Sequence::Mcdu
                    };
                    cpu.count(CDUX + axis as u16, sequence);
                    *pending -= pending.signum();
                }
            }
        }
        if now / GYRO_CYCLES != self.gyro_slot {
            self.gyro_slot = now / GYRO_CYCLES;
            let ch14 = cpu.channel(0o14);
            let axis = (ch14 >> 6) & 0o3;
            let word = cpu.erasable(0, usize::from(GYROCMD));
            // With the power on and the activity bit set, one pulse from GYROCMD to the gyro
            // selected (channel 14 bits 7 and 8), negative with bit 9.
            if ch14 & 0o1040 == 0o1040 && axis != 0 && word & 0o37777 != 0 && word & 0o40000 == 0 {
                cpu.set_erasable(0, usize::from(GYROCMD), word - 1);
                self.gyro[usize::from(axis) - 1] += if ch14 & 0o400 != 0 { -1 } else { 1 };
            }
        }
        let ch13 = cpu.channel(0o13);
        if ch13 & 0o10 == 0 {
            self.radar_since = None;
        } else {
            let since = *self.radar_since.get_or_insert(now);
            if now - since >= RADAR_CYCLES {
                self.radar_since = None;
                cpu.set_channel(0o13, ch13 & !0o10);
                cpu.set_erasable(0, usize::from(RNRAD), self.reading(ch13 & 0o7));
                cpu.request(Interrupt::Radar);
            }
        }
        if ch13 & 0o600 == 0o600 {
            cpu.set_channel(0o13, cpu.channel(0o13) & !0o400);
            // Q-RHCCTR takes pitch, P-RHCCTR roll, R-RHCCTR yaw.
            for (counter, counts) in [
                (Q_RHC, self.rhc[1]),
                (Q_RHC + 1, self.rhc[0]),
                (Q_RHC + 2, self.rhc[2]),
            ] {
                let sequence = if counts > 0 {
                    Sequence::Pinc
                } else {
                    Sequence::Minc
                };
                for _ in 0..counts.unsigned_abs() {
                    cpu.count(counter, sequence);
                }
            }
        }
        if let Some((start, sent)) = self.jitter {
            let due = ((now - start) as f64 * 2.0 * JITTER_RATE / MCT_PER_SECOND) as u64;
            for pulse in sent..due {
                // Back and forth on each counter: CDUT up, CDUS up, CDUT down, CDUS down.
                let sequence = if pulse % 4 < 2 {
                    Sequence::Pcdu
                } else {
                    Sequence::Mcdu
                };
                cpu.count(CDUT + (pulse % 2) as u16, sequence);
            }
            self.jitter = Some((start, due));
        }
    }

    /// The radar word for the select bits `select` (channel 13 bits 1–3): the rendezvous radar's
    /// range (1) or range rate (2), the landing radar's velocities (4–6) or altitude (7).
    fn reading(&self, select: u16) -> u16 {
        let radar = &self.radar;
        let rr = &self.rr;
        let counts = match select {
            1 => {
                rr.range
                    / if rr.high_scale {
                        RR_RANGE_HIGH
                    } else {
                        RR_RANGE_LOW
                    }
            }
            2 => RR_RATE_BIAS - rr.range_rate / FT / RR_RATE_SCALE,
            4..=6 => {
                let axis = usize::from(select - 4);
                let scale = [-0.644, 1.212, 0.8668][axis];
                12_288.0 + radar.velocity[axis] / FT / scale
            }
            7 => radar.altitude / FT / if radar.low_scale { 1.079 } else { 4.0 * 1.079 },
            _ => 0.0,
        };
        counts.round().clamp(0.0, 32_767.0) as u16
    }

    /// The commands on the output channels and counters after a step.
    pub fn command(&mut self, cpu: &mut Cpu) -> Commands {
        if self.csm {
            return self.command_csm(cpu);
        }
        let ch11 = cpu.channel(0o11);
        let ch12 = cpu.channel(0o12);
        let ch14 = cpu.channel(0o14);
        let engine = match (ch11 & 0o10000 != 0, ch11 & 0o20000 != 0) {
            (_, true) => Engine::Off,
            (true, false) => Engine::On,
            _ => Engine::NoCommand,
        };
        if engine == Engine::Off {
            self.throttle = 0;
            take(cpu, THRUST);
        } else if ch14 & 0o10 != 0 {
            self.throttle = (self.throttle + take(cpu, THRUST)).clamp(0, THROTTLE_STOP);
        }
        let thrust = (MINIMUM_THROTTLE + f64::from(self.throttle) * THRUST_PULSE / RATED_THRUST)
            .clamp(0.0, 1.0);
        let trim = |minus: u16, plus: u16| match (ch12 & minus != 0, ch12 & plus != 0) {
            (true, false) => Trim::Minus,
            (false, true) => Trim::Plus,
            _ => Trim::Hold,
        };
        let mut jets = Jets::NONE;
        for (channel, numbers) in [
            (0o5, [1, 2, 5, 6, 9, 10, 13, 14]),
            (0o6, [7, 3, 15, 11, 12, 8, 4, 16]),
        ] {
            let word = cpu.channel(channel);
            for (bit, number) in numbers.into_iter().enumerate() {
                if word & 1 << bit != 0 {
                    jets = jets.with(number);
                }
            }
        }
        if ch12 & 0o40 != 0 && ch12 & 0o10 == 0 {
            let limit = i32::from(NEEDLE_LIMIT);
            for (axis, needle) in self.needles.iter_mut().enumerate() {
                if ch14 & (0o40000 >> axis) != 0 {
                    *needle = (*needle + take(cpu, CDUXCMD + axis as u16)).clamp(-limit, limit);
                }
            }
        } else if ch12 & 0o40 == 0 {
            self.needles = [0; 3];
        }
        let mut coarse = [0.0; 3];
        if ch12 & 0o50 == 0o50 {
            for (axis, turn) in coarse.iter_mut().enumerate() {
                if ch14 & (0o40000 >> axis) != 0 {
                    *turn = f64::from(take(cpu, CDUXCMD + axis as u16)) * COARSE_PULSE;
                }
            }
            cpu.set_channel(0o14, cpu.channel(0o14) & !0o70000);
        }
        if self.rr.auto {
            if ch12 & 0o2 == 0 {
                self.rr_rate = [0; 2];
            }
            // CDUTCMD while bit 12 drives T, CDUSCMD while bit 11 drives S.
            for (axis, drive) in [(0, 0o4000), (1, 0o2000)] {
                if ch12 & 0o2 != 0 && ch14 & drive != 0 {
                    self.rr_rate[axis] = (self.rr_rate[axis] + take(cpu, CDUTCMD + axis as u16))
                        .clamp(-RR_RATE_LIMIT, RR_RATE_LIMIT);
                }
            }
        } else if self.pgncs && ch12 & 0o2 != 0 {
            for (axis, drive) in [(0, 0o4000), (1, 0o2000)] {
                if ch14 & drive != 0 {
                    let limit = i32::from(VELOCITY_LIMIT);
                    let cross = self.cross.get_or_insert([0; 2]);
                    cross[axis] =
                        (cross[axis] + take(cpu, CDUTCMD + axis as u16)).clamp(-limit, limit);
                }
            }
        }
        if self.pgncs && ch14 & 0o4 != 0 {
            let word = cpu.erasable(0, usize::from(ALTM));
            cpu.set_erasable(0, usize::from(ALTM), 0);
            let meter = self.meter.get_or_insert_with(AltitudeMeter::default);
            if ch14 & 0o2 != 0 {
                let rate = (word & 0o37777) as i16;
                meter.rate = if word & 0o40000 != 0 { rate } else { -rate };
            } else {
                meter.altitude = word;
            }
        }
        Commands {
            engine,
            thrust,
            trim: TrimDrive {
                pitch: trim(0o400, 0o1000),
                roll: trim(0o2000, 0o4000),
            },
            jets,
            radar_position2: ch12 & 0o10000 != 0,
            needles: self.needles.map(|n| n as i16),
            altitude_meter: self.meter,
            cross_pointer: self.cross.map(|[lateral, forward]| CrossPointerDrive {
                forward: forward as i16,
                lateral: lateral as i16,
            }),
            rendezvous_radar: self.radar_drive(ch12),
            tvc: [0.0; 2],
            // The lunar surface alignment's torquing and coarse alignment (APS-124).
            gyro: std::mem::take(&mut self.gyro).map(|p| f64::from(p) * GYRO_PULSE),
            coarse,
            ..Commands::default()
        }
    }
}

impl Spacecraft {
    /// The command module's commands: the SPS, the SM RCS jets, the TVC and the FDAI needles.
    fn command_csm(&mut self, cpu: &mut Cpu) -> Commands {
        let ch11 = cpu.channel(0o11);
        let ch12 = cpu.channel(0o12);
        let ch14 = cpu.channel(0o14);
        let engine = if ch11 & 0o10000 != 0 {
            Engine::On
        } else {
            Engine::Off
        };
        let mut jets = Jets::NONE;
        for (channel, numbers) in [(0o5, CSM_JETS[0]), (0o6, CSM_JETS[1])] {
            let word = cpu.channel(channel);
            for (bit, number) in numbers.into_iter().enumerate() {
                if word & 1 << bit != 0 {
                    jets = jets.with(number);
                }
            }
        }
        let mut optics = [0.0; 2];
        if ch12 & 0o200 != 0 {
            let mut released = 0;
            for (axis, counter, drive) in [(0, TVCPITCH, 0o2000), (1, TVCYAW, 0o4000)] {
                if ch14 & drive != 0 {
                    self.tvc[axis] += take(cpu, counter);
                    released |= drive;
                }
            }
            cpu.set_channel(0o14, ch14 & !released);
        } else {
            self.tvc = [0; 2];
            if ch12 & 0o2 != 0 {
                // The optics error counters (APS-112): CDUSCMD while bit 11, CDUTCMD while
                // bit 12, one CDU count of turn a pulse.
                let mut released = 0;
                for (k, counter, drive, count) in [
                    (0, CDUTCMD + 1, 0o2000, SHAFT_COUNT),
                    (1, CDUTCMD, 0o4000, TRUNNION_COUNT),
                ] {
                    if ch14 & drive != 0 {
                        optics[k] = f64::from(take(cpu, counter)) * count;
                        released |= drive;
                    }
                }
                cpu.set_channel(0o14, ch14 & !released);
            }
        }
        let gyro = std::mem::take(&mut self.gyro).map(|p| f64::from(p) * GYRO_PULSE);
        if ch12 & 0o40 != 0 && ch12 & 0o10 == 0 {
            let limit = i32::from(NEEDLE_LIMIT);
            for (axis, needle) in self.needles.iter_mut().enumerate() {
                if ch14 & (0o40000 >> axis) != 0 {
                    *needle = (*needle + take(cpu, CDUXCMD + axis as u16)).clamp(-limit, limit);
                }
            }
        } else if ch12 & 0o40 == 0 {
            self.needles = [0; 3];
        }
        // The IMU coarse alignment (APS-121, as the LM's): prelaunch (P01) and P52's.
        let mut coarse = [0.0; 3];
        if ch12 & 0o50 == 0o50 {
            for (axis, turn) in coarse.iter_mut().enumerate() {
                if ch14 & (0o40000 >> axis) != 0 {
                    *turn = f64::from(take(cpu, CDUXCMD + axis as u16)) * COARSE_PULSE;
                }
            }
            cpu.set_channel(0o14, cpu.channel(0o14) & !0o70000);
        }
        Commands {
            engine,
            jets,
            coarse,
            needles: self.needles.map(|n| n as i16),
            tvc: self.tvc.map(|c| f64::from(c) * TVC_COUNT),
            optics,
            gyro,
            ..Commands::default()
        }
    }

    /// The rendezvous radar drive: the error counters' rates, and track enabled (channel 12
    /// bit 14). Nothing out of LGC mode.
    fn radar_drive(&self, ch12: u16) -> crate::io::RadarDrive {
        if !self.rr.auto {
            return crate::io::RadarDrive::default();
        }
        crate::io::RadarDrive {
            error_counters: ch12 & 0o2 != 0,
            trunnion_rate: f64::from(self.rr_rate[0]) * RR_RATE_PULSE,
            shaft_rate: f64::from(self.rr_rate[1]) * RR_RATE_PULSE,
            track: ch12 & 0o20000 != 0,
        }
    }
}

/// Empties an output counter and returns what it held, as a signed count.
fn take(cpu: &mut Cpu, counter: u16) -> i32 {
    let word = cpu.erasable(0, usize::from(counter));
    cpu.set_erasable(0, usize::from(counter), 0);
    if word & 0o40000 != 0 {
        -i32::from(!word & 0o37777)
    } else {
        i32::from(word)
    }
}

#[cfg(test)]
#[path = "spacecraft_tests.rs"]
mod tests;
