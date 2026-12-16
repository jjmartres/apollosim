//! Debugging the running computer (APS-88): where it is in fixed memory, and the breakpoints
//! and single steps [`super::Computer`] offers.
//!
//! The instruction about to run is in B; it was fetched from the address before Z. In
//! 2000–3777 that is a word of the fixed bank selected (superbank included), in 4000–7777 one of
//! fixed-fixed banks 2 and 3; below 2000 it is erasable memory, which has no source line.

use std::fmt;

use apollosim_rope::source::address;
pub use apollosim_rope::source::{SourceLine, SourceMap};

use super::cpu::Cpu;

/// A word of fixed memory: its bank (fixed-fixed 4000–7777 are banks 2 and 3) and its offset in
/// the bank, 0–1777.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Location {
    /// The fixed bank, 0–43 (octal).
    pub bank: usize,
    /// The offset in the bank, 0–1777 (octal).
    pub offset: usize,
}

impl Location {
    /// The word at `address` (12 bits) with `fixed_bank` selected; `None` in erasable memory.
    #[must_use]
    pub fn at(address: u16, fixed_bank: usize) -> Option<Self> {
        let address = usize::from(address & 0o7777);
        match address {
            0o2000..=0o3777 => Some(Self {
                bank: fixed_bank,
                offset: address - 0o2000,
            }),
            0o4000..=0o7777 => Some(Self {
                bank: 2 + (address - 0o4000) / 0o2000,
                offset: address % 0o2000,
            }),
            _ => None,
        }
    }

    /// Where the instruction about to run was fetched from: the address before Z.
    #[must_use]
    pub fn of(cpu: &Cpu) -> Option<Self> {
        Self::at(cpu.z().wrapping_sub(1), cpu.fixed_bank())
    }
}

impl fmt::Display for Location {
    /// As the listing writes it: `BB,AAAA`, or `AAAA` in fixed-fixed memory.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&address(self.bank, self.offset))
    }
}

impl std::str::FromStr for Location {
    type Err = String;

    /// `BB,AAAA` (bank, address 2000–3777) or `AAAA` (4000–7777), in octal.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bad = || format!("not an address: {text} (BB,AAAA or 4000-7777, octal)");
        let octal = |s: &str| usize::from_str_radix(s.trim(), 8).map_err(|_| bad());
        match text.split_once(',') {
            Some((bank, address)) => {
                let (bank, address) = (octal(bank)?, octal(address)?);
                if bank < apollosim_rope::BANKS && (0o2000..=0o3777).contains(&address) {
                    Ok(Self {
                        bank,
                        offset: address - 0o2000,
                    })
                } else {
                    Err(bad())
                }
            }
            None => match octal(text)? {
                address @ 0o4000..=0o7777 => Ok(Self {
                    bank: 2 + (address - 0o4000) / 0o2000,
                    offset: address % 0o2000,
                }),
                _ => Err(bad()),
            },
        }
    }
}
