//! The ALT and ALT RATE indicators: two moving tapes behind a fixed index, with numeric
//! read-outs, fed from the source the MODE SEL switch picks.
//!
//! The MODE SEL switch selects the landing radar, the computer (PGNCS) or the abort guidance (AGS)
//! as the source of altitude and altitude rate [SRC-10 §2.1]. The radar gives its altitude and its
//! altitude rate along the antenna X axis (Vxa); the computer, what it last sent to the meter
//! (R10, [`AltitudeMeter`]). The abort guidance is not simulated. The real indicator moves two
//! 10-foot tapes, altitude up to 400 nmi and altitude rate ±700 ft/s [SRC-16 p. 14].
//!
//! The tapes are drawn through a [`Pixels`] raster, so they move by a quarter of a cell and the
//! graduations are antialiased between sample rows. A graduation comes every three cells; its step
//! changes with the value (finer as the LM gets lower), in feet up to 99,999 ft and in nautical
//! miles above.
//!
//! In the rendezvous (APS-103) the same tapes show the rendezvous radar's range and range rate,
//! RNG and RNG RT, while it is locked on the command module: the crew flew the braking on them.
//!
//! Placeholders (the real tape's markings are not documented in the sources at hand): the ladder of
//! graduation steps and the band limits, the colours and the layout.

use apollosim_agc::io::{ALTITUDE_COUNT, AltitudeMeter, LandingRadar, RATE_COUNT, RendezvousRadar};
use ratatui::{buffer::Buffer, layout::Rect, style::Color, style::Style};

use super::{Pixels, put};
use crate::theme::Theme;

/// One foot, in metres.
const FT: f64 = 0.3048;
/// One nautical mile, in feet.
const NMI: f64 = 1852.0 / FT;
/// The end of the altitude tape, 400 nmi, in feet [SRC-16 p. 14].
pub const ALTITUDE_LIMIT: f64 = 400.0 * NMI;
/// The ends of the altitude-rate tape, ±700 ft/s [SRC-16 p. 14].
pub const RATE_LIMIT: f64 = 700.0;
/// Above this altitude (ft) the tape is graduated in nautical miles.
const FEET_LIMIT: f64 = 99_999.0;
/// The distance between graduations, in raster samples (four per cell row): three cells.
const SPACING: f64 = 12.0;
/// Graduation steps in feet, nautical miles and feet per second (placeholders).
const FEET_STEPS: [f64; 10] = [
    10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0,
];
const NMI_STEPS: [f64; 6] = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0];
const RATE_STEPS: [f64; 7] = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];

/// The MODE SEL switch [SRC-10 §2.1].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModeSelect {
    /// LDG RADAR: the landing radar.
    LandingRadar,
    /// PGNCS: the computer.
    #[default]
    Pgncs,
    /// AGS: the abort guidance section (not simulated).
    Ags,
}

impl ModeSelect {
    /// The switch position's name.
    pub fn name(self) -> &'static str {
        match self {
            Self::LandingRadar => "LDG RADAR",
            Self::Pgncs => "PGNCS",
            Self::Ags => "AGS",
        }
    }
}

/// What the indicators show.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TapeReading {
    /// Altitude, ft; `None` shows the OFF flag.
    pub altitude: Option<f64>,
    /// Altitude rate, ft/s, positive up; `None` shows the OFF flag.
    pub rate: Option<f64>,
    /// Where the values come from.
    pub source: ModeSelect,
    /// The rendezvous radar's range and range rate in place of altitude and altitude rate.
    pub rendezvous: bool,
}

impl TapeReading {
    /// The reading the switch at `mode` gives, from the landing radar's `radar` data and the
    /// computer's `meter` drive.
    pub fn select(mode: ModeSelect, radar: &LandingRadar, meter: Option<AltitudeMeter>) -> Self {
        let (altitude, rate) = match mode {
            ModeSelect::LandingRadar => (
                radar.range_good.then_some(radar.altitude / FT),
                radar.velocity_good.then_some(radar.velocity[0] / FT),
            ),
            ModeSelect::Pgncs => (
                meter.map(|m| f64::from(m.altitude) * ALTITUDE_COUNT / FT),
                meter.map(|m| f64::from(m.rate) * RATE_COUNT / FT),
            ),
            ModeSelect::Ags => (None, None),
        };
        Self {
            altitude,
            rate,
            source: mode,
            rendezvous: false,
        }
    }

    /// The rendezvous radar's range and range rate (positive opening), OFF without lock-on.
    pub fn rendezvous(radar: &RendezvousRadar) -> Self {
        let good = radar.data_good;
        Self {
            altitude: good.then_some(radar.range / FT),
            rate: good.then_some(radar.range_rate / FT),
            source: ModeSelect::Pgncs,
            rendezvous: true,
        }
    }

    /// The source's name above the tapes.
    fn source_name(&self) -> &'static str {
        if self.rendezvous {
            "RNDZ RADAR"
        } else {
            self.source.name()
        }
    }

    /// The two tapes' names.
    fn names(&self) -> [&'static str; 2] {
        if self.rendezvous {
            ["RNG", "RNG RT"]
        } else {
            ["ALT", "ALT RATE"]
        }
    }
}

/// A tape's graduation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Graduation {
    /// The step, in the tape's unit (ft, nmi or ft/s).
    pub step: f64,
    /// Whether the unit is the nautical mile (altitude above 99,999 ft).
    pub nautical: bool,
}

/// The smallest step of `ladder` at least `at_least`, else the largest.
fn pick(ladder: &[f64], at_least: f64) -> f64 {
    ladder
        .iter()
        .copied()
        .find(|&s| s >= at_least)
        .unwrap_or(ladder[ladder.len() - 1])
}

/// The altitude tape's graduation at `feet`: about eight steps below the LM.
pub fn altitude_graduation(feet: f64) -> Graduation {
    let feet = feet.abs();
    if feet > FEET_LIMIT {
        Graduation {
            step: pick(&NMI_STEPS, feet / NMI / 8.0),
            nautical: true,
        }
    } else {
        Graduation {
            step: pick(&FEET_STEPS, feet / 8.0),
            nautical: false,
        }
    }
}

/// The altitude-rate tape's graduation at `feet_per_second`: about five steps to zero.
pub fn rate_graduation(feet_per_second: f64) -> Graduation {
    let r = feet_per_second.abs().min(RATE_LIMIT);
    Graduation {
        step: pick(&RATE_STEPS, r / 5.0),
        nautical: false,
    }
}

/// One tape to draw: its value and graduation in the tape's unit, and the ends of the tape.
#[derive(Clone, Copy, Debug)]
struct Scale {
    value: f64,
    step: f64,
    low: f64,
    high: f64,
}

impl Scale {
    fn altitude(feet: f64) -> (Self, Graduation) {
        let g = altitude_graduation(feet);
        let (value, high) = if g.nautical {
            (feet / NMI, ALTITUDE_LIMIT / NMI)
        } else {
            (feet, ALTITUDE_LIMIT)
        };
        let scale = Self {
            value: value.clamp(0.0, high),
            step: g.step,
            low: 0.0,
            high,
        };
        (scale, g)
    }

    fn rate(feet_per_second: f64) -> Self {
        Self {
            value: feet_per_second.clamp(-RATE_LIMIT, RATE_LIMIT),
            step: rate_graduation(feet_per_second).step,
            low: -RATE_LIMIT,
            high: RATE_LIMIT,
        }
    }

    /// The value at raster sample row `y`, given the index at sample row `index`.
    fn at(&self, y: f64, index: f64) -> f64 {
        self.value + (index - y) * self.step / SPACING
    }

    /// The sample row of value `v`.
    fn row(&self, v: f64, index: f64) -> f64 {
        index - (v - self.value) * SPACING / self.step
    }
}

/// Where things go inside the area.
#[derive(Clone, Copy, Debug)]
struct Layout {
    /// The tapes' rows.
    body: Rect,
    /// For each tape, the first column of its graduation strip, relative to `body.x`.
    strips: [u16; 2],
    /// The width of each half.
    half: u16,
    /// The index row, relative to `body.y`.
    index: u16,
}

fn layout(area: Rect) -> Option<Layout> {
    if area.width < 18 || area.height < 6 {
        return None;
    }
    let half = area.width / 2;
    let body = Rect::new(area.x, area.y + 2, area.width, area.height - 3);
    Some(Layout {
        body,
        strips: [half - 4, 2 * half - 4],
        half,
        index: body.height / 2,
    })
}

/// The ALT and ALT RATE indicators.
pub struct TapeMeter<'a> {
    theme: &'a Theme,
    reading: TapeReading,
}

impl<'a> TapeMeter<'a> {
    /// The indicators showing `reading`.
    pub fn new(theme: &'a Theme, reading: TapeReading) -> Self {
        Self { theme, reading }
    }

    /// Renders it into `area` of `buf`: the source on the first line, the tapes' names on the
    /// second, the read-outs on the last, the tapes between. The tapes go through the caller's
    /// raster `pixels`.
    pub fn render(&self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        let area = area.intersection(buf.area);
        let t = self.theme;
        let r = &self.reading;
        let text = Style::new().fg(t.text);
        let dim = Style::new().fg(t.subtext0);
        let off = Style::new().fg(t.red);
        let alt = match r.altitude {
            Some(a) if a.abs() > FEET_LIMIT => (format!("{:.1} NM", a / NMI), text),
            Some(a) => (format!("{a:.0} FT"), text),
            None => ("OFF".to_owned(), off),
        };
        let rate = match r.rate {
            Some(v) => (format!("{v:+.0} FT/S"), text),
            None => ("OFF".to_owned(), off),
        };
        let Some(l) = layout(area) else {
            // Too small for the tapes: the read-outs only.
            let line = format!("{} {}", alt.0, rate.0);
            if area.height > 0 {
                put(buf, area, area.x, area.y, &line, text);
            }
            return;
        };
        let [first, second] = r.names();
        put(buf, area, area.x, area.y, r.source_name(), dim);
        put(buf, area, area.x, area.y + 1, first, dim);
        put(buf, area, area.x + l.half, area.y + 1, second, dim);
        let bottom = area.bottom() - 1;
        put(buf, area, area.x, bottom, &alt.0, alt.1);
        put(buf, area, area.x + l.half, bottom, &rate.0, rate.1);

        let body = l.body;
        pixels.resize(body.width, body.height);
        let [back, tick, flag] = [t.mantle, t.subtext0, t.red].map(rgb);
        pixels.fill(|_, _| back);
        let index = f64::from(l.index) * 4.0 + 2.0;
        let scales = [
            r.altitude.map(|a| Scale::altitude(a).0),
            r.rate.map(Scale::rate),
        ];
        for (scale, &strip) in scales.iter().zip(&l.strips) {
            let x0 = 2 * usize::from(strip);
            match scale {
                Some(s) => draw_ticks(pixels, x0, s, index, back, tick),
                None => draw_flag(pixels, x0, back, flag),
            }
        }
        pixels.draw(buf, body.x, body.y);

        // Labels beside the graduations, the index and the OFF flags.
        let label = Style::new().fg(t.subtext0).bg(t.mantle);
        for (k, (scale, &strip)) in scales.iter().zip(&l.strips).enumerate() {
            let x = body.x + strip + 3;
            let row = body.y + l.index;
            let marker = Style::new().fg(t.peach).bg(t.mantle);
            match scale {
                Some(s) => {
                    for (v, y) in labels(s, index, body.height) {
                        let text = format!("{v:>w$}", w = usize::from(l.half - 4));
                        let cell_y = body.y + (y / 4.0).floor() as u16;
                        put(buf, area, body.x + l.half * k as u16, cell_y, &text, label);
                    }
                    put(buf, area, x, row, "◀", marker);
                }
                None => {
                    let flag = Style::new().fg(t.red).bg(t.mantle);
                    let w = usize::from(l.half - 4);
                    put(
                        buf,
                        area,
                        body.x + l.half * k as u16,
                        row,
                        &format!("{:>w$}", "OFF"),
                        flag,
                    );
                }
            }
        }
    }
}

/// The graduations of `scale` in the two columns from sample column `x0`: major ones (every step)
/// across both, half steps across one, each spread over the two nearest sample rows.
fn draw_ticks(pixels: &mut Pixels, x0: usize, s: &Scale, index: f64, back: [u8; 3], tick: [u8; 3]) {
    let half = s.step / 2.0;
    for y in 0..pixels.height() {
        let v = s.at(y as f64 + 0.5, index);
        if v < s.low - half / 2.0 || v > s.high + half / 2.0 {
            continue;
        }
        let nearest = (v / half).round() * half;
        let coverage = (1.0 - ((v - nearest) / s.step * SPACING).abs()).max(0.0);
        if coverage == 0.0 {
            continue;
        }
        let major = ((nearest / s.step).round() * s.step - nearest).abs() < half / 2.0;
        let colour = blend(back, tick, coverage);
        let width = if major { 4 } else { 2 };
        for x in x0..x0 + width {
            pixels.set(x, y, colour);
        }
    }
}

/// The OFF flag: diagonal stripes across the strip.
fn draw_flag(pixels: &mut Pixels, x0: usize, back: [u8; 3], flag: [u8; 3]) {
    for y in 0..pixels.height() {
        for x in x0..x0 + 4 {
            let colour = if (x + y) / 2 % 2 == 0 { flag } else { back };
            pixels.set(x, y, colour);
        }
    }
}

/// The labelled graduations in view: value and sample row.
fn labels(s: &Scale, index: f64, rows: u16) -> Vec<(i64, f64)> {
    let height = f64::from(rows) * 4.0;
    let top = s.at(0.0, index);
    let first = (top / s.step).floor() as i64;
    let count = (height / SPACING) as i64 + 2;
    (0..count)
        .map(|k| (first - k) as f64 * s.step)
        .filter(|&v| v >= s.low - 1e-9 && v <= s.high + 1e-9)
        .map(|v| (v.round() as i64, s.row(v, index)))
        .filter(|&(_, y)| (0.0..height).contains(&y))
        .collect()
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

    const AREA: Rect = Rect::new(0, 0, 30, 20);

    fn radar(range_good: bool, velocity_good: bool) -> LandingRadar {
        LandingRadar {
            altitude: 1000.0 * FT,
            velocity: [-20.0 * FT, 3.0, 4.0],
            range_good,
            velocity_good,
            low_scale: true,
            position: RadarPosition::Two,
        }
    }

    const METER: AltitudeMeter = AltitudeMeter {
        altitude: 2000,
        rate: -60,
    };

    #[test]
    fn the_tape_meter_switch_picks_the_source() {
        let r = TapeReading::select(ModeSelect::LandingRadar, &radar(true, true), Some(METER));
        assert!((r.altitude.unwrap() - 1000.0).abs() < 1e-9);
        assert!((r.rate.unwrap() + 20.0).abs() < 1e-9);
        let r = TapeReading::select(ModeSelect::LandingRadar, &radar(false, true), Some(METER));
        assert_eq!(r.altitude, None);
        let r = TapeReading::select(ModeSelect::LandingRadar, &radar(true, false), Some(METER));
        assert_eq!(r.rate, None);
        let r = TapeReading::select(ModeSelect::Pgncs, &radar(true, true), Some(METER));
        assert!((r.altitude.unwrap() - 4690.0).abs() < 1e-6);
        assert!((r.rate.unwrap() + 30.0).abs() < 1e-9);
        let r = TapeReading::select(ModeSelect::Pgncs, &radar(true, true), None);
        assert_eq!((r.altitude, r.rate), (None, None));
        let r = TapeReading::select(ModeSelect::Ags, &radar(true, true), Some(METER));
        assert_eq!(
            (r.altitude, r.rate, r.source),
            (None, None, ModeSelect::Ags)
        );
    }

    #[test]
    fn in_the_rendezvous_the_tapes_show_the_rendezvous_radar() {
        let mut rr = RendezvousRadar {
            range: 20.0 * 1852.0,
            range_rate: -40.0 * FT,
            data_good: true,
            ..RendezvousRadar::default()
        };
        let r = TapeReading::rendezvous(&rr);
        assert!((r.altitude.unwrap() - 20.0 * NMI).abs() < 1e-6);
        assert!((r.rate.unwrap() + 40.0).abs() < 1e-9);
        let (buf, _) = render(r);
        let text = format!("{buf:?}");
        for label in ["RNDZ RADAR", "RNG", "RNG RT", "20.0 NM", "-40 FT/S"] {
            assert!(text.contains(label), "{label}");
        }
        assert!(!text.contains("ALT"));
        // No lock-on, no data.
        rr.data_good = false;
        let r = TapeReading::rendezvous(&rr);
        assert_eq!((r.altitude, r.rate), (None, None));
    }

    #[test]
    fn the_tape_meter_graduation_gets_finer_lower_down() {
        let steps: Vec<f64> = [40_000.0, 5_000.0, 100.0]
            .iter()
            .map(|&a| altitude_graduation(a).step)
            .collect();
        assert_eq!(steps, [5000.0, 1000.0, 20.0]);
        assert!(!altitude_graduation(99_000.0).nautical);
        let high = altitude_graduation(50.0 * NMI);
        assert!(high.nautical && high.step == 10.0);
        assert_eq!(altitude_graduation(0.0).step, 10.0);
        assert_eq!(rate_graduation(-120.0).step, 50.0);
        assert_eq!(rate_graduation(0.0).step, 1.0);
        assert_eq!(rate_graduation(5000.0).step, 100.0);
    }

    /// The centroid of the graduation brightness in the strip column `x` within `window` samples
    /// of the index.
    fn tick_centroid(p: &Pixels, x: usize, index: f64, window: f64) -> f64 {
        let back = rgb(Theme::default().mantle);
        let (mut sum, mut weight) = (0.0, 0.0);
        for y in 0..p.height() {
            let c = y as f64 + 0.5;
            if (c - index).abs() > window {
                continue;
            }
            let s = p.get(x, y).unwrap();
            let w: f64 = (0..3)
                .map(|i| (f64::from(s[i]) - f64::from(back[i])).abs())
                .sum();
            sum += w * c;
            weight += w;
        }
        sum / weight
    }

    fn render(reading: TapeReading) -> (Buffer, Pixels) {
        let t = Theme::default();
        let mut buf = Buffer::empty(AREA);
        let mut p = Pixels::new();
        TapeMeter::new(&t, reading).render(AREA, &mut buf, &mut p);
        (buf, p)
    }

    fn reading(altitude: f64, rate: f64) -> TapeReading {
        TapeReading {
            altitude: Some(altitude),
            rate: Some(rate),
            source: ModeSelect::Pgncs,
            rendezvous: false,
        }
    }

    #[test]
    fn the_tape_meter_moves_by_fractions_of_a_graduation() {
        let l = layout(AREA).unwrap();
        let index = f64::from(l.index) * 4.0 + 2.0;
        let x = 2 * usize::from(l.strips[0]) + 3;
        // Step 500 ft at 3,000 ft: a graduation at the index, then a quarter step higher.
        let (_, p0) = render(reading(3000.0, 0.0));
        let (_, p1) = render(reading(3125.0, 0.0));
        let c0 = tick_centroid(&p0, x, index, 4.0);
        let c1 = tick_centroid(&p1, x, index + 3.0, 4.0);
        assert!((c0 - index).abs() < 0.5, "{c0} {index}");
        assert!((c1 - c0 - 3.0).abs() < 0.5, "{c0} {c1}");
    }

    #[test]
    fn the_tape_meter_pins_the_rate_and_shows_its_value() {
        let (buf, _) = render(reading(500.0, -900.0));
        let text = format!("{buf:?}");
        assert!(text.contains("-900 FT/S"));
        assert!(text.contains("-700"));
        assert!(!text.contains("-800"));
        // Far beyond the tape's end the altitude is held at 400 nmi.
        let (buf, _) = render(reading(ALTITUDE_LIMIT * 2.0, 0.0));
        let text = format!("{buf:?}");
        assert!(text.contains("800.0 NM") && text.contains(" 400"));
    }

    #[test]
    fn the_tape_meter_shows_off_without_data() {
        let (buf, p) = render(TapeReading {
            source: ModeSelect::Ags,
            ..TapeReading::default()
        });
        let text = format!("{buf:?}");
        assert_eq!(text.matches("OFF").count(), 4);
        assert!(text.contains("AGS"));
        let l = layout(AREA).unwrap();
        let red = rgb(Theme::default().red);
        assert!((0..p.height()).any(|y| p.get(2 * usize::from(l.strips[0]), y) == Some(red)));
    }

    #[test]
    fn the_tape_meter_labels_follow_the_value() {
        let (buf, _) = render(reading(5200.0, -45.0));
        let text = format!("{buf:?}");
        for label in ["5000", "6000", "-40", "-50", "5200 FT", "-45 FT/S", "PGNCS"] {
            assert!(text.contains(label), "{label}");
        }
    }

    #[test]
    fn the_tape_meter_is_deterministic_and_stays_inside() {
        assert_eq!(
            render(reading(1234.0, -12.0)),
            render(reading(1234.0, -12.0))
        );
        stays_inside(|t, area, buf| {
            TapeMeter::new(t, reading(1234.0, -12.0)).render(area, buf, &mut Pixels::new());
        });
        stays_inside(|t, area, buf| {
            TapeMeter::new(t, TapeReading::default()).render(area, buf, &mut Pixels::new());
        });
    }

    #[test]
    fn the_tape_meter_snapshots() {
        snapshot_flavors("tape_meter", 30, 14, |t, area, buf| {
            TapeMeter::new(t, reading(5200.0, -45.0)).render(area, buf, &mut Pixels::new());
        });
    }
}
