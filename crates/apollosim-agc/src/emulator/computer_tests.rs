//! The DSKY wiring, and Luminary099 operated from the keyboard.

use super::*;
use crate::dsky::Key;

fn luminary() -> Computer {
    let rope = apollosim_rope::Rope::luminary099();
    Computer::new(Box::new(*rope.banks()))
}

fn run(computer: &mut Computer, seconds: f64) {
    let steps = (seconds * 50.0).round() as usize;
    for _ in 0..steps {
        computer.step(Duration::from_millis(20), &Sensors::default());
    }
}

fn keys(computer: &mut Computer, keys: &[Key]) {
    for key in keys {
        computer.key(key.input());
        run(computer, 0.2);
    }
}

fn text(display: &Display) -> String {
    format!(
        "P{} V{} N{} [{}] [{}] [{}]",
        display.prog.text(),
        display.verb.text(),
        display.noun.text(),
        display.r[0].text(),
        display.r[1].text(),
        display.r[2].text()
    )
}

/// A relay word: row, flag bit, left and right digit codes.
fn word(row: u16, flag: bool, left: u16, right: u16) -> u16 {
    (row << 11) | (u16::from(flag) << 10) | (left << 5) | right
}

fn blank_computer() -> Computer {
    Computer::new(Box::new([[0; 1024]; 36]))
}

#[test]
fn relay_rows_set_the_digits_and_signs() {
    let mut agc = blank_computer();
    // 3 = 27, 5 = 30, 1 = 3, 8 = 29, 0 = 21, blank = 0.
    for w in [
        word(11, false, 25, 31),
        word(10, false, 27, 30),
        word(9, false, 3, 21),
        word(8, false, 0, 3),
        word(7, true, 25, 27),
        word(6, false, 15, 30),
        word(5, false, 29, 29),
        word(4, true, 29, 29),
        word(3, false, 29, 0),
        word(2, false, 0, 0),
        word(1, false, 0, 0),
    ] {
        agc.relay(w);
    }
    assert_eq!(
        text(agc.display()),
        "P29 V35 N10 [+12345] [-88888] [  ]".replace("[  ]", "[      ]")
    );
    // + wins over −; both cleared, the sign is blank.
    agc.relay(word(6, true, 15, 30));
    assert_eq!(agc.display().r[0].sign, Sign::Plus);
    agc.relay(word(7, false, 25, 27));
    assert_eq!(agc.display().r[0].sign, Sign::Minus);
    agc.relay(word(6, false, 15, 30));
    assert_eq!(agc.display().r[0].sign, Sign::Blank);
    // An unknown code is blank.
    agc.relay(word(10, false, 7, 30));
    assert_eq!(agc.display().verb.text(), " 5");
}

#[test]
fn row_12_and_channels_11_and_13_drive_the_lights() {
    let mut agc = blank_computer();
    agc.relay((12 << 11) | 0o777);
    let lit: Vec<_> = agc.display().lit().collect();
    for light in [
        Light::Spare1,
        Light::Spare2,
        Light::Vel,
        Light::NoAtt,
        Light::Alt,
        Light::GimbalLock,
        Light::Tracker,
        Light::Prog,
    ] {
        assert!(lit.contains(&light), "{light:?}");
    }
    agc.cpu_mut().set_channel(0o11, 0o176);
    agc.cpu_mut().set_channel(0o13, 0o1000);
    agc.refresh();
    let display = agc.display();
    assert!(display.comp_acty && display.flashing);
    for light in [
        Light::UplinkActy,
        Light::Temp,
        Light::KeyRel,
        Light::OprErr,
        Light::Restart,
        Light::Stby,
    ] {
        assert!(display.light(light), "{light:?}");
    }
}

#[test]
fn keys_reach_channel_15_and_pro_channel_32() {
    let mut agc = blank_computer();
    agc.key(Key::Verb.input());
    assert_eq!(agc.cpu().channel(0o15), 0o21);
    assert!(agc.cpu().requested(Interrupt::Key1));
    // A key pressed with it waits its turn, 0.15 s later.
    agc.key(Input::Pro);
    assert_eq!(agc.cpu().channel(0o32) & PRO, PRO, "waiting");
    run(&mut agc, 0.14);
    assert_eq!(agc.cpu().channel(0o32) & PRO, PRO, "still waiting");
    run(&mut agc, 0.02);
    assert_eq!(agc.cpu().channel(0o32) & PRO, 0, "pressed");
    run(&mut agc, 0.2);
    assert_eq!(agc.cpu().channel(0o32) & PRO, 0, "still held");
    run(&mut agc, 0.1);
    assert_eq!(agc.cpu().channel(0o32) & PRO, PRO, "released");
    // RSET puts the RESTART light out.
    agc.cpu_mut().alarm(super::super::Alarm::TcTrap);
    agc.refresh();
    assert!(agc.display().light(Light::Restart));
    agc.key(Key::Rset.input());
    agc.refresh();
    assert!(!agc.display().light(Light::Restart));
}

#[test]
fn luminary099_is_operated_from_the_keyboard() {
    use Key::{Digit, Entr, Noun, Rset, Verb};
    let mut agc = luminary();
    run(&mut agc, 3.0);
    // A cold start with erasable memory cleared: program alarm 1107, shown by V05N09.
    assert!(agc.display().light(Light::Prog));
    keys(
        &mut agc,
        &[Verb, Digit(0), Digit(5), Noun, Digit(0), Digit(9), Entr],
    );
    run(&mut agc, 0.5);
    assert_eq!(agc.display().r[0].text(), " 01107");
    keys(&mut agc, &[Rset]);
    assert!(!agc.display().light(Light::Prog));
    // V35: the lamp test lights every segment and lamp.
    keys(&mut agc, &[Verb, Digit(3), Digit(5), Entr]);
    run(&mut agc, 1.0);
    assert_eq!(
        text(agc.display()),
        "P88 V88 N88 [+88888] [+88888] [+88888]"
    );
    for light in [
        Light::Prog,
        Light::Restart,
        Light::KeyRel,
        Light::OprErr,
        Light::Alt,
        Light::Vel,
    ] {
        assert!(agc.display().light(light), "{light:?}");
    }
    run(&mut agc, 8.0);
    assert_eq!(agc.display().lit().count(), 0, "the test ends");
    // V16N36: the computer's clock, counting.
    keys(
        &mut agc,
        &[Verb, Digit(1), Digit(6), Noun, Digit(3), Digit(6), Entr],
    );
    run(&mut agc, 1.0);
    let seconds = |agc: &Computer| agc.display().r[2].text()[1..].parse::<u32>().unwrap();
    let before = seconds(&agc);
    assert_eq!(text(agc.display())[..12].to_string(), "P   V16 N36 ");
    run(&mut agc, 2.0);
    assert_eq!(
        seconds(&agc) - before,
        200,
        "R3 counts hundredths of a second"
    );
    assert_eq!(agc.cpu().restarts(), 0);
}

fn comanche() -> Computer {
    let rope = apollosim_rope::Rope::comanche055();
    Computer::new(Box::new(*rope.banks()))
}

#[test]
fn comanche055_runs_on_the_same_computer() {
    use Key::{Digit, Entr, Noun, Rset, Verb};
    // Keys at the crew's pace: half a second each.
    let press = |agc: &mut Computer, keys: &[Key]| {
        for key in keys {
            agc.key(key.input());
            run(agc, 0.5);
        }
    };
    let mut agc = comanche();
    run(&mut agc, 3.0);
    // The CM's program cold starts as the LM's does: alarm 1107.
    assert!(agc.display().light(Light::Prog));
    press(
        &mut agc,
        &[Verb, Digit(0), Digit(5), Noun, Digit(0), Digit(9), Entr],
    );
    assert_eq!(agc.display().r[0].text(), " 01107");
    press(&mut agc, &[Rset]);
    assert!(!agc.display().light(Light::Prog));
    // V37E00E: P00, once the fresh start has settled (a V37 keyed in its first seconds is
    // dropped).
    run(&mut agc, 10.0);
    press(
        &mut agc,
        &[Verb, Digit(3), Digit(7), Entr, Digit(0), Digit(0), Entr],
    );
    run(&mut agc, 1.0);
    assert_eq!(agc.display().prog.text(), "00");
    // MODREG (1011) holds the program.
    assert_eq!(agc.cpu().erasable(2, 0o11), 0);
    // V16N36: the clock, counting.
    press(
        &mut agc,
        &[Verb, Digit(1), Digit(6), Noun, Digit(3), Digit(6), Entr],
    );
    let seconds = |agc: &Computer| agc.display().r[2].text()[1..].parse::<u32>().unwrap();
    let before = seconds(&agc);
    assert_eq!(text(agc.display())[..12].to_string(), "P00 V16 N36 ");
    run(&mut agc, 2.0);
    assert_eq!(seconds(&agc) - before, 200);
    assert_eq!(agc.cpu().restarts(), 0);
}

#[test]
fn comanche055_s_own_self_check_runs_clean() {
    let mut agc = comanche();
    self_check(&mut agc);
    run(&mut agc, 130.0);
    assert!(!agc.display().light(Light::Prog));
    assert_eq!(self_check_errors(&mut agc), " 00000");
    assert_eq!(agc.cpu().restarts(), 0);
}

// ----- validation: Luminary099's own self-check (APS-85) -----

/// Clears the cold-start alarm, then starts self-check option 10 (erasable and fixed memory)
/// with V21N27E 00010E.
fn self_check(agc: &mut Computer) {
    use Key::{Digit, Entr, Noun, Rset, Verb};
    run(agc, 3.0);
    keys(agc, &[Rset]);
    keys(
        agc,
        &[Verb, Digit(2), Digit(1), Noun, Digit(2), Digit(7), Entr],
    );
    keys(
        agc,
        &[Digit(0), Digit(0), Digit(0), Digit(1), Digit(0), Entr],
    );
    assert_eq!(agc.display().r[0].text(), " 00010");
}

/// V05N08: the alarm data, R3 the self-check's error count.
fn self_check_errors(agc: &mut Computer) -> String {
    use Key::{Digit, Entr, Noun, Verb};
    keys(
        agc,
        &[Verb, Digit(0), Digit(5), Noun, Digit(0), Digit(8), Entr],
    );
    run(agc, 0.5);
    agc.display().r[2].text()
}

#[test]
fn self_check_runs_clean_on_the_flown_rope() {
    let mut agc = luminary();
    self_check(&mut agc);
    // A full pass over erasable and fixed memory takes about a minute; let two run.
    run(&mut agc, 130.0);
    assert!(!agc.display().light(Light::Prog));
    assert_eq!(self_check_errors(&mut agc), " 00000");
    assert_eq!(agc.cpu().restarts(), 0);
}

#[test]
fn self_check_finds_a_corrupted_rope_word() {
    let rope = apollosim_rope::Rope::luminary099();
    let mut banks = Box::new(*rope.banks());
    banks[0o37][0o100] ^= 1;
    let mut agc = Computer::new(banks);
    self_check(&mut agc);
    let mut seconds = 0;
    while !agc.display().light(Light::Prog) {
        run(&mut agc, 1.0);
        seconds += 1;
        assert!(seconds < 130, "no alarm");
    }
    use Key::{Digit, Entr, Noun, Verb};
    keys(
        &mut agc,
        &[Verb, Digit(0), Digit(5), Noun, Digit(0), Digit(9), Entr],
    );
    run(&mut agc, 0.5);
    assert_eq!(agc.display().r[0].text(), " 01102", "self-check alarm");
    assert_eq!(self_check_errors(&mut agc), " 00001");
}

#[test]
fn show_banksum_matches_every_bank() {
    use Key::{Digit, Entr, Rset, Verb};
    let mut agc = luminary();
    run(&mut agc, 3.0);
    keys(&mut agc, &[Rset]);
    keys(&mut agc, &[Verb, Digit(9), Digit(1), Entr]);
    for bank in 0..0o44_u32 {
        if bank > 0 {
            keys(&mut agc, &[Verb, Digit(3), Digit(3), Entr]);
        }
        run(&mut agc, 2.0);
        let display = agc.display();
        assert_eq!(
            display.noun.text(),
            "01",
            "bank {bank:o}: {}",
            text(display)
        );
        let number = format!(" {bank:05o}");
        let complement = format!(" {:05o}", 0o77777 - bank);
        assert_eq!(display.r[1].text(), number, "R2: the bank");
        let sum = display.r[0].text();
        assert!(
            sum == number || sum == complement,
            "bank {bank:o}: sum {sum}"
        );
    }
}

#[test]
fn locations_are_written_and_read_as_in_the_listing() {
    use super::super::debug::Location;
    let at = |bank, offset| Location { bank, offset };
    assert_eq!(Location::at(0o2776, 0o32), Some(at(0o32, 0o776)));
    assert_eq!(Location::at(0o4020, 0o32), Some(at(2, 0o20)));
    assert_eq!(Location::at(0o7777, 0), Some(at(3, 0o1777)));
    assert_eq!(Location::at(0o1777, 0o32), None);
    assert_eq!(at(0o32, 0o776).to_string(), "32,2776");
    assert_eq!(at(2, 0o20).to_string(), "4020");
    assert_eq!("32,2776".parse(), Ok(at(0o32, 0o776)));
    assert_eq!(" 4020 ".parse(), Ok(at(2, 0o20)));
    assert_eq!("6000".parse(), Ok(at(3, 0)));
    for bad in ["44,2000", "32,1777", "32,4000", "1777", "x", "32,x"] {
        assert!(bad.parse::<Location>().is_err(), "{bad}");
    }
}

#[test]
fn a_breakpoint_halts_luminary_until_resumed_and_single_steps_go_one_instruction() {
    use super::super::debug::Location;
    let mut agc = luminary();
    run(&mut agc, 1.0);
    assert!(!agc.halted() && agc.breakpoints().is_empty());
    // T4RUPT's lead-in, every 120 ms.
    let t4rupt: Location = "4020".parse().unwrap();
    assert!(agc.toggle_breakpoint(t4rupt));
    run(&mut agc, 0.2);
    assert!(agc.halted());
    assert_eq!(agc.location(), Some(t4rupt));
    // Halted, it runs nothing however long it is stepped.
    let cycles = agc.cpu().cycles();
    run(&mut agc, 1.0);
    assert_eq!((agc.cpu().cycles(), agc.location()), (cycles, Some(t4rupt)));
    let done = agc.cpu().instructions();
    agc.single_step();
    assert!(agc.halted());
    assert_eq!(agc.cpu().instructions(), done + 1);
    assert_eq!(
        agc.location(),
        Some(Location {
            offset: 0o21,
            ..t4rupt
        })
    );
    // Let go, it stops at the next T4RUPT.
    agc.resume();
    run(&mut agc, 0.02);
    assert!(!agc.halted() || agc.location() == Some(t4rupt));
    run(&mut agc, 0.2);
    assert!(agc.halted());
    assert_eq!(agc.location(), Some(t4rupt));
    // Released from a breakpoint, it passes it once.
    agc.resume();
    agc.single_step();
    assert_ne!(agc.location(), Some(t4rupt));
    assert!(!agc.toggle_breakpoint(t4rupt));
    agc.resume();
    run(&mut agc, 0.5);
    assert!(!agc.halted());
    agc.toggle_breakpoint(t4rupt);
    agc.clear_breakpoints();
    agc.halt();
    let cycles = agc.cpu().cycles();
    run(&mut agc, 0.1);
    assert!(agc.halted() && agc.cpu().cycles() == cycles);
    agc.resume();
    run(&mut agc, 0.1);
    assert!(agc.cpu().cycles() > cycles);
}
