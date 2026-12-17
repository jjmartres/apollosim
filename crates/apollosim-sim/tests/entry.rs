//! The entry (APS-105): the scripted crew jumps to two minutes before Apollo 11's CM/SM
//! separation, selects P61 and answers its displays with PRO, separates at P62's flashing
//! V50N25 00041, jumps to two minutes before the entry interface and leaves the computer to fly
//! P63, P64, P65 and P67 to the drogues and splashdown. Each computer must land within 5 n.mi. of
//! Apollo 11's splashdown (13.30°N 169.15°W) at a peak load between 5.5 and 7.5 g, through P64,
//! P65 and P67 but not P66, the drogues between 195:11:00 and 195:13:30 and the splashdown
//! between 195:16:30 and 195:20:30 [SRC-08, SRC-43].

use std::{collections::BTreeSet, time::Duration};

use apollosim_agc::dsky::Key;
use apollosim_sim::{
    cruise::{Cruise, flight::Outcome, reentry},
    scenario::{ComputerChoice, FlightPhase, Options},
};

const KEY_EVERY: u64 = 15;
/// Steps a program must show to count: P66 may pass for a cycle on the way to P67.
const HELD: u64 = 100;
/// Steps a display must hold before the crew answers it (it fills in over a few steps).
const SETTLE: u64 = 150;

fn keys(sequence: &str) -> Vec<Key> {
    sequence
        .chars()
        .map(|c| match c {
            'V' => Key::Verb,
            'N' => Key::Noun,
            'E' => Key::Entr,
            'P' => Key::Pro,
            d => Key::Digit(d.to_digit(10).unwrap() as u8),
        })
        .collect()
}

fn hms(h: u64, m: u64, s: u64) -> Duration {
    Duration::from_secs((h * 60 + m) * 60 + s)
}

/// The flight's record: the programs held for more than [`HELD`], and when P64 and P65 began.
struct Flown {
    cruise: Cruise,
    programs: BTreeSet<u8>,
    p64: Duration,
    p65: Option<Duration>,
}

fn fly(computer: ComputerChoice) -> Flown {
    let mut cruise = Cruise::new(Options {
        phase: FlightPhase::Entry,
        computer,
        ..Options::default()
    });
    assert_eq!(
        cruise.jump_target(),
        Some(reentry::SEPARATION - Duration::from_secs(120))
    );
    assert!(cruise.jump());
    let mut queue = keys("V37E61E");
    let (mut wait, mut same, mut shown) = (0u64, 0u64, String::new());
    let mut programs = BTreeSet::new();
    let (mut p64, mut p65) = (None, None);
    let (mut current, mut held) = (0u8, 0u64);
    for _ in 0..200_000 {
        if cruise.outcome().is_some() {
            break;
        }
        let d = *cruise.display();
        // The registers may count (TTE on N63, ROLLC on N69): the display holds once its verb
        // and noun do, the registers filled in by then.
        let now = format!("{}{}{}", d.verb.text(), d.noun.text(), d.flashing);
        if now == shown {
            same += 1;
        } else {
            if std::env::var("ENTRY_TRACE").is_ok() {
                println!(
                    "{} P{:02} {now} {:?}",
                    cruise.get(),
                    cruise.program(),
                    d.r.map(|r| r.text())
                );
            }
            (same, shown) = (0, now);
        }
        if std::env::var("ENTRY_TRACE").is_ok()
            && cruise.get().elapsed().as_millis() % 10_000 == 0
            && cruise.program() >= 64
        {
            let (lat, lon) = reentry::ground(cruise.world.state.position, cruise.world.get());
            println!(
                "  {} {:?} {lat:.3} {lon:.3} miss {:.1}",
                cruise.get(),
                d.r.map(|r| r.text()),
                reentry::miss((lat, lon), reentry::TARGET)
            );
        }
        if wait > 0 {
            wait -= 1;
        } else if !queue.is_empty() {
            cruise.key(queue.remove(0).input());
            wait = KEY_EVERY;
        } else if d.flashing && same > SETTLE && d.noun.text() != "67" {
            // PRO on every flashing display but the last, V16N67.
            queue = keys("P");
        }
        if cruise.world.separated() && cruise.jump_target().is_some() {
            assert_eq!(
                cruise.jump_target(),
                Some(reentry::ENTRY_INTERFACE - Duration::from_secs(120))
            );
            assert!(cruise.jump());
        }
        cruise.step();
        let p = cruise.program();
        if p == current {
            held += 1;
        } else {
            (current, held) = (p, 0);
        }
        if held == HELD && programs.insert(p) {
            println!("P{p:02} by {}", cruise.get());
        }
        if p == 64 && p64.is_none() {
            p64 = Some(cruise.get().elapsed());
        }
        if p == 65 && p65.is_none() {
            p65 = Some(cruise.get().elapsed());
        }
    }
    Flown {
        cruise,
        programs,
        p64: p64.expect("P64"),
        p65,
    }
}

fn check(flown: &Flown) {
    let e = flown.cruise.world.reentry;
    let outcome = flown.cruise.outcome();
    println!("{outcome:?} {e:?}");
    let Some(Outcome::Splashdown {
        miss_apollo,
        peak_g,
        ..
    }) = outcome
    else {
        panic!("{outcome:?}")
    };
    assert!(miss_apollo < 5.0, "{miss_apollo}");
    assert!((5.5..7.5).contains(&peak_g), "{peak_g}");
    for p in [61, 62, 63, 64, 65, 67] {
        assert!(flown.programs.contains(&p), "P{p} {:?}", flown.programs);
    }
    assert!(!flown.programs.contains(&66), "{:?}", flown.programs);
    // 0.05 g at 195:03:34 [SRC-43].
    let p64 = flown.p64.as_secs_f64() - hms(195, 3, 34).as_secs_f64();
    assert!(p64.abs() < 10.0, "{p64}");
    assert!(flown.p65.is_some());
    let drogues = e.drogues.unwrap();
    assert!(
        drogues > hms(195, 11, 0) && drogues < hms(195, 13, 30),
        "{drogues:?}"
    );
    let splash = e.splash.unwrap().at;
    assert!(
        splash > hms(195, 16, 30) && splash < hms(195, 20, 30),
        "{splash:?}"
    );
    // The blackout: from about EI+17 s to EI+3:51 [SRC-43].
    let (lost, back) = e.blackout_span;
    let since =
        |t: Option<Duration>| t.unwrap().as_secs_f64() - reentry::ENTRY_INTERFACE.as_secs_f64();
    assert!((since(lost) - 17.0).abs() < 10.0, "{lost:?}");
    assert!((since(back) - 231.0).abs() < 45.0, "{back:?}");
    // The EMS ran from 0.05 g.
    assert!(e.ems.started.is_some());
    assert!(flown.cruise.score().unwrap() >= 70);
}

#[test]
fn comanche055_flies_the_entry() {
    let flown = fly(ComputerChoice::Luminary099);
    assert!(flown.cruise.comanche().is_some());
    check(&flown);
}

#[test]
fn the_simplified_cmc_flies_the_entry() {
    let flown = fly(ComputerChoice::Simplified);
    assert!(flown.cruise.comanche().is_none());
    check(&flown);
}
