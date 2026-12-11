//! [`Timeline`]: timestamped entries, like a mission log.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    widgets::Widget,
};

use super::put;

use crate::{theme::Theme, tone::Tone};

/// One entry of a [`Timeline`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    /// Time stamp, e.g. a mission time `102:38:26`.
    pub time: &'a str,
    /// What happened.
    pub text: &'a str,
    /// Meaning of the entry, which gives its colour.
    pub tone: Tone,
}

/// Entries two rows apart, joined by a vertical line: a dot in the entry's tone, the time, then
/// the text (in the tone unless normal). The last entry has a ringed dot and bold text.
#[derive(Clone, Copy, Debug)]
pub struct Timeline<'a> {
    theme: &'a Theme,
    entries: &'a [Entry<'a>],
}

impl<'a> Timeline<'a> {
    /// A timeline of `entries`, oldest first.
    pub fn new(theme: &'a Theme, entries: &'a [Entry<'a>]) -> Self {
        Self { theme, entries }
    }
}

impl Widget for Timeline<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        let t = self.theme;
        let x = clip.x;
        for (i, entry) in self.entries.iter().enumerate() {
            let Some(y) = u16::try_from(i * 2)
                .ok()
                .and_then(|dy| clip.y.checked_add(dy))
            else {
                break;
            };
            if y >= clip.bottom() {
                break;
            }
            let color = entry.tone.color(t);
            let last = i + 1 == self.entries.len();
            put(
                buf,
                clip,
                x,
                y,
                if last { "◉" } else { "●" },
                Style::new().fg(color),
            );
            put(
                buf,
                clip,
                x.saturating_add(2),
                y,
                entry.time,
                Style::new().fg(t.overlay1),
            );
            let mut style = Style::new().fg(match entry.tone {
                Tone::Normal => t.text,
                _ => color,
            });
            if last {
                style = style.add_modifier(Modifier::BOLD);
            }
            put(buf, clip, x.saturating_add(13), y, entry.text, style);
            if !last {
                put(
                    buf,
                    clip,
                    x,
                    y.saturating_add(1),
                    "│",
                    Style::new().fg(t.surface1),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    const LOG: [Entry<'static>; 3] = [
        Entry {
            time: "102:33:05",
            text: "PDI, P63 braking",
            tone: Tone::Normal,
        },
        Entry {
            time: "102:38:26",
            text: "1202 program alarm",
            tone: Tone::Alarm,
        },
        Entry {
            time: "102:41:32",
            text: "High gate, P64",
            tone: Tone::Good,
        },
    ];

    #[test]
    fn snapshots() {
        snapshot_flavors("timeline", 36, 6, |t, area, buf| {
            Timeline::new(t, &LOG).render(area, buf);
        });
    }

    #[test]
    fn an_empty_timeline_draws_nothing() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 10, 3);
        let mut buf = Buffer::empty(area);
        Timeline::new(&t, &[]).render(area, &mut buf);
        assert_eq!(buf, Buffer::empty(area));
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| Timeline::new(t, &LOG).render(area, buf));
    }
}
