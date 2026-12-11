//! [`Tape`]: a scrolling value scale, like an altitude tape.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

use super::{Pill, put};

use crate::theme::{Theme, mix};

/// A vertical scale graduated every `step`, centred on the value, fading towards the edges, with
/// the value itself in a pill on the middle row.
///
/// The pill sits at the left edge of the area and the graduations one cell to its right.
#[derive(Clone, Copy, Debug)]
pub struct Tape<'a> {
    theme: &'a Theme,
    value: i32,
    step: i32,
    unit: &'a str,
    accent: Color,
}

impl<'a> Tape<'a> {
    /// A tape showing `value`, graduated every `step` (at least 1), with `unit` in the pill.
    pub fn new(theme: &'a Theme, value: i32, step: i32, unit: &'a str) -> Self {
        Self {
            theme,
            value,
            step,
            unit,
            accent: theme.green,
        }
    }

    /// Colour of the value pill.
    pub fn accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self
    }
}

impl Widget for Tape<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        if clip.is_empty() {
            return;
        }
        let t = self.theme;
        let (value, step) = (i64::from(self.value), i64::from(self.step).abs().max(1));
        let base = value - value.rem_euclid(step);
        let mid = clip.height / 2;
        let x = clip.x.saturating_add(1);
        for r in 0..clip.height {
            let v = base + (i64::from(mid) - i64::from(r)) * step;
            let dist = if mid == 0 {
                0.0
            } else {
                f64::from(r.abs_diff(mid)) / f64::from(mid)
            };
            let fg = mix(t.subtext0, t.mantle, dist * 0.8);
            let style = Style::new().fg(fg).bg(t.mantle);
            put(buf, clip, x, clip.y + r, &format!(" {v:>6} ─"), style);
        }
        let text = format!("{:>6} {}", self.value, self.unit);
        let pill = Pill::new(t, text)
            .fg(t.crust)
            .bg(self.accent)
            .outside(t.mantle);
        let row = Rect::new(clip.x, clip.y + mid, clip.width, 1);
        pill.render(row, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    #[test]
    fn snapshots() {
        snapshot_flavors("tape", 30, 9, |t, _, buf| {
            Tape::new(t, 5200, 100, "ft").render(Rect::new(0, 0, 15, 9), buf);
            Tape::new(t, -145, 10, "f/s")
                .accent(t.sky)
                .render(Rect::new(15, 0, 15, 9), buf);
        });
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| Tape::new(t, 33_500, 500, "ft").render(area, buf));
    }

    #[test]
    fn odd_steps_and_extreme_values_do_not_panic() {
        stays_inside(|t, area, buf| Tape::new(t, i32::MAX, 0, "ft").render(area, buf));
        stays_inside(|t, area, buf| Tape::new(t, i32::MIN, -7, "ft").render(area, buf));
    }
}
