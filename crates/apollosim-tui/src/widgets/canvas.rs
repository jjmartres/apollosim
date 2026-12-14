//! Half-block pixels: two square pixels per cell, drawn with `▀` (top pixel in the foreground,
//! bottom pixel in the background).
//!
//! [`HalfBlocks`] paints an area from a continuous pixel function; [`Pixels`] is a raster a view
//! draws into, at twice the displayed resolution each way, then puts on screen; [`bitmap`],
//! [`under`] and [`overlay`] are the lower-level helpers other widgets and screens share.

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

/// A raster drawn as half-block pixels, stored at the supersampled resolution: each displayed pixel
/// is the rounded average of a 2×2 block of samples, so a cell holds 2 samples across and 4 down.
///
/// Resizing to an area no larger than the largest so far keeps its memory, so a view can own one
/// and reuse it every frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pixels {
    cols: u16,
    rows: u16,
    samples: Vec<[u8; 3]>,
}

impl Pixels {
    /// An empty raster.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sizes it for `cols`×`rows` cells, every sample black.
    pub fn resize(&mut self, cols: u16, rows: u16) {
        (self.cols, self.rows) = (cols, rows);
        self.samples.clear();
        self.samples.resize(self.width() * self.height(), [0; 3]);
    }

    /// The width, in samples.
    pub fn width(&self) -> usize {
        usize::from(self.cols) * 2
    }

    /// The height, in samples.
    pub fn height(&self) -> usize {
        usize::from(self.rows) * 4
    }

    /// The samples it can hold without taking memory.
    pub fn capacity(&self) -> usize {
        self.samples.capacity()
    }

    /// The sample at (`x`, `y`); `None` outside.
    pub fn get(&self, x: usize, y: usize) -> Option<[u8; 3]> {
        (x < self.width() && y < self.height()).then(|| self.samples[y * self.width() + x])
    }

    /// Sets the sample at (`x`, `y`); ignored outside.
    pub fn set(&mut self, x: usize, y: usize, rgb: [u8; 3]) {
        if x < self.width() && y < self.height() {
            let w = self.width();
            self.samples[y * w + x] = rgb;
        }
    }

    /// Sets the four samples of displayed pixel (`px`, `py`) (x right, y down, `cols` × `2 rows`
    /// of them); nothing outside.
    pub fn set_pixel(&mut self, px: usize, py: usize, rgb: [u8; 3]) {
        let (x, y) = (2 * px, 2 * py);
        if x < self.width() && y < self.height() {
            let w = self.width();
            self.samples[y * w + x] = rgb;
            self.samples[y * w + x + 1] = rgb;
            self.samples[(y + 1) * w + x] = rgb;
            self.samples[(y + 1) * w + x + 1] = rgb;
        }
    }

    /// Sets every sample from `f`, given the sample's centre in displayed pixels (x right, y down,
    /// one unit per displayed pixel, two per cell row).
    pub fn fill(&mut self, f: impl Fn(f64, f64) -> [u8; 3]) {
        let w = self.width();
        for (i, row) in self.samples.chunks_mut(w.max(1)).enumerate() {
            let y = (i as f64 + 0.5) / 2.0;
            for (j, sample) in row.iter_mut().enumerate() {
                *sample = f((j as f64 + 0.5) / 2.0, y);
            }
        }
    }

    /// The displayed pixel (`px`, `py`): the rounded average of its 2×2 samples.
    fn pixel(&self, px: usize, py: usize) -> Color {
        let w = self.width();
        let (a, b) = ((2 * py) * w + 2 * px, (2 * py + 1) * w + 2 * px);
        let s = [
            self.samples[a],
            self.samples[a + 1],
            self.samples[b],
            self.samples[b + 1],
        ];
        let mean = |k: usize| {
            let sum: u16 = s.iter().map(|p| u16::from(p[k])).sum();
            ((sum + 2) / 4) as u8
        };
        Color::Rgb(mean(0), mean(1), mean(2))
    }

    /// Draws it with its top-left cell at (`x`, `y`), two pixels per cell; cells outside the
    /// buffer are skipped.
    pub fn draw(&self, buf: &mut Buffer, x: u16, y: u16) {
        for row in 0..self.rows {
            for col in 0..self.cols {
                let (Some(cx), Some(cy)) = (x.checked_add(col), y.checked_add(row)) else {
                    continue;
                };
                if !buf.area.contains((cx, cy).into()) {
                    continue;
                }
                let (px, py) = (usize::from(col), 2 * usize::from(row));
                buf[(cx, cy)]
                    .set_symbol("▀")
                    .set_fg(self.pixel(px, py))
                    .set_bg(self.pixel(px, py + 1));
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
    fn pixels_hold_two_by_four_samples_a_cell() {
        let mut p = Pixels::new();
        assert_eq!((p.width(), p.height(), p.get(0, 0)), (0, 0, None));
        p.resize(3, 2);
        assert_eq!((p.width(), p.height()), (6, 8));
        assert_eq!(p.get(5, 7), Some([0; 3]));
        assert_eq!(p.get(6, 0), None);
        p.set(5, 7, [1, 2, 3]);
        p.set(6, 7, [9; 3]);
        p.set(0, 8, [9; 3]);
        assert_eq!(p.get(5, 7), Some([1, 2, 3]));
        // Resizing clears; a smaller or equal size keeps the memory.
        let capacity = p.capacity();
        p.resize(3, 2);
        assert_eq!(p.get(5, 7), Some([0; 3]));
        p.resize(1, 1);
        assert_eq!((p.width(), p.height(), p.capacity()), (2, 4, capacity));
        p.resize(0, 5);
        p.fill(|_, _| [7; 3]);
        assert_eq!(p.capacity(), capacity);
    }

    #[test]
    fn pixels_average_two_by_two_samples_rounded() {
        let mut p = Pixels::new();
        p.resize(1, 1);
        // Top pixel: 0, 1, 1, 1 → 0.75 rounds to 1; 10, 11, 10, 10 → 10.25 to 10.
        for (x, y, v) in [
            (0, 0, [0, 10, 255]),
            (1, 0, [1, 11, 255]),
            (0, 1, [1, 10, 254]),
            (1, 1, [1, 10, 254]),
        ] {
            p.set(x, y, v);
        }
        // Bottom pixel: 1, 1, 2, 2 → 1.5 rounds up to 2.
        for (x, y) in [(0, 2), (1, 2)] {
            p.set(x, y, [1; 3]);
        }
        for (x, y) in [(0, 3), (1, 3)] {
            p.set(x, y, [2; 3]);
        }
        let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
        p.draw(&mut buf, 0, 0);
        assert_eq!(buf[(0, 0)].symbol(), "▀");
        assert_eq!(buf[(0, 0)].fg, Color::Rgb(1, 10, 255));
        assert_eq!(buf[(0, 0)].bg, Color::Rgb(2, 2, 2));
    }

    #[test]
    fn pixels_fill_at_sample_centres_and_draw_clipped() {
        let mut p = Pixels::new();
        p.resize(3, 2);
        // Sample centres in displayed pixels: 0.25, 0.75, … across and down.
        p.fill(|x, y| [(x * 4.0) as u8, (y * 4.0) as u8, 0]);
        assert_eq!(p.get(0, 0), Some([1, 1, 0]));
        assert_eq!(p.get(5, 7), Some([11, 15, 0]));
        // Cell (2, 1) holds displayed pixels (2, 2) and (2, 3).
        let mut buf = Buffer::empty(Rect::new(0, 0, 4, 2));
        p.draw(&mut buf, 1, 0);
        assert_eq!(buf[(3, 1)].fg, Color::Rgb(10, 10, 0));
        assert_eq!(buf[(3, 1)].bg, Color::Rgb(10, 14, 0));
        assert_eq!(buf[(0, 0)].symbol(), " ");
        // Partly or wholly outside: clipped, no panic; text over it keeps the pixels.
        p.draw(&mut buf, 3, 1);
        p.draw(&mut buf, u16::MAX, u16::MAX);
        overlay(&mut buf, 1, 0, "LPD", Color::Rgb(200, 0, 0), false);
        assert_eq!(buf[(2, 0)].symbol(), "P");
        assert_eq!(buf[(2, 0)].bg, Color::Rgb(6, 2, 0));
    }

    #[test]
    fn set_pixel_fills_its_four_samples_only() {
        let mut p = Pixels::new();
        p.resize(2, 1);
        p.set_pixel(1, 1, [9, 8, 7]);
        for (x, y) in [(2, 2), (3, 2), (2, 3), (3, 3)] {
            assert_eq!(p.get(x, y), Some([9, 8, 7]));
        }
        assert_eq!(p.get(1, 2), Some([0, 0, 0]));
        assert_eq!(p.get(2, 1), Some([0, 0, 0]));
        // Outside: nothing.
        p.set_pixel(2, 0, [1, 1, 1]);
        p.set_pixel(0, 2, [1, 1, 1]);
        assert!((0..4).all(|x| (0..4).all(|y| p.get(x, y) != Some([1, 1, 1]))));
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
