//! The translunar cruise (APS-104): the view out of the window replaced by a map of the
//! trajectory, the Earth at its centre, the Moon and the path flown; the SPS and EMS panel.
//!
//! The map is the plane of the Earth–Moon motion seen from its north, drawn to scale from the
//! points the caller projects into it (metres, Earth-centred): the Earth and the Moon as discs a
//! few pixels across (not to scale), the path flown as a trail, the spacecraft as a bright dot.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

use super::{Gauge, Pixels, put};
use crate::theme::Theme;

/// What the map shows, in metres in the plane of the map (x right, y up), Earth-centred.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CruiseScene<'a> {
    /// The path flown so far.
    pub trail: &'a [[f64; 2]],
    /// The spacecraft now.
    pub craft: [f64; 2],
    /// The Moon now.
    pub moon: [f64; 2],
    /// The Moon at the end of the phase, where the spacecraft is headed.
    pub moon_at_end: [f64; 2],
}

/// The map of the trajectory, into a [`Pixels`] raster.
pub struct CruiseMap<'a> {
    theme: &'a Theme,
    scene: CruiseScene<'a>,
}

impl<'a> CruiseMap<'a> {
    /// The map of `scene`.
    pub fn new(theme: &'a Theme, scene: CruiseScene<'a>) -> Self {
        Self { theme, scene }
    }

    /// The metres a displayed pixel's width spans, so that the Earth, the Moon's two places and
    /// the spacecraft all fit with a margin; `height` is the drawing's height in pixel widths.
    fn scale(&self, width: usize, height: f64) -> f64 {
        let s = &self.scene;
        let reach = [s.craft, s.moon, s.moon_at_end]
            .iter()
            .chain(s.trail)
            .map(|p| p[0].abs().max(p[1].abs() * width as f64 / height.max(1.0)))
            .fold(7.0e6_f64, f64::max);
        reach * 1.1 / (width as f64 / 2.0).max(1.0)
    }

    /// Draws into `area` of `buf`, painting `pixels`.
    pub fn render(self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        if area.width < 4 || area.height < 2 {
            return;
        }
        pixels.resize(area.width, area.height);
        let (width, height) = (usize::from(area.width), usize::from(area.height) * 2);
        let t = self.theme;
        // A pixel row is `aspect` pixel widths tall on screen (APS-116).
        let aspect = t.pixel_aspect();
        let scale = self.scale(width, height as f64 * aspect);
        let background = rgb(t.crust);
        pixels.fill(|_, _| background);
        let at = |p: [f64; 2]| -> (i64, i64) {
            let x = width as f64 / 2.0 + p[0] / scale;
            let y = height as f64 / 2.0 - p[1] / (scale * aspect);
            (x.floor() as i64, y.floor() as i64)
        };
        let s = self.scene;
        // The Moon's place at the end, faint: where the trajectory is aimed.
        disc(pixels, at(s.moon_at_end), 1, aspect, rgb(t.surface1));
        for p in s.trail {
            plot(pixels, at(*p), rgb(t.overlay1));
        }
        disc(pixels, at([0.0, 0.0]), 2, aspect, rgb(t.blue));
        disc(pixels, at(s.moon), 1, aspect, rgb(t.subtext1));
        plot(pixels, at(s.craft), rgb(t.yellow));
        pixels.draw(buf, area.x, area.y);
        let label = Style::new().fg(t.subtext0).bg(t.crust);
        let cell = |p: [f64; 2]| {
            let (x, y) = at(p);
            (x, y / 2)
        };
        for (p, name) in [([0.0, 0.0], "EARTH"), (s.moon, "MOON")] {
            let (x, y) = cell(p);
            let (x, y) = (x + 2, y + 1);
            if let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) {
                put(buf, area, area.x + x, area.y + y, name, label);
            }
        }
    }
}

/// What the lunar orbit map shows (APS-122), in metres in the orbit's plane (x right, y up),
/// Moon-centred.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LunarScene<'a> {
    /// The path flown so far.
    pub trail: &'a [[f64; 2]],
    /// The spacecraft now.
    pub craft: [f64; 2],
    /// The Moon's radius, m.
    pub radius: f64,
    /// The direction of the Earth, a unit vector in the plane (or zero, out of it).
    pub earth: [f64; 2],
}

/// The orbit about the Moon (APS-122), seen from the orbit's pole: the Moon to scale, the path
/// flown, the spacecraft and the side the Earth is on, into a [`Pixels`] raster.
pub struct LunarMap<'a> {
    theme: &'a Theme,
    scene: LunarScene<'a>,
}

impl<'a> LunarMap<'a> {
    /// The map of `scene`.
    pub fn new(theme: &'a Theme, scene: LunarScene<'a>) -> Self {
        Self { theme, scene }
    }

    /// The metres a displayed pixel's width spans, so that the Moon and the path fit.
    fn scale(&self, width: usize, height: f64) -> f64 {
        let s = &self.scene;
        let reach = [s.craft]
            .iter()
            .chain(s.trail)
            .map(|p| p[0].abs().max(p[1].abs() * width as f64 / height.max(1.0)))
            .fold(s.radius * 1.2, f64::max)
            .min(s.radius * 4.0);
        reach * 1.1 / (width as f64 / 2.0).max(1.0)
    }

    /// Draws into `area` of `buf`, painting `pixels`.
    pub fn render(self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        if area.width < 4 || area.height < 2 {
            return;
        }
        pixels.resize(area.width, area.height);
        let (width, height) = (usize::from(area.width), usize::from(area.height) * 2);
        let t = self.theme;
        let aspect = t.pixel_aspect();
        let scale = self.scale(width, height as f64 * aspect);
        let background = rgb(t.crust);
        pixels.fill(|_, _| background);
        let at = |p: [f64; 2]| -> (i64, i64) {
            let x = width as f64 / 2.0 + p[0] / scale;
            let y = height as f64 / 2.0 - p[1] / (scale * aspect);
            (x.floor() as i64, y.floor() as i64)
        };
        let s = self.scene;
        let r = (s.radius / scale).round().max(1.0) as i64;
        disc(pixels, at([0.0, 0.0]), r, aspect, rgb(t.surface2));
        for p in s.trail {
            plot(pixels, at(*p), rgb(t.overlay1));
        }
        plot(pixels, at(s.craft), rgb(t.yellow));
        pixels.draw(buf, area.x, area.y);
        let label = Style::new().fg(t.subtext0).bg(t.crust);
        let (cx, cy) = at([0.0, 0.0]);
        if let (Ok(x), Ok(y)) = (u16::try_from(cx - 2), u16::try_from(cy / 2)) {
            put(buf, area, area.x + x, area.y + y, "MOON", label);
        }
        // The Earth's side, on the map's edge.
        let [ex, ey] = s.earth;
        if ex != 0.0 || ey != 0.0 {
            let half = (width as f64 / 2.0 - 4.0, height as f64 / 4.0 - 1.0);
            let k = (half.0 / ex.abs().max(1e-9)).min(half.1 / ey.abs().max(1e-9));
            let (x, y) = (
                width as f64 / 2.0 + ex * k - 2.0,
                height as f64 / 4.0 - ey * k,
            );
            if let (Ok(x), Ok(y)) = (u16::try_from(x as i64), u16::try_from(y as i64)) {
                put(buf, area, area.x + x, area.y + y, "EARTH", label);
            }
        }
    }
}

/// What the SPS and EMS panel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CruiseReading {
    /// SPS propellant left, percent of the load.
    pub sps: f64,
    /// SM RCS propellant left, percent of the load.
    pub rcs: f64,
    /// Whether the SPS (or before cutoff the S-IVB) burns.
    pub engine: bool,
    /// Whether the S-IVB still carries the stack.
    pub sivb: bool,
    /// The EMS ΔV counter, ft/s.
    pub ems: f64,
    /// Distance from the Earth's centre, n.mi.
    pub earth: f64,
    /// Altitude above the Moon, n.mi.
    pub moon: f64,
    /// Inertial speed, ft/s.
    pub speed: f64,
}

/// The SPS and EMS panel: propellant, engine, the ΔV counter and the distances.
pub struct CruisePanel<'a> {
    theme: &'a Theme,
    reading: CruiseReading,
}

impl<'a> CruisePanel<'a> {
    /// The panel showing `reading`.
    pub fn new(theme: &'a Theme, reading: CruiseReading) -> Self {
        Self { theme, reading }
    }
}

impl Widget for CruisePanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let r = self.reading;
        let rows = [
            Rect { height: 1, ..area },
            Rect {
                y: area.y + 1,
                height: 1,
                ..area
            },
        ];
        Gauge::new(t, "SPS", r.sps / 100.0)
            .color(t.green)
            .render(rows[0].intersection(area), buf);
        Gauge::new(t, "SM RCS", r.rcs / 100.0)
            .color(t.teal)
            .render(rows[1].intersection(area), buf);
        let (engine, colour) = match (r.sivb, r.engine) {
            (true, true) => ("S-IVB  BURNING", t.peach),
            (true, false) => ("S-IVB  ARMED", t.overlay1),
            (false, true) => ("SPS    THRUST ON", t.peach),
            (false, false) => ("SPS    OFF", t.overlay1),
        };
        let lines: [(String, Color); 4] = [
            (engine.to_owned(), colour),
            (format!("EMS ΔV {:+8.1} ft/s", r.ems), t.yellow),
            (format!("EARTH {:>9.0} nmi", r.earth), t.blue),
            (
                format!("MOON  {:>9.0} nmi  V {:>6.0} ft/s", r.moon, r.speed),
                t.subtext1,
            ),
        ];
        for (i, (text, colour)) in (2u16..).zip(lines) {
            put(
                buf,
                area,
                area.x,
                area.y + i,
                &text,
                Style::new().fg(colour),
            );
        }
    }
}

/// What the boost panel shows (APS-121): the Saturn V's flight, then the orbit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoostReading {
    /// The stage flying (`S-IC`, `S-II`, `S-IVB`, `Pad`, `Orbit`).
    pub stage: &'static str,
    /// The engines lit.
    pub engines: u8,
    /// The altitude, n.mi.
    pub altitude: f64,
    /// The inertial velocity, ft/s.
    pub velocity: f64,
    /// The altitude rate, ft/s.
    pub altitude_rate: f64,
    /// The sensed acceleration, g.
    pub acceleration: f64,
    /// The abort mode, `None` in orbit.
    pub abort_mode: Option<&'static str>,
    /// The next event and the seconds to it.
    pub next: Option<(&'static str, f64)>,
    /// In orbit: the apogee and perigee, n.mi.
    pub orbit: Option<(f64, f64)>,
}

/// The boost panel: the acceleration gauge, the stage, altitude, velocity, the abort mode and
/// the next event; in orbit the apogee and perigee.
pub struct BoostPanel<'a> {
    theme: &'a Theme,
    reading: BoostReading,
}

impl<'a> BoostPanel<'a> {
    /// The panel showing `reading`.
    pub fn new(theme: &'a Theme, reading: BoostReading) -> Self {
        Self { theme, reading }
    }
}

impl Widget for BoostPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let r = self.reading;
        Gauge::new(t, "ACCEL g/4", (r.acceleration / 4.0).clamp(0.0, 1.0))
            .color(t.peach)
            .render(Rect { height: 1, ..area }.intersection(area), buf);
        let engines = match r.engines {
            0 => "engines off".to_owned(),
            1 => "1 engine".to_owned(),
            n => format!("{n} engines"),
        };
        let mut lines: Vec<(String, Color)> = vec![
            (
                format!("{:<6} {engines}  {:.2} g", r.stage, r.acceleration),
                t.peach,
            ),
            (
                format!(
                    "ALT {:>7.1} nmi  HDOT {:>+6.0} ft/s",
                    r.altitude, r.altitude_rate
                ),
                t.blue,
            ),
            (format!("VI  {:>7.0} ft/s", r.velocity), t.sapphire),
        ];
        match (r.abort_mode, r.orbit) {
            (Some(mode), _) => lines.push((format!("ABORT MODE {mode}"), t.yellow)),
            (None, Some((ha, hp))) => {
                lines.push((format!("ORBIT {ha:.1} × {hp:.1} nmi"), t.green));
            }
            (None, None) => {}
        }
        if let Some((event, seconds)) = r.next {
            let s = seconds.max(0.0).round() as u32;
            lines.push((
                format!("NEXT {event} in {}:{:02}", s / 60, s % 60),
                t.subtext1,
            ));
        }
        for (i, (text, colour)) in (1u16..).zip(lines) {
            put(
                buf,
                area,
                area.x,
                area.y + i,
                &text,
                Style::new().fg(colour),
            );
        }
    }
}

/// Sets displayed pixel (`x`, `y`); nothing outside the raster.
fn plot(pixels: &mut Pixels, (x, y): (i64, i64), c: [u8; 3]) {
    if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) {
        pixels.set_pixel(x, y, c);
    }
}

/// A disc of radius `r` pixel widths around `centre`, round on screen where a pixel row is
/// `aspect` pixel widths tall.
fn disc(pixels: &mut Pixels, centre: (i64, i64), r: i64, aspect: f64, c: [u8; 3]) {
    let rows = (r as f64 / aspect).round() as i64;
    for dy in -rows..=rows {
        let y = dy as f64 * aspect;
        for dx in -r..=r {
            if (dx * dx) as f64 + y * y <= (r * r) as f64 + 1e-9 {
                plot(pixels, (centre.0 + dx, centre.1 + dy), c);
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

    /// The displayed pixels a disc of radius `r` covers at `aspect`: (columns, rows).
    fn disc_extent(r: i64, aspect: f64) -> (usize, usize) {
        let mut pixels = Pixels::new();
        pixels.resize(20, 10);
        disc(&mut pixels, (10, 10), r, aspect, [255, 255, 255]);
        let lit: Vec<(usize, usize)> = (0..20)
            .flat_map(|x| (0..20).map(move |y| (x, y)))
            .filter(|&(x, y)| pixels.get(2 * x, 2 * y) == Some([255, 255, 255]))
            .collect();
        let span = |v: Vec<usize>| v.iter().max().unwrap() - v.iter().min().unwrap() + 1;
        (
            span(lit.iter().map(|p| p.0).collect()),
            span(lit.iter().map(|p| p.1).collect()),
        )
    }

    #[test]
    fn discs_are_round_on_screen_whatever_the_cell_ratio() {
        // Square pixels: as many rows as columns.
        assert_eq!(disc_extent(2, 1.0), (5, 5));
        assert_eq!(disc_extent(1, 1.0), (3, 3));
        // Cells 2.57 times taller than wide: pixel rows 1.285 widths tall, so fewer rows.
        assert_eq!(disc_extent(2, 1.285), (5, 3));
        let (columns, rows) = disc_extent(6, 1.285);
        assert!(
            (rows as f64 * 1.285 - columns as f64).abs() <= 1.5,
            "{columns}×{rows}"
        );
    }

    fn screen(buf: &Buffer) -> String {
        buf.content().iter().map(|c| c.symbol()).collect()
    }

    fn boost() -> BoostReading {
        BoostReading {
            stage: "S-II",
            engines: 5,
            altitude: 56.3,
            velocity: 9_683.0,
            altitude_rate: 1_972.0,
            acceleration: 1.85,
            abort_mode: Some("II"),
            next: Some(("S-II centre cutoff", 258.6)),
            orbit: None,
        }
    }

    #[test]
    fn the_boost_panel_reads_the_flight_then_the_orbit() {
        let area = Rect::new(0, 0, 40, 7);
        let mut buf = Buffer::empty(area);
        let t = Theme::default();
        BoostPanel::new(&t, boost()).render(area, &mut buf);
        let s = screen(&buf);
        assert!(s.contains("S-II   5 engines  1.85 g"), "{s}");
        assert!(s.contains("ABORT MODE II") && s.contains("NEXT S-II centre cutoff in 4:19"));
        let mut buf = Buffer::empty(area);
        let orbit = BoostReading {
            stage: "Orbit",
            engines: 0,
            abort_mode: None,
            next: None,
            orbit: Some((103.1, 101.7)),
            acceleration: 0.0,
            ..boost()
        };
        BoostPanel::new(&t, orbit).render(area, &mut buf);
        let s = screen(&buf);
        assert!(
            s.contains("ORBIT 103.1 × 101.7 nmi") && s.contains("engines off"),
            "{s}"
        );
        crate::widgets::test_support::stays_inside(|t, area, buf| {
            BoostPanel::new(t, boost()).render(area, buf);
        });
    }

    #[test]
    fn the_boost_panel_snapshots() {
        crate::widgets::test_support::snapshot_flavors("boost", 40, 7, |t, area, buf| {
            BoostPanel::new(t, boost()).render(area, buf);
        });
    }

    #[test]
    fn the_map_shows_the_earth_and_the_moon() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 60, 20);
        let mut buf = Buffer::empty(area);
        let trail = [[7.0e6, 0.0], [1.0e8, 5.0e7], [2.0e8, 1.0e8]];
        let scene = CruiseScene {
            trail: &trail,
            craft: [2.0e8, 1.0e8],
            moon: [3.0e8, 2.0e8],
            moon_at_end: [3.2e8, 2.4e8],
        };
        CruiseMap::new(&t, scene).render(area, &mut buf, &mut Pixels::new());
        let s = screen(&buf);
        assert!(s.contains("EARTH") && s.contains("MOON"), "{s}");
        // The Earth is blue at the centre.
        let centre = &buf[(30, 10)];
        assert!(centre.fg == t.blue || centre.bg == t.blue);
    }

    #[test]
    fn the_lunar_map_draws_the_moon_to_scale_and_the_earth_s_side() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 60, 20);
        let mut buf = Buffer::empty(area);
        let r = 1_737_400.0;
        let orbit = r + 111_000.0;
        let trail: Vec<[f64; 2]> = (0..36)
            .map(|k| {
                let a = f64::from(k) * 10f64.to_radians();
                [orbit * a.cos(), orbit * a.sin()]
            })
            .collect();
        let scene = LunarScene {
            trail: &trail,
            craft: [orbit, 0.0],
            radius: r,
            earth: [-1.0, 0.0],
        };
        LunarMap::new(&t, scene).render(area, &mut buf, &mut Pixels::new());
        let s = screen(&buf);
        assert!(s.contains("MOON") && s.contains("EARTH"), "{s}");
        // The Earth's label on the left edge.
        let row: String = (0..60).map(|x| buf[(x, 10)].symbol().to_owned()).collect();
        assert!(
            row.split("EARTH").next().unwrap().chars().count() < 5,
            "{row}"
        );
        // The Moon fills most of the orbit: grey from the centre to near the edge.
        // Above the labels' row.
        let grey = |x: u16| buf[(x, 8)].fg == t.surface2 || buf[(x, 8)].bg == t.surface2;
        assert!(grey(30));
        // The orbit 6% above the surface: the disc spans most of the trail's width.
        assert!(grey(44) && !grey(50), "the Moon to scale");
        let mut tiny = Buffer::empty(Rect::new(0, 0, 3, 1));
        LunarMap::new(&t, scene).render(tiny.area, &mut tiny, &mut Pixels::new());
    }

    #[test]
    fn the_map_survives_a_tiny_area() {
        let t = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 3, 1));
        let scene = CruiseScene {
            trail: &[],
            craft: [0.0; 2],
            moon: [3.8e8, 0.0],
            moon_at_end: [3.8e8, 0.0],
        };
        CruiseMap::new(&t, scene).render(buf.area, &mut buf, &mut Pixels::new());
    }

    #[test]
    fn the_panel_shows_the_ems_and_the_engine() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 40, 6);
        let mut buf = Buffer::empty(area);
        let reading = CruiseReading {
            sps: 98.0,
            rcs: 95.0,
            engine: true,
            sivb: false,
            ems: -4.0,
            earth: 98_000.0,
            moon: 120_000.0,
            speed: 5_000.0,
        };
        CruisePanel::new(&t, reading).render(area, &mut buf);
        let s = screen(&buf);
        assert!(
            s.contains("SPS") && s.contains("THRUST ON") && s.contains("-4.0"),
            "{s}"
        );
        reading_sivb(&t);
    }

    fn reading_sivb(t: &Theme) {
        let area = Rect::new(0, 0, 40, 6);
        let mut buf = Buffer::empty(area);
        let reading = CruiseReading {
            sivb: true,
            ..CruiseReading::default()
        };
        CruisePanel::new(t, reading).render(area, &mut buf);
        assert!(screen(&buf).contains("S-IVB  ARMED"));
    }
}
