//! Simulated time: a clock that advances in fixed steps, and the control that turns real elapsed
//! time into a number of steps (pause, time acceleration, bounded catch-up).
//!
//! Nothing here reads the wall clock: the caller says how much real time has passed. All the
//! arithmetic is in whole microseconds, so the number of steps depends only on the real time
//! given, never on how it was split into frames (constitution III).

use std::{fmt, time::Duration};

/// Length of one simulation step: 20 ms, 50 steps per simulated second.
pub const STEP: Duration = Duration::from_millis(20);

/// Most real time a single [`TimeControl::advance`] accounts for. Longer gaps (a stalled
/// terminal, a suspended laptop) are cut to this, so the simulation never tries to replay them.
pub const MAX_CATCH_UP: Duration = Duration::from_millis(250);

const STEP_US: u64 = 20_000;
const MAX_CATCH_UP_US: u64 = 250_000;
const _: () = assert!(STEP.as_micros() == STEP_US as u128);
const _: () = assert!(MAX_CATCH_UP.as_micros() == MAX_CATCH_UP_US as u128);

/// Simulated time since the start of the mission, counted in [`STEP`]s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SimClock {
    steps: u64,
}

impl SimClock {
    /// The clock at `elapsed`, rounded down to a whole [`STEP`]: a mission that starts at a ground
    /// elapsed time (APS-72).
    pub fn at(elapsed: Duration) -> Self {
        SimClock {
            steps: u64::try_from(elapsed.as_micros() / u128::from(STEP_US)).unwrap_or(u64::MAX),
        }
    }

    /// Advances the clock by one [`STEP`].
    pub fn step(&mut self) {
        self.steps += 1;
    }

    /// Steps taken since the start.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Simulated time since the start.
    pub fn elapsed(&self) -> Duration {
        Duration::from_micros(self.steps * STEP_US)
    }
}

/// Shows the clock as `hhh:mm:ss`, like a mission clock.
impl fmt::Display for SimClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.elapsed().as_secs();
        write!(f, "{:03}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }
}

/// Time acceleration factor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Warp {
    /// Real time.
    #[default]
    X1,
    /// Twice real time.
    X2,
    /// Five times real time.
    X5,
    /// Ten times real time.
    X10,
    /// Fifty times real time, for the rendezvous' long coasts (APS-103).
    X50,
    /// A hundred times real time.
    X100,
}

impl Warp {
    /// Simulated seconds per real second.
    pub fn factor(self) -> u32 {
        match self {
            Warp::X1 => 1,
            Warp::X2 => 2,
            Warp::X5 => 5,
            Warp::X10 => 10,
            Warp::X50 => 50,
            Warp::X100 => 100,
        }
    }

    /// The next faster rate, staying at ×100.
    pub fn faster(self) -> Warp {
        match self {
            Warp::X1 => Warp::X2,
            Warp::X2 => Warp::X5,
            Warp::X5 => Warp::X10,
            Warp::X10 => Warp::X50,
            Warp::X50 | Warp::X100 => Warp::X100,
        }
    }

    /// The next slower rate, staying at ×1.
    pub fn slower(self) -> Warp {
        match self {
            Warp::X1 | Warp::X2 => Warp::X1,
            Warp::X5 => Warp::X2,
            Warp::X10 => Warp::X5,
            Warp::X50 => Warp::X10,
            Warp::X100 => Warp::X50,
        }
    }
}

/// Shows the factor as `×1` … `×100`.
impl fmt::Display for Warp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "×{}", self.factor())
    }
}

/// Run state and rate of simulated time; turns real elapsed time into steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimeControl {
    paused: bool,
    warp: Warp,
    backlog_us: u64,
}

impl TimeControl {
    /// Number of steps to take for `real` time elapsed since the previous call.
    ///
    /// Real time beyond [`MAX_CATCH_UP`] is dropped; while paused no step is taken. Simulated time
    /// that does not fill a whole step is carried over to the next call.
    pub fn advance(&mut self, real: Duration) -> u64 {
        if self.paused {
            return 0;
        }
        let real_us = u64::try_from(real.as_micros())
            .unwrap_or(u64::MAX)
            .min(MAX_CATCH_UP_US);
        self.backlog_us += real_us * u64::from(self.warp.factor());
        let steps = self.backlog_us / STEP_US;
        self.backlog_us %= STEP_US;
        steps
    }

    /// Pauses a running simulation or resumes a paused one.
    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    /// Whether simulated time is frozen.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Current time acceleration.
    pub fn warp(&self) -> Warp {
        self.warp
    }

    /// Real time, running: what a fast-forward leaves behind (APS-125).
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Steps the acceleration up (see [`Warp::faster`]).
    pub fn faster(&mut self) {
        self.warp = self.warp.faster();
    }

    /// Steps the acceleration down (see [`Warp::slower`]).
    pub fn slower(&mut self) {
        self.warp = self.warp.slower();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_can_start_at_a_ground_elapsed_time() {
        let get = Duration::from_secs(102 * 3600 + 23 * 60 + 5);
        let mut clock = SimClock::at(get);
        assert_eq!(clock.elapsed(), get);
        assert_eq!(clock.to_string(), "102:23:05");
        clock.step();
        assert_eq!(clock.elapsed(), get + STEP);
        assert_eq!(SimClock::at(Duration::from_millis(59)).steps(), 2);
    }

    const MS: Duration = Duration::from_millis(1);

    fn steps_for(control: &mut TimeControl, frames: &[Duration]) -> u64 {
        frames.iter().map(|d| control.advance(*d)).sum()
    }

    #[test]
    fn clock_counts_steps_and_time() {
        let mut clock = SimClock::default();
        assert_eq!((clock.steps(), clock.elapsed()), (0, Duration::ZERO));
        for _ in 0..50 {
            clock.step();
        }
        assert_eq!(
            (clock.steps(), clock.elapsed()),
            (50, Duration::from_secs(1))
        );
    }

    #[test]
    fn clock_displays_hours_minutes_seconds() {
        let mut clock = SimClock::default();
        assert_eq!(clock.to_string(), "000:00:00");
        // 1 h 2 min 5 s and 980 ms: seconds are truncated, not rounded.
        for _ in 0..(3725 * 50 + 49) {
            clock.step();
        }
        assert_eq!(clock.to_string(), "001:02:05");
    }

    #[test]
    fn warp_factors_and_display() {
        let all = [
            Warp::X1,
            Warp::X2,
            Warp::X5,
            Warp::X10,
            Warp::X50,
            Warp::X100,
        ];
        let factors: Vec<u32> = all.iter().map(|w| w.factor()).collect();
        assert_eq!(factors, [1, 2, 5, 10, 50, 100]);
        let shown: Vec<String> = all.iter().map(Warp::to_string).collect();
        assert_eq!(shown, ["×1", "×2", "×5", "×10", "×50", "×100"]);
        assert_eq!(Warp::default(), Warp::X1);
    }

    #[test]
    fn warp_steps_and_saturates() {
        assert_eq!(Warp::X1.faster(), Warp::X2);
        assert_eq!(Warp::X2.faster(), Warp::X5);
        assert_eq!(Warp::X5.faster(), Warp::X10);
        assert_eq!(Warp::X10.faster(), Warp::X50);
        assert_eq!(Warp::X50.faster(), Warp::X100);
        assert_eq!(Warp::X100.faster(), Warp::X100);
        assert_eq!(Warp::X100.slower(), Warp::X50);
        assert_eq!(Warp::X50.slower(), Warp::X10);
        assert_eq!(Warp::X10.slower(), Warp::X5);
        assert_eq!(Warp::X5.slower(), Warp::X2);
        assert_eq!(Warp::X2.slower(), Warp::X1);
        assert_eq!(Warp::X1.slower(), Warp::X1);
    }

    #[test]
    fn real_time_becomes_whole_steps_with_a_carried_remainder() {
        let mut control = TimeControl::default();
        assert_eq!(control.advance(15 * MS), 0);
        assert_eq!(control.advance(15 * MS), 1); // 30 ms: one step, 10 ms carried
        assert_eq!(control.advance(10 * MS), 1);
        assert_eq!(control.advance(Duration::ZERO), 0);
    }

    #[test]
    fn step_count_does_not_depend_on_the_frame_split() {
        // G1: the same 10 s of real time, cut into different frames.
        let splits: [Vec<Duration>; 3] = [
            vec![Duration::from_micros(16_667); 600],
            [Duration::from_micros(33_333), Duration::from_micros(1)].repeat(300),
            (0..1000)
                .map(|i| Duration::from_micros(if i % 2 == 0 { 7_000 } else { 13_000 }))
                .collect(),
        ];
        let counts: Vec<u64> = splits
            .iter()
            .map(|frames| {
                let total: Duration = frames.iter().sum();
                let mut control = TimeControl::default();
                let n = steps_for(&mut control, frames);
                assert_eq!(n, (total.as_micros() / STEP.as_micros()) as u64);
                n
            })
            .collect();
        assert!(counts.iter().all(|n| (499..=500).contains(n)), "{counts:?}");
    }

    #[test]
    fn pause_freezes_time_and_resumes_without_a_jump() {
        // G2
        let mut control = TimeControl::default();
        assert!(!control.is_paused());
        assert_eq!(control.advance(30 * MS), 1); // 10 ms carried
        control.toggle_pause();
        assert!(control.is_paused());
        assert_eq!(steps_for(&mut control, &[100 * MS; 50]), 0);
        control.toggle_pause();
        assert!(!control.is_paused());
        assert_eq!(control.advance(10 * MS), 1); // the carried 10 ms still count
    }

    #[test]
    fn warp_multiplies_the_steps() {
        // G3: 1 s of real time at each rate, in 60 frames.
        for (warp_ups, expected) in [(0, 50), (1, 100), (2, 250), (3, 500)] {
            let mut control = TimeControl::default();
            for _ in 0..warp_ups {
                control.faster();
            }
            let frames = [
                Duration::from_micros(16_666),
                Duration::from_micros(16_667),
                Duration::from_micros(16_667),
            ]
            .repeat(20);
            assert_eq!(
                steps_for(&mut control, &frames),
                expected,
                "{}",
                control.warp()
            );
        }
        let mut control = TimeControl::default();
        control.faster();
        control.slower();
        control.slower();
        assert_eq!(control.warp(), Warp::X1);
    }

    #[test]
    fn a_long_frame_catches_up_a_bounded_amount() {
        // G4: a 10 s stall counts as MAX_CATCH_UP only.
        let mut control = TimeControl::default();
        assert_eq!(control.advance(Duration::from_secs(10)), 12); // 250 ms → 12 steps, 10 ms carried
        for _ in 0..3 {
            control.faster();
        }
        assert_eq!(control.advance(Duration::from_secs(3600)), 125); // 2.5 s + 10 ms → 125 steps
    }
}
