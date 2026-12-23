//! The Apollo 11 load.

use super::*;

/// The LM 15 km up over the site's meridian, circular, 2 minutes before its epoch... any state
/// will do here.
fn descent() -> Descent {
    Descent {
        position: [1_752_000.0, 0.0, -100_000.0],
        velocity: [100.0, 0.0, 1_670.0],
        get: 368_585.0,
        mass: 15_100.0,
        landing: 369_940.0,
    }
}

#[test]
fn double_precision_words_are_ones_complement() {
    assert_eq!(dp(0.5), [0o20000, 0]);
    assert_eq!(dp(-0.5), [0o57777, 0o77777]);
    // RLS: 1588471.994 m at 2^27 [SRC-26].
    assert_eq!(dp(1_588_471.994 / 134_217_728.0), [0o00301, 0o34760]);
}

#[test]
fn the_computer_starts_idle_with_its_dap_and_the_uplinks_loaded() {
    let luminary = Luminary::apollo11(&descent());
    let d = luminary.display();
    assert_eq!(
        (d.verb.text().trim(), d.noun.text().trim(), d.flashing),
        ("", "", false)
    );
    assert!(
        d.lit().next().is_none(),
        "no light: {:?}",
        d.lit().collect::<Vec<_>>()
    );
    assert_eq!(luminary.program(), None, "MODREG -0: no program");
    assert_eq!(luminary.alarms(), [0; 3], "no alarm");
    // The state vector, read back at its scaling.
    let r = luminary.read_dp(RRECTLEM + 4) * 134_217_728.0;
    let v = luminary.read_dp(RRECTLEM + 10) * 3_200.0;
    assert!(
        (r + 100_000.0).abs() < 1.0 && (v - 1_670.0).abs() < 1e-3,
        "{r} {v}"
    );
    assert_eq!(luminary.read(FLAGWRD8) & 0o6000, 0o6000, "near the Moon");
    assert_eq!(luminary.read(FLAGWRD3) & 0o10000, 0o10000, "REFSMMAT good");
    let clock = (u32::from(luminary.read(TIME2)) << 14) | u32::from(luminary.read(TIME2 + 1));
    assert_eq!(clock, 36_858_500);
    // The CSM 60 nautical miles up, circular.
    let csm: Vec<f64> = (0..3)
        .map(|i| luminary.read_dp(RRECTCSM + 2 * i) * 134_217_728.0)
        .collect();
    let radius = csm.iter().map(|x| x * x).sum::<f64>().sqrt();
    assert!(
        (radius - MOON_RADIUS - CSM_ALTITUDE).abs() < 1.0,
        "{radius}"
    );
}

#[test]
fn a_still_moon_once_the_landing_site_is_set() {
    let mut luminary = Luminary::apollo11(&descent());
    // Outside the landing programs, nothing changes.
    luminary.write(WM, 0o100);
    luminary.adapt_to_a_still_moon();
    assert_eq!(luminary.read(WM), 0o100);
    // In P63, after GUIDINIT: LAND rotated onto +X, keeping its radius; WM zeroed.
    luminary.write(MODREG, 63);
    luminary.write_dp(LAND, 0.006);
    luminary.write_dp(LAND + 2, -0.008);
    luminary.write_dp(LAND + 4, 0.0);
    luminary.adapt_to_a_still_moon();
    assert!((luminary.read_dp(LAND) - 0.01).abs() < 1e-8);
    assert_eq!((luminary.read(LAND + 2), luminary.read(WM)), (0, 0));
    // LAND is set once; WM is kept at zero.
    luminary.write_dp(LAND + 2, 0.001);
    luminary.write(WM + 3, 0o7);
    luminary.adapt_to_a_still_moon();
    assert_ne!(luminary.read(LAND + 2), 0);
    assert_eq!(luminary.read(WM + 3), 0);
    // Leaving the landing programs re-arms it.
    luminary.write(MODREG, 0);
    luminary.adapt_to_a_still_moon();
    assert!(!luminary.landing_set);
}

#[test]
fn the_ground_moves_the_landing_site_downrange() {
    let mut luminary = Luminary::apollo11(&descent());
    let radius = 1_735_016.7 / LAND_SCALE;
    let arc = |l: &Luminary| {
        let site = l.landing_site();
        (site[2].atan2(site[0]) * radius * LAND_SCALE, site[1])
    };
    // Before GUIDINIT the shift waits for LAND to be set.
    assert!(!luminary.uplink_landing_site(1_000.0));
    luminary.write(MODREG, 63);
    luminary.write_dp(LAND, radius);
    luminary.write_dp(LAND + 2, 0.0);
    luminary.write_dp(LAND + 4, 0.0);
    luminary.write(WM, 1);
    luminary.adapt_to_a_still_moon();
    let (along, across) = arc(&luminary);
    assert!((along - 1_000.0).abs() < 0.5 && across == 0.0, "{along}");
    // Once set, it moves at once, keeping its radius.
    assert!(luminary.uplink_landing_site(280.0));
    let (along, _) = arc(&luminary);
    assert!((along - 1_280.0).abs() < 0.5, "{along}");
    let site = luminary.landing_site();
    let r = site.iter().map(|x| x * x).sum::<f64>().sqrt();
    assert!((r - radius * LAND_SCALE).abs() < 1.0, "{r}");
}

#[test]
fn a_reference_and_the_jitter_switch() {
    let mut luminary = Luminary::apollo11(&descent());
    assert!(!luminary.reference().verbs.is_empty());
    luminary.set_radar_cdu_jitter(true);
    assert!(luminary.computer().radar_cdu_jitter());
    luminary.computer_mut().key(Key::Verb.input());
    luminary.key(Key::Clr.input());
}

#[test]
fn on_the_surface_the_computer_holds_the_real_refsmmat_and_knows_it_has_landed() {
    // APS-124: a REFSMMAT a quarter-turn about Z, the LM at rest on the turning Moon.
    let refsmmat = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    let stay = Stay {
        get: 102.0 * 3600.0 + 46.0 * 60.0,
        refsmmat,
        lm: ([0.0, 1_735_400.0, 0.0], [-4.6, 0.0, 0.0]),
        csm: ([0.0, 1_846_520.0, 0.0], [-1_630.0, 0.0, 0.0]),
        mass: 7_300.0,
    };
    let mut luminary = Luminary::apollo11_surface(&stay);
    assert!(luminary.on_the_surface());
    for (row, expect) in luminary.refsmmat().iter().zip(refsmmat) {
        for (a, b) in row.iter().zip(expect) {
            assert!((a - b).abs() < 1e-8, "{row:?}");
        }
    }
    assert_eq!(luminary.alarms(), [0; 3]);
    let clock = (u32::from(luminary.read(TIME2)) << 14) | u32::from(luminary.read(TIME2 + 1));
    assert_eq!(clock, 36_996_000);
    // P57 asks for its option, the REFSMMAT's by default.
    for key in [
        Key::Verb,
        Key::Digit(3),
        Key::Digit(7),
        Key::Entr,
        Key::Digit(5),
        Key::Digit(7),
        Key::Entr,
    ] {
        luminary.key(key.input());
        luminary.idle(0.2);
    }
    luminary.idle(1.0);
    let d = luminary.display();
    assert_eq!(luminary.program(), Some(57));
    assert_eq!((d.verb.text().trim(), d.noun.text().trim()), ("04", "06"));
    assert_eq!(
        (d.r[0].text().trim(), d.r[1].text().trim()),
        ("00001", "00003")
    );
    assert!(d.flashing);
}
