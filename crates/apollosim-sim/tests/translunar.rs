//! Translunar injection and the midcourse corrections (APS-104): the S-IVB flies TLI while the
//! crew watches V16N62; the scripted crew jumps to each burn, loads the ground's PAD in P30 and
//! flies it in P40, then jumps to the time of lunar orbit insertion. Before MCC-2 it realigns
//! the drifted platform with P52 on Vega and Nunki, marking each star in the sextant (APS-112).
//! Each computer must arrive on course, its burns within 2 ft/s of their PADs [SRC-08 table
//! 7-III; SRC-41], the P52's star angle difference within 0.02° and the platform within 0.02°
//! of the REFSMMAT after it.

mod common;

use std::time::Duration;

use apollosim_agc::{
    dsky::{Display, Key},
    io::{Engine, OpticsMode},
};
use apollosim_sim::{
    cruise::{
        Cruise,
        flight::{Outcome, P52_EVENT},
        ground::{self, Pad},
        world,
    },
    earth::{self, NM},
    math::Vec3,
    optics,
    scenario::{ComputerChoice, FlightPhase, Options},
    state::State,
};

const FT: f64 = 0.3048;
/// The Earth's gravitational parameter, m³/s².
const MU_EARTH: f64 = 3.986_004_418e14;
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
/// Returns the cosine of the angle between the ΔV flown and the PAD's.
fn fly(crew: &mut Crew, cruise: &mut Cruise, pad: &Pad) -> f64 {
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
    let mut ignition: Option<(State, f64)> = None;
    let mut aim = None;
    for _ in 0..120_000 {
        crew.step(cruise);
        // The ΔV of the burn, from ignition to cutoff, gravity taken out.
        let on = cruise.world.commands.engine == Engine::On;
        let t = cruise.get().elapsed().as_secs_f64();
        match (ignition, on) {
            (None, true) => ignition = Some((cruise.world.state, t)),
            (Some((s0, t0)), false) if aim.is_none() => {
                let r = s0.position;
                let g = r * (-MU_EARTH / r.norm().powi(3));
                let flown = cruise.world.state.velocity - s0.velocity - g * (t - t0);
                let want = ground::inertial(&s0, pad.dv);
                aim = Some(flown.dot(want) / (flown.norm() * want.norm()));
            }
            _ => {}
        }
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
                return aim.expect("the burn's ΔV");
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

/// The star's true direction in body axes.
fn star_in_body(cruise: &Cruise, code: u8) -> Vec3 {
    let [x, y, z] = apollosim_agc::simplified::p52::CATALOGUE[usize::from(code) - 1];
    cruise
        .world
        .state
        .attitude
        .conjugate()
        .rotate(Vec3::new(x, y, z))
}

/// Centres the star `code` in the sextant with the optics hand controller (fast, then slow)
/// and marks it once the line of sight is within 0.002° on each axis.
fn centre_and_mark(cruise: &mut Cruise, code: u8) {
    for _ in 0..60_000 {
        let [s, t] = optics::angles_to(star_in_body(cruise, code)).expect("star in reach");
        let o = cruise.world.optics;
        let pi = std::f64::consts::PI;
        let ds = ((s - o.shaft + pi).rem_euclid(2.0 * pi) - pi) * o.trunnion.sin();
        let dt = t - o.trunnion;
        let tight = 0.002f64.to_radians();
        let mut c = cruise.optics_controls();
        c.fast = ds.abs().max(dt.abs()) > 0.3f64.to_radians();
        let axis = |e: f64| {
            if e > tight {
                1
            } else if e < -tight {
                -1
            } else {
                0
            }
        };
        c.hand = [axis(ds), axis(dt)];
        cruise.set_optics(c);
        if c.hand == [0, 0] {
            cruise.mark(false);
            cruise.step();
            return;
        }
        cruise.step();
    }
    panic!("star {code} not centred");
}

/// P52 option 3 on Vega (code 36) and Nunki (37), as the crew flew it at 24:10 [SRC-41]:
/// V37E52E; option 3 on V04N06; ENTR on V50N25 00015 for the crew's own stars; each star's
/// code on V01N70, the auto optics at CMC, then MANUAL to centre and mark it; PRO on V50N25
/// 00016 and V01N71; PRO on V06N05 and V06N93; ENTR on V50N25 00014.
fn align(crew: &mut Crew, cruise: &mut Cruise) {
    let stars = [("36", 30u8), ("37", 31u8)];
    let mut star = 0;
    crew.expect(cruise, "V37E52E");
    crew.push("V37E52E");
    let mut seen = None;
    let mut standing = 0;
    let mut last_answer: Option<(String, String, String, String)> = None;
    for _ in 0..200_000 {
        crew.step(cruise);
        // The crew reads a display once it stands, registers filled in.
        let (v, n, _) = shown(cruise.display());
        let now = Some((v, n, cruise.display().r.map(|r| r.text())));
        let r1 = cruise.display().r[0].text();
        if now == seen {
            standing += 1;
        } else {
            seen = now;
            standing = 0;
        }
        // The auto optics: once the star is in the sextant's field, MANUAL.
        let code = stars[star.min(1)];
        if shown(cruise.display()) == ("06".into(), "92".into(), false)
            && cruise.world.optics.mode == OpticsMode::Cmc
            && cruise
                .world
                .optics
                .line_of_sight()
                .dot(star_in_body(cruise, code.1))
                > (optics::SEXTANT_FIELD / 2.0).cos()
        {
            let mut c = cruise.optics_controls();
            c.mode = OpticsMode::Manual;
            cruise.set_optics(c);
        }
        if !crew.idle() || standing < 10 {
            continue;
        }
        let (v, n, flashing) = shown(cruise.display());
        let key = (
            v.clone(),
            n.clone(),
            r1.clone(),
            cruise.display().r[1].text(),
        );
        if last_answer.as_ref() == Some(&key) && v != "51" {
            continue;
        }
        match (v.as_str(), n.as_str(), flashing) {
            ("04", "06", true) if !cruise.display().r[1].text().trim().is_empty() => {
                let option = cruise.display().r[1].text();
                let keys = if option.trim() == "00003" {
                    "P"
                } else {
                    "V22E3E"
                };
                crew.expect(cruise, if keys == "P" { "p (PRO)" } else { keys });
                crew.push(keys);
            }
            ("50", "25", true) => match r1.trim() {
                "00015" => {
                    crew.expect(cruise, "⏎ (ENTR)");
                    crew.push("E");
                }
                "00016" => {
                    crew.expect(cruise, "p (PRO)");
                    crew.push("P");
                }
                "00014" => {
                    crew.expect(cruise, "⏎ (ENTR)");
                    crew.push("E");
                    // P52 ends: the simplified CMC goes to P00, Comanche asks for a program
                    // (flashing V37), left for the next burn's.
                    crew.until(cruise, 1_000, |c| {
                        c.program() == 0 || shown(c.display()) == ("37".into(), "  ".into(), true)
                    });
                    return;
                }
                _ => {}
            },
            ("01", "70", true) => {
                if r1.trim() == format!("000{}", code.0) {
                    crew.expect(cruise, "y (optics CMC)");
                    let mut c = cruise.optics_controls();
                    c.mode = OpticsMode::Cmc;
                    cruise.set_optics(c);
                    crew.push("P");
                } else {
                    crew.expect(cruise, &format!("V21E{}E", code.0));
                    crew.push(&format!("V21E{}E", code.0));
                }
            }
            ("51", _, true) => {
                crew.expect(cruise, "M (MARK)");
                centre_and_mark(cruise, code.1);
            }
            ("01", "71", true) => {
                crew.expect(cruise, "p (PRO)");
                crew.push("P");
                star += 1;
            }
            ("06", "05", true) | ("06", "93", true) => {
                crew.expect(cruise, "p (PRO)");
                crew.push("P");
            }
            _ => continue,
        }
        last_answer = Some(key);
    }
    panic!(
        "P52 not done by {} ({:?} {:?})",
        cruise.get(),
        shown(cruise.display()),
        cruise.display().r.map(|r| r.text())
    );
}

fn fly_cruise(computer: ComputerChoice) -> Cruise {
    let mut cruise = Cruise::new(Options {
        phase: FlightPhase::Translunar,
        computer,
        ..Options::default()
    });
    let mut crew = Crew::new();
    crew.expect(&cruise, "V16N62E");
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
    if computer == ComputerChoice::Simplified {
        let vi: i64 = cruise.display().r[0].text().trim().parse().unwrap_or(0);
        assert!((vi as f64 - v / FT).abs() < 30.0, "N62 VI {vi}");
    }
    crew.push("V34E");
    for (k, _) in apollosim_sim::cruise::ground::PLANS.iter().enumerate() {
        if k == 1 {
            // The P52 before MCC-2.
            crew.until(&mut cruise, 1_000, |c| c.jump_target() == Some(P52_EVENT));
            assert!(cruise.jump());
            crew.until(&mut cruise, 100, |c| c.get().elapsed() > P52_EVENT);
            align(&mut crew, &mut cruise);
            let a = cruise.alignment();
            println!("P52 {a:?} at {}", cruise.get());
            assert_eq!(a.stars, [Some(36), Some(37)]);
            assert!(a.difference.unwrap() <= 0.02, "{a:?}");
            assert!(a.before.unwrap() > 0.4, "{a:?}");
            assert!(a.residual.unwrap() < 0.02, "{a:?}");
            let t = a.torquing.unwrap();
            for (k, apollo) in world::APOLLO_11_N93.into_iter().enumerate() {
                assert!((t[k] - apollo).abs() < 0.03, "{t:?}");
            }
        }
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
        let aim = fly(&mut crew, &mut cruise, &pad);
        let burn = *cruise.burns().last().unwrap();
        println!(
            "burn {} at {} dv {:.2} ft/s in {:.2} s, {:.2}° off the PAD",
            burn.name,
            burn.ignition,
            burn.dv / FT,
            burn.duration,
            aim.clamp(-1.0, 1.0).acos().to_degrees()
        );
        assert!(aim > 0.995, "{aim}");
        if k == 1 {
            // MCC-2 on the realigned platform: within 0.6° of its PAD.
            assert!(aim > 0.6f64.to_radians().cos(), "{aim}");
        }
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

#[test]
fn comanche055_flies_to_the_moon() {
    let cruise = fly_cruise(ComputerChoice::Luminary099);
    assert!(cruise.comanche().is_some());
    check(&cruise);
}
