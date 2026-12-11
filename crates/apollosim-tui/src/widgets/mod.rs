//! Reusable, themed widgets drawn from the mock-ups.
//!
//! Every widget implements ratatui's [`Widget`](ratatui::widgets::Widget), takes its colours from
//! a [`Theme`](crate::theme::Theme) and draws only inside the area it is given.
//!
//! | Widget | What it draws |
//! | --- | --- |
//! | [`Panel`] | Rounded frame with an accent dot and a title |
//! | [`Pill`] | Rounded label (Nerd Font caps) |
//! | [`StatusLight`] | DSKY indicator: unlit, lit, lit as a warning |
//! | [`Register`] | Seven-segment digits with faint unlit segments |
//! | [`HalfBlocks`] | Canvas of two square pixels per cell |
//! | [`Gauge`] | Labelled bar with a percentage |
//! | [`Tape`] | Scrolling scale with the current value highlighted |
//! | [`Timeline`] | Timestamped entries with a [`Tone`](crate::tone::Tone) |
//!
//! [`canvas`] holds the pixel helpers the widgets share.
//!
//! # Example
//!
//! A propulsion panel with two gauges and a short log:
//!
//! ```
//! use apollosim_tui::{theme::Theme, tone::Tone, widgets::{Entry, Gauge, Panel, Timeline}};
//! use ratatui::{buffer::Buffer, layout::{Constraint, Layout, Rect}, widgets::Widget};
//!
//! let t = Theme::default();
//! let area = Rect::new(0, 0, 50, 8);
//! let mut buf = Buffer::empty(area);
//!
//! let panel = Panel::new(&t, "PROPULSION").accent(t.peach);
//! let inner = panel.block().inner(area);
//! panel.render(area, &mut buf);
//! let [fuel, oxid, log] = Layout::vertical([Constraint::Length(1), Constraint::Length(2), Constraint::Min(0)])
//!     .areas(inner);
//! Gauge::new(&t, "DPS fuel", 0.21).color(t.green).render(fuel, &mut buf);
//! Gauge::new(&t, "DPS oxidizer", 0.22).color(t.green).render(oxid, &mut buf);
//! let entries = [
//!     Entry { time: "102:38:26", text: "1202 program alarm", tone: Tone::Alarm },
//!     Entry { time: "102:41:32", text: "P64 approach", tone: Tone::Good },
//! ];
//! Timeline::new(&t, &entries).render(log, &mut buf);
//!
//! let screen: String = buf.content().iter().map(|c| c.symbol()).collect();
//! assert!(screen.contains("PROPULSION") && screen.contains("21%") && screen.contains("P64 approach"));
//! ```

pub mod canvas;
mod gauge;
mod light;
mod panel;
mod pill;
mod register;
mod tape;
mod timeline;

pub use canvas::HalfBlocks;
pub use gauge::Gauge;
pub use light::StatusLight;
pub use panel::Panel;
pub use pill::{CAP_L, CAP_R, Pill};
pub use register::Register;
pub use tape::Tape;
pub use timeline::{Entry, Timeline};

use ratatui::{buffer::Buffer, layout::Rect, style::Style};

/// Writes `text` at (`x`, `y`) without going past `clip`; nothing is written outside it.
fn put(buf: &mut Buffer, clip: Rect, x: u16, y: u16, text: &str, style: Style) {
    if y < clip.y || y >= clip.bottom() || x < clip.x || x >= clip.right() {
        return;
    }
    buf.set_stringn(x, y, text, usize::from(clip.right() - x), style);
}

#[cfg(test)]
pub(crate) mod test_support {
    //! Helpers shared by the widget tests.

    use ratatui::{
        buffer::Buffer,
        layout::Rect,
        style::{Color, Style},
    };

    use crate::theme::{Flavor, Theme};

    /// Renders with `draw` into a `width`×`height` buffer on the theme's base colour, in each
    /// flavor, and checks the result against the reviewed snapshot `<name>@<flavor>`.
    pub fn snapshot_flavors(
        name: &str,
        width: u16,
        height: u16,
        draw: impl Fn(&Theme, Rect, &mut Buffer),
    ) {
        for flavor in Flavor::ALL {
            let t = Theme::new(flavor);
            let area = Rect::new(0, 0, width, height);
            let mut buf = Buffer::empty(area);
            buf.set_style(area, Style::new().bg(t.base).fg(t.text));
            draw(&t, area, &mut buf);
            insta::assert_snapshot!(format!("{name}@{}", flavor.slug()), format!("{buf:?}"));
        }
    }

    /// Renders with `draw` into every area from 0×0 to 20×6, placed inside a larger buffer
    /// filled with a marker, and checks that nothing outside the area changed (and no panic).
    pub fn stays_inside(draw: impl Fn(&Theme, Rect, &mut Buffer)) {
        let t = Theme::default();
        let full = Rect::new(0, 0, 30, 10);
        let marker = Style::new().fg(Color::Indexed(1)).bg(Color::Indexed(2));
        for w in 0..=20 {
            for h in 0..=6 {
                let mut buf = Buffer::empty(full);
                for y in 0..full.height {
                    for x in 0..full.width {
                        buf[(x, y)].set_symbol("·").set_style(marker);
                    }
                }
                let area = Rect::new(3, 2, w, h);
                draw(&t, area, &mut buf);
                for y in 0..full.height {
                    for x in 0..full.width {
                        if area.contains((x, y).into()) {
                            continue;
                        }
                        let cell = &buf[(x, y)];
                        assert!(
                            cell.symbol() == "·"
                                && cell.fg == Color::Indexed(1)
                                && cell.bg == Color::Indexed(2),
                            "cell ({x}, {y}) changed for area {w}×{h}"
                        );
                    }
                }
            }
        }
    }
}
