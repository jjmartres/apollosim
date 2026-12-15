//! R10, the landing analog displays: altitude and altitude rate to the ALT and ALT RATE
//! indicators [SRC-01 `LANDING_ANALOG_DISPLAYS.agc`].
//!
//! Every 250 ms (LANDISP, four times a second) the computer sends one value to the altitude meter
//! register, alternately the altitude rate (in bits of 0.5 ft/s, ARCONV) then the altitude (in bits
//! of 2.345 ft), so each indicator is refreshed every half second and holds its value in between.
//! The altitude is extrapolated with the altitude rate from the last navigation update (ARTOA) and
//! never negative (ZERODATA). The displays run from descent ignition (P63IGN sets SWANDISP) to the
//! end of SERVICER, and only while the MODE SEL switch is at PGNCS (DISINDAT, channel 30 bit 6);
//! otherwise DISPRSET resets the interleave so the rate goes first again.
//!
//! Simplifications: the altitude rate is the navigation's, of the last 2 s update (R10 recomputed
//! it from the accelerometers each pass); the first pass's initialisation (DIDFLAG) and the
//! cross-pointer outputs (APS-63) are left out; nothing is output until both values have been sent
//! once.

use std::time::Duration;

use crate::io::{ALTITUDE_COUNT, AltitudeMeter, RATE_COUNT};

/// The time between two passes: four a second [SRC-01 LANDISP; ARTOA "4X/SEC CYCLE"].
pub const PASS: Duration = Duration::from_millis(250);

/// The landing analog displays' state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LandingDisplays {
    /// Whether the displays are running.
    on: bool,
    /// Time accumulated toward the next pass.
    timer: Duration,
    /// Time since the last navigation update.
    since_update: Duration,
    /// IMODES33 bit 7: the next pass sends the altitude (else the rate).
    altitude_next: bool,
    /// The values sent so far.
    meter: AltitudeMeter,
    /// Which of the two values have been sent since the displays came on.
    sent: (bool, bool),
}

impl LandingDisplays {
    /// Advances by `dt`. `source` is the computed altitude and altitude rate (m, m/s) when the
    /// displays are enabled, `None` otherwise; `updated` says the navigation updated them during
    /// this step. Returns what the indicators hold.
    pub fn step(
        &mut self,
        dt: Duration,
        source: Option<(f64, f64)>,
        updated: bool,
    ) -> Option<AltitudeMeter> {
        self.since_update = if updated {
            Duration::ZERO
        } else {
            self.since_update + dt
        };
        let Some((altitude, rate)) = source else {
            *self = Self {
                since_update: self.since_update,
                ..Self::default()
            };
            return None;
        };
        if self.on {
            self.timer += dt;
        } else {
            self.on = true;
            self.timer = PASS;
        }
        while self.timer >= PASS {
            self.timer -= PASS;
            if self.altitude_next {
                let extrapolated = altitude + rate * self.since_update.as_secs_f64();
                self.meter.altitude = altitude_counts(extrapolated);
                self.sent.1 = true;
            } else {
                self.meter.rate = rate_counts(rate);
                self.sent.0 = true;
            }
            self.altitude_next = !self.altitude_next;
        }
        (self.sent.0 && self.sent.1).then_some(self.meter)
    }
}

/// An altitude in metres as meter counts: rounded, zero below zero, saturated.
fn altitude_counts(altitude: f64) -> u16 {
    (altitude / ALTITUDE_COUNT + 0.5)
        .floor()
        .clamp(0.0, f64::from(u16::MAX)) as u16
}

/// An altitude rate in m/s as meter counts: rounded, saturated.
fn rate_counts(rate: f64) -> i16 {
    (rate / RATE_COUNT + 0.5)
        .floor()
        .clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: Duration = Duration::from_millis(50);

    #[test]
    fn the_altitude_meter_is_off_without_a_source() {
        let mut r10 = LandingDisplays::default();
        for _ in 0..20 {
            assert_eq!(r10.step(STEP, None, false), None);
        }
    }

    #[test]
    fn the_altitude_meter_sends_the_rate_then_the_altitude_250_ms_apart() {
        let mut r10 = LandingDisplays::default();
        // 1,000 ft and −20 ft/s, held fixed by a navigation update every step.
        let source = Some((1000.0 * 0.3048, -20.0 * 0.3048));
        // First pass: the rate only, nothing to show yet.
        assert_eq!(r10.step(STEP, source, true), None);
        for _ in 0..4 {
            assert_eq!(r10.step(STEP, source, true), None);
        }
        // 250 ms later the altitude.
        let meter = r10.step(STEP, source, true).unwrap();
        assert_eq!(meter.rate, -40);
        assert_eq!(meter.altitude, 426); // 1,000 / 2.345 = 426.4
    }

    #[test]
    fn the_altitude_meter_extrapolates_the_altitude_with_the_rate() {
        let mut r10 = LandingDisplays::default();
        let source = Some((1000.0 * 0.3048, -20.0 * 0.3048));
        // A navigation update, then 250 ms without one: the altitude is 5 ft lower.
        r10.step(STEP, source, true);
        let mut meter = None;
        for _ in 0..5 {
            meter = r10.step(STEP, source, false);
        }
        let meter = meter.unwrap();
        assert_eq!(meter.altitude, 424); // 995 / 2.345 = 424.3
    }

    #[test]
    fn the_altitude_meter_never_shows_a_negative_altitude_and_saturates() {
        let mut r10 = LandingDisplays::default();
        let mut last = None;
        for _ in 0..6 {
            last = r10.step(STEP, Some((-10.0, -1.0e6)), true);
        }
        let meter = last.unwrap();
        assert_eq!(meter.altitude, 0);
        assert_eq!(meter.rate, i16::MIN);
        let mut r10 = LandingDisplays::default();
        for _ in 0..6 {
            last = r10.step(STEP, Some((1.0e9, 1.0e6)), true);
        }
        let meter = last.unwrap();
        assert_eq!((meter.altitude, meter.rate), (u16::MAX, i16::MAX));
    }

    #[test]
    fn the_altitude_meter_starts_over_with_the_rate_after_being_switched_off() {
        let mut r10 = LandingDisplays::default();
        let source = Some((1000.0, -5.0));
        for _ in 0..12 {
            r10.step(STEP, source, true);
        }
        assert_eq!(r10.step(STEP, None, false), None);
        // On again: rate first, the altitude 250 ms later.
        assert_eq!(r10.step(STEP, source, true), None);
        assert_eq!(r10.sent, (true, false));
    }

    #[test]
    fn each_value_is_refreshed_every_half_second() {
        let mut r10 = LandingDisplays::default();
        let mut rates = Vec::new();
        for k in 0..40 {
            let rate = -(k as f64);
            if let Some(m) = r10.step(STEP, Some((1000.0, rate)), true) {
                rates.push(m.rate);
            }
        }
        // Over 2 s of 50 ms steps, the rate changes only on every tenth step.
        let changes = rates.windows(2).filter(|w| w[0] != w[1]).count();
        assert_eq!(changes, 3);
    }
}
