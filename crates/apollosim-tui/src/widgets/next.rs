//! [`NextLine`]: the next expected action, one row, after a badge saying what kind it is.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};

use apollosim_sim::hints::{Hint, Kind};

use crate::{theme::Theme, widgets::put};

/// The hint row: ` NEXT ` (or ` FIX `, ` DONE `) on the kind's colour, then the text.
///
/// The kind is written as well as coloured, so that it reads on a monochrome screen. A text too
/// long for the row is cut with `…`; nothing is drawn outside the area.
#[derive(Clone, Copy, Debug)]
pub struct NextLine<'a> {
    theme: &'a Theme,
    hint: &'a Hint,
}

impl<'a> NextLine<'a> {
    /// The row showing `hint`.
    pub fn new(theme: &'a Theme, hint: &'a Hint) -> Self {
        Self { theme, hint }
    }

    /// The badge's colour and the text's.
    fn colours(&self) -> (Color, Color) {
        let t = self.theme;
        match self.hint.kind {
            Kind::Act => (t.green, t.text),
            Kind::Watch => (t.blue, t.subtext0),
            Kind::Fix => (t.red, t.text),
            Kind::Done => (t.teal, t.text),
        }
    }
}

/// `text` in at most `width` cells, cut with `…` when longer.
fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_owned();
    }
    if width == 0 {
        return String::new();
    }
    let mut cut: String = text.chars().take(width - 1).collect();
    cut.push('…');
    cut
}

impl Widget for NextLine<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        if area.height == 0 || area.width == 0 || self.hint.text.is_empty() {
            return;
        }
        let (badge_bg, fg) = self.colours();
        let badge = format!(" {} ", self.hint.badge());
        let x = area.x + 1;
        put(
            buf,
            area,
            x,
            area.y,
            &badge,
            Style::new()
                .fg(self.theme.crust)
                .bg(badge_bg)
                .add_modifier(Modifier::BOLD),
        );
        let start = x.saturating_add(u16::try_from(badge.chars().count() + 1).unwrap_or(u16::MAX));
        if start >= area.right() {
            return;
        }
        let room = usize::from(area.right() - start - 1);
        put(
            buf,
            area,
            start,
            area.y,
            &fit(&self.hint.text, room),
            Style::new().fg(fg),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside, without_colours};

    fn row(hint: &Hint, width: u16) -> String {
        let t = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, width, 1));
        NextLine::new(&t, hint).render(buf.area, &mut buf);
        (0..width).map(|x| buf[(x, 0)].symbol()).collect()
    }

    #[test]
    fn the_badge_then_the_text() {
        let hint = Hint::new(Kind::Act, "p (PRO) — go for powered descent");
        assert_eq!(
            row(&hint, 50).trim_end(),
            "  NEXT  p (PRO) — go for powered descent"
        );
        assert!(row(&Hint::new(Kind::Fix, "r (RSET)"), 30).starts_with("  FIX  r (RSET)"));
        assert!(row(&Hint::new(Kind::Done, "d"), 30).starts_with("  DONE  d"));
        assert!(row(&Hint::new(Kind::Watch, "+ warps"), 30).starts_with("  NEXT  + warps"));
    }

    #[test]
    fn a_long_text_is_cut_with_an_ellipsis() {
        let hint = Hint::new(Kind::Act, "V25N76E +55349E +00322E +00017E, then p (PRO)");
        let shown = row(&hint, 30);
        assert_eq!(shown, "  NEXT  V25N76E +55349E +003… ");
        assert!(shown.trim_end().ends_with('…'));
    }

    #[test]
    fn an_empty_hint_draws_nothing() {
        assert_eq!(row(&Hint::default(), 20).trim(), "");
    }

    #[test]
    fn the_kind_reads_without_colours() {
        let t = Theme::default();
        let draw = |kind| {
            let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));
            NextLine::new(&t, &Hint::new(kind, "x")).render(buf.area, &mut buf);
            without_colours(&buf)
        };
        assert_ne!(draw(Kind::Act), draw(Kind::Fix));
        assert_ne!(draw(Kind::Fix), draw(Kind::Done));
    }

    #[test]
    fn stays_in_its_area() {
        let hint = Hint::new(Kind::Act, "p (PRO) at the flashing V99");
        stays_inside(|t, area, buf| NextLine::new(t, &hint).render(area, buf));
    }

    #[test]
    fn snapshots() {
        for (name, kind) in [
            ("next_act", Kind::Act),
            ("next_watch", Kind::Watch),
            ("next_fix", Kind::Fix),
            ("next_done", Kind::Done),
        ] {
            let hint = Hint::new(kind, "p (PRO) at the flashing V06N61 — confirm the site");
            snapshot_flavors(name, 60, 1, |t, area, buf| {
                NextLine::new(t, &hint).render(area, buf);
            });
        }
    }
}
