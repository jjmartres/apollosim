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
    assert_eq!(score(Outcome::Impact, &[], &[], &Alignment::default()), 0);
    assert_eq!(
        score(
            Outcome::OffCourse {
                pericynthion: 300.0 * NM,
                at
            },
            &[],
            &[],
            &Alignment::default()
        ),
        20
    );
    assert_eq!(score(on(61.5), &[], &[], &Alignment::default()), 75);
    assert_eq!(score(on(75.0), &[], &[], &Alignment::default()), 50);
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
    assert_eq!(score(on(61.5), &[burn], &[pad], &Alignment::default()), 85);
    let off = CruiseBurn {
        dv: 30.0 * FT,
        ..burn
    };
    assert_eq!(score(on(61.5), &[off], &[pad], &Alignment::default()), 75);
    let aligned = Alignment {
        difference: Some(0.01),
        residual: Some(0.003),
        ..Alignment::default()
    };
    assert_eq!(score(on(61.5), &[burn], &[pad], &aligned), 90);
    let loose = Alignment {
        difference: Some(0.06),
        ..aligned
    };
    assert_eq!(score(on(61.5), &[burn], &[pad], &loose), 85);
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
    let mut controls = cruise.optics_controls();
    controls.hand = [1, -1];
    controls.fast = true;
    controls.mode = apollosim_agc::io::OpticsMode::Manual;
    cruise.set_optics(controls);
    cruise.step();
    cruise.mark(false);
    cruise.step();
    cruise.mark(true);
    cruise.step();
    let recording = cruise.recording().clone();
    assert!(
        recording
            .acts
            .iter()
            .any(|(_, a)| matches!(a, Act::Optics(c) if c.hand == [1, -1]))
    );
    let resumed = Cruise::resume(&recording);
    assert_eq!(resumed.recording().acts, recording.acts);
    assert_eq!(resumed.world.state, cruise.world.state);
    assert_eq!(resumed.world.optics, cruise.world.optics);
    assert_eq!(resumed.get(), cruise.get());
    // The text form keeps them too.
    let text = recording.to_text();
    assert_eq!(Recording::from_text(&text).unwrap(), recording);
}

#[test]
fn the_p52_attitude_puts_vega_and_nunki_in_the_auto_optics_reach() {
    let cruise = Cruise::new(options());
    let platform = cruise.world.platform;
    let q = p52_attitude(platform);
    let cdu = imu::gimbal_angles(platform.conjugate() * q);
    assert!(
        cdu.middle.abs().to_degrees() < 45.0,
        "{}",
        cdu.middle.to_degrees()
    );
    let sun = crate::ephemeris::sun(P52_EVENT.as_secs_f64());
    let sun = sun * (1.0 / sun.norm());
    for n in P52_STARS {
        let [x, y, z] = apollosim_agc::simplified::p52::CATALOGUE[usize::from(n) - 1];
        let s = Vec3::new(x, y, z);
        let [_, trunnion] = crate::optics::angles_to(q.conjugate().rotate(s)).unwrap();
        assert!(
            trunnion.to_degrees() < 50.0,
            "{n}: {}",
            trunnion.to_degrees()
        );
        assert!(s.dot(sun) < 15f64.to_radians().cos(), "{n} near the Sun");
    }
}

#[test]
fn the_p52_event_places_the_spacecraft_and_refuses_jumps_in_p52() {
    let mut cruise = Cruise::new(options());
    // Straight to the P52: the TLI and the evasive burn are not flown here.
    cruise.world.jump_to(P52_EVENT - Duration::from_secs(1));
    cruise.world.model.csm = csm::Csm::docked();
    cruise.world.state.masses = csm::docked_masses();
    assert_eq!(cruise.jump_target(), Some(P52_EVENT));
    for _ in 0..100 {
        cruise.step();
    }
    assert!(
        cruise
            .events
            .events()
            .any(|e| e.kind == EventKind::Capcom(Callout::P52Attitude))
    );
    let q = p52_attitude(cruise.world.platform);
    let x = cruise.world.state.attitude.rotate(Vec3::new(1.0, 0.0, 0.0));
    assert!(x.dot(q.rotate(Vec3::new(1.0, 0.0, 0.0))) > 0.9999);
    use apollosim_agc::dsky::Key;
    for k in [
        Key::Verb,
        Key::Digit(3),
        Key::Digit(7),
        Key::Entr,
        Key::Digit(5),
        Key::Digit(2),
        Key::Entr,
    ] {
        cruise.key(k.input());
    }
    cruise.step();
    assert_eq!(cruise.program(), 52);
    assert_eq!(cruise.jump_target(), None);
}

#[test]
fn comanche055_starts_with_its_optics_zeroed() {
    let cruise = Cruise::new(Options {
        computer: ComputerChoice::Luminary099,
        ..options()
    });
    let comanche = cruise.comanche().unwrap();
    assert!(comanche.optics_zeroed(), "no alarm 120 at the first P52");
}

#[test]
fn a_replay_turns_the_optics_and_marks_as_the_flight_did() {
    let mut cruise = Cruise::new(options());
    let mut controls = cruise.optics_controls();
    controls.mode = apollosim_agc::io::OpticsMode::Manual;
    cruise.set_optics(controls);
    cruise.step();
    cruise.press_hand(0, 1);
    cruise.press_hand(1, 1);
    cruise.step();
    assert_eq!(cruise.world.optics.hand, [1, 1]);
    for _ in 0..30 {
        cruise.step();
    }
    assert_eq!(
        cruise.world.optics.hand,
        [0, 0],
        "let go after half a second"
    );
    let turned = cruise.world.optics;
    assert!(turned.shaft > 0.0 && turned.trunnion > 0.0);
    cruise.mark(false);
    for _ in 0..5 {
        cruise.step();
    }
    let recording = cruise.recording().clone();
    let mut replay = Cruise::replaying(&recording);
    replay.press_hand(0, -1);
    replay.mark(true);
    for _ in 0..cruise.ticks {
        replay.step();
    }
    assert_eq!(
        replay.world.optics, cruise.world.optics,
        "the player's presses ignored"
    );
    assert_eq!(replay.world.state, cruise.world.state);
    assert_eq!(replay.recording().acts.len(), recording.acts.len());
}
