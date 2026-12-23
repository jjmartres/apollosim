//! The noun table: what each noun shows and how (Luminary099 `PINBALL_NOUN_TABLES.agc`: NNADTAB,
//! NNTYPTAB, IDADDTAB and the scale factor codes).
//!
//! Values travel in display units: an octal word, whole hours, minutes, centiseconds, tenths of
//! ft/s, feet, tenths of a nautical mile, seconds (MIN/SEC), or two integers packed as
//! `a * 100 + b` (2INT).

use std::time::Duration;

use super::Lgc;
use crate::dsky::{Digit, Register, Sign};
use crate::reference::{Base, Component, Format, Format::*, Noun};

/// The nouns of the subset, from NNADTAB and NNTYPTAB. N69 is SPARE in Luminary099, so it is not
/// here.
pub(crate) const NOUNS: &[Noun] = &[
    // 01 SPECIFY ADDRESS (FRACTIONAL): a machine-address noun; PINBALL asks for the address
    // (in R3) before the data. Its three words from that address (APS-113).
    Noun {
        number: 1,
        name: "SPECIFY ADDRESS (FRACTIONAL)",
        components: [
            c("WORD AT THE ADDRESS", Octal),
            c("WORD AT THE ADDRESS + 1", Octal),
            c("WORD AT THE ADDRESS + 2", Octal),
        ],
        base: Base::Octal,
        loadable: true,
    },
    // 07 (NNADTAB: "ECADR OF WORD TO BE MODIFIED, ONES FOR BITS TO BE MODIFIED, 1 TO SET OR 0
    // 04 (P57): the gravity error angle (APS-124).
    Noun {
        number: 4,
        name: "ANGLE",
        components: [
            c("GRAVITY ERROR ANGLE", Degrees),
            c("SPARE", Degrees),
            c("SPARE", Degrees),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 05 STAR ANGLE DIFFERENCE: 1COMP DPDEG(360) (APS-124).
    Noun {
        number: 5,
        name: "ANGLE",
        components: [
            c("STAR ANGLE DIFFERENCE", Degrees),
            c("SPARE", Degrees),
            c("SPARE", Degrees),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 06 OPTION CODE: 3COMP OCTAL ONLY (APS-124).
    Noun {
        number: 6,
        name: "OPTION CODE",
        components: [
            c("OPTION CODE", Octal),
            c("DATA", Octal),
            c("FLAG BITS", Octal),
        ],
        base: Base::Octal,
        loadable: true,
    },
    // TO RESET SELECTED BITS"): 3COMP OCTAL ONLY (APS-113).
    Noun {
        number: 7,
        name: "SET OR RESET BITS OF A WORD",
        components: [
            c("ECADR OF WORD TO BE MODIFIED", Octal),
            c("ONES FOR BITS TO BE MODIFIED", Octal),
            c("1 TO SET OR 0 TO RESET SELECTED BITS", Octal),
        ],
        base: Base::Octal,
        loadable: true,
    },
    // 09 ALARM CODES (FAILREG): 3COMP OCTAL ONLY.
    Noun {
        number: 9,
        name: "ALARM CODES",
        components: [
            c("FIRST ALARM", Octal),
            c("SECOND ALARM", Octal),
            c("LAST ALARM", Octal),
        ],
        base: Base::Octal,
        loadable: true,
    },
    // 11 TIME OF CSI: 3COMP HMS (APS-103).
    Noun {
        number: 11,
        name: "TIME OF CSI",
        components: [
            c("HOURS", Hours),
            c("MINUTES", Minutes),
            c("SECONDS", Centiseconds),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 13 TIME OF CDH: 3COMP HMS (APS-103).
    Noun {
        number: 13,
        name: "TIME OF CDH",
        components: [
            c("HOURS", Hours),
            c("MINUTES", Minutes),
            c("SECONDS", Centiseconds),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 18: 3COMP DPDEG(360) (APS-103).
    Noun {
        number: 18,
        name: "AUTO MANEUVER BALL ANGLES",
        components: [
            c("ROLL (OUTER GIMBAL)", Degrees),
            c("PITCH (INNER GIMBAL)", Degrees),
            c("YAW (MIDDLE GIMBAL)", Degrees),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 22 NEW ICDU ANGLES: 3COMP DPDEG(360) (APS-124).
    Noun {
        number: 22,
        name: "NEW ICDU ANGLES",
        components: [
            c("OUTER GIMBAL", Degrees),
            c("INNER GIMBAL", Degrees),
            c("MIDDLE GIMBAL", Degrees),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 25 CHECKLIST (USED WITH V50): the checklist code, octal (APS-124).
    Noun {
        number: 25,
        name: "CHECKLIST",
        components: [c("CHECKLIST", Octal), c("SPARE", Octal), c("SPARE", Octal)],
        base: Base::Octal,
        loadable: false,
    },
    // 33 TIME OF IGNITION: 3COMP HMS (DEC ONLY) (APS-102).
    Noun {
        number: 33,
        name: "TIME OF IGNITION",
        components: [
            c("HOURS", Hours),
            c("MINUTES", Minutes),
            c("SECONDS", Centiseconds),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 34 TIME OF EVENT: 3COMP HMS (DEC ONLY): P57's TALIGN (APS-124).
    Noun {
        number: 34,
        name: "TIME OF EVENT",
        components: [
            c("HOURS", Hours),
            c("MINUTES", Minutes),
            c("SECONDS", Centiseconds),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 36 TIME OF AGC CLOCK (TIME2): 3COMP HMS (DEC ONLY).
    Noun {
        number: 36,
        name: "TIME OF AGC CLOCK",
        components: [
            c("HOURS", Hours),
            c("MINUTES", Minutes),
            c("SECONDS", Centiseconds),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 37 TIME OF TPI: 3COMP HMS (APS-103).
    Noun {
        number: 37,
        name: "TIME OF TPI",
        components: [
            c("HOURS", Hours),
            c("MINUTES", Minutes),
            c("SECONDS", Centiseconds),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 40: TIME FROM IGNITION, VG, DELTA V MEASURED: MIN SEC, VEL3, VEL3 (APS-123).
    Noun {
        number: 40,
        name: "TIME FROM IGNITION, VG, DELTA V",
        components: [
            c("TIME FROM IGNITION", MinSec),
            c("VG", Vel3),
            c("DELTA V MEASURED", Vel3),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 42: APOGEE, PERIGEE, DELTA V REQUIRED: POS7, POS7, VEL3 (APS-123).
    Noun {
        number: 42,
        name: "APOGEE, PERIGEE, DELTA V REQUIRED",
        components: [
            c("APOGEE", Pos7),
            c("PERIGEE", Pos7),
            c("DELTA V REQUIRED", Vel3),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 43: DPDEG, DPDEG, POS7 (P68).
    Noun {
        number: 43,
        name: "LATITUDE, LONGITUDE, ALTITUDE",
        components: [
            c("LATITUDE", Degrees),
            c("LONGITUDE", Degrees),
            c("ALTITUDE", Pos7),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 45: WHOLE, MIN/SEC, DPDEG (APS-103).
    Noun {
        number: 45,
        name: "MARKS, TIME FROM IGNITION, MGA",
        components: [
            c("NUMBER OF RENDEZVOUS RADAR MARKS", CompAlt),
            c("TIME FROM IGNITION OF NEXT BURN", MinSec),
            c("MIDDLE GIMBAL ANGLE", Degrees),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 54: POS5 (shown as POS7), VEL3, DPDEG (APS-103).
    Noun {
        number: 54,
        name: "RANGE, RANGE RATE, THETA",
        components: [c("RANGE", Pos7), c("RANGE RATE", Vel3), c("THETA", Degrees)],
        base: Base::Decimal,
        loadable: false,
    },
    // 55: WHOLE, DPDEG, DPDEG (APS-103).
    Noun {
        number: 55,
        name: "PERIGEE CODE, ELEVATION ANGLE, CENTRAL ANGLE",
        components: [
            c("NUMBER OF APSIDAL CROSSINGS", CompAlt),
            c("ELEVATION ANGLE", Degrees),
            c("CENTRAL ANGLE OF PASSIVE VEHICLE", Degrees),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 58: POS4, VEL3, VEL3 (APS-103).
    Noun {
        number: 58,
        name: "POST-TPI PERIGEE, DELTA V TPI, DELTA V TPF",
        components: [
            c("PERIGEE ALTITUDE AFTER TPI", Pos7),
            c("DELTA V FOR TPI", Vel3),
            c("DELTA V FOR TPF", Vel3),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 59: 3COMP VEL3 (APS-103).
    Noun {
        number: 59,
        name: "DELTA VELOCITY LOS",
        components: [
            c("DELTA V ALONG LINE OF SIGHT", Vel3),
            c("DELTA V NORMAL TO LOS, IN PLANE", Vel3),
            c("DELTA V NORMAL TO LOS, OUT OF PLANE", Vel3),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 60: VEL3, VEL3, COMP ALT.
    Noun {
        number: 60,
        name: "VELOCITY, ALTITUDE RATE, ALTITUDE",
        components: [
            c("HORIZONTAL VELOCITY", Vel3),
            c("ALTITUDE RATE", Vel3),
            c("COMPUTED ALTITUDE", CompAlt),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 63: VEL3, VEL3, COMP ALT.
    Noun {
        number: 61,
        name: "TIME TO GO, TIME FROM IGN, CROSSRANGE",
        components: [
            c("TIME TO GO IN BRAKING PHASE", MinSec),
            c("TIME FROM IGNITION", MinSec),
            c("CROSSRANGE DISTANCE", Pos7),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    Noun {
        number: 62,
        name: "VELOCITY, TIME FROM IGNITION, DELTA V",
        components: [
            c("ABSOLUTE VALUE OF VELOCITY", Vel3),
            c("TIME FROM IGNITION", MinSec),
            c("ACCUMULATED DELTA V", Vel3),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    Noun {
        number: 63,
        name: "SPEED, ALTITUDE RATE, ALTITUDE",
        components: [
            c("ABSOLUTE VALUE OF VELOCITY", Vel3),
            c("ALTITUDE RATE", Vel3),
            c("COMPUTED ALTITUDE", CompAlt),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 64: 2INT, VEL3, COMP ALT.
    Noun {
        number: 64,
        name: "LPD, ALTITUDE RATE, ALTITUDE",
        components: [
            c("TIME LEFT FOR REDESIGNATION -- LPD ANGLE", TwoInt),
            c("ALTITUDE RATE", Vel3),
            c("COMPUTED ALTITUDE", CompAlt),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 68: POS7, MIN/SEC, COMP ALT.
    Noun {
        number: 68,
        name: "RANGE, TIME TO GO, DELTA H",
        components: [
            // "SLANT RANGE TO LANDING SIGHT" in the source.
            c("SLANT RANGE TO LANDING SITE", Pos7),
            c("TIME TO GO IN BRAKING PHASE", MinSec),
            c("LR ALTITUDE -- COMPUTED ALTITUDE", CompAlt),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 70 and 71 (P57): the star code, then the AOT detent and the star code, octal (APS-124).
    Noun {
        number: 70,
        name: "STAR CODE",
        components: [c("STAR CODE", Octal), c("SPARE", Octal), c("SPARE", Octal)],
        base: Base::Octal,
        loadable: true,
    },
    Noun {
        number: 71,
        name: "AOT DETENT CODE / STAR CODE",
        components: [
            c("DETENT CODE / STAR CODE", Octal),
            c("SPARE", Octal),
            c("SPARE", Octal),
        ],
        base: Base::Octal,
        loadable: true,
    },
    // 72: DPDEG, DPDEG; the third register shows the radar's data good (a simplification, APS-103).
    Noun {
        number: 72,
        name: "RR TRUNNION ANGLE, RR SHAFT ANGLE",
        components: [
            c("RR TRUNNION ANGLE", Degrees),
            c("RR SHAFT ANGLE", Degrees),
            c("RR DATA GOOD (1)", CompAlt),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 74: 3COMP MIN/SEC, DPDEG(360), DPDEG(360) (APS-102).
    Noun {
        number: 74,
        name: "TIME TO IGNITION, YAW, PITCH",
        components: [
            c("TIME FROM IGNITION", MinSec),
            c("YAW AFTER VERTICAL RISE", Degrees),
            c("PITCH AFTER VERTICAL RISE", Degrees),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 75: POS7, MIN/SEC, MIN/SEC (APS-103).
    Noun {
        number: 75,
        name: "DELTA ALTITUDE CDH, DELTA TIME CDH, DELTA TIME TPI",
        components: [
            c("DELTA ALTITUDE AT CDH", Pos7),
            c("DELTA TIME CDH-CSI OR TPI-CDH", MinSec),
            c("DELTA TIME TPI-CDH OR TPI-NOMTPI", MinSec),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 76: 3COMP VEL3, VEL3, POS4 (APS-102).
    Noun {
        number: 76,
        name: "DESIRED HORIZONTAL VELOCITY",
        components: [
            c("DESIRED HORIZONTAL VELOCITY", Vel3),
            c("DESIRED RADIAL VELOCITY", Vel3),
            c("CROSS-RANGE DISTANCE", Pos7),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 79 (P57, R59): the AOT reticle's cursor and spiral, and the detent (APS-124).
    Noun {
        number: 79,
        name: "CURSOR ANGLE, SPIRAL ANGLE, POSITION CODE",
        components: [
            c("CURSOR ANGLE", Degrees),
            c("SPIRAL ANGLE", Degrees),
            c("POSITION CODE", CompAlt),
        ],
        base: Base::Decimal,
        loadable: true,
    },
    // 81: 3COMP VEL3, local vertical axes (APS-103).
    Noun {
        number: 81,
        name: "DELTA V (LV)",
        components: [
            c("DELTA V X", Vel3),
            c("DELTA V Y", Vel3),
            c("DELTA V Z", Vel3),
        ],
        base: Base::Decimal,
        // P30 takes the PAD's velocity change (APS-123).
        loadable: true,
    },
    // 82: 3COMP VEL3, local vertical axes (APS-103).
    Noun {
        number: 82,
        name: "DELTA V CDH (LV)",
        components: [
            c("DELTA V X", Vel3),
            c("DELTA V Y", Vel3),
            c("DELTA V Z", Vel3),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 85: 3COMP VEL3, body axes (APS-103).
    Noun {
        number: 85,
        name: "VG (LM BODY AXES)",
        components: [c("VG X", Vel3), c("VG Y", Vel3), c("VG Z", Vel3)],
        base: Base::Decimal,
        loadable: false,
    },
    // 89 (P57): the landing site, degrees and nautical miles (APS-124).
    Noun {
        number: 89,
        name: "LANDING SITE",
        components: [
            c("LATITUDE", FineDegrees),
            c("LONGITUDE/2", FineDegrees),
            c("ALTITUDE (NM)", Degrees),
        ],
        base: Base::Decimal,
        loadable: false,
    },
    // 93 (P57): the gyro torquing angles (APS-124).
    Noun {
        number: 93,
        name: "DELTA GYRO ANGLES",
        components: [
            c("X", FineDegrees),
            c("Y", FineDegrees),
            c("Z", FineDegrees),
        ],
        base: Base::Decimal,
        loadable: false,
    },
];

/// A component named `name`, shown as `format`.
const fn c(name: &'static str, format: Format) -> Component {
    Component { name, format }
}

/// The noun `n`, if it is in the subset.
pub(crate) fn noun(n: u8) -> Option<&'static Noun> {
    NOUNS.iter().find(|noun| noun.number == n)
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

/// Radians to degrees.
fn degrees(a: f64) -> f64 {
    a.to_degrees()
}

/// Radians to degrees in [0, 360).
fn degrees360(a: f64) -> f64 {
    a.to_degrees().rem_euclid(360.0)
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
        33 | 11 | 13 | 37 => {
            let r = &lgc.rendezvous.targets;
            let at = match n {
                11 => r.tcsi,
                13 => r.tcdh,
                37 => r.ttpi,
                _ => lgc.tig,
            };
            let t = i64::try_from(at.as_millis() / 10).unwrap_or(i64::MAX);
            [t / 360_000, t / 6000 % 60, t % 6000]
        }
        4 => [round(degrees(lgc.surface.gravity_error) * 100.0), 0, 0],
        22 => {
            let g = lgc.surface.gimbals;
            [g.outer, g.inner, g.middle].map(|a| round(degrees360(a) * 100.0))
        }
        5 => [round(degrees(lgc.surface.difference) * 100.0), 0, 0],
        6 if lgc.surface.stage == super::p57::Stage::Technique => {
            [0o10, i64::from(lgc.surface.technique), 0o100]
        }
        6 => [1, i64::from(lgc.surface.option), 0],
        34 => {
            let t = i64::try_from(lgc.surface.talign.as_millis() / 10).unwrap_or(i64::MAX);
            [t / 360_000, t / 6000 % 60, t % 6000]
        }
        25 => [
            if lgc.surface.stage == super::p57::Stage::Check {
                0o14
            } else {
                0
            },
            0,
            0,
        ],
        70 => [i64::from(lgc.surface.code), 0, 0],
        71 => [
            i64::from(lgc.surface.detent) * 0o100 + i64::from(lgc.surface.code),
            0,
            0,
        ],
        79 => {
            let s = &lgc.surface;
            let (cursor, spiral, detent) = if s.stage == super::p57::Stage::Aid {
                s.aid
            } else {
                (s.reticle.0, s.reticle.1, s.detent)
            };
            [
                round(cursor * 100.0),
                round(spiral * 100.0),
                i64::from(detent),
            ]
        }
        89 => {
            let (latitude, longitude) = super::landing::coordinates([1.0, 0.0, 0.0]);
            let altitude = (super::landing::site_radius() - 1_738_000.0) / 1852.0;
            [
                round(latitude * 1000.0),
                round(longitude / 2.0 * 1000.0),
                round(altitude * 100.0),
            ]
        }
        93 => lgc.surface.angles.map(|a| round(degrees(a) * 1000.0)),
        18 if lgc.program == 40 => lgc.external.ball.map(|a| round(degrees360(a) * 100.0)),
        18 => lgc.rendezvous.ball.map(|a| round(degrees360(a) * 100.0)),
        45 => {
            let r = &lgc.rendezvous;
            let tfi = r
                .maneuver
                .map_or(0.0, |m| m.tig.as_secs_f64() - lgc.clock.as_secs_f64());
            [
                i64::from(r.marks),
                round(-tfi),
                round(degrees(r.solution.mga) * 100.0),
            ]
        }
        54 => {
            let (range, rate, theta) = lgc.rendezvous_range();
            [pos7(range), vel3(rate), round(degrees360(theta) * 100.0)]
        }
        55 => {
            let t = &lgc.rendezvous.targets;
            [
                i64::from(t.nn),
                round(degrees(t.elevation) * 100.0),
                round(degrees(t.central_angle) * 100.0),
            ]
        }
        58 => {
            let s = &lgc.rendezvous.solution;
            [pos7(s.post_tpi_perilune), vel3(s.dv_tpi), vel3(s.dv_tpf)]
        }
        59 => lgc.rendezvous.solution.dv_los.map(vel3),
        72 => {
            let r = lgc.rendezvous.radar;
            [
                round(degrees360(r.trunnion) * 100.0),
                round(degrees360(r.shaft) * 100.0),
                i64::from(r.data_good),
            ]
        }
        75 => {
            let s = &lgc.rendezvous.solution;
            [pos7(s.diff_alt), round(s.times[0]), round(s.times[1])]
        }
        81 if matches!(lgc.program, 30 | 40) || lgc.external.planned() => {
            lgc.external.dv_lv.map(vel3)
        }
        81 => lgc.rendezvous.solution.dv_lv.map(vel3),
        40 => {
            let (tfi, vg, measured) = lgc.external_n40();
            [round(tfi), vel3(vg), vel3(measured)]
        }
        42 => {
            let x = &lgc.external;
            let (ha, hp) = x.apsides;
            [pos7(ha), pos7(hp), vel3(super::conic::norm(x.delta_v))]
        }
        82 => lgc.rendezvous.solution.dv_cdh.map(vel3),
        85 if lgc.program == 40 => lgc.external_vg_body().map(vel3),
        85 => lgc.rendezvous.vg_body.map(vel3),
        74 => [
            round(g.time_from_ignition),
            round(g.yaw * 100.0),
            round(g.pitch * 100.0),
        ],
        76 => {
            let t = &lgc.ascent_targets;
            [vel3(t.horizontal), vel3(t.radial), pos7(t.crossrange)]
        }
        43 => [
            round(g.latitude * 100.0),
            round(g.longitude * 100.0),
            pos7(g.altitude),
        ],
        60 => [
            vel3(g.horizontal_velocity),
            vel3(g.altitude_rate),
            feet(g.altitude),
        ],
        61 => [
            round(g.time_to_go),
            round(g.time_from_ignition),
            pos7(g.crossrange),
        ],
        62 => [
            vel3(g.speed),
            round(g.time_from_ignition),
            vel3(g.delta_v_total),
        ],
        63 => [vel3(g.speed), vel3(g.altitude_rate), feet(g.altitude)],
        64 => [
            two_int(g.lpd_time, g.lpd_angle),
            vel3(g.altitude_rate),
            feet(g.altitude),
        ],
        68 => [pos7(g.slant_range), round(g.time_to_go), feet(g.delta_h)],
        1 => {
            let at = lgc.machine_address().unwrap_or(0);
            [0, 1, 2].map(|i| i64::from(lgc.read_erasable(at.wrapping_add(i))))
        }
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
        36 | 33 | 34 | 11 | 13 | 37 => {
            // "IN LOADING AN HOURS, MINUTES, SECONDS NOUN, ALL 3 WORDS MUST BE LOADED, OR ALARM."
            let [Some(h), Some(m), Some(cs)] = values else {
                return Err(Rejected);
            };
            if h < 0 || !(0..60).contains(&m) || !(0..6000).contains(&cs) {
                return Err(Rejected);
            }
            let centis = u64::try_from((h * 60 + m) * 6000 + cs).map_err(|_| Rejected)?;
            let time = Duration::from_millis(centis * 10);
            let r = &mut lgc.rendezvous.targets;
            match n {
                36 => lgc.clock = time,
                11 => r.tcsi = time,
                13 => r.tcdh = time,
                37 => r.ttpi = time,
                34 => lgc.surface.talign = time,
                _ => lgc.tig = time,
            }
            Ok(())
        }
        55 => {
            let t = &mut lgc.rendezvous.targets;
            let [nn, e, angle] = values;
            if let Some(nn) = nn {
                t.nn = u8::try_from(nn).ok().filter(|&k| k <= 9).ok_or(Rejected)?;
            }
            if let Some(e) = e {
                t.elevation = (e as f64 / 100.0).to_radians();
            }
            if let Some(angle) = angle {
                t.central_angle = (angle as f64 / 100.0).to_radians();
            }
            Ok(())
        }
        6 if lgc.program == 57 => {
            let Some(v) = values[1] else {
                return Err(Rejected);
            };
            let v = u8::try_from(v).map_err(|_| Rejected)?;
            if lgc.surface.stage == super::p57::Stage::Technique {
                lgc.surface.technique = v;
            } else {
                lgc.surface.option = v;
            }
            Ok(())
        }
        70 if lgc.program == 57 => {
            let code = values[0].and_then(|v| u8::try_from(v).ok());
            lgc.surface.code = code.filter(|c| (1..=37).contains(c)).ok_or(Rejected)?;
            Ok(())
        }
        71 if lgc.program == 57 => {
            let v = values[0]
                .and_then(|v| u16::try_from(v).ok())
                .ok_or(Rejected)?;
            let (detent, code) = ((v >> 6) as u8, (v & 0o77) as u8);
            if !(1..=6).contains(&detent) || !(1..=37).contains(&code) {
                return Err(Rejected);
            }
            (lgc.surface.detent, lgc.surface.code) = (detent, code);
            Ok(())
        }
        79 if lgc.program == 57 => {
            let [cursor, spiral, _] = values;
            let degrees = |v: i64| (v as f64 / 100.0).rem_euclid(360.0);
            if let Some(c) = cursor {
                lgc.surface.reticle.0 = degrees(c);
            }
            if let Some(s) = spiral {
                lgc.surface.reticle.1 = degrees(s);
            }
            Ok(())
        }
        81 if lgc.program == 30 => {
            for (dv, v) in lgc.external.dv_lv.iter_mut().zip(values) {
                if let Some(v) = v {
                    *dv = v as f64 * 0.1 * 0.3048;
                }
            }
            Ok(())
        }
        76 => {
            let t = &mut lgc.ascent_targets;
            let [h, r, x] = values;
            if let Some(h) = h {
                t.horizontal = h as f64 * 0.1 * 0.3048;
            }
            if let Some(r) = r {
                t.radial = r as f64 * 0.1 * 0.3048;
            }
            if let Some(x) = x {
                t.crossrange = x as f64 * 0.1 * 1852.0;
            }
            Ok(())
        }
        1 => {
            let at = lgc.machine_address().ok_or(Rejected)?;
            for (i, v) in (0u16..).zip(values) {
                if let Some(v) = v {
                    let word = u16::try_from(v & 0o77777).map_err(|_| Rejected)?;
                    lgc.write_erasable(at + i, word);
                }
            }
            Ok(())
        }
        7 => {
            let [Some(at), Some(bits), Some(set)] = values else {
                return Err(Rejected);
            };
            let (at, bits) = (
                u16::try_from(at).map_err(|_| Rejected)?,
                u16::try_from(bits & 0o77777).map_err(|_| Rejected)?,
            );
            let word = lgc.read_erasable(at);
            let word = match set {
                1 => word | bits,
                0 => word & !bits,
                _ => return Err(Rejected),
            };
            lgc.write_erasable(at, word);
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
        // Degrees to the hundredth: 23.71° and −0.71°.
        assert_eq!(text(Format::Degrees, 2371), "+02371");
        assert_eq!(text(Format::Degrees, -71), "-00071");
        assert_eq!(
            (Format::Degrees.layout(), Format::Degrees.unit()),
            ("XXX.XX", "deg")
        );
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
        assert_eq!(n09.components.map(|c| c.format), [Format::Octal; 3]);
        let n36 = noun(36).unwrap();
        assert_eq!(n36.base, Base::Decimal);
        assert!(n36.loadable);
        assert_eq!(
            n36.components.map(|c| c.format),
            [Format::Hours, Format::Minutes, Format::Centiseconds]
        );
        for n in [43, 60, 61, 62, 63, 64, 68] {
            let d = noun(n).unwrap();
            assert_eq!(d.base, Base::Decimal, "N{n}");
            assert!(!d.loadable, "N{n}");
        }
        assert_eq!(
            noun(60).unwrap().components.map(|c| c.format),
            [Format::Vel3, Format::Vel3, Format::CompAlt]
        );
        assert_eq!(
            noun(64).unwrap().components.map(|c| c.format),
            [Format::TwoInt, Format::Vel3, Format::CompAlt]
        );
        assert_eq!(
            noun(68).unwrap().components.map(|c| c.format),
            [Format::Pos7, Format::MinSec, Format::CompAlt]
        );
        assert_eq!(
            noun(61).unwrap().components.map(|c| c.format),
            [Format::MinSec, Format::MinSec, Format::Pos7]
        );
        assert_eq!(
            noun(62).unwrap().components.map(|c| c.format),
            [Format::Vel3, Format::MinSec, Format::Vel3]
        );
        // N69 is SPARE in Luminary099; anything else is outside the subset.
        for n in [0, 2, 10, 65, 69, 99] {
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
