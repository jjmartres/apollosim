use super::*;
use crate::cruise::launch;

const FT: f64 = 0.3048;

/// The boost flown at the simulation's step: the states at the S-IC's separation and at the
/// insertion, and the Saturn after it.
struct Boost {
    separation: State,
    insertion: State,
    saturn: Saturn,
}

fn fly() -> Boost {
    let mut saturn = launch::saturn();
    let mut state = saturn.pad_state();
    let h = 0.02;
    let mut k = 0u32;
    let mut separation = None;
    loop {
        let t = f64::from(k) * h;
        saturn.step(&mut state, t, h, &launch::gravity);
        k += 1;
        let now = f64::from(k) * h;
        if (now - SEPARATION).abs() < h / 2.0 {
            separation = Some(state);
        }
        if saturn.cutoff.is_some() || now > 800.0 {
            break;
        }
    }
    let cutoff = saturn.cutoff.expect("the S-IVB cuts off");
    let now = f64::from(k) * h;
    let mut s = state;
    let (r, v) = coast(&s, now, cutoff + INSERTION_DELAY - now, &launch::gravity);
    s.position = r;
    s.velocity = v;
    Boost {
        separation: separation.expect("separation"),
        insertion: s,
        saturn,
    }
}

fn flight(s: &State) -> (f64, f64, f64) {
    let (_, gamma, speed) = earth::flight(s.position, s.velocity);
    (earth::altitude(s.position), speed, gamma.to_degrees())
}

#[test]
fn the_engines_and_masses_follow_the_flight_evaluation_report() {
    assert_eq!(engines(100.0), 5);
    assert_eq!(engines(150.0), 4);
    assert_eq!(engines(163.0), 0);
    assert_eq!(engines(300.0), 5);
    assert_eq!(engines(500.0), 4);
    assert_eq!(engines(550.0), 0);
    assert_eq!(engines(600.0), 1);
    // The S-IC's flow takes table 20-1's mass at the release to its mass at the inboard cutoff.
    let m = RELEASE_MASS - (INBOARD_CUTOFF - RELEASE) * propulsion(100.0, 0.0).1;
    assert!((m - 1_110_189.0).abs() < 5_000.0, "{m}");
    // The S-II's flows take its ignition mass to table 20-3's cutoff mass.
    let mut m = S2_MASS - INTERSTAGE_MASS - TOWER_MASS;
    m -= (S2_CENTRE_CUTOFF - S2_IGNITION) * propulsion(300.0, 0.0).1;
    m -= (MIXTURE_SHIFT - S2_CENTRE_CUTOFF) * propulsion(480.0, 0.0).1;
    m -= (S2_CUTOFF - MIXTURE_SHIFT) * propulsion(520.0, 0.0).1;
    assert!((m - 213_888.0).abs() < 2_000.0, "{m}");
    assert_eq!(jettison(162.0, 162.4, 800_000.0), S2_MASS);
    assert_eq!(jettison(197.0, 198.0, 1000.0), 1000.0 - TOWER_MASS);
    // Sea level costs the F-1 the air's pressure on its nozzle.
    assert!(propulsion(1.0, 101_325.0).0 < propulsion(1.0, 0.0).0);
}

#[test]
fn the_platform_is_p11_s_launch_orientation() {
    let frame = Frame::at_liftoff();
    let p = frame.platform();
    let x = p.rotate(Vec3::new(1.0, 0.0, 0.0));
    let z = p.rotate(Vec3::new(0.0, 0.0, 1.0));
    assert!((x - frame.downrange).norm() < 1e-12);
    assert!((z + frame.up).norm() < 1e-12);
    assert!(frame.up.dot(frame.downrange).abs() < 1e-12);
}

#[test]
fn the_boost_reaches_apollo_11_s_insertion() {
    let b = fly();
    // The timed events at table 2-2's times.
    for (event, at) in TIMED {
        assert!(
            b.saturn
                .events
                .iter()
                .any(|&(e, t)| e == event && (t - at).abs() < 0.03),
            "{event:?} at {at}"
        );
    }
    // Mach 1 and max Q near table 2-2's 66.3 s and 83.0 s, max Q near 735 psf.
    let mach1 = b
        .saturn
        .events
        .iter()
        .find(|e| e.0 == Event::Mach1)
        .unwrap()
        .1;
    assert!((mach1 - 66.3).abs() < 4.0, "Mach 1 at {mach1}");
    let (q, at) = b.saturn.max_q;
    let psf = q / 47.880_26;
    // The model reaches it about 5 s early (its thrust and atmosphere are simple).
    assert!(
        (at - 83.0).abs() < 6.0 && (psf - 735.2).abs() < 50.0,
        "max Q {psf} psf at {at}"
    );
    // The S-IC's separation near table 4-3: 36.0 n.mi., 9,100.7 ft/s, 19.02°.
    let (alt, v, gamma) = flight(&b.separation);
    assert!(
        (alt / earth::NM - 36.0).abs() < 1.5,
        "separation {} n.mi.",
        alt / earth::NM
    );
    assert!(
        (v / FT - 9_100.7).abs() < 150.0,
        "separation {} ft/s",
        v / FT
    );
    assert!((gamma - 19.02).abs() < 1.0, "separation {gamma}°");
    // The S-IVB's cutoff within 2 s of Apollo 11's.
    let cutoff = b.saturn.cutoff.unwrap();
    assert!(
        (cutoff - APOLLO_11_CUTOFF).abs() < 2.0,
        "cutoff at {cutoff}"
    );
    // Insertion within the spec's tolerances: 1 n.mi., 15 ft/s, 0.1°.
    let (alt, v, gamma) = flight(&b.insertion);
    assert!(
        (alt / earth::NM - 103.2).abs() < 1.0,
        "insertion {} n.mi.",
        alt / earth::NM
    );
    assert!(
        (v / FT - 25_567.9).abs() < 15.0,
        "insertion {} ft/s",
        v / FT
    );
    assert!((gamma - 0.012).abs() < 0.1, "insertion {gamma}°");
    let h = b.insertion.position.cross(b.insertion.velocity);
    let inclination = (h.z / h.norm()).acos().to_degrees();
    assert!(
        (inclination - 32.521).abs() < 0.1,
        "inclination {inclination}"
    );
}
