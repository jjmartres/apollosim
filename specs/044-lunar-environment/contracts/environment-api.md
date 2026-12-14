# Contract: environment API (`apollosim-sim`)

```text
moon::MU, moon::LANDING_SITE_RADIUS
moon::gravity(p: Vec3) -> Vec3
moon::Gravity<M: Model>::new(inner) ; inner() ; inner_mut() ; impl Model

terrain::CLEAR_RADIUS
terrain::Terrain::new(seed) ; seed()
terrain::Terrain::height(&self, down: f64, cross: f64) -> f64
terrain::Terrain::coordinates(p: Vec3) -> Option<(f64, f64)>
terrain::Terrain::altitude(&self, p: Vec3) -> f64

radar::LandingRadar::new(seed) ; Default
radar::LandingRadar::antenna(&self) -> Antenna      // One | Moving { left: Duration } | Two
radar::LandingRadar::advance(&mut self, dt, position2_commanded: bool)
radar::LandingRadar::measure(&mut self, state: &State, terrain: &Terrain) -> io::LandingRadar
radar::LandingRadar::slant_range(&self, state, terrain) -> Option<f64>   // true, noiseless

simulation::Simulation::terrain(&self) -> &Terrain ; radar(&self) -> &LandingRadar
simulation::Simulation::sensors(&self) -> &Sensors   // what the computer got at the last step
rng::Rng::normal(&mut self) -> f64
```

`apollosim-agc::io`: `RadarPosition { Neither (default), One, Two }`, `LandingRadar { …, position,
low_scale }`, `Commands { …, radar_position2 }`.
