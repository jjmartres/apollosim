# Contract: touchdown API (`apollosim-sim`)

- `touchdown::assess(state, terrain) -> Assessment` (pure).
- `touchdown::footpad(state, leg) -> Vec3`, `touchdown::probe_tip(state, leg) -> Option<Vec3>`.
- `Touchdown::{lunar_contact, landed, assessment}`; `Touchdown::update(&mut self, state, terrain,
  crew) -> bool` (true at the touchdown step).
- `Terrain::boulder(down, cross) -> f64`, `Terrain::ground(p) -> f64` (height of the ground below
  `p`, boulders included, above the site sphere).
- `Simulation::{touchdown, crew, crew_mut}`.
