//! Terminal capabilities: the colour mode chosen by the player and the colour depth detected from
//! the environment.
//!
//! Nerd Font glyphs cannot be detected (a program cannot ask which glyphs the font has), so they
//! are an explicit choice (`--no-nerd-font`, `nerd_font = false`); only the colour depth is
//! detected.
//!
//! The cell ratio (APS-116) is measured: the terminal's window size in pixels over its size in
//! cells gives the height of a cell over its width, which the half-block art needs to draw round
//! things round.

use std::ffi::OsString;

use apollosim_tui::{color::ColorDepth, theme::DEFAULT_CELL_RATIO};

/// The colour mode asked for: detected, or forced.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorMode {
    /// Detected from the environment ([`detect`]).
    #[default]
    Auto,
    /// 24-bit colour.
    TrueColor,
    /// The 256-colour palette.
    Palette256,
}

/// The accepted names, for messages.
pub const MODES: &str = "auto, truecolor or 256";

impl ColorMode {
    /// The mode called `name`: `auto`, `truecolor` (or `24bit`) or `256`, in any letter case.
    pub fn from_name(name: &str) -> Option<ColorMode> {
        match name.to_ascii_lowercase().as_str() {
            "auto" => Some(ColorMode::Auto),
            "truecolor" | "24bit" => Some(ColorMode::TrueColor),
            "256" => Some(ColorMode::Palette256),
            _ => None,
        }
    }

    /// The depth to draw with: the forced one, or `detected` for [`ColorMode::Auto`].
    pub fn depth(self, detected: ColorDepth) -> ColorDepth {
        match self {
            ColorMode::Auto => detected,
            ColorMode::TrueColor => ColorDepth::TrueColor,
            ColorMode::Palette256 => ColorDepth::Palette256,
        }
    }
}

/// The colour depth the terminal declares through the environment `var`: 24-bit colour when
/// `COLORTERM` is `truecolor` or `24bit`, inside Windows Terminal (`WT_SESSION`), in terminals
/// known for it (`TERM_PROGRAM` iTerm.app, WezTerm, vscode, ghostty; `TERM` naming kitty,
/// alacritty, foot, ghostty or wezterm, or ending in `-direct`); the 256-colour palette otherwise.
pub fn detect(var: impl Fn(&str) -> Option<OsString>) -> ColorDepth {
    let get = |name| {
        var(name)
            .map(|v| v.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    };
    let colorterm = get("COLORTERM");
    let program = get("TERM_PROGRAM");
    let term = get("TERM");
    let truecolor = matches!(colorterm.as_str(), "truecolor" | "24bit")
        || var("WT_SESSION").is_some()
        || ["iterm.app", "wezterm", "vscode", "ghostty"].contains(&program.as_str())
        || ["kitty", "alacritty", "foot", "ghostty", "wezterm"]
            .iter()
            .any(|t| term.contains(t))
        || term.ends_with("-direct");
    if truecolor {
        ColorDepth::TrueColor
    } else {
        ColorDepth::Palette256
    }
}

/// The height of a cell over its width, from a window of `columns` × `rows` cells that is
/// `width` × `height` pixels: [`DEFAULT_CELL_RATIO`] when a size is zero or the ratio is not
/// between 1 and 4 (a terminal that does not report pixels, or reports nonsense).
pub fn cell_ratio(columns: u16, rows: u16, width: u16, height: u16) -> f64 {
    if columns == 0 || rows == 0 || width == 0 || height == 0 {
        return DEFAULT_CELL_RATIO;
    }
    let ratio = (f64::from(height) / f64::from(rows)) / (f64::from(width) / f64::from(columns));
    if (1.0..=4.0).contains(&ratio) {
        ratio
    } else {
        DEFAULT_CELL_RATIO
    }
}

/// The cell ratio of the terminal the program runs in; [`DEFAULT_CELL_RATIO`] if it cannot tell.
pub fn probe() -> f64 {
    crossterm::terminal::window_size().map_or(DEFAULT_CELL_RATIO, |w| {
        cell_ratio(w.columns, w.rows, w.width, w.height)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<OsString> {
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| OsString::from(v))
        }
    }

    #[test]
    fn modes_are_found_by_name() {
        for (name, mode) in [
            ("auto", ColorMode::Auto),
            ("AUTO", ColorMode::Auto),
            ("truecolor", ColorMode::TrueColor),
            ("TrueColor", ColorMode::TrueColor),
            ("24bit", ColorMode::TrueColor),
            ("256", ColorMode::Palette256),
        ] {
            assert_eq!(ColorMode::from_name(name), Some(mode), "{name}");
        }
        for bad in ["", "16", "true", "256color", " auto"] {
            assert_eq!(ColorMode::from_name(bad), None, "{bad}");
        }
    }

    #[test]
    fn auto_follows_detection_and_forced_modes_do_not() {
        for detected in [ColorDepth::TrueColor, ColorDepth::Palette256] {
            assert_eq!(ColorMode::Auto.depth(detected), detected);
            assert_eq!(ColorMode::TrueColor.depth(detected), ColorDepth::TrueColor);
            assert_eq!(
                ColorMode::Palette256.depth(detected),
                ColorDepth::Palette256
            );
        }
    }

    #[test]
    fn truecolor_terminals_are_detected() {
        let cases: [&'static [(&'static str, &'static str)]; 12] = [
            &[("COLORTERM", "truecolor")],
            &[("COLORTERM", "24bit"), ("TERM", "screen")],
            &[("COLORTERM", "TRUECOLOR")],
            &[("WT_SESSION", "1b2c")],
            &[("TERM_PROGRAM", "iTerm.app")],
            &[("TERM_PROGRAM", "WezTerm")],
            &[("TERM_PROGRAM", "vscode")],
            &[("TERM_PROGRAM", "ghostty")],
            &[("TERM", "xterm-kitty")],
            &[("TERM", "alacritty")],
            &[("TERM", "foot")],
            &[("TERM", "xterm-direct")],
        ];
        for pairs in cases {
            assert_eq!(detect(env(pairs)), ColorDepth::TrueColor, "{pairs:?}");
        }
    }

    #[test]
    fn other_terminals_get_256_colours() {
        let cases: [&'static [(&'static str, &'static str)]; 5] = [
            &[],
            &[("TERM", "xterm-256color")],
            &[("TERM", "screen-256color"), ("COLORTERM", "")],
            &[
                ("TERM_PROGRAM", "Apple_Terminal"),
                ("TERM", "xterm-256color"),
            ],
            &[("COLORTERM", "yes")],
        ];
        for pairs in cases {
            assert_eq!(detect(env(pairs)), ColorDepth::Palette256, "{pairs:?}");
        }
    }

    #[test]
    fn the_cell_ratio_comes_from_the_window_size_in_pixels() {
        // The reported terminal: 11.1 px wide and 28.5 px tall cells.
        let ratio = cell_ratio(200, 58, 2220, 1653);
        assert!((ratio - 2.5676).abs() < 1e-3, "{ratio}");
        // Cells twice as tall as wide.
        assert_eq!(cell_ratio(80, 24, 640, 384), 2.0);
    }

    #[test]
    fn an_unusable_report_gives_the_default_ratio() {
        for (c, r, w, h) in [
            (80, 24, 0, 0),
            (0, 24, 640, 384),
            (80, 0, 640, 384),
            (80, 24, 640, 100),
            (80, 24, 100, 2000),
        ] {
            assert_eq!(
                cell_ratio(c, r, w, h),
                DEFAULT_CELL_RATIO,
                "{c} {r} {w} {h}"
            );
        }
    }
}
