//! The Block II AGC central processor: registers, memory, the basic and extracode instruction
//! sets, with the timing of each instruction in memory cycles (MCT, 11.72 µs).
//!
//! The CPU works like the hardware's sequence of subinstructions:
//!
//! - **B**: every instruction ends by fetching the next one into B and advancing Z, so Z always
//!   holds the address after the instruction being executed.
//! - **INDEX**: it adds to the word it fetches into B.
//! - **Interrupts**: one is taken between two instructions, saving Z in ZRUPT and B in BRUPT;
//!   RESUME puts them back.
//!
//! Source: [SRC-04 assembly language manual, "Central registers", "Memory map", "Interrupt
//! processing" and the notes on each instruction]. Deviation from [SRC-04]: the yaAGC simulator
//! delays interrupts after INDEX. Here, as on the hardware, the indexed instruction waits in
//! BRUPT.

use super::word::{
    MASK15, MINUS_ONE16, MINUS_ZERO16, SIGN15, add, correct, extend, magnitude, negative,
    negative15, overflow, signed, unit,
};

/// Fixed-memory banks (00 to 43 octal).
pub const FIXED_BANKS: usize = 0o44;
/// Words in a fixed bank.
pub const FIXED_WORDS: usize = 0o2000;
/// Erasable-memory banks (E0 to E7).
pub const ERASABLE_BANKS: usize = 8;
/// Words in an erasable bank.
pub const ERASABLE_WORDS: usize = 0o400;
/// I/O channels addressable by the channel instructions (9 bits).
pub const CHANNELS: usize = 0o1000;

/// The core rope: 36 banks of 1,024 words.
pub type Fixed = [[u16; FIXED_WORDS]; FIXED_BANKS];

/// Addresses of the central and special registers.
pub mod reg {
    /// Accumulator (16 bits).
    pub const A: u16 = 0;
    /// Lower product register; also channel 1.
    pub const L: u16 = 1;
    /// Return address (16 bits); also channel 2.
    pub const Q: u16 = 2;
    /// Erasable bank register.
    pub const EB: u16 = 3;
    /// Fixed bank register.
    pub const FB: u16 = 4;
    /// Program counter (12 bits).
    pub const Z: u16 = 5;
    /// Both banks.
    pub const BB: u16 = 6;
    /// Hard-wired zero.
    pub const ZERO: u16 = 7;
    /// Saved A during an interrupt (by the program).
    pub const ARUPT: u16 = 0o10;
    /// Saved L during an interrupt (by the program).
    pub const LRUPT: u16 = 0o11;
    /// Saved Q during an interrupt (by the program).
    pub const QRUPT: u16 = 0o12;
    /// Return address of an interrupt (by the hardware).
    pub const ZRUPT: u16 = 0o15;
    /// Saved BB during an interrupt (by the program).
    pub const BBRUPT: u16 = 0o16;
    /// The instruction to resume with (by the hardware).
    pub const BRUPT: u16 = 0o17;
    /// Cycle right.
    pub const CYR: u16 = 0o20;
    /// Shift right.
    pub const SR: u16 = 0o21;
    /// Cycle left.
    pub const CYL: u16 = 0o22;
    /// Edit polish opcode.
    pub const EDOP: u16 = 0o23;
    /// Master clock, high word.
    pub const TIME2: u16 = 0o24;
    /// Master clock, low word (10 ms).
    pub const TIME1: u16 = 0o25;
    /// Waitlist timer.
    pub const TIME3: u16 = 0o26;
    /// T4RUPT timer.
    pub const TIME4: u16 = 0o27;
    /// Autopilot timer.
    pub const TIME5: u16 = 0o30;
    /// RCS jet timer (1/1600 s).
    pub const TIME6: u16 = 0o31;
}

/// The interrupts, in priority order (the first is served first).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interrupt {
    /// TIME6 counted down to zero: RCS jet timing.
    T6,
    /// TIME5 overflowed: autopilot.
    T5,
    /// TIME3 overflowed: waitlist.
    T3,
    /// TIME4 overflowed: DSKY and housekeeping.
    T4,
    /// A main DSKY key.
    Key1,
    /// A navigation DSKY key (absent in the LM).
    Key2,
    /// An uplink word in INLINK.
    Uplink,
    /// The downlink is ready for words.
    Downlink,
    /// A radar word is ready.
    Radar,
    /// Hand controller (RUPT10).
    Hand,
}

impl Interrupt {
    /// All interrupts, in priority order.
    pub const ALL: [Self; 10] = [
        Self::T6,
        Self::T5,
        Self::T3,
        Self::T4,
        Self::Key1,
        Self::Key2,
        Self::Uplink,
        Self::Downlink,
        Self::Radar,
        Self::Hand,
    ];

    /// The fixed address the interrupt vectors to: 4004, 4010, … 4050 octal.
    #[must_use]
    pub const fn vector(self) -> u16 {
        0o4004 + 4 * self as u16
    }

    const fn bit(self) -> u16 {
        1 << self as u16
    }
}

/// The AGC's central processor with its memories and channels.
#[derive(Clone)]
pub struct Cpu {
    a: u16,
    l: u16,
    q: u16,
    z: u16,
    eb: u16,
    fb: u16,
    /// The next instruction, already fetched (16 bits: an INDEX sum may overflow).
    b: u16,
    /// B was formed by INDEX: TC 3, 4 and 6 are then plain transfers.
    indexed: bool,
    /// The next instruction is an extracode.
    extracode: bool,
    /// Interrupts inhibited by INHINT.
    inhibit: bool,
    /// An interrupt is being served (until RESUME).
    in_rupt: bool,
    /// Requested interrupts, one bit each in [`Interrupt`] order.
    pending: u16,
    erasable: [[u16; ERASABLE_WORDS]; ERASABLE_BANKS],
    fixed: Box<Fixed>,
    channels: [u16; CHANNELS],
    /// Memory cycles elapsed.
    cycles: u64,
}

impl std::fmt::Debug for Cpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cpu")
            .field("a", &format_args!("{:06o}", self.a))
            .field("l", &format_args!("{:05o}", self.l))
            .field("q", &format_args!("{:06o}", self.q))
            .field("z", &format_args!("{:04o}", self.z))
            .field("bb", &format_args!("{:05o}", self.bb()))
            .field("cycles", &self.cycles)
            .finish_non_exhaustive()
    }
}

impl Cpu {
    /// A computer with this rope, erasable memory cleared, started as after a GOJAM: at
    /// fixed address 4000.
    #[must_use]
    pub fn new(fixed: Box<Fixed>) -> Self {
        let mut cpu = Self {
            a: 0,
            l: 0,
            q: 0,
            z: 0,
            eb: 0,
            fb: 0,
            b: 0,
            indexed: false,
            extracode: false,
            inhibit: false,
            in_rupt: false,
            pending: 0,
            erasable: [[0; ERASABLE_WORDS]; ERASABLE_BANKS],
            fixed,
            channels: [0; CHANNELS],
            cycles: 0,
        };
        cpu.restart();
        cpu
    }

    /// A hardware restart (GOJAM): execution resumes at 4000, interrupts and the extracode
    /// flag are cleared. Memory is kept.
    pub fn restart(&mut self) {
        self.extracode = false;
        self.indexed = false;
        self.inhibit = false;
        self.in_rupt = false;
        self.pending = 0;
        self.z = 0o4000;
        self.fetch();
    }

    /// Executes one instruction, or enters an interrupt, and returns the memory cycles it took.
    pub fn step(&mut self) -> u32 {
        let cycles = if let Some(interrupt) = self.interrupt_due() {
            self.rupt(interrupt)
        } else {
            let (instruction, extracode, indexed) = (self.b, self.extracode, self.indexed);
            self.extracode = false;
            self.indexed = false;
            if extracode {
                self.extended(correct(instruction))
            } else {
                self.basic(correct(instruction), indexed)
            }
        };
        self.cycles += u64::from(cycles);
        cycles
    }

    /// Requests an interrupt; it is served when the program allows it.
    pub fn request(&mut self, interrupt: Interrupt) {
        self.pending |= interrupt.bit();
    }

    /// Whether an interrupt is requested and not yet served.
    #[must_use]
    pub fn requested(&self, interrupt: Interrupt) -> bool {
        self.pending & interrupt.bit() != 0
    }

    /// Memory cycles since the computer was made.
    #[must_use]
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// The accumulator, 16 bits.
    #[must_use]
    pub fn a(&self) -> u16 {
        self.a
    }

    /// The L register, 15 bits.
    #[must_use]
    pub fn l(&self) -> u16 {
        self.l
    }

    /// The Q register, 16 bits.
    #[must_use]
    pub fn q(&self) -> u16 {
        self.q
    }

    /// The program counter: the address after the next instruction to execute.
    #[must_use]
    pub fn z(&self) -> u16 {
        self.z
    }

    /// The next instruction, already fetched (16 bits).
    #[must_use]
    pub fn b(&self) -> u16 {
        self.b
    }

    /// Both bank registers: fixed bank in bits 15–11, erasable bank in bits 3–1.
    #[must_use]
    pub fn bb(&self) -> u16 {
        self.fb | (self.eb >> 8)
    }

    /// Whether the next instruction is an extracode.
    #[must_use]
    pub fn extracode(&self) -> bool {
        self.extracode
    }

    /// Whether INHINT is in force.
    #[must_use]
    pub fn inhibited(&self) -> bool {
        self.inhibit
    }

    /// Whether an interrupt is being served.
    #[must_use]
    pub fn in_interrupt(&self) -> bool {
        self.in_rupt
    }

    /// A word as the program would read it at this address, with the current banks, but
    /// without the side effects of a read (16 bits for A and Q, sign-extended otherwise).
    #[must_use]
    pub fn peek(&self, address: u16) -> u16 {
        self.read(address & 0o7777)
    }

    /// A word of erasable memory, bank E0–E7 and offset 0–377 octal.
    #[must_use]
    pub fn erasable(&self, bank: usize, offset: usize) -> u16 {
        self.erasable[bank][offset]
    }

    /// Stores a word in erasable memory, bank E0–E7 and offset 0–377 octal, as a ground loader
    /// would; the central registers at 0–7 are set through [`Cpu::poke`].
    pub fn set_erasable(&mut self, bank: usize, offset: usize, word: u16) {
        self.erasable[bank][offset] = word & MASK15;
    }

    /// Writes a word as the program would at this address (16 bits for A and Q), without
    /// editing CYR, SR, CYL or EDOP.
    pub fn poke(&mut self, address: u16, value: u16) {
        let address = address & 0o7777;
        if (reg::CYR..=reg::EDOP).contains(&address) {
            *self.cell(address) = correct(value);
        } else {
            self.write(address, value);
        }
    }

    /// An I/O channel, 15 bits (L and Q for channels 1 and 2).
    #[must_use]
    pub fn channel(&self, channel: u16) -> u16 {
        correct(self.read_channel(channel & 0o777))
    }

    /// Sets an input channel, as the spacecraft's wiring would.
    pub fn set_channel(&mut self, channel: u16, word: u16) {
        self.write_channel(channel & 0o777, extend(word));
    }

    /// The rope this computer runs.
    #[must_use]
    pub fn fixed(&self) -> &Fixed {
        &self.fixed
    }

    /// The fixed bank selected for 2000–3777, the superbank bit taken into account.
    #[must_use]
    pub fn fixed_bank(&self) -> usize {
        let bank = usize::from(self.fb >> 10);
        if bank >= 0o30 && self.channels[7] & 0o100 != 0 {
            bank + 0o10
        } else {
            bank
        }
    }

    /// The erasable bank selected for 1400–1777.
    #[must_use]
    pub fn erasable_bank(&self) -> usize {
        usize::from(self.eb >> 8)
    }

    // ----- interrupts -----

    fn interrupt_due(&self) -> Option<Interrupt> {
        if self.pending == 0
            || self.inhibit
            || self.in_rupt
            || self.extracode
            || overflow(self.a) != 0
        {
            return None;
        }
        Interrupt::ALL
            .into_iter()
            .find(|interrupt| self.pending & interrupt.bit() != 0)
    }

    /// Enters an interrupt: ZRUPT and BRUPT keep where and what to resume with (3 MCT).
    fn rupt(&mut self, interrupt: Interrupt) -> u32 {
        self.pending &= !interrupt.bit();
        self.erasable[0][usize::from(reg::ZRUPT)] = self.z;
        self.erasable[0][usize::from(reg::BRUPT)] = correct(self.b);
        self.in_rupt = true;
        self.z = interrupt.vector();
        self.fetch();
        3
    }

    // ----- memory -----

    /// The erasable cell at an address below 2000 (not a central register).
    fn cell(&mut self, address: u16) -> &mut u16 {
        let bank = if address < 0o1400 {
            usize::from(address >> 8)
        } else {
            self.erasable_bank()
        };
        &mut self.erasable[bank][usize::from(address & 0o377)]
    }

    /// Reads a 12-bit address: 16 bits from A and Q, sign-extended 15 bits otherwise.
    fn read(&self, address: u16) -> u16 {
        match address {
            reg::A => self.a,
            reg::L => extend(self.l),
            reg::Q => self.q,
            reg::EB => self.eb,
            reg::FB => self.fb,
            reg::Z => self.z,
            reg::BB => self.bb(),
            reg::ZERO => 0,
            0o10..=0o1777 => {
                let bank = if address < 0o1400 {
                    usize::from(address >> 8)
                } else {
                    self.erasable_bank()
                };
                extend(self.erasable[bank][usize::from(address & 0o377)])
            }
            0o2000..=0o3777 => self
                .fixed
                .get(self.fixed_bank())
                .map_or(0, |bank| extend(bank[usize::from(address & 0o1777)])),
            0o4000..=0o5777 => extend(self.fixed[2][usize::from(address & 0o1777)]),
            _ => extend(self.fixed[3][usize::from(address & 0o1777)]),
        }
    }

    /// Writes a 12-bit address: A and Q take all 16 bits, the other registers the corrected 15;
    /// the editing registers edit what they are given; fixed memory ignores writes.
    fn write(&mut self, address: u16, value: u16) {
        match address {
            reg::A => self.a = value,
            reg::L => self.l = correct(value),
            reg::Q => self.q = value,
            reg::EB => self.eb = correct(value) & 0o3400,
            reg::FB => self.fb = correct(value) & 0o76000,
            reg::Z => self.z = correct(value) & 0o7777,
            reg::BB => {
                let word = correct(value);
                self.fb = word & 0o76000;
                self.eb = (word & 7) << 8;
            }
            reg::ZERO | 0o2000.. => {}
            reg::CYR..=reg::EDOP => *self.cell(address) = edit(address, correct(value)),
            _ => *self.cell(address) = correct(value),
        }
    }

    /// After a read, the erasable word is written back: CYR, SR, CYL and EDOP edit it again.
    fn rewrite(&mut self, address: u16) {
        if (reg::CYR..=reg::EDOP).contains(&address) {
            let word = *self.cell(address);
            *self.cell(address) = edit(address, word);
        }
    }

    /// Reads and writes back, as instructions that only read their operand do.
    fn load(&mut self, address: u16) -> u16 {
        let value = self.read(address);
        self.rewrite(address);
        value
    }

    fn read_channel(&self, channel: u16) -> u16 {
        match channel {
            1 => extend(self.l),
            2 => self.q,
            _ => extend(self.channels[usize::from(channel)]),
        }
    }

    fn write_channel(&mut self, channel: u16, value: u16) {
        match channel {
            1 => self.l = correct(value),
            2 => self.q = value,
            // Only the superbank bits of channel 7 exist.
            7 => self.channels[7] = correct(value) & 0o160,
            _ => self.channels[usize::from(channel)] = correct(value),
        }
    }

    /// Fetches the next instruction into B and advances Z.
    fn fetch(&mut self) {
        self.b = self.read(self.z);
        self.z = (self.z + 1) & 0o7777;
    }

    fn skip(&mut self, words: u16) {
        self.z = (self.z + words) & 0o7777;
    }

    /// An INCR or AUG that overflows a timer: TIME1 carries into TIME2, TIME3–TIME5 interrupt.
    fn counter_overflow(&mut self, address: u16, result: u16) {
        if overflow(result) == 0 {
            return;
        }
        match address {
            reg::TIME1 => {
                let time2 = add(self.read(reg::TIME2), 1);
                self.write(reg::TIME2, time2);
            }
            reg::TIME3 => self.request(Interrupt::T3),
            reg::TIME4 => self.request(Interrupt::T4),
            reg::TIME5 => self.request(Interrupt::T5),
            _ => {}
        }
    }

    // ----- instructions -----

    /// A basic instruction.
    fn basic(&mut self, word: u16, indexed: bool) -> u32 {
        let k12 = word & 0o7777;
        let k10 = word & 0o1777;
        let quarter = (word >> 10) & 3;
        match word >> 12 {
            0 => match k12 {
                3 if !indexed => {
                    // RELINT
                    self.inhibit = false;
                    self.fetch();
                    1
                }
                4 if !indexed => {
                    // INHINT
                    self.inhibit = true;
                    self.fetch();
                    1
                }
                6 if !indexed => {
                    // EXTEND
                    self.extracode = true;
                    self.fetch();
                    1
                }
                _ => {
                    // TC: the target is read before Q changes, so that TC Q returns.
                    let next = self.read(k12);
                    self.q = self.z;
                    self.b = next;
                    self.z = (k12 + 1) & 0o7777;
                    1
                }
            },
            1 if quarter == 0 => self.ccs(k10),
            1 => {
                // TCF
                self.z = k12;
                self.fetch();
                1
            }
            2 => match quarter {
                0 => self.das(k10),
                1 => {
                    // LXCH
                    let old = self.read(k10);
                    self.write(k10, extend(self.l));
                    self.l = correct(old);
                    self.fetch();
                    2
                }
                2 => {
                    // INCR
                    let result = add(self.read(k10), 1);
                    self.write(k10, result);
                    self.counter_overflow(k10, result);
                    self.fetch();
                    2
                }
                _ => {
                    // ADS
                    let sum = add(self.read(k10), self.a);
                    self.write(k10, sum);
                    self.a = sum;
                    self.fetch();
                    2
                }
            },
            3 => {
                // CA
                self.a = self.load(k12);
                self.fetch();
                2
            }
            4 => {
                // CS
                self.a = !self.load(k12);
                self.fetch();
                2
            }
            5 => match quarter {
                0 if k10 == reg::BRUPT && !indexed => {
                    // RESUME
                    self.z = self.erasable[0][usize::from(reg::ZRUPT)] & 0o7777;
                    self.b = extend(self.erasable[0][usize::from(reg::BRUPT)]);
                    self.in_rupt = false;
                    2
                }
                0 => self.index(k10, false),
                1 => self.dxch(k10),
                2 => {
                    // TS (OVSK for TS A)
                    let carry = overflow(self.a);
                    if k10 != reg::A {
                        self.write(k10, self.a);
                        if carry != 0 {
                            self.a = unit(carry);
                        }
                    }
                    if carry != 0 {
                        self.skip(1);
                    }
                    self.fetch();
                    2
                }
                _ => {
                    // XCH
                    let old = self.read(k10);
                    self.write(k10, self.a);
                    self.a = old;
                    self.fetch();
                    2
                }
            },
            6 => {
                // AD
                let operand = self.load(k12);
                self.a = add(self.a, operand);
                self.fetch();
                2
            }
            _ => {
                // MASK
                let operand = self.load(k12);
                self.a = if k12 == reg::A || k12 == reg::Q {
                    self.a & operand
                } else {
                    extend(correct(self.a) & correct(operand))
                };
                self.fetch();
                2
            }
        }
    }

    /// An extracode, after EXTEND.
    fn extended(&mut self, word: u16) -> u32 {
        let k12 = word & 0o7777;
        let k10 = word & 0o1777;
        let quarter = (word >> 10) & 3;
        match word >> 12 {
            0 => self.io((word >> 9) & 7, word & 0o777),
            1 if quarter == 0 => self.dv(k10),
            1 => {
                // BZF
                let taken = self.a == 0 || self.a == MINUS_ZERO16;
                self.branch(taken, k12)
            }
            2 => match quarter {
                0 => self.msu(k10),
                1 => {
                    // QXCH
                    let old = self.read(k10);
                    self.write(k10, self.q);
                    self.q = old;
                    self.fetch();
                    2
                }
                2 => {
                    // AUG
                    let value = self.read(k10);
                    let result = add(value, if negative(value) { MINUS_ONE16 } else { 1 });
                    self.write(k10, result);
                    self.counter_overflow(k10, result);
                    self.fetch();
                    2
                }
                _ => {
                    // DIM
                    let value = self.read(k10);
                    let result = match value {
                        0 | MINUS_ZERO16 => value,
                        _ if negative(value) => add(value, 1),
                        _ => add(value, MINUS_ONE16),
                    };
                    self.write(k10, result);
                    self.fetch();
                    2
                }
            },
            3 => {
                // DCA: the low word (at K+1, the address field) first.
                let high = (k12 + 0o7777) & 0o7777;
                self.l = correct(self.load(k12));
                self.a = self.load(high);
                self.fetch();
                3
            }
            4 => {
                // DCS
                let high = (k12 + 0o7777) & 0o7777;
                self.l = correct(!self.load(k12));
                self.a = !self.load(high);
                self.fetch();
                3
            }
            5 => self.index(k12, true),
            6 if quarter == 0 => {
                // SU
                let operand = self.load(k10);
                self.a = add(self.a, !operand);
                self.fetch();
                2
            }
            6 => {
                // BZMF
                let taken = self.a == 0 || negative(self.a);
                self.branch(taken, k12)
            }
            _ => self.mp(k12),
        }
    }

    /// BZF and BZMF: 1 MCT when taken, 2 otherwise.
    fn branch(&mut self, taken: bool, target: u16) -> u32 {
        if taken {
            self.z = target;
            self.fetch();
            1
        } else {
            self.fetch();
            2
        }
    }

    /// CCS: A gets the diminished absolute value; the branch follows the sign of the operand.
    fn ccs(&mut self, address: u16) -> u32 {
        let value = self.load(address);
        let skip = match (overflow(value), value) {
            (1, _) => 0,
            (-1, _) => 2,
            (_, 0) => 1,
            (_, MINUS_ZERO16) => 3,
            _ if negative(value) => 2,
            _ => 0,
        };
        let absolute = if negative(value) { !value } else { value };
        self.a = if absolute > 1 {
            add(absolute, MINUS_ONE16)
        } else {
            0
        };
        self.skip(skip);
        self.fetch();
        2
    }

    /// DAS (and DDOUBL for DAS A): double-precision add of A,L to K−1,K.
    fn das(&mut self, address: u16) -> u32 {
        let high = (address + 0o7777) & 0o7777;
        let low_sum = add(self.read(address), extend(self.l));
        let high_sum = add(add(self.read(high), self.a), unit(overflow(low_sum)));
        if address == reg::L {
            // DDOUBL: the sum stays in A,L.
            self.a = high_sum;
            self.l = correct(low_sum);
        } else {
            self.write(address, low_sum);
            self.write(high, high_sum);
            self.a = unit(overflow(high_sum));
            self.l = 0;
        }
        self.fetch();
        3
    }

    /// DXCH (DTCF and DTCB for FB,Z and Z,BB): the low word first.
    fn dxch(&mut self, address: u16) -> u32 {
        let high = (address + 0o7777) & 0o7777;
        let low = self.read(address);
        self.write(address, extend(self.l));
        self.l = correct(low);
        let old = self.read(high);
        self.write(high, self.a);
        self.a = old;
        self.fetch();
        3
    }

    /// INDEX: the next instruction is fetched with the operand added to it.
    fn index(&mut self, address: u16, extracode: bool) -> u32 {
        let operand = extend(correct(self.load(address)));
        let next = self.read(self.z);
        self.b = add(next, operand);
        self.skip(1);
        self.indexed = true;
        self.extracode = extracode;
        2
    }

    /// READ, WRITE, RAND, WAND, ROR, WOR, RXOR and EDRUPT.
    fn io(&mut self, peripheral: u16, channel: u16) -> u32 {
        let combine = |cpu: &Self, operand: u16, op: fn(u16, u16) -> u16| {
            if channel == reg::Q {
                op(cpu.a, operand)
            } else {
                extend(op(correct(cpu.a), correct(operand)))
            }
        };
        match peripheral {
            0 => self.a = self.read_channel(channel),
            1 => self.write_channel(channel, self.a),
            2 | 3 => {
                self.a = combine(self, self.read_channel(channel), |a, b| a & b);
                if peripheral == 3 {
                    self.write_channel(channel, self.a);
                }
            }
            4 | 5 => {
                self.a = combine(self, self.read_channel(channel), |a, b| a | b);
                if peripheral == 5 {
                    self.write_channel(channel, self.a);
                }
            }
            6 => self.a = combine(self, self.read_channel(channel), |a, b| a ^ b),
            _ => {
                // EDRUPT: as if interrupted, and continue at address 0.
                self.in_rupt = true;
                self.erasable[0][usize::from(reg::ZRUPT)] = self.z;
                self.z = 0;
                self.fetch();
                return 3;
            }
        }
        self.fetch();
        2
    }

    /// DV: A,L divided by K; quotient in A, remainder in L.
    fn dv(&mut self, address: u16) -> u32 {
        let divisor = correct(self.load(address));
        let high = correct(self.a);
        let (low, high_magnitude, low_magnitude) = (self.l, magnitude(high), magnitude(self.l));
        // The dividend's sign is A's, or L's when A is ±0.
        let dividend_negative = if high_magnitude == 0 {
            negative15(low)
        } else {
            negative15(high)
        };
        let quotient_negative = dividend_negative != negative15(divisor);
        let mut dividend = u64::from(high_magnitude) << 14;
        // A low word of the other sign is subtracted.
        if negative15(low) == dividend_negative || low_magnitude == 0 {
            dividend += u64::from(low_magnitude);
        } else {
            dividend = dividend.saturating_sub(u64::from(low_magnitude));
        }
        let divisor_magnitude = u64::from(magnitude(divisor));
        if dividend == 0 {
            // A ±0 dividend leaves L; A is ±37777 if the divisor is also 0.
            let quotient = if divisor_magnitude == 0 { 0o37777 } else { 0 };
            self.a = extend(signed(quotient, quotient_negative));
        } else if dividend >= divisor_magnitude << 14 {
            // A divisor not larger than the dividend: ±37777, and the dividend in L.
            self.a = extend(signed(0o37777, quotient_negative));
            self.l = high;
        } else {
            let quotient = dividend / divisor_magnitude;
            let remainder = dividend % divisor_magnitude;
            self.a = extend(signed(quotient as u32, quotient_negative));
            self.l = signed(remainder as u32, dividend_negative);
        }
        self.fetch();
        6
    }

    /// MSU: the difference of two unsigned (two's complement) words, in ones' complement.
    fn msu(&mut self, address: u16) -> u32 {
        let operand = correct(self.load(address));
        let difference = correct(self.a).wrapping_sub(operand) & MASK15;
        let result = if difference & SIGN15 == 0 {
            difference
        } else {
            difference.wrapping_sub(1) & MASK15
        };
        self.a = extend(result);
        self.fetch();
        2
    }

    /// MP: A times K, the product's high word in A and low word in L.
    fn mp(&mut self, address: u16) -> u32 {
        let operand = correct(self.load(address));
        let factor = correct(self.a);
        let product = magnitude(factor) * magnitude(operand);
        let negative = if product == 0 {
            magnitude(factor) == 0
                && magnitude(operand) != 0
                && negative15(factor) != negative15(operand)
        } else {
            negative15(factor) != negative15(operand)
        };
        self.a = extend(signed(product >> 14, negative));
        self.l = signed(product & 0o37777, negative);
        self.fetch();
        3
    }
}

/// What an editing register keeps of a word written to it.
fn edit(address: u16, word: u16) -> u16 {
    match address {
        reg::CYR => (word >> 1) | ((word & 1) << 14),
        reg::SR => (word >> 1) | (word & SIGN15),
        reg::CYL => ((word << 1) & MASK15) | (word >> 14),
        _ => (word >> 7) & 0o177,
    }
}
