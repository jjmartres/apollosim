//! [`Panel`]: a rounded frame with an accent dot and a title.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Widget},
};

use crate::theme::Theme;

/// A rounded frame titled ` ● title `, on the base colour.
///
/// The border takes the accent colour when the panel is focused. Use [`Panel::block`] to get the
/// inner area before rendering.
#[derive(Clone, Copy, Debug)]
pub struct Panel<'a> {
    theme: &'a Theme,
    title: &'a str,
    accent: Color,
    focused: bool,
}

impl<'a> Panel<'a> {
    /// A panel titled `title`, with a blue accent, not focused.
    pub fn new(theme: &'a Theme, title: &'a str) -> Self {
        Self {
            theme,
            title,
            accent: theme.blue,
            focused: false,
        }
    }

    /// Colour of the title dot, and of the border when focused.
    pub fn accent(mut self, accent: Color) -> Self {
        self.accent = accent;
        self
    }

    /// Whether the panel has the focus: accent-coloured border and a `◆` title marker instead of
    /// `●`.
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// The frame as a ratatui block (for [`Block::inner`]).
    pub fn block(&self) -> Block<'a> {
        let t = self.theme;
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(if self.focused {
                self.accent
            } else {
                t.surface1
            }))
            .title(Line::from(vec![
                // The marker also shows the focus, for players who cannot see the colour.
                Span::styled(
                    if self.focused { " ◆ " } else { " ● " },
                    Style::new().fg(self.accent),
                ),
                Span::styled(
                    self.title,
                    Style::new().fg(t.text).add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
            ]))
            .style(Style::new().bg(t.base))
    }
}

impl Widget for Panel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.block().render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    use crate::widgets::test_support::without_colours;

    #[test]
    fn focus_shows_without_colours() {
        let t = Theme::default();
        let draw = |focused: bool| {
            let mut buf = Buffer::empty(Rect::new(0, 0, 16, 3));
            Panel::new(&t, "DSKY")
                .focused(focused)
                .render(buf.area, &mut buf);
            buf
        };
        let (off, on) = (draw(false), draw(true));
        assert_ne!(without_colours(&off), without_colours(&on));
        let title = |b: &Buffer| (0..16).map(|x| b[(x, 0)].symbol()).collect::<String>();
        assert!(title(&on).contains("◆ DSKY"), "{}", title(&on));
        assert!(title(&off).contains("● DSKY"), "{}", title(&off));
    }

    #[test]
    fn snapshots() {
        snapshot_flavors("panel", 40, 4, |t, _, buf| {
            Panel::new(t, "CDR window")
                .focused(true)
                .render(Rect::new(0, 0, 20, 4), buf);
            Panel::new(t, "DSKY · LGC")
                .accent(t.green)
                .render(Rect::new(20, 0, 20, 4), buf);
        });
    }

    #[test]
    fn inner_area_is_inside_the_border() {
        let t = Theme::default();
        let inner = Panel::new(&t, "FDAI").block().inner(Rect::new(0, 0, 10, 5));
        assert_eq!(inner, Rect::new(1, 1, 8, 3));
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| Panel::new(t, "PROPULSION").render(area, buf));
    }
}
