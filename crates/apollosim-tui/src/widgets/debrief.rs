//! [`DebriefView`]: the debrief of a flight (APS-73): three charts of the flight against its
//! mission's profile (altitude, altitude rate, descent propellant) and a summary with the score.
//! An ascent (APS-102) is charted against its own profile, with the ascent propellant, and its
//! summary gives the insertion and the orbit.

use apollosim_sim::{
    debrief::Debrief, mission::Mission, scenario::Sample, time::SimClock, touchdown::Outcome,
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
}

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
    }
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
        let profile = match self.mission.ascent().filter(|_| self.ascent) {
            Some(a) => a.profile,
            None => self.mission.descent().profile,
        };
        let (reference_altitude, reference_rate) = (profile.altitude, profile.rate);
        let first = self
            .trace
            .first()
            .map_or(reference_altitude[0].0, |s| s.get);
        let last = self
            .trace
            .last()
            .map_or(first, |s| s.get)
            .max(reference_altitude[reference_altitude.len() - 1].0);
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
                "ALTITUDE · ft",
                &altitude,
                reference_altitude,
                range(&altitude, reference_altitude, [0.0, 1_000.0]),
                t.sapphire,
            ),
            (
                "ALTITUDE RATE · ft/s",
                &rate,
                reference_rate,
                range(&rate, reference_rate, [-10.0, 10.0]),
                t.lavender,
            ),
            (
                if self.ascent {
                    "ASCENT PROPELLANT · %"
                } else {
                    "DESCENT PROPELLANT · %"
                },
                &fuel,
                self.fuel,
                [0.0, 100.0],
                t.peach,
            ),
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
            Some(Outcome::Nominal | Outcome::Orbit) => (outcome_name(d.outcome), t.green),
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
                Mission::Apollo11 if self.ascent => "   SRC-08, SRC-38",
                Mission::Apollo11 => "   SRC-06, SRC-08",
                Mission::Apollo12 => "   SRC-32, SRC-33",
                Mission::Apollo14 => "   SRC-35, SRC-36",
            },
            Style::new().fg(t.subtext0),
        );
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
}
