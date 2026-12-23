//! The verb/noun processor: a subset of PINBALL (Luminary099
//! `PINBALL_GAME_BUTTONS_AND_LIGHTS.agc`).
//!
//! Verbs: display V01–V06, monitor V11–V16, load V21–V25, and V32 to V37 and V57. Nouns: see
//! [`super::nouns`]. Any other verb or noun lights OPR ERR: a deliberate subset of the flight
//! software, which had many more.

use std::time::Duration;

use super::Lgc;
use super::nouns;
use crate::dsky::{Digit, Input, Key, Light, Pair, Register, Sign};
use crate::reference::{Base, Program, Verb};

/// Monitor verbs refresh once a second (MONDEL, "1 SEC MONITOR INTERVALS").
const MONITOR_INTERVAL: Duration = Duration::from_secs(1);

/// The light test lasts 5 seconds (SHOLTS, "5 SEC").
const LIGHT_TEST: Duration = Duration::from_secs(5);

/// The verbs of the subset, named as in VERBTAB (and LRON for V57); any other lights OPR ERR.
pub(crate) const VERBS: &[Verb] = &[
    v(1, "DISPLAY OCT COMP 1 (R1)"),
    v(2, "DISPLAY OCT COMP 2 (R1)"),
    v(3, "DISPLAY OCT COMP 3 (R1)"),
    v(4, "DISPLAY OCT COMP 1,2 (R1,R2)"),
    v(5, "DISPLAY OCT COMP 1,2,3 (R1,R2,R3)"),
    v(6, "DECIMAL DISPLAY"),
    v(11, "MONITOR OCT COMP 1 (R1)"),
    v(12, "MONITOR OCT COMP 2 (R1)"),
    v(13, "MONITOR OCT COMP 3 (R1)"),
    v(14, "MONITOR OCT COMP 1,2 (R1,R2)"),
    v(15, "MONITOR OCT COMP 1,2,3 (R1,R2,R3)"),
    v(16, "MONITOR DECIMAL"),
    v(21, "LOAD COMP 1 (R1)"),
    v(22, "LOAD COMP 2 (R2)"),
    v(23, "LOAD COMP 3 (R3)"),
    v(24, "LOAD COMP 1,2 (R1,R2)"),
    v(25, "LOAD COMP 1,2,3 (R1,R2,R3)"),
    v(32, "RESEQUENCE"),
    v(33, "PROCEED WITHOUT DATA"),
    v(34, "TERMINATE CURRENT TEST OR LOAD REQ"),
    v(35, "TEST LIGHTS"),
    v(36, "FRESH START"),
    v(37, "CHANGE MAJOR MODE"),
    v(57, "PERMIT LANDING RADAR UPDATES"),
];

/// The programs the simplified computer has; V37 refuses any other.
pub(crate) const PROGRAMS: &[Program] = &[
    Program {
        number: 0,
        name: "LGC IDLING",
    },
    Program {
        number: 12,
        name: "POWERED ASCENT GUIDANCE",
    },
    Program {
        number: 20,
        name: "RENDEZVOUS NAVIGATION",
    },
    Program {
        number: 30,
        name: "EXTERNAL DELTA V",
    },
    Program {
        number: 32,
        name: "COELLIPTIC SEQUENCE INITIATION (CSI)",
    },
    Program {
        number: 33,
        name: "CONSTANT DELTA ALTITUDE (CDH)",
    },
    Program {
        number: 34,
        name: "TRANSFER PHASE INITIATION (TPI)",
    },
    Program {
        number: 35,
        name: "TRANSFER PHASE MIDCOURSE (TPM)",
    },
    Program {
        number: 40,
        name: "DPS THRUSTING",
    },
    Program {
        number: 41,
        name: "RCS THRUSTING",
    },
    Program {
        number: 57,
        name: "LUNAR SURFACE ALIGNMENT",
    },
    Program {
        number: 63,
        name: "BRAKING PHASE",
    },
    Program {
        number: 64,
        name: "APPROACH PHASE",
    },
    Program {
        number: 65,
        name: "VELOCITY NULLING",
    },
    Program {
        number: 66,
        name: "RATE OF DESCENT",
    },
    Program {
        number: 68,
        name: "LANDING CONFIRMATION",
    },
];

/// A verb numbered `number`, named `name`.
const fn v(number: u8, name: &'static str) -> Verb {
    Verb { number, name }
}

/// What the keys are filling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Entry {
    #[default]
    None,
    Verb,
    Noun,
    /// A data register, by component (0 to 2).
    Data(usize),
    /// The program number of V37, in the noun display (MMCHANG).
    Program,
}

/// A pending load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Load {
    verb: u8,
    noun: u8,
    /// Index into the verb's components of the one being loaded.
    at: usize,
    /// A machine-address noun's address is asked first, in R3.
    addressing: bool,
    values: [Option<i64>; 3],
}

/// A running monitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Monitor {
    /// The display verb it repeats (V11 repeats V01).
    verb: u8,
    noun: u8,
    next: Duration,
}

/// The PINBALL state.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pinball {
    /// VERBREG and NOUNREG: the pair ENTR executes, `None` while incomplete.
    verb: Option<u8>,
    noun: Option<u8>,
    entry: Entry,
    /// The characters typed into the current field.
    typed: Vec<char>,
    load: Option<Load>,
    monitor: Option<Monitor>,
    /// When the running light test ends.
    test: Option<Duration>,
    /// Whether the crew holds the DSKY (DSPLOCK).
    crew: bool,
    /// A program display request held behind the crew.
    waiting: Option<(u8, u8)>,
    /// The machine address last specified for noun 01 (MPAC+2).
    address: Option<u16>,
}

/// The components a load verb loads, which are also the registers it uses.
fn load_components(verb: u8) -> &'static [usize] {
    match verb {
        21 => &[0],
        22 => &[1],
        23 => &[2],
        24 => &[0, 1],
        _ => &[0, 1, 2],
    }
}

/// The two typed digits as a pair, blank where not typed.
fn pair_of(typed: &[char]) -> Pair {
    let d = |i: usize| {
        typed
            .get(i)
            .and_then(|c| c.to_digit(10))
            .and_then(|n| Digit::new(u8::try_from(n).ok()?))
            .unwrap_or(Digit::BLANK)
    };
    Pair([d(0), d(1)])
}

/// The two typed digits as a number, if both are there.
fn number_of(typed: &[char]) -> Option<u8> {
    match typed {
        [a, b] => u8::try_from(a.to_digit(10)? * 10 + b.to_digit(10)?).ok(),
        _ => None,
    }
}

impl Lgc {
    /// The machine address last specified for noun 01, if any.
    pub(crate) fn machine_address(&self) -> Option<u16> {
        self.pinball.address
    }

    /// Handles a key press (KEYRUPT1, or PRO on channel 32).
    pub(crate) fn press(&mut self, input: Input) {
        let key = match input {
            Input::Pro => Key::Pro,
            Input::Keycode(_) => match Key::ALL.into_iter().find(|k| k.input() == input) {
                Some(key) => key,
                None => return,
            },
        };
        if matches!(
            key,
            Key::Verb | Key::Noun | Key::Digit(_) | Key::Plus | Key::Minus | Key::Entr | Key::Clr
        ) {
            self.pinball.crew = true;
        }
        match key {
            Key::Verb => {
                self.pinball.monitor = None;
                self.pinball.verb = None;
                self.pinball.entry = Entry::Verb;
                self.pinball.typed.clear();
                self.display.verb = Pair::BLANK;
            }
            Key::Noun => {
                self.pinball.monitor = None;
                self.pinball.noun = None;
                self.pinball.entry = Entry::Noun;
                self.pinball.typed.clear();
                self.display.noun = Pair::BLANK;
            }
            Key::Digit(n) => self.digit(n),
            Key::Plus | Key::Minus => self.sign(key == Key::Plus),
            Key::Entr => self.enter(),
            Key::Clr => {
                if let Entry::Data(k) = self.pinball.entry {
                    self.pinball.typed.clear();
                    self.display.r[k] = Register::BLANK;
                }
            }
            // ERROR RESET: the caution lamps the operator acknowledges, and the alarm codes
            // (the ERROR routine zeroes FAILREG).
            Key::Rset => {
                for light in [Light::OprErr, Light::Prog, Light::Restart] {
                    self.display.set_light(light, false);
                }
                self.alarms = [0; 3];
            }
            Key::KeyRel => self.key_release(),
            // PRO during a load proceeds without data (as V33); otherwise nothing here.
            // PRO at V99 is the go-ahead for ignition.
            Key::Pro => {
                if !self.burn_proceed()
                    && !self.p68_proceed()
                    && !self.p12_proceed()
                    && !self.rendezvous_proceed()
                    && !self.external_proceed()
                    && !self.p57_proceed()
                {
                    self.end_load();
                }
            }
        }
    }

    /// Advances the timed parts of PINBALL to the current clock.
    pub(crate) fn tick(&mut self) {
        if self.pinball.test.is_some_and(|end| self.clock >= end) {
            self.pinball.test = None;
            // TSTLTS3: everything off but KEY REL; the 8s and the flashing stay.
            for light in Light::ALL {
                if light != Light::KeyRel {
                    self.display.set_light(light, false);
                }
            }
        }
        while let Some(m) = self.pinball.monitor {
            if self.clock < m.next {
                break;
            }
            self.show(m.verb, m.noun);
            self.pinball.monitor = Some(Monitor {
                next: m.next + MONITOR_INTERVAL,
                ..m
            });
            // Each refresh is a job; an overflow restarts the computer, which stops the monitor.
            self.schedule(super::executive::MONITOR);
        }
    }

    /// Stops the running monitor verb (a software restart does not restore it).
    pub(crate) fn stop_monitor(&mut self) {
        self.pinball.monitor = None;
    }

    /// Whether the light test (V35) is running.
    pub(crate) fn light_test_running(&self) -> bool {
        self.pinball.test.is_some()
    }

    /// A program asks for a verb/noun display. While the crew holds the DSKY it waits, with KEY
    /// REL lit, until the crew presses KEY REL.
    pub fn request_display(&mut self, verb: u8, noun: u8) {
        if self.pinball.crew {
            self.pinball.waiting = Some((verb, noun));
            self.display.set_light(Light::KeyRel, true);
        } else {
            self.pinball.verb = Some(verb);
            self.pinball.noun = Some(noun);
            self.display.verb = Pair::number(verb).unwrap_or(Pair::BLANK);
            self.display.noun = Pair::number(noun).unwrap_or(Pair::BLANK);
            self.execute(verb);
        }
    }

    fn operator_error(&mut self) {
        self.display.set_light(Light::OprErr, true);
    }

    fn digit(&mut self, n: u8) {
        let typed = &mut self.pinball.typed;
        match self.pinball.entry {
            Entry::None => self.operator_error(),
            Entry::Verb | Entry::Noun | Entry::Program => {
                // Characters past the last position are ignored.
                if typed.len() < 2 {
                    typed.push(char::from(b'0' + n));
                }
                let pair = pair_of(typed);
                let number = number_of(typed);
                match self.pinball.entry {
                    Entry::Verb => {
                        self.display.verb = pair;
                        self.pinball.verb = number;
                    }
                    Entry::Noun => {
                        self.display.noun = pair;
                        self.pinball.noun = number;
                    }
                    _ => self.display.noun = pair,
                }
            }
            Entry::Data(k) => {
                let decimal = matches!(typed.first(), Some('+' | '-'));
                let digits = typed.len() - usize::from(decimal);
                if digits >= 5 {
                    return;
                }
                if !decimal && n > 7 {
                    self.operator_error();
                    return;
                }
                typed.push(char::from(b'0' + n));
                self.show_typed(k);
            }
        }
    }

    fn sign(&mut self, plus: bool) {
        match self.pinball.entry {
            Entry::Data(k) if self.pinball.typed.is_empty() => {
                self.pinball.typed.push(if plus { '+' } else { '-' });
                self.show_typed(k);
            }
            _ => self.operator_error(),
        }
    }

    /// Shows the value being typed into register `k`.
    fn show_typed(&mut self, k: usize) {
        let typed = &self.pinball.typed;
        let (sign, digits) = match typed.first() {
            Some('+') => (Sign::Plus, &typed[1..]),
            Some('-') => (Sign::Minus, &typed[1..]),
            _ => (Sign::Blank, &typed[..]),
        };
        let mut register = Register {
            sign,
            ..Register::BLANK
        };
        for (slot, c) in register.digits.iter_mut().zip(digits) {
            *slot = c
                .to_digit(10)
                .and_then(|n| Digit::new(u8::try_from(n).ok()?))
                .unwrap_or(Digit::BLANK);
        }
        self.display.r[k] = register;
    }

    fn enter(&mut self) {
        match self.pinball.entry {
            Entry::Data(k) => self.enter_data(k),
            Entry::Program => self.enter_program(),
            Entry::None | Entry::Verb | Entry::Noun => {
                if self.pinball.entry == Entry::None
                    && (self.rendezvous_enter() || self.external_enter() || self.p57_enter())
                {
                    return;
                }
                self.pinball.entry = Entry::None;
                self.pinball.typed.clear();
                match self.pinball.verb {
                    Some(verb) => self.execute(verb),
                    None => self.operator_error(),
                }
            }
        }
    }

    /// Executes `verb` on the current noun.
    fn execute(&mut self, verb: u8) {
        // The table decides what is a verb; the match below only says what each one does.
        if !VERBS.iter().any(|v| v.number == verb) {
            return self.operator_error();
        }
        match verb {
            1..=6 | 11..=16 | 21..=25 => {
                let Some(noun_number) = self.pinball.noun else {
                    return self.operator_error();
                };
                let Some(noun) = nouns::noun(noun_number) else {
                    return self.operator_error();
                };
                let octal = !matches!(verb, 6 | 16 | 21..=25);
                if (21..=25).contains(&verb) {
                    // "ALL 3 WORDS MUST BE LOADED" for an hours, minutes, seconds noun.
                    if !noun.loadable
                        || (matches!(noun_number, 11 | 13 | 34 | 36 | 37) && verb != 25)
                    {
                        return self.operator_error();
                    }
                    self.start_load(verb, noun_number);
                } else {
                    // An octal verb on a decimal-only noun, or a decimal verb on an octal-only one.
                    if octal != (noun.base == Base::Octal) {
                        return self.operator_error();
                    }
                    self.pinball.load = None;
                    self.pinball.test = None;
                    self.display.flashing = false;
                    let display_verb = if verb > 10 { verb - 10 } else { verb };
                    self.show(display_verb, noun_number);
                    self.pinball.monitor = (verb > 10).then_some(Monitor {
                        verb: display_verb,
                        noun: noun_number,
                        next: self.clock + MONITOR_INTERVAL,
                    });
                }
            }
            // VBRESEQ: recycle the pending load.
            32 if self.p57_recycle() => {}
            32 => match self.pinball.load {
                Some(load) => {
                    self.display.verb = Pair::number(load.verb).unwrap_or(Pair::BLANK);
                    self.pinball.verb = Some(load.verb);
                    self.start_load(load.verb, load.noun);
                }
                None => self.operator_error(),
            },
            // VBPROC and VBTERM: proceed without data, or terminate the load or monitor.
            33 | 34 => {
                // V34 at V99 calls the burn off (GOTOPOOH).
                if verb == 34
                    && (self.burn_terminate()
                        || self.p68_terminate()
                        || self.external_terminate()
                        || self.p57_terminate())
                {
                    return;
                }
                self.end_load();
                self.pinball.monitor = None;
            }
            35 => self.light_test(),
            36 => self.fresh_start(),
            37 => {
                self.pinball.monitor = None;
                self.pinball.entry = Entry::Program;
                self.pinball.typed.clear();
                self.display.noun = Pair::BLANK;
                self.display.flashing = true;
            }
            // LRON: PERMIT LANDING RADAR UPDATES (extended verb).
            57 => self.lr_updates = true,
            _ => self.operator_error(),
        }
    }

    /// Shows noun `noun` as display verb `verb` (V01–V06) does; unused registers are blanked.
    pub(super) fn show(&mut self, verb: u8, noun: u8) {
        let Some(n) = nouns::noun(noun) else { return };
        let values = nouns::read(noun, self);
        let shown: &[usize] = match verb {
            1 => &[0],
            2 => &[1],
            3 => &[2],
            4 => &[0, 1],
            _ => &[0, 1, 2],
        };
        self.display.r = [Register::BLANK; 3];
        for (register, &k) in shown.iter().enumerate() {
            // V02 and V03 show components 2 and 3 in R1; V04–V06 show each in its register.
            let at = if verb <= 3 { 0 } else { register };
            self.display.r[at] = nouns::render(n.components[k].format, values[k]);
        }
    }

    fn start_load(&mut self, verb: u8, noun: u8) {
        let components = load_components(verb);
        self.pinball.monitor = None;
        // Noun 01 is a machine-address noun: the address first, in R3 (REQADD).
        let addressing = noun == 1;
        self.pinball.load = Some(Load {
            verb,
            noun,
            at: 0,
            addressing,
            values: [None; 3],
        });
        for &k in components {
            self.display.r[k] = Register::BLANK;
        }
        self.pinball.entry = if addressing {
            self.display.r[2] = Register::BLANK;
            Entry::Data(2)
        } else {
            Entry::Data(components[0])
        };
        self.pinball.typed.clear();
        self.display.flashing = true;
    }

    /// A program's end asking for the next one (APS-123): V37 flashing, waiting for the
    /// program number, as V37 keyed by the crew.
    pub(crate) fn flash_v37(&mut self) {
        self.take_dsky();
        self.pinball.load = None;
        self.pinball.verb = Some(37);
        self.pinball.entry = Entry::Program;
        self.pinball.typed.clear();
        self.display.verb = Pair::number(37).unwrap_or(Pair::BLANK);
        self.display.noun = Pair::BLANK;
        self.display.r = [Register::BLANK; 3];
        self.display.flashing = true;
    }

    /// The program takes the DSKY back: the crew's display and monitor end (as a program's
    /// display after KEY REL).
    pub(crate) fn take_dsky(&mut self) {
        self.pinball.crew = false;
        self.pinball.monitor = None;
        self.pinball.waiting = None;
        self.display.set_light(Light::KeyRel, false);
    }

    /// Whether the keyboard is idle: no verb, noun or data being keyed.
    pub(crate) fn keyboard_idle(&self) -> bool {
        self.pinball.entry == Entry::None && self.pinball.load.is_none()
    }

    /// Whether a monitor verb (V11–V16) is running.
    pub(crate) fn monitoring(&self) -> bool {
        self.pinball.monitor.is_some()
    }

    /// Whether the crew is loading data.
    pub(crate) fn loading(&self) -> bool {
        self.pinball.load.is_some()
    }

    fn end_load(&mut self) {
        if self.pinball.load.take().is_some() {
            self.display.flashing = false;
            if matches!(self.pinball.entry, Entry::Data(_)) {
                self.pinball.entry = Entry::None;
            }
        }
    }

    fn enter_data(&mut self, k: usize) {
        let Some(mut load) = self.pinball.load else {
            return;
        };
        let Some(noun) = nouns::noun(load.noun) else {
            return;
        };
        let typed = &self.pinball.typed;
        let decimal = matches!(typed.first(), Some('+' | '-'));
        let digits: String = typed.iter().filter(|c| c.is_ascii_digit()).collect();
        if load.addressing {
            // An erasable address: octal, unsigned, up to 3777 (E-memory).
            let address = u16::from_str_radix(&digits, 8)
                .ok()
                .filter(|&a| a <= 0o3777);
            let Some(address) = address.filter(|_| !decimal) else {
                return self.operator_error();
            };
            self.pinball.address = Some(address);
            load.addressing = false;
            self.pinball.typed.clear();
            self.pinball.load = Some(load);
            self.pinball.entry = Entry::Data(load_components(load.verb)[0]);
            return;
        }
        // A decimal value needs a sign and five digits; the load stays, flashing
        // ("ALARM IF L/ 5 CHAR IN FOR DATA, BUT LEAVE REQRET - AND FLASH ON").
        let wrong_base = decimal != (noun.base == Base::Decimal);
        if digits.is_empty() || (decimal && digits.len() < 5) || wrong_base {
            return self.operator_error();
        }
        let magnitude = i64::from_str_radix(&digits, if decimal { 10 } else { 8 }).unwrap_or(0);
        load.values[k] = Some(if typed.first() == Some(&'-') {
            -magnitude
        } else {
            magnitude
        });
        load.at += 1;
        self.pinball.typed.clear();
        let components = load_components(load.verb);
        if let Some(&next) = components.get(load.at) {
            self.pinball.load = Some(load);
            self.pinball.entry = Entry::Data(next);
        } else if nouns::store(load.noun, load.values, self).is_ok() {
            self.pinball.load = None;
            self.pinball.entry = Entry::None;
            self.display.flashing = false;
        } else {
            // Bad data: ALMCYCLE recycles the load.
            self.operator_error();
            self.start_load(load.verb, load.noun);
        }
    }

    fn enter_program(&mut self) {
        match number_of(&self.pinball.typed) {
            // P64 and P65 come only from the guidance; P63 needs a state vector and a mass.
            Some(program)
                if PROGRAMS.iter().any(|p| p.number == program)
                    && !matches!(program, 64..=66)
                    && (program != 63 || self.start_p63())
                    && (program != 12 || self.start_p12())
                    && (program != 68 || self.start_p68())
                    && (program != 30 || self.start_p30())
                    && (program != 40 || self.start_p40())
                    && (program != 57 || self.start_p57())
                    && (!matches!(program, 20 | 32..=35 | 41)
                        || self.start_rendezvous(program)) =>
            {
                self.program = program;
                self.display.prog = Pair::number(program).unwrap_or(Pair::BLANK);
                self.display.noun = self
                    .pinball
                    .noun
                    .and_then(Pair::number)
                    .unwrap_or(Pair::BLANK);
                self.display.flashing = false;
                self.pinball.entry = Entry::None;
                if program == 12 {
                    // GOFLASH V06N33: the time of ignition.
                    self.pinball.crew = false;
                    self.request_display(6, 33);
                    self.display.flashing = true;
                } else if program == 63 {
                    // The program takes the DSKY for its first display.
                    self.pinball.crew = false;
                    self.request_display(6, 61);
                } else if program == 57 {
                    // V04N06: the option.
                    self.p57_first_display();
                } else if matches!(program, 30 | 40) {
                    // P30's V06N33 or P40's V50N18.
                    self.external_first_display();
                } else if matches!(program, 20 | 41) {
                    // R61 or P41's V50N18, or P20's V16N54.
                    self.rendezvous_first_display();
                } else if program == 68 {
                    // GOFLASH: "ASTRONAUT: NOW LOOK WHERE YOU ENDED UP".
                    self.pinball.crew = false;
                    self.request_display(6, 43);
                    self.display.flashing = true;
                }
            }
            // Fewer than two digits, or no such program: alarm, and wait for another number.
            _ => {
                self.operator_error();
                self.display.noun = Pair::BLANK;
            }
        }
        self.pinball.typed.clear();
    }

    fn key_release(&mut self) {
        self.pinball.crew = false;
        self.pinball.monitor = None;
        self.display.set_light(Light::KeyRel, false);
        if let Some((verb, noun)) = self.pinball.waiting.take() {
            self.request_display(verb, noun);
        }
    }

    /// VBTSTLTS: every lamp, all 8s with + signs, and flashing, for 5 seconds.
    fn light_test(&mut self) {
        self.pinball.monitor = None;
        for light in Light::ALL {
            if !light.label().is_empty() {
                self.display.set_light(light, true);
            }
        }
        let eights = Pair::number(88).unwrap_or(Pair::BLANK);
        self.display.prog = eights;
        self.display.verb = eights;
        self.display.noun = eights;
        self.display.r = [Register::from_value(88_888).unwrap_or(Register::BLANK); 3];
        self.display.flashing = true;
        self.pinball.test = Some(self.clock + LIGHT_TEST);
    }

    /// V36 fresh start (SLAP1): P00, display and alarms cleared, radar updates inhibited, the
    /// executive idle. The clock (TIME2 is hardware), the guidance quantities and the stolen time
    /// (a property of the hardware around the computer) are kept.
    fn fresh_start(&mut self) {
        let steal = self.executive().cycle_steal();
        *self = Lgc {
            clock: self.clock,
            guidance: self.guidance,
            ..Lgc::new()
        };
        self.set_cycle_steal(steal);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::Agc;
    use crate::dsky::{Display, Key, Light, Pair};
    use crate::io::Sensors;
    use std::time::Duration;

    /// Keys a sequence: `V` VERB, `N` NOUN, `E` ENTR, `C` CLR, `R` RSET, `K` KEY REL, `P` PRO,
    /// `+`, `-` and digits; spaces are ignored.
    pub(crate) fn keys(lgc: &mut Lgc, sequence: &str) {
        for c in sequence.chars() {
            let key = match c {
                'V' => Key::Verb,
                'N' => Key::Noun,
                'E' => Key::Entr,
                'C' => Key::Clr,
                'R' => Key::Rset,
                'K' => Key::KeyRel,
                'P' => Key::Pro,
                '+' => Key::Plus,
                '-' => Key::Minus,
                ' ' => continue,
                d => Key::Digit(d.to_digit(10).unwrap() as u8),
            };
            lgc.key(key.input());
        }
    }

    /// Runs the computer for `seconds` of mission time, in 20 ms steps.
    fn run(lgc: &mut Lgc, seconds: f64) {
        for _ in 0..(seconds * 50.0).round() as u32 {
            lgc.step(Duration::from_millis(20), &Sensors::default());
        }
    }

    fn regs(d: &Display) -> [String; 3] {
        d.r.map(|r| r.text())
    }

    fn opr_err(lgc: &Lgc) -> bool {
        lgc.display().light(Light::OprErr)
    }

    fn at(h: u64, m: u64, cs: u64) -> Lgc {
        let mut lgc = Lgc::new();
        lgc.clock = Duration::from_millis(((h * 60 + m) * 6000 + cs) * 10);
        lgc
    }

    // User story 1: display and monitor.

    #[test]
    fn v06_n36_shows_the_clock() {
        let mut lgc = at(1, 2, 345);
        keys(&mut lgc, "V06N36E");
        let d = lgc.display();
        assert_eq!(regs(d), ["+00001", "+00002", "+00345"]);
        assert_eq!(d.verb, Pair::number(6).unwrap());
        assert_eq!(d.noun, Pair::number(36).unwrap());
        assert!(!d.flashing && !opr_err(&lgc));
    }

    #[test]
    fn noun_then_verb_works_too() {
        let mut lgc = at(1, 2, 345);
        keys(&mut lgc, "N36V06E");
        assert_eq!(regs(lgc.display())[0], "+00001");
    }

    #[test]
    fn octal_display_verbs_place_components() {
        let mut lgc = Lgc::new();
        lgc.alarms = [0o1202, 0o0, 0o1201];
        keys(&mut lgc, "V05N09E");
        assert_eq!(regs(lgc.display()), [" 01202", " 00000", " 01201"]);
        keys(&mut lgc, "V01N09E");
        assert_eq!(regs(lgc.display()), [" 01202", "      ", "      "]);
        keys(&mut lgc, "V02E");
        assert_eq!(regs(lgc.display()), [" 00000", "      ", "      "]);
        keys(&mut lgc, "V03E");
        assert_eq!(regs(lgc.display()), [" 01201", "      ", "      "]);
        keys(&mut lgc, "V04E");
        assert_eq!(regs(lgc.display()), [" 01202", " 00000", "      "]);
        assert!(!opr_err(&lgc));
    }

    #[test]
    fn v06_n63_shows_the_descent_quantities() {
        let mut lgc = Lgc::new();
        lgc.guidance.speed = 200.0;
        lgc.guidance.altitude_rate = -10.0;
        lgc.guidance.altitude = 1000.0;
        keys(&mut lgc, "V06N63E");
        assert_eq!(regs(lgc.display()), ["+06562", "-00328", "+03281"]);
    }

    #[test]
    fn v16_n36_refreshes_on_whole_seconds() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V16N36E");
        assert_eq!(regs(lgc.display())[2], "+00000");
        run(&mut lgc, 0.98);
        assert_eq!(regs(lgc.display())[2], "+00000");
        run(&mut lgc, 0.02);
        assert_eq!(regs(lgc.display())[2], "+00100");
        run(&mut lgc, 0.5);
        assert_eq!(regs(lgc.display())[2], "+00100");
        run(&mut lgc, 2.5);
        assert_eq!(regs(lgc.display())[2], "+00400");
        // Monitor verbs V11 to V15 are V01 to V05, refreshed.
        lgc.alarms[0] = 0o7;
        keys(&mut lgc, "V11N09E");
        assert_eq!(regs(lgc.display())[0], " 00007");
        lgc.alarms[0] = 0o10;
        run(&mut lgc, 1.0);
        assert_eq!(regs(lgc.display())[0], " 00010");
    }

    #[test]
    fn a_new_verb_ends_the_monitor() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V16N36E");
        run(&mut lgc, 1.0);
        keys(&mut lgc, "V");
        run(&mut lgc, 2.0);
        assert_eq!(regs(lgc.display())[2], "+00100");
        assert_eq!(lgc.display().verb, Pair::BLANK);
    }

    #[test]
    fn enter_alone_repeats_the_pair_and_extra_digits_are_ignored() {
        let mut lgc = at(0, 0, 0);
        keys(&mut lgc, "V066N363E");
        assert!(!opr_err(&lgc));
        assert_eq!(lgc.display().noun, Pair::number(36).unwrap());
        lgc.clock = Duration::from_secs(5);
        keys(&mut lgc, "E");
        assert_eq!(regs(lgc.display())[2], "+00500");
    }

    #[test]
    fn verb_and_noun_show_as_typed() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V1");
        assert_eq!(lgc.display().verb.text(), "1 ");
        keys(&mut lgc, "6N");
        assert_eq!(lgc.display().verb.text(), "16");
        assert_eq!(lgc.display().noun, Pair::BLANK);
    }

    // User story 2: loads.

    #[test]
    fn v21_n09_loads_an_octal_code() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V21N09E");
        assert!(lgc.display().flashing);
        assert_eq!(regs(lgc.display())[0], "      ");
        keys(&mut lgc, "1202");
        assert_eq!(regs(lgc.display())[0], " 1202 ");
        keys(&mut lgc, "E");
        assert_eq!(lgc.alarms[0], 0o1202);
        assert!(!lgc.display().flashing && !opr_err(&lgc));
        // V22 and V23 load components 2 and 3 into R2 and R3.
        keys(&mut lgc, "V22E 5E V23E 6E");
        assert_eq!(lgc.alarms, [0o1202, 0o5, 0o6]);
    }

    #[test]
    fn v25_n36_loads_the_clock() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V25N36E +00001E");
        assert!(lgc.display().flashing);
        assert_eq!(regs(lgc.display())[0], "+00001");
        assert_eq!(regs(lgc.display())[1], "      ");
        keys(&mut lgc, "+00002E +00300E");
        assert!(!lgc.display().flashing && !opr_err(&lgc));
        assert_eq!(lgc.clock, Duration::from_secs(3723));
        keys(&mut lgc, "V16N36E");
        run(&mut lgc, 1.0);
        assert_eq!(regs(lgc.display()), ["+00001", "+00002", "+00400"]);
    }

    #[test]
    fn v24_loads_two_components() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V24N09E 7E 10E");
        assert_eq!(lgc.alarms, [0o7, 0o10, 0]);
    }

    #[test]
    fn a_short_decimal_value_is_refused_and_the_load_waits() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V25N36E +0001E");
        assert!(opr_err(&lgc) && lgc.display().flashing);
        keys(&mut lgc, "R C +00001E +00002E +00300E");
        assert!(!opr_err(&lgc) && !lgc.display().flashing);
        assert_eq!(lgc.clock, Duration::from_secs(3723));
    }

    #[test]
    fn wrong_bases_and_digits_are_refused() {
        // Octal into a decimal-only noun.
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V25N36E 1E");
        assert!(opr_err(&lgc) && lgc.display().flashing);
        // Decimal into an octal-only noun.
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V21N09E +00001E");
        assert!(opr_err(&lgc));
        assert_eq!(lgc.alarms[0], 0);
        // 8 and 9 are not octal digits: refused, and not typed.
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V21N09E 18");
        assert!(opr_err(&lgc));
        assert_eq!(regs(lgc.display())[0], " 1    ");
        // A sign after digits.
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V21N09E 1+");
        assert!(opr_err(&lgc));
        // A sixth digit is ignored.
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V25N36E +000012");
        assert!(!opr_err(&lgc));
        assert_eq!(regs(lgc.display())[0], "+00001");
        // ENTR with nothing typed.
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V21N09E E");
        assert!(opr_err(&lgc));
    }

    #[test]
    fn out_of_range_values_recycle_the_load() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V25N36E +00001E +00060E +00000E");
        assert!(opr_err(&lgc) && lgc.display().flashing);
        assert_eq!(lgc.clock, Duration::ZERO);
        assert_eq!(regs(lgc.display()), ["      ", "      ", "      "]);
        keys(&mut lgc, "R +00001E +00002E +00300E");
        assert_eq!(lgc.clock, Duration::from_secs(3723));
    }

    #[test]
    fn loads_end_on_v34_verb_pro_and_v33() {
        // A new verb abandons the load once executed; keying VERB alone does not.
        for end in ["V34E", "V06N36E", "P", "V33E"] {
            let mut lgc = Lgc::new();
            keys(&mut lgc, "V21N09E 12");
            keys(&mut lgc, end);
            assert!(!lgc.display().flashing, "{end}");
            keys(&mut lgc, "E");
            assert_eq!(lgc.alarms[0], 0, "{end}");
        }
    }

    #[test]
    fn v32_recycles_the_load() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V25N36E +00001E +00002");
        keys(&mut lgc, "V32E");
        assert!(lgc.display().flashing);
        assert_eq!(regs(lgc.display()), ["      ", "      ", "      "]);
        assert_eq!(lgc.display().verb, Pair::number(25).unwrap());
        keys(&mut lgc, "+00001E +00002E +00300E");
        assert_eq!(lgc.clock, Duration::from_secs(3723));
        // Nothing to recycle.
        keys(&mut lgc, "V32E");
        assert!(opr_err(&lgc));
    }

    #[test]
    fn display_only_and_partial_hms_loads_are_refused() {
        for seq in ["V21N36E", "V24N36E", "V21N60E", "V25N68E"] {
            let mut lgc = Lgc::new();
            keys(&mut lgc, seq);
            assert!(opr_err(&lgc), "{seq}");
            assert!(!lgc.display().flashing, "{seq}");
        }
    }

    // User story 3: errors, RSET, KEY REL.

    #[test]
    fn invalid_sequences_light_opr_err_and_rset_clears_it() {
        for seq in [
            "V77E",
            "V06N69E",
            "V06N99E",
            "V1E",
            "V06N3E",
            "V01N36E",
            "V16N63 V11E",
            "V06N09E",
            "5",
            "+",
            "V06E",
            "VE",
        ] {
            let mut lgc = Lgc::new();
            keys(&mut lgc, seq);
            assert!(opr_err(&lgc), "{seq}");
            keys(&mut lgc, "R");
            assert!(!opr_err(&lgc), "{seq}");
        }
    }

    #[test]
    fn rset_also_clears_prog_restart_and_the_alarm_codes() {
        let mut lgc = Lgc::new();
        lgc.display.set_light(Light::Prog, true);
        lgc.display.set_light(Light::Restart, true);
        lgc.alarms = [0o1202, 0o1201, 0o41202];
        keys(&mut lgc, "R");
        assert!(lgc.display().lit().next().is_none());
        assert_eq!(lgc.alarms, [0; 3]);
    }

    #[test]
    fn program_displays_wait_behind_the_crew() {
        // Nobody keying: shown at once.
        let mut lgc = Lgc::new();
        lgc.guidance.altitude = 1000.0;
        lgc.request_display(6, 63);
        assert_eq!(lgc.display().verb, Pair::number(6).unwrap());
        assert_eq!(regs(lgc.display())[2], "+03281");
        assert!(!lgc.display().light(Light::KeyRel));
        // The crew holds the DSKY: the request waits, KEY REL lights.
        keys(&mut lgc, "V16N36E");
        lgc.request_display(6, 60);
        assert_eq!(lgc.display().verb, Pair::number(16).unwrap());
        assert!(lgc.display().light(Light::KeyRel));
        keys(&mut lgc, "K");
        assert_eq!(lgc.display().verb, Pair::number(6).unwrap());
        assert_eq!(lgc.display().noun, Pair::number(60).unwrap());
        assert!(!lgc.display().light(Light::KeyRel));
        // Released: the next request shows at once.
        lgc.request_display(16, 36);
        assert_eq!(lgc.display().verb, Pair::number(16).unwrap());
    }

    #[test]
    fn key_rel_ends_a_crew_monitor() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V16N36E K");
        run(&mut lgc, 2.0);
        assert_eq!(regs(lgc.display())[2], "+00000");
    }

    // User story 4: special verbs.

    #[test]
    fn v35_tests_the_lights() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V35E");
        run(&mut lgc, 1.0);
        let d = *lgc.display();
        let labelled: Vec<_> = Light::ALL
            .iter()
            .filter(|l| !l.label().is_empty())
            .collect();
        assert_eq!(labelled.len(), 12);
        assert!(labelled.iter().all(|&&l| d.light(l)));
        assert!(!d.light(Light::Spare1) && !d.light(Light::Spare2) && !d.comp_acty);
        assert_eq!(regs(&d), ["+88888", "+88888", "+88888"]);
        assert_eq!(
            [d.prog.text(), d.verb.text(), d.noun.text()],
            ["88", "88", "88"]
        );
        assert!(d.flashing);
        run(&mut lgc, 3.98);
        assert!(lgc.display().light(Light::Temp));
        run(&mut lgc, 0.02);
        let d = *lgc.display();
        assert_eq!(d.lit().collect::<Vec<_>>(), [Light::KeyRel]);
        assert_eq!(regs(&d)[0], "+88888");
        assert!(d.flashing);
        // The next display replaces it.
        keys(&mut lgc, "V06N36E");
        assert!(!lgc.display().flashing);
    }

    #[test]
    fn v36_fresh_start_keeps_the_clock() {
        let mut lgc = at(0, 1, 0);
        lgc.alarms = [1, 2, 3];
        lgc.lr_updates = true;
        keys(&mut lgc, "V06N36E 5 V36E");
        assert_eq!(*lgc.display(), *Lgc::new().display());
        assert_eq!(lgc.alarms, [0; 3]);
        assert!(!lgc.lr_updates);
        assert_eq!(lgc.clock, Duration::from_secs(60));
    }

    #[test]
    fn v37_changes_program() {
        let mut lgc = Lgc::new();
        lgc.program = 7;
        keys(&mut lgc, "V37E");
        assert!(lgc.display().flashing);
        assert_eq!(lgc.display().noun, Pair::BLANK);
        keys(&mut lgc, "00");
        assert_eq!(lgc.display().noun.text(), "00");
        keys(&mut lgc, "E");
        assert_eq!(lgc.program, 0);
        assert_eq!(lgc.display().prog, Pair::number(0).unwrap());
        assert!(!lgc.display().flashing && !opr_err(&lgc));
        // One digit: refused, still waiting for the program.
        keys(&mut lgc, "V37E 6E");
        assert!(opr_err(&lgc) && lgc.display().flashing);
        // No such program.
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V37E 99E");
        assert!(opr_err(&lgc));
        assert_eq!(lgc.program, 0);
    }

    #[test]
    fn v57_permits_landing_radar_updates() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V57E");
        assert!(lgc.lr_updates && !opr_err(&lgc));
    }

    #[test]
    fn clr_outside_a_load_and_pro_alone_do_nothing() {
        let mut lgc = Lgc::new();
        let before = *lgc.display();
        keys(&mut lgc, "C P K");
        assert_eq!(*lgc.display(), before);
    }

    /// Whether keying `sequence` on a new computer leaves OPR ERR off once any light test is over.
    fn accepted(sequence: &str) -> bool {
        let mut lgc = Lgc::new();
        keys(&mut lgc, sequence);
        run(&mut lgc, 6.0);
        !opr_err(&lgc)
    }

    #[test]
    fn a_verb_works_exactly_when_the_reference_lists_it() {
        let reference = Lgc::new().reference();
        let nouns: Vec<u8> = reference.nouns.iter().map(|n| n.number).collect();
        for verb in 0..100u8 {
            let listed = reference.verbs.iter().any(|v| v.number == verb);
            // Some verbs need a noun of the right base, or a pending load (V32).
            let works = ["", "V21N09E"].iter().any(|before| {
                nouns
                    .iter()
                    .any(|noun| accepted(&format!("{before}V{verb:02}N{noun:02}E")))
            });
            assert_eq!(works, listed, "V{verb:02}");
        }
    }

    #[test]
    fn a_noun_works_exactly_when_the_reference_lists_it() {
        let reference = Lgc::new().reference();
        for noun in 0..100u8 {
            let listed = reference.nouns.iter().any(|n| n.number == noun);
            let works = ["05", "06"]
                .iter()
                .any(|verb| accepted(&format!("V{verb}N{noun:02}E")));
            assert_eq!(works, listed, "N{noun:02}");
        }
    }

    #[test]
    fn a_program_is_selected_exactly_when_the_reference_lists_it() {
        let reference = Lgc::new().reference();
        // P12 and P63 need a state vector and a mass (see their tests); P64 and P65 come only
        // from the guidance.
        // The rendezvous programs need both state vectors (see theirs); P30 and P40 a state
        // vector, P40 a maneuver (see theirs); P57 the Moon's orientation (see its).
        for program in (0..100u8)
            .filter(|p| !matches!(p, 12 | 20 | 30 | 32..=35 | 40 | 41 | 57 | 63..=66 | 68))
        {
            let listed = reference.programs.iter().any(|p| p.number == program);
            assert_eq!(
                accepted(&format!("V37E{program:02}E")),
                listed,
                "P{program:02}"
            );
        }
    }

    #[test]
    fn noun_01_asks_for_the_address_then_loads_the_word() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V21N01E");
        assert!(lgc.display().flashing);
        keys(&mut lgc, "1011E");
        assert_eq!(lgc.display().r[2].text(), " 1011 ");
        assert_eq!(lgc.machine_address(), Some(0o1011));
        keys(&mut lgc, "107E");
        assert!(!lgc.display().flashing && !lgc.display().light(Light::OprErr));
        // MODREG: the program the computer checks, not the one shown.
        assert_eq!(lgc.program, 71);
        assert_eq!(lgc.display().prog, Pair::number(0).unwrap());
        // Another word is kept and shown back by V01 N01.
        keys(&mut lgc, "V21N01E1234E52E");
        assert_eq!(lgc.read_erasable(0o1234), 0o52);
        keys(&mut lgc, "V01N01E");
        assert_eq!(lgc.display().r[0].text(), " 00052");
        // A fixed-memory address is refused.
        keys(&mut lgc, "V21N01E4000E");
        assert!(lgc.display().light(Light::OprErr));
    }

    #[test]
    fn noun_07_sets_or_resets_bits() {
        let mut lgc = Lgc::new();
        keys(&mut lgc, "V25N07E105E400E1E");
        assert!(lgc.let_abort);
        assert_eq!(lgc.read_erasable(super::super::FLAGWRD9), 0o400);
        keys(&mut lgc, "V25N07E105E400E0E");
        assert!(!lgc.let_abort);
        keys(&mut lgc, "V25N07E1234E21E1E");
        keys(&mut lgc, "V25N07E1234E1E0E");
        assert_eq!(lgc.read_erasable(0o1234), 0o20);
        // Only 1 or 0: the load is refused and recycled.
        keys(&mut lgc, "R");
        keys(&mut lgc, "V25N07E105E400E2E");
        assert!(lgc.display().light(Light::OprErr) && !lgc.let_abort);
    }
}
