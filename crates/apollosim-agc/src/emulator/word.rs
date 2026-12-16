//! AGC words and ones'-complement arithmetic.
//!
//! Memory words are 15 bits: a sign (bit 15) and 14 bits of magnitude, negative numbers being
//! the bitwise complement of positive ones, so that there is a +0 (`00000`) and a −0 (`77777`).
//! The accumulator and Q have a 16th bit: a value read from memory is *sign-extended* (bit 15
//! copied into bit 16), and the two top bits differ only after an overflow. A 16-bit value is
//! stored back into a 15-bit word *overflow-corrected*: bit 16, the true sign, becomes bit 15.
//!
//! Source: [SRC-04 assembly language manual, "Central registers" and the instruction notes].

/// The 15 bits of a memory word.
pub const MASK15: u16 = 0o77777;
/// The sign of a 15-bit word.
pub const SIGN15: u16 = 0o40000;
/// The true sign of a 16-bit register (bit 16).
pub const SIGN16: u16 = 0o100000;
/// −0 in a 16-bit register.
pub const MINUS_ZERO16: u16 = 0o177777;
/// −1 in a 16-bit register.
pub const MINUS_ONE16: u16 = 0o177776;

/// A 15-bit word sign-extended to 16 bits.
#[must_use]
pub const fn extend(word: u16) -> u16 {
    let word = word & MASK15;
    if word & SIGN15 == 0 {
        word
    } else {
        word | SIGN16
    }
}

/// A 16-bit value overflow-corrected to 15 bits: the true sign (bit 16) becomes bit 15.
#[must_use]
pub const fn correct(value: u16) -> u16 {
    (value & 0o37777) | ((value & SIGN16) >> 1)
}

/// The ones'-complement sum of two 16-bit values, the carry out of bit 16 wrapped around into
/// bit 1, as the AGC's adder does.
#[must_use]
pub const fn add(a: u16, b: u16) -> u16 {
    let sum = a as u32 + b as u32;
    let sum = if sum > 0xFFFF { sum + 1 } else { sum };
    (sum & 0xFFFF) as u16
}

/// The overflow held by a 16-bit value: +1 (positive overflow), −1 (negative) or 0.
#[must_use]
pub const fn overflow(value: u16) -> i8 {
    match (value & SIGN16 != 0, value & SIGN15 != 0) {
        (false, true) => 1,
        (true, false) => -1,
        _ => 0,
    }
}

/// Whether a 16-bit value is negative: its true sign (bit 16) is set. −0 is negative.
#[must_use]
pub const fn negative(value: u16) -> bool {
    value & SIGN16 != 0
}

/// +1, −1 or +0 in 16 bits, after an overflow of +1, −1 or none.
#[must_use]
pub const fn unit(overflow: i8) -> u16 {
    match overflow {
        1 => 1,
        -1 => MINUS_ONE16,
        _ => 0,
    }
}

/// A 15-bit word as an integer: −0 and +0 are both 0.
#[must_use]
pub const fn value(word: u16) -> i32 {
    let word = word & MASK15;
    if word & SIGN15 == 0 {
        word as i32
    } else {
        -((!word & MASK15) as i32)
    }
}

/// A 15-bit word from a magnitude (below 2¹⁴) and a sign: `negative` gives the complement, so a
/// zero magnitude gives −0.
#[must_use]
pub const fn signed(magnitude: u32, negative: bool) -> u16 {
    let word = (magnitude & 0o37777) as u16;
    if negative { !word & MASK15 } else { word }
}

/// The magnitude of a 15-bit word.
#[must_use]
pub const fn magnitude(word: u16) -> u32 {
    let word = word & MASK15;
    (if word & SIGN15 == 0 {
        word
    } else {
        !word & MASK15
    }) as u32
}

/// Whether a 15-bit word is negative (−0 included).
#[must_use]
pub const fn negative15(word: u16) -> bool {
    word & SIGN15 != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_and_correction() {
        assert_eq!(extend(0o37777), 0o037777);
        assert_eq!(extend(0o40000), 0o140000);
        assert_eq!(correct(0o140000), 0o40000);
        // Positive overflow: the true sign is +, the 15th bit is lost.
        assert_eq!(correct(0o040000), 0);
        assert_eq!(correct(0o100000), 0o40000);
    }

    #[test]
    fn ones_complement_addition() {
        assert_eq!(add(1, MINUS_ONE16), MINUS_ZERO16, "(+1)+(−1) is −0");
        assert_eq!(add(MINUS_ZERO16, MINUS_ZERO16), MINUS_ZERO16);
        assert_eq!(add(0, 0), 0);
        assert_eq!(add(0o037777, 1), 0o040000);
        assert_eq!(overflow(add(0o037777, 1)), 1);
        assert_eq!(overflow(add(extend(0o40000), MINUS_ONE16)), -1);
        assert_eq!(
            correct(add(extend(0o40000), MINUS_ONE16)),
            0o77777,
            "−16383 − 1 wraps to −0"
        );
        assert_eq!(overflow(0o77777), 1);
        assert_eq!(overflow(0), 0);
    }

    #[test]
    fn integers() {
        assert_eq!(value(0o77777), 0);
        assert_eq!(value(0o77776), -1);
        assert_eq!(value(0o37777), 16383);
        assert_eq!(signed(5, true), 0o77772);
        assert_eq!(signed(0, true), 0o77777);
        assert_eq!(magnitude(0o77772), 5);
        assert!(negative15(0o77777));
        assert!(negative(MINUS_ZERO16));
        assert_eq!(unit(1), 1);
        assert_eq!(unit(-1), MINUS_ONE16);
        assert_eq!(unit(0), 0);
    }
}
