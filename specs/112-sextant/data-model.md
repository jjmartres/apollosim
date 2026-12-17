# Data model: CM navigation

- **Optics** (sim): `shaft`, `trunnion` (rad); `mode: OpticsMode {Zero, Cmc, Manual}`;
  `zeroing_since`; `rate: Slow | Fast`; `hand: [i8; 2]` (held input); `command: Option<[f64; 2]>`
  (the computer's drive target or increment). Validation: shaft ∈ [−270°, 270°], trunnion ∈ [0,
  90°]. `line_of_sight() -> Vec3` (body axes, R1).
- **Sensors.optics** (agc io): `shaft`, `trunnion` (rad), `mode`, `mark: bool`, `reject: bool`.
- **Commands**: `optics: [f64; 2]` drive increments (rad) since the last step;
  `gyro: [f64; 3]` torquing increments (rad) about the stable-member axes.
- **Platform** (sim world): `platform: Quat`; `drift: Vec3` (rad/s, stable-member axes);
  `torque(angles)`.
- **Mark** (simplified CMC): `time`, `optics: [f64; 2]`, `cdu: Cdu`, `star: u8`.
- **Alignment** (cruise): `stars: [u8; 2]`, `difference` (deg), `torquing: [f64; 3]` (deg),
  `residual` (deg, measured by the simulation), `at: SimClock`.
- **Act** (recording): `OpticsMode(OpticsMode)`, `OpticsHand([i8; 2])`, `OpticsRate`,
  `Mark`, `MarkReject` — by step, as keys are.
- **Star** (sky): `code` (1–37) or none for background; `direction: Vec3` (reference frame);
  `magnitude`.
