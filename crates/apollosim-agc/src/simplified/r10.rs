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
//! Every pass also drives the X-pointer (LATFWDV, VMONITOR): the velocity on the cross-range half
//! unit vector UHYP and the downrange one UHZP (VHY, VHZ), turned by the outer gimbal angle OG
//! (GPMATRIX: M22 = sin OG, M32 = cos OG) into lateral = VHY cos OG + VHZ sin OG and forward =
//! VHZ cos OG − VHY sin OG, in counts of 0.5571 ft/s limited to 359 (MAXVBITS). SERVICER sets UHYP
//! from the orbit, UNIT(V × R), and UHZP = UNIT/R/ × UHYP each cycle.
//!
//! Simplifications: the altitude rate is the navigation's, of the last 2 s update (R10 recomputed
//! it from the accelerometers each pass); the first pass's initialisation (DIDFLAG) is left out;
//! the altitude meter outputs nothing until both values have been sent once. UHYP comes from the
//! LM's own orbit when the displays come on (the software used the command module's); the X-pointer
//! counters are output directly (the software drove them by increments).

use std::time::Duration;

use crate::io::{
    ALTITUDE_COUNT, AltitudeMeter, CrossPointerDrive, RATE_COUNT, VELOCITY_COUNT, VELOCITY_LIMIT,
};
use crate::trig::{cos, sin};

type Vector = [f64; 3];

/// What the displays are computed from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Source {
    /// The computed altitude, m (HCALC).
    pub altitude: f64,
    /// The computed altitude rate, m/s.
    pub rate: f64,
    /// The position of the last navigation update, stable-member axes, m.
    pub position: Vector,
    /// The velocity now, stable-member axes, m/s (VVECT).
    pub velocity: Vector,
    /// The outer gimbal angle, rad (CDUX).
    pub outer: f64,
}

/// What the indicators hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outputs {
    /// The ALT and ALT RATE indicators.
    pub altitude_meter: Option<AltitudeMeter>,
    /// The X-pointer indicators.
    pub cross_pointer: Option<CrossPointerDrive>,
}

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
    /// UHYP, latched when the displays come on; `None` when the orbit gives no plane.
    uhyp: Option<Vector>,
    /// The X-pointer counters.
    pointer: CrossPointerDrive,
}

impl LandingDisplays {
    /// Advances by `dt`. `source` is what the displays are computed from when they are enabled,
    /// `None` otherwise; `updated` says the navigation updated it during this step. Returns what
    /// the indicators hold.
    pub fn step(&mut self, dt: Duration, source: Option<Source>, updated: bool) -> Outputs {
        self.since_update = if updated {
            Duration::ZERO
        } else {
            self.since_update + dt
        };
        let Some(source) = source else {
            *self = Self {
                since_update: self.since_update,
                ..Self::default()
            };
            return Outputs::default();
        };
        let (altitude, rate) = (source.altitude, source.rate);
        if self.on {
            self.timer += dt;
        } else {
            self.on = true;
            self.timer = PASS;
            self.uhyp = unit(cross(source.velocity, source.position));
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
            self.pointer = self.velocities(&source);
        }
        Outputs {
            altitude_meter: (self.sent.0 && self.sent.1).then_some(self.meter),
            cross_pointer: Some(self.pointer),
        }
    }

    /// LATFWDV: forward and lateral velocity counts.
    fn velocities(&self, s: &Source) -> CrossPointerDrive {
        let (Some(uhyp), Some(up)) = (self.uhyp, unit(s.position)) else {
            return CrossPointerDrive::default();
        };
        let uhzp = cross(up, uhyp);
        let (vhy, vhz) = (dot(s.velocity, uhyp), dot(s.velocity, uhzp));
        let (sin_og, cos_og) = (sin(s.outer), cos(s.outer));
        CrossPointerDrive {
            forward: velocity_counts(vhz * cos_og - vhy * sin_og),
            lateral: velocity_counts(vhy * cos_og + vhz * sin_og),
        }
    }
}

/// A velocity in m/s as X-pointer counts: rounded, limited to MAXVBITS.
fn velocity_counts(v: f64) -> i16 {
    let limit = f64::from(VELOCITY_LIMIT);
    (v / VELOCITY_COUNT + 0.5).floor().clamp(-limit, limit) as i16
}

fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: Vector) -> Option<Vector> {
    let n = dot(a, a).sqrt();
    (n > 0.0).then(|| [a[0] / n, a[1] / n, a[2] / n])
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
    use std::f64::consts::FRAC_PI_2;

    use super::*;

    const STEP: Duration = Duration::from_millis(50);

    /// A source at `altitude` and `rate`, 1,738 km from the centre, moving downrange.
    fn src(altitude: f64, rate: f64) -> Option<Source> {
        Some(Source {
            altitude,
            rate,
            position: [1_738_000.0, 0.0, 0.0],
            velocity: [rate, 0.0, 1.0],
            outer: 0.0,
        })
    }

    fn alt_meter(
        r10: &mut LandingDisplays,
        source: Option<Source>,
        updated: bool,
    ) -> Option<AltitudeMeter> {
        r10.step(STEP, source, updated).altitude_meter
    }

    #[test]
    fn the_altitude_meter_is_off_without_a_source() {
        let mut r10 = LandingDisplays::default();
        for _ in 0..20 {
            assert_eq!(alt_meter(&mut r10, None, false), None);
        }
    }

    #[test]
    fn the_altitude_meter_sends_the_rate_then_the_altitude_250_ms_apart() {
        let mut r10 = LandingDisplays::default();
        // 1,000 ft and −20 ft/s, held fixed by a navigation update every step.
        let source = src(1000.0 * 0.3048, -20.0 * 0.3048);
        // First pass: the rate only, nothing to show yet.
        assert_eq!(alt_meter(&mut r10, source, true), None);
        for _ in 0..4 {
            assert_eq!(alt_meter(&mut r10, source, true), None);
        }
        // 250 ms later the altitude.
        let meter = alt_meter(&mut r10, source, true).unwrap();
        assert_eq!(meter.rate, -40);
        assert_eq!(meter.altitude, 426); // 1,000 / 2.345 = 426.4
    }

    #[test]
    fn the_altitude_meter_extrapolates_the_altitude_with_the_rate() {
        let mut r10 = LandingDisplays::default();
        let source = src(1000.0 * 0.3048, -20.0 * 0.3048);
        // A navigation update, then 250 ms without one: the altitude is 5 ft lower.
        alt_meter(&mut r10, source, true);
        let mut meter = None;
        for _ in 0..5 {
            meter = alt_meter(&mut r10, source, false);
        }
        let meter = meter.unwrap();
        assert_eq!(meter.altitude, 424); // 995 / 2.345 = 424.3
    }

    #[test]
    fn the_altitude_meter_never_shows_a_negative_altitude_and_saturates() {
        let mut r10 = LandingDisplays::default();
        let mut last = None;
        for _ in 0..6 {
            last = alt_meter(&mut r10, src(-10.0, -1.0e6), true);
        }
        let meter = last.unwrap();
        assert_eq!(meter.altitude, 0);
        assert_eq!(meter.rate, i16::MIN);
        let mut r10 = LandingDisplays::default();
        for _ in 0..6 {
            last = alt_meter(&mut r10, src(1.0e9, 1.0e6), true);
        }
        let meter = last.unwrap();
        assert_eq!((meter.altitude, meter.rate), (u16::MAX, i16::MAX));
    }

    #[test]
    fn the_altitude_meter_starts_over_with_the_rate_after_being_switched_off() {
        let mut r10 = LandingDisplays::default();
        let source = src(1000.0, -5.0);
        for _ in 0..12 {
            alt_meter(&mut r10, source, true);
        }
        assert_eq!(alt_meter(&mut r10, None, false), None);
        // On again: rate first, the altitude 250 ms later.
        assert_eq!(alt_meter(&mut r10, source, true), None);
        assert_eq!(r10.sent, (true, false));
    }

    #[test]
    fn each_value_is_refreshed_every_half_second() {
        let mut r10 = LandingDisplays::default();
        let mut rates = Vec::new();
        for k in 0..40 {
            let rate = -(k as f64);
            if let Some(m) = alt_meter(&mut r10, src(1000.0, rate), true) {
                rates.push(m.rate);
            }
        }
        // Over 2 s of 50 ms steps, the rate changes only on every tenth step.
        let changes = rates.windows(2).filter(|w| w[0] != w[1]).count();
        assert_eq!(changes, 3);
    }

    /// The X-pointer after two passes from a source moving `velocity` (stable axes, m/s) at outer
    /// gimbal angle `outer`, the orbit plane latched from `orbit` (velocity at enabling).
    fn pointer(orbit: Vector, velocity: Vector, outer: f64) -> CrossPointerDrive {
        let mut r10 = LandingDisplays::default();
        let position = [1_738_000.0, 0.0, 0.0];
        let at = |velocity| Source {
            altitude: 1000.0,
            rate: 0.0,
            position,
            velocity,
            outer,
        };
        r10.step(STEP, Some(at(orbit)), true);
        let mut out = Outputs::default();
        for _ in 0..5 {
            out = r10.step(STEP, Some(at(velocity)), true);
        }
        out.cross_pointer.unwrap()
    }

    const FPS: f64 = 0.3048;

    #[test]
    fn the_cross_pointer_shows_downrange_motion_as_forward() {
        // The orbit downrange (+Z) over +X: UHYP = +Y, UHZP = +Z.
        let p = pointer([0.0, 0.0, 1600.0], [0.0, 0.0, 30.0 * FPS], 0.0);
        assert_eq!((p.forward, p.lateral), (54, 0)); // 30 / 0.5571 = 53.85
        let p = pointer([0.0, 0.0, 1600.0], [0.0, -10.0 * FPS, 0.0], 0.0);
        assert_eq!((p.forward, p.lateral), (0, -18)); // 10 / 0.5571 = 17.95
    }

    #[test]
    fn the_cross_pointer_turns_with_the_outer_gimbal() {
        let p = pointer([0.0, 0.0, 1600.0], [0.0, 0.0, 30.0 * FPS], FRAC_PI_2);
        assert_eq!((p.forward, p.lateral), (0, 54));
        let p = pointer([0.0, 0.0, 1600.0], [0.0, 0.0, 30.0 * FPS], -FRAC_PI_2);
        assert_eq!((p.forward, p.lateral), (0, -54));
    }

    #[test]
    fn the_cross_pointer_is_limited_to_200_ft_per_second() {
        let p = pointer([0.0, 0.0, 1600.0], [0.0, 250.0 * FPS, -250.0 * FPS], 0.0);
        assert_eq!((p.forward, p.lateral), (-VELOCITY_LIMIT, VELOCITY_LIMIT));
    }

    #[test]
    fn the_cross_pointer_keeps_the_plane_latched_when_the_displays_came_on() {
        // Latched from a downrange orbit; a later velocity across does not move the axes.
        let p = pointer([0.0, 0.0, 1600.0], [0.0, 10.0 * FPS, 0.0], 0.0);
        assert_eq!(p.lateral, 18);
        // No orbit plane (vertical motion at enabling): zero.
        let p = pointer([5.0, 0.0, 0.0], [0.0, 10.0 * FPS, 0.0], 0.0);
        assert_eq!(p, CrossPointerDrive::default());
    }

    #[test]
    fn the_cross_pointer_is_off_without_a_source() {
        let mut r10 = LandingDisplays::default();
        r10.step(STEP, src(1000.0, -5.0), true);
        assert_eq!(r10.step(STEP, None, false), Outputs::default());
    }
}
