# Data model

- **Surface** (sim): `height` (m above the site sphere), `slope` (dh/d down, dh/d cross).
- **Camera** (tui): `position`, `attitude` (body to frame), `fov` (horizontal, rad).
- **TerrainView** (tui): theme, terrain, camera, sun direction; renders into a caller's `Pixels`.
