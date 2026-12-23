//! The lunar surface (APS-124): the scripted crew flies Apollo 11's three surface alignments in
//! P57 through the AOT, jumping over the stay between them: the two-star alignment to the
//! REFSMMAT (option 3, technique 2, Rigel and Navi when in the field), the drift check after the
//! rest (option 3, technique 3, gravity and Capella), the lift-off alignment to the landing site
//! at TIG (option 4, technique 3). For each star it turns the telescope to the star's detent,
//! sets the cursor and the spiral on the star coarse then fine, marks, and loads the counters
//! into V06N79. Each computer ends ready for lift-off [SRC-49].

mod common;

use std::time::Duration;

use apollosim_agc::dsky::{Display, Key};
use apollosim_sim::{
    scenario::{AotAct, ComputerChoice, Flight, FlightPhase, Options},
    surface,
    touchdown::Outcome,
};

/// One key every this many steps.
const KEY_EVERY: u64 = 15;
/// The least time between two PRO presses, steps.
const PRO_EVERY: u64 = 60;
/// How long a display holds still before the crew reads it, steps.
const STEADY: u64 = 50;

/// The alignments: option, technique, the stars preferred (catalogue numbers).
const ALIGNMENTS: [(u8, u8, &[u8]); 3] = surface::PLAN;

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

/// A signed five-digit register entry.
fn entry(v: i64) -> String {
    let sign = if v < 0 { '-' } else { '+' };
    format!("{sign}{:05}", v.unsigned_abs())
}

/// The digits a register shows, `None` if blank.
fn digits(d: &Display, k: usize) -> Option<u32> {
    let s: String = d.r[k].text().chars().filter(char::is_ascii_digit).collect();
    s.parse().ok()
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum Aim {
    /// No star chosen.
    #[default]
    None,
    /// The star chosen (number, detent); the telescope turning to it.
    Turning(u8, u8),
    /// Marked; the counters to load.
    Marked,
}

/// The scripted crew.
#[derive(Default)]
struct Crew {
    queue: Vec<Key>,
    last_pro: u64,
    /// Stars used in the alignment under way (number, detent).
    used: Vec<(u8, u8)>,
    aim: Aim,
    /// The display last seen, and since when.
    seen: String,
    since: u64,
    hints: common::Hints,
}

impl Crew {
    fn act(&mut self, flight: &mut Flight, step: u64) {
        self.hints.see(&flight.situation());
        let stay = flight.stay().unwrap();
        let flown = stay.flown();
        let now = flight.get().elapsed();
        let program = flight.program();
        let d = *flight.display();
        let (verb, noun) = (d.verb.text(), d.noun.text());
        if let Aim::Turning(number, detent) = self.aim {
            if verb == "54" && noun == "71" && self.turn(flight, number, detent) {
                self.aim = Aim::Marked;
            }
            return;
        }
        if !step.is_multiple_of(KEY_EVERY) {
            return;
        }
        if !self.queue.is_empty() {
            let k = self.queue.remove(0);
            if std::env::var_os("TRACE").is_some() {
                eprintln!("  key {k:?}");
            }
            flight.key(k.input());
            return;
        }
        if program != 57 {
            if flown >= 3 {
                if flight.jump_target().is_some() {
                    hint(&mut self.hints, &flight.situation(), "j ");
                    flight.jump();
                }
                return;
            }
            if flight.jump_target().is_some() {
                hint(&mut self.hints, &flight.situation(), "j ");
                assert!(flight.jump(), "jump at {now:?}");
                return;
            }
            if program == 0 && !d.flashing {
                hint(&mut self.hints, &flight.situation(), "V37E57E");
                self.queue = keys("V37E57E");
                self.used.clear();
            }
            return;
        }
        // A display read once it holds still: Luminary writes its registers over several steps.
        let seen = format!("{verb}{noun}{}{:?}", d.flashing, d.r.map(|r| r.text()));
        if seen != self.seen {
            self.seen = seen;
            self.since = step;
        }
        if !d.flashing || step < self.last_pro + PRO_EVERY || step < self.since + STEADY {
            return;
        }
        let (option, technique, preferred) = ALIGNMENTS[flown];
        let load = |crew: &mut Crew, flight: &Flight, verb: &str, words: &[String]| {
            let text = format!("V{verb}E{}E", words.join("E"));
            hint(&mut crew.hints, &flight.situation(), &format!("V{verb}E"));
            crew.queue = keys(&text);
        };
        match (verb.as_str(), noun.as_str()) {
            ("04", "06") | ("05", "06") => {
                let want = if verb == "04" { option } else { technique };
                if digits(&d, 1) != Some(u32::from(want)) {
                    load(self, flight, "22", &[format!("{want}")]);
                } else {
                    self.pro(flight, step);
                }
            }
            ("06", "34") => {
                let cs = (surface::TIG.as_millis() / 10) as i64;
                let words = [entry(cs / 360_000), entry(cs / 6000 % 60), entry(cs % 6000)];
                if (0..3).any(|k| d.r[k].text() != words[k]) {
                    load(self, flight, "25", &words);
                } else {
                    self.pro(flight, step);
                }
            }
            ("01", "70") => {
                let (number, detent) = choose(flight, &self.used, preferred);
                self.used.push((number, detent));
                load(self, flight, "21", &[format!("{number:o}")]);
                self.queue.extend([Key::Pro]);
                self.last_pro = step;
            }
            ("01", "71") => {
                let (number, detent) = *self.used.last().unwrap();
                let code = u16::from(detent) * 0o100 + u16::from(number);
                load(self, flight, "21", &[format!("{code:o}")]);
                self.queue.extend([Key::Pro]);
                self.last_pro = step;
            }
            ("54", "71") => {
                // Marked already: the computer has yet to take it.
                if self.aim == Aim::None {
                    let (number, detent) = *self.used.last().unwrap();
                    hint(&mut self.hints, &flight.situation(), "MARK");
                    self.aim = Aim::Turning(number, detent);
                }
            }
            ("06", "79") if self.aim == Aim::Marked => {
                self.aim = Aim::None;
                let aot = flight.aot().unwrap();
                let words = [aot.cursor, aot.spiral].map(|v| entry((v * 100.0).round() as i64));
                load(self, flight, "24", &words);
                self.queue.extend([Key::Pro]);
                self.last_pro = step;
            }
            ("06", "89") => {
                // Apollo 11 rejected P57's landing site at 103:50:20: V34.
                hint(&mut self.hints, &flight.situation(), "V34E");
                self.queue = keys("V34E");
                self.last_pro = step;
            }
            ("37", _) => {
                hint(&mut self.hints, &flight.situation(), "00E");
                self.queue = keys("00E");
                self.last_pro = step;
            }
            // Luminary's AOTMARK passes through V06N71 on its way to V06N79.
            ("06", "71") => {}
            ("50", "25") => {
                // P57POST's checklist 00014: ENTR, done (PRO would align again).
                self.last_pro = step;
                hint(&mut self.hints, &flight.situation(), "⏎ (ENTR)");
                flight.key(Key::Entr.input());
            }
            _ => self.pro(flight, step),
        }
    }

    fn pro(&mut self, flight: &mut Flight, step: u64) {
        self.last_pro = step;
        hint(&mut self.hints, &flight.situation(), "p (PRO)");
        if std::env::var_os("TRACE").is_some() {
            eprintln!("  PRO");
        }
        flight.key(Key::Pro.input());
    }

    /// One hand movement on the AOT toward the star; true once marked.
    fn turn(&mut self, flight: &mut Flight, number: u8, detent: u8) -> bool {
        let aot = *flight.aot().unwrap();
        if aot.detent != detent {
            flight.aot_act(AotAct::Detent);
            return false;
        }
        let Some(star) = flight
            .aot_field()
            .into_iter()
            .find(|s| s.number == Some(number))
        else {
            panic!("star {number} left detent {detent}");
        };
        let (cursor, spiral) = star.reticle;
        let off = |want: f64, have: f64| {
            let d = (want - have).rem_euclid(360.0);
            if d > 180.0 { d - 360.0 } else { d }
        };
        let (dc, ds) = (off(cursor, aot.cursor), off(spiral, aot.spiral));
        let far = dc.abs() >= 1.0 || ds.abs() >= 1.0;
        if far != aot.coarse {
            flight.aot_act(AotAct::Step);
            return false;
        }
        let step = aot.step();
        if dc.abs() >= step / 2.0 {
            flight.aot_act(AotAct::Cursor(dc.signum() as i8));
        } else if ds.abs() >= step / 2.0 {
            flight.aot_act(AotAct::Spiral(ds.signum() as i8));
        } else {
            if std::env::var_os("TRACE").is_some() {
                eprintln!("  MARK X");
            }
            flight.aot_act(AotAct::MarkX);
            return true;
        }
        false
    }
}

fn choose(flight: &Flight, used: &[(u8, u8)], preferred: &[u8]) -> (u8, u8) {
    let get = flight.get().elapsed().as_secs_f64();
    surface::choose(get, flight.sim.state().attitude, used, preferred).expect("a star in the field")
}

/// Checks the hint (APS-115) once the surface hints are in.
const HINTS: bool = true;

fn hint(hints: &mut common::Hints, s: &apollosim_sim::hints::Situation, what: &str) {
    if HINTS {
        hints.expect(s, what);
    }
}

fn outcome(flight: &Flight) -> Option<Outcome> {
    flight.sim.touchdown().assessment().map(|a| a.outcome)
}

fn fly(computer: ComputerChoice) -> (Flight, usize) {
    let mut flight = Flight::new(Options {
        phase: FlightPhase::Surface,
        computer,
        ..Options::default()
    });
    assert_eq!(flight.get().elapsed(), surface::START);
    let mut crew = Crew::default();
    let mut step = 0u64;
    let mut last = String::new();
    while outcome(&flight).is_none()
        && flight.get().elapsed() < surface::END + Duration::from_secs(5)
    {
        crew.act(&mut flight, step);
        if std::env::var_os("TRACE").is_some() {
            let d = flight.display();
            let now = format!(
                "P{:02} V{}N{} {:?} fl={} aim={:?}",
                flight.program(),
                d.verb.text(),
                d.noun.text(),
                d.r.map(|r| r.text()),
                d.flashing,
                crew.aim
            );
            if now != last {
                eprintln!("{} {now}", flight.get());
                last = now;
            }
        }
        flight.step();
        step += 1;
        assert!(step < 2_000_000, "stuck at {}", flight.get());
    }
    (flight, crew.hints.checked)
}

fn check((flight, checked): &(Flight, usize)) {
    let stay = flight.stay().unwrap();
    for a in &stay.alignments {
        eprintln!("{a:?}");
    }
    eprintln!(
        "final {:?}° score {:?}",
        stay.final_misalignment, stay.score
    );
    assert!(!HINTS || *checked >= 20, "{checked} hints checked");
    assert_eq!(outcome(flight), Some(Outcome::ReadyForLiftOff));
    assert_eq!(stay.alignments.len(), 3);
    for (a, (option, technique, _)) in stay.alignments.iter().zip(ALIGNMENTS) {
        assert_eq!((a.option, a.technique), (option, technique), "{a:?}");
        assert!(a.n05.is_some_and(|n05| n05 < 0.1), "{a:?}");
        assert!(a.torqued, "{a:?}");
    }
    // The drift check shows about the drift of 18 hours: some 0.6° to 0.7° per axis.
    let drift = stay.alignments[1].n93.unwrap();
    for (k, expect) in [-0.699, 0.695, -0.628].into_iter().enumerate() {
        assert!((drift[k] - expect).abs() < 0.1, "N93 {drift:?}");
    }
    assert!(stay.final_misalignment.unwrap() < 0.1);
    let debrief = apollosim_sim::debrief::Debrief::of(flight);
    assert_eq!(debrief.outcome, Some(Outcome::ReadyForLiftOff));
    assert!(debrief.score.is_some_and(|s| s >= 90), "{debrief:?}");
    // The recording replays the same stay.
    let replay = Flight::resume(flight.recording());
    assert_eq!(replay.stay(), flight.stay());
    assert_eq!(outcome(&replay), outcome(flight));
}

#[test]
fn the_simplified_computer_aligns_for_lift_off() {
    check(&fly(ComputerChoice::Simplified));
}

#[test]
fn luminary099_aligns_for_lift_off() {
    check(&fly(ComputerChoice::Luminary099));
}
