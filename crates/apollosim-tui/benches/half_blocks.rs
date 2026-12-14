//! The out-the-window view's budget: a 100×36-cell window rendered with half-block pixels in less
//! than 8 ms (APS-51), through the function painter ([`HalfBlocks`]) and through the raster
//! ([`Pixels`]), with the same procedural image.

use std::hint::black_box;

use apollosim_tui::{
    theme::Theme,
    widgets::{HalfBlocks, Pixels},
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

criterion_group!(benches, window);
criterion_main!(benches);
