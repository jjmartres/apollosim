//! Visual mock-ups of the target apollosim interface.
//!
//! These scenes are static: they describe what the simulator should look like,
//! not how it will be implemented.
//!
//! ```sh
//! cargo run --example mockup                  # interactive preview (←/→ to switch, q to quit)
//! cargo run --example mockup -- --html <dir>  # export every scene as HTML (for screenshots)
//! ```

use std::{fs, io, path::Path};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, LineGauge, Paragraph, Widget},
};

const WIDTH: u16 = 160;
const HEIGHT: u16 = 48;

// ---------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------

const BG: Color = Color::Rgb(17, 18, 21);
const PANEL: Color = Color::Rgb(30, 32, 36);
const FRAME: Color = Color::Rgb(46, 48, 52);
const BORDER: Color = Color::Rgb(92, 98, 108);
const TEXT: Color = Color::Rgb(196, 200, 206);
const MUTED: Color = Color::Rgb(120, 126, 136);
const AMBER: Color = Color::Rgb(255, 176, 0);
const RED: Color = Color::Rgb(255, 84, 64);
const EL_GREEN: Color = Color::Rgb(120, 255, 150);
const EL_BG: Color = Color::Rgb(10, 22, 14);
const LIGHT_OFF: Color = Color::Rgb(58, 58, 54);
const LIGHT_WHITE: Color = Color::Rgb(236, 236, 226);
const KEY: Color = Color::Rgb(72, 74, 80);
const RETICLE: Color = Color::Rgb(255, 96, 48);
const CYAN: Color = Color::Rgb(110, 200, 255);

// ---------------------------------------------------------------------------
// Scenes
// ---------------------------------------------------------------------------

struct Scene {
    name: &'static str,
    draw: fn(&mut Frame),
}

const SCENES: &[Scene] = &[
    Scene {
        name: "01-mission-select",
        draw: draw_mission_select,
    },
    Scene {
        name: "02-descent-p64",
        draw: draw_descent_p64,
    },
    Scene {
        name: "03-alarm-1202",
        draw: draw_alarm_1202,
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
    let mut index = 0usize;
    let result = loop {
        if let Err(e) = terminal.draw(|f| (SCENES[index].draw)(f)) {
            break Err(e);
        }
        match event::read() {
            Ok(Event::Key(k)) if k.kind == KeyEventKind::Press => match k.code {
                KeyCode::Char('q') | KeyCode::Esc => break Ok(()),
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
        let mut terminal =
            Terminal::new(TestBackend::new(WIDTH, HEIGHT)).map_err(io::Error::other)?;
        terminal
            .draw(|f| (scene.draw)(f))
            .map_err(io::Error::other)?;
        let html = buffer_to_html(terminal.backend().buffer(), scene.name);
        let path = dir.join(format!("{}.html", scene.name));
        fs::write(&path, html)?;
        println!("{}", path.display());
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

struct Cockpit {
    phase: &'static str,
    met: &'static str,
    prog: &'static str,
    verb: &'static str,
    noun: &'static str,
    regs: [&'static str; 3],
    lit: &'static [&'static str],
    view: View,
    alt_ft: i32,
    alt_rate: i32,
    pitch: f64,
    roll: f64,
    fuel: f64,
    oxid: f64,
    throttle: f64,
    rcs: (f64, f64),
    log: &'static [(&'static str, &'static str, Color)],
}

fn draw_descent_p64(frame: &mut Frame) {
    cockpit(
        frame,
        &Cockpit {
            phase: "POWERED DESCENT · P64 APPROACH",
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
            alt_ft: 5200,
            alt_rate: -145,
            pitch: 44.0,
            roll: -6.0,
            fuel: 0.21,
            oxid: 0.22,
            throttle: 0.57,
            rcs: (0.91, 0.94),
            log: &[
                ("102:33:05", "PDI — DPS ignition, P63 braking", TEXT),
                ("102:37:59", "Yaw-around complete, windows up", TEXT),
                ("102:38:26", "1202 PROGRAM ALARM — GO", AMBER),
                ("102:39:02", "Landing radar data accepted (V57)", TEXT),
                ("102:41:32", "High gate — P64 approach", EL_GREEN),
                ("102:41:53", "LPD 42° — landing site in view", CYAN),
            ],
        },
    );
}

fn draw_alarm_1202(frame: &mut Frame) {
    cockpit(
        frame,
        &Cockpit {
            phase: "POWERED DESCENT · P63 BRAKING",
            met: "102:38:26",
            prog: "63",
            verb: "05",
            noun: "09",
            regs: ["+01202", "      ", "      "],
            lit: &["COMP ACTY", "PROG"],
            view: View::Sky,
            alt_ft: 33500,
            alt_rate: -98,
            pitch: 72.0,
            roll: 0.0,
            fuel: 0.46,
            oxid: 0.47,
            throttle: 1.0,
            rcs: (0.95, 0.97),
            log: &[
                ("102:33:05", "PDI — DPS ignition, P63 braking", TEXT),
                ("102:35:41", "Throttle down — full throttle hold", TEXT),
                ("102:37:59", "Yaw-around complete, windows up", TEXT),
                ("102:38:22", "Landing radar lock-on", TEXT),
                ("102:38:26", "■ PROG — 1202 PROGRAM ALARM", RED),
                ("102:38:46", "Houston: \"We're GO on that alarm\"", AMBER),
            ],
        },
    );
}

fn cockpit(frame: &mut Frame, c: &Cockpit) {
    let area = frame.area();
    frame
        .buffer_mut()
        .set_style(area, Style::new().bg(BG).fg(TEXT));
    let [header, main, instruments, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(13),
        Constraint::Length(1),
    ])
    .areas(area);
    let [window, dsky] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(52)]).areas(main);

    header_bar(frame, header, "APOLLO 11 · LM-5 EAGLE", c.phase, c.met);
    footer_bar(
        frame,
        footer,
        &[
            ("V", "verb"),
            ("N", "noun"),
            ("0-9 ±", "keys"),
            ("⏎", "ENTR"),
            ("P", "PRO"),
            ("R", "RSET"),
            ("←↑↓→", "RHC"),
            ("PgUp/PgDn", "throttle"),
            ("Tab", "view"),
            ("Space", "pause"),
            ("Q", "quit"),
        ],
    );
    window_panel(frame.buffer_mut(), window, c);
    dsky_panel(frame.buffer_mut(), dsky, c);
    instruments_panel(frame, instruments, c);
}

// ---------------------------------------------------------------------------
// Bars
// ---------------------------------------------------------------------------

fn header_bar(frame: &mut Frame, area: Rect, mission: &str, phase: &str, met: &str) {
    let left = Line::from(vec![
        Span::styled(" ▌APOLLOSIM ", Style::new().fg(BG).bg(EL_GREEN).bold()),
        Span::raw("  "),
        Span::styled(mission, Style::new().fg(TEXT).bold()),
        Span::styled("  │  ", Style::new().fg(MUTED)),
        Span::styled(phase, Style::new().fg(AMBER).bold()),
    ]);
    let right = Line::from(vec![
        Span::styled("SIM ×1  ", Style::new().fg(MUTED)),
        Span::styled(" MET ", Style::new().fg(BG).bg(MUTED)),
        Span::styled(
            format!(" {met} "),
            Style::new().fg(EL_GREEN).bg(EL_BG).bold(),
        ),
    ])
    .right_aligned();
    frame.buffer_mut().set_style(area, Style::new().bg(PANEL));
    frame.render_widget(left, area);
    frame.render_widget(right, area);
}

fn footer_bar(frame: &mut Frame, area: Rect, keys: &[(&str, &str)]) {
    let mut spans = vec![Span::raw(" ")];
    for (k, label) in keys {
        spans.push(Span::styled(
            format!(" {k} "),
            Style::new().fg(BG).bg(MUTED),
        ));
        spans.push(Span::styled(format!(" {label}  "), Style::new().fg(MUTED)));
    }
    frame.buffer_mut().set_style(area, Style::new().bg(PANEL));
    frame.render_widget(Line::from(spans), area);
}

fn panel(title: &str) -> Block<'_> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER))
        .title(Span::styled(
            format!(" {title} "),
            Style::new().fg(TEXT).bold(),
        ))
        .style(Style::new().bg(PANEL))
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
                let toward = dy / r; // >0: far side of the crater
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

/// Paints `area` with half-block "pixels": two square pixels per cell.
fn paint(buf: &mut Buffer, area: Rect, pixel: impl Fn(f64, f64) -> Color) {
    for row in 0..area.height {
        for col in 0..area.width {
            let (x, y) = (col as f64 + 0.5, row as f64 * 2.0 + 0.5);
            let cell = &mut buf[(area.x + col, area.y + row)];
            cell.set_symbol("▀");
            cell.set_fg(supersample(&pixel, x, y));
            cell.set_bg(supersample(&pixel, x, y + 1.0));
        }
    }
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

fn gray(v: f64) -> Color {
    let v = v.clamp(0.0, 1.0).powf(0.85);
    Color::Rgb((v * 238.0) as u8, (v * 232.0) as u8, (v * 220.0) as u8)
}

fn mix(a: (f64, f64, f64), b: (f64, f64, f64), t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::Rgb(
        (a.0 + (b.0 - a.0) * t) as u8,
        (a.1 + (b.1 - a.1) * t) as u8,
        (a.2 + (b.2 - a.2) * t) as u8,
    )
}

/// Writes `symbol` on a cell, keeping its background (overlay on top of pixels).
fn overlay(buf: &mut Buffer, x: u16, y: u16, symbol: &str, fg: Color) {
    let cell = &mut buf[(x, y)];
    let bg = match (cell.symbol(), cell.fg, cell.bg) {
        ("▀", top, _) => top,
        (_, _, bg) => bg,
    };
    cell.set_symbol(symbol).set_fg(fg).set_bg(bg);
}

fn overlay_str(buf: &mut Buffer, x: u16, y: u16, text: &str, fg: Color) {
    for (i, ch) in text.chars().enumerate() {
        overlay(buf, x + i as u16, y, &ch.to_string(), fg);
    }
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

// ---------------------------------------------------------------------------
// LM window with the Landing Point Designator
// ---------------------------------------------------------------------------

const LPD_TOP: f64 = -8.0; // degrees below the window reference at the top edge
const LPD_BOTTOM: f64 = 72.0;
const LPD_AXIS: f64 = 0.62; // horizontal position of the vertical LPD scale

fn window_panel(buf: &mut Buffer, area: Rect, c: &Cockpit) {
    let title = match c.view {
        View::Surface { .. } => "CDR WINDOW · LANDING POINT DESIGNATOR",
        View::Sky => "CDR WINDOW · WINDOWS UP",
    };
    let block = panel(title);
    let inner = block.inner(area);
    block.render(area, buf);

    let w = inner.width as f64;
    let h = inner.height as f64 * 2.0;
    let k = (LPD_BOTTOM - LPD_TOP) / h; // degrees per pixel
    let axis = w * LPD_AXIS;

    match c.view {
        View::Surface { alt_ft, .. } => {
            let alt_m = alt_ft * 0.3048;
            let dip = (2.0 * alt_m / 1_737_400.0).sqrt().to_degrees();
            paint(buf, inner, |x, y| {
                let d = LPD_TOP + y * k;
                let a = (x - axis) * k;
                if d <= dip {
                    return Color::Rgb(0, 0, 0);
                }
                let dist = alt_m / (d - dip).to_radians().tan();
                let gx = dist * a.to_radians().tan();
                let gy = dist;
                // Ground footprint of one pixel, to avoid aliasing far craters.
                let footprint = dist * k.to_radians() / (d - dip).to_radians().sin();
                let albedo = 0.50 + 0.30 * (fbm(gx / 1600.0, gy / 1600.0, 3) - 0.5);
                let relief = crater_shade(gx, gy, footprint * 3.0);
                let horizon = (1.0 - (d - dip) / 6.0).clamp(0.0, 1.0);
                gray(albedo + 0.8 * relief * (1.0 - horizon) + 0.12 * horizon)
            });
        }
        View::Sky => {
            let (ex, ey, er) = (axis - w * 0.28, h * 0.30, 5.5);
            paint(buf, inner, |x, y| {
                let (dx, dy) = (x - ex, y - ey);
                let r = (dx * dx + dy * dy).sqrt();
                if r < er {
                    let lit = -dx / er * 0.8 + 0.6;
                    let cloud = fbm(x / 2.5, y / 2.5, 5);
                    if lit < 0.15 {
                        return Color::Rgb(6, 10, 22);
                    }
                    return if cloud > 0.62 {
                        mix((150.0, 160.0, 170.0), (245.0, 245.0, 245.0), lit)
                    } else {
                        mix((20.0, 50.0, 110.0), (60.0, 120.0, 210.0), lit)
                    };
                }
                let s = hash(x as i64, y as i64, 42);
                if s.is_multiple_of(211) {
                    let v = 70.0 + unit(s) * 120.0;
                    return Color::Rgb(v as u8, v as u8, (v + 20.0).min(255.0) as u8);
                }
                Color::Rgb(0, 0, 0)
            });
            overlay_str(
                buf,
                inner.x + (ex - 3.0) as u16,
                inner.y + ((ey + er) / 2.0) as u16 + 2,
                "EARTH",
                MUTED,
            );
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
                let cell = &mut buf[(inner.x + col, inner.y + row)];
                let texture = if (col + row * 3).is_multiple_of(7) {
                    "░"
                } else {
                    " "
                };
                cell.set_symbol(texture)
                    .set_fg(Color::Rgb(60, 62, 66))
                    .set_bg(FRAME);
            }
        }
    }

    // LPD reticle: vertical scale graduated in degrees.
    let col = inner.x + axis as u16;
    let row_of = |deg: f64| inner.y + ((deg - LPD_TOP) / k / 2.0) as u16;
    for row in row_of(0.0)..=row_of(70.0) {
        overlay(buf, col, row, "│", RETICLE);
    }
    for deg in (0..=70).step_by(5) {
        let r = row_of(deg as f64);
        if deg % 10 == 0 {
            overlay_str(buf, col - 5, r, &format!("{deg:>2} ─"), RETICLE);
            overlay(buf, col, r, "┼", RETICLE);
            overlay(buf, col + 1, r, "─", RETICLE);
        } else {
            overlay(buf, col - 1, r, "─", RETICLE);
            overlay(buf, col, r, "┤", RETICLE);
        }
    }
    // Horizontal reference bar.
    let top = row_of(0.0);
    for dx in 1..=12 {
        overlay(buf, col - dx - 5, top, "─", RETICLE);
        overlay(buf, col + dx + 1, top, "─", RETICLE);
    }
    overlay_str(buf, col + 15, top, "LPD", RETICLE);

    if let View::Surface { lpd_deg, .. } = c.view {
        let r = row_of(lpd_deg);
        overlay_str(buf, col + 2, r, "◄ ", AMBER);
        overlay(buf, col, r, "◆", AMBER);
        overlay_str(buf, col + 4, r, &format!("LS {lpd_deg:.0}°"), AMBER);
    }
}

// ---------------------------------------------------------------------------
// DSKY
// ---------------------------------------------------------------------------

const GLYPHS: &[(char, [&str; 3])] = &[
    ('0', ["█▀█", "█ █", "▀▀▀"]),
    ('1', ["  █", "  █", "  ▀"]),
    ('2', ["▀▀█", "█▀▀", "▀▀▀"]),
    ('3', ["▀▀█", " ▀█", "▀▀▀"]),
    ('4', ["█ █", "▀▀█", "  ▀"]),
    ('5', ["█▀▀", "▀▀█", "▀▀▀"]),
    ('6', ["█▀▀", "█▀█", "▀▀▀"]),
    ('7', ["▀▀█", "  █", "  ▀"]),
    ('8', ["█▀█", "█▀█", "▀▀▀"]),
    ('9', ["█▀█", "▀▀█", "▀▀▀"]),
    ('+', [" ╻ ", "━╋━", " ╹ "]),
    ('-', ["   ", "━━━", "   "]),
    (' ', ["   ", "   ", "   "]),
];

fn seven_seg(buf: &mut Buffer, x: u16, y: u16, text: &str) {
    for (i, ch) in text.chars().enumerate() {
        let glyph = GLYPHS
            .iter()
            .find(|(c, _)| *c == ch)
            .map(|(_, g)| g)
            .unwrap();
        for (r, line) in glyph.iter().enumerate() {
            buf.set_string(
                x + i as u16 * 4,
                y + r as u16,
                line,
                Style::new().fg(EL_GREEN).bg(EL_BG),
            );
        }
    }
}

fn el_label(buf: &mut Buffer, x: u16, y: u16, text: &str, lit: bool) {
    let style = if lit {
        Style::new().fg(Color::Black).bg(EL_GREEN).bold()
    } else {
        Style::new()
            .fg(Color::Rgb(40, 70, 48))
            .bg(Color::Rgb(20, 40, 26))
    };
    buf.set_string(x, y, text, style);
}

fn status_light(buf: &mut Buffer, area: Rect, label: &str, lit: bool) {
    let amber = matches!(
        label,
        "PROG" | "TEMP" | "GIMBAL LOCK" | "RESTART" | "TRACKER" | "ALT" | "VEL"
    );
    let bg = match (lit, amber) {
        (false, _) => LIGHT_OFF,
        (true, true) => AMBER,
        (true, false) => LIGHT_WHITE,
    };
    let fg = if lit {
        Color::Black
    } else {
        Color::Rgb(96, 96, 90)
    };
    buf.set_style(area, Style::new().bg(bg));
    let words: Vec<&str> = label.split(' ').collect();
    let lines: Vec<String> = if words.len() > 1 {
        vec![words[0].into(), words[1..].join(" ")]
    } else {
        vec![String::new(), label.into()]
    };
    for (i, l) in lines.iter().enumerate() {
        let pad = (area.width as usize).saturating_sub(l.len()) / 2;
        buf.set_string(
            area.x + pad as u16,
            area.y + i as u16,
            l,
            Style::new().fg(fg).bg(bg).bold(),
        );
    }
}

fn dsky_panel(buf: &mut Buffer, area: Rect, c: &Cockpit) {
    let block = panel("DSKY · LGC");
    let inner = block.inner(area);
    block.render(area, buf);
    let [display, _, keypad] = Layout::vertical([
        Constraint::Length(21),
        Constraint::Length(1),
        Constraint::Length(9),
    ])
    .areas(inner.inner(ratatui::layout::Margin::new(1, 0)));
    let [lights, _, el] = Layout::horizontal([
        Constraint::Length(19),
        Constraint::Length(2),
        Constraint::Min(0),
    ])
    .areas(display);

    // Status lights: two columns of seven, as on the LM DSKY.
    let left = [
        "UPLINK ACTY",
        "NO ATT",
        "STBY",
        "KEY REL",
        "OPR ERR",
        "",
        "",
    ];
    let right = [
        "TEMP",
        "GIMBAL LOCK",
        "PROG",
        "RESTART",
        "TRACKER",
        "ALT",
        "VEL",
    ];
    for (i, (l, r)) in left.iter().zip(right).enumerate() {
        let y = lights.y + i as u16 * 3;
        status_light(buf, Rect::new(lights.x, y, 9, 2), l, c.lit.contains(l));
        status_light(
            buf,
            Rect::new(lights.x + 10, y, 9, 2),
            r,
            c.lit.contains(&r),
        );
    }

    // Electroluminescent display.
    buf.set_style(el, Style::new().bg(EL_BG));
    let (x, y) = (el.x + 1, el.y);
    let comp = c.lit.contains(&"COMP ACTY");
    el_label(buf, x, y, " COMP ", comp);
    el_label(buf, x, y + 1, " ACTY ", comp);
    el_label(buf, x + 16, y, "  PROG  ", true);
    seven_seg(buf, x + 17, y + 1, c.prog);
    el_label(buf, x, y + 4, "  VERB  ", true);
    el_label(buf, x + 16, y + 4, "  NOUN  ", true);
    seven_seg(buf, x + 1, y + 5, c.verb);
    seven_seg(buf, x + 17, y + 5, c.noun);
    for (i, reg) in c.regs.iter().enumerate() {
        let ry = y + 8 + i as u16 * 4;
        buf.set_string(x, ry, "━".repeat(24), Style::new().fg(EL_GREEN).bg(EL_BG));
        seven_seg(buf, x, ry + 1, reg);
    }

    // Keypad, laid out as the real DSKY.
    let rows: [&[&str]; 3] = [
        &["", "+", "7", "8", "9", "CLR", ""],
        &["VERB", "-", "4", "5", "6", "PRO", "ENTR"],
        &["NOUN", "0", "1", "2", "3", "KEY REL", "RSET"],
    ];
    let widths = [6u16, 5, 5, 5, 5, 9, 6];
    for (r, keys) in rows.iter().enumerate() {
        let mut kx = keypad.x;
        let ky = keypad.y + r as u16 * 3;
        for (label, w) in keys.iter().zip(widths) {
            if !label.is_empty() {
                let edge = Style::new().fg(KEY).bg(PANEL);
                buf.set_string(kx, ky, "▄".repeat(w as usize), edge);
                buf.set_string(kx, ky + 2, "▀".repeat(w as usize), edge);
                let pad = (w as usize - label.len()) / 2;
                let text = format!(
                    "{}{label}{}",
                    " ".repeat(pad),
                    " ".repeat(w as usize - pad - label.len())
                );
                buf.set_string(
                    kx,
                    ky + 1,
                    text,
                    Style::new().fg(LIGHT_WHITE).bg(KEY).bold(),
                );
            }
            kx += w + 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Flight instruments
// ---------------------------------------------------------------------------

fn instruments_panel(frame: &mut Frame, area: Rect, c: &Cockpit) {
    let [fdai, tapes, prop, log] = Layout::horizontal([
        Constraint::Length(34),
        Constraint::Length(36),
        Constraint::Length(38),
        Constraint::Min(0),
    ])
    .areas(area);
    fdai_panel(frame.buffer_mut(), fdai, c);
    tapes_panel(frame.buffer_mut(), tapes, c);
    propulsion_panel(frame, prop, c);
    log_panel(frame, log, c);
}

fn fdai_panel(buf: &mut Buffer, area: Rect, c: &Cockpit) {
    let block = panel("FDAI");
    let inner = block.inner(area);
    block.render(area, buf);
    let ball = Rect::new(inner.x + 1, inner.y, 22, inner.height);
    let (cx, cy, r) = (11.0, inner.height as f64, inner.height as f64 - 0.6);
    let (sin, cos) = c.roll.to_radians().sin_cos();
    let scale = r / 60.0; // pixels per degree of pitch
    paint(buf, ball, |x, y| {
        let (dx, dy) = (x - cx, y - cy);
        let d = (dx * dx + dy * dy).sqrt();
        if d > r + 0.6 {
            return PANEL;
        }
        if d > r - 0.4 {
            return Color::Rgb(140, 144, 150);
        }
        let v = dx * sin + dy * cos + (c.pitch - 45.0) * scale;
        let shade = 0.75 + 0.25 * (1.0 - d / r);
        if v.abs() < 0.5 {
            gray(shade)
        } else if v < 0.0 {
            gray(0.78 * shade)
        } else {
            gray(0.10 * shade)
        }
    });
    let mid = ball.y + ball.height / 2;
    overlay_str(buf, ball.x + 6, mid, "━━", AMBER);
    overlay(buf, ball.x + 10, mid, "◆", AMBER);
    overlay_str(buf, ball.x + 13, mid, "━━", AMBER);
    overlay(buf, ball.x + 11, ball.y, "▼", AMBER);
    let info = Rect::new(inner.x + 24, inner.y + 2, inner.width - 24, 8);
    let style = Style::new().fg(MUTED).bg(PANEL);
    let value = Style::new().fg(TEXT).bg(PANEL).bold();
    for (i, (label, v)) in [("PITCH", c.pitch), ("ROLL", c.roll), ("YAW", 0.0)]
        .iter()
        .enumerate()
    {
        buf.set_string(info.x, info.y + i as u16 * 2, *label, style);
        buf.set_string(
            info.x,
            info.y + i as u16 * 2 + 1,
            format!("{v:+05.1}°"),
            value,
        );
    }
}

fn tapes_panel(buf: &mut Buffer, area: Rect, c: &Cockpit) {
    let block = panel("ALT · ALT RATE");
    let inner = block.inner(area);
    block.render(area, buf);
    let mid = inner.height / 2;
    let tape = |buf: &mut Buffer, x: u16, unit: &str, value: i32, step: i32| {
        let base = value - value.rem_euclid(step);
        for r in 0..inner.height {
            let off = mid as i32 - r as i32;
            let v = base + off * step;
            let y = inner.y + r;
            let s = Style::new().fg(MUTED).bg(Color::Rgb(22, 23, 26));
            buf.set_string(x, y, format!(" {v:>6} ┤"), s);
        }
        let s = Style::new().fg(Color::Black).bg(EL_GREEN).bold();
        buf.set_string(x - 1, inner.y + mid, format!("▶{value:>6} {unit}"), s);
    };
    tape(
        buf,
        inner.x + 2,
        "ft ",
        c.alt_ft,
        if c.alt_ft > 10_000 { 500 } else { 100 },
    );
    tape(buf, inner.x + 19, "f/s", c.alt_rate, 10);
}

fn propulsion_panel(frame: &mut Frame, area: Rect, c: &Cockpit) {
    let block = panel("PROPULSION");
    let inner = block.inner(area).inner(ratatui::layout::Margin::new(1, 0));
    frame.render_widget(block, area);
    let gauge = |label: &str, ratio: f64, color: Color| {
        LineGauge::default()
            .ratio(ratio)
            .label(Span::styled(
                format!("{label:<9}{:>4.0}%  ", ratio * 100.0),
                Style::new().fg(TEXT),
            ))
            .filled_style(Style::new().fg(color))
            .unfilled_style(Style::new().fg(Color::Rgb(60, 62, 66)))
            .filled_symbol("━")
            .unfilled_symbol("━")
    };
    let rows = Layout::vertical([Constraint::Length(2); 5]).split(inner);
    let fuel_color = if c.fuel < 0.1 { RED } else { EL_GREEN };
    frame.render_widget(gauge("DPS FUEL", c.fuel, fuel_color), rows[0]);
    frame.render_widget(gauge("DPS OXID", c.oxid, fuel_color), rows[1]);
    frame.render_widget(gauge("THROTTLE", c.throttle, AMBER), rows[2]);
    frame.render_widget(gauge("RCS A", c.rcs.0, CYAN), rows[3]);
    frame.render_widget(gauge("RCS B", c.rcs.1, CYAN), rows[4]);
}

fn log_panel(frame: &mut Frame, area: Rect, c: &Cockpit) {
    let block = panel("MISSION LOG · CAPCOM");
    let lines: Vec<Line> = c
        .log
        .iter()
        .flat_map(|(t, msg, color)| {
            [
                Line::from(vec![
                    Span::styled(format!(" {t}  "), Style::new().fg(MUTED)),
                    Span::styled(*msg, Style::new().fg(*color)),
                ]),
                Line::raw(""),
            ]
        })
        .collect();
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

// ---------------------------------------------------------------------------
// Mission select
// ---------------------------------------------------------------------------

const FONT: &[(char, [&str; 5])] = &[
    ('A', [" ███ ", "█   █", "█████", "█   █", "█   █"]),
    ('P', ["████ ", "█   █", "████ ", "█    ", "█    "]),
    ('O', [" ███ ", "█   █", "█   █", "█   █", " ███ "]),
    ('L', ["█    ", "█    ", "█    ", "█    ", "█████"]),
    ('S', [" ████", "█    ", " ███ ", "    █", "████ "]),
    ('I', ["█████", "  █  ", "  █  ", "  █  ", "█████"]),
    ('M', ["█   █", "██ ██", "█ █ █", "█   █", "█   █"]),
];

fn big_text(buf: &mut Buffer, x: u16, y: u16, text: &str, colors: (Color, Color)) {
    for (i, ch) in text.chars().enumerate() {
        let glyph = FONT.iter().find(|(c, _)| *c == ch).map(|(_, g)| g).unwrap();
        for (r, line) in glyph.iter().enumerate() {
            let t = r as f64 / 4.0;
            let color = match (colors.0, colors.1) {
                (Color::Rgb(a, b, c), Color::Rgb(d, e, f)) => mix(
                    (a as f64, b as f64, c as f64),
                    (d as f64, e as f64, f as f64),
                    t,
                ),
                _ => colors.0,
            };
            buf.set_string(x + i as u16 * 7, y + r as u16, line, Style::new().fg(color));
        }
    }
}

fn draw_mission_select(frame: &mut Frame) {
    let area = frame.area();
    frame
        .buffer_mut()
        .set_style(area, Style::new().bg(BG).fg(TEXT));
    let [header, main, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    header_bar(
        frame,
        header,
        "MISSION CONTROL",
        "SELECT A MISSION PHASE",
        "000:00:00",
    );
    footer_bar(
        frame,
        footer,
        &[
            ("↑↓", "select"),
            ("⏎", "launch"),
            ("S", "settings"),
            ("F1", "help"),
            ("Q", "quit"),
        ],
    );

    let [art, menu] =
        Layout::horizontal([Constraint::Percentage(55), Constraint::Min(0)]).areas(main);

    // Space art: the Moon, close, with the Earth rising behind it.
    let buf = frame.buffer_mut();
    let w = art.width as f64;
    let h = art.height as f64 * 2.0;
    let (mx, my, mr) = (w * 0.48, h * 0.62, h * 0.42);
    let (ex, ey, er) = (w * 0.86, h * 0.17, h * 0.085);
    let light = (-0.55f64, -0.35f64, 0.76f64);
    paint(buf, art, |x, y| {
        let (dx, dy) = ((x - mx) / mr, (y - my) / mr);
        let d2 = dx * dx + dy * dy;
        if d2 < 1.0 {
            let dz = (1.0 - d2).sqrt();
            let lambert = (dx * light.0 + dy * light.1 + dz * light.2).max(0.0);
            let maria = fbm(dx * 2.2 + 3.0, dy * 2.2, 11);
            let albedo =
                if maria > 0.58 { 0.48 } else { 0.78 } + 0.12 * fbm(dx * 14.0, dy * 14.0, 4);
            let crater = crater_shade(dx * 9000.0 / dz.max(0.25), dy * 9000.0, 60.0) * 0.25;
            return gray((albedo + crater) * lambert);
        }
        let (ux, uy) = ((x - ex) / er, (y - ey) / er);
        let e2 = ux * ux + uy * uy;
        if e2 < 1.0 {
            let uz = (1.0 - e2).sqrt();
            let lambert = (ux * -0.8 + uy * -0.1 + uz * 0.6).max(0.0);
            let cloud = fbm(ux * 3.0, uy * 3.0, 21);
            let land = fbm(ux * 2.0 + 7.0, uy * 2.0, 23);
            let (r, g, b) = if cloud > 0.6 {
                (240.0, 240.0, 240.0)
            } else if land > 0.6 {
                (90.0, 130.0, 70.0)
            } else {
                (40.0, 90.0, 190.0)
            };
            return mix((0.0, 0.0, 4.0), (r, g, b), lambert * 1.3);
        }
        let s = hash(x as i64, y as i64, 7);
        if s.is_multiple_of(97) {
            let v = 60.0 + unit(s) * 170.0;
            return Color::Rgb(v as u8, v as u8, (v + 15.0).min(255.0) as u8);
        }
        BG
    });

    // Title and phase list.
    let [_, title, subtitle, _, list, _, detail] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(5),
        Constraint::Length(2),
        Constraint::Length(1),
        Constraint::Length(20),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(menu.inner(ratatui::layout::Margin::new(3, 0)));
    big_text(
        frame.buffer_mut(),
        title.x,
        title.y,
        "APOLLOSIM",
        (EL_GREEN, Color::Rgb(40, 140, 80)),
    );
    frame.render_widget(
        Line::from(vec![
            Span::styled("APOLLO 11 ", Style::new().fg(TEXT).bold()),
            Span::styled(
                "· July 1969 · Luminary099 / Comanche055",
                Style::new().fg(MUTED),
            ),
        ]),
        subtitle,
    );

    let phases: [(&str, &str, &str, bool); 9] = [
        ("01", "Launch & Earth orbit", "CM · P11", false),
        ("02", "Translunar injection", "CM · P15", false),
        ("03", "Lunar orbit insertion", "CM · P40", false),
        ("04", "Undocking & DOI", "LM · P30/P40", false),
        ("05", "Powered descent", "LM · P63 → P66", true),
        ("06", "Lunar surface", "LM · P68", false),
        ("07", "Ascent to orbit", "LM · P12", false),
        ("08", "Rendezvous & docking", "LM · P20/P34", false),
        ("09", "Transearth & entry", "CM · P61 → P67", false),
    ];
    let lines: Vec<Line> = phases
        .iter()
        .flat_map(|(n, name, prog, selected)| {
            let style = if *selected {
                Style::new().fg(Color::Black).bg(EL_GREEN).bold()
            } else {
                Style::new().fg(TEXT)
            };
            let row = Line::from(vec![
                Span::styled(if *selected { " ▶ " } else { "   " }, style),
                Span::styled(format!("{n}  {name:<26}"), style),
                Span::styled(
                    format!("{prog:>16} "),
                    if *selected {
                        style
                    } else {
                        Style::new().fg(MUTED)
                    },
                ),
            ]);
            [row, Line::raw("")]
        })
        .collect();
    frame.render_widget(Paragraph::new(lines).block(panel("MISSION PHASES")), list);

    let text = vec![
        Line::from(Span::styled(
            "POWERED DESCENT — Sea of Tranquility, 50 000 ft",
            Style::new().fg(AMBER).bold(),
        )),
        Line::raw(""),
        Line::from("Fly P63 braking, then P64 approach with the Landing"),
        Line::from("Point Designator. Take manual control in P66 and land"),
        Line::from("before the fuel runs out."),
        Line::raw(""),
        Line::from(vec![
            Span::styled("Difficulty ", Style::new().fg(MUTED)),
            Span::styled("●●●○○", Style::new().fg(AMBER)),
            Span::styled("   Duration ", Style::new().fg(MUTED)),
            Span::raw("12 min"),
            Span::styled("   Alarms ", Style::new().fg(MUTED)),
            Span::styled("1201 · 1202", Style::new().fg(RED)),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(text)
            .block(panel("BRIEFING"))
            .style(Style::new().add_modifier(Modifier::empty())),
        detail,
    );
}

// ---------------------------------------------------------------------------
// HTML export
// ---------------------------------------------------------------------------

fn css(color: Color, default: &str) -> String {
    match color {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Black => "#000000".into(),
        Color::White => "#ffffff".into(),
        _ => default.into(),
    }
}

/// Renders runs made only of block elements as CSS gradients, so that
/// half-block pixels tile perfectly whatever the font metrics.
fn is_block(symbol: &str) -> bool {
    matches!(symbol, "▀" | "▄" | "█")
}

fn block_cells(text: &str, fg: &str, bg: &str) -> Option<String> {
    if !text.chars().all(|c| matches!(c, '▀' | '▄' | '█')) {
        return None;
    }
    Some(
        text.chars()
            .map(|c| {
                let (top, bottom) = match c {
                    '▀' => (fg, bg),
                    '▄' => (bg, fg),
                    _ => (fg, fg),
                };
                format!(
                    "<span style=\"background:linear-gradient({top} 50%,{bottom} 50%)\"> </span>"
                )
            })
            .collect(),
    )
}

fn buffer_to_html(buf: &Buffer, title: &str) -> String {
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
            let (fg, bg) = (css(key.0, "#c4c8ce"), css(key.1, "#111215"));
            if let Some(blocks) = block_cells(&text, &fg, &bg) {
                body.push_str(&blocks);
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
                "<span style=\"color:{};background:{};{weight}\">{text}</span>",
                css(key.0, "#c4c8ce"),
                css(key.1, "#111215"),
            ));
        }
        body.push_str("</div>");
    }
    format!(
        r#"<!DOCTYPE html>
<html><head><meta charset="utf-8"><title>{title}</title>
<style>
  body {{ margin: 0; background: #ff00ff; display: inline-block; }}
  .term {{ background: #111215; border: 1px solid #3a3d44; }}
  .bar {{ height: 34px; background: #24262b; display: flex; align-items: center; padding: 0 14px;
          font: 13px system-ui, sans-serif; color: #9aa0a8; gap: 8px; }}
  .dot {{ width: 12px; height: 12px; border-radius: 50%; display: inline-block; }}
  .bar span.t {{ margin-left: 12px; }}
  pre {{ margin: 0; padding: 10px 12px; font-family: "JetBrainsMono Nerd Font Mono", "DejaVu Sans Mono", monospace;
         font-size: 15px; line-height: normal; }}
  .r {{ white-space: pre; height: 1.32em; overflow: hidden; }}
  .r span {{ display: inline; }}
</style></head>
<body><div class="term">
<div class="bar"><span class="dot" style="background:#ff5f57"></span><span class="dot" style="background:#febc2e"></span><span class="dot" style="background:#28c840"></span><span class="t">apollosim — {WIDTH}×{HEIGHT}</span></div>
<pre>{body}</pre></div></body></html>
"#
    )
}
