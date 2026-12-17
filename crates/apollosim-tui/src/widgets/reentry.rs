//! The entry (APS-105): the entry panel, with the entry monitor system's g-meter and range to
//! go, the flight's figures and the annunciators; and the map of the ground track to the splash
//! target.

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

use super::{Gauge, Pixels, put};
use crate::theme::Theme;

/// What the entry panel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EntryReading {
    /// The load, g.
    pub g: f64,
    /// The peak load so far, g.
    pub peak_g: f64,
    /// The EMS range to go, n.mi., once it runs (from 0.05 g).
    pub range: Option<f64>,
    /// The EMS speed, ft/s, once it runs.
    pub ems_speed: Option<f64>,
    /// Altitude, ft.
    pub altitude: f64,
    /// Speed relative to the air, ft/s.
    pub speed: f64,
    /// Flight-path angle, degrees.
    pub gamma: f64,
    /// Bank angle, degrees, 0 lift up.
    pub bank: f64,
    /// Whether the plasma blacks out the radio.
    pub blackout: bool,
    /// Whether the SM is jettisoned.
    pub separated: bool,
    /// Whether the drogues are out.
    pub drogues: bool,
    /// Whether the mains are out.
    pub mains: bool,
    /// Whether the CM is on the water.
    pub splashed: bool,
}

/// The entry panel: the g-meter, the EMS, the figures and the annunciators.
pub struct EntryPanel<'a> {
    theme: &'a Theme,
    reading: EntryReading,
}

impl<'a> EntryPanel<'a> {
    /// The panel showing `reading`.
    pub fn new(theme: &'a Theme, reading: EntryReading) -> Self {
        Self { theme, reading }
    }
}

/// The g-meter's full scale, g.
const G_SCALE: f64 = 10.0;

impl Widget for EntryPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.theme;
        let r = self.reading;
        let g_colour = match r.g {
            g if g >= 8.0 => t.red,
            g if g >= 5.0 => t.peach,
            _ => t.green,
        };
        Gauge::new(t, "G", (r.g / G_SCALE).clamp(0.0, 1.0))
            .color(g_colour)
            .render(Rect { height: 1, ..area }.intersection(area), buf);
        let ems = match (r.range, r.ems_speed) {
            (Some(range), Some(v)) => format!("EMS RTGO {range:>7.1} nmi  V {v:>6.0}"),
            _ => "EMS STBY · starts at 0.05 g".to_owned(),
        };
        let lines: [(String, Color); 4] = [
            (
                format!("G {:>5.2}  PEAK {:>5.2} g", r.g, r.peak_g),
                g_colour,
            ),
            (ems, t.yellow),
            (
                format!("ALT {:>7.0} ft  VEL {:>6.0} ft/s", r.altitude, r.speed),
                t.text,
            ),
            (
                format!("GAMMA {:>+6.2}°  BANK {:>+5.0}°", r.gamma, r.bank),
                t.subtext1,
            ),
        ];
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
        let lights = [
            ("SM SEP", r.separated, t.green),
            ("BLACKOUT", r.blackout, t.red),
            ("DROGUE", r.drogues, t.peach),
            ("MAIN", r.mains, t.peach),
            ("SPLASH", r.splashed, t.blue),
        ];
        let mut x = area.x;
        for (name, on, colour) in lights {
            let style = if on {
                Style::new().fg(t.crust).bg(colour)
            } else {
                Style::new().fg(t.surface2)
            };
            put(buf, area, x, area.y + 5, name, style);
            x += name.chars().count() as u16 + 1;
        }
    }
}

/// What the entry map shows: geodetic latitude and longitude, degrees (east positive).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntryScene<'a> {
    /// The ground track flown so far.
    pub track: &'a [(f64, f64)],
    /// The CM now.
    pub craft: (f64, f64),
    /// The splash target.
    pub target: (f64, f64),
    /// Apollo 11's splashdown.
    pub apollo: (f64, f64),
}

/// The ground track's map, a latitude–longitude box around the track and the target.
pub struct EntryMap<'a> {
    theme: &'a Theme,
    scene: EntryScene<'a>,
}

impl<'a> EntryMap<'a> {
    /// The map of `scene`.
    pub fn new(theme: &'a Theme, scene: EntryScene<'a>) -> Self {
        Self { theme, scene }
    }

    /// Draws into `area` of `buf`, painting `pixels`.
    pub fn render(self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        if area.width < 4 || area.height < 2 {
            return;
        }
        pixels.resize(area.width, area.height);
        let (width, height) = (usize::from(area.width), usize::from(area.height) * 2);
        let t = self.theme;
        let s = self.scene;
        let background = rgb(t.crust);
        pixels.fill(|_, _| background);
        // Longitudes unwrapped about the target's, so the track can cross 180°.
        let unwrap = |lon: f64| s.target.1 + (lon - s.target.1 + 540.0).rem_euclid(360.0) - 180.0;
        let points: Vec<(f64, f64)> = s
            .track
            .iter()
            .chain([&s.craft, &s.target, &s.apollo])
            .map(|&(lat, lon)| (lat, unwrap(lon)))
            .collect();
        let (mut south, mut north, mut west, mut east) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for &(lat, lon) in &points {
            (south, north) = (south.min(lat), north.max(lat));
            (west, east) = (west.min(lon), east.max(lon));
        }
        let span = ((north - south) * width as f64 / height as f64)
            .max(east - west)
            .max(0.5)
            * 1.15;
        let scale = span / width as f64;
        let (mid_lat, mid_lon) = ((north + south) / 2.0, (east + west) / 2.0);
        let at = |(lat, lon): (f64, f64)| -> (i64, i64) {
            let x = width as f64 / 2.0 + (unwrap(lon) - mid_lon) / scale;
            let y = height as f64 / 2.0 - (lat - mid_lat) / scale;
            (x.floor() as i64, y.floor() as i64)
        };
        for p in s.track {
            plot(pixels, at(*p), rgb(t.overlay1));
        }
        let (tx, ty) = at(s.target);
        for d in -2..=2 {
            plot(pixels, (tx + d, ty), rgb(t.green));
            plot(pixels, (tx, ty + d), rgb(t.green));
        }
        plot(pixels, at(s.apollo), rgb(t.mauve));
        plot(pixels, at(s.craft), rgb(t.yellow));
        pixels.draw(buf, area.x, area.y);
        let label = Style::new().fg(t.subtext0).bg(t.crust);
        put(
            buf,
            area,
            area.x,
            area.y,
            &format!("{:.1}° span", span),
            label,
        );
        let (x, y) = (tx + 3, ty / 2);
        if let (Ok(x), Ok(y)) = (u16::try_from(x), u16::try_from(y)) {
            put(buf, area, area.x + x, area.y + y, "TARGET", label);
        }
    }
}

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

    #[test]
    fn the_panel_shows_the_g_meter_the_ems_and_the_lights() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 48, 6);
        let mut buf = Buffer::empty(area);
        let reading = EntryReading {
            g: 6.2,
            peak_g: 6.4,
            range: Some(1_403.3),
            ems_speed: Some(36_275.0),
            altitude: 190_000.0,
            speed: 33_000.0,
            gamma: -1.2,
            bank: 0.0,
            blackout: true,
            separated: true,
            ..EntryReading::default()
        };
        EntryPanel::new(&t, reading).render(area, &mut buf);
        let s = screen(&buf);
        for text in [
            "PEAK  6.40",
            "1403.3",
            "BLACKOUT",
            "DROGUE",
            "SPLASH",
            "BANK",
        ] {
            assert!(s.contains(text), "{text} in {s}");
        }
        // BLACKOUT is lit, DROGUE is not.
        let lit = |text: &str| {
            let i = s.find(text).unwrap();
            let k = s[..i].chars().count();
            buf.content()[k].bg != Color::Reset
        };
        assert!(lit("BLACKOUT") && !lit("DROGUE"));
        let mut buf = Buffer::empty(area);
        EntryPanel::new(&t, EntryReading::default()).render(area, &mut buf);
        assert!(screen(&buf).contains("EMS STBY"));
        let mut buf = Buffer::empty(area);
        let heavy = EntryReading {
            g: 9.0,
            ..EntryReading::default()
        };
        EntryPanel::new(&t, heavy).render(area, &mut buf);
    }

    #[test]
    fn the_map_shows_the_track_and_the_target_across_the_date_line() {
        let t = Theme::default();
        let area = Rect::new(0, 0, 60, 20);
        let mut buf = Buffer::empty(area);
        let track = [(-3.19, 171.96), (5.0, 179.5), (10.0, -175.0)];
        let scene = EntryScene {
            track: &track,
            craft: (10.0, -175.0),
            target: (13.32, -169.15),
            apollo: (13.30, -169.15),
        };
        EntryMap::new(&t, scene).render(area, &mut buf, &mut Pixels::new());
        let s = screen(&buf);
        assert!(s.contains("TARGET"), "{s}");
        assert!(s.contains("span"), "{s}");
        // Unwrapped about the target, the span is some 20°, not 340°.
        let span: f64 = s.split("° span").next().unwrap().trim().parse().unwrap();
        assert!(span < 30.0, "{span}");
        EntryMap::new(&t, scene).render(Rect::new(0, 0, 3, 1), &mut buf, &mut Pixels::new());
    }
}
