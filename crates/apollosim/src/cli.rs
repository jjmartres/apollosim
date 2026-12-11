//! Command-line handling: non-interactive flags (`--version`, `--help`) and dispatch to the
//! interactive screen when no argument is given.
//!
//! Every decision lives here, with injected output streams and screen launcher, so that it is
//! fully tested; `main` only wires the real ones.

use std::{ffi::OsString, fmt::Debug, io::Write};

/// Exit status for a successful run.
pub const OK: u8 = 0;
/// Exit status when the interactive screen fails or output cannot be written.
pub const FAILURE: u8 = 1;
/// Exit status for a command-line usage error.
pub const USAGE: u8 = 2;

/// Runs the program for `args` (without the program name) and returns its exit status.
pub fn main<I, F, E>(args: I, out: &mut dyn Write, err: &mut dyn Write, run_tui: F) -> u8
where
    I: IntoIterator<Item = OsString>,
    F: FnOnce() -> Result<(), E>,
    E: Debug,
{
    let mut args = args.into_iter();
    let outcome = match (args.next(), args.next()) {
        (None, _) => {
            return match run_tui() {
                Ok(()) => OK,
                Err(e) => {
                    let _ = writeln!(err, "error: {e:?}");
                    FAILURE
                }
            };
        }
        (Some(flag), None) if flag == "--version" || flag == "-V" => {
            writeln!(out, "apollosim {VERSION}").map(|()| OK)
        }
        (Some(flag), None) if flag == "--help" || flag == "-h" => {
            write!(out, "apollosim {VERSION}\n{ABOUT}\n\n{USAGE_TEXT}").map(|()| OK)
        }
        (first, second) => {
            // Report the first argument that cannot be accepted.
            let bad = if is_flag(first.as_ref()) {
                second
            } else {
                first
            };
            let bad = bad.unwrap_or_default();
            write!(
                err,
                "error: unexpected argument '{}'\n\n{USAGE_TEXT}",
                bad.to_string_lossy()
            )
            .map(|()| USAGE)
        }
    };
    outcome.unwrap_or(FAILURE)
}

const VERSION: &str = env!("CARGO_PKG_VERSION");
const ABOUT: &str = "A graphical terminal simulator of the Apollo missions.";
const USAGE_TEXT: &str = "\
Usage: apollosim [OPTIONS]

Without options, opens the simulator in the terminal.

Options:
  -h, --help     Print help and exit
  -V, --version  Print version and exit

Keys:
  space          Pause or resume the mission clock
  + or =, -      Time warp up or down (x1, x2, x5, x10)
  q or Esc       Quit
";

/// Whether `arg` is one of the accepted flags (used to blame the extra argument instead).
fn is_flag(arg: Option<&OsString>) -> bool {
    arg.is_some_and(|a| ["--version", "-V", "--help", "-h"].iter().any(|f| a == f))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// Runs `main` with `args` and a fake screen; returns (status, stdout, stderr, screen launched).
    fn run(args: &[&str], screen: Result<(), &str>) -> (u8, String, String, bool) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut launched = false;
        let status = main(args.iter().map(OsString::from), &mut out, &mut err, || {
            launched = true;
            screen
        });
        let text = |v: Vec<u8>| String::from_utf8(v).unwrap();
        (status, text(out), text(err), launched)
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
            for key in ["space", "+ or =, -", "q or Esc"] {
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
        let status = main([OsString::from("-V")], &mut Broken, &mut Broken, || {
            Ok::<(), ()>(())
        });
        assert_eq!(status, FAILURE);
    }
}
