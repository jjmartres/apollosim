//! The out-the-window view's budget: a 100×36-cell window rendered with half-block pixels in less
//! than 8 ms (APS-51), through the function painter ([`HalfBlocks`]) and through the raster
//! ([`Pixels`]), with the same procedural image; then the lunar surface itself ([`TerrainView`],
//! APS-52) at the P64 approach and low over West crater, and the commander's window around it
//! (APS-53), with the Earth and the stars windows-up (APS-54), and with the LM's shadow and the
//! blowing dust 15 m up (APS-55); the FDAI (APS-61), the altitude tapes (APS-62), the
//! cross-pointer (APS-63) and the propulsion panel (APS-64).

use std::hint::black_box;

use apollosim_agc::io::Cdu;
use apollosim_sim::{
    math::{Quat, Vec3},
    mission::{FIRST, PHASES},
    moon::{LANDING_SITE_RADIUS, sun},
    sky::{TOUCHDOWN, sky, stars},
    terrain::Terrain,
};
use apollosim_tui::{
    theme::Theme,
    widgets::{
        ArtCache, CommanderWindow, CrossPointer, CrossPointerReading, Fdai, FdaiReading,
        HalfBlocks, MissionSelect, ModeSelect, Pixels, PointerScale, PropulsionPanel,
        PropulsionReading, QuantityMonitor, RateScale, TapeMeter, TapeReading, TerrainView,
    },
};
use criterion::{Criterion, criterion_group, criterion_main};
use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

/// The window, in cells.
const WINDOW: Rect = Rect::new(0, 0, 100, 36);

/// A stand-in for a shaded terrain: a horizon, rolling ground and a crater-like ring pattern, about
/// as costly per sample as a simple shader.
fn scene(x: f64, y: f64) -> [u8; 3] {
    let horizon = 20.0 + 3.0 * (x * 0.05).sin();
    if y < horizon {
        return [8, 8, 16];
    }
    let depth = (y - horizon + 1.0).recip();
    let (u, v) = (x * depth, depth * 40.0);
    let rings = ((u * 0.7).sin() * (v * 1.3).cos() * 4.0).fract().abs();
    let shade = (120.0 + 100.0 * rings - 60.0 * depth).clamp(0.0, 255.0) as u8;
    [shade, shade, shade.saturating_sub(8)]
}

fn rgb([r, g, b]: [u8; 3]) -> Color {
    Color::Rgb(r, g, b)
}

fn window(c: &mut Criterion) {
    let theme = Theme::default();
    let mut buf = Buffer::empty(WINDOW);
    c.bench_function("half_blocks_100x36", |b| {
        b.iter(|| {
            HalfBlocks::new(&theme, |_: &Theme, x, y| rgb(scene(x, y))).render(WINDOW, &mut buf);
            black_box(&buf);
        });
    });
    let mut pixels = Pixels::new();
    c.bench_function("pixels_100x36", |b| {
        b.iter(|| {
            pixels.resize(WINDOW.width, WINDOW.height);
            pixels.fill(scene);
            pixels.draw(&mut buf, 0, 0);
            black_box(&buf);
        });
    });
}

/// The nose pitched `angle` radians up (negative: down) about the body +Y axis.
fn pitch(angle: f64) -> Quat {
    let h = angle / 2.0;
    Quat::new(h.cos(), 0.0, h.sin(), 0.0)
}

fn terrain(c: &mut Criterion) {
    let theme = Theme::default();
    let terrain = Terrain::new(0x0A11_0011);
    let mut buf = Buffer::empty(WINDOW);
    let mut pixels = Pixels::new();
    let cases = [
        // P64: 2 km up, 7 km uprange, pitched 45° down toward the site.
        ("terrain_approach_100x36", 2_000.0, -7_000.0, -0.785),
        // 150 m up, 900 m uprange: West crater ahead.
        ("terrain_150m_100x36", 150.0, -900.0, -0.3),
    ];
    for (name, altitude, down, nose) in cases {
        let position = Vec3::new(LANDING_SITE_RADIUS + altitude, 0.0, down);
        let view = TerrainView::new(&theme, &terrain, position, pitch(nose), sun());
        c.bench_function(name, |b| {
            b.iter(|| {
                pixels.resize(WINDOW.width, WINDOW.height);
                view.paint(&mut pixels);
                pixels.draw(&mut buf, 0, 0);
                black_box(&buf);
            });
        });
    }
}

fn commander_window(c: &mut Criterion) {
    let theme = Theme::default();
    let terrain = Terrain::new(0x0A11_0011);
    let mut buf = Buffer::empty(WINDOW);
    let mut pixels = Pixels::new();
    // P64: 2 km up, 5 km uprange, pitched back 30°, the site marked.
    let position = Vec3::new(LANDING_SITE_RADIUS + 2_000.0, 0.0, -5_000.0);
    let view = CommanderWindow::new(&theme, &terrain, position, pitch(0.52), sun())
        .site(Vec3::new(LANDING_SITE_RADIUS, 0.0, 0.0));
    c.bench_function("commander_window_100x36", |b| {
        b.iter(|| {
            view.render(WINDOW, &mut buf, &mut pixels);
            black_box(&buf);
        });
    });
    // Braking windows-up: the nose 80° above the horizontal, the Earth in the window.
    let catalogue = stars(TOUCHDOWN);
    let view = CommanderWindow::new(&theme, &terrain, position, pitch(1.4), sun())
        .sky(sky(TOUCHDOWN), &catalogue);
    c.bench_function("commander_window_sky_100x36", |b| {
        b.iter(|| {
            view.render(WINDOW, &mut buf, &mut pixels);
            black_box(&buf);
        });
    });
    // P66: upright 15 m over the site, half thrust, the shadow and the dust.
    let low = Vec3::new(LANDING_SITE_RADIUS + 15.0, 0.0, 0.0);
    let view = CommanderWindow::new(&theme, &terrain, low, Quat::IDENTITY, sun())
        .shadow()
        .dust(0.45, 3.0);
    c.bench_function("commander_window_low_100x36", |b| {
        b.iter(|| {
            view.render(WINDOW, &mut buf, &mut pixels);
            black_box(&buf);
        });
    });
}

/// The FDAI at 40×22 cells (APS-61), off level, with every needle deflected.
fn fdai(c: &mut Criterion) {
    let theme = Theme::default();
    let area = Rect::new(0, 0, 40, 22);
    let mut buf = Buffer::empty(area);
    let mut pixels = Pixels::new();
    let reading = FdaiReading {
        cdu: Cdu {
            outer: 0.3,
            inner: 0.35,
            middle: 0.25,
        },
        rates: [0.02, -0.03, 0.05],
        needles: [20, -30, 40],
        scale: RateScale::Fine,
    };
    c.bench_function("fdai_40x22", |b| {
        b.iter(|| {
            Fdai::new(&theme, reading).render(area, &mut buf, &mut pixels);
            black_box(&buf);
        });
    });
}

/// The altitude and altitude-rate tapes at 30×20 cells (APS-62), mid-descent.
fn tape_meter(c: &mut Criterion) {
    let theme = Theme::default();
    let area = Rect::new(0, 0, 30, 20);
    let mut buf = Buffer::empty(area);
    let mut pixels = Pixels::new();
    let reading = TapeReading {
        altitude: Some(5_237.0),
        rate: Some(-97.5),
        source: ModeSelect::Pgncs,
        rendezvous: false,
    };
    c.bench_function("tape_meter_30x20", |b| {
        b.iter(|| {
            TapeMeter::new(&theme, reading).render(area, &mut buf, &mut pixels);
            black_box(&buf);
        });
    });
}

/// The cross-pointer at 24×12 cells (APS-63), both pointers deflected.
fn cross_pointer(c: &mut Criterion) {
    let theme = Theme::default();
    let area = Rect::new(0, 0, 24, 12);
    let mut buf = Buffer::empty(area);
    let mut pixels = Pixels::new();
    let reading = CrossPointerReading {
        forward: Some(7.5),
        lateral: Some(-2.5),
        source: ModeSelect::Pgncs,
        scale: PointerScale::Lo,
    };
    c.bench_function("cross_pointer_24x12", |b| {
        b.iter(|| {
            CrossPointer::new(&theme, reading).render(area, &mut buf, &mut pixels);
            black_box(&buf);
        });
    });
}

/// The propulsion panel at 32×10 cells (APS-64).
fn propulsion(c: &mut Criterion) {
    let theme = Theme::default();
    let area = Rect::new(0, 0, 32, 10);
    let mut buf = Buffer::empty(area);
    let reading = PropulsionReading {
        quantities: Some([12.0, 12.5]),
        monitor: QuantityMonitor::Des1,
        thrust: [27.0, 26.5],
        rcs: [71.0, 68.0],
        des_qty: false,
        ascent: false,
    };
    c.bench_function("propulsion_32x10", |b| {
        b.iter(|| {
            PropulsionPanel::new(&theme, reading).render(area, &mut buf);
            black_box(&buf);
        });
    });
}

fn mission_select(c: &mut Criterion) {
    let theme = Theme::default();
    let area = Rect::new(0, 0, 160, 46);
    let mut buf = Buffer::empty(area);
    c.bench_function("mission_select_160x46", |b| {
        b.iter(|| {
            MissionSelect::new(&theme, &PHASES, FIRST).render(area, &mut buf);
            black_box(&buf);
        });
    });
    // What a frame costs once the art is painted.
    let mut cache = ArtCache::default();
    c.bench_function("mission_select_160x46_cached", |b| {
        b.iter(|| {
            MissionSelect::new(&theme, &PHASES, FIRST).render_cached(area, &mut buf, &mut cache);
            black_box(&buf);
        });
    });
}

criterion_group!(
    benches,
    window,
    terrain,
    commander_window,
    fdai,
    tape_meter,
    cross_pointer,
    propulsion,
    mission_select
);
criterion_main!(benches);
