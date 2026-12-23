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

/// Column of an entry's text, after the dot and the time.
const TEXT: u16 = 13;

impl Widget for Timeline<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        let t = self.theme;
        let x = clip.x;
        let lines: Vec<Vec<String>> = self
            .entries
            .iter()
            .map(|e| wrap(e.text, usize::from(clip.width.saturating_sub(TEXT))))
            .collect();
        let first = newest_that_fit(&lines, usize::from(clip.height));
        let mut y = clip.y;
        for (i, (entry, text)) in self.entries.iter().zip(&lines).enumerate().skip(first) {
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
            let connector = Style::new().fg(t.surface1);
            for (k, line) in text.iter().enumerate() {
                let row = y.saturating_add(u16::try_from(k).unwrap_or(u16::MAX));
                if row >= clip.bottom() {
                    break;
                }
                if k > 0 && !last {
                    put(buf, clip, x, row, "│", connector);
                }
                put(buf, clip, x.saturating_add(TEXT), row, line, style);
            }
            let rows = u16::try_from(text.len()).unwrap_or(u16::MAX);
            if !last {
                put(buf, clip, x, y.saturating_add(rows), "│", connector);
            }
            y = y.saturating_add(rows).saturating_add(1);
        }
    }
}

/// `text` broken into lines of at most `width` characters, at spaces where it can (a word longer
/// than a line is split). Always at least one line; a zero width keeps the text whole.
fn wrap(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_owned()];
    }
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut len = 0;
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        let mut chars: Vec<char> = word.chars().collect();
        let fits = if len == 0 {
            chars.len()
        } else {
            len + 1 + chars.len()
        };
        if fits <= width {
            if len > 0 {
                line.push(' ');
                len += 1;
            }
            line.extend(&chars);
            len += chars.len();
            continue;
        }
        if len > 0 {
            lines.push(std::mem::take(&mut line));
        }
        while chars.len() > width {
            lines.push(chars.drain(..width).collect());
        }
        len = chars.len();
        line.extend(chars);
    }
    if len > 0 || lines.is_empty() {
        lines.push(line);
    }
    lines
}

/// The index of the oldest entry shown: the newest entries whose lines, one row apart, fit in
/// `height` rows; the newest alone when even it does not fit.
fn newest_that_fit(lines: &[Vec<String>], height: usize) -> usize {
    let mut used = 0;
    let mut first = lines.len();
    for (i, entry) in lines.iter().enumerate().rev() {
        let need = entry.len() + usize::from(first < lines.len());
        if first < lines.len() && used + need > height {
            break;
        }
        used += need;
        first = i;
    }
    first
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

    fn screen(entries: &[Entry<'_>], width: u16, height: u16) -> Vec<String> {
        let t = Theme::default();
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        Timeline::new(&t, entries).render(area, &mut buf);
        (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buf[(x, y)].symbol())
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect()
    }

    const CALL: &str = "CAPCOM: Apollo 11, this is Houston. Slightly less than one minute to \
                        ignition and everything is Go.";

    #[test]
    fn a_long_entry_wraps_under_its_text() {
        let entries = [Entry {
            time: "002:43:18",
            text: CALL,
            tone: Tone::Info,
        }];
        let rows = screen(&entries, 40, 6);
        assert!(
            rows[0].starts_with("◉ 002:43:18  CAPCOM: Apollo 11,"),
            "{rows:?}"
        );
        let text: Vec<&str> = rows
            .iter()
            .filter(|r| !r.is_empty())
            .map(|r| {
                assert!(r.chars().count() <= 40);
                r.chars().skip(13).collect::<String>().leak() as &str
            })
            .collect();
        assert!(rows[1].starts_with("             "), "{rows:?}");
        assert_eq!(text.join(" "), CALL);
    }

    #[test]
    fn the_newest_entries_that_fit_are_shown_whole() {
        let entries = [
            Entry {
                time: "002:40:00",
                text: "old",
                tone: Tone::Normal,
            },
            Entry {
                time: "002:41:00",
                text: "older but recent",
                tone: Tone::Normal,
            },
            Entry {
                time: "002:43:18",
                text: CALL,
                tone: Tone::Info,
            },
        ];
        // The call takes 4 rows at width 40, the entry before it 1 and a connector row.
        let rows = screen(&entries, 40, 6);
        assert!(rows[0].contains("older but recent"), "{rows:?}");
        assert!(!rows.iter().any(|r| r.contains("002:40:00")), "{rows:?}");
        assert!(rows.iter().any(|r| r.ends_with("Go.")), "{rows:?}");
    }

    #[test]
    fn a_too_small_area_shows_the_newest_entry_first_lines() {
        let entries = [
            Entry {
                time: "002:40:00",
                text: "old",
                tone: Tone::Normal,
            },
            Entry {
                time: "002:43:18",
                text: CALL,
                tone: Tone::Info,
            },
        ];
        let rows = screen(&entries, 40, 2);
        assert!(rows[0].starts_with("◉ 002:43:18  CAPCOM"), "{rows:?}");
    }

    #[test]
    fn wrap_splits_a_word_longer_than_the_line() {
        assert_eq!(wrap("abcdefgh ij", 3), ["abc", "def", "gh", "ij"]);
        assert_eq!(wrap("", 5), [""]);
        assert_eq!(wrap("whole text", 0), ["whole text"]);
        assert_eq!(wrap("a b c", 3), ["a b", "c"]);
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| Timeline::new(t, &LOG).render(area, buf));
    }
}
