//! The LM's alignment optical telescope on the lunar surface (APS-124): six detents, the reticle's
//! cursor and spiral the crew turns and reads, and the stars in the field. The geometry is the
//! flight software's ([`apollosim_agc::simplified::aot`], after Luminary's OANB, R59 and SURFSTAR
//! [SRC-01]); the stars are the computer's 37 and the bright stars to magnitude 3.5 [SRC-42], seen
//! from the site at the time.
//!
//! The AOT is fixed to the navigation base: the field turns with the vehicle, not the platform.
//!
//! Simplifications: no Sun or Earth glare, no window shade, the closed detent (Apollo 11's number
//! 5, in the Sun) shows its stars anyway.

use apollosim_agc::simplified::aot;

use crate::{
    math::{Quat, Vec3},
    sky, stars,
};

/// A fine step of the reticle's counters, degrees.
pub const FINE: f64 = 0.01;
/// A coarse step, degrees.
pub const COARSE: f64 = 1.0;

/// The telescope: its detent and the reticle's counters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aot {
    /// The detent, 1 to 6.
    pub detent: u8,
    /// The cursor counter, degrees, 0 to 360.
    pub cursor: f64,
    /// The spiral counter, degrees, 0 to 360.
    pub spiral: f64,
    /// Whether the counters turn by [`COARSE`] steps rather than [`FINE`] ones.
    pub coarse: bool,
}

impl Default for Aot {
    /// The front detent, the counters at zero, coarse steps.
    fn default() -> Self {
        Aot {
            detent: 2,
            cursor: 0.0,
            spiral: 0.0,
            coarse: true,
        }
    }
}

/// A star in the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldStar {
    /// The navigation star's number (1–37), or `None` for a background star.
    pub number: Option<u8>,
    /// The visual magnitude (the navigation stars count as 1).
    pub magnitude: f64,
    /// The angle from the optic axis, degrees.
    pub separation: f64,
    /// The polar angle about the axis from the reticle's reference, degrees, 0 to 360.
    pub polar: f64,
    /// The cursor and the spiral (degrees) that fall on the star.
    pub reticle: (f64, f64),
}

/// A counter brought into [0, 360).
fn wrap(degrees: f64) -> f64 {
    let d = degrees.rem_euclid(360.0);
    // Two decimals, as the counters read.
    let d = (d * 100.0).round() / 100.0;
    if d >= 360.0 { 0.0 } else { d }
}

impl Aot {
    /// The detent's azimuth and elevation, radians.
    pub fn axis(&self) -> (f64, f64) {
        aot::detent(self.detent).unwrap_or((0.0, std::f64::consts::FRAC_PI_4))
    }

    /// The detent's name.
    pub fn detent_name(&self) -> &'static str {
        aot::DETENT_NAMES[usize::from(self.detent.clamp(1, 6) - 1)]
    }

    /// Turns the telescope to the next detent, 6 back to 1.
    pub fn next_detent(&mut self) {
        self.detent = self.detent % 6 + 1;
    }

    /// The step the counters turn by, degrees.
    pub fn step(&self) -> f64 {
        if self.coarse { COARSE } else { FINE }
    }

    /// Turns the cursor by `steps` steps.
    pub fn turn_cursor(&mut self, steps: f64) {
        self.cursor = wrap(self.cursor + steps * self.step());
    }

    /// Turns the spiral by `steps` steps.
    pub fn turn_spiral(&mut self, steps: f64) {
        self.spiral = wrap(self.spiral + steps * self.step());
    }

    /// A navigation-base direction in the simulation frame for the vehicle at `attitude` (body
    /// to simulation frame), and back.
    fn to_body(attitude: Quat, v: Vec3) -> [f64; 3] {
        let b = attitude.conjugate().rotate(v);
        [b.x, b.y, b.z]
    }

    /// Where `star` (simulation frame) stands in the field, if in it.
    fn place(&self, attitude: Quat, star: Vec3) -> Option<(f64, f64, (f64, f64))> {
        let (az, el) = self.axis();
        let body = Self::to_body(attitude, star);
        let (sep, polar) = aot::in_field(body, az, el)?;
        let (c, s) = aot::reticle(body, az, el)?;
        Some((
            sep.to_degrees(),
            polar.to_degrees(),
            (wrap(c.to_degrees()), wrap(s.to_degrees())),
        ))
    }

    /// The stars in the field at ground elapsed time `get` (s), the vehicle at `attitude`: the
    /// navigation stars first, then the background, brightest first.
    pub fn field(&self, get: f64, attitude: Quat) -> Vec<FieldStar> {
        let mut out: Vec<FieldStar> = sky::stars(get)
            .into_iter()
            .zip(1u8..)
            .filter_map(|(star, n)| {
                self.place(attitude, star)
                    .map(|(separation, polar, reticle)| FieldStar {
                        number: Some(n),
                        magnitude: 1.0,
                        separation,
                        polar,
                        reticle,
                    })
            })
            .collect();
        let turn = sky::to_site(get);
        let mut background: Vec<FieldStar> = stars::bright()
            .filter_map(|(star, magnitude)| {
                let at = turn.rotate(star);
                // The navigation stars are drawn once.
                if sky::stars(get).iter().any(|s| s.dot(at) > 0.999_999) {
                    return None;
                }
                self.place(attitude, at)
                    .map(|(separation, polar, reticle)| FieldStar {
                        number: None,
                        magnitude,
                        separation,
                        polar,
                        reticle,
                    })
            })
            .collect();
        background.sort_by(|a, b| a.magnitude.total_cmp(&b.magnitude));
        out.append(&mut background);
        out
    }

    /// The navigation-base line of sight the counters read now, in the simulation frame for the
    /// vehicle at `attitude`: SURFSTAR's.
    pub fn line_of_sight(&self, attitude: Quat) -> Vec3 {
        let (az, el) = self.axis();
        let [x, y, z] = aot::star(self.cursor.to_radians(), self.spiral.to_radians(), az, el);
        attitude.rotate(Vec3::new(x, y, z))
    }

    /// How far (degrees) the counters' line of sight is from navigation star `number` (1–37) at
    /// `get`, the vehicle at `attitude`.
    pub fn error(&self, get: f64, attitude: Quat, number: u8) -> Option<f64> {
        let star = *sky::stars(get).get(usize::from(number).checked_sub(1)?)?;
        let los = self.line_of_sight(attitude);
        Some(los.cross(star).norm().atan2(los.dot(star)).to_degrees())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rigel, navigation star 10 (code 12, keyed in octal), at Apollo 11's first two-star
    /// alignment.
    const RIGEL: u8 = 10;
    /// Sirius, star 13 (code 15).
    const SIRIUS: u8 = 13;
    const ALIGNMENT: f64 = 103.0 * 3600.0 + 47.0 * 60.0;

    fn left_rear() -> Aot {
        Aot {
            detent: 6,
            ..Aot::default()
        }
    }

    #[test]
    fn rigel_is_in_the_left_rear_detent_at_the_first_alignment() {
        // Apollo 11 marked Rigel in detent 6; "Sirius and Rigel out at detent 6" [SRC-49].
        let field = left_rear().field(ALIGNMENT, Quat::IDENTITY);
        for star in [RIGEL, SIRIUS] {
            assert!(field.iter().any(|s| s.number == Some(star)), "{field:?}");
        }
        assert!(field.iter().any(|s| s.number.is_none()), "a background");
    }

    #[test]
    fn apollo_11_s_other_stars_are_in_their_detents() {
        // Navi (3) in detent 4 at 103:47; Capella (11) in 4 at 122:17 and 123:49 [SRC-49].
        for (get, detent, star) in [
            (ALIGNMENT, 4, 3),
            ((122 * 3600 + 17 * 60) as f64, 4, 11),
            ((123 * 3600 + 49 * 60) as f64, 4, 11),
        ] {
            let aot = Aot {
                detent,
                ..Aot::default()
            };
            let field = aot.field(get, Quat::IDENTITY);
            assert!(
                field.iter().any(|s| s.number == Some(star)),
                "{star} in {detent}"
            );
        }
    }

    #[test]
    fn the_acquisition_aid_s_counters_put_the_reticle_on_rigel() {
        let mut aot = left_rear();
        let rigel = aot
            .field(ALIGNMENT, Quat::IDENTITY)
            .into_iter()
            .find(|s| s.number == Some(RIGEL))
            .unwrap();
        (aot.cursor, aot.spiral) = rigel.reticle;
        let error = aot.error(ALIGNMENT, Quat::IDENTITY, RIGEL).unwrap();
        assert!(error < 0.002, "{error}°");
        // A degree off on the spiral puts the line of sight about 0.08° away.
        aot.turn_spiral(1.0);
        let off = aot.error(ALIGNMENT, Quat::IDENTITY, RIGEL).unwrap();
        assert!((off - 1.0 / 12.0).abs() < 0.01, "{off}°");
    }

    #[test]
    fn the_counters_step_and_wrap_and_the_detents_go_round() {
        let mut aot = Aot::default();
        aot.turn_cursor(-1.0);
        assert_eq!(aot.cursor, 359.0);
        aot.coarse = false;
        aot.turn_cursor(150.0);
        assert_eq!(aot.cursor, 0.5);
        aot.turn_spiral(-1.0);
        assert_eq!(aot.spiral, 359.99);
        for expect in [3, 4, 5, 6, 1, 2] {
            aot.next_detent();
            assert_eq!(aot.detent, expect);
        }
        assert_eq!(aot.detent_name(), "front");
    }
}
