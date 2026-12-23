//! The LM's alignment optical telescope on the lunar surface (APS-124), in place of the
//! commander's window: the 60° field of the detent, the stars in it, the reticle's cursor line
//! and spiral drawn at their counters, and a footer with the detent and the counters.
//!
//! The field is drawn as the simulation places it ([`apollosim_sim::aot::Aot::field`]): each star
//! at its angle from the optic axis and its polar angle about it, the polar reference (R59's
//! OA × X) up. The cursor line runs through the centre at the polar angle its counter reads
//! (cursor − azimuth − 90°, R59's convention), the spiral turns 30° of polar angle for each 2.5°
//! from the centre (spiral − azimuth − 90° − 12·separation): a star sits on both when the counters
//! read its cursor and spiral.

use apollosim_sim::{aot::FieldStar, stars::code_label};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use super::{Pixels, canvas::overlay};
use crate::theme::Theme;

/// The half field, degrees.
const HALF_FIELD: f64 = 30.0;

/// What the AOT shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AotScene<'a> {
    /// The detent, 1 to 6, and its name.
    pub detent: (u8, &'a str),
    /// The detent's azimuth, degrees.
    pub azimuth: f64,
    /// The cursor counter, degrees.
    pub cursor: f64,
    /// The spiral counter, degrees.
    pub spiral: f64,
    /// Coarse steps (1°) rather than fine ones (0.01°).
    pub coarse: bool,
    /// The stars in the field.
    pub stars: &'a [FieldStar],
    /// The navigation star nearest the axis: its name, to label it.
    pub nearest: Option<&'a str>,
}

/// The view through the AOT, into a [`Pixels`] raster.
pub struct AotView<'a> {
    theme: &'a Theme,
    scene: AotScene<'a>,
}

impl<'a> AotView<'a> {
    /// The view of `scene`.
    pub fn new(theme: &'a Theme, scene: AotScene<'a>) -> Self {
        Self { theme, scene }
    }

    /// Draws into `area` of `buf`, painting `pixels`.
    pub fn render(self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        if area.width < 8 || area.height < 4 {
            return;
        }
        let t = self.theme;
        let s = self.scene;
        pixels.resize(area.width, area.height);
        // One row of text for the footer, one for the header.
        let (width, height) = (i64::from(area.width), (i64::from(area.height) - 2) * 2);
        let aspect = t.pixel_aspect();
        // Pixels per degree: the field's circle fits the height and the width.
        let radius = (width as f64 / 2.0).min(height as f64 * aspect / 2.0) - 1.0;
        let scale = radius / HALF_FIELD;
        let (cx, cy) = (width as f64 / 2.0, 2.0 + height as f64 / 2.0);
        let at = |sep: f64, polar: f64| -> (i64, i64) {
            let p = polar.to_radians();
            (
                (cx + sep * scale * p.sin()).floor() as i64,
                (cy - sep * scale * p.cos() / aspect).floor() as i64,
            )
        };
        pixels.fill(|_, _| rgb(t.mantle));
        // The field: black inside its circle.
        let rows = (radius / aspect).ceil() as i64;
        for y in (cy as i64 - rows)..=(cy as i64 + rows) {
            for x in (cx as i64 - radius as i64)..=(cx as i64 + radius as i64) {
                let (dx, dy) = (x as f64 + 0.5 - cx, (y as f64 + 0.5 - cy) * aspect);
                if dx * dx + dy * dy <= radius * radius {
                    plot(pixels, (x, y), rgb(t.crust));
                }
            }
        }
        // The reticle: the cursor line across the field, the spiral from the centre out.
        let line = s.cursor - s.azimuth - 90.0;
        let steps = (radius * 2.0).ceil() as i64;
        for k in -steps..=steps {
            let sep = HALF_FIELD * k as f64 / steps as f64;
            plot(
                pixels,
                at(sep.abs(), line + if sep < 0.0 { 180.0 } else { 0.0 }),
                rgb(t.green),
            );
        }
        for k in 0..=steps * 4 {
            let sep = HALF_FIELD * k as f64 / (steps * 4) as f64;
            let polar = s.spiral - s.azimuth - 90.0 - 12.0 * sep;
            plot(pixels, at(sep, polar), rgb(t.teal));
        }
        let mut labels = Vec::new();
        for star in s.stars.iter().rev() {
            let p = at(star.separation, star.polar);
            let colour = match star.number {
                Some(_) => t.rosewater,
                None if star.magnitude < 1.5 => t.text,
                None if star.magnitude < 2.5 => t.subtext0,
                None => t.overlay1,
            };
            plot(pixels, p, rgb(colour));
            if let Some(n) = star.number {
                labels.push((p, format!("{:02}", code_label(n))));
            }
        }
        pixels.draw(buf, area.x, area.y);
        for ((x, y), code) in labels {
            let (x, y) = (x + 2, y / 2);
            if let (Ok(dx), Ok(dy)) = (u16::try_from(x), u16::try_from(y))
                && dy > 0
                && dy + 1 < area.height
            {
                overlay(buf, area.x + dx, area.y + dy, &code, t.peach, true);
            }
        }
        let header = match s.nearest {
            Some(name) => format!("DETENT {} {} · {name}", s.detent.0, s.detent.1),
            None => format!("DETENT {} {}", s.detent.0, s.detent.1),
        };
        overlay(buf, area.x + 1, area.y, &header, t.subtext1, false);
        let footer = format!(
            "CURSOR {:6.2}° SPIRAL {:6.2}° {}",
            s.cursor,
            s.spiral,
            if s.coarse { "COARSE" } else { "FINE" }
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

    fn rigel() -> FieldStar {
        FieldStar {
            number: Some(10),
            magnitude: 1.0,
            separation: 10.0,
            polar: 90.0,
            reticle: (0.0, 0.0),
        }
    }

    #[test]
    fn the_aot_shows_the_detent_the_counters_and_a_labelled_star() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 60, 24);
        let mut buf = Buffer::empty(area);
        let stars = [rigel()];
        let scene = AotScene {
            detent: (6, "left rear"),
            azimuth: -120.0,
            cursor: 146.21,
            spiral: 290.63,
            coarse: false,
            stars: &stars,
            nearest: Some("Rigel (10)"),
        };
        AotView::new(&t, scene).render(area, &mut buf, &mut Pixels::new());
        let s = screen(&buf);
        assert!(s.contains("DETENT 6 left rear · Rigel (10)"), "{s}");
        assert!(s.contains("CURSOR 146.21° SPIRAL 290.63° FINE"), "{s}");
        assert!(s.contains("12"), "Rigel's code, octal: {s}");
        // The reticle is drawn in green (cursor) and teal (spiral).
        let colour = |c: Color| {
            buf.content()
                .iter()
                .filter(|cell| cell.fg == c || cell.bg == c)
                .count()
        };
        assert!(colour(t.green) > 10 && colour(t.teal) > 10);
    }

    #[test]
    fn the_cursor_line_crosses_a_star_its_counter_reads() {
        // Rigel at polar 90° (right of the centre), the detent at azimuth 0: R59's cursor reads
        // 90° + 0° + 90° = 180°, and the line then runs through it.
        let t = Theme::default();
        let area = Rect::new(0, 0, 40, 22);
        let stars = [rigel()];
        let mut on = Buffer::empty(area);
        let scene = AotScene {
            detent: (2, "front"),
            azimuth: 0.0,
            cursor: 180.0,
            spiral: 0.0,
            coarse: true,
            stars: &stars,
            nearest: None,
        };
        let mut pixels = Pixels::new();
        AotView::new(&t, scene).render(area, &mut on, &mut pixels);
        // The row through the centre is the cursor line: green both sides of the centre.
        let row = (area.height - 2) / 2 + 1;
        let greens = (0..area.width)
            .filter(|&x| [on[(x, row)].fg, on[(x, row)].bg].contains(&t.green))
            .count();
        assert!(greens > 20, "{greens}");
        let mut tiny = Buffer::empty(Rect::new(0, 0, 5, 3));
        AotView::new(&t, scene).render(tiny.area, &mut tiny, &mut Pixels::new());
    }
}
