# Contract: `apollosim_tui::widgets::Pixels`

- `Pixels::new() -> Pixels` (empty), `resize(&mut self, cols: u16, rows: u16)`.
- `width() / height()` in samples; `set(x, y, [u8; 3])` (ignored outside), `get(x, y) -> Option<[u8; 3]>`.
- `fill(&mut self, f: impl Fn(f64, f64) -> [u8; 3])`: f gets the sample centre in displayed-pixel
  units (x right, y down, one unit per displayed pixel).
- `draw(&self, buf: &mut Buffer, x: u16, y: u16)`: half-block cells from (x, y), clipped.
