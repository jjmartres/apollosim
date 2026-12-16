//! [`DebuggerPanel`]: the emulated computer laid open (APS-88): its state, its registers, the
//! banks selected, and the Luminary099 listing around the instruction about to run, with the
//! breakpoints.

use apollosim_agc::emulator::{
    Computer, Location,
    debug::{SourceLine, SourceMap},
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Widget},
};

use crate::{theme::Theme, widgets::Panel};

/// The debugger: a status line, the registers, the source file and line, the listing around the
/// next instruction (`▶`, breakpoints `●`), the breakpoints, and a line for what is typed or the
/// last notice.
///
/// It fills the area it is given and clears what is under it. Without an emulated computer it
/// says the debugger needs Luminary099.
#[derive(Clone, Copy, Debug)]
pub struct DebuggerPanel<'a> {
    theme: &'a Theme,
    computer: Option<&'a Computer>,
    source: &'a SourceMap,
    input: Option<&'a str>,
    notice: Option<&'a str>,
}

impl<'a> DebuggerPanel<'a> {
    /// The panel for `computer` (none: the simplified computer flies), its listing `source`.
    pub fn new(theme: &'a Theme, computer: Option<&'a Computer>, source: &'a SourceMap) -> Self {
        Self {
            theme,
            computer,
            source,
            input: None,
            notice: None,
        }
    }

    /// What is being typed: an address or a label to set a breakpoint at.
    #[must_use]
    pub fn input(mut self, input: Option<&'a str>) -> Self {
        self.input = input;
        self
    }

    /// One line for the player, below the breakpoints.
    #[must_use]
    pub fn notice(mut self, notice: Option<&'a str>) -> Self {
        self.notice = notice;
        self
    }

    /// The lines above the listing.
    fn head(&self, c: &Computer) -> Vec<Line<'static>> {
        let t = self.theme;
        let cpu = c.cpu();
        let label = Style::new().fg(t.overlay1);
        let value = Style::new().fg(t.text).add_modifier(Modifier::BOLD);
        let status = if c.halted() {
            Span::styled(
                "HALTED",
                Style::new().fg(t.peach).add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(
                "RUNNING",
                Style::new().fg(t.green).add_modifier(Modifier::BOLD),
            )
        };
        let at = c
            .location()
            .map_or_else(|| "erasable".to_owned(), |l| l.to_string());
        let register = |name: &str, text: String| {
            [
                Span::styled(format!("{name} "), label),
                Span::styled(format!("{text}  "), value),
            ]
        };
        let flag = |name: &'static str, on: bool| {
            Span::styled(
                format!("{name}  "),
                if on {
                    Style::new().fg(t.yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(t.surface2)
                },
            )
        };
        let mut lines = vec![
            Line::from(vec![
                status,
                Span::styled(format!(" at {at}"), value),
                Span::styled(
                    format!(
                        "   FB {:02o}  EB {:o}   {} instructions",
                        cpu.fixed_bank(),
                        cpu.erasable_bank(),
                        cpu.instructions()
                    ),
                    label,
                ),
            ]),
            Line::from(
                [
                    register("A", format!("{:06o}", cpu.a())),
                    register("L", format!("{:05o}", cpu.l())),
                    register("Q", format!("{:06o}", cpu.q())),
                    register("Z", format!("{:04o}", cpu.z())),
                    register("B", format!("{:06o}", cpu.b())),
                ]
                .concat(),
            ),
            Line::from(vec![
                flag("EXTEND", cpu.extracode()),
                flag("INHINT", cpu.inhibited()),
                flag("RUPT", cpu.in_interrupt()),
                Span::styled(format!("restarts {}", cpu.restarts()), label),
            ]),
        ];
        let line = c
            .location()
            .and_then(|l| self.source.line(l.bank, l.offset));
        lines.push(Line::from(Span::styled(
            line.map_or_else(
                || "no source line here".to_owned(),
                |l| format!("{}.agc:{}", self.source.file(l), l.line),
            ),
            Style::new().fg(t.sapphire),
        )));
        lines
    }

    /// The listing around the next instruction, `rows` high.
    fn listing(&self, c: &Computer, rows: usize) -> Vec<Line<'static>> {
        let t = self.theme;
        let Some(here) = c
            .location()
            .and_then(|l| self.source.index(l.bank, l.offset))
        else {
            return vec![];
        };
        let all = self.source.lines();
        let first = here
            .saturating_sub(rows / 3)
            .min(all.len().saturating_sub(rows));
        let marked = |l: &SourceLine| {
            (0..l.words.len()).any(|i| {
                c.breakpoints().contains(&Location {
                    bank: l.bank,
                    offset: l.offset + i,
                })
            })
        };
        all.iter()
            .enumerate()
            .skip(first)
            .take(rows)
            .map(|(i, l)| {
                let current = i == here;
                let text = if current {
                    Style::new().fg(t.text).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(t.subtext0)
                };
                let words: Vec<_> = l.words.iter().map(|w| format!("{w:05o}")).collect();
                Line::from(vec![
                    Span::styled(if current { "▶" } else { " " }, Style::new().fg(t.peach)),
                    Span::styled(if marked(l) { "●" } else { " " }, Style::new().fg(t.red)),
                    Span::styled(format!("{:>8} ", l.address()), Style::new().fg(t.overlay1)),
                    Span::styled(
                        format!("{:<12}", words.join(" ")),
                        Style::new().fg(t.lavender),
                    ),
                    Span::styled(l.text.clone(), text),
                ])
            })
            .collect()
    }

    /// The breakpoints line and the input or notice line.
    fn foot(&self, c: &Computer) -> Vec<Line<'static>> {
        let t = self.theme;
        let points: Vec<_> = c.breakpoints().iter().map(ToString::to_string).collect();
        let mut lines = vec![Line::from(vec![
            Span::styled("breakpoints ", Style::new().fg(t.overlay1)),
            Span::styled(
                if points.is_empty() {
                    "none".to_owned()
                } else {
                    points.join(" ")
                },
                Style::new().fg(t.red),
            ),
        ])];
        lines.push(match (self.input, self.notice) {
            (Some(input), _) => Line::from(vec![
                Span::styled(
                    "break at ",
                    Style::new().fg(t.lavender).add_modifier(Modifier::BOLD),
                ),
                Span::styled(input.to_owned(), Style::new().fg(t.text)),
                Span::styled("▏", Style::new().fg(t.rosewater)),
            ]),
            (None, Some(notice)) => {
                Line::from(Span::styled(notice.to_owned(), Style::new().fg(t.peach)))
            }
            (None, None) => Line::from(""),
        });
        lines
    }
}

impl Widget for DebuggerPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let area = area.intersection(buf.area);
        Clear.render(area, buf);
        let t = self.theme;
        let panel = Panel::new(t, "AGC debugger").accent(t.peach).focused(true);
        let inner = panel.block().inner(area);
        panel.render(area, buf);
        let inner = Rect {
            x: inner.x.saturating_add(1),
            width: inner.width.saturating_sub(2),
            ..inner
        }
        .intersection(inner);
        let Some(c) = self.computer else {
            let lines = vec![
                Line::from("The debugger runs on the emulated computer."),
                Line::from("Choose Luminary099 with c on the mission select screen."),
            ];
            Paragraph::new(lines).render(inner, buf);
            return;
        };
        let head = self.head(c);
        let foot = self.foot(c);
        let rows = usize::from(inner.height).saturating_sub(head.len() + foot.len() + 2);
        let mut lines = head;
        lines.push(Line::from(""));
        lines.extend(self.listing(c, rows));
        let bottom = usize::from(inner.height).saturating_sub(foot.len());
        while lines.len() < bottom {
            lines.push(Line::from(""));
        }
        lines.extend(foot);
        Paragraph::new(lines).render(inner, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};

    /// A rope running a loop at 4000: CA A (30000), TCF 4000 (14000).
    fn computer() -> Computer {
        let mut fixed = Box::new([[0u16; 1024]; 36]);
        fixed[2][0] = 0o30000;
        fixed[2][1] = 0o14000;
        Computer::new(fixed)
    }

    fn source() -> SourceMap {
        SourceMap::parse(
            "F 0 LOOP\n02 2000 30000 0 7 GO                 CA       A\n\
             02 2001 14000 0 8                    TCF      GO   # FOREVER\n",
        )
        .unwrap()
    }

    fn text(panel: DebuggerPanel<'_>, (w, h): (u16, u16)) -> String {
        let area = Rect::new(0, 0, w, h);
        let mut buf = Buffer::empty(area);
        panel.render(area, &mut buf);
        (0..h)
            .map(|y| (0..w).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn it_shows_the_state_registers_source_and_breakpoints() {
        let t = Theme::default();
        let source = source();
        let mut c = computer();
        c.toggle_breakpoint("4001".parse().unwrap());
        c.single_step();
        let all = text(DebuggerPanel::new(&t, Some(&c), &source), (70, 16));
        for part in [
            "AGC debugger",
            "HALTED at 4001",
            "FB 00  EB 0   1 instructions",
            "A 000000  L 00000  Q 000000",
            "Z 4002",
            "EXTEND  INHINT  RUPT",
            "LOOP.agc:8",
            "▶●    4001 14000                          TCF      GO   # FOREVER",
            "      4000 30000       GO                 CA       A",
            "breakpoints 4001",
        ] {
            assert!(all.contains(part), "{part}\n{all}");
        }
        c.resume();
        let typed = text(
            DebuggerPanel::new(&t, Some(&c), &source).input(Some("P63")),
            (70, 16),
        );
        assert!(
            typed.contains("RUNNING") && typed.contains("break at P63▏"),
            "{typed}"
        );
        let told = text(
            DebuggerPanel::new(&t, Some(&c), &source).notice(Some("no such label")),
            (70, 16),
        );
        assert!(told.contains("no such label"), "{told}");
        c.clear_breakpoints();
        assert!(
            text(DebuggerPanel::new(&t, Some(&c), &source), (70, 16)).contains("breakpoints none")
        );
    }

    #[test]
    fn outside_the_listing_it_says_so() {
        let t = Theme::default();
        let c = computer();
        let other = SourceMap::parse("F 0 ELSEWHERE\n03 2000 00000 0 1  NOOP\n").unwrap();
        let all = text(DebuggerPanel::new(&t, Some(&c), &other), (70, 12));
        assert!(all.contains("no source line here"), "{all}");
        let none = text(DebuggerPanel::new(&t, None, &other), (70, 8));
        assert!(none.contains("Choose Luminary099"), "{none}");
    }

    #[test]
    fn it_stays_inside_its_area_and_matches_its_snapshots() {
        let source = source();
        let mut c = computer();
        c.single_step();
        stays_inside(|t, area, buf| DebuggerPanel::new(t, Some(&c), &source).render(area, buf));
        stays_inside(|t, area, buf| DebuggerPanel::new(t, None, &source).render(area, buf));
        snapshot_flavors("debugger_panel", 60, 14, |t, area, buf| {
            DebuggerPanel::new(t, Some(&c), &source).render(area, buf);
        });
    }
}
