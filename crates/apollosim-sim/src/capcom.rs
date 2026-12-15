//! CAPCOM call-outs: what Mission Control says during the descent, triggered by the vehicle's
//! state, with the words and the delays of the Apollo 11 air-to-ground transcript [SRC-06].
//!
//! [`Capcom::step`] reads one [`Situation`] per step, detects the triggers and schedules each
//! call-out after its delay; it returns the call-outs due. Triggers and delays (transcript times
//! in brackets):
//!
//! - a 1201 or 1202 program alarm (executive overflow): the first is answered 27 s later, "We're
//!   Go on that alarm." [1202 at 102:38:26, answered 102:38:53]; later ones 6 s later, "Roger.
//!   1201 alarm. We're Go. Same type. We're Go." [1201 at 102:42:19, answered 102:42:25]. Other
//!   alarms get no Go;
//! - the throttle down from the fixed throttle point: "Roger. We copy throttle down." 5 s later
//!   [predicted for 6 min 25 s of burn, acknowledged 102:39:36];
//! - burn time, engine on in P63 or P64: 7 min, 8 min and 8 min 45 s [102:40:08, 102:41:05,
//!   102:41:51, ignition 102:33:05];
//! - P64 selected: "Eagle, Houston. You're Go for landing. Over." 26 s later [P64 about
//!   102:41:42, Go 102:42:08];
//! - the DES QTY light: a 94 s countdown to Bingo (land within 20 s or abort) starts; "60 seconds."
//!   and "30 seconds." when that much is left [light 102:44:31, calls 102:45:02 and 102:45:31];
//!   contact cancels the calls not yet made;
//! - engine shutdown after contact: "We copy you down, Eagle." 12 s later and the "Tranquility"
//!   reply 21 s later [shutdown about 102:45:45, calls 102:45:57 and 102:46:06].
//!
//! Simplifications: the flight controllers' judgment is a fixed delay; the crew's transmissions
//! are not simulated (the "Tranquility" reply follows the shutdown call-out); Bingo is 94 s after
//! the light, as the ALSJ commentary gives it, not recomputed from the propellant flow.

use std::time::Duration;

use apollosim_agc::dsky::Light;

use crate::{events::Observation, time::SimClock};

/// What CAPCOM watches, at one instant.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Situation {
    /// What the crew sees: program, DSKY lights, engine, DES QTY, contact.
    pub observation: Observation,
    /// The latest program alarm code, octal (see [`latest_alarm`]); Houston read it on the
    /// downlink.
    pub alarm: Option<u16>,
    /// The commanded thrust, fraction of rated thrust.
    pub thrust: f64,
}

/// What CAPCOM says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callout {
    /// The answer to the first executive overflow alarm.
    GoOnThatAlarm,
    /// The answer to a later executive overflow alarm, with its code.
    SameType(u16),
    /// The throttle down acknowledged.
    ThrottleDown,
    /// The burn going well, at 7, 8 or "coming up 9" minutes.
    LookingGreat(u8),
    /// Go for landing, after P64 is selected.
    GoForLanding,
    /// Seconds left before the Bingo call: 60 or 30.
    Fuel(u8),
    /// The engine shutdown seen on the ground.
    CopyYouDown,
    /// The reply to "Tranquility Base here".
    Tranquility,
}

impl Callout {
    /// The words.
    pub fn text(&self) -> String {
        match self {
            Self::GoOnThatAlarm => "We're Go on that alarm.".to_owned(),
            Self::SameType(code) => {
                format!("Roger. {code:o} alarm. We're Go. Same type. We're Go.")
            }
            Self::ThrottleDown => "Roger. We copy throttle down.".to_owned(),
            Self::LookingGreat(7) => "At 7 minutes, you're looking great to us, Eagle.".to_owned(),
            Self::LookingGreat(9) => "Eagle, you're looking great. Coming up 9 minutes.".to_owned(),
            Self::LookingGreat(n) => format!("You're looking great at {n} minutes."),
            Self::GoForLanding => "Eagle, Houston. You're Go for landing. Over.".to_owned(),
            Self::Fuel(n) => format!("{n} seconds."),
            Self::CopyYouDown => "We copy you down, Eagle.".to_owned(),
            Self::Tranquility => "Roger, Tranquility. We copy you on the ground. You got a bunch \
                                  of guys about to turn blue. We're breathing again. Thanks a lot."
                .to_owned(),
        }
    }
}

/// The latest alarm code in FAILREG (first, second, latest), without the bit marking a repeat;
/// `None` if no alarm is recorded.
pub fn latest_alarm(failreg: [u16; 3]) -> Option<u16> {
    failreg
        .into_iter()
        .rev()
        .find(|&code| code != 0)
        .map(|code| code & 0o37777)
}

/// The executive overflow alarms, which Houston judged safe as long as they did not persist.
const OVERFLOW: [u16; 2] = [0o1201, 0o1202];
/// Delay of the answer to the first overflow alarm.
const FIRST_ALARM: Duration = Duration::from_secs(27);
/// Delay of the answer to a later overflow alarm.
const LATER_ALARM: Duration = Duration::from_secs(6);
/// Delay of the throttle-down acknowledgement.
const THROTTLE_DOWN: Duration = Duration::from_secs(5);
/// Below this commanded thrust the engine has left the fixed throttle point (92.5%).
const THROTTLED: f64 = 0.9;
/// Burn times of the "looking great" calls, seconds, with the minute each one names.
const BURN_CALLS: [(u64, u8); 3] = [(420, 7), (480, 8), (525, 9)];
/// Delay of the Go for landing after P64 is selected.
const GO_FOR_LANDING: Duration = Duration::from_secs(26);
/// From the DES QTY light to the Bingo call.
const BINGO: Duration = Duration::from_secs(94);
/// Delays of the shutdown call-out and of the "Tranquility" reply.
const DOWN: [Duration; 2] = [Duration::from_secs(12), Duration::from_secs(21)];

/// Mission Control's voice loop.
#[derive(Clone, Debug, Default)]
pub struct Capcom {
    last: Situation,
    ignition: Option<Duration>,
    alarm_answered: bool,
    scheduled: Vec<Callout>,
    pending: Vec<(Duration, Callout)>,
}

impl Capcom {
    /// Nothing said yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads `now` at `met` and returns the call-outs due, in order.
    pub fn step(&mut self, met: SimClock, now: &Situation) -> Vec<Callout> {
        let t = met.elapsed();
        let (o, last) = (now.observation, self.last.observation);
        let prog = Light::ALL
            .iter()
            .position(|&l| l == Light::Prog)
            .unwrap_or(0);
        if o.lights[prog]
            && !last.lights[prog]
            && let Some(code) = now.alarm.filter(|c| OVERFLOW.contains(c))
        {
            if self.alarm_answered {
                self.pending
                    .push((t + LATER_ALARM, Callout::SameType(code)));
            } else {
                self.alarm_answered = true;
                self.once(t + FIRST_ALARM, Callout::GoOnThatAlarm);
            }
        }
        if o.engine_on && !last.engine_on && self.ignition.is_none() {
            self.ignition = Some(t);
        }
        if o.engine_on && self.last.thrust >= THROTTLED && now.thrust < THROTTLED {
            self.once(t + THROTTLE_DOWN, Callout::ThrottleDown);
        }
        if let Some(t0) = self.ignition
            && o.engine_on
            && matches!(o.program, Some(63 | 64))
        {
            for (burn, minute) in BURN_CALLS {
                if t >= t0 + Duration::from_secs(burn) {
                    self.once(t, Callout::LookingGreat(minute));
                }
            }
        }
        if o.program == Some(64) && last.program != Some(64) && o.engine_on {
            self.once(t + GO_FOR_LANDING, Callout::GoForLanding);
        }
        if o.des_qty && !last.des_qty {
            for left in [60, 30] {
                let due = t + BINGO - Duration::from_secs(u64::from(left));
                self.once(due, Callout::Fuel(left));
            }
        }
        if o.contact && !last.contact {
            self.pending.retain(|(_, c)| !matches!(c, Callout::Fuel(_)));
        }
        if o.contact && !o.engine_on && last.engine_on {
            self.once(t + DOWN[0], Callout::CopyYouDown);
            self.once(t + DOWN[1], Callout::Tranquility);
        }
        self.last = *now;
        self.pending.sort_by_key(|&(due, _)| due);
        let due = self.pending.partition_point(|&(d, _)| d <= t);
        self.pending.drain(..due).map(|(_, c)| c).collect()
    }

    /// Schedules `callout` at `due` unless it was scheduled before.
    fn once(&mut self, due: Duration, callout: Callout) {
        if !self.scheduled.contains(&callout) {
            self.scheduled.push(callout);
            self.pending.push((due, callout));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROG: usize = 9;

    /// Runs `situation(t)` (t in seconds) for `seconds`, returning each call-out with its time,
    /// whole seconds.
    fn run(seconds: u64, situation: impl Fn(f64) -> Situation) -> Vec<(u64, Callout)> {
        let mut capcom = Capcom::new();
        let mut clock = SimClock::default();
        let mut said = Vec::new();
        while clock.elapsed().as_secs() < seconds {
            clock.step();
            let t = clock.elapsed().as_secs_f64();
            for c in capcom.step(clock, &situation(t)) {
                said.push((clock.elapsed().as_secs(), c));
            }
        }
        said
    }

    /// The call-outs other than the Go for landing that starting in P64 brings.
    fn but_go(said: Vec<(u64, Callout)>) -> Vec<(u64, Callout)> {
        said.into_iter()
            .filter(|&(_, c)| c != Callout::GoForLanding)
            .collect()
    }

    fn burning(program: u8) -> Situation {
        Situation {
            observation: Observation {
                program: Some(program),
                engine_on: true,
                ..Observation::default()
            },
            alarm: None,
            thrust: 0.925,
        }
    }

    fn alarm_at(at: f64, code: u16) -> impl Fn(f64) -> Situation {
        move |t| {
            let mut s = burning(63);
            if t >= at {
                s.alarm = Some(code);
                s.observation.lights[PROG] = t < at + 3.0;
            }
            s
        }
    }

    #[test]
    fn the_first_overflow_alarm_is_go_after_27_seconds() {
        let said = run(60, alarm_at(10.0, 0o1202));
        assert_eq!(said, [(37, Callout::GoOnThatAlarm)]);
        assert_eq!(said[0].1.text(), "We're Go on that alarm.");
    }

    #[test]
    fn later_overflow_alarms_are_same_type_after_6_seconds() {
        let said = run(60, |t| {
            let mut s = burning(63);
            for (at, code) in [(5.0, 0o1202), (40.0, 0o1201)] {
                if t >= at {
                    s.alarm = Some(code);
                    s.observation.lights[PROG] = t < at + 3.0;
                }
            }
            s
        });
        assert_eq!(
            said,
            [
                (32, Callout::GoOnThatAlarm),
                (46, Callout::SameType(0o1201))
            ]
        );
        assert_eq!(
            said[1].1.text(),
            "Roger. 1201 alarm. We're Go. Same type. We're Go."
        );
    }

    #[test]
    fn other_alarms_get_no_go() {
        assert!(run(60, alarm_at(5.0, 0o1210)).is_empty());
        assert!(
            run(60, |t| {
                let mut s = burning(63);
                s.observation.lights[PROG] = t > 5.0;
                s
            })
            .is_empty()
        );
    }

    #[test]
    fn the_latest_alarm_is_the_last_recorded() {
        assert_eq!(latest_alarm([0, 0, 0]), None);
        assert_eq!(latest_alarm([0o1202, 0, 0]), Some(0o1202));
        assert_eq!(latest_alarm([0o1202, 0o1201, 0o41202]), Some(0o1202));
        assert_eq!(latest_alarm([0o1202, 0o1201, 0]), Some(0o1201));
    }

    #[test]
    fn the_throttle_down_is_acknowledged_once() {
        let said = run(40, |t| Situation {
            thrust: if (10.0..20.0).contains(&t) || t >= 30.0 {
                0.6
            } else {
                0.925
            },
            ..burning(63)
        });
        assert_eq!(said, [(15, Callout::ThrottleDown)]);
    }

    #[test]
    fn the_burn_calls_follow_the_burn_time() {
        let said = run(700, |t| {
            let mut s = burning(63);
            s.observation.engine_on = t >= 100.0;
            s
        });
        let calls: Vec<_> = said.iter().map(|&(t, c)| (t, c)).collect();
        assert_eq!(
            calls,
            [
                (520, Callout::LookingGreat(7)),
                (580, Callout::LookingGreat(8)),
                (625, Callout::LookingGreat(9)),
            ]
        );
        assert_eq!(
            Callout::LookingGreat(8).text(),
            "You're looking great at 8 minutes."
        );
        // Never without an ignition.
        assert!(run(600, |_| Situation::default()).is_empty());
    }

    #[test]
    fn p64_brings_the_go_for_landing() {
        let said = run(60, |t| burning(if t >= 10.0 { 64 } else { 63 }));
        assert_eq!(said, [(36, Callout::GoForLanding)]);
    }

    #[test]
    fn the_fuel_calls_count_down_to_bingo_until_contact() {
        let fuel = |contact_at: f64| {
            move |t: f64| {
                let mut s = burning(64);
                s.observation.des_qty = t >= 10.0;
                s.observation.contact = t >= contact_at;
                s
            }
        };
        assert_eq!(
            but_go(run(120, fuel(1000.0))),
            [(44, Callout::Fuel(60)), (74, Callout::Fuel(30))]
        );
        assert_eq!(but_go(run(120, fuel(60.0))), [(44, Callout::Fuel(60))]);
        assert_eq!(Callout::Fuel(30).text(), "30 seconds.");
    }

    #[test]
    fn the_shutdown_after_contact_is_copied() {
        let said = but_go(run(60, |t| {
            let mut s = burning(64);
            s.observation.contact = t >= 10.0;
            s.observation.engine_on = t < 12.0;
            s
        }));
        assert_eq!(
            said,
            [(24, Callout::CopyYouDown), (33, Callout::Tranquility)]
        );
        assert!(
            Callout::Tranquility
                .text()
                .contains("We're breathing again.")
        );
    }

    /// The Apollo 11 descent replayed from ignition (102:33:05): each call-out within 5 s of the
    /// transcript [SRC-06].
    #[test]
    fn the_apollo_11_replay_matches_the_transcript() {
        let said = run(800, |t| {
            let mut s = burning(if t >= 517.0 { 64 } else { 63 });
            s.thrust = if t >= 386.0 { 0.6 } else { 0.925 };
            for (at, code) in [(321.0, 0o1202), (554.0, 0o1201)] {
                if t >= at {
                    s.alarm = Some(code);
                    s.observation.lights[PROG] = t < at + 10.0;
                }
            }
            s.observation.des_qty = t >= 686.0;
            s.observation.contact = t >= 755.0;
            s.observation.engine_on = t < 758.0;
            s
        });
        // Transcript times, seconds after ignition.
        let transcript = [
            (348, Callout::GoOnThatAlarm),
            (391, Callout::ThrottleDown),
            (423, Callout::LookingGreat(7)),
            (480, Callout::LookingGreat(8)),
            (526, Callout::LookingGreat(9)),
            (543, Callout::GoForLanding),
            (560, Callout::SameType(0o1201)),
            (717, Callout::Fuel(60)),
            (746, Callout::Fuel(30)),
            (772, Callout::CopyYouDown),
            (781, Callout::Tranquility),
        ];
        assert_eq!(said.len(), transcript.len(), "{said:?}");
        for ((t, c), (expected, call)) in said.into_iter().zip(transcript) {
            assert_eq!(c, call);
            assert!(
                t.abs_diff(expected) <= 5,
                "{c:?} at {t} s, transcript {expected} s"
            );
        }
    }
}
