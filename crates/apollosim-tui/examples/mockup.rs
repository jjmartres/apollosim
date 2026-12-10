//! Visual mock-ups of the target apollosim interface, in the four
//! Catppuccin flavors.
//!
//! These scenes are static: they describe what the simulator should look like,
//! not how it will be implemented.
//!
//! ```sh
//! cargo run --example mockup                  # preview (←/→ scene, t theme, q quit)
//! cargo run --example mockup -- --html <dir>  # export scenes × flavors as HTML
//! ```
//!
//! A Nerd Font (for the rounded powerline caps) and a true-color terminal are
//! recommended.

use std::{fs, io, path::Path};

use apollosim_tui::theme::{Flavor, Theme, mix};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    buffer::Buffer,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Widget},
};

const WIDTH: u16 = 160;
const HEIGHT: u16 = 48;

const CAP_L: &str = "\u{e0b6}";
const CAP_R: &str = "\u{e0b4}";

// ---------------------------------------------------------------------------
// Scenes
// ---------------------------------------------------------------------------

struct Scene {
    name: &'static str,
    draw: fn(&mut Frame, &Theme),
}

const SCENES: &[Scene] = &[
    Scene {
        name: "descent-p64",
        draw: draw_descent_p64,
    },
    Scene {
        name: "alarm-1202",
        draw: draw_alarm_1202,
    },
    Scene {
        name: "mission-select",
        draw: draw_mission_select,
    },
];

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--html") {
        let dir = args.get(pos + 1).map(String::as_str).unwrap_or("mockups");
        return export_html(Path::new(dir));
    }
    preview()
}

fn preview() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let (mut index, mut flavor) = (0usize, Flavor::Mocha);
    let result = loop {
        let theme = Theme::new(flavor);
        if let Err(e) = terminal.draw(|f| (SCENES[index].draw)(f, &theme)) {
            break Err(e);
        }
        match event::read() {
            Ok(Event::Key(k)) if k.kind == KeyEventKind::Press => match k.code {
                KeyCode::Char('q') | KeyCode::Esc => break Ok(()),
                KeyCode::Char('t') => flavor = flavor.next(),
                KeyCode::Right | KeyCode::Tab => index = (index + 1) % SCENES.len(),
                KeyCode::Left => index = (index + SCENES.len() - 1) % SCENES.len(),
                _ => {}
            },
            Ok(_) => {}
            Err(e) => break Err(e),
        }
    };
    ratatui::restore();
    result
}

fn export_html(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for scene in SCENES {
        for flavor in Flavor::ALL {
            let theme = Theme::new(flavor);
            let mut terminal =
                Terminal::new(TestBackend::new(WIDTH, HEIGHT)).map_err(io::Error::other)?;
            terminal
                .draw(|f| (scene.draw)(f, &theme))
                .map_err(io::Error::other)?;
            let html = buffer_to_html(terminal.backend().buffer(), &theme);
            let path = dir.join(format!("{}-{}.html", scene.name, flavor.slug()));
            fs::write(&path, html)?;
            println!("{}", path.display());
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Cockpit state shared by the flight scenes
// ---------------------------------------------------------------------------

enum View {
    /// Looking down at the lunar surface from `alt_ft`, LPD target at `lpd_deg`.
    Surface { alt_ft: f64, lpd_deg: f64 },
    /// Windows up: black sky with the Earth.
    Sky,
}

#[derive(Clone, Copy)]
enum Tone {
    Normal,
    Good,
    Info,
    Warn,
    Alarm,
}

struct Cockpit {
    phase: &'static str,
    program: &'static str,
    met: &'static str,
    prog: &'static str,
    verb: &'static str,
    noun: &'static str,
    regs: [&'static str; 3],
    lit: &'static [&'static str],
    view: View,
    hud: &'static [(&'static str, &'static str)],
    alt_ft: i32,
    alt_rate: i32,
    pitch: f64,
    roll: f64,
    fuel: f64,
    oxid: f64,
    throttle: f64,
    rcs: (f64, f64),
    log: &'static [(&'static str, &'static str, Tone)],
}

fn draw_descent_p64(frame: &mut Frame, t: &Theme) {
    cockpit(
        frame,
        t,
        &Cockpit {
            phase: "Powered descent",
            program: "P64 APPROACH",
            met: "102:42:17",
            prog: "64",
            verb: "06",
            noun: "64",
            regs: ["+35 42", "-00145", "+05200"],
            lit: &["COMP ACTY"],
            view: View::Surface {
                alt_ft: 5200.0,
                lpd_deg: 42.0,
            },
            hud: &[
                ("ALT", "5 200 ft"),
                ("H-DOT", "−14.5 ft/s"),
                ("LPD", "42°"),
                ("TGO", "35 s"),
            ],
            alt_ft: 5200,
            alt_rate: -145,
            pitch: 44.0,
            roll: -6.0,
            fuel: 0.21,
            oxid: 0.22,
            throttle: 0.57,
            rcs: (0.91, 0.94),
            log: &[
                ("102:33:05", "PDI — DPS ignition, P63 braking", Tone::Normal),
                ("102:38:26", "1202 program alarm — GO", Tone::Warn),
                ("102:39:02", "Landing radar data accepted", Tone::Normal),
                ("102:41:32", "High gate — P64 approach", Tone::Good),
                ("102:41:53", "LPD 42° — landing site in view", Tone::Info),
            ],
        },
    );
}

fn draw_alarm_1202(frame: &mut Frame, t: &Theme) {
    cockpit(
        frame,
        t,
        &Cockpit {
            phase: "Powered descent",
            program: "P63 BRAKING",
            met: "102:38:26",
            prog: "63",
            verb: "05",
            noun: "09",
            regs: ["+01202", "      ", "      "],
            lit: &["COMP ACTY", "PROG"],
            view: View::Sky,
            hud: &[
                ("ALT", "33 500 ft"),
                ("H-DOT", "−9.8 ft/s"),
                ("ATT", "windows up"),
            ],
            alt_ft: 33500,
            alt_rate: -98,
            pitch: 72.0,
            roll: 0.0,
            fuel: 0.46,
            oxid: 0.47,
            throttle: 1.0,
            rcs: (0.95, 0.97),
            log: &[
                ("102:33:05", "PDI — DPS ignition, P63 braking", Tone::Normal),
                ("102:37:59", "Yaw-around complete, windows up", Tone::Normal),
                ("102:38:22", "Landing radar lock-on", Tone::Normal),
                ("102:38:26", "PROG — 1202 program alarm", Tone::Alarm),
                ("102:38:46", "CAPCOM: “We're GO on that alarm”", Tone::Warn),
            ],
        },
    );
}

fn tone(t: &Theme, tone: Tone) -> Color {
    match tone {
        Tone::Normal => t.subtext1,
        Tone::Good => t.green,
        Tone::Info => t.sapphire,
        Tone::Warn => t.yellow,
        Tone::Alarm => t.red,
    }
}

fn cockpit(frame: &mut Frame, t: &Theme, c: &Cockpit) {
    let area = frame.area();
    let buf = frame.buffer_mut();
    buf.set_style(area, Style::new().bg(t.crust).fg(t.text));
    let [header, main, instruments, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(11),
        Constraint::Length(1),
    ])
    .areas(area);
    let [window, dsky] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(61)]).areas(main);

    header_bar(
        buf,
        t,
        header,
        &["Apollo 11", "LM-5 Eagle", c.phase],
        c.program,
        c.met,
    );
    footer_bar(
        buf,
        t,
        footer,
        &[
            ("v", "verb"),
            ("n", "noun"),
            ("0-9 ±", "keys"),
            ("⏎", "entr"),
            ("p", "pro"),
            ("r", "rset"),
            ("←↑↓→", "rhc"),
            ("pgup/pgdn", "throttle"),
            ("tab", "view"),
            ("t", "theme"),
            ("space", "pause"),
            ("q", "quit"),
        ],
    );
    window_panel(buf, t, window, c);
    dsky_panel(buf, t, dsky, c);

    let [fdai, tapes, prop, log] = Layout::horizontal([
        Constraint::Length(34),
        Constraint::Length(34),
        Constraint::Length(36),
        Constraint::Min(0),
    ])
    .areas(instruments);
    fdai_panel(buf, t, fdai, c);
    tapes_panel(buf, t, tapes, c);
    propulsion_panel(buf, t, prop, c);
    log_panel(buf, t, log, c);
}

// ---------------------------------------------------------------------------
// Chrome: bars, panels, pills
// ---------------------------------------------------------------------------

/// Draws a rounded pill and returns its width.
fn pill(buf: &mut Buffer, x: u16, y: u16, text: &str, fg: Color, bg: Color, outside: Color) -> u16 {
    let cap = Style::new().fg(bg).bg(outside);
    buf.set_string(x, y, CAP_L, cap);
    let body = format!(" {text} ");
    let style = Style::new().fg(fg).bg(bg).add_modifier(Modifier::BOLD);
    buf.set_string(x + 1, y, &body, style);
    let w = body.chars().count() as u16;
    buf.set_string(x + 1 + w, y, CAP_R, cap);
    w + 2
}

/// Writes a string and returns the position right after it.
fn put(buf: &mut Buffer, x: u16, y: u16, text: &str, style: Style) -> (u16, u16) {
    buf.set_stringn(x, y, text, usize::MAX, style)
}

fn pill_width(text: &str) -> u16 {
    text.chars().count() as u16 + 4
}

fn header_bar(buf: &mut Buffer, t: &Theme, area: Rect, crumbs: &[&str], program: &str, met: &str) {
    buf.set_style(area, Style::new().bg(t.mantle));
    let y = area.y;
    let mut x = area.x + 1;
    x += pill(buf, x, y, "◉ APOLLOSIM", t.crust, t.mauve, t.mantle) + 2;
    for (i, crumb) in crumbs.iter().enumerate() {
        let style = if i + 1 == crumbs.len() {
            Style::new().fg(t.text).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(t.subtext0)
        };
        let (nx, _) = put(buf, x, y, crumb, style);
        let (nx, _) = put(buf, nx, y, "  ›  ", Style::new().fg(t.overlay0));
        x = nx;
    }
    let program_style = Style::new().fg(t.peach).add_modifier(Modifier::BOLD);
    buf.set_string(x, y, program, program_style);

    let met_text = format!("MET {met}");
    let flavor = format!("◐ {}", t.flavor.name());
    let mut rx = area.right()
        - 1
        - pill_width(&met_text)
        - pill_width("×1")
        - flavor.chars().count() as u16
        - 3;
    let (nx, _) = put(buf, rx, y, &flavor, Style::new().fg(t.overlay1));
    rx = nx + 2;
    rx += pill(buf, rx, y, "×1", t.text, t.surface1, t.mantle) + 1;
    pill(buf, rx, y, &met_text, t.crust, t.green, t.mantle);
}

fn footer_bar(buf: &mut Buffer, t: &Theme, area: Rect, keys: &[(&str, &str)]) {
    buf.set_style(area, Style::new().bg(t.mantle));
    let key_style = Style::new().fg(t.lavender).add_modifier(Modifier::BOLD);
    let mut x = area.x + 2;
    for (key, label) in keys {
        let (nx, _) = put(buf, x, area.y, key, key_style);
        let (nx, _) = put(buf, nx + 1, area.y, label, Style::new().fg(t.overlay1));
        x = nx + 3;
    }
}

fn panel<'a>(t: &Theme, title: &'a str, accent: Color, focused: bool) -> Block<'a> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(if focused { accent } else { t.surface1 }))
        .title(Line::from(vec![
            Span::styled(" ● ", Style::new().fg(accent)),
            Span::styled(title, Style::new().fg(t.text).add_modifier(Modifier::BOLD)),
            Span::raw(" "),
        ]))
        .style(Style::new().bg(t.base))
}

// ---------------------------------------------------------------------------
// Procedural helpers
// ---------------------------------------------------------------------------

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
    (0..4)
        .map(|o| {
            let f = 2f64.powi(o);
            value_noise(x * f, y * f, seed + o as u64) / f
        })
        .sum::<f64>()
        / 1.875
}

/// Relief shading of procedural craters at ground position (`gx`, `gy`) in metres.
/// The sun is low and behind the observer, so walls facing the observer are lit.
/// Crater families smaller than `min_cell` are skipped to avoid aliasing.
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
                let t = (dx * dx + dy * dy).sqrt() / r;
                let toward = dy / r; // > 0: far side of the crater
                if t < 1.0 {
                    let wall = toward * t;
                    b += if wall < -0.3 { -0.9 } else { 0.9 * wall };
                } else if t < 1.3 {
                    b += 0.35 * (1.3 - t) / 0.3 * (-toward).max(0.0) / t;
                }
            }
        }
    }
    b
}

/// Averages four sub-pixel samples to soften procedural noise.
fn supersample(pixel: &impl Fn(f64, f64) -> Color, x: f64, y: f64) -> Color {
    let (mut r, mut g, mut b) = (0.0, 0.0, 0.0);
    for (dx, dy) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
        if let Color::Rgb(pr, pg, pb) = pixel(x + dx, y + dy) {
            r += pr as f64;
            g += pg as f64;
            b += pb as f64;
        }
    }
    Color::Rgb((r / 4.0) as u8, (g / 4.0) as u8, (b / 4.0) as u8)
}

/// Paints `area` with half-block "pixels": two square-ish pixels per cell.
fn paint(buf: &mut Buffer, area: Rect, pixel: impl Fn(f64, f64) -> Color) {
    for row in 0..area.height {
        for col in 0..area.width {
            let (x, y) = (col as f64 + 0.5, row as f64 * 2.0 + 0.5);
            let top = supersample(&pixel, x, y);
            let bottom = supersample(&pixel, x, y + 1.0);
            buf[(area.x + col, area.y + row)]
                .set_symbol("▀")
                .set_fg(top)
                .set_bg(bottom);
        }
    }
}

/// Paints a pixel bitmap (`w`×`h` pixels, two pixel rows per cell) at (`x`, `y`).
fn bitmap(
    buf: &mut Buffer,
    x: u16,
    y: u16,
    w: usize,
    h: usize,
    color: impl Fn(usize, usize) -> Color,
) {
    for row in 0..h.div_ceil(2) {
        for col in 0..w {
            let (cx, cy) = (x + col as u16, y + row as u16);
            let top = color(col, row * 2);
            let bottom = if row * 2 + 1 < h {
                color(col, row * 2 + 1)
            } else {
                under(buf, cx, cy)
            };
            buf[(cx, cy)].set_symbol("▀").set_fg(top).set_bg(bottom);
        }
    }
}

/// The colour visible behind a cell (top pixel of a half-block, or its background).
fn under(buf: &Buffer, x: u16, y: u16) -> Color {
    let cell = &buf[(x, y)];
    if cell.symbol() == "▀" {
        cell.fg
    } else {
        cell.bg
    }
}

/// Writes text over pixels, keeping what is visible behind each cell.
fn overlay(buf: &mut Buffer, x: u16, y: u16, text: &str, fg: Color, bold: bool) {
    for (i, ch) in text.chars().enumerate() {
        let x = x + i as u16;
        let mut style = Style::new().fg(fg).bg(under(buf, x, y));
        if bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        buf[(x, y)].set_symbol(&ch.to_string()).set_style(style);
    }
}

fn pill_over(buf: &mut Buffer, x: u16, y: u16, text: &str, fg: Color, bg: Color) -> u16 {
    let outside = under(buf, x, y);
    pill(buf, x, y, text, fg, bg, outside)
}

fn inside(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let ((xi, yi), (xj, yj)) = (poly[i], poly[j]);
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// The Earth seen from lunar distance, lit from the left; (`ux`, `uy`) are
/// coordinates on the unit disc.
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

// ---------------------------------------------------------------------------
// LM window with the Landing Point Designator
// ---------------------------------------------------------------------------

const LPD_TOP: f64 = -8.0; // degrees below the window reference at the top edge
const LPD_BOTTOM: f64 = 72.0;
const LPD_AXIS: f64 = 0.62; // horizontal position of the vertical LPD scale

fn window_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let title = match c.view {
        View::Surface { .. } => "CDR window · landing point designator",
        View::Sky => "CDR window · windows up",
    };
    let block = panel(t, title, t.blue, true);
    let inner = block.inner(area);
    block.render(area, buf);

    let w = inner.width as f64;
    let h = inner.height as f64 * 2.0;
    let k = (LPD_BOTTOM - LPD_TOP) / h; // degrees per pixel
    let axis = w * LPD_AXIS;
    let void = t.void();

    match c.view {
        View::Surface { alt_ft, .. } => {
            let alt_m = alt_ft * 0.3048;
            let dip = (2.0 * alt_m / 1_737_400.0).sqrt().to_degrees();
            paint(buf, inner, |x, y| {
                let d = LPD_TOP + y * k;
                let a = (x - axis) * k;
                if d <= dip {
                    return void;
                }
                let dist = alt_m / (d - dip).to_radians().tan();
                let gx = dist * a.to_radians().tan();
                let gy = dist;
                // Ground footprint of one pixel, to avoid aliasing far craters.
                let footprint = dist * k.to_radians() / (d - dip).to_radians().sin();
                let albedo = 0.50 + 0.30 * (fbm(gx / 1600.0, gy / 1600.0, 3) - 0.5);
                let relief = crater_shade(gx, gy, footprint * 3.0);
                let horizon = (1.0 - (d - dip) / 6.0).clamp(0.0, 1.0);
                t.shade(albedo + 0.8 * relief * (1.0 - horizon) + 0.12 * horizon)
            });
        }
        View::Sky => {
            let (ex, ey, er) = (axis - w * 0.30, h * 0.34, 8.0);
            paint(buf, inner, |x, y| {
                let (dx, dy) = (x - ex, y - ey);
                let r = (dx * dx + dy * dy).sqrt();
                if r < er {
                    return earth(t, dx / er, dy / er);
                }
                let s = hash(x as i64, y as i64, 42);
                if s.is_multiple_of(181) {
                    return mix(void, star(t), 0.3 + unit(s) * 0.7);
                }
                void
            });
            let lx = inner.x + ex as u16 - 3;
            let ly = inner.y + ((ey + er) / 2.0) as u16 + 2;
            overlay(buf, lx, ly, "EARTH", t.overlay1, false);
        }
    }

    // The commander's window is a trapezoid: mask everything outside it.
    let shape = [
        (0.02, 0.03),
        (0.98, 0.03),
        (0.98, 0.97),
        (0.40, 0.97),
        (0.02, 0.38),
    ];
    for row in 0..inner.height {
        for col in 0..inner.width {
            let u = (col as f64 + 0.5) / w;
            let v = (row as f64 + 0.5) / inner.height as f64;
            if !inside(&shape, u, v) {
                let hatch = if (col + row).is_multiple_of(4) {
                    "╱"
                } else {
                    " "
                };
                buf[(inner.x + col, inner.y + row)]
                    .set_symbol(hatch)
                    .set_style(Style::new().fg(t.surface0).bg(t.mantle));
            }
        }
    }

    // LPD reticle: vertical scale graduated in degrees.
    let reticle = t.red;
    let col = inner.x + axis as u16;
    let row_of = |deg: f64| inner.y + ((deg - LPD_TOP) / k / 2.0) as u16;
    for row in row_of(0.0)..=row_of(70.0) {
        overlay(buf, col, row, "│", reticle, false);
    }
    for deg in (0..=70).step_by(5) {
        let r = row_of(deg as f64);
        if deg % 10 == 0 {
            overlay(buf, col - 1, r, "─┼─", reticle, false);
            pill_over(buf, col - 7, r, &format!("{deg:>2}"), t.crust, reticle);
        } else {
            overlay(buf, col - 1, r, "─┤", reticle, false);
        }
    }
    let top = row_of(0.0);
    for dx in 2..=16 {
        overlay(buf, col - dx - 6, top, "─", reticle, false);
        overlay(buf, col + dx, top, "─", reticle, false);
    }
    overlay(buf, col + 18, top, "LPD", reticle, true);

    if let View::Surface { lpd_deg, .. } = c.view {
        let r = row_of(lpd_deg);
        overlay(buf, col, r, "◆", t.yellow, true);
        overlay(buf, col + 1, r, "──", t.yellow, false);
        pill_over(
            buf,
            col + 3,
            r,
            &format!("◆ LS {lpd_deg:.0}°"),
            t.crust,
            t.yellow,
        );
    }

    // Head-up readouts along the top edge.
    let mut x = inner.x + 3;
    let y = inner.y + 1;
    for (label, value) in c.hud {
        let text = format!("{label} {value}");
        x += pill_over(buf, x, y, &text, t.text, t.surface0) + 1;
    }
}

// ---------------------------------------------------------------------------
// DSKY
// ---------------------------------------------------------------------------

/// Which segments each seven-segment glyph lights.
fn segments(ch: char) -> &'static str {
    match ch {
        '0' => "abcdef",
        '1' => "bc",
        '2' => "abged",
        '3' => "abgcd",
        '4' => "fgbc",
        '5' => "afgcd",
        '6' => "afgedc",
        '7' => "abc",
        '8' => "abcdefg",
        '9' => "abcdfg",
        '-' => "g",
        _ => "",
    }
}

/// Pixels of each segment in a 3×7 glyph.
fn segment_pixels(seg: char) -> &'static [(usize, usize)] {
    match seg {
        'a' => &[(0, 0), (1, 0), (2, 0)],
        'b' => &[(2, 0), (2, 1), (2, 2), (2, 3)],
        'c' => &[(2, 3), (2, 4), (2, 5), (2, 6)],
        'd' => &[(0, 6), (1, 6), (2, 6)],
        'e' => &[(0, 3), (0, 4), (0, 5), (0, 6)],
        'f' => &[(0, 0), (0, 1), (0, 2), (0, 3)],
        'g' => &[(0, 3), (1, 3), (2, 3)],
        _ => &[],
    }
}

/// Draws a DSKY register (optional sign + digits) as 3×7-pixel seven-segment
/// glyphs, with unlit segments faintly visible like a real EL panel.
fn seven_seg(buf: &mut Buffer, t: &Theme, x: u16, y: u16, text: &str, bg: Color) {
    let ghost = mix(bg, t.green, 0.07);
    let signed = text.chars().count() == 6;
    for (i, ch) in text.chars().enumerate() {
        let sign = signed && i == 0;
        bitmap(buf, x + i as u16 * 4, y, 3, 8, |px, py| {
            if sign {
                let plus = [(1, 2), (0, 3), (1, 3), (2, 3), (1, 4)];
                let on = match ch {
                    '+' => plus.contains(&(px, py)),
                    '-' => py == 3,
                    _ => false,
                };
                return if on {
                    t.green
                } else if plus.contains(&(px, py)) {
                    ghost
                } else {
                    bg
                };
            }
            let hit = |s: char| segment_pixels(s).contains(&(px, py));
            if segments(ch).chars().any(hit) {
                t.green
            } else if "abcdefg".chars().any(hit) {
                ghost
            } else {
                bg
            }
        });
    }
}

fn status_light(buf: &mut Buffer, t: &Theme, x: u16, y: u16, label: &str, lit: bool) {
    let warning = matches!(
        label,
        "PROG" | "TEMP" | "GIMB LOCK" | "RESTART" | "TRACKER" | "ALT" | "VEL"
    );
    let (fg, bg) = match (lit, warning) {
        (false, _) => (t.overlay0, t.surface0),
        (true, true) => (t.crust, t.yellow),
        (true, false) => (t.crust, t.rosewater),
    };
    pill(buf, x, y, &format!("{label:^9}"), fg, bg, t.base);
}

fn dsky_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let block = panel(t, "DSKY · LGC", t.green, false);
    let inner = block.inner(area).inner(Margin::new(1, 0));
    block.render(area, buf);
    let [lights, _, screen] = Layout::horizontal([
        Constraint::Length(27),
        Constraint::Length(1),
        Constraint::Length(29),
    ])
    .areas(Rect::new(inner.x, inner.y, inner.width, 27));

    // Status lights: two columns of seven, as on the LM DSKY.
    let left = ["UPLINK", "NO ATT", "STBY", "KEY REL", "OPR ERR", "", ""];
    let right = [
        "TEMP",
        "GIMB LOCK",
        "PROG",
        "RESTART",
        "TRACKER",
        "ALT",
        "VEL",
    ];
    let lit = |l: &str| c.lit.contains(&l);
    for (i, (l, r)) in left.iter().zip(right).enumerate() {
        let y = lights.y + 2 + i as u16 * 4;
        status_light(buf, t, lights.x, y, l, lit(l));
        status_light(buf, t, lights.x + 14, y, r, lit(r));
    }

    // Electroluminescent display in its own bezel.
    let bezel = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(t.surface1))
        .style(Style::new().bg(t.crust));
    let el = bezel.inner(screen);
    bezel.render(screen, buf);
    let (x, y) = (el.x + 2, el.y);
    let bg = t.crust;
    let label = |buf: &mut Buffer, x: u16, y: u16, text: &str, on: bool| {
        let (fg, b) = if on {
            (t.crust, t.green)
        } else {
            (t.surface1, t.surface0)
        };
        pill(buf, x, y, text, fg, b, bg);
    };
    label(buf, x, y, "COMP ACTY", lit("COMP ACTY"));
    label(buf, x + 15, y, "PROG", true);
    seven_seg(buf, t, x + 17, y + 1, c.prog, bg);
    label(buf, x, y + 5, "VERB", true);
    label(buf, x + 15, y + 5, "NOUN", true);
    seven_seg(buf, t, x + 1, y + 6, c.verb, bg);
    seven_seg(buf, t, x + 17, y + 6, c.noun, bg);
    let rule = Style::new().fg(mix(bg, t.green, 0.45)).bg(bg);
    for (i, reg) in c.regs.iter().enumerate() {
        let ry = y + 10 + i as u16 * 5;
        buf.set_string(x, ry, "━".repeat(23), rule);
        seven_seg(buf, t, x, ry + 1, reg, bg);
    }

    // Keypad, laid out as the real DSKY.
    let rows: [&[&str]; 3] = [
        &["", "+", "7", "8", "9", "CLR", ""],
        &["VERB", "-", "4", "5", "6", "PRO", "ENTR"],
        &["NOUN", "0", "1", "2", "3", "KEY REL", "RSET"],
    ];
    let widths = [8u16, 5, 5, 5, 5, 11, 8];
    for (r, keys) in rows.iter().enumerate() {
        let ky = inner.y + 28 + r as u16 * 2;
        let mut kx = inner.x + 2;
        for (label, w) in keys.iter().zip(widths) {
            if !label.is_empty() {
                let text = format!("{label:^width$}", width = w as usize - 4);
                let (fg, bg) = match *label {
                    "ENTR" => (t.crust, t.green),
                    "PRO" => (t.crust, t.peach),
                    "VERB" | "NOUN" => (t.crust, t.lavender),
                    "CLR" | "KEY REL" | "RSET" => (t.text, t.surface2),
                    _ => (t.text, t.surface1),
                };
                pill(buf, kx, ky, &text, fg, bg, t.base);
            }
            kx += w + 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Flight instruments
// ---------------------------------------------------------------------------

fn fdai_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let block = panel(t, "FDAI", t.lavender, false);
    let inner = block.inner(area);
    block.render(area, buf);
    let ball = Rect::new(inner.x + 1, inner.y, 21, inner.height);
    let (cx, cy) = (10.5, inner.height as f64);
    let r = inner.height as f64 - 0.4;
    let (sin, cos) = c.roll.to_radians().sin_cos();
    let scale = r / 60.0;
    let sky = mix(t.void(), t.glow(), 0.80);
    let ground = mix(t.void(), t.glow(), 0.12);
    paint(buf, ball, |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        let d = (dx * dx + dy * dy).sqrt();
        if d > r + 0.5 {
            return t.base;
        }
        if d > r - 0.5 {
            return t.surface2;
        }
        let v = dx * sin + dy * cos + (c.pitch - 45.0) * scale;
        let rim = 0.55 + 0.45 * (1.0 - (d / r).powi(2)).sqrt();
        let base = if v.abs() < 0.45 {
            t.glow()
        } else if v < 0.0 {
            sky
        } else {
            ground
        };
        mix(t.void(), base, rim)
    });
    let mid = ball.y + ball.height / 2;
    overlay(buf, ball.x + 4, mid, "━━━", t.yellow, true);
    overlay(buf, ball.x + 10, mid, "◆", t.yellow, true);
    overlay(buf, ball.x + 14, mid, "━━━", t.yellow, true);
    overlay(buf, ball.x + 10, ball.y, "▼", t.yellow, true);

    let x = inner.x + 24;
    let value_style = Style::new().fg(t.text).add_modifier(Modifier::BOLD);
    for (i, (label, v)) in [("PITCH", c.pitch), ("ROLL", c.roll), ("YAW", 0.0)]
        .iter()
        .enumerate()
    {
        let y = inner.y + 1 + i as u16 * 3;
        buf.set_string(x, y, *label, Style::new().fg(t.overlay1));
        buf.set_string(x, y + 1, format!("{v:+05.1}°"), value_style);
    }
}

fn tapes_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let block = panel(t, "ALT · ALT RATE", t.sky, false);
    let inner = block.inner(area);
    block.render(area, buf);
    let mid = inner.height / 2;
    let mut tape = |x: u16, value: i32, step: i32, unit: &str, accent: Color| {
        let base = value - value.rem_euclid(step);
        for r in 0..inner.height {
            let v = base + (mid as i32 - r as i32) * step;
            let dist = (r as i32 - mid as i32).unsigned_abs() as f64 / mid as f64;
            let fg = mix(t.subtext0, t.mantle, dist * 0.8);
            let style = Style::new().fg(fg).bg(t.mantle);
            buf.set_string(x, inner.y + r, format!(" {v:>6} ─"), style);
        }
        let text = format!("{value:>6} {unit}");
        pill(buf, x - 1, inner.y + mid, &text, t.crust, accent, t.mantle);
    };
    let step = if c.alt_ft > 10_000 { 500 } else { 100 };
    tape(inner.x + 2, c.alt_ft, step, "ft", t.green);
    tape(inner.x + 18, c.alt_rate, 10, "f/s", t.sky);
}

fn bar(buf: &mut Buffer, t: &Theme, area: Rect, label: &str, ratio: f64, color: Color) {
    buf.set_string(area.x, area.y, label, Style::new().fg(t.subtext1));
    let value = format!("{:>4.0}%", ratio * 100.0);
    let value_style = Style::new().fg(color).add_modifier(Modifier::BOLD);
    buf.set_string(area.right() - 5, area.y, &value, value_style);
    let (x0, width) = (area.x + 13, area.width - 19);
    let filled = (width as f64 * ratio).round() as u16;
    for i in 0..width {
        let fg = if i < filled {
            mix(t.surface2, color, 0.35 + 0.65 * i as f64 / width as f64)
        } else {
            t.surface0
        };
        buf.set_string(x0 + i, area.y, "━", Style::new().fg(fg));
    }
}

fn propulsion_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let block = panel(t, "PROPULSION", t.peach, false);
    let inner = block.inner(area).inner(Margin::new(1, 0));
    block.render(area, buf);
    let fuel = if c.fuel < 0.1 { t.red } else { t.green };
    let gauges = [
        ("DPS fuel", c.fuel, fuel),
        ("DPS oxidizer", c.oxid, fuel),
        ("Throttle", c.throttle, t.peach),
        ("RCS A", c.rcs.0, t.sapphire),
        ("RCS B", c.rcs.1, t.sapphire),
    ];
    for (i, (label, ratio, color)) in gauges.into_iter().enumerate() {
        let row = Rect::new(inner.x, inner.y + i as u16 * 2, inner.width, 1);
        bar(buf, t, row, label, ratio, color);
    }
}

fn log_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let block = panel(t, "MISSION LOG · CAPCOM", t.mauve, false);
    let inner = block.inner(area).inner(Margin::new(1, 0));
    block.render(area, buf);
    for (i, (time, msg, kind)) in c.log.iter().enumerate() {
        let y = inner.y + i as u16 * 2;
        let color = tone(t, *kind);
        let last = i + 1 == c.log.len();
        buf.set_string(
            inner.x,
            y,
            if last { "◉" } else { "●" },
            Style::new().fg(color),
        );
        buf.set_string(inner.x + 2, y, *time, Style::new().fg(t.overlay1));
        let mut style = Style::new().fg(match kind {
            Tone::Normal => t.text,
            _ => color,
        });
        if last {
            style = style.add_modifier(Modifier::BOLD);
        }
        buf.set_string(inner.x + 13, y, *msg, style);
        if !last {
            buf.set_string(inner.x, y + 1, "│", Style::new().fg(t.surface1));
        }
    }
}

// ---------------------------------------------------------------------------
// Mission select
// ---------------------------------------------------------------------------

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

/// Pixel-font title with a horizontal gradient and a soft drop shadow.
fn title(buf: &mut Buffer, t: &Theme, x: u16, y: u16, text: &str) {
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
    bitmap(buf, x, y, w + 1, 8, |px, py| {
        if on(px, py) {
            mix(t.mauve, t.sapphire, px as f64 / w as f64)
        } else if px > 0 && py > 0 && on(px - 1, py - 1) {
            shadow
        } else {
            t.crust
        }
    });
}

fn draw_mission_select(frame: &mut Frame, t: &Theme) {
    let area = frame.area();
    let buf = frame.buffer_mut();
    buf.set_style(area, Style::new().bg(t.crust).fg(t.text));
    let [header, main, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    header_bar(
        buf,
        t,
        header,
        &["Mission control"],
        "SELECT A MISSION PHASE",
        "000:00:00",
    );
    footer_bar(
        buf,
        t,
        footer,
        &[
            ("↑↓", "select"),
            ("⏎", "launch"),
            ("t", "theme"),
            ("s", "settings"),
            ("?", "help"),
            ("q", "quit"),
        ],
    );

    let [art, menu] = Layout::horizontal([Constraint::Length(82), Constraint::Min(0)]).areas(main);
    let art = art.inner(Margin::new(1, 0));

    // Space art: the Moon, close, with the Earth rising behind it.
    let block = panel(t, "Earthrise", t.blue, false);
    let canvas = block.inner(art);
    block.render(art, buf);
    let w = canvas.width as f64;
    let h = canvas.height as f64 * 2.0;
    let (mx, my, mr) = (w * 0.42, h * 0.68, h * 0.52);
    let (ex, ey, er) = (w * 0.80, h * 0.20, h * 0.09);
    let light = (-0.62f64, -0.30f64, 0.72f64);
    let void = t.void();
    paint(buf, canvas, |x, y| {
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
        let s = hash(x as i64, y as i64, 7);
        if s.is_multiple_of(89) {
            return mix(void, star(t), 0.25 + unit(s) * 0.75);
        }
        void
    });
    let caption = "Earthrise · Apollo 8 · 24 Dec 1968";
    overlay(buf, canvas.x + 2, canvas.y + 1, caption, t.overlay1, false);

    // Title, phase list and briefing.
    let menu = menu.inner(Margin::new(2, 0));
    let [_, title_area, _, subtitle, _, list, _, brief] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(4),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(20),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(menu);
    title(buf, t, title_area.x, title_area.y, "APOLLOSIM");
    let bold = Style::new().fg(t.text).add_modifier(Modifier::BOLD);
    let (nx, _) = put(buf, subtitle.x, subtitle.y, "Apollo 11", bold);
    let rest = " · July 1969 · Luminary099 / Comanche055";
    buf.set_string(nx, subtitle.y, rest, Style::new().fg(t.overlay1));

    let block = panel(t, "Mission phases", t.green, true);
    let inner = block.inner(list);
    block.render(list, buf);
    let phases: [(&str, &str, &str, bool); 9] = [
        ("01", "Launch & Earth orbit", "CM · P11", false),
        ("02", "Translunar injection", "CM · P15", false),
        ("03", "Lunar orbit insertion", "CM · P40", false),
        ("04", "Undocking & DOI", "LM · P30 P40", false),
        ("05", "Powered descent", "LM · P63 → P66", true),
        ("06", "Lunar surface", "LM · P68", false),
        ("07", "Ascent to orbit", "LM · P12", false),
        ("08", "Rendezvous & docking", "LM · P20 P34", false),
        ("09", "Transearth & entry", "CM · P61 → P67", false),
    ];
    for (i, (n, name, prog, selected)) in phases.iter().enumerate() {
        let y = inner.y + 1 + i as u16 * 2;
        let row = Rect::new(inner.x + 1, y, inner.width - 2, 1);
        let bg = if *selected { t.surface0 } else { t.base };
        if *selected {
            buf.set_style(row, Style::new().bg(bg));
            buf.set_string(row.x, y, "▌", Style::new().fg(t.green).bg(bg));
        }
        let num = Style::new()
            .fg(if *selected { t.green } else { t.overlay0 })
            .bg(bg);
        buf.set_string(row.x + 2, y, *n, num);
        let name_style = if *selected {
            Style::new().fg(t.text).bg(bg).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(t.subtext1).bg(bg)
        };
        buf.set_string(row.x + 6, y, *name, name_style);
        let tx = row.right() - pill_width(prog) - 1;
        if *selected {
            pill(buf, tx, y, prog, t.crust, t.green, bg);
        } else {
            buf.set_string(tx + 2, y, *prog, Style::new().fg(t.overlay0).bg(bg));
        }
    }

    let block = panel(t, "Briefing", t.peach, false);
    let inner = block.inner(brief).inner(Margin::new(1, 1));
    block.render(brief, buf);
    let heading = Style::new().fg(t.peach).add_modifier(Modifier::BOLD);
    let body = Style::new().fg(t.subtext1);
    let text = [
        ("Powered descent — Sea of Tranquility", heading),
        ("", body),
        (
            "Fly P63 braking from 50 000 ft, then P64 approach with",
            body,
        ),
        ("the Landing Point Designator. Take manual control in", body),
        ("P66 and land before the fuel runs out.", body),
    ];
    for (i, (line, style)) in text.iter().enumerate() {
        buf.set_string(inner.x, inner.y + i as u16, *line, *style);
    }
    let y = inner.y + 6;
    let mut x = inner.x;
    x += pill(buf, x, y, "difficulty ●●●○○", t.crust, t.yellow, t.base) + 1;
    x += pill(buf, x, y, "12 min", t.text, t.surface1, t.base) + 1;
    pill(buf, x, y, "alarms 1201 · 1202", t.crust, t.red, t.base);
}

// ---------------------------------------------------------------------------
// HTML export (for screenshots)
// ---------------------------------------------------------------------------

fn css(color: Color, default: Color) -> String {
    match color {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Reset => css(default, Color::Black),
        _ => "#000000".into(),
    }
}

fn is_block(symbol: &str) -> bool {
    matches!(symbol, "▀" | "▄" | "█")
}

/// Renders block elements as CSS gradients, so that half-block pixels tile
/// perfectly whatever the font metrics.
fn block_cells(text: &str, fg: &str, bg: &str) -> String {
    text.chars()
        .map(|c| {
            let (top, bottom) = match c {
                '▀' => (fg, bg),
                '▄' => (bg, fg),
                _ => (fg, fg),
            };
            format!("<span style=\"background:linear-gradient({top} 50%,{bottom} 50%)\"> </span>")
        })
        .collect()
}

fn buffer_to_html(buf: &Buffer, t: &Theme) -> String {
    let mut body = String::new();
    for y in 0..buf.area.height {
        body.push_str("<div class=\"r\">");
        let mut x = 0;
        while x < buf.area.width {
            let cell = &buf[(x, y)];
            let key = (cell.fg, cell.bg, cell.modifier, is_block(cell.symbol()));
            let mut text = String::new();
            while x < buf.area.width && {
                let c = &buf[(x, y)];
                (c.fg, c.bg, c.modifier, is_block(c.symbol())) == key
            } {
                text.push_str(buf[(x, y)].symbol());
                x += 1;
            }
            let (fg, bg) = (css(key.0, t.text), css(key.1, t.crust));
            if key.3 {
                body.push_str(&block_cells(&text, &fg, &bg));
                continue;
            }
            let text = text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let weight = if key.2.contains(Modifier::BOLD) {
                "font-weight:700;"
            } else {
                ""
            };
            body.push_str(&format!(
                "<span style=\"color:{fg};background:{bg};{weight}\">{text}</span>"
            ));
        }
        body.push_str("</div>");
    }
    let bar = css(t.mantle, t.mantle);
    let border = css(t.surface0, t.surface0);
    let label = css(t.overlay1, t.overlay1);
    let term_bg = css(t.crust, t.crust);
    let flavor = t.flavor.name();
    format!(
        r#"<!DOCTYPE html>
<html><head><meta charset="utf-8"><title>apollosim — {flavor}</title>
<style>
  body {{ margin: 0; background: #ff00ff; display: inline-block; }}
  .term {{ background: {term_bg}; border: 1px solid {border}; }}
  .bar {{ height: 34px; background: {bar}; display: flex; align-items: center; padding: 0 14px;
          font: 13px system-ui, sans-serif; color: {label}; gap: 8px; border-bottom: 1px solid {border}; }}
  .dot {{ width: 12px; height: 12px; border-radius: 50%; display: inline-block; }}
  .bar span.t {{ margin-left: 12px; }}
  pre {{ margin: 0; padding: 10px 12px; font-family: "JetBrainsMono Nerd Font Mono", "JetBrains Mono", monospace;
         font-size: 15px; line-height: normal; }}
  .r {{ white-space: pre; height: 1.32em; overflow: hidden; }}
</style></head>
<body><div class="term">
<div class="bar"><span class="dot" style="background:#ff5f57"></span><span class="dot" style="background:#febc2e"></span><span class="dot" style="background:#28c840"></span><span class="t">apollosim — Catppuccin {flavor}</span></div>
<pre>{body}</pre></div></body></html>
"#
    )
}
