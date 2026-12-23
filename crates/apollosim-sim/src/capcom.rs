//! CAPCOM call-outs: what Mission Control says during the descent, triggered by the vehicle's
//! state, with the words and the delays of the Apollo 11 air-to-ground transcript [SRC-06].
//!
//! [`Capcom::step`] reads one [`Situation`] per step, detects the triggers and schedules each
//! call-out after its delay; it returns the call-outs due. Triggers and delays (transcript times
//! in brackets):
//!
//! - a 1201 or 1202 program alarm (executive overflow): the first is answered 27 s later, "We're
//!   Go on that alarm." [1202 at 102:38:26, answered 102:38:53]; later ones 6 s later, "Roger.
//!   1201 alarm. We're Go. Same type. We're Go." [1201 at 102:42:19, answered 102:42:25]. Other
//!   alarms get no Go;
//! - the throttle down from the fixed throttle point: "Roger. We copy throttle down." 5 s later
//!   [predicted for 6 min 25 s of burn, acknowledged 102:39:36];
//! - burn time, engine on in P63 or P64: 7 min, 8 min and 8 min 45 s [102:40:08, 102:41:05,
//!   102:41:51, ignition 102:33:05];
//! - P64 selected: "Eagle, Houston. You're Go for landing. Over." 26 s later [P64 about
//!   102:41:42, Go 102:42:08];
//! - the DES QTY light: a 94 s countdown to Bingo (land within 20 s or abort) starts; "60 seconds."
//!   and "30 seconds." when that much is left [light 102:44:31, calls 102:45:02 and 102:45:31];
//!   contact cancels the calls not yet made;
//! - engine shutdown after contact: "We copy you down, Eagle." 12 s later and the "Tranquility"
//!   reply 21 s later [shutdown about 102:45:45, calls 102:45:57 and 102:46:06].
//!
//! Apollo 12 (APS-106) has its own script, Carr's words and delays in the Apollo 12 transcript
//! [SRC-33]: the burn-time calls at 1:56, 3:15, 4:01, 6:03 and 8:00 [110:22:34 to 110:28:38,
//! ignition 110:20:38]; "Copy P64" 6 s and "Go for landing" 34 s after P64 [110:29:11, 110:29:17,
//! 110:29:45]; "Low level" 9 s and "30 seconds" 28 s after the low-level light [110:31:59.6,
//! 110:32:09, 110:32:28]; "Copy Contact" at contact [110:32:36] and "You're stay for T1" 128 s
//! after the shutdown [110:34:44]. The landing site update, keyed by the crew with Noun 69 on
//! Apollo 12, is uplinked here, and CAPCOM says so (see [`crate::mission`]). The executive
//! overflow answers are Apollo 11's: Apollo 12 had none.
//!
//! Simplifications: the flight controllers' judgment is a fixed delay; the crew's transmissions
//! are not simulated (the "Tranquility" reply follows the shutdown call-out); Bingo is 94 s after
//! the light, as the ALSJ commentary gives it, not recomputed from the propellant flow.

use std::time::Duration;

use apollosim_agc::dsky::Light;

use crate::{events::Observation, mission::Mission, time::SimClock};

#[path = "capcom_launch.rs"]
mod launch;
pub use launch::{LaunchCall, Station};

/// What CAPCOM watches, at one instant.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Situation {
    /// What the crew sees: program, DSKY lights, engine, DES QTY, contact.
    pub observation: Observation,
    /// The latest program alarm code, octal (see [`latest_alarm`]); Houston read it on the
    /// downlink.
    pub alarm: Option<u16>,
    /// The commanded thrust, fraction of rated thrust.
    pub thrust: f64,
    /// In the rendezvous (APS-103): the command module's range, m, and closing speed, m/s.
    pub range: Option<(f64, f64)>,
    /// In the rendezvous: the burns flown so far (CSI, CDH, TPI, …).
    pub burns: usize,
}

/// What CAPCOM says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callout {
    /// The answer to the first executive overflow alarm.
    GoOnThatAlarm,
    /// The answer to a later executive overflow alarm, with its code.
    SameType(u16),
    /// The throttle down acknowledged.
    ThrottleDown,
    /// The burn going well, at 7, 8 or "coming up 9" minutes.
    LookingGreat(u8),
    /// Go for landing, after P64 is selected.
    GoForLanding,
    /// Seconds left before the Bingo call: 60 or 30.
    Fuel(u8),
    /// The engine shutdown seen on the ground.
    CopyYouDown,
    /// The reply to "Tranquility Base here".
    Tranquility,
    /// Apollo 12: the landing site update uplinked (adapted from the crew's Noun 69 entry).
    SiteUpdate,
    /// Apollo 12: the burn going well, at 2, 3, 4, 6 or 8 minutes.
    LookingGood(u8),
    /// Apollo 12: P64 seen on the downlink.
    CopyP64,
    /// Apollo 12: Go for landing.
    IntrepidGoForLanding,
    /// Apollo 12: the low-level light seen on the ground.
    LowLevel,
    /// Apollo 12: contact seen on the ground.
    CopyContact,
    /// Apollo 12: stay for the first lift-off opportunity.
    StayForT1,
    /// Apollo 14: the go for powered descent.
    GoForFraMauro,
    /// Apollo 14: the burn going well, at 1, 3, 4, 5 or 8 minutes.
    GoAt(u8),
    /// Apollo 14: the throttle-down time, 6 min 40 s.
    ThrottleDownAt,
    /// Apollo 14: Go for landing.
    AntaresGoForLanding,
    /// Apollo 14, adapted: the workaround's first entry, read up before TIG.
    WorkaroundBeforeTig,
    /// Apollo 14, adapted: the workaround's last two entries, read up after ignition.
    WorkaroundAfterIgnition,
    /// Apollo 11's ascent: the burn going well, at 1, 2, 3 or 4 minutes (APS-102).
    AscentGo(u8),
    /// Apollo 11's ascent: "You're looking good", at 5 minutes.
    AscentLookingGood,
    /// Apollo 11's ascent: "still looking mighty fine", at 6 minutes.
    MightyFine,
    /// Apollo 11's ascent: the insertion copied.
    CopyInsertion,
    /// Apollo 11's ascent: trim the residuals.
    TrimResiduals,
    /// Apollo 11's rendezvous (APS-103): Houston agrees with the CDH solution.
    WarmFeeling,
    /// Apollo 11's rendezvous: Houston agrees with the TPI solutions.
    SolutionsLookGood,
    /// Apollo 11's rendezvous: Collins, a minute before TPI.
    OneMinuteToTig,
    /// Apollo 11's rendezvous: after TPI, the next contact at 127:51.
    AftOmni,
    /// Apollo 11's rendezvous: Collins closing at a mile and a half, at the closing speed, ft/s
    /// (adapted: the speed is the flight's).
    MileAndAHalf(u16),
    /// Apollo 11's rendezvous: Collins at 0.7 mile, the closing speed, ft/s (adapted).
    PointSevenMile(u16),
    /// Apollo 11's rendezvous: station-keeping seen on the ground.
    StandingBy,
    /// Apollo 11's cruise (APS-104): Go for TLI, 002:26:38 [SRC-41]; said at the phase's start.
    GoForTli,
    /// The cruise: less than a minute to the S-IVB's ignition, 002:43:18.
    MinuteToIgnition,
    /// The cruise: the S-IVB's ignition confirmed, 002:44:27.
    ConfirmIgnition,
    /// The cruise: a minute into TLI, 002:45:14.
    TliOneMinute,
    /// The cruise: thrust good, 002:46:26.
    TliThrustGood,
    /// The cruise: three and a half minutes into TLI, 002:47:54.
    TliThreeAndAHalf,
    /// The cruise: Go at five minutes, 002:49:18.
    TliGoAtFive,
    /// The cruise: the cutoff and N62 copied, 002:50:35.
    TliCutoff,
    /// The cruise: a maneuver PAD read up (adapted: the ΔV in local vertical axes and its
    /// total, tenths of ft/s, are the flight's); `evasive` for the evasive burn, else MCC-2.
    ManeuverPad {
        /// The evasive burn's PAD, else MCC-2's.
        evasive: bool,
        /// ΔV X, Y, Z (local vertical), tenths of ft/s.
        dv: [i32; 3],
        /// ΔVT, tenths of ft/s.
        dvt: i32,
    },
    /// The cruise: the residuals copied after an SPS burn, 026:46:50.
    CopiedResiduals,
    /// The cruise (APS-112): Collins stopping the PTC for the P52, 024:02:10 [SRC-41].
    P52Attitude,
    /// The cruise (APS-112): the state vector to come after P52, 024:16:58 [SRC-41].
    UplinkAfterP52,
    /// The entry (APS-105): Evans seeing the crew ready for separation, 194:48:54 [SRC-43].
    ReadyForSep,
    /// The entry: Evans clearing them for landing, 194:50:42 [SRC-43].
    ClearedForLanding,
    /// The entry: Evans before the blackout, 195:03:01 [SRC-43].
    OverTheHill,
    /// The entry: Armstrong's answer, 195:03:06 [SRC-43].
    SeeYouLater,
    /// The entry: Evans calling through ARIA after the blackout, 195:07:15 [SRC-43].
    ThroughAria,
    /// The entry: Evans calling the drogues, 195:12:09 [SRC-43].
    Drogues,
    /// The entry: Armstrong's position under the mains, 195:15:07 [SRC-43] (adapted: the
    /// flight's latitude and longitude, hundredths of a degree).
    HelloHornet {
        /// Latitude, hundredths of a degree, north positive.
        latitude: i32,
        /// Longitude, hundredths of a degree, west positive.
        longitude: i32,
    },
    /// Lunar orbit insertion (APS-122): a PAD read up by McCandless [SRC-47] (adapted: the ΔV in
    /// local vertical axes and its total, tenths of ft/s, are the flight's); `loi2` for LOI-2's
    /// at 078:58:58, else LOI-1's at 072:51:24.
    LunarPad {
        /// LOI-2's PAD, else LOI-1's.
        loi2: bool,
        /// ΔV X, Y, Z (local vertical), tenths of ft/s.
        dv: [i32; 3],
        /// ΔVT, tenths of ft/s.
        dvt: i32,
    },
    /// Lunar orbit insertion: McCandless before the first LOS, 075:40:33 [SRC-47].
    AroundTheCorner,
    /// Lunar orbit insertion: McCandless at AOS, 076:15:48 [SRC-47].
    DoYouRead,
    /// Lunar orbit insertion: McCandless copying LOI-1's burn status report, 076:22:35
    /// [SRC-47].
    BurnStatusCopied,
    /// Lunar orbit insertion: McCandless before the LOS of LOI-2, 079:46:23 [SRC-47].
    LosBeforeLoi2,
    /// Undocking and DOI (APS-123): Armstrong once undocked, 100:18:04 [SRC-48].
    Wings,
    /// Undocking and DOI: Duke asking for the computer, 100:18:09 [SRC-48].
    LoadsForYou,
    /// Undocking and DOI: the DOI PAD read up by Duke, 100:20:32 [SRC-48] (adapted: the ΔV in
    /// local vertical axes, its total and the orbit are the ground's solution on the flight).
    DoiPad {
        /// ΔV X, Y, Z (local vertical), tenths of ft/s.
        dv: [i32; 3],
        /// ΔVR, tenths of ft/s.
        dvr: i32,
        /// HA and HP, tenths of a nautical mile.
        orbit: [i32; 2],
    },
    /// Undocking and DOI: the PDI PAD read up by Duke, 100:22:05 [SRC-48].
    PdiPad,
    /// Undocking and DOI: Duke once the LM state vector is in, 100:24:39 [SRC-48].
    ThroughWithTheComputer,
    /// Undocking and DOI: Duke clearing Columbia's separation, 100:33:47 [SRC-48].
    GoForSeparation,
    /// Undocking and DOI: Collins a minute before his separation burn, 100:38:56 [SRC-48].
    TakeCare,
    /// Undocking and DOI: Duke with a fresh state vector, 100:49:07 [SRC-48].
    StateVectorForYou,
    /// Undocking and DOI: Duke's go, 101:17:53 [SRC-48].
    GoForDoi,
    /// Undocking and DOI: Duke's mark, 101:24:13 [SRC-48].
    TwelveMinutes,
    /// Undocking and DOI: Duke before the LOS, 101:25:27 [SRC-48].
    ThreeMinutesToLos,
    /// The lunar surface (APS-124): Duke's T1, 102:47:06 [SRC-49].
    EagleStayForT1,
    /// The lunar surface: Duke's T2, 102:51:45 [SRC-49].
    StayForT2,
    /// The lunar surface: Duke on a P57's star angle difference, 103:47:19 [SRC-49].
    StarAngleDifference,
    /// The lunar surface: Duke on a P57's torquing angles, 104:16:08 [SRC-49].
    TorqueThem,
    /// The lunar surface: Duke's T3, 104:21:16 [SRC-49].
    StayForT3,
    /// The lunar surface: McCandless, 108:22:06 [SRC-49].
    GoForDepress,
    /// The lunar surface: Armstrong, 109:07:33 [SRC-49].
    HatchOpen,
    /// The lunar surface: Armstrong's first step, 109:24:23 [SRC-49].
    SmallStep,
    /// The lunar surface: Aldrin back inside, 111:39:13 [SRC-49].
    HatchClosed,
    /// The lunar surface: McCandless after the equipment jettison, 112:49:53 [SRC-49].
    WeightAfterJettison,
    /// The lunar surface: Garriott at the rest's start, 114:52:51 [SRC-49].
    FinalGoodNight,
    /// The lunar surface: Evans' wake-up call, 121:40:36 [SRC-49].
    WakeUp,
    /// The lunar surface: Evans before the drift check, 121:43:01 [SRC-49].
    SomeVectors,
    /// The lunar surface: Evans on the last P57's time, 122:45:52 [SRC-49].
    WaitOnThatP57,
    /// The lunar surface: Evans' ascent PAD, 122:51:36 [SRC-49].
    AscentPad,
    /// The lunar surface: Evans' CSI PAD, 122:54:52 [SRC-49].
    CsiPad,
    /// The lunar surface: Evans' stars for the last P57, 123:18:43 [SRC-49].
    SiriusAndRigel,
    /// The entry: Swim 1 at splashdown, 195:18:18 [SRC-43].
    Splashdown,
    /// The entry: Swim 1 on the CM upside down [SRC-43].
    StableTwo,
    /// The launch and the Earth orbit (APS-121) [SRC-50].
    Launch(LaunchCall),
}

impl Callout {
    /// Who says it: CAPCOM, or Columbia's pilot for Collins' calls.
    pub fn speaker(&self) -> &'static str {
        match self {
            Self::OneMinuteToTig
            | Self::MileAndAHalf(_)
            | Self::PointSevenMile(_)
            | Self::P52Attitude
            | Self::SeeYouLater
            | Self::HelloHornet { .. } => "Columbia",
            Self::Splashdown | Self::StableTwo => "Swim 1",
            Self::Launch(call) => call.speaker(),
            Self::TakeCare => "Columbia",
            Self::Wings => "Eagle",
            Self::HatchOpen | Self::SmallStep | Self::HatchClosed => "Tranquility",
            _ => "CAPCOM",
        }
    }

    /// The words.
    pub fn text(&self) -> String {
        match self {
            Self::GoOnThatAlarm => "We're Go on that alarm.".to_owned(),
            Self::WarmFeeling => "Eagle, Houston. For a warm feeling, we're - we are agreeing \
                                  with your CDH."
                .to_owned(),
            Self::SolutionsLookGood => {
                "Eagle and Columbia, Houston. All your solutions look good to us.".to_owned()
            }
            Self::OneMinuteToTig => {
                "Coming up on 1 minute to TIG, Neil. How's it looking?".to_owned()
            }
            Self::AftOmni => "Eagle, Houston. Aft Omni, low-bit rate, and we'll see you at 127 \
                              plus 51."
                .to_owned(),
            Self::MileAndAHalf(speed) => {
                format!("I'm slowly closing at {speed} feet per second and a mile-and-a-half.")
            }
            Self::PointSevenMile(speed) => {
                format!("I have 0.7 mile and I got you at {speed} feet per second.")
            }
            Self::StandingBy => "Eagle and Columbia, Houston. Standing by.".to_owned(),
            Self::Launch(call) => call.text(),
            Self::GoForTli => "Apollo 11, this is Houston. You are Go for TLI. Over.".to_owned(),
            Self::MinuteToIgnition => "Apollo 11, this is Houston. Slightly less than one \
                                       minute to ignition, and everything is Go."
                .to_owned(),
            Self::ConfirmIgnition => "We confirm ignition, and the thrust is Go.".to_owned(),
            Self::TliOneMinute => "Apollo 11, this is Houston at 1 minute. Trajectory and \
                                   guidance look good, and the stage is good. Over."
                .to_owned(),
            Self::TliThrustGood => {
                "Apollo 11, this is Houston. Thrust is good. Everything's still looking good."
                    .to_owned()
            }
            Self::TliThreeAndAHalf => {
                "Apollo 11, this is Houston. Around 3½ minutes, you're still looking good."
                    .to_owned()
            }
            Self::TliGoAtFive => "Apollo 11, this is Houston. You are Go at 5 minutes.".to_owned(),
            Self::TliCutoff => "Apollo 11, this is Houston. We show cut-off and we copy the \
                                numbers in Noun 62."
                .to_owned(),
            Self::ManeuverPad { evasive, dv, dvt } => {
                let v = |t: i32| {
                    let sign = if t < 0 { "minus" } else { "plus" };
                    let a = t.unsigned_abs();
                    format!("{sign} {:04}.{}", a / 10, a % 10)
                };
                let dvt = dvt.unsigned_abs();
                if *evasive {
                    format!(
                        "Apollo 11, this is Houston. Evasive Maneuver: SPS G&N; 63481, plus \
                         0.95, minus 0.20; GETI 004:40:01.00; {}, {}, {}; roll is your option; \
                         pitch, 213, 357; Noun 44 is NA; Delta-VT is {:04}.{}. No ullage.",
                        v(dv[0]),
                        v(dv[1]),
                        v(dv[2]),
                        dvt / 10,
                        dvt % 10
                    )
                } else {
                    format!(
                        "Apollo 11, this is Houston. Midcourse Correction number 2. SPS/G&N; \
                         63059; plus 0.97, minus 0.20; GET ignition 026:44:57.92; {}, {}, {}; \
                         roll, 277, 355, 015; Delta-VT {:04}.{}. No ullage.",
                        v(dv[0]),
                        v(dv[1]),
                        v(dv[2]),
                        dvt / 10,
                        dvt % 10
                    )
                }
            }
            Self::CopiedResiduals => "And we've copied your residuals, 11.".to_owned(),
            Self::LunarPad { loi2, dv, dvt } => {
                let v = |t: i32| {
                    let sign = if t < 0 { "minus" } else { "plus" };
                    let a = t.unsigned_abs();
                    format!("{sign} {:04}.{}", a / 10, a % 10)
                };
                let dvt = dvt.unsigned_abs();
                if *loi2 {
                    format!(
                        "Apollo 11, Houston. Here we go on the LOI-2 PAD. LOI-2, SPS/G&N: \
                         38320, plus 1.66, minus 0.81; TIG 080:11:36.03. Noun 81; {}, {}, {}. \
                         Roll, all balls, 196, 359. Delta-VT; {:04}.{}. Ullage; two jets, 19 \
                         seconds.",
                        v(dv[0]),
                        v(dv[1]),
                        v(dv[2]),
                        dvt / 10,
                        dvt % 10
                    )
                } else {
                    format!(
                        "Apollo 11, Houston. LOI-1, SPS/G&N: 62710, plus 0.98, minus 0.19; \
                         GETI 075:49:49.65; Noun 81: {}, {}, {}; roll 358, 226, 347; \
                         Delta-VT {:04}.{}. No ullage.",
                        v(dv[0]),
                        v(dv[1]),
                        v(dv[2]),
                        dvt / 10,
                        dvt % 10
                    )
                }
            }
            Self::AroundTheCorner => "Apollo 11, this is Houston. All your systems are looking \
                                      good going around the corner. We'll see you on the other \
                                      side. Over."
                .to_owned(),
            Self::DoYouRead => {
                "Apollo 11, Apollo 11, this is Houston. Do you read? Over.".to_owned()
            }
            Self::BurnStatusCopied => "Roger. We copy your burn status report. And the \
                                       spacecraft is looking good to us on telemetry."
                .to_owned(),
            Self::LosBeforeLoi2 => "Apollo 11, this is Houston. Two minutes to LOS. Your AOS on \
                                    the other side is 80:33:21, and the friendly White Team \
                                    will see you when you come out from behind the Moon."
                .to_owned(),
            Self::P52Attitude => "We're stopping PTC now and maneuvering to our P52 and optics \
                                  cal attitude."
                .to_owned(),
            Self::UplinkAfterP52 => "After you've completed P52, we'd like to uplink you a new \
                                     state vector."
                .to_owned(),
            Self::ReadyForSep => "Apollo 11, Houston. We see you getting ready for Sep. \
                                  Everything looks mighty fine down here."
                .to_owned(),
            Self::ClearedForLanding => "Apollo 11, Houston. You're still looking mighty fine \
                                        here. You're cleared for landing."
                .to_owned(),
            Self::OverTheHill => "And 11, Houston. You're going over the hill there shortly. \
                                  You're looking mighty fine to us."
                .to_owned(),
            Self::SeeYouLater => "See you later.".to_owned(),
            Self::ThroughAria => "Apollo 11, Houston through ARIA.".to_owned(),
            Self::Drogues => "Drogues.".to_owned(),
            Self::HelloHornet {
                latitude,
                longitude,
            } => format!(
                "Hello, Hornet. This is Apollo 11 reading you loud and clear. Our position \
                 {}, {:02}; {}, {:02}.",
                latitude / 100,
                (latitude % 100).abs(),
                longitude / 100,
                (longitude % 100).abs()
            ),
            Self::Splashdown => "Splashdown! Apollo has splashdown.".to_owned(),
            Self::EagleStayForT1 => "Eagle, you are Stay for T1.".to_owned(),
            Self::StayForT2 => "Eagle, Houston. You are Stay for T2. Over.".to_owned(),
            Self::StarAngleDifference => "We see the star-angle difference. Looks good.".to_owned(),
            Self::TorqueThem => "We copy the Noun 93. You can torque them.".to_owned(),
            Self::StayForT3 => "You are stay for a T3.".to_owned(),
            Self::GoForDepress => "You are Go for cabin depressurization.".to_owned(),
            Self::HatchOpen => "The hatch is coming open.".to_owned(),
            Self::SmallStep => {
                "That's one small step for (a) man; one giant leap for mankind.".to_owned()
            }
            Self::HatchClosed => {
                "The hatch is closed and latched, and verified secured.".to_owned()
            }
            Self::WeightAfterJettison => "The new LM weight after jettison... is 10837.".to_owned(),
            Self::FinalGoodNight => {
                "Thank you, and I hope this will be a final good night.".to_owned()
            }
            Self::WakeUp => "Tranquility Base, Tranquility Base, Houston. Over.".to_owned(),
            Self::SomeVectors => "Before we start here, request P00 and Data, and we'll give \
                                  you some vectors."
                .to_owned(),
            Self::WaitOnThatP57 => {
                "We want to wait on that P57 until about TIG minus 50 minutes.".to_owned()
            }
            Self::AscentPad => "TIG, 124:22:00:00; Noun 76, 55349, 00322, plus 0017; DEDA 47, \
                                plus 37104, minus 70470, plus 58604, plus 56936. Your LM weight \
                                10837. Your T14 (is) 126, plus 20, plus 12."
                .to_owned(),
            Self::CsiPad => "TIG of CSI 125:19:3470; TIG of TPI 126:57:0000; Noun 81, 0532 plus \
                             0000; FDAI, NA; DEDA 373, 03196; DEDA 275, 04170; Noun 86 plus 0532, \
                             plus 0000, plus 0012."
                .to_owned(),
            Self::SiriusAndRigel => "It looks like Sirius and Rigel out at detent 6 would be \
                                     real good on that."
                .to_owned(),
            Self::Wings => "The Eagle has wings.".to_owned(),
            Self::LoadsForYou => {
                "Eagle, Houston. If you'll give us P00 and Data, we've got some loads for you."
                    .to_owned()
            }
            Self::DoiPad { dv, dvr, orbit } => {
                let v = |t: i32| {
                    let sign = if t < 0 { "minus" } else { "plus" };
                    let a = t.unsigned_abs();
                    format!("{sign} {:04}.{}", a / 10, a % 10)
                };
                let n = |t: i32| format!("{:04}.{}", t.unsigned_abs() / 10, t.unsigned_abs() % 10);
                format!(
                    "Eagle, Houston. DOI PAD: TIG 101:36:14.07; Noun 81: {}, {}, {}; HA {}, HP {}; \
                     Delta-VR {}; burn time 0:30; roll 000, pitch 293. Over.",
                    v(dv[0]),
                    v(dv[1]),
                    v(dv[2]),
                    v(orbit[0]),
                    v(orbit[1]),
                    n(*dvr),
                )
            }
            Self::PdiPad => "Eagle, Houston. PDI PAD: TIG 102:33:04.36; TGO in P63, 9:50; \
                             crossrange minus 0002.1; roll 182, pitch 287, yaw 000."
                .to_owned(),
            Self::ThroughWithTheComputer => {
                "Eagle, Houston. We're through with the computer. You can go back to Block."
                    .to_owned()
            }
            Self::GoForSeparation => {
                "Columbia, Houston. You are Go for separation, Columbia.".to_owned()
            }
            Self::TakeCare => "One minute 'til TIG. You guys take care.".to_owned(),
            Self::StateVectorForYou => {
                "Eagle, Houston. We've got a state vector for you. We'd like P00 and Data."
                    .to_owned()
            }
            Self::GoForDoi => "Eagle, Houston. You are Go for DOI. Over.".to_owned(),
            Self::TwelveMinutes => "Eagle, Houston. Mark. Twelve minutes 'til ignition.".to_owned(),
            Self::ThreeMinutesToLos => {
                "Eagle and Columbia, Houston. Three minutes to LOS. Both looking good going over \
                 the hill."
                    .to_owned()
            }
            Self::StableTwo => {
                "This is Swim 1. The Command Module is at stable 2, stable 2. Over.".to_owned()
            }
            Self::AscentGo(1) => "Eagle, Houston. One minute and you're looking good.".to_owned(),
            Self::AscentGo(2) => {
                "You're looking good at 2. PGNS, AGS, and MSFN all agree.".to_owned()
            }
            Self::AscentGo(3) => {
                "Eagle, Houston. You're Go at 3 minutes. Everything's looking good.".to_owned()
            }
            Self::AscentGo(n) => format!(
                "Eagle, Houston. {} minutes; you're going right down the track. \
                 Everything's great.",
                if *n == 4 {
                    "Four".to_owned()
                } else {
                    n.to_string()
                }
            ),
            Self::AscentLookingGood => "Eagle, Houston. You're looking good.".to_owned(),
            Self::MightyFine => "Eagle, Houston. You're still looking mighty fine.".to_owned(),
            Self::CopyInsertion => "Eagle. Roger. We copy. It's great. Go.".to_owned(),
            Self::TrimResiduals => "Eagle, Houston. Trim residuals.".to_owned(),
            Self::SameType(code) => {
                format!("Roger. {code:o} alarm. We're Go. Same type. We're Go.")
            }
            Self::ThrottleDown => "Roger. We copy throttle down.".to_owned(),
            Self::LookingGreat(7) => "At 7 minutes, you're looking great to us, Eagle.".to_owned(),
            Self::LookingGreat(9) => "Eagle, you're looking great. Coming up 9 minutes.".to_owned(),
            Self::LookingGreat(n) => format!("You're looking great at {n} minutes."),
            Self::GoForLanding => "Eagle, Houston. You're Go for landing. Over.".to_owned(),
            Self::Fuel(n) => format!("{n} seconds."),
            Self::CopyYouDown => "We copy you down, Eagle.".to_owned(),
            Self::Tranquility => "Roger, Tranquility. We copy you on the ground. You got a bunch \
                                  of guys about to turn blue. We're breathing again. Thanks a lot."
                .to_owned(),
            Self::SiteUpdate => {
                "Intrepid, Houston. Landing site update, plus 04200, uplinked.".to_owned()
            }
            Self::LookingGood(2) => "Intrepid, Houston. Looking good at 2.".to_owned(),
            Self::LookingGood(3) => {
                "Intrepid; Houston. Roger, you're looking good at three.".to_owned()
            }
            Self::LookingGood(4) => {
                "Intrepid; Houston. You're Go at four. And Go past five.".to_owned()
            }
            Self::LookingGood(n) => format!("Intrepid, Houston. You're looking good at {n}."),
            Self::CopyP64 => "Roger. Copy P64.".to_owned(),
            Self::IntrepidGoForLanding => "Intrepid, Houston. Go for landing.".to_owned(),
            Self::LowLevel => "Low level.".to_owned(),
            Self::CopyContact => "Roger. Copy Contact.".to_owned(),
            Self::StayForT1 => "Intrepid, Houston. You're stay for T1.".to_owned(),
            Self::GoForFraMauro => "Antares, Houston. You're Go for Fra Mauro.".to_owned(),
            Self::GoAt(1) => "Antares, Houston. You're Go at one.".to_owned(),
            Self::GoAt(3) => "And, Antares; you're Go at 3.".to_owned(),
            Self::GoAt(4) => "Antares, you're Go at 4.".to_owned(),
            Self::GoAt(n) => format!("Antares, Houston. You're Go at {n}."),
            Self::ThrottleDownAt => "Okay, 6 plus 40 is throttle down, Antares.".to_owned(),
            Self::AntaresGoForLanding => {
                "Okay, Antares; Houston. You're go for landing.".to_owned()
            }
            Self::WorkaroundBeforeTig => "Antares, Houston. Abort bit still set. At the flashing \
                                          Verb 99, let TIG go by, then Verb 21 Noun 01 Enter, \
                                          1011 Enter, 107 Enter, and Proceed."
                .to_owned(),
            Self::WorkaroundAfterIgnition => "Antares, Houston. Now Verb 25 Noun 07 Enter, 105 \
                                              Enter, 400 Enter, 0 Enter; then Verb 21 Noun 01 \
                                              Enter, 1011 Enter, 77 Enter."
                .to_owned(),
        }
    }
}

/// The latest alarm code in FAILREG (first, second, latest), without the bit marking a repeat;
/// `None` if no alarm is recorded.
pub fn latest_alarm(failreg: [u16; 3]) -> Option<u16> {
    failreg
        .into_iter()
        .rev()
        .find(|&code| code != 0)
        .map(|code| code & 0o37777)
}

/// The executive overflow alarms, which Houston judged safe as long as they did not persist.
const OVERFLOW: [u16; 2] = [0o1201, 0o1202];
/// Delay of the answer to the first overflow alarm.
const FIRST_ALARM: Duration = Duration::from_secs(27);
/// Delay of the answer to a later overflow alarm.
const LATER_ALARM: Duration = Duration::from_secs(6);
/// Delay of the throttle-down acknowledgement.
const THROTTLE_DOWN: Duration = Duration::from_secs(5);
/// Below this commanded thrust the engine has left the fixed throttle point (92.5%).
const THROTTLED: f64 = 0.9;
/// One mission's call-outs: each with its delay, in seconds, after its trigger.
struct Script {
    /// By time from the start of the scenario (ten minutes before PDI).
    start: &'static [(u64, Callout)],
    /// By time from ignition, whatever the program.
    ignition: &'static [(u64, Callout)],
    /// Acknowledge the throttle down.
    throttle_down: bool,
    /// By burn time.
    burn: &'static [(u64, Callout)],
    /// After P64 is selected.
    p64: &'static [(u64, Callout)],
    /// After the DES QTY light; cancelled by contact.
    low_level: &'static [(u64, Callout)],
    /// After contact.
    contact: &'static [(u64, Callout)],
    /// After the engine shutdown on the surface.
    shutdown: &'static [(u64, Callout)],
    /// After the engine shutdown in flight (the ascent's insertion); the burn's calls still
    /// pending are dropped.
    cutoff: &'static [(u64, Callout)],
}

/// Apollo 11's: Go for landing 26 s after P64; the DES QTY light 94 s before Bingo, with calls
/// 60 and 30 s before it; the shutdown call-out and the "Tranquility" reply 12 and 21 s after.
const APOLLO11: Script = Script {
    start: &[],
    ignition: &[],
    throttle_down: true,
    burn: &[
        (420, Callout::LookingGreat(7)),
        (480, Callout::LookingGreat(8)),
        (525, Callout::LookingGreat(9)),
    ],
    p64: &[(26, Callout::GoForLanding)],
    low_level: &[(94 - 60, Callout::Fuel(60)), (94 - 30, Callout::Fuel(30))],
    contact: &[],
    shutdown: &[(12, Callout::CopyYouDown), (21, Callout::Tranquility)],
    cutoff: &[],
};

/// Apollo 12's [SRC-33].
const APOLLO12: Script = Script {
    start: &[],
    ignition: &[],
    throttle_down: false,
    burn: &[
        (116, Callout::LookingGood(2)),
        (195, Callout::LookingGood(3)),
        (241, Callout::LookingGood(4)),
        (363, Callout::LookingGood(6)),
        (480, Callout::LookingGood(8)),
    ],
    p64: &[(6, Callout::CopyP64), (34, Callout::IntrepidGoForLanding)],
    low_level: &[(9, Callout::LowLevel), (28, Callout::Fuel(30))],
    contact: &[(0, Callout::CopyContact)],
    shutdown: &[(128, Callout::StayForT1)],
    cutoff: &[],
};

/// Apollo 14's [SRC-36], times from PDI at 108:02:26.5: Fred Haise's calls, plus two read-ups
/// of the workaround in Luminary099's terms, an adaptation: the first where the crew started
/// keying it (107:58:13, 347 s after the start), the second just after ignition.
const APOLLO14: Script = Script {
    start: &[
        (347, Callout::WorkaroundBeforeTig),
        (385, Callout::GoForFraMauro),
    ],
    ignition: &[(5, Callout::WorkaroundAfterIgnition)],
    throttle_down: false,
    burn: &[
        (65, Callout::GoAt(1)),
        (183, Callout::GoAt(3)),
        (240, Callout::GoAt(4)),
        (308, Callout::GoAt(5)),
        (343, Callout::ThrottleDownAt),
        (480, Callout::GoAt(8)),
    ],
    // P64 at 108:11:09.8, Go for landing at 108:11:37.
    p64: &[(27, Callout::AntaresGoForLanding)],
    // The low-level light about 711 s after ignition (108:14:17.5): "Low level" at 108:14:25,
    // "60 seconds" at 108:14:52.
    low_level: &[(8, Callout::LowLevel), (35, Callout::Fuel(60))],
    contact: &[],
    shutdown: &[],
    cutoff: &[],
};

/// Apollo 11's ascent, Ron Evans' calls [SRC-38], times from lift-off at 124:22:00.8: 124:23:04,
/// 124:23:59, 124:25:01, 124:26:01, 124:27:10 and 124:28:02; from the shutdown at 124:29:17:
/// 124:29:33 and 124:29:50.
const APOLLO11_ASCENT: Script = Script {
    start: &[],
    ignition: &[
        (63, Callout::AscentGo(1)),
        (118, Callout::AscentGo(2)),
        (180, Callout::AscentGo(3)),
        (240, Callout::AscentGo(4)),
        (309, Callout::AscentLookingGood),
        (361, Callout::MightyFine),
    ],
    throttle_down: false,
    burn: &[],
    p64: &[],
    low_level: &[],
    contact: &[],
    shutdown: &[],
    cutoff: &[(16, Callout::CopyInsertion), (33, Callout::TrimResiduals)],
};

/// Apollo 11's rendezvous: none of these; its calls follow the burns and the range
/// (`Capcom::rendezvous_calls`).
const APOLLO11_RENDEZVOUS: Script = Script {
    start: &[],
    ignition: &[],
    throttle_down: false,
    burn: &[],
    p64: &[],
    low_level: &[],
    contact: &[],
    shutdown: &[],
    cutoff: &[],
};

/// Mission Control's voice loop.
#[derive(Clone, Debug, Default)]
pub struct Capcom {
    mission: Mission,
    ascent: bool,
    rendezvous: bool,
    quiet: bool,
    start: Option<Duration>,
    last: Situation,
    ignition: Option<Duration>,
    alarm_answered: bool,
    scheduled: Vec<Callout>,
    pending: Vec<(Duration, Callout)>,
}

impl Capcom {
    /// Nothing said yet, `mission`'s script.
    pub fn new(mission: Mission) -> Self {
        Self {
            mission,
            ..Self::default()
        }
    }

    /// Nothing said yet, `mission`'s ascent script (APS-102).
    pub fn ascent(mission: Mission) -> Self {
        Self {
            mission,
            ascent: true,
            ..Self::default()
        }
    }

    /// Nothing said yet, `mission`'s rendezvous script (APS-103).
    pub fn rendezvous(mission: Mission) -> Self {
        Self {
            mission,
            rendezvous: true,
            ..Self::default()
        }
    }

    /// Nothing said yet, no script: the flight's ground calls by itself (APS-123).
    pub fn quiet(mission: Mission) -> Self {
        Self {
            mission,
            quiet: true,
            ..Self::default()
        }
    }

    fn script(&self) -> &'static Script {
        if self.rendezvous || self.quiet {
            return &APOLLO11_RENDEZVOUS;
        }
        if self.ascent {
            return &APOLLO11_ASCENT;
        }
        match self.mission {
            Mission::Apollo11 => &APOLLO11,
            Mission::Apollo12 => &APOLLO12,
            Mission::Apollo14 => &APOLLO14,
        }
    }

    /// Reads `now` at `met` and returns the call-outs due, in order.
    pub fn step(&mut self, met: SimClock, now: &Situation) -> Vec<Callout> {
        let t = met.elapsed();
        let (o, last) = (now.observation, self.last.observation);
        let prog = Light::ALL
            .iter()
            .position(|&l| l == Light::Prog)
            .unwrap_or(0);
        if o.lights[prog]
            && !last.lights[prog]
            && let Some(code) = now.alarm.filter(|c| OVERFLOW.contains(c))
        {
            if self.alarm_answered {
                self.pending
                    .push((t + LATER_ALARM, Callout::SameType(code)));
            } else {
                self.alarm_answered = true;
                self.once(t + FIRST_ALARM, Callout::GoOnThatAlarm);
            }
        }
        let script = self.script();
        let start = *self.start.get_or_insert(t);
        for &(at, callout) in script.start {
            self.once(start + Duration::from_secs(at), callout);
        }
        if o.engine_on && !last.engine_on && self.ignition.is_none() {
            self.ignition = Some(t);
            for &(at, callout) in script.ignition {
                self.once(t + Duration::from_secs(at), callout);
            }
        }
        let after = |s: u64| t + Duration::from_secs(s);
        if script.throttle_down
            && o.engine_on
            && self.last.thrust >= THROTTLED
            && now.thrust < THROTTLED
        {
            self.once(t + THROTTLE_DOWN, Callout::ThrottleDown);
        }
        if let Some(t0) = self.ignition
            && o.engine_on
            && matches!(o.program, Some(63 | 64))
        {
            for &(burn, callout) in script.burn {
                if t >= t0 + Duration::from_secs(burn) {
                    self.once(t, callout);
                }
            }
        }
        if o.program == Some(64) && last.program != Some(64) && o.engine_on {
            for &(delay, callout) in script.p64 {
                self.once(after(delay), callout);
            }
        }
        if o.des_qty && !last.des_qty {
            for &(delay, callout) in script.low_level {
                self.once(after(delay), callout);
            }
        }
        if o.contact && !last.contact {
            self.pending
                .retain(|(_, c)| !matches!(c, Callout::Fuel(_) | Callout::LowLevel));
            for &(delay, callout) in script.contact {
                self.once(after(delay), callout);
            }
        }
        if o.contact && !o.engine_on && last.engine_on {
            for &(delay, callout) in script.shutdown {
                self.once(after(delay), callout);
            }
        }
        if !script.cutoff.is_empty() && !o.contact && !o.engine_on && last.engine_on {
            self.pending.clear();
            for &(delay, callout) in script.cutoff {
                self.once(after(delay), callout);
            }
        }
        if self.rendezvous {
            self.rendezvous_calls(t, now);
        }
        self.last = *now;
        self.pending.sort_by_key(|&(due, _)| due);
        let due = self.pending.partition_point(|&(d, _)| d <= t);
        self.pending.drain(..due).map(|(_, c)| c).collect()
    }

    /// Apollo 11's rendezvous calls [SRC-39], on the burns, the range and station-keeping: the
    /// CDH agreed 2 min 40 s before its TIG (126:15:06 for 126:17:46), the TPI solutions 20 s
    /// after the planned TIG, Collins a minute before it, the next contact 50 s after TPI, the
    /// closing calls at 1.5 and 0.7 n.mi. ("Standing by" ends the flight: the scenario says it).
    fn rendezvous_calls(&mut self, t: Duration, now: &Situation) {
        const NM: f64 = 1852.0;
        const FT: f64 = 0.3048;
        let get = |h: u64, m: u64, s: u64| Duration::from_secs((h * 60 + m) * 60 + s);
        if now.burns >= 1 && t >= get(126, 15, 6) {
            self.once(t, Callout::WarmFeeling);
        }
        if now.burns >= 2 && t >= get(126, 56, 0) {
            self.once(t, Callout::OneMinuteToTig);
        }
        if now.burns >= 2 && t >= get(126, 57, 20) {
            self.once(t, Callout::SolutionsLookGood);
        }
        if now.burns >= 3 && self.last.burns < 3 {
            self.once(t + Duration::from_secs(50), Callout::AftOmni);
        }
        if let (Some((range, closing)), Some((before, _))) = (now.range, self.last.range) {
            let speed = (closing / FT).round().max(0.0) as u16;
            if now.burns >= 3 && range <= 1.5 * NM && before > 1.5 * NM {
                self.once(t, Callout::MileAndAHalf(speed));
            }
            if now.burns >= 3 && range <= 0.7 * NM && before > 0.7 * NM {
                self.once(t, Callout::PointSevenMile(speed));
            }
        }
    }

    /// Schedules `callout` at `due` unless it was scheduled before.
    fn once(&mut self, due: Duration, callout: Callout) {
        if !self.scheduled.contains(&callout) {
            self.scheduled.push(callout);
            self.pending.push((due, callout));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROG: usize = 9;

    #[test]
    fn evans_and_collins_call_the_rendezvous() {
        let get = |h: u64, m: u64, s: u64| Duration::from_secs((h * 60 + m) * 60 + s);
        let mut capcom = Capcom::rendezvous(Mission::Apollo11);
        let mut said = Vec::new();
        // Each second from 124:51:00 to 127:50:00: CSI at 125:20, CDH at 126:18, TPI at
        // 126:58; then closing at 30 ft/s from 3 n.mi.
        let mut t = get(124, 51, 0);
        while t < get(127, 50, 0) {
            t += Duration::from_secs(1);
            let burns = [get(125, 20, 0), get(126, 18, 0), get(126, 58, 0)]
                .iter()
                .filter(|&&b| t >= b)
                .count();
            let closing = 30.0 * 0.3048;
            let range = 3.0 * 1852.0 - (t.saturating_sub(get(127, 30, 0))).as_secs_f64() * closing;
            let now = Situation {
                range: Some((range.max(0.0), closing)),
                burns,
                ..Situation::default()
            };
            for c in capcom.step(SimClock::at(t), &now) {
                said.push((SimClock::at(t).to_string(), c));
            }
        }
        let said: Vec<(&str, Callout)> = said.iter().map(|(t, c)| (t.as_str(), *c)).collect();
        assert_eq!(
            said,
            [
                ("126:15:06", Callout::WarmFeeling),
                ("126:56:00", Callout::OneMinuteToTig),
                ("126:57:20", Callout::SolutionsLookGood),
                ("126:58:50", Callout::AftOmni),
                ("127:35:04", Callout::MileAndAHalf(30)),
                ("127:37:46", Callout::PointSevenMile(30)),
            ]
        );
        assert_eq!(Callout::OneMinuteToTig.speaker(), "Columbia");
        assert_eq!(Callout::AftOmni.speaker(), "CAPCOM");
        assert!(
            Callout::MileAndAHalf(32)
                .text()
                .contains("32 feet per second")
        );
    }

    #[test]
    fn evans_calls_the_ascent_and_the_insertion() {
        let mut capcom = Capcom::ascent(Mission::Apollo11);
        let mut clock = SimClock::default();
        let mut said = Vec::new();
        while clock.elapsed().as_secs() < 480 {
            clock.step();
            let t = clock.elapsed().as_secs_f64();
            let now = Situation {
                observation: Observation {
                    program: Some(12),
                    engine_on: (10.0..445.0).contains(&t),
                    ..Observation::default()
                },
                alarm: None,
                thrust: 0.0,
                ..Situation::default()
            };
            for c in capcom.step(clock, &now) {
                said.push((clock.elapsed().as_secs(), c));
            }
        }
        assert_eq!(
            said,
            [
                (73, Callout::AscentGo(1)),
                (128, Callout::AscentGo(2)),
                (190, Callout::AscentGo(3)),
                (250, Callout::AscentGo(4)),
                (319, Callout::AscentLookingGood),
                (371, Callout::MightyFine),
                (461, Callout::CopyInsertion),
                (478, Callout::TrimResiduals),
            ]
        );
        for (_, c) in said {
            assert!(c.text().starts_with("Eagle") || c.text().starts_with("You're"));
        }
        // A burn cut short drops the calls still to come.
        let mut capcom = Capcom::ascent(Mission::Apollo11);
        let mut clock = SimClock::default();
        let mut said = Vec::new();
        while clock.elapsed().as_secs() < 300 {
            clock.step();
            let on = clock.elapsed().as_secs_f64() < 100.0;
            let now = Situation {
                observation: Observation {
                    engine_on: on,
                    ..Observation::default()
                },
                alarm: None,
                thrust: 0.0,
                ..Situation::default()
            };
            said.extend(capcom.step(clock, &now));
        }
        assert_eq!(
            said,
            [
                Callout::AscentGo(1),
                Callout::CopyInsertion,
                Callout::TrimResiduals
            ]
        );
    }

    /// Runs `situation(t)` (t in seconds) for `seconds`, returning each call-out with its time,
    /// whole seconds.
    fn run(seconds: u64, situation: impl Fn(f64) -> Situation) -> Vec<(u64, Callout)> {
        run_for(Mission::Apollo11, seconds, situation)
    }

    /// [`run`] with `mission`'s script.
    fn run_for(
        mission: Mission,
        seconds: u64,
        situation: impl Fn(f64) -> Situation,
    ) -> Vec<(u64, Callout)> {
        let mut capcom = Capcom::new(mission);
        let mut clock = SimClock::default();
        let mut said = Vec::new();
        while clock.elapsed().as_secs() < seconds {
            clock.step();
            let t = clock.elapsed().as_secs_f64();
            for c in capcom.step(clock, &situation(t)) {
                said.push((clock.elapsed().as_secs(), c));
            }
        }
        said
    }

    /// The call-outs other than the Go for landing that starting in P64 brings.
    fn but_go(said: Vec<(u64, Callout)>) -> Vec<(u64, Callout)> {
        said.into_iter()
            .filter(|&(_, c)| c != Callout::GoForLanding)
            .collect()
    }

    fn burning(program: u8) -> Situation {
        Situation {
            observation: Observation {
                program: Some(program),
                engine_on: true,
                ..Observation::default()
            },
            alarm: None,
            thrust: 0.925,
            ..Situation::default()
        }
    }

    fn alarm_at(at: f64, code: u16) -> impl Fn(f64) -> Situation {
        move |t| {
            let mut s = burning(63);
            if t >= at {
                s.alarm = Some(code);
                s.observation.lights[PROG] = t < at + 3.0;
            }
            s
        }
    }

    #[test]
    fn the_first_overflow_alarm_is_go_after_27_seconds() {
        let said = run(60, alarm_at(10.0, 0o1202));
        assert_eq!(said, [(37, Callout::GoOnThatAlarm)]);
        assert_eq!(said[0].1.text(), "We're Go on that alarm.");
    }

    #[test]
    fn later_overflow_alarms_are_same_type_after_6_seconds() {
        let said = run(60, |t| {
            let mut s = burning(63);
            for (at, code) in [(5.0, 0o1202), (40.0, 0o1201)] {
                if t >= at {
                    s.alarm = Some(code);
                    s.observation.lights[PROG] = t < at + 3.0;
                }
            }
            s
        });
        assert_eq!(
            said,
            [
                (32, Callout::GoOnThatAlarm),
                (46, Callout::SameType(0o1201))
            ]
        );
        assert_eq!(
            said[1].1.text(),
            "Roger. 1201 alarm. We're Go. Same type. We're Go."
        );
    }

    #[test]
    fn other_alarms_get_no_go() {
        assert!(run(60, alarm_at(5.0, 0o1210)).is_empty());
        assert!(
            run(60, |t| {
                let mut s = burning(63);
                s.observation.lights[PROG] = t > 5.0;
                s
            })
            .is_empty()
        );
    }

    #[test]
    fn the_latest_alarm_is_the_last_recorded() {
        assert_eq!(latest_alarm([0, 0, 0]), None);
        assert_eq!(latest_alarm([0o1202, 0, 0]), Some(0o1202));
        assert_eq!(latest_alarm([0o1202, 0o1201, 0o41202]), Some(0o1202));
        assert_eq!(latest_alarm([0o1202, 0o1201, 0]), Some(0o1201));
    }

    #[test]
    fn the_throttle_down_is_acknowledged_once() {
        let said = run(40, |t| Situation {
            thrust: if (10.0..20.0).contains(&t) || t >= 30.0 {
                0.6
            } else {
                0.925
            },
            ..burning(63)
        });
        assert_eq!(said, [(15, Callout::ThrottleDown)]);
    }

    #[test]
    fn the_burn_calls_follow_the_burn_time() {
        let said = run(700, |t| {
            let mut s = burning(63);
            s.observation.engine_on = t >= 100.0;
            s
        });
        let calls: Vec<_> = said.iter().map(|&(t, c)| (t, c)).collect();
        assert_eq!(
            calls,
            [
                (520, Callout::LookingGreat(7)),
                (580, Callout::LookingGreat(8)),
                (625, Callout::LookingGreat(9)),
            ]
        );
        assert_eq!(
            Callout::LookingGreat(8).text(),
            "You're looking great at 8 minutes."
        );
        // Never without an ignition.
        assert!(run(600, |_| Situation::default()).is_empty());
    }

    #[test]
    fn apollo14_has_haises_calls_and_the_workaround() {
        // The scenario starts 600 s before PDI; ignition at 610 s, P64 at 1133 s, the low-level
        // light at 1320 s, contact at 1370 s.
        let said = run_for(Mission::Apollo14, 1_400, |t| {
            let mut s = burning(if t >= 1_133.0 { 64 } else { 63 });
            s.observation.engine_on = (610.0..1_371.0).contains(&t);
            s.observation.des_qty = t >= 1_320.0;
            s.observation.contact = t >= 1_370.0;
            s.thrust = if t >= 1_000.0 { 0.6 } else { 0.925 };
            s
        });
        assert_eq!(
            said,
            [
                (347, Callout::WorkaroundBeforeTig),
                (385, Callout::GoForFraMauro),
                (615, Callout::WorkaroundAfterIgnition),
                (675, Callout::GoAt(1)),
                (793, Callout::GoAt(3)),
                (850, Callout::GoAt(4)),
                (918, Callout::GoAt(5)),
                (953, Callout::ThrottleDownAt),
                (1_090, Callout::GoAt(8)),
                (1_160, Callout::AntaresGoForLanding),
                (1_328, Callout::LowLevel),
                (1_355, Callout::Fuel(60)),
            ]
        );
        assert!(
            Callout::WorkaroundBeforeTig
                .text()
                .contains("1011 Enter, 107 Enter")
        );
        assert!(
            Callout::WorkaroundAfterIgnition
                .text()
                .contains("105 Enter, 400 Enter, 0")
        );
        assert_eq!(Callout::GoAt(8).text(), "Antares, Houston. You're Go at 8.");
        assert_eq!(Callout::GoAt(5).text(), "Antares, Houston. You're Go at 5.");
    }

    #[test]
    fn apollo12_has_carrs_calls() {
        // Ignition at 10 s, P64 at 520 s, the low-level light at 690 s, contact at 720 s and
        // shutdown at 721 s.
        let said = run_for(Mission::Apollo12, 900, |t| {
            let mut s = burning(if t >= 520.0 { 64 } else { 63 });
            s.observation.engine_on = (10.0..721.0).contains(&t);
            s.observation.des_qty = t >= 690.0;
            s.observation.contact = t >= 720.0;
            s.thrust = if t >= 400.0 { 0.6 } else { 0.925 };
            s
        });
        assert_eq!(
            said,
            [
                (126, Callout::LookingGood(2)),
                (205, Callout::LookingGood(3)),
                (251, Callout::LookingGood(4)),
                (373, Callout::LookingGood(6)),
                (490, Callout::LookingGood(8)),
                (526, Callout::CopyP64),
                (554, Callout::IntrepidGoForLanding),
                (699, Callout::LowLevel),
                (718, Callout::Fuel(30)),
                (720, Callout::CopyContact),
                (849, Callout::StayForT1),
            ]
        );
        let texts: Vec<String> = said.iter().map(|(_, c)| c.text()).collect();
        assert!(texts.iter().all(|t| !t.contains("Eagle")), "{texts:?}");
        assert_eq!(
            Callout::LookingGood(6).text(),
            "Intrepid, Houston. You're looking good at 6."
        );
        assert!(Callout::SiteUpdate.text().contains("plus 04200"));
        // Contact cancels the low-level calls not yet made.
        let early = run_for(Mission::Apollo12, 800, |t| {
            let mut s = burning(64);
            s.observation.des_qty = t >= 10.0;
            s.observation.contact = t >= 15.0;
            s
        });
        assert!(
            early
                .iter()
                .all(|(_, c)| !matches!(c, Callout::LowLevel | Callout::Fuel(_))),
            "{early:?}"
        );
    }

    #[test]
    fn p64_brings_the_go_for_landing() {
        let said = run(60, |t| burning(if t >= 10.0 { 64 } else { 63 }));
        assert_eq!(said, [(36, Callout::GoForLanding)]);
    }

    #[test]
    fn the_fuel_calls_count_down_to_bingo_until_contact() {
        let fuel = |contact_at: f64| {
            move |t: f64| {
                let mut s = burning(64);
                s.observation.des_qty = t >= 10.0;
                s.observation.contact = t >= contact_at;
                s
            }
        };
        assert_eq!(
            but_go(run(120, fuel(1000.0))),
            [(44, Callout::Fuel(60)), (74, Callout::Fuel(30))]
        );
        assert_eq!(but_go(run(120, fuel(60.0))), [(44, Callout::Fuel(60))]);
        assert_eq!(Callout::Fuel(30).text(), "30 seconds.");
    }

    #[test]
    fn the_shutdown_after_contact_is_copied() {
        let said = but_go(run(60, |t| {
            let mut s = burning(64);
            s.observation.contact = t >= 10.0;
            s.observation.engine_on = t < 12.0;
            s
        }));
        assert_eq!(
            said,
            [(24, Callout::CopyYouDown), (33, Callout::Tranquility)]
        );
        assert!(
            Callout::Tranquility
                .text()
                .contains("We're breathing again.")
        );
    }

    /// The Apollo 11 descent replayed from ignition (102:33:05): each call-out within 5 s of the
    /// transcript [SRC-06].
    #[test]
    fn the_apollo_11_replay_matches_the_transcript() {
        let said = run(800, |t| {
            let mut s = burning(if t >= 517.0 { 64 } else { 63 });
            s.thrust = if t >= 386.0 { 0.6 } else { 0.925 };
            for (at, code) in [(321.0, 0o1202), (554.0, 0o1201)] {
                if t >= at {
                    s.alarm = Some(code);
                    s.observation.lights[PROG] = t < at + 10.0;
                }
            }
            s.observation.des_qty = t >= 686.0;
            s.observation.contact = t >= 755.0;
            s.observation.engine_on = t < 758.0;
            s
        });
        // Transcript times, seconds after ignition.
        let transcript = [
            (348, Callout::GoOnThatAlarm),
            (391, Callout::ThrottleDown),
            (423, Callout::LookingGreat(7)),
            (480, Callout::LookingGreat(8)),
            (526, Callout::LookingGreat(9)),
            (543, Callout::GoForLanding),
            (560, Callout::SameType(0o1201)),
            (717, Callout::Fuel(60)),
            (746, Callout::Fuel(30)),
            (772, Callout::CopyYouDown),
            (781, Callout::Tranquility),
        ];
        assert_eq!(said.len(), transcript.len(), "{said:?}");
        for ((t, c), (expected, call)) in said.into_iter().zip(transcript) {
            assert_eq!(c, call);
            assert!(
                t.abs_diff(expected) <= 5,
                "{c:?} at {t} s, transcript {expected} s"
            );
        }
    }
}
