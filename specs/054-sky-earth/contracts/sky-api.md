# Contract

- `apollosim_sim::sky::{TEPHEM, TOUCHDOWN, Sky, sky(get) -> Sky, stars(get) -> [Vec3; 37]}`.
- `apollosim_sim::moon::sun()` = `sky(TOUCHDOWN).sun`.
- `TerrainView::sky(Sky, &[Vec3])`, `TerrainView::paint_masked(&mut Pixels, mask)`.
- `CommanderWindow::sky(Sky, &[Vec3])`.
