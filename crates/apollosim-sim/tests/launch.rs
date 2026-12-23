//! The launch and the Earth orbit (APS-121): the Saturn V flies itself to insertion while the
//! CMC monitors it in P11; in orbit the scripted crew checks the orbit with V82, jumps to the
//! night pass and realigns the platform with P52 on Menkent and Nunki, then jumps to phase 02's
//! start. Each computer must reach Apollo 11's insertion within the spec's tolerances [SRC-51
//! table 4-5], end within 5 km and 5 m/s of phase 02's start state, the P52's star angle
//! difference within 0.05° and the platform within 0.1° of the REFSMMAT after it.

mod common;

use apollosim_agc::{
    dsky::{Display, Key},
    io::OpticsMode,
};
use apollosim_sim::{
    capcom::{Callout, LaunchCall},
    cruise::{Cruise, flight::Outcome, launch, world},
    earth::NM,
    events::EventKind,
    math::Vec3,
    optics,
    saturn::{self, Event},
    scenario::{ComputerChoice, FlightPhase, Options},
};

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

    /// Steps `steps` times.
    fn wait(&mut self, cruise: &mut Cruise, steps: u64) {
        for _ in 0..steps {
            self.step(cruise);
        }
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

/// P52 option 3 on Menkent (code 30) and Nunki (37), as the crew flew it at 0:45–0:48 [SRC-50]:
/// V37E52E; option 3 on V04N06; ENTR on V50N25 00015 for the crew's own stars; each star's
/// code on V01N70, the auto optics at CMC, then MANUAL to centre and mark it; PRO on V50N25
/// 00016 and V01N71; PRO on V06N05 and V06N93; ENTR on V50N25 00014.
fn align(crew: &mut Crew, cruise: &mut Cruise) {
    let stars = [("30", 24u8), ("37", 31u8)];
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

/// The calls logged so far.
fn calls(cruise: &Cruise) -> Vec<LaunchCall> {
    cruise
        .events
        .events()
        .filter_map(|e| match e.kind {
            EventKind::Capcom(Callout::Launch(c)) => Some(c),
            _ => None,
        })
        .collect()
}

/// A register's value, `None` while it fills in.
fn register(d: &Display, k: usize) -> Option<f64> {
    let text = d.r[k].text();
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if digits.len() != 5 {
        return None;
    }
    let v: f64 = digits.parse().ok()?;
    Some(if text.starts_with('-') { -v } else { v })
}

fn fly_launch(computer: ComputerChoice) -> Cruise {
    let mut cruise = Cruise::new(Options {
        phase: FlightPhase::Launch,
        computer,
        ..Options::default()
    });
    let mut crew = Crew::new();
    assert_eq!(cruise.program(), 2, "P02 on the pad");
    assert_eq!(cruise.jump_target(), None, "no jump on the pad");
    // The boost: watched, P11 by itself from the lift-off.
    crew.until(&mut cruise, 1_000, |c| c.program() == 11);
    assert!(
        cruise.get().elapsed().as_secs_f64() < 5.0,
        "P11 at {}",
        cruise.get()
    );
    crew.until(&mut cruise, 20_000, |c| c.world.get() > 300.0);
    let d = *cruise.display();
    assert_eq!((d.verb.text(), d.noun.text()), ("06".into(), "62".into()));
    let vi = register(&d, 0).expect("N62 R1");
    assert!(
        (vi - cruise.world.state.velocity.norm() / 0.3048).abs() < 60.0,
        "N62 VI {vi}"
    );
    assert_eq!(cruise.jump_target(), None, "no jump during the boost");
    crew.until(&mut cruise, 40_000, |c| c.insertion().is_some());
    let insertion = cruise.insertion().expect("the insertion");
    println!("insertion {insertion:?}");
    assert!(insertion.on_target(), "{insertion:?}");
    let s = cruise.world.saturn.as_ref().expect("the Saturn V");
    for (event, at) in saturn::TIMED {
        let flown = s
            .events
            .iter()
            .any(|&(e, t)| e == event && (t - at).abs() < 0.05);
        assert!(flown, "{event:?} at {at}: {:?}", s.events);
    }
    assert!(s.passed(Event::Mach1) && s.passed(Event::MaxQ));
    // In orbit: V82 shows the orbit; PRO ends R30.
    crew.until(&mut cruise, 3_000, |c| {
        c.events.events().any(|e| {
            matches!(
                e.kind,
                EventKind::Capcom(Callout::Launch(LaunchCall::InsertionVelocity(_)))
            )
        })
    });
    crew.expect(&cruise, "V82E");
    crew.push("V82E");
    crew.until(&mut cruise, 500, |c| {
        let d = c.display();
        d.verb.text() == "16" && d.noun.text() == "44" && register(d, 1).is_some()
    });
    crew.wait(&mut cruise, 150);
    let d = *cruise.display();
    let st = cruise.world.state;
    let (apogee, perigee) = launch::apsides(st.position, st.velocity);
    let pad = earth_radius_at_pad();
    let above = |r: f64| (r + apollosim_sim::earth::RADIUS - pad) / NM * 10.0;
    let (hapo, hper) = (register(&d, 0).unwrap(), register(&d, 1).unwrap());
    println!(
        "N44 {hapo} {hper} vs {:.0} {:.0}",
        above(apogee),
        above(perigee)
    );
    // The computer's orbit, from its own navigation through the boost on the misaligned
    // platform: within 6 n.mi. (Apollo 11's within 1, from a CMC aligned better at lift-off).
    assert!((hapo - above(apogee)).abs() < 60.0 && (hper - above(perigee)).abs() < 60.0);
    crew.expect(&cruise, "p (PRO)");
    crew.push("P");
    crew.until(&mut cruise, 300, |c| c.display().noun.text() != "44");
    // The jumps: the ΔAZ call, then the night pass.
    assert!(cruise.jump());
    assert_eq!(cruise.get().elapsed(), launch::JUMPS[0]);
    crew.until(&mut cruise, 3_000, |c| {
        calls(c).contains(&LaunchCall::DeltaAzimuth)
    });
    assert!(cruise.jump());
    assert_eq!(cruise.get().elapsed(), launch::P52_NIGHT_PASS);
    crew.wait(&mut cruise, 100);
    align(&mut crew, &mut cruise);
    let alignment = cruise.alignment();
    println!("P52 {alignment:?}");
    assert_eq!(alignment.stars, [Some(30), Some(37)]);
    assert!(
        alignment.difference.is_some_and(|d| d.abs() <= 0.05),
        "{alignment:?}"
    );
    assert!(alignment.residual.is_some_and(|r| r < 0.1), "{alignment:?}");
    // The gyrocompassing's error and the drift since: Apollo 11's N93 within the marks' noise.
    let n93 = alignment.torquing.expect("N93");
    for (flown, apollo) in n93.iter().zip(launch::APOLLO_11_N93) {
        assert!((flown - apollo).abs() <= 0.02, "N93 {n93:?}");
    }
    // The readback at Carnarvon, then the uplink, Go for TLI and phase 02.
    while cruise.jump() {
        crew.wait(&mut cruise, 200);
        if cruise.get().elapsed() < launch::JUMPS[2] {
            crew.until(&mut cruise, 60_000, |c| {
                c.get().elapsed() >= launch::JUMPS[2] - std::time::Duration::from_secs(60)
                    || c.jump_target().is_none()
            });
        }
    }
    crew.until(&mut cruise, 1_000, |c| c.outcome().is_some());
    let said = calls(&cruise);
    assert!(
        said.iter()
            .any(|c| matches!(c, LaunchCall::AlignmentResults { .. })),
        "the P52 read down"
    );
    assert!(said.contains(&LaunchCall::StateVectorUpdate));
    assert!(
        cruise
            .events
            .events()
            .any(|e| e.kind == EventKind::Capcom(Callout::GoForTli))
    );
    let goal = world::start_state();
    let end = cruise.world.state;
    println!(
        "end miss {:.0} m {:.2} m/s, outcome {:?} score {:?}",
        (end.position - goal.position).norm(),
        (end.velocity - goal.velocity).norm(),
        cruise.outcome(),
        cruise.score()
    );
    assert!((end.position - goal.position).norm() < 5_000.0);
    assert!((end.velocity - goal.velocity).norm() < 5.0);
    assert!(
        matches!(cruise.outcome(), Some(Outcome::ParkingOrbit { .. })),
        "{:?}",
        cruise.outcome()
    );
    assert_eq!(cruise.score(), Some(100));
    crew.hints.nonempty();
    cruise
}

/// Pad 39A's radius, m: N44 counts from it.
fn earth_radius_at_pad() -> f64 {
    saturn::pad(0.0).0.norm()
}

#[test]
fn the_simplified_cmc_rides_to_orbit_and_realigns() {
    fly_launch(ComputerChoice::Simplified);
}

#[test]
fn comanche055_rides_to_orbit_and_realigns() {
    fly_launch(ComputerChoice::Luminary099);
}
