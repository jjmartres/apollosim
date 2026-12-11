//! The key bindings: one table from which the key handling, the help overlay, the footer and the
//! Keys section of `--help` are all derived, so that they cannot disagree.

use apollosim_tui::widgets::{Hint, Section};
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
    Quit,
}

impl Action {
    /// Every action, for tests.
    #[cfg(test)]
    pub const ALL: [Self; 7] = [
        Self::Pause,
        Self::Faster,
        Self::Slower,
        Self::View,
        Self::Theme,
        Self::Help,
        Self::Quit,
    ];
}

/// One key binding.
#[derive(Clone, Copy, Debug)]
pub struct Binding {
    /// The context heading it is listed under.
    pub context: &'static str,
    /// The keys as shown in the help.
    pub keys: &'static str,
    /// What they do.
    pub text: &'static str,
    /// The footer entry (key and label) and its priority, or `None` if not in the footer.
    pub footer: Option<(&'static str, &'static str, u8)>,
    /// The key codes that trigger it.
    pub codes: &'static [KeyCode],
    pub action: Action,
}

/// Every key binding, in the order shown.
pub const BINDINGS: &[Binding] = &[
    Binding {
        context: "Mission",
        keys: "space",
        text: "Pause or resume the mission clock",
        footer: Some(("space", "pause", 5)),
        codes: &[KeyCode::Char(' ')],
        action: Action::Pause,
    },
    Binding {
        context: "Mission",
        keys: "+ or =",
        text: "Time warp up: x1, x2, x5, x10",
        footer: Some(("+/-", "warp", 4)),
        // `=` is `+` without Shift on most layouts.
        codes: &[KeyCode::Char('+'), KeyCode::Char('=')],
        action: Action::Faster,
    },
    Binding {
        context: "Mission",
        keys: "-",
        text: "Time warp down",
        footer: None,
        codes: &[KeyCode::Char('-')],
        action: Action::Slower,
    },
    Binding {
        context: "View",
        keys: "tab",
        text: "Window or DSKY: shown (compact layout) or focused (full)",
        footer: Some(("tab", "view", 3)),
        codes: &[KeyCode::Tab],
        action: Action::View,
    },
    Binding {
        context: "View",
        keys: "t",
        text: "Next colour theme, saved for the next start",
        footer: Some(("t", "theme", 2)),
        codes: &[KeyCode::Char('t')],
        action: Action::Theme,
    },
    Binding {
        context: "General",
        keys: "?",
        text: "Show or hide this help",
        footer: Some(("?", "help", 9)),
        codes: &[KeyCode::Char('?')],
        action: Action::Help,
    },
    Binding {
        context: "General",
        keys: "q or Esc",
        text: "Quit (Esc closes the help first)",
        footer: Some(("q", "quit", 8)),
        codes: &[KeyCode::Char('q'), KeyCode::Esc],
        action: Action::Quit,
    },
];

/// The footer entry shown while the help is open, besides quit.
pub const CLOSE: Hint<'static> = Hint {
    key: "?/esc",
    label: "close",
    priority: 9,
};

/// The action bound to `code`, if any.
pub fn action(code: KeyCode) -> Option<Action> {
    BINDINGS
        .iter()
        .find(|b| b.codes.contains(&code))
        .map(|b| b.action)
}

/// The bindings grouped by context, in order, for the help overlay.
pub fn sections() -> Vec<Section<'static>> {
    let mut sections: Vec<Section<'static>> = vec![];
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

/// The footer entries: the bindings marked for the footer, or, with the help open, how to close
/// it and how to quit.
pub fn footer(help_open: bool) -> Vec<Hint<'static>> {
    let mut hints = if help_open { vec![CLOSE] } else { vec![] };
    hints.extend(
        BINDINGS
            .iter()
            .filter(|b| !help_open || b.action == Action::Quit)
            .filter_map(|b| b.footer)
            .map(|(key, label, priority)| Hint {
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

    #[test]
    fn every_binding_has_codes_and_no_code_is_bound_twice() {
        let mut seen = vec![];
        for b in BINDINGS {
            assert!(
                !b.codes.is_empty() && !b.keys.is_empty() && !b.text.is_empty(),
                "{b:?}"
            );
            for code in b.codes {
                assert!(!seen.contains(code), "{code:?} bound twice");
                seen.push(*code);
            }
        }
    }

    #[test]
    fn every_action_has_a_binding_and_codes_map_to_it() {
        for a in Action::ALL {
            assert!(BINDINGS.iter().any(|b| b.action == a), "{a:?}");
        }
        for b in BINDINGS {
            for &code in b.codes {
                assert_eq!(action(code), Some(b.action));
            }
        }
        assert_eq!(action(KeyCode::Char('x')), None);
        assert_eq!(action(KeyCode::Enter), None);
    }

    #[test]
    fn the_documented_keys() {
        use KeyCode::{Char, Esc, Tab};
        for (code, a) in [
            (Char(' '), Action::Pause),
            (Char('+'), Action::Faster),
            (Char('='), Action::Faster),
            (Char('-'), Action::Slower),
            (Tab, Action::View),
            (Char('t'), Action::Theme),
            (Char('?'), Action::Help),
            (Char('q'), Action::Quit),
            (Esc, Action::Quit),
        ] {
            assert_eq!(action(code), Some(a), "{code:?}");
        }
    }

    #[test]
    fn sections_group_by_context_in_order() {
        let s = sections();
        let headings: Vec<_> = s.iter().map(|s| s.heading).collect();
        assert_eq!(headings, ["Mission", "View", "General"]);
        assert_eq!(
            s.iter().map(|s| s.rows.len()).sum::<usize>(),
            BINDINGS.len()
        );
        for b in BINDINGS {
            let section = s.iter().find(|s| s.heading == b.context).unwrap();
            assert!(section.rows.contains(&(b.keys, b.text)));
        }
    }

    #[test]
    fn help_text_has_a_line_per_binding() {
        let text = help_text();
        for heading in ["Mission:", "View:", "General:"] {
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
    }

    #[test]
    fn footer_in_both_states() {
        let entries = |open| {
            footer(open)
                .iter()
                .map(|h| format!("{} {}", h.key, h.label))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            entries(false),
            [
                "space pause",
                "+/- warp",
                "tab view",
                "t theme",
                "? help",
                "q quit"
            ]
        );
        assert_eq!(entries(true), ["?/esc close", "q quit"]);
        // Help and quit are kept longest.
        let f = footer(false);
        let min_kept = f[4].priority.min(f[5].priority);
        assert!(f[..4].iter().all(|h| h.priority < min_kept));
    }
}
