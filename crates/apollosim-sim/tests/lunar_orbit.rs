//! Lunar orbit insertion (APS-122): the scripted crew loads the LOI-1 PAD in P30 and flies it
//! in P40 behind the Moon, jumps to the LOI-2 PAD, flies it, then jumps to the AOS. Each
//! computer must reach SRC-08 table 7-V's orbits, 169.7 × 60.0 then 66.1 × 54.5 n.mi., within
//! 5 n.mi., the firing times within 15 s and 3 s of 357.5 s and 16.8 s.

mod common;

use apollosim_agc::dsky::{Display, Key};
use apollosim_sim::{
    cruise::{Cruise, flight::Outcome, ground::Pad, lunar},
    earth::NM,
    events::EventKind,
    scenario::{ComputerChoice, FlightPhase, Options},
};

/// One key every this many steps.
const KEY_EVERY: u64 = 15;

const FT: f64 = 0.3048;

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
    hints: common::Hints,
}

impl Crew {
    fn new() -> Self {
        Crew {
            queue: Vec::new(),
            wait: 0,
            hints: common::Hints::default(),
        }
    }

    fn push(&mut self, sequence: &str) {
        self.queue.extend(keys(sequence));
    }

    fn idle(&self) -> bool {
        self.queue.is_empty()
    }

    /// The crew is about to key `what`: the hint must say it.
    fn expect(&mut self, cruise: &Cruise, what: &str) {
        self.hints.expect(&cruise.situation(), what);
    }

    fn step(&mut self, cruise: &mut Cruise) {
        self.hints.see(&cruise.situation());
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

/// A `V25E…E…E…EP` load as the hint writes it: `V25E +00004E +00040E +00100E`.
fn said(load: &str) -> String {
    let words: Vec<&str> = load["V25E".len()..load.len() - 1]
        .split('E')
        .filter(|w| !w.is_empty())
        .collect();
    format!("V25E {}E", words.join("E "))
}

fn shown(d: &Display) -> (String, String, bool) {
    (d.verb.text(), d.noun.text(), d.flashing)
}

/// Flies one burn from its PAD: P30, then P40, answering what the DSKY asks as the crew did
/// [SRC-41]: the TIG on N33 and the ΔV on N81, PRO on N42 (and N45 on Comanche055); then PRO on
/// V50N18 for the maneuver to the burn attitude (ENTR when it asks again, on Comanche055: R60
/// done), PRO on V50N25 (the gimbal test option), on V99N40 at TIG − 5 s, on V16N40 and
/// V16N85 after cutoff.
fn fly(crew: &mut Crew, cruise: &mut Cruise, pad: &Pad) {
    let tig = pad.plan.tig.as_secs_f64();
    let (h, m, s) = (
        (tig / 3600.0).floor(),
        (tig / 60.0).floor() % 60.0,
        tig % 60.0,
    );
    let dv = pad.dv_ft();
    let n33 = format!(
        "V25E+{:05}E+{:05}E+{:05}EP",
        h as i64,
        m as i64,
        (s * 100.0).round() as i64
    );
    let n81 = format!(
        "V25E{}E{}E{}EP",
        tenths(dv[0]),
        tenths(dv[1]),
        tenths(dv[2])
    );
    let burns = cruise.burns().len();
    let mut answered: Vec<(String, String)> = Vec::new();
    let mut p40 = false;
    let mut since_p30: Option<u64> = None;
    let mut after_burn = 0;
    crew.expect(cruise, "V37E30E");
    crew.push("V37E30E");
    let mut seen = (String::new(), String::new(), false);
    let mut last_answer: Option<(String, String)> = None;
    // Steps the display has stood as it is: the crew reads it a second before answering.
    let mut standing = 0;
    for _ in 0..120_000 {
        crew.step(cruise);
        let mut now = shown(cruise.display());
        // The flashing comes and goes: what stands is the verb and the noun.
        now.2 = false;
        if now == seen {
            standing += 1;
        } else {
            if last_answer.as_ref() != Some(&(now.0.clone(), now.1.clone())) {
                last_answer = None;
            }
            seen = now;
            standing = 0;
        }
        // Once answered, a request is answered again only after the display has moved on.
        let fresh =
            standing >= 10 && last_answer.as_ref() != Some(&(seen.0.clone(), seen.1.clone()));
        if !crew.idle() {
            continue;
        }
        if cruise.burns().len() > burns {
            after_burn += 1;
            let d = cruise.display();
            if cruise.program() == 0 || (after_burn > 500 && !d.flashing) || d.verb.text() == "37" {
                return;
            }
        }
        if let Some(at) = since_p30.as_mut() {
            *at += 1;
        }
        let d = cruise.display();
        let (v, n, f) = shown(d);
        let first = !answered.contains(&(v.clone(), n.clone()));
        if f {
            if !fresh {
                continue;
            }
            match (v.as_str(), n.as_str()) {
                ("06", "33") if first => {
                    crew.expect(cruise, &said(&n33));
                    crew.push(&n33);
                }
                ("06", "81") if first => {
                    crew.expect(cruise, &said(&n81));
                    crew.push(&n81);
                }
                ("06", "42") | ("16", "45") => {
                    crew.expect(cruise, "p (PRO)");
                    crew.push("P");
                    since_p30 = Some(0);
                }
                ("50", "18") if first => {
                    crew.expect(cruise, "p (PRO)");
                    crew.push("P");
                }
                ("50", "18") => {
                    crew.expect(cruise, "⏎ (ENTR)");
                    crew.push("E");
                }
                ("50", "25") | ("99", "40") | ("16", "40") | ("16", "85") => {
                    crew.expect(cruise, "p (PRO)");
                    crew.push("P");
                }
                // Comanche055 asks for the next program at the end of P30.
                ("37", _) if !p40 && since_p30.is_some() => {
                    crew.expect(cruise, "40E");
                    crew.push("V37E40E");
                    p40 = true;
                }
                _ => {}
            }
            answered.push((v.clone(), n.clone()));
            last_answer = Some((v, n));
            continue;
        }
        // P30 done: no more questions for a while, then P40.
        if !p40 && since_p30.is_some_and(|at| at > 150) {
            crew.expect(cruise, "V37E40E");
            crew.push("V37E40E");
            p40 = true;
        }
    }
    panic!(
        "burn not flown by {} ({:?})",
        cruise.get(),
        shown(cruise.display())
    );
}

fn fly_loi(computer: ComputerChoice) -> Cruise {
    let mut cruise = Cruise::new(Options {
        phase: FlightPhase::LunarOrbit,
        computer,
        ..Options::default()
    });
    let mut crew = Crew::new();
    assert_eq!(cruise.get().elapsed(), lunar::START);
    assert_eq!(cruise.jump_target(), None, "no jump before LOI-1");
    crew.until(&mut cruise, 100, |c| !c.pads().is_empty());
    for (k, plan) in lunar::PLANS.iter().enumerate() {
        if k == 1 {
            crew.until(&mut cruise, 1_000, |c| {
                c.jump_target() == Some(plan.read_up)
            });
            assert!(cruise.jump());
            crew.until(&mut cruise, 100, |c| c.pads().len() > k);
            crew.until(&mut cruise, 1_000, |c| c.jump_target().is_some());
            assert!(cruise.jump());
        }
        let pad = cruise.pads()[k];
        assert_eq!(pad.plan.name, plan.name);
        println!(
            "PAD {} {:?} dvt {:.1} burn {:.1} s orbit {:?}",
            pad.plan.name,
            pad.dv_ft(),
            pad.dvt(),
            pad.burn_time,
            pad.orbit.map(|(a, p)| (a / NM, p / NM))
        );
        fly(&mut crew, &mut cruise, &pad);
        let burn = *cruise.burns().last().unwrap();
        let (apo, peri) = *cruise.orbits().last().unwrap();
        println!(
            "burn {} at {} dv {:.1} ft/s in {:.1} s: {:.1} x {:.1} n.mi.",
            burn.name,
            burn.ignition,
            burn.dv / FT,
            burn.duration,
            apo / NM,
            peri / NM
        );
        assert_eq!(burn.name, plan.name);
        let (want_apo, want_peri) = plan.orbit.unwrap();
        assert!((apo / NM - want_apo).abs() < 5.0, "{}", apo / NM);
        assert!((peri / NM - want_peri).abs() < 5.0, "{}", peri / NM);
        let tolerance = if k == 0 { 15.0 } else { 3.0 };
        assert!(
            (burn.duration - plan.flown.1).abs() < tolerance,
            "{}",
            burn.duration
        );
        let late = burn.ignition.elapsed().as_secs_f64() - plan.tig.as_secs_f64();
        assert!(late.abs() < 1.0, "{late}");
    }
    crew.until(&mut cruise, 1_000, |c| c.jump_target() == Some(lunar::AOS2));
    assert!(cruise.jump());
    crew.until(&mut cruise, 20_000, |c| c.outcome().is_some());
    crew.hints.nonempty();
    cruise
}

fn check(cruise: &Cruise) {
    let outcome = cruise.outcome().unwrap();
    println!("outcome {outcome:?} score {:?}", cruise.score());
    match outcome {
        Outcome::LunarOrbit { apolune, perilune } => {
            assert!((apolune / NM - 66.1).abs() < 5.0, "{}", apolune / NM);
            assert!((perilune / NM - 54.5).abs() < 5.0, "{}", perilune / NM);
        }
        o => panic!("{o:?}"),
    }
    assert!(cruise.score().unwrap() >= 90);
    let signals: Vec<bool> = cruise
        .events
        .events()
        .filter_map(|e| match e.kind {
            EventKind::Signal(s) => Some(s),
            _ => None,
        })
        .collect();
    assert_eq!(signals, [false, true, false, true]);
}

#[test]
fn the_simplified_cmc_brakes_into_lunar_orbit() {
    let cruise = fly_loi(ComputerChoice::Simplified);
    check(&cruise);
}

#[test]
fn comanche055_brakes_into_lunar_orbit() {
    let cruise = fly_loi(ComputerChoice::Luminary099);
    assert!(cruise.comanche().is_some());
    check(&cruise);
}
