//! [`HelpOverlay`]: a centred panel listing key bindings, grouped by context.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget},
};

use crate::{theme::Theme, widgets::Panel};

/// A group of bindings under a heading: rows of (keys, action).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section<'a> {
    /// The context, e.g. "Mission".
    pub heading: &'a str,
    /// Keys as shown (e.g. `q or Esc`) and what they do.
    pub rows: Vec<(&'a str, &'a str)>,
}

/// The help panel: headings in the accent colour, keys in bold, actions plain.
///
/// It takes the size of its content (see [`HelpOverlay::size`]), centred in the area it is given,
/// clears what is under it, and is clipped to that area.
#[derive(Clone, Copy, Debug)]
pub struct HelpOverlay<'a> {
    theme: &'a Theme,
    title: &'a str,
    sections: &'a [Section<'a>],
}

/// Width of a string in cells, saturating.
fn cells(text: &str) -> u16 {
    u16::try_from(text.chars().count()).unwrap_or(u16::MAX)
}

impl<'a> HelpOverlay<'a> {
    /// The overlay titled `title`, listing `sections` in order.
    pub fn new(theme: &'a Theme, title: &'a str, sections: &'a [Section<'a>]) -> Self {
        Self {
            theme,
            title,
            sections,
        }
    }

    /// Width of the keys column: the longest keys.
    fn keys_width(&self) -> u16 {
        self.rows().map(|(keys, _)| cells(keys)).max().unwrap_or(0)
    }

    fn rows(&self) -> impl Iterator<Item = &(&'a str, &'a str)> {
        self.sections.iter().flat_map(|s| &s.rows)
    }

    /// Width and height of the whole panel, border included.
    pub fn size(&self) -> (u16, u16) {
        let keys = self.keys_width();
        let content = self
            .rows()
            .map(|(_, action)| keys + 2 + cells(action))
            .chain(self.sections.iter().map(|s| cells(s.heading)))
            .chain([cells(self.title) + 3])
            .max()
            .unwrap_or(0);
        let lines = self
            .sections
            .iter()
            .map(|s| 1 + s.rows.len())
            .sum::<usize>()
            + self.sections.len().saturating_sub(1);
        let lines = u16::try_from(lines).unwrap_or(u16::MAX);
        // Border plus one cell of padding on each side, one blank line above and below.
        (content.saturating_add(4), lines.saturating_add(4))
    }

    fn lines(&self) -> Vec<Line<'a>> {
        let t = self.theme;
        let keys_width = usize::from(self.keys_width());
        let mut lines = vec![];
        for (i, section) in self.sections.iter().enumerate() {
            if i > 0 {
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled(
                section.heading,
                Style::new().fg(t.mauve).add_modifier(Modifier::BOLD),
            )));
            for &(keys, action) in &section.rows {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{keys:<keys_width$}  "),
                        Style::new().fg(t.lavender).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(action, Style::new().fg(t.text)),
                ]));
            }
        }
        lines
    }
}

impl Widget for HelpOverlay<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let (width, height) = self.size();
        let (width, height) = (width.min(area.width), height.min(area.height));
        let panel_area = Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        );
        Clear.render(panel_area, buf);
        let panel = Panel::new(self.theme, self.title)
            .accent(self.theme.mauve)
            .focused(true);
        let inner = panel.block().inner(panel_area);
        panel.render(panel_area, buf);
        let text = Rect {
            x: inner.x.saturating_add(1),
            y: inner.y.saturating_add(1),
            width: inner.width.saturating_sub(2),
            height: inner.height.saturating_sub(1),
        }
        .intersection(inner);
        Paragraph::new(self.lines()).render(text, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    fn sections() -> Vec<Section<'static>> {
        vec![
            Section {
                heading: "Mission",
                rows: vec![
                    ("space", "Pause or resume the mission clock"),
                    ("+ or =", "Time warp up"),
                ],
            },
            Section {
                heading: "General",
                rows: vec![("?", "Show or hide this help"), ("q or Esc", "Quit")],
            },
        ]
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
    fn size_fits_the_content() {
        let s = sections();
        let t = Theme::default();
        // keys column 8, two spaces, longest action 33; four for border and padding.
        // Lines: 2 headings, 4 rows, 1 blank; four for border and blank lines.
        assert_eq!(
            HelpOverlay::new(&t, "Help", &s).size(),
            (8 + 2 + 33 + 4, 7 + 4)
        );
        assert_eq!(HelpOverlay::new(&t, "Help", &[]).size(), (11, 4));
    }

    #[test]
    fn shows_headings_keys_and_actions_centred() {
        let s = sections();
        let t = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 80, 20));
        HelpOverlay::new(&t, "Help", &s).render(buf.area, &mut buf);
        let screen = text(&buf);
        for part in [
            "◆ Help",
            "Mission",
            "General",
            "q or Esc  Quit",
            "space     Pause",
        ] {
            assert!(screen.contains(part), "{part}\n{screen}");
        }
        // 47×11 centred in 80×20: from column 16, row 4.
        assert_eq!(buf[(16, 4)].symbol(), "╭");
        assert_eq!(buf[(62, 14)].symbol(), "╯");
        assert_eq!(buf[(15, 4)].symbol(), " ");
        // Keys bold, actions not.
        let (x, y) = (18, 7); // "s" of "space"
        assert_eq!(buf[(x, y)].symbol(), "s");
        assert!(buf[(x, y)].modifier.contains(Modifier::BOLD));
        assert!(!buf[(x + 10, y)].modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn clears_what_is_under_it() {
        let s = sections();
        let t = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 80, 20));
        for y in 0..20 {
            for x in 0..80 {
                buf[(x, y)].set_symbol("x");
            }
        }
        HelpOverlay::new(&t, "Help", &s).render(buf.area, &mut buf);
        assert_eq!(buf[(30, 13)].symbol(), " ");
        assert_eq!(buf[(5, 5)].symbol(), "x");
    }

    #[test]
    fn snapshots() {
        let s = sections();
        snapshot_flavors("help_overlay", 52, 13, |t, area, buf| {
            HelpOverlay::new(t, "Help", &s).render(area, buf);
        });
    }

    #[test]
    fn stays_inside_its_area() {
        let s = sections();
        stays_inside(|t, area, buf| HelpOverlay::new(t, "Help", &s).render(area, buf));
    }
}
