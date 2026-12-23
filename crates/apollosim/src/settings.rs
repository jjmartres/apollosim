//! The player's settings: loaded at start-up, saved when they change.
//!
//! The settings file is `settings.toml` in the per-user configuration folder of the platform
//! ([`config_dir`]). It is plain TOML that players may edit by hand:
//!
//! ```toml
//! theme = "latte"
//! nerd_font = false   # plain glyphs instead of the Nerd Font pill caps
//! colors = "256"      # auto (default), truecolor or 256
//! hints = false       # no NEXT line (h toggles it in the simulator)
//! ```
//!
//! Loading never fails: a missing file gives the defaults, a damaged one gives the defaults and a
//! warning. Saving rewrites the file atomically (temporary file, then rename) and keeps the keys
//! this version does not know. Warnings are written after the session, when the terminal is back
//! ([`session`]).

use std::{
    ffi::OsString,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use apollosim_sim::scenario::Recording;
use apollosim_tui::{color::ColorDepth, theme::Flavor};

use crate::{
    app::Look,
    caps::{ColorMode, MODES},
};

/// Name of the settings file inside the configuration folder.
pub const FILE: &str = "settings.toml";

/// The saved flight's file name, next to the settings (APS-74).
pub const FLIGHT_FILE: &str = "flight.txt";

/// Where the saved flight lives on this platform; `None` without a configuration folder.
pub fn flight_file() -> Option<PathBuf> {
    config_dir(Os::CURRENT, |name| std::env::var_os(name)).map(|d| d.join(FLIGHT_FILE))
}

/// The flight saved at `path`: `Ok(None)` when there is none, an error in one line when it
/// cannot be read.
pub fn read_flight(path: &Path) -> Result<Option<Recording>, String> {
    use io::ErrorKind::{NotADirectory, NotFound};
    match fs::read_to_string(path) {
        Err(e) if matches!(e.kind(), NotFound | NotADirectory) => Ok(None),
        Err(e) => Err(format!("could not read {}: {e}", path.display())),
        Ok(text) => Recording::from_text(&text)
            .map(Some)
            .map_err(|why| format!("ignored {}: {why}", path.display())),
    }
}

/// Saves `recording` at `path`, replacing the file in one step; an error in one line.
pub fn write_flight(path: &Path, recording: &Recording) -> Result<(), String> {
    replace(path, &recording.to_text())
        .map_err(|e| format!("could not save the flight to {}: {e}", path.display()))
}

/// The remembered settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The flavor chosen with `t`, if any.
    pub theme: Option<Flavor>,
    /// Whether the font has the Nerd Font glyphs (key `nerd_font`, edited by hand).
    pub nerd_font: Option<bool>,
    /// The colour mode (key `colors`, edited by hand).
    pub colors: Option<ColorMode>,
    /// Whether the NEXT hints show (key `hints`, saved by `h`).
    pub hints: Option<bool>,
}

/// A setting changed in the simulator, to be saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    /// The flavor chosen with `t`.
    Theme(Flavor),
    /// The NEXT hints, on or off with `h`.
    Hints(bool),
}

/// The choices made on the command line; each wins over the settings file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// `--theme <flavor>`.
    pub theme: Option<Flavor>,
    /// `Some(false)` for `--no-nerd-font`.
    pub nerd_font: Option<bool>,
    /// `--colors <mode>`.
    pub colors: Option<ColorMode>,
    /// `Some(false)` for `--no-hints`.
    pub hints: Option<bool>,
    /// The screen to open: the cockpit, or the DSKY sandbox (`apollosim dsky`).
    pub screen: Screen,
    /// `--apollo11-alarms`: the computer carries Apollo 11's descent workload and radar load.
    pub apollo11_alarms: bool,
}

/// The screen the command line asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    /// The mission select screen, where the simulator starts (APS-71).
    #[default]
    Missions,
    /// The cockpit, once a phase is launched.
    Cockpit,
    /// A full-screen DSKY to practise on (`apollosim dsky`).
    Dsky,
}

/// Operating-system families with different configuration folder conventions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    /// Linux and other Unix systems (XDG base directories).
    Unix,
    /// macOS.
    Mac,
    /// Windows.
    Windows,
}

impl Os {
    /// The system this program was built for.
    pub const CURRENT: Os = if cfg!(target_os = "macos") {
        Os::Mac
    } else if cfg!(windows) {
        Os::Windows
    } else {
        Os::Unix
    };
}

/// The application's configuration folder for `os`, from the environment `var`, or `None` when
/// the variables it needs are missing.
///
/// - Unix: `$XDG_CONFIG_HOME/apollosim` if that is an absolute path, else
///   `$HOME/.config/apollosim`.
/// - macOS: `$HOME/Library/Application Support/apollosim`.
/// - Windows: `%APPDATA%\apollosim`.
pub fn config_dir(os: Os, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let set = |name| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = match os {
        Os::Unix => set("XDG_CONFIG_HOME")
            .filter(|p| p.is_absolute())
            .or_else(|| set("HOME").map(|h| h.join(".config"))),
        Os::Mac => set("HOME").map(|h| h.join("Library").join("Application Support")),
        Os::Windows => set("APPDATA"),
    }?;
    Some(base.join("apollosim"))
}

/// Where the settings live; `path` is `None` when the platform has no configuration folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store {
    path: Option<PathBuf>,
}

impl Store {
    /// A store for the settings file at `path`.
    pub fn new(path: Option<PathBuf>) -> Store {
        Store { path }
    }

    /// The store in this platform's configuration folder.
    pub fn platform() -> Store {
        Store::new(config_dir(Os::CURRENT, |name| std::env::var_os(name)).map(|d| d.join(FILE)))
    }

    /// Reads the settings. Never fails: a missing or empty file gives the defaults; an
    /// unreadable or invalid one gives the defaults and a one-line warning.
    pub fn load(&self) -> (Settings, Option<String>) {
        let Some(path) = &self.path else {
            return (Settings::default(), None);
        };
        use io::ErrorKind::{NotADirectory, NotFound};
        let parsed = match fs::read_to_string(path) {
            // No file, or a file where its folder should be: there are no settings yet.
            Err(e) if matches!(e.kind(), NotFound | NotADirectory) => {
                return (Settings::default(), None);
            }
            Err(e) => Err(e.to_string()),
            Ok(text) => parse(&text),
        };
        match parsed {
            Ok(settings) => (settings, None),
            Err(reason) => (
                Settings::default(),
                Some(format!("ignored {}: {reason}", path.display())),
            ),
        }
    }

    /// Saves `setting` (`theme` or `hints`), keeping the other keys of the file, and replacing the
    /// file in one step. Returns a one-line message on failure.
    pub fn save(&self, setting: Setting) -> Result<(), String> {
        let Some(path) = &self.path else {
            return Err(
                "could not save settings: no configuration folder (HOME or APPDATA is not set)"
                    .into(),
            );
        };
        // Start from the current file so that unknown keys survive; a damaged one is replaced.
        let mut table = fs::read_to_string(path)
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
            .unwrap_or_default();
        match setting {
            Setting::Theme(flavor) => table.insert("theme".into(), flavor.slug().into()),
            Setting::Hints(on) => table.insert("hints".into(), on.into()),
        };
        replace(path, &table.to_string())
            .map_err(|e| format!("could not save settings to {}: {e}", path.display()))
    }
}

/// Reads the settings from the text of a file, or says in one line why it cannot.
fn parse(text: &str) -> Result<Settings, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|e: toml::de::Error| format!("invalid TOML: {}", e.message().trim()))?;
    let theme = match table.get("theme") {
        None => None,
        Some(toml::Value::String(name)) => {
            Some(Flavor::from_name(name).ok_or_else(|| format!("unknown theme '{name}'"))?)
        }
        Some(_) => return Err("theme must be a string".into()),
    };
    let nerd_font = match table.get("nerd_font") {
        None => None,
        Some(toml::Value::Boolean(on)) => Some(*on),
        Some(_) => return Err("nerd_font must be true or false".into()),
    };
    let hints = match table.get("hints") {
        None => None,
        Some(toml::Value::Boolean(on)) => Some(*on),
        Some(_) => return Err("hints must be true or false".into()),
    };
    let colors = match table.get("colors") {
        None => None,
        Some(value) => Some(
            value
                .as_str()
                .and_then(ColorMode::from_name)
                .ok_or_else(|| format!("colors must be {MODES}"))?,
        ),
    };
    Ok(Settings {
        theme,
        nerd_font,
        colors,
        hints,
    })
}

/// Writes `text` to `path` in one step: a temporary file next to it, flushed, then renamed over
/// it (atomic on POSIX; replaces the target on Windows too). Creates the folder if needed.
fn replace(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let written = fs::File::create(&tmp).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    });
    let renamed = written.and_then(|()| fs::rename(&tmp, path));
    if renamed.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    renamed
}

/// Runs a session: loads the settings, starts `play` with the effective look and a save
/// callback, then writes any load warning and the first save failure on `err`, one line each,
/// after `play` returns.
///
/// Each part of the look comes from `options`, else the settings file, else the default (Mocha,
/// Nerd Font glyphs, auto colours, hints on); auto colours mean the `detected` depth.
pub fn session<E>(
    options: Options,
    detected: ColorDepth,
    store: &Store,
    err: &mut dyn Write,
    play: impl FnOnce(Look, &mut dyn FnMut(Setting)) -> Result<(), E>,
) -> Result<(), E> {
    let (settings, warning) = store.load();
    let look = Look {
        flavor: options.theme.or(settings.theme).unwrap_or_default(),
        nerd_font: options.nerd_font.or(settings.nerd_font).unwrap_or(true),
        depth: options
            .colors
            .or(settings.colors)
            .unwrap_or_default()
            .depth(detected),
        hints: options.hints.or(settings.hints).unwrap_or(true),
        // Measured by the program that draws in the terminal, not by the settings.
        measure_cells: false,
    };
    let mut failure = None;
    let result = play(look, &mut |setting| {
        if let Err(e) = store.save(setting) {
            failure.get_or_insert(e);
        }
    });
    for line in warning.into_iter().chain(failure) {
        // Nothing more can be done if stderr itself is gone.
        let _ = writeln!(err, "warning: {line}");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use apollosim_tui::color::ColorDepth;
    use std::process;

    #[test]
    fn a_flight_is_saved_and_read_back() {
        use apollosim_sim::scenario::{Flight, Options};
        let dir = scratch("flight");
        let path = dir.join("deep").join(FLIGHT_FILE);
        assert_eq!(read_flight(&path), Ok(None));
        let mut flight = Flight::apollo11(Options::default());
        for _ in 0..10 {
            flight.step();
        }
        write_flight(&path, flight.recording()).unwrap();
        assert_eq!(read_flight(&path), Ok(Some(flight.recording().clone())));
        fs::write(&path, "nonsense").unwrap();
        let error = read_flight(&path).unwrap_err();
        assert!(
            error.starts_with("ignored ") && error.ends_with("not a saved flight"),
            "{error}"
        );
        // A folder where the file should be: unreadable, and cannot be written.
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(
            read_flight(&path)
                .unwrap_err()
                .starts_with("could not read")
        );
        let error = write_flight(&path, flight.recording()).unwrap_err();
        assert!(error.starts_with("could not save the flight"), "{error}");
        // Under a file: nothing saved there yet.
        let under = dir.join("deep").join("file");
        fs::write(&under, "x").unwrap();
        assert_eq!(read_flight(&under.join(FLIGHT_FILE)), Ok(None));
        assert!(flight_file().is_none_or(|p| p.ends_with(FLIGHT_FILE)));
        let _ = fs::remove_dir_all(dir);
    }

    /// A fresh, empty folder for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("apollosim-{}-{name}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A store whose file holds `content` (or does not exist for `None`).
    fn store_with(name: &str, content: Option<&str>) -> (Store, PathBuf) {
        let path = scratch(name).join(FILE);
        if let Some(text) = content {
            fs::write(&path, text).unwrap();
        }
        (Store::new(Some(path.clone())), path)
    }

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| OsString::from(v))
        }
    }

    #[test]
    fn config_dir_follows_each_platform() {
        let home = env(&[("HOME", "/home/ann")]);
        assert_eq!(
            config_dir(Os::Unix, &home),
            Some(PathBuf::from("/home/ann/.config/apollosim"))
        );
        // An absolute path on the system running the tests (`/cfg` is relative on Windows).
        const CFG: &str = if cfg!(windows) { "C:\\cfg" } else { "/cfg" };
        let xdg = env(&[("HOME", "/home/ann"), ("XDG_CONFIG_HOME", CFG)]);
        assert_eq!(
            config_dir(Os::Unix, xdg),
            Some(PathBuf::from(CFG).join("apollosim"))
        );
        // A relative or empty XDG_CONFIG_HOME is ignored, as the XDG specification says.
        for xdg in [
            env(&[("HOME", "/home/ann"), ("XDG_CONFIG_HOME", "rel")]),
            env(&[("HOME", "/home/ann"), ("XDG_CONFIG_HOME", "")]),
        ] {
            assert_eq!(
                config_dir(Os::Unix, xdg),
                Some(PathBuf::from("/home/ann/.config/apollosim"))
            );
        }
        assert_eq!(
            config_dir(Os::Mac, &home),
            Some(
                PathBuf::from("/home/ann")
                    .join("Library")
                    .join("Application Support")
                    .join("apollosim")
            )
        );
        assert_eq!(
            config_dir(
                Os::Windows,
                env(&[("APPDATA", "C:/Users/ann/AppData/Roaming")])
            ),
            Some(PathBuf::from("C:/Users/ann/AppData/Roaming").join("apollosim"))
        );
        for os in [Os::Unix, Os::Mac, Os::Windows] {
            assert_eq!(config_dir(os, env(&[])), None, "{os:?}");
        }
        assert_eq!(config_dir(Os::Windows, &home), None);
    }

    #[test]
    fn the_platform_store_ends_with_the_file_name() {
        if let Some(path) = Store::platform().path {
            assert!(path.ends_with(Path::new("apollosim").join(FILE)));
        }
    }

    #[test]
    fn missing_empty_and_valid_files_load_without_warning() {
        let cases = [
            (None, None),
            (Some(""), None),
            (Some("theme = \"latte\"\n"), Some(Flavor::Latte)),
            (Some("theme = \"Frappé\""), Some(Flavor::Frappe)),
            (
                Some("# mine\ntheme = \"macchiato\"\nunits = \"metric\"\n[later]\nx = 1\n"),
                Some(Flavor::Macchiato),
            ),
        ];
        for (i, (content, theme)) in cases.into_iter().enumerate() {
            let (store, _) = store_with(&format!("load-ok-{i}"), content);
            let expected = Settings {
                theme,
                ..Settings::default()
            };
            assert_eq!(store.load(), (expected, None), "{content:?}");
        }
        assert_eq!(Store::new(None).load(), (Settings::default(), None));
    }

    #[test]
    fn damaged_files_give_defaults_and_one_warning_line() {
        let cases = [
            ("theme = ", "invalid"),
            ("theme = 3", "theme must be a string"),
            ("theme = \"dracula\"", "unknown theme 'dracula'"),
            ("[theme]\nname = \"latte\"", "theme must be a string"),
        ];
        for (i, (content, reason)) in cases.into_iter().enumerate() {
            let (store, path) = store_with(&format!("load-bad-{i}"), Some(content));
            let (settings, warning) = store.load();
            assert_eq!(settings, Settings::default(), "{content}");
            let warning = warning.expect(content);
            assert!(
                warning.starts_with(&format!("ignored {}: ", path.display())),
                "{warning}"
            );
            assert!(warning.contains(reason), "{warning}");
            assert!(!warning.contains('\n'), "{warning}");
        }
        // A folder where the file should be cannot be read.
        let (store, path) = store_with("load-dir", None);
        fs::create_dir(&path).unwrap();
        let (settings, warning) = store.load();
        assert_eq!(settings, Settings::default());
        assert!(warning.unwrap().starts_with("ignored "));
    }

    #[test]
    fn save_creates_the_folder_and_round_trips() {
        let path = scratch("save-new").join("deep").join("er").join(FILE);
        let store = Store::new(Some(path.clone()));
        store.save(Setting::Theme(Flavor::Frappe)).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "theme = \"frappe\"\n");
        assert_eq!(store.load().0.theme, Some(Flavor::Frappe));
        store.save(Setting::Theme(Flavor::Latte)).unwrap();
        assert_eq!(
            store.load(),
            (
                Settings {
                    theme: Some(Flavor::Latte),
                    ..Settings::default()
                },
                None
            )
        );
        let names: Vec<_> = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, [FILE], "no temporary file is left behind");
    }

    #[test]
    fn save_keeps_unknown_keys_and_replaces_a_damaged_file() {
        let (store, path) =
            store_with("save-keep", Some("units = \"metric\"\ntheme = \"mocha\"\n"));
        store.save(Setting::Theme(Flavor::Latte)).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("units = \"metric\""), "{text}");
        assert!(text.contains("theme = \"latte\""), "{text}");

        let (store, path) = store_with("save-damaged", Some("theme = = ="));
        store.save(Setting::Theme(Flavor::Mocha)).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "theme = \"mocha\"\n");
    }

    #[test]
    fn save_failures_are_one_line_messages() {
        // The folder cannot be created: a file is in the way.
        let blocker = scratch("save-fail").join("blocker");
        fs::write(&blocker, "").unwrap();
        let path = blocker.join(FILE);
        let message = Store::new(Some(path.clone()))
            .save(Setting::Theme(Flavor::Latte))
            .unwrap_err();
        assert!(
            message.starts_with(&format!("could not save settings to {}: ", path.display())),
            "{message}"
        );
        assert!(!message.contains('\n'));
        assert_eq!(
            Store::new(None)
                .save(Setting::Theme(Flavor::Latte))
                .unwrap_err(),
            "could not save settings: no configuration folder (HOME or APPDATA is not set)"
        );
    }

    /// Runs `session` with a fake screen that presses `t` `presses` times; returns the flavor the
    /// screen started with and what was written on stderr.
    fn play(theme: Option<Flavor>, store: &Store, presses: usize) -> (Flavor, String) {
        let options = Options {
            theme,
            ..Options::default()
        };
        let (look, err) = play_with(options, ColorDepth::TrueColor, store, presses);
        (look.flavor, err)
    }

    /// Like [`play`], with every option and a detected depth; returns the whole look.
    fn play_with(
        options: Options,
        detected: ColorDepth,
        store: &Store,
        presses: usize,
    ) -> (Look, String) {
        let mut err = Vec::new();
        let mut started = None;
        session(options, detected, store, &mut err, |look, save| {
            started = Some(look);
            let mut f = look.flavor;
            for _ in 0..presses {
                f = f.next();
                save(Setting::Theme(f));
            }
            Ok::<(), ()>(())
        })
        .unwrap();
        (started.unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn the_effective_flavor_is_option_then_file_then_mocha() {
        let (empty, _) = store_with("session-empty", None);
        assert_eq!(play(None, &empty, 0), (Flavor::Mocha, String::new()));
        let (saved, _) = store_with("session-saved", Some("theme = \"frappe\""));
        assert_eq!(play(None, &saved, 0), (Flavor::Frappe, String::new()));
        assert_eq!(
            play(Some(Flavor::Latte), &saved, 0),
            (Flavor::Latte, String::new())
        );
        // The option is not saved by itself.
        assert_eq!(saved.load().0.theme, Some(Flavor::Frappe));
        // Choices made with t are, even when the session started from the option.
        play(Some(Flavor::Macchiato), &saved, 1);
        assert_eq!(saved.load().0.theme, Some(Flavor::Mocha));
    }

    #[test]
    fn a_session_does_not_create_a_file_until_a_change() {
        let (store, path) = store_with("session-nofile", None);
        play(None, &store, 0);
        assert!(!path.exists());
        play(None, &store, 2);
        assert_eq!(store.load().0.theme, Some(Flavor::Frappe));
    }

    #[test]
    fn warnings_come_after_the_screen_once_each() {
        let (store, path) = store_with("session-warn", Some("theme = 3"));
        let (flavor, err) = play(None, &store, 0);
        assert_eq!(flavor, Flavor::Mocha);
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.starts_with(&format!("warning: ignored {}", path.display())));

        let blocker = scratch("session-fail").join("blocker");
        fs::write(&blocker, "").unwrap();
        let store = Store::new(Some(blocker.join(FILE)));
        let (_, err) = play(None, &store, 3);
        assert_eq!(err.lines().count(), 1, "first failure only: {err}");
        assert!(err.starts_with("warning: could not save settings to "));
    }

    #[test]
    fn the_screen_result_is_returned_and_warnings_still_written() {
        let (store, _) = store_with("session-err", Some("theme = 3"));
        let mut err = Vec::new();
        let result = session(
            Options::default(),
            ColorDepth::TrueColor,
            &store,
            &mut err,
            |_, _| Err::<(), _>("boom"),
        );
        assert_eq!(result, Err("boom"));
        assert!(String::from_utf8(err).unwrap().starts_with("warning: "));
    }

    #[test]
    fn display_keys_are_read() {
        let (store, _) = store_with(
            "display-ok",
            Some("nerd_font = false\ncolors = \"256\"\ntheme = \"latte\"\n"),
        );
        assert_eq!(
            store.load(),
            (
                Settings {
                    theme: Some(Flavor::Latte),
                    nerd_font: Some(false),
                    colors: Some(ColorMode::Palette256),
                    hints: None,
                },
                None
            )
        );
        let (store, _) = store_with("display-true", Some("nerd_font = true\ncolors = \"24bit\""));
        let settings = store.load().0;
        assert_eq!(
            (settings.nerd_font, settings.colors),
            (Some(true), Some(ColorMode::TrueColor))
        );
    }

    #[test]
    fn bad_display_values_make_the_file_ignored() {
        for (i, (content, reason)) in [
            ("nerd_font = \"no\"", "nerd_font must be true or false"),
            ("nerd_font = 0", "nerd_font must be true or false"),
            ("colors = \"16\"", "colors must be auto, truecolor or 256"),
            ("colors = 256", "colors must be auto, truecolor or 256"),
        ]
        .into_iter()
        .enumerate()
        {
            let (store, _) = store_with(&format!("display-bad-{i}"), Some(content));
            let (settings, warning) = store.load();
            assert_eq!(settings, Settings::default(), "{content}");
            assert!(warning.unwrap().contains(reason), "{content}");
        }
    }

    #[test]
    fn saving_the_theme_keeps_the_display_keys() {
        let (store, _) = store_with("display-keep", Some("nerd_font = false\ncolors = \"256\""));
        store.save(Setting::Theme(Flavor::Frappe)).unwrap();
        assert_eq!(
            store.load().0,
            Settings {
                theme: Some(Flavor::Frappe),
                nerd_font: Some(false),
                colors: Some(ColorMode::Palette256),
                hints: None,
            }
        );
    }

    #[test]
    fn each_display_choice_is_option_then_file_then_default() {
        let (empty, _) = store_with("look-empty", None);
        let (look, _) = play_with(Options::default(), ColorDepth::Palette256, &empty, 0);
        assert_eq!(
            look,
            Look {
                flavor: Flavor::Mocha,
                nerd_font: true,
                depth: ColorDepth::Palette256,
                hints: true,
                measure_cells: false,
            }
        );
        let (look, _) = play_with(Options::default(), ColorDepth::TrueColor, &empty, 0);
        assert_eq!(look.depth, ColorDepth::TrueColor);

        let (file, _) = store_with(
            "look-file",
            Some("nerd_font = false\ncolors = \"truecolor\""),
        );
        let (look, _) = play_with(Options::default(), ColorDepth::Palette256, &file, 0);
        assert_eq!((look.nerd_font, look.depth), (false, ColorDepth::TrueColor));

        let options = Options {
            theme: None,
            nerd_font: Some(true),
            colors: Some(ColorMode::Palette256),
            hints: None,
            screen: Screen::Missions,
            apollo11_alarms: false,
        };
        let (look, _) = play_with(options, ColorDepth::TrueColor, &file, 0);
        assert_eq!((look.nerd_font, look.depth), (true, ColorDepth::Palette256));

        let auto = Options {
            colors: Some(ColorMode::Auto),
            ..Options::default()
        };
        let (look, _) = play_with(auto, ColorDepth::Palette256, &file, 0);
        assert_eq!(
            look.depth,
            ColorDepth::Palette256,
            "auto on the command line wins"
        );
    }

    #[test]
    fn hints_are_parsed_saved_and_on_by_default() {
        let (store, _) = store_with("hints-file", Some("hints = false\nnerd_font = false"));
        assert_eq!(store.load().0.hints, Some(false));
        let (bad, _) = store_with("hints-bad", Some("hints = \"no\""));
        let (settings, warning) = bad.load();
        assert_eq!(settings, Settings::default());
        assert!(warning.unwrap().ends_with("hints must be true or false"));
        // Saving the hints keeps the other keys, and the theme keeps the hints.
        store.save(Setting::Hints(true)).unwrap();
        store.save(Setting::Theme(Flavor::Latte)).unwrap();
        let settings = store.load().0;
        assert_eq!(
            (settings.hints, settings.nerd_font, settings.theme),
            (Some(true), Some(false), Some(Flavor::Latte))
        );
        // The session: on by default, the file next, the option first.
        let (empty, _) = store_with("hints-empty", None);
        let (look, _) = play_with(Options::default(), ColorDepth::TrueColor, &empty, 0);
        assert!(look.hints);
        let (off, _) = store_with("hints-off", Some("hints = false"));
        let (look, _) = play_with(Options::default(), ColorDepth::TrueColor, &off, 0);
        assert!(!look.hints);
        let no_hints = Options {
            hints: Some(false),
            ..Options::default()
        };
        let (look, _) = play_with(no_hints, ColorDepth::TrueColor, &store, 0);
        assert!(!look.hints);
    }
}
