//! The mission select screen's body, as in the mock-ups: the Earthrise art on the left, then the
//! APOLLOSIM title, the phase list and the chosen phase's briefing (APS-71).
//!
//! - From [`ART_FROM`] columns the art is drawn, [`ART_WIDTH`] wide; below, the menu takes the
//!   whole width.
//! - From [`TALL_FROM`] rows the title is the pixel font and the phases are listed every other
//!   row; below, a one-line title and one phase per row.
//!
//! Phases that cannot be flown yet read "coming soon". The header and the footer belong to the
//! application.
//!
//! The art costs more than a frame: [`MissionSelect::render_cached`] keeps it in an [`ArtCache`]
//! and repaints it only when the size or the flavor changes.

use apollosim_sim::mission::{Mission, Phase};
use ratatui::{
    buffer::{Buffer, Cell},
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    widgets::Widget,
};

use super::{HalfBlocks, Panel, Pill, canvas::overlay, put};
use crate::theme::{Flavor, Theme, mix};

/// The width from which the art is drawn (the full cockpit's).
pub const ART_FROM: u16 = 160;
/// The art's width, margins included.
pub const ART_WIDTH: u16 = 82;
/// The height from which the tall arrangement is used (the full cockpit's, less header and
/// footer).
pub const TALL_FROM: u16 = 46;

/// The art's caption.
const CAPTION: &str = "Earthrise · Apollo 8 · 24 Dec 1968";
/// The line under the title.
/// What follows the mission's name and date in the subtitle: the flight software.
const SOFTWARE: &str = "Luminary099 / Comanche055";
/// What a phase that cannot be flown reads.
pub const COMING_SOON: &str = "coming soon";

/// The mission select body: `phases`, with `chosen` highlighted and briefed.
#[derive(Clone, Copy, Debug)]
pub struct MissionSelect<'a> {
    theme: &'a Theme,
    phases: &'a [Phase],
    chosen: usize,
    options: &'a [Choice<'a>],
    mission: Mission,
}

/// A difficulty option shown in the briefing of a phase that can be flown: its key, its name and
/// its setting, e.g. `("a", "alarms", "off")`.
pub type Choice<'a> = (&'a str, &'a str, &'a str);

impl<'a> MissionSelect<'a> {
    /// The screen for `phases` with `chosen` (clamped to the list) chosen, drawn with `theme`.
    pub fn new(theme: &'a Theme, phases: &'a [Phase], chosen: usize) -> Self {
        Self {
            theme,
            phases,
            chosen,
            options: &[],
            mission: Mission::Apollo11,
        }
    }

    /// The mission named in the subtitle (Apollo 11 by default).
    pub fn mission(self, mission: Mission) -> Self {
        Self { mission, ..self }
    }

    /// Lists the difficulty `options` under the briefing of a phase that can be flown.
    pub fn options(self, options: &'a [Choice<'a>]) -> Self {
        Self { options, ..self }
    }
}

/// The art as last painted: where, in which flavor, and its cells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArtCache {
    /// The area, the flavor and the cell ratio's bits the cells were painted for.
    key: Option<(Rect, Flavor, u64)>,
    cells: Vec<Cell>,
}

impl Widget for MissionSelect<'_> {
    /// Draws everything, the art painted afresh.
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.render_cached(area, buf, &mut ArtCache::default());
    }
}

impl MissionSelect<'_> {
    /// Draws everything, the art taken from `cache` when it was painted at the same place in the
    /// same flavor (and kept there otherwise).
    pub fn render_cached(self, area: Rect, buf: &mut Buffer, cache: &mut ArtCache) {
        let area = area.intersection(buf.area);
        let t = self.theme;
        buf.set_style(area, Style::new().bg(t.crust).fg(t.text));
        let menu = if area.width >= ART_FROM {
            let [art, menu] =
                Layout::horizontal([Constraint::Length(ART_WIDTH), Constraint::Min(0)]).areas(area);
            earthrise(buf, t, art.inner(Margin::new(1, 0)), cache);
            menu
        } else {
            area
        };
        self.menu(buf, menu.inner(Margin::new(2, 0)));
    }

    fn menu(&self, buf: &mut Buffer, menu: Rect) {
        let t = self.theme;
        let tall = menu.height >= TALL_FROM;
        let rows = u16::try_from(self.phases.len()).unwrap_or(u16::MAX);
        let (title_rows, list_rows) = if tall {
            (4, rows.saturating_mul(2).saturating_add(2))
        } else {
            (1, rows.saturating_add(2))
        };
        let [_, title_area, _, subtitle, _, list, _, brief] = Layout::vertical([
            Constraint::Length(u16::from(tall)),
            Constraint::Length(title_rows),
            Constraint::Length(u16::from(tall)),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(list_rows),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(menu);
        if tall {
            title(buf, t, title_area, "APOLLOSIM");
        } else {
            let bold = Style::new().fg(t.mauve).add_modifier(Modifier::BOLD);
            put(
                buf,
                title_area,
                title_area.x,
                title_area.y,
                "APOLLOSIM",
                bold,
            );
        }
        let bold = Style::new().fg(t.text).add_modifier(Modifier::BOLD);
        let name = self.mission.name();
        put(buf, subtitle, subtitle.x, subtitle.y, name, bold);
        let x = subtitle.x + u16::try_from(name.chars().count()).unwrap_or(0);
        put(
            buf,
            subtitle,
            x,
            subtitle.y,
            &format!(" · {} · {SOFTWARE}", self.mission.date()),
            Style::new().fg(t.overlay1),
        );
        self.list(buf, list, if tall { 2 } else { 1 });
        self.briefing(buf, brief);
    }

    fn chosen(&self) -> Option<&Phase> {
        self.phases
            .get(self.chosen.min(self.phases.len().saturating_sub(1)))
    }

    /// The phase list, a row every `step` rows.
    fn list(&self, buf: &mut Buffer, area: Rect, step: u16) {
        let t = self.theme;
        let panel = Panel::new(t, "Mission phases")
            .accent(t.green)
            .focused(true);
        let inner = panel.block().inner(area);
        panel.render(area, buf);
        if inner.width < 3 {
            return;
        }
        let chosen = self.chosen();
        for (i, phase) in self.phases.iter().enumerate() {
            let Some(y) = u16::try_from(i)
                .ok()
                .and_then(|i| i.checked_mul(step))
                .map(|dy| inner.y + step / 2 + dy)
                .filter(|&y| y < inner.bottom())
            else {
                break;
            };
            let row = Rect::new(inner.x + 1, y, inner.width - 2, 1);
            let selected = chosen.is_some_and(|c| std::ptr::eq(c, phase));
            let flyable = phase.flyable();
            let bg = if selected { t.surface0 } else { t.base };
            if selected {
                buf.set_style(row, Style::new().bg(bg));
                put(buf, row, row.x, y, "▌", Style::new().fg(t.green).bg(bg));
            }
            let num = if selected && flyable {
                t.green
            } else {
                t.overlay0
            };
            put(
                buf,
                row,
                row.x + 2,
                y,
                phase.number,
                Style::new().fg(num).bg(bg),
            );
            let name = match (selected, flyable) {
                (true, true) => Style::new().fg(t.text).add_modifier(Modifier::BOLD),
                (true, false) => Style::new().fg(t.subtext0).add_modifier(Modifier::BOLD),
                (false, true) => Style::new().fg(t.subtext1),
                (false, false) => Style::new().fg(t.overlay1),
            };
            put(buf, row, row.x + 6, y, phase.name, name.bg(bg));
            let tag = if flyable { phase.programs } else { COMING_SOON };
            let width = Pill::new(t, tag).width();
            let tx = row.right().saturating_sub(width + 1).max(row.x);
            if selected && flyable {
                Pill::new(t, tag)
                    .fg(t.crust)
                    .bg(t.green)
                    .outside(bg)
                    .render(Rect::new(tx, y, width, 1).intersection(row), buf);
            } else {
                let style = if flyable {
                    Style::new().fg(t.overlay0)
                } else {
                    Style::new().fg(t.overlay0).add_modifier(Modifier::ITALIC)
                };
                put(buf, row, tx + 2, y, tag, style.bg(bg));
            }
        }
    }

    /// The chosen phase's briefing: heading, text, then the pills.
    fn briefing(&self, buf: &mut Buffer, area: Rect) {
        let t = self.theme;
        let panel = Panel::new(t, "Briefing").accent(t.peach).focused(false);
        let inner = panel.block().inner(area).inner(Margin::new(1, 1));
        panel.render(area, buf);
        let Some(phase) = self.chosen() else {
            return;
        };
        if inner.width == 0 || inner.height == 0 {
            return;
        }
        let heading = Style::new().fg(t.peach).add_modifier(Modifier::BOLD);
        put(buf, inner, inner.x, inner.y, phase.heading, heading);
        let body = Style::new().fg(t.subtext1);
        let mut y = inner.y.saturating_add(2);
        for line in wrap(phase.briefing, usize::from(inner.width)) {
            if y >= inner.bottom() {
                return;
            }
            put(buf, inner, inner.x, y, &line, body);
            y += 1;
        }
        let y = y.saturating_add(1);
        if y >= inner.bottom() {
            return;
        }
        let row = Rect::new(inner.x, y, inner.width, 1);
        let mut pills: Vec<Pill> = vec![];
        match phase.flight {
            Some(flight) => {
                let dots: String = (1..=5)
                    .map(|i| if i <= flight.difficulty { '●' } else { '○' })
                    .collect();
                pills.push(
                    Pill::new(t, format!("difficulty {dots}"))
                        .fg(t.crust)
                        .bg(t.yellow),
                );
                pills.push(
                    Pill::new(t, format!("{} min", flight.minutes))
                        .fg(t.text)
                        .bg(t.surface1),
                );
                if !flight.alarms.is_empty() {
                    let codes: Vec<String> = flight.alarms.iter().map(u16::to_string).collect();
                    pills.push(
                        Pill::new(t, format!("alarms {}", codes.join(" · ")))
                            .fg(t.crust)
                            .bg(t.red),
                    );
                }
            }
            None => pills.push(Pill::new(t, COMING_SOON).fg(t.text).bg(t.surface1)),
        }
        let mut x = row.x;
        for pill in pills {
            let width = pill.width();
            pill.outside(t.base)
                .render(Rect::new(x, y, width, 1).intersection(row), buf);
            x = x.saturating_add(width + 1);
        }
        if phase.flight.is_none() {
            return;
        }
        // One column, or two side by side when the rows left are too few.
        let top = y.saturating_add(2);
        let rows = usize::from(inner.bottom().saturating_sub(top));
        if rows == 0 {
            return;
        }
        let per_column = if self.options.len() > rows {
            self.options.len().div_ceil(2)
        } else {
            self.options.len()
        };
        let half = inner.width / 2;
        for (i, (key, name, value)) in self.options.iter().enumerate() {
            let (column, row) = (i / per_column.max(1), i % per_column.max(1));
            let Ok(row) = u16::try_from(row) else { break };
            let y = top.saturating_add(row);
            if y >= inner.bottom() {
                continue;
            }
            let x = if column == 0 {
                inner.x
            } else {
                inner.x.saturating_add(half)
            };
            let x = put_span(buf, inner, x, y, key, Style::new().fg(t.mauve));
            let x = put_span(buf, inner, x + 1, y, name, body);
            put(buf, inner, x + 1, y, value, Style::new().fg(t.lavender));
        }
    }
}

/// Writes `text` at (`x`, `y`) inside `clip`; returns the column after it.
fn put_span(buf: &mut Buffer, clip: Rect, x: u16, y: u16, text: &str, style: Style) -> u16 {
    put(buf, clip, x, y, text, style);
    x.saturating_add(u16::try_from(text.chars().count()).unwrap_or(u16::MAX))
}

/// `text` cut into lines of at most `width` characters at spaces (a longer word is cut).
pub(crate) fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut line = String::new();
    for word in text.split_whitespace() {
        let mut word: String = word.chars().take(width).collect();
        if line.is_empty() {
            std::mem::swap(&mut line, &mut word);
        } else if line.chars().count() + 1 + word.chars().count() <= width {
            line.push(' ');
            line.push_str(&word);
        } else {
            lines.push(std::mem::replace(&mut line, word));
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

// ---------------------------------------------------------------------------
// Title in the pixel font
// ---------------------------------------------------------------------------

/// The glyphs of the title, 5×7.
const FONT: &[(char, [&str; 7])] = &[
    (
        'A',
        [
            ".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
        ],
    ),
    (
        'P',
        [
            "####.", "#...#", "#...#", "####.", "#....", "#....", "#....",
        ],
    ),
    (
        'O',
        [
            ".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.",
        ],
    ),
    (
        'L',
        [
            "#....", "#....", "#....", "#....", "#....", "#....", "#####",
        ],
    ),
    (
        'S',
        [
            ".####", "#....", "#....", ".###.", "....#", "....#", "####.",
        ],
    ),
    (
        'I',
        [
            "#####", "..#..", "..#..", "..#..", "..#..", "..#..", "#####",
        ],
    ),
    (
        'M',
        [
            "#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#",
        ],
    ),
];

/// `text` in the pixel font, with a horizontal gradient and a soft drop shadow, in `area`.
fn title(buf: &mut Buffer, t: &Theme, area: Rect, text: &str) {
    let glyphs: Vec<&[&str; 7]> = text
        .chars()
        .filter_map(|ch| FONT.iter().find(|(c, _)| *c == ch).map(|(_, g)| g))
        .collect();
    let w = glyphs.len() * 6;
    let on = |px: usize, py: usize| -> bool {
        let (gi, gx) = (px / 6, px % 6);
        gx < 5 && py < 7 && gi < glyphs.len() && glyphs[gi][py].as_bytes()[gx] == b'#'
    };
    let shadow = mix(t.crust, t.surface0, 0.8);
    let width = (w + 1).min(usize::from(area.width));
    let height = 8.min(usize::from(area.height) * 2);
    super::canvas::bitmap_in(buf, area, area.x, area.y, width, height, |px, py| {
        if on(px, py) {
            mix(t.mauve, t.sapphire, px as f64 / w as f64)
        } else if px > 0 && py > 0 && on(px - 1, py - 1) {
            shadow
        } else {
            t.crust
        }
    });
}

// ---------------------------------------------------------------------------
// Earthrise
// ---------------------------------------------------------------------------

/// The art panel: the Moon, close, with the Earth rising behind it, and the caption.
fn earthrise(buf: &mut Buffer, t: &Theme, area: Rect, cache: &mut ArtCache) {
    let panel = Panel::new(t, "Earthrise").accent(t.blue).focused(false);
    let canvas = panel.block().inner(area);
    panel.render(area, buf);
    let key = Some((canvas, t.flavor, t.cell_ratio.to_bits()));
    let cells = canvas.positions();
    if cache.key == key {
        for (position, cell) in cells.zip(&cache.cells) {
            buf[position] = cell.clone();
        }
    } else {
        paint(buf, t, canvas);
        cache.key = key;
        cache.cells = cells.map(|position| buf[position].clone()).collect();
    }
    caption(buf, t, canvas);
}

/// The Moon, the Earth and the stars in `canvas`, in units of a pixel's width: a pixel row is
/// [`Theme::pixel_aspect`] units tall, so that the bodies are round on screen (APS-116).
fn paint(buf: &mut Buffer, t: &Theme, canvas: Rect) {
    let aspect = t.pixel_aspect();
    let w = f64::from(canvas.width);
    let h = f64::from(canvas.height) * 2.0 * aspect;
    let (mx, my, mr) = (w * 0.42, h * 0.68, h * 0.52);
    let (ex, ey, er) = (w * 0.80, h * 0.20, h * 0.09);
    let light = (-0.62f64, -0.30f64, 0.72f64);
    let void = t.void();
    HalfBlocks::new(t, |t: &Theme, x: f64, row: f64| {
        let y = row * aspect;
        let (dx, dy) = ((x - mx) / mr, (y - my) / mr);
        let d2 = dx * dx + dy * dy;
        if d2 < 1.0 {
            let dz = (1.0 - d2).sqrt();
            let lambert = (dx * light.0 + dy * light.1 + dz * light.2).max(0.0);
            let maria = fbm(dx * 2.2 + 3.0, dy * 2.2, 11);
            let albedo = 0.80 - 0.30 * ((maria - 0.52) * 8.0).clamp(0.0, 1.0)
                + 0.10 * fbm(dx * 12.0, dy * 12.0, 4);
            let crater = crater_shade(dx * 9000.0 / dz.max(0.25), dy * 9000.0, 60.0) * 0.22;
            return t.shade((albedo + crater) * lambert.powf(0.8));
        }
        let (ux, uy) = ((x - ex) / er, (y - ey) / er);
        if ux * ux + uy * uy < 1.0 {
            return earth(t, ux, uy);
        }
        let s = hash(x as i64, row as i64, 7);
        if s.is_multiple_of(89) {
            return mix(void, star(t), 0.25 + unit(s) * 0.75);
        }
        void
    })
    .render(canvas, buf);
}

/// The art's caption, over the pixels.
fn caption(buf: &mut Buffer, t: &Theme, canvas: Rect) {
    if canvas.width > 2 && canvas.height > 1 {
        let room = usize::from(canvas.width - 2);
        let caption: String = CAPTION.chars().take(room).collect();
        overlay(buf, canvas.x + 2, canvas.y + 1, &caption, t.overlay1, false);
    }
}

fn hash(x: i64, y: i64, seed: u64) -> u64 {
    let mut z = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ seed.wrapping_mul(0x1656_67B1_9E37_79F9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn value_noise(x: f64, y: f64, seed: u64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let v = |i: i64, j: i64| unit(hash(x0 as i64 + i, y0 as i64 + j, seed));
    let a = v(0, 0) + (v(1, 0) - v(0, 0)) * sx;
    let b = v(0, 1) + (v(1, 1) - v(0, 1)) * sx;
    a + (b - a) * sy
}

fn fbm(x: f64, y: f64, seed: u64) -> f64 {
    (0..4u64)
        .map(|o| {
            let f = 2f64.powi(o as i32);
            value_noise(x * f, y * f, seed + o) / f
        })
        .sum::<f64>()
        / 1.875
}

/// Relief shading of procedural craters at (`gx`, `gy`), lit from behind the observer; crater
/// families smaller than `min_cell` are skipped.
fn crater_shade(gx: f64, gy: f64, min_cell: f64) -> f64 {
    let mut b = 0.0;
    for (level, cell) in [(1u64, 900.0), (2, 260.0), (3, 70.0), (4, 22.0)] {
        if cell < min_cell {
            continue;
        }
        let (cx, cy) = ((gx / cell).floor() as i64, (gy / cell).floor() as i64);
        for i in -1..=1 {
            for j in -1..=1 {
                let h = hash(cx + i, cy + j, 77 + level);
                if unit(h) > 0.55 {
                    continue;
                }
                let ox = (cx + i) as f64 * cell + unit(hash(h as i64, 1, level)) * cell;
                let oy = (cy + j) as f64 * cell + unit(hash(h as i64, 2, level)) * cell;
                let r = cell * (0.12 + 0.33 * unit(hash(h as i64, 3, level)));
                let (dx, dy) = (gx - ox, gy - oy);
                let d = (dx * dx + dy * dy).sqrt() / r;
                let toward = dy / r;
                if d < 1.0 {
                    let wall = toward * d;
                    b += if wall < -0.3 { -0.9 } else { 0.9 * wall };
                } else if d < 1.3 {
                    b += 0.35 * (1.3 - d) / 0.3 * (-toward).max(0.0) / d;
                }
            }
        }
    }
    b
}

/// The Earth from lunar distance, lit from the left; (`ux`, `uy`) on the unit disc.
fn earth(t: &Theme, ux: f64, uy: f64) -> Color {
    let uz = (1.0 - ux * ux - uy * uy).max(0.0).sqrt();
    let lambert = (ux * -0.75 + uy * -0.2 + uz * 0.62).max(0.0);
    let cloud = fbm(ux * 3.0 + 1.0, uy * 3.0, 21);
    let land = fbm(ux * 2.0 + 7.0, uy * 2.0, 23);
    let ocean = mix(t.blue, t.sapphire, 0.3 + 0.4 * uz);
    let ground = if land > 0.58 {
        mix(ocean, t.green, 0.8)
    } else {
        ocean
    };
    let surface = mix(ground, t.glow(), ((cloud - 0.5) * 4.0).clamp(0.0, 0.9));
    mix(t.void(), surface, (lambert * 1.5).min(1.0))
}

fn star(t: &Theme) -> Color {
    mix(t.overlay1, t.text, 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::test_support::{snapshot_flavors, stays_inside};
    use apollosim_sim::mission::{FIRST, PHASES};

    /// The Earth's extent in the Earthrise art painted at `ratio`: (columns, pixel rows).
    fn earth_extent(ratio: f64) -> (usize, usize) {
        let t = Theme::default().with_cell_ratio(ratio);
        let area = Rect::new(0, 0, 120, 30);
        let mut buf = Buffer::empty(area);
        paint(&mut buf, &t, area);
        let blue = |c: Color| matches!(c, Color::Rgb(r, _, b) if i16::from(b) - i16::from(r) > 40);
        let mut pixels = Vec::new();
        for y in 0..area.height {
            for x in 0..area.width {
                let cell = &buf[(x, y)];
                for (half, color) in [(0, cell.fg), (1, cell.bg)] {
                    // The Earth is in the upper right; stars elsewhere are single pixels.
                    if x > 80 && blue(color) {
                        pixels.push((usize::from(x), usize::from(y) * 2 + half));
                    }
                }
            }
        }
        let span = |v: Vec<usize>| v.iter().max().unwrap() - v.iter().min().unwrap() + 1;
        (
            span(pixels.iter().map(|p| p.0).collect()),
            span(pixels.iter().map(|p| p.1).collect()),
        )
    }

    #[test]
    fn the_earth_keeps_its_shape_on_screen_whatever_the_cell_ratio() {
        // Square pixels at the default ratio: the lit Earth's width over its height as painted
        // until APS-116 (its night side is dark, so the lit part is narrower than tall).
        let (columns, rows) = earth_extent(2.0);
        let shape = columns as f64 / rows as f64;
        for ratio in [2.57, 3.2] {
            let (c, r) = earth_extent(ratio);
            // On screen a pixel row is ratio / 2 pixel widths tall.
            let on_screen = c as f64 / (r as f64 * ratio / 2.0);
            assert!(
                (on_screen / shape - 1.0).abs() < 0.15,
                "ratio {ratio}: {c} columns × {r} rows, {on_screen:.2} on screen, not {shape:.2}"
            );
        }
    }

    fn draw(width: u16, height: u16, chosen: usize) -> Buffer {
        let t = Theme::default();
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        MissionSelect::new(&t, &PHASES, chosen).render(area, &mut buf);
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

    /// The row on which `needle` is written, and its column.
    fn find(buf: &Buffer, needle: &str) -> Option<(u16, u16)> {
        text(buf).lines().enumerate().find_map(|(y, line)| {
            line.find(needle).map(|byte| {
                let x = line[..byte].chars().count();
                (u16::try_from(x).unwrap(), u16::try_from(y).unwrap())
            })
        })
    }

    #[test]
    fn full_screen_has_the_art_title_list_and_briefing() {
        let buf = draw(160, 46, FIRST);
        let screen = text(&buf);
        for needle in [
            "Earthrise",
            CAPTION,
            "Apollo 11 · July 1969 · Luminary099 / Comanche055",
            "Mission phases",
            "Briefing",
            "Powered descent — Sea of Tranquility",
            "difficulty ●●●○○",
            "12 min",
            "alarms 1201 · 1202",
        ] {
            assert!(screen.contains(needle), "{needle} missing");
        }
        // The pixel title is drawn, not written.
        assert!(find(&buf, "APOLLOSIM").is_none());
        // The menu starts after the art.
        let (x, _) = find(&buf, "Mission phases").unwrap();
        assert!(x > ART_WIDTH, "{x}");
        // Every other row: 01 then 02 two rows below.
        let (_, y1) = find(&buf, "Launch & Earth orbit").unwrap();
        let (_, y2) = find(&buf, "Translunar injection").unwrap();
        assert_eq!(y2, y1 + 2);
    }

    #[test]
    fn the_chosen_row_is_highlighted_with_its_programs_pill() {
        let t = Theme::default();
        let buf = draw(160, 46, FIRST);
        let (x, y) = find(&buf, "Powered descent").unwrap();
        assert_eq!(buf[(x, y)].bg, t.surface0);
        assert!(buf[(x, y)].modifier.contains(Modifier::BOLD));
        let (px, py) = find(&buf, "LM · P63 → P66").unwrap();
        assert_eq!(py, y);
        assert_eq!(buf[(px, py)].bg, t.green);
        let (x, y) = find(&buf, "Lunar surface").unwrap();
        assert_eq!(buf[(x, y)].bg, t.base);
    }

    /// The select screen of Apollo 12, whose phases other than the descent are coming soon.
    fn draw_12(width: u16, height: u16, chosen: usize) -> Buffer {
        let area = Rect::new(0, 0, width, height);
        let mut buf = Buffer::empty(area);
        MissionSelect::new(
            &Theme::default(),
            &apollosim_sim::mission::PHASES_12,
            chosen,
        )
        .render(area, &mut buf);
        buf
    }

    #[test]
    fn phases_not_built_read_coming_soon() {
        let buf = draw(160, 46, FIRST);
        assert_eq!(
            text(&buf).matches(COMING_SOON).count(),
            0,
            "every phase of Apollo 11 is flown"
        );
        let buf = draw_12(160, 46, FIRST);
        assert_eq!(
            text(&buf).matches(COMING_SOON).count(),
            8,
            "Apollo 12 flies its descent"
        );
    }

    #[test]
    fn a_coming_soon_briefing_has_no_flight_pills() {
        let buf = draw_12(160, 46, 0);
        let screen = text(&buf);
        assert!(screen.contains("Launch & Earth orbit — Kennedy Space Center"));
        assert!(
            !screen.contains("difficulty")
                && !screen.contains("min ")
                && !screen.contains("alarms")
        );
        // Eight rows plus the briefing's pill.
        assert_eq!(screen.matches(COMING_SOON).count(), 9);
    }

    #[test]
    fn narrow_drops_the_art_and_short_tightens_the_list() {
        let buf = draw(120, 34, FIRST);
        let screen = text(&buf);
        assert!(!screen.contains("Earthrise"));
        assert!(screen.contains("APOLLOSIM"), "one-line title");
        let (_, y1) = find(&buf, "Launch & Earth orbit").unwrap();
        let (_, y2) = find(&buf, "Translunar injection").unwrap();
        assert_eq!(y2, y1 + 1);
        assert!(screen.contains("alarms 1201 · 1202"));
        let (x, _) = find(&buf, "Mission phases").unwrap();
        assert!(x < 10);
    }

    #[test]
    fn briefings_wrap_at_spaces() {
        assert_eq!(wrap("one two three", 7), ["one two", "three"]);
        assert_eq!(wrap("abcdefgh ij", 4), ["abcd", "ij"]);
        assert!(wrap("", 5).is_empty());
        assert!(wrap("word", 0).iter().all(String::is_empty));
    }

    #[test]
    fn the_cached_art_is_the_painted_art() {
        let area = Rect::new(0, 0, 160, 46);
        let painted = draw(160, 46, FIRST);
        let mut cache = ArtCache::default();
        for chosen in [FIRST, 1, FIRST] {
            let mut buf = Buffer::empty(area);
            MissionSelect::new(&Theme::default(), &PHASES, chosen)
                .render_cached(area, &mut buf, &mut cache);
            assert_eq!(buf, draw(160, 46, chosen));
        }
        assert_eq!(text(&painted), text(&draw(160, 46, FIRST)));
        // Another flavor or size paints again.
        let latte = Theme::new(Flavor::Latte);
        let mut buf = Buffer::empty(area);
        MissionSelect::new(&latte, &PHASES, FIRST).render_cached(area, &mut buf, &mut cache);
        let mut fresh = Buffer::empty(area);
        MissionSelect::new(&latte, &PHASES, FIRST).render(area, &mut fresh);
        assert_eq!(buf, fresh);
        let wide = Rect::new(0, 0, 170, 46);
        let mut buf = Buffer::empty(wide);
        MissionSelect::new(&latte, &PHASES, FIRST).render_cached(wide, &mut buf, &mut cache);
        let mut fresh = Buffer::empty(wide);
        MissionSelect::new(&latte, &PHASES, FIRST).render(wide, &mut fresh);
        assert_eq!(buf, fresh);
    }

    #[test]
    fn the_options_are_listed_for_a_phase_that_can_be_flown() {
        let options = [("a", "alarms", "on"), ("f", "fuel margin", "tight")];
        let theme = Theme::default();
        let area = Rect::new(0, 0, 120, 34);
        let draw_with = |phases: &[Phase], chosen| {
            let mut buf = Buffer::empty(area);
            MissionSelect::new(&theme, phases, chosen)
                .options(&options)
                .render(area, &mut buf);
            text(&buf)
        };
        let flown = draw_with(&PHASES, FIRST);
        assert!(flown.contains("a alarms on"), "{flown}");
        assert!(flown.contains("f fuel margin tight"), "{flown}");
        let soon = draw_with(&apollosim_sim::mission::PHASES_12, 0);
        assert!(!soon.contains("alarms on"), "{soon}");
        // Without options, the screen is unchanged.
        assert_eq!(
            text(&draw(120, 34, FIRST)),
            flown
                .replace("a alarms on", "           ")
                .replace("f fuel margin tight", "                   ")
        );
    }

    #[test]
    fn apollo12_names_its_mission_and_its_descent() {
        use apollosim_sim::mission::PHASES_12;
        let t = Theme::default();
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        MissionSelect::new(&t, &PHASES_12, FIRST)
            .mission(Mission::Apollo12)
            .render(area, &mut buf);
        let s = text(&buf);
        for part in [
            "Apollo 12 · November 1969 · Luminary099 / Comanche055",
            "Powered descent — Ocean of Storms",
            "Surveyor III",
        ] {
            assert!(s.contains(part), "{part}\n{s}");
        }
    }

    #[test]
    fn apollo14_briefs_the_workaround() {
        use apollosim_sim::mission::PHASES_14;
        let t = Theme::default();
        let area = Rect::new(0, 0, 160, 46);
        let mut buf = Buffer::empty(area);
        MissionSelect::new(&t, &PHASES_14, FIRST)
            .mission(Mission::Apollo14)
            .render(area, &mut buf);
        let s = text(&buf);
        for part in [
            "Apollo 14 · February 1971",
            "Powered descent — Fra Mauro",
            "ABORT switch",
            "V21N01E",
            "77E",
        ] {
            assert!(s.contains(part), "{part}\n{s}");
        }
    }

    #[test]
    fn the_chosen_index_is_clamped() {
        assert_eq!(text(&draw(120, 34, 99)), text(&draw(120, 34, 8)));
    }

    #[test]
    fn it_stays_inside_its_area() {
        stays_inside(|t, area, buf| MissionSelect::new(t, &PHASES, FIRST).render(area, buf));
        stays_inside(|t, area, buf| MissionSelect::new(t, &[], 0).render(area, buf));
    }

    #[test]
    fn the_mission_select_snapshots() {
        // The full screen's art would weigh a megabyte in colour: its text is enough.
        insta::assert_snapshot!("mission_select_full", text(&draw(160, 46, FIRST)));
        snapshot_flavors("mission_select_compact", 120, 34, |t, area, buf| {
            MissionSelect::new(t, &PHASES, 5).render(area, buf);
        });
    }
}
