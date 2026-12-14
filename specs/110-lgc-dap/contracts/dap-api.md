# Contract: autopilot API (`apollosim_agc::simplified`)

- `DAP_CYCLE` (100 ms), `NARROW_DEADBAND`, `POWERED_DEADBAND`, `WIDE_DEADBAND` (rad),
  `MANEUVER_RATES` ([rad/s; 4]), `JETS_PLUS_P` … `JETS_MINUS_V` (`Jets`).
- `one_jet_accelerations(mass) -> [f64; 3]` (P, Q, R, rad/s²), `pivot_to_cg(mass) -> f64` (m).
- `Dap` (`Default`, `Clone`, `Debug`): `set_deadband(f64)`, `set_maneuver_rate(f64)`,
  `point(direction: [f64; 3])`, `hold()`, `goal()`, `step(clock, &Sensors, attitude: &Matrix,
  mass, delta_v) -> (Jets, TrimDrive)`.
- `Navigation::{set_mass, mass, delta_v}`; `Lgc.dap`; `Agc::step` returns the DAP's jets and
  trim.
