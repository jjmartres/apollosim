use super::super::Cmc;
use super::super::tests::keys;
use super::free_fall;
use crate::Agc;
use crate::dsky::Light;
use crate::io::{Crew, Sensors};
use std::time::Duration;

const FT: f64 = 0.3048;
const NM: f64 = 1852.0;
const MU: f64 = super::super::MU_EARTH;

fn on_pad(pad: bool) -> Sensors {
    Sensors {
        crew: Crew {
            on_pad: pad,
            ..Crew::default()
        },
        ..Sensors::default()
    }
}

fn text(cmc: &Cmc) -> (String, String, String, bool) {
    let d = cmc.display();
    (d.prog.text(), d.verb.text(), d.noun.text(), d.flashing)
}

/// A computer on the pad at 6,373 km with the pad's eastward speed.
fn pad_computer() -> Cmc {
    let mut cmc = Cmc::launch(2_900_000.0);
    cmc.uplink_about(
        Duration::ZERO,
        [6_373_000.0, 0.0, 0.0],
        [0.0, 408.0, 0.0],
        super::super::Primary::Earth,
    );
    cmc
}

#[test]
fn p02_on_the_pad_then_p11_at_lift_off_with_v06n62() {
    let mut cmc = pad_computer();
    cmc.step(Duration::from_millis(20), &on_pad(true));
    assert_eq!(text(&cmc).0, "02");
    cmc.step(Duration::from_millis(20), &on_pad(false));
    let (prog, verb, noun, flashing) = text(&cmc);
    assert_eq!(
        (prog.as_str(), verb.as_str(), noun.as_str(), flashing),
        ("11", "06", "62", false)
    );
    // R1 the inertial velocity: the pad's 408 m/s, 1,339 ft/s; R3 the altitude above the pad.
    let r = cmc.display().r;
    assert_eq!(r[0].text().trim_start_matches(['+', '0']), "1339");
    assert!(
        r[2].text().ends_with("0000") || r[2].text().ends_with("0001"),
        "{}",
        r[2].text()
    );
    // V37E00E ends P11.
    keys(&mut cmc, "V37E00E");
    assert_eq!(text(&cmc).0, "00");
}

#[test]
fn v75_is_the_backup_lift_off_in_p02_only() {
    let mut cmc = pad_computer();
    cmc.step(Duration::from_millis(20), &on_pad(true));
    keys(&mut cmc, "V75E");
    assert_eq!(text(&cmc).0, "11");
    keys(&mut cmc, "V75E");
    assert!(cmc.display().light(Light::OprErr), "not in P11");
}

#[test]
fn v82_flashes_the_apogee_the_perigee_and_the_free_fall() {
    let mut cmc = Cmc::new(60_000.0);
    // A 100 × 100 n.mi. orbit above a 6,373 km pad radius, set as P11 would have it.
    let r = 6_373_000.0 + 100.0 * NM;
    let v = (MU / r).sqrt();
    cmc.uplink_about(
        Duration::ZERO,
        [r, 0.0, 0.0],
        [0.0, v, 0.0],
        super::super::Primary::Earth,
    );
    cmc.pad_radius = Some(6_373_000.0);
    keys(&mut cmc, "V82E");
    let (_, verb, noun, flashing) = text(&cmc);
    assert_eq!((verb.as_str(), noun.as_str(), flashing), ("16", "44", true));
    let d = cmc.display().r;
    assert_eq!(d[0].text(), "+01000");
    assert_eq!(d[1].text(), "+01000");
    assert_eq!(d[2].text(), "-59 59", "no free fall from orbit");
    cmc.key(crate::dsky::Input::Pro);
    assert!(!cmc.display().flashing);
}

#[test]
fn the_free_fall_counts_down_to_300_000_ft() {
    // A lob from 50 n.mi. at its apogee, perigee well below the pad: falling back in minutes.
    let base = 6_373_000.0;
    let r = base + 50.0 * NM;
    let a = (r + base - 500_000.0) / 2.0;
    let e = (r - a) / a;
    let t = free_fall(r, 0.0, a, e, MU, base);
    assert!((60.0..600.0).contains(&t), "{t}");
    // Coming down past it already: almost there.
    let near = free_fall(base + 300_000.0 * FT + 10.0, -1000.0, a, e, MU, base);
    assert!(near < 1.0, "{near}");
}
