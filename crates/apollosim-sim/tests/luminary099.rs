//! Luminary099, the Apollo 11 flight software on the emulator, flies the descent (APS-87).

mod common;

use std::collections::BTreeSet;
use std::time::Duration;

use apollosim_agc::{
    dsky::Key,
    io::{Deflection, ModeControl},
};
use apollosim_sim::{
    math::Vec3,
    scenario::{ComputerChoice, Flight, Options, PDI},
    touchdown::Outcome,
};

/// What the crew saw.
#[derive(Default)]
struct Log {
    programs: BTreeSet<u8>,
    nouns: BTreeSet<String>,
}

/// The crew of a test flight: answers the computer, takes over in P65 (ATT HOLD and a
/// DESCENT+ click: P66), flies P66 with the hand controller, stops the engine at contact and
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
            let said = if key == Key::Entr {
                "⏎ (ENTR)"
            } else {
                "p (PRO)"
            };
            // A PRO into the V37 being keyed after the landing is the crew's own haste.
            if verb != "37" {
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
            self.hints.expect(&flight.situation(), "V37E68E");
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

fn luminary099(alarms: bool) -> Flight {
    let mut flight = Flight::apollo11(Options {
        computer: ComputerChoice::Luminary099,
        alarms,
        ..Options::default()
    });
    flight.crew_mut().mode_select_pgncs = true;
    flight
}

fn restarts(flight: &Flight) -> u32 {
    flight.luminary().unwrap().computer().cpu().restarts()
}

#[test]
fn luminary099_flies_p63_p64_p66_and_p68_to_a_landing() {
    let mut flight = luminary099(false);
    let (mut crew, mut log) = (Crew::new(), Log::default());
    let mut step = 0;
    // Down, then P68's N43 (the landing site), which takes it some seconds to compute.
    while !log.nouns.contains("V06N43") {
        crew.act(&mut flight, step, &mut log);
        flight.step();
        step += 1;
        assert!(step < 50 * 1_600, "still flying: {:?}", log.programs);
    }
    let assessment = flight.sim.touchdown().assessment().unwrap();
    assert_eq!(assessment.outcome, Outcome::Nominal, "{assessment:?}");
    assert!(
        crew.hints.checked >= 5,
        "{} hints checked",
        crew.hints.checked
    );
    for program in [63, 64, 65, 66, 68] {
        assert!(log.programs.contains(&program), "{:?}", log.programs);
    }
    // N61 and N62 before ignition, N63 in braking, N64 in P64, N60 in P66, N43 in P68.
    for noun in [
        "V06N61", "V06N62", "V99N62", "V06N63", "V06N64", "V06N60", "V06N43",
    ] {
        assert!(log.nouns.contains(noun), "{noun}: {:?}", log.nouns);
    }
    assert_eq!(flight.alarms(), [0; 3]);
    assert_eq!(restarts(&flight), 0);
    // Near the site the simulation's guidance aims for: within 2 km of it.
    let debrief = apollosim_sim::debrief::Debrief::of(&flight);
    assert!(debrief.distance < 2_000.0, "{debrief:?}");
}

#[test]
fn cycle_stealing_and_v16n68_raise_1202_as_on_apollo_11() {
    let mut flight = luminary099(true);
    let (mut crew, mut log) = (Crew::new(), Log::default());
    let monitor = PDI + Duration::from_secs(300);
    let mut keyed = None;
    for step in 0..50 * 1_200 {
        crew.act(&mut flight, step, &mut log);
        let get = flight.get().elapsed();
        if keyed.is_none() && get >= monitor {
            assert_eq!(flight.alarms(), [0; 3], "none before");
            let v16n68 = [Key::Verb, Key::Digit(1), Key::Digit(6), Key::Noun];
            for key in v16n68
                .into_iter()
                .chain([Key::Digit(6), Key::Digit(8), Key::Entr])
            {
                flight.key(key.input());
            }
            keyed = Some(get);
        }
        if flight.alarms()[0] == 0o1202 {
            let after = get - keyed.unwrap();
            assert!(after < Duration::from_secs(120), "{after:?}");
            // The PROG light, and the computer still flying P63.
            assert!(flight.display().light(apollosim_agc::dsky::Light::Prog));
            assert_eq!(flight.program(), 63);
            return;
        }
        flight.step();
    }
    panic!("no 1202: {:?}", flight.alarms());
}

#[test]
fn a_halted_luminary099_holds_the_flight_still() {
    let mut flight = luminary099(false);
    assert!(!flight.halted());
    assert!(Flight::apollo11(Options::default()).luminary().is_none());
    let t4rupt = "4020".parse().unwrap();
    let computer = flight.luminary_mut().unwrap().computer_mut();
    computer.toggle_breakpoint(t4rupt);
    for _ in 0..10 {
        flight.step();
    }
    assert!(flight.halted());
    let (get, steps) = (flight.get(), flight.recording().steps);
    for _ in 0..10 {
        flight.step();
    }
    assert_eq!((flight.get(), flight.recording().steps), (get, steps));
    let computer = flight.luminary_mut().unwrap().computer_mut();
    computer.clear_breakpoints();
    computer.resume();
    flight.step();
    assert!(flight.get().elapsed() > get.elapsed());
}
