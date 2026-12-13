# Research: Simulation clock and deterministic integrator

## R1. Bit-identical floating point across platforms

- **Decision**: f64 with only IEEE-754 exactly rounded operations (+, −, ×, ÷, √). No `mul_add`,
  no transcendental functions in simulation code; a fixed evaluation order.
- **Rationale**: IEEE-754 requires these five to be correctly rounded, so every conforming
  platform gives the same bits. Rust never contracts `a*b+c` into an FMA on its own, and x86_64 and
  aarch64 both use SSE2/NEON double precision (no x87 extended precision). `sin`, `cos`, `exp` come
  from the platform libm and differ in the last bit between Windows, macOS and glibc.
- **Alternatives**: fixed-point integers (exact, but awkward for 3-D dynamics and needs a scale per
  quantity); a vendored pure-Rust libm (later, if a model needs trigonometry — gravity and the
  engine do not).

## R2. Integrator

- **Decision**: classic RK4 on the whole state, one step = 20 ms (the existing `STEP`). The
  attitude derivative is q̇ = ½ q ⊗ (0, ω_body); the quaternion is renormalised after the step.
  Masses are clamped at zero after the step.
- **Rationale**: the roadmap asks for RK4; fourth order at 20 ms is far more accurate than needed
  for a lunar descent (errors ~1e-12 relative over a minute for smooth forces). Renormalisation is
  the standard fix for RK4 quaternion drift and uses only √ and ÷.
- **Alternatives**: semi-implicit Euler (cheaper, first order); Lie-group integrators for attitude
  (exact for constant spin but need sin/cos).

## R3. Random generator

- **Decision**: xoshiro256** (Blackman & Vigna, 2018), state seeded from a `u64` through
  SplitMix64. `next_u64`, and `next_f64` in [0, 1) from the top 53 bits.
- **Rationale**: small (a dozen lines), integer-only so bit-identical everywhere, published test
  vectors, the generator `rand` uses for `SmallRng` on 64-bit. No dependency added (constitution and
  `cargo deny` stay simple).
- **Alternatives**: the `rand` crate (dependency, value stability across versions not guaranteed);
  PCG32 (fine too, less common reference vectors).

## R4. Where random draws happen

- **Decision**: the generator belongs to the `Simulation`; models get no access to it inside
  `derivative`. Noise (radar, later) is drawn once per step, before or after integration.
- **Rationale**: RK4 evaluates the derivative four times per step; drawing inside would make the
  stages inconsistent and the result depend on the stage count.

## R5. Single source of time

- **Decision**: `Simulation` owns the `SimClock` (renamed in docs as the MET) and steps the
  computer itself: `step(&mut self, agc: &mut dyn Agc)` advances the clock, integrates, then calls
  `agc.step(STEP, &sensors)` and keeps the returned commands. The app loop replaces
  `app.clock.step()` + `agc.step(...)` by `sim.step(agc)`.
- **Rationale**: one call sequence, one clock; no subsystem can be stepped with a different dt.
- **Alternatives**: the app keeps calling both (two sources of truth, the problem the story
  removes); the simulation owning the computer (`Box<dyn Agc>`) — heavier change in the app, where
  the computer is also used for keys and the display.

## R6. Force model interface

- **Decision**: `trait Model { fn derivative(&self, met: Duration, state: &State) -> Derivative; }`
  with `Derivative { acceleration: Vec3, angular_acceleration: Vec3, flow: Masses }` (flow in kg/s,
  negative to drain). Position and attitude rates follow from the state's velocity and body rates.
  `Coast` returns zeros. The stage time is passed as `met + c·dt` in microseconds-exact `Duration`.
- **Rationale**: the minimum later stories need: engine (acceleration, mass flow), RCS (torque →
  angular acceleration, flow), gravity (acceleration). The model receives the commands through its
  own fields, set before the step (APS-42).
