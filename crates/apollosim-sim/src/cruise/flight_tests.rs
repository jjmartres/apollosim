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
        orbit: None,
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

fn entry() -> Options {
    Options {
        phase: FlightPhase::Entry,
        ..Options::default()
    }
}

#[test]
fn the_entry_starts_on_the_coast_home_and_jumps_to_separation_then_the_interface() {
    let mut cruise = Cruise::new(entry());
    assert!(cruise.is_entry());
    assert_eq!(cruise.get().elapsed(), reentry::START);
    assert!(!cruise.world.separated());
    assert!(!cruise.separation_requested());
    cruise.step();
    assert_eq!(
        cruise.jump_target(),
        Some(reentry::SEPARATION - Duration::from_secs(120))
    );
    assert!(cruise.jump());
    assert!(
        cruise.jump_target().is_none(),
        "not again before separation"
    );
    cruise.step();
    assert!(
        cruise
            .events
            .events()
            .all(|e| e.kind != EventKind::Capcom(Callout::ReadyForSep))
    );
    cruise.world.separate();
    assert!(cruise.world.separated());
    assert_eq!(
        cruise.jump_target(),
        Some(reentry::ENTRY_INTERFACE - Duration::from_secs(120))
    );
    assert!(cruise.jump());
    assert!(cruise.jump_target().is_none());
    for _ in 0..50 {
        cruise.step();
    }
    assert!(
        cruise
            .events
            .events()
            .any(|e| e.kind == EventKind::Capcom(Callout::ReadyForSep))
    );
    let replay = Cruise::replaying(cruise.recording());
    assert!(replay.is_entry());
}

#[test]
fn the_entry_is_lost_without_separation() {
    let mut cruise = Cruise::new(entry());
    cruise
        .world
        .jump_to(reentry::ENTRY_INTERFACE - Duration::from_secs(60));
    while cruise.outcome().is_none() {
        cruise.step();
    }
    assert_eq!(cruise.outcome(), Some(Outcome::Lost));
    assert_eq!(cruise.outcome().map(|o| o.name()), Some("Lost"));
    assert_eq!(cruise.score(), Some(0));
}

#[test]
fn the_entry_score_rewards_the_miss_and_the_load() {
    let splash = |miss_target: f64, peak_g: f64| Outcome::Splashdown {
        miss_target,
        miss_apollo: 0.0,
        peak_g,
    };
    assert_eq!(entry_score(splash(1.5, 6.5)), 100);
    assert_eq!(entry_score(splash(50.0, 6.5)), 70);
    assert_eq!(entry_score(splash(2.0, 15.0)), 70);
    assert_eq!(entry_score(splash(26.0, 12.5)), 70);
    assert_eq!(entry_score(Outcome::Lost), 0);
    assert_eq!(splash(1.0, 6.0).name(), "Splashdown");
    assert_eq!(
        score(splash(1.0, 6.0), &[], &[], &Alignment::default()),
        100
    );
}

#[test]
fn the_entry_calls_follow_the_flight() {
    let mut cruise = Cruise::new(entry());
    cruise.world.separate();
    cruise.world.reentry.blackout_span.1 = Some(reentry::ENTRY_INTERFACE);
    cruise.world.reentry.drogues = Some(reentry::START);
    cruise.world.reentry.mains = Some(reentry::START);
    cruise.world.jump_to(reentry::LANDING);
    cruise.step();
    let called = |c: Callout| {
        cruise
            .events
            .events()
            .any(|e| e.kind == EventKind::Capcom(c))
    };
    for c in [
        Callout::ReadyForSep,
        Callout::ClearedForLanding,
        Callout::OverTheHill,
        Callout::SeeYouLater,
        Callout::ThroughAria,
        Callout::Drogues,
    ] {
        assert!(called(c), "{c:?}");
    }
    assert!(
        cruise
            .events
            .events()
            .any(|e| matches!(e.kind, EventKind::Capcom(Callout::HelloHornet { .. })))
    );
    assert_eq!(Callout::Splashdown.speaker(), "Swim 1");
    assert!(
        Callout::HelloHornet {
            latitude: 1330,
            longitude: 16915
        }
        .text()
        .contains("13, 30; 169, 15")
    );
}

#[test]
fn at_att_hold_the_crew_rolls_the_cm() {
    use apollosim_agc::io::ModeControl;
    let mut cruise = Cruise::new(entry());
    cruise.world.separate();
    cruise
        .world
        .jump_to(reentry::ENTRY_INTERFACE - Duration::from_secs(60));
    cruise.world.crew.mode_control = ModeControl::AttitudeHold;
    let rate = |c: &Cruise| c.world.state.rates.x;
    let before = rate(&cruise);
    cruise.roll(1);
    for _ in 0..ROLL_PRESS + 5 {
        cruise.step();
    }
    assert_eq!(cruise.world.crew.rhc.roll, 0, "released");
    let after = rate(&cruise);
    assert!(after - before > 1.0f64.to_radians(), "{before} {after}");
    cruise.roll(-1);
    for _ in 0..ROLL_PRESS + 5 {
        cruise.step();
    }
    assert!((rate(&cruise) - before).abs() < 0.5f64.to_radians());
    // The recording carries the presses and the releases.
    let replay = Cruise::replaying(cruise.recording());
    assert!(replay.is_replay());
}

#[test]
fn the_situation_reads_a_fresh_cruise() {
    use crate::hints::Context;
    let cruise = Cruise::new(options());
    let s = cruise.situation();
    assert_eq!(s.context, Context::Translunar);
    assert_eq!(s.display, *cruise.display());
    assert_eq!((s.program, s.alarm, s.get), (0, None, START));
    assert!(s.pad.is_none() && !s.jump);
    assert!(!s.events.tli_over && !s.events.p52_due && !s.events.over);
    let entry = Cruise::new(Options {
        phase: FlightPhase::Entry,
        ..Options::default()
    });
    let s = entry.situation();
    assert_eq!(s.context, Context::Entry);
    assert!(s.jump && s.events.tli_over && !s.events.separated);
}

fn lunar_options() -> Options {
    Options {
        phase: FlightPhase::LunarOrbit,
        ..Options::default()
    }
}

#[test]
fn lunar_orbit_insertion_starts_on_the_approach_with_the_loi_1_pad() {
    let mut cruise = Cruise::new(lunar_options());
    assert!(cruise.is_lunar() && !cruise.is_entry());
    assert_eq!(cruise.get().elapsed(), lunar::START);
    assert!(cruise.world.docked());
    assert_eq!(cruise.plans(), &lunar::PLANS);
    cruise.step();
    let pad = cruise.current_pad().expect("the LOI-1 PAD");
    assert_eq!(pad.plan.name, "LOI-1");
    assert!(cruise.events.events().any(|e| matches!(
        e.kind,
        EventKind::Capcom(Callout::LunarPad { loi2: false, .. })
    )));
    // The computer navigates about the Moon.
    assert_eq!(cruise.simplified().unwrap().primary, Primary::Moon);
    // No jump before LOI-1 is flown.
    assert_eq!(cruise.jump_target(), None);
    assert!(!cruise.jump());
    // The hints do not ask for the translunar P52.
    assert!(!cruise.situation().events.p52_due);
}

#[test]
fn houston_loses_the_signal_behind_the_moon_and_calls_at_aos() {
    let mut cruise = Cruise::new(lunar_options());
    cruise.step();
    cruise.world.jump_to(lunar::LOS + Duration::from_secs(1));
    cruise.step();
    let kinds: Vec<EventKind> = cruise.events.events().map(|e| e.kind).collect();
    assert!(kinds.contains(&EventKind::Capcom(Callout::AroundTheCorner)));
    assert!(kinds.contains(&EventKind::Signal(false)));
    assert!(!kinds.contains(&EventKind::Signal(true)));
    cruise
        .world
        .jump_to(lunar::DO_YOU_READ + Duration::from_secs(1));
    cruise.step();
    let kinds: Vec<EventKind> = cruise.events.events().map(|e| e.kind).collect();
    assert!(kinds.contains(&EventKind::Signal(true)));
    assert!(kinds.contains(&EventKind::Capcom(Callout::DoYouRead)));
    // Without LOI-1, no burn status and no LOI-2 PAD.
    assert!(!kinds.contains(&EventKind::Capcom(Callout::BurnStatusCopied)));
}

#[test]
fn without_loi_1_the_phase_ends_with_no_loi() {
    let mut cruise = Cruise::new(lunar_options());
    cruise.step();
    cruise
        .world
        .jump_to(lunar::LOI1.tig + lunar::NO_LOI_AFTER + Duration::from_secs(1));
    cruise.step();
    assert_eq!(cruise.outcome(), Some(Outcome::NoLoi));
    assert_eq!(cruise.score(), Some(0));
    assert_eq!(Outcome::NoLoi.name(), "No LOI");
}

#[test]
fn the_lunar_score_rewards_table_7_v_s_orbit() {
    let orbit = |a: f64, p: f64| Outcome::LunarOrbit {
        apolune: a * NM,
        perilune: p * NM,
    };
    assert_eq!(lunar_score(orbit(66.1, 54.5)), 100);
    assert_eq!(lunar_score(orbit(70.0, 50.0)), 100);
    assert_eq!(lunar_score(orbit(76.1, 54.5)), 85);
    // LOI-1's orbit: the apolune 103.6 n.mi. off, the perilune 5.5.
    assert_eq!(lunar_score(orbit(169.7, 60.0)), 69);
    assert_eq!(lunar_score(Outcome::NoLoi), 0);
    assert_eq!(orbit(1.0, 1.0).name(), "Lunar orbit");
}

#[test]
fn each_command_module_phase_fast_forwards_to_its_steps() {
    use crate::fast::{self, Refusal};
    let name = |c: &Cruise| c.next_step().map(|s| (s.name, s.at));
    // Translunar: TLI first, then the PADs and TIGs, the P52, the end.
    let tli = Cruise::new(options());
    assert_eq!(name(&tli), Ok(("TLI".to_owned(), TLI_IGNITION)));
    assert_eq!(tli.attention(), fast::Attention::default());
    let after = |c: &Cruise, t: Duration| fast::next_of(c.steps(), t).unwrap().name;
    assert_eq!(after(&tli, TLI_IGNITION), "PAD Evasive");
    assert_eq!(after(&tli, ground::EVASIVE.read_up), "TIG Evasive");
    assert_eq!(after(&tli, ground::EVASIVE.tig), "P52");
    assert_eq!(after(&tli, P52_EVENT), "PAD MCC-2");
    assert_eq!(after(&tli, ground::MCC2.read_up), "TIG MCC-2");
    assert_eq!(after(&tli, ground::MCC2.tig), "end of phase");
    // Lunar orbit: LOI-1's TIG, then LOI-2's PAD and TIG, the AOS.
    let loi = Cruise::new(lunar_options());
    assert_eq!(name(&loi), Ok(("TIG LOI-1".to_owned(), lunar::LOI1.tig)));
    assert_eq!(after(&loi, lunar::LOI1.tig), "PAD LOI-2");
    assert_eq!(after(&loi, lunar::LOI2.tig), "AOS");
    // The launch: refused during the boost, then its five steps.
    let pad = Cruise::new(Options {
        phase: FlightPhase::Launch,
        ..Options::default()
    });
    assert_eq!(name(&pad), Err(Refusal::Boost));
    assert_eq!(after(&pad, Duration::from_secs(12 * 60)), "ΔAZ call");
    assert_eq!(after(&pad, launch::P52_NIGHT_PASS), "uplink");
    assert_eq!(after(&pad, launch::GO_FOR_TLI), "end of phase");
    // The entry: separation, then the entry interface.
    let home = Cruise::new(entry());
    assert_eq!(
        name(&home),
        Ok(("CM/SM separation".to_owned(), reentry::SEPARATION))
    );
    assert_eq!(after(&home, reentry::SEPARATION), "entry interface");
}
