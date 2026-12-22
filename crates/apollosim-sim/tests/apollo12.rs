//! Apollo 12's pinpoint landing (APS-106): Intrepid flies to Surveyor III with either
//! computer, the ground correcting its 4,200 ft navigation error about a minute and a half after
//! PDI.

mod common;

use std::collections::BTreeSet;
use std::time::Duration;

use apollosim_agc::{
    dsky::Key,
    io::{Deflection, ModeControl},
};
use apollosim_sim::{
    capcom::Callout,
    debrief::Debrief,
    events::EventKind,
    math::Vec3,
    mission::Mission,
    scenario::{ComputerChoice, Flight, Options},
    touchdown::Outcome,
};

/// What the crew saw.
#[derive(Default)]
struct Log {
    programs: BTreeSet<u8>,
    nouns: BTreeSet<String>,
}

/// The crew of a test flight: answers the computer, takes over in P65 (ATT HOLD and a
/// DESCENT+ click: P66), flies P66 with the hand controller and DESCENT clicks, stops the engine at contact and
/// selects P68 once down.
struct Crew {
    maneuvered: bool,
    p66: bool,
    p68: bool,
    hints: common::Hints,
}

impl Crew {
    fn new() -> Self {
        Crew {
            maneuvered: false,
            p66: false,
            p68: false,
            hints: common::Hints::default(),
        }
    }

    fn act(&mut self, flight: &mut Flight, step: u64, log: &mut Log) {
        self.hints.see(&flight.situation());
        let d = *flight.display();
        let (verb, noun) = (d.verb.text(), d.noun.text());
        log.programs.insert(flight.program());
        log.nouns.insert(format!("V{verb}N{noun}"));
        if (verb.as_str(), noun.as_str()) == ("06", "18") {
            // R60 is manoeuvring to the ignition attitude.
            self.maneuvered = true;
        }
        if d.flashing && step.is_multiple_of(50) {
            let key = match (verb.as_str(), noun.as_str()) {
                // No fine alignment (R51): the alignment is perfect.
                ("50", "25") if d.r[0].text() == " 00014" => Key::Entr,
                // The ignition attitude reached: no further trim.
                ("50", "18") if self.maneuvered => Key::Entr,
                _ => Key::Pro,
            };
            // A PRO into the V37 being keyed after the landing is the crew's own haste.
            if verb != "37" {
                let said = if key == Key::Entr {
                    "⏎ (ENTR)"
                } else {
                    "p (PRO)"
                };
                self.hints.expect(&flight.situation(), said);
            }
            flight.key(key.input());
        }
        if !self.p66 && flight.program() == 65 {
            self.hints.expect(&flight.situation(), "a (ATT HOLD)");
            flight.crew_mut().mode_control = ModeControl::AttitudeHold;
            flight.rod(1);
            self.p66 = true;
        }
        let s = *flight.sim.state();
        let landed = flight.sim.touchdown().lunar_contact();
        // In P66, down at about 3 ft/s, as Bean called it ("coming down at 3"): a DESCENT click
        // each second while slower.
        let up = s.position * (1.0 / s.position.norm());
        if self.p66 && !landed && step.is_multiple_of(50) && s.velocity.dot(up) > -0.9 {
            flight.rod(-1);
        }
        if self.p66 && !landed {
            // The thrust axis tilted against the horizontal velocity.
            let up = s.position * (1.0 / s.position.norm());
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
            // ENGINE STOP.
            flight.crew_mut().engine_armed = false;
            flight.crew_mut().rhc = Deflection::default();
        }
        if !self.p68
            && flight
                .at_rest()
                .is_some_and(|r| r >= Duration::from_secs(2))
        {
            let v37e68e = [Key::Verb, Key::Digit(3), Key::Digit(7), Key::Entr];
            for key in v37e68e
                .into_iter()
                .chain([Key::Digit(6), Key::Digit(8), Key::Entr])
            {
                flight.key(key.input());
            }
            self.p68 = true;
        }
    }
}

/// Apollo 12 with `computer`, the update on or off, flown by the test crew to rest (and P68's
/// N43 with Luminary099).
fn fly(computer: ComputerChoice, site_update: bool) -> (Flight, Log) {
    let mut flight = Flight::new(Options {
        mission: Mission::Apollo12,
        site_update,
        computer,
        ..Options::default()
    });
    flight.crew_mut().mode_select_pgncs = true;
    let (mut crew, mut log) = (Crew::new(), Log::default());
    let mut step = 0;
    let done = |flight: &Flight, log: &Log| match computer {
        ComputerChoice::Luminary099 => log.nouns.contains("V06N43"),
        ComputerChoice::Simplified => flight.at_rest().is_some(),
    };
    while !done(&flight, &log) {
        crew.act(&mut flight, step, &mut log);
        flight.step();
        step += 1;
        assert!(step < 50 * 1_600, "still flying: {:?}", log.programs);
    }
    (flight, log)
}

fn report(flight: &Flight) -> Debrief {
    let d = Debrief::of(flight);
    eprintln!("{d:?} at {}", flight.get());
    d
}

#[test]
fn the_simplified_computer_lands_beside_surveyor_iii() {
    let (flight, _) = fly(ComputerChoice::Simplified, true);
    let d = report(&flight);
    assert_eq!(d.outcome, Some(Outcome::Nominal), "{d:?}");
    assert_eq!(d.target, "Surveyor III");
    assert!(d.distance < 200.0, "{d:?}");
    assert!(flight.site_updated());
    let update = flight
        .events
        .events()
        .find(|e| e.kind == EventKind::Capcom(Callout::SiteUpdate))
        .map(|e| e.met.to_string());
    assert_eq!(update.as_deref(), Some("110:22:27"));
}

#[test]
fn luminary099_lands_beside_surveyor_iii() {
    let (flight, log) = fly(ComputerChoice::Luminary099, true);
    let d = report(&flight);
    assert_eq!(d.outcome, Some(Outcome::Nominal), "{d:?}");
    for program in [63, 64, 66, 68] {
        assert!(log.programs.contains(&program), "{:?}", log.programs);
    }
    assert_eq!(flight.alarms(), [0; 3]);
    assert!(d.distance < 200.0, "{d:?}");
}

#[test]
fn without_the_update_the_landing_falls_short() {
    let (flight, _) = fly(ComputerChoice::Simplified, false);
    let d = report(&flight);
    assert!(!flight.site_updated());
    // Uprange: the LM is short of the target, on its −Z side.
    let s = flight.sim.state();
    assert!(s.position.z < 0.0, "{:?}", s.position);
    assert!((1_000.0..1_600.0).contains(&d.distance), "{d:?}");
}
