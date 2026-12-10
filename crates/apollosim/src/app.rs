//! Splash screen of the bootstrap binary: rendering and event loop.
//!
//! The loop is generic over the ratatui backend and the event source so that tests drive it with
//! a `TestBackend` and scripted key events; only `main` touches the real terminal.

use std::io;

use apollosim_tui::theme::Theme;
use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    layout::{Constraint, Flex, Layout},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph},
};

/// Draws the splash screen and waits for a quit key (`q` or `Esc`).
pub fn run<B, E>(terminal: &mut Terminal<B>, mut next_event: E) -> Result<()>
where
    B: Backend,
    B::Error: Send + Sync + 'static,
    E: FnMut() -> io::Result<Event>,
{
    loop {
        terminal.draw(draw)?;
        if is_quit(&next_event()?) {
            return Ok(());
        }
    }
}

/// Whether an event asks to leave: a press (not a release) of `q` or `Esc`.
fn is_quit(event: &Event) -> bool {
    matches!(event, Event::Key(key)
        if key.kind == KeyEventKind::Press
            && matches!(key.code, KeyCode::Char('q') | KeyCode::Esc))
}

/// Renders the splash screen.
fn draw(frame: &mut Frame) {
    let t = Theme::default();
    let full = frame.area();
    frame
        .buffer_mut()
        .set_style(full, Style::new().bg(t.crust).fg(t.text));
    let [area] = Layout::vertical([Constraint::Length(7)])
        .flex(Flex::Center)
        .areas(frame.area());
    let text = vec![
        Line::from("APOLLOSIM").bold().fg(t.mauve),
        Line::from(""),
        Line::from(format!("v{} — pre-flight", env!("CARGO_PKG_VERSION"))),
        Line::from("Press q to abort the mission").fg(t.overlay1),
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
    use crossterm::event::{KeyEvent, KeyModifiers};
    use ratatui::backend::TestBackend;

    fn key(code: KeyCode, kind: KeyEventKind) -> Event {
        Event::Key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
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

    /// Runs the loop on scripted events and returns how many events it consumed.
    fn run_script(events: Vec<Event>) -> (Terminal<TestBackend>, usize) {
        let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
        let mut events = events.into_iter();
        let mut consumed = 0;
        run(&mut terminal, || {
            consumed += 1;
            events
                .next()
                .ok_or_else(|| io::Error::other("script exhausted"))
        })
        .unwrap();
        (terminal, consumed)
    }

    #[test]
    fn splash_renders_title_and_version() {
        let (terminal, _) = run_script(vec![key(KeyCode::Char('q'), KeyEventKind::Press)]);
        let content = screen(&terminal);
        assert!(content.contains("APOLLOSIM"));
        assert!(content.contains(env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn q_and_esc_presses_quit() {
        for code in [KeyCode::Char('q'), KeyCode::Esc] {
            let (_, consumed) = run_script(vec![key(code, KeyEventKind::Press)]);
            assert_eq!(consumed, 1);
        }
    }

    #[test]
    fn other_keys_and_releases_are_ignored() {
        let (_, consumed) = run_script(vec![
            key(KeyCode::Char('x'), KeyEventKind::Press),
            key(KeyCode::Char('q'), KeyEventKind::Release),
            Event::FocusGained,
            key(KeyCode::Esc, KeyEventKind::Press),
        ]);
        assert_eq!(consumed, 4);
    }

    #[test]
    fn event_source_errors_propagate() {
        let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
        let result = run(&mut terminal, || Err(io::Error::other("terminal gone")));
        assert!(result.is_err());
    }
}
