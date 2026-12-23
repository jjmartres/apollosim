//! The propulsion panel (propellant quantities, thrust, RCS quantities, the DES QTY warning light)
//! and the event log's lines.
//!
//! The FUEL and OXIDIZER QUANTITY indicators show the descent tank set the PRPLNT QTY MON switch
//! selects, from 95% full; at OFF their readouts blank. The DES QTY warning light comes on when any
//! descent tank is down to 5.6% (about 116 s at hover thrust), without the master alarm [SRC-10
//! §2.3.3.2.1]. The THRUST indicator shows the commanded thrust on its CMD scale and the engine's
//! on its ENG scale [SRC-10]. The RCS QUANTITY indicator shows each system's fuel and oxidizer
//! together, in percent [SRC-10 §2.4.3.3].
//!
//! In the ascent (APS-102) the panel shows the ascent engine: its propellant on the FUEL and
//! OXIDIZER rows (a simplification: one percentage of the load for both, where the LM read the
//! ascent tanks on other gauges), and its thrust, all or nothing: the engine has no throttle.
//!
//! [`log_lines`] turns the simulation's [`Event`]s into [`Timeline`](super::Timeline) entries.

use apollosim_agc::dsky::Light;
use apollosim_sim::{
    capcom::Callout,
    cruise::world::TLI_CUTOFF,
    dps::Propellant,
    events::{Event, EventKind},
    saturn,
};
use std::time::Duration;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

use super::{Entry, Gauge, StatusLight, put};
use crate::{theme::Theme, tone::Tone};

/// The PRPLNT QTY MON switch [SRC-10 §2.3.3.2.1].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum QuantityMonitor {
    /// The readouts blank.
    Off,
    /// Fuel tank 1 and oxidizer tank 1.
    #[default]
    Des1,
    /// Fuel tank 2 and oxidizer tank 2.
    Des2,
}

impl QuantityMonitor {
    /// The switch position's name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "OFF",
            Self::Des1 => "DES 1",
            Self::Des2 => "DES 2",
        }
    }
}

/// What the panel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PropulsionReading {
    /// Fuel and oxidizer of the selected tank set, percent (at most 95); `None` at OFF.
    pub quantities: Option<[f64; 2]>,
    /// The PRPLNT QTY MON switch.
    pub monitor: QuantityMonitor,
    /// Commanded (CMD) and actual (ENG) thrust, percent of rated thrust.
    pub thrust: [f64; 2],
    /// RCS systems A and B, percent.
    pub rcs: [f64; 2],
    /// The DES QTY warning light.
    pub des_qty: bool,
    /// The ascent engine's reading (APS-102).
    pub ascent: bool,
}

impl PropulsionReading {
    /// The reading from the descent `propellant`, the switch at `monitor`, the `commanded` and
    /// `actual` thrust (fractions of rated thrust), the RCS quantities `rcs` (percent, as
    /// [`apollosim_sim::rcs::quantity`] gives them) and the low-level latch `des_qty`.
    pub fn new(
        propellant: &Propellant,
        monitor: QuantityMonitor,
        commanded: f64,
        actual: f64,
        rcs: [f64; 2],
        des_qty: bool,
    ) -> Self {
        let g = propellant.gauges();
        let quantities = match monitor {
            QuantityMonitor::Off => None,
            QuantityMonitor::Des1 => Some([g[0], g[2]]),
            QuantityMonitor::Des2 => Some([g[1], g[3]]),
        };
        Self {
            quantities,
            monitor,
            thrust: [commanded * 100.0, actual * 100.0],
            rcs,
            des_qty,
            ascent: false,
        }
    }

    /// The ascent engine's reading (APS-102): `propellant` percent of the load left, `on`
    /// whether it burns, the RCS quantities `rcs`.
    pub fn ascent(propellant: f64, on: bool, rcs: [f64; 2]) -> Self {
        let thrust = if on { 100.0 } else { 0.0 };
        Self {
            quantities: Some([propellant; 2]),
            monitor: QuantityMonitor::default(),
            thrust: [thrust; 2],
            rcs,
            des_qty: false,
            ascent: true,
        }
    }
}

/// The propulsion panel: a header with the switch position, six gauge rows and the DES QTY light.
/// It needs eight rows; it shows what fits.
pub struct PropulsionPanel<'a> {
    theme: &'a Theme,
    reading: PropulsionReading,
}

impl<'a> PropulsionPanel<'a> {
    /// The panel showing `reading`.
    pub fn new(theme: &'a Theme, reading: PropulsionReading) -> Self {
        Self { theme, reading }
    }
}

impl Widget for PropulsionPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        if clip.is_empty() {
            return;
        }
        let t = self.theme;
        let r = &self.reading;
        let row = |k: u16| (k < clip.height).then(|| Rect::new(clip.x, clip.y + k, clip.width, 1));
        if let Some(a) = row(0) {
            let header = if r.ascent {
                "APS QTY".to_owned()
            } else {
                format!("DPS QTY {}", r.monitor.name())
            };
            put(buf, a, a.x, a.y, &header, Style::new().fg(t.subtext0));
        }
        let propellant = if r.des_qty { t.yellow } else { t.green };
        let gauges: [(&str, Option<f64>, Color); 6] = [
            ("FUEL", r.quantities.map(|q| q[0]), propellant),
            ("OXID", r.quantities.map(|q| q[1]), propellant),
            ("THRUST CMD", Some(r.thrust[0]), t.sky),
            ("THRUST ENG", Some(r.thrust[1]), t.sky),
            ("RCS A", Some(r.rcs[0]), t.lavender),
            ("RCS B", Some(r.rcs[1]), t.lavender),
        ];
        for (k, (label, value, color)) in gauges.into_iter().enumerate() {
            let Some(a) = row(k as u16 + 1) else { break };
            match value {
                Some(v) => Gauge::new(t, label, v / 100.0).color(color).render(a, buf),
                None => {
                    put(buf, a, a.x, a.y, label, Style::new().fg(t.subtext1));
                    let x = a.x + a.width.saturating_sub(5);
                    put(buf, a, x, a.y, "  ---", Style::new().fg(t.overlay0));
                }
            }
        }
        if let Some(a) = row(7) {
            StatusLight::new(t, "DES QTY")
                .lit(r.des_qty)
                .warning(true)
                .render(a, buf);
        }
    }
}

/// One line of the event log, ready for a [`Timeline`](super::Timeline).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    /// Mission elapsed time, `hhh:mm:ss`.
    pub time: String,
    /// What happened.
    pub text: String,
    /// How it reads.
    pub tone: Tone,
}

impl LogLine {
    /// The line as a timeline entry.
    pub fn entry(&self) -> Entry<'_> {
        Entry {
            time: &self.time,
            text: &self.text,
            tone: self.tone,
        }
    }
}

/// The lines of `events`: alarms (the PROG light, DES QTY) in the alarm tone, the DSKY's other
/// warning lights as cautions, its status lights as information, lights going off as routine,
/// program changes and the engine as information, contact as good news; CAPCOM call-outs read
/// "CAPCOM: …", the Go calls as good news, the fuel calls as cautions.
pub fn log_lines<'a>(events: impl IntoIterator<Item = &'a Event>) -> Vec<LogLine> {
    log_lines_of(events, "Descent")
}

/// The lines of an ascent's `events` (APS-102): as [`log_lines`], the engine the ascent
/// engine.
pub fn ascent_log_lines<'a>(events: impl IntoIterator<Item = &'a Event>) -> Vec<LogLine> {
    log_lines_of(events, "Ascent")
}

/// The lines of a command module flight's `events` (APS-104, APS-105; APS-116): as
/// [`log_lines`], the engine the S-IVB up to a minute after the TLI cutoff, the SPS afterwards.
/// The first SPS burn, the evasive manoeuvre, comes more than an hour after TLI.
pub fn cruise_log_lines<'a>(events: impl IntoIterator<Item = &'a Event>) -> Vec<LogLine> {
    let sivb_until = TLI_CUTOFF + Duration::from_secs(60);
    lines_of(events, |e| {
        // The launch (APS-121) names the Saturn V's stage that burns.
        let t = e.met.elapsed().as_secs_f64();
        if t < saturn::OUTBOARD_CUTOFF {
            "S-IC"
        } else if t < saturn::S2_CUTOFF {
            "S-II"
        } else if e.met.elapsed() <= sivb_until {
            "S-IVB"
        } else {
            "SPS"
        }
    })
}

fn log_lines_of<'a>(events: impl IntoIterator<Item = &'a Event>, engine: &str) -> Vec<LogLine> {
    lines_of(events, |_| engine)
}

fn lines_of<'a, 'e>(
    events: impl IntoIterator<Item = &'a Event>,
    engine_of: impl Fn(&Event) -> &'e str,
) -> Vec<LogLine> {
    events
        .into_iter()
        .map(|e| {
            let engine = engine_of(e);
            let (text, tone) = match e.kind {
                EventKind::Program(p) => (format!("P{p:02}"), Tone::Info),
                EventKind::Light {
                    light: Light::Prog,
                    on: true,
                } => ("PROG alarm".to_owned(), Tone::Alarm),
                EventKind::Light { light, on } => {
                    let name = match light.label() {
                        "" => "Spare",
                        label => label,
                    };
                    let tone = match (on, light.is_warning()) {
                        (false, _) => Tone::Normal,
                        (true, true) => Tone::Warn,
                        (true, false) => Tone::Info,
                    };
                    let state = if on { "on" } else { "off" };
                    (format!("{name} light {state}"), tone)
                }
                EventKind::Engine(true) => (format!("{engine} engine on"), Tone::Info),
                EventKind::Engine(false) => (format!("{engine} engine off"), Tone::Info),
                EventKind::DescentQuantity => ("DES QTY low level".to_owned(), Tone::Alarm),
                EventKind::Contact => ("Lunar contact".to_owned(), Tone::Good),
                EventKind::Signal(true) => ("Acquisition of signal".to_owned(), Tone::Good),
                EventKind::Signal(false) => {
                    ("Loss of signal: behind the Moon".to_owned(), Tone::Info)
                }
                EventKind::Capcom(callout) => {
                    let tone = match callout {
                        Callout::GoOnThatAlarm
                        | Callout::SameType(_)
                        | Callout::GoForLanding
                        | Callout::CopyYouDown
                        | Callout::Tranquility
                        | Callout::IntrepidGoForLanding
                        | Callout::CopyContact
                        | Callout::StayForT1
                        | Callout::GoForFraMauro
                        | Callout::AntaresGoForLanding
                        | Callout::CopyInsertion
                        | Callout::WarmFeeling
                        | Callout::SolutionsLookGood
                        | Callout::StandingBy
                        | Callout::GoForTli
                        | Callout::TliCutoff
                        | Callout::CopiedResiduals
                        | Callout::ClearedForLanding
                        | Callout::Wings
                        | Callout::GoForSeparation
                        | Callout::GoForDoi
                        | Callout::EagleStayForT1
                        | Callout::StayForT2
                        | Callout::StayForT3
                        | Callout::StarAngleDifference
                        | Callout::TorqueThem
                        | Callout::SmallStep
                        | Callout::Splashdown => Tone::Good,
                        Callout::Fuel(_)
                        | Callout::LowLevel
                        | Callout::WorkaroundBeforeTig
                        | Callout::WorkaroundAfterIgnition => Tone::Warn,
                        Callout::ThrottleDown
                        | Callout::GoForDepress
                        | Callout::HatchOpen
                        | Callout::HatchClosed
                        | Callout::WeightAfterJettison
                        | Callout::FinalGoodNight
                        | Callout::WakeUp
                        | Callout::SomeVectors
                        | Callout::WaitOnThatP57
                        | Callout::AscentPad
                        | Callout::CsiPad
                        | Callout::SiriusAndRigel
                        | Callout::LoadsForYou
                        | Callout::DoiPad { .. }
                        | Callout::PdiPad
                        | Callout::ThroughWithTheComputer
                        | Callout::TakeCare
                        | Callout::StateVectorForYou
                        | Callout::TwelveMinutes
                        | Callout::ThreeMinutesToLos
                        | Callout::LookingGreat(_)
                        | Callout::LookingGood(_)
                        | Callout::CopyP64
                        | Callout::SiteUpdate
                        | Callout::GoAt(_)
                        | Callout::ThrottleDownAt
                        | Callout::AscentGo(_)
                        | Callout::ReadyForSep
                        | Callout::OverTheHill
                        | Callout::SeeYouLater
                        | Callout::ThroughAria
                        | Callout::Drogues
                        | Callout::HelloHornet { .. }
                        | Callout::StableTwo
                        | Callout::AscentLookingGood
                        | Callout::MightyFine
                        | Callout::TrimResiduals
                        | Callout::OneMinuteToTig
                        | Callout::AftOmni
                        | Callout::MileAndAHalf(_)
                        | Callout::P52Attitude
                        | Callout::UplinkAfterP52
                        | Callout::PointSevenMile(_)
                        | Callout::MinuteToIgnition
                        | Callout::ConfirmIgnition
                        | Callout::TliOneMinute
                        | Callout::TliThrustGood
                        | Callout::TliThreeAndAHalf
                        | Callout::TliGoAtFive
                        | Callout::ManeuverPad { .. }
                        | Callout::LunarPad { .. }
                        | Callout::AroundTheCorner
                        | Callout::DoYouRead
                        | Callout::BurnStatusCopied
                        | Callout::LosBeforeLoi2 => Tone::Info,
                        Callout::Launch(call) if call.good() => Tone::Good,
                        Callout::Launch(_) => Tone::Info,
                    };
                    (format!("{}: {}", callout.speaker(), callout.text()), tone)
                }
            };
            LogLine {
                time: e.met.to_string(),
                text,
                tone,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use apollosim_sim::{
        events::{EventLog, Observation},
        time::SimClock,
    };

    use super::*;
    use crate::widgets::{
        Timeline,
        test_support::{snapshot_flavors, stays_inside},
    };

    const AREA: Rect = Rect::new(0, 0, 32, 8);

    fn propellant() -> Propellant {
        Propellant {
            fuel: 0.0,
            oxidizer: 0.0,
            tanks: [40.0, 39.0, 41.0, 40.0],
        }
    }

    fn text(reading: PropulsionReading) -> String {
        let t = Theme::default();
        let mut buf = Buffer::empty(AREA);
        PropulsionPanel::new(&t, reading).render(AREA, &mut buf);
        (0..AREA.height)
            .map(|y| {
                (0..AREA.width)
                    .map(|x| buf[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn the_propulsion_switch_selects_the_tank_set() {
        let p = propellant();
        let one =
            PropulsionReading::new(&p, QuantityMonitor::Des1, 0.6, 0.58, [50.0, 100.0], false);
        assert_eq!(one.quantities, Some([40.0, 41.0]));
        let two =
            PropulsionReading::new(&p, QuantityMonitor::Des2, 0.6, 0.58, [50.0, 100.0], false);
        assert_eq!(two.quantities, Some([39.0, 40.0]));
        let off = PropulsionReading::new(&p, QuantityMonitor::Off, 0.6, 0.58, [50.0, 100.0], false);
        assert_eq!(off.quantities, None);
        let full = Propellant {
            tanks: [100.0; 4],
            ..p
        };
        let r = PropulsionReading::new(&full, QuantityMonitor::Des1, 0.0, 0.0, [0.0; 2], false);
        assert_eq!(r.quantities, Some([95.0, 95.0]));
    }

    #[test]
    fn the_propulsion_panel_shows_every_gauge() {
        let p = propellant();
        let r = PropulsionReading::new(&p, QuantityMonitor::Des1, 0.6, 0.58, [50.0, 100.0], false);
        assert!((r.thrust[0] - 60.0).abs() < 1e-9 && (r.thrust[1] - 58.0).abs() < 1e-9);
        let s = text(r);
        for needle in [
            "DPS QTY DES 1",
            "FUEL",
            "40%",
            "41%",
            "60%",
            "58%",
            "50%",
            "100%",
        ] {
            assert!(s.contains(needle), "{needle}\n{s}");
        }
        assert!(s.contains("DES QTY"));
        let off = text(PropulsionReading::new(
            &p,
            QuantityMonitor::Off,
            0.6,
            0.58,
            [50.0, 100.0],
            false,
        ));
        assert!(off.contains("DPS QTY OFF") && off.matches("---").count() == 2);
        assert!(!off.contains("40%"));
    }

    #[test]
    fn the_ascent_shows_the_ascent_engine_all_or_nothing() {
        let on = PropulsionReading::ascent(62.0, true, [80.0, 81.0]);
        assert_eq!(on.thrust, [100.0; 2]);
        assert_eq!(on.quantities, Some([62.0; 2]));
        assert!(!on.des_qty);
        assert_eq!(
            PropulsionReading::ascent(62.0, false, [80.0; 2]).thrust,
            [0.0; 2]
        );
        let s = text(on);
        assert!(
            s.contains("APS QTY") && s.contains("62%") && s.contains("100%"),
            "{s}"
        );
        let lines = ascent_log_lines(descent_log().events());
        assert!(lines.iter().any(|l| l.text == "Ascent engine on"));
    }

    #[test]
    fn the_propulsion_panel_lights_des_qty() {
        let t = Theme::default();
        let style_of = |des_qty| {
            let mut buf = Buffer::empty(AREA);
            let r = PropulsionReading {
                des_qty,
                ..PropulsionReading::default()
            };
            PropulsionPanel::new(&t, r).render(AREA, &mut buf);
            buf[(4, 7)].bg
        };
        assert_eq!(style_of(true), t.yellow);
        assert_ne!(style_of(false), t.yellow);
    }

    #[test]
    fn the_propulsion_panel_is_deterministic_and_stays_inside() {
        let r = PropulsionReading::new(
            &propellant(),
            QuantityMonitor::Des2,
            0.3,
            0.3,
            [80.0, 70.0],
            true,
        );
        assert_eq!(text(r), text(r));
        stays_inside(|t, area, buf| PropulsionPanel::new(t, r).render(area, buf));
    }

    #[test]
    fn the_propulsion_panel_snapshots() {
        snapshot_flavors("propulsion", 32, 8, |t, area, buf| {
            let r = PropulsionReading::new(
                &propellant(),
                QuantityMonitor::Des1,
                0.6,
                0.58,
                [72.0, 68.0],
                true,
            );
            PropulsionPanel::new(t, r).render(area, buf);
        });
    }

    /// A log of a short descent: P63, engine on, a 1202 alarm and its reset, DES QTY, contact.
    fn descent_log() -> EventLog {
        let mut log = EventLog::new();
        let mut c = SimClock::default();
        let mut obs = Observation::default();
        let mut tick = |log: &mut EventLog, obs: &Observation, seconds: u64| {
            for _ in 0..seconds * 50 {
                c.step();
            }
            log.observe(c, obs);
        };
        obs.program = Some(63);
        tick(&mut log, &obs, 1);
        obs.engine_on = true;
        tick(&mut log, &obs, 2);
        obs.lights[9] = true;
        tick(&mut log, &obs, 3);
        obs.lights[9] = false;
        obs.lights[12] = true;
        tick(&mut log, &obs, 2);
        let met = log.events().last().unwrap().met;
        log.record(met, EventKind::Capcom(Callout::GoOnThatAlarm));
        obs.des_qty = true;
        tick(&mut log, &obs, 4);
        obs.contact = true;
        tick(&mut log, &obs, 5);
        log
    }

    #[test]
    fn log_lines_read_like_a_mission_log() {
        let lines = log_lines(descent_log().events());
        let got: Vec<(&str, &str, Tone)> = lines
            .iter()
            .map(|l| (l.time.as_str(), l.text.as_str(), l.tone))
            .collect();
        assert_eq!(
            got,
            [
                ("000:00:01", "P63", Tone::Info),
                ("000:00:03", "Descent engine on", Tone::Info),
                ("000:00:06", "PROG alarm", Tone::Alarm),
                ("000:00:08", "PROG light off", Tone::Normal),
                ("000:00:08", "ALT light on", Tone::Warn),
                ("000:00:08", "CAPCOM: We're Go on that alarm.", Tone::Good),
                ("000:00:12", "DES QTY low level", Tone::Alarm),
                ("000:00:17", "Lunar contact", Tone::Good),
            ]
        );
        let status = log_lines(&[Event {
            met: SimClock::default(),
            kind: EventKind::Light {
                light: Light::KeyRel,
                on: true,
            },
        }]);
        assert_eq!(
            (status[0].text.as_str(), status[0].tone),
            ("KEY REL light on", Tone::Info)
        );
        let spare = log_lines(&[Event {
            met: SimClock::default(),
            kind: EventKind::Light {
                light: Light::Spare1,
                on: false,
            },
        }]);
        assert_eq!(spare[0].text, "Spare light off");
    }

    #[test]
    fn the_cruise_log_names_the_s_ivb_then_the_sps() {
        let at = |secs: u64, on: bool| Event {
            met: SimClock::at(Duration::from_secs(secs)),
            kind: EventKind::Engine(on),
        };
        let tli = TLI_CUTOFF.as_secs();
        let events = [
            at(tli - 347, true),
            at(tli, false),
            at(tli + 6000, true),
            at(tli + 6003, false),
        ];
        let texts: Vec<String> = cruise_log_lines(&events)
            .into_iter()
            .map(|l| l.text)
            .collect();
        assert_eq!(
            texts,
            [
                "S-IVB engine on",
                "S-IVB engine off",
                "SPS engine on",
                "SPS engine off"
            ]
        );
        assert!(
            !texts
                .iter()
                .any(|t| t.contains("Descent") || t.contains("Ascent"))
        );
    }

    #[test]
    fn log_lines_show_capcom_call_outs() {
        let line = |callout| {
            let l = log_lines(&[Event {
                met: SimClock::default(),
                kind: EventKind::Capcom(callout),
            }]);
            (l[0].text.clone(), l[0].tone)
        };
        assert_eq!(
            line(Callout::GoOnThatAlarm),
            ("CAPCOM: We're Go on that alarm.".to_owned(), Tone::Good)
        );
        assert_eq!(
            line(Callout::Fuel(60)),
            ("CAPCOM: 60 seconds.".to_owned(), Tone::Warn)
        );
        assert_eq!(line(Callout::ThrottleDown).1, Tone::Info);
        for c in [
            Callout::SameType(0o1201),
            Callout::GoForLanding,
            Callout::CopyYouDown,
            Callout::Tranquility,
            Callout::IntrepidGoForLanding,
            Callout::CopyContact,
            Callout::StayForT1,
        ] {
            assert_eq!(line(c).1, Tone::Good);
        }
        for c in [
            Callout::LookingGreat(8),
            Callout::LookingGood(2),
            Callout::CopyP64,
            Callout::SiteUpdate,
        ] {
            assert_eq!(line(c).1, Tone::Info);
        }
        assert_eq!(line(Callout::LowLevel).1, Tone::Warn);
        assert_eq!(line(Callout::WorkaroundBeforeTig).1, Tone::Warn);
        assert_eq!(line(Callout::WorkaroundAfterIgnition).1, Tone::Warn);
        assert_eq!(line(Callout::GoForFraMauro).1, Tone::Good);
        assert_eq!(line(Callout::AntaresGoForLanding).1, Tone::Good);
        assert_eq!(line(Callout::GoAt(3)).1, Tone::Info);
        assert_eq!(line(Callout::ThrottleDownAt).1, Tone::Info);
    }

    #[test]
    fn log_lines_snapshots_through_the_timeline() {
        let lines = log_lines(descent_log().events());
        let entries: Vec<Entry<'_>> = lines.iter().map(LogLine::entry).collect();
        snapshot_flavors("event_log", 46, 15, |t, area, buf| {
            Timeline::new(t, &entries).render(area, buf);
        });
    }
}
