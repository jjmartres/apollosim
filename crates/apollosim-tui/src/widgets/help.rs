//! [`HelpOverlay`]: a centred panel listing key bindings, grouped by context.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget},
};

use crate::{
    theme::Theme,
    widgets::{Panel, mission_select::wrap},
};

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
/// clears what is under it, and is clipped to that area. When it is taller than the area, the
/// sections are laid out in two columns (see [`HelpOverlay::columns_size`]), or three when two
/// are still too tall.
#[derive(Clone, Copy, Debug)]
pub struct HelpOverlay<'a> {
    theme: &'a Theme,
    title: &'a str,
    sections: &'a [Section<'a>],
}

/// A layout in columns: where the sections split, each column's width, the panel's size.
type Columns = (Vec<usize>, Vec<u16>, (u16, u16));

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
        let (content, lines) = self.content();
        // Border plus one cell of padding on each side, one blank line above and below.
        (content.saturating_add(4), lines.saturating_add(4))
    }

    /// Width and height of the text: the widest line, the number of lines.
    fn content(&self) -> (u16, u16) {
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
        (content, u16::try_from(lines).unwrap_or(u16::MAX))
    }

    /// The panel in `n` columns three cells apart, for an area `width` cells wide: each column
    /// at most its share of it, the actions wrapped to fit; the sections split where the tallest
    /// column is the shortest. Returns the splits, the width of each column and the panel's
    /// width and height, border included; `None` with fewer than `n` sections.
    fn layout(&self, width: u16, n: usize) -> Option<Columns> {
        let gaps = 3 * u16::try_from(n.saturating_sub(1)).unwrap_or(u16::MAX);
        let share = width.saturating_sub(4 + gaps) / u16::try_from(n.max(1)).unwrap_or(1);
        let count = self.sections.len();
        let splits: Vec<Vec<usize>> = match n {
            2 => (1..count).map(|k| vec![k]).collect(),
            3 => (1..count)
                .flat_map(|a| (a + 1..count).map(move |b| vec![a, b]))
                .collect(),
            _ => vec![],
        };
        splits
            .into_iter()
            .map(|cuts| {
                let bounds: Vec<usize> =
                    [0].into_iter().chain(cuts.clone()).chain([count]).collect();
                let mut widths = vec![];
                let mut height = 0;
                for pair in bounds.windows(2) {
                    let part = Self {
                        sections: &self.sections[pair[0]..pair[1]],
                        ..*self
                    };
                    let w = part.content().0.min(share);
                    height = height.max(part.wrapped(w).len());
                    widths.push(w);
                }
                let height = u16::try_from(height).unwrap_or(u16::MAX);
                let total = widths.iter().sum::<u16>() + gaps + 4;
                (cuts, widths, (total, height.saturating_add(4)))
            })
            .min_by_key(|(.., (_, h))| *h)
    }

    /// Width and height of the panel in two columns for an area `width` cells wide, border
    /// included; the one-column size with fewer than two sections.
    pub fn columns_size(&self, width: u16) -> (u16, u16) {
        self.layout(width, 2)
            .map_or_else(|| self.size(), |(.., size)| size)
    }

    /// The lines of a column `width` cells wide: the actions wrapped under themselves.
    fn wrapped(&self, width: u16) -> Vec<Line<'a>> {
        let t = self.theme;
        let keys_width = usize::from(self.keys_width());
        let room = usize::from(width).saturating_sub(keys_width + 2).max(1);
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
                for (j, part) in wrap(action, room).into_iter().enumerate() {
                    let keys = if j == 0 { keys } else { "" };
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!("{keys:<keys_width$}  "),
                            Style::new().fg(t.lavender).add_modifier(Modifier::BOLD),
                        ),
                        Span::styled(part, Style::new().fg(t.text)),
                    ]));
                }
            }
        }
        lines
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
        let (mut width, mut height) = self.size();
        // One column if it fits, else two, else three if two are too tall and three shorter.
        let columns = (height > area.height)
            .then(|| {
                let two = self.layout(area.width, 2);
                match (&two, self.layout(area.width, 3)) {
                    (Some((.., (_, h2))), Some(three)) if *h2 > area.height && three.2.1 < *h2 => {
                        Some(three)
                    }
                    _ => two,
                }
            })
            .flatten();
        if let Some((.., size)) = columns {
            (width, height) = size;
        }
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
        match columns {
            Some((cuts, widths, _)) => {
                let count = self.sections.len();
                let bounds: Vec<usize> = [0].into_iter().chain(cuts).chain([count]).collect();
                let mut x = text.x;
                for (k, pair) in bounds.windows(2).enumerate() {
                    let part = Self {
                        sections: &self.sections[pair[0]..pair[1]],
                        ..self
                    };
                    let left = text.right().saturating_sub(x);
                    // The last column takes what is left.
                    let w = if k + 1 == widths.len() {
                        left
                    } else {
                        widths[k].min(left)
                    };
                    let column = Rect {
                        x,
                        width: w,
                        ..text
                    };
                    Paragraph::new(part.wrapped(w.max(1))).render(column, buf);
                    x = x.saturating_add(w + 3).min(text.right());
                }
            }
            None => Paragraph::new(self.lines()).render(text, buf),
        }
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
    fn too_tall_for_the_area_it_takes_two_columns() {
        let t = Theme::default();
        let s = sections();
        let help = HelpOverlay::new(&t, "Help", &s);
        let (w1, h1) = help.size();
        let (w2, h2) = help.columns_size(80);
        assert!(h2 < h1 && w2 > w1, "{w1}×{h1} {w2}×{h2}");
        // Narrow: the actions wrap, each column within half the width.
        let (w3, h3) = help.columns_size(40);
        assert!(w3 <= 40 && h3 > h2, "{w3}×{h3}");
        let area = Rect::new(0, 0, 40, h3);
        let mut buf = Buffer::empty(area);
        help.render(area, &mut buf);
        let narrow = text(&buf);
        assert!(narrow.contains("Time warp"), "{narrow}");
        // Room for one column: one column.
        let area = Rect::new(0, 0, 80, h1);
        let mut buf = Buffer::empty(area);
        help.render(area, &mut buf);
        let one = text(&buf);
        // One row less: two columns, side by side.
        let area = Rect::new(0, 0, 80, h1 - 1);
        let mut buf = Buffer::empty(area);
        help.render(area, &mut buf);
        let two = text(&buf);
        assert_ne!(one, two);
        let row = two
            .lines()
            .find(|l| l.contains("Mission"))
            .expect("the first heading");
        assert!(row.contains("General"), "{two}");
        for text in ["Time warp up", "Quit"] {
            assert!(two.contains(text), "{text}\n{two}");
        }
        // A single section cannot be split.
        let one_section = &s[..1];
        let help = HelpOverlay::new(&t, "Help", one_section);
        assert_eq!(help.columns_size(80), help.size());
    }

    #[test]
    fn too_tall_for_two_columns_it_takes_three() {
        let t = Theme::default();
        let mut s = sections();
        s.push(Section {
            heading: "Optics",
            rows: vec![("e", "Cruise window"), ("y", "Optics mode")],
        });
        let help = HelpOverlay::new(&t, "Help", &s);
        let (_, h2) = help.columns_size(100);
        let area = Rect::new(0, 0, 100, h2 - 1);
        let mut buf = Buffer::empty(area);
        help.render(area, &mut buf);
        let three = text(&buf);
        let row = three
            .lines()
            .find(|l| l.contains("Mission"))
            .expect("the first heading");
        assert!(row.contains("General") && row.contains("Optics"), "{three}");
        for text in ["Time warp up", "Quit", "Optics mode"] {
            assert!(three.contains(text), "{text}\n{three}");
        }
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
