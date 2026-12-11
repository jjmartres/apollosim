//! apollosim — a graphical terminal simulator of the Apollo missions.
//!
//! This is the bootstrap binary: the cockpit shell with a live mission clock,
//! pause, time acceleration and a remembered colour theme, until the simulator
//! itself is built (see the project roadmap).
//!
//! Coverage exclusion (constitution X): this file is excluded from the coverage
//! measurement (`scripts/coverage.sh`) because it only wires the real process
//! arguments, output streams, settings folder, clock and terminal, which tests
//! cannot provide. All decisions live in [`cli`], [`settings`] and [`app`],
//! which are tested; keep this file free of branching logic.

mod app;
mod caps;
mod cli;
mod keys;
mod settings;

use std::{env, io, process::ExitCode, time::Instant};

use crossterm::event;

fn main() -> ExitCode {
    // Install color-eyre's panic and error report first: `ratatui::init` then
    // installs a panic hook that restores the terminal and calls the previous
    // one, so a panic leaves a usable terminal and a readable report.
    // Only fails if a handler is already installed, which cannot happen here.
    let _ = color_eyre::install();
    let status = cli::main(
        env::args_os().skip(1),
        &mut io::stdout(),
        &mut io::stderr(),
        |options| {
            // Settings warnings are written by `session` once the terminal is restored.
            settings::session(
                options,
                caps::detect(|name| env::var_os(name)),
                &settings::Store::platform(),
                &mut io::stderr(),
                |look, save| {
                    let mut terminal = ratatui::init();
                    let start = Instant::now();
                    let result = app::run(
                        &mut terminal,
                        look,
                        save,
                        || start.elapsed(),
                        // Wait at most `timeout` for an event; `None` if none came.
                        |timeout| {
                            event::poll(timeout)
                                .and_then(|ready| ready.then(event::read).transpose())
                        },
                    )
                    .map(drop);
                    ratatui::restore();
                    result
                },
            )
        },
    );
    ExitCode::from(status)
}
