//! The event log: every significant change of the vehicle's state, with its mission elapsed time.
//!
//! One [`Observation`] per step tells what the crew can see: the program on the DSKY's PROG
//! display, the DSKY's lights (PROG is a program alarm), whether the descent engine burns, the DES
//! QTY warning light [SRC-10 §2.3.3.2.1] and lunar contact. [`EventLog::observe`] compares it with
//! the previous one and logs each change once. The log keeps the last [`CAPACITY`] events.

use std::collections::VecDeque;

use apollosim_agc::dsky::{Display, Light};

use crate::{capcom::Callout, time::SimClock};

/// How many events the log keeps; older ones are dropped.
pub const CAPACITY: usize = 256;

/// What the log watches, at one instant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Observation {
    /// The program on the PROG display; `None` when blank.
    pub program: Option<u8>,
    /// The DSKY lights, in [`Light::ALL`] order.
    pub lights: [bool; 14],
    /// Whether the descent engine burns.
    pub engine_on: bool,
    /// The DES QTY warning light.
    pub des_qty: bool,
    /// Lunar contact.
    pub contact: bool,
}

impl Observation {
    /// What `display` shows, with the engine, DES QTY and contact states.
    pub fn new(display: &Display, engine_on: bool, des_qty: bool, contact: bool) -> Self {
        Self {
            program: display.prog.text().trim().parse().ok(),
            lights: Light::ALL.map(|l| display.light(l)),
            engine_on,
            des_qty,
            contact,
        }
    }
}

/// What changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    /// A new program on the PROG display.
    Program(u8),
    /// A DSKY light came on or went off.
    Light {
        /// Which light.
        light: Light,
        /// Whether it came on.
        on: bool,
    },
    /// The descent engine started (`true`) or stopped.
    Engine(bool),
    /// The DES QTY warning light came on.
    DescentQuantity,
    /// Lunar contact.
    Contact,
    /// A CAPCOM call-out (see [`crate::capcom`]).
    Capcom(Callout),
    /// Houston's radio: acquisition (`true`) or loss of signal behind the Moon (APS-122).
    Signal(bool),
}

/// A logged change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// When it was observed.
    pub met: SimClock,
    /// What changed.
    pub kind: EventKind,
}

/// The last [`CAPACITY`] events, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventLog {
    last: Observation,
    events: VecDeque<Event>,
}

impl EventLog {
    /// An empty log; the first observation is compared with nothing on (no program, every light
    /// off, the engine off).
    pub fn new() -> Self {
        Self::default()
    }

    /// Logs every change from the previous observation to `now`, at `met`.
    pub fn observe(&mut self, met: SimClock, now: &Observation) {
        let last = self.last;
        if let Some(p) = now.program
            && now.program != last.program
        {
            self.push(met, EventKind::Program(p));
        }
        for (k, light) in Light::ALL.into_iter().enumerate() {
            if now.lights[k] != last.lights[k] {
                let on = now.lights[k];
                self.push(met, EventKind::Light { light, on });
            }
        }
        if now.engine_on != last.engine_on {
            self.push(met, EventKind::Engine(now.engine_on));
        }
        if now.des_qty && !last.des_qty {
            self.push(met, EventKind::DescentQuantity);
        }
        if now.contact && !last.contact {
            self.push(met, EventKind::Contact);
        }
        // A blank PROG display keeps the last program as the reference.
        self.last = Observation {
            program: now.program.or(last.program),
            ..*now
        };
    }

    /// The events kept, oldest first.
    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.events.iter()
    }

    /// How many events are kept.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether nothing has been logged.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Appends `kind` at `met`, as an observed change would be: for events the log does not
    /// detect itself, such as CAPCOM call-outs.
    pub fn record(&mut self, met: SimClock, kind: EventKind) {
        self.push(met, kind);
    }

    fn push(&mut self, met: SimClock, kind: EventKind) {
        if self.events.len() == CAPACITY {
            self.events.pop_front();
        }
        self.events.push_back(Event { met, kind });
    }
}

#[cfg(test)]
mod tests {
    use apollosim_agc::dsky::Pair;

    use super::*;

    /// The clock `seconds` after the start.
    fn at(seconds: u64) -> SimClock {
        let mut c = SimClock::default();
        while c.elapsed().as_secs() < seconds {
            c.step();
        }
        c
    }

    fn kinds(log: &EventLog) -> Vec<EventKind> {
        log.events().map(|e| e.kind).collect()
    }

    fn display(program: u8, prog_light: bool) -> Display {
        let mut d = Display::default();
        d.prog = Pair::number(program).unwrap();
        d.set_light(Light::Prog, prog_light);
        d
    }

    #[test]
    fn a_program_change_is_logged_once_with_its_time() {
        let mut log = EventLog::new();
        log.observe(
            at(1),
            &Observation::new(&display(0, false), false, false, false),
        );
        log.observe(
            at(2),
            &Observation::new(&display(63, false), false, false, false),
        );
        log.observe(
            at(3),
            &Observation::new(&display(63, false), false, false, false),
        );
        assert_eq!(kinds(&log), [EventKind::Program(0), EventKind::Program(63)]);
        let last = log.events().last().unwrap();
        assert_eq!(last.met.to_string(), "000:00:02");
    }

    #[test]
    fn a_blank_program_display_is_not_a_change() {
        let mut log = EventLog::new();
        log.observe(
            at(0),
            &Observation::new(&display(63, false), false, false, false),
        );
        log.observe(
            at(1),
            &Observation::new(&Display::default(), false, false, false),
        );
        log.observe(
            at(2),
            &Observation::new(&display(63, false), false, false, false),
        );
        assert_eq!(kinds(&log), [EventKind::Program(63)]);
    }

    #[test]
    fn lights_are_logged_on_and_off() {
        let mut log = EventLog::new();
        log.observe(
            at(0),
            &Observation::new(&display(63, true), false, false, false),
        );
        log.observe(
            at(2),
            &Observation::new(&display(63, false), false, false, false),
        );
        assert_eq!(
            kinds(&log)[1..],
            [
                EventKind::Light {
                    light: Light::Prog,
                    on: true
                },
                EventKind::Light {
                    light: Light::Prog,
                    on: false
                },
            ]
        );
    }

    #[test]
    fn engine_des_qty_and_contact_are_logged() {
        let mut log = EventLog::new();
        let obs = |engine_on, des_qty, contact| Observation {
            engine_on,
            des_qty,
            contact,
            ..Observation::default()
        };
        log.observe(at(0), &obs(true, false, false));
        log.observe(at(1), &obs(true, true, false));
        log.observe(at(2), &obs(true, true, true));
        log.observe(at(3), &obs(false, true, true));
        assert_eq!(
            kinds(&log),
            [
                EventKind::Engine(true),
                EventKind::DescentQuantity,
                EventKind::Contact,
                EventKind::Engine(false),
            ]
        );
    }

    #[test]
    fn call_outs_are_recorded() {
        let mut log = EventLog::new();
        log.record(at(4), EventKind::Capcom(Callout::GoForLanding));
        assert_eq!(kinds(&log), [EventKind::Capcom(Callout::GoForLanding)]);
        assert_eq!(log.events().next().unwrap().met.to_string(), "000:00:04");
    }

    #[test]
    fn the_log_keeps_the_last_256_events() {
        let mut log = EventLog::new();
        let mut c = SimClock::default();
        for k in 0..300 {
            c.step();
            let obs = Observation {
                engine_on: k % 2 == 0,
                ..Observation::default()
            };
            log.observe(c, &obs);
        }
        assert_eq!(log.len(), CAPACITY);
        assert!(!log.is_empty());
        assert_eq!(log.events().next().unwrap().met.steps(), 45);
    }
}
