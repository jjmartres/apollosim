//! The missions and their phases offered on the mission select screen: one catalogue, the single
//! source of mission data for the front-end and the scenarios.
//!
//! Two missions can be flown, each through its powered descent: Apollo 11 and Apollo 12 (APS-106).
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
    soon(
        "01",
        "Launch & Earth orbit",
        "CM · P11",
        "Launch & Earth orbit — Kennedy Space Center",
        "Ride the Saturn V to a parking orbit while the command module computer monitors the \
         boost, then check out the spacecraft.",
    ),
    soon(
        "02",
        "Translunar injection",
        "CM · P15",
        "Translunar injection — leaving Earth orbit",
        "The S-IVB stage relights over the Pacific and sends Columbia and Eagle on their way \
         to the Moon.",
    ),
    soon(
        "03",
        "Lunar orbit insertion",
        "CM · P40",
        "Lunar orbit insertion — behind the Moon",
        "Burn the service propulsion engine out of contact with Earth to brake into lunar \
         orbit.",
    ),
    soon(
        "04",
        "Undocking & DOI",
        "LM · P30 P40",
        "Undocking & descent orbit insertion",
        "Eagle separates from Columbia and lowers its orbit to 50 000 ft above the landing \
         site.",
    ),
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
    soon(
        "06",
        "Lunar surface",
        "LM · P68",
        "Lunar surface — Tranquility Base",
        "Safe the lander after touchdown, confirm the landing site and stay for the \
         surface activities.",
    ),
    soon(
        "07",
        "Ascent to orbit",
        "LM · P12",
        "Ascent to orbit — leaving the Moon",
        "Fire the ascent engine from the descent stage and climb back to lunar orbit.",
    ),
    soon(
        "08",
        "Rendezvous & docking",
        "LM · P20 P34",
        "Rendezvous & docking — joining Columbia",
        "Track the command module with the rendezvous radar and close in for docking.",
    ),
    soon(
        "09",
        "Transearth & entry",
        "CM · P61 → P67",
        "Transearth & entry — the way home",
        "Leave lunar orbit, cross back to Earth and fly the entry to splashdown in the \
         Pacific.",
    ),
];

/// The index of the phase chosen first: the first that can be flown.
pub const FIRST: usize = 4;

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
    phases
};

/// A mission whose powered descent can be flown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mission {
    /// Apollo 11, July 1969: Eagle to the Sea of Tranquility.
    #[default]
    Apollo11,
    /// Apollo 12, November 1969: Intrepid to Surveyor III, in the Ocean of Storms.
    Apollo12,
}

impl Mission {
    /// Every mission, in order.
    pub const ALL: [Mission; 2] = [Mission::Apollo11, Mission::Apollo12];

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Mission::Apollo11 => "Apollo 11",
            Mission::Apollo12 => "Apollo 12",
        }
    }

    /// When it flew.
    pub fn date(self) -> &'static str {
        match self {
            Mission::Apollo11 => "July 1969",
            Mission::Apollo12 => "November 1969",
        }
    }

    /// The lunar module's call sign.
    pub fn lm(self) -> &'static str {
        match self {
            Mission::Apollo11 => "Eagle",
            Mission::Apollo12 => "Intrepid",
        }
    }

    /// Its phases, in mission order.
    pub fn phases(self) -> &'static [Phase; 9] {
        match self {
            Mission::Apollo11 => &PHASES,
            Mission::Apollo12 => &PHASES_12,
        }
    }

    /// Its powered descent.
    pub fn descent(self) -> &'static Descent {
        match self {
            Mission::Apollo11 => &APOLLO11,
            Mission::Apollo12 => &APOLLO12,
        }
    }

    /// Its word in a saved flight.
    pub fn word(self) -> &'static str {
        match self {
            Mission::Apollo11 => "apollo11",
            Mission::Apollo12 => "apollo12",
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
            Mission::Apollo12 => Mission::Apollo11,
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
}

impl Descent {
    /// The start of the scenario: ten minutes before PDI.
    pub fn start(&self) -> Duration {
        self.pdi.saturating_sub(Duration::from_secs(600))
    }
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
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_phases_in_mission_order() {
        for (i, phase) in PHASES.iter().enumerate() {
            assert_eq!(phase.number, format!("{:02}", i + 1));
            assert!(!phase.name.is_empty() && !phase.briefing.is_empty());
            assert!(phase.programs.starts_with("CM · ") || phase.programs.starts_with("LM · "));
        }
    }

    #[test]
    fn two_missions_cycle_and_save_by_word() {
        assert_eq!(Mission::default(), Mission::Apollo11);
        for m in Mission::ALL {
            assert_eq!(Mission::from_word(m.word()), Some(m));
            assert_eq!(m.next().next(), m);
            assert_eq!(m.phases().iter().position(Phase::flyable), Some(FIRST));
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
    fn only_the_powered_descent_can_be_flown() {
        let flyable: Vec<_> = PHASES.iter().filter(|p| p.flyable()).collect();
        assert_eq!(flyable.len(), 1);
        assert_eq!(flyable[0].name, "Powered descent");
        assert_eq!(PHASES.iter().position(Phase::flyable), Some(FIRST));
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
