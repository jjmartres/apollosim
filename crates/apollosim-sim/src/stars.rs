//! The sky the command module's optics see (APS-112): the 37 navigation stars of the flight
//! software's catalogue [SRC-02 `STAR_TABLES.agc` CATLOG, the same as [`crate::sky::CATALOGUE`]]
//! over the bright stars of the Yale Bright Star Catalogue to magnitude 3.5 [SRC-42], all as unit
//! vectors in the basic reference frame (mean equator and equinox of July 1969; the cruise's
//! inertial frame of date differs from it by less than 0.001°).

use crate::{math::Vec3, sky::CATALOGUE};

#[path = "stars_table.rs"]
mod table;

pub use table::BRIGHT;

/// The number of navigation stars.
pub const NAVIGATION_STARS: u8 = 37;

/// The navigation star of DSKY code `code` (octal digits as keyed, e.g. `0o36` for Vega: the
/// codes are the star's number written in octal), if it is one of the 37.
pub fn navigation(code: u8) -> Option<Vec3> {
    let n = usize::from(code);
    if n == 0 || n > usize::from(NAVIGATION_STARS) {
        return None;
    }
    let [x, y, z] = CATALOGUE[n - 1];
    Some(Vec3::new(x, y, z))
}

/// The DSKY code of navigation star number `n` (1–37), as the crew reads it: its octal digits
/// read as a decimal number (Vega, the 30th star, is "36").
pub fn code_label(n: u8) -> u16 {
    u16::from(n / 8) * 10 + u16::from(n % 8)
}

/// A star of the background: its direction and visual magnitude.
pub fn bright() -> impl Iterator<Item = (Vec3, f64)> {
    BRIGHT
        .iter()
        .map(|&(_, [x, y, z], m)| (Vec3::new(x, y, z), m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_background_holds_the_287_stars_to_magnitude_3_5() {
        assert_eq!(BRIGHT.len(), 287);
        for (d, m) in bright() {
            assert!((d.norm() - 1.0).abs() < 1e-8);
            assert!(m <= 3.5);
        }
    }

    #[test]
    fn vega_is_navigation_star_30_and_code_36() {
        // HR 7001, Vega, precessed to 1969: within 0.01° of the flight software's star 30.
        let vega = BRIGHT.iter().find(|s| s.0 == 7001).map(|s| s.1).unwrap();
        let star = navigation(0o36).unwrap();
        let cos = star.dot(Vec3::new(vega[0], vega[1], vega[2]));
        assert!(
            cos > (0.01f64).to_radians().cos(),
            "{}",
            cos.acos().to_degrees()
        );
        assert_eq!(code_label(30), 36);
        assert_eq!(code_label(31), 37);
        assert_eq!(code_label(1), 1);
    }

    #[test]
    fn codes_outside_the_catalogue_name_no_star() {
        assert!(navigation(0).is_none());
        assert!(navigation(38).is_none());
        assert!(navigation(37).is_some());
    }
}
