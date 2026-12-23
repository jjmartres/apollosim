use super::*;

const I: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// A small turn about `v` (rad), as a matrix: I + [v]× to first order, made orthonormal enough
/// for the tests by the second-order term.
fn turned(v: Vector) -> Matrix {
    let a = norm(v);
    let k = if a > 0.0 { scale(v, 1.0 / a) } else { [0.0; 3] };
    let (s, c) = (a.sin(), a.cos());
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let skew = match (i, j) {
                (0, 1) => -k[2],
                (0, 2) => k[1],
                (1, 0) => k[2],
                (1, 2) => -k[0],
                (2, 0) => -k[1],
                (2, 1) => k[0],
                _ => 0.0,
            };
            m[i][j] = if i == j { c } else { 0.0 } + s * skew + (1.0 - c) * k[i] * k[j];
        }
    }
    m
}

fn mul(a: &Matrix, b: &Matrix) -> Matrix {
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

#[test]
fn the_optics_angles_invert_the_line_of_sight() {
    for (s, t) in [(0.3, 0.2), (-2.0, 0.9), (3.0, 1.4)] {
        let [s2, t2] = optics_angles(line_of_sight(s, t));
        assert!((s - s2).abs() < 1e-9 && (t - t2).abs() < 1e-9);
    }
    let zero = line_of_sight(0.0, 0.0);
    assert!((zero[0] - NB1NB2.1).abs() < 1e-12 && (zero[2] - NB1NB2.0).abs() < 1e-12);
}

#[test]
fn the_catalogue_names_stars_1_to_37() {
    assert!(star(0).is_none() && star(38).is_none());
    // Vega, star 30 (code 36).
    let v = star(0o36).unwrap();
    assert!((v[0] - 0.121_729_369_2).abs() < 1e-9);
}

#[test]
fn perfect_marks_give_no_difference_and_recover_a_misalignment() {
    let delta = [
        0.493f64.to_radians(),
        0.191f64.to_radians(),
        0.024f64.to_radians(),
    ];
    // The stable member turned by delta: a star's measured direction is turn(−delta)·desired.
    let m = turned(scale(delta, -1.0));
    let d = [star(30).unwrap(), star(31).unwrap()];
    let marked = d.map(|v| apply(&m, v));
    assert!(star_angle_difference(marked, d) < 1e-12);
    let t = torquing_angles(marked, d);
    for k in 0..3 {
        assert!((t[k] + delta[k]).abs() < 1e-9, "{k} {t:?}");
    }
    assert_eq!(torquing_angles(d, d), [0.0; 3]);
    assert_eq!(torquing_angles([d[0], d[0]], d), [0.0; 3]);
}

#[test]
fn a_mark_off_the_star_shows_in_the_difference() {
    let d = [star(30).unwrap(), star(31).unwrap()];
    let off = apply(&turned([0.0, 0.0, 0.01f64.to_radians()]), d[1]);
    let diff = star_angle_difference([d[0], off], d).to_degrees();
    assert!(diff > 0.0 && diff <= 0.01 + 1e-9, "{diff}");
}

fn optics(mode: OpticsMode, mark: bool, reject: bool) -> Optics {
    Optics {
        shaft: 0.2,
        trunnion: 0.3,
        mode,
        mark,
        reject,
        mark_y: false,
    }
}

#[test]
fn p52_option_3_runs_through_two_stars_to_the_torquing() {
    let mut p = P52::default();
    assert_eq!(p.request(), (4, 6, true));
    assert_eq!(p.proceed(&I), Outcome::Done);
    assert_eq!((p.request(), p.checklist()), ((50, 25, true), 0o15));
    assert_eq!(p.proceed(&I), Outcome::Refused, "no automatic pair");
    assert_eq!(p.enter(), Outcome::Done);
    assert_eq!(p.request(), (1, 70, true));
    assert_eq!(p.proceed(&I), Outcome::Refused, "no star 0");
    for code in [30, 31] {
        p.load_code(code);
        assert_eq!(p.proceed(&I), Outcome::Done);
        assert_eq!(p.request(), (6, 92, false));
        // At CMC the optics are driven to the star.
        let cmc = optics(OpticsMode::Cmc, false, false);
        assert_eq!(p.step(0.02, &cmc, &I, &I).0, [0.0; 2], "every 480 ms");
        let (drive, _) = p.step(OPTICS_PERIOD, &cmc, &I, &I);
        let want = optics_angles(star(code).unwrap());
        let most = OPTICS_MOST * TRUNNION_COUNT;
        let asked = ((want[1] - 0.3) * OPTICS_GAIN).clamp(-most, most);
        assert!((drive[1] - asked).abs() < 1e-12, "{drive:?}");
        p.step(0.02, &optics(OpticsMode::Manual, false, false), &I, &I);
        assert_eq!(p.request(), (51, 0, true));
        p.step(0.02, &optics(OpticsMode::Manual, true, false), &I, &I);
        assert_eq!((p.request(), p.checklist()), ((50, 25, true), 0o16));
        p.step(0.02, &optics(OpticsMode::Manual, false, true), &I, &I);
        assert_eq!(p.stage, Stage::Mark, "rejected");
        let mut o = optics(OpticsMode::Manual, true, false);
        o.shaft = f64::from(code) / 10.0;
        p.step(0.02, &o, &I, &I);
        assert_eq!(p.proceed(&I), Outcome::Done);
        assert_eq!(p.request(), (1, 71, true));
        assert_eq!(p.proceed(&I), Outcome::Done);
    }
    assert_eq!(p.request(), (6, 5, true));
    assert_eq!(p.proceed(&I), Outcome::Done);
    assert_eq!(p.request(), (6, 93, true));
    assert_eq!(p.proceed(&I), Outcome::Done);
    assert_eq!(p.request(), (6, 93, false));
    let mut turned_by = [0.0; 3];
    let mut steps = 0;
    while p.stage == Stage::Torquing {
        let (_, g) = p.step(0.02, &optics(OpticsMode::Manual, false, false), &I, &I);
        turned_by = [
            turned_by[0] + g[0],
            turned_by[1] + g[1],
            turned_by[2] + g[2],
        ];
        steps += 1;
    }
    assert!(norm(p.torquing) > 0.0);
    for k in 0..3 {
        assert!((turned_by[k] - p.torquing[k]).abs() < 1e-12);
    }
    // 0.549°/s on the largest axis.
    let largest = p.torquing.iter().fold(0.0f64, |m, a| m.max(a.abs()));
    let expected = (largest / (GYRO_RATE * GYRO_PULSE * 0.02)).ceil() as i32;
    assert!((steps - expected).abs() <= 1, "{steps} {expected}");
    assert_eq!((p.request(), p.checklist()), ((50, 25, true), 0o14));
    assert_eq!(p.proceed(&I), Outcome::Done, "again");
    assert_eq!(p.stage, Stage::Acquisition);
    p.stage = Stage::Again;
    assert_eq!(p.enter(), Outcome::Ended);
}

#[test]
fn enter_skips_the_torquing() {
    let mut p = P52 {
        stage: Stage::Difference,
        ..P52::default()
    };
    assert_eq!(p.enter(), Outcome::Done);
    assert_eq!(p.stage, Stage::Again);
    let mut p = P52 {
        stage: Stage::Angles,
        ..P52::default()
    };
    p.enter();
    assert_eq!(p.stage, Stage::Again);
    let mut p = P52 {
        option: 1,
        ..P52::default()
    };
    assert_eq!(p.proceed(&I), Outcome::Refused, "only option 3");
    assert_eq!(p.enter(), Outcome::Refused);
}

#[test]
fn the_optics_drive_takes_the_short_way_round_the_shaft() {
    let mut p = P52 {
        stage: Stage::AutoOptics,
        codes: [30, 31],
        ..P52::default()
    };
    let mut o = optics(OpticsMode::Cmc, false, false);
    let want = optics_angles(star(30).unwrap());
    o.shaft = want[0] + 2.0 * std::f64::consts::PI - 0.1;
    let (drive, _) = p.step(OPTICS_PERIOD, &o, &I, &I);
    assert!((drive[0] - 0.1 * OPTICS_GAIN).abs() < 1e-9, "{drive:?}");
    let _ = mul(&I, &I);
}
