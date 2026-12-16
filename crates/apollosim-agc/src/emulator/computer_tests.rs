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
    agc.key(Input::Pro);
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
