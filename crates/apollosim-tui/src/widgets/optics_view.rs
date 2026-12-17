//! The command module's optics (APS-112): the scanning telescope's wide field or the sextant's
//! narrow one, as the simulation projects the sky into it, in place of the trajectory map.
//!
//! The view is drawn from what [`apollosim_sim::optics::view`] sees: background stars dimmer by
//! magnitude, the 37 navigation stars bright and labelled with their DSKY codes (octal), the
//! Earth, the Moon and the Sun as discs to scale (a pixel at least), the reticle at the centre
//! and a footer with the shaft and trunnion angles and the optics mode.

use apollosim_agc::io::OpticsMode;
use apollosim_sim::{
    optics::{Body, Seen},
    stars::code_label,
};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use super::{Pixels, canvas::overlay};
use crate::theme::Theme;

/// What the optics show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpticsScene<'a> {
    /// The field across the view's width, rad.
    pub field: f64,
    /// What is in the field.
    pub seen: &'a [Seen],
    /// The shaft angle, rad.
    pub shaft: f64,
    /// The trunnion angle, rad.
    pub trunnion: f64,
    /// The optics mode switch.
    pub mode: OpticsMode,
}

/// The view through the telescope or the sextant, into a [`Pixels`] raster.
pub struct OpticsView<'a> {
    theme: &'a Theme,
    scene: OpticsScene<'a>,
}

impl<'a> OpticsView<'a> {
    /// The view of `scene`.
    pub fn new(theme: &'a Theme, scene: OpticsScene<'a>) -> Self {
        Self { theme, scene }
    }

    /// Draws into `area` of `buf`, painting `pixels`.
    pub fn render(self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        if area.width < 4 || area.height < 2 {
            return;
        }
        let t = self.theme;
        let s = self.scene;
        pixels.resize(area.width, area.height);
        let (width, height) = (i64::from(area.width), i64::from(area.height) * 2);
        let scale = s.field / width as f64;
        pixels.fill(|_, _| rgb(t.crust));
        let at = |p: [f64; 2]| -> (i64, i64) {
            (
                (width as f64 / 2.0 + p[0] / scale).floor() as i64,
                (height as f64 / 2.0 - p[1] / scale).floor() as i64,
            )
        };
        let mut labels = Vec::new();
        for seen in s.seen {
            match *seen {
                Seen::Body {
                    body,
                    radius,
                    at: p,
                } => {
                    let colour = match body {
                        Body::Earth => t.blue,
                        Body::Moon => t.subtext1,
                        Body::Sun => t.yellow,
                    };
                    let r = (radius / scale).round().clamp(0.0, (width + height) as f64) as i64;
                    disc(pixels, at(p), r, rgb(colour));
                }
                Seen::Star { magnitude, at: p } => {
                    let colour = if magnitude < 1.5 {
                        t.text
                    } else if magnitude < 2.5 {
                        t.subtext0
                    } else {
                        t.overlay1
                    };
                    plot(pixels, at(p), rgb(colour));
                }
                Seen::Navigation { star, at: p } => {
                    plot(pixels, at(p), rgb(t.rosewater));
                    labels.push((at(p), code_label(star)));
                }
            }
        }
        // The reticle: a cross with its centre left open.
        let (cx, cy) = (width / 2, height / 2);
        let arm = (width.min(height) / 6).max(3);
        for d in 2..=arm {
            for p in [(cx + d, cy), (cx - d, cy), (cx, cy + d), (cx, cy - d)] {
                plot(pixels, p, rgb(t.green));
            }
        }
        pixels.draw(buf, area.x, area.y);
        for ((x, y), code) in labels {
            let (x, y) = (x + 2, y / 2);
            if let (Ok(dx), Ok(dy)) = (u16::try_from(x), u16::try_from(y))
                && dy < area.height
            {
                overlay(
                    buf,
                    area.x + dx,
                    area.y + dy,
                    &format!("{code:02}"),
                    t.peach,
                    true,
                );
            }
        }
        let footer = format!(
            "SFT {:7.2}° TRN {:6.3}° {}",
            s.shaft.to_degrees(),
            s.trunnion.to_degrees(),
            s.mode.name()
        );
        overlay(
            buf,
            area.x + 1,
            area.y + area.height - 1,
            &footer,
            t.subtext0,
            false,
        );
    }
}

/// A displayed pixel at `(x, y)`, if in the raster.
fn plot(pixels: &mut Pixels, (x, y): (i64, i64), c: [u8; 3]) {
    if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) {
        pixels.set_pixel(x, y, c);
    }
}

/// A disc of radius `r` displayed pixels around `centre`, clipped to the raster.
fn disc(pixels: &mut Pixels, centre: (i64, i64), r: i64, c: [u8; 3]) {
    let (w, h) = (pixels.width() as i64 / 2, pixels.height() as i64 / 2);
    for y in (centre.1 - r).max(0)..=(centre.1 + r).min(h - 1) {
        for x in (centre.0 - r).max(0)..=(centre.0 + r).min(w - 1) {
            let (dx, dy) = (x - centre.0, y - centre.1);
            if dx * dx + dy * dy <= r * r {
                plot(pixels, (x, y), c);
            }
        }
    }
}

fn rgb(c: Color) -> [u8; 3] {
    match c {
        Color::Rgb(r, g, b) => [r, g, b],
        _ => [0, 0, 0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(buf: &Buffer) -> String {
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    #[test]
    fn the_sextant_shows_a_labelled_star_the_reticle_and_the_angles() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 60, 20);
        let mut buf = Buffer::empty(area);
        let seen = [
            Seen::Navigation {
                star: 30,
                at: [0.002, 0.001],
            },
            Seen::Star {
                magnitude: 3.0,
                at: [-0.01, 0.0],
            },
        ];
        let scene = OpticsScene {
            field: 1.8_f64.to_radians(),
            seen: &seen,
            shaft: 235.5_f64.to_radians() - std::f64::consts::TAU,
            trunnion: 32.2_f64.to_radians(),
            mode: OpticsMode::Manual,
        };
        OpticsView::new(&t, scene).render(area, &mut buf, &mut Pixels::new());
        let s = screen(&buf);
        assert!(s.contains("36"), "Vega's code, octal: {s}");
        assert!(s.contains("SFT") && s.contains("-124.50°") && s.contains("32.200°"));
        assert!(s.contains("MANUAL"), "{s}");
        // The reticle is green, its arms through the centre's row and column.
        let green = |x: u16, y: u16| [buf[(x, y)].fg, buf[(x, y)].bg].contains(&t.green);
        assert!(green(33, 10) && green(27, 10), "arms across");
        assert!((5..=8).any(|y| green(30, y)), "arm up");
    }

    #[test]
    fn the_bodies_are_discs_and_a_tiny_area_is_left_alone() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 40, 12);
        let mut buf = Buffer::empty(area);
        let seen = [Seen::Body {
            body: Body::Earth,
            radius: 0.2,
            at: [0.0, 0.0],
        }];
        let scene = OpticsScene {
            field: 1.0,
            seen: &seen,
            shaft: 0.0,
            trunnion: 0.0,
            mode: OpticsMode::Cmc,
        };
        OpticsView::new(&t, scene).render(area, &mut buf, &mut Pixels::new());
        let blue = buf
            .content()
            .iter()
            .filter(|c| c.fg == t.blue || c.bg == t.blue)
            .count();
        // A disc 0.2 rad in radius across 1 rad: about 8 cells wide.
        assert!(blue > 20, "{blue}");
        let mut tiny = Buffer::empty(Rect::new(0, 0, 3, 1));
        OpticsView::new(&t, scene).render(tiny.area, &mut tiny, &mut Pixels::new());
        assert!(screen(&tiny).trim().is_empty());
    }
}
