//! The Earth's atmosphere for the entry (APS-105): the U.S. Standard Atmosphere 1976 to 86 km,
//! an exponential above it (research R3).
//!
//! Below 86 km the seven layers of the standard, each with its base temperature and lapse rate
//! in geopotential altitude; the pressure by the hydrostatic formulas, the density by the
//! perfect-gas law, the speed of sound from the temperature. Above 86 km the density is
//! interpolated exponentially between the standard's tabulated values (to 200 km, extrapolated
//! beyond); the temperature is held at 86 km's. No winds.

use apollosim_agc::trig::{exp, ln, powf};

/// The Earth's radius of the standard's geopotential altitude, m.
const R0: f64 = 6_356_766.0;
/// g0 M / R*: the hydrostatic constant, K/m.
const GMR: f64 = 0.034_163_195;
/// The specific gas constant of air, J/(kg·K).
pub const GAS: f64 = 287.053;
/// The ratio of specific heats.
const GAMMA: f64 = 1.4;

/// The layers below 86 km: base geopotential altitude (m), lapse rate (K/m), base temperature
/// (K) and base pressure (Pa) [U.S. Standard Atmosphere 1976, table 4].
const LAYERS: [(f64, f64, f64, f64); 7] = [
    (0.0, -0.0065, 288.15, 101_325.0),
    (11_000.0, 0.0, 216.65, 22_632.06),
    (20_000.0, 0.001, 216.65, 5_474.889),
    (32_000.0, 0.0028, 228.65, 868.018_7),
    (47_000.0, 0.0, 270.65, 110.906_3),
    (51_000.0, -0.0028, 270.65, 66.938_87),
    (71_000.0, -0.002, 214.65, 3.956_420),
];

/// The top of the layers: 86 km geometric.
pub const TOP: f64 = 86_000.0;
/// The density above 86 km: geometric altitude (m) and density (kg/m³) [the standard, table 1].
const UPPER: [(f64, f64); 8] = [
    (86_000.0, 6.958e-6),
    (90_000.0, 3.416e-6),
    (100_000.0, 5.604e-7),
    (110_000.0, 9.708e-8),
    (120_000.0, 2.222e-8),
    (130_000.0, 8.152e-9),
    (150_000.0, 2.076e-9),
    (200_000.0, 2.541e-10),
];

/// The air at an altitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    /// Density, kg/m³.
    pub density: f64,
    /// Pressure, Pa.
    pub pressure: f64,
    /// Temperature, K.
    pub temperature: f64,
    /// Speed of sound, m/s.
    pub sound: f64,
}

/// The geopotential altitude of a geometric altitude `z`, m.
fn geopotential(z: f64) -> f64 {
    R0 * z / (R0 + z)
}

/// The air at geometric altitude `z` (m); below sea level the sea-level air.
pub fn at(z: f64) -> Air {
    let z = z.max(0.0);
    if z >= TOP {
        let top = at_layers(TOP);
        let k = UPPER
            .windows(2)
            .position(|w| z < w[1].0)
            .unwrap_or(UPPER.len() - 2);
        let ((z0, d0), (z1, d1)) = (UPPER[k], UPPER[k + 1]);
        let density = d0 * exp(ln(d1 / d0) * (z - z0) / (z1 - z0));
        return Air {
            density,
            pressure: density * GAS * top.temperature,
            ..top
        };
    }
    at_layers(z)
}

fn at_layers(z: f64) -> Air {
    let h = geopotential(z);
    let &(base, lapse, t0, p0) = LAYERS
        .iter()
        .rev()
        .find(|layer| h >= layer.0)
        .unwrap_or(&LAYERS[0]);
    let temperature = t0 + lapse * (h - base);
    let pressure = if lapse == 0.0 {
        p0 * exp(-GMR * (h - base) / t0)
    } else {
        p0 * powf(t0 / temperature, GMR / lapse)
    };
    Air {
        density: pressure / (GAS * temperature),
        pressure,
        temperature,
        sound: (GAMMA * GAS * temperature).sqrt(),
    }
}

/// The geometric altitude (m) at which the pressure is `pressure` (Pa), below 86 km: the
/// baroswitches' altitude (the landing system's 24,000 and 11,000 ft), by bisection.
pub fn pressure_altitude(pressure: f64) -> f64 {
    let (mut low, mut high) = (0.0, TOP);
    for _ in 0..60 {
        let mid = 0.5 * (low + high);
        if at(mid).pressure > pressure {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (low + high)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, relative: f64) -> bool {
        ((a - b) / b).abs() < relative
    }

    #[test]
    fn the_standard_table_is_matched() {
        // Geometric altitude, density, pressure, temperature [U.S. Standard Atmosphere 1976].
        for (z, density, pressure, temperature) in [
            (0.0, 1.225, 101_325.0, 288.15),
            (11_000.0, 0.364_8, 22_700.0, 216.77),
            (20_000.0, 0.088_91, 5_529.3, 216.65),
            (50_000.0, 1.027e-3, 79.78, 270.65),
            (80_000.0, 1.846e-5, 1.052_4, 198.64),
        ] {
            let air = at(z);
            assert!(close(air.density, density, 0.01), "{z}: {}", air.density);
            assert!(close(air.pressure, pressure, 0.01), "{z}: {}", air.pressure);
            assert!(close(air.temperature, temperature, 0.002), "{z}");
        }
        assert!(close(at(0.0).sound, 340.29, 1e-4));
    }

    #[test]
    fn above_86_km_the_density_falls_exponentially() {
        assert!(close(at(TOP).density, 6.958e-6, 0.02));
        assert!(close(at(120_000.0).density, 2.222e-8, 1e-9));
        // The entry interface, 400,000 ft: about 1.8e-8 kg/m³ in the standard.
        assert!(close(at(121_920.0).density, 1.83e-8, 0.02));
        assert!(at(300_000.0).density < 2.6e-10);
        let mut last = f64::INFINITY;
        for k in 0..500 {
            let d = at(f64::from(k) * 500.0).density;
            assert!(d < last);
            last = d;
        }
        assert_eq!(at(-50.0), at(0.0));
    }

    #[test]
    fn the_pressure_altitude_inverts_the_pressure() {
        let z = 24_000.0 * 0.3048;
        assert!((pressure_altitude(at(z).pressure) - z).abs() < 0.01);
    }
}
