//! The AGC core rope for apollosim (APS-81, [ADR 0002]).
//!
//! The fixed memory of the Apollo Guidance Computer, 36 banks of 1,024 15-bit words, is read from
//! the octal listing of the flown program transcribed by the Virtual AGC project. Every bank is
//! checked against its "bugger word": the ones'-complement sum of the bank equals the bank number
//! (or its complement), as the AGC's own self-check expects.
//!
//! ```
//! let rope = apollosim_rope::Rope::luminary099();
//! // Fixed address 4000, the restart entry, is INHINT.
//! assert_eq!(rope.word(2, 0), 0o00004);
//! ```
//!
//! [`SourceMap::luminary099`] gives, for each word, the Luminary099 listing line that assembled
//! it (APS-88).
//!
//! This crate sits at the bottom of the layering and depends on no other apollosim crate.
//!
//! [ADR 0002]: https://github.com/jjmartres/apollosim/blob/main/docs/adr/0002-rope-from-octal-listing.md

use std::fmt;

pub mod source;

pub use source::{SourceLine, SourceMap};

/// Name of this crate, as published in the workspace.
pub const CRATE: &str = env!("CARGO_PKG_NAME");

/// Fixed-memory banks in the Block II AGC (00 to 43 octal).
pub const BANKS: usize = 0o44;

/// Words in a bank.
pub const BANK_WORDS: usize = 0o2000;

/// The octal listing of Luminary 1A, build 099 (Apollo 11 LM).
// Source: [SRC-30] — Luminary099.binsource, page images 1590–1733.
pub const LUMINARY099: &str = include_str!("../data/Luminary099.binsource");

/// SHA-256 of [`Rope::image`] for Luminary099: the reference rope of ADR 0002.
pub const LUMINARY099_IMAGE_SHA256: &str =
    "a6492da94fa33a106eb54a206a67d90fadc53b96446787ebcb640ee81e405181";

/// The octal listing of Colossus 2A, Comanche 055 (Apollo 11 CM, APS-114).
// Source: [SRC-40] — Comanche055.binsource, page images 1598 on.
pub const COMANCHE055: &str = include_str!("../data/Comanche055.binsource");

/// SHA-256 of [`Rope::image`] for Comanche055 (APS-114, ADR 0003).
pub const COMANCHE055_IMAGE_SHA256: &str =
    "80fc470efeae0370690fa1313ddc39c2d881325d9188b19238fe016ed4aa8379";

/// A core rope: 36 banks of 1,024 15-bit words.
#[derive(Clone, PartialEq, Eq)]
pub struct Rope {
    banks: Box<[[u16; BANK_WORDS]; BANKS]>,
}

impl fmt::Debug for Rope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Rope")
            .field("banks", &BANKS)
            .finish_non_exhaustive()
    }
}

/// Why an octal listing could not be read: the line (counted from 1) and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The line of the listing, counted from 1; 0 for the listing as a whole.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "line {}: {}", self.line, self.message)
        }
    }
}

impl std::error::Error for Error {}

impl Rope {
    /// The Luminary099 rope flown on Apollo 11.
    ///
    /// # Panics
    ///
    /// Never: the embedded listing is checked by the crate's tests.
    #[must_use]
    pub fn luminary099() -> Self {
        Self::parse(LUMINARY099).expect("the embedded Luminary099 listing is valid")
    }

    /// The Comanche055 rope flown in Columbia on Apollo 11 (APS-114).
    ///
    /// # Panics
    ///
    /// Never: the embedded listing is checked by the crate's tests.
    #[must_use]
    pub fn comanche055() -> Self {
        Self::parse(COMANCHE055).expect("the embedded Comanche055 listing is valid")
    }

    /// Reads an octal listing in the Virtual AGC `binsource` format.
    ///
    /// - `;` starts a comment, to the end of the line.
    /// - `BANK=n` (octal) starts bank `n`; anything after a comma is a proofing mark.
    /// - Words are five octal digits, eight to a line; a lone `@` is an unused word, read as 0.
    ///
    /// Every bank must be present, hold exactly 1,024 words and pass its checksum.
    ///
    /// # Errors
    ///
    /// The first problem found, with its line.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let mut banks = Box::new([[0u16; BANK_WORDS]; BANKS]);
        let mut seen = [false; BANKS];
        // The bank being read, the line that started it and the words read so far.
        let mut current: Option<(usize, usize, usize)> = None;
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let content = raw.split(';').next().unwrap_or("").trim();
            if content.is_empty() {
                continue;
            }
            let fail = |message: String| Error { line, message };
            if let Some(rest) = content.strip_prefix("BANK=") {
                if let Some((bank, start, words)) = current {
                    finish(&banks[bank], bank, start, words)?;
                }
                let number = rest.split(',').next().unwrap_or("").trim();
                let bank = usize::from_str_radix(number, 8)
                    .ok()
                    .filter(|&bank| bank < BANKS)
                    .ok_or_else(|| fail(format!("no such bank \"{number}\"")))?;
                if std::mem::replace(&mut seen[bank], true) {
                    return Err(fail(format!("bank {bank:02o} appears twice")));
                }
                current = Some((bank, line, 0));
                continue;
            }
            let Some((bank, _, words)) = current.as_mut() else {
                return Err(fail("words before the first BANK=".into()));
            };
            for field in content.split_whitespace() {
                let word = if field == "@" {
                    0
                } else if field.len() == 5 {
                    u16::from_str_radix(field, 8)
                        .map_err(|_| fail(format!("\"{field}\" is not an octal word")))?
                } else {
                    return Err(fail(format!("\"{field}\" is not a five-digit octal word")));
                };
                if *words == BANK_WORDS {
                    return Err(fail(format!("bank {bank:02o} holds more than 1024 words")));
                }
                banks[*bank][*words] = word;
                *words += 1;
            }
        }
        if let Some((bank, start, words)) = current {
            finish(&banks[bank], bank, start, words)?;
        }
        if let Some(missing) = seen.iter().position(|&seen| !seen) {
            return Err(Error {
                line: 0,
                message: format!("bank {missing:02o} is missing"),
            });
        }
        Ok(Self { banks })
    }

    /// The words of a fixed bank (00 to 43 octal).
    ///
    /// # Panics
    ///
    /// If `bank` is 44 octal or more.
    #[must_use]
    pub fn bank(&self, bank: usize) -> &[u16; BANK_WORDS] {
        &self.banks[bank]
    }

    /// All the banks, 00 to 43 octal, for a computer to run.
    #[must_use]
    pub fn banks(&self) -> &[[u16; BANK_WORDS]; BANKS] {
        &self.banks
    }

    /// One word: `bank` 00 to 43 octal, `offset` 0000 to 1777 octal.
    ///
    /// # Panics
    ///
    /// If either is out of range.
    #[must_use]
    pub fn word(&self, bank: usize, offset: usize) -> u16 {
        self.banks[bank][offset]
    }

    /// The rope as bytes: banks 00 to 43 in order, each word big-endian on two bytes, its value in
    /// the low 15 bits (no parity). The checksum of ADR 0002 is taken over these bytes.
    #[must_use]
    pub fn image(&self) -> Vec<u8> {
        self.banks
            .iter()
            .flatten()
            .flat_map(|word| word.to_be_bytes())
            .collect()
    }
}

/// Checks that a bank is complete and that its sum is its own number.
fn finish(words: &[u16; BANK_WORDS], bank: usize, start: usize, count: usize) -> Result<(), Error> {
    let fail = |message: String| Error {
        line: start,
        message,
    };
    if count != BANK_WORDS {
        return Err(fail(format!(
            "bank {bank:02o} holds {count} words, not 1024"
        )));
    }
    let sum = bank_sum(words);
    // The bank number is below 44 octal, so it fits.
    let number = u16::try_from(bank).unwrap_or_default();
    if sum != number && sum != !number & 0o77777 {
        return Err(fail(format!(
            "bank {bank:02o} sums to {sum:05o}, not its number"
        )));
    }
    Ok(())
}

/// The ones'-complement sum of a bank, as the AGC self-check computes it: 15-bit words, the
/// overflow wrapped around into the sum.
#[must_use]
pub fn bank_sum(words: &[u16]) -> u16 {
    words.iter().fold(0, |sum, &word| add(sum, word))
}

/// Adds two 15-bit ones'-complement words, wrapping an overflow around.
fn add(a: u16, b: u16) -> u16 {
    let mut sum = signed(a) + signed(b);
    if sum > 0o37777 {
        sum -= 0o37777;
    } else if sum < -0o37777 {
        sum += 0o37777;
    }
    if sum >= 0 {
        u16::try_from(sum).unwrap_or_default()
    } else {
        !u16::try_from(-sum).unwrap_or_default() & 0o77777
    }
}

/// A 15-bit ones'-complement word as a signed integer (−0 reads as 0).
fn signed(word: u16) -> i32 {
    let word = word & 0o77777;
    if word & 0o40000 == 0 {
        i32::from(word)
    } else {
        -i32::from(!word & 0o77777)
    }
}

#[cfg(test)]
mod tests;
