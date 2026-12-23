use super::*;
use crate::Agc;
use crate::io::{Imu, Optics};
use crate::simplified::p52::CATALOGUE;
use crate::simplified::pinball::tests::keys;

const STEP: Duration = Duration::from_millis(20);

/// The misalignment of the stable member from the REFSMMAT, rad about its axes.
fn misalignment() -> Vector {
    [0.05, -0.08, 0.03].map(|d: f64| d.to_radians())
}

/// A computer on the surface: the site's axes the basic ones at the epoch, the REFSMMAT on
/// them, the Moon turning about the basic Z axis.
fn on_the_surface() -> Lgc {
    let mut lgc = Lgc::new();
    lgc.clock = Duration::from_secs(370_000);
    lgc.surface.moon = Some(Moon {
        epoch: lgc.clock,
        site: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        spin: [0.0, 0.0, 2.66e-6],
    });
    lgc.surface.refsmmat = lgc.surface.moon.unwrap().site;
    lgc
}

/// The stable member's actual axes (rows, basic): the REFSMMAT's turned by the misalignment.
fn actual(lgc: &Lgc) -> Matrix {
    let r = lgc.surface.refsmmat;
    let m = misalignment();
    let w = [0, 1, 2].map(|k| m[0] * r[0][k] + m[1] * r[1][k] + m[2] * r[2][k]);
    r.map(|row| rotate(row, w))
}

fn display(lgc: &Lgc) -> (u8, u8) {
    let d = lgc.display();
    let value = |p: Pair| {
        let [a, b] = p.0.map(|d| d.value().unwrap_or(0));
        a * 10 + b
    };
    (value(d.verb), value(d.noun))
}

/// Steps the computer with the body on the stable member's axes (the CDUs at zero), the
/// accelerometers sensing the site's up, and the marks given.
fn step(lgc: &mut Lgc, mark: bool, reject: bool, up_pulses: [i32; 3]) -> [f64; 3] {
    let sensors = Sensors {
        imu: Imu {
            pipa: up_pulses,
            ..Imu::default()
        },
        optics: Optics {
            mark,
            reject,
            ..Optics::default()
        },
        ..Sensors::default()
    };
    lgc.step(STEP, &sensors).gyro
}

/// Two catalogue stars in two different detents for a body on `axes`, with their exact
/// counters: (number, detent, cursor, spiral).
fn two_stars(axes: &Matrix) -> [(u8, u8, f64, f64); 2] {
    let mut found: Vec<(u8, u8, f64, f64)> = Vec::new();
    for (n, s) in (1u8..).zip(CATALOGUE) {
        let body = apply(axes, s);
        for d in 1..=6 {
            let (az, el) = aot::detent(d).unwrap();
            if let Some((sep, _)) = aot::in_field(body, az, el)
                && sep > 5f64.to_radians()
                && !found.iter().any(|f| f.1 == d)
                && let Some((c, sp)) = aot::reticle(body, az, el)
            {
                found.push((n, d, c.to_degrees(), sp.to_degrees()));
                break;
            }
        }
        if found.len() == 2 {
            break;
        }
    }
    [found[0], found[1]]
}

/// A decimal register load: sign and five digits.
fn five(v: f64) -> String {
    let n = (v * 100.0).round() as i64;
    format!("{}{:05}", if n < 0 { '-' } else { '+' }, n.abs())
}

fn sight(lgc: &mut Lgc, star: (u8, u8, f64, f64)) {
    let (n, detent, cursor, spiral) = star;
    assert_eq!(display(lgc), (1, 70));
    keys(lgc, &format!("V21E{n:o}E"));
    keys(lgc, "P");
    // R59's acquisition aid, then the detent and the star code.
    assert_eq!(display(lgc), (6, 79), "the aid");
    keys(lgc, "P");
    assert_eq!(display(lgc), (1, 71));
    keys(
        lgc,
        &format!("V21E{:o}E", u16::from(detent) * 0o100 + u16::from(n)),
    );
    keys(lgc, "P");
    assert_eq!(display(lgc), (54, 71));
    step(lgc, true, false, [0; 3]);
    assert_eq!(display(lgc), (6, 79), "the reticle");
    // MARK REJECT, then mark again.
    step(lgc, false, true, [0; 3]);
    assert_eq!(display(lgc), (54, 71));
    step(lgc, true, false, [0; 3]);
    keys(lgc, &format!("V24E{}E{}E", five(cursor), five(spiral)));
    keys(lgc, "P");
}

#[test]
fn p57_two_stars_measures_the_misalignment_and_torques_it_out() {
    let mut lgc = on_the_surface();
    let axes = actual(&lgc);
    let stars = two_stars(&axes);
    keys(&mut lgc, "V37E57E");
    assert_eq!(lgc.program, 57);
    assert_eq!(display(&lgc), (4, 6));
    assert!(lgc.display().flashing);
    keys(&mut lgc, "P");
    assert_eq!(display(&lgc), (5, 6));
    keys(&mut lgc, "V22E2E");
    keys(&mut lgc, "P");
    for star in stars {
        sight(&mut lgc, star);
    }
    assert_eq!(display(&lgc), (6, 5));
    let n05 = lgc.surface.difference.to_degrees();
    assert!(n05 < 0.01, "N05 {n05}°");
    keys(&mut lgc, "P");
    assert_eq!(display(&lgc), (6, 93));
    let m = misalignment();
    for k in 0..3 {
        let error = (lgc.surface.angles[k] + m[k]).to_degrees();
        assert!(error.abs() < 0.005, "N93 {k}: {error}°");
    }
    keys(&mut lgc, "P");
    let mut sent = [0.0; 3];
    for _ in 0..200 {
        let g = step(&mut lgc, false, false, [0; 3]);
        for k in 0..3 {
            sent[k] += g[k];
        }
    }
    for k in 0..3 {
        assert!((sent[k] - lgc.surface.angles[k]).abs() < 1e-12, "{sent:?}");
    }
    // P57POST: V50N25 00014; PRO would align again, ENTR ends through the landing site.
    assert_eq!(display(&lgc), (50, 25));
    assert_eq!(lgc.display().r[0].text(), " 00014");
    keys(&mut lgc, "E");
    assert_eq!(display(&lgc), (6, 89));
    keys(&mut lgc, "P");
    assert_eq!(lgc.program, 0);
}

#[test]
fn p57_gravity_and_one_star_to_the_landing_site_at_talign() {
    let mut lgc = on_the_surface();
    let axes = actual(&lgc);
    keys(&mut lgc, "V37E57E");
    keys(&mut lgc, "V22E4E");
    keys(&mut lgc, "P");
    keys(&mut lgc, "V22E3E");
    keys(&mut lgc, "P");
    assert_eq!(display(&lgc), (6, 34));
    // TALIGN at the epoch: the new REFSMMAT is the site's axes then, the old one.
    keys(&mut lgc, "V25E+00102E+00046E+04000E");
    lgc.surface.talign = lgc.surface.moon.unwrap().epoch;
    keys(&mut lgc, "P");
    // 40 s of gravity: the site's up (basic X) in the actual stable member's axes, 1.62 m/s².
    let up = [axes[0][0], axes[1][0], axes[2][0]];
    let mut carried = [0.0; 3];
    let start = lgc.clock;
    while lgc.surface.stage == Stage::Gravity {
        let mut pulses = [0; 3];
        for k in 0..3 {
            carried[k] += up[k] * 1.62 * 0.02 / 0.01;
            pulses[k] = carried[k].round() as i32;
            carried[k] -= f64::from(pulses[k]);
        }
        step(&mut lgc, false, false, pulses);
        assert!(lgc.clock - start <= GRAVITY_TIME + STEP);
    }
    assert_eq!(display(&lgc), (6, 4));
    // The site turned 0.003° in 20 s, the platform did not.
    let error = lgc.surface.gravity_error.to_degrees();
    assert!((error - 0.1).abs() < 0.05, "N04 {error}°");
    keys(&mut lgc, "P");
    assert_eq!(display(&lgc), (6, 22));
    keys(&mut lgc, "P");
    // The new REFSMMAT is the site's axes at TALIGN.
    assert_eq!(lgc.surface.refsmmat, lgc.surface.moon.unwrap().site);
    sight(&mut lgc, two_stars(&axes)[0]);
    assert_eq!(display(&lgc), (6, 5));
    keys(&mut lgc, "P");
    let m = misalignment();
    for k in 0..3 {
        let error = (lgc.surface.angles[k] + m[k]).to_degrees();
        assert!(error.abs() < 0.01, "N93 {k}: {error}°");
    }
    // ENTR: no torquing; then PRO at the checklist aligns again, from the gravity.
    keys(&mut lgc, "E");
    assert_eq!(display(&lgc), (50, 25));
    keys(&mut lgc, "P");
    assert_eq!(lgc.surface.stage, Stage::Gravity);
    keys(&mut lgc, "V34E");
    assert_eq!(lgc.program, 0);
}

#[test]
fn p57_needs_the_moon_and_v34_ends_it() {
    let mut lgc = Lgc::new();
    keys(&mut lgc, "V37E57E");
    assert_ne!(lgc.program, 57);
    let mut lgc = on_the_surface();
    keys(&mut lgc, "V37E57E");
    keys(&mut lgc, "V22E1E");
    keys(&mut lgc, "P");
    assert_eq!(display(&lgc), (4, 6), "options 3 and 4 only");
    keys(&mut lgc, "V34E");
    assert_eq!(lgc.program, 0);
}

#[test]
fn the_moon_turns_the_site_about_its_spin() {
    let moon = on_the_surface().surface.moon.unwrap();
    let later = moon.site_at(moon.epoch + Duration::from_secs(3600));
    let turned = angle(moon.site[0], later[0]).to_degrees();
    assert!((turned - 2.66e-6 * 3600.0 * 180.0 / std::f64::consts::PI).abs() < 1e-9);
    assert!(dot(later[2], [0.0, 0.0, 1.0]) > 1.0 - 1e-12);
}
