use super::*;

/// Keys a sequence: V, N, E, P (PRO), R (RSET), K (KEY REL), + and − and digits.
pub(crate) fn keys(cmc: &mut Cmc, sequence: &str) {
    for c in sequence.chars() {
        let input = match c {
            'V' => Input::Keycode(0o21),
            'N' => Input::Keycode(0o37),
            'E' => Input::Keycode(0o34),
            'R' => Input::Keycode(0o22),
            'K' => Input::Keycode(0o31),
            '+' => Input::Keycode(0o32),
            '-' => Input::Keycode(0o33),
            'P' => Input::Pro,
            '0' => Input::Keycode(0o20),
            d => Input::Keycode(d.to_digit(10).unwrap() as u8),
        };
        cmc.key(input);
    }
}

fn r(cmc: &Cmc, k: usize) -> String {
    cmc.display().r[k].text()
}

fn vn(cmc: &Cmc) -> (String, String, bool) {
    let d = cmc.display();
    (d.verb.text(), d.noun.text(), d.flashing)
}

/// An Earth orbit: 6,700 km, circular, in the X-Y plane.
fn orbit(cmc: &mut Cmc) {
    let r = 6_700_000.0;
    let v = (MU_EARTH / r).sqrt();
    cmc.uplink(Duration::from_secs(1000), [r, 0.0, 0.0], [0.0, v, 0.0]);
}

fn still(cmc: &mut Cmc, steps: usize) -> Vec<Commands> {
    let sensors = Sensors::default();
    (0..steps)
        .map(|_| cmc.step(Duration::from_millis(20), &sensors))
        .collect()
}

#[test]
fn it_idles_in_p00_and_monitors_n62() {
    let mut cmc = Cmc::new(43_000.0);
    assert_eq!(cmc.display().prog.text(), "00");
    orbit(&mut cmc);
    keys(&mut cmc, "V16N62E");
    still(&mut cmc, 1);
    let v = (MU_EARTH / 6_700_000.0).sqrt() / FT;
    assert_eq!(vn(&cmc), ("16".into(), "62".into(), false));
    assert_eq!(r(&cmc, 0), format!("+{:05}", v.round() as i32));
    assert_eq!(r(&cmc, 1), "+00000");
    let h = ((6_700_000.0 - EARTH_RADIUS) / NM * 10.0).round() as i32;
    assert_eq!(r(&cmc, 2), format!("+{h:05}"));
}

#[test]
fn p30_takes_the_tig_and_the_dv_and_shows_the_apsides() {
    let mut cmc = Cmc::new(43_000.0);
    orbit(&mut cmc);
    keys(&mut cmc, "V37E30E");
    assert_eq!(cmc.program, 30);
    assert_eq!(vn(&cmc), ("06".into(), "33".into(), true));
    keys(&mut cmc, "V25E+00000E+00020E+03000E");
    assert_eq!(vn(&cmc), ("06".into(), "33".into(), true));
    assert_eq!(r(&cmc, 1), "+00020");
    assert_eq!(r(&cmc, 2), "+03000");
    keys(&mut cmc, "P");
    assert_eq!(vn(&cmc), ("06".into(), "81".into(), true));
    keys(&mut cmc, "V25E+01000E+00000E-00050E");
    assert_eq!(r(&cmc, 0), "+01000");
    assert_eq!(r(&cmc, 2), "-00050");
    keys(&mut cmc, "P");
    assert_eq!(vn(&cmc), ("06".into(), "42".into(), true));
    // 100 ft/s prograde raises the apogee, keeps the perigee near the orbit.
    let apo: i32 = r(&cmc, 0)[1..].parse().unwrap();
    let peri: i32 = r(&cmc, 1)[1..].parse().unwrap();
    assert!(apo > peri && peri > 1_700 && peri < 1_800, "{apo} {peri}");
    assert_eq!(r(&cmc, 2), "+01001");
    keys(&mut cmc, "P");
    assert_eq!(cmc.program, 0);
    let t = cmc.target.unwrap();
    assert_eq!(t.tig, Duration::from_secs(20 * 60 + 30));
    assert!((t.dv[0] - 100.0 * FT).abs() < 1e-9 && (t.dv[2] + 5.0 * FT).abs() < 1e-9);
}

#[test]
fn bad_keys_light_opr_err_and_rset_clears_it() {
    let mut cmc = Cmc::new(43_000.0);
    keys(&mut cmc, "V99E");
    assert!(cmc.display().light(Light::OprErr));
    keys(&mut cmc, "R");
    assert!(!cmc.display().light(Light::OprErr));
    keys(&mut cmc, "V37E40E");
    assert!(cmc.display().light(Light::OprErr), "no target");
    keys(&mut cmc, "RV06N77E");
    assert!(!cmc.display().light(Light::OprErr));
    keys(&mut cmc, "V25N33E00");
    assert_eq!(vn(&cmc).0, "25");
    keys(&mut cmc, "E");
    assert!(cmc.display().light(Light::OprErr), "no sign");
    keys(&mut cmc, "V34E");
    assert_eq!(cmc.program, 0);
}

#[test]
fn key_rel_hands_the_dsky_back_to_the_request() {
    let mut cmc = Cmc::new(43_000.0);
    orbit(&mut cmc);
    keys(&mut cmc, "V37E30E");
    keys(&mut cmc, "V16N62E");
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("16".into(), "62".into(), false));
    assert!(cmc.display().light(Light::KeyRel));
    keys(&mut cmc, "P");
    assert!(cmc.display().light(Light::OprErr));
    keys(&mut cmc, "RK");
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("06".into(), "33".into(), true));
}

#[test]
fn p47_counts_the_dv_in_body_axes() {
    let mut cmc = Cmc::new(43_000.0);
    keys(&mut cmc, "V37E47E");
    let sensors = Sensors {
        imu: crate::io::Imu {
            pipa: [10, 0, -5],
            ..Default::default()
        },
        ..Sensors::default()
    };
    for _ in 0..10 {
        cmc.step(Duration::from_millis(20), &sensors);
    }
    assert_eq!(vn(&cmc), ("16".into(), "83".into(), false));
    assert_eq!(
        r(&cmc, 0),
        format!("+{:05}", (100.0 * PULSE / FT * 10.0).round() as i32)
    );
    assert_eq!(
        r(&cmc, 2),
        format!("-{:05}", (50.0 * PULSE / FT * 10.0).round() as i32)
    );
}

/// A rigid docked spacecraft on its own: the jets and the SPS of the simulation's table, the
/// IMU aligned to the inertial axes, for the computer's closed loop.
struct Craft {
    q: [f64; 4],
    w: Vector,
    gimbal: [f64; 2],
    on: bool,
    pipa_fraction: Vector,
}

impl Craft {
    fn new() -> Self {
        Craft {
            q: [1.0, 0.0, 0.0, 0.0],
            w: [0.0; 3],
            gimbal: [0.0; 2],
            on: false,
            pipa_fraction: [0.0; 3],
        }
    }

    fn matrix(&self) -> Matrix {
        let [w, x, y, z] = self.q;
        [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - w * z),
                2.0 * (x * z + w * y),
            ],
            [
                2.0 * (x * y + w * z),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - w * x),
            ],
            [
                2.0 * (x * z - w * y),
                2.0 * (y * z + w * x),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ]
    }

    fn sensors(&self, dv: Vector) -> Sensors {
        let m = self.matrix();
        let (outer, inner, middle) = gimbal_angles(&m);
        Sensors {
            imu: crate::io::Imu {
                cdu: crate::io::Cdu {
                    outer,
                    inner,
                    middle,
                },
                pipa: [
                    (dv[0] / PULSE).round() as i32,
                    (dv[1] / PULSE).round() as i32,
                    (dv[2] / PULSE).round() as i32,
                ],
            },
            ..Sensors::default()
        }
    }

    /// One step with `c`; returns the sensed ΔV, inertial.
    fn step(&mut self, c: &Commands, dt: f64) -> Vector {
        match c.engine {
            Engine::On => self.on = true,
            Engine::Off => self.on = false,
            Engine::NoCommand => {}
        }
        self.gimbal = c.tvc;
        let i = DOCKED_INERTIA;
        let mut torque = [0.0; 3];
        let mut force = [0.0; 3];
        if self.on {
            // The thrust along the biased nozzle; the gimbal alone turns the craft.
            let line = |p: f64, y: f64| [p.cos() * y.cos(), p.cos() * y.sin(), -p.sin()];
            let (p, y) = (self.gimbal[0], self.gimbal[1]);
            let f = scale(line(p + SPS_BIAS[0], y + SPS_BIAS[1]), SPS_THRUST);
            torque = add(
                torque,
                cross([-GIMBAL_ARM, 0.0, 0.0], scale(line(p, y), SPS_THRUST)),
            );
            force = add(force, f);
        }
        let thrust = 100.0 * 4.448_221_615_260_5;
        for n in 1..=16u8 {
            if c.jets.fires(n) {
                let quad = usize::from((n - 1) / 4);
                let radial = [
                    [0.0, 0.0, 1.0],
                    [0.0, 1.0, 0.0],
                    [0.0, 0.0, -1.0],
                    [0.0, -1.0, 0.0],
                ][quad];
                let at = add([-2.0, 0.0, 0.0], scale(radial, 2.0));
                let roll = cross([1.0, 0.0, 0.0], radial);
                let d = match (n - 1) % 4 {
                    0 => [1.0, 0.0, 0.0],
                    1 => [-1.0, 0.0, 0.0],
                    2 => roll,
                    _ => scale(roll, -1.0),
                };
                torque = add(torque, cross(at, scale(d, thrust)));
            }
        }
        for k in 0..3 {
            self.w[k] += torque[k] / i[k] * dt;
        }
        let [w0, x, y, z] = self.q;
        let [p, q, r] = self.w;
        let dq = [
            0.5 * (-x * p - y * q - z * r),
            0.5 * (w0 * p + y * r - z * q),
            0.5 * (w0 * q + z * p - x * r),
            0.5 * (w0 * r + x * q - y * p),
        ];
        for k in 0..4 {
            self.q[k] += dq[k] * dt;
        }
        let n = self.q.iter().map(|v| v * v).sum::<f64>().sqrt();
        self.q = self.q.map(|v| v / n);
        let dv = apply(&self.matrix(), scale(force, dt / DOCKED_MASS));
        let total = add(dv, self.pipa_fraction);
        let counted = total.map(|v| (v / PULSE).round() * PULSE);
        self.pipa_fraction = sub(total, counted);
        counted
    }
}

#[test]
fn p40_turns_to_the_burn_attitude_burns_and_cuts_off_on_vg() {
    let mut cmc = Cmc::new(DOCKED_MASS);
    // Radial position along X, velocity along Y: forward is +Y, down is −X.
    orbit(&mut cmc);
    cmc.target = Some(Target {
        tig: Duration::from_secs(1000 + 600),
        dv: [20.0 * FT, 0.0, 0.0],
    });
    let mut craft = Craft::new();
    keys(&mut cmc, "V37E40E");
    assert_eq!(vn(&cmc), ("50".into(), "18".into(), true));
    keys(&mut cmc, "P");
    let mut dv = [0.0; 3];
    let mut enabled = false;
    let mut ignition = None;
    let mut fired = 0.0;
    for k in 0..40_000 {
        let c = cmc.step(Duration::from_millis(20), &craft.sensors(dv));
        dv = craft.step(&c, 0.02);
        if craft.on {
            fired += 0.02;
            ignition.get_or_insert(k);
        }
        let d = cmc.display();
        if d.flashing && d.verb.text() == "99" && !enabled {
            enabled = true;
            keys(&mut cmc, "P");
        }
        if cmc.burn.is_some_and(|b| b.phase == Phase::Done) {
            break;
        }
    }
    let burn = cmc.burn.expect("burn");
    assert_eq!(burn.phase, Phase::Done);
    assert!(enabled);
    // Turned onto the ΔV (the forward axis, +Y here) before TIG.
    let x = column(&cmc.body(), 0);
    let along = dot(unit(burn.target.dv), [1.0, 0.0, 0.0]);
    assert!(along > 0.99);
    // The direction in stable-member axes is roughly +Y (forward after 600 s on the orbit).
    assert!(x[1].abs() > 0.5 || x[0].abs() > 0.5, "{x:?}");
    let accumulated = burn.accumulated / FT;
    assert!((accumulated - 20.0).abs() < 0.5, "{accumulated}");
    // Apollo 11's residuals: "0.0 and 0.2" [SRC-41]; this short burn leaves as little.
    assert!(norm(burn.vg) / FT < 0.5, "{}", norm(burn.vg) / FT);
    assert!(fired > 2.5 && fired < 3.5, "{fired}");
    assert_eq!(vn(&cmc), ("16".into(), "40".into(), true));
    keys(&mut cmc, "P");
    assert_eq!(vn(&cmc), ("16".into(), "85".into(), true));
    keys(&mut cmc, "P");
    assert_eq!(cmc.program, 0);
    assert!(cmc.last_burn.is_some());
    // The ignition came at TIG: 600 s after the start.
    let at = ignition.unwrap() as f64 * 0.02;
    assert!((at - 600.0).abs() < 0.1, "{at}");
}

#[test]
fn the_helpers_format_and_point() {
    assert_eq!(minutes_seconds(-75.0).text(), "-01 15");
    assert_eq!(minutes_seconds(99_999.0).text(), "+59 59");
    let m = pointing([0.0, 0.0, -1.0], [0.0, 0.0, -1.0]);
    assert!((column(&m, 0)[2] + 1.0).abs() < 1e-12);
    let (o, i, mid) = gimbal_angles(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    assert_eq!((o, i, mid), (0.0, 0.0, 0.0));
    assert_eq!(pair_value(Pair::BLANK), None);
    assert_eq!(jets_for([0; 3]), Jets::NONE);
    assert_eq!(REFERENCE.programs.len(), 14);
}

fn optics_step(cmc: &mut Cmc, optics: crate::io::Optics) -> Commands {
    let sensors = Sensors {
        optics,
        ..Sensors::default()
    };
    cmc.step(Duration::from_millis(20), &sensors)
}

#[test]
fn p52_aligns_on_two_marked_stars_from_the_keyboard() {
    use crate::io::{Optics, OpticsMode};
    let mut cmc = Cmc::new(43_000.0);
    keys(&mut cmc, "V37E52E");
    still(&mut cmc, 1);
    assert_eq!(cmc.display().prog.text(), "52");
    assert_eq!(vn(&cmc), ("04".into(), "06".into(), true));
    assert_eq!((r(&cmc, 0), r(&cmc, 1)), (" 00001".into(), " 00003".into()));
    // An octal load needs no sign; 8 is not an octal digit.
    keys(&mut cmc, "V22E8E");
    assert!(cmc.display().light(Light::OprErr));
    keys(&mut cmc, "RV22E3E");
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("04".into(), "06".into(), true));
    keys(&mut cmc, "P");
    still(&mut cmc, 1);
    assert_eq!(
        (vn(&cmc), r(&cmc, 0)),
        (("50".into(), "25".into(), true), " 00015".into())
    );
    keys(&mut cmc, "E");
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("01".into(), "70".into(), true));
    let mut taken = Vec::new();
    for (code, shaft) in [("36", 0.3), ("37", 1.2)] {
        keys(&mut cmc, &format!("V21E{code}E"));
        still(&mut cmc, 1);
        assert_eq!(r(&cmc, 0), format!(" 000{code}"));
        keys(&mut cmc, "P");
        let driven = (0..30).any(|_| {
            let c = optics_step(
                &mut cmc,
                Optics {
                    mode: OpticsMode::Cmc,
                    ..Optics::default()
                },
            );
            c.optics != [0.0; 2]
        });
        assert_eq!(vn(&cmc), ("06".into(), "92".into(), false));
        assert!(driven, "within 480 ms");
        let manual = Optics {
            shaft,
            trunnion: 0.4,
            mode: OpticsMode::Manual,
            ..Optics::default()
        };
        optics_step(&mut cmc, manual);
        assert_eq!(vn(&cmc), ("51".into(), "  ".into(), true));
        optics_step(
            &mut cmc,
            Optics {
                mark: true,
                ..manual
            },
        );
        assert_eq!(r(&cmc, 0), " 00016");
        keys(&mut cmc, "P");
        still(&mut cmc, 1);
        assert_eq!(vn(&cmc), ("01".into(), "71".into(), true));
        taken.push(shaft);
        keys(&mut cmc, "P");
        still(&mut cmc, 1);
    }
    assert_eq!(vn(&cmc), ("06".into(), "05".into(), true));
    keys(&mut cmc, "P");
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("06".into(), "93".into(), true));
    let angles = cmc.p52.unwrap().torquing;
    assert_eq!(
        r(&cmc, 0),
        format!(
            "{:+06}",
            (angles[0].to_degrees() * 1000.0)
                .round()
                .clamp(-99_999.0, 99_999.0) as i32
        )
    );
    keys(&mut cmc, "P");
    let mut sum = [0.0; 3];
    for _ in 0..20_000 {
        let c = still(&mut cmc, 1)[0];
        for k in 0..3 {
            sum[k] += c.gyro[k];
        }
        if cmc.p52.is_some_and(|p| p.stage == p52::Stage::Again) {
            break;
        }
    }
    for k in 0..3 {
        assert!((sum[k] - angles[k]).abs() < 1e-9);
    }
    assert_eq!(
        (vn(&cmc), r(&cmc, 0)),
        (("50".into(), "25".into(), true), " 00014".into())
    );
    keys(&mut cmc, "E");
    still(&mut cmc, 1);
    assert_eq!(cmc.program, 0);
    assert!(cmc.p52.is_none());
    assert_eq!(taken.len(), 2);
}

// ---- Entry (APS-105) ------------------------------------------------------------------------

/// Apollo 11's entry interface [SRC-08 table 7-VII] coasted back `before` seconds: the GET and
/// the state in the reference frame (the REFSMMAT is the identity here).
fn entry_state(before: f64) -> (f64, Vector, Vector) {
    use crate::trig::{cos, sin};
    let ei = 195.0 * 3_600.0 + 3.0 * 60.0 + 5.7;
    let d = std::f64::consts::PI / 180.0;
    let lat = entry::geocentric(-3.19 * d);
    let angle = entry::gmst(ei) + 171.96 * d;
    let up = [cos(lat) * cos(angle), cos(lat) * sin(angle), sin(lat)];
    let east = [-sin(angle), cos(angle), 0.0];
    let north = [-sin(lat) * cos(angle), -sin(lat) * sin(angle), cos(lat)];
    let (g, h) = (-6.48 * d, 50.18 * d);
    let horizontal = add(scale(north, cos(h)), scale(east, sin(h)));
    let v = scale(
        add(scale(up, sin(g)), scale(horizontal, cos(g))),
        36_194.4 * FT,
    );
    let r = scale(up, entry::EARTH_EQUATOR + 400_000.0 * FT);
    let back = conic::kepler_about(
        Conic {
            position: r,
            velocity: v,
        },
        -before,
        MU_EARTH,
    );
    (ei - before, back.position, back.velocity)
}

/// The sensors with the CDUs on the body-to-stable matrix `m` and `pipa` pulses.
fn entry_sensors(m: &Matrix, pipa: [i32; 3]) -> Sensors {
    let (outer, inner, middle) = gimbal_angles(m);
    Sensors {
        imu: crate::io::Imu {
            cdu: crate::io::Cdu {
                outer,
                inner,
                middle,
            },
            pipa,
        },
        ..Sensors::default()
    }
}

/// The entry attitude at the computer's state with roll `rollc`.
fn trim(cmc: &Cmc, rollc: f64) -> Matrix {
    let n = cmc.nav.unwrap();
    let relative = sub(n.velocity, entry::earth_wind(n.position, [0.0, 0.0, 1.0]));
    entry::entry_attitude(n.position, relative, rollc, cmc.entry_pad.alfa)
}

/// The drag's PIPA pulses for a step at about 0.6 g, against the velocity.
fn drag_pulses(cmc: &Cmc) -> [i32; 3] {
    let u = unit(cmc.nav.unwrap().velocity);
    [
        (-2.0 * u[0]).round() as i32,
        (-2.0 * u[1]).round() as i32,
        (-2.0 * u[2]).round() as i32,
    ]
}

/// Steps of 20 ms with the CDUs on the entry attitude at `rollc` and `pipa` pulses.
fn entry_steps(cmc: &mut Cmc, steps: usize, rollc: f64, drag: bool) -> Commands {
    let mut last = Commands::default();
    for _ in 0..steps {
        let m = trim(cmc, rollc);
        let pipa = if drag { drag_pulses(cmc) } else { [0; 3] };
        last = cmc.step(Duration::from_millis(20), &entry_sensors(&m, pipa));
    }
    last
}

/// P61 to P63 with the crew's PROs, the CM on its entry attitude.
fn to_p63(cmc: &mut Cmc) {
    let (get, position, velocity) = entry_state(120.0);
    cmc.uplink(Duration::from_secs_f64(get), position, velocity);
    keys(cmc, "V37E61EPPPP");
    // The CM on its entry attitude when the crew proceeds to the turn: P63 at once.
    entry_steps(cmc, 1, 0.0, false);
    keys(cmc, "P");
    entry_steps(cmc, 1, 0.0, false);
}

#[test]
fn p61_shows_the_target_the_predictions_and_the_ems_data() {
    let mut cmc = Cmc::new(5_500.0);
    keys(&mut cmc, "V37E61E");
    assert!(cmc.display().light(Light::OprErr), "no state vector");
    keys(&mut cmc, "R");
    let (get, position, velocity) = entry_state(1_200.0);
    cmc.uplink(Duration::from_secs_f64(get), position, velocity);
    keys(&mut cmc, "V37E61E");
    still(&mut cmc, 1);
    assert_eq!(cmc.display().prog.text(), "61");
    assert_eq!(vn(&cmc), ("06".into(), "61".into(), true));
    assert_eq!(
        (r(&cmc, 0), r(&cmc, 1), r(&cmc, 2)),
        ("+01332".into(), "-16915".into(), "-00001".into())
    );
    // The crew loads lift down, then lift up again.
    keys(&mut cmc, "V25E+01332E-16915E+00001E");
    assert_eq!(cmc.reentry.as_ref().unwrap().pad.headsup, 1);
    keys(&mut cmc, "V25E+01332E-16915E-00001E");
    assert_eq!(cmc.reentry.as_ref().unwrap().pad.headsup, -1);
    keys(&mut cmc, "P");
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("06".into(), "60".into(), true));
    let vpred: i32 = r(&cmc, 1)[1..].parse().unwrap();
    assert!((vpred - 36_194).abs() < 10, "{vpred}");
    assert_eq!(r(&cmc, 2), "-00648");
    keys(&mut cmc, "P");
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("06".into(), "63".into(), true));
    let rtgo: i32 = r(&cmc, 0)[1..].parse().unwrap();
    assert!(rtgo > 12_000 && rtgo < 18_000, "{rtgo}");
    assert!(r(&cmc, 2).starts_with("-20 "), "{}", r(&cmc, 2));
    keys(&mut cmc, "P");
    still(&mut cmc, 1);
    assert_eq!(cmc.display().prog.text(), "62");
}

#[test]
fn p62_asks_for_separation_then_turns_to_the_entry_attitude() {
    let mut cmc = Cmc::new(5_500.0);
    let (get, position, velocity) = entry_state(1_200.0);
    cmc.uplink(Duration::from_secs_f64(get), position, velocity);
    keys(&mut cmc, "V37E62E");
    still(&mut cmc, 1);
    assert_eq!(cmc.display().prog.text(), "62");
    assert_eq!(
        (vn(&cmc), r(&cmc, 0)),
        (("50".into(), "25".into(), true), " 00041".into())
    );
    assert!(!cmc.reentry.as_ref().unwrap().dap_on);
    // PRO: the entry DAP holds the attitude; V06N61 again.
    keys(&mut cmc, "P");
    let c = still(&mut cmc, 10);
    assert!(cmc.reentry.as_ref().unwrap().dap_on);
    assert_eq!(c[9].jets, Jets::NONE, "holding the attitude it has");
    assert_eq!(vn(&cmc), ("06".into(), "61".into(), true));
    // PRO: the turn, V06N22 the desired gimbal angles; far from it, the jets fire.
    keys(&mut cmc, "P");
    let c = still(&mut cmc, 10);
    assert_eq!(vn(&cmc), ("06".into(), "22".into(), false));
    let (o, i, m) = gimbal_angles(&trim(&cmc, 0.0));
    assert_eq!(
        (r(&cmc, 0), r(&cmc, 1), r(&cmc, 2)),
        (
            format!("+{:05}", (degrees360(o) * 100.0).round() as i32),
            format!("+{:05}", (degrees360(i) * 100.0).round() as i32),
            format!("+{:05}", (degrees360(m) * 100.0).round() as i32),
        )
    );
    assert_ne!(c[9].jets, Jets::NONE);
    assert_eq!(cmc.program, 62);
    // On the entry attitude, within 45°: P63 after 21 s.
    entry_steps(&mut cmc, 21 * 50 + 5, 0.0, false);
    assert_eq!(cmc.display().prog.text(), "63");
    assert_eq!(vn(&cmc), ("06".into(), "64".into(), false));
}

#[test]
fn p63_waits_for_005_g_then_p64_steers() {
    let mut cmc = Cmc::new(5_500.0);
    to_p63(&mut cmc);
    assert_eq!(cmc.display().prog.text(), "63");
    assert_eq!(vn(&cmc), ("06".into(), "64".into(), false));
    // On the entry attitude, no drag: no jets, still P63.
    let c = entry_steps(&mut cmc, 150, 0.0, false);
    assert_eq!(c.jets, Jets::NONE);
    assert_eq!(cmc.program, 63);
    // Two minutes before the entry interface: the 1,500 n.mi. of the entry and some 700 more.
    let rtgo: i32 = r(&cmc, 2)[1..].parse().unwrap();
    assert!(rtgo > 18_000 && rtgo < 27_000, "{rtgo}");
    // Drag above 0.05 g for a guidance cycle: P64, V06N74.
    entry_steps(&mut cmc, 120, 0.0, true);
    assert_eq!(cmc.display().prog.text(), "64");
    assert_eq!(vn(&cmc), ("06".into(), "74".into(), false));
    let g: i32 = r(&cmc, 2)[1..].parse().unwrap();
    assert!(g > 30 && g < 120, "{g}");
}

#[test]
fn the_entry_dap_rolls_toward_rollc() {
    let mut cmc = Cmc::new(5_500.0);
    to_p63(&mut cmc);
    entry_steps(&mut cmc, 120, 0.0, true);
    assert_eq!(cmc.program, 64);
    let rollc = cmc.reentry.as_ref().unwrap().rollc();
    let d = std::f64::consts::PI / 180.0;
    // Rolled 30° short of ROLLC: positive roll jets (3 and 11); past it: negative (4, 12).
    let c = entry_steps(&mut cmc, 20, rollc - 30.0 * d, true);
    assert!(c.jets.fires(3) && c.jets.fires(11), "{:?}", c.jets);
    let c = entry_steps(&mut cmc, 20, rollc + 30.0 * d, true);
    assert!(c.jets.fires(4) && c.jets.fires(12), "{:?}", c.jets);
    // On it: no roll jet.
    let c = entry_steps(&mut cmc, 20, rollc, true);
    assert!(!(c.jets.fires(3) || c.jets.fires(4)), "{:?}", c.jets);
}

#[test]
fn the_entry_ends_on_a_flashing_v16n67() {
    let mut cmc = Cmc::new(5_500.0);
    to_p63(&mut cmc);
    entry_steps(&mut cmc, 120, 0.0, true);
    let e = cmc.reentry.as_mut().unwrap();
    e.program = 67;
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("06".into(), "66".into(), false));
    let e = cmc.reentry.as_mut().unwrap();
    e.program = 65;
    e.n69 = true;
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("16".into(), "69".into(), true));
    keys(&mut cmc, "P");
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("06".into(), "74".into(), false));
    cmc.reentry.as_mut().unwrap().stage = entry::Stage::Ended;
    still(&mut cmc, 1);
    assert_eq!(vn(&cmc), ("16".into(), "67".into(), true));
    let (lat, lon) = cmc.latitude_longitude().unwrap();
    assert_eq!(r(&cmc, 1), format!("{:+06}", (lat * 100.0).round() as i32));
    assert_eq!(r(&cmc, 2), format!("{:+06}", (lon * 100.0).round() as i32));
    keys(&mut cmc, "P");
    let c = still(&mut cmc, 1);
    assert_eq!(cmc.program, 0);
    assert!(cmc.reentry.is_none());
    assert_eq!(c[0].jets, Jets::NONE, "the entry DAP off");
}

/// A lunar orbit: 60 n.mi. circular, in the X-Y plane (APS-122).
fn lunar_orbit(cmc: &mut Cmc) -> f64 {
    let r = MOON_RADIUS + 60.0 * NM;
    let v = (MU_MOON / r).sqrt();
    cmc.uplink_about(
        Duration::from_secs(1000),
        [r, 0.0, 0.0],
        [0.0, v, 0.0],
        Primary::Moon,
    );
    r
}

#[test]
fn about_the_moon_it_navigates_on_lunar_gravity_and_shows_lunar_altitudes() {
    let mut cmc = Cmc::new(43_000.0);
    let r = lunar_orbit(&mut cmc);
    assert_eq!(cmc.primary, Primary::Moon);
    // A tenth of a revolution coasted on its own average-G stays on the circle.
    let period = std::f64::consts::TAU * (r * r * r / MU_MOON).sqrt();
    let steps = (period / 10.0 / 0.02) as usize;
    still(&mut cmc, steps);
    let nav = cmc.nav.unwrap();
    assert!(
        (norm(nav.position) - r).abs() < 20.0,
        "{}",
        norm(nav.position) - r
    );
    // The coast to TIG agrees with the integration.
    let ahead = cmc.coasted(cmc.clock + Duration::from_secs(600)).unwrap();
    assert!((norm(ahead.position) - r).abs() < 20.0);
    keys(&mut cmc, "V16N62E");
    still(&mut cmc, 1);
    assert_eq!(r_text(&cmc, 2), "+00600");
}

fn r_text(cmc: &Cmc, k: usize) -> String {
    r(cmc, k)
}

#[test]
fn p30_shows_lunar_apsides_about_the_moon() {
    let mut cmc = Cmc::new(43_000.0);
    lunar_orbit(&mut cmc);
    keys(&mut cmc, "V37E30E");
    keys(&mut cmc, "V25E+00000E+00020E+03000E");
    keys(&mut cmc, "P");
    // 100 ft/s retrograde: the perilune drops, the apolune stays at the orbit.
    keys(&mut cmc, "V25E-01000E+00000E+00000E");
    keys(&mut cmc, "P");
    assert_eq!(vn(&cmc), ("06".into(), "42".into(), true));
    let apo: i32 = r(&cmc, 0)[1..].parse().unwrap();
    let peri: i32 = r(&cmc, 1)[1..].parse().unwrap();
    assert!((apo - 600).abs() <= 2, "{apo}");
    // About 75 n.mi. lower on the far side: lunar orbits are sensitive.
    assert!(peri > 50 && peri < 250, "{peri}");
}

#[test]
fn the_vg_at_ignition_turns_forward_by_half_the_burn_s_arc() {
    // Retrograde 900 m/s in a 60 n.mi. lunar orbit, 43.5 t: the arc is ω·m·ΔV/F.
    let r = MOON_RADIUS + 60.0 * NM;
    let v = (MU_MOON / r).sqrt();
    let (position, velocity) = ([r, 0.0, 0.0], [0.0, v, 0.0]);
    let mass = 43_500.0;
    let vg = vg_at_ignition([0.0, -900.0, 0.0], position, velocity, mass);
    assert!((norm(vg) - 900.0).abs() < 1e-9);
    let arc = v / r * mass * 900.0 / SPS_THRUST;
    // Turned toward the outward radial (+X), as Comanche's ΔVP × UP.
    let angle = crate::trig::atan2(vg[0], -vg[1]);
    assert!((angle - arc / 2.0).abs() < 1e-9, "{angle} {arc}");
    // The part across the plane is kept.
    let vg = vg_at_ignition([0.0, -900.0, 50.0], position, velocity, mass);
    assert!((vg[2] - 50.0).abs() < 1e-9);
}
