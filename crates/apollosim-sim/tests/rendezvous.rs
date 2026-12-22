//! The rendezvous with Columbia (APS-103): the scripted crew keys the checklist (P20, then P32,
//! P33, P34 and P35, each burn flown in P41 by nulling N85 with the translation controller) and
//! brakes on the radar's gates; each computer brings Eagle to station-keeping before 128:15:00,
//! its burns near Apollo 11's [SRC-08 §5.7].

mod common;

use std::time::Duration;

use apollosim_agc::dsky::{Display, Key};
use apollosim_agc::io::Translation;
use apollosim_sim::{
    debrief::Debrief,
    math::Vec3,
    mission::{APOLLO11_RENDEZVOUS, Mission},
    rendezvous::BurnRecord,
    scenario::{ComputerChoice, Flight, FlightPhase, Options},
    time::SimClock,
    touchdown::Outcome,
};

const FT: f64 = 0.3048;
const NM: f64 = 1852.0;

/// One key every this many steps: the crew's pace on the DSKY.
const KEY_EVERY: u64 = 15;
/// The least time between two PRO presses on a flashing display, steps.
const PRO_EVERY: u64 = 100;

/// A flashing display is acted on once it has not changed for this many steps (a priority
/// display can cut in between two keys).
const STEADY: u64 = 25;

/// What the crew loads on a flashing V06 display: the program, the
/// noun and each register's value (`None`: left alone). The CSI PAD [SRC-39 122:54:52]: "TIG
/// of CSI 125:19:3470; TIG of TPI 126:57:0000"; N55: one apsidal crossing to CDH, the 26.6°
/// elevation angle at TPI, the 130° central angle to intercept.
const LOADS: [(u8, &str, [Option<&str>; 3]); 4] = [
    (32, "11", [Some("+00125"), Some("+00019"), Some("+03470")]),
    (32, "55", [Some("+00001"), Some("+02660"), None]),
    (32, "37", [Some("+00126"), Some("+00057"), Some("+00000")]),
    (34, "55", [None, Some("+02660"), Some("+13000")]),
];

fn get(h: u64, m: u64, s: u64) -> Duration {
    Duration::from_secs(h * 3600 + m * 60 + s)
}

/// The targeting programs and when the crew selects them.
fn schedule() -> Vec<(Duration, u8)> {
    vec![
        (get(125, 0, 0), 32),
        (get(126, 0, 0), 33),
        (get(126, 35, 0), 34),
        (get(126, 58, 0), 35),
        (get(127, 13, 0), 35),
    ]
}

fn keys(sequence: &str) -> Vec<Key> {
    sequence
        .chars()
        .map(|c| match c {
            'V' => Key::Verb,
            'N' => Key::Noun,
            'E' => Key::Entr,
            '+' => Key::Plus,
            '-' => Key::Minus,
            'P' => Key::Pro,
            d => Key::Digit(d.to_digit(10).unwrap() as u8),
        })
        .collect()
}

/// A register's value: tenths of ft/s for N85.
fn value(d: &Display, k: usize) -> Option<f64> {
    let text = d.r[k].text();
    let sign = match text.chars().next()? {
        '+' => 1.0,
        '-' => -1.0,
        _ => return None,
    };
    let digits: String = text.chars().skip(1).collect();
    digits.trim().parse::<f64>().ok().map(|v| sign * v)
}

/// The range-rate gates: the closing speed allowed at a range, ft and ft/s.
fn gate(range: f64) -> f64 {
    const GATES: [(f64, f64); 6] = [
        (150.0, 0.5),
        (500.0, 2.0),
        (1_000.0, 5.0),
        (0.5 * NM / FT, 10.0),
        (1.0 * NM / FT, 20.0),
        (1.5 * NM / FT, 30.0),
    ];
    if range <= GATES[0].0 {
        return GATES[0].1 * range / GATES[0].0;
    }
    for w in GATES.windows(2) {
        let ((r0, v0), (r1, v1)) = (w[0], w[1]);
        if range <= r1 {
            return v0 + (v1 - v0) * (range - r0) / (r1 - r0);
        }
    }
    GATES[5].1
}

/// The scripted crew.
#[derive(Default)]
struct Crew {
    queue: Vec<Key>,
    next: usize,
    burn_pending: bool,
    burns_done: usize,
    maneuver_asked: u32,
    turned: bool,
    program: u8,
    seen: (String, u64),
    nulling: bool,
    /// Translation pulse: the axis command and the step it ends.
    pulse: [(i8, u64); 3],
    last_read: u64,
    last_vg: [String; 3],
    braking: bool,
    p20_due: bool,
    last_pro: u64,
    hints: common::Hints,
}

impl Crew {
    fn act(&mut self, flight: &mut Flight, step: u64) {
        self.hints.see(&flight.situation());
        if flight.program() != self.program {
            self.program = flight.program();
            self.maneuver_asked = 0;
            self.turned = false;
        }
        // Braking once the computer is out of P41.
        if self.braking && self.program != 41 {
            self.brake(flight);
            return;
        }
        // The translation pulses.
        let mut thc = Translation::default();
        for (axis, (cmd, until)) in self.pulse.iter().enumerate() {
            if step < *until {
                match axis {
                    0 => thc.x = *cmd,
                    1 => thc.y = *cmd,
                    _ => thc.z = *cmd,
                }
            }
        }
        flight.crew_mut().thc = thc;
        if self.nulling {
            self.null(flight, step);
        }
        if !step.is_multiple_of(KEY_EVERY) {
            return;
        }
        if !self.queue.is_empty() {
            flight.key(self.queue.remove(0).input());
            return;
        }
        let d = *flight.display();
        let (verb, noun) = (d.verb.text(), d.noun.text());
        let look = format!("{verb}{noun}{:?}", d.r.map(|r| r.text()));
        if look != self.seen.0 {
            self.seen = (look, step);
        }
        let steady = step >= self.seen.1 + STEADY;
        if !d.flashing && steady && verb == "06" && noun == "18" && self.maneuver_asked > 0 {
            self.turned = true;
        }
        if d.flashing && !self.nulling {
            match (verb.as_str(), noun.as_str()) {
                // R60: PRO to turn; once the turn has run (a steady V06N18 in between), ENTER
                // to finish. A PRO that brought no turn is tried once more, then ENTER.
                ("50", "18") if step >= self.last_pro + PRO_EVERY => {
                    self.last_pro = step;
                    let key = if self.turned || self.maneuver_asked >= 2 {
                        self.turned = false;
                        self.maneuver_asked = 0;
                        Key::Entr
                    } else {
                        self.maneuver_asked += 1;
                        Key::Pro
                    };
                    let said = if key == Key::Entr {
                        "⏎ (ENTR)"
                    } else {
                        "p (PRO)"
                    };
                    self.hints.expect(&flight.situation(), said);
                    flight.key(key.input());
                }
                ("50", "18") => {}
                // Loads wait for a steady display; V06 otherwise waits for PRO.
                ("06", _) if !steady => {}
                ("06", _)
                    if let Some(values) = LOADS
                        .iter()
                        .find(|(p, n, _)| *p == self.program && *n == noun)
                        .map(|(_, _, values)| values)
                        && (0..3).any(|k| values[k].is_some_and(|v| d.r[k].text() != v)) =>
                {
                    // All three registers with V25 (a single V21 load counts as an answer on
                    // Luminary), those left alone as shown.
                    let words: Vec<String> = (0..3)
                        .map(|k| values[k].map_or_else(|| d.r[k].text(), str::to_owned))
                        .collect();
                    self.hints
                        .expect(&flight.situation(), &format!("V25E {}E", words.join("E ")));
                    self.queue = keys(&format!("V25E{}E", words.join("E")));
                }
                ("16", "85") if self.burn_pending => self.nulling = true,
                ("16", "45") if self.program != 41 => {
                    self.hints.expect(&flight.situation(), "p (PRO)");
                    flight.key(Key::Pro.input());
                }
                ("37", _) => {
                    let p = if self.burn_pending { "41E" } else { "00E" };
                    self.hints.expect(&flight.situation(), p);
                    self.queue = keys(p);
                }
                // PRO's discrete is held a quarter second; pressed again too soon, Luminary
                // sees it held.
                _ if step >= self.last_pro + PRO_EVERY => {
                    self.last_pro = step;
                    self.hints.expect(&flight.situation(), "p (PRO)");
                    flight.key(Key::Pro.input());
                }
                _ => {}
            }
            return;
        }
        if self.program == 0 && d.flashing {
            return;
        }
        if self.program == 0 || (self.program == 20 && !d.flashing) {
            let now = flight.get().elapsed();
            if self.burn_pending && self.program == 0 {
                self.hints.expect(&flight.situation(), "V37E41E");
                self.queue = keys("V37E41E");
            } else if let Some(&(at, p)) = schedule().get(self.next)
                && now >= at
            {
                self.next += 1;
                self.burn_pending = true;
                self.hints.expect(&flight.situation(), &format!("V37E{p}E"));
                self.queue = keys(&format!("V37E{p}E"));
            } else if self.program == 0 && self.p20_due {
                self.p20_due = false;
                self.hints.expect(&flight.situation(), "V37E20E");
                self.queue = keys("V37E20E");
            }
        }
    }

    /// Nulls N85 with translation pulses sized on its reading; PRO once it is all below 0.2 ft/s.
    fn null(&mut self, flight: &mut Flight, step: u64) {
        let d = *flight.display();
        if d.verb.text() != "16" || d.noun.text() != "85" {
            return;
        }
        // A new reading once the last pulses are over: Luminary refreshes N85 every two
        // seconds, the simplified computer at once.
        let reading = d.r.map(|r| r.text());
        let busy = self.pulse.iter().any(|&(_, until)| step < until + 10);
        if busy
            || step < self.last_read + 60
            || (reading == self.last_vg && step < self.last_read + 300)
        {
            return;
        }
        self.last_vg = reading;
        let vg: Vec<f64> = (0..3).map(|k| value(&d, k).unwrap_or(0.0) / 10.0).collect();
        if vg.iter().all(|v| v.abs() <= 0.2) {
            self.nulling = false;
            self.burn_pending = false;
            self.burns_done += 1;
            self.p20_due = true;
            self.pulse = [(0, 0); 3];
            flight.crew_mut().thc = Translation::default();
            self.hints.expect(&flight.situation(), "p (PRO)");
            flight.key(Key::Pro.input());
            if self.burns_done == 5 {
                self.braking = true;
            }
            return;
        }
        self.last_read = step;
        // About 2.2 ft/s² along X with four jets, 1.1 along Y and Z with two.
        for (axis, v) in vg.iter().enumerate() {
            if v.abs() > 0.2 {
                let accel = if axis == 0 { 2.2 } else { 1.1 };
                let steps = ((v.abs() / accel * 0.8 / 0.02) as u64).clamp(1, 50);
                self.pulse[axis] = (v.signum() as i8, step + steps);
            }
        }
    }

    /// Braking: the closing speed held to the gates, the relative velocity across the line of
    /// sight nulled, by translations in body axes.
    fn brake(&mut self, flight: &mut Flight) {
        let lm = *flight.sim.state();
        let csm = *flight.sim.target().unwrap();
        let d = csm.position - lm.position;
        let range = d.norm();
        let u = d * (1.0 / range);
        let v = lm.velocity - csm.velocity;
        let range_ft = range / FT;
        let wanted = if range_ft > 1.5 * NM / FT {
            // Coasting in: keep the closing speed, null only the drift across.
            u * v.dot(u)
        } else {
            u * (gate(range_ft) * FT)
        };
        let error = v - wanted;
        let q = lm.attitude;
        let axes = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ]
        .map(|a| q.rotate(a));
        let cmd = axes.map(|a| {
            let e = a.dot(error) / FT;
            if e > 0.3 {
                -1i8
            } else if e < -0.3 {
                1
            } else {
                0
            }
        });
        flight.crew_mut().thc = Translation {
            x: cmd[0],
            y: cmd[1],
            z: cmd[2],
        };
    }
}

/// Flies the rendezvous with `computer` to its end.
fn fly(computer: ComputerChoice) -> Flight {
    let mut flight = Flight::new(Options {
        mission: Mission::Apollo11,
        computer,
        phase: FlightPhase::Rendezvous,
        ..Options::default()
    });
    let mut crew = Crew {
        p20_due: true,
        ..Crew::default()
    };
    let mut step = 0u64;
    while flight.sim.touchdown().assessment().is_none() {
        crew.act(&mut flight, step);
        flight.step();
        step += 1;
        assert!(
            flight.get().elapsed() <= APOLLO11_RENDEZVOUS.deadline + Duration::from_secs(1),
            "no end"
        );
    }
    flight
}

fn burn(burns: &[BurnRecord], name: &str) -> BurnRecord {
    *burns
        .iter()
        .find(|b| b.name == name)
        .unwrap_or_else(|| panic!("no {name}: {burns:?}"))
}

fn check(flight: &Flight) {
    let burns = flight.burns();
    for b in burns {
        let [f, r, d] = b.components;
        eprintln!(
            "{:<8} {} {:5.1} ft/s ({f:.1}, {r:.1}, {d:.1})",
            b.name,
            SimClock::at(Duration::from_secs_f64(b.start)),
            b.total
        );
    }
    let a = flight.sim.touchdown().assessment().unwrap();
    assert_eq!(a.outcome, Outcome::StationKeeping, "{burns:#?}");
    assert!(flight.get().elapsed() < APOLLO11_RENDEZVOUS.deadline);
    let csi = burn(burns, "CSI");
    assert!((csi.total - 51.5).abs() < 5.0, "{csi:?}");
    let cdh = burn(burns, "CDH");
    assert!((cdh.total - 19.9).abs() < 8.0, "{cdh:?}");
    let tpi = burn(burns, "TPI");
    assert!((tpi.total - 25.1).abs() < 6.0, "{tpi:?}");
    // A midcourse below 0.1 ft/s is not flown.
    for mcc in burns.iter().filter(|b| b.name.starts_with("MCC")) {
        assert!(mcc.total < 5.0, "{mcc:?}");
    }
    // The debrief: station-keeping with every burn within, the RCS charted.
    let d = Debrief::of(flight);
    assert_eq!(d.target, "Columbia");
    assert!(d.distance < 200.0 * 0.3048, "{}", d.distance);
    assert!(d.fuel > 10.0 && d.fuel < 100.0, "{}", d.fuel);
    assert!(d.score.unwrap() >= 88, "{:?}", d.score);
    let trace = flight.trace();
    assert!(trace.first().unwrap().altitude / 6076.1 > 150.0);
    // Columbia stayed on its orbit.
    let (apo, peri) = apollosim_sim::rendezvous::apsides(flight.sim.target().unwrap());
    assert!((apo - 62.4).abs() < 0.1 && (peri - 56.6).abs() < 0.1);
}

#[test]
fn the_simplified_computer_brings_eagle_to_station_keeping() {
    let flight = fly(ComputerChoice::Simplified);
    check(&flight);
}

#[test]
fn luminary099_brings_eagle_to_station_keeping() {
    let flight = fly(ComputerChoice::Luminary099);
    check(&flight);
}
