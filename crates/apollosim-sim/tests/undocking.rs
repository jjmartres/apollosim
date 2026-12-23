//! Undocking and DOI (APS-123): the scripted crew jumps to the DOI PAD, loads it in P30, jumps to
//! fifteen minutes before TIG, flies DOI in P40 (PRO at V50N18 and V99, the throttle raised to
//! 40% fifteen seconds after ignition as Apollo 11's crew did), trims the residuals at V16N85,
//! then jumps to the AOS and to the end. Each computer ends in the descent orbit of the
//! mission report, on phase 05's start [SRC-08 table 7-V, SRC-48].

mod common;

use std::time::Duration;

use apollosim_agc::dsky::{Display, Key};
use apollosim_agc::io::Translation;
use apollosim_sim::{
    doi,
    scenario::{ComputerChoice, Flight, FlightPhase, Options},
    touchdown::Outcome,
};

const NM: f64 = 1852.0;

/// One key every this many steps.
const KEY_EVERY: u64 = 15;
/// The least time between two PRO presses, steps.
const PRO_EVERY: u64 = 100;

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

/// A signed five-digit register entry of `v` (already in display units).
fn entry(v: i64) -> String {
    let sign = if v < 0 { '-' } else { '+' };
    format!("{sign}{:05}", v.unsigned_abs())
}

#[derive(Default, PartialEq, Clone, Copy, Debug)]
enum Plan {
    #[default]
    ToPad,
    P30,
    ToTig,
    P40,
    Burn,
    Trim,
    Coast,
}

/// The scripted crew.
#[derive(Default)]
struct Crew {
    plan: Plan,
    queue: Vec<Key>,
    last_pro: u64,
    lit: Option<Duration>,
    pulse: [(i8, u64); 3],
    last_read: u64,
    last_vg: [String; 3],
    turned: bool,
    hints: common::Hints,
}

impl Crew {
    fn act(&mut self, flight: &mut Flight, step: u64) {
        self.hints.see(&flight.situation());
        let now = flight.get().elapsed();
        let d = *flight.display();
        let (verb, noun) = (d.verb.text(), d.noun.text());
        // The throttle: 10% for fifteen seconds, then 40% by hand; back at the cutoff.
        let firing = flight.sim.model().inner().inner().0.is_on();
        if firing && self.lit.is_none() {
            self.lit = Some(now);
        }
        let throttle = match self.lit {
            Some(lit) if firing && now >= lit + Duration::from_secs(15) => doi::HIGH_THROTTLE,
            _ => 0.0,
        };
        if throttle > flight.crew_mut().throttle {
            self.hints.expect(&flight.situation(), "]");
        }
        flight.crew_mut().throttle = throttle;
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
        if self.plan == Plan::Trim {
            self.trim(flight, step);
            return;
        }
        if !step.is_multiple_of(KEY_EVERY) {
            return;
        }
        if !self.queue.is_empty() {
            flight.key(self.queue.remove(0).input());
            return;
        }
        let program = flight.program();
        match self.plan {
            Plan::ToPad => {
                if flight.undocking().and_then(|g| g.pad).is_some() {
                    self.plan = Plan::P30;
                    self.hints.expect(&flight.situation(), "V37E30E");
                    self.queue = keys("V37E30E");
                } else {
                    self.hints.expect(&flight.situation(), "j ");
                    assert!(flight.jump(), "jump to the PAD at {now:?}");
                }
            }
            Plan::P30 => {
                let pad = flight.undocking().and_then(|g| g.pad).unwrap();
                if program == 0 && !d.flashing && step > self.last_pro + PRO_EVERY {
                    self.plan = Plan::ToTig;
                    return;
                }
                if !d.flashing || step < self.last_pro + PRO_EVERY {
                    return;
                }
                if verb == "37" {
                    // P30's end: back to P00.
                    self.last_pro = step;
                    self.hints.expect(&flight.situation(), "00E");
                    self.queue = keys("00E");
                    return;
                }
                let want: Option<[String; 3]> = match (verb.as_str(), noun.as_str()) {
                    ("06", "33") => {
                        let cs = (doi::TIG.as_millis() / 10) as i64;
                        Some([entry(cs / 360_000), entry(cs / 6000 % 60), entry(cs % 6000)])
                    }
                    ("06", "81") => {
                        let dv = pad.dv_ft().map(|v| (v * 10.0).round() as i64);
                        Some(dv.map(entry))
                    }
                    _ => None,
                };
                match want {
                    Some(words) if (0..3).any(|k| d.r[k].text() != words[k]) => {
                        self.hints
                            .expect(&flight.situation(), &format!("V25E {}E", words.join("E ")));
                        self.queue = keys(&format!("V25E{}E", words.join("E")));
                    }
                    _ => {
                        self.last_pro = step;
                        self.hints.expect(&flight.situation(), "p (PRO)");
                        flight.key(Key::Pro.input());
                    }
                }
            }
            Plan::ToTig => {
                if now >= doi::TIG - Duration::from_secs(15 * 60) {
                    self.plan = Plan::P40;
                    self.hints.expect(&flight.situation(), "V37E40E");
                    self.queue = keys("V37E40E");
                } else {
                    self.hints.expect(&flight.situation(), "j first");
                    assert!(flight.jump(), "jump to TIG at {now:?}");
                }
            }
            Plan::P40 => {
                // R60: PRO to turn; once a steady V06N18 has shown the turn, ENTER at the
                // next V50N18.
                if !d.flashing && verb == "06" && noun == "18" && self.last_pro > 0 {
                    self.turned = true;
                }
                if firing {
                    self.plan = Plan::Burn;
                } else if d.flashing && step >= self.last_pro + PRO_EVERY {
                    let key = match (verb.as_str(), noun.as_str()) {
                        ("50", "18") if self.turned => Some(Key::Entr),
                        ("50", "18") | ("99", _) => Some(Key::Pro),
                        _ => None,
                    };
                    if let Some(key) = key {
                        self.last_pro = step;
                        let said = if key == Key::Entr {
                            "⏎ (ENTR)"
                        } else {
                            "p (PRO)"
                        };
                        self.hints.expect(&flight.situation(), said);
                        flight.key(key.input());
                    }
                }
            }
            Plan::Burn => {
                if !firing && verb == "16" && noun == "85" {
                    self.plan = Plan::Trim;
                }
            }
            Plan::Trim => {}
            Plan::Coast => {
                if outcome(flight).is_none() && flight.jump_target().is_some() {
                    self.hints.expect(&flight.situation(), "j ");
                    flight.jump();
                }
            }
        }
    }

    /// Nulls N85 with translation pulses sized on its reading; PRO once all is below 0.2 ft/s.
    fn trim(&mut self, flight: &mut Flight, step: u64) {
        let d = *flight.display();
        if d.verb.text() != "16" || d.noun.text() != "85" {
            return;
        }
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
            self.hints.expect(&flight.situation(), "p (PRO)");
            self.pulse = [(0, 0); 3];
            flight.crew_mut().thc = Translation::default();
            flight.key(Key::Pro.input());
            self.plan = Plan::Coast;
            return;
        }
        self.last_read = step;
        // Lighter with the descent stage: about 1 ft/s² along X with four jets, half along Y, Z.
        for (axis, v) in vg.iter().enumerate() {
            if v.abs() > 0.2 {
                let accel = if axis == 0 { 1.0 } else { 0.5 };
                let steps = ((v.abs() / accel * 0.8 / 0.02) as u64).clamp(1, 100);
                self.pulse[axis] = (v.signum() as i8, step + steps);
            }
        }
    }
}

fn outcome(flight: &Flight) -> Option<Outcome> {
    flight.sim.touchdown().assessment().map(|a| a.outcome)
}

fn fly(computer: ComputerChoice) -> (Flight, usize) {
    let mut flight = Flight::new(Options {
        phase: FlightPhase::Undocking,
        computer,
        ..Options::default()
    });
    assert_eq!(flight.get().elapsed(), doi::START);
    let mut crew = Crew::default();
    let mut step = 0;
    while outcome(&flight).is_none() && flight.get().elapsed() < doi::END + Duration::from_secs(5) {
        let plan = crew.plan;
        crew.act(&mut flight, step);
        if std::env::var_os("TRACE").is_some()
            && matches!(crew.plan, Plan::P30 | Plan::P40)
            && step % 100 == 0
        {
            let d = flight.display();
            eprintln!(
                "  {} P{:02} V{}N{} {:?} fl={} q={}",
                flight.get(),
                flight.program(),
                d.verb.text(),
                d.noun.text(),
                d.r.map(|r| r.text()),
                d.flashing,
                crew.queue.len()
            );
        }
        if crew.plan != plan && std::env::var_os("TRACE").is_some() {
            eprintln!(
                "step {step} {:?} -> {:?} at {}",
                plan,
                crew.plan,
                flight.get()
            );
        }
        flight.step();
        step += 1;
    }
    (flight, crew.hints.checked)
}

fn check((flight, checked): &(Flight, usize)) {
    assert!(*checked >= 10, "{checked} hints checked");
    assert_eq!(outcome(flight), Some(Outcome::DescentOrbit));
    let ground = flight.undocking().unwrap();
    let burn = ground.burn.expect("DOI flown");
    let (ha, hp) = (burn.orbit.0 / NM, burn.orbit.1 / NM);
    // The PAD's 57.2 × 8.5 n.mi. (table 7-V's PDI row 58.5 × 7.8).
    assert!(
        (ha - 57.2).abs() < 5.0 && (hp - 8.5).abs() < 2.0,
        "{ha} × {hp}"
    );
    assert!(
        (burn.duration - doi::FLOWN.1).abs() < 5.0,
        "{}",
        burn.duration
    );
    assert!((burn.total - doi::FLOWN.0).abs() < 3.0, "{}", burn.total);
    let (dr, dv) = ground.end_miss.unwrap();
    assert!(dr < 2_000.0 && dv < 2.0, "{dr} m, {dv} m/s");
}

#[test]
fn the_simplified_computer_flies_doi_to_the_descent_orbit() {
    check(&fly(ComputerChoice::Simplified));
}

#[test]
fn luminary099_flies_doi_to_the_descent_orbit() {
    check(&fly(ComputerChoice::Luminary099));
}
