//! Translunar injection and the midcourse corrections (APS-104): the S-IVB flies TLI while the
//! crew watches V16N62; the scripted crew jumps to each burn, loads the ground's PAD in P30 and
//! flies it in P40, then jumps to the time of lunar orbit insertion. Each computer must arrive
//! on course, its burns within 2 ft/s of their PADs [SRC-08 table 7-III; SRC-41].

use std::time::Duration;

use apollosim_agc::dsky::{Display, Key};
use apollosim_sim::{
    cruise::{Cruise, flight::Outcome, ground::Pad, world},
    earth::{self, NM},
    scenario::{ComputerChoice, FlightPhase, Options},
};

const FT: f64 = 0.3048;
/// One key every this many steps.
const KEY_EVERY: u64 = 15;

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
            'R' => Key::Rset,
            d => Key::Digit(d.to_digit(10).unwrap() as u8),
        })
        .collect()
}

/// A signed register entry of tenths, `+00123`.
fn tenths(v: f64) -> String {
    let t = (v * 10.0).round() as i64;
    format!("{}{:05}", if t < 0 { '-' } else { '+' }, t.abs())
}

/// The crew: keys queued, one every [`KEY_EVERY`] steps.
struct Crew {
    queue: Vec<Key>,
    wait: u64,
}

impl Crew {
    fn new() -> Self {
        Crew {
            queue: Vec::new(),
            wait: 0,
        }
    }

    fn push(&mut self, sequence: &str) {
        self.queue.extend(keys(sequence));
    }

    fn idle(&self) -> bool {
        self.queue.is_empty()
    }

    fn step(&mut self, cruise: &mut Cruise) {
        if self.wait > 0 {
            self.wait -= 1;
        } else if !self.queue.is_empty() {
            let key = self.queue.remove(0);
            cruise.key(key.input());
            self.wait = KEY_EVERY;
        }
        cruise.step();
    }

    /// Steps until `done`, at most `limit` steps; panics past the limit.
    fn until(&mut self, cruise: &mut Cruise, limit: u64, done: impl Fn(&Cruise) -> bool) {
        for _ in 0..limit {
            if done(cruise) && self.idle() {
                return;
            }
            self.step(cruise);
        }
        panic!(
            "not done by {} (display {:?})",
            cruise.get(),
            shown(cruise.display())
        );
    }
}

fn shown(d: &Display) -> (String, String, bool) {
    (d.verb.text(), d.noun.text(), d.flashing)
}

fn flashing(cruise: &Cruise, verb: &str, noun: &str) -> bool {
    let (v, n, f) = shown(cruise.display());
    f && v == verb && n == noun
}

/// Flies one burn from its PAD: P30, then P40.
fn fly(crew: &mut Crew, cruise: &mut Cruise, pad: &Pad) {
    let tig = pad.plan.tig.as_secs_f64();
    let (h, m, s) = (
        (tig / 3600.0).floor(),
        (tig / 60.0).floor() % 60.0,
        tig % 60.0,
    );
    let dv = pad.dv_ft();
    crew.push("V37E30E");
    crew.until(cruise, 2_000, |c| flashing(c, "06", "33"));
    crew.push(&format!(
        "V25E+{:05}E+{:05}E+{:05}EP",
        h as i64,
        m as i64,
        (s * 100.0).round() as i64
    ));
    crew.until(cruise, 2_000, |c| flashing(c, "06", "81"));
    crew.push(&format!(
        "V25E{}E{}E{}EP",
        tenths(dv[0]),
        tenths(dv[1]),
        tenths(dv[2])
    ));
    crew.until(cruise, 2_000, |c| flashing(c, "06", "42"));
    crew.push("P");
    crew.until(cruise, 2_000, |c| c.program() == 0);
    crew.push("V37E40E");
    crew.until(cruise, 2_000, |c| flashing(c, "50", "18"));
    crew.push("P");
    crew.until(cruise, 60_000, |c| flashing(c, "99", "40"));
    crew.push("P");
    crew.until(cruise, 60_000, |c| flashing(c, "16", "40"));
    crew.push("P");
    crew.until(cruise, 2_000, |c| flashing(c, "16", "85"));
    crew.push("P");
    crew.until(cruise, 2_000, |c| c.program() == 0);
}

fn fly_cruise(computer: ComputerChoice) -> Cruise {
    let mut cruise = Cruise::new(Options {
        phase: FlightPhase::Translunar,
        computer,
        ..Options::default()
    });
    let mut crew = Crew::new();
    crew.push("V16N62E");
    // TLI: watched.
    crew.until(&mut cruise, 60_000, |c| c.world.docked());
    let (h, gamma, v) = earth::flight(cruise.world.state.position, cruise.world.state.velocity);
    println!(
        "TLI cutoff {} h {:.1} nm, {:.2}°, {:.1} ft/s",
        cruise.get(),
        h / NM,
        gamma.to_degrees(),
        v / FT
    );
    assert!((h / NM - 173.3).abs() < 2.0 && (gamma.to_degrees() - 6.91).abs() < 0.5);
    assert!((v / FT - 35_567.0).abs() < 30.0);
    let vi: i64 = cruise.display().r[0].text().trim().parse().unwrap_or(0);
    assert!((vi as f64 - v / FT).abs() < 30.0, "N62 VI {vi}");
    crew.push("V34E");
    for (k, _) in apollosim_sim::cruise::ground::PLANS.iter().enumerate() {
        crew.until(&mut cruise, 1_000, |c| c.jump_target().is_some());
        assert!(cruise.jump());
        crew.until(&mut cruise, 100, |c| c.pads().len() > k);
        let pad = cruise.pads()[k];
        println!(
            "PAD {} {:?} dvt {:.1}",
            pad.plan.name,
            pad.dv_ft(),
            pad.dvt()
        );
        fly(&mut crew, &mut cruise, &pad);
        let burn = *cruise.burns().last().unwrap();
        println!(
            "burn {} at {} dv {:.2} ft/s in {:.2} s",
            burn.name,
            burn.ignition,
            burn.dv / FT,
            burn.duration
        );
        assert_eq!(burn.name, pad.plan.name);
        assert!((burn.dv / FT - pad.dvt()).abs() < 2.0, "{}", burn.dv / FT);
        let late = burn.ignition.elapsed().as_secs_f64() - pad.plan.tig.as_secs_f64();
        assert!(late.abs() < 1.0, "{late}");
    }
    crew.until(&mut cruise, 1_000, |c| c.jump_target() == Some(world::END));
    assert!(cruise.jump());
    crew.until(&mut cruise, 100, |c| c.outcome().is_some());
    cruise
}

fn check(cruise: &Cruise) {
    let outcome = cruise.outcome().unwrap();
    println!("outcome {outcome:?}");
    match outcome {
        Outcome::OnCourse { pericynthion, at } => {
            let nm = pericynthion / NM;
            assert!((50.0..=75.0).contains(&nm), "{nm}");
            assert!(at > world::END && at < world::END + Duration::from_secs(3 * 3600));
        }
        o => panic!("{o:?}"),
    }
    assert_eq!(cruise.burns().len(), 3);
    assert_eq!(cruise.burns()[0].name, "TLI");
}

#[test]
fn the_simplified_cmc_flies_to_the_moon() {
    let cruise = fly_cruise(ComputerChoice::Simplified);
    check(&cruise);
}
