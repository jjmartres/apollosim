//! Meaning of an element (normal, good, info, warning, alarm), shared by every screen.
//!
//! Widgets that show a meaning take a [`Tone`] rather than a colour, so that the same meaning
//! always looks the same:
//!
//! | Tone | Theme role |
//! | --- | --- |
//! | [`Tone::Normal`] | `subtext1` |
//! | [`Tone::Good`] | `green` |
//! | [`Tone::Info`] | `sapphire` |
//! | [`Tone::Warn`] | `yellow` |
//! | [`Tone::Alarm`] | `red` |

use ratatui::style::Color;

use crate::theme::Theme;

/// The meaning of an element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Routine information.
    #[default]
    Normal,
    /// A nominal, positive event (a phase reached, a check passed).
    Good,
    /// Something worth noticing, neither good nor bad.
    Info,
    /// A caution: attention needed, not yet an emergency.
    Warn,
    /// An alarm.
    Alarm,
}

impl Tone {
    /// The theme colour of this tone.
    pub fn color(self, theme: &Theme) -> Color {
        match self {
            Tone::Normal => theme.subtext1,
            Tone::Good => theme.green,
            Tone::Info => theme.sapphire,
            Tone::Warn => theme.yellow,
            Tone::Alarm => theme.red,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::Flavor;

    #[test]
    fn tones_map_to_their_theme_roles_in_every_flavor() {
        for flavor in Flavor::ALL {
            let t = Theme::new(flavor);
            assert_eq!(Tone::Normal.color(&t), t.subtext1);
            assert_eq!(Tone::Good.color(&t), t.green);
            assert_eq!(Tone::Info.color(&t), t.sapphire);
            assert_eq!(Tone::Warn.color(&t), t.yellow);
            assert_eq!(Tone::Alarm.color(&t), t.red);
        }
        assert_eq!(Tone::default(), Tone::Normal);
    }
}
