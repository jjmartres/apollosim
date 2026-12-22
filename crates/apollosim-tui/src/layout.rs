//! The cockpit layout, for every terminal size.
//!
//! - [`Mode::Full`] (at least [`FULL`], 160×48): the window and the DSKY side by side, as in the
//!   mock-ups.
//! - [`Mode::Compact`] (at least [`MIN`], 120×36): one main [`View`] at a time, over the full
//!   width.
//! - [`Mode::TooSmall`]: no cockpit; draw [`TooSmall`] instead.
//!
//! [`cockpit`] gives the regions; screens draw into them. The DSKY sandbox has its own,
//! [`sandbox`].

use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect, Size},
    style::{Style, Stylize},
    text::Line,
    widgets::{Paragraph, Widget},
};

use crate::theme::Theme;

/// The smallest terminal the cockpit is drawn in (compact layout).
pub const MIN: Size = Size::new(120, 36);
/// The size from which the full layout is used.
pub const FULL: Size = Size::new(160, 48);

/// Which layout a terminal size gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The window and the DSKY side by side.
    Full,
    /// One main view at a time.
    Compact,
    /// Below [`MIN`]: no cockpit.
    TooSmall,
}

impl Mode {
    /// The layout for a terminal of `size`: both dimensions must reach a threshold.
    pub fn of(size: Size) -> Mode {
        let fits = |min: Size| size.width >= min.width && size.height >= min.height;
        if fits(FULL) {
            Mode::Full
        } else if fits(MIN) {
            Mode::Compact
        } else {
            Mode::TooSmall
        }
    }
}

/// The main view: shown alone in compact mode, focused in full mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// The commander's window.
    #[default]
    Window,
    /// The DSKY.
    Dsky,
}

impl View {
    /// The other view.
    pub fn toggle(self) -> View {
        match self {
            View::Window => View::Dsky,
            View::Dsky => View::Window,
        }
    }

    /// Upper-case name for the header, e.g. `"WINDOW"`.
    pub fn name(self) -> &'static str {
        match self {
            View::Window => "WINDOW",
            View::Dsky => "DSKY",
        }
    }
}

/// The regions of the cockpit screen. They lie inside the area and never overlap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cockpit {
    /// [`Mode::Full`] or [`Mode::Compact`].
    pub mode: Mode,
    /// One-row bar at the top.
    pub header: Rect,
    /// The commander's window, when shown.
    pub window: Option<Rect>,
    /// The DSKY, when shown.
    pub dsky: Option<Rect>,
    /// Flight director attitude indicator.
    pub fdai: Rect,
    /// Altitude and altitude-rate tapes.
    pub tapes: Rect,
    /// Propulsion gauges.
    pub propulsion: Rect,
    /// Mission log.
    pub log: Rect,
    /// One-row bar at the bottom.
    pub footer: Rect,
    /// The NEXT hint, when asked for (see [`with_next`]).
    pub next: Option<Rect>,
}

/// The widest share of the footer row the NEXT hint takes when it has no row of its own, %.
pub const NEXT_SHARE: u16 = 60;

/// Splits `area` for a NEXT hint, when `next`: `area` less its last row but one when it has
/// `spare` rows above its layout's minimum, the NEXT row and the footer row (the last); with no
/// spare row, `area` whole and the left part of its footer row ([`NEXT_SHARE`] %), the footer
/// keeping the rest. Returns the area to lay out, the NEXT rect and the footer row to use.
fn with_next(area: Rect, spare: bool, next: bool) -> (Rect, Option<Rect>, Option<Rect>) {
    if !next || area.height == 0 {
        return (area, None, None);
    }
    let last = Rect::new(area.x, area.bottom() - 1, area.width, 1);
    if spare {
        let row = Rect::new(area.x, area.bottom() - 2, area.width, 1);
        let rest = Rect::new(area.x, area.y, area.width, area.height - 1);
        return (rest, Some(row), Some(last));
    }
    let width = (u32::from(area.width) * u32::from(NEXT_SHARE) / 100) as u16;
    let hint = Rect::new(area.x, last.y, width, 1);
    let keys = Rect::new(area.x + width, last.y, area.width - width, 1);
    (area, Some(hint), Some(keys))
}

/// The cockpit regions for `area`, showing `view` in compact mode, with a NEXT hint when `next`;
/// `None` when the area is too small ([`Mode::TooSmall`]).
///
/// Full: header, main (window, DSKY 61 wide), instruments 11 high (FDAI 34, tapes 34, propulsion
/// 36, log the rest), footer, as in the mock-ups. Compact: the same with the chosen view over the
/// whole main width and instruments 9 high (28, 30, 30, the rest).
///
/// The NEXT hint gets its own row above the footer when the terminal is taller than its layout's
/// minimum (36 rows compact, 48 full); otherwise it shares the footer row.
pub fn cockpit(area: Rect, view: View, next: bool) -> Option<Cockpit> {
    let minimum = match Mode::of(area.as_size()) {
        Mode::Full => FULL.height,
        Mode::Compact => MIN.height,
        Mode::TooSmall => return None,
    };
    let (rest, next, footer) = with_next(area, area.height > minimum, next);
    let mut c = layout_cockpit(rest, Mode::of(area.as_size()), view)?;
    c.next = next;
    if let Some(footer) = footer {
        c.footer = footer;
    }
    Some(c)
}

fn layout_cockpit(area: Rect, mode: Mode, view: View) -> Option<Cockpit> {
    let (instruments_height, widths) = match mode {
        Mode::Full => (11, [34, 34, 36]),
        Mode::Compact => (9, [28, 30, 30]),
        Mode::TooSmall => return None,
    };
    let [header, main, instruments, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(instruments_height),
        Constraint::Length(1),
    ])
    .areas(area);
    let [fdai, tapes, propulsion, log] = Layout::horizontal([
        Constraint::Length(widths[0]),
        Constraint::Length(widths[1]),
        Constraint::Length(widths[2]),
        Constraint::Min(0),
    ])
    .areas(instruments);
    let (window, dsky) = match (mode, view) {
        (Mode::Full, _) => {
            let [window, dsky] =
                Layout::horizontal([Constraint::Min(0), Constraint::Length(61)]).areas(main);
            (Some(window), Some(dsky))
        }
        (_, View::Window) => (Some(main), None),
        (_, View::Dsky) => (None, Some(main)),
    };
    Some(Cockpit {
        mode,
        header,
        window,
        dsky,
        fdai,
        tapes,
        propulsion,
        log,
        footer,
        next: None,
    })
}

/// The widest a side panel gets (see [`side`]).
pub const SIDE_WIDTH: u16 = 50;

/// A side panel docked on the right of `area`: [`SIDE_WIDTH`] columns (fewer if narrower),
/// between the top row (the header) and the bottom row (the footer).
pub fn side(area: Rect) -> Rect {
    let width = area.width.min(SIDE_WIDTH);
    Rect {
        x: area.right() - width,
        y: area.y.saturating_add(1).min(area.bottom()),
        width,
        height: area.height.saturating_sub(2),
    }
}

/// The smallest terminal the sandbox shows the full DSKY in: a 61×35 panel and the footer.
pub const SANDBOX_FULL: Size = Size::new(61, 36);
/// The smallest terminal the sandbox shows the side-by-side compact DSKY in: a 120×25 panel and
/// the footer.
pub const SANDBOX_COMPACT: Size = Size::new(120, 26);

/// The regions of the DSKY sandbox screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sandbox {
    /// The DSKY panel (borders included), centred above the footer.
    pub dsky: Rect,
    /// One-row bar at the bottom.
    pub footer: Rect,
    /// The NEXT hint, when asked for: its own row above the footer when the terminal is taller
    /// than the sandbox's minimum, else the left part of the footer row.
    pub next: Option<Rect>,
}

/// The sandbox regions for `area`, with a NEXT hint when `next`: the full DSKY from
/// [`SANDBOX_FULL`], else the compact one from [`SANDBOX_COMPACT`]; `None` when neither fits.
pub fn sandbox(area: Rect, next: bool) -> Option<Sandbox> {
    let fits = |s: Size| area.width >= s.width && area.height >= s.height;
    let (width, height, minimum) = if fits(SANDBOX_FULL) {
        (61, 35, SANDBOX_FULL.height)
    } else if fits(SANDBOX_COMPACT) {
        (120, 25, SANDBOX_COMPACT.height)
    } else {
        return None;
    };
    let (area, next, keys) = with_next(area, area.height > minimum, next);
    let [main, footer] = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);
    let footer = keys.unwrap_or(footer);
    let [_, column, _] = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(width),
        Constraint::Fill(1),
    ])
    .areas(main);
    let [_, dsky, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(height),
        Constraint::Fill(1),
    ])
    .areas(column);
    Some(Sandbox { dsky, footer, next })
}

/// The screen shown when the terminal is too small: the current size, the minimum and the full
/// size, centred.
#[derive(Clone, Copy, Debug)]
pub struct TooSmall<'a> {
    theme: &'a Theme,
    sandbox: bool,
}

impl<'a> TooSmall<'a> {
    /// The cockpit's message (below [`MIN`]), drawn with `theme`.
    pub fn new(theme: &'a Theme) -> Self {
        Self {
            theme,
            sandbox: false,
        }
    }

    /// The DSKY sandbox's message: it needs [`SANDBOX_FULL`] or [`SANDBOX_COMPACT`].
    pub fn sandbox(theme: &'a Theme) -> Self {
        Self {
            theme,
            sandbox: true,
        }
    }
}

impl Widget for TooSmall<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        let t = self.theme;
        buf.set_style(area, Style::new().bg(t.crust).fg(t.text));
        let lines = [
            Line::from("Terminal too small").bold().fg(t.peach),
            Line::from(format!("{}×{}", area.width, area.height)).bold(),
            if self.sandbox {
                Line::from(format!(
                    "needs {}×{} or {}×{}",
                    SANDBOX_FULL.width,
                    SANDBOX_FULL.height,
                    SANDBOX_COMPACT.width,
                    SANDBOX_COMPACT.height
                ))
            } else {
                Line::from(format!("needs at least {}×{}", MIN.width, MIN.height))
            }
            .fg(t.subtext1),
            if self.sandbox {
                Line::from("for the DSKY sandbox")
            } else {
                Line::from(format!(
                    "{}×{} for the full cockpit",
                    FULL.width, FULL.height
                ))
            }
            .fg(t.subtext0),
            Line::from("q to quit").fg(t.overlay1),
        ];
        // When rows are short, keep the most useful lines: size, title, minimum, full, quit.
        let mut keep = [1, 0, 2, 3, 4];
        let count = keep.len().min(usize::from(area.height));
        keep[..count].sort_unstable();
        let shown: Vec<Line> = keep[..count].iter().map(|&i| lines[i].clone()).collect();
        let height = u16::try_from(shown.len()).unwrap_or(0);
        let [_, middle, _] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(height),
            Constraint::Fill(1),
        ])
        .areas(area);
        Paragraph::new(shown).centered().render(middle, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rects(c: &Cockpit) -> Vec<Rect> {
        [
            Some(c.header),
            c.window,
            c.dsky,
            Some(c.fdai),
            Some(c.tapes),
            Some(c.propulsion),
            Some(c.log),
            Some(c.footer),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    #[test]
    fn modes_follow_both_dimensions() {
        for (w, h, mode) in [
            (160, 48, Mode::Full),
            (300, 100, Mode::Full),
            (159, 48, Mode::Compact),
            (160, 47, Mode::Compact),
            (200, 40, Mode::Compact),
            (120, 36, Mode::Compact),
            (119, 36, Mode::TooSmall),
            (120, 35, Mode::TooSmall),
            (0, 0, Mode::TooSmall),
            (500, 10, Mode::TooSmall),
        ] {
            assert_eq!(Mode::of(Size::new(w, h)), mode, "{w}×{h}");
        }
    }

    #[test]
    fn views_toggle_and_have_names() {
        assert_eq!(View::default(), View::Window);
        assert_eq!(View::Window.toggle(), View::Dsky);
        assert_eq!(View::Dsky.toggle(), View::Window);
        assert_eq!((View::Window.name(), View::Dsky.name()), ("WINDOW", "DSKY"));
    }

    #[test]
    fn full_layout_matches_the_mock_up() {
        for view in [View::Window, View::Dsky] {
            let c = cockpit(Rect::new(0, 0, 160, 48), view, false).unwrap();
            assert_eq!(
                c,
                Cockpit {
                    mode: Mode::Full,
                    header: Rect::new(0, 0, 160, 1),
                    window: Some(Rect::new(0, 1, 99, 35)),
                    dsky: Some(Rect::new(99, 1, 61, 35)),
                    fdai: Rect::new(0, 36, 34, 11),
                    tapes: Rect::new(34, 36, 34, 11),
                    propulsion: Rect::new(68, 36, 36, 11),
                    log: Rect::new(104, 36, 56, 11),
                    footer: Rect::new(0, 47, 160, 1),
                    next: None,
                }
            );
        }
    }

    #[test]
    fn larger_terminals_grow_the_window_and_the_log() {
        let c = cockpit(Rect::new(0, 0, 200, 60), View::Window, false).unwrap();
        assert_eq!(c.dsky.unwrap().width, 61);
        assert_eq!(c.fdai.height, 11);
        assert_eq!(c.window.unwrap().width, 139);
        assert_eq!(c.window.unwrap().height, 47);
        assert_eq!(c.log.width, 96);
    }

    #[test]
    fn compact_layout_shows_one_main_view() {
        let area = Rect::new(0, 0, 120, 36);
        let main = Rect::new(0, 1, 120, 25);
        let w = cockpit(area, View::Window, false).unwrap();
        assert_eq!(
            (w.mode, w.window, w.dsky),
            (Mode::Compact, Some(main), None)
        );
        let d = cockpit(area, View::Dsky, false).unwrap();
        assert_eq!((d.window, d.dsky), (None, Some(main)));
        assert_eq!(
            (d.header, d.fdai, d.tapes, d.propulsion, d.log, d.footer),
            (
                Rect::new(0, 0, 120, 1),
                Rect::new(0, 26, 28, 9),
                Rect::new(28, 26, 30, 9),
                Rect::new(58, 26, 30, 9),
                Rect::new(88, 26, 32, 9),
                Rect::new(0, 35, 120, 1),
            )
        );
        for (w, h) in [(159, 48), (160, 47)] {
            let c = cockpit(Rect::new(0, 0, w, h), View::Window, false).unwrap();
            assert_eq!((c.mode, c.dsky), (Mode::Compact, None), "{w}×{h}");
        }
    }

    #[test]
    fn regions_stay_inside_and_never_overlap() {
        for w in 120..=200 {
            for h in 36..=60 {
                for view in [View::Window, View::Dsky] {
                    // An offset area, as a screen inside a larger one would be.
                    let area = Rect::new(3, 2, w, h);
                    let c = cockpit(area, view, false).unwrap();
                    let all = rects(&c);
                    for (i, a) in all.iter().enumerate() {
                        assert!(
                            !a.is_empty() && area.contains(a.as_position()),
                            "{w}×{h} {a:?}"
                        );
                        assert_eq!(area.union(*a), area, "{w}×{h} {a:?}");
                        for b in &all[i + 1..] {
                            assert!(!a.intersects(*b), "{w}×{h} {a:?} {b:?}");
                        }
                    }
                    // In full mode both main views are drawn; in compact only the chosen one.
                    let shown = usize::from(c.window.is_some()) + usize::from(c.dsky.is_some());
                    assert_eq!(shown, if c.mode == Mode::Full { 2 } else { 1 });
                }
            }
        }
        assert_eq!(cockpit(Rect::new(0, 0, 119, 48), View::Window, false), None);
    }

    fn too_small(w: u16, h: u16) -> Buffer {
        let mut buf = Buffer::empty(Rect::new(0, 0, w, h));
        TooSmall::new(&Theme::default()).render(buf.area, &mut buf);
        buf
    }

    fn text(buf: &Buffer) -> String {
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    #[test]
    fn too_small_names_the_three_sizes() {
        let content = text(&too_small(100, 30));
        for part in [
            "Terminal too small",
            "100×30",
            "120×36",
            "160×48",
            "q to quit",
        ] {
            assert!(content.contains(part), "{part}: {content}");
        }
    }

    #[test]
    fn too_small_draws_at_any_size() {
        // Every height, and widths from 0 to 119 in steps (the drawing is the same along a row).
        for w in (0..120).step_by(7).chain([119]) {
            for h in 0..36 {
                too_small(w, h);
            }
        }
        // The size line is kept when only one row is available.
        assert!(text(&too_small(40, 1)).contains("40×1"));
    }

    #[test]
    fn the_sandbox_fits_the_full_or_the_compact_dsky() {
        for (w, h, panel) in [
            (160, 48, (61, 35)),
            (120, 36, (61, 35)),
            (61, 36, (61, 35)),
            (120, 30, (120, 25)),
            (200, 26, (120, 25)),
        ] {
            let area = Rect::new(0, 0, w, h);
            let s = sandbox(area, false).unwrap_or_else(|| panic!("{w}×{h}"));
            assert_eq!((s.dsky.width, s.dsky.height), panel, "{w}×{h}");
            assert_eq!(s.footer, Rect::new(0, h - 1, w, 1), "{w}×{h}");
            assert!(area.contains(s.dsky.as_position()) && s.dsky.bottom() <= s.footer.top());
            assert!(s.dsky.right() <= area.right());
            // Centred above the footer.
            let left = s.dsky.x - area.x;
            let right = area.right() - s.dsky.right();
            assert!(left.abs_diff(right) <= 1, "{w}×{h}");
            let top = s.dsky.y - area.y;
            let below = s.footer.top() - s.dsky.bottom();
            assert!(top.abs_diff(below) <= 1, "{w}×{h}");
        }
        for (w, h) in [(60, 36), (61, 35), (119, 35), (120, 25), (100, 30), (0, 0)] {
            assert!(sandbox(Rect::new(0, 0, w, h), false).is_none(), "{w}×{h}");
        }
        // An offset area.
        let s = sandbox(Rect::new(10, 5, 61, 36), false).unwrap();
        assert_eq!(s.dsky, Rect::new(10, 5, 61, 35));
        assert_eq!(
            (SANDBOX_FULL, SANDBOX_COMPACT),
            (Size::new(61, 36), Size::new(120, 26))
        );
    }

    #[test]
    fn the_sandbox_too_small_message_names_its_sizes() {
        let theme = Theme::default();
        let area = Rect::new(0, 0, 50, 10);
        let mut buf = Buffer::empty(area);
        TooSmall::sandbox(&theme).render(area, &mut buf);
        let text: String = (0..10)
            .map(|y| (0..50).map(|x| buf[(x, y)].symbol()).collect::<String>() + "\n")
            .collect();
        assert!(text.contains("Terminal too small"), "{text}");
        assert!(text.contains("needs 61×36 or 120×26"), "{text}");
        assert!(text.contains("for the DSKY sandbox"), "{text}");
        assert!(!text.contains("cockpit"), "{text}");
    }

    #[test]
    fn side_panels_dock_right_between_header_and_footer() {
        assert_eq!(side(Rect::new(0, 0, 160, 48)), Rect::new(110, 1, 50, 46));
        assert_eq!(side(Rect::new(0, 0, 40, 20)), Rect::new(0, 1, 40, 18));
        assert_eq!(side(Rect::new(5, 3, 120, 36)), Rect::new(75, 4, 50, 34));
        assert_eq!(side(Rect::new(0, 0, 0, 0)), Rect::new(0, 0, 0, 0));
        assert_eq!(side(Rect::new(0, 0, 10, 1)), Rect::new(0, 1, 10, 0));
    }

    #[test]
    fn without_hints_the_layouts_are_unchanged() {
        for (w, h) in [(120, 36), (160, 48), (200, 60)] {
            let area = Rect::new(0, 0, w, h);
            let c = cockpit(area, View::Window, false).unwrap();
            assert_eq!(c.next, None);
            assert_eq!(c.footer, Rect::new(0, h - 1, w, 1));
        }
        assert_eq!(sandbox(Rect::new(0, 0, 120, 36), false).unwrap().next, None);
    }

    #[test]
    fn a_taller_terminal_gives_the_hint_its_own_row() {
        for (w, h) in [(120, 37), (160, 49)] {
            let area = Rect::new(0, 0, w, h);
            let without = cockpit(Rect::new(0, 0, w, h - 1), View::Window, false).unwrap();
            let c = cockpit(area, View::Window, true).unwrap();
            assert_eq!(c.next, Some(Rect::new(0, h - 2, w, 1)), "{w}×{h}");
            assert_eq!(c.footer, Rect::new(0, h - 1, w, 1));
            // The rest is laid out as in a terminal one row shorter.
            assert_eq!(
                (c.header, c.window, c.fdai, c.log),
                (without.header, without.window, without.fdai, without.log)
            );
        }
        let s = sandbox(Rect::new(0, 0, 120, 40), true).unwrap();
        assert_eq!(s.next, Some(Rect::new(0, 38, 120, 1)));
        assert_eq!(s.footer, Rect::new(0, 39, 120, 1));
        assert!(s.dsky.bottom() <= 38);
    }

    #[test]
    fn at_the_minimum_height_the_hint_shares_the_footer_row() {
        for (w, h) in [(120, 36), (160, 48)] {
            let c = cockpit(Rect::new(0, 0, w, h), View::Dsky, true).unwrap();
            let next = c.next.unwrap();
            assert_eq!((next.x, next.y, next.height), (0, h - 1, 1));
            assert!(next.width <= w * NEXT_SHARE / 100, "{next:?}");
            assert_eq!(c.footer, Rect::new(next.width, h - 1, w - next.width, 1));
            let without = cockpit(Rect::new(0, 0, w, h), View::Dsky, false).unwrap();
            assert_eq!((c.dsky, c.fdai), (without.dsky, without.fdai));
        }
        let s = sandbox(Rect::new(0, 0, 61, 36), true).unwrap();
        assert_eq!(s.next.unwrap().y, 35);
        assert_eq!(s.footer.y, 35);
    }
}
