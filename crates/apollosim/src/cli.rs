//! Command-line handling: non-interactive flags (`--version`, `--help`), the display options
//! (`--theme`, `--no-nerd-font`, `--colors`, `--no-hints`), the `--apollo11-alarms` option, the
//! `dsky` command, and dispatch to the interactive screen.
//!
//! Every decision lives here, with injected output streams and screen launcher, so that it is
//! fully tested; `main` only wires the real ones.

use std::{ffi::OsString, fmt::Debug, io::Write};

use apollosim_tui::theme::Flavor;

use crate::{
    caps::{ColorMode, MODES},
    settings::{Options, Screen},
};

/// Exit status for a successful run.
pub const OK: u8 = 0;
/// Exit status when the interactive screen fails or output cannot be written.
pub const FAILURE: u8 = 1;
/// Exit status for a command-line usage error.
pub const USAGE: u8 = 2;

/// Runs the program for `args` (without the program name) and returns its exit status.
///
/// `run_tui` opens the screen with the options given on the command line.
pub fn main<I, F, E>(args: I, out: &mut dyn Write, err: &mut dyn Write, run_tui: F) -> u8
where
    I: IntoIterator<Item = OsString>,
    F: FnOnce(Options) -> Result<(), E>,
    E: Debug,
{
    let outcome = match parse(args.into_iter().collect()) {
        Ok(Command::Run(options)) => {
            return match run_tui(options) {
                Ok(()) => OK,
                Err(e) => {
                    let _ = writeln!(err, "error: {e:?}");
                    FAILURE
                }
            };
        }
        Ok(Command::Version) => writeln!(out, "apollosim {VERSION}").map(|()| OK),
        Ok(Command::Help) => {
            write!(out, "apollosim {VERSION}\n{ABOUT}\n\n{}", usage()).map(|()| OK)
        }
        Err(message) => write!(err, "error: {message}\n\n{}", usage()).map(|()| USAGE),
    };
    outcome.unwrap_or(FAILURE)
}

/// What the command line asks for.
#[derive(Debug, PartialEq, Eq)]
enum Command {
    /// Open the screen with these options.
    Run(Options),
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
    let mut options = Options::default();
    // `--version` or `--help` with other arguments: blamed unless something else is wrong.
    let mut stray_flag = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy();
        // `--name value` or `--name=value`; the value is checked below.
        let (name, inline) = match text.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(value.to_owned())),
            _ => (text.as_ref(), None),
        };
        let mut value = |what: &str| match &inline {
            Some(v) => Ok(v.clone()),
            None => args
                .next()
                .map(|v| v.to_string_lossy().into_owned())
                .ok_or_else(|| format!("'{name}' needs {what}")),
        };
        match name {
            "--theme" if options.theme.is_none() => {
                let flavor = value(&format!("a flavor ({FLAVORS})"))?;
                options.theme =
                    Some(Flavor::from_name(&flavor).ok_or_else(|| {
                        format!("invalid flavor '{flavor}' (expected {FLAVORS})")
                    })?);
            }
            "--colors" if options.colors.is_none() => {
                let mode = value(&format!("a mode ({MODES})"))?;
                options.colors =
                    Some(ColorMode::from_name(&mode).ok_or_else(|| {
                        format!("invalid colour mode '{mode}' (expected {MODES})")
                    })?);
            }
            "--no-nerd-font" if inline.is_none() && options.nerd_font.is_none() => {
                options.nerd_font = Some(false);
            }
            "--no-hints" if inline.is_none() && options.hints.is_none() => {
                options.hints = Some(false);
            }
            "--apollo11-alarms" if inline.is_none() && !options.apollo11_alarms => {
                options.apollo11_alarms = true;
            }
            "dsky" if options.screen == Screen::Missions => options.screen = Screen::Dsky,
            _ if is_flag(arg) => {
                stray_flag.get_or_insert(arg);
            }
            _ => return Err(unexpected(arg)),
        }
    }
    match stray_flag {
        Some(flag) => Err(unexpected(flag)),
        None => Ok(Command::Run(options)),
    }
}

const VERSION: &str = env!("CARGO_PKG_VERSION");
const ABOUT: &str = "A graphical terminal simulator of the Apollo missions.";
const FLAVORS: &str = "latte, frappe, macchiato or mocha";
/// The text before the Keys section.
const USAGE_TEXT: &str = "\
Usage: apollosim [dsky] [OPTIONS]

Without a command, opens the mission select screen, then the cockpit of the
phase launched, in the terminal (at least 120x36; 160x48 for the full
cockpit).

Commands:
  dsky                  Open a full-screen DSKY to practise verbs and nouns
                        on the simplified guidance computer (at least 61x36,
                        or 120x26 for the side-by-side DSKY)

Options:
      --theme <flavor>  Colour theme for this session, not saved:
                        latte, frappe, macchiato or mocha
      --no-nerd-font    Plain glyphs, for fonts without the Nerd Font symbols
      --colors <mode>   auto (detected, the default), truecolor or 256
      --no-hints        No NEXT line suggesting the next action (h shows it)
      --apollo11-alarms Re-live Apollo 11's 1201/1202 alarms: the guidance
                        computer carries the descent workload while the
                        rendezvous radar steals 15% of its time; key a
                        monitor verb (V16 N68) to overload it
  -h, --help            Print help and exit
  -V, --version         Print version and exit

";

/// The text after the Keys section.
const SETTINGS_TEXT: &str = "\
Settings:
  The theme chosen with t and the hints turned on or off with h are saved
  in settings.toml, in the configuration folder: $XDG_CONFIG_HOME/apollosim
  or ~/.config/apollosim on Linux, ~/Library/Application Support/apollosim
  on macOS, %APPDATA%\\apollosim on Windows. Add these lines to it to keep
  the display options:
    nerd_font = false
    colors = \"256\"
  Options on the command line win over the file.
";

/// The whole usage text, with the Keys section from the binding table.
fn usage() -> String {
    format!("{USAGE_TEXT}{}\n{SETTINGS_TEXT}", crate::keys::help_text())
}

/// Whether `arg` is `--version` or `--help` (in either form).
fn is_flag(arg: &OsString) -> bool {
    ["--version", "-V", "--help", "-h"].iter().any(|f| arg == f)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::caps::ColorMode;
    use crate::settings::Screen;
    use apollosim_tui::theme::Flavor;
    use std::io;

    /// Runs `main` with `args` and a fake screen; returns (status, stdout, stderr, screen launched).
    fn run(args: &[&str], screen: Result<(), &str>) -> (u8, String, String, bool) {
        let (status, out, err, theme) = run_themed(args, screen);
        (status, out, err, theme.is_some())
    }

    /// Like [`run`], but returns the theme the screen was launched with: `None` if not launched,
    /// `Some(theme)` otherwise.
    fn run_themed(
        args: &[&str],
        screen: Result<(), &str>,
    ) -> (u8, String, String, Option<Option<Flavor>>) {
        let (status, out, err, options) = run_options(args, screen);
        (status, out, err, options.map(|o| o.theme))
    }

    /// Like [`run`], but returns all the options the screen was launched with, if launched.
    fn run_options(
        args: &[&str],
        screen: Result<(), &str>,
    ) -> (u8, String, String, Option<Options>) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut launched = None;
        let status = main(
            args.iter().map(OsString::from),
            &mut out,
            &mut err,
            |options| {
                launched = Some(options);
                screen
            },
        );
        let text = |v: Vec<u8>| String::from_utf8(v).unwrap();
        (status, text(out), text(err), launched)
    }

    #[test]
    fn display_options_are_passed_in_any_order() {
        let options = |args: &[&str]| run_options(args, Ok(())).3.unwrap();
        assert_eq!(options(&[]), Options::default());
        assert_eq!(options(&["--no-nerd-font"]).nerd_font, Some(false));
        assert_eq!(options(&["--no-hints"]).hints, Some(false));
        assert_eq!(options(&[]).hints, None);
        for (args, mode) in [
            (&["--colors", "256"][..], ColorMode::Palette256),
            (&["--colors=truecolor"], ColorMode::TrueColor),
            (&["--colors", "AUTO"], ColorMode::Auto),
            (&["--colors=24bit"], ColorMode::TrueColor),
        ] {
            assert_eq!(options(args).colors, Some(mode), "{args:?}");
        }
        assert_eq!(
            options(&["--colors", "256", "--no-nerd-font", "--theme=latte"]),
            Options {
                theme: Some(Flavor::Latte),
                nerd_font: Some(false),
                colors: Some(ColorMode::Palette256),
                hints: None,
                screen: Screen::Missions,
                apollo11_alarms: false,
            }
        );
    }

    #[test]
    fn bad_display_options_are_usage_errors() {
        for (args, first_line) in [
            (&["--colors", "16"][..], "error: invalid colour mode '16'"),
            (&["--colors="], "error: invalid colour mode ''"),
            (&["--colors"], "error: '--colors' needs a mode"),
            (
                &["--no-nerd-font", "--no-nerd-font"],
                "error: unexpected argument '--no-nerd-font'",
            ),
            (
                &["--colors=256", "--colors", "256"],
                "error: unexpected argument '--colors'",
            ),
            (
                &["--no-nerd-font=yes"],
                "error: unexpected argument '--no-nerd-font=yes'",
            ),
            (
                &["--no-hints", "--no-hints"],
                "error: unexpected argument '--no-hints'",
            ),
            (
                &["--no-hints=yes"],
                "error: unexpected argument '--no-hints=yes'",
            ),
        ] {
            let (status, _, err, launched) = run_options(args, Ok(()));
            assert_eq!((status, launched), (USAGE, None), "{args:?}");
            assert!(err.starts_with(first_line), "{args:?}: {err}");
            assert!(err.contains("Usage: apollosim [dsky] [OPTIONS]"));
        }
        let (_, _, err, _) = run_options(&["--colors", "16"], Ok(()));
        assert!(err.contains("auto, truecolor or 256"), "{err}");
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
            assert!(err.contains("Usage: apollosim [dsky] [OPTIONS]"));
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
            assert!(out.contains("Usage: apollosim [dsky] [OPTIONS]"));
            assert!(out.contains("--version"));
            assert!(out.contains("Keys:"));
            assert!(out.contains("--theme <flavor>"));
            for option in [
                "--no-nerd-font",
                "--no-hints",
                "--colors <mode>",
                "nerd_font = false",
                "colors = ",
            ] {
                assert!(out.contains(option), "{option}");
            }
            // The Keys section is the one generated from the binding table, followed by Settings.
            assert!(out.contains(&format!("\n\n{}\nSettings:", crate::keys::help_text())));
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
            assert!(err.contains("Usage: apollosim [dsky] [OPTIONS]"));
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

    #[test]
    fn dsky_opens_the_sandbox_with_the_usual_options() {
        for args in [
            &["dsky"][..],
            &["dsky", "--theme", "latte"],
            &["--theme=latte", "dsky", "--no-nerd-font"],
        ] {
            let (status, _, err, options) = run_options(args, Ok(()));
            assert_eq!((status, err.as_str()), (OK, ""), "{args:?}");
            assert_eq!(options.unwrap().screen, Screen::Dsky, "{args:?}");
        }
        let (_, _, _, options) = run_options(&["--theme", "latte"], Ok(()));
        let options = options.unwrap();
        assert_eq!(options.screen, Screen::Missions);
        assert_eq!(options.theme, Some(Flavor::Latte));
        let (_, _, _, options) = run_options(&["dsky", "--theme", "latte"], Ok(()));
        assert_eq!(options.unwrap().theme, Some(Flavor::Latte));
    }

    #[test]
    fn dsky_twice_or_another_word_is_a_usage_error() {
        for (args, word) in [
            (&["dsky", "dsky"][..], "dsky"),
            (&["cockpit"], "cockpit"),
            (&["dsky", "foo"], "foo"),
            (&["DSKY"], "DSKY"),
        ] {
            let (status, _, err, launched) = run(args, Ok(()));
            assert_eq!(status, USAGE, "{args:?}");
            assert!(!launched);
            assert!(
                err.starts_with(&format!("error: unexpected argument '{word}'")),
                "{err}"
            );
        }
    }

    #[test]
    fn apollo11_alarms_is_an_option_of_both_screens() {
        let (_, _, _, options) = run_options(&[], Ok(()));
        assert!(!options.unwrap().apollo11_alarms);
        for (args, screen) in [
            (&["--apollo11-alarms"][..], Screen::Missions),
            (&["dsky", "--apollo11-alarms"], Screen::Dsky),
            (
                &["--apollo11-alarms", "dsky", "--theme", "latte"],
                Screen::Dsky,
            ),
        ] {
            let (status, _, err, options) = run_options(args, Ok(()));
            assert_eq!((status, err.as_str()), (OK, ""), "{args:?}");
            let options = options.unwrap();
            assert!(options.apollo11_alarms, "{args:?}");
            assert_eq!(options.screen, screen, "{args:?}");
        }
        for (args, blamed) in [
            (
                &["--apollo11-alarms", "--apollo11-alarms"][..],
                "--apollo11-alarms",
            ),
            (&["--apollo11-alarms=yes"], "--apollo11-alarms=yes"),
        ] {
            let (status, _, err, launched) = run(args, Ok(()));
            assert_eq!(status, USAGE, "{args:?}");
            assert!(!launched);
            assert!(
                err.starts_with(&format!("error: unexpected argument '{blamed}'")),
                "{err}"
            );
        }
        let (_, out, _, _) = run(&["--help"], Ok(()));
        assert!(out.contains("      --apollo11-alarms Re-live Apollo 11's 1201/1202 alarms"));
    }

    #[test]
    fn help_documents_the_dsky_command() {
        let (_, out, _, _) = run(&["--help"], Ok(()));
        assert!(out.contains("Usage: apollosim [dsky] [OPTIONS]"), "{out}");
        assert!(out.contains("Commands:\n  dsky "), "{out}");
        assert!(out.contains("practise verbs and nouns"), "{out}");
    }
}
