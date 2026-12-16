//! The LM wiring, on a blank rope: what each sensor puts in, what each channel commands.

use std::f64::consts::PI;
use std::time::Duration;

use super::*;
use crate::Agc;
use crate::emulator::Computer;
use crate::io::{Cdu, Clicks, Crew, Deflection, Imu, LandingRadar};

/// A rope that idles without tripping an alarm, leaving the channels to the tests: a loop that
/// reads NEWJOB, every interrupt resumed, and T5RUPT every 20 ms.
fn blank() -> Computer {
    let mut fixed = Box::new([[0; 1024]; 36]);
    let bank = &mut fixed[2]; // 04000–05777
    bank[0] = 0o14054; // TCF IDLE
    for vector in (4..=0o50).step_by(4) {
        bank[vector] = 0o50017; // RESUME
    }
    bank[0o10] = 0o34056; // T5RUPT: CA 2COUNTS
    bank[0o11] = 0o54030; //         TS TIME5
    bank[0o12] = 0o50017; //         RESUME
    bank[0o54] = 0o30067; // IDLE:   CA NEWJOB
    bank[0o55] = 0o14054; //         TCF IDLE
    bank[0o56] = 0o37776; // 2COUNTS
    let mut agc = Computer::new(fixed);
    agc.cpu_mut().set_erasable(0, 0o30, 0o37776);
    agc
}

fn sense(agc: &mut Computer, sensors: &Sensors) -> Commands {
    agc.step(Duration::from_millis(20), sensors)
}

#[test]
fn imu_angles_and_pipa_pulses_reach_their_counters() {
    let mut agc = blank();
    let sensors = Sensors {
        imu: Imu {
            cdu: Cdu {
                outer: PI / 2.0,
                inner: -PI / 4.0,
                middle: 0.001,
            },
            pipa: [5, -3, 0],
        },
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    // 6,400 pulses a second: 8192 of them take 1.28 s.
    assert!(agc.cpu().erasable(0, 0o32) < 0o20000);
    let still = Sensors {
        imu: Imu {
            pipa: [0; 3],
            ..sensors.imu
        },
        ..sensors
    };
    for _ in 0..70 {
        sense(&mut agc, &still);
    }
    let cpu = agc.cpu();
    assert_eq!(cpu.restarts(), 0);
    assert_eq!(cpu.erasable(0, 0o32), 0o20000, "90° is 2^13 counts");
    assert_eq!(cpu.erasable(0, 0o33), 0o70000, "−45°, two's complement");
    assert_eq!(cpu.erasable(0, 0o34), 5);
    assert_eq!(cpu.peek(0o37), 5);
    assert_eq!(cpu.peek(0o40), 0o177774, "−3");
    // A second step sends only the change; the PIPAs count on.
    let turned = Sensors {
        imu: Imu {
            cdu: Cdu {
                outer: PI / 2.0 + 0.001,
                ..sensors.imu.cdu
            },
            pipa: [1, 0, 0],
        },
        ..sensors
    };
    sense(&mut agc, &turned);
    assert_eq!(agc.cpu().erasable(0, 0o32), 0o20005);
    assert_eq!(agc.cpu().peek(0o37), 6);
}

#[test]
fn switches_and_radar_status_reach_channels_30_31_and_33() {
    let mut agc = blank();
    let sensors = Sensors {
        crew: Crew {
            engine_armed: true,
            auto_throttle: true,
            lgc_in_control: true,
            mode_select_pgncs: true,
            mode_control: ModeControl::Auto,
            rhc: Deflection {
                roll: 3,
                ..Deflection::default()
            },
            ..Crew::default()
        },
        radar: LandingRadar {
            range_good: true,
            velocity_good: true,
            position: RadarPosition::Two,
            ..LandingRadar::default()
        },
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    let cpu = agc.cpu();
    // Inverted: present signals read 0.
    assert_eq!(
        cpu.channel(0o30) & 0o41475,
        0o11,
        "the aborts absent, the rest present"
    );
    assert_eq!(cpu.channel(0o31) & 0o70000, 0o10000, "AUTO, out of detent");
    assert_eq!(
        cpu.channel(0o33) & 0o760,
        0o440,
        "range and velocity good, position 2, high scale"
    );
}

#[test]
fn a_landing_radar_read_fills_rnrad_and_interrupts() {
    let mut agc = blank();
    let radar = LandingRadar {
        altitude: 1000.0 * FT,
        velocity: [-6.44 * FT, 12.12 * FT, 0.0],
        low_scale: false,
        ..LandingRadar::default()
    };
    let sensors = Sensors {
        radar,
        ..Sensors::default()
    };
    let read = |agc: &mut Computer, select: u16| {
        let ch13 = agc.cpu().channel(0o13);
        agc.cpu_mut()
            .set_channel(0o13, ch13 & !0o17 | 0o10 | select);
        for _ in 0..5 {
            sense(agc, &sensors);
        }
        assert_eq!(agc.cpu().channel(0o13) & 0o10, 0, "activity over");
        agc.cpu().erasable(0, 0o46)
    };
    assert_eq!(
        read(&mut agc, 4),
        12_298,
        "VX: −6.44 ft/s at −0.644 ft/s a count"
    );
    assert_eq!(read(&mut agc, 5), 12_298, "VY: 12.12 ft/s at 1.212");
    assert_eq!(read(&mut agc, 6), 12_288, "VZ: none");
    assert_eq!(read(&mut agc, 7), 232, "altitude, high scale: 1000 / 4.316");
}

#[test]
fn rate_of_descent_and_minimum_impulse_clicks_are_held_bits() {
    let mut agc = blank();
    let clicks = Sensors {
        crew: Crew {
            rod_clicks: -2,
            rhc_clicks: Clicks {
                yaw: 1,
                ..Clicks::default()
            },
            ..Crew::default()
        },
        ..Sensors::default()
    };
    sense(&mut agc, &clicks);
    assert_eq!(agc.cpu().channel(0o16), 0o100, "DESCENT−");
    assert_eq!(agc.cpu().channel(0o31) & 0o77, 0o73, "+yaw held low");
    for _ in 0..4 {
        sense(&mut agc, &Sensors::default());
    }
    assert_eq!(agc.cpu().channel(0o16), 0o100, "the second click");
    for _ in 0..6 {
        sense(&mut agc, &Sensors::default());
    }
    assert_eq!(agc.cpu().channel(0o16), 0, "all sent");
    assert_eq!(agc.cpu().channel(0o31) & 0o77, 0o77, "released");
}

#[test]
fn a_hand_controller_read_counts_the_deflection() {
    let mut agc = blank();
    let ch13 = agc.cpu().channel(0o13);
    agc.cpu_mut().set_channel(0o13, ch13 | 0o600);
    let sensors = Sensors {
        crew: Crew {
            rhc: Deflection {
                roll: -7,
                pitch: 42,
                yaw: 1,
            },
            ..Crew::default()
        },
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    let cpu = agc.cpu();
    assert_eq!(cpu.channel(0o13) & 0o600, 0o200, "read started");
    assert_eq!(
        [cpu.peek(0o42), cpu.peek(0o43), cpu.peek(0o44)],
        [42, 0o177770, 1]
    );
}

/// Sets output channel bits and counters as the program would, then takes one step's commands.
fn commanded(agc: &mut Computer, channels: &[(u16, u16)], counters: &[(u16, u16)]) -> Commands {
    for &(channel, word) in channels {
        agc.cpu_mut().set_channel(channel, word);
    }
    for &(counter, word) in counters {
        agc.cpu_mut().set_erasable(0, usize::from(counter), word);
    }
    agc.spacecraft.command(&mut agc.cpu)
}

#[test]
fn engine_throttle_trim_and_radar_position_commands() {
    let mut agc = blank();
    let commands = commanded(
        &mut agc,
        &[(0o11, 0o10000), (0o12, 0o14400), (0o14, 0o10)],
        &[(THRUST, 3467)],
    );
    assert_eq!(commands.engine, Engine::On);
    let expected = 0.1 + 43_454.676_9 / RATED_THRUST;
    assert!(
        (commands.thrust - expected.min(1.0)).abs() < 1e-9,
        "{}",
        commands.thrust
    );
    assert_eq!(
        commands.trim,
        TrimDrive {
            pitch: Trim::Minus,
            roll: Trim::Plus
        }
    );
    assert!(commands.radar_position2);
    // Throttling down: a negative count, ones' complement.
    let commands = commanded(&mut agc, &[], &[(THRUST, !3000 & 0o77777)]);
    assert!((commands.thrust - (0.1 + 467.0 * THRUST_PULSE / RATED_THRUST)).abs() < 1e-9);
    assert_eq!(agc.cpu().erasable(0, usize::from(THRUST)), 0, "taken");
    // Full throttle stops at FMAXODD: the throttle comes back down from the stop.
    commanded(&mut agc, &[], &[(THRUST, 4096)]);
    commanded(&mut agc, &[], &[(THRUST, 4096)]);
    let commands = commanded(&mut agc, &[], &[(THRUST, !(3841 - 1000) & 0o77777)]);
    let expected = 0.1 + (1000.0 - 373.0) * THRUST_PULSE / RATED_THRUST;
    assert!(
        (commands.thrust - expected).abs() < 1e-9,
        "{}",
        commands.thrust
    );
    // And at the minimum.
    let commands = commanded(&mut agc, &[], &[(THRUST, !5000 & 0o77777)]);
    assert!((commands.thrust - 0.1).abs() < 1e-9);
    // ENGINE OFF resets the throttle.
    let commands = commanded(&mut agc, &[(0o11, 0o20000)], &[]);
    assert_eq!(commands.engine, Engine::Off);
    assert!((commands.thrust - 0.1).abs() < 1e-9);
}

#[test]
fn channels_5_and_6_fire_the_jets() {
    let mut agc = blank();
    let commands = commanded(&mut agc, &[(0o5, 0o201), (0o6, 0o102)], &[]);
    let fired: Vec<u8> = (1..=16).filter(|&n| commands.jets.fires(n)).collect();
    assert_eq!(fired, vec![1, 3, 4, 14]);
}

#[test]
fn needles_and_landing_analog_displays_take_their_counters() {
    let mut agc = blank();
    agc.step(
        Duration::from_millis(20),
        &Sensors {
            crew: Crew {
                mode_select_pgncs: true,
                ..Crew::default()
            },
            ..Sensors::default()
        },
    );
    let commands = commanded(
        &mut agc,
        &[(0o12, 0o42), (0o14, 0o76004)],
        &[
            (CDUXCMD, 100),
            (CDUXCMD + 1, !500 & 0o77777),
            (CDUXCMD + 2, 3),
            (CDUTCMD, 7),
            (CDUTCMD + 1, !9 & 0o77777),
            (ALTM, 1234),
        ],
    );
    assert_eq!(commands.needles, [100, -384, 3], "summed, limited");
    assert_eq!(
        commands.cross_pointer,
        Some(CrossPointerDrive {
            forward: -9,
            lateral: 7
        })
    );
    assert_eq!(
        commands.altitude_meter,
        Some(AltitudeMeter {
            altitude: 1234,
            rate: 0
        })
    );
    let commands = commanded(&mut agc, &[(0o14, 0o6)], &[(ALTM, 0o40000 | 20)]);
    assert_eq!(
        commands.altitude_meter,
        Some(AltitudeMeter {
            altitude: 1234,
            rate: 20
        }),
        "a climb"
    );
    let commands = commanded(&mut agc, &[], &[(ALTM, 20)]);
    assert_eq!(
        commands.altitude_meter.map(|m| m.rate),
        Some(-20),
        "a descent"
    );
    // Error counters disabled: the needles centre.
    assert_eq!(commanded(&mut agc, &[(0o12, 0)], &[]).needles, [0; 3]);
}

#[test]
fn the_rendezvous_radar_cdus_steal_cycles_when_jittering() {
    let mut agc = blank();
    agc.set_radar_cdu_jitter(true);
    assert!(agc.radar_cdu_jitter());
    let before = agc.cpu().cycles();
    sense(&mut agc, &Sensors::default());
    let cycles = agc.cpu().cycles() - before;
    assert_eq!(agc.cpu().restarts(), 0);
    // 12,800 pulses a second over 20 ms: 256 pulses, each a stolen cycle, the counters back
    // where they were.
    let (t, s) = (agc.cpu().erasable(0, 0o35), agc.cpu().erasable(0, 0o36));
    assert!(t <= 1 && s <= 1, "{t} {s}");
    assert!((1_700..1_720).contains(&cycles), "{cycles}");
    agc.set_radar_cdu_jitter(false);
    assert!(!agc.radar_cdu_jitter());
}
