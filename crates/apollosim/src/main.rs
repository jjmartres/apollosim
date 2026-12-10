//! apollosim — a graphical terminal simulator of the Apollo missions.
//!
//! This is the bootstrap binary: it only shows a splash screen until the
//! simulator itself is built (see the project roadmap).
//!
//! Coverage exclusion (constitution X): this file is excluded from the coverage
//! measurement (`scripts/coverage.sh`) because it only wires the real process
//! arguments, output streams and terminal, which tests cannot provide. All
//! decisions live in [`cli`] and [`app`], which are tested; keep this file free
//! of branching logic.

mod app;
mod cli;

use std::{env, io, process::ExitCode};

use crossterm::event;

fn main() -> ExitCode {
    // Only fails if a handler is already installed, which cannot happen here.
    let _ = color_eyre::install();
    let status = cli::main(
        env::args_os().skip(1),
        &mut io::stdout(),
        &mut io::stderr(),
        || {
            let mut terminal = ratatui::init();
            let result = app::run(&mut terminal, event::read);
            ratatui::restore();
            result
        },
    );
    ExitCode::from(status)
}
