//! [`ReferencePanel`]: the verb/noun cheat sheet, drawn from a computer's own tables and filtered
//! by what the player types.

use apollosim_agc::reference::{Noun, Reference};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget},
};

use crate::{theme::Theme, widgets::Panel};

/// The cheat sheet: a filter line, then the verbs, nouns (one line per register: format, unit,
/// name) and programs that match, scrolled by an offset.
///
/// It fills the area it is given and clears what is under it.
#[derive(Clone, Copy, Debug)]
pub struct ReferencePanel<'a> {
    theme: &'a Theme,
    reference: &'a Reference,
    query: &'a str,
    offset: usize,
}

/// One entry and the text the filter searches.
struct Entry {
    lines: Vec<Line<'static>>,
    haystack: String,
}

impl<'a> ReferencePanel<'a> {
    /// The sheet for `reference`, unfiltered and at the top.
    pub fn new(theme: &'a Theme, reference: &'a Reference) -> Self {
        Self {
            theme,
            reference,
            query: "",
            offset: 0,
        }
    }

    /// Keeps only the entries whose code, name, components or formats contain `query`, ignoring
    /// case.
    #[must_use]
    pub fn query(mut self, query: &'a str) -> Self {
        self.query = query;
        self
    }

    /// Scrolls the list down by `offset` lines (clamped when drawn, see [`Self::max_offset`]).
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = offset;
        self
    }

    /// The largest useful offset when drawn in `area`: the list's last line at the bottom.
    pub fn max_offset(&self, area: Rect) -> usize {
        self.lines()
            .len()
            .saturating_sub(usize::from(self.list(area).height))
    }

    /// Where the list goes in a panel drawn in `area`: inside the border, below the filter line
    /// and a blank line, with one cell of padding on each side.
    fn list(&self, area: Rect) -> Rect {
        let inner = Panel::new(self.theme, "").block().inner(area);
        Rect {
            x: inner.x.saturating_add(1),
            y: inner.y.saturating_add(2),
            width: inner.width.saturating_sub(2),
            height: inner.height.saturating_sub(2),
        }
        .intersection(inner)
    }

    /// Every line of the filtered list.
    fn lines(&self) -> Vec<Line<'static>> {
        if self.reference.is_empty() {
            return vec![Line::from("No reference for this computer")];
        }
        let t = self.theme;
        let code = Style::new().fg(t.lavender).add_modifier(Modifier::BOLD);
        let entry = |c: String, name: &str| {
            let haystack = format!("{c} {name}");
            Entry {
                lines: vec![Line::from(vec![
                    Span::styled(format!("{c}  "), code),
                    Span::styled(name.to_owned(), Style::new().fg(t.text)),
                ])],
                haystack,
            }
        };
        let noun = |n: &Noun| {
            let mut e = entry(format!("N{:02}", n.number), n.name);
            for (r, c) in (1..).zip(n.components) {
                let format = format!("{:<6} {:<5}", c.format.layout(), c.format.unit());
                e.haystack.push_str(&format!(" {} {format}", c.name));
                e.lines.push(Line::from(vec![
                    Span::styled(format!("     R{r} "), Style::new().fg(t.overlay1)),
                    Span::styled(format, Style::new().fg(t.sapphire)),
                    Span::styled(format!("  {}", c.name), Style::new().fg(t.subtext1)),
                ]));
            }
            e
        };
        let sections = [
            (
                "VERBS",
                self.reference
                    .verbs
                    .iter()
                    .map(|v| entry(format!("V{:02}", v.number), v.name))
                    .collect::<Vec<_>>(),
            ),
            ("NOUNS", self.reference.nouns.iter().map(noun).collect()),
            (
                "PROGRAMS",
                self.reference
                    .programs
                    .iter()
                    .map(|p| entry(format!("P{:02}", p.number), p.name))
                    .collect(),
            ),
        ];
        let query = self.query.to_lowercase();
        let mut lines = vec![];
        for (heading, entries) in sections {
            let kept: Vec<_> = entries
                .into_iter()
                .filter(|e| e.haystack.to_lowercase().contains(&query))
                .collect();
            if kept.is_empty() {
                continue;
            }
            if !lines.is_empty() {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled(
                heading,
                Style::new().fg(t.mauve).add_modifier(Modifier::BOLD),
            )));
            lines.extend(kept.into_iter().flat_map(|e| e.lines));
        }
        if lines.is_empty() {
            lines.push(Line::from(format!("No match for \"{}\"", self.query)).fg(t.peach));
        }
        lines
    }
}

impl Widget for ReferencePanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        Clear.render(area, buf);
        let t = self.theme;
        let panel = Panel::new(t, "Verbs · nouns · programs")
            .accent(t.mauve)
            .focused(true);
        let inner = panel.block().inner(area);
        panel.render(area, buf);
        let filter = Line::from(vec![
            Span::styled(
                "/ ",
                Style::new().fg(t.lavender).add_modifier(Modifier::BOLD),
            ),
            Span::styled(self.query.to_owned(), Style::new().fg(t.text)),
            Span::styled("▏", Style::new().fg(t.rosewater)),
        ]);
        let filter_area = Rect {
            x: inner.x.saturating_add(1),
            width: inner.width.saturating_sub(2),
            height: inner.height.min(1),
            ..inner
        }
        .intersection(inner);
        Paragraph::new(filter).render(filter_area, buf);
        let offset = self.offset.min(self.max_offset(area));
        let lines: Vec<_> = self.lines().into_iter().skip(offset).collect();
        Paragraph::new(lines).render(self.list(area), buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};
    use apollosim_agc::{Agc, simplified::Lgc};

    fn lgc() -> Reference {
        Lgc::new().reference()
    }

    /// The panel's text, row by row, drawn in `w`×`h`.
    fn text(reference: &Reference, query: &str, offset: usize, (w, h): (u16, u16)) -> Vec<String> {
        let t = Theme::default();
        let area = Rect::new(0, 0, w, h);
        let mut buf = Buffer::empty(area);
        ReferencePanel::new(&t, reference)
            .query(query)
            .offset(offset)
            .render(area, &mut buf);
        (0..h)
            .map(|y| (0..w).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect()
    }

    fn joined(rows: &[String]) -> String {
        rows.join("\n")
    }

    #[test]
    fn it_lists_verbs_nouns_with_formats_and_programs() {
        let r = lgc();
        let all = joined(&text(&r, "", 0, (70, 400)));
        for part in [
            "Verbs · nouns · programs",
            "VERBS",
            "V16  MONITOR DECIMAL",
            "V37  CHANGE MAJOR MODE",
            "NOUNS",
            "N36  TIME OF AGC CLOCK",
            "R1 00XXX  h      HOURS",
            "R2 000XX  min    MINUTES",
            "R3 0XX.XX s      SECONDS",
            "R1 XXXX.X ft/s   HORIZONTAL VELOCITY",
            "PROGRAMS",
            "P00  LGC IDLING",
        ] {
            assert!(all.contains(part), "{part}\n{all}");
        }
        // Every verb, noun and program of the table is there.
        for v in r.verbs {
            assert!(all.contains(&format!("V{:02}  {}", v.number, v.name)));
        }
        for n in r.nouns {
            assert!(
                all.contains(&format!("N{:02}  {}", n.number, n.name)),
                "N{:02}  {}",
                n.number,
                n.name
            );
        }
    }

    #[test]
    fn typing_filters_on_codes_names_and_formats() {
        let r = lgc();
        let clock = joined(&text(&r, "clock", 0, (50, 40)));
        assert!(
            clock.contains("N36") && clock.contains("SECONDS"),
            "{clock}"
        );
        assert!(!clock.contains("V16") && !clock.contains("VERBS") && !clock.contains("P00"));
        let v3 = joined(&text(&r, "V3", 0, (50, 40)));
        for v in 32..=37 {
            assert!(v3.contains(&format!("V{v}")), "{v3}");
        }
        assert!(!v3.contains("V16") && !v3.contains("NOUNS"));
        // A format or a unit finds the nouns that use it.
        let nmi = joined(&text(&r, "nmi", 0, (50, 40)));
        assert!(nmi.contains("N68") && !nmi.contains("N60"), "{nmi}");
        assert!(text(&r, "clock", 0, (50, 40))[1].contains("/ clock▏"));
        let none = joined(&text(&r, "zzz", 0, (50, 10)));
        assert!(none.contains("No match for \"zzz\""), "{none}");
    }

    #[test]
    fn a_computer_without_tables_says_so() {
        let all = joined(&text(&Reference::EMPTY, "", 0, (50, 10)));
        assert!(all.contains("No reference for this computer"), "{all}");
    }

    #[test]
    fn scrolling_stops_at_the_end() {
        let r = lgc();
        let t = Theme::default();
        let area = Rect::new(0, 0, 50, 20);
        let panel = ReferencePanel::new(&t, &r);
        let max = panel.max_offset(area);
        let total = panel.lines().len();
        // Border (2), filter line and blank line (2): 16 list rows.
        assert_eq!(max, total - 16);
        assert_eq!(
            text(&r, "", max, (50, 20)),
            text(&r, "", max + 50, (50, 20))
        );
        assert_ne!(text(&r, "", 0, (50, 20)), text(&r, "", 1, (50, 20)));
        assert!(text(&r, "", 1, (50, 20))[3].contains("V01"));
        assert_eq!(panel.query("clock").max_offset(Rect::new(0, 0, 50, 40)), 0);
    }

    #[test]
    fn it_stays_inside_its_area_and_matches_its_snapshots() {
        let r = lgc();
        stays_inside(|t, area, buf| ReferencePanel::new(t, &r).render(area, buf));
        snapshot_flavors("reference_panel", 50, 14, |t, area, buf| {
            ReferencePanel::new(t, &r).query("n36").render(area, buf);
        });
    }
}
