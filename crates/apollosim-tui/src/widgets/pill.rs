//! [`Pill`]: a rounded label.

use std::borrow::Cow;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};

use super::{canvas::under, put};

use crate::theme::Theme;

/// Left rounded cap (Nerd Font powerline glyph).
pub const CAP_L: &str = "\u{e0b6}";
/// Right rounded cap (Nerd Font powerline glyph).
pub const CAP_R: &str = "\u{e0b4}";

/// A rounded label: ` text ` in bold between two caps.
///
/// It is [`Pill::width`] cells wide and one row high, drawn at the top-left corner of its area.
/// The caps take the colour behind them: read from the buffer by default, or forced with
/// [`Pill::outside`].
#[derive(Clone, Debug)]
pub struct Pill<'a> {
    text: Cow<'a, str>,
    fg: Color,
    bg: Color,
    outside: Option<Color>,
}

impl<'a> Pill<'a> {
    /// A pill with the theme's default colours (text on surface1).
    pub fn new(theme: &Theme, text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            fg: theme.text,
            bg: theme.surface1,
            outside: None,
        }
    }

    /// Text colour.
    pub fn fg(mut self, fg: Color) -> Self {
        self.fg = fg;
        self
    }

    /// Fill colour.
    pub fn bg(mut self, bg: Color) -> Self {
        self.bg = bg;
        self
    }

    /// Colour around the caps, instead of the one read from the buffer.
    pub fn outside(mut self, outside: Color) -> Self {
        self.outside = Some(outside);
        self
    }

    /// Width in cells: the text, one space on each side and the two caps.
    pub fn width(&self) -> u16 {
        u16::try_from(self.text.chars().count())
            .unwrap_or(u16::MAX)
            .saturating_add(4)
    }
}

impl Widget for Pill<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        if clip.is_empty() {
            return;
        }
        let (x, y) = (clip.x, clip.y);
        let outside = self.outside.unwrap_or_else(|| under(buf, x, y));
        let cap = Style::new().fg(self.bg).bg(outside);
        let body = format!(" {} ", self.text);
        let width = u16::try_from(body.chars().count()).unwrap_or(u16::MAX);
        put(buf, clip, x, y, CAP_L, cap);
        let style = Style::new()
            .fg(self.fg)
            .bg(self.bg)
            .add_modifier(Modifier::BOLD);
        put(buf, clip, x.saturating_add(1), y, &body, style);
        put(
            buf,
            clip,
            x.saturating_add(1).saturating_add(width),
            y,
            CAP_R,
            cap,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    #[test]
    fn width_counts_text_spaces_and_caps() {
        let t = Theme::default();
        assert_eq!(Pill::new(&t, "×1").width(), 6);
        assert_eq!(Pill::new(&t, "").width(), 4);
    }

    #[test]
    fn snapshots() {
        snapshot_flavors("pill", 24, 3, |t, _, buf| {
            Pill::new(t, "ALT 5 200 ft").render(Rect::new(1, 0, 16, 1), buf);
            Pill::new(t, "MET 102:42:17")
                .fg(t.crust)
                .bg(t.green)
                .outside(t.mantle)
                .render(Rect::new(1, 2, 17, 1), buf);
        });
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| Pill::new(t, "ALT 5 200 ft").render(area, buf));
    }
}
