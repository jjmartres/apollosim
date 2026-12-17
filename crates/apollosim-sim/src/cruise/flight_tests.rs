use super::*;
use crate::scenario::FlightPhase;

fn options() -> Options {
    Options {
        phase: FlightPhase::Translunar,
        ..Options::default()
    }
}

#[test]
fn the_cruise_starts_in_the_parking_orbit_with_the_go_for_tli() {
    let mut cruise = Cruise::new(options());
    assert_eq!(cruise.get().elapsed(), START);
    cruise.step();
    assert!(
        cruise
            .events
            .events()
            .any(|e| e.kind == EventKind::Capcom(Callout::GoForTli))
    );
    assert_eq!(cruise.program(), 0);
    assert!(cruise.jump_target().is_none(), "no jump before TLI");
    assert!(!cruise.jump());
    assert!((cruise.ems() - 10_435.6).abs() < 1e-9);
    assert!(cruise.outcome().is_none());
}

#[test]
fn the_platform_keeps_the_orbit_plane_on_x_and_z() {
    let s = World::new(Quat::IDENTITY).state;
    let p = platform(&s);
    let h = s.position.cross(s.velocity);
    let y = p.rotate(Vec3::new(0.0, 1.0, 0.0));
    assert!((y + h * (1.0 / h.norm())).norm() < 1e-9);
}

#[test]
fn the_score_rewards_the_pericynthion_and_the_burns() {
    let at = Duration::from_secs(0);
    let on = |nm: f64| Outcome::OnCourse {
        pericynthion: nm * NM,
        at,
    };
    assert_eq!(score(Outcome::Impact, &[], &[]), 0);
    assert_eq!(
        score(
            Outcome::OffCourse {
                pericynthion: 300.0 * NM,
                at
            },
            &[],
            &[]
        ),
        20
    );
    assert_eq!(score(on(61.5), &[], &[]), 80);
    assert_eq!(score(on(75.0), &[], &[]), 50);
    let plan = PLANS[0];
    let pad = Pad {
        plan,
        dv: Vec3::new(0.0, 0.0, 22.0 * FT),
        burn_time: 3.0,
        pericynthion: (180.8 * NM, at),
    };
    let burn = CruiseBurn {
        plan: Some(plan),
        name: plan.name,
        ignition: SimClock::at(plan.tig),
        dv: 22.5 * FT,
        duration: 3.0,
    };
    assert_eq!(score(on(61.5), &[burn], &[pad]), 90);
    let off = CruiseBurn {
        dv: 30.0 * FT,
        ..burn
    };
    assert_eq!(score(on(61.5), &[off], &[pad]), 80);
    assert_eq!(on(61.5).name(), "On course");
    assert!(on(61.5).on_course());
}

#[test]
fn a_resumed_cruise_keeps_its_acts_and_its_state() {
    use apollosim_agc::dsky::Key;
    let mut cruise = Cruise::new(options());
    cruise.key(Key::Verb.input());
    for _ in 0..10 {
        cruise.step();
    }
    cruise.key(Key::Noun.input());
    let recording = cruise.recording().clone();
    let resumed = Cruise::resume(&recording);
    assert_eq!(resumed.recording().acts, recording.acts);
    assert_eq!(resumed.world.state, cruise.world.state);
    assert_eq!(resumed.get(), cruise.get());
    // The text form keeps them too.
    let text = recording.to_text();
    assert_eq!(Recording::from_text(&text).unwrap(), recording);
}
