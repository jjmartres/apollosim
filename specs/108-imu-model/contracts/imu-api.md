# Contract: IMU API

## `apollosim_agc::trig`

- `atan(x: f64) -> f64`, `atan2(y: f64, x: f64) -> f64` (range (−π, π], `atan2(0, 0) = 0`),
  `asin(x: f64) -> f64` (x clamped to [−1, 1]). Exactly rounded operations only.

## `apollosim_sim::dynamics`

- `Model::gravity(&self, state: &State) -> Vec3`: the gravitational acceleration the model
  applies, m/s², inertial; default zero. `(A, B)` adds both; `Gravity<M>` adds the Moon's to the
  inner one's; `RigidBody<M>` forwards.

## `apollosim_sim::imu`

- `CDU_COUNT: f64` (2π/2¹⁵ rad), `PULSE: f64` (0.01 m/s).
- `gimbal_angles(attitude: Quat) -> Cdu` (quantized).
- `Imu` (`Default`, `Clone`, `Debug`, `PartialEq`): `measure(&mut self, before: &State,
  after: &State, gravity: (Vec3, Vec3), dt: Duration) -> apollosim_agc::io::Imu`.

## `apollosim_sim::simulation`

- `Simulation::step` fills `sensors.imu`; `Simulation::imu()` gives the IMU.
