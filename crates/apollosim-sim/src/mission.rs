//! The missions and their phases offered on the mission select screen: one catalogue, the single
//! source of mission data for the front-end and the scenarios.
//!
//! Three missions can be flown, each through its powered descent: Apollo 11, Apollo 12 (APS-106)
//! and Apollo 14 (APS-113).
//! The other phases are listed as coming soon, without invented difficulty or duration.
//!
//! Apollo 12's descent data come from its mission report [SRC-32]:
//! - table 5-III: PDI at 110:20:38, 8.0 n.mi., 5,566 ft/s, flight-path angle −0.02°, at
//!   6.76° S 7.82° W (the latitude's second digit is hard to read in the scan);
//! - table A-I: the LM at DOI ignition 33,971.8 lb and at DOI cutoff 33,719.3 lb;
//! - §8.13: descent propellant loaded 18,429 lb; ascent 5,236 lb; RCS 634 lb;
//! - §4.2.1 and table 4-I: a 4,200 ft downrange error, corrected by the crew with Noun 69 at
//!   110:22:27.
//!
//! The target is Surveyor III, as flown, at its LROC position [SRC-34]. The planned landing time
//! is 11 min 56 s after PDI, the press kit's touchdown.
//!
//! Adaptations (APS-106):
//! - Luminary099 flies both missions. Apollo 12 flew Luminary116, whose Noun 69 let the crew key
//!   the update; Luminary099's noun 69 is SPARE, so the ground uplinks it at the time the crew
//!   entered it.
//! - The DOI cutoff mass stands for the mass at PDI: the RCS propellant used in the coast is not
//!   reported.
//! - Both sites lie on the simulation's landing-site sphere.
//!
//! Apollo 14's descent data come from its mission report [SRC-35]:
//! - table 6-III: PDI at 108:02:26.5, 7.8 n.mi., 5,565.6 ft/s, flight-path angle +0.08°, at
//!   7.38° S 1.57° W; touchdown at 108:15:09.3;
//! - table A-II and §8.11: the LM at PDI ignition 34,067.8 lb; descent propellant loaded
//!   18,417.2 lb, none burned before PDI (the CSM made DOI, docked); ascent 5,225.2 lb; RCS 634 lb;
//! - table 8-V: the +2,800 ft landing site update at 108:04:49.8;
//! - §8.6: the ABORT switch sending its discrete by itself, and the workaround.
//!
//! The target is the LM's LROC position [SRC-34], 3.64589° S, 342.52806° E, moved 55 ft south and
//! 165 ft west: the mission report puts the landing 55 ft north and 165 ft east of it (§6.2.2).
//!
//! Adaptations (APS-113): the abort switch is failed for the whole scenario (on the day the
//! discrete came and went); the workaround is keyed in Luminary099's terms (see
//! [`APOLLO14_WORKAROUND`]); the 1,800 ft target error left after the update and the landing radar
//! scale problem are not modelled.

use std::time::Duration;

use crate::debrief;

/// What a phase that can be flown carries for its briefing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flight {
    /// From 1 (easy) to 5.
    pub difficulty: u8,
    /// Duration in minutes.
    pub minutes: u16,
    /// The program alarm codes met on the way (octal codes written as read, e.g. 1202).
    pub alarms: &'static [u16],
}

/// One phase of the mission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phase {
    /// Two digits, in mission order.
    pub number: &'static str,
    /// The phase's name.
    pub name: &'static str,
    /// The vehicle and the programs it flies, e.g. `LM · P63 → P66`.
    pub programs: &'static str,
    /// The briefing's heading.
    pub heading: &'static str,
    /// The briefing's text, one paragraph.
    pub briefing: &'static str,
    /// `Some` for a phase that can be flown.
    pub flight: Option<Flight>,
}

impl Phase {
    /// Whether the phase can be launched.
    pub fn flyable(&self) -> bool {
        self.flight.is_some()
    }
}

const fn soon(
    number: &'static str,
    name: &'static str,
    programs: &'static str,
    heading: &'static str,
    briefing: &'static str,
) -> Phase {
    Phase {
        number,
        name,
        programs,
        heading,
        briefing,
        flight: None,
    }
}

/// The phases of Apollo 11, in mission order.
pub const PHASES: [Phase; 9] = [
    Phase {
        number: "01",
        name: "Launch & Earth orbit",
        programs: "CM · P11 P52",
        heading: "Launch & Earth orbit — Kennedy Space Center",
        briefing: "The Saturn V flies itself from pad 39A: the lift-off starts P11, watch the \
                   boost on V06N62. In orbit V82E shows apogee and perigee; j jumps to the \
                   night pass, where P52 (V37E52E) realigns the platform on Menkent and Nunki. \
                   Then j jumps on to Go for TLI and phase 02.",
        flight: Some(Flight {
            difficulty: 2,
            // Range zero to phase 02's start at 2:34:00.
            minutes: 154,
            alarms: &[],
        }),
    },
    Phase {
        number: "02",
        name: "Translunar injection",
        programs: "CM · P30 P40 P47",
        heading: "Translunar injection — leaving Earth orbit",
        briefing: "The S-IVB relights at 2:44:16 and flies TLI by itself: watch it with V16N62E \
                   and the EMS. Then j jumps to each burn: load the PAD in P30 (V37E30E), fly \
                   it in P40 (V37E40E, PRO at V50N18, PRO at V99) and reach the Moon with a \
                   pericynthion of 50 to 75 n.mi.",
        flight: Some(Flight {
            difficulty: 3,
            // 2:34:00 to lunar orbit insertion at 75:49:50.4 [SRC-08 table 7-II].
            minutes: 4_396,
            alarms: &[],
        }),
    },
    Phase {
        number: "03",
        name: "Lunar orbit insertion",
        programs: "CM · P30 P40",
        heading: "Lunar orbit insertion — behind the Moon",
        briefing: "Columbia and Eagle are 15 minutes from the Moon and the LOI-1 PAD is read \
                   up. Load it in P30 (V37E30E), fly it in P40 (V37E40E, PRO at V50N18, PRO at \
                   V99): six minutes of SPS out of contact with Houston. Then j jumps to the \
                   LOI-2 PAD: brake once more into a 66 by 54 n.mi. orbit.",
        flight: Some(Flight {
            difficulty: 3,
            // 075:35:00 to the AOS after LOI-2, 080:35:00 [SRC-47].
            minutes: 300,
            alarms: &[],
        }),
    },
    Phase {
        number: "04",
        name: "Undocking & DOI",
        programs: "LM · P30 P40",
        heading: "Undocking & descent orbit insertion — Eagle has wings",
        briefing: "Eagle has just undocked from Columbia. j jumps to Houston's DOI PAD: load it \
                   in P30 (V37E30E), then j to 15 minutes before TIG and fly it in P40 \
                   (V37E40E, PRO then ENTR at V50N18, PRO at V99) with the descent engine \
                   behind the Moon: 10% for 15 s, then ] to 40%. Null the residuals and coast \
                   down to 50,000 ft, ten minutes before PDI.",
        flight: Some(Flight {
            difficulty: 3,
            // Undocking 100:12:00 to phase 05's start, 102:23:05 [SRC-08, SRC-48].
            minutes: 131,
            alarms: &[],
        }),
    },
    Phase {
        number: "05",
        name: "Powered descent",
        programs: "LM · P63 → P66",
        heading: "Powered descent — Sea of Tranquility",
        briefing: "Fly P63 braking from 50 000 ft, then P64 approach with the Landing Point \
                   Designator. Take manual control in P66 and land before the fuel runs out.",
        flight: Some(Flight {
            difficulty: 3,
            // PDI 102:33:05 to lunar contact 102:45:40 (SRC-06).
            minutes: 12,
            alarms: &[1201, 1202],
        }),
    },
    Phase {
        number: "06",
        name: "Lunar surface",
        programs: "LM · P57",
        heading: "Lunar surface — Tranquility Base",
        briefing: "Eagle has landed and Houston says Stay. Align the platform three times in \
                   P57 (V37E57E) with the alignment optical telescope: y turns it to a detent, \
                   B N and G T set the cursor and the spiral on the star, M marks; load the \
                   readings in V06N79. Two stars first, then j over the moonwalk and the rest \
                   to the drift check, then the lift-off alignment to the landing site at TIG \
                   124:22:00. End within 0.1° of it.",
        flight: Some(Flight {
            difficulty: 4,
            // 102:46:00, just after touchdown, to phase 07's start, 124:18:00 [SRC-49].
            minutes: 1_292,
            alarms: &[],
        }),
    },
    Phase {
        number: "07",
        name: "Ascent to orbit",
        programs: "LM · P12",
        heading: "Ascent to orbit — leaving Tranquility Base",
        briefing: "P12 counts down to TIG 124:22:00. PRO at V06N33; at V06N76 load the PAD, \
                   V25N76E +55349E +00322E +00017E, and PRO; at V99 press ABORT STAGE (S) and \
                   PRO. The ascent engine has no throttle: P12 steers to 60,000 ft.",
        flight: Some(Flight {
            difficulty: 2,
            // Lift-off 124:22:00.8 to insertion 124:29:17 [SRC-08].
            minutes: 7,
            alarms: &[],
        }),
    },
    Phase {
        number: "08",
        name: "Rendezvous & docking",
        programs: "LM · P20 P32 → P35 P41",
        heading: "Rendezvous & docking — joining Columbia",
        briefing: "Lock the radar on Columbia with P20, then fly the coelliptic sequence: P32 \
                   (CSI, TIG 125:19:34.70), P33 (CDH), P34 (TPI on the 26.6° line of sight) and \
                   P35 for the midcourses, each burn nulled in P41 with the translation \
                   controller. Brake on the radar to station-keeping.",
        flight: Some(Flight {
            difficulty: 4,
            // 124:51:00 to station-keeping at 127:52:05 [SRC-39].
            minutes: 181,
            alarms: &[],
        }),
    },
    Phase {
        number: "09",
        name: "Transearth & entry",
        programs: "CM · P61 → P67",
        heading: "Transearth & entry — the way home",
        briefing: "The coast home is flown for you: Columbia is 23 minutes out. Key V37E61E and \
                   PRO through the splash target, the entry data and the range; P62 asks for \
                   CM/SM separation (V50N25 00041): PRO. P63 waits for 0.05 g, then P64, P65 \
                   and P67 steer the lift to the Pacific: watch the g, the blackout and the \
                   parachutes.",
        flight: Some(Flight {
            difficulty: 2,
            // 194:40:00 to the landing at 195:18:35 [SRC-08 table 3-I].
            minutes: 39,
            alarms: &[],
        }),
    },
];

/// The index of the launch and the Earth orbit (APS-121), flown on Apollo 11 only.
pub const LAUNCH: usize = 0;

/// The launch as a phase still to come, for the missions that do not fly it yet.
const LAUNCH_SOON: Phase = soon(
    "01",
    "Launch & Earth orbit",
    "CM · P11",
    "Launch & Earth orbit — Kennedy Space Center",
    "Ride the Saturn V to a parking orbit while the command module computer monitors the \
     boost, then check out the spacecraft.",
);

/// The index of the phase chosen first: the powered descent, flown on every mission.
pub const FIRST: usize = 4;

/// The index of the translunar injection (APS-104), flown on Apollo 11 only.
pub const TRANSLUNAR: usize = 1;

/// The index of lunar orbit insertion (APS-122), flown on Apollo 11 only.
pub const LUNAR_ORBIT: usize = 2;

/// The index of undocking and DOI (APS-123), flown on Apollo 11 only.
pub const UNDOCKING: usize = 3;

/// The index of the lunar surface (APS-124), flown on Apollo 11 only.
pub const SURFACE: usize = 5;

/// The lunar surface as a phase still to come, for the missions that do not fly it yet.
const SURFACE_SOON: Phase = soon(
    "06",
    "Lunar surface",
    "LM · P57",
    "Lunar surface — the stay",
    "Align the platform with the telescope, walk on the Moon and get ready for lift-off.",
);

/// Undocking and DOI as a phase still to come, for the missions that do not fly it yet.
const UNDOCKING_SOON: Phase = soon(
    "04",
    "Undocking & DOI",
    "LM · P30 P40",
    "Undocking & descent orbit insertion",
    "Eagle separates from Columbia and lowers its orbit to 50 000 ft above the landing \
     site.",
);

/// Lunar orbit insertion as a phase still to come, for the missions that do not fly it yet.
const LUNAR_ORBIT_SOON: Phase = soon(
    "03",
    "Lunar orbit insertion",
    "CM · P40",
    "Lunar orbit insertion — behind the Moon",
    "Burn the service propulsion engine out of contact with Earth to brake into lunar \
     orbit.",
);

/// The translunar injection as a phase still to come, for the missions that do not fly it yet.
const TRANSLUNAR_SOON: Phase = soon(
    "02",
    "Translunar injection",
    "CM · P30 P40",
    "Translunar injection — leaving Earth orbit",
    "The S-IVB stage relights over the Pacific and sends the spacecraft on its way to the \
     Moon.",
);

/// The index of the ascent to orbit (APS-102), flown on Apollo 11 only.
pub const ASCENT: usize = 6;

/// The index of the rendezvous (APS-103), flown on Apollo 11 only.
pub const RENDEZVOUS: usize = 7;

/// The index of the entry (APS-105), flown on Apollo 11 only.
pub const ENTRY: usize = 8;

/// The entry as a phase still to come, for the missions that do not fly it yet.
const ENTRY_SOON: Phase = soon(
    "09",
    "Transearth & entry",
    "CM · P61 → P67",
    "Transearth & entry — the way home",
    "Leave lunar orbit, cross back to Earth and fly the entry to splashdown in the \
     Pacific.",
);

/// The rendezvous as a phase still to come, for the missions that do not fly it yet.
const RENDEZVOUS_SOON: Phase = soon(
    "08",
    "Rendezvous & docking",
    "LM · P20 P34",
    "Rendezvous & docking — joining the command module",
    "Track the command module with the rendezvous radar and close in for docking.",
);

/// The ascent as a phase still to come, for the missions that do not fly it yet.
const ASCENT_SOON: Phase = soon(
    "07",
    "Ascent to orbit",
    "LM · P12",
    "Ascent to orbit — leaving the Moon",
    "Fire the ascent engine from the descent stage and climb back to lunar orbit.",
);

/// Apollo 12's phases: Apollo 11's, its descent to the Ocean of Storms.
pub const PHASES_12: [Phase; 9] = {
    let mut phases = PHASES;
    phases[FIRST] = Phase {
        number: "05",
        name: "Powered descent",
        programs: "LM · P63 → P66",
        heading: "Powered descent — Ocean of Storms",
        briefing: "Fly Intrepid to Surveyor III, the first pinpoint landing: Houston uplinks a \
                   4,200 ft site update after ignition.",
        flight: Some(Flight {
            difficulty: 3,
            // PDI 110:20:38 to lunar contact 110:32:36 [SRC-32 table 4-I].
            minutes: 12,
            alarms: &[],
        }),
    };
    phases[LAUNCH] = LAUNCH_SOON;
    phases[TRANSLUNAR] = TRANSLUNAR_SOON;
    phases[LUNAR_ORBIT] = LUNAR_ORBIT_SOON;
    phases[UNDOCKING] = UNDOCKING_SOON;
    phases[SURFACE] = SURFACE_SOON;
    phases[ASCENT] = ASCENT_SOON;
    phases[RENDEZVOUS] = RENDEZVOUS_SOON;
    phases[ENTRY] = ENTRY_SOON;
    phases
};

/// Apollo 14's phases: Apollo 11's, its descent to Fra Mauro with the failed ABORT switch.
pub const PHASES_14: [Phase; 9] = {
    let mut phases = PHASES;
    phases[FIRST] = Phase {
        number: "05",
        name: "Powered descent",
        programs: "LM · P63 → P66",
        heading: "Powered descent — Fra Mauro",
        briefing: "Antares' ABORT switch is failed. At V99 let TIG pass, key V21N01E 1011E 107E, \
                   PRO; after ignition V25N07E 105E 400E 0E, then V21N01E 1011E 77E.",
        flight: Some(Flight {
            difficulty: 4,
            // PDI 108:02:26.5 to touchdown 108:15:09.3 [SRC-35 table 6-III].
            minutes: 13,
            alarms: &[],
        }),
    };
    phases[LAUNCH] = LAUNCH_SOON;
    phases[TRANSLUNAR] = TRANSLUNAR_SOON;
    phases[LUNAR_ORBIT] = LUNAR_ORBIT_SOON;
    phases[UNDOCKING] = UNDOCKING_SOON;
    phases[SURFACE] = SURFACE_SOON;
    phases[ASCENT] = ASCENT_SOON;
    phases[RENDEZVOUS] = RENDEZVOUS_SOON;
    phases[ENTRY] = ENTRY_SOON;
    phases
};

/// Apollo 14's workaround as Luminary099 takes it (APS-113), each entry with when it is keyed.
///
/// Flown on Luminary178 [SRC-36, SRC-37]: `V21N01E 1010E 107E` before ignition (the mode register
/// says P71, so the abort check lets the discrete pass), the throttle-up by hand at TIG + 26 s,
/// `V25N07E 101E 200E 1E` (ZOOMFLAG: throttle-up done, guidance steering on),
/// `V25N07E 105E 400E 0E` (LETABORT reset) and `V21N01E 1010E 77E` (P63 back).
///
/// Luminary099 keeps the mode register at 1011 and has no ZOOMFLAG: at TIG it schedules the
/// throttle-up and the landing guidance (P63ZOOM) only if the mode register reads 63 [SRC-01
/// `BURN_BABY_BURN--MASTER_IGNITION_ROUTINE.agc`, TIG-0, `CHECKMM 63`]. So the first entry waits
/// at the flashing V99 until TIG has passed, and PRO comes after it; ignition sets LETABORT with
/// the mode register already 71 [`P70-P71.agc`, 10,11, P71NOW?].
pub const APOLLO14_WORKAROUND: [(&str, &str); 3] = [
    (
        "at the flashing V99, after TIG, then PRO",
        "V21N01E1011E107E",
    ),
    ("after ignition", "V25N07E105E400E0E"),
    ("after ignition", "V21N01E1011E77E"),
];

/// The entry that enables the abort programs again (the switch still failed, P70 follows).
pub const APOLLO14_REENABLE: &str = "V25N07E105E400E1E";

/// A mission whose powered descent can be flown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mission {
    /// Apollo 11, July 1969: Eagle to the Sea of Tranquility.
    #[default]
    Apollo11,
    /// Apollo 12, November 1969: Intrepid to Surveyor III, in the Ocean of Storms.
    Apollo12,
    /// Apollo 14, February 1971: Antares to Fra Mauro, with a failed ABORT switch.
    Apollo14,
}

impl Mission {
    /// Every mission, in order.
    pub const ALL: [Mission; 3] = [Mission::Apollo11, Mission::Apollo12, Mission::Apollo14];

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Mission::Apollo11 => "Apollo 11",
            Mission::Apollo12 => "Apollo 12",
            Mission::Apollo14 => "Apollo 14",
        }
    }

    /// When it flew.
    pub fn date(self) -> &'static str {
        match self {
            Mission::Apollo11 => "July 1969",
            Mission::Apollo12 => "November 1969",
            Mission::Apollo14 => "February 1971",
        }
    }

    /// The lunar module's call sign.
    pub fn lm(self) -> &'static str {
        match self {
            Mission::Apollo11 => "Eagle",
            Mission::Apollo12 => "Intrepid",
            Mission::Apollo14 => "Antares",
        }
    }

    /// Its phases, in mission order.
    pub fn phases(self) -> &'static [Phase; 9] {
        match self {
            Mission::Apollo11 => &PHASES,
            Mission::Apollo12 => &PHASES_12,
            Mission::Apollo14 => &PHASES_14,
        }
    }

    /// Its powered descent.
    pub fn descent(self) -> &'static Descent {
        match self {
            Mission::Apollo11 => &APOLLO11,
            Mission::Apollo12 => &APOLLO12,
            Mission::Apollo14 => &APOLLO14,
        }
    }

    /// Its ascent from the surface, when it can be flown (APS-102: Apollo 11 only).
    pub fn ascent(self) -> Option<&'static Ascent> {
        match self {
            Mission::Apollo11 => Some(&APOLLO11_ASCENT),
            Mission::Apollo12 | Mission::Apollo14 => None,
        }
    }

    /// Its rendezvous with the command module, when it can be flown (APS-103: Apollo 11 only).
    pub fn rendezvous(self) -> Option<&'static Rendezvous> {
        match self {
            Mission::Apollo11 => Some(&APOLLO11_RENDEZVOUS),
            Mission::Apollo12 | Mission::Apollo14 => None,
        }
    }

    /// Its word in a saved flight.
    pub fn word(self) -> &'static str {
        match self {
            Mission::Apollo11 => "apollo11",
            Mission::Apollo12 => "apollo12",
            Mission::Apollo14 => "apollo14",
        }
    }

    /// The mission saved as `word`.
    pub fn from_word(word: &str) -> Option<Mission> {
        Mission::ALL.into_iter().find(|m| m.word() == word)
    }

    /// The next mission, wrapping.
    #[must_use]
    pub fn next(self) -> Mission {
        match self {
            Mission::Apollo11 => Mission::Apollo12,
            Mission::Apollo12 => Mission::Apollo14,
            Mission::Apollo14 => Mission::Apollo11,
        }
    }
}

/// What the LM weighs at the start of the descent, as its mission report gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MassData {
    /// The docked LM with every tank full, lb, less descent orbit insertion's propellant from the
    /// rocket equation with its velocity change, ft/s (Apollo 11).
    Docked {
        /// The docked LM, every tank full, lb.
        docked: f64,
        /// Ascent propellant loaded, lb.
        ascent: f64,
        /// Descent orbit insertion's velocity change, ft/s.
        doi: f64,
    },
    /// The LM after descent orbit insertion, lb (Apollo 12): its total; the descent propellant
    /// loaded and burned by DOI; the ascent and RCS propellant.
    AfterDoi {
        /// The LM after DOI, lb.
        total: f64,
        /// Descent propellant loaded, lb.
        descent_loaded: f64,
        /// Descent propellant DOI burned, lb.
        doi_burned: f64,
        /// Ascent propellant loaded, lb.
        ascent: f64,
        /// RCS propellant loaded, both systems, lb.
        rcs: f64,
    },
}

/// The ground's landing site update.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteUpdate {
    /// When the computer takes it, ground elapsed time.
    pub at: Duration,
    /// How far downrange it moves the site, ft; the navigation error it corrects.
    pub downrange: f64,
}

/// A mission's powered descent: where and when it starts, what the LM weighs, where it lands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Descent {
    /// Powered descent initiation, ground elapsed time.
    pub pdi: Duration,
    /// The altitude at PDI above the landing site, ft.
    pub altitude: f64,
    /// The space-fixed speed at PDI, ft/s.
    pub speed: f64,
    /// The flight-path angle at PDI, degrees.
    pub flight_path: f64,
    /// The PDI point, (latitude, longitude), degrees.
    pub pdi_point: (f64, f64),
    /// The target, (latitude, longitude), degrees.
    pub target: (f64, f64),
    /// The target's name in the debrief.
    pub target_name: &'static str,
    /// The masses.
    pub masses: MassData,
    /// The planned landing time TLAND, after PDI.
    pub landing: Duration,
    /// The navigation error and the update that corrects it, if any.
    pub update: Option<SiteUpdate>,
    /// The debrief's reference points.
    pub profile: debrief::Profile,
    /// Whether the ABORT switch sends its discrete by itself (Apollo 14).
    pub abort_fault: bool,
}

impl Descent {
    /// The start of the scenario: ten minutes before PDI.
    pub fn start(&self) -> Duration {
        self.pdi.saturating_sub(Duration::from_secs(600))
    }
}

/// A lunar ascent: the surface before lift-off to orbit insertion (APS-102).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ascent {
    /// The start of the scenario, ground elapsed time: about four minutes before TIG.
    pub start: Duration,
    /// The time of ignition, ground elapsed time (N33).
    pub tig: Duration,
    /// The insertion targets from the ascent PAD (N76): horizontal velocity, ft/s.
    pub horizontal: f64,
    /// Radial velocity at insertion, ft/s.
    pub radial: f64,
    /// Crossrange to correct, n.mi.
    pub crossrange: f64,
    /// The injection altitude above the site, ft (HINJECT).
    pub altitude: f64,
    /// The ascent stage without propellants at lift-off, lb.
    pub ascent_dry: f64,
    /// The ascent propellant loaded, lb.
    pub ascent_propellant: f64,
    /// The RCS propellant at lift-off, lb.
    pub rcs: f64,
    /// The descent stage left on the surface: structure, lb.
    pub descent_structure: f64,
    /// The descent propellant left in its tanks, lb.
    pub descent_propellant: f64,
    /// The flown ascent engine burn, lift-off to insertion.
    pub burn: Duration,
    /// The ascent propellant left at jettison, lb (no later ascent engine burn).
    pub propellant_left: f64,
    /// The flown insertion: altitude, ft.
    pub flown_altitude: f64,
    /// The flown insertion: radial velocity, ft/s.
    pub flown_radial: f64,
    /// The flown insertion: horizontal velocity, ft/s.
    pub flown_horizontal: f64,
    /// The orbit after trimming the residuals: apolune by perilune, n.mi.
    pub orbit: (f64, f64),
    /// The debrief's reference points.
    pub profile: debrief::Profile,
}

impl Ascent {
    /// The LM's mass at lift-off, lb.
    pub fn lift_off_mass(&self) -> f64 {
        self.ascent_dry + self.ascent_propellant + self.rcs
    }
}

/// Apollo 11's ascent [SRC-08 §5.6, table 5-V and the mass properties; SRC-38 for the PAD and
/// the times]. The ascent dry mass is what the lift-off mass leaves after the loaded propellants
/// (research R1); the descent stage is the landed mass less the lift-off mass.
pub const APOLLO11_ASCENT: Ascent = Ascent {
    start: get(124, 18, 0),
    tig: get(124, 22, 0),
    horizontal: 5_534.9,
    radial: 32.2,
    crossrange: 1.7,
    altitude: 60_000.0,
    ascent_dry: 5_223.6,
    ascent_propellant: 5_238.0,
    rcs: 315.0,
    descent_structure: 4_606.6,
    descent_propellant: 770.0,
    burn: Duration::from_secs(435),
    propellant_left: 402.0,
    flown_altitude: 60_300.0,
    flown_radial: 32.0,
    flown_horizontal: 5_537.0,
    orbit: (47.3, 9.5),
    profile: debrief::APOLLO11_ASCENT,
};

/// A burn flown during the rendezvous, as Apollo 11 flew it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlownBurn {
    /// Its name: CSI, CDH, TPI, MCC1, MCC2.
    pub name: &'static str,
    /// Ignition, ground elapsed time.
    pub tig: Duration,
    /// The velocity change as the crew read it, ft/s: N81 (local vertical: forward, right,
    /// down) for CSI, CDH and TPI, N85 (body axes) for the midcourses.
    pub components: [f64; 3],
    /// Its magnitude, ft/s.
    pub total: f64,
}

/// The rendezvous with the command module (APS-103): from after insertion to station-keeping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rendezvous {
    /// The start of the scenario, ground elapsed time.
    pub start: Duration,
    /// Orbit insertion, ground elapsed time.
    pub insertion: Duration,
    /// The LM's orbit after insertion: apolune by perilune, n.mi., its perilune over the site;
    /// the LM is at its apolune at the CSI PAD's TIG, where the coelliptic plan puts CSI.
    pub lm_orbit: (f64, f64),
    /// The command module's orbit: apolune by perilune, n.mi.
    pub csm_orbit: (f64, f64),
    /// The command module's perilune from the site's direction, degrees, along the orbit.
    pub csm_perilune: f64,
    /// How far ahead of the LM the command module is at the start, degrees.
    pub lead: f64,
    /// The CSI PAD's TIG (N11).
    pub tcsi: Duration,
    /// The CSI PAD's TPI time (N37).
    pub ttpi: Duration,
    /// The ascent stage's mass at insertion, lb.
    pub mass: f64,
    /// The ascent propellant left, lb.
    pub ascent_propellant: f64,
    /// The RCS propellant left after the ascent, lb.
    pub rcs: f64,
    /// Station-keeping must be reached by then.
    pub deadline: Duration,
    /// Station-keeping: within this range of the command module, ft.
    pub station_range: f64,
    /// ... and closing or opening slower than this, ft/s.
    pub station_rate: f64,
    /// Apollo 11's burns.
    pub burns: [FlownBurn; 5],
    /// Station-keeping on Apollo 11 ("We're station-keeping.").
    pub station_keeping: Duration,
    /// Apollo 11's range and range rate call-outs, for the debrief.
    pub profile: debrief::Profile,
}

/// Apollo 11's rendezvous [SRC-08 §5.7, tables 5-VI and 5-VII; SRC-39 for the PAD and the
/// calls]. The orbits' phasing and the CSM's perilune were chosen so that the nominal sequence
/// falls on the flown times (research R1).
pub const APOLLO11_RENDEZVOUS: Rendezvous = Rendezvous {
    start: get(124, 51, 0),
    insertion: get(124, 29, 17),
    lm_orbit: (47.3, 9.5),
    csm_orbit: (62.4, 56.6),
    csm_perilune: 240.0,
    lead: 9.232,
    tcsi: get_ms(125, 19, 34_700),
    ttpi: get(126, 57, 0),
    mass: 5_928.6,
    ascent_propellant: 402.0,
    rcs: 251.0,
    deadline: get(128, 15, 0),
    station_range: 200.0,
    station_rate: 1.0,
    burns: [
        FlownBurn {
            name: "CSI",
            tig: get_ms(125, 19, 35_480),
            components: [51.5, 0.0, 0.0],
            total: 51.5,
        },
        FlownBurn {
            name: "CDH",
            tig: get_ms(126, 17, 46_360),
            components: [-8.1, -1.8, -18.2],
            total: 19.9,
        },
        FlownBurn {
            name: "TPI",
            tig: get_ms(127, 3, 31_600),
            components: [22.7, -1.5, -10.6],
            total: 25.1,
        },
        FlownBurn {
            name: "MCC1",
            tig: get_ms(127, 18, 30_800),
            components: [0.0, 0.4, 0.9],
            total: 1.0,
        },
        FlownBurn {
            name: "MCC2",
            tig: get_ms(127, 33, 30_800),
            components: [0.1, 1.2, 0.5],
            total: 1.3,
        },
    ],
    station_keeping: get(127, 52, 5),
    profile: debrief::APOLLO11_RENDEZVOUS,
};

/// GET from hours, minutes and milliseconds.
const fn get_ms(h: u64, m: u64, ms: u64) -> Duration {
    Duration::from_millis((h * 3600 + m * 60) * 1000 + ms)
}

/// GET from hours, minutes and seconds.
const fn get(h: u64, m: u64, s: u64) -> Duration {
    Duration::from_secs(h * 3600 + m * 60 + s)
}

/// Apollo 11's descent [SRC-08]; see [`crate::scenario`].
pub const APOLLO11: Descent = Descent {
    pdi: get(102, 33, 5),
    altitude: 49_376.0,
    speed: 5_564.9,
    flight_path: 0.03,
    pdi_point: (1.037, 39.371),
    target: (0.691, 23.72),
    target_name: "target",
    masses: MassData::Docked {
        docked: 33_294.5,
        ascent: 5_238.0,
        doi: 76.4,
    },
    // 12 min 35 s, Apollo 11's planned powered descent [SRC-08].
    landing: Duration::from_secs(755),
    update: None,
    profile: debrief::APOLLO11,
    abort_fault: false,
};

/// Apollo 12's descent [SRC-32, SRC-34].
pub const APOLLO12: Descent = Descent {
    pdi: get(110, 20, 38),
    // 8.0 n.mi.
    altitude: 8.0 * 1852.0 / 0.3048,
    speed: 5_566.0,
    flight_path: -0.02,
    pdi_point: (-6.76, -7.82),
    // Surveyor 3: 3.0162° S, 336.5820° E [SRC-34].
    target: (-3.0162, 336.582 - 360.0),
    target_name: "Surveyor III",
    masses: MassData::AfterDoi {
        total: 33_719.3,
        descent_loaded: 18_429.0,
        // DOI ignition less cutoff, table A-I.
        doi_burned: 33_971.8 - 33_719.3,
        ascent: 5_236.0,
        rcs: 634.0,
    },
    // 11 min 56 s, the press kit's touchdown after ignition.
    landing: Duration::from_secs(716),
    update: Some(SiteUpdate {
        at: get(110, 22, 27),
        downrange: 4_200.0,
    }),
    profile: debrief::APOLLO12,
    abort_fault: false,
};

/// Apollo 14's descent [SRC-35, SRC-34].
pub const APOLLO14: Descent = Descent {
    pdi: Duration::from_millis((108 * 3600 + 2 * 60 + 26) * 1000 + 500),
    // 7.8 n.mi.
    altitude: 7.8 * 1852.0 / 0.3048,
    speed: 5_565.6,
    flight_path: 0.08,
    pdi_point: (-7.38, -1.57),
    // The LM at 3.64589° S, 342.52806° E [SRC-34], less 55 ft north and 165 ft east [SRC-35
    // §6.2.2] on a 1,737.4 km Moon: 0.00055° of latitude, 0.00166° of longitude.
    target: (-3.64644, 342.52806 - 360.0 - 0.00166),
    target_name: "Fra Mauro target",
    masses: MassData::AfterDoi {
        total: 34_067.8,
        descent_loaded: 18_417.2,
        // DOI was made by the CSM, docked.
        doi_burned: 0.0,
        ascent: 5_225.2,
        rcs: 634.0,
    },
    // PDI 108:02:26.5 to touchdown 108:15:09.3.
    landing: Duration::from_secs(763),
    update: Some(SiteUpdate {
        at: Duration::from_millis((108 * 3600 + 4 * 60 + 49) * 1000 + 800),
        downrange: 2_800.0,
    }),
    profile: debrief::APOLLO14,
    abort_fault: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_phases_in_mission_order() {
        let a = Mission::Apollo11.ascent().unwrap();
        assert!((a.lift_off_mass() - 10_776.6).abs() < 1e-9);
        assert!(
            (a.lift_off_mass() + a.descent_structure + a.descent_propellant - 16_153.2).abs()
                < 1e-9
        );
        assert!(Mission::Apollo12.ascent().is_none() && Mission::Apollo14.ascent().is_none());
        for (i, phase) in PHASES.iter().enumerate() {
            assert_eq!(phase.number, format!("{:02}", i + 1));
            assert!(!phase.name.is_empty() && !phase.briefing.is_empty());
            assert!(phase.programs.starts_with("CM · ") || phase.programs.starts_with("LM · "));
        }
    }

    #[test]
    fn apollo14_figures_are_the_mission_reports() {
        let d = Mission::Apollo14.descent();
        assert_eq!(
            d.start(),
            Duration::from_millis((107 * 3600 + 52 * 60 + 26) * 1000 + 500)
        );
        assert!((d.altitude - 47_393.7).abs() < 0.1, "{}", d.altitude);
        assert!(d.abort_fault && !APOLLO11.abort_fault && !APOLLO12.abort_fault);
        assert_eq!(d.update.map(|u| u.downrange), Some(2_800.0));
        assert_eq!(Mission::Apollo14.lm(), "Antares");
        assert!(PHASES_14[FIRST].heading.contains("Fra Mauro"));
        // The briefing gives the adapted keys.
        for (_, keys) in APOLLO14_WORKAROUND {
            let spaced = keys.replace("1011E", " 1011E ").replace("105E", " 105E ");
            assert!(
                PHASES_14[FIRST]
                    .briefing
                    .replace(' ', "")
                    .contains(&keys.replace(' ', "")),
                "{spaced}"
            );
        }
        assert!(APOLLO14_REENABLE.ends_with("1E"));
    }

    #[test]
    fn three_missions_cycle_and_save_by_word() {
        assert_eq!(Mission::default(), Mission::Apollo11);
        for m in Mission::ALL {
            assert_eq!(Mission::from_word(m.word()), Some(m));
            assert_eq!(m.next().next().next(), m);
            assert!(m.phases()[FIRST].flyable());
            let d = m.descent();
            assert_eq!(d.start() + Duration::from_secs(600), d.pdi);
            if let Some(u) = d.update {
                assert!(u.at > d.pdi && u.at < d.pdi + d.landing);
            }
        }
        assert_eq!(Mission::from_word("apollo13"), None);
        assert_eq!(
            (Mission::Apollo12.name(), Mission::Apollo12.lm()),
            ("Apollo 12", "Intrepid")
        );
        assert!(PHASES_12[FIRST].heading.contains("Ocean of Storms"));
        assert!(PHASES_12[FIRST].briefing.contains("Surveyor III"));
    }

    #[test]
    fn apollo12_figures_are_the_mission_reports() {
        let d = Mission::Apollo12.descent();
        assert_eq!(d.pdi, Duration::from_secs(110 * 3600 + 20 * 60 + 38));
        assert!((d.altitude - 48_608.9).abs() < 0.1);
        assert_eq!(d.update.map(|u| u.downrange), Some(4_200.0));
        assert_eq!(d.target_name, "Surveyor III");
    }

    #[test]
    fn the_descent_and_apollo_11_s_ascent_can_be_flown() {
        let names = |phases: &[Phase]| -> Vec<&str> {
            phases
                .iter()
                .filter(|p| p.flyable())
                .map(|p| p.name)
                .collect()
        };
        assert_eq!(
            names(&PHASES),
            [
                "Launch & Earth orbit",
                "Translunar injection",
                "Lunar orbit insertion",
                "Undocking & DOI",
                "Powered descent",
                "Lunar surface",
                "Ascent to orbit",
                "Rendezvous & docking",
                "Transearth & entry"
            ]
        );
        assert_eq!(PHASES[ENTRY].number, "09");
        assert_eq!(PHASES.iter().position(Phase::flyable), Some(LAUNCH));
        assert!(
            PHASES.iter().all(Phase::flyable),
            "every phase of Apollo 11"
        );
        assert!(PHASES[LAUNCH].briefing.contains("V82E"));
        assert_eq!(PHASES[TRANSLUNAR].number, "02");
        assert_eq!(PHASES[LUNAR_ORBIT].number, "03");
        assert!(PHASES[LUNAR_ORBIT].briefing.contains("V37E30E"));
        assert_eq!(PHASES[UNDOCKING].number, "04");
        assert!(PHASES[UNDOCKING].briefing.contains("V37E40E"));
        assert_eq!(PHASES[SURFACE].number, "06");
        assert!(PHASES[SURFACE].briefing.contains("V37E57E"));
        assert_eq!(PHASES[ASCENT].number, "07");
        assert_eq!(PHASES[RENDEZVOUS].number, "08");
        for phases in [&PHASES_12, &PHASES_14] {
            assert_eq!(names(phases), ["Powered descent"]);
            assert_eq!(phases[ASCENT].name, "Ascent to orbit");
            assert_eq!(phases[RENDEZVOUS].name, "Rendezvous & docking");
        }
        assert!(PHASES[RENDEZVOUS].briefing.contains("125:19:34.70"));
        assert!(Mission::Apollo11.rendezvous().is_some());
        assert!(Mission::Apollo12.rendezvous().is_none());
        assert!(
            PHASES[ASCENT]
                .briefing
                .contains("V25N76E +55349E +00322E +00017E")
        );
    }

    #[test]
    fn apollo_11_s_burns_add_up() {
        let r = &APOLLO11_RENDEZVOUS;
        for b in r.burns {
            let n = b.components.iter().map(|c| c * c).sum::<f64>().sqrt();
            assert!((n - b.total).abs() < 0.15, "{}: {n}", b.name);
        }
        assert!(r.burns.windows(2).all(|w| w[0].tig < w[1].tig));
        assert!(r.start < r.tcsi && r.station_keeping < r.deadline);
    }

    #[test]
    fn the_descent_briefing_is_the_mock_up_one() {
        let flight = PHASES[FIRST].flight.unwrap();
        assert_eq!(
            flight,
            Flight {
                difficulty: 3,
                minutes: 12,
                alarms: &[1201, 1202],
            }
        );
        for phase in PHASES.iter().filter_map(|p| p.flight) {
            assert!((1..=5).contains(&phase.difficulty) && phase.minutes > 0);
        }
    }
}
