//! apollosim — a graphical terminal simulator of the Apollo missions.
//!
//! This is the bootstrap binary: it only shows a splash screen until the
//! simulator itself is built (see the project roadmap).

use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph},
};

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = run(terminal);
    ratatui::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(draw)?;
        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
        {
            return Ok(());
        }
    }
}

fn draw(frame: &mut Frame) {
    let [area] = Layout::vertical([Constraint::Length(7)])
        .flex(ratatui::layout::Flex::Center)
        .areas(frame.area());
    let text = vec![
        Line::from("APOLLOSIM").bold().fg(Color::LightGreen),
        Line::from(""),
        Line::from(format!("v{} — pre-flight", env!("CARGO_PKG_VERSION"))),
        Line::from("Press q to abort the mission").style(Style::new().dim()),
    ];
    let splash = Paragraph::new(text)
        .centered()
        .block(Block::bordered().border_type(BorderType::Double));
    frame.render_widget(splash, area);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn splash_renders_title() {
        let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
        terminal.draw(draw).unwrap();
        let content: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(content.contains("APOLLOSIM"));
    }
}
