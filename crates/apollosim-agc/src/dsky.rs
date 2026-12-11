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
