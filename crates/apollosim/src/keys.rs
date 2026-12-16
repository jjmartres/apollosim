//! The key bindings: one table from which the key handling, the help overlay, the footer and the
//! Keys section of `--help` are all derived, so that they cannot disagree.
//!
//! A binding can depend on the focus: `+` and `-` change the time warp when the window has the
//! focus, and press the DSKY sign keys when the DSKY has it.

use apollosim_agc::dsky::Key;
use apollosim_tui::{
    layout::View,
    widgets::{Hint, Section},
};
use crossterm::event::KeyCode;

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Pause,
    Faster,
    Slower,
    View,
    Theme,
    Help,
    /// Opens the verb/noun reference.
    Reference,
    Quit,
    /// Presses a DSKY key.
    Dsky(Key),
    /// Presses the DSKY digit key typed (`0`–`9`).
    DskyDigit,
}

/// Which focus a binding (or a footer entry) applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    /// Whatever has the focus.
    Any,
    /// Only when the window has the focus.
    Window,
    /// Only when the DSKY has the focus.
    Dsky,
}

impl Focus {
    /// Whether this applies when `view` has the focus.
    pub fn includes(self, view: View) -> bool {
        match self {
            Self::Any => true,
            Self::Window => view == View::Window,
            Self::Dsky => view == View::Dsky,
        }
    }
}

/// A footer entry: key, label, priority (kept longest when highest) and when it is shown.
pub type Footer = (&'static str, &'static str, u8, Focus);

/// One key binding.
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    /// The context heading it is listed under.
    pub context: &'static str,
    /// The keys as shown in the help.
    pub keys: &'static str,
    /// What they do.
    pub text: &'static str,
    /// The footer entry, or `None` if not in the footer.
    pub footer: Option<Footer>,
    /// When the binding applies.
    pub focus: Focus,
    /// The key codes that trigger it.
    pub codes: &'static [KeyCode],
    pub action: Action,
}

const fn bind(
    context: &'static str,
    keys: &'static str,
    text: &'static str,
    footer: Option<Footer>,
    focus: Focus,
    codes: &'static [KeyCode],
    action: Action,
) -> Binding {
    Binding {
        context,
        keys,
        text,
        footer,
        focus,
        codes,
        action,
    }
}

use Focus::{Any, Dsky, Window};
use KeyCode::{Char, Enter, Esc, Tab};

/// Every key binding, in the order shown.
pub const BINDINGS: &[Binding] = &[
    bind(
        "Mission",
        "space",
        "Pause or resume the mission clock",
        Some(("space", "pause", 5, Window)),
        Any,
        &[Char(' ')],
        Action::Pause,
    ),
    bind(
        "Mission",
        "+ or =",
        "Time warp up: x1, x2, x5, x10 (when the window has the focus)",
        Some(("+/-", "warp", 4, Window)),
        Window,
        // `=` is `+` without Shift on most layouts.
        &[Char('+'), Char('=')],
        Action::Faster,
    ),
    bind(
        "Mission",
        "-",
        "Time warp down (when the window has the focus)",
        None,
        Window,
        &[Char('-')],
        Action::Slower,
    ),
    bind(
        "DSKY",
        "v",
        "VERB",
        Some(("v", "verb", 6, Dsky)),
        Any,
        &[Char('v')],
        Action::Dsky(Key::Verb),
    ),
    bind(
        "DSKY",
        "n",
        "NOUN",
        Some(("n", "noun", 6, Dsky)),
        Any,
        &[Char('n')],
        Action::Dsky(Key::Noun),
    ),
    bind(
        "DSKY",
        "0-9",
        "Digit keys",
        Some(("0-9 ±", "keys", 6, Dsky)),
        Any,
        &[
            Char('0'),
            Char('1'),
            Char('2'),
            Char('3'),
            Char('4'),
            Char('5'),
            Char('6'),
            Char('7'),
            Char('8'),
            Char('9'),
        ],
        Action::DskyDigit,
    ),
    bind(
        "DSKY",
        "+ or =",
        "+ key (when the DSKY has the focus)",
        None,
        Dsky,
        &[Char('+'), Char('=')],
        Action::Dsky(Key::Plus),
    ),
    bind(
        "DSKY",
        "-",
        "- key (when the DSKY has the focus)",
        None,
        Dsky,
        &[Char('-')],
        Action::Dsky(Key::Minus),
    ),
    bind(
        "DSKY",
        "Enter",
        "ENTR",
        Some(("⏎", "entr", 5, Dsky)),
        Any,
        &[Enter],
        Action::Dsky(Key::Entr),
    ),
    bind(
        "DSKY",
        "c",
        "CLR",
        None,
        Any,
        &[Char('c')],
        Action::Dsky(Key::Clr),
    ),
    bind(
        "DSKY",
        "p",
        "PRO (proceed)",
        Some(("p", "pro", 5, Dsky)),
        Any,
        &[Char('p')],
        Action::Dsky(Key::Pro),
    ),
    bind(
        "DSKY",
        "k",
        "KEY REL",
        None,
        Any,
        &[Char('k')],
        Action::Dsky(Key::KeyRel),
    ),
    bind(
        "DSKY",
        "r",
        "RSET",
        Some(("r", "rset", 4, Dsky)),
        Any,
        &[Char('r')],
        Action::Dsky(Key::Rset),
    ),
    bind(
        "View",
        "tab",
        "Window or DSKY: shown (compact layout) or focused (full)",
        Some(("tab", "view", 7, Any)),
        Any,
        &[Tab],
        Action::View,
    ),
    bind(
        "View",
        "t",
        "Next colour theme, saved for the next start",
        Some(("t", "theme", 2, Window)),
        Any,
        &[Char('t')],
        Action::Theme,
    ),
    bind(
        "General",
        "/",
        "Verb, noun and program reference: type to filter, arrows scroll, Esc closes",
        Some(("/", "ref", 3, Any)),
        Any,
        &[Char('/')],
        Action::Reference,
    ),
    bind(
        "General",
        "?",
        "Show or hide this help",
        Some(("?", "help", 9, Any)),
        Any,
        &[Char('?')],
        Action::Help,
    ),
    bind(
        "General",
        "q or Esc",
        "Quit (Esc closes the help first)",
        Some(("q", "quit", 8, Any)),
        Any,
        &[Char('q'), Esc],
        Action::Quit,
    ),
];

/// The footer entry shown while the help is open, besides quit.
pub const CLOSE: Hint<'static> = Hint {
    key: "?/esc",
    label: "close",
    priority: 9,
};

/// The footer while the reference is open: its own keys.
pub const REFERENCE_FOOTER: [Hint<'static>; 3] = [
    Hint {
        key: "type",
        label: "filter",
        priority: 9,
    },
    Hint {
        key: "↑↓",
        label: "scroll",
        priority: 8,
    },
    Hint {
        key: "esc",
        label: "close",
        priority: 9,
    },
];

/// The mission select screen's own keys, listed first in the help (APS-71).
pub const SELECT_ROWS: [(&str, &str); 2] = [
    (
        "↑↓ or k j",
        "Choose a mission phase (on the mission select screen)",
    ),
    ("Enter", "Launch it (phases coming soon cannot be launched)"),
];

/// The footer of the mission select screen.
pub const SELECT_FOOTER: [Hint<'static>; 5] = [
    Hint {
        key: "↑↓",
        label: "select",
        priority: 9,
    },
    Hint {
        key: "⏎",
        label: "launch",
        priority: 9,
    },
    Hint {
        key: "t",
        label: "theme",
        priority: 6,
    },
    Hint {
        key: "?",
        label: "help",
        priority: 7,
    },
    Hint {
        key: "q",
        label: "quit",
        priority: 8,
    },
];

/// The action bound to `code` when `focus` has the focus, if any. A digit resolves to its DSKY
/// key.
pub fn action(code: KeyCode, focus: View) -> Option<Action> {
    let action = BINDINGS
        .iter()
        .find(|b| b.focus.includes(focus) && b.codes.contains(&code))?
        .action;
    Some(match (action, code) {
        (Action::DskyDigit, Char(c)) => {
            Action::Dsky(Key::Digit(u8::try_from(c.to_digit(10)?).ok()?))
        }
        (action, _) => action,
    })
}

/// The bindings grouped by context, in order, for the help overlay.
pub fn sections() -> Vec<Section<'static>> {
    let mut sections: Vec<Section<'static>> = vec![Section {
        heading: "Mission select",
        rows: SELECT_ROWS.to_vec(),
    }];
    for b in BINDINGS {
        match sections.iter_mut().find(|s| s.heading == b.context) {
            Some(section) => section.rows.push((b.keys, b.text)),
            None => sections.push(Section {
                heading: b.context,
                rows: vec![(b.keys, b.text)],
            }),
        }
    }
    sections
}

/// The Keys section of `--help`: one line per binding under a heading per context.
pub fn help_text() -> String {
    let mut text = String::from("Keys:\n");
    for section in sections() {
        text += &format!("  {}:\n", section.heading);
        for (keys, action) in section.rows {
            text += &format!("    {keys:<13}{action}\n");
        }
    }
    text
}

/// The footer entries for `focus`: the bindings marked for the footer, or, with the help open,
/// how to close it and how to quit.
pub fn footer(help_open: bool, focus: View) -> Vec<Hint<'static>> {
    let mut hints = if help_open { vec![CLOSE] } else { vec![] };
    hints.extend(
        BINDINGS
            .iter()
            .filter(|b| !help_open || b.action == Action::Quit)
            .filter_map(|b| b.footer)
            .filter(|&(.., when)| help_open || when.includes(focus))
            .map(|(key, label, priority, _)| Hint {
                key,
                label,
                priority,
            }),
    );
    hints
}

#[cfg(test)]
mod tests {
    use super::*;
    use apollosim_agc::dsky::Key;

    const FOCUSES: [View; 2] = [View::Window, View::Dsky];

    #[test]
    fn no_code_is_bound_twice_for_one_focus() {
        for focus in FOCUSES {
            let mut seen = vec![];
            for b in BINDINGS.iter().filter(|b| b.focus.includes(focus)) {
                assert!(
                    !b.codes.is_empty() && !b.keys.is_empty() && !b.text.is_empty(),
                    "{b:?}"
                );
                for code in b.codes {
                    assert!(!seen.contains(code), "{code:?} bound twice for {focus:?}");
                    seen.push(*code);
                }
            }
        }
    }

    #[test]
    fn every_action_and_every_dsky_key_has_a_binding() {
        for a in [
            Action::Pause,
            Action::Faster,
            Action::Slower,
            Action::View,
            Action::Theme,
            Action::Help,
            Action::Quit,
        ] {
            assert!(BINDINGS.iter().any(|b| b.action == a), "{a:?}");
        }
        for key in Key::ALL {
            let reached = FOCUSES.iter().any(|&focus| {
                BINDINGS.iter().any(|b| {
                    b.codes
                        .iter()
                        .any(|&code| action(code, focus) == Some(Action::Dsky(key)))
                })
            });
            assert!(reached, "{key:?}");
        }
    }

    #[test]
    fn the_documented_keys() {
        use KeyCode::{Char, Enter, Esc, Tab};
        let both = |code, a| {
            for focus in FOCUSES {
                assert_eq!(action(code, focus), Some(a), "{code:?} {focus:?}");
            }
        };
        both(Char(' '), Action::Pause);
        both(Tab, Action::View);
        both(Char('t'), Action::Theme);
        both(Char('?'), Action::Help);
        both(Char('q'), Action::Quit);
        both(Esc, Action::Quit);
        both(Char('v'), Action::Dsky(Key::Verb));
        both(Char('n'), Action::Dsky(Key::Noun));
        both(Enter, Action::Dsky(Key::Entr));
        both(Char('c'), Action::Dsky(Key::Clr));
        both(Char('p'), Action::Dsky(Key::Pro));
        both(Char('k'), Action::Dsky(Key::KeyRel));
        both(Char('r'), Action::Dsky(Key::Rset));
        for n in 0..=9u8 {
            both(Char(char::from(b'0' + n)), Action::Dsky(Key::Digit(n)));
        }
        assert_eq!(action(Char('x'), View::Window), None);
    }

    #[test]
    fn plus_and_minus_follow_the_focus() {
        use KeyCode::Char;
        for (code, warp, sign) in [
            (Char('+'), Action::Faster, Key::Plus),
            (Char('='), Action::Faster, Key::Plus),
            (Char('-'), Action::Slower, Key::Minus),
        ] {
            assert_eq!(action(code, View::Window), Some(warp));
            assert_eq!(action(code, View::Dsky), Some(Action::Dsky(sign)));
        }
    }

    #[test]
    fn sections_group_by_context_in_order() {
        let s = sections();
        let headings: Vec<_> = s.iter().map(|s| s.heading).collect();
        assert_eq!(
            headings,
            ["Mission select", "Mission", "DSKY", "View", "General"]
        );
        assert_eq!(s[0].rows, SELECT_ROWS);
        assert_eq!(
            s.iter().map(|s| s.rows.len()).sum::<usize>(),
            BINDINGS.len() + SELECT_ROWS.len()
        );
        for b in BINDINGS {
            let section = s.iter().find(|s| s.heading == b.context).unwrap();
            assert!(section.rows.contains(&(b.keys, b.text)));
        }
        let dsky = &s[2];
        assert!(
            dsky.rows
                .iter()
                .any(|(_, text)| text.contains("when the DSKY has the focus"))
        );
    }

    #[test]
    fn help_text_has_a_line_per_binding() {
        let text = help_text();
        for heading in ["Mission select:", "Mission:", "DSKY:", "View:", "General:"] {
            assert!(
                text.contains(&format!("\n  {heading}\n")),
                "{heading}\n{text}"
            );
        }
        for b in BINDINGS {
            assert_eq!(
                text.lines()
                    .filter(|l| l.trim_start().starts_with(b.keys) && l.ends_with(b.text))
                    .count(),
                1,
                "{b:?}\n{text}"
            );
        }
        assert!(text.starts_with("Keys:\n"));
        assert!(
            text.contains("    ↑↓ or k j    Choose a mission phase"),
            "{text}"
        );
    }

    #[test]
    fn footer_by_focus_and_help() {
        let entries = |open, focus| {
            footer(open, focus)
                .iter()
                .map(|h| format!("{} {}", h.key, h.label))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            entries(false, View::Window),
            [
                "space pause",
                "+/- warp",
                "tab view",
                "t theme",
                "/ ref",
                "? help",
                "q quit"
            ]
        );
        assert_eq!(
            entries(false, View::Dsky),
            [
                "v verb",
                "n noun",
                "0-9 ± keys",
                "⏎ entr",
                "p pro",
                "r rset",
                "tab view",
                "/ ref",
                "? help",
                "q quit"
            ]
        );
        for focus in FOCUSES {
            assert_eq!(entries(true, focus), ["?/esc close", "q quit"]);
            // Help and quit are kept longest.
            let f = footer(false, focus);
            let n = f.len();
            let min_kept = f[n - 2].priority.min(f[n - 1].priority);
            assert!(f[..n - 2].iter().all(|h| h.priority < min_kept));
        }
    }
}
