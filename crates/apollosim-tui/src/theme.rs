//! Colour themes built on the [Catppuccin](https://catppuccin.com) palette.
//!
//! The UI never uses raw palette colours directly: it goes through the
//! semantic roles of [`Theme`] so that the four flavors render consistently.

use catppuccin::{FlavorName, PALETTE};
use ratatui::style::Color;

/// One of the four Catppuccin flavors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Flavor {
    /// The light flavor.
    Latte,
    /// The lightest of the three dark flavors.
    Frappe,
    /// The medium dark flavor.
    Macchiato,
    /// The darkest flavor (default).
    #[default]
    Mocha,
}

impl Flavor {
    /// Every flavor, from light to darkest.
    pub const ALL: [Flavor; 4] = [
        Flavor::Latte,
        Flavor::Frappe,
        Flavor::Macchiato,
        Flavor::Mocha,
    ];

    /// Display name, e.g. `"Frappé"`.
    pub fn name(self) -> &'static str {
        match self {
            Flavor::Latte => "Latte",
            Flavor::Frappe => "Frappé",
            Flavor::Macchiato => "Macchiato",
            Flavor::Mocha => "Mocha",
        }
    }

    /// ASCII identifier for file names and settings, e.g. `"frappe"`.
    pub fn slug(self) -> &'static str {
        match self {
            Flavor::Latte => "latte",
            Flavor::Frappe => "frappe",
            Flavor::Macchiato => "macchiato",
            Flavor::Mocha => "mocha",
        }
    }

    /// The flavor called `name`: its [`slug`](Flavor::slug) or its [`name`](Flavor::name), in any
    /// letter case, so `"frappe"`, `"Frappé"` and `"FRAPPE"` all give [`Flavor::Frappe`].
    pub fn from_name(name: &str) -> Option<Flavor> {
        let name = name.to_lowercase();
        Flavor::ALL
            .into_iter()
            .find(|f| name == f.slug() || name == f.name().to_lowercase())
    }

    /// The following flavor in [`Flavor::ALL`], wrapping around.
    pub fn next(self) -> Flavor {
        let i = Flavor::ALL.iter().position(|f| *f == self).unwrap_or(0);
        Flavor::ALL[(i + 1) % Flavor::ALL.len()]
    }

    fn catppuccin(self) -> FlavorName {
        match self {
            Flavor::Latte => FlavorName::Latte,
            Flavor::Frappe => FlavorName::Frappe,
            Flavor::Macchiato => FlavorName::Macchiato,
            Flavor::Mocha => FlavorName::Mocha,
        }
    }
}

/// Semantic colours used by every widget.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// Flavor the colours come from.
    pub flavor: Flavor,
    /// Whether the flavor is dark (every flavor except Latte).
    pub dark: bool,
    /// Whether the terminal font has the Nerd Font glyphs (the rounded pill caps); when false,
    /// widgets use plain glyphs that every monospace font has. `true` from [`Theme::new`].
    pub nerd_font: bool,
    /// The height of a terminal cell over its width (APS-116): [`DEFAULT_CELL_RATIO`] unless the
    /// terminal reported its size in pixels. Half-block art scales its rows by
    /// [`Theme::pixel_aspect`] so that round things are drawn round.
    pub cell_ratio: f64,
    // Surfaces, from the deepest to the most raised.
    /// Catppuccin `crust`.
    pub crust: Color,
    /// Catppuccin `mantle`.
    pub mantle: Color,
    /// Catppuccin `base`.
    pub base: Color,
    /// Catppuccin `surface0`.
    pub surface0: Color,
    /// Catppuccin `surface1`.
    pub surface1: Color,
    /// Catppuccin `surface2`.
    pub surface2: Color,
    /// Catppuccin `overlay0`.
    pub overlay0: Color,
    /// Catppuccin `overlay1`.
    pub overlay1: Color,
    // Text.
    /// Catppuccin `subtext0`.
    pub subtext0: Color,
    /// Catppuccin `subtext1`.
    pub subtext1: Color,
    /// Catppuccin `text`.
    pub text: Color,
    // Accents.
    /// Catppuccin `rosewater`.
    pub rosewater: Color,
    /// Catppuccin `flamingo`.
    pub flamingo: Color,
    /// Catppuccin `pink`.
    pub pink: Color,
    /// Catppuccin `mauve`.
    pub mauve: Color,
    /// Catppuccin `red`.
    pub red: Color,
    /// Catppuccin `maroon`.
    pub maroon: Color,
    /// Catppuccin `peach`.
    pub peach: Color,
    /// Catppuccin `yellow`.
    pub yellow: Color,
    /// Catppuccin `green`.
    pub green: Color,
    /// Catppuccin `teal`.
    pub teal: Color,
    /// Catppuccin `sky`.
    pub sky: Color,
    /// Catppuccin `sapphire`.
    pub sapphire: Color,
    /// Catppuccin `blue`.
    pub blue: Color,
    /// Catppuccin `lavender`.
    pub lavender: Color,
}

/// The cell ratio assumed when the terminal does not report its size in pixels: cells twice as
/// tall as wide, so that a half-block pixel is square.
pub const DEFAULT_CELL_RATIO: f64 = 2.0;

impl Theme {
    /// Builds the theme of `flavor` from the Catppuccin palette.
    pub fn new(flavor: Flavor) -> Self {
        let f = match flavor.catppuccin() {
            FlavorName::Latte => &PALETTE.latte,
            FlavorName::Frappe => &PALETTE.frappe,
            FlavorName::Macchiato => &PALETTE.macchiato,
            FlavorName::Mocha => &PALETTE.mocha,
        };
        let c = |color: catppuccin::Color| Color::Rgb(color.rgb.r, color.rgb.g, color.rgb.b);
        let p = &f.colors;
        Theme {
            flavor,
            dark: f.dark,
            nerd_font: true,
            cell_ratio: DEFAULT_CELL_RATIO,
            crust: c(p.crust),
            mantle: c(p.mantle),
            base: c(p.base),
            surface0: c(p.surface0),
            surface1: c(p.surface1),
            surface2: c(p.surface2),
            overlay0: c(p.overlay0),
            overlay1: c(p.overlay1),
            subtext0: c(p.subtext0),
            subtext1: c(p.subtext1),
            text: c(p.text),
            rosewater: c(p.rosewater),
            flamingo: c(p.flamingo),
            pink: c(p.pink),
            mauve: c(p.mauve),
            red: c(p.red),
            maroon: c(p.maroon),
            peach: c(p.peach),
            yellow: c(p.yellow),
            green: c(p.green),
            teal: c(p.teal),
            sky: c(p.sky),
            sapphire: c(p.sapphire),
            blue: c(p.blue),
            lavender: c(p.lavender),
        }
    }

    /// The same theme, with Nerd Font glyphs on or off (see [`Theme::nerd_font`]).
    pub fn with_nerd_font(self, nerd_font: bool) -> Self {
        Self { nerd_font, ..self }
    }

    /// The same theme for cells `cell_ratio` times taller than wide (see [`Theme::cell_ratio`]).
    pub fn with_cell_ratio(self, cell_ratio: f64) -> Self {
        Self { cell_ratio, ..self }
    }

    /// The height of a half-block pixel over its width: half the cell ratio, exactly 1.0 for the
    /// default cells twice as tall as wide.
    pub fn pixel_aspect(&self) -> f64 {
        self.cell_ratio / DEFAULT_CELL_RATIO
    }

    /// The darkest ink of the flavor: deep space, shadows.
    pub fn void(&self) -> Color {
        if self.dark { self.crust } else { self.text }
    }

    /// The brightest ink of the flavor: sunlit regolith, white lights.
    pub fn glow(&self) -> Color {
        if self.dark { self.text } else { self.base }
    }

    /// Ramp from [`Theme::void`] (0.0) to [`Theme::glow`] (1.0).
    pub fn shade(&self, v: f64) -> Color {
        mix(self.void(), self.glow(), v)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::new(Flavor::default())
    }
}

/// Linear blend between two RGB colours (`t` in `0.0..=1.0`).
pub fn mix(a: Color, b: Color, t: f64) -> Color {
    let (Color::Rgb(ar, ag, ab), Color::Rgb(br, bg, bb)) = (a, b) else {
        return a;
    };
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    Color::Rgb(l(ar, br), l(ag, bg), l(ab, bb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flavors_are_found_by_slug_or_name_in_any_case() {
        for flavor in Flavor::ALL {
            assert_eq!(Flavor::from_name(flavor.slug()), Some(flavor));
            assert_eq!(Flavor::from_name(flavor.name()), Some(flavor));
            assert_eq!(
                Flavor::from_name(&flavor.slug().to_uppercase()),
                Some(flavor)
            );
        }
        for frappe in ["frappé", "FRAPPÉ", "Frappe", "fRaPpE"] {
            assert_eq!(Flavor::from_name(frappe), Some(Flavor::Frappe), "{frappe}");
        }
        for bad in ["", " mocha", "dracula", "mochaa", "frappè", "latté"] {
            assert_eq!(Flavor::from_name(bad), None, "{bad}");
        }
    }

    #[test]
    fn nerd_font_is_on_by_default_and_can_be_turned_off() {
        for flavor in Flavor::ALL {
            let t = Theme::new(flavor);
            assert!(t.nerd_font);
            assert!(!t.with_nerd_font(false).nerd_font);
            assert!(t.with_nerd_font(false).with_nerd_font(true).nerd_font);
        }
    }

    #[test]
    fn every_flavor_builds() {
        for flavor in Flavor::ALL {
            let theme = Theme::new(flavor);
            assert_eq!(theme.dark, flavor != Flavor::Latte);
        }
    }

    #[test]
    fn shade_spans_void_to_glow() {
        let theme = Theme::default();
        assert_eq!(theme.shade(0.0), theme.void());
        assert_eq!(theme.shade(1.0), theme.glow());
    }

    #[test]
    fn names_and_slugs_match_catppuccin() {
        let names: Vec<_> = Flavor::ALL.iter().map(|f| f.name()).collect();
        let slugs: Vec<_> = Flavor::ALL.iter().map(|f| f.slug()).collect();
        assert_eq!(names, ["Latte", "Frappé", "Macchiato", "Mocha"]);
        assert_eq!(slugs, ["latte", "frappe", "macchiato", "mocha"]);
    }

    #[test]
    fn mix_blends_rgb_and_keeps_non_rgb_unchanged() {
        let black = Color::Rgb(0, 0, 0);
        let white = Color::Rgb(255, 255, 255);
        assert_eq!(mix(black, white, 0.5), Color::Rgb(128, 128, 128));
        assert_eq!(mix(black, white, 2.0), white);
        assert_eq!(mix(Color::Reset, white, 0.5), Color::Reset);
    }

    #[test]
    fn the_default_cells_make_square_pixels() {
        let t = Theme::default();
        assert_eq!(t.cell_ratio, DEFAULT_CELL_RATIO);
        assert_eq!(t.pixel_aspect(), 1.0);
        let tall = t.with_cell_ratio(2.5);
        assert_eq!(tall.pixel_aspect(), 1.25);
    }

    #[test]
    fn next_cycles_through_all_flavors() {
        let mut f = Flavor::Latte;
        for _ in 0..4 {
            f = f.next();
        }
        assert_eq!(f, Flavor::Latte);
    }
}
