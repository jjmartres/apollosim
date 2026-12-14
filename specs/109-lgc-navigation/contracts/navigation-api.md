# Contract: navigation API

## `apollosim_agc::trig`

- `sin(x: f64) -> f64`, `cos(x: f64) -> f64`: exactly rounded operations only.

## `apollosim_agc::simplified`

- `MU_MOON: f64`, `CYCLE: Duration` (2 s), `PULSE: f64` (0.01 m/s).
- `StateVector { position: [f64; 3], velocity: [f64; 3], epoch: Duration }` (`Copy`, `PartialEq`, `Debug`).
- `Navigation` (`Default`, `Clone`, `Debug`):
  - `load(&mut self, sv: StateVector)`: replaces the state vector, drops pulses;
  - `state_vector(&self) -> Option<StateVector>`;
  - `body_to_stable(&self) -> [[f64; 3]; 3]`;
  - `step(&mut self, clock: Duration, imu: &Imu)`: refreshes the matrix, sums pulses, runs due cycles.
- `lunar_gravity(position: [f64; 3]) -> [f64; 3]`, `body_to_stable(cdu: &Cdu) -> [[f64; 3]; 3]`.
- `Lgc.navigation: Navigation`, stepped by `Agc::step`.
