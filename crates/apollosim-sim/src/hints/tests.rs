use super::*;
use apollosim_agc::dsky::{Digit, Pair, Register, Sign};

const fn get(h: u64, m: u64, s: u64) -> Duration {
    Duration::from_secs(h * 3600 + m * 60 + s)
}

/// A display showing `verb`, `noun`, flashing or not, with registers as `" 00014"`-style text
/// (sign then five digits; empty strings stay blank).
fn display(verb: u8, noun: u8, flashing: bool, r: [&str; 3]) -> Display {
    let mut d = Display::default();
    d.verb = Pair::number(verb).unwrap();
    d.noun = Pair::number(noun).unwrap();
    d.flashing = flashing;
    for (k, text) in r.iter().enumerate() {
        if text.is_empty() {
            continue;
        }
        let mut chars = text.chars();
        let sign = match chars.next().unwrap() {
            '+' => Sign::Plus,
            '-' => Sign::Minus,
            _ => Sign::Blank,
        };
        let mut digits = [Digit::BLANK; 5];
        for (slot, c) in digits.iter_mut().zip(chars) {
            *slot = c
                .to_digit(10)
                .and_then(|v| Digit::new(v as u8))
                .unwrap_or(Digit::BLANK);
        }
        d.r[k] = Register { sign, digits };
    }
    d
}

fn at(context: Context, program: u8, display: Display) -> Situation {
    Situation {
        context,
        display,
        program,
        alarm: None,
        get: Duration::ZERO,
        pad: None,
        jump: false,
        events: Events::default(),
    }
}

fn idle() -> Display {
    Display::default()
}

fn text(s: &Situation) -> String {
    Guide::default().update(s).text.clone()
}

fn kind(s: &Situation) -> Kind {
    Guide::default().update(s).kind
}

const A11: Context = Context::Descent(Mission::Apollo11);

// ---------- Shared cases (rows 1–4) ----------

#[test]
fn opr_err_asks_for_rset_in_every_context() {
    for context in [
        A11,
        Context::Ascent,
        Context::Rendezvous,
        Context::Translunar,
        Context::Entry,
        Context::Sandbox,
    ] {
        let mut d = display(6, 61, true, ["", "", ""]);
        d.set_light(Light::OprErr, true);
        let s = at(context, 63, d);
        assert_eq!(kind(&s), Kind::Fix, "{context:?}");
        assert!(text(&s).contains("r (RSET)"), "{context:?}: {}", text(&s));
    }
}

#[test]
fn the_1202_alarm_is_go() {
    for code in [0o1201, 0o1202] {
        let mut d = display(16, 68, false, ["", "", ""]);
        d.set_light(Light::Prog, true);
        let mut s = at(A11, 63, d);
        s.alarm = Some(code);
        let t = text(&s);
        assert_eq!(kind(&s), Kind::Fix);
        assert!(t.contains(&format!("{code:o}")), "{t}");
        assert!(t.contains("go on that alarm"), "{t}");
        assert!(t.contains("V05N09E"), "{t}");
    }
}

#[test]
fn another_alarm_is_shown_and_cleared() {
    let mut d = idle();
    d.set_light(Light::Prog, true);
    let mut s = at(Context::Rendezvous, 20, d);
    s.alarm = Some(0o521);
    let t = text(&s);
    assert_eq!(kind(&s), Kind::Fix);
    assert!(
        t.contains("521") && t.contains("V05N09E") && t.contains("r (RSET)"),
        "{t}"
    );
}

#[test]
fn the_procedure_comes_back_once_the_light_is_out() {
    let s = at(A11, 63, display(99, 62, true, ["", "", ""]));
    assert_eq!(kind(&s), Kind::Act);
    assert!(text(&s).contains("p (PRO)"));
}

#[test]
fn a_flight_over_points_to_the_debrief() {
    let mut s = at(Context::Ascent, 12, idle());
    s.events.over = true;
    assert_eq!(kind(&s), Kind::Done);
    let t = text(&s);
    assert!(t.contains("d ") && t.contains("Esc"), "{t}");
}

#[test]
fn badges_name_the_kind() {
    assert_eq!(Hint::new(Kind::Act, "x").badge(), "NEXT");
    assert_eq!(Hint::new(Kind::Watch, "x").badge(), "NEXT");
    assert_eq!(Hint::new(Kind::Fix, "x").badge(), "FIX");
    assert_eq!(Hint::new(Kind::Done, "x").badge(), "DONE");
}

#[test]
fn the_guide_keeps_its_hint_while_nothing_changes() {
    let s = at(A11, 63, display(99, 62, true, ["", "", ""]));
    let mut guide = Guide::default();
    let first = guide.update(&s).text.as_ptr();
    let again = guide.update(&s).text.as_ptr();
    assert_eq!(first, again, "not reallocated");
    assert_eq!(guide.hint().kind, Kind::Act);
}

#[test]
fn every_hint_fits_a_line() {
    for s in all_situations() {
        let t = text(&s);
        assert!(!t.is_empty(), "{s:?}");
        assert!(t.chars().count() <= 120, "{} chars: {t}", t.chars().count());
    }
}

// ---------- Descent (rows 5–13) ----------

#[test]
fn descent_answers() {
    let cases: [(u8, Display, &str); 6] = [
        (63, display(99, 62, true, ["", "", ""]), "p (PRO)"),
        (63, display(6, 61, true, ["", "", ""]), "p (PRO)"),
        (63, display(50, 25, true, [" 00014", "", ""]), "⏎ (ENTR)"),
        (63, display(50, 18, true, ["", "", ""]), "p (PRO)"),
        (63, display(6, 64, true, ["", "", ""]), "p (PRO)"),
        (64, display(6, 64, false, ["", "", ""]), "↑↓←→"),
    ];
    for (program, d, want) in cases {
        let s = at(A11, program, d);
        assert!(text(&s).contains(want), "P{program}: {}", text(&s));
        assert_eq!(kind(&s), Kind::Act);
    }
}

#[test]
fn the_ignition_attitude_reached_is_entered() {
    let mut guide = Guide::default();
    guide.update(&at(A11, 63, display(6, 18, false, ["", "", ""])));
    let h = guide.update(&at(A11, 63, display(50, 18, true, ["", "", ""])));
    assert!(h.text.contains("⏎ (ENTR)"), "{}", h.text);
}

#[test]
fn p66_and_the_landing() {
    let t = text(&at(A11, 66, display(6, 60, false, ["", "", ""])));
    assert!(t.contains(']') && t.contains('['), "{t}");
    let t = text(&at(A11, 65, idle()));
    assert!(t.contains("a (ATT HOLD)"), "{t}");
    let mut s = at(A11, 66, idle());
    s.events.landed = true;
    assert!(text(&s).contains("V37E68E"), "{}", text(&s));
    let mut s = at(A11, 68, idle());
    s.events.landed = true;
    assert_eq!(kind(&s), Kind::Done);
}

#[test]
fn braking_is_watched() {
    let mut s = at(A11, 63, display(6, 63, false, ["", "", ""]));
    s.events.burning = true;
    assert_eq!(kind(&s), Kind::Watch);
    let s = at(A11, 63, idle());
    assert!(text(&s).contains("V99"), "{}", text(&s));
}

// ---------- Apollo 12 and 14 (rows 14–16) ----------

#[test]
fn apollo_12_waits_for_the_site_update() {
    let mut s = at(
        Context::Descent(Mission::Apollo12),
        63,
        display(6, 63, false, ["", "", ""]),
    );
    s.events.burning = true;
    s.events.site_update = true;
    assert!(text(&s).contains("site update"), "{}", text(&s));
}

#[test]
fn apollo_14_works_around_the_abort_switch() {
    let a14 = Context::Descent(Mission::Apollo14);
    let s = at(a14, 63, display(99, 62, true, ["", "", ""]));
    let t = text(&s);
    assert!(t.contains("V21N01E 1011E 107E") && t.contains("TIG"), "{t}");
    let mut s = at(a14, 71, display(6, 63, false, ["", "", ""]));
    s.events.burning = true;
    let t = text(&s);
    assert!(
        t.contains("V25N07E 105E 400E 0E") && t.contains("V21N01E 1011E 77E"),
        "{t}"
    );
}

// ---------- Ascent (rows 17–20) ----------

#[test]
fn ascent_answers() {
    assert!(text(&at(Context::Ascent, 12, display(6, 33, true, ["", "", ""]))).contains("p (PRO)"));
    let t = text(&at(
        Context::Ascent,
        12,
        display(6, 76, true, ["+00000", "", ""]),
    ));
    assert!(t.contains("V25N76E +55349E +00322E +00017E"), "{t}");
    let t = text(&at(
        Context::Ascent,
        12,
        display(6, 76, true, ["+55349", "+00322", "+00017"]),
    ));
    assert!(t.starts_with("p (PRO)"), "{t}");
    let t = text(&at(
        Context::Ascent,
        12,
        display(99, 74, true, ["", "", ""]),
    ));
    assert!(
        t.contains("S (ABORT STAGE)") && t.contains("p (PRO)"),
        "{t}"
    );
    let mut s = at(Context::Ascent, 12, idle());
    s.events.burning = true;
    assert_eq!(kind(&s), Kind::Watch);
}

// ---------- Rendezvous (rows 21–27) ----------

#[test]
fn rendezvous_targets_on_schedule() {
    let mut s = at(Context::Rendezvous, 0, idle());
    s.get = get(125, 0, 30);
    assert!(text(&s).contains("V37E32E"), "{}", text(&s));
    let mut s = at(Context::Rendezvous, 20, idle());
    s.get = get(124, 55, 0);
    let t = text(&s);
    assert_eq!(kind(&s), Kind::Watch);
    assert!(t.contains("V37E32E") && t.contains("125:00:00"), "{t}");
    let mut s = at(Context::Rendezvous, 0, idle());
    s.get = get(124, 52, 0);
    assert!(text(&s).contains("V37E20E"), "{}", text(&s));
    let mut s = at(Context::Rendezvous, 20, idle());
    s.get = get(126, 40, 0);
    s.events.burns_flown = 2;
    assert!(text(&s).contains("V37E34E"), "{}", text(&s));
}

#[test]
fn rendezvous_loads_the_csi_pad() {
    let t = text(&at(
        Context::Rendezvous,
        32,
        display(6, 11, true, ["+00000", "+00000", "+00000"]),
    ));
    assert!(t.contains("V25E +00125E +00019E +03470E"), "{t}");
    let t = text(&at(
        Context::Rendezvous,
        32,
        display(6, 11, true, ["+00125", "+00019", "+03470"]),
    ));
    assert!(t.starts_with("p (PRO)"), "{t}");
    let t = text(&at(
        Context::Rendezvous,
        34,
        display(6, 55, true, ["+00001", "+00000", "+00000"]),
    ));
    assert!(t.contains("V25E +00001E +02660E +13000E"), "{t}");
}

#[test]
fn rendezvous_flies_each_burn_in_p41() {
    let mut guide = Guide::default();
    guide.update(&at(Context::Rendezvous, 32, idle()));
    let h = guide.update(&at(
        Context::Rendezvous,
        32,
        display(37, 0, true, ["", "", ""]),
    ));
    assert!(h.text.contains("41E"), "{}", h.text);
    let h = guide.update(&at(Context::Rendezvous, 0, idle()));
    assert!(h.text.contains("V37E41E"), "{}", h.text);
    let t = text(&at(
        Context::Rendezvous,
        41,
        display(37, 0, true, ["", "", ""]),
    ));
    assert!(t.contains("00E"), "{t}");
}

#[test]
fn rendezvous_nulls_the_largest_residual() {
    let t = text(&at(
        Context::Rendezvous,
        41,
        display(16, 85, true, ["+00123", "-00004", "+00010"]),
    ));
    assert!(t.contains("U (THC +X)"), "{t}");
    let t = text(&at(
        Context::Rendezvous,
        41,
        display(16, 85, true, ["+00001", "-00050", "+00010"]),
    ));
    assert!(t.contains("J (THC -Y)"), "{t}");
    let t = text(&at(
        Context::Rendezvous,
        41,
        display(16, 85, true, ["+00001", "+00001", "-00030"]),
    ));
    assert!(t.contains("K (THC -Z)"), "{t}");
    let t = text(&at(
        Context::Rendezvous,
        41,
        display(16, 85, true, ["+00001", "-00002", "+00000"]),
    ));
    assert!(t.starts_with("p (PRO)"), "{t}");
}

#[test]
fn rendezvous_brakes_after_the_fifth_burn() {
    let mut s = at(Context::Rendezvous, 20, idle());
    s.events.burns_flown = 5;
    assert!(text(&s).contains("I/K"), "{}", text(&s));
}

// ---------- Translunar (rows 28–36) ----------

fn pad() -> PadLoads {
    PadLoads {
        name: "evasive".into(),
        n33: ["+00004".into(), "+00040".into(), "+00100".into()],
        n81: ["+00051".into(), "+00000".into(), "+00195".into()],
    }
}

#[test]
fn translunar_watches_tli_then_jumps() {
    let s = at(Context::Translunar, 0, idle());
    let t = text(&s);
    assert_eq!(kind(&s), Kind::Watch);
    assert!(t.contains("V16N62E"), "{t}");
    let mut s = at(Context::Translunar, 0, idle());
    s.events.tli_over = true;
    s.jump = true;
    assert!(text(&s).starts_with("j "), "{}", text(&s));
}

#[test]
fn translunar_loads_the_pad_in_p30() {
    let mut s = at(Context::Translunar, 0, idle());
    s.events.tli_over = true;
    s.pad = Some(pad());
    assert!(text(&s).contains("V37E30E"), "{}", text(&s));
    let mut s = at(
        Context::Translunar,
        30,
        display(6, 33, true, ["+00000", "+00000", "+00000"]),
    );
    s.events.tli_over = true;
    s.pad = Some(pad());
    assert!(
        text(&s).contains("V25E +00004E +00040E +00100E"),
        "{}",
        text(&s)
    );
    s.display = display(6, 33, true, ["+00004", "+00040", "+00100"]);
    assert!(text(&s).starts_with("p (PRO)"), "{}", text(&s));
    s.display = display(6, 81, true, ["+00000", "+00000", "+00000"]);
    assert!(
        text(&s).contains("V25E +00051E +00000E +00195E"),
        "{}",
        text(&s)
    );
    s.display = display(37, 0, true, ["", "", ""]);
    assert!(text(&s).contains("40E"), "{}", text(&s));
}

#[test]
fn translunar_burn_answers() {
    for (verb, noun) in [(99, 40), (16, 40), (16, 85), (50, 25), (6, 42), (16, 45)] {
        let mut s = at(
            Context::Translunar,
            40,
            display(verb, noun, true, [" 00000", "", ""]),
        );
        s.events.tli_over = true;
        assert!(
            text(&s).starts_with("p (PRO)"),
            "V{verb}N{noun}: {}",
            text(&s)
        );
    }
}

#[test]
fn translunar_p52() {
    let mut s = at(Context::Translunar, 0, idle());
    s.events.tli_over = true;
    s.events.p52_due = true;
    assert!(text(&s).contains("V37E52E"), "{}", text(&s));
    let p52 = |d: Display| {
        let mut s = at(Context::Translunar, 52, d);
        s.events.tli_over = true;
        text(&s)
    };
    assert!(p52(display(4, 6, true, [" 00001", " 00003", ""])).starts_with("p (PRO)"));
    assert!(p52(display(4, 6, true, [" 00001", " 00001", ""])).contains("V22E3E"));
    assert!(p52(display(50, 25, true, [" 00015", "", ""])).starts_with("⏎ (ENTR)"));
    assert!(p52(display(50, 25, true, [" 00016", "", ""])).starts_with("p (PRO)"));
    assert!(p52(display(50, 25, true, [" 00014", "", ""])).starts_with("⏎ (ENTR)"));
    assert!(p52(display(1, 70, true, [" 00036", "", ""])).contains("y (optics CMC)"));
    assert!(p52(display(1, 70, true, [" 00000", "", ""])).contains("V21E36E"));
    let t = p52(display(51, 0, true, ["", "", ""]));
    assert!(
        t.contains("M (MARK)") && t.contains("B/N") && t.contains("G/T"),
        "{t}"
    );
    for noun in [71, 5, 93] {
        let verb = if noun == 71 { 1 } else { 6 };
        assert!(p52(display(verb, noun, true, ["", "", ""])).starts_with("p (PRO)"));
    }
}

// ---------- Entry (rows 37–44) ----------

#[test]
fn entry_flow() {
    let mut s = at(Context::Entry, 0, idle());
    s.jump = true;
    assert!(text(&s).starts_with("j "), "{}", text(&s));
    let s = at(Context::Entry, 0, idle());
    assert!(text(&s).contains("V37E61E"), "{}", text(&s));
    for noun in [61, 60, 63, 22] {
        let t = text(&at(
            Context::Entry,
            61,
            display(6, noun, true, ["", "", ""]),
        ));
        assert!(t.starts_with("p (PRO)"), "N{noun}: {t}");
    }
    let t = text(&at(
        Context::Entry,
        62,
        display(50, 25, true, [" 00041", "", ""]),
    ));
    assert!(
        t.starts_with("p (PRO)") && t.contains("service module"),
        "{t}"
    );
    let mut s = at(Context::Entry, 63, display(6, 64, false, ["", "", ""]));
    s.events.separated = true;
    s.jump = true;
    assert!(text(&s).starts_with("j "), "{}", text(&s));
    s.jump = false;
    assert_eq!(kind(&s), Kind::Watch);
    assert!(text(&s).contains("0.05 g"), "{}", text(&s));
    for program in [64, 65, 67] {
        let mut s = at(
            Context::Entry,
            program,
            display(16, 69, false, ["", "", ""]),
        );
        s.events.separated = true;
        assert_eq!(kind(&s), Kind::Watch);
    }
    let mut s = at(Context::Entry, 67, display(16, 67, true, ["", "", ""]));
    s.events.separated = true;
    assert!(text(&s).contains("drogues"), "{}", text(&s));
}

// ---------- Sandbox (row 45) and the computers (US4) ----------

#[test]
fn the_sandbox_suggests_verbs() {
    let t = text(&Situation::sandbox(idle()));
    assert!(t.contains("V16N36E"), "{t}");
    let t = text(&Situation::sandbox(display(16, 36, false, ["", "", ""])));
    assert!(t.contains("V35E"), "{t}");
}

#[test]
fn hints_depend_on_what_is_shown_only() {
    // The situation holds no computer: the same display gives the same hint, whichever computer
    // drew it. Check that the situations of every row are pure functions of their fields.
    for s in all_situations() {
        assert_eq!(text(&s), text(&s.clone()));
    }
}

/// One situation per row of contracts/hints.md, for the shared checks.
fn all_situations() -> Vec<Situation> {
    let mut all = vec![];
    let contexts = [
        A11,
        Context::Descent(Mission::Apollo12),
        Context::Descent(Mission::Apollo14),
        Context::Ascent,
        Context::Rendezvous,
        Context::Translunar,
        Context::Entry,
        Context::Sandbox,
    ];
    let displays = [
        idle(),
        display(99, 62, true, ["", "", ""]),
        display(6, 61, true, ["", "", ""]),
        display(50, 25, true, [" 00014", "", ""]),
        display(50, 25, true, [" 00041", "", ""]),
        display(50, 18, true, ["", "", ""]),
        display(6, 64, true, ["", "", ""]),
        display(6, 76, true, ["+00000", "", ""]),
        display(6, 33, true, ["+00000", "+00000", "+00000"]),
        display(6, 81, true, ["+00000", "+00000", "+00000"]),
        display(16, 85, true, ["+00123", "-00004", "+00010"]),
        display(37, 0, true, ["", "", ""]),
        display(51, 0, true, ["", "", ""]),
        display(16, 67, true, ["", "", ""]),
    ];
    for context in contexts {
        for program in [0, 12, 20, 30, 32, 41, 52, 61, 63, 64, 66, 67, 71] {
            for d in displays {
                for (burning, over, landed) in [
                    (false, false, false),
                    (true, false, false),
                    (false, true, false),
                    (false, false, true),
                ] {
                    let mut s = at(context, program, d);
                    s.pad = Some(pad());
                    s.events.burning = burning;
                    s.events.over = over;
                    s.events.landed = landed;
                    s.events.tli_over = true;
                    s.get = get(125, 30, 0);
                    all.push(s);
                }
            }
        }
    }
    all
}

// ---------- Lunar orbit insertion (APS-122) ----------

#[test]
fn lunar_orbit_loads_the_loi_pad_then_jumps_around_the_moon() {
    let mut s = at(Context::LunarOrbit, 0, idle());
    s.events.tli_over = true;
    s.pad = Some(PadLoads {
        name: "LOI-1".into(),
        ..pad()
    });
    let t = text(&s);
    assert!(t.contains("V37E30E") && t.contains("LOI-1"), "{t}");
    // The PAD's loads and the burn's answers are the translunar ones.
    s.program = 30;
    s.display = display(6, 81, true, ["+00000", "+00000", "+00000"]);
    assert!(text(&s).contains("V25E +00051E"), "{}", text(&s));
    // Coasting after the burn: the jump names lunar events, never the P52.
    let mut s = at(Context::LunarOrbit, 0, idle());
    s.events.tli_over = true;
    s.jump = true;
    let t = text(&s);
    assert!(
        t.starts_with("j ") && t.contains("LOI-2") && !t.contains("P52"),
        "{t}"
    );
    s.jump = false;
    assert!(text(&s).contains("Moon"), "{}", text(&s));
}

#[test]
fn undocking_loads_the_doi_pad_flies_p40_and_throttles_up() {
    let mut s = at(Context::Undocking, 0, idle());
    s.jump = true;
    assert!(text(&s).starts_with("j "), "{}", text(&s));
    s.pad = Some(PadLoads::new(
        "DOI",
        Duration::from_secs(365_774),
        [-75.8, 0.0, 9.8],
    ));
    let t = text(&s);
    assert!(t.contains("V37E30E") && t.contains("DOI"), "{t}");
    s.program = 30;
    s.display = display(6, 81, true, ["+00000", "+00000", "+00000"]);
    assert!(
        text(&s).contains("V25E -00758E +00000E +00098E"),
        "{}",
        text(&s)
    );
    s.display = display(37, 0, true, ["", "", ""]);
    assert!(text(&s).starts_with("00E"), "{}", text(&s));
    s.program = 40;
    s.display = display(99, 40, true, ["", "", ""]);
    assert!(text(&s).contains("throttle"), "{}", text(&s));
    s.display = display(6, 40, false, ["", "", ""]);
    s.events.burning = true;
    assert!(text(&s).starts_with("]"), "{}", text(&s));
    s.events.burning = false;
    s.display = display(16, 85, true, ["+00012", "+00001", "-00003"]);
    assert!(text(&s).contains("U (THC +X)"), "{}", text(&s));
}

#[test]
fn the_surface_flies_p57_with_the_aot_and_jumps_between_alignments() {
    let aim = SurfaceAim {
        option: 3,
        technique: 2,
        star: Some((10, 6)),
        detent: 2,
        counters: (0, 0),
        on_star: None,
        coarse: true,
        ..SurfaceAim::default()
    };
    let mut s = at(Context::Surface, 0, idle());
    s.events.surface = Some(aim);
    s.jump = true;
    assert!(text(&s).starts_with("j "), "{}", text(&s));
    s.jump = false;
    assert!(text(&s).starts_with("V37E57E"), "{}", text(&s));
    s.program = 57;
    s.display = display(4, 6, true, [" 00001", " 00004", ""]);
    assert!(text(&s).starts_with("V22E 3E"), "{}", text(&s));
    s.display = display(5, 6, true, [" 00010", " 00002", " 00100"]);
    assert!(text(&s).starts_with("p (PRO)"), "{}", text(&s));
    s.display = display(1, 70, true, [" 00000", "", ""]);
    let t = text(&s);
    assert!(t.starts_with("V21E 12E") && t.contains("Rigel"), "{t}");
    s.display = display(1, 71, true, [" 00000", "", ""]);
    assert!(text(&s).starts_with("V21E 612E"), "{}", text(&s));
    // V54N71: the detent first, then the counters, then MARK.
    s.display = display(54, 71, true, [" 00612", "", ""]);
    assert!(text(&s).starts_with("y ") && text(&s).contains("detent 6"));
    let mut on = aim;
    on.detent = 6;
    on.on_star = Some((5_619, 20_065));
    s.events.surface = Some(on);
    let t = text(&s);
    assert!(
        t.contains("B N the cursor to 56.19") && t.contains("MARK"),
        "{t}"
    );
    on.counters = (5_619, 20_065);
    s.events.surface = Some(on);
    assert!(text(&s).starts_with("M (MARK X)"), "{}", text(&s));
    // Marked: the readings to load.
    on.marked = true;
    s.events.surface = Some(on);
    s.display = display(6, 79, true, ["+05619", "+20065", "+00006"]);
    assert!(text(&s).starts_with("V24E +05619E +20065E"), "{}", text(&s));
    s.display = display(50, 25, true, [" 00014", "", ""]);
    assert!(text(&s).starts_with("⏎ (ENTR)"), "{}", text(&s));
    s.display = display(6, 89, true, ["+00071", "+11854", "-00161"]);
    assert!(text(&s).starts_with("V34E"), "{}", text(&s));
    // The lift-off alignment: TALIGN is the ascent's TIG.
    let mut lift_off = aim;
    lift_off.option = 4;
    lift_off.technique = 3;
    s.events.surface = Some(lift_off);
    s.display = display(6, 34, true, ["+00123", "+00031", "+00000"]);
    assert!(text(&s).starts_with("V25E +00124E +00022E +00000E"));
}

#[test]
fn the_launch_is_watched_then_the_orbit_checked_and_the_platform_aligned() {
    // On the pad, then the boost: watched; P02 still after 10 s asks for the backup.
    let pad = at(Context::Launch, 2, idle());
    assert!(text(&pad).contains("lift-off discrete"), "{}", text(&pad));
    let late = Situation {
        get: get(0, 0, 12),
        ..pad.clone()
    };
    assert!(text(&late).starts_with("V75E"), "{}", text(&late));
    let boost = at(
        Context::Launch,
        11,
        display(6, 62, false, ["+09683", "+01972", "+00518"]),
    );
    assert_eq!(kind(&boost), Kind::Watch);
    assert!(text(&boost).contains("Saturn V flies itself"));
    // In orbit: V82 first, PRO on its flashing V16N44.
    let inserted = Events {
        inserted: true,
        tli_over: true,
        ..Events::default()
    };
    let orbit = Situation {
        events: inserted,
        ..boost.clone()
    };
    assert!(text(&orbit).starts_with("V82E"), "{}", text(&orbit));
    let r30 = Situation {
        display: display(16, 44, true, ["+01031", "+01017", "-5959"]),
        ..orbit.clone()
    };
    assert!(
        text(&r30).contains("PRO") || text(&r30).starts_with("p (PRO)"),
        "{}",
        text(&r30)
    );
    // Checked: the jumps, then the P52 on Menkent and Nunki once due.
    let checked = Situation {
        events: Events {
            orbit_checked: true,
            ..inserted
        },
        jump: true,
        ..orbit.clone()
    };
    assert!(text(&checked).starts_with("j jumps"), "{}", text(&checked));
    // The fast-forward is offered beside the jump (APS-125).
    assert!(
        text(&checked).ends_with("· > fast-forwards"),
        "{}",
        text(&checked)
    );
    let due = Situation {
        events: Events {
            p52_due: true,
            ..checked.events
        },
        ..checked.clone()
    };
    assert_eq!(
        text(&due),
        "V37E52E — align the platform on Menkent and Nunki (P52)"
    );
    let star = Situation {
        display: display(1, 70, true, ["+00000", "", ""]),
        program: 52,
        ..due.clone()
    };
    assert!(
        text(&star).starts_with("V21E30E for Menkent"),
        "{}",
        text(&star)
    );
}
