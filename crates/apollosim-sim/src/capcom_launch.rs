//! Phase 01's calls (APS-121, research R7): the boost and the Earth orbit, in the words of the
//! Apollo Flight Journal's day 1 [SRC-50]: Bruce McCandless at CAPCOM, the crew, and the
//! stations' acquisitions and losses of signal. The figures the crew and the ground read out
//! (the orbit at shutdown, the insertion velocity, the radar's orbit, the alignment's torquing
//! angles, the predicted cutoff) are the flight's.

/// A tracking station of the Manned Space Flight Network on day 1 [SRC-50].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Station {
    /// Vanguard, the tracking ship.
    Vanguard,
    /// Canary Islands.
    Canary,
    /// Tananarive, Madagascar.
    Tananarive,
    /// Carnarvon, Australia.
    Carnarvon,
    /// Honeysuckle Creek, Australia.
    Honeysuckle,
    /// Guaymas, Mexico.
    Guaymas,
    /// Goldstone, California.
    Goldstone,
}

impl Station {
    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Station::Vanguard => "Vanguard",
            Station::Canary => "Canary",
            Station::Tananarive => "Tananarive",
            Station::Carnarvon => "Carnarvon",
            Station::Honeysuckle => "Honeysuckle",
            Station::Guaymas => "Guaymas",
            Station::Goldstone => "Goldstone",
        }
    }
}

/// One of phase 01's calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchCall {
    /// Armstrong: the clock started at lift-off, 000:00:04.
    Clock,
    /// Armstrong: the roll programme, 000:00:13.
    RollProgram,
    /// McCandless: "Roger. Roll.", 000:00:15.
    Roll,
    /// Armstrong: the roll complete, 000:00:34.
    RollComplete,
    /// Armstrong: abort mode One Bravo, 000:00:44.
    OneBravo,
    /// McCandless: good at one minute, 000:01:02.
    GoodAtOneMinute,
    /// McCandless: abort mode One-Charlie, 000:01:58.
    ModeOneCharlie,
    /// McCandless: Go for staging, at 000:02:03 for the S-IC, 000:08:52 for the S-II.
    GoForStaging {
        /// The S-II's staging, else the S-IC's.
        second: bool,
    },
    /// Armstrong: an inboard engine's cutoff, the S-IC's (000:02:17) or the S-II's (000:07:42).
    InboardCutoff,
    /// Armstrong: staging and the next stage's ignition, 000:02:44 and 000:09:15.
    StagingAndIgnition,
    /// McCandless: the S-II's thrust Go, 000:02:55.
    ThrustGoAllEngines,
    /// Armstrong: the S-II's aft interstage gone, 000:03:13.
    SkirtSep,
    /// Armstrong: the launch escape tower gone, 000:03:17.
    TowersGone,
    /// McCandless: the iterative guidance converged, 000:03:44.
    GuidanceConverged,
    /// McCandless: Go at so many minutes (4, 5, 6, 7, 8, 10, 11).
    GoAt(u8),
    /// McCandless: the S-IVB can reach orbit alone, 000:05:27.
    SivbToCoi,
    /// Armstrong: the S-II's mixture ratio shift, 000:08:22.
    MixtureRatioShift,
    /// McCandless: abort mode IV, 000:09:01.
    ModeFour,
    /// McCandless: the S-IVB's ignition confirmed, 000:09:19.
    IgnitionConfirmed,
    /// McCandless: the predicted cutoff, 000:10:24 (adapted: the flight's, s of GET).
    PredictedCutoff(u16),
    /// Armstrong: the S-IVB's shutdown, 000:11:42.
    Shutdown,
    /// Collins: the orbit at shutdown on the DSKY, 000:11:45 (adapted: the flight's perigee
    /// and apogee, tenths of a nautical mile).
    Seco {
        /// Perigee, tenths of n.mi.
        perigee: i32,
        /// Apogee, tenths of n.mi.
        apogee: i32,
    },
    /// McCandless copying it, 000:11:51 (adapted as [`LaunchCall::Seco`]).
    CopySeco {
        /// Perigee, tenths of n.mi.
        perigee: i32,
        /// Apogee, tenths of n.mi.
        apogee: i32,
    },
    /// McCandless: Go for orbit, 000:12:06.
    GoForOrbit,
    /// McCandless: the booster safe, 000:12:24.
    BoosterSafe,
    /// Public Affairs: the velocity at insertion, 000:12:29 (adapted: the flight's, ft/s).
    InsertionVelocity(u16),
    /// McCandless: the S-IVB configured for orbital coast, 000:13:27.
    OrbitalCoast,
    /// McCandless: the next loss and acquisition, minutes and seconds of GET (`[los, aos]`,
    /// each `mmss`), from `from` to `to`.
    NextPass {
        /// The station about to be lost.
        from: Station,
        /// Its LOS, `mmss` of GET (0 when not given).
        los: u16,
        /// The next station.
        to: Station,
        /// Its AOS, `hmmss` of GET.
        aos: u32,
    },
    /// McCandless calling through a station.
    Through(Station),
    /// McCandless: the ΔAZ correction, plus 0.22°, and the P52 recommended, 000:18:42.
    DeltaAzimuth,
    /// McCandless: the Canary radar's orbit, 000:39:09 (adapted: the flight's, tenths of
    /// n.mi.).
    RadarOrbit {
        /// Apogee, tenths of n.mi.
        apogee: i32,
        /// Perigee, tenths of n.mi.
        perigee: i32,
    },
    /// McCandless: both vehicles looking good, 000:53:11.
    BothLookingGood,
    /// Aldrin: the P52's results read down, 000:53:35 (adapted: the flight's torquing angles,
    /// thousandths of a degree).
    AlignmentResults {
        /// N93, thousandths of a degree.
        torquing: [i32; 3],
    },
    /// McCandless: the angles look good, 000:54:09.
    AnglesLookGood,
    /// McCandless: P00 and Accept for a state vector, 001:43:57.
    StateVectorUpdate,
    /// The station network: a station's signal acquired or lost.
    Signal {
        /// The station.
        station: Station,
        /// Acquired, else lost.
        acquired: bool,
    },
}

impl LaunchCall {
    /// Who says it.
    pub fn speaker(&self) -> &'static str {
        match self {
            Self::Clock
            | Self::RollProgram
            | Self::RollComplete
            | Self::OneBravo
            | Self::InboardCutoff
            | Self::StagingAndIgnition
            | Self::SkirtSep
            | Self::TowersGone
            | Self::MixtureRatioShift
            | Self::Shutdown
            | Self::Seco { .. }
            | Self::AlignmentResults { .. } => "Columbia",
            Self::InsertionVelocity(_) => "Public Affairs",
            Self::Signal { .. } => "MSFN",
            _ => "CAPCOM",
        }
    }

    /// Whether it is good news (logged as such).
    pub fn good(&self) -> bool {
        matches!(
            self,
            Self::GoForStaging { .. }
                | Self::ThrustGoAllEngines
                | Self::GuidanceConverged
                | Self::IgnitionConfirmed
                | Self::GoForOrbit
                | Self::AnglesLookGood
                | Self::Signal { acquired: true, .. }
        )
    }

    /// The words.
    pub fn text(&self) -> String {
        let nmi = |tenths: i32| format!("{:.1}", f64::from(tenths) / 10.0);
        let mmss = |t: u32| format!("{}:{:02}", t / 100, t % 100);
        let hmmss = |t: u32| {
            if t >= 10_000 {
                format!("{}:{:02}:{:02}", t / 10_000, t / 100 % 100, t % 100)
            } else {
                mmss(t)
            }
        };
        match *self {
            Self::Clock => "Roger. Clock.".to_owned(),
            Self::RollProgram => "Roger. We got a roll program.".to_owned(),
            Self::Roll => "Roger. Roll.".to_owned(),
            Self::RollComplete => "Roll's complete and the pitch is programming.".to_owned(),
            Self::OneBravo => "One Bravo.".to_owned(),
            Self::GoodAtOneMinute => "Apollo 11, Houston. You're good at 1 minute.".to_owned(),
            Self::ModeOneCharlie => "Mode One-Charlie.".to_owned(),
            Self::GoForStaging { second: false } => {
                "Apollo 11, this is Houston. You are Go for staging.".to_owned()
            }
            Self::GoForStaging { second: true } => {
                "11, this is Houston. You are Go for staging. Over.".to_owned()
            }
            Self::InboardCutoff => "Inboard cut-off.".to_owned(),
            Self::StagingAndIgnition => "Staging, and ignition.".to_owned(),
            Self::ThrustGoAllEngines => {
                "11, Houston. Thrust is Go, all engines. You're looking good.".to_owned()
            }
            Self::SkirtSep => "We got skirt sep.".to_owned(),
            Self::TowersGone => "Tower's gone.".to_owned(),
            Self::GuidanceConverged => {
                "11, Houston. Your guidance has converged; you're looking good.".to_owned()
            }
            Self::GoAt(minutes) => format!("11, Houston. You are Go at {minutes} minutes."),
            Self::SivbToCoi => "Mark. S-IVB to COI capability.".to_owned(),
            Self::MixtureRatioShift => "Ah, just got the mixture ratio shift.".to_owned(),
            Self::ModeFour => "Mark. Mode IV capability.".to_owned(),
            Self::IgnitionConfirmed => "Ignition confirmed. Thrust is Go, 11.".to_owned(),
            Self::PredictedCutoff(t) => format!(
                "Apollo 11, this is Houston. Predicted cut-off at {} plus {:02}. Over.",
                t / 60,
                t % 60
            ),
            Self::Shutdown => "Shutdown.".to_owned(),
            Self::Seco { perigee, apogee } => {
                format!("SECO. We are showing {} by {}.", nmi(perigee), nmi(apogee))
            }
            Self::CopySeco { perigee, apogee } => format!(
                "Roger. Shutdown. We copy {} by {}.",
                nmi(perigee),
                nmi(apogee)
            ),
            Self::GoForOrbit => {
                "Apollo 11, this is Houston. You are confirmed Go for orbit.".to_owned()
            }
            Self::BoosterSafe => "Apollo 11, this is Houston. The booster is safe.".to_owned(),
            Self::InsertionVelocity(v) => format!(
                "We show velocity at insertion, {},{:03} feet per second.",
                v / 1000,
                v % 1000
            ),
            Self::OrbitalCoast => "Apollo 11, this is Houston. The booster has been configured \
                                   for orbital coast. Both spacecraft are looking good. Over."
                .to_owned(),
            Self::NextPass { from, los, to, aos } => {
                let lost = if los == 0 {
                    format!("One minute to LOS {}.", from.name())
                } else {
                    format!("{} LOS at {}.", from.name(), mmss(u32::from(los)))
                };
                format!(
                    "Apollo 11, this is Houston. {lost} AOS {} at {}. Over.",
                    to.name(),
                    hmmss(aos)
                )
            }
            Self::Through(station) => {
                format!(
                    "Apollo 11, this is Houston through {}. Over.",
                    station.name()
                )
            }
            Self::DeltaAzimuth => "Okay. Delta azimuth correction is plus 0.22, that is plus \
                                   .22, and we do recommend the P52 alignment. Over."
                .to_owned(),
            Self::RadarOrbit { apogee, perigee } => format!(
                "Roger, 11, this is Houston. For your information, Canary radar shows you in a \
                 {} by {} orbit. Over.",
                nmi(apogee),
                nmi(perigee)
            ),
            Self::BothLookingGood => "Roger, 11. We're reading you the same. Both the booster \
                                      and the spacecraft are looking good to us. Over."
                .to_owned(),
            Self::AlignmentResults { torquing } => {
                let angle = |v: i32| format!("{}{:05}", if v < 0 { '-' } else { '+' }, v.abs());
                format!(
                    "Okay. Noun 71, we used 30 and 37. Noun 93, {}, {}, {}. Over.",
                    angle(torquing[0]),
                    angle(torquing[1]),
                    angle(torquing[2])
                )
            }
            Self::AnglesLookGood => "Roger. We copy. And the angles look good.".to_owned(),
            Self::StateVectorUpdate => "Apollo 11, this is Houston. If you can give us P00 and \
                                        Accept, we have a state vector update for you."
                .to_owned(),
            Self::Signal { station, acquired } => format!(
                "{} of signal: {}",
                if acquired { "Acquisition" } else { "Loss" },
                station.name()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flight_s_figures_read_as_the_crew_and_the_ground_said_them() {
        let seco = LaunchCall::Seco {
            perigee: 1014,
            apogee: 1036,
        };
        assert_eq!(seco.text(), "SECO. We are showing 101.4 by 103.6.");
        assert_eq!(seco.speaker(), "Columbia");
        assert_eq!(
            LaunchCall::InsertionVelocity(25_568).text(),
            "We show velocity at insertion, 25,568 feet per second."
        );
        assert_eq!(
            LaunchCall::PredictedCutoff(702).text(),
            "Apollo 11, this is Houston. Predicted cut-off at 11 plus 42. Over."
        );
        assert_eq!(
            LaunchCall::AlignmentResults {
                torquing: [16, 33, -152]
            }
            .text(),
            "Okay. Noun 71, we used 30 and 37. Noun 93, +00016, +00033, -00152. Over."
        );
        assert_eq!(
            LaunchCall::NextPass {
                from: Station::Vanguard,
                los: 1535,
                to: Station::Canary,
                aos: 1630
            }
            .text(),
            "Apollo 11, this is Houston. Vanguard LOS at 15:35. AOS Canary at 16:30. Over."
        );
        assert_eq!(
            LaunchCall::NextPass {
                from: Station::Honeysuckle,
                los: 0,
                to: Station::Goldstone,
                aos: 12_902
            }
            .text(),
            "Apollo 11, this is Houston. One minute to LOS Honeysuckle. AOS Goldstone at \
             1:29:02. Over."
        );
        assert!(LaunchCall::GoForOrbit.good() && !LaunchCall::Clock.good());
    }
}
