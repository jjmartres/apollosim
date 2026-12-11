//! The application loop: advances simulated time at a fixed step, redraws the screen about 60
//! times per second and handles input without blocking.
//!
//! The loop is generic over the ratatui backend, the clock and the event source, so that tests
//! drive it with a `TestBackend`, a fake clock and scripted events, without sleeping. Only `main`
//! touches the real terminal and the real clock.

use std::{io, time::Duration};

use apollosim_sim::time::{SimClock, TimeControl};
use apollosim_tui::theme::{Flavor, Theme};
use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    layout::{Constraint, Flex, Layout},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

/// Time between two frames: 60 frames per second.
pub const FRAME: Duration = Duration::from_micros(16_667);

/// What a run did, for tests and diagnostics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Frames drawn.
    pub frames: u64,
    /// Simulation steps taken.
    pub steps: u64,
}

/// Runs the simulator until a quit key (`q` or `Esc`) or an error.
///
/// - `flavor` is the theme to start with; `t` switches to the next one and hands it to `save`.
/// - `now` gives monotonic real time since an arbitrary origin.
/// - `next_event` waits at most the given time for an input event and returns `None` if none came.
///
/// Each frame advances simulated time by the real time elapsed (in whole steps, see
/// [`TimeControl::advance`]), draws, then waits for input until the next frame is due. Pending
/// events are handled together and the screen is redrawn at once, so a key shows on the next
/// frame.
pub fn run<B, S, C, E>(
    terminal: &mut Terminal<B>,
    flavor: Flavor,
    mut save: S,
    mut now: C,
    mut next_event: E,
) -> Result<Stats>
where
    B: Backend,
    B::Error: Send + Sync + 'static,
    S: FnMut(Flavor),
    C: FnMut() -> Duration,
    E: FnMut(Duration) -> io::Result<Option<Event>>,
{
    let mut app = App {
        flavor,
        ..App::default()
    };
    let mut frames = 0;
    let mut last = now();
    let mut deadline = last;
    loop {
        let t = now();
        for _ in 0..app.time.advance(t.saturating_sub(last)) {
            app.clock.step();
        }
        last = t;
        terminal.draw(|frame| draw(frame, &app))?;
        frames += 1;
        if deadline <= t {
            // This frame was due: aim at the next one, or restart the cadence if far behind.
            deadline += FRAME;
            if deadline <= t {
                deadline = t + FRAME;
            }
        }
        let mut wait = deadline.saturating_sub(now());
        while let Some(event) = next_event(wait)? {
            match app.handle(&event) {
                Flow::Quit => {
                    return Ok(Stats {
                        frames,
                        steps: app.clock.steps(),
                    });
                }
                Flow::Themed => save(app.flavor),
                Flow::Continue => {}
            }
            // Take whatever else is pending, then redraw.
            wait = Duration::ZERO;
        }
    }
}

/// Whether the loop goes on after an event.
#[derive(Debug, PartialEq, Eq)]
enum Flow {
    Continue,
    /// The flavor changed and is to be saved.
    Themed,
    Quit,
}

/// State shown on screen and changed by the keys.
#[derive(Debug, Default)]
struct App {
    clock: SimClock,
    time: TimeControl,
    flavor: Flavor,
}

impl App {
    /// Applies a key press (or repeat); releases and other events are ignored.
    fn handle(&mut self, event: &Event) -> Flow {
        let Event::Key(key) = event else {
            return Flow::Continue;
        };
        if key.kind == KeyEventKind::Release {
            return Flow::Continue;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => return Flow::Quit,
            KeyCode::Char(' ') => self.time.toggle_pause(),
            // `=` is `+` without Shift on most layouts.
            KeyCode::Char('+' | '=') => self.time.faster(),
            KeyCode::Char('-') => self.time.slower(),
            KeyCode::Char('t') => {
                self.flavor = self.flavor.next();
                return Flow::Themed;
            }
            _ => {}
        }
        Flow::Continue
    }
}

/// Renders the splash screen with the mission clock, the run state, the time warp and the theme.
fn draw(frame: &mut Frame, app: &App) {
    let t = Theme::new(app.flavor);
    let full = frame.area();
    frame
        .buffer_mut()
        .set_style(full, Style::new().bg(t.crust).fg(t.text));
    let [area] = Layout::vertical([Constraint::Length(11)])
        .flex(Flex::Center)
        .areas(full);
    let state = if app.time.is_paused() {
        Span::from("PAUSED").bold().fg(t.peach)
    } else {
        Span::from("RUNNING").fg(t.green)
    };
    let text = vec![
        Line::from("APOLLOSIM").bold().fg(t.mauve),
        Line::from(format!("v{} — pre-flight", env!("CARGO_PKG_VERSION"))),
        Line::from(""),
        Line::from(vec![
            Span::from("MISSION CLOCK ").fg(t.subtext0),
            Span::from(app.clock.to_string()).bold(),
        ]),
        Line::from(vec![
            state,
            Span::from("  "),
            Span::from(app.time.warp().to_string()).fg(t.sky),
        ]),
        Line::from(vec![
            Span::from("THEME ").fg(t.subtext0),
            Span::from(app.flavor.name()).fg(t.lavender),
        ]),
        Line::from(""),
        Line::from("space pause · +/- time warp · t theme · q quit").fg(t.overlay1),
    ];
    let splash = Paragraph::new(text).centered().block(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(t.surface1))
            .style(Style::new().bg(t.base)),
    );
    frame.render_widget(splash, area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use apollosim_sim::time::{MAX_CATCH_UP, STEP};
    use apollosim_tui::theme::Flavor;
    use crossterm::event::{KeyEvent, KeyModifiers};
    use ratatui::backend::TestBackend;
    use std::{cell::Cell, collections::VecDeque};

    /// One entry of a scripted session, at a given real time.
    enum Item {
        /// An input event arrives.
        Input(Event),
        /// The process is frozen for this long (stalled terminal, suspended laptop).
        Stall(Duration),
    }

    fn secs(s: f64) -> Duration {
        Duration::from_secs_f64(s)
    }

    fn key(code: KeyCode, kind: KeyEventKind) -> Item {
        Item::Input(Event::Key(KeyEvent::new_with_kind(
            code,
            KeyModifiers::NONE,
            kind,
        )))
    }

    fn press(code: KeyCode) -> Item {
        key(code, KeyEventKind::Press)
    }

    fn screen(terminal: &Terminal<TestBackend>) -> String {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    /// Runs the loop on a fake clock that only moves when the loop waits for input, and on a
    /// timed script; drawing takes no time. Starts in Mocha.
    fn run_script(script: Vec<(Duration, Item)>) -> (Terminal<TestBackend>, Result<Stats>) {
        let (terminal, result, _) = run_themed(Flavor::Mocha, script);
        (terminal, result)
    }

    /// Like [`run_script`], from `flavor`; also returns every flavor handed to the save callback.
    fn run_themed(
        flavor: Flavor,
        script: Vec<(Duration, Item)>,
    ) -> (Terminal<TestBackend>, Result<Stats>, Vec<Flavor>) {
        let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
        let now = Cell::new(Duration::ZERO);
        let mut script: VecDeque<_> = script.into();
        let mut saved = Vec::new();
        let result = run(
            &mut terminal,
            flavor,
            |f| saved.push(f),
            || now.get(),
            |wait| match script.front() {
                Some((at, _)) if *at <= now.get() + wait => {
                    let (at, item) = script.pop_front().unwrap();
                    now.set(now.get().max(at));
                    match item {
                        Item::Input(event) => Ok(Some(event)),
                        Item::Stall(d) => {
                            now.set(now.get() + d);
                            Ok(None)
                        }
                    }
                }
                Some(_) => {
                    now.set(now.get() + wait);
                    Ok(None)
                }
                None => Err(io::Error::other("script exhausted")),
            },
        );
        (terminal, result, saved)
    }

    #[test]
    fn time_flows_without_input_and_frames_keep_coming() {
        let (terminal, stats) = run_script(vec![(secs(10.1), press(KeyCode::Char('q')))]);
        let stats = stats.unwrap();
        // 10.1 s of real time at ×1: 505 steps of 20 ms, to within the last frame.
        assert!((503..=505).contains(&stats.steps), "{stats:?}");
        // At least 30 frames per second; about 60 expected, never more than 61.
        assert!(stats.frames >= 303, "{stats:?}");
        assert!(stats.frames <= 11 * 61, "{stats:?}");
        let content = screen(&terminal);
        assert!(content.contains("MISSION CLOCK 000:00:10"), "{content}");
        assert!(content.contains("RUNNING"));
        assert!(content.contains("×1"));
    }

    #[test]
    fn splash_still_shows_title_and_version() {
        let (terminal, _) = run_script(vec![(secs(0.1), press(KeyCode::Char('q')))]);
        let content = screen(&terminal);
        assert!(content.contains("APOLLOSIM"));
        assert!(content.contains(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn a_stall_catches_up_a_bounded_amount() {
        let (_, stats) = run_script(vec![
            (secs(1.0), Item::Stall(secs(5.0))),
            (secs(7.0), press(KeyCode::Char('q'))),
        ]);
        let stats = stats.unwrap();
        // 2 s of normal running plus at most MAX_CATCH_UP for the 5 s stall.
        let bound = (2 * 50) + (MAX_CATCH_UP.as_micros() / STEP.as_micros()) as u64 + 1;
        assert!(stats.steps <= bound, "{stats:?}");
        assert!(stats.steps >= 2 * 50 - 2, "{stats:?}");
    }

    #[test]
    fn q_and_esc_presses_quit() {
        for code in [KeyCode::Char('q'), KeyCode::Esc] {
            let (_, stats) = run_script(vec![(secs(0.5), press(code))]);
            assert!(stats.is_ok());
        }
    }

    #[test]
    fn releases_and_other_events_are_ignored() {
        let (_, stats) = run_script(vec![
            (secs(0.1), press(KeyCode::Char('x'))),
            (secs(0.2), key(KeyCode::Char('q'), KeyEventKind::Release)),
            (secs(0.3), Item::Input(Event::FocusGained)),
            (secs(1.0), press(KeyCode::Esc)),
        ]);
        // Still running at 1 s: none of the earlier events quit.
        assert!(stats.unwrap().steps >= 48);
    }

    #[test]
    fn space_pauses_and_resumes_without_a_jump() {
        let (terminal, stats) = run_script(vec![
            (secs(1.0), press(KeyCode::Char(' '))),
            (secs(6.0), press(KeyCode::Char(' '))),
            (secs(7.0), press(KeyCode::Char('q'))),
        ]);
        let stats = stats.unwrap();
        // 1 s before the pause and 1 s after: the 5 s in pause do not count.
        assert!((98..=100).contains(&stats.steps), "{stats:?}");
        // Frames keep coming while paused.
        assert!(stats.frames >= 7 * 30, "{stats:?}");
        assert!(screen(&terminal).contains("RUNNING"));
    }

    #[test]
    fn a_key_is_shown_on_the_next_frame() {
        // The quit comes 1 ms after the pause, well before the next frame deadline: the frame
        // drawn in between already says PAUSED.
        let (terminal, _) = run_script(vec![
            (secs(1.0), press(KeyCode::Char(' '))),
            (secs(1.001), press(KeyCode::Char('q'))),
        ]);
        let content = screen(&terminal);
        assert!(content.contains("PAUSED"), "{content}");
        assert!(!content.contains("RUNNING"));
    }

    #[test]
    fn plus_and_minus_step_the_warp_and_saturate() {
        let warp_after = |keys: &[KeyCode]| {
            let mut script: Vec<_> = keys
                .iter()
                .enumerate()
                .map(|(i, k)| (secs(0.1 * (i + 1) as f64), press(*k)))
                .collect();
            script.push((secs(2.0), press(KeyCode::Char('q'))));
            let (terminal, _) = run_script(script);
            let content = screen(&terminal);
            ["×10", "×5", "×2", "×1"]
                .into_iter()
                .find(|w| content.contains(w))
                .unwrap()
        };
        let plus = KeyCode::Char('+');
        let minus = KeyCode::Char('-');
        assert_eq!(warp_after(&[plus]), "×2");
        assert_eq!(warp_after(&[plus, plus]), "×5");
        assert_eq!(warp_after(&[plus, plus, plus]), "×10");
        assert_eq!(warp_after(&[plus, plus, plus, plus]), "×10");
        assert_eq!(warp_after(&[KeyCode::Char('='), KeyCode::Char('=')]), "×5");
        assert_eq!(warp_after(&[plus, plus, minus]), "×2");
        assert_eq!(warp_after(&[plus, minus, minus]), "×1");
    }

    #[test]
    fn ten_times_warp_runs_ten_times_faster() {
        let plus = || press(KeyCode::Char('+'));
        let (terminal, stats) = run_script(vec![
            (Duration::ZERO, plus()),
            (Duration::ZERO, plus()),
            (Duration::ZERO, plus()),
            (secs(1.0), press(KeyCode::Char('q'))),
        ]);
        // 1 s at ×10: 10 simulated seconds, 500 steps, less the last frame (≤ 1/60 s real,
        // so ≤ 9 steps at ×10) drawn before the quit.
        let steps = stats.unwrap().steps;
        assert!((491..=500).contains(&steps), "{steps}");
        assert!(screen(&terminal).contains("MISSION CLOCK 000:00:09"));
    }

    #[test]
    fn repeats_count_and_releases_do_not() {
        let (terminal, _) = run_script(vec![
            (secs(0.1), press(KeyCode::Char('+'))),
            (secs(0.2), key(KeyCode::Char('+'), KeyEventKind::Repeat)),
            (secs(0.3), key(KeyCode::Char('+'), KeyEventKind::Release)),
            (secs(0.4), key(KeyCode::Char(' '), KeyEventKind::Release)),
            (secs(1.0), press(KeyCode::Char('q'))),
        ]);
        let content = screen(&terminal);
        assert!(content.contains("×5"), "{content}");
        assert!(content.contains("RUNNING"));
    }

    /// The background colour of the top-left cell.
    fn background(terminal: &Terminal<TestBackend>) -> ratatui::style::Color {
        terminal.backend().buffer()[(0, 0)].bg
    }

    #[test]
    fn the_start_flavor_is_used_and_named() {
        for flavor in Flavor::ALL {
            let (terminal, _, saved) =
                run_themed(flavor, vec![(secs(0.1), press(KeyCode::Char('q')))]);
            assert_eq!(background(&terminal), Theme::new(flavor).crust);
            let content = screen(&terminal);
            assert!(
                content.contains(&format!("THEME {}", flavor.name())),
                "{content}"
            );
            assert!(saved.is_empty(), "nothing is saved without a key");
        }
    }

    #[test]
    fn t_cycles_the_flavors_wraps_and_saves_each_choice() {
        let t = || press(KeyCode::Char('t'));
        let (terminal, _, saved) = run_themed(
            Flavor::Mocha,
            vec![(secs(0.1), t()), (secs(0.2), press(KeyCode::Char('q')))],
        );
        assert!(screen(&terminal).contains("THEME Latte"));
        assert_eq!(background(&terminal), Theme::new(Flavor::Latte).crust);
        assert_eq!(saved, [Flavor::Latte]);

        let (terminal, _, saved) = run_themed(
            Flavor::Mocha,
            vec![
                (secs(0.1), t()),
                (secs(0.2), key(KeyCode::Char('t'), KeyEventKind::Repeat)),
                (secs(0.3), key(KeyCode::Char('t'), KeyEventKind::Release)),
                (secs(0.4), t()),
                (secs(0.5), t()),
                (secs(0.6), press(KeyCode::Char('q'))),
            ],
        );
        assert_eq!(
            saved,
            [
                Flavor::Latte,
                Flavor::Frappe,
                Flavor::Macchiato,
                Flavor::Mocha
            ]
        );
        assert!(screen(&terminal).contains("THEME Mocha"));
    }

    #[test]
    fn switching_flavor_leaves_time_alone() {
        let (terminal, stats, _) = run_themed(
            Flavor::Mocha,
            vec![
                (secs(0.1), press(KeyCode::Char('+'))),
                (secs(0.2), press(KeyCode::Char(' '))),
                (secs(0.3), press(KeyCode::Char('t'))),
                (secs(0.4), press(KeyCode::Char('t'))),
                (secs(0.5), press(KeyCode::Char('q'))),
            ],
        );
        // 0.1 s at ×1 then 0.1 s at ×2 before the pause: 15 steps, give or take a frame.
        let steps = stats.unwrap().steps;
        assert!((13..=15).contains(&steps), "{steps}");
        let content = screen(&terminal);
        assert!(
            content.contains("PAUSED") && content.contains("×2"),
            "{content}"
        );
    }

    #[test]
    fn the_key_line_lists_t() {
        let (terminal, _) = run_script(vec![(secs(0.1), press(KeyCode::Char('q')))]);
        assert!(screen(&terminal).contains("t theme"));
    }

    #[test]
    fn event_source_errors_propagate() {
        let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
        let result = run(
            &mut terminal,
            Flavor::Mocha,
            |_| {},
            || Duration::ZERO,
            |_| Err(io::Error::other("terminal gone")),
        );
        assert!(result.is_err());
    }
}
