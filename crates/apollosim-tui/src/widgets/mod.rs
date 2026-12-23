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
//! | [`Pixels`] | Raster drawn as half-block pixels, 2×2 samples a pixel |
//! | [`TerrainView`] | The lunar surface seen from the LM, into a [`Pixels`] raster |
//! | [`CommanderWindow`] | The commander's forward window: terrain, cabin, LPD scale, site marker |
//! | [`CrossPointer`] | The X-pointer indicator: forward and lateral velocity, HI/LO MULT scales, MODE SEL source |
//! | [`Fdai`] | The flight director attitude indicator: ball, rate and error needles, read-outs |
//! | [`Gauge`] | Labelled bar with a percentage |
//! | [`PropulsionPanel`] | DPS fuel/oxidizer of the selected tank set (APS propellant in the ascent), thrust CMD/ENG, RCS A/B, DES QTY light; [`log_lines`] for the event log |
//! | [`Tape`] | Scrolling scale with the current value highlighted |
//! | [`TapeMeter`] | The ALT and ALT RATE indicators: moving tapes, MODE SEL source, read-outs |
//! | [`CruiseMap`] | The translunar trajectory: the Earth, the Moon, the path flown, into a [`Pixels`] raster |
//! | [`LunarMap`] | The orbit about the Moon (APS-122): the Moon to scale, the path flown, the Earth's side |
//! | [`AotView`] | The LM's alignment optical telescope on the surface (APS-124): the detent's field, its stars, the cursor and spiral, the counters |
//! | [`OpticsView`] | The CM telescope or sextant: stars with their codes, the Earth, the Moon, the Sun, the reticle, the optics angles |
//! | [`CruisePanel`] | The SPS and SM RCS propellant, the engine, the EMS ΔV counter, the distances |
//! | [`NextLine`] | The next expected action after a NEXT, FIX or DONE badge |
//! | [`Timeline`] | Timestamped entries with a [`Tone`](crate::tone::Tone) |
//! | [`ReferencePanel`] | The verb/noun cheat sheet of a computer, filtered |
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

mod aot;
pub mod canvas;
mod cross_pointer;
mod cruise;
mod debrief;
mod debugger;
mod dsky;
mod fdai;
mod gauge;
mod help;
mod hints;
mod light;
mod mission_select;
mod next;
mod optics_view;
mod panel;
mod pill;
mod propulsion;
mod reentry;
mod reference;
mod register;
mod tape;
mod tape_meter;
mod terrain_view;
mod timeline;
pub mod window;

pub use aot::{AotScene, AotView};
pub use canvas::{HalfBlocks, Pixels};
pub use cross_pointer::{CrossPointer, CrossPointerReading, PointerScale, pointer_deflection};
pub use cruise::{
    BoostPanel, BoostReading, CruiseMap, CruisePanel, CruiseReading, CruiseScene, LunarMap,
    LunarScene,
};
pub use debrief::{CruiseDebriefView, DebriefView, outcome_name};
pub use debugger::DebuggerPanel;
pub use dsky::{DSKY_COMPACT, DSKY_FULL, Dsky, blink_on, key_at};
pub use fdai::{
    Fdai, FdaiReading, RateScale, error_deflection, rate_deflection, readouts, stable_to_body,
};
pub use gauge::Gauge;
pub use help::{HelpOverlay, Section};
pub use hints::{Hint, KeyHints};
pub use light::StatusLight;
pub use mission_select::{
    ART_FROM, ART_WIDTH, ArtCache, COMING_SOON, Choice, MissionSelect, TALL_FROM,
};
pub use next::NextLine;
pub use optics_view::{OpticsScene, OpticsView};
pub use panel::Panel;
pub use pill::{CAP_L, CAP_R, PLAIN_CAP_L, PLAIN_CAP_R, Pill};
pub use propulsion::{
    LogLine, PropulsionPanel, PropulsionReading, QuantityMonitor, ascent_log_lines,
    cruise_log_lines, log_lines,
};
pub use reentry::{EntryMap, EntryPanel, EntryReading, EntryScene};
pub use reference::ReferencePanel;
pub use register::Register;
pub use tape::Tape;
pub use tape_meter::{
    ALTITUDE_LIMIT, Graduation, ModeSelect, RATE_LIMIT, TapeMeter, TapeReading,
    altitude_graduation, rate_graduation,
};
pub use terrain_view::{Camera, FIELD_OF_VIEW, TerrainView, direction};
pub use timeline::{Entry, Timeline};
pub use window::CommanderWindow;

use ratatui::{buffer::Buffer, layout::Rect, style::Style};

/// Writes `text` at (`x`, `y`) without going past `clip`; nothing is written outside it.
fn put(buf: &mut Buffer, clip: Rect, x: u16, y: u16, text: &str, style: Style) {
    if y < clip.y || y >= clip.bottom() || x < clip.x || x >= clip.right() {
        return;
    }
    buf.set_stringn(x, y, text, usize::from(clip.right() - x), style);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{theme::Theme, tone::Tone};
    use ratatui::widgets::Widget;

    /// Draws one of every widget with `t`.
    fn every_widget(t: &Theme) -> Buffer {
        let mut buf = Buffer::empty(Rect::new(0, 0, 60, 24));
        let entries = [Entry {
            time: "102:38:26",
            text: "1202",
            tone: Tone::Alarm,
        }];
        Panel::new(t, "P")
            .focused(true)
            .render(Rect::new(0, 0, 60, 24), &mut buf);
        Pill::new(t, "PILL").render(Rect::new(1, 1, 10, 1), &mut buf);
        StatusLight::new(t, "PROG")
            .lit(true)
            .render(Rect::new(1, 2, 13, 1), &mut buf);
        Register::new(t, "+12345").render(Rect::new(1, 3, 30, 3), &mut buf);
        Gauge::new(t, "FUEL", 0.5).render(Rect::new(1, 7, 40, 1), &mut buf);
        Tape::new(t, 500, 100, "ft").render(Rect::new(1, 8, 15, 7), &mut buf);
        Timeline::new(t, &entries).render(Rect::new(20, 8, 30, 4), &mut buf);
        HalfBlocks::new(t, |t: &Theme, _, _| t.blue).render(Rect::new(1, 16, 10, 4), &mut buf);
        buf
    }

    #[test]
    fn plain_glyphs_leave_no_private_use_character() {
        let private = |buf: &Buffer| {
            buf.content()
                .iter()
                .flat_map(|c| c.symbol().chars())
                .filter(|c| ('\u{e000}'..='\u{f8ff}').contains(c))
                .count()
        };
        let t = Theme::default();
        assert!(
            private(&every_widget(&t)) > 0,
            "the Nerd Font caps are used by default"
        );
        assert_eq!(private(&every_widget(&t.with_nerd_font(false))), 0);
    }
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

    /// The buffer's symbols and modifiers, with every colour removed: what a monochrome screen
    /// would show.
    pub fn without_colours(buf: &Buffer) -> Vec<(String, ratatui::style::Modifier)> {
        buf.content()
            .iter()
            .map(|c| (c.symbol().to_owned(), c.modifier))
            .collect()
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
