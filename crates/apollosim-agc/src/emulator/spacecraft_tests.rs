//! The LM wiring, on a blank rope: what each sensor puts in, what each channel commands.

use std::f64::consts::PI;
use std::time::Duration;

use super::*;
use crate::Agc;
use crate::emulator::Computer;
use crate::io::{Cdu, Clicks, Crew, Deflection, Imu, LandingRadar, ModeControl, Translation};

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

fn rr(agc: &mut Computer) -> crate::io::RendezvousRadar {
    let _ = agc;
    crate::io::RendezvousRadar {
        shaft: -PI / 4.0,
        trunnion: PI / 8.0,
        range: 10.0 * 1852.0,
        range_rate: -30.0 * FT,
        data_good: true,
        high_scale: false,
        auto: true,
    }
}

#[test]
fn the_rendezvous_radar_reaches_its_counters_and_channels() {
    let mut agc = blank();
    let sensors = Sensors {
        rendezvous_radar: rr(&mut agc),
        ..Sensors::default()
    };
    for _ in 0..60 {
        sense(&mut agc, &sensors);
    }
    let cpu = agc.cpu();
    assert_eq!(cpu.erasable(0, 0o35), 0o4000, "trunnion 22.5°: 2^12 counts");
    assert_eq!(
        cpu.erasable(0, 0o36),
        0o70000,
        "shaft −45°, two's complement"
    );
    assert_eq!(
        cpu.channel(0o33) & 0o16,
        0,
        "LGC mode, low scale, data good"
    );
    assert_eq!(cpu.channel(0o30) & 0o100, 0o100, "the radar CDUs good");
    // Zeroed while channel 12 bit 1 is set, then counting up again.
    agc.cpu_mut().set_channel(0o12, 0o1);
    sense(&mut agc, &sensors);
    assert_eq!(agc.cpu().erasable(0, 0o35), 0);
    agc.cpu_mut().set_channel(0o12, 0);
    for _ in 0..60 {
        sense(&mut agc, &sensors);
    }
    assert_eq!(agc.cpu().erasable(0, 0o35), 0o4000);
    // Out of LGC mode: the bits say so, the counters stay.
    let off = Sensors {
        rendezvous_radar: crate::io::RendezvousRadar {
            auto: false,
            data_good: false,
            high_scale: true,
            ..sensors.rendezvous_radar
        },
        ..sensors
    };
    sense(&mut agc, &off);
    assert_eq!(agc.cpu().channel(0o33) & 0o16, 0o16);
}

#[test]
fn rendezvous_radar_reads_give_range_and_range_rate() {
    let mut agc = blank();
    let sensors = Sensors {
        rendezvous_radar: rr(&mut agc),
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
    // 10 n.mi. = 60,761 ft at 9.38 ft a count.
    assert_eq!(read(&mut agc, 1), 6478);
    // Closing at 30 ft/s: 17,000 + 30 / 0.6278.
    assert_eq!(read(&mut agc, 2), 17_048);
}

#[test]
fn the_error_counters_drive_the_antenna_in_lgc_mode() {
    let mut agc = blank();
    let sensors = Sensors {
        rendezvous_radar: rr(&mut agc),
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    // Error counters enabled, track enabled, both axes driven.
    let c = commanded(
        &mut agc,
        &[(0o12, 0o20002), (0o14, 0o6000)],
        &[(0o53, 100), (0o54, 0o77777 - 50)],
    );
    let d = c.rendezvous_radar;
    assert!(d.error_counters && d.track);
    assert!((d.trunnion_rate - 100.0 * RR_RATE_PULSE).abs() < 1e-12);
    assert!((d.shaft_rate + 50.0 * RR_RATE_PULSE).abs() < 1e-12);
    // They sum, up to the limit; the X-pointer is not driven.
    let c = commanded(&mut agc, &[], &[(0o53, 500)]);
    assert!((c.rendezvous_radar.trunnion_rate - 384.0 * RR_RATE_PULSE).abs() < 1e-12);
    assert_eq!(c.cross_pointer, None);
    // Disabled: no rate.
    let c = commanded(&mut agc, &[(0o12, 0)], &[]);
    assert_eq!(c.rendezvous_radar.trunnion_rate, 0.0);
    assert!(!c.rendezvous_radar.track);
}

#[test]
fn the_translation_controller_reaches_channel_31() {
    let mut agc = blank();
    let sensors = Sensors {
        crew: Crew {
            thc: crate::io::Translation { x: 1, y: -1, z: 0 },
            ..Crew::default()
        },
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    assert_eq!(agc.cpu().channel(0o31) & 0o7700, 0o7700 & !0o100 & !0o1000);
    let sensors = Sensors {
        crew: Crew {
            thc: crate::io::Translation { x: -1, y: 0, z: 1 },
            ..Crew::default()
        },
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    assert_eq!(agc.cpu().channel(0o31) & 0o7700, 0o7700 & !0o200 & !0o2000);
}

fn csm() -> Computer {
    let mut agc = blank();
    agc.wire_csm();
    agc
}

#[test]
fn the_csm_senses_channels_30_and_31_from_its_switches() {
    let mut agc = csm();
    let mut sensors = Sensors::default();
    sense(&mut agc, &sensors);
    let ch30 = agc.cpu().channel(0o30);
    // Inverted: SPS ready, liftoff, guidance release, ISS operate, temperature in limits.
    for bit in [0o4, 0o20, 0o40, 0o400, 0o1000, 0o40000] {
        assert_eq!(ch30 & bit, 0, "{bit:o}");
    }
    assert_eq!(
        agc.cpu().channel(0o31) & 0o70000,
        0o70000,
        "no mode: all high"
    );
    sensors.crew = Crew {
        mode_control: ModeControl::Auto,
        thc: Translation { x: 1, y: -1, z: 0 },
        ..Crew::default()
    };
    sense(&mut agc, &sensors);
    let ch31 = agc.cpu().channel(0o31);
    assert_eq!(ch31 & 0o70000, 0o30000, "AUTO: bit 15 low");
    assert_eq!(ch31 & 0o1700, 0o600, "+X and −Y low");
    sensors.crew.mode_control = ModeControl::AttitudeHold;
    sense(&mut agc, &sensors);
    assert_eq!(
        agc.cpu().channel(0o31) & 0o70000,
        0o20000,
        "HOLD: bits 15 and 13 low"
    );
}

#[test]
fn on_the_pad_the_csm_has_no_lift_off_discrete_and_coarse_aligns() {
    let mut agc = csm();
    let sensors = Sensors {
        crew: Crew {
            on_pad: true,
            ..Crew::default()
        },
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    assert_eq!(
        agc.cpu().channel(0o30) & 0o20,
        0o20,
        "lift-off absent (inverted)"
    );
    sense(&mut agc, &Sensors::default());
    assert_eq!(agc.cpu().channel(0o30) & 0o20, 0, "lift-off present");
    // Coarse alignment: channel 12 bits 4 and 6, CDUXCMD and CDUZCMD while channel 14 bits 15
    // and 13 drive them, four CDU counts a pulse.
    let commands = commanded(
        &mut agc,
        &[(0o12, 0o50), (0o14, 0o50000)],
        &[(CDUXCMD, 3), (CDUXCMD + 2, !2 & 0o77777)],
    );
    assert!((commands.coarse[0] - 3.0 * COARSE_PULSE).abs() < 1e-12);
    assert!((commands.coarse[2] + 2.0 * COARSE_PULSE).abs() < 1e-12);
    assert_eq!(agc.cpu().channel(0o14) & 0o70000, 0, "drive bits released");
}

#[test]
fn the_csm_fires_its_sps_jets_and_tvc() {
    let mut agc = csm();
    let commands = commanded(&mut agc, &[(0o11, 0o10000), (0o5, 0o201), (0o6, 0o1)], &[]);
    assert_eq!(commands.engine, Engine::On);
    let fired: Vec<u8> = (1..=16).filter(|&n| commands.jets.fires(n)).collect();
    let mut expected = vec![CSM_JETS[0][0], CSM_JETS[0][7], CSM_JETS[1][0]];
    expected.sort_unstable();
    assert_eq!(fired, expected);
    // TVC: counts released by channel 14 bits 11 and 12 under the TVC enable (channel 12 bit 8).
    let commands = commanded(
        &mut agc,
        &[(0o12, 0o200), (0o14, 0o6000)],
        &[(TVCPITCH, 10), (TVCYAW, !4 & 0o77777)],
    );
    assert!((commands.tvc[0] - 10.0 * TVC_COUNT).abs() < 1e-12);
    assert!((commands.tvc[1] + 4.0 * TVC_COUNT).abs() < 1e-12);
    assert_eq!(agc.cpu().channel(0o14) & 0o6000, 0, "released");
    assert_eq!(agc.cpu().erasable(0, usize::from(TVCPITCH)), 0, "taken");
    // Increments add up while the bits are not set again they hold.
    let commands = commanded(&mut agc, &[(0o14, 0o2000)], &[(TVCPITCH, 5)]);
    assert!((commands.tvc[0] - 15.0 * TVC_COUNT).abs() < 1e-12);
    let commands = commanded(&mut agc, &[], &[(TVCPITCH, 5)]);
    assert!((commands.tvc[0] - 15.0 * TVC_COUNT).abs() < 1e-12);
    // TVC disabled: the gimbals come back to null.
    let commands = commanded(&mut agc, &[(0o12, 0), (0o11, 0)], &[]);
    assert_eq!(commands.tvc, [0.0; 2]);
    assert_eq!(commands.engine, Engine::Off);
}

#[test]
fn the_csm_senses_its_optics_mode_switch_and_marks() {
    use crate::io::{Optics, OpticsMode};
    let mut agc = csm();
    for (mode, bits) in [
        (OpticsMode::Zero, 0o20),
        (OpticsMode::Cmc, 0o10),
        (OpticsMode::Manual, 0o30),
    ] {
        let sensors = Sensors {
            optics: Optics {
                mode,
                ..Optics::default()
            },
            ..Sensors::default()
        };
        sense(&mut agc, &sensors);
        assert_eq!(agc.cpu().channel(0o33) & 0o30, bits, "{mode:?}");
    }
    let sensors = Sensors {
        optics: Optics {
            mark: true,
            ..Optics::default()
        },
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    assert_eq!(
        agc.cpu().channel(0o16) & 0o140,
        0o40,
        "MARK held on channel 16 bit 6"
    );
    for _ in 0..10 {
        sense(&mut agc, &Sensors::default());
    }
    assert_eq!(agc.cpu().channel(0o16) & 0o140, 0, "let go");
    let sensors = Sensors {
        optics: Optics {
            reject: true,
            ..Optics::default()
        },
        ..Sensors::default()
    };
    sense(&mut agc, &sensors);
    assert_eq!(
        agc.cpu().channel(0o16) & 0o140,
        0o100,
        "MARK REJECT on bit 7"
    );
}

#[test]
fn the_optics_cdus_count_the_optics_and_zero_on_channel_12_bit_1() {
    use crate::io::Optics;
    let mut agc = csm();
    let sensors = Sensors {
        optics: Optics {
            trunnion: 1000.0 * TRUNNION_COUNT,
            shaft: -200.0 * SHAFT_COUNT,
            ..Optics::default()
        },
        ..Sensors::default()
    };
    for _ in 0..20 {
        sense(&mut agc, &sensors);
    }
    assert_eq!(agc.cpu().erasable(0, 0o35), 1000);
    assert_eq!(agc.cpu().erasable(0, 0o36), 32768 - 200, "two's complement");
    // Zeroed where they are: no counts while channel 12 bit 1 is set, the software writes
    // the counters (−7199 in CDUT, as ZEROPCDU), then they count the moves from there.
    agc.cpu_mut().set_channel(0o12, 0o1);
    agc.cpu_mut().set_erasable(0, 0o35, 0o77777 & !7198);
    for _ in 0..5 {
        sense(&mut agc, &sensors);
    }
    assert_eq!(
        agc.cpu().erasable(0, 0o35),
        0o77777 & !7198,
        "left to the software"
    );
    agc.cpu_mut().set_channel(0o12, 0);
    let moved = Sensors {
        optics: Optics {
            trunnion: 1010.0 * TRUNNION_COUNT,
            ..sensors.optics
        },
        ..Sensors::default()
    };
    sense(&mut agc, &moved);
    assert_eq!(agc.cpu().erasable(0, 0o35), 0o77777 & !7188, "−7199 + 10");
}

#[test]
fn the_optics_drive_and_the_gyro_torquing_reach_the_commands() {
    let mut agc = csm();
    // The optics error counters enabled (channel 12 bit 2): CDUSCMD and CDUTCMD released by
    // channel 14 bits 11 and 12.
    let commands = commanded(
        &mut agc,
        &[(0o12, 0o2), (0o14, 0o6000)],
        &[(CDUTCMD, 8), (CDUTCMD + 1, !4 & 0o77777)],
    );
    assert!((commands.optics[0] + 4.0 * SHAFT_COUNT).abs() < 1e-15);
    assert!((commands.optics[1] - 8.0 * TRUNNION_COUNT).abs() < 1e-15);
    assert_eq!(agc.cpu().channel(0o14) & 0o6000, 0, "released");
    // Under the TVC the counters drive the SPS gimbal, not the optics.
    let commands = commanded(&mut agc, &[(0o12, 0o202), (0o14, 0o6000)], &[(CDUTCMD, 8)]);
    assert_eq!(commands.optics, [0.0; 2]);
    agc.cpu_mut().set_channel(0o12, 0);
    // Gyro torquing: power (bit 6), Y selected (bits 7–8 = 2), activity (bit 10).
    agc.cpu_mut().set_channel(0o14, 0o1240);
    agc.cpu_mut().set_erasable(0, usize::from(GYROCMD), 100);
    let commands = sense(&mut agc, &Sensors::default());
    let sent = 100 - i32::from(agc.cpu().erasable(0, usize::from(GYROCMD)));
    assert!((55..=70).contains(&sent), "{sent} pulses in 20 ms");
    assert!((commands.gyro[1] - f64::from(sent) * GYRO_PULSE).abs() < 1e-15);
    assert_eq!((commands.gyro[0], commands.gyro[2]), (0.0, 0.0));
    // Negative on Z (bit 9), to the end of the command.
    agc.cpu_mut().set_channel(0o14, 0o1740);
    let mut z = 0.0;
    for _ in 0..5 {
        z += sense(&mut agc, &Sensors::default()).gyro[2];
    }
    assert_eq!(agc.cpu().erasable(0, usize::from(GYROCMD)), 0);
    assert!(
        (z + f64::from(100 - sent) * GYRO_PULSE).abs() < 1e-15,
        "{z}"
    );
}

#[test]
fn the_lm_senses_the_aot_marks_on_channel_16_and_torques_its_gyros() {
    use crate::io::Optics;
    // APS-124: MARK X, MARK Y and MARK REJECT on bits 3, 4 and 5, one press at a time.
    let mut agc = blank();
    for (optics, bit) in [
        (
            Optics {
                mark: true,
                ..Optics::default()
            },
            0o4,
        ),
        (
            Optics {
                mark_y: true,
                ..Optics::default()
            },
            0o10,
        ),
        (
            Optics {
                reject: true,
                ..Optics::default()
            },
            0o20,
        ),
    ] {
        let sensors = Sensors {
            optics,
            ..Sensors::default()
        };
        sense(&mut agc, &sensors);
        assert_eq!(agc.cpu().channel(0o16) & 0o34, bit, "{optics:?}");
        for _ in 0..10 {
            sense(&mut agc, &Sensors::default());
        }
        assert_eq!(agc.cpu().channel(0o16) & 0o34, 0, "let go");
    }
    // Gyro torquing as in the command module: power, X selected, activity.
    agc.cpu_mut().set_channel(0o14, 0o1140);
    agc.cpu_mut().set_erasable(0, usize::from(GYROCMD), 40);
    let mut x = 0.0;
    for _ in 0..3 {
        x += sense(&mut agc, &Sensors::default()).gyro[0];
    }
    assert_eq!(agc.cpu().erasable(0, usize::from(GYROCMD)), 0);
    assert!((x - 40.0 * GYRO_PULSE).abs() < 1e-15, "{x}");
}

#[test]
fn the_lm_coarse_aligns_its_imu_through_the_error_counters() {
    // APS-124: coarse align (channel 12 bit 4) with the counters enabled (bit 6), all three
    // driven (channel 14 bits 15–13): four CDU counts a pulse, outer, inner, middle.
    let mut agc = blank();
    let commands = commanded(
        &mut agc,
        &[(0o12, 0o50), (0o14, 0o70000)],
        &[
            (CDUXCMD, 192),
            (CDUXCMD + 1, !10 & 0o77777),
            (CDUXCMD + 2, 3),
        ],
    );
    let count = TAU / 32_768.0;
    for (turn, pulses) in commands.coarse.iter().zip([192.0, -10.0, 3.0]) {
        assert!((turn - pulses * 4.0 * count).abs() < 1e-15, "{turn}");
    }
    assert_eq!(commands.needles, [0; 3], "not the needles");
    assert_eq!(agc.cpu().channel(0o14) & 0o70000, 0, "released");
    // Without coarse align the counters drive the needles.
    let commands = commanded(&mut agc, &[(0o12, 0o40), (0o14, 0o40000)], &[(CDUXCMD, 5)]);
    assert_eq!(commands.coarse, [0.0; 3]);
    assert_eq!(commands.needles[0], 5);
}
