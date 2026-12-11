//! [`Dsky`]: the DSKY panel content, drawn from an [`apollosim_agc::dsky::Display`].
//!
//! Two arrangements:
//! - **full**: the mock-ups' (status lamps beside the electroluminescent display, keypad below);
//! - **compact**: for the compact cockpit, with lamps, display and keypad side by side.

use std::time::Duration;

use apollosim_agc::dsky::{Display, Key, Light, Pair};
use ratatui::{
    buffer::Buffer,
    layout::{Rect, Size},
    style::{Color, Style},
    widgets::{Block, BorderType, Widget},
};

use super::{Pill, Register, StatusLight};
use crate::theme::{Theme, mix};

/// Smallest area for the full arrangement, as in the mock-ups.
pub const DSKY_FULL: Size = Size::new(59, 33);
/// Smallest area for the compact arrangement.
pub const DSKY_COMPACT: Size = Size::new(118, 23);

/// Whether flashing VERB/NOUN digits are lit at `elapsed` real time: lit for 1/3 s, dark for
/// 1/3 s (1.5 Hz).
pub fn blink_on(elapsed: Duration) -> bool {
    // In thirds of a second: even thirds are lit.
    (elapsed.as_nanos() * 3 / 1_000_000_000).is_multiple_of(2)
}

/// The keypad rows, as on the real DSKY, with the cell width of each column.
const KEYPAD: [[Option<Key>; 7]; 3] = [
    [
        None,
        Some(Key::Plus),
        Some(Key::Digit(7)),
        Some(Key::Digit(8)),
        Some(Key::Digit(9)),
        Some(Key::Clr),
        None,
    ],
    [
        Some(Key::Verb),
        Some(Key::Minus),
        Some(Key::Digit(4)),
        Some(Key::Digit(5)),
        Some(Key::Digit(6)),
        Some(Key::Pro),
        Some(Key::Entr),
    ],
    [
        Some(Key::Noun),
        Some(Key::Digit(0)),
        Some(Key::Digit(1)),
        Some(Key::Digit(2)),
        Some(Key::Digit(3)),
        Some(Key::KeyRel),
        Some(Key::Rset),
    ],
];
const KEY_WIDTHS: [u16; 7] = [8, 5, 5, 5, 5, 11, 8];

/// Which arrangement a [`Dsky`] takes in `area`: compact or full.
fn is_compact(area: Rect) -> bool {
    let fits = |size: Size| area.width >= size.width && area.height >= size.height;
    !fits(DSKY_FULL) && fits(DSKY_COMPACT)
}

/// Every key with the cells of its pill, for a [`Dsky`] filling `area` (before clipping).
fn keys(area: Rect) -> impl Iterator<Item = (Key, Rect)> {
    let (x, y) = if is_compact(area) {
        (area.x + 59, area.y + 9)
    } else {
        (area.x + 3, area.y + 28)
    };
    (0u16..).zip(KEYPAD).flat_map(move |(r, row)| {
        let mut kx = x;
        row.into_iter()
            .zip(KEY_WIDTHS)
            .filter_map(move |(key, w)| {
                let cell = Rect::new(kx, y + r * 2, w, 1);
                kx += w + 1;
                key.map(|key| (key, cell))
            })
            .collect::<Vec<_>>()
    })
}

/// The key drawn at (`column`, `row`) when a [`Dsky`] fills `area`, if any.
pub fn key_at(area: Rect, column: u16, row: u16) -> Option<Key> {
    keys(area)
        .find(|(_, cell)| {
            // Only a key drawn whole can be hit.
            area.contains(cell.as_position())
                && area.contains((cell.right() - 1, cell.y).into())
                && cell.contains((column, row).into())
        })
        .map(|(key, _)| key)
}

/// The DSKY: status lamps, the electroluminescent display and the keypad.
///
/// It takes the full arrangement when the area is at least [`DSKY_FULL`], else the compact one
/// when it is at least [`DSKY_COMPACT`], else the full one clipped. Nothing outside the area is
/// touched.
#[derive(Clone, Copy, Debug)]
pub struct Dsky<'a> {
    theme: &'a Theme,
    display: &'a Display,
    blink_on: bool,
    pressed: Option<Key>,
}

impl<'a> Dsky<'a> {
    /// The DSKY showing `display`, flashing digits lit.
    pub fn new(theme: &'a Theme, display: &'a Display) -> Self {
        Self {
            theme,
            display,
            blink_on: true,
            pressed: None,
        }
    }

    /// Draws `key` pressed.
    pub fn pressed(mut self, key: Option<Key>) -> Self {
        self.pressed = key;
        self
    }

    /// The blink phase (see [`blink_on`]): when false, flashing VERB/NOUN digits are dark.
    pub fn blink_on(mut self, on: bool) -> Self {
        self.blink_on = on;
        self
    }

    /// VERB and NOUN as shown: dark during the off phase of a flash.
    fn verb_noun(&self) -> (Pair, Pair) {
        if self.display.flashing && !self.blink_on {
            (Pair::BLANK, Pair::BLANK)
        } else {
            (self.display.verb, self.display.noun)
        }
    }

    /// A lamp of the left or right column, 13 cells wide.
    fn lamp(&self, buf: &mut Buffer, light: Light, x: u16, y: u16) {
        StatusLight::new(self.theme, light.label())
            .width(11)
            .lit(self.display.light(light))
            .warning(light.is_warning())
            .render(Rect::new(x, y, 13, 1), buf);
    }

    /// An EL label pill (COMP ACTY, PROG, VERB, NOUN), green when on.
    fn label(&self, buf: &mut Buffer, x: u16, y: u16, text: &str, on: bool) {
        let t = self.theme;
        let (fg, bg) = if on {
            (t.crust, t.green)
        } else {
            (t.surface1, t.surface0)
        };
        pill(buf, t, x, y, text, fg, bg, t.crust);
    }

    /// Seven-segment digits.
    fn digits(&self, buf: &mut Buffer, x: u16, y: u16, text: &str) {
        let register = Register::new(self.theme, text).background(self.theme.crust);
        let width = register.width();
        register.render(Rect::new(x, y, width, 4), buf);
    }

    /// The display's bezel; returns its inner area.
    fn bezel(&self, buf: &mut Buffer, area: Rect) -> Rect {
        let t = self.theme;
        let bezel = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(t.surface1))
            .style(Style::new().bg(t.crust));
        let inner = bezel.inner(area);
        bezel.render(area, buf);
        inner
    }

    /// R1–R3 from row `y`, each under a rule, 5 rows apart.
    fn registers(&self, buf: &mut Buffer, x: u16, y: u16) {
        let t = self.theme;
        let rule = Style::new().fg(mix(t.crust, t.green, 0.45)).bg(t.crust);
        for (i, register) in (0u16..).zip(&self.display.r) {
            let ry = y + i * 5;
            buf.set_string(x, ry, "━".repeat(23), rule);
            self.digits(buf, x, ry + 1, &register.text());
        }
    }

    /// The keypad of the arrangement filling `area`.
    fn keypad(&self, buf: &mut Buffer, area: Rect) {
        let t = self.theme;
        for (key, cell) in keys(area) {
            let label = key.label();
            // The pill adds a space and a cap on each side.
            let text = format!("{label:^width$}", width = usize::from(cell.width - 4));
            let (fg, bg) = if self.pressed == Some(key) {
                (t.crust, t.text)
            } else {
                match key {
                    Key::Entr => (t.crust, t.green),
                    Key::Pro => (t.crust, t.peach),
                    Key::Verb | Key::Noun => (t.crust, t.lavender),
                    Key::Clr | Key::KeyRel | Key::Rset => (t.text, t.surface2),
                    _ => (t.text, t.surface1),
                }
            };
            pill(buf, t, cell.x, cell.y, &text, fg, bg, t.base);
        }
    }

    /// The mock-ups' arrangement in 59×33 at `area`'s corner.
    fn full(&self, buf: &mut Buffer, area: Rect) {
        let x0 = area.x + 1;
        for (i, light) in (0u16..).zip(Light::ALL) {
            self.lamp(buf, light, x0 + 14 * (i / 7), area.y + 2 + 4 * (i % 7));
        }
        let el = self.bezel(buf, Rect::new(x0 + 28, area.y, 29, 27));
        let (x, y) = (el.x + 2, el.y);
        let (verb, noun) = self.verb_noun();
        self.label(buf, x, y, "COMP ACTY", self.display.comp_acty);
        self.label(buf, x + 15, y, "PROG", true);
        self.digits(buf, x + 17, y + 1, &self.display.prog.text());
        self.label(buf, x, y + 5, "VERB", true);
        self.label(buf, x + 15, y + 5, "NOUN", true);
        self.digits(buf, x + 1, y + 6, &verb.text());
        self.digits(buf, x + 17, y + 6, &noun.text());
        self.registers(buf, x, y + 10);
        self.keypad(buf, area);
    }

    /// Lamps, display and keypad side by side in 118×23 at `area`'s corner.
    fn compact(&self, buf: &mut Buffer, area: Rect) {
        let x0 = area.x + 1;
        for (i, light) in (0u16..).zip(Light::ALL) {
            self.lamp(buf, light, x0 + 14 * (i / 7), area.y + 1 + 3 * (i % 7));
        }
        let el = self.bezel(buf, Rect::new(x0 + 28, area.y, 29, 23));
        let (x, y) = (el.x, el.y);
        let (verb, noun) = self.verb_noun();
        self.label(buf, x + 2, y, "COMP ACTY", self.display.comp_acty);
        for (dx, name, pair) in [
            (0, "PROG", self.display.prog),
            (10, "VERB", verb),
            (19, "NOUN", noun),
        ] {
            // Labels are 8 cells wide, digits 7: the digits sit one cell in.
            self.label(buf, x + dx, y + 1, name, true);
            self.digits(buf, x + dx + 1, y + 2, &pair.text());
        }
        self.registers(buf, x + 2, y + 6);
        self.keypad(buf, area);
    }
}

/// A pill at (x, y) on `outside`.
#[allow(clippy::too_many_arguments)]
fn pill(
    buf: &mut Buffer,
    t: &Theme,
    x: u16,
    y: u16,
    text: &str,
    fg: Color,
    bg: Color,
    outside: Color,
) {
    let pill = Pill::new(t, text).fg(fg).bg(bg).outside(outside);
    let width = pill.width();
    pill.render(Rect::new(x, y, width, 1), buf);
}

impl Widget for Dsky<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let clip = area.intersection(buf.area);
        if clip.is_empty() {
            return;
        }
        let compact = is_compact(area);
        let size = if compact { DSKY_COMPACT } else { DSKY_FULL };
        // Draw on a scratch buffer of the arrangement's size, seeded with what is under it, then
        // copy back only the cells inside the area.
        let canvas = Rect::new(area.x, area.y, size.width, size.height);
        let mut scratch = Buffer::empty(canvas);
        let shown = clip.intersection(canvas);
        for y in shown.top()..shown.bottom() {
            for x in shown.left()..shown.right() {
                scratch[(x, y)] = buf[(x, y)].clone();
            }
        }
        if compact {
            self.compact(&mut scratch, canvas);
        } else {
            self.full(&mut scratch, canvas);
        }
        for y in shown.top()..shown.bottom() {
            for x in shown.left()..shown.right() {
                buf[(x, y)] = scratch[(x, y)].clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};
    use apollosim_agc::dsky::{Digit, Light, Pair, Register};
    use ratatui::style::Modifier;

    /// The mock-up's P64 approach scene.
    fn p64() -> Display {
        let mut d = Display::default();
        d.prog = Pair::number(64).unwrap();
        d.verb = Pair::number(6).unwrap();
        d.noun = Pair::number(64).unwrap();
        d.comp_acty = true;
        d.r[0] = Register::from_value(35_042).unwrap();
        d.r[0].digits[2] = Digit::BLANK;
        d.r[1] = Register::from_value(-145).unwrap();
        d.r[2] = Register::from_value(5_200).unwrap();
        d
    }

    fn draw(d: &Display, size: Size, on: bool) -> Buffer {
        let t = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, size.width, size.height));
        Dsky::new(&t, d).blink_on(on).render(buf.area, &mut buf);
        buf
    }

    fn text(buf: &Buffer) -> String {
        (0..buf.area.height)
            .map(|y| {
                (0..buf.area.width)
                    .map(|x| buf[(x, y)].symbol())
                    .collect::<String>()
                    + "\n"
            })
            .collect()
    }

    const KEYS: [&str; 19] = [
        "VERB", "NOUN", "+", "-", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "CLR", "PRO",
        "KEY REL", "ENTR", "RSET",
    ];

    #[test]
    fn snapshots_full() {
        let d = p64();
        snapshot_flavors(
            "dsky_full",
            DSKY_FULL.width,
            DSKY_FULL.height,
            |t, area, buf| {
                Dsky::new(t, &d).render(area, buf);
            },
        );
    }

    #[test]
    fn snapshots_compact() {
        let d = p64();
        snapshot_flavors(
            "dsky_compact",
            DSKY_COMPACT.width,
            DSKY_COMPACT.height,
            |t, area, buf| {
                Dsky::new(t, &d).render(area, buf);
            },
        );
    }

    #[test]
    fn lamps_follow_the_model() {
        let t = Theme::default();
        let mut d = Display::default();
        d.set_light(Light::Prog, true);
        d.set_light(Light::Restart, true);
        d.set_light(Light::KeyRel, true);
        let buf = draw(&d, DSKY_FULL, true);
        for (i, light) in Light::ALL.into_iter().enumerate() {
            // Columns at 1 and 15, a lamp every 4 rows from row 2; the label centred on 13 cells.
            let (x, y) = (1 + 14 * (i as u16 / 7) + 6, 2 + 4 * (i as u16 % 7));
            let cell = &buf[(x, y)];
            assert_eq!(
                cell.modifier.contains(Modifier::BOLD),
                d.light(light),
                "{light:?}"
            );
            if d.light(light) {
                let colour = if light.is_warning() {
                    t.yellow
                } else {
                    t.rosewater
                };
                assert_eq!(cell.bg, colour, "{light:?}");
            }
        }
        let screen = text(&buf);
        for label in ["UPLINK ACTY", "GIMBAL LOCK", "OPR ERR", "TRACKER"] {
            assert!(screen.contains(label), "{label}");
        }
    }

    #[test]
    fn blink_is_one_and_a_half_hertz() {
        let ms = |n| Duration::from_millis(n);
        assert!(blink_on(ms(0)) && blink_on(ms(333)));
        assert!(!blink_on(ms(334)) && !blink_on(ms(666)));
        assert!(blink_on(ms(667)) && blink_on(ms(999)));
        assert!(!blink_on(ms(1000)) && blink_on(ms(1334)));
        // Equal halves over many periods.
        let on = (0..6000).filter(|&n| blink_on(ms(n))).count();
        assert!((2990..=3010).contains(&on), "{on}");
    }

    #[test]
    fn flashing_changes_only_the_verb_and_noun_digits() {
        let mut d = p64();
        d.flashing = true;
        let (on, off) = (draw(&d, DSKY_FULL, true), draw(&d, DSKY_FULL, false));
        // VERB digits at (33, 7) and NOUN digits at (49, 7), 7×4 each.
        let verb = Rect::new(33, 7, 7, 4);
        let noun = Rect::new(49, 7, 7, 4);
        let mut changed = 0;
        for (i, (a, b)) in on.content().iter().zip(off.content()).enumerate() {
            if a != b {
                let (x, y) = on.pos_of(i);
                assert!(
                    verb.contains((x, y).into()) || noun.contains((x, y).into()),
                    "({x}, {y})"
                );
                changed += 1;
            }
        }
        assert!(changed > 0);
        d.flashing = false;
        assert_eq!(draw(&d, DSKY_FULL, true), draw(&d, DSKY_FULL, false));
    }

    #[test]
    fn the_arrangement_follows_the_area() {
        let d = p64();
        // Full: the keypad rows at 28, 30, 32.
        let full = draw(&d, Size::new(120, 40), true);
        let row = |b: &Buffer, y: u16| {
            (0..b.area.width)
                .map(|x| b[(x, y)].symbol())
                .collect::<String>()
        };
        assert!(row(&full, 30).contains("ENTR"));
        // Compact: everything in 23 rows.
        let compact = draw(&d, DSKY_COMPACT, true);
        let screen = text(&compact);
        for part in KEYS
            .iter()
            .chain(&["COMP ACTY", "PROG", "UPLINK ACTY", "VEL"])
        {
            assert!(screen.contains(part), "{part}\n{screen}");
        }
        // Too small for both: the full arrangement, clipped.
        let small = draw(&d, Size::new(100, 20), true);
        assert!(text(&small).contains("UPLINK ACTY") && !text(&small).contains("ENTR"));
    }

    #[test]
    fn the_full_keypad_has_every_key() {
        let screen = text(&draw(&p64(), DSKY_FULL, true));
        for key in KEYS {
            assert!(screen.contains(key), "{key}");
        }
    }

    #[test]
    #[ignore = "timing; run in release"]
    fn drawing_is_fast() {
        let d = p64();
        let t = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 160, 48));
        let runs = 1000;
        let start = std::time::Instant::now();
        for _ in 0..runs {
            Dsky::new(&t, &d).render(Rect::new(100, 2, 59, 33), &mut buf);
        }
        let each = start.elapsed() / runs;
        println!("DSKY draw: {each:?}");
        assert!(each < Duration::from_millis(1), "{each:?}");
    }

    #[test]
    fn key_at_finds_every_key_in_both_arrangements() {
        for (size, offset) in [(DSKY_FULL, (5, 3)), (DSKY_COMPACT, (2, 1))] {
            let area = Rect::new(offset.0, offset.1, size.width, size.height);
            let t = Theme::default();
            let mut buf = Buffer::empty(Rect::new(0, 0, area.right() + 2, area.bottom() + 2));
            Dsky::new(&t, &p64()).render(area, &mut buf);
            let mut hits = 0;
            for key in Key::ALL {
                // Every cell of the key's pill hits it; the cells beside it do not.
                let cells: Vec<(u16, u16)> = (area.top()..area.bottom())
                    .flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
                    .filter(|&(x, y)| key_at(area, x, y) == Some(key))
                    .collect();
                assert!(!cells.is_empty(), "{key:?} at {size:?}");
                let row = cells[0].1;
                assert!(cells.iter().all(|&(_, y)| y == row), "{key:?} on one row");
                let text: String = cells.iter().map(|&(x, y)| buf[(x, y)].symbol()).collect();
                assert!(text.contains(key.label()), "{key:?}: {text:?} at {size:?}");
                hits += 1;
            }
            assert_eq!(hits, 19);
            // Misses: the top-left corner (a lamp column), the row between key rows, outside.
            assert_eq!(key_at(area, area.x + 2, area.y + 2), None);
            let (_, entr_row) = (area.top()..area.bottom())
                .flat_map(|y| (area.left()..area.right()).map(move |x| (x, y)))
                .find(|&(x, y)| key_at(area, x, y) == Some(Key::Entr))
                .unwrap();
            assert!((area.left()..area.right()).all(|x| key_at(area, x, entr_row - 1).is_none()));
            assert_eq!(key_at(area, area.right(), entr_row), None);
            assert_eq!(key_at(area, 0, 0), None);
        }
    }

    #[test]
    fn key_at_respects_a_clipped_area() {
        // Full arrangement in a short area: the keypad is cut off and cannot be hit.
        let area = Rect::new(0, 0, 59, 20);
        for y in 0..60 {
            for x in 0..80 {
                assert_eq!(key_at(area, x, y), None, "({x}, {y})");
            }
        }
    }

    #[test]
    fn a_pressed_key_changes_only_its_own_cells() {
        let area = Rect::new(0, 0, 59, 33);
        let d = p64();
        let t = Theme::default();
        for key in Key::ALL {
            let mut rest = Buffer::empty(area);
            Dsky::new(&t, &d).render(area, &mut rest);
            let mut pressed = Buffer::empty(area);
            Dsky::new(&t, &d)
                .pressed(Some(key))
                .render(area, &mut pressed);
            let mut changed = 0;
            for (i, (a, b)) in rest.content().iter().zip(pressed.content()).enumerate() {
                if a != b {
                    let (x, y) = rest.pos_of(i);
                    assert_eq!(key_at(area, x, y), Some(key), "({x}, {y})");
                    changed += 1;
                }
            }
            assert!(changed > 0, "{key:?}");
        }
    }

    #[test]
    fn stays_inside_its_area() {
        let d = p64();
        stays_inside(|t, area, buf| Dsky::new(t, &d).render(area, buf));
    }
}
