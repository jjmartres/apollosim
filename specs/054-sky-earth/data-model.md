# Data model

- **Sky** (sim): `sun`, `earth` (unit vectors, simulation frame), `earth_phase` (0–1),
  `earth_radius` (angular, rad).
- **Stars** (sim): `[Vec3; 37]`, simulation frame.
- **TerrainView** (tui): optional sky and stars; optional pixel mask.
