//! The Apollo 11 mission phases offered on the mission select screen: one catalogue, the single
//! source of phase data for the front-end and, later, for the scenarios.
//!
//! Only the powered descent can be flown so far; the others are listed as coming soon, without
//! invented difficulty or duration.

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
