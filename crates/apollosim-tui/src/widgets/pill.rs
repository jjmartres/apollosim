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
/// Left cap without a Nerd Font: a right half block.
pub const PLAIN_CAP_L: &str = "▐";
/// Right cap without a Nerd Font: a left half block.
pub const PLAIN_CAP_R: &str = "▌";

/// A rounded label: ` text ` in bold between two caps.
///
/// The caps are the Nerd Font rounded glyphs ([`CAP_L`], [`CAP_R`]), or half blocks
/// ([`PLAIN_CAP_L`], [`PLAIN_CAP_R`]) when the theme has [`Theme::nerd_font`] off; the width is
/// the same.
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
    modifier: Modifier,
    caps: (&'static str, &'static str),
}

impl<'a> Pill<'a> {
    /// A pill with the theme's default colours (text on surface1).
    pub fn new(theme: &Theme, text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            text: text.into(),
            fg: theme.text,
            bg: theme.surface1,
            outside: None,
            modifier: Modifier::BOLD,
            caps: if theme.nerd_font {
                (CAP_L, CAP_R)
            } else {
                (PLAIN_CAP_L, PLAIN_CAP_R)
            },
        }
    }

    /// Text modifier of the body (bold by default).
    pub fn modifier(mut self, modifier: Modifier) -> Self {
        self.modifier = modifier;
        self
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
        put(buf, clip, x, y, self.caps.0, cap);
        let style = Style::new()
            .fg(self.fg)
            .bg(self.bg)
            .add_modifier(self.modifier);
        put(buf, clip, x.saturating_add(1), y, &body, style);
        put(
            buf,
            clip,
            x.saturating_add(1).saturating_add(width),
            y,
            self.caps.1,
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
    fn plain_caps_snapshots() {
        snapshot_flavors("pill_plain", 24, 3, |t, _, buf| {
            let t = &t.with_nerd_font(false);
            Pill::new(t, "ALT 5 200 ft").render(Rect::new(1, 0, 16, 1), buf);
            Pill::new(t, "MET 102:42:17")
                .fg(t.crust)
                .bg(t.green)
                .outside(t.mantle)
                .render(Rect::new(1, 2, 17, 1), buf);
        });
    }

    #[test]
    fn plain_caps_keep_the_width_and_colours() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 12, 1);
        let draw = |t: &Theme| {
            let mut buf = Buffer::empty(area);
            Pill::new(t, "VEL").outside(t.base).render(area, &mut buf);
            buf
        };
        let (nerd, plain) = (draw(&t), draw(&t.with_nerd_font(false)));
        assert_eq!(Pill::new(&t.with_nerd_font(false), "VEL").width(), 7);
        for x in 0..area.width {
            let (a, b) = (&nerd[(x, 0)], &plain[(x, 0)]);
            assert_eq!(a.style(), b.style(), "cell {x}");
            let expected = match x {
                0 => PLAIN_CAP_L,
                6 => PLAIN_CAP_R,
                _ => a.symbol(),
            };
            assert_eq!(b.symbol(), expected, "cell {x}");
        }
        assert_eq!(
            (nerd[(0, 0)].symbol(), nerd[(6, 0)].symbol()),
            (CAP_L, CAP_R)
        );
    }

    #[test]
    fn the_body_modifier_can_be_changed() {
        let t = Theme::default();
        let body = |pill: Pill| {
            let mut buf = Buffer::empty(Rect::new(0, 0, 8, 1));
            pill.render(buf.area, &mut buf);
            buf[(2, 0)].modifier
        };
        assert_eq!(
            body(Pill::new(&t, "UP").modifier(Modifier::DIM)),
            Modifier::DIM
        );
        assert_eq!(body(Pill::new(&t, "UP")), Modifier::BOLD);
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| Pill::new(t, "ALT 5 200 ft").render(area, buf));
    }
}
