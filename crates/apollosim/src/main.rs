//! apollosim — a graphical terminal simulator of the Apollo missions.
//!
//! This is the bootstrap binary: it only shows a splash screen until the
//! simulator itself is built (see the project roadmap).
//!
//! Coverage exclusion (constitution X): this file is excluded from the coverage
//! measurement (`scripts/coverage.sh`) because it only takes over and restores the
//! real terminal, which tests cannot provide. All logic lives in [`app`], which is
//! tested; keep this file free of branching logic.

mod app;

use color_eyre::Result;
use crossterm::event;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let result = app::run(&mut terminal, event::read);
    ratatui::restore();
    result
}
