//! Colour depth: mapping the theme's 24-bit colours to the 256-colour palette for terminals that
//! cannot show 24-bit colour.
//!
//! Widgets always draw with full colours; once the frame is drawn, [`reduce`] replaces every RGB
//! colour with the nearest entry of the xterm palette, from 16 to 255: the 6×6×6 colour cube and
//! the 24-step grey ramp. Entries 0 to 15 are never used, because each terminal defines its own.

use ratatui::{buffer::Buffer, style::Color};

/// How many colours the terminal can show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorDepth {
    /// 24-bit colour: colours are sent as they are.
    #[default]
    TrueColor,
    /// The 256-colour palette: RGB colours are mapped to entries 16–255.
    Palette256,
}

/// The nearest palette entry (16–255) to an RGB colour; other colours are returned unchanged.
///
/// The 6×6×6 cube is searched channel by channel, which is exact for the squared RGB distance;
/// the grey ramp is searched at the channel mean, also exact. The closer of the two wins, the cube
/// on a tie.
pub fn nearest_256(color: Color) -> Color {
    let Color::Rgb(r, g, b) = color else {
        return color;
    };
    let [(ri, rv), (gi, gv), (bi, bv)] = [r, g, b].map(cube_level);
    // Greys are 8, 18, … 238 for entries 232 to 255: the step nearest to the mean, i.e.
    // round((sum / 3 − 8) / 10) = round((sum − 24) / 30).
    let sum = u16::from(r) + u16::from(g) + u16::from(b);
    let step = u8::try_from((sum.saturating_sub(24) + 15) / 30)
        .unwrap_or(u8::MAX)
        .min(23);
    let grey = 8 + 10 * step;
    let rgb = (r, g, b);
    if distance(rgb, (rv, gv, bv)) <= distance(rgb, (grey, grey, grey)) {
        Color::Indexed(16 + 36 * ri + 6 * gi + bi)
    } else {
        Color::Indexed(232 + step)
    }
}

/// Maps every colour of `buf` for `depth` (nothing to do in [`ColorDepth::TrueColor`]).
pub fn reduce(buf: &mut Buffer, depth: ColorDepth) {
    if depth == ColorDepth::TrueColor {
        return;
    }
    for cell in &mut buf.content {
        cell.fg = nearest_256(cell.fg);
        cell.bg = nearest_256(cell.bg);
    }
}

/// Levels of the colour cube, per channel.
const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

/// The index (0–5) and value of the cube level nearest to `v`.
fn cube_level(v: u8) -> (u8, u8) {
    // Midpoints between levels: 47.5, 115, 155, 195, 235.
    let i = match v {
        0..=47 => 0,
        48..=114 => 1,
        115..=154 => 2,
        155..=194 => 3,
        195..=234 => 4,
        _ => 5,
    };
    (i, LEVELS[usize::from(i)])
}

fn distance((r, g, b): (u8, u8, u8), (pr, pg, pb): (u8, u8, u8)) -> u32 {
    let d = |a: u8, b: u8| u32::from(a.abs_diff(b)).pow(2);
    d(r, pr) + d(g, pg) + d(b, pb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Flavor, Theme};
    use ratatui::{layout::Rect, style::Style};

    /// The RGB value of palette entry `i` (16–255), as xterm defines it.
    fn palette(i: u8) -> (u8, u8, u8) {
        const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
        if i >= 232 {
            let g = 8 + 10 * (i - 232);
            (g, g, g)
        } else {
            let i = i - 16;
            (
                LEVELS[usize::from(i / 36)],
                LEVELS[usize::from(i / 6 % 6)],
                LEVELS[usize::from(i % 6)],
            )
        }
    }

    fn distance((r, g, b): (u8, u8, u8), (pr, pg, pb): (u8, u8, u8)) -> i32 {
        let d = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
        d(r, pr) + d(g, pg) + d(b, pb)
    }

    /// The smallest distance from `rgb` to any entry 16–255.
    fn best(rgb: (u8, u8, u8)) -> i32 {
        (16..=255).map(|i| distance(rgb, palette(i))).min().unwrap()
    }

    fn check(rgb: (u8, u8, u8)) {
        let Color::Indexed(i) = nearest_256(Color::Rgb(rgb.0, rgb.1, rgb.2)) else {
            panic!("{rgb:?} not mapped to an index");
        };
        assert!(i >= 16, "{rgb:?} → {i}");
        assert_eq!(distance(rgb, palette(i)), best(rgb), "{rgb:?} → {i}");
    }

    #[test]
    fn every_theme_colour_maps_to_its_nearest_entry() {
        for flavor in Flavor::ALL {
            let t = Theme::new(flavor);
            for c in [
                t.crust,
                t.mantle,
                t.base,
                t.surface0,
                t.surface1,
                t.surface2,
                t.overlay0,
                t.overlay1,
                t.subtext0,
                t.subtext1,
                t.text,
                t.rosewater,
                t.flamingo,
                t.pink,
                t.mauve,
                t.red,
                t.maroon,
                t.peach,
                t.yellow,
                t.green,
                t.teal,
                t.sky,
                t.sapphire,
                t.blue,
                t.lavender,
            ] {
                let Color::Rgb(r, g, b) = c else {
                    panic!("{c:?}")
                };
                check((r, g, b));
            }
        }
    }

    #[test]
    fn a_grid_of_colours_maps_to_the_nearest_entry() {
        let steps: Vec<u8> = (0..=16).map(|i| (i * 255 / 16) as u8).collect();
        for &r in &steps {
            for &g in &steps {
                for &b in &steps {
                    check((r, g, b));
                }
            }
        }
        // Every palette entry maps to itself (or an equally near twin).
        for i in 16..=255 {
            check(palette(i));
        }
    }

    #[test]
    fn non_rgb_colours_are_kept() {
        for c in [
            Color::Reset,
            Color::Indexed(3),
            Color::Indexed(200),
            Color::Red,
        ] {
            assert_eq!(nearest_256(c), c);
        }
    }

    fn sample() -> Buffer {
        let t = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 8, 2));
        buf.set_style(buf.area, Style::new().fg(t.text).bg(t.base));
        buf[(0, 0)].set_style(Style::new().fg(Color::Reset).bg(Color::Indexed(9)));
        buf
    }

    #[test]
    fn reduce_maps_every_cell_in_256_colours_only() {
        let mut buf = sample();
        reduce(&mut buf, ColorDepth::TrueColor);
        assert_eq!(buf, sample());
        reduce(&mut buf, ColorDepth::Palette256);
        for cell in buf.content() {
            for c in [cell.fg, cell.bg] {
                assert!(!matches!(c, Color::Rgb(..)), "{c:?}");
            }
        }
        assert_eq!(
            (buf[(0, 0)].fg, buf[(0, 0)].bg),
            (Color::Reset, Color::Indexed(9))
        );
        assert_eq!(buf[(1, 1)].fg, nearest_256(Theme::default().text));
    }

    /// SC-005: a full 160×48 screen in well under a millisecond. Run in release:
    /// `cargo test --release -p apollosim-tui reduce_is_fast -- --ignored`.
    #[test]
    #[ignore = "timing; run in release"]
    fn reduce_is_fast() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 160, 48);
        let mut buf = Buffer::empty(area);
        for y in 0..48 {
            for x in 0..160 {
                buf[(x, y)]
                    .set_fg(Color::Rgb(x as u8, y as u8 * 5, 200))
                    .set_bg(t.base);
            }
        }
        let runs = 100;
        let start = std::time::Instant::now();
        for _ in 0..runs {
            let mut b = buf.clone();
            reduce(&mut b, ColorDepth::Palette256);
            std::hint::black_box(b);
        }
        let each = start.elapsed() / runs;
        println!("reduce 160×48: {each:?}");
        assert!(each < std::time::Duration::from_millis(1), "{each:?}");
    }
}
