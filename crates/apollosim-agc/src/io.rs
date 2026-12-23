//! What the computer exchanges with the LM in one step: sensor data in, commands out.
//!
//! Each field names the LGC input or output channel bits it stands for, from Luminary099
//! `INPUT_OUTPUT_CHANNEL_BIT_DESCRIPTIONS.agc` (pages 54–60, SRC-01). Signals use positive logic
//! (`true` means the signal is present), although the program sensed channels 30–33 inverted.
//!
//! The interface speaks physical units where the LGC read scaled counters (gimbal angles, radar
//! data), and hardware counts where the hardware delivered pulses (accelerometers, switch clicks):
//! see `docs/adr/0001-agc-trait.md`.

/// One step's sensor data. The default is neutral: everything zero, off or absent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sensors {
    /// The inertial measurement unit.
    pub imu: Imu,
    /// The landing radar.
    pub radar: LandingRadar,
    /// The crew's switches and controllers.
    pub crew: Crew,
    /// The rendezvous radar (APS-103).
    pub rendezvous_radar: RendezvousRadar,
    /// The command module's optics (APS-112).
    pub optics: Optics,
}

/// The optics mode switch of the command module (APS-112) [SRC-02 T4RUPT: channel 33 bits 4 and
/// 5, active low: bit 5 low at CMC, bit 4 low at ZERO, both high at MANUAL].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpticsMode {
    /// ZERO: the optics drive to their zero and the computer zeroes their CDUs.
    Zero,
    /// CMC: the computer drives the optics.
    Cmc,
    /// MANUAL: the crew drives the optics with the optics hand controller.
    #[default]
    Manual,
}

impl OpticsMode {
    /// The next position of the switch: ZERO, CMC, MANUAL, then ZERO again.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            OpticsMode::Zero => OpticsMode::Cmc,
            OpticsMode::Cmc => OpticsMode::Manual,
            OpticsMode::Manual => OpticsMode::Zero,
        }
    }

    /// Its name on the panel.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            OpticsMode::Zero => "ZERO",
            OpticsMode::Cmc => "CMC",
            OpticsMode::Manual => "MANUAL",
        }
    }
}

/// The command module's optics as the computer senses them (APS-112): the sextant's angles, read
/// by the optics CDUs (CDUS, CDUT), the mode switch and the MARK and MARK REJECT buttons
/// [SRC-02 `ERASABLE_ASSIGNMENTS.agc`, `T4RUPT_PROGRAM.agc`, `KEYRUPT,_UPRUPT.agc` MARKRUPT].
///
/// The star line of sight is NB1NB2·(cos S sin T, sin S sin T, cos T) in body axes, S the shaft
/// and T the trunnion angle [SRC-02 `COMGEOM1` SXTNB].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Optics {
    /// The shaft angle, rad, within ±270°.
    pub shaft: f64,
    /// The trunnion angle, rad, 0 to 90°.
    pub trunnion: f64,
    /// The optics mode switch.
    pub mode: OpticsMode,
    /// MARK pressed during the step (channel 16 bit 6); in the LM, MARK X of the AOT (channel 16
    /// bit 3, APS-124).
    pub mark: bool,
    /// MARK REJECT pressed during the step (channel 16 bit 7; in the LM bit 5, APS-124).
    pub reject: bool,
    /// The LM's MARK Y of the AOT, pressed during the step (channel 16 bit 4, APS-124).
    pub mark_y: bool,
}

/// The rendezvous radar as the computer senses it (APS-103) [SRC-01
/// `INPUT_OUTPUT_CHANNEL_BIT_DESCRIPTIONS.agc`, `P20-P25.agc`].
///
/// The antenna's angles are the ones its CDUs read (CDUS, CDUT): with both zero the beam points
/// along +Z; positive shaft tilts it toward +X, positive trunnion toward −Y, the line of sight
/// being (sin S cos T, −sin T, cos S cos T) in body axes [SRC-01 `LEM_GEOMETRY.agc` RRNB].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RendezvousRadar {
    /// The shaft angle, rad.
    pub shaft: f64,
    /// The trunnion angle, rad.
    pub trunnion: f64,
    /// The range to the target, m, when the data are good.
    pub range: f64,
    /// The range rate, m/s (positive opening), when the data are good.
    pub range_rate: f64,
    /// RR DATA GOOD (channel 33 bit 4): locked on the target.
    pub data_good: bool,
    /// The range scale: high (channel 33 bit 3 present) above 46 n.mi.
    pub high_scale: bool,
    /// The RR mode switch at LGC with the radar powered (channel 33 bit 2, RR AUTO-POWER ON).
    pub auto: bool,
}

/// What the computer asks of the rendezvous radar's antenna (APS-103).
///
/// Simplification: the LGC drove the antenna with pulses into its error counters (CDUSCMD,
/// CDUTCMD with channel 14 bits 11 and 12); the counters' totals command the antenna's rates,
/// which is what this carries.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RadarDrive {
    /// The error counters enabled (channel 12 bit 2): the rates below drive the antenna.
    pub error_counters: bool,
    /// The commanded shaft rate, rad/s.
    pub shaft_rate: f64,
    /// The commanded trunnion rate, rad/s.
    pub trunnion_rate: f64,
    /// RR LOCK-ON enable (channel 12 bit 14): track the target once in the beam.
    pub track: bool,
}

/// The inertial measurement unit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Imu {
    /// The gimbal angles, as read by the IMU CDUs.
    pub cdu: Cdu,
    /// Accelerometer (PIPA) pulses on the X, Y and Z axes of the stable member, accumulated over
    /// the step. One LM pulse is 1 cm/s (Luminary099 `SERVICER.agc`: "ABDELV = CM/SEC*2(-14)").
    pub pipa: [i32; 3],
}

/// The three IMU gimbal angles, in radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cdu {
    /// Outer gimbal angle.
    pub outer: f64,
    /// Inner gimbal angle.
    pub inner: f64,
    /// Middle gimbal angle.
    pub middle: f64,
}

/// The landing radar, as read through the radar matrix (channel 13 bits 1–4).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LandingRadar {
    /// Slant altitude, in metres. Meaningful only when `range_good`.
    pub altitude: f64,
    /// Velocity on the three antenna axes, in m/s. Meaningful only when `velocity_good`.
    pub velocity: [f64; 3],
    /// LR RANGE DATA GOOD (channel 33 bit 5).
    pub range_good: bool,
    /// LR VEL DATA GOOD (channel 33 bit 8).
    pub velocity_good: bool,
    /// LR RANGE LOW SCALE (channel 33 bit 9): the altimeter is on its low range (below 2,500 ft).
    pub low_scale: bool,
    /// The antenna position (channel 33 bits 6 and 7).
    pub position: RadarPosition,
}

/// The landing radar antenna position, as reported by LR POS1 and LR POS2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadarPosition {
    /// Neither bit: the antenna is moving (or the radar is absent).
    #[default]
    Neither,
    /// LR POS1 (channel 33 bit 6): tilted for the braking phase.
    One,
    /// LR POS2 (channel 33 bit 7): the hover position.
    Two,
}

/// The crew's switches and controllers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crew {
    /// ABORT WITH DESCENT STAGE (channel 30 bit 1).
    pub abort: bool,
    /// ABORT WITH ASCENT ENGINE STAGE (channel 30 bit 4).
    pub abort_stage: bool,
    /// ENGINE ARMED SIGNAL (channel 30 bit 3).
    pub engine_armed: bool,
    /// AUTO THROTTLE: computer control of the descent engine (channel 30 bit 5).
    pub auto_throttle: bool,
    /// LM COMPUTER (NOT AGS) HAS CONTROL OF LM (channel 30 bit 10).
    pub lgc_in_control: bool,
    /// DISPLAY INERTIAL DATA (channel 30 bit 6): the MODE SEL switch at PGNCS, the computer as the
    /// source of the ALT and ALT RATE indicators [SRC-01 `LANDING_ANALOG_DISPLAYS.agc` DISINDAT:
    /// "IS THE MODE SELECT SWITCH IN PGNCS?"; SRC-10 §2.1].
    pub mode_select_pgncs: bool,
    /// The mode control switch (channel 31 bits 13 and 14).
    pub mode_control: ModeControl,
    /// Rate-of-descent switch clicks over the step: positive for DESCENT+ (slow the descent,
    /// channel 16 bit 6), negative for DESCENT− (channel 16 bit 7).
    pub rod_clicks: i32,
    /// Hand-controller minimum-impulse clicks over the step (channel 31 bits 1–6).
    pub rhc_clicks: Clicks,
    /// Hand-controller deflection, as read by the RHC counters (P-, Q- and R-RHCCTR).
    pub rhc: Deflection,
    /// The thrust/translation controller (APS-103, channel 31 bits 7–12).
    pub thc: Translation,
    /// The command module on the pad before lift-off (APS-121): the lift-off discrete (channel 30
    /// bit 5) is then absent; in every other phase the spacecraft has lifted off.
    pub on_pad: bool,
    /// The TTCA's throttle lever, a fraction of the descent engine's rated thrust (APS-123):
    /// the engine takes the larger of it and the computer's command, as the LM's throttle
    /// summing does; 0 leaves the computer alone.
    pub throttle: f64,
}

/// The thrust/translation controller's position on each body axis: −1, 0 (centred) or +1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Translation {
    /// Up (+X) or down.
    pub x: i8,
    /// Right (+Y) or left.
    pub y: i8,
    /// Forward (+Z) or aft.
    pub z: i8,
}

impl Translation {
    /// Whether the controller is out of its centre on any axis.
    pub fn active(self) -> bool {
        self != Translation::default()
    }
}

/// Hand-controller deflection counts per axis, ±42 at full deflection, 0 in detent: positive for
/// a positive rate about the body axis (roll about X, pitch about Y, yaw about Z in the
/// autopilot's P, Q, R).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Deflection {
    /// About body X (P).
    pub roll: i32,
    /// About body Y (Q).
    pub pitch: i32,
    /// About body Z (R).
    pub yaw: i32,
}

impl Deflection {
    /// Full deflection, counts [SRC-01 STIKLOAD: "MAXIMUM COMMANDED RATE (AT 42 COUNTS)"].
    pub const FULL: i32 = 42;

    /// Whether the controller is out of detent.
    pub fn out_of_detent(self) -> bool {
        self != Deflection::default()
    }
}

/// The mode control switch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModeControl {
    /// Neither bit: the computer does not control attitude.
    #[default]
    Off,
    /// ATTITUDE HOLD (channel 31 bit 13).
    AttitudeHold,
    /// AUTO (channel 31 bit 14).
    Auto,
}

/// Signed click counts per hand-controller axis: positive in the positive direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clicks {
    /// Bits 1 (+) and 2 (−); also the landing point designator elevation.
    pub pitch: i32,
    /// Bits 3 (+) and 4 (−).
    pub yaw: i32,
    /// Bits 5 (+) and 6 (−); also the landing point designator azimuth.
    pub roll: i32,
}

/// One step's commands. The default commands nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Commands {
    /// Descent engine on or off (channel 11 bits 13 and 14).
    pub engine: Engine,
    /// Commanded descent engine thrust, as a fraction of rated thrust (0 to 1).
    ///
    /// Simplification: the LGC drove the throttle with thrust increments (channel 14 bit 4,
    /// THRUST DRIVE ACTIVITY); this is their integral. The emulator integrates them.
    pub thrust: f64,
    /// Descent engine gimbal trim drive.
    pub trim: TrimDrive,
    /// RCS jets firing.
    pub jets: Jets,
    /// LR POSITION 2 COMMAND (channel 12 bit 13): move the landing radar antenna to position 2.
    pub radar_position2: bool,
    /// The FDAI attitude error needle drive: the IMU error counter contents on the P, Q and R
    /// axes (yaw, pitch and roll needles), command minus present attitude, in counts of
    /// [`NEEDLE_COUNT`], at most ±[`NEEDLE_LIMIT`] [SRC-01 `DAPIDLER_PROGRAM.agc` NEEDLER:
    /// "AK = THETAC − THETA"; enable, channel 12 bit 6].
    ///
    /// Simplification: the LGC metered pulses into the CDU error counters (CDUXCMD…) for the
    /// digital-to-analog converters; this is the counter content they built up.
    pub needles: [i16; 3],
    /// The altitude meter drive (the ALTM register), when the landing analog displays are on
    /// [SRC-01 `LANDING_ANALOG_DISPLAYS.agc` R10]: `None` before descent ignition or with the MODE
    /// SEL switch away from PGNCS.
    pub altitude_meter: Option<AltitudeMeter>,
    /// The X-pointer drive (the radar error counters in display inertial data mode), when the
    /// landing analog displays are on [SRC-01 `LANDING_ANALOG_DISPLAYS.agc` R10; SRC-10 §2.1].
    pub cross_pointer: Option<CrossPointerDrive>,
    /// The rendezvous radar drive (APS-103).
    pub rendezvous_radar: RadarDrive,
    /// The command module's SPS gimbal command (APS-104): pitch and yaw, radians, the angles the
    /// TVC servo amplifiers drive the nozzle to. The LM leaves them at zero.
    ///
    /// Simplification: the CMC sent increments to TVCPITCH and TVCYAW at 85.41″ a bit
    /// [SRC-02 `TVCINITIALIZE`]; this is their sum.
    pub tvc: [f64; 2],
    /// The optics drive (APS-112): the shaft and trunnion turns the computer asked for over the
    /// step, rad, with the mode switch at CMC.
    ///
    /// Simplification: the CMC sent pulses into the optics error counters (CDUSCMD, CDUTCMD,
    /// channel 14 bits 11 and 12 with channel 12 bit 2) and the optics servos followed them; this
    /// is the turn they make, one CDU count a pulse.
    pub optics: [f64; 2],
    /// The gyro torquing (APS-112): the turns the computer asked of the stable member over the
    /// step, rad, about its X, Y and Z axes [SRC-02 `IMU_MODE_SWITCHING_ROUTINES.agc` IMUPULSE:
    /// GYROCMD with channel 14 bits 6–10, 2⁻²¹ revolution a pulse].
    pub gyro: [f64; 3],
    /// The IMU coarse alignment (APS-124): the turns the computer asked of the gimbals over the
    /// step, rad, outer, inner and middle [SRC-01 `IMU_MODE_SWITCHING_ROUTINES.agc` IMUCOARS:
    /// CDUXCMD–CDUZCMD with channel 12 bits 4 and 6 and channel 14 bits 15–13, a pulse for four
    /// CDU counts]. The gimbal servos drive the stable member there at once.
    pub coarse: [f64; 3],
}

/// The forward and lateral velocities the computer sends to the X-pointer indicators every 250 ms
/// [SRC-01 `LANDING_ANALOG_DISPLAYS.agc` LATFWDV, VMONITOR].
///
/// Simplification: the computer drove the radar error counters by increments (CDUTCMD, CDUSCMD)
/// toward the velocities; this is the counter content they reach.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CrossPointerDrive {
    /// Forward velocity (along the vehicle's Z axis, levelled), counts of [`VELOCITY_COUNT`],
    /// within ±[`VELOCITY_LIMIT`].
    pub forward: i16,
    /// Lateral velocity (along the vehicle's Y axis, levelled), positive to the right; same units.
    pub lateral: i16,
}

/// One X-pointer velocity count, 0.5571 ft/s, in m/s [SRC-01 `MAXVBITS`: "AT 0.5571 FPS/BIT"].
pub const VELOCITY_COUNT: f64 = 0.5571 * 0.3048;
/// The largest velocity the computer displays: 359 counts, 199.9989 ft/s [SRC-01 `MAXVBITS`].
pub const VELOCITY_LIMIT: i16 = 359;

/// What the computer last sent to the ALT and ALT RATE indicators. It sends one value at a time,
/// every 250 ms, altitude rate then altitude; the indicators hold the other one [SRC-01
/// `LANDING_ANALOG_DISPLAYS.agc` LANDISP].
///
/// Simplification: the hardware received pulses in the ALTM register and a channel 14 bit telling
/// which indicator they were for; this is the value each indicator holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AltitudeMeter {
    /// Altitude, in counts of [`ALTITUDE_COUNT`]; never negative.
    pub altitude: u16,
    /// Altitude rate, in counts of [`RATE_COUNT`], positive up.
    pub rate: i16,
}

/// One altitude count on the meter, 2.345 ft, in metres [SRC-01
/// `ASSEMBLY_AND_OPERATION_INFORMATION.agc`: "ALTITUDE ... WORD = 2.345 FEET"; `ARTOA`].
pub const ALTITUDE_COUNT: f64 = 2.345 * 0.3048;
/// One altitude-rate count on the meter, 0.5 ft/s, in m/s [SRC-01 `ARCONV`: "(.5FPS/BIT)"].
pub const RATE_COUNT: f64 = 0.5 * 0.3048;

/// One IMU error counter count on the FDAI needles, in radians: 384 counts are 42 3/16°
/// [SRC-01 `DAPIDLER_PROGRAM.agc` NEEDLER].
pub const NEEDLE_COUNT: f64 = 42.1875 / 384.0 * std::f64::consts::PI / 180.0;
/// The most the computer puts in the error counter: DACLIMIT, 384 counts [SRC-01].
pub const NEEDLE_LIMIT: i16 = 384;
/// Full needle deflection, 5 1/16°, in counts (46 counts pin the needles) [SRC-01 NEEDLER].
pub const NEEDLE_FULL_SCALE: f64 = 5.0625 / 42.1875 * 384.0;

/// The engine on/off command. On the hardware, ENGINE ON and ENGINE OFF are two bits; setting both
/// is meaningless and cannot be expressed here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Engine {
    /// Neither bit set.
    #[default]
    NoCommand,
    /// ENGINE ON (channel 11 bit 13).
    On,
    /// ENGINE OFF (channel 11 bit 14).
    Off,
}

/// The trim drive on one gimbal axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trim {
    /// Drive in the negative direction.
    Minus,
    /// No drive.
    #[default]
    Hold,
    /// Drive in the positive direction.
    Plus,
}

/// The descent engine gimbal trim drive (channel 12 bits 9–12: −pitch, +pitch, −roll, +roll).
///
/// A positive drive turns the bell positively about its axis, lowering the angular acceleration
/// about that axis (pitch about Y, Q; roll about Z, R) [SRC-01 `AOSTASK_AND_AOSJOB.agc`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrimDrive {
    /// Pitch trim (bits 9 and 10).
    pub pitch: Trim,
    /// Roll trim (bits 11 and 12).
    pub roll: Trim,
}

/// The 16 RCS jets, numbered 1 to 16.
///
/// Simplification: the LGC drove them through channel 5 (PYJETS) and channel 6 (ROLLJETS), eight
/// bits each, in a quad-specific order. Here bit n−1 is jet n; the emulator maps the channel bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Jets(
    /// Bit n−1 set: jet n fires.
    pub u16,
);

impl Jets {
    /// No jet firing.
    pub const NONE: Jets = Jets(0);

    /// These jets and jet `n` too; a number outside 1..=16 is ignored.
    #[must_use]
    pub fn with(self, n: u8) -> Jets {
        match n {
            1..=16 => Jets(self.0 | 1 << (n - 1)),
            _ => self,
        }
    }

    /// Whether jet `n` fires; never for a number outside 1..=16.
    pub fn fires(self, n: u8) -> bool {
        matches!(n, 1..=16) && self.0 & 1 << (n - 1) != 0
    }

    /// How many jets fire.
    pub fn count(self) -> u32 {
        self.0.count_ones()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_neutral() {
        let s = Sensors::default();
        assert_eq!(s.imu.pipa, [0; 3]);
        assert_eq!(
            s.imu.cdu,
            Cdu {
                outer: 0.0,
                inner: 0.0,
                middle: 0.0
            }
        );
        assert!(!s.radar.range_good && !s.radar.velocity_good && !s.radar.low_scale);
        assert_eq!(s.radar.position, RadarPosition::Neither);
        assert!(!s.crew.abort && !s.crew.abort_stage && !s.crew.engine_armed);
        assert!(!s.crew.auto_throttle && !s.crew.lgc_in_control);
        assert_eq!(s.crew.mode_control, ModeControl::Off);
        assert_eq!(s.crew.rod_clicks, 0);
        assert_eq!(s.crew.rhc_clicks, Clicks::default());
        assert!(!s.crew.rhc.out_of_detent());
        let pitched = Deflection {
            pitch: Deflection::FULL,
            ..Deflection::default()
        };
        assert!(pitched.out_of_detent());
        let c = Commands::default();
        assert_eq!(c.engine, Engine::NoCommand);
        assert_eq!(c.thrust, 0.0);
        assert_eq!(
            c.trim,
            TrimDrive {
                pitch: Trim::Hold,
                roll: Trim::Hold
            }
        );
        assert_eq!(c.jets, Jets::NONE);
        assert!(!c.radar_position2);
        assert_eq!(c.needles, [0; 3]);
        assert_eq!(c.altitude_meter, None);
        assert_eq!(c.cross_pointer, None);
        assert_eq!(c.rendezvous_radar, RadarDrive::default());
        assert!(!c.rendezvous_radar.track && !c.rendezvous_radar.error_counters);
        let r = s.rendezvous_radar;
        assert!(!r.data_good && !r.auto && !r.high_scale);
        assert!(!s.crew.thc.active());
        let forward = Translation {
            z: 1,
            ..Translation::default()
        };
        assert!(forward.active());
    }

    #[test]
    fn jets_are_numbered_1_to_16() {
        let jets = Jets::NONE.with(1).with(16).with(7);
        assert!(jets.fires(1) && jets.fires(7) && jets.fires(16));
        assert!(!jets.fires(2) && !jets.fires(15));
        assert_eq!(jets.count(), 3);
        assert_eq!(jets.with(7), jets);
        // Outside 1..=16: ignored, and never firing.
        assert_eq!(jets.with(0).with(17).with(255), jets);
        assert!(!jets.fires(0) && !jets.fires(17));
        assert_eq!(Jets::NONE.count(), 0);
        let all = (1..=16).fold(Jets::NONE, Jets::with);
        assert_eq!(all.count(), 16);
    }
}
