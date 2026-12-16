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
//! - **DOWNRUPT**: every 20 ms, when the telemetry has taken the two downlink words (channels
//!   34 and 35), whether or not the program wrote them (APS-87). Deviation from [SRC-31], which
//!   sends the next one 20 ms after both channels are written: the telemetry's pace is its own
//!   [SRC-01 `FRESH_START_AND_RESTART.agc` STARTSUB: "NEXT 20MS DOWNRUPT"].
//!
//! Source: [SRC-04 assembly language manual, "Central registers", "Memory map", "Interrupt
//! processing" and the notes on each instruction]. Where the manual is silent (a ±0 quotient,
//! TS Z with overflow, DAS on L,Q, an indexed RELINT, no interrupt just before INHINT, RELINT
//! or EXTEND), the CPU does what the Virtual AGC emulator does [SRC-31], which runs the flight
//! software. Deviation from [SRC-31]: an interrupt may follow INDEX, the indexed instruction
//! waiting in BRUPT; and a division that overflows gives ±37777 with the dividend in L, not
//! the hardware's bit-by-bit result.

use std::cell::Cell;
use std::collections::VecDeque;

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
    /// KEYRUPT2, MARKRUPT in the LM: optics marks and the rate-of-descent switch (channel 16).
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
    /// Unprogrammed sequences waiting for a memory cycle to steal.
    counts: VecDeque<(u16, Sequence)>,
    /// The scaler: counts of 1/3200 s since the computer was made, which time the counters
    /// and the alarms.
    scaler: u64,
    /// The hardware alarms' watch.
    watch: Watch,
    /// Hardware restarts (GOJAM) caused by an alarm.
    restarts: u32,
    /// Instructions executed (interrupt entries and counter cycles left out).
    instructions: u64,
    /// The DSKY's RESTART light, lit by an alarm's GOJAM.
    restart_light: bool,
    /// Words written to channel 10, the DSKY relays, not yet taken by the display.
    relay_words: VecDeque<u16>,
    /// When the next DOWNRUPT is due, in memory cycles.
    downrupt_at: u64,
}

/// The most relay words kept for the display; older ones are dropped.
const RELAY_WORDS: usize = 256;

/// The unprogrammed sequences that update counters between instructions, one memory cycle each.
///
/// Source: [SRC-04 assembly language manual, "Unprogrammed sequences"].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sequence {
    /// +1 in ones' complement (timers, accelerometers); an overflow leaves +0.
    Pinc,
    /// −1 in ones' complement; an overflow leaves −0.
    Minc,
    /// +1 in two's complement (CDU angles).
    Pcdu,
    /// −1 in two's complement.
    Mcdu,
    /// Toward zero, emitting a pulse of the counter's sign; at ±0, the ZOUT signal (TIME6 and
    /// the output counters).
    Dinc,
    /// Shifts a 0 in (serial inputs: INLINK, RNRAD).
    Shinc,
    /// Shifts a 1 in.
    Shanc,
}

/// The hardware alarms that restart the computer (GOJAM).
///
/// Each watches a window timed by the scaler, as the Virtual AGC emulator models them from
/// the schematics [SRC-31].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alarm {
    /// For 5 ms, nothing but TC and TCF ran, or none ran: the program loops on transfers, or
    /// never transfers.
    TcTrap,
    /// For 140 ms, the computer stayed in one interrupt, or took none.
    RuptLock,
    /// For 0.64 s, nothing accessed NEWJOB (erasable 67, which the Executive tests whenever
    /// it is idle); checked every 1.28 s.
    NightWatchman,
}

impl Alarm {
    /// The bit the alarm sets in channel 77, the restart monitor.
    #[must_use]
    pub const fn bit(self) -> u16 {
        match self {
            Self::TcTrap => 0o4,
            Self::RuptLock => 0o10,
            Self::NightWatchman => 0o20,
        }
    }
}

/// NEWJOB, the cell the night watchman is wired to.
pub const NEWJOB: u16 = 0o67;
/// Clock pulses (1.024 MHz) per memory cycle.
const PULSES_PER_CYCLE: u64 = 12;
/// The telemetry's pace, a pair of downlink words every 20 ms, in memory cycles.
const DOWNRUPT_CYCLES: u64 = 1_707;
/// Clock pulses per scaler count (1/3200 s).
const SCALER_PULSES: u64 = 320;

/// The alarms' flags: each is raised when its window opens and lowered by what proves the
/// program sane; one still raised when the window closes sounds the alarm.
#[derive(Debug, Clone, Default)]
struct Watch {
    /// Only TC and TCF ran in this 5 ms window.
    only_transfers: bool,
    /// No TC or TCF ran in this window.
    no_transfer: bool,
    /// The computer stayed in one interrupt in this 140 ms window.
    rupt_lock: bool,
    /// No interrupt ran in this window.
    no_rupt: bool,
    /// NEWJOB was not accessed in this 0.64 s window.
    night_watchman: Cell<bool>,
    /// The last instruction was a BZF or BZMF that branched (a transient on the TC line).
    branched: bool,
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
            extracode: false,
            inhibit: false,
            in_rupt: false,
            pending: 0,
            erasable: [[0; ERASABLE_WORDS]; ERASABLE_BANKS],
            fixed,
            channels: [0; CHANNELS],
            cycles: 0,
            counts: VecDeque::new(),
            scaler: 0,
            watch: Watch::default(),
            restarts: 0,
            instructions: 0,
            restart_light: false,
            relay_words: VecDeque::new(),
            downrupt_at: DOWNRUPT_CYCLES,
        };
        // Channels 30–33 are inverted (a 0 bit is a signal present): no signal, except the
        // stable member's temperature in its limits (channel 30 bit 15).
        cpu.channels[0o30] = 0o37777;
        cpu.channels[0o31..=0o33].fill(MASK15);
        cpu.restart();
        cpu
    }

    /// A hardware restart (GOJAM): execution resumes at 4000, interrupts and the extracode
    /// flag are cleared. Memory is kept.
    pub fn restart(&mut self) {
        // The output channels are reset; channel 7 (SUPERBNK) is not [SRC-01
        // INPUT_OUTPUT_CHANNEL_BIT_DESCRIPTIONS.agc].
        for channel in [0o5, 0o6, 0o10, 0o11, 0o12, 0o13, 0o14, 0o34, 0o35] {
            self.channels[channel] = 0;
        }
        // UPLINK TOO FAST (channel 33 bit 11, inverted) is reset.
        self.channels[0o33] |= 0o2000;
        self.counts.clear();
        self.watch.branched = false;
        // GOJAM then TC 4000: Q keeps where the program was.
        self.q = self.z;
        self.extracode = false;
        self.inhibit = false;
        self.in_rupt = false;
        self.pending = 0;
        self.z = 0o4000;
        self.fetch();
    }

    /// Executes one instruction, enters an interrupt or runs one counter update (a stolen
    /// cycle), and returns the memory cycles it took.
    pub fn step(&mut self) -> u32 {
        if let Some(alarm) = self.tick() {
            self.alarm(alarm);
        }
        if self.cycles >= self.downrupt_at {
            self.downrupt_at += DOWNRUPT_CYCLES;
            self.request(Interrupt::Downlink);
        }
        let cycles = if let Some((address, sequence)) = self.counts.pop_front() {
            self.unprogrammed(address, sequence);
            1
        } else if let Some(interrupt) = self.interrupt_due() {
            let cycles = self.rupt(interrupt);
            self.watched(false, false);
            cycles
        } else {
            let (instruction, extracode) = (self.b, self.extracode);
            self.extracode = false;
            let word = correct(instruction);
            let (transfer, transient) = if extracode {
                (false, false)
            } else {
                (is_transfer(word), is_transient(word))
            };
            let branched = std::mem::take(&mut self.watch.branched);
            self.instructions += 1;
            let cycles = if extracode {
                self.extended(word)
            } else {
                self.basic(word)
            };
            self.watched(transfer, transient || (branched && word != 6));
            cycles
        };
        self.cycles += u64::from(cycles);
        cycles
    }

    /// Lowers the alarms' flags after an instruction or an interrupt entry: whether it was a
    /// TC or TCF, or caused a transient on the TC line.
    fn watched(&mut self, transfer: bool, transient: bool) {
        if self.in_rupt {
            self.watch.no_rupt = false;
        } else {
            self.watch.rupt_lock = false;
        }
        if transfer || transient {
            self.watch.no_transfer = false;
        }
        if !transfer {
            self.watch.only_transfers = false;
        }
    }

    /// A hardware alarm: it sets its bit in channel 77 and restarts the computer.
    pub(super) fn alarm(&mut self, alarm: Alarm) {
        self.restarts += 1;
        self.restart_light = true;
        self.channels[0o77] |= alarm.bit();
        self.restart();
    }

    /// Queues an unprogrammed sequence on a counter, as an external pulse does; it runs before
    /// the next instruction.
    pub fn count(&mut self, counter: u16, sequence: Sequence) {
        self.counts.push_back((counter & 0o7777, sequence));
    }

    /// Instructions executed since the computer was made; interrupt entries and counter cycles
    /// are not counted.
    #[must_use]
    pub fn instructions(&self) -> u64 {
        self.instructions
    }

    /// Hardware restarts caused by an alarm since the computer was made.
    #[must_use]
    pub fn restarts(&self) -> u32 {
        self.restarts
    }

    /// Takes the words written to channel 10 (the DSKY relays) since the last call, oldest
    /// first.
    pub fn take_relay_words(&mut self) -> Vec<u16> {
        self.relay_words.drain(..).collect()
    }

    /// Puts the RESTART light out, as the DSKY's RSET key does through its own wire.
    pub fn put_out_restart_light(&mut self) {
        self.restart_light = false;
    }

    /// Whether the DSKY's RESTART light is lit: an alarm restarted the computer, and the
    /// program has not put it out (channel 11 bit 10).
    #[must_use]
    pub fn restart_light(&self) -> bool {
        self.restart_light
    }

    /// The computer's time in clock pulses (1.024 MHz): 12 per memory cycle.
    #[must_use]
    pub fn pulses(&self) -> u64 {
        self.cycles * PULSES_PER_CYCLE
    }

    /// Advances the scaler to the present: each count opens or closes the alarms' windows and
    /// queues the timers' pulses that are due (TIME1 and TIME3 every 10 ms, TIME5 5 ms and
    /// TIME4 7.5 ms after them, TIME6 every 1/1600 s while channel 13 bit 15 enables it).
    /// Returns the alarm that sounded, if any.
    fn tick(&mut self) -> Option<Alarm> {
        let mut alarm = None;
        while self.scaler < self.pulses() / SCALER_PULSES {
            self.scaler += 1;
            let count = self.scaler;
            let watch = &mut self.watch;
            match count & 0o7777 {
                0o4000 => watch.night_watchman.set(true),
                0 if watch.night_watchman.get() => alarm = Some(Alarm::NightWatchman),
                _ => {}
            }
            match count & 0o777 {
                0o400 => (watch.rupt_lock, watch.no_rupt) = (true, true),
                0o300 if watch.rupt_lock || watch.no_rupt => alarm = Some(Alarm::RuptLock),
                _ => {}
            }
            match count & 0o37 {
                0o20 => {
                    (watch.only_transfers, watch.no_transfer) = (true, true);
                    self.count(reg::TIME1, Sequence::Pinc);
                    self.count(reg::TIME3, Sequence::Pinc);
                }
                0 => {
                    if watch.only_transfers || watch.no_transfer {
                        alarm = Some(Alarm::TcTrap);
                    }
                    self.count(reg::TIME5, Sequence::Pinc);
                }
                0o10 => self.count(reg::TIME4, Sequence::Pinc),
                _ => {}
            }
            if count & 1 == 1 && self.channels[0o13] & 0o40000 != 0 {
                self.count(reg::TIME6, Sequence::Dinc);
            }
        }
        alarm
    }

    /// Runs an unprogrammed sequence on a counter; returns the output pulse of DINC (+1, −1)
    /// or 0.
    fn unprogrammed(&mut self, address: u16, sequence: Sequence) -> i8 {
        let word = correct(self.read(address));
        let (result, carry, pulse) = match sequence {
            Sequence::Pinc => {
                let sum = add(extend(word), 1);
                (correct(sum), overflow(sum), 0)
            }
            Sequence::Minc => {
                let sum = add(extend(word), MINUS_ONE16);
                (correct(sum), overflow(sum), 0)
            }
            Sequence::Pcdu => ((word + 1) & MASK15, 0, 0),
            Sequence::Mcdu => (word.wrapping_add(MASK15) & MASK15, 0, 0),
            Sequence::Dinc => match word {
                0 | MASK15 => (word, 0, 0),
                _ if negative15(word) => (correct(add(extend(word), 1)), 0, -1),
                _ => (correct(add(word, MINUS_ONE16)), 0, 1),
            },
            Sequence::Shinc | Sequence::Shanc => {
                let shifted = ((word << 1) & MASK15) | u16::from(sequence == Sequence::Shanc);
                (shifted, i8::from(word & SIGN15 != 0), 0)
            }
        };
        self.write(address, extend(result));
        if sequence == Sequence::Dinc && pulse == 0 && address == reg::TIME6 {
            // ZOUT: T6RUPT, and the counter disables itself.
            self.request(Interrupt::T6);
            self.channels[0o13] &= !0o40000;
        }
        if carry != 0 {
            match (address, sequence) {
                (reg::TIME1, _) => self.count(reg::TIME2, Sequence::Pinc),
                (reg::TIME3, _) => self.request(Interrupt::T3),
                (reg::TIME4, _) => self.request(Interrupt::T4),
                (reg::TIME5, _) => self.request(Interrupt::T5),
                (0o45, Sequence::Shinc | Sequence::Shanc) => self.request(Interrupt::Uplink),
                (0o46, Sequence::Shinc | Sequence::Shanc) => self.request(Interrupt::Radar),
                _ => {}
            }
        }
        pulse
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
        let watchman = self.watch.night_watchman.get();
        let word = self.read(address & 0o7777);
        self.watch.night_watchman.set(watchman);
        word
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
        match channel & 0o777 {
            channel @ (1 | 2) => self.write_channel(channel, extend(word)),
            channel => self.channels[usize::from(channel)] = word & MASK15,
        }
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
            || matches!(correct(self.b), 3 | 4 | 6)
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
            // 15-bit registers read sign-extended, as memory is: a fixed bank from 20 on sets
            // bit 15.
            reg::EB => extend(self.eb),
            reg::FB => extend(self.fb),
            reg::Z => extend(self.z),
            reg::BB => extend(self.bb()),
            reg::ZERO => 0,
            0o10..=0o1777 => {
                if address == NEWJOB {
                    self.watch.night_watchman.set(false);
                }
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
        // The scaler counts 1/3200 s: LOSCALAR is its low 14 bits, HISCALAR the next 14.
        let scaler = self.scaler;
        match channel {
            1 => extend(self.l),
            2 => self.q,
            3 => ((scaler >> 14) & 0o37777) as u16,
            4 => (scaler & 0o37777) as u16,
            _ => extend(self.channels[usize::from(channel)]),
        }
    }

    fn write_channel(&mut self, channel: u16, value: u16) {
        match channel {
            1 => self.l = correct(value),
            2 => self.q = value,
            // Only the superbank bits of channel 7 exist.
            7 => self.channels[7] = correct(value) & 0o160,
            // The restart monitor's latches reset when it is written to.
            0o77 => self.channels[0o77] = 0,
            // Each word for the DSKY's relays is kept until the display takes it.
            0o10 => {
                let word = correct(value);
                if self.relay_words.len() == RELAY_WORDS {
                    self.relay_words.pop_front();
                }
                self.relay_words.push_back(word);
                self.channels[0o10] = word;
            }
            // Writing channel 33 only resets its latched bits 11–15 (inverted: to 1).
            0o33 => self.channels[0o33] |= 0o76000,
            // The trap enables (bits 12–14) are write-only.
            0o13 => self.channels[0o13] = correct(value) & 0o43777,
            _ => {
                // Channel 11 bit 10 puts the DSKY's RESTART light out.
                if channel == 0o11 && value & 0o1000 != 0 {
                    self.restart_light = false;
                }
                self.channels[usize::from(channel)] = correct(value);
            }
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
    fn basic(&mut self, word: u16) -> u32 {
        let k12 = word & 0o7777;
        let k10 = word & 0o1777;
        let quarter = (word >> 10) & 3;
        match word >> 12 {
            0 => match k12 {
                3 => {
                    // RELINT
                    self.inhibit = false;
                    self.fetch();
                    1
                }
                4 => {
                    // INHINT
                    self.inhibit = true;
                    self.fetch();
                    1
                }
                6 => {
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
                0 if k10 == reg::BRUPT => {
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
                    // TS Z (TCAA) jumps instead of skipping.
                    if carry != 0 && k10 != reg::Z {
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
                let operand = self.read(k12);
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
                    // ±0 is left alone, not even written back.
                    if value != 0 && value != MINUS_ZERO16 {
                        let step = if negative(value) { 1 } else { MINUS_ONE16 };
                        self.write(k10, add(value, step));
                    }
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
            self.watch.branched = true;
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
            // L is cleared first, so that DAS Q (the pair L,Q) keeps its high sum in L.
            self.l = 0;
            self.write(address, extend(correct(low_sum)));
            self.write(high, high_sum);
            self.a = unit(overflow(high_sum));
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
        let operand = extend(correct(self.read(address)));
        let next = self.read(self.z);
        self.b = add(next, operand);
        self.skip(1);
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
                // EDRUPT: an interrupt taken now, to the interrupt requested if any, else to
                // address 0 (as in Virtual AGC). BRUPT keeps the EDRUPT word itself: resumed
                // without its EXTEND, it is a TC to its own address, where Luminary puts the
                // EXTEND (MAKERUPT), so the EDRUPT runs again after the interrupt it was taken
                // for.
                let vector = Interrupt::ALL
                    .into_iter()
                    .find(|interrupt| self.pending & interrupt.bit() != 0)
                    .map_or(0, |interrupt| {
                        self.pending &= !interrupt.bit();
                        interrupt.vector()
                    });
                self.in_rupt = true;
                self.erasable[0][usize::from(reg::ZRUPT)] = self.z;
                self.erasable[0][usize::from(reg::BRUPT)] = 0o7000 | channel;
                self.z = vector;
                self.fetch();
                return 3;
            }
        }
        self.fetch();
        2
    }

    /// DV: A,L divided by K; quotient in A, remainder in L.
    fn dv(&mut self, address: u16) -> u32 {
        let divisor = correct(self.read(address));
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
            // A zero quotient is +0 whatever the signs (as in Virtual AGC).
            self.a = extend(signed(quotient as u32, quotient_negative && quotient != 0));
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
        let operand = correct(self.read(address));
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

/// Whether an instruction is a TC or TCF (but not INHINT, RELINT or EXTEND), for the TC trap.
fn is_transfer(word: u16) -> bool {
    match word >> 12 {
        0 => !matches!(word & 0o7777, 3 | 4 | 6),
        1 => (word >> 10) & 3 != 0,
        _ => false,
    }
}

/// Whether an instruction disturbs the TC line as a transfer does (CS, DXCH, TS, XCH), which
/// the TC trap takes for one.
fn is_transient(word: u16) -> bool {
    word >> 12 == 4 || (word >> 12 == 5 && (word >> 10) & 3 != 0)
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
