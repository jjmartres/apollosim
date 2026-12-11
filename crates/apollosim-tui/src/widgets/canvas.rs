//! Half-block pixels: two square pixels per cell, drawn with `▀` (top pixel in the foreground,
//! bottom pixel in the background).
//!
//! [`HalfBlocks`] paints an area from a continuous pixel function; [`bitmap`], [`under`] and
//! [`overlay`] are the lower-level helpers other widgets and screens share.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};

use crate::theme::Theme;

/// Paints a `w`×`h` pixel bitmap with its top-left pixel at cell (`x`, `y`), two pixel rows per
/// cell. With an odd `h`, the bottom half of the last row keeps the colour already visible there.
/// Cells outside the buffer are skipped.
pub fn bitmap(
    buf: &mut Buffer,
    x: u16,
    y: u16,
    w: usize,
    h: usize,
    color: impl Fn(usize, usize) -> Color,
) {
    let clip = buf.area;
    bitmap_in(buf, clip, x, y, w, h, color);
}

/// [`bitmap`] restricted to `clip`.
pub(crate) fn bitmap_in(
    buf: &mut Buffer,
    clip: Rect,
    x: u16,
    y: u16,
    w: usize,
    h: usize,
    color: impl Fn(usize, usize) -> Color,
) {
    for row in 0..h.div_ceil(2) {
        for col in 0..w {
            let (Ok(dx), Ok(dy)) = (u16::try_from(col), u16::try_from(row)) else {
                return;
            };
            let (Some(cx), Some(cy)) = (x.checked_add(dx), y.checked_add(dy)) else {
                continue;
            };
            if !clip.contains((cx, cy).into()) {
                continue;
            }
            let top = color(col, row * 2);
            let bottom = if row * 2 + 1 < h {
                color(col, row * 2 + 1)
            } else {
                under(buf, cx, cy)
            };
            buf[(cx, cy)].set_symbol("▀").set_fg(top).set_bg(bottom);
        }
    }
}

/// The colour visible at a cell: the top pixel of a half-block, otherwise the background.
/// Outside the buffer it is [`Color::Reset`].
pub fn under(buf: &Buffer, x: u16, y: u16) -> Color {
    match buf.cell((x, y)) {
        Some(cell) if cell.symbol() == "▀" => cell.fg,
        Some(cell) => cell.bg,
        None => Color::Reset,
    }
}

/// Writes `text` over pixels, each character on the colour visible behind it. Characters outside
/// the buffer are skipped.
pub fn overlay(buf: &mut Buffer, x: u16, y: u16, text: &str, fg: Color, bold: bool) {
    for (i, ch) in text.chars().enumerate() {
        let Some(x) = u16::try_from(i).ok().and_then(|dx| x.checked_add(dx)) else {
            return;
        };
        if !buf.area.contains((x, y).into()) {
            continue;
        }
        let mut style = Style::new().fg(fg).bg(under(buf, x, y));
        if bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        buf[(x, y)].set_symbol(&ch.to_string()).set_style(style);
    }
}

/// An area painted with half-block pixels from a function of the pixel position.
///
/// The function gets the theme and the pixel coordinates (x right, y down, 0 at the top-left
/// corner of the area, one unit per pixel, two pixels per cell row). Each pixel averages four
/// samples to soften procedural noise; only RGB colours can be averaged.
pub struct HalfBlocks<'a, F> {
    theme: &'a Theme,
    pixel: F,
}

impl<'a, F: Fn(&Theme, f64, f64) -> Color> HalfBlocks<'a, F> {
    /// A canvas painted by `pixel`.
    pub fn new(theme: &'a Theme, pixel: F) -> Self {
        Self { theme, pixel }
    }
}

impl<F: Fn(&Theme, f64, f64) -> Color> Widget for HalfBlocks<'_, F> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        let pixel = |x: f64, y: f64| (self.pixel)(self.theme, x, y);
        for row in 0..clip.height {
            for col in 0..clip.width {
                // Pixel coordinates are relative to the area, not to the clipped part.
                let x = f64::from(clip.x - area.x + col) + 0.5;
                let y = f64::from(clip.y - area.y + row) * 2.0 + 0.5;
                let top = supersample(&pixel, x, y);
                let bottom = supersample(&pixel, x, y + 1.0);
                buf[(clip.x + col, clip.y + row)]
                    .set_symbol("▀")
                    .set_fg(top)
                    .set_bg(bottom);
            }
        }
    }
}

/// Averages four sub-pixel samples to soften procedural noise (RGB colours only).
fn supersample(pixel: &impl Fn(f64, f64) -> Color, x: f64, y: f64) -> Color {
    let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
    for (dx, dy) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
        if let Color::Rgb(pr, pg, pb) = pixel(x + dx, y + dy) {
            r += f64::from(pr);
            g += f64::from(pg);
            b += f64::from(pb);
        }
    }
    Color::Rgb((r / 4.0) as u8, (g / 4.0) as u8, (b / 4.0) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        theme::mix,
        widgets::test_support::{snapshot_flavors, stays_inside},
    };
    use ratatui::style::Style;

    #[test]
    fn under_reads_the_top_pixel_or_the_background() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 2, 1));
        buf[(0, 0)]
            .set_symbol("▀")
            .set_fg(Color::Rgb(1, 2, 3))
            .set_bg(Color::Rgb(4, 5, 6));
        buf[(1, 0)]
            .set_symbol("x")
            .set_fg(Color::Rgb(7, 8, 9))
            .set_bg(Color::Rgb(10, 11, 12));
        assert_eq!(under(&buf, 0, 0), Color::Rgb(1, 2, 3));
        assert_eq!(under(&buf, 1, 0), Color::Rgb(10, 11, 12));
        assert_eq!(under(&buf, 5, 5), Color::Reset);
    }

    #[test]
    fn bitmap_with_an_odd_height_keeps_what_is_behind_the_last_half_row() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 2, 2));
        buf.set_style(buf.area, Style::new().bg(Color::Rgb(9, 9, 9)));
        bitmap(&mut buf, 0, 0, 2, 3, |x, y| Color::Rgb(x as u8, y as u8, 0));
        assert_eq!(buf[(1, 0)].fg, Color::Rgb(1, 0, 0));
        assert_eq!(buf[(1, 0)].bg, Color::Rgb(1, 1, 0));
        assert_eq!(buf[(0, 1)].fg, Color::Rgb(0, 2, 0));
        assert_eq!(buf[(0, 1)].bg, Color::Rgb(9, 9, 9));
        // Partly outside the buffer: clipped, no panic.
        bitmap(&mut buf, 1, 1, 5, 5, |_, _| Color::Rgb(0, 0, 0));
    }

    #[test]
    fn overlay_keeps_the_pixels_behind_the_text() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
        bitmap(&mut buf, 0, 0, 4, 2, |_, _| Color::Rgb(5, 5, 5));
        overlay(&mut buf, 1, 0, "EARTHRISE", Color::Rgb(200, 0, 0), true);
        assert_eq!(buf[(1, 0)].symbol(), "E");
        assert_eq!(buf[(1, 0)].bg, Color::Rgb(5, 5, 5));
        assert_eq!(buf[(3, 0)].symbol(), "R");
    }

    #[test]
    fn snapshots() {
        snapshot_flavors("half_blocks", 12, 3, |t, area, buf| {
            HalfBlocks::new(t, |t: &Theme, x, y| {
                mix(mix(t.blue, t.red, x / 12.0), t.void(), y / 6.0)
            })
            .render(area, buf);
        });
    }

    #[test]
    fn stays_inside_its_area() {
        stays_inside(|t, area, buf| {
            HalfBlocks::new(t, |t: &Theme, _, _| t.glow()).render(area, buf)
        });
    }
}
