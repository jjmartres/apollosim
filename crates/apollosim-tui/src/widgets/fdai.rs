//! The flight director attitude indicator (FDAI): the attitude ball, its rate and error needles
//! and numeric read-outs.
//!
//! The ball displays the LM's total attitude from the IMU gimbal angles (ATTITUDE MON at PGNS);
//! the rate needles, the body rates from the rate gyro assembly, at 5°/s or 25°/s full scale as
//! the RATE SCALE switch selects; the error needles, the attitude errors the computer sends
//! (RATE/ERR MON at LDG RDR/CMPTR) [SRC-10 pp. 3-20, 3-23]. Full needle deflection is 5 1/16° of
//! error [SRC-01 `DAPIDLER_PROGRAM.agc` NEEDLER]; both kinds pin beyond full scale.
//!
//! The ball is the stable member seen from inside the vehicle, looking along the roll axis
//! (body +Z, out of the window) with body +X up and +Y right: pitching moves it up and down,
//! yawing sideways, rolling turns it about the centre. The stable-member horizon (X = 0)
//! separates a light half from a dark one.
//!
//! Placeholders (no drawing of the instrument checked): the ball's two tones and its grid every
//! 30° stand in for the real markings; the needles are laid out roll at the top, pitch at the
//! right, yaw at the bottom, after photographs.

use std::f64::consts::PI;

use apollosim_agc::io::{Cdu, NEEDLE_FULL_SCALE};
use ratatui::{buffer::Buffer, layout::Rect, style::Color, style::Style};

use super::{Pixels, put};
use crate::theme::{Theme, mix};

const DEG: f64 = PI / 180.0;
/// The ball's grid spacing (placeholder).
const GRID: f64 = 30.0 * DEG;
/// Where the needles' full deflection reaches, as a fraction of the ball's radius.
const REACH: f64 = 0.7;

/// The RATE SCALE switch [SRC-10 p. 3-23].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RateScale {
    /// 5°/s full scale.
    #[default]
    Fine,
    /// 25°/s full scale.
    Coarse,
}

impl RateScale {
    /// Full scale, rad/s.
    pub fn full_scale(self) -> f64 {
        match self {
            RateScale::Fine => 5.0 * DEG,
            RateScale::Coarse => 25.0 * DEG,
        }
    }

    /// Full scale, whole °/s.
    fn degrees(self) -> u8 {
        match self {
            RateScale::Fine => 5,
            RateScale::Coarse => 25,
        }
    }
}

/// What the FDAI is given.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FdaiReading {
    /// The IMU gimbal angles.
    pub cdu: Cdu,
    /// The body rates about X, Y and Z (yaw, pitch, roll), rad/s, from the rate gyros.
    pub rates: [f64; 3],
    /// The computer's error needle drive, P, Q and R error counter counts
    /// ([`Commands::needles`](apollosim_agc::io::Commands::needles)).
    pub needles: [i16; 3],
    /// The RATE SCALE switch.
    pub scale: RateScale,
}

/// The stable-member-to-body matrix of the gimbal angles, T = X(outer)·Z(middle)·Y(inner): its
/// rows are the body axes in stable-member axes (the convention of
/// [`apollosim_sim::imu::gimbal_angles`]).
pub fn stable_to_body(cdu: &Cdu) -> [[f64; 3]; 3] {
    let (so, co) = cdu.outer.sin_cos();
    let (sm, cm) = cdu.middle.sin_cos();
    let (si, ci) = cdu.inner.sin_cos();
    let x = [[1.0, 0.0, 0.0], [0.0, co, so], [0.0, -so, co]];
    let z = [[cm, sm, 0.0], [-sm, cm, 0.0], [0.0, 0.0, 1.0]];
    let y = [[ci, 0.0, -si], [0.0, 1.0, 0.0], [si, 0.0, ci]];
    product(&product(&x, &z), &y)
}

fn product(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    m
}

/// The read-outs: roll (middle gimbal), pitch (inner) and yaw (outer), whole degrees 0–359.
pub fn readouts(cdu: &Cdu) -> [u16; 3] {
    [cdu.middle, cdu.inner, cdu.outer].map(|a| ((a / DEG).round() as i64).rem_euclid(360) as u16)
}

/// An error needle's deflection for `counts`, −1 to 1: full scale at 5 1/16°, pinned beyond.
pub fn error_deflection(counts: i16) -> f64 {
    (f64::from(counts) / NEEDLE_FULL_SCALE).clamp(-1.0, 1.0)
}

/// A rate needle's deflection for `rate` (rad/s) on `scale`, −1 to 1, pinned beyond.
pub fn rate_deflection(rate: f64, scale: RateScale) -> f64 {
    (rate / scale.full_scale()).clamp(-1.0, 1.0)
}

/// The FDAI.
pub struct Fdai<'a> {
    theme: &'a Theme,
    reading: FdaiReading,
}

impl<'a> Fdai<'a> {
    /// The instrument showing `reading`.
    pub fn new(theme: &'a Theme, reading: FdaiReading) -> Self {
        Self { theme, reading }
    }

    /// Renders it into `area` of `buf`: the rate scales above, right of and below the ball, two
    /// lines of read-outs under it. The ball goes through the caller's raster `pixels`.
    pub fn render(&self, area: Rect, buf: &mut Buffer, pixels: &mut Pixels) {
        let area = area.intersection(buf.area);
        let t = self.theme;
        let r = &self.reading;
        let text = Style::new().fg(t.text);
        let dim = Style::new().fg(t.subtext0);
        let [roll, pitch, yaw] = readouts(&r.cdu);
        let lines = [
            (format!("R {roll:03}  P {pitch:03}  Y {yaw:03}"), text),
            (
                format!(
                    "{:+5.1} {:+5.1} {:+5.1} °/s ±{}",
                    r.rates[2] / DEG,
                    r.rates[1] / DEG,
                    r.rates[0] / DEG,
                    r.scale.degrees()
                ),
                dim,
            ),
        ];
        let n = usize::from(area.height.min(2));
        for (k, (line, style)) in lines.iter().take(n).enumerate() {
            let y = area.bottom() - n as u16 + k as u16;
            put(buf, area, area.x, y, line, *style);
        }
        if area.width < 6 || area.height < 7 {
            return;
        }
        // The ball, its scales and needles.
        let (cols, rows) = (area.width - 2, area.height - 4);
        let top = area.y + 1;
        pixels.resize(cols, rows);
        let (w, h) = (f64::from(cols), 2.0 * f64::from(rows));
        let (cx, cy) = (w / 2.0, h / 2.0);
        let radius = w.min(h) / 2.0 - 0.5;
        if radius < 2.0 {
            return;
        }
        let m = stable_to_body(&r.cdu);
        let [back, light, dark, grid, horizon] = [
            t.crust,
            t.overlay1,
            t.surface1,
            mix(t.overlay1, t.surface1, 0.5),
            t.text,
        ]
        .map(rgb);
        let line = 0.6 / radius;
        pixels.fill(|x, y| {
            let (sx, sy) = ((x - cx) / radius, (cy - y) / radius);
            let r2 = sx * sx + sy * sy;
            if r2 >= 1.0 {
                return back;
            }
            let b = [sy, sx, (1.0 - r2).sqrt()];
            let s = [0, 1, 2].map(|j| m[0][j] * b[0] + m[1][j] * b[1] + m[2][j] * b[2]);
            let width = line / (1.0 - r2).sqrt().max(0.3);
            if s[0].clamp(-1.0, 1.0).asin().abs() < width {
                return horizon;
            }
            let elevation = s[1].clamp(-1.0, 1.0).asin();
            let around = s[2].atan2(s[0]);
            let off = |a: f64| (a - (a / GRID).round() * GRID).abs();
            if off(elevation) < width || off(around) * elevation.cos() < width {
                return grid;
            }
            if s[0] > 0.0 { light } else { dark }
        });
        // The vehicle reticle.
        let reticle = rgb(t.peach);
        let row = cy.floor() as usize;
        for k in 0..=((0.3 * radius) as usize) {
            let d = 0.15 * radius + k as f64;
            pixels.set_pixel((cx - d).floor() as usize, row, reticle);
            pixels.set_pixel((cx + d).floor() as usize, row, reticle);
        }
        pixels.set_pixel(cx.floor() as usize, row, reticle);
        // The error needles: roll at the top, pitch at the right, yaw at the bottom.
        let needle = rgb(t.yellow);
        let [p, q, rr] = r.needles.map(error_deflection);
        let span = |from: f64, to: f64| (from.floor() as usize)..=(to.floor() as usize);
        let x_roll = (cx + rr * REACH * radius).floor() as usize;
        for y in span(cy - 0.95 * radius, cy - 0.65 * radius) {
            pixels.set_pixel(x_roll, y, needle);
        }
        let y_pitch = (cy - q * REACH * radius).floor() as usize;
        for x in span(cx + 0.65 * radius, cx + 0.95 * radius) {
            pixels.set_pixel(x, y_pitch, needle);
        }
        let x_yaw = (cx + p * REACH * radius).floor() as usize;
        for y in span(cy + 0.65 * radius, cy + 0.95 * radius) {
            pixels.set_pixel(x_yaw, y, needle);
        }
        pixels.draw(buf, area.x, top);
        // The rate scales and needles.
        let scale = Style::new().fg(t.overlay0);
        let marker = Style::new().fg(t.sky);
        let [rate_yaw, rate_pitch, rate_roll] = r.rates.map(|v| rate_deflection(v, r.scale));
        let left = area.x + (cx - radius).floor().max(0.0) as u16;
        let right = area.x + (cx + radius).floor().min(w - 1.0) as u16;
        let centre = area.x + cx.floor() as u16;
        let bottom = area.y + area.height - 3;
        for (y, tee) in [(area.y, "┬"), (bottom, "┴")] {
            for x in left..=right {
                put(buf, area, x, y, "─", scale);
            }
            put(buf, area, centre, y, tee, scale);
        }
        let col = |d: f64| area.x + (cx + d * REACH * radius).floor().clamp(0.0, w - 1.0) as u16;
        put(buf, area, col(rate_roll), area.y, "▼", marker);
        put(buf, area, col(rate_yaw), bottom, "▲", marker);
        let x = area.right() - 1;
        let row_of = |py: f64| top + (py / 2.0).floor().clamp(0.0, f64::from(rows - 1)) as u16;
        for y in row_of(cy - radius)..=row_of(cy + radius) {
            put(buf, area, x, y, "│", scale);
        }
        put(buf, area, x, row_of(cy), "┤", scale);
        put(
            buf,
            area,
            x,
            row_of(cy - rate_pitch * REACH * radius),
            "◀",
            marker,
        );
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
    use apollosim_sim::{imu::gimbal_angles, math::Quat};

    use super::*;
    use crate::widgets::test_support::stays_inside;

    const AREA: Rect = Rect::new(0, 0, 40, 22);

    fn cdu(inner: f64, middle: f64, outer: f64) -> Cdu {
        Cdu {
            outer: outer * DEG,
            inner: inner * DEG,
            middle: middle * DEG,
        }
    }

    fn reading(cdu: Cdu) -> FdaiReading {
        FdaiReading {
            cdu,
            ..FdaiReading::default()
        }
    }

    /// The instrument drawn, and its ball raster.
    fn draw(r: FdaiReading) -> (Buffer, Pixels) {
        let t = Theme::default();
        let mut buf = Buffer::empty(AREA);
        let mut pixels = Pixels::new();
        Fdai::new(&t, r).render(AREA, &mut buf, &mut pixels);
        (buf, pixels)
    }

    /// The ball's geometry for `AREA`: centre and radius, displayed pixels.
    fn ball() -> (f64, f64, f64) {
        let (w, h) = (f64::from(AREA.width - 2), 2.0 * f64::from(AREA.height - 4));
        (w / 2.0, h / 2.0, w.min(h) / 2.0 - 0.5)
    }

    /// The displayed pixel at (`x`, `y`) of the ball raster.
    fn at(p: &Pixels, x: f64, y: f64) -> [u8; 3] {
        p.get(2 * x.floor() as usize, 2 * y.floor() as usize)
            .unwrap()
    }

    fn line(buf: &Buffer, y: u16) -> String {
        (0..buf.area.width)
            .map(|x| buf[(x, y)].symbol().to_string())
            .collect()
    }

    #[test]
    fn the_ball_follows_the_simulations_gimbal_convention() {
        // The rows of T are the body axes in stable-member axes, as the IMU reads them.
        let q = Quat::new(0.8, 0.3, -0.4, 0.33).normalized();
        let m = stable_to_body(&gimbal_angles(q));
        for (i, axis) in [
            apollosim_sim::math::Vec3::new(1.0, 0.0, 0.0),
            apollosim_sim::math::Vec3::new(0.0, 1.0, 0.0),
            apollosim_sim::math::Vec3::new(0.0, 0.0, 1.0),
        ]
        .into_iter()
        .enumerate()
        {
            let v = q.rotate(axis);
            for (j, c) in [v.x, v.y, v.z].into_iter().enumerate() {
                assert!((m[i][j] - c).abs() < 1e-3, "{i} {j}: {} {c}", m[i][j]);
            }
        }
    }

    #[test]
    fn level_the_horizon_crosses_the_centre() {
        // US1 scenario 1.
        let (buf, p) = draw(reading(Cdu::default()));
        let t = Theme::default();
        let (cx, cy, r) = ball();
        let (light, dark) = (rgb(t.overlay1), rgb(t.surface1));
        assert_eq!(at(&p, cx + 0.15 * r, cy - 0.3 * r), light);
        assert_eq!(at(&p, cx + 0.15 * r, cy + 0.3 * r), dark);
        assert_eq!(at(&p, cx + 0.55 * r, cy), rgb(t.text));
        assert!(line(&buf, AREA.height - 2).contains("R 000  P 000  Y 000"));
    }

    /// The horizon's mean height in the ball's sample column at displayed `x`, displayed pixels.
    fn horizon_at(p: &Pixels, x: f64) -> f64 {
        let colour = rgb(Theme::default().text);
        let sx = (2.0 * x).floor() as usize;
        let ys: Vec<f64> = (0..p.height())
            .filter(|&y| p.get(sx, y) == Some(colour))
            .map(|y| (y as f64 + 0.5) / 2.0)
            .collect();
        assert!(!ys.is_empty());
        ys.iter().sum::<f64>() / ys.len() as f64
    }

    /// Every sample on the horizon.
    fn horizon(p: &Pixels) -> Vec<bool> {
        let colour = rgb(Theme::default().text);
        (0..p.height())
            .flat_map(|y| (0..p.width()).map(move |x| (x, y)))
            .map(|(x, y)| p.get(x, y) == Some(colour))
            .collect()
    }

    #[test]
    fn each_gimbal_moves_the_ball_its_own_way() {
        // US1 scenario 2.
        let (level_buf, level) = draw(reading(Cdu::default()));
        let (cx, cy, r) = ball();
        let x = cx + 0.2 * r;
        let x2 = cx - 0.2 * r;
        assert!((horizon_at(&level, x) - cy).abs() < 1.0);
        // Pitch (inner): the horizon moves vertically by the angle, level across.
        let (buf, p) = draw(reading(cdu(20.0, 0.0, 0.0)));
        let moved = (horizon_at(&p, x) - cy).abs();
        assert!((moved - r * (20.0 * DEG).sin()).abs() < 1.5, "{moved}");
        assert!((horizon_at(&p, x) - horizon_at(&p, x2)).abs() < 1.0);
        assert!(line(&buf, AREA.height - 2).contains("R 000  P 020  Y 000"));
        // Roll (middle): the horizon tilts through the centre.
        let (buf, p) = draw(reading(cdu(0.0, 20.0, 0.0)));
        let (a, b) = (horizon_at(&p, x) - cy, horizon_at(&p, x2) - cy);
        assert!(a * b < 0.0 && (a + b).abs() < 1.0, "{a} {b}");
        assert!(line(&buf, AREA.height - 2).contains("R 020  P 000  Y 000"));
        // Yaw (outer): the horizon stays, the grid slides.
        let (buf, p) = draw(reading(cdu(0.0, 0.0, 20.0)));
        assert_eq!(horizon(&p), horizon(&level));
        assert_ne!(p, level);
        assert!(line(&buf, AREA.height - 2).contains("R 000  P 000  Y 020"));
        assert_ne!(buf, level_buf);
    }

    #[test]
    fn read_outs_wrap_to_0_359() {
        assert_eq!(readouts(&cdu(-1.0, 359.6, 180.0)), [0, 359, 180]);
        assert_eq!(readouts(&cdu(90.0, -90.0, 0.2)), [270, 90, 0]);
    }

    #[test]
    fn needles_deflect_in_proportion_and_pin() {
        // US2 scenarios 3 and 4.
        let three = 3.0 * DEG;
        assert!((rate_deflection(three, RateScale::Fine) - 0.6).abs() < 1e-12);
        assert!((rate_deflection(three, RateScale::Coarse) - 0.12).abs() < 1e-12);
        assert_eq!(rate_deflection(30.0 * DEG, RateScale::Fine), 1.0);
        assert_eq!(rate_deflection(-30.0 * DEG, RateScale::Coarse), -1.0);
        assert_eq!(error_deflection(0), 0.0);
        assert!((error_deflection(23) - 23.0 / 46.08).abs() < 1e-12);
        assert_eq!(error_deflection(47), 1.0);
        assert_eq!(error_deflection(-384), -1.0);
    }

    #[test]
    fn the_needles_sit_roll_top_pitch_right_yaw_bottom() {
        let t = Theme::default();
        let r = FdaiReading {
            rates: [-2.5 * DEG, 2.5 * DEG, 2.5 * DEG],
            needles: [-46, 46, 46],
            ..FdaiReading::default()
        };
        let (buf, p) = draw(r);
        let (cx, cy, rad) = ball();
        let col = |y: u16, s: &str| line(&buf, y).chars().position(|c| c.to_string() == s);
        // Rate needles: roll right on the top scale, yaw left on the bottom one, pitch up.
        let centre = cx.floor() as usize;
        assert!(col(0, "▼").unwrap() > centre);
        assert!(col(AREA.height - 3, "▲").unwrap() < centre);
        let pitch = (0..AREA.height)
            .find(|&y| buf[(AREA.width - 1, y)].symbol() == "◀")
            .unwrap();
        assert!(f64::from(pitch - 1) < cy / 2.0 - 1.0, "{pitch}");
        // Error needles at full scale: roll right at the top, pitch up at the right, yaw left at
        // the bottom.
        let yellow = rgb(t.yellow);
        assert_eq!(at(&p, cx + REACH * rad, cy - 0.8 * rad), yellow);
        assert_eq!(at(&p, cx + 0.8 * rad, cy - REACH * rad), yellow);
        assert_eq!(at(&p, cx - REACH * rad, cy + 0.8 * rad), yellow);
        assert!(line(&buf, AREA.height - 1).contains("+2.5  +2.5  -2.5 °/s ±5"));
    }

    #[test]
    fn it_is_deterministic_and_stays_inside() {
        let r = FdaiReading {
            cdu: cdu(12.0, -7.0, 33.0),
            rates: [0.01, -0.02, 0.03],
            needles: [10, -20, 30],
            scale: RateScale::Coarse,
        };
        assert_eq!(draw(r).0, draw(r).0);
        stays_inside(|t, area, buf| {
            Fdai::new(t, r).render(area, buf, &mut Pixels::new());
        });
    }
}
