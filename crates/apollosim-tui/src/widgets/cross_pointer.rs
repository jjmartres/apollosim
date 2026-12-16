//! The X-pointer indicator: forward and lateral velocity on two crossed pointers, at the scale
//! the X-POINTER SCALE switch selects, fed from the source the MODE SEL switch picks.
//!
//! With MODE SEL at PGNS the computer sends the velocities through the CDU's radar error counters
//! (display inertial data mode, [`CrossPointerDrive`]); at LDG RADAR the landing radar's lateral
//! (Vya) and forward (Vza) velocities go to the indicator while its velocity trackers are locked.
//! HI MULT gives 200 ft/s full scale and lights the X10 placard; LO MULT 20 ft/s [SRC-10 §2.1]. The
//! abort guidance is not simulated.
//!
//! The forward pointer lies across the face and moves up for forward velocity; the lateral pointer
//! stands across it and moves right for velocity to the right. Both pin at full scale.
//!
//! Placeholders (no drawing of the instrument checked): the face, its ticks every tenth of full
//! scale, the colours and the layout.

use apollosim_agc::io::{CrossPointerDrive, LandingRadar, VELOCITY_COUNT};
use ratatui::{buffer::Buffer, layout::Rect, style::Color, style::Style};

use super::{ModeSelect, Pixels, put};
use crate::theme::{Theme, mix};

/// One foot, in metres.
const FT: f64 = 0.3048;
/// Where full scale reaches, as a fraction of the face's half width.
const REACH: f64 = 0.9;

/// The X-POINTER SCALE switch [SRC-10 §2.1].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerScale {
    /// HI MULT: 200 ft/s full scale, X10 placard lit.
    Hi,
    /// LO MULT: 20 ft/s full scale.
    #[default]
    Lo,
}

impl PointerScale {
    /// Full scale, ft/s.
    pub fn full_scale(self) -> f64 {
        match self {
            Self::Hi => 200.0,
            Self::Lo => 20.0,
        }
    }
}

/// What the indicator shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrossPointerReading {
    /// Forward velocity, ft/s; `None` shows OFF.
    pub forward: Option<f64>,
    /// Lateral velocity, ft/s, positive to the right; `None` shows OFF.
    pub lateral: Option<f64>,
    /// Where the values come from.
    pub source: ModeSelect,
    /// The X-POINTER SCALE switch.
    pub scale: PointerScale,
}

impl CrossPointerReading {
    /// The reading the switches at `mode` and `scale` give, from the landing radar's `radar` data
    /// and the computer's `drive`.
    pub fn select(
        mode: ModeSelect,
        scale: PointerScale,
        radar: &LandingRadar,
        drive: Option<CrossPointerDrive>,
    ) -> Self {
        let counts = |c: i16| f64::from(c) * VELOCITY_COUNT / FT;
        let (forward, lateral) = match mode {
            ModeSelect::LandingRadar if radar.velocity_good => {
                (Some(radar.velocity[2] / FT), Some(radar.velocity[1] / FT))
            }
            ModeSelect::Pgncs => (
                drive.map(|d| counts(d.forward)),
                drive.map(|d| counts(d.lateral)),
            ),
            _ => (None, None),
        };
        Self {
            forward,
            lateral,
            source: mode,
            scale,
        }
    }
}

/// A pointer's deflection, −1 to 1 of full scale, pinned beyond.
pub fn pointer_deflection(velocity: f64, scale: PointerScale) -> f64 {
    (velocity / scale.full_scale()).clamp(-1.0, 1.0)
}

/// The face, in raster samples (square: a sample is half a cell wide and a quarter high).
#[derive(Clone, Copy, Debug)]
struct Face {
    cx: f64,
    cy: f64,
    half: f64,
}

impl Face {
    fn of(cols: u16, rows: u16) -> Self {
        let (w, h) = (2.0 * f64::from(cols), 4.0 * f64::from(rows));
        Self {
            cx: w / 2.0,
            cy: h / 2.0,
            half: w.min(h) / 2.0 - 1.0,
        }
    }

    /// The sample row of the forward pointer at deflection `d`.
    fn forward_row(&self, d: f64) -> f64 {
        self.cy - d * REACH * self.half
    }

    /// The sample column of the lateral pointer at deflection `d`.
    fn lateral_column(&self, d: f64) -> f64 {
        self.cx + d * REACH * self.half
    }
}

/// The X-pointer indicator.
pub struct CrossPointer<'a> {
    theme: &'a Theme,
    reading: CrossPointerReading,
}

impl<'a> CrossPointer<'a> {
    /// The indicator showing `reading`.
    pub fn new(theme: &'a Theme, reading: CrossPointerReading) -> Self {
        Self { theme, reading }
    }

    /// Renders it into `area` of `buf`: the source and the X10 placard on the first line, the
    /// read-outs on the last, the face between. The face goes through the caller's raster
    /// `pixels`.
    pub fn render(&self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        let area = area.intersection(buf.area);
        let t = self.theme;
        let r = &self.reading;
        let text = Style::new().fg(t.text);
        let value = |v: Option<f64>| match v {
            Some(v) => format!("{v:+.0}"),
            None => "OFF".to_owned(),
        };
        let mut readout = format!("FWD {} LAT {} FT/S", value(r.forward), value(r.lateral));
        if readout.chars().count() > usize::from(area.width) {
            // Narrow: the short form.
            readout = format!("F{} L{}", value(r.forward), value(r.lateral));
        }
        if area.width < 8 || area.height < 4 {
            if area.height > 0 {
                put(buf, area, area.x, area.y, &readout, text);
            }
            return;
        }
        put(
            buf,
            area,
            area.x,
            area.y,
            r.source.name(),
            Style::new().fg(t.subtext0),
        );
        if r.scale == PointerScale::Hi {
            let x = area.right().saturating_sub(3);
            put(
                buf,
                area,
                x,
                area.y,
                "X10",
                Style::new().fg(t.crust).bg(t.yellow),
            );
        }
        put(buf, area, area.x, area.bottom() - 1, &readout, text);

        let (cols, rows) = (area.width, area.height - 2);
        pixels.resize(cols, rows);
        let f = Face::of(cols, rows);
        let [back, face, tick, pointer] = [t.crust, t.mantle, t.subtext0, t.yellow].map(rgb);
        let axis = rgb(mix(t.subtext0, t.mantle, 0.6));
        let step = REACH * f.half / 10.0;
        pixels.fill(|x, y| {
            // Samples are two per displayed pixel across, two down: back to sample units.
            let (sx, sy) = (2.0 * x - f.cx, 2.0 * y - f.cy);
            if sx.abs() > f.half || sy.abs() > f.half {
                return back;
            }
            let on_axis = |a: f64| a.abs() < 0.5;
            let near_tick = |a: f64| (a / step - (a / step).round()).abs() * step < 0.5;
            if (on_axis(sx) && near_tick(sy) && sy.abs() <= REACH * f.half + 0.5)
                || (on_axis(sy) && near_tick(sx) && sx.abs() <= REACH * f.half + 0.5)
            {
                return tick;
            }
            if on_axis(sx) || on_axis(sy) {
                return axis;
            }
            face
        });
        let width = (2.0 * f.half) as usize;
        let left = (f.cx - f.half).max(0.0) as usize;
        let top = (f.cy - f.half).max(0.0) as usize;
        if let Some(v) = r.forward {
            let row = f.forward_row(pointer_deflection(v, r.scale));
            for y in top..top + width {
                let k = coverage(y as f64 + 0.5 - row);
                if k > 0.0 {
                    for x in left..left + width {
                        let base = pixels.get(x, y).unwrap_or(face);
                        pixels.set(x, y, blend(base, pointer, k));
                    }
                }
            }
        }
        if let Some(v) = r.lateral {
            let column = f.lateral_column(pointer_deflection(v, r.scale));
            for x in left..left + width {
                let k = coverage(x as f64 + 0.5 - column);
                if k > 0.0 {
                    for y in top..top + width {
                        let base = pixels.get(x, y).unwrap_or(face);
                        pixels.set(x, y, blend(base, pointer, k));
                    }
                }
            }
        }
        pixels.draw(buf, area.x, area.y + 1);
        if r.forward.is_none() && r.lateral.is_none() {
            let x = area.x + area.width / 2 - 1;
            let y = area.y + 1 + rows / 2;
            put(buf, area, x, y, "OFF", Style::new().fg(t.red).bg(t.mantle));
        }
    }
}

/// How much of a pointer one sample covers at `d` samples from its centre line (a pointer is one
/// and a half samples wide).
fn coverage(d: f64) -> f64 {
    (1.25 - d.abs()).clamp(0.0, 1.0)
}

fn blend(a: [u8; 3], b: [u8; 3], k: f64) -> [u8; 3] {
    let c = |i: usize| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * k).round() as u8;
    [c(0), c(1), c(2)]
}

fn rgb(c: Color) -> [u8; 3] {
    match c {
        Color::Rgb(r, g, b) => [r, g, b],
        _ => [0, 0, 0],
    }
}

#[cfg(test)]
mod tests {
    use apollosim_agc::io::RadarPosition;

    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    const AREA: Rect = Rect::new(0, 0, 24, 12);

    fn radar(velocity_good: bool) -> LandingRadar {
        LandingRadar {
            altitude: 300.0,
            velocity: [-3.0 * FT, -4.0 * FT, 12.0 * FT],
            range_good: true,
            velocity_good,
            low_scale: true,
            position: RadarPosition::Two,
        }
    }

    const DRIVE: CrossPointerDrive = CrossPointerDrive {
        forward: 100,
        lateral: -20,
    };

    #[test]
    fn a_narrow_indicator_shortens_its_read_out() {
        let t = Theme::default();
        let reading = CrossPointerReading {
            forward: Some(12.0),
            lateral: Some(-3.0),
            source: ModeSelect::Pgncs,
            scale: PointerScale::Lo,
        };
        let shown = |width| {
            let area = Rect::new(0, 0, width, 9);
            let mut buf = Buffer::empty(area);
            CrossPointer::new(&t, reading).render(area, &mut buf, &mut Pixels::new());
            (0..width).map(|x| buf[(x, 8)].symbol()).collect::<String>()
        };
        assert!(
            shown(30).starts_with("FWD +12 LAT -3 FT/S"),
            "{}",
            shown(30)
        );
        assert!(shown(13).starts_with("F+12 L-3"), "{}", shown(13));
    }

    #[test]
    fn the_cross_pointer_switch_picks_the_source() {
        let lo = PointerScale::Lo;
        let r =
            CrossPointerReading::select(ModeSelect::LandingRadar, lo, &radar(true), Some(DRIVE));
        assert!((r.forward.unwrap() - 12.0).abs() < 1e-9);
        assert!((r.lateral.unwrap() + 4.0).abs() < 1e-9);
        let r =
            CrossPointerReading::select(ModeSelect::LandingRadar, lo, &radar(false), Some(DRIVE));
        assert_eq!((r.forward, r.lateral), (None, None));
        let r = CrossPointerReading::select(ModeSelect::Pgncs, lo, &radar(true), Some(DRIVE));
        assert!((r.forward.unwrap() - 55.71).abs() < 1e-9);
        assert!((r.lateral.unwrap() + 11.142).abs() < 1e-9);
        let r = CrossPointerReading::select(ModeSelect::Pgncs, lo, &radar(true), None);
        assert_eq!((r.forward, r.lateral), (None, None));
        let r = CrossPointerReading::select(ModeSelect::Ags, PointerScale::Hi, &radar(true), None);
        assert_eq!(
            (r.forward, r.source, r.scale),
            (None, ModeSelect::Ags, PointerScale::Hi)
        );
    }

    #[test]
    fn the_cross_pointer_deflects_on_both_scales_and_pins() {
        assert!((pointer_deflection(10.0, PointerScale::Lo) - 0.5).abs() < 1e-12);
        assert!((pointer_deflection(-5.0, PointerScale::Lo) + 0.25).abs() < 1e-12);
        assert!((pointer_deflection(10.0, PointerScale::Hi) - 0.05).abs() < 1e-12);
        assert_eq!(pointer_deflection(300.0, PointerScale::Hi), 1.0);
        assert_eq!(pointer_deflection(-30.0, PointerScale::Lo), -1.0);
    }

    fn render(reading: CrossPointerReading) -> (Buffer, Pixels) {
        let t = Theme::default();
        let mut buf = Buffer::empty(AREA);
        let mut p = Pixels::new();
        CrossPointer::new(&t, reading).render(AREA, &mut buf, &mut p);
        (buf, p)
    }

    fn reading(forward: f64, lateral: f64, scale: PointerScale) -> CrossPointerReading {
        CrossPointerReading {
            forward: Some(forward),
            lateral: Some(lateral),
            source: ModeSelect::Pgncs,
            scale,
        }
    }

    /// The centroid along a line of samples, weighted by how much pointer each sample holds (the
    /// pointer blended over the face).
    fn centroid(samples: impl Iterator<Item = (f64, [u8; 3])>) -> f64 {
        let t = Theme::default();
        let (y, m) = (rgb(t.yellow), rgb(t.mantle));
        let dist = |a: [u8; 3], b: [u8; 3]| -> f64 {
            (0..3)
                .map(|i| (f64::from(a[i]) - f64::from(b[i])).abs())
                .sum()
        };
        let (mut sum, mut weight) = (0.0, 0.0);
        for (at, s) in samples {
            let w = (1.0 - dist(s, y) / dist(m, y)).max(0.0);
            sum += w * at;
            weight += w;
        }
        sum / weight
    }

    #[test]
    fn the_cross_pointer_puts_the_pointers_where_the_velocities_say() {
        let (_, p) = render(reading(10.0, -5.0, PointerScale::Lo));
        let f = Face::of(AREA.width, AREA.height - 2);
        // Sample the forward pointer away from the lateral one, and vice versa.
        let col = (f.cx + 0.6 * f.half) as usize;
        let row = (f.cy + 0.6 * f.half) as usize;
        let fwd = centroid((0..p.height()).map(|y| (y as f64 + 0.5, p.get(col, y).unwrap())));
        let lat = centroid((0..p.width()).map(|x| (x as f64 + 0.5, p.get(x, row).unwrap())));
        assert!((fwd - f.forward_row(0.5)).abs() < 0.5, "{fwd}");
        assert!((lat - f.lateral_column(-0.25)).abs() < 0.5, "{lat}");
        // On HI MULT, a tenth of the deflection; pinned beyond full scale.
        let (_, p) = render(reading(100.0, 300.0, PointerScale::Hi));
        let fwd = centroid((0..p.height()).map(|y| (y as f64 + 0.5, p.get(col, y).unwrap())));
        let row = (f.cy - 0.2 * f.half) as usize;
        let lat = centroid((0..p.width()).map(|x| (x as f64 + 0.5, p.get(x, row).unwrap())));
        assert!((fwd - f.forward_row(0.5)).abs() < 0.5, "{fwd}");
        assert!((lat - f.lateral_column(1.0)).abs() < 0.5, "{lat}");
    }

    #[test]
    fn the_cross_pointer_lights_x10_on_hi_mult_only() {
        let (hi, _) = render(reading(0.0, 0.0, PointerScale::Hi));
        let (lo, _) = render(reading(0.0, 0.0, PointerScale::Lo));
        assert!(format!("{hi:?}").contains("X10"));
        assert!(!format!("{lo:?}").contains("X10"));
        assert!(format!("{hi:?}").contains("FWD +0 LAT +0 FT/S"));
    }

    #[test]
    fn the_cross_pointer_shows_off_without_data() {
        let (buf, p) = render(CrossPointerReading {
            source: ModeSelect::Ags,
            ..CrossPointerReading::default()
        });
        let text = format!("{buf:?}");
        assert!(text.contains("FWD OFF LAT OFF") && text.contains("AGS"));
        assert_eq!(text.matches("OFF").count(), 3);
        let y = rgb(Theme::default().yellow);
        let any = (0..p.height()).any(|r| (0..p.width()).any(|c| p.get(c, r) == Some(y)));
        assert!(!any);
    }

    #[test]
    fn the_cross_pointer_is_deterministic_and_stays_inside() {
        let r = reading(7.0, -3.0, PointerScale::Lo);
        assert_eq!(render(r), render(r));
        stays_inside(|t, area, buf| CrossPointer::new(t, r).render(area, buf, &mut Pixels::new()));
        stays_inside(|t, area, buf| {
            CrossPointer::new(t, CrossPointerReading::default()).render(
                area,
                buf,
                &mut Pixels::new(),
            );
        });
    }

    #[test]
    fn the_cross_pointer_snapshots() {
        snapshot_flavors("cross_pointer", 24, 12, |t, area, buf| {
            CrossPointer::new(t, reading(8.0, -3.0, PointerScale::Lo)).render(
                area,
                buf,
                &mut Pixels::new(),
            );
        });
    }
}
