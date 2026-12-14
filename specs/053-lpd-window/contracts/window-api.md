# Contract

- `apollosim_tui::widgets::Camera::{new(heading, elevation, fov, w, h), ray(x, y), project(d)}`.
- `TerrainView::aim(heading, elevation)`.
- `apollosim_tui::widgets::CommanderWindow::new(theme, terrain, position, attitude, sun)`
  `.site(Vec3)`, `.render(area, buf, &mut Pixels)` (caller-owned raster).
- `apollosim_tui::widgets::window::{OUTLINE, lpd_direction(angle)}`.
