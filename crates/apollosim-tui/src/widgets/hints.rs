//! [`KeyHints`]: a one-row bar of `key label` entries that drops whole entries when too narrow.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    widgets::Widget,
};

use crate::{theme::Theme, widgets::put};

/// One footer entry, e.g. `q` `quit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hint<'a> {
    /// The key, drawn in bold.
    pub key: &'a str,
    /// What it does, in one or two words.
    pub label: &'a str,
    /// Entries with a higher priority are kept longer when the row is too narrow.
    pub priority: u8,
}

/// Space between two entries.
const GAP: u16 = 3;

impl Hint<'_> {
    fn width(&self) -> u16 {
        u16::try_from(self.key.chars().count() + 1 + self.label.chars().count()).unwrap_or(u16::MAX)
    }
}

/// The footer bar: entries in order, after one space, three spaces apart.
///
/// When they do not fit, the lowest-priority entry is dropped (the rightmost among equals) until
/// they do: an entry is never cut.
#[derive(Clone, Copy, Debug)]
pub struct KeyHints<'a> {
    theme: &'a Theme,
    hints: &'a [Hint<'a>],
}

impl<'a> KeyHints<'a> {
    /// The bar showing `hints`.
    pub fn new(theme: &'a Theme, hints: &'a [Hint<'a>]) -> Self {
        Self { theme, hints }
    }

    /// The entries shown in `width` cells, in order.
    pub fn fitting(&self, width: u16) -> Vec<Hint<'a>> {
        let mut shown = self.hints.to_vec();
        let total = |shown: &[Hint<'_>]| {
            shown.iter().map(|h| u32::from(h.width())).sum::<u32>()
                + u32::from(GAP) * u32::try_from(shown.len().saturating_sub(1)).unwrap_or(0)
                + 1
        };
        while !shown.is_empty() && total(&shown) > u32::from(width) {
            let lowest = shown.iter().map(|h| h.priority).min().unwrap_or(0);
            let index = shown
                .iter()
                .rposition(|h| h.priority == lowest)
                .unwrap_or(0);
            shown.remove(index);
        }
        shown
    }
}

impl Widget for KeyHints<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.height == 0 {
            return;
        }
        let t = self.theme;
        let mut x = area.x + 1;
        for hint in self.fitting(area.width) {
            put(
                buf,
                area,
                x,
                area.y,
                hint.key,
                Style::new().fg(t.lavender).add_modifier(Modifier::BOLD),
            );
            let key = u16::try_from(hint.key.chars().count()).unwrap_or(u16::MAX);
            put(
                buf,
                area,
                x.saturating_add(key),
                area.y,
                &format!(" {}", hint.label),
                Style::new().fg(t.subtext0),
            );
            x = x.saturating_add(hint.width() + GAP);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    const HINTS: [Hint<'static>; 4] = [
        Hint {
            key: "space",
            label: "pause",
            priority: 3,
        },
        Hint {
            key: "tab",
            label: "view",
            priority: 2,
        },
        Hint {
            key: "?",
            label: "help",
            priority: 9,
        },
        Hint {
            key: "q",
            label: "quit",
            priority: 8,
        },
    ];

    fn row(width: u16) -> String {
        let t = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, width, 1));
        KeyHints::new(&t, &HINTS).render(buf.area, &mut buf);
        (0..width).map(|x| buf[(x, 0)].symbol()).collect()
    }

    #[test]
    fn everything_fits_exactly() {
        // 1 + 11 + 3 + 8 + 3 + 6 + 3 + 6 = 41.
        assert_eq!(row(41), " space pause   tab view   ? help   q quit");
    }

    #[test]
    fn lowest_priority_goes_first() {
        assert_eq!(row(40).trim_end(), " space pause   ? help   q quit");
        assert_eq!(row(30).trim_end(), " space pause   ? help   q quit");
        assert_eq!(row(29).trim_end(), " ? help   q quit");
        assert_eq!(row(16).trim_end(), " ? help   q quit");
        assert_eq!(row(15).trim_end(), " ? help");
        assert_eq!(row(7).trim_end(), " ? help");
        assert_eq!(row(6).trim_end(), "");
    }

    #[test]
    fn ties_drop_from_the_right() {
        let t = Theme::default();
        let hints = [
            Hint {
                key: "a",
                label: "one",
                priority: 1,
            },
            Hint {
                key: "b",
                label: "two",
                priority: 1,
            },
        ];
        let shown = KeyHints::new(&t, &hints).fitting(8);
        assert_eq!(shown, vec![hints[0]]);
    }

    #[test]
    fn never_a_partial_entry() {
        let t = Theme::default();
        let words = ["space pause", "tab view", "? help", "q quit"];
        for width in 0..=200 {
            let text = row(width);
            let shown = KeyHints::new(&t, &HINTS).fitting(width);
            let joined = shown
                .iter()
                .map(|h| format!("{} {}", h.key, h.label))
                .collect::<Vec<_>>()
                .join("   ");
            let expected = if shown.is_empty() {
                String::new()
            } else {
                format!(" {joined}")
            };
            assert_eq!(text.trim_end(), expected, "width {width}");
            for part in text.split("   ").map(str::trim).filter(|p| !p.is_empty()) {
                assert!(words.contains(&part), "{part:?} at width {width}");
            }
        }
    }

    #[test]
    fn snapshots() {
        snapshot_flavors("key_hints", 44, 1, |t, area, buf| {
            KeyHints::new(t, &HINTS).render(area, buf);
        });
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| KeyHints::new(t, &HINTS).render(area, buf));
    }
}
