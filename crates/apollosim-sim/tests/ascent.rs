//! The ascent from Tranquility Base to orbit (APS-102): with no input but the crew's ABORT STAGE
//! and PRO at the flashing V99, as on Apollo 11, the computer flies the LM to the mission
//! report's insertion [SRC-08 table 5-V].

mod common;

use std::time::Duration;

use apollosim_agc::dsky::Key;
use apollosim_sim::{
    capcom::Callout,
    debrief::Debrief,
    events::EventKind,
    insertion::Insertion,
    mission::{APOLLO11_ASCENT, Mission},
    scenario::{ComputerChoice, Flight, FlightPhase, Options},
    touchdown::Outcome,
};

/// Apollo 11's ascent with `computer`.
fn ascent(computer: ComputerChoice) -> Flight {
    Flight::new(Options {
        mission: Mission::Apollo11,
        computer,
        phase: FlightPhase::Ascent,
        ..Options::default()
    })
}

/// One key every this many steps: the crew's pace on the DSKY.
const KEY_EVERY: u64 = 15;

/// The PAD's targets keyed at the flashing V06N76 [SRC-38: "Noun 76, 55349, 00322, plus 0017"].
const N76: &str = "V25N76E+55349E+00322E+00017E";

fn key(c: char) -> Key {
    match c {
        'V' => Key::Verb,
        'N' => Key::Noun,
        'E' => Key::Entr,
        '+' => Key::Plus,
        '-' => Key::Minus,
        d => Key::Digit(d.to_digit(10).unwrap() as u8),
    }
}

/// Flies to the insertion as Apollo 11's crew: PRO at the flashing V06N33; the PAD's targets
/// at the flashing V06N76, then PRO; at the flashing V99, ABORT STAGE then PRO. Returns the
/// insertion and the burn's length, s.
fn fly(flight: &mut Flight) -> (Insertion, f64) {
    let mut lift_off = None;
    let mut queue: Vec<Key> = vec![];
    let mut loaded = false;
    let mut step = 0u64;
    let mut hints = common::Hints::default();
    while flight.insertion().is_none() {
        flight.step();
        step += 1;
        hints.see(&flight.situation());
        if step.is_multiple_of(KEY_EVERY) {
            if !queue.is_empty() {
                flight.key(queue.remove(0).input());
            } else {
                let d = *flight.display();
                if d.flashing {
                    match (d.verb.text().as_str(), d.noun.text().as_str()) {
                        ("06", "76") if !loaded => {
                            hints.expect(&flight.situation(), "V25N76E +55349E +00322E +00017E");
                            loaded = true;
                            queue = N76.chars().map(key).collect();
                        }
                        ("99", _) => {
                            hints.expect(&flight.situation(), "S (ABORT STAGE)");
                            flight.crew_mut().abort_stage = true;
                            flight.key(Key::Pro.input());
                        }
                        _ => {
                            hints.expect(&flight.situation(), "p (PRO)");
                            flight.key(Key::Pro.input());
                        }
                    }
                }
            }
        }
        if lift_off.is_none() && !flight.sim.on_surface() {
            lift_off = Some(flight.get().elapsed().as_secs_f64());
        }
        assert!(
            flight.sim.touchdown().assessment().is_none() || flight.insertion().is_some(),
            "{:?}",
            flight.sim.touchdown().assessment()
        );
        assert!(
            flight.get().elapsed() < APOLLO11_ASCENT.tig + Duration::from_secs(600),
            "no insertion: P{}, {:?}",
            flight.program(),
            flight.sim.state().position
        );
    }
    let insertion = flight.insertion().unwrap();
    (insertion, insertion.get - lift_off.expect("lift-off"))
}

fn within(insertion: &Insertion, burn: f64) {
    let a = &APOLLO11_ASCENT;
    let left = a.propellant_left / a.ascent_propellant * 100.0;
    assert!(
        (insertion.altitude - a.altitude).abs() < 1_500.0,
        "{insertion:?}"
    );
    assert!((insertion.radial - 32.0).abs() < 5.0, "{insertion:?}");
    assert!(
        (insertion.horizontal - a.horizontal).abs() < 10.0,
        "{insertion:?}"
    );
    assert!((burn - a.burn.as_secs_f64()).abs() < 15.0, "burn {burn}");
    assert!(
        (insertion.propellant - left).abs() < 2.0,
        "{insertion:?} vs {left}"
    );
    assert!(insertion.orbit());
}

#[test]
fn the_simplified_computer_flies_apollo_11_s_ascent() {
    let mut flight = ascent(ComputerChoice::Simplified);
    assert_eq!(flight.program(), 12);
    assert!(flight.sim.on_surface());
    let (insertion, burn) = fly(&mut flight);
    eprintln!("{insertion:?} burn {burn}");
    within(&insertion, burn);
    assert_eq!(
        flight.sim.touchdown().assessment().unwrap().outcome,
        Outcome::Orbit
    );
    let d = Debrief::of(&flight);
    assert_eq!(d.outcome, Some(Outcome::Orbit));
    assert_eq!(d.insertion, Some(insertion));
    assert!(d.score.unwrap() >= 80, "{d:?}");
    // CAPCOM called the burn and the insertion.
    let calls: Vec<Callout> = flight
        .events
        .events()
        .filter_map(|e| match e.kind {
            EventKind::Capcom(c) => Some(c),
            _ => None,
        })
        .collect();
    for c in [Callout::AscentGo(1), Callout::MightyFine] {
        assert!(calls.contains(&c), "{calls:?}");
    }
    // The flight ends at the insertion: the call that copies it comes after.
    for _ in 0..50 * 20 {
        flight.step();
    }
    assert!(
        flight
            .events
            .events()
            .any(|e| e.kind == EventKind::Capcom(Callout::CopyInsertion))
    );
}

#[test]
fn luminary099_flies_apollo_11_s_ascent() {
    let mut flight = ascent(ComputerChoice::Luminary099);
    let (insertion, burn) = fly(&mut flight);
    eprintln!("{insertion:?} burn {burn}");
    within(&insertion, burn);
}

/// Flies `steps` steps answering PRO at each flashing display, never pressing ABORT STAGE.
fn without_staging(flight: &mut Flight, until: Duration) {
    let mut step = 0u64;
    while flight.get().elapsed() < until {
        flight.step();
        step += 1;
        if step.is_multiple_of(KEY_EVERY) && flight.display().flashing {
            flight.key(Key::Pro.input());
        }
    }
}

#[test]
fn without_abort_stage_the_lm_stays_on_the_surface() {
    let mut flight = ascent(ComputerChoice::Simplified);
    without_staging(&mut flight, APOLLO11_ASCENT.tig + Duration::from_secs(30));
    assert!(flight.sim.on_surface());
    assert!(!flight.sim.staged());
    assert!(flight.insertion().is_none());
    assert!(flight.sim.touchdown().assessment().is_none());
    let lb = 0.453_592_37;
    let m = flight.sim.state().masses;
    assert!((m.ascent - APOLLO11_ASCENT.ascent_propellant * lb).abs() < 1e-9);
}

#[test]
fn staging_leaves_the_descent_stage_and_the_engine_burns_at_full_thrust() {
    let mut flight = ascent(ComputerChoice::Simplified);
    let before = flight.sim.state().masses;
    flight.crew_mut().abort_stage = true;
    flight.step();
    let after = flight.sim.state().masses;
    let lb = 0.453_592_37;
    assert!(flight.sim.staged());
    assert_eq!(after.descent, 0.0);
    assert!((before.dry - after.dry - APOLLO11_ASCENT.descent_structure * lb).abs() < 1e-9);
    let total = after.total() / lb;
    assert!(
        (total - APOLLO11_ASCENT.lift_off_mass()).abs() < 1e-6,
        "{total}"
    );
    // The computer cannot throttle the ascent engine: full thrust whenever it burns.
    let (insertion, _) = fly(&mut flight);
    assert!(insertion.orbit());
}

#[test]
fn the_ascent_engine_has_no_throttle() {
    let mut flight = ascent(ComputerChoice::Simplified);
    let mut burning = vec![];
    let mut step = 0u64;
    flight.crew_mut().abort_stage = true;
    while flight.get().elapsed() < APOLLO11_ASCENT.tig + Duration::from_secs(60) {
        flight.step();
        step += 1;
        let d = *flight.display();
        if step.is_multiple_of(KEY_EVERY) && d.flashing {
            if d.verb.text() == "06" && d.noun.text() == "76" {
                for c in N76.chars() {
                    flight.key(key(c).input());
                }
            }
            flight.key(Key::Pro.input());
        }
        let aps = &flight.sim.model().inner().inner().1.0;
        if aps.is_on() {
            burning.push(aps.thrust(flight.sim.state()));
        }
    }
    assert!(!burning.is_empty());
    assert!(burning.iter().all(|&t| t == apollosim_sim::aps::THRUST));
}
