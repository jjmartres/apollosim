//! [`Gauge`]: a labelled horizontal bar with a percentage.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};

use super::put;

use crate::theme::{Theme, mix};

/// One row: the label, a bar of `━` from the 14th cell to 6 cells before the end (the filled
/// part fading into the colour), and the percentage at the right.
///
/// The ratio is clamped to [0, 1]; NaN counts as 0.
#[derive(Clone, Copy, Debug)]
pub struct Gauge<'a> {
    theme: &'a Theme,
    label: &'a str,
    ratio: f64,
    color: Color,
}

impl<'a> Gauge<'a> {
    /// A gauge filled to `ratio` (0 to 1), in green.
    pub fn new(theme: &'a Theme, label: &'a str, ratio: f64) -> Self {
        Self {
            theme,
            label,
            ratio,
            color: theme.green,
        }
    }

    /// Colour of the bar and of the percentage.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }
}

impl Widget for Gauge<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        if clip.is_empty() {
            return;
        }
        let t = self.theme;
        let ratio = if self.ratio.is_nan() {
            0.0
        } else {
            self.ratio.clamp(0.0, 1.0)
        };
        let (x, y) = (clip.x, clip.y);
        put(buf, clip, x, y, self.label, Style::new().fg(t.subtext1));
        let value = format!("{:>4.0}%", ratio * 100.0);
        let value_style = Style::new().fg(self.color).add_modifier(Modifier::BOLD);
        put(
            buf,
            clip,
            x + clip.width.saturating_sub(5),
            y,
            &value,
            value_style,
        );
        let width = clip.width.saturating_sub(19);
        let filled = (f64::from(width) * ratio).round() as u16;
        for i in 0..width {
            let fg = if i < filled {
                mix(
                    t.surface2,
                    self.color,
                    0.35 + 0.65 * f64::from(i) / f64::from(width),
                )
            } else {
                t.surface0
            };
            put(buf, clip, x + 13 + i, y, "━", Style::new().fg(fg));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    #[test]
    fn snapshots() {
        snapshot_flavors("gauge", 36, 6, |t, _, buf| {
            for (i, ratio) in [-0.5, 0.0, 0.5, 1.0, 1.5, f64::NAN].into_iter().enumerate() {
                Gauge::new(t, "DPS fuel", ratio)
                    .color(t.peach)
                    .render(Rect::new(0, i as u16, 36, 1), buf);
            }
        });
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| Gauge::new(t, "Throttle", 0.57).render(area, buf));
    }
}
