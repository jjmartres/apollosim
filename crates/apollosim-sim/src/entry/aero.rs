//! The command module's trim aerodynamics (research R4).
//!
//! The CM flies trimmed, its heat shield forward and tilted by the offset centre of gravity: the
//! lift and drag coefficients at trim come from table I of Graves and Harpold [SRC-45], Apollo
//! 11's command module by Mach number, interpolated linearly between its rows and held beyond
//! them; the reference area is Hillje's [SRC-46].

/// The aerodynamic reference area, m² (129.35 ft²) [SRC-46].
pub const REFERENCE_AREA: f64 = 129.35 * 0.3048 * 0.3048;

/// The hypersonic trim angle of attack, degrees: the angle from the body +X axis to the
/// relative wind's direction of travel, 160.06° [SRC-45 table I, Mach > 29.5].
pub const TRIM_ALPHA: f64 = 160.06;

/// Mach number, trim angle of attack (degrees), lift and drag coefficients [SRC-45 table I].
pub const TABLE: [(f64, f64, f64, f64); 8] = [
    (0.4, 167.14, 0.244_65, 0.853_00),
    (0.9, 161.70, 0.320_74, 1.106_52),
    (1.2, 155.13, 0.478_53, 1.156_0),
    (2.0, 153.14, 0.532_47, 1.272_1),
    (3.0, 154.14, 0.478_83, 1.216_7),
    (4.0, 156.12, 0.441_47, 1.214_8),
    (10.0, 156.79, 0.428_56, 1.224_6),
    (29.5, 160.06, 0.387_73, 1.289_1),
];

/// The trim at a Mach number: angle of attack (degrees), lift and drag coefficients.
pub fn trim(mach: f64) -> (f64, f64, f64) {
    let first = TABLE[0];
    let last = TABLE[TABLE.len() - 1];
    if mach <= first.0 {
        return (first.1, first.2, first.3);
    }
    if mach >= last.0 {
        return (last.1, last.2, last.3);
    }
    let k = TABLE.windows(2).position(|w| mach < w[1].0).unwrap_or(0);
    let (a, b) = (TABLE[k], TABLE[k + 1]);
    let f = (mach - a.0) / (b.0 - a.0);
    let mix = |x: f64, y: f64| x + (y - x) * f;
    (mix(a.1, b.1), mix(a.2, b.2), mix(a.3, b.3))
}

/// The lift and drag coefficients at a Mach number.
pub fn coefficients(mach: f64) -> (f64, f64) {
    let (_, cl, cd) = trim(mach);
    (cl, cd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_rows_are_returned_and_held_beyond() {
        for row in TABLE {
            assert_eq!(trim(row.0), (row.1, row.2, row.3));
        }
        assert_eq!(coefficients(36.0), (0.387_73, 1.289_1));
        assert_eq!(coefficients(0.1), (0.244_65, 0.853_00));
    }

    #[test]
    fn between_rows_it_interpolates() {
        let (cl, cd) = coefficients(7.0);
        assert!((cl - (0.441_47 + 0.428_56) / 2.0).abs() < 1e-12);
        assert!((cd - (1.214_8 + 1.224_6) / 2.0).abs() < 1e-12);
    }

    #[test]
    fn hypersonic_lift_to_drag_is_apollo_11s() {
        // SRC-45: L/D 0.30 at entry.
        let (cl, cd) = coefficients(30.0);
        assert!((cl / cd - 0.300_76).abs() < 1e-4);
        assert!((REFERENCE_AREA - 12.017).abs() < 0.001);
        assert_eq!(trim(35.0).0, TRIM_ALPHA);
    }
}
