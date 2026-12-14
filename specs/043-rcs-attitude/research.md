# Research: Reaction control system and attitude dynamics

## R1 · Jet numbering, names and channel bits

- **Decision**: channel 5 bits 1–8 = jets 1, 2, 5, 6, 9, 10, 13, 14 = B4U, A4D, A3U, B3D, B2U, A2D,
  A1U, B1D; channel 6 bits 1–8 = jets 7, 3, 15, 11, 12, 8, 4, 16 = B3A, B4F, A1F, A2A, B2L, A3R, A4R,
  B1L.
- **Rationale**: the comments of `ALLJETS` and `TYPEPOLY` [SRC-01 Q_R-AXIS_RCS_AUTOPILOT] give the
  jet numbers of channel 5 bits; `5FAILTAB`/`6FAILTAB` [SRC-01 RCS_FAILURE_MONITOR] tie channel 32
  bits to channel 5/6 bits, and the handbook channel table [SRC-11 §2.1] names every bit of
  channels 5, 6 and 32 (bit 1 at the left, checked on channel 31). Both agree on every bit. Channel 6
  jet numbers follow from quad membership (jets 3–4 quad 4, 7–8 quad 3, 11–12 quad 2, 15–16 quad 1,
  as for the X jets) and the P-axis policy table (+P jets 4, 7, 12, 15; −P 3, 8, 11, 16
  [SRC-01 P-AXIS_RCS_AUTOPILOT]) with the geometry of R2.
- **Alternatives**: plain sequential bits (rejected: contradicts the source).

## R2 · Geometry

- **Decision**: body axes +X up, +Z forward, +Y right. Quad 1 at (+Z, −Y), quad 2 (−Z, −Y), quad 3
  (−Z, +Y), quad 4 (+Z, +Y), each at ±5.5 ft (1.6764 m) on Y and Z. Thrust opposite to the firing
  direction: U → −X, D → +X, F → −Z, A → +Z, L → +Y, R → −Y. Quad height 2.5 m above the gimbal pivot
  (placeholder).
- **Rationale**: lateral jets fire outward: quad 1 has F and L, quad 2 A and L, quad 3 A and R,
  quad 4 F and R. "Downward-firing thrusters (B1D, A2D, B3D, A4D)" give +X translation [SRC-11 §2.1];
  `TYPEPOLY` +X = jets 2, 6, 10, 14 ✓. Computed couples: +U (5, 14) torque (0, 2aF, 2aF); +V (1, 10)
  (0, −2aF, 2aF), matching JETRATEQ = 1JACCQ(U − V), JETRATER = 1JACCR(U + V) [SRC-01
  P-AXIS_RCS_AUTOPILOT]; P-axis policy pairs are force-free couples ✓. Lever arm: TORKJET1 "550 / .2"
  i.e. 550 ft·lbf one-jet torque [SRC-01 CONTROLLED_CONSTANTS] over 100 lbf.
- **Alternatives**: quads in the centre-of-gravity plane (rejected: hides the real
  translation/rotation coupling).

## R3 · Thrust, impulse, loads

- **Decision**: 100 lbf; down-firing jets 89.6 lbf (descent stage attached); exhaust velocity
  290 s × 9.80665 m/s²; loads 108 lb fuel + 209 lb oxidizer per system (143.79 kg).
- **Rationale**: FRCS4 "400 LBS" for four jets [SRC-01]; Apollo 11 Mission Report Supplement 5 (new
  SRC-27): nominal 100 lbf, 103 lbf flown, plume loss 10.4 lbf, table IX loads and O/F 1.94. No LM
  RCS specific impulse in the inventory: 290 s assumed (steady-state class of the R-4D engine).
- **Alternatives**: 103 lbf (rejected: the computer assumed 100); pulse-mode Isp curve (deferred).

## R4 · Inertia

- **Decision**: I_axis(m) = T₁ / (A/(m + C) + B), descent coefficients of `INERCONA/B/C`
  [SRC-01 AOSTASK_AND_AOSJOB], A scaled π/4·2¹⁶, B π/4, C 2¹⁶; T₁ = 550 ft·lbf = 745.70 N·m; mass
  clamped to [LODESCNT + HIASCENT, HIDESCNT] = [6,773.6, 15,300] kg [SRC-01; SRC-26 HIASCENT
  5023.6 kg]. Values: about 34,500 kg·m² on every axis at 15,300 kg, 15,500–19,200 at 6,773.6 kg.
- **Rationale**: the LM-5 mass properties (SRC-17) are not checked yet; the flight software's own
  fits make the simulated one-jet acceleration equal to what the computer expects, which keeps the
  future autopilot tuned. The Q and R fits have a pole near 4,400 kg: the clamp keeps it away.
- **Alternatives**: constant inertia (rejected: acceptance criterion); SRC-17 tables (later).

## R5 · Model composition

- **Decision**: `Derivative.torque` (N·m, body axes, about the centre of gravity) beside
  `angular_acceleration`; `RigidBody<M>` adds I⁻¹(τ − ω × Iω) to the inner angular acceleration;
  `impl Model for (A, B)` sums both derivatives and forwards `advance`; `Lm = RigidBody<Gravity<(Dps,
  Rcs)>>`.
- **Rationale**: torques add before the inertia divides them and the gyroscopic term appears once;
  same wrapper pattern as `Gravity`; tuples avoid a bespoke LM struct.
- **Alternatives**: inertia inside `rk4` (rejected: the integrator stays model-agnostic).

## R6 · Masses per system and the golden run

- **Decision**: `Masses.rcs: [f64; 2]`; `total()` adds `rcs[0] + rcs[1]` as one term; the APS-41
  reference state puts its 287 kg in system A, system B zero; the pinned bits gain system B's value.
- **Rationale**: the integrator drains each system; the 17 existing pinned values stay identical.

## R7 · Shared centre of gravity

- **Decision**: move `MassLayout` to `state.rs` with `centre_of_gravity(&Masses)`; `Dps` and `Rcs`
  each hold a layout (default identical).
- **Rationale**: both need the centre of gravity; the descent engine API stays.
