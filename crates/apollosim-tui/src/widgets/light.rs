//! [`StatusLight`]: a DSKY indicator light.

use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use super::Pill;
use crate::theme::Theme;

/// A DSKY indicator: a pill with a centred label, unlit (overlay0 on surface0), lit (crust on
/// rosewater) or lit as a warning (crust on yellow).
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
        Pill::new(t, text).fg(fg).bg(bg).render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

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
