//! The DSKY display, independent of any screen and of the computer that drives it.
//!
//! [`Display`] holds what the Apollo 11 Lunar Module DSKY shows:
//! - PROG, VERB and NOUN: two digits each;
//! - R1–R3: a sign and five digits each;
//! - the 14 status lights, plus COMP ACTY;
//! - whether VERB and NOUN flash to ask for operator input.
//!
//! Every digit can be blanked on its own, as the real display drives each digit separately. A
//! computer implementation writes this state; a screen reads it. How fast the flashing blinks is
//! the screen's business.

/// One digit of the display: 0–9, or blank.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Digit(Option<u8>);

impl Digit {
    /// An unlit digit.
    pub const BLANK: Self = Self(None);

    /// The digit `n`, or `None` if `n` is above 9.
    pub fn new(n: u8) -> Option<Self> {
        (n <= 9).then_some(Self(Some(n)))
    }

    /// The value shown, or `None` when blank.
    pub fn value(self) -> Option<u8> {
        self.0
    }

    /// The digit as a character, a space when blank.
    pub fn char(self) -> char {
        self.0.map_or(' ', |n| char::from(b'0' + n))
    }
}

/// A two-digit field: PROG, VERB or NOUN.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pair(pub [Digit; 2]);

impl Pair {
    /// Both digits unlit.
    pub const BLANK: Self = Self([Digit::BLANK; 2]);

    /// `n` on two digits (`6` shows as `06`), or `None` if `n` is above 99.
    pub fn number(n: u8) -> Option<Self> {
        Some(Self([Digit::new(n / 10)?, Digit::new(n % 10)?]))
    }

    /// The two digits as text, a space for a blank digit.
    pub fn text(&self) -> String {
        self.0.iter().map(|d| d.char()).collect()
    }
}

/// The sign position of a register.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sign {
    /// Unlit: octal values, or no value.
    #[default]
    Blank,
    /// `+`.
    Plus,
    /// `-`.
    Minus,
}

impl Sign {
    fn char(self) -> char {
        match self {
            Self::Blank => ' ',
            Self::Plus => '+',
            Self::Minus => '-',
        }
    }
}

/// One of the registers R1, R2 and R3: a sign and five digits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Register {
    /// The sign position.
    pub sign: Sign,
    /// The five digits, most significant first.
    pub digits: [Digit; 5],
}

impl Register {
    /// Sign and digits unlit.
    pub const BLANK: Self = Self {
        sign: Sign::Blank,
        digits: [Digit::BLANK; 5],
    };

    /// A signed decimal value on five digits (`+` for zero and above), or `None` beyond ±99999.
    pub fn from_value(v: i32) -> Option<Self> {
        let magnitude = v.unsigned_abs();
        if magnitude > 99_999 {
            return None;
        }
        let mut digits = [Digit::BLANK; 5];
        let mut rest = magnitude;
        for digit in digits.iter_mut().rev() {
            *digit = Digit::new(u8::try_from(rest % 10).ok()?)?;
            rest /= 10;
        }
        let sign = if v < 0 { Sign::Minus } else { Sign::Plus };
        Some(Self { sign, digits })
    }

    /// Sign then digits, six characters; a space for anything blank (e.g. `+35 42`).
    pub fn text(&self) -> String {
        std::iter::once(self.sign.char())
            .chain(self.digits.iter().map(|d| d.char()))
            .collect()
    }
}

/// The 14 status light positions of the Apollo 11 LM DSKY.
///
/// The order is the panel's: the left column from top to bottom, then the right column. The two
/// spare positions had no lamp label on Apollo 11 (later Lunar Modules used them for PRIO DISP
/// and NO DAP).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    /// UPLINK ACTY: data is coming from the ground.
    UplinkActy,
    /// NO ATT: the inertial platform cannot give attitude.
    NoAtt,
    /// STBY: the computer is in standby.
    Stby,
    /// KEY REL: the computer wants the display back.
    KeyRel,
    /// OPR ERR: the operator keyed something invalid.
    OprErr,
    /// Unlabelled position, left column.
    Spare1,
    /// Unlabelled position, left column.
    Spare2,
    /// TEMP: platform temperature out of limits.
    Temp,
    /// GIMBAL LOCK: the platform is near gimbal lock.
    GimbalLock,
    /// PROG: a program alarm (1201, 1202…).
    Prog,
    /// RESTART: the computer restarted.
    Restart,
    /// TRACKER: rendezvous radar or optics problem.
    Tracker,
    /// ALT: landing radar altitude data not good.
    Alt,
    /// VEL: landing radar velocity data not good.
    Vel,
}

impl Light {
    /// Every position, in panel order.
    pub const ALL: [Self; 14] = [
        Self::UplinkActy,
        Self::NoAtt,
        Self::Stby,
        Self::KeyRel,
        Self::OprErr,
        Self::Spare1,
        Self::Spare2,
        Self::Temp,
        Self::GimbalLock,
        Self::Prog,
        Self::Restart,
        Self::Tracker,
        Self::Alt,
        Self::Vel,
    ];

    /// The lamp's label; empty for the spare positions.
    pub fn label(self) -> &'static str {
        match self {
            Self::UplinkActy => "UPLINK ACTY",
            Self::NoAtt => "NO ATT",
            Self::Stby => "STBY",
            Self::KeyRel => "KEY REL",
            Self::OprErr => "OPR ERR",
            Self::Spare1 | Self::Spare2 => "",
            Self::Temp => "TEMP",
            Self::GimbalLock => "GIMBAL LOCK",
            Self::Prog => "PROG",
            Self::Restart => "RESTART",
            Self::Tracker => "TRACKER",
            Self::Alt => "ALT",
            Self::Vel => "VEL",
        }
    }

    /// Whether the lamp is a warning (yellow) rather than a status (white): the right column.
    pub fn is_warning(self) -> bool {
        matches!(
            self,
            Self::Temp
                | Self::GimbalLock
                | Self::Prog
                | Self::Restart
                | Self::Tracker
                | Self::Alt
                | Self::Vel
        )
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// Everything the DSKY shows. The default is fully blank and dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Display {
    /// The major mode (program number).
    pub prog: Pair,
    /// The verb.
    pub verb: Pair,
    /// The noun.
    pub noun: Pair,
    /// R1, R2 and R3.
    pub r: [Register; 3],
    /// COMP ACTY: the computer is busy.
    pub comp_acty: bool,
    /// VERB and NOUN flash: the computer asks for operator input.
    pub flashing: bool,
    lights: [bool; 14],
}

impl Display {
    /// Whether `light` is lit.
    pub fn light(&self, light: Light) -> bool {
        self.lights[light.index()]
    }

    /// Lights or clears `light`.
    pub fn set_light(&mut self, light: Light, on: bool) {
        self.lights[light.index()] = on;
    }

    /// The lit status lights, in panel order (COMP ACTY is separate).
    pub fn lit(&self) -> impl Iterator<Item = Light> + '_ {
        Light::ALL.into_iter().filter(|&l| self.light(l))
    }
}

/// A DSKY keypad key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// VERB.
    Verb,
    /// NOUN.
    Noun,
    /// `+`.
    Plus,
    /// `-`.
    Minus,
    /// A digit key, 0–9.
    Digit(u8),
    /// CLR.
    Clr,
    /// PRO (proceed).
    Pro,
    /// KEY REL.
    KeyRel,
    /// ENTR.
    Entr,
    /// RSET.
    Rset,
}

/// What a key press sends to the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// A 5-bit keycode, as on input channel 15.
    Keycode(u8),
    /// The PRO key, which is a discrete (channel 32, bit 14) rather than a keycode.
    Pro,
}

impl Key {
    /// The 19 keys.
    pub const ALL: [Self; 19] = [
        Self::Verb,
        Self::Noun,
        Self::Plus,
        Self::Minus,
        Self::Digit(0),
        Self::Digit(1),
        Self::Digit(2),
        Self::Digit(3),
        Self::Digit(4),
        Self::Digit(5),
        Self::Digit(6),
        Self::Digit(7),
        Self::Digit(8),
        Self::Digit(9),
        Self::Clr,
        Self::Pro,
        Self::KeyRel,
        Self::Entr,
        Self::Rset,
    ];

    /// The label on the key.
    pub fn label(self) -> &'static str {
        const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
        match self {
            Self::Verb => "VERB",
            Self::Noun => "NOUN",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Digit(n) => DIGITS[usize::from(n % 10)],
            Self::Clr => "CLR",
            Self::Pro => "PRO",
            Self::KeyRel => "KEY REL",
            Self::Entr => "ENTR",
            Self::Rset => "RSET",
        }
    }

    /// What pressing the key sends: its channel-15 keycode (octal 20 for 0, 01–11 for 1–9, 21
    /// VERB, 22 RSET, 31 KEY REL, 32 +, 33 −, 34 ENTR, 36 CLR, 37 NOUN), or [`Input::Pro`].
    pub fn input(self) -> Input {
        Input::Keycode(match self {
            Self::Digit(0) => 0o20,
            Self::Digit(n) => n % 10,
            Self::Verb => 0o21,
            Self::Rset => 0o22,
            Self::KeyRel => 0o31,
            Self::Plus => 0o32,
            Self::Minus => 0o33,
            Self::Entr => 0o34,
            Self::Clr => 0o36,
            Self::Noun => 0o37,
            Self::Pro => return Input::Pro,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_are_zero_to_nine_or_blank() {
        for n in 0..=9 {
            assert_eq!(Digit::new(n).unwrap().value(), Some(n));
            assert_eq!(Digit::new(n).unwrap().char(), char::from(b'0' + n));
        }
        assert_eq!(Digit::new(10), None);
        assert_eq!(Digit::BLANK.value(), None);
        assert_eq!(Digit::BLANK.char(), ' ');
        assert_eq!(Digit::default(), Digit::BLANK);
    }

    #[test]
    fn pairs_hold_two_digit_numbers() {
        assert_eq!(Pair::number(64).unwrap().text(), "64");
        assert_eq!(Pair::number(6).unwrap().text(), "06");
        assert_eq!(Pair::number(100), None);
        assert_eq!(Pair::BLANK.text(), "  ");
        let half = Pair([Digit::BLANK, Digit::new(7).unwrap()]);
        assert_eq!(half.text(), " 7");
    }

    #[test]
    fn registers_round_trip_every_decimal_value() {
        for v in -99_999..=99_999 {
            let r = Register::from_value(v).unwrap();
            let text = r.text();
            assert_eq!(text.len(), 6);
            let sign = if v < 0 { '-' } else { '+' };
            assert_eq!(text, format!("{sign}{:05}", v.unsigned_abs()), "{v}");
            assert_eq!(text.parse::<i32>().unwrap(), v);
        }
        assert_eq!(Register::from_value(100_000), None);
        assert_eq!(Register::from_value(-100_000), None);
        assert_eq!(Register::from_value(i32::MIN), None);
    }

    #[test]
    fn register_digits_blank_individually() {
        // "+35 42": minutes and seconds with the middle digit blank (e.g. N61, time to go).
        let mut r = Register::from_value(35_042).unwrap();
        r.digits[2] = Digit::BLANK;
        assert_eq!(r.text(), "+35 42");
        // An octal display has no sign.
        let mut octal = Register::from_value(12_345).unwrap();
        octal.sign = Sign::Blank;
        assert_eq!(octal.text(), " 12345");
        assert_eq!(Register::BLANK.text(), "      ");
        assert_eq!(Register::default(), Register::BLANK);
    }

    #[test]
    fn fourteen_lights_in_panel_order() {
        let labels: Vec<_> = Light::ALL.iter().map(|l| l.label()).collect();
        assert_eq!(
            labels,
            [
                "UPLINK ACTY",
                "NO ATT",
                "STBY",
                "KEY REL",
                "OPR ERR",
                "",
                "",
                "TEMP",
                "GIMBAL LOCK",
                "PROG",
                "RESTART",
                "TRACKER",
                "ALT",
                "VEL",
            ]
        );
        let warnings: Vec<_> = Light::ALL.into_iter().filter(|l| l.is_warning()).collect();
        assert_eq!(warnings, &Light::ALL[7..]);
    }

    #[test]
    fn a_fresh_display_is_blank_and_dark() {
        let d = Display::default();
        for pair in [d.prog, d.verb, d.noun] {
            assert_eq!(pair, Pair::BLANK);
        }
        assert_eq!(d.r, [Register::BLANK; 3]);
        assert!(Light::ALL.iter().all(|&l| !d.light(l)));
        assert_eq!(d.lit().count(), 0);
        assert!(!d.comp_acty && !d.flashing);
    }

    #[test]
    fn each_light_switches_alone() {
        for &light in &Light::ALL {
            let mut d = Display::default();
            d.set_light(light, true);
            assert_eq!(d.lit().collect::<Vec<_>>(), [light]);
            assert!(!d.comp_acty);
            d.set_light(light, false);
            assert_eq!(d.lit().count(), 0);
        }
    }

    #[test]
    fn the_1202_alarm_scene() {
        let mut d = Display {
            prog: Pair::number(63).unwrap(),
            verb: Pair::number(5).unwrap(),
            noun: Pair::number(9).unwrap(),
            comp_acty: true,
            ..Display::default()
        };
        d.r[0] = Register::from_value(1202).unwrap();
        d.r[0].sign = Sign::Blank;
        d.set_light(Light::Prog, true);
        assert_eq!(
            (d.prog.text(), d.verb.text(), d.noun.text()),
            ("63".into(), "05".into(), "09".into())
        );
        assert_eq!(d.r[0].text(), " 01202");
        assert_eq!(d.lit().collect::<Vec<_>>(), [Light::Prog]);
        assert!(d.comp_acty);
    }

    #[test]
    fn keys_send_the_channel_15_keycodes() {
        use Input::Keycode;
        let expected = [
            (Key::Verb, "VERB", Keycode(0o21)),
            (Key::Noun, "NOUN", Keycode(0o37)),
            (Key::Plus, "+", Keycode(0o32)),
            (Key::Minus, "-", Keycode(0o33)),
            (Key::Digit(0), "0", Keycode(0o20)),
            (Key::Digit(1), "1", Keycode(0o01)),
            (Key::Digit(2), "2", Keycode(0o02)),
            (Key::Digit(3), "3", Keycode(0o03)),
            (Key::Digit(4), "4", Keycode(0o04)),
            (Key::Digit(5), "5", Keycode(0o05)),
            (Key::Digit(6), "6", Keycode(0o06)),
            (Key::Digit(7), "7", Keycode(0o07)),
            (Key::Digit(8), "8", Keycode(0o10)),
            (Key::Digit(9), "9", Keycode(0o11)),
            (Key::Clr, "CLR", Keycode(0o36)),
            (Key::Pro, "PRO", Input::Pro),
            (Key::KeyRel, "KEY REL", Keycode(0o31)),
            (Key::Entr, "ENTR", Keycode(0o34)),
            (Key::Rset, "RSET", Keycode(0o22)),
        ];
        assert_eq!(Key::ALL.len(), expected.len());
        for (key, label, input) in expected {
            assert!(Key::ALL.contains(&key), "{key:?}");
            assert_eq!(key.label(), label);
            assert_eq!(key.input(), input, "{key:?}");
            if let Keycode(code) = input {
                assert!(code < 32, "5 bits");
            }
        }
    }

    #[test]
    fn flashing_leaves_the_digits_alone() {
        let mut d = Display {
            verb: Pair::number(37).unwrap(),
            ..Display::default()
        };
        d.flashing = true;
        assert!(d.flashing);
        assert_eq!(d.verb.text(), "37");
        d.flashing = false;
        assert!(!d.flashing);
    }
}
