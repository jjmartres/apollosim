//! [`Register`]: seven-segment digits, as on the DSKY electroluminescent display.

use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

use super::canvas::bitmap_in;
use crate::theme::{Theme, mix};

/// Seven-segment glyphs of 3×7 pixels (two pixels per cell, so 4 rows), one every 4 cells.
///
/// Lit segments are green; unlit ones stay faintly visible, like a real EL panel. A 6-character
/// text is a signed register: its first character is the sign (`+`, `-` or blank). Other
/// characters are digits or `-`; anything else shows all segments unlit.
#[derive(Clone, Copy, Debug)]
pub struct Register<'a> {
    theme: &'a Theme,
    text: &'a str,
    background: Color,
}

impl<'a> Register<'a> {
    /// A register showing `text` on the theme's crust.
    pub fn new(theme: &'a Theme, text: &'a str) -> Self {
        Self {
            theme,
            text,
            background: theme.crust,
        }
    }

    /// Colour of the display behind the segments.
    pub fn background(mut self, background: Color) -> Self {
        self.background = background;
        self
    }

    /// Width in cells: 4 per character, less the last gap.
    pub fn width(&self) -> u16 {
        let n = u16::try_from(self.text.chars().count()).unwrap_or(u16::MAX / 4);
        n.saturating_mul(4).saturating_sub(1)
    }
}

impl Widget for Register<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        if clip.is_empty() {
            return;
        }
        let (t, bg) = (self.theme, self.background);
        let ghost = mix(bg, t.green, 0.07);
        let signed = self.text.chars().count() == 6;
        for (i, ch) in self.text.chars().enumerate() {
            let Some(x) = u16::try_from(i * 4)
                .ok()
                .and_then(|dx| clip.x.checked_add(dx))
            else {
                break;
            };
            if x >= clip.right() {
                break;
            }
            let sign = signed && i == 0;
            bitmap_in(buf, clip, x, clip.y, 3, 8, |px, py| {
                if sign {
                    let on = match ch {
                        '+' => PLUS.contains(&(px, py)),
                        '-' => py == 3,
                        _ => false,
                    };
                    return if on {
                        t.green
                    } else if PLUS.contains(&(px, py)) {
                        ghost
                    } else {
                        bg
                    };
                }
                let hit = |s: char| segment_pixels(s).contains(&(px, py));
                if segments(ch).chars().any(hit) {
                    t.green
                } else if "abcdefg".chars().any(hit) {
                    ghost
                } else {
                    bg
                }
            });
        }
    }
}

/// Pixels of the plus sign in a 3×7 glyph.
const PLUS: [(usize, usize); 5] = [(1, 2), (0, 3), (1, 3), (2, 3), (1, 4)];

/// Which segments each glyph lights.
fn segments(ch: char) -> &'static str {
    match ch {
        '0' => "abcdef",
        '1' => "bc",
        '2' => "abged",
        '3' => "abgcd",
        '4' => "fgbc",
        '5' => "afgcd",
        '6' => "afgedc",
        '7' => "abc",
        '8' => "abcdefg",
        '9' => "abcdfg",
        '-' => "g",
        _ => "",
    }
}

/// Pixels of each segment in a 3×7 glyph.
fn segment_pixels(seg: char) -> &'static [(usize, usize)] {
    match seg {
        'a' => &[(0, 0), (1, 0), (2, 0)],
        'b' => &[(2, 0), (2, 1), (2, 2), (2, 3)],
        'c' => &[(2, 3), (2, 4), (2, 5), (2, 6)],
        'd' => &[(0, 6), (1, 6), (2, 6)],
        'e' => &[(0, 3), (0, 4), (0, 5), (0, 6)],
        'f' => &[(0, 0), (0, 1), (0, 2), (0, 3)],
        'g' => &[(0, 3), (1, 3), (2, 3)],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    #[test]
    fn width_is_four_cells_per_character_less_the_last_gap() {
        let t = Theme::default();
        assert_eq!(Register::new(&t, "64").width(), 7);
        assert_eq!(Register::new(&t, "+35 42").width(), 23);
        assert_eq!(Register::new(&t, "").width(), 0);
    }

    #[test]
    fn snapshots() {
        snapshot_flavors("register", 24, 12, |t, _, buf| {
            Register::new(t, "+35 42").render(Rect::new(0, 0, 24, 4), buf);
            Register::new(t, "-00145").render(Rect::new(0, 4, 24, 4), buf);
            // An unknown character shows unlit segments.
            Register::new(t, "6x").render(Rect::new(0, 8, 24, 4), buf);
        });
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| Register::new(t, "+01202").render(area, buf));
    }
}
