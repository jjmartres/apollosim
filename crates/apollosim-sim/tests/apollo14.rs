//! Apollo 14's failed ABORT switch (APS-113): without the workaround both computers start P70 at
//! ignition; with it, keyed in Luminary099's terms, Antares lands at Fra Mauro.

mod common;

use std::collections::VecDeque;
use std::time::Duration;

use apollosim_agc::{
    dsky::Key,
    io::{Deflection, ModeControl},
};
use apollosim_sim::{
    debrief::Debrief,
    events::EventKind,
    math::Vec3,
    mission::{APOLLO14_REENABLE, APOLLO14_WORKAROUND, Mission},
    scenario::{ComputerChoice, Flight, Options},
    touchdown::Outcome,
};

/// One key every this many steps: the crew's pace on the DSKY.
const KEY_EVERY: u64 = 15;

/// What the crew does about the switch.
#[derive(Clone, Copy, PartialEq)]
enum Plan {
    /// Nothing: PRO at V99, as on any other descent.
    Nothing,
    /// The workaround.
    Workaround,
    /// The workaround, then aborts enabled again a minute after PDI.
    Reenable,
}

/// The crew of a test flight, as in `apollo12.rs`, keying the plan's entries.
struct Crew {
    plan: Plan,
    stage: u8,
    queue: VecDeque<Key>,
    maneuvered: bool,
    p66: bool,
    hints: common::Hints,
}

impl Crew {
    fn new(plan: Plan) -> Self {
        Crew {
            plan,
            stage: 0,
            queue: VecDeque::new(),
            maneuvered: false,
            p66: false,
            hints: common::Hints::default(),
        }
    }

    fn enqueue(&mut self, entry: &str) {
        self.queue.extend(entry.chars().map(|c| match c {
            'V' => Key::Verb,
            'N' => Key::Noun,
            'E' => Key::Entr,
            d => Key::Digit(d.to_digit(10).unwrap() as u8),
        }));
    }

    fn act(&mut self, flight: &mut Flight, step: u64) {
        let pdi = Mission::Apollo14.descent().pdi.as_secs_f64();
        let get = flight.get().elapsed().as_secs_f64();
        self.hints.see(&flight.situation());
        let d = *flight.display();
        let (verb, noun) = (d.verb.text(), d.noun.text());
        if (verb.as_str(), noun.as_str()) == ("06", "18") {
            self.maneuvered = true;
        }
        let working = self.plan != Plan::Nothing;
        let v99 = verb == "99" && d.flashing;
        // The workaround's steps.
        if working {
            match self.stage {
                // The computer's TIG is about 5.5 s after the report's PDI.
                0 if v99 && get >= pdi + 8.0 => {
                    self.hints.expect(&flight.situation(), "V21N01E 1011E 107E");
                    self.enqueue(APOLLO14_WORKAROUND[0].1);
                    self.stage = 1;
                }
                1 if self.queue.is_empty() && step.is_multiple_of(50) => {
                    self.hints.expect(&flight.situation(), "p (PRO)");
                    flight.key(Key::Pro.input());
                    self.stage = 2;
                }
                2 if get >= pdi + 20.0 => {
                    self.hints
                        .expect(&flight.situation(), "V25N07E 105E 400E 0E");
                    self.enqueue(APOLLO14_WORKAROUND[1].1);
                    self.stage = 3;
                }
                3 if get >= pdi + 27.0 => {
                    self.hints.expect(&flight.situation(), "V21N01E 1011E 77E");
                    self.enqueue(APOLLO14_WORKAROUND[2].1);
                    self.stage = 4;
                }
                4 if self.plan == Plan::Reenable && get >= pdi + 60.0 => {
                    self.enqueue(APOLLO14_REENABLE);
                    self.stage = 5;
                }
                _ => {}
            }
        }
        let holding = working && (self.stage < 2 && (v99 || get > pdi - 20.0));
        if d.flashing && step.is_multiple_of(50) && self.queue.is_empty() && !holding {
            let key = match (verb.as_str(), noun.as_str()) {
                ("50", "25") if d.r[0].text() == " 00014" => Key::Entr,
                ("50", "18") if self.maneuvered => Key::Entr,
                _ => Key::Pro,
            };
            let said = if key == Key::Entr {
                "⏎ (ENTR)"
            } else {
                "p (PRO)"
            };
            self.hints.expect(&flight.situation(), said);
            flight.key(key.input());
        }
        if step.is_multiple_of(KEY_EVERY)
            && let Some(k) = self.queue.pop_front()
        {
            flight.key(k.input());
        }
        if !self.p66 && flight.program() == 65 {
            flight.crew_mut().mode_control = ModeControl::AttitudeHold;
            flight.rod(1);
            self.p66 = true;
        }
        let s = *flight.sim.state();
        let landed = flight.sim.touchdown().lunar_contact();
        let up = s.position * (1.0 / s.position.norm());
        if self.p66 && !landed && step.is_multiple_of(50) && s.velocity.dot(up) > -0.9 {
            flight.rod(-1);
        }
        if self.p66 && !landed {
            let horizontal = s.velocity - up * s.velocity.dot(up);
            let x = s.attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
            let tilt = x - up * x.dot(up);
            let target = horizontal * -0.08;
            let target = target * (0.15 / target.norm()).min(1.0);
            let e = s.attitude.conjugate().rotate(target - tilt);
            let counts = |r: f64| (r * 200.0).round().clamp(-42.0, 42.0) as i32;
            flight.crew_mut().rhc = Deflection {
                pitch: counts(-e.z),
                roll: counts(-e.y),
                yaw: 0,
            };
        }
        if landed && flight.sim.crew().engine_armed {
            flight.crew_mut().engine_armed = false;
            flight.crew_mut().rhc = Deflection::default();
        }
    }
}

/// Apollo 14 with `computer`, flown with `plan` until the descent ends (rest or abort).
fn fly(computer: ComputerChoice, plan: Plan) -> Flight {
    let mut flight = Flight::new(Options {
        mission: Mission::Apollo14,
        computer,
        ..Options::default()
    });
    flight.crew_mut().mode_select_pgncs = true;
    let mut crew = Crew::new(plan);
    let mut step = 0;
    while flight.at_rest().is_none() && flight.sim.touchdown().assessment().is_none() {
        crew.act(&mut flight, step);
        flight.step();
        step += 1;
        assert!(step < 50 * 1_700, "still flying at {}", flight.get());
    }
    flight
}

fn report(flight: &Flight) -> Debrief {
    let d = Debrief::of(flight);
    eprintln!("{d:?} at {}", flight.get());
    d
}

/// Seconds from ignition to the end of the flight.
fn after_ignition(flight: &Flight) -> f64 {
    let lit = flight
        .events
        .events()
        .find(|e| e.kind == EventKind::Engine(true))
        .map(|e| e.met.elapsed().as_secs_f64())
        .expect("ignition");
    let pdi = Mission::Apollo14.descent().pdi.as_secs_f64();
    eprintln!("ignition {:.1} s after PDI", lit - pdi);
    flight.get().elapsed().as_secs_f64() - lit
}

fn lands(computer: ComputerChoice) {
    let flight = fly(computer, Plan::Workaround);
    let d = report(&flight);
    assert_eq!(d.outcome, Some(Outcome::Nominal), "{d:?}");
    assert_eq!(d.target, "Fra Mauro target");
    assert!(d.distance < 200.0, "{d:?}");
    assert!(flight.site_updated());
}

#[test]
fn the_simplified_computer_lands_with_the_workaround() {
    lands(ComputerChoice::Simplified);
}

#[test]
fn luminary099_lands_with_the_workaround() {
    lands(ComputerChoice::Luminary099);
}

fn aborts_at_ignition(computer: ComputerChoice) {
    let flight = fly(computer, Plan::Nothing);
    let d = report(&flight);
    assert_eq!(d.outcome, Some(Outcome::Abort), "{d:?}");
    // The computer's TIG comes about 5.5 s after the report's PDI: P70 at TIG.
    let t = flight.get().elapsed().as_secs_f64() - Mission::Apollo14.descent().pdi.as_secs_f64();
    assert!((4.0..10.0).contains(&t), "{t} s after PDI");
    assert!(["70", "71"].contains(&flight.display().prog.text().as_str()));
}

#[test]
fn without_the_workaround_the_simplified_computer_aborts() {
    aborts_at_ignition(ComputerChoice::Simplified);
}

#[test]
fn without_the_workaround_luminary099_aborts() {
    aborts_at_ignition(ComputerChoice::Luminary099);
}

fn reenabled_aborts(computer: ComputerChoice) {
    let flight = fly(computer, Plan::Reenable);
    let d = report(&flight);
    assert_eq!(d.outcome, Some(Outcome::Abort), "{d:?}");
    // The entry's 17 keys take about 5 s; the abort follows within a second.
    let t = after_ignition(&flight);
    assert!((50.0..67.0).contains(&t), "{t} s after ignition");
}

#[test]
fn enabling_aborts_again_aborts_the_simplified_computer() {
    reenabled_aborts(ComputerChoice::Simplified);
}

#[test]
fn enabling_aborts_again_aborts_luminary099() {
    reenabled_aborts(ComputerChoice::Luminary099);
}

#[test]
fn the_flight_starts_ten_minutes_before_pdi() {
    let flight = Flight::new(Options {
        mission: Mission::Apollo14,
        ..Options::default()
    });
    assert_eq!(flight.get().to_string(), "107:52:26");
    assert!(flight.sim.abort_fault());
    assert_eq!(
        Mission::Apollo14.descent().start() + Duration::from_secs(600),
        Mission::Apollo14.descent().pdi
    );
}
