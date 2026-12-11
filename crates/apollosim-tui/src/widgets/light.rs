//! [`StatusLight`]: a DSKY indicator light.

use ratatui::{buffer::Buffer, layout::Rect, style::Modifier, widgets::Widget};

use super::Pill;
use crate::theme::Theme;

/// A DSKY indicator: a pill with a centred label, unlit (overlay0 on surface0), lit (crust on
/// rosewater) or lit as a warning (crust on yellow).
///
/// The state does not rest on colour alone: a lit label is bold, an unlit one dim and not bold.
///
/// Which lights are warnings is the caller's choice; on the LM DSKY they are PROG, TEMP, GIMBAL
/// LOCK, RESTART, TRACKER, ALT and VEL.
#[derive(Clone, Copy, Debug)]
pub struct StatusLight<'a> {
    theme: &'a Theme,
    label: &'a str,
    lit: bool,
    warning: bool,
    width: u16,
}

impl<'a> StatusLight<'a> {
    /// An unlit light labelled `label`, 9 characters wide inside its caps.
    pub fn new(theme: &'a Theme, label: &'a str) -> Self {
        Self {
            theme,
            label,
            lit: false,
            warning: false,
            width: 9,
        }
    }

    /// Whether the light is on.
    pub fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// Whether the light is a warning (yellow) rather than a status (rosewater).
    pub fn warning(mut self, warning: bool) -> Self {
        self.warning = warning;
        self
    }

    /// Width of the label field, the label being centred in it.
    pub fn width(mut self, width: u16) -> Self {
        self.width = width;
        self
    }
}

impl Widget for StatusLight<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let (fg, bg) = match (self.lit, self.warning) {
            (false, _) => (t.overlay0, t.surface0),
            (true, true) => (t.crust, t.yellow),
            (true, false) => (t.crust, t.rosewater),
        };
        let text = format!("{:^width$}", self.label, width = usize::from(self.width));
        let modifier = if self.lit {
            Modifier::BOLD
        } else {
            Modifier::DIM
        };
        Pill::new(t, text)
            .fg(fg)
            .bg(bg)
            .modifier(modifier)
            .render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    use crate::widgets::test_support::without_colours;
    use ratatui::style::Modifier;

    #[test]
    fn lit_and_unlit_differ_without_colours() {
        let t = Theme::default();
        let draw = |lit: bool, warning: bool| {
            let mut buf = Buffer::empty(Rect::new(0, 0, 13, 1));
            StatusLight::new(&t, "PROG")
                .lit(lit)
                .warning(warning)
                .render(buf.area, &mut buf);
            buf
        };
        let (off, on, warn) = (draw(false, false), draw(true, false), draw(true, true));
        assert_ne!(without_colours(&off), without_colours(&on));
        assert_ne!(without_colours(&off), without_colours(&warn));
        let label = (6, 0);
        assert!(on[label].modifier.contains(Modifier::BOLD));
        assert!(warn[label].modifier.contains(Modifier::BOLD));
        assert!(off[label].modifier.contains(Modifier::DIM));
        assert!(!off[label].modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn snapshots() {
        snapshot_flavors("status_light", 14, 3, |t, _, buf| {
            StatusLight::new(t, "UPLINK").render(Rect::new(0, 0, 13, 1), buf);
            StatusLight::new(t, "COMP ACTY")
                .lit(true)
                .render(Rect::new(0, 1, 13, 1), buf);
            StatusLight::new(t, "PROG")
                .lit(true)
                .warning(true)
                .render(Rect::new(0, 2, 13, 1), buf);
        });
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| StatusLight::new(t, "TRACKER").lit(true).render(area, buf));
    }
}
