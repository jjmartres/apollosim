use super::*;

const DEG: f64 = PI / 180.0;

/// An inertial state (m, m/s) at geocentric `lat` and `lon` (degrees), `altitude` (ft) above
/// the WGS 84 equator radius, `speed` (ft/s), flight path `gamma` and `heading` (degrees) at
/// `get`, as the simulation's `earth::from_flight`.
fn state(
    lat: f64,
    lon: f64,
    altitude: f64,
    speed: f64,
    gamma: f64,
    heading: f64,
    get: f64,
) -> (Vector, Vector) {
    let (lat, lon) = (lat * DEG, lon * DEG);
    let angle = gmst(get) + lon;
    let up = [cos(lat) * cos(angle), cos(lat) * sin(angle), sin(lat)];
    let east = [-sin(angle), cos(angle), 0.0];
    let north = [-sin(lat) * cos(angle), -sin(lat) * sin(angle), cos(lat)];
    let (g, h) = (gamma * DEG, heading * DEG);
    let horizontal = add(scale(north, cos(h)), scale(east, sin(h)));
    let v = add(scale(up, sin(g)), scale(horizontal, cos(g)));
    (
        scale(up, EARTH_EQUATOR + altitude * FT),
        scale(v, speed * FT),
    )
}

/// The site under the inertial point `p` at `get`.
fn site_of(p: Vector, get: f64) -> Site {
    let (lat, lon) = latitude_longitude(p, get);
    Site::degrees(lat, lon)
}

/// The point `range` (n.mi.) ahead along the trajectory of (r, v) and `cross_nm` (n.mi.) to
/// the right of it.
fn ahead(r: Vector, v: Vector, range: f64, cross_nm: f64) -> Vector {
    let up = unit(r);
    let normal = unit(cross(r, v));
    let forward = cross(normal, up);
    let a = range / NM_PER_RAD;
    let p = add(scale(up, cos(a)), scale(forward, sin(a)));
    let right = scale(normal, -1.0);
    let c = cross_nm / NM_PER_RAD;
    add(scale(p, cos(c)), scale(right, sin(c)))
}

fn pass(r: Vector, v: Vector, drag: f64, get: f64) -> Pass {
    Pass {
        get,
        position: r,
        velocity: v,
        sensed: drag * FT * CYCLE,
        dt: CYCLE,
    }
}

/// The geodetic latitude (degrees) of a geocentric one (degrees).
fn geodetic_degrees(lat: f64) -> f64 {
    geodetic(lat * DEG).to_degrees()
}

#[test]
fn the_lexicon_constants_derive_as_comanche_s() {
    let pad = Pad::apollo11();
    let (r, v) = state(0.0, 0.0, 300_000.0, 36_000.0, -6.0, 90.0, 0.0);
    let g = Guidance::start(&pad, &pass(r, v, 0.0, 0.0));
    assert!((g.ldcminr - 0.3 * 0.965).abs() < 1e-12);
    assert!((g.klat - 0.3 / 24.0).abs() < 1e-12);
    assert!((g.q2 - (-1_152.0 + 150.0)).abs() < 1e-9);
    assert_eq!((g.q7, g.lewd, g.dlewd, g.factor), (Q7F, LEWD1, DLEWD0, 1.0));
    assert!((pad.alfa.to_degrees() + 19.94).abs() < 1e-9);
    assert!(g.gonepast && g.latsw && !g.gsw05);
    // VSAT² = g·RE as the listing's scalings assume, within a few percent.
    assert!((VSAT * VSAT / (G * RE) - 1.0).abs() < 0.03);
}

#[test]
fn targeting_gives_the_range_and_the_cross_range() {
    let get = 1_000.0;
    let (r, v) = state(0.0, 0.0, 300_000.0, 30_000.0, 0.0, 90.0, get);
    let pad = Pad {
        target: Site::degrees(0.0, 10.0),
        ..Pad::apollo11()
    };
    let mut g = Guidance::start(&pad, &pass(r, v, 0.0, get));
    g.relvelsw = true;
    g.pass(&pass(r, v, 0.0, get));
    assert!((g.thetah.to_degrees() - 10.0).abs() < 1e-6, "{}", g.thetah);
    assert!(g.latang.abs() < 1e-9 && !g.goneby);
    // North of an eastbound track: to the left, LATANG negative.
    g.target = Site::degrees(geodetic_degrees(5.0), 0.0);
    g.pass(&pass(r, v, 0.0, get));
    assert!((g.latang + sin(5.0 * DEG)).abs() < 1e-9, "{}", g.latang);
    // Behind.
    g.target = Site::degrees(0.0, -10.0);
    g.pass(&pass(r, v, 0.0, get));
    assert!(g.goneby && g.rtgon67 < 0.0);
}

#[test]
fn the_target_is_led_by_the_time_to_go_while_inertial() {
    let get = 5_000.0;
    let (r, v) = state(0.0, 0.0, 300_000.0, 36_000.0, -6.0, 90.0, get);
    let pad = Pad {
        target: Site::degrees(0.0, 20.0),
        ..Pad::apollo11()
    };
    let mut g = Guidance::start(&pad, &pass(r, v, 0.0, get));
    let before = g.thetah;
    g.pass(&pass(r, v, 0.0, get));
    let led = pad.target.at(get + before * ETA_PER_RAD);
    assert!((g.thetah - acos(dot(led, unit(r)))).abs() < 1e-12);
    // The Earth turned the target east: farther than 20°.
    assert!(g.thetah.to_degrees() > 20.5, "{}", g.thetah.to_degrees());
}

#[test]
fn the_initial_roll_holds_headsup_until_005_g_then_constant_drag() {
    let get = 0.0;
    let (r, v) = state(0.0, 0.0, 300_000.0, 36_000.0, -6.0, 90.0, get);
    let target = site_of(
        ahead(r, v, 1_400.0, 0.0),
        get + 1_400.0 / NM_PER_RAD * 1_000.0,
    );
    let pad = Pad {
        target,
        ..Pad::apollo11()
    };
    let mut g = Guidance::start(&pad, &pass(r, v, 0.0, get));
    assert!(g.pass(&pass(r, v, 0.5, get)).is_empty());
    assert_eq!((g.rollc, g.l_d), (0.0, 0.3), "lift up");
    let mut down = Guidance::start(&Pad { headsup: 1, ..pad }, &pass(r, v, 0.0, get));
    down.pass(&pass(r, v, 0.5, get));
    assert!((down.rollc.abs() - PI).abs() < 1e-9, "lift down");

    // 0.05 g: P64, KAT and D0 from LEQ; steep, so lift up.
    assert_eq!(g.pass(&pass(r, v, 0.1 * G, get)), vec![Event::P64]);
    let leq = (g.v / VSAT).powi(2) - 1.0;
    assert!((g.kat - (KA1 * leq.powi(3) + KA2) * G).abs() < 1e-9);
    assert!((g.d0 - (KA3 * leq + KA4)).abs() < 1e-9);
    assert!(g.inrlsw && !g.gonepast && g.l_d == 0.3);
    // On track, full lift: L/DCMINR keeps 15° toward the target side at most.
    assert!(g.rollc.abs() <= acos(0.965) + 1e-9);

    // Below KAT: the lift held.
    let held = g.l_d;
    g.pass(&pass(r, v, 0.5 * G, get));
    assert_eq!((g.l_d, g.mode), (held, Mode::InitRoll));
    // Above, still diving: constant drag.
    let (r, v) = state(0.0, 0.0, 250_000.0, 36_000.0, -1.2, 90.0, get);
    g.pass(&pass(r, v, 4.0 * G, get));
    let rdotref = -2.0 * HS * g.d0 / g.v;
    let expected = -g.leq * G / g.d0 + K1D * (g.d - g.d0) - K2D * (g.rdot - rdotref);
    assert!((g.l_d - expected).abs() < 1e-12, "{} {expected}", g.l_d);
    assert_eq!(g.mode, Mode::InitRoll);
    // ṙ above −700 ft/s: HUNTEST.
    let (r2, v2) = state(0.0, 0.0, 200_000.0, 34_000.0, -0.5, 90.0, get);
    g.pass(&pass(r2, v2, 4.0 * G, get));
    assert_ne!(g.mode, Mode::InitRoll);
}

/// A guidance in HUNTEST at 33,000 ft/s, ṙ about −300 ft/s, 3 g, the target `range` ahead.
fn hunting(range: f64) -> (Guidance, Pass) {
    let get = 100.0;
    let (r, v) = state(0.0, 0.0, 200_000.0, 33_000.0, -0.52, 90.0, get);
    let p = pass(r, v, 3.0 * G, get);
    let pad = Pad {
        target: site_of(ahead(r, v, range, 0.0), get),
        ..Pad::apollo11()
    };
    let mut g = Guidance::start(&pad, &p);
    g.relvelsw = true;
    g.gonepast = false;
    g.inrlsw = true;
    g.d0 = 120.0;
    g.mode = Mode::HunTest;
    (g, p)
}

/// The range HUNTEST predicts there, n.mi.
fn predicted() -> f64 {
    let (mut g, p) = hunting(5_000.0);
    g.targeting(&p);
    g.hunt();
    g.asp * NM_PER_RAD
}

#[test]
fn huntest_accepts_a_prediction_within_25_nmi() {
    let asp = predicted();
    assert!(asp > 500.0 && asp < 8_000.0, "{asp}");
    let (mut g, p) = hunting(asp - 15.0);
    assert_eq!(g.pass(&p), vec![Event::P65]);
    assert_eq!(g.mode, Mode::UpControl);
    assert!(g.diff.abs() < TOLERANCE);
    assert!(g.vl > VLMIN && g.vl < VSAT, "{}", g.vl);
}

#[test]
fn huntest_keeps_constant_drag_when_the_prediction_is_long() {
    let asp = predicted();
    let (mut g, p) = hunting(asp - 300.0);
    assert!(g.pass(&p).is_empty());
    assert_eq!(g.mode, Mode::HunTest);
    assert!(g.diffold > 0.0 && !g.hind);
}

#[test]
fn huntest_raises_the_exit_lift_when_the_prediction_is_short() {
    let asp = predicted();
    let (mut g, p) = hunting(asp + 150.0);
    let events = g.pass(&p);
    assert!(g.hind && g.lewd > LEWD1, "{}", g.lewd);
    if events == vec![Event::P65] {
        assert!(g.diff.abs() < TOLERANCE);
    }
}

#[test]
fn up_control_ends_in_kepler_then_the_final_phase() {
    let asp = predicted();
    let (mut g, p) = hunting(asp);
    g.pass(&p);
    assert_eq!(g.mode, Mode::UpControl);
    // Climbing out under Q7 after V1: P66.
    let (r, v) = state(0.0, 5.0, 300_000.0, g.v1 - 2_000.0, 1.0, 90.0, p.get);
    assert_eq!(g.pass(&pass(r, v, 3.0, p.get)), vec![Event::P66]);
    assert_eq!(g.mode, Mode::Kepler);
    let held = g.rollc;
    g.pass(&pass(r, v, 4.0, p.get));
    assert_eq!((g.mode, g.rollc), (Mode::Kepler, held));
    // Back in above Q7F + KDMIN: P67.
    assert_eq!(g.pass(&pass(r, v, 7.0, p.get)), vec![Event::P67]);
    assert_eq!(g.mode, Mode::Final);
    assert!(g.egsw);
}

#[test]
fn up_control_steers_on_the_reference_exit() {
    let asp = predicted();
    let (mut g, p) = hunting(asp);
    g.pass(&p);
    assert_eq!(g.mode, Mode::UpControl);
    // Past V1 at the reference speed and ṙ for its drag: L/D = LEWD.
    let d = 60.0;
    let vref = g.fact1 * (1.0 - (g.fact2 * d + g.alp).sqrt());
    let mut rdotref = g.lewd * (g.v1 - vref);
    if g.vs1 >= vref {
        let dv = g.vs1 - vref;
        rdotref -= CH1 * G * (1.0 + dv * g.ahookdv / g.dvl) * dv * dv / (g.dhook * vref);
    }
    let gamma = asin(rdotref / vref).to_degrees();
    let (r, v) = state(0.0, 5.0, 220_000.0, vref, gamma, 90.0, p.get);
    let v = add(v, earth_wind(r, POLE));
    g.pass(&pass(r, v, d, p.get));
    assert_eq!(g.mode, Mode::UpControl);
    assert!((g.vref - vref).abs() < 1e-6 && (g.rdotref - rdotref).abs() < 1e-6);
    assert!((g.l_d - g.lewd).abs() < 1e-6, "{} {}", g.l_d, g.lewd);
    // 300 ft/s fast for the drag: less lift, to dive back to the reference.
    let (r, v) = state(0.0, 5.0, 220_000.0, vref + 300.0, gamma, 90.0, p.get);
    let v = add(v, earth_wind(r, POLE));
    g.pass(&pass(r, v, d, p.get));
    assert!(g.l_d < g.lewd, "{} {}", g.l_d, g.lewd);
}

/// A guidance in the final phase at `speed` on the reference trajectory, the target `range`
/// (n.mi.) ahead and `cross_nm` (n.mi.) to the right, with `drag_off` more drag (ft/s²).
fn final_phase(speed: f64, range: f64, cross_nm: f64, drag_off: f64) -> (Guidance, Pass) {
    let get = 200.0;
    let r_ref = reference(speed);
    let gamma = asin((r_ref.rdot / speed).clamp(-1.0, 1.0)).to_degrees();
    let (r, v) = state(0.0, 0.0, 180_000.0, speed, gamma, 90.0, get);
    // The relative velocity is the state's: add the Earth's wind to make it inertial.
    let inertial = add(v, earth_wind(r, POLE));
    let p = pass(r, inertial, r_ref.drag + drag_off, get);
    let pad = Pad {
        target: site_of(ahead(r, v, range, cross_nm), get),
        ..Pad::apollo11()
    };
    let mut g = Guidance::start(&pad, &p);
    g.relvelsw = true;
    g.egsw = true;
    g.gonepast = false;
    g.mode = Mode::Final;
    (g, p)
}

#[test]
fn the_reference_table_reads_as_the_listing_s() {
    let first = reference(VREFER[0][0] * 2.0 * VSAT);
    assert!((first.rdot + 690.5).abs() < 0.1, "{}", first.rdot);
    assert!((first.range - 2.18).abs() < 0.01);
    assert!((first.drag - 41.13).abs() < 0.01);
    assert!((first.drange_dld - 12.13).abs() < 0.01);
    assert!(first.minus_drange_drdot < 0.0 && first.drange_da < 0.0);
    // Half-way between two points.
    let (a, b) = (VREFER[0][6] * 2.0 * VSAT, VREFER[0][7] * 2.0 * VSAT);
    let mid = reference(0.5 * (a + b));
    let expect = 0.5 * (VREFER[4][6] + VREFER[4][7]) * 2_700.0;
    assert!((mid.range - expect).abs() < 1e-9);
    // Above the table: its last interval.
    assert!(reference(40_000.0).range > reference(23_000.0).range);
}

#[test]
fn the_final_phase_flies_the_reference_trajectory() {
    let speed = VREFER[0][6] * 2.0 * VSAT;
    let r_ref = reference(speed);
    let (mut g, p) = final_phase(speed, r_ref.range, 0.0, 0.0);
    assert!(g.pass(&p).is_empty());
    assert!((g.v - speed).abs() < 1e-6, "{}", g.v);
    assert!((g.predang - r_ref.range).abs() < 1e-6, "{}", g.predang);
    assert!(g.dnrngerr.abs() < 1e-3, "{}", g.dnrngerr);
    assert!((g.l_d - LODPAD).abs() < 1e-5, "{}", g.l_d);
    assert!((g.rollc.abs() - acos(LODPAD / LADPAD)).abs() < 1e-4);
    // 20 n.mi. farther: L/D = LOD + 4·20/Y, more lift.
    let (mut g, p) = final_phase(speed, r_ref.range + 20.0, 0.0, 0.0);
    g.pass(&p);
    let want = LODPAD + 4.0 * 20.0 / r_ref.drange_dld;
    assert!((g.l_d - want).abs() < 1e-4, "{} {want}", g.l_d);
    // More drag than the reference: a shorter prediction, more lift again.
    let (mut h, p) = final_phase(speed, r_ref.range, 0.0, 10.0);
    h.pass(&p);
    assert!(h.predang < r_ref.range && h.l_d > LODPAD);
}

#[test]
fn the_g_limiter_lifts_up_near_gmax() {
    let speed = VREFER[0][6] * 2.0 * VSAT;
    let (mut g, p) = final_phase(speed, 50.0, 0.0, 7.5 * G - reference(speed).drag);
    g.pass(&p);
    // At the reference ṙ the load levels off under 8 g: no limit.
    assert!(g.l_d < 0.0, "{}", g.l_d);
    // Diving at 1,500 ft/s it would not: full lift up.
    g.rdot = -1_500.0;
    g.l_d = -0.2;
    g.glimiter();
    assert_eq!(g.l_d, LADPAD);
    // Above 8 g: full lift up regardless.
    g.rdot = 0.0;
    g.d = 8.5 * G;
    g.l_d = -0.2;
    g.glimiter();
    assert_eq!(g.l_d, LADPAD);
}

#[test]
fn past_the_target_the_final_phase_dives() {
    let (mut g, p) = final_phase(5_000.0, -20.0, 0.0, 0.0);
    g.pass(&p);
    assert!(g.goneby && g.gonepast);
    assert_eq!((g.l_d, g.dnrngerr), (-LADPAD, MAXRNG));
}

#[test]
fn vquit_ends_the_steering() {
    let (mut g, p) = final_phase(900.0, 2.0, 0.0, 0.0);
    g.rollc = 0.7;
    assert_eq!(g.pass(&p), vec![Event::SteerOff]);
    assert_eq!((g.mode, g.rollc), (Mode::SteerOff, 0.7));
    assert!(g.pass(&p).is_empty());
}

#[test]
fn the_lateral_logic_reverses_the_roll_outside_the_corridor() {
    let speed = VREFER[0][6] * 2.0 * VSAT;
    let r_ref = reference(speed);
    // Target 30 n.mi. to the right; rolling left (K2ROLL +1): reverse.
    let (mut g, p) = final_phase(speed, r_ref.range, 30.0, 0.0);
    g.k2roll = 1.0;
    g.pass(&p);
    let corridor = g.klat * g.vsquare + LATBIAS;
    assert!(g.latang > corridor, "{} {corridor}", g.latang);
    assert_eq!(g.k2roll, -1.0);
    assert!(g.rollc < 0.0, "lift right: {}", g.rollc);
    // Already rolling toward it: kept.
    g.pass(&p);
    assert_eq!(g.k2roll, -1.0);
    // Within the corridor: no reversal.
    let (mut g, p) = final_phase(speed, r_ref.range, 0.5, 0.0);
    g.k2roll = 1.0;
    g.pass(&p);
    assert_eq!(g.k2roll, 1.0);
    // NOSWITCH holds it once.
    let (mut g, p) = final_phase(speed, r_ref.range, 30.0, 0.0);
    g.targeting(&p);
    g.k2roll = 1.0;
    g.noswitch = true;
    g.limit_ld();
    assert_eq!((g.k2roll, g.noswitch), (1.0, false));
    // Full lift away from the target's side: L/DCMINR.
    g.k2roll = -1.0;
    g.latang = 0.001;
    g.l_d = LADPAD;
    g.limit_ld();
    assert!((g.l_d1 - LADPAD * COS15).abs() < 1e-12);
    assert!((g.rollc + acos(COS15)).abs() < 1e-9);
}

#[test]
fn the_entry_attitude_reads_back_its_roll() {
    let (r, v) = state(10.0, 30.0, 300_000.0, 30_000.0, -3.0, 70.0, 0.0);
    for rollc in [0.0, 0.5, -1.2, PI - 0.01] {
        let m = entry_attitude(r, v, rollc, Pad::apollo11().alfa);
        assert!((roll_angle(&m, r, v) - rollc).abs() < 1e-9, "{rollc}");
        // Heat shield (−X) into the wind, 19.94° off it.
        let x = [m[0][0], m[1][0], m[2][0]];
        assert!((norm(x) - 1.0).abs() < 1e-12);
        let off = acos(dot(scale(x, -1.0), unit(v))).to_degrees();
        assert!((off - 19.94).abs() < 1e-6, "{off}");
        assert!(attitude_angle(&m, &m) < 1e-6);
    }
    // ROLLC positive: the lift to the left (the simulation's bank negative).
    let m = entry_attitude(r, v, 0.5, Pad::apollo11().alfa);
    let (u, up, right) = wind_axes(r, v);
    let z = [m[0][2], m[1][2], m[2][2]];
    let lift = sub(z, scale(u, dot(z, u)));
    assert!(dot(lift, right) < 0.0 && dot(lift, up) > 0.0);
    // A small roll shows in the attitude error about body X, mostly.
    let n = entry_attitude(r, v, 0.55, Pad::apollo11().alfa);
    let e = attitude_error(&m, &n);
    assert!(e[0] > 0.04 && e[1].abs() < 0.01, "{e:?}");
}

#[test]
fn the_dap_laws_fire_toward_the_errors() {
    let d = DEG;
    assert_eq!(exo_axis(10.0 * d, 0.0), 1);
    assert_eq!(exo_axis(10.0 * d, 3.0 * d), 0, "coasting at 2-4°/s");
    assert_eq!(exo_axis(10.0 * d, 5.0 * d), -1, "rate limit");
    assert_eq!(exo_axis(1.0 * d, 3.0 * d), -1);
    assert_eq!(exo_axis(1.0 * d, 1.0 * d), 0);
    assert_eq!(exo_axis(-10.0 * d, 3.0 * d), -1);
    // Roll toward the command, braking near it.
    assert_eq!(atmospheric(60.0 * d, 0.0, [0.0; 3])[0], 1);
    assert_eq!(atmospheric(-60.0 * d, 0.0, [0.0; 3])[0], -1);
    assert_eq!(atmospheric(60.0 * d, 19.5 * d, [0.0; 3])[0], 0);
    assert_eq!(atmospheric(6.0 * d, 15.0 * d, [0.0; 3])[0], -1, "braking");
    assert_eq!(atmospheric(2.0 * d, 0.5 * d, [0.0; 3]), [0; 3]);
    // Pitch damped; yaw coordinated with the roll rate (r = p·tan(−20°)).
    let rates = [10.0 * d, 3.0 * d, -10.0 * d * 0.364];
    assert_eq!(atmospheric(0.0, 0.0, rates)[1], -1);
    assert_eq!(atmospheric(0.0, 0.0, rates)[2], 0);
    assert_eq!(atmospheric(0.0, 0.0, [10.0 * d, 0.0, 0.0])[2], -1);
    // Over the top or the short way.
    assert!((roll_error(170.0 * d, -170.0 * d, true) + 20.0 * d).abs() < 1e-12);
    assert!((roll_error(170.0 * d, -170.0 * d, false) - 340.0 * d).abs() < 1e-12);
    // Lift down from the left is −180°, not +180°: no turn through lift up, no spin past it.
    assert!((roll_error(-PI, -86.0 * d, false) + 94.0 * d).abs() < 1e-12);
    assert!((roll_error(-PI, -177.5 * d, false) + 2.5 * d).abs() < 1e-12);
}

/// Apollo 11's entry interface [SRC-08 table 7-VII]: GET and state.
fn apollo11_ei() -> (f64, Vector, Vector) {
    let ei = 195.0 * 3_600.0 + 3.0 * 60.0 + 5.7;
    let (r, v) = state(
        geocentric(-3.19 * DEG).to_degrees(),
        171.96,
        400_000.0,
        36_194.4,
        -6.48,
        50.18,
        ei,
    );
    (ei, r, v)
}

#[test]
fn s61_2_predicts_the_entry_interface() {
    let (ei, r, v) = apollo11_ei();
    let back = conic::kepler_about(
        Conic {
            position: r,
            velocity: v,
        },
        -1_200.0,
        super::super::cmc::MU_EARTH,
    );
    let pad = Pad::apollo11();
    let p = predictions(back.position, back.velocity, ei - 1_200.0, &pad).unwrap();
    assert!((p.vpred - 36_194.4).abs() < 3.0, "{}", p.vpred);
    assert!((p.gammaei + 6.48).abs() < 0.02, "{}", p.gammaei);
    assert!(p.ems_at > ei && p.ems_at < ei + 60.0, "{}", p.ems_at - ei);
    assert!(
        p.vio > p.vpred - 300.0 && p.vio < p.vpred + 300.0,
        "{}",
        p.vio
    );
    assert!(p.rtgo > 1_200.0 && p.rtgo < 1_800.0, "{}", p.rtgo);
    assert!(p.gmax > 0.0 && p.gmax < 20.0, "{}", p.gmax);
    // Already below the entry interface: nothing to predict.
    assert!(predictions(scale(r, 0.99), v, ei, &pad).is_none());
}

/// A point-mass CM through an exponential atmosphere turning with the Earth, steered by the
/// guidance with its bank set at once to −ROLLC: Apollo 11's entry from the entry interface.
/// The events, the final position and time, the peak load (g).
fn fly(pad: &Pad) -> (Guidance, Vec<(f64, Event)>, Vector, f64, f64) {
    let (ei, mut r, mut v) = apollo11_ei();
    let mu = super::super::cmc::MU_EARTH;
    // Mass 5,486 kg, area 12.02 m², CD 1.29, L/D 0.3 (research R4's hypersonic trim).
    let (mass, area, cd) = (5_486.0, 12.02, 1.29);
    let cl = cd * pad.lad;
    let mut g = Guidance::start(pad, &pass(r, v, 0.0, ei));
    let mut events = Vec::new();
    let mut t = ei;
    let h = 0.05;
    let mut sensed = 0.0;
    let mut clock = 0.0;
    let mut peak: f64 = 0.0;
    let accel = |r: Vector, v: Vector, bank: f64| -> (Vector, f64) {
        let rel = sub(v, earth_wind(r, POLE));
        let alt = norm(r) - EARTH_EQUATOR;
        let rho = 1.225 * crate::trig::exp(-alt / 7_000.0);
        let q = 0.5 * rho * dot(rel, rel);
        let (u, up, right) = wind_axes(r, rel);
        let lift = add(scale(up, cos(bank)), scale(right, sin(bank)));
        let aero = add(
            scale(u, -q * cd * area / mass),
            scale(lift, q * cl * area / mass),
        );
        let gravity = scale(r, -mu / norm(r).powi(3));
        (add(aero, gravity), norm(aero))
    };
    while t < ei + 1_500.0 {
        let (a, aero) = accel(r, v, -g.rollc);
        peak = peak.max(aero);
        v = add(v, scale(a, h));
        r = add(r, scale(v, h));
        t += h;
        sensed += aero * h;
        clock += h;
        if clock >= CYCLE - 1e-9 {
            for e in g.pass(&Pass {
                get: t,
                position: r,
                velocity: v,
                sensed,
                dt: clock,
            }) {
                events.push((t - ei, e));
            }
            sensed = 0.0;
            clock = 0.0;
        }
        if g.mode == Mode::SteerOff {
            break;
        }
    }
    (g, events, r, t, peak / 9.806_65)
}

#[test]
fn a_point_mass_entry_flies_apollo_11_to_its_target() {
    let pad = Pad::apollo11();
    let (g, events, r, t, peak) = fly(&pad);
    let names: Vec<Event> = events.iter().map(|e| e.1).collect();
    assert_eq!(names.first(), Some(&Event::P64), "{events:?}");
    assert!(names.contains(&Event::P67), "{events:?}");
    assert_eq!(names.last(), Some(&Event::SteerOff), "{events:?}");
    let (lat, lon) = latitude_longitude(r, t);
    let miss = acos(dot(unit(r), pad.target.at(t))) * NM_PER_RAD;
    assert!(
        miss < 10.0,
        "miss {miss} n.mi. at {lat} {lon}, peak {peak} g, {events:?}"
    );
    assert!(peak > 4.0 && peak < 9.0, "peak {peak} g");
    assert_eq!(g.mode, Mode::SteerOff);
}
