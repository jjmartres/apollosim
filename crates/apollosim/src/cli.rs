//! Command-line handling: non-interactive flags (`--version`, `--help`), the `--theme` option,
//! and dispatch to the interactive screen.
//!
//! Every decision lives here, with injected output streams and screen launcher, so that it is
//! fully tested; `main` only wires the real ones.

use std::{ffi::OsString, fmt::Debug, io::Write};

use apollosim_tui::theme::Flavor;

/// Exit status for a successful run.
pub const OK: u8 = 0;
/// Exit status when the interactive screen fails or output cannot be written.
pub const FAILURE: u8 = 1;
/// Exit status for a command-line usage error.
pub const USAGE: u8 = 2;

/// Runs the program for `args` (without the program name) and returns its exit status.
///
/// `run_tui` opens the screen, with the flavor given by `--theme`, if any.
pub fn main<I, F, E>(args: I, out: &mut dyn Write, err: &mut dyn Write, run_tui: F) -> u8
where
    I: IntoIterator<Item = OsString>,
    F: FnOnce(Option<Flavor>) -> Result<(), E>,
    E: Debug,
{
    let outcome = match parse(args.into_iter().collect()) {
        Ok(Command::Run(theme)) => {
            return match run_tui(theme) {
                Ok(()) => OK,
                Err(e) => {
                    let _ = writeln!(err, "error: {e:?}");
                    FAILURE
                }
            };
        }
        Ok(Command::Version) => writeln!(out, "apollosim {VERSION}").map(|()| OK),
        Ok(Command::Help) => {
            write!(out, "apollosim {VERSION}\n{ABOUT}\n\n{USAGE_TEXT}").map(|()| OK)
        }
        Err(message) => write!(err, "error: {message}\n\n{USAGE_TEXT}").map(|()| USAGE),
    };
    outcome.unwrap_or(FAILURE)
}

/// What the command line asks for.
#[derive(Debug, PartialEq, Eq)]
enum Command {
    /// Open the screen, with this flavor if `--theme` was given.
    Run(Option<Flavor>),
    Version,
    Help,
}

/// Parses the arguments, or returns the error message (without the `error: ` prefix).
fn parse(args: Vec<OsString>) -> Result<Command, String> {
    if let [only] = args.as_slice() {
        if only == "--version" || only == "-V" {
            return Ok(Command::Version);
        }
        if only == "--help" || only == "-h" {
            return Ok(Command::Help);
        }
    }
    let unexpected = |arg: &OsString| format!("unexpected argument '{}'", arg.to_string_lossy());
    let mut theme = None;
    // `--version` or `--help` with other arguments: blamed unless something else is wrong.
    let mut stray_flag = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let name = if arg == "--theme" {
            args.next()
                .ok_or_else(|| format!("'--theme' needs a flavor ({FLAVORS})"))?
                .to_string_lossy()
        } else if let Some(name) = arg.to_str().and_then(|a| a.strip_prefix("--theme=")) {
            name.into()
        } else if is_flag(arg) {
            stray_flag.get_or_insert(arg);
            continue;
        } else {
            return Err(unexpected(arg));
        };
        if theme.is_some() {
            return Err(unexpected(arg));
        }
        theme = Some(
            Flavor::from_name(&name)
                .ok_or_else(|| format!("invalid flavor '{name}' (expected {FLAVORS})"))?,
        );
    }
    match stray_flag {
        Some(flag) => Err(unexpected(flag)),
        None => Ok(Command::Run(theme)),
    }
}

const VERSION: &str = env!("CARGO_PKG_VERSION");
const ABOUT: &str = "A graphical terminal simulator of the Apollo missions.";
const FLAVORS: &str = "latte, frappe, macchiato or mocha";
const USAGE_TEXT: &str = "\
Usage: apollosim [OPTIONS]

Without options, opens the simulator in the terminal.

Options:
      --theme <flavor>  Colour theme for this session, not saved:
                        latte, frappe, macchiato or mocha
  -h, --help            Print help and exit
  -V, --version         Print version and exit

Keys:
  space          Pause or resume the mission clock
  + or =, -      Time warp up or down (x1, x2, x5, x10)
  t              Next colour theme, saved for the next start
  q or Esc       Quit

Settings:
  The theme chosen with t is saved in settings.toml, in the configuration
  folder: $XDG_CONFIG_HOME/apollosim or ~/.config/apollosim on Linux,
  ~/Library/Application Support/apollosim on macOS, %APPDATA%\\apollosim on
  Windows.
";

/// Whether `arg` is `--version` or `--help` (in either form).
fn is_flag(arg: &OsString) -> bool {
    ["--version", "-V", "--help", "-h"].iter().any(|f| arg == f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use apollosim_tui::theme::Flavor;
    use std::io;

    /// Runs `main` with `args` and a fake screen; returns (status, stdout, stderr, screen launched).
    fn run(args: &[&str], screen: Result<(), &str>) -> (u8, String, String, bool) {
        let (status, out, err, theme) = run_themed(args, screen);
        (status, out, err, theme.is_some())
    }

    /// Like [`run`], but returns what the screen was launched with: `None` if not launched,
    /// `Some(theme)` otherwise.
    fn run_themed(
        args: &[&str],
        screen: Result<(), &str>,
    ) -> (u8, String, String, Option<Option<Flavor>>) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut launched = None;
        let status = main(
            args.iter().map(OsString::from),
            &mut out,
            &mut err,
            |theme| {
                launched = Some(theme);
                screen
            },
        );
        let text = |v: Vec<u8>| String::from_utf8(v).unwrap();
        (status, text(out), text(err), launched)
    }

    #[test]
    fn theme_option_is_passed_to_the_screen() {
        assert_eq!(run_themed(&[], Ok(())).3, Some(None));
        for (args, flavor) in [
            (&["--theme", "latte"][..], Flavor::Latte),
            (&["--theme=Macchiato"], Flavor::Macchiato),
            (&["--theme", "frappé"], Flavor::Frappe),
            (&["--theme=FRAPPE"], Flavor::Frappe),
            (&["--theme", "mocha"], Flavor::Mocha),
        ] {
            assert_eq!(
                run_themed(args, Ok(())),
                (OK, String::new(), String::new(), Some(Some(flavor))),
                "{args:?}"
            );
        }
    }

    #[test]
    fn a_bad_or_missing_flavor_is_a_usage_error() {
        for (args, first_line) in [
            (
                &["--theme", "dracula"][..],
                "error: invalid flavor 'dracula'",
            ),
            (&["--theme="], "error: invalid flavor ''"),
            (&["--theme"], "error: '--theme' needs a flavor"),
        ] {
            let (status, out, err, launched) = run_themed(args, Ok(()));
            assert_eq!(
                (status, out.as_str(), launched),
                (USAGE, "", None),
                "{args:?}"
            );
            assert!(err.starts_with(first_line), "{err}");
            assert!(err.contains("latte, frappe, macchiato or mocha"), "{err}");
            assert!(err.contains("Usage: apollosim [OPTIONS]"));
        }
    }

    #[test]
    fn theme_cannot_be_repeated_or_mixed() {
        for (args, blamed) in [
            (&["--theme", "latte", "--theme", "mocha"][..], "--theme"),
            (&["--theme=latte", "--theme=mocha"], "--theme=mocha"),
            (&["--theme", "latte", "extra"], "extra"),
            (&["--theme", "latte", "--version"], "--version"),
            (&["-h", "--theme", "latte"], "-h"),
        ] {
            let (status, _, err, launched) = run_themed(args, Ok(()));
            assert_eq!((status, launched), (USAGE, None), "{args:?}");
            assert!(
                err.starts_with(&format!("error: unexpected argument '{blamed}'")),
                "{args:?}: {err}"
            );
        }
    }

    #[test]
    fn no_argument_launches_the_screen() {
        assert_eq!(run(&[], Ok(())), (OK, String::new(), String::new(), true));
    }

    #[test]
    fn screen_failure_is_reported_with_status_1() {
        let (status, out, err, launched) = run(&[], Err("terminal gone"));
        assert_eq!((status, out.as_str(), launched), (FAILURE, "", true));
        assert!(err.contains("terminal gone"));
    }

    #[test]
    fn version_flags_print_name_and_version() {
        let expected = format!("apollosim {}\n", env!("CARGO_PKG_VERSION"));
        for flag in ["--version", "-V"] {
            assert_eq!(
                run(&[flag], Ok(())),
                (OK, expected.clone(), String::new(), false)
            );
        }
    }

    #[test]
    fn help_flags_print_usage() {
        for flag in ["--help", "-h"] {
            let (status, out, err, launched) = run(&[flag], Ok(()));
            assert_eq!((status, err.as_str(), launched), (OK, "", false));
            assert!(out.starts_with("apollosim "));
            assert!(out.contains("Usage: apollosim [OPTIONS]"));
            assert!(out.contains("--version"));
            assert!(out.contains("Keys:"));
            assert!(out.contains("--theme <flavor>"));
            for key in ["space", "+ or =, -", "q or Esc", "\n  t "] {
                assert!(out.contains(key), "{key}");
            }
        }
    }

    #[test]
    fn unknown_or_extra_arguments_are_usage_errors() {
        for args in [&["--nope"][..], &["mission"], &["--version", "extra"]] {
            let (status, out, err, launched) = run(args, Ok(()));
            assert_eq!((status, out.as_str(), launched), (USAGE, "", false));
            assert!(err.starts_with(&format!(
                "error: unexpected argument '{}'",
                args[args.len() - 1]
            )));
            assert!(err.contains("Usage: apollosim [OPTIONS]"));
        }
    }

    #[test]
    fn output_failure_gives_status_1() {
        struct Broken;
        impl Write for Broken {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("closed"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let status = main([OsString::from("-V")], &mut Broken, &mut Broken, |_| {
            Ok::<(), ()>(())
        });
        assert_eq!(status, FAILURE);
    }
}
