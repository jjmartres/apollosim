//! The noun table: what each noun shows and how (Luminary099 `PINBALL_NOUN_TABLES.agc`: NNADTAB,
//! NNTYPTAB, IDADDTAB and the scale factor codes).
//!
//! Values travel in display units: an octal word, whole hours, minutes, centiseconds, tenths of
//! ft/s, feet, tenths of a nautical mile, seconds (MIN/SEC), or two integers packed as
//! `a * 100 + b` (2INT).

use std::time::Duration;

use super::Lgc;
use crate::dsky::{Digit, Register, Sign};

/// How one noun component is shown (the SF routine and constant codes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    /// Five octal digits, no sign (OCTAL ONLY).
    Octal,
    /// Whole hours (HMS, R1).
    Hours,
    /// Whole minutes, modulo 60 (HMS, R2).
    Minutes,
    /// Seconds modulo 60, to the hundredth: 0XX.XX (HMS, R3).
    Centiseconds,
    /// VELOCITY3: XXXX.X ft/s.
    Vel3,
    /// COMPUTED ALTITUDE: XXXXX. ft.
    CompAlt,
    /// POSITION7: XXXX.X nautical miles.
    Pos7,
    /// Minutes in D1D2, D3 blank, seconds in D4D5; limited to 59 59.
    MinSec,
    /// Two integers in D1D2 and D4D5, D3 blank.
    TwoInt,
}

/// Whether a noun is octal only or decimal only (bit 4 of the component code).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Base {
    Octal,
    Decimal,
}

/// A noun of the subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Noun {
    /// The format of each of its three components.
    pub formats: [Format; 3],
    pub base: Base,
    /// Whether it can be loaded (bit 5 of the component code clear).
    pub loadable: bool,
}

/// The noun `n`, if it is in the subset. N69 is SPARE in Luminary099 (NNADTAB), so it is not here.
pub(crate) fn noun(n: u8) -> Option<Noun> {
    use Format::*;
    let (formats, base, loadable) = match n {
        // 09 ALARM CODES (FAILREG): 3COMP OCTAL ONLY.
        9 => ([Octal; 3], Base::Octal, true),
        // 36 TIME OF AGC CLOCK (TIME2): 3COMP HMS (DEC ONLY).
        36 => ([Hours, Minutes, Centiseconds], Base::Decimal, true),
        // 60 HORIZONTAL VELOCITY, ALTITUDE RATE, COMPUTED ALTITUDE: VEL3, VEL3, COMP ALT.
        // 63 ABSOLUTE VALUE OF VELOCITY, ALTITUDE RATE, COMPUTED ALTITUDE: the same.
        60 | 63 => ([Vel3, Vel3, CompAlt], Base::Decimal, false),
        // 64 TIME LEFT FOR REDESIGNATION -- LPD ANGLE, ALTITUDE RATE, COMPUTED ALTITUDE.
        64 => ([TwoInt, Vel3, CompAlt], Base::Decimal, false),
        // 68 SLANT RANGE, TIME TO GO IN BRAKING PHASE, LR ALTITUDE -- COMPUTED ALTITUDE.
        68 => ([Pos7, MinSec, CompAlt], Base::Decimal, false),
        _ => return None,
    };
    Some(Noun {
        formats,
        base,
        loadable,
    })
}

/// Metres to feet (1 ft = 0.3048 m exactly), rounded.
pub(crate) fn feet(m: f64) -> i64 {
    round(m / 0.3048)
}

/// m/s to tenths of ft/s, rounded.
pub(crate) fn vel3(v: f64) -> i64 {
    round(v / 0.3048 * 10.0)
}

/// Metres to tenths of a nautical mile (1 nmi = 1852 m exactly), rounded.
pub(crate) fn pos7(m: f64) -> i64 {
    round(m / 1852.0 * 10.0)
}

/// Rounded half away from zero, saturating.
fn round(x: f64) -> i64 {
    // `as` saturates, and NaN gives 0.
    x.round() as i64
}

/// The three components of noun `n` in display units (zeros for a noun outside the subset).
pub(crate) fn read(n: u8, lgc: &Lgc) -> [i64; 3] {
    let g = &lgc.guidance;
    let centis = i64::try_from(lgc.clock.as_millis() / 10).unwrap_or(i64::MAX);
    let two_int = |a: f64, b: f64| round(a).clamp(0, 99) * 100 + round(b).clamp(0, 99);
    match n {
        9 => lgc.alarms.map(i64::from),
        36 => [centis / 360_000, centis / 6000 % 60, centis % 6000],
        60 => [
            vel3(g.horizontal_velocity),
            vel3(g.altitude_rate),
            feet(g.altitude),
        ],
        63 => [vel3(g.speed), vel3(g.altitude_rate), feet(g.altitude)],
        64 => [
            two_int(g.lpd_time, g.lpd_angle),
            vel3(g.altitude_rate),
            feet(g.altitude),
        ],
        68 => [pos7(g.slant_range), round(g.time_to_go), feet(g.delta_h)],
        _ => [0; 3],
    }
}

/// The register showing `v` in `format`.
pub(crate) fn render(format: Format, v: i64) -> Register {
    let sign = if v < 0 { Sign::Minus } else { Sign::Plus };
    let d = |n: i64| Digit::new(u8::try_from(n % 10).unwrap_or(0)).unwrap_or(Digit::BLANK);
    let split = |a: i64, b: i64| Register {
        sign,
        digits: [d(a / 10), d(a), Digit::BLANK, d(b / 10), d(b)],
    };
    match format {
        Format::Octal => {
            let w = v & 0o77777;
            let o = |k: u32| {
                Digit::new(u8::try_from(w >> (3 * k) & 7).unwrap_or(0)).unwrap_or(Digit::BLANK)
            };
            Register {
                sign: Sign::Blank,
                digits: [o(4), o(3), o(2), o(1), o(0)],
            }
        }
        Format::MinSec => {
            let s = v.abs().min(59 * 60 + 59);
            split(s / 60, s % 60)
        }
        Format::TwoInt => {
            let v = v.abs();
            split(v / 100 % 100, v % 100)
        }
        _ => {
            let v = i32::try_from(v.clamp(-99_999, 99_999)).unwrap_or(0);
            Register::from_value(v).unwrap_or(Register::BLANK)
        }
    }
}

/// The loaded values could not be stored.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Rejected;

/// Stores loaded values (display units; `None` for a component not loaded) into noun `n`.
pub(crate) fn store(n: u8, values: [Option<i64>; 3], lgc: &mut Lgc) -> Result<(), Rejected> {
    match n {
        9 => {
            for (code, v) in lgc.alarms.iter_mut().zip(values) {
                if let Some(v) = v {
                    *code = u16::try_from(v & 0o77777).map_err(|_| Rejected)?;
                }
            }
            Ok(())
        }
        36 => {
            // "IN LOADING AN HOURS, MINUTES, SECONDS NOUN, ALL 3 WORDS MUST BE LOADED, OR ALARM."
            let [Some(h), Some(m), Some(cs)] = values else {
                return Err(Rejected);
            };
            if h < 0 || !(0..60).contains(&m) || !(0..6000).contains(&cs) {
                return Err(Rejected);
            }
            let centis = u64::try_from((h * 60 + m) * 6000 + cs).map_err(|_| Rejected)?;
            lgc.clock = Duration::from_millis(centis * 10);
            Ok(())
        }
        _ => Err(Rejected),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsky::{Register, Sign};
    use crate::simplified::Lgc;
    use std::time::Duration;

    fn text(format: Format, v: i64) -> String {
        render(format, v).text()
    }

    #[test]
    fn octal_shows_five_octal_digits_without_sign() {
        assert_eq!(text(Format::Octal, 0o1202), " 01202");
        assert_eq!(text(Format::Octal, 0o77777), " 77777");
        assert_eq!(render(Format::Octal, 0).sign, Sign::Blank);
    }

    #[test]
    fn decimal_formats_show_a_sign_and_clamp() {
        for f in [
            Format::Hours,
            Format::Minutes,
            Format::Centiseconds,
            Format::Vel3,
        ] {
            assert_eq!(text(f, 345), "+00345");
            assert_eq!(text(f, -7), "-00007");
            assert_eq!(text(f, 123_456), "+99999");
            assert_eq!(text(f, -123_456), "-99999");
        }
    }

    #[test]
    fn min_sec_shows_mm_blank_ss_up_to_59_59() {
        assert_eq!(text(Format::MinSec, 125), "+02 05");
        assert_eq!(text(Format::MinSec, 59 * 60 + 59), "+59 59");
        assert_eq!(text(Format::MinSec, 10_000), "+59 59");
        assert_eq!(text(Format::MinSec, -61), "-01 01");
    }

    #[test]
    fn two_integers_show_d1d2_blank_d4d5() {
        assert_eq!(text(Format::TwoInt, 3547), "+35 47");
        assert_eq!(text(Format::TwoInt, 905), "+09 05");
    }

    #[test]
    fn si_values_convert_to_the_displayed_units() {
        // −10 m/s = −32.808 ft/s, shown in tenths.
        assert_eq!(vel3(-10.0), -328);
        // 1000 m = 3280.84 ft.
        assert_eq!(feet(1000.0), 3281);
        // 18 520 m = 10 nmi, shown in tenths.
        assert_eq!(pos7(18_520.0), 100);
        // Half away from zero.
        assert_eq!(feet(0.3048 * 2.5), 3);
        assert_eq!(feet(-0.3048 * 2.5), -3);
    }

    #[test]
    fn the_noun_table() {
        let n09 = noun(9).unwrap();
        assert_eq!(n09.base, Base::Octal);
        assert!(n09.loadable);
        assert_eq!(n09.formats, [Format::Octal; 3]);
        let n36 = noun(36).unwrap();
        assert_eq!(n36.base, Base::Decimal);
        assert!(n36.loadable);
        assert_eq!(
            n36.formats,
            [Format::Hours, Format::Minutes, Format::Centiseconds]
        );
        for n in [60, 63, 64, 68] {
            let d = noun(n).unwrap();
            assert_eq!(d.base, Base::Decimal, "N{n}");
            assert!(!d.loadable, "N{n}");
        }
        assert_eq!(
            noun(60).unwrap().formats,
            [Format::Vel3, Format::Vel3, Format::CompAlt]
        );
        assert_eq!(
            noun(64).unwrap().formats,
            [Format::TwoInt, Format::Vel3, Format::CompAlt]
        );
        assert_eq!(
            noun(68).unwrap().formats,
            [Format::Pos7, Format::MinSec, Format::CompAlt]
        );
        // N69 is SPARE in Luminary099; anything else is outside the subset.
        for n in [0, 1, 10, 61, 69, 99] {
            assert!(noun(n).is_none(), "N{n}");
        }
    }

    #[test]
    fn reading_the_computer_state() {
        let mut lgc = Lgc::new();
        lgc.clock = Duration::from_millis(3_723_450); // 1 h 2 min 3.45 s
        lgc.alarms = [0o1202, 0, 0o1202];
        assert_eq!(read(36, &lgc), [1, 2, 345]);
        assert_eq!(read(9, &lgc), [0o1202, 0, 0o1202]);
        let g = &mut lgc.guidance;
        g.horizontal_velocity = 100.0;
        g.speed = 200.0;
        g.altitude_rate = -10.0;
        g.altitude = 1000.0;
        g.lpd_time = 35.4;
        g.lpd_angle = 47.0;
        g.slant_range = 18_520.0;
        g.time_to_go = 125.0;
        g.delta_h = -30.48;
        assert_eq!(read(60, &lgc), [3281, -328, 3281]);
        assert_eq!(read(63, &lgc), [6562, -328, 3281]);
        assert_eq!(read(64, &lgc), [3547, -328, 3281]);
        assert_eq!(read(68, &lgc), [100, 125, -100]);
    }

    #[test]
    fn storing_loaded_values() {
        let mut lgc = Lgc::new();
        assert!(store(9, [Some(0o1202), None, None], &mut lgc).is_ok());
        assert_eq!(lgc.alarms, [0o1202, 0, 0]);
        assert!(store(36, [Some(1), Some(2), Some(300)], &mut lgc).is_ok());
        assert_eq!(lgc.clock, Duration::from_secs(3723));
        // HMS: all three words, minutes and seconds below 60, nothing negative.
        for bad in [
            [Some(1), Some(60), Some(0)],
            [Some(1), Some(0), Some(6000)],
            [Some(-1), Some(0), Some(0)],
            [Some(1), None, Some(0)],
        ] {
            assert!(store(36, bad, &mut lgc).is_err(), "{bad:?}");
        }
        assert_eq!(lgc.clock, Duration::from_secs(3723));
        assert!(store(60, [Some(1), Some(1), Some(1)], &mut lgc).is_err());
        let _ = Register::BLANK;
    }
}
