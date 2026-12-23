//! [`DebriefView`]: the debrief of a flight (APS-73): three charts of the flight against its
//! mission's profile (altitude, altitude rate, descent propellant) and a summary with the score.
//! An ascent (APS-102) is charted against its own profile, with the ascent propellant, and its
//! summary gives the insertion and the orbit. A rendezvous (APS-103) charts the range, the range
//! rate and the RCS propellant against Apollo 11's call-outs, and its summary lists the burns
//! flown beside Apollo 11's. The translunar cruise (APS-104) has its own view,
//! [`CruiseDebriefView`]: the distances from the Earth and the Moon, the burns against their
//! PADs and Apollo 11's, the pericynthion against Apollo 11's. The entry (APS-105) shares it:
//! the altitude and the speed, the splashdown's time and place, its miss from the target and from
//! Apollo 11's, the peak load beside Apollo 11's 6.56 g and the drogues' time.

use apollosim_sim::{
    cruise::{
        CruiseBurn, CruiseSample,
        flight::{APOLLO_11_PERICYNTHION, Alignment, GOOD_ALIGNMENT, Outcome as CruiseOutcome},
        ground::{PLANS, Pad},
        launch::Insertion,
        reentry::{APOLLO_11_PEAK_G, DROGUES, LANDING, Reentry},
        world::APOLLO_11_N93,
    },
    debrief::{Debrief, burn_within},
    earth::NM,
    mission::Mission,
    rendezvous::{BRAKING, BurnRecord},
    scenario::Sample,
    surface::{APOLLO_11, Alignment as SurfaceAlignment},
    time::SimClock,
    touchdown::Outcome,
    undocking::DoiBurn,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols::Marker,
    text::Line,
    widgets::{Axis, Chart, Dataset, GraphType, Widget},
};

use super::{Panel, put};
use crate::theme::Theme;

/// Width of the summary column.
const SUMMARY: u16 = 30;

/// The debrief screen's body.
#[derive(Clone, Copy, Debug)]
pub struct DebriefView<'a> {
    theme: &'a Theme,
    trace: &'a [Sample],
    debrief: Debrief,
    fuel: &'a [(f64, f64)],
    replay: bool,
    mission: Mission,
    ascent: bool,
    burns: Option<&'a [BurnRecord]>,
    /// Undocking and DOI (APS-123): the burn flown and the end state's misses (m, m/s).
    doi: Option<DoiFlown>,
    /// The lunar surface (APS-124): the alignments flown and the final misalignment, degrees.
    surface: Option<(&'a [SurfaceAlignment], Option<f64>)>,
}

/// DOI as flown (APS-123): the burn, and the end state's misses from phase 05's start (m, m/s).
type DoiFlown = (Option<DoiBurn>, Option<(f64, f64)>);

/// A chart's reference points: (GET s, value).
type Points<'a> = &'a [(f64, f64)];

impl<'a> DebriefView<'a> {
    /// The debrief of a flight whose `trace` and `debrief` are given, against its mission's
    /// altitude and rate points and its propellant points `fuel`
    /// ([`apollosim_sim::debrief::fuel_profile`]).
    pub fn new(
        theme: &'a Theme,
        trace: &'a [Sample],
        debrief: Debrief,
        fuel: &'a [(f64, f64)],
    ) -> Self {
        Self {
            theme,
            trace,
            debrief,
            fuel,
            replay: false,
            mission: Mission::Apollo11,
            ascent: false,
            burns: None,
            doi: None,
            surface: None,
        }
    }

    /// Says that the flight debriefed is the lunar surface (APS-124), which flew `alignments`
    /// and ended `misalignment` degrees off the lift-off orientation.
    pub fn surface(self, alignments: &'a [SurfaceAlignment], misalignment: Option<f64>) -> Self {
        Self {
            surface: Some((alignments, misalignment)),
            ..self
        }
    }

    /// Says that the flight debriefed is undocking and DOI (APS-123), which flew `burn` and ended
    /// `miss` (m, m/s) from phase 05's start.
    pub fn undocking(self, burn: Option<DoiBurn>, miss: Option<(f64, f64)>) -> Self {
        Self {
            doi: Some((burn, miss)),
            ..self
        }
    }

    /// The mission flown, whose profile the flight is charted against (Apollo 11 by default).
    pub fn mission(self, mission: Mission) -> Self {
        Self { mission, ..self }
    }

    /// Says that the flight debriefed is an ascent (APS-102).
    pub fn ascent(self, ascent: bool) -> Self {
        Self { ascent, ..self }
    }

    /// Says that the flight debriefed is a rendezvous, which flew `burns` (APS-103).
    pub fn rendezvous(self, burns: &'a [BurnRecord]) -> Self {
        Self {
            burns: Some(burns),
            ..self
        }
    }

    /// Says that the flight debriefed is a replay.
    pub fn replay(self, replay: bool) -> Self {
        Self { replay, ..self }
    }
}

/// The name of an outcome.
pub fn outcome_name(outcome: Option<Outcome>) -> &'static str {
    match outcome {
        None => "In flight",
        Some(Outcome::Nominal) => "Nominal landing",
        Some(Outcome::HardLanding) => "Hard landing",
        Some(Outcome::TipOver) => "Tipped over",
        Some(Outcome::Crash) => "Crash",
        Some(Outcome::Abort) => "Abort",
        Some(Outcome::FuelExhausted) => "Fuel exhausted",
        Some(Outcome::Orbit) => "In lunar orbit",
        Some(Outcome::NoOrbit) => "Short of orbit",
        Some(Outcome::StationKeeping) => "Station-keeping",
        Some(Outcome::MissedRendezvous) => "Missed rendezvous",
        Some(Outcome::DescentOrbit) => "Descent orbit",
        Some(Outcome::NoDoi) => "No DOI",
        Some(Outcome::ReadyForLiftOff) => "Ready for lift-off",
        Some(Outcome::NotAligned) => "Not aligned",
    }
}

/// An angle in degrees as `+.08` or `-1.17`: signed, two decimals, no leading zero.
fn short(v: f64) -> String {
    let s = format!("{:+.2}", v);
    s.replacen("+0.", "+.", 1).replacen("-0.", "-.", 1)
}

/// `hhh:mm` of a GET in seconds.
fn clock(get: f64) -> String {
    let s = SimClock::at(std::time::Duration::from_secs_f64(get.max(0.0))).to_string();
    s[..s.len() - 3].to_owned()
}

impl Widget for DebriefView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let t = self.theme;
        let [charts, summary] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Length(SUMMARY)]).areas(area);
        let rows = Layout::vertical([Constraint::Fill(1); 3]).split(charts);
        let rendezvous = self.mission.rendezvous().filter(|_| self.burns.is_some());
        let profile = match (rendezvous, self.mission.ascent().filter(|_| self.ascent)) {
            (Some(r), _) => r.profile,
            (None, Some(a)) => a.profile,
            (None, None) => self.mission.descent().profile,
        };
        let titles = if rendezvous.is_some() {
            ["RANGE · ft", "RANGE RATE · ft/s", "RCS PROPELLANT · %"]
        } else if self.ascent {
            [
                "ALTITUDE · ft",
                "ALTITUDE RATE · ft/s",
                "ASCENT PROPELLANT · %",
            ]
        } else {
            [
                "ALTITUDE · ft",
                "ALTITUDE RATE · ft/s",
                "DESCENT PROPELLANT · %",
            ]
        };
        // No Apollo 11 points for the DOI coast: the flight alone.
        let (reference_altitude, reference_rate): (Points, Points) =
            if self.doi.is_some() || self.surface.is_some() {
                (&[], &[])
            } else {
                (profile.altitude, profile.rate)
            };
        let first = self
            .trace
            .first()
            .map_or(reference_altitude.first().map_or(0.0, |p| p.0), |s| s.get);
        let last = self
            .trace
            .last()
            .map_or(first, |s| s.get)
            .max(reference_altitude.last().map_or(first, |p| p.0));
        let x = [first, last];
        let series = |f: fn(&Sample) -> f64| -> Vec<(f64, f64)> {
            self.trace.iter().map(|s| (s.get, f(s))).collect()
        };
        let altitude = series(|s| s.altitude);
        let rate = series(|s| s.rate);
        let fuel = series(|s| s.fuel);
        let range = |own: &[(f64, f64)], theirs: &[(f64, f64)], floor: [f64; 2]| {
            own.iter()
                .chain(theirs)
                .fold(floor, |[lo, hi], &(_, v)| [lo.min(v), hi.max(v)])
        };
        let charts = [
            (
                titles[0],
                &altitude,
                reference_altitude,
                range(&altitude, reference_altitude, [0.0, 1_000.0]),
                t.sapphire,
            ),
            (
                titles[1],
                &rate,
                reference_rate,
                range(&rate, reference_rate, [-10.0, 10.0]),
                t.lavender,
            ),
            (titles[2], &fuel, self.fuel, [0.0, 100.0], t.peach),
        ];
        for ((title, own, theirs, y, accent), &row) in charts.into_iter().zip(rows.iter()) {
            chart(
                t,
                buf,
                row,
                title,
                accent,
                own,
                theirs,
                x,
                y,
                self.mission.name(),
            );
        }
        self.summary(buf, summary);
    }
}

/// One chart: the flight `own` as a line, the `mission`'s `theirs` as dots, over `x` and `y`.
#[allow(clippy::too_many_arguments)]
fn chart(
    t: &Theme,
    buf: &mut Buffer,
    area: Rect,
    title: &str,
    accent: Color,
    own: &[(f64, f64)],
    theirs: &[(f64, f64)],
    x: [f64; 2],
    y: [f64; 2],
    mission: &str,
) {
    let panel = Panel::new(t, title).accent(accent);
    let inner = panel.block().inner(area);
    panel.render(area, buf);
    let label = Style::new().fg(t.subtext0);
    let datasets = vec![
        Dataset::default()
            .name("flight")
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::new().fg(accent))
            .data(own),
        Dataset::default()
            .name(mission)
            .marker(Marker::Dot)
            .graph_type(GraphType::Scatter)
            .style(Style::new().fg(t.yellow))
            .data(theirs),
    ];
    let mid = (x[0] + x[1]) / 2.0;
    Chart::new(datasets)
        .style(Style::new().bg(t.base))
        .hidden_legend_constraints((Constraint::Length(0), Constraint::Length(0)))
        .x_axis(
            Axis::default()
                .bounds(x)
                .style(label)
                .labels([clock(x[0]), clock(mid), clock(x[1])].map(Line::from)),
        )
        .y_axis(
            Axis::default()
                .bounds(y)
                .style(label)
                .labels([format!("{:.0}", y[0]), format!("{:.0}", y[1])].map(Line::from)),
        )
        .render(inner, buf);
}

impl DebriefView<'_> {
    /// The summary: outcome, score, distance, propellant, touchdown speed, legend.
    fn summary(&self, buf: &mut Buffer, area: Rect) {
        let t = self.theme;
        let title = if self.replay {
            "DEBRIEF · REPLAY"
        } else {
            "DEBRIEF"
        };
        let panel = Panel::new(t, title).accent(t.mauve).focused(true);
        let inner = panel.block().inner(area);
        panel.render(area, buf);
        let d = &self.debrief;
        let (outcome, tone) = match d.outcome {
            None => (outcome_name(None), t.sky),
            Some(
                Outcome::Nominal
                | Outcome::Orbit
                | Outcome::StationKeeping
                | Outcome::DescentOrbit
                | Outcome::ReadyForLiftOff,
            ) => (outcome_name(d.outcome), t.green),
            Some(Outcome::HardLanding) => (outcome_name(d.outcome), t.yellow),
            Some(_) => (outcome_name(d.outcome), t.red),
        };
        let score = d
            .score
            .map_or_else(|| "—".to_owned(), |s| format!("{s} / 100"));
        let speed = d
            .speed
            .map_or_else(|| "—".to_owned(), |v| format!("{v:.1} ft/s"));
        let from = format!("FROM {}", d.target.to_uppercase());
        let rows = match (self.ascent, d.insertion) {
            _ if self.surface.is_some() => {
                let off = self.surface.and_then(|(_, m)| m);
                [
                    ("OUTCOME", outcome.to_owned(), tone),
                    ("SCORE", score, t.mauve),
                    (
                        &*from,
                        off.map_or_else(|| "—".to_owned(), |m| format!("{m:.3}°")),
                        t.text,
                    ),
                    ("ASCENT PROPELLANT", format!("{:.1} %", d.fuel), t.text),
                    ("", String::new(), t.text),
                    ("", String::new(), t.text),
                ]
            }
            _ if self.doi.is_some() => {
                let miss = self.doi.and_then(|(_, m)| m);
                [
                    ("OUTCOME", outcome.to_owned(), tone),
                    ("SCORE", score, t.mauve),
                    (
                        &*from,
                        miss.map_or_else(
                            || "—".to_owned(),
                            |(r, v)| format!("{:.0} m · {v:.1} m/s", r),
                        ),
                        t.text,
                    ),
                    ("PROPELLANT", format!("{:.1} %", d.fuel), t.text),
                    ("", String::new(), t.text),
                    ("", String::new(), t.text),
                ]
            }
            _ if self.burns.is_some() => [
                ("OUTCOME", outcome.to_owned(), tone),
                ("SCORE", score, t.mauve),
                (&*from, format!("{:.0} ft", d.distance / 0.3048), t.text),
                ("RCS PROPELLANT", format!("{:.1} %", d.fuel), t.text),
                ("", String::new(), t.text),
                ("", String::new(), t.text),
            ],
            (true, insertion) => {
                let dash = || "—".to_owned();
                [
                    ("OUTCOME", outcome.to_owned(), tone),
                    ("SCORE", score, t.mauve),
                    (
                        "INSERTION",
                        insertion.map_or_else(dash, |i| format!("{:.0} ft", i.altitude)),
                        t.text,
                    ),
                    (
                        "H-DOT · VELOCITY",
                        insertion.map_or_else(dash, |i| {
                            format!("{:.1} · {:.1} ft/s", i.radial, i.horizontal)
                        }),
                        t.text,
                    ),
                    (
                        "ORBIT",
                        insertion
                            .filter(|i| i.apolune.is_finite())
                            .map_or_else(dash, |i| {
                                format!("{:.1} × {:.1} n.mi.", i.apolune, i.perilune)
                            }),
                        t.text,
                    ),
                    ("PROPELLANT", format!("{:.1} %", d.fuel), t.text),
                ]
            }
            (false, _) => [
                ("OUTCOME", outcome.to_owned(), tone),
                ("SCORE", score, t.mauve),
                (&*from, format!("{:.0} m", d.distance), t.text),
                ("PROPELLANT", format!("{:.1} %", d.fuel), t.text),
                ("TOUCHDOWN", speed, t.text),
                ("", String::new(), t.text),
            ],
        };
        let x = inner.x.saturating_add(1);
        let mut y = inner.y.saturating_add(1);
        for (name, value, colour) in rows {
            if name.is_empty() {
                continue;
            }
            put(buf, inner, x, y, name, Style::new().fg(t.subtext0));
            put(
                buf,
                inner,
                x,
                y.saturating_add(1),
                &value,
                Style::new().fg(colour).add_modifier(Modifier::BOLD),
            );
            y = y.saturating_add(3);
        }
        if let Some(burns) = self.burns {
            y = self.burns_table(buf, inner, x, y, burns);
        }
        if let Some((burn, _)) = self.doi {
            y = self.doi_table(buf, inner, x, y, burn);
        }
        if let Some((alignments, _)) = self.surface {
            y = self.surface_table(buf, inner, x, y, alignments);
        }
        put(
            buf,
            inner,
            x,
            y,
            "⣀⣀ your flight",
            Style::new().fg(t.sapphire),
        );
        put(
            buf,
            inner,
            x,
            y.saturating_add(1),
            &format!("•  {}", self.mission.name()),
            Style::new().fg(t.yellow),
        );
        put(
            buf,
            inner,
            x,
            y.saturating_add(2),
            match self.mission {
                Mission::Apollo11 if self.burns.is_some() => "   SRC-08, SRC-39",
                Mission::Apollo11 if self.doi.is_some() => "   SRC-08, SRC-48",
                Mission::Apollo11 if self.surface.is_some() => "   SRC-08, SRC-49",
                Mission::Apollo11 if self.ascent => "   SRC-08, SRC-38",
                Mission::Apollo11 => "   SRC-06, SRC-08",
                Mission::Apollo12 => "   SRC-32, SRC-33",
                Mission::Apollo14 => "   SRC-35, SRC-36",
            },
            Style::new().fg(t.subtext0),
        );
    }
}

impl DebriefView<'_> {
    /// Each P57 beside Apollo 11's (APS-124): option and technique, N05 and N93 (degrees)
    /// [SRC-08 table 9.6-I]; green under 0.1° of star angle difference. Returns the row after.
    fn surface_table(
        &self,
        buf: &mut Buffer,
        area: Rect,
        x: u16,
        y: u16,
        flown: &[SurfaceAlignment],
    ) -> u16 {
        let t = self.theme;
        let dim = Style::new().fg(t.subtext0);
        put(buf, area, x, y, "P57    N05  N93 X  Y   Z °", dim);
        let mut y = y.saturating_add(1);
        for (k, (_, _, n05, n93)) in APOLLO_11.iter().enumerate() {
            let line = match flown.get(k) {
                Some(a) => {
                    let n05_text = a.n05.map_or("  — ".to_owned(), |v| format!("{v:4.2}"));
                    let n93_text = a
                        .n93
                        .map_or_else(|| "—".to_owned(), |v| v.map(short).join(" "));
                    let good = a.n05.is_some_and(|v| v < 0.1);
                    (
                        format!(
                            "#{} {}/{} {n05_text} {n93_text}",
                            k + 1,
                            a.option,
                            a.technique
                        ),
                        if good { t.green } else { t.yellow },
                    )
                }
                None => (format!("#{} —", k + 1), t.subtext0),
            };
            put(buf, area, x, y, &line.0, Style::new().fg(line.1));
            let theirs = format!("A11    {n05:4.2} {}", n93.map(short).join(" "));
            put(
                buf,
                area,
                x,
                y.saturating_add(1),
                &theirs,
                Style::new().fg(t.yellow),
            );
            y = y.saturating_add(2);
        }
        y.saturating_add(1)
    }

    /// DOI flown beside Apollo 11's (APS-123): ΔV and firing time [SRC-08 table 7-V], the orbit
    /// against the PAD's [SRC-48]; green within the full-flight test's tolerance. Returns the row
    /// after.
    fn doi_table(
        &self,
        buf: &mut Buffer,
        area: Rect,
        x: u16,
        y: u16,
        burn: Option<DoiBurn>,
    ) -> u16 {
        use apollosim_sim::doi::{FLOWN, NAUTICAL_MILE, PAD_ORBIT};
        let t = self.theme;
        put(
            buf,
            area,
            x,
            y,
            "DOI       FLOWN    A11",
            Style::new().fg(t.subtext0),
        );
        let mut y = y.saturating_add(1);
        let rows = [
            ("ΔV ft/s", burn.map(|b| b.total), FLOWN.0, 3.0),
            ("TIME s", burn.map(|b| b.duration), FLOWN.1, 5.0),
            (
                "HA n.mi.",
                burn.map(|b| b.orbit.0 / NAUTICAL_MILE),
                PAD_ORBIT.0,
                5.0,
            ),
            (
                "HP n.mi.",
                burn.map(|b| b.orbit.1 / NAUTICAL_MILE),
                PAD_ORBIT.1,
                2.0,
            ),
        ];
        for (name, ours, theirs, within) in rows {
            let (flown, colour) = match ours {
                Some(v) if (v - theirs).abs() <= within => (format!("{v:6.1}"), t.green),
                Some(v) => (format!("{v:6.1}"), t.yellow),
                None => ("     —".to_owned(), t.subtext0),
            };
            let line = format!("{name:<9}{flown}{theirs:7.1}");
            put(buf, area, x, y, &line, Style::new().fg(colour));
            y = y.saturating_add(1);
        }
        y.saturating_add(1)
    }

    /// The burns flown beside Apollo 11's, ΔV in ft/s, from row `y`: green within the full-flight
    /// tolerance, yellow off it; the crew's braking last. Returns the row after.
    fn burns_table(
        &self,
        buf: &mut Buffer,
        area: Rect,
        x: u16,
        y: u16,
        flown: &[BurnRecord],
    ) -> u16 {
        let t = self.theme;
        let dim = Style::new().fg(t.subtext0);
        put(buf, area, x, y, "BURN GET     FLOWN   A11", dim);
        let mut y = y.saturating_add(1);
        let Some(apollo) = self.mission.rendezvous() else {
            return y;
        };
        for theirs in &apollo.burns {
            let ours = flown.iter().find(|b| b.name == theirs.name);
            let (time, dv, colour) = match ours {
                Some(b) => (
                    clock(b.start),
                    format!("{:5.1}", b.total),
                    if burn_within(b) { t.green } else { t.yellow },
                ),
                None => ("—".to_owned(), "    —".to_owned(), t.subtext0),
            };
            let line = format!("{:<5}{time:<8}{dv}{:>6.1}", theirs.name, theirs.total);
            put(buf, area, x, y, &line, Style::new().fg(colour));
            y = y.saturating_add(1);
        }
        let braking: f64 = flown
            .iter()
            .filter(|b| b.name == BRAKING)
            .map(|b| b.total)
            .sum();
        put(
            buf,
            area,
            x,
            y,
            &format!("{BRAKING:<13}{braking:5.1}"),
            Style::new().fg(t.text),
        );
        y.saturating_add(2)
    }
}

/// Apollo 11's TLI ΔV, ft/s [SRC-08 table 7-III].
const APOLLO_11_TLI: f64 = 10_441.0;

/// The debrief of the translunar cruise (APS-104).
#[derive(Clone, Copy, Debug)]
pub struct CruiseDebriefView<'a> {
    theme: &'a Theme,
    trace: &'a [CruiseSample],
    burns: &'a [CruiseBurn],
    pads: &'a [Pad],
    outcome: Option<CruiseOutcome>,
    score: Option<u8>,
    replay: bool,
    alignment: Alignment,
    entry: Option<Reentry>,
    orbits: Option<&'a [(f64, f64)]>,
    launch: Option<Option<Insertion>>,
}

impl<'a> CruiseDebriefView<'a> {
    /// The debrief of a cruise that went through `trace`, flew `burns` from `pads` and ended
    /// with `outcome` and `score` (both `None` while in flight).
    pub fn new(
        theme: &'a Theme,
        trace: &'a [CruiseSample],
        burns: &'a [CruiseBurn],
        pads: &'a [Pad],
        outcome: Option<CruiseOutcome>,
        score: Option<u8>,
    ) -> Self {
        Self {
            theme,
            trace,
            burns,
            pads,
            outcome,
            score,
            replay: false,
            alignment: Alignment::default(),
            entry: None,
            orbits: None,
            launch: None,
        }
    }

    /// The launch flown (APS-121), with its insertion once reached: its charts and its summary
    /// against Apollo 11's.
    pub fn launch(self, insertion: Option<Insertion>) -> Self {
        Self {
            launch: Some(insertion),
            ..self
        }
    }

    /// Lunar orbit insertion flown (APS-122): the orbit after each burn, apolune and perilune
    /// (m), charted and summed up against table 7-V.
    pub fn lunar(self, orbits: &'a [(f64, f64)]) -> Self {
        Self {
            orbits: Some(orbits),
            ..self
        }
    }

    /// The entry flown (APS-105): its own charts and summary.
    pub fn entry(self, entry: Reentry) -> Self {
        Self {
            entry: Some(entry),
            ..self
        }
    }

    /// The P52 flown (APS-112).
    pub fn alignment(self, alignment: Alignment) -> Self {
        Self { alignment, ..self }
    }

    /// Says that the cruise debriefed is a replay.
    pub fn replay(self, replay: bool) -> Self {
        Self { replay, ..self }
    }
}

impl Widget for CruiseDebriefView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let t = self.theme;
        let [charts, summary] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Length(SUMMARY)]).areas(area);
        let [earth_row, moon_row] = Layout::vertical([Constraint::Fill(1); 2]).areas(charts);
        let first = self.trace.first().map_or(0.0, |s| s.get);
        let last = self
            .trace
            .last()
            .map_or(first + 1.0, |s| s.get)
            .max(first + 1.0);
        if let Some(entry) = self.entry {
            self.entry_charts(buf, [earth_row, moon_row], [first, last]);
            self.entry_summary(buf, summary, entry);
            return;
        }
        if let Some(orbits) = self.orbits {
            self.lunar_charts(buf, [earth_row, moon_row], [first, last]);
            self.lunar_summary(buf, summary, orbits);
            return;
        }
        if let Some(insertion) = self.launch {
            self.launch_charts(buf, [earth_row, moon_row], [first, last]);
            self.launch_summary(buf, summary, insertion);
            return;
        }
        let earth: Vec<(f64, f64)> = self.trace.iter().map(|s| (s.get, s.earth / NM)).collect();
        let moon: Vec<(f64, f64)> = self.trace.iter().map(|s| (s.get, s.moon / NM)).collect();
        let top = |v: &[(f64, f64)], floor: f64| v.iter().fold(floor, |m, &(_, y)| m.max(y));
        let apollo = [(
            APOLLO_11_PERICYNTHION.1.as_secs_f64(),
            APOLLO_11_PERICYNTHION.0,
        )];
        chart(
            t,
            buf,
            earth_row,
            "FROM THE EARTH · n.mi.",
            t.blue,
            &earth,
            &[],
            [first, last],
            [0.0, top(&earth, 10_000.0)],
            "Apollo 11",
        );
        chart(
            t,
            buf,
            moon_row,
            "ABOVE THE MOON · n.mi.",
            t.lavender,
            &moon,
            &apollo,
            [first, last.max(apollo[0].0)],
            [0.0, top(&moon, 10_000.0)],
            "Apollo 11",
        );
        self.summary(buf, summary);
    }
}

impl CruiseDebriefView<'_> {
    /// Lunar orbit insertion's charts: the altitude above the Moon and the speed against time.
    fn lunar_charts(&self, buf: &mut Buffer, rows: [Rect; 2], x: [f64; 2]) {
        let t = self.theme;
        let altitude: Vec<(f64, f64)> = self.trace.iter().map(|s| (s.get, s.moon / NM)).collect();
        let speed: Vec<(f64, f64)> = self
            .trace
            .iter()
            .map(|s| (s.get, s.speed / 0.3048))
            .collect();
        let top = |v: &[(f64, f64)], floor: f64| v.iter().fold(floor, |m, &(_, y)| m.max(y));
        chart(
            t,
            buf,
            rows[0],
            "ABOVE THE MOON · n.mi.",
            t.lavender,
            &altitude,
            &[],
            x,
            [0.0, top(&altitude, 200.0)],
            "Apollo 11",
        );
        chart(
            t,
            buf,
            rows[1],
            "SPEED · ft/s (Earth-centred)",
            t.peach,
            &speed,
            &[],
            x,
            [0.0, top(&speed, 1_000.0)],
            "Apollo 11",
        );
    }

    /// Lunar orbit insertion's summary: outcome, score, each burn and the orbit it reached beside
    /// table 7-V's.
    fn lunar_summary(&self, buf: &mut Buffer, area: Rect, orbits: &[(f64, f64)]) {
        use apollosim_sim::cruise::lunar;
        let t = self.theme;
        let title = if self.replay {
            "DEBRIEF · REPLAY"
        } else {
            "DEBRIEF"
        };
        let panel = Panel::new(t, title).accent(t.mauve).focused(true);
        let inner = panel.block().inner(area);
        panel.render(area, buf);
        let (outcome, tone) = match self.outcome {
            None => ("In flight", t.sky),
            Some(o @ CruiseOutcome::LunarOrbit { .. }) => (o.name(), t.green),
            Some(o) => (o.name(), t.red),
        };
        let orbit = match self.outcome {
            Some(CruiseOutcome::LunarOrbit { apolune, perilune }) => {
                format!("{:.1} × {:.1} n.mi.", apolune / NM, perilune / NM)
            }
            _ => "—".to_owned(),
        };
        let score = self
            .score
            .map_or_else(|| "—".to_owned(), |s| format!("{s} / 100"));
        let rows = [
            ("OUTCOME", outcome.to_owned(), tone),
            ("SCORE", score, t.mauve),
            ("ORBIT", orbit, t.text),
        ];
        let x = inner.x.saturating_add(1);
        let mut y = inner.y.saturating_add(1);
        for (name, value, colour) in rows {
            put(buf, inner, x, y, name, Style::new().fg(t.subtext0));
            put(
                buf,
                inner,
                x,
                y.saturating_add(1),
                &value,
                Style::new().fg(colour).add_modifier(Modifier::BOLD),
            );
            y = y.saturating_add(3);
        }
        let dim = Style::new().fg(t.subtext0);
        put(buf, inner, x, y, "BURN    GET      ΔV     s", dim);
        y = y.saturating_add(1);
        for (k, plan) in lunar::PLANS.iter().enumerate() {
            let burn = self.burns.iter().find(|b| b.name == plan.name);
            let (apo, peri) = plan.orbit.unwrap_or_default();
            let (text, orbit, colour) = match (burn, orbits.get(k)) {
                (Some(b), Some(&(a, p))) => {
                    let within = (a / NM - apo).abs() < 5.0 && (p / NM - peri).abs() < 5.0;
                    (
                        format!(
                            "{:<8}{} {:6.1} {:5.1}",
                            plan.name,
                            clock(b.ignition.elapsed().as_secs_f64()),
                            b.dv / 0.3048,
                            b.duration
                        ),
                        format!("        {:5.1} × {:4.1} n.mi.", a / NM, p / NM),
                        if within { t.green } else { t.yellow },
                    )
                }
                _ => (
                    format!("{:<8}—", plan.name),
                    "        —".to_owned(),
                    t.subtext0,
                ),
            };
            put(buf, inner, x, y, &text, Style::new().fg(colour));
            put(
                buf,
                inner,
                x,
                y.saturating_add(1),
                &orbit,
                Style::new().fg(colour),
            );
            let a11 = format!(
                "A11     {:6.1} {:5.1} {apo:5.1} × {peri:4.1}",
                plan.flown.0, plan.flown.1
            );
            put(buf, inner, x, y.saturating_add(2), &a11, dim);
            y = y.saturating_add(4);
        }
        put(
            buf,
            inner,
            x,
            y,
            "⣀⣀ your flight",
            Style::new().fg(t.sapphire),
        );
        put(
            buf,
            inner,
            x,
            y.saturating_add(1),
            "   SRC-08 table 7-V, SRC-47",
            dim,
        );
    }

    /// The launch's charts: altitude (n.mi.) and speed (ft/s) against time.
    fn launch_charts(&self, buf: &mut Buffer, rows: [Rect; 2], x: [f64; 2]) {
        let t = self.theme;
        let altitude: Vec<(f64, f64)> = self
            .trace
            .iter()
            .map(|s| {
                (
                    s.get,
                    (s.earth - apollosim_sim::earth::RADIUS).max(0.0) / NM,
                )
            })
            .collect();
        let speed: Vec<(f64, f64)> = self
            .trace
            .iter()
            .map(|s| (s.get, s.speed / 0.3048))
            .collect();
        let top = |v: &[(f64, f64)], floor: f64| v.iter().fold(floor, |m, &(_, y)| m.max(y));
        chart(
            t,
            buf,
            rows[0],
            "ALTITUDE · n.mi.",
            t.blue,
            &altitude,
            &[],
            x,
            [0.0, top(&altitude, 120.0)],
            "Apollo 11",
        );
        chart(
            t,
            buf,
            rows[1],
            "SPEED · ft/s (inertial)",
            t.peach,
            &speed,
            &[],
            x,
            [0.0, top(&speed, 26_000.0)],
            "Apollo 11",
        );
    }

    /// The launch's summary (APS-121): outcome, score, the insertion and the orbit, the P52,
    /// each beside Apollo 11's [SRC-51 table 4-5, SRC-50].
    fn launch_summary(&self, buf: &mut Buffer, area: Rect, insertion: Option<Insertion>) {
        use apollosim_sim::cruise::launch::{APOLLO_11, APOLLO_11_N93};
        let t = self.theme;
        let title = if self.replay {
            "DEBRIEF · REPLAY"
        } else {
            "DEBRIEF"
        };
        let panel = Panel::new(t, title).accent(t.mauve).focused(true);
        let inner = panel.block().inner(area);
        panel.render(area, buf);
        let (outcome, tone) = match self.outcome {
            None => ("In flight", t.sky),
            Some(o @ CruiseOutcome::ParkingOrbit { .. }) => (o.name(), t.green),
            Some(o @ CruiseOutcome::NotAligned { .. }) => (o.name(), t.yellow),
            Some(o) => (o.name(), t.red),
        };
        let score = self
            .score
            .map_or_else(|| "—".to_owned(), |s| format!("{s} / 100"));
        let orbit = match self.outcome {
            Some(CruiseOutcome::ParkingOrbit { apogee, perigee }) => {
                format!("{:.1} × {:.1} n.mi.", apogee / NM, perigee / NM)
            }
            Some(CruiseOutcome::NotAligned { misalignment }) => {
                format!("platform {misalignment:.2}° off")
            }
            _ => "—".to_owned(),
        };
        let dim = Style::new().fg(t.subtext0);
        let x = inner.x.saturating_add(1);
        let mut y = inner.y.saturating_add(1);
        for (name, value, colour) in [
            ("OUTCOME", outcome.to_owned(), tone),
            ("SCORE", score, t.mauve),
            ("AT 2:34:00", orbit, t.text),
        ] {
            put(buf, inner, x, y, name, dim);
            put(
                buf,
                inner,
                x,
                y.saturating_add(1),
                &value,
                Style::new().fg(colour).add_modifier(Modifier::BOLD),
            );
            y = y.saturating_add(3);
        }
        // The insertion and the P52 as tables: the flight's column, then Apollo 11's.
        let colour = match insertion {
            Some(i) if i.on_target() => t.green,
            Some(_) => t.yellow,
            None => t.subtext0,
        };
        let cell = |value: Option<f64>, digits: usize| {
            value.map_or_else(|| "—".to_owned(), |v| format!("{v:.digits$}"))
        };
        let ins = |f: fn(&Insertion) -> f64| insertion.as_ref().map(f);
        let table: [(&str, String, String); 7] = [
            ("INSERTION", "flown".to_owned(), "A11".to_owned()),
            (
                "n.mi.",
                cell(ins(|i| i.altitude / NM), 1),
                format!("{:.1}", APOLLO_11.altitude / NM),
            ),
            (
                "ft/s",
                cell(ins(|i| i.velocity / 0.3048), 1),
                format!("{:.1}", APOLLO_11.velocity / 0.3048),
            ),
            (
                "γ°",
                cell(ins(|i| i.gamma), 3),
                format!("{:.3}", APOLLO_11.gamma),
            ),
            (
                "HA n.mi.",
                cell(ins(|i| i.orbit.0 / NM), 1),
                format!("{:.1}", APOLLO_11.orbit.0 / NM),
            ),
            (
                "HP n.mi.",
                cell(ins(|i| i.orbit.1 / NM), 1),
                format!("{:.1}", APOLLO_11.orbit.1 / NM),
            ),
            (
                "i°",
                cell(ins(|i| i.inclination), 2),
                format!("{:.2}", APOLLO_11.inclination),
            ),
        ];
        for (k, (name, flown, a11)) in table.into_iter().enumerate() {
            let style = if k == 0 { dim } else { Style::new().fg(colour) };
            put(buf, inner, x, y, &format!("{name:<10}{flown:>8}"), style);
            put(
                buf,
                inner,
                x.saturating_add(18),
                y,
                &format!("{a11:>9}"),
                dim,
            );
            y = y.saturating_add(1);
        }
        y = y.saturating_add(1);
        let a = self.alignment;
        let colour = match a.difference {
            Some(d) if d.abs() <= GOOD_ALIGNMENT => t.green,
            Some(_) => t.yellow,
            None => t.subtext0,
        };
        let n93 = |k: usize| a.torquing.map(|n| n[k]);
        let signed = |v: Option<f64>| v.map_or_else(|| "—".to_owned(), |v| format!("{v:+.3}"));
        let table: [(&str, String, String); 5] = [
            ("P52", "flown".to_owned(), "A11".to_owned()),
            ("N05 °", cell(a.difference, 2), "0.01".to_owned()),
            (
                "N93 X °",
                signed(n93(0)),
                format!("{:+.3}", APOLLO_11_N93[0]),
            ),
            (
                "    Y °",
                signed(n93(1)),
                format!("{:+.3}", APOLLO_11_N93[1]),
            ),
            (
                "    Z °",
                signed(n93(2)),
                format!("{:+.3}", APOLLO_11_N93[2]),
            ),
        ];
        for (k, (name, flown, a11)) in table.into_iter().enumerate() {
            let style = if k == 0 { dim } else { Style::new().fg(colour) };
            put(buf, inner, x, y, &format!("{name:<10}{flown:>8}"), style);
            put(
                buf,
                inner,
                x.saturating_add(18),
                y,
                &format!("{a11:>9}"),
                dim,
            );
            y = y.saturating_add(1);
        }
        put(
            buf,
            inner,
            x,
            y.saturating_add(1),
            "⣀⣀ your flight",
            Style::new().fg(t.sapphire),
        );
        put(
            buf,
            inner,
            x,
            y.saturating_add(2),
            "   SRC-51 table 4-5, SRC-50",
            dim,
        );
    }

    /// The entry's charts: altitude (kft) and speed (ft/s) against time.
    fn entry_charts(&self, buf: &mut Buffer, rows: [Rect; 2], x: [f64; 2]) {
        let t = self.theme;
        let feet = |m: f64| m / 0.3048;
        let altitude: Vec<(f64, f64)> = self
            .trace
            .iter()
            .map(|s| (s.get, feet(s.earth - apollosim_sim::earth::RADIUS) / 1000.0))
            .collect();
        let speed: Vec<(f64, f64)> = self.trace.iter().map(|s| (s.get, feet(s.speed))).collect();
        let top = |v: &[(f64, f64)], floor: f64| v.iter().fold(floor, |m, &(_, y)| m.max(y));
        chart(
            t,
            buf,
            rows[0],
            "ALTITUDE · kft",
            t.blue,
            &altitude,
            &[],
            x,
            [0.0, top(&altitude, 400.0).min(2_000.0)],
            "Apollo 11",
        );
        chart(
            t,
            buf,
            rows[1],
            "SPEED · ft/s",
            t.peach,
            &speed,
            &[],
            x,
            [0.0, top(&speed, 36_000.0)],
            "Apollo 11",
        );
    }

    /// The entry's summary: outcome, score, splashdown, misses, peak load, drogues.
    fn entry_summary(&self, buf: &mut Buffer, area: Rect, e: Reentry) {
        let t = self.theme;
        let title = if self.replay {
            "DEBRIEF · REPLAY"
        } else {
            "DEBRIEF"
        };
        let panel = Panel::new(t, title).accent(t.mauve).focused(true);
        let inner = panel.block().inner(area);
        panel.render(area, buf);
        let at = |d: std::time::Duration| SimClock::at(d).to_string();
        let (outcome, tone, misses) = match self.outcome {
            None => ("In flight", t.sky, "—".to_owned()),
            Some(
                o @ CruiseOutcome::Splashdown {
                    miss_target,
                    miss_apollo,
                    ..
                },
            ) => (
                o.name(),
                if miss_target <= 2.0 {
                    t.green
                } else {
                    t.yellow
                },
                format!("{miss_target:.1} · A11 {miss_apollo:.1} n.mi."),
            ),
            Some(o) => (o.name(), t.red, "—".to_owned()),
        };
        let score = self
            .score
            .map_or_else(|| "—".to_owned(), |s| format!("{s} / 100"));
        let splash = e.splash.map_or_else(
            || "—".to_owned(),
            |s| {
                format!(
                    "{} · {:.2} {:.2} (A11 {})",
                    at(s.at),
                    s.place.0,
                    s.place.1,
                    at(LANDING)
                )
            },
        );
        let peak = format!("{:.2} g · A11 {APOLLO_11_PEAK_G:.2} g", e.peak_g);
        let drogues = e.drogues.map_or_else(
            || "—".to_owned(),
            |d| format!("{} · A11 {}", at(d), at(DROGUES)),
        );
        let rows = [
            ("OUTCOME", outcome.to_owned(), tone),
            ("SCORE", score, t.mauve),
            ("SPLASHDOWN", splash, t.text),
            ("MISS · TARGET", misses, tone),
            (
                "PEAK LOAD",
                peak,
                if e.peak_g < 10.0 { t.green } else { t.red },
            ),
            ("DROGUES", drogues, t.text),
        ];
        let x = inner.x.saturating_add(1);
        let mut y = inner.y.saturating_add(1);
        for (name, value, colour) in rows {
            put(buf, inner, x, y, name, Style::new().fg(t.subtext0));
            put(
                buf,
                inner,
                x,
                y.saturating_add(1),
                &value,
                Style::new().fg(colour).add_modifier(Modifier::BOLD),
            );
            y = y.saturating_add(3);
        }
    }

    /// The summary: outcome, score, pericynthion, the burns.
    fn summary(&self, buf: &mut Buffer, area: Rect) {
        let t = self.theme;
        let title = if self.replay {
            "DEBRIEF · REPLAY"
        } else {
            "DEBRIEF"
        };
        let panel = Panel::new(t, title).accent(t.mauve).focused(true);
        let inner = panel.block().inner(area);
        panel.render(area, buf);
        let (outcome, tone) = match self.outcome {
            None => ("In flight", t.sky),
            Some(o @ CruiseOutcome::OnCourse { .. }) => (o.name(), t.green),
            Some(o @ CruiseOutcome::OffCourse { .. }) => (o.name(), t.yellow),
            Some(o) => (o.name(), t.red),
        };
        let pericynthion = match self.outcome {
            Some(
                CruiseOutcome::OnCourse { pericynthion, at }
                | CruiseOutcome::OffCourse { pericynthion, at },
            ) => format!("{:.1} n.mi. {}", pericynthion / NM, clock(at.as_secs_f64())),
            _ => "—".to_owned(),
        };
        let score = self
            .score
            .map_or_else(|| "—".to_owned(), |s| format!("{s} / 100"));
        let rows = [
            ("OUTCOME", outcome.to_owned(), tone),
            ("SCORE", score, t.mauve),
            ("PERICYNTHION", pericynthion, t.text),
        ];
        let x = inner.x.saturating_add(1);
        let mut y = inner.y.saturating_add(1);
        for (name, value, colour) in rows {
            put(buf, inner, x, y, name, Style::new().fg(t.subtext0));
            put(
                buf,
                inner,
                x,
                y.saturating_add(1),
                &value,
                Style::new().fg(colour).add_modifier(Modifier::BOLD),
            );
            y = y.saturating_add(3);
        }
        let dim = Style::new().fg(t.subtext0);
        put(buf, inner, x, y, "BURN     GET    FLOWN  A11", dim);
        y = y.saturating_add(1);
        let tli = self.burns.iter().find(|b| b.name == "TLI");
        let mut line = |name: &str, burn: Option<&CruiseBurn>, theirs: f64, within: bool| {
            let (time, dv, colour) = match burn {
                Some(b) => (
                    clock(b.ignition.elapsed().as_secs_f64()),
                    format!("{:6.1}", b.dv / 0.3048),
                    if within { t.green } else { t.yellow },
                ),
                None => ("—".to_owned(), "     —".to_owned(), t.subtext0),
            };
            let text = format!("{name:<8}{time:<7}{dv}{theirs:>6.1}");
            put(buf, inner, x, y, &text, Style::new().fg(colour));
            y = y.saturating_add(1);
        };
        line(
            "TLI",
            tli,
            APOLLO_11_TLI,
            tli.is_some_and(|b| (b.dv / 0.3048 - APOLLO_11_TLI).abs() < 30.0),
        );
        for plan in PLANS {
            let burn = self.burns.iter().find(|b| b.name == plan.name);
            let pad = self.pads.iter().find(|p| p.plan.name == plan.name);
            let within = match (burn, pad) {
                (Some(b), Some(p)) => (b.dv / 0.3048 - p.dvt()).abs() < 2.0,
                _ => false,
            };
            line(plan.name, burn, plan.flown.0, within);
        }
        // The P52: the stars, the star angle difference, the torquing angles beside Apollo 11's.
        let a = self.alignment;
        let y = y.saturating_add(1);
        let stars = a
            .stars
            .map(|s| s.map_or_else(|| "—".to_owned(), |c| format!("{c:02}")));
        let (difference, colour) = match a.difference {
            Some(d) if a.residual.is_some() && d.abs() <= GOOD_ALIGNMENT => {
                (format!("{d:.2}°"), t.green)
            }
            Some(d) => (format!("{d:.2}°"), t.yellow),
            None => ("—".to_owned(), t.subtext0),
        };
        let p52 = format!("P52     {} {}  {difference}", stars[0], stars[1]);
        put(buf, inner, x, y, &p52, Style::new().fg(colour));
        let angles = |v: [f64; 3]| format!("{:+.3} {:+.3} {:+.3}", v[0], v[1], v[2]);
        let n93 = a.torquing.map_or_else(|| "—".to_owned(), angles);
        put(
            buf,
            inner,
            x,
            y.saturating_add(1),
            &format!("N93 {n93}"),
            Style::new().fg(colour),
        );
        put(
            buf,
            inner,
            x,
            y.saturating_add(2),
            &format!("A11 {}", angles(APOLLO_11_N93)),
            dim,
        );
        let y = y.saturating_add(4);
        put(
            buf,
            inner,
            x,
            y,
            "⣀⣀ your flight",
            Style::new().fg(t.sapphire),
        );
        put(
            buf,
            inner,
            x,
            y.saturating_add(1),
            "•  Apollo 11",
            Style::new().fg(t.yellow),
        );
        put(buf, inner, x, y.saturating_add(2), "   SRC-08, SRC-41", dim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::stays_inside;
    use apollosim_sim::debrief::{ALTITUDE, fuel_profile, score};

    fn trace() -> Vec<Sample> {
        (0..=1_400)
            .map(|i| {
                let get = ALTITUDE[0].0 - 600.0 + f64::from(i);
                let left = (1_400.0 - f64::from(i)).max(0.0);
                Sample {
                    get,
                    altitude: left * 35.0,
                    rate: -left / 14.0,
                    fuel: 98.0 * left / 1_400.0 + 4.0,
                }
            })
            .collect()
    }

    fn landed() -> Debrief {
        Debrief {
            target: "target",
            outcome: Some(Outcome::Nominal),
            distance: 120.0,
            fuel: 6.1,
            speed: Some(2.4),
            score: Some(score(Outcome::Nominal, 120.0, 6.1, 2.4)),
            insertion: None,
        }
    }

    fn text(buf: &Buffer) -> String {
        (0..buf.area.height)
            .map(|y| {
                (0..buf.area.width)
                    .map(|x| buf[(x, y)].symbol())
                    .collect::<String>()
                    + "\n"
            })
            .collect()
    }

    #[test]
    fn apollo12_is_charted_against_its_own_profile() {
        let t = Theme::default();
        let start = Mission::Apollo12.descent().start().as_secs_f64();
        let trace: Vec<Sample> = trace()
            .into_iter()
            .map(|s| Sample {
                get: s.get - ALTITUDE[0].0 + 600.0 + start,
                ..s
            })
            .collect();
        let fuel = fuel_profile(Mission::Apollo12);
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        let debrief = Debrief {
            target: "Surveyor III",
            ..landed()
        };
        DebriefView::new(&t, &trace, debrief, &fuel)
            .mission(Mission::Apollo12)
            .render(area, &mut buf);
        let s = text(&buf);
        for part in ["FROM SURVEYOR III", "Apollo 12", "SRC-32, SRC-33", "110:10"] {
            assert!(s.contains(part), "{part}\n{s}");
        }
        assert!(!s.contains("Apollo 11"), "{s}");
    }

    #[test]
    fn the_ascent_is_charted_against_apollo_11_s_and_gives_the_orbit() {
        use apollosim_sim::{debrief::fuel_profile_of, insertion::Insertion};
        let t = Theme::default();
        let trace: Vec<Sample> = (0..=700)
            .map(|i| Sample {
                get: 447_480.0 + f64::from(i),
                altitude: f64::from(i) * 85.0,
                rate: 100.0,
                fuel: 100.0 - f64::from(i) / 8.0,
            })
            .collect();
        let fuel = fuel_profile_of(Mission::Apollo11, true);
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        let insertion = Insertion {
            get: 448_157.0,
            altitude: 60_002.0,
            radial: 32.2,
            horizontal: 5_535.1,
            apolune: 45.3,
            perilune: 9.0,
            propellant: 6.2,
        };
        let debrief = Debrief {
            target: "insertion target",
            outcome: Some(Outcome::Orbit),
            distance: 0.0,
            fuel: 6.2,
            speed: None,
            score: Some(90),
            insertion: Some(insertion),
        };
        DebriefView::new(&t, &trace, debrief, &fuel)
            .ascent(true)
            .render(area, &mut buf);
        let s = text(&buf);
        for part in [
            "In lunar orbit",
            "60002 ft",
            "32.2 · 5535.1 ft/s",
            "45.3 × 9.0 n.mi.",
            "ASCENT PROPELLANT",
            "SRC-08, SRC-38",
            "124:",
        ] {
            assert!(s.contains(part), "{part}\n{s}");
        }
        assert!(!s.contains("TOUCHDOWN"), "{s}");
    }

    #[test]
    fn the_rendezvous_lists_the_burns_beside_apollo_11_s() {
        use apollosim_sim::debrief::rendezvous_score;
        let t = Theme::default();
        let trace: Vec<Sample> = (0..=600)
            .map(|i| Sample {
                get: 449_460.0 + 17.0 * f64::from(i),
                altitude: (600.0 - f64::from(i)) * 1_600.0,
                rate: -60.0 + f64::from(i) / 10.0,
                fuel: 90.0 - f64::from(i) / 10.0,
            })
            .collect();
        let burn = |name: &'static str, start: f64, total: f64| BurnRecord {
            name,
            start,
            components: [total, 0.0, 0.0],
            total,
        };
        let burns = [
            burn("CSI", 451_175.5, 51.6),
            burn("CDH", 454_664.5, 12.3),
            burn("TPI", 456_964.0, 33.0),
            burn("MCC1", 458_008.0, 1.1),
            burn(BRAKING, 459_000.0, 30.1),
        ];
        let debrief = Debrief {
            target: "Columbia",
            outcome: Some(Outcome::StationKeeping),
            distance: 40.0,
            fuel: 30.0,
            speed: None,
            score: Some(rendezvous_score(Outcome::StationKeeping, &burns, 30.0)),
            insertion: None,
        };
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        DebriefView::new(&t, &trace, debrief, &[])
            .rendezvous(&burns)
            .render(area, &mut buf);
        let s = text(&buf);
        for part in [
            "RANGE · ft",
            "RANGE RATE · ft/s",
            "RCS PROPELLANT · %",
            "Station-keeping",
            "FROM COLUMBIA",
            "131 ft",
            "30.0 %",
            "CSI  125:19   51.6  51.5",
            "TPI  126:56   33.0  25.1",
            "MCC2 —           —   1.3",
            "Braking       30.1",
            "SRC-08, SRC-39",
        ] {
            assert!(s.contains(part), "{part}\n{s}");
        }
        // TPI off the tolerance: yellow; CSI within: green.
        let (x, y) = (0..area.height)
            .find_map(|y| {
                let row: String = (0..area.width).map(|x| buf[(x, y)].symbol()).collect();
                row.find("TPI  126").map(|i| (i, y))
            })
            .unwrap();
        let col = s.lines().nth(y as usize).unwrap()[..x].chars().count() as u16;
        assert_eq!(buf[(col, y)].fg, t.yellow);
    }

    #[test]
    fn apollo14_is_charted_against_its_own_profile() {
        let t = Theme::default();
        let start = Mission::Apollo14.descent().start().as_secs_f64();
        let trace: Vec<Sample> = trace()
            .into_iter()
            .map(|s| Sample {
                get: s.get - ALTITUDE[0].0 + 600.0 + start,
                ..s
            })
            .collect();
        let fuel = fuel_profile(Mission::Apollo14);
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        let debrief = Debrief {
            target: "Fra Mauro target",
            ..landed()
        };
        DebriefView::new(&t, &trace, debrief, &fuel)
            .mission(Mission::Apollo14)
            .render(area, &mut buf);
        let s = text(&buf);
        for part in [
            "FROM FRA MAURO TARGET",
            "Apollo 14",
            "SRC-35, SRC-36",
            "107:5",
        ] {
            assert!(s.contains(part), "{part}\n{s}");
        }
    }

    #[test]
    fn the_surface_lists_each_p57_beside_apollo_11_s() {
        let t = Theme::default();
        let trace = trace();
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        let debrief = Debrief {
            target: "lift-off orientation",
            outcome: Some(Outcome::ReadyForLiftOff),
            distance: 0.0,
            fuel: 100.0,
            speed: None,
            score: Some(100),
            insertion: None,
        };
        let flown = [SurfaceAlignment {
            option: 3,
            technique: 2,
            n05: Some(0.01),
            n93: Some([-0.059, 0.081, -0.037]),
            torqued: true,
            at: std::time::Duration::from_secs(370_359),
        }];
        DebriefView::new(&t, &trace, debrief, &[])
            .surface(&flown, Some(0.05))
            .render(area, &mut buf);
        let s = text(&buf);
        for part in [
            "Ready for lift-off",
            "100 / 100",
            "FROM LIFT-OFF ORIENTATION",
            "0.050°",
            "P57    N05",
            "#1 3/2 0.01 -.06 +.08 -.04",
            "A11    0.09 -.17 +.19 +.01",
            "#2 —",
            "A11    0.07 -.70 +.69 -.63",
            "SRC-08, SRC-49",
        ] {
            assert!(s.contains(part), "{part}\n{s}");
        }
    }

    #[test]
    fn three_charts_and_the_summary() {
        let t = Theme::default();
        let trace = trace();
        let fuel = fuel_profile(Mission::Apollo11);
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        DebriefView::new(&t, &trace, landed(), &fuel).render(area, &mut buf);
        let s = text(&buf);
        for part in [
            "ALTITUDE · ft",
            "ALTITUDE RATE · ft/s",
            "DESCENT PROPELLANT · %",
            "DEBRIEF",
            "Nominal landing",
            "86 / 100",
            "120 m",
            "6.1 %",
            "2.4 ft/s",
            "102:23",
            "102:46",
            "Apollo 11",
        ] {
            assert!(s.contains(part), "{part}\n{s}");
        }
        assert!(
            s.chars().any(|c| ('⠁'..='⣿').contains(&c)),
            "a Braille line"
        );
        insta::assert_snapshot!("debrief_full", s);
    }

    #[test]
    fn in_flight_and_in_a_replay() {
        let t = Theme::default();
        let trace = trace();
        let fuel = fuel_profile(Mission::Apollo11);
        let area = Rect::new(0, 0, 120, 30);
        let mut buf = Buffer::empty(area);
        let flying = Debrief {
            outcome: None,
            score: None,
            speed: None,
            ..landed()
        };
        DebriefView::new(&t, &trace[..10], flying, &fuel)
            .replay(true)
            .render(area, &mut buf);
        let s = text(&buf);
        for part in ["DEBRIEF · REPLAY", "In flight", "—"] {
            assert!(s.contains(part), "{part}\n{s}");
        }
        // An empty trace draws too.
        DebriefView::new(&t, &[], flying, &fuel).render(area, &mut buf);
    }

    #[test]
    fn outcomes_are_named() {
        assert_eq!(outcome_name(Some(Outcome::Crash)), "Crash");
        assert_eq!(outcome_name(Some(Outcome::TipOver)), "Tipped over");
        assert_eq!(outcome_name(Some(Outcome::Abort)), "Abort");
        assert_eq!(outcome_name(Some(Outcome::FuelExhausted)), "Fuel exhausted");
        assert_eq!(outcome_name(Some(Outcome::HardLanding)), "Hard landing");
    }

    #[test]
    #[ignore = "timing; run in release"]
    fn drawing_is_fast() {
        let t = Theme::default();
        let trace = trace();
        let fuel = fuel_profile(Mission::Apollo11);
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        let runs = 200;
        let start = std::time::Instant::now();
        for _ in 0..runs {
            DebriefView::new(&t, &trace, landed(), &fuel).render(area, &mut buf);
        }
        let each = start.elapsed() / runs;
        println!("debrief draw: {each:?}");
        assert!(each < std::time::Duration::from_millis(8), "{each:?}");
    }

    #[test]
    fn stays_inside_its_area() {
        let trace = trace();
        let fuel = fuel_profile(Mission::Apollo11);
        stays_inside(|t, area, buf| {
            DebriefView::new(t, &trace, landed(), &fuel).render(area, buf);
        });
    }

    #[test]
    fn the_cruise_lists_its_burns_and_the_pericynthion() {
        use apollosim_sim::{math::Vec3, time::SimClock};
        use std::time::Duration;
        let t = Theme::default();
        let area = Rect::new(0, 0, 120, 36);
        let mut buf = Buffer::empty(area);
        let trace: Vec<CruiseSample> = (0..100)
            .map(|i| CruiseSample {
                get: 9_240.0 + 2_600.0 * f64::from(i),
                earth: 6.6e6 + 3.8e6 * f64::from(i),
                moon: 3.8e8 - 3.8e6 * f64::from(i),
                speed: 3_000.0,
                position: Vec3::new(0.0, 0.0, 0.0),
            })
            .collect();
        let plan = PLANS[0];
        let pad = Pad {
            plan,
            dv: Vec3::new(0.0, 0.0, 22.0 * 0.3048),
            burn_time: 3.0,
            pericynthion: (180.0 * NM, Duration::ZERO),
            orbit: None,
        };
        let burns = [
            CruiseBurn {
                plan: None,
                name: "TLI",
                ignition: SimClock::at(Duration::from_secs(9_856)),
                dv: 10_440.0 * 0.3048,
                duration: 347.0,
            },
            CruiseBurn {
                plan: Some(plan),
                name: plan.name,
                ignition: SimClock::at(plan.tig),
                dv: 22.3 * 0.3048,
                duration: 3.2,
            },
        ];
        let outcome = CruiseOutcome::OnCourse {
            pericynthion: 62.0 * NM,
            at: Duration::from_secs(273_000),
        };
        CruiseDebriefView::new(&t, &trace, &burns, &[pad], Some(outcome), Some(88))
            .replay(true)
            .alignment(Alignment {
                stars: [Some(36), Some(37)],
                difference: Some(0.01),
                torquing: Some([-0.482, -0.185, -0.025]),
                residual: Some(0.008),
                before: Some(0.52),
            })
            .render(area, &mut buf);
        let s = text(&buf);
        for needle in [
            "On course",
            "88 / 100",
            "62.0 n.mi.",
            "TLI",
            "Evasive",
            "MCC-2",
            "REPLAY",
            "SRC-41",
            "P52     36 37  0.01°",
            "N93 -0.482 -0.185 -0.025",
            "A11 -0.493 -0.191 -0.024",
            "ABOVE THE MOON",
        ] {
            assert!(s.contains(needle), "{needle} in {s}");
        }
        // In flight, and nothing to draw.
        CruiseDebriefView::new(&t, &[], &[], &[], None, None).render(area, &mut buf);
        assert!(text(&buf).contains("In flight"));
    }

    #[test]
    fn the_lunar_debrief_shows_both_burns_and_the_orbits() {
        use apollosim_sim::cruise::lunar;
        let t = Theme::default();
        let area = Rect::new(0, 0, 120, 34);
        let mut buf = Buffer::empty(area);
        let trace: Vec<CruiseSample> = (0..20)
            .map(|k| CruiseSample {
                get: 273_000.0 + 100.0 * f64::from(k),
                earth: 3.8e8,
                moon: 1.0e5 + 1.0e3 * f64::from(k),
                speed: 1_600.0,
                position: apollosim_sim::math::Vec3::new(3.8e8, 0.0, 0.0),
            })
            .collect();
        let burns: Vec<CruiseBurn> = lunar::PLANS
            .iter()
            .map(|p| CruiseBurn {
                plan: Some(*p),
                name: p.name,
                ignition: apollosim_sim::time::SimClock::at(p.tig),
                dv: p.flown.0 * 0.3048,
                duration: p.flown.1,
            })
            .collect();
        let orbits = [(169.8 * NM, 60.0 * NM), (66.1 * NM, 54.5 * NM)];
        let outcome = CruiseOutcome::LunarOrbit {
            apolune: 66.1 * NM,
            perilune: 54.5 * NM,
        };
        CruiseDebriefView::new(&t, &trace, &burns, &[], Some(outcome), Some(100))
            .lunar(&orbits)
            .render(area, &mut buf);
        let s = text(&buf);
        for needle in [
            "Lunar orbit",
            "100 / 100",
            "66.1 × 54.5 n.mi.",
            "LOI-1",
            "LOI-2",
            "169.8 × 60.0",
            "2917.5",
            "ABOVE THE MOON",
            "table 7-V",
        ] {
            assert!(s.contains(needle), "{needle} in {s}");
        }
        CruiseDebriefView::new(&t, &trace, &[], &[], Some(CruiseOutcome::NoLoi), Some(0))
            .lunar(&[])
            .render(area, &mut buf);
        assert!(text(&buf).contains("No LOI"));
    }

    #[test]
    fn the_entry_debrief_shows_the_splashdown_and_the_peak_load() {
        use apollosim_sim::cruise::reentry::Splash;
        let t = Theme::default();
        let area = Rect::new(0, 0, 120, 30);
        let trace: Vec<CruiseSample> = (0..20)
            .map(|k| CruiseSample {
                get: 702_000.0 + 50.0 * f64::from(k),
                earth: 6.4e6 + 1.0e5 - 5.0e3 * f64::from(k),
                moon: 3.8e8,
                speed: 11_000.0 - 500.0 * f64::from(k),
                position: apollosim_sim::math::Vec3::new(6.4e6, 0.0, 0.0),
            })
            .collect();
        let entry = Reentry {
            peak_g: 6.41,
            drogues: Some(DROGUES),
            splash: Some(Splash {
                at: LANDING,
                place: (13.26, -169.19),
            }),
            ..Reentry::default()
        };
        let outcome = CruiseOutcome::Splashdown {
            miss_target: 4.4,
            miss_apollo: 3.5,
            peak_g: 6.41,
        };
        let mut buf = Buffer::empty(area);
        CruiseDebriefView::new(&t, &trace, &[], &[], Some(outcome), Some(88))
            .replay(true)
            .entry(entry)
            .render(area, &mut buf);
        let s: String = buf.content().iter().map(|c| c.symbol()).collect();
        for text in [
            "Splashdown",
            "88 / 100",
            "195:18:35",
            "4.4 · A11 3.5",
            "6.41 g · A11 6.56 g",
            "ALTITUDE",
            "REPLAY",
        ] {
            assert!(s.contains(text), "{text} in {s}");
        }
        let mut buf = Buffer::empty(area);
        CruiseDebriefView::new(&t, &trace, &[], &[], None, None)
            .entry(Reentry::default())
            .render(area, &mut buf);
        let mut buf = Buffer::empty(area);
        CruiseDebriefView::new(&t, &trace, &[], &[], Some(CruiseOutcome::Lost), Some(0))
            .entry(Reentry::default())
            .render(area, &mut buf);
        let s: String = buf.content().iter().map(|c| c.symbol()).collect();
        assert!(s.contains("Lost"));
    }
}
