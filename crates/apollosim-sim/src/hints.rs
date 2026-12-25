//! Next-action hints (APS-115): one line telling the player what the crew is expected to do now,
//! with the exact keys.
//!
//! A hint is a pure function of a [`Situation`], what the player can see: the DSKY, the PAD in
//! hand, whether a jump exists and the phase's events. It never reads a computer's insides, so
//! the simplified computers and the flight software (Luminary099, Comanche055) give the same
//! hints, and it never acts on the flight. A [`Guide`] keeps the little memory a few hints need
//! (the last targeting program in the rendezvous, whether the ignition attitude was reached).
//!
//! The answers are the scripted crews' of the test suite, which fly every phase to its nominal
//! end, and the phases' briefings; keys are named as the key bar names them: `p` PRO, `⏎` ENTR,
//! `r` RSET, a load as keyed (`V37E30E`: VERB 3 7 ENTR 3 0 ENTR).

use std::time::Duration;

use apollosim_agc::dsky::{Display, Light};

use crate::mission::Mission;

#[cfg(test)]
mod tests;

/// Which flight the situation comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    /// Phase 05, the powered descent, of a mission.
    Descent(Mission),
    /// Phase 07, the ascent to orbit.
    Ascent,
    /// Phase 08, the rendezvous with Columbia.
    Rendezvous,
    /// Phase 01, the launch and the Earth orbit (APS-121).
    Launch,
    /// Phase 02, translunar injection and the midcourse corrections.
    Translunar,
    /// Phase 03, lunar orbit insertion (APS-122).
    LunarOrbit,
    /// Phase 04, undocking and DOI, in the LM (APS-123).
    Undocking,
    /// Phase 06, the stay on the lunar surface, in the LM (APS-124).
    Surface,
    /// Phase 09, the entry.
    Entry,
    /// The DSKY sandbox: no procedure.
    Sandbox,
}

/// The phase's facts a hint depends on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Events {
    /// Translunar: the S-IVB's TLI has cut off.
    pub tli_over: bool,
    /// An engine burns (the descent or ascent engine, the SPS).
    pub burning: bool,
    /// Rendezvous: the burns flown so far.
    pub burns_flown: usize,
    /// Translunar: the P52 is due (its time reached, the alignment not done).
    pub p52_due: bool,
    /// Entry: the service module is gone.
    pub separated: bool,
    /// The launch: the S-IVB has inserted the stack into orbit.
    pub inserted: bool,
    /// The launch: the crew has looked at the orbit with V82.
    pub orbit_checked: bool,
    /// Descent: the LM rests on the surface.
    pub landed: bool,
    /// Apollo 12: the ground will uplink the landing site update, not done yet.
    pub site_update: bool,
    /// The flight has ended (abort, crash, insertion, station-keeping, splashdown…).
    pub over: bool,
    /// The lunar surface: the alignment to fly and the AOT.
    pub surface: Option<SurfaceAim>,
}

/// On the lunar surface (APS-124): what the next P57 asks, and where the AOT looks. Angles in
/// hundredths of a degree, as the counters and the DSKY read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurfaceAim {
    /// The alignments flown so far, 0 to 3.
    pub flown: usize,
    /// The option and the technique of the alignment to fly.
    pub option: u8,
    /// The technique.
    pub technique: u8,
    /// The star to sight next, or being sighted: number and detent.
    pub star: Option<(u8, u8)>,
    /// The crew has marked: V06N79 asks for the counters, not R59's aid.
    pub marked: bool,
    /// The AOT's detent.
    pub detent: u8,
    /// The AOT's counters: cursor and spiral.
    pub counters: (i64, i64),
    /// The counters that fall on the star, when it is in the AOT's field.
    pub on_star: Option<(i64, i64)>,
    /// Whether the counters turn by coarse steps.
    pub coarse: bool,
}

/// The PAD in hand, as the crew keys it in P30.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PadLoads {
    /// The PAD's name (evasive, MCC-2).
    pub name: String,
    /// N33: TIG hours, minutes and seconds ×100, e.g. `+00004`, `+00040`, `+01234`.
    pub n33: [String; 3],
    /// N81: ΔV X, Y and Z in tenths of ft/s, signed.
    pub n81: [String; 3],
}

impl PadLoads {
    /// The loads of a PAD whose TIG is `tig` and whose ΔV is `dv`, ft/s (local vertical).
    pub fn new(name: &str, tig: Duration, dv: [f64; 3]) -> Self {
        let t = tig.as_secs_f64();
        let tenths = |v: f64| {
            let t = (v * 10.0).round() as i64;
            format!("{}{:05}", if t < 0 { '-' } else { '+' }, t.abs())
        };
        PadLoads {
            name: name.to_owned(),
            n33: [
                format!("+{:05}", (t / 3600.0).floor() as i64),
                format!("+{:05}", ((t / 60.0).floor() as i64) % 60),
                format!("+{:05}", ((t % 60.0) * 100.0).round() as i64),
            ],
            n81: dv.map(tenths),
        }
    }
}

/// What the player can see now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Situation {
    /// The flight.
    pub context: Context,
    /// The DSKY.
    pub display: Display,
    /// The program running (also on PROG).
    pub program: u8,
    /// The latest program alarm code, octal as shown by V05N09 (e.g. `0o1202`).
    pub alarm: Option<u16>,
    /// The ground elapsed time.
    pub get: Duration,
    /// Translunar: the PAD to load, until its burn is flown.
    pub pad: Option<PadLoads>,
    /// `j` would jump now.
    pub jump: bool,
    /// The phase's facts.
    pub events: Events,
}

impl Situation {
    /// The DSKY sandbox showing `display`.
    pub fn sandbox(display: Display) -> Self {
        Situation {
            context: Context::Sandbox,
            display,
            program: 0,
            alarm: None,
            get: Duration::ZERO,
            pad: None,
            jump: false,
            events: Events::default(),
        }
    }
}

/// What a hint asks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// Answer the computer, key a load, press a control.
    Act,
    /// Nothing to key: what to watch, how to go faster.
    #[default]
    Watch,
    /// Recover: OPR ERR, a program alarm.
    Fix,
    /// The flight is over.
    Done,
}

/// One line for the current moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hint {
    /// What it asks.
    pub kind: Kind,
    /// The text, keys first.
    pub text: String,
}

impl Hint {
    /// A hint of `kind` saying `text`.
    pub fn new(kind: Kind, text: impl Into<String>) -> Self {
        Hint {
            kind,
            text: text.into(),
        }
    }

    /// The badge written before the text: `NEXT`, `FIX` or `DONE` (not by colour alone).
    pub fn badge(&self) -> &'static str {
        match self.kind {
            Kind::Act | Kind::Watch => "NEXT",
            Kind::Fix => "FIX",
            Kind::Done => "DONE",
        }
    }
}

/// The hints of one flight: the memory a few of them need, and the current one.
#[derive(Clone, Debug, Default)]
pub struct Guide {
    /// The program seen last.
    program: u8,
    /// Rendezvous: the targeting program run since the last burn.
    targeted: Option<u8>,
    /// Rendezvous: the P41 burns seen flown.
    flown: usize,
    /// Translunar: the PAD whose P30 has been run, by name.
    p30: Option<String>,
    /// The current hint.
    hint: Hint,
}

impl Guide {
    /// Brings the guide up to date with `s` and returns the hint for it. The text is
    /// reallocated only when the hint changes.
    pub fn update(&mut self, s: &Situation) -> &Hint {
        if s.program != self.program {
            if self.program == 41 {
                self.flown += 1;
                self.targeted = None;
            }
            if self.program == 30 {
                self.p30 = s.pad.as_ref().map(|p| p.name.clone());
            }
            self.program = s.program;
        }
        if (32..=35).contains(&s.program) {
            self.targeted = Some(s.program);
        }
        let hint = hint(s, self);
        if hint != self.hint {
            self.hint = hint;
        }
        &self.hint
    }

    /// The current hint.
    pub fn hint(&self) -> &Hint {
        &self.hint
    }

    /// Translunar: P30 has been run for the PAD in hand, so P40 comes next.
    fn loaded(&self, s: &Situation) -> bool {
        s.program == 30
            || s.pad
                .as_ref()
                .is_some_and(|p| self.p30.as_ref() == Some(&p.name))
    }

    /// Rendezvous: the burns flown, as seen here or as recorded by the flight (a resumed flight).
    fn flown(&self, s: &Situation) -> usize {
        self.flown.max(s.events.burns_flown)
    }
}

/// The verb, noun and R1 shown, R1 without its blank sign (` 00014` → `00014`).
fn shown(d: &Display) -> (String, String, String) {
    (
        d.verb.text(),
        d.noun.text(),
        d.r[0].text().trim().to_owned(),
    )
}

fn act(text: impl Into<String>) -> Hint {
    Hint::new(Kind::Act, text)
}

fn watch(text: impl Into<String>) -> Hint {
    Hint::new(Kind::Watch, text)
}

/// PRO at the flashing display, with what it means.
fn pro(what: &str) -> Hint {
    act(format!("p (PRO) — {what}"))
}

/// The hint for `s`, the guide holding the memory.
pub fn hint(s: &Situation, guide: &Guide) -> Hint {
    let d = &s.display;
    if d.light(Light::OprErr) {
        return Hint::new(
            Kind::Fix,
            "OPR ERR: the computer rejected the keys — r (RSET), then key the verb again",
        );
    }
    if let Some(code) = s.alarm.filter(|_| d.light(Light::Prog)) {
        let text = match (s.context, code) {
            (Context::Descent(_), 0o1201 | 0o1202) => format!(
                "Alarm {code:o}: the computer is overloaded but flying — \"We're go on that \
                 alarm\". V05N09E shows it, r clears it"
            ),
            _ => format!(
                "Program alarm {code:o}: V05N09E shows the codes, r (RSET) clears the light"
            ),
        };
        return Hint::new(Kind::Fix, text);
    }
    if s.events.over {
        return Hint::new(
            Kind::Done,
            "Flight over — d for the debrief, Esc for the mission select",
        );
    }
    match s.context {
        Context::Descent(mission) => descent(s, mission),
        Context::Ascent => ascent(s),
        Context::Rendezvous => rendezvous(s, guide),
        Context::Launch => launch(s, guide),
        Context::Translunar => translunar(s, guide),
        Context::LunarOrbit => lunar_orbit(s, guide),
        Context::Undocking => undocking(s, guide),
        Context::Surface => surface(s),
        Context::Entry => entry(s),
        Context::Sandbox => sandbox(d),
    }
}

/// A flashing V50N18: PRO lets the computer turn, ENTR says the attitude is good. The display
/// does not tell which comes, so both are said.
fn maneuver(what: &str) -> Hint {
    pro(&format!(
        "let the computer turn to {what}, ⏎ (ENTR) once it is there"
    ))
}

/// Any other flashing display: the crews answer PRO.
fn proceed(d: &Display) -> Hint {
    pro(&format!(
        "the flashing V{}N{} asks to go on",
        d.verb.text(),
        d.noun.text()
    ))
}

fn descent(s: &Situation, mission: Mission) -> Hint {
    let d = &s.display;
    let (verb, noun, r1) = shown(d);
    if s.events.landed {
        return if s.program == 68 {
            Hint::new(
                Kind::Done,
                "Landed — d for the debrief, Esc for the mission select",
            )
        } else if d.flashing && verb == "37" {
            act("68E — P68 confirms the landing")
        } else {
            act(
                "V37E68E — P68 confirms the landing (\"Tranquility Base here, the Eagle has landed\")",
            )
        };
    }
    if mission == Mission::Apollo14 {
        if d.flashing && verb == "99" {
            return act(
                "Let TIG pass, then V21N01E 1011E 107E and p (PRO) — the ABORT switch is failed",
            );
        }
        if s.program == 71 && s.events.burning {
            return act("V25N07E 105E 400E 0E, then V21N01E 1011E 77E — P63 back, or P70 starts");
        }
        if s.program == 71 {
            return pro("PROG reads 71, the abort check lets the discrete pass: ignition");
        }
    }
    if d.flashing {
        return match (verb.as_str(), noun.as_str()) {
            ("99", _) => pro("go for powered descent, the engine lights at TIG"),
            ("06", "61") => pro("accept the landing site and the time to go"),
            ("50", "25") if r1 == "00014" => {
                act("⏎ (ENTR) at V50N25 00014 — no fine alignment, the platform is good")
            }
            ("50", "18") => maneuver("the ignition attitude"),
            ("06", "64") => pro("P64 approach: then ↑↓←→ move the landing site on the LPD"),
            _ => proceed(d),
        };
    }
    match s.program {
        64 => {
            act("↑↓←→ redesignate the site on the LPD (R1 angle) · for P66: a (ATT HOLD), then ]/[")
        }
        65 => act("a (ATT HOLD), then ] or [ (rate of descent) — take over in P66"),
        66 => act("]/[ rate of descent ±1 ft/s, ↑↓←→ tilt the LM — land before the fuel runs out"),
        _ if !s.events.burning => {
            watch("Wait for the flashing V99 before ignition — + warps time (window focus)")
        }
        _ if s.events.site_update => watch(
            "P63 braking · Houston uplinks a 4,200 ft landing site update after ignition (UPLINK ACTY)",
        ),
        _ => watch("P63 braking: the computer flies — watch the altitude and rate tapes, + warps"),
    }
}

/// The ascent PAD's N76 [SRC-38], as keyed.
const N76: [&str; 3] = ["+55349", "+00322", "+00017"];

fn ascent(s: &Situation) -> Hint {
    let d = &s.display;
    let (verb, noun, _) = shown(d);
    if d.flashing {
        return match (verb.as_str(), noun.as_str()) {
            ("06", "33") => pro("TIG 124:22:00, accept it"),
            ("06", "76") if (0..3).all(|k| d.r[k].text() == N76[k]) => pro("the PAD is loaded"),
            ("06", "76") => act("Load the PAD: V25N76E +55349E +00322E +00017E, then p (PRO)"),
            ("99", _) => act("S (ABORT STAGE), then p (PRO) — the ascent engine fires at TIG"),
            _ => proceed(d),
        };
    }
    if s.events.burning {
        watch("P12 steers to 60,000 ft — the ascent engine has no throttle, watch the insertion")
    } else {
        watch("P12 counts down to TIG 124:22:00 — answer its flashing displays, + warps")
    }
}

/// When the crew selects each targeting program [SRC-39], one burn each.
const RENDEZVOUS: [(Duration, u8, &str); 5] = [
    (Duration::from_secs(125 * 3600), 32, "CSI"),
    (Duration::from_secs(126 * 3600), 33, "CDH"),
    (Duration::from_secs(126 * 3600 + 35 * 60), 34, "TPI"),
    (
        Duration::from_secs(126 * 3600 + 58 * 60),
        35,
        "first midcourse",
    ),
    (
        Duration::from_secs(127 * 3600 + 13 * 60),
        35,
        "second midcourse",
    ),
];

/// What the crew loads at a flashing V06: the program, the noun and the words (`None`: left
/// alone). The CSI PAD [SRC-39 122:54:52].
const LOADS: [(u8, &str, [Option<&str>; 3], &str); 4] = [
    (
        32,
        "11",
        [Some("+00125"), Some("+00019"), Some("+03470")],
        "CSI's TIG from the PAD",
    ),
    (
        32,
        "55",
        [Some("+00001"), Some("+02660"), None],
        "one apsidal crossing, 26.6° at TPI",
    ),
    (
        32,
        "37",
        [Some("+00126"), Some("+00057"), Some("+00000")],
        "TPI's TIG from the PAD",
    ),
    (
        34,
        "55",
        [None, Some("+02660"), Some("+13000")],
        "26.6° elevation, 130° to intercept",
    ),
];

fn hms(t: Duration) -> String {
    let s = t.as_secs();
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

fn rendezvous(s: &Situation, guide: &Guide) -> Hint {
    let d = &s.display;
    let (verb, noun, _) = shown(d);
    if d.flashing {
        return match (verb.as_str(), noun.as_str()) {
            ("37", _) if guide.targeted.is_some() && s.program != 41 => {
                act("41E — fly the burn in P41 with the translation controller")
            }
            ("37", _) => act("00E — the burn is done, back to P00"),
            ("50", "18") => maneuver("the burn attitude"),
            ("16", "85") => residuals(d),
            ("06", _) => match LOADS
                .iter()
                .find(|(p, n, ..)| *p == s.program && *n == noun)
            {
                Some((_, _, words, what))
                    if (0..3).any(|k| words[k].is_some_and(|w| d.r[k].text() != w)) =>
                {
                    let keyed: Vec<String> = (0..3)
                        .map(|k| words[k].map_or_else(|| d.r[k].text(), str::to_owned))
                        .collect();
                    act(format!("V25E {}E — {what}, then p (PRO)", keyed.join("E ")))
                }
                _ => proceed(d),
            },
            _ => proceed(d),
        };
    }
    let flown = guide.flown(s);
    if flown >= RENDEZVOUS.len() {
        return act(
            "Brake on the radar: I/K along the line of sight, closing speed under the gates, to station-keeping",
        );
    }
    if s.program == 0 && guide.targeted.is_some() {
        return act("V37E41E — fly the targeted burn in P41");
    }
    if s.program != 0 && s.program != 20 {
        return watch(format!(
            "P{:02} computes — answer its flashing displays",
            s.program
        ));
    }
    let (at, program, name) = RENDEZVOUS[flown];
    if s.get >= at {
        act(format!(
            "V37E{program}E — {name} targeting (due {})",
            hms(at)
        ))
    } else if s.program == 0 {
        act("V37E20E — track Columbia with the rendezvous radar (P20)")
    } else {
        watch(format!(
            "P20 tracks Columbia — next V37E{program}E ({name}) at {}, + warps",
            hms(at)
        ))
    }
}

/// The P41 residuals on V16N85, tenths of ft/s: the key for the largest, PRO once all are under
/// 0.2 ft/s. R1 is X (U/O), R2 Y (L/J), R3 Z (I/K).
fn residuals(d: &Display) -> Hint {
    let value = |k: usize| -> i32 {
        let t = d.r[k].text();
        let sign = if t.starts_with('-') { -1 } else { 1 };
        sign * t[1..].trim().parse::<i32>().unwrap_or(0)
    };
    let v = [value(0), value(1), value(2)];
    let (axis, &worst) = v
        .iter()
        .enumerate()
        .max_by_key(|(_, x)| x.abs())
        .unwrap_or((0, &0));
    if worst.abs() <= 2 {
        return pro("the residuals are nulled, the burn is done");
    }
    const KEYS: [(&str, &str); 3] = [
        ("U (THC +X)", "O (THC -X)"),
        ("L (THC +Y)", "J (THC -Y)"),
        ("I (THC +Z)", "K (THC -Z)"),
    ];
    let key = if worst > 0 {
        KEYS[axis].0
    } else {
        KEYS[axis].1
    };
    act(format!(
        "Null R{} {}{:.1} ft/s with {key} · all under 0.2, then p (PRO)",
        axis + 1,
        if worst < 0 { '-' } else { '+' },
        f64::from(worst.abs()) / 10.0
    ))
}

/// Undocking and DOI (APS-123): the DOI PAD loaded in P30, the burn flown in P40 with the
/// descent engine (the throttle raised by hand, as Apollo 11's crew did), the residuals nulled,
/// the jumps between events.
fn undocking(s: &Situation, guide: &Guide) -> Hint {
    let d = &s.display;
    let (verb, noun, _) = shown(d);
    if d.flashing {
        let matches = |words: &[String; 3]| (0..3).all(|k| d.r[k].text() == words[k]);
        return match (verb.as_str(), noun.as_str()) {
            ("06", "33") => match &s.pad {
                Some(pad) if !matches(&pad.n33) => act(format!(
                    "V25E {}E, then p (PRO) — DOI's TIG",
                    pad.n33.join("E ")
                )),
                _ => pro("TIG is loaded"),
            },
            ("06", "81") => match &s.pad {
                Some(pad) if !matches(&pad.n81) => act(format!(
                    "V25E {}E, then p (PRO) — DOI's ΔV, ft/s ×10",
                    pad.n81.join("E ")
                )),
                _ => pro("ΔV is loaded"),
            },
            ("06", "42") => pro("the orbit DOI gives: apolune, perilune (n.mi.), ΔV"),
            ("16", "45") => pro("P30's numbers"),
            ("37", _) if guide.loaded(s) && s.jump => {
                act("00E — back to P00, then j jumps to 15 min before TIG")
            }
            ("37", _) if guide.loaded(s) => act("40E — fly DOI in P40 with the descent engine"),
            ("37", _) => act("00E — back to P00"),
            ("50", "18") => maneuver("DOI's attitude"),
            ("99", _) => pro(
                "enable the descent engine: it lights at TIG at 10%; ] raises the throttle to 40% \
                 after 15 s",
            ),
            ("16", "85") | ("06", "85") => residuals(d),
            _ => proceed(d),
        };
    }
    if s.events.burning {
        return act("] throttle up to 40% 15 s after ignition, as Apollo 11's crew did · [ down");
    }
    if s.program == 40 {
        return watch("P40 counts down to TIG (V06N40: time, VG, ΔV) — + warps time");
    }
    if let Some(pad) = s.pad.as_ref().filter(|_| s.program == 0) {
        if guide.loaded(s) {
            let skip = if s.jump {
                " (j first skips to 15 min before TIG)"
            } else {
                ""
            };
            return act(format!("V37E40E — fly DOI in P40{skip}"));
        }
        return act(format!("V37E30E — load Houston's {} PAD in P30", pad.name));
    }
    if s.jump {
        watch("j jumps to the next event (the DOI PAD, DOI, the AOS, the end) · > fast-forwards")
    } else {
        watch("Coasting in lunar orbit, Columbia nearby — + warps time")
    }
}

/// A signed five-digit load of hundredths.
fn five(v: i64) -> String {
    format!("{}{:05}", if v < 0 { '-' } else { '+' }, v.abs())
}

/// The star's name and number.
fn star_name(number: u8) -> String {
    let name = crate::surface::NAMES
        .get(usize::from(number).saturating_sub(1))
        .unwrap_or(&"?");
    format!("{name} (star {number})")
}

/// The lunar surface (APS-124): three P57s, the AOT between them, jumps over the stay.
fn surface(s: &Situation) -> Hint {
    let d = &s.display;
    let (verb, noun, _) = shown(d);
    let Some(aim) = s.events.surface else {
        return watch("At Tranquility Base");
    };
    let digits = |k: usize| -> Option<i64> {
        let t: String = d.r[k].text().chars().filter(char::is_ascii_digit).collect();
        t.parse().ok()
    };
    if d.flashing {
        let star = aim.star;
        return match (verb.as_str(), noun.as_str()) {
            ("04", "06") if digits(1) != Some(i64::from(aim.option)) => act(format!(
                "V22E {}E — option {}: {}",
                aim.option,
                aim.option,
                if aim.option == 4 {
                    "the landing site at lift-off"
                } else {
                    "keep the REFSMMAT"
                }
            )),
            ("04", "06") => pro("the alignment option is set"),
            ("05", "06") if digits(1) != Some(i64::from(aim.technique)) => act(format!(
                "V22E {}E — technique {}: {}",
                aim.technique,
                aim.technique,
                if aim.technique == 2 {
                    "two stars"
                } else {
                    "gravity and one star"
                }
            )),
            ("05", "06") => pro("the technique is set"),
            ("06", "34") => {
                let tig = ["+00124", "+00022", "+00000"];
                if (0..3).any(|k| d.r[k].text() != tig[k]) {
                    act("V25E +00124E +00022E +00000E — TALIGN, the ascent's TIG 124:22:00")
                } else {
                    pro("TALIGN is the ascent's TIG")
                }
            }
            ("06", "04") => pro("the gravity error angle (deg); the platform coarse aligns next"),
            ("06", "22") => pro("the gimbal angles of the REFSMMAT"),
            ("01", "70") => match star {
                Some((n, detent)) => act(format!(
                    "V21E {n:o}E, then p (PRO) — {} in detent {detent} (code {n:o}, octal)",
                    star_name(n)
                )),
                None => act("V21E <star code, octal>E, then p (PRO) — a star in the AOT's field"),
            },
            ("06", "79") if aim.marked => act(format!(
                "V24E {}E {}E, then p (PRO) — the AOT's cursor and spiral readings",
                five(aim.counters.0),
                five(aim.counters.1)
            )),
            ("06", "79") => pro("R59's acquisition aid: the cursor, spiral and detent to look at"),
            ("01", "71") => match star {
                Some((n, detent)) => act(format!(
                    "V21E {:o}E, then p (PRO) — detent {detent}, star code {n:o}",
                    u16::from(detent) * 0o100 + u16::from(n)
                )),
                None => act("V21E <detent><star code>E, then p (PRO)"),
            },
            ("54", "71") => mark(&aim),
            ("06", "71") => watch("The computer takes the mark"),
            ("06", "05") => pro("the star angle difference (deg): under 0.10 is a good alignment"),
            ("06", "93") => pro("torque the gyros by N93's angles (deg)"),
            ("50", "25") => act("⏎ (ENTR) — the alignment is done (p would align again)"),
            ("06", "89") => act("V34E — reject P57's landing site, as Apollo 11 did at 103:50"),
            ("37", _) => act("00E — back to P00"),
            _ => proceed(d),
        };
    }
    if s.program == 57 {
        return watch(
            "P57 works: gravity for 40 s, the coarse align, or the gyros torquing — + warps",
        );
    }
    if s.jump {
        let next = if aim.flown >= 3 {
            "the end, 124:18:00"
        } else {
            "the next event of the stay"
        };
        return act(format!("j jumps to {next} · > fast-forwards"));
    }
    if aim.flown < 3 && s.program == 0 {
        let what = match aim.flown {
            0 => "the two-star alignment",
            1 => "the drift check, gravity and one star",
            _ => "the lift-off alignment to the landing site at TIG",
        };
        return act(format!("V37E57E — P57, {what}"));
    }
    watch("At Tranquility Base — + warps time")
}

/// V54N71: the AOT onto the star, then MARK.
fn mark(aim: &SurfaceAim) -> Hint {
    let Some((n, detent)) = aim.star else {
        return act("y the detent, B N / G T the cursor and spiral onto the star, then M (MARK X)");
    };
    if aim.detent != detent {
        return act(format!(
            "y turns the AOT to detent {detent} for {}, then MARK",
            star_name(n)
        ));
    }
    match aim.on_star {
        Some(on) if on == aim.counters => act(format!(
            "M (MARK X) — {} sits on the cursor and the spiral",
            star_name(n)
        )),
        Some((cursor, spiral)) => {
            let far =
                (cursor - aim.counters.0).abs() >= 100 || (spiral - aim.counters.1).abs() >= 100;
            let step = if far == aim.coarse {
                ""
            } else if far {
                "F coarse steps · "
            } else {
                "F fine steps · "
            };
            act(format!(
                "{step}B N the cursor to {:.2}, G T the spiral to {:.2}, then M (MARK X)",
                cursor as f64 / 100.0,
                spiral as f64 / 100.0
            ))
        }
        None => act(format!(
            "{} is not in detent {detent}'s field: y another detent, then MARK",
            star_name(n)
        )),
    }
}

/// Lunar orbit insertion (APS-122): the translunar PAD, P30 and P40 rules, with the coast's
/// own words around the Moon.
fn lunar_orbit(s: &Situation, guide: &Guide) -> Hint {
    let coasting = !s.display.flashing
        && s.program != 52
        && !s.events.burning
        && !(s.pad.is_some() && s.program == 0);
    if !coasting {
        return translunar(s, guide);
    }
    if s.jump {
        watch("j jumps to the next event (the LOI-2 PAD, its burn, the AOS) · > fast-forwards")
    } else {
        watch("Around the Moon, out of contact on the far side — + warps time")
    }
}

/// The launch (APS-121): the pad, the boost watched, V82 in orbit, the P52 on Menkent and Nunki
/// (its displays as in [`translunar`]), then the jumps to phase 02.
fn launch(s: &Situation, guide: &Guide) -> Hint {
    let d = &s.display;
    let (verb, noun, _) = shown(d);
    if !s.events.inserted {
        return if s.program == 2 && s.get > Duration::from_secs(10) {
            act("V75E — the backup lift-off: P02 missed the lift-off discrete")
        } else if s.program == 2 {
            watch("On pad 39A, the CMC in P02: the lift-off discrete starts P11 by itself")
        } else {
            watch("The Saturn V flies itself: P11's V06N62 shows speed, altitude rate, altitude")
        };
    }
    if d.flashing && verb == "16" && noun == "44" {
        return pro("the orbit: apogee, perigee (n.mi. ×10) and the time of free fall — ends R30");
    }
    if d.flashing || s.program == 52 {
        return translunar(s, guide);
    }
    let idle = s.program == 0 || s.program == 11;
    if !s.events.orbit_checked && s.program == 11 {
        return act("V82E — check the orbit: V16N44 shows apogee, perigee, time of free fall");
    }
    if s.events.p52_due && idle {
        return act("V37E52E — align the platform on Menkent and Nunki (P52)");
    }
    if s.jump {
        watch(
            "j jumps to the next event (ΔAZ, the P52's night pass, the uplink, Go for TLI, phase 02) · > fast-forwards",
        )
    } else {
        watch("In Earth orbit — + warps time")
    }
}

/// The P52's two stars for the context, by code and name: Menkent (30) and Nunki (37) in Earth
/// orbit, Vega (36) and Nunki (37) on the way to the Moon.
fn p52_stars(context: Context) -> [(&'static str, &'static str); 2] {
    if context == Context::Launch {
        [("30", "Menkent"), ("37", "Nunki")]
    } else {
        [("36", "Vega"), ("37", "Nunki")]
    }
}

fn translunar(s: &Situation, guide: &Guide) -> Hint {
    let d = &s.display;
    let (verb, noun, r1) = shown(d);
    let [(code_a, name_a), (code_b, name_b)] = p52_stars(s.context);
    if !s.events.tli_over {
        return if verb == "16" && noun == "62" {
            watch(
                "The S-IVB flies TLI: V16N62 shows speed, altitude rate, altitude · j after cutoff",
            )
        } else {
            watch(
                "Watch the S-IVB's TLI at 2:44:16: V16N62E shows it · j jumps to the next event after cutoff",
            )
        };
    }
    if d.flashing {
        let matches = |words: &[String; 3]| (0..3).all(|k| d.r[k].text() == words[k]);
        return match (verb.as_str(), noun.as_str()) {
            ("06", "33") => match &s.pad {
                Some(pad) if !matches(&pad.n33) => act(format!(
                    "V25E {}E, then p (PRO) — the PAD's TIG",
                    pad.n33.join("E ")
                )),
                _ => pro("TIG is loaded"),
            },
            ("06", "81") => match &s.pad {
                Some(pad) if !matches(&pad.n81) => act(format!(
                    "V25E {}E, then p (PRO) — the PAD's ΔV, ft/s ×10",
                    pad.n81.join("E ")
                )),
                _ => pro("ΔV is loaded"),
            },
            ("37", _) if guide.loaded(s) => act("V37E40E — fly the burn in P40 with the SPS"),
            ("37", _) if s.events.p52_due => act(format!(
                "V37E52E — align the platform on {name_a} and {name_b} (P52)"
            )),
            ("37", _) if s.pad.is_some() => act("V37E30E — load CAPCOM's PAD in P30"),
            ("37", _) => act("00E — done, back to P00"),
            ("50", "18") => maneuver("the burn attitude"),
            ("99", _) => pro("enable the SPS: it lights at TIG"),
            ("16", "40") => pro("time to ignition and ΔV to go"),
            ("16", "85") => pro("the burn's residuals, accept them"),
            ("06", "42") | ("16", "45") => pro("the orbit and the burn's numbers"),
            ("04", "06") if d.r[1].text().trim() == "00003" => {
                pro("P52 option 3: align to the REFSMMAT")
            }
            ("04", "06") => act("V22E3E — choose P52 option 3 (REFSMMAT)"),
            ("50", "25") if r1 == "00015" || r1 == "00014" => {
                act(format!("⏎ (ENTR) at V50N25 {r1}"))
            }
            ("50", "25") => pro(&format!("V50N25 {r1}")),
            ("01", "70") if r1 == format!("000{code_a}") || r1 == format!("000{code_b}") => {
                act(format!(
                    "y (optics CMC), then p (PRO) — the sextant turns to star {}",
                    &r1[3..]
                ))
            }
            ("01", "70") => act(format!(
                "V21E{code_a}E for {name_a} (star {code_a}) first, then V21E{code_b}E for {name_b} ({code_b})"
            )),
            ("51", _) => act(
                "e sextant, y MANUAL, centre the star: B/N shaft, G/T trunnion, F speed — then M (MARK)",
            ),
            ("01", "71") => pro("the second star"),
            ("06", "05") => pro("the star angle difference"),
            ("06", "93") => pro("torque the gyros by N93's angles"),
            _ => proceed(d),
        };
    }
    if s.program == 52 {
        return watch("P52: the optics drive to the star — e shows the sextant");
    }
    if s.events.burning {
        return watch("The SPS burns: watch V16N40 and the EMS ΔV");
    }
    if s.events.p52_due && s.program == 0 {
        return act(format!(
            "V37E52E — align the platform on {name_a} and {name_b} (P52)"
        ));
    }
    if let Some(pad) = s.pad.as_ref().filter(|_| s.program == 0) {
        if guide.loaded(s) {
            return act("V37E40E — fly the burn in P40 with the SPS");
        }
        let skip = if s.jump {
            " (j first skips to 15 min before TIG)"
        } else {
            ""
        };
        return act(format!(
            "V37E30E — load CAPCOM's {} PAD in P30{skip}",
            pad.name
        ));
    }
    if s.jump {
        watch("j jumps to the next event (a PAD, a burn, the P52) · > fast-forwards")
    } else {
        watch("Coasting to the Moon — + warps time")
    }
}

fn entry(s: &Situation) -> Hint {
    let d = &s.display;
    let (verb, noun, r1) = shown(d);
    if s.jump && s.events.separated {
        return act(
            "j jumps (> fast-forwards) to 2 min before entry interface, then p (PRO) at each flashing display",
        );
    }
    if d.flashing {
        return match (verb.as_str(), noun.as_str()) {
            ("06", "61") => pro("P61's splash target: latitude, longitude, lift up"),
            ("06", "60") => pro("the maximum g, the entry speed and flight-path angle"),
            ("06", "63") => pro("the range to go, the entry speed and the time to entry interface"),
            ("50", "25") if r1 == "00041" => {
                pro("CM/SM separation: the service module is jettisoned")
            }
            ("16", "67") => {
                watch("Guidance done — the drogues open at 24,000 ft, the mains at 11,000 ft")
            }
            _ => proceed(d),
        };
    }
    match s.program {
        0 if s.jump && !s.events.separated => {
            act("j jumps (> fast-forwards) to 2 min before separation, then V37E61E")
        }
        0 => act("V37E61E — entry targeting (P61)"),
        62 => watch("P62: the command module turns to its entry attitude"),
        63 => watch("P63 waits for 0.05 g (V06N64: g, speed, range to splash) — + warps"),
        64..=67 => {
            watch("The computer rolls the lift to steer — hands off · a ATT HOLD, ←/→ roll by hand")
        }
        _ => watch("Coasting home — + warps time"),
    }
}

/// A few classic displays to try, one after the other.
fn sandbox(d: &Display) -> Hint {
    match (d.verb.text().as_str(), d.noun.text().as_str()) {
        ("16", "36") => act("Try V35E: the lamp test lights every light"),
        ("35", _) => act("Try V06N43E: a display of three registers"),
        _ => act("Try V16N36E: the mission clock counting · c clears, r resets"),
    }
}
