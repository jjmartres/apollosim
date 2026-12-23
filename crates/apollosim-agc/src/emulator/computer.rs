//! The emulated computer behind the [`Agc`] interface: the CPU running a rope, wired to the DSKY.
//!
//! - **Display**: the words the program writes to channel 10 drive the DSKY's relays, one row
//!   of two digits (with a sign bit) each; row 12 holds the warning lights. Channel 11 drives
//!   COMP ACTY, UPLINK ACTY, TEMP, KEY REL, the VERB/NOUN flash and OPR ERR; channel 13 bit 10
//!   tests the lights; an alarm's GOJAM lights RESTART, which RSET puts out.
//! - **Spacecraft**: sensors in and commands out through the counters and channels, as
//!   [`super::spacecraft`] describes (APS-86).
//! - **Keys**: a keycode goes to channel 15 with KEYRUPT1; PRO holds channel 32 bit 14 low
//!   (pressed) for a quarter of a second. Keys pressed together wait their turn, 0.15 s apart,
//!   a brisk typist's pace: the program reads one keycode at a time (APS-87).
//!
//! - **Debugging** (APS-88): breakpoints on fixed-memory words, halting, single steps; a
//!   halted computer runs nothing until resumed, its mission time waiting.
//!
//! Sources: [SRC-04 "Developer details", DSKY relay words]; the light wiring as in the Virtual
//! AGC DSKY (yaDSKY2) and engine [SRC-31].

use std::collections::{BTreeSet, VecDeque};
use std::time::Duration;

use super::cpu::{Cpu, Fixed, Interrupt};
use super::debug::Location;
use super::spacecraft::Spacecraft;
use crate::Agc;
use crate::dsky::{Digit, Display, Input, Light, Pair, Sign};
use crate::io::{Commands, Sensors};

/// Channel 15, the DSKY keycode.
const KEYCODE: u16 = 0o15;
/// Channel 32 bit 14: PRO, 0 while pressed.
const PRO: u16 = 0o20000;
/// How long a PRO press holds the discrete, in memory cycles (0.25 s).
const PRO_CYCLES: u64 = 21_333;
/// The least time between two keys, 0.15 s, in memory cycles.
const KEY_CYCLES: u64 = 12_800;
/// The RSET keycode.
const RSET: u8 = 0o22;

/// The AGC emulator running a rope, as a computer for the simulator.
#[derive(Debug, Clone)]
pub struct Computer {
    pub(super) cpu: Cpu,
    display: Display,
    /// The last word of each relay row (1–12), for the signs that two rows share.
    rows: [u16; 16],
    /// Mission time run, in nanoseconds.
    elapsed: u128,
    /// When the PRO press ends, in memory cycles.
    pro_until: Option<u64>,
    /// Keys waiting their turn.
    keys: VecDeque<Input>,
    /// When the next key may go, in memory cycles.
    next_key: u64,
    /// The LM's side of the wiring.
    pub(super) spacecraft: Spacecraft,
    /// Where the computer halts before running the instruction.
    breakpoints: BTreeSet<Location>,
    /// Whether the computer is halted.
    halted: bool,
    /// Where it was let go from, and after how many instructions: that breakpoint is passed.
    passing: Option<(u64, Location)>,
}

impl Computer {
    /// A computer running `fixed`, started as after a GOJAM.
    #[must_use]
    pub fn new(fixed: Box<Fixed>) -> Self {
        Self {
            cpu: Cpu::new(fixed),
            display: Display::default(),
            rows: [0; 16],
            elapsed: 0,
            pro_until: None,
            keys: VecDeque::new(),
            next_key: 0,
            spacecraft: Spacecraft::default(),
            breakpoints: BTreeSet::new(),
            halted: false,
            passing: None,
        }
    }

    /// The processor, to inspect it.
    #[must_use]
    pub fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    /// The processor, to drive it directly.
    pub fn cpu_mut(&mut self) -> &mut Cpu {
        &mut self.cpu
    }

    /// Wires the computer to the command and service modules instead of the LM (APS-104).
    pub fn wire_csm(&mut self) {
        self.spacecraft.csm();
    }

    /// Sets the IMU CDU counters to `cdu` at once: the spacecraft was turned outside the
    /// simulation (APS-112, see [`Spacecraft::set_imu_cdus`]).
    pub fn set_imu_cdus(&mut self, cdu: crate::io::Cdu) {
        self.spacecraft.set_imu_cdus(&mut self.cpu, cdu);
    }

    /// The IMU CDU counters' angles, rad (APS-121: after the computer's coarse alignment).
    #[must_use]
    pub fn imu_cdus(&self) -> crate::io::Cdu {
        self.spacecraft.imu_cdus()
    }

    /// Makes the rendezvous radar CDUs steal memory cycles, as they did on Apollo 11, or stops
    /// them (see [`Spacecraft::jitter`]).
    pub fn set_radar_cdu_jitter(&mut self, on: bool) {
        self.spacecraft.jitter(on, &self.cpu);
    }

    /// Whether the rendezvous radar CDUs steal memory cycles.
    #[must_use]
    pub fn radar_cdu_jitter(&self) -> bool {
        self.spacecraft.jittering()
    }

    /// Where the instruction about to run was fetched from, if in fixed memory.
    #[must_use]
    pub fn location(&self) -> Option<Location> {
        Location::of(&self.cpu)
    }

    /// The breakpoints, in address order.
    #[must_use]
    pub fn breakpoints(&self) -> &BTreeSet<Location> {
        &self.breakpoints
    }

    /// Sets a breakpoint at `at`, or removes it if set; returns whether it is now set.
    pub fn toggle_breakpoint(&mut self, at: Location) -> bool {
        if self.breakpoints.remove(&at) {
            false
        } else {
            self.breakpoints.insert(at)
        }
    }

    /// Removes every breakpoint.
    pub fn clear_breakpoints(&mut self) {
        self.breakpoints.clear();
    }

    /// Whether the computer is halted, by [`Self::halt`] or at a breakpoint.
    #[must_use]
    pub fn halted(&self) -> bool {
        self.halted
    }

    /// Halts the computer before its next instruction.
    pub fn halt(&mut self) {
        self.halted = true;
    }

    /// Lets the computer run again, past the breakpoint it is halted at.
    pub fn resume(&mut self) {
        self.halted = false;
        self.pass();
    }

    /// Runs one instruction, with the counter cycles and interrupt entry that come before it, and
    /// halts again; a halted computer's mission time is not advanced, so the steps run ahead of
    /// it.
    pub fn single_step(&mut self) {
        self.halted = true;
        let done = self.cpu.instructions();
        while self.cpu.instructions() == done {
            self.cycle();
        }
        self.pass();
        self.refresh();
    }

    /// Marks the breakpoint at the current instruction, if any, as passed.
    fn pass(&mut self) {
        self.passing = self.location().map(|at| (self.cpu.instructions(), at));
    }

    /// Whether a breakpoint stops the computer before the next instruction.
    fn at_breakpoint(&self) -> bool {
        if self.breakpoints.is_empty() {
            return false;
        }
        self.location().is_some_and(|at| {
            self.breakpoints.contains(&at) && self.passing != Some((self.cpu.instructions(), at))
        })
    }

    /// Runs the processor until `elapsed` of mission time has passed since it started, or until
    /// it halts.
    fn run_to(&mut self, elapsed: u128) {
        // 1 MCT = 12 pulses of 1.024 MHz = 11718.75 ns.
        let due = u64::try_from(elapsed * 128 / 1_500_000).unwrap_or(u64::MAX);
        while self.cpu.cycles() < due && !self.halted {
            if self.at_breakpoint() {
                self.halted = true;
                break;
            }
            self.cycle();
        }
        self.refresh();
    }

    /// One step of the processor and of the wiring: an instruction, interrupt entry or counter
    /// cycle; the spacecraft's counters; the PRO release and the next key.
    fn cycle(&mut self) {
        self.cpu.step();
        self.spacecraft.tick(&mut self.cpu);
        if self
            .pro_until
            .is_some_and(|until| self.cpu.cycles() >= until)
        {
            self.pro_until = None;
            let channel = self.cpu.channel(0o32);
            self.cpu.set_channel(0o32, channel | PRO);
        }
        if !self.keys.is_empty() {
            self.press();
        }
    }

    /// Presses the next waiting key, if its turn has come.
    fn press(&mut self) {
        if self.cpu.cycles() < self.next_key {
            return;
        }
        let Some(input) = self.keys.pop_front() else {
            return;
        };
        self.next_key = self.cpu.cycles() + KEY_CYCLES;
        match input {
            Input::Keycode(code) => {
                if code == RSET {
                    self.cpu.put_out_restart_light();
                }
                self.cpu.set_channel(KEYCODE, u16::from(code & 0o37));
                self.cpu.request(Interrupt::Key1);
            }
            Input::Pro => {
                let channel = self.cpu.channel(0o32);
                self.cpu.set_channel(0o32, channel & !PRO);
                self.pro_until = Some(self.cpu.cycles() + PRO_CYCLES);
            }
        }
    }

    /// Updates the display from the relay words and the light channels.
    fn refresh(&mut self) {
        for word in self.cpu.take_relay_words() {
            self.relay(word);
        }
        let ch11 = self.cpu.channel(0o11);
        let test = self.cpu.channel(0o13) & 0o1000 != 0;
        let display = &mut self.display;
        display.comp_acty = ch11 & 0o2 != 0;
        display.flashing = ch11 & 0o40 != 0;
        display.set_light(Light::UplinkActy, ch11 & 0o4 != 0);
        let hot = self.cpu.channel(0o30) & 0o40000 != 0;
        display.set_light(Light::Temp, ch11 & 0o10 != 0 || hot);
        display.set_light(Light::KeyRel, ch11 & 0o20 != 0);
        display.set_light(Light::OprErr, ch11 & 0o100 != 0);
        display.set_light(Light::Restart, self.cpu.restart_light() || test);
        display.set_light(Light::Stby, test);
    }

    /// One relay word: bits 15–12 the row, bit 11 a sign or flag, bits 10–6 and 5–1 two
    /// digits.
    fn relay(&mut self, word: u16) {
        let row = usize::from(word >> 11) & 0o17;
        self.rows[row] = word;
        let (left, right) = (digit(word >> 5), digit(word));
        let display = &mut self.display;
        match row {
            12 => {
                for (bit, light) in [
                    (0o1, Light::Spare1),
                    (0o2, Light::Spare2),
                    (0o4, Light::Vel),
                    (0o10, Light::NoAtt),
                    (0o20, Light::Alt),
                    (0o40, Light::GimbalLock),
                    (0o200, Light::Tracker),
                    (0o400, Light::Prog),
                ] {
                    display.set_light(light, word & bit != 0);
                }
            }
            11 => display.prog = Pair([left, right]),
            10 => display.verb = Pair([left, right]),
            9 => display.noun = Pair([left, right]),
            8 => display.r[0].digits[0] = right,
            7 => [display.r[0].digits[1], display.r[0].digits[2]] = [left, right],
            6 => [display.r[0].digits[3], display.r[0].digits[4]] = [left, right],
            5 => [display.r[1].digits[0], display.r[1].digits[1]] = [left, right],
            4 => [display.r[1].digits[2], display.r[1].digits[3]] = [left, right],
            3 => [display.r[1].digits[4], display.r[2].digits[0]] = [left, right],
            2 => [display.r[2].digits[1], display.r[2].digits[2]] = [left, right],
            1 => [display.r[2].digits[3], display.r[2].digits[4]] = [left, right],
            _ => {}
        }
        // Each register's sign: the + bit of one row, the − bit of the next; + wins.
        for (register, (plus, minus)) in [(7, 6), (5, 4), (2, 1)].into_iter().enumerate() {
            let sign = |row: usize| self.rows[row] & 0o2000 != 0;
            self.display.r[register].sign = if sign(plus) {
                Sign::Plus
            } else if sign(minus) {
                Sign::Minus
            } else {
                Sign::Blank
            };
        }
    }
}

/// A relay digit code (bits 5–1 of `bits`): 21 is 0, 3 is 1, 25 is 2… (decimal); 0 or any other
/// code is blank.
fn digit(bits: u16) -> Digit {
    const CODES: [u16; 10] = [21, 3, 25, 27, 15, 30, 28, 19, 29, 31];
    CODES
        .iter()
        .position(|&code| code == bits & 0o37)
        .and_then(|n| Digit::new(n as u8))
        .unwrap_or(Digit::BLANK)
}

impl Agc for Computer {
    fn key(&mut self, input: Input) {
        self.keys.push_back(input);
        self.press();
    }

    fn display(&self) -> &Display {
        &self.display
    }

    fn step(&mut self, dt: Duration, sensors: &Sensors) -> Commands {
        self.spacecraft.sense(&mut self.cpu, sensors);
        if !self.halted {
            self.elapsed += dt.as_nanos();
        }
        self.run_to(self.elapsed);
        self.spacecraft.command(&mut self.cpu)
    }
}

#[cfg(test)]
#[path = "computer_tests.rs"]
mod tests;
