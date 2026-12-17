//! What a computer understands, for the crew's cheat sheet: its verbs, nouns and programs, with
//! names, register formats and units.
//!
//! A computer publishes the tables it works from ([`crate::Agc::reference`]), so the cheat sheet
//! cannot drift from the behaviour.

/// The verbs, nouns and programs a computer supports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reference {
    /// The verbs, by number.
    pub verbs: &'static [Verb],
    /// The nouns, by number.
    pub nouns: &'static [Noun],
    /// The programs (major modes), by number.
    pub programs: &'static [Program],
}

impl Default for Reference {
    /// [`Reference::EMPTY`].
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Reference {
    /// No tables: a computer that publishes none.
    pub const EMPTY: Reference = Reference {
        verbs: &[],
        nouns: &[],
        programs: &[],
    };

    /// Whether there is nothing to list.
    pub fn is_empty(&self) -> bool {
        self.verbs.is_empty() && self.nouns.is_empty() && self.programs.is_empty()
    }
}

/// A verb: what to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Verb {
    /// Its number, keyed after VERB.
    pub number: u8,
    /// Its name, as in the flight software's verb table.
    pub name: &'static str,
}

/// A program (major mode), selected with V37.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program {
    /// Its number, shown in PROG.
    pub number: u8,
    /// Its name.
    pub name: &'static str,
}

/// A noun: what to show or load, in up to three components (R1, R2, R3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noun {
    /// Its number, keyed after NOUN.
    pub number: u8,
    /// A short name for the whole noun.
    pub name: &'static str,
    /// Each component, in register order.
    pub components: [Component; 3],
    /// Whether it is shown with octal or decimal verbs.
    pub base: Base,
    /// Whether load verbs (V21–V25) accept it.
    pub loadable: bool,
}

/// One noun component: one register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Component {
    /// Its name, as in the flight software's noun table.
    pub name: &'static str,
    /// How it is shown.
    pub format: Format,
}

/// Whether a noun is octal only or decimal only (bit 4 of the component code).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    /// Shown with the octal verbs (V01–V05, V11–V15).
    Octal,
    /// Shown with the decimal verbs (V06, V16).
    Decimal,
}

/// How one noun component is shown (the SF routine and constant codes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// Five octal digits, no sign (OCTAL ONLY).
    Octal,
    /// Whole hours (HMS, R1).
    Hours,
    /// Whole minutes, modulo 60 (HMS, R2).
    Minutes,
    /// Seconds modulo 60, to the hundredth: 0XX.XX (HMS, R3).
    Centiseconds,
    /// VELOCITY3: XXXX.X ft/s.
    Vel3,
    /// COMPUTED ALTITUDE: XXXXX. ft.
    CompAlt,
    /// POSITION7: XXXX.X nautical miles.
    Pos7,
    /// Minutes in D1D2, D3 blank, seconds in D4D5; limited to 59 59.
    MinSec,
    /// Two integers in D1D2 and D4D5, D3 blank.
    TwoInt,
    /// Degrees to the hundredth: XXX.XX (DPDEG).
    Degrees,
    /// Whole feet per second: XXXXX. (VELOCITY2, Comanche055's N62 inertial velocity).
    Vel2,
    /// Degrees to the thousandth: XX.XXX (the optics' trunnion and the torquing angles).
    FineDegrees,
}

impl Format {
    /// The register's five digits: `X` a digit, `0` always zero, a space a blank digit, `.` where
    /// the point is read (the DSKY shows none).
    pub fn layout(self) -> &'static str {
        match self {
            Format::Octal | Format::CompAlt | Format::Vel2 => "XXXXX",
            Format::Hours => "00XXX",
            Format::Minutes => "000XX",
            Format::Centiseconds => "0XX.XX",
            Format::Vel3 | Format::Pos7 => "XXXX.X",
            Format::Degrees => "XXX.XX",
            Format::FineDegrees => "XX.XXX",
            Format::MinSec | Format::TwoInt => "XX XX",
        }
    }

    /// The unit, or what the digits are.
    pub fn unit(self) -> &'static str {
        match self {
            Format::Octal => "octal",
            Format::Hours => "h",
            Format::Minutes => "min",
            Format::Centiseconds => "s",
            Format::Vel3 => "ft/s",
            Format::CompAlt => "ft",
            Format::Pos7 => "nmi",
            Format::MinSec => "min s",
            Format::TwoInt => "pair",
            Format::Degrees | Format::FineDegrees => "deg",
            Format::Vel2 => "ft/s",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_format_has_a_five_digit_layout_and_a_unit() {
        use Format::*;
        for f in [
            Octal,
            Hours,
            Minutes,
            Centiseconds,
            Vel3,
            CompAlt,
            Pos7,
            MinSec,
            TwoInt,
            Degrees,
            Vel2,
        ] {
            let digits = f.layout().chars().filter(|&c| c != '.').count();
            assert_eq!(digits, 5, "{f:?}");
            assert!(!f.unit().is_empty(), "{f:?}");
        }
        assert!(Reference::EMPTY.is_empty());
        assert_eq!(Reference::default(), Reference::EMPTY);
    }
}
