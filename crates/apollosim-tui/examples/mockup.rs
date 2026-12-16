//! Visual mock-ups of the target apollosim interface, in the four
//! Catppuccin flavors.
//!
//! These scenes are static: they describe what the simulator should look like,
//! not how it will be implemented.
//!
//! ```sh
//! cargo run --example mockup                  # preview (←/→ scene, t theme, q quit)
//! cargo run --example mockup -- --html <dir>  # export scenes × flavors as HTML
//! cargo run --example mockup -- --no-nerd-font --colors 256   # preview the fallbacks
//! ```
//!
//! A Nerd Font (for the rounded powerline caps) and a true-color terminal are
//! recommended.

use std::{fs, io, path::Path};

use apollosim_agc::dsky::{Digit, Display, Light, Pair, Register, Sign};
use apollosim_sim::{
    debrief::{ALTITUDE, Debrief, RATE, fuel_profile, score},
    mission::Mission,
    scenario::Sample,
    touchdown::Outcome,
};
use apollosim_tui::{
    color::{ColorDepth, reduce},
    theme::{Flavor, Theme, mix},
    tone::Tone,
    widgets::{
        DebriefView, Dsky, Entry, Gauge, HalfBlocks, Panel, Pill, Tape, Timeline,
        canvas::{bitmap, overlay},
    },
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame, Terminal,
    backend::TestBackend,
    buffer::Buffer,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    widgets::Widget,
};

const WIDTH: u16 = 160;
const HEIGHT: u16 = 48;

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
    Scene {
        name: "debrief",
        draw: draw_debrief,
    },
];

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--html") {
        let dir = args.get(pos + 1).map(String::as_str).unwrap_or("mockups");
        return export_html(Path::new(dir));
    }
    // Capability fallbacks, for checking them in a terminal (the HTML export always uses 24-bit
    // colour and Nerd Font caps).
    let nerd_font = !args.iter().any(|a| a == "--no-nerd-font");
    let depth = if args.windows(2).any(|w| w[0] == "--colors" && w[1] == "256") {
        ColorDepth::Palette256
    } else {
        ColorDepth::TrueColor
    };
    preview(nerd_font, depth)
}

fn preview(nerd_font: bool, depth: ColorDepth) -> io::Result<()> {
    let mut terminal = ratatui::init();
    let (mut index, mut flavor) = (0usize, Flavor::Mocha);
    let result = loop {
        let theme = Theme::new(flavor).with_nerd_font(nerd_font);
        let drawn = terminal.draw(|f| {
            (SCENES[index].draw)(f, &theme);
            reduce(f.buffer_mut(), depth);
        });
        if let Err(e) = drawn {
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

/// Draws a library [`Pill`] at (`x`, `y`) and returns its width.
#[allow(clippy::too_many_arguments)]
fn pill(
    buf: &mut Buffer,
    t: &Theme,
    x: u16,
    y: u16,
    text: &str,
    fg: Color,
    bg: Color,
    outside: Option<Color>,
) -> u16 {
    let mut pill = Pill::new(t, text).fg(fg).bg(bg);
    if let Some(outside) = outside {
        pill = pill.outside(outside);
    }
    let width = pill.width();
    pill.render(Rect::new(x, y, width, 1), buf);
    width
}

/// Writes a string and returns the position right after it.
fn put(buf: &mut Buffer, x: u16, y: u16, text: &str, style: Style) -> (u16, u16) {
    buf.set_stringn(x, y, text, usize::MAX, style)
}

fn header_bar(buf: &mut Buffer, t: &Theme, area: Rect, crumbs: &[&str], program: &str, met: &str) {
    buf.set_style(area, Style::new().bg(t.mantle));
    let y = area.y;
    let mut x = area.x + 1;
    x += pill(
        buf,
        t,
        x,
        y,
        "◉ APOLLOSIM",
        t.crust,
        t.mauve,
        Some(t.mantle),
    ) + 2;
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
        - Pill::new(t, met_text.as_str()).width()
        - Pill::new(t, "×1").width()
        - flavor.chars().count() as u16
        - 3;
    let (nx, _) = put(buf, rx, y, &flavor, Style::new().fg(t.overlay1));
    rx = nx + 2;
    rx += pill(buf, t, rx, y, "×1", t.text, t.surface1, Some(t.mantle)) + 1;
    pill(buf, t, rx, y, &met_text, t.crust, t.green, Some(t.mantle));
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

fn pill_over(buf: &mut Buffer, t: &Theme, x: u16, y: u16, text: &str, fg: Color, bg: Color) -> u16 {
    pill(buf, t, x, y, text, fg, bg, None)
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
    let block = Panel::new(t, title).accent(t.blue).focused(true).block();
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
            HalfBlocks::new(t, |_: &Theme, x: f64, y: f64| {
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
            })
            .render(inner, buf);
        }
        View::Sky => {
            let (ex, ey, er) = (axis - w * 0.30, h * 0.34, 8.0);
            HalfBlocks::new(t, |_: &Theme, x: f64, y: f64| {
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
            })
            .render(inner, buf);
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
            pill_over(buf, t, col - 7, r, &format!("{deg:>2}"), t.crust, reticle);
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
            t,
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
        x += pill_over(buf, t, x, y, &text, t.text, t.surface0) + 1;
    }
}

// ---------------------------------------------------------------------------
// DSKY
// ---------------------------------------------------------------------------

/// The cockpit's DSKY state as the display model.
fn display(c: &Cockpit) -> Display {
    let pair = |text: &str| Pair::number(text.parse().unwrap()).unwrap();
    let register = |text: &str| {
        let mut chars = text.chars();
        let sign = match chars.next() {
            Some('+') => Sign::Plus,
            Some('-') => Sign::Minus,
            _ => Sign::Blank,
        };
        let mut digits = [Digit::BLANK; 5];
        for (digit, ch) in digits.iter_mut().zip(chars) {
            *digit = ch
                .to_digit(10)
                .and_then(|n| Digit::new(n as u8))
                .unwrap_or(Digit::BLANK);
        }
        Register { sign, digits }
    };
    let mut d = Display::default();
    d.prog = pair(c.prog);
    d.verb = pair(c.verb);
    d.noun = pair(c.noun);
    for (r, text) in d.r.iter_mut().zip(c.regs) {
        *r = register(text);
    }
    d.comp_acty = c.lit.contains(&"COMP ACTY");
    for light in Light::ALL {
        d.set_light(
            light,
            !light.label().is_empty() && c.lit.contains(&light.label()),
        );
    }
    d
}

fn dsky_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let panel = Panel::new(t, "DSKY · LGC").accent(t.green).focused(false);
    let inner = panel.block().inner(area);
    panel.render(area, buf);
    Dsky::new(t, &display(c)).render(inner, buf);
}

// ---------------------------------------------------------------------------
// Flight instruments
// ---------------------------------------------------------------------------

fn fdai_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let block = Panel::new(t, "FDAI")
        .accent(t.lavender)
        .focused(false)
        .block();
    let inner = block.inner(area);
    block.render(area, buf);
    let ball = Rect::new(inner.x + 1, inner.y, 21, inner.height);
    let (cx, cy) = (10.5, inner.height as f64);
    let r = inner.height as f64 - 0.4;
    let (sin, cos) = c.roll.to_radians().sin_cos();
    let scale = r / 60.0;
    let sky = mix(t.void(), t.glow(), 0.80);
    let ground = mix(t.void(), t.glow(), 0.12);
    HalfBlocks::new(t, |_: &Theme, x: f64, y: f64| {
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
    })
    .render(ball, buf);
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
    let block = Panel::new(t, "ALT · ALT RATE")
        .accent(t.sky)
        .focused(false)
        .block();
    let inner = block.inner(area);
    block.render(area, buf);
    let step = if c.alt_ft > 10_000 { 500 } else { 100 };
    let column = |dx: u16| Rect::new(inner.x + dx, inner.y, 15, inner.height);
    Tape::new(t, c.alt_ft, step, "ft")
        .accent(t.green)
        .render(column(1), buf);
    Tape::new(t, c.alt_rate, 10, "f/s")
        .accent(t.sky)
        .render(column(17), buf);
}

fn propulsion_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let block = Panel::new(t, "PROPULSION")
        .accent(t.peach)
        .focused(false)
        .block();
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
        Gauge::new(t, label, ratio).color(color).render(row, buf);
    }
}

fn log_panel(buf: &mut Buffer, t: &Theme, area: Rect, c: &Cockpit) {
    let block = Panel::new(t, "MISSION LOG · CAPCOM")
        .accent(t.mauve)
        .focused(false)
        .block();
    let inner = block.inner(area).inner(Margin::new(1, 0));
    block.render(area, buf);
    let entries: Vec<Entry> = c
        .log
        .iter()
        .map(|&(time, text, tone)| Entry { time, text, tone })
        .collect();
    Timeline::new(t, &entries).render(inner, buf);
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
    let block = Panel::new(t, "Earthrise")
        .accent(t.blue)
        .focused(false)
        .block();
    let canvas = block.inner(art);
    block.render(art, buf);
    let w = canvas.width as f64;
    let h = canvas.height as f64 * 2.0;
    let (mx, my, mr) = (w * 0.42, h * 0.68, h * 0.52);
    let (ex, ey, er) = (w * 0.80, h * 0.20, h * 0.09);
    let light = (-0.62f64, -0.30f64, 0.72f64);
    let void = t.void();
    HalfBlocks::new(t, |_: &Theme, x: f64, y: f64| {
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
    })
    .render(canvas, buf);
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

    let block = Panel::new(t, "Mission phases")
        .accent(t.green)
        .focused(true)
        .block();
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
        let tx = row.right() - Pill::new(t, *prog).width() - 1;
        if *selected {
            pill(buf, t, tx, y, prog, t.crust, t.green, Some(bg));
        } else {
            buf.set_string(tx + 2, y, *prog, Style::new().fg(t.overlay0).bg(bg));
        }
    }

    let block = Panel::new(t, "Briefing")
        .accent(t.peach)
        .focused(false)
        .block();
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
    x += pill(
        buf,
        t,
        x,
        y,
        "difficulty ●●●○○",
        t.crust,
        t.yellow,
        Some(t.base),
    ) + 1;
    x += pill(buf, t, x, y, "12 min", t.text, t.surface1, Some(t.base)) + 1;
    pill(
        buf,
        t,
        x,
        y,
        "alarms 1201 · 1202",
        t.crust,
        t.red,
        Some(t.base),
    );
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

// ---------------------------------------------------------------------------
// Debrief
// ---------------------------------------------------------------------------

/// `points` linearly interpolated at `x`, held flat outside them.
fn interpolate(points: &[(f64, f64)], x: f64) -> f64 {
    let first = points[0];
    let last = points[points.len() - 1];
    if x <= first.0 {
        return first.1;
    }
    if x >= last.0 {
        return last.1;
    }
    let i = points.iter().position(|p| p.0 > x).unwrap_or(1);
    let (a, b) = (points[i - 1], points[i]);
    a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
}

fn draw_debrief(frame: &mut Frame, t: &Theme) {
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
        &["Apollo 11", "Powered descent", "Debrief"],
        "LANDED",
        "102:45:52",
    );
    footer_bar(
        buf,
        t,
        footer,
        &[
            ("r", "replay"),
            ("esc", "flight"),
            ("t", "theme"),
            ("?", "help"),
            ("q", "quit"),
        ],
    );
    // A flight a little higher and later than Apollo 11, from ten minutes before PDI.
    let pdi = ALTITUDE[0].0;
    let fuel = fuel_profile(Mission::Apollo11);
    let trace: Vec<Sample> = (0..=1_380)
        .map(|i| {
            let get = pdi - 600.0 + f64::from(i);
            let late = get - 6.0;
            let altitude = if get < pdi {
                50_400.0 - (get - pdi + 600.0) * 1.7
            } else {
                interpolate(&ALTITUDE, late) * 1.04
            };
            // Building up to the call-outs' 100 ft/s at 102:41:51, then following them.
            let rate = if late < RATE[0].0 {
                RATE[0].1 * ((late - pdi) / (RATE[0].0 - pdi)).clamp(0.0, 1.0)
            } else {
                interpolate(&RATE, late) * 1.04
            };
            Sample {
                get,
                altitude,
                rate,
                fuel: if get < pdi {
                    fuel[0].1
                } else {
                    interpolate(&fuel, late)
                },
            }
        })
        .collect();
    let debrief = Debrief {
        target: "target",
        outcome: Some(Outcome::Nominal),
        distance: 214.0,
        fuel: 3.6,
        speed: Some(1.9),
        score: Some(score(Outcome::Nominal, 214.0, 3.6, 1.9)),
        insertion: None,
    };
    DebriefView::new(t, &trace, debrief, &fuel).render(main.inner(Margin::new(1, 0)), buf);
}
